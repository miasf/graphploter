// 関数にリストを渡す（要素ごとに計算する）・定義した関数の等高線 f(x, y) = c（2026-12-22 に見つけた）
use graph_core::{definitions, mesh, plot, MeshResult};

/// 画面と同じ入口（定義の行の後に、描く行そのもの）で、2D 表示に描く
fn draw(defs: &str, src: &str) -> MeshResult {
    mesh::set_fixed_timing(true);
    definitions(&format!("{defs}\n{src}"));
    plot(
        src, &[-12.0, 12.0, -12.0, 12.0, -12.0, 12.0], 60, 48, "t", &[0.0, std::f64::consts::TAU], "", &[], "", 3, &[0, 1, 2], &[0.0; 3],
        &[f64::NAN; 6], "", &[], 16, &[0.0; 10], &[0.0; 5], 0.0, 0, false, true, 1, false, 0,
    )
    .unwrap_or_else(|_| panic!("描けない: {src}"))
}

/// 頂点（重なりを除き、0.01 の格子に丸める）
fn points(m: &MeshResult) -> Vec<(i64, i64)> {
    let mut p: Vec<(i64, i64)> =
        m.positions().chunks(3).filter(|p| p[0].is_finite()).map(|p| ((p[0] as f64 * 100.0).round() as i64, (p[1] as f64 * 100.0).round() as i64)).collect();
    p.sort();
    p.dedup();
    p
}

#[test]
fn a_list_argument_is_applied_item_by_item() {
    // p(a) = (a, a²) の a = 1, 2, 3 は放物線の上の 3 点（9 点の格子ではない）
    assert_eq!(points(&draw("p(a)=(a,a^2)", "p([1,2,3])")), vec![(100, 100), (200, 400), (300, 900)]);
    // 名前を替えても、リストを式の中で使っても同じ
    assert_eq!(points(&draw("q(s)=(s,s^2)", "q([0,1,2]+1)")), vec![(100, 100), (200, 400), (300, 900)]);
    // 違う引数の 2 つのリストは、今までどおり組み合わせ（2 × 2 = 4 点）
    assert_eq!(points(&draw("g(a,b)=(a+b,a-b)", "g([1,2],[0,5])")), vec![(100, 100), (200, 200), (600, -400), (700, -300)]);
}

#[test]
fn a_scalar_function_of_a_list_makes_one_curve_per_item() {
    // f(x) = x² + x なら y = f([1, 2]) は y = 2 と y = 6 だけ（1² + 2 = 3・2² + 1 = 5 は出ない）
    let ys: std::collections::BTreeSet<i64> = points(&draw("f(x)=x^2+x", "y=f([1,2])")).into_iter().map(|p| p.1).collect();
    assert_eq!(ys.into_iter().collect::<Vec<_>>(), vec![200, 600]);
    // 入れ子でも、内側の値ごとに 1 つ: f(f(1)) = 6・f(f(0)) = 0
    let ys: std::collections::BTreeSet<i64> = points(&draw("f(x)=x^2+x", "y=f(f([0,1]))")).into_iter().map(|p| p.1).collect();
    assert_eq!(ys.into_iter().collect::<Vec<_>>(), vec![0, 600]);
}

#[test]
fn a_parametric_function_of_a_list_draws_one_curve_per_item() {
    // 半径 2 と 5 の円が 1 つずつ（横 2・縦 5 の楕円は出ない）
    let m = draw("c(a)=(a cos(t),a sin(t))", "c([2,5])");
    let mut seen = [false; 2];
    for p in m.positions().chunks(3).filter(|p| p[0].is_finite()) {
        let r = (p[0] as f64).hypot(p[1] as f64);
        let k = usize::from(r > 3.5);
        assert!((r - [2.0, 5.0][k]).abs() < 1e-4, "半径 {r}");
        seen[k] = true;
    }
    assert_eq!(seen, [true, true]);
}

#[test]
fn a_second_row_f_equals_constant_is_the_level_curve() {
    // f が上の行で定義してあれば、f(x, y) = 4 は半径 2 の円
    for (defs, src, r) in [
        ("f(x,y)=x^2+y^2", "f(x,y)=4", 2.0),
        ("f(x,y)=sqrt(9-x^2-y^2)", "f(x,y)=1", 8f64.sqrt()),
        ("h(x,y)=sqrt(4-sqrt(x^2+y^2))", "h(x,y)=1", 3.0),
    ] {
        let m = draw(defs, src);
        assert!(m.kind().starts_with("陰関数"), "{src}: {}", m.kind());
        let p: Vec<f64> = m.positions().chunks(3).filter(|p| p[0].is_finite()).map(|p| (p[0] as f64).hypot(p[1] as f64)).collect();
        assert!(p.len() > 50 && p.iter().all(|q| (q - r).abs() < 0.02), "{src}: {:?}", p.iter().take(4).collect::<Vec<_>>());
    }
    // 右辺が式でも、方程式（f = x² + y² と x + y が等しい所は、(1/2, 1/2) を中心の円）
    let m = draw("f(x,y)=x^2+y^2", "f(x,y)=x+y");
    let p: Vec<f64> = m.positions().chunks(3).filter(|p| p[0].is_finite()).map(|p| (p[0] as f64 - 0.5).hypot(p[1] as f64 - 0.5)).collect();
    assert!(p.len() > 20 && p.iter().all(|q| (q - 0.5f64.sqrt()).abs() < 0.02));
}

#[test]
fn the_first_definition_and_a_repeated_copy_stay_definitions() {
    assert!(draw("", "f(x,y)=x^2+y^2").kind().starts_with("f の定義"));
    // まったく同じ定義をもう 1 度書いた行は、方程式（いつも真）でなく定義のまま
    assert!(draw("f(x,y)=x^2+y^2", "f(x,y)=x^2+y^2").kind().starts_with("f の定義"));
    assert!(draw("f(x)=x^2", "f(x)=x^2").kind().starts_with("f の定義"));
    // 1 変数: f(x) = 4 は x = ±2 の縦の線
    let xs: std::collections::BTreeSet<i64> = points(&draw("f(x)=x^2", "f(x)=4")).into_iter().map(|p| p.0).collect();
    assert_eq!(xs.into_iter().collect::<Vec<_>>(), vec![-200, 200]);
}
