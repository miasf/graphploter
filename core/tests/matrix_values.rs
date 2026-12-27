//! 行列の値と文: 順序（鎖・複素数・根号）・級数と極限で書いた指数関数・ベクトルの微分方程式・特異値・固有多項式・⊙。
//!
//! 真偽の答えは手計算で決めた表 `data/matrix_values.tsv`（番号・分野・行（LaTeX）・答え・理由）。`data/matrix_values.txt` は、その行を画面が
//! 計算エンジンの文に直したもの（同じ順。web の `latexMatrixValues.test.ts` が、今の変換と同じかを見る）
#[path = "common/sets.rs"]
mod sets;

use graph_core::eval::Params;
use graph_core::exact::Outcome;
use sets::Sets;

const A: &str = "A=⟦3,1;1,3⟧";
const B: &str = "B=⟦0,2;1,0⟧";
const J: &str = "J=⟦0,-1;1,0⟧";

fn read(defs: &[&str], row: &str) -> String {
    defs.iter().fold(Sets::new().set("line=true"), |s, d| s.def(d)).read(row).unwrap_or_else(|e| format!("誤り: {e}"))
}

/// 厳密値（画面と同じ入口で）
fn exact(defs: &[&str], src: &str) -> String {
    let params = Params::new();
    let mut rows = [src.to_string()];
    let all = [defs, &[src]].concat().join("\n");
    let _d = graph_core::generic::install(&all, &mut rows, &params).unwrap_or_else(|e| panic!("{src}: {e}"));
    let r = graph_core::exact::evaluate(&rows[0], &params);
    match r.outcome {
        Outcome::Found(_) => r.latex,
        o => format!("{o:?}"),
    }
}

/// どの行も同じ厳密値
fn all_give(defs: &[&str], want: &str, rows: &[&str]) {
    for row in rows {
        assert_eq!(exact(defs, row), want, "{row}");
    }
}

#[test]
fn every_statement_gets_the_right_answer() {
    sets::check_table(include_str!("data/matrix_values.tsv"), include_str!("data/matrix_values.txt"));
}

/// 対称でない行列・正方でない行列の順序は、真でも偽でもない（論理の文の中でも）
#[test]
fn matrices_without_an_order_are_neither() {
    let c = "C=⟦1,2,3;4,5,6⟧";
    for row in ["B≻0", "B≽0", "A≻B", "B≼A", "C≻0", "¬(B≽0)", "B≽0⇒@det B≥0", "A≻0∧B≻0", "0≺B≺5I"] {
        let got = read(&[A, B, c], row);
        assert!(got.starts_with("真偽が決まりません"), "{row}: {got}");
    }
    assert!(read(&["H=⟦2,i;i,2⟧"], "H≻0").contains("エルミート行列ではない"));
    // どこが違うか
    assert!(read(&[A], "A≺4I").contains("固有値 0"));
    assert!(read(&[A], "3I≼A≼4I").contains("3I⪯A の所"), "{}", read(&[A], "3I≼A≼4I"));
}

/// $e^{tB}$ と、定義の級数・極限が同じ式
#[test]
fn exponentials_agree_with_their_definitions() {
    let turn = r"\begin{pmatrix}\cos t & -\sin t\\\sin t & \cos t\end{pmatrix}";
    all_give(&[J], turn, &[
        "e^(tJ)",
        "@sum(k,0,∞) (((tJ)^(k))/(k!))",
        "@sum(n,0,∞) ((t^(n)J^(n))/(n!))",
        "@sum(k,0,∞) ((t^(k))/(k!))J^(k)",
        "I+@sum(k,1,∞) (((tJ)^(k))/(k!))",
        "@lim(n,∞) (I+((tJ)/(n)))^(n)",
        "@lim(m,∞) (I-((tJ)/(m)))^(-m)",
    ]);
    // e^A の第 1 列（A の固有値 4・2、固有ベクトル (1,1)・(1,−1)）
    all_give(&[A], r"\left(\frac{e^{2t}+e^{4t}}{2},\frac{e^{4t}-e^{2t}}{2}\right)", &["e^(tA) ⟦1;0⟧", "@sum(k,0,∞) (((tA)^(k))/(k!)) ⟦1;0⟧"]);
    // 図も同じ種類
    let flow = read(&[B], "exp(tB)");
    assert!(flow.starts_with("e^(tA)"), "{flow}");
    assert_eq!(read(&[B], "@sum(k,0,∞) (((tB)^(k))/(k!))"), flow);
    assert_eq!(read(&[A], "@sum(k,0,∞) (((tA)^(k))/(k!)) ⟦1;0⟧"), "媒介変数表示の曲線");
}

/// 正弦・余弦・等比の級数。発散する等比の級数には、逆行列の値を答えない
#[test]
fn other_power_series() {
    // N² = O: sin N = N、cos N = I
    let n = "N=⟦0,3;0,0⟧";
    assert_eq!(exact(&[n], "@sum(k,0,∞) (((-1)^(k)N^(2k+1))/((2k+1)!))"), r"\begin{pmatrix}0 & 3\\0 & 0\end{pmatrix}");
    assert_eq!(exact(&[n], "@sum(k,0,∞) (((-1)^(k)N^(2k))/((2k)!))"), r"\begin{pmatrix}1 & 0\\0 & 1\end{pmatrix}");
    // J² = −I: sin J = J sinh 1
    assert_eq!(exact(&[J], "@sum(k,0,∞) (((-1)^(k)J^(2k+1))/((2k+1)!))"), r"\begin{pmatrix}0 & -\sinh 1\\\sinh 1 & 0\end{pmatrix}");
    // (I − J/2)⁻¹ と、その k = 1 から
    assert_eq!(exact(&[J], "@sum(k,0,∞) ((J^(k))/(2^(k)))"), r"\begin{pmatrix}\frac{4}{5} & -\frac{2}{5}\\\frac{2}{5} & \frac{4}{5}\end{pmatrix}");
    assert_eq!(exact(&[J], "@sum(k,1,∞) ((J^(k))/(2^(k)))"), r"\begin{pmatrix}-\frac{1}{5} & -\frac{2}{5}\\\frac{2}{5} & -\frac{1}{5}\end{pmatrix}");
    // 途中の番号から: 前の項を引いた残り（N² = O なので 0、J は 24 項を引いた cos の残り）
    assert_eq!(exact(&[n], "@sum(k,2,∞) ((N^(k))/(k!))"), r"\begin{pmatrix}0 & 0\\0 & 0\end{pmatrix}");
    for (from, want) in [(4, "e-1-1-1/2-1/6"), (24, "e-@sum(j,0,23) 1/(j!)"), (100, "e-@sum(j,0,99) 1/(j!)")] {
        assert!(read(&["U=⟦1,0;0,0⟧"], &format!("@falling(@sum(k,{from},∞) ((U^(k))/(k!)),11)={want}")).contains("（真）"), "{from}: {}", read(&["U=⟦1,0;0,0⟧"], &format!("@falling(@sum(k,{from},∞) ((U^(k))/(k!)),11)={want}")));
    }
    // スペクトル半径が 1・4
    for row in ["@sum(k,0,∞) J^(k)", "@sum(k,0,∞) A^(k)"] {
        assert!(!exact(&[A, J], row).contains("pmatrix"), "{row}: {}", exact(&[A, J], row));
    }
}

/// 連立の微分方程式の、どの書き方も同じ解
#[test]
fn systems_of_equations_in_vectors() {
    let want = exact(&[], "x'=2y, y'=x");
    assert!(want.contains(r"C_1e^{-\sqrt{2}t}"), "{want}");
    let rows = [
        "@diff( t) ⟦x;y⟧ =B ⟦x;y⟧",
        "@diff( t) ⟦x;y⟧ = ⟦0,2;1,0⟧ ⟦x;y⟧",
        "@diff( t) (x,y)=(2y,x)",
        "@diff( t) (x,y)=B(x,y)",
        "@diff( t) ⟦x(t);y(t)⟧ =B ⟦x(t);y(t)⟧",
        "⟦x'(t);y'(t)⟧ =B ⟦x(t);y(t)⟧",
        "{vec_x} '=B {vec_x}",
        "{vec_x} '(t)=B {vec_x} (t)",
        "{vec_u} '=B {vec_u}",
        "@diff(t) {vec_u} =B {vec_u}",
        "((d {vec_x})/(dt))=B {vec_x}",
        "x'=Bx",
    ];
    all_give(&[B], &want, &rows);
    for row in rows {
        let kind = read(&[B], row);
        assert!(kind.starts_with("常微分方程式の解曲線"), "{row}: {kind}");
        // x・y は、定数ではない
        assert!(!kind.contains("関係しない"), "{row}: {kind}");
    }
    // 定数の項・2 階・3 次
    assert_eq!(exact(&[A, "b=(1,0)"], "{vec_x} '=A {vec_x} +b"), exact(&[], "x'=3x+y+1, y'=x+3y"));
    assert_eq!(exact(&[A], "{vec_x} ''=-A {vec_x}"), exact(&[], "x''=-3x-y, y''=-x-3y"));
    assert_eq!(exact(&["R=⟦0,1,0;-1,0,0;0,0,1⟧"], "@diff(t) {vec_u} =R {vec_u}"), exact(&[], "x'=y, y'=-x, z'=z"));
    // 初めの条件（ベクトルで・名前で・座標で）
    let start = exact(&[], "x'=2y, y'=x, x(0)=1, y(0)=3");
    assert!(start.starts_with("x="), "{start}");
    all_give(&[B, "c=(1,3)"], &start, &["{vec_x} '=B {vec_x} , {vec_x} (0)=(1,3)", "@diff(t) {vec_x} =B {vec_x} , {vec_x} (0)= ⟦1;3⟧", "{vec_u} '=B {vec_u} , {vec_u} (0)=c", "@diff( t) (x,y)=(2y,x), x(0)=1, y(0)=3"]);
    let kind = read(&[B], "@diff( t) (x,y)=B(x,y), x(0)=1, y(0)=3");
    assert!(!kind.contains("関係しない"), "{kind}");
    // 数の方程式・決めた x(t) についての等式は、今までのまま
    assert_eq!(exact(&[], "x'=-x"), "x=C_1e^{-t}");
    let given = ["x(t)=t^(2)", "y(t)=t^(3)"];
    assert!(read(&given, "@diff( t) (x(t),y(t))=(2t,3t^(2))").contains("（真）"));
    assert!(read(&given, "@diff( t) (x(t),y(t))=(2t,3t)").contains("（偽）"));
}

#[test]
fn norms_and_singular_values() {
    all_give(&[A, B], "4", &["@lpnorm(A,2)", "@lpnorm(A,op)", "@norm(A)", "{sigma}_1(A)", "{sigma}_(max)(A)", "@max(x; @norm(x) =1) @norm(Ax)", "@sup(x; x≠0) ((@norm(Ax))/(@norm(x)))", "sqrt({lambda}_(max)(A^(T)A))"]);
    all_give(&[A], r"2\sqrt{5}", &["@lpnorm(A,F)", "sqrt(@tr (A^(T)A))", "sqrt(@sum(i,1,2) @sum(j,1,2) a_(ij)^(2))"]);
    // 複素数の成分: G*G = [[1, i], [−i, 5]] の固有値は 3 ± √5
    let g = "G=⟦1,i;0,2i⟧";
    all_give(&[g], r"\frac{\sqrt{2}+\sqrt{10}}{2}", &["@norm(G)", "@lpnorm(G,2)", "@lpnorm(G,op)", "{sigma}_1(G)"]);
    all_give(&[g], r"\sqrt{6}", &["@lpnorm(G,F)", "sqrt(@tr (G^(†)G))"]);
    // 3 次（固有値 2 ± √2, 2 の正定値）
    let s = "S=⟦2,1,0;1,2,1;0,1,2⟧";
    assert_eq!(exact(&[s], "{sigma}_1(S)"), r"2+\sqrt{2}");
    assert_eq!(exact(&[s], "{sigma}_2(S)"), "2");
    assert!(exact(&[s], "{sigma}_4(S)").contains("特異値は 3 個"));
    // 定義の行・式の中
    assert_eq!(exact(&[A, "s={sigma}_1(A)"], "s+1"), "5");
    // 約数の和 σ_1(6) は、今までのまま
    assert_eq!(exact(&[A], "{sigma}_1(6)"), "12");
    // 長さ
    all_give(&["v=(1,2i)"], r"\sqrt{5}", &["@norm(v)", "sqrt(@dot(v,v))", "sqrt(@sum(k,1,2) abs(v_(k))^(2))", "sqrt(v^(†)v)", "@norm((2,i))"]);
    // ⟨u, w⟩ = Σ u_k w̄_k: 1·(−i) + 2i·1
    assert_eq!(exact(&["v=(1,2i)", "w=(i,1)"], "@dot(v,w)"), "i");
}

#[test]
fn dimensions_of_kernels() {
    let c = "C=⟦1,2,3;4,5,6⟧";
    all_give(&[B, c], "0", &["{nullity} B", "{nullity} (B)", "@dim @ker B", "{nullity} C^(T)"]);
    all_give(&[c], "1", &["{nullity} C", "@dim @ker C"]);
    assert!(read(&[c], "@rank C+{nullity} C=3").contains("（真）"));
}

#[test]
fn polynomials_of_a_letter() {
    all_give(&[A], r"\lambda^{2}-6\lambda+8", &["{chi_A} ( {lambda} )", "p_(A)( {lambda} )", "m_(A)( {lambda} )", "{mu_A} ( {lambda} )", "@det ( {lambda} I-A)"]);
    let d = "D=⟦2,0,0;0,2,0;0,0,5⟧";
    assert_eq!(exact(&[d], "{chi_D} (s)"), "s^{3}-9s^{2}+24s-20");
    assert_eq!(exact(&[d], "m_(D)( {lambda} )"), r"\lambda^{2}-7\lambda+10");
    assert_eq!(read(&[A], "{chi_A} ( {lambda} )"), "固有多項式 χ_A(λ) = λ²−6λ+8");
    // 固有方程式は解く。自分で決める関数は定義のまま
    let roots = read(&[A], "{chi_A} ( {lambda} )=0");
    assert!(roots.starts_with("λ = ") && roots.contains('2') && roots.contains('4'), "{roots}");
    assert!(read(&[A], "p( {lambda} )=@det ( {lambda} I-A)").contains("定義"));
    // λ のスライダーがあれば、その値
    let s = Sets::new().def(A).slider("lambda", 1.0);
    assert!(s.read("{chi_A} ( {lambda} )=3").unwrap().contains("（真）"));
}

#[test]
fn entrywise_products() {
    all_give(&[A, B], r"\begin{pmatrix}0 & 2\\1 & 0\end{pmatrix}", &["A⊙B", "A∘B", "B ⊙ A"]);
    assert_eq!(exact(&["u=(1,2,3)", "v=(4,5,6)"], "u⊙v"), r"\left(4,10,18\right)");
    assert_eq!(exact(&[A, B, "D=A⊙B"], "@det D"), "-2");
    // 論理の ⊙ は、今までのまま
    assert!(exact(&[], "P⊙Q").contains(r"\land"));
}

/// 大きさを書かないベクトルの範囲は、行列の大きさから
#[test]
fn vectors_take_their_size_from_the_matrix() {
    let (t, u) = ("T=⟦2,1,0;1,2,1;0,1,2⟧", "U=⟦2,1,0;1,2,1;0,1,-1⟧");
    assert!(read(&[t], "@forall(x∈ℝ∖⦃0⦄) x^(T)Tx>0").contains("（真）"));
    assert!(read(&[u], "@forall(x∈ℝ∖⦃0⦄) x^(T)Ux>0").contains("（偽）"));
    // 4 次
    let d = "D=⟦1,0,0,0;0,2,0,0;0,0,3,0;0,0,0,-4⟧";
    assert!(read(&[d], "@forall(x∈ℝ∖⦃0⦄) x^(T)Dx>0").contains("（偽）"));
}

/// 値の行列は、行の下にも（複素数の成分・4 次）
#[test]
fn values_are_shown_under_the_row() {
    assert_eq!(read(&[A, B], "A⊗B"), "4×4 の行列");
    assert!(read(&["G=⟦1,i;0,2i⟧"], "G^(†)").starts_with("2×2 の行列"));
    assert_eq!(exact(&["G=⟦1,i;0,2i⟧"], "G^(†)"), r"\begin{pmatrix}1 & 0\\-i & -2i\end{pmatrix}");
}
