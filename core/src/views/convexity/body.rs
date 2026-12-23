//! 平面の集合を、支持関数の分かる形 [`Shape`] に読む所と、支持関数の式を作る所（文書 30 の DF10）。
//!
//! | 形 | 支持関数 $h(u)=\sup_{p\in A}u\cdot p$ |
//! |---|---|
//! | [`Shape::Hull`] 点・円板・楕円の凸包に、行き先の無い向き（$A$ が限りなく伸びる向き）を足したもの | $\max_i(c_i\cdot u+\sqrt{u^TM_iu})$。伸びる向きなら $\infty$ |
//! | [`Shape::Cut`] 半平面と、楕円・放物線の内側の共通部分 | 角の点と、法線が $u$ になる縁の点（ほかの条件を満たすときだけ）の最大 |
//! | [`Shape::Join`] 合併 | 最大 |
//! | [`Shape::Sum`] ミンコフスキー和 | 和 |
//!
//! 係数は有理数か式のまま（[`Num`]）持つので、値は $\sqrt2$・$\frac12$ のように正確に出る。どの形でもない条件（$|x|^3+|y|^3\le1$ など）は
//! `outline.rs` が縁の点を数値で求めて、細かい多角形にする

use std::cmp::Ordering;

use crate::diff::{add, mul, sub};
use crate::functions::Func;
use crate::logic::Op;
use crate::parser::{BinOp, Expr, Formula, SetE};
use crate::views::setmath::convex::{Body, Half, Num, P2};
use crate::views::setmath::shape::{self, Seg};

/// 丸み: 半径 r の円板か、$\sqrt{au_1^2+2bu_1u_2+du_2^2}$ の楕円
#[derive(Debug, Clone)]
pub enum Round {
    Point,
    Disk(Num),
    Ellipse([Num; 3]),
}

/// 中心と丸み
#[derive(Debug, Clone)]
pub struct Blob {
    pub at: P2,
    pub round: Round,
}

/// $ax^2+2bxy+dy^2+2ex+2fy+g\le0$ の内側が凸なもの（楕円・放物線）。`dual` は行列の余因子 $[11,12,22,13,23]$
#[derive(Debug, Clone)]
pub struct Conic {
    /// [1, x, y, x², xy, y²] の係数（`shape::poly` と同じ並び）
    pub q: [Num; 6],
    pub kind: Kind,
}

#[derive(Debug, Clone)]
pub enum Kind {
    Ellipse { at: P2, m: [Num; 3] },
    /// 余因子と、開く向き（軸）
    Parabola { dual: [Num; 5], axis: P2 },
}

/// 半平面と 2 次の形の共通部分
#[derive(Debug, Clone)]
pub struct Cut {
    pub halves: Vec<Half>,
    pub conics: Vec<Conic>,
    pub corners: Vec<P2>,
    /// 限りなく伸びる向き（放物線の軸だけ）
    pub ray: Option<P2>,
    /// 放物線の縁が限りなく続く横の向き
    pub sides: Vec<P2>,
}

#[derive(Debug, Clone)]
pub enum Shape {
    Hull { blobs: Vec<Blob>, rays: Vec<P2> },
    Cut(Cut),
    Join(Vec<Shape>),
    Sum(Vec<Shape>),
}

/// 集合を読んだ結果
#[derive(Debug, Clone)]
pub struct Found {
    pub shape: Shape,
    /// 凸か（`None` は、凸とも凸でないとも決めていない）
    pub convex: Option<bool>,
    /// 縁の点を数値で求めた近似か
    pub rough: bool,
    /// 入らない縁があるか
    pub open: bool,
}

impl Found {
    fn exact(shape: Shape, convex: Option<bool>, open: bool) -> Found {
        Found { shape, convex, rough: false, open }
    }
}

fn zero() -> Num {
    Num::whole(0)
}

pub fn dot(a: &P2, b: &P2) -> Num {
    a[0].mul(&b[0]).add(&a[1].mul(&b[1]))
}

/// 内積の符号（丸めを 0 とみなす）
fn side(a: &P2, b: &P2) -> Ordering {
    let (l, r) = (a[0].mul(&b[0]), a[1].mul(&b[1]));
    l.add(&r).sign_at(l.v.abs().max(r.v.abs()))
}

fn turned(a: &P2) -> P2 {
    [a[1].neg(), a[0].clone()]
}

fn minus(a: &P2) -> P2 {
    [a[0].neg(), a[1].neg()]
}

pub fn point(at: P2) -> Blob {
    Blob { at, round: Round::Point }
}

/// 点の並びの凸包
pub fn points(v: Vec<P2>) -> Shape {
    let v = Body::hull(v).map_or(Vec::new(), |b| b.v);
    Shape::Hull { blobs: v.into_iter().map(point).collect(), rays: Vec::new() }
}

/// 小さい多角形: 半平面の共通部分（有界でなくてもよい）。空なら `None`
pub fn polyhedron(halves: &[Half]) -> Option<Shape> {
    let flat = |h: &Half| h.n.iter().all(Num::is_zero);
    if halves.iter().filter(|h| flat(h)).any(|h| h.c.sign_at(1.0) == Ordering::Less || h.strict && h.c.is_zero()) {
        return None;
    }
    let halves: Vec<Half> = halves.iter().filter(|h| !flat(h)).cloned().collect();
    if halves.is_empty() {
        // 平面の全体
        let unit = |a, b| [Num::whole(a), Num::whole(b)];
        return Some(Shape::Hull { blobs: vec![point(unit(0, 0))], rays: vec![unit(1, 0), unit(0, 1), unit(-1, 0), unit(0, -1)] });
    }
    match Body::of_halves(&halves) {
        Some(b) => return b.map(|b| Shape::Hull { blobs: b.v.into_iter().map(point).collect(), rays: Vec::new() }),
        None => {}
    }
    let inside = |p: &P2| halves.iter().all(|h| h.side(p) != Ordering::Greater);
    let mut found: Vec<P2> = Vec::new();
    for (i, a) in halves.iter().enumerate() {
        found.extend(halves[..i].iter().filter_map(|b| meet(a, b)).filter(|p| inside(p)));
    }
    if found.is_empty() {
        // 角の無い形（半平面・帯）: 原点から縁へ下ろした足
        found.extend(halves.iter().map(|h| foot(h)).filter(|p| inside(p)));
    }
    // 伸びる向き: 縁に沿う向きと、内向きの法線
    let goes = |d: &P2| halves.iter().all(|h| side(&h.n, d) != Ordering::Greater);
    let mut rays: Vec<P2> = Vec::new();
    for d in halves.iter().flat_map(|h| [turned(&h.n), minus(&turned(&h.n)), minus(&h.n)]).filter(goes) {
        let same = |r: &P2| side(r, &d) == Ordering::Greater && side(r, &turned(&d)) == Ordering::Equal;
        if !rays.iter().any(same) {
            rays.push(d);
        }
    }
    let found = Body::hull(found)?.v;
    // 入らない縁だけになっていないか（内側寄りの点で見る）
    let n = Num::whole(found.len() as i32);
    let mid: P2 = [0, 1].map(|k| found.iter().fold(zero(), |s, p| s.add(&p[k])).div(&n));
    let deep: P2 = [0, 1].map(|k| rays.iter().fold(mid[k].clone(), |s, r| s.add(&r[k])));
    if halves.iter().any(|h| h.strict && h.side(&deep) != Ordering::Less) {
        return None;
    }
    Some(Shape::Hull { blobs: found.into_iter().map(point).collect(), rays })
}

fn meet(a: &Half, b: &Half) -> Option<P2> {
    let det = a.n[0].mul(&b.n[1]).sub(&a.n[1].mul(&b.n[0]));
    if det.sign_at((a.n[0].v * b.n[1].v).abs().max((a.n[1].v * b.n[0].v).abs())) == Ordering::Equal {
        return None;
    }
    Some([a.c.mul(&b.n[1]).sub(&b.c.mul(&a.n[1])).div(&det), a.n[0].mul(&b.c).sub(&b.n[0].mul(&a.c)).div(&det)])
}

/// 原点から直線 $n\cdot p=c$ へ下ろした足
fn foot(h: &Half) -> P2 {
    let t = h.c.div(&dot(&h.n, &h.n));
    [h.n[0].mul(&t), h.n[1].mul(&t)]
}

// ---------------------------------------------------------------------------
// 2 次の条件
// ---------------------------------------------------------------------------

/// 2 次の不等式 $q\le0$ の形
enum Second {
    Conic(Conic),
    /// 帯（平行な 2 直線の間）
    Strip(Vec<Half>),
    Point(P2),
    Empty,
    /// 凸でない
    Not,
}

fn second(q: &[Num; 6], strict: bool) -> Second {
    let two = Num::whole(2);
    let (a, b, d) = (q[3].clone(), q[4].div(&two), q[5].clone());
    let (e, f, g) = (q[1].div(&two), q[2].div(&two), q[0].clone());
    let det = a.mul(&d).sub(&b.mul(&b));
    let size = (a.v * d.v).abs().max(b.v * b.v);
    match det.sign_at(size) {
        Ordering::Less => Second::Not,
        Ordering::Greater if a.v < 0.0 => Second::Not,
        Ordering::Greater => {
            let at = [b.mul(&f).sub(&d.mul(&e)).div(&det), b.mul(&e).sub(&a.mul(&f)).div(&det)];
            let k = g.add(&e.mul(&at[0])).add(&f.mul(&at[1])).neg();
            match k.sign_at(g.v.abs().max((e.v * at[0].v).abs()).max((f.v * at[1].v).abs())) {
                Ordering::Less => Second::Empty,
                Ordering::Equal if strict => Second::Empty,
                Ordering::Equal => Second::Point(at),
                Ordering::Greater => {
                    let k = k.div(&det);
                    let m = [k.mul(&d), k.mul(&b).neg(), k.mul(&a)];
                    Second::Conic(Conic { q: q.clone(), kind: Kind::Ellipse { at, m } })
                }
            }
        }
        Ordering::Equal => {
            if a.v < 0.0 || d.v < 0.0 {
                return Second::Not;
            }
            let c13 = b.mul(&f).sub(&d.mul(&e));
            let c23 = b.mul(&e).sub(&a.mul(&f));
            let flat = |c: &Num, x: f64, y: f64| c.sign_at(x.abs().max(y.abs())) == Ordering::Equal;
            // 平方の中身 n·p と、(n·p)²/w + 2(t/w)(n·p) + g
            let first = a.v >= d.v;
            let (n, w, t) = if first { ([a.clone(), b.clone()], a.clone(), e.clone()) } else { ([b.clone(), d.clone()], d.clone(), f.clone()) };
            if flat(&c13, b.v * f.v, d.v * e.v) && flat(&c23, b.v * e.v, a.v * f.v) {
                let in_root = t.mul(&t).sub(&w.mul(&g));
                return match in_root.sign_at(t.v * t.v) {
                    Ordering::Less => Second::Empty,
                    Ordering::Equal if strict => Second::Empty,
                    _ => {
                        let r = in_root.sqrt();
                        Second::Strip(vec![Half { n: n.clone(), c: r.sub(&t), strict }, Half { n: minus(&n), c: r.add(&t), strict }])
                    }
                };
            }
            // 軸の向き: Q d = 0 で、1 次の項が減る向き
            let along = turned(&n);
            let axis = if side(&[e.clone(), f.clone()], &along) == Ordering::Greater { minus(&along) } else { along };
            let dual = [d.mul(&g).sub(&f.mul(&f)), e.mul(&f).sub(&b.mul(&g)), a.mul(&g).sub(&e.mul(&e)), c13, c23];
            Second::Conic(Conic { q: q.clone(), kind: Kind::Parabola { dual, axis } })
        }
    }
}

/// $[1,x,y,x^2,xy,y^2]$ の値
fn value(q: &[Num; 6], p: &P2) -> f64 {
    let (x, y) = (p[0].v, p[1].v);
    [1.0, x, y, x * x, x * y, y * y].iter().zip(q).map(|(m, c)| m * c.v).sum()
}

/// 値の丸めの大きさ
fn size_of(q: &[Num; 6], p: [f64; 2]) -> f64 {
    let (x, y) = (p[0], p[1]);
    [1.0, x, y, x * x, x * y, y * y].iter().zip(q).map(|(m, c)| (m * c.v).abs()).sum::<f64>().max(1e-300)
}

impl Conic {
    /// 法線が u になる縁の点と、そこでの u·p（放物線で、その向きへ限りなく伸びるなら `None`）
    pub fn touch(&self, u: [f64; 2]) -> Option<([f64; 2], f64)> {
        match &self.kind {
            Kind::Ellipse { at, m } => {
                let to = [m[0].v * u[0] + m[1].v * u[1], m[1].v * u[0] + m[2].v * u[1]];
                let s = (u[0] * to[0] + u[1] * to[1]).max(0.0).sqrt();
                let p = [at[0].v + to[0] / s, at[1].v + to[1] / s];
                (s > 0.0).then_some((p, at[0].v * u[0] + at[1].v * u[1] + s))
            }
            Kind::Parabola { dual, axis } => {
                let (len, tilt) = (axis[0].v.hypot(axis[1].v), axis[0].v * u[0] + axis[1].v * u[1]);
                if tilt >= -1e-12 * len {
                    return None;
                }
                let [a, b, d, e, f] = [0, 1, 2, 3, 4].map(|k| dual[k].v);
                let w = e * u[0] + f * u[1];
                let h = (a * u[0] * u[0] + 2.0 * b * u[0] * u[1] + d * u[1] * u[1]) / (2.0 * w);
                Some(([(a * u[0] + b * u[1] - e * h) / w, (b * u[0] + d * u[1] - f * h) / w], h))
            }
        }
    }

    /// 縁との交点（直線 n·p = c）
    fn on_line(&self, n: &P2, c: &Num) -> Vec<P2> {
        let q = &self.q;
        let at = foot(&Half { n: n.clone(), c: c.clone(), strict: false });
        let d = turned(n);
        // p = at + s d を入れた 2 次式
        let sum = |v: Vec<Num>| v.into_iter().fold(zero(), |a, b| a.add(&b));
        let a = sum(vec![q[3].mul(&d[0]).mul(&d[0]), q[4].mul(&d[0]).mul(&d[1]), q[5].mul(&d[1]).mul(&d[1])]);
        let two = Num::whole(2);
        let b = sum(vec![
            q[1].mul(&d[0]),
            q[2].mul(&d[1]),
            two.mul(&q[3]).mul(&at[0]).mul(&d[0]),
            q[4].mul(&at[0].mul(&d[1]).add(&at[1].mul(&d[0]))),
            two.mul(&q[5]).mul(&at[1]).mul(&d[1]),
        ]);
        let g = sum(vec![q[0].clone(), q[1].mul(&at[0]), q[2].mul(&at[1]), q[3].mul(&at[0]).mul(&at[0]), q[4].mul(&at[0]).mul(&at[1]), q[5].mul(&at[1]).mul(&at[1])]);
        let to = |s: Num| [at[0].add(&s.mul(&d[0])), at[1].add(&s.mul(&d[1]))];
        let scale = [q[3].v, q[4].v, q[5].v].iter().fold(0.0f64, |m, v| m.max(v.abs())) * (d[0].v * d[0].v + d[1].v * d[1].v);
        if a.sign_at(scale) == Ordering::Equal {
            return if b.is_zero() { Vec::new() } else { vec![to(g.neg().div(&b))] };
        }
        let inside = b.mul(&b).sub(&Num::whole(4).mul(&a).mul(&g));
        match inside.sign_at((b.v * b.v).max((4.0 * a.v * g.v).abs())) {
            Ordering::Less => Vec::new(),
            Ordering::Equal => vec![to(b.neg().div(&two.mul(&a)))],
            Ordering::Greater => {
                let r = inside.sqrt();
                vec![to(b.neg().sub(&r).div(&two.mul(&a))), to(b.neg().add(&r).div(&two.mul(&a)))]
            }
        }
    }
}

/// 2 次の形どうしの縁の交点。同じ形（円と円など）なら共通の弦の直線から正確に、ほかは法線の向きで 1 周して数値で（2 つ目が真）
fn crossings(a: &Conic, b: &Conic) -> (Vec<P2>, bool) {
    let k = if a.q[3].v.abs() >= a.q[5].v.abs() { 3 } else { 5 };
    if !b.q[k].is_zero() {
        let by = a.q[k].div(&b.q[k]);
        let gap: [Num; 6] = std::array::from_fn(|i| a.q[i].sub(&by.mul(&b.q[i])));
        let near = |i: usize| gap[i].sign_at(a.q[k].v.abs()) == Ordering::Equal;
        if near(3) && near(4) && near(5) {
            let n = [gap[1].clone(), gap[2].clone()];
            return (if n.iter().all(Num::is_zero) { Vec::new() } else { a.on_line(&n, &gap[0].neg()) }, false);
        }
    }
    const STEPS: usize = 1440;
    let at = |t: f64| a.touch([t.cos(), t.sin()]).map(|(p, _)| p);
    let g = |p: [f64; 2]| value(&b.q, &[Num::of(p[0]), Num::of(p[1])]);
    let mut out = Vec::new();
    for i in 0..STEPS {
        let (mut lo, mut hi) = (i as f64 * std::f64::consts::TAU / STEPS as f64, (i + 1) as f64 * std::f64::consts::TAU / STEPS as f64);
        let (Some(p), Some(q)) = (at(lo), at(hi)) else { continue };
        let (first, last) = (g(p), g(q));
        if (first <= 0.0) == (last <= 0.0) {
            continue;
        }
        for _ in 0..60 {
            let mid = 0.5 * (lo + hi);
            let Some(p) = at(mid) else { break };
            if (g(p) <= 0.0) == (first <= 0.0) { lo = mid } else { hi = mid }
        }
        out.extend(at(lo).map(|p| p.map(Num::of)));
    }
    let any = !out.is_empty();
    (out, any)
}

impl Cut {
    /// 点が、`but` 番目の 2 次の条件を除いて、全部の条件を満たすか（丸めの分はゆるく）
    pub fn holds(&self, p: [f64; 2], but: Option<usize>) -> bool {
        const LOOSE: f64 = 1e-10;
        let half = |h: &Half| {
            let (a, b) = (h.n[0].v * p[0], h.n[1].v * p[1]);
            a + b - h.c.v <= LOOSE * a.abs().max(b.abs()).max(h.c.v.abs()).max(1e-300)
        };
        let conic = |c: &Conic| value(&c.q, &p.map(Num::of)) <= LOOSE * size_of(&c.q, p);
        self.halves.iter().all(half) && self.conics.iter().enumerate().all(|(k, c)| Some(k) == but || conic(c))
    }
}

/// 半平面と 2 次の形の共通部分。空なら `None`。`curve` は、縁の曲線の上だけの集合（$x^2+y^2=1,\ y\ge0$）か。2 つ目は、数値の交点を使ったか
fn cut(halves: Vec<Half>, conics: Vec<Conic>, curve: bool) -> Option<(Shape, bool)> {
    if let ([], [Conic { kind: Kind::Ellipse { at, m }, .. }]) = (halves.as_slice(), conics.as_slice()) {
        return Some((Shape::Hull { blobs: vec![Blob { at: at.clone(), round: round(m) }], rays: Vec::new() }, false));
    }
    let mut c = Cut { halves, conics, corners: Vec::new(), ray: None, sides: Vec::new() };
    let mut found: Vec<P2> = Vec::new();
    let mut rough = false;
    if !curve {
        for (i, a) in c.halves.iter().enumerate() {
            found.extend(c.halves[..i].iter().filter_map(|b| meet(a, b)));
        }
    }
    for (i, a) in c.conics.iter().enumerate() {
        found.extend(c.halves.iter().flat_map(|h| a.on_line(&h.n, &h.c)));
        for b in &c.conics[..i] {
            let (p, by_number) = crossings(a, b);
            rough |= by_number && p.iter().any(|p| c.holds([p[0].v, p[1].v], None));
            found.extend(p);
        }
    }
    found.retain(|p| c.holds([p[0].v, p[1].v], None));
    // 同じ点は 1 つに（角の順は使わない）
    let mut corners: Vec<P2> = Vec::new();
    for p in found {
        if !corners.iter().any(|q| (0..2).all(|k| (p[k].v - q[k].v).abs() <= 1e-9 * p[k].v.abs().max(1.0))) {
            corners.push(p);
        }
    }
    c.corners = corners;
    // 縁がどれか 1 つでも見えているか
    let shown = (0..720).any(|k| {
        let t = f64::from(k) * std::f64::consts::PI / 360.0;
        c.conics.iter().enumerate().any(|(i, a)| a.touch([t.cos(), t.sin()]).is_some_and(|(p, _)| c.holds(p, Some(i))))
    });
    if c.corners.is_empty() && !shown {
        return None;
    }
    // 限りなく伸びる向き: 全部が、同じ軸の放物線のとき
    let axes: Vec<&P2> = c.conics.iter().filter_map(|q| if let Kind::Parabola { axis, .. } = &q.kind { Some(axis) } else { None }).collect();
    if let (true, Some(d)) = (axes.len() == c.conics.len(), axes.first()) {
        let same = axes.iter().all(|a| side(a, d) == Ordering::Greater && side(a, &turned(d)) == Ordering::Equal);
        let goes = |v: &P2| c.halves.iter().all(|h| side(&h.n, v) != Ordering::Greater);
        if same && goes(d) {
            // 縁の曲線は、軸へ近づきながら横へも限りなく進む: 半平面が横も止めないとき
            let sides = [turned(d), minus(&turned(d))];
            let free = |s: &P2| c.halves.iter().all(|h| side(&h.n, d) == Ordering::Less || side(&h.n, s) != Ordering::Greater);
            c.sides = sides.into_iter().filter(free).collect();
            c.ray = Some((*d).clone());
        }
    }
    Some((Shape::Cut(c), rough))
}

/// 楕円の行列（円なら半径に）
pub fn round(m: &[Num; 3]) -> Round {
    if m[1].is_zero() && m[0].cmp(&m[2]) == Ordering::Equal { Round::Disk(m[0].sqrt()) } else { Round::Ellipse(m.clone()) }
}

// ---------------------------------------------------------------------------
// 集合を読む
// ---------------------------------------------------------------------------

fn xy() -> [Expr; 2] {
    [Expr::Var("x".into()), Expr::Var("y".into())]
}

/// 平面の集合を読む。空集合なら `Ok(None)`
pub fn read(s: &SetE) -> Result<Option<Found>, String> {
    read_at(s, 0)
}

fn bounded(s: &Shape) -> bool {
    match s {
        Shape::Hull { rays, .. } => rays.is_empty(),
        Shape::Cut(c) => c.ray.is_none(),
        Shape::Join(v) | Shape::Sum(v) => v.iter().all(bounded),
    }
}

/// 形の合併
pub fn joined(v: Vec<Found>) -> Option<Found> {
    let several = v.len() > 1;
    let (rough, open) = (v.iter().any(|f| f.rough), v.iter().any(|f| f.open));
    let mut one = None;
    let (mut all, mut lines, mut rest) = (Vec::new(), Vec::new(), Vec::new());
    for f in v {
        one = Some(f.convex);
        match f.shape {
            Shape::Hull { blobs, rays } => {
                all.extend(blobs);
                lines.extend(rays);
            }
            s => rest.push(s),
        }
    }
    // 点だけなら、凸包の頂点だけに
    if all.iter().all(|b| matches!(b.round, Round::Point)) && lines.is_empty() && !all.is_empty() {
        let Shape::Hull { blobs, .. } = points(all.into_iter().map(|b| b.at).collect()) else { return None };
        all = blobs;
    }
    if !all.is_empty() {
        rest.push(Shape::Hull { blobs: all, rays: lines });
    }
    let shape = if rest.len() == 1 { rest.remove(0) } else { Shape::Join(rest) };
    one.map(|c| Found { shape, convex: if several { None } else { c }, rough, open })
}

/// 太らせた多角形
fn of_body(b: &Body) -> Found {
    let round = if b.r.is_zero() { Round::Point } else { Round::Disk(b.r.clone()) };
    let blobs = b.v.iter().map(|p| Blob { at: p.clone(), round: round.clone() }).collect();
    Found::exact(Shape::Hull { blobs, rays: Vec::new() }, Some(true), b.uniform() != Some(true))
}

fn read_at(s: &SetE, depth: usize) -> Result<Option<Found>, String> {
    if depth > 32 {
        return Err("集合の定義が、自分自身を使っています".into());
    }
    if let SetE::Named(n) = s {
        if let Some(p) = crate::views::data::plane::corners_of(s) {
            return Ok((!p.is_empty()).then(|| Found::exact(points(p.iter().map(|p| p.map(Num::of)).collect()), Some(true), false)));
        }
        let Some(inner) = crate::expand::set_def(n) else {
            return Err(crate::views::setmath::reason(n).unwrap_or_else(|| format!("集合 {n} は定義されていません")));
        };
        return read_at(&inner, depth + 1);
    }
    if let SetE::Builder { cond, .. } = s {
        if let Some(f) = super::dual::known(cond) {
            return Ok(Some(f));
        }
    }
    if let Some(v) = shape::bodies(s) {
        return Ok(joined(v.iter().map(of_body).collect()));
    }
    match s {
        SetE::Empty => return Ok(None),
        SetE::Union(a, b) => return Ok(joined([read_at(a, depth + 1)?, read_at(b, depth + 1)?].into_iter().flatten().collect())),
        SetE::Closure(a) => return Ok(read_at(a, depth + 1)?.map(|f| Found { open: false, ..f })),
        SetE::Boundary(a) => {
            // 有界な集合の凸包は、縁の凸包と同じ
            let f = read_at(a, depth + 1)?;
            return match f {
                Some(f) if !bounded(&f.shape) => Err("限りなく伸びる集合の境界の支持関数は、まだ計算できません".into()),
                f => Ok(f.map(|f| Found { convex: Some(false), open: false, ..f })),
            };
        }
        SetE::Interior(a) => {
            let f = read_at(a, depth + 1)?;
            if let Some(f) = f.filter(|f| f.convex == Some(true) && wide(&f.shape)) {
                return Ok(Some(Found { open: true, ..f }));
            }
        }
        SetE::Product(parts) => {
            if let Some(f) = product(parts) {
                return Ok(f);
            }
        }
        SetE::Builder { point, cond } => {
            if let Formula::In(p, inner) = &**cond {
                if p == point {
                    return read_at(inner, depth + 1);
                }
            }
            if crate::bound::distinct_names(point).is_none() {
                return super::outline::image(point, cond).map(Some);
            }
        }
        _ => {}
    }
    by_clauses(s)
}

/// 内側のある形か（線分・点でない）
fn wide(s: &Shape) -> bool {
    match s {
        Shape::Hull { blobs, rays } => blobs.len() > 2 || !rays.is_empty() || blobs.iter().any(|b| !matches!(b.round, Round::Point)),
        _ => true,
    }
}

/// 区間（限りの無いものも）の直積
fn product(parts: &[SetE]) -> Option<Option<Found>> {
    let [a, b] = parts else { return None };
    let (a, b) = (shape::segments(a)?, shape::segments(b)?);
    let axis = |s: &Seg, k: usize| {
        let n = |v: i32| if k == 0 { [Num::whole(v), zero()] } else { [zero(), Num::whole(v)] };
        let lo = s.lo.iter().map(|(v, open)| Half { n: n(-1), c: v.neg(), strict: *open }).collect::<Vec<_>>();
        lo.into_iter().chain(s.hi.iter().map(|(v, open)| Half { n: n(1), c: v.clone(), strict: *open })).collect::<Vec<_>>()
    };
    let boxes = a.iter().flat_map(|p| b.iter().map(|q| axis(p, 0).into_iter().chain(axis(q, 1)).collect::<Vec<_>>()));
    Some(joined(boxes.filter_map(|h| polyhedron(&h).map(|s| Found::exact(s, Some(true), h.iter().any(|h| h.strict)))).collect()))
}

/// 条件を「かつ」のかたまりに分けて読む。半平面と 2 次の形で書けないかたまりがあれば、全体を数値の縁で
fn by_clauses(s: &SetE) -> Result<Option<Found>, String> {
    let at = xy();
    let cond = Formula::In(Expr::Tuple(at.to_vec()), s.clone());
    let Some(clauses) = shape::clauses(&cond, &["x".into(), "y".into()]) else {
        return Err("この集合の支持関数は、まだ計算できません（座標の等式・不等式で書いた平面の集合にしてください）".into());
    };
    let mut parts = Vec::new();
    for c in &clauses {
        match clause(c) {
            Some(f) => parts.extend(f),
            None => return super::outline::region(&clauses),
        }
    }
    Ok(joined(parts))
}

/// かたまり 1 つ。読めなければ `None`、空なら `Some(None)`
fn clause(lits: &[crate::logic::Lit]) -> Option<Option<Found>> {
    let vars = ["x", "y"];
    let (mut halves, mut conics) = (Vec::new(), Vec::new());
    let (mut open, mut curve) = (false, 0);
    let mut fixed: Vec<P2> = Vec::new();
    for l in lits {
        let strict = l.op == Op::Lt;
        open |= strict;
        let mut e = shape::difference(l)?;
        // √u ≤ c は u ≤ c²（c ≥ 0）
        if let Expr::Bin(BinOp::Sub, a, b) = &e {
            let number = (!vars.iter().any(|v| b.uses_var(v))).then(|| crate::views::setmath::number(b)).flatten();
            if let (Expr::Call(Func::Sqrt, u), Some(c), true) = (&**a, number, l.op != Op::Eq) {
                if c.v < 0.0 {
                    return Some(None);
                }
                e = sub(u.first()?.clone(), c.mul(&c).expr());
            }
        }
        let parts = shape::largest(&e, vars)?;
        if l.op == Op::Eq && parts.len() != 1 {
            return None;
        }
        for p in &parts {
            if let Some(h) = shape::half(p, strict) {
                if l.op == Op::Eq {
                    halves.push(Half { n: minus(&h.n), c: h.c.neg(), strict: false });
                }
                halves.push(h);
                continue;
            }
            match second(p, strict) {
                Second::Conic(c) => {
                    curve += usize::from(l.op == Op::Eq);
                    conics.push(c);
                }
                Second::Strip(h) if l.op != Op::Eq => halves.extend(h),
                Second::Point(p) => fixed.push(p),
                Second::Empty => return Some(None),
                _ => return None,
            }
        }
    }
    if !fixed.is_empty() {
        let probe = Cut { halves, conics, corners: Vec::new(), ray: None, sides: Vec::new() };
        let same = fixed.windows(2).all(|w| (0..2).all(|k| w[0][k].cmp(&w[1][k]) == Ordering::Equal));
        let inside = same && probe.holds([fixed[0][0].v, fixed[0][1].v], None);
        return Some(inside.then(|| Found::exact(points(vec![fixed.remove(0)]), Some(true), false)));
    }
    if conics.is_empty() {
        return Some(polyhedron(&halves).map(|s| Found::exact(s, Some(true), open)));
    }
    // 曲線の上の集合は、曲線が 1 本で、ほかの 2 次の条件が無いときだけ
    if curve > 1 || curve == 1 && conics.len() > 1 {
        return None;
    }
    let read = cut(halves, conics, curve == 1);
    Some(read.map(|(shape, rough)| Found { shape, convex: Some(curve == 0), rough, open }))
}

// ---------------------------------------------------------------------------
// 支持関数の式
// ---------------------------------------------------------------------------

fn num(v: f64) -> Expr {
    Expr::Num(v)
}

fn call(f: Func, v: Vec<Expr>) -> Expr {
    Expr::Call(f, v)
}

/// 角の判定の丸めの分（向きの長さに対して）
const TINY: f64 = 1e-12;

/// 向き: 成分と、長さ（単位の向きなら `None`）
pub struct Toward {
    pub u: [Expr; 2],
    pub length: Option<Expr>,
}

impl Toward {
    pub fn angle(t: Expr) -> Toward {
        Toward { u: [call(Func::Cos, vec![t.clone()]), call(Func::Sin, vec![t])], length: None }
    }

    pub fn vector(u: [Expr; 2]) -> Toward {
        let square = |e: &Expr| Expr::Bin(BinOp::Pow, Box::new(e.clone()), Box::new(num(2.0)));
        let length = call(Func::Sqrt, vec![add(square(&u[0]), square(&u[1]))]);
        Toward { u, length: Some(length) }
    }

    pub fn back(&self) -> Toward {
        Toward { u: self.u.clone().map(crate::diff::neg), length: self.length.clone() }
    }

    fn dot(&self, p: &P2) -> Expr {
        add(mul(p[0].expr(), self.u[0].clone()), mul(p[1].expr(), self.u[1].clone()))
    }

    fn times(&self, r: Expr) -> Expr {
        self.length.as_ref().map_or(r.clone(), |l| mul(r, l.clone()))
    }

    /// $\sqrt{u^TMu}$
    fn round(&self, m: &[Num; 3]) -> Expr {
        let [a, b] = &self.u;
        let square = |e: &Expr| Expr::Bin(BinOp::Pow, Box::new(e.clone()), Box::new(num(2.0)));
        let cross = mul(Num::whole(2).mul(&m[1]).expr(), mul(a.clone(), b.clone()));
        call(Func::Sqrt, vec![add(add(mul(m[0].expr(), square(a)), cross), mul(m[2].expr(), square(b)))])
    }

    /// 伸びる向き d へ進まない: $0\le\varepsilon|d||u|-d\cdot u$
    fn away(&self, d: &P2) -> Expr {
        sub(self.times(num(TINY * d[0].v.hypot(d[1].v))), self.dot(d))
    }
}

/// 条件（全部が 0 以上）を満たせば `then`、でなければ `other`
fn given(conds: Vec<Expr>, then: Expr, other: Expr) -> Expr {
    if conds.is_empty() {
        return then;
    }
    let mut args = vec![num(conds.len() as f64), num(0.0)];
    args.extend(conds);
    args.extend([then, num(0.0), num(0.0), other]);
    call(Func::Piece, args)
}

fn most(v: Vec<Expr>) -> Option<Expr> {
    crate::views::setmath::paired(v, Func::Max)
}

fn poly_at(q: &[Num; 6], p: &[Expr; 2]) -> Expr {
    let [x, y] = p;
    let terms = [num(1.0), x.clone(), y.clone(), mul(x.clone(), x.clone()), mul(x.clone(), y.clone()), mul(y.clone(), y.clone())];
    q.iter().zip(terms).filter(|(c, _)| !c.is_zero()).map(|(c, t)| mul(c.expr(), t)).reduce(add).unwrap_or(num(0.0))
}

/// 2 次の縁の、法線が u になる点・そこでの値・値のある条件
fn touching(c: &Conic, t: &Toward) -> ([Expr; 2], Expr, Vec<Expr>) {
    match &c.kind {
        Kind::Ellipse { at, m } => {
            let s = t.round(m);
            let to = |a: &Num, b: &Num, k: usize| add(at[k].expr(), crate::diff::div(add(mul(a.expr(), t.u[0].clone()), mul(b.expr(), t.u[1].clone())), s.clone()));
            let p = [to(&m[0], &m[1], 0), to(&m[1], &m[2], 1)];
            (p, add(t.dot(at), s), Vec::new())
        }
        Kind::Parabola { dual, axis } => {
            let [a, b, d, e, f] = dual;
            let [u, v] = &t.u;
            let line = |p: &Num, q: &Num| add(mul(p.expr(), u.clone()), mul(q.expr(), v.clone()));
            let w = line(e, f);
            let h = crate::diff::div(add(mul(u.clone(), line(a, b)), mul(v.clone(), line(b, d))), mul(num(2.0), w.clone()));
            let p = [
                crate::diff::div(sub(line(a, b), mul(e.expr(), h.clone())), w.clone()),
                crate::diff::div(sub(line(b, d), mul(f.expr(), h.clone())), w.clone()),
            ];
            // 軸と逆の向きだけ（同じ向き・横は限りなく伸びる）
            let down = sub(crate::diff::neg(t.dot(axis)), t.times(num(TINY * axis[0].v.hypot(axis[1].v))));
            (p, h, vec![down])
        }
    }
}

/// 支持関数の式。どの向きの式も書けないときは `None`
pub fn support(s: &Shape, t: &Toward) -> Option<Expr> {
    Some(match s {
        Shape::Hull { blobs, rays } => {
            // 同じ半径の円板は、中心の最大に半径を 1 回だけ足す
            let mut groups: Vec<(Round, Vec<Expr>)> = Vec::new();
            for b in blobs {
                let same = |r: &Round| match (r, &b.round) {
                    (Round::Point, Round::Point) => true,
                    (Round::Disk(r), Round::Disk(q)) => r.cmp(q) == Ordering::Equal,
                    (Round::Ellipse(m), Round::Ellipse(n)) => m.iter().zip(n).all(|(a, b)| a.cmp(b) == Ordering::Equal),
                    _ => false,
                };
                match groups.iter_mut().find(|g| same(&g.0)) {
                    Some(g) => g.1.push(t.dot(&b.at)),
                    None => groups.push((b.round.clone(), vec![t.dot(&b.at)])),
                }
            }
            let one = |(r, v): (Round, Vec<Expr>)| {
                let core = most(v)?;
                Some(match r {
                    Round::Point => core,
                    Round::Disk(r) => add(core, t.times(r.expr())),
                    Round::Ellipse(m) => add(core, t.round(&m)),
                })
            };
            let h = most(groups.into_iter().map(one).collect::<Option<_>>()?)?;
            given(rays.iter().map(|d| t.away(d)).collect(), h, num(f64::INFINITY))
        }
        Shape::Cut(c) => {
            let least = num(f64::NEG_INFINITY);
            let mut v: Vec<Expr> = c.corners.iter().map(|p| t.dot(p)).collect();
            for (k, q) in c.conics.iter().enumerate() {
                let (p, h, mut conds) = touching(q, t);
                conds.extend(c.halves.iter().map(|half| sub(half.c.expr(), add(mul(half.n[0].expr(), p[0].clone()), mul(half.n[1].expr(), p[1].clone())))));
                conds.extend(c.conics.iter().enumerate().filter(|(j, _)| *j != k).map(|(_, o)| crate::diff::neg(poly_at(&o.q, &p))));
                v.push(given(conds, h, least.clone()));
            }
            let h = most(v)?;
            let mut conds: Vec<Expr> = c.ray.iter().map(|d| t.away(d)).collect();
            // 軸に直角な向きでも、縁が横へ限りなく続く側へは ∞
            if let Some(d) = &c.ray {
                let down = sub(crate::diff::neg(t.dot(d)), t.times(num(TINY * d[0].v.hypot(d[1].v))));
                conds.extend(c.sides.iter().map(|s| call(Func::Max, vec![down.clone(), t.away(s)])));
            }
            given(conds, h, num(f64::INFINITY))
        }
        Shape::Join(v) => most(v.iter().map(|s| support(s, t)).collect::<Option<_>>()?)?,
        Shape::Sum(v) => v.iter().map(|s| support(s, t)).collect::<Option<Vec<_>>>()?.into_iter().reduce(add)?,
    })
}
