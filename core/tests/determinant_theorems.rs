//! 文書 35 の DT2: 行列を動く文と、行列の書き方・有名な形。
//!
//! 文の答えは手計算で決めた表 `data/determinants.tsv`（番号・分野・行（LaTeX）・答え・理由）。`data/determinants.txt` は、その行を画面が計算エンジンの
//! 文に直したもの（同じ順。web の `latexDeterminants.test.ts` が、今の変換と同じかを見る）
#[path = "common/sets.rs"]
mod sets;

use graph_core::eval::Params;
use graph_core::exact::Outcome;
use graph_core::expand::{install, Defs};
use sets::Sets;

const A: &str = "A=⟦1,2;3,4⟧";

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

#[test]
fn every_statement_gets_the_right_answer() {
    sets::check_table(include_str!("data/determinants.tsv"), include_str!("data/determinants.txt"));
}

#[test]
fn counterexamples_are_shown_as_matrices() {
    let got = read(&[], "@forall(A∈ℝ^(2×2)) @det A≠0⇔A≠O");
    assert!(got.contains("反例: A = [[1, 0], [0, 0]]"), "{got}");
    let got = read(&[], "@exists(R∈ℝ^(2×2)) R^(2)=-I");
    assert!(got.contains("例: R = [[0, −1], [1, 0]]"), "{got}");
    // 式の計算で決まったときと、行列を入れて見つけたときの文は違う
    let got = read(&[], "@forall(A∈ℝ^(2×2)) @forall(B∈ℝ^(2×2)) @det(AB)=@det A @det B");
    assert!(got.contains("成分の文字 8 個の式の計算で決まった"), "{got}");
    let got = read(&[], "@forall(A∈ℝ^(3×2)) @forall(u∈[-∞,∞]×[-∞,∞]) Au=0");
    assert!(got.contains("反例: A = [[") && got.contains("、u = ("), "{got}");
}

#[test]
fn names_do_not_matter() {
    for (p, q) in [("A", "B"), ("X", "Y"), ("M", "N"), ("P", "S"), ("B", "A")] {
        let yes = read(&[], &format!("@forall({p}∈ℝ^(2×2)) @forall({q}∈ℝ^(2×2)) @det({p}{q})=@det {p} @det {q}"));
        assert!(yes.contains("（真）"), "{p}{q}: {yes}");
        let no = read(&[], &format!("@forall({p}∈ℝ^(2×2)) @forall({q}∈ℝ^(2×2)) {p}{q}={q}{p}"));
        assert!(no.contains("（偽）"), "{p}{q}: {no}");
    }
    // 同じ名前の定義・スライダーがあっても、量化の中では動く変数
    let got = with(&["A=⟦1,0;0,1⟧"]).slider("c", 2.0).read("@forall(A∈ℝ^(2×2)) @det(cA)=c^(2)@det A").unwrap();
    assert!(got.contains("（真）") && got.contains("c = 2 のとき"), "{got}");
}

#[test]
fn the_size_may_be_a_slider() {
    for (n, want) in [(1.0, "（真）"), (2.0, "（偽）"), (3.0, "（真）")] {
        let got = Sets::new().slider("n", n).read("@forall(A∈ℝ^(n×n)) @det(-A)=-@det A").unwrap();
        assert!(got.contains(want) && got.contains(&format!("n = {n} のとき")), "n = {n}: {got}");
    }
    assert!(Sets::new().slider("n", 2.5).error("@forall(A∈ℝ^(n×n)) @det A=1").contains("1 以上の整数"));
    assert!(Sets::new().slider("n", 7.0).error("@forall(A∈ℝ^(n×n)) @det A=1").contains("6×6"));
    // 大きさが決まっていなければ、どの大きさでもの文（前は「大きさ k を決めてください」の誤り）
    assert!(read(&[], "@forall(A∈ℝ^(k×k)) @det A=1").contains("反例（k = 2）"));
}

#[test]
fn what_cannot_be_read_or_decided_is_said_so() {
    // 大きさの合わない式は、真偽でなく誤り
    let e = Sets::new().error("@forall(A∈ℝ^(2×2)) @forall(B∈ℝ^(3×3)) AB=BA");
    assert!(e.contains("掛けられません"), "{e}");
    let e = Sets::new().error("@forall(A∈ℝ^(2×3)) @det A=0");
    assert!(e.contains("正方行列"), "{e}");
    // 決められない文は、真とも偽とも言わない
    for row in ["@forall(A∈ℝ^(2×2)) @det(e^(A)+I)=e^(@tr A)+1+@tr(e^(A))", "@forall(A∈ℝ^(2×2)) AA^(-1)=I"] {
        let got = read(&[], row);
        assert!(got.contains("決められません") && !got.contains("（真）") && !got.contains("（偽）"), "{row}: {got}");
    }
    assert!(read(&[], "@forall(A∈ℝ^(2×2)) @det(e^(A))=e^(@tr A)").contains("（真）"));
    // 逆行列の無い行列があるから決められない、と理由を言う
    assert!(read(&[], "@forall(A∈ℝ^(2×2)) AA^(-1)=I").contains("式の値が無い行列"));
    assert!(read(&[], "@forall(A∈ℝ^(2×2)) @det A≠0⇒AA^(-1)=I").contains("（真）"));
}

/// 自分の例で見つけた誤り: ベクトルを数のまま今までの判定に渡して、真の文に「偽」と答えていた
#[test]
fn vectors_stay_vectors() {
    for n in [2, 3] {
        let line = vec!["[-∞,∞]"; n].join("×");
        let row = |body: &str| read(&[], &format!("@forall(A∈ℝ^({n}×{n})) {}", body.replace('#', &line)));
        let got = row("@det A=0⇔@exists(v∈#) v≠0∧Av=0");
        assert!(got.contains("（真）"), "{n} 次: {got}");
        let got = row("@det A≠0⇔@exists(v∈#) v≠0∧Av=0");
        assert!(got.contains("（偽）"), "{n} 次: {got}");
        let got = row("@forall(v∈#) Av=0⇒v=0");
        assert!(got.contains("（偽）") && got.contains("A = [["), "{n} 次: {got}");
    }
}

#[test]
fn a_quantifier_without_a_range_is_a_matrix_only_when_it_must_be() {
    let got = read(&[], "@forall(A∈ℝ^(2×2)) @det A≠0⇔@exists(B) AB=I");
    assert!(got.contains("（真）") && got.contains("B は 2×2 の行列と読みました"), "{got}");
    // 数でなければ読めない C は、数
    let got = read(&[], "@forall(A∈ℝ^(2×2)) @exists(C) @det A=C");
    assert!(got.contains("（真）") && !got.contains("行列と読みました"), "{got}");
    // 実数と書いてあれば、行列にはしない（A = CI はいつもではない）
    let got = read(&[], "@forall(A∈ℝ^(2×2)) @exists(C∈ℝ) A=CI");
    assert!(got.contains("（偽）"), "{got}");
}

#[test]
fn words_for_matrices_have_exact_values() {
    let pairs = [
        ("{adj}(A)", r"\begin{pmatrix}4 & -2\\-3 & 1\end{pmatrix}"),
        ("{adj} A", r"\begin{pmatrix}4 & -2\\-3 & 1\end{pmatrix}"),
        ("A{adj}(A)", r"\begin{pmatrix}-2 & 0\\0 & -2\end{pmatrix}"),
        // 行列式が 0 でも、余因子行列はある
        ("{adj}(⟦1,2;2,4⟧)", r"\begin{pmatrix}4 & -2\\-2 & 1\end{pmatrix}"),
        ("{adj}(⟦2,0,1;1,3,-1;0,5,4⟧)", r"\begin{pmatrix}17 & 5 & -3\\-4 & 8 & 3\\5 & -10 & 6\end{pmatrix}"),
        ("{diag}(1,2)", r"\begin{pmatrix}1 & 0\\0 & 2\end{pmatrix}"),
        ("{diag}((1,2))", r"\begin{pmatrix}1 & 0\\0 & 2\end{pmatrix}"),
        ("{diag}(5,A)", r"\begin{pmatrix}5 & 0 & 0\\0 & 1 & 2\\0 & 3 & 4\end{pmatrix}"),
        ("I_2", r"\begin{pmatrix}1 & 0\\0 & 1\end{pmatrix}"),
        ("O_2", r"\begin{pmatrix}0 & 0\\0 & 0\end{pmatrix}"),
        ("O_(2,3)", r"\begin{pmatrix}0 & 0 & 0\\0 & 0 & 0\end{pmatrix}"),
        ("AI_2", r"\begin{pmatrix}1 & 2\\3 & 4\end{pmatrix}"),
        ("AI", r"\begin{pmatrix}1 & 2\\3 & 4\end{pmatrix}"),
        ("⟦A,(5,6);0,1⟧", r"\begin{pmatrix}1 & 2 & 5\\3 & 4 & 6\\0 & 0 & 1\end{pmatrix}"),
        ("⟦(1,3),(2,4)⟧", r"\begin{pmatrix}1 & 2\\3 & 4\end{pmatrix}"),
        ("@det((1,2),(3,4))", "-2"),
        ("@det((3,4),(1,2))", "2"),
        ("@det((2,1,0),(0,3,5),(1,-1,4))", "39"),
        ("@det ⟦A,I;O,A⟧", "4"),
        ("(1,2)(3,4)^(T)", r"\begin{pmatrix}3 & 4\\6 & 8\end{pmatrix}"),
        ("(1,2)^(T)(3,4)", "11"),
        ("e^(⟦0,1;0,0⟧)", r"\begin{pmatrix}1 & 1\\0 & 1\end{pmatrix}"),
        ("e^(⟦0,1,0;0,0,1;0,0,0⟧)", r"\begin{pmatrix}1 & 1 & \frac{1}{2}\\0 & 1 & 1\\0 & 0 & 1\end{pmatrix}"),
        ("@det(e^(A))", "e^{5}"),
    ];
    for (src, want) in pairs {
        assert_eq!(exact(&[A], src), want, "{src}");
    }
}

#[test]
fn own_names_come_first() {
    // I_2 を決めていれば、それ。I_2(x) は変形ベッセル関数のまま
    // 定義の表に入らない行（番号のついた名前の式）でも、黙って単位行列にしない
    // 座標の式に付けた名前なので、y = x² + 1 と同じ図
    let own = Sets::new().def("I_2=x^(2)");
    assert_eq!(own.shape("y=I_2+1").bits, Sets::new().shape("y=x^(2)+1").bits);
    let got = Sets::new().slider("I2", 7.0).read("y=x+I_2");
    assert!(got.is_ok_and(|k| k.starts_with("y = f(x")));
    assert!((value(&[], "I_2(1)") - 0.135_747_669_767_038_3).abs() < 1e-12);
    let got = Sets::new().slider("E2", 3.0).read("E_2");
    assert!(got.is_ok_and(|k| !k.contains("行列")));
}

#[test]
fn wrong_sizes_are_errors() {
    let e = |row: &str| Sets::new().def(A).error(row);
    assert!(e("@det((1,2,3),(4,5,6))").contains("正方行列"));
    assert!(e("⟦A,(1,2,3);0,1⟧").contains("ブロック行列の大きさが合いません"));
    assert!(e("{adj}((1,2))").contains("正方行列"));
    assert!(e("e^(⟦1,2,3;4,5,6⟧)").contains("正方行列"));
}

#[test]
fn the_exponential_of_a_matrix() {
    let near = |defs: &[&str], src: &str, want: f64| {
        let got = value(defs, src);
        assert!((got - want).abs() <= 1e-9 * want.abs().max(1.0), "{src}: {got}（正しくは {want}）");
    };
    // 90° の回転の行列の指数関数は、1 ラジアンの回転
    let j = "J=⟦0,-1;1,0⟧";
    near(&[j], "@tr(e^(J))", 2.0 * 1f64.cos());
    near(&[j], "@det(e^(3J))", 1.0);
    // 3 次（値の道だけ）: det = e^{tr}
    near(&["B=⟦1,2,0;0,1,3;1,0,1⟧"], "@det(e^(B))", 3f64.exp());
    near(&["B=⟦1,2,0;0,1,3;1,0,1⟧"], "@tr(e^(B)e^(-B))", 3.0);
    near(&["B=⟦-30,1;2,-40⟧"], "@det(e^(B))", (-70f64).exp());
    near(&[A], "@tr(exp(A))", 2.0 * 2.5f64.exp() * (33f64.sqrt() / 2.0).cosh());
}

#[test]
fn characteristic_equations_tell_the_unknown() {
    let roots = |m: &str, name: &str| read(&[&format!("A={m}")], &format!("@det(A-{name}I)=0"));
    assert_eq!(roots("⟦1,2;2,1⟧", "{lambda}"), "λ = 3、−1 のとき成り立つ");
    assert_eq!(roots("⟦0,-1;1,0⟧", "{lambda}"), "λ = i、−i のとき成り立つ");
    // 重なる根は 1 つ
    assert_eq!(roots("⟦2,1;0,2⟧", "{mu}"), "μ = 2 のとき成り立つ");
    assert_eq!(roots("⟦2,1,0;0,2,0;0,0,5⟧", "{mu}").matches('、').count(), 1);
    // 正確に書けない根は、数で
    let got = roots("⟦1,2;3,4⟧", "{lambda}");
    assert!(got.contains("√33"), "{got}");
    // スライダーがあれば、今までどおり、その値で成り立つか
    let row = "@det(A-{lambda}I)=0";
    let with = |v: f64| Sets::new().def("A=⟦1,2;2,1⟧").slider("lambda", v).read(row).unwrap();
    assert!(with(3.0).contains("（真）") && with(2.0).contains("（偽）"));
    // 座標なら、今までどおり線
    assert!(read(&["A=⟦1,2;2,1⟧"], "@det(xI-A)=0").contains("陰関数"));
}

#[test]
fn partial_derivatives_of_coordinates() {
    let polar = ["x(r,theta)=r cos theta", "y(r,theta)=r sin theta"];
    let jacobi = "@det ⟦@diff(r) x,@diff(theta) x;@diff(r) y,@diff(theta) y⟧";
    let at = |src: &str| polar.iter().fold(Sets::new(), |s, d| s.def(d)).slider("r", 2.0).slider("theta", 0.7).read(src).unwrap();
    assert!(at(&format!("{jacobi}=r")).contains("（真）"), "{}", at(&format!("{jacobi}=r")));
    assert!(at(&format!("{jacobi}=1")).contains("（偽）"));
    assert!(at("@det(@jacobianof((x,y),r,theta))=r").contains("（真）"));
    assert_eq!(value(&polar, "x(2,0)"), 2.0);
    assert!(at("x(r,theta)=r cos theta").contains("∂x/∂r"));
    // 球座標は r² sin θ
    let ball = ["x(r,theta,phi)=r sin theta cos phi", "y(r,theta,phi)=r sin theta sin phi", "z(r,theta,phi)=r cos theta"];
    let s = ball.iter().fold(Sets::new(), |s, d| s.def(d)).slider("r", 3.0).slider("theta", 1.1).slider("phi", 0.4);
    assert!(s.read("@det(@jacobianof((x,y,z),r,theta,phi))=r^(2)sin theta").unwrap().contains("（真）"));
    // 定義が無ければ、x は座標のまま
    assert!(Sets::new().read("y=x").unwrap().contains("曲線") || !Sets::new().read("y=x").unwrap().contains("決めた式"));
}

#[test]
fn famous_determinants() {
    for (src, want) in [
        // 三重対角 2, −1 は n + 1
        ("@det ⟦2,-1;-1,2⟧", "3"),
        ("@det ⟦2,-1,0,0;-1,2,-1,0;0,-1,2,-1;0,0,-1,2⟧", "5"),
        // ヒルベルト・パスカル・min(i, j)
        ("@det ⟦1,1/2,1/3;1/2,1/3,1/4;1/3,1/4,1/5⟧", r"\frac{1}{2160}"),
        ("@det ⟦1,1,1,1;1,2,3,4;1,3,6,10;1,4,10,20⟧", "1"),
        ("@det ⟦1,1,1,1;1,2,2,2;1,2,3,3;1,2,3,4⟧", "1"),
        // ヴァンデルモンド 1, 2, 3, 4
        ("@det ⟦1,1,1,1;1,2,4,8;1,3,9,27;1,4,16,64⟧", "12"),
        // コーシー 1/(x_i + y_j)、x = 1, 2, y = 3, 4
        ("@det ⟦1/4,1/5;1/5,1/6⟧", r"\frac{1}{600}"),
    ] {
        assert_eq!(exact(&[], src), want, "{src}");
    }
    // ロンスキー行列・3 点を通る円・2 点を通る直線（原点は載らない）
    assert_eq!(exact(&[], "@det ⟦e^(x),e^(2x);e^(x),2e^(2x)⟧"), "e^{3x}");
    let circle = "@det ⟦x^(2)+y^(2),x,y,1;1,1,0,1;1,0,1,1;1,-1,0,1⟧=0";
    let g = Sets::new().shape(circle);
    assert!((g.solid - std::f64::consts::TAU).abs() < 0.02, "周の長さ {}", g.solid);
    // 直線 x + y = 3
    let line = Sets::new().shape("@det ⟦x,y,1;1,2,1;3,0,1⟧=0");
    assert!(line.ends.iter().all(|p| (p[0] + p[1] - 3.0).abs() < 1e-3) && line.ends.len() == 2);
}
