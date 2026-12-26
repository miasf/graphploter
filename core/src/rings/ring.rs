//! 有限の可換環の計算: $\mathbb Z/n\mathbb Z$・$\mathbb F_p[t]/(f)$・それをイデアルで割った環。式の文は知らない。
//!
//! 元は番号で持つ。$\mathbb Z/n\mathbb Z$ は代表元 $0,\dots,n-1$、$\mathbb F_p[t]/(f)$ は係数を $p$ 進の桁に並べた数（$c_0+c_1p+c_2p^2+\cdots$）、
//! 商は類の番号（代表元の小さい順）。環・体の性質は、どれも定義のまま全部の元で調べる。

use std::rc::Rc;

/// $\mathbb F_p$ の多項式（低い次数から。終わりは 0 でない。0 は空）
pub(crate) type Poly = Vec<u64>;

#[derive(Debug, Clone, PartialEq)]
pub(crate) enum Kind {
    Mod(u64),
    Poly { p: u64, f: Poly, letter: String },
    Quot { base: Rc<Ring>, ideal: String, of: Vec<u32>, reps: Vec<u64> },
}

#[derive(Debug, Clone)]
pub(crate) struct Ring {
    pub kind: Kind,
    /// 𝔽ₚ と書いた $\mathbb Z/p\mathbb Z$ か（名前の書き方だけ。環としては同じ）
    pub field: bool,
    /// 元の個数
    pub order: u64,
}

impl PartialEq for Ring {
    fn eq(&self, o: &Ring) -> bool {
        self.kind == o.kind
    }
}

pub(crate) fn is_prime(n: u64) -> bool {
    n > 1 && (2..).take_while(|d| d * d <= n).all(|d| n % d != 0)
}

pub(crate) fn gcd(a: u64, b: u64) -> u64 {
    if b == 0 { a } else { gcd(b, a % b) }
}

fn mulmod(a: u64, b: u64, n: u64) -> u64 {
    (u128::from(a) * u128::from(b) % u128::from(n)) as u64
}

/// 法 n の逆元
pub(crate) fn inverse_mod(a: u64, n: u64) -> Option<u64> {
    let (mut r0, mut r1, mut s0, mut s1) = (i128::from(a % n), i128::from(n), 1i128, 0i128);
    while r1 != 0 {
        let q = r0 / r1;
        (r0, r1, s0, s1) = (r1, r0 - q * r1, s1, s0 - q * s1);
    }
    (r0 == 1).then(|| s0.rem_euclid(i128::from(n)) as u64)
}

// ---------------------------------------------------------------------------
// 𝔽_p の多項式
// ---------------------------------------------------------------------------

fn trim(mut a: Poly) -> Poly {
    while a.last() == Some(&0) {
        a.pop();
    }
    a
}

pub(crate) fn padd(a: &[u64], b: &[u64], p: u64) -> Poly {
    let at = |v: &[u64], k: usize| v.get(k).copied().unwrap_or(0);
    trim((0..a.len().max(b.len())).map(|k| (at(a, k) + at(b, k)) % p).collect())
}

pub(crate) fn pneg(a: &[u64], p: u64) -> Poly {
    a.iter().map(|c| (p - c) % p).collect()
}

pub(crate) fn pmul(a: &[u64], b: &[u64], p: u64) -> Poly {
    if a.is_empty() || b.is_empty() {
        return Vec::new();
    }
    let mut out = vec![0; a.len() + b.len() - 1];
    for (i, x) in a.iter().enumerate() {
        for (j, y) in b.iter().enumerate() {
            out[i + j] = (out[i + j] + mulmod(*x, *y, p)) % p;
        }
    }
    trim(out)
}

/// 商と余り（$b\ne0$）
pub(crate) fn pdivrem(a: &[u64], b: &[u64], p: u64) -> (Poly, Poly) {
    let lead = inverse_mod(b[b.len() - 1], p).unwrap_or(1);
    let mut r = trim(a.to_vec());
    let mut q = vec![0; (r.len() + 1).saturating_sub(b.len())];
    while r.len() >= b.len() {
        let k = r.len() - b.len();
        let c = mulmod(r[r.len() - 1], lead, p);
        q[k] = c;
        for (i, x) in b.iter().enumerate() {
            r[k + i] = (r[k + i] + p - mulmod(c, *x, p)) % p;
        }
        r = trim(r);
    }
    (trim(q), r)
}

pub(crate) fn monic(a: &[u64], p: u64) -> Poly {
    let Some(l) = a.last().and_then(|l| inverse_mod(*l, p)) else { return Vec::new() };
    a.iter().map(|c| mulmod(*c, l, p)).collect()
}

/// 最高次の係数が 1 の最大公約数
pub(crate) fn pgcd(a: &[u64], b: &[u64], p: u64) -> Poly {
    let (mut a, mut b) = (trim(a.to_vec()), trim(b.to_vec()));
    while !b.is_empty() {
        let r = pdivrem(&a, &b, p).1;
        (a, b) = (b, r);
    }
    monic(&a, p)
}

/// 番号 → 多項式（$p$ 進の桁）
pub(crate) fn digits(mut e: u64, p: u64) -> Poly {
    let mut out = Vec::new();
    while e > 0 {
        out.push(e % p);
        e /= p;
    }
    out
}

fn number(a: &[u64], p: u64) -> u64 {
    a.iter().rev().fold(0, |s, c| s * p + c)
}

/// 既約な因数と重なり（次数の小さい順、同じ次数では番号の順）。最高次の係数は 1 にそろえる。割り算の回数が `limit` を超えたら None
pub(crate) fn factor(f: &[u64], p: u64, limit: u64) -> Option<Vec<(Poly, usize)>> {
    let mut rest = monic(f, p);
    let mut out: Vec<(Poly, usize)> = Vec::new();
    let mut tried = 0;
    let mut deg = 1;
    // 次数の小さい順に、最高次の係数が 1 の多項式の全部で割る。初めに割り切れたものは既約
    while rest.len() > 1 && 2 * deg < rest.len() {
        let size = p.checked_pow(deg as u32)?;
        for low in 0..size {
            tried += 1;
            if tried > limit {
                return None;
            }
            let mut g = digits(low, p);
            g.resize(deg, 0);
            g.push(1);
            let mut times = 0;
            loop {
                let (q, r) = pdivrem(&rest, &g, p);
                if !r.is_empty() || rest.len() < g.len() {
                    break;
                }
                rest = q;
                times += 1;
            }
            if times > 0 {
                out.push((g, times));
            }
        }
        deg += 1;
    }
    if rest.len() > 1 {
        match out.iter_mut().find(|x| x.0 == rest) {
            Some(x) => x.1 += 1,
            None => out.push((rest, 1)),
        }
    }
    Some(out)
}

pub(crate) fn raised(k: usize) -> String {
    k.to_string().chars().map(|c| "⁰¹²³⁴⁵⁶⁷⁸⁹".chars().nth(c as usize - '0' as usize).unwrap_or(c)).collect()
}

/// $t^2+t+1$ の文
pub(crate) fn poly_text(a: &[u64], letter: &str) -> String {
    let terms: Vec<String> = a.iter().enumerate().rev().filter(|(_, c)| **c != 0).map(|(k, c)| {
        let x = match k {
            0 => return c.to_string(),
            1 => letter.to_string(),
            _ => format!("{letter}{}", raised(k)),
        };
        if *c == 1 { x } else { format!("{c}{x}") }
    }).collect();
    if terms.is_empty() { "0".into() } else { terms.join(" + ") }
}

/// 因数分解の文 $(t+1)^2$
pub(crate) fn factors_text(v: &[(Poly, usize)], letter: &str) -> String {
    v.iter().map(|(g, k)| format!("({}){}", poly_text(g, letter), if *k > 1 { raised(*k) } else { String::new() })).collect()
}

// ---------------------------------------------------------------------------
// 環
// ---------------------------------------------------------------------------

/// イデアル: 元の全部（番号の小さい順）と、1 つの生成元
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Ideal {
    pub members: Vec<u64>,
    pub gen: u64,
}

impl Ring {
    pub fn modulo(n: u64) -> Ring {
        Ring { kind: Kind::Mod(n), field: false, order: n }
    }

    /// $\mathbb F_p[t]/(f)$。元の個数が数えられないほど多ければ None
    pub fn poly(p: u64, f: &[u64], letter: &str) -> Option<Ring> {
        let f = monic(f, p);
        let order = p.checked_pow(u32::try_from(f.len().checked_sub(1)?).ok()?).filter(|n| *n < 1 << 62)?;
        Some(Ring { kind: Kind::Poly { p, f, letter: letter.into() }, field: false, order })
    }

    /// イデアルで割った環（`members` は番号の小さい順）
    pub fn quotient(base: &Rc<Ring>, members: &[u64], ideal: String) -> Ring {
        let mut of = vec![u32::MAX; base.order as usize];
        let mut reps = Vec::new();
        for a in 0..base.order {
            if of[a as usize] == u32::MAX {
                for i in members {
                    of[base.add(a, *i) as usize] = reps.len() as u32;
                }
                reps.push(a);
            }
        }
        let order = reps.len() as u64;
        Ring { kind: Kind::Quot { base: base.clone(), ideal, of, reps }, field: false, order }
    }

    pub fn add(&self, a: u64, b: u64) -> u64 {
        match &self.kind {
            Kind::Mod(n) => (a + b) % n,
            Kind::Poly { p, .. } => {
                let (mut a, mut b, mut unit, mut out) = (a, b, 1, 0);
                while a > 0 || b > 0 {
                    out += (a % p + b % p) % p * unit;
                    a /= p;
                    b /= p;
                    unit = unit.saturating_mul(*p);
                }
                out
            }
            Kind::Quot { base, of, reps, .. } => u64::from(of[base.add(reps[a as usize], reps[b as usize]) as usize]),
        }
    }

    pub fn neg(&self, a: u64) -> u64 {
        match &self.kind {
            Kind::Mod(n) => (n - a) % n,
            Kind::Poly { p, .. } => number(&pneg(&digits(a, *p), *p), *p),
            Kind::Quot { base, of, reps, .. } => u64::from(of[base.neg(reps[a as usize]) as usize]),
        }
    }

    pub fn mul(&self, a: u64, b: u64) -> u64 {
        match &self.kind {
            Kind::Mod(n) => mulmod(a, b, *n),
            Kind::Poly { p, f, .. } => number(&pdivrem(&pmul(&digits(a, *p), &digits(b, *p), *p), f, *p).1, *p),
            Kind::Quot { base, of, reps, .. } => u64::from(of[base.mul(reps[a as usize], reps[b as usize]) as usize]),
        }
    }

    pub fn int(&self, v: i128) -> u64 {
        match &self.kind {
            Kind::Mod(n) => v.rem_euclid(i128::from(*n)) as u64,
            Kind::Poly { p, .. } => v.rem_euclid(i128::from(*p)) as u64 % self.order.max(1),
            Kind::Quot { base, of, .. } => u64::from(of[base.int(v) as usize]),
        }
    }

    pub fn one(&self) -> u64 {
        self.int(1)
    }

    pub fn pow(&self, a: u64, mut k: u128) -> u64 {
        let (mut out, mut a) = (self.one(), a);
        while k > 0 {
            if k & 1 == 1 {
                out = self.mul(out, a);
            }
            a = self.mul(a, a);
            k >>= 1;
        }
        out
    }

    /// 逆元（単元でなければ None）
    pub fn inverse(&self, a: u64) -> Option<u64> {
        match &self.kind {
            Kind::Mod(n) => inverse_mod(a, *n),
            // 互除法: s·a ≡ gcd（法 f）
            Kind::Poly { p, f, .. } => {
                let (mut r0, mut r1) = (digits(a, *p), f.clone());
                let (mut s0, mut s1): (Poly, Poly) = (vec![1], Vec::new());
                while !r1.is_empty() {
                    let (q, r) = pdivrem(&r0, &r1, *p);
                    let s = padd(&s0, &pneg(&pmul(&q, &s1, *p), *p), *p);
                    (r0, r1, s0, s1) = (r1, r, s1, s);
                }
                let c = if r0.len() == 1 { inverse_mod(r0[0], *p)? } else { return (self.order == 1).then_some(0) };
                Some(number(&pdivrem(&pmul(&s0, &[c], *p), f, *p).1, *p))
            }
            Kind::Quot { .. } => (0..self.order).find(|b| self.mul(a, *b) == self.one()),
        }
    }

    /// 元の文（代表元）
    pub fn shown(&self, a: u64) -> String {
        match &self.kind {
            Kind::Mod(_) => a.to_string(),
            Kind::Poly { p, letter, .. } => poly_text(&digits(a, *p), letter),
            Kind::Quot { base, reps, .. } => base.shown(reps[a as usize]),
        }
    }

    /// 環の名前
    pub fn name(&self) -> String {
        match &self.kind {
            Kind::Mod(n) if self.field => field_name(*n),
            Kind::Mod(n) => format!("ℤ/{n}ℤ"),
            // 𝔽_q（q = pⁿ）と書いた体
            Kind::Poly { .. } if self.field => field_name(self.order),
            Kind::Poly { p, f, letter } => format!("{}[{letter}]/({})", field_name(*p), poly_text(f, letter)),
            Kind::Quot { base, ideal, .. } => {
                let b = base.name();
                if b.contains('/') { format!("({b})/{ideal}") } else { format!("{b}/{ideal}") }
            }
        }
    }

    pub fn is_unit(&self, a: u64) -> bool {
        match &self.kind {
            Kind::Mod(n) => gcd(a, *n) == 1,
            Kind::Poly { p, f, .. } => pgcd(&digits(a, *p), f, *p).len() == 1 || self.order == 1,
            Kind::Quot { .. } => self.inverse(a).is_some(),
        }
    }

    /// $\{ra\mid r\in R\}$ を足し合わせた、生成するイデアルの元の全部
    pub fn generated(&self, gens: &[u64]) -> Vec<u64> {
        let mut inside = vec![false; self.order as usize];
        inside[0] = true;
        let mut out = vec![0];
        for g in gens {
            for r in 0..self.order {
                let a = self.mul(r, *g);
                if inside[a as usize] {
                    continue;
                }
                // a の倍数の分だけ、剰余類を足す
                let old = out.clone();
                let mut k = a;
                while !inside[k as usize] {
                    for x in &old {
                        let y = self.add(*x, k);
                        inside[y as usize] = true;
                        out.push(y);
                    }
                    k = self.add(k, a);
                }
            }
        }
        out.sort_unstable();
        out
    }

    /// 1 つの元で生成できるイデアルなら、その生成元（番号のいちばん小さいもの。零イデアルは 0）
    pub fn generator(&self, members: &[u64]) -> Option<u64> {
        if members.len() == 1 {
            return Some(0);
        }
        members.iter().copied().filter(|a| *a != 0).find(|a| self.principal_size(*a) == members.len() as u64)
    }

    /// $\lvert(a)\rvert$
    fn principal_size(&self, a: u64) -> u64 {
        match &self.kind {
            Kind::Mod(n) => n / gcd(a, *n),
            Kind::Poly { p, f, .. } => p.pow((f.len() - pgcd(&digits(a, *p), f, *p).len()) as u32),
            Kind::Quot { .. } => self.generated(&[a]).len() as u64,
        }
    }

    /// 部分集合が、定義のままイデアルか。破れたら、その組の文
    pub fn check_ideal(&self, s: &[u64]) -> Result<(), String> {
        let has = |a: u64| s.binary_search(&a).is_ok();
        let show = |a: u64| self.shown(a);
        if !has(0) {
            return Err("0 が入っていません".into());
        }
        for a in s {
            for b in s {
                let c = self.add(*a, *b);
                if !has(c) {
                    return Err(format!("{} と {} は入っていますが、和 {} が入っていません", show(*a), show(*b), show(c)));
                }
            }
        }
        for a in s {
            for r in 0..self.order {
                let c = self.mul(r, *a);
                if !has(c) {
                    return Err(format!("{} は入っていますが、{} 倍した {} が入っていません", show(*a), show(r), show(c)));
                }
            }
        }
        Ok(())
    }

    /// イデアルの全部（元の少ない順）。ここの環はどれも単項イデアル環（$\mathbb Z$ か $\mathbb F_p[t]$ の商）なので、1 つの元で生成したもので尽きる
    pub fn ideals(&self) -> Vec<Ideal> {
        let mut out: Vec<Ideal> = Vec::new();
        for a in 0..self.order {
            if out.iter().any(|i| i.gen == a || a != 0 && i.members.binary_search(&a).is_ok() && self.principal_size(a) == i.members.len() as u64) {
                continue;
            }
            out.push(Ideal { members: self.generated(&[a]), gen: a });
        }
        out.sort_by_key(|i| (i.members.len(), i.gen));
        out
    }

    /// 零因子の組 $ab=0$（$a,b\ne0$）
    pub fn zero_divisors(&self) -> Option<(u64, u64)> {
        (1..self.order).find_map(|a| if self.is_unit(a) { None } else { (1..self.order).find(|b| self.mul(a, *b) == 0).map(|b| (a, b)) })
    }

    /// 0 でない、逆元の無い元
    pub fn non_unit(&self) -> Option<u64> {
        (1..self.order).find(|a| !self.is_unit(*a))
    }

    /// 単元 `a` の位数
    pub fn element_order(&self, a: u64) -> u64 {
        let (one, mut now, mut k) = (self.one(), a, 1);
        while now != one {
            now = self.mul(now, a);
            k += 1;
        }
        k
    }

    /// 単元の群の生成元（番号のいちばん小さいもの）と、単元の数。巡回群でなければ None
    pub fn primitive(&self) -> (Option<u64>, u64) {
        let units: Vec<u64> = (0..self.order).filter(|a| self.is_unit(*a)).collect();
        let n = units.len() as u64;
        // 位数は n の約数なので、n を素数で割ったべきだけ見る
        let primes: Vec<u64> = (2..=n).filter(|q| n % q == 0 && is_prime(*q)).collect();
        let one = self.one();
        let gen = units.iter().copied().find(|a| primes.iter().all(|q| self.pow(*a, u128::from(n / q)) != one));
        (gen, n)
    }
}

pub(crate) fn field_name(p: u64) -> String {
    let small: String = p.to_string().chars().map(|c| "₀₁₂₃₄₅₆₇₈₉".chars().nth(c as usize - '0' as usize).unwrap_or(c)).collect();
    format!("𝔽{small}")
}

/// 素イデアルか（定義のまま）。素でなければ、$ab\in P$ なのに $a,b\notin P$ の組（全体なら None の組）
pub(crate) fn prime_failure(r: &Ring, s: &[u64]) -> Option<Option<(u64, u64)>> {
    if s.len() as u64 == r.order {
        return Some(None);
    }
    let mut inside = vec![false; r.order as usize];
    s.iter().for_each(|a| inside[*a as usize] = true);
    // 掛けて入るかは、割った類だけで決まる
    let mut reps: Vec<u64> = Vec::new();
    let mut seen = inside.clone();
    for a in 0..r.order {
        if !seen[a as usize] {
            reps.push(a);
            s.iter().for_each(|i| seen[r.add(a, *i) as usize] = true);
        }
    }
    reps.iter().enumerate().find_map(|(k, a)| reps[k..].iter().find(|b| inside[r.mul(*a, **b) as usize]).map(|b| Some((*a, *b))))
}

/// 極大イデアルか（定義のまま: 間に入るイデアルが無い）。極大でなければ、間に入るイデアル（全体なら None）
pub(crate) fn maximal_failure<'a>(r: &Ring, s: &[u64], all: &'a [Ideal]) -> Option<Option<&'a Ideal>> {
    if s.len() as u64 == r.order {
        return Some(None);
    }
    all.iter().find(|i| i.members.len() > s.len() && (i.members.len() as u64) < r.order && s.iter().all(|a| i.members.binary_search(a).is_ok())).map(Some)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn factors_over_small_fields() {
        // t²+1 = (t+1)²（𝔽₂）、既約（𝔽₃）、(t+2)(t+3)（𝔽₅）
        assert_eq!(factor(&[1, 0, 1], 2, 1000), Some(vec![(vec![1, 1], 2)]));
        assert_eq!(factor(&[1, 0, 1], 3, 1000), Some(vec![(vec![1, 0, 1], 1)]));
        assert_eq!(factor(&[1, 0, 1], 5, 1000), Some(vec![(vec![2, 1], 1), (vec![3, 1], 1)]));
        // t⁴+t²+1 = (t²+t+1)²（𝔽₂）
        assert_eq!(factor(&[1, 0, 1, 0, 1], 2, 1000), Some(vec![(vec![1, 1, 1], 2)]));
        assert_eq!(factor(&[0, 0, 0, 1], 7, 1000), Some(vec![(vec![0, 1], 3)]));
    }

    #[test]
    fn inverses_agree_with_the_definition() {
        for r in [Ring::modulo(12), Ring::modulo(7), Ring::poly(2, &[1, 1, 1], "t").unwrap(), Ring::poly(3, &[1, 0, 1], "t").unwrap(), Ring::poly(2, &[1, 0, 1], "t").unwrap(), Ring::poly(3, &[0, 0, 2], "t").unwrap()] {
            for a in 0..r.order {
                let by_search = (0..r.order).find(|b| r.mul(a, *b) == r.one());
                assert_eq!(r.inverse(a), by_search, "{} の {}", r.name(), r.shown(a));
                assert_eq!(r.is_unit(a), by_search.is_some());
            }
        }
    }

    #[test]
    fn ideals_are_the_divisors() {
        for (n, count) in [(12, 6), (7, 2), (8, 4), (30, 8), (1, 1)] {
            let r = Ring::modulo(n);
            let all = r.ideals();
            assert_eq!(all.len(), count, "ℤ/{n}ℤ");
            for i in &all {
                assert_eq!(r.check_ideal(&i.members), Ok(()));
                // 素・極大と、割った環が整域・体
                let q = Ring::quotient(&Rc::new(r.clone()), &i.members, String::new());
                assert_eq!(prime_failure(&r, &i.members).is_none(), q.order > 1 && q.zero_divisors().is_none());
                assert_eq!(maximal_failure(&r, &i.members, &all).is_none(), q.order > 1 && q.non_unit().is_none());
            }
        }
        // t²(t+1) の約数 6 個
        assert_eq!(Ring::poly(2, &[0, 0, 1, 1], "t").unwrap().ideals().len(), 6);
        // 部分集合の全部のうち、定義のままイデアルのものと同じ数
        let r = Ring::modulo(8);
        let by_definition = (1u32..256).filter(|m| r.check_ideal(&(0..8).filter(|k| m >> k & 1 == 1).collect::<Vec<u64>>()).is_ok()).count();
        assert_eq!(by_definition, r.ideals().len());
    }
}
