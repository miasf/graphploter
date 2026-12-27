//! 教科書の略した書き方: 引数を略した $DF$・$\partial x/\partial r$、対角行列 diag の行、行列を添字に付けた写像 $T_A$、
//! 0 から数える番号、$(1,0,0,\dots)$、成分 1 つの写像の引き戻し、包含写像、媒介変数 $u,v$ の恒等式。
//! どれも真と偽を対で確かめる（答えは手計算）
#[path = "common/sets.rs"]
mod sets;

use sets::Sets;

fn read(rows: &[&str]) -> String {
    let (row, defs) = rows.split_last().unwrap();
    defs.iter().fold(Sets::new().set("line=true"), |s, d| s.def(d)).read(row).unwrap_or_else(|e| format!("誤り: {e}"))
}

fn holds(rows: &[&str]) {
    let got = read(rows);
    assert!(got.contains("（真）"), "{rows:?}: {got}");
}

fn fails(rows: &[&str]) {
    let got = read(rows);
    assert!(got.contains("（偽）"), "{rows:?}: {got}");
}

/// 媒介変数の文字 u・v の恒等式も、a・b と同じに判定する
#[test]
fn identities_in_parameters() {
    holds(&["(u+v)^2=u^2+2u v+v^2"]);
    holds(&["@det(⟦u,v;-v,u⟧)=u^2+v^2"]);
    fails(&["@det(⟦u,v;-v,u⟧)=u^2-v^2"]);
    holds(&["@det(⟦a,b;-b,a⟧)=a^2+b^2"]);
    // 値を決める式は、恒等式の偽と言わない
    assert!(!read(&["u^2+v^2=1"]).contains("（偽）"));
    assert!(!read(&["u=v^2"]).contains("（偽）"));
}

/// 引数を略した導関数は、定義の行の引数で
#[test]
fn derivatives_without_arguments() {
    let f = "F(u,v)=(u,v,uv)";
    holds(&[f, "@det ((DF)^(T)DF)=1+u^(2)+v^(2)"]);
    fails(&[f, "@det ((DF)^(T)DF)=1"]);
    let polar = ["x(r, theta )=r cos theta", "y(r, theta )=r sin theta"];
    let table = "@det(⟦@diff(r) x,@diff(theta) x;@diff(r) y,@diff(theta) y⟧)";
    holds(&[polar[0], polar[1], &format!("{table}=r")]);
    fails(&[polar[0], polar[1], &format!("{table}=r^2")]);
}

/// diag で決めた行列は、成分で書いた行列と同じ
#[test]
fn named_diagonal_matrices() {
    let (c, g) = ("C= {diag} (2,3,5)", "g= {diag} (4,1)");
    holds(&[c, "@tr ( {Lambda} ^(2)C)=31"]);
    fails(&[c, "@tr ( {Lambda} ^(2)C)=30"]);
    holds(&[c, "@det ( {Lambda} ^(2)C)=900"]);
    fails(&[c, "@det ( {Lambda} ^(2)C)=30"]);
    let f = "f(x,y)=x+2y";
    holds(&[f, g, "@bdiff(g) f=(1/4,2)"]);
    fails(&[f, g, "@bdiff(g) f=(1,2)"]);
}

/// 行列に決めた添字の m_D(λ)=… は、最小多項式の等式の主張（番号の族の定義ではない）
#[test]
fn minimal_polynomials_are_claims() {
    for d in ["D={diag}(2,2,5)", "D=⟦2,0,0;0,2,0;0,0,5⟧"] {
        holds(&[d, "m_(D)({lambda})=({lambda}-2)({lambda}-5)"]);
        fails(&[d, "m_(D)({lambda})=({lambda}-2)^2({lambda}-5)"]);
    }
}

/// 場合分けで値を決めた点は、ほかの場合の 0/0 に関わらず決まっている
#[test]
fn chosen_cases_have_their_value() {
    let rows = ["f(z)=sin(z)/z", "g(z)=@cases(f(z),z≠0;1,z=0)"];
    holds(&[rows[0], rows[1], "g(0)=1"]);
    fails(&[rows[0], rows[1], "g(0)=2"]);
    assert!(read(&[rows[0], "f(0)=1"]).contains("0/0"));
}

/// 行列を添字に付けた写像
#[test]
fn maps_named_after_their_matrix() {
    let (a, t) = ("A=⟦1,3;2,4⟧", "T_(A)(x)=Ax");
    // 数直線の表示（⚙）では (1,2) が区間なので、平面の表示で
    let plane = |row: &str| [a, t].iter().fold(Sets::new(), |s, d| s.def(d)).read(row).unwrap();
    assert!(plane("T_(A)((1,0))=(1,2)").contains("（真）"));
    assert!(plane("T_(A)((1,0))=(1,3)").contains("（偽）"));
    let xi = "{xi} =e_1∧e_2";
    holds(&[a, t, xi, "( {Lambda} ^(2) {T_A} )( {xi} )=-2 {xi}"]);
    fails(&[a, t, xi, "( {Lambda} ^(2) {T_A} )( {xi} )=2 {xi}"]);
}

/// 番号を 0 から数える並びと、0 の続く数列
#[test]
fn lists_counted_from_zero() {
    let w = "w=(0,1,0,2)";
    holds(&[w, "@sum(i,0,2) w_(i)(w_(i+1)-w_(i))=-1"]);
    fails(&[w, "@sum(i,0,2) w_(i)(w_(i+1)-w_(i))=2"]);
    holds(&[w, "@sum(i,0,2) (w_(i+1)-w_(i))^(2)=6"]);
    // 1 から数えた行は、そのまま
    holds(&[w, "@sum(i,1,4) w_(i)=3"]);
    let shift = ["S(x)=(0,x_1,x_2,…)", "L(x)=(x_2,x_3,…)", "e=(1,0,0,…)"];
    holds(&[shift[0], shift[1], shift[2], "L(S(e))=e"]);
    fails(&[shift[0], shift[1], shift[2], "S(L(e))=e"]);
}

/// 引き戻し: 成分 1 つの写像、包含写像、範囲つきの積分
#[test]
fn pullbacks() {
    let (f, g) = ("F(t)=(t,t^(2))", "G(x,y)=xy");
    holds(&[f, g, "(G∘F)^(∗)dz=F^(∗)(G^(∗)dz)"]);
    holds(&[f, g, "(G∘F)^(∗)dz=3t^(2)dt"]);
    fails(&[f, g, "(G∘F)^(∗)dz=t^(2)dt"]);
    // 範囲を数で書いた、引き戻しの積分は数の等式
    let (circle, turn) = ("G(t)=( cos t, sin t)", "{alpha} =-y dx+x dy");
    holds(&[circle, turn, "@int({auto},0,2 pi)(G^(∗) {alpha}) =2 pi"]);
    fails(&[circle, turn, "@int({auto},0,2 pi)(G^(∗) {alpha}) =pi"]);
    let ring = "M=⦃(x,y)∣1<=x^(2)+y^(2)<=4⦄";
    let turn = "{omega} =-y dx+x dy";
    let i = "@inclusion({iota};∂M;M)";
    let line = "@intset((x,y),(x,y)∈∂(M); {form})({iota} ^(∗) {omega})";
    holds(&[ring, turn, i, &format!("{line}=6 pi")]);
    fails(&[ring, turn, i, &format!("{line}=10 pi")]);
}
