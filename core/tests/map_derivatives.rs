//! 写像の微分 $DF$（フレシェ微分）: 書き方（$DF(p)v$・$dF_p(v)$・$F'(p)$・$D(G\circ F)$・点を書かない $DF$）、定義の極限、
//! 名前を付けて使う形、微分できない点。答えは手計算（$F(x,y)=(x^2-y,xy)$ なら $DF=\begin{pmatrix}2x&-1\\y&x\end{pmatrix}$）

use graph_core::equation::Space;
use graph_core::eval::Params;
use num_complex::Complex64;

/// `$q=0.3 ; 定義 ; 見る行` の、値（数にならなければ NaN）と答えの文
fn look(text: &str) -> (f64, String) {
    let mut params = Params::new();
    let mut rows = Vec::new();
    for l in text.split(" ; ").map(str::trim) {
        match l.strip_prefix('$').and_then(|l| l.split_once('=')) {
            Some((n, v)) => drop(params.insert(n.into(), Complex64::new(v.parse().unwrap(), 0.0))),
            None => rows.push(l.to_string()),
        }
    }
    let mut own = [rows.last().unwrap().clone()];
    let read = graph_core::generic::install(&rows.join("\n"), &mut own, &params);
    let _defs = match read {
        Ok(d) => d,
        Err(e) => return (f64::NAN, e),
    };
    let v = graph_core::equation::eval_constant_with(&own[0], &params).map_or(f64::NAN, |v| v.0);
    let said = graph_core::views::look(&own[0], &params, &Space::standard(), [-10., 10., -10., 10., -10., 10.], true, "").map_or_else(|e| e, |l| l.kind);
    (v, said)
}

#[track_caller]
fn is(text: &str, want: f64) {
    let (v, said) = look(text);
    assert!((v - want).abs() < 1e-8 * (1.0 + want.abs()), "{text}: {v}（正しくは {want}）: {said}");
}

#[track_caller]
fn says(text: &str, want: &str) {
    let (_, said) = look(text);
    assert!(said.starts_with(want), "{text}: {said}");
}

const TRUE: &str = "成り立つ（真）";
const FALSE: &str = "成り立たない（偽）";
const F: &str = "F(x,y)=(x^(2)-y,xy) ; G(u,v)=(u+v,uv) ; p=(1,2) ; w=(3,4) ; ";

/// 右下の式
fn exact(text: &str) -> String {
    let rows: Vec<&str> = text.split(" ; ").collect();
    graph_core::exact_eval(rows[rows.len() - 1], &rows.join("\n"), "", &[], "", 0.0).latex()
}

#[track_caller]
fn shows(text: &str, want: &str) {
    assert_eq!(exact(text).replace(' ', ""), want.replace(' ', ""), "{text}: {}", look(text).1);
}

#[test]
fn every_way_of_writing_gives_the_same_map() {
    let matrix = r"\begin{pmatrix}2&-1\\2&1\end{pmatrix}";
    for row in ["DF(1,2)", "DF(p)", "F'(1,2)", "F'(p)", "J_(F)(p)", "dF_(p)"] {
        shows(&format!("{F}{row}"), matrix);
    }
    for row in ["DF(p)w", "DF(1,2)⟦3;4⟧", "DF(p)[w]", "F'(p)w", "dF_(p)(w)", "dF_((1,2))(3,4)", "F_(*p)(w)", "@lim(t,0) ((F(p+tw)-F(p))/(t))"] {
        shows(&format!("{F}{row}"), r"\left(2,10\right)");
    }
    says(&format!("{F}dF_(p)(w)=(2,10)"), TRUE);
    says(&format!("{F}dF_(p)(w)=(2,11)"), FALSE);
    is("f(x,y)=x^(2)y ; w=(3,4) ; df_((1,2))(w)", 16.0);
}

#[test]
fn a_derivative_without_a_point_is_a_map_at_every_point() {
    let l = look(&format!("{F}DF")).1;
    assert!(l.starts_with("写像の微分") && l.contains("(2hx−k, kx+hy)"), "{l}");
    shows(&format!("{F}DF"), r"\begin{pmatrix}2x&-1\\y&x\end{pmatrix}");
    shows("f(x,y)=x^(2)y ; Df", r"\begin{pmatrix}2xy&x^{2}\end{pmatrix}");
    says(&format!("{F}DF=⟦2x,-1;y,x⟧"), TRUE);
    says(&format!("{F}DF=⟦2x,1;y,x⟧"), FALSE);
    // 行列の写像・1 変数の超関数の微分は、別の読み
    shows("F(X)=X^(2) ; DF(A)", r"H\mapsto AH+HA");
    shows("f(x)=x^(2) ; Df", "2x");
}

#[test]
fn the_chain_rule() {
    for (row, want) in [("D(G∘F)(p)=DG(F(p))DF(p)", TRUE), ("D(G∘F)(p)=DF(p)DG(F(p))", FALSE), ("D(G∘F)(x,y)=DG(F(x,y))DF(x,y)", TRUE), ("D(G∘F)(x,y)=DG(x,y)DF(x,y)", FALSE)] {
        says(&format!("{F}{row}"), want);
    }
    shows(&format!("{F}D(G∘F)(1,2)"), r"\begin{pmatrix}4&0\\2&-3\end{pmatrix}");
}

#[test]
fn the_definition_with_a_vector_step() {
    let q = |a: &str| format!("((abs(F(p+h)-F(p)-{a}h))/(abs(h)))");
    let known = format!("{F}A=⟦2,-1;2,1⟧ ; B=⟦2,1;2,1⟧ ; ");
    for to in ["0", "(0,0)"] {
        says(&format!("{known}@lim(h,{to}) {}=0", q("A")), TRUE);
        says(&format!("{known}@lim(h,{to}) {}=0", q("DF(p)")), TRUE);
        says(&format!("{known}@lim(h,{to}) {}=0", q("B")), "成り立たない（偽）: 極限は存在しません");
    }
    says("f(x,y)=x^(2)y ; p=(1,2) ; v=(4,1) ; @lim(h,0) ((abs(f(p+h)-f(p)-v·h))/(abs(h)))=0", TRUE);
    // 太字・‖h‖ → 0
    let bold = "((@norm(F( {vec_p} + {vec_h} )-F( {vec_p} )-A {vec_h}))/(@norm({vec_h})))";
    let known = "F(x,y)=(x^(2)-y,xy) ; A=⟦2,-1;2,1⟧ ; p=(1,2) ; {vec_p}=(1,2) ; ";
    says(&format!("{known}@mlim({{vec_h}},(0,0)) {bold}=0"), TRUE);
    says(&format!("{known}@mlim({{vec_h}},0) {bold}=0"), TRUE);
    says(&format!("{known}@mlim((@norm(h)),(0)) ((@norm(F(p+h)-F(p)-Ah))/(@norm(h)))=0"), TRUE);
    // t は数、h はほかの引数と並ぶ数
    shows("f(x,y)=x^(2)y ; @lim(h,0) ((f(x+h,y)-f(x,y))/(h))", "2xy");
}

#[test]
fn a_derivative_can_be_named_and_used_as_a_map() {
    let l = format!("{F}L=DF(1,2) ; M=DF(0,1) ; ");
    for (row, want) in [("L(3,4)", r"\left(2,10\right)"), ("Lw", r"\left(2,10\right)"), ("@det L", "4"), ("LM", r"\begin{pmatrix}-1&-2\\1&-2\end{pmatrix}")] {
        shows(&format!("{l}{row}"), want);
    }
    says(&format!("{l}L∘M=LM"), TRUE);
    says(&format!("{F}D(G∘F)(p)=DG(F(p))∘DF(p)"), TRUE);
    says(&format!("{F}D(G∘F)(p)=DF(p)∘DG(F(p))"), FALSE);
    // ほかの行列の ∘ は、成分ごとの積
    shows("A=⟦1,2;3,4⟧ ; B=⟦0,1;1,0⟧ ; A∘B", r"\begin{pmatrix}0&2\\3&0\end{pmatrix}");
    shows(&format!("{F}L(v)=DF(1,2)v ; L((3,4))"), r"\left(2,10\right)");
    shows(&format!("{F}L=DF ; L(1,2)"), r"\begin{pmatrix}2&-1\\2&1\end{pmatrix}");
    says(&format!("{F}@ker DF(0,0)"), "ker A = span{(1, 0)}");
    for row in ["g=f'", "g=Df", "g(x)=f'(x)"] {
        is(&format!("f(x)=x^(3) ; {row} ; g(2)"), 12.0);
        is(&format!("f(x)=x^(3) ; {row} ; @int(x,0,1)(g(x))"), 1.0);
    }
    is("f(x)=x^(3) ; h=f'∘f ; h(1)", 3.0);
    is("f(x)=x^(3) ; g=f'' ; g(2)", 12.0);
}

/// $f=\frac{x^3}{x^2+y^2}$ は偏微分 $(1,0)$ があるのに微分できない。$\frac{x^2y^2}{x^2+y^2}$ は微分できる
#[test]
fn partial_derivatives_are_not_yet_a_derivative() {
    let at = |top: &str| format!("f(x,y)=@cases((({top})/(x^(2)+y^(2))), (x,y)≠(0,0); 0, (x,y)=(0,0)) ; ");
    let bad = at("x^(3)");
    says(&format!("{bad}J_(f)(0,0)=⟦1,0⟧"), TRUE);
    for row in ["Df(0,0)", "Df(0,0)=⟦1,0⟧", "df_((0,0))(1,1)"] {
        says(&format!("{bad}{row}"), "(0, 0) では、写像の微分 Df（フレシェ微分）はありません");
    }
    let good = at("x^(2)y^(2)");
    shows(&format!("{good}Df(0,0)"), r"\begin{pmatrix}0&0\end{pmatrix}");
    says("F(x,y)=(abs(x),y) ; DF(0,0)", "(x, y) = (0, 0) では");
    shows("F(x,y)=(abs(x),y) ; DF(1,0)", r"\begin{pmatrix}1&0\\0&1\end{pmatrix}");
    // どの向きの微分も 0 でも（ガトー微分）、フレシェ微分は無い
    let gateaux = "f(x,y)=@cases(((x^(3)y)/(x^(4)+y^(2))), (x,y)≠(0,0); 0, (x,y)=(0,0)) ; ";
    is(&format!("{gateaux}@lim(t,0) ((f(2t,3t)-f(0,0))/(t))"), 0.0);
    says(&format!("{gateaux}@lim(h,0) ((abs(f(h)-f(0,0)))/(abs(h)))=0"), "成り立たない（偽）: 極限は存在しません");
}

#[test]
fn second_derivatives_of_vector_valued_maps() {
    shows(&format!("{F}D^(2)F(1,2)[(1,1),(1,1)]"), r"\left(2,2\right)");
    shows("F(u,v)=(u^(2)v,sin u) ; D^(2)F(1,2)[(1,1),(1,0)]", r"\left(6,-\sin1\right)");
}

/// 根号・$\sin$・$e^x$ の入った多変数の極限の証明
#[test]
fn limits_by_taylor_order() {
    let l = |vars: &str, body: &str| format!("@mlim(({vars}),({})) ({body})", vec!["0"; vars.split(',').count()].join(","));
    for (vars, body, want) in [
        ("x,y", "(xy)/(sqrt(x^(2)+y^(2)))", "0"),
        ("x,y", "(sin(x^(2)+y^(2)))/(x^(2)+y^(2))", "1"),
        ("x,y", "(1-cos(xy))/(x^(2)+y^(2))", "0"),
        ("x,y", "(sqrt(1+x)-1-((x)/(2)))/(sqrt(x^(2)+y^(2)))", "0"),
        ("x,y", "(sqrt(4x^(2)+4y^(2)))/(abs((x,y)))", "2"),
        ("x,y,z", "(sin(xyz))/(sqrt(x^(2)+y^(2)+z^(2)))", "0"),
    ] {
        shows(&l(vars, body), want);
    }
    for body in ["(x)/(sqrt(x^(2)+y^(2)))", "(abs(x))/(sqrt(x^(2)+y^(2)))", "(sin(x)y)/(x^(2)+y^(4))", "(e^(x+y)-1-x-y)/(x^(2)+y^(2))", "(1)/(sqrt(x^(2)+y^(2)))", "(x^(2)y)/(x^(4)+y^(2))"] {
        let row = l("x,y", body);
        assert_eq!(graph_core::exact_eval(&row, &row, "", &[], "", 0.0).status(), 3, "{row}");
    }
}
