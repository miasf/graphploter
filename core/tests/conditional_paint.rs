//! 2D の条件つきの z = f(x, y){条件}（#383）: 条件の無い式と同じく値で塗り分け、条件の外だけを塗らない。

use graph_core::{plot, MeshResult};

fn run_in(src: &str, dom: [f64; 6], flat: bool, slice: bool, rotation: &[f64; 10]) -> MeshResult {
    graph_core::mesh::set_fixed_timing(true);
    plot(
        src, &dom, 60, 40, "", &[], "", &[], "", 3, &[0, 1, 2], &[0.0; 3], &[f64::NAN; 6], "", &[], 16, rotation, &[0.0; 5], 0.0, 0,
        false, flat, 1, slice, 0,
    )
    .unwrap_or_else(|_| panic!("{src} が描けない"))
}

const BOX: [f64; 6] = [-3.0, 3.0, -3.0, 3.0, -3.0, 3.0];
const STILL: [f64; 10] = [0.0; 10];
const PAINTED: &str = "z の値で塗り分け（不等式で切り取り）";

fn flat(src: &str) -> MeshResult {
    run_in(src, BOX, true, false, &STILL)
}

/// 塗った面積
fn area(m: &MeshResult) -> f64 {
    let p = m.positions();
    let at = |k: u32, c: usize| p[3 * k as usize + c] as f64;
    m.indices()
        .chunks_exact(3)
        .map(|t| 0.5 * ((at(t[1], 0) - at(t[0], 0)) * (at(t[2], 1) - at(t[0], 1)) - (at(t[2], 0) - at(t[0], 0)) * (at(t[1], 1) - at(t[0], 1))).abs())
        .sum()
}

/// 値で塗り分けていて、色の値（格子用の座標の 3 つ目）が f(x, y)、点が全部 `inside` の中、面積が `want`（1 % まで）
fn painted(src: &str, f: impl Fn(f64, f64) -> f64, inside: impl Fn(f64, f64) -> bool, want: f64) {
    let m = flat(src);
    assert_eq!(m.kind(), PAINTED, "{src}");
    assert!(!m.curve(), "{src}");
    let (pos, values) = (m.positions(), m.grid_coords());
    assert_eq!(pos.len(), values.len(), "{src}");
    assert!(!pos.is_empty(), "{src}: 何も塗っていない");
    for (p, v) in pos.chunks_exact(3).zip(values.chunks_exact(3)) {
        let (x, y) = (p[0] as f64, p[1] as f64);
        assert_eq!(p[2], 0.0, "{src}: 平らでない");
        // 境目の点の値は、マスの辺の上の補間
        assert!((v[2] as f64 - f(x, y)).abs() < 0.02 * (1.0 + f(x, y).abs()), "{src}: ({x}, {y}) の値 {} ≠ {}", v[2], f(x, y));
        assert!(inside(x, y), "{src}: ({x}, {y}) は条件の外");
    }
    let a = area(&m);
    assert!((a - want).abs() < 0.01 * want, "{src}: 面積 {a}（正しい値 {want}）");
}

const E: f64 = 1e-4;

/// issue の 2 つの式と、狭い範囲・2 つの条件・厳密な不等式
#[test]
fn conditional_functions_are_painted_by_value() {
    use std::f64::consts::PI;
    painted("z = sin(3x)y, x^2+y^2 <= 1", |x, y| (3.0 * x).sin() * y, |x, y| x * x + y * y <= 1.0 + E, PI);
    // z の表示範囲（±3）の外の値の所も欠けない
    painted("z = 5xy, 0 <= x <= 1", |x, y| 5.0 * x * y, |x, _| (-E..=1.0 + E).contains(&x), 6.0);
    painted("z = x + y, x > 0, y < x", |x, y| x + y, |x, y| x > -E && y < x + E, 13.5);
    // 表示範囲に比べて小さい円板も、丸く塗る
    painted("z = x, (x-1)^2 + y^2 <= 0.0025", |x, _| x, |x, y| (x - 1.0).powi(2) + y * y <= 0.0025 + E, 0.0025 * PI);
}

/// 条件が z を使うときは、その点の高さ z = f(x, y) で決める（z = x² + y² の z ≤ 1 の部分の影 = 単位円板）
#[test]
fn conditions_on_the_height_use_the_value() {
    painted("z = x^2 + y^2, z <= 1", |x, y| x * x + y * y, |x, y| x * x + y * y <= 1.0 + E, std::f64::consts::PI);
}

/// 「または」の条件は、重ならない部分ごとに塗り分ける
#[test]
fn either_condition_is_painted() {
    let m = flat("z = xy, (x > 1 ∨ x < -1)");
    assert!(m.kind().starts_with(PAINTED), "{}", m.kind());
    assert!((area(&m) - 24.0).abs() < 0.3, "{}", area(&m));
}

/// 条件の無い式と同じ値の色（中の点の値がビットまで同じ）
#[test]
fn values_match_the_unconditional_picture() {
    let (all, part) = (flat("z = sin(3x)y"), flat("z = sin(3x)y, x <= 10"));
    assert_eq!(all.kind(), "z の値で塗り分け");
    assert_eq!(part.kind(), PAINTED);
    assert_eq!(all.positions(), part.positions());
    assert_eq!(all.grid_coords(), part.grid_coords());
}

/// 回した式も、条件の無いときと同じく、回した後の高さで塗り分ける
#[test]
fn rotated_functions_are_painted_too() {
    let mut turn = STILL;
    turn[1] = 0.3;
    let (all, part) = (run_in("z = xy", BOX, true, false, &turn), run_in("z = xy, x^2+y^2 <= 1", BOX, true, false, &turn));
    assert_eq!(all.kind(), "z の値で塗り分け");
    assert_eq!(part.kind(), PAINTED);
    let v = part.grid_coords();
    let (lo, hi) = v.chunks_exact(3).fold((f32::MAX, f32::MIN), |(a, b), v| (a.min(v[2]), b.max(v[2])));
    assert!(hi - lo > 0.5, "色の値が 1 つしかない: {lo}〜{hi}");
}

/// 変えないもの: 3D の曲面・2D の切り口・値が 1 つだけの平面と陰関数の曲面の影
#[test]
fn other_pictures_are_unchanged() {
    let cap = "z = sin(3x)y, x^2+y^2 <= 1";
    assert_eq!(run_in(cap, BOX, false, false, &STILL).kind(), "z = f(x, y)（不等式で切り取り）");
    assert!(run_in(cap, BOX, true, true, &STILL).curve());
    // 定数の平面 z = 1 の円板: 値が 1 つなので、今までどおり円板の影
    let disc = flat("z = 1, x^2+y^2 <= 1");
    assert_eq!(disc.kind(), "z = f(x, y)（不等式で切り取り）の投影");
    assert!((area(&disc) - std::f64::consts::PI).abs() < 0.05);
    // 陰関数の曲面（球の上半分）の影
    let half = flat("x^2+y^2+z^2 = 4, z >= 0");
    assert_eq!(half.kind(), "陰関数（不等式で切り取り）の投影");
}
