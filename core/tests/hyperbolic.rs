//! 双曲幾何とアポロニウスのガスケット（`docs/plan-fractal-hyperbolic.md` の Y2。Y0・Y1 のテストもここに足す）

use graph_core::apollonius::{gap, gasket, start};
use graph_core::{definitions, plot};

/// 深さ 1 で増える円の曲率は {3, 6, 6, 15}
#[test]
fn first_level_curvatures() {
    let (circles, levels) = gasket(-1.0, 2.0, 2.0, 1, 0.0).unwrap();
    let mut ks: Vec<f64> = circles[levels[1].clone()].iter().map(|c| c.k).collect();
    ks.sort_by(f64::total_cmp);
    assert_eq!(ks, vec![3.0, 6.0, 6.0, 15.0]);
    let first: Vec<f64> = circles[levels[0].clone()].iter().map(|c| c.k).collect();
    assert_eq!(first, vec![-1.0, 2.0, 2.0, 3.0]);
}

/// 深さ 6 まで: 曲率は全部整数、円の数は 2 + 2·3ⁿ、どの新しい円も、隙間を囲む 3 つの円に接する
#[test]
fn integral_gasket_to_depth_six() {
    for n in 0..=6 {
        let (circles, _) = gasket(-1.0, 2.0, 2.0, n, 0.0).unwrap();
        assert_eq!(circles.len(), 2 + 2 * 3usize.pow(n as u32), "深さ {n}");
    }
    let (circles, _) = gasket(-1.0, 2.0, 2.0, 6, 0.0).unwrap();
    for c in &circles {
        assert!((c.k - c.k.round()).abs() < 1e-9, "整数でない曲率 {}", c.k);
    }
    // 接しているかは、全部の組のうち「ほぼ接している」組で見る代わりに、各円が外の円の中にあり、
    // 円どうしが重ならない（中心の距離 ≥ 半径の和 − 1e-9）ことと、接している組の数で確かめる
    let mut tangent = 0usize;
    for (i, a) in circles.iter().enumerate() {
        for b in &circles[i + 1..] {
            let g = gap(a, b);
            if g < 1e-9 {
                tangent += 1;
            } else if a.k > 0.0 && b.k > 0.0 {
                assert!((a.z - b.z).norm() > a.radius() + b.radius() - 1e-9, "重なっている {a:?} {b:?}");
            }
        }
    }
    // 初めの 4 つで 6 組、新しい円ごとに 3 組
    assert_eq!(tangent, 6 + 3 * (circles.len() - 4), "接している組の数");
}

/// 曲率が整数でない例（−2, 3, 6）と、間違った入力
#[test]
fn other_curvatures_and_errors() {
    let first = start(-2.0, 3.0, 6.0).unwrap();
    for (i, a) in first.iter().enumerate() {
        for b in &first[i + 1..] {
            assert!(gap(a, b) < 1e-9, "{a:?} {b:?}");
        }
    }
    let (circles, _) = gasket(-2.0, 3.0, 6.0, 4, 0.0).unwrap();
    assert_eq!(circles.len(), 2 + 2 * 81);
    assert!(start(1.0, 2.0, 2.0).is_err());
    assert!(start(-1.0, 0.5, 2.0).is_err());
}

/// 画面と同じ入口: 1 行の @apollonius(n) が円の線になる
#[test]
fn line_draws_circles() {
    definitions("");
    let m = plot(
        "@apollonius(3)", &[-1.5, 1.5, -1.5, 1.5, -1.5, 1.5], 40, 24, "t", &[0.0, 1.0], "", &[], "", 3, &[0, 1, 2], &[0.0; 3],
        &[f64::NAN; 6], "", &[], 16, &[0.0; 10], &[0.0; 5], 0.0, 0, false, false, 1, false, 0,
    )
    .unwrap_or_else(|_| panic!("描けない"));
    assert!(m.kind().contains("円 56 個"), "{}", m.kind());
    let pos = m.positions();
    // 点は全部、外の円（半径 1）の中か上
    assert!(pos.chunks(3).filter(|p| p[0].is_finite()).all(|p| p[0].hypot(p[1]) <= 1.0 + 1e-5));
    assert_eq!(pos.chunks(3).filter(|p| p[0].is_nan()).count(), 55, "円の区切り");
}
