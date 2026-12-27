//! 微分の種類（文書 41 の CG2）。答えは手計算。文は `latexToText`・`latexToSetText` の出力の形。
//!
//! 短い書き方と、教科書の定義のまま書いた行の対（文書 41 の D8）は [`pair`]・[`truths`] で、演算ごとに置く。

#[path = "common/sets.rs"]
mod sets;

use graph_core::exact_eval;
use sets::Sets;

/// 定義の行 `defs`（` ; ` 区切り）を入れた図
fn with(defs: &str) -> Sets {
    defs.split(" ; ").filter(|d| !d.is_empty()).fold(Sets::new(), |s, d| s.def(d))
}

fn exact(defs: &str, row: &str) -> graph_core::ExactResult {
    exact_eval(row, &defs.replace(" ; ", "\n"), "", &[], "", 0.0)
}

/// 右下の式
#[track_caller]
fn latex(defs: &str, row: &str, want: &str) {
    let r = exact(defs, row);
    assert_eq!((r.status(), r.latex().as_str()), (1, want), "{defs} ; {row}: {}", r.reason());
}

/// 厳密値が `want` で、描く道でも読める
#[track_caller]
fn value(defs: &str, row: &str, want: &str) {
    latex(defs, row, want);
    with(defs).read(row).unwrap_or_else(|e| panic!("{defs} ; {row}: {e}"));
}

/// 値が無く、理由に `why` がある
#[track_caller]
fn missing(defs: &str, row: &str, why: &str) {
    let r = exact(defs, row);
    assert!(r.status() == 3 && r.reason().contains(why), "{defs} ; {row}: {} {} {}", r.status(), r.latex(), r.reason());
}

/// 短い書き方と定義の行が、同じ厳密値
#[track_caller]
fn pair(defs: &str, short: &str, long: &str) {
    let (a, b) = (exact(defs, short), exact(defs, long));
    assert_eq!((a.status(), a.latex()), (b.status(), b.latex()), "{defs} ; {short} / {long}: {} / {}", a.reason(), b.reason());
    assert_eq!(a.status(), 1, "{defs} ; {short}: {}", a.reason());
}

#[track_caller]
fn answer(defs: &str, row: &str) -> &'static str {
    match with(defs).read(row) {
        Ok(k) if k.starts_with("成り立つ（真）") => "真",
        Ok(k) if k.starts_with("成り立たない（偽）") => "偽",
        Ok(k) if k.contains("決められません") => "?",
        other => panic!("{defs} ; {row}: 文の答えでない: {other:?}"),
    }
}

#[track_caller]
fn truths(defs: &str, yes: &[&str], no: &[&str]) {
    for (rows, want) in [(yes, "真"), (no, "偽")] {
        for row in rows {
            assert_eq!(answer(defs, row), want, "{defs} ; {row}: {:?}", with(defs).read(row));
        }
    }
}

#[track_caller]
fn says(defs: &str, row: &str, want: &[&str]) {
    let k = with(defs).read(row).unwrap_or_else(|e| panic!("{defs} ; {row}: {e}"));
    for w in want {
        assert!(k.contains(w), "{defs} ; {row}: 「{w}」が無い: {k}");
    }
}

#[track_caller]
fn refuses(defs: &str, row: &str, why: &str) {
    let e = with(defs).read(row).expect_err(&format!("{defs} ; {row}"));
    assert!(e.contains(why), "{defs} ; {row}: {e}");
}

// ---------------------------------------------------------------- 1 片側・ディニ・対称・無限の傾き

const TENT: &str = "f(x)=max(2x,-x)";
const WAVE: &str = "f(x)=@cases(x sin(1/x), x≠0; 0)";

#[test]
fn one_sided_derivatives_follow_the_definition() {
    for (defs, a, left, right) in [
        (TENT, "0", "-1", "2"),
        ("f(x)=abs(x)", "0", "-1", "1"),
        ("f(x)=abs(x-3)+x", "3", "0", "2"),
        ("f(x)=min(x,x^(2))", "1", "2", "1"),
        ("f(x)=x^(2)", "3", "6", "6"),
        ("f(x)=@cases(x^(2), x<1; 2x-1)", "1", "2", "2"),
        ("f(x)=@cases(x^(3), x<=2; 5x-2)", "2", "12", "5"),
    ] {
        value(defs, &format!("D_(+)f({a})"), right);
        value(defs, &format!("D_(-)f({a})"), left);
        value(defs, &format!("f_(+)'({a})"), right);
        pair(defs, &format!("D_(+)f({a})"), &format!("@lim(h,0,1) ((f({a}+h)-f({a}))/(h))"));
        pair(defs, &format!("D_(-)f({a})"), &format!("@lim(h,0,-1) ((f({a}+h)-f({a}))/(h))"));
    }
    // 名前を変える・式の中で使う
    value("g(t)=abs(t)", "3D_(+)g(0)-D_(-)g(0)", "4");
    // 左右の値が違う等式
    truths(TENT, &["D_(+)f(0)=2", "D_(-)f(0)=-1", "D_(+)f(1)=D_(-)f(1)"], &["D_(+)f(0)=1", "D_(-)f(0)=2", "D_(+)f(0)=D_(-)f(0)"]);
}

#[test]
fn the_limit_of_the_derivative_is_not_the_one_sided_derivative() {
    // x² sin(1/x): 右からの微分係数は 0 だが、f′ の右からの極限は振動して無い
    let f = "f(x)=@cases(x^(2) sin(1/x), x≠0; 0)";
    value(f, "D_(+)f(0)", "0");
    missing(f, "f'(0+0)", "振動");
    // 跳びのある関数: f′ の極限は 3 だが、左からの差の商は +∞ へ
    let g = "f(x)=@cases(x^(2), x<1; 3x-1)";
    value(g, "f'(1+0)", "3");
    value(g, "f'(1-0)", "2");
    missing(g, "D_(-)f(1)", "+∞");
    pair("f(x)=x^(3)", "f'(2+0)", "@lim(x,2,1) f'(x)");
}

#[test]
fn dini_derivatives_are_the_upper_limits() {
    value(WAVE, "D^(+)f(0)", "1");
    value(WAVE, "D^(-)f(0)", "1");
    value("f(x)=@cases(x (3+2sin(1/x)), x≠0; 0)", "D^(+)f(0)", "5");
    value(TENT, "D^(+)f(0)", "2");
    pair(WAVE, "D^(+)f(0)", "@limsup(h,0,1) ((f(0+h)-f(0))/(h))");
    // 振動して片側の微分係数が無いときは、上と下の値を言う
    missing(WAVE, "D_(+)f(0)", "上極限は $1$、下極限は $-1$");
}

#[test]
fn the_symmetric_derivative_can_exist_at_a_corner() {
    value("f(x)=abs(x)", "D_(sym)f(0)", "0");
    value(TENT, "D_(sym)f(0)", r"\frac{1}{2}");
    value("f(x)=x^(3)", "D_({sym})f(2)", "12");
    pair(TENT, "D_(sym)f(0)", "@lim(h,0) ((f(0+h)-f(0-h))/(2h))");
}

#[test]
fn vertical_tangents_answer_infinity() {
    latex("f(x)=cbrt(x)", "f'(0)", r"+\infty");
    latex("f(x)=-cbrt(x-2)", "f'(2)", r"-\infty");
    latex("f(x)=sqrt(x)", "f'(0)", r"+\infty");
    says("f(x)=cbrt(x)", "f'(0)", &["+∞", "接線が縦"]);
    says("f(x)=sqrt(x)", "f'(0)", &["右からだけ"]);
    // 左右で違う点は、片側の値を添える
    refuses("f(x)=abs(x)", "f'(0)", "左からの微分係数は −1、右からは 1");
    refuses(TENT, "f'(0)", "左からの微分係数は −1、右からは 2");
    refuses("f(x)=sqrt(abs(x))", "f'(0)", "左からの微分係数は −∞、右からは +∞");
    // ふつうの点は、今までの値のまま
    value("f(x)=cbrt(x)", "f'(1)", r"\frac{1}{3}");
    value("f(x)=x^(2)", "f'(0)", "0");
}

// ---------------------------------------------------------------- 2 劣微分

/// 劣微分の定義の集合
fn definition(a: &str) -> String {
    format!("⦃s∣@forall(x) f(x)>=f({a})+s (x-({a}))⦄")
}

#[test]
fn subdifferentials_are_intervals() {
    for (defs, a, set, inside, outside) in [
        (TENT, "0", "[-1,2]", ["-1", "0", "2"], ["-1.1", "2.5", "3"]),
        ("f(x)=abs(x)", "0", "[-1,1]", ["-1", "1/3", "1"], ["-2", "1.01", "5"]),
        ("f(x)=abs(x)+abs(x-1)", "1", "[0,2]", ["0", "1", "2"], ["-0.5", "2.5", "3"]),
        ("f(x)=x^(2)+abs(x-1)", "1", "[1,3]", ["1", "2", "3"], ["0", "3.5", "4"]),
    ] {
        let row = format!("∂f({a})");
        truths(defs, &[&format!("{row}={set}")], &[&format!("{row}=⦃0⦄")]);
        for (s, t) in inside.iter().zip(outside) {
            truths(defs, &[&format!("{s}∈{row}"), &format!("{s}∈{}", definition(a))], &[&format!("{t}∈{row}"), &format!("{t}∈{}", definition(a))]);
        }
    }
}

#[test]
fn smooth_and_nonconvex_functions_have_one_or_no_support() {
    truths("f(x)=x^(2)", &["∂f(3)=⦃6⦄", "6∈∂f(3)"], &["∂f(3)=⦃5⦄", "5∈∂f(3)"]);
    truths("f(x)=e^(x)", &["∂f(0)=⦃1⦄", "1∈∂f(0)"], &["∂f(0)=⦃2⦄", "0∈∂f(0)"]);
    truths("f(x)=e^(x)", &["∂f(1)=⦃e⦄"], &["∂f(1)=⦃1⦄"]);
    // 上にとがった点・山の頂上には、支える直線が無い
    truths("f(x)=-abs(x)", &["∂f(0)=∅"], &["0∈∂f(0)"]);
    // x⁴ − 2x²: 谷の底 ±1 では {0}、真ん中の山では空
    truths("f(x)=x^(4)-2x^(2)", &["∂f(1)=⦃0⦄", "∂f(-1)=⦃0⦄", "∂f(0)=∅"], &["∂f(1)=∅", "0∈∂f(0)", "∂f(0)=⦃0⦄"]);
    // √|x| は凸でないが、0 では 0 だけが支える（片側の傾きは ±∞）
    truths("f(x)=sqrt(abs(x))", &["∂f(0)=⦃0⦄"], &["1∈∂f(0)"]);
    // 3 変数からは、変数ごとの関数の和だけ
    truths("f(x,y,z)=abs(x)+abs(y)", &["(1,-1,0)∈∂f(0,0,0)", "∂f(0,0,0)=[-1,1]×[-1,1]×⦃0⦄"], &["(1,-1,1)∈∂f(0,0,0)", "∂f(0,0,0)=[-1,1]^(3)"]);
    refuses("f(x,y,z)=abs(x+y)+abs(z)", "∂f(0,0,0)", "変数ごとの和に分かれません");
}

#[test]
fn notes_write_the_point_in_words() {
    says("f(x)= sin x", "∂f(-((pi)/(2)))", &["∂f(−π/2) = {0}"]);
    refuses("f(x)=abs(x-1/2)", "f'(((1)/(2)))", "左からの微分係数は −1、右からは 1");
}

#[test]
fn the_subdifferential_row_is_a_set_on_the_line() {
    // 支える直線の図（文書 41 の CG7）を外せば、集合の行と同じ図
    let s = with(TENT).set("line=true").set("prop=false");
    s.same("∂f(0)", "⦃x∣x∈([-1,2])⦄");
    s.same("∂f(1)", "⦃2⦄");
    // 集合の名前の ∂ は、今までどおり境界
    let b = with("A=⦃x∣0<x<=1⦄").set("line=true");
    b.same("∂A", "⦃0,1⦄");
}

#[test]
fn clarke_subdifferentials_join_the_limits_of_the_slopes() {
    truths("f(x)=-abs(x)", &["@diff(C) f(0)=[-1,1]", "0∈@diff(C) f(0)"], &["@diff(C) f(0)=∅", "2∈@diff(C) f(0)"]);
    truths("f(x)=min(3x,x)", &["∂^(°)f(0)=[1,3]"], &["∂^(°)f(0)=[-1,3]"]);
    // x² sin(1/x): 微分係数は 0 だけだが、近くの傾きは [−1, 1] を動く
    let wave = "f(x)=@cases(x^(2) sin(1/x), x≠0; 0)";
    truths(wave, &["@diff(C) f(0)=[-1,1]"], &["@diff(C) f(0)=⦃0⦄"]);
    truths("f(x)=x^(3)", &["@diff(C) f(1)=⦃3⦄"], &["@diff(C) f(1)=[2,3]"]);
    refuses("f(x)=cbrt(x)", "@diff(C) f(0)", "リプシッツ連続");
}

// ---------------------------------------------------------------- 3 方向

const FIELD: &str = "f(x,y)=x^(2)y";

#[test]
fn directional_derivatives_keep_the_length_of_the_direction() {
    // ∇f(1, 2) = (4, 1)、v = (3, 4): 4·3 + 1·4 = 16（長さ 1 に直す前からの読みは 16/5）
    value(FIELD, "@at(@dirv((3,4)) f,x,1,y,2)", "16");
    value(FIELD, "@at(@ddir((3,4)) f,x,1,y,2)", r"\frac{16}{5}");
    value(&format!("{FIELD} ; v=(3,4)"), "D_(v)f(1,2)", "16");
    value(&format!("{FIELD} ; v=(3,4) ; p=(1,2)"), "D_(v)f(p)", "16");
    value(FIELD, "Df(1,2) @gauss((3,4))", "16");
    value(FIELD, "@at(@dirv((0,0)) f,x,1,y,2)", "0");
    value("g(x)=x^(3)", "Dg(2) @gauss(5)", "60");
    pair(&format!("{FIELD} ; v=(3,4)"), "D_(v)f(1,2)", "@lim(h,0) ((f(1+3h,2+4h)-f(1,2))/(h))");
    pair(&format!("{FIELD} ; v=(-1,2)"), "D_(v)f(3,1)", "@lim(h,0) ((f(3-h,1+2h)-f(3,1))/(h))");
    refuses(FIELD, "D_(w)f(1,2)", "w が決まっていません");
}

#[test]
fn doubling_the_direction_doubles_the_derivative() {
    let d = &format!("{FIELD} ; v=(3,4) ; w=(6,8)");
    truths(d, &["D_(w)f(1,2)=2D_(v)f(1,2)"], &["D_(w)f(1,2)=D_(v)f(1,2)"]);
    // 微分できない点: |x| + |y| の原点では、両側の極限が無い
    let k = with("f(x,y)=abs(x)+abs(y)").read("@at(@dirv((3,4)) f,x,0,y,0)").unwrap();
    assert!(!k.contains("7"), "{k}");
}

#[test]
fn second_derivatives_take_two_directions() {
    // f_xx = 2y = 4, f_xy = 2x = 2, f_yy = 0
    value(FIELD, "D^(2)f(1,2)[(1,0),(0,1)]", "2");
    value(FIELD, "D^(2)f(1,2)[(1,0),(1,0)]", "4");
    // u = (1, 1)、v = (1, −1): 4 − 2 + 2 − 0 = 4
    let d = &format!("{FIELD} ; u=(1,1) ; v=(1,-1) ; p=(1,2)");
    value(d, "D^(2)f(p)[u,v]", "4");
    truths(d, &["D^(2)f(p)[u,v]=D^(2)f(p)[v,u]"], &["D^(2)f(p)[u,v]=D^(2)f(p)[u,u]"]);
    refuses(FIELD, "D^(2)f(1,2)[(1,0),(0,1),(1,1)]", "向きを 2 つ");
    value("g(x)=x^(3)", "D^(2)g(2)[5,7]", "420");
    // 値がベクトルの関数: (xy, x+y) の (1,2) での微分は ((2,1),(1,1))
    value("g(x,y)=(xy,x+y)", "Dg(1,2) @gauss((1,3))", r"\left(5,4\right)");
    // 微分の後ろでない [ ] は、今までどおり
    value("", "@gauss(7/2)", "3");
}

// ---------------------------------------------------------------- 4 行列の写像

const MATS: &str = "X=⟦1,2;3,4⟧ ; H=⟦0,1;1,1⟧";

#[test]
fn matrix_derivatives_keep_the_order_and_agree_with_the_limit() {
    let limit = "@lim(h,0) ((f(X+hH)-f(X))/(h))";
    for (f, want) in [
        // X²H + XHX + HX²
        ("X^(3)", r"\begin{pmatrix}36 & 55\\69 & 105\end{pmatrix}"),
        // XH + HX
        ("X^(2)", r"\begin{pmatrix}5 & 7\\8 & 13\end{pmatrix}"),
        // −X⁻¹HX⁻¹
        ("X^(-1)", r"\begin{pmatrix}\frac{7}{2} & -\frac{3}{2}\\-\frac{5}{2} & 1\end{pmatrix}"),
        // HᵀX + XᵀH
        ("X^(T)X", r"\begin{pmatrix}6 & 8\\8 & 12\end{pmatrix}"),
    ] {
        let d = &format!("{MATS} ; f(X)={f}");
        latex(d, "Df(X) @gauss(H)", want);
        latex(d, limit, want);
        with(d).read("Df(X) @gauss(H)").unwrap();
        with(d).read(limit).unwrap();
    }
    // tr(adj(X)H) = −4、特異な行列でも
    value(MATS, "D @det (X) @gauss(H)", "-4");
    value(MATS, "D @tr (X) @gauss(H)", "1");
    pair(MATS, "D @det (X) @gauss(H)", "@lim(h,0) ((@det(X+hH)-@det(X))/(h))");
    pair("X=⟦1,2;2,4⟧ ; H=⟦0,1;1,1⟧", "D @det (X) @gauss(H)", "@lim(h,0) ((@det(X+hH)-@det(X))/(h))");
    truths(&format!("{MATS} ; f(X)=X^(3)"), &["Df(X) @gauss(H)=X^(2)H+XHX+HX^(2)"], &["Df(X) @gauss(H)=3X^(2)H"]);
}

#[test]
fn matrix_formulas_hold_for_every_matrix() {
    latex("f(X)=X^(3)", "Df(X) @gauss(H)", "HX^{2}+XHX+X^{2}H");
    latex("f(X)=AXB", "Df(X) @gauss(H)", "AHB");
    for (f, yes, no) in [
        ("X^(3)", "X^(2)H+XHX+HX^(2)", "3X^(2)H"),
        ("X^(-1)", "-X^(-1)HX^(-1)", "-X^(-2)H"),
        ("X^(T)X", "H^(T)X+X^(T)H", "2X^(T)H"),
        ("X^(T)", "H^(T)", "H"),
        ("@tr(X^(2))", "2@tr(XH)", "2@tr(X)@tr(H)"),
        ("@tr(X^(T)X)", "2@tr(X^(T)H)", "2@tr(XH)"),
        ("(X+A)^(2)", "(X+A)H+H(X+A)", "2(X+A)H"),
    ] {
        let d = format!("f(X)={f}");
        truths(&d, &[&format!("Df(X) @gauss(H)={yes}")], &[&format!("Df(X) @gauss(H)={no}")]);
    }
    truths("", &["D @det (X) @gauss(H)= @det(X) @tr(X^(-1)H)"], &["D @det (X) @gauss(H)= @tr(X^(-1)H)"]);
    truths("f(X)= ln @det(X)", &["Df(X) @gauss(H)= @tr(X^(-1)H)"], &["Df(X) @gauss(H)= @tr(XH)"]);
    // 文字の名前を変える
    truths("g(Y)=Y^(2)", &["Dg(P) @gauss(Q)=PQ+QP"], &["Dg(P) @gauss(Q)=2PQ"]);
}

/// $e^X$・名前の無い写像・$D_Hf(X)$（文書 41 の CG9）
#[test]
fn exponentials_and_unnamed_matrix_maps() {
    // 定義の極限と同じ値。X と H が交換しない・する、固有値が無理数
    for (x, h, want) in [
        ("⟦0,1;0,0⟧", "⟦0,0;1,0⟧", Some(r"\begin{pmatrix}\frac{1}{2} & \frac{1}{6}\\1 & \frac{1}{2}\end{pmatrix}")),
        ("⟦1,0;0,2⟧", "⟦0,1;1,0⟧", Some(r"\begin{pmatrix}0 & e^{2}-e\\e^{2}-e & 0\end{pmatrix}")),
        ("⟦1,2;3,4⟧", "⟦0,1;1,0⟧", None),
    ] {
        let d = &format!("X={x} ; H={h} ; f(X)=e^(X)");
        if let Some(want) = want {
            for row in ["Df(X) @gauss(H)", "{D_H} f(X)", "@lim(t,0) ((e^(X+tH)-e^(X))/(t))"] {
                latex(d, row, want);
            }
        }
        for row in ["Df(X) @gauss(H)", "@lim(t,0) ((e^(X+tH)-e^(X))/(t))"] {
            with(d).read(row).unwrap_or_else(|e| panic!("{d} ; {row}: {e}"));
        }
        truths(d, &[], &["{D_H} f(X)=e^(X)H"]);
    }
    truths("X=⟦1,0;0,2⟧ ; H=⟦3,0;0,5⟧ ; f(X)=e^(X)", &["{D_H} f(X)=e^(X)H"], &["{D_H} f(X)=e^(X)"]);
    // 名前の無い写像・向きを下に書く形は、[H] の形と同じ
    for (f, det) in [("X^(2)", false), ("X^(-1)", false), (" @det X", true), (" @tr (AX)", true)] {
        let d = &format!("{MATS} ; A=⟦2,0;1,1⟧ ; f(X)={f}");
        let want = exact(d, "Df(X) @gauss(H)").latex();
        for row in [format!("D(Y↦{})(X) @gauss(H)", f.replace('X', "Y")), format!("D_(H)(Y↦{})(X)", f.replace('X', "Y")), "{D_H} f(X)".to_string()] {
            latex(d, &row, &want);
        }
        if det {
            pair(d, "{D_H} f(X)", "@lim(t,0) ((f(X+tH)-f(X))/(t))");
        }
    }
    // 向きを書かなければ、写像そのもの
    latex("", "D(X↦X^(2))", r"H\mapsto HX+XH");
    latex("", "D(X↦X^(-1))(A)", r"H\mapsto -A^{-1}HA^{-1}");
    latex("", "D(X↦e^(X))", r"H\mapsto \int_{0}^{1}e^{sX}He^{\left(1-s\right)X}\,ds");
    // どの行列でも
    let exp = "f(X)=e^(X)";
    truths(
        exp,
        &["{D_H} f(X)= @int(s,0,1)(e^(sX)He^((1-s)X))", "{D_H} f(X)= @int(r,0,1)(e^((1-r)X)He^(rX))", "D(X↦ @tr(e^(X)))(X) @gauss(H)= @tr(e^(X)H)", "Df(X) @gauss(X)=Xe^(X)"],
        &["{D_H} f(X)=e^(X)H", "{D_H} f(X)=He^(X)", "D(X↦ @tr(e^(X)))(X) @gauss(H)= @tr(H)", "Df(X) @gauss(X)=e^(X)"],
    );
    truths("f(X)=Xe^(X)", &["Df(X) @gauss(X)=(X+X^(2))e^(X)"], &["Df(X) @gauss(X)=(X+X^(2))e^(2X)"]);
    truths("f(X)=e^(X^(2))", &["Df(X) @gauss(H)= @int(s,0,1)(e^(sX^(2))(XH+HX)e^((1-s)X^(2)))"], &["Df(X) @gauss(H)=2Xe^(X^(2))H"]);
    // 関数でない D_H は、今までどおり
    assert!(with("f(x)=x^(2)").read("{D_H} f(3)").is_err());
}

// ---------------------------------------------------------------- 5 自分で決めた微分・積分

const OWN: &str = "L(f)(x)=@lim(h,0) ((f(x+h)-f(x))/(h)) ; J(f)(x)=@int(t,0,x)(f(t))";

#[test]
fn own_operators_undo_each_other() {
    // 式の決まっていない p
    truths(OWN, &["L(J(p))(x)=p(x)", "J(L(p))(x)=p(x)-p(0)", "L(L(J(J(p))))(x)=p(x)", "L(p)(x)=p'(x)"], &["L(J(p))(x)=p(x)-p(0)", "J(L(p))(x)=p(x)", "L(L(p))(x)=p(x)", "L(p)(x)=2p'(x)"]);
    // 決めた p
    truths(&format!("{OWN} ; p(x)=x^(3)"), &["L(J(p))(x)=p(x)", "J(L(p))(x)=p(x)"], &["L(J(p))(x)=x^(2)", "J(L(p))(x)=p(x)+1"]);
    truths(&format!("{OWN} ; p(x)=cos x"), &["L(J(p))(x)=p(x)", "J(L(p))(x)=p(x)-1"], &["L(J(p))(x)=sin x", "J(L(p))(x)=p(x)"]);
    value(&format!("{OWN} ; p(x)=x^(3)"), "L(J(p))(2)", "8");
    latex(OWN, "L(L(p))(x)", r"p''\left(x\right)");
}

#[test]
fn other_definitions_of_the_operators_work_too() {
    // 名前・端・商の形を変える
    let d = "A(g)(s)=@int(r,1,s)(g(r)) ; B(g)(s)=@lim(k,0) ((g(s+k)-g(s-k))/(2k))";
    truths(d, &["B(A(q))(s)=q(s)", "A(B(q))(s)=q(s)-q(1)"], &["A(B(q))(s)=q(s)-q(0)", "B(A(q))(s)=q(1)"]);
    let second = "S(f)(x)=@lim(h,0) ((f(x+h)-2f(x)+f(x-h))/(h^(2)))";
    truths(second, &["S(p)(x)=p''(x)"], &["S(p)(x)=p'(x)"]);
    // 折れ目のある p では、式のままの微分にしない
    let kink = with(&format!("{OWN} ; p(x)=abs(x)")).read("J(L(p))(x)=p(x)");
    assert!(kink.is_err() || kink.as_ref().is_ok_and(|k| !k.starts_with("成り立たない")), "{kink:?}");
}

// ---------------------------------------------------------------- 6 演算子の積・∂_z・計量の勾配

#[test]
fn products_of_operators_act_from_the_right() {
    let wave = "f(x,t)=sin(x-2t)";
    truths(wave, &["( @diff(t) +2 @diff(x) )f=0", "( @diff(t) +2 @diff(x) )f(x,t)=0"], &["( @diff(t) +3 @diff(x) )f=0", "( @diff(t) -2 @diff(x) )f=0"]);
    let (one, two) = ("( @diff(x) +x)( @diff(x) -x)f", "( @diff(x) -x)( @diff(x) +x)f");
    truths(
        "",
        &[&format!("{one}= @diff(x,2) f-f-x^(2)f"), &format!("{two}= @diff(x,2) f+f-x^(2)f"), "( @diff(t) +c @diff(x) )( @diff(t) -c @diff(x) )u=u_(tt)-c^(2)u_(xx)"],
        &[&format!("{two}= @diff(x,2) f-f-x^(2)f"), &format!("{one}={two}"), "( @diff(t) +c @diff(x) )( @diff(t) -c @diff(x) )u=u_(tt)+c^(2)u_(xx)"],
    );
    // (∂x+∂y)² f の、x²y での値 2y + 4x
    with("f(x,y)=x^(2)y").same("( @diff(x) + @diff(y) )^(2)f", "2y+4x");
}

#[test]
fn wirtinger_derivatives_tell_holomorphic_functions() {
    latex("f(z)=z conj(z)", "@diff({bar_z}) f", "z");
    latex("f(z)=z conj(z)", "@diff(z) f", r"\bar{z}");
    truths("f(z)=z conj(z)", &["((∂f)/(∂ conj(z)))=z"], &["((∂f)/(∂ conj(z)))=conj(z)"]);
    truths("f(z)=z^(2)+3z", &["@diff({bar_z}) f=0"], &["@diff({bar_z}) f=1"]);
    truths("f(z)=abs(z)^(2)", &["@diff({bar_z}) f=z"], &["@diff({bar_z}) f=0"]);
    latex("f(z)=Re(z)", "@diff({bar_z}) f", r"\frac{1}{2}");
}

#[test]
fn the_metric_gradient_uses_the_inverse_matrix() {
    // g = diag(1, 4): g⁻¹∇(x²y) = (2xy, x²/4)
    let d = "g=⟦1,0;0,4⟧ ; f(x,y)=x^(2)y";
    let k = with(d).read("@bdiff(g) f").unwrap();
    assert!(k.contains("ベクトル場") && k.contains("計量"), "{k}");
}

// ---------------------------------------------------------------- 7 汎関数

const ENERGY: &str = "J(u)= @int(x,0,1)((u^(2)+u'^(2)))";

#[test]
fn functionals_have_directional_derivatives() {
    // u = x²、h = x: ∫ 2x³ + 4x dx = 1/2 + 2
    let d = &format!("{ENERGY} ; u(x)=x^(2) ; h(x)=x");
    value(d, "DJ(u) @gauss(h)", r"\frac{5}{2}");
    value(d, "{delta} J(u) @gauss(h)", r"\frac{5}{2}");
    // 定義の極限（J に u + kh を入れる）
    // J(x² + kx) = 1/5 + k/2 + k²/3 + 4/3 + 2k + k²（手で積分）
    pair(d, "DJ(u) @gauss(h)", "@lim(k,0) (((1/5+k/2+k^(2)/3+4/3+2k+k^(2))-(1/5+4/3))/(k))");
    truths(ENERGY, &["DJ(u) @gauss(h)= @int(x,0,1)((2u h+2u' h'))"], &["DJ(u) @gauss(h)= @int(x,0,1)((2u h+u' h'))"]);
}

#[test]
fn integration_by_parts_keeps_the_boundary_terms() {
    truths(
        ENERGY,
        &["DJ(u) @gauss(h)= @int(x,0,1)((2u-2u'')h)+2u'(1)h(1)-2u'(0)h(0)"],
        &["DJ(u) @gauss(h)= @int(x,0,1)((2u-2u'')h)"],
    );
}

#[test]
fn euler_lagrange_equations() {
    latex(ENERGY, "(({delta} J)/({delta} u))", r"2u\left(x\right)-2u''\left(x\right)");
    says(ENERGY, "(({delta} J)/({delta} u))=0", &["オイラー–ラグランジュ方程式"]);
    // u″ = u の解かどうか
    truths(&format!("{ENERGY} ; u(x)=e^(x)"), &["(({delta} J)/({delta} u))=0"], &["(({delta} J)/({delta} u))=1"]);
    truths(&format!("{ENERGY} ; u(x)=x^(2)"), &["(({delta} J)/({delta} u))=2x^(2)-4"], &["(({delta} J)/({delta} u))=0"]);
    // 2 階の微分・ほかの文字
    latex("K(v)= @int(t,0,2)(v''^(2))", "(({delta} K)/({delta} v))", r"2v^{(4)}\left(x\right)");
    // 積分の 2 乗: 2∫u（h の無い積分は、係数に残る）
    let square = "J(u)=( @int(x,0,1)(u) )^(2)";
    latex(square, "(({delta} J)/({delta} u))", r"2\int_{0}^{1}u\left(t\right)\,dt");
    truths(&format!("{square} ; u(x)=x^(2)"), &["(({delta} J)/({delta} u))=2/3"], &["(({delta} J)/({delta} u))=0"]);
    refuses("K(a)=a^(2)", "(({delta} K)/({delta} a))", "汎関数ではありません");
}

/// 2 変数の関数の汎関数（文書 41 の CG9）。短い書き方と、偏微分・累次積分で書いた行の対
#[test]
fn functionals_of_two_variables() {
    const BOX: &str = "0<=x<=1,0<=y<=1; {d_A}";
    let first = "(({delta} J)/({delta} u))";
    let forms = [
        format!("J(u)=@intset((x,y),{BOX})(abs(@grad u)^(2))"),
        format!("J(u)=@intset((x,y),{BOX})(@norm(@grad u)^(2))"),
        format!("J(u)=@intset((x,y),{BOX})(@grad u*@grad u)"),
        format!("J(u)=@intset((x,y),{BOX})((@diff(x) u)^(2)+(@diff(y) u)^(2))"),
        "J(u)=@int(y,0,1)(@int(x,0,1)((u_(x)^(2)+u_(y)^(2))))".to_string(),
        "J(u)=@intset((x,y),(x,y)∈D; {d_A})(abs(@grad u)^(2))".to_string(),
    ];
    for d in &forms {
        latex(d, first, r"-2u_{xx}\left(x,y\right)-2u_{yy}\left(x,y\right)");
        truths(d, &[&format!("{first}=-2@lap u"), &format!("{first}=-2(u_(xx)+u_(yy))")], &[&format!("{first}=2@lap u"), &format!("{first}=-2u_(xx)")]);
        says(d, first, &["端の項"]);
        says(d, &format!("{first}=0"), &["オイラー–ラグランジュ方程式"]);
    }
    // 第 1 変分。端の項を落とした部分積分は偽（正方形でも円でも）
    for range in [BOX, "x^(2)+y^(2)<=1; {d_A}"] {
        let d = format!("J(u)=@intset((x,y),{range})(abs(@grad u)^(2))");
        truths(&d, &[&format!("DJ(u) @gauss(h)=2@intset((x,y),{range})(@grad u*@grad h)")], &[&format!("DJ(u) @gauss(h)=-2@intset((x,y),{range})(h @lap u)"), &format!("DJ(u) @gauss(h)=@intset((x,y),{range})(@grad u*@grad h)")]);
    }
    // ほかの中身・文字
    truths("K(v)=((1)/(2))@intset((x,y),0<=x<=3,0<=y<=2; {d_A})((@norm(@grad v)^(2)+v^(2)))", &["(({delta} K)/({delta} v))=v-@lap v"], &["(({delta} K)/({delta} v))=v+@lap v"]);
    truths(&format!("J(u)=@intset((x,y),{BOX})((@lap u)^(2))"), &[&format!("{first}=2@lap(@lap u)")], &[&format!("{first}=-2@lap(@lap u)")]);
    // u を決めると値。x² + y³: −2(2 + 6y)、点 (1, 2) で −28。向き xy: ∬ 4xy + 6xy² = 1 + 1
    let d = &format!("{} ; u(x,y)=x^(2)+y^(3)", forms[0]);
    latex(d, &format!("{first}(1,2)"), "-28");
    latex(&format!("{d} ; h(x,y)=x y"), "DJ(u) @gauss(h)", "2");
    truths(&format!("{} ; u(x,y)=x^(2)-y^(2)", forms[0]), &[&format!("{first}=0")], &[&format!("{first}=1")]);
}

/// 範囲の違う積分の和・値がベクトルの関数（文書 41 の CG9）
#[test]
fn functionals_over_different_ranges_and_of_vector_functions() {
    let first = "(({delta} J)/({delta} u))";
    let d = "J(u)=@int(x,0,1)(u^(2))+@int(x,0,2)(u'^(2))";
    latex(d, first, r"\begin{cases}2u\left(x\right)-2u''\left(x\right)&0<x<1\\-2u''\left(x\right)&1<x<2\end{cases}");
    says(d, first, &["端の項", "2h(2)u′(2)−2h(0)u′(0)"]);
    truths(d, &["DJ(u) @gauss(h)=@int(x,0,1)(2u h)-@int(x,0,2)(2u''h)+2u'(2)h(2)-2u'(0)h(0)"], &["DJ(u) @gauss(h)=@int(x,0,1)(2u h)-@int(x,0,2)(2u''h)", &format!("{first}=-2u''")]);
    // u = x³: 1.5 では −2u″ = −18、0.5 では 2u − 2u″ = 1/4 − 6。端の 1 では決まらない
    let e = &format!("{d} ; u(x)=x^(3)");
    latex(e, &format!("{first}(3/2)"), "-18");
    latex(e, &format!("{first}(1/2)"), r"-\frac{23}{4}");
    refuses(e, &format!("{first}(1)"), "積分の端");
    // どの区間でも同じ式なら、等式は真。範囲の内側の端の項も残る
    let split = "J(u)=@int(x,0,1)(u'^(2))+@int(x,1,3)(u'^(2))";
    truths(split, &[&format!("{first}=-2u''")], &[&format!("{first}=2u''")]);
    says("J(u)=@int(x,0,1)(u'^(2))+@int(x,0,2)(u^(2))", first, &["2u′(1)h(1)"]);
    // ベクトル
    let v = "J(u)=@int(t,0,1)(@norm(u')^(2)) ; u(t)=(cos t,sin t)";
    truths(v, &[&format!("{first}=-2u''")], &[&format!("{first}=2u''")]);
    latex(v, first, r"\left(2\cos x,2\sin x\right)");
    truths(&format!("{v} ; h(t)=(t,t^(2))"), &["DJ(u) @gauss(h)=@int(t,0,1)(2u'*h')", "DJ(u) @gauss(h)=4sin(1)+6cos(1)-6"], &["DJ(u) @gauss(h)=@int(t,0,1)(u'*h')", "DJ(u) @gauss(h)=0"]);
}

// ---------------------------------------------------------------- 8 超関数

#[test]
fn delta_is_the_derivative_of_the_step() {
    truths("", &["H'= {delta}", "DH= {delta}", "x {delta} '=- {delta}", "e^(x) {delta} '= {delta} '- {delta}"], &["H'=2 {delta}", "DH= {delta} '", "x {delta} '= {delta}", "e^(x) {delta} '= {delta} '"]);
    truths(
        "",
        &["@dot(D {delta},phi)=-phi'(0)", "@dot(DH,phi)=phi(0)", "@dot(D^(2) {delta},phi)=phi''(0)", "@dot(D {delta}_1,phi)=-phi'(1)"],
        &["@dot(D {delta},phi)=phi'(0)", "@dot(DH,phi)=2phi(0)", "@dot(D^(2) {delta},phi)=-phi''(0)", "@dot(D {delta}_1,phi)=-phi'(0)"],
    );
}

#[test]
fn pairings_have_exact_values() {
    value("f(x)=e^(2x)", "@dot(D {delta},f)", "-2");
    value("f(x)=e^(2x)", "@dot(D^(2) {delta},f)", "4");
    // 定義 ⟨Du, φ⟩ = −⟨u, φ′⟩ = −∫₀^∞ φ′
    let d = "f(x)=e^(-x^(2))";
    value(d, "@dot(DH,f)", "1");
    pair(d, "@dot(DH,f)", "- @int(x,0,∞)(f'(x))");
    value("", "@int(x,-∞,∞)({delta} '(x) sin(3x))", "-3");
    value("f(x)=e^(x)sin(x)", "@int(x,-1,2)({delta} '(x) f(x))", "-1");
    value("f(x)=e^(x)sin(x)", "@int(x,1,2)({delta} '(x) f(x))", "0");
}

#[test]
fn jumps_become_point_weights() {
    truths("f(x)=abs(x)", &["D^(2)f=2 {delta}"], &["D^(2)f= {delta}"]);
    // 1 で 1 から 4 へ跳ぶ: Df = {f′} + 3δ₁
    let d = "f(x)=@cases(x, x<1; x^(2)+3)";
    says(d, "Df", &["3δ", "普通の導関数は無く"]);
    truths("", &["D(xH)=H", "D^(2)(xH)= {delta}", "D abs(x)=2H-1"], &["D(xH)= {delta}", "D^(2)(xH)=H", "D abs(x)=H"]);
    truths("", &["heaviside '(x)= dirac(x)"], &["heaviside '(x)=2 dirac(x)"]);
    truths("g(x)=@cases(0, x<2; 5)", &["Dg=5 {delta}_2"], &["Dg=5 {delta}"]);
    refuses("f(x)=1/x", "@dot(Df,phi)", "超関数");
}

// ---------------------------------------------------------------- 前からある読み

#[test]
fn old_readings_do_not_change() {
    // D・L・J を自分で決めた人の行
    value("D(f,a)=f(a)+1 ; g(x)=x^(2)", "D(g,3)", "10");
    value("L(f,x)=f(f(x)) ; g(x)=x^(2)", "L(g,2)", "16");
    value("J(x)= @int(t,0,x)(2t)", "J(3)", "9");
    // 微分方程式の行の H′ は、段の関数ではない
    let k = with("").read("H'=-H,H(0)=1").unwrap();
    assert!(!k.contains("超関数") && !k.starts_with("成り立"), "{k}");
    // 偏微分・勾配
    value("f(x,y)=x^(2)y", "@at(@diff(x) f(x,y),x,3,y,2)", "12");
    value("f(x)=x^(3)", "f'(2)", "12");
}

#[test]
fn definitions_can_use_the_new_notations() {
    value("f(x)=max(2x,-x) ; g(a)=D_(+)f(a)-D_(-)f(a)", "g(0)", "3");
    truths("f(x)=max(2x,-x) ; S=∂f(0)", &["1∈S", "-1∈S"], &["3∈S", "-2∈S"]);
    value("J(u)= @int(x,0,1)((u^(2)+u'^(2))) ; u(x)=x^(2) ; E(x)=(({delta} J)/({delta} u))", "E(3)", "14");
    // 定義の行そのものは、文の答えにしない
    let k = with("f(z)=z conj(z)").read("g(z)= @diff({bar_z}) f").unwrap();
    assert!(k.contains("定義"), "{k}");
}

#[test]
fn sliders_move_the_answers() {
    let s = |a: f64| Sets::new().def("f(x)=max(a x,-x)").slider("a", a).set("line=true").set("prop=false");
    s(2.0).same("∂f(0)", "⦃x∣x∈([-1,2])⦄");
    s(3.0).same("∂f(0)", "⦃x∣x∈([-1,3])⦄");
    // f の中のスライダーも、使ったと数える（動かしたら計算し直すため）。値にして文から消した行・式の答えの行も
    let more = |row: &str| {
        let t = s(2.0).def("g(x)=a abs(x)").def("J(u)= @int(x,0,1)(a u^(2))").def("u(x)=x");
        let used = t.used(row).unwrap();
        (used, graph_core::expand::used_params())
    };
    for (row, f) in [("∂f(0)", "f"), ("D^(2)g=4 {delta}", "g"), ("(({delta} J)/({delta} u))=4x", "J")] {
        let (used, params) = more(row);
        assert!(used.iter().any(|n| n == f) && params.iter().any(|n| n == "a"), "{row}: {used:?} {params:?}");
    }
}

/// 自分で決めた D（編集距離の表・行列式・導関数の定義の文）を、微分と読まない。その行自身が決めている行も
#[test]
fn a_function_named_d_is_not_a_derivative() {
    value("D((a,b),(c,d))=ad-bc", "D((1,2),(3,4))", "-2");
    truths("D((a,b),(c,d))=ad-bc", &["D((1,2),(3,4))=-2"], &["D((1,2),(3,4))=2"]);
    value("D(a,b)=a-b", "D(5,3)", "2");
    value("D(n)=n^(2)", "D(5)", "25");
    for (defs, row) in [
        ("", "D(i,j)=D(i-1,j)+D(i,j-1)"),
        ("D(i,0)=1 ; D(0,j)=1", "D(i,j)=D(i-1,j)+D(i,j-1)"),
        ("D(i,0)=1", "D(0,j)=1"),
        ("", "D(x)=x^(2)"),
        ("", "D(x)=D(x-1)+1"),
        ("", "D(0)=1"),
        ("", "D(3,2)=1"),
        ("", "D(f,a,m):⇔m=f'(a)"),
        ("", "D(f)(x)=f(x+1)-f(x)"),
        ("", "D_(n)=(n-1)(D_(n-1)+D_(n-2))"),
    ] {
        let got = match with(defs).read(row) {
            Ok(k) => k,
            Err(e) => e.to_string(),
        };
        assert!(!got.contains("超関数") && !got.contains("微分係数"), "{defs} ; {row}: {got}");
    }
}

/// 行列を ⟦ ⟧ で書かずに決めても（行列単位・単位行列・和）、積の順を保つ（$X=E_{12}$ のとき $Df(X)[H]=XH+HX$ が偽と出ていた）
#[test]
fn matrices_named_by_units_keep_the_order() {
    let f = "f(X)=X^( 2)";
    for defs in ["X=E_12 ; H=E_21", "A=⟦0,1;0,0⟧ ; X=A ; H=E_21", "X=I_2+E_12-I_2 ; H=E_21"] {
        truths(&format!("{defs} ; {f}"), &["Df(X) @gauss(H) =I_2", "Df(X) @gauss(H) =XH+HX"], &["Df(X) @gauss(H) =2XH", "Df(X) @gauss(H) =2E_11", "Df(X) @gauss(H) =2HX"]);
    }
    truths("X=2I_2 ; H=E_21 ; f(X)=X^( 3)", &["Df(X) @gauss(H) =12H"], &["Df(X) @gauss(H) =6H"]);
    // 数で決めた文字（行列の行列式も）は、数のまま
    truths("A=⟦2,0;0,3⟧ ; c=@det(A) ; f(x)=x^(2)", &["Df(c) @gauss(2^(-1)) =6"], &["Df(c) @gauss(2^(-1)) =12"]);
    // 数の関数は、今までどおり
    truths("f(x)=x^(2)", &["Df(3) @gauss(2) =12"], &["Df(3) @gauss(2) =6"]);
}

/// 共役の微分の、点での値（前は (1+i) を掛け算と読んで、正しい式を偽にしていた）
#[test]
fn conjugate_derivatives_at_a_point() {
    let f = "f(z)=z conj(z)^(2)";
    truths(f, &["@diff({bar_z}) f(1+i)=4", "@diff(z) @diff({bar_z}) f(3+i)=2(3-i)", "@diff({bar_z},2) f(3+i)=2(3+i)"], &["@diff({bar_z}) f(1+i)=5", "@diff(z) @diff({bar_z}) f(3+i)=2(3+i)", "@diff({bar_z},2) f(3+i)=0"]);
}

/// 定義した関数の中の、値の無い点（前は x ∈ ℝ と答えていた）
#[test]
fn holes_inside_defined_functions() {
    latex("d(x)=((x^(2))/(x))", "d(x)=x", r"x\ne 0");
    latex("f(x)=x^(4) ; d(x)=((f(2x)-f(x))/(x))", "d(x)=15x^(3)", r"x\ne 0");
    latex("d(x)=((x^(2)-1)/(x-1))", "d(2x)=2x+1", r"x\ne \frac{1}{2}");
    latex("g(x)=sqrt(x)^(2)", "g(x)=x", r"x\ge 0");
    latex("g(x)=x^(2)", "g(x+1)=x^(2)+2x+1", r"x\in\mathbb{R}");
}
