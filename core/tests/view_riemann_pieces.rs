//! 種類を広げたリーマン和（文書 28 の 2.5a の (c)・RL9。`core/src/views/riemann/pieces.rs`）のテスト: n 重・線・面・流束・m 次元の値、
//! 本来の形を出す・入れる、絵、合わない組の誤り、今までの読みが変わらないこと。答えは手で計算したもの
#[path = "common/view.rs"]
mod view;

use graph_core::scene::{Act, Scene, Write};
use std::f64::consts::{PI, SQRT_2};
use view::{points, Sheet};

const F: &str = "f(x,y)=x^(2)y";
const D1: &str = "{Delta}_1={partition}([0,1],2)";
const D2: &str = "{Delta}_2={partition}([0,1],2)";
const XI: &str = "{xi}_(i)∈[x_(i-1),x_(i)]";
const ETA: &str = "{eta}_(j)∈[y_(j-1),y_(j)]";
const CIRCLE: &str = "{gamma} (t)=( cos t, sin t)";
const TAU: &str = "{tau}_(k)∈[t_(k-1),t_(k)]";
const SPHERE: &str = "S(u,v)=( sin u cos v, sin u sin v, cos u)";
const POLAR: &str = "{Delta}_1={partition}([0,pi],2)";
const AROUND: &str = "{Delta}_2={partition}([0,2pi],3)";
const SIGMA: &str = "{sigma}_(i)∈[u_(i-1),u_(i)]";
const TAU_J: &str = "{tau}_(j)∈[v_(j-1),v_(j)]";

fn close(a: f64, b: f64) {
    assert!((a - b).abs() < 1e-9 * b.abs().max(1.0), "{a} のはずが {b}");
}

fn sheet(rows: &[&str], text: &str, sets: &[(&str, &str)]) -> Sheet {
    let rows: Vec<&str> = rows.iter().copied().chain([text]).collect();
    sets.iter().fold(Sheet::new(&rows), |s, (k, v)| s.set(k, v))
}

/// 行 `y=式` の値（最後の行）
fn value(rows: &[&str], text: &str, sets: &[(&str, &str)]) -> f64 {
    sheet(rows, &format!("y={text}"), sets).graph(rows.len(), &[0.0])[0]
}

fn error(rows: &[&str], text: &str) -> String {
    sheet(rows, text, &[]).error(rows.len())
}

/// 最後の行に重ねた絵
fn over(rows: &[&str], text: &str, sets: &[(&str, &str)]) -> Scene {
    sheet(rows, text, sets).over(rows.len())
}

fn notes(s: &Scene) -> String {
    s.notes.join("\n")
}

fn has(s: &Scene, text: &str) {
    assert!(notes(s).contains(text), "「{text}」が無い:\n{}", notes(s));
}

fn row_button(s: &Scene, label: &str) -> String {
    match s.actions.iter().find(|a| a.label.contains(label)).map(|a| &a.what) {
        Some(Act::AddRows(v)) => v[0].clone(),
        w => panic!("ボタン {label} が無い: {w:?} / {:?}", s.actions),
    }
}

// ---------------------------------------------------------------- 1. 値（文書 28 の 2.5a の表）

#[test]
fn double_sums() {
    let rows = [F, D1, D2, XI, ETA];
    // 右端: Σ(i/2)²·½ = 0.625、Σ(j/2)·½ = 0.75
    let right = [("@xi pick", "right"), ("@eta pick", "right")];
    close(value(&rows, "R(f, {Delta}_1 × {Delta}_2 ,( {xi} , {eta} ))", &right), 0.46875);
    // 1 つの ξ なら、どの分割でも同じ選び方。括弧で包んでも同じ
    close(value(&rows, "R(f, {Delta}_1 × {Delta}_2 , {xi} )", &right), 0.46875);
    close(value(&rows, "R(f,( {Delta}_1 × {Delta}_2 ), {xi} )", &right), 0.46875);
    // 省くと左端: 0.125·0.25。真ん中: (1/16 + 9/16)/2 · 1/2
    close(value(&rows, "R(f, {Delta}_1 × {Delta}_2 )", &[]), 0.03125);
    close(value(&rows, "R(f, {Delta}_1 × {Delta}_2 , {xi} )", &[("@xi pick", "middle")]), 0.15625);
    // x は右端、y は左端: 0.625·0.25
    close(value(&rows, "S(f, {Delta}_1 × {Delta}_2 ,( {xi} , {eta} ))", &[("@xi pick", "right"), ("@eta pick", "left")]), 0.15625);
    // 等分でない分割と x, y の式: Σx_iΔx_i = 1·1 + 3·2 = 7、Σy_jΔy_j = 2·2 = 4
    close(value(&["{Delta}_1=[0,1,3]", "{Delta}_2=[0,2]", XI], "R(x y, {Delta}_1 × {Delta}_2 , {xi} )", &right), 28.0);
    // その場に書いた分割
    close(value(&[F], "R(f, {partition} ([0,1],2)× {partition} ([0,1],2))", &[]), 0.03125);
    // 𝟏_ℚ(x)·y は、点の由来で決まる: 有理数から（分母のいちばん小さい分数 1/4・3/4 など）なら Σy_j/2 = 右端 0.75
    let q = "f(x,y)= y @indicator( @cases(1, x∈ℚ; 0) )";
    close(value(&[q, D1, D2, XI, ETA], "R(f, {Delta}_1 × {Delta}_2 ,( {xi} , {eta} ))", &[("@xi pick", "rational"), ("@eta pick", "right")]), 0.75);
    close(value(&[q, D1, D2, XI, ETA], "R(f, {Delta}_1 × {Delta}_2 ,( {xi} , {eta} ))", &[("@xi pick", "irrational"), ("@eta pick", "right")]), 0.0);
}

#[test]
fn upper_and_lower_double_sums() {
    // 上がるだけの関数なので、上の和は右端、下の和は左端
    close(value(&[F, D1, D2], "U(f, {Delta}_1 × {Delta}_2 )", &[]), 0.46875);
    close(value(&[F, D1, D2], "L(f, {Delta}_1 × {Delta}_2 )", &[]), 0.03125);
    // |x − y| を 1 つの正方形で: 0 から 1。x² + y² を [−1, 2]² で: 0 から 8（面積 9）
    close(value(&["{Delta}_1=[0,1]", "{Delta}_2=[0,1]"], "U(abs(x-y), {Delta}_1 × {Delta}_2 )", &[]), 1.0);
    close(value(&["{Delta}_1=[0,1]", "{Delta}_2=[0,1]"], "L(abs(x-y), {Delta}_1 × {Delta}_2 )", &[]), 0.0);
    close(value(&["{Delta}_1=[-1,2]", "{Delta}_2=[-1,2]"], "U(x^(2)+y^(2), {Delta}_1 × {Delta}_2 )", &[]), 72.0);
    close(value(&["{Delta}_1=[-1,2]", "{Delta}_2=[-1,2]"], "L(x^(2)+y^(2), {Delta}_1 × {Delta}_2 )", &[]), 0.0);
}

#[test]
fn triple_and_more() {
    // xyz を [0,1]×[0,2]×[0,3] の 1 つずつの箱の真ん中で: 0.5·1·1.5·6
    let rows = ["{Delta}_1=[0,1]", "{Delta}_2=[0,2]", "{Delta}_3=[0,3]", XI];
    close(value(&rows, "R(x y z, {Delta}_1 × {Delta}_2 × {Delta}_3 , {xi} )", &[("@xi pick", "middle")]), 4.5);
    // 4 重: 1 を足すと体積 24
    let rows = ["{Delta}_1=[0,1]", "{Delta}_2=[0,2]", "{Delta}_3=[0,3]", "{Delta}_4=[0,1,4]"];
    close(value(&rows, "R(1, {Delta}_1 × {Delta}_2 × {Delta}_3 × {Delta}_4 )", &[]), 24.0);
}

#[test]
fn sums_along_curves() {
    let rows = ["f(x,y)=1", CIRCLE, "{Delta}={partition}([0,pi],4)", TAU];
    // 4 本の弦 2 sin(π/8)
    let want = 8.0 * (PI / 8.0).sin();
    for text in ["R(f, {Delta} ,tau; {gamma} )", "R(1, {Delta} ,tau; {gamma} )", "R(1, {Delta} ,tau;( cos t, sin t))", "R(f, {Delta} ; {gamma} )"] {
        close(value(&rows, text, &[]), want);
    }
    // 場 (−y, x) を 1 周: n sin(2π/n)。4 等分で 4、12 等分で 6
    for (n, want) in [("4", 4.0), ("12", 6.0)] {
        let d = format!("{{Delta}}={{partition}}([0,2pi],{n})");
        close(value(&["F(x,y)=(-y,x)", CIRCLE, &d], "R(F, {Delta} ; {gamma} )", &[]), want);
        close(value(&[CIRCLE, &d], "R((-y,x), {Delta} ; {gamma} )", &[]), want);
    }
    // まっすぐな線 (3t, 4t) の上の x: 右端で 3·0.5·2.5 + 3·1·2.5
    let line = ["{Delta}=[0,0.5,1]", TAU];
    close(value(&line, "R(x, {Delta} ,tau;(3t,4t))", &[("@tau pick", "right")]), 11.25);
    // 空間の折れない線 (t, 2t, 2t) に沿った (x, y, z): 左端で (0.5, 1, 1)·(0.5, 1, 1)
    close(value(&line, "R((x,y,z), {Delta} ;(t,2t,2t))", &[]), 2.25);
}

#[test]
fn sums_over_surfaces() {
    let rows = [SPHERE, POLAR, AROUND, SIGMA, TAU_J];
    let middle = [("@sigma pick", "middle"), ("@tau pick", "middle")];
    // 単位球面: sin(π/4)·(π/2)·2 · 2π = √2 π²
    close(value(&rows, "R(1, {Delta}_1 × {Delta}_2 ,sigma;S)", &middle), SQRT_2 * PI * PI);
    // 中心から出る場 (x, y, z) は、球面では法線の向きに 1
    close(value(&rows, "R((x,y,z), {Delta}_1 × {Delta}_2 ,(sigma,tau);S)", &middle), SQRT_2 * PI * PI);
    // z² は、真ん中では cos²(π/4) = 1/2
    close(value(&rows, "R(z^(2), {Delta}_1 × {Delta}_2 ,sigma;S)", &middle), SQRT_2 * PI * PI / 2.0);
    // 平らな板 (u, v, 2u + 3v): 大きさは √14、上向きの場 (0, 0, 1) が通り抜けるのは 1
    let flat = ["{Delta}_1=[0,1]", "{Delta}_2=[0,2]"];
    close(value(&flat, "R(1, {Delta}_1 × {Delta}_2 ;(u,v,2u+3v))", &[]), 2.0 * 14f64.sqrt());
    close(value(&flat, "R((0,0,1), {Delta}_1 × {Delta}_2 ;(u,v,2u+3v))", &[]), 2.0);
    // 平面の極座標 (u cos v, u sin v): 円環の面積 ∫u。u の真ん中 1.5·1·2π
    close(value(&["{Delta}_1=[1,2]", AROUND, SIGMA], "R(1, {Delta}_1 × {Delta}_2 ,sigma;(u cos v,u sin v))", &middle), 3.0 * PI);
}

#[test]
fn sums_over_a_three_sphere() {
    // S³ の 3 つの角を 2 等分ずつの真ん中: sin²(π/4)·sin(π/4)·(箱の合計 π·π·2π) = (√2/2)π³
    let rows = ["{Phi}(u,v,w)=( sin u sin v cos w, sin u sin v sin w, sin u cos v, cos u)", POLAR, "{Delta}_2={partition}([0,pi],2)", "{Delta}_3={partition}([0,2pi],2)", SIGMA];
    close(value(&rows, "R(1, {Delta}_1 × {Delta}_2 × {Delta}_3 ,sigma; {Phi} )", &[("@sigma pick", "middle")]), SQRT_2 / 2.0 * PI.powi(3));
}

#[test]
fn many_pieces() {
    graph_core::mesh::set_fixed_timing(true);
    // 300 × 300 の右端: Σi²/n³ · Σj/n² = (n+1)(2n+1)/(6n²) · (n+1)/(2n)
    let n = 300f64;
    let want = (n + 1.0) * (2.0 * n + 1.0) / (6.0 * n * n) * (n + 1.0) / (2.0 * n);
    let rows = [F, "{Delta}_1={partition}([0,1],300)", "{Delta}_2={partition}([0,1],300)", XI];
    let got = value(&rows, "R(f, {Delta}_1 × {Delta}_2 , {xi} )", &[("@xi pick", "right")]);
    graph_core::mesh::set_fixed_timing(false);
    close(got, want);
}

/// 場合分けの関数（長方形でない範囲を囲んだ和）: 一般項は f(…) のまま、行も描ける
#[test]
fn sums_of_a_function_with_cases() {
    // 半径 1 の円板の上の 1: 4 × 4 等分の真ん中 (±1/4, ±3/4) のうち、中に入る 12 個 × 1/4
    let rows = ["f(x,y)= @cases(1, x^(2)+y^(2)<=1; 0)", "{Delta}_1={partition}([-1,1],4)", "{Delta}_2={partition}([-1,1],4)", XI];
    let s = over(&rows, "R(f, {Delta}_1 × {Delta}_2 , {xi} )", &[("@xi pick", "middle")]);
    has(&s, "=3$");
    // 端が負の数の等分は、数にまとめて書く: −1 + (2i − 1)/4
    has(&s, "f\\left(-1+\\frac{2i-1}{4},-1+\\frac{2j-1}{4}\\right)\\cdot \\frac{1}{4}");
    close(value(&rows, "R(f, {Delta}_1 × {Delta}_2 , {xi} )", &[("@xi pick", "middle")]), 3.0);
    // 1 変数でも
    let s = over(&["f(x)= @cases(1, x<=1; 0)", "{Delta}={partition}([0,2],4)"], "R(f, {Delta} )", &[]);
    has(&s, "f\\left(");
}

// ---------------------------------------------------------------- 2. 本来の形を入れる

#[test]
fn long_forms_keep_the_usual_value() {
    let rows = [F, D1, D2, XI, ETA];
    let right = [("@xi pick", "right"), ("@eta pick", "right")];
    for text in [
        "@sum(i,1,2) @sum(j,1,2) f( {xi}_(i), {eta}_(j)) @lap x_(i) @lap y_(j)",
        "@sum(i,1,2) @sum(j,1,2) f( {xi}_(i), {eta}_(j)) (x_(i)-x_(i-1))(y_(j)-y_(j-1))",
        "@sum(i,1,n) @sum(j,1,n) f(x_(i),y_(j)) @lap x_(i) @lap y_(j)",
        "@sum(i,1,2) @sum(j,1,2) f((i)/(2),(j)/(2)) ((1)/(4))",
    ] {
        close(value(&rows, text, &right), 0.46875);
        let s = over(&rows, text, &right);
        has(&s, "2 重のリーマン和");
        has(&s, "小片 4 個（2 × 2）");
        assert!(!s.fills.is_empty(), "{text}");
        // 読み取った形の、一般項
        has(&s, "\\frac{i}{2}");
    }
    // Σ_jΣ_i の順でも、x が横。Σ の番号のずれ（0 から）も
    let rows = ["f(x,y)=x^(2)y", "{Delta}_1=[0,1,3]", "{Delta}_2=[0,0.5]"];
    for text in ["@sum(j,1,1) @sum(i,1,2) f(x_(i),y_(j)) @lap x_(i) @lap y_(j)", "@sum(j,0,0) @sum(i,0,1) f(x_(i+1),y_(j+1)) @lap x_(i+1) @lap y_(j+1)"] {
        // (1·1 + 9·2)·0.5·0.5
        close(value(&rows, text, &[]), 4.75);
        let far = points(&over(&rows, text, &[]).fills[0]).iter().fold([0.0f64; 2], |m, p| [m[0].max(p[0]), m[1].max(p[1])]);
        assert_eq!(far, [3.0, 0.5], "{text}");
    }
    // 途中までの和は、リーマン和と言わない。区間の外の代表点は知らせる
    assert!(sheet(&rows, "@sum(i,1,1) @sum(j,1,1) f(x_(i),y_(j)) @lap x_(i) @lap y_(j)", &[]).read(3).unwrap().over.is_none());
    has(&over(&rows, "@sum(i,1,1) @sum(j,1,1) f(x_(i+1),y_(j)) @lap x_(i) @lap y_(j)", &[]), "代表点が区間の外です");
    // n は、番号ごとの分割の区間の数
    let rows = [F, "{Delta}_1={partition}([0,1],2)", "{Delta}_2={partition}([0,1],3)"];
    // Σ(i/2)²/2 · Σ(j/3)/3 = 0.625·2/3
    close(value(&rows, "@sum(i,1,n) @sum(j,1,n) f(x_(i),y_(j)) @lap x_(i) @lap y_(j)", &[]), 0.625 * 2.0 / 3.0);
}

#[test]
fn long_forms_of_curves_and_surfaces() {
    let rows = ["f(x,y)=x^(2)", "F(x,y)=(-y,x)", CIRCLE, "{Delta}={partition}([0,2pi],4)", TAU];
    let left = [("@tau pick", "left")];
    // 弦 √2 が 4 本、x² は 1, 0, 1, 0
    let text = "@sum(k,1,4) f( {gamma} ( {tau}_(k))) @norm( {gamma} (t_(k))- {gamma} (t_(k-1)))";
    close(value(&rows, text, &left), 2.0 * SQRT_2);
    has(&over(&rows, text, &left), "曲線の上のリーマン和");
    let text = "@sum(k,1,4) F( {gamma} ( {tau}_(k)))*( {gamma} (t_(k))- {gamma} (t_(k-1)))";
    close(value(&rows, text, &left), 4.0);
    has(&over(&rows, text, &left), "曲線に沿ったベクトル場のリーマン和");

    let rows = ["f(x,y,z)=z^(2)", "F(x,y,z)=(x,y,z)", SPHERE, POLAR, AROUND, SIGMA, TAU_J];
    let middle = [("@sigma pick", "middle"), ("@tau pick", "middle")];
    let at = "( {sigma}_(i), {tau}_(j))";
    let area = format!("@sum(i,1,2) @sum(j,1,3) f(S{at}) @norm(S_(u){at}×S_(v){at}) @lap u_(i) @lap v_(j)");
    close(value(&rows, &area, &middle), SQRT_2 * PI * PI / 2.0);
    has(&over(&rows, &area, &middle), "曲面の上のリーマン和");
    let flux = format!("@sum(i,1,2) @sum(j,1,3) F(S{at})*(S_(u){at}×S_(v){at}) @lap u_(i) @lap v_(j)");
    close(value(&rows, &flux, &middle), SQRT_2 * PI * PI);
    has(&over(&rows, &flux, &middle), "流束");
}

/// 点を省いた f(S)‖S_u×S_v‖ は、代表点での値と読む
#[test]
fn points_left_out_are_filled_in() {
    let rows = ["f(x,y,z)=z^(2)", SPHERE, POLAR, AROUND, SIGMA, TAU_J];
    let s = sheet(&rows, "@sum(i,1,2) @sum(j,1,3) f(S) @norm(S_(u)×S_(v)) @lap u_(i) @lap v_(j)", &[("@sigma pick", "middle"), ("@tau pick", "middle")]);
    let l = s.read(rows.len()).unwrap();
    let graph_core::equation::Plot::Explicit { prog, .. } = &l.plot else { panic!("{}", l.kind) };
    let mut out = [0.0];
    prog.eval_batch_real(&[&[0.0], &[0.0]], &mut out);
    close(out[0], SQRT_2 * PI * PI / 2.0);
    has(&l.over.unwrap(), "代表点 (sigma_(i), tau_(j)) での値と読みました");
}

// ---------------------------------------------------------------- 3. 本来の形を出す

#[test]
fn the_long_form_of_a_double_sum() {
    let rows = [F, D1, D2, XI, ETA];
    let right = [("@xi pick", "right"), ("@eta pick", "right")];
    let s = over(&rows, "R(f, {Delta}_1 × {Delta}_2 ,( {xi} , {eta} ))", &right);
    has(&s, "R\\left(f,\\Delta_{1}\\times \\Delta_{2},\\left(\\xi,\\eta\\right)\\right)=\\sum_{i=1}^{2}\\sum_{j=1}^{2}f\\left(\\xi_{i},\\eta_{j}\\right)\\Delta x_{i}\\Delta y_{j}");
    has(&s, "\\frac{15}{32}=0.46875");
    has(&s, "∫ = 0.166667 との差 +0.302083");
    assert_eq!(row_button(&s, "この形を行にする"), "\\sum_{i=1}^{2}\\sum_{j=1}^{2}f\\left(\\xi_{i},\\eta_{j}\\right)\\Delta x_{i}\\Delta y_{j}");
    // 規則のある ζ 1 つなら、点で書く
    let s = over(&rows, "R(f, {Delta}_1 × {Delta}_2 , {xi} )", &right);
    has(&s, "f\\left(x_{i},y_{j}\\right)\\Delta x_{i}\\Delta y_{j}");
    // 個数が文字の真ん中: 2(2i − 1)/n でなく、[−2, 2] の 4/(2n) を約分した形
    let s = sheet(&["{Delta}_1={partition}([-2,2],n)", "{Delta}_2={partition}([-2,2],n)", XI], "R(x y, {Delta}_1 × {Delta}_2 , {xi} )", &[("@xi pick", "middle")]).param("n", 3.0).over(3);
    has(&s, "\\left(-2+\\frac{2\\left(2i-1\\right)}{n}\\right)");
    has(&s, "\\frac{16}{n^{2}}");
    // 種類の文
    assert!(sheet(&rows, "R(f, {Delta}_1 × {Delta}_2 , {xi} )", &right).kind(rows.len()).contains("2 重のリーマン和"));
}

/// 区間の数がスライダー n・m なら、文字のままの閉じた形
#[test]
fn the_closed_form_of_a_double_sum() {
    let rows = ["f(x,y)=x y", "{Delta}_1={partition}([0,1],n)", "{Delta}_2={partition}([0,1],m)", XI];
    let s = sheet(&rows, "R(f, {Delta}_1 × {Delta}_2 , {xi} )", &[("@xi pick", "right")]).param("n", 3.0).param("m", 2.0).over(rows.len());
    // (n+1)/(2n) · (m+1)/(2m) = 2/3 · 3/4 = 1/2
    has(&s, "=\\frac{1}{2}=0.5");
    let form = notes(&s).lines().find(|l| l.contains("0.5$")).unwrap().to_string();
    assert!(form.contains('n') && form.contains('m'), "{form}");
}

#[test]
fn the_long_form_of_curves_and_surfaces() {
    let rows = ["f(x,y)=x^(2)", "F(x,y)=(-y,x)", CIRCLE, "{Delta}={partition}([0,2pi],4)", TAU];
    let s = over(&rows, "R(f, {Delta} ,tau; {gamma} )", &[("@tau pick", "left")]);
    has(&s, "\\sum_{k=1}^{4}f\\left(\\gamma\\left(\\tau_{k}\\right)\\right)\\left\\|\\gamma\\left(t_{k}\\right)-\\gamma\\left(t_{k-1}\\right)\\right\\|");
    has(&s, "=2\\sqrt{2}");
    let s = over(&rows, "R(F, {Delta} ; {gamma} )", &[]);
    has(&s, "F\\left(\\gamma\\left(t_{k-1}\\right)\\right)\\cdot\\left(\\gamma\\left(t_{k}\\right)-\\gamma\\left(t_{k-1}\\right)\\right)");
    let rows = [SPHERE, POLAR, AROUND, SIGMA, TAU_J];
    let middle = [("@sigma pick", "middle"), ("@tau pick", "middle")];
    let s = over(&rows, "R(1, {Delta}_1 × {Delta}_2 ,(sigma,tau);S)", &middle);
    let at = "\\left(\\sigma_{i},\\tau_{j}\\right)";
    has(&s, &format!("\\sum_{{i=1}}^{{2}}\\sum_{{j=1}}^{{3}}\\left\\|S_{{u}}{at}\\times S_{{v}}{at}\\right\\|\\Delta u_{{i}}\\Delta v_{{j}}"));
    has(&s, "\\sqrt{2}\\pi^{2}");
    has(&s, "∫ = 12.5664");
    let s = over(&rows, "R((x,y,z), {Delta}_1 × {Delta}_2 ,(sigma,tau);S)", &middle);
    has(&s, &format!("\\cdot\\left(S_{{u}}{at}\\times S_{{v}}{at}\\right)\\Delta u_{{i}}\\Delta v_{{j}}"));
}

// ---------------------------------------------------------------- 4. 絵

#[test]
fn columns_over_rectangles() {
    let rows = [F, D1, D2, XI, ETA];
    let text = "R(f, {Delta}_1 × {Delta}_2 ,( {xi} , {eta} ))";
    let right = [("@xi pick", "right"), ("@eta pick", "right")];
    // 3D: 柱 4 本 × 6 面 × 2 枚。一番高い柱は f(1, 1) = 1
    let s = sheet(&rows, text, &right).solid().over(rows.len());
    assert_eq!(points(&s.fills[0]).len(), 4 * 6 * 6);
    let top = points(&s.fills[0]).iter().map(|p| p[2]).fold(0.0, f64::max);
    close(top, 1.0);
    // 2D: 色の付いた長方形
    let s = over(&rows, text, &right);
    assert_eq!(s.fills[0].len(), 4 * 6);
    assert_eq!(s.fills[0].values.len(), 4 * 6);
    assert!(points(&s.fills[0]).iter().all(|p| p[2] == 0.0));
    // 自分で選んだ点はつかめて、ξ と η の行の割合に書き込む
    let s = over(&rows, text, &[]);
    assert_eq!(s.handles.len(), 4);
    assert!(matches!(&s.handles[1].write, [Write::ShareOf(a, k, ..), Write::ShareOf(b, l, ..), Write::None] if a == "xi" && k == "at.1" && b == "eta" && l == "at.2"));
    // 上の和の柱は、小片の中の一番高い所
    let s = sheet(&rows, "U(f, {Delta}_1 × {Delta}_2 )", &[]).solid().over(rows.len());
    close(points(&s.fills[0]).iter().map(|p| p[2]).fold(0.0, f64::max), 1.0);
    // ⚙ で消せる
    assert!(over(&rows, text, &[("bars", "false")]).fills.is_empty());
}

/// 高さが和の値の平面 z = 3 は、柱や短冊・立体を隠すので描かない（1 変数の和も。文書 30 の DF14）。ふつうの Σ は今までどおり
#[test]
fn the_plane_of_the_value_is_left_out() {
    let rows = ["{Delta}_1=[0,1]", "{Delta}_2=[0,3]", "{Delta}=[0,3]"];
    let faces = |text: &str| sheet(&rows, text, &[]).solid().mesh(3).indices().len();
    assert_eq!(faces("R(1, {Delta}_1 × {Delta}_2 )"), 0);
    assert_eq!(faces("@sum(i,1,1) @sum(j,1,1) @lap x_(i) @lap y_(j)"), 0);
    assert_eq!(faces("R(1, {Delta} )"), 0);
    assert!(faces("@sum(i,1,3) 1") > 0);
}

#[test]
fn strips_tiles_and_arrows() {
    let rows = [CIRCLE, "{Delta}={partition}([0,2pi],4)"];
    // 弦 4 本と、上に立てた短冊
    let s = sheet(&rows, "R(x+2, {Delta} ; {gamma} )", &[]).solid().over(2);
    assert_eq!(s.fills[0].len(), 4 * 6);
    assert_eq!(s.lines.last().unwrap().len(), 4 * 3);
    // 場は矢印
    let s = over(&rows, "R((-y,x), {Delta} ; {gamma} )", &[]);
    assert_eq!(s.arrows.len(), 4);
    // 接する小片: 代表点（赤道）を通る平行四辺形は、球の外にある
    let rows = [SPHERE, "{Delta}_1=[0,pi]", "{Delta}_2={partition}([0,2pi],4)", SIGMA];
    let s = sheet(&rows, "R(1, {Delta}_1 × {Delta}_2 ,sigma;S)", &[("@sigma pick", "middle")]).solid().over(4);
    assert_eq!(s.fills[0].len(), 4 * 6);
    assert!(points(&s.fills[0]).iter().all(|p| p.iter().map(|v| v * v).sum::<f64>().sqrt() >= 1.0));
    // 流束: 柱と法線
    let s = sheet(&rows, "R((x,y,z), {Delta}_1 × {Delta}_2 ,sigma;S)", &[("@sigma pick", "middle")]).solid().over(4);
    assert_eq!((s.arrows.len(), s.fills[0].len()), (4, 4 * 36));
    // 3 重の小さな箱
    let rows = ["{Delta}_1=[0,1,2]", "{Delta}_2=[0,2]", "{Delta}_3=[0,3]"];
    assert_eq!(sheet(&rows, "R(x y z, {Delta}_1 × {Delta}_2 × {Delta}_3 )", &[]).solid().over(3).fills[0].len(), 2 * 36);
}

#[test]
fn many_columns_are_gathered() {
    graph_core::mesh::set_fixed_timing(true);
    let rows = [F, "{Delta}_1={partition}([0,1],500)", "{Delta}_2={partition}([0,1],400)"];
    let s = sheet(&rows, "R(f, {Delta}_1 × {Delta}_2 )", &[]).solid().over(3);
    graph_core::mesh::set_fixed_timing(false);
    let n = s.fills[0].len() / 36;
    assert!((1000..=4000).contains(&n), "{n}");
    // 端から端まで覆う
    let far = points(&s.fills[0]).iter().fold([0.0f64; 2], |m, p| [m[0].max(p[0]), m[1].max(p[1])]);
    assert_eq!(far, [1.0, 1.0]);
    has(&s, "まとめて描いています");
}

#[test]
fn the_small_graph_gathers_to_the_integral() {
    let rows = [SPHERE, POLAR, AROUND, SIGMA];
    let s = over(&rows, "R(1, {Delta}_1 × {Delta}_2 ,sigma;S)", &[("@sigma pick", "middle")]);
    let g = &s.graphs[0];
    let last = |n: &str| *g.series.iter().find(|s| s.name == n).unwrap().ys.last().unwrap();
    assert!((last("真ん中（今）") - 4.0 * PI).abs() < 1e-3 && (last("∫") - 4.0 * PI).abs() < 1e-9);
}

// ---------------------------------------------------------------- 5. 任意の代表点

#[test]
fn any_choice_gives_a_range() {
    let rows = [F, D1, D2, XI, ETA];
    let all = [("@xi pick", "any"), ("@eta pick", "any")];
    // ξ 1 つを任意に: 小片ごとに別々に選べるので、下の和から上の和まで
    let s = sheet(&rows, "R(f, {Delta}_1 × {Delta}_2 , {xi} )", &all).scene(rows.len());
    has(&s, "0.03125\\le R");
    has(&s, "\\le 0.46875");
    assert!(s.kind.contains("任意の代表点の2 重のリーマン和"));
    // x − y を [0,1]² の 3 × 3 等分で: Σξ_i/3 − Σζ_j/3 は 2/3 − 1/3 まで（同じ番号の点は、どの小片でも同じ）
    let s = sheet(&["{Delta}_1={partition}([0,1],3)", "{Delta}_2={partition}([0,1],3)", XI, ETA], "R(x-y, {Delta}_1 × {Delta}_2 ,( {xi} , {eta} ))", &all).scene(4);
    has(&s, "-0.333333\\le R");
    has(&s, "\\le 0.333333");
    // Σ で書いた和は、行の名前 τ のまま
    let s = sheet(&["{Delta}={partition}([0,1],3)", TAU, "f(x,y)=x-y", "{gamma}(t)=(t,t^(2))"], "@sum(k,1,3) f( {gamma} ( {tau}_(k))) @norm( {gamma} (t_(k))- {gamma} (t_(k-1)))", &[("@tau pick", "any")]).scene(4);
    has(&s, "f\\left(\\gamma\\left(\\tau_{k}\\right)\\right)");
    // x² y は上がるだけなので、(ξ_i, η_j) でも同じ
    let s = sheet(&rows, "R(f, {Delta}_1 × {Delta}_2 ,( {xi} , {eta} ))", &all).scene(rows.len());
    has(&s, "0.03125\\le R");
    has(&s, "0.46875");
}

// ---------------------------------------------------------------- 6. 合わない組・今までの読み

#[test]
fn mistakes_are_explained() {
    let rows = ["f(x)=x", "g(x,y)=x", CIRCLE, SPHERE, "{Delta}=[0,1]", "{Delta}_1=[0,1]", "{Delta}_2=[0,2]"];
    for (text, want) in [
        ("R(g, {Delta} )", "関数は 2 変数ですが、分割は 1 つです"),
        ("R(f, {Delta}_1 × {Delta}_2 )", "関数は 1 変数ですが、分割は 2 つです"),
        ("R(g, {Delta}_1 × {Delta}_2 ; {gamma} )", "図形は 1 変数ですが、分割は 2 つです"),
        ("R(g, {Delta}_1 × {Delta}_2 ;S)", "関数は 2 変数ですが、図形の成分は 3 つです"),
        ("R((x,y), {Delta}_1 × {Delta}_2 )", "値が数の関数"),
        ("R((1,2,3), {Delta} ; {gamma} )", "ベクトルの関数の成分は 3 つですが、図形は 2 次元"),
        ("R((1,2), {Delta}_1 × {Delta}_2 ;(u,v))", "1 つ次元の低い図形"),
        ("U(1, {Delta}_1 × {Delta}_2 ;S)", "図形を書かない"),
        ("R(c x, {Delta}_1 × {Delta}_2 )", "c が決まりません"),
        ("R(ln(x-5), {Delta}_1 × {Delta}_2 )", "代表点 (0, 0) で、関数の値がありません"),
    ] {
        let e = error(&rows, text);
        assert!(e.contains(want), "{text}: {e}");
    }
}

/// 決める行の無い代表点には、足すボタン
#[test]
fn missing_points_can_be_added() {
    let rows = [F, D1, D2, XI];
    let s = sheet(&rows, "R(f, {Delta}_1 × {Delta}_2 ,( {xi} , {eta} ))", &[]).scene(rows.len());
    assert!(s.problem.as_ref().unwrap().contains("η"));
    assert_eq!(row_button(&s, "選ぶ行を足す"), "\\eta_j\\in\\left[y_{j-1},y_j\\right]");
}

/// 分割の番号で決まる点の文字: Δ_1 は x・t・u、Δ_2 は y・v。書いた文字・数列・スライダーが先
#[test]
fn letters_of_the_nodes() {
    let rows = ["{Delta}_1=[0,1,3]", "{Delta}_2=[5,7,8]"];
    for (text, want) in [("x_1", 1.0), ("u_2", 3.0), ("y_1", 7.0), ("v_2", 8.0), ("@lap y_2", 1.0), ("@lap t_2", 2.0)] {
        close(value(&rows, &format!("0+{text}"), &[]), want);
    }
    close(value(&["{Delta}=[0,2]", "t_(k)=k^(2)"], "t_3", &[]), 9.0);
    close(value(&["{Delta}_2=[5,6,7]", "0=y_0<y_1<y_2=4"], "0+y_1", &[]), 2.0);
    close(sheet(&rows, "y=0+y_1", &[]).param("y1", 0.5).graph(2, &[0.0])[0], 0.5);
}

/// ふつうの 2 重の Σ・内積や外積の入った Σ・1 変数のリーマン和には、何も足さない
#[test]
fn usual_sums_stay() {
    let rows = ["f(x,y)=x^(2)y", "g(x)=x^(2)", "{Delta}=[0,1,2]"];
    for text in [
        "@sum(i,1,3) @sum(j,1,3) i j",
        "@sum(i,1,3) @sum(j,1,3) f(i,j)",
        "@sum(i,1,3) @sum(j,1,i) f(i,j)",
        "@sum(i,1,2) @sum(j,1,2) ((i)/(2))((j)/(2))((1)/(4))",
        "@sum(k,1,3) (k,1)*(1,k)",
        "@sum(k,1,3) @norm((1,0,k)×(0,1,k))",
        "@sum(i,1,2) @sum(j,1,2) x_(i) x_(j)",
    ] {
        let l = sheet(&rows, text, &[]).read(3).unwrap_or_else(|e| panic!("{text}: {e}"));
        assert!(l.over.is_none(), "{text}: {:?}", l.over);
    }
    close(value(&rows, "@sum(i,1,3) @sum(j,1,3) f(i,j)", &[]), 84.0);
    close(value(&rows, "@sum(k,1,3) (k,1)*(1,k)", &[]), 12.0);
    // 1 変数の和の左端は 0²·1 + 1²·1、スティルチェスの和の左端は 0·1 + 1·3
    close(value(&rows, "R(g, {Delta} )", &[]), 1.0);
    close(value(&rows, "R(x, {Delta} ;x^(2))", &[]), 3.0);
    // x, y の図形の偏微分 f_x・f_y は今までどおり
    close(value(&rows, "f_(x)(2,3)", &[]), 12.0);
}

/// 引数の名前での偏微分 S_u(a, b)
#[test]
fn partial_derivatives_by_the_name_of_an_argument() {
    close(value(&["h(u,v)=u^(2) v^(3)"], "h_(u)(3,2)", &[]), 48.0);
    close(value(&["h(u,v)=u^(2) v^(3)"], "h_(v)(3,2)", &[]), 108.0);
    // ‖S_u × S_v‖ = sin u
    close(value(&[SPHERE], "@norm(S_(u)(pi/6,1)×S_(v)(pi/6,1))", &[]), 0.5);
}

// ---------------------------------------------------------------- 7. 積分の行を、和の行に

/// 足す行の並びと知らせ（見出しの JSON のまま。\\ は 2 つずつ）
fn rows_of(rows: &[&str], source: &str, taken: &str) -> Result<String, String> {
    graph_core::definitions(&rows.iter().copied().chain([source]).collect::<Vec<_>>().join("\n"));
    graph_core::view_answer("sumrows", &format!("0;{taken}"), source, "", &[]).map(|a| a.head.replace("\\\\", "\\"))
}

fn contains(text: &str, parts: &[&str]) {
    for p in parts {
        assert!(text.contains(p), "「{p}」が無い: {text}");
    }
}

#[test]
fn integrals_become_rows() {
    // 長方形の上の 2 重積分: そのまま
    let r = rows_of(&[], "@intset((x,y),0<=x<=1,0<=y<=2; {d_A})(x y^(2))", "").unwrap();
    contains(&r, &["\\Delta_1=\\operatorname{partition}\\left(\\left[0,1\\right],8\\right)", "\\Delta_2=\\operatorname{partition}\\left(\\left[0,2\\right],8\\right)", "\\zeta_i\\in\\left[x_{i-1},x_i\\right]\",\"pick\":\"middle\",\"hide\":true}", "\\Delta_1\\times \\Delta_2,\\zeta\\right)\"}]", "\"note\":\"\""]);
    assert!(!r.contains("cases"));
    // 累次積分は、変数の名前が x・y の順に
    contains(&rows_of(&[], "@int(y,0,2)(@int(x,0,1)(x y))", "").unwrap(), &["\\Delta_1=\\operatorname{partition}\\left(\\left[0,1\\right],8\\right)"]);
    // 円板は、囲む正方形と、外では 0 の関数。名前は使われていないもの
    let r = rows_of(&["f(x,y)=1"], "@intset((x,y),x^(2)+y^(2)<=1; {d_A})(x^(2))", "f,Delta1,zeta").unwrap();
    contains(&r, &["g\\left(x,y\\right)=\\begin{cases}x^{2}&x^{2}+y^{2}\\le 1\\\\0&\\end{cases}", "\\left[-1,1\\right],8", "\\Delta_2=", "\\Delta_3=", "\\xi_i\\in", "長方形ではないので、長方形 [-1,1]×[-1,1] で囲み"]);
    // 内側の端が動く累次積分: 0 ≤ y ≤ x² の囲みは [0, 2]×[0, 4]
    let r = rows_of(&[], "@int(x,0,2)(@int(y,0,x^(2))(x y))", "").unwrap();
    contains(&r, &["0\\le y\\le x^{2}", "\\left[0,4\\right]", "[0,2]×[0,4]"]);
    // 名前の付いた範囲
    let r = rows_of(&["D= ⦃(x,y)∣abs(x)+abs(y)<=2⦄"], "@intset((x,y),(x,y)∈D; {d_A})(1)", "D").unwrap();
    contains(&r, &["\\left(x,y\\right)\\in D", "範囲 D は長方形ではない", "[-2,2]×[-2,2]"]);
}

#[test]
fn line_and_surface_integrals_become_rows() {
    let circle = "( cos s, sin s),0<=s<=2pi";
    let r = rows_of(&[], &format!("@intset({circle}; {{d_s}})(x^(2))"), "").unwrap();
    contains(&r, &["\\Delta=\\operatorname{partition}\\left(\\left[0,2\\pi\\right],12\\right)", "\\zeta_k\\in\\left[t_{k-1},t_k\\right]", "R\\left(x^{2},\\Delta,\\zeta;\\left(\\cos\\left(t\\right),\\sin\\left(t\\right)\\right)\\right)"]);
    let r = rows_of(&["F(x,y)=(-y,x)"], &format!("@intset({circle}; {{vec}},{{d_r}})(F)"), "F").unwrap();
    contains(&r, &["R\\left(F,\\Delta,\\zeta;"]);
    // 球面。変数の順は条件に出てくる順（今までの面積分の向き）
    let r = rows_of(&[], "@intset(( sin a cos b, sin a sin b, cos a),0<=b<=2pi,0<=a<=pi; {vec},{d_S})((x,y,z))", "").unwrap();
    contains(&r, &["\\Delta_1=\\operatorname{partition}\\left(\\left[0,2\\pi\\right],8\\right)", "\\sin\\left(v\\right)\\cos\\left(u\\right)", "\\zeta_i\\in\\left[u_{i-1},u_i\\right]"]);
}

#[test]
fn integrals_that_cannot_become_rows() {
    for (text, want) in [
        ("@int(x,0,1)(x)", "近似"),
        ("@intset((x,y),x^(2)+y^(2)=1; {d_s})(1)", "媒介変数"),
        ("@intset((x,y),x>=0,y>=0; {d_A})(e^(-x-y))", "限りがない"),
        ("@int(x,0,∞)(@int(y,0,1)(x y))", "∞"),
        ("x+1", "積分がありません"),
    ] {
        let e = rows_of(&[], text, "").unwrap_err();
        assert!(e.contains(want), "{text}: {e}");
    }
}

/// 代表点の印は、弦（底の線）を隠さない: 立てた短冊では上の辺、弦の色が値の 2D では初めは描かない。⚙ で消せる
#[test]
fn marks_do_not_hide_the_chords() {
    let rows = ["f(x,y)=2", CIRCLE, "{Delta}={partition}([0,2pi],4)", TAU];
    let text = "R(f,{Delta},{tau};{gamma})";
    let marks = |solid: bool, set: Option<bool>| {
        let mut s = sheet(&rows, text, &[]);
        if solid {
            s = s.solid();
        }
        if let Some(v) = set {
            s = s.set("points", v);
        }
        s.over(rows.len()).points.iter().filter(|l| l.name == "代表点").flat_map(points).collect::<Vec<_>>()
    };
    let up = marks(true, None);
    assert!(up.len() == 4 && up.iter().all(|p| (p[2] - 2.0).abs() < 1e-9), "{up:?}");
    assert!(marks(true, Some(false)).is_empty());
    assert!(marks(false, None).is_empty());
    assert_eq!(marks(false, Some(true)).len(), 4);
}
