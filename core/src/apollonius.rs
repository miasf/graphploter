//! アポロニウスのガスケット（`docs/plan-fractal-hyperbolic.md` の Y2）。
//!
//! 互いに接する 4 つの円から始め、3 つの円が囲む隙間に、3 つ全部に接する円を入れる、をくり返す。
//! 円は曲率 $k = \pm 1/r$（外の円は負）と中心の複素数 $z$ で持つ。デカルトの円の定理
//! $k_4 = k_1 + k_2 + k_3 \pm 2\sqrt{k_1 k_2 + k_2 k_3 + k_3 k_1}$ の 2 つの根の和から、隙間 $(a, b, c)$ の反対側の円 $d$ が分かっていれば、
//! 新しい円は $k' = 2(k_a + k_b + k_c) - k_d$、$k' z' = 2(k_a z_a + k_b z_b + k_c z_c) - k_d z_d$（複素数のデカルトの定理）。
//! 平方根を使わないので、曲率が整数の例は、何段でも整数のまま。

use num_complex::Complex64 as C;

/// 円（曲率 k。外の円は負。中心 z）
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Circle {
    pub k: f64,
    pub z: C,
}

impl Circle {
    pub fn radius(&self) -> f64 {
        1.0 / self.k.abs()
    }
}

/// 円の数の上限
pub const MAX_CIRCLES: usize = 100_000;

/// 初めの 4 つの円: 外の円（曲率 k1 < 0、中心 0）と、その中の 2 つ（k2・k3）と、3 つに接する 4 つ目（大きい方の根）
pub fn start(k1: f64, k2: f64, k3: f64) -> Result<[Circle; 4], String> {
    if !(k1 < 0.0) || !(k2 > 0.0) || !(k3 > 0.0) {
        return Err("apollonius(k₁, k₂, k₃, n) の k₁ は外の円の曲率（負）、k₂・k₃ は中の円の曲率（正）にしてください".into());
    }
    let (r1, r2, r3) = (-1.0 / k1, 1.0 / k2, 1.0 / k3);
    if r2 + r3 > r1 + 1e-12 * r1 || r2 >= r1 || r3 >= r1 {
        return Err("中の 2 つの円が外の円に入りません（|k₁| より大きい曲率にし、半径の和を外の円の半径以下に）".into());
    }
    let disc = k1 * k2 + k2 * k3 + k3 * k1;
    if disc < -1e-12 {
        return Err("この 3 つの曲率では、互いに接する円になりません".into());
    }
    let c1 = Circle { k: k1, z: C::new(0.0, 0.0) };
    // 外の円（中心 0）に内側から接し、2 つ目（x 軸の上の z2）に外から接する半径 r の円の中心（上半分の方）。
    // 2 つの円の交点と同じ計算（平方根の判別式が 0 に近い例でも桁落ちしない）
    let a = r1 - r2;
    let z2 = C::new(a, 0.0);
    let touching = |r: f64| -> C {
        let (d1, d2) = (r1 - r, r2 + r);
        let x = (d1 * d1 - d2 * d2 + a * a) / (2.0 * a);
        // 3 つの中心が一直線に並ぶ（y = 0）とき、d1² − x² は丸めの分だけ残り、平方根で 10⁻⁸ に増える。丸めの大きさ以下は 0 にする
        let y2 = d1 * d1 - x * x;
        C::new(x, if y2 <= 1e-15 * r1 * r1 { 0.0 } else { y2.sqrt() })
    };
    let c2 = Circle { k: k2, z: z2 };
    let c3 = Circle { k: k3, z: touching(r3) };
    // 4 つ目（大きい方の根）は、外の円と 2 つ目に接する 2 つの位置（上下）のうち、3 つ目に接する方
    let k4 = k1 + k2 + k3 + 2.0 * disc.max(0.0).sqrt();
    let up = touching(1.0 / k4);
    let c4 = [up, up.conj()]
        .into_iter()
        .map(|z| Circle { k: k4, z })
        .min_by(|a, b| gap(a, &c3).total_cmp(&gap(b, &c3)))
        .unwrap_or(Circle { k: k4, z: up });
    Ok([c1, c2, c3, c4])
}

/// 2 つの円が接しているときのずれ（中心の距離と、半径の和（片方が外の円なら差）の差）
pub fn gap(a: &Circle, b: &Circle) -> f64 {
    let d = (a.z - b.z).norm();
    let want = if a.k < 0.0 || b.k < 0.0 { (a.radius() - b.radius()).abs() } else { a.radius() + b.radius() };
    (d - want).abs()
}

/// 深さ n までのガスケットの円（初めの 4 つを含む）と、各段で増えた円の番号の範囲。
/// 半径が `min_radius` より小さい円は入れず、その隙間はそれ以上埋めない。円が [`MAX_CIRCLES`] を超えたらエラー
pub fn gasket(k1: f64, k2: f64, k3: f64, depth: usize, min_radius: f64) -> Result<(Vec<Circle>, Vec<std::ops::Range<usize>>), String> {
    let first = start(k1, k2, k3)?;
    let mut circles: Vec<Circle> = first.to_vec();
    let mut levels = vec![0..4];
    // 隙間: 囲む 3 つの円と、反対側の円（番号）
    let mut gaps: Vec<([usize; 3], usize)> = vec![([1, 2, 3], 0), ([0, 2, 3], 1), ([0, 1, 3], 2), ([0, 1, 2], 3)];
    for _ in 0..depth {
        let from = circles.len();
        let mut next = Vec::with_capacity(gaps.len() * 3);
        for ([a, b, c], d) in gaps {
            let (ca, cb, cc, cd) = (circles[a], circles[b], circles[c], circles[d]);
            let k = 2.0 * (ca.k + cb.k + cc.k) - cd.k;
            let kz = 2.0 * (ca.z * ca.k + cb.z * cb.k + cc.z * cc.k) - cd.z * cd.k;
            let e = Circle { k, z: kz / k };
            if !(k > 0.0) || e.radius() < min_radius || !e.z.re.is_finite() {
                continue;
            }
            if circles.len() >= MAX_CIRCLES {
                return Err(format!("円が多すぎます（{MAX_CIRCLES} 個まで。n を小さく）"));
            }
            let i = circles.len();
            circles.push(e);
            next.extend([([a, b, i], c), ([a, c, i], b), ([b, c, i], a)]);
        }
        levels.push(from..circles.len());
        gaps = next;
        if gaps.is_empty() {
            break;
        }
    }
    Ok((circles, levels))
}

/// 円の線の点の列（円ごとに閉じた折れ線、間に NaN）。点の数は半径に応じて（外の円の半径で 256、最低 16）
pub fn outline(circles: &[Circle]) -> Vec<[f64; 3]> {
    let outer = circles.iter().map(Circle::radius).fold(0.0, f64::max).max(f64::MIN_POSITIVE);
    let mut pts = Vec::new();
    for c in circles {
        let r = c.radius();
        let n = ((256.0 * r / outer).ceil() as usize).max(16);
        for j in 0..=n {
            let t = std::f64::consts::TAU * j as f64 / n as f64;
            pts.push([c.z.re + r * t.cos(), c.z.im + r * t.sin(), 0.0]);
        }
        pts.push([f64::NAN; 3]);
    }
    pts.pop();
    pts
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn integral_example_starts_with_three() {
        let [_, _, c3, c4] = start(-1.0, 2.0, 2.0).unwrap();
        assert!((c3.k - 2.0).abs() < 1e-12 && (c4.k - 3.0).abs() < 1e-12, "{c3:?} {c4:?}");
        assert!((c4.z.norm() - 2.0 / 3.0).abs() < 1e-12, "{c4:?}");
    }
}
