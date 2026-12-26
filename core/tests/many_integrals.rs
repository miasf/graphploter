//! 重積分の次元・一部の変数だけの積分（周辺化）・アイバーソンの括弧（mi1）。文は `web/src/lib/latexMultiple.test.ts` の変換した形。
//! 答えは手計算（$V_n=\pi^{n/2}/\Gamma(n/2+1)$・累次積分に開いた行）で確かめる

use graph_core::equation::Space;
use graph_core::eval::Params;
use graph_core::exact::Outcome;
use num_complex::Complex64 as C;
use std::f64::consts::{E, PI};

fn params(ps: &[(&str, f64)]) -> Params {
    ps.iter().map(|(n, v)| (n.to_string(), C::new(*v, 0.0))).collect()
}

/// 点 (x, y) での式の値と、注
fn at(src: &str, defs: &str, ps: &[(&str, f64)], x: f64, y: f64) -> Result<(f64, Vec<String>), String> {
    graph_core::mesh::set_fixed_timing(true);
    let ps = params(ps);
    let mut rows = [src.to_string()];
    let _defs = graph_core::generic::install(defs, &mut rows, &ps)?;
    let e = graph_core::expand::expand(&graph_core::parser::parse_with(&rows[0], &graph_core::expand::names()).map_err(|e| e.to_string())?, &ps)?;
    let notes = graph_core::expand::notes();
    let p = graph_core::eval::Program::compile_with(&e, &["x", "y"], &ps)?;
    let mut out = [C::new(0.0, 0.0)];
    p.eval_batch(&[&[x], &[y]], &mut out);
    assert!(out[0].im == 0.0 || out[0].re.is_nan(), "{src}: {}", out[0]);
    Ok((out[0].re, notes))
}

fn near(src: &str, got: f64, want: f64, tol: f64) {
    assert!((got - want).abs() <= tol * (1.0 + want.abs()), "{src}: {got} ≠ {want}");
}

/// 値（10⁻¹⁰ まで）
fn is(src: &str, want: f64) {
    near(src, at(src, "", &[], 0.3, 0.4).unwrap_or_else(|e| panic!("{src}: {e}")).0, want, 1e-10);
}

fn fails(src: &str, part: &str) {
    match at(src, "", &[], 0.3, 0.4) {
        Err(e) => assert!(e.contains(part), "{src}: {e}"),
        Ok((v, _)) => panic!("{src}: {v}"),
    }
}

/// 厳密値の LaTeX
fn exact(src: &str, ps: &[(&str, f64)], want: &str) {
    let r = graph_core::exact::evaluate(src, &params(ps));
    assert!(matches!(r.outcome, Outcome::Found(_)), "{src}: {:?}", r.outcome);
    assert_eq!(r.latex, want, "{src}");
}

/// 領域の積分の文
fn over(vars: &str, conds: &str, f: &str) -> String {
    let d: Vec<String> = vars.split(',').map(|v| format!("{{d_{v}}}")).collect();
    format!("@intset(({vars}),{conds}; {})({f})", d.join(","))
}

const XYZW: &str = "x,y,z,w";
const BALL: &str = "x^(2)+y^(2)+z^(2)+w^(2)<=4";

#[test]
fn balls_simplices_and_boxes_in_four_and_more_dimensions() {
    is(&over(XYZW, BALL, "1"), 8.0 * PI * PI);
    is(&over(XYZW, BALL, "x^(2)"), 16.0 * PI * PI / 3.0);
    is(&over(XYZW, BALL, "x+y^(3)"), 0.0);
    is(&over(XYZW, "x>=0,y>=0,z>=0,w>=0, x+y+z+w<=2", "1"), 2.0 / 3.0);
    is(&over(XYZW, "x^(2)+4y^(2)+z^(2)+9w^(2)<=1", "1"), PI * PI / 12.0);
    is(&over(XYZW, "0<=x<=1,0<=y<=2,0<=z<=3,0<=w<=1", "1"), 6.0);
    is(&over(XYZW, "0<=x<=1,0<=y<=2,0<=z<=3,0<=w<=1", "x+y z"), 3.0 + 4.5 * 2.0);
    is(&over("x_1,x_2,x_3,x_4,x_5", "x_1^(2)+x_2^(2)+x_3^(2)+x_4^(2)+x_5^(2)<=1", "1"), 8.0 * PI * PI / 15.0);
    is(&over("x_1,x_2,x_3,x_4,x_5", "x_1^(2)+…+x_5^(2)<=1", "1"), 8.0 * PI * PI / 15.0);
    is(&over("x_1,x_2,x_3,x_4,x_5,x_6", "x_1^(2)+…+x_6^(2)<=1", "1"), PI.powi(3) / 6.0);
    is(&over("a,b,c,d,p,q,r", "a^2+b^2+c^2+d^2+p^2+q^2+r^2<1", "1"), 16.0 * PI.powi(3) / 105.0);
    // 絶対値の和・ずれた球・球殻
    is(&over(XYZW, "abs(x)+abs(y)+abs(z)+abs(w)<=1", "1"), 2.0 / 3.0);
    is(&over(XYZW, "(x-1)^2+y^2+(z+3)^2+w^2<=1", "x"), PI * PI / 2.0);
    is(&over(XYZW, "1<=x^2+y^2+z^2+w^2<=4", "1"), 7.5 * PI * PI);
    is(&over(XYZW, BALL, "exp(-x^2-y^2-z^2-w^2)"), PI * PI * (1.0 - 5.0 * (-4f64).exp()));
    // 中心で発散する中身（1/r²。∫ = 2π²∫ r dr）
    is(&over(XYZW, "x^2+y^2+z^2+w^2<=1", "1/(x^2+y^2+z^2+w^2)"), PI * PI);
    // 空の領域は 0
    is(&over(XYZW, "x^2+y^2+z^2+w^2<=-1", "1"), 0.0);
    is(&over(XYZW, "x>=0,y>=0,z>=0,w>=0,x+y+z+w<=-1", "1"), 0.0);
    is(&over(XYZW, "0<=x<=1,0<=y<=1,0<=z<=1,3<=w<=2", "e^(x y)"), 0.0);
}

#[test]
fn exact_values_in_many_dimensions() {
    exact(&over(XYZW, BALL, "1"), &[], r"8\pi^{2}");
    exact(&over(XYZW, BALL, "x^(2)"), &[], r"\frac{16\pi^{2}}{3}");
    exact(&over(XYZW, "x>=0,y>=0,z>=0,w>=0, x+y+z+w<=2", "1"), &[], r"\frac{2}{3}");
    exact(&over("x_1,x_2,x_3,x_4,x_5", "x_1^(2)+…+x_5^(2)<=1", "1"), &[], r"\frac{8\pi^{2}}{15}");
    exact(&over("x_1,x_2,x_3,x_4,x_5,x_6", "x_1^(2)+…+x_6^(2)<=1", "1"), &[], r"\frac{\pi^{3}}{6}");
    // スライダーの半径: V = π² r²/2
    exact(&over(XYZW, "x^2+y^2+z^2+w^2<=r", "1"), &[("r", 3.0)], r"\frac{9\pi^{2}}{2}");
    // 箱を超平面で切る（4 つの一様な乱数の和が 1.5 以下）: (1.5⁴ − 4·0.5⁴)/24
    exact(&over(XYZW, "0<=x<=1,0<=y<=1,0<=z<=1,0<=w<=1,x+y+z+w<=3/2", "1"), &[], r"\frac{77}{384}");
}

#[test]
fn numeric_regions_carry_an_error_estimate() {
    // 円板 2 つの積は、公式の形でない: π²。累次積分の点の和で求まる
    is(&over(XYZW, "x^2+y^2<=1,z^2+w^2<=1", "1"), PI * PI);
    // 単体の上の、多項式でない中身: ∫ e^{x+y+z+w} = ∫₀¹ s³/6 e^s ds = (6 − 2e)/6
    is(&over(XYZW, "x>=0,y>=0,z>=0,w>=0,x+y+z+w<=1", "e^(x+y+z+w)"), (6.0 - 2.0 * E) / 6.0);
    is(&over(XYZW, "0<=x<=1,0<=y<=x,0<=z<=y,0<=w<=z", "cos(x+y+z+w)"), {
        // 順番をほどくと、箱の 1/24: Re ((e^i − 1)/i)⁴/24
        let i = C::new(0.0, 1.0);
        (((i.exp() - 1.0) / i).powi(4)).re / 24.0
    });
    // 範囲に直せない条件: x⁴ + y⁴ + z⁴ + w⁴ + x²y² ≤ 1 の上。誤差の目安を書き、値はその中
    let src = over(XYZW, "x^4+y^4+z^4+w^4+x y z w<=1", "1");
    let (v, notes) = at(&src, "", &[], 0.0, 0.0).unwrap();
    let note = notes.iter().find(|n| n.contains("誤差の目安 ±")).unwrap_or_else(|| panic!("{notes:?}"));
    let error: f64 = note.split('±').nth(1).unwrap().parse().unwrap();
    assert!(error > 0.0 && error <= 0.1, "{note}");
    // 比べる値: x y z w の無い領域 (2Γ(5/4))⁴/Γ(2) = 10.8…。加えた項は奇関数で、2 次の寄与だけ体積を増やす
    assert!((10.7..11.2).contains(&v), "{v}");
    // 書いた桁は、誤差の目安より細かくない
    near(&src, (v / error).round() * error, v, 1e-12);
}

#[test]
fn endless_regions_have_a_reason() {
    fails(&over(XYZW, "x>=0,y>=0,z>=0,w>=0,x+y+z+w>=2", "1"), "収束を確かめられません");
    fails(&over(XYZW, "x^2+y^2<=1", "1"), "収束を確かめられません");
    // 決めていない文字は、スライダーを足すボタンの読める文で
    fails(&over(XYZW, "x^2+y^2+z^2+w^2<=c", "1"), "変数 'c' はここでは使えません");
    // 中身が小さくなれば、限りない領域でも値がある: (π/4)·… = (√π/2)⁴
    is(&over(XYZW, "x>=0,y>=0,z>=0,w>=0", "e^(-x^2-y^2-z^2-w^2)"), PI * PI / 16.0);
    is(&over(XYZW, "x>=0,y>=0,z>=0,w>=0", "e^(-x-2y-3z-4w)"), 1.0 / 24.0);
}

#[test]
fn iterated_integrals_of_four_and_more() {
    let nest = |ends: &[(&str, &str, &str)], f: &str| ends.iter().rev().fold(f.to_string(), |f, (v, a, b)| format!("@int({v},{a},{b})({f})"));
    let start = std::time::Instant::now();
    is(&nest(&[("w", "0", "2"), ("z", "0", "2"), ("y", "0", "2"), ("x", "0", "2")], "x y z w"), 16.0);
    is(&nest(&[("w", "0", "1"), ("z", "0", "2"), ("y", "0", "1"), ("x", "0", "1")], "(x+y)^2 z+w"), 2.0 * (7.0 / 6.0) + 1.0);
    is(&nest(&[("w", "0", "1"), ("z", "0", "1"), ("y", "0", "1"), ("x", "0", "1")], "e^(x+y) cos(z) w"), (E - 1.0).powi(2) * 1f64.sin() / 2.0);
    is(&nest(&[("a", "0", "1"), ("b", "0", "1"), ("c", "0", "1"), ("d", "0", "1"), ("p", "0", "1")], "a b c d p"), 1.0 / 32.0);
    // 端が外側の変数の式・向きの逆の端
    is(&nest(&[("x", "0", "1"), ("y", "0", "x"), ("z", "0", "y"), ("w", "0", "z")], "1"), 1.0 / 24.0);
    is(&nest(&[("x", "2", "0"), ("y", "0", "2"), ("z", "0", "2"), ("w", "0", "2")], "x y z w"), -16.0);
    is(&nest(&[("x", "0", "1"), ("y", "0", "1"), ("z", "0", "1"), ("w", "0", "1")], "1/(1+x y z w)"), 7.0 * PI.powi(4) / 720.0);
    assert!(start.elapsed().as_secs_f64() < 60.0);
    // 球を累次積分に開いた行と、領域で書いた行
    let r = |s: &str| format!("sqrt(4-{s})");
    let (rx, ry, rz) = (r("x^2"), r("x^2-y^2"), r("x^2-y^2-z^2"));
    is(&nest(&[("x", "-2", "2"), ("y", &format!("-{rx}"), &rx), ("z", &format!("-{ry}"), &ry), ("w", &format!("-{rz}"), &rz)], "1"), 8.0 * PI * PI);
    exact(&nest(&[("w", "0", "2"), ("z", "0", "2"), ("y", "0", "2"), ("x", "0", "2")], "x y z w"), &[], "16");
}

/// 残る文字 x, y の関数
fn function(src: &str, want: impl Fn(f64, f64) -> f64, tol: f64) {
    for (x, y) in [(0.0, 0.0), (0.3, -0.4), (-0.7, 0.2), (1.2, 1.1), (1.9, 0.1), (2.5, 0.0), (-1.5, 1.7), (0.0, -3.0)] {
        let (v, _) = at(src, "", &[], x, y).unwrap_or_else(|e| panic!("{src}: {e}"));
        near(&format!("{src} @ ({x}, {y})"), v, want(x, y), tol);
    }
}

#[test]
fn integrating_out_some_of_the_variables() {
    let root = |v: f64| v.max(0.0).sqrt();
    function("@intset((w),x^(2)+y^(2)+w^(2)<=4; {d_w})(1)", |x, y| 2.0 * root(4.0 - x * x - y * y), 1e-12);
    function("@intset((w),x^(2)+y^(2)+w^(2)<=4; {d_w})(w^(2)+x)", |x, y| { let h = root(4.0 - x * x - y * y); 2.0 * h.powi(3) / 3.0 + 2.0 * h * x }, 1e-12);
    function("@intset((w),abs(x)+ abs(w)<=1; {d_w})(1)", |x, _| 2.0 * (1.0 - x.abs()).max(0.0), 1e-12);
    function("@intset((w),x^(2)<=w<=x; {d_w})(w)", |x, _| if x > x * x { (x * x - x.powi(4)) / 2.0 } else { 0.0 }, 1e-9);
    function("@intset((s),x^2+4s^2+2s<=3; {d_s})(1)", |x, _| root(4.0 - 16.0 * (x * x - 3.0)) / 4.0, 1e-12);
    // 端のある範囲との重なり・球殻（抜ける区間）
    function("@intset((w),0<=w<=1,x^2+w^2<=1; {d_w})(1)", |x, _| root(1.0 - x * x), 1e-12);
    function("@intset((w),1<=x^2+w^2<=4; {d_w})(1)", |x, _| 2.0 * (root(4.0 - x * x) - root(1.0 - x * x)), 1e-12);
    function("@intset((w),x^2+w^2<=1; {d_w})(cos(w))", |x, _| 2.0 * root(1.0 - x * x).sin(), 1e-5);
    // 2 つを積分して、x と y を残す: 半径 √(4 − x² − y²) の円板
    function("@intset((z,w),x^(2)+y^(2)+z^(2)+w^(2)<=4; {d_z},{d_w})(1)", |x, y| PI * (4.0 - x * x - y * y).max(0.0), 1e-5);
    // 標本の点でたまたま 0 になる条件を、1 次式と読まない: [sin(200πs) ≤ x] の長さは 1/2 + arcsin(x)/π
    near("sin", at("@intset((s),0<=s<=1,sin(20π s)<=x; {d_s})(1)", "", &[], 0.3, 0.0).unwrap().0, 0.5 + 0.3f64.asin() / PI, 1e-3);
    // 空・開いた範囲
    function("@intset((w),w^2+x^2<=-1; {d_w})(1)", |_, _| 0.0, 0.0);
    fails("@intset((w),w>=x^2; {d_w})(1)", "収束しません");
    function("@intset((w),w>=x^2; {d_w})(e^(-w))", |x, _| (-x * x).exp(), 1e-6);
    fails("@intset((w),w^3+w x<=1; {d_w})(1)", "範囲");
}

#[test]
fn a_marginal_is_a_function_in_other_rows() {
    let f = "f(x,y)=@intset((w),x^(2)+y^(2)+w^(2)<=4; {d_w})(1)";
    let v = |src: &str| at(src, f, &[], 0.0, 0.0).unwrap_or_else(|e| panic!("{src}: {e}")).0;
    near("f(1,1)", v("f(1,1)"), 2.0 * 2f64.sqrt(), 1e-12);
    near("f(3,0)", v("f(3,0)"), 0.0, 0.0);
    // もう一度積分すると、球の体積 32π/3
    near("∬ f", v("@intset((x,y),x^2+y^2<=4; {d_x},{d_y})(f(x,y))"), 32.0 * PI / 3.0, 1e-8);
    near("∬ f の箱", v("@int(x,-2,2)(@int(y,-2,2)(f(x,y)))"), 32.0 * PI / 3.0, 1e-4);
}

#[test]
fn marginals_of_named_regions_and_inside_other_integrals() {
    let d = "D=⦃(x,w)∣x^2+w^2<=4,w>=0⦄";
    for x in [0.0, 1.0, -1.5, 2.5] {
        let (v, _) = at("@intset((w),(x,w)∈D; {d_w})(1)", d, &[], x, 0.0).unwrap();
        near(&format!("∫_D dw, x = {x}"), v, (4.0 - x * x).max(0.0).sqrt(), 1e-12);
    }
    // 外側の積分の変数で動く範囲: ∫₀¹ 2√s ds = 4/3
    is("@int(s,0,1)(@intset((w),w^2<=s; {d_w})(1))", 4.0 / 3.0);
    is(&format!("@int(s,-1,1)(@int(w,-1,1)({}))", when("w^2<=s")), 4.0 / 3.0);
}

#[test]
fn a_marginal_row_is_a_graph() {
    let look = graph_core::views::look("@intset((w),x^(2)+y^(2)+w^(2)<=4; {d_w})(1)", &Params::new(), &Space::standard(), [-3.0, 3.0, -3.0, 3.0, -3.0, 5.0], false, "");
    assert_eq!(look.map(|l| l.kind), Ok("z = f(x, y)".into()));
}

fn when(cond: &str) -> String {
    format!("@iverson( @cases(1, {cond}; 0) )")
}

#[test]
fn conditions_as_values() {
    let root = |v: f64| v.max(0.0).sqrt();
    function(&format!("@int(w,-3,3)({})", when("x^(2)+y^(2)+w^(2)<=4")), |x, y| 2.0 * root(4.0 - x * x - y * y), 1e-12);
    function(&format!("@int(w,0,3)({}w)", when("x^(2)+y^(2)+w^(2)<=4")), |x, y| (4.0 - x * x - y * y).max(0.0) / 2.0, 1e-12);
    function(&format!("@int(w,3,-3)({})", when("x^(2)+w^(2)<=4")), |x, _| -2.0 * root(4.0 - x * x), 1e-12);
    // 書いた範囲の行（integral_rows.tsv）の値
    let unit = |v: f64| v.clamp(0.0, 1.0);
    function("@int(s,0,1) @indicator(@cases(1,0<=s^2<=x;0))", |x, _| unit(root(x)), 1e-12);
    function("@int(s,0,1) @indicator(@cases(1,0<=4s(1-s)<=x;0))", |x, _| if x >= 1.0 { 1.0 } else if x >= 0.0 { 1.0 - root(1.0 - x) } else { 0.0 }, 1e-12);
    function("@int(s,0,1) @indicator(@cases(1,abs(s-1/2)<=x;0))", |x, _| unit(2.0 * x), 1e-12);
    function("@int(t,-1,1)(@cases(1,t<x;0))", |x, _| (x + 1.0).clamp(0.0, 2.0), 1e-12);
    function("@intset((t),t∈[0,x]; {d_t})(t^(2))", |x, _| x.max(0.0).powi(3) / 3.0, 1e-12);
    function("@intset((t),t∈[x,x+1]; {d_t})(2t)", |x, _| 2.0 * x + 1.0, 1e-12);
    // 積分の端で切れる
    function(&format!("@int(w,-1,1)({})", when("x^(2)+w^(2)<=4")), |x, _| 2.0 * root(4.0 - x * x).min(1.0), 1e-12);
    function("@int(w,-∞,∞)(@indicator( @cases(1, x^(2)+w^(2)<=1; 0) ))", |x, _| 2.0 * root(1.0 - x * x), 1e-12);
    function(&format!("{}+2{}", when("x>0"), when("(x>0)∧(y>0)")), |x, y| f64::from(x > 0.0) + 2.0 * f64::from(x > 0.0 && y > 0.0), 0.0);
    is(&format!("@sum(k,1,10) {}", when("3∣k")), 3.0);
    is(&format!("@sum(k,1,10) {}k", when("k≠3")), 52.0);
    is(&format!("@sum(k,1,10) {}", when("k>10")), 0.0);
    // スライダー a を動かす
    for (a, want) in [(1.5, 2.0), (1.0, 2.0), (0.25, 1.0), (0.0, 0.0), (-1.0, 0.0)] {
        let src = format!("@int(w,-1,1)({})", when("w^(2)<=a"));
        near(&format!("{src} a = {a}"), at(&src, "", &[("a", a)], 0.0, 0.0).unwrap().0, want, 1e-9);
    }
    exact(&format!("@int(w,-1,1)({})", when("w^(2)<=a")), &[("a", 0.5)], r"\sqrt{2}");
}

#[test]
fn a_moving_slider_is_noted() {
    let ps = params(&[("a", 2.0), ("b", 1.0)]);
    for src in [&over(XYZW, "x^2+y^2+z^2+w^2<=a", "b"), "@intset((w),x^2+w^2<=a; {d_w})(b)", &format!("@int(w,-1,1)({})", when("w^(2)+x<=a b"))] {
        let mut rows = [src.to_string()];
        let _defs = graph_core::generic::install("", &mut rows, &ps).unwrap();
        graph_core::expand::expand(&graph_core::parser::parse(&rows[0]).unwrap(), &ps).unwrap();
        let used = graph_core::expand::used_params();
        assert!(used.contains(&"a".to_string()), "{src}: {used:?}");
    }
}
