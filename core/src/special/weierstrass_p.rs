//! ワイエルシュトラスの $\wp(z)$ と $\wp'(z)$（格子 $\omega_1(\mathbb Z+\tau\mathbb Z)$）。
//!
//! 定義 $\frac1{z^2}+\sum_{\omega\ne0}\left(\frac1{(z-\omega)^2}-\frac1{\omega^2}\right)$ は $1/N^2$ でしか近づかないので、テータ関数の比で計算する
//! （$v=\pi z/\omega_1$、ノーム $q=e^{i\pi\tau}$）:
//!
//! $$\wp=\left(\frac\pi{\omega_1}\right)^2\left[\left(\theta_2\theta_3\frac{\theta_4(v)}{\theta_1(v)}\right)^2-\frac{\theta_2^4+\theta_3^4}3\right],\quad
//! \wp'=-2\left(\frac\pi{\omega_1}\right)^3(\theta_2\theta_3\theta_4)^2\frac{\theta_2(v)\theta_3(v)\theta_4(v)}{\theta_1(v)^3}$$
//!
//! 先に基底を $|\operatorname{Re}\tau|\le\frac12,\ |\tau|\ge1$ に取り直し（$|q|\le e^{-\pi\sqrt3/2}=0.066$）、$z$ を格子で原点の近くへ移すので、
//! 項は 5 つで f64 の丸めまで正しい

use num_complex::Complex64 as C;
use std::cell::Cell;
use std::f64::consts::PI;

const TERMS: usize = 5;
const I: C = C::new(0.0, 1.0);

/// 格子ごとの係数（$z$ を動かす間は使い回す）
#[derive(Clone, Copy)]
struct Lattice {
    key: [C; 2],
    w: C,
    tau: C,
    /// $q^{n(n+1)}$・$q^{n^2}$
    odd: [C; TERMS],
    even: [C; TERMS],
    /// $\theta_2,\theta_3,\theta_4$ の 0 での値（$\theta_2$ は $q^{1/4}$ を除く）
    at0: [C; 3],
}

thread_local! {
    static LAST: Cell<Option<Lattice>> = const { Cell::new(None) };
}

fn lattice(w1: C, tau: C) -> Option<Lattice> {
    if let Some(l) = LAST.with(Cell::get).filter(|l| l.key == [w1, tau]) {
        return Some(l);
    }
    let (mut w, mut t) = (w1, tau);
    if !(t.im != 0.0 && t.re.is_finite() && t.im.is_finite() && w.norm() > 0.0 && w.norm().is_finite()) {
        return None;
    }
    if t.im < 0.0 {
        t = -t;
    }
    for _ in 0..500 {
        t -= t.re.round();
        if t.norm() >= 1.0 - 1e-15 {
            break;
        }
        // (ω, τω) → (τω, −ω)
        w *= t;
        t = -1.0 / t;
    }
    let q = |e: usize| (I * PI * t * e as f64).exp();
    let odd = std::array::from_fn(|n| q(n * n + n));
    let even = std::array::from_fn(|n| q(n * n));
    let mut l = Lattice { key: [w1, tau], w, tau: t, odd, even, at0: [C::new(0.0, 0.0); 3] };
    let [_, a, b, c] = l.theta(C::new(0.0, 0.0));
    l.at0 = [a, b, c];
    LAST.with(|x| x.set(Some(l)));
    Some(l)
}

impl Lattice {
    /// $\theta_1,\theta_2$（$q^{1/4}$ を除く）と $\theta_3,\theta_4$
    fn theta(&self, v: C) -> [C; 4] {
        let mut t = [C::new(0.0, 0.0), C::new(0.0, 0.0), C::new(1.0, 0.0), C::new(1.0, 0.0)];
        for n in 0..TERMS {
            let sign = if n % 2 == 0 { 1.0 } else { -1.0 };
            let u = v * (2 * n + 1) as f64;
            // 指数の小さい q の項では、大きい sin・cos と掛けて 0·∞ にならないように
            if self.odd[n].norm() > 0.0 {
                t[0] += 2.0 * sign * self.odd[n] * u.sin();
                t[1] += 2.0 * self.odd[n] * u.cos();
            }
            if n > 0 && self.even[n].norm() > 0.0 {
                let c = 2.0 * self.even[n] * (v * (2 * n) as f64).cos();
                t[2] += c;
                t[3] += sign * c;
            }
        }
        t
    }

    /// 原点の近くへ移した $v=\pi z/\omega_1$。格子の点なら None
    fn angle(&self, z: C) -> Option<C> {
        let u = z / self.w;
        let u = u - (u.im / self.tau.im).round() * self.tau;
        let u = C::new(u.re - u.re.round(), u.im);
        (u.norm() > 1e-300).then_some(u * PI)
    }
}

/// 丸めだけの虚部は 0 に
fn tidy(v: C) -> C {
    let small = 1e-14 * v.norm();
    C::new(if v.re.abs() < small { 0.0 } else { v.re }, if v.im.abs() < small { 0.0 } else { v.im })
}

/// $\wp(z)$。基底は $\omega_1,\tau\omega_1$
pub fn weierstrass_p(z: C, w1: C, tau: C) -> C {
    let Some(l) = lattice(w1, tau) else { return C::new(f64::NAN, f64::NAN) };
    let Some(v) = l.angle(z) else { return C::new(f64::INFINITY, 0.0) };
    let [t1, _, _, t4] = l.theta(v);
    let [a, b, _] = l.at0;
    let r = a * b * t4 / t1;
    let k = PI / l.w;
    // θ₂⁴ の q^{1/4} の分は q
    let q = (I * PI * l.tau).exp();
    tidy(k * k * (r * r - (q * a.powi(4) + b.powi(4)) / 3.0))
}

/// $\wp'(z)$
pub fn weierstrass_p_prime(z: C, w1: C, tau: C) -> C {
    let Some(l) = lattice(w1, tau) else { return C::new(f64::NAN, f64::NAN) };
    let Some(v) = l.angle(z) else { return C::new(f64::INFINITY, 0.0) };
    let [t1, t2, t3, t4] = l.theta(v);
    let [a, b, c] = l.at0;
    let k = PI / l.w;
    let p = a * b * c;
    tidy(-2.0 * k * k * k * p * p * t2 * t3 * t4 / (t1 * t1 * t1))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 横に先に足した定義の和（$\sum_n\pi^2/\sin^2\pi(u+n\tau)$）と比べる
    #[test]
    fn agrees_with_the_definition() {
        let lattices = [(C::new(1.0, 0.0), I), (C::new(1.0, 0.0), C::new(1.0 / 3.0, 2.0)), (C::new(2.0, 0.0), C::new(0.5, 0.75f64.sqrt())), (C::new(1.0, 2.0), C::new(5.3, 0.2)), (C::new(1.0, 0.0), C::new(0.2, -1.5))];
        for (w, t) in lattices {
            for z in [C::new(0.3, 0.2), C::new(0.77, -1.4), C::new(0.01, 0.5)] {
                let (mut s, mut d) = (C::new(-1.0 / 3.0, 0.0), C::new(0.0, 0.0));
                for n in -120i32..=120 {
                    let x = PI * (z / w + n as f64 * t);
                    let a = 1.0 / x.sin();
                    if a.norm() > 0.0 && a.re.is_finite() {
                        s += a * a;
                        d += x.cos() * a * a * a;
                    }
                    if n != 0 {
                        let b = 1.0 / (PI * n as f64 * t).sin();
                        if b.re.is_finite() {
                            s -= b * b;
                        }
                    }
                }
                let k = PI / w;
                let (p, q) = (weierstrass_p(z, w, t), weierstrass_p_prime(z, w, t));
                assert!((p - k * k * s).norm() < 1e-11 * (1.0 + p.norm()), "℘({z}; {w}, {t}): {p} と {}", k * k * s);
                assert!((q + 2.0 * k * k * k * d).norm() < 1e-11 * (1.0 + q.norm()), "℘′({z}; {w}, {t})");
            }
        }
    }
}
