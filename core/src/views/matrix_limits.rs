//! 有理数の行列のべきの極限 $\lim_{n\to\infty}A^{pn+q}$ を、分数のまま決める。
//!
//! 固有多項式を $(\lambda-1)^mh(\lambda)$（$h(1)\ne0$）と分ける。$A^n$ が収束するのは、$h$ の根が全部 $\lvert\lambda\rvert<1$ で、
//! $(A-I)h(A)=O$（固有値 1 に重なりのある細胞が無い）のときで、極限は固有値 1 の空間への射影 $h(A)/h(1)$（$m=0$ なら $O$）。
//! 収束しないときは、成分のどれかに極限が無い

use crate::exact::num::Rat;
use crate::exact::poly::{self, Poly};
use crate::exact::Budget;

fn product(a: &[Rat], b: &[Rat], n: usize) -> Vec<Rat> {
    let mut out = vec![Rat::ZERO; n * n];
    for i in 0..n {
        for k in (0..n).filter(|k| !a[i * n + k].is_zero()) {
            for j in 0..n {
                out[i * n + j] += a[i * n + k].clone() * &b[k * n + j];
            }
        }
    }
    out
}

/// 多項式に行列を入れた値（ホーナー法）
fn at(p: &Poly, a: &[Rat], n: usize) -> Vec<Rat> {
    let mut out = vec![Rat::ZERO; n * n];
    for c in p.0.iter().rev() {
        out = product(&out, a, n);
        for i in 0..n {
            out[i * n + i] += c;
        }
    }
    out
}

/// $\lim_{n\to\infty}A^n$（行ごとの成分）。収束しなければ `Some(None)`、決められなければ None
pub(crate) fn power(a: &[Rat], n: usize) -> Option<Option<Vec<Rat>>> {
    let rows: Vec<Vec<Rat>> = a.chunks(n).map(<[Rat]>::to_vec).collect();
    let chi = crate::exact::eigen::char_poly(&rows);
    let parts = poly::factor(&chi, &Budget::new(crate::exact::DEFAULT_WORK));
    if !parts.complete {
        return None;
    }
    let one = Poly::new(vec![-Rat::ONE, Rat::ONE]);
    let (mut rest, mut stays) = (Poly::constant(Rat::ONE), false);
    for (f, k) in &parts.factors {
        if f.monic() == one {
            stays = true;
            continue;
        }
        let far = crate::exact::matfun::roots(f)?.iter().map(|z| z.0.hypot(z.1)).fold(0.0, f64::max);
        // 1 次の因数の根は分数のまま。ほかは、1 に近すぎれば（1 の累乗根は 1 そのもの）大きさで決めない
        let inside = if f.deg() == 1 {
            let r = f.coefficient(0) / f.coefficient(1);
            r < Rat::ONE && r > -Rat::ONE
        } else if (far - 1.0).abs() > 1e-9 {
            far < 1.0
        } else if on_circle(f) {
            false
        } else {
            return None;
        };
        if !inside {
            return Some(None);
        }
        rest = rest.mul(&f.pow(*k));
    }
    if !stays {
        return Some(Some(vec![Rat::ZERO; n * n]));
    }
    let h = at(&rest, a, n);
    if product(a, &h, n) != h {
        return Some(None);
    }
    let by = rest.eval(&Rat::ONE);
    Some(Some(h.into_iter().map(|v| v / &by).collect()))
}

/// 1 の累乗根の多項式か（$\lambda^k-1$ を割り切る k がある）
fn on_circle(f: &Poly) -> bool {
    let d = f.deg() as usize;
    // φ(k) = d となる k は 2d² + 2 より小さい
    (1..=2 * d * d + 2).any(|k| {
        let mut c = vec![Rat::ZERO; k + 1];
        c[0] = -Rat::ONE;
        c[k] = Rat::ONE;
        Poly::new(c).divrem(f).1.is_zero()
    })
}
