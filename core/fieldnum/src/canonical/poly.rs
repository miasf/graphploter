//! 体の上の 1 変数の多項式（係数の並び。低い次数から、最後の係数は 0 でない。0 は空）。

use super::{Euclid, Field, Fp, Ring};

/// 体 F の上の多項式の環
pub struct Polys<'a, F>(pub &'a F);

/// 上の 0 の係数を落とす
pub fn trim<F: Ring>(f: &F, mut p: Vec<F::E>) -> Vec<F::E> {
    while p.last().is_some_and(|c| f.is_zero(c)) {
        p.pop();
    }
    p
}

impl<F: Field> Ring for Polys<'_, F> {
    type E = Vec<F::E>;
    fn zero(&self) -> Vec<F::E> {
        Vec::new()
    }
    fn one(&self) -> Vec<F::E> {
        vec![self.0.one()]
    }
    fn add(&self, a: &Vec<F::E>, b: &Vec<F::E>) -> Vec<F::E> {
        let zero = self.0.zero();
        trim(self.0, (0..a.len().max(b.len())).map(|k| self.0.add(a.get(k).unwrap_or(&zero), b.get(k).unwrap_or(&zero))).collect())
    }
    fn neg(&self, a: &Vec<F::E>) -> Vec<F::E> {
        a.iter().map(|c| self.0.neg(c)).collect()
    }
    fn mul(&self, a: &Vec<F::E>, b: &Vec<F::E>) -> Vec<F::E> {
        if a.is_empty() || b.is_empty() {
            return Vec::new();
        }
        let mut out = vec![self.0.zero(); a.len() + b.len() - 1];
        for (i, x) in a.iter().enumerate().filter(|(_, x)| !self.0.is_zero(x)) {
            for (j, y) in b.iter().enumerate() {
                out[i + j] = self.0.add(&out[i + j], &self.0.mul(x, y));
            }
        }
        out
    }
    fn stopped(&self) -> bool {
        self.0.stopped()
    }
}

impl<F: Field> Euclid for Polys<'_, F> {
    fn divrem(&self, a: &Vec<F::E>, b: &Vec<F::E>) -> (Vec<F::E>, Vec<F::E>) {
        divrem(self.0, a, b)
    }
    fn smaller(&self, a: &Vec<F::E>, b: &Vec<F::E>) -> bool {
        a.len() < b.len()
    }
    fn unit(&self, a: &Vec<F::E>) -> (Vec<F::E>, Vec<F::E>) {
        let lead = a[a.len() - 1].clone();
        (vec![self.0.inv(&lead)], vec![lead])
    }
}

/// 割り算 $a = qb + r$（$b\ne0$）
pub fn divrem<F: Field>(f: &F, a: &[F::E], b: &[F::E]) -> (Vec<F::E>, Vec<F::E>) {
    let mut r = a.to_vec();
    if a.len() < b.len() {
        return (Vec::new(), r);
    }
    let inv = f.inv(&b[b.len() - 1]);
    let mut q = vec![f.zero(); a.len() - b.len() + 1];
    for k in (0..q.len()).rev() {
        let c = f.mul(&r[k + b.len() - 1], &inv);
        if !f.is_zero(&c) {
            for (j, y) in b.iter().enumerate() {
                r[k + j] = f.sub(&r[k + j], &f.mul(&c, y));
            }
        }
        q[k] = c;
    }
    (trim(f, q), trim(f, r))
}

/// 最高次の係数を 1 に（0 は 0 のまま）
pub fn monic<F: Field>(f: &F, p: &[F::E]) -> Vec<F::E> {
    let Some(lead) = p.last() else { return Vec::new() };
    let inv = f.inv(lead);
    p.iter().map(|c| f.mul(c, &inv)).collect()
}

/// 最大公約数（モニック）
pub fn gcd<F: Field>(f: &F, a: &[F::E], b: &[F::E]) -> Vec<F::E> {
    let (mut a, mut b) = (a.to_vec(), b.to_vec());
    while !b.is_empty() {
        let r = divrem(f, &a, &b).1;
        a = b;
        b = r;
    }
    monic(f, &a)
}

/// 最小公倍数（モニック。どちらも 0 でない）
pub fn lcm<F: Field>(f: &F, a: &[F::E], b: &[F::E]) -> Vec<F::E> {
    let g = gcd(f, a, b);
    monic(f, &Polys(f).mul(&divrem(f, a, &g).0, &b.to_vec()))
}

pub fn eval<F: Ring>(f: &F, p: &[F::E], x: &F::E) -> F::E {
    p.iter().rev().fold(f.zero(), |s, c| f.add(&f.mul(&s, x), c))
}

/// $t^k$ を m で割った余り（くり返し 2 乗。k はいくら大きくてもよい）。$A^k=r(A)$ に使う
pub fn power_mod<F: Field>(f: &F, k: u64, m: &[F::E]) -> Vec<F::E> {
    let r = Polys(f);
    let mut out = divrem(f, &r.one(), m).1;
    let mut base = divrem(f, &[f.zero(), f.one()], m).1;
    let mut k = k;
    while k > 0 {
        if k & 1 == 1 {
            out = divrem(f, &r.mul(&out, &base), m).1;
        }
        k >>= 1;
        if k > 0 {
            base = divrem(f, &r.mul(&base, &base), m).1;
        }
    }
    out
}

/// $p(A)=O$・$p(0)\ne0$ のとき $A^{-1}=q(A)$ となる q（$p(t)=p(0)+t\,s(t)$ から $q=-s/p(0)$）。$p(0)=0$ なら None
pub fn inverse_polynomial<F: Field>(f: &F, p: &[F::E]) -> Option<Vec<F::E>> {
    let c = p.first().filter(|c| !f.is_zero(c))?;
    let k = f.neg(&f.inv(c));
    Some(p[1..].iter().map(|c| f.mul(c, &k)).collect())
}

/// $\mathbb F_p$ の根と重複度（根を全部試すので、p が小さいとき）
pub fn roots_mod_p(f: &Fp, p: &[u64]) -> Vec<(u64, usize)> {
    let mut rest = p.to_vec();
    let mut out = Vec::new();
    for x in 0..f.0 {
        let mut k = 0;
        while rest.len() > 1 && eval(f, &rest, &x) == 0 {
            rest = divrem(f, &rest, &[f.neg(&x), 1]).0;
            k += 1;
        }
        if k > 0 {
            out.push((x, k));
        }
    }
    out
}
