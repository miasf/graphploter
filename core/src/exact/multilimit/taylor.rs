//! 有理関数でない式の「存在する」の証明: 点のまわりのテイラー展開と、2 乗。
//!
//! 1. $\sin$・$\cos$・$e^{\,\cdot}$・$\ln$・$\sqrt{\ }$ などで書いた、点の近くで解析的な $N$・$D$ を、全次数 [`terms`] までの多項式で書く（係数は有理数。
//!    残りは $O(r^{K+1})$）。$D$ のいちばん低い次数 $d\le K$ の部分 $D_d$ が定値なら $\lvert D\rvert\ge c\,r^d$ なので、$\frac ND$ の極限は、
//!    有理関数のときと同じに低い次数どうしで決まる（$N$ の次数が $d$ より大きければ 0、$N_d=kD_d$ なら $k$）。
//! 2. 原点で 0 になる根号・絶対値（$\sqrt{x^2+y^2}$・$\lvert\mathbf h\rvert$）が掛け算・割り算で入っている式 $g$ は、$g^2$ が 1 の形になる。
//!    $g^2\to0$ なら $g\to0$。$g^2\to L>0$ なら、$g\ge0$ と分かるときだけ $g\to\sqrt L$。
//!
//! 写像の微分の定義 $\lim_{\mathbf h\to\mathbf0}\frac{\lvert F(\mathbf p+\mathbf h)-F(\mathbf p)-A\mathbf h\rvert}{\lvert\mathbf h\rvert}=0$ は、これで証明できる。

use super::{definite, low_part, How, MultiVerdict};
use crate::exact::mpoly::MPoly;
use crate::exact::num::{self, Rat};
use crate::exact::term::{self, Atom, Term};
use crate::exact::{Budget, Stop};
use crate::functions::Func;

thread_local! {
    /// 呼ぶ側が決めた次数（[`polynomial_near`]）
    static ORDER: std::cell::Cell<Option<u32>> = const { std::cell::Cell::new(None) };
}

/// 何次まで書くか
fn terms(n: usize) -> u32 {
    ORDER.with(|o| o.get()).unwrap_or(if n == 2 { 10 } else { 7 })
}

/// 原点の近くの $g$ を `order` 次までの多項式で書いたもの（係数は有理数）と、それが $g$ そのものか（残りが無いか）
pub(crate) fn polynomial_near(g: &Term, names: &[String], order: u32) -> Option<(MPoly, bool)> {
    if let Some(f) = super::to_frac(g, names) {
        if let Some(d) = f.den.as_constant().filter(|d| !d.is_zero()) {
            return Some((f.num.scale(&(Rat::ONE / d)), true));
        }
    }
    let before = ORDER.with(|o| o.replace(Some(order)));
    let p = jet(g, names).and_then(|j| j.plain());
    ORDER.with(|o| o.set(before));
    p.map(|p| (p, false))
}

/// 点の近くで $\frac ND$（`num`・`den` は [`terms`] 次までの多項式で、残りは高い次数）
struct Jet {
    num: MPoly,
    den: MPoly,
}

fn cut(mut p: MPoly) -> MPoly {
    let k = terms(p.n);
    p.t.retain(|e, _| super::total(e) <= k);
    p
}

fn times(a: &MPoly, b: &MPoly) -> Option<MPoly> {
    a.mul(b).ok().map(cut)
}

fn at_zero(p: &MPoly) -> Rat {
    p.t.get(&vec![0; p.n]).cloned().unwrap_or(Rat::ZERO)
}

fn small(n: i64) -> Rat {
    Rat::from(num::Int::from(n))
}

/// $\sum_k c_kx^k$（$x$ の定数項は 0）
fn series(x: &MPoly, c: impl Fn(u32) -> Rat) -> Option<MPoly> {
    let mut acc = MPoly::constant(x.n, c(0));
    let mut power = MPoly::one(x.n);
    for k in 1..=terms(x.n) {
        power = times(&power, x)?;
        if power.is_zero() {
            break;
        }
        acc = acc.add(&power.scale(&c(k))).ok()?;
    }
    Some(acc)
}

impl Jet {
    fn of(p: MPoly) -> Jet {
        Jet { den: MPoly::one(p.n), num: p }
    }

    fn times(&self, o: &Jet) -> Option<Jet> {
        Some(Jet { num: times(&self.num, &o.num)?, den: times(&self.den, &o.den)? })
    }

    fn plus(&self, o: &Jet) -> Option<Jet> {
        if self.den == o.den {
            return Some(Jet { num: self.num.add(&o.num).ok()?, den: self.den.clone() });
        }
        Some(Jet { num: times(&self.num, &o.den)?.add(&times(&o.num, &self.den)?).ok()?, den: times(&self.den, &o.den)? })
    }

    fn power(&self, k: i64) -> Option<Jet> {
        let base = if k < 0 {
            // 打ち切った分子が 0 なら、割れるか分からない
            (!self.num.is_zero()).then(|| Jet { num: self.den.clone(), den: self.num.clone() })?
        } else {
            Jet { num: self.num.clone(), den: self.den.clone() }
        };
        (0..k.unsigned_abs()).try_fold(Jet::of(MPoly::one(self.num.n)), |acc, _| acc.times(&base))
    }

    /// 点で値のある（分母が 0 でない）式の、分母の無い形
    fn plain(&self) -> Option<MPoly> {
        let d0 = at_zero(&self.den);
        if d0.is_zero() {
            return None;
        }
        let e = self.den.scale(&(Rat::ONE / d0.clone())).sub(&MPoly::one(self.den.n)).ok()?;
        let inverse = series(&e, |k| if k % 2 == 0 { Rat::ONE } else { -Rat::ONE })?;
        times(&self.num.scale(&(Rat::ONE / d0)), &inverse)
    }
}

/// $a^{p/q}$（ちょうど有理数になるときだけ。$a>0$）
fn root(a: &Rat, e: &Rat) -> Option<Rat> {
    let q = usize::try_from(e.denominator().clone()).ok().filter(|q| *q <= 12)?;
    let p = num::as_int(&(e.clone() * Rat::from(e.denominator().clone()))).and_then(|p| i64::try_from(&p).ok()).filter(|p| p.abs() <= 24)?;
    let part = |v: num::Int| num::exact_root(&v, q).map(Rat::from);
    let r = part(a.numerator().clone())? / part(a.denominator().clone().into())?;
    Some(r.pow(p as isize))
}

/// 関数のテイラー係数で、点での値が決まる数（0 か 1）のときだけ合成する
fn composed(f: Func, x: &MPoly) -> Option<MPoly> {
    let c0 = at_zero(x);
    if f == Func::Ln {
        let u = (c0 == Rat::ONE).then(|| x.sub(&MPoly::one(x.n)).ok())??;
        return series(&u, |k| if k == 0 { Rat::ZERO } else { small(if k % 2 == 1 { 1 } else { -1 }) / small(i64::from(k)) });
    }
    if !c0.is_zero() {
        return None;
    }
    let inverse = |k: u32| (1..=k).fold(Rat::ONE, |a, j| a / small(i64::from(j)));
    let swing = |k: u32| if k / 2 % 2 == 0 { Rat::ONE } else { -Rat::ONE };
    let odd = |k: u32| k % 2 == 1;
    match f {
        Func::Exp => series(x, inverse),
        Func::Sin => series(x, |k| if odd(k) { swing(k) * inverse(k) } else { Rat::ZERO }),
        Func::Cos => series(x, |k| if odd(k) { Rat::ZERO } else { swing(k) * inverse(k) }),
        Func::Sinh => series(x, |k| if odd(k) { inverse(k) } else { Rat::ZERO }),
        Func::Cosh => series(x, |k| if odd(k) { Rat::ZERO } else { inverse(k) }),
        Func::Atan => series(x, |k| if odd(k) { swing(k) / small(i64::from(k)) } else { Rat::ZERO }),
        Func::Tan => {
            let (s, c) = (composed(Func::Sin, x)?, composed(Func::Cos, x)?);
            Jet { num: s, den: c }.plain()
        }
        Func::Tanh => {
            let (s, c) = (composed(Func::Sinh, x)?, composed(Func::Cosh, x)?);
            Jet { num: s, den: c }.plain()
        }
        _ => None,
    }
}

/// 整数の指数
fn whole(e: &Rat) -> Option<i64> {
    num::as_int(e).and_then(|k| i64::try_from(&k).ok()).filter(|k| k.abs() <= 16)
}

fn jet(t: &Term, names: &[String]) -> Option<Jet> {
    let n = names.len();
    if crate::exact::exhausted() {
        return None;
    }
    let constant = |c: Rat| Jet::of(MPoly::constant(n, c));
    Some(match t {
        Term::Num(q) => constant(q.clone()),
        Term::Sym(s) => Jet::of(MPoly::var(n, names.iter().position(|v| v == s)?)),
        Term::Add(v) => v.iter().try_fold(constant(Rat::ZERO), |acc, a| acc.plus(&jet(a, names)?))?,
        Term::Mul(v) => v.iter().try_fold(constant(Rat::ONE), |acc, a| acc.times(&jet(a, names)?))?,
        Term::Pow(b, e) if **b == Term::Atom(Atom::E) => Jet::of(composed(Func::Exp, &jet(e, names)?.plain()?)?),
        Term::Pow(b, e) => {
            let e = e.as_rat()?;
            if let Some(k) = whole(e) {
                return jet(b, names)?.power(k);
            }
            fractional(&jet(b, names)?.plain()?, e)?
        }
        Term::Fn(Func::Sqrt, v) => fractional(&jet(v.first()?, names)?.plain()?, &(Rat::ONE / small(2)))?,
        Term::Fn(f, v) if v.len() == 1 => Jet::of(composed(*f, &jet(&v[0], names)?.plain()?)?),
        _ => return None,
    })
}

/// 点で正の $x$ の、整数でないべき（二項級数）
fn fractional(x: &MPoly, e: &Rat) -> Option<Jet> {
    let c0 = at_zero(x);
    if num::sign(&c0) <= 0 {
        return None;
    }
    let front = root(&c0, e)?;
    let u = x.scale(&(Rat::ONE / c0)).sub(&MPoly::one(x.n)).ok()?;
    let binomial = |k: u32| (0..k).fold(Rat::ONE, |a, j| a * (e.clone() - small(i64::from(j))) / small(i64::from(j) + 1));
    Some(Jet::of(series(&u, binomial)?.scale(&front)))
}

/// $g^2$（原点で 0 になる根号・絶対値が、掛け算・割り算で入っている式）
fn squared(t: &Term, names: &[String]) -> Option<Jet> {
    let half = |b: &Term, twice: &Rat| jet(b, names)?.power(whole(twice)?);
    match t {
        Term::Mul(v) => v.iter().try_fold(Jet::of(MPoly::one(names.len())), |acc, a| acc.times(&squared(a, names)?)),
        Term::Pow(b, e) if e.as_rat().is_some_and(|e| whole(&(e.clone() * small(2))).is_some()) => {
            let twice = e.as_rat()?.clone() * small(2);
            match b.as_ref() {
                // |u|^k の 2 乗は u^{2k}
                Term::Fn(Func::Abs, v) => half(v.first()?, &twice),
                Term::Fn(Func::Sqrt, v) => half(v.first()?, e.as_rat()?),
                b => half(b, &twice),
            }
        }
        Term::Fn(Func::Abs, v) => jet(v.first()?, names)?.power(2),
        Term::Fn(Func::Sqrt, v) => jet(v.first()?, names),
        t => jet(t, names)?.power(2),
    }
}

/// 値があれば 0 以上と、式の形から分かるか
fn not_negative(t: &Term) -> bool {
    match t {
        Term::Num(q) => num::sign(q) >= 0,
        Term::Mul(v) => v.iter().all(not_negative),
        Term::Fn(Func::Abs | Func::Sqrt, _) => true,
        Term::Pow(b, e) => **b == Term::Atom(Atom::E) || not_negative(b) || e.as_rat().is_some_and(|e| whole(e).is_none_or(|k| k % 2 == 0)),
        _ => false,
    }
}

enum Seen {
    Value(Rat),
    Infinite(i32),
}

/// 低い次数どうしを比べる
fn compared(j: &Jet, budget: &Budget) -> Result<Option<Seen>, Stop> {
    // 打ち切った分母が 0 なら、次数が分からない
    let Some((d, dd)) = low_part(&j.den) else { return Ok(None) };
    let Some(sd) = definite(&dd, d, budget)? else { return Ok(None) };
    let Some((k, nk)) = low_part(&j.num) else { return Ok(Some(Seen::Value(Rat::ZERO))) };
    if k > d {
        return Ok(Some(Seen::Value(Rat::ZERO)));
    }
    if k < d {
        return Ok(definite(&nk, k, budget)?.map(|s| Seen::Infinite(s * sd)));
    }
    let Some((e, v)) = dd.t.iter().next() else { return Ok(None) };
    let c = nk.t.get(e).cloned().unwrap_or(Rat::ZERO) / v.clone();
    Ok(nk.sub(&dd.scale(&c)).is_ok_and(|r| r.is_zero()).then_some(Seen::Value(c)))
}

/// 点を原点に移した式 `g` の極限（示せなければ None）
pub(super) fn verdict(g: &Term, names: &[String], budget: &Budget) -> Result<Option<MultiVerdict>, Stop> {
    let exists = |value: Term| Some(MultiVerdict::Exists { value, how: How::Degree });
    if let Some(j) = jet(g, names) {
        return Ok(match compared(&j, budget)? {
            Some(Seen::Value(c)) => exists(Term::Num(c)),
            Some(Seen::Infinite(s)) => Some(MultiVerdict::Diverges(s)),
            None => None,
        });
    }
    let Some(j) = squared(g, names) else { return Ok(None) };
    Ok(match compared(&j, budget)? {
        Some(Seen::Value(c)) if c.is_zero() => exists(Term::zero()),
        Some(Seen::Value(c)) if num::sign(&c) > 0 && not_negative(g) => exists(term::pow(Term::Num(c), Term::rat(1, 2))),
        Some(Seen::Infinite(1)) if not_negative(g) => Some(MultiVerdict::Diverges(1)),
        _ => None,
    })
}
