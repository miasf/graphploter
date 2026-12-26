//! 1 次の不等式だけの領域（区間の直積・$|x|\le1$・$|x|+|y|+|z|\le1$・単体・それらを回した断面）を、格子でなく半空間の切り取りで作る。
//!
//! 領域は半空間 $n_i\cdot p+d_i\le0$ の共通部分なので、境目の面は平面の多角形で、頂点は 3 枚の平面の交点になる。
//! 平面ごとの大きな四角をほかの半空間と表示範囲の箱で切れば、頂点は倍精度の丸めの分だけの誤差で求まる
//! （格子の道は、同じ立方体に 25 万個の三角形と数秒を使っていた）。
//!
//! 1 次式かどうかは、値の標本でなく命令列（[`Program::view`]）の形から決める。
//! 係数ごとに足し合わせた項の大きさの和も持ち、打ち消し合って丸めだけが残った係数は 0 とみなす。
//!
//! 内部の無い領域（1 点・線分・平面の多角形）と空も、頂点の並びの次元で分ける。`<` の縁は、内部の無い領域なら空にする。

use crate::eval::{OpView, Program};
use crate::functions::Func;
use crate::mesh::{Domain, Mesh};
use crate::parser::BinOp;

type P = [f64; 3];

/// 1 本の不等式から出る半空間の数の上限（$|x|$ の和を展開すると倍々に増える）
const MOST: usize = 64;
/// 領域全体の半空間の数の上限（面ごとに、ほかの全部で切る）
const MOST_ALL: usize = 512;
/// 浮動小数点の丸めの何倍までを 0 とみなすか
const ROUND: f64 = 4.0 * f64::EPSILON;

fn dot(a: P, b: P) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

fn sub(a: P, b: P) -> P {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

fn cross(a: P, b: P) -> P {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}

fn norm(a: P) -> f64 {
    dot(a, a).sqrt()
}

/// 1 次式 $c_0x+c_1y+c_2z+c_3$ と、係数ごとの、足し合わせた項の大きさの和
#[derive(Debug, Clone, Copy)]
struct Lin {
    c: [f64; 4],
    mag: [f64; 4],
}

impl Lin {
    fn constant(v: f64) -> Lin {
        Lin { c: [0.0, 0.0, 0.0, v], mag: [0.0, 0.0, 0.0, v.abs()] }
    }

    fn var(k: usize) -> Lin {
        let mut l = Lin::constant(0.0);
        l.c[k] = 1.0;
        l.mag[k] = 1.0;
        l
    }

    fn scale(self, k: f64) -> Lin {
        Lin { c: self.c.map(|v| v * k), mag: self.mag.map(|v| v * k.abs()) }
    }

    fn add(self, o: Lin) -> Lin {
        Lin { c: std::array::from_fn(|i| self.c[i] + o.c[i]), mag: std::array::from_fn(|i| self.mag[i] + o.mag[i]) }
    }

    fn is_constant(&self) -> bool {
        self.c[..3] == [0.0; 3]
    }
}

/// 命令の値の形: 1 次式の並びの最大（凸）か最小（凹）。1 本なら 1 次式
#[derive(Debug, Clone)]
struct Form {
    of: Vec<Lin>,
    max: bool,
}

impl Form {
    fn one(l: Lin) -> Form {
        Form { of: vec![l], max: true }
    }

    fn line(&self) -> Option<Lin> {
        (self.of.len() == 1).then(|| self.of[0])
    }

    fn constant(&self) -> Option<f64> {
        self.line().filter(Lin::is_constant).map(|l| l.c[3])
    }

    fn scale(&self, k: f64) -> Form {
        Form { of: self.of.iter().map(|l| l.scale(k)).collect(), max: self.max == (k >= 0.0) }
    }

    /// 2 つの向き（最大・最小）がそろうとき、その向き。1 次式はどちらにもなる
    fn side(&self, o: &Form) -> Option<bool> {
        match (self.of.len(), o.of.len()) {
            (1, _) => Some(o.max),
            (_, 1) => Some(self.max),
            _ => (self.max == o.max).then_some(self.max),
        }
    }

    /// 最大どうしの和は、組ごとの和の最大
    fn add(&self, o: &Form) -> Option<Form> {
        let max = self.side(o)?;
        (self.of.len() * o.of.len() <= MOST).then(|| Form { of: self.of.iter().flat_map(|a| o.of.iter().map(|b| a.add(*b))).collect(), max })
    }

    /// 最大（`max`）か最小の中に、もう片方を並べる
    fn join(&self, o: &Form, max: bool) -> Option<Form> {
        let fits = |f: &Form| f.of.len() == 1 || f.max == max;
        (fits(self) && fits(o) && self.of.len() + o.of.len() <= MOST).then(|| Form { of: self.of.iter().chain(&o.of).copied().collect(), max })
    }
}

/// 式を 1 次式の最大・最小の形に読む。読めなければ None
fn read(prog: &Program) -> Option<Form> {
    if prog.vars().len() != 3 {
        return None;
    }
    let (ops, out) = prog.view();
    // 使わない命令（読めないもの）があっても、答えに関係しなければよいので、命令ごとに Option で持つ
    let mut forms: Vec<Option<Form>> = Vec::with_capacity(ops.len());
    for op in &ops {
        let at = |k: usize| forms.get(k).cloned().flatten();
        let form = (|| {
            Some(match op {
                OpView::Const(c) => Form::one(Lin::constant((c.im == 0.0 && c.re.is_finite()).then_some(c.re)?)),
                OpView::Var(k) => Form::one(Lin::var((*k < 3).then_some(*k)?)),
                OpView::Neg(a) => at(*a)?.scale(-1.0),
                OpView::Bin(BinOp::Add, a, b) => at(*a)?.add(&at(*b)?)?,
                OpView::Bin(BinOp::Sub, a, b) => at(*a)?.add(&at(*b)?.scale(-1.0))?,
                OpView::Bin(BinOp::Mul, a, b) => {
                    let (a, b) = (at(*a)?, at(*b)?);
                    match (a.constant(), b.constant()) {
                        (Some(k), _) => b.scale(k),
                        (_, Some(k)) => a.scale(k),
                        _ => return None,
                    }
                }
                OpView::Bin(BinOp::Div, a, b) => {
                    let k = at(*b)?.constant().filter(|k| *k != 0.0 && (1.0 / k).is_finite())?;
                    let mut f = at(*a)?.scale(k.signum());
                    for l in &mut f.of {
                        l.c.iter_mut().chain(&mut l.mag).for_each(|v| *v /= k.abs());
                    }
                    f
                }
                OpView::Bin(BinOp::Pow, a, b) => at(*a).filter(|_| at(*b).and_then(|e| e.constant()) == Some(1.0))?,
                OpView::Call(Func::Re | Func::Conj, a) if a.len() == 1 => at(a[0])?,
                OpView::Call(Func::Abs, a) if a.len() == 1 => {
                    let f = at(a[0])?;
                    // |1 次式| = max(l, −l)。中身が最大・最小の形なら、max(f, −f) の向きがそろわないので読まない
                    f.line()?;
                    f.join(&f.scale(-1.0), true)?
                }
                OpView::Call(f @ (Func::Max | Func::Min), args) if !args.is_empty() => {
                    let max = *f == Func::Max;
                    let mut out = at(args[0])?;
                    for a in &args[1..] {
                        out = out.join(&at(*a)?, max)?;
                    }
                    out
                }
                _ => return None,
            })
        })();
        forms.push(form.filter(|f| f.of.iter().all(|l| l.mag.iter().all(|v| v.is_finite()))));
    }
    forms.get(out).cloned().flatten()
}

/// 半空間（1 次式 ≤ 0、`strict` なら < 0）
#[derive(Debug, Clone, Copy)]
pub struct Half {
    line: Lin,
    strict: bool,
}

/// 不等式 G_i ≤ 0（`strict` なら < 0）が全部 1 次なら、半空間の並び。1 本でも 1 次でなければ None
pub fn half_spaces(cuts: &[Program], strict: &[bool]) -> Option<Vec<Half>> {
    let mut out = Vec::new();
    for (i, g) in cuts.iter().enumerate() {
        let f = read(g)?;
        if !f.max && f.of.len() > 1 {
            return None; // min(…) ≤ 0 は和集合
        }
        out.extend(f.of.into_iter().map(|line| Half { line, strict: strict.get(i) == Some(&true) }));
        if out.len() > MOST_ALL {
            return None;
        }
    }
    (!out.is_empty()).then_some(out)
}

/// 境目の多角形（外向きの単位法線・頂点・その縁を含まないか）
#[derive(Debug, Clone)]
pub struct Face {
    pub normal: P,
    pub points: Vec<P>,
    pub strict: bool,
}

/// 表示範囲の中の領域
#[derive(Debug, Clone)]
pub enum Shape {
    Empty,
    Point(P),
    Segment(P, P),
    /// 内部の無い平面の多角形
    Flat(Face),
    /// 内部のある多面体の、不等式の境目の面（表示範囲の端の面は入れない。無ければ範囲の全体）
    Solid(Vec<Face>),
}

impl Shape {
    /// 領域の頂点（内部のあるときは、不等式の境目の面の頂点）
    pub fn points(&self) -> Vec<P> {
        match self {
            Shape::Empty => Vec::new(),
            Shape::Point(p) => vec![*p],
            Shape::Segment(p, q) => vec![*p, *q],
            Shape::Flat(f) => f.points.clone(),
            Shape::Solid(faces) => faces.iter().flat_map(|f| f.points.iter().copied()).collect(),
        }
    }
}

/// 正規化した平面（中心を原点にした座標で $n\cdot p+d\le0$）
#[derive(Debug, Clone, Copy)]
struct Plane {
    n: P,
    d: f64,
    tol: f64,
    strict: bool,
    /// 表示範囲の箱の面（描かない。端のふたが描く）
    edge: bool,
}

impl Plane {
    fn at(&self, p: P) -> f64 {
        dot(self.n, p) + self.d
    }
}

/// 凸多角形（1・2 点に縮んだものも）を半空間で切る
fn clip(poly: &[P], h: &Plane) -> Vec<P> {
    let mut out = Vec::with_capacity(poly.len() + 1);
    for k in 0..poly.len() {
        let (a, b) = (poly[k], poly[(k + 1) % poly.len()]);
        let (fa, fb) = (h.at(a), h.at(b));
        if fa <= h.tol {
            out.push(a);
        }
        if (fa < -h.tol && fb > h.tol) || (fa > h.tol && fb < -h.tol) {
            let t = fa / (fa - fb);
            out.push([0, 1, 2].map(|c| a[c] + t * (b[c] - a[c])));
        }
    }
    out
}

/// 平面の上の大きな四角（1 辺は 2·`size`。中心は原点にいちばん近い点）。向きは法線の左回り
fn square(h: &Plane, size: f64) -> Vec<P> {
    let least = (0..3).min_by(|&a, &b| h.n[a].abs().total_cmp(&h.n[b].abs())).unwrap_or(0);
    let mut e = [0.0; 3];
    e[least] = 1.0;
    let u = cross(e, h.n);
    let u = u.map(|v| v / norm(u));
    let v = cross(h.n, u);
    [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)].map(|(s, t)| [0, 1, 2].map(|c| -h.d * h.n[c] + size * (s * u[c] + t * v[c]))).to_vec()
}

/// 続けて並ぶ同じ点を 1 つに
fn distinct(poly: Vec<P>, tol: f64) -> Vec<P> {
    let mut out: Vec<P> = Vec::with_capacity(poly.len());
    for p in poly {
        if out.last().is_none_or(|q| norm(sub(p, *q)) > tol) {
            out.push(p);
        }
    }
    while out.len() > 1 && norm(sub(out[0], out[out.len() - 1])) <= tol {
        out.pop();
    }
    out
}

fn area(poly: &[P]) -> f64 {
    let sum = (1..poly.len().saturating_sub(1)).fold([0.0; 3], |s: P, k| {
        let c = cross(sub(poly[k], poly[0]), sub(poly[k + 1], poly[0]));
        [s[0] + c[0], s[1] + c[1], s[2] + c[2]]
    });
    0.5 * norm(sum)
}

/// 中心を原点に移して正規化した平面。変数の無い不等式は、成り立てば捨て、成り立たなければ Err
fn planes(halves: &[Half], center: P, size: f64) -> Result<Vec<Plane>, ()> {
    let mut out: Vec<Plane> = Vec::new();
    for h in halves {
        let (c, mag) = (h.line.c, h.line.mag);
        // 打ち消し合って丸めだけが残った係数は 0
        let n: P = std::array::from_fn(|k| if c[k].abs() <= ROUND * mag[k] { 0.0 } else { c[k] });
        let d = dot(n, center) + c[3];
        let slack = ROUND * (mag[3] + (0..3).map(|k| mag[k] * center[k].abs()).sum::<f64>());
        let len = norm(n);
        if len == 0.0 {
            if d > slack || (h.strict && d >= -slack) {
                return Err(());
            }
            continue;
        }
        let new = Plane { n: n.map(|v| v / len), d: d / len, tol: slack / len + 1e-13 * size, strict: h.strict, edge: false };
        if !(new.d.is_finite() && new.tol.is_finite()) {
            return Err(());
        }
        add(&mut out, new);
    }
    Ok(out)
}

/// 平面を足す。同じ向きの平面は、きついほうだけを残す
fn add(all: &mut Vec<Plane>, new: Plane) {
    match all.iter_mut().find(|p| norm(sub(p.n, new.n)) <= 1e-13) {
        Some(old) => {
            let tol = old.tol.max(new.tol);
            if new.d > old.d + tol {
                *old = new;
            } else if new.d >= old.d - tol {
                old.strict |= new.strict;
                old.edge |= new.edge;
                old.tol = tol;
            }
        }
        None => all.push(new),
    }
}

/// 表示範囲の箱の中心と、対角線の長さ
fn frame(dom: Domain) -> (P, f64) {
    ([0, 1, 2].map(|c| 0.5 * (dom.lo[c] + dom.hi[c])), norm(sub(dom.hi, dom.lo)))
}

/// 半空間の共通部分と表示範囲の箱 `dom`
pub fn solve(halves: &[Half], dom: Domain) -> Shape {
    let (center, size) = frame(dom);
    let Ok(mut all) = planes(halves, center, size) else { return Shape::Empty };
    for c in 0..3 {
        for s in [1.0, -1.0] {
            let mut n = [0.0; 3];
            n[c] = s;
            add(&mut all, Plane { n, d: -0.5 * (dom.hi[c] - dom.lo[c]), tol: 1e-13 * size, strict: false, edge: true });
        }
    }
    let faces: Vec<(Plane, Vec<P>)> = all
        .iter()
        .enumerate()
        .filter(|(_, h)| h.d.abs() <= size)
        .map(|(i, h)| {
            let poly = all.iter().enumerate().filter(|(j, _)| *j != i).fold(square(h, 2.0 * size), |p, (_, o)| if p.is_empty() { p } else { clip(&p, o) });
            (*h, poly)
        })
        .collect();
    let verts: Vec<P> = faces.iter().flat_map(|f| f.1.iter().copied()).collect();
    let Some(&first) = verts.first() else { return Shape::Empty };
    // 頂点の並びの次元（1 点・線分・平面・立体）
    let tol = 32.0 * all.iter().map(|h| h.tol).filter(|t| *t < 1e-6 * size).fold(1e-13 * size, f64::max);
    let farthest = |f: &dyn Fn(P) -> f64| verts.iter().copied().max_by(|a, b| f(*a).total_cmp(&f(*b))).unwrap_or(first);
    let a = farthest(&|p| norm(sub(p, first)));
    let b = farthest(&|p| norm(sub(p, a)));
    let along = sub(b, a);
    let length = norm(along);
    let back = |p: P| -> P { std::array::from_fn(|c| p[c] + center[c]) };
    let off_line = |p: P| if length > 0.0 { norm(cross(sub(p, a), along)) / length } else { 0.0 };
    let c = farthest(&off_line);
    let width = off_line(c);
    let up = cross(along, sub(c, a));
    let off_plane = |p: P| if norm(up) > 0.0 { (dot(sub(p, a), up) / norm(up)).abs() } else { 0.0 };
    let thick = off_plane(farthest(&off_plane));
    // 内部が無いとき、領域の全体が `<` の縁の上に乗っていれば、1 点も残らない
    let none_left = || all.iter().any(|h| h.strict && verts.iter().all(|p| h.at(*p) >= -tol));
    if thick <= tol {
        if none_left() {
            return Shape::Empty;
        }
        if length <= tol {
            return Shape::Point(back(a));
        }
        if width <= tol {
            return Shape::Segment(back(a), back(b));
        }
        let Some((h, poly)) = faces.into_iter().max_by(|x, y| area(&x.1).total_cmp(&area(&y.1))) else { return Shape::Empty };
        return Shape::Flat(Face { normal: h.n, points: distinct(poly, tol).into_iter().map(back).collect(), strict: false });
    }
    Shape::Solid(
        faces
            .into_iter()
            .filter(|(h, _)| !h.edge)
            .filter_map(|(h, poly)| {
                let points = distinct(poly, tol);
                // 角や稜線に触れるだけの平面
                (points.len() >= 3 && area(&points) > tol * length).then(|| Face { normal: h.n, points: points.into_iter().map(back).collect(), strict: h.strict })
            })
            .collect(),
    )
}

/// 平面「座標 `axis` = `pos`」での領域の切り口の多角形（表示範囲の中。面積が無ければ空の並び）
pub fn section(halves: &[Half], dom: Domain, axis: usize, pos: f64) -> Vec<P> {
    let (center, size) = frame(dom);
    let Ok(all) = planes(halves, center, size) else { return Vec::new() };
    let (u, v) = ((axis + 1) % 3, (axis + 2) % 3);
    let mut poly: Vec<P> = [(false, false), (true, false), (true, true), (false, true)]
        .iter()
        .map(|&(s, t)| {
            let mut p = [0.0; 3];
            p[axis] = pos - center[axis];
            p[u] = (if s { dom.hi[u] } else { dom.lo[u] }) - center[u];
            p[v] = (if t { dom.hi[v] } else { dom.lo[v] }) - center[v];
            p
        })
        .collect();
    for h in &all {
        poly = clip(&poly, h);
        if poly.is_empty() {
            return poly;
        }
    }
    let poly = distinct(poly, 1e-12 * size);
    let on_open = all.iter().any(|h| h.strict && poly.iter().all(|p| h.at(*p) >= -h.tol));
    if poly.len() < 3 || on_open || area(&poly) <= 1e-12 * size * size {
        return Vec::new();
    }
    poly.into_iter().map(|p| std::array::from_fn(|c| p[c] + center[c])).collect()
}

/// 多角形の面を三角形に（頂点は面ごとに持つので、角が立つ）
pub fn mesh_of(faces: &[Face]) -> Mesh {
    let mut m = Mesh::default();
    for f in faces {
        let base = (m.positions.len() / 3) as u32;
        for p in &f.points {
            m.positions.extend(crate::origin::p32(*p));
            m.normals.extend(f.normal.map(|v| v as f32));
        }
        for k in 1..f.points.len() as u32 - 1 {
            m.indices.extend([base, base + k, base + k + 1]);
        }
    }
    m
}

/// 三角形の上に散らした点（位置の並び）と、三角形ごとの、点 `p` にいちばん近い点。境目までの距離を測るのに使う
pub fn spread(m: &Mesh, p: P) -> Vec<f32> {
    const N: usize = 48;
    let mut out = Vec::new();
    for t in m.indices.chunks_exact(3) {
        let v = |k: usize| crate::origin::abs3(&m.positions[3 * t[k] as usize..3 * t[k] as usize + 3]);
        let (a, b, c) = (v(0), v(1), v(2));
        let mix = |s: f64, r: f64| -> P { std::array::from_fn(|i| a[i] + s * (b[i] - a[i]) + r * (c[i] - a[i])) };
        for i in 0..=N {
            for j in 0..=N - i {
                out.extend(crate::origin::p32(mix(i as f64 / N as f64, j as f64 / N as f64)));
            }
        }
        out.extend(crate::origin::p32(nearest(p, [a, b, c])));
    }
    out
}

/// 三角形の上の、点 `p` にいちばん近い点
fn nearest(p: P, [a, b, c]: [P; 3]) -> P {
    let n = cross(sub(b, a), sub(c, a));
    let inside = [(a, b), (b, c), (c, a)].iter().all(|&(u, v)| dot(cross(sub(v, u), sub(p, u)), n) >= 0.0);
    if inside && norm(n) > 0.0 {
        let t = dot(sub(p, a), n) / dot(n, n);
        return std::array::from_fn(|i| p[i] - t * n[i]);
    }
    let on = |u: P, v: P| -> P {
        let d = sub(v, u);
        let t = if dot(d, d) > 0.0 { (dot(sub(p, u), d) / dot(d, d)).clamp(0.0, 1.0) } else { 0.0 };
        std::array::from_fn(|i| u[i] + t * d[i])
    };
    [on(a, b), on(b, c), on(c, a)].into_iter().min_by(|x, y| norm(sub(*x, p)).total_cmp(&norm(sub(*y, p)))).unwrap_or(a)
}

#[cfg(test)]
mod tests {
    use super::*;

    const BOX: Domain = Domain { lo: [-5.0; 3], hi: [5.0; 3] };

    fn halves(rows: &[&str], strict: &[bool]) -> Option<Vec<Half>> {
        let cuts: Vec<Program> = rows.iter().map(|r| crate::equation::compile_vars(r, &["x", "y", "z"], &crate::eval::Params::new()).unwrap()).collect();
        half_spaces(&cuts, strict)
    }

    fn shape(rows: &[&str], strict: &[bool]) -> Shape {
        solve(&halves(rows, strict).unwrap_or_else(|| panic!("{rows:?} が 1 次と読めない")), BOX)
    }

    fn solid(rows: &[&str]) -> Vec<Face> {
        match shape(rows, &[]) {
            Shape::Solid(f) => f,
            s => panic!("{rows:?}: {s:?}"),
        }
    }

    /// 閉じた多面体の体積（発散定理: 面ごとに 面積 × 高さ / 3）と表面積・頂点の数
    fn measure(faces: &[Face]) -> (f64, f64, usize) {
        let mut verts: Vec<P> = Vec::new();
        let (mut vol, mut surf) = (0.0, 0.0);
        for f in faces {
            let s = area(&f.points);
            // 頂点の回り方と法線の向きが合っている
            let c = cross(sub(f.points[1], f.points[0]), sub(f.points[2], f.points[0]));
            assert!(dot(c, f.normal) > 0.0, "{f:?}");
            vol += s * dot(f.points[0], f.normal) / 3.0;
            surf += s;
            for p in &f.points {
                if verts.iter().all(|q| norm(sub(*p, *q)) > 1e-9) {
                    verts.push(*p);
                }
            }
        }
        (vol, surf, verts.len())
    }

    fn close(a: f64, b: f64) -> bool {
        (a - b).abs() <= 1e-12 * (1.0 + b.abs())
    }

    #[test]
    fn known_polyhedra_have_exact_volume_area_and_corners() {
        let r2 = 2f64.sqrt();
        let r3 = 3f64.sqrt();
        for (rows, faces, vol, surf, verts) in [
            (vec!["-1-x", "x-1", "-1-y", "y-1", "-1-z", "z-1"], 6, 8.0, 24.0, 8),
            (vec!["abs(x)-1", "abs(y)-2", "abs(z)-3"], 6, 48.0, 88.0, 8),
            (vec!["max(abs(x),abs(y),abs(z))-1"], 6, 8.0, 24.0, 8),
            // 正八面体・単体（体積 1/6、斜めの面は √3/2）
            (vec!["abs(x)+abs(y)+abs(z)-1"], 8, 4.0 / 3.0, 4.0 * r3, 6),
            (vec!["-x", "-y", "-z", "x+y+z-1"], 4, 1.0 / 6.0, 1.5 + r3 / 2.0, 4),
            // 係数で割る・掛ける、(x+y)/2 の形
            (vec!["abs((x+y)/2)-1", "abs(3(x-y))-6", "abs(z)-1"], 6, 16.0, 16.0 + 16.0 * r2, 8),
        ] {
            let f = solid(&rows);
            let (v, s, n) = measure(&f);
            assert_eq!((f.len(), n), (faces, verts), "{rows:?}");
            assert!(close(v, vol) && close(s, surf), "{rows:?}: 体積 {v}・表面積 {s}");
        }
    }

    #[test]
    fn turned_cube_section_reaches_two_over_root_three() {
        // 立方体 [−1, 1]³ を z 軸のまわりに 30° 回した断面 y = 0: |x cos 30°| ≤ 1 と |x sin 30°| ≤ 1 のきついほうで |x| ≤ 2/√3
        let (c, s) = ((std::f64::consts::PI / 6.0).cos(), 0.5);
        let f = solid(&[&format!("abs({c}x)-1"), &format!("abs({s}x)-1"), "abs(y)-1", "abs(z)-1"]);
        assert_eq!(f.len(), 6); // |x|/2 ≤ 1 は働かない
        let reach = f.iter().flat_map(|f| &f.points).fold(0.0f64, |m, p| m.max(p[0]));
        assert!(close(reach, 2.0 / 3f64.sqrt()), "{reach}");
        // 立方体の対角線に垂直な、中心を通る断面は辺 √2 の正六角形。その角柱（高さ 2·h）の体積は 3√3·2h
        let (a, b) = (1.0 / 2f64.sqrt(), 1.0 / 6f64.sqrt());
        let f = solid(&[&format!("abs({a}x+{b}y)-1"), &format!("abs({b}y-{a}x)-1"), &format!("abs({}y)-1", 2.0 * b), "abs(z)-1"]);
        let (v, _, n) = measure(&f);
        assert_eq!((f.len(), n), (8, 12));
        assert!(close(v, 6.0 * 3f64.sqrt()), "{v}");
    }

    #[test]
    fn regions_without_inside_are_a_point_a_segment_or_a_polygon() {
        assert!(matches!(shape(&["-x", "-y", "-z", "x+y+z"], &[]), Shape::Point(p) if norm(p) < 1e-12));
        assert!(matches!(shape(&["abs(x-1)+abs(y)+abs(z)"], &[]), Shape::Point(p) if norm(sub(p, [1.0, 0.0, 0.0])) < 1e-12));
        let Shape::Segment(p, q) = shape(&["abs(x)", "abs(y-1)", "abs(z)-2"], &[]) else { panic!() };
        assert!(close(norm(sub(p, q)), 4.0) && close(p[1], 1.0) && p[0].abs() < 1e-12);
        // 斜めの正三角形 x + y + z = 1（x, y, z ≥ 0）: 面積 √3/2
        let Shape::Flat(f) = shape(&["-x", "-y", "-z", "abs(x+y+z-1)"], &[]) else { panic!() };
        assert_eq!(f.points.len(), 3);
        assert!(close(area(&f.points), 3f64.sqrt() / 2.0));
        // 範囲で切れる線
        let Shape::Segment(p, q) = shape(&["abs(x)", "abs(y)"], &[]) else { panic!() };
        assert!(close(norm(sub(p, q)), 10.0));
    }

    #[test]
    fn strict_edges_and_empty_regions() {
        assert!(matches!(shape(&["x", "-x"], &[true, false]), Shape::Empty));
        assert!(matches!(shape(&["x", "-x"], &[false, true]), Shape::Empty));
        assert!(matches!(shape(&["x", "-x"], &[false, false]), Shape::Flat(_)));
        assert!(matches!(shape(&["-x", "-y", "-z", "x+y+z"], &[false, false, false, true]), Shape::Empty));
        assert!(matches!(shape(&["x+y+z", "1-x-y-z"], &[]), Shape::Empty));
        assert!(matches!(shape(&["x-x+1"], &[]), Shape::Empty));
        assert!(matches!(shape(&["x-20"], &[]), Shape::Solid(f) if f.is_empty()));
        assert!(matches!(shape(&["20-x"], &[]), Shape::Empty));
        // 開いた縁の印は、その面にだけ付く
        let Shape::Solid(f) = shape(&["-x", "x-1", "abs(y)-1", "abs(z)-1"], &[true, false, false, false]) else { panic!() };
        assert!(f.iter().all(|f| f.strict == (f.normal[0] < -0.5)));
    }

    #[test]
    fn unbounded_regions_stop_at_the_view() {
        // 半空間 x + y + z ≤ 0: 立方体の中心を通る正六角形（辺 5√2、面積 (3√3/2)·50）
        let f = solid(&["x+y+z"]);
        assert_eq!((f.len(), f[0].points.len()), (1, 6));
        assert!(close(area(&f[0].points), 75.0 * 3f64.sqrt()));
        // 表示範囲の端と重なる面は描かない（端のふたが描く）
        assert!(solid(&["x-5"]).is_empty());
        // 端のふた: 単体を z = 0.5 で切ると、面積 1/8
        let h = halves(&["-x", "-y", "-z", "x+y+z-1"], &[]).unwrap();
        let p = section(&h, BOX, 2, 0.5);
        assert!(p.len() == 3 && close(area(&p), 0.125), "{p:?}");
        assert!(section(&h, BOX, 2, 1.5).is_empty());
    }

    #[test]
    fn tiny_and_far_regions_keep_their_corners() {
        let Shape::Solid(f) = shape(&["abs(x-0.1)-10^(-7)", "abs(y)-10^(-7)", "abs(z)-10^(-7)"], &[]) else { panic!() };
        assert!(f.len() == 6 && f.iter().flat_map(|f| &f.points).all(|p| (p[1].abs() - 1e-7).abs() < 1e-13));
        let far = Domain { lo: [1e9 - 5.0, -5.0, -5.0], hi: [1e9 + 5.0, 5.0, 5.0] };
        let Shape::Solid(f) = solve(&halves(&["abs(x-1000000000)-1", "abs(y)-1", "abs(z)-1"], &[]).unwrap(), far) else { panic!() };
        assert_eq!(f.len(), 6);
        assert!(f.iter().flat_map(|f| &f.points).all(|p| ((p[0] - 1e9).abs() - 1.0).abs() < 1e-6));
    }

    #[test]
    fn curved_and_joined_regions_are_left_to_the_grid() {
        for rows in [vec!["x^2+y^2-1"], vec!["min(x,y)"], vec!["1-abs(x)"], vec!["x y-1"], vec!["-x", "sqrt(y)-1"], vec!["1/x"], vec!["abs(abs(x)-1)-1"]] {
            assert!(halves(&rows, &[]).is_none(), "{rows:?}");
        }
        // −min(x, y) ≤ 0 は x, y ≥ 0
        assert_eq!(halves(&["-min(x,y)"], &[]).unwrap().len(), 2);
    }
}
