//! 1 のべき根の有理数倍の和 $\sum_k c_ke^{2\pi ir_k}$（$c_k,r_k\in\mathbb Q$）の、近似を使わない計算（検算 qa9）。
//!
//! $e^{\frac{2\pi ik}n}$・$\cos\frac{2\pi}7$・$\sin\frac\pi5$・$i$・有理数と、その和・差・積・整数のべきを読む（比べるときは、割り算と $\tan$ も、分母を払って）。
//! 角の分母の最小公倍数を $N$ とすると、値は $P(\zeta_N)$（$P\in\mathbb Q[x]$）で、$P(\zeta_N)=0$ となるのは、円分多項式 $\Phi_N$ が $P$ を割り切るときだけ。
//! だから、割った余りで「0 か」「有理数か」がちょうど決まる:
//! $\cos\frac{2\pi}7+\cos\frac{4\pi}7+\cos\frac{6\pi}7=-\frac12$・$\sum_{\gcd(k,15)=1}e^{\frac{2\pi ik}{15}}=1$・$\prod_{k=1}^6(1-e^{\frac{2\pi ik}7})=7$。
//!
//! ほかの数（$\sqrt[3]2$・$e^{1/2}$・小数）が 1 つでもあれば None（何も言わない）

use fieldnum::trees::CollectTree as _;
use std::collections::BTreeMap;

use crate::functions::Func;
use crate::parser::{BinOp, Constant, Expr};
use crate::rings::numbers::Q;

/// 円分多項式の番号 N の目安（余りの計算は N² に比例する）
const ORDER: i128 = 3000;
/// 項の数の目安
const TERMS: usize = 3000;

/// 角（1 回転を 1 とした分数。0 以上 1 未満）→ 係数
type Sum = BTreeMap<(i128, i128), Q>;

fn whole(v: f64) -> Option<Q> {
    (v.fract() == 0.0 && v.abs() < 9e15).then_some(Q(v as i128, 1))
}

/// 1 回転を 1 とした角を、0 以上 1 未満に
fn turned(q: Q) -> (i128, i128) {
    (q.0.rem_euclid(q.1), q.1)
}

fn put(s: &mut Sum, at: Q, c: Q) -> Option<()> {
    let k = turned(at);
    let v = s.get(&k).copied().unwrap_or(Q::ZERO).add(c)?;
    if v.0 == 0 { s.remove(&k) } else { s.insert(k, v) };
    (s.len() <= TERMS).then_some(())
}

fn one(at: Q, c: Q) -> Sum {
    if c.0 == 0 { Sum::new() } else { Sum::from([(turned(at), c)]) }
}

fn plus(a: &Sum, b: &Sum, sign: i128) -> Option<Sum> {
    let mut out = a.clone();
    for ((n, d), c) in b {
        put(&mut out, Q(*n, *d), c.mul(Q(sign, 1))?)?;
    }
    Some(out)
}

fn times(a: &Sum, b: &Sum) -> Option<Sum> {
    let mut out = Sum::new();
    for ((n, d), c) in a {
        for ((m, e), k) in b {
            put(&mut out, Q(*n, *d).add(Q(*m, *e))?, c.mul(*k)?)?;
        }
    }
    Some(out)
}

/// 1 つの項の逆数
fn inverse(a: &Sum) -> Option<Sum> {
    let mut v = a.iter();
    let (Some(((n, d), c)), None) = (v.next(), v.next()) else { return None };
    Some(one(Q(-n, *d), c.inv()?))
}

/// 複素共役
fn mirrored(z: &Sum) -> Sum {
    z.iter().map(|((n, d), c)| (turned(Q(-n, *d)), *c)).collect_tree()
}

/// 有理数の平方根（負の数は $i\sqrt{\lvert q\rvert}$）。奇素数 p は、ガウスの和 $\sum_k\left(\frac kp\right)\zeta_p^k=\sqrt p$（$p\equiv1$）・$i\sqrt p$（$p\equiv3\pmod4$）から。
/// $\sqrt2=\zeta_8+\zeta_8^{-1}$
fn root(q: Q) -> Option<Sum> {
    // √(a/b) = √(ab)/b
    let mut n = q.0.checked_mul(q.1)?.abs();
    let mut out = one(if q.0 < 0 { Q(1, 4) } else { Q::ZERO }, Q(1, q.1));
    // 平方因子を除いた残りが大きい数は、角の分母が大きすぎる
    let mut p = 2;
    while n > 1 {
        if p > ORDER {
            return None;
        }
        let mut k = 0;
        while n % p == 0 {
            n /= p;
            k += 1;
        }
        if k > 0 {
            out = times(&out, &one(Q::ZERO, Q(p.checked_pow(k / 2)?, 1)))?;
        }
        if k % 2 == 1 {
            let g = if p == 2 {
                plus(&one(Q(1, 8), Q::ONE), &one(Q(7, 8), Q::ONE), 1)?
            } else {
                let turn = if p % 4 == 3 { Q(-1, 4) } else { Q::ZERO };
                let squares: std::collections::BTreeSet<i128> = (1..p).map(|x| x * x % p).collect();
                (1..p).try_fold(Sum::new(), |s, k| plus(&s, &one(Q::new(k, p).add(turn)?, Q(if squares.contains(&k) { 1 } else { -1 }, 1)), 1))?
            };
            out = times(&out, &g)?;
        }
        p += 1;
    }
    Some(out)
}

/// 指数・角の式 $a+b\pi+ci+d\pi i$ の係数
fn angle(e: &Expr) -> Option<[Q; 4]> {
    let zero = [Q::ZERO; 4];
    let each = |a: [Q; 4], f: &dyn Fn(Q, usize) -> Option<Q>| {
        let v = a.iter().enumerate().map(|(k, q)| f(*q, k)).collect::<Option<Vec<_>>>()?;
        Some([v[0], v[1], v[2], v[3]])
    };
    let only = |k: usize| {
        let mut v = zero;
        v[k] = Q::ONE;
        v
    };
    Some(match e {
        Expr::Num(v) => [whole(*v)?, Q::ZERO, Q::ZERO, Q::ZERO],
        Expr::Const(Constant::Pi) => only(1),
        Expr::Const(Constant::I) => only(2),
        Expr::Neg(a) => each(angle(a)?, &|q, _| Some(q.neg()))?,
        Expr::Bin(BinOp::Add, a, b) => {
            let b = angle(b)?;
            each(angle(a)?, &|q, k| q.add(b[k]))?
        }
        Expr::Bin(BinOp::Sub, a, b) => {
            let b = angle(b)?;
            each(angle(a)?, &|q, k| q.add(b[k].neg()))?
        }
        Expr::Bin(BinOp::Mul, a, b) => {
            let (a, b) = (angle(a)?, angle(b)?);
            let mut out = zero;
            for (j, p) in a.iter().enumerate().filter(|x| x.1 .0 != 0) {
                for (k, q) in b.iter().enumerate().filter(|x| x.1 .0 != 0) {
                    // π² は角にならない。i² = −1
                    if j & k & 1 == 1 {
                        return None;
                    }
                    let c = p.mul(*q)?;
                    out[(j ^ k) & 3] = out[(j ^ k) & 3].add(if j & k & 2 == 2 { c.neg() } else { c })?;
                }
            }
            out
        }
        Expr::Bin(BinOp::Div, a, b) => {
            let b = angle(b)?;
            if b[1..].iter().any(|q| q.0 != 0) {
                return None;
            }
            let c = b[0].inv()?;
            each(angle(a)?, &|q, _| q.mul(c))?
        }
        Expr::Bin(BinOp::Pow, a, k) => {
            let (a, k) = (angle(a)?, angle(k)?);
            let plain = |v: &[Q; 4]| v[1..].iter().all(|q| q.0 == 0);
            if !plain(&a) || !plain(&k) || k[0].1 != 1 || !(0..=60).contains(&k[0].0) {
                return None;
            }
            let v = (0..k[0].0).try_fold(Q::ONE, |s, _| s.mul(a[0]))?;
            [v, Q::ZERO, Q::ZERO, Q::ZERO]
        }
        _ => return None,
    })
}

/// 角 $\pi r$ なら、1 回転を 1 とした $r/2$
fn turns(e: &Expr) -> Option<Q> {
    let v = angle(e)?;
    (v[0].0 == 0 && v[2].0 == 0 && v[3].0 == 0).then(|| v[1].mul(Q(1, 2))).flatten()
}

/// $e^{\pi ir}$
fn power_of_e(e: &Expr) -> Option<Sum> {
    let v = angle(e)?;
    (v[..3].iter().all(|q| q.0 == 0)).then(|| v[3].mul(Q(1, 2))).flatten().map(|r| one(r, Q::ONE))
}

fn read(e: &Expr) -> Option<Sum> {
    Some(match e {
        Expr::Num(v) => one(Q::ZERO, whole(*v)?),
        Expr::Const(Constant::I) => one(Q(1, 4), Q::ONE),
        Expr::Neg(a) => plus(&Sum::new(), &read(a)?, -1)?,
        Expr::Bin(BinOp::Add, a, b) => plus(&read(a)?, &read(b)?, 1)?,
        Expr::Bin(BinOp::Sub, a, b) => plus(&read(a)?, &read(b)?, -1)?,
        Expr::Bin(BinOp::Mul, a, b) => times(&read(a)?, &read(b)?)?,
        Expr::Bin(BinOp::Div, a, b) => times(&read(a)?, &inverse(&read(b)?)?)?,
        Expr::Bin(BinOp::Pow, a, k) if matches!(**a, Expr::Const(Constant::E)) => power_of_e(k)?,
        Expr::Bin(BinOp::Pow, a, k) => {
            let k = angle(k).filter(|v| v[0].1 == 1 && v[1..].iter().all(|q| q.0 == 0))?[0].0;
            let (a, k) = match &**a {
                Expr::Call(Func::Abs, z) if z.len() == 1 && k % 2 == 0 => {
                    let z = read(&z[0])?;
                    (times(&z, &mirrored(&z))?, k / 2)
                }
                a => (read(a)?, k),
            };
            let base = if k < 0 { inverse(&a)? } else { a };
            if k.abs() > 200 {
                return None;
            }
            (0..k.abs()).try_fold(one(Q::ZERO, Q::ONE), |s, _| times(&s, &base))?
        }
        Expr::Call(Func::Exp, a) if a.len() == 1 => power_of_e(&a[0])?,
        // |z|² = z z̄
        Expr::Call(f @ (Func::Conj | Func::Re | Func::Im), a) if a.len() == 1 => {
            let z = read(&a[0])?;
            let bar: Sum = mirrored(&z);
            match f {
                Func::Conj => bar,
                Func::Re => times(&plus(&z, &bar, 1)?, &one(Q::ZERO, Q(1, 2)))?,
                _ => times(&plus(&z, &bar, -1)?, &one(Q(-1, 4), Q(1, 2)))?,
            }
        }
        Expr::Call(Func::Sqrt, a) if a.len() == 1 => {
            let z = read(&a[0])?;
            // 有理数の平方根だけ
            let c = match z.iter().next() {
                None => return Some(Sum::new()),
                Some(((0, 1), c)) if z.len() == 1 => *c,
                _ => return None,
            };
            root(c)?
        }
        Expr::Call(Func::LegendreSymbol, a) if a.len() == 2 => {
            let n = |e: &Expr| angle(e).filter(|v| v[0].1 == 1 && v[1..].iter().all(|q| q.0 == 0)).map(|v| num_complex::Complex64::new(v[0].0 as f64, 0.0));
            let v = Func::LegendreSymbol.call(&[n(&a[0])?, n(&a[1])?]);
            one(Q::ZERO, whole(v.re)?)
        }
        Expr::Call(Func::Cos, a) if a.len() == 1 => {
            let r = turns(&a[0])?;
            plus(&one(r, Q(1, 2)), &one(r.neg(), Q(1, 2)), 1)?
        }
        // (z − z̄)/2i
        Expr::Call(Func::Sin, a) if a.len() == 1 => {
            let r = turns(&a[0])?;
            let quarter = Q(-1, 4);
            plus(&one(r.add(quarter)?, Q(1, 2)), &one(r.neg().add(quarter)?, Q(1, 2)), -1)?
        }
        _ => return None,
    })
}

/// 円分多項式 $\Phi_N$ で割った余り（低い次数から）
fn reduced(s: &Sum) -> Option<Vec<Q>> {
    let n = s.keys().try_fold(1i128, |l, (_, d)| {
        let l = l / crate::rings::numbers::gcd(l, *d) * d;
        (l <= ORDER).then_some(l)
    })?;
    let mut p = vec![Q::ZERO; n as usize];
    s.iter().for_each(|((a, d), c)| p[(a * (n / d)) as usize] = *c);
    let phi = crate::textbook::number_theory::cyclotomic(n as usize)?;
    let d = phi.len() - 1;
    for k in (d..p.len()).rev() {
        let c = p[k];
        if c.0 == 0 {
            continue;
        }
        for (j, a) in phi.iter().enumerate().filter(|x| *x.1 != 0) {
            p[k - d + j] = p[k - d + j].add(c.mul(Q(-a, 1))?)?;
        }
    }
    p.truncate(d);
    Some(p)
}

/// 式に 1 のべき根（有理数だけでない角）が入っているか
fn spoken(e: &Expr) -> bool {
    let found = std::cell::Cell::new(false);
    e.rewrite(&|x| {
        found.set(found.get() || matches!(x, Expr::Call(Func::Cos | Func::Sin | Func::Tan | Func::Exp, _)) || matches!(x, Expr::Bin(BinOp::Pow, a, _) if matches!(**a, Expr::Const(Constant::E))));
        None
    });
    found.get()
}

/// 1 のべき根の和の 2 つの式が等しいか。ほかの数があれば None
pub(crate) fn equal(a: &Expr, b: &Expr) -> Option<bool> {
    if !(spoken(a) || spoken(b)) {
        return None;
    }
    let ((p, q), (r, s)) = (fraction(a)?, fraction(b)?);
    let zero = |s: &Sum| Some(reduced(s)?.iter().all(|c| c.0 == 0));
    if zero(&q)? || zero(&s)? {
        return None;
    }
    zero(&plus(&times(&p, &s)?, &times(&r, &q)?, -1)?)
}

/// 分子と分母（$\tan\frac\pi7$・$\frac1{1-\zeta}$ のように、1 つの項でない数で割る式）。分母が 0 でないかは、使う側で確かめる
fn fraction(e: &Expr) -> Option<(Sum, Sum)> {
    let unit = || one(Q::ZERO, Q::ONE);
    if let Some(s) = read(e) {
        return Some((s, unit()));
    }
    Some(match e {
        Expr::Neg(a) => {
            let (p, q) = fraction(a)?;
            (plus(&Sum::new(), &p, -1)?, q)
        }
        Expr::Bin(op, a, b) if *op != BinOp::Pow => {
            let ((p, q), (r, s)) = (fraction(a)?, fraction(b)?);
            match op {
                BinOp::Mul => (times(&p, &r)?, times(&q, &s)?),
                BinOp::Div => (times(&p, &s)?, times(&q, &r)?),
                _ => (plus(&times(&p, &s)?, &times(&r, &q)?, if *op == BinOp::Add { 1 } else { -1 })?, times(&q, &s)?),
            }
        }
        Expr::Bin(BinOp::Pow, a, k) => {
            let k = angle(k).filter(|v| v[0].1 == 1 && v[1..].iter().all(|q| q.0 == 0) && v[0].0.abs() <= 60)?[0].0;
            let (p, q) = fraction(a)?;
            let (p, q) = if k < 0 { (q, p) } else { (p, q) };
            let raised = |s: &Sum| (0..k.abs()).try_fold(unit(), |t, _| times(&t, s));
            (raised(&p)?, raised(&q)?)
        }
        Expr::Call(Func::Tan, a) if a.len() == 1 => {
            let of = |f: Func| read(&Expr::Call(f, a.clone()));
            (of(Func::Sin)?, of(Func::Cos)?)
        }
        _ => return None,
    })
}

/// 1 のべき根の和が有理数なら、その分子と分母
pub(crate) fn rational(e: &Expr) -> Option<(i128, i128)> {
    if !spoken(e) {
        return None;
    }
    let v = reduced(&read(e)?)?;
    v.iter().skip(1).all(|c| c.0 == 0).then(|| v.first().map_or((0, 1), |c| (c.0, c.1)))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parsed(t: &str) -> Expr {
        crate::parser::parse(t).unwrap()
    }

    #[test]
    fn sums_that_are_rational() {
        // μ(7) = −1、Σcos = −1/2、cos20°cos40°cos80° = 1/8、sin² + cos² = 1
        for (t, q) in [
            ("e^(2pi*i/7)+e^(4pi*i/7)+e^(6pi*i/7)+e^(8pi*i/7)+e^(10pi*i/7)+e^(12pi*i/7)", (-1, 1)),
            ("cos(2pi/7)+cos(4pi/7)+cos(6pi/7)", (-1, 2)),
            ("cos(pi/9)*cos(2pi/9)*cos(4pi/9)", (1, 8)),
            ("sin(pi/5)^(2)+cos(pi/5)^(2)", (1, 1)),
            ("sin(pi/7)*sin(2pi/7)*sin(3pi/7)*sin(4pi/7)*sin(5pi/7)*sin(6pi/7)", (7, 64)),
            ("(1-e^(2pi*i/3))*(1-e^(4pi*i/3))", (3, 1)),
            ("i^(2)+cos(pi)", (-2, 1)),
        ] {
            assert_eq!(rational(&parsed(t)), Some(q), "{t}");
        }
    }

    #[test]
    fn sums_that_are_not() {
        for t in ["cos(2pi/7)", "cos(2pi/7)+cos(4pi/7)", "e^(2pi*i/5)", "sin(pi/7)", "cos(1)", "sqrt(2)*cos(pi/5)", "e^(1/2)", "3"] {
            assert_eq!(rational(&parsed(t)), None, "{t}");
        }
    }

    #[test]
    fn equalities() {
        for (a, b, t) in [
            ("cos(2pi/5)-cos(pi/5)", "-1/2", true),
            ("cos(2pi/5)+cos(pi/5)", "1/2", false),
            ("sin(pi/18)*sin(5pi/18)*sin(7pi/18)", "1/8", true),
            ("2*cos(2pi/9)", "e^(2pi*i/9)+e^(16pi*i/9)", true),
            ("cos(pi/7)", "-cos(6pi/7)", true),
            ("cos(pi/7)", "cos(6pi/7)", false),
        ] {
            assert_eq!(equal(&parsed(a), &parsed(b)), Some(t), "{a} = {b}");
        }
        // ガウスの和 |Σe^{2πik²/7}|² = 7、Re(ζ₅ + ζ₅⁴) = 2cos(2π/5)
        let gauss = (0..7).map(|k| format!("e^(2pi*i*{}/7)", k * k)).collect::<Vec<_>>().join("+");
        assert_eq!(equal(&parsed(&format!("abs({gauss})^(2)")), &parsed("7")), Some(true));
        assert_eq!(equal(&parsed(&format!("abs({gauss})^(2)")), &parsed("6")), Some(false));
        assert_eq!(equal(&parsed("conj(e^(2pi*i/5))"), &parsed("e^(8pi*i/5)")), Some(true));
        for (a, b, t) in [
            ("2*cos(pi/4)", "sqrt(2)", true),
            ("cos(pi/5)", "(1+sqrt(5))/4", true),
            ("cos(pi/5)", "(1-sqrt(5))/4", false),
            ("cos(pi/12)", "(sqrt(6)+sqrt(2))/4", true),
            ("sin(pi/7)*sin(2pi/7)*sin(3pi/7)", "sqrt(7)/8", true),
            ("e^(2pi*i/3)", "(-1+sqrt(-3))/2", true),
            ("4*sin(pi/3)^(2)", "sqrt(9)", true),
            ("cos(pi/6)", "sqrt(3/4)", true),
            ("tan(pi/7)*tan(2pi/7)*tan(3pi/7)", "sqrt(7)", true),
            ("tan(pi/7)*tan(2pi/7)*tan(3pi/7)", "sqrt(8)", false),
            ("1/cos(2pi/7)+1/cos(4pi/7)+1/cos(6pi/7)", "-4", true),
            ("tan(3pi/11)+4*sin(2pi/11)", "sqrt(11)", true),
        ] {
            assert_eq!(equal(&parsed(a), &parsed(b)), Some(t), "{a} = {b}");
        }
        assert_eq!(equal(&parsed("1"), &parsed("1")), None);
    }
}
