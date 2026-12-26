//! 順序: 上の集合・上界と上限・極大元と最大元（`docs/plan-relations.md` の PO0。文書 13）。
//! 式は latex.ts が変えた後の、計算エンジンの文字（`\sup S` は `@supof(S)`、`\operatorname{ub}(S)` は `@ub(S)`、`\preceq` は `≼`）で書く

use graph_core::equation::compile;
use graph_core::eval::Params;
use graph_core::expand::{install, Defs};
use graph_core::parser::SetE;
use graph_core::relation::judge::Tri;
use graph_core::relation::order::{self, Extent, Extremal, Order};

const DISK: &str = "S=⦃(x,y)∣x^(2)+y^(2)<=1⦄";
const SQUARE: &str = "S=⦃(x,y)∣0<=x<=1∧0<=y<=1⦄";
const TRIANGLE: &str = "S=⦃(x,y)∣x+y<=1∧x>=0∧y>=0⦄";
const HALF_OPEN: &str = "S=⦃x∣0<=x<1⦄";
const DIVIDES: &str = "A=⦃1,2,3,4,5,6,7,8,9,10,11,12⦄\na≼b⇔(a,b)∈A×A∧a∣b";
/// 調べる範囲（表示の箱を決めずに直接呼ぶとき）と、画素の大きさ（列の幅）
const RANGE: [f64; 4] = [-5.0, 5.0, -5.0, 5.0];
const PIXEL: f64 = 10.0 / order::COLUMNS as f64;

/// 画面と同じ入口（2D 表示、表示範囲 ±5）で描いた結果
fn plot(src: &str, defs: &str) -> graph_core::MeshResult {
    graph_core::mesh::set_fixed_timing(true);
    graph_core::definitions(defs);
    graph_core::plot(src, &[-5.0, 5.0, -5.0, 5.0, -5.0, 5.0], 150, 80, "t", &[0.0, 5.0], "", &[], "", 3, &[0, 1, 2], &[0.0; 3], &[f64::NAN; 6], "", &[], 16, &[0.0; 10], &[0.0; 5], 0.0, 0, false, true, 1, false, 0)
        .unwrap_or_else(|_| panic!("{src} が描けない"))
}

/// 描いた頂点の (x, y)（同じ点は 1 つ）
fn points(m: &graph_core::MeshResult) -> Vec<(f64, f64)> {
    let mut v: Vec<(f64, f64)> = m.positions().chunks_exact(3).filter(|c| c.iter().all(|v| v.is_finite())).map(|c| (c[0] as f64, c[1] as f64)).collect();
    v.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.total_cmp(&b.1)));
    v.dedup();
    v
}

/// 行の誤り（描けなければその文、描ければ空）
fn error_of(src: &str, defs: &str) -> String {
    let _d = install(Defs::parse(defs, &Params::new()));
    compile(src).err().unwrap_or_default()
}

/// 名前の集合の上の側（`up`）・下の側を、既定の順序で調べる
fn extent(defs: &str, name: &str, up: bool) -> Extent {
    // 混んだ機械で証明の時間が切れると「時間の中で決められない」になる（`time_limits.rs`）。ここは答えだけを見る
    graph_core::mesh::set_fixed_timing(true);
    let _d = install(Defs::parse(defs, &Params::new()));
    order::analyze(&SetE::Named(name.into()), &Order::Natural { flip: false }, &Params::new(), up, Some(RANGE)).unwrap()
}

/// 単位円板・成分ごとの順序: sup S = (1, 1)（10⁻⁶ 以内）で max S は無い。極大元の線は第 1 象限の円弧（画素 2 つ以内）、極小元は第 3 象限
#[test]
fn unit_disk_componentwise() {
    let e = extent(DISK, "S", true);
    assert!((e.bound[0] - 1.0).abs() <= 1e-6 && (e.bound[1] - 1.0).abs() <= 1e-6, "{:?}", e.bound);
    assert_eq!(e.attained, Tri::Out);
    assert!(e.greatest().is_none());
    let Extremal::Curves(curves) = &e.extremal else { panic!("{:?}", e.extremal) };
    let pts: Vec<[f64; 2]> = curves.iter().flatten().copied().collect();
    assert!(pts.len() > 50, "{}", pts.len());
    for p in &pts {
        assert!((p[0].hypot(p[1]) - 1.0).abs() <= 2.0 * PIXEL && p[0] >= -2.0 * PIXEL && p[1] >= -2.0 * PIXEL, "{p:?}");
    }
    // 円弧の両端まで届く（(0, 1) と (1, 0) から画素 2 つ以内）
    let near = |q: [f64; 2]| pts.iter().any(|p| (p[0] - q[0]).hypot(p[1] - q[1]) <= 2.0 * PIXEL);
    assert!(near([0.0, 1.0]) && near([1.0, 0.0]));
    // 下の側: inf S = (−1, −1)、極小元は第 3 象限の円弧
    let d = extent(DISK, "S", false);
    assert!((d.bound[0] + 1.0).abs() <= 1e-6 && (d.bound[1] + 1.0).abs() <= 1e-6, "{:?}", d.bound);
    let Extremal::Curves(c) = &d.extremal else { panic!("{:?}", d.extremal) };
    assert!(c.iter().flatten().all(|p| p[0] <= 2.0 * PIXEL && p[1] <= 2.0 * PIXEL));
    // 行: 極大元の線と情報の行の文
    let m = plot("@maximal(S)", DISK);
    assert!(m.kind().contains("sup S = (1, 1) · max S は無い · 極大元は曲線（無限個） · 最大元は無い"), "{}", m.kind());
    let drawn = points(&m);
    assert!(!drawn.is_empty() && drawn.iter().all(|(x, y)| (x.hypot(*y) - 1.0).abs() <= 2.0 * PIXEL && *x > -0.1 && *y > -0.1), "{drawn:?}");
    // sup S の行は点 (1, 1)、max S の行は何も描かずに理由を書く
    let m = plot("@supof(S)", DISK);
    assert!(points(&m).iter().any(|(x, y)| (x - 1.0).abs() < 1e-6 && (y - 1.0).abs() < 1e-6));
    assert!(m.kind().starts_with("上限 sup S（成分ごとの順序）"), "{}", m.kind());
    let m = plot("@maxof(S)", DISK);
    assert!(points(&m).is_empty() && m.kind().contains("max S は無い"), "{}", m.kind());
    // 式の中の値: 最大が無ければ誤り、上限は数・点
    assert!(error_of("y=@maxof(T)", "T=⦃x∣0<=x<1⦄").contains("max T は無い（sup T = 1 は T に入りません）"));
    let m = plot("y=@supof(T)+1", "T=⦃x∣0<=x<1⦄");
    assert!(points(&m).iter().all(|p| (p.1 - 2.0).abs() < 1e-9), "{}", m.kind());
    // 点の定義 P = sup S を、ほかの行で点として使う
    let m = plot("P", &format!("{DISK}\nP=@supof(S)"));
    assert!(points(&m).iter().any(|(x, y)| (x - 1.0).abs() < 1e-6 && (y - 1.0).abs() < 1e-6), "{}", m.kind());
}

/// [0, 1]²: max S = (1, 1)、極大元は 1 つで最大元。{x + y ≤ 1, x ≥ 0, y ≥ 0}: 極大元は斜辺、最大元は無い
#[test]
fn square_and_triangle() {
    let e = extent(SQUARE, "S", true);
    assert_eq!(e.bound, vec![1.0, 1.0]);
    assert_eq!(e.attained, Tri::In);
    assert_eq!(e.extremal, Extremal::Points(vec![vec![1.0, 1.0]]));
    assert_eq!(e.greatest(), Some(&[1.0, 1.0][..]));
    let m = plot("@maximal(S)", SQUARE);
    assert!(m.kind().contains("max S = (1, 1) · 極大元 1 つ = 最大元"), "{}", m.kind());
    assert_eq!(points(&m), vec![(1.0, 1.0)]);
    // 下の側も (0, 0)
    assert_eq!(extent(SQUARE, "S", false).greatest(), Some(&[0.0, 0.0][..]));

    let t = extent(TRIANGLE, "S", true);
    assert_eq!(t.bound, vec![1.0, 1.0]);
    assert_eq!(t.attained, Tri::Out);
    let Extremal::Curves(curves) = &t.extremal else { panic!("{:?}", t.extremal) };
    let pts: Vec<[f64; 2]> = curves.iter().flatten().copied().collect();
    assert!(pts.iter().all(|p| (p[0] + p[1] - 1.0).abs() <= 1e-6 && (0.0..=1.0).contains(&p[0])), "{pts:?}");
    let xs: Vec<f64> = pts.iter().map(|p| p[0]).collect();
    assert!(xs.iter().copied().fold(f64::INFINITY, f64::min) <= 2.0 * PIXEL && xs.iter().copied().fold(0.0, f64::max) >= 1.0 - 2.0 * PIXEL);
    let m = plot("@maximal(S)", TRIANGLE);
    assert!(m.kind().contains("max S は無い · 極大元は曲線（無限個） · 最大元は無い"), "{}", m.kind());
    // 下の側は (0, 0) が最小元
    assert_eq!(extent(TRIANGLE, "S", false).greatest(), Some(&[0.0, 0.0][..]));
}

/// 実数 S = [0, 1): sup S = 1 で max S は無い。[0, 1] なら max S = 1。下の側は min S = 0
#[test]
fn real_intervals() {
    let e = extent(HALF_OPEN, "S", true);
    assert_eq!(e.bound, vec![1.0]);
    assert_eq!(e.attained, Tri::Out);
    assert_eq!(e.extremal, Extremal::None);
    let m = plot("@supof(S)", HALF_OPEN);
    assert!(m.kind().contains("sup S = 1 · max S は無い"), "{}", m.kind());
    // 上限は横軸の上の点
    assert_eq!(points(&m), vec![(1.0, 0.0)]);
    assert_eq!(extent(HALF_OPEN, "S", false).greatest(), Some(&[0.0][..]));
    let closed = extent("S=⦃x∣0<=x<=1⦄", "S", true);
    assert_eq!((closed.greatest(), closed.extremal.clone()), (Some(&[1.0][..]), Extremal::Points(vec![vec![1.0]])));
    // 区間・名前でない集合も（文には S と書く）
    let m = plot("@supof([0,2))", "");
    assert!(m.kind().contains("sup S = 2 · max S は無い"), "{}", m.kind());
    // 上に有界でない
    let m = plot("@supof(T)", "T=⦃x∣x>=0⦄");
    assert!(m.kind().contains("sup T は無い（上に有界でない"), "{}", m.kind());
    assert!(points(&m).is_empty());
}

/// 有限集合 A = {1, …, 12} の整除: 極大元は {7, …, 12}（FN2 と同じ）、極小元・最小元は 1、上界は無い。
/// B = {2, 3} の上界は {6, 12}、sup B = 6
#[test]
fn divisibility_on_a_finite_set() {
    let m = plot("@maximal(A)", DIVIDES);
    assert!(m.kind().contains("極大元 7, 8, 9, 10, 11, 12 · 最大元は無い"), "{}", m.kind());
    assert!(m.kind().contains("sup A は無い（上界が無い）"), "{}", m.kind());
    let xs: Vec<f64> = points(&m).iter().map(|p| p.0).collect();
    assert_eq!(xs, vec![7.0, 8.0, 9.0, 10.0, 11.0, 12.0]);
    let m = plot("@minimal(A)", DIVIDES);
    assert!(m.kind().contains("inf A = 1 · min A = 1 · 極小元 1 つ = 最小元"), "{}", m.kind());
    let defs = format!("{DIVIDES}\nB=⦃2,3⦄");
    let m = plot("@supof(B)", &defs);
    assert!(m.kind().contains("sup B = 6 · max B は無い · 極大元 2, 3 · 最大元は無い"), "{}", m.kind());
    let m = plot("@ub(B)", &defs);
    let mut xs: Vec<f64> = points(&m).iter().map(|p| p.0).collect();
    xs.sort_by(f64::total_cmp);
    xs.dedup();
    assert_eq!(xs, vec![6.0, 12.0], "{}", m.kind());
    // 所属: 12 ∈ ub(B)・4 ∉ ub(B)・7 ∈ maximal(A)
    assert!(plot("12∈@ub(B)", &defs).kind().contains("成り立つ"));
    assert!(plot("4∈@ub(B)", &defs).kind().contains("成り立たない"));
    assert!(plot("7∈@maximal(A)", DIVIDES).kind().contains("成り立つ"));
    assert!(plot("6∈@maximal(A)", DIVIDES).kind().contains("成り立たない"));
    // 実数の ≤ の有限集合: sup = max
    let m = plot("@supof(⦃3,1,2⦄)", "");
    assert!(m.kind().contains("sup S = 3 · max S = 3"), "{}", m.kind());
    // 平面の点の有限集合（成分ごと）: 極大元は (1, 3)・(3, 1)、最大元は無い
    let m = plot("@maximal(⦃(1,3),(3,1),(1,1)⦄)", "");
    assert!(m.kind().contains("sup S = (3, 3) · max S は無い · 極大元 (1, 3), (3, 1) · 最大元は無い"), "{}", m.kind());
}

/// 上界の集合 ub(S): 成分ごとの順序なら sup S の上の 4 分の 1 の平面、有限集合なら「かつ」で全部
#[test]
fn upper_bounds() {
    for (src, want) in [("(2,2)∈@ub(S)", "成り立つ"), ("(1,1)∈@ub(S)", "成り立つ"), ("(0.5,2)∈@ub(S)", "成り立たない"), ("(-2,-1)∈@lb(S)", "成り立つ"), ("(0,0)∈@lb(S)", "成り立たない")] {
        let k = plot(src, DISK).kind();
        assert!(k.contains(want), "{src}: {k}");
    }
    let m = plot("@ub(S)", DISK);
    assert!(m.kind().starts_with("上界の集合 ub(S)（成分ごとの順序） · sup S = (1, 1)"), "{}", m.kind());
    assert!(points(&m).iter().all(|(x, y)| *x >= 1.0 - 1e-6 && *y >= 1.0 - 1e-6));
    // 定義の行 U = ub(S) と、その所属
    let defs = format!("{DISK}\nU=@ub(S)");
    assert!(plot("(3,1.5)∈U", &defs).kind().contains("成り立つ"));
    assert!(plot("(3,0.5)∈U", &defs).kind().contains("成り立たない"));
    // 有限集合（成分ごと）: (3, 3) は上界、(3, 2) は上界でない
    assert!(plot("(3,3)∈@ub(⦃(1,3),(3,1)⦄)", "").kind().contains("成り立つ"));
    assert!(plot("(3,2)∈@ub(⦃(1,3),(3,1)⦄)", "").kind().contains("成り立たない"));
    // 実数: ub([0, 1)) = [1, ∞)
    assert!(plot("1∈@ub(S)", HALF_OPEN).kind().contains("成り立つ"));
    assert!(plot("0.99∈@ub(S)", HALF_OPEN).kind().contains("成り立たない"));
    // パラメータの入った集合: a を「使った」に数える（a を動かしたら計算し直す）
    let mut params = Params::new();
    params.insert("a".into(), num_complex::Complex64::new(2.5, 0.0));
    let _d = install(Defs::parse("T=⦃x∣0<=x<=a⦄", &params));
    let v = graph_core::expand::expand(&graph_core::parser::parse("@supof(T)").unwrap(), &params).unwrap();
    assert_eq!(v, graph_core::parser::Expr::Num(2.5));
    assert!(graph_core::expand::used_params().contains(&"a".to_string()), "{:?}", graph_core::expand::used_params());
}

/// 上の集合 {p ∣ a ≼ p}（D13）: ≼ を定義しなければ成分ごとの ≤。a は点の名前でも組でもよい
#[test]
fn upper_sets() {
    for (src, defs) in [
        ("⦃p∣a≼p⦄", "a=(1,2)"),
        ("⦃(x,y)∣(1,2)≼(x,y)⦄", ""),
        ("⦃(x,y)∣a≼(x,y)⦄", "a=(1,2)"),
        ("⦃p∣P≼p⦄", "(x,y)≼(u,v)⇔x<=u∧y<=v\nP=(1,2)"),
    ] {
        let m = plot(src, defs);
        let pts = points(&m);
        assert!(!pts.is_empty() && pts.iter().all(|(x, y)| *x >= 1.0 - 1e-3 && *y >= 2.0 - 1e-3), "{src} [{defs}]: {}", m.kind());
    }
    let defs = "a=(1,2)\nU=⦃p∣a≼p⦄";
    assert!(plot("(1.5,2.5)∈U", defs).kind().contains("成り立つ"));
    assert!(plot("(0.5,3)∈U", defs).kind().contains("成り立たない"));
    // 実数の ≤ と、狭義の ≺（平面はどれかの成分が <）
    assert!(plot("2≼3", "").kind().contains("成り立つ"));
    assert!(plot("(1,2)≺(1,2)", "").kind().contains("成り立たない"));
    assert!(plot("(1,2)≺(1,3)", "").kind().contains("成り立つ"));
    assert!(plot("(1,2)≽(0,2)", "").kind().contains("成り立つ"));
    // ∼ は既定が無いので、定義していなければ今までどおり誤り
    assert!(error_of("x∼y", "").contains("∼ は定義されていません"));
}

/// 誤りの文と、変えてはいけない書き方（関数の max(a, b)・@max(t, a, b)）
#[test]
fn errors_and_unchanged() {
    // ほかの順序の、有限でない集合の上界はまだ調べない
    let rel = "R=⦃(x,y)∣x<=y⦄";
    assert!(error_of("@ub(S,R)", &format!("{DISK}\n{rel}")).contains("まだ調べられません"), "{}", error_of("@ub(S,R)", &format!("{DISK}\n{rel}")));
    // 極大元の所属は有限集合だけ
    assert!(error_of("(1,1)∈@maximal(S)", DISK).contains("1 行にそれだけ"));
    // 集合の演算は値にならない
    assert!(error_of("y=@ub(S)+1", DISK).contains("式の値としては使えません"));
    // 2 つの数の max、範囲の上の最大は今のまま
    let _d = install(Defs::parse("", &Params::new()));
    assert!(compile("y=max(x,1)").is_ok());
    assert!(compile("y=@max(t,0,1) (t-x)^(2)").is_ok());
    drop(_d);
    let m = plot("y=max(x,1)", "");
    assert!(m.kind().starts_with("y = f(x)"), "{}", m.kind());
}

/// 時間（手元の目安）: 平面の集合の上の側（列 512 本のファイバー）が 1 回 100 ms 以内
#[test]
#[cfg_attr(not(feature = "timing"), ignore = "時間だけを測る（--features timing）")]
fn analyze_is_fast() {
    let _d = install(Defs::parse(DISK, &Params::new()));
    order::clear();
    let t = std::time::Instant::now();
    order::analyze(&SetE::Named("S".into()), &Order::Natural { flip: false }, &Params::new(), true, Some(RANGE)).unwrap();
    let ms = t.elapsed().as_secs_f64() * 1e3;
    println!("円板の上の側: {ms:.1} ms");
    assert!(ms < 100.0, "{ms} ms");
}

/// 波括弧の並びの中の名前の点（`\{P, Q\}`）: 組に開いて並べる（画面の確かめで「組 (a, b, c) は式の中では使えません」だった）
#[test]
fn named_points_in_a_finite_set() {
    let defs = "P=(1,2)\nQ=(2,1)";
    let m = plot("@supof(⦃P,Q⦄)", defs);
    assert!(m.kind().contains("sup S = (2, 2) · max S は無い · 極大元 (1, 2), (2, 1)"), "{}", m.kind());
    let m = plot("@ub(⦃P,Q⦄)", defs);
    let pts = points(&m);
    assert!(!pts.is_empty() && pts.iter().all(|(x, y)| *x >= 2.0 - 1e-3 && *y >= 2.0 - 1e-3), "{}", m.kind());
    assert!(plot("@ub(⦃P⦄)", "P=(1,2)").kind().contains("max S = (1, 2)"));
}
