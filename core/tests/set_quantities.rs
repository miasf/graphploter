//! 集合と関数の量（文書 36 の RG4）: 直径・集合どうしの距離・台・振れ幅・関数の内積とノルム・符号つき測度の全変動・有限集合の商・層ケーキの積分。
//! 答えは手計算。短い名前は、教科書の定義の行と同じ答えになることも見る（対のテスト）
#[path = "common/sets.rs"]
mod sets;

use graph_core::eval::Params;
use graph_core::scene::Role;
use sets::Sets;

fn typed() -> Sets {
    Sets::new().set("line=true")
}

/// 定義の行（`;;` 区切り。`a=2` はスライダー）を入れたシート
fn sheet(defs: &str) -> (Vec<String>, Params) {
    let (mut rows, mut params) = (Vec::new(), Params::new());
    for d in defs.split(";;").map(str::trim).filter(|d| !d.is_empty()) {
        match d.split_once('=').and_then(|(n, v)| Some((n.trim(), v.trim().parse::<f64>().ok()?))).filter(|(n, _)| !n.contains(['⇔', '('])) {
            Some((n, v)) => {
                params.insert(n.into(), num_complex::Complex64::new(v, 0.0));
            }
            None => rows.push(d.to_string()),
        }
    }
    (rows, params)
}

/// 値の行の値（画面と同じ、定義を開いてからの数の道）
fn value(defs: &str, row: &str) -> Result<f64, String> {
    let (rows, params) = sheet(defs);
    let mut own = [row.to_string()];
    let _defs = graph_core::generic::install(&rows.join("\n"), &mut own, &params)?;
    graph_core::equation::eval_constant_with(&own[0], &params).map(|v| v.0)
}

/// 厳密値の道の答え（TeX）
fn exact(defs: &str, row: &str) -> Option<String> {
    let (rows, params) = sheet(defs);
    let mut own = [row.to_string()];
    let _defs = graph_core::generic::install(&rows.join("\n"), &mut own, &params).ok()?;
    let r = graph_core::exact::evaluate(&own[0], &params);
    matches!(r.outcome, graph_core::exact::Outcome::Found(_)).then_some(r.latex)
}

fn read(defs: &str, row: &str) -> Result<String, String> {
    let (rows, params) = sheet(defs);
    let s = params.iter().fold(typed(), |s, (n, v)| s.slider(n, v.re));
    rows.iter().fold(s, |s, d| s.def(d)).read(row)
}

/// (定義, 行, 値)
#[track_caller]
fn values(rows: &[(&str, &str, f64)]) {
    let wrong: Vec<String> = rows
        .iter()
        .filter_map(|(d, r, want)| match value(d, r) {
            // ∞ は、数の道では「実数の値になりません」
            Err(e) if *want == INF && e.contains("実数の値になりません") => None,
            Ok(v) if v == *want || (v - want).abs() < 1e-7 * (1.0 + want.abs()) => None,
            got => Some(format!("{d} | {r}: {want} のはずが {got:?}")),
        })
        .collect();
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// (定義, 行, 種類の文か誤りの文に入る言葉)
#[track_caller]
fn says(rows: &[(&str, &str, &str)]) {
    let wrong: Vec<String> = rows
        .iter()
        .filter_map(|(d, r, want)| {
            let got = read(d, r);
            let text = match &got {
                Ok(t) | Err(t) => t,
            };
            (!text.contains(want)).then(|| format!("{d} | {r}: 「{want}」が無い: {got:?}"))
        })
        .collect();
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

const INF: f64 = f64::INFINITY;
const DISK: &str = "D=⦃(x,y)∣x^2+y^2<1⦄";

// ---------------------------------------------------------------------------
// 直径
// ---------------------------------------------------------------------------

#[test]
fn diameters() {
    let r5 = 5f64.sqrt();
    values(&[
        ("", "{diam}([0,1]×[0,2])", r5),
        ("A=⦃(x,y)∣(x,y)∈[0,1]×[0,2]⦄", "{diam}(A)", r5),
        ("A=⦃(x,y)∣(x,y)∈[0,1]×[0,2]⦄", "{diam} A", r5),
        ("", "{diam}((-1,3])", 4.0),
        ("", "{diam}([0,1]∪[4,5))", 5.0),
        ("", "{diam} ⦃1,4,9⦄", 8.0),
        ("", "{diam} ⦃(0,0),(3,4),(1,1)⦄", 5.0),
        (DISK, "{diam}(D)", 2.0),
        // 中心をずらした半径 3 の円板
        ("", "{diam} ⦃(x,y)∣(x-1)^2+(y+2)^2<=9⦄", 6.0),
        // 球面・球（半径 2）
        ("", "{diam} ⦃(x,y,z)∣x^2+y^2+z^2<=4⦄", 4.0),
        ("", "{diam} ⦃(x,y,z)∣x^2+y^2+z^2=4⦄", 4.0),
        // 直角三角形: 斜辺
        ("", "{diam} ⦃(x,y)∣x>=0,y>=0,x+y<=1⦄", 2f64.sqrt()),
        // 楕円 x²/9 + y² ≤ 1 の長い軸
        ("", "{diam} ⦃(x,y)∣x^2/9+y^2<=1⦄", 6.0),
        // 円板 2 つ: 中心の間 3 と半径 2 つ
        ("", "{diam}(⦃(x,y)∣x^2+y^2<=1⦄∪⦃(x,y)∣(x-3)^2+y^2<=1⦄)", 5.0),
        // 立方体の対角線
        ("", "{diam}([0,1]×[0,1]×[0,1])", 3f64.sqrt()),
        ("", "{diam}(ℝ)", INF),
        ("", "{diam} ⦃(x,y)∣y>=0⦄", INF),
        ("a=3", "{diam}([0,a])", 3.0),
        ("", "2{diam}([0,1])+1", 3.0),
    ]);
}

#[test]
fn diameter_equals_its_definition() {
    for (set, d) in [("⦃(x,y)∣(x,y)∈[0,1]×[0,2]⦄", 5f64.sqrt()), ("⦃(x,y)∣x^2+y^2<1⦄", 2.0), ("⦃(x,y)∣x^2/4+y^2<=1⦄", 4.0)] {
        let def = format!("A={set}");
        values(&[(&def, "{diam}(A)", d), (&def, "@supof(⦃@norm(p-q)∣p,q∈A⦄)", d), (&def, "@supof(⦃@norm(p-q)∣p∈A,q∈A⦄)", d)]);
    }
    for (set, d) in [("[0,1]", 1.0), ("(-2,3)", 5.0)] {
        let def = format!("A=⦃x∣x∈({set})⦄");
        values(&[(&def, "{diam}(A)", d), (&def, "@supof(⦃abs(p-q)∣p,q∈A⦄)", d)]);
    }
}

#[test]
fn diameters_that_are_not_taken() {
    says(&[
        (DISK, "{diam}(D)", "上限で、取られない"),
        ("", "{diam}([0,1))", "上限で、取られない"),
        ("", "{diam}([0,1]×[0,2))", "上限で、取られない"),
        ("", "{diam}([0,1]×[0,2])", "(0, 0) と (1, 2) の 2 点で取る"),
        ("", "{diam}([0,1])", "0 と 1 の 2 点で取る"),
        ("", "{diam} ⦃(x,y)∣x^2+y^2<=1⦄", "の 2 点で取る"),
        ("", "{diam}(ℝ)", "有界でない"),
        ("", "{diam}(∅)", "直径はありません"),
    ]);
    // 利用者が決めた名前は、そのまま
    values(&[("{diam}(x)=x+1", "{diam}(2)", 3.0)]);
}

#[test]
fn diameter_exact_values() {
    assert_eq!(exact("", "{diam}([0,1]×[0,2])").as_deref(), Some(r"\sqrt{5}"));
    assert_eq!(exact("", "{diam}([1/3,1/2])").as_deref(), Some(r"\frac{1}{6}"));
    // 楕円は数値で探すので、厳密値とは言わない
    assert_eq!(exact("", "{diam} ⦃(x,y)∣x^2/9+y^2<=1⦄"), None);
}

/// 絵: 2 点と、その間の線
#[test]
fn diameter_picture() {
    let s = typed().def("A=⦃(x,y)∣(x,y)∈[0,1]×[0,2]⦄");
    let scene = s.over("{diam}(A)").expect("絵が無い");
    assert!(scene.value_only);
    let line = scene.lines.iter().find(|l| l.role == Role::Result).expect("線が無い");
    assert_eq!(line.points, [0.0, 0.0, 0.0, 1.0, 2.0, 0.0]);
    assert_eq!(scene.points[0].role, Role::Closed);
    let scene = typed().over("{diam}([0,1))").expect("絵が無い");
    assert_eq!(scene.points[0].role, Role::Open);
}

// ---------------------------------------------------------------------------
// 集合どうしの距離
// ---------------------------------------------------------------------------

#[test]
fn distances_between_sets() {
    let two = "A=⦃x∣x∈([0,1])⦄;;B=⦃x∣x∈([3,4])⦄";
    values(&[
        (two, "@dist(A,B)", 2.0),
        (two, "@dist(B,A)", 2.0),
        (two, "d(A,B)", 2.0),
        (two, "@infof(⦃abs(p-q)∣p∈A,q∈B⦄)", 2.0),
        ("", "@dist([0,1),(1,2])", 0.0),
        ("", "@dist([0,2],[1,3])", 0.0),
        ("", "@dist(⦃1,5⦄,⦃8,3⦄)", 2.0),
        ("", "@dist(⦃(x,y)∣x^2+y^2<=1⦄,⦃(x,y)∣(x-4)^2+y^2<=1⦄)", 2.0),
        ("", "@dist(⦃(x,y)∣x^2+y^2<=1⦄,⦃(x,y)∣(x-3)^2+(y-4)^2<=4⦄)", 2.0),
        ("", "@dist([0,1]×[0,1],[2,3]×[2,3])", 2f64.sqrt()),
        ("", "@dist([0,1]×[0,1],[1/2,3]×[1/2,3])", 0.0),
        // 直線 x + y = 4 と円板: 4/√2 − 1
        ("", "@dist(⦃(x,y)∣x+y=4⦄,⦃(x,y)∣x^2+y^2<=1⦄)", 4.0 / 2f64.sqrt() - 1.0),
        // 今までの、点と集合
        ("A=⦃(x,y)∣(x,y)∈[0,1]×[0,2]⦄", "@dist((3,3),A)", 5f64.sqrt()),
    ]);
    says(&[
        ("", "@dist([0,1),(1,2])", "共通の点は無いが、いくらでも近づく"),
        ("", "@dist([0,1),[3,4])", "下限で、取られない"),
        ("", "@dist([0,1],[3,4])", "1 と 3 の 2 点で取る"),
        ("", "@dist([0,2],[1,3])", "共通の点"),
        ("", "@dist([0,1],[0,1]×[0,1])", "成分の数が違います"),
    ]);
}

#[test]
fn distance_equals_its_definition() {
    let def = "A=⦃(x,y)∣x^2+y^2<=1⦄;;B=⦃(x,y)∣(x,y)∈[3,4]×[-1,1]⦄";
    values(&[(def, "@dist(A,B)", 2.0), (def, "@infof(⦃@norm(a-b)∣a∈A,b∈B⦄)", 2.0)]);
}

// ---------------------------------------------------------------------------
// 台・振れ幅
// ---------------------------------------------------------------------------

#[test]
fn supports() {
    let s = typed().def("f(x)= max(0,1-x^2)").def("g(x)=x").def("h(x)= max(0,x)").def("c(x)=0");
    s.member("{supp} f", &["-1", "0", "1"], &["-1.01", "1.01"]);
    s.same("{supp} f", "[-1,1]");
    // 定義の行 cl{x ∣ f(x) ≠ 0} と同じ
    s.same("{supp} f", "@cl(⦃x∣f(x)≠0⦄)");
    s.member("{supp}(g)", &["0", "5", "-5"], &[]);
    assert!(s.read("{supp} h").unwrap().contains("[0, ∞)"));
    s.same("{supp} g", "@cl(⦃x∣g(x)≠0⦄)");
    // 零点が離れて並ぶだけの sin x の台は、数直線の全体
    s.clone().def("w(x)=sin(x)").member("{supp} w", &["0", "pi", "100"], &[]);
    assert!(s.read("{supp} c").unwrap().contains("空集合"));
    s.member("{supp} f∩[0,3]", &["0", "1"], &["-1", "2"]);
    s.clone().def("S= {supp} f").member("S", &["1"], &["2"]);
    // 平面: 円板
    let d = typed().def("f(x,y)= max(0,1-x^2-y^2)");
    let g = d.shape("{supp} f");
    assert!((g.area - std::f64::consts::PI).abs() < 0.03 && g.dashed == 0.0, "{g:?}");
}

#[test]
fn oscillations() {
    let f = "f(x)=x^2";
    values(&[
        (f, "{osc}_([0,2])f", 4.0),
        (f, "{osc}_(x∈[0,2])f(x)", 4.0),
        (f, "{osc}(f,[0,2])", 4.0),
        (f, "{osc}_([-1,2]) f", 4.0),
        (f, "{osc}_((1,2))f", 3.0),
        ("", "{osc}_(x∈[0,2])x^2", 4.0),
        ("", "{osc}_(t∈[0,pi]) sin(t)", 1.0),
        ("g(x)=1-3x", "{osc}_([0,2])g", 6.0),
        (f, "{osc}_([0,2])f+1", 5.0),
        // 定義の行 sup f − inf f
        (f, "@sup(x∈[0,2]) f(x)-@inf(x∈[0,2]) f(x)", 4.0),
        (f, "@max(x,0,2) f(x)-@min(x,0,2) f(x)", 4.0),
    ]);
}

// ---------------------------------------------------------------------------
// 関数の内積とノルム
// ---------------------------------------------------------------------------

#[test]
fn inner_products() {
    let fg = "f(x)=x;;g(x)=x^2";
    let rule = "@dot(f,g) = @int(x,0,1)(f(x)g(x))";
    let named = format!("{rule};;p(x)=x+1");
    values(&[
        ("", "{inneron}(1,x,[0,1])", 0.5),
        ("", "{inneron}(x,x^(2),[0,1])", 0.25),
        (fg, "{inneron}(f,g,[0,1])", 0.25),
        (fg, "{inneron}(f,g,[-1,1])", 0.0),
        ("", "{inneron}(sin x,cos x,[0,2 pi ])", 0.0),
        ("", "{inneron}(sin,sin,[0,2 pi ])", std::f64::consts::PI),
        ("", "{inneron}(x,1,(0,2))", 2.0),
        // 数直線の全体: ∫ e^{−x²} dx
        ("", "{innerin}(e^(-x^(2)),1)", std::f64::consts::PI.sqrt()),
        // 定義の積分の行
        (fg, "@int(x,0,1)(f(x)g(x))", 0.25),
        // 決まりの行
        (rule, "@dot(x,x^(2))", 0.25),
        (rule, "@dot(1,x)", 0.5),
        (rule, "@dot(sin,1)", 1.0 - 1f64.cos()),
        // ∫ (x + 1) x = 5/6
        (&named, "@dot(p,x)", 5.0 / 6.0),
        (rule, "2@dot(x,x)", 2.0 / 3.0),
        // ノルムと同じ: ‖x‖² = ⟨x, x⟩
        ("", "@lpnormon(x,2,[0,1])^2-{inneron}(x,x,[0,1])", 0.0),
        // 数の組の内積は、決まりの行があっても今までどおり
        (rule, "@dot((1,2),(3,4))", 11.0),
        ("u=(1,2);;v=(3,4);;@dot(f,g) = @int(x,0,1)(f(x)g(x))", "@dot(u,v)", 11.0),
    ]);
    assert_eq!(exact("", "{inneron}(x,x^(2),[0,1])").as_deref(), Some(r"\frac{1}{4}"));
    assert_eq!(exact(rule, "@dot(x,x^(2))").as_deref(), Some(r"\frac{1}{4}"));
    assert!(read("", rule).unwrap().contains("内積"), "{:?}", read("", rule));
    // 関数と読めない組は、断る
    assert!(value("", "{inneron}((1,2),x,[0,1])").is_err());
}

#[test]
fn uniform_norms_on_the_whole_line() {
    values(&[
        ("", "@lpnorm(sin,∞)", 1.0),
        ("", "@lpnorm( sin x,∞)", 1.0),
        ("f(x)=sin(x)", "@lpnorm(f,∞)", 1.0),
        ("f(x)=2cos(3x)-1", "@lpnorm(f,∞)", 3.0),
        ("f(x)=sin(x)+cos(x)", "@lpnorm(f,∞)", 2f64.sqrt()),
        ("f(x)=x/(1+x^2)", "@lpnorm(f,∞)", 0.5),
        ("f(x)= arctan(x)", "@lpnorm(f,∞)", std::f64::consts::FRAC_PI_2),
        ("f(x)=x", "@lpnorm(f,∞)", INF),
        // 定義の行
        ("", "@sup(x∈ℝ) abs( sin x)", 1.0),
    ]);
    // 周期の無い和は、上限 2 を取ると言えない
    assert!(value("f(x)=sin(x)+cos(sqrt(2)x)", "@lpnorm(f,∞)").is_err());
}

// ---------------------------------------------------------------------------
// 符号つき測度
// ---------------------------------------------------------------------------

#[test]
fn total_variations_of_point_masses() {
    let nu = "nu=@pointmass(-1)-2{delta}_0+{delta}_1";
    values(&[
        (nu, "abs(nu)(ℝ)", 4.0),
        (nu, "nu^(+)(ℝ)", 2.0),
        (nu, "nu^(-)(ℝ)", 2.0),
        (nu, "nu(ℝ)", 0.0),
        (nu, "abs(nu)([0,1])", 3.0),
        (nu, "nu^(-)([0,1])", 2.0),
        (nu, "nu^(+)([0,1])", 1.0),
        (nu, "abs(nu)((0,1))", 0.0),
        // ジョルダン分解: ν = ν⁺ − ν⁻、|ν| = ν⁺ + ν⁻
        (nu, "nu^(+)([-1,0])-nu^(-)([-1,0])-nu([-1,0])", 0.0),
        (nu, "nu^(+)(ℝ)+nu^(-)(ℝ)-abs(nu)(ℝ)", 0.0),
        // 同じ点の重みは、足してから
        ("nu=3{delta}_1-{delta}_1-2{delta}_1+{delta}_2", "abs(nu)(ℝ)", 1.0),
        ("nu={delta}_1-5{delta}_1", "abs(nu)(ℝ)", 4.0),
        ("nu={delta}_1-5{delta}_1", "nu^(+)(ℝ)", 0.0),
        ("a=-3;;nu=a{delta}_0+{delta}_1", "abs(nu)(ℝ)", 4.0),
        // 名前を付けた全変動
        ("nu={delta}_0-2{delta}_1;;{kappa}=abs(nu)", "{kappa}(ℝ)", 3.0),
        ("nu={delta}_0-2{delta}_1;;{kappa}=nu^(-)", "{kappa}(ℝ)", 2.0),
    ]);
}

#[test]
fn total_variations_of_densities() {
    let e = "nu(E)= @intset((x,y),(x,y)∈E; {d_x})(x)";
    let d = "d nu=x dx";
    values(&[
        // ∫_{−1}^{2} |x| dx = 1/2 + 2
        (e, "abs(nu)([-1,2])", 2.5),
        (d, "abs(nu)([-1,2])", 2.5),
        (d, "nu^(+)([-1,2])", 2.0),
        (d, "nu^(-)([-1,2])", 0.5),
        (d, "nu([-1,2])", 1.5),
        ("d nu=(1-x^2)dx", "abs(nu)([0,2])", 2.0),
        // 点と密度: 1/2 + 2 + 3
        ("d nu=x dx-3{delta}_1", "abs(nu)([-1,2])", 5.5),
        ("d nu=x dx-3{delta}_1", "nu^(-)([-1,2])", 3.5),
        // 重なる密度: 2 − 1 の所と、−1 だけの所
        ("nu=2@restrict({lambda},[0,1])-@restrict({lambda},[0,3])", "abs(nu)(ℝ)", 3.0),
        ("nu=2@restrict({lambda},[0,1])-@restrict({lambda},[0,3])", "nu^(+)(ℝ)", 1.0),
        // 平面: −1 ≤ x ≤ 1 の x dA
        ("d nu=x dA", "abs(nu)([-1,1]×[0,1])", 1.0),
    ]);
    assert_eq!(exact(d, "abs(nu)([-1,2])").as_deref(), Some(r"\frac{5}{2}"));
    // スライダー・関数の名前の絶対値は、今までどおり
    values(&[("nu=-3", "abs(nu)", 3.0), ("f(x)=x-5", "abs(f(1))", 4.0)]);
}

// ---------------------------------------------------------------------------
// 有限集合の商
// ---------------------------------------------------------------------------

const SIX: &str = "A=(⦃1,2,3,4,5,6⦄)";

#[test]
fn finite_quotients() {
    let by3 = format!("{SIX};;R= ⦃(x,y)∣3∣x-y⦄");
    let tilde = format!("{SIX};;x∼y:⇔3∣x-y");
    let named = format!("{SIX};;R(x,y):⇔3∣x-y");
    for (d, row) in [(&by3, "A/R"), (&by3, "((A)/(R))"), (&tilde, "A/(∼)"), (&tilde, "A/∼"), (&named, "A/R")] {
        let k = read(d, row).unwrap_or_else(|e| panic!("{d} | {row}: {e}"));
        assert!(k.contains("3 個の類"), "{d} | {row}: {k}");
    }
    let pairs = "A=(⦃1,2,3,4⦄);;R=(⦃(1,1),(2,2),(3,3),(4,4),(1,2),(2,1)⦄)";
    says(&[
        (pairs, "A/R", "3 個の類"),
        ("n=2;;A=(⦃1,2,3,4,5⦄);;R=⦃(x,y)∣n∣x-y⦄", "A/R", "2 個の類"),
        ("n=4;;A=(⦃1,2,3,4,5⦄);;R=⦃(x,y)∣n∣x-y⦄", "A/R", "4 個の類"),
        // 平面の点: 原点からの距離で
        ("P=(⦃(1,0),(0,1),(2,0),(1,1),(-1,1)⦄);;(x,y)∼(u,v):⇔x^2+y^2=u^2+v^2", "P/∼", "3 個の類"),
        (&by3, "Q=A/R", "3 個の類"),
    ]);
    values(&[(&by3, "abs(A/R)", 3.0), (pairs, "abs(A/R)", 3.0), (&format!("{by3};;Q=A/R"), "abs(Q)", 3.0)]);
    says(&[
        (&by3, "A/R=⦃⦃1,4⦄,⦃2,5⦄,⦃3,6⦄⦄", "成り立つ（真）"),
        (&by3, "A/R=⦃⦃1,4⦄,⦃2,5⦄,⦃3⦄⦄", "成り立たない（偽）"),
        (&by3, "⦃1,4⦄∈A/R", "成り立つ（真）"),
        (&by3, "⦃1,2⦄∈A/R", "成り立たない（偽）"),
    ]);
}

#[test]
fn relations_that_are_not_equivalences() {
    says(&[
        // (4, 4) が無い
        ("A=(⦃1,2,3,4⦄);;R=(⦃(1,1),(2,2),(3,3),(1,2),(2,1)⦄)", "A/R", "反射律が壊れています: 4 R 4"),
        ("A=(⦃1,2,3⦄);;R=(⦃(1,1),(2,2),(3,3),(1,2)⦄)", "A/R", "対称律が壊れています: 1 R 2"),
        ("A=(⦃1,2,3⦄);;x∼y:⇔abs(x-y)<=1", "A/∼", "推移律が壊れています: 1 ∼ 2 と 2 ∼ 3"),
        ("A=(⦃1,2,3⦄);;x∼y:⇔x<=y", "A/∼", "対称律"),
        // 台が有限でない
        ("A=⦃x∣x∈([0,1])⦄;;x∼y:⇔3∣x-y", "A/∼", "有限集合にしてください"),
    ]);
    // 数で割る行・群で割った商は、今までどおり
    says(&[("A=(⦃1,2,3,4⦄);;a=3", "A/a", "4 個: 1/3, 2/3, 1, 4/3"), ("", "ℤ/3ℤ", "3 個の類")]);
}

#[test]
fn classes_without_subscripts() {
    let d = format!("{SIX};;x∼y:⇔3∣x-y;;A/∼");
    says(&[(&d, "[2]", "同値類 [2]"), (&d, "[2]_(∼)", "")]);
    // 商の行が無くても、関係がただ 1 つなら、その類（文書 42 の ST7）。関係も商も無ければ、今までどおり
    assert!(read(&format!("{SIX};;x∼y:⇔3∣x-y"), "[2]").unwrap().contains("同値類 [2]"));
    assert!(!read(SIX, "[2]").unwrap().contains("同値類"));
}

// ---------------------------------------------------------------------------
// 層ケーキの積分
// ---------------------------------------------------------------------------

#[test]
fn layer_cake_in_the_plane() {
    use std::f64::consts::PI;
    // ∫₀¹ π(1 − t) dt = π/2
    values(&[
        ("", "@int(t,0,1)(mu(⦃(x,y)∣x^2+y^2<=1, 1-x^2-y^2>t⦄))", PI / 2.0),
        // 2 − x² − y² の 0 < t < 2: ∫ π(2 − t) dt = 2π
        ("", "@int(t,0,2)(mu(⦃(x,y)∣2-x^2-y^2>t⦄))", 2.0 * PI),
        // 箱の上の x + y: ∫∫ (x + y) = 1
        ("", "@int(t,0,2)(mu(⦃(x,y)∣(x,y)∈[0,1]×[0,1], x+y>t⦄))", 1.0),
        ("", "@int(s,0,1)({area}(⦃(x,y)∣x^2+4y^2<1-s⦄))", PI / 4.0),
    ]);
}
