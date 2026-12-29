//! 確率（文書 36 の RG1）のテスト: 分布・条件つき期待値・分散と共分散。中身は `core/src/views/random/`、確率微分方程式は `core/tests/view_sde.rs`
#[path = "common/view.rs"]
mod view;

use view::{points, Sheet};

/// 文 `頭` の後ろの数
fn number_after(text: &str, head: &str) -> f64 {
    let rest = text.split_once(head).unwrap_or_else(|| panic!("「{head}」が無い: {text}")).1;
    let digits: String = rest.replace('−', "-").chars().take_while(|c| c.is_ascii_digit() || matches!(c, '.' | '-')).collect();
    let v: f64 = digits.parse().unwrap_or_else(|_| panic!("数でない: {text}"));
    let power: String = rest.split_once("×10").filter(|(m, _)| m.chars().count() == digits.chars().count()).map_or(String::new(), |(_, e)| {
        e.chars().map_while(|c| if c == '⁻' { Some('-') } else { "⁰¹²³⁴⁵⁶⁷⁸⁹".chars().position(|d| d == c).map(|k| (b'0' + k as u8) as char) }).collect()
    });
    v * 10f64.powi(power.parse().unwrap_or(0))
}

/// 最後の行に `line` を足した図
fn with(rows: &[&str], line: &str) -> Sheet {
    let mut all = rows.to_vec();
    all.push(line);
    Sheet::new(&all)
}

/// 標本でなく求めた値（桁を落とさないように、曲線の行 y = … で読む）
fn exact(rows: &[&str], line: &str) -> f64 {
    let kind = with(rows, line).kind(rows.len());
    assert!(kind.contains("正確") || kind.contains("積分から"), "{line}: {kind}");
    with(rows, &format!("y={line}")).graph(rows.len(), &[0.0])[0]
}

fn near(got: f64, want: f64, line: &str) {
    assert!((got - want).abs() < 1e-9 * want.abs().max(1.0), "{line}: {got} と {want}");
}

// ---------------------------------------------------------------------------
// 分布
// ---------------------------------------------------------------------------

/// 宣言の行: 種類の文・平均・分散（手計算）と、流儀の注
#[test]
fn declarations_of_more_distributions() {
    let cases = [
        ("X∼ {Ber} (0.3)", "Ber(0.3)", " 0.3", " 0.21"),
        ("X∼ {Bernoulli} (0.5)", "Ber(0.5)", " 0.5", " 0.25"),
        ("X∼ {Geom} (0.25)", "Geom(0.25)", " 4", " 12"),
        ("X∼ {NB} (3,0.5)", "NB(3, 0.5)", " 6", " 6"),
        // 20 個のうち当たり 5 個から 4 個: 平均 1、分散 4·(1/4)(3/4)·16/19
        ("X∼ {HG} (20,5,4)", "HG(20, 5, 4)", " 1", " 0.631579"),
        ("X∼t(5)", "t(5)", " 0", " 1.66667"),
        ("X∼t_5", "t(5)", " 0", " 1.66667"),
        ("X∼t(2)", "t(2)", " 0", "は無限大"),
        ("X∼ {chi} ^(2)(5)", "χ²(5)", " 5", " 10"),
        ("X∼ {chi}_3^(2)", "χ²(3)", " 3", " 6"),
        ("X∼F(4,12)", "F(4, 12)", " 1.2", " 1.26"),
        ("X∼F_(4,12)", "F(4, 12)", " 1.2", " 1.26"),
        ("X∼ {Cauchy} (0,1)", "Cauchy(0, 1)", "はありません", "はありません"),
        ("X∼ {LogNormal} (0,1)", "LogNormal(0, 1)", " 1.64872", " 4.67077"),
        ("X∼ {Weibull} (2,1)", "Weibull(2, 1)", " 0.886227", " 0.214602"),
        ("X∼U⦃1,2,3,4,5,6⦄", "{1, 2, 3, 4, 5, 6}", " 3.5", " 2.91667"),
        ("X∼U(1,2,3,4,5,6)", "{1, 2, 3, 4, 5, 6}", " 3.5", " 2.91667"),
    ];
    for (line, kind, mean, var) in cases {
        let s = Sheet::new(&[line]).scene(0);
        assert!(s.kind.contains(kind), "{line}: {}", s.kind);
        let note = s.notes.iter().find(|n| n.starts_with("平均")).unwrap_or_else(|| panic!("{line}: {:?}", s.notes));
        assert!(note.starts_with(&format!("平均{mean}、分散{var}")), "{line}: {note}");
        assert_eq!(s.actions[0].label, "引き直す");
    }
    // 2 通りの流儀があるものは、どちらかを書く
    assert!(Sheet::new(&["X∼ {Geom} (0.3)"]).scene(0).notes.iter().any(|n| n.contains("k ≥ 1")));
    assert!(Sheet::new(&["X∼ {NB} (2,0.3)"]).scene(0).notes.iter().any(|n| n.contains("k ≥ r")));
    // 母数はスライダーでもよい
    let l = Sheet::new(&["X∼ {chi_nu} ^(2)"]).param("nu", 4.0).read(0).unwrap();
    assert!(l.kind.contains("χ²(4)") && l.used_params == ["nu"], "{} {:?}", l.kind, l.used_params);
}

/// 今までの書き方・関係・同じ名前の関数は、前と同じ
#[test]
fn other_readings_stay() {
    // 番号つきの自分の密度
    let s = Sheet::new(&["f_5(x)=e^(-x) @indicator( @cases(1, 0<=x; 0) )", "X∼f_5"]).scene(1);
    assert!(s.kind.contains("密度"), "{}", s.kind);
    // F(x) を累積に決めてあっても、∼ の右の F(5,10) は分布
    let s = Sheet::new(&["X∼F(5,10)", "F(x)= @prob(@cases(1,X<=x;0))", "y=F(0)"]);
    assert!(s.kind(0).contains("F(5, 10)") && s.graph(2, &[0.0]) == [0.0]);
    // 関係の行
    let sheet = Sheet::new(&["x∼y⇔x-y∈ℤ", "x∼y"]);
    assert!(!sheet.kind(1).contains("標本"));
    // 2 つの数の U(a, b) は続いた一様分布のまま
    assert!(Sheet::new(&["X∼U(0,1)"]).kind(0).contains("U(0, 1)"));
    // 引数の数の違い・範囲の外は、直し方の分かる誤り
    for (line, part) in [
        ("X∼ {Geom} (1.5)", "1 以下"),
        ("X∼ {Ber} (2)", "0 から 1"),
        ("X∼ {HG} (10,20,5)", "N 以下"),
        ("X∼ {Cauchy} (0,-1)", "γ"),
        ("X∼t(-1)", "自由度"),
        ("X∼ {chi} ^(2)(0)", "自由度"),
        ("X∼ {Weibull} (1)", "引数は 2 個"),
        ("X∼ {Geom} (0.5)+1", "続けられません"),
    ] {
        let e = Sheet::new(&[line]).error(0);
        assert!(e.contains(part), "{line}: {e}");
    }
}

/// 累積・上側・条件つき（手計算か、数表の値）
#[test]
fn shares_of_more_distributions() {
    use std::f64::consts::PI;
    let rows = [
        "G∼ {Geom} (0.3)", "B∼ {NB} (2,0.5)", "H∼ {HG} (20,5,4)", "T∼t(1)", "S∼t(2)", "Q∼ {chi} ^(2)(2)", "R∼F(2,4)", "C∼ {Cauchy} (1,2)", "L∼ {LogNormal} (0,1)", "W∼ {Weibull} (2,3)", "E∼ {Ber} (0.3)",
    ];
    // HG(20, 5, 4): P(0) = C(15,4)/C(20,4) = 1365/4845、P(1) = 5·455/4845
    let (h0, h1) = (1365.0 / 4845.0, 2275.0 / 4845.0);
    for (event, want) in [
        ("G<=2", 1.0 - 0.49),
        ("G<2", 0.3),
        ("G>3", 0.343),
        ("G>=3", 0.49),
        ("G=2", 0.21),
        ("G<=0", 0.0),
        ("G>0.5", 1.0),
        ("B<=2", 0.25),
        ("B=3", 0.25),
        ("B>3", 0.5),
        ("H=0", h0),
        ("H<=1", h0 + h1),
        ("H>1", 1.0 - h0 - h1),
        ("H>=1", 1.0 - h0),
        ("T<=1", 0.75),
        ("T>1", 0.25),
        ("T<-1", 0.25),
        // t(2) の累積 1/2 + x/(2√(2 + x²))
        ("S<=1", 0.5 + 0.5 / 3f64.sqrt()),
        ("Q>3", (-1.5f64).exp()),
        // F(2, 4) の上側 (1 + x/2)^(−2)
        ("R>2", 0.25),
        ("R<=2", 0.75),
        ("R<-1", 0.0),
        ("-1<C<=3", 0.5),
        ("C>1+2000", (0.001f64).atan() / PI),
        ("L<=1", 0.5),
        ("L<=0", 0.0),
        ("L>-1", 1.0),
        ("W>3", (-1f64).exp()),
        ("W<=0", 0.0),
        ("E=1", 0.3),
        ("E<1", 0.7),
    ] {
        let line = format!("@prob(@cases(1,{event};0))");
        near(exact(&rows, &line), want, &line);
    }
}

/// 分位は累積の逆（どの分布でも）。測度 P_X の値も、同じ割合
#[test]
fn levels_and_measures_agree_with_the_shares() {
    for law in ["t(3)", "t(0.7)", " {chi} ^(2)(3)", "F(3,7)", " {Cauchy} (1,2)", " {LogNormal} (0.5,2)", " {Weibull} (1.5,2)"] {
        let decl = format!("X∼{law}");
        let rows = [decl.as_str(), "a= {quantile} (X,0.9)", "y= {quantile} (X,0.9)", "y= {quantile} (X,0.02)", "y= {median} (X)"];
        let sheet = Sheet::new(&rows);
        for (k, p) in [(2, 0.9), (3, 0.02), (4, 0.5)] {
            let q = sheet.graph(k, &[0.0])[0];
            let line = format!("@prob(@cases(1,X<={q};0))");
            assert!((exact(&[&decl], &line) - p).abs() < 1e-9, "{law}: {p} 分位 {q}");
        }
    }
    for (law, event, set) in [
        (" {Geom} (0.3)", "X<=4", "[0,4]"),
        (" {NB} (2,0.4)", "X<=5", "[0,5]"),
        (" {HG} (20,5,4)", "X<=1", "[0,1]"),
        ("t(3)", "0<=X<=1", "[0,1]"),
        ("F(3,7)", "0<=X<=2", "[0,2]"),
        (" {chi} ^(2)(3)", "0<=X<=2", "[0,2]"),
        (" {Cauchy} (1,2)", "0<=X<=2", "[0,2]"),
        (" {LogNormal} (0,1)", "0<=X<=2", "[0,2]"),
        (" {Weibull} (2,1)", "0<=X<=2", "[0,2]"),
        (" {Ber} (0.3)", "X<=0.5", "[0,0.5]"),
    ] {
        let decl = format!("X∼{law}");
        let measure = format!("y=P_(X)({set})");
        let v = Sheet::new(&[&decl, &measure]).graph(1, &[0.0])[0];
        assert!((v - exact(&[&decl], &format!("@prob(@cases(1,{event};0))"))).abs() < 1e-6, "{law}: P_X({set}) = {v}");
    }
}

/// 平均の無い分布では、平均を数にしない
#[test]
fn a_mean_that_does_not_exist() {
    let e = Sheet::new(&["X∼ {Cauchy} (0,1)", "E[X]"]).error(1);
    assert!(e.contains("平均はありません"), "{e}");
    let e = Sheet::new(&["X∼t(1)", "E[2X+1]"]).error(1);
    assert!(e.contains("平均はありません"), "{e}");
    let e = Sheet::new(&["X∼F(3,2)", "E[X]"]).error(1);
    assert!(e.contains("有限になりません"), "{e}");
    let e = Sheet::new(&["X∼t(2)", "V[X]"]).error(1);
    assert!(e.contains("分散"), "{e}");
    // 真ん中の半分は有限なので、宣言の図は描ける
    let s = Sheet::new(&["X∼ {Cauchy} (0,1)"]).scene(0);
    assert!(s.lines.iter().any(|l| l.name == "密度") && !points(&s.lines[0]).is_empty());
}

// ---------------------------------------------------------------------------
// 条件つきの平均
// ---------------------------------------------------------------------------

/// 離散は値の組の和、連続の 1 変数は密度の積分（どれも手計算）
#[test]
fn means_under_a_condition() {
    use std::f64::consts::{E, PI};
    let rows = [
        "X∼(1,2,3,4,5,6)", "D∼(1,2,3,4,5,6)", "Z∼N(0,1)", "W∼N(1,4)", "U∼U(0,4)", "T∼ {Exp} (2)", "K∼ {Poisson} (2)", "G∼ {Geom} (0.5)", "B∼ {Bin} (3,0.5)",
        "f(x)=2x @indicator( @cases(1, 0<=x<=1; 0) )", "Q∼f",
    ];
    let half = (2.0 / PI).sqrt();
    // φ(1)/(1 − Φ(1))
    let mills = (-0.5f64).exp() / (2.0 * PI).sqrt() / 0.15865525393145707;
    for (line, want) in [
        ("E[X∣X>=2]", 4.0),
        ("E[X∣X>2]", 4.5),
        ("E[X∣X<=2]", 1.5),
        ("E[X∣X=3]", 3.0),
        ("E[X^(2)∣X<=2]", 2.5),
        ("E[2X+1∣X>=2]", 9.0),
        ("@mean(X∣X>=2)", 4.0),
        ("{vec_E} (X∣X>=2)", 4.0),
        ("E(X∣X>=2)", 4.0),
        // 条件が 2 つ（カンマは「かつ」）・範囲・「または」
        ("E[X∣X>=2,X<=3]", 2.5),
        ("E[X∣2<=X<=3]", 2.5),
        ("E[X∣(X=1)∨(X=6)]", 3.5),
        // 2 つのさいころ: 和が 4 なら (1,3),(2,2),(3,1)
        ("E[X∣X+D=4]", 2.0),
        ("E[X∣X+D>=11]", 17.0 / 3.0),
        ("E[X D∣X=D]", 91.0 / 6.0),
        // 条件に出てこない独立な乱数は、ふつうの平均
        ("E[X∣D>=2]", 3.5),
        ("E[X+Z∣X>=2,Z>0]", 4.0 + half),
        ("E[X Z∣X>=2,Z>0]", 4.0 * half),
        ("E[Z∣Z>0]", half),
        ("E[Z∣Z<0]", -half),
        ("E[Z∣0<Z]", half),
        ("E[Z∣Z>1]", mills),
        ("E[Z^(2)∣Z>0]", 1.0),
        ("E[ abs(Z)∣Z>-1000]", half),
        ("E[W∣W>1]", 1.0 + 2.0 * half),
        ("E[U∣U<1]", 0.5),
        ("E[1/U∣U>1]", 4f64.ln() / 3.0),
        // 指数分布は、過ぎた時間を忘れる
        ("E[T∣T>3]", 3.5),
        // ln x の値の無い所は、条件が外している
        ("E[ ln Z∣Z>1000/1000-1]", -(2f64.ln() + 0.5772156649015329) / 2.0),
        // ポアソン: E[K ∣ K ≥ 1] = 2/(1 − e⁻²)
        ("E[K∣K>=1]", 2.0 / (1.0 - (-2f64).exp())),
        ("E[G∣G>3]", 5.0),
        ("E[G∣G<=2]", 4.0 / 3.0),
        ("E[B∣B>0]", 1.5 / 0.875),
        // 自分の密度 2x: (∫_{1/2}^1 2x² dx)/(3/4) = (7/12)/(3/4)
        ("E[Q∣Q>0.5]", 7.0 / 9.0),
        // 正規分布の和の条件: E[Z ∣ Z + W > 1] は S = Z + W ∼ N(1, 5) への 1 次式
        ("E[Z∣Z+W>1]", half / 5f64.sqrt()),
        ("E[ e^Z∣Z>-1000]", E.sqrt()),
    ] {
        near(exact(&rows, line), want, line);
    }
    // ことば: 和は「正確」、積分は「積分から」。標本からの値も添える
    let s = with(&rows, "E[X∣X>=2]").scene(rows.len());
    assert!(s.kind.starts_with("値 4（正確") && s.notes.iter().any(|n| n.contains("個からは")), "{} {:?}", s.kind, s.notes);
    let s = with(&rows, "E[Z∣Z>0]").scene(rows.len());
    assert!(s.kind.starts_with("値 0.797885（密度の積分から"), "{}", s.kind);
    // 標本からの値は、± の 2.5 倍に入る
    let note = s.notes.iter().find(|n| n.contains("個からは")).unwrap();
    assert!((number_after(note, "個からは ") - half).abs() < 2.5 * number_after(note, "±"), "{note}");
    // 条件つきの分散
    near(exact(&rows, "{Var} (X∣X>=2)"), 2.0, "Var(X∣X>=2)");
    near(exact(&rows, "V[Z∣Z>0]"), 1.0 - 2.0 / PI, "V[Z∣Z>0]");
    near(exact(&rows, " sigma (Z∣Z>0)"), (1.0 - 2.0 / PI).sqrt(), "σ(Z∣Z>0)");
}

/// 決まらない・求められないもの
#[test]
fn conditions_that_never_happen() {
    let rows = ["X∼(1,2,3,4,5,6)", "Z,W∼N(0,1)", "C∼ {Cauchy} (0,1)"];
    for line in ["E[X∣X>6]", "E[X∣X=2.5]", "E[Z∣Z>1,Z<0]", "{Var} (X∣X>6)"] {
        let e = with(&rows, line).error(3);
        assert!(e.contains("確率が 0"), "{line}: {e}");
    }
    // 続いた値の量がちょうど 1 つの値になる条件は、条件つきの密度で（2026-12-29 から）。Z + W = 1 なら、対称なので 1/2
    for (line, want) in [("E[Z∣Z=1]", "値 1（"), ("E[X∣Z=1]", "値 3.5（"), ("E[Z∣Z+W=1]", "値 0.5（")] {
        let s = with(&rows, line).scene(3);
        assert!(s.kind.starts_with(want), "{line}: {}", s.kind);
    }
    // 裾の重い分布でも、範囲を切れば平均がある。切らなければ無い
    near(exact(&rows, "E[C∣ abs(C)<1]") + 1.0, 1.0, "E[C∣|C|<1]");
    near(exact(&rows, "E[C∣0<C<1]"), 2.0 * 2f64.ln() / std::f64::consts::PI, "E[C∣0<C<1]");
    let e = with(&rows, "y=E[C∣C>1]").error(3);
    assert!(e.contains("有限になりません"), "{e}");
    // 2 つの連続の乱数の曲がった条件は、2 重積分から（標本の ± は付かない）。
    // R² は平均 2 の指数分布で、Z² の平均は R² の半分: ½·E[R² ∣ R² < 1] = 1 − ½/(e^(1/2) − 1)
    near(exact(&rows, "E[Z^(2)∣Z^(2)+W^(2)<1]"), 1.0 - 0.5 / (0.5f64.exp() - 1.0), "円の中の E[Z²]");
    // x の入った条件は曲線
    let v = with(&rows, "y=E[Z∣Z>x]").set("n", 40_000).graph(3, &[0.0, -50.0]);
    assert!((v[0] - 0.797885).abs() < 0.03 && v[1].abs() < 0.03, "{v:?}");
}

/// 頭の字が利用者の名前なら、前の意味のまま
#[test]
fn letters_of_ones_own_win() {
    let base = ["X∼U(0,4)", "Y∼U(0,4)"];
    let own = |def: &str, line: &str| Sheet::new(&[base[0], base[1], def, line]);
    // V(x) = x²・σ(x) = 3x・ρ(x, y) = xy・E(x) = x + 1 を決めた図（標本 1 本の値で描く）
    let x = Sheet::new(&["X∼U(0,4)", "Y∼U(0,4)", "y=X"]).graph(2, &[0.0])[0];
    let y = Sheet::new(&["X∼U(0,4)", "Y∼U(0,4)", "y=Y"]).graph(2, &[0.0])[0];
    for (def, line, want) in [("V(x)=x^2", "y=V(X)", x * x), ("sigma(x)=3x", "y= sigma (X)", 3.0 * x), ("rho(x,y)=x y", "y= rho (X,Y)", x * y), ("E(x)=x+1", "y=E(X)", x + 1.0)] {
        let v = own(def, line).graph(3, &[0.0])[0];
        assert!((v - want).abs() < 1e-9, "{def}: {v} と {want}");
    }
    // スライダーなら掛け算
    for (name, line) in [("V", "y=V(X)"), ("sigma", "y= sigma (X)")] {
        let v = Sheet::new(&["X∼U(0,4)", line]).param(name, 2.0).graph(1, &[0.0])[0];
        assert!((v - 2.0 * x).abs() < 1e-9, "{name}: {v}");
    }
    // 乱数の名前 V・E も掛け算
    let s = Sheet::new(&["X∼U(0,4)", "V∼U(0,1)", "y=V(X)", "y=V X"]);
    assert_eq!(s.graph(2, &[0.0]), s.graph(3, &[0.0]));
    // 決めていなければ、分散・標準偏差・平均
    for (line, want) in [("y=V(X)", 4.0 / 3.0), ("y= sigma (X)", (4.0f64 / 3.0).sqrt()), ("y=E(X)", 2.0), ("y= sigma ^(2)(X)", 4.0 / 3.0), ("y= sigma (X)^(2)", 4.0 / 3.0), ("y= {Var} X", 4.0 / 3.0), ("y=2E[X]", 4.0), ("y=3+2V(X)E[X]", 3.0 + 16.0 / 3.0)] {
        near(Sheet::new(&["X∼U(0,4)", line]).graph(1, &[0.0])[0], want, line);
    }
}

// ---------------------------------------------------------------------------
// 分散・共分散・相関
// ---------------------------------------------------------------------------

#[test]
fn variances_and_covariances() {
    let rows = ["X∼N(1,4)", "Y∼N(0,9)", "D∼(1,2,3,4,5,6)", "U∼U(0,1)", "S=X+Y", "K∼ {Poisson} (3)"];
    for (line, want) in [
        ("{Var} (X)", 4.0),
        ("{Var} [X]", 4.0),
        ("{Var} (3X-7)", 36.0),
        ("{Var} (-X)", 4.0),
        ("{Var} (X+Y)", 13.0),
        ("{Var} (X-Y)", 13.0),
        ("{Var} (S)", 13.0),
        ("{Var} (D)", 35.0 / 12.0),
        ("{Var} (5)+ {Var} (D)", 35.0 / 12.0),
        // X² の分散: 2σ⁴ + 4μ²σ²
        ("{Var} (X^(2))", 48.0),
        ("{Var} (U^(2))", 4.0 / 45.0),
        ("{Var} (X Y)", 45.0),
        ("{Var} (K^(2))", 3.0 + 6.0 * 9.0 + 4.0 * 27.0),
        ("{Cov} (X,Y)", 0.0),
        ("{Cov} (X,X)", 4.0),
        ("{Cov} (X,S)", 4.0),
        ("{Cov} (2X+1,3S-Y)", 24.0),
        ("{Cov} (X,-X)", -4.0),
        ("{Cov} (U,U^(2))", 1.0 / 12.0),
        ("{Cov} (X,X^(2))", 8.0),
        ("{Cov} (X Y,Y)", 9.0),
        (" rho (X,Y)", 0.0),
        (" rho (X,S)", 2.0 / 13f64.sqrt()),
        ("{Corr} (X,-2X+3)", -1.0),
        ("{Corr} (U,U^(2))", (15f64 / 16.0).sqrt()),
        ("{Corr} (D,D)", 1.0),
    ] {
        near(exact(&rows, line), want, line);
    }
    // 教科書の定義の行でも、同じ答え
    for (short, long) in [
        ("{Var} (X)", "E[(X-E[X])^(2)]"),
        ("{Var} (X)", "E[X^(2)]-E[X]^(2)"),
        ("{Var} (D)", "E[(D-E[D])^(2)]"),
        ("{Var} (K)", "E[K^(2)]-E[K]^(2)"),
        ("{Var} (S)", "E[(S-E[S])^(2)]"),
        ("{Cov} (X,S)", "E[X S]-E[X]E[S]"),
        ("{Cov} (X,S)", "E[(X-E[X])(S-E[S])]"),
        ("{Cov} (U,U^(2))", "E[U^(3)]-E[U]E[U^(2)]"),
        (" rho (X,S)", "(( {Cov} (X,S))/( sigma (X) sigma (S)))"),
        (" sigma (D)", " sqrt( {Var} (D))"),
        ("E[D∣D>=2]", "((E[D @indicator( @cases(1, D>=2; 0) )])/( @prob(@cases(1,D>=2;0))))"),
    ] {
        near(exact(&rows, short), exact(&rows, long), &format!("{short} と {long}"));
    }
}

#[test]
fn covariances_that_need_samples_or_do_not_exist() {
    let rows = ["X,Y∼N(0,1)", "C∼ {Cauchy} (0,1)", "D∼(1,2)", "L=[1,2,3,4]", "M=[2,4,6,9]", "N=[1,2]"];
    // Cov(max(X, Y), X) = 1/2、Corr = (1/2)/√(1 − 1/π)。乱数 2 つなら 2 重積分から
    near(exact(&rows, "{Cov} ( max (X,Y),X)"), 0.5, "Cov(max(X, Y), X)");
    near(exact(&rows, "{Corr} ( max (X,Y),X)"), 0.5 / (1.0 - 1.0 / std::f64::consts::PI).sqrt(), "Corr(max(X, Y), X)");
    // 3 つでは標本から: Cov(max(X, Y, Z), X) は X が最大になる確率 1/3（スタインの等式）
    let s = with(&["X,Y,Z∼N(0,1)"], "{Cov} ( max ( max (X,Y),Z),X)").scene(1);
    assert!(s.kind.contains("標本") && (number_after(&s.kind, "値 ") - 1.0 / 3.0).abs() < 2.5 * number_after(&s.kind, "±"), "{}", s.kind);
    // 無いもの・決まらないもの・数え違い
    for (line, part) in [("{Cov} (C,X)", "決まりません"), ("{Corr} (C,C)", "決まりません"), ("{Corr} (X,5)", "標準偏差が 0"), ("{Corr} (X,X-X)", "標準偏差が 0"), ("{Cov} (L,N)", "個数")] {
        let e = with(&rows, line).error(6);
        assert!(e.contains(part), "{line}: {e}");
    }
    assert!(with(&rows, "{Cov} (X,Y,D)").read(6).is_err());
    // データどうし: 平均 2.5 と 5.25、共分散 (1.5·3.25 + 0.5·1.25 + 0.5·0.75 + 1.5·3.75)/4 = 2.875
    let v = Sheet::new(&["L=[1,2,3,4]", "M=[2,4,6,9]", "X∼N(0,1)", "y= @cov(L,M)", "y= @corr(L,M)"]);
    near(v.graph(3, &[0.0])[0], 2.875, "Cov(L,M)");
    near(v.graph(4, &[0.0])[0], 2.875 / (1.25f64 * 6.6875).sqrt(), "Corr(L,M)");
}

/// 教科書の定義の行を書いて使っても、同じ答え（自分の定義が勝つ）
#[test]
fn definitions_written_in_a_row() {
    let rows = ["Y∼N(1,4)", "Z∼U(0,1)", "D∼(1,2,3,4,5,6)"];
    let of = |def: &str, line: &str| {
        let sheet = Sheet::new(&[rows[0], rows[1], rows[2], def, line]);
        assert!(sheet.kind(3).contains("定義"), "{def}: {}", sheet.kind(3));
        sheet.graph(4, &[0.0])[0]
    };
    for (def, line, want) in [
        ("{Var} (X)=E[(X-E[X])^(2)]", "y= {Var} (Y)", 4.0),
        ("{Var} (X)=E[X^(2)]-E[X]^(2)", "y= {Var} (2D+Y)", 35.0 / 3.0 + 4.0),
        ("{Var} (X)= @mean((X- @mean(X))^(2))", "y= {Var} (Z)", 1.0 / 12.0),
        ("V(X)=E[X^(2)]-E[X]^(2)", "y=V(Y)", 4.0),
        ("{Cov} (A,B)=E[A B]-E[A]E[B]", "y= {Cov} (Y,Y+Z)", 4.0),
        ("sigma (X)= sqrt( {Var} (X))", "y= sigma (Y)", 2.0),
        // 自分の名前・自分の量でも（平均からの 3 乗のずれ）
        ("m(X)=E[(X-E[X])^(3)]", "y=m(Z^(2))", 1.0 / 7.0 - 1.0 / 5.0 + 2.0 / 27.0),
        // 2 倍にした「分散」を決めれば、そちらの値
        ("{Var} (X)=2E[(X-E[X])^(2)]", "y= {Var} (Y)", 8.0),
    ] {
        near(of(def, line), want, &format!("{def} の {line}"));
    }
    // 座標の入る関数 f(x) = E[(Y − x)²] は、今までどおりの曲線
    let v = Sheet::new(&["Y∼N(1,4)", "f(x)=E[(Y-x)^(2)]", "y=f(3)"]).set("n", 40_000).graph(2, &[0.0])[0];
    assert!((v - 8.0).abs() < 0.3, "{v}");
}

/// 両辺が値の等式の行: 計算した値なら比べ、標本の値なら決めない
#[test]
fn equalities_of_values() {
    let rows = ["X∼N(1,4)", "Y∼N(0,1)"];
    let note = |line: &str| {
        let s = with(&rows, line).scene(2);
        (s.kind.clone(), s.notes.join(" "))
    };
    for line in ["{Var} (X)=E[X^(2)]-E[X]^(2)", "{Var} (X+Y)= {Var} (X)+ {Var} (Y)", "E[X Y]=E[X]E[Y]", "{Var} (X)=4"] {
        let (kind, n) = note(line);
        assert!(kind.contains("左辺: 値 ") && !kind.contains("（偽）") && n.contains("同じ値"), "{line}: {kind} {n}");
    }
    for line in ["{Var} (X)=E[X^(2)]", "{Var} (X-Y)= {Var} (X)- {Var} (Y)", "E[X^(2)]=E[X]^(2)", "{Var} (X)=5"] {
        assert!(note(line).1.contains("違う値"), "{line}: {:?}", note(line));
    }
    // 最大と最小の平均は違い、和は E[X] + E[Y] = 1（2 重積分から）
    assert!(note("E[ max (X,Y)]=E[ min (X,Y)]").1.contains("違う値"));
    assert!(note("E[ max (X,Y)]+E[ min (X,Y)]=1").1.contains("同じ値"));
    // 3 つの独立な乱数の最大は、密度の積分から（2026-12-29 から）。積の入った量は標本からなので、決めない
    let s = with(&["X,Y,Z∼N(0,1)"], "E[ max ( max (X,Y),Z)]=E[ max ( max (Z,Y),X)]").scene(1);
    assert!(s.notes.join(" ").contains("同じ値"), "{:?}", s.notes);
    let s = with(&["X,Y,Z∼N(0,1)"], "E[ max (X Y,Z)]=E[ max (Z Y,X)]").scene(1);
    assert!(s.notes.join(" ").contains("決められません"), "{:?}", s.notes);
}

// ---------------------------------------------------------------------------
// E[X ∣ Y]
// ---------------------------------------------------------------------------

/// 離散の Y: 値ごとの点
#[test]
fn a_mean_for_every_value() {
    // さいころ 2 つの和 S ごとの 1 つ目の平均は S/2
    let rows = ["D,F∼(1,2,3,4,5,6)", "S=D+F", "E[D∣S]", "E[S∣D]", "{Var} (D∣S)"];
    let sheet = Sheet::new(&rows);
    let s = sheet.scene(2);
    let of = |s: &graph_core::scene::Scene| points(s.points.iter().find(|l| l.name.contains("値ごと")).unwrap());
    let p = of(&s);
    assert_eq!(p.len(), 11);
    p.iter().for_each(|p| assert!((p[1] - p[0] / 2.0).abs() < 1e-12, "{p:?}"));
    assert!(s.notes.iter().any(|n| n.contains("正確")) && s.notes.iter().any(|n| n.contains("D の平均 3.5")), "{:?}", s.notes);
    assert!(s.frames.is_some());
    // 1 つ目が d なら、和の平均は d + 3.5
    of(&sheet.scene(3)).iter().for_each(|p| assert!((p[1] - p[0] - 3.5).abs() < 1e-12));
    // 和が s のとき、D は一様: 和 7 なら 35/12、和 2 なら 0
    let v = of(&sheet.scene(4));
    assert!((v[5][1] - 35.0 / 12.0).abs() < 1e-9 && v[0][1].abs() < 1e-9, "{v:?}");
}

/// 連続の Y: 散布図の上の曲線
#[test]
fn a_mean_along_a_curve() {
    let rows = ["X,Y,W∼N(0,1)", "S=X+2Y", "U∼U(0,1)"];
    let value = |line: &str, x: f64| -> f64 {
        let s = with(&rows, line).scene(3);
        assert!(!s.points[0].points.is_empty() && s.notes.iter().any(|n| n.contains("曲線")), "{line}: {:?}", s.notes);
        let l = points(s.lines.iter().find(|l| l.name.contains("値ごと")).unwrap());
        let k = l.windows(2).position(|w| w[0][0] <= x && x <= w[1][0]).unwrap();
        let t = (x - l[k][0]) / (l[k + 1][0] - l[k][0]).max(1e-300);
        l[k][1] + t * (l[k + 1][1] - l[k][1])
    };
    for (line, x, want, by) in [
        // 独立なら、横に平ら
        ("E[X∣Y]", 0.7, 0.0, 1e-9),
        // 正規分布の和: E[X ∣ X + 2Y = s] = s/5、E[S ∣ X] = X
        ("E[X∣S]", 1.0, 0.2, 1e-9),
        ("E[S∣X]", 1.0, 1.0, 1e-9),
        ("E[X^(2)+3Y∣X]", 0.5, 0.25, 1e-3),
        ("E[X Y∣X]", 0.5, 0.0, 1e-9),
        // 混ざった量は、値ごとの積分: E[(U)^(X²)] … ではなく E[|X + U| ∣ U = u]
        ("E[ e^(U X)∣U]", 0.5, 0.125f64.exp(), 2e-3),
        // 逆に引けない Y は、標本の近くの平均: E[X² ∣ X² + Y² = r] = r/2（幅の分のずれを許す）
        ("E[X^(2)∣X^(2)+Y^(2)]", 1.0, 0.5, 0.12),
    ] {
        let v = value(line, x);
        assert!((v - want).abs() < by, "{line} の {x}: {v} と {want}");
    }
    assert!(with(&rows, "E[X^(2)∣X^(2)+Y^(2)]").scene(3).notes.iter().any(|n| n.contains("標本") && n.contains("見積もった")));
}

/// 式の中の E[X ∣ Y] は、Y で決まる乱数
#[test]
fn a_mean_that_is_random() {
    let rows = ["D,F∼(1,2,3,4,5,6)", "X,Y∼N(0,1)", "S=D+F", "T=X+2Y"];
    for (line, want) in [
        // 繰り返し期待値
        ("E[E[D∣S]]", 3.5),
        ("E[E[X Y+3∣Y]]", 3.0),
        ("{Var} (E[X∣T])", 0.2),
        ("{Var} (E[D∣S])", 35.0 / 24.0),
        // 全分散の公式
        ("E[ {Var} (D∣S)]+ {Var} (E[D∣S])", 35.0 / 12.0),
        ("E[ {Var} (X∣T)]+ {Var} (E[X∣T])", 1.0),
    ] {
        near(exact(&rows, line), want, line);
    }
    // 名前を付ければ、その分布の図
    let s = Sheet::new(&["D,F∼(1,2,3,4,5,6)", "Z=E[D∣D+F]"]).scene(1);
    assert!(s.kind.contains("標本") && !s.points.is_empty(), "{}", s.kind);
    // Y の式にできないものを式の中で使うと、わけを言う
    let e = with(&rows, "y=E[E[X^(2)∣X^(2)+Y^(2)]]").error(4);
    assert!(e.contains("Y の式にできません"), "{e}");
}

/// 厳密値の道: 分数と、密度の積分から出る形
#[test]
fn exact_forms() {
    use graph_core::exact::{evaluate, Outcome};
    let rows = ["X∼(1,2,3,4,5,6)", "D∼(1,2,3,4,5,6)", "Z∼N(0,1)", "W∼N(1,4)", "U∼U(0,4)", "T∼ {Exp} (2)", "B∼ {Bin} (4,0.3)"];
    let find = |line: &str| {
        let mut all = rows.to_vec();
        all.push(line);
        let params = graph_core::eval::Params::new();
        let mut own = [line.to_string()];
        let _defs = graph_core::generic::install(&all.join("\n"), &mut own, &params).unwrap();
        let r = evaluate(&own[0], &params);
        match r.outcome {
            Outcome::Found(_) => Some((r.latex, r.approx.unwrap().0)),
            _ => None,
        }
    };
    for (line, latex) in [
        ("E[X∣X>=2]", "4"),
        ("E[X∣X+D>=11]", r"\frac{17}{3}"),
        ("@prob(@cases(1,X+D=7;0))", r"\frac{1}{6}"),
        ("{Var} (X)", r"\frac{35}{12}"),
        ("{Var} (2X+D)", r"\frac{175}{12}"),
        ("{Cov} (X,X+D)", r"\frac{35}{12}"),
        (" rho (X,X+D)", r"\frac{\sqrt{2}}{2}"),
        ("{Var} (U)", r"\frac{4}{3}"),
        ("E[T∣T>3]", r"\frac{7}{2}"),
        ("E[U∣U<1]", r"\frac{1}{2}"),
    ] {
        let found = find(line);
        assert_eq!(found.as_ref().map(|f| f.0.as_str()), Some(latex), "{line}");
        // 行の値と同じ
        near(found.unwrap().1, exact(&rows, line), line);
    }
    // √(2/π) の形（書き方は簡単にする道が決める）
    for (line, want) in [("E[Z∣Z>0]", (2.0 / std::f64::consts::PI).sqrt()), ("E[W∣W>1]", 1.0 + 2.0 * (2.0 / std::f64::consts::PI).sqrt()), ("{Var} (Z∣Z>0)", 1.0 - 2.0 / std::f64::consts::PI)] {
        let (latex, v) = find(line).unwrap_or_else(|| panic!("{line} の厳密値が無い"));
        assert!(latex.contains(r"\pi") && (v - want).abs() < 1e-12, "{line}: {latex} = {v}");
    }
    // 0.3 のような母数・標本でしか求められない量には出さない
    for line in ["{Var} (B)", "E[ max (Z,W)]", "@prob(@cases(1,Z W>0;0))"] {
        assert_eq!(find(line), None, "{line}");
    }
}

/// 二項分布の確率・平均は、定義の和と厳密に比べる（確率の公式のまま書いても、分数で書いても）
#[test]
fn binomial_values_are_fractions() {
    let say = |line: &str| with(&["X∼B(4,1/3)"], line).scene(1).kind.clone();
    for (line, want) in [
        ("@prob(@cases(1,X=2;0))= nCr(4,2) ((1/3))^(2)((2/3))^(2)", "（真）"),
        ("@prob(@cases(1,X=2;0))=8/27", "（真）"),
        ("@prob(@cases(1,X<=1;0))= @sum(k,0,1) nCr(4,k) ((1/3))^(k)((2/3))^(4-k)", "（真）"),
        ("@prob(@cases(1,X=2;0))= nCr(4,2) ((1/3))^(2)", "（偽）"),
        ("@prob(@cases(1,X=2;0))=8/28", "（偽）"),
    ] {
        let kind = say(line);
        assert!(kind.contains(want), "{line}: {kind}");
    }
}

/// ポアソン分布の確率は、e の式のまま比べる
#[test]
fn poisson_values_are_exact() {
    let say = |line: &str| with(&["X∼{Poisson}(3)"], line).scene(1).kind.clone();
    for (line, want) in [
        ("@prob(@cases(1,X=2;0))=((3^(2) e^(-3))/(nCr(2,1)))", "（真）"),
        ("@prob(@cases(1,X<=1;0))=4e^(-3)", "（真）"),
        ("@prob(@cases(1,X>=1;0))=1-e^(-3)", "（真）"),
        ("@prob(@cases(1,X>1;0))=1-4e^(-3)", "（真）"),
        ("@prob(@cases(1,X=2;0))=((3^(2) e^(-2))/(2))", "（偽）"),
        ("@prob(@cases(1,X>1;0))=1-e^(-3)", "（偽）"),
    ] {
        let kind = say(line);
        assert!(kind.contains(want), "{line}: {kind}");
    }
}
