//! 高い次元の投影の基準値（計画 ND の V01・V02・V05 と、正八胞体の頂点の像）。
//! 期待値は手計算。今までの方式（隠れた座標ごとに D / (D − h) を掛ける）が変わらないことも、ここで見張る

use graph_core::equation::{rot_dims, Space};
use graph_core::mesh::{project, Domain, NdShape};

const FAR: Domain = Domain { lo: [-1e6; 3], hi: [1e6; 3] };

fn space(dims: usize, turns: &[((usize, usize), f64)]) -> Space {
    let m = rot_dims(dims);
    let mut rotation = Vec::new();
    for i in 0..m {
        for j in i + 1..m {
            rotation.push(turns.iter().find(|t| t.0 == (i, j)).map_or(0.0, |t| t.1.to_radians()));
        }
    }
    Space { rotation, ..Space::basic(dims, [0, 1, 2], vec![0.0; dims]) }
}

/// 点の像（視点の後ろなら NaN）
fn image(s: &Space, dist: f64, points: &[&[f64]]) -> Vec<[f64; 3]> {
    let shape = NdShape { dims: s.dims, points: points.concat(), ..Default::default() };
    project(&shape, &s.view(dist), FAR).positions.chunks_exact(3).map(|p| [p[0] as f64, p[1] as f64, p[2] as f64]).collect()
}
fn near(got: [f64; 3], want: [f64; 3]) {
    assert!(got.iter().zip(want).all(|(a, b)| (a - b).abs() < 1e-6 * (1.0 + b.abs())), "{got:?} ≠ {want:?}");
}

#[test]
fn a_point_keeps_its_shown_coordinates_without_perspective() {
    let p: &[f64] = &[1.0, 2.0, 3.0, 2.0];
    near(image(&space(4, &[]), 0.0, &[p])[0], [1.0, 2.0, 3.0]);
    // 視点までの距離 4、奥行き 2 → 倍率 4 / (4 − 2)
    near(image(&space(4, &[]), 4.0, &[p])[0], [2.0, 4.0, 6.0]);
}

#[test]
fn a_point_of_three_dimensions_does_not_move_in_four() {
    for dist in [0.0, 0.5, 3.0, 4.0, 1e6] {
        near(image(&space(4, &[]), dist, &[&[1.0, 2.0, 3.0, 0.0]])[0], [1.0, 2.0, 3.0]);
    }
}

#[test]
fn the_earlier_perspective_multiplies_over_the_hidden_coordinates() {
    let x = |s: &Space, p: &[f64]| image(s, 3.0, &[p])[0][0];
    let four = space(4, &[]);
    for (h, want) in [(-2.0, 0.6), (0.0, 1.0), (2.0, 3.0)] {
        assert!((x(&four, &[1.0, 0.0, 0.0, h]) - want).abs() < 1e-6, "奥行き {h}");
    }
    assert!((x(&space(5, &[]), &[1.0, 0.0, 0.0, 2.0, 2.0]) - 9.0).abs() < 1e-5);
    assert!(x(&four, &[1.0, 0.0, 0.0, 3.0]).is_nan(), "視点の所の点は描かない");
}

/// 正八胞体の 16 頂点を 1 つの面で回した像の、違う位置の数と横の半幅
fn tesseract(pair: (usize, usize), deg: f64) -> (usize, f64) {
    let corners: Vec<[f64; 4]> = (0..16).map(|m| [0, 1, 2, 3].map(|k| if m >> k & 1 == 1 { 1.0 } else { -1.0 })).collect();
    let points: Vec<&[f64]> = corners.iter().map(|c| &c[..]).collect();
    let mut seen: Vec<[f64; 3]> = Vec::new();
    let mut half = 0.0f64;
    for p in image(&space(4, &[(pair, deg)]), 0.0, &points) {
        half = half.max(p.iter().fold(0.0, |s, c| s.max(c.abs())));
        if !seen.iter().any(|q| q.iter().zip(p).all(|(a, b)| (a - b).abs() < 1e-5)) {
            seen.push(p);
        }
    }
    (seen.len(), half)
}

#[test]
fn six_turns_of_the_tesseract() {
    for pair in [(0, 1), (0, 2), (1, 2)] {
        for deg in [0.0, 30.0, 45.0, 90.0] {
            assert_eq!(tesseract(pair, deg).0, 8, "{pair:?} {deg}°");
        }
    }
    for pair in [(0, 3), (1, 3), (2, 3)] {
        assert_eq!([0.0, 30.0, 45.0, 90.0].map(|deg| tesseract(pair, deg).0), [8, 16, 12, 8], "{pair:?}");
        // 影の半幅は |cos| + |sin|。45° では断面の半幅と同じになるので、30° も見る
        assert!((tesseract(pair, 30.0).1 - (3f64.sqrt() + 1.0) / 2.0).abs() < 1e-6);
        assert!((tesseract(pair, 45.0).1 - 2f64.sqrt()).abs() < 1e-6);
    }
}
