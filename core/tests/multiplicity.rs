//! 重なりの回数の色分けと面積の区別（文書 13 `docs/plan-relations.md` の MP0。#129）

use graph_core::multiplicity::count_triangles;
use graph_core::{definitions, multiplicity_style, plot, MeshResult};
use std::f64::consts::PI;

/// 2D 表示で描く（表示範囲 `rect` = [x0, x1, y0, y1]）。`mode` は重なりの回数の頼み方（0 数えない・1 自動・2 いつも）。
/// 画面の大きさは 1024 × 1024（画像は半分の 512 × 512）
fn draw(src: &str, rect: [f64; 4], mode: u32) -> MeshResult {
    definitions("");
    multiplicity_style(mode, 1024, 1024);
    let dom = [rect[0], rect[1], rect[2], rect[3], -1.0, 1.0];
    plot(src, &dom, 150, 80, "", &[], "", &[], "", 3, &[0, 1, 2], &[0.0; 3], &[f64::NAN; 6], "", &[], 16, &[0.0; 10], &[0.0; 5], 0.0, 0, false, true, 1, false, 0)
        .unwrap_or_else(|_| panic!("{src} が描けない"))
}

const POLAR_4PI: &str = "⦃(r cos θ,r sin θ)∣0<=r<=1,0<=θ<=4 pi⦄";
const POLAR_2PI: &str = "⦃(r cos θ,r sin θ)∣0<=r<=1,0<=θ<=2 pi⦄";

/// 単位正方形を 2 つの三角形にしたもの（64 × 64 画素）: どの画素も N = 1（対角線の上の中心を二重に数えない・抜かない）。
/// 同じ三角形を 2 回渡すと全部 N = 2
#[test]
fn unit_square_is_counted_once() {
    let pts = [0.0, 0.0, 1.0, 0.0, 1.0, 1.0, 0.0, 1.0];
    let rect = [0.0, 1.0, 0.0, 1.0];
    for (tris, want) in [(vec![0u32, 1, 2, 0, 2, 3], 1.0f32), (vec![0, 1, 2, 0, 2, 3, 0, 1, 2, 0, 2, 3], 2.0)] {
        let c = count_triangles(&pts, &pts, &tris, rect, 64, 64);
        let bad = c.raster.data.chunks_exact(2).filter(|p| p[0] != want).count();
        assert_eq!(bad, 0, "N ≠ {want} の画素");
        assert_eq!(c.max, want as u32);
        assert!((c.area_image - 1.0).abs() < 1e-12);
        assert!((c.area_counted - want as f64).abs() < 1e-12);
        assert!((c.area_signed - want as f64).abs() < 1e-12);
    }
    // 向きを逆に並べた三角形（裏返し）は写像度 −1
    let c = count_triangles(&pts, &[0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 1.0, 0.0], &[0, 1, 2, 0, 2, 3], rect, 64, 64);
    assert!((c.area_signed + 1.0).abs() < 1e-12, "{}", c.area_signed);
    // 斜めの共有辺が画素の中心をたくさん通る分け方（扇形）でも、二重・抜けが無い
    let fan = [0.5, 0.5, 0.0, 0.0, 1.0, 0.0, 1.0, 1.0, 0.0, 1.0];
    let c = count_triangles(&fan, &fan, &[0, 1, 2, 0, 2, 3, 0, 3, 4, 0, 4, 1], rect, 64, 64);
    assert_eq!(c.raster.data.chunks_exact(2).filter(|p| p[0] != 1.0).count(), 0);
}

/// θ ≤ 4π の極座標: 最大 2、像の面積 π、重なりを数えた面積 2π。自動で画像（種類 3）を返す
#[test]
fn polar_twice_round() {
    let m = draw(POLAR_4PI, [-1.5, 1.5, -1.5, 1.5], 1);
    let r = m.multiplicity();
    assert_eq!(r.len(), 9, "{r:?}");
    assert_eq!(r[0], 2.0, "{r:?}");
    assert!((r[1] - PI).abs() < 1e-2, "像の面積 {}", r[1]);
    assert!((r[2] - 2.0 * PI).abs() < 2e-2, "重なりを数えた面積 {}", r[2]);
    assert_eq!(r[8], 1.0);
    let info = m.raster_info();
    assert_eq!(info[0], 3.0, "種類 3（個数）");
    assert_eq!((info[1], info[2]), (512.0, 512.0));
}

/// θ ≤ 2π: つなぎ目（θ = 0, 2π）で N = 2 になる画素は像の面積の 0.5 % 未満で、重なりと言わない（自動では画像を返さない）。
/// 「いつも」なら画像を返す。「数えない」なら何も返さない
#[test]
fn polar_once_round_has_no_overlap() {
    let m = draw(POLAR_2PI, [-1.5, 1.5, -1.5, 1.5], 1);
    let r = m.multiplicity();
    assert_eq!(r.len(), 9, "{r:?}");
    assert!((r[1] - PI).abs() < 1e-2, "像の面積 {}", r[1]);
    assert!(r[1] - r[4] < 0.005 * r[1], "2 重以上の面積 {}", r[1] - r[4]);
    assert_eq!(r[8], 0.0);
    assert!(m.raster_info().is_empty(), "自動では画像を返さない");
    assert_eq!(draw(POLAR_2PI, [-1.5, 1.5, -1.5, 1.5], 2).raster_info()[0], 3.0);
    let off = draw(POLAR_2PI, [-1.5, 1.5, -1.5, 1.5], 0);
    assert!(off.multiplicity().is_empty() && off.raster_info().is_empty());
    assert!(off.multiplicity_available(), "数えなくても、⚙ を出すために数えられる行かは返す");
    // 頼まなければ（multiplicity_style を呼ばない）数えない
    definitions("");
    let dom = [-1.5, 1.5, -1.5, 1.5, -1.0, 1.0];
    let plain = plot(POLAR_4PI, &dom, 150, 80, "", &[], "", &[], "", 3, &[0, 1, 2], &[0.0; 3], &[f64::NAN; 6], "", &[], 16, &[0.0; 10], &[0.0; 5], 0.0, 0, false, true, 1, false, 0).unwrap();
    assert!(plain.multiplicity().is_empty() && !plain.multiplicity_available());
}

/// (u², v)（u ∈ [−1, 1]）: 折り返して最大 2、像の面積 1、u < 0 の半分が裏返るので向きを付けた面積 0
#[test]
fn fold_u_squared() {
    let m = draw("⦃(u^(2),v)∣-1<=u<=1,0<=v<=1⦄", [-0.5, 1.5, -0.5, 1.5], 1);
    let r = m.multiplicity();
    assert_eq!(r[0], 2.0, "{r:?}");
    assert!((r[1] - 1.0).abs() < 1e-2, "像の面積 {}", r[1]);
    assert!((r[2] - 2.0).abs() < 2e-2, "重なりを数えた面積 {}", r[2]);
    assert!(r[3].abs() < 1e-2, "向きを付けた面積 {}", r[3]);
}

/// 3D 表示・入力 1 つ（曲線）の像集合は数えない
#[test]
fn only_planar_images_are_counted() {
    definitions("");
    multiplicity_style(1, 1024, 1024);
    let dom = [-1.5, 1.5, -1.5, 1.5, -1.5, 1.5];
    let m = plot(POLAR_4PI, &dom, 150, 80, "", &[], "", &[], "", 3, &[0, 1, 2], &[0.0; 3], &[f64::NAN; 6], "", &[], 16, &[0.0; 10], &[0.0; 5], 0.0, 0, false, false, 1, false, 0).unwrap();
    assert!(m.multiplicity().is_empty() && !m.multiplicity_available());
    let c = draw("⦃(cos t,sin t)∣0<=t<=4 pi⦄", [-1.5, 1.5, -1.5, 1.5], 1);
    assert!(c.multiplicity().is_empty() && !c.multiplicity_available());
    assert!(draw(POLAR_4PI, [-1.5, 1.5, -1.5, 1.5], 1).multiplicity_available());
}

/// 積分の値と注記（D8）: 値は今のまま（パラメータの積分）。重なりがあれば「2 重」と重なりを数えない値 3.14。θ ≤ 2π では注記なし
fn integral(src: &str) -> (f64, Vec<String>) {
    let _installed = graph_core::expand::install(graph_core::expand::Defs::parse("", &graph_core::eval::Params::new()));
    let v = graph_core::equation::eval_constant(src).unwrap_or_else(|e| panic!("{src}: {e}"));
    (v, graph_core::expand::notes())
}

#[test]
fn integral_note() {
    let (v, notes) = integral("@intset((r cos θ,r sin θ),0<=r<=1,0<=θ<=4 pi; {d_A})(1)");
    assert!((v - 2.0 * PI).abs() < 1e-6, "{v}");
    let note = notes.iter().find(|n| n.contains("重に覆って")).unwrap_or_else(|| panic!("注記が無い: {notes:?}"));
    assert!(note.contains("最大 2 重") && note.contains("≈ 3.14"), "{note}");
    let (v, notes) = integral("@intset((r cos θ,r sin θ),0<=r<=1,0<=θ<=2 pi; {d_A})(1)");
    assert!((v - PI).abs() < 1e-6, "{v}");
    assert!(!notes.iter().any(|n| n.contains("重に覆って")), "{notes:?}");
    // (u², v): 値 2、重なりを数えない値 1
    let (v, notes) = integral("@intset((u^(2),v),-1<=u<=1,0<=v<=1; {d_A})(1)");
    assert!((v - 2.0).abs() < 1e-6, "{v}");
    let note = notes.iter().find(|n| n.contains("重に覆って")).unwrap_or_else(|| panic!("注記が無い: {notes:?}"));
    assert!(note.contains("最大 2 重") && note.contains("≈ 1"), "{note}");
    // 被積分関数のある形: ∬ x² dA（θ ≤ 4π）は 2 × π/4、重なりを数えない値 π/4 ≈ 0.785
    let (v, notes) = integral("@intset((r cos θ,r sin θ),0<=r<=1,0<=θ<=4 pi; {d_A})(x^(2))");
    assert!((v - PI / 2.0).abs() < 1e-6, "{v}");
    let note = notes.iter().find(|n| n.contains("重に覆って")).unwrap_or_else(|| panic!("注記が無い: {notes:?}"));
    assert!(note.contains("≈ 0.785"), "{note}");
}

/// 時間: 512 × 512 の画像で、写した三角形 2 万個が 10 ms 以内（ネイティブの最適化あり）
#[test]
#[cfg_attr(not(feature = "timing"), ignore = "timing")]
fn speed() {
    // 極座標の格子 100 × 100 升（三角形 2 万個）を 2 周
    let n = 101;
    let (mut pts, mut src) = (Vec::new(), Vec::new());
    for j in 0..n {
        for i in 0..n {
            let (r, t) = (i as f64 / 100.0, 4.0 * PI * j as f64 / 100.0);
            pts.extend([r * t.cos(), r * t.sin()]);
            src.extend([r, t]);
        }
    }
    let mut tris = Vec::new();
    for j in 0..n - 1 {
        for i in 0..n - 1 {
            let k = (j * n + i) as u32;
            tris.extend([k, k + 1, k + n as u32 + 1, k, k + n as u32 + 1, k + n as u32]);
        }
    }
    assert_eq!(tris.len() / 3, 20000);
    // 3 回の速いほう（1 回目は新しく取ったメモリーの手間が入る。画面は同じメモリーを使い回す）
    let mut ms = f64::INFINITY;
    let mut c = None;
    for _ in 0..3 {
        let t = std::time::Instant::now();
        c = Some(count_triangles(&pts, &src, &tris, [-1.5, 1.5, -1.5, 1.5], 512, 512));
        ms = ms.min(t.elapsed().as_secs_f64() * 1e3);
    }
    let c = c.unwrap();
    assert_eq!(c.max, 2);
    assert!(ms < 10.0, "{ms} ms");
}

/// 画素の中心がちょうど原点に来る範囲（スマホの画面で見つけたもの）: パラメータの端 r = 0 の点はわずかにずれた値
/// （2e−19 ほど）で、丸めないと原点のまわりに細い三角形ができ、原点の画素を 8 重と数えていた
#[test]
fn origin_on_pixel_center() {
    definitions("");
    multiplicity_style(2, 390, 362);
    let dom = [-6.25, 6.25, -5.8125, 5.8125, -6.0, 6.0];
    let src = "⦃(u cos v,u sin v)∣0<=u<=1,0<=v<=4 pi⦄";
    let m = plot(src, &dom, 225, 120, "", &[], "", &[], "", 3, &[0, 1, 2], &[0.0; 3], &[f64::NAN; 6], "", &[], 24, &[0.0; 10], &[0.0; 5], 9.375, 0, false, true, 1, false, 0)
        .unwrap_or_else(|_| panic!("{src} が描けない"));
    let r = m.multiplicity();
    assert_eq!(r[0], 2.0, "{r:?}");
    // 向きを付けた面積と重なりを数えた面積が同じ（裏返った三角形が無い）
    assert!((r[2] - r[3]).abs() < 1e-9, "{r:?}");
}
