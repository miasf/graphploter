//! 数値で求めた点で、式が本当にその値を取るか。
//!
//! 連立の点は「符号が変わる所」から求めるので、2 種類の間違いが出る。
//!
//! - **値を取らない点が入る**: $\lfloor x\rfloor+y=3$ と円の $(2,2)$（$x\to2^-$ の極限だけが 3）、$\frac{xy}{x^2+y^2}=0$ と $y=x^2$ の原点
//!   （0 で割る）。求めた点は丸めの分だけ跳び・穴からずれているので、その点の値を計算しても分からない
//! - **定義域の端の点が落ちる**: $y=\sqrt x$ と $y=x$ の原点。端の向こうに値が無いので、符号が変わらない
//!
//! ここでは、点が `slack` までずれていることを知った上で式を 1 命令ずつ計算する（[`Tape::value`]）。命令の引数が、値の跳ぶ所・
//! 定義域の端・0 で割る所から、ずれの分より近ければ、ちょうどその所にあるとみなす。

use crate::eval::{OpView, Program};
use crate::functions::Func;
use crate::mesh::{self, Domain};
use crate::parser::BinOp;
use num_complex::Complex64 as C;

type P3 = [f64; 3];

/// 点のずれの見込み: マスの大きさのこの倍
const SLACK: f64 = 1e-5;
/// 中心と、座標ごとの ±
const PROBES: usize = 7;

/// 1 つの命令の値: 中心と、`slack` だけずらした 6 点での値（跳びの所では、中心と同じ枝の値）。値が無ければ None
type Cell = Option<[C; PROBES]>;

/// 1 命令ずつ計算する式
pub(crate) struct Tape {
    ops: Vec<OpView>,
    root: usize,
    dims: usize,
}

impl Tape {
    /// 1 命令ずつ計算できない式（点ごとの極限など）なら None
    pub fn new(prog: &Program) -> Option<Tape> {
        let (ops, root) = prog.view();
        (!ops.iter().any(|o| matches!(o, OpView::Other))).then_some(Tape { ops, root, dims: prog.vars().len() })
    }

    fn cells(&self, p: P3, slack: f64) -> Vec<Cell> {
        let mut out: Vec<Cell> = Vec::with_capacity(self.ops.len());
        for op in &self.ops {
            let v = cell(op, &out, p, slack, self.dims);
            out.push(v);
        }
        out
    }

    /// 点 `p`（`slack` までずれている）での値と、ずれのために動く幅。定義されなければ None
    pub fn value(&self, p: P3, slack: f64) -> Option<(f64, f64)> {
        let v = self.cells(p, slack)[self.root]?;
        let wide = spread(&v);
        (v[0].im.abs() <= wide + 1e-9 * (1.0 + v[0].re.abs()) && v[0].re.is_finite()).then_some((v[0].re, wide))
    }

    /// 点 `p`（`slack` までずれている）で、値が 0 か
    pub fn vanishes(&self, p: P3, slack: f64) -> bool {
        self.value(p, slack).is_some_and(|(v, wide)| v.abs() <= 4.0 * wide + 1e-12)
    }
}

/// ずらした点での値の、中心の値からのずれの最大（値の無い点は数えない）と、丸めの分
fn spread(v: &[C; PROBES]) -> f64 {
    let most = v[1..].iter().map(|w| (w - v[0]).norm()).filter(|d| d.is_finite()).fold(0.0, f64::max);
    most + 1e-14 * v[0].norm()
}

/// 値 `v` が `at` から、ずれの分より近いか
fn close(v: &[C; PROBES], at: f64) -> bool {
    (v[0] - at).norm() <= 2.0 * spread(v) + 1e-13 * (1.0 + at.abs())
}

/// 全部の点で同じ値
fn flat(v: f64) -> Cell {
    Some([C::new(v, 0.0); PROBES])
}

fn each(f: impl Fn(usize) -> C) -> Cell {
    let v: [C; PROBES] = std::array::from_fn(f);
    (v[0].re.is_finite() && v[0].im.is_finite()).then_some(v)
}

fn cell(op: &OpView, done: &[Cell], p: P3, slack: f64, dims: usize) -> Cell {
    match op {
        OpView::Const(c) => Some([*c; PROBES]),
        OpView::Var(k) => each(|j| C::new(p[*k] + if *k < dims && j > 0 && (j - 1) / 2 == *k { if j % 2 == 1 { slack } else { -slack } } else { 0.0 }, 0.0)),
        OpView::Neg(a) => done[*a].map(|v| v.map(|z| -z)),
        OpView::Bin(op, a, b) => {
            let (x, y) = (done[*a]?, done[*b]?);
            match op {
                BinOp::Add => each(|j| x[j] + y[j]),
                BinOp::Sub => each(|j| x[j] - y[j]),
                BinOp::Mul => each(|j| x[j] * y[j]),
                // 0 で割る所は、極限があっても値は無い
                BinOp::Div if close(&y, 0.0) => None,
                BinOp::Div => each(|j| crate::eval::div(x[j], y[j])),
                BinOp::Pow => {
                    let whole = y[0].im == 0.0 && y[0].re.fract() == 0.0;
                    if close(&x, 0.0) && !(whole && y[0].re > 0.0) {
                        // 0 の正の累乗は 0、0 乗は 1、負の累乗は無い
                        return if y[0].re > 0.0 { edge(&x, |z| crate::eval::pow_c(z, y[0])) } else if y[0] == C::new(0.0, 0.0) { flat(1.0) } else { None };
                    }
                    each(|j| crate::eval::pow_c(x[j], y[j]))
                }
            }
        }
        OpView::Call(Func::Piece, args) => {
            let at = crate::functions::piece_index(args.len(), |i| match &done[args[i]] {
                Some(v) if close(v, 0.0) => 0.0,
                Some(v) => v[0].re,
                // 値の無い条件は成り立たない
                None => f64::NEG_INFINITY,
            })?;
            // 条件の数・厳密の印は定数なので、0 に近いことで変わらない
            done[args[at]]
        }
        OpView::Call(f, args) => {
            let x: Vec<[C; PROBES]> = args.iter().map(|&a| done[a]).collect::<Option<_>>()?;
            let whole = |v: &[C; PROBES], shift: f64| {
                let n = (v[0].re + shift).round();
                close(v, n - shift).then_some(n)
            };
            match (f, x.as_slice()) {
                (Func::Floor | Func::Ceil, [a]) => flat(whole(a, 0.0).unwrap_or(f.call(&[a[0]]).re)),
                (Func::Round, [a]) => flat(whole(a, 0.5).map_or_else(|| f.call(&[a[0]]).re, |n| if n > 0.0 { n } else { n - 1.0 })),
                (Func::Sign, [a]) if close(a, 0.0) => flat(0.0),
                (Func::Heaviside, [a]) if close(a, 0.0) => flat(f.call(&[C::new(0.0, 0.0)]).re),
                (Func::Sign | Func::Heaviside, [a]) => flat(f.call(&[a[0]]).re),
                (Func::Mod, [a, b]) if close(b, 0.0) || !b[0].re.is_finite() || !a[0].re.is_finite() => None,
                (Func::Mod, [a, b]) => {
                    let q: [C; PROBES] = std::array::from_fn(|j| a[j] / b[j]);
                    let k = whole(&q, 0.0).unwrap_or(q[0].re.floor());
                    each(|j| a[j] - b[j] * k)
                }
                (Func::Guard, [v, m]) => (close(m, 0.0) || m[0].re >= 0.0).then_some(*v),
                (Func::Ln | Func::Log10, [a]) if close(a, 0.0) => None,
                (Func::Sqrt, [a]) if close(a, 0.0) => edge(a, |z| z.sqrt()),
                (Func::Asin | Func::Acos, [a]) if close(a, 1.0) || close(a, -1.0) => {
                    let top = C::new(a[0].re.signum(), 0.0);
                    edge(&a.map(|z| z - top), |d| f.call(&[top + d]))
                }
                _ => each(|j| f.call(&x.iter().map(|v| v[j]).collect::<Vec<C>>())),
            }
        }
        OpView::Other => None,
    }
}

/// 定義域の端 0 にある引数の、関数 `f` の値: 中心は f(0)、ずらした点は中心から同じだけ離れた値（端の外にある点も、動く幅に数える）
fn edge(x: &[C; PROBES], f: impl Fn(C) -> C) -> Cell {
    let at = f(C::new(0.0, 0.0));
    let most = x.iter().map(|z| (f(C::new(z.norm(), 0.0)) - at).norm().min((f(C::new(-z.norm(), 0.0)) - at).norm())).filter(|d| d.is_finite()).fold(0.0, f64::max);
    Some(std::array::from_fn(|j| if j == 0 { at } else { at + most }))
}

/// 値の有る所の端になりうる式 A（端は A = 0）: 根号・累乗の中身、逆三角関数の引数 ∓ 1、場合分けの条件の余裕
fn edges(prog: &Program) -> Vec<Program> {
    edge_ops(prog).into_iter().map(|e| prog.register(e.arg, e.level)).collect()
}

/// 値の有る所の端になりうる命令
struct Edge {
    /// 引数の命令の番号と、端での値
    arg: usize,
    level: f64,
    /// 端での、命令の番号と値（場合分け・条件つきの値では決めない）
    at_edge: Option<(usize, f64)>,
}

fn edge_ops(prog: &Program) -> Vec<Edge> {
    let (ops, _) = prog.view();
    let mut out: Vec<Edge> = Vec::new();
    let mut push = |arg: usize, level: f64, at_edge: Option<(usize, f64)>| {
        if !matches!(ops[arg], OpView::Const(_)) && !out.iter().any(|e| e.arg == arg && e.level == level) {
            out.push(Edge { arg, level, at_edge });
        }
    };
    for (i, op) in ops.iter().enumerate() {
        match op {
            OpView::Call(Func::Sqrt, a) => push(a[0], 0.0, Some((i, 0.0))),
            // 0 だけ別の値を取る（⌊…⌋ と違って、0 の点は端の線にしか無い）
            OpView::Call(Func::Sign | Func::Heaviside, a) => push(a[0], 0.0, None),
            OpView::Call(Func::Guard, a) => push(a[1], 0.0, None),
            OpView::Call(f @ (Func::Asin | Func::Acos), a) => {
                for s in [1.0, -1.0] {
                    push(a[0], s, Some((i, f.call(&[C::new(s, 0.0)]).re)));
                }
            }
            OpView::Bin(BinOp::Pow, a, e) if matches!(ops[*e], OpView::Const(c) if c.im == 0.0 && c.re > 0.0 && c.re.fract() != 0.0) => push(*a, 0.0, Some((i, 0.0))),
            OpView::Call(Func::Piece, a) => {
                let mut at = 0;
                while at + 2 < a.len() {
                    let OpView::Const(count) = ops[a[at]] else { break };
                    let count = count.re as usize;
                    a.iter().skip(at + 2).take(count).for_each(|&m| push(m, 0.0, None));
                    at += count + 3;
                }
            }
            _ => {}
        }
    }
    out
}

/// 点を、2D の曲線 `a` = 0 へ寄せる（勾配の向きのニュートン法）
fn onto(a: &Program, points: &mut [P3], d: f64) {
    for _ in 0..4 {
        let shifted: Vec<P3> = points.iter().flat_map(|p| [*p, [p[0] + d, p[1], p[2]], [p[0], p[1] + d, p[2]]]).collect();
        let v = crate::system::values_of(a)(&shifted);
        for (p, v) in points.iter_mut().zip(v.chunks_exact(3)) {
            let g = [(v[1] - v[0]) / d, (v[2] - v[0]) / d];
            let n = g[0] * g[0] + g[1] * g[1];
            if v[0].is_finite() && n > 0.0 && n.is_finite() {
                p[0] -= v[0] * g[0] / n;
                p[1] -= v[0] * g[1] / n;
            }
        }
    }
}

/// 2D の曲線 `a` = 0 の線分（両端を `a` = 0 へ寄せたもの）
fn edge_line(a: &Program, dom: Domain, n: usize) -> Vec<[P3; 2]> {
    let mut ends: Vec<P3> = crate::system::flat_segments(&mesh::implicit_curve_2d(a, dom, n).positions).into_iter().flatten().collect();
    onto(a, &mut ends, 1e-7 * (dom.hi[0] - dom.lo[0]).max(dom.hi[1] - dom.lo[1]));
    ends.chunks_exact(2).map(|e| [e[0], e[1]]).collect()
}

fn cell_size(dom: Domain, n: usize) -> f64 {
    (0..2).map(|a| (dom.hi[a] - dom.lo[a]) / n.max(2) as f64).fold(f64::INFINITY, f64::min)
}

/// 2D の連立 F₁ = F₂ = 0 の点 `found` から、値を取らない点を捨て、どちらかの定義域の端の上にある解を足す
pub(crate) fn settle(f1: &Program, f2: &Program, mut found: Vec<P3>, dom: Domain, n: usize) -> Vec<P3> {
    let (Some(t1), Some(t2)) = (Tape::new(f1), Tape::new(f2)) else { return found };
    let h = cell_size(dom, n);
    let slack = SLACK * h;
    let solves = |p: P3| t1.vanishes(p, slack) && t2.vanishes(p, slack);
    let far = |p: &P3, all: &[P3]| all.iter().all(|q| (p[0] - q[0]).hypot(p[1] - q[1]) > 1e-3 * h);
    let shaky = [&t1, &t2].iter().any(|t| t.may_break());
    if shaky {
        found.retain(|&p| solves(p));
    }
    for a in edges(f1).into_iter().chain(edges(f2)) {
        for [p, q] in edge_line(&a, dom, n) {
            let at = |s: f64| [0, 1, 2].map(|c| p[c] + s * (q[c] - p[c]));
            for t in [&t1, &t2] {
                let value = |s: f64| t.value(at(s), slack).map(|v| v.0);
                let (Some(mut lo), Some(hi)) = (value(0.0), value(1.0)) else { continue };
                if lo != 0.0 && hi != 0.0 && (lo < 0.0) == (hi < 0.0) {
                    continue;
                }
                let (mut a0, mut a1) = (0.0, 1.0);
                if lo == 0.0 {
                    a1 = 0.0;
                } else if hi == 0.0 {
                    a0 = 1.0;
                }
                while a1 - a0 > 1e-12 {
                    let m = 0.5 * (a0 + a1);
                    let Some(v) = value(m) else { break };
                    if (v < 0.0) == (lo < 0.0) {
                        (a0, lo) = (m, v);
                    } else {
                        a1 = m;
                    }
                }
                let mut root = [at(0.5 * (a0 + a1))];
                // 曲がった縁では、弦の上の点を縁へ寄せる
                onto(&a, &mut root, 1e-7 * h);
                // 寄せた分だけ、もう 1 本の式の零点から離れる
                let r = crate::system::newton_onto_in(&[&a, if std::ptr::eq(t, &t1) { f1 } else { f2 }], &root, h, 2)[0].unwrap_or(root[0]);
                if [r, root[0]].into_iter().any(|r| inside(&r, dom) && far(&r, &found) && solves(r) && { found.push(r); true }) {
                    break;
                }
            }
        }
    }
    found
}

fn inside(p: &P3, dom: Domain) -> bool {
    (0..2).all(|k| p[k] >= dom.lo[k] - 1e-12 && p[k] <= dom.hi[k] + 1e-12)
}

impl Tape {
    /// 値が跳ぶか、値の無い点がありうる命令を含むか（無ければ、求めた点を捨てることは無い）
    fn may_break(&self) -> bool {
        self.ops.iter().any(|o| match o {
            OpView::Bin(BinOp::Div, _, b) => !matches!(self.ops[*b], OpView::Const(_)),
            OpView::Bin(BinOp::Pow, _, e) => !matches!(self.ops[*e], OpView::Const(c) if c.im == 0.0 && c.re > 0.0),
            OpView::Call(f, _) => matches!(f, Func::Floor | Func::Ceil | Func::Round | Func::Sign | Func::Heaviside | Func::Mod | Func::Piece),
            _ => false,
        })
    }
}

/// どの式も、点 `p` で本当に 0 になるか（`h` はマスの大きさ。1 命令ずつ計算できない式・跳ばない式は調べない）
pub(crate) fn holds(progs: &[&Program], p: P3, h: f64) -> bool {
    progs.iter().all(|f| Tape::new(f).filter(Tape::may_break).is_none_or(|t| t.vanishes(p, SLACK * h)))
}

/// 1 本の線分にしか出てこない端
fn loose_ends(points: &[P3], segs: &[[usize; 2]]) -> Vec<usize> {
    let mut count = vec![0usize; points.len()];
    segs.iter().flatten().for_each(|&k| count[k] += 1);
    (0..points.len()).filter(|&k| count[k] == 1).collect()
}

/// 線の端の点のうち、全部の式を満たすもの
pub(crate) fn ends_that_solve(progs: &[&Program], points: &[P3], segs: &[[usize; 2]], h: f64) -> Vec<P3> {
    let ends = loose_ends(points, segs);
    let Some(tapes) = progs.iter().map(|f| Tape::new(f)).collect::<Option<Vec<_>>>() else { return Vec::new() };
    ends.into_iter().map(|k| points[k]).filter(|&p| tapes.iter().all(|t| t.vanishes(p, SLACK * h))).collect()
}

/// 3D の交わる線 F₁ = F₂ = 0 の、定義域の端の手前で切れた所（$z=\sqrt x,\ y=x$ の原点）を、端までのばす。
///
/// 格子のマスの角に値が無いと面が作れないので、線は端の 1 マスほど手前で切れる。端 A = 0 では根号の値が 0 と決まっているので、そこを 0 に
/// 固定したなめらかな式と A = 0 の交点へ寄せ、間の点は元の式へ寄せる
pub(crate) fn tails(f1: &Program, f2: &Program, points: &mut Vec<P3>, segs: &mut Vec<[usize; 2]>, h: f64) {
    let mut ways: Vec<[Program; 3]> = Vec::new();
    for (f, other) in [(f1, f2), (f2, f1)] {
        for e in edge_ops(f) {
            if let Some((i, v)) = e.at_edge {
                ways.push([f.register(e.arg, e.level), f.with_register(i, v), other.clone()]);
            }
        }
    }
    if ways.is_empty() {
        return;
    }
    let (Some(t1), Some(t2)) = (Tape::new(f1), Tape::new(f2)) else { return };
    let slack = SLACK * h;
    let dist = |a: P3, b: P3| (0..3).map(|c| (a[c] - b[c]).powi(2)).sum::<f64>().sqrt();
    for k in loose_ends(points, segs) {
        let start = points[k];
        let to = ways
            .iter()
            .filter_map(|w| crate::system::newton_onto(&[&w[0], &w[1], &w[2]], &[start], h)[0])
            .filter(|&p| t1.vanishes(p, slack) && t2.vanishes(p, slack) && dist(p, start) > 1e-6 * h)
            .min_by(|a, b| dist(*a, start).total_cmp(&dist(*b, start)));
        let Some(end) = to else { continue };
        // 端に近いほど急に曲がるので、間の点は端へ半分ずつ寄せて取る
        let mids: Vec<P3> = (1..=6).map(|j| 0.5f64.powi(j)).map(|s| [0, 1, 2].map(|c| end[c] + s * (start[c] - end[c]))).collect();
        let mut last = k;
        for p in crate::system::newton_onto(&[f1, f2], &mids, h).into_iter().flatten().chain(std::iter::once(end)) {
            // 端へ近づかない点（ほかの枝へ寄ったもの）は使わない
            if dist(p, end) < dist(points[last], end) || p == end {
                points.push(p);
                segs.push([last, points.len() - 1]);
                last = points.len() - 1;
            }
        }
    }
}

/// 2D の曲線 F = 0 のうち、定義域の端に沿う所（$\sqrt x=x$ の $x=0$）の線分。端の向こうに値が無いので、符号の変わり目としては見つからない
pub(crate) fn edge_parts(f: &Program, dom: Domain, n: usize) -> Vec<f32> {
    let Some(t) = Tape::new(f) else { return Vec::new() };
    let slack = SLACK * cell_size(dom, n);
    let mut out = Vec::new();
    for a in edges(f) {
        for e in edge_line(&a, dom, n) {
            let mid = [0, 1, 2].map(|c| 0.5 * (e[0][c] + e[1][c]));
            // 端の両側に値のある所（場合分けの切れ目）は、ふつうの道で見つかる
            let ends = [e[0], mid, e[1]];
            if ends.iter().all(|&p| t.vanishes(p, slack)) {
                for p in e {
                    out.extend(crate::origin::p32(p));
                }
                out.extend([f32::NAN; 3]);
            }
        }
    }
    out
}

/// 2D の連立 F₁ = F₂ = 0 の、曲線の一部だけが重なる所（$y=|x|$ と $y=x$ の $x\ge0$、$y=\lfloor x\rfloor$ と $y=1$ の $1\le x<2$）の線分。
///
/// F₁ = 0 の線分ごとに、両端と真ん中（F₁ = 0 へ寄せる）で F₂ が丸めの分まで 0 かを見る。重なりの切れ目は二分法で詰める。
/// 高い次数で接するだけの所（$y=x^{20}$ と $y=0$）も値は 0 に丸まるが、切れ目の外で値が急に離れないので、重なりとは言わない
pub(crate) fn overlaps(f1: &Program, f2: &Program, dom: Domain, n: usize) -> Vec<f32> {
    let Some(t) = Tape::new(f2) else { return Vec::new() };
    let (h, size) = (cell_size(dom, n), (dom.hi[0] - dom.lo[0]).max(dom.hi[1] - dom.lo[1]));
    let raw: Vec<[P3; 2]> = crate::system::flat_segments(&mesh::implicit_curve_2d(f1, dom, n).positions).into_iter().filter(|s| s[0] != s[1]).collect();
    let mix = |a: P3, b: P3, s: f64| [0, 1, 2].map(|c| a[c] + s * (b[c] - a[c]));
    // 端 2 つと、4 等分の点（粗い所で、たまたま両端だけ 0 になるのを避ける）
    let mut at: Vec<P3> = raw.iter().flat_map(|s| [0.0, 0.25, 0.5, 0.75, 1.0].map(|k| mix(s[0], s[1], k))).collect();
    onto(f1, &mut at, 1e-7 * size);
    // まず値だけで絞る（ふつうの連立では、どこも 0 でない）
    let rough = crate::system::values_of(f2)(&at);
    let zero = |p: P3| t.vanishes(p, 1e-12 * size);
    let on: Vec<[bool; 5]> = rough.chunks_exact(5).zip(at.chunks_exact(5)).map(|(v, p)| std::array::from_fn(|k| v[k].abs() < 1e-6 * size && zero(p[k]))).collect();
    if !on.iter().any(|z| z.iter().all(|&z| z)) {
        return Vec::new();
    }
    // つながる線分をまとめる（端の点が同じもの）
    let key = |p: &P3| (p[0].to_bits(), p[1].to_bits());
    let mut group: Vec<usize> = (0..raw.len()).collect();
    fn head(g: &mut [usize], mut k: usize) -> usize {
        while g[k] != k {
            g[k] = g[g[k]];
            k = g[k];
        }
        k
    }
    let mut seen: std::collections::HashMap<(u64, u64), usize> = Default::default();
    for (k, s) in raw.iter().enumerate() {
        for (e, z) in [(0, on[k][0]), (1, on[k][4])] {
            if z {
                let other = *seen.entry(key(&s[e])).or_insert(k);
                let (a, b) = (head(&mut group, k), head(&mut group, other));
                group[a] = b;
            }
        }
    }
    let mut pieces: Vec<(usize, [P3; 2])> = Vec::new();
    // 切れ目の外で値が急に離れない（高い次数で接する）まとまり
    let mut soft: Vec<usize> = Vec::new();
    for (k, z) in on.iter().enumerate() {
        let p = &at[5 * k..5 * k + 5];
        if z.iter().all(|&z| z) {
            pieces.push((k, [p[0], p[4]]));
            continue;
        }
        if z[0] == z[4] {
            continue;
        }
        let (a, b) = if z[0] { (p[0], p[4]) } else { (p[4], p[0]) };
        let place = |s: f64| {
            let mut q = [mix(a, b, s)];
            onto(f1, &mut q, 1e-7 * size);
            q[0]
        };
        let (mut lo, mut hi) = (0.0, 1.0);
        for _ in 0..40 {
            let m = 0.5 * (lo + hi);
            if zero(place(m)) { lo = m } else { hi = m }
        }
        // 切れ目から線分の 1/50 だけ外での値（値が無ければ、重なりは定義域の端で終わる。切れ目が折れ目の頂点に乗っていれば、外はこの線分に無い）
        let out = place((hi + 0.02).min(1.0));
        if hi < 0.999 && t.value(out, 1e-12 * size).is_some_and(|(v, _)| v.abs() < 1e-7 * h) {
            soft.push(k);
        }
        if lo > 1e-6 {
            pieces.push((k, [a, place(lo)]));
        }
    }
    let soft: Vec<usize> = soft.into_iter().map(|k| head(&mut group, k)).collect();
    // マスよりずっと短いまとまりは、1 点で交わる所のまわりで丸めだけ 0 になったもの
    let mut lengths = vec![0.0; raw.len()];
    for (k, e) in &pieces {
        lengths[head(&mut group, *k)] += (e[1][0] - e[0][0]).hypot(e[1][1] - e[0][1]);
    }
    let mut out = Vec::new();
    for (k, e) in pieces {
        let g = head(&mut group, k);
        if soft.contains(&g) || lengths[g] < 0.05 * h {
            continue;
        }
        for p in e {
            out.extend(crate::origin::p32(p));
        }
        out.extend([f32::NAN; 3]);
    }
    out
}

/// 2D の範囲に、`f` と `g` が同時に 0 になる点がありうるか。両方が 0 になりうる箱だけを 4 つに分けていき、マスの 1/16 まで
/// 分けても残れば「ある」。区間演算が使えない式・箱が多すぎる（重なる線がある）ときも「ある」
pub(crate) fn may_meet(f: &Program, g: &Program, dom: Domain, n: usize) -> bool {
    use crate::interval::Interval;
    let may = |b: &[Interval; 3]| [f, g].iter().all(|p| p.vars().len() <= 3 && p.eval_interval(&b[..p.vars().len()]).may_contain_zero());
    let mut boxes = vec![[Interval::new(dom.lo[0], dom.hi[0]), Interval::new(dom.lo[1], dom.hi[1]), Interval::point(0.0)]];
    let levels = (16.0 * n.max(2) as f64).log2().ceil() as usize;
    for _ in 0..levels {
        let mut next = Vec::with_capacity(4 * boxes.len());
        for b in &boxes {
            let (mx, my) = (0.5 * (b[0].lo + b[0].hi), 0.5 * (b[1].lo + b[1].hi));
            for x in [Interval::new(b[0].lo, mx), Interval::new(mx, b[0].hi)] {
                for y in [Interval::new(b[1].lo, my), Interval::new(my, b[1].hi)] {
                    let q = [x, y, b[2]];
                    if may(&q) {
                        next.push(q);
                    }
                }
            }
        }
        if next.is_empty() {
            return false;
        }
        if next.len() > 4 * n {
            return true;
        }
        boxes = next;
    }
    true
}

/// 点のうち、線分の並び `line` から `near` より離れているもの
pub(crate) fn off_line(points: Vec<P3>, line: &[f32], near: f64) -> Vec<P3> {
    let segs = crate::system::flat_segments(line);
    points
        .into_iter()
        .filter(|p| {
            segs.iter().all(|[a, b]| {
                let d = [b[0] - a[0], b[1] - a[1]];
                let w = [p[0] - a[0], p[1] - a[1]];
                let s = ((w[0] * d[0] + w[1] * d[1]) / (d[0] * d[0] + d[1] * d[1]).max(f64::MIN_POSITIVE)).clamp(0.0, 1.0);
                (w[0] - s * d[0]).hypot(w[1] - s * d[1]) > near
            })
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tape(src: &str) -> Tape {
        Tape::new(&Program::compile(&crate::parser::parse(src).unwrap(), &["x", "y", "z"]).unwrap()).unwrap()
    }

    #[test]
    fn values_at_breaks() {
        let at = |src: &str, x: f64, y: f64| tape(src).value([x, y, 0.0], 1e-6).map(|v| (v.0 * 1e6).round() / 1e6);
        assert_eq!(at("floor(x)+y", 2.0 - 1e-9, 1.0), Some(3.0));
        assert_eq!(at("floor(x)+y", 1.9, 1.0), Some(2.0));
        assert_eq!(at("ceil(x)", 2.0 + 1e-9, 0.0), Some(2.0));
        assert_eq!(at("sign(x)", 1e-9, 0.0), Some(0.0));
        assert_eq!(at("sin(x)/x", 1e-9, 0.0), None);
        assert_eq!(at("(x^2-1)/(x-1)", 1.0 - 1e-9, 0.0), None);
        assert_eq!(at("(x^2-1)/(x-1)", 0.5, 0.0), Some(1.5));
        assert_eq!(at("sqrt(x)", -1e-9, 0.0), Some(0.0));
        assert_eq!(at("x^1.5", -1e-9, 0.0), Some(0.0));
        assert_eq!(at("x^(-0.5)", 1e-9, 0.0), None);
        assert_eq!(at("mod(x,2)", 4.0 - 1e-9, 0.0), Some(0.0));
        assert_eq!(at("ln(x)", 1e-9, 0.0), None);
    }

    #[test]
    fn zeros_are_attained() {
        assert!(tape("floor(x)+y-3").vanishes([2.0 - 1e-9, 1.0, 0.0], 1e-6));
        assert!(!tape("floor(x)+y-3").vanishes([2.0 - 1e-9, 2.0, 0.0], 1e-6));
        assert!(!tape("sqrt(x)-y").vanishes([-1e-9, 0.1, 0.0], 1e-6));
        assert!(tape("sqrt(x)-y").vanishes([-1e-9, 0.0, 0.0], 1e-6));
        assert!(!tape("sqrt(x)-y").vanishes([-0.1, 0.0, 0.0], 1e-6));
    }
}
