// 複素数のリストの点（#273。文書 3 の Y3 で見つけた）
use graph_core::{definitions, plot};

/// 2D 表示で描いた点（重なりを除き、0.01 の格子に丸めて並べたもの）
fn drawn_points(src: &str) -> Vec<(i64, i64)> {
    definitions("");
    let m = plot(
        src, &[-5.0, 5.0, -5.0, 5.0, -5.0, 5.0], 40, 24, "t", &[0.0, 1.0], "", &[], "", 3, &[0, 1, 2], &[0.0; 3], &[f64::NAN; 6], "", &[], 16,
        &[0.0; 10], &[0.0; 5], 0.0, 0, false, true, 1, false, 0,
    )
    .unwrap_or_else(|_| panic!("描けない: {src}"));
    let mut pts: Vec<(i64, i64)> =
        m.positions().chunks(3).filter(|p| p[0].is_finite()).map(|p| ((p[0] as f64 * 100.0).round() as i64, (p[1] as f64 * 100.0).round() as i64)).collect();
    pts.sort();
    pts.dedup();
    pts
}

/// 虚部の違う複素数のリストは、要素ごとに 1 点（実部と虚部の組み合わせの直積にしない）
#[test]
#[ignore = "#273: complex_plane が (Re f, Im f) に分けてからリストを展開するので、実部と虚部の直積の点になる"]
fn complex_list_draws_one_point_per_item() {
    assert_eq!(drawn_points("[1 + 2 i, 3 + 4 i]"), vec![(100, 200), (300, 400)]);
}

/// 虚部が同じリスト（README の例 [1, 2, 3] + i）は今も正しい
#[test]
fn complex_list_with_common_imaginary_part() {
    assert_eq!(drawn_points("[1, 2, 3] + i"), vec![(100, 100), (200, 100), (300, 100)]);
}
