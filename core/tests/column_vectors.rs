//! 列ベクトル・行列の教科書の書き方: 座標と同じ文字の列ベクトル $x,y$、列を並べた $[b,Ab]$、$1\times1$ のトレース、
//! 式の番号のクロネッカー $\delta_{i+1,j}$、名前の無い行列の向きの微分、超関数の対 $\langle\delta(g),\varphi\rangle$。
//! どれも真と偽を対で確かめる（答えは手計算）
#[path = "common/sets.rs"]
mod sets;

use graph_core::eval::Params;
use graph_core::exact::Outcome;
use sets::Sets;

fn read(rows: &[&str]) -> String {
    let (row, defs) = rows.split_last().unwrap();
    defs.iter().fold(Sets::new().set("line=true"), |s, d| s.def(d)).read(row).unwrap_or_else(|e| format!("誤り: {e}"))
}

fn exact(rows: &[&str]) -> String {
    let params = Params::new();
    let mut last = [rows.last().unwrap().to_string()];
    let _d = graph_core::generic::install(&rows.join("\n"), &mut last, &params).unwrap_or_else(|e| panic!("{rows:?}: {e}"));
    let r = graph_core::exact::evaluate(&last[0], &params);
    match r.outcome {
        Outcome::Found(_) => r.latex,
        o => format!("{o:?}"),
    }
}

fn holds(rows: &[&str]) {
    let got = read(rows);
    assert!(got.contains("（真）"), "{rows:?}: {got}");
}

fn fails(rows: &[&str]) {
    let got = read(rows);
    assert!(got.contains("（偽）"), "{rows:?}: {got}");
}

const G: &str = "G=⟦2,1;1,2⟧";
const X: &str = "x=⟦1;0⟧";
const Y: &str = "y=⟦0;1⟧";

/// 座標と同じ文字でも、列ベクトルと決めて行列と一緒に使えば、列ベクトル
#[test]
fn columns_named_like_coordinates() {
    // 定義の行は、画面と同じく定義の一覧にも入れる
    assert!(read(&[X, X]).starts_with("x の定義"), "{}", read(&[X, X]));
    holds(&[G, X, Y, "x^(T)Gy=1"]);
    fails(&[G, X, Y, "x^(T)Gy=0"]);
    holds(&[G, X, "Gx=⟦2;1⟧"]);
    fails(&[G, X, "Gx=⟦1;2⟧"]);
    let fit = ["A=⟦1,0;1,1;1,2⟧", "b=⟦1;2;2⟧", "x=⟦7/6;1/2⟧"];
    holds(&[fit[0], fit[1], fit[2], "A^(T)(Ax-b)=0"]);
    fails(&[fit[0], fit[1], fit[2], "A^(T)(Ax+b)=0"]);
    let bent = "A=⟦0,0;0,-1⟧";
    fails(&[bent, Y, "y^(T)Ay>=0"]);
    holds(&[bent, Y, "y^(T)Ay<0"]);
    assert_eq!(exact(&[X, Y, "x+y"]), exact(&["u=⟦1;0⟧", "v=⟦0;1⟧", "u+v"]));
    // 太字の名前でも同じ
    holds(&[G, "{vec_x}=⟦1;0⟧", "{vec_y}=⟦0;1⟧", "{vec_x}^(T)G{vec_y}=1"]);
    fails(&[G, "{vec_x}=⟦1;0⟧", "{vec_y}=⟦0;1⟧", "{vec_x}^(T)G{vec_y}=0"]);
}

/// 列ベクトルの行があっても、行列の出ない式の x は座標のまま。束縛した x も
#[test]
fn coordinates_stay_coordinates() {
    for row in ["y=x^2", "x^2+y^2=1", "f(x)=x+1", "z=x+y"] {
        assert_eq!(read(&[X, row]), read(&[row]), "{row}");
    }
    assert_eq!(exact(&[X, G, "@int(x,0,1)(x)"]), "\\frac{1}{2}");
    // 決めていない x は、今までどおり座標
    assert_eq!(read(&[G, "b=⟦2;1⟧", "Gx=b"]), read(&[G, "Gx=⟦2;1⟧"]));
}

/// 角括弧に並べた列ベクトルは、行列の列
#[test]
fn columns_side_by_side() {
    let (a, b) = ("A=⟦0,1;0,0⟧", "b=⟦0;1⟧");
    for c in ["C=[b,Ab]", "C=⦃x∣x∈([b,Ab])⦄"] {
        assert_eq!(exact(&[a, b, c, "@det C"]), "-1", "{c}");
        holds(&[a, b, c, "@rank C=2"]);
        fails(&[a, b, c, "@rank C=1"]);
    }
    // 数の区間は、区間のまま
    assert_eq!(read(&[b, "C=⦃x∣x∈([0,1])⦄"]), read(&["C=⦃x∣x∈([0,1])⦄"]));
}

/// 行 × 列の積は数。そのトレース・行列式は、その数
#[test]
fn a_scalar_has_a_trace() {
    let (a, b) = ("A=⟦1;0⟧", "B=⟦1,0⟧");
    holds(&[a, b, "@tr (AB)= @tr (BA)"]);
    fails(&[a, b, "@tr (AB)= @tr (BA)+1"]);
    assert_eq!(exact(&[a, b, "@tr (BA)"]), "1");
}

/// 番号が式のクロネッカーの δ
#[test]
fn deltas_with_formula_indices() {
    let band = |body: &str| format!("A_(n)= @matrixof(i,1,n;j,1,n)({body})");
    for (body, det) in [
        ("@cdiff(i+j,n+1)", "-1"),
        ("2 @cdiff(ij) - @cdiff(i,j+1) - @cdiff(i+1,j)", "4"),
        ("@cdiff(ij) + @cdiff(i,j+1) - @cdiff(i+1,j)", "3"),
        ("2 @cdiff(ij) - @cdiff(j,1+(i%%n))", "7"),
    ] {
        assert_eq!(exact(&[&band(body), "@det A_3"]), det, "{body}");
    }
    let shift = band("@cdiff(j,i+1)");
    holds(&[&shift, "A_6^(6)=0"]);
    fails(&[&shift, "A_6^(5)=0"]);
}

/// 向き・点に、名前の無い行列を書いた微分
#[test]
fn derivatives_along_unnamed_matrices() {
    for a in ["A=⟦1,0;0,0⟧", "A={diag}(1,0)"] {
        holds(&[a, "D @det (A) @gauss(I_2) =1"]);
        fails(&[a, "D @det (A) @gauss(I_2) =0"]);
        holds(&[a, "D @det (A) @gauss(⟦0,0;0,3⟧) =3"]);
    }
}

/// 点の重み・合成した δ と、試験関数の対
#[test]
fn pairings_with_deltas() {
    let phi = "phi (x)=e^(-x^(2))";
    holds(&[phi, "@dot(dirac (x^(2)-1),phi) =e^(-1)"]);
    fails(&[phi, "@dot(dirac (x^(2)-1),phi) =2e^(-1)"]);
    holds(&[phi, "@dot(@pointmass(1),phi) =e^(-1)"]);
    fails(&[phi, "@dot(@pointmass(1),phi) =1"]);
    holds(&["@dot(@pointmass(a),phi) = phi (a)"]);
    holds(&["@dot(D @pointmass(a),phi) =- phi '(a)"]);
    fails(&["@dot(D @pointmass(a),phi) = phi '(a)"]);
}
