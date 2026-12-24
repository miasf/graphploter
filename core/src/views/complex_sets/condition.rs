//! 複素数の条件を、実部と虚部の式の条件に直す（[`super::lift`] の中身）。
//!
//! - $\lvert u\rvert < \lvert v\rvert$・$\lvert u\rvert\le 2$: 両辺が 0 以上と分かるときは 2 乗して、根号の無い式に
//! - $\alpha<\arg u<\beta$（端は数）: 1 次の不等式の扇。$\arg$ の値は $(-\pi,\pi]$、$\arg 0$ は値が無い（成り立たない）
//! - $u=v$: 実部どうし・虚部どうしの等式。いつも等しい側は落とす（$z=\overline z$ は 1 本の直線、$z\overline z=1$ は円）
//! - 大小: 両辺の虚部が 0 の所だけ（虚部がいつも 0 なら、実部の大小）

use std::f64::consts::PI;

use super::{is_complex, plane, real_name, ROOT};
use crate::eval::Program;
use crate::expand::{set_def, sliders};
use crate::functions::Func;
use crate::logic::arity;
use crate::parser::{uses_i, BinOp, Chain, Constant, Expr, Formula, Rel, SetE};
use crate::set_image::complex::{always_real, bin, call, is, neg, parts, ZERO};
use num_complex::Complex64 as C;

fn num(v: f64) -> Expr {
    if v < 0.0 { Expr::Neg(Box::new(Expr::Num(-v))) } else { Expr::Num(v) }
}

pub(super) fn chain(a: Expr, rel: Rel, b: Expr) -> Formula {
    Formula::Chain(Chain { exprs: vec![a, b], rels: vec![rel], pos: vec![0; 2] })
}

pub(super) fn and(v: Vec<Formula>) -> Formula {
    let mut out: Vec<Formula> = Vec::new();
    for f in v {
        match f {
            Formula::True => {}
            Formula::False => return Formula::False,
            Formula::And(w) => out.extend(w),
            f => out.push(f),
        }
    }
    match out.len() {
        0 => Formula::True,
        1 => out.remove(0),
        _ => Formula::And(out),
    }
}

/// 式の形から、値がいつも実数と分かるか
pub(super) fn plainly_real(e: &Expr) -> bool {
    always_real(e, &real_name)
}

/// 数の式の値（スライダーを含むものは None: 動かすたびに式の形が変わらないように）
pub(super) fn constant(e: &Expr) -> Option<f64> {
    let mut names = Vec::new();
    e.collect_vars(&mut names);
    if !names.is_empty() || uses_i(e) {
        return None;
    }
    let p = Program::compile_with(e, &[], &sliders()).ok()?;
    let mut out = [C::default()];
    p.eval_batch(&[], &mut out);
    let v = crate::eval::as_real(out[0]);
    v.is_finite().then_some(v)
}

/// 式がいつも 0 か（決まった点の並びで値を見る。実数のスライダーも動かすので、今の値だけで 0 になる式は 0 としない）
pub(super) fn vanishes(e: &Expr) -> bool {
    if let Expr::Num(v) = e {
        return *v == 0.0;
    }
    if crate::orbit::inside(e) {
        return false;
    }
    let params = sliders();
    let mut names = Vec::new();
    e.collect_vars(&mut names);
    names.retain(|n| real_name(n));
    if names.is_empty() {
        return constant(e).is_some_and(|v| v.abs() <= 1e-14);
    }
    let refs: Vec<&str> = names.iter().map(String::as_str).collect();
    let mut fixed = params;
    names.iter().for_each(|n| {
        fixed.remove(n);
    });
    let Ok(p) = Program::compile_with(e, &refs, &fixed) else { return false };
    const POINTS: usize = 12;
    // どの 2 つの座標も関係の無い、−2.5〜2.5 の値
    let columns: Vec<Vec<f64>> = (0..names.len()).map(|k| (0..POINTS).map(|j| 5.0 * (((j + 1) as f64) * (0.618_033_988_749_895 + 0.271_828 * k as f64) + 0.137 * (k + 1) as f64).fract() - 2.5).collect()).collect();
    let inputs: Vec<&[f64]> = columns.iter().map(Vec::as_slice).collect();
    let mut out = vec![C::default(); POINTS];
    p.eval_batch(&inputs, &mut out);
    let finite: Vec<&C> = out.iter().filter(|v| v.re.is_finite() && v.im.is_finite()).collect();
    finite.len() >= 3 && finite.iter().all(|v| v.norm() <= 1e-10)
}

/// $\lvert e\rvert^2$ の実数の式
pub(super) fn square(e: &Expr) -> Expr {
    let two = || Expr::Num(2.0);
    let of = |v: &Expr| match v {
        Expr::Num(n) if (n * n).fract() == 0.0 && n.abs() < 1e6 => Expr::Num(n * n),
        v if is(v, 0.0) => ZERO,
        v => bin(BinOp::Pow, v.clone(), two()),
    };
    match e {
        Expr::Num(_) => of(e),
        Expr::Neg(a) => square(a),
        Expr::Bin(op @ (BinOp::Mul | BinOp::Div), a, b) => bin(*op, square(a), square(b)),
        Expr::Bin(BinOp::Pow, a, b) if matches!(**a, Expr::Const(Constant::E)) => exponential(b),
        Expr::Bin(BinOp::Pow, a, b) if matches!(**b, Expr::Num(n) if n.fract() == 0.0 && n >= 1.0) => bin(BinOp::Pow, square(a), (**b).clone()),
        Expr::Call(Func::Exp, args) if args.len() == 1 => exponential(&args[0]),
        Expr::Call(Func::Conj | Func::Abs, args) if args.len() == 1 => square(&args[0]),
        _ => {
            let (re, im) = parts(e, &real_name);
            match (is(&re, 0.0), is(&im, 0.0)) {
                (_, true) => of(&re),
                (true, _) => of(&im),
                _ => bin(BinOp::Add, of(&re), of(&im)),
            }
        }
    }
}

/// $\lvert e^u\rvert^2=e^{2\operatorname{Re}u}$
fn exponential(u: &Expr) -> Expr {
    call(Func::Exp, bin(BinOp::Mul, Expr::Num(2.0), parts(u, &real_name).0))
}

/// 0 以上と分かる辺の 2 乗と、複素数の絶対値があるか
pub(super) fn squared(e: &Expr) -> Option<(Expr, bool)> {
    match e {
        Expr::Num(v) if *v >= 0.0 => Some((square(e), false)),
        Expr::Const(Constant::Pi | Constant::E) => Some((square(e), false)),
        Expr::Call(Func::Abs, args) if args.len() == 1 => Some((square(&args[0]), true)),
        Expr::Bin(op @ (BinOp::Mul | BinOp::Div), a, b) => {
            let ((a, p), (b, q)) = (squared(a)?, squared(b)?);
            Some((bin(*op, a, b), p || q))
        }
        Expr::Bin(BinOp::Pow, a, b) if matches!(**b, Expr::Num(n) if n.fract() == 0.0 && n >= 1.0) => squared(a).map(|(a, p)| (bin(BinOp::Pow, a, (**b).clone()), p)),
        // 2 乗しても値の決まった数（√2）
        Expr::Call(Func::Sqrt, args) if args.len() == 1 && constant(&args[0]).is_some_and(|v| v >= 0.0) => Some((args[0].clone(), false)),
        _ => None,
    }
}

/// 実部と虚部に分けてよい式の大きさ
const SPLIT_LIMIT: f64 = 4000.0;

/// 実部と虚部に分けたときの、式の大きさの見積もり（積は、両方の部分が 2 回ずつ出る）
fn split_size(e: &Expr) -> f64 {
    match e {
        Expr::Neg(a) => split_size(a),
        Expr::Bin(BinOp::Add | BinOp::Sub, a, b) => split_size(a) + split_size(b),
        Expr::Bin(BinOp::Mul | BinOp::Div, a, b) => 2.0 * (split_size(a) + split_size(b)),
        Expr::Bin(BinOp::Pow, a, b) => match **b {
            Expr::Num(n) if n.abs() <= 64.0 => split_size(a) * 2f64.powf(n.abs().max(1.0).log2().ceil() + 1.0),
            _ => 2.0 * (split_size(a) + split_size(b)),
        },
        Expr::Call(_, v) => 2.0 * v.iter().map(split_size).sum::<f64>(),
        e => e.node_count() as f64,
    }
}

/// 条件を、実数の式の条件に
pub(super) fn real(f: &Formula) -> Formula {
    let bx = |g: &Formula| Box::new(real(g));
    match f {
        Formula::And(v) => {
            let mut flat = Vec::new();
            v.iter().for_each(|g| crate::logic::conjuncts(g).into_iter().for_each(|h| flat.push(h.clone())));
            let sectors = Sectors::take(&mut flat);
            let mut out: Vec<Formula> = flat.iter().map(real).collect();
            out.extend(sectors.0.into_iter().map(|s| s.formula()));
            and(out)
        }
        Formula::Or(v) => Formula::Or(v.iter().map(real).collect()),
        Formula::Not(a) => Formula::Not(bx(a)),
        Formula::Xor(a, b) => Formula::Xor(bx(a), bx(b)),
        Formula::Iff(a, b) => Formula::Iff(bx(a), bx(b)),
        Formula::Implies(a, b) => Formula::Implies(bx(a), bx(b)),
        Formula::Nand(a, b) => Formula::Nand(bx(a), bx(b)),
        Formula::Nor(a, b) => Formula::Nor(bx(a), bx(b)),
        Formula::Ne(a, b) => match equation(a, b, false) {
            Formula::Chain(c) => Formula::Ne(c.exprs[0].clone(), c.exprs[1].clone()),
            Formula::And(v) if v.iter().all(|g| matches!(g, Formula::Chain(_))) => {
                Formula::Or(v.iter().map(|g| if let Formula::Chain(c) = g { Formula::Ne(c.exprs[0].clone(), c.exprs[1].clone()) } else { g.clone() }).collect())
            }
            g => Formula::Not(Box::new(g)),
        },
        Formula::Chain(c) if c.exprs.iter().any(uses_i) => {
            let mut one = vec![f.clone()];
            let sectors = Sectors::take(&mut one);
            let mut out: Vec<Formula> = sectors.0.into_iter().map(|s| s.formula()).collect();
            if !one.is_empty() {
                out.extend(c.rels.iter().enumerate().map(|(k, rel)| relation(&c.exprs[k], *rel, &c.exprs[k + 1])));
                // arg 0・ln 0・1/0 は値が無い
                out.extend(c.exprs.iter().flat_map(needed));
            }
            and(out)
        }
        Formula::In(p, s) => inside(p, s),
        Formula::Quant { exists, var, range, body } => Formula::Quant { exists: *exists, var: var.clone(), range: range.clone(), body: bx(body) },
        Formula::Big { or, vars, cond, body } => Formula::Big { or: *or, vars: vars.clone(), cond: cond.clone(), body: bx(body) },
        _ => f.clone(),
    }
}

/// 複素数の値 p の所属
fn inside(p: &Expr, s: &SetE) -> Formula {
    if let Expr::Tuple(items) = p {
        // 組の成分は実数の式に（(Re z, t) ∈ S）
        let split: Vec<(Expr, Expr)> = items.iter().map(|e| parts(e, &real_name)).collect();
        let point = Expr::Tuple(split.iter().map(|(re, _)| re.clone()).collect());
        let zero = split.iter().filter(|(_, im)| !vanishes(im)).map(|(_, im)| chain(im.clone(), Rel::Eq, ZERO));
        return and(zero.chain([Formula::In(point, s.clone())]).collect());
    }
    if !uses_i(p) {
        return if is_complex(s) && !matches!(s, SetE::Numbers(_)) { Formula::In(Expr::Tuple(vec![p.clone(), ZERO]), plane(s)) } else { Formula::In(p.clone(), s.clone()) };
    }
    let (re, im) = parts(p, &real_name);
    if matches!(s, SetE::Numbers('ℂ')) {
        return real(&crate::logic::defined(p, true));
    }
    if is_complex(s) {
        return Formula::In(Expr::Tuple(vec![re, im]), plane(s));
    }
    match arity(s, &set_def) {
        Ok(1) => {
            let on_axis = if vanishes(&im) { Formula::True } else { chain(im, Rel::Eq, ZERO) };
            and(vec![on_axis, Formula::In(re, s.clone())])
        }
        _ => Formula::In(Expr::Tuple(vec![re, im]), s.clone()),
    }
}

/// a = b。`root` は、解の点で描けるように元の方程式の印を付けるか
fn equation(a: &Expr, b: &Expr, root: bool) -> Formula {
    if let (Some((p, x)), Some((q, y))) = (squared(a), squared(b)) {
        if x || y {
            // |u| = 0 は u = 0
            let zero = |e: &Expr, other: &Expr| match (e, other) {
                (Expr::Call(Func::Abs, args), o) if is(o, 0.0) => Some(args[0].clone()),
                _ => None,
            };
            return match zero(a, b).or_else(|| zero(b, a)) {
                Some(u) => equation(&u, &ZERO, root),
                None => chain(p, Rel::Eq, q),
            };
        }
    }
    let ((ra, ia), (rb, ib)) = (parts(a, &real_name), parts(b, &real_name));
    let same = |p: &Expr, q: &Expr| vanishes(&bin(BinOp::Sub, p.clone(), q.clone()));
    let mut out = Vec::new();
    let mut dropped = false;
    for (p, q) in [(ra, rb), (ia, ib)] {
        if same(&p, &q) {
            dropped = true;
        } else {
            out.push(chain(p, Rel::Eq, q));
        }
    }
    let d = if is(b, 0.0) { a.clone() } else { Expr::Bin(BinOp::Sub, Box::new(a.clone()), Box::new(b.clone())) };
    if dropped {
        // 落とした側の値の無い所（z/z = 1 の z = 0）
        out.push(real(&crate::logic::defined(&d, true)));
    } else if root {
        out.push(Formula::In(Expr::Op { op: ROOT.into(), args: vec![d] }, SetE::Numbers('ℂ')));
    }
    and(out)
}

fn relation(a: &Expr, rel: Rel, b: &Expr) -> Formula {
    if rel == Rel::Eq {
        return equation(a, b, true);
    }
    if !uses_i(a) && !uses_i(b) {
        return chain(a.clone(), rel, b.clone());
    }
    // 実部と虚部に分けると膨らみすぎる式（漸化式の 10 番目の項など）は、複素数のまま計算する
    if split_size(a) + split_size(b) > SPLIT_LIMIT && plainly_real(a) && plainly_real(b) {
        return chain(a.clone(), rel, b.clone());
    }
    if let (Some((p, x)), Some((q, y))) = (squared(a), squared(b)) {
        if x || y {
            return chain(p, rel, q);
        }
    }
    let ((p, q), (r, s)) = (parts(a, &real_name), parts(b, &real_name));
    let mut out = Vec::new();
    for im in [q, s] {
        if !vanishes(&im) {
            crate::expand::add_note("大小は、両辺が実数になる点だけで比べた");
            out.push(chain(im, Rel::Eq, ZERO));
        }
    }
    out.push(chain(p, rel, r));
    and(out)
}

/// 偏角の範囲 $\alpha<\arg u<\beta$（`u` ごとに 1 つ）
struct Sector {
    u: Expr,
    /// 端の値・端の式・端が入るか
    lo: (f64, Expr, bool),
    hi: (f64, Expr, bool),
}

struct Sectors(Vec<Sector>);

impl Sectors {
    /// 条件の並びから、偏角と数の比べだけの条件を取り出す
    fn take(v: &mut Vec<Formula>) -> Sectors {
        let mut out: Vec<Sector> = Vec::new();
        v.retain(|f| {
            let Formula::Chain(c) = f else { return true };
            // (u, |arg u| か)
            let arg = |e: &Expr| {
                let (inner, size) = match e {
                    Expr::Call(Func::Abs, v) if v.len() == 1 => (&v[0], true),
                    e => (e, false),
                };
                argument(inner).map(|u| (u.clone(), size))
            };
            let mut found = Vec::new();
            for (k, rel) in c.rels.iter().enumerate() {
                let (l, r) = (&c.exprs[k], &c.exprs[k + 1]);
                // u 側を左に
                let (u, rel, end) = match (arg(l), arg(r)) {
                    (Some(u), None) => (u, *rel, r),
                    (None, Some(u)) => (u, flip(*rel), l),
                    _ => return true,
                };
                let Some(at) = angle(end) else { return true };
                match (u, rel) {
                    ((u, false), rel) => found.push((u, rel, (at, end.clone()))),
                    // |arg u| < β は −β < arg u < β
                    ((u, true), rel @ (Rel::Lt | Rel::Le)) => {
                        found.push((u.clone(), flip(rel), (-at, neg(end.clone()))));
                        found.push((u, rel, (at, end.clone())));
                    }
                    _ => return true,
                }
            }
            for (u, rel, (at, end)) in found {
                let k = out.iter().position(|s| s.u == u).unwrap_or_else(|| {
                    let pi = Expr::Const(Constant::Pi);
                    out.push(Sector { u, lo: (-PI, neg(pi.clone()), false), hi: (PI, pi, true) });
                    out.len() - 1
                });
                let s = &mut out[k];
                let closed = matches!(rel, Rel::Le | Rel::Ge | Rel::Eq);
                if matches!(rel, Rel::Gt | Rel::Ge | Rel::Eq) && (at > s.lo.0 || at == s.lo.0 && !closed) {
                    s.lo = (at, end.clone(), closed);
                }
                if matches!(rel, Rel::Lt | Rel::Le | Rel::Eq) && (at < s.hi.0 || at == s.hi.0 && !closed) {
                    s.hi = (at, end, closed);
                }
            }
            false
        });
        Sectors(out)
    }
}

/// 偏角の端の値: 数か、スライダーの入った式（扇の形は今の値で決める）
fn angle(e: &Expr) -> Option<f64> {
    if let Some(v) = constant(e) {
        return Some(v);
    }
    let params = sliders();
    let p = Program::compile_with(e, &[], &params).ok()?;
    let mut out = [C::default()];
    p.eval_batch(&[], &mut out);
    crate::expand::note_params(p.used_params());
    let v = crate::eval::as_real(out[0]);
    v.is_finite().then_some(v)
}

/// arg u の u（複素数の式のときだけ）
fn argument(e: &Expr) -> Option<&Expr> {
    match e {
        Expr::Call(Func::Arg, args) if args.len() == 1 && uses_i(&args[0]) => Some(&args[0]),
        _ => None,
    }
}

/// 式の中の arg u・ln u・1/u の、u ≠ 0 の条件
fn needed(e: &Expr) -> Vec<Formula> {
    let found = std::cell::RefCell::new(Vec::new());
    e.rewrite(&|x| {
        let u = match x {
            Expr::Call(Func::Ln | Func::Log10, args) if args.len() == 1 && uses_i(&args[0]) => Some(&args[0]),
            Expr::Bin(BinOp::Div, _, b) if uses_i(b) => Some(&**b),
            x => argument(x),
        };
        found.borrow_mut().extend(u.map(|u| real(&Formula::Ne(u.clone(), ZERO))));
        None
    });
    found.into_inner()
}

fn flip(r: Rel) -> Rel {
    match r {
        Rel::Lt => Rel::Gt,
        Rel::Le => Rel::Ge,
        Rel::Gt => Rel::Lt,
        Rel::Ge => Rel::Le,
        Rel::Eq => Rel::Eq,
    }
}

impl Sector {
    fn formula(self) -> Formula {
        // arg(a/b) = arg(a b̄)、正の数の倍は落とす
        let u = match &self.u {
            Expr::Bin(BinOp::Div, a, b) => Expr::Bin(BinOp::Mul, a.clone(), Box::new(call(Func::Conj, (**b).clone()))),
            u => u.clone(),
        };
        let (re, im) = parts(&u, &real_name);
        let nonzero = Formula::Or(vec![Formula::Ne(re.clone(), ZERO), Formula::Ne(im.clone(), ZERO)]);
        let cone = Cone { re: &re, im: &im, nonzero: &nonzero, exact: false };
        // 範囲の外の端: 値は (−π, π] だけ
        let ((lo, lo_text, lo_closed), (hi, hi_text, hi_closed)) = (self.lo, self.hi);
        if lo > hi || lo == hi && !(lo_closed && hi_closed) || lo > PI || hi < -PI || hi == -PI {
            return Formula::False;
        }
        if lo == hi {
            return and(vec![chain(cone.cross(&lo_text, lo), Rel::Eq, ZERO), chain(ZERO, Rel::Lt, cone.dot(&lo_text, lo))]);
        }
        // −π の向きは arg = π の側なので、下の端 −π はいつも開いている
        let lo_closed = lo_closed && lo > -PI;
        let width = hi - lo;
        if (width - 2.0 * PI).abs() < 1e-12 {
            return if hi_closed { nonzero } else { Formula::Not(Box::new(cone.ray(&hi_text, hi))) };
        }
        if width > PI + 1e-12 {
            // 残りの扇の外。境目の開閉は逆
            let rest = cone.narrow((&hi_text, hi, !hi_closed), (&lo_text, lo, !lo_closed));
            return and(vec![Formula::Not(Box::new(rest)), nonzero]);
        }
        cone.narrow((&lo_text, lo, lo_closed), (&hi_text, hi, hi_closed))
    }
}

/// 原点から見た (re, im) の向き
struct Cone<'a> {
    re: &'a Expr,
    im: &'a Expr,
    nonzero: &'a Formula,
    /// 端の向きの cos・sin を、分かるときは平方根で書くか
    exact: bool,
}

/// 向き θ の (cos θ, sin θ)。π/2 の倍数はちょうどの数で
fn direction(e: &Expr, v: f64) -> (Expr, Expr) {
    let quarter = v / (PI / 2.0);
    if constant(e).is_some() && (quarter - quarter.round()).abs() < 1e-14 {
        let k = (quarter.round() as i64).rem_euclid(4) as usize;
        return (num([1.0, 0.0, -1.0, 0.0][k]), num([0.0, 1.0, 0.0, -1.0][k]));
    }
    (call(Func::Cos, e.clone()), call(Func::Sin, e.clone()))
}

fn times(a: &Expr, k: Expr) -> Expr {
    match k {
        Expr::Neg(k) => neg(bin(BinOp::Mul, *k, a.clone())),
        k => bin(BinOp::Mul, k, a.clone()),
    }
}

fn sum(a: Expr, b: Expr) -> Expr {
    match b {
        Expr::Neg(b) => bin(BinOp::Sub, a, *b),
        b => bin(BinOp::Add, a, b),
    }
}

/// 向き (x, y)（0 でない）の偏角が、`lo` から `hi` まで（幅は 2π まで）に入る条件。端は (値, 式, 入るか)。
/// `origin` は、半直線 1 本だけを除く条件を、原点では成り立つ形にするか（原点でない所では同じ）
pub(super) fn wedge(x: &Expr, y: &Expr, lo: (f64, &Expr, bool), hi: (f64, &Expr, bool), origin: bool) -> Formula {
    let cone = Cone { re: x, im: y, nonzero: &Formula::True, exact: true };
    let width = hi.0 - lo.0;
    if width.abs() < 1e-12 {
        return and(vec![chain(cone.cross(lo.1, lo.0), Rel::Eq, ZERO), chain(ZERO, Rel::Lt, cone.dot(lo.1, lo.0))]);
    }
    if (width - 2.0 * PI).abs() < 1e-12 {
        if origin {
            return Formula::Not(Box::new(and(vec![chain(cone.cross(hi.1, hi.0), Rel::Eq, ZERO), chain(ZERO, Rel::Lt, cone.dot(hi.1, hi.0))])));
        }
        return Formula::Not(Box::new(cone.ray(hi.1, hi.0)));
    }
    if width > PI + 1e-12 {
        return Formula::Not(Box::new(cone.narrow((hi.1, hi.0, !hi.2), (lo.1, lo.0, !lo.2))));
    }
    cone.narrow((lo.1, lo.0, lo.2), (hi.1, hi.0, hi.2))
}

/// cos v の、π/6・π/4 の倍数（0・±1 になる所を除く）での値
fn exact_cos(v: f64) -> Option<Expr> {
    let root = |k: f64| bin(BinOp::Div, call(Func::Sqrt, Expr::Num(k)), Expr::Num(2.0));
    let near = |a: f64, b: f64| (a - b).abs() < 1e-14;
    let c = v.cos();
    let size = if near(c.abs(), 0.5) {
        bin(BinOp::Div, Expr::Num(1.0), Expr::Num(2.0))
    } else if near(c.abs(), 0.5f64.sqrt()) {
        root(2.0)
    } else if near(c.abs(), 0.75f64.sqrt()) {
        root(3.0)
    } else {
        return None;
    };
    Some(if c < 0.0 { neg(size) } else { size })
}

/// 偏角と数の比べ（$0<\arg z<\frac\pi4$）を、扇の条件に。偏角が残る形なら None
pub(super) fn sector(f: &Formula) -> Option<Formula> {
    let f = real(f);
    let left = std::cell::Cell::new(false);
    let f = f.rewrite_exprs(&|e| {
        Some(e.rewrite(&|x| {
            left.set(left.get() || matches!(x, Expr::Call(Func::Arg, _)));
            match x {
                Expr::Call(g @ (Func::Cos | Func::Sin), v) if v.len() == 1 => constant(&v[0]).and_then(|v| exact_cos(if *g == Func::Cos { v } else { v - PI / 2.0 })),
                _ => None,
            }
        }))
    });
    (!left.get()).then_some(f)
}

impl Cone<'_> {
    fn direction(&self, e: &Expr, v: f64) -> (Expr, Expr) {
        if !self.exact || constant(e).is_none() {
            return direction(e, v);
        }
        match (exact_cos(v), exact_cos(v - PI / 2.0)) {
            (Some(c), Some(s)) => (c, s),
            _ => direction(e, v),
        }
    }

    /// $\lvert u\rvert\sin(\arg u-\theta)$
    fn cross(&self, e: &Expr, v: f64) -> Expr {
        let (c, s) = self.direction(e, v);
        sum(times(self.im, c), neg(times(self.re, s)))
    }

    /// $\lvert u\rvert\cos(\arg u-\theta)$
    fn dot(&self, e: &Expr, v: f64) -> Expr {
        let (c, s) = self.direction(e, v);
        sum(times(self.re, c), times(self.im, s))
    }

    fn ray(&self, e: &Expr, v: f64) -> Formula {
        and(vec![chain(self.cross(e, v), Rel::Eq, ZERO), chain(ZERO, Rel::Le, self.dot(e, v))])
    }

    /// 幅が π までの扇（端の式・値・入るか）
    fn narrow(&self, lo: (&Expr, f64, bool), hi: (&Expr, f64, bool)) -> Formula {
        let mut width = hi.1 - lo.1;
        if width < 0.0 {
            width += 2.0 * PI;
        }
        let rel = |closed: bool| if closed { Rel::Le } else { Rel::Lt };
        let low = |closed: bool| chain(ZERO, rel(closed), self.cross(lo.0, lo.1));
        if (width - PI).abs() < 1e-12 {
            if lo.2 && hi.2 {
                return and(vec![low(true), self.nonzero.clone()]);
            }
            let on = |forward: bool| {
                let along = self.dot(lo.0, lo.1);
                let side = if forward { chain(ZERO, Rel::Lt, along) } else { chain(along, Rel::Lt, ZERO) };
                and(vec![chain(self.cross(lo.0, lo.1), Rel::Eq, ZERO), side])
            };
            return match (lo.2, hi.2) {
                (true, _) => Formula::Or(vec![low(false), on(true)]),
                (_, true) => Formula::Or(vec![low(false), on(false)]),
                _ => low(false),
            };
        }
        let mut out = vec![low(lo.2), chain(self.cross(hi.0, hi.1), rel(hi.2), ZERO)];
        if lo.2 && hi.2 {
            out.push(self.nonzero.clone());
        }
        and(out)
    }
}
