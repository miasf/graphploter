//! 部分空間の図（文書 30 の DF4）: 入力側（核と行空間）と出力側（像と左の核）を、横に並べるか、片方だけ原点に描く。
//! 方程式 $A\mathbf x=\mathbf b$ では、入力側に解の全部と最小の長さの解、出力側に像への射影と残差。

use super::values::pinv_of;
use super::Equation;
use crate::equation::{format_number, nice_vector, vector_text};
use crate::linalg::{orthonormalize, Matrix, RankHow};
use crate::scene::{Arrow, InputPoint, Label, Layer, Role, Scene, Write, BREAK, P3};
use crate::views::Row;

/// 色の番号（$A$ で移り合う行空間と像は同じ色）。結果の矢印の橙・残差の赤と紛れない番号
const ROW: u8 = 4;
const KERNEL: u8 = 2;
const LEFT: u8 = 5;

/// ⚙ の鍵
const SIDE: &str = "side";
const REACH: &str = "reach";
const VECTOR: &str = "vector";

type V = Vec<f64>;

fn dot(a: &[f64], b: &[f64]) -> f64 {
    a.iter().zip(b).map(|(x, y)| x * y).sum()
}

pub(super) fn size(a: &[f64]) -> f64 {
    dot(a, a).sqrt()
}

fn minus(a: &[f64], b: &[f64]) -> V {
    a.iter().zip(b).map(|(x, y)| x - y).collect()
}

/// `v` を正規直交の向き `basis` の空間へ落とした足
fn project(v: &[f64], basis: &[V]) -> V {
    let mut out = vec![0.0; v.len()];
    for q in basis {
        let c = dot(v, q);
        out.iter_mut().zip(q).for_each(|(o, x)| *o += c * x);
    }
    out
}

/// 部分空間: 見せる基底（整数の比ならその数）と、正規直交の基底
struct Space {
    shown: Vec<V>,
    unit: Vec<V>,
}

impl Space {
    fn new(vs: Vec<V>) -> Space {
        Space { shown: vs.iter().map(|v| nice_vector(v)).collect(), unit: orthonormalize(vs) }
    }

    fn dim(&self) -> usize {
        self.unit.len()
    }

    /// 「span{(1, 2)}（1 次元）」
    fn text(&self, n: usize) -> String {
        match self.dim() {
            0 => "{0}".into(),
            k if k == n => format!("ℝ{}の全体", power(n)),
            k => format!("span{{{}}}（{k} 次元）", self.shown.iter().map(|v| vector_text(v)).collect::<Vec<_>>().join(", ")),
        }
    }
}

fn power(n: usize) -> String {
    match n {
        1 => String::new(),
        n => n.to_string().chars().filter_map(|c| "⁰¹²³⁴⁵⁶⁷⁸⁹".chars().nth(c.to_digit(10)? as usize)).collect(),
    }
}

/// 行空間・核・像・左の核
struct Four {
    row: Space,
    kernel: Space,
    image: Space,
    left: Space,
    how: RankHow,
}

fn spaces(m: &Matrix) -> Four {
    let (red, how) = m.reduce_judged();
    let t = m.transpose();
    let (back, _) = t.reduce_judged();
    Four {
        row: Space::new(Matrix::rows_of(&red)),
        kernel: Space::new(m.null_basis_of(&red)),
        image: Space::new(m.pivot_columns_of(&red)),
        left: Space::new(t.null_basis_of(&back)),
        how,
    }
}

/// 図の片側: 中心・次元・描く広さ
pub(super) struct Panel {
    pub(super) center: f64,
    pub(super) dims: usize,
    pub(super) reach: f64,
}

/// 描く側（入力, 出力）。描けない側は None
pub(super) struct Stage {
    pub(super) input: Option<Panel>,
    pub(super) output: Option<Panel>,
    /// 2 つを横に並べているか
    pub(super) pair: bool,
    reach: f64,
}

/// 1・2・3・4・5・8 × 10ᵏ のうち、`v` を超えない最大の数
fn round_down(v: f64) -> f64 {
    let p = 10f64.powf(v.log10().floor());
    [8.0, 5.0, 4.0, 3.0, 2.0, 1.0].into_iter().find(|k| k * p <= v * (1.0 + 1e-9)).unwrap_or(1.0) * p
}

/// 初めの点の座標を、有効 2 桁に
fn tidy(v: f64) -> f64 {
    if v == 0.0 || !v.is_finite() {
        return v;
    }
    let p = 10i32.pow((1 - v.abs().log10().floor() as i32).clamp(0, 9) as u32) as f64;
    (v * p).round() / p
}

impl Stage {
    fn new(row: &Row, out: &mut Scene, cols: usize, rows: usize) -> Stage {
        let half = (row.view[1] - row.view[0]).min(row.view[3] - row.view[2]) / 2.0;
        // 広さは、行を作ったときの表示範囲で決めて覚える（拡大・移動しても、図は動かない）
        Stage::laid(row, out, cols, rows, "both", round_down((0.4 * half).max(1e-6)))
    }

    /// 並べ方（`over` なら 2 つとも原点に重ねる）と広さの、⚙ で決めていないときの値を渡す
    pub(super) fn laid(row: &Row, out: &mut Scene, cols: usize, rows: usize, side: &str, default: f64) -> Stage {
        let room = if row.flat { 2 } else { 3 };
        // 重ねるのは、作用素ノルムの絵だけ
        let side = row.settings.text(SIDE).filter(|s| *s != "over").unwrap_or(side);
        let reach = Some(row.settings.number(REACH, default)).filter(|r| *r > 0.0).unwrap_or(default);
        out.keep.push((REACH.into(), format!("{default}")));
        let fits = |n: usize| (1..=room).contains(&n);
        let (a, b) = (fits(cols) && side != "output", fits(rows) && side != "input");
        let pair = a && b && side != "over";
        let at = |sign: f64| if pair { sign * 1.15 * reach } else { 0.0 };
        for (name, n, shown) in [("入力側", cols, side != "output"), ("出力側", rows, side != "input")] {
            if shown && !fits(n) {
                out.note(format!("{name}は {n} 次元なので描けません{}", if n == 3 { "（3D 表示にすると描けます）" } else { "" }));
            }
        }
        Stage {
            input: a.then(|| Panel { center: at(-1.0), dims: cols, reach }),
            output: b.then(|| Panel { center: at(1.0), dims: rows, reach }),
            pair,
            reach,
        }
    }
}

impl Panel {
    pub(super) fn at(&self, row: &Row, v: &[f64]) -> P3 {
        let get = |k: usize| v.get(k).copied().unwrap_or(0.0);
        row.place(&[get(0) + self.center, get(1), get(2)])
    }

    /// 座標軸と題
    pub(super) fn frame(&self, row: &Row, out: &mut Scene, title: &str, ticks: bool) {
        let r = self.reach;
        let axis = |k: usize, s: f64| (0..3).map(|i| if i == k { s } else { 0.0 }).collect::<V>();
        let mut points = Vec::new();
        if ticks {
            for k in 0..self.dims {
                points.extend([self.at(row, &axis(k, -r)), self.at(row, &axis(k, r)), BREAK]);
            }
            out.line(Layer::new(Role::Faint, &points));
        }
        let mut top = vec![0.0; 3];
        top[if row.flat || self.dims < 3 { 1 } else { 2 }] = 1.12 * r;
        out.labels.push(Label { at: self.at(row, &top), text: format!("{title} ℝ{}", power(self.dims)), role: Role::Aux });
    }

    /// 点 `through` を通る、向き `basis`（正規直交）の点・直線・平面
    #[allow(clippy::too_many_arguments)]
    pub(super) fn flat(&self, row: &Row, out: &mut Scene, basis: &[V], through: &[f64], role: Role, tone: u8, name: &str) {
        let r = self.reach;
        // 通る点に近い所を中心にする（基底は through と直交しているので、そのまま広げてよい）
        let go = |c: &[f64]| -> P3 {
            let mut p = through.to_vec();
            for (q, s) in basis.iter().zip(c) {
                p.iter_mut().zip(q).for_each(|(p, x)| *p += s * x);
            }
            self.at(row, &p)
        };
        match basis.len() {
            0 => {
                out.point(Layer::new(role, &[self.at(row, through)]).tone(tone).named(name));
            }
            1 => {
                out.line(Layer::new(role, &[go(&[-r]), go(&[r])]).tone(tone).named(name));
            }
            2 => {
                let c = [go(&[-r, -r]), go(&[r, -r]), go(&[r, r]), go(&[-r, r])];
                // 面は薄く（後ろの矢印・影の足が見えるように）
                let thin = if role == Role::Main { Role::Aux } else { role };
                out.fill(Layer::new(thin, &[c[0], c[1], c[2], c[0], c[2], c[3]]).tone(tone).named(name));
                out.line(Layer::new(role, &[c[0], c[1], c[2], c[3], c[0]]).tone(tone));
            }
            // 空間の全体: 立方体の辺
            _ => {
                let mut points = Vec::new();
                for k in 0..3 {
                    for (a, b) in [(-r, -r), (-r, r), (r, -r), (r, r)] {
                        let corner = |s: f64| {
                            let mut c = [0.0; 3];
                            (c[k], c[(k + 1) % 3], c[(k + 2) % 3]) = (s, a, b);
                            go(&c)
                        };
                        points.extend([corner(-r), corner(r), BREAK]);
                    }
                }
                out.line(Layer::new(role, &points).tone(tone).named(name));
            }
        }
    }

    pub(super) fn label(&self, row: &Row, out: &mut Scene, at: &[f64], text: &str, role: Role) {
        out.labels.push(Label { at: self.at(row, at), text: text.into(), role });
    }

    /// 点 `at` の、向き `u` と `v` の間の直角の印
    fn corner(&self, row: &Row, out: &mut Scene, at: &[f64], u: &[f64], v: &[f64]) {
        let s = 0.07 * self.reach;
        let go = |a: f64, b: f64| self.at(row, &at.iter().zip(u.iter().zip(v)).map(|(p, (u, v))| p + a * u + b * v).collect::<V>());
        out.line(Layer::new(Role::Aux, &[go(s, 0.0), go(s, s), go(0.0, s)]));
    }

    /// 直交する 2 つの部分空間と、間の直角の印
    fn pair(&self, row: &Row, out: &mut Scene, a: (&Space, u8, &str), b: (&Space, u8, &str)) {
        let origin = vec![0.0; self.dims];
        for (k, (s, tone, name)) in [a, b].into_iter().enumerate() {
            // 0 次元の空間は、相手が全体なら原点の点だけ（重なって見えないので、小さく）
            self.flat(row, out, &s.unit, &origin, Role::Main, tone, name);
            let end: V = match s.unit.first() {
                // 行空間・像の札は、x・Ax の矢印と逆の端に（矢印は右上へ出ることが多い）
                Some(q) => {
                    let up = q.iter().sum::<f64>() >= 0.0;
                    let s = if (k == 0) == up { -0.92 } else { 0.92 };
                    q.iter().map(|x| s * self.reach * x).collect()
                }
                None => (0..self.dims).map(|i| if i == k % self.dims { 0.12 * self.reach } else { 0.0 }).collect(),
            };
            self.label(row, out, &end, name, Role::Main);
        }
        if let (Some(u), Some(v)) = (a.0.unit.first(), b.0.unit.first()) {
            self.corner(row, out, &origin, u, v);
        }
    }

    pub(super) fn arrow(&self, row: &Row, out: &mut Scene, from: &[f64], to: &[f64], role: Role, tone: u8, tag: &str) {
        if size(&minus(to, from)) > 1e-12 * self.reach {
            out.arrows.push(Arrow { role, tone, from: self.at(row, from), to: self.at(row, to), tag: tag.into() });
        }
    }
}

/// 階数を丸め誤差の判定で決めたときの知らせ
fn judged(how: &RankHow) -> Option<String> {
    match how {
        RankHow::Approx(small, big) => Some(format!("小さい特異値 {small:.1e}（最大は {big:.3}）を 0 とみなしました")),
        _ => None,
    }
}

/// 4 つの部分空間（⚙「4 つの部分空間」）
pub(super) fn four(row: &Row, label: &str, m: &Matrix) -> Result<Scene, String> {
    let f = spaces(m);
    let (rows, cols) = (m.rows, m.cols);
    let mut out = Scene::new(format!("{label} の 4 つの部分空間（{rows}×{cols}、階数 {}）", f.row.dim()));
    out.note(format!("入力側 ℝ{}: 行空間 = {}、核 = {}", power(cols), f.row.text(cols), f.kernel.text(cols)));
    out.note(format!("出力側 ℝ{}: 像 = {}、左の核 = {}", power(rows), f.image.text(rows), f.left.text(rows)));
    if let Some(t) = judged(&f.how) {
        out.note(t);
    }
    if !row.draw {
        return Ok(out);
    }
    let stage = Stage::new(row, &mut out, cols, rows);
    if let Some(p) = &stage.input {
        p.frame(row, &mut out, "入力側", stage.pair);
        p.pair(row, &mut out, (&f.row, ROW, "行空間"), (&f.kernel, KERNEL, "核"));
    }
    if let Some(p) = &stage.output {
        p.frame(row, &mut out, "出力側", stage.pair);
        p.pair(row, &mut out, (&f.image, ROW, "像"), (&f.left, LEFT, "左の核"));
    }
    if row.settings.on(VECTOR, true) {
        follow(row, &mut out, &stage, m, &f);
    }
    Ok(out)
}

/// 入力側の動かせる点 x を、行空間と核の成分に分け、出力側に A x を描く
fn follow(row: &Row, out: &mut Scene, stage: &Stage, m: &Matrix, f: &Four) {
    let Some(p) = &stage.input else { return };
    // つかんだ点の座標（画面の座標）を覚える。並べ方で中心が違うので、鍵を分ける
    let keys = if stage.pair { ["px", "py", "pz"] } else { ["qx", "qy", "qz"] };
    let start = [0.55, 0.35, 0.45];
    // 初めの点は、写した先が枠に収まる長さに
    let far = size(&m.apply(&start[..p.dims.min(3)]));
    let fit = if far > 0.9 { 0.9 / far } else { 1.0 };
    let x: V = (0..p.dims)
        .map(|k| {
            let shift = if k == 0 { p.center } else { 0.0 };
            row.settings.number(keys[k], shift + tidy(start[k] * fit * stage.reach)) - shift
        })
        .collect();
    let origin = vec![0.0; p.dims];
    let along = project(&x, &f.row.unit);
    let rest = minus(&x, &along);
    p.arrow(row, out, &origin, &x, Role::Result, 0, "x");
    if f.kernel.dim() > 0 && f.row.dim() > 0 {
        p.arrow(row, out, &origin, &along, Role::Main, ROW, "xᵣ");
        p.arrow(row, out, &origin, &rest, Role::Main, KERNEL, "xₙ");
        let at = |v: &[f64]| p.at(row, v);
        out.line(Layer::new(Role::Aux, &[at(&along), at(&x), at(&rest)]));
    }
    let mut write = [Write::None, Write::None, Write::None];
    for k in 0..p.dims {
        write[k] = Write::Setting(keys[k].into());
    }
    out.handles.push(InputPoint { at: p.at(row, &x), write, within: None });
    let y = m.apply(&x);
    if let Some(q) = &stage.output {
        let origin = vec![0.0; q.dims];
        q.arrow(row, out, &origin, &y, Role::Result, 0, "Ax");
    }
    let mut text = format!("x = {} → Ax = {}", vector_text(&x), vector_text(&y));
    if f.kernel.dim() > 0 {
        text.push_str("。核の成分 xₙ は 0 に移るので、Ax = Axᵣ");
    }
    out.note(text);
}

/// 方程式 $A\mathbf x=\mathbf b$: 像への射影・残差・最小の長さの解と、解の全部
pub(super) fn fit(row: &Row, e: &Equation) -> Result<Scene, String> {
    let (m, b, label) = (&e.m, &e.b.a, &e.label);
    let f = spaces(m);
    let inverse = pinv_of(m);
    let x = inverse.rational_product(&e.b).map_or_else(|| inverse.apply(b), |v| v.a);
    let p = m.apply(&x);
    let rest = minus(b, &p);
    // 解けるか: 有理数なら、b を右に足した行列の階数で正確に決める
    let wide = |q: Vec<crate::groebner::Rat>, r: Vec<crate::groebner::Rat>| {
        let items = q.chunks(m.cols).zip(&r).flat_map(|(q, r)| q.iter().cloned().chain([r.clone()]).collect::<Vec<_>>()).collect();
        Matrix::from_rationals(m.rows, m.cols + 1, items).reduce_exact()
    };
    let exact = m.rationals().zip(e.b.rationals()).and_then(|(q, r)| wide(q, r));
    let solved = match &exact {
        Some(r) => r.pivots.len() == f.row.dim(),
        None => size(&rest) <= 1e-9 * size(b).max(f64::MIN_POSITIVE),
    };
    let (n, k) = (m.cols, f.kernel.dim());
    let all = match k {
        0 => String::new(),
        _ => format!(" + {}", f.kernel.shown.iter().enumerate().map(|(i, v)| format!("{}{}", ["s", "t", "u", "v", "w"].get(i).unwrap_or(&"c"), vector_text(v))).collect::<Vec<_>>().join(" + ")),
    };
    let mut out = Scene::new(match (solved, k) {
        (true, 0) => format!("{label}x = b の解 x = {}", vector_text(&x)),
        (true, _) => format!("{label}x = b の解の全部（{k} 次元。最小の長さの解は {}）", vector_text(&x)),
        (false, _) => format!("{label}x = b は解けない。最小二乗解 x⁺ = {}、残差の長さ {}", vector_text(&x), format_number(size(&rest))),
    });
    if solved {
        out.note(format!("x = {}{all}", vector_text(&x)));
        if exact.is_none() {
            out.note("解けるかどうかは、丸め誤差の範囲で見ています");
        }
    } else {
        out.note(format!("像への射影 p = {label}x⁺ = {}、残差 b − p = {}（像に直角）", vector_text(&p), vector_text(&rest)));
        out.note(format!("‖{label}x − b‖ をいちばん小さくする x の全部: x = {}{all}", vector_text(&x)));
    }
    if let Some(t) = judged(&f.how) {
        out.note(t);
    }
    if !row.draw {
        return Ok(out);
    }
    let stage = Stage::new(row, &mut out, n, m.rows);
    if let Some(q) = &stage.input {
        let origin = vec![0.0; n];
        q.frame(row, &mut out, "入力側", stage.pair);
        if k > 0 && k < n {
            q.flat(row, &mut out, &f.kernel.unit, &origin, Role::Faint, KERNEL, "核");
        }
        let name = if solved { "解の全部" } else { "最小二乗解の全部" };
        q.flat(row, &mut out, &f.kernel.unit, &x, Role::Main, KERNEL, if k > 0 { name } else { "" });
        q.arrow(row, &mut out, &origin, &x, Role::Result, 0, "x⁺");
        if let (Some(v), true) = (f.kernel.unit.first(), size(&x) > 1e-9 * stage.reach) {
            q.corner(row, &mut out, &x, &x.iter().map(|c| -c / size(&x)).collect::<V>(), v);
            q.label(row, &mut out, &x.iter().zip(v).map(|(a, u)| a + 0.8 * stage.reach * u).collect::<V>(), name, Role::Main);
        }
        out.point(Layer::new(Role::Result, &[q.at(row, &x)]));
    }
    if let Some(q) = &stage.output {
        let origin = vec![0.0; m.rows];
        q.frame(row, &mut out, "出力側", stage.pair);
        q.flat(row, &mut out, &f.image.unit, &origin, Role::Main, ROW, "像");
        if let Some(u) = f.image.unit.first() {
            q.label(row, &mut out, &u.iter().map(|x| -0.9 * stage.reach * x).collect::<V>(), "像", Role::Main);
        }
        q.arrow(row, &mut out, &origin, b, Role::Main, 0, "b");
        if !solved {
            q.arrow(row, &mut out, &origin, &p, Role::Result, 0, "p");
            q.arrow(row, &mut out, &p, b, Role::Warn, 0, "");
            q.label(row, &mut out, &p.iter().zip(b).map(|(p, b)| 0.5 * (p + b)).collect::<V>(), "残差", Role::Warn);
            let toward = if size(&p) > 1e-9 * stage.reach { Some(p.iter().map(|c| -c / size(&p)).collect::<V>()) } else { f.image.unit.first().cloned() };
            if let Some(u) = toward {
                q.corner(row, &mut out, &p, &u, &rest.iter().map(|c| c / size(&rest)).collect::<V>());
            }
        }
    }
    let far = |v: &[f64]| size(v) > 1.3 * stage.reach;
    if stage.input.is_some() && far(&x) || stage.output.is_some() && far(b) {
        out.note("矢印が枠の外へ出ています（⚙「描く広さ」を大きくすると収まります）");
    }
    Ok(out)
}
