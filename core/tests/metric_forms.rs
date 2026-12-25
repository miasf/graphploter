//! 微分形式の挿入・リー微分・計量・星・余微分（文書 39 の WF4）。文は `latexToText` の出力（LaTeX からの読みは web/src/lib/latexForms.test.ts）。
//! 答えは手計算。真の行には、符号か係数を 1 つ変えた偽の行を対で置く。リー微分は、流れで引き戻して時刻で微分した数とも比べる。

#[path = "common/view.rs"]
mod view;

use graph_core::eval::Params;
use view::Sheet;

const TRUE: &str = "成り立つ（真）";
const FALSE: &str = "成り立たない（偽）";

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

/// 最後の行の右下の式と、数の値
fn answer(rows: &[&str], ps: &[(&str, f64)]) -> (String, Option<f64>) {
    let params: Params = ps.iter().map(|(n, v)| (n.to_string(), num_complex::Complex64::new(*v, 0.0))).collect();
    let mut own = [rows[rows.len() - 1].to_string()];
    let _defs = graph_core::generic::install(&rows.join("\n"), &mut own, &params).unwrap();
    let v = graph_core::equation::eval_constant_with(&own[0], &params).ok().map(|v| v.0);
    (graph_core::exact::evaluate(&own[0], &params).latex, v)
}

fn shown(rows: &[&str]) -> String {
    answer(rows, &[]).0
}

fn is(rows: &[&str], want: f64) {
    let v = answer(rows, &[]).1.unwrap_or_else(|| panic!("{rows:?}: 値が無い"));
    assert!((v - want).abs() < 1e-7 * (1.0 + want.abs()), "{rows:?}: {v} ≠ {want}");
}

/// 前置きの行に 1 行ずつ足して、真の行と偽の行
fn decided(before: &[&str], cases: &[(&str, bool)]) {
    for (row, truth) in cases {
        let rows = [before, &[row]].concat();
        let k = kind(&rows);
        assert!(k.starts_with(if *truth { TRUE } else { FALSE }), "{rows:?}: {k}");
    }
}

const X: &str = "X(x,y)=(-y,x)";
const Y: &str = "Y(x,y)=(x,0)";

// ---- 1. 挿入の書き方・関数の引き戻し ----

#[test]
fn insertion_has_three_notations() {
    let a = "{alpha}=x dy+y^(2) dx";
    for (rows, want) in [
        (&[X, "{i_X}(dx∧dy)"][..], r"-x\,dx-y\,dy"),
        (&[X, "{iota}_(X)(dx∧dy)"], r"-x\,dx-y\,dy"),
        (&[X, "X⌟(dx∧dy)"], r"-x\,dx-y\,dy"),
        (&["v=(2,3)", "v⌟(dx∧dy)"], r"-3\,dx+2\,dy"),
        (&["(2,3)⌟(dx∧dy)"], r"-3\,dx+2\,dy"),
        (&["W(q,p)=(p,-q)", "W⌟(dq∧dp)"], r"q\,dq+p\,dp"),
    ] {
        assert_eq!(shown(rows), want, "{rows:?}");
    }
    decided(&[X, a], &[
        ("{i_X} {alpha} =x^(2)-y^(3)", true),
        ("{i_X} {alpha} =x^(2)+y^(3)", false),
        ("X⌟ {alpha} = {iota}_(X) {alpha}", true),
        ("X⌟ {alpha} =- {iota}_(X) {alpha}", false),
        // 2 回の挿入は 0。入れる順を替えると符号が変わる
        ("X⌟(X⌟(dx∧dy))=0", true),
        ("X⌟(X⌟(dx∧dy))=1", false),
    ]);
    assert!(error(&["{alpha}=x dy", "V⌟ {alpha}"]).contains("ベクトル場として決まっていません"));
}

#[test]
fn the_slot_of_a_field_is_its_own_coordinate() {
    // 引数が座標なら、書いた順でなく名前で合わせる
    assert_eq!(shown(&["T(t,x)=(1,0)", "{iota}_(T)(dt∧dx)"]), "dx");
    assert_eq!(shown(&["T(t,x)=(0,1)", "{iota}_(T)(dt∧dx)"]), "-dt");
}

#[test]
fn functions_are_pulled_back_by_composition() {
    let f = "f(x,y)=x^(2) y";
    let m = "F(u,v)=(u+v,u v)";
    assert_eq!(shown(&[f, m, "F^(∗)f"]), r"uv\left(u+v\right)^{2}");
    decided(&[f, m], &[
        ("F^(∗)f=f∘F", true),
        ("F^(∗)f=f∘F+1", false),
        ("F^(∗)f=(u+v)^(2) u v", true),
        ("F^(∗)f=(u-v)^(2) u v", false),
        ("d(F^(∗)f)=F^(∗)(df)", true),
        ("d(F^(∗)f)=2F^(∗)(df)", false),
        ("F^(∗)(x+y)=u+v+u v", true),
        ("F^(∗)(x+y)=u+v-u v", false),
    ]);
    // 1 変数の f^*(x) と、行列の随伴は、今までの読み
    assert!(!kind(&["f(x)=x^(2)", "f^(∗)(x)"]).contains("微分形式"));
    assert!(kind(&["A=⟦1,2;3,4⟧", "A^(∗)"]).contains("共役転置（随伴）"));
}

// ---- 2. リー微分 ----

#[test]
fn lie_derivatives_of_functions_forms_and_fields() {
    let f = "f(x,y)=x^(2) y";
    let w = "{omega}=x^(2) dy";
    // X f = −y·2xy + x·x²。𝓛_X(x² dy) = −2xy dy + x² dx
    assert_eq!(shown(&[X, w, "{cal_L}_(X) {omega}"]), r"x^{2}\,dx-2xy\,dy");
    decided(&[X, Y, f, w], &[
        ("{cal_L}_(X)f=x^(3)-2x y^(2)", true),
        ("{cal_L}_(X)f=x^(3)+2x y^(2)", false),
        ("{cal_L}_(X)f=df(X)", true),
        ("{cal_L}_(X)(x^(2)+y^(2))=0", true),
        ("{cal_L}_(X)(x^(2)-y^(2))=0", false),
        ("{cal_L}_(X) {cal_L}_(X)x=-x", true),
        ("{cal_L}_(X) {omega} =d( {iota}_(X) {omega} )+ {iota}_(X)(d {omega} )", true),
        ("{cal_L}_(X) {omega} =d( {iota}_(X) {omega} )- {iota}_(X)(d {omega} )", false),
        ("{cal_L}_(X)d {omega} =d {cal_L}_(X) {omega}", true),
        ("{cal_L}_(X)d {omega} =-d {cal_L}_(X) {omega}", false),
        // 回転は面積を変えない。Y は x の向きに伸ばす
        ("{cal_L}_(X)(dx∧dy)=0", true),
        ("{cal_L}_(Y)(dx∧dy)=0", false),
        ("{cal_L}_(Y)(dx∧dy)=dx∧dy", true),
        // [X, Y] = (X·∇)Y − (Y·∇)X = (−y, −x)
        ("[X,Y]=(-y,-x)", true),
        ("[X,Y]=(y,x)", false),
        ("{cal_L}_(X)Y=[X,Y]", true),
        ("{cal_L}_(X)Y=[Y,X]", false),
        ("[X,Y]=-[Y,X]", true),
        ("[X,X]=0", true),
        ("[X,Y]=0", false),
        // 𝓛_{[X,Y]} = 𝓛_X𝓛_Y − 𝓛_Y𝓛_X
        ("{cal_L}_([X,Y]) {omega} = {cal_L}_(X) {cal_L}_(Y) {omega} - {cal_L}_(Y) {cal_L}_(X) {omega}", true),
        ("{cal_L}_([X,Y]) {omega} = {cal_L}_(X) {cal_L}_(Y) {omega} + {cal_L}_(Y) {cal_L}_(X) {omega}", false),
    ]);
}

#[test]
fn lie_rules_hold_for_unknown_functions() {
    let rows = ["X(x,y)=(A(x,y),B(x,y))", "{alpha}=P(x,y) dx+Q(x,y) dy", "{beta}=R(x,y) dx+S(x,y) dy"];
    let last = |row: &str| kind(&[&rows[..], &[row]].concat());
    for row in [
        "{cal_L}_(X)( {alpha} ∧ {beta} )=( {cal_L}_(X) {alpha} )∧ {beta} + {alpha} ∧ {cal_L}_(X) {beta}",
        "{cal_L}_(X)d {alpha} =d {cal_L}_(X) {alpha}",
        "{cal_L}_(X) {alpha} =(A P_(x)+B P_(y)+P A_(x)+Q B_(x)) dx+(A Q_(x)+B Q_(y)+P A_(y)+Q B_(y)) dy",
    ] {
        assert!(last(row).starts_with(TRUE), "{row}: {}", last(row));
    }
    for row in [
        "{cal_L}_(X)( {alpha} ∧ {beta} )=( {cal_L}_(X) {alpha} )∧ {beta} - {alpha} ∧ {cal_L}_(X) {beta}",
        "{cal_L}_(X) {alpha} =(A P_(x)+B P_(y)+P A_(x)-Q B_(x)) dx+(A Q_(x)+B Q_(y)+P A_(y)+Q B_(y)) dy",
    ] {
        assert!(last(row).starts_with("一般には成り立たない"), "{row}: {}", last(row));
    }
}

/// 流れ φ_t（ルンゲ・クッタ）で形式を引き戻した値を、時刻で微分した数と比べる
#[test]
fn a_lie_derivative_is_the_change_along_the_flow() {
    type V = [f64; 2];
    let field = |p: V| -> V { [p[1] + 0.3 * p[0] * p[0], (0.7 * p[0]).sin() - p[1]] };
    let flow = |p: V, t: f64| -> V {
        let (n, mut p) = (20, p);
        let h = t / n as f64;
        let at = |p: V, k: V, s: f64| [p[0] + s * k[0], p[1] + s * k[1]];
        for _ in 0..n {
            let a = field(p);
            let b = field(at(p, a, h / 2.0));
            let c = field(at(p, b, h / 2.0));
            let d = field(at(p, c, h));
            p = [0, 1].map(|i| p[i] + h / 6.0 * (a[i] + 2.0 * b[i] + 2.0 * c[i] + d[i]));
        }
        p
    };
    // α = x²y dx + e^x dy
    let alpha = |p: V, v: V| p[0] * p[0] * p[1] * v[0] + p[0].exp() * v[1];
    let pulled = |p: V, v: V, t: f64| {
        let e = 1e-4;
        let (a, b) = (flow([p[0] + e * v[0], p[1] + e * v[1]], t), flow([p[0] - e * v[0], p[1] - e * v[1]], t));
        alpha(flow(p, t), [(a[0] - b[0]) / (2.0 * e), (a[1] - b[1]) / (2.0 * e)])
    };
    for (p, v) in [([0.4, -0.7], [1.0, 0.0]), ([1.2, 0.5], [0.0, 1.0]), ([-0.8, 0.9], [2.0, -1.0])] {
        let h = 1e-3;
        let slope = (pulled(p, v, h) - pulled(p, v, -h)) / (2.0 * h);
        let row = format!("( {{cal_L}}_(X) {{alpha}} )_(({},{}))(({},{}))", p[0], p[1], v[0], v[1]);
        let got = answer(&["X(x,y)=(y+0.3x^(2),sin(0.7x)-y)", "{alpha}=x^(2) y dx+e^(x) dy", &row], &[]).1.unwrap();
        assert!((got - slope).abs() < 1e-5 * (1.0 + slope.abs()), "{row}: {got} ≠ {slope}");
    }
}

#[test]
fn a_metric_kept_by_a_flow() {
    let g = "g=dx⊗dx+dy⊗dy";
    decided(&[X, Y, g], &[("{cal_L}_(X)g=0", true), ("{cal_L}_(Y)g=0", false), ("{cal_L}_(Y)g=2dx⊗dx", true)]);
    // 上半平面の双曲計量は、横の平行移動と拡大で変わらない
    decided(&["g=((dx^(2)+dy^(2))/(y^(2)))", "S(x,y)=(x,y)", "U(x,y)=(0,1)"], &[("{cal_L}_(S)g=0", true), ("{cal_L}_(U)g=0", false)]);
}

#[test]
fn brackets_are_not_intervals() {
    assert!(error(&[X, "W(x,y,z)=(x,0,1)", "[X,W]"]).contains("成分の数をそろえて"));
    // 数の組の [a,b]・区間は、今までの読み
    assert_eq!(kind(&["a=(1,2)", "b=(3,4)", "[a,b]"]), "点 × 2");
    assert!(!kind(&["A=[0,2]"]).contains("ベクトル場"));
    assert_eq!(kind(&["([0,6],[0,1,2,3,4,5])"]), "点 × 12");
    // 名前を付けた交換子は、画面では集合の印が付いて届く
    for row in ["Z=[X,Y]", "Z=⦃x∣x∈([X,Y])⦄"] {
        assert!(kind(&[X, Y, row]).contains("Z の定義（ベクトル場"), "{}", kind(&[X, Y, row]));
        is(&[X, Y, row, "Z(1,2)·(1,10)"], -12.0);
        decided(&[X, Y, row], &[("[Z,X]=0", false)]);
    }
    assert!(kind(&[X, Y, "[X,Y]"]).starts_with("ベクトル場（(−y, −x)）"));
}

// ---- 3. 計量 ----

#[test]
fn a_metric_can_be_a_matrix_a_tensor_or_a_line_element() {
    // 斜めの計量 dx² + 2dx dy + 2dy²: det = 1、g⁻¹ = (2, −1; −1, 1)。⋆dx = 2dy + dx
    for g in ["g=⟦1,1;1,2⟧", "g=dx⊗dx+dx⊗dy+dy⊗dx+2dy⊗dy", "g=dx^(2)+2dx dy+2dy^(2)", "g=(dx+dy)^(2)+dy^(2)", "ds^(2)=dx^(2)+2dx dy+2dy^(2)"] {
        decided(&[g], &[("⋆dx=dx+2dy", true), ("⋆dx=dx-2dy", false), ("⋆dy=-dx-dy", true), ("⋆dy=dx+dy", false), ("{vol} -dx∧dy=0", true)]);
    }
    // 座標の入った行列・名前つきの計量
    for g in ["g=⟦1,0;0,r^(2)⟧", "g(r,theta)=⟦1,0;0,r^(2)⟧", "ds^(2)=dr^(2)+r^(2) d theta ^(2)"] {
        decided(&[g], &[("⋆dr=r d theta", true), ("⋆dr=-r d theta", false), ("⋆d theta =-((1)/(r)) dr", true), ("⋆d theta =((1)/(r)) dr", false)]);
    }
    // 割る数が 0 になる所は、整理で消えても落とさない
    let hole = "ds^(2)=-(1-((2)/(r))) dt^(2)+((dr^(2))/(1-((2)/(r))))+r^(2) d theta ^(2)+r^(2) sin(theta)^(2) d phi ^(2)";
    decided(&[hole], &[("d⋆(((1)/(r^(2))) dt∧dr)=0", true), ("d⋆(((1)/(r^(3))) dt∧dr)=0", false)]);
    let k = kind(&[hole, "d⋆(((1)/(r^(2))) dt∧dr)=0"]);
    assert!(k.contains("r ≠ 0") && k.contains("sin θ > 0"), "{k}");
    // 決めていない関数の計量: 第 1 基本形式
    assert!(kind(&["g=E(u,v) du^(2)+2F(u,v) du dv+G(u,v) dv^(2)", "{vol}"]).contains("√(|EG−F²|) du∧dv"), "{}", kind(&["g=E(u,v) du^(2)+2F(u,v) du dv+G(u,v) dv^(2)", "{vol}"]));
    decided(&["h=4dx^(2)+dy^(2)"], &[("⋆_(h)dx=((1)/(2)) dy", true), ("⋆_(h)dx=2 dy", false), ("⋆dx=dy", true), ("{vol}_(h)=2dx∧dy", true), ("{vol}_(h)=4dx∧dy", false)]);
    let k = kind(&["ds^(2)=dr^(2)+r^(2) d theta ^(2)"]);
    assert!(k.contains("計量 dr² + r² dθ²") && k.contains("√|det g| = r") && k.contains("r > 0"), "{k}");
    assert!(kind(&["g=⟦1,0;0,r^(2)⟧"]).contains("計量 dr² + r² dθ²"));
}

#[test]
fn standard_metrics_come_from_the_letters() {
    decided(&[], &[
        ("⋆dr=r d theta", true),
        ("⋆dr=d theta", false),
        ("⋆dr=r d theta ∧dz", true),
        ("⋆dr=r dz∧d theta", false),
        // 球座標: |dφ| = 1/(r sin θ)
        ("⋆d phi =((1)/(sin theta )) dr∧d theta", true),
        ("⋆d phi =sin theta dr∧d theta", false),
        ("⋆dr=r^(2) sin theta d theta ∧d phi", true),
        ("⋆dr=r sin theta d theta ∧d phi", false),
    ]);
    // 計量は使ったときだけ書く
    assert!(kind(&["⋆dx=dy"]).contains("計量は標準の dx² + dy²") && kind(&["⋆dx=dy"]).contains("向きは (x, y) の順"));
    assert!(!kind(&["g=2dx^(2)+dy^(2)", "d(x dy)=dx∧dy"]).contains("計量"));
    assert!(!kind(&["g=2dx^(2)+dy^(2)", X, "{cal_L}_(X)(dx∧dy)=0"]).contains("計量"));
    // x だけでは次元が決まらない
    assert!(error(&["⋆dx"]).contains("何次元"));
    assert_eq!(shown(&["f(x,y,z)=x", "⋆df"]), r"dy\wedge dz");
}

#[test]
fn bad_metrics_are_refused() {
    assert!(error(&["g=⟦1,1;1,1⟧", "⋆dx"]).contains("退化"));
    assert!(error(&["g=(dx+dy)^(2)", "⋆dx"]).contains("退化"));
    assert!(error(&["g=⟦1,2;0,1⟧", "⋆dx"]).contains("対称ではない"));
    assert!(error(&["g=dx^(2)+dy^(2)", "⋆dz"]).contains("座標 z"));
    assert!(error(&["⋆_(h)dx"]).contains("h を計量として読めません"));
    // スライダーの今の値で退化する
    assert!(sheet(&["g=dx^(2)+a dy^(2)", "⋆dx"], &[("a", 0.0)]).error(1).contains("退化"));
    assert!(kind_with(&["g=dx^(2)+a dy^(2)", "⋆dx=2dy"], &[("a", 4.0)]).starts_with(TRUE));
    assert!(kind_with(&["g=dx^(2)+a dy^(2)", "⋆dx=4dy"], &[("a", 4.0)]).starts_with(FALSE));
    // 符号の変わる計量: x < 0 でも正しい（⋆⋆ = −sign(x) なので、−1 は x > 0 だけ）
    decided(&["g=x dx^(2)+dy^(2)"], &[("⋆⋆dy=-dy", false)]);
}

// ---- 4. 星・内積・♭・♯ ----

/// 次元 2・3・4 の全部の次数で、α∧⋆β = ⟨α,β⟩ vol と、⋆⋆ の符号
#[test]
fn the_star_satisfies_its_definition_in_every_degree() {
    let forms: [&[&str]; 3] = [
        &["x+y", "x dy+y^(2) dx", "x y dx∧dy"],
        &["x z", "x dy+y^(2) dx-dz", "x y dx∧dy+z dy∧dz-x dx∧dz", "(x+z) dx∧dy∧dz"],
        &["x w", "x dy+y^(2) dx-dz+w dw", "x y dx∧dy+z dy∧dw-x dx∧dz", "z dx∧dy∧dz-x dy∧dz∧dw", "(x+w) dx∧dy∧dz∧dw"],
    ];
    let others: [&[&str]; 3] = [
        &["x", "dx-3x dy", "2dx∧dy"],
        &["y", "z dx-3x dy+dz", "dx∧dy-y dy∧dz", "y dx∧dy∧dz"],
        &["y", "z dx-3x dy+dw", "3dx∧dy-y dy∧dz+dz∧dw", "y dx∧dy∧dz+dx∧dy∧dw", "dx∧dy∧dz∧dw"],
    ];
    // 標準・斜め・符号が正でないもの
    let metrics: [[&str; 3]; 3] = [
        ["g=⟦1,0;0,1⟧", "g=⟦2,1;1,3⟧", "g=⟦-1,0;0,1⟧"],
        ["g=⟦1,0,0;0,1,0;0,0,1⟧", "g=⟦2,1,0;1,3,1;0,1,1⟧", "g=⟦-1,0,0;0,1,0;0,0,4⟧"],
        ["g=⟦1,0,0,0;0,1,0,0;0,0,1,0;0,0,0,1⟧", "g=⟦2,1,0,0;1,3,0,0;0,0,1,0;0,0,0,2⟧", "g=⟦-1,0,0,0;0,1,0,0;0,0,1,0;0,0,0,1⟧"],
    ];
    for d in 0..3 {
        let n = d + 2;
        for (m, g) in metrics[d].iter().enumerate() {
            for (k, (a, b)) in forms[d].iter().zip(others[d]).enumerate() {
                let row = format!("({a})∧⋆({b})=@dot({a},{b}) {{vol}}_(g)");
                let lie = format!("({a})∧⋆({b})=-@dot({a},{b}) {{vol}}_(g)");
                if k > 0 {
                    decided(&[g], &[(&row, true), (&lie, false)]);
                }
                let sign = if (k * (n - k)) % 2 == 1 { -1 } else { 1 } * if m == 2 { -1 } else { 1 };
                let twice = |s: i32| format!("⋆⋆({a})={}({a})", if s < 0 { "-" } else { "" });
                decided(&[g], &[(&twice(sign), true), (&twice(-sign), false)]);
            }
        }
    }
}

#[test]
fn inner_products_and_lengths() {
    let a = ["{alpha}=3dx+4dy", "{beta}=x dx"];
    let rows = |last: &'static str| [a[0], a[1], last];
    decided(&a, &[("@dot({alpha},{beta})=3x", true), ("@dot({alpha},{beta})=4x", false), ("@norm({alpha})=5", true), ("@norm({alpha})=7", false)]);
    decided(&["g=4dx^(2)+dy^(2)", a[0], a[1]], &[("@dot({alpha},{beta})=((3)/(4)) x", true), ("@dot({alpha},{beta})=12x", false)]);
    // 2 次の形式の内積は、小行列式
    decided(&["g=4dx^(2)+dy^(2)"], &[("@dot(dx∧dy,dx∧dy)=((1)/(4))", true), ("@dot(dx∧dy,dx∧dy)=4", false)]);
    assert!(kind_with(&["@norm(3h dx+4h dy)=5abs(h)"], &[("h", -2.0)]).starts_with(TRUE));
    assert!(error(&rows("@dot({alpha},d {beta})")).contains("同じ次数"));
}

#[test]
fn flats_and_sharps_depend_on_the_metric() {
    let f = "f(x,y)=x^(2) y";
    assert_eq!(shown(&[X, "X^(♭)"]), r"-y\,dx+x\,dy");
    assert_eq!(shown(&[X, "g=4dx^(2)+dy^(2)", "X^(♭)"]), r"-4y\,dx+x\,dy");
    decided(&[f, "g=4dx^(2)+dy^(2)"], &[("(df)^(♯)=((x y)/(2),x^(2))", true), ("(df)^(♯)=(2x y,x^(2))", false)]);
    decided(&[X, Y, f, "g=4dx^(2)+2dx dy+dy^(2)", "{alpha}=y dx+dy"], &[
        ("(X^(♭))^(♯)=X", true),
        ("(X^(♭))^(♯)=2X", false),
        ("( {alpha} ^(♯))^(♭)= {alpha}", true),
        ("( {alpha} ^(♯))^(♭)=- {alpha}", false),
        ("X^(♭)(Y)=@dot(X,Y)", true),
        ("X^(♭)(Y)=-@dot(X,Y)", false),
        ("{alpha} (X)=@dot({alpha} ^(♯),X)", true),
    ]);
    // 数のベクトルの ⟨X,Y⟩ だけの行は、今までの内積
    assert!(!kind(&[X, Y, "@dot(X,Y)"]).contains("計量"));
}

// ---- 5. 余微分・ラプラス ----

#[test]
fn the_operators_of_vector_calculus_agree() {
    let (f, p, q) = ("f(x,y,z)=x^(2) y+sin z", "X(x,y,z)=(y z,x^(2),x y+z^(2))", "V(x,y)=(x^(2),x y)");
    decided(&[f, p], &[
        ("@grad f=(df)^(♯)", true),
        ("@grad f=-(df)^(♯)", false),
        ("@rot X=(⋆dX^(♭))^(♯)", true),
        ("@rot X=-(⋆dX^(♭))^(♯)", false),
        ("@div X=⋆d⋆X^(♭)", true),
        ("@div X=-⋆d⋆X^(♭)", false),
        ("@div X=- {delta} X^(♭)", true),
        ("@div X= {delta} X^(♭)", false),
        ("@lap f=- {delta} df", true),
        ("@lap f= {delta} df", false),
        ("@lap f=⋆d⋆df", true),
        ("@fdiff(H) f=-@lap f", true),
        ("@fdiff(H) f=@lap f", false),
    ]);
    decided(&[q], &[("@div V=⋆d⋆V^(♭)", true), ("@div V=⋆d⋆V^(♭)+1", false), ("@rot V=⋆dV^(♭)", true), ("@rot V=-⋆dV^(♭)", false)]);
}

#[test]
fn the_polar_laplacian() {
    let f = "f(r,theta)=r^(3) cos(2 theta)+r";
    let own = "((1)/(r)) @diff(r)(r @diff(r) f)+((1)/(r^(2))) @diff(theta,2) f";
    decided(&[f], &[
        (&format!("@lap f={own}"), true),
        (&format!("@lap f={}", own.replace(")+((1)/(r^", ")-((1)/(r^")), false),
        ("@lap f=⋆d⋆df", true),
        ("@lap f=-⋆d⋆df", false),
        // Δ(r³ cos 2θ) = (9 − 4) r cos 2θ、Δr = 1/r
        ("@lap f=5r cos(2 theta)+((1)/(r))", true),
        ("@lap f=9r cos(2 theta)+((1)/(r))", false),
    ]);
    // x, y の Δ は、今までの道
    assert!(!kind(&["f(x,y)=x^(2)", "@lap f=2"]).contains("計量"));
    // 基底の決め方で変わる成分は、黙って計算しない
    assert!(error(&["f(r,theta)=r^(2)", "@grad f=(df)^(♯)"]).contains("∇ は座標 x, y, z の演算"));
}

#[test]
fn the_codifferential_follows_its_definition() {
    // δ = (−1)^{n(k+1)+1} ⋆d⋆ を、次元と次数ごとに
    decided(&["{alpha}=x^(2) dx+x y dy"], &[("{delta} {alpha} =-⋆d⋆ {alpha}", true), ("{delta} {alpha} =⋆d⋆ {alpha}", false), ("{delta} {alpha} =-3x", true), ("{delta} {alpha} =3x", false)]);
    decided(&["{beta}=x y dx∧dy"], &[("{delta} {beta} =-⋆d⋆ {beta}", true), ("{delta} {beta} =⋆d⋆ {beta}", false)]);
    decided(&["{beta}=x z dx∧dy"], &[("{delta} {beta} =⋆d⋆ {beta}", true), ("{delta} {beta} =-⋆d⋆ {beta}", false), ("{delta} {delta} {beta} =0", true)]);
    decided(&["{alpha}=x^(2) y dx+z^(3) dy"], &[
        ("@fdiff(H) {alpha} =d {delta} {alpha} + {delta} d {alpha}", true),
        ("@fdiff(H) {alpha} =d {delta} {alpha} - {delta} d {alpha}", false),
        // 直交座標では、成分ごとの −Δ
        ("@fdiff(H) {alpha} =-2y dx-6z dy", true),
        ("@fdiff(H) {alpha} =2y dx+6z dy", false),
    ]);
    let k = kind(&["{alpha}=x^(2) dx+y dy", "{delta} {alpha}"]);
    assert!(k.contains("δ = (−1)^(n(k+1)+1) ⋆d⋆"), "{k}");
    // ディラックのデルタ・クロネッカーのデルタ・変分は、今までの読み
    assert!(!sheet(&["dirac (x)"], &[]).read(0).is_ok_and(|l| l.kind.contains("微分形式")));
    assert!(kind_with(&["{delta} x"], &[("delta", 2.0)]) != kind(&["{alpha}=x dx+y dy", "{delta} {alpha}"]));
}

// ---- 6. マクスウェルの方程式 ----

#[test]
fn maxwell_in_forms_and_in_components() {
    let g = "ds^(2)=-dt^(2)+dx^(2)+dy^(2)+dz^(2)";
    // F = E∧dt + B。E = (A, B, C)、B = (P, Q, R)
    let f = "F=(A(t,x,y,z) dx+B(t,x,y,z) dy+C(t,x,y,z) dz)∧dt+P(t,x,y,z) dy∧dz+Q(t,x,y,z) dz∧dx+R(t,x,y,z) dx∧dy";
    let row = |r: &str| kind(&[g, f, r]);
    // dF = div B・rot E + ∂B/∂t
    let own = "dF=(P_(x)+Q_(y)+R_(z)) dx∧dy∧dz+(C_(y)-B_(z)+P_(t)) dt∧dy∧dz+(A_(z)-C_(x)+Q_(t)) dt∧dz∧dx+(B_(x)-A_(y)+R_(t)) dt∧dx∧dy";
    assert!(row(own).starts_with(TRUE), "{}", row(own));
    assert!(!row(own).contains("計量"));
    let bad = own.replace("+P_(t)", "-P_(t)");
    assert!(row(&bad).starts_with("一般には成り立たない"), "{}", row(&bad));
    // d⋆F = div E・rot B − ∂E/∂t
    let star = "d⋆F=(A_(x)+B_(y)+C_(z)) dx∧dy∧dz-(R_(y)-Q_(z)-A_(t)) dt∧dy∧dz-(P_(z)-R_(x)-B_(t)) dt∧dz∧dx-(Q_(x)-P_(y)-C_(t)) dt∧dx∧dy";
    let k = row(star);
    assert!(k.starts_with(TRUE) && k.contains("計量は −dt² + dx² + dy² + dz²") && k.contains("向きは (t, x, y, z)"), "{k}");
    assert!(row(&star.replace("-A_(t)", "+A_(t)")).starts_with("一般には成り立たない"));
    // 進む波は、わき出しの無い方程式を満たす。磁場の向きを裏返すと満たさない
    decided(&[g, "F=cos(x-t) dy∧dt+cos(x-t) dx∧dy"], &[("dF=0", true), ("d⋆F=0", true)]);
    decided(&[g, "F=cos(x-t) dy∧dt-cos(x-t) dx∧dy"], &[("dF=0", false), ("d⋆F=0", false)]);
    // 電荷の密度 J = ρ dt の向き: E = (x, 0, 0) なら div E = 1、⋆dt = −dx∧dy∧dz
    decided(&[g, "F=x dx∧dt", "J=-dt"], &[("d⋆F=⋆J", true), ("d⋆F=-⋆J", false)]);
}

// ---- 記号の見分け・組み合わせ ----

#[test]
fn a_star_is_not_a_product_beside_a_form() {
    // 右だけに形式があれば星。前は、黙って積と読んでいた
    assert_eq!(shown(&["x⋆dy"]), r"-x\,dx");
    assert_eq!(shown(&["{alpha}=x dy", "2⋆ {alpha}"]), r"-2x\,dx");
    // * は、左に掛ける相手があれば積
    assert_eq!(shown(&["2*(x dy)"]), r"2x\,dy");
    assert_eq!(shown(&["{alpha}=x dy", "* {alpha}"]), r"-x\,dx");
    decided(&["{alpha}=x dy", "{beta}=dy"], &[("{alpha} ∧* {beta} =x dx∧dy", true), ("{alpha} ∧* {beta} =-x dx∧dy", false)]);
    assert!(error(&["{alpha}=x dy", "{alpha} ⋆ {alpha}"]).contains('∧'));
    // 決めた演算の ⋆・数の ⋆ は、今までどおり
    is(&["x⋆y=x+2y", "3⋆4"], 11.0);
    assert_eq!(answer(&["a⋆b"], &[("a", 3.0), ("b", 4.0)]).1, Some(12.0));
}

#[test]
fn results_can_be_named_and_reused() {
    let f = "f(x,y)=x^(2) y";
    is(&[X, f, "h={cal_L}_(X)f", "h(1,2)"], -7.0);
    // 使う行が先でもよい
    is(&["h={cal_L}_(X)f", X, f, "h(1,2)"], -7.0);
    is(&[f, "g=4dx^(2)+dy^(2)", "V=(df)^(♯)", "V(1,2)·(1,0)"], 1.0);
    decided(&[X, f, "V=(df)^(♯)", "W=[V,X]"], &[("[V,X]=W", true), ("[X,V]=W", false), ("W(1,1)=(0,0)", false)]);
    decided(&[X, "{alpha}=x dy", "{beta}={cal_L}_(X) {alpha}"], &[("d {beta} =0", true), ("{beta} =x dx-y dy", true), ("{beta} =x dx+y dy", false)]);
    // 星を積分する: 流れ X=(x,y) が円を横切る量は 2π
    is(&["S(x,y)=(x,y)", "C=⦃(x,y)∣x^(2)+y^(2)=1⦄", "@intset((x,y),(x,y)∈C; {form})(⋆S^(♭))"], std::f64::consts::TAU);
    // 自分で決めた演算に渡す
    decided(&[X, "{alpha}=x dy", "L(V,A)=d( {iota}_(V)A)+ {iota}_(V)(dA)"], &[("L(X, {alpha} )= {cal_L}_(X) {alpha}", true), ("L(X, {alpha} )=- {cal_L}_(X) {alpha}", false)]);
    assert!(kind(&[X, f, "z={cal_L}_(X)f"]).starts_with("z = f(x, y)"));
}

/// 計量のスライダーを動かしても、係数をじかに書いた行と同じだけしか、描く GLSL を組み立て直さない（a = 1/2 のような値で式を縮めるのは、今までの行も同じ）
#[test]
fn sliders_do_not_rebuild_the_shader() {
    let glsl = |rows: &[&str], a: f64| sheet(rows, &[("a", a)]).mesh(rows.len() - 1).gpu2d_glsl();
    let forms = ["f(x,y)=x^(2) y", "g=dx^(2)+a dy^(2)", "z=⋆(df∧⋆df)"];
    let plain = ["z=4x^(2)y^(2)+((x^(4))/(a))"];
    for a in [0.5, 0.7, 1.0, 1.7, 3.0] {
        assert!(glsl(&forms, a) == glsl(&forms, 0.3) || glsl(&plain, a) != glsl(&plain, 0.3), "a = {a} で GLSL が変わる");
    }
}

/// 計量の名前つきの内積・♭・♯・長さ。標準の計量 g と、名前の行 h で答えが変わる
#[test]
fn products_and_flats_of_a_named_metric() {
    let h = "h=dx^(2)+4dy^(2)";
    let k = "k=9dx^(2)+dy^(2)";
    let x = "X(x,y)=(y,x)";
    decided(
        &[h, k, x, "{omega}=x dx+y dy", "Y(x,y)=(1,1)"],
        &[
            ("@dot(dx,dx)_(h)=1", true),
            ("@dot(dx,dx)_(k)=((1)/(9))", true),
            ("@dot(dy,dy)_(h)=((1)/(4))", true),
            ("@dot(dy,dy)_(k)=1", true),
            ("@dot(dy,dy)_(h)=1", false),
            ("@dot(dy,dy)_(k)=((1)/(4))", false),
            ("@dot(dy,dy)=1", true),
            ("@dot({omega},{omega})_(h)=x^(2)+((y^(2))/(4))", true),
            ("@dot({omega},{omega})_(h)=x^(2)+y^(2)", false),
            ("X^(♭_(h))=y dx+4x dy", true),
            ("X^(♭_(k))=9y dx+x dy", true),
            ("X^(♭_(h))=y dx+x dy", false),
            ("X^(♭)=y dx+x dy", true),
            ("X^(♭_(h))=X^(♭_(k))", false),
            ("@dot(X,Y)_(h)=y+4x", true),
            ("@dot(X,Y)_(h)=y+x", false),
            ("dx∧dy=2@dot(dy,dy)_(k)dx∧dy", false),
            ("({omega}^(♯_(h)))^(♭_(h))={omega}", true),
            ("({omega}^(♯_(h)))^(♭_(k))={omega}", false),
            ("(dx∧dy)∧1=2@dot(dx∧dy,dx∧dy)_(h){vol}_(h)", true),
            ("{omega}∧⋆_(h){omega}=@dot({omega},{omega})_(h){vol}_(h)", true),
            ("{omega}∧⋆_(h){omega}=@dot({omega},{omega}){vol}_(h)", false),
        ],
    );
    // ベクトル (0, 1/4) と (0, 1)
    let shown = |rows: &[&str]| Sheet::new(rows).kind(rows.len() - 1);
    let (a, b) = (shown(&[h, k, "(dy)^(♯_(h))"]), shown(&[h, k, "(dy)^(♯_(k))"]));
    assert!(a.contains("1/4") && !b.contains("1/4"), "{a}\n{b}");
    assert!(shown(&[h, "@lpnorm(2dy,h)"]).contains('1'), "{}", shown(&[h, "@lpnorm(2dy,h)"]));
    // 数だけのベクトル: 1·3 + 4·2·4 = 35
    assert!(shown(&[h, "@dot((1,2),(3,4))_(h)"]).contains("35"), "{}", shown(&[h, "@dot((1,2),(3,4))_(h)"]));
    // 計量の行が無い・退化
    assert!(error(&["@dot(dx,dx)_(h)"]).contains("h を計量として読めません"));
}
