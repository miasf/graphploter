//! 微分形式（文書 39 の WF0〜WF2b）: 座標の名前・点での値・⊗・次数の混じった形式・引き戻し・挿入・自分で決めた演算・積分。
//! 文は `latexToText` の出力（LaTeX からの読みは web/src/lib/latexForms.test.ts）。答えは手計算。真の行には、係数か符号を 1 つ変えた偽の行を対で置く。

#[path = "common/view.rs"]
mod view;

use graph_core::eval::Params;
use std::f64::consts::PI;
use view::Sheet;

const TRUE: &str = "成り立つ（真）";
const FALSE: &str = "成り立たない（偽）";

fn params(ps: &[(&str, f64)]) -> Params {
    ps.iter().map(|(n, v)| (n.to_string(), num_complex::Complex64::new(*v, 0.0))).collect()
}

fn sheet(rows: &[&str], ps: &[(&str, f64)]) -> Sheet {
    ps.iter().fold(Sheet::new(rows), |s, (n, v)| s.param(n, *v))
}

fn kind_with(rows: &[&str], ps: &[(&str, f64)]) -> String {
    sheet(rows, ps).kind(rows.len() - 1)
}

fn kind(rows: &[&str]) -> String {
    kind_with(rows, &[])
}

fn error(rows: &[&str]) -> String {
    sheet(rows, &[]).error(rows.len() - 1)
}

fn value_with(rows: &[&str], ps: &[(&str, f64)]) -> (Result<f64, String>, String) {
    let params = params(ps);
    let mut own = [rows[rows.len() - 1].to_string()];
    let _defs = graph_core::generic::install(&rows.join("\n"), &mut own, &params).unwrap();
    let v = graph_core::equation::eval_constant_with(&own[0], &params).map(|v| v.0);
    (v, graph_core::exact::evaluate(&own[0], &params).latex)
}

/// 最後の行の値
fn is(rows: &[&str], want: f64) {
    is_with(rows, &[], want);
}

fn is_with(rows: &[&str], ps: &[(&str, f64)], want: f64) {
    let v = value_with(rows, ps).0.unwrap_or_else(|e| panic!("{rows:?}: {e}"));
    assert!((v - want).abs() < 1e-7 * (1.0 + want.abs()), "{rows:?}: {v} ≠ {want}");
}

/// 真の行と偽の行
fn decided(cases: &[(&[&str], bool)]) {
    for (rows, truth) in cases {
        let k = kind(rows);
        assert!(k.starts_with(if *truth { TRUE } else { FALSE }), "{rows:?}: {k}");
    }
}

/// 整理した形（右下の式）
fn shown(rows: &[&str]) -> String {
    value_with(rows, &[]).1
}

/// 引数を書かない関数でできた名前 g=u+v も、座標で動く（前は dg=0 が真になっていた）
#[test]
fn a_sum_of_named_functions_moves() {
    let rows = |last: &'static str| ["u(x,y)=x^2", "v(x,y)=x y", "g=u+v", last];
    decided(&[(&rows("d g=(2x+y) dx+x dy"), true), (&rows("d g=(2x+y) dx-x dy"), false), (&rows("d(d g)=0"), true), (&rows("d(g)=0"), false)]);
    // 自分自身を使う行は断る
    assert!(error(&["u(x,y)=x^2", "g=g+u", "d g=0"]).contains("自身を使っています"));
}

// ---- WF0 座標 ----

#[test]
fn coordinates_are_the_letters_that_are_written() {
    for (rows, want) in [
        (&["A=x_5 dx_1∧dx_2", "d A"][..], r"dx_{1}\wedge dx_{2}\wedge dx_{5}"),
        (&["x_2 dx_2∧dx_1"], r"-x_{2}\,dx_{1}\wedge dx_{2}"),
        (&["theta=p dq"], r"p\,dq"),
        (&["d(p dq)"], r"-dq\wedge dp"),
        (&["d(p_1 dq_1+p_2 dq_2)"], r"-dq_{1}\wedge dp_{1}-dq_{2}\wedge dp_{2}"),
        (&["d(t^(2) x)"], r"t^{2}\,dx+2xt\,dt"),
        (&["dx_10∧dx_2"], r"-dx_{2}\wedge dx_{10}"),
    ] {
        assert_eq!(shown(rows), want, "{rows:?}");
    }
    assert!(kind(&["dp∧dq"]).contains("座標の順: q, p"));
    assert!(kind(&["x_5 dx_1∧dx_2"]).contains("x_5 dx_1∧dx_2"), "{}", kind(&["x_5 dx_1∧dx_2"]));
    // 測度の密度の行・文の定義・確率微分方程式は、形式と読まない
    assert!(!Sheet::new(&["dX_(t)=-X_(t) dt+dW_(t)"]).read(0).is_ok_and(|l| l.kind.contains("係数の差")));
    assert!(kind(&["d nu =e^(-x) dx"]).contains("測度"), "{}", kind(&["d nu =e^(-x) dx"]));
    assert!(!kind(&["Big(n):⇔n>3∧n<9"]).contains("形式"), "{}", kind(&["Big(n):⇔n>3∧n<9"]));
}

#[test]
fn sliders_and_constants_do_not_move() {
    let a = &[("a", 3.0)][..];
    assert!(kind_with(&["d(a x)=a dx"], a).starts_with(TRUE));
    assert!(kind_with(&["d(a x)=2a dx"], a).starts_with(FALSE));
    assert!(kind_with(&["d(a x)=dx"], a).starts_with(FALSE));
    assert!(kind_with(&["d(b x^(2))=2b x dx"], &[("b", -1.5)]).starts_with(TRUE));
    // スライダーの無い文字は定数。da と並ぶ行では座標
    let k = kind(&["d(k x)=k dx"]);
    assert!(k.starts_with(TRUE) && k.contains("k は定数"), "{k}");
    decided(&[
        (&["d(a x)=a dx+x da"], true),
        (&["d(a x)=a dx-x da"], false),
        (&["c=5", "d(c y)=5 dy"], true),
        (&["c=5", "d(c y)=6 dy"], false),
    ]);
}

#[test]
fn the_derivative_of_a_number_is_zero() {
    decided(&[(&["d(7)=0"], true), (&["d(3 pi)=0"], true), (&["d(x^(2))=0"], false), (&["d(7 x)=0"], false)]);
    assert!(kind_with(&["d(2a)=0"], &[("a", 2.0)]).starts_with(TRUE));
    // d が約数の数のような関数に見える式は、形式にしない
    assert!(!kind_with(&["c=1", "x=d(12)"], &[("d", 2.0)]).contains("微分形式"));
    let s = sheet(&["d(12)=6"], &[]).read(0);
    assert!(s.is_err() || !s.unwrap().kind.contains(FALSE));
}

#[test]
fn names_that_are_taken_keep_their_meaning() {
    // d は仮の引数
    is(&["W(a,b,c,d)=ad-bc", "W(1,2,3,4)"], -2.0);
    is(&["g(d)=3d", "g(2)"], 6.0);
    is_with(&["d x-1"], &[("d", 2.0), ("x", 5.0)], 9.0);
    // q・p を行で決めれば、その名前
    is(&["p=(1,2)", "q=(3,1)", "p·q"], 5.0);
    assert!(kind(&["p∧q"]).starts_with("命題論理"));
}

// ---- WF1 点での値 ----

#[test]
fn a_form_takes_vectors_at_a_point() {
    for (rows, want) in [
        (&["dx((3,4))"][..], 3.0),
        (&["dy((3,4))"], 4.0),
        (&["dz((3,4,5))"], 5.0),
        (&["{omega}=x^(2) dy", "{omega}_((2,1))((0,3))"], 12.0),
        (&["{omega}=x^(2) dy", "p=(2,1)", "v=(0,3)", "{omega}_(p)(v)"], 12.0),
        (&["{omega}=x^(2) dy", "p=(2,1)", "v=(0,3)", "{omega}_(p)(2v)"], 24.0),
        (&["{omega}=x^(2) dy", "P(2,1)", "{omega}_(P)((5,-1))"], -4.0),
        (&["v=(1,2)", "w=(3,4)", "(dx∧dy)(v,w)"], -2.0),
        (&["v=(1,2)", "w=(3,4)", "(dx∧dy)(w,v)"], 2.0),
        (&["v=(1,2)", "w=(3,4)", "(dx∧dy)(v,v)"], 0.0),
        (&["v=(1,2)", "w=(3,4)", "(dx∧dy)(v+w,w)"], -2.0),
        (&["v=(1,2)", "w=(3,4)", "(dx⊗dy)(v,w)"], 4.0),
        (&["v=(1,2)", "w=(3,4)", "(dx⊗dy)(w,v)"], 6.0),
        (&["(dx∧dy∧dz)((1,0,0),(0,2,0),(0,0,3))"], 6.0),
        (&["(dx∧dy∧dz)((0,2,0),(1,0,0),(0,0,3))"], -6.0),
        (&["(dx∧dy)(e_1,e_2)"], 1.0),
        (&["(dx∧dy)(e_2,e_1)"], -1.0),
        (&["f(x,y)=x^(2)y", "df_((1,3))((1,0))"], 6.0),
        (&["f(x,y)=x^(2)y", "df_((1,3))((1,1))+1"], 8.0),
        (&["A=x dy", "d A((1,0),(0,1))"], 1.0),
        (&["(x_1 dx_1∧dx_4)_((2,0,0,0))((1,0,0,0),(0,0,0,5))"], 10.0),
    ] {
        is(rows, want);
    }
}

#[test]
fn a_form_without_a_point_gives_a_function() {
    // ω(v) は点の関数
    let s = Sheet::new(&["{omega}=x dy", "X(x,y)=(-y,x)", "z={omega}(X)"]);
    assert!(s.kind(2).starts_with("z = f(x, y)"), "{}", s.kind(2));
    decided(&[(&["{omega}=x dy", "X(x,y)=(-y,x)", "{omega}(X) dx=x^(2) dx"], true), (&["{omega}=x dy", "X(x,y)=(-y,x)", "{omega}(X) dx=y^(2) dx"], false)]);
}

#[test]
fn wrong_numbers_of_vectors_are_refused() {
    let e = error(&["v=(1,2)", "(dx∧dy)(v)"]);
    assert!(e.contains("2 次の形式には、ベクトルを 2 本"), "{e}");
    let e = error(&["v=(1,2)", "w=(0,1)", "A=x dy", "A(v,w)"]);
    assert!(e.contains("1 次の形式には、ベクトルを 1 本"), "{e}");
    // 成分の数と座標が合わない
    assert!(error(&["dz((1,2))"]).contains("対応が決まりません"));
}

// ---- WF1 ⊗・混じった次数・次元 ----

#[test]
fn tensors_and_mixed_degrees() {
    decided(&[
        (&["dx∧dx=0"], true),
        (&["dx⊗dx=0"], false),
        (&["dx∧dy=dx⊗dy-dy⊗dx"], true),
        (&["dx∧dy=dx⊗dy+dy⊗dx"], false),
        (&["dx⊗dy=dy⊗dx"], false),
        (&["(dx+dy)⊗dx=dx⊗dx+dy⊗dx"], true),
        (&["1+dx=0"], false),
        (&["1+dx=dx+1"], true),
        (&["1+dx+dy∧dz=1+dx-dz∧dy"], true),
        (&["1+dx+dy∧dz=1+dx+dz∧dy"], false),
        (&["(1+dx)∧(1+dy)=1+dx+dy+dx∧dy"], true),
        (&["(1+dx)∧(1+dy)=1+dx+dy"], false),
        (&["dx_1∧dx_2∧dx_3∧dx_4=dx_4∧dx_1∧dx_2∧dx_3"], false),
        (&["dx_1∧dx_2∧dx_3∧dx_4=-dx_4∧dx_1∧dx_2∧dx_3"], true),
    ]);
    assert!(kind(&["1+dx+dy∧dz"]).starts_with("次数の混じった形式（0 次・1 次・2 次）1 + dx + dy∧dz"), "{}", kind(&["1+dx+dy∧dz"]));
    assert_eq!(shown(&["dx⊗dx+dy⊗dy"]), r"dx\otimes dx+dy\otimes dy");
    // 微分方程式の書き方は、今までどおり
    assert!(!Sheet::new(&["x dx+y dy=0"]).read(0).is_ok_and(|l| l.kind.starts_with(FALSE)));
}

#[test]
fn the_dimension_of_the_exterior_power() {
    is(&["@dim @wedgepow(2) ℝ^(4)"], 6.0);
    is(&["@dim @wedgepow(3) (ℝ^(5))^(∗)"], 10.0);
    is(&["@dim @wedgepow(0) ℝ^(7)"], 1.0);
    is(&["@dim @wedgepow(4) ℝ^(3)"], 0.0);
    is_with(&["@dim @wedgepow(k) (ℝ^(n))^(∗)"], &[("n", 6.0), ("k", 3.0)], 20.0);
    decided(&[(&["@dim @wedgepow(2) ℝ^(4)=6"], true), (&["@dim @wedgepow(2) ℝ^(4)=5"], false)]);
}

// ---- WF2 引き戻し ----

#[test]
fn pullbacks_substitute_at_the_same_time() {
    for (rows, want) in [
        // 曲線
        (&["F(t)=(t,t^(3))", "F^(∗)(x dy)"][..], r"3t^{3}\,dt"),
        (&["F(t)=(t,t^(3))", "A=x dy", "F^(∗)A"], r"3t^{3}\,dt"),
        (&["F(t)=(t,t^(3))", "A=x dy", "F^(⋆)A"], r"3t^{3}\,dt"),
        // 裏返す写像: 文字が混ざらない
        (&["S(u,v)=(v,u)", "S^(∗)(x dy)"], r"v\,du"),
        (&["S(u,v)=(v,u)", "S^(∗)(dx∧dy)"], r"-du\wedge dv"),
        (&["T(x,y)=(y,x)", "T^(∗)(x dy)"], r"y\,dx"),
        // 極座標の倍率
        (&["P(r,theta)=(r cos theta,r sin theta)", "P^(∗)(dx∧dy)"], r"r\,dr\wedge d\theta"),
        // 階数の落ちる写像
        (&["N(u,v)=(u+v,2u+2v)", "N^(∗)(dx∧dy)"], "0"),
        // グラフの曲面・球面・ℝ³ → ℝ⁴
        (&["G(u,v)=(u,v,u v)", "G^(∗)(dy∧dz)"], r"-v\,du\wedge dv"),
        (&["H(x,y,z)=(x,y,z,x y z)", "H^(∗)(dw)"], r"yz\,dx+xz\,dy+xy\,dz"),
        // 1 変数の置き換え
        (&["g(t)=t^(2)", "g^(∗)(x dx)"], r"2t^{3}\,dt"),
        (&["L(a,b)=(a+b,a-b)", "L^(∗)(dx∧dy)"], r"-2\,da\wedge db"),
    ] {
        assert_eq!(shown(rows), want, "{rows:?}");
    }
}

#[test]
fn pullback_identities() {
    let g = "G(u,v)=(u^(2)-v,u v)";
    let f = "F(t)=(t,t^(3))";
    let w = "{omega}=x y dx+x dy";
    decided(&[
        (&["F(t)=(t,t^(3))", "F^(∗)(x dy)=3t^(3) dt"], true),
        (&["F(t)=(t,t^(3))", "F^(∗)(x dy)=3t^(2) dt"], false),
        (&[g, f, w, "(G∘F)^(∗) {omega} =F^(∗)(G^(∗) {omega} )"], true),
        (&[g, f, w, "(G∘F)^(∗) {omega} =2F^(∗)(G^(∗) {omega} )"], false),
        (&[g, w, "G^(∗)(d {omega} )=d(G^(∗) {omega} )"], true),
        (&[g, w, "G^(∗)(d {omega} )=-d(G^(∗) {omega} )"], false),
        (&[g, "A=x dy", "B=y dx", "G^(∗)(A∧B)=G^(∗)A∧G^(∗)B"], true),
        (&[g, "A=x dy", "B=y dx", "G^(∗)(A∧B)=G^(∗)B∧G^(∗)A"], false),
        (&[g, "h(x,y)=x y^(2)", "d(G^(∗)h)=G^(∗)(dh)"], true),
        (&[g, "h(x,y)=x y^(2)", "d(G^(∗)h)=G^(∗)(dh)+du"], false),
    ]);
}

#[test]
fn a_matrix_keeps_its_adjoint_and_an_unknown_map_is_named() {
    assert!(kind(&["A=⟦1,2;3,4⟧", "A^(∗)"]).contains("共役転置（随伴）"));
    assert!(!kind(&["F(t)=(t,t^(3))", "F^(∗)(x dy)"]).contains("随伴"));
    assert!(error(&["B=x dy", "F^(∗)B"]).contains("F が写像として決まっていません"));
    // 成分の数と形式の座標が合わない
    assert!(error(&["F(t)=(t,t^(3))", "F^(∗)(x dz)"]).contains("座標が決まりません"));
    // 星と余微分（tests/metric_forms.rs）
    decided(&[(&["⋆dx=dy"], true), (&["A=y dx", "⋆A=y dy"], true), (&["A=y dx", "⋆A=-y dy"], false), (&["A=y dx", "{delta}A=0"], true)]);
}

// ---- WF2 挿入と自分で決めた演算 ----

#[test]
fn insertion_contracts_the_first_slot() {
    let x = "X(x,y)=(x,y)";
    assert_eq!(shown(&[x, "{iota}_(X)(dx∧dy)"]), r"-y\,dx+x\,dy");
    decided(&[
        (&[x, "{iota}_(X)(dx∧dy)=x dy-y dx"], true),
        (&[x, "{iota}_(X)(dx∧dy)=y dx-x dy"], false),
        (&["X(x,y)=(-y,x)", "A=x dx+y dy", "{iota}_(X)(d A)=0"], true),
        (&["X(x,y)=(-y,x)", "A=x dy", "{iota}_(X)(d A)=0"], false),
        (&["V(x,y,z)=(x,y,z)", "{iota}_(V)(dx∧dy∧dz)=x dy∧dz+y dz∧dx+z dx∧dy"], true),
        (&["V(x,y,z)=(x,y,z)", "{iota}_(V)(dx∧dy∧dz)=x dy∧dz-y dz∧dx+z dx∧dy"], false),
    ]);
    assert!(error(&["{iota}_(Y)(dx∧dy)"]).contains("ベクトル場"));
}

#[test]
fn your_own_operations_take_functions_forms_and_fields() {
    let k = "K(P,Q)(x,y)=@diff(x) Q-@diff(y) P";
    let (p, q) = ("P(x,y)=x y", "Q(x,y)=x^(2)");
    decided(&[
        (&[k, p, q, "d(P dx+Q dy)=K(P,Q)(x,y) dx∧dy"], true),
        (&[k, p, q, "d(P dx+Q dy)=K(Q,P)(x,y) dx∧dy"], false),
    ]);
    // 形式とベクトル場を取る演算（カルタンの式）。X=(y,x)、α=x dy: ι_X α = x²、ι_X(dα) = y dy − x dx、和は x dx + y dy
    let l = "L(X,A)=d( {iota}_(X)A)+{iota}_(X)(dA)";
    let (x, a) = ("X(x,y)=(y,x)", "{alpha}=x dy");
    assert_eq!(shown(&[l, x, a, "L(X, {alpha} )"]), r"x\,dx+y\,dy");
    decided(&[
        (&[l, x, a, "L(X, {alpha} )=x dx+y dy"], true),
        (&[l, x, a, "L(X, {alpha} )=x dx-y dy"], false),
        (&[l, x, a, "L(X,d {alpha} )=d(L(X, {alpha} ))"], true),
        (&["E(A)=A∧dx", "{beta}=y dz", "E({beta})=-y dx∧dz"], true),
        (&["E(A)=A∧dx", "{beta}=y dz", "E({beta})=y dx∧dz"], false),
        (&["R(F,A)=F^(∗)(dA)", "g(t,s)=(t s,s)", "{beta}=y dx", "R(g,{beta})=-s ds∧dt"], false),
        (&["R(F,A)=F^(∗)(dA)", "g(t,s)=(t s,s)", "{beta}=y dx", "R(g,{beta})=s ds∧dt"], true),
    ]);
}

// ---- 真偽 ----

#[test]
fn coefficients_are_compared_as_formulas() {
    let angle = "{eta}=((x dy-y dx)/(x^(2)+y^(2)))";
    let k = kind(&[angle, "d {eta}=0"]);
    assert!(k.starts_with(TRUE) && k.contains("x² + y² ≠ 0") | k.contains("x²+y² ≠ 0"), "{k}");
    decided(&[
        // 対角線の上でだけ 0 になる係数
        (&["(x^(2)-y^(2)) dx=0 dy+0 dx"], false),
        (&["(x-y) dx∧dy=0"], false),
        (&["sin(x)^(2) dx+cos(x)^(2) dx=dx"], true),
        (&["sin(x)^(2) dx+cos(x)^(2) dx=2dx"], false),
        (&["((1)/(x)) dx=d(ln x)"], true),
        (&["((1)/(x)) dx=d(ln (2x))"], true),
        (&["((1)/(x)) dx=d(2 ln x)"], false),
    ]);
    assert!(kind(&["((x)/(x)) dx=dx"]).starts_with(TRUE));
}

// ---- WF0・WF2b 積分 ----

const DISC: &str = "D=⦃(x,y)∣x^(2)+y^(2)<=1⦄";
const CIRCLE: &str = "C=⦃(x,y)∣x^(2)+y^(2)=1⦄";
const FORM: &str = "{form}";

fn over(point: &str, set: &str, body: &str) -> String {
    format!("@intset({point},{point}∈{set}; {FORM})({body})")
}

#[test]
fn a_name_alone_is_integrated() {
    let xy = |s: &str, b: &str| over("(x,y)", s, b);
    is(&[CIRCLE, "A=x dy", &xy("C", "A")], PI);
    is(&[DISC, "A=x dy", &xy("∂(D)", "A")], PI);
    is(&[DISC, "A=x dy", "@intset((x,y),(x,y)∈D; {d_A})(1)"], PI);
    // A が形式でなければ、dA は面積
    is(&[DISC, "@intset((x,y),(x,y)∈D; {d_A})(2)"], 2.0 * PI);
    is(&["S=⦃(x,y,z)∣x^(2)+y^(2)+z^(2)=1⦄", "A=x dy∧dz", &xy("S", "A")], 4.0 * PI / 3.0);
    let k = kind(&[DISC, "A=x dy", &format!("{}=0", xy("∂(D)", "A"))]);
    assert!(k.starts_with(FALSE), "{k}");
    let k = kind(&[DISC, "A=x dx", &format!("{}=0", xy("∂(D)", "A"))]);
    assert!(!k.starts_with(FALSE), "{k}");
}

#[test]
fn the_body_may_be_any_form() {
    let xy = |s: &str, b: &str| over("(x,y)", s, b);
    let w = "{omega}=x dy-y dx";
    is(&[CIRCLE, w, "f(x,y)=x y", &xy("C", "({omega}+2 df)")], 2.0 * PI);
    is(&[CIRCLE, w, &format!("((1)/(2 pi)) {}", xy("C", "{omega}"))], 1.0);
    is(&[DISC, "A=x dy", "B=y dx", &xy("D", "A∧d B")], 0.0);
    is(&[DISC, "f(x,y)=x", "B=x dy", &xy("D", "df∧B")], 0.0);
    is(&[DISC, "f(x,y)=x", "B=(1+x) dy", &xy("D", "df∧B")], PI);
    is(&[CIRCLE, w, &xy("C", "(({omega})/(2))")], PI);
    // 形式を引数に取る積分
    is(&[CIRCLE, w, "I({omega})=@intset((x,y),(x,y)∈C; {form})({omega})", "{beta}=3x dy", "I({beta})"], 3.0 * PI);
    // スライダーで動く範囲
    is_with(&["C=⦃(x,y)∣x^(2)+y^(2)=a^(2)⦄", w, &xy("C", "{omega}")], &[("a", 2.0)], 8.0 * PI);
}

#[test]
fn the_range_may_be_a_map_or_a_box() {
    let w = "{omega}=x dy-y dx";
    is(&["{gamma}(t)=(cos t,sin t)", w, "@intset((x,y),(x,y)∈{gamma}; {form})({omega})"], 2.0 * PI);
    is(&["{gamma}(t)=(cos t,sin t)", w, "@intset((x,y),(x,y)∈{gamma}; {form},{rev})({omega})"], -2.0 * PI);
    // 引き戻した形式を区間で
    is(&["F(t)=(t,t^(3))", "A=x dy", "@intset([0,1]; {form})(F^(∗)A)"], 0.75);
    is(&["C=⦃(t,t^(3))∣0<=t<=1⦄", "A=x dy", &over("(x,y)", "C", "A")], 0.75);
    // 4 次元
    is(&["@intset([0,1]^(4); {form})(x_1 dx_1∧dx_2∧dx_3∧dx_4)"], 0.5);
    is(&["@intset([0,1]^(4); {form})(x_1 dx_2∧dx_1∧dx_3∧dx_4)"], -0.5);
    is(&["M=([0,1]×[0,1]×[0,1]×[0,2])", &over("(x,y)", "M", "x dx∧dy∧dz∧dw")], 1.0);
    is(&["C=⦃(cos t,sin t,t,t^(2))∣0<=t<=1⦄", &over("(x,y)", "C", "x dy-y dx+dw")], 2.0);
    is(&["S=⦃(u,v,u v,u)∣0<=u<=1,0<=v<=2⦄", &over("(x,y)", "S", "dy∧dw+dx∧dz")], -1.0);
    // q, p の平面（向きは点の順）
    is(&["E=⦃(q,p)∣q^(2)+p^(2)<=1⦄", &over("(x,y)", "E", "dq∧dp")], PI);
    is(&["E=⦃(p,q)∣q^(2)+p^(2)<=1⦄", &over("(x,y)", "E", "dq∧dp")], -PI);
    is(&["E=⦃(q,p)∣q^(2)+p^(2)=1⦄", &over("(x,y)", "E", "p dq")], -PI);
}

#[test]
fn the_degree_must_fit_the_range() {
    let e = error(&[CIRCLE, &over("(x,y)", "C", "dx∧dy")]);
    assert!(e.contains("範囲は 1 次元なので、1 次の形式"), "{e}");
    let e = error(&[DISC, "A=x dy", &over("(x,y)", "D", "A")]);
    assert!(e.contains("範囲は 2 次元なので、2 次の形式"), "{e}");
    let e = error(&["@intset([0,1]^(4); {form})(dx_1∧dx_2)"]);
    assert!(e.contains("範囲は 4 次元"), "{e}");
    assert!(error(&[CIRCLE, &over("(x,y)", "C", "1+dx")]).contains("次数の混じった形式"));
    assert!(error(&[DISC, &over("(x,y)", "D", "dx⊗dy")]).contains("⊗"));
    // d の無い ∫_C f は、曲線の弧長 ds を補って読む（tests/standard_volumes.rs）
    assert!(kind(&[CIRCLE, "f(x,y)=x", &over("(x,y)", "C", "f")]).contains("弧長 ds を補って"));
}

#[test]
fn volume_has_three_notations() {
    let v = "V=⦃(x,y,z)∣x^(2)+y^(2)+z^(2)<=1⦄";
    is(&[v, "@intset((x,y),(x,y)∈V; {d_V})(1)"], 4.0 * PI / 3.0);
    is(&[v, "@intset((x,y),(x,y)∈V; {d_V})(z^(2))"], 4.0 * PI / 15.0);
    // 軸ごとに長さの違う箱: くり返しの積分は 6 通りとも同じ、∧ は符号が付く
    let b = "(x,y,z),0<=x<=1,0<=y<=2,0<=z<=3";
    for (order, sign) in [("x y z", 1.0), ("y z x", 1.0), ("z x y", 1.0), ("y x z", -1.0), ("x z y", -1.0), ("z y x", -1.0)] {
        let marks = order.split(' ').map(|c| format!("{{d_{c}}}")).collect::<Vec<_>>().join(",");
        is(&[&format!("@intset({b}; {marks})(x z)")], 4.5);
        let wedge = order.split(' ').map(|c| format!("d{c}")).collect::<Vec<_>>().join("∧");
        is(&[&format!("@intset([0,1]×[0,2]×[0,3]; {{form}})(x z {wedge})")], 4.5 * sign);
        is(&["B=([0,1]×[0,2]×[0,3])", &over("(x,y)", "B", &format!("x z {wedge}"))], 4.5 * sign);
    }
    // 向きの無い密度
    is(&["@intset([0,1]×[0,2]; {form})(abs(dy∧dx))"], 2.0);
    is(&["@intset([0,1]×[0,2]; {form},{rev})(x abs(dy∧dx))"], 1.0);
    let k = kind(&["d V=dx∧dy∧dz"]);
    assert!(k.contains("向き") && !k.contains(TRUE) && !k.contains(FALSE), "{k}");
}

#[test]
fn a_missing_differential_is_filled_only_when_it_is_certain() {
    is(&["@int({auto},0,1)(x)"], 0.5);
    is(&["@int({auto},0,2)(3t^(2))"], 8.0);
    is_with(&["@int({auto},0,1)(a x)"], &[("a", 4.0)], 2.0);
    is(&["f(x)=x^(2)", "@int({auto},0,3)(f)"], 9.0);
    is(&["@intset([0,1]; {form})(x^(2))"], 1.0 / 3.0);
    // 不定積分は曲線の族なので、注は図の説明に
    let s = sheet(&["@int({auto})(x)"], &[]).scene(0);
    assert!(s.notes.iter().any(|n| n.contains("dx を補って")), "{:?}", s.notes);
    let e = error(&["@int({auto})(x y)"]);
    assert!(e.contains("どの文字で積むか") && e.contains("x, y"), "{e}");
    // 文字の無い中身は、範囲（区間）の長さ dx（範囲の無い ∫1 は聞き返す）
    is(&["@int({auto},0,1)(3)"], 3.0);
    assert!(error(&["@int({auto})(1)"]).contains("dx のように"));
    // 奇関数の全直線の積分
    let e = error(&["@lebint(ℝ; {dx}; {auto})(x)"]);
    assert!(e.contains("発散") && e.contains("主値は 0"), "{e}");
}

#[test]
fn an_exact_one_form_on_an_interval() {
    is(&["f(x)=x^(2)", "@intset(f,1<=f<=2; {d_f})(1)"], 3.0);
    is(&["f(x)=x^(2)", "@intset(f,1<=f<=2; {d_f})(x)"], 14.0 / 3.0);
    // f が関数でなければ、f は積む文字
    is(&["@intset(f,1<=f<=2; {d_f})(f)"], 1.5);
    is(&["C=⦃(t,t^(2))∣0<=t<=2⦄", "f(x,y)=x y", "@intset((x,y),(x,y)∈C; {d_f})(1)"], 8.0);
}

#[test]
fn a_shell_is_compared_exactly_and_quickly() {
    let w = "{omega}=x dy∧dz+y dz∧dx+z dx∧dy";
    let m = "M=⦃(x,y,z)∣1<=x^(2)+y^(2)+z^(2)<=4⦄";
    let i = over("(x,y)", "M", "d {omega}");
    is(&[w, m, &i], 28.0 * PI);
    decided(&[(&[w, m, &format!("{i}=28pi")], true), (&[w, m, &format!("{i}=27pi")], false), (&[w, m, &format!("{i}=28pi+10^(-8)")], false)]);
    // 中身が動く・半径が違う: ∫ z² = 4π/3 · (3⁵ − 2⁵)/5
    is(&["M=⦃(x,y,z)∣4<=x^(2)+y^(2)+z^(2)<=9⦄", "@intset((x,y,z),(x,y,z)∈M; {d_V})(z^(2))"], 4.0 * PI / 3.0 * 211.0 / 5.0);
}

/// 係数・ベクトルのスライダーを動かしても、画素ごとに描く GLSL は組み立て直さない（値だけが変わる）
#[test]
fn sliders_do_not_rebuild_the_shader() {
    // 係数をじかに書いた行と同じだけ変わらない（値が 0・1 のときだけ式を縮めるのは、今までの行も同じ）
    let forms: [(&[&str], &str); 2] = [(&["{omega}=a x dy", "X(x,y)=(y,x-a)", "z={omega}(X)"], "z=a*x*(x-a)"), (&["F(x,y)=(x^(2)-a y^(2),2x y)", "F^(∗)(dx∧dy)"], "z=4x^(2)+4a*y^(2)")];
    for (rows, plain) in forms {
        let glsl = |rows: &[&str], a: f64| sheet(rows, &[("a", a)]).mesh(rows.len() - 1).gpu2d_glsl();
        for a in [0.0, 0.5, 1.0, 1.7, -2.0] {
            let own = glsl(rows, a) == glsl(rows, 0.3);
            assert!(own || glsl(&[plain], a) != glsl(&[plain], 0.3), "{rows:?}: a = {a} で GLSL が変わる");
        }
    }
}

/// 決めていない $f$ の $df=f'(x)\,dx$。前は $f'$ があるだけで微分方程式と読み、「偽」と答えていた
#[test]
fn the_differential_of_an_unknown_function() {
    decided(&[
        (&["d(f(x))=f'(x)dx"], true),
        (&["df=f'(x) dx"], true),
        (&["df=f(x) dx+f'(x) dx-f(x) dx"], true),
        (&["d(g(t))=g'(t)dt"], true),
        (&["d(f'(x))=f''(x)dx"], true),
        (&["d(f(x)^(2))=2f(x)f'(x)dx"], true),
        (&["f(x)= sin x", "d(f(x))=f'(x)dx"], true),
    ]);
    for wrong in ["d(f(x))=f(x)dx", "d(g(t))=2g'(t)dt", "d(f(x)^(2))=f(x)f'(x)dx"] {
        assert!(kind(&[wrong]).starts_with("一般には成り立たない。反例"), "{wrong}: {}", kind(&[wrong]));
    }
    // 微分方程式は、そのまま
    assert!(!kind(&["f'(x)=f(x)"]).contains("微分形式"));
}

/// 数だけの d(1): dx のある一覧では外微分、無ければ約数の個数。どちらで読んだかを書く
#[test]
fn d_of_a_number_says_which_reading() {
    decided(&[(&["w=x dx", "d(1)=1"], false), (&["w=x dx", "d(1)=0"], true)]);
    let k = kind(&["d(6)=4"]);
    assert!(k.starts_with(TRUE) && k.contains("約数の個数と読みました"), "{k}");
    assert!(kind(&["d(6)=0"]).contains("外微分と読みました"));
}

/// 形式に入れたベクトル $\partial_x$・$X=x\,\partial_x+y\,\partial_y$。前は $dx(\cdot)$ を積と読み、$dx(\partial_x)=1$ を「偽」と答えていた
#[test]
fn forms_eat_vector_fields() {
    let w = "{omega}=x dy-y dx";
    let euler = "X=x @diff(x)+y @diff(y)";
    let turn = "X=x @diff(y)-y @diff(x)";
    decided(&[
        (&["dx(@diff(x))=1"], true),
        (&["dx(@diff(x))=0"], false),
        (&["dx(@diff(y))=0"], true),
        (&["dx(@diff(y))=1"], false),
        (&["X=@diff(x)", "dx(X)=1"], true),
        (&["(dx∧dy)(@diff(x),@diff(y))=1"], true),
        (&["(dx∧dy)(@diff(y),@diff(x))=1"], false),
        (&[w, "{omega}(@diff(x))=-y"], true),
        (&[w, "{omega}(@diff(x))=y"], false),
        (&[w, "{omega}((1,0))=-y"], true),
        (&[w, "{omega}((x,y))=0"], true),
        (&[w, "{omega}((x,y))=1"], false),
        (&[w, turn, "{omega}(X)=x^(2)+y^(2)"], true),
        (&[w, turn, "{omega}(X)=x^(2)"], false),
        (&[euler, "dx(X)=x"], true),
        (&[euler, "dx(X)=y"], false),
        (&["f(x,y)=x^(2)y", euler, "df(X)=3x^(2)y"], true),
        (&["f(x,y)=x^(2)y", euler, "df(X)=2x^(2)y"], false),
        (&["{eta}=p dq", "V=q @diff(q)+p @diff(p)", "{eta}(V)=p q"], true),
        (&["{eta}=p dq", "V=q @diff(q)+p @diff(p)", "{eta}(V)=p^(2)"], false),
        (&["{omega}=x dy∧dz", "{omega}(@diff(y),@diff(z))=x"], true),
        (&["{omega}=x dy∧dz", "{omega}(@diff(z),@diff(y))=x"], false),
    ]);
    // 図と定義の行は、そのまま
    assert_eq!(kind(&[w, "z={omega}((1,0))"]), "z = f(x, y)");
}

/// $(dx)^n$ はテンソル積、括弧で並べた $(dx)(dy)$ は対称な積、2 次以上の形式の累乗は ∧ の積
#[test]
fn powers_of_forms() {
    decided(&[
        (&["(dx)^(2)=dx⊗dx"], true),
        (&["(dx)^(2)=0"], false),
        (&["(dx)^(2)=1"], false),
        (&["(dx)^(3)=dx⊗dx⊗dx"], true),
        (&["(dx)^(3)=0"], false),
        (&["dx=1"], false),
        (&["dx⊗dx=1"], false),
        (&["dx∧dx=0"], true),
        (&["(dx)(dy)=((1)/(2))(dx⊗dy+dy⊗dx)"], true),
        (&["(dx)(dy)=dx⊗dy"], false),
        (&["(dx+dy)^(2)=(dx)^(2)+2(dx)(dy)+(dy)^(2)"], true),
        (&["(dx+dy)^(2)=(dx)^(2)+(dy)^(2)"], false),
        (&["{omega}=dx∧dy", "{omega}^(2)=0"], true),
    ]);
}

/// $(dx)^{-1}$ は、1 次元で $dx$ と対になる $\partial/\partial x$
#[test]
fn the_inverse_of_dx() {
    decided(&[(&["(dx)^(-1)=@diff(x)"], true), (&["(dx)^(-1)=2@diff(x)"], false), (&["(dx)^(-1)=((1)/(dx))"], true), (&["dx((dx)^(-1))=1"], true)]);
    assert!(error(&["(dx)^(-1)+dy"]).contains("1 次元のとき"));
    assert!(error(&["@int({auto},0,1)((dx)^(-1))"]).contains("積分できません"));
    assert!(error(&["@int({auto},0,1)((dx)^(2))"]).contains("テンソル"));
    decided(&[(&["@int({auto},0,2)(sqrt((dx)^(2)))=2"], true), (&["@int({auto},0,2)(sqrt((dx)^(2)))=3"], false), (&["@int({auto},0,1)(d(1))=0"], true), (&["@int({auto},0,2)(x^(2) sqrt((dx)^(2)))=8/3"], true), (&["@int({auto},2,0)(x^(2) sqrt((dx)^(2)))=8/3"], true), (&["@int({auto},2,0)(x^(2) sqrt((dx)^(2)))=-8/3"], false), (&["@int({auto},0,1)((1+x)sqrt(4(dx)^(2)))=3"], true)]);
}

/// 2 変数の微分の作用素の交換子。前は $\partial_x\,x\partial_y$ の積の微分を落とし、$[\partial_x,x\partial_y]=\partial_y$ を「偽」と答えていた
#[test]
fn brackets_of_vector_fields() {
    let (x, y) = ("X=@diff(x)", "Y=x @diff(y)");
    let turns = ["A=y @diff(z)-z @diff(y)", "B=z @diff(x)-x @diff(z)", "C=x @diff(y)-y @diff(x)"];
    let with = |r: &'static str| [turns[0], turns[1], turns[2], r];
    decided(&[
        (&[x, y, "X Y-Y X=@diff(y)"], true),
        (&[x, y, "[X,Y]=@diff(y)"], true),
        (&[x, y, "[X,Y]=@diff(x)"], false),
        (&["[@diff(x),@diff(y)]=0"], true),
        (&with("[A,B]=-C"), true),
        (&with("[A,B]=C"), false),
        (&with("[A,[B,C]]+[B,[C,A]]+[C,[A,B]]=0"), true),
        (&["f(x,y)=x^(2)y", "X=x @diff(x)+y @diff(y)", "X(f)=3f"], true),
        (&["f(x,y)=x^(2)y", "X=x @diff(x)+y @diff(y)", "X(f)=2f"], false),
    ]);
    // 画面のように定義の行だけを渡しても、X=∂_x の行はベクトル場（前は「X = (1, 0)、∂(x) = d/dx で偽」）
    for rows in [&[y, x][..], &["f(x,y)=x^(2)y", "B=@diff(y)", x]] {
        let k = kind(rows);
        assert!(!k.contains("成り立") && k.contains("ベクトル"), "{rows:?}: {k}");
    }
    assert!(kind(&[x]).contains("微分の作用素"));
    // 偏微分の等式・微分方程式は、そのまま
    assert!(kind(&["@diff(x) @diff(y) f = @diff(y) @diff(x) f"]).starts_with(TRUE));
}
