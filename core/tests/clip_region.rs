//! 式で決める表示範囲（`clip_region.rs`）の基準値。期待値は手計算。
//! トーラス T: (√(x² + y²) − 3)² + z² ≤ 1（芯の円の半径 3・管の半径 1）

use graph_core::clip_region::{clip_region_box, clip_region_coords, clip_region_cut, clip_region_frame, clip_region_marks, read_region, set_region, Region};
use graph_core::equation::{rot_dims, set_world, Space, World};
use graph_core::mesh::{project, Domain, Mesh, NdShape};
use std::f64::consts::PI;

const BOX: Domain = Domain { lo: [-10.0; 3], hi: [10.0; 3] };
const TORUS: &str = "(sqrt(x^2+y^2)-3)^2+z^2 <= 1";
const TORUS4: &str = "(sqrt(x^2+y^2)-2)^2+(sqrt(z^2+w^2)-2)^2 <= 1";

fn region(text: &str) -> Region {
    Region::parse(text, &Default::default()).unwrap_or_else(|e| panic!("{text}: {e}"))
}
fn with_region<T>(text: &str, f: impl FnOnce() -> T) -> T {
    read_region(text, "", "", &[]).unwrap_or_else(|e| panic!("{text}: {e}"));
    let out = f();
    set_region(None);
    out
}
fn space(dims: usize, axes: [usize; 3], turns: &[((usize, usize), f64)], center: &[(usize, f64)]) -> Space {
    let m = rot_dims(dims);
    let mut rotation = Vec::new();
    for i in 0..m {
        for j in i + 1..m {
            rotation.push(turns.iter().find(|t| t.0 == (i, j)).map_or(0.0, |t| t.1.to_radians()));
        }
    }
    let mut s = Space { rotation, ..Space::basic(dims, axes, vec![0.0; dims]) };
    center.iter().for_each(|&(k, v)| s.center[k] = v);
    s
}
fn plain(dims: usize) -> Space {
    space(dims, [0, 1, 2], &[], &[])
}
fn at(m: &Mesh, k: usize) -> [f64; 3] {
    [0, 1, 2].map(|a| m.positions[3 * k + a] as f64)
}
/// 線の、つながった部分ごとの点
fn runs(m: &Mesh) -> Vec<Vec<[f64; 3]>> {
    let pts: Vec<_> = (0..m.positions.len() / 3).map(|k| at(m, k)).collect();
    pts.split(|p| p[0].is_nan()).filter(|r| !r.is_empty()).map(|r| r.to_vec()).collect()
}
fn curve(s: &Space, points: Vec<f64>) -> Vec<Vec<[f64; 3]>> {
    let shape = NdShape { dims: s.dims, points, ..Default::default() };
    runs(&project(&shape, &s.view(0.0), BOX))
}
/// (u, v) の格子 m × m の面
fn surface(s: &Space, m: usize, u: (f64, f64), v: (f64, f64), f: impl Fn(f64, f64) -> Vec<f64>) -> Mesh {
    let step = |r: (f64, f64), k: usize| r.0 + (r.1 - r.0) * k as f64 / (m - 1) as f64;
    let points = (0..m).flat_map(|j| (0..m).flat_map(|i| f(step(u, i), step(v, j))).collect::<Vec<_>>()).collect();
    let shape = NdShape { dims: s.dims, points, grid: Some((m, vec![0.0; 2 * m * m])), ..Default::default() };
    project(&shape, &s.view(0.0), BOX)
}
fn triangle(m: &Mesh, t: &[u32]) -> f64 {
    let [a, b, c] = [t[0], t[1], t[2]].map(|v| at(m, v as usize));
    let (p, q) = ([0, 1, 2].map(|k| b[k] - a[k]), [0, 1, 2].map(|k| c[k] - a[k]));
    (0..3).map(|k| p[(k + 1) % 3] * q[(k + 2) % 3] - p[(k + 2) % 3] * q[(k + 1) % 3]).map(|v| v * v).sum::<f64>().sqrt() / 2.0
}
fn area(m: &Mesh) -> f64 {
    m.indices.chunks_exact(3).map(|t| triangle(m, t)).sum()
}
fn used(m: &Mesh) -> Vec<[f64; 3]> {
    m.indices.iter().map(|&v| at(m, v as usize)).collect()
}
fn torus(p: [f64; 3]) -> f64 {
    (p[0].hypot(p[1]) - 3.0).powi(2) + p[2] * p[2] - 1.0
}
fn close(a: f64, b: f64, e: f64) -> bool {
    (a - b).abs() <= e
}

/// (t, 0, 0) は −4 ≤ t ≤ −2 と 2 ≤ t ≤ 4 の 2 本。端の 2 点しか無い（両方とも外側の）線分でも
#[test]
fn a_line_through_the_torus_leaves_two_pieces() {
    for n in [1usize, 2, 7, 40] {
        let pts = (0..=n).flat_map(|k| [-9.0 + 18.0 * k as f64 / n as f64, 0.0, 0.0]).collect();
        let r = with_region(TORUS, || curve(&plain(3), pts));
        assert_eq!(r.len(), 2, "{n}: {r:?}");
        for (piece, (a, b)) in r.iter().zip([(-4.0, -2.0), (2.0, 4.0)]) {
            assert!(close(piece[0][0], a, 1e-6) && close(piece[piece.len() - 1][0], b, 1e-6), "{n}: {piece:?}");
            assert!(torus(piece[0]).abs() < 1e-5);
        }
    }
}

/// 両端が内側（x = ±3）でも、途中の穴（|x| < 2）は外
#[test]
fn both_ends_inside_but_the_middle_outside() {
    let r = with_region(TORUS, || curve(&plain(3), vec![-3.0, 0.0, 0.0, 3.0, 0.0, 0.0]));
    assert_eq!(r.len(), 2, "{r:?}");
    assert!(close(r[0][1][0], -2.0, 1e-6) && close(r[1][0][0], 2.0, 1e-6));
    // 狭いすき間: |x| ≥ 0.01 の外側だけ（長さ 0.02 の穴）
    let r = with_region("x^2 >= 0.0001", || curve(&plain(3), vec![-3.0, 0.0, 0.0, 3.0, 0.0, 0.0]));
    assert!(r.len() == 2 && close(r[0][1][0], -0.01, 1e-6), "{r:?}");
}

/// 点は内側だけ: 原点は消え、(3, 0, 0) は残る。切れ目で隔てた点の並びでも
#[test]
fn points_outside_vanish() {
    let nan = f64::NAN;
    assert!(with_region(TORUS, || curve(&plain(3), vec![0.0; 3])).is_empty());
    assert_eq!(with_region(TORUS, || curve(&plain(3), vec![3.0, 0.0, 0.0])), [vec![[3.0, 0.0, 0.0]]]);
    let r = with_region(TORUS, || curve(&plain(3), vec![0.0, 0.0, 0.0, nan, nan, nan, 0.0, 3.0, 0.5, nan, nan, nan, 9.0, 0.0, 0.0]));
    assert_eq!(r, [vec![[0.0, 3.0, 0.5]]]);
    // 境目の点は ≤ なら内側、< なら外側
    assert_eq!(with_region("x <= 1", || curve(&plain(3), vec![1.0, 0.0, 0.0])).len(), 1);
    assert_eq!(with_region("x < 1", || curve(&plain(3), vec![1.0, 0.0, 0.0])).len(), 0);
}

/// 平面 z = 0 は内半径 2・外半径 4 の円環。面積 π(16 − 4) = 12π。はじめの格子が粗くても
#[test]
fn a_plane_becomes_an_annulus() {
    for m in [2usize, 9, 60] {
        let mesh = with_region(TORUS, || surface(&plain(3), m, (-5.0, 5.0), (-5.0, 5.0), |u, v| vec![u, v, 0.0]));
        assert!(close(area(&mesh), 12.0 * PI, 0.02), "{m}: {}", area(&mesh));
        for p in used(&mesh) {
            let r = p[0].hypot(p[1]);
            assert!((2.0 - 1e-5..=4.0 + 1e-5).contains(&r), "{m}: {p:?}");
        }
        assert!(watertight(&mesh, |p| close(torus(p), 0.0, 1e-4)), "{m}");
        assert!(mesh.lod.is_empty());
    }
}

/// 1 つの三角形だけの辺が、全部境目の上にある（切り直した三角形の間にすき間が無い）
fn watertight(m: &Mesh, on_edge: impl Fn([f64; 3]) -> bool) -> bool {
    let mut count = std::collections::HashMap::new();
    for t in m.indices.chunks_exact(3) {
        for e in 0..3 {
            let (a, b) = (t[e], t[(e + 1) % 3]);
            *count.entry((a.min(b), a.max(b))).or_insert(0) += 1;
        }
    }
    count.iter().all(|(&(a, b), &n)| n == 2 || n == 1 && on_edge(at(m, a as usize)) && on_edge(at(m, b as usize)))
}

/// 球面 x² + y² + z² = 9 との交わりは帯: (r − 3)² + z² ≤ 1、r² + z² = 9 → 18 − 6r ≤ 1 → r ≥ 17/6 → |z| ≤ √35/6。
/// 球面の帯の面積は 2π · 3 · (2 · √35/6) = 2π√35
#[test]
fn a_sphere_becomes_a_band() {
    let m = with_region(TORUS, || surface(&plain(3), 80, (0.0, 2.0 * PI), (0.0, PI), |u, v| vec![3.0 * v.sin() * u.cos(), 3.0 * v.sin() * u.sin(), 3.0 * v.cos()]));
    assert!(close(area(&m), 2.0 * PI * 35f64.sqrt(), 0.1), "{}", area(&m));
    let top = used(&m).iter().fold(0.0f64, |s, p| s.max(p[2].abs()));
    assert!(close(top, 35f64.sqrt() / 6.0, 2e-3), "{top}");
}

/// 球・円柱: 直線 (t, 1, 0) は x² + 1 ≤ 4 → |t| ≤ √3。平面 z = 5 は、球（半径 2）では空、円柱（半径 2）では面積 4π
#[test]
fn a_ball_and_a_cylinder() {
    let line = || curve(&plain(3), vec![-9.0, 1.0, 0.0, 9.0, 1.0, 0.0]);
    for text in ["x^2+y^2+z^2 <= 4", "x^2+y^2 <= 4"] {
        let r = with_region(text, line);
        assert!(r.len() == 1 && close(r[0][0][0], -(3f64.sqrt()), 1e-6) && close(r[0][1][0], 3f64.sqrt(), 1e-6), "{r:?}");
    }
    let plane = || area(&surface(&plain(3), 5, (-5.0, 5.0), (-5.0, 5.0), |u, v| vec![u, v, 5.0]));
    assert_eq!(with_region("x^2+y^2+z^2 <= 4", plane), 0.0);
    assert!(close(with_region("x^2+y^2 <= 4", plane), 4.0 * PI, 0.01));
}

/// かつ・または: 半円板 2π・離れた 2 枚の円板 2π・交わった 2 本の帯（|x| ≤ 1 または |y| ≤ 1）
#[test]
fn conditions_combine() {
    let plane = || area(&surface(&plain(3), 6, (-5.0, 5.0), (-5.0, 5.0), |u, v| vec![u, v, 0.0]));
    for (text, want) in [
        ("x^2+y^2 <= 4 ∧ x >= 0", 2.0 * PI),
        ("x^2+y^2 <= 4, x > 0", 2.0 * PI),
        ("(x-2)^2+y^2 <= 1 ∨ (x+2)^2+y^2 < 1", 2.0 * PI),
        ("-1 <= x <= 1 ∨ -1 <= y <= 1", 36.0),
        ("¬(x^2+y^2 < 4)", 100.0 - 4.0 * PI),
        ("abs(x)+abs(y) <= 2", 8.0),
    ] {
        let got = with_region(text, plane);
        assert!(close(got, want, 0.02), "{text}: {got} ≠ {want}");
    }
}

/// 空の範囲・全部入る範囲
#[test]
fn an_empty_region_and_a_whole_one() {
    let line = || curve(&plain(3), vec![-3.0, 1.0, 0.0, 3.0, 1.0, 0.0]);
    let plane = || surface(&plain(3), 9, (-1.0, 1.0), (-1.0, 1.0), |u, v| vec![u, v, 0.0]);
    for empty in ["x^2+y^2 <= -1", "x < 0 ∧ x > 0"] {
        assert!(with_region(empty, line).is_empty(), "{empty}");
        assert!(with_region(empty, plane).indices.is_empty(), "{empty}");
    }
    assert!(with_region("x^2+y^2 <= -1", || clip_region_box(&[-5.0; 3], &[5.0; 3])).is_empty());
    assert_eq!(with_region("x^2+y^2 <= 100", line), line());
    let (cut, free) = (with_region("x^2+y^2 <= 100", plane), plane());
    assert!(cut.positions == free.positions && cut.indices == free.indices);
}

/// スライダー a の入った範囲: 半径 a の球で切った直線は |t| ≤ a。使った名前を返す
#[test]
fn a_slider_in_the_region() {
    for a in [0.5, 1.0, 2.75] {
        assert_eq!(read_region("x^2+y^2+z^2 <= a^2", "", "a,b", &[a, 0.0, 7.0, 0.0]).unwrap(), "a");
        let r = curve(&plain(3), vec![-9.0, 0.0, 0.0, 9.0, 0.0, 0.0]);
        assert!(r.len() == 1 && close(r[0][0][0], -a, 1e-6) && close(r[0][1][0], a, 1e-6), "{a}: {r:?}");
    }
    set_region(None);
}

/// ほかの行の関数・集合の定義を使える
#[test]
fn definitions_of_other_rows() {
    let line = || curve(&plain(3), vec![-9.0, 0.0, 0.0, 9.0, 0.0, 0.0]);
    for (text, defs) in [("f(x,y) <= 4", "f(x,y)=x^2+y^2"), ("(x,y) ∈ D", "D=⦃(x,y)∣x^2+y^2<=4⦄")] {
        read_region(text, defs, "", &[]).unwrap_or_else(|e| panic!("{text}: {e}"));
        let r = line();
        set_region(None);
        assert!(r.len() == 1 && close(r[0][0][0], -2.0, 1e-6), "{text}: {r:?}");
    }
}

#[test]
fn unreadable_regions_say_so() {
    for text in ["x^2+y^2 = 4", "x^2+y^2", "q <= 1", "x <=", "∃t ∈ ℝ, x <= t"] {
        assert!(read_region(text, "", "", &[]).is_err(), "{text}");
    }
    assert_eq!(read_region("", "", "", &[]).unwrap(), "");
}

/// 画面の 3 本が x, y, z でなくても、条件の x, y, z, w は元の座標
#[test]
fn the_region_reads_the_coordinates_not_the_screen() {
    // 画面 = (w, x, z)。点 (x, y, z, w) = (0, 0, 0, t) は、w ≤ 1 で t ≤ 1
    let s = space(4, [3, 0, 2], &[], &[]);
    let r = with_region("w <= 1 ∧ x <= 5", || curve(&s, vec![0.0, 0.0, 0.0, -3.0, 0.0, 0.0, 0.0, 3.0]));
    assert!(r.len() == 1 && close(r[0][1][0], 1.0, 1e-6), "{r:?}");
    // 見えていない y での条件
    let r = with_region("y >= 0", || curve(&s, vec![0.0, -3.0, 0.0, -3.0, 0.0, 3.0, 0.0, 3.0]));
    assert!(r.len() == 1 && close(r[0][0][0], 0.0, 1e-6) && close(r[0][1][0], 3.0, 1e-6), "{r:?}");
}

/// 行の回転の後の座標で切る。中心 (1, 0, 0) のまわりに xy を 90° 回すと (t, 0, 0) → (1, t − 1, 0)。
/// x² + y² ≤ 4 → |t − 1| ≤ √3。画面の像は (1, t − 1, 0)
#[test]
fn the_row_turns_first_even_off_center() {
    let s = space(3, [0, 1, 2], &[((0, 1), 90.0)], &[(0, 1.0)]);
    for world in [false, true] {
        let r = with_region("x^2+y^2 <= 4", || {
            // 世界の xy の −90°: (X, Y) → (Y, −X)。範囲は世界と一緒に回るので、残る所は同じ
            let mut turn: Vec<Vec<f64>> = (0..5).map(|i| (0..5).map(|j| (i == j) as u8 as f64).collect()).collect();
            (turn[0][0], turn[0][1], turn[1][0], turn[1][1]) = (0.0, 1.0, -1.0, 0.0);
            set_world(world.then(|| World { turn, depth: 3, dist: 0.0, ..Default::default() }));
            let r = curve(&s, vec![-9.0, 0.0, 0.0, 9.0, 0.0, 0.0]);
            set_world(None);
            r
        });
        let h = 3f64.sqrt();
        let want = if world { [[-h, -1.0], [h, -1.0]] } else { [[1.0, -h], [1.0, h]] };
        assert!(r.len() == 1 && (0..2).all(|e| (0..2).all(|k| close(r[0][e][k], want[e][k], 1e-6))), "{world}: {r:?}");
    }
}

fn turned(pair: (usize, usize), deg: f64) -> Vec<Vec<f64>> {
    space(5, [0, 1, 2], &[(pair, deg)], &[]).rotation_matrix().unwrap_or_else(|| (0..5).map(|i| (0..5).map(|j| (i == j) as u8 as f64).collect()).collect())
}

/// 4 次元の球 x² + y² + z² + w² ≤ 4: 平面 (u, 0, 0, v) は半径 2 の円板。世界を xw で回した正射影は、面積が |cos| 倍の楕円
#[test]
fn a_ball_in_four_dimensions_turns_with_the_world() {
    // 画面 = (x, w, z)、見えない y へ回す: 面 (u, 0, 0, v) を xy で回すと、横だけが cos 倍
    let s = space(4, [0, 3, 2], &[], &[]);
    for deg in [0.0, 30.0, 60.0] {
        let m = with_region("x^2+y^2+z^2+w^2 <= 4", || {
            set_world(Some(World { turn: turned((0, 1), deg), depth: 1, dist: 0.0, ..Default::default() }));
            let m = surface(&s, 9, (-3.0, 3.0), (-3.0, 3.0), |u, v| vec![u, 0.0, 0.0, v]);
            set_world(None);
            m
        });
        let c = deg.to_radians().cos();
        assert!(close(area(&m), 4.0 * PI * c, 0.01), "{deg}: {}", area(&m));
        assert!(used(&m).iter().all(|p| (p[0] / c).hypot(p[1]) <= 2.0 + 1e-5));
    }
}

/// 透視でも、境目は写す前の座標で決まる: (t, 0, 0, t) を球で切ると |t| ≤ √2、像は t/(1 − t/D)
#[test]
fn perspective_does_not_move_the_edge() {
    let (d, h) = (4.0, 2f64.sqrt());
    let r = with_region("x^2+y^2+z^2+w^2 <= 4", || {
        set_world(Some(World { turn: turned((0, 1), 0.0), depth: 3, dist: d, ..Default::default() }));
        let r = curve(&plain(4), vec![-3.0, 0.0, 0.0, -3.0, 3.0, 0.0, 0.0, 3.0]);
        set_world(None);
        r
    });
    assert!(r.len() == 1 && close(r[0][0][0], -h / (1.0 + h / d), 1e-6) && close(r[0][1][0], h / (1.0 - h / d), 1e-6), "{r:?}");
}

/// 4 次元のトーラス (√(x²+y²) − 2)² + (√(z²+w²) − 2)² ≤ 1。
/// 直線 (t, 0, 2, 0) は 1 ≤ |t| ≤ 3。平面 (u, v, 2, 0) は円環で π(9 − 1) = 8π。平面 (u, v, 0, 0) は 4 > 1 なので空
#[test]
fn a_torus_in_four_dimensions() {
    let r = with_region(TORUS4, || curve(&plain(4), vec![-9.0, 0.0, 2.0, 0.0, 9.0, 0.0, 2.0, 0.0]));
    let ends: Vec<f64> = r.iter().flat_map(|p| [p[0][0], p[p.len() - 1][0]]).collect();
    assert!(ends.len() == 4 && ends.iter().zip([-3.0, -1.0, 1.0, 3.0]).all(|(a, b)| close(*a, b, 1e-6)), "{r:?}");
    let plane = |z: f64| with_region(TORUS4, || area(&surface(&plain(4), 7, (-5.0, 5.0), (-5.0, 5.0), |u, v| vec![u, v, z, 0.0])));
    assert!(close(plane(2.0), 8.0 * PI, 0.02), "{}", plane(2.0));
    assert_eq!(plane(0.0), 0.0);
}

/// 範囲を境目に持つ面（球の範囲の、同じ半径の球面）は、欠けずに残る。開いた範囲（<）なら全部消える
#[test]
fn a_surface_on_the_edge() {
    let sphere = || area(&surface(&plain(3), 40, (0.0, 2.0 * PI), (0.0, PI), |u, v| vec![2.0 * v.sin() * u.cos(), 2.0 * v.sin() * u.sin(), 2.0 * v.cos()]));
    let whole = sphere();
    assert!(close(with_region("x^2+y^2+z^2 <= 4", sphere), whole, 1e-3 * whole));
}

/// 詰めた箱: トーラスは [−4, 4]² × [−1, 1] を含み、余りは 5% 以内（体積で）
#[test]
fn the_tight_box() {
    for (text, half, from) in [
        (TORUS, vec![4.0, 4.0, 1.0], 10.0),
        (TORUS, vec![4.0, 4.0, 1.0], 300.0),
        ("x^2+y^2+z^2 <= 4", vec![2.0; 3], 10.0),
        ("x^2+y^2+z^2+w^2 <= 4", vec![2.0; 4], 10.0),
        (TORUS4, vec![3.0; 4], 5.0),
        ("x^2+y^2 <= 4", vec![2.0, 2.0, 5.0], 5.0),
    ] {
        let n = half.len();
        let b = region(text).tight_box(&vec![-from; n], &vec![from; n]).unwrap_or_else(|| panic!("{text}: 空"));
        assert!(b.tight, "{text}");
        for k in 0..n {
            assert!(b.lo[k] <= -half[k] && b.hi[k] >= half[k], "{text}: {b:?} が範囲を含まない");
        }
        let ratio: f64 = (0..n).map(|k| (b.hi[k] - b.lo[k]) / (2.0 * half[k])).product();
        assert!(ratio <= 1.05, "{text}: {ratio} {b:?}");
    }
    // 真ん中に無い範囲と、直方体からはみ出る範囲
    let b = region("(x-3)^2+(y+1)^2 <= 1").tight_box(&[-3.5, -10.0, -1.0], &[3.5, 10.0, 1.0]).unwrap();
    assert!(b.hi[0] == 3.5 && close(b.lo[0], 2.0, 0.02) && close(b.lo[1], -2.0, 0.02) && close(b.hi[1], 0.0, 0.02), "{b:?}");
}

/// 枠の線分の、端の点が全部境目の上にあり、長さの合計が手計算と合う
fn frame_length(text: &str, lo: &[f64], hi: &[f64], on_edge: impl Fn(&[f64]) -> bool) -> f64 {
    let n = lo.len();
    let f = region(text).frame(lo, hi);
    assert!(f.len() % (2 * n) == 0);
    f.chunks_exact(n).for_each(|p| assert!(on_edge(p), "{text}: {p:?}"));
    f.chunks_exact(2 * n).map(|s| (0..n).map(|k| (s[k] - s[n + k]).powi(2)).sum::<f64>().sqrt()).sum()
}

/// トーラスの枠: z = 0 の 2 つの円（半径 2 と 4）と、x = 0・y = 0 の 2 つずつの円（半径 1）→ 2π(2 + 4) + 4 · 2π = 20π。
/// 球は 3 つの大円。円柱（半径 2・|z| ≤ 5）は、真ん中と上下の円 3 つと、x = 0・y = 0 の長方形 2 つ（4 × 10）
#[test]
fn the_frame() {
    let l = frame_length(TORUS, &[-10.0; 3], &[10.0; 3], |p| close(torus([p[0], p[1], p[2]]), 0.0, 1e-6));
    assert!(close(l, 20.0 * PI, 0.05), "{l}");
    let l = frame_length("x^2+y^2+z^2 <= 4", &[-10.0; 3], &[10.0; 3], |p| close(p.iter().map(|v| v * v).sum(), 4.0, 1e-6));
    assert!(close(l, 12.0 * PI, 0.03), "{l}");
    let l = frame_length("x^2+y^2 <= 4", &[-5.0; 3], &[5.0; 3], |p| close(p[0].hypot(p[1]), 2.0, 1e-6) || close(p[2].abs(), 5.0, 1e-9));
    assert!(close(l, 12.0 * PI + 2.0 * 28.0, 0.05), "{l}");
    // 4 次元の球は 6 つの大円
    let l = frame_length("x^2+y^2+z^2+w^2 <= 4", &[-3.0; 4], &[3.0; 4], |p| close(p.iter().map(|v| v * v).sum(), 4.0, 1e-6));
    assert!(close(l, 24.0 * PI, 0.05), "{l}");
    // 4 次元のトーラス: xz・xw・yz・yw の 4 つの平面に、半径 1 の円が 4 つずつ（長さ 32π）。xy・zw は真ん中が空なので、
    // ずらした所（z か w = ±3/2、(3/2 − 2)² = 1/4 → 半径 2 ± √3/2 の円 2 つで 8π）が 4 か所ずつ（64π）
    let l = frame_length(TORUS4, &[-5.0; 4], &[5.0; 4], |p| close((p[0].hypot(p[1]) - 2.0).powi(2) + (p[2].hypot(p[3]) - 2.0).powi(2), 1.0, 1e-6));
    assert!(close(l, 96.0 * PI, 0.3), "{l}");
    assert!(region("x^2 <= -1").frame(&[-5.0; 3], &[5.0; 3]).is_empty());
    assert_eq!(with_region(TORUS, || clip_region_frame(&[-5.0; 3], &[5.0; 3])).len() % 6, 0);
}

/// 画面側で置く断面の図の口: 平面 z = 0（w は断面の値）を 4 次元の球で切る。w = 0 は 4π、w = 1 は 3π、w = 3 は空
#[test]
fn sections_are_cut_with_the_slice_value() {
    let positions = [-5.0f32, -5.0, 0.0, 5.0, -5.0, 0.0, 5.0, 5.0, 0.0, -5.0, 5.0, 0.0];
    let run = |offset: &[f64], transform: &[f64], w: f64| {
        with_region("x^2+y^2+z^2+w^2 <= 4", || {
            assert_eq!(clip_region_coords(), [0, 1, 2, 3]);
            let c = clip_region_cut(&positions, &[0, 1, 2, 0, 2, 3], false, offset, transform, &[0, 1, 2], &[0.0, 0.0, 0.0, w], 10.0).expect("切れる");
            assert_eq!(clip_region_marks(), 0);
            let mut p = positions.to_vec();
            for ((a, b), t) in c.a().iter().zip(c.b()).zip(c.t()) {
                (0..3).for_each(|k| p.push(p[3 * *a as usize + k] + (p[3 * b as usize + k] - p[3 * *a as usize + k]) * t as f32));
            }
            area(&Mesh { positions: p, indices: c.tris(), ..Default::default() })
        })
    };
    for (w, want) in [(0.0, 4.0 * PI), (1.0, 3.0 * PI), (3.0, 0.0)] {
        assert!(close(run(&[], &[], w), want, 0.01), "{w}");
    }
    // 頂点の基準点（z = √3 の平面 → 半径 1）と、画面側で掛ける行の回転（xz を 90°・平行移動で x = 1 の平面 → 半径 √3）
    assert!(close(run(&[0.0, 0.0, 3f64.sqrt()], &[], 0.0), PI, 0.01));
    assert!(close(run(&[], &[0.0, 0.0, -1.0, 1.0, 0.0, 1.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0], 0.0), 3.0 * PI, 0.01));
    // 計算エンジンが切った図は、f32 にした後で調べ直しても、もう切らない（境目の頂点が丸めで外に出ても欠けない）
    for text in [TORUS, "(sqrt(x^2+y^2)-3)^2+z^2 < 1"] {
        with_region(text, || {
            let m = surface(&plain(3), 60, (-5.0, 5.0), (-5.0, 5.0), |u, v| vec![u, v, 0.3 * u]);
            assert_eq!(clip_region_marks(), 1);
            assert!(m.indices.len() > 1000 && clip_region_cut(&m.positions, &m.indices, false, &[], &[], &[0, 1, 2], &[0.0; 3], 20.0).is_none(), "{text}");
        });
    }
    // 線と、ばらばらの点
    let line = [-5.0f32, 0.0, 0.0, 5.0, 0.0, 0.0];
    let (cut, dots) = with_region("x >= 0", || {
        let f = |dots| clip_region_cut(&line, &[], dots, &[], &[], &[0, 1, 2], &[0.0; 3], 10.0).unwrap();
        (f(false), f(true))
    });
    assert!(cut.t().len() == 2 && close(cut.t()[0], 0.5, 1e-9));
    assert_eq!((dots.a(), dots.t()), (vec![1], vec![0.0]));
}

/// 外枠の面: 閉じていて、頂点は境目の上、体積は形の体積
#[test]
fn shell_is_a_closed_surface_around_the_region() {
    use std::collections::HashMap;
    let pi = std::f64::consts::PI;
    for (text, volume) in [
        ("(sqrt(x^2+y^2)-3)^2+z^2<=1", 6.0 * pi * pi),
        ("x^2+y^2+z^2<=9", 36.0 * pi),
        ("x^2+y^2<=4", 48.0 * pi), // 直方体の上と下の面でふたをする
    ] {
        let r = Region::parse(text, &Default::default()).unwrap();
        let (lo, hi) = ([-10.0, -10.0, -6.0], [10.0, 10.0, 6.0]);
        let (p, tris) = r.shell(&lo, &hi, [0, 1, 2], 40);
        let mut edges: HashMap<(u32, u32), i32> = HashMap::new();
        let mut v = 0.0;
        for t in tris.chunks_exact(3) {
            for (a, b) in [(t[0], t[1]), (t[1], t[2]), (t[2], t[0])] {
                *edges.entry((a.min(b), a.max(b))).or_default() += if a < b { 1 } else { -1 };
            }
            let q = [t[0], t[1], t[2]].map(|i| [p[3 * i as usize], p[3 * i as usize + 1], p[3 * i as usize + 2]]);
            v += (q[0][0] * (q[1][1] * q[2][2] - q[1][2] * q[2][1]) - q[0][1] * (q[1][0] * q[2][2] - q[1][2] * q[2][0]) + q[0][2] * (q[1][0] * q[2][1] - q[1][1] * q[2][0])) / 6.0;
        }
        assert!(edges.values().all(|&n| n == 0), "{text}: 閉じていない");
        assert!((v / volume - 1.0).abs() < 0.03, "{text}: 体積 {v}（正しくは {volume}）");
    }
}

/// 格子・軸の線分: 範囲の中だけが残る
#[test]
fn segments_keep_only_the_inside() {
    let r = Region::parse("(sqrt(x^2+y^2)-3)^2+z^2<=1", &Default::default()).unwrap();
    let s = r.segments(&[-10.0, 0.0, 0.0, 10.0, 0.0, 0.0, 0.0, 0.0, -6.0, 0.0, 0.0, 6.0], 3);
    let x: Vec<f64> = s.chunks_exact(3).map(|p| p[0]).collect();
    assert!((x[0] + 4.0).abs() < 1e-6 && (x[x.len() - 1] - 4.0).abs() < 1e-6, "{x:?}");
    assert!(x.iter().all(|v| v.abs() > 2.0 - 1e-6), "{x:?}");
    // 4 次元の球の中の w 軸
    let r = Region::parse("x^2+y^2+z^2+w^2<=4", &Default::default()).unwrap();
    let s = r.segments(&[0.0, 0.0, 0.0, -9.0, 0.0, 0.0, 0.0, 9.0], 4);
    assert!((s[3] + 2.0).abs() < 1e-6 && (s[s.len() - 1] - 2.0).abs() < 1e-6, "{s:?}");
}
