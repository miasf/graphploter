// 名前を付けたリストを 1 つの式の 2 か所以上で使ったら、番号どうしを対応させる（2026-12-23 に決めた。前は全部の組み合わせ）。
// 行にそのまま書いたリストどうし・違う名前のリストどうしは、今までどおり組み合わせの全部
use graph_core::{definitions, mesh, plot, MeshResult};

/// 画面と同じ入口（定義の行の後に、描く行そのもの）で、2D 表示に描く
fn draw(defs: &str, src: &str) -> MeshResult {
    mesh::set_fixed_timing(true);
    definitions(&format!("{defs}\n{src}"));
    plot(
        src, &[-30.0, 30.0, -30.0, 30.0, -30.0, 30.0], 60, 96, "t", &[0.0, std::f64::consts::TAU], "", &[], "", 3, &[0, 1, 2], &[0.0; 3],
        &[f64::NAN; 6], "", &[], 16, &[0.0; 10], &[0.0; 5], 0.0, 0, false, true, 1, false, 0,
    )
    .unwrap_or_else(|_| panic!("描けない: {src}"))
}

/// 点（重なりを除き、0.01 の格子に丸めて、順に並べる）
#[track_caller]
fn points(defs: &str, src: &str, want: &[(f64, f64)]) {
    let m = draw(defs, src);
    let round = |v: f64| (v * 100.0).round() as i64;
    let mut p: Vec<(i64, i64)> = m.positions().chunks(3).filter(|p| p[0].is_finite()).map(|p| (round(p[0] as f64), round(p[1] as f64))).collect();
    p.sort();
    p.dedup();
    let mut w: Vec<(i64, i64)> = want.iter().map(|p| (round(p.0), round(p.1))).collect();
    w.sort();
    assert_eq!(p, w, "{defs} / {src}");
}

#[test]
fn the_same_name_twice_pairs_the_items() {
    points("L=[1,2,3]", "(L,L^2)", &[(1.0, 1.0), (2.0, 4.0), (3.0, 9.0)]);
    // 名前を替えても・順を替えても・3 回でも
    points("K=[3,1]", "(K^2-K,K)", &[(6.0, 3.0), (0.0, 1.0)]);
    // 関数を通しても（f は引数を 2 回使う）
    points("L=[1,2]\nf(x)=x^2+x", "(L,f(L))", &[(1.0, 2.0), (2.0, 6.0)]);
    points("L=[1,2]\nf(x)=x^2+x", "(f(L),L)", &[(2.0, 1.0), (6.0, 2.0)]);
    // 2 つの引数に同じ名前（g は a を 2 回使う）
    points("L=[1,2]\ng(a,b)=(a+b,a*b)", "g(L,L)", &[(2.0, 1.0), (4.0, 4.0)]);
}

#[test]
fn a_list_made_from_the_list_keeps_the_pairs() {
    points("L=[1,2,3]\nM=2L", "(L,M)", &[(1.0, 2.0), (2.0, 4.0), (3.0, 6.0)]);
    points("L=[1,2]\nM=L^2\nN=M+1", "(L,N)", &[(1.0, 2.0), (2.0, 5.0)]);
    // 式で作ったリスト（2 × 2 = 4 個）の名前を 2 回使うと、4 個どうし
    points("N=[1,2]\nM=N+[10,20]", "(M,M)", &[(11.0, 11.0), (12.0, 12.0), (21.0, 21.0), (22.0, 22.0)]);
}

#[test]
fn different_lists_still_make_every_combination() {
    let all = [(1.0, 1.0), (1.0, 2.0), (2.0, 1.0), (2.0, 2.0)];
    points("A=[1,2]\nB=[1,2]", "(A,B)", &all);
    points("", "([1,2],[1,2])", &all);
    points("A=[1,2]", "(A,[1,2])", &all);
    // L は番号どうし、もう 1 つは組み合わせ
    points("L=[1,2]", "(L+[0,10],L)", &[(1.0, 1.0), (11.0, 1.0), (2.0, 2.0), (12.0, 2.0)]);
}

#[test]
fn equations_use_the_pairs() {
    // 円は対角線の上の 3 つだけ（9 つの格子ではない）
    let m = draw("L=[-10,0,10]", "(x-L)^2+(y-L)^2=4");
    let mut seen = [false; 3];
    for p in m.positions().chunks(3).filter(|p| p[0].is_finite()) {
        let k = [-10.0, 0.0, 10.0].iter().position(|c| ((p[0] as f64 - c).hypot(p[1] as f64 - c) - 2.0).abs() < 0.1);
        seen[k.unwrap_or_else(|| panic!("対角線の円の上にない: {p:?}"))] = true;
    }
    assert_eq!(seen, [true; 3]);
}
