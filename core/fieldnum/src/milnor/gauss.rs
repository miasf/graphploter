//! 2 つの輪のまつわり数の積分
//! $\frac1{4\pi}\oint\oint\frac{(p-q)\cdot(dp\times dq)}{\lvert p-q\rvert^3}$。
//!
//! 折れ線どうしでは、辺の組ごとの積分が、向きつきの立体角（球面の四角形の面積）になるので、刻みによらず正確に足せる。
//! 図の交わりを数える [`crate::links::linking`] とは別の計算で、2 つの答えを突き合わせるために使う

fn sub(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
fn dot(a: [f64; 3], b: [f64; 3]) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
fn cross(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}

/// 三角形の、原点から見た向きつきの立体角
fn seen(a: [f64; 3], b: [f64; 3], c: [f64; 3]) -> f64 {
    let (x, y, z) = (dot(a, a).sqrt(), dot(b, b).sqrt(), dot(c, c).sqrt());
    2.0 * dot(a, cross(b, c)).atan2(x * y * z + dot(a, b) * z + dot(b, c) * x + dot(c, a) * y)
}

/// まつわり数の積分の値（丸めない。整数に近いはず）
pub fn integral(a: &[[f64; 3]], b: &[[f64; 3]]) -> f64 {
    let mut total = 0.0;
    for i in 0..a.len() {
        let (p, q) = (a[i], a[(i + 1) % a.len()]);
        for j in 0..b.len() {
            let (s, t) = (b[j], b[(j + 1) % b.len()]);
            // 差の点 b − a の動く平行四辺形を、原点から見た大きさ
            let (k, l, m, n) = (sub(s, p), sub(s, q), sub(t, q), sub(t, p));
            total += seen(k, l, m) + seen(k, m, n);
        }
    }
    total / (2.0 * std::f64::consts::TAU)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::links::{link, linking, projected, Poly2};

    #[test]
    fn same_as_counting_crossings() {
        let one = [1.0, 0.0];
        for (terms, expected) in [
            (vec![(1, 1, one)], 1),
            (vec![(2, 0, one), (0, 2, one)], 1),
            (vec![(2, 0, one), (0, 4, [-1.0, 0.0])], 2),
            (vec![(0, 2, one), (2, 1, [-1.0, 0.0])], 2),
            (vec![(4, 0, one), (0, 6, one)], 6),
        ] {
            let l = link(&Poly2::new(&terms), 0.8, &|| false).unwrap();
            let p = projected(&l, 0.8).1;
            let v = integral(&p[0], &p[1]);
            assert!((v - expected as f64).abs() < 1e-6, "{terms:?}: {v}");
            assert_eq!(linking(&p[0], &p[1]), Some(expected));
            // 片方の向きを逆にすると、符号が替わる
            let back: Vec<[f64; 3]> = p[1].iter().rev().copied().collect();
            assert!((integral(&p[0], &back) + expected as f64).abs() < 1e-6);
        }
    }

    /// 積分の式をそのまま刻んで足した値と、符号まで同じ
    #[test]
    fn the_formula_itself() {
        let n = 400;
        let at = |k: usize| std::f64::consts::TAU * k as f64 / n as f64;
        let a: Vec<[f64; 3]> = (0..n).map(|k| [at(k).cos(), at(k).sin(), 0.0]).collect();
        let b: Vec<[f64; 3]> = (0..n).map(|k| [1.0 + at(k).cos(), 0.0, at(k).sin()]).collect();
        let step = |l: &[[f64; 3]], k: usize| { let (p, q) = (l[(k + n - 1) % n], l[(k + 1) % n]); sub(q, p).map(|v| 0.5 * v) };
        let mut s = 0.0;
        for i in 0..n {
            for j in 0..n {
                let d = sub(a[i], b[j]);
                s += dot(d, cross(step(&a, i), step(&b, j))) / dot(d, d).powf(1.5);
            }
        }
        s /= 2.0 * std::f64::consts::TAU;
        assert!((s.abs() - 1.0).abs() < 1e-3 && (integral(&a, &b) - s).abs() < 1e-3, "{s} {}", integral(&a, &b));
    }

    #[test]
    fn far_apart_circles_are_not_linked() {
        let ring = |x: f64| -> Vec<[f64; 3]> { (0..40).map(|k| { let t = std::f64::consts::TAU * k as f64 / 40.0; [x + t.cos(), t.sin(), 0.3 * (2.0 * t).cos()] }).collect() };
        assert!(integral(&ring(0.0), &ring(5.0)).abs() < 1e-9);
    }
}
