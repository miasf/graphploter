//! まだ読めなかった書き方（文書 30 の前半 NX）。答えは手計算

#[path = "common/sets.rs"]
mod sets;

use graph_core::exact_eval;
use sets::Sets;

/// 定義の行 `defs`（` ; ` 区切り）を入れた図（新しい行の読み方）
fn with(defs: &str) -> Sets {
    let (rows, sliders) = split(defs);
    let s = rows.iter().fold(Sets::new().set("line=true"), |s, d| s.def(d));
    sliders.iter().fold(s, |s, (n, v)| s.slider(n, *v))
}

/// 定義の行と、スライダー（`a1=2` のような、名前と数だけの行。漸化式の初めの値も）
fn split(defs: &str) -> (Vec<&str>, Vec<(&str, f64)>) {
    let slider = |d: &str| d.split_once('=').is_some_and(|(_, v)| v.parse::<f64>().is_ok());
    let rows: Vec<&str> = defs.split(" ; ").filter(|d| !d.is_empty()).collect();
    let sliders = rows.iter().filter(|d| slider(d)).filter_map(|d| d.split_once('=')).map(|(n, v)| (n, v.parse().unwrap())).collect();
    (rows.into_iter().filter(|d| !slider(d)).collect(), sliders)
}

fn exact(defs: &str, row: &str) -> (u8, String, f64) {
    let (rows, sliders) = split(defs);
    let names: Vec<&str> = sliders.iter().map(|s| s.0).collect();
    let values: Vec<f64> = sliders.iter().flat_map(|s| [s.1, 0.0]).collect();
    let r = exact_eval(row, &rows.join("\n"), &names.join(","), &values, "", 0.0);
    (r.status(), format!("{}{}", r.latex(), r.reason()), r.approx().first().copied().unwrap_or(f64::NAN))
}

/// 値の行。描く道でも読める
#[track_caller]
fn value(defs: &str, row: &str, want: f64) {
    let (status, text, got) = exact(defs, row);
    assert!(status == 1 && (got - want).abs() < 1e-9, "{row}: {status} {text} {got} ≠ {want}");
    with(defs).read(row).unwrap_or_else(|e| panic!("{row}: {e}"));
}

/// 種類の文に、その言葉が入る
#[track_caller]
fn says(defs: &str, row: &str, word: &str) {
    let got = with(defs).read(row).unwrap_or_else(|e| panic!("{row}: {e}"));
    assert!(got.contains(word), "{row}: {got}（{word} が無い）");
}

// ---- NX1 数列の項の集合・整数の点の個数・u, v, w ----

#[test]
fn sets_of_the_terms_of_a_sequence() {
    let b = "b_(n)=((1)/(n))";
    with(b).same("⦃b_(k)∣1<=k<=5⦄", "(⦃1,1/2,1/3,1/4,1/5⦄)");
    with("b_(n)=(-1)^(n)").same("⦃b_(n)∣1<=n<=9⦄", "(⦃-1,1⦄)");
    with("b_(n)=n^(2)").half(40.0).same("⦃n∣(n∈ℕ)∧(b_(n)<30)⦄", "(⦃1,2,3,4,5⦄)");
    // 漸化式は番号を並べる
    let a = "a_(n+1)=2a_(n)+1 ; a1=1";
    with(a).half(40.0).same("⦃a_(n)∣1<=n<=5⦄", "(⦃1,3,7,15,31⦄)");
    with("a_(n+1)=a_(n)+1 ; a1=1").same("⦃(n,a_(n))∣1<=n<=4⦄", "(⦃(1,1),(2,2),(3,3),(4,4)⦄)");
    // 初めの値が無ければ、空集合とは言わない
    assert!(with("a_(n+1)=2a_(n)+1").read("⦃a_(n)∣1<=n<=5⦄").is_err());
    // 定義した集合・上限・個数
    value("a_(n+1)=((a_(n))/(2))+1 ; a1=1 ; A= ⦃a_(n)∣1<=n<=5⦄", "abs(A)", 5.0);
    with("b_(n)=((1)/(n)) ; B= ⦃b_(n)∣n∈ℕ⦄").same("y=@supof(B)", "y=1");
}

#[test]
fn whole_points_are_counted() {
    for (row, want) in [
        ("abs( ⦃x∣(x∈ℤ)∧(x^(2)<10)⦄ )", 7.0),
        ("abs( ⦃x∣(x∈ℤ)∧(x^(2)=2)⦄ )", 0.0),
        ("abs( ⦃(x,y)∣((x,y)∈ℤ×ℤ)∧(x^(2)+y^(2)<=4)⦄ )", 13.0),
        ("abs( ⦃(x,y)∣((x,y)∈ℤ×ℤ)∧(x^(2)+y^(2)<=100)⦄ )", 317.0),
        ("abs( ⦃(x,y,z)∣((x,y,z)∈ℤ×ℤ×ℤ)∧(x^(2)+y^(2)+z^(2)<=1)⦄ )", 7.0),
        ("abs( ⦃(x,y)∣((x,y)∈ℕ×ℕ)∧(x+y<=4)⦄ )", 6.0),
        ("abs( ⦃(x,y)∣((x,y)∈ℕ×ℕ)∧(xy=12)⦄ )", 6.0),
        ("abs( ⦃2k+1∣k∈ℤ, k^(2)<10⦄ )", 7.0),
    ] {
        value("", row, want);
    }
    // 終わりが無ければ ∞、どちらとも言えなければ誤り（ペル方程式）
    says("", "abs( ⦃(x,y)∣((x,y)∈ℤ×ℤ)∧(y>x^(2))⦄ )", "∞");
    assert!(with("").read("abs( ⦃(x,y)∣((x,y)∈ℤ×ℤ)∧(x^(2)-2y^(2)=1)⦄ )").is_err());
    // 長さ・面積の読み方は前のまま
    value("", "abs( ⦃x∣x^(2)<9⦄ )", 6.0);
}

#[test]
fn sizes_of_combined_sets() {
    let t = "A=(⦃1,2,3⦄) ; C=(⦃2,3,4⦄)";
    value(t, "((abs(A∩C))/(abs(C)))", 2.0 / 3.0);
    value(t, "abs(A∪C)", 4.0);
    value(t, "abs(A×C)", 9.0);
    value(&format!("{t} ; P(A,B)=((abs(A∩B))/(abs(B)))"), "P(A,C)", 2.0 / 3.0);
    value("R(n)=⦃1,2,n⦄", "abs(R(4))", 3.0);
}

#[test]
fn u_v_w_can_be_functions() {
    value("u(x)=e^(-x^(2))", "u(0)", 1.0);
    value("v(t)=3t+1", "v(2)", 7.0);
    value("w(x)=x+1", "@int(x,0,1)(w(x))", 1.5);
    value("u(x,y)=x^(2)-y^(2) ; v(x,y)=2xy", "u(1,2)+v(1,2)", 1.0);
    with("u(x)=x^(2)").same("y=u(x)", "y=x^2");
    // 括弧の無い u は、媒介変数のまま
    with("u(x)=x^(2)").solid().same("(u,v,u+v)", "(u,v,(u)+v)");
    says("u(x)=x^(2)", "(u,v,u+v)", "曲面");
}

#[test]
fn a_relation_through_a_scaled_number_set() {
    let t = "x∼y⇔x-y∈3ℤ";
    says(t, "1∼4", "真");
    says(t, "1∼3", "偽");
    with(t).same("⦃x∣x∼1⦄", "⦃x∣((x-1)/3)∈ℤ⦄");
}

// ---- NX2 点を表す文字 1 つ ----

const PLANE: &str = "[-∞,∞]×[-∞,∞]";
const SPACE: &str = "[-∞,∞]×[-∞,∞]×[-∞,∞]";

#[test]
fn a_letter_can_be_a_point() {
    let s = Sets::new();
    s.same(&format!("⦃P∣(P∈{PLANE})∧(@norm(P) <=1)⦄"), "⦃(x,y)∣x^(2)+y^(2)<=1⦄");
    s.same(&format!("⦃x∣(x∈{PLANE})∧(x_1^(2)+x_2^(2)<=1)⦄"), "⦃(x,y)∣x^(2)+y^(2)<=1⦄");
    s.same(&format!("⦃p∣(p∈{PLANE})∧(p_1>=p_2)⦄"), "⦃(x,y)∣x>=y⦄");
    let ball = Sets::new().solid();
    ball.member(&format!("⦃P∣(P∈{SPACE})∧(@norm(P-(1,0,0)) <=1)⦄"), &[(1.0, 0.0, 0.0), (1.9, 0.0, 0.0), (1.0, 0.0, 0.9)], &[(-0.1, 0.0, 0.0), (1.0, 0.0, 1.1)]);
    with("P=(1,2)").member(&format!("⦃X∣(X∈{PLANE})∧(@norm(X-P) <1)⦄"), &[(1.0, 2.0), (1.9, 2.0)], &[(0.0, 0.0), (1.0, 0.9)]);
}

#[test]
fn points_of_a_set_are_moved() {
    let disk = "A= ⦃(x,y)∣x^(2)+y^(2)<1⦄";
    with(disk).member("⦃p+(2,0)∣p∈A⦄", &[(2.0, 0.0), (2.9, 0.0)], &[(0.0, 0.0), (0.9, 0.0)]);
    with(disk).member("⦃2p∣p∈A⦄", &[(1.9, 0.0), (0.0, -1.9)], &[(2.1, 0.0)]);
    with("A=(⦃(0,0),(1,1)⦄)").same("⦃p+(2,0)∣p∈A⦄", "(⦃(2,0),(3,1)⦄)");
    with(&format!("F(x,y)=(x+y,y) ; {disk}")).member("⦃F(p)∣p∈A⦄", &[(1.2, 0.6)], &[(1.2, 0.0)]);
    // A × A の組は成分が 4 個
    says("A=(⦃(0,0),(1,0),(3,0)⦄)", "⦃(p,q)∣((p,q)∈A×A)∧(@norm(p-q) <=1)⦄", "成分が 4 個");
}

#[test]
fn matrices_and_point_letters() {
    let a = "A= ⟦2,0;0,1⟧";
    with(a).same(&format!("⦃x∣(x∈{PLANE})∧(x^(T)Ax<=1)⦄"), "⦃(x,y)∣2x^(2)+y^(2)<=1⦄");
    with("A= ⟦2,1;1,1⟧ ; b=(1,2)").same(&format!("⦃x∣(x∈{PLANE})∧(Ax<=b)⦄"), "⦃(x,y)∣(2x+y<=1)∧(x+y<=2)⦄");
    with(a).member(&format!("⦃Ax∣x∈{PLANE}, @norm(x) <=1⦄"), &[(1.9, 0.0), (0.0, 0.9)], &[(2.1, 0.0), (0.0, 1.1)]);
    // 右の 0 は零ベクトル
    with("A= ⟦1,1;1,1⟧").read(&format!("⦃x∣(x∈{PLANE})∧(Ax=0)⦄")).unwrap();
}

#[test]
fn points_run_through_a_set() {
    let s = "S=(⦃(0,0),(2,0)⦄)";
    let union = [(0.0, 0.4), (2.0, 0.4)];
    with(s).member(&format!("@bigcup(s; s∈S) ⦃x∣(x∈{PLANE})∧(@norm(x-s) <0.5)⦄"), &union, &[(1.0, 0.0)]);
    with(s).member(&format!("⦃x∣(x∈{PLANE})∧(@exists(s∈S) @norm(x-s) <0.5)⦄"), &union, &[(1.0, 0.0)]);
    let a = "A=(⦃(0,0),(1,0),(3,0)⦄)";
    value(a, "@sumset(p; p∈A) @norm(p)", 4.0);
    with(a).same("((1)/(abs(A))) @sumset(p; p∈A) p", "(4/3,0)");
    value("", "abs( ⦃p∣(p∈ℤ×ℤ)∧(@norm(p) <=2)⦄ )", 13.0);
}

#[test]
fn balls_with_the_radius_below() {
    let b = format!("B_(r)(a)=⦃x∣(x∈{PLANE})∧(@norm(x-a) <r)⦄");
    let ball = "⦃(x,y)∣(x-1)^(2)+y^(2)<1⦄";
    with(&b).same("B_1((1,0))", ball);
    with(&b).same("B_1(1,0)", ball);
    with(&format!("{b} ; p=(1,0)")).same("B_1(p)", ball);
    with(&b).member("@bigcup(k; 1<=k<=3) B_(1/k)((k,0))", &[(1.0, 0.9), (2.0, 0.4), (3.0, 0.3)], &[(2.0, 0.6), (3.0, 0.4)]);
    value(&b, "abs(B_2((0,0)))", 4.0 * std::f64::consts::PI);
    says(&b, "(0.5,0)∈B_1((0,0))", "真");
    says(&b, &b, "B_r(a) の定義");
    let closed = format!("{{bar_B_r}} (a)=⦃x∣(x∈{PLANE})∧(@norm(x-a) <=r)⦄");
    with(&closed).same("{bar_B1} ((1,0))", "⦃(x,y)∣(x-1)^(2)+y^(2)<=1⦄");
    // 添字つきの関数の列は前のまま
    with("f_(n)(x)=x^(n)").same("y=f_2(x)", "y=x^2");
    with("f_(n)(x)=x^(n)").same("y=f_2(3)", "y=9");
}

#[test]
fn u_v_w_can_be_vectors() {
    let t = "u=(1,2) ; v=(3,1)";
    with(t).same("u+v", "(4,3)");
    value(t, "u*v", 5.0);
    value("a=(1,2) ; b=(3,1)", "a*b+1", 6.0);
    value(t, "abs(u)", 5f64.sqrt());
    says(t, "(u,v,u+v)", "曲面");
}
