//! 文書 37 の LN1: 行列の式の書き方。
//!
//! 文の答えは手計算で決めた表 `data/matrix_language.tsv`（番号・分野・行（LaTeX）・答え・理由）。`data/matrix_language.txt` は、その行を画面が
//! 計算エンジンの文に直したもの（同じ順。web の `latexMatrixLanguage.test.ts` が、今の変換と同じかを見る）
#[path = "common/sets.rs"]
mod sets;

use graph_core::eval::Params;
use graph_core::exact::Outcome;
use graph_core::expand::{install, Defs};
use sets::Sets;

const A: &str = "A=⟦1,2;3,4⟧";
const B: &str = "B=⟦0,1;1,1⟧";

fn with(defs: &[&str]) -> Sets {
    defs.iter().fold(Sets::new().set("line=true"), |s, d| s.def(d))
}

fn read(defs: &[&str], row: &str) -> String {
    with(defs).read(row).unwrap_or_else(|e| format!("誤り: {e}"))
}

/// 厳密値（LaTeX の文）
fn exact(defs: &[&str], src: &str) -> String {
    let params = Params::new();
    let _d = install(Defs::parse(&[defs, &[src]].concat().join("\n"), &params));
    let r = graph_core::exact::evaluate(src, &params);
    match r.outcome {
        Outcome::Found(_) => r.latex,
        o => format!("{o:?}"),
    }
}

/// 式の値（小数の道）
fn value(defs: &[&str], src: &str) -> f64 {
    let params = Params::new();
    let _d = install(Defs::parse(&defs.join("\n"), &params));
    graph_core::equation::eval_constant(src).unwrap_or_else(|e| panic!("{src}: {e}"))
}

fn judged(defs: &[&str], pairs: &[(&str, &str)]) {
    for (yes, no) in pairs {
        let got = read(defs, yes);
        assert!(got.contains("（真）"), "{yes}: {got}");
        let got = read(defs, no);
        assert!(got.contains("（偽）"), "{no}: {got}");
    }
}

#[test]
fn every_statement_gets_the_right_answer() {
    sets::check_table(include_str!("data/matrix_language.tsv"), include_str!("data/matrix_language.txt"));
}

/// 定義のままの書き方と、短い書き方が同じ値
#[test]
fn short_forms_agree_with_the_definitions() {
    let same: &[(&str, &str, &str)] = &[
        ("[A,B]", "AB-BA", r"\begin{pmatrix}-1 & -1\\0 & 1\end{pmatrix}"),
        ("A^(-T)", "(A^(-1))^(T)", r"\begin{pmatrix}-2 & \frac{3}{2}\\1 & -\frac{1}{2}\end{pmatrix}"),
        ("A{ones}", "A⟦1;1⟧", r"\left(3,7\right)"),
        ("{ones}^(T)A{ones}", "1+2+3+4", "10"),
        ("AE_12", "A⟦0,1;0,0⟧", r"\begin{pmatrix}0 & 1\\0 & 3\end{pmatrix}"),
        ("AE_(1,2)", "A⟦0,1;0,0⟧", r"\begin{pmatrix}0 & 1\\0 & 3\end{pmatrix}"),
        ("@falling(A^(2),21)", "3·1+4·3", "15"),
        ("@submat(AB,2,1)", "3·0+4·1", "4"),
        ("@submat(A,0,2)", "A⟦0;1⟧", r"\left(2,4\right)"),
        ("{vec} A", "(1,3,2,4)", r"\left(1,3,2,4\right)"),
        ("{vec}(A)", "(1,3,2,4)", r"\left(1,3,2,4\right)"),
        ("A∘B", "⟦0,2;3,4⟧", r"\begin{pmatrix}0 & 2\\3 & 4\end{pmatrix}"),
        ("A^(∘2)", "A∘A", r"\begin{pmatrix}1 & 4\\9 & 16\end{pmatrix}"),
        ("A⊗B", "⟦0A+B-B,B;B,B⟧-⟦0B,B-2B;B-3B,B-4B⟧-⟦B-B,2B-2B;B,B⟧+⟦B,B-B;B,B⟧", ""),
    ];
    for (short, long, value) in same {
        if value.is_empty() {
            assert!(exact(&[A, B], short).starts_with(r"\begin{pmatrix}0 & 1 & 0 & 2\\1 & 1 & 2 & 2"), "{}", exact(&[A, B], short));
            continue;
        }
        assert_eq!(exact(&[A, B], short), *value, "{short}");
        assert_eq!(exact(&[A, B], long), *value, "{long}");
    }
}

#[test]
fn the_size_comes_from_the_neighbours() {
    let c = "C=⟦1,2,3;4,5,6⟧";
    // 長方形の行列の左と右では、1 の長さが違う
    assert_eq!(exact(&[c], "C{ones}"), r"\left(6,15\right)");
    assert_eq!(exact(&[c], "{ones}^(T)C"), r"\begin{pmatrix}5 & 7 & 9\end{pmatrix}");
    assert_eq!(exact(&[c], "E_12C"), r"\begin{pmatrix}4 & 5 & 6\\0 & 0 & 0\end{pmatrix}");
    assert_eq!(exact(&[c], "CE_31"), r"\begin{pmatrix}3 & 0 & 0\\6 & 0 & 0\end{pmatrix}");
    // 平均を引く射影 I − 11ᵀ/n
    judged(&["P=⟦2/3,-1/3,-1/3;-1/3,2/3,-1/3;-1/3,-1/3,2/3⟧"], &[("I-{ones}{ones}^(T)/3=P", "I-{ones}{ones}^(T)/2=P"), ("P{ones}=0", "P{ones}={ones}")]);
    // 番号の入らない大きさ・大きさの決まらない式
    assert!(read(&[A], "A+E_13").contains("行列単位 E_{13} はありません"), "{}", read(&[A], "A+E_13"));
    for row in ["{ones}^(T){ones}=3", "I+E_12"] {
        assert!(read(&[], row).contains("大きさが、式からは決まりません"), "{row}: {}", read(&[], row));
    }
    // 同じ名前の定義があれば、そちら
    assert_eq!(exact(&["E=⟦2,0;0,2⟧", A], "AE"), r"\begin{pmatrix}2 & 4\\6 & 8\end{pmatrix}");
    let s = Sets::new().def(A).slider("E12", 5.0);
    assert!(s.read("y=E_12x").unwrap().contains("y = f"), "{:?}", s.read("y=E_12x"));
    assert!(s.read("E_12A=5A").unwrap().contains("（真）"), "{:?}", s.read("E_12A=5A"));
    let s = Sets::new().def("E_(n)=E_(n-1)+2,E_1=1");
    assert!(s.read("23=E_12").unwrap().contains("（真）"), "{:?}", s.read("23=E_12"));
}

#[test]
fn a_number_after_a_bracket_is_an_entry_only_for_matrices() {
    // 数は、今までどおり下降階乗
    assert_eq!(value(&[], "@falling(5,2)"), 20.0);
    assert_eq!(value(&["f(n)=@falling(n,2)"], "f(6)"), 30.0);
    assert!(Sets::new().slider("N", 7.0).read("@falling(N,2)=42").unwrap().contains("（真）"));
    // 番号の分け方が決まらないとき・範囲の外
    let long = read(&[A], "@falling(A^(3),112)");
    assert!(long.contains("11,2") && long.contains("コンマ"), "{long}");
    assert!(read(&[A], "@falling(A^(3),13)").contains("3 列目はありません"));
    assert!(read(&[A], "@submat(A,[1,3],0)").contains("3 行目はありません"));
    assert!(read(&[A], "@falling(A^(3),1)").contains("2 つの番号"));
    // 番号がスライダー・Σ の文字
    assert_eq!(exact(&[A], "@sum(i,1,2) @falling(A^(2),i i)"), "29");
    let s = Sets::new().def(A).slider("k", 2.0);
    assert!(s.read("@submat(A^(2),1,k)=10").unwrap().contains("（真）"));
}

#[test]
fn large_powers_are_exact() {
    let f = "F=⟦0,1;1,1⟧";
    assert_eq!(exact(&[f], "@falling(F^(100),12)"), "354224848179261915075");
    // f64 では区別できない違い
    judged(&[f], &[("F^(100)=F^(99)F", "F^(100)=F^(99)F+E_11"), ("@falling(F^(90),12)=2880067194370816120", "@falling(F^(90),12)=2880067194370816121")]);
    // 桁のあふれる 1000 乗も、大きさは言う
    assert_eq!(read(&[A], "A^(1000)"), "2×2 の行列");
    assert!(exact(&[A], "@falling(A^(1000),11)").len() > 700);
}

#[test]
fn big_tables_are_read() {
    let k = "K=⟦1,2,3;4,5,6;7,8,10⟧";
    assert_eq!(read(&[k], "K⊗K"), "9×9 の行列");
    // det(K⊗K) = (det K)^6 = (−3)^6
    assert_eq!(exact(&[k], "@det(K⊗K)"), "729");
    judged(&[k], &[("(K⊗K)^(-1)(K⊗K)=I_9", "(K⊗K)(K⊗K)=I_9"), ("(K⊗K)(K⊗K)=(K^(2))⊗(K^(2))", "K⊗K=K⊕K⊕K")]);
    assert_eq!(read(&[k], "K⊗K⊗K"), "27×27 の行列");
    // 数の行列は、大きさに上限が無い（64×64 までだった）
    assert_eq!(read(&[k], "K⊗K⊗K⊗K"), "81×81 の行列");
    // スライダーの入った 9×9 は、今の値で: det(L⊗K) = (det L det K)^3 = ((−3)(−3))^3 = 729
    let s = Sets::new().def(k).def("L=⟦a,2,3;4,5,6;7,8,10⟧").slider("a", 1.0);
    assert!(s.read("@det(L⊗K)").unwrap().contains("det = 729"), "{:?}", s.read("@det(L⊗K)"));
    // 座標の入った成分は、6×6 まで
    let s = Sets::new().def(k).def("L=⟦x,2,3;4,5,6;7,8,10⟧");
    assert!(s.error("@det(L⊗K)").contains("6×6"), "{}", s.error("@det(L⊗K)"));
}

#[test]
fn statements_about_every_matrix() {
    judged(
        &[],
        &[
            ("@forall(A∈ℝ^(2×2)) A^(T)A≽O", "@forall(A∈ℝ^(2×2)) A^(T)A≻O"),
            ("@forall(X∈ℝ^(3×3)) X^(T)X≽O", "@forall(X∈ℝ^(3×3)) X^(T)X≽I"),
            ("@forall(A∈ℝ^(2×2)) A≽O⇒@det A≥0", "@forall(A∈ℝ^(2×2)) @det A≥0⇒A≽O"),
            ("@forall(A∈ℝ^(2×2)) A≻O⇒A≽O", "@forall(A∈ℝ^(2×2)) A≽O⇒A≻O"),
            ("@forall(A∈ℝ^(2×2)) @forall(B∈ℝ^(2×2)) @tr([A,B])=0", "@forall(A∈ℝ^(2×2)) @forall(B∈ℝ^(2×2)) [A,B]=O"),
            ("@forall(A∈ℝ^(2×2)) @forall(B∈ℝ^(2×2)) [A,B]=-[B,A]", "@forall(A∈ℝ^(2×2)) @forall(B∈ℝ^(2×2)) [A,B]=[B,A]"),
            ("@forall(A∈ℝ^(2×2)) @forall(B∈ℝ^(2×2)) A∘B=B∘A", "@forall(A∈ℝ^(2×2)) @forall(B∈ℝ^(2×2)) A∘B=AB"),
            ("@forall(A∈ℝ^(2×2)) @tr(AE_12)=A_21", "@forall(A∈ℝ^(2×2)) @tr(AE_12)=A_12"),
            ("@forall(A∈ℝ^(2×2)) @falling(A^(T),12)=A_21", "@forall(A∈ℝ^(2×2)) @falling(A^(T),12)=A_12"),
            ("@forall(A∈ℝ^(2×3)) {ones}^(T)A{ones}={ones}^(T)A^(T){ones}", "@forall(A∈ℝ^(2×2)) {ones}^(T)A{ones}=@tr A"),
        ],
    );
}

/// 先頭の小行列式だけで半正定値と言わない: ⟦0,0;0,−1⟧ の先頭の小行列式は 0・0
#[test]
fn semidefinite_needs_every_principal_minor() {
    judged(&["M=⟦0,0;0,-1⟧", "S=⟦0,0;0,1⟧"], &[("S≽O∧@det S=0", "M≽O∧@det M=0"), ("@det M=0⇒O≽M", "@det M=0⇒M≽O")]);
}

#[test]
fn functions_and_sequences_of_matrices() {
    // 対角化のいる e^{tA} も、t に数を入れれば計算できる
    judged(&[A, "R(t)=e^(tA)"], &[("R(1)R(2)=R(3)", "R(1)R(2)=R(4)")]);
    judged(&["N=⟦0,1;0,0⟧", "R(t)=e^(tN)"], &[("@forall(s) @forall(t) R(s)R(t)=R(s+t)", "@forall(s) @forall(t) R(s)R(t)=R(st)")]);
    // 定義の行は、誤りではない。使うスライダーと、t に数を入れても計算できないものは、今までどおり
    assert_eq!(read(&[A], "R(t)=e^(tA)"), "R の定義（値が 2×2 の行列の関数）");
    assert!(read(&["C=⟦1,2,3;4,5,6⟧"], "R(t)=e^(tC)").starts_with("誤り"));
    let s = Sets::new().def("B=⟦k,1;1,0⟧").slider("k", 2.0);
    assert_eq!(s.used_sliders("Q(a)=e^(aB)").unwrap(), ["k"]);
    // 行列を受け取って行列を返す関数
    judged(&[A, "f(X)=AX-XA"], &[("f(A^(2))=O", "f(A^(T))=O")]);
    // 番号の付いた行列を 1 つずつ決めた並び
    let m = ["M_1=⟦1,1;0,1⟧", "M_2=⟦1,0;1,1⟧"];
    judged(&m, &[("@prod(j,1,2) M_(j)=M_1M_2", "@prod(j,1,2) M_(j)=M_2M_1")]);
    assert!(read(&m, "@sum(j,1,3) M_(j)").contains("M_3 を決めた行がありません"), "{}", read(&m, "@sum(j,1,3) M_(j)"));
    // 漸化式の行列。初めの行 M_0 の定義は、そのまま
    judged(&[A, "M_0=I_2", "M_(k+1)=AM_(k)"], &[("M_5=A^(5)", "M_5=A^(4)")]);
}

/// 右辺に行列の括弧が無くても、大きさや番号を書いた I・E・O があれば行列の定義
#[test]
fn definitions_without_brackets() {
    let q = ["J=E_21-E_12", "Q(a)=e^(aJ)"];
    judged(&q, &[("J^(2)=-I", "J^(2)=I"), ("Q(1)Q(2)=Q(3)", "Q(1)Q(2)=Q(2)")]);
    let s = Sets::new().def("A=I_2+kE_12").def("B=I_2+kE_21").slider("k", 2.0);
    assert!(s.read("[A,B]=k^(2)(E_11-E_22)").unwrap().contains("（真）"), "{:?}", s.read("[A,B]=k^(2)(E_11-E_22)"));
    // E_12 を数で決めてあれば、数の計算のまま
    let s = Sets::new().def("q=2E_12").slider("E_12", 3.0).slider("E12", 3.0);
    assert!(!format!("{:?}", s.read("q")).contains("行列"), "{:?}", s.read("q"));
}

/// 和・積・名前を付けた式の成分も、厳密値の欄に出る
#[test]
fn exact_values_of_sums_and_named_matrices() {
    let table = [
        (vec![A], "@sum(k,0,2) A^(k)", r"\begin{pmatrix}9 & 12\\18 & 27\end{pmatrix}"),
        // (A + I)(A + 2I) = A² + 3A + 2I
        (vec![A], "@prod(j,1,2)(A+jI)", r"\begin{pmatrix}12 & 16\\24 & 36\end{pmatrix}"),
        (vec![A, "S=@sum(k,0,1) A^(k)"], "S", r"\begin{pmatrix}2 & 2\\3 & 5\end{pmatrix}"),
        (vec![A, "C=[A,A^(T)]"], "C", r"\begin{pmatrix}-5 & -3\\-3 & 5\end{pmatrix}"),
        (vec![A, "c=A{ones}"], "c", r"\left(3,7\right)"),
        (vec!["a_1=(1,2)", "a_2=(3,4)"], "@sum(j,1,2) a_(j)", r"\left(4,6\right)"),
        (vec!["J=E_21-E_12"], "J", r"\begin{pmatrix}0 & -1\\1 & 0\end{pmatrix}"),
    ];
    for (defs, src, want) in table {
        assert_eq!(exact(&defs, src), want, "{src}");
    }
}

/// 今までの読みは、そのまま
#[test]
fn other_readings_are_kept() {
    // 点の並び・区間
    assert!(!read(&["P=(1,2)", "Q=(3,4)"], "[P,Q]").contains("交換子"));
    // 関数の合成と、くり返しの合成
    assert_eq!(value(&["f(x)=x+1", "g(x)=2x"], "(f∘g)(3)"), 7.0);
    // 論理の ⊕
    assert!(!read(&[], "p⊕q").contains("行列"));
    // 書いた 4 成分の点は、次元を案内する
    assert!(read(&[], "(1,2,3,4)").contains("次元"));
    // 数と行列の和は、誤りのまま
    assert!(read(&[A], "A+1").contains("スカラー"), "{}", read(&[A], "A+1"));
}
