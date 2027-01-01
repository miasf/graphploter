//! 判別式の曲線: $z$ の方程式 $P(z;x,y)=0$（係数が $x,y$ の式）の行で、$(x,y)$ の平面に、重根をもつ所と、根が無限遠へ発散する所を描く。
//!
//! 自分の行は持たない。式の下のボタン「重根をもつ所」（⚙ の `fold`）を入れると、`views/mod.rs` の `row` が [`attach`] を呼ぶ。
//!
//! - 重なる所: $\operatorname{disc}_zP=0$（2 次なら $b^2-4ac=0$）。逃げる所: 最高次の係数 $a=0$。別の色の線
//! - 係数がどれも実数なら、線で分かれた所ごとに実根の数を塗り分ける。3D では、影の線の真上（真下）の、面の折り返す線も描く
//! - 係数に複素数があれば、0 になる条件は実部と虚部の 2 つなので、ふつうは点になる（線になるときは線）
//! - 判別式が 0 に触れるだけで符号の変わらない所（$z^2+2xz+x^2-y^2$ の $y=0$）も、格子の線ごとの底を細かく探して線にする
//! - 係数が有理数の多項式なら、判別式を式のまま計算して文に書き、点が線の上かも厳密に決める。ほかは数値の近似と書く
//!
//! ⚙ の鍵: `fold`（入り切り）・`foldx`・`foldy`（根を調べる点。図の丸い点をつかむと変わる）。テストは `core/tests/view_root_shadow.rs`

use fieldnum::trees::CollectTree as _;
use super::amoebas::{complex, num};
use super::{Row, Shaped, DEPTH};
use crate::eval::Program;
use crate::exact::mpoly::MPoly;
use crate::exact::num::{rat_of_literal, Rat};
use crate::parser::{BinOp, Expr};
use crate::scene::{InputPoint, Label, Layer, Role, Scene, Write, BREAK, P3};
use num_complex::Complex64 as C;
use std::cell::RefCell;

/// 宣言 z ∈ ℂ の下の行を書き直した文
const MARK: &str = "@rootshadow(0)";

thread_local! {
    /// 書き直した行の元の文と、書き直さなければ出た誤り
    static HELD: RefCell<Option<(String, String)>> = const { RefCell::new(None) };
}

const AT: [&str; 2] = ["foldx", "foldy"];
const ZERO: C = C::new(0.0, 0.0);

/// この行に、ボタンが入っているか（宣言した文字の図が、今の次元に入らないとき）
pub(crate) fn on(source: &str) -> bool {
    super::settings().on("fold", false) && super::singular::given(source).is_some_and(|g| g.matches('=').count() == 1)
}

pub(super) fn wanted(row: &Row) -> bool {
    row.draw && DEPTH.with(|d| d.get()) == 0 && row.settings.on("fold", false)
}

/// 宣言の書き直しが「x は宣言に入っていません」と断った行 `given` が、複素数の文字の方程式で、係数に x か y があれば、書き直した文
pub(crate) fn declared(src: &str, given: Option<&String>, why: &str) -> Option<String> {
    let given = given?;
    let first = super::split_outside(given, ',')?.into_iter().next()?.text;
    if first.matches('=').count() != 1 || first.contains(['<', '>', '∈', '∣', '⦃', '@', '\'', '∀', '∃', '⇒', '⇔', '≠']) {
        return None;
    }
    let lines: Vec<&str> = src.lines().chain(std::iter::once(given.as_str())).collect();
    let (complex, _) = super::braids::declared(&lines);
    let names = crate::generic::Scan::new(&first)?.names();
    let has = |n: &str| names.iter().any(|v| v == n);
    let mut own: Vec<&String> = complex.iter().filter(|n| has(n)).collect();
    own.dedup();
    if complex.iter().any(|n| matches!(n.as_str(), "x" | "y")) || own.len() != 1 || !(has("x") || has("y")) {
        return None;
    }
    HELD.with(|h| *h.borrow_mut() = Some((given.clone(), why.to_string())));
    Some(MARK.into())
}

/// `@rootshadow(0)` の行。z の多項式でなければ、書き直す前の誤り
pub(super) fn row(row: &Row) -> Result<Shaped, String> {
    if row.source != MARK {
        return Ok(Shaped::No);
    }
    let Some((given, why)) = HELD.with(|h| h.borrow().clone()) else { return Ok(Shaped::No) };
    used(row, &given);
    let f = crate::expand::isolated(|| Family::read(row, &given)).map_err(|_| why)?;
    let mut s = picture(row, &f, false)?;
    s.note(format!("{} は複素数、x と y は実数と読みました", f.unknown));
    Ok(Shaped::Scene(s))
}

/// 関数の名前・スライダーを直したら、この行も計算し直す
fn used(row: &Row, given: &str) {
    crate::generic::Scan::new(given).map(|s| s.names()).unwrap_or_default().iter().for_each(|n| crate::expand::note_used(n));
    super::note_sliders(given, row.params);
}

pub(super) fn attach(row: &Row, shaped: Shaped) -> Shaped {
    // もう描いてある
    if row.source == MARK {
        return shaped;
    }
    let given = super::singular::given(row.source).unwrap_or_else(|| row.source.to_string());
    used(row, &given);
    // もとの面が描かれているか（z が複素数の宣言なら、面でない）
    let surface = matches!(shaped, Shaped::No) && given.trim() == row.source;
    // 元の文の名前が、開いた後の文でだけ x, y になる（a = x の行と az² + bz + 1 = 0）こともある
    let read = |text: &str| crate::expand::isolated(|| Family::read(row, text));
    let drawn = read(&given).or_else(|why| read(row.source).map_err(|_| why)).and_then(|f| picture(row, &f, surface));
    match drawn {
        // 3D では、もとの面に重ねる
        Ok(s) if !row.flat && surface => Shaped::Over(Scene { kind: String::new(), ..s }),
        Ok(s) => Shaped::Scene(s),
        Err(why) => match shaped {
            Shaped::No => {
                let mut s = Scene::default();
                s.note(format!("重根をもつ所を描けません: {why}"));
                Shaped::Over(s)
            }
            other => other,
        },
    }
}

/// $z$ の多項式の族
struct Family {
    /// 根の文字（画面に出す形）
    unknown: String,
    /// 係数 $a_0,\dots,a_n$ の計算
    coefficients: Vec<Program>,
    /// 係数がどれも実数か
    real: bool,
    /// 最高次の係数の式に x も y も無いか
    steady: bool,
    /// 有理数の係数の多項式なら、判別式と最高次の係数（文字は x, y の順）
    exact: Option<[MPoly; 2]>,
}

fn names() -> [String; 2] {
    ["x".into(), "y".into()]
}

/// 式を文字 `z` の多項式に（低い次数から。係数の無い次数は None）
fn spread(e: &Expr, z: &str, params: &crate::eval::Params) -> Option<Vec<Option<Expr>>> {
    let spread = |e: &Expr, z: &str| spread(e, z, params);
    let bin = |op: BinOp, a: Expr, b: Expr| Expr::Bin(op, Box::new(a), Box::new(b));
    let sum = |a: Vec<Option<Expr>>, b: Vec<Option<Expr>>, op: BinOp| -> Vec<Option<Expr>> {
        (0..a.len().max(b.len()))
            .map(|k| match (a.get(k).cloned().flatten(), b.get(k).cloned().flatten()) {
                (Some(p), Some(q)) => Some(bin(op, p, q)),
                (None, Some(q)) if op == BinOp::Sub => Some(Expr::Neg(Box::new(q))),
                (p, q) => p.or(q),
            })
            .collect()
    };
    let times = |a: &[Option<Expr>], b: &[Option<Expr>]| -> Vec<Option<Expr>> {
        let mut out: Vec<Option<Expr>> = vec![None; a.len() + b.len() - 1];
        for (i, p) in a.iter().enumerate() {
            for (j, q) in b.iter().enumerate() {
                if let (Some(p), Some(q)) = (p, q) {
                    let one = bin(BinOp::Mul, p.clone(), q.clone());
                    out[i + j] = Some(match out[i + j].take() {
                        Some(s) => bin(BinOp::Add, s, one),
                        None => one,
                    });
                }
            }
        }
        out
    };
    if !e.uses_var(z) {
        return Some(vec![Some(e.clone())]);
    }
    match e {
        Expr::Var(_) => Some(vec![None, Some(Expr::Num(1.0))]),
        Expr::Neg(a) => Some(spread(a, z)?.into_iter().map(|c| c.map(|c| Expr::Neg(Box::new(c)))).collect()),
        Expr::Bin(op @ (BinOp::Add | BinOp::Sub), a, b) => Some(sum(spread(a, z)?, spread(b, z)?, *op)),
        Expr::Bin(BinOp::Mul, a, b) => Some(times(&spread(a, z)?, &spread(b, z)?)),
        Expr::Bin(BinOp::Div, a, b) if !b.uses_var(z) => Some(spread(a, z)?.into_iter().map(|c| c.map(|c| bin(BinOp::Div, c, (**b).clone()))).collect()),
        Expr::Bin(BinOp::Pow, a, k) if !k.uses_var(z) => {
            let k = super::amoebas::read::constant(k, params).filter(|k| k.im == 0.0)?.re;
            if k.fract() != 0.0 || !(0.0..=64.0).contains(&k) {
                return None;
            }
            let base = spread(a, z)?;
            Some((0..k as usize).fold(vec![Some(Expr::Num(1.0))], |s, _| times(&s, &base)))
        }
        _ => None,
    }
}

impl Family {
    fn read(row: &Row, given: &str) -> Result<Family, String> {
        let mut parts = super::split_outside(given, ',').unwrap_or_default().into_iter().map(|a| a.text);
        let first = parts.next().unwrap_or_default();
        if let Some(more) = parts.find(|p| !p.contains('∈')) {
            return Err(format!("条件 {more} の付いた行には、まだ使えません"));
        }
        let sides: Vec<&str> = first.split('=').collect();
        let [l, r] = sides.as_slice() else { return Err("z の方程式 P(z) = 0 の形の行にしてください".into()) };
        let one = |t: &str| -> Result<Expr, String> {
            match row.exprs(t)?.as_slice() {
                [e] => Ok(super::amoebas::read::unrolled(e, row.params)),
                _ => Err("値が数 1 つの等式にしてください".into()),
            }
        };
        let e = Expr::Bin(BinOp::Sub, Box::new(one(l)?), Box::new(one(r)?));
        let mut free = Vec::new();
        e.collect_vars(&mut free);
        free.sort();
        free.dedup();
        free.retain(|v| !row.params.contains_key(v));
        let others: Vec<&String> = free.iter().filter(|v| !matches!(v.as_str(), "x" | "y")).collect();
        let z = match others.as_slice() {
            [z] => (*z).clone(),
            [] => return Err("根の文字がありません（x, y のほかの文字の方程式にしてください）".into()),
            many => return Err(format!("根の文字が 1 つに決まりません（{}）。ほかの文字は、スライダーか x, y の式の行で決めてください", many.iter().map(|n| crate::expand::screen_name(n)).collect::<Vec<_>>().join(", "))),
        };
        if free.len() < 2 {
            return Err("係数が x, y に依らないので、どこでも同じ根です".into());
        }
        let shown = crate::expand::screen_name(&z);
        let list = spread(&e, &z, row.params).ok_or_else(|| format!("{shown} の多項式ではないので、根の数が決まりません"))?;
        let list: Vec<Expr> = list.into_iter().map(|c| c.unwrap_or(Expr::Num(0.0))).collect();
        let mut coefficients = list.iter().map(|c| row.compile(c, &["x", "y"])).collect::<Result<Vec<_>, _>>()?;
        // 打ち消して消えた、最高次の係数
        let probe = [(0.6180, 1.3247), (-1.7549, 0.4142), (2.2360, -0.7320), (-0.5671, -1.2020)];
        let at = |p: &Program, q: (f64, f64)| -> C {
            let mut out = [ZERO];
            p.eval_batch(&[&[q.0], &[q.1]], &mut out);
            out[0]
        };
        while coefficients.len() > 1 && probe.iter().all(|q| at(&coefficients[coefficients.len() - 1], *q).norm() < 1e-13) {
            coefficients.pop();
        }
        if coefficients.len() < 3 {
            return Err(format!("{shown} の 1 次以下の方程式なので、重根がありません"));
        }
        let real = coefficients.iter().all(|p| probe.iter().all(|q| at(p, *q).im == 0.0));
        let exact = row.params.iter().all(|(n, v)| v.im == 0.0 && v.re.is_finite() || !e.uses_var(n)).then(|| {
            let e = e.substitute(&|v| row.params.get(v).map(|x| Expr::Num(x.re)));
            let (disc, lead) = crate::textbook::resultants::family(&e, &[z.clone(), "x".into(), "y".into()], 0)?;
            let drop = |p: MPoly| MPoly { n: 2, t: p.t.into_iter().map(|(k, c)| (k[1..].to_vec(), c)).collect_tree().into() };
            Some([drop(disc), drop(lead)])
        });
        let steady = list.get(coefficients.len() - 1).is_some_and(|c| !c.uses_var("x") && !c.uses_var("y"));
        Ok(Family { unknown: shown, coefficients, real, steady, exact: exact.flatten() })
    }

    fn degree(&self) -> usize {
        self.coefficients.len() - 1
    }

    /// 点での係数（低い次数から）
    fn at(&self, x: f64, y: f64) -> Vec<C> {
        self.coefficients
            .iter()
            .map(|p| {
                let mut out = [ZERO];
                p.eval_batch(&[&[x], &[y]], &mut out);
                out[0]
            })
            .collect()
    }

    /// 点の全部での係数（点ごとに、低い次数から）
    fn over(&self, points: &[[f64; 2]]) -> Vec<Vec<C>> {
        let (x, y): (Vec<f64>, Vec<f64>) = points.iter().map(|p| (p[0], p[1])).unzip();
        let mut out = vec![Vec::with_capacity(self.coefficients.len()); points.len()];
        let mut one = vec![ZERO; points.len()];
        for p in &self.coefficients {
            p.eval_batch(&[&x, &y], &mut one);
            out.iter_mut().zip(&one).for_each(|(o, v)| o.push(*v));
        }
        out
    }

    fn leads(&self, points: &[[f64; 2]]) -> Vec<C> {
        let (x, y): (Vec<f64>, Vec<f64>) = points.iter().map(|p| (p[0], p[1])).unzip();
        let mut out = vec![ZERO; points.len()];
        self.coefficients[self.degree()].eval_batch(&[&x, &y], &mut out);
        out
    }

    fn discriminants(&self, points: &[[f64; 2]]) -> Vec<C> {
        self.over(points).iter().map(|a| discriminant(a)).collect()
    }
}

/// 判別式（係数は低い次数から）。最高次の係数が 0 でも値が決まる
fn discriminant(a: &[C]) -> C {
    let n = a.len() - 1;
    if n == 2 {
        return a[1] * a[1] - 4.0 * a[2] * a[0];
    }
    if n == 3 {
        let (d, c, b, a) = (a[0], a[1], a[2], a[3]);
        return b * b * c * c - 4.0 * a * c * c * c - 4.0 * b * b * b * d - 27.0 * a * a * d * d + 18.0 * a * b * c * d;
    }
    // f と f′ のシルベスターの行列。1 列目は a と n·a だけなので、a で割って 1 と n
    let m = 2 * n - 1;
    let mut s = vec![vec![ZERO; m]; m];
    for r in 0..n - 1 {
        (0..=n).for_each(|k| s[r][r + k] = a[n - k]);
    }
    for r in 0..n {
        (0..n).for_each(|k| s[n - 1 + r][r + k] = a[n - k] * (n - k) as f64);
    }
    s[0][0] = C::new(1.0, 0.0);
    s[n - 1][0] = C::new(n as f64, 0.0);
    let mut det = C::new(if n * (n - 1) / 2 % 2 == 0 { 1.0 } else { -1.0 }, 0.0);
    for k in 0..m {
        let best = (k..m).max_by(|p, q| s[*p][k].norm().total_cmp(&s[*q][k].norm())).unwrap_or(k);
        if s[best][k] == ZERO {
            return ZERO;
        }
        if best != k {
            s.swap(best, k);
            det = -det;
        }
        det *= s[k][k];
        for r in k + 1..m {
            let f = s[r][k] / s[k][k];
            for c in k..m {
                let v = s[k][c];
                s[r][c] -= f * v;
            }
        }
    }
    det
}

/// 調べる格子。線は、きれいな数の所を外すために半端な分だけずらす
struct Net {
    n: usize,
    lo: [f64; 2],
    step: [f64; 2],
}

impl Net {
    fn new(view: [f64; 6], n: usize) -> Net {
        let side = |a: f64, b: f64| {
            let step = (b - a) * 1.02 / (n as f64 - 2.0);
            (a - 0.01 * (b - a) - 0.618_034 * step, step)
        };
        let ((x, dx), (y, dy)) = (side(view[0], view[1]), side(view[2], view[3]));
        Net { n, lo: [x, y], step: [dx, dy] }
    }

    /// 節の全部（下の行から）
    fn nodes(&self) -> Vec<[f64; 2]> {
        (0..=self.n).flat_map(|j| (0..=self.n).map(move |i| (i, j))).map(|(i, j)| self.at(i as f64, j as f64)).collect()
    }

    /// マス (i,j) の中の、細かい格子
    fn inside(&self, i: usize, j: usize) -> Net {
        const PARTS: usize = 8;
        Net { n: PARTS, lo: self.at(i as f64, j as f64), step: self.step.map(|s| s / PARTS as f64) }
    }

    fn at(&self, i: f64, j: f64) -> [f64; 2] {
        [self.lo[0] + self.step[0] * i, self.lo[1] + self.step[1] * j]
    }

    /// 節の番号
    fn node(&self, i: usize, j: usize) -> usize {
        j * (self.n + 1) + i
    }
}

/// 0 になる所: 格子の辺ごとの点と、マスごとにつないだ線分
struct Zeros {
    /// 横の辺（節 (i,j) から右）・縦の辺（節 (i,j) から上）の上の点（辺の中の割合）
    across: Vec<Option<f64>>,
    up: Vec<Option<f64>>,
    segments: Vec<[[f64; 2]; 2]>,
}

/// まとめて計算する式（点の並び → 値の並び）
type Values<'a> = &'a dyn Fn(&[[f64; 2]]) -> Vec<C>;

/// 格子の線 1 本の上の、調べる区間（節の番号を単位にした長さ）
struct Seek {
    /// 縦の線か
    up: bool,
    line: usize,
    a: f64,
    b: f64,
    /// 両端の値の大きさの、大きい方
    size: f64,
    /// 左の端の値が負か
    low: bool,
}

/// 格子の辺の上の 0。式の計算は 1 点ずつでは遅いので、どの区間も 1 段ずつ一緒に縮める
fn edges(net: &Net, real: bool, v: &[C], f: Values) -> [Vec<Option<f64>>; 2] {
    const G: f64 = 0.618_033_988_749_894_8;
    let n = net.n;
    let node = |up: bool, line: usize, k: usize| if up { net.node(line, k) } else { net.node(k, line) };
    let place = |s: &Seek, u: f64| if s.up { net.at(s.line as f64, u) } else { net.at(u, s.line as f64) };
    let values = |list: &[Seek], u: &dyn Fn(usize) -> f64| f(&list.iter().enumerate().map(|(k, s)| place(s, u(k))).collect::<Vec<_>>());
    let (mut cross, mut touch) = (Vec::new(), Vec::new());
    for up in [false, true] {
        for line in 0..=n {
            let at = |k: usize| v[node(up, line, k)];
            let flips = |k: usize| real && (at(k).re < 0.0) != (at(k + 1).re < 0.0);
            for k in 0..n {
                if flips(k) {
                    cross.push(Seek { up, line, a: k as f64, b: k as f64 + 1.0, size: at(k).norm().max(at(k + 1).norm()), low: at(k).re < 0.0 });
                }
                let near = |k: usize| at(k).norm();
                if k > 0 && near(k) <= near(k - 1) && near(k) <= near(k + 1) && near(k - 1).max(near(k + 1)) > 0.0 && !flips(k - 1) && !flips(k) {
                    touch.push(Seek { up, line, a: k as f64 - 1.0, b: k as f64 + 1.0, size: near(k - 1).max(near(k + 1)), low: false });
                }
            }
        }
    }
    let mut out = [vec![None; (n + 1) * (n + 1)], vec![None; (n + 1) * (n + 1)]];
    let mut put = |s: &Seek, u: f64| {
        let e = (u.floor().max(0.0) as usize).min(n - 1);
        out[usize::from(s.up)][node(s.up, s.line, e)].get_or_insert(u - e as f64);
    };
    // 符号の変わる所: 二分法
    if !cross.is_empty() {
        for _ in 0..48 {
            let mid: Vec<f64> = cross.iter().map(|s| 0.5 * (s.a + s.b)).collect();
            let w = values(&cross, &|k| mid[k]);
            for ((s, m), w) in cross.iter_mut().zip(mid).zip(w) {
                if (w.re < 0.0) == s.low { s.a = m } else { s.b = m }
            }
        }
        let w = values(&cross, &|k| 0.5 * (cross[k].a + cross[k].b));
        // 無限大をまたぐ・飛ぶ所は 0 でない
        cross.iter().zip(w).filter(|(s, w)| w.norm() <= 1e-6 * s.size).for_each(|(s, _)| put(s, 0.5 * (s.a + s.b)));
    }
    // 触れるだけの 0: 底を黄金分割で。底が 0 から離れていると分かった所は、途中でやめる
    let left = |s: &Seek| s.b - G * (s.b - s.a);
    let right = |s: &Seek| s.a + G * (s.b - s.a);
    let mut now: Vec<(f64, f64)> = {
        let (p, q) = (values(&touch, &|k| left(&touch[k])), values(&touch, &|k| right(&touch[k])));
        p.iter().zip(q).map(|(p, q)| (p.norm(), q.norm())).collect()
    };
    for round in 0..60 {
        if touch.is_empty() {
            break;
        }
        let lower: Vec<bool> = now.iter().map(|(p, q)| p < q).collect();
        for ((s, w), low) in touch.iter_mut().zip(&mut now).zip(&lower) {
            if *low {
                s.b = right(s);
                w.1 = w.0;
            } else {
                s.a = left(s);
                w.0 = w.1;
            }
        }
        let w = values(&touch, &|k| if lower[k] { left(&touch[k]) } else { right(&touch[k]) });
        for ((now, w), low) in now.iter_mut().zip(w).zip(&lower) {
            if *low { now.0 = w.norm() } else { now.1 = w.norm() }
        }
        if round == 16 {
            let keep: Vec<bool> = touch.iter().zip(&now).map(|(s, w)| w.0.min(w.1) <= 1e-3 * s.size).collect();
            let mut k = keep.iter();
            touch.retain(|_| *k.next().unwrap_or(&false));
            let mut k = keep.iter();
            now.retain(|_| *k.next().unwrap_or(&false));
        }
    }
    let w = values(&touch, &|k| 0.5 * (touch[k].a + touch[k].b));
    touch.iter().zip(w).filter(|(s, w)| w.norm() <= 1e-10 * s.size).for_each(|(s, _)| put(s, 0.5 * (s.a + s.b)));
    out
}

/// 0 になる所をなぞる。`v` は節の値、`depth` は、線の集まるマスを細かく調べ直した深さ
fn trace(net: &Net, real: bool, v: &[C], f: Values, depth: usize) -> Zeros {
    let n = net.n;
    let [across, up] = edges(net, real, v, f);
    let mut out = Zeros { across, up, segments: Vec::new() };
    for j in 0..n {
        for i in 0..n {
            let p: Vec<[f64; 2]> = out.around(net, i, j).into_iter().map(|e| e.1).collect();
            let far = |a: [f64; 2], b: [f64; 2]| ((a[0] - b[0]) / net.step[0]).hypot((a[1] - b[1]) / net.step[1]);
            // 線が 3 本以上集まるマス（尖った所・交わる所）と、入った線が出て行かないマス（1 つの辺を 2 回横切っている）は、その中だけ細かく
            if (p.len() > 2 || p.len() == 1) && depth < 3 {
                let fine = net.inside(i, j);
                let v = f(&fine.nodes());
                out.segments.extend(trace(&fine, real, &v, f, depth + 1).segments);
                continue;
            }
            match p.as_slice() {
                [a, b] => out.segments.push([*a, *b]),
                [a, b, c] => {
                    let m = [(a[0] + b[0] + c[0]) / 3.0, (a[1] + b[1] + c[1]) / 3.0];
                    out.segments.extend([[*a, m], [*b, m], [*c, m]]);
                }
                // 4 つなら、短くつながる組
                [a, b, c, d] => out.segments.extend(if far(*a, *b) + far(*c, *d) <= far(*b, *c) + far(*d, *a) { [[*a, *b], [*c, *d]] } else { [[*b, *c], [*d, *a]] }),
                _ => {}
            }
        }
    }
    out
}

impl Zeros {
    /// マス (i,j) の辺（下・右・上・左の順。角は左下から左回り）の上の点
    fn around(&self, net: &Net, i: usize, j: usize) -> Vec<(usize, [f64; 2])> {
        let (x, y) = (i as f64, j as f64);
        [
            self.across[net.node(i, j)].map(|s| net.at(x + s, y)),
            self.up[net.node(i + 1, j)].map(|s| net.at(x + 1.0, y + s)),
            self.across[net.node(i, j + 1)].map(|s| net.at(x + s, y + 1.0)),
            self.up[net.node(i, j)].map(|s| net.at(x, y + s)),
        ]
        .into_iter()
        .enumerate()
        .filter_map(|(k, p)| p.map(|p| (k, p)))
        .collect()
    }
}

/// 複素数の値が 0 になる、孤立した点: 格子の底から始めて、実部と虚部を一緒に 0 にする
fn lone(net: &Net, v: &[C], all: Values) -> Vec<[f64; 2]> {
    let f = |x: f64, y: f64| all(&[[x, y]])[0];
    let n = net.n;
    let mut out: Vec<[f64; 2]> = Vec::new();
    for j in 1..n {
        for i in 1..n {
            let here = v[net.node(i, j)].norm();
            let near: Vec<f64> = (0..9).filter(|k| *k != 4).map(|k| v[net.node(i + k % 3 - 1, j + k / 3 - 1)].norm()).collect();
            if !here.is_finite() || near.iter().any(|w| *w < here) {
                continue;
            }
            let size = near.iter().copied().fold(0.0, f64::max);
            let mut p = net.at(i as f64, j as f64);
            for _ in 0..80 {
                let w = f(p[0], p[1]);
                let h = [1e-6 * net.step[0], 1e-6 * net.step[1]];
                let dx = (f(p[0] + h[0], p[1]) - f(p[0] - h[0], p[1])) / (2.0 * h[0]);
                let dy = (f(p[0], p[1] + h[1]) - f(p[0], p[1] - h[1])) / (2.0 * h[1]);
                let det = dx.re * dy.im - dx.im * dy.re;
                if det == 0.0 || !det.is_finite() {
                    break;
                }
                let step = [(w.re * dy.im - w.im * dy.re) / det, (dx.re * w.im - dx.im * w.re) / det];
                p = [p[0] - step[0], p[1] - step[1]];
                if step[0].abs() <= 1e-14 * (1.0 + p[0].abs()) && step[1].abs() <= 1e-14 * (1.0 + p[1].abs()) {
                    break;
                }
            }
            let start = net.at(i as f64, j as f64);
            let near = (0..2).all(|k| (p[k] - start[k]).abs() <= 3.0 * net.step[k]);
            if near && f(p[0], p[1]).norm() <= 1e-9 * size && !out.iter().any(|q| (0..2).all(|k| (p[k] - q[k]).abs() <= 1e-3 * net.step[k])) {
                out.push(p);
            }
        }
    }
    out
}

/// 異なる実根の数（スツルムの列の、±∞ での符号の変わりの差）。係数は低い次数からの実数。重なる所のすぐ近くでは丸めで決まらない
fn count(a: &[C]) -> usize {
    let trim = |mut p: Vec<f64>| {
        let size = p.iter().fold(0.0f64, |m, v| m.max(v.abs()));
        while p.last().is_some_and(|v| v.abs() <= 1e-14 * size) {
            p.pop();
        }
        p
    };
    let p = trim(a.iter().map(|c| c.re).collect());
    let d: Vec<f64> = p.iter().enumerate().skip(1).map(|(k, v)| k as f64 * v).collect();
    let mut chain = vec![p, d];
    while let [.., p, q] = chain.as_slice() {
        if q.len() < 2 {
            break;
        }
        let size = p.iter().fold(0.0f64, |m, v| m.max(v.abs()));
        let mut r = p.clone();
        while r.len() >= q.len() {
            let f = r[r.len() - 1] / q[q.len() - 1];
            let shift = r.len() - q.len();
            q.iter().enumerate().for_each(|(k, v)| r[k + shift] -= f * v);
            r.pop();
        }
        if r.iter().all(|v| v.abs() <= 1e-13 * size) {
            break;
        }
        let r = trim(r.into_iter().map(|v| -v).collect());
        chain.push(r);
    }
    let changes = |far: f64| {
        let signs: Vec<bool> = chain.iter().filter_map(|p| p.last().map(|v| (v * if p.len() % 2 == 0 { far } else { 1.0 }) > 0.0)).collect();
        signs.windows(2).filter(|w| w[0] != w[1]).count()
    };
    changes(-1.0).saturating_sub(changes(1.0))
}

/// 線で分かれた所（節ごとの番号）と、番号ごとの、線からいちばん遠い節・節の数。`number`（節ごとの実根の数）が違う節は、いつも別の所
fn parts(net: &Net, walls: [&Zeros; 2], number: &[usize]) -> (Vec<usize>, Vec<(usize, usize)>) {
    let n = net.n;
    let all = (n + 1) * (n + 1);
    let next = |k: usize| -> [Option<(usize, bool)>; 4] {
        let (i, j) = (k % (n + 1), k / (n + 1));
        let open = |e: usize, flat: bool| walls.iter().all(|z| if flat { z.across[e].is_none() } else { z.up[e].is_none() });
        let same = |m: usize, open: bool| (m, open && number[m] == number[k]);
        [
            (i < n).then(|| same(k + 1, open(k, true))),
            (i > 0).then(|| same(k - 1, open(k - 1, true))),
            (j < n).then(|| same(k + n + 1, open(k, false))),
            (j > 0).then(|| same(k - n - 1, open(k - n - 1, false))),
        ]
    };
    // 線か端までの歩数
    let mut far = vec![usize::MAX; all];
    let mut queue: std::collections::VecDeque<usize> = (0..all).filter(|k| next(*k).iter().any(|e| e.is_none_or(|e| !e.1))).collect();
    queue.iter().for_each(|k| far[*k] = 0);
    while let Some(k) = queue.pop_front() {
        for (m, _) in next(k).into_iter().flatten() {
            if far[m] == usize::MAX {
                far[m] = far[k] + 1;
                queue.push_back(m);
            }
        }
    }
    // 札は、できれば画面の縁から離れた所に
    let inner = |k: usize| [k % (n + 1), k / (n + 1)].iter().all(|c| *c * 6 >= n && *c * 6 <= 5 * n);
    let mut mark = vec![usize::MAX; all];
    let mut list = Vec::new();
    for start in 0..all {
        if mark[start] != usize::MAX {
            continue;
        }
        let (mut best, mut size, mut stack) = (start, 0, vec![start]);
        mark[start] = list.len();
        while let Some(k) = stack.pop() {
            size += 1;
            if (inner(k), far[k]) > (inner(best), far[best]) {
                best = k;
            }
            for (m, _) in next(k).into_iter().flatten().filter(|e| e.1) {
                if mark[m] == usize::MAX {
                    mark[m] = list.len();
                    stack.push(m);
                }
            }
        }
        list.push((best, size));
    }
    (mark, list)
}

/// 根（先頭の 0 の係数を除いた次数だけ）
fn roots(a: &[C]) -> Option<Vec<C>> {
    let mut a = a.to_vec();
    while a.len() > 1 && a[a.len() - 1] == ZERO {
        a.pop();
    }
    if a.len() < 2 { Some(Vec::new()) } else { super::braids::roots_of(&a) }
}

/// 重なる 2 根の場所（いちばん近い 2 本の真ん中）
fn double(a: &[C]) -> Option<C> {
    let z = roots(a)?;
    let mut best: Option<(f64, C)> = None;
    for i in 0..z.len() {
        for j in 0..i {
            let d = (z[i] - z[j]).norm();
            if best.is_none_or(|b| d < b.0) {
                best = Some((d, 0.5 * (z[i] + z[j])));
            }
        }
    }
    best.map(|b| b.1)
}

fn power_text(k: usize) -> String {
    format!("{k} 次")
}

fn picture(row: &Row, f: &Family, surface: bool) -> Result<Scene, String> {
    let n = f.degree();
    let z = &f.unknown;
    let mut s = Scene::new(format!("{z} の {}方程式の、重根をもつ所（(x, y) 平面への射影）", power_text(n)));
    if !row.draw {
        return Ok(s);
    }
    let never = f.exact.as_ref().is_some_and(|e| e[0].is_zero());
    let net = Net::new(row.view, if row.coarse { 80 } else { 240 });
    let all = f.over(&net.nodes());
    let (dv, lv): (Vec<C>, Vec<C>) = all.iter().map(|a| (discriminant(a), a[n])).unzip();
    let fold = trace(&net, f.real, &dv, &|p| f.discriminants(p), 0);
    let gone = trace(&net, f.real, &lv, &|p| f.leads(p), 0);
    let top = dv.iter().map(|v| v.norm()).filter(|v| v.is_finite()).fold(0.0, f64::max);
    if never || top == 0.0 || f.exact.is_none() && dv.iter().zip(&all).all(|(v, a)| {
        let size = a.iter().map(|c| c.norm()).fold(0.0, f64::max);
        !v.re.is_finite() || v.norm() <= 1e-12 * size.powi(2 * n as i32 - 2)
    }) {
        return Err("判別式がいつも 0 で、どの (x, y) でも根が重なっています（重なった因子を 1 つにした式にしてください）".into());
    }
    // 3D の影は、見えている箱の床に（面に埋もれないように）
    let floor = if row.flat { 0.0 } else { row.view[4] };
    let place = |p: [f64; 2]| row.place(&[p[0], p[1], floor]);
    let lines = |z: &Zeros| -> Vec<P3> { z.segments.iter().flat_map(|[a, b]| [place(*a), place(*b), BREAK]).collect() };
    // 所ごとの実根の数
    let mut counts: Vec<usize> = Vec::new();
    if f.real {
        let nodes: Vec<usize> = all.iter().map(|a| count(a)).collect();
        let (mark, list) = parts(&net, [&fold, &gone], &nodes);
        let number: Vec<usize> = list.iter().map(|(k, _)| nodes[*k]).collect();
        // 画面の 1/400 より小さい所には、札を付けない
        let big = |k: usize| list[k].1 * 400 >= (net.n + 1) * (net.n + 1);
        counts = (0..list.len()).filter(|k| big(*k)).map(|k| number[k]).collect();
        counts.sort_unstable();
        counts.dedup();
        if row.flat {
            let mut fills: Vec<Vec<P3>> = vec![Vec::new(); n + 1];
            paint(&net, [&fold, &gone], &mark, &mut |k, poly| {
                (1..poly.len().saturating_sub(1)).for_each(|j| fills[number[k].min(n)].extend([place(poly[0]), place(poly[j]), place(poly[j + 1])]));
            });
            for (c, t) in fills.iter().enumerate().filter(|x| !x.1.is_empty()) {
                s.fill(Layer::new(Role::Main, t).tone(c as u8 + 1).named(&format!("実根が {c} 個")));
            }
        }
        for (k, (best, _)) in list.iter().enumerate().filter(|x| big(x.0)) {
            let p = net.at((best % (net.n + 1)) as f64, (best / (net.n + 1)) as f64);
            s.labels.push(Label { at: place(p), text: format!("実根 {}", number[k]), role: Role::Main });
        }
    }
    let (fold_line, gone_line) = (lines(&fold), lines(&gone));
    if !fold_line.is_empty() {
        s.line(Layer::new(Role::Result, &fold_line).named("重根（判別式 = 0）"));
    }
    if !gone_line.is_empty() {
        s.line(Layer::new(Role::Warn, &gone_line).named("根が無限遠へ（最高次の係数 = 0）"));
    }
    if !row.flat && f.real && surface {
        // 面の折り返す線（重なった根の高さ）
        let mut top: Vec<P3> = Vec::new();
        for [a, b] in &fold.segments {
            let up = |p: [f64; 2]| double(&f.at(p[0], p[1])).filter(|z| z.im.abs() <= 1e-5 * (1.0 + z.re.abs()) && (row.view[4]..=row.view[5]).contains(&z.re)).map(|z| row.place(&[p[0], p[1], z.re]));
            if let (Some(p), Some(q)) = (up(*a), up(*b)) {
                top.extend([p, q, BREAK]);
            }
        }
        if !top.is_empty() {
            s.line(Layer::new(Role::Result, &top).named("曲面の折り返し"));
        }
    }
    let (fold_points, gone_points) = if f.real { (Vec::new(), Vec::new()) } else { (lone(&net, &dv, &|p| f.discriminants(p)), lone(&net, &lv, &|p| f.leads(p))) };
    let dots = |v: &[[f64; 2]]| v.iter().map(|p| place(*p)).collect::<Vec<_>>();
    if !fold_points.is_empty() {
        s.point(Layer::new(Role::Result, &dots(&fold_points)).named("重根（判別式 = 0）"));
    }
    if !gone_points.is_empty() {
        s.point(Layer::new(Role::Warn, &dots(&gone_points)).named("根が無限遠へ（最高次の係数 = 0）"));
    }
    // 文（行の数はいつも同じ）
    let told = |p: &MPoly| crate::textbook::resultants::text(p, &names());
    let listed = |v: &[[f64; 2]]| {
        let shown: Vec<String> = v.iter().take(6).map(|p| format!("({}, {})", num(p[0]), num(p[1]))).collect();
        format!("{}{}", shown.join("、"), if v.len() > 6 { format!(" ほか {} 個", v.len() - 6) } else { String::new() })
    };
    let seen = |z: &Zeros, p: &[[f64; 2]]| match (z.segments.is_empty(), p.is_empty()) {
        (false, true) => Some("線".to_string()),
        (false, false) => Some(format!("線と点 {}", listed(p))),
        (true, false) => Some(format!("点 {}", listed(p))),
        _ => None,
    };
    const NOWHERE: &str = "は、見えている範囲には見つかりません";
    s.note(match &f.exact {
        Some([d, _]) if d.as_constant().is_some() => format!("重根をもつ所: 判別式がいつも {} なので、ありません", told(d)),
        Some([d, _]) => seen(&fold, &fold_points).map_or_else(|| format!("重根をもつ所（判別式 {} = 0）{NOWHERE}", told(d)), |s| format!("重根をもつ所: 判別式 {} = 0 の{s}", told(d))),
        None => seen(&fold, &fold_points).map_or_else(|| format!("重根をもつ所（判別式 = 0）{NOWHERE}（数値の近似）"), |s| format!("重根をもつ所（判別式 = 0。数値の近似）: {s}")),
    });
    let away = "この上では次数が下がり、根が無限遠へ発散する";
    s.note(match &f.exact {
        Some([_, a]) if a.as_constant().is_some() => format!("最高次の係数がいつも {} なので、無限遠へ発散する根はありません", told(a)),
        Some([_, a]) => seen(&gone, &gone_points).map_or_else(|| format!("最高次の係数 {} = 0 の所{NOWHERE}", told(a)), |s| format!("最高次の係数 {} = 0 の{s}: {away}", told(a))),
        None if f.steady => format!("最高次の係数がいつも {} なので、無限遠へ発散する根はありません", complex(lv[0])),
        None => seen(&gone, &gone_points).map_or_else(|| format!("最高次の係数が 0 の所{NOWHERE}（数値の近似）"), |s| format!("最高次の係数が 0 の所（数値の近似）の{s}: {away}")),
    });
    s.note(if f.real {
        let list: Vec<String> = counts.iter().map(|c| format!("{c} 個")).collect();
        format!("見えている範囲の、異なる実根の数: {}。複素数まで数えると、どちらの線の外でも異なる根が {n} 個で、重なる所の上では {n} 個より少なくなる", list.join("・"))
    } else {
        format!("係数が複素数なので、判別式 = 0 は実部と虚部の 2 つの条件。その外では、異なる根がいつも {n} 個")
    });
    // つかめる点と、その上の根
    let at = AT.map(|k| row.settings.number(k, 1.0));
    s.point(Layer::new(Role::Main, &[place(at)]));
    s.handles.push(InputPoint { at: place(at), write: [Write::Setting(AT[0].into()), Write::Setting(AT[1].into()), Write::None], within: None });
    s.note(over(f, at));
    Ok(s)
}

/// 点の上の根の文（いつも 1 行）
fn over(f: &Family, at: [f64; 2]) -> String {
    let n = f.degree();
    let head = format!("点 (x, y) = ({}, {}) では、", num(at[0]), num(at[1]));
    let a = f.at(at[0], at[1]);
    if a.iter().any(|c| !c.re.is_finite() || !c.im.is_finite()) {
        return format!("{head}係数の値がありません");
    }
    // 有理数の多項式なら、線の上かを厳密に
    let zero = |k: usize| -> Option<bool> {
        let e = f.exact.as_ref()?;
        let v = [rat_of_literal(at[0])?, rat_of_literal(at[1])?];
        let sum = e[k].t.iter().fold(Rat::ZERO, |s, (p, c)| s + (0..2).fold(c.clone(), |t, i| (0..p[i]).fold(t, |t, _| t * v[i].clone())));
        Some(sum == Rat::ZERO)
    };
    let mut a = a;
    if zero(1) == Some(true) {
        a[n] = ZERO;
    }
    while a.len() > 1 && a[a.len() - 1] == ZERO {
        a.pop();
    }
    let d = a.len() - 1;
    if d == 0 {
        return format!("{head}{}", if a[0] == ZERO { "式がいつも 0 になり、どの数も根です" } else { "根がありません（根は全部、無限遠）" });
    }
    let Some(z) = roots(&a) else { return format!("{head}根を求められませんでした") };
    // 近い根をまとめる（重なった根は、倍精度では √ε ほど離れて求まる）
    let size = z.iter().map(|z| z.norm()).fold(0.0, f64::max).max(1e-300);
    let own = discriminant(&a);
    let flat = 1e-13 * a.iter().map(|c| c.norm()).fold(0.0, f64::max).powi(2 * d as i32 - 2);
    let merged = if d < 2 { false } else { (if d == n { zero(0) } else { None }).unwrap_or(own.norm() <= flat) };
    let mut groups: Vec<(C, usize)> = Vec::new();
    for w in &z {
        match groups.iter_mut().find(|g| merged && (g.0 - w).norm() <= 1e-4 * size) {
            Some(g) => *g = ((g.0 * g.1 as f64 + w) / (g.1 + 1) as f64, g.1 + 1),
            None => groups.push((*w, 1)),
        }
    }
    groups.sort_by(|p, q| (p.0.re - q.0.re).abs().le(&(1e-9 * size)).then(|| p.0.im.total_cmp(&q.0.im)).unwrap_or(p.0.re.total_cmp(&q.0.re)));
    let shown: Vec<String> = groups.iter().map(|(w, k)| format!("{}{}", complex(C::new(if w.re.abs() < 1e-7 * size { 0.0 } else { w.re }, if w.im.abs() < 1e-7 * size { 0.0 } else { w.im })), if *k > 1 { format!("（{k} 重）") } else { String::new() })).collect();
    let real = groups.iter().filter(|g| g.0.im.abs() <= 1e-7 * size).count();
    let lost = if d < n { format!("次数が {d} に下がり（根 {} 個が無限遠）、", n - d) } else { String::new() };
    format!("{head}{lost}{} = {}: 重複こみ {d} 個・異なる根 {} 個・実根 {real} 個", f.unknown, shown.join(", "), groups.len())
}

/// 線で切ったマスを、所の番号ごとの多角形に
fn paint(net: &Net, walls: [&Zeros; 2], mark: &[usize], put: &mut dyn FnMut(usize, &[[f64; 2]])) {
    let n = net.n;
    for j in 0..n {
        let mut i = 0;
        while i < n {
            let cell = |i: usize| -> Option<usize> {
                let own = mark[net.node(i, j)];
                let whole = walls.iter().all(|z| z.around(net, i, j).is_empty());
                (whole && [(i + 1, j), (i + 1, j + 1), (i, j + 1)].iter().all(|(a, b)| mark[net.node(*a, *b)] == own)).then_some(own)
            };
            let (x, y) = (i as f64, j as f64);
            // 切れないマスは、横に続く分を 1 枚に
            if let Some(own) = cell(i) {
                let mut to = i + 1;
                while to < n && cell(to) == Some(own) {
                    to += 1;
                }
                put(own, &[net.at(x, y), net.at(to as f64, y), net.at(to as f64, y + 1.0), net.at(x, y + 1.0)]);
                i = to;
                continue;
            }
            let cuts: Vec<(usize, [f64; 2])> = walls.iter().flat_map(|z| z.around(net, i, j)).collect();
            let corner = [(i, j), (i + 1, j), (i + 1, j + 1), (i, j + 1)];
            let at = |k: usize| net.at(corner[k % 4].0 as f64, corner[k % 4].1 as f64);
            if let [(a, p), (b, q)] = cuts.as_slice() {
                let (a, p, b, q) = if a <= b { (*a, *p, *b, *q) } else { (*b, *q, *a, *p) };
                if a != b {
                    for (from, to, first, last) in [(a + 1, b, p, q), (b + 1, a + 4, q, p)] {
                        let mut poly = vec![first];
                        poly.extend((from..=to).map(at));
                        poly.push(last);
                        put(mark[net.node(corner[from % 4].0, corner[from % 4].1)], &poly);
                    }
                }
            }
            i += 1;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn c(v: &[f64]) -> Vec<C> {
        v.iter().map(|x| C::new(*x, 0.0)).collect()
    }

    /// 決まった根の多項式の判別式は、a^{2n−2}Π(r_i−r_j)²
    #[test]
    fn discriminants_of_known_roots() {
        for (lead, r) in [(1.0, vec![1.0, 4.0]), (2.0, vec![1.0, 2.0, -1.0]), (3.0, vec![0.5, 1.0, 2.0, -1.0]), (-1.5, vec![0.0, 1.0, -2.0, 3.0, 0.5])] {
            let mut p = vec![C::new(lead, 0.0)];
            for x in &r {
                let mut next = vec![ZERO; p.len() + 1];
                for (k, v) in p.iter().enumerate() {
                    next[k + 1] += v;
                    next[k] -= v * x;
                }
                p = next;
            }
            let mut want = f64::powi(lead, 2 * r.len() as i32 - 2);
            for i in 0..r.len() {
                (0..i).for_each(|j| want *= f64::powi(r[i] - r[j], 2));
            }
            let got = discriminant(&p);
            assert!((got.re - want).abs() < 1e-9 * want.abs() && got.im == 0.0, "{r:?}: {got} {want}");
        }
        // 最高次の係数が 0 の 2 次式は b²、4 次式は 3 次の判別式 × a₃²
        assert_eq!(discriminant(&c(&[5.0, 3.0, 0.0])).re, 9.0);
        let four = discriminant(&c(&[2.0, -3.0, 0.0, 1.0, 0.0])).re;
        assert!(four.abs() < 1e-9, "z³ − 3z + 2 は 2 重根: {four}");
        let four = discriminant(&c(&[1.0, -3.0, 0.0, 2.0, 0.0])).re;
        let three = discriminant(&c(&[1.0, -3.0, 0.0, 2.0])).re;
        assert!((four - 4.0 * three).abs() < 1e-9 * four.abs(), "{four} {three}");
    }

    /// 実根の数を、根を決めた多項式で
    #[test]
    fn real_roots_are_counted() {
        for (a, want) in [
            (&[1.0, 0.0, 1.0][..], 0),
            (&[-1.0, 0.0, 1.0], 2),
            (&[2.0, -2.0, 0.0, 1.0], 1),
            (&[1.0, -3.0, 0.0, 1.0], 3),
            (&[4.0, 0.0, -5.0, 0.0, 1.0], 4),
            (&[4.0, 0.0, 5.0, 0.0, 1.0], 0),
            (&[-4.0, 0.0, 3.0, 0.0, 1.0], 2),
            (&[-1.0, 0.0, 0.0, 0.0, 0.0, 1.0], 1),
            (&[3.0, 2.0, 0.0], 1),
        ] {
            assert_eq!(count(&c(a)), want, "{a:?}");
            assert_eq!(count(&c(&a.iter().map(|v| -2.0 * v).collect::<Vec<_>>())), want, "{a:?} の −2 倍");
        }
    }

    /// 触れるだけの 0 も、符号の変わる 0 も見つける。無限大は 0 でない
    #[test]
    fn zeros_on_a_line() {
        // どの横の線の上でも同じ式
        let net = Net { n: 10, lo: [0.0, 0.0], step: [1.0, 1.0] };
        let line = |g: &dyn Fn(f64) -> f64| {
            let f = |p: &[[f64; 2]]| p.iter().map(|p| C::new(g(p[0]), 0.0)).collect::<Vec<_>>();
            let [across, _] = edges(&net, true, &f(&net.nodes()), &f);
            let found: Vec<Vec<f64>> = (0..=10).map(|j| (0..10).filter_map(|i| across[net.node(i, j)].map(|s| ((i as f64 + s) * 1e6).round() / 1e6)).collect()).collect();
            assert!(found.iter().all(|v| *v == found[0]));
            found[0].clone()
        };
        assert_eq!(line(&|s| s - 3.25), vec![3.25]);
        assert_eq!(line(&|s| (s - 3.25).powi(2)), vec![3.25]);
        assert_eq!(line(&|s| (s - 3.25).powi(2) + 1e-3), Vec::<f64>::new());
        assert_eq!(line(&|s| 1.0 / (s - 3.25)), Vec::<f64>::new());
    }
}
