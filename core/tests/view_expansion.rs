//! 行列と流れの展開（`core/src/views/expansion.rs`）のテスト。計算の芯のテストは `core/fieldnum/src/expansion.rs`。流すのは
//! `cd core && cargo nextest run --cargo-profile fasttest -E 'binary(view_expansion)' < /dev/null`
//!
//! 値は手計算。正しい主張と間違った主張を対で置く
#[path = "common/view.rs"]
mod view;

use graph_core::scene::Scene;
use view::{points, Sheet};

fn open(rows: &[&str], set: &[(&str, &str)]) -> Sheet {
    set.iter().fold(Sheet::new(rows).set("exp", true), |s, (k, v)| s.set(k, v))
}

fn drawn(rows: &[&str], set: &[(&str, &str)]) -> Scene {
    open(rows, set).scene(rows.len() - 1)
}

fn told(s: &Scene, words: &str) {
    assert!(s.notes.iter().any(|n| n.contains(words)), "「{words}」が無い: {:#?}", s.notes);
}

/// 最後の行の種類の文
fn kind(rows: &[&str]) -> String {
    Sheet::new(rows).kind(rows.len() - 1)
}

fn holds(rows: &[&str]) {
    let k = kind(rows);
    assert!(k.contains("成り立つ（真）") && !k.contains("（偽）"), "{rows:?}: {k}");
}

fn fails(rows: &[&str]) {
    let k = kind(rows);
    assert!(k.contains("成り立たない（偽）") && !k.contains("（真）"), "{rows:?}: {k}");
}

/// 文の中の行列・組 `[a, b; c, d]`・`(a, b)` の数（`after` の後ろの初めのもの）
fn numbers(s: &Scene, after: &str) -> Vec<f64> {
    let n = s.notes.iter().find(|n| n.contains(after)).unwrap_or_else(|| panic!("「{after}」が無い: {:#?}", s.notes));
    let rest = &n[n.find(after).unwrap() + after.len()..];
    let from = rest.find(['[', '(']).unwrap();
    let to = from + rest[from..].find([']', ')']).unwrap();
    rest[from + 1..to].split([',', ';']).map(|t| t.trim().trim_start_matches('\u{2007}').replace('−', "-").parse().unwrap_or_else(|_| panic!("数でない: {t} （{n}）"))).collect()
}

/// 文の `after` のすぐ後ろの数
fn number(s: &Scene, after: &str) -> f64 {
    let n = s.notes.iter().find(|n| n.contains(after)).unwrap_or_else(|| panic!("「{after}」が無い: {:#?}", s.notes));
    let rest = &n[n.find(after).unwrap() + after.len()..];
    let end = rest.find(|c: char| !(c.is_ascii_digit() || c == '.' || c == '−')).unwrap_or(rest.len());
    rest[..end].replace('−', "-").parse().unwrap_or_else(|_| panic!("数でない: {n}"))
}

fn near(a: &[f64], b: &[f64], tol: f64) {
    assert!(a.len() == b.len() && a.iter().zip(b).all(|(x, y)| (x - y).abs() <= tol), "{a:?}\n{b:?}");
}

const D: &str = "S= {diag} (1,1,4)";
const M: &str = "S= ⟦2,1,0;1,2,0;0,0,5⟧";

// ---------------------------------------------------------------------------
// 1. 対称行列の関数
// ---------------------------------------------------------------------------

/// S = diag(1,1,4): S³ = 6S² − 9S + 4I、S⁴ = 27S² − 50S + 24I
#[test]
fn powers_are_three_terms() {
    near(&numbers(&drawn(&[D, "S^( 3)"], &[]), "係数 (a₀, a₁, a₂) ≈ "), &[4.0, -9.0, 6.0], 1e-9);
    near(&numbers(&drawn(&[D, "S^( 4)"], &[]), "係数 (a₀, a₁, a₂) ≈ "), &[24.0, -50.0, 27.0], 1e-9);
    // [[2,1,0],[1,2,0],[0,0,5]]: 固有値 5, 3, 1、S³ = 9S² − 23S + 15I、S⁴ = 58S² − 192S + 135I
    near(&numbers(&drawn(&[M, "S^( 3)"], &[]), "係数 (a₀, a₁, a₂) ≈ "), &[15.0, -23.0, 9.0], 1e-9);
    near(&numbers(&drawn(&[M, "S^( 4)"], &[]), "係数 (a₀, a₁, a₂) ≈ "), &[135.0, -192.0, 58.0], 1e-9);
}

/// 式で書いた関数・指数関数・2 次の行列・文字の違う行列でも
#[test]
fn any_function_of_a_symmetric_matrix() {
    // F(X) = X³ − 2X: a₁ が 2 減る
    near(&numbers(&drawn(&[D, "F(X)=X^(3)-2X", "F(S)"], &[]), "係数 (a₀, a₁, a₂) ≈ "), &[4.0, -11.0, 6.0], 1e-9);
    // e^S（固有値 1, 1, 4）: p(1) = e、p′(1) = e、p(4) = e⁴ の 2 次式。p = e + e(x−1) + c(x−1)²、c = (e⁴ − 4e)/9
    let (e, c) = (1f64.exp(), (4f64.exp() - 4.0 * 1f64.exp()) / 9.0);
    near(&numbers(&drawn(&[D, "e^(S)"], &[]), "係数 (a₀, a₁, a₂) ≈ "), &[c, e - 2.0 * c, c], 1e-3);
    // 2 次: B = [[0,1],[1,0]]（固有値 ±1）、B⁵ = B
    near(&numbers(&drawn(&["B= ⟦0,1;1,0⟧", "B^( 5)"], &[]), "係数 (a₀, a₁) ≈ "), &[0.0, 1.0], 1e-9);
    // tr(S)I + S³
    near(&numbers(&drawn(&[D, " @tr (S)I+S^(3)"], &[]), "係数 (a₀, a₁, a₂) ≈ "), &[10.0, -9.0, 6.0], 1e-9);
}

/// 選ぶ欄: S³ = 4I − 9S + 6S²
#[test]
fn the_four_views_of_a_power() {
    let of = |show: &str, k: &str, words: &str| numbers(&drawn(&[D, "S^( 3)"], &[("exshow", show), ("exk", k)]), words);
    near(&of("whole", "1", "元の式 F(S) ≈ "), &[1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 64.0], 1e-9);
    near(&of("term", "1", "項 a₁S ≈ "), &[-9.0, 0.0, 0.0, 0.0, -9.0, 0.0, 0.0, 0.0, -36.0], 1e-9);
    near(&of("sum", "1", "S の項まで足した所 ≈ "), &[-5.0, 0.0, 0.0, 0.0, -5.0, 0.0, 0.0, 0.0, -32.0], 1e-9);
    near(&of("rest", "1", "S の項まで足した所の差 ≈ "), &[6.0, 0.0, 0.0, 0.0, 6.0, 0.0, 0.0, 0.0, 96.0], 1e-9);
    // 出る層と注の数は、どれを選んでも同じ（下の行が動かない）
    let shape = |show: &str, k: &str| {
        let s = drawn(&[D, "S^( 3)"], &[("exshow", show), ("exk", k)]);
        (s.lines.len(), s.arrows.len(), s.notes.len(), s.graphs.len())
    };
    for show in ["term", "sum", "rest"] {
        for k in ["0", "1", "2"] {
            assert_eq!(shape(show, k), shape("whole", "0"), "{show} {k}");
        }
    }
}

/// 固有値が重なると係数は 1 つに決まらない
#[test]
fn repeated_eigenvalues_leave_the_coefficients_open() {
    told(&drawn(&[D, "S^( 3)"], &[]), "係数は 1 通りに決まりません");
    told(&drawn(&[M, "S^( 3)"], &[]), "係数は 1 通りに決まります");
}

/// 向きを選ぶ関数・対称でない行列は、この形に書けない
#[test]
fn functions_that_choose_a_direction_are_refused() {
    let note = |rows: &[&str]| open(rows, &[]).over(rows.len() - 1).notes.join("／");
    let s = note(&["S= ⟦2,1;1,3⟧", "E= ⟦1,0;0,0⟧", "F(X)= ⟦1,0;0,0⟧X", "F(S)"]);
    assert!(s.contains("形に書けません"), "{s}");
    let s = note(&["S= ⟦1,1;0,3⟧", "S^( 3)"]);
    assert!(s.contains("対称行列"), "{s}");
}

/// 関数の行の中の tr(X)I・I も、入れた行列の大きさで読む: tr S = 6
#[test]
fn a_function_may_use_the_trace_and_the_unit() {
    holds(&[D, "F(X)= @tr (X)I+X^(2)", "F(S)=6I+S^(2)"]);
    fails(&[D, "F(X)= @tr (X)I+X^(2)", "F(S)=5I+S^(2)"]);
    holds(&[M, "G(X)=X^( 2)- @tr (X)X+3I", "G(S)=S^(2)-9S+3I"]);
}

// ---------------------------------------------------------------------------
// 直交するどの Q でも
// ---------------------------------------------------------------------------

const TURN: &str = "F(QSQ^(T))=QF(S)Q^(T)";

#[test]
fn turning_first_or_last_right() {
    holds(&["Q^(T)Q=I", "S^(T)=S", "F(X)=X^(3)-2X", TURN]);
    holds(&["QQ^(T)=I", D, "F(X)=X^( 2)", TURN]);
    holds(&["Q∈O(3)", "S= {diag} (1,2,4)", "F(X)= @tr (X)X^(2)+ @det (X)I", TURN]);
    holds(&["R∈{SO}(3)", "H= {diag} (1,2,4)", "G(X)=((X^(2))/(2))+3I", "G(RHR^(T))=RG(H)R^(T)"]);
    holds(&["S= {diag} (1,2,4)", "F(X)=X^( 2)", "@forall(Q∈O) (3) (F(QSQ^(T))=QF(S)Q^(T))"]);
    holds(&["Q^(T)Q=I", D, " @tr (QSQ^(T))= @tr (S)"]);
    holds(&["Q^(T)Q=I", D, " @det (QSQ^(T))= @det (S)"]);
    holds(&["Q^(T)Q=I", D, "e^(QSQ^(T))=Qe^(S)Q^(T)"]);
    holds(&["Q∈O(3)", D, "(QSQ^(T))^(T)=QSQ^(T)"]);
    holds(&["Q∈SO(3)", " @det Q=1"]);
    // 直交する行列が 2 つ・逆行列・ノルム
    holds(&["P^(T)P=I", "Q^(T)Q=I", "(PQ)^(T)(PQ)=I"]);
    holds(&["P^(T)P=I", "Q^(T)Q=I", "(PQ)^(-1)=Q^(T)P^(T)"]);
    holds(&["Q∈O(2)", "A= ⟦1,2;3,4⟧", " @norm(QAQ^(T)) = @norm(A) "]);
    holds(&["Q∈O(2)", "v=(1,2)", " @norm(Qv) = @norm(v) "]);
}

/// 決めるだけの行は、誤りにしない。決まった行列なら、今までどおり真偽
#[test]
fn rows_that_only_declare_a_matrix() {
    assert!(kind(&["Q^(T)Q=I"]).contains("直交する行列"));
    assert!(kind(&["R∈{SO}(3)"]).contains("行列式が 1"));
    assert!(kind(&["S^(T)=S"]).contains("対称な行列"));
    holds(&["Q= ⟦0,-1;1,0⟧", "Q^(T)Q=I"]);
    fails(&["Q= ⟦0,-1;1,1⟧", "Q^(T)Q=I"]);
    fails(&["S= ⟦0,-1;1,1⟧", "S^(T)=S"]);
}

#[test]
fn turning_first_or_last_wrong() {
    // 向きを選ぶ関数
    fails(&["Q^(T)Q=I", "S= {diag} (1,2,4)", "F(X)= ⟦1,0,0;0,0,0;0,0,0⟧X", TURN]);
    fails(&["Q∈O(2)", "S= {diag} (1,2)", "QSQ^(T)=S"]);
    fails(&["Q^(T)Q=I", "S= {diag} (1,2,4)", "F(X)=X^( 2)", "F(QSQ^(T))=QF(S)Q"]);
    fails(&["Q∈O(3)", " @det Q=1"]);
    // 関数の名前だけの等式は、方程式の図でなく真偽
    holds(&["p(x,y)=x^(2)y", "R(x,y)=(-y,x)", "F(x,y)=(2xy-y,x^(2)+x)", "F= @grad p+R"]);
    fails(&["p(x,y)=x^(2)y", "R(x,y)=(-y,x)", "F(x,y)=(2xy-y,x^(2)-x)", "F= @grad p+R"]);
    // 命令の値の等式（引数の名前を決めてあるとき）は、同じ名前の関数の定義でない
    holds(&["A= ⟦1,2;3,4⟧", " {perm} (A)=10"]);
    fails(&["A= ⟦1,2;3,4⟧", " {perm} (A)=11"]);
    holds(&["A= ⟦1,2;3,4⟧", " {perm} (A)=11", " {perm} (A)+1=11"]);
    holds(&["K=[(1,2,3),(1,2,4),(1,3,4),(2,3,4)]", " {hodge} (K)=0"]);
    fails(&["K=[(1,2,3),(1,2,4),(1,3,4),(2,3,4)]", " {hodge} (K)=1"]);
    // 次数 2 にも折り返し。行の頭の ∀（区切りのコンマつきも）
    fails(&["Q∈O(2)", " @det Q=1"]);
    fails(&[" @forall(R∈O) (2), @det R=1"]);
    holds(&[" @forall(R∈SO) (2), @det R=1"]);
    // 決めていない大文字は、どの行列でも
    holds(&["Q∈O(3)", " @tr (QAQ^(T))= @tr (A)"]);
    fails(&["Q∈O(3)", " @tr (QA)= @tr (A)"]);
    holds(&["Q^(T)Q=I", "(QAQ^(T))^(2)=QA^(2)Q^(T)"]);
    fails(&["Q^(T)Q=I", "QAQ^(T)=A"]);
    fails(&["P^(T)P=I", "Q^(T)Q=I", "PQ=QP"]);
    fails(&["P^(T)P=I", "Q^(T)Q=I", "(PQ)^(-1)=P^(T)Q^(T)"]);
    fails(&["Q^(T)Q=I", "S= {diag} (1,2)", "e^(QSQ^(T))=e^(S)"]);
    // 数の Q は、今までどおり
    fails(&[D, "F(X)=X^(3)-2X", "Q= ⟦1,1,0;0,1,0;0,0,1⟧", TURN]);
}

// ---------------------------------------------------------------------------
// 2. 指数の積
// ---------------------------------------------------------------------------

const A3: &str = "A= ⟦0,1,0;0,0,0;0,0,0⟧";
const B3: &str = "B= ⟦0,0,0;0,0,2;0,0,0⟧";
const A2: &str = "A= ⟦0,1;0,0⟧";
const B2: &str = "B= ⟦0,0;1,0⟧";

/// 文字 t のままの等式。係数 ½ は指数の中、積の差では 1
#[test]
fn exponent_claims() {
    holds(&[A3, B3, "e^(tA)e^(tB)=e^(t(A+B)+((t^(2))/(2))[A,B])"]);
    fails(&[A3, B3, "e^(tA)e^(tB)=e^(t(A+B)+t^(2)[A,B])"]);
    holds(&[A3, B3, "e^(tA)e^(tB)-e^(tB)e^(tA)=t^(2)[A,B]"]);
    fails(&[A3, B3, "e^(tA)e^(tB)-e^(tB)e^(tA)=((t^(2))/(2))[A,B]"]);
    // 交換すれば 1 次だけ
    holds(&["A= ⟦1,0;0,2⟧", "B= ⟦3,0;0,-1⟧", "e^(tA)e^(tB)=e^(t(A+B))"]);
    fails(&[A2, B2, "e^(tA)e^(tB)=e^(t(A+B))"]);
    fails(&[A2, B2, "e^(tA)e^(tB)=e^(t(A+B)+((t^(2))/(2))[A,B])"]);
    holds(&[A2, B2, "@lim(t,0) ((e^(tA)e^(tB)-e^(tB)e^(tA))/(t^(2)))=[A,B]"]);
}

/// 途中で終わる例・交換する例・終わらない例
#[test]
fn when_the_exponent_stops() {
    told(&drawn(&[A3, B3, "e^(tA)e^(tB)"], &[]), "2 次までで、ちょうど等しく");
    told(&drawn(&["A= ⟦1,0;0,2⟧", "B= ⟦3,0;0,-1⟧", "e^(tA)e^(tB)"], &[]), "1 次の項だけで、ちょうど等しく");
    let s = drawn(&[A2, B2, "e^(tA)e^(tB)"], &[]);
    told(&s, "近似です");
    told(&s, "収束します");
    // ‖X‖ + ‖Y‖ = 4 ≥ π では、この条件からは言えない
    let s = drawn(&[A2, B2, "e^(2A)e^(2B)"], &[]);
    told(&s, "言えません");
}

/// t = 1: Z₁ = A + B、Z₂ = ½[A,B] = diag(½, −½)、Z₃ = ([A,[A,B]] + [B,[B,A]])/12 = −(A+B)/6
#[test]
fn the_terms_of_the_exponent() {
    let of = |k: &str| numbers(&drawn(&[A2, B2, "e^(tA)e^(tB)"], &[("exshow", "term"), ("exk", k)]), " ≈ ");
    near(&of("1"), &[0.0, 1.0, 1.0, 0.0], 1e-9);
    near(&of("2"), &[0.5, 0.0, 0.0, -0.5], 1e-9);
    near(&of("3"), &[0.0, -1.0 / 6.0, -1.0 / 6.0, 0.0], 1e-4);
    // 直接足す形の 2 次は A²/2 + AB + B²/2 = AB = diag(1, 0)
    let direct = drawn(&[A2, B2, "e^(tA)e^(tB)"], &[("exshow", "term"), ("exk", "2"), ("exform", "direct")]);
    near(&numbers(&direct, " ≈ "), &[1.0, 0.0, 0.0, 0.0], 1e-9);
}

/// k 次までの差は、行列を半分にすると 2^{k+1} 分の 1 ほど
#[test]
fn the_rest_shrinks_order_by_order() {
    for k in 1..=4 {
        let s = drawn(&["A= ⟦0.3,1;-0.4,0.7⟧", "B= ⟦0.2,-0.5;0.9,0.1⟧", "e^(tA)e^(tB)"], &[("exk", &k.to_string())]);
        let g = &s.graphs[1];
        for y in g.series.iter().map(|s| &s.ys) {
            let slope = (y[1] / y[0]).log2() / (g.xs[1] / g.xs[0]).log2();
            assert!((slope - f64::from(k + 1)).abs() < 0.12, "k = {k}: {slope}（{y:?}）");
        }
    }
}

/// 動かした点: p = (1, 1)、e^{½A}e^{½B}p = (1 + ½·1.5, 1.5) = (1.75, 1.5)、逆の順は (1.5, 1.75)
#[test]
fn a_point_moved_in_both_orders() {
    let s = drawn(&[A2, B2, "p=(1,1)", "e^(((1)/(2))A)e^(((1)/(2))B)p"], &[("exshow", "whole")]);
    let end = |name: &str| *points(s.lines.iter().find(|l| l.name.contains(name)).unwrap()).last().unwrap();
    near(&end("元の式")[..2], &[1.75, 1.5], 1e-12);
    near(&end("順番を逆")[..2], &[1.5, 1.75], 1e-12);
}

/// スライダー t の値を使う（t = 0.5）: Z₂ = ⅛ diag(1, −1)
#[test]
fn a_slider_named_t_keeps_its_value() {
    let s = open(&[A2, B2, "e^(tA)e^(tB)"], &[("exshow", "term"), ("exk", "2")]).param("t", 0.5).scene(2);
    near(&numbers(&s, " ≈ "), &[0.125, 0.0, 0.0, -0.125], 1e-9);
}

/// ⚙ を入れない行も、1 つの A の流れとは言わない
#[test]
fn a_product_is_not_one_flow() {
    let k = kind(&[A2, B2, "e^(tA)e^(tB)"]);
    assert!(k.contains("指数の積") && !k.contains("x' = Ax"), "{k}");
    assert!(kind(&[A2, "e^(tA)"]).contains("x' = Ax"));
}

// ---------------------------------------------------------------------------
// 3. 順序つきの指数
// ---------------------------------------------------------------------------

/// A(t) = [[0,1],[t,0]]: U(1) は積の積分と同じ
#[test]
fn a_matrix_equation_is_solved() {
    let want = [1.1723, 1.0853, 0.5340, 1.3474];
    for row in ["U'=A(t)U", "U'=A(t)U,U(0)=I", "@diff(t) U =A(t)U", "(@prodint(s,0,t)(I+A(s) {dstep} ))"] {
        let s = Sheet::new(&["A(s)= ⟦0,1;s,0⟧", row]).scene(1);
        near(&numbers(&s, "値 ≈ "), &want, 1e-4);
    }
    // 名前を変えて、定数の行列: V(1) = e^{A} = [[1,1],[0,1]]
    near(&numbers(&Sheet::new(&["M= ⟦0,1;0,0⟧", "V'=MV"]).scene(1), "値 ≈ "), &[1.0, 1.0, 0.0, 1.0], 1e-9);
    let e = Sheet::new(&["A(s)= ⟦0,1;s,0⟧", "U'=A(t)U,U(0)=2I"]).error(1);
    assert!(e.contains("始めの条件"), "{e}");
}

/// U(t) は、ほかの行の式で使える。始めの時刻も。数の方程式 N′ = rN は今までどおり
#[test]
fn the_solution_is_a_function_of_time() {
    // M = [[0,1],[0,0]]: V(t) = I + tM
    holds(&["M= ⟦0,1;0,0⟧", "V'=MV", "V(3)= ⟦1,3;0,1⟧"]);
    fails(&["M= ⟦0,1;0,0⟧", "V'=MV", "V(3)= ⟦1,2;0,1⟧"]);
    holds(&["M= ⟦0,1;0,0⟧", "V'=MV,V(1)=I", "V(3)= ⟦1,2;0,1⟧"]);
    holds(&["M= ⟦0,1;0,0⟧", "V'=-2MV", "V(3)= ⟦1,-6;0,1⟧"]);
    // スライダー t があれば、その時刻
    let s = Sheet::new(&["M= ⟦0,1;0,0⟧", "V'=MV"]).param("t", 2.5).scene(1);
    near(&numbers(&s, "値 ≈ "), &[1.0, 2.5, 0.0, 1.0], 1e-9);
    let s = Sheet::new(&["M= ⟦0,1;0,0⟧", "V'=MV"]).param("t", 0.0).scene(1);
    near(&numbers(&s, "値 ≈ "), &[1.0, 0.0, 0.0, 1.0], 1e-6);
    // 式で書けない解でも、方程式の規則で決まること
    let a = ["A(s)= ⟦0,1;s,0⟧", "U'=A(t)U"];
    holds(&[a[0], a[1], " @det U(2)=1"]);
    fails(&[a[0], a[1], " @det U(2)=2"]);
    holds(&[a[0], a[1], " @diff(t) U(t)=A(t)U(t)"]);
    fails(&[a[0], a[1], "U(2)=U(1)U(1)"]);
    holds(&["M= ⟦0,1;-1,0⟧", "U'=MU", "U(2)=U(1)U(1)"]);
    let look = Sheet::new(&["N'=rN,N(0)=5"]).param("r", 0.5).kind(0);
    assert!(look.contains("系") || look.contains("微分方程式"), "{look}");
}

/// Ω₁(1) = [[0,1],[½,0]]、Ω₂(1) = ½∬[A(s),A(r)] = −diag(1,−1)/12
#[test]
fn the_terms_of_the_ordered_exponent() {
    let of = |k: &str| numbers(&drawn(&["A(s)= ⟦0,1;s,0⟧", "U'=A(t)U"], &[("exshow", "term"), ("exk", k)]), " ≈ ");
    near(&of("1"), &[0.0, 1.0, 0.5, 0.0], 1e-9);
    near(&of("2"), &[-1.0 / 12.0, 0.0, 0.0, 1.0 / 12.0], 1e-4);
}

/// Aᵀ = −A: 中身で足す方は回転のまま、直接足す方はずれる。交換する A(s) では 1 次だけで等しい
#[test]
fn rotations_stay_rotations_inside_the_exponent() {
    let s = drawn(&["A(s)= ⟦0,-1,0;1,0,-s;0,s,0⟧", "U'=A(t)U"], &[]);
    told(&s, "どの次数でも回転行列のまま");
    let v = numbers(&s, "中身を 2 次まで足した e^( ) ≈ ");
    for i in 0..3 {
        for j in 0..3 {
            let d: f64 = (0..3).map(|k| v[k * 3 + i] * v[k * 3 + j]).sum();
            assert!((d - f64::from(u8::from(i == j))).abs() < 5e-4, "{v:?}");
        }
    }
    told(&drawn(&["A(s)= ⟦0,-s;s,0⟧", "U'=A(t)U"], &[]), "1 次の項だけで、ちょうど等しく");
    told(&drawn(&["A(s)= ⟦0,1;s,0⟧", "U'=A(t)U"], &[]), "回転行列とは限りません");
}

/// 区切って別の行列を掛けると、指数の積と同じ項: 0 ≤ s < 1 で B、1 ≤ s ≤ 2 で A
#[test]
fn a_switched_equation_is_the_product() {
    let a = "C(s)= ⟦0, @cases(0,s<1;1,s>=1); @cases(1,s<1;0,s>=1),0⟧";
    for k in ["1", "2", "3"] {
        let set = [("exshow", "term"), ("exk", k)];
        let one = numbers(&drawn(&[a, "(@prodint(s,0,2)(I+C(s) {dstep} ))"], &set), " ≈ ");
        let two = numbers(&drawn(&[A2, B2, "e^(A)e^(B)"], &set), " ≈ ");
        near(&one, &two, 2e-4);
    }
}

// ---------------------------------------------------------------------------
// 4. 木
// ---------------------------------------------------------------------------

/// y′ = y²、y(0) = 1: 係数は全部 1 なので、h = ½ で 1 + ½ + ¼ + ⅛ + 1/16
#[test]
fn trees_add_up_to_the_taylor_polynomial() {
    let of = |k: &str| number(&drawn(&["y'=y^(2),y(0)=1"], &[("exk", k)]), "h = 0.5 で ");
    assert!((of("1") - 1.5).abs() < 1e-9);
    assert!((of("2") - 1.75).abs() < 1e-9);
    assert!((of("4") - 1.875).abs() < 1e-9);
    assert!((of("8") - 1.9375).abs() < 1e-4);
    // 3 次の木 f''(f,f): h³·F/(σγ) = ⅛·2/(2·3) = 1/24
    let one = number(&drawn(&["y'=y^(2),y(0)=1"], &[("exshow", "term"), ("exk", "3")]), "h = 0.5 で ");
    assert!((one - 1.0 / 24.0).abs() < 1e-4);
    let s = drawn(&["y'=y^(2),y(0)=1"], &[("exk", "3")]);
    told(&s, "σ = 2");
    told(&s, "γ = 3");
    told(&s, "3 次の木は 2 本で、今はそのうち 1 本");
    assert_eq!(s.knobs.len(), 8);
    told(&s, "y′′ = 2y³");
}

/// 右辺に x のある式・連立・決めていない名前の連立
#[test]
fn trees_of_other_equations() {
    // y′ = x + y、y(0) = 1: y″ = 1 + y′ = 2、y‴ = 2。h = ½ で 1 + ½ + ¼ + 1/24
    let s = drawn(&["y'=x+y,y(0)=1"], &[("exk", "4")]);
    assert!((number(&s, "h = 0.5 で ") - (1.75 + 1.0 / 24.0)).abs() < 1e-4);
    // x′ = y、y′ = −x、(1, 0) から: cos・−sin の 4 次まで
    let s = drawn(&["x'=y,y'=-x,x(0)=1,y(0)=0"], &[("exk", "8")]);
    near(&numbers(&s, "h = 0.5 で "), &[1.0 - 0.125 + 1.0 / 384.0, -(0.5 - 1.0 / 48.0)], 1e-4);
    let s = drawn(&["P'=PR,R'=-R,P(0)=1,R(0)=1"], &[("exk", "2")]);
    // P″ = P′R + PR′ = 1 − 1 = 0、R″ = 1
    near(&numbers(&s, "h = 0.5 で "), &[1.5, 0.625], 1e-4);
}

/// |y| は y = 0 で微分できないので、級数にしない。y = 1 からなら書ける
#[test]
fn a_corner_has_no_series() {
    let s = open(&["y'= abs(y),y(0)=0"], &[]).over(0);
    told(&s, "滑らかでない");
    let s = open(&["y'= sqrt(y),y(0)=0"], &[]).over(0);
    told(&s, "始めの点");
    assert!((number(&drawn(&["y'= abs(y),y(0)=1"], &[("exk", "2")]), "h = 0.5 で ") - 1.625).abs() < 1e-9);
}

#[test]
fn derivatives_of_an_undecided_function_right() {
    let f = "y'=f(y)";
    for row in ["y''=f'f", "y''=f'(y)f(y)", "y'''=f''(f,f)+f'f'f", "y'''=f''(y)f(y)^(2)+f'(y)^(2)f(y)", "@diff(x,2) y =f'(y)f(y)", "y'''=f'f'f+f''(f,f)"] {
        holds(&[f, row]);
    }
    holds(&[f, "y^((4))=f'''(f,f,f)+3f''(f,f'f)+f'f''(f,f)+f'f'f'f"]);
    // y′ を右に書いても・約分しない並びでも
    for row in ["y''=f'(y)y'", "y''=ff'", "y'''=f''f^(2)+f'y''"] {
        holds(&[f, row]);
    }
    // 名前を変えて
    holds(&["y'= phi (y)", "y''= phi '(y) phi (y)"]);
    holds(&["u'=g(u)", "u'''=g''(g,g)+g'g'g"]);
}

#[test]
fn derivatives_of_an_undecided_function_wrong() {
    let f = "y'=f(y)";
    for row in ["y''=0", "y''=f'(y)", "y''=y'", "y''=f'f'f", "y''=2f'(y)f(y)", "y'''=f''(f,f)+2f'f'f", "y'''=f''(y)f(y)^(2)", "y'''=f''(f,f)-f'f'f", "y^((4))=f'''(f,f,f)+f''(f,f'f)+f'f''(f,f)+f'f'f'f"] {
        fails(&[f, row]);
    }
    // 数なら同じ、ベクトルなら違う: 3f''(f,f'f) + f'f''(f,f) を 4f''(f,f'f) に
    let k = kind(&[f, "y^((4))=f'''(f,f,f)+4f''(f,f'f)+f'f'f'f"]);
    assert!(k.contains("数 1 つなら成り立つ（真）") && k.contains("ベクトルなら成り立たない（偽）"), "{k}");
}

/// y′ = y² の行があるとき、y″ = 2y³ は今までの図のまま、その解で成り立つかの注が付く
#[test]
fn a_second_equation_is_checked_on_the_first() {
    let note = |rows: &[&str]| Sheet::new(rows).over(rows.len() - 1).notes.join("／");
    let yes = note(&["y'=y^(2)", "y''=2y^(3)"]);
    assert!(yes.contains("成り立ちます（真）"), "{yes}");
    let no = note(&["y'=y^(2)", "y'''=5y^(4)"]);
    assert!(no.contains("成り立ちません（偽）"), "{no}");
    assert!(note(&["y'=y^(2)", "y'''=6y^(2)y'"]).contains("（真）"));
    assert!(note(&["y'=y^(2)", "y'''=6yy'"]).contains("（偽）"));
    assert!(note(&["y'=e^(y)", "y''=e^(2y)"]).contains("e^(2y)"));
    assert!(note(&["y'= sin y", "y'''= sin y cos ^(2)y- sin ^(3)y"]).contains("（真）"));
    assert!(kind(&["y'=y^(2)", "y''=2y^(3)"]).contains("常微分方程式"));
}

/// 表の次数: 中点 2・3 次の表 3・4 段の表 4・√3 の入った 2 段の表 4・和が 1 でない表 0
#[test]
fn the_order_of_a_table() {
    let order = |a: &str, b: &str| kind(&[a, b, " {rkorder} (A,b)"]);
    assert!(order("A= ⟦0,0;((1)/(2)),0⟧", "b=(0,1)").ends_with("次数は 2"));
    assert!(order("A= ⟦0,0,0;((1)/(2)),0,0;-1,2,0⟧", "b=(((1)/(6)),((2)/(3)),((1)/(6)))").ends_with("次数は 3"));
    assert!(order("A= ⟦0,0,0,0;((1)/(2)),0,0,0;0,((1)/(2)),0,0;0,0,1,0⟧", "b=(((1)/(6)),((1)/(3)),((1)/(3)),((1)/(6)))").ends_with("次数は 4"));
    assert!(order("A= ⟦((1)/(4)),((1)/(4))-((sqrt(3))/(6));((1)/(4))+((sqrt(3))/(6)),((1)/(4))⟧", "b=(((1)/(2)),((1)/(2)))").ends_with("次数は 4"));
    assert!(order("A= ⟦0,0;1,0⟧", "b=(((1)/(2)),((1)/(3)))").ends_with("次数は 0"));
    // 値として
    let two = ["A= ⟦0,0;((1)/(2)),0⟧", "b=(0,1)"];
    holds(&[two[0], two[1], " {rkorder} (A,b)=2"]);
    fails(&[two[0], two[1], " {rkorder} (A,b)=3"]);
    // 定義の和で書いても同じ: Σ b_i c_i = 1/2・Σ b_i c_i² = 1/4 ≠ 1/3
    let rows = ["A= ⟦0,0;((1)/(2)),0⟧", "b=(0,1)"];
    holds(&[rows[0], rows[1], " @sum(i,1,2) @sum(j,1,2) b_(i)A_(i,j)=((1)/(2))"]);
    fails(&[rows[0], rows[1], " @sum(i,1,2) b_(i)( @sum(j,1,2) A_(i,j))^(2)=((1)/(3))"]);
}

// ---------------------------------------------------------------------------
// 5. 流れ
// ---------------------------------------------------------------------------

const F: &str = "F(x,y)=(2+ cos x+ sin y, cos x-1)";

/// ∇(sin x) + (sin y, cos x) + (2, −1)。長さの 2 乗の積分は 2π² + 4π² + 20π² = 26π²
#[test]
fn a_flow_splits_in_three() {
    let s = drawn(&[F], &[]);
    near(&numbers(&s, "一定の流れ h ≈ "), &[2.0, -1.0], 1e-9);
    let pi2 = std::f64::consts::PI.powi(2);
    for v in [2.0 * pi2, 4.0 * pi2, 20.0 * pi2, 26.0 * pi2] {
        told(&s, &format!("{v:.4}"));
    }
    // 渦の無い部分の矢印は横だけ、一定の流れの矢印は全部同じ向き
    let arrows = |k: &str| {
        let s = drawn(&[F], &[("exshow", "term"), ("exk", k)]);
        let half = s.arrows.len() / 2;
        s.arrows[half..].iter().map(|a| [a.to[0] - a.from[0], a.to[1] - a.from[1]]).collect::<Vec<_>>()
    };
    assert!(arrows("1").iter().all(|v| v[1].abs() < 1e-12) && arrows("1").iter().any(|v| v[0].abs() > 0.05));
    let still = arrows("3");
    assert!(still.iter().all(|v| (v[0] - still[0][0]).abs() < 1e-12 && (v[1] / v[0] + 0.5).abs() < 1e-9));
}

/// 名前の無い組・空間の流れ
#[test]
fn other_flows() {
    near(&numbers(&drawn(&["(3+ sin (x+y), cos (2y))"], &[]), "一定の流れ h ≈ "), &[3.0, 0.0], 1e-9);
    // (sin y, cos z + cos y, 1 + sin x): 発散は −sin y だけ
    let s = drawn(&["F(x,y,z)=( sin y, cos z+ cos y,1+ sin x)"], &[]);
    near(&numbers(&s, "一定の流れ h ≈ "), &[0.0, 0.0, 1.0], 1e-9);
}

/// つながらない流れは断り、縁の条件を書けば分ける
#[test]
fn a_flow_with_an_edge_needs_a_condition() {
    let row = "F(x,y)=(x,y)";
    let s = open(&[row], &[]).over(0);
    told(&s, "縁の条件");
    // (x, y) = ∇(x²+y²)/2: 縁に沿う条件では、全部が ∇p
    let s = drawn(&[row], &[("exedge", "tangent"), ("exshow", "rest"), ("exk", "1")]);
    told(&s, "R·n = 0");
    let longest = |s: &graph_core::scene::Scene, from: usize| s.arrows[from..].iter().map(|a| (a.to[0] - a.from[0]).hypot(a.to[1] - a.from[1])).fold(0.0, f64::max);
    let half = s.arrows.len() / 2;
    assert!(longest(&s, half) < 0.1 * longest(&s, 0), "残りは小さい");
}

/// 三角形の網: つながった正方形では 2 次元、縁のある正方形では 0 次元が残る
#[test]
fn a_mesh_leaves_one_dimension_for_each_hole() {
    let s = drawn(&[F], &[("exmesh", "true")]);
    told(&s, "頂点 36・辺 108・三角形 72");
    told(&s, "= 2 次元");
    // 端をまたぐ辺も、正方形の中に描く
    let tau = std::f64::consts::TAU;
    assert!(s.lines.iter().flat_map(points).filter(|p| p[0].is_finite()).all(|p| p[..2].iter().all(|v| (-1e-9..=tau + 1e-9).contains(v))));
    told(&drawn(&["F(x,y)=(x,y)"], &[("exmesh", "true"), ("exedge", "tangent")]), "= 0 次元");
}

const BALL: &str = "K=[(1,2,3),(1,3,4),(1,4,2),(2,4,3)]";
const RING: &str = "K=[(1,2,4),(2,5,4),(2,3,5),(3,6,5),(3,1,6),(1,4,6)]";

/// 球面 0・円環 1・トーラス（頂点 7 つ）2。接続行列の階数で書いても同じ
#[test]
fn listed_meshes() {
    let torus: Vec<String> = (0..7).flat_map(|k| [[k, (k + 1) % 7, (k + 3) % 7], [k, (k + 3) % 7, (k + 2) % 7]]).map(|t| format!("({},{},{})", t[0] + 1, t[1] + 1, t[2] + 1)).collect();
    let torus = format!("K=[{}]", torus.join(","));
    for (mesh, left, edges) in [(BALL, 0, 6), (RING, 1, 12), (torus.as_str(), 2, 21)] {
        assert!(kind(&[mesh, " {hodge} (K)"]).ends_with(&format!("= {left}")), "{mesh}");
        let rest = |v: i32| format!("{edges}- @rank ( {{incidence}} (K,1))- @rank ( {{incidence}} (K,2))={v}");
        holds(&[mesh, &rest(left)]);
        fails(&[mesh, &rest(left + 1)]);
        holds(&[mesh, &format!(" {{hodge}} (K)={left}")]);
    }
    holds(&[BALL, "D= {incidence} (K,1)", "M= {incidence} (K,2)", "DM=0"]);
}

/// 関数の名前だけの等式
#[test]
fn flows_are_compared_by_name() {
    let parts = ["G(x,y)=( cos x,0)", "R(x,y)=( sin y, cos x)", "H(x,y)=(2,-1)", F];
    holds(&[parts[0], parts[1], parts[2], parts[3], "F=G+R+H"]);
    holds(&["p(x,y)= sin x", parts[1], F, "F= @grad p+R+(2,-1)"]);
    fails(&[parts[0], parts[1], "H(x,y)=(2,1)", parts[3], "F=G+R+H"]);
    fails(&[parts[0], parts[1], F, "F=G+R"]);
    holds(&[parts[0], parts[1], parts[2], F, "F-H=G+R"]);
}

/// 名前だけの式に引数を補うのは、名前の和・差だけ。微分の添字・ヤコビ行列・微分形式・固有多項式は、今までの読みのまま
#[test]
fn other_rows_keep_their_reading() {
    let f = "f(x,y)=x^(2)y";
    holds(&[f, "f_(x)(1,2)=4"]);
    fails(&[f, "f_(x)(1,2)=5"]);
    holds(&[f, "df=2xy dx+x^(2) dy"]);
    fails(&[f, "df=x^(2) dx+2xy dy"]);
    holds(&[f, "d(df)=0"]);
    kind(&[f, "z=f_(yx)"]); // 読めなければ kind が止まる
    let map = "F(x,y)=(x^(2)-y^(2),2xy)";
    holds(&[map, "@det J_(F)(1,2)=20"]);
    fails(&[map, "@det J_(F)(1,2)=21"]);
    // p(A) の中の I は、det の中では行列のまま
    let a = "A=⟦1,2;3,4⟧";
    holds(&[a, "p(t)= @det (tI-A)", "p(A)=O"]);
    fails(&[a, "B=⟦1,1;0,1⟧", "p(t)= @det (tI-A)", "p(B)=O"]);
}

/// 時刻を書いた $U'(t)=A(t)U(t)$・$\frac{d}{dt}U(t)=A(t)U(t)$ も、同じ微分方程式。U を決めてあれば、確かめる等式
#[test]
fn a_matrix_equation_may_write_its_time() {
    let want = [1.1723, 1.0853, 0.5340, 1.3474];
    for row in ["U'(t)=A(t)U(t)", "@diff(t) U(t)=A(t)U(t)", "U'(t)=A(t)U(t),U(0)=I"] {
        let s = Sheet::new(&["A(s)= ⟦0,1;s,0⟧", row]).scene(1);
        near(&numbers(&s, "値 ≈ "), &want, 1e-4);
    }
    let turn = "A= ⟦0,-1;1,0⟧";
    holds(&[turn, "U'(t)=AU(t)", "U(pi)=-I"]);
    fails(&[turn, "U'(t)=AU(t)", "U(pi)=I"]);
    holds(&[turn, "U(t)=e^(tA)", "U'(t)=AU(t)"]);
    fails(&[turn, "U(t)=e^(tA)", "U'(t)=2AU(t)"]);
}
