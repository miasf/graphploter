//! 中の積分に因子が掛かった累次積分・積分で決めた関数・スライダーと同じ字の集合の文字・測度の密度の等式。
//! 答えは手計算（$\int_{-\infty}^\infty\cos(kx)e^{-x^2}dx=\sqrt\pi e^{-k^2/4}$ など）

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

/// 前は、因子があると決まった点の粗い和になり、2.3114546998 が 2.4370742065 と出ていた
#[test]
fn factors_outside_the_inner_integral() {
    let whole = 2.311_454_699_588;
    is("@int(k,-10,10)(cos(k)@int(x,-6,6)(cos(k x)e^(-x^(2))))", whole);
    is("@int(k,-10,10)(cos(k)@int(x,-∞,∞)(cos(k x)e^(-x^(2))))", whole);
    is("@int(k,0,2)(@int(x,0,k)(x k)/(1+k))", 4.0 / 3.0 - 3f64.ln() / 2.0);
    is("@int(k,0,2)(-@int(x,0,k)(x))", -4.0 / 3.0);
    // 外の因子が、中の積分と同じ文字を使う
    is("@int(x,0,2)(x @int(x,0,1)(x^2))", 2.0 / 3.0);
    // 和の中の積分: ∫₀²(k + 3∫₀ᵏ x dx)dk = 2 + 4
    is("@int(k,0,2)(k+3@int(x,0,k)(x))", 6.0);
}

#[test]
fn functions_made_by_integrals() {
    let wave = "F(k)= @int(x,-∞,∞)(e^(-ikx)e^(-x^(2)))";
    is(&format!("{wave} ; @int(k,-10,10)(cos(k)F(k))"), 2.311_454_699_588);
    is(&format!("{wave} ; @int(k,-1,1)(abs(k)F(k))"), 4.0 * std::f64::consts::PI.sqrt() * (1.0 - (-0.25f64).exp()));
    is("G(k)= @int(x,0,∞)(e^(-x)cos(k x)) ; @int(k,0,3)(G(k))", 3f64.atan());
}

/// 集合の文字を q と決めて書き換えていたので、スライダー q のある区間が数直線の全体になっていた
#[test]
fn a_slider_with_the_name_of_the_bound_letter() {
    let nu = "nu (A)= @intset((x,y),(x,y)∈A; {d_x})(2x)";
    for q in ["q", "s", "p"] {
        is(&format!("${q}=0.3 ; {nu} ; nu([0,{q}])"), 0.09);
    }
    is(&format!("$q=0.3 ; $s=0.5 ; {nu} ; nu([q,q+s])"), 0.55);
    for name in ["rho", "phi", "sigma"] {
        is(&format!("{name} (A)= @intset((x,y),(x,y)∈A; {{d_x}})(3x^(2)) ; {name} ([0,2])"), 8.0);
    }
}

#[test]
fn density_equations() {
    let nu = "mu={lambda} ; nu (A)= @intset((x,y),(x,y)∈A; {d_x})(2x)";
    says(&format!("{nu} ; d nu =2x d mu"), TRUE);
    says(&format!("{nu} ; d nu =3x d mu"), FALSE);
    says(&format!("{nu} ; d nu =2x dx"), TRUE);
    says(&format!("{nu} ; d nu =x^2 dx"), FALSE);
    // 重みのある点も比べる
    says("nu=2{lambda}+2{delta}_1 ; mu={lambda}+{delta}_1 ; d nu=2 d mu", TRUE);
    says("nu=2{lambda}+3{delta}_1 ; mu={lambda}+{delta}_1 ; d nu=2 d mu", FALSE);
    // 絶対連続でない
    says("nu=2{lambda}+2{delta}_1 ; d nu=2 dx", FALSE);
    is("nu=(1/2){lambda}+(1/2){delta}_0 ; ((d {nu}_(ac))/(d {lambda}))(1)", 0.5);
}

/// ベクトル場 X の L_X はリー微分、関数の δf は余微分（0）。文字に決めてあれば、その値
#[test]
fn geometry_letters() {
    let turn = "X(x,y)=(-y,x) ; f(x,y)=x^(2)+y^(2)";
    says(&format!("{turn} ; L_(X) f=0"), TRUE);
    says(&format!("{turn} ; L_(X) f=1"), FALSE);
    says("f(x,y)=x^(2)y ; {delta} f=0", TRUE);
    says("f(x,y)=x^(2)y ; {delta} f=1", FALSE);
}

/// 場合分けの条件 (x,y)≠(0,0) は x≠0 ∨ y≠0、(x,y)=(0,0) は x=0 ∧ y=0
#[test]
fn tuple_conditions_in_cases() {
    let f = "f(x,y)=@cases(((xy)/(x^(2)+y^(2))), (x,y)≠(0,0); 0, (x,y)=(0,0))";
    is(&format!("{f} ; f(1,1)"), 0.5);
    is(&format!("{f} ; f(0,0)"), 0.0);
    // 片方だけ 0 の点も、場合分けの 1 つ目
    is("g(x,y)=@cases(1, (x,y)≠(0,0); 0) ; g(0,3)", 1.0);
    is("g(x,y)=@cases(1, (x,y)≠(1,2); 0) ; g(1,2)", 0.0);
    // 点を書いた微分も、定義の極限で
    is(&format!("{f} ; f_(x)(0,0)"), 0.0);
    let (_, said) = look(f);
    assert!(!said.contains("使えません"), "{said}");
}
