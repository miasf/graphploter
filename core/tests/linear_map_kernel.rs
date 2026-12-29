//! 線形写像の行の核と像（文書 14 `docs/plan-linear-maps.md` の LX4）の物差し:
//! 階数が落ちたときだけ核（原点を通る線と平行な線の族）と像（動かさない線）の部品を出し、
//! 写した後（s = 1）はすべての点が像の直線に乗り、核に平行な線は 1 本ずつ 1 点に潰れる。文は `@ker`・`Im`・`@rank` の行とそろえる。
//! （`core/tests/linear_map.rs` と別のファイルにしたのは、LX3・LX9 と並べて作業するとき、同じファイルの末尾がぶつからないように）

use graph_core::eval::Params;
use graph_core::linear_map::{analyze, from_expr, texts};
use graph_core::parser::parse;

/// 2D 表示・表示範囲 [−3, 3]² で線形写像の行を描く（格子の間隔 step）
fn draw(src: &str, step: f64) -> graph_core::MeshResult {
    graph_core::definitions("");
    graph_core::linear_style(step, false);
    graph_core::plot(
        src, &[-3.0, 3.0, -3.0, 3.0, -3.0, 3.0], 40, 24, "", &[], "", &[], "", 3, &[0, 1, 2], &[0.0; 3], &[f64::NAN; 6], "", &[], 16, &[0.0; 10],
        &[0.0; 5], 0.0, 0, false, true, 1, false, 0,
    )
    .unwrap_or_else(|_| panic!("描けない: {src}"))
}

/// 部品（役, 形, 動かさないか, 点）
fn drawn_parts(m: &mut graph_core::MeshResult) -> Vec<(u32, u32, bool, Vec<[f64; 3]>)> {
    let index = m.linear_part_index();
    let pts = m.take_linear_points();
    index
        .chunks_exact(5)
        .map(|p| {
            let (start, n) = (p[3] as usize, p[4] as usize);
            let v = (start..start + n).map(|k| [pts[3 * k] as f64, pts[3 * k + 1] as f64, pts[3 * k + 2] as f64]).collect();
            (p[0], p[1], p[2] != 0, v)
        })
        .collect()
}

fn apply(k: &[f64], q: &[f64; 3]) -> [f64; 3] {
    std::array::from_fn(|i| (0..3).map(|j| k[i * 3 + j] * q[j]).sum())
}

/// 移行 s の鍵（まっすぐの道。段は 1 つ）
fn key_at(keys: &[f64], s: f64) -> [f64; 9] {
    let id = [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0];
    std::array::from_fn(|i| (1.0 - s) * id[i] + s * keys[2 + i])
}

/// 役の番号（linear_map::Role）と形（Shape）
const KERNEL: u32 = 10;
const IMAGE: u32 = 11;
const LINES: u32 = 0;
const TIPS: u32 = 3;

fn analysis_texts(src: &str) -> (graph_core::linear_map::Analysis, String) {
    let map = from_expr(&parse(src).unwrap(), &Params::new(), false).unwrap();
    let a = analyze(&map.factors[0]);
    let t = texts(&map, &a).det_rank;
    (a, t)
}

fn parallel(v: &[f64], want: &[f64], tol: f64) -> bool {
    let plus = v.iter().zip(want).all(|(a, b)| (a - b).abs() <= tol);
    let minus = v.iter().zip(want).all(|(a, b)| (a + b).abs() <= tol);
    plus || minus
}

#[test]
fn rank_one_collapses_onto_the_image() {
    let (a, t) = analysis_texts("⟦1,2;2,4⟧");
    assert_eq!(a.rank, 1);
    assert_eq!(a.rank_how, graph_core::linalg::RankHow::Exact, "階数は正確に 1");
    let r5 = 5f64.sqrt();
    assert!(parallel(&a.kernel[0], &[2.0 / r5, -1.0 / r5, 0.0], 1e-12), "{:?}", a.kernel);
    assert!(parallel(&a.image[0], &[1.0 / r5, 2.0 / r5, 0.0], 1e-12), "{:?}", a.image);
    assert_eq!(t, "det A = 0 · 階数 1: 平面が直線 Im A = span{(1, 2)} に潰れる。ker A = span{(2, −1)} の向きが 1 点に潰れる（単射でも全射でもない）");

    let mut m = draw("@linear(⟦1,2;2,4⟧)", 1.0);
    let keys = m.linear_keys();
    let k1 = key_at(&keys, 1.0);
    let parts = drawn_parts(&mut m);
    // 部品は全部で数千点まで（2.3。格子の範囲は f = 8 倍）
    let total: usize = parts.iter().map(|p| p.3.len()).sum();
    assert!(total <= 2000, "点の合計 {total}");
    // 核: 原点を通る線（先。2 点）と平行な線の族（後）。どれも動かす線分
    let kernel: Vec<_> = parts.iter().filter(|p| p.0 == KERNEL).collect();
    assert_eq!(kernel.len(), 2, "核の部品は原点を通る線と平行な線の族");
    assert!(kernel.iter().all(|p| p.1 == LINES && !p.2));
    assert_eq!(kernel[0].3.len(), 2, "原点を通る核の線は 1 本");
    let (o0, o1) = (kernel[0].3[0], kernel[0].3[1]);
    assert!((o0[0] * 2.0 + o0[1] * 4.0).abs() < 1e-12 && (o1[0] + 2.0 * o1[1]).abs() < 1e-12, "原点を通る核の線: {o0:?} {o1:?}");
    // 平行な線の間隔は格子の間隔（族ごとに 200 本以下）
    let lines = kernel[1].3.len() / 2;
    assert!((2..=200).contains(&lines), "平行な線 {lines} 本");
    // 像: 動かさない線 1 本（直線 y = 2x の上）
    let image: Vec<_> = parts.iter().filter(|p| p.0 == IMAGE).collect();
    assert_eq!(image.len(), 1);
    assert!(image[0].1 == LINES && image[0].2 && image[0].3.len() == 2);
    for q in &image[0].3 {
        assert!((2.0 * q[0] - q[1]).abs() < 1e-5, "像の線の点 {q:?}");
    }
    // 表示範囲を覆う（中心から対角線の長さ）
    let len = ((image[0].3[1][0] - image[0].3[0][0]).powi(2) + (image[0].3[1][1] - image[0].3[0][1]).powi(2)).sqrt();
    assert!(len >= 2.0 * 6.0 * 2f64.sqrt() - 1e-4, "像の線の長さ {len}");

    // s = 1 で、動かす部品のすべての点が直線 2x − y = 0 から 10⁻⁶ 以内
    let mut worst: f64 = 0.0;
    for p in parts.iter().filter(|p| !p.2) {
        for q in &p.3 {
            let w = apply(&k1, q);
            worst = worst.max((2.0 * w[0] - w[1]).abs() / 5f64.sqrt());
        }
    }
    assert!(worst <= 1e-6, "像の直線からの距離 {worst:e}");
    // 核に平行な線 1 本ごとに、s = 1 の点の広がりが 10⁻⁶ 以内（1 点に潰れる）
    for p in &kernel {
        for seg in p.3.chunks_exact(2) {
            let (a, b) = (apply(&k1, &seg[0]), apply(&k1, &seg[1]));
            let spread = (a[0] - b[0]).hypot(a[1] - b[1]);
            assert!(spread <= 1e-6, "{seg:?} の広がり {spread:e}");
            // 動かす前は潰れていない
            let len0 = (seg[0][0] - seg[1][0]).hypot(seg[0][1] - seg[1][1]);
            assert!(len0 > 1.0, "動かす前の長さ {len0}");
        }
    }
    // 途中（s = 0.5）では潰れていない
    let k5 = key_at(&keys, 0.5);
    let seg = &kernel[0].3;
    let (a5, b5) = (apply(&k5, &seg[0]), apply(&k5, &seg[1]));
    assert!((a5[0] - b5[0]).hypot(a5[1] - b5[1]) > 1.0);
    // 文は計算エンジンの入口でも同じ
    let tx = m.linear_texts();
    assert!(tx.split('\n').nth(1).is_some_and(|l| l.contains("Im A = span{(1, 2)}")), "{tx}");
}

#[test]
fn zero_matrix_collapses_to_the_origin() {
    let (a, t) = analysis_texts("⟦0,0;0,0⟧");
    assert_eq!(a.rank, 0);
    assert!(t.contains("階数 0: すべての点が原点に写る"), "{t}");
    let mut m = draw("@linear(⟦0,0;0,0⟧)", 1.0);
    let parts = drawn_parts(&mut m);
    // 核は平面全体なので線は出さない（全部の部品が原点へ縮む）。像は原点の点
    assert!(parts.iter().all(|p| p.0 != KERNEL), "核の線は無い");
    let image: Vec<_> = parts.iter().filter(|p| p.0 == IMAGE).collect();
    assert_eq!(image.len(), 1);
    assert_eq!((image[0].1, image[0].2, image[0].3.clone()), (TIPS, true, vec![[0.0, 0.0, 0.0]]));
}

#[test]
fn full_rank_has_no_kernel_or_image_parts() {
    for src in ["⟦2,1;1,2⟧", "⟦1,2;2,4.000001⟧"] {
        let (a, t) = analysis_texts(src);
        assert_eq!(a.rank, 2, "{src}");
        assert!(t.ends_with("階数 2（単射・全射。逆行列がある）"), "{src}: {t}");
        let mut m = draw(&format!("@linear({src})"), 1.0);
        let parts = drawn_parts(&mut m);
        let n = parts.iter().filter(|p| p.0 == KERNEL || p.0 == IMAGE).count();
        assert_eq!(n, 0, "{src}: 核と像の部品 {n} 個");
    }
}

#[test]
fn kernel_lines_for_other_directions() {
    // 核が x 軸（⟦0,1;0,1⟧）・y 軸（⟦1,0;0,0⟧）・無理数の向き（√2）でも、どの線も 1 点に潰れ、像の直線に乗る
    for (src, image) in [("⟦0,1;0,1⟧", [1.0, 1.0]), ("⟦1,0;0,0⟧", [1.0, 0.0]), ("⟦1,sqrt(2);1,sqrt(2)⟧", [1.0, 1.0]), ("⟦1,2;2,4⟧", [1.0, 2.0])] {
        for step in [1.0, 0.5, 0.01] {
            let mut m = draw(&format!("@linear({src})"), step);
            let keys = m.linear_keys();
            let k1 = key_at(&keys, 1.0);
            let parts = drawn_parts(&mut m);
            let kernel: Vec<_> = parts.iter().filter(|p| p.0 == KERNEL).collect();
            assert_eq!(kernel.len(), 2, "{src}");
            assert!(kernel[1].3.len() / 2 <= 200, "{src} 間隔 {step}: {} 本", kernel[1].3.len() / 2);
            let scale = 30.0; // 格子の箱（表示範囲の 8 倍）の点を写した大きさの程度
            for p in &kernel {
                for seg in p.3.chunks_exact(2) {
                    let (a, b) = (apply(&k1, &seg[0]), apply(&k1, &seg[1]));
                    let spread = (a[0] - b[0]).hypot(a[1] - b[1]);
                    assert!(spread <= 1e-6 * scale, "{src}: 広がり {spread:e}");
                    let cross = (a[0] * image[1] - a[1] * image[0]).abs();
                    assert!(cross <= 1e-6 * scale, "{src}: 像からの距離 {cross:e}");
                }
            }
        }
    }
}

#[test]
fn approx_rank_wording() {
    // 丸め誤差より大きい特異値を 0 とみなした階数は「≈」と基準の文（`@rank` の行と同じ）。部品は出す
    let src = "⟦sqrt(2),2;1,sqrt(2)+10^(-10)⟧";
    let (a, t) = analysis_texts(src);
    assert!(matches!(a.rank_how, graph_core::linalg::RankHow::Approx(..)));
    assert!(t.contains("階数 ≈ 1: 平面が直線 Im A ≈ span{") && t.contains("ker A ≈ span{"), "{t}");
    assert!(t.contains("（単射でも全射でもない。数値の階数。特異値 "), "{t}");
    let mut m = draw(&format!("@linear({src})"), 1.0);
    let parts = drawn_parts(&mut m);
    assert_eq!(parts.iter().filter(|p| p.0 == KERNEL).count(), 2);
    assert_eq!(parts.iter().filter(|p| p.0 == IMAGE).count(), 1);
    // 丸め（Rounding）は言い切る
    let (_, t) = analysis_texts("⟦sqrt(2),2;1,sqrt(2)⟧");
    assert!(t.contains("階数 1: 平面が直線 Im A = span{") && !t.contains("≈ 1"), "{t}");
}

#[test]
fn ker_and_im_rows_are_unchanged() {
    // `@ker`・`Im`・`@rank` の行（M7）の説明は今のまま
    let kind = |src: &str| {
        graph_core::definitions("");
        graph_core::plot(src, &[-3.0, 3.0, -3.0, 3.0, -3.0, 3.0], 40, 24, "t", &[0.0, 5.0], "", &[], "", 3, &[0, 1, 2], &[0.0; 3], &[f64::NAN; 6], "", &[], 16, &[0.0; 10], &[0.0; 5], 0.0, 0, false, true, 1, false, 0)
            .unwrap_or_else(|_| panic!("{src} が描けない"))
            .kind()
    };
    assert!(kind("@ker(⟦1,2;2,4⟧)").contains("ker A = span{(2, −1)}"), "{}", kind("@ker(⟦1,2;2,4⟧)"));
    assert!(kind("@rank(⟦1,2;2,4⟧)").starts_with("rank = 1"), "{}", kind("@rank(⟦1,2;2,4⟧)"));
}

// ---- 不具合予想の確かめ（BF0）で再現したもの ----

/// 線形写像の行の文（種類・det と階数・固有値・特異値）
fn lm_texts(src: &str) -> graph_core::linear_map::Texts {
    let map = from_expr(&parse(src).unwrap(), &Params::new(), false).unwrap();
    let a = analyze(&map.factors[0]);
    texts(&map, &a)
}

#[test]
fn rank_with_one_third() {
    let _d = graph_core::expand::install(graph_core::expand::Defs::parse("", &Default::default()));
    let r = graph_core::equation::eval_constant("@rank(⟦1/3,1;1,3⟧)");
    assert_eq!(r, Ok(1.0));
    let t = lm_texts("⟦1/3,1;1,3⟧").det_rank;
    assert!(t.contains("階数 1"), "{t}");
}

/// 成分の式から有理数で正確に（BF2。#350・#351）: 分数の成分は正確に、根号の成分は丸め（「0 かどうかは確かめられない」）のまま
#[test]
fn exactness_follows_the_written_entries() {
    let _d = graph_core::expand::install(graph_core::expand::Defs::parse("", &Default::default()));
    let rank_how = |src: &str| analyze(&from_expr(&parse(src).unwrap(), &Params::new(), false).unwrap().factors[0]).rank_how;
    // 1/3 は 1/3 のまま掃き出す: 核 span{(3, −1)}・det A = 0
    assert_eq!(rank_how("⟦1/3,1;1,3⟧"), graph_core::linalg::RankHow::Exact);
    let t = lm_texts("⟦1/3,1;1,3⟧").det_rank;
    assert!(t.starts_with("det A = 0 · 階数 1") && t.contains("ker A = span{(3, −1)}"), "{t}");
    // √2（#124）・√5・黄金比は丸め
    for src in ["⟦sqrt(2),1;2,sqrt(2)⟧", "⟦sqrt(5),5;1,sqrt(5)⟧", "⟦(1+sqrt(5))/2,1;1,2/(1+sqrt(5))⟧"] {
        assert_eq!(rank_how(src), graph_core::linalg::RankHow::Rounding, "{src}");
        let t = lm_texts(src).det_rank;
        assert!(t.contains("0 かどうかは確かめられない") && t.contains("階数 1"), "{src}: {t}");
    }
    assert_eq!(graph_core::equation::eval_constant("@rank(⟦sqrt(5),5;1,sqrt(5)⟧)"), Ok(1.0));
    assert_eq!(graph_core::equation::eval_constant("@dim(@ker(⟦1/3,1;1,3⟧))"), Ok(1.0));
    // 打った小数・10 のべきは今までどおり正確（#124）
    assert_eq!(rank_how("⟦1,1;1,1.000000000001⟧"), graph_core::linalg::RankHow::Exact);
    assert_eq!(rank_how("⟦1,1;1,1+10^(-12)⟧"), graph_core::linalg::RankHow::Exact);
    // 有理数の因子の積（段に分けた合成）も正確
    let map = from_expr(&parse("⟦1/3,0;0,1⟧⟦1,3;1,3⟧").unwrap(), &Params::new(), true).unwrap();
    let a = analyze(&graph_core::linear_map::product(&map));
    assert_eq!((a.rank, a.rank_how), (1, graph_core::linalg::RankHow::Exact));
}
