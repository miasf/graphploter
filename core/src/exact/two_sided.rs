//! 全部の整数の上の和 $\sum_{k\in\mathbb Z}R(k)$（$R$ は $k$ の有理式。係数に文字があってよい）を、留数で閉じた形にする。
//!
//! $\pi\cot\pi w$ は整数 $k$ で留数 1 の極を持つので、大きい輪の上の積分が 0 に近づくとき
//! $\sum_{k\in\mathbb Z}R(k)=-\sum_p\operatorname{Res}_{w=p}\pi\cot(\pi w)R(w)$（$p$ は $R$ の極。整数でないとする）。
//! $(-1)^k$ が付いていれば、$\pi\cot\pi w$ を $\frac{\pi}{\sin\pi w}$ に替える。
//!
//! - 分母の次数が分子より 2 以上大きければ、和は絶対収束する。$(-1)^k$ のあるものは 1 以上で収束する
//! - ちょうど 1 大きいもの（$\sum\frac1{z-k}$）は、対称に足した極限 $\lim_N\sum_{\lvert k\rvert\le N}$ だけが値を持つ（[`Closed::symmetric`]）

use super::infinite_sum::has;
use super::num::{self, Int, Rat};
use super::term::{add, call, div, mul, neg, pow, sub, Atom, Term};
use crate::functions::Func;

/// 閉じた形
pub(crate) struct Closed {
    pub value: Term,
    /// 対称に足したときだけ値を持つか
    pub symmetric: bool,
}

/// 極の位数・分子の次数の上限
const MAX_ORDER: usize = 8;

/// 多項式 `p` の `k` についての次数と係数（低い順）。多項式でなければ None
fn coefficients(p: &Term, k: &str) -> Option<Vec<Term>> {
    let mut out = Vec::new();
    let mut now = p.clone();
    let mut factorial = 1i64;
    for n in 0..=MAX_ORDER {
        out.push(mul(vec![super::diff::subst_checked(&now, k, &Term::zero()).ok()?, Term::rat(1, factorial as u64)]));
        now = super::diff::diff(&now, k).ok()?;
        if now.is_zero() {
            return Some(out);
        }
        factorial *= n as i64 + 1;
        if !has(&now, k) {
            out.push(mul(vec![now, Term::rat(1, factorial as u64)]));
            return Some(out);
        }
    }
    None
}

/// 式の平方根（$z^2$ なら z。符号はどちらでもよい所で使う）
fn root(t: &Term) -> Term {
    let half = |t: &Term| match t {
        Term::Pow(b, e) => match e.as_rat().and_then(num::as_int).and_then(|e| i64::try_from(&e).ok()).filter(|e| e % 2 == 0) {
            Some(e) => pow((**b).clone(), Term::int(e / 2)),
            None => pow(t.clone(), Term::rat(1, 2)),
        },
        t => pow(t.clone(), Term::rat(1, 2)),
    };
    match t {
        Term::Mul(v) => mul(v.iter().map(half).collect()),
        t => half(t),
    }
}

/// 数が整数か（整数の極は、和の項に値の無い番号があるということ）
fn integer(t: &Term) -> bool {
    t.as_rat().is_some_and(|r| num::as_int(r).is_some())
}

/// 2 つの極が違うか。数なら値で、文字が入れば式の形で
fn apart(p: &Term, q: &Term) -> Option<bool> {
    let d = sub(p.clone(), q.clone());
    if d.is_zero() {
        return Some(false);
    }
    if d.is_number() {
        let (re, im) = super::ball::value(&d, 64).ok()?.to_f64();
        return (re.hypot(im) > 1e-12).then_some(true);
    }
    // 開いて 0 になる差を、違う極にしない
    let v = super::commands::expand(&d);
    Some(!v.is_zero())
}

/// $i$ を掛けた角の三角関数を、双曲線関数に: $\cot iy=-i\coth y$・$\sin iy=i\sinh y$・$\cos iy=\cosh y$（$\sum\frac1{k^2+1}=\pi\coth\pi$）
fn real_form(t: &Term) -> Term {
    let all = |v: &[Term]| v.iter().map(real_form).collect::<Vec<_>>();
    match t {
        Term::Add(v) => add(all(v)),
        Term::Mul(v) => mul(all(v)),
        Term::Pow(b, e) => pow(real_form(b), (**e).clone()),
        Term::Fn(f @ (Func::Sin | Func::Cos | Func::Cot), v) => {
            let factors = match &v[0] {
                Term::Mul(w) => w.clone(),
                a => vec![a.clone()],
            };
            let Some(at) = factors.iter().position(|a| *a == Term::Atom(Atom::I)) else { return t.clone() };
            let mut rest = factors;
            rest.remove(at);
            // 負の角は、符号を外へ
            let minus = rest.iter().any(|a| a.as_rat().is_some_and(|r| num::sign(r) < 0));
            let y = if minus { neg(mul(rest)) } else { mul(rest) };
            let sign = Term::int(if minus && *f != Func::Cos { -1 } else { 1 });
            let i = Term::Atom(Atom::I);
            match f {
                Func::Sin => mul(vec![sign, i, call(Func::Sinh, vec![y])]),
                Func::Cos => call(Func::Cosh, vec![y]),
                _ => mul(vec![neg(sign), i, call(Func::Cosh, vec![y.clone()]), pow(call(Func::Sinh, vec![y]), Term::int(-1))]),
            }
        }
        t => t.clone(),
    }
}

/// $\sum_{k\in\mathbb Z}t$ の閉じた形。$k$ の有理式（と $(-1)^k$ の積）でない・収束しない・極が整数なら None
pub(crate) fn closed(t: &Term, k: &str) -> Option<Closed> {
    if !has(t, k) {
        return None;
    }
    let factors = match t {
        Term::Mul(v) => v.clone(),
        t => vec![t.clone()],
    };
    let mut front = Vec::new();
    let mut top = Vec::new();
    let mut poles: Vec<(Term, usize)> = Vec::new();
    let mut alternating = false;
    let mut below = 0i64;
    for f in factors {
        if !has(&f, k) {
            front.push(f);
            continue;
        }
        if let Term::Pow(b, e) = &f {
            // (−1)^(k + c)
            if b.as_rat().is_some_and(|b| *b == -Rat::ONE) {
                let c = coefficients(e, k)?;
                let [c0, c1] = c.as_slice() else { return None };
                let whole = |t: &Term| t.as_rat().and_then(num::as_int).and_then(|v| i64::try_from(&v).ok());
                if whole(c1)?.rem_euclid(2) == 1 {
                    alternating = !alternating;
                }
                if whole(c0)?.rem_euclid(2) == 1 {
                    front.push(Term::int(-1));
                }
                continue;
            }
            if has(e, k) {
                return None;
            }
            let n = e.as_rat().and_then(num::as_int).and_then(|v| i64::try_from(&v).ok())?;
            if n < 0 {
                let c = coefficients(b, k)?;
                let n = usize::try_from(-n).ok().filter(|n| *n <= MAX_ORDER)?;
                below += (n * (c.len() - 1)) as i64;
                front.push(pow(c.last()?.clone(), Term::int(-(n as i64))));
                let found = match c.as_slice() {
                    [b, a] => vec![neg(div(b.clone(), a.clone()))],
                    [c, b, a] => {
                        let twice = mul(vec![Term::int(2), a.clone()]);
                        let square = super::commands::expand(&sub(pow(b.clone(), Term::int(2)), mul(vec![Term::int(4), a.clone(), c.clone()])));
                        if square.is_zero() {
                            let p = neg(div(b.clone(), twice));
                            vec![p.clone(), p]
                        } else {
                            let s = root(&square);
                            vec![div(sub(s.clone(), b.clone()), twice.clone()), neg(div(add(vec![s, b.clone()]), twice))]
                        }
                    }
                    _ => return None,
                };
                for p in found {
                    let mut place = None;
                    for (j, (q, _)) in poles.iter().enumerate() {
                        if !apart(&p, q)? {
                            place = Some(j);
                        }
                    }
                    match place {
                        Some(j) => poles[j].1 += n,
                        None => poles.push((p, n)),
                    }
                }
                continue;
            }
        }
        below -= coefficients(&f, k)?.len() as i64 - 1;
        top.push(f);
    }
    let symmetric = !alternating && below == 1;
    if poles.is_empty() || below < 1 || poles.iter().any(|(p, n)| integer(p) || *n > MAX_ORDER) {
        return None;
    }
    let pi = || Term::Atom(Atom::Pi);
    let angle = mul(vec![pi(), Term::Sym(k.into())]);
    let kernel = mul(vec![pi(), if alternating { pow(call(Func::Sin, vec![angle]), Term::int(-1)) } else { call(Func::Cot, vec![angle]) }]);
    let mut parts = Vec::new();
    for (j, (p, n)) in poles.iter().enumerate() {
        let mut g = vec![kernel.clone()];
        g.extend(top.iter().cloned());
        g.extend(poles.iter().enumerate().filter(|(i, _)| *i != j).map(|(_, (q, m))| pow(sub(Term::Sym(k.into()), q.clone()), Term::int(-(*m as i64)))));
        let mut g = mul(g);
        let mut factorial = Int::ONE;
        for i in 1..*n {
            g = super::diff::diff(&g, k).ok()?;
            factorial *= Int::from(i as i64);
        }
        let at = super::diff::subst_checked(&g, k, p).ok()?;
        parts.push(mul(vec![Term::Num(Rat::ONE / Rat::from(factorial)), at]));
    }
    front.push(neg(add(parts)));
    let value = real_form(&mul(front));
    (!super::exhausted() && !value.has_division_by_zero()).then_some(Closed { value, symmetric })
}
