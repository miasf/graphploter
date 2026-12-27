//! 標本の間に隠れた山・1 点だけの定義域を、動かしても落とさない（$y=e^{-(10^4(x-a))^2}$・$y=\sqrt{x-a}+\sqrt{a-x}$）。

#[path = "common/sets.rs"]
mod sets;

use sets::Sets;

/// 曲線の頂点（x の順。切れ目は None）
fn line(row: &str, a: f64) -> Vec<Option<[f64; 2]>> {
    Sets::new().slider("a", a).mesh(row).positions().chunks_exact(3).map(|p| (p[0].is_finite() && p[1].is_finite()).then_some([p[0] as f64, p[1] as f64])).collect()
}

/// 折れ線の x での高さ
fn height(line: &[Option<[f64; 2]>], x: f64) -> Option<f64> {
    line.windows(2).find_map(|w| match (w[0], w[1]) {
        (Some(p), Some(q)) if p[0] <= x && x <= q[0] => Some(if q[0] > p[0] { p[1] + (q[1] - p[1]) * (x - p[0]) / (q[0] - p[0]) } else { p[1].max(q[1]) }),
        _ => None,
    })
}

/// 高さ 1 の細い山が、どこにあっても見える。山から離れた所は平らなまま（三角の裾を作らない）
#[test]
fn a_narrow_peak_never_slips_through() {
    for row in ["y=e^(-(10^(4)(x-a))^(2))", "y=1/(1+10^(12)(x-a)^(2))", "y=max(0,1-10^(5)*abs(x-a))"] {
        for a in [-0.7, -0.3333, 0.0, 0.123, 0.41, 0.7, 2.718281828] {
            let c = line(row, a);
            let top = c.iter().flatten().filter(|p| (p[0] - a).abs() < 1e-4).map(|p| p[1]).fold(0.0, f64::max);
            assert!(top > 0.98 && top < 1.0 + 1e-6, "{row} a = {a}: 山の高さ {top}");
            for x in [a - 0.05, a - 0.004, a + 0.004, a + 0.05] {
                let y = height(&c, x).unwrap();
                assert!(y.abs() < 0.02, "{row} a = {a}: x = {x} で {y}");
            }
        }
    }
}

/// 向きを入れ替えた曲線 x = f(y) の山も
#[test]
fn a_sideways_peak() {
    let m = Sets::new().slider("a", 0.123).mesh("x=e^(-(10^(4)(y-a))^(2))");
    let top = m.positions().chunks_exact(3).map(|p| p[0]).filter(|v| v.is_finite()).fold(0.0, f32::max);
    assert!(top > 0.98, "{top}");
}

/// 値の跳ぶ所・極に、縦の線を足さない
#[test]
fn no_bridge_over_jumps_and_poles() {
    for (row, x) in [("y=floor(x-a)", 0.3), ("y=1/(x-a)", 0.3), ("y=abs(x-a)/(x-a)", 0.3)] {
        let c = line(row, 0.3);
        let joined = c.windows(2).any(|w| matches!((w[0], w[1]), (Some(p), Some(q)) if p[0] < x - 1e-6 && x + 1e-6 < q[0]));
        assert!(!joined, "{row}: 境目をまたいだ");
    }
}

/// 定義域が 1 点だけの曲線: どの a でも、その点が残る
#[test]
fn a_domain_of_one_point() {
    for a in [-2.0, -1.3, -0.1, 0.0, 0.1, 0.37, 0.7, 1.1, 1.3, 1.7, 2.9] {
        let c = line("y=sqrt(x-a)+sqrt(a-x)", a);
        let seen: Vec<_> = c.iter().flatten().collect();
        assert!(!seen.is_empty() && seen.iter().all(|p| (p[0] - a).abs() < 1e-6 && p[1].abs() < 1e-3), "a = {a}: {seen:?}");
    }
}
