//! 平面の点を、同じ大きさの四角か六角のマスに分ける（文書 30 の DF2「マス目の数」）。
//!
//! - 四角: 横 `w`・縦 `h` のマス。マス (i, j) は、横が `at[0] + i·w` 以上 `at[0] + (i + 1)·w` 未満
//! - 六角: 角が上と下にある六角形。横の幅 `w`、段の間隔 `h`（正六角形なら `h = w√3/2`。軸の縮尺に合わせて伸ばせる）。
//!   奇数の段は横に半分ずれる。点は、中心のいちばん近いマスに入る

use std::collections::BTreeMap;

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Shape {
    Square,
    Hex,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Tiling {
    pub shape: Shape,
    /// 横の幅
    pub w: f64,
    /// 四角は縦の幅、六角は段の間隔
    pub h: f64,
    /// 四角はマス (0, 0) の左下、六角は (0, 0) の中心
    pub at: [f64; 2],
}

/// 0.3 ÷ 0.1 = 2.9999999999999996 のような丸めを直す
fn tidy(q: f64) -> f64 {
    if (q - q.round()).abs() < 1e-9 { q.round() } else { q }
}

impl Tiling {
    /// 点の入るマスの番号
    pub fn cell(&self, x: f64, y: f64) -> (i64, i64) {
        let (u, v) = (tidy((x - self.at[0]) / self.w), tidy((y - self.at[1]) / self.h));
        if self.shape == Shape::Square {
            return (u.floor() as i64, v.floor() as i64);
        }
        // 中心がいちばん近いマスは、上下 2 つの段のどちらか
        let near = |j: i64| {
            let odd = 0.5 * j.rem_euclid(2) as f64;
            let i = (u - odd).round();
            let (dx, dy) = (u - odd - i, v - j as f64);
            ((i as i64, j), dx * dx + 0.75 * dy * dy)
        };
        let (a, b) = (near(v.floor() as i64), near(v.floor() as i64 + 1));
        if b.1 < a.1 { b.0 } else { a.0 }
    }

    /// マスの角（左まわり）
    pub fn corners(&self, (i, j): (i64, i64)) -> Vec<[f64; 2]> {
        let put = |u: f64, v: f64| [self.at[0] + u * self.w, self.at[1] + v * self.h];
        let (u, v) = (i as f64, j as f64);
        match self.shape {
            Shape::Square => vec![put(u, v), put(u + 1.0, v), put(u + 1.0, v + 1.0), put(u, v + 1.0)],
            Shape::Hex => {
                let u = u + 0.5 * j.rem_euclid(2) as f64;
                let (a, b) = (1.0 / 3.0, 2.0 / 3.0);
                vec![put(u, v - b), put(u + 0.5, v - a), put(u + 0.5, v + a), put(u, v + b), put(u - 0.5, v + a), put(u - 0.5, v - a)]
            }
        }
    }

    /// 点のあるマスと、その点の番号（マスは番号の順、点は並びの順）
    pub fn sort(&self, xs: &[f64], ys: &[f64]) -> BTreeMap<(i64, i64), Vec<usize>> {
        let mut out: BTreeMap<(i64, i64), Vec<usize>> = BTreeMap::new();
        for (k, (x, y)) in xs.iter().zip(ys).enumerate() {
            out.entry(self.cell(*x, *y)).or_default().push(k);
        }
        out
    }
}

/// `v`（正）に近い、きりのよい数 1・2・5 × 10ᵏ（正の有限の数でなければ 1）
pub fn nice(v: f64) -> f64 {
    if !(v > 0.0 && v.is_finite()) {
        return 1.0;
    }
    let k = v.log10().floor();
    let m = v / 10f64.powf(k);
    let n = if m < 1.5 { 1 } else if m < 3.5 { 2 } else if m < 7.5 { 5 } else { 10 };
    // 書いた数 0.05 と、ちょうど同じ値にする
    format!("{n}e{k}").parse().unwrap_or(1.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn squares_are_half_open() {
        let t = Tiling { shape: Shape::Square, w: 0.1, h: 2.0, at: [0.0, 0.0] };
        assert_eq!(t.cell(0.3, -0.5), (3, -1));
        assert_eq!(t.cell(0.0, 2.0), (0, 1));
        assert_eq!(t.cell(-0.01, 1.99), (-1, 0));
        let c = t.corners((3, -1));
        assert!((c[2][0] - 0.4).abs() < 1e-12 && c[2][1] == 0.0);
        // 整数を真ん中にしたマス
        let t = Tiling { shape: Shape::Square, w: 1.0, h: 1.0, at: [-0.5, -0.5] };
        assert_eq!(t.cell(3.0, 0.49), (3, 0));
    }

    #[test]
    fn hexagons_hold_the_nearest_center() {
        let t = Tiling { shape: Shape::Hex, w: 1.0, h: 3f64.sqrt() / 2.0, at: [0.0, 0.0] };
        assert_eq!(t.cell(0.0, 0.0), (0, 0));
        assert_eq!(t.cell(0.5, t.h), (0, 1));
        assert_eq!(t.cell(-0.5, -t.h), (-1, -1));
        // 上の角 (0, 1/√3) のすぐ下は中、すぐ上は外
        let top = 1.0 / 3f64.sqrt();
        assert_eq!(t.cell(0.0, top - 1e-6), (0, 0));
        assert_ne!(t.cell(0.0, top + 1e-6), (0, 0));
        // 正六角形: 角は中心から同じ遠さ、面積は (√3/2) w²
        let c = t.corners((2, 3));
        let area: f64 = (0..6).map(|k| 0.5 * (c[k][0] * c[(k + 1) % 6][1] - c[(k + 1) % 6][0] * c[k][1])).sum();
        assert!((area - 3f64.sqrt() / 2.0).abs() < 1e-12);
        assert!(c.iter().all(|p| ((p[0] - 2.5).hypot(p[1] - 3.0 * t.h) - top).abs() < 1e-12));
        // どの点も、入ったマスの中にある
        for k in 0..500 {
            let (x, y) = ((k as f64 * 0.377).sin() * 4.0, (k as f64 * 0.731).cos() * 4.0);
            let c = t.corners(t.cell(x, y));
            assert!((0..6).all(|k| {
                let (a, b) = (c[k], c[(k + 1) % 6]);
                (b[0] - a[0]) * (y - a[1]) - (b[1] - a[1]) * (x - a[0]) >= -1e-9
            }));
        }
    }

    #[test]
    fn points_are_counted_once() {
        let xs: Vec<f64> = (0..100).map(|k| k as f64 / 10.0).collect();
        for shape in [Shape::Square, Shape::Hex] {
            let cells = Tiling { shape, w: 1.0, h: 1.0, at: [0.0, 0.0] }.sort(&xs, &xs);
            assert_eq!(cells.values().map(Vec::len).sum::<usize>(), 100);
        }
        let cells = Tiling { shape: Shape::Square, w: 1.0, h: 1.0, at: [0.0, 0.0] }.sort(&xs, &xs);
        assert!(cells.len() == 10 && cells.values().all(|v| v.len() == 10));
    }

    #[test]
    fn nice_numbers() {
        for (v, want) in [(0.27, 0.2), (0.04, 0.05), (1.2, 1.0), (8.0, 10.0), (0.36, 0.5), (430.0, 500.0), (0.0, 1.0)] {
            assert_eq!(nice(v), want, "{v}");
        }
    }
}
