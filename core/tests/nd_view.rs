//! 高い次元の投影の基準値（計画 ND の V01・V02・V05 と、正八胞体の頂点の像）。
//! 期待値は手計算。今までの方式（隠れた座標ごとに D / (D − h) を掛ける）が変わらないことも、ここで見張る

use graph_core::equation::{rot_dims, set_world, Space, World};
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

fn unit(n: usize) -> Vec<Vec<f64>> {
    (0..n).map(|i| (0..n).map(|j| (i == j) as u8 as f64).collect()).collect()
}

/// 世界の見方では奥行きの 1 座標だけが倍率を決める（強さ 40%・半幅 2 → 距離 6.25）
#[test]
fn one_depth_ignores_the_other_hidden_coordinates() {
    let five = space(5, &[]);
    let x = |p: &[f64], dist: f64| {
        set_world(Some(World { turn: unit(5), depth: 3, dist, ..Default::default() }));
        image(&five, 0.0, &[p])[0][0]
    };
    // w = 1・w₂ = 1、距離 4: 4/3 倍（隠れた座標ごとに掛ける今までの方式では 16/9 倍）
    assert!((x(&[1.0, 0.0, 0.0, 1.0, 1.0], 4.0) - 4.0 / 3.0).abs() < 1e-6);
    // 奥行きでない座標を変えても、倍率は同じ
    assert!([-3.0, 0.0, 2.5, 100.0].iter().all(|&h| (x(&[1.0, 0.0, 0.0, 1.0, h], 4.0) - 4.0 / 3.0).abs() < 1e-6));
    assert!((x(&[1.0, 0.0, 0.0, 2.0, 0.0], 6.25) - 25.0 / 17.0).abs() < 1e-6);
    assert!((x(&[1.0, 0.0, 0.0, -2.0, 0.0], 6.25) - 25.0 / 33.0).abs() < 1e-6);
    set_world(None);
    assert!((image(&five, 4.0, &[&[1.0, 0.0, 0.0, 1.0, 1.0]])[0][0] - 16.0 / 9.0).abs() < 1e-6);
}

/// 行の回転の中心がずれていても、世界の回転はその後に原点のまわりで掛かる: y = W (c + R (p − c))
#[test]
fn the_world_turns_after_the_row() {
    let mut row = space(4, &[]);
    row.rotation[0] = 90f64.to_radians(); // xy
    row.center[0] = 1.0;
    // p = (2, 0, 0, 0) → 行の回転で (1, 1, 0, 0) → 世界の xw 90° で x = −w = 0・w = x = 1
    let mut turn = unit(4);
    (turn[0][0], turn[0][3], turn[3][0], turn[3][3]) = (0.0, -1.0, 1.0, 0.0);
    set_world(Some(World { turn, depth: 3, dist: 0.0, ..Default::default() }));
    let q = image(&row, 0.0, &[&[2.0, 0.0, 0.0, 0.0]])[0];
    set_world(None);
    assert!(q[0].abs() < 1e-6 && (q[1] - 1.0).abs() < 1e-6 && q[2].abs() < 1e-6, "{q:?}");
}

/// 視点を動かす: 基準点を w に 2 動かすと、w = 2 の点が倍率 1・w = 0 の点が 4/(4 + 2)。x に 1 動かすと、像は −1 ずれてから広がる
#[test]
fn the_eye_moves_and_the_points_stay() {
    let x = |p: &[f64], at: &[f64]| {
        set_world(Some(World { turn: unit(4), depth: 3, dist: 4.0, at: at.to_vec(), ..Default::default() }));
        let q = image(&space(4, &[]), 0.0, &[p])[0][0];
        set_world(None);
        q
    };
    assert!((x(&[1.0, 0.0, 0.0, 2.0], &[0.0, 0.0, 0.0, 2.0]) - 1.0).abs() < 1e-6);
    assert!((x(&[1.0, 0.0, 0.0, 0.0], &[0.0, 0.0, 0.0, 2.0]) - 2.0 / 3.0).abs() < 1e-6);
    assert!((x(&[3.0, 0.0, 0.0, 2.0], &[1.0]) - 4.0).abs() < 1e-6);
}

/// 複素数の関数のグラフの頂点 (Re z, Im z, Re f, Im f)。札の［本体と同じ向き］（web の complexBody.test.ts）と同じ点・同じ答え
#[test]
fn vertices_of_complex_graphs() {
    let quarter = |i: usize, j: usize, s: f64| {
        let mut m = unit(4);
        (m[i][i], m[i][j], m[j][i], m[j][j]) = (0.0, -s, s, 0.0);
        m
    };
    let half_pi = std::f64::consts::FRAC_PI_2;
    let cases: [([f64; 4], Vec<Vec<f64>>, f64, [f64; 3]); 5] = [
        // z = 1 + i の z² = 2i: 世界の xw 90°、距離 4 → 4/3 倍
        ([1.0, 1.0, 0.0, 2.0], quarter(0, 3, 1.0), 0.0, [-2.0, 1.0, 0.0]),
        ([1.0, 1.0, 0.0, 2.0], quarter(0, 3, 1.0), 4.0, [-8.0 / 3.0, 4.0 / 3.0, 0.0]),
        ([1.0, 1.0, 0.0, 2.0], quarter(2, 3, 1.0), 0.0, [1.0, 1.0, -2.0]),
        // z = iπ/2 の e^z = i、z = −1 の √z = i
        ([0.0, half_pi, 0.0, 1.0], quarter(1, 3, 1.0), 0.0, [0.0, -1.0, 0.0]),
        ([-1.0, 0.0, 0.0, 1.0], quarter(0, 3, -1.0), 0.0, [1.0, 0.0, 0.0]),
    ];
    for (p, turn, dist, want) in cases {
        set_world(Some(World { turn, depth: 3, dist, ..Default::default() }));
        let q = image(&space(4, &[]), 0.0, &[&p])[0];
        set_world(None);
        near(q, want);
    }
}

/// 世界と一緒に回る箱: w の範囲で線が切れ、切れ目は透視の後でも境目の上
#[test]
fn the_box_cuts_in_the_world() {
    let inf = f64::INFINITY;
    let range = vec![(-inf, inf), (-inf, inf), (-inf, inf), (-1.0, 1.0)];
    set_world(Some(World { turn: unit(4), depth: 3, dist: 4.0, range, ..Default::default() }));
    // (x, 0, 0, x) の x = −3〜3: w = ±1 で切れ、像の x は 1·4/3 と −1·4/5
    let q = image(&space(4, &[]), 0.0, &[&[-3.0, 0.0, 0.0, -3.0], &[3.0, 0.0, 0.0, 3.0]]);
    set_world(None);
    let xs: Vec<f64> = q.iter().map(|p| p[0]).filter(|x| x.is_finite()).collect();
    assert!(xs.len() == 2 && (xs[0] + 0.8).abs() < 1e-6 && (xs[1] - 4.0 / 3.0).abs() < 1e-6, "{xs:?}");
}

/// 面も同じ箱で切る: (u, v, 0, u) の |u|, |v| ≤ 3 を |w| ≤ 1 で切ると、像の面積は 2 × 6
#[test]
fn the_box_cuts_surfaces_too() {
    let inf = f64::INFINITY;
    let at = [-3.0, 0.5, 3.0];
    let points = at.iter().flat_map(|&v| at.iter().flat_map(move |&u| [u, v, 0.0, u])).collect();
    let shape = NdShape { dims: 4, points, grid: Some((3, vec![0.0; 18])), ..Default::default() };
    set_world(Some(World { turn: unit(4), depth: 3, dist: 0.0, range: vec![(-inf, inf), (-inf, inf), (-inf, inf), (-1.0, 1.0)], ..Default::default() }));
    let m = project(&shape, &space(4, &[]).view(0.0), FAR);
    set_world(None);
    let p = |i: u32| [m.positions[3 * i as usize] as f64, m.positions[3 * i as usize + 1] as f64];
    let area: f64 = m.indices.chunks_exact(3).map(|t| {
        let (a, b, c) = (p(t[0]), p(t[1]), p(t[2]));
        ((b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0])) / 2.0
    }).sum();
    assert!((area - 12.0).abs() < 1e-4, "{area}");
    assert!(m.indices.iter().all(|&i| p(i)[0].abs() <= 1.0 + 1e-6));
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
