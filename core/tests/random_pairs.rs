//! 続いた値の乱数 2 つの量の平均・確率・分布と、端に座標の入った条件つきの平均（文書 36 の RG9）。答えは手計算（コメントに式）。

#[path = "common/sets.rs"]
mod sets;

use graph_core::eval::Params;
use sets::Sets;

/// 値の行の種類の文から、値と求め方
#[track_caller]
fn told(defs: &[&str], row: &str) -> (f64, String) {
    let kind = defs.iter().fold(Sets::new(), |s, d| s.def(d)).read(row).unwrap_or_else(|e| panic!("{defs:?} {row}: {e}"));
    let v = kind.split("値 ").nth(1).and_then(|t| t.split(['（', ' ']).next()).and_then(|t| t.replace('−', "-").parse().ok());
    (v.unwrap_or_else(|| panic!("{row}: {kind}")), kind)
}

#[track_caller]
fn values(defs: &[&str], rows: &[(&str, f64)]) {
    for (row, want) in rows {
        let (v, kind) = told(defs, row);
        assert!((v - want).abs() <= 6e-6 * want.abs().max(1e-3), "{row}: {kind} ≠ {want}");
        assert!(kind.contains("密度の積分から") || kind.contains("正確"), "{row}: {kind}");
    }
}

/// 関数 `f(a)=…` の行の、a での値
fn at(defs: &[&str], call: &str) -> f64 {
    let mut own = [call.to_string()];
    let _d = graph_core::generic::install(&defs.join("\n"), &mut own, &Params::new()).unwrap();
    graph_core::equation::eval_constant_with(&own[0], &Params::new()).unwrap_or_else(|e| panic!("{defs:?} {call}: {e}")).0
}

#[test]
fn curved_conditions() {
    use std::f64::consts::PI;
    let half = (-0.5f64).exp();
    values(&["Z,W∼N(0,1)"], &[
        // R² = Z² + W² は平均 2 の指数分布: E[R² ∣ R² < 1]/2
        ("E[Z^(2)∣Z^(2)+W^(2)<1]", 0.5 * (2.0 - half / (1.0 - half))),
        ("@prob(@cases(1,Z^(2)+W^(2)<1;0))", 1.0 - half),
        ("@prob(@cases(1,Z^(2)+W^(2)>=9;0))", (-4.5f64).exp()),
        ("@prob(@cases(1,Z<W;0),@cases(1,Z^(2)+W^(2)<1;0))", 0.5),
        ("E[ sqrt(Z^(2)+W^(2))]", (PI / 2.0).sqrt()),
        ("E[ max (Z,W)]", 1.0 / PI.sqrt()),
        ("{Var} ( max (Z,W))", 1.0 - 1.0 / PI),
        // 角 Z/W はコーシー分布
        ("@prob(@cases(1,((Z)/(W))>1;0))", 0.25),
    ]);
    values(&["X,Y∼U(0,1)"], &[
        ("@prob(@cases(1,X+Y<1;0))", 0.5),
        ("@prob(@cases(1,X+Y<=((1)/(2));0))", 0.125),
        ("@prob(@cases(1,XY<((1)/(4));0))", 0.25 * (1.0 + 4f64.ln())),
        ("@prob(@cases(1,max (X,Y)<((1)/(2));0))", 0.25),
        ("@prob(@cases(1,X^(2)+Y^(2)<1;0))", PI / 4.0),
        ("@prob(@cases(1,X=Y;0))", 0.0),
        ("E[X∣X+Y>1]", 2.0 / 3.0),
        // ∫∫ x 1{xy<1/2} = 1/8 + 1/4
        ("E[X∣XY<((1)/(2))]", 0.375 / (0.5 + 0.5 * 2f64.ln())),
        ("E[ abs(X-Y)]", 1.0 / 3.0),
        ("E[((1)/(X+Y))]", 2.0 * 2f64.ln()),
    ]);
    values(&["X,Y∼ {Exp} (1)"], &[
        ("@prob(@cases(1,X+Y>2;0))", 3.0 * (-2f64).exp()),
        ("@prob(@cases(1,X<2Y;0))", 2.0 / 3.0),
        ("E[ min (X,Y)]", 0.5),
        ("{Cov} ( min (X,Y), max (X,Y))", 0.25),
    ]);
    // 種類の違う 2 つ・離散の乱数の混ざった量・裾の重いもの・端で無限大になる密度
    values(&["X∼ {Exp} (1)", "Y∼U(0,1)"], &[("@prob(@cases(1,X+Y>1;0))", 1.0 - (-1f64).exp())]);
    values(&["X,Y∼U(0,1)", "K∼(1,2)"], &[("@prob(@cases(1,X+Y<K;0))", 0.75)]);
    values(&["X∼ {Cauchy} (0,1)", "Y∼ {Cauchy} (0,1)"], &[("@prob(@cases(1,X+Y>2;0))", 0.25)]);
    values(&["X∼ {chi} ^(2)(1)", "Y∼ {chi} ^(2)(1)"], &[("@prob(@cases(1,X+Y>2;0))", (-1f64).exp())]);
}

/// 有限でない平均・3 つの乱数は、値を言い切らない
#[test]
fn not_everything_is_an_integral() {
    let (_, kind) = told(&["X,Y∼U(0,1)"], "E[((1)/(X-Y))]");
    assert!(kind.contains("標本"), "{kind}");
    let (_, kind) = told(&["X,Y,Z∼U(0,1)"], "@prob(@cases(1,X+Y+Z<1;0))");
    assert!(kind.contains("標本"), "{kind}");
}

#[test]
fn conditional_means_as_curves() {
    let q = 0.158_655_253_931_457_05;
    let phi = 0.241_970_724_519_143_37;
    let rows: [(&[&str], &str, f64); 13] = [
        (&["Z∼N(0,1)", "f(a)=E[Z∣Z>a]"], "f(1)", phi / q),
        (&["Z∼N(0,1)", "f(a)=E[Z∣Z>a]"], "f(0)", 0.797_884_560_802_865_4),
        // 裾の遠くでも a + 1/a − 2/a³ に近い
        (&["Z∼N(0,1)", "f(a)=E[Z∣Z>a]"], "f(20)", 20.049_753_068_527_85),
        (&["Z∼N(1,4)", "f(a)=E[Z∣Z<a]"], "f(1)", 1.0 - 2.0 * 0.797_884_560_802_865_4),
        (&["Z∼N(0,1)", "f(a)=E[Z^(2)∣-1<Z<a]"], "f(1)", 1.0 - 2.0 * phi / (1.0 - 2.0 * q)),
        (&["Z∼N(0,1)", "f(a)= {Var} (Z∣Z>a)"], "f(0)", 1.0 - 2.0 / std::f64::consts::PI),
        (&["X∼ {Exp} (2)", "f(a)=E[X∣X>a]"], "f(3)", 3.5),
        (&["X∼U(0,1)", "f(a)=E[X^(2)∣X<a]"], "f(0.5)", 1.0 / 12.0),
        (&["X∼U(0,1)", "f(a)= {Var} (X∣X<a)"], "f(0.5)", 1.0 / 48.0),
        (&["X∼U(0,1)", "f(a)=E[3X-1∣X>a]"], "f(0.5)", 1.25),
        (&["X∼⦃1,2,3,4,5,6⦄", "f(a)=E[X∣X>=a]"], "f(4)", 5.0),
        (&["X∼⦃1,2,3,4,5,6⦄", "f(a)=E[X∣X>a]"], "f(4)", 5.5),
        (&["X∼ {Beta} (2,1)", "f(a)=E[X∣X<a]"], "f(0.5)", 1.0 / 3.0),
    ];
    for (defs, call, want) in rows {
        let v = at(defs, call);
        assert!((v - want).abs() <= 1e-9 * want.abs().max(1.0), "{defs:?} {call}: {v} ≠ {want}");
    }
    let kind = Sets::new().def("Z∼N(0,1)").read("y=E[Z∣Z>x]").unwrap();
    assert!(kind.contains("正確") && !kind.contains("標本 "), "{kind}");
    // 範囲の外では値が無い
    assert!(at(&["X∼U(0,1)", "f(a)=E[X∣X>a]"], "f(0.999)") > 0.99);
}

/// 和・積・最大の累積の曲線と、分布の行の密度の線
#[test]
fn laws_of_sums_products_and_maxima() {
    let e = (-2f64).exp();
    let rows: [(&[&str], &str, f64); 7] = [
        (&["X,Y∼ {Exp} (1)", "F(s)= @prob(@cases(1,X+Y<=s;0))"], "F(2)", 1.0 - 3.0 * e),
        (&["X,Y∼U(0,1)", "F(s)= @prob(@cases(1,X+Y<=s;0))"], "F(0.5)", 0.125),
        (&["X,Y∼U(0,1)", "F(s)= @prob(@cases(1,X+Y>s;0))"], "F(0.5)", 0.875),
        (&["X,Y∼U(0,1)", "F(s)= @prob(@cases(1,XY<=s;0))"], "F(0.25)", 0.25 * (1.0 + 4f64.ln())),
        (&["X,Y∼U(0,1)", "F(s)= @prob(@cases(1,max (X,Y)<=s;0))"], "F(0.3)", 0.09),
        (&["X,Y∼U(0,1)", "F(s)= @prob(@cases(1,X+Y<=s;0))"], "F(5)", 1.0),
        (&["X,Y∼U(0,1)", "F(s)= @prob(@cases(1,X+Y<=s;0))"], "F(-1)", 0.0),
    ];
    for (defs, call, want) in rows {
        let v = at(defs, call);
        assert!((v - want).abs() <= 2e-5, "{defs:?} {call}: {v} ≠ {want}");
    }
    // 密度の線: 一様分布の和は三角形（頂上 1）
    let s = Sets::new().def("X,Y∼U(0,1)");
    let graph_core::equation::Plot::Scene(scene) = s.plot("X+Y").unwrap() else { panic!() };
    assert!(scene.notes.iter().any(|n| n.contains("2 重積分から（平均 1、分散 0.166667）")), "{:?}", scene.notes);
    let line = scene.lines.iter().find(|l| l.name == "密度").expect("密度の線");
    for p in line.points.chunks(3).filter(|p| p[0].is_finite()) {
        let (x, y) = (p[0], p[1]);
        let want = if (0.0..=2.0).contains(&x) { 1.0 - (x - 1.0).abs() } else { 0.0 };
        assert!((y - want).abs() < 0.02, "x = {x}: {y} ≠ {want}");
    }
}
