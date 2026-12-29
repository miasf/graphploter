//! 代数的数がちょうど 0 かを、値の下界で決める（検算 q11）。
//!
//! 有理数・$i$・$\cos r\pi$・$\sin r\pi$・$e^{i\pi r}$（$r\in\mathbb Q$）から、四則と有理数乗・$\lvert\cdot\rvert$・共役で作った数 $\alpha$ は代数的数。
//! $\alpha=\beta/\gamma$（$\beta,\gamma$ は代数的整数）と書き、共役の大きさの上限 $\lvert\beta\rvert\le2^U$・$\lvert\gamma\rvert\le2^V$ と、
//! 次数の上限 $D$ を式の形から出す。$\beta\ne0$ ならノルムは 0 でない整数なので $\lvert\beta\rvert\ge2^{-U(D-1)}$、よって
//! $$\alpha\ne0\ \Rightarrow\ \lvert\alpha\rvert\ge2^{-U(D-1)-V}.$$
//! 誤差の範囲つきの値がこれより小さければ、**ちょうど 0 と証明できる**（$\sqrt[3]{26+15\sqrt3}=2+\sqrt3$・
//! $\cos\frac\pi{24}=\frac12\sqrt{2+\sqrt{2+\sqrt3}}$・$\sqrt{1+i}\,\sqrt{2-3i}=\sqrt{(1+i)(2-3i)}$）。12 桁だけ似た数は、値が 0 を含まないので違うと分かる。
//!
//! 主値の根は、中身がちょうど負の実数のとき（切れ目の上）だけ向きが変わる。その場合も「虚部が 0 か」を同じ方法で決めてから計算する

use super::ball::{self, Ball, Mag};
use super::num::{self, Int, Nat, Rat};
use super::term::{Atom, Term};
use super::values::as_pi_multiple;
use crate::functions::Func;
use dashu::base::Sign;

/// 調べる桁の上限（ビット）。下界がこれより小さい数は、決めない
const BITS: f64 = 24_000.0;

/// 代数的数の作り方
#[derive(Debug, Clone, PartialEq)]
enum Alg {
    Rat(Rat),
    /// $e^{i\pi r}$（$0\le r<2$）
    Root(Rat),
    Add(Vec<Alg>),
    Mul(Vec<Alg>),
    Inv(Box<Alg>),
    /// 主値の $k$ 乗根
    Nth(Box<Alg>, u32),
    Conj(Box<Alg>),
}

fn half() -> Rat {
    Rat::from_parts(Int::ONE, Nat::from(2u8))
}

fn turn(r: &Rat) -> Alg {
    let two = Rat::from(Int::from(2));
    Alg::Root(r.clone() - Rat::from((r.clone() / &two).floor()) * &two)
}

fn real(q: Rat) -> Alg {
    Alg::Rat(q)
}

fn minus(a: Alg) -> Alg {
    Alg::Mul(vec![real(-Rat::ONE), a])
}

/// $\cos r\pi$
fn cosine(r: &Rat) -> Alg {
    Alg::Mul(vec![real(half()), Alg::Add(vec![turn(r), turn(&-r.clone())])])
}

fn sine(r: &Rat) -> Alg {
    cosine(&(half() - r))
}

fn power(b: Alg, q: &Rat) -> Option<Alg> {
    let k = u32::try_from(q.denominator()).ok().filter(|k| *k <= 64)?;
    let m = i64::try_from(q.numerator()).ok().filter(|m| m.unsigned_abs() <= 64)?;
    let b = if k == 1 { b } else { Alg::Nth(Box::new(b), k) };
    let b = if m < 0 { Alg::Inv(Box::new(b)) } else { b };
    Some(if m.unsigned_abs() == 1 { b } else { Alg::Mul(vec![b; m.unsigned_abs() as usize]) })
}

/// $\lvert z\rvert=\sqrt{z\bar z}$。積・逆数・主値の根は $\lvert z^{1/k}\rvert=\lvert z\rvert^{1/k}$ と中へ入れる（根号の数、つまり次数の上限が減る）
fn modulus(z: Alg) -> Alg {
    match z {
        Alg::Rat(q) => Alg::Rat(if num::sign(&q) < 0 { -q } else { q }),
        Alg::Root(_) => Alg::Rat(Rat::ONE),
        Alg::Mul(v) => Alg::Mul(v.into_iter().map(modulus).collect()),
        Alg::Inv(x) => Alg::Inv(Box::new(modulus(*x))),
        Alg::Nth(x, k) => Alg::Nth(Box::new(modulus(*x)), k),
        Alg::Conj(x) => modulus(*x),
        z @ Alg::Add(_) => Alg::Nth(Box::new(Alg::Mul(vec![z.clone(), Alg::Conj(Box::new(z))])), 2),
    }
}

/// $i\pi r$（$r$ は有理数）の $r$
fn half_turns(e: &Term) -> Option<Rat> {
    let Term::Mul(v) = e else { return None };
    let (i, rest): (Vec<&Term>, Vec<&Term>) = v.iter().partition(|t| **t == Term::Atom(Atom::I));
    (i.len() == 1).then(|| super::term::mul(rest.into_iter().cloned().collect())).as_ref().and_then(as_pi_multiple)
}

fn read(t: &Term) -> Option<Alg> {
    let all = |v: &[Term]| v.iter().map(read).collect::<Option<Vec<_>>>();
    match t {
        Term::Num(q) => Some(real(q.clone())),
        Term::Atom(Atom::I) => Some(Alg::Root(half())),
        Term::Add(v) => all(v).map(Alg::Add),
        Term::Mul(v) => all(v).map(Alg::Mul),
        Term::Pow(b, e) if **b == Term::Atom(Atom::E) => half_turns(e).map(|r| turn(&r)),
        Term::Pow(b, e) => power(read(b)?, e.as_rat()?),
        Term::Fn(f, v) => {
            let [u, rest @ ..] = v.as_slice() else { return None };
            match (f, rest) {
                (Func::Sqrt, []) => power(read(u)?, &half()),
                (Func::Cos, []) => as_pi_multiple(u).map(|r| cosine(&r)),
                (Func::Sin, []) => as_pi_multiple(u).map(|r| sine(&r)),
                (Func::Tan, []) => as_pi_multiple(u).map(|r| Alg::Mul(vec![sine(&r), Alg::Inv(Box::new(cosine(&r)))])),
                (Func::Cot, []) => as_pi_multiple(u).map(|r| Alg::Mul(vec![cosine(&r), Alg::Inv(Box::new(sine(&r)))])),
                (Func::Sec, []) => as_pi_multiple(u).map(|r| Alg::Inv(Box::new(cosine(&r)))),
                (Func::Csc, []) => as_pi_multiple(u).map(|r| Alg::Inv(Box::new(sine(&r)))),
                (Func::Conj, []) => Some(Alg::Conj(Box::new(read(u)?))),
                (Func::Re, []) => read(u).map(|z| Alg::Mul(vec![real(half()), Alg::Add(vec![z.clone(), Alg::Conj(Box::new(z))])])),
                (Func::Im, []) => read(u).map(|z| Alg::Mul(vec![real(-half()), Alg::Root(half()), Alg::Add(vec![z.clone(), minus(Alg::Conj(Box::new(z)))])])),
                (Func::Abs, []) => read(u).map(modulus),
                // 奇数乗根は、中身が実数なら実数の根
                (Func::Surd | Func::Cbrt, _) => {
                    let k = if *f == Func::Cbrt { 3 } else { super::term::odd_index(rest.first()?)? };
                    let z = read(u)?;
                    let e = Rat::from_parts(Int::ONE, Nat::from(k as u64));
                    match sign(&z) {
                        Some(-1) => power(minus(z), &e).map(minus),
                        _ => power(z, &e),
                    }
                }
                _ => None,
            }
        }
        _ => None,
    }
}

/// 実数と分かる数の符号
fn sign(z: &Alg) -> Option<i32> {
    let v = settled(z)?;
    if v.contains_zero() {
        return Some(0);
    }
    v.is_real().then(|| if v.re.sign() == Sign::Positive { 1 } else { -1 })
}

/// $\alpha=\beta/\gamma$ の共役の大きさの上限の対数 $(U,V)$（どちらも 0 以上）
fn size(a: &Alg) -> (f64, f64) {
    let bits = |n: Int| num_bits(&n);
    match a {
        Alg::Rat(q) => (bits(q.numerator().clone()), bits(Int::from(q.denominator().clone()))),
        Alg::Root(_) => (0.0, 0.0),
        Alg::Add(v) => {
            // 分母が有理数の項どうしは最小公倍数で通分する。ほかは分母を全部掛ける
            let (mut top, mut low) = (f64::NEG_INFINITY, 0.0);
            for (k, x) in v.iter().map(size).enumerate() {
                let (p, q) = (top + x.1, x.0 + low);
                top = if k == 0 { x.0 } else { p.max(q) + (-(p - q).abs()).exp2().ln_1p() / std::f64::consts::LN_2 };
                low += x.1;
            }
            (top.max(0.0), low)
        }
        Alg::Mul(v) => v.iter().map(size).fold((0.0, 0.0), |s, x| (s.0 + x.0, s.1 + x.1)),
        Alg::Inv(x) => {
            let (u, v) = size(x);
            (v, u)
        }
        // (β/γ)^{1/k} = (βγ^{k−1})^{1/k}/γ
        Alg::Nth(x, k) => {
            let (u, v) = size(x);
            ((u + (*k as f64 - 1.0) * v) / *k as f64, v)
        }
        Alg::Conj(x) => size(x),
    }
}

/// $\log_2\lvert n\rvert$ の切り上げ（0 以上。$2^k$ ならちょうど $k$）
fn num_bits(n: &Int) -> f64 {
    use dashu::base::{Abs, BitTest};
    let n = n.clone().abs();
    if n.is_zero() { 0.0 } else { (n - Int::ONE).bit_len() as f64 }
}

/// 根号の一覧と、1 のべき根の位数の最小公倍数・共役を使うか
fn gather<'a>(a: &'a Alg, roots: &mut Vec<&'a Alg>, order: &mut u64, turned: &mut bool) {
    match a {
        Alg::Rat(_) => {}
        Alg::Root(r) => {
            // e^{iπp/q} は 1 の 2q 乗根（p が偶数なら q 乗根）
            let q = u64::try_from(r.denominator()).unwrap_or(1 << 40);
            let even = (r.numerator().clone() % Int::from(2)).is_zero();
            let n = if even { q } else { 2 * q };
            let g = |mut x: u64, mut y: u64| {
                while y > 0 {
                    (x, y) = (y, x % y);
                }
                x
            };
            *order = (*order / g(*order, n)).saturating_mul(n);
        }
        Alg::Add(v) | Alg::Mul(v) => v.iter().for_each(|x| gather(x, roots, order, turned)),
        Alg::Inv(x) => gather(x, roots, order, turned),
        Alg::Conj(x) => {
            *turned = true;
            gather(x, roots, order, turned);
        }
        Alg::Nth(x, _) => {
            if !roots.contains(&a) {
                gather(x, roots, order, turned);
                roots.push(a);
            }
        }
    }
}

fn totient(n: u64) -> f64 {
    let (mut m, mut out, mut p) = (n, n as f64, 2);
    while p * p <= m && p < 1 << 20 {
        if m % p == 0 {
            out *= 1.0 - 1.0 / p as f64;
            while m % p == 0 {
                m /= p;
            }
        }
        p += 1;
    }
    if m > 1 { out * (1.0 - 1.0 / m as f64) } else { out }
}

/// 0 でないときの大きさの下界 $2^{-k}$ の $k$
fn gap(a: &Alg) -> f64 {
    let (mut roots, mut order, mut turned) = (Vec::new(), 1, false);
    gather(a, &mut roots, &mut order, &mut turned);
    let tower: f64 = roots.iter().map(|r| if let Alg::Nth(_, k) = r { *k as f64 } else { 1.0 }).product();
    // 共役を使う数は、根号とその共役を全部入れた体の中にある
    let degree = if turned { tower * tower } else { tower } * totient(order).round().max(1.0);
    let (u, v) = size(a);
    u * (degree - 1.0) + v
}

/// 値（作業の精度 `p`）。根の切れ目の上かは、ちょうど決める。決まらなければ None
fn value(a: &Alg, p: usize) -> Option<Ball> {
    match a {
        Alg::Rat(q) => Some(Ball::rat(q, p)),
        Alg::Root(r) => {
            let at = super::term::mul(vec![Term::Num(r.clone()), Term::Atom(Atom::Pi)]);
            let part = |f: Func| match super::values::trig_of_pi_multiple(r) {
                Some((c, s, _)) => ball::eval(if f == Func::Cos { &c } else { &s }, p),
                None => ball::eval(&Term::Fn(f, vec![at.clone()]), p),
            };
            let (c, s) = (part(Func::Cos).ok()?, part(Func::Sin).ok()?);
            let rad = c.rad.add(s.rad);
            Some(Ball::new(c.re, s.re, rad, p))
        }
        Alg::Add(v) => v.iter().map(|x| value(x, p)).try_fold(None::<Ball>, |s, x| Some(Some(match s { Some(s) => ball::add(&s, &x?), None => x? })))?,
        Alg::Mul(v) => {
            // 累乗は同じ因子の並び（[`power`]）なので、続けて同じ因子は 1 度だけ計算する
            let mut out: Option<Ball> = None;
            let mut last: Option<(&Alg, Ball)> = None;
            for x in v {
                let now = match last.take() {
                    Some((y, b)) if y == x => b,
                    _ => value(x, p)?,
                };
                out = Some(match out {
                    Some(s) => ball::mul(&s, &now),
                    None => now.clone(),
                });
                last = Some((x, now));
            }
            out
        }
        Alg::Inv(x) => ball::inv(&value(x, p)?).ok(),
        Alg::Conj(x) => value(x, p).map(|z| Ball::new(z.re.clone(), -z.im.clone(), z.rad, p)),
        Alg::Nth(x, k) => {
            let z = value(x, p)?;
            let work = (p as u64 / 64).pow(2);
            super::spend(work);
            if z.contains_zero() {
                return is_zero(x)?.then(|| Ball::rat(&Rat::ZERO, p));
            }
            // 切れ目（負の実数）に掛かるか、実数かもしれない値は、虚部がちょうど 0 かを決める
            let flat = z.is_real() || !z.rad.lt(&ball::mag_of(&z.im).scale(0.5)) && is_zero(&Alg::Add(vec![(**x).clone(), minus(Alg::Conj(x.clone()))]))?;
            let e = Ball::rat(&Rat::from_parts(Int::ONE, Nat::from(*k)), p);
            if !flat {
                // 複素数の ln・exp は sin・cos・atan2 も要り、実数の 10 倍ほど重い（2 万ビットで 1〜2 秒）。始める前に数える
                super::spend(9 * work);
            }
            if super::exhausted() {
                return None;
            }
            if !flat {
                return ball::exp(&ball::mul(&e, &ball::ln(&z).ok()?)).ok();
            }
            let negative = z.re.sign() == Sign::Negative;
            let size = Ball::real(if negative { -z.re.clone() } else { z.re.clone() }, z.rad, p);
            let root = ball::exp(&ball::mul(&e, &ball::ln(&size).ok()?)).ok()?;
            if !negative {
                return Some(root);
            }
            Some(ball::mul(&root, &value(&turn(&Rat::from_parts(Int::ONE, Nat::from(*k))), p)?))
        }
    }
}

/// 0 を含まない値か、0 とちょうど分かった値。決まらなければ None
fn settled(a: &Alg) -> Option<Ball> {
    let need = gap(a);
    let mut p = 128;
    loop {
        let v = value(a, p);
        if let Some(v) = &v {
            if !v.contains_zero() {
                return Some(v.clone());
            }
            if need < BITS && v.abs_upper().lt(&Mag::pow2(-(need.ceil() as i64) - 1)) {
                return Some(Ball::rat(&Rat::ZERO, p));
            }
        }
        // 下界まで届く桁が要る。届かない数は、小さな桁で 0 でないと分かるときだけ
        let most = if need < BITS { need as usize + 512 } else { 1024 };
        if p >= most {
            return None;
        }
        super::spend(1);
        if super::exhausted() {
            return None;
        }
        p = (4 * p).min(most);
    }
}

fn is_zero(a: &Alg) -> Option<bool> {
    settled(a).map(|v| v.contains_zero())
}

/// 代数的数の式がちょうど 0 か。代数的数と読めない・決まらない式は None
pub(crate) fn zero(t: &Term) -> Option<bool> {
    match t {
        Term::Num(q) => Some(q.is_zero()),
        _ if !t.is_number() => None,
        _ => is_zero(&read(t)?),
    }
}

/// 代数的数の式か（値を計算せずに見る）
pub(crate) fn algebraic(t: &Term) -> bool {
    match t {
        Term::Num(_) | Term::Atom(Atom::I) => true,
        Term::Add(v) | Term::Mul(v) => v.iter().all(algebraic),
        Term::Pow(b, e) if **b == Term::Atom(Atom::E) => half_turns(e).is_some(),
        Term::Pow(b, e) => e.as_rat().is_some() && algebraic(b),
        Term::Fn(Func::Sin | Func::Cos | Func::Tan | Func::Cot | Func::Sec | Func::Csc, v) => v.len() == 1 && as_pi_multiple(&v[0]).is_some(),
        Term::Fn(Func::Sqrt | Func::Cbrt | Func::Conj | Func::Re | Func::Im | Func::Abs, v) => v.len() == 1 && algebraic(&v[0]),
        Term::Fn(Func::Surd, v) => v.len() == 2 && algebraic(&v[0]) && super::term::odd_index(&v[1]).is_some(),
        _ => false,
    }
}

/// 実数の代数的数の符号（−1・0・1）。実数でない・決まらない式は None
pub(crate) fn real_sign(t: &Term) -> Option<i32> {
    if let Term::Num(q) = t {
        return Some(num::sign(q));
    }
    let a = read(t)?;
    let v = settled(&a)?;
    if v.contains_zero() {
        return Some(0);
    }
    let flat = v.is_real() || !v.rad.lt(&ball::mag_of(&v.im).scale(0.5)) && is_zero(&Alg::Add(vec![a.clone(), minus(Alg::Conj(Box::new(a)))]))?;
    flat.then(|| if v.re.sign() == Sign::Positive { 1 } else { -1 })
}

#[cfg(test)]
mod tests {
    use super::super::term::{add, mul, neg, pow, sub};
    use super::*;

    fn n(k: i64) -> Term {
        Term::int(k)
    }

    fn root(t: Term, k: u64) -> Term {
        Term::Pow(Box::new(t), Box::new(Term::rat(1, k)))
    }

    /// ∛(26+15√3) = 2+√3 と、中身を 1 だけ変えたもの
    #[test]
    fn nested_cube_roots() {
        let left = |a: i64| root(add(vec![n(a), mul(vec![n(15), root(n(3), 2)])]), 3);
        let right = add(vec![n(2), root(n(3), 2)]);
        assert_eq!(zero(&sub(left(26), right.clone())), Some(true));
        assert_eq!(zero(&sub(left(27), right)), Some(false));
    }

    /// 切れ目の上: √(−4) = 2i。√(−1−i)·√(−1+i) は、積の根の −1 倍でない
    #[test]
    fn roots_on_the_cut() {
        let i = Term::Atom(Atom::I);
        assert_eq!(zero(&sub(root(n(-4), 2), mul(vec![n(2), i.clone()]))), Some(true));
        let (z, w) = (add(vec![n(-1), neg(i.clone())]), add(vec![n(-1), i]));
        let two = Term::Mul(vec![root(z.clone(), 2), root(w.clone(), 2)]);
        let one = root(Term::Mul(vec![z, w]), 2);
        assert_eq!(zero(&sub(two.clone(), one.clone())), Some(true));
        assert_eq!(zero(&add(vec![two, one])), Some(false));
    }

    /// $\lvert(2+i)^{3/4}\rvert=\lvert2+i\rvert^{3/4}$。絶対値を根の中へ入れるので、小さな下界で決まる
    #[test]
    fn modulus_of_roots() {
        let z = add(vec![n(2), Term::Atom(Atom::I)]);
        let size = |t: Term| Term::Fn(Func::Abs, vec![t]);
        let q = |t: Term, k: i64| Term::Pow(Box::new(t), Box::new(Term::rat(k, 4)));
        let gap_of = sub(size(q(z.clone(), 3)), q(size(z.clone()), 3));
        assert!(super::super::with_work_limit(20_000, || zero(&gap_of)).0 == Some(true));
        assert_eq!(zero(&sub(size(q(z.clone(), 3)), q(size(z), 1))), Some(false));
    }

    /// 40 桁まで合う分数との差は、0 でない
    #[test]
    fn close_but_different() {
        let q = Rat::from_parts(Int::from(10).pow(40) + Int::ONE, Nat::from(10u8).pow(40));
        assert_eq!(zero(&sub(root(n(4), 2), mul(vec![n(2), Term::Num(q)]))), Some(false));
        assert_eq!(zero(&pow(Term::Atom(Atom::Pi), n(2))), None);
    }
}
