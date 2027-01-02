//! 段のある式の、1 点だけの値の見分け。

/// 点 `x` の値 `y` から、どちらかの側へ段（跳び）で離れるか。`near` から `reach` まで離れながら、値が `gap` より違う所を探し、
/// 間を二分で詰めても違いが残れば段。なめらかに下りる山（$\frac1{1+10^{20}x^2}$）では、詰めると違いが小さくなる
pub(crate) fn leaves_by_a_step(f: impl Fn(f64) -> f64, x: f64, y: f64, near: f64, reach: f64, gap: f64) -> bool {
    [-1.0, 1.0].into_iter().any(|side| {
        let (mut inner, mut r) = (near, near);
        while r < reach {
            r *= 4.0;
            if (f(x + side * r) - y).abs() > gap {
                let (mut a, mut b) = (inner, r);
                for _ in 0..50 {
                    let m = 0.5 * (a + b);
                    if (f(x + side * m) - y).abs() > gap { b = m } else { a = m }
                }
                return (f(x + side * b) - f(x + side * a)).abs() > 0.5 * gap;
            }
            inner = r;
        }
        false
    })
}
