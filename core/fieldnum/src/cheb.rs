//! 1 つの区間の上の関数を、チェビシェフの点の値から補間する（文書 25 の FV11。関数の列の、前の段の表）。
//!
//! 区間 1 つぶんだけを扱う。区間の分け方・表の持ち方は使う側（`core/src/views/steps.rs`）が決める

/// 補間の点の数（15 次の多項式）
pub const N: usize = 16;

/// 区間 $[-1, 1]$ の点 $\cos\frac{(2j + 1)\pi}{2N}$（大きい順）
pub fn nodes() -> [f64; N] {
    std::array::from_fn(|j| ((2 * j + 1) as f64 * std::f64::consts::PI / (2 * N) as f64).cos())
}

/// [`nodes`] の値から、チェビシェフの多項式の係数 $f = \sum c_k T_k$
pub fn coefficients(values: &[f64; N]) -> [f64; N] {
    std::array::from_fn(|k| {
        let sum: f64 = values.iter().enumerate().map(|(j, v)| v * ((k * (2 * j + 1)) as f64 * std::f64::consts::PI / (2 * N) as f64).cos()).sum();
        sum * if k == 0 { 1.0 } else { 2.0 } / N as f64
    })
}

/// 係数の和 $\sum c_k T_k(t)$（$-1 \le t \le 1$。クレンショーの方法）
pub fn value(c: &[f64; N], t: f64) -> f64 {
    let (mut a, mut b) = (0.0, 0.0);
    for ck in c[1..].iter().rev() {
        (a, b) = (2.0 * t * a - b + ck, a);
    }
    t * a - b + c[0]
}

/// 補間が関数に追いついているか: 終わりの 3 つの係数が、いちばん大きい係数（か `floor`）の `tolerance` 倍より小さい
pub fn settled(c: &[f64; N], tolerance: f64, floor: f64) -> bool {
    let top = c.iter().fold(floor, |m, v| m.max(v.abs()));
    c[N - 3..].iter().all(|v| v.abs() <= tolerance * top)
}

/// 点の値を直線でつないだ値（折れ目・跳びのある、これ以上分けない区間）。両端の外は端の値
pub fn broken_line(nodes: &[f64; N], values: &[f64; N], t: f64) -> f64 {
    // 点は大きい順
    let k = nodes.partition_point(|x| *x > t);
    if k == 0 {
        return values[0];
    }
    if k == N {
        return values[N - 1];
    }
    let s = (nodes[k - 1] - t) / (nodes[k - 1] - nodes[k]);
    if s == 0.0 { values[k - 1] } else { values[k - 1] + s * (values[k] - values[k - 1]) }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn polynomials_come_back() {
        let f = |t: f64| 3.0 - t + 2.0 * t.powi(7) - 5.0 * t.powi(12);
        let c = coefficients(&nodes().map(f));
        assert!(settled(&c, 1e-14, 0.0));
        for k in 0..=20 {
            let t = -1.0 + 0.1 * k as f64;
            assert!((value(&c, t) - f(t)).abs() < 1e-13, "{t}");
        }
        // 係数は T₀ と T₁ だけ
        let c = coefficients(&nodes().map(|t| 4.0 + 2.0 * t));
        assert!((c[0] - 4.0).abs() < 1e-14 && (c[1] - 2.0).abs() < 1e-14 && c[2..].iter().all(|v| v.abs() < 1e-14));
    }

    #[test]
    fn kinks_and_fast_waves_are_not_settled() {
        assert!(settled(&coefficients(&nodes().map(f64::exp)), 1e-12, 0.0));
        assert!(!settled(&coefficients(&nodes().map(|t| (t - 0.2).abs())), 1e-12, 0.0));
        assert!(!settled(&coefficients(&nodes().map(|t| (20.0 * t).sin())), 1e-12, 0.0));
        // どこも 0 なら追いついている
        assert!(settled(&[0.0; N], 1e-12, 0.0));
    }

    #[test]
    fn lines_between_the_points() {
        let x = nodes();
        let v = x.map(|t| 2.0 * t + 1.0);
        for t in [-0.9, 0.0, 0.33, x[3]] {
            assert!((broken_line(&x, &v, t) - 2.0 * t - 1.0).abs() < 1e-14);
        }
        assert_eq!((broken_line(&x, &v, 1.0), broken_line(&x, &v, -1.0)), (v[0], v[N - 1]));
    }
}
