//! ベクトル解析の行（文書 36 の RG2）: 範囲に等式をじかに書いた積分・微分形式・未定乗数・偏微分の文・y 以外の名前の境界値の行。
//! 文は `latexToText` の出力（LaTeX からの読みは web/src/lib/latexVectorCalculus.test.ts）。答えは手計算。

#[path = "common/view.rs"]
mod view;

use graph_core::equation::Plot;
use graph_core::eval::Params;
use std::f64::consts::PI;
use view::Sheet;

fn params(ps: &[(&str, f64)]) -> Params {
    ps.iter().map(|(n, v)| (n.to_string(), num_complex::Complex64::new(*v, 0.0))).collect()
}

/// 最後の行の値（今の道）と、厳密値の道の LaTeX
fn value(rows: &[&str], ps: &[(&str, f64)]) -> (Result<f64, String>, String) {
    let params = params(ps);
    let mut own = [rows[rows.len() - 1].to_string()];
    let _defs = graph_core::generic::install(&rows.join("\n"), &mut own, &params).unwrap();
    let v = graph_core::equation::eval_constant_with(&own[0], &params).map(|v| v.0);
    (v, graph_core::exact::evaluate(&own[0], &params).latex)
}

fn is(rows: &[&str], want: f64, exact: &str) {
    let (v, latex) = value(rows, &[]);
    let v = v.unwrap_or_else(|e| panic!("{rows:?}: {e}"));
    assert!((v - want).abs() < 1e-6 * (1.0 + want.abs()), "{rows:?}: {v} ≠ {want}");
    assert_eq!(latex, exact, "{rows:?}");
}

fn kind(rows: &[&str]) -> String {
    Sheet::new(rows).kind(rows.len() - 1)
}

fn error(rows: &[&str]) -> String {
    match Sheet::new(rows).read(rows.len() - 1) {
        Ok(l) => panic!("{rows:?} が読めた: {}", l.kind),
        Err(e) => e,
    }
}

const TRUE: &str = "成り立つ（真）";
const FALSE: &str = "成り立たない（偽）";

// ---- 1. 範囲に等式をじかに ----

#[test]
fn a_named_curve_and_the_equation_itself_agree() {
    // 円・ずらした円・楕円・放物線: 名前を付けた行と同じ値、同じ厳密値
    for (set, f, want, exact) in [
        ("x^(2)+y^(2)=1", "( @intset((x,y),R; {d_x})(-y) + @intset((x,y),R; {d_y})(x) )", 2.0 * PI, r"2\pi"),
        ("x^(2)+y^(2)=9", "( @intset((x,y),R; {d_x})(-y) + @intset((x,y),R; {d_y})(x) )", 18.0 * PI, r"18\pi"),
        // 原点を囲まない円（厳密値の道は、まだ出せない）
        ("(x-3)^(2)+y^(2)=1", "( @intset((x,y),R; {d_x})(-((y)/(x^(2)+y^(2)))) + @intset((x,y),R; {d_y})(((x)/(x^(2)+y^(2)))) )", 0.0, ""),
        ("((x^(2))/(4))+y^(2)=1", "@intset((x,y),R; {d_y})(x)", 2.0 * PI, r"2\pi"),
        ("x^(2)+y^(2)=1", "@intset((x,y),R; {d_s})(x^(2))", PI, r"\pi"),
    ] {
        is(&[&f.replace('R', set)], want, exact);
        is(&[&format!("C=⦃(x,y)∣{set}⦄"), &f.replace('R', "(x,y)∈C")], want, exact);
    }
    // 球面: ∬ z² dS = 4π/3
    is(&["@intset((x,y,z),x^(2)+y^(2)+z^(2)=1; {d_S})(z^(2))"], 4.0 * PI / 3.0, r"\frac{4\pi}{3}");
    is(&["S=⦃(x,y,z)∣x^(2)+y^(2)+z^(2)=1⦄", "@intset((x,y,z),(x,y,z)∈S; {d_S})(z^(2))"], 4.0 * PI / 3.0, r"\frac{4\pi}{3}");
}

#[test]
fn a_curve_close_to_a_pole_keeps_its_value() {
    // 半径 1 の円 (x−a)² + y² = 1 と原点の渦: 囲めば 2π、離れれば 0。a が ±1 のすぐ近くでも
    for (a, want) in [(0.0, 2.0 * PI), (0.96, 2.0 * PI), (-0.99, 2.0 * PI), (0.999, 2.0 * PI), (1.04, 0.0), (-1.01, 0.0), (1.001, 0.0), (3.0, 0.0)] {
        let r = format!("(x-({a}))^(2)+y^(2)=1");
        let row = format!("( @intset((x,y),{r}; {{d_x}})(-((y)/(x^(2)+y^(2)))) + @intset((x,y),{r}; {{d_y}})(((x)/(x^(2)+y^(2)))) )");
        let v = value(&[&row], &[]).0.unwrap();
        assert!((v - want).abs() < 1e-9, "a = {a}: {v}");
    }
    // 1/r を弧長で: 原点から 0.01 離れた所を通る半径 1 の円
    let v = value(&["@intset((x,y),(x-1.01)^(2)+y^(2)=1; {d_s})(((1)/(sqrt(x^(2)+y^(2)))))"], &[]).0.unwrap();
    // ∫ dθ/√(1 + a² + 2a cos θ) = 4/(1+a) K(m)、m = 4a/(1+a)²（ここでは台形則 10⁶ 点の値と比べる）
    let n = 1_000_000;
    let direct: f64 = (0..n).map(|k| 2.0 * PI / n as f64 / (1.0 + 1.01f64 * 1.01 + 2.02 * (2.0 * PI * (k as f64 + 0.5) / n as f64).cos()).sqrt()).sum();
    assert!((v - direct).abs() < 1e-8, "{v} ≠ {direct}");
}

// ---- 3. 微分形式 ----

#[test]
fn wedge_products_follow_the_signs() {
    for (rows, want) in [
        (vec!["(dx+dy)∧(dx-dy)"], "2 次の微分形式 −2 dx∧dy"),
        (vec!["(dx-dy)∧(dx+dy)"], "2 次の微分形式 2 dx∧dy"),
        (vec!["dx∧dx"], "2 次の微分形式 0"),
        (vec!["dy∧dx"], "2 次の微分形式 −dx∧dy"),
        (vec!["dz∧dx∧dy"], "3 次の微分形式 dx∧dy∧dz"),
        (vec!["dz∧dy∧dx"], "3 次の微分形式 −dx∧dy∧dz"),
        (vec!["{omega}=x dy-y dx", "d {omega}"], "2 次の微分形式 2 dx∧dy"),
        (vec!["{eta}=x dx+y dy", "d {eta}"], "2 次の微分形式 0"),
        (vec!["{omega}=x dy-y dx", "{omega}∧{omega}"], "2 次の微分形式 0"),
        (vec!["{alpha}=2 dx", "{beta}=3 dy", "{beta}∧{alpha}"], "2 次の微分形式 −6 dx∧dy"),
    ] {
        assert_eq!(kind(&rows), want, "{rows:?}");
    }
}

#[test]
fn a_scalar_function_in_front_and_the_exterior_derivative() {
    for (rows, want) in [
        (vec!["f(x,y)=x^(2)y", "df"], r"2xy\,dx+x^{2}\,dy"),
        (vec!["f(x,y)=x^(2)y", "d(f)"], r"2xy\,dx+x^{2}\,dy"),
        (vec!["f(x,y)=x^(2)y", "f dx∧dy"], r"x^{2}y\,dx\wedge dy"),
        (vec!["f(x,y)=x^(2)y", "{omega}=f dx+dy", "d {omega}"], r"-x^{2}\,dx\wedge dy"),
        (vec!["sigma=x dy∧dz+y dz∧dx+z dx∧dy", "d sigma"], r"3\,dx\wedge dy\wedge dz"),
        (vec!["{omega}=x dy-y dx"], r"-y\,dx+x\,dy"),
        (vec!["{omega}=x dy-y dx", "{omega}"], r"-y\,dx+x\,dy"),
        (vec!["{omega}=x dy-y dx", "(({omega})/(2))"], r"-\frac{y}{2}\,dx+\frac{x}{2}\,dy"),
        // 極座標: d(r cos θ)
        (vec!["d(r cos theta)"], r"\cos {\theta}\,dr-r\sin {\theta}\,d\theta"),
    ] {
        assert_eq!(value(&rows, &[]).1, want, "{rows:?}");
    }
    // スライダーの文字は文字のまま
    assert_eq!(value(&["{omega}=a x dy", "d {omega}"], &[("a", 2.5)]).1, r"a\,dx\wedge dy");
}

#[test]
fn equations_of_forms_are_decided() {
    let angle = "{eta}=((x dy-y dx)/(x^(2)+y^(2)))";
    let w = "{omega}=x dy-y dx";
    for (rows, truth) in [
        (vec![w, "d(d {omega})=0"], TRUE),
        (vec!["f(x,y)=e^(x) sin y", "d(df)=0"], TRUE),
        (vec!["sigma=x y z dx", "d(d sigma)=0"], TRUE),
        (vec![angle, "d {eta}=0"], TRUE),
        (vec![w, "d {omega}=2 dx∧dy"], TRUE),
        (vec!["{alpha}=y dx", "{beta}=x dz", "{alpha}∧{beta}=-{beta}∧{alpha}"], TRUE),
        (vec!["dx∧dy=-dy∧dx"], TRUE),
        (vec![w, "d {omega}=0"], FALSE),
        (vec!["f(x,y)=e^(x) sin y", "df=0"], FALSE),
        (vec!["sigma=x y z dx", "d sigma=0"], FALSE),
        (vec![angle, "{eta}=0"], FALSE),
        (vec![w, "d {omega}=2 dy∧dx"], FALSE),
        (vec!["{alpha}=y dx", "{beta}=x dz", "{alpha}∧{beta}={beta}∧{alpha}"], FALSE),
        (vec!["dx∧dy=dy∧dx"], FALSE),
        // 次数が違う
        (vec![w, "d {omega}={omega}"], FALSE),
    ] {
        let k = kind(&rows);
        assert!(k.starts_with(truth), "{rows:?}: {k}");
    }
}

#[test]
fn integrals_of_forms_and_stokes() {
    let d = "D=⦃(x,y)∣x^(2)+y^(2)<=1⦄";
    let w = "{omega}=x dy-y dx";
    let over = |s: &str, b: &str| format!("@intset((x,y),(x,y)∈{s}; {{form}})({b})");
    is(&[d, w, &over("D", "d {omega}")], 2.0 * PI, r"2\pi");
    let (v, _) = value(&[d, w, &over("∂(D)", "{omega}")], &[]);
    assert!((v.unwrap() - 2.0 * PI).abs() < 1e-6);
    // ω を変えた: ω = x² dy は d ω = 2x dx∧dy で 0、ω = x³ dy は ∬3x² = 3π/4
    is(&[d, "{omega}=x^(3) dy", &over("D", "d {omega}")], 0.75 * PI, r"\frac{3\pi}{4}");
    // 半円 θ: 0 → π
    is(&["C=⦃( cos t, sin t)∣0<=t<= pi⦄", w, &over("C", "{omega}")], PI, r"\pi");
    is(&["C=⦃( cos t, sin t)∣0<=t<= pi⦄", w, "@intset((x,y),(x,y)∈C; {form},{rev})({omega})"], -PI, r"-\pi");
    // 球面の上の 2 次の形式と、球の中の 3 次の形式（ガウス）
    let s = "S=⦃(x,y,z)∣x^(2)+y^(2)+z^(2)=1⦄";
    let v = "V=⦃(x,y,z)∣x^(2)+y^(2)+z^(2)<=1⦄";
    is(&[s, &over("S", "x dy∧dz+y dz∧dx+z dx∧dy")], 4.0 * PI, r"4\pi");
    is(&[s, &over("S", "x dz∧dy")], -4.0 * PI / 3.0, r"-\frac{4\pi}{3}");
    is(&[v, "sigma=x dy∧dz", "@intset((x,y,z),(x,y,z)∈V; {d_sigma})(1)"], 4.0 * PI / 3.0, r"\frac{4\pi}{3}");
    // 名前の無い範囲・平面の向き
    is(&["@intset((x,y),0<=x<=1, 0<=y<=2; {form})(x dy∧dx)"], -1.0, "-1");
    // 形式でないものは、今までと同じ案内
    assert!(error(&["C=⦃(x,y)∣x^(2)+y^(2)=1⦄", "@intset((x,y),(x,y)∈C; {form})({omega})"]).starts_with("積分の変数を dx のように"));
}

#[test]
fn stokes_as_an_equation() {
    let d = "D=⦃(x,y)∣x^(2)+y^(2)<=1⦄";
    let w = "{omega}=x dy-y dx";
    let k = kind(&[d, w, "@intset((x,y),(x,y)∈D; {form})(d {omega}) = @intset((x,y),(x,y)∈∂(D); {form})({omega})"]);
    assert!(k.starts_with(TRUE), "{k}");
    let k = kind(&[d, w, "@intset((x,y),(x,y)∈D; {form})(d {omega}) =2 @intset((x,y),(x,y)∈∂(D); {form})({omega})"]);
    assert!(k.starts_with(FALSE), "{k}");
}

#[test]
fn vectors_wedge_to_an_area_or_three_components() {
    is(&["u=(1,2)", "v=(3,1)", "u∧v"], -5.0, "-5");
    is(&["u=(1,2)", "v=(3,1)", "v∧u"], 5.0, "5");
    is(&["a=(2,0)", "b=(1,3)", "2a∧b"], 12.0, "12");
    is(&["(1,2)∧(3,1)"], -5.0, "-5");
    is(&["u=(1,2)", "v=(3,1)", "(u+v)∧v"], -5.0, "-5");
    assert_eq!(value(&["u=(1,2,3)", "v=(0,1,1)", "u∧v"], &[]).1, r"\left(-1,-1,1\right)");
    assert!(kind(&["u=(1,2)", "v=(3,1)", "u∧v=-v∧u"]).starts_with(TRUE));
    assert!(kind(&["u=(1,2)", "v=(3,1)", "u∧v=v∧u"]).starts_with(FALSE));
}

#[test]
fn wedge_between_statements_is_still_and() {
    assert_eq!(kind(&["p∧q"]), "命題論理の式（変数 p, q）");
    assert!(kind(&["x>0∧y>0"]).starts_with("不等式の領域"));
    // d がスライダーなら、d x は積
    let s = Sheet::new(&["y=d x"]).param("d", 2.0);
    assert!(s.kind(0).starts_with("y = f(x"), "{}", s.kind(0));
    // 0・1 の値の演算
    assert_eq!(value(&["f(x,y)=x∧y", "f(1,1)"], &[]).0, Ok(1.0));
}

#[test]
fn a_form_row_draws_its_coefficients() {
    // 平面の 1 次は矢印の場、数だけの係数でも点にしない
    let l = Sheet::new(&["{omega}=x dy-y dx"]).read(0).unwrap();
    assert!(matches!(l.plot, Plot::Field { .. }) || l.kind.contains("ベクトル場"), "{}", l.kind);
    assert_eq!(l.def.as_deref(), Some("omega"));
    assert_eq!(Sheet::new(&["dx+2 dy"]).scene(0).arrows.len(), 81);
    // 使う行は、形式の行・スライダーが変われば計算し直す
    let l = Sheet::new(&["{omega}=a x dy", "d {omega}"]).param("a", 2.0).read(1).unwrap();
    assert!(l.used.iter().any(|n| n == "omega") && l.used_params.iter().any(|n| n == "a"), "{:?} {:?}", l.used, l.used_params);
}

// ---- 4. 未定乗数 ----

#[test]
fn multipliers_are_found_on_the_constraint() {
    let f = "f(x,y)=x+y";
    let g = "g(x,y)=x^(2)+y^(2)-1";
    // f = x + y、円: ±(√2/2, √2/2) で λ = ±√2/2
    for row in ["@grad f= {lambda} @grad g, g=0", "@grad f= {lambda} @grad g, g(x,y)=0", "g=0, @grad f= mu @grad g", "@grad f- {lambda} @grad g=0, x^(2)+y^(2)=1", "@grad f= {lambda} @grad g, 0=g"] {
        let k = kind(&[f, g, row]);
        assert!(k.contains("接する 2 点") && k.contains("(√2/2, √2/2)") && k.contains("= √2/2") && k.contains("(−√2/2, −√2/2)"), "{row}: {k}");
    }
    // 向きを変えて λ が反対側: ∇g = λ∇f なら λ = ±√2
    assert!(kind(&[f, g, "@grad g= {lambda} @grad f, g=0"]).contains("λ = √2"));
    // 名前を変えて、放物線の上の距離
    let k = kind(&["h(x,y)=x^(2)+(y-2)^(2)", "c(x,y)=y-x^(2)", "@grad h= {lambda} @grad c, c=0"]);
    assert!(k.contains("接する 3 点") && k.contains("(0, 0) で λ = −4"), "{k}");
    // 3 変数: x + 2y + 2z、半径 3 の球面で ±(1, 2, 2)
    let k = kind(&["f(x,y,z)=x+2y+2z", "g(x,y,z)=x^(2)+y^(2)+z^(2)", "@grad f= {lambda} @grad g, g(x,y,z)=9"]);
    assert!(k.contains("(1, 2, 2) で λ = 1/2") && k.contains("(−1, −2, −2)"), "{k}");
    // 条件 2 つ: 平面 z = 0 と球面 x²+y²+z² = 2 の上の x + y は ±(1, 1, 0)
    let k = kind(&["f(x,y,z)=x+y", "g(x,y,z)=x^(2)+y^(2)+z^(2)-2", "h(x,y,z)=z", "@grad f= {lambda} @grad g+ mu @grad h, g=0, h=0"]);
    assert!(k.contains("(1, 1, 0)") && k.contains("(−1, −1, 0)") && k.contains("2 点"), "{k}");
}

#[test]
fn multiplier_rows_say_what_is_missing() {
    let f = "f(x,y)=x+y";
    let g = "g(x,y)=x^(2)+y^(2)-1";
    // 接する点が無い: 直線の上の、向きの違う 1 次式
    assert!(kind(&[f, "g(x,y)=x-1", "@grad f= {lambda} @grad g, g=0"]).contains("点はありません"));
    // どの点でも平行
    assert!(kind(&["f(x,y)=x^(2)+y^(2)", g, "@grad f= {lambda} @grad g, g=0"]).contains("どの点でも"));
    // ∇g = 0 の点（尖った点）は、λ が無いと知らせる
    let s = Sheet::new(&["f(x,y)=x", "g(x,y)=y^(2)-x^(3)", "@grad f= {lambda} @grad g, g=0"]);
    assert!(s.over(2).notes.iter().any(|n| n.contains("(0, 0)") && n.contains("乗数が決まりません")), "{:?}", s.over(2).notes);
    // 多項式でなければ、全部とは言わない
    let k = kind(&["f(x,y)=e^(x)+y", g, "@grad f= {lambda} @grad g, g=0"]);
    assert!(k.contains("2 点見つけました（ほかにもあるかもしれません）"), "{k}");
    assert!(error(&[f, g, "@grad f= {lambda} @grad g"]).contains("条件の式"));
    // λ がスライダーなら、今までの連立方程式
    let s = Sheet::new(&[f, g, "@grad f= {lambda} @grad g"]).param("lambda", 1.0);
    assert!(s.kind(2).starts_with("連立方程式"), "{}", s.kind(2));
}

#[test]
fn the_two_gradients_are_drawn_parallel() {
    let s = Sheet::new(&["f(x,y)=x+2y", "g(x,y)=x^(2)+y^(2)-5", "@grad f= {lambda} @grad g, g=0"]).over(2);
    assert_eq!(s.points.len(), 1);
    assert_eq!(s.arrows.len(), 4);
    for a in &s.arrows {
        let d = [a.to[0] - a.from[0], a.to[1] - a.from[1]];
        let cross = d[0] * a.from[1] - d[1] * a.from[0];
        assert!(cross.abs() < 1e-9, "{d:?} と {:?}", a.from);
    }
    assert!(!s.lines.is_empty());
}

// ---- 5. 偏微分の文 ----

#[test]
fn partial_differential_statements_are_decided() {
    let heat = "u(x,t)=e^(-t) sin x";
    let wave = "u(x,t)= sin (x-c t)+(x+c t)^(2)";
    for (rows, ps, truth) in [
        (vec![heat, "u_(t)=u_(xx)"], vec![], TRUE),
        (vec![heat, "@diff(t) u = @diff(x,2) u"], vec![], TRUE),
        (vec!["u(x,t)=e^(-4t) sin (2x)", "u_(t)=u_(xx)"], vec![], TRUE),
        (vec!["u(x,t)=((1)/(sqrt(4 pi t)))e^(-((x^(2))/(4t)))", "u_(t)=u_(xx)"], vec![], TRUE),
        (vec![wave, "u_(tt)=c^(2)u_(xx)"], vec![("c", 2.0)], TRUE),
        (vec!["w(x,y)=x^(3)-3x y^(2)", "@lap w=0"], vec![], TRUE),
        (vec!["w(x,y)=x^(3)-3x y^(2)", "w_(xx)+w_(yy)=0"], vec![], TRUE),
        (vec!["u(x,y)=x^(2)-y^(2)", "v(x,y)=2x y", "u_(x)=v_(y), u_(y)=-v_(x)"], vec![], TRUE),
        (vec!["f(x,t)=x^(2)t", "f_(xt)=f_(tx)"], vec![], TRUE),
        (vec!["u(x,t)=e^(-2t) sin x", "u_(t)=u_(xx)"], vec![], FALSE),
        (vec!["u(x,t)=e^(-2t) sin x", "@diff(t) u = @diff(x,2) u"], vec![], FALSE),
        (vec!["u(x,t)=e^(-4t) sin x", "u_(t)=u_(xx)"], vec![], FALSE),
        (vec!["u(x,t)=e^(-((x^(2))/(4t)))", "u_(t)=u_(xx)"], vec![], FALSE),
        (vec![wave, "u_(tt)=u_(xx)"], vec![("c", 2.0)], FALSE),
        (vec!["f(x,t)=x^(2)t", "f_(xt)=f_(t)"], vec![], FALSE),
    ] {
        let s = ps.iter().fold(Sheet::new(&rows), |s, (n, v): &(&str, f64)| s.param(n, *v));
        let k = s.kind(rows.len() - 1);
        assert!(k.starts_with(truth), "{rows:?}: {k}");
        if truth == FALSE {
            assert!(k.contains("(x, t) = (") && k.contains("左 − 右 ="), "{k}");
        }
    }
    // スライダーの今の値だけで成り立つときは、そう言う
    let k = Sheet::new(&["u(x,t)= sin (x-c t)", "u_(tt)=u_(xx)"]).param("c", 1.0).kind(1);
    assert!(k.starts_with(TRUE) && k.contains("今の値"), "{k}");
}

#[test]
fn equations_in_the_plane_keep_their_picture() {
    // 座標だけの関数の等式は、成り立つ点の図のまま。恒等式としては偽と、外れる点を足す
    assert_eq!(kind(&["f(x,y)=x^(2)+y^(2)", "f_(x)=0"]), "陰関数");
    let k = kind(&["f(x,y)=x^(2)+x y", "f_(x)=f_(y)"]);
    assert!(k.starts_with("陰関数") && k.contains("恒等式としては偽"), "{k}");
    let k = kind(&["w(x,y)=x^(2)+x y^(3)", "@lap w=0"]);
    assert!(k.starts_with("陰関数") && k.contains("左 − 右 ="), "{k}");
}

#[test]
fn an_undefined_function_is_asked_for() {
    for row in ["@lap u=0", "u_(xx)+u_(yy)=0"] {
        assert!(error(&[row]).contains("u が決まっていません"), "{row}: {}", error(&[row]));
    }
    // t がスライダーなら、分数で書いた等式は、前からその値での図。添字で書いた文は確かめる
    let rows = ["f(x,t)=e^(-t) sin x", "@diff(t) f(x,t)= @diff(x,2) f(x,t)", "f_(t)=f_(xx)"];
    assert!(!Sheet::new(&rows).param("t", 1.0).kind(1).contains("（真）"));
    assert!(Sheet::new(&rows).param("t", 1.0).kind(2).starts_with(TRUE));
    // 時間のある式・数の添字・数列は今までどおり
    assert!(kind(&["u_1=3"]).contains("パラメータ"));
    assert!(kind(&["u_(n)=n^(2)"]).contains("数列"), "{}", kind(&["u_(n)=n^(2)"]));
}

// ---- 6. 端 2 つの条件の行 ----

fn curve(rows: &[&str]) -> (Vec<Vec<f64>>, String) {
    match Sheet::new(rows).read(rows.len() - 1) {
        Ok(l) => match l.plot {
            Plot::Ode(o) => (o.inits, o.boundary.unwrap_or_default()),
            p => panic!("{rows:?}: {}", p.kind_label()),
        },
        Err(e) => panic!("{rows:?}: {e}"),
    }
}

#[test]
fn boundary_rows_take_other_names_and_forms() {
    // −u″ = 1、端で 0: u = x(1−x)/2、u′(0) = 1/2
    for row in ["-u''=1, u(0)=0, u(1)=0", "-v''=1, v(0)=0, v(1)=0", "-w''=1, w(0)=0, w(1)=0", "y''=-1, y(0)=0, y(1)=0", "-u''(x)=1, u(0)=0, u(1)=0", "-(u')'=1, u(0)=0, u(1)=0"] {
        let (inits, note) = curve(&[row]);
        assert!((inits[0][1] - 0.5).abs() < 1e-5, "{row}: {inits:?}");
        assert!(row.contains('y') || !note.contains('y'), "{row}: {note}");
    }
    // ((1+x)u′)′ = 1、端で 0: (1+x)u′ = x + c、∫₀¹ (x+c)/(1+x) = 1 + (c−1) ln 2 = 0 → u′(0) = c = 1 − 1/ln 2
    let c = 1.0 - 1.0 / 2f64.ln();
    for rows in [vec!["((1+x)u')'=1, u(0)=0, u(1)=0"], vec!["p(x)=1+x", "(p u')'=1, u(0)=0, u(1)=0"], vec!["p(x)=1+x", "(p(x)y')'=1, y(0)=0, y(1)=0"], vec!["p(x)=1+x", "-(p q')'=-1, q(0)=0, q(1)=0"], vec!["((1+x)u')'=1, u(0)=0, u(1)=0, 0<=x<=1"]] {
        let (inits, _) = curve(&rows);
        assert!((inits[0][1] - c).abs() < 1e-5, "{rows:?}: {inits:?} ≠ {c}");
    }
}

#[test]
fn no_solution_and_infinitely_many_read_like_y() {
    for tail in ["(0)=0, #( pi )=0", "(0)=0, #( pi )=1", "(0)=0, #(1)=1"] {
        let row = |n: &str| format!("{n}''+{n}=0, {n}{}", tail.replace('#', n));
        let (y, u) = (curve(&[&row("y")]), curve(&[&row("u")]));
        assert_eq!(y.0.len(), u.0.len(), "{tail}");
        assert_eq!(y.1.replace('y', "u"), u.1, "{tail}");
    }
    assert!(curve(&["u''+u=0, u(0)=0, u( pi )=0"]).1.contains("無数"));
    assert!(curve(&["u''+u=0, u(0)=0, u( pi )=1"]).1.contains("解はありません"));
    assert_eq!(value(&["-u''=1, u(0)=0, u(1)=0"], &[]).1.split(r"\quad").next(), Some(r"u=\frac{x}{2}-\frac{x^{2}}{2}"));
}

#[test]
fn rows_that_were_read_before_stay() {
    // 名前の自由な系（条件の点は 1 つ）・関数を取る定義・0 と 1 の状態の動き・偏微分で決める関数・集合の個数
    for (rows, want) in [
        (vec!["u'=-u, u(0)=1"], "微分方程式の系"),
        (vec!["N(f)(x)=x-((f(x))/(f'(x)))"], "N(f)(x) の定義"),
        (vec!["Q'=T⊕Q"], "0・1 の状態の動き"),
        (vec!["f(x,y)=x^(2)y", "P(x,y)=@diff(x) f"], "P の定義（z = P(x, y)）"),
        (vec!["abs(⦃∅,⦃0⦄⦄)=2"], TRUE),
    ] {
        let k = kind(&rows);
        assert!(k.contains(want) && !k.contains("縦の軸"), "{rows:?}: {k}");
    }
    // 解いていない形なら、条件の点が 1 つでも読む: u″ + u = 0、u(0) = 0、u′(0) = 1
    let (inits, _) = curve(&["u''+u=0, u(0)=0, u'(0)=1"]);
    assert_eq!(inits, [[0.0, 1.0]]);
}

#[test]
fn a_defined_function_keeps_its_prime() {
    let k = kind(&["f(x)=x^(2)", "y=f'(x)"]);
    assert!(k.starts_with("y = f(x"), "{k}");
    // 連立・時間の式は今までどおり
    assert!(kind(&["x'=y, y'=-x"]).contains("微分方程式"));
}

#[test]
fn operators_not_made_yet_are_refused_not_skipped() {
    // 読み飛ばして「偽」と言い切っていた（文書 39）
    for rows in [
        // 写像・ベクトル場が決まっていない
        &["F^(∗)(x dy)=3t^(3) dt"][..],
        &["{cal_L}_(X)(x dy)=dx"],
        &["X⌟(dx∧dy)=dx"],
        &["{iota}_(X)(dx∧dy)=dx"],
    ] {
        if let Ok(l) = Sheet::new(rows).read(rows.len() - 1) {
            assert!(!l.kind.contains(TRUE) && !l.kind.contains(FALSE), "{rows:?}: {}", l.kind);
        }
    }
}

#[test]
fn a_difference_and_an_increment_are_not_read_as_something_else() {
    // Σ の番号の Δ は差分（前はラプラシアン f″ と読んでいた）: Σ_{n=1}^{3} Δ(n³) = 64 − 1
    is(&["f(n)=n^(3)", "@sum(n,1,3) @lap f(n)"], 63.0, "63");
    is(&["f(k)=k^(2)", "@sum(k,2,5) k @lap f(k)"], 122.0, "122");
    // 集合の上の dF は、長さ dx でなく F の増分（前は (0,4] の上で 8 と答えた）: 1 + 2 + 3 + 4
    is(&["F(x)=floor(x)", "@lebint((0,4]; {dx}; F)(x)"], 10.0, "10");
    is(&["F(x)=floor(x)", "@lebint((0,4]; {dx}; x)(x)"], 8.0, "8");
}

// ---- ベクトルの等式の真偽（成分ごと） ----

#[test]
fn vector_identities_are_true_or_false_not_a_picture() {
    let f3 = "f(x,y,z)=x^(2)y+z^(3)";
    let f2 = "f(x,y)=x^(2)y";
    for (rows, want) in [
        // ∇f = (2xy, x², 3z²)。0 になる成分があっても読む
        (vec![f3, "@grad f=(2xy,x^(2),3z^(2))"], TRUE),
        (vec!["f(x,y,z)=x^(2)y", "@grad f=(2xy,x^(2),0)"], TRUE),
        (vec!["f(x,y,z)=x^(2)y", "@grad f=(2xy,x^(2),1)"], FALSE),
        (vec![f2, "@grad f=(2xy,x^(2))"], TRUE),
        (vec![f2, "@grad f=(2xy,x^(2)+1)"], FALSE),
        (vec!["@grad (x^(2)y)=(2xy,x^(2))"], TRUE),
        // rot grad = 0、rot (yz, xz, xy) = 0、rot (yz, 2xz, xy) = (−x, 0, z)
        (vec![f3, "@rot ( @grad f)=0"], TRUE),
        (vec!["F(x,y,z)=(y z,x z,x y)", "@rot F=0"], TRUE),
        (vec!["F(x,y,z)=(y z,2x z,x y)", "@rot F=(-x,0,z)"], TRUE),
        (vec!["F(x,y,z)=(y z,2x z,x y)", "@rot F=(-x,2,z)"], FALSE),
        // 定数の勾配: ∇x = (1, 0, 0)
        (vec!["((x+y)^(2),x)=(x^(2)+2xy+y^(2),x)"], TRUE),
    ] {
        let k = kind(&rows);
        assert!(k.starts_with(want), "{rows:?}: {k}");
    }
    assert!(kind(&["f(x,y,z)=x^(2)y", "@grad f=(2xy,x^(2),1)"]).contains("第 3 成分の差（左 − 右）が −1"));
}

#[test]
fn vector_equations_that_hold_somewhere_keep_their_picture() {
    // ∇(x²+y²) = (1, 1) は 1 点、(x, y, z) = (1, 2, 3) は 1 点
    for rows in [vec!["f(x,y)=x^(2)+y^(2)", "@grad f=(1,1)"], vec!["(x,y,z)=(1,2,3)"], vec!["f(x,y,z)=x^(2)y", "@grad f=(1,1,0)"], vec!["f(x,y,z)=x^(2)y", "@grad f=0"]] {
        let k = kind(&rows);
        assert!(!k.contains("（真）") && !k.contains("（偽）"), "{rows:?}: {k}");
    }
}

#[test]
fn product_rules_read_the_names_of_fields() {
    // ベクトル解析の行では、名前だけの場 f・F を f(x, y, z) と読む（教科書の公式のまま）
    let f = "f(x,y,z)=x^(2)y";
    let g = "g(x,y,z)=x z";
    let a = "F(x,y,z)=(y z^(2),2x z,x y)";
    let b = "G(x,y,z)=(x z,y^(2),x y)";
    for row in [
        "@grad (f g)=f @grad g+g @grad f",
        "@grad (f+g)=@grad f+@grad g",
        "@div (f F)=f @div F+F*@grad f",
        "@rot (f F)=f @rot F+(@grad f)×F",
        "@rot (f F)=f @rot F+@grad f×F",
        "@grad f*@grad g=(@grad f)*(@grad g)",
        "@grad f*@grad g=2x y z",
        "@grad f*F=F*@grad f",
        "@grad (f g)*F=f @grad g*F+g @grad f*F",
        "F×G=-G×F",
        "@div (F×G)=G*@rot F-F*@rot G",
        "@rot (@rot F)=@grad (@div F)-@lap F",
        "@div (@rot F)=0",
        "@lap f=@div (@grad f)",
        "@lap (f g)=f @lap g+2(@grad f)*(@grad g)+g @lap f",
    ] {
        let k = kind(&[f, g, a, b, row]);
        assert!(k.starts_with(TRUE), "{row}: {k}");
    }
    // 符号や項を変えると偽か、成り立つ点の図（真にはならない）
    for row in ["@grad (f g)=f @grad g-g @grad f", "@div (F×G)=G*@rot F+F*@rot G", "@rot (@rot F)=@grad (@div F)+@lap F", "@div (@grad f)=@lap f+1"] {
        let k = kind(&[f, g, a, b, row]);
        assert!(!k.contains("（真）"), "{row}: {k}");
    }
    assert!(kind(&[f, "@div (@grad f)=@lap f+1"]).starts_with("成り立たない（偽）。どの点でも、差（左 − 右）が −1"));
}

#[test]
fn identities_away_from_a_pole_say_where() {
    // Δ(1/r) = 0・∇r = (x/r, y/r, z/r)（原点では値が無い）
    let r = "r(x,y,z)=sqrt(x^(2)+y^(2)+z^(2))";
    for row in ["@lap (1/r)=0", "@grad r=(x/r,y/r,z/r)"] {
        let k = kind(&[r, row]);
        assert!(k.starts_with("成り立つ（真）。両辺の値がある、どの点でも"), "{row}: {k}");
    }
    assert!(kind(&[r, "@lap r=2/r"]).starts_with(TRUE));
}

#[test]
fn coordinates_given_by_a_parameter_are_a_curve() {
    for (row, want) in [
        ("(x,y)=(cos t,sin t)", "媒介変数表示の曲線"),
        ("x=cos t,y=sin t", "媒介変数表示の曲線"),
        ("(x,y,z)=(cos t,sin t,t)", "媒介変数表示の曲線"),
        ("(x,y,z)=(cos u sin v,sin u sin v,cos v)", "媒介変数表示の曲面"),
    ] {
        assert_eq!(kind(&[row]), want, "{row}");
    }
    // 座標を使う連立は、今までどおり
    assert!(kind(&["(x,y)=(1,x^(2))"]).starts_with("連立方程式"));
}

/// ∇f がとても小さいだけの遠い所を、未定乗数の点と言わない（e^(xy) と x³ + y³ = 16 の本当の点は (2, 2) だけ: y³ = x³）。∇f = 0 の点は数える
#[test]
fn tiny_gradients_are_not_critical() {
    let kind = |rows: &[&str]| {
        let mut own = [rows[rows.len() - 1].to_string()];
        let _d = graph_core::generic::install(&rows.join("\n"), &mut own, &graph_core::eval::Params::new()).unwrap();
        graph_core::views::look(&own[0], &graph_core::eval::Params::new(), &graph_core::equation::Space::standard(), [-10.0, 10.0, -10.0, 10.0, -10.0, 10.0], true, "").unwrap().kind
    };
    let k = kind(&["f(x,y)=e^(xy)", "g(x,y)=x^(3)+y^(3)-16", "@grad f= {lambda} @grad g, g=0"]);
    assert!(k.contains("1 点見つけました") && k.contains("(2, 2)"), "{k}");
    // f = cos(x − 1) + y²: ∇f = (−sin(x − 1), 2y) は条件 y = 0 の上の (1, 0) で 0
    let k = kind(&["f(x,y)=cos(x-1)+y^(2)", "g(x,y)=y", "@grad f= {lambda} @grad g, g=0"]);
    assert!(k.contains("(1, 0) で λ = 0"), "{k}");
}
