//! 見せ方ごとの図と文

use fieldnum::complex_zeros::above::{self, Rule, Table};
use fieldnum::complex_zeros::far;
use fieldnum::complex_zeros::poly::Poly;
use fieldnum::complex_zeros::shapes::{self, Fill, Grid};
use fieldnum::complex_zeros::sheets::{self, Point, Solve};
use fieldnum::complex_zeros::tangent::{self, turned};
use fieldnum::complex_zeros::{flat, settled, z, Field, Turned, Z};

use super::{decimal, limit, number, ports, tuple, Target, AGAIN, ANGLE, POINT, TABLES, WINDOW};
use crate::complex_shadow::seen::{Seen, State};
use crate::scene::{Arrow, InputPoint, Label, Layer, Palette, Role, Scene, Write, BREAK, P3};
use crate::views::Row;

/// 出来た図。`under` なら、今までの図の上に重ねる
pub(super) struct Drawn {
    pub scene: Scene,
    pub under: bool,
}

/// 終わった細かさと、平面ごとの表、調べ直した点の数とそのうち解の見つかった数
pub(super) type Made = (usize, Vec<Table>, [usize; 2]);

/// 塗りと、標本からの塗りなら調べ直した点の数・解の見つかった数
type Filled = (Vec<Fill>, [usize; 2]);

/// 覚えておく表の数
const KEPT: usize = 6;

/// 写す道具と、表示範囲
pub(super) struct Board<'a, 'b> {
    pub(super) row: &'a Row<'b>,
    view: crate::mesh::View,
    lo: f64,
    hi: f64,
    pub(super) half: f64,
}

impl Board<'_, '_> {
    fn new<'a, 'b>(row: &'a Row<'b>) -> Board<'a, 'b> {
        let v = &row.view[..if row.flat { 4 } else { 6 }];
        let lo = v.iter().step_by(2).copied().fold(f64::INFINITY, f64::min);
        let hi = v.iter().skip(1).step_by(2).copied().fold(f64::NEG_INFINITY, f64::max);
        Board { row, view: row.space.view(0.0), lo, hi, half: lo.abs().max(hi.abs()) }
    }

    /// 実の座標の点の像
    pub(super) fn put(&self, q: &[f64]) -> P3 {
        let own: Vec<f64> = (0..self.row.space.dims).map(|k| q.get(k).copied().unwrap_or(0.0)).collect();
        let mut p = self.view.apply(&own);
        if self.row.flat {
            p[2] = 0.0;
        }
        p
    }

    pub(super) fn at(&self, p: &[Z]) -> P3 {
        self.put(&flat(p))
    }

    /// 実部だけの点（`side` が 1 なら、虚部だけの点）
    fn part(&self, p: &[f64], side: usize) -> P3 {
        self.put(&p.iter().flat_map(|x| if side == 0 { [*x, 0.0] } else { [0.0, *x] }).collect::<Vec<_>>())
    }

    pub(super) fn step(&self) -> f64 {
        // 半幅が 2〜5 個に分かれる 1・2・5 × 10ⁿ
        let raw = self.half / 4.0;
        let p = 10f64.powf(raw.log10().floor());
        [1.0, 2.0, 5.0, 10.0].iter().map(|k| k * p).find(|s| *s >= raw * 0.999).unwrap_or(raw)
    }

    fn setting(&self, k: usize, default: f64) -> f64 {
        let v = self.row.settings.number(POINT[k], default);
        if v.is_finite() { v } else { default }
    }

    /// 画面の軸が元の座標そのもののとき、点をつかんで ⚙ の値を書き換える
    pub(super) fn handle(&self, at: P3, keys: &dyn Fn(usize) -> Option<usize>) -> Option<InputPoint> {
        let write = self.view.rows.each_ref().map(|(c, r)| {
            let on: Vec<usize> = (0..r.len()).filter(|k| r[*k].abs() > 1e-12).collect();
            if self.view.hidden.is_empty() && *c == 0.0 && on.len() == 1 && r[on[0]] == 1.0 { keys(on[0]).map_or(Write::None, |k| Write::Setting(POINT[k].into())) } else { Write::None }
        });
        let write = if self.row.flat { [write[0].clone(), write[1].clone(), Write::None] } else { write };
        write.iter().any(|w| *w != Write::None).then_some(InputPoint { at, write, within: None })
    }
}

pub(super) fn runs(list: impl IntoIterator<Item = [P3; 2]>) -> Vec<P3> {
    list.into_iter().flat_map(|[a, b]| [a, b, BREAK]).collect()
}

/// 網の面の三角形
pub(super) fn faces(b: &Board, list: &[[Point; 3]]) -> Vec<P3> {
    list.iter().flatten().map(|p| b.at(p)).collect()
}

pub(super) fn scene(row: &Row, t: &Target, mode: &str) -> Drawn {
    let b = Board::new(row);
    let own = |scene| Drawn { scene, under: false };
    match mode {
        "cut" => own(cut(&b, t)),
        "re" => own(shadow(&b, t, 0)),
        "im" => own(shadow(&b, t, 1)),
        "size" => own(size(&b, t)),
        "way" => way(&b, t),
        "solve" => own(solve(&b, t)),
        "parts" => own(super::local::parts(&b, t)),
        "normal" => own(super::local::normal(&b, t)),
        "cone" => own(super::local::cone(&b, t)),
        "tube" => own(super::tube::scene(&b, t)),
        _ => own(infinity(&b, t)),
    }
}

/// 「z = x + iu, w = y + iv」
fn split_text(t: &Target) -> String {
    t.faces().iter().enumerate().map(|(k, f)| format!("{f} = {} + i{}", t.names[0][k], t.names[1][k])).collect::<Vec<_>>().join(", ")
}

pub(super) fn solver(t: &Target) -> &dyn Solve {
    match &t.poly {
        Some(p) => p,
        None => &t.written,
    }
}

// ---------------------------------------------------------------------------
// 実の断面
// ---------------------------------------------------------------------------

type Real<'a> = Box<dyn Fn(&[f64]) -> f64 + 'a>;

fn lifted(p: &[f64]) -> Vec<Z> {
    p.iter().map(|x| z(*x, 0.0)).collect()
}

/// 有理数の係数の式を、小数の係数に
fn rounded(p: &crate::exact::mpoly::MPoly) -> Poly {
    Poly::new(p.n, p.t.iter().map(|(e, c)| (e.clone(), z(c.to_f64().value(), 0.0))))
}

/// 虚部 0 の所での等式。実数の等式 1 本なら 1 つ、実部と虚部の 2 本なら 2 つ
fn real_sides(t: &Target) -> Vec<Real<'_>> {
    if let Some(p) = t.poly.as_ref().and_then(Poly::real) {
        // 重なった因子は 1 つに（符号が変わらない線を見落とさない）
        let p = t.exact.as_ref().and_then(ports::squarefree).map_or(p, |q| rounded(&q));
        return vec![Box::new(move |x| p.value(&lifted(x)).re)];
    }
    let f = t.field();
    if f.real() {
        return vec![Box::new(move |x| f.value(&lifted(x)).re)];
    }
    let spots: Vec<Z> = (0..40).map(|k| f.value(&(0..t.n()).map(|j| z(2.0 * (1.3 * k as f64 + 2.1 * j as f64 + 0.4).sin(), 0.0)).collect::<Vec<_>>())).filter(|v| v.is_finite()).collect();
    let none = |part: &dyn Fn(&Z) -> f64| !spots.is_empty() && spots.iter().all(|v| part(v).abs() <= 1e-12 * v.abs().max(1.0));
    let (re, im): (Real, Real) = (Box::new(move |x| f.value(&lifted(x)).re), Box::new(move |x| f.value(&lifted(x)).im));
    if none(&|v| v.im) {
        vec![re]
    } else if none(&|v| v.re) {
        vec![im]
    } else {
        vec![re, im]
    }
}

/// 実の断面の線・面・点
struct Section {
    lines: Vec<[Vec<f64>; 2]>,
    faces: Vec<[Vec<f64>; 3]>,
    points: Vec<Vec<f64>>,
}

fn section(b: &Board, t: &Target, known: Option<&Seen>) -> Section {
    let sides = real_sides(t);
    let mut out = Section { lines: Vec::new(), faces: Vec::new(), points: known.map_or(Vec::new(), Seen::points) };
    let fine = |a: usize, c: usize| if b.row.coarse { c } else { a };
    match (t.n(), &sides[..]) {
        (2, [f]) => {
            let g = Grid { from: [b.lo; 2], to: [b.hi; 2], across: fine(161, 81), up: fine(161, 81) };
            out.lines = shapes::contour(&g, &|p| f(&p)).into_iter().map(|s| s.map(|p| p.to_vec())).collect();
        }
        (2, _) => {
            if known.is_none_or(|k| k.state == State::Unknown) {
                // 実部と虚部の 2 本: 点だけ。標本から探す
                let turn = Turned(t.field());
                out.points = above::all(&turn, &[0.0; 2], &above::starts(2, b.half, 5), b.half * 1.5).into_iter().map(|p| p.iter().map(|x| -x).collect()).collect();
            }
        }
        (_, sides) => {
            let made = shapes::surface([b.lo; 3], [b.hi; 3], fine(36, 20), &|p| sides[0](&p));
            match sides.get(1) {
                None => out.faces = made.into_iter().map(|f| f.map(|p| p.to_vec())).collect(),
                // 2 本なら、面の上の線
                Some(g) => {
                    for f in made {
                        let v = f.map(|p| g(&p));
                        let ends: Vec<Vec<f64>> = [(0, 1), (1, 2), (2, 0)].into_iter().filter(|(i, j)| (v[*i] >= 0.0) != (v[*j] >= 0.0)).map(|(i, j)| { let s = v[i] / (v[i] - v[j]); (0..3).map(|k| f[i][k] + (f[j][k] - f[i][k]) * s).collect() }).collect();
                        if let Ok(e) = <[Vec<f64>; 2]>::try_from(ends) {
                            out.lines.push(e);
                        }
                    }
                }
            }
        }
    }
    out.points.retain(|p| p.iter().all(|x| (b.lo..=b.hi).contains(x)));
    out
}

/// 実の断面を図に足す
fn put_section(b: &Board, s: &Section, role: Role, out: &mut Scene) {
    let name = "実の断面（虚部 0）";
    out.line(Layer::new(role, &runs(s.lines.iter().map(|l| [b.part(&l[0], 0), b.part(&l[1], 0)]))).named(name));
    if !s.faces.is_empty() {
        out.fill(Layer::new(role, &s.faces.iter().flatten().map(|p| b.part(p, 0)).collect::<Vec<_>>()).named(name));
    }
    out.point(Layer::new(Role::Closed, &s.points.iter().map(|p| b.part(p, 0)).collect::<Vec<_>>()));
}

/// 虚部が 0 でない解の例
fn example(b: &Board, t: &Target) -> Option<Vec<Z>> {
    let f = t.field();
    let rule = t.poly.as_ref().and_then(Rule::of);
    let k = b.half;
    let spots = [[0.0; 3], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [2.0, 0.0, 0.0], [1.0, 1.0, 1.0], [0.5 * k, 0.2 * k, 0.1 * k], [-0.4 * k, 0.3 * k, 0.2 * k]];
    spots.iter().find_map(|p| {
        let p = &p[..t.n()];
        let q = match &rule {
            Some(r) => r.least(p)?,
            None => above::found(f, p, &above::starts(t.n(), 2.0 * k, 3), 2.0 * k)?,
        };
        (q.iter().map(|x| x * x).sum::<f64>().sqrt() > 1e-6).then(|| p.iter().zip(&q).map(|(x, y)| z(*x, *y)).collect())
    })
}

pub(super) fn named_point(t: &Target, p: &[Z]) -> String {
    let names = t.faces();
    format!("({}) = {}", names.join(", "), tuple(p.iter().map(|c| number(*c))))
}

fn section_words(t: &Target, s: Option<&Seen>) -> String {
    let at = format!("虚部を全部 0 にした点（{}）", split_text(t));
    match s {
        Some(s) if s.state == State::Empty => format!("実の断面: 空（式で確かめた）。{at}は 1 つも無い"),
        Some(s) if s.state == State::Found => format!("実の断面: {}。{at}の全部", s.words),
        _ => format!("実の断面: 標本の点から描いた線と点。{at}。図に無い所が空だとは確かめていない"),
    }
}

fn cut(b: &Board, t: &Target) -> Scene {
    let known = t.parts(b.row).map(|p| p.section());
    let mut out = Scene::new("複素の零点の集合の、実の断面");
    put_section(b, &section(b, t, known.as_ref()), Role::Main, &mut out);
    out.note(section_words(t, known.as_ref()));
    out.note(match example(b, t) {
        Some(p) => format!("複素の点は、この断面のほかにもある: 例 {}", named_point(t, &p)),
        None => "虚部が 0 でない点は、調べた標本では見つからなかった（無いとは言えない）".into(),
    });
    out
}

// ---------------------------------------------------------------------------
// 影と、虚部の大きさ
// ---------------------------------------------------------------------------

/// 点ごとの値の決め方
enum Source<'a> {
    /// 条件の式（値は 1 つだけ）
    Shade(&'a Seen),
    /// 式で解いた虚部の大きさ
    Rule(&'a Rule),
    /// 標本から
    Samples(&'a dyn Field),
}

pub(super) fn length(q: &[f64]) -> f64 {
    q.iter().map(|x| x * x).sum::<f64>().sqrt()
}

/// 塗る平面 1 枚: 2 つの数 → 文字の数だけの座標
type Plane = Box<dyn Fn([f64; 2]) -> Vec<f64>>;

/// 平面ごとの塗り
fn filled(b: &Board, n: usize, planes: &[Plane], from: &Source, reach: f64, what: &str) -> Filled {
    let grid = |m: usize| Grid { from: [b.lo; 2], to: [b.hi; 2], across: m, up: m };
    let exact = |p: &[f64]| match from {
        Source::Shade(s) => s.holds(p).then_some(0.0),
        Source::Rule(r) => r.least(p).map(|q| length(&q)).filter(|l| *l <= reach),
        Source::Samples(_) => None,
    };
    let Source::Samples(f) = from else {
        let m = match (b.row.coarse, n) { (false, 2) => 129, (true, 2) => 65, (false, _) => 65, _ => 33 };
        let g = grid(m);
        let fills = planes
            .iter()
            .map(|to| {
                let v: Vec<Option<f64>> = (0..m * m).map(|k| exact(&to(g.at(k % m, k / m)))).collect();
                shapes::fill(&g, &v, &mut |p, _| exact(&to(p)))
            })
            .collect();
        return (fills, [0; 2]);
    };
    let again = b.row.settings.on(AGAIN, false);
    // 粗い表から始めて、時間の中で倍ずつ細かくする。次の頼みは、覚えた表から続ける
    // 実の等式 1 つ（|z|² + |w|² = 4 など）は、点の上の解が曲線に並び、その中を滑って一番小さいものを探すので 1 点が重い。
    // 着く先はほとんど同じなので、粗い表と少ない出発の点から始める
    let sliding = n == 2 && f.real();
    let sizes: &[usize] = match (b.row.coarse, n) {
        (false, 2) if sliding => &[17, 33, 65, 129],
        (true, 2) if sliding => &[17, 33, 65],
        (false, 2) => &[33, 65, 129],
        (true, 2) => &[33, 65],
        (false, _) => &[9, 17, 33, 65],
        _ => &[9, 17],
    };
    let key = b.row.key(&format!("complex_zeros {what} {reach} {} {again}", sizes.len()));
    let mut made = TABLES.with(|t| t.borrow().iter().find(|x| x.0 == key).map(|x| x.1.clone())).unwrap_or((0, Vec::new(), [0; 2]));
    let job = crate::timing::job();
    while made.0 < sizes.len() {
        if made.0 > 0 && job.out_of_time() {
            crate::timing::note_unfinished(&format!("格子 {0} × {0} まで", sizes[made.0 - 1]));
            break;
        }
        let g = grid(sizes[made.0]);
        let level = made.0;
        let mut count = made.2;
        let next = planes
            .iter()
            .enumerate()
            .map(|(k, to)| {
                let at = |i: usize, j: usize| to(g.at(i, j));
                if level > 0 {
                    return above::finer(*f, &at, &made.1[k], reach);
                }
                let dense = if n == 2 && !sliding { 4 } else { 2 };
                let mut t = above::table(*f, &at, g.across, g.up, reach, dense);
                // 解の見つからなかった点だけを、出発の点の間隔を半分にして調べ直す。見つかった解は、細かい表へ広がる
                if again {
                    let from = above::starts(n, reach, 2 * dense);
                    for j in 0..g.up {
                        for i in 0..g.across {
                            let spot = &mut t.best[j * g.across + i];
                            if spot.is_none() {
                                *spot = above::found(*f, &at(i, j), &from, reach);
                                count[0] += 1;
                                count[1] += usize::from(spot.is_some());
                            }
                        }
                    }
                }
                t
            })
            .collect();
        made = (level + 1, next, count);
    }
    TABLES.with(|t| {
        let mut t = t.borrow_mut();
        t.retain(|x| x.0 != key);
        if t.len() >= KEPT {
            t.remove(0);
        }
        t.push((key, made.clone()));
    });
    let g = grid(sizes[made.0 - 1]);
    let fills = planes
        .iter()
        .zip(&made.1)
        .map(|(to, table)| {
            let v: Vec<Option<f64>> = table.best.iter().map(|q| q.as_ref().map(|q| length(q))).collect();
            shapes::fill(&g, &v, &mut |p, k| above::found(*f, &to(p), table.best[k].as_slice(), reach).map(|q| length(&q)))
        })
        .collect();
    (fills, made.2)
}

/// 標本で決めた塗りの、調べ直しの注（いつも 1 行）
fn again_note(b: &Board, count: [usize; 2]) -> String {
    if !b.row.settings.on(AGAIN, false) {
        return "調べ直し: ⚙ の「決まらない所を調べ直す」を入れると、解が見つからなかった点だけを、出発の点を 2 倍の細かさにして調べます".into();
    }
    match count {
        [0, _] => "調べ直し: 解が見つからなかった点はありません".into(),
        [n, 0] => format!("調べ直し: 解が見つからなかった格子の {n} 点を 2 倍の細かさで調べ直しても、前の答えと変わりませんでした（解が無いとは言えません）"),
        [n, m] => format!("調べ直し: 解が見つからなかった格子の {n} 点を 2 倍の細かさで調べ直し、{m} 点で解が見つかりました（前は塗っていなかった所です）"),
    }
}


/// 塗る平面: 文字 2 つなら 1 枚、3 つなら点 `at` を通る 3 枚
fn planes(n: usize, at: &[f64]) -> Vec<Plane> {
    if n == 2 {
        return vec![Box::new(|p| p.to_vec())];
    }
    (0..3)
        .map(|k| {
            let c = at[k];
            Box::new(move |p: [f64; 2]| { let mut q = vec![c; 3]; let own: Vec<usize> = (0..3).filter(|j| *j != k).collect(); q[own[0]] = p[0]; q[own[1]] = p[1]; q }) as Plane
        })
        .collect()
}

/// 調べる点（文字ごとに 1 つの数。鍵は実部の番号）
fn probe(b: &Board, n: usize, start: f64) -> Vec<f64> {
    (0..n).map(|k| b.setting(2 * k, if k == 0 { start } else { 0.0 })).collect()
}

fn shadow(b: &Board, t: &Target, side: usize) -> Scene {
    let n = t.n();
    let what = ["実部", "虚部"][side];
    let other = ["虚部", "実部"][side];
    let own = &t.names[side];
    let mut out = Scene::new(format!("複素の零点の集合の、{what}への射影"));
    let parts = t.parts(b.row);
    let known = parts.as_ref().map(|p| p.shadow(side == 0, own)).filter(|s| s.state != State::Unknown);
    let reach = limit(b.row);
    let turn = Turned(t.field());
    let f: &dyn Field = if side == 0 { t.field() } else { &turn };
    let at = if n == 3 { probe(b, 3, 0.0) } else { vec![0.0; 2] };
    let list = planes(n, &at);
    let from = known.as_ref().map_or(Source::Samples(f), Source::Shade);
    let (fills, count) = filled(b, n, &list, &from, reach, what);
    for (to, f) in list.iter().zip(&fills) {
        let put = |p: [f64; 2]| b.part(&to(p), side);
        out.fill(Layer::new(Role::Main, &f.corners.iter().map(|c| put(c.0)).collect::<Vec<_>>()).sheets(3).named(&format!("{what}の射影")));
        out.line(Layer::new(Role::Aux, &runs(f.rim.iter().map(|r| r.map(put)))));
    }
    if let Some(s) = &known {
        // 面積の無い影（線・点）
        if n == 2 {
            let m = if b.row.coarse { 81 } else { 161 };
            let g = Grid { from: [b.lo; 2], to: [b.hi; 2], across: m, up: m };
            for thin in s.thin() {
                let lines = shapes::contour(&g, &|p| thin.value(&p)).into_iter().filter(|l| l.iter().all(|p| thin.rest(p)));
                out.line(Layer::new(Role::Main, &runs(lines.map(|l| l.map(|p| b.part(&p, side))))).named(&format!("{what}の射影")));
            }
        }
        out.point(Layer::new(Role::Closed, &s.points().iter().map(|p| b.part(p, side)).collect::<Vec<_>>()));
    }
    if side == 0 {
        put_section(b, &section(b, t, parts.map(|p| p.section()).as_ref()), Role::Result, &mut out);
    }
    let plane = if n == 3 { format!("図は、{} = {} を通る 3 枚の平面での切り口。", tuple(own.iter().cloned()), tuple(at.iter().map(|x| decimal(*x)))) } else { String::new() };
    out.note(match &known {
        Some(s) if s.state == State::Empty => format!("{what}の射影: 空（式で確かめた）"),
        Some(s) => format!("{what}の射影: {}（{other}を消した式で決めた。{other}の大きさに上限は無い）", s.words),
        None => format!("{what}の射影: {other}の大きさ ≤ {} の中で、標本から見つけた所だけを塗った（近似。塗っていない所に解が無いとは言えない）", decimal(reach)),
    });
    if known.is_none() {
        out.note(again_note(b, count));
    }
    out.note(format!("{plane}{what}の点の上に、{other}をうまく選べば解がある所（{}）。{}", split_text(t), if side == 0 { "目立つ色の線は、虚部 0 の実の断面" } else { "図は実部を 0 にした面に置いた" }));
    out
}

/// 虚部の大きさの式の文（係数が有理数の 2 次式）。$\sqrt{F\lvert\nabla F\rvert^2/(\nabla F^\perp)^{\mathsf T}A\,\nabla F^\perp}$
fn formula(t: &Target) -> Option<String> {
    let f = t.exact.as_ref()?;
    let rule = t.poly.as_ref().and_then(Rule::of)?;
    let Rule::Quadratic { a, .. } = &rule else { return None };
    let n = t.n();
    let round = (0..n).all(|i| (0..n).all(|j| if i == j { a[i][j] == a[0][0] } else { a[i][j] == 0.0 }));
    let two = |i: usize, j: usize| crate::views::singular::partial(&crate::views::singular::partial(f, i), j);
    let names = &t.names[0];
    if round {
        let k = two(0, 0).as_constant()? / crate::exact::num::Rat::from(2u8);
        return Some(format!("√({})", ports::plain(&f.scale(&(crate::exact::num::Rat::ONE / k)), names)));
    }
    if n != 2 {
        return None;
    }
    let (x, y) = (crate::views::singular::partial(f, 0), crate::views::singular::partial(f, 1));
    let half = crate::exact::num::Rat::ONE / crate::exact::num::Rat::from(2u8);
    let sum = |a: &crate::exact::mpoly::MPoly, b: &crate::exact::mpoly::MPoly| a.add(b).ok();
    let (xx, yy, xy) = (x.mul(&x).ok()?, y.mul(&y).ok()?, x.mul(&y).ok()?);
    let up = f.mul(&sum(&xx, &yy)?).ok()?;
    let down = sum(&sum(&two(0, 0).mul(&yy).ok()?, &two(1, 1).mul(&xx).ok()?)?.scale(&half), &two(0, 1).mul(&xy).ok()?.neg())?;
    let (up, down) = ports::reduced(&up, &down)?;
    Some(match down.as_constant() {
        Some(c) => format!("√({})", ports::plain(&up.scale(&(crate::exact::num::Rat::ONE / c)), names)),
        None => format!("√(({}) / ({}))", ports::plain(&up, names), ports::plain(&down, names)),
    })
}

fn size(b: &Board, t: &Target) -> Scene {
    let n = t.n();
    let reach = limit(b.row);
    let rule = t.poly.as_ref().and_then(Rule::of);
    let f = t.field();
    let at = probe(b, n, 2.0);
    let list = planes(n, &at);
    let from = rule.as_ref().map_or(Source::Samples(f), Source::Rule);
    let mut out = Scene::new("実部の点の上にある解の、虚部の大きさの一番小さい値（色）");
    let (fills, count) = filled(b, n, &list, &from, reach, "大きさ");
    for (to, f) in list.iter().zip(&fills) {
        let mut layer = Layer::new(Role::Main, &f.corners.iter().map(|c| b.part(&to(c.0), 0)).collect::<Vec<_>>()).colored(f.corners.iter().map(|c| c.1 as f32).collect(), Palette::Value).named("虚部の大きさ");
        layer.range = Some((0.0, reach));
        out.fill(layer);
        out.line(Layer::new(Role::Aux, &runs(f.rim.iter().map(|r| r.map(|p| b.part(&to(p), 0))))));
    }
    let known = t.parts(b.row).map(|p| p.section());
    put_section(b, &section(b, t, known.as_ref()), Role::Result, &mut out);
    let names = tuple(t.names[0].iter().cloned());
    let q = tuple(t.names[1].iter().cloned());
    out.note(match (&rule, formula(t)) {
        (Some(_), Some(w)) => format!("{q} の大きさの最小値 = {w}（式で求めた。根号の中が負の所には解が無い。{}）", split_text(t)),
        (Some(_), None) => format!("{q} の大きさの最小値は、点ごとに式で解いた値（2 次以下の式なので、q の方程式がちょうど解ける。{}）", split_text(t)),
        _ => format!("{q} の大きさの最小値は、標本から探して見つけた中での値（近似。もっと小さい解を見落としている所はありうる。{}）", split_text(t)),
    });
    if rule.is_none() {
        out.note(again_note(b, count));
    }
    // 選んだ点の値
    let here = match &rule {
        Some(r) => r.least(&at),
        None => above::found(f, &at, &above::starts(n, reach, 6), reach),
    };
    let place = format!("図の点 {names} = {}", tuple(at.iter().map(|x| decimal(*x))));
    out.note(match &here {
        Some(q) => format!("{place}: {}。解の 1 つは {}", decimal(length(q)), named_point(t, &at.iter().zip(q).map(|(x, y)| z(*x, *y)).collect::<Vec<_>>())),
        None if rule.is_some() => format!("{place}: この上に解は無い"),
        None => format!("{place}: 上限 {} までの標本では見つからない（無いとは言えない）", decimal(reach)),
    });
    out.note(format!("塗るのは、大きさ ≤ {}（虚部の上限 L。⚙）の所。塗っていない所は、解が無いか、L より大きい", decimal(reach)));
    let spot = b.part(&at, 0);
    out.point(Layer::new(Role::Closed, &[spot]));
    out.labels.push(Label { at: spot, text: here.map_or("解なし".into(), |q| decimal(length(&q))), role: Role::Result });
    out.handles.extend(b.handle(spot, &|c| (c % 2 == 0 && c < 2 * n).then_some(c)));
    out
}

// ---------------------------------------------------------------------------
// 接ベクトル
// ---------------------------------------------------------------------------

pub(super) fn curve_sheets(b: &Board, f: &dyn Solve) -> sheets::Sheets {
    meshed(b, f, if b.row.coarse { 30 } else { 64 })
}

/// 網の目の数を決めた面
pub(super) fn meshed(b: &Board, f: &dyn Solve, n: usize) -> sheets::Sheets {
    sheets::sheets(f, b.half, n, &mut || false).unwrap_or_default()
}

/// ⚙ の点（決めていなければ、初めの点）
pub(super) fn guess_at(b: &Board, n: usize) -> Vec<Z> {
    let start = [1.0, 0.5, 0.5, 1.0, 0.3, 0.7];
    (0..n).map(|k| z(b.setting(2 * k, start[2 * k]), b.setting(2 * k + 1, start[2 * k + 1]))).collect()
}

fn way(b: &Board, t: &Target) -> Drawn {
    let f = t.field();
    let n = t.n();
    let own = n == 2 && f.holomorphic();
    let mut out = Scene::new(if own { "複素の零点の集合の、点での接ベクトル" } else { "" });
    if own {
        let s = curve_sheets(b, solver(t));
        out.fill(Layer::new(Role::Main, &faces(b, &s.parts.concat())).sheets(4).named("零点の集合"));
    }
    let guess = guess_at(b, n);
    let drawn = |scene| Drawn { scene, under: !own };
    let Some(p) = settled(f, &guess) else {
        out.note("点: ⚙ の点の近くに、零点を見つけられなかった");
        out.note("傾き: なし");
        out.note("向き: なし");
        return drawn(out);
    };
    out.note(format!("点: {}（⚙ の点にいちばん近いあたりの零点。近似）", named_point(t, &p)));
    let s = f.slopes(&p);
    let names = t.faces();
    let list = |v: &[Z], bar: &str| v.iter().zip(&names).map(|(c, w)| format!("∂F/∂{w}{bar} = {}", number(*c))).collect::<Vec<_>>().join(", ");
    // z̄ は結合文字で書く
    out.note(format!("傾き: {}{}", list(&s.own, ""), if f.holomorphic() { "（z̄ を使わない式なので、∂F/∂z̄ = 0）".to_string() } else { format!(", {}", list(&s.bar, "\u{304}")) }));
    let spot = b.at(&p);
    out.handles.extend(b.handle(spot, &|c| (c < 2 * n).then_some(c)));
    let Some(ways) = tangent::tangents(f, &p) else {
        out.point(Layer::new(Role::Warn, &[spot]));
        out.note("向き: 傾き ∇F が 0 の点なので、接ベクトルは決まらない（矢印を出さない）");
        return drawn(out);
    };
    let angle = b.row.settings.number(ANGLE, 0.0);
    let Some(v) = ways.way(if angle.is_finite() { angle } else { 0.0 }) else {
        out.point(Layer::new(Role::Closed, &[spot]));
        out.note("向き: 接ベクトルが無い（離れた点）");
        return drawn(out);
    };
    let iv = turned(&v);
    let inside = ways.along(&iv);
    let off = length(&iv.iter().zip(&inside).map(|(x, y)| x - y).collect::<Vec<_>>());
    let long = 0.4 * b.half;
    let base = flat(&p);
    let to = |d: &[f64], k: f64| base.iter().zip(d).map(|(x, y)| x + k * long * y).collect::<Vec<f64>>();
    // t と、it の接する成分の張る四角（it が接するなら、接平面そのもの）
    let corner = |a: f64, c: f64| b.put(&base.iter().enumerate().map(|(k, x)| x + long * (a * v[k] + c * inside[k])).collect::<Vec<_>>());
    let q = [corner(-1.0, -1.0), corner(1.0, -1.0), corner(1.0, 1.0), corner(-1.0, 1.0)];
    out.fill(Layer::new(Role::Aux, &[q[0], q[1], q[2], q[0], q[2], q[3]]).named("t と、it の接する成分が張る四角"));
    out.point(Layer::new(Role::Closed, &[spot]));
    out.arrows.push(Arrow { role: Role::Main, tone: 1, from: spot, to: b.put(&to(&v, 1.0)), tag: "t".into() });
    let tip = b.put(&to(&iv, 1.0));
    let closed = off < 1e-6;
    out.arrows.push(Arrow { role: if closed { Role::Result } else { Role::Warn }, tone: 0, from: spot, to: tip, tag: if closed { "it（接する）" } else { "it（外れる）" }.into() });
    out.line(Layer::new(Role::Warn, &[b.put(&to(&inside, 1.0)), tip]));
    let all = ways.ways.len();
    out.note(if f.holomorphic() {
        "向き: t も it も接する。z̄ を使わない式では dF(it) = i·dF(t) なので、∇F ≠ 0 のどの点の、どの t でも同じ".into()
    } else if ways.closed() == all {
        format!("向き: 接ベクトル（実 {all} 次元）のどれでも、it も接する（この点で。近似の計算）")
    } else {
        format!("向き: 接ベクトル（実 {all} 次元）のうち、it も接するのは実 {} 次元だけ。今の t では、長さ 1 の it のうち {} が接ベクトルから外れる（この点で。近似の計算）", ways.closed(), decimal((off * 1e6).round() / 1e6))
    });
    drawn(out)
}

// ---------------------------------------------------------------------------
// どの文字で解けるか
// ---------------------------------------------------------------------------

/// 曲線の上で、`k` 番目の文字についての傾きが 0 になる点: 点と、文
fn level_points(b: &Board, t: &Target, made: &[[Point; 3]], k: usize) -> (Vec<Vec<Z>>, String) {
    if let Some(f) = &t.exact {
        if let Some((p, text)) = ports::common_points(&[f.clone(), crate::views::singular::partial(f, k)], &t.vars) {
            let points = p.into_iter().map(|p| p.into_iter().map(|(a, c)| z(a, c)).collect()).collect::<Vec<Vec<Z>>>();
            return (points, if text.is_empty() { "無い（式で確かめた）".into() } else { format!("{text}（式で求めた全部）") });
        }
    }
    let f = t.field();
    let p = sheets::flats(f, made, k, b.half);
    let text = if p.is_empty() { "表示範囲の中では見つからない（無いとは言えない）".into() } else { format!("{}（表示範囲の中で見つけた近似）", p.iter().map(|p| tuple(p.iter().map(|c| number(*c)))).collect::<Vec<_>>().join(", ")) };
    (p.into_iter().map(|p| p.to_vec()).collect(), text)
}

fn solve(b: &Board, t: &Target) -> Scene {
    let mut out = Scene::new("曲線を、どの座標で表せるかで塗り分けた面");
    let names = t.faces();
    if t.n() != 2 || !t.field().holomorphic() {
        out.note(if t.n() != 2 { "局所座標: この見せ方は、複素数 2 つの式 F(z, w) = 0（曲線）だけです" } else { "局所座標: z̄ や |z| を使う式では、∂F/∂w ≠ 0 だけでは w を z で書けるか決まらないので、出しません" });
        (0..3).for_each(|k| out.note(["w の傾き: なし", "z の傾き: なし", "両方 0 の点: なし"][k]));
        return out;
    }
    let s = curve_sheets(b, solver(t));
    for (k, part) in s.parts.iter().enumerate() {
        out.fill(Layer::new(Role::Main, &faces(b, part)).tone(k as u8 + 1).sheets(3).named(&format!("|∂F/∂{}| が大きい所: {} を {} で書く網", names[1 - k], names[1 - k], names[k])));
    }
    let all: Vec<[Point; 3]> = s.parts.concat();
    let step = b.step();
    for k in 0..2 {
        let mut lines = sheets::lines(&all, &|p| p[k].re, step);
        lines.extend(sheets::lines(&all, &|p| p[k].im, step));
        out.line(Layer::new(Role::Main, &runs(lines.iter().map(|l| [b.at(&l[0]), b.at(&l[1])]))).tone(k as u8 + 1).named(&format!("{0} の網（Re {0}, Im {0} が {1} の整数倍）", names[k], decimal(step))));
    }
    out.line(Layer::new(Role::Aux, &runs(s.seam.iter().map(|l| [b.at(&l[0]), b.at(&l[1])]))).named(&format!("|∂F/∂{}| = |∂F/∂{}|", names[0], names[1])));
    out.note(format!("{1} を {0} で書けるのは ∂F/∂{1} ≠ 0 の所、{0} を {1} で書けるのは ∂F/∂{0} ≠ 0 の所。ほとんどの点では両方できるので、傾きの大きいほうで塗り分け、両方の網を重ねた", names[0], names[1]));
    let mut found = Vec::new();
    for k in [1, 0] {
        let (p, text) = level_points(b, t, &all, k);
        out.note(format!("∂F/∂{} = 0 の点（{} を {} で書けない）: {text}", names[k], names[k], names[1 - k]));
        found.push(p);
    }
    let same = |a: &[Z], c: &[Z]| a.iter().zip(c).all(|(x, y)| (*x - *y).abs() < 1e-5 * (1.0 + b.half));
    // 両方 0 の点は、係数が有理数なら別に厳密に求める（片方が無限個のときも、こちらは決まる）
    let exact = t.exact.as_ref().and_then(|f| ports::common_points(&[f.clone(), crate::views::singular::partial(f, 0), crate::views::singular::partial(f, 1)], &t.vars));
    let (both, said): (Vec<Vec<Z>>, String) = match exact {
        Some((p, text)) => (p.into_iter().map(|p| p.into_iter().map(|(a, c)| z(a, c)).collect()).collect(), if text.is_empty() { "無い（式で確かめた）".into() } else { format!("{text}（式で求めた全部）") }),
        None => {
            let p: Vec<Vec<Z>> = found[0].iter().filter(|p| found[1].iter().any(|q| same(p, q))).cloned().collect();
            let text = if p.is_empty() { "上の点の中には見つからない（無いとは言えない）".into() } else { format!("{}（近似）", p.iter().map(|p| tuple(p.iter().map(|c| number(*c)))).collect::<Vec<_>>().join(", ")) };
            (p, text)
        }
    };
    for (k, list) in found.iter().enumerate() {
        let one: Vec<P3> = list.iter().filter(|p| !both.iter().any(|q| same(p, q))).map(|p| b.at(p)).collect();
        out.point(Layer::new(Role::Closed, &one).tone(2 - k as u8).named(&format!("∂F/∂{} = 0", names[1 - k])));
    }
    out.point(Layer::new(Role::Warn, &both.iter().map(|p| b.at(p)).collect::<Vec<_>>()));
    out.note(format!("両方の傾きが 0 の点（どちらでも書けない）: {said}"));
    out
}

// ---------------------------------------------------------------------------
// 無限遠
// ---------------------------------------------------------------------------

/// 窓 `k`（`n` なら最後の 1）の座標の名前
fn window_names(names: &[String], k: usize) -> Vec<String> {
    if k == names.len() {
        return names.to_vec();
    }
    (0..names.len()).filter(|j| *j != k).map(|j| format!("{}/{}", names[j], names[k])).chain([format!("1/{}", names[k])]).collect()
}

/// 比の文 `[1 : w/z : 1/z]`
fn window_ratio(names: &[String], k: usize) -> String {
    let own = window_names(names, k);
    let mut all: Vec<String> = own.clone();
    all.insert(k, "1".into());
    if k == names.len() {
        all = names.iter().cloned().chain(["1".into()]).collect();
    }
    format!("[{}]", all.join(" : "))
}

fn infinity(b: &Board, t: &Target) -> Scene {
    let names = t.faces();
    let n = t.n();
    let Some(f) = &t.poly else {
        let mut out = Scene::new("無限遠の座標で見た零点の集合");
        out.note("無限遠: 多項式でない式は、[z : w : 1] の分母を払った式にできないので、無限遠の点を決められません");
        out.note("無限遠の点: なし");
        return out;
    };
    let h = far::homogeneous(f);
    let ends = if n == 2 { far::ends(f) } else { Vec::new() };
    // 決めていなければ、無限遠の点がいちばん多く見える窓
    let auto = (0..n).max_by_key(|k| (ends.iter().filter(|e| far::seen(&e.ratio, *k).is_some()).count(), n - k)).unwrap_or(0);
    let picked = b.row.settings.number(WINDOW, 0.0);
    let k = if picked == (n + 1) as f64 { n } else if picked >= 1.0 && picked <= n as f64 { picked as usize - 1 } else { auto };
    let own = window_names(&names, k);
    // 軸の呼び名（画面は「宣言 …: x = …」を読む）
    let axes = own.iter().enumerate().flat_map(|(j, w)| [format!("{} = Re({w})", crate::numbered::shown(2 * j)), format!("{} = Im({w})", crate::numbered::shown(2 * j + 1))]).collect::<Vec<_>>().join(", ");
    let mut out = Scene::new(format!("無限遠も見える座標での零点の集合。宣言 窓 {}: {axes}。", tuple(own.iter().cloned())));
    let g = far::window(&h, k);
    let half = b.half;
    if n == 2 {
        let made = curve_sheets(b, &g);
        out.fill(Layer::new(Role::Main, &faces(b, &made.parts.concat())).sheets(4).named("零点の集合"));
        if let Some(r) = g.real() {
            let m = if b.row.coarse { 81 } else { 161 };
            let grid = Grid { from: [b.lo; 2], to: [b.hi; 2], across: m, up: m };
            let lines = shapes::contour(&grid, &|p| r.value(&lifted(&p)).re);
            out.line(Layer::new(Role::Main, &runs(lines.iter().map(|l| l.map(|p| b.part(&p, 0))))).named("窓の座標が実数の点"));
        }
    } else if let Some(r) = g.real() {
        let made = shapes::surface([b.lo; 3], [b.hi; 3], if b.row.coarse { 20 } else { 36 }, &|p| r.value(&lifted(&p)).re);
        out.fill(Layer::new(Role::Main, &made.iter().flatten().map(|p| b.part(p, 0)).collect::<Vec<_>>()).named("窓の座標が実数の点"));
    }
    if k < n {
        // 無限遠: 最後の座標 1/z が 0 の所
        let square = [[-half, -half], [half, -half], [half, half], [-half, half]];
        let p: Vec<P3> = square.iter().map(|q| if n == 2 { b.at(&[z(q[0], q[1]), Z::ZERO]) } else { b.part(&[q[0], q[1], 0.0], 0) }).collect();
        out.fill(Layer::new(Role::Aux, &[p[0], p[1], p[2], p[0], p[2], p[3]]).named(&format!("無限遠（{} = 0）", own[n - 1])));
        if n == 3 {
            if let Some(r) = g.real() {
                let grid = Grid { from: [b.lo; 2], to: [b.hi; 2], across: 121, up: 121 };
                let lines = shapes::contour(&grid, &|p| r.value(&lifted(&[p[0], p[1], 0.0])).re);
                out.line(Layer::new(Role::Result, &runs(lines.iter().map(|l| l.map(|p| b.part(&[p[0], p[1], 0.0], 0))))).named("無限遠の点（実数の比）"));
            }
        }
    }
    let ratio = |r: &[Z]| format!("[{}]", r.iter().map(|c| number(*c)).collect::<Vec<_>>().join(" : "));
    let mut shown = Vec::new();
    for e in &ends {
        if let Some(p) = far::seen(&e.ratio, k).filter(|_| k < n) {
            let at = b.at(&p);
            shown.push(at);
            out.labels.push(Label { at, text: ratio(&e.ratio), role: Role::Result });
        }
    }
    out.point(Layer::new(Role::Closed, &shown).tone(3).named("無限遠の点"));
    let missing = if k == n { "この窓は元の座標そのもので、無限遠の点は無い".to_string() } else { format!("{0} = 0 の点は、0 で割るのでこの窓には無い", names[k]) };
    out.note(format!("窓 {}（{}）。{missing}", window_ratio(&names, k), if picked >= 1.0 { "⚙ で選んだ" } else { "無限遠の点がいちばん多く見える窓。⚙ で選べる" }));
    if n == 2 {
        let rough = if f.degree() > 2 { "（根は数値で求めた近似）" } else { "" };
        let one = |e: &far::End| {
            let how = match (e.times, e.smooth) {
                (1, _) => "無限遠の直線と 1 重で交わる".to_string(),
                (m, true) => format!("無限遠の直線と {m} 重で交わる（そこで接する）"),
                (m, false) => format!("無限遠の直線と {m} 重で交わる（曲線はそこで特異）"),
            };
            let places = (0..3).map(|j| { let w = window_ratio(&names, j); match far::seen(&e.ratio, j).filter(|_| j < n) { Some(p) => format!("{w} では {}", tuple(p.iter().map(|c| number(*c)))), None => format!("{w} には無い") } }).collect::<Vec<_>>().join("、");
            format!("{}（{how}。{places}）", ratio(&e.ratio))
        };
        out.note(format!("無限遠の点{rough}: {}", ends.iter().map(one).collect::<Vec<_>>().join("、")));
    } else {
        let top = f.part(f.degree());
        out.note(format!("無限遠の点: 最高次の部分 {} = 0 を満たす比 [{} : 0] の全部（曲線）。実数の比が無くても、複素数の比はある", shown_poly(&top, &names), names.join(" : ")));
    }
    out
}

/// 小数の係数の多項式の文
fn shown_poly(p: &Poly, names: &[String]) -> String {
    let up = |k: u32| if k == 1 { String::new() } else { crate::rings::ring::raised(k as usize) };
    p.terms
        .iter()
        .enumerate()
        .map(|(j, (e, c))| {
            let minus = c.im == 0.0 && c.re < 0.0;
            let c = if minus { -*c } else { *c };
            let letters: String = e.iter().zip(names).filter(|(k, _)| **k > 0).map(|(k, n)| format!("{n}{}", up(*k))).collect();
            let head = if c == Z::ONE { String::new() } else if c.im == 0.0 { number(c) } else { format!("({})", number(c)) };
            format!("{}{head}{letters}", match (j, minus) { (0, true) => "−", (0, _) => "", (_, true) => " − ", _ => " + " })
        })
        .collect()
}
