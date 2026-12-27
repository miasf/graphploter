//! 名前の読み方: 座標の式に付けた名前（$h=x^2+3y^2$ の $\Delta h$。`generic/fields.rs`）、座標と同じ字の名前（$w=\tfrac12$・$z=t^2$。`generic/letters.rs`）、
//! 決まりを書かない $i,j,k$ と、生成元 1 つの決まり（`exterior/clifford/rules.rs`）、どこでも成り立たない等式。答えは手計算。真の行と偽の行を対に置く

#[path = "common/sets.rs"]
mod sets;

use sets::Sets;

fn sheet(rows: &[&str]) -> Sets {
    rows.iter().fold(Sets::new(), |s, r| s.def(r))
}

fn kind(rows: &[&str], line: &str) -> String {
    sheet(rows).read(line).unwrap_or_else(|e| e)
}

/// 真の行と偽の行
#[track_caller]
fn decides(rows: &[&str], yes: &[&str], no: &[&str]) {
    for (lines, want) in [(yes, "成り立つ（真）"), (no, "（偽）")] {
        for line in lines {
            let got = kind(rows, line);
            let general = want == "（偽）" && got.contains("一般には成り立たない");
            assert!(got.contains(want) || general, "{rows:?} / {line}: {got}（{want} のはず）");
        }
    }
}

#[test]
fn names_of_expressions_in_the_coordinates() {
    decides(&["h=x^2+3y^2"], &["@lap h=8", "@grad h=(2x,6y)", "@diff(x) h=2x", "h(1,2)=13"], &["@lap h=6", "h(1,2)=12"]);
    decides(&["u=x^3-3xy^2", "v=3x^2y-y^3"], &["@diff(x) u=3x^2-3y^2", "@lap u=0", "u(1,2)=-11"], &["@lap v=1", "u(1,2)=11"]);
    decides(&["g=x^3"], &["g(2)=8", "@int(x,0,2)(g)=4"], &["g(2)=9", "@int(x,0,2)(g)=5"]);
    // 数列の初項は、名前でなく数列の項
    let orbit = kind(&["z_(n+1)=z_(n)^(2)-1", "z_0=x+iy"], "@escape(z_0,50)");
    assert!(orbit.contains("脱出時間"), "{orbit}");
    // ほかの名前の式の中の名前
    decides(&["g=x^2", "h=g+5y"], &["@diff(y) h=5", "h(2,1)=9"], &["@diff(y) h=1", "h(2,1)=8"]);
}

#[test]
fn a_slider_keeps_the_equation() {
    let c = Sets::new().slider("c", 4.0);
    let got = c.read("c=x^2+y^2").unwrap();
    assert!(got.contains("陰関数"), "{got}");
    // 極座標・媒介変数の面の行は、名前の行でない
    assert!(!kind(&[], "r=1+cos(theta)").contains("定義"));
}

#[test]
fn numbers_named_like_coordinates() {
    decides(&["z=s^3", "w=s^2"], &["w^3-z^2=0", "w^3=z^2"], &["w^3-z^2=2"]);
    decides(&["w=1/4"], &["w+1=5/4", "sqrt(w)=1/2", "w=2/8"], &["w+1=3/4", "sqrt(w)=1/4", "w=1/8"]);
    decides(&["w=1+2i"], &["w=5/(1-2i)", "abs(w)^2=5"], &["w=1-2i", "abs(w)^2=3"]);
    decides(&["z=1+2i"], &["z=5/(1-2i)"], &["z=1-2i", "z=1"]);
    assert!(kind(&[], "w=1/4").contains("定義"));
    // 図の行はそのまま
    assert!(kind(&["z=1+2i"], "z=x^2+y^2").contains("z = f(x, y)"));
    assert!(kind(&["w=1/4"], "z=x+w").contains("z = f(x, y)"));
    // ベクトルの名前
    decides(&["u=(1,2)", "w=3u"], &["abs(w)^2=45"], &["abs(w)^2=5"]);
}

#[test]
fn units_without_the_rules() {
    decides(&[], &["ij=k", "jk=i", "ij=-ji", "(1+i)(1+j)=1+i+j+k"], &["ij=-k", "ij=ji", "(1+i)(1+j)=1+i+j-k"]);
    decides(&["q=(1+j)/sqrt(2)"], &["qkq^(-1)=i", "qiq^(-1)=-k"], &["qkq^(-1)=-i", "qiq^(-1)=k"]);
    // 添字・Σ の番号・スライダーは、数の文字
    assert!(kind(&[], "@sum(k,1,3) k=6").contains("（真）"));
    let numbers = Sets::new().slider("j", 2.0).slider("k", 3.0);
    assert!(numbers.read("ij=k").unwrap().contains("（偽）"));
    assert!(!kind(&[], "i+j=k").contains("四元数"));
}

#[test]
fn one_generator() {
    decides(&["j^(2)=1"], &["(1+j)(1-j)=0", "(2+j)(2-j)=3", "j≠±1", "j≠2+j"], &["(1+j)(1-j)=2", "(2+j)(2-j)=5", "j^(3)≠±j", "j^(2)≠1"]);
    decides(&["{varepsilon}^(2)=0"], &["(2+{varepsilon})^(3)=8+12{varepsilon}", "e^(3{varepsilon})=1+3{varepsilon}"], &["(2+{varepsilon})^(3)=8", "e^(3{varepsilon})=1"]);
    // 数でないと書いてある文字だけ
    decides(&["a^(2)=1", "a≠1"], &["(1+a)(1-a)=0"], &["(1+a)(1-a)=1"]);
    assert!(!kind(&["a^(2)=1"], "a^(2)=1").contains("クリフォード"));
}

#[test]
fn laws_with_finitely_many_values() {
    let quarter = "Z∼U⦃2,2i⦄";
    decides(&[quarter], &["@mean(Z)=1+i", "@mean(Z^2)=0", "@mean(abs(Z)^2)=4", "{Var}(Z)=2"], &["@mean(Z)=1-i", "@mean(Z^2)=4", "{Var}(Z)=4"]);
    let table = ["@prob(@cases(1,X=0;0))=@prob(@cases(1,X=3;0))=1/4", "@prob(@cases(1,X=1;0))=1/2"];
    decides(&table, &["E[X]=5/4", "@prob(@cases(1,X>=1;0))=3/4", "E[e^(sX)]=(1+2e^s+e^(3s))/4"], &["E[X]=1", "@prob(@cases(1,X>=1;0))=1/4"]);
    let got = kind(&table, table[1]);
    assert!(got.contains("P(X = 3) = 1/4"), "{got}");
    // 和が 1 でない確率からは、平均を出さない
    assert!(!kind(&table[1..], "E[X]=1/2").contains("（真）"));
    assert!(kind(&table[1..], table[1]).contains("確率の和が 1/2") || kind(&table[1..], table[1]).contains("確率の和が 0.5"));
    // 平均の中の平均
    decides(&table, &["E[(X-E[X])^2]=19/16"], &["E[(X-E[X])^2]=1"]);
    // 決めていない文字のある平均（特性関数）
    decides(&["X∼{Ber}(1/4)"], &["E[e^(itX)]=(3+e^(it))/4"], &["E[e^(itX)]=(1+3e^(it))/4"]);
}

#[test]
fn derivative_matrices_by_name() {
    decides(&["h(z)=3z+2conj(z)"], &["@det Dh=5"], &["@det Dh=13"]);
    decides(&["F(x,y)=(xy,y^2)"], &["DF(2,3)=⟦3,2;0,6⟧", "@det DF(2,3)=18"], &["DF(2,3)=⟦3,2;0,3⟧", "@det DF(2,3)=9"]);
    // 向きを入れた微分は、行列でなく値
    let along = sheet(&["f(x,y)=x^2y"]).read("Df(1,2) @gauss((3,4))").unwrap_or_else(|e| e);
    assert!(along.contains("向き") && !along.contains("行列"), "{along}");
}

#[test]
fn values_on_the_sphere() {
    // pa1: ∞ を値に取るのは、ℂ̂ の上の写像と宣言したときだけ（前は宣言が無くても真と言っていた。T(z)=1/z だけなら T(0) は定義されない）
    let map = "T:ℂ∪⦃∞⦄→ℂ∪⦃∞⦄";
    decides(&[map, "T(z)=(z+1)/(z-2)"], &["T(2)=∞", "T(∞)=1", "T(5)=2"], &["T(2)=0", "T(3)=∞", "T(∞)=∞"]);
    decides(&[map, "T(z)=z^2+i"], &["T(∞)=∞"], &["T(0)=∞", "T(∞)=3"]);
    decides(&[map, "T(z)=(iz+1)/(z-2i)"], &["T(∞)=i", "T(2i)=∞"], &["T(∞)=1", "T(i)=∞"]);
    decides(&["T(z)=(z+1)/(z-2)"], &["T(5)=2"], &["T(5)=3", "T(3)=∞"]);
}

#[test]
fn contour_integrals_of_matrices() {
    let a = "A=⟦2,1;0,5⟧";
    let circle = |r: u32, f: &str| format!("1/(2pi i)@intset((z),abs(z)={r}; {{d_z}})({f})");
    let row = |r, f, right: &str| format!("{}={right}", circle(r, f));
    let (yes, no) = (row(3, "(zI-A)^(-1)", "⟦1,-1/3;0,0⟧"), row(3, "(zI-A)^(-1)", "I"));
    decides(&[a], &[&yes, &row(6, "(zI-A)^(-1)", "I"), &row(6, "z(zI-A)^(-1)", "A")], &[&no, &row(6, "z(zI-A)^(-1)", "I")]);
}

#[test]
fn partial_traces() {
    let r = "R=⟦1,2,0,0;0,3,0,5;0,0,4,0;0,0,7,6⟧";
    decides(&[r], &["{Tr}_2(R)=⟦4,5;0,10⟧", "{Tr}_1 R=⟦5,2;7,9⟧"], &["{Tr}_2(R)=⟦5,2;7,9⟧", "{Tr}_1 R=⟦4,5;0,10⟧"]);
    // 縦のベクトルから作った行列
    decides(&["u=(1,0,2,i)^(T)/ sqrt(6)", "R=uu^(∗)"], &["{Tr}_2 R=⟦1/6,1/3;1/3,5/6⟧"], &["{Tr}_1 R=⟦1/6,1/3;1/3,5/6⟧"]);
    decides(&["v=(1,2,0,1)^(T)", "R=vv^(∗)"], &["{Tr}_2 R=⟦5,2;2,1⟧"], &["{Tr}_2 R=I"]);
}

#[test]
fn homogeneous_coordinates() {
    decides(&["p=[1:3i:2]"], &["p=[i:-3:2i]", "[2:6i:4]=p"], &["p=[1:3i:-2]", "p=[1:0:0]"]);
    decides(&[], &["[1:2]=[3:6]"], &["[1:2]=[2:1]"]);
    assert!(kind(&[], "p=[1:3i:2]").contains("射影空間の点"));
    assert!(kind(&["p=[1:2]"], "p=[1:2:3]").contains("成分の数"));
    assert!(kind(&["q=2"], "p=[1:q]").contains("射影空間の点"));
    assert!(kind(&[], "[0:0]=[1:2]").contains("0 でない"));
}

#[test]
fn differences_that_are_imaginary() {
    decides(&["z(t)=3e^(it)"], &["@int(t,pi,0)(z'(t)/z(t))=-pi i"], &["@int(t,pi,0)(z'(t)/z(t))=pi i"]);
}

#[test]
fn equations_that_never_hold() {
    for line in ["x^2+3=x^2", "(x-y)^2=x^2-2xy+y^2+1", "abs(e^(2ix))=3"] {
        let got = Sets::new().mesh(line).kind();
        assert!(got.contains("（偽）"), "{line}: {got}");
    }
    for line in ["x^2+3=4x", "x^2+y^2=-1+2x"] {
        let got = Sets::new().mesh(line).kind();
        assert!(!got.contains("（偽）"), "{line}: {got}");
    }
}

/// 有限集合を 4 つ以上かけた集合
#[test]
fn products_of_many_finite_sets() {
    let v = "V=(⦃0,1⦄×⦃0,1⦄×⦃0,1⦄×⦃0,1⦄×⦃0,1⦄)";
    let got = Sets::new().set("line=true").read(v).unwrap_or_else(|e| e);
    assert!(got.contains("32 個"), "{got}");
    decides(&[v], &["(1,0,1,1,0)∈V", "abs(V)=32"], &["(1,0,2,1,0)∈V", "abs(V)=10"]);
}
