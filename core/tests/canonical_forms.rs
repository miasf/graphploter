//! 固有値・最小多項式・標準形・行列の関数（文書 37 の LN4）。
//!
//! 答えは手計算。基底の違う正しい答えを落とさないよう、変換の行列は $AP=PJ$・$UMV=D$ を掛けて比べる（[`product`]）。
//! 真の文と偽の文を同じ数だけ置く。

#[path = "common/view.rs"]
mod view;

use graph_core::eval::Params;
use graph_core::exact::matrix::{mul_m, EMat};
use graph_core::exact::term::Term;
use graph_core::exact::{evaluate, Outcome, Report};
use graph_core::expand::{install, Defs};
use view::Sheet;

/// 行の答え（前の行は定義）
fn report(rows: &[&str]) -> Report {
    let params = Params::new();
    let _d = install(Defs::parse(&rows.join("\n"), &params));
    evaluate(rows[rows.len() - 1], &params)
}

fn latex(rows: &[&str]) -> String {
    let r = report(rows);
    match r.outcome {
        Outcome::Found(_) => r.latex,
        other => panic!("{rows:?}: {other:?}"),
    }
}

/// 答えの行列の並び
fn matrices(rows: &[&str]) -> Vec<EMat> {
    match report(rows).outcome {
        Outcome::Found(Term::List(v)) => v.iter().map(|t| EMat::of_term(t).expect("行列")).collect(),
        other => panic!("{rows:?}: {other:?}"),
    }
}

fn ints(rows: usize, a: &[i64]) -> EMat {
    EMat { rows, cols: a.len() / rows, a: a.iter().map(|x| Term::int(*x)).collect() }
}

/// エンジンの書き方
fn written(m: &EMat) -> String {
    let cell = |t: &Term| t.as_rat().expect("数").to_string();
    format!("⟦{}⟧", (0..m.rows).map(|i| (0..m.cols).map(|j| cell(m.at(i, j))).collect::<Vec<_>>().join(",")).collect::<Vec<_>>().join(";"))
}

fn product(ms: &[&EMat]) -> EMat {
    ms[1..].iter().fold(ms[0].clone(), |p, m| mul_m(&p, m).expect("積"))
}

fn kind(rows: &[&str]) -> String {
    Sheet::new(rows).kind(rows.len() - 1)
}

/// 行の真偽（種類の文から）
fn truth(rows: &[&str]) -> bool {
    let k = kind(rows);
    match (k.contains("（真）"), k.contains("（偽）")) {
        (true, false) => true,
        (false, true) => false,
        _ => panic!("{rows:?} の真偽が分からない: {k}"),
    }
}

const PLAIN: &str = "A=⟦2,0,0;0,2,0;0,0,3⟧";
const BLOCK: &str = "A=⟦2,1,0;0,2,0;0,0,3⟧";

#[test]
fn characteristic_and_minimal_polynomials() {
    // 固有多項式は同じ、最小多項式は違う
    for a in [PLAIN, BLOCK] {
        assert!(latex(&[a, "{charpoly} (A)"]).starts_with(r"\chi_{A}(t)=t^{3}-7t^{2}+16t-12="), "{a}");
    }
    assert!(latex(&[PLAIN, "{minpoly} (A)"]).starts_with(r"m_{A}(t)=t^{2}-5t+6="));
    assert!(latex(&[BLOCK, "{minpoly} (A)"]).starts_with(r"m_{A}(t)=t^{3}-7t^{2}+16t-12="));
    // ベクトルごと: (1,0,0) は固有ベクトル、(0,1,0) は 2 次、(0,1,1) は 3 次
    for (v, want) in [("(1,0,0)", "=t-2"), ("(0,1,0)", "=t^{2}-4t+4="), ("(0,1,1)", "=t^{3}-7t^{2}+16t-12=")] {
        let l = latex(&[BLOCK, &format!("{{minpoly}} (A,{v})")]);
        assert!(l.starts_with(r"m_{A,\mathbf v}(t)") && l.contains(want), "{v}: {l}");
    }
    // 逆行列を A の多項式で: A² − 5A − 2I = O なら A⁻¹ = (A − 5I)/2
    let notes = report(&["B=⟦1,2;3,4⟧", "{charpoly} (B)"]).notes.join("");
    assert!(notes.contains(r"B^{2}-5B-2I=O") && notes.contains(r"B^{-1}=\frac{1}{2}B-\frac{5}{2}I"), "{notes}");
    assert!(report(&["{charpoly} (⟦1,2;2,4⟧)"]).notes.join("").contains("に逆行列は無い"));
    // 文字の成分: t² − (a + d)t + (ad − bc)
    let l = latex(&["{charpoly} (⟦a,b;c,d⟧)"]);
    assert!(l.contains("t^{2}") && l.contains("ad") && l.contains("bc"), "{l}");
}

#[test]
fn matrix_put_into_a_polynomial() {
    let a = "A=⟦1,2;3,4⟧";
    let other = "B=⟦1,1;0,1⟧";
    let p = "p(t)= @det (tI-A)";
    // 名前・大きさ・向き（det(A − tI)）を変えて、真と偽を同じ数だけ
    for (rows, want) in [
        (vec![a, p, "p(A)=O"], true),
        (vec![a, other, p, "p(B)=O"], false),
        (vec![a, "g(s)= @det (A-sI)", "g(A)=O"], true),
        (vec![a, "g(s)= @det (A-sI)+1", "g(A)=O"], false),
        (vec!["A=⟦1,1;0,2⟧", "q(t)=t^2-3t+2", "q(A)=O"], true),
        (vec!["A=⟦1,1;0,2⟧", "q(t)=t^2-3t+1", "q(A)=O"], false),
        (vec!["A=⟦1,1;0,2⟧", "q(t)=(t-1)(t-2)", "q(A)=O"], true),
        (vec!["A=⟦1,1;0,2⟧", "q(t)=(t-1)(t+2)", "q(A)=O"], false),
        (vec!["C=⟦0,1,0;0,0,1;1,0,0⟧", "h(t)=t^3-1", "h(C)=O"], true),
        (vec!["C=⟦0,1,0;0,0,1;1,0,0⟧", "h(t)=t^2-1", "h(C)=O"], false),
        (vec![a, "{chi_A} (A)=O"], true),
        (vec![a, other, "{chi_A} (B)=O"], false),
        (vec![PLAIN, "m_(A)(A)=O"], true),
        (vec![PLAIN, "B=⟦2,1,0;0,2,0;0,0,3⟧", "m_(A)(B)=O"], false),
    ] {
        assert_eq!(truth(&rows), want, "{rows:?}");
    }
    // 字の置き換えなら det(AI − A) = 0 だが、多項式に入れた値は行列。B を入れると B² − 5B − 2I = (−6, −3; 0, −6)
    assert_eq!(latex(&[a, other, p, "p(B)"]), r"\begin{pmatrix}-6 & -3\\0 & -6\end{pmatrix}");
    assert_eq!(latex(&[a, "{chi_A} (3)"]), "-8");
    assert_eq!(latex(&[PLAIN, "m_(A)(5)"]), "6");
    assert_eq!(latex(&[BLOCK, "m_(A)(5)"]), "18");
    // 行列を引数に取る関数（det・tr）は、多項式と読まない
    assert_eq!(latex(&[a, "D(M)= @det (M)", "D(A)"]), "-2");
    assert_eq!(latex(&[a, "T(M)= @tr (M)+1", "T(A)"]), "6");
    // 同じ名前を自分で決めれば、そちら
    assert_eq!(latex(&[a, "{chi_A} (t)=t+1", "{chi_A} (3)"]), "4");
}

#[test]
fn polynomials_over_finite_fields() {
    let b = "B=⟦0,-1;1,0⟧";
    // t² + 1 は 𝔽₅ で (t−2)(t−3)、𝔽₂ で (t−1)²、𝔽₇ で分かれない
    assert_eq!(latex(&[b, "{charpoly} (B, {vec_F}_5)"]), r"\chi_{B}(t)=t^{2}+1=\left(t-2\right)\left(t-3\right)\quad\left(\mathbb{F}_{5}\right)");
    assert_eq!(latex(&[b, "{charpoly} (B, {vec_F}_7)"]), r"\chi_{B}(t)=t^{2}+1\quad\left(\mathbb{F}_{7}\right)");
    assert!(latex(&[b, "@diagonalize (B, {vec_F}_5)"]).contains("AP=PJ"));
    for (field, why) in [("{vec_F}_7", "1 次式に分かれない"), ("{vec_F}_2", "重複度は 2、固有ベクトルは 1 本"), ("ℝ", "1 次式に分かれない"), ("ℚ", "1 次式に分かれない")] {
        assert!(latex(&[b, &format!("@diagonalize (B,{field})")]).contains(why), "{field}");
    }
    assert!(latex(&[b, "@diagonalize (B,ℂ)"]).contains("P^{-1}AP=D"));
    // √2 は ℝ にあるが ℚ に無い。𝔽₇ では 3² = 2
    let c = "C=⟦0,2;1,0⟧";
    assert!(latex(&[c, "@diagonalize (C,ℝ)"]).contains("P^{-1}AP=D"));
    assert!(latex(&[c, "@diagonalize (C,ℚ)"]).contains("できません"));
    assert!(latex(&[c, "@eig (C, {vec_F}_7)"]).contains(r"\lambda=3") && latex(&[c, "@eig (C, {vec_F}_7)"]).contains(r"\lambda=4"));
    // 素数でない・分母が割り切れる
    for (row, why) in [("{minpoly} (B, {vec_F}_6)", "素数ではない"), ("{minpoly} (⟦1/5,0;0,1⟧, {vec_F}_5)", "割り切れる")] {
        assert!(matches!(report(&[b, row]).outcome, Outcome::NotFound(s) if s.contains(why)), "{row}");
    }
}

#[test]
fn rational_smith_and_hermite_forms_multiply_back() {
    let a = ints(3, &[2, 0, 0, 0, 2, 0, 0, 0, 3]);
    let [p, c] = &matrices(&[&format!("{{rcf}} ({})", written(&a))])[..] else { panic!() };
    assert_eq!(product(&[&a, p]), product(&[p, c]));
    assert!(latex(&[PLAIN, "{rcf} (A)"]).contains(r"\text{不変因子 }t-2,\ t^{2}-5t+6"));
    assert!(latex(&[BLOCK, "{rcf} (A)"]).contains(r"\text{不変因子 }t^{3}-7t^{2}+16t-12"));
    // 小行列式の最大公約数 2, 12, 144 から 2, 6, 12。対角 (4, 6) は 2, 12
    for (m, d) in [(ints(3, &[2, 4, 4, -6, 6, 12, 10, -4, -16]), vec![2, 6, 12]), (ints(2, &[4, 0, 0, 6]), vec![2, 12]), (ints(2, &[1, 2, 3, 4, 5, 6]), vec![1, 3]), (ints(3, &[1, 2, 2, 4, 3, 6]), vec![1, 0])] {
        let [u, v, s] = &matrices(&[&format!("{{smith}} ({})", written(&m))])[..] else { panic!() };
        assert_eq!(&product(&[u, &m, v]), s);
        assert_eq!((0..d.len()).map(|k| s.at(k, k).clone()).collect::<Vec<_>>(), d.iter().map(|x| Term::int(*x)).collect::<Vec<_>>());
    }
    // 括弧の無い書き方も同じ
    assert_eq!(latex(&["{smith} ⟦4,0;0,6⟧"]), latex(&["{smith} (⟦4,0;0,6⟧)"]));
    // 多項式の成分: x − 1 と x + 1 は互いに素なので 1, x² − 1
    assert!(report(&["{smith} (⟦x-1,0;0,x+1⟧)"]).notes.join("").contains(r"1,\ x^{2}-1"));
    assert!(report(&["{smith} (⟦x-1,0;0,x^2-1⟧)"]).notes.join("").contains(r"x-1,\ x^{2}-1"));
    let m = ints(3, &[2, 3, 6, 4, 4, 4, 7, 1, 0]);
    let [u, h] = &matrices(&[&format!("{{hermite}} ({})", written(&m))])[..] else { panic!() };
    assert_eq!(&product(&[u, &m]), h);
    assert!(h.at(1, 0).is_zero() && h.at(2, 0).is_zero() && h.at(2, 1).is_zero());
    // 分数の行列は断る
    assert!(matches!(report(&["{smith} (⟦1/2,0;0,1⟧)"]).outcome, Outcome::NotFound(s) if s.contains("整数の行列")));
}

#[test]
fn jordan_forms_up_to_eight_after_a_change_of_basis() {
    // 細胞 2: 3 + 2、3: 2 + 1 を、整数の行列（行列式 1）で取り替えた 8 次
    let mut j = vec![0i64; 64];
    for (k, l) in [2, 2, 2, 2, 2, 3, 3, 3].iter().enumerate() {
        j[9 * k] = *l;
    }
    for k in [0, 1, 3, 5] {
        j[9 * k + 1] = 1;
    }
    let j = ints(8, &j);
    let p = ints(8, &(0..64).map(|k| if k / 8 == k % 8 { 1 } else if k / 8 > k % 8 { ((k * 5) % 3) as i64 - 1 } else { 0 }).collect::<Vec<_>>());
    let inv = graph_core::exact::matrix::inverse(&p).expect("正則");
    let a = product(&[&p, &j, &inv]);
    let row = format!("A={}", written(&a));
    let [q, found] = &matrices(&[&row, "@jordan (A)"])[..] else { panic!() };
    assert_eq!(product(&[&a, q]), product(&[q, found]));
    assert_eq!(found, &j);
    let s = Sheet::new(&[&row, "{jordanblocks} (A)"]).scene(1);
    assert!(s.notes.join("").contains("λ = 2: 3 + 2、λ = 3: 2 + 1"), "{:?}", s.notes);
    // j = 1, 2, 3 の核の次元: 2 は 2, 4, 5、3 は 2, 3, 3
    let f = s.frames.expect("コマ");
    assert_eq!(f.times, [1.0, 2.0, 3.0]);
    for (k, want) in ["λ = 2: 2、λ = 3: 2", "λ = 2: 4、λ = 3: 3", "λ = 2: 5、λ = 3: 3"].iter().enumerate() {
        assert!(f.texts[k].contains(want), "{}", f.texts[k]);
    }
    // 小数で決められない成分からは、細胞を言わない
    assert!(Sheet::new(&["{jordanblocks} (⟦sqrt(2),1;0,sqrt(2)⟧)"]).read(0).is_err());
}

#[test]
fn simultaneous_diagonalization_and_pencils() {
    let (a, b) = (ints(3, &[1, 0, 0, 0, 1, 0, 0, 0, 2]), ints(3, &[0, 1, 0, 1, 0, 0, 0, 0, 5]));
    let [p, x, y] = &matrices(&[&format!("{{simdiag}} ({},{})", written(&a), written(&b))])[..] else { panic!() };
    assert_eq!(product(&[&a, p]), product(&[p, x]));
    assert_eq!(product(&[&b, p]), product(&[p, y]));
    for (row, why) in [("{simdiag} (⟦2,1;1,2⟧,⟦1,0;0,2⟧)", r"AB\ne BA"), ("{simdiag} (⟦1,1;0,1⟧,⟦1,0;0,1⟧)", "が対角化できない")] {
        assert!(latex(&[row]).contains(why), "{row}");
    }
    // Ax = λBx: det(λB − A) = 2λ² − 6λ + 3。B が正則でなければ ∞ も
    let l = latex(&["@eig (⟦2,1;1,2⟧,⟦1,0;0,2⟧)"]);
    assert!(l.contains(r"=2\lambda^{2}-6\lambda+3") && l.contains(r"\lambda=\frac{3-\sqrt{3}}{2}"), "{l}");
    let l = latex(&["@eig (⟦2,1;1,2⟧,⟦1,0;0,0⟧)"]);
    assert!(l.contains(r"\lambda=\frac{3}{2}") && l.contains(r"\lambda=\infty"), "{l}");
    assert!(latex(&["@eig (⟦1,0;0,0⟧,⟦1,0;0,0⟧)"]).contains("どの"));
}

#[test]
fn exponentials_of_ta() {
    let value = |a: &str, row: &str| latex(&[a, row]);
    // 回転・重なった固有値・べき零・双曲線
    assert_eq!(value("A=⟦0,-1;1,0⟧", "e^(tA)"), r"\begin{pmatrix}\cos t & -\sin t\\\sin t & \cos t\end{pmatrix}");
    assert_eq!(value("A=⟦0,1,0;0,0,1;0,0,0⟧", "e^(tA)"), r"\begin{pmatrix}1 & t & \frac{t^{2}}{2}\\0 & 1 & t\\0 & 0 & 1\end{pmatrix}");
    assert_eq!(value("A=⟦0,1,0;0,0,1;0,0,0⟧", "exp (tA)"), value("A=⟦0,1,0;0,0,1;0,0,0⟧", "e^(tA)"));
    // 画面の値: ベクトルに掛けて曲線にする。t = 0.7 での値を、手計算の式と比べる
    let at = |rows: &[&str], t: f64| -> Vec<f64> {
        let params = Params::from_iter([("t".to_string(), num_complex::Complex64::new(t, 0.0))]);
        let _d = install(Defs::parse(&rows.join("\n"), &params));
        let e = graph_core::parser::parse_with(rows[rows.len() - 1], &graph_core::expand::names()).expect("読める");
        let (_, _, items) = graph_core::expand::matrix_value(&e, &params).expect("展開").expect("行列");
        graph_core::expand::numbers(&items, &params).expect("数")
    };
    let close = |a: &[f64], b: &[f64]| assert!(a.len() == b.len() && a.iter().zip(b).all(|(x, y)| (x - y).abs() < 1e-11 * (1.0 + y.abs())), "{a:?} と {b:?}");
    let t = 0.7f64;
    // 固有値 2 が重なる A = 2I + N（N = (1,1;−1,−1)）: e^{2t}(I + tN)
    let e = (2.0 * t).exp();
    close(&at(&["A=⟦3,1;-1,1⟧", "e^(tA)"], t), &[e * (1.0 + t), e * t, -e * t, e * (1.0 - t)]);
    // 1 ± 2i: e^t(cos 2t, …)
    let (c, s, e) = ((2.0 * t).cos(), (2.0 * t).sin(), t.exp());
    close(&at(&["A=⟦1,-2;2,1⟧", "e^(tA)"], t), &[e * c, -e * s, e * s, e * c]);
    close(&at(&["A=⟦1,-2;2,1⟧", "e^(-2tA)"], t), &{
        let (c, s, e) = ((4.0 * t).cos(), (4.0 * t).sin(), (-2.0 * t).exp());
        [e * c, e * s, -e * s, e * c]
    });
    close(&at(&["A=⟦0,-1;1,0⟧", "cos (tA)"], t), &[t.cosh(), 0.0, 0.0, t.cosh()]);
    close(&at(&["A=⟦0,-1;1,0⟧", "sin (tA)"], t), &[0.0, -t.sinh(), t.sinh(), 0.0]);
    // 根号で表せない固有値（3 次の既約）でも、群の性質 e^{tA}e^{−tA} = I と、半分の 2 乗
    let a = "A=⟦1,2,3;4,5,6;7,8,10⟧";
    close(&at(&[a, "e^(tA/9) e^(-tA/9)"], t), &[1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0]);
    let (whole, half) = (at(&[a, "e^(tA/9)"], t), at(&[a, "(e^(tA/18))^2"], t));
    assert!(whole.iter().zip(&half).all(|(x, y)| (x - y).abs() < 1e-9 * y.abs().max(1.0)));
    // 文字の入った 2 次（w = bc の符号で cosh・cos・1）
    for (b, want) in [(1.0f64, [t.cosh(), t.sinh(), t.sinh(), t.cosh()]), (-1.0, [t.cos(), -t.sin(), t.sin(), t.cos()]), (0.0, [1.0, 0.0, t, 1.0])] {
        close(&at(&[&format!("e^(⟦0,{b} t;t,0⟧)")], t), &want);
    }
}

#[test]
fn square_roots_logarithms_and_powers() {
    // X² = A・e^X = A を、行の等式で
    for (rows, want) in [
        (["A=⟦2,1;1,2⟧", "(sqrt(A))^2=A"], true),
        (["A=⟦2,1;1,2⟧", "(sqrt(A))^2=2A"], false),
        (["A=⟦1,5;0,1⟧", "A^(1/2) A^(1/2)=A"], true),
        (["A=⟦1,5;0,1⟧", "A^(1/2)=A"], false),
    ] {
        assert_eq!(truth(&rows), want, "{rows:?}");
    }
    assert_eq!(latex(&["A=⟦1,5;0,1⟧", "A^(1/2)"]), r"\begin{pmatrix}1 & \frac{5}{2}\\0 & 1\end{pmatrix}");
    assert_eq!(latex(&["A=⟦1,5;0,1⟧", "ln (A)"]), r"\begin{pmatrix}0 & 5\\0 & 0\end{pmatrix}");
    assert_eq!(latex(&["A=⟦0,-1;1,0⟧", "ln (A)"]), r"\begin{pmatrix}0 & -\frac{\pi}{2}\\\frac{\pi}{2} & 0\end{pmatrix}");
    // 負の固有値の主値は実数にならない。無いときは「無い」
    let r = report(&["A=⟦-1,0;0,-4⟧", "sqrt(A)"]);
    assert_eq!(r.latex, r"\begin{pmatrix}i & 0\\0 & 2i\end{pmatrix}");
    assert!(r.notes.join("").contains("主値"));
    for (rows, why) in [
        (["A=⟦0,1;0,0⟧", "sqrt(A)"], "となる行列 X はありません"),
        // 細胞 2 + 1 の 0 は、平方根 X はあるが A の関数ではない
        (["A=⟦0,1,0;0,0,0;0,0,0⟧", "sqrt(A)"], "X² = A となる X はあるが"),
        (["A=⟦1,2;2,4⟧", "ln (A)"], "e^X はいつも正則"),
    ] {
        assert!(matches!(report(&rows).outcome, Outcome::NotExist(s) if s.contains(why)), "{rows:?}");
    }
    // 0 の固有値が半単純なら √0 = 0: (1,1;1,1)/√2
    assert_eq!(latex(&["A=⟦1,1;1,1⟧", "sqrt(A)"]), latex(&["1/sqrt(2) ⟦1,1;1,1⟧"]));
    // A^k: 答えは中でくり返しの積と比べてある。0 の固有値の細胞があれば k ≥ m
    assert!(latex(&["{matpow} (⟦0,1,0;0,0,1;0,0,2⟧)"]).contains(r"k\ge 2"));
    assert!(!latex(&["{matpow} (⟦1,1;0,1⟧)"]).contains(r"\ge"));
    assert!(latex(&["{matpow} (⟦1,1;0,1⟧)"]).contains(r"\begin{pmatrix}1 & k\\0 & 1\end{pmatrix}"));
    assert!(report(&["F=⟦1,1;1,0⟧", "{matpow} (F)"]).notes.join("").contains("F^{k+2}=F^{k+1}+F^{k}"));
}

#[test]
fn series_and_discs() {
    // ρ < 1・= 1・> 1。大きい非対角の成分があっても、収束はスペクトル半径で決まる
    for (a, want) in [("⟦0.5,20;0,0.5⟧", "収束して"), ("⟦0,-1;1,0⟧", "発散"), ("⟦1,2;3,4⟧", "発散"), ("⟦0,1;0,0⟧", "収束して"), ("⟦1/2,1/2;1/2,1/2⟧", "発散")] {
        assert!(kind(&[&format!("{{neumann}} ({a})")]).contains(want), "{a}");
    }
    // (I − A)⁻¹
    assert!(latex(&["{neumann} (⟦0,1;0,0⟧)"]).ends_with(r"\begin{pmatrix}1 & 1\\0 & 1\end{pmatrix}"));
    assert!(matches!(report(&["{neumann} (⟦2,0;0,0⟧)"]).outcome, Outcome::NotExist(_)));
    let s = Sheet::new(&["{gershgorin} (⟦5,1,0;1,0,1;0,1,-4⟧)"]).scene(0);
    assert!(s.notes.iter().any(|n| n.contains("離れた 2 つの塊") || n.contains("離れた 3 つの塊")), "{:?}", s.notes);
    let f = s.frames.as_ref().expect("コマ");
    // 初めのコマは対角の成分、終わりは固有値（和はどちらもトレース 1）
    let eigen = f.tracks.iter().find(|t| matches!(t.target, graph_core::scene::Target::Points(_))).expect("固有値の点");
    for k in 0..f.times.len() {
        let x: f64 = (0..3).map(|i| eigen.data[k * 9 + 3 * i]).sum();
        assert!((x - 1.0).abs() < 1e-9, "{k} コマ目の和 {x}");
    }
    assert_eq!([eigen.data[0], eigen.data[3], eigen.data[6]], [5.0, 0.0, -4.0]);
    // 中心をつかむと、対角の成分に書く
    assert_eq!(s.handles.len(), 3);
}

#[test]
fn products_in_either_order() {
    // AB（2 次）と BA（3 次）の固有多項式は、t の 1 個ぶんだけ違う
    let (a, b) = ("A=⟦1,2,0;0,1,1⟧", "B=⟦1,0;1,1;2,0⟧");
    let (ab, ba) = (latex(&[a, b, "{charpoly} (A B)"]), latex(&[a, b, "{charpoly} (B A)"]));
    // AB = (3, 2; 3, 1): t² − 4t − 3
    assert!(ab.contains("t^{2}-4t-3") && ba.contains("t^{3}-4t^{2}-3t"), "{ab} / {ba}");
}

#[test]
fn schur_forms_in_decimals() {
    let l = latex(&["{schur} (⟦1,2;3,4⟧)"]);
    assert!(l.contains(r"\approx") && l.contains("5.3723") && l.contains("-0.3723"), "{l}");
    // 実の形では、共役な固有値が 2 × 2 のかたまりで残る
    let r = report(&["{realschur} (⟦0,1,0;0,0,1;1,0,0⟧)"]);
    assert!(r.notes.join("").contains(r"2\times2") && r.latex.contains("-0.866"), "{}", r.latex);
    assert!(!report(&["{realschur} (⟦2,1;1,2⟧)"]).notes.join("").contains(r"2\times2"));
}

#[test]
fn pictures_follow_the_numbers() {
    // e^{tA} だけの行は、面積が e^{t tr A} 倍になる
    let s = Sheet::new(&["A=⟦1,-2;2,-1⟧", "e^(tA)"]).scene(1);
    let f = s.frames.expect("コマ");
    assert!(f.texts.iter().all(|t| t.contains("面積は 1 倍")), "{}", f.texts[9]);
    // t がスライダーなら、今までの列ベクトルの図
    assert!(Sheet::new(&["A=⟦1,-2;2,-1⟧", "e^(tA)"]).param("t", 1.0).kind(1).contains("列ベクトル"));
    // x' = Ax は、座標で書いた連立と同じ
    let vector = Sheet::new(&["A=⟦0,1;-1,0⟧", "x'=A x"]).kind(1);
    let plain = Sheet::new(&["A=⟦0,1;-1,0⟧", "⟦x';y'⟧=A ⟦x;y⟧"]).kind(1);
    assert!(vector.starts_with(plain.split('（').next().unwrap()), "{vector} / {plain}");
    assert_eq!(Sheet::new(&["A=⟦0,1;-1,0⟧", "{vec_x} '=A {vec_x}"]).kind(1), vector);
    // v, Av, A²v の関係: A²v = 5Av + 2v（(1,2;3,4)）
    let s = Sheet::new(&["{minpoly} (⟦1,2;3,4⟧,(1,0))"]).scene(0);
    assert!(s.notes.iter().any(|n| n == "A²v = 2v + 5Av"), "{:?}", s.notes);
    assert_eq!(s.arrows.len(), 3);
    assert_eq!(s.handles.len(), 1);
    // 格子の図の基底は M の列の格子に入り、面積は |det M| = 6
    let s = Sheet::new(&["{smith} (⟦2,1;0,3⟧)"]).scene(0);
    let ends: Vec<[f64; 3]> = s.arrows.iter().filter(|a| a.role == graph_core::scene::Role::Result).map(|a| a.to).collect();
    assert_eq!((ends[0][0] * ends[1][1] - ends[0][1] * ends[1][0]).abs(), 6.0);
    assert!(ends.iter().all(|v| v[1] % 3.0 == 0.0 && (v[0] - v[1] / 3.0) % 2.0 == 0.0), "{ends:?}");
    // 格子: 対角 (2, 3) の指数は 6
    assert!(kind(&["{smith} (⟦2,1;0,3⟧)"]).contains("6 分の 1"));
    assert!(kind(&["{hermite} (⟦2,3;4,5⟧)"]).contains("(2, 0), (0, 1)"));
    // 固有多項式のグラフの丸は、実数の固有値の数
    let s = Sheet::new(&["{charpoly} (⟦2,1;1,2⟧)"]).scene(0);
    assert_eq!(s.points[0].points, [1.0, 0.0, 0.0, 3.0, 0.0, 0.0]);
    assert!(Sheet::new(&["{charpoly} (⟦0,-1;1,0⟧)"]).scene(0).points.is_empty());
}
