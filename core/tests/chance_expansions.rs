//! 確率の展開: キュムラント・組み分け・主効果と交互作用・直交多項式・時刻ごとの推移と見えない状態の列。
//! 答えは手計算（横に書いた）。行の文は、画面から届くもの（`latexToText` の出力）。正しい主張と、1 か所変えた間違いの主張を対に置く。
#[path = "common/view.rs"]
mod view;

use graph_core::exact::Outcome;
use graph_core::scene::{Role, Scene};
use view::Sheet;

/// 前の行（`$a=0.5` はスライダー、`%expand=poly` は見る行の ⚙）と、見る行
fn sheet(defs: &[&str], row: &str) -> (Sheet, usize) {
    let mut rows: Vec<&str> = defs.iter().filter(|d| !d.starts_with(['$', '%'])).copied().collect();
    rows.push(row);
    let mut s = Sheet::new(&rows);
    for d in defs {
        if let Some((n, v)) = d.strip_prefix('$').and_then(|d| d.split_once('=')) {
            s = s.param(n, v.parse().unwrap());
        }
        if let Some((n, v)) = d.strip_prefix('%').and_then(|d| d.split_once('=')) {
            s = s.set(n, v);
        }
    }
    (s, rows.len() - 1)
}

#[track_caller]
fn scene(defs: &[&str], row: &str) -> Scene {
    let (s, k) = sheet(defs, row);
    s.scene(k)
}

#[track_caller]
fn refused(defs: &[&str], row: &str, why: &str) {
    let (s, k) = sheet(defs, row);
    let e = s.error(k);
    assert!(e.contains(why), "{defs:?} {row}: {e}（期待 {why}）");
}

/// 「値 …」の行の値（標本からの ± の値なら落とす）
#[track_caller]
fn value(defs: &[&str], row: &str, want: f64) {
    let got = scene(defs, row).kind;
    assert!(!got.contains('±'), "{defs:?} {row}: 標本から {got}");
    let v: f64 = got.strip_prefix("値 ").and_then(|t| t.split('（').next()).map(|t| t.trim().replace('−', "-")).and_then(|t| t.parse().ok()).unwrap_or_else(|| panic!("{defs:?} {row}: {got}"));
    assert!((v - want).abs() <= 2e-5 * want.abs().max(1e-3), "{defs:?} {row}: {got}（期待 {want}）");
}

/// 両辺の値を並べる行の、同じ・違う
#[track_caller]
fn sides(defs: &[&str], rows: &[(&str, bool)]) {
    for (row, same) in rows {
        let notes = scene(defs, row).notes.join("・");
        assert!(notes.contains(if *same { "同じ値" } else { "違う値" }), "{defs:?} {row}: {notes}");
    }
}

#[track_caller]
fn told(defs: &[&str], row: &str, wants: &[&str]) -> Scene {
    let s = scene(defs, row);
    let all = format!("{}・{}", s.kind, s.notes.join("・"));
    for w in wants {
        assert!(all.contains(w), "{defs:?} {row}: {all}（期待 {w}）");
    }
    s
}

/// 厳密値の欄
#[track_caller]
fn exact(defs: &[&str], row: &str, want: &str) {
    let mut own = [row.to_string()];
    let params = Default::default();
    let _d = graph_core::generic::install(&defs.join("\n"), &mut own, &params).unwrap();
    let r = graph_core::exact::evaluate(&own[0], &params);
    assert!(matches!(r.outcome, Outcome::Found(_)) && r.latex == want, "{defs:?} {row}: {:?} {}（期待 {want}）", r.outcome, r.latex);
}

const QUARTERS: &str = "p_(X)(k)=((1)/(4)) (k=1,2,3,4)";
const BITS: &str = "X,Y∼(0,1)";
const SIGNS: &str = "X,Y∼(-1,1)";

#[test]
fn cumulants_from_moments_and_from_the_law() {
    // 1〜4 が等しい確率: κ₂ = 5/4、κ₃ = 0、κ₄ = −(4⁴ − 1)/120 = −17/8
    value(&[QUARTERS], "{kappa}_1(X)", 2.5);
    value(&[QUARTERS], "{kappa}_2(X)", 1.25);
    value(&[QUARTERS], "{kappa}_3(X)", 0.0);
    value(&[QUARTERS], "{kappa}_4(X)", -2.125);
    // Exp(1): κ_k = (k − 1)!。1 次式 2X + 1 では 2^k 倍
    value(&["X∼ {Exp} (1)"], "{kappa}_3(X)", 2.0);
    value(&["X∼ {Exp} (1)"], "{kappa}_(4)(2X+1)", 96.0);
    // 確率 1/4 で 1: p(1−p)(1−2p) = 3/32
    value(&["B∼ {Ber} (((1)/(4)))"], "{kappa}_3(B)", 3.0 / 32.0);
    // U(0,1): B₄/4 = −1/120。正規分布は 3 次から 0
    value(&["U∼U(0,1)"], "{kappa}_4(U)", -1.0 / 120.0);
    value(&["Z∼N(3,4)"], "{kappa}_3(Z)", 0.0);
    value(&["Z∼N(3,4)"], "{kappa}_2(Z)", 4.0);
    // t(5): 分散 5/3、尖りの超過 6 → 6·25/9
    value(&["T∼t(5)"], "{kappa}_4(T)", 50.0 / 3.0);
    // Z² は自由度 1 のカイ二乗: κ₃ = 2²·2! = 8
    value(&["Z∼N(0,1)"], "{kappa}_3(Z^(2))", 8.0);
    // 係数に座標の入った 1 次式: κ₃(xX) = 2x³。0 次は 0
    let (s, k) = sheet(&["X,Y∼ {Exp} (1)"], "y= {kappa}_3(xX-2Y)");
    assert_eq!(s.graph(k, &[1.0, 2.0]), [2.0 - 16.0, 16.0 - 16.0]);
    value(&["X∼ {Exp} (1)"], "3+ {kappa}_0(X)+ {kappa}_1(X)", 4.0);
    // 確率を 1 つずつ書いて決めた分布
    let (s, k) = sheet(&["@prob(@cases(1,X=1;0)) =((1)/(4))", "@prob(@cases(1,X=0;0)) =((3)/(4))"], "y= {kappa}_3(X)");
    assert!((s.graph(k, &[0.0])[0] - 3.0 / 32.0).abs() < 1e-15);
    refused(&["X∼ {Exp} (1)"], "{kappa}_3(X,X)", "数が合いません");
    // 次数がスライダー
    value(&["$k=3", "X∼ {Exp} (1)"], "{kappa}_(k)(X)", 2.0);
}

#[test]
fn cumulants_of_many_kinds_of_laws() {
    // 数との等式は、κ₃ の定義でなく両辺の値の等式。幾何分布: (1−p)(2−p)/p³
    sides(&["X∼ {Geom} (0.3)"], &[("{kappa}_3(X)=(((1-0.3)(2-0.3))/(0.3^(3)))", true), ("{kappa}_3(X)=((1-0.3)/(0.3^(2)))", false)]);
    // ガンマ(2, 3): 2·2!·27、二項(10, 0.3): 10·0.3·0.7·0.4
    value(&["X∼ {Gamma} (2,3)"], "{kappa}_3(X)", 108.0);
    value(&["X∼ {Bin} (10,0.3)"], "{kappa}_3(X)", 0.84);
    // 番号つきの独立な和: 5 つで 5 倍。±1 を 4 つ足して 1/2 倍: 4·(−2)/16
    sides(&["X_(k)∼ {Exp} (1)"], &[("{kappa}_3( @sum(k,1,5) X_(k))=5 {kappa}_3(X_1)", true), ("{kappa}_3( @sum(k,1,5) X_(k))=125 {kappa}_3(X_1)", false)]);
    value(&["X_(k)∼(-1,1)"], "{kappa}_4(((1)/(2)) @sum(k,1,4) X_(k))", -0.5);
    // 自分で決めた密度 2x: 平均 2/3、分散 1/18、κ₃ = 2/5 − 3·(2/3)(1/2) + 2·8/27 = −1/135
    value(&["f_(X)(x)= @cases(2x,0<=x<=1)"], "{kappa}_3(X)", -1.0 / 135.0);
    // 同時密度 x + y: 共分散 1/3 − 49/144
    value(&["f_(X,Y)(x,y)=x+y,0<=x<=1,0<=y<=1"], "{kappa} (X,Y)", -1.0 / 144.0);
    // 確率の表が足して 1 でなければ、直さずに断る
    refused(&["p_(X)(k)=((k)/(9)) (k=1,2,3,4)"], "{kappa}_3(X)", "10/9");
    refused(&[BITS], "E[X∣X+Y=5]", "条件の確率が 0");
}

#[test]
fn same_mean_and_variance_but_different_third_cumulant() {
    // A は ±1、B は確率 4/5 で −1/2・1/5 で 2。どちらも平均 0・分散 1。κ₃ = 0 と 8/5 − 1/10 = 3/2
    let two = ["A∼(-1,1)", "p_(B)(k)= @cases(((4)/(5)),k=-((1)/(2));((1)/(5)),k=2)"];
    let b = ["B∼(-((1)/(2)),-((1)/(2)),-((1)/(2)),-((1)/(2)),2)"];
    value(&two[..1], "{kappa}_3(A)", 0.0);
    value(&two[..1], "{kappa}_2(A)", 1.0);
    value(&b, "{kappa}_1(B)", 0.0);
    value(&b, "{kappa}_2(B)", 1.0);
    value(&b, "{kappa}_3(B)", 1.5);
    exact(&b, "{kappa}_3(B)", r"\frac{3}{2}");
}

#[test]
fn cumulants_add_and_moments_do_not() {
    let two = ["X,Y∼ {Exp} (1)"];
    sides(&two, &[("{kappa}_3(X+Y)= {kappa}_3(X)+ {kappa}_3(Y)", true), ("{kappa}_3(X-Y)= {kappa}_3(X)+ {kappa}_3(Y)", false)]);
    // E[(X+Y)³] = 24、6 + 6 = 12
    sides(&two, &[("E[(X+Y)^(3)]=E[X^(3)]+E[Y^(3)]", false), ("E[(X+Y)^(3)]=24", true)]);
    // 3 つの独立な分布でも
    sides(&["X∼ {Poisson} (2)", "Y∼U(0,3)", "W∼ {Exp} (2)"], &[("{kappa}_4(X+Y+W)= {kappa}_4(X)+ {kappa}_4(Y)+ {kappa}_4(W)", true), ("{kappa}_4(X+Y+2W)= {kappa}_4(X)+ {kappa}_4(Y)+2 {kappa}_4(W)", false)]);
    // 3 つ続きの ⊕ と条件つき
    value(&["A,B,C∼(0,1)"], "@prob(@cases(1,A⊕B⊕C=1;0))", 0.5);
    value(&["A,B∼(0,1)"], "@prob(@cases(1,A⊕B=1;0),@cases(1,A=1;0))", 0.5);
    value(&["A,B∼(0,1)"], "E[(A⊕B)B]", 0.25);
    // Ber(0.3)・Ber(0.6): 0.3·0.4 + 0.7·0.6
    value(&["X∼ {Ber} (0.3)", "Y∼ {Ber} (0.6)", "Z=X⊕Y"], "@prob(@cases(1,Z=1;0))", 0.54);
    // 同じ乱数の和では足し算にならない
    // 分散・平均の足し算の行も、両辺の値の等式（Var の性質の宣言と読まない）
    sides(&["X,Y∼N(0,1)"], &[("{Var} (X+Y)= {Var} (X)+ {Var} (Y)", true), ("{Var} (X-Y)= {Var} (X)- {Var} (Y)", false)]);
    sides(&two[..1], &[("{kappa}_3(X+X)=2 {kappa}_3(X)", false), ("{kappa}_3(X+X)=8 {kappa}_3(X)", true)]);
}

#[test]
fn the_definition_written_out_gives_the_same_numbers() {
    // κ₃ = E[(X − E[X])³]、κ₄ = E[(X−μ)⁴] − 3Var(X)²
    for law in ["X∼ {Exp} (2)", QUARTERS, "X∼ {Beta} (2,3)", "X∼ {Poisson} (3)"] {
        sides(&[law], &[("{kappa}_3(X)=E[(X-E[X])^(3)]", true), ("{kappa}_4(X)=E[(X-E[X])^(4)]-3 {Var} (X)^(2)", true), ("{kappa}_4(X)=E[(X-E[X])^(4)]- {Var} (X)^(2)", false)]);
    }
    // ln E[e^{tX}] の 0 での微分（続いた値の分布でも、標本でなく式から）
    for (law, want) in [("X∼ {Exp} (2)", 0.25), ("X∼ {Poisson} (3)", 3.0), ("X∼N(1,2)", 0.0)] {
        let (s, k) = sheet(&[law, "K(t)= ln E[e^(tX)]"], "y=K'''(0)");
        let got = s.graph(k, &[0.3])[0];
        assert!((got - want).abs() < 1e-9, "{law}: {got}");
        assert!(!s.kind(k).contains("標本 "), "{}", s.kind(k));
    }
}

#[test]
fn moment_generating_functions_of_named_laws() {
    // Exp(2): 2/(2 − t)（t < 2）。t ≥ 2 は値なし
    let (s, k) = sheet(&["X∼ {Exp} (2)"], "y=E[e^(xX)]");
    let v = s.graph(k, &[0.0, 1.0, -2.0, 2.0, 3.0]);
    assert!((v[0] - 1.0).abs() < 1e-12 && (v[1] - 2.0).abs() < 1e-12 && (v[2] - 0.5).abs() < 1e-12 && v[3].is_nan() && v[4].is_nan(), "{v:?}");
    // X ∼ N(1, 4)・Y ∼ U(0, 2): e^{x + 2x²}·e^{x} sinh(x)/x
    let (s, k) = sheet(&["X∼N(1,4)", "Y∼U(0,2)"], "y=E[e^(x(X+Y))]");
    let v = s.graph(k, &[0.0, 0.5]);
    assert!((v[0] - 1.0).abs() < 1e-12 && (v[1] - (1.5f64).exp() * 0.5f64.sinh() / 0.5).abs() < 1e-9, "{v:?}");
    // 裾がべきで減る分布では、t = 0 のほかに値が無い
    let (s, k) = sheet(&["C∼ {Cauchy} (0,1)"], "y=E[e^(xC)]");
    let v = s.graph(k, &[0.0, 0.5, -1.0]);
    assert!(v[0] == 1.0 && v[1].is_nan() && v[2].is_nan(), "{v:?}");
    // 特性関数の実部: e^{−|x|}、正規分布 N(0,1) は e^{−x²/2}、Exp(1) は 1/(1 + x²)
    for (law, want) in [("X∼ {Cauchy} (0,1)", (-0.5f64).exp()), ("X∼N(0,1)", (-0.125f64).exp()), ("X∼ {Exp} (1)", 0.8)] {
        let (s, k) = sheet(&[law], "y= Re E[e^(ixX)]");
        let v = s.graph(k, &[0.5, -0.5]);
        assert!(v.iter().all(|v| (v - want).abs() < 1e-12), "{law}: {v:?}");
    }
    // E[x^X]（ポアソン）: e^{3(x−1)}
    let (s, k) = sheet(&["X∼ {Poisson} (3)"], "y=E[x^(X)]");
    assert!((s.graph(k, &[0.5])[0] - (-1.5f64).exp()).abs() < 1e-12);
}

#[test]
fn three_way_dependence_of_the_exclusive_or() {
    let with = [BITS, "Z=X⊕Y"];
    value(&with, "{kappa} (X,Y,Z)", -0.125);
    value(&with, "{kappa} (X,Y)", 0.0);
    value(&with, "{kappa} (X,Z)", 0.0);
    value(&with, "E[XYZ]", 0.0);
    exact(&with, "{kappa} (X,Y,Z)", r"-\frac{1}{8}");
    // 2 つずつは独立、3 つでは独立でない
    told(&with, "X⟂Z", &["独立"]);
    let s = scene(&with, "X⟂Y⟂Z");
    assert!(format!("{}{}", s.kind, s.notes.join("")).contains("独立ではありません"), "{} {:?}", s.kind, s.notes);
    // ±1 の値では Z = XY、E[XYZ] = 1、κ = 1
    let signs = [SIGNS, "Z=XY"];
    value(&signs, "E[XYZ]", 1.0);
    value(&signs, "{kappa} (X,Y,Z)", 1.0);
    value(&signs, "{kappa} (Y,Z)", 0.0);
    // ⊕ は 0・1 の値だけ
    refused(&[SIGNS, "Z=X⊕Y"], "E[XYZ]", "0 か 1 の乱数で使えます");
    refused(&["X∼N(0,1)", "Y∼(0,1)"], "E[X⊕Y]", "0 か 1 だけと分かる乱数");
    // 式の中・3 つ続き: X⊕Y⊕X は Y
    value(&[BITS], "E[X⊕Y⊕X]", 0.5);
    value(&[BITS], "E[Y(X⊕Y⊕X)]", 0.5);
    value(&[BITS], "{kappa}_3(X⊕Y)", 0.0);
}

#[test]
fn joint_cumulants_repeat_and_split() {
    // κ(X, X, X + Y) = κ₃(X)（Y は独立）、κ_{2,1}
    value(&["X,Y∼ {Exp} (1)"], "{kappa} (X,X,X+Y)", 2.0);
    value(&["X,Y∼ {Exp} (1)"], "{kappa}_(2,1)(X,X-Y)", 2.0);
    value(&["X,Y∼ {Exp} (1)"], "{kappa} (X,X,Y)", 0.0);
    value(&["X,Y∼ {Exp} (1)"], "{kappa} (X,X+Y)", 1.0);
    // 決まった数が入れば 0
    value(&["X∼ {Exp} (1)"], "{kappa} (X,X,X)", 2.0);
}

#[test]
fn laws_without_moments_have_no_cumulants() {
    refused(&["C∼ {Cauchy} (0,1)"], "{kappa}_3(C)", "κ₃ はありません");
    refused(&["C∼ {Cauchy} (0,1)"], "{kappa}_1(C)", "はありません");
    refused(&["C∼ {Cauchy} (0,1)", "X∼N(0,1)"], "{kappa}_3(X+C)", "κ₃ はありません");
    // t(3): 分散はある（3）が、3 次は無い
    value(&["T∼t(3)"], "{kappa}_2(T)", 3.0);
    refused(&["T∼t(3)"], "{kappa}_3(T)", "κ₃ はありません");
    let s = scene(&["C∼ {Cauchy} (0,1)"], "E[C^(3)]");
    assert!(s.kind.contains("有限になりません"), "{}", s.kind);
}

#[test]
fn a_letter_kappa_of_the_user_is_kept() {
    // κ を決めた行があれば、そちらの関数・スライダー
    let (s, k) = sheet(&["{kappa} (t)=t^(2)"], "y= {kappa} (x)");
    assert_eq!(s.graph(k, &[3.0]), [9.0]);
    let (s, k) = sheet(&["$kappa=2"], "y= {kappa} x");
    assert_eq!(s.graph(k, &[3.0]), [6.0]);
}

const FOUR: &str = "(X_1,X_2,X_3,X_4)∼N((0,0,0,0), ⟦4,1,0,1;1,4,1,0;0,1,4,1;1,0,1,4⟧ )";

#[test]
fn fourth_moment_of_a_normal_vector() {
    // Σ₁₂Σ₃₄ + Σ₁₃Σ₂₄ + Σ₁₄Σ₂₃ = 1 + 0 + 1
    value(&[FOUR], "E[X_1X_2X_3X_4]", 2.0);
    sides(&[FOUR], &[("E[X_1X_2X_3X_4]=1·1+0·0+1·1", true), ("E[X_1X_2X_3X_4]=1·1+0·0", false)]);
    // 正規でない ±1 では、3 通りの和 3 と違う 1
    sides(&["X∼(-1,1)"], &[("E[X^(4)]=3E[X^(2)]^(2)", false), ("E[X^(4)]=1", true)]);
    sides(&["X∼N(0,2)"], &[("E[X^(4)]=3E[X^(2)]^(2)", true), ("E[X^(4)]=2E[X^(2)]^(2)", false)]);
}

#[test]
fn pairings_are_drawn_one_by_one() {
    let s = told(&["%expand=pairs", FOUR], "E[X_1X_2X_3X_4]", &["E = 2", "2 つずつの組み分け 3 通りの和だけ"]);
    assert_eq!(s.graphs[0].series[0].ys, [1.0, 1.0, 2.0]);
    // 1 項・差: 図の場所は同じで、濃さだけが変わる
    let one = scene(&["%expand=pairs", "%exstage=term", "%exn=3", FOUR], "E[X_1X_2X_3X_4]");
    let at = |s: &Scene| s.lines.iter().map(|l| l.points.clone()).collect::<Vec<_>>();
    assert_eq!(format!("{:?}", at(&s)), format!("{:?}", at(&one)));
    assert_eq!(one.lines.iter().filter(|l| l.role == Role::Main).count(), 1);
    // ±1 の 4 乗: 3 通りの和 3、4 つの組の κ₄ = −2 で、合わせて 1
    told(&["%expand=pairs", "X∼(-1,1)"], "E[X^(4)]", &["= 3", "E = 1", "E との差 −2"]);
    let rest = scene(&["%expand=pairs", "%exstage=rest", "X∼(-1,1)"], "E[X^(4)]");
    assert!(rest.kind.ends_with("= −2"), "{}", rest.kind);
    // 6 次は 15 通り、3 次は分け方が無い
    told(&["%expand=pairs", "X∼N(0,1)"], "E[X^(6)]", &["15 通り", "E = 15"]);
    told(&["%expand=pairs", "X∼N(0,1)"], "E[X^(3)]", &["平均は 0"]);
    // 平均が 0 でない N(1,1): E[X⁴] = 1 + 6 + 3
    told(&["%expand=pairs", "X∼N(1,1)"], "E[X^(4)]", &["E = 10"]);
    refused(&["%expand=pairs", "X∼N(0,1)"], "E[X^(9)]", "8 個まで");
    refused(&["%expand=pairs", "X∼N(0,1)"], "X^(2)", "平均だけの行");
    refused(&["%expand=pairs", "X∼ {Cauchy} (0,1)"], "E[X^(4)]", "モーメントが有限でない");
}

#[test]
fn main_effects_and_interactions() {
    let unit = "X,Y∼U(0,1)";
    // x + y: 半分ずつ、交互作用 0
    told(&["%expand=effects", unit], "X+Y", &["主効果 X 50 %", "主効果 Y 50 %", "交互作用 X×Y 0 %", "分散 0.166667"]);
    // xy（[0,1]²）: 1/48・1/48・1/144 → 3/7・3/7・1/7
    told(&["%expand=effects", unit], "XY", &["主効果 X 42.86 %", "交互作用 X×Y 14.29 %"]);
    // 中心が 0 なら、主効果は無い
    told(&["%expand=effects", "X,Y∼U(-1,1)"], "XY", &["主効果 X 0 %", "交互作用 X×Y 100 %"]);
    // 関数・名前を付けた量・さいころでも
    told(&["%expand=effects", unit, "f(x,y)=xy"], "f(X,Y)", &["42.86 %"]);
    told(&["%expand=effects", unit, "Z=XY"], "Z", &["42.86 %"]);
    // 折れ目のある |X − Y|（[−1,1]²。平均 2/3・分散 2/9）: 合わない桁は書かない。主効果は 1/10 ずつ
    told(&["%expand=effects", "X,Y∼U(-1,1)"], " abs(X-Y)", &["平均 f₀ = 0.666667", "主効果 X 約 10 %", "ずれます"]);
    // 2 つの入力の順を替えた軸・スライダーの中心
    told(&["%expand=effects", "%exaxes=2,1", unit], "XY", &["横が Y、縦が X"]);
    told(&["%expand=effects", "$a=1", "X,Y∼U(-1,1)"], "(X+a)(Y+a)", &["主効果 X 42.86 %"]);
    told(&["%expand=effects", "A,B∼(1,2,3)"], "AB", &["平均 f₀ = 4"]);
    // 教科書の定義の式のままの行と同じ数
    value(&[unit], "(({Var} (E[XY∣X]))/({Var} (XY)))", 3.0 / 7.0);
}

#[test]
fn three_inputs_match_the_known_shares() {
    // f = sin x + 7 sin² y + 0.1 z⁴ sin x（−π〜π）: V = a²/8 + bπ⁴/5 + b²π⁸/18 + 1/2、V₁ = (1 + bπ⁴/5)²/2、V₂ = a²/8、V₁₃ = 8b²π⁸/225
    let pi4 = std::f64::consts::PI.powi(4);
    let v = 49.0 / 8.0 + 0.1 * pi4 / 5.0 + 0.01 * pi4 * pi4 / 18.0 + 0.5;
    let (v1, v2, v13) = (0.5 * (1.0 + 0.1 * pi4 / 5.0).powi(2), 49.0 / 8.0, 8.0 * 0.01 * pi4 * pi4 / 225.0);
    assert!((v1 + v2 + v13 - v).abs() < 1e-9);
    let laws = "X,Y,Z∼U(- pi , pi )";
    let f = " sin X+7 sin ^(2)Y+0.1Z^(4) sin X";
    let p = |x: f64| format!("{} %", (1e4 * x / v).round() / 100.0);
    told(&["%expand=effects", laws], f, &[&format!("主効果 X {}", p(v1)), &format!("主効果 Y {}", p(v2)), &format!("交互作用 X×Z {}", p(v13)), "主効果 Z"]);
    // 同じ数を、分散と条件つきの平均の行で（標本でなく）
    value(&[laws], &format!("{{Var}} ({f})"), v);
    value(&[laws], &format!("{{Var}} (E[{f}∣X])"), v1);
    value(&[laws], &format!("{{Var}} (E[{f}∣Y])"), v2);
    value(&[laws], &format!("{{Var}} (E[{f}∣Z])"), 0.0);
}

#[test]
fn dependent_inputs_are_refused() {
    refused(&["%expand=effects", "(X,Y)∼N((0,0), ⟦1,0.5;0.5,1⟧ )"], "XY", "独立でないので（共分散 0.5）");
    refused(&["%expand=effects", "X∼U(0,1)", "Y=2X"], "X+Y", "独立でない");
    refused(&["%expand=effects", "f_(X,Y)(x,y)=x+y,0<=x<=1,0<=y<=1"], "XY", "独立だと確かめられません");
    refused(&["%expand=effects", "X∼U(0,1)"], "X^(2)", "2 つ以上の量");
    refused(&["%expand=effects", "X∼ {Cauchy} (0,1)", "Y∼U(0,1)"], "X+Y", "平均もない");
    // 共分散 0 の正規分布の組は独立
    told(&["%expand=effects", "(X,Y)∼N((0,0), ⟦1,0;0,2⟧ )"], "XY", &["交互作用 X×Y 100 %"]);
}

#[test]
fn the_four_stages_share_the_same_colors() {
    let laws = ["X,Y∼U(0,1)"];
    let at = |stage: &str, n: &str| {
        let (stage, n) = (format!("%exstage={stage}"), format!("%exn={n}"));
        scene(&["%expand=effects", &stage, &n, laws[0]], "XY")
    };
    let (whole, sum, rest) = (at("whole", "3"), at("sum", "3"), at("rest", "3"));
    let data = |s: &Scene| s.cells.as_ref().unwrap().raster.data.clone();
    let width = |s: &Scene| s.cell_style.range.map(|r| r.1 - r.0).unwrap();
    assert!(data(&whole).iter().zip(data(&sum)).zip(data(&rest)).all(|((w, s), r)| (w - s - r).abs() < 1e-6));
    assert!((width(&whole) - width(&rest)).abs() < 1e-12 && whole.cell_style.range == sum.cell_style.range);
    // 3D では面（高さが値）
    let (s, k) = sheet(&["%expand=effects", laws[0]], "XY");
    let top = s.solid().scene(k);
    assert!(top.cells.is_none() && top.fills[0].grid == Some([48, 48]) && top.fills[0].points.len() == 3 * 48 * 48);
    // 全部の項を足せば元の式、差は 0（点で見た値と書く）
    told(&["%expand=effects", "%exn=4", laws[0]], "XY", &["差の最大は 0", "上限ではありません"]);
}

#[test]
fn hermite_and_legendre_expansions() {
    // e^X（標準正規）: c_k = √e/k!
    let s = told(&["%expand=poly", "%exn=5", "X∼N(0,1)"], "e^(X)", &["エルミート", "c₀ = 1.64872", "c₁ = 1.64872", "c₂ = 0.824361", "丸めの範囲で同じ"]);
    // 分散 e(1 + 1/2 + 1/6 + 1/24) と e² − e
    let want: Vec<f64> = [1.0, 1.5, 1.5 + 1.0 / 6.0, 1.5 + 1.0 / 6.0 + 1.0 / 24.0].iter().map(|v| v * std::f64::consts::E).collect();
    assert!(s.graphs[0].series[0].ys.iter().zip(&want).all(|(a, b)| (a - b).abs() < 1e-8), "{:?}", s.graphs[0].series[0].ys);
    let e = std::f64::consts::E;
    assert!((s.graphs[0].series[1].ys[0] - (e * e - e)).abs() < 1e-8);
    // e^X（[−1, 1]）: c₀ = sinh 1、c₁ = 3/e
    told(&["%expand=poly", "X∼U(-1,1)"], "e^(X)", &["ルジャンドル", "c₀ = 1.1752", "c₁ = 1.10364", "c₂ = 0.357814"]);
    // 項が多くても、まとめて計算する。30 項で丸めの範囲まで
    told(&["%expand=poly", "%exn=30", "X∼N(0,1)"], "e^(X)", &["100 %（丸めの範囲で全部）", "丸めの範囲で同じ"]);
    told(&["%expand=poly", "%exn=25", "X∼U(-1,1)"], " sin (3X)", &["100 %（丸めの範囲で全部）"]);
    // 跳びのある sgn X: c₁ = 3/2、c₃ = −7/8
    told(&["%expand=poly", "X∼U(-1,1)"], " sign (X)", &["c₁ = 1.5", "c₃ = −0.875", "85.9375 %"]);
    // 多項式は有限個で終わる: X³ = He₃ + 3He₁
    told(&["%expand=poly", "X∼N(0,1)"], "X^(3)", &["c₁ = 3", "c₂ = 0", "c₃ = 1", "差の最大は 0"]);
    // N(1, 4) の X²: ξ = (x−1)/2 で 5 + 4ξ + 4(ξ²−1)
    told(&["%expand=poly", "%exn=3", "X∼N(1,4)"], "X^(2)", &["c₀ = 5", "c₁ = 4", "c₂ = 4", "差の最大は 0"]);
    // 教科書の式のままの係数
    value(&["X∼N(0,1)"], "((E[e^(X) {He}_2(X)])/(2!))", 0.824360635);
    value(&["X∼N(0,1)"], "E[ {He}_3(X)^(2)]", 6.0);
    value(&["X∼N(0,1)"], "E[ {He}_2(X) {He}_3(X)]", 0.0);
    value(&["X∼U(-1,1)"], "5E[e^(X)P_2(X)]", 0.357814);
}

#[test]
fn other_laws_get_their_own_polynomials() {
    // さいころは 6 項で終わり、値の所で元と同じ
    told(&["%expand=poly", "%exn=9", "D∼(1,2,3,4,5,6)"], "2^(D)", &["6 項で終わり", "差の最大は 0"]);
    // Exp(1) の X² = 2 + 4(x−1) + (x²−4x+2)
    told(&["%expand=poly", "%exn=3", "X∼ {Exp} (1)"], "X^(2)", &["c₀ = 2", "c₁ = 4", "c₂ = 1", "差の最大は 0"]);
    told(&["%expand=poly", "%exn=3", "X∼ {Poisson} (2)"], "X^(2)", &["c₀ = 6", "差の最大は 0"]);
    told(&["%expand=poly", "%exn=3", "X∼ {Beta} (2,3)"], "X^(2)", &["差の最大は 0"]);
    refused(&["%expand=poly", "X∼N(0,1)"], "e^(((X^(2))/(3)))", "2 乗の平均が有限でない");
    refused(&["%expand=poly", "X∼ {Cauchy} (0,1)"], " sin X", "直交多項式がありません");
    refused(&["%expand=poly", "X,Y∼N(0,1)"], "XY", "乱数 1 つの量");
}

#[test]
fn he_is_the_probabilists_polynomial() {
    let (s, k) = sheet(&[], "y= {He}_3(x)");
    assert_eq!(s.graph(k, &[2.0, -1.0]), [2.0, 2.0]);
    // He_n(x) = 2^{−n/2} H_n(x/√2)（文字の番号）
    let (s, k) = sheet(&["$n=4"], "y= {He}_(n)(x)");
    let v = s.graph(k, &[1.5])[0];
    assert!((v - (1.5f64.powi(4) - 6.0 * 2.25 + 3.0)).abs() < 1e-10, "{v}");
    let (s, k) = sheet(&["$He=2"], "y= {He}_3(x)");
    assert!(s.read(k).is_err() || s.graph(k, &[2.0]) != [2.0]);
}

#[test]
fn the_expansion_of_the_cumulant_generating_function() {
    // Exp(1): −ln(1 − t)。3 項まで t + t²/2 + t³/3
    let s = told(&["%expand=kappa", "X∼ {Exp} (1)"], "X", &["κ₁ = 1、κ₂ = 1、κ₃ = 2", "切れている t", "判定していません"]);
    let sum = s.lines.iter().find(|l| l.role == Role::Main).unwrap();
    let near = sum.points.chunks(3).find(|p| (p[0] - 0.5).abs() < 1e-9).unwrap();
    assert!((near[1] - (0.5 + 0.125 + 1.0 / 24.0)).abs() < 1e-12);
    // 正規分布は 2 項で終わる
    told(&["%expand=kappa", "%exn=2", "X∼N(1,1)"], "X", &["差の最大は 0"]);
    // 有限個の値・宣言の行・作った量
    told(&["%expand=kappa", BITS, "Z=X+Y"], "Z", &["κ₁ = 1、κ₂ = 0.5、κ₃ = 0"]);
    told(&["%expand=kappa"], "X∼ {Poisson} (2)", &["κ₁ = 2、κ₂ = 2、κ₃ = 2"]);
    refused(&["%expand=kappa", "X∼ {Cauchy} (0,1)"], "X", "展開できません");
    // 途中までしか無い分布は、足りない項を足したことにしない
    let s = scene(&["%expand=kappa", "T∼t(3)"], "T");
    assert!(s.problem.as_deref().is_some_and(|p| p.contains("2 項まで")) && s.lines.is_empty(), "{:?}", s.problem);
}

#[test]
fn the_number_of_terms_follows_a_slider() {
    let s = told(&["%expand=poly", "%exn=n", "$n=6", "X∼N(0,1)"], "e^(X)", &["6 項"]);
    assert_eq!(s.graphs[0].xs.len(), 5);
    let (s, k) = sheet(&["%expand=poly", "%exn=n", "$n=6", "X∼N(0,1)"], "e^(X)");
    assert!(s.read(k).unwrap().used_params.contains(&"n".to_string()));
}

const A: &str = "A= ⟦0.7,0.3;0.4,0.6⟧";
const B: &str = "B= ⟦0.5,0.4,0.1;0.1,0.3,0.6⟧";

#[test]
fn hidden_states_by_hand() {
    // π = (0.6, 0.4)、観測 1, 2, 3。α₁ = (0.30, 0.04)、α₂ = (0.0904, 0.0342)、α₃ = (0.007696, 0.028584) → P = 0.03628
    let defs = [A, B];
    let s = told(&defs, "{forward} ((0.6,0.4),A,B,(1,2,3))", &["P(o) = 907/25000", "1 → 1 → 2"]);
    assert!(s.graphs.is_empty() && !s.fills.is_empty());
    let sum = |e: &str| {
        let own = [A, B, "F= {forward} ((0.6,0.4),A,B,(1,2,3))"];
        let (s, k) = sheet(&own, &format!("y={e}"));
        s.graph(k, &[0.3])[0]
    };
    assert!((sum("F_(1,1)") - 0.3).abs() < 1e-15 && (sum("F_(2,2)") - 0.0342).abs() < 1e-15);
    // 定義の式のままの和と同じ
    let whole = "@sum(i,1,2) @sum(j,1,2) @sum(k,1,2) p_(i)B_(i1)A_(ij)B_(j2)A_(jk)B_(k3)";
    let (t, k) = sheet(&[A, B, "p=(0.6,0.4)"], &format!("y={whole}"));
    assert!((sum("F_(3,1)+F_(3,2)") - 0.03628).abs() < 1e-15 && (t.graph(k, &[0.3])[0] - 0.03628).abs() < 1e-15);
    // 道 1 → 1 → 2 の確率 0.6·0.5·0.7·0.4·0.3·0.6 = 0.01512
    told(&defs, "{viterbi} ((0.6,0.4),A,B,(1,2,3))", &["一番起きやすい道: 1 → 1 → 2", "189/12500"]);
    // P(s₃ = 2 ∣ o) = 0.028584/0.03628
    let (s, k) = sheet(&[A, B, "Q= {posterior} ((0.6,0.4),A,B,(1,2,3))"], "y=Q_(3,2)");
    assert!((s.graph(k, &[0.3])[0] - 0.028584 / 0.03628).abs() < 1e-12);
}

#[test]
fn the_likeliest_states_need_not_be_the_likeliest_path() {
    // 観測は 1 通りだけ（何も教えない）。初めは 1 が一番多い（0.4）が、1 からは 3 つに散る。
    // 2・3 からは必ず 2 へ。時刻ごと: 1, 2。道: 1→2 は 0.4·0.33 = 0.132、2→2 は 0.35
    let row = "{viterbi} ((0.4,0.35,0.25), ⟦0.34,0.33,0.33;0,1,0;0,1,0⟧ , ⟦1;1;1⟧ ,(1,1))";
    let s = told(&[], row, &["一番起きやすい道は 2 → 2", "時刻ごとに一番起きやすい状態は 1 → 2", "道とは違います", "33/250"]);
    assert!(s.lines.iter().any(|l| l.role == Role::Result) && s.points.iter().any(|l| l.role == Role::Warn));
    // つなげた並びが起こりえない例: 1 からは 1 へ行けない。時刻ごと 1, 1（2・3 から 1 へ 0.6）
    let row = "{viterbi} ((0.4,0.3,0.3), ⟦0,0.5,0.5;1,0,0;1,0,0⟧ , ⟦1;1;1⟧ ,(1,1))";
    told(&[], row, &["時刻ごとに一番起きやすい状態は 1 → 1", "起こりえません", "同じ確率の道がほかにもあります"]);
    // 同じになる例
    told(&[], "{viterbi} ((0.6,0.4), ⟦0.9,0.1;0.1,0.9⟧ , ⟦0.8,0.2;0.2,0.8⟧ ,(1,1,2))", &["道と同じ並び"]);
}

#[test]
fn tables_that_are_not_probabilities_are_refused_as_written() {
    let row = |p: &str, a: &str, b: &str, o: &str| format!("{{viterbi}} ({p}, {a} , {b} ,{o})");
    let (i, e) = ("⟦1,0;0,1⟧", "⟦1,0;0,1⟧");
    refused(&[], &row("(0.6,0.5)", i, e, "(1,2)"), "初めの確率 π の和が 11/10");
    refused(&[], &row("(0.6,0.4)", "⟦0.9,0.2;0,1⟧", e, "(1,2)"), "推移の行列 A の 1 行目の和が 11/10");
    refused(&[], &row("(0.6,0.4)", i, "⟦1,0;0.5,0.4⟧", "(1,2)"), "観測の確率 B の 2 行目の和が 9/10");
    refused(&[], &row("(0.6,0.4)", "⟦1.2,-0.2;0,1⟧", e, "(1,2)"), "負");
    refused(&[], &row("(0.6,0.4)", i, e, "(1,3)"), "観測の番号は、1 から 2");
    refused(&[], &row("(0.6,0.4)", "⟦1,0,0;0,1,0;0,0,1⟧", e, "(1,2)"), "2×2");
    // 観測の並びの確率が 0（状態は動かないのに、違う観測）
    refused(&[], &row("(0.6,0.4)", i, e, "(1,2)"), "確率は 0");
    // 前向きの和は 0 と決まる
    told(&[], "{forward} ((0.6,0.4), ⟦1,0;0,1⟧ , ⟦1,0;0,1⟧ ,(1,2))", &["P(o) = 0", "決まりません"]);
    // 1 つの観測だけでも、使わない表を見る
    refused(&[], &row("(0.6,0.4)", "⟦0.9,0.2;0,1⟧", e, "(1)"), "和が 11/10");
}

#[test]
fn transitions_that_change_with_time() {
    // P_t の 1 行目は (1 − 1/(t+2), 1/(t+2))、2 行目は (0, 1): 1 に残る確率は 1/2·2/3·3/4 = 1/4
    let defs = ["%chain=true", "%mcn=3", "P_(t)= ⟦1-((1)/(t+2)),((1)/(t+2));0,1⟧", "p_0=(1,0)"];
    let s = told(&defs, "p_(t+1)=p_(t)P_(t)", &["p_3 = (0.25, 0.75)", "時刻ごとに違います"]);
    let ys: Vec<f64> = s.graphs[0].series[0].ys.clone();
    assert!(ys.iter().zip([1.0, 0.5, 1.0 / 3.0, 0.25]).all(|(a, b)| (a - b).abs() < 1e-14), "{ys:?}");
    // いつも同じ行列・名前と番号の文字を変えて
    told(&["%chain=true", "%mcn=2", "M= ⟦0.9,0.1;0.2,0.8⟧", "q_0=(0,1)"], "q_(n+1)=q_(n)M", &["q_2 = (17/50, 33/50)", "どれでも同じ"]);
    // 途中の時刻で表が崩れたら、その時刻を言う: 1 − t/4 は t = 5 で負
    refused(&["%chain=true", "%mcn=6", "P_(t)= ⟦1-((t)/(4)),((t)/(4));0,1⟧", "p_0=(1,0)"], "p_(t+1)=p_(t)P_(t)", "時刻 t = 5");
    refused(&["%chain=true", "P= ⟦0.9,0.2;0.2,0.8⟧", "p_0=(1,0)"], "p_(t+1)=p_(t)P", "1 行目の和が 11/10");
    refused(&["%chain=true", "P= ⟦0.9,0.1;0.2,0.8⟧", "p_0=(1,1)"], "p_(t+1)=p_(t)P", "和が 2");
    // 命令の推移にも、時刻の文字
    told(&["A_(t)= ⟦1-((1)/(t+1)),((1)/(t+1));0,1⟧"], "{viterbi} ((1,0),A_(t), ⟦0.5,0.5;0.5,0.5⟧ ,(1,2,1))", &["推移は時刻ごとに違う", "1 → 2 → 2"]);
    told(&[], "{viterbi} ((1,0), ⟦1-((1)/(t+1)),((1)/(t+1));0,1⟧ , ⟦0.5,0.5;0.5,0.5⟧ ,(1,2,1))", &["推移は時刻ごとに違う"]);
}
