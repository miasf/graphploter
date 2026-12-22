//! 逆関数の枝（文書 13 `docs/plan-relations.md` の MP1）: 単調な区間に分けて、区間ごとの線と鏡映を描く

use graph_core::parser::parse;
use graph_core::relation::branches::{monotone, trace, BranchError, Monotone, MAX_MONOTONE};
use graph_core::{branch_style, definitions, plot, MeshResult};
use std::f64::consts::{FRAC_PI_2, PI};

fn intervals(src: &str, lo: f64, hi: f64) -> Result<Vec<Monotone>, BranchError> {
    monotone(&parse(src).unwrap(), "x", (lo, hi), &Default::default())
}

/// 2D 表示で描く（表示範囲 [−5, 5]²）。`defs` はほかの行（定義）、`on` は ⚙「逆関数の枝」
fn draw(defs: &str, src: &str, on: bool) -> MeshResult {
    definitions(defs);
    if on {
        branch_style(true, &[]);
    }
    let dom = [-5.0, 5.0, -5.0, 5.0, -1.0, 1.0];
    plot(src, &dom, 150, 80, "", &[], "", &[], "", 3, &[0, 1, 2], &[0.0; 3], &[f64::NAN; 6], "", &[], 16, &[0.0; 10], &[0.0; 5], 0.0, 0, false, true, 1, false, 0)
        .unwrap_or_else(|_| panic!("{src} が描けない"))
}

/// sin x（[−5, 5]）: 区間の端が ±π/2・±3π/2 から 10⁻⁹ 以内。向きは 増・減・増・減・増、両端は範囲の端
#[test]
fn sine_turning_points() {
    let m = intervals("sin(x)", -5.0, 5.0).unwrap();
    assert_eq!(m.len(), 5, "{m:?}");
    let want = [-1.5 * PI, -FRAC_PI_2, FRAC_PI_2, 1.5 * PI];
    for (k, w) in want.iter().enumerate() {
        assert!((m[k].hi - w).abs() <= 1e-9, "{k}: {} と {w}", m[k].hi);
        assert_eq!(m[k].hi, m[k + 1].lo);
    }
    assert_eq!(m.iter().map(|m| m.dir).collect::<Vec<_>>(), vec![1, -1, 1, -1, 1]);
    assert!(m[0].lo_edge && m[4].hi_edge && !m[0].lo_open && !m[4].hi_open);
    assert!(m[1..4].iter().all(|m| !m.lo_edge && !m.hi_edge && !m.lo_open && !m.hi_open));
    assert_eq!((m[0].lo, m[4].hi), (-5.0, 5.0));
}

/// [−π/2, π/2] の枝の鏡映 (sin t, t) が arcsin x と 1000 点で 10⁻⁹ 以内
#[test]
fn principal_branch_is_arcsin() {
    let m = intervals("sin(x)", -5.0, 5.0).unwrap();
    let b = m[2];
    let pts = trace(&parse("sin(x)").unwrap(), "x", &b, &Default::default(), 1000, 0.1, 1e6).unwrap();
    assert!(pts.len() >= 1000, "{}", pts.len());
    assert!(pts.iter().all(|p| p.0.is_finite()), "切れ目が無い");
    let mut worst = 0.0f64;
    for &(t, v) in &pts {
        // 鏡映の点は (x, y) = (sin t, t)
        worst = worst.max((t - v.asin()).abs());
    }
    assert!(worst <= 1e-9, "最大のずれ {worst}");
    // 鏡映の点の x は [−1, 1] を端から端まで
    assert!((pts[0].1 + 1.0).abs() < 1e-12 && (pts[pts.len() - 1].1 - 1.0).abs() < 1e-12);
}

/// x³ は区間 1 つ（f′(0) = 0 でも符号が変わらない）、x² は 2 つ（減る・増える）
#[test]
fn cube_and_square() {
    let m = intervals("x^3", -5.0, 5.0).unwrap();
    assert_eq!(m.len(), 1, "{m:?}");
    assert_eq!(m[0].dir, 1);
    let m = intervals("x^2", -5.0, 5.0).unwrap();
    assert_eq!(m.iter().map(|m| m.dir).collect::<Vec<_>>(), vec![-1, 1]);
    assert!(m[0].hi.abs() <= 1e-9);
    // 3 次式の極大・極小
    let m = intervals("x^3-3x", -5.0, 5.0).unwrap();
    assert_eq!(m.iter().map(|m| m.dir).collect::<Vec<_>>(), vec![1, -1, 1]);
    assert!((m[0].hi + 1.0).abs() <= 1e-9 && (m[1].hi - 1.0).abs() <= 1e-9);
}

/// 極（tan x の ±π/2・±3π/2）と定義域の端（√x は 0 を含む、log x は含まない）で切る
#[test]
fn poles_and_domain_ends() {
    let m = intervals("tan(x)", -5.0, 5.0).unwrap();
    assert_eq!(m.len(), 5, "{m:?}");
    assert!(m.iter().all(|m| m.dir == 1));
    for (k, w) in [-1.5 * PI, -FRAC_PI_2, FRAC_PI_2, 1.5 * PI].iter().enumerate() {
        assert!((m[k].hi - w).abs() <= 1e-9 && m[k].hi_open && m[k + 1].lo_open, "{k}: {:?}", m[k]);
    }
    let m = intervals("sqrt(x)", -5.0, 5.0).unwrap();
    assert_eq!(m.len(), 1);
    assert_eq!((m[0].lo, m[0].lo_open, m[0].lo_edge), (0.0, false, false));
    let m = intervals("ln(x)", -5.0, 5.0).unwrap();
    assert_eq!((m[0].lo, m[0].lo_open), (0.0, true));
}

/// 12 区間を超えたら「多すぎる」
#[test]
fn too_many_intervals() {
    // 停留点 π/2 + kπ（k = −5〜5）の 11 個で 12 区間、k = 6 も入ると 13 区間で多すぎる
    assert!(intervals("sin(x)", -16.5, 18.0).is_ok_and(|m| m.len() == MAX_MONOTONE));
    assert!(matches!(intervals("sin(x)", -16.5, 21.0), Err(BranchError::TooMany(13))));
    assert!(matches!(intervals("sin(x)", -30.0, 30.0), Err(BranchError::TooMany(n)) if n > MAX_MONOTONE));
}

/// 定義の行: グラフ（実線）と鏡映（破線）を区間ごとに、明暗を交互に。⚙ を入れなくても「使える行か」は返す
#[test]
fn definition_row() {
    let off = draw("f(x)=sin(x)", "f(x)=sin(x)", false);
    assert!(off.branches_available());
    assert!(off.inverse_branches().is_empty());
    let mut on = draw("f(x)=sin(x)", "f(x)=sin(x)", true);
    let info = on.inverse_branches();
    // [状態, 下, 上, 行の種類, n, (下, 上, 向き, 印) × n]
    assert_eq!(&info[..5], &[1.0, -5.0, 5.0, 0.0, 5.0], "{info:?}");
    assert_eq!(info.len(), 5 + 4 * 5);
    assert!((info[5 + 4 * 2] + FRAC_PI_2).abs() <= 1e-9);
    assert_eq!(info[5 + 3], 4.0, "1 つ目の区間の下の端は範囲の端（明暗 0）");
    assert_eq!(info[5 + 4 + 3], 16.0, "2 つ目の区間は暗い色");
    let parts = on.branch_parts();
    assert_eq!(parts.len(), 4 * 10);
    // 区間 k: グラフ（破線でない）と鏡映（破線）、明暗は k の偶奇
    for k in 0..5 {
        assert_eq!(&parts[8 * k + 2..8 * k + 4], &[(k % 2) as u32, 0]);
        assert_eq!(&parts[8 * k + 6..8 * k + 8], &[(k % 2) as u32, 1]);
    }
    let lines = on.take_branch_lines();
    let n = parts[1] as usize;
    // 1 つ目のグラフの点は (t, sin t)
    for p in lines[..3 * n].chunks_exact(3) {
        assert!(((p[0] as f64).sin() - p[1] as f64).abs() < 1e-5, "{p:?}");
    }
    // 絵（式の線）は ⚙ によらず同じ
    assert_eq!(off.positions(), on.positions());
}

/// y = f⁻¹(x) の行: 鏡映を区間ごとの色の実線で（範囲は縦の座標）。⚙ を入れなくても今の絵のまま
#[test]
fn inverse_row() {
    let off = draw("f(x)=x^2", "y=f^(-1)(x)", false);
    assert!(off.branches_available());
    let on = draw("f(x)=x^2", "y=f^(-1)(x)", true);
    let info = on.inverse_branches();
    assert_eq!(&info[..5], &[1.0, -5.0, 5.0, 1.0, 2.0], "{info:?}");
    let parts = on.branch_parts();
    assert_eq!(parts.len(), 8);
    assert_eq!((parts[2], parts[3], parts[6], parts[7]), (0, 0, 1, 0));
    assert_eq!(off.positions(), on.positions());
    // 関数の定義の行でも逆関数の行でもない行は使えない
    assert!(!draw("", "y=x^2", false).branches_available());
    assert!(!draw("", "y=sin(x)", true).branches_available());
}

/// 区間つきの写像の逆関数（#385 の 6）: 縦は定義域 [0, 2] の中だけ（x² の負の枝 −√x は出ない）
#[test]
fn inverse_of_a_map_on_an_interval() {
    for (defs, f) in [
        ("@arrow g=⦃(x,y)∣((x,y)∈[0,2]×ℝ)∧(y=x^(2))⦄", (|t| t * t) as fn(f64) -> f64),
        ("@arrow g=⦃(x,y)∣((x,y)∈[0,2]×[0,10])∧(y=x^(3)+x)⦄", |t| t * t * t + t),
    ] {
        let m = draw(defs, "y=g^(-1)(x)", false);
        let at: Vec<[f64; 2]> = m.positions().chunks_exact(3).map(|p| [p[0] as f64, p[1] as f64]).filter(|p| p[0].is_finite() && p[1].is_finite()).collect();
        assert!(at.len() > 50, "{}", at.len());
        for p in &at {
            assert!((-1e-6..=2.0 + 1e-6).contains(&p[1]) && (f(p[1]) - p[0]).abs() < 1e-4, "{defs}: {p:?}");
        }
    }
}

/// 画面 V を渡すと、区間は画面の中で数えて切る（線は計算する範囲の全部）。明暗は計算する範囲の中の番号の偶奇
#[test]
fn counted_in_view() {
    definitions("f(x)=sin(x)");
    branch_style(true, &[-1.0, 1.0, -1.0, 1.0]);
    let dom = [-5.0, 5.0, -5.0, 5.0, -1.0, 1.0];
    let m = plot("f(x)=sin(x)", &dom, 150, 80, "", &[], "", &[], "", 3, &[0, 1, 2], &[0.0; 3], &[f64::NAN; 6], "", &[], 16, &[0.0; 10], &[0.0; 5], 0.0, 0, false, true, 1, false, 0).unwrap();
    let info = m.inverse_branches();
    // 画面 [−1, 1] の中は [−π/2, π/2] の枝 1 つ（計算する範囲の 3 番目なので明暗 0）。両端は画面で切った範囲の端
    assert_eq!(info, vec![1.0, -1.0, 1.0, 0.0, 1.0, -1.0, 1.0, 1.0, 12.0]);
    assert_eq!(m.branch_parts().len(), 4 * 10);
}

/// 区間が多すぎるときは、状態 2 と見つけた数だけ（線は無い）
#[test]
fn too_many_in_plot() {
    let mut m = draw("f(x)=sin(10x)", "f(x)=sin(10x)", true);
    let info = m.inverse_branches();
    assert_eq!(info[0], 2.0, "{info:?}");
    assert!(info[4] > MAX_MONOTONE as f64);
    assert!(m.take_branch_lines().is_empty());
}
