//! 押した点を式の上へ戻す・ドラッグの取っ手（`docs/plan-locus-complex-integral.md` の N4）。
//!
//! 画面と同じ入口（`pick_onto`・`drag_handles`）で確かめる。ドラッグの「点 → スライダーの値」は `web/src/lib/dragPoints.test.ts`

use graph_core::{definitions, drag_handles, pick_onto, pick_vars, plot};
use std::f64::consts::PI;

/// 表示範囲（x・y・z とも −3〜3）の幅
const WIDTH: f64 = 6.0;
/// 寄せた点を使う距離の上限（画面の 3 画素ほど。表示範囲の幅の 1/200）
const TOL: f64 = WIDTH / 200.0;

fn size() -> f64 {
    WIDTH * 3f64.sqrt()
}

/// 画面と同じ入口で点を戻す（ふつうの 3 次元、回転なし）。`t` の範囲は 0〜2π
fn onto(src: &str, defs: &str, sliders: &[(&str, f64)], flat: bool, p: [f64; 3]) -> Option<(Vec<f64>, String)> {
    definitions(defs);
    let names = sliders.iter().map(|s| s.0).collect::<Vec<_>>().join(",");
    let values: Vec<f64> = sliders.iter().flat_map(|s| [s.1, 0.0]).collect();
    let out = pick_onto(src, &names, &values, "t,u,v", &[0.0, 2.0 * PI, 0.0, 2.0 * PI, 0.0, PI], 3, &[0, 1, 2], &[0.0; 3], &[0.0; 10], &[0.0; 5], 0.0, flat, size(), &p, TOL);
    (!out.is_empty()).then(|| (out, pick_vars()))
}

/// 取っ手（スライダーは名前・今の値・最小・最大）
fn handles(src: &str, defs: &str, sliders: &[(&str, f64, f64, f64)], flat: bool) -> Vec<f64> {
    definitions(defs);
    let names = sliders.iter().map(|s| s.0).collect::<Vec<_>>().join(",");
    let values: Vec<f64> = sliders.iter().flat_map(|s| [s.1, 0.0]).collect();
    let ranges: Vec<f64> = sliders.iter().flat_map(|s| [s.2, s.3]).collect();
    drag_handles(src, &names, &values, &names, &ranges, "t", &[0.0, 2.0 * PI], 3, &[0, 1, 2], &[0.0; 3], &[0.0; 10], &[0.0; 5], 0.0, flat, size())
}

fn dist(a: &[f64], b: &[f64]) -> f64 {
    (0..3).map(|k| (a[k] - b[k]).powi(2)).sum::<f64>().sqrt()
}

#[test]
fn implicit_circle_is_pulled_onto_the_curve() {
    let p = [1.43, 1.41, 0.0];
    for flat in [true, false] {
        let (q, vars) = onto("x^2+y^2=4", "", &[], flat, p).expect("陰関数の線の近くを押したのに戻せない");
        assert_eq!(q[3], 0.0, "陰関数の種類");
        assert!(vars.is_empty());
        assert!((q[0] * q[0] + q[1] * q[1] - 4.0).abs() < 1e-12, "x² + y² − 4 = {}", q[0] * q[0] + q[1] * q[1] - 4.0);
        assert!(dist(&q, &p) <= WIDTH / 200.0, "押した点からのずれ {}", dist(&q, &p));
        if flat {
            assert_eq!(q[2], 0.0, "2D では縦 0 のまま");
        }
    }
}

#[test]
fn implicit_sphere_is_pulled_onto_the_surface() {
    let p = [1.2, 1.1, 1.13];
    let (q, _) = onto("x^2+y^2+z^2=4", "", &[], false, p).expect("球の面の近くを押したのに戻せない");
    let r2 = q[0] * q[0] + q[1] * q[1] + q[2] * q[2];
    assert!((r2 - 4.0).abs() < 1e-12, "x² + y² + z² − 4 = {}", r2 - 4.0);
    assert!(dist(&q, &p) <= WIDTH / 200.0, "押した点からのずれ {}", dist(&q, &p));
}

#[test]
fn implicit_too_far_is_not_used() {
    // 線から表示範囲の 1/200 より遠い所（別の枝へ飛ぶ・何も無い所）は、元の点のまま（空）
    assert!(onto("x^2+y^2=4", "", &[], true, [1.0, 1.0, 0.0]).is_none());
    // 2D の投影（縦の座標を使う式）は、縦 0 の切り口とは違うので寄せない
    assert!(onto("x^2+y^2+z^2=4", "", &[], true, [1.43, 1.41, 0.0]).is_none());
}

#[test]
fn parametric_curve_gives_t() {
    // (cos t, sin 2t) の t = 1 の点から、法線の向きに少しずらした所を押す（一番近い点は t = 1 のまま）
    let (x, y) = (1f64.cos(), 2f64.sin());
    let (dx, dy) = (-1f64.sin(), 2.0 * 2f64.cos());
    let n = dx.hypot(dy);
    for (flat, off) in [(true, 0.0), (true, 0.01), (false, 0.01)] {
        let p = [x - off * dy / n, y + off * dx / n, 0.0];
        let (q, vars) = onto("(cos(t), sin(2t))", "", &[], flat, p).expect("媒介変数の曲線を押したのに戻せない");
        assert_eq!(q[3], 1.0, "曲線の種類");
        assert_eq!(vars, "t");
        assert!((q[4] - 1.0).abs() < 1e-10, "t = {}（ずらし {off}）", q[4]);
        assert!((q[0] - x).abs() < 1e-10 && (q[1] - y).abs() < 1e-10);
    }
}

#[test]
fn parametric_surface_gives_uv() {
    // 半径 2 の球 (2 cos u sin v, 2 sin u sin v, 2 cos v) の (u, v) = (1, 1) の点を、外へ少しずらして押す
    let r = |u: f64, v: f64| [2.0 * u.cos() * v.sin(), 2.0 * u.sin() * v.sin(), 2.0 * v.cos()];
    let q0 = r(1.0, 1.0);
    let p = q0.map(|c| c * 1.004);
    let (q, vars) = onto("(2cos(u)sin(v), 2sin(u)sin(v), 2cos(v))", "", &[], false, p).expect("媒介変数の曲面を押したのに戻せない");
    assert_eq!(q[3], 2.0, "曲面の種類");
    assert_eq!(vars, "u,v");
    assert!((q[4] - 1.0).abs() < 1e-8 && (q[5] - 1.0).abs() < 1e-8, "(u, v) = ({}, {})", q[4], q[5]);
}

#[test]
fn locus_curve_gives_t() {
    // 軌跡の行も媒介変数の曲線と同じ（L0 の 1 行目: AP の中点。t の値の所の点）
    let defs = "A=(2,0)\nP=(cos(t),sin(t))\nM=(A+P)/2";
    let t: f64 = 2.0;
    let p = [(2.0 + t.cos()) / 2.0, t.sin() / 2.0, 0.0];
    let (q, vars) = onto("@locus(M, t)", defs, &[], true, p).expect("軌跡の曲線を押したのに戻せない");
    assert_eq!(vars, "t");
    assert!((q[4] - t).abs() < 1e-10, "t = {}", q[4]);
}

/// 取っ手を読む: [種類, x, y, z, k, 番号 × k, m, データ × m] の列
fn read(h: &[f64]) -> Vec<(u32, [f64; 3], Vec<usize>, Vec<f64>)> {
    let mut out = Vec::new();
    let mut i = 0;
    while i < h.len() {
        let kind = h[i] as u32;
        let at = [h[i + 1], h[i + 2], h[i + 3]];
        let k = h[i + 4] as usize;
        let params: Vec<usize> = h[i + 5..i + 5 + k].iter().map(|&v| v as usize).collect();
        let m = h[i + 5 + k] as usize;
        let data = h[i + 6 + k..i + 6 + k + m].to_vec();
        out.push((kind, at, params, data));
        i += 6 + k + m;
    }
    out
}

#[test]
fn point_handles() {
    let sliders = [("a", 0.5, -5.0, 5.0), ("b", 0.25, -5.0, 5.0)];
    // A = (a, b): 自由。ヤコビ行列は単位行列（2D は縦 0）
    let h = read(&handles("A=(a,b)", "A=(a,b)", &sliders, true));
    assert_eq!(h.len(), 1);
    let (kind, at, params, data) = &h[0];
    assert_eq!(*kind, 1, "自由に動く");
    assert_eq!(params, &[0, 1]);
    assert_eq!(*at, [0.5, 0.25, 0.0]);
    assert_eq!(&data[..2], &[0.5, 0.25], "今の値");
    assert_eq!(&data[2..], &[1.0, 0.0, 0.0, 1.0, 0.0, 0.0], "ヤコビ行列（3 × 2）");
    // (a + 1, 2b): 自由。ヤコビ行列は diag(1, 2)
    let h = read(&handles("(a+1, 2b)", "", &sliders, true));
    let (kind, at, _, data) = &h[0];
    assert_eq!(*kind, 1);
    assert_eq!(*at, [1.5, 0.5, 0.0]);
    assert_eq!(&data[2..], &[1.0, 0.0, 0.0, 2.0, 0.0, 0.0]);
    // P = (cos a, sin a): 曲線に沿って（スライダーの最小〜最大を 256 点）
    let h = read(&handles("P=(cos(a), sin(a))", "P=(cos(a), sin(a))", &[("a", 1.0, 0.0, 2.0 * PI)], true));
    let (kind, at, params, data) = &h[0];
    assert_eq!(*kind, 0, "曲線に沿って動く");
    assert_eq!(params, &[0]);
    assert!((at[0] - 1f64.cos()).abs() < 1e-12 && (at[1] - 1f64.sin()).abs() < 1e-12);
    assert_eq!(data.len(), 4 * 256);
    assert_eq!(data[0], 0.0);
    assert!((data[4 * 255] - 2.0 * PI).abs() < 1e-12);
    // パラメータを 2 つ使う曲がった式は、動かせない（押すと理由を出す）
    let h = read(&handles("(a b, a)", "", &sliders, true));
    assert_eq!(h[0].0, 2, "動かせない");
    // 3D の点 (a, b, 1) は 3D でも自由（縦は動かない）
    let h = read(&handles("(a, b, 1)", "", &sliders, false));
    assert_eq!(h[0].0, 1);
    assert_eq!(h[0].1, [0.5, 0.25, 1.0]);
}

#[test]
fn no_handles_for_curves_and_constants() {
    let sliders = [("a", 0.5, -5.0, 5.0)];
    // 媒介変数の曲線・定数の点・陰関数は取っ手なし
    for src in ["(cos(t), sin(t))", "(1, 2)", "x^2+y^2=a", "y=a x", "(a t, t)"] {
        assert!(handles(src, "", &sliders, true).is_empty(), "{src} に取っ手がある");
    }
    // リストの点も動かさない
    assert!(handles("([1,2], a)", "", &sliders, true).is_empty());
}

#[test]
fn locus_now_handle_follows_the_curve() {
    // 軌跡の今の点（L0 の 1 行目）: 軌跡の曲線に沿って。曲線の点は媒介変数の値の所の M
    let defs = "A=(2,0)\nP=(cos(t),sin(t))\nM=(A+P)/2";
    let h = read(&handles("@locus(M, t)", defs, &[("t", 1.0, 0.0, 2.0 * PI)], true));
    assert_eq!(h.len(), 1);
    let (kind, at, params, data) = &h[0];
    assert_eq!(*kind, 0);
    assert_eq!(params, &[0]);
    assert!((at[0] - (2.0 + 1f64.cos()) / 2.0).abs() < 1e-12 && (at[1] - 1f64.sin() / 2.0).abs() < 1e-12);
    assert!(data.len() >= 4 * 100, "曲線の点が少ない（{}）", data.len() / 4);
    for c in data.chunks(4).filter(|c| c[0].is_finite()) {
        let t = c[0];
        assert!((c[1] - (2.0 + t.cos()) / 2.0).abs() < 1e-9 && (c[2] - t.sin() / 2.0).abs() < 1e-9, "t = {t} の点がずれている");
    }
    // スライダーが無ければ取っ手なし
    assert!(handles("@locus(M, t)", defs, &[], true).is_empty());
}

#[test]
#[cfg_attr(not(feature = "timing"), ignore = "時間を測るテスト。区切りで cargo test --release --features timing")]
fn drag_update_is_fast() {
    // ドラッグの 1 回の更新（取っ手を求め直し、粗い描画で描き直す）が、L0 の 1 行目の軌跡で 50 ms 以内
    let defs = "A=(2,0)\nP=(cos(t),sin(t))\nM=(A+P)/2";
    let run = |t: f64| {
        let _ = handles("@locus(M, t)", defs, &[("t", t, 0.0, 2.0 * PI)], true);
        definitions(defs);
        plot(
            "@locus(M, t)", &[-3.0, 3.0, -3.0, 3.0, -3.0, 3.0], 40, 24, "t", &[0.0, 2.0 * PI], "t", &[t, 0.0], "", 3, &[0, 1, 2], &[0.0; 3],
            &[f64::NAN; 6], "", &[], 16, &[0.0; 10], &[0.0; 5], 0.0, 0, false, true, 1, false, 1, // 1 = PLOT_NO_REFINE
        )
        .map_err(|_| ())
        .expect("軌跡が描けない");
    };
    run(0.0);
    let start = std::time::Instant::now();
    let n = 20;
    for k in 0..n {
        run(k as f64 * 0.3);
    }
    let ms = start.elapsed().as_secs_f64() * 1000.0 / n as f64;
    assert!(ms < 50.0, "1 回の更新 {ms:.1} ms");
}

/// 画面のスレッドで呼ぶ計算は、項の多い Σ でも持ち時間で止まる（1 048 576 項の Σ の点の行で、ページが止まっていた）
#[test]
fn long_sums_do_not_hold_the_page() {
    let far = "(@sum(j,0,n-1) cos(2j)/n, @sum(j,0,n-1) sin(2j)/n)";
    let defs = format!("M={far}");
    let start = std::time::Instant::now();
    for src in [far, defs.as_str()] {
        handles(src, &defs, &[("n", 1e9, 1.0, 1e9)], true);
        onto(src, &defs, &[("n", 1e9)], true, [0.1, 0.1, 0.0]);
    }
    let took = start.elapsed().as_secs_f64();
    assert!(took < 20.0, "{took:.1} 秒かかった");
    // 項の少ないものは今までどおり
    assert!(!handles("(a, 1)", "", &[("a", 0.5, -3.0, 3.0)], true).is_empty());
}
