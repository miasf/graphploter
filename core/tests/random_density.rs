//! 添字で書いた分布の量（密度・分布関数・平均）・範囲を書かない Σ・まとめて決めた正規分布の組・1 次式の確率微分方程式の厳密な平均と分散・
//! 点の並びの主成分。答えは手計算（横に書いた）。正しい等式と、1 か所変えた間違いの等式を対に置く。

#[path = "common/sets.rs"]
mod sets;

use graph_core::equation::Plot;
use graph_core::exact::Outcome;
use graph_core::scene::Scene;
use sets::Sets;

const PAIR: &str = "(X,Y)∼N((0,0), ⟦2,1;1,2⟧ )";
const OFF: &str = "(X,Y)∼N((1,2), ⟦4,2;2,3⟧ )";
const DECAY: [&str; 2] = ["dX_(t)=-2X_(t) dt+0.3 dW_(t)", "X_0=1"];
const DATA: &str = "D=[(0,0),(2,1),(4,2),(2,3)]";

/// 定義の行を入れた一覧。数の行 `k=2`・`X_0=1` は、画面と同じくスライダーにもする
fn sheet(defs: &[&str]) -> Sets {
    defs.iter().fold(Sets::new(), |s, d| match d.split_once('=').and_then(|(n, v)| Some((n.replace('_', ""), v.parse::<f64>().ok()?))) {
        Some((n, v)) => s.slider(&n, v),
        None => s.def(d),
    })
}

#[track_caller]
fn read(defs: &[&str], row: &str) -> String {
    sheet(defs).read(row).unwrap_or_else(|e| panic!("{defs:?} {row}: 誤り {e}"))
}

#[track_caller]
fn refused(defs: &[&str], row: &str, why: &str) {
    match sheet(defs).read(row) {
        Err(e) => assert!(e.contains(why), "{defs:?} {row}: {e}"),
        Ok(k) => panic!("{defs:?} {row}: 答えた {k}"),
    }
}

/// 「値 …」の行の値（標本からの ± の値なら落とす）
#[track_caller]
fn value(defs: &[&str], row: &str, want: f64) {
    let got = read(defs, row);
    assert!(!got.contains('±'), "{defs:?} {row}: 標本から {got}");
    let v = got.strip_prefix("値 ").unwrap_or_else(|| panic!("{defs:?} {row}: {got}")).split('（').next().unwrap().replace('−', "-");
    let v: f64 = v.trim().parse().unwrap_or_else(|_| panic!("{defs:?} {row}: {got}"));
    assert!((v - want).abs() <= 2e-5 * want.abs().max(1e-3), "{defs:?} {row}: {got}（期待 {want}）");
}

/// 両辺の値を並べる行の、同じ・違う
#[track_caller]
fn sides(defs: &[&str], rows: &[(&str, bool)]) {
    for (row, same) in rows {
        let notes = scene(defs, row).notes.join("・");
        let want = if *same { ["同じ値", "同じ点"] } else { ["違う値", "違う点"] };
        assert!(want.iter().any(|w| notes.contains(w)), "{defs:?} {row}: {notes}");
    }
}

#[track_caller]
fn truths(defs: &[&str], rows: &[(&str, bool)]) {
    for (row, v) in rows {
        let got = read(defs, row);
        assert!(got.contains(if *v { "（真）" } else { "（偽）" }), "{defs:?} {row}: {got}");
    }
}

#[track_caller]
fn scene(defs: &[&str], row: &str) -> Scene {
    let s = sheet(defs);
    match s.plot(row).unwrap_or_else(|e| panic!("{defs:?} {row}: 誤り {e}")) {
        Plot::Scene(own) => *own,
        _ => s.over(row).unwrap_or_else(|| panic!("{defs:?} {row}: 絵が無い")),
    }
}

/// 厳密値の欄
#[track_caller]
fn exact(defs: &[&str], row: &str, want: &str) {
    let params = graph_core::eval::Params::new();
    let mut own = [row.to_string()];
    let _defs = graph_core::generic::install(&defs.join("\n"), &mut own, &params).expect("定義");
    let got = graph_core::exact::evaluate(&own[0], &params);
    assert!(matches!(got.outcome, Outcome::Found(_)) && got.latex == want, "{defs:?} {row}: {}", got.latex);
}

/// 範囲を書かない Σ_x は、乱数の取る値の全部
#[test]
fn sums_over_the_values_of_a_variable() {
    let even = ["X∼U⦃1,2,3,4,5,6,7,8⦄"];
    value(&even, "E[X∣X>=5]", 6.5);
    value(&even, "@sumset(x; ⊤) x @prob(@cases(1,X=x;0),@cases(1,X>=5;0))", 6.5);
    value(&even, "@sum(x,1,8) x @prob(@cases(1,X=x;0),@cases(1,X>=5;0))", 6.5);
    // Σx² P − (Σx P)² = 25.5 − 20.25
    value(&even, "@sumset(x; ⊤) x^(2) @prob(@cases(1,X=x;0)) - (@sumset(x; ⊤) x @prob(@cases(1,X=x;0)))^(2)", 5.25);
    value(&even, "@sumset(k; ⊤) (k-E[X])^(2) p_(X)(k)", 5.25);
    // 一様な 3 つの値のエントロピー ln 3
    value(&["X∼U⦃1,2,3⦄"], "- @sumset(x; ⊤) @prob(@cases(1,X=x;0)) ln @prob(@cases(1,X=x;0))", 3f64.ln());
    let dice = ["A,B∼U⦃1,2,3,4,5,6⦄"];
    value(&dice, "@sumset(s; ⊤) s @prob(@cases(1,A+B=s;0))", 7.0);
    value(&dice, "@sumset((a,b); ⊤) ab @prob(@cases(1,(A=a)∧(B=b);0))", 12.25);
    value(&dice, "@sumset(a; ⊤) @sumset(b; ⊤) (a+b) @prob(@cases(1,(A=a)∧(B=b);0))", 7.0);
    // 値が限りなくある分布
    value(&["A∼ {Geom} (((1)/(2)))"], "@sumset(a; ⊤) a @prob(@cases(1,A=a;0))", 2.0);
    value(&["G∼ {Poisson} (3)"], "@sumset(g; ⊤) g^(2) @prob(@cases(1,G=g;0))", 12.0);
    value(&["B∼ {Bin} (4,((1)/(2)))"], "@sumset(k; ⊤) k p_(B)(k)", 2.0);
    sides(&["A∼ {Geom} (((1)/(2)))"], &[("@sumset(a; ⊤) a @prob(@cases(1,A=a;0)) =2", true), ("@sumset(a; ⊤) a @prob(@cases(1,A=a;0)) =3", false)]);
}

/// 台の外で 0 にならない項・続いた値・収束しない和は、値を言わない
#[test]
fn sums_that_have_no_value() {
    refused(&["X∼U⦃1,2,3⦄"], "@sumset(x; ⊤) (x+ @prob(@cases(1,X=x;0)))", "添字を書いてください");
    refused(&["Z∼N(0,1)"], "@sumset(z; ⊤) z @prob(@cases(1,Z=z;0))", "密度の積分");
    // Σ 2^a 2^{−a}（期待値が無限大）
    let got = sheet(&["A∼ {Geom} (((1)/(2)))"]).read("@sumset(a; ⊤) 2^(a) @prob(@cases(1,A=a;0))");
    assert!(got.as_ref().map_or(true, |k| !k.starts_with("値 ")), "{got:?}");
}

/// 名前のある分布の密度・分布関数
#[test]
fn densities_of_named_laws() {
    let e = std::f64::consts::E;
    let pi = std::f64::consts::PI;
    value(&["X∼N(3,4)"], "f_(X)(3)", 1.0 / (8.0 * pi).sqrt());
    value(&["X∼U(1,5)"], "f_(X)(2)", 0.25);
    value(&["X∼U(1,5)"], "f_(X)(6)", 0.0);
    value(&["T∼ {Exp} (2)"], "f_(T)(1)", 2.0 / (e * e));
    value(&["X∼ {Gamma} (2,3)"], "f_(X)(3)", 1.0 / (3.0 * e));
    value(&["X∼ {Beta} (2,3)"], "f_(X)(((1)/(2)))", 1.5);
    value(&["X∼ {chi}_2^(2)"], "f_(X)(2)", 0.5 / e);
    value(&["X∼t_1"], "f_(X)(1)", 0.5 / pi);
    value(&["X∼ {Cauchy}"], "f_(X)(1)", 0.5 / pi);
    value(&["X∼ {LogNormal}"], "f_(X)(1)", 1.0 / (2.0 * pi).sqrt());
    value(&["X∼ {Weibull} (2,1)"], "f_(X)(1)", 2.0 / e);
    // F(2,4) の密度 (1 + x/2)^{−3}
    value(&["X∼F(2,4)"], "f_(X)(2)", 0.125);
    value(&["X∼ {Bernoulli} (0.3)"], "p_(X)(1)", 0.3);
    value(&["X∼ {Geom} (0.5)"], "p_(X)(3)", 0.125);
    value(&["X∼ {Beta} (2,3)"], "F_(X)(((1)/(2)))", 0.6875);
    value(&["X∼ {Cauchy}"], "F_(X)(1)", 0.75);
    exact(&["X∼N(0,1)"], "f_(X)(0)", r"\left(2\pi\right)^{-\frac{1}{2}}");
    sides(&["T∼ {Exp} (2)"], &[("f_(T)(1)=2e^(-2)", true), ("f_(T)(1)=e^(-2)", false)]);
    refused(&["X∼ {Cauchy}"], "E[X]", "平均はありません");
}

/// 密度の定義の積分: 全体は 1、平均・分散
#[test]
fn integrals_of_densities() {
    value(&["X∼N(3,4)"], "@int(x,-∞,∞)(x f_(X)(x))", 3.0);
    value(&["X∼ {Exp} (1)"], "@int(x,0,∞)(x^(2)f_(X)(x))", 2.0);
    value(&["X∼ {Gamma} (2,3)"], "@int(x,0,6)(f_(X)(x))", 1.0 - 3.0 * (-2f64).exp());
}

/// 作った量の密度
#[test]
fn densities_of_made_quantities() {
    let phi = |z: f64| (-0.5 * z * z).exp() / (2.0 * std::f64::consts::PI).sqrt();
    let e = std::f64::consts::E;
    let z = "Z∼N(0,1)";
    // W = Z²: φ(√w)/√w
    value(&[z, "W=Z^(2)"], "f_(W)(4)", phi(2.0) / 2.0);
    value(&[z, "W=Z^(2)"], "f_(W)(-1)", 0.0);
    // W = Z³: φ(1)/3
    value(&[z, "W=Z^(3)"], "f_(W)(-1)", phi(1.0) / 3.0);
    value(&[z, "W=e^(Z)"], "f_(W)(e)", phi(1.0) / e);
    value(&[z], "f_(abs(Z))(1)", 2.0 * phi(1.0));
    value(&[z], "f_(2Z+1)(3)", phi(1.0) / 2.0);
    value(&["U∼U(0,1)", "V=- ln U"], "f_(V)(1)", 1.0 / e);
    value(&["U∼U(0,1)", "V=((1)/(U))"], "f_(V)(2)", 0.25);
    value(&["U∼U(0,1)", "V= sqrt(U)"], "f_(V)(0.5)", 1.0);
    // 独立な 2 つの和
    value(&["U,V∼U(0,1)"], "f_(U+V)(0.5)", 0.5);
    value(&["U,V∼U(0,1)"], "f_(U+V)(1.75)", 0.25);
    value(&["U,V∼U(0,1)"], "f_(U-V)(-0.5)", 0.5);
    value(&["U,V∼U(0,1)"], "f_(U+V)(3)", 0.0);
    // Exp(1) + Exp(1) は Gamma(2, 1)
    value(&["S,T∼ {Exp} (1)"], "f_(S+T)(2)", 2.0 / (e * e));
    // Φ(0.5) − Φ(−0.5)
    value(&["U∼U(0,1)", z], "f_(U+Z)(0.5)", 0.382_924_9);
    // 離散と続いた値
    value(&["B∼ {Ber} (((1)/(2)))", z], "f_(Z+3B)(0)", 0.5 * (phi(0.0) + phi(3.0)));
    refused(&["B∼ {Ber} (((1)/(2)))", z], "f_(BZ)(0)", "密度がありません");
    refused(&["U,V∼U(0,1)"], "f_(UV)(0.5)", "式で求められません");
    refused(&[z, "W= ln Z"], "f_(W)(0.5)", "値の無いことがある");
}

/// 組の密度と、条件つきの密度
#[test]
fn joint_and_conditional_densities() {
    let pi = std::f64::consts::PI;
    value(&["X,Y∼N(0,1)"], "f_(X,Y)(0,0)", 0.5 / pi);
    // (U, U + V) は (0,1) の上の平行四辺形で 1
    value(&["U,V∼U(0,1)"], "f_(U,U+V)(0.5,1)", 1.0);
    value(&["U,V∼U(0,1)"], "f_(U,U+V)(0.5,1.7)", 0.0);
    // U + V = 1/2 のとき、U は (0, 1/2) で一様
    value(&["U,V∼U(0,1)"], "f_(U∣U+V)(0.25∣0.5)", 2.0);
    value(&["X∼ {Exp} (1)"], "f_(X∣X>1)(2)", (-1f64).exp());
    value(&["X∼ {Exp} (1)"], "f_(X∣X>1)(0.5)", 0.0);
    value(&["X∼N(0,1)"], "F_(X∣X>0)(0)", 0.0);
    // 別々の乱数なら、そのままの密度
    value(&["X∼N(0,1)", "Y∼ {Exp} (1)"], "f_(Y∣X)(1∣3)", (-1f64).exp());
    refused(&["U∼U(0,1)", "V=U^(2)"], "f_(V,U)(0.25,0.5)", "式で求められません");
}

/// まとめて決めた正規分布の組
#[test]
fn normal_vectors() {
    let pi = std::f64::consts::PI;
    for decl in [PAIR, " ⟦X;Y⟧ ∼N( ⟦0;0⟧ , ⟦2,1;1,2⟧ )", "(X,Y)^(T)∼ {cal_N}_2(0, ⟦2,1;1,2⟧ )", "(X,Y)∼N(0,0,2,2,0.5)"] {
        value(&[decl], "{Var} (X)", 2.0);
        value(&[decl], "{Cov} (X,Y)", 1.0);
        value(&[decl], "rho (X,Y)", 0.5);
        // 象限の確率 1/4 + asin(ρ)/2π
        value(&[decl], "@prob(@cases(1,(X>0)∧(Y>0);0))", 1.0 / 3.0);
        // 周辺は N(0, 2)、Y ∣ X = 1 は N(1/2, 3/2)
        value(&[decl], "f_(X)(0)", 1.0 / (4.0 * pi).sqrt());
        value(&[decl], "f_(X,Y)(0,0)", 1.0 / (2.0 * pi * 3f64.sqrt()));
        value(&[decl], "f_(Y∣X)(0.5∣1)", 1.0 / (3.0 * pi).sqrt());
        value(&[decl], "f_(Y∣X=1)(0.5)", 1.0 / (3.0 * pi).sqrt());
    }
    value(&[OFF], "E[XY]", 4.0);
    exact(&[PAIR], "{Cov} (X,Y)", "1");
    // Y ∣ X = 3 の平均 2 + (2/4)·2
    value(&[OFF], "@int(y,-∞,∞)(y f_(Y∣X)(y∣3))", 3.0);
    sides(&[OFF], &[
        ("@int(y,-∞,∞)(f_(X,Y)(1,y)) =f_(X)(1)", true),
        ("@int(y,-∞,∞)(f_(X,Y)(1,y)) =f_(Y)(1)", false),
        ("f_(Y∣X)(2∣3)=((f_(X,Y)(3,2))/(f_(X)(3)))", true),
        ("f_(Y∣X)(2∣3)=f_(Y)(2)", false),
    ]);
    let three = "(A,B,C)∼N(0, ⟦2,1,0;1,2,1;0,1,2⟧ )";
    value(&[three], "{Var} (A+B+C)", 10.0);
    truths(&["(X,Y)∼N(0,0,1,1,0)"], &[("X⟂Y", true)]);
    truths(&[PAIR], &[("X⟂Y", false)]);
    refused(&["(X,Y)∼N((0,0), ⟦1,2;2,1⟧ )"], "{Var} (X)", "負の固有値");
    refused(&["(X,Y)∼N((0,0), ⟦1,2;3,1⟧ )"], "{Var} (X)", "対称");
    refused(&["(X,Y)∼N((0,0), ⟦1,1;1,1⟧ )"], "f_(X,Y)(0,0)", "密度がありません");
}

/// 周辺・条件つきの密度の曲線は、定義の積分でも、閉じた形でも同じ高さ
#[test]
fn definitions_and_closed_forms_agree() {
    let joint = "f(x,y)=((1)/(2 pi sqrt(3)))e^(-((x^(2)-xy+y^(2))/(3)))";
    for x in ["-1.3", "0", "0.7", "2"] {
        sides(&[PAIR, joint], &[
            (&format!("f_(X)({x})= @int(t,-∞,∞)(f({x},t))"), true),
            (&format!("f_(X)({x})=((1)/(2 sqrt( pi)))e^(-(({x})^(2))/(4))"), true),
            (&format!("f_(Y∣X)({x}∣1)=((f(1,{x}))/(@int(t,-∞,∞)(f(1,t))))"), true),
            (&format!("f_(Y∣X)({x}∣1)=((1)/( sqrt(3 pi)))e^(-(({x}-0.5)^(2))/(3))"), true),
            (&format!("f_(Y∣X)({x}∣1)=((1)/( sqrt(3 pi)))e^(-(({x}-0.4)^(2))/(3))"), false),
        ]);
    }
    for row in ["y=f_(X)(x)", "y=f_(Y∣X)(x∣1)", "y=F_(X)(x)", "z=f_(X,Y)(x,y)"] {
        read(&[PAIR], row);
    }
    // 平均の曲線に、標本 1 本の値の注を付けない
    let s = sheet(&DECAY).over("y=E[X_(x)]").map_or(Vec::new(), |s| s.notes);
    assert!(!s.iter().any(|n| n.contains("本目")), "{s:?}");
    read(&[PAIR, "g(x)= @int(y,-∞,∞)(f_(X,Y)(x,y))"], "y=g(x)");
}

/// 宣言の行の絵: 散布図に 1σ・2σ の楕円
#[test]
fn ellipses_of_a_normal_pair() {
    let s = scene(&[OFF], OFF);
    for (k, name) in [(1.0, "1σ の楕円"), (2.0, "2σ の楕円")] {
        let l = s.lines.iter().find(|l| l.name == name).unwrap_or_else(|| panic!("{name} が無い"));
        // (p − m)ᵀ Σ⁻¹ (p − m) = k²。Σ⁻¹ = (3, −2; −2, 4)/8
        for p in l.points.chunks(3) {
            let (u, v) = (p[0] - 1.0, p[1] - 2.0);
            let q = (3.0 * u * u - 4.0 * u * v + 4.0 * v * v) / 8.0;
            assert!((q - k * k).abs() < 1e-4, "{name}: {p:?} {q}");
        }
    }
}

/// 添字の平均・標準偏差と、決めていない μ・σ
#[test]
fn letters_for_mean_and_deviation() {
    let x = ["X∼N(3,4)"];
    value(&x, "{mu_X}", 3.0);
    value(&x, "{sigma_X}", 2.0);
    value(&x, "{sigma_X} ^(2)", 4.0);
    value(&["X,Y∼N(3,4)"], "{mu}_(X+Y)", 6.0);
    value(&["X,Y∼N(3,4)"], "{rho}_(X,X+Y)", 0.5f64.sqrt());
    let tail = |r: &str| format!("@prob(@cases(1,abs(X- mu )>=k sigma;0)) <={r}");
    // e⁻³ = 0.0498 と 1/4・1/32
    truths(&["k=2", "X∼ {Exp} (1)"], &[(&tail("((1)/(k^(2)))"), true), (&tail("((1)/(k^(5)))"), false)]);
    truths(&["k=1.5", "X∼U(0,1)"], &[(&tail("((1)/(k^(2)))"), true)]);
    // ±1 の量は、いつも平均から 1σ の所にある（k = 1 で両辺とも 1、k を少し下げても 1 ≤ 1/k²）
    truths(&["k=0.9", "X∼U⦃-1,1⦄"], &[(&tail("((1)/(k^(2)))"), true), (&tail("k^(2)"), false)]);
    // 決めてあれば、その値
    truths(&["k=2", "mu=5", "sigma=1", "X∼N(0,1)"], &[(&tail("((1)/(k^(2)))"), false)]);
    // 乱数が 2 つなら、どちらの平均か決まらない
    assert!(sheet(&["k=2", "X,Y∼N(0,1)"]).read("@prob(@cases(1,abs(X-Y- mu )>=k sigma;0)) <=((1)/(k^(2)))").is_err());
    let every = read(&["X∼ {Exp} (1)"], "@forall(k∈ℤ∩(0,∞)) @prob(@cases(1,abs(X-E[X])>=k sigma (X);0)) <=((1)/(k^(2)))");
    assert!(every.contains("では成り立つ") && !every.contains("（真）"), "{every}");
    truths(&["X∼ {Exp} (1)"], &[("@forall(k∈ℤ∩(0,∞)) @prob(@cases(1,abs(X-E[X])>=k sigma (X);0)) <=((1)/(k^(6)))", false)]);
    refused(&["X∼ {Exp} (1)"], "E[X]= mu", "変数 'mu'");
}

/// 自分で決めた f_n・F は、今までの読みのまま
#[test]
fn own_functions_win() {
    let own = ["X∼N(0,1)", "f_(n)(x)=x^(n)"];
    let got = read(&own, "y=f_(2)(x)");
    assert!(got.starts_with('y'), "{got}");
    let got = read(&["n=2", "f_(n)(x)=x^(n)"], "y=f_(3)(x)");
    assert!(got.starts_with('y'), "{got}");
}

/// 1 次式の確率微分方程式の、厳密な平均と分散
#[test]
fn linear_equations_have_exact_moments() {
    value(&DECAY, "E[X_1]", (-2f64).exp());
    // 0.09 (1 − e⁻⁴)/4
    value(&DECAY, "{Var} (X_1)", 0.0225 * (1.0 - (-4f64).exp()));
    value(&DECAY, "{Cov} (X_1,X_2)", (-2f64).exp() * 0.0225 * (1.0 - (-4f64).exp()));
    value(&DECAY, "E[X_2-X_1]", (-4f64).exp() - (-2f64).exp());
    truths(&DECAY, &[
        ("E[X_(t)]=e^(-2t)", true),
        ("E[X_(t)]=e^(-t)", false),
        ("{Var} (X_(t))=((0.09)/(4))(1-e^(-4t))", true),
        ("{Var} (X_(t))=((0.09)/(4))(1-e^(-2t))", false),
        ("E[X_(t)^(2)]=e^(-4t)+((0.09)/(4))(1-e^(-4t))", true),
        ("E[X_(t)^(2)]=e^(-4t)", false),
    ]);
    // 平均に戻る過程・割合で揺れる過程・初めの値が乱数
    let back = ["dV_(t)=(1-V_(t)) dt+dB_(t)", "V_0=0"];
    truths(&back, &[("E[V_(t)]=1-e^(-t)", true), ("E[V_(t)]=1-e^(-2t)", false), ("{Var} (V_(t))=((1-e^(-2t))/(2))", true), ("{Var} (V_(t))=((1-e^(-t))/(2))", false)]);
    let price = ["m=0.1", "S_0=2", "dS_(t)=mS_(t) dt+0.2S_(t) dB_(t)"];
    truths(&price, &[("E[S_(t)]=2e^(mt)", true), ("E[S_(t)]=2e^(t)", false), ("{Var} (S_(t))=4e^(0.2t)(e^(0.04t)-1)", true), ("{Var} (S_(t))=4e^(0.2t)", false)]);
    // Φ(0.4)
    value(&price, "@prob(@cases(1,S_1>2;0))", 0.655_421_7);
    // M′ = −M + 4m + 1 から 5(1 − e⁻¹) − 4e⁻¹ − (1 − e⁻¹)²
    let r = (-1f64).exp();
    value(&["dX_(t)=(1-X_(t)) dt+(1+X_(t))dW_(t)", "X_0=0"], "{Var} (X_1)", 5.0 * (1.0 - r) - 4.0 * r - (1.0 - r).powi(2));
    value(&["X_0∼N(1,1)", "dX_(t)=-X_(t) dt+dW_(t)"], "{Var} (X_1)", r * r + 0.5 * (1.0 - r * r));
}

/// 1 次式でない方程式・同じブラウン運動を使う組は、標本からの近似と書く
#[test]
fn other_equations_stay_approximate() {
    for (defs, row) in [
        (&["dX_(t)=-X_(t)^(3) dt+0.3 dW_(t)", "X_0=1"][..], "E[X_1]"),
        (&["dX_(t)=-X_(t) dt+dW_(t)", "X_0=1"][..], "{Cov} (X_1,W_1)"),
        (&["dX_(t)=-X_(t) dt+dW_(t)", "X_0=1", "dY_(t)=-2Y_(t) dt+dW_(t)", "Y_0=1"][..], "{Cov} (X_1,Y_1)"),
    ] {
        let got = read(defs, row);
        assert!(got.contains('±') && got.contains("標本"), "{defs:?} {row}: {got}");
    }
}

/// 道の束の絵: 平均の線と帯が、式の値
#[test]
fn the_mean_line_is_exact() {
    let s = scene(&DECAY, DECAY[0]);
    let mean = s.lines.iter().find(|l| l.name == "平均").expect("平均の線");
    for p in mean.points.chunks(3).filter(|p| p[0].is_finite()) {
        assert!((p[1] - (-2.0 * p[0]).exp()).abs() < 1e-5, "{p:?}");
    }
    assert!(s.notes.iter().any(|n| n.contains("X_0e^(−2t)") && n.contains("標本でなく")), "{:?}", s.notes);
}

/// 点の並びの平均と主成分
#[test]
fn principal_axes_of_points() {
    // 平均 (2, 3/2)、共分散 (2, 1; 1, 5/4)、固有値 (13 ± √73)/8
    exact(&[DATA], "@mean(D)", r"\left(2,1.5\right)");
    sides(&[DATA], &[("@mean(D) =(2,1.5)", true), ("@mean(D) =(2,1)", false)]);
    let s = scene(&[DATA], "@eig ( {Cov} (D))");
    let big = (13.0 + 73f64.sqrt()) / 8.0;
    let axis = s.lines.iter().find(|l| l.name == "主成分 1").expect("主成分 1");
    let p: Vec<f64> = axis.points.clone();
    assert!((p[0] - 2.0).abs() < 1e-6 && (p[1] - 1.5).abs() < 1e-6);
    let (u, v) = (p[3] - p[0], p[4] - p[1]);
    assert!((u.hypot(v) - big.sqrt()).abs() < 1e-5, "{p:?}");
    // C (u, v) = λ (u, v)
    assert!((2.0 * u + v - big * u).abs() < 1e-5 && (u + 1.25 * v - big * v).abs() < 1e-5, "{p:?}");
    let ring = s.lines.iter().find(|l| l.name == "2σ の楕円").expect("2σ の楕円");
    for p in ring.points.chunks(3) {
        // C⁻¹ = (1.25, −1; −1, 2)/1.5
        let (u, v) = (p[0] - 2.0, p[1] - 1.5);
        assert!(((1.25 * u * u - 2.0 * u * v + 2.0 * v * v) / 1.5 - 4.0).abs() < 1e-4, "{p:?}");
    }
    // 1 本の直線の上の点は、向きが 1 つだけ
    let s = scene(&["P=[(1,1),(2,2),(3,3)]"], "@eig ( {Cov} (P))");
    assert!(s.lines.iter().any(|l| l.name == "主成分 1") && !s.lines.iter().any(|l| l.name == "主成分 2"));
}

fn curve(defs: &[&str], row: &str) -> Vec<(f64, f64)> {
    sheet(defs).mesh(row).positions().chunks(3).map(|p| (p[0] as f64, p[1] as f64)).filter(|p| p.0.is_finite() && p.1.is_finite()).collect()
}

/// 決めた乱数の密度の等高線 $f_{X,Y}(x,y)=0.05$ は、関数の族の定義でなく曲線
#[test]
fn level_curves_of_a_density() {
    let pair = "(X,Y)∼N((0,0), ⟦2,1;1,2⟧ )";
    // (x² − xy + y²)/3 = −ln(0.05·2π√3)
    let c = -(0.05 * 2.0 * std::f64::consts::PI * 3f64.sqrt()).ln();
    let points = curve(&[pair], "f_(X,Y)(x,y)=0.05");
    assert!(points.len() > 20);
    for (x, y) in points {
        assert!(((x * x - x * y + y * y) / 3.0 - c).abs() < 0.02, "({x}, {y})");
    }
    for (x, _) in curve(&["X∼N(0,1)"], "f_(X)(x)=0.2") {
        assert!((x.abs() - (-2.0 * (0.2 * (2.0 * std::f64::consts::PI).sqrt()).ln()).sqrt()).abs() < 0.02, "{x}");
    }
    // 乱数を決めていない名前は、今までどおり
    value(&["f_(n)(x)=n x"], "f_(2)(3)", 6.0);
}
