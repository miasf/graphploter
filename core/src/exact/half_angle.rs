//! 積分の中身の根号 $\sqrt{c(1\pm\cos\theta)}$・$\sqrt{c(1\pm\sin\theta)}$ を、半角の公式で外す。
//!
//! 曲線の長さ $\int\sqrt{x'^2+y'^2}\,dt$ を定義のまま書くと、転がる円・ハート形の曲線では中身が $\sqrt{2-2\cos t}$ の形になる。
//! 原始関数は $\lvert\sin\frac t2\rvert$ にすると求まる（折れ目で区間を分けるのは [`super::definite`]）:
//!
//! - $1+\cos\theta=2\cos^2\frac\theta2$、$1-\cos\theta=2\sin^2\frac\theta2$
//! - $1+\sin\theta=2\cos^2(\frac\theta2-\frac\pi4)$、$1-\sin\theta=2\sin^2(\frac\theta2-\frac\pi4)$
//!
//! 累乗・積の入った三角関数の式は、角の倍数の和に直してから見る（星形の曲線の $9\cos^4t\sin^2t+9\sin^4t\cos^2t=\frac98(1-\cos4t)$）。
//! 多項式は、平方の因子を外す（$\sqrt{t^2+t^4}=\lvert t\rvert\sqrt{1+t^2}$）。
//!
//! どれも、どの実数 $\theta$ でも等しい式。根号の中が 0 以上なのは $c>0$ のときなので、$c$ は正の数だけ。

use super::num::{Nat, Rat};
use super::term::{add, call, mul, neg, pow, Atom, Term};
use super::vanish::simple_kept;
use crate::functions::Func;

fn has(t: &Term, x: &str) -> bool {
    match t {
        Term::Sym(s) => s == x,
        Term::Num(_) | Term::Atom(_) => false,
        Term::Add(v) | Term::Mul(v) | Term::Fn(_, v) | Term::Tuple(v) | Term::List(v) | Term::Matrix(_, _, v) => v.iter().any(|a| has(a, x)),
        Term::Pow(b, e) => has(b, x) || has(e, x),
    }
}

/// `d·cos θ`・`d·sin θ` の d・関数・θ
fn wave(t: &Term) -> Option<(Rat, Func, Term)> {
    let one = |t: &Term| match t {
        Term::Fn(f @ (Func::Cos | Func::Sin), a) if a.len() == 1 => Some((*f, a[0].clone())),
        _ => None,
    };
    if let Some((f, a)) = one(t) {
        return Some((Rat::ONE, f, a));
    }
    let Term::Mul(v) = t else { return None };
    let [Term::Num(d), w] = v.as_slice() else { return None };
    one(w).map(|(f, a)| (d.clone(), f, a))
}

/// $c(1\pm\cos\theta)$・$c(1\pm\sin\theta)$ なら、$2c$ と、2 乗すると残りになる関数
fn square(t: &Term) -> Option<(Rat, Term)> {
    let Term::Add(v) = t else { return None };
    let [p, q] = v.as_slice() else { return None };
    let (c, (d, f, angle)) = match (p, q) {
        (Term::Num(c), w) | (w, Term::Num(c)) => (c.clone(), wave(w)?),
        _ => return None,
    };
    if c <= Rat::ZERO || (d != c && d != -c.clone()) {
        return None;
    }
    let half = mul(vec![Term::rat(1, 2), angle]);
    let turned = if f == Func::Sin { add(vec![half, mul(vec![Term::rat(-1, 4), Term::Atom(Atom::Pi)])]) } else { half };
    let root = call(if d == c { Func::Cos } else { Func::Sin }, vec![turned]);
    Some((c * Rat::from(2), root))
}

/// $\sum a_ke^{ikx}$（k は分数、a_k は実部と虚部の組）
type Waves = std::collections::BTreeMap<Rat, (Rat, Rat)>;

/// 角の倍数の種類の上限
const MOST_WAVES: usize = 64;

/// x の有理数倍の角の cos・sin の多項式を、角の倍数の和に
fn waves(t: &Term, x: &str) -> Option<Waves> {
    let times = |a: &Waves, b: &Waves| -> Option<Waves> {
        let mut out = Waves::new();
        for (k, (p, q)) in a {
            for (l, (r, s)) in b {
                let e = out.entry(k.clone() + l.clone()).or_insert((Rat::ZERO, Rat::ZERO));
                e.0 = e.0.clone() + p.clone() * r.clone() - q.clone() * s.clone();
                e.1 = e.1.clone() + p.clone() * s.clone() + q.clone() * r.clone();
            }
        }
        out.retain(|_, v| *v != (Rat::ZERO, Rat::ZERO));
        (out.len() <= MOST_WAVES).then_some(out)
    };
    match t {
        Term::Num(c) => Some(Waves::from([(Rat::ZERO, (c.clone(), Rat::ZERO))])),
        Term::Add(v) => v.iter().try_fold(Waves::new(), |mut sum, t| {
            for (k, (p, q)) in waves(t, x)? {
                let e = sum.entry(k).or_insert((Rat::ZERO, Rat::ZERO));
                *e = (e.0.clone() + p, e.1.clone() + q);
            }
            sum.retain(|_, v| *v != (Rat::ZERO, Rat::ZERO));
            Some(sum)
        }),
        Term::Mul(v) => v.iter().try_fold(Waves::from([(Rat::ZERO, (Rat::ONE, Rat::ZERO))]), |p, t| times(&p, &waves(t, x)?)),
        Term::Pow(b, e) => {
            let Term::Num(n) = &**e else { return None };
            let n = (1..=12u32).find(|k| *n == Rat::from(i64::from(*k)))?;
            let b = waves(b, x)?;
            (1..n).try_fold(b.clone(), |p, _| times(&p, &b))
        }
        Term::Fn(f @ (Func::Cos | Func::Sin), a) => {
            let [a] = a.as_slice() else { return None };
            let p = super::poly::to_poly(a, x).filter(|p| p.deg() == 1 && p.coefficient(0) == Rat::ZERO)?;
            let (k, half) = (p.coefficient(1), Rat::ONE / Rat::from(2));
            // cos = (e^{ikx} + e^{−ikx})/2、sin = (−i e^{ikx} + i e^{−ikx})/2
            let of = |s: Rat| if *f == Func::Cos { (half.clone(), Rat::ZERO) } else { (Rat::ZERO, s * half.clone()) };
            Some(Waves::from([(k.clone(), of(-Rat::ONE)), (-k, of(Rat::ONE))]))
        }
        _ => None,
    }
}

/// 角の倍数の和に直すと $c+d\cos kx$・$c+d\sin kx$ だけになる式を、その形に
fn single_wave(t: &Term, x: &str) -> Option<Term> {
    let w = waves(t, x)?;
    let c = w.get(&Rat::ZERO).filter(|c| c.1 == Rat::ZERO)?.0.clone();
    let above: Vec<_> = w.iter().filter(|(k, _)| **k > Rat::ZERO).collect();
    let [(k, (p, q))] = above.as_slice() else { return None };
    let angle = mul(vec![Term::Num((*k).clone()), Term::Sym(x.into())]);
    let (f, d) = match (*p == Rat::ZERO, *q == Rat::ZERO) {
        (false, true) => (Func::Cos, p.clone() * Rat::from(2)),
        (true, false) => (Func::Sin, -q.clone() * Rat::from(2)),
        _ => return None,
    };
    Some(add(vec![Term::Num(c), mul(vec![Term::Num(d), call(f, vec![angle])])]))
}

/// 分数式の平方の因子: $\frac nd=\frac{u^2v}{d^2}$（$nd=u^2v$）の n/d の q 乗。u も d も数だけなら None。
/// $\frac cd$（c は数）は、いつも外す（$d<0$ の所では $d^{-q}$ と偏角の符号が違うので、$\lvert d\rvert^{-2q}(cd)^q$ の形）
fn square_factor(t: &Term, x: &str, q: &Rat) -> Option<Term> {
    use super::poly::{from_poly, gcd, squarefree, to_rational, Poly};
    let (n, d) = to_rational(t, x).or_else(|| to_rational(&simple_kept(t), x)).filter(|(n, d)| n.deg() + d.deg() <= 24 && !n.is_zero() && !d.is_zero())?;
    let g = gcd(&n, &d);
    let (n, d) = (n.divrem(&g).0, d.divrem(&g).0);
    let p = n.mul(&d);
    let (mut u, mut v) = (Poly::constant(Rat::ONE), Poly::constant(p.lc()));
    for (f, m) in squarefree(&p) {
        let f = f.monic();
        u = u.mul(&f.pow(m / 2));
        v = v.mul(&f.pow(m % 2));
    }
    ((u.deg() > 0 || n.deg() == 0 && d.deg() > 0) && u.mul(&u).mul(&v).sub(&p).is_zero()).then(|| {
        let size = |p: &Poly, k: Rat| pow(call(Func::Abs, vec![from_poly(p, x)]), Term::Num(k * Rat::from(2)));
        mul(vec![size(&u, q.clone()), size(&d, -q.clone()), pow(from_poly(&v, x), Term::Num(q.clone()))])
    })
}

/// 積の中の、正の因子 $e^u$ と、三角関数・双曲線関数の偶数乗を外した q 乗（$1+\tan^2x=\cos^{-2}x$ も）。外せるものが無ければ None
fn even_factors(t: &Term, q: &Rat) -> Option<Term> {
    use super::num::as_int;
    // tan² = cos⁻² − 1。`gone` の 2 乗は、もう一方の関数で
    fn cosines(t: &Term, gone: Option<Func>) -> Term {
        let list = |v: &[Term]| v.iter().map(|t| cosines(t, gone)).collect::<Vec<_>>();
        match t {
            Term::Pow(b, e) => match (&**b, &**e) {
                (Term::Fn(Func::Tan, a), Term::Num(n)) if *n == Rat::from(2) => add(vec![pow(call(Func::Cos, a.clone()), Term::int(-2)), Term::int(-1)]),
                (Term::Fn(f, a), Term::Num(n)) if *n == Rat::from(2) && gone == Some(*f) => {
                    let other = if *f == Func::Sin { Func::Cos } else { Func::Sin };
                    add(vec![Term::one(), neg(pow(call(other, a.clone()), Term::int(2)))])
                }
                _ => pow(cosines(b, gone), (**e).clone()),
            },
            Term::Add(v) => add(list(v)),
            Term::Mul(v) => mul(list(v)),
            _ => t.clone(),
        }
    }
    let even = |e: &Term| matches!(e, Term::Num(n) if as_int(n).is_some() && as_int(&(n.clone() / Rat::from(2))).is_some());
    let first = simple_kept(t);
    let forms = std::iter::once(simple_kept(&cosines(&first, None))).chain([Func::Sin, Func::Cos].into_iter().map(|f| super::commands::expand(&cosines(&first, Some(f)))));
    forms.into_iter().find_map(|simple| split_even(&simple, q, &even))
}

/// 1 つの積から、外せる因子を外した q 乗
fn split_even(simple: &Term, q: &Rat, even: &dyn Fn(&Term) -> bool) -> Option<Term> {
    let list = if let Term::Mul(v) = simple { v.clone() } else { vec![simple.clone()] };
    let (mut out, mut rest) = (Vec::new(), Vec::new());
    for f in list {
        match &f {
            Term::Pow(b, e) if **b == Term::Atom(Atom::E) => out.push(pow((**b).clone(), mul(vec![(**e).clone(), Term::Num(q.clone())]))),
            Term::Pow(b, e) if even(e) && matches!(**b, Term::Fn(Func::Cos | Func::Sin | Func::Cosh | Func::Sinh, _)) => {
                out.push(pow(call(Func::Abs, vec![(**b).clone()]), mul(vec![(**e).clone(), Term::Num(q.clone())])));
            }
            _ => rest.push(f),
        }
    }
    (!out.is_empty()).then(|| {
        out.push(pow(mul(rest), Term::Num(q.clone())));
        mul(out)
    })
}

/// 根号（$q$ の分母が 2 のべき）を外した式。外せるものが無ければ None
pub(crate) fn opened(f: &Term, x: &str) -> Option<Term> {
    fn walk(t: &Term, x: &str, hit: &mut bool) -> Term {
        if !has(t, x) {
            return t.clone();
        }
        match t {
            Term::Pow(b, e) => {
                if let Term::Num(q) = &**e {
                    if *q.denominator() == Nat::from(2u8) {
                        if let Some((c, root)) = square(b).or_else(|| square(&simple_kept(b))).or_else(|| square(&single_wave(b, x)?)) {
                            *hit = true;
                            return mul(vec![pow(Term::Num(c), (**e).clone()), pow(call(Func::Abs, vec![root]), Term::Num(q * Rat::from(2)))]);
                        }
                        if let Some(out) = square_factor(b, x, q).or_else(|| even_factors(b, q)) {
                            *hit = true;
                            return out;
                        }
                    }
                }
                pow(walk(b, x, hit), walk(e, x, hit))
            }
            Term::Add(v) => add(v.iter().map(|t| walk(t, x, hit)).collect()),
            Term::Mul(v) => mul(v.iter().map(|t| walk(t, x, hit)).collect()),
            Term::Fn(g, v) => call(*g, v.iter().map(|t| walk(t, x, hit)).collect()),
            _ => t.clone(),
        }
    }
    let mut hit = false;
    let out = walk(f, x, &mut hit);
    hit.then_some(out)
}
