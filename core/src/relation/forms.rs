//! 条件の形だけから、関係 $x\sim y$ が同値関係と言えるか（文書 42 の ST7）。$x,y$ が数でも、$\mathbb R^n$ の点でも同じに言える根拠だけを使う:
//!
//! - **1 次の等式**: 条件が $\alpha x+\beta y=0$（$\alpha,\beta$ は有理数）を ∧・∨・¬ でつないだ形（$x=y\lor x=-y$ など）。法則の 3 つの文は、$x,y,z$ の
//!   どの 1 次の式が 0 かだけで決まるので、その組み合わせを全部調べれば、どの $n\ge1$ の $\mathbb R^n$ でも真偽が決まる
//! - **群の作用**: $\exists k\,(k\ne0\land x=ky)$ など。$k$ の動く範囲が掛け算の群（0 でない数・正の数・0 でない有理数・$\{1,-1\}$）なら、反射は $k=1$、
//!   対称は $1/k$、推移は積。$\exists k\in\mathbb Z\ x=y+ck$ は足し算の群
//! - **核の形**: $u(x)=u(y)$ と、$u(x)-u(y)$ が足し算の群（$\mathbb Z$・$\mathbb Q$・$\mathbb Z\times\mathbb Z$ など）に入る条件と、それらを ∧ でつないだもの
//!
//! 1 次元の法則だけを根拠にはしない（$xy>0\lor x=y=0$ は、数では同値関係でも、内積で読んだ平面の点では推移しない）

use crate::exact::num::{rat_of_literal, Rat};
use crate::functions::Func;
use crate::parser::{BinOp, Expr, Formula, Rel, SetE};

/// 形から言えたこと
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Form {
    /// 同値関係か
    pub holds: bool,
    /// 条件の式が、どの点でも決まるか（偽なら、反射律は式の決まる点だけ）
    pub total: bool,
    /// 根拠（注に書く）
    pub why: &'static str,
}

/// 条件 `cond` の、文字 `x`・`y` の関係を見る
pub(crate) fn of(cond: &Formula, x: &str, y: &str) -> Option<Form> {
    if let Some(holds) = linear(cond, x, y) {
        return Some(Form { holds, total: true, why: "条件が 1 次の等式だけなので、どの ℝⁿ の点でも同じに決まります" });
    }
    if action(cond, x, y).is_some() {
        return Some(Form { holds: true, total: true, why: "群の作用で移り合う関係なので、どの ℝⁿ の点でも同値関係です" });
    }
    kernel(cond, x, y).map(|total| Form { holds: true, total, why: "u(x) と u(y) を比べる形なので、同値関係です" })
}

// ---------------------------------------------------------------------------
// 1 次の等式
// ---------------------------------------------------------------------------

fn rational(e: &Expr) -> Option<Rat> {
    Some(match e {
        Expr::Num(v) => rat_of_literal(*v)?,
        Expr::Neg(a) => -rational(a)?,
        Expr::Bin(op, a, b) => {
            let (a, b) = (rational(a)?, rational(b)?);
            match op {
                BinOp::Add => a + b,
                BinOp::Sub => a - b,
                BinOp::Mul => a * b,
                BinOp::Div if !b.is_zero() => a / b,
                _ => return None,
            }
        }
        _ => return None,
    })
}

/// $\alpha x+\beta y$ の $(\alpha,\beta)$
pub(crate) fn coefficients(e: &Expr, x: &str, y: &str) -> Option<[Rat; 2]> {
    let zero = || Rat::from(crate::exact::num::Int::from(0));
    let one = || Rat::from(crate::exact::num::Int::from(1));
    Some(match e {
        Expr::Var(v) if v == x => [one(), zero()],
        Expr::Var(v) if v == y => [zero(), one()],
        Expr::Num(0.0) => [zero(), zero()],
        Expr::Neg(a) => coefficients(a, x, y)?.map(|q| -q),
        Expr::Bin(op @ (BinOp::Add | BinOp::Sub), a, b) => {
            let ([a, b], [c, d]) = (coefficients(a, x, y)?, coefficients(b, x, y)?);
            if *op == BinOp::Add { [a + c, b + d] } else { [a - c, b - d] }
        }
        Expr::Bin(BinOp::Mul, a, b) => match (rational(a), rational(b)) {
            (Some(k), _) => coefficients(b, x, y)?.map(|q| q * k.clone()),
            (_, Some(k)) => coefficients(a, x, y)?.map(|q| q * k.clone()),
            _ => return None,
        },
        Expr::Bin(BinOp::Div, a, b) => {
            let k = rational(b).filter(|k| !k.is_zero())?;
            coefficients(a, x, y)?.map(|q| q / k.clone())
        }
        _ => return None,
    })
}

/// 等式 $a=b$ の、左 − 右の係数
fn equation(a: &Expr, b: &Expr, x: &str, y: &str) -> Option<[Rat; 2]> {
    let ([a, b], [c, d]) = (coefficients(a, x, y)?, coefficients(b, x, y)?);
    Some([a - c, b - d])
}

/// 1 次の等式をつないだ文の真偽（等式の真偽は `zero` が決める）。ほかの形があれば None
pub(crate) fn truth(f: &Formula, x: &str, y: &str, zero: &mut dyn FnMut(&[Rat; 2]) -> bool) -> Option<bool> {
    let mut go = |g: &Formula| truth(g, x, y, zero);
    Some(match f {
        Formula::True => true,
        Formula::False => false,
        Formula::Not(a) => !go(a)?,
        Formula::And(v) => {
            let all = v.iter().map(go).collect::<Option<Vec<bool>>>()?;
            all.iter().all(|t| *t)
        }
        Formula::Or(v) => {
            let all = v.iter().map(go).collect::<Option<Vec<bool>>>()?;
            all.iter().any(|t| *t)
        }
        Formula::Implies(a, b) => {
            let (a, b) = (go(a)?, go(b)?);
            !a || b
        }
        Formula::Iff(a, b) => go(a)? == go(b)?,
        Formula::Xor(a, b) => go(a)? != go(b)?,
        Formula::Ne(a, b) => !zero(&equation(a, b, x, y)?),
        Formula::Chain(c) if c.rels.iter().all(|r| *r == Rel::Eq) => {
            let all = c.exprs.windows(2).map(|w| equation(&w[0], &w[1], x, y)).collect::<Option<Vec<_>>>()?;
            all.iter().map(|q| zero(q)).collect::<Vec<bool>>().iter().all(|t| *t)
        }
        _ => return None,
    })
}

type V3 = [Rat; 3];

fn cross(a: &V3, b: &V3) -> V3 {
    let at = |i: usize, j: usize| a[i].clone() * b[j].clone() - a[j].clone() * b[i].clone();
    [at(1, 2), at(2, 0), at(0, 1)]
}

fn dot(a: &V3, b: &V3) -> Rat {
    a[0].clone() * b[0].clone() + a[1].clone() * b[1].clone() + a[2].clone() * b[2].clone()
}

fn nothing(a: &V3) -> bool {
    a.iter().all(|q| q.is_zero())
}

/// 1 次の等式だけの条件なら、3 つの法則が成り立つか（$\mathbb R^n$ の $n$ によらない）
fn linear(cond: &Formula, x: &str, y: &str) -> Option<bool> {
    // 条件に出る等式
    let mut atoms: Vec<[Rat; 2]> = Vec::new();
    truth(cond, x, y, &mut |q| {
        if !atoms.contains(q) {
            atoms.push(q.clone());
        }
        true
    })?;
    if atoms.len() > 8 {
        return None;
    }
    // 3 つの点の 1 次の式: 等式 q を、i 番目と j 番目の点に
    let put = |q: &[Rat; 2], i: usize, j: usize| -> V3 {
        let mut v: V3 = std::array::from_fn(|_| Rat::from(crate::exact::num::Int::from(0)));
        v[i] = v[i].clone() + q[0].clone();
        v[j] = v[j].clone() + q[1].clone();
        v
    };
    let mut forms: Vec<V3> = Vec::new();
    for q in &atoms {
        for (i, j) in [(0, 0), (0, 1), (1, 0), (1, 2), (0, 2)] {
            let v = put(q, i, j);
            if !nothing(&v) && !forms.contains(&v) {
                forms.push(v);
            }
        }
    }
    let holds = |zero: &dyn Fn(&V3) -> bool| -> Option<bool> {
        let at = |i: usize, j: usize| truth(cond, x, y, &mut |q| zero(&put(q, i, j)));
        Some(at(0, 0)? && (!at(0, 1)? || at(1, 0)?) && (!(at(0, 1)? && at(1, 2)?) || at(0, 2)?))
    };
    // 0 になる式の集まりは、式の張る空間 1 つ（{0}・1 本・2 本・全部）ごとに決まる
    let none = |v: &V3| nothing(v);
    let all = |_: &V3| true;
    let mut ok = holds(&none)? && holds(&all)?;
    for (k, a) in forms.iter().enumerate() {
        ok = ok && holds(&|v: &V3| nothing(&cross(a, v)))?;
        for b in &forms[k + 1..] {
            let n = cross(a, b);
            if ok && !nothing(&n) {
                ok = holds(&|v: &V3| dot(&n, v).is_zero())?;
            }
        }
        if !ok {
            break;
        }
    }
    Some(ok)
}

// ---------------------------------------------------------------------------
// 群の作用
// ---------------------------------------------------------------------------

fn parts(f: &Formula) -> Vec<&Formula> {
    match f {
        Formula::And(v) => v.iter().flat_map(parts).collect(),
        Formula::True => Vec::new(),
        f => vec![f],
    }
}

/// $\exists k$ の、$k$ の範囲
#[derive(Default)]
struct Range {
    nonzero: bool,
    rational: bool,
    whole: bool,
    /// 並べた範囲
    listed: Option<Vec<Rat>>,
}

fn range(set: Option<&SetE>) -> Option<Range> {
    let mut out = Range::default();
    match set {
        None | Some(SetE::Numbers('ℝ')) => {}
        Some(SetE::Numbers('ℚ')) => out.rational = true,
        Some(SetE::Numbers('ℤ')) => out.whole = true,
        Some(SetE::Finite(v)) => out.listed = Some(v.iter().map(rational).collect::<Option<_>>()?),
        Some(SetE::Diff(a, b)) if matches!(&**b, SetE::Finite(v) if matches!(v.as_slice(), [Expr::Num(0.0)])) => {
            out = range(Some(a))?;
            out.nonzero = true;
        }
        Some(SetE::Interval { lo: Expr::Num(0.0), hi, lo_open: true, .. }) if matches!(hi, Expr::Const(_) | Expr::Num(_)) && !matches!(hi, Expr::Num(v) if v.is_finite()) => out.nonzero = true,
        _ => return None,
    }
    Some(out)
}

/// $(\alpha x+\beta y)$ と、$k$ の定数倍の項があるか
fn with_shift(e: &Expr, x: &str, y: &str, k: &str) -> Option<([Rat; 2], bool)> {
    if let Some(q) = coefficients(e, x, y) {
        return Some((q, false));
    }
    let constant = |e: &Expr| ![x, y, k].iter().any(|v| e.uses_var(v));
    let nil = || std::array::from_fn(|_| Rat::from(crate::exact::num::Int::from(0)));
    match e {
        Expr::Var(v) if v == k => Some((nil(), true)),
        Expr::Neg(a) => with_shift(a, x, y, k).map(|(q, s)| (q.map(|q| -q), s)),
        Expr::Bin(op @ (BinOp::Add | BinOp::Sub), a, b) => {
            let (([a, b], s), ([c, d], t)) = (with_shift(a, x, y, k)?, with_shift(b, x, y, k)?);
            Some((if *op == BinOp::Add { [a + c, b + d] } else { [a - c, b - d] }, s || t))
        }
        Expr::Bin(BinOp::Mul, a, b) => {
            // c·k・k·c・(c·k)·d
            let only = |e: &Expr| with_shift(e, x, y, k).filter(|(q, _)| q.iter().all(|q| q.is_zero()));
            (constant(a) && only(b).is_some() || constant(b) && only(a).is_some()).then(|| (nil(), true))
        }
        Expr::Bin(BinOp::Div, a, b) if constant(b) => with_shift(a, x, y, k).filter(|(q, _)| q.iter().all(|q| q.is_zero())),
        _ => None,
    }
}

/// 群の作用と分かれば、その群の形
struct Acts {
    /// 掛け算の群で、−1 を含む
    minus: bool,
    /// 掛け算の群 {1, −1}
    signs: bool,
}

fn action(cond: &Formula, x: &str, y: &str) -> Option<Acts> {
    let Formula::Quant { exists: true, var: k, range: set, body } = cond else { return None };
    let mut group = range(set.as_deref())?;
    let mut positive = matches!(set.as_deref(), Some(SetE::Interval { .. }));
    let mut equation = None;
    for f in parts(body) {
        let of_k = |e: &Expr| matches!(e, Expr::Var(v) if v == k);
        let nil = |e: &Expr| matches!(e, Expr::Num(v) if *v == 0.0);
        match f {
            Formula::Ne(a, b) if of_k(a) && nil(b) || nil(a) && of_k(b) => group.nonzero = true,
            Formula::Not(g) if matches!(&**g, Formula::Chain(c) if c.rels == [Rel::Eq] && (of_k(&c.exprs[0]) && nil(&c.exprs[1]) || nil(&c.exprs[0]) && of_k(&c.exprs[1]))) => group.nonzero = true,
            Formula::Chain(c) if c.rels == [Rel::Gt] && of_k(&c.exprs[0]) && nil(&c.exprs[1]) || matches!(f, Formula::Chain(c) if c.rels == [Rel::Lt] && nil(&c.exprs[0]) && of_k(&c.exprs[1])) => (group.nonzero, positive) = (true, true),
            Formula::In(e, s) if of_k(e) => match range(Some(s)) {
                Some(more) if group.listed.is_none() => {
                    positive |= matches!(s, SetE::Interval { .. });
                    group = Range { nonzero: group.nonzero || more.nonzero, rational: group.rational || more.rational, whole: group.whole || more.whole, listed: more.listed };
                }
                _ => return None,
            },
            Formula::Chain(c) if c.rels == [Rel::Eq] && equation.is_none() => equation = Some((&c.exprs[0], &c.exprs[1])),
            _ => return None,
        }
    }
    let (a, b) = equation?;
    // 掛け算の群 x = ky
    let product = |p: &Expr, q: &Expr| {
        let var = |e: &Expr, n: &str| matches!(e, Expr::Var(v) if v == n);
        let one = |u: &str, v: &str| var(p, u) && matches!(q, Expr::Bin(BinOp::Mul, m, n) if var(m, k) && var(n, v) || var(m, v) && var(n, k));
        one(x, y) || one(y, x)
    };
    if product(a, b) || product(b, a) {
        let one = || Rat::from(crate::exact::num::Int::from(1));
        return match &group.listed {
            // 並べた範囲: 積と逆数で閉じているか
            Some(v) => {
                let v: Vec<&Rat> = v.iter().filter(|q| !(group.nonzero && q.is_zero())).collect();
                let times = |a: &Rat, b: &Rat| a.clone() * b.clone();
                let closed = !v.is_empty() && !positive && v.iter().all(|a| !a.is_zero() && v.iter().any(|b| times(a, b) == one()) && v.iter().all(|b| v.contains(&&times(a, b))));
                let minus = v.contains(&&-one());
                closed.then_some(Acts { minus, signs: minus && v.iter().all(|q| times(q, q) == one()) })
            }
            None => (group.nonzero && !group.whole).then_some(Acts { minus: !positive, signs: false }),
        };
    }
    // 足し算の群 x = y + ck
    if group.nonzero || group.listed.is_some() {
        return None;
    }
    let (([a, b], s), ([c, d], t)) = (with_shift(a, x, y, k)?, with_shift(b, x, y, k)?);
    let (p, q) = (a - c, b - d);
    ((s || t) && !p.is_zero() && (p + q).is_zero()).then_some(Acts { minus: false, signs: false })
}

/// 球面 $S^n$（$n\ge1$）の上で、関係が $y=\pm x$ と同じか。球面の 2 点は $y=x$・$y=-x$・1 次独立のどれかなので、1 次の等式の条件はこの 3 つで決まる
pub(crate) fn opposite_on_sphere(cond: &Formula, x: &str, y: &str) -> bool {
    let at = |zero: &dyn Fn(&[Rat; 2]) -> bool| truth(cond, x, y, &mut |q| zero(q));
    let same = at(&|q| (q[0].clone() + q[1].clone()).is_zero());
    if let (Some(same), Some(opposite), Some(apart)) = (same, at(&|q| q[0] == q[1]), at(&|q| q[0].is_zero() && q[1].is_zero())) {
        return same && opposite && !apart;
    }
    // x = ky は、長さがどちらも 1 なので k = ±1
    action(cond, x, y).is_some_and(|a| a.minus)
}

/// $\mathbb R$ の上で、関係が $y=\pm x$ と同じか。1 次の等式の条件は、比 $y/x$ が等式ごとに決まる値のところでだけ変わる
pub(crate) fn opposite_on_line(cond: &Formula, x: &str, y: &str) -> bool {
    let one = || Rat::from(crate::exact::num::Int::from(1));
    let mut points: Vec<[Rat; 2]> = vec![[one(), one()], [one(), -one()]];
    if truth(cond, x, y, &mut |q| {
        // αx + βy = 0 の向き (β, −α)
        points.push([q[1].clone(), -q[0].clone()]);
        true
    })
    .is_some()
    {
        let at = |p: &[Rat; 2]| truth(cond, x, y, &mut |q| (q[0].clone() * p[0].clone() + q[1].clone() * p[1].clone()).is_zero());
        let signs = |p: &[Rat; 2]| p[0] == p[1] || p[0] == -p[1].clone();
        // どの等式も成り立たない比
        let apart = truth(cond, x, y, &mut |q| q[0].is_zero() && q[1].is_zero());
        return apart == Some(false) && points.iter().all(|p| at(p) == Some(signs(p)));
    }
    if let Formula::Chain(c) = cond {
        let even = |e: &Expr, v: &str| match e {
            Expr::Call(Func::Abs, a) => matches!(a.as_slice(), [Expr::Var(n)] if n == v),
            Expr::Bin(BinOp::Pow, a, k) => matches!(&**a, Expr::Var(n) if n == v) && matches!(**k, Expr::Num(2.0)),
            _ => false,
        };
        if let ([a, b], [Rel::Eq]) = (c.exprs.as_slice(), c.rels.as_slice()) {
            return (even(a, x) && even(b, y) || even(a, y) && even(b, x)) && swapped(a, b, x, y);
        }
    }
    action(cond, x, y).is_some_and(|a| a.signs)
}

// ---------------------------------------------------------------------------
// 核の形
// ---------------------------------------------------------------------------

/// 足し算の群と分かる集合
fn additive(s: &SetE) -> bool {
    match s {
        SetE::Numbers('ℤ' | 'ℚ' | 'ℝ') => true,
        SetE::Product(v) => v.iter().all(additive),
        _ => false,
    }
}

/// $e=u(x)-u(y)$ か（定数で割ったものも）
fn difference(e: &Expr, x: &str, y: &str) -> bool {
    if coefficients(e, x, y).is_some_and(|[a, b]| (a + b).is_zero()) {
        return true;
    }
    match e {
        Expr::Bin(BinOp::Sub, a, b) => swapped(a, b, x, y),
        Expr::Bin(BinOp::Div, a, c) => !c.uses_var(x) && !c.uses_var(y) && difference(a, x, y),
        Expr::Neg(a) => difference(a, x, y),
        _ => false,
    }
}

/// `b` は、`a` の `x` を `y` にした式か（その逆も）
fn swapped(a: &Expr, b: &Expr, x: &str, y: &str) -> bool {
    let to = |e: &Expr, from: &str, to: &str| e.substitute(&|n: &str| (n == from).then(|| Expr::Var(to.into())));
    !a.uses_var(y) && !b.uses_var(x) && to(a, x, y) == *b || !a.uses_var(x) && !b.uses_var(y) && to(a, y, x) == *b
}

/// 核の形なら、式がどこでも決まるか
fn kernel(cond: &Formula, x: &str, y: &str) -> Option<bool> {
    let list = parts(cond);
    if list.is_empty() {
        return None;
    }
    let vars = [x.to_string(), y.to_string()];
    let total = |e: &Expr| super::judge::prove::total(e, &vars, &crate::expand::sliders());
    let mut whole = true;
    for f in list {
        match f {
            Formula::In(e, s) if additive(s) && difference(e, x, y) => whole &= total(e),
            Formula::Chain(c) => match (c.exprs.as_slice(), c.rels.as_slice()) {
                ([Expr::Num(a), Expr::Num(b)], [Rel::Le]) if a <= b => {}
                ([Expr::Call(Func::Mod, v), Expr::Num(0.0)], [Rel::Eq]) if v.len() == 2 && difference(&v[0], x, y) && !v[1].uses_var(x) && !v[1].uses_var(y) => whole &= total(&v[0]),
                ([a, b], [Rel::Eq]) if swapped(a, b, x, y) => whole &= total(a) && total(b),
                _ => return None,
            },
            _ => return None,
        }
    }
    Some(whole)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn form(t: &str) -> Option<bool> {
        of(&crate::parser::parse_formula(t, &[]).unwrap(), "x", "y").map(|f| f.holds)
    }

    #[test]
    fn linear_conditions() {
        for (t, holds) in [
            ("x=y∨x=-y", true),
            ("x-y=0", true),
            ("2x=2y", true),
            ("x=2y", false),
            ("x=y∨x=2y", false),
            ("x=y∨x=2y∨2x=y", false),
            ("x=-y", false),
            ("x≠y", false),
            ("(x=0∧y=0)∨(x≠0∧y≠0)", true),
            ("x=y∨(x=0∨y=0)", false),
            ("x=0∨x=y", false),
        ] {
            assert_eq!(form(t), Some(holds), "{t}");
        }
        // 1 次の等式でない条件
        assert_eq!(form("x*y>0∨(x=0∧y=0)"), None);
        assert_eq!(form("x=y+1"), None);
    }

    #[test]
    fn opposite_points() {
        let read = |t: &str| crate::parser::parse_formula(t, &[]).unwrap();
        for (t, sphere, line) in [
            ("x=y∨x=-y", true, true),
            ("x-y=0∨x+y=0", true, true),
            ("x=y", false, false),
            ("x=y∨x=2y", false, false),
            ("x=y∨x=-y∨x=2y", true, false),
            ("0=0*x", false, false),
            ("@exists(k) k≠0∧x=k*y", true, false),
            ("@exists(k) k>0∧x=k*y", false, false),
            ("@exists(k∈⦃1,-1⦄) x=k*y", true, true),
            ("abs(x)=abs(y)", false, true),
            ("x^(2)=y^(2)", false, true),
            ("x^(3)=y^(3)", false, false),
        ] {
            assert_eq!((opposite_on_sphere(&read(t), "x", "y"), opposite_on_line(&read(t), "x", "y")), (sphere, line), "{t}");
        }
    }

    #[test]
    fn groups_and_kernels() {
        for t in ["@exists(k) k≠0∧x=k*y", "@exists(k) k>0∧y=k*x", "@exists(k∈⦃1,-1⦄) x=k*y", "@exists(k∈ℤ) x=y+k", "@exists(k∈ℤ) x-y=2*k", "x-y∈ℚ", "x^(2)-y^(2)∈ℤ", "abs(x)=abs(y)", "mod(x-y,3)=0", "x^(2)=y^(2)∧x-y∈ℤ"] {
            assert_eq!(form(t), Some(true), "{t}");
        }
        for t in ["@exists(k) x=k*y", "@exists(k∈ℤ) k≠0∧x=k*y", "@exists(k∈⦃1,2⦄) x=k*y", "@exists(k∈ℕ) x=y+k", "@exists(k) k≠1∧x=k*y", "x+y∈ℚ", "x-y∈ℕ", "x-2*y∈ℤ", "abs(x-y)<1", "@exists(k∈ℤ) k≠0∧x=y+k"] {
            assert_eq!(form(t), None, "{t}");
        }
        let total = |t: &str| of(&crate::parser::parse_formula(t, &[]).unwrap(), "x", "y").unwrap().total;
        assert!(total("x^(2)-y^(2)∈ℤ") && !total("ln(x)=ln(y)"));
    }
}
