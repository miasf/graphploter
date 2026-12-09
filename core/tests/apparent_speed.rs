//! 見かけの境界（文書 16 `docs/plan-apparent-contour.md`）の速さの表（0 章の「時間の表」）。時間だけを測るので、ふだんは飛ばす:
//! `cargo test --release --features timing --test apparent_speed -- --nocapture --test-threads=1`
//!
//! 2 つの道で測る（どちらも 5 回の最小）:
//! - `plot`: 式の計算（標本）から。0 章の表の今までの数と同じ測り方
//! - 射影し直し: `take_shape` で覚えた形を、回転だけ変えて `Shape::project` で描き直す（4 次元の回転の ▶ の 1 コマ。標本は
//!   計算し直さない）。動かしている間は `apparent_view(…, false)` で粗い版

use graph_core::{apparent_view, definitions, plot, MeshResult, Shape};

const OUTLINE: u32 = 1 << 15;
const NO_REFINE: u32 = 1;
/// 回転の角度の番号（回転の次元 5 で 10 個。`samples.ts` の `XW`・`YZ`）
const XW: usize = 2;
const YZ: usize = 4;
const CUBE: &str = "(t_1,t_2,t_3,t_4)";
const DUO: &str = "(t_3 cos t_1,t_3 sin t_1,t_4 cos t_2,t_4 sin t_2)";
const NAMES4: &str = "t1,t2,t3,t4";
const PI: f64 = std::f64::consts::PI;
const CUBE_RANGES: [f64; 8] = [-1.0, 1.0, -1.0, 1.0, -1.0, 1.0, -1.0, 1.0];
const DUO_RANGES: [f64; 8] = [0.0, 2.0 * PI, 0.0, 2.0 * PI, 0.0, 1.0, 0.0, 1.0];

/// 表の 1 行: 名前・式・範囲・回転 (番号, 度)・遠近法の距離・表示範囲の半分の幅
struct Case {
    name: &'static str,
    src: &'static str,
    ranges: &'static [f64],
    rot: &'static [(usize, f64)],
    persp: f64,
    half: f64,
}

const CASES: [Case; 4] = [
    Case { name: "T1 45°（正八胞体）", src: CUBE, ranges: &CUBE_RANGES, rot: &[(XW, 45.0)], persp: 0.0, half: 3.0 },
    Case { name: "T3（デュオシリンダー、回転なし）", src: DUO, ranges: &DUO_RANGES, rot: &[], persp: 0.0, half: 3.0 },
    // サンプル「4次元の立方体の面 24 枚の回転」の設定（yz 20°・遠近法 40・表示範囲 ±2.5）で、xw を ▶ で回す途中の角度
    Case { name: "正八胞体 xw 45°・yz 20°・遠近法 40", src: CUBE, ranges: &CUBE_RANGES, rot: &[(XW, 45.0), (YZ, 20.0)], persp: 40.0, half: 2.5 },
    // サンプル「デュオシリンダー」の設定（xw 30°・yz 25°・遠近法 50・表示範囲 ±2）
    Case { name: "デュオシリンダー xw 30°・yz 25°・遠近法 50", src: DUO, ranges: &DUO_RANGES, rot: &[(XW, 30.0), (YZ, 25.0)], persp: 50.0, half: 2.0 },
];

fn rotation(rot: &[(usize, f64)]) -> [f64; 10] {
    let mut r = [0.0; 10];
    for &(k, deg) in rot {
        r[k] = deg.to_radians();
    }
    r
}

fn dom(half: f64) -> [f64; 6] {
    [-half, half, -half, half, -half, half]
}

/// 画面と同じ引数で描く（`core/tests/apparent_contour.rs` の `shadow` と同じ）
fn draw(c: &Case, rot: &[(usize, f64)], flags: u32) -> MeshResult {
    definitions("");
    plot(
        c.src,
        &dom(c.half),
        150,
        80,
        NAMES4,
        c.ranges,
        "",
        &[],
        "",
        4,
        &[0, 1, 2],
        &[0.0; 4],
        &[f64::NAN; 8],
        "",
        &[],
        16,
        &rotation(rot),
        &[0.0; 5],
        c.persp,
        0,
        false,
        false,
        1,
        false,
        flags,
    )
    .unwrap_or_else(|_| panic!("{} が描けない", c.src))
}

/// 回転だけ変えて描き直す（▶ の 1 コマ）。`fine` が false なら動かしている間の粗い版
fn reproject(shape: &Shape, c: &Case, fine: bool) -> MeshResult {
    apparent_view(&[0.0; 4], fine);
    shape.project(&dom(c.half), 4, &[0, 1, 2], &rotation(c.rot), &[0.0; 5], c.persp).unwrap()
}

/// 5 回の最小（ミリ秒）
fn best_ms(mut f: impl FnMut()) -> f64 {
    (0..5)
        .map(|_| {
            let t = std::time::Instant::now();
            f();
            t.elapsed().as_secs_f64() * 1e3
        })
        .fold(f64::INFINITY, f64::min)
}

/// 表の 4 行を、`plot` と射影し直しの両方で測って出す（目安と比べて落とすのは `apparent_contour.rs` の時間のテスト）
#[test]
#[cfg_attr(not(feature = "timing"), ignore = "timing")]
fn speed_table() {
    eprintln!("| | plot・動かしている間 | plot・止まったとき | 射影し直し・動かしている間 | 射影し直し・止まったとき |");
    eprintln!("|---|---|---|---|---|");
    for c in &CASES {
        let first = draw(c, c.rot, OUTLINE);
        assert!(first.kind().contains("外側の境界（三角形"), "{}: 説明 {}", c.name, first.kind());
        let moving = best_ms(|| drop(draw(c, c.rot, OUTLINE | NO_REFINE)));
        let resting = best_ms(|| drop(draw(c, c.rot, OUTLINE)));
        // 少しずれた回転で作った形を、表の回転へ射影し直す（▶ の途中のコマと同じ）
        let near: Vec<(usize, f64)> = c.rot.iter().map(|&(k, d)| (k, d - 1.0)).chain((c.rot.is_empty()).then_some((XW, 1.0))).collect();
        let shape = draw(c, &near, OUTLINE).take_shape().expect("形");
        let re_moving = best_ms(|| drop(reproject(&shape, c, false)));
        let re_resting = best_ms(|| drop(reproject(&shape, c, true)));
        eprintln!("| {} | {moving:.1} ms | {resting:.1} ms | {re_moving:.1} ms | {re_resting:.1} ms |", c.name);
    }
}
