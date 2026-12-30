//! $\forall x\in I\ \sum_nc_nx^{\alpha n+\beta}=g(x)$ を、$g$ の微分方程式と $x=0$ での値から示す。
//!
//! - **階乗**: $S=C\sum_{n\ge m}\rho^n\frac{x^{\alpha n+\beta}}{(\alpha n+\beta)!}$ は $S^{(\alpha)}=\rho S+(\text{最初の項の微分})$ を満たす。
//!   $g$ も同じ方程式を満たし、$0$ での $\alpha-1$ 階までの値が同じなら、解は 1 つなので等しい（$e^x$・$\sin x$・$\cosh x$ など）
//! - **分母が 1 次**: $S=C\sum_{n\ge m}\rho^n\frac{x^{\alpha n+\beta}}{\alpha n+\beta}$ の微分は等比級数。$g'$ が同じで $g(0)=0$ なら等しい
//!   （$\ln(1+x)$・$\arctan x$ など）。収束する範囲の端は、アーベルの定理で（交代級数のときだけ）
//! - **ゼータ**: $\sum_{n\ge1}n^{-s}=\zeta(s)$（$s>1$）

use super::pointwise::{order, span, End, LETTER};
use crate::eval::Params;
use crate::exact::assume::Props;
use crate::exact::circle::uses;
use crate::exact::convert::Converter;
use crate::exact::diff::{diff, subst_checked};
use crate::exact::num::{self, Rat};
use crate::exact::term::{add, call, mul, neg, pow, sub, Term};
use crate::functions::Func;
use crate::parser::Expr;
use std::cmp::Ordering;

/// 番号の 1 次式 $an+b$
fn linear(t: &Term, n: &str) -> Option<(Rat, Rat)> {
    let t = crate::exact::commands::expand(t);
    let (mut a, mut b) = (Rat::ZERO, Rat::ZERO);
    for p in if let Term::Add(v) = &t { v.clone() } else { vec![t.clone()] } {
        let (c, rest) = crate::exact::term::split_coeff(&p);
        if rest.is_one() {
            b += c;
        } else if rest == Term::Sym(n.into()) {
            a += c;
        } else {
            return None;
        }
    }
    Some((a, b))
}

/// 項 $C\rho^nx^{\alpha n+\beta}$ と、階乗の引数・1 次の分母
struct Series {
    front: Rat,
    ratio: Rat,
    power: (Rat, Rat),
    factorial: Option<(Rat, Rat)>,
    below: Option<(Rat, Rat)>,
}

fn read(t: &Term, n: &str) -> Option<Series> {
    let mut s = Series { front: Rat::ONE, ratio: Rat::ONE, power: (Rat::ZERO, Rat::ZERO), factorial: None, below: None };
    let raise = |q: &Rat, k: i64| pow(Term::Num(q.clone()), Term::int(k)).as_rat().cloned();
    for f in if let Term::Mul(v) = t { v.clone() } else { vec![t.clone()] } {
        if let Some(q) = f.as_rat() {
            s.front = s.front * q;
            continue;
        }
        let (base, index) = if let Term::Pow(b, e) = &f { ((**b).clone(), (**e).clone()) } else { (f.clone(), Term::one()) };
        if base == Term::Sym(LETTER.into()) {
            let (a, b) = linear(&index, n)?;
            s.power = (s.power.0 + a, s.power.1 + b);
        } else if let Some(q) = base.as_rat() {
            let (a, b) = linear(&index, n)?;
            let whole = |q: &Rat| num::as_int(q).and_then(|k| i64::try_from(k).ok());
            s.ratio = s.ratio * raise(q, whole(&a)?)?;
            s.front = s.front * raise(q, whole(&b)?)?;
        } else if index == Term::int(-1) {
            match &base {
                Term::Fn(Func::Gamma, u) if s.factorial.is_none() => s.factorial = Some(linear(u.first()?, n)?),
                b if s.below.is_none() => s.below = Some(linear(b, n)?),
                _ => return None,
            }
        } else {
            return None;
        }
    }
    Some(s)
}

/// 範囲のどの x でも、和 `whole` と式 `other` が等しいと示せるか
pub(super) fn shown(whole: &Expr, other: &Expr, lo: &End, hi: &End, params: &Params) -> bool {
    crate::exact::with_work_limit(crate::exact::DEFAULT_WORK / 2, || matched(whole, other, lo, hi, params)).0 == Some(true)
}

fn matched(whole: &Expr, other: &Expr, lo: &End, hi: &End, params: &Params) -> Option<bool> {
    let Expr::Binder { op, var, args, body } = whole else { return None };
    let [from, to] = args.as_slice() else { return None };
    if op != "sum" || to.infinity_sign() != Some(1) || var == LETTER {
        return None;
    }
    let first = Converter::new(&crate::expand::current_defs(), params).with_letters(&[], &[], from).ok()?;
    let first = i64::try_from(num::as_int(first.as_rat()?)?).ok()?;
    let defs = crate::expand::current_defs();
    let term = |e: &Expr, x: Props| {
        let mut c = Converter::new(&defs, params);
        c.hold(LETTER, Term::Sym(LETTER.into()), x);
        c.hold(var, Term::Sym(var.clone()), if first > 0 { Props::INTEGER | Props::POSITIVE } else { Props::INTEGER });
        c.term(e).ok().filter(|t| !t.has_division_by_zero())
    };
    let x = Term::Sym(LETTER.into());
    // Σ n^{−s} = ζ(s)
    let one_to = matches!(lo, Some((t, shut)) if match order(t, &Term::one()) { Some(Ordering::Greater) => true, Some(Ordering::Equal) => !shut, _ => false });
    if first == 1 && one_to {
        let t = term(body, Props::POSITIVE)?;
        if t == pow(Term::Sym(var.clone()), neg(x.clone())) {
            return Some(sub(term(other, Props::POSITIVE)?, call(Func::Zeta, vec![x])).is_zero());
        }
    }
    let g = term(other, Props::REAL)?;
    if uses(&g, var) {
        return None;
    }
    let s = read(&term(body, Props::REAL)?, var)?;
    let step = usize::try_from(num::as_int(&s.power.0)?).ok().filter(|a| (1..=6).contains(a))?;
    // いちばん低い次数（0 以上の整数）
    let low = i64::try_from(num::as_int(&(s.power.0.clone() * Rat::from(first) + &s.power.1))?).ok().filter(|k| (0..=40).contains(k))?;
    let head = s.front.clone() * pow(Term::Num(s.ratio.clone()), Term::int(first)).as_rat()?;
    let zero_at = |t: &Term| crate::exact::vanish::vanishes(t);
    let at_zero = |t: &Term| subst_checked(t, LETTER, &Term::zero()).ok();
    match (&s.factorial, &s.below) {
        (Some((a, b)), None) => {
            // 階乗の中身は次数 + 1（(αn+β)! = Γ(αn+β+1)）
            if *a != s.power.0 || *b != s.power.1.clone() + Rat::ONE || !super::exceptions::gaps(other, &span(&None, &None)?, params)?.is_empty() {
                return Some(false);
            }
            let factorial = |k: i64| (1..=k).fold(Rat::ONE, |p, j| p * Rat::from(j));
            let mut now = g.clone();
            for j in 0..step as i64 {
                // 0 での j 階の導関数の値は、次数 j の項の係数 × j!
                let want = if j >= low && (j - low) % step as i64 == 0 { Term::Num(head.clone()) } else { Term::zero() };
                if !zero_at(&sub(at_zero(&now)?, want)) {
                    return Some(false);
                }
                now = diff(&now, LETTER).ok()?;
            }
            let rest = low - step as i64;
            let extra = if rest >= 0 { mul(vec![Term::Num(head / factorial(rest)), pow(x, Term::int(rest))]) } else { Term::zero() };
            Some(zero_at(&add(vec![now, neg(mul(vec![Term::Num(s.ratio), g])), neg(extra)])))
        }
        (None, Some((a, b))) => {
            // 分母は次数の定数倍 k(αn+β)
            let k = a.clone() / &s.power.0;
            if num::sign(a) == 0 || *b != s.power.1.clone() * &k || low < 1 {
                return Some(false);
            }
            // 収束する範囲 |ρ||x|^α < 1 の中
            let size = |e: &End| -> Option<(Ordering, Rat, bool)> {
                let (t, shut) = e.as_ref()?;
                let v = mul(vec![Term::Num(s.ratio.clone()), pow(t.clone(), Term::int(step as i64))]);
                let q = v.as_rat()?.clone();
                let one = if num::sign(&q) < 0 { -q.clone() } else { q.clone() };
                Some((one.cmp(&Rat::ONE), q, *shut))
            };
            for e in [lo, hi] {
                let (o, q, shut) = size(e)?;
                match o {
                    Ordering::Less => {}
                    // 端は、項が 1/n の交代級数になるときだけ収束する
                    Ordering::Equal if !shut || num::sign(&q) < 0 => {}
                    _ => return Some(false),
                }
            }
            // 0 から範囲の中まで、g に値があり、微分が同じ
            let wide = |e: &End, up: bool| match e {
                Some((t, shut)) => match order(t, &Term::zero()) {
                    Some(Ordering::Greater) if !up => Some(Some((Term::zero(), true))),
                    Some(Ordering::Less) if up => Some(Some((Term::zero(), true))),
                    Some(_) => Some(Some((t.clone(), *shut))),
                    None => None,
                },
                None => None,
            };
            if !super::exceptions::gaps(other, &span(&wide(lo, false)?, &wide(hi, true)?)?, params)?.is_empty() || !zero_at(&at_zero(&g)?) {
                return Some(false);
            }
            let sum = mul(vec![
                Term::Num(head / k),
                pow(x.clone(), Term::int(low - 1)),
                pow(sub(Term::one(), mul(vec![Term::Num(s.ratio), pow(x, Term::int(step as i64))])), Term::int(-1)),
            ]);
            Some(zero_at(&crate::exact::commands::expand(&sub(diff(&g, LETTER).ok()?, sum.clone()))) || zero_at(&sub(diff(&g, LETTER).ok()?, sum)))
        }
        _ => None,
    }
}
