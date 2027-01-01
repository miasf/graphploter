//! 1 変数の多項式（係数は有理数）（計画 `docs/plan-exact-core.md` の EX6）。
//!
//! 四則・割り算の余り・GCD・微分・無平方分解（Yun）・有理数の根・因数分解・部分分数・[`Term`] との変換。
//!
//! 因数分解と有理数の根は [`super::zassenhaus`]（素数を法とした分解とヘンゼル持ち上げ。係数を素因数分解しない）。
//! 探す手間が予算を超えたら、分解しきれなかった印（`complete = false`）を返す

use super::num::{self, Int, Rat};
use super::term::{add, mul, pow, Term};
use super::zassenhaus;
use super::{spend, Budget, TimeUp};

/// 多項式（係数は低い次数から。末尾の 0 は持たない）
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Poly(pub Vec<Rat>);

fn ri(n: i64) -> Rat {
    Rat::from(Int::from(n))
}

impl Poly {
    pub fn new(mut c: Vec<Rat>) -> Poly {
        while c.last().is_some_and(|x| x.is_zero()) {
            c.pop();
        }
        Poly(c)
    }

    pub fn zero() -> Poly {
        Poly(Vec::new())
    }

    pub fn constant(c: Rat) -> Poly {
        Poly::new(vec![c])
    }

    /// $x$
    pub fn x() -> Poly {
        Poly(vec![Rat::ZERO, Rat::ONE])
    }

    pub fn is_zero(&self) -> bool {
        self.0.is_empty()
    }

    /// 次数（0 の多項式は −1）
    pub fn deg(&self) -> i64 {
        self.0.len() as i64 - 1
    }

    /// k 次の係数
    pub fn coefficient(&self, k: usize) -> Rat {
        self.0.get(k).cloned().unwrap_or(Rat::ZERO)
    }

    /// 最高次の係数
    pub fn lc(&self) -> Rat {
        self.0.last().cloned().unwrap_or(Rat::ZERO)
    }

    pub fn add(&self, o: &Poly) -> Poly {
        let n = self.0.len().max(o.0.len());
        Poly::new((0..n).map(|k| self.0.get(k).cloned().unwrap_or(Rat::ZERO) + o.0.get(k).cloned().unwrap_or(Rat::ZERO)).collect())
    }

    pub fn sub(&self, o: &Poly) -> Poly {
        self.add(&o.scale(&-Rat::ONE))
    }

    pub fn scale(&self, c: &Rat) -> Poly {
        Poly::new(self.0.iter().map(|a| a.clone() * c).collect())
    }

    pub fn mul(&self, o: &Poly) -> Poly {
        if self.is_zero() || o.is_zero() {
            return Poly::zero();
        }
        let mut c = vec![Rat::ZERO; self.0.len() + o.0.len() - 1];
        for (i, a) in self.0.iter().enumerate() {
            if a.is_zero() {
                continue;
            }
            for (j, b) in o.0.iter().enumerate() {
                c[i + j] += a.clone() * b;
            }
        }
        spend(c.len() as u64);
        Poly::new(c)
    }

    pub fn pow(&self, k: u32) -> Poly {
        let mut r = Poly::constant(Rat::ONE);
        for _ in 0..k {
            r = r.mul(self);
        }
        r
    }

    /// 割り算の商と余り（o は 0 でない）
    pub fn divrem(&self, o: &Poly) -> (Poly, Poly) {
        let mut r = self.clone();
        let mut q = vec![Rat::ZERO; (self.deg() - o.deg() + 1).max(0) as usize];
        let lc = o.lc();
        while !r.is_zero() && r.deg() >= o.deg() {
            let k = (r.deg() - o.deg()) as usize;
            let c = r.lc() / &lc;
            q[k] = c.clone();
            let mut sh = vec![Rat::ZERO; k];
            sh.extend(o.0.iter().map(|a| a.clone() * &c));
            r = r.sub(&Poly::new(sh));
        }
        (Poly::new(q), r)
    }

    pub fn monic(&self) -> Poly {
        if self.is_zero() {
            return Poly::zero();
        }
        let lc = self.lc();
        self.scale(&(Rat::ONE / lc))
    }

    pub fn deriv(&self) -> Poly {
        Poly::new(self.0.iter().enumerate().skip(1).map(|(k, a)| a.clone() * ri(k as i64)).collect())
    }

    pub fn eval(&self, x: &Rat) -> Rat {
        let mut acc = Rat::ZERO;
        for c in self.0.iter().rev() {
            acc = acc * x + c;
        }
        acc
    }

    /// 係数を整数にして、係数の GCD で割り、最高次の係数を正にしたもの（原始多項式）と、その倍率（self = c × 原始）
    pub fn primitive(&self) -> (Rat, Poly) {
        if self.is_zero() {
            return (Rat::ONE, Poly::zero());
        }
        let mut den = Int::ONE;
        for c in &self.0 {
            den = num::lcm(&den, &Int::from(c.denominator().clone()));
        }
        let ints: Vec<Int> = self.0.iter().map(|c| num::as_int(&(c.clone() * Rat::from(den.clone()))).unwrap()).collect();
        let mut g = Int::ZERO;
        for a in &ints {
            g = num::gcd(&g, a);
        }
        if *ints.last().unwrap() < Int::ZERO {
            g = -g;
        }
        let prim = Poly::new(ints.iter().map(|a| Rat::from(a / &g)).collect());
        (Rat::from_parts_signed(g, den), prim)
    }
}

/// 最大公約数（モニック）
pub fn gcd(a: &Poly, b: &Poly) -> Poly {
    // 互いに素なら、割り算をせずに 1（互除法の途中の分数は、互いに素のときにいちばん長くなる）
    if a.deg() > 0 && b.deg() > 0 {
        if let (Some(f), Some(g)) = (integers(&a.primitive().1), integers(&b.primitive().1)) {
            if zassenhaus::coprime(&f, &g) {
                return Poly::constant(Rat::ONE);
            }
        }
    }
    // 途中の余りは、整数の互いに素な係数にそろえる（分数のままだと、1 回ごとに桁が何倍にもなる。終わりはモニックなので、答えは同じ）
    let small = |p: Poly| if p.is_zero() { p } else { p.primitive().1 };
    let (mut x, mut y) = (small(a.clone()), small(b.clone()));
    while !y.is_zero() {
        let r = x.divrem(&y).1;
        x = y;
        y = small(r);
    }
    x.monic()
}

/// 拡張ユークリッド: s a + t b = gcd(a, b)（モニック）
pub fn ext_gcd(a: &Poly, b: &Poly) -> (Poly, Poly, Poly) {
    let (mut r0, mut r1) = (a.clone(), b.clone());
    let (mut s0, mut s1) = (Poly::constant(Rat::ONE), Poly::zero());
    let (mut t0, mut t1) = (Poly::zero(), Poly::constant(Rat::ONE));
    while !r1.is_zero() {
        let (q, r) = r0.divrem(&r1);
        r0 = std::mem::replace(&mut r1, r);
        let s = s0.sub(&q.mul(&s1));
        s0 = std::mem::replace(&mut s1, s);
        let t = t0.sub(&q.mul(&t1));
        t0 = std::mem::replace(&mut t1, t);
    }
    let lc = r0.lc();
    let inv = Rat::ONE / lc;
    (r0.scale(&inv), s0.scale(&inv), t0.scale(&inv))
}

/// 無平方分解（Yun）: p = c ∏ g_k^k（g_k はモニックで互いに素）
pub fn squarefree(p: &Poly) -> Vec<(Poly, u32)> {
    let mut out = Vec::new();
    if p.deg() < 1 {
        return out;
    }
    let f = p.monic();
    let d = f.deriv();
    let a0 = gcd(&f, &d);
    let mut b = f.divrem(&a0).0;
    let mut c = d.divrem(&a0).0;
    let mut dd = c.sub(&b.deriv());
    let mut k = 1;
    while b.deg() >= 1 {
        let a = gcd(&b, &dd);
        if a.deg() >= 1 {
            out.push((a.clone(), k));
        }
        b = b.divrem(&a).0;
        c = dd.divrem(&a).0;
        dd = c.sub(&b.deriv());
        k += 1;
        if k > 1000 {
            break;
        }
    }
    out
}

/// 係数の整数（整数の係数でなければ None）
fn integers(p: &Poly) -> Option<Vec<Int>> {
    p.0.iter().map(num::as_int).collect()
}

/// 有理数の根（重なりは 1 つにする）
pub fn rational_roots(p: &Poly, budget: &Budget) -> Result<Vec<Rat>, TimeUp> {
    let (_, f) = p.primitive();
    if f.deg() < 1 {
        return Ok(Vec::new());
    }
    let mut roots = Vec::new();
    // 0 の根
    let mut g = f.clone();
    if g.0[0].is_zero() {
        roots.push(Rat::ZERO);
        while g.0.first().is_some_and(|c| c.is_zero()) {
            g.0.remove(0);
        }
    }
    if g.deg() < 1 {
        return Ok(roots);
    }
    // 重なった因数を 1 つずつにしてから（根は変わらない）
    let ints = integers(&g).filter(|v| zassenhaus::squarefree(v)).or_else(|| integers(&g.divrem(&gcd(&g, &g.deriv())).0.primitive().1)).unwrap_or_default();
    for (u, v) in zassenhaus::rational_roots(&ints, budget)? {
        roots.push(Rat::from_parts_signed(u, v));
    }
    roots.sort();
    Ok(roots)
}

/// ラグランジュの補間（点 xs で値 ys の、次数 xs.len() − 1 以下の多項式）
pub fn interpolate(xs: &[Rat], ys: &[Rat]) -> Poly {
    let mut acc = Poly::zero();
    for i in 0..xs.len() {
        let mut term = Poly::constant(ys[i].clone());
        for j in 0..xs.len() {
            if i != j {
                let lin = Poly::new(vec![-xs[j].clone(), Rat::ONE]);
                term = term.mul(&lin).scale(&(Rat::ONE / (xs[i].clone() - &xs[j])));
            }
        }
        acc = acc.add(&term);
    }
    acc
}

/// 因数分解の結果: 定数倍・(既約な原始多項式, 重なり)・分解しきれたか
#[derive(Debug, Clone)]
pub struct Factored {
    pub unit: Rat,
    pub factors: Vec<(Poly, u32)>,
    pub complete: bool,
}

/// 有理数の上の因数分解
pub fn factor(p: &Poly, budget: &Budget) -> Factored {
    let (unit, prim) = p.primitive();
    let mut factors: Vec<(Poly, u32)> = Vec::new();
    let mut complete = true;
    for (g, k) in squarefree(&prim) {
        let (_, g) = g.primitive();
        match zassenhaus::factor(&integers(&g).unwrap_or_default(), budget) {
            Ok(v) => factors.extend(v.into_iter().map(|f| (Poly::new(f.into_iter().map(Rat::from).collect()), k))),
            Err(_) => {
                complete = false;
                factors.push((g, k));
            }
        }
    }
    // 定数倍を合わせる: p = unit × ∏ f^k（f は原始）。原始にした分の比を unit に入れる
    let mut back = Poly::constant(Rat::ONE);
    for (f, k) in &factors {
        back = back.mul(&f.pow(*k));
    }
    let unit = if back.is_zero() { unit } else { p.lc() / back.lc() };
    factors.sort_by(|a, b| a.0.deg().cmp(&b.0.deg()).then(a.0.cmp(&b.0)));
    Factored { unit, factors, complete }
}

/// 部分分数（有理数の上）: num/den = 多項式の部分 + Σ a_{ij} / f_i^j（a は f_i より低い次数）
pub fn apart(num: &Poly, den: &Poly, budget: &Budget) -> Option<(Poly, Vec<(Poly, Poly, u32)>)> {
    let fac = factor(den, budget);
    if !fac.complete {
        return None;
    }
    apart_factored(num, den, &fac)
}

/// [`apart`] の、分母の因数分解 `fac` を渡す版（分解しきれていない因数があってもよい。その因数はそのまま分母に使う。IG1）
pub fn apart_factored(num: &Poly, den: &Poly, fac: &Factored) -> Option<(Poly, Vec<(Poly, Poly, u32)>)> {
    let (q, mut r) = num.divrem(den);
    r = r.scale(&(Rat::ONE / fac.unit.clone()));
    // den / unit = ∏ F_i（F_i = f_i^{k_i}）
    let parts: Vec<Poly> = fac.factors.iter().map(|(f, k)| f.pow(*k)).collect();
    let mut out = Vec::new();
    let mut rest_den = Poly::constant(Rat::ONE);
    for p in &parts {
        rest_den = rest_den.mul(p);
    }
    for (i, (f, k)) in fac.factors.iter().enumerate() {
        let fi = &parts[i];
        let g = rest_den.divrem(fi).0;
        // r / (fi g) = A/fi + B/g、A g + B fi = r
        let (one, s, t) = ext_gcd(fi, &g);
        if one.deg() != 0 {
            return None;
        }
        let a = t.mul(&r).divrem(fi).1;
        let b = r.sub(&a.mul(&g)).divrem(fi).0;
        // A / f^k を Σ a_j / f^j に（f で割っていく）
        let mut cur = a;
        for j in (1..=*k).rev() {
            let (qq, rr) = cur.divrem(f);
            if !rr.is_zero() {
                out.push((rr, f.clone(), j));
            }
            cur = qq;
        }
        let _ = s;
        r = b;
        rest_den = g;
    }
    out.reverse();
    Some((q, out))
}

/// Term を x の多項式に（係数は有理数）。多項式でなければ None
pub fn to_poly(t: &Term, x: &str) -> Option<Poly> {
    Some(match t {
        Term::Num(q) => Poly::constant(q.clone()),
        Term::Sym(s) if s == x => Poly::x(),
        Term::Add(v) => {
            let mut acc = Poly::zero();
            for a in v {
                acc = acc.add(&to_poly(a, x)?);
            }
            acc
        }
        Term::Mul(v) => {
            let mut acc = Poly::constant(Rat::ONE);
            for a in v {
                acc = acc.mul(&to_poly(a, x)?);
            }
            acc
        }
        Term::Pow(b, e) => {
            let k = e.as_rat().and_then(num::as_int).and_then(|k| u32::try_from(&k).ok())?;
            if k > 200 {
                return None;
            }
            to_poly(b, x)?.pow(k)
        }
        _ => return None,
    })
}

/// Term を x の有理関数 (分子, 分母) に。なれなければ None
pub fn to_rational(t: &Term, x: &str) -> Option<(Poly, Poly)> {
    Some(match t {
        Term::Num(_) | Term::Sym(_) => (to_poly(t, x)?, Poly::constant(Rat::ONE)),
        Term::Add(v) => {
            let (mut n, mut d) = (Poly::zero(), Poly::constant(Rat::ONE));
            for a in v {
                let (an, ad) = to_rational(a, x)?;
                n = n.mul(&ad).add(&an.mul(&d));
                d = d.mul(&ad);
            }
            (n, d)
        }
        Term::Mul(v) => {
            let (mut n, mut d) = (Poly::constant(Rat::ONE), Poly::constant(Rat::ONE));
            for a in v {
                let (an, ad) = to_rational(a, x)?;
                n = n.mul(&an);
                d = d.mul(&ad);
            }
            (n, d)
        }
        Term::Pow(b, e) => {
            let k = e.as_rat().and_then(num::as_int).and_then(|k| i64::try_from(&k).ok())?;
            if k.abs() > 200 {
                return None;
            }
            let (bn, bd) = to_rational(b, x)?;
            if k >= 0 {
                (bn.pow(k as u32), bd.pow(k as u32))
            } else {
                (bd.pow((-k) as u32), bn.pow((-k) as u32))
            }
        }
        _ => return None,
    })
}

/// 多項式を Term に
pub fn from_poly(p: &Poly, x: &str) -> Term {
    add(p.0.iter().enumerate().filter(|(_, c)| !c.is_zero()).map(|(k, c)| mul(vec![Term::Num(c.clone()), pow(Term::Sym(x.into()), Term::int(k as i64))])).collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 最大公約数は、係数の分母・大きさによらずモニックな 1 つ
    #[test]
    fn the_greatest_common_divisor_is_monic() {
        let p = |c: &[i64]| Poly::new(c.iter().map(|k| ri(*k)).collect());
        // g = x² − 3x + 5 を、互いに素な 2 つに掛ける
        let g = p(&[5, -3, 1]);
        let (a, b) = (p(&[1, 0, 7, 12, 3]).mul(&g), p(&[-2, 9, 0, 5]).mul(&g));
        let small = Rat::ONE / ri(360_360);
        assert_eq!(gcd(&a, &b), g);
        assert_eq!(gcd(&a.scale(&small), &b.scale(&-ri(77))), g);
        assert_eq!(gcd(&a, &Poly::zero()), a.monic());
        assert_eq!(gcd(&Poly::zero(), &b), b.monic());
        assert_eq!(gcd(&p(&[1, 1]), &p(&[1, 2])), Poly::constant(Rat::ONE));
    }
}
