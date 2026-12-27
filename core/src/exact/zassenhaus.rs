//! 整数の係数の 1 変数の多項式の因数分解（Zassenhaus）と有理数の根。係数を素因数分解しないので、係数が何百桁でも桁数の多項式の時間で終わる。
//!
//! 1. 素数 $p$ を選び（最高次の係数を割らず、$\bmod p$ でも重根が無い）、$\bmod p$ で既約な因数に分ける。いくつかの $p$ で、
//!    因数の次数の和として現れうる次数を比べ、共通のものが $0$ と $n$ だけなら既約（持ち上げずに終わる）
//! 2. 因数の係数の限界（Mignotte: $2^n\lVert f\rVert_2$）の 2 倍を超える $p^k$ まで、ヘンゼルの補題で持ち上げる
//! 3. 持ち上げた因数の組を少ない個数から掛け、整数の係数に戻して、本当に割り切れるかを確かめる
//!
//! 因数と言うのは割り算で確かめたものだけ、既約と言うのは 1 か、3 で全部の組を試したときだけ。組が多くて予算を超えたら [`TimeUp`]

use super::num::{self, Int};
use super::{Budget, TimeUp};
use dashu::base::{Abs, BitTest, UnsignedAbs};

/// 素数 $p$ を法とする多項式（係数は低い次数から。末尾の 0 は持たない。$p<2^{31}$）
type Small = Vec<u64>;
/// 整数の係数の多項式（同じ並び）
type Ints = Vec<Int>;

/// 互いに素か・重根が無いかの確かめに使う大きな素数
const LARGE: [u64; 3] = [2_147_483_647, 2_147_483_629, 2_147_483_587];

fn residue(a: &Int, p: u64) -> u64 {
    u64::try_from(&num::modulo(a, &Int::from(p))).unwrap_or(0)
}

fn reduce(f: &[Int], p: u64) -> Small {
    trimmed(f.iter().map(|c| residue(c, p)).collect())
}

fn trimmed(mut f: Small) -> Small {
    while f.last() == Some(&0) {
        f.pop();
    }
    f
}

fn power(mut b: u64, mut e: u64, p: u64) -> u64 {
    let mut r = 1 % p;
    b %= p;
    while e > 0 {
        if e & 1 == 1 {
            r = r * b % p;
        }
        b = b * b % p;
        e >>= 1;
    }
    r
}

fn sub(a: &[u64], b: &[u64], p: u64) -> Small {
    let at = |v: &[u64], k: usize| v.get(k).copied().unwrap_or(0);
    trimmed((0..a.len().max(b.len())).map(|k| (at(a, k) + p - at(b, k)) % p).collect())
}

fn mul(a: &[u64], b: &[u64], p: u64) -> Small {
    if a.is_empty() || b.is_empty() {
        return Vec::new();
    }
    let mut c = vec![0u64; a.len() + b.len() - 1];
    for (i, x) in a.iter().enumerate() {
        for (j, y) in b.iter().enumerate() {
            c[i + j] = (c[i + j] + x * y) % p;
        }
    }
    trimmed(c)
}

fn divrem(a: &[u64], b: &[u64], p: u64) -> (Small, Small) {
    let mut r = a.to_vec();
    if r.len() < b.len() {
        return (Vec::new(), r);
    }
    let inv = power(b[b.len() - 1], p - 2, p);
    let mut q = vec![0u64; r.len() - b.len() + 1];
    for k in (0..q.len()).rev() {
        let c = r[k + b.len() - 1] * inv % p;
        q[k] = c;
        if c != 0 {
            for (j, y) in b.iter().enumerate() {
                r[k + j] = (r[k + j] + p - c * y % p) % p;
            }
        }
    }
    r.truncate(b.len() - 1);
    (trimmed(q), trimmed(r))
}

fn monic(f: &[u64], p: u64) -> Small {
    let Some(&lc) = f.last() else { return Vec::new() };
    let inv = power(lc, p - 2, p);
    f.iter().map(|c| c * inv % p).collect()
}

fn gcd(a: &[u64], b: &[u64], p: u64) -> Small {
    let (mut x, mut y) = (a.to_vec(), b.to_vec());
    while !y.is_empty() {
        let r = divrem(&x, &y, p).1;
        x = std::mem::replace(&mut y, r);
    }
    monic(&x, p)
}

/// $sa+tb\equiv1$ の $s$・$t$（$a$・$b$ は互いに素）
fn bezout(a: &[u64], b: &[u64], p: u64) -> (Small, Small) {
    let (mut r0, mut r1) = (a.to_vec(), b.to_vec());
    let (mut s0, mut s1): (Small, Small) = (vec![1], Vec::new());
    let (mut t0, mut t1): (Small, Small) = (Vec::new(), vec![1]);
    while !r1.is_empty() {
        let (q, r) = divrem(&r0, &r1, p);
        r0 = std::mem::replace(&mut r1, r);
        let s = sub(&s0, &mul(&q, &s1, p), p);
        s0 = std::mem::replace(&mut s1, s);
        let t = sub(&t0, &mul(&q, &t1, p), p);
        t0 = std::mem::replace(&mut t1, t);
    }
    let inv = power(r0[0], p - 2, p);
    let by = |v: Small| v.iter().map(|c| c * inv % p).collect();
    (by(s0), by(t0))
}

fn derivative(f: &[u64], p: u64) -> Small {
    trimmed(f.iter().enumerate().skip(1).map(|(k, c)| c * (k as u64 % p) % p).collect())
}

/// $b^e$ を $f$ で割った余り
fn power_mod(b: &[u64], mut e: u64, f: &[u64], p: u64) -> Small {
    let mut r: Small = divrem(&[1], f, p).1;
    let mut b = divrem(b, f, p).1;
    while e > 0 {
        if e & 1 == 1 {
            r = divrem(&mul(&r, &b, p), f, p).1;
        }
        e >>= 1;
        if e > 0 {
            b = divrem(&mul(&b, &b, p), f, p).1;
        }
    }
    r
}

/// $f$・$g$ が共通の因数を持たないと示せたか（次数の下がらない素数を法として互いに素なら、有理数の上でも互いに素。偽は「分からない」）
pub(crate) fn coprime(f: &[Int], g: &[Int]) -> bool {
    LARGE.iter().any(|&p| {
        let (a, b) = (reduce(f, p), reduce(g, p));
        a.len() == f.len() && b.len() == g.len() && gcd(&a, &b, p).len() == 1
    })
}

/// $f$ に重なった因数が無いと示せたか（偽は「分からない」）
pub(crate) fn squarefree(f: &[Int]) -> bool {
    LARGE.iter().any(|&p| {
        let a = reduce(f, p);
        a.len() == f.len() && a.len() > 1 && gcd(&a, &derivative(&a, p), p).len() == 1
    })
}

/// $f$ の次数を保ち、その素数を法としても重根の無い素数 $p\ge$ `from`（$f$ に重根が無ければ、だめな素数は有限個なので必ず見つかる）
fn good_prime(f: &[Int], from: u64) -> (u64, Small) {
    let mut p = from | 1;
    loop {
        if (3..).step_by(2).take_while(|d| d * d <= p).all(|d| p % d != 0) {
            let a = reduce(f, p);
            if a.len() == f.len() && gcd(&a, &derivative(&a, p), p).len() == 1 {
                return (p, a);
            }
        }
        p += 2;
    }
}

/// 次数ごとの因数の積（$x^{p^d}-x$ との最大公約数）: (次数 $d$, 次数 $d$ の既約な因数全部の積)
fn by_degree(f: &[u64], p: u64) -> Vec<(usize, Small)> {
    let mut rest = monic(f, p);
    let mut out = Vec::new();
    let mut h: Small = vec![0, 1];
    let mut d = 0;
    while rest.len() > 2 * (d + 1) {
        d += 1;
        h = power_mod(&h, p, &rest, p);
        let g = gcd(&sub(&h, &[0, 1], p), &rest, p);
        if g.len() > 1 {
            rest = divrem(&rest, &g, p).0;
            h = divrem(&h, &rest, p).1;
            out.push((d, g));
        }
    }
    if rest.len() > 1 {
        out.push((rest.len() - 1, rest));
    }
    out
}

/// 次数 $d$ の既約な因数の積 $g$ を 1 つずつに（Cantor–Zassenhaus。試す多項式は決まった順なので、いつも同じ結果）
fn equal_degree(g: Small, d: usize, p: u64, out: &mut Vec<Small>) {
    let mut seed = 1u64;
    let mut stack = vec![g];
    while let Some(g) = stack.pop() {
        if g.len() - 1 == d {
            out.push(g);
            continue;
        }
        loop {
            let mut next = || {
                seed = seed.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1_442_695_040_888_963_407);
                (seed >> 33) % p
            };
            let a: Small = trimmed((0..g.len() - 1).map(|_| next()).collect());
            if a.len() < 2 {
                continue;
            }
            // a^{(p^d − 1)/2} = (a^{1 + p + … + p^{d−1}})^{(p − 1)/2}
            let (mut norm, mut turn) = (a.clone(), a);
            for _ in 1..d {
                turn = power_mod(&turn, p, &g, p);
                norm = divrem(&mul(&norm, &turn, p), &g, p).1;
            }
            let half = power_mod(&norm, (p - 1) / 2, &g, p);
            let c = gcd(&sub(&half, &[1], p), &g, p);
            if c.len() > 1 && c.len() < g.len() {
                stack.push(divrem(&g, &c, p).0);
                stack.push(c);
                break;
            }
        }
    }
}

// ---------------------------------------------------------------- 整数の係数

fn trim_ints(mut f: Ints) -> Ints {
    while f.last().is_some_and(Int::is_zero) {
        f.pop();
    }
    f
}

fn mod_ints(f: Ints, m: &Int) -> Ints {
    trim_ints(f.iter().map(|c| num::modulo(c, m)).collect())
}

fn mul_ints(a: &[Int], b: &[Int], m: &Int) -> Ints {
    if a.is_empty() || b.is_empty() {
        return Vec::new();
    }
    let mut c = vec![Int::ZERO; a.len() + b.len() - 1];
    for (i, x) in a.iter().enumerate() {
        for (j, y) in b.iter().enumerate() {
            c[i + j] += x * y;
        }
    }
    mod_ints(c, m)
}

fn add_ints(a: &[Int], b: &[Int], m: &Int) -> Ints {
    let at = |v: &[Int], k: usize| v.get(k).cloned().unwrap_or(Int::ZERO);
    mod_ints((0..a.len().max(b.len())).map(|k| at(a, k) + at(b, k)).collect(), m)
}

fn sub_ints(a: &[Int], b: &[Int], m: &Int) -> Ints {
    let at = |v: &[Int], k: usize| v.get(k).cloned().unwrap_or(Int::ZERO);
    mod_ints((0..a.len().max(b.len())).map(|k| at(a, k) - at(b, k)).collect(), m)
}

/// 最高次の係数が 1 の $b$ で割った商と余り（$m$ を法として）
fn divrem_monic(a: &[Int], b: &[Int], m: &Int) -> (Ints, Ints) {
    let mut r = a.to_vec();
    if r.len() < b.len() {
        return (Vec::new(), r);
    }
    let mut q = vec![Int::ZERO; r.len() - b.len() + 1];
    for k in (0..q.len()).rev() {
        let c = num::modulo(&r[k + b.len() - 1], m);
        for (j, y) in b.iter().enumerate() {
            r[k + j] -= &c * y;
        }
        q[k] = c;
    }
    r.truncate(b.len() - 1);
    (trim_ints(q), mod_ints(r, m))
}

/// 整数の係数で割り切れれば商
fn exact_quotient(a: &[Int], b: &[Int]) -> Option<Ints> {
    let lc = b.last()?;
    let mut r = a.to_vec();
    let mut q = vec![Int::ZERO; (r.len() + 1).checked_sub(b.len())?];
    for k in (0..q.len()).rev() {
        let top = r[k + b.len() - 1].clone();
        if !(&top % lc).is_zero() {
            return None;
        }
        let c = top / lc;
        for (j, y) in b.iter().enumerate() {
            r[k + j] -= &c * y;
        }
        q[k] = c;
    }
    r.iter().all(Int::is_zero).then_some(q)
}

fn to_ints(f: &[u64]) -> Ints {
    f.iter().map(|c| Int::from(*c)).collect()
}

/// $f\equiv\mathrm{lc}(f)\prod_ig_i\pmod p$ の $g_i$（最高次の係数 1）を、$p^k\ge$ `need` まで持ち上げる。戻り値は $p^k$ と因数
fn lifted(f: &[Int], parts: &[Small], p: u64, need: &Int) -> (Int, Vec<Ints>) {
    let mut top = Int::from(p);
    while top < *need {
        top = &top * &top;
    }
    let mut out = Vec::new();
    lift(f, parts, p, &top, &mut out);
    (top, out)
}

fn lift(f: &[Int], parts: &[Small], p: u64, top: &Int, out: &mut Vec<Ints>) {
    let lead = f.last().cloned().unwrap_or(Int::ONE);
    if parts.len() == 1 {
        // 最高次の係数を 1 に
        let inv = num::mod_inverse(&num::modulo(&lead, top), top).unwrap_or(Int::ONE);
        out.push(mod_ints(f.iter().map(|c| c * &inv).collect(), top));
        return;
    }
    // 2 つに分ける: f ≡ g h（h の最高次の係数は 1、g が残りを持つ）
    let (left, right) = parts.split_at(parts.len() / 2);
    let product = |v: &[Small], by: u64| v.iter().fold(vec![by], |a, b| mul(&a, b, p));
    let (g, h) = (product(left, residue(&lead, p)), product(right, 1));
    let (s, t) = bezout(&g, &h, p);
    let (mut g, mut h, mut s, mut t) = (to_ints(&g), to_ints(&h), to_ints(&s), to_ints(&t));
    let mut m = Int::from(p);
    // 1 回ごとに法が 2 乗になる
    while m < *top {
        m = &m * &m;
        let e = sub_ints(f, &mul_ints(&g, &h, &m), &m);
        let (q, r) = divrem_monic(&mul_ints(&s, &e, &m), &h, &m);
        g = add_ints(&add_ints(&g, &mul_ints(&t, &e, &m), &m), &mul_ints(&q, &g, &m), &m);
        h = add_ints(&h, &r, &m);
        let b = sub_ints(&add_ints(&mul_ints(&s, &g, &m), &mul_ints(&t, &h, &m), &m), &[Int::ONE], &m);
        let (c, d) = divrem_monic(&mul_ints(&s, &b, &m), &h, &m);
        s = sub_ints(&s, &d, &m);
        t = sub_ints(&sub_ints(&t, &mul_ints(&t, &b, &m), &m), &mul_ints(&c, &g, &m), &m);
    }
    lift(&g, left, p, top, out);
    lift(&h, right, p, top, out);
}

/// 絶対値の小さい代表
fn centered(c: Int, m: &Int) -> Int {
    let c = num::modulo(&c, m);
    if c > (m >> 1) { c - m } else { c }
}

/// 係数の最大公約数で割り、最高次の係数を正に
fn primitive(f: Ints) -> Ints {
    let mut g = f.iter().fold(Int::ZERO, |g, c| num::gcd(&g, c));
    if f.last().is_some_and(|c| *c < Int::ZERO) {
        g = -g;
    }
    f.iter().map(|c| c / &g).collect()
}

/// 係数の平方和の平方根以上の整数
fn norm(f: &[Int]) -> Int {
    let s = f.iter().fold(Int::ZERO, |s, c| s + c * c);
    Int::ONE << (s.unsigned_abs().bit_len() / 2 + 1)
}

/// 重なった因数の無い原始多項式 $f$（次数 1 以上）を、既約な因数に分ける
pub(crate) fn factor(f: &[Int], budget: &Budget) -> Result<Vec<Ints>, TimeUp> {
    let n = f.len() - 1;
    if n <= 1 {
        return Ok(vec![f.to_vec()]);
    }
    // 因数の次数でありうるもの: どの素数でも、因数の次数の和になっているものだけ
    let mut may = vec![true; n + 1];
    let mut best: Option<(usize, u64, Vec<(usize, Small)>)> = None;
    let mut from = 13;
    for _ in 0..6 {
        let (p, a) = good_prime(f, from);
        from = p + 2;
        budget.charge((n * n) as u64)?;
        let parts = by_degree(&a, p);
        let mut sums = vec![false; n + 1];
        sums[0] = true;
        let mut count = 0;
        for (d, g) in &parts {
            for _ in 0..(g.len() - 1) / d {
                count += 1;
                for k in (*d..=n).rev() {
                    sums[k] |= sums[k - d];
                }
            }
        }
        may.iter_mut().zip(&sums).for_each(|(m, s)| *m &= s);
        if may[1..n].iter().all(|m| !m) {
            return Ok(vec![f.to_vec()]);
        }
        if best.as_ref().is_none_or(|b| count < b.0) {
            best = Some((count, p, parts));
        }
    }
    let Some((_, p, parts)) = best else { return Ok(vec![f.to_vec()]) };
    let mut small = Vec::new();
    for (d, g) in parts {
        equal_degree(g, d, p, &mut small);
    }
    // 因数 g の lc(f)/lc(g) 倍の係数は lc(f) 2^n ‖f‖ 以下
    let need = (norm(f) * f[n].clone().abs()) << (n + 1);
    let (m, mut parts) = lifted(f, &small, p, &need);
    let mut rest = f.to_vec();
    let mut out = Vec::new();
    let mut size = 1;
    while 2 * size <= parts.len() {
        let mut pick: Vec<usize> = (0..size).collect();
        let mut found = false;
        loop {
            budget.charge(1)?;
            if may[pick.iter().map(|&k| parts[k].len() - 1).sum::<usize>()] {
                let lc = rest[rest.len() - 1].clone();
                // 先に定数項だけ: lc·∏g_i(0) は lc·f(0) を割る
                let c0 = centered(pick.iter().fold(lc.clone(), |c, &k| num::modulo(&(c * &parts[k][0]), &m)), &m);
                let all = &lc * &rest[0];
                if if c0.is_zero() { all.is_zero() } else { (&all % &c0).is_zero() } {
                    budget.charge(n as u64)?;
                    let whole = pick.iter().fold(vec![lc], |a, &k| mul_ints(&a, &parts[k], &m));
                    let g = primitive(whole.into_iter().map(|c| centered(c, &m)).collect());
                    if let Some(q) = exact_quotient(&rest, &g) {
                        out.push(g);
                        rest = q;
                        found = true;
                        break;
                    }
                }
            }
            // 次の組
            let Some(at) = (0..size).rev().find(|&i| pick[i] < parts.len() - size + i) else { break };
            pick[at] += 1;
            for i in at + 1..size {
                pick[i] = pick[i - 1] + 1;
            }
        }
        if found {
            for &k in pick.iter().rev() {
                parts.remove(k);
            }
        } else {
            size += 1;
        }
    }
    if rest.len() > 1 {
        out.push(primitive(rest));
    }
    Ok(out)
}

/// 重なった因数の無い $f$（次数 1 以上）の有理数の根 $u/v$（既約、$v>0$）。素数を法とした根を、最高次の係数の倍の整数が決まる所まで
/// 持ち上げ、もとの式に入れて確かめる
pub(crate) fn rational_roots(f: &[Int], budget: &Budget) -> Result<Vec<(Int, Int)>, TimeUp> {
    let n = f.len() - 1;
    let (p, a) = good_prime(f, 101);
    budget.charge((n * n) as u64 + 1)?;
    let at = |c: &[u64], x: u64| c.iter().rev().fold(0, |s, c| (s * x + c) % p);
    let slope = derivative(&a, p);
    let lc = f[n].clone();
    // 根の絶対値は 1 + max|a_k|/|lc| 以下なので、|lc·根| ≤ |lc| + max|a_k|
    let most = f.iter().map(|c| c.clone().abs()).max().unwrap_or(Int::ONE);
    let need = (most + lc.clone().abs()) * Int::from(2) + Int::ONE;
    let mut out = Vec::new();
    for x in (0..p).filter(|x| at(&a, *x) == 0) {
        let (mut r, mut m) = (Int::from(x), Int::from(p));
        let mut inv = Int::from(power(at(&slope, x), p - 2, p));
        while m < need {
            m = &m * &m;
            let value = f.iter().rev().fold(Int::ZERO, |s, c| num::modulo(&(s * &r + c), &m));
            r = num::modulo(&(&r - value * &inv), &m);
            let d = f.iter().enumerate().skip(1).rev().fold(Int::ZERO, |s, (k, c)| num::modulo(&(s * &r + c * Int::from(k as u64)), &m));
            inv = num::modulo(&(&inv * (Int::from(2) - d * &inv)), &m);
        }
        let u = centered(&r * &lc, &m);
        // Σ a_k u^k lc^{n−k} = 0 か
        let (mut scale, mut sum) = (Int::ONE, Int::ZERO);
        for c in f.iter().rev() {
            sum = sum * &u + c * &scale;
            scale *= &lc;
        }
        if sum.is_zero() {
            let g = num::gcd(&u, &lc);
            let g = if lc < Int::ZERO { -g } else { g };
            out.push((&u / &g, &lc / &g));
        }
    }
    Ok(out)
}
