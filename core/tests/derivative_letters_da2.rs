//! 二重数・汎関数の定義の極限・行列のフレシェ微分の定義・決めていない文字を残した値（`core/src/derivatives/ahead.rs` の段）。
//! 名前・式・変数・次元を変えた例で、正しい主張と間違った主張を対にする。答えは手計算

#[path = "common/sets.rs"]
mod sets;

use sets::Sets;

fn kind(defs: &[&str], row: &str) -> String {
    defs.iter().fold(Sets::new(), |s, d| s.def(d)).read(row).unwrap_or_else(|e| format!("誤り: {e}"))
}

/// (上に置いた行, 正しい主張, 間違った主張)
#[track_caller]
fn pairs(rows: &[(&[&str], &str, &str)]) {
    let mut wrong = Vec::new();
    for (defs, yes, no) in rows {
        let (a, b) = (kind(defs, yes), kind(defs, no));
        if !a.contains("成り立つ（真）") {
            wrong.push(format!("真のはず: {} ; {yes}\n    {a}", defs.join(" ; ")));
        }
        if !b.contains("成り立たない（偽）") {
            wrong.push(format!("偽のはず: {} ; {no}\n    {b}", defs.join(" ; ")));
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// 値の行の文に入る言葉
#[track_caller]
fn says(rows: &[(&[&str], &str, &str)]) {
    let wrong: Vec<String> = rows.iter().map(|(d, r, w)| (d, r, w, kind(d, r))).filter(|x| !x.3.contains(x.2)).map(|(d, r, w, k)| format!("{} ; {r}: 「{w}」のはず\n    {k}", d.join(" ; "))).collect();
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

const E: &[&str] = &["{varepsilon} ^(2)=0"];
const RING: &[&str] = &["D=ℝ @gauss({varepsilon}) /( {varepsilon} ^(2))"];

#[test]
fn dual_numbers() {
    pairs(&[
        // tan′ = 1/cos²、(1/x)′ = −1/x²、合成 ln(sin x)′ = cos/sin
        (E, "tan (a+ {varepsilon} )= tan a+(({varepsilon})/(( cos a)^(2)))", "tan (a+ {varepsilon} )= tan a+ {varepsilon} cos a"),
        (RING, "((1)/((1+ {varepsilon} )^(2)))=1-2 {varepsilon}", "((1)/((1+ {varepsilon} )^(2)))=1+2 {varepsilon}"),
        (E, "ln (3+2 {varepsilon} )= ln 3+((2)/(3)) {varepsilon}", "ln (3+2 {varepsilon} )= ln 3+2 {varepsilon}"),
        (E, "sqrt(9+ {varepsilon})=3+(({varepsilon})/(6))", "sqrt(9+ {varepsilon})=3+(({varepsilon})/(3))"),
        // 2^x の微分は 2^x ln 2
        (E, "2^(1+ {varepsilon})=2+2 {varepsilon} ln 2", "2^(1+ {varepsilon})=2+2 {varepsilon}"),
        // 名前の違う文字・関数と、積の微分
        (&["{theta} ^(2)=0", "g(s)=s^(2)", "h(s)= cos s"], "g(a+ {theta} )h(a+ {theta} )=g(a)h(a)+(g'(a)h(a)+g(a)h'(a)) {theta}", "g(a+ {theta} )h(a+ {theta} )=g(a)h(a)+g'(a)h'(a) {theta}"),
        // 3 変数の関数を 1 度に: ∇f·(1,0,2) = yz + 2xy
        (&["{eta} ^(2)=0", "f(x,y,z)=xyz"], "f(a+ {eta} ,b,c+2 {eta} )=abc+(bc+2ab) {eta}", "f(a+ {eta} ,b,c+2 {eta} )=abc+(bc+ab) {eta}"),
        // ε³=0 は 2 階まで: e^ε = 1 + ε + ε²/2
        (&["{varepsilon} ^(3)=0"], "e^( {varepsilon} )=1+ {varepsilon} +(({varepsilon} ^(2))/(2))", "e^( {varepsilon} )=1+ {varepsilon} + {varepsilon} ^(2)"),
        (&["{varepsilon} ^(4)=0"], "((1)/(1- {varepsilon}))=1+ {varepsilon} + {varepsilon} ^(2)+ {varepsilon} ^(3)", "((1)/(1- {varepsilon}))=1+ {varepsilon} + {varepsilon} ^(2)"),
        // 混ざった 2 階: f(a+ε₁+ε₂) の ε₁ε₂ の係数は f″(a)
        (&["{varepsilon}_1^(2)=0", "{varepsilon}_2^(2)=0"], "sin ( {varepsilon}_1+ {varepsilon}_2+a)= sin a+ cos (a)( {varepsilon}_1+ {varepsilon}_2)- sin (a) {varepsilon}_1 {varepsilon}_2", "sin ( {varepsilon}_1+ {varepsilon}_2+a)= sin a+ cos (a)( {varepsilon}_1+ {varepsilon}_2)+ sin (a) {varepsilon}_1 {varepsilon}_2"),
    ]);
    // 微分できない所・割れない元は、値を言わない
    says(&[
        (E, "sqrt({varepsilon})", "存在しません"),
        (E, "ln {varepsilon}", "存在しません"),
        (E, "((1)/(3 {varepsilon}))", "存在しません"),
    ]);
    assert!(kind(E, "abs({varepsilon})").starts_with("誤り"));
    // ε をスライダーにした一覧・決まりの行が無い一覧は、数の文字のまま
    let slider = Sets::new().slider("varepsilon", 0.5).def("y=x");
    assert_eq!(slider.read("2 {varepsilon}"), Sets::new().slider("varepsilon", 0.5).read("2 {varepsilon}"));
    assert!(kind(&[], "(1+ {varepsilon} )^(2)").starts_with("誤り"));
    // 数の a²=0 は a=0 のこと
    assert!(!kind(&["a^(2)=0"], "(1+a)^(2)=1+2a").contains("a² = 0 として"));
}

#[test]
fn functionals_by_definition() {
    let cube: &[&str] = &["J(p)= @int(s,0,2)(p(s)^(3))"];
    let slope: &[&str] = &["A(q)= @int(x,0,1)((q'(x)^(2)+q(x)))"];
    pairs(&[
        // ∫p³ の微分は 3∫p²h
        (cube, "@lim(t,0) ((J(p+th)-J(p))/(t))=3 @int(s,0,2)(p(s)^(2)h(s))", "@lim(t,0) ((J(p+th)-J(p))/(t))=2 @int(s,0,2)(p(s)h(s))"),
        (cube, "{delta} J[p;h]=3 @int(s,0,2)(p(s)^(2)h(s))", "{delta} J[p;h]= @int(s,0,2)(p(s)^(2)h(s))"),
        (cube, "dJ(p)(h)=DJ(p) @gauss(h)", "dJ(p)(h)=2DJ(p) @gauss(h)"),
        (slope, "@at(@diff(t) A(q+tv),t,0) = @int(x,0,1)((2q'(x)v'(x)+v(x)))", "@at(@diff(t) A(q+tv),t,0) = @int(x,0,1)(2q'(x)v'(x))"),
        // フレシェの定義
        (slope, "@lim(v,0) ((abs(A(q+v)-A(q)- @int(x,0,1)((2q'(x)v'(x)+v(x))) ))/(@norm(v)))=0", "@lim(t,0) ((A(q+tv)-A(q))/(t))=0"),
        // 決めた関数: ∫₀² 3s⁴·1 ds = 96/5
        (&["J(p)= @int(s,0,2)(p(s)^(3))", "p(s)=s^(2)", "h(s)=1"], "{delta} J(p,h)=((96)/(5))", "{delta} J(p,h)=((32)/(5))"),
        // 点の値の汎関数
        (&["P(u)=u(0)u(2)"], "DP(u) @gauss(v) =u(0)v(2)+u(2)v(0)", "DP(u) @gauss(v) =u(0)v(2)"),
        (&["P[u]= @int(x,0,1)( sin (u(x)))"], "{delta} P[u;w]= @int(x,0,1)( cos (u(x))w(x))", "{delta} P[u;w]= @int(x,0,1)( sin (u(x))w(x))"),
        // 数の文字 c は関数と読まない
        (&["F(u)= @int(x,0,1)(u(x)^(2))"], "F(cu)=c^(2)F(u)", "F(cu)=cF(u)"),
    ]);
    // ∫|u| は、u=0 では両側の微分が違い、u=1 では ∫h
    let n: &[&str] = &["N(u)= @int(x,0,1)(abs(u(x)))", "u(x)=0", "v(x)=x^(2)"];
    says(&[(n, "DN(u) @gauss(v)", "存在しません"), (n, "@lim(t,0) ((N(u+tv)-N(u))/(t))", "存在しません")]);
    pairs(&[
        (n, "@lim(t,0,1) ((N(u+tv)-N(u))/(t))=((1)/(3))", "@lim(t,0,1) ((N(u+tv)-N(u))/(t))=0"),
        (n, "@lim(t,0,-1) ((N(u+tv)-N(u))/(t))=-((1)/(3))", "@lim(t,0,-1) ((N(u+tv)-N(u))/(t))=((1)/(3))"),
        (&["N(u)= @int(x,0,1)(abs(u(x)))", "u(x)=1", "v(x)=x^(2)"], "DN(u) @gauss(v) =((1)/(3))", "DN(u) @gauss(v) =-((1)/(3))"),
    ]);
}

#[test]
fn matrix_maps_by_definition() {
    let cube: &[&str] = &["g(P)=P^( 3)", "P= ⟦1,1;0,2⟧"];
    let three: &[&str] = &["f(X)=X^( 2)", "X= ⟦1,2,0;0,1,1;1,0,1⟧"];
    pairs(&[
        (cube, "@lim(K,0) ((@norm(g(P+K)-g(P)-(P^( 2)K+PKP+KP^( 2))))/(@norm(K)))=0", "@lim(t,0) ((g(P+tP)-g(P))/(t))=P^( 3)"),
        (three, "@lim(H,0) ((@norm(f(X+H)-f(X)-XH-HX))/(@norm(H)))=0", "@lim(t,0) ((f(X+tX)-f(X))/(t))=X^( 2)"),
        (&["f(X)= @tr (X^( 2))", "X= ⟦1,2;3,4⟧"], "@lim(H,0) ((abs(f(X+H)-f(X)-2 @tr (XH)))/(@norm(H)))=0", "@lim(t,0) ((f(X+tX)-f(X))/(t))=0"),
        // ‖X‖_F² は 2 tr(XᵀH)、‖AX‖_F² は 2 tr(XᵀAᵀAH)
        (&["f(X)= @lpnorm(AX,F) ^(2)"], "Df(X) @gauss(H) =2 @tr (X^(T)A^(T)AH)", "Df(X) @gauss(H) =2 @tr (X^(T)AH)"),
        // 決めていない行列での丸括弧
        (&["f(X)=X^( 2)"], "Df(A)(B)=AB+BA", "Df(A)(B)=2AB"),
        (&["f(X)=X^(-1)"], "df_(A)(B)=-A^(-1)BA^(-1)", "df_(A)(B)=-A^(-2)B"),
    ]);
    // 1 次の部分が合わなければ、極限は無い
    says(&[
        (cube, "@lim(K,0) ((@norm(g(P+K)-g(P)-3P^( 2)K))/(@norm(K)))=0", "存在しません"),
        (three, "@lim(H,0) ((@norm(f(X+H)-f(X)-2XH))/(@norm(H)))", "存在しません"),
    ]);
    says(&[(&[], "⟦a,b;0,a⟧ ^(2)", "a"), (&[], "@lim(h,0) (((b+h)^(3)-b^(3))/(h))", "3b²"), (&[], "@lim(h,0) (( ln (a+h)- ln a)/(h))", "1/a")]);
}

#[test]
fn limits_outside_the_point() {
    let f: &[&str] = &["f(x,y)= @cases(((xy^(3))/(x^(2)+y^(2))), ((x,y)≠(0,0)); 0, ((x,y)=(0,0)))"];
    let g: &[&str] = &["g(p,q)= @cases(((p^(3))/(p^(2)+q^(2))), (p^(2)+q^(2)≠0); 0, (p^(2)+q^(2)=0))"];
    pairs(&[
        (f, "@mlim((x,y),(0,0)) f(x,y)=0", "@mlim((x,y),(0,0)) f(x,y)=1"),
        (f, "@lim(t,0) ((f(ta,tb)-f(0,0))/(t))=0", "@lim(t,0) ((f(ta,tb)-f(0,0))/(t))=a"),
        // g は 1 次同次なので、向き (a,b) の微分は g(a,b)
        (g, "@lim(t,0) ((g(ta,tb)-g(0,0))/(t))=((a^(3))/(a^(2)+b^(2)))", "@lim(t,0) ((g(ta,tb)-g(0,0))/(t))=a"),
        (g, "@at(@dirv((1,2)) g,x,0,y,0) =((1)/(5))", "@at(@dirv((1,2)) g,x,0,y,0) =1"),
    ]);
    // b=0 のときだけ値の違う式を、黙って「真」にしない: f(ta,0)/t = a、ほかは 0
    let line: &[&str] = &["f(x,y)= @cases(x, (y=0); 0, (y≠0))"];
    assert!(kind(line, "@lim(t,0) ((f(ta,tb)-f(0,0))/(t))=0").contains("（偽）"), "{}", kind(line, "@lim(t,0) ((f(ta,tb)-f(0,0))/(t))=0"));
    // 対角線の上だけ違う式は、a=b を見落とさない
    let diagonal: &[&str] = &["f(x,y)= @cases(x, (y=x); 0, (y≠x))"];
    assert!(!kind(diagonal, "@lim(t,0) ((f(ta,tb)-f(0,0))/(t))=0").contains("（真）"));
}

/// 途中の値の名前
#[test]
fn names_of_passing_values() {
    // f = (x²)·e^x の x=1: v3=e, ẇ: 2·e + 1·e = 3e
    let forward: &[&str] = &["v_1=1", "v_2=v_1^(2)", "v_3=e^(v_1)", "w_1=1", "w_2=2v_1w_1", "w_3=v_3w_1", "w_4=w_2v_3+v_2w_3"];
    let dots: &[&str] = &["v_1=1", "v_2=v_1^(2)", "v_3=e^(v_1)", "v_1'=1", "v_2'=2v_1v_1'", "v_3'=v_3v_1'", "v_4'=v_2'v_3+v_2v_3'"];
    pairs(&[(forward, "w_4=3e", "w_4=2e"), (dots, "v_4'=3e", "v_4'=2e")]);
}
