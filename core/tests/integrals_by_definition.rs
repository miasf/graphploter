//! 積分で決めた関数の主張（ラプラス変換・フーリエ変換・たたみ込みの定義の式）と、係数が有理数でないガウス積分。真と偽を対で

#[path = "common/view.rs"]
mod view;
use view::Sheet;

fn kind(rows: &[&str]) -> String {
    Sheet::new(rows).set("line", true).read(rows.len() - 1).map(|l| l.kind).unwrap_or_else(|e| e)
}

fn check(defs: &[&str], claims: &[(&str, bool)]) {
    for (claim, truth) in claims {
        let rows: Vec<&str> = defs.iter().copied().chain([*claim]).collect();
        let said = kind(&rows);
        assert!(if *truth { said.contains("成り立つ（真）") } else { said.starts_with("成り立たない（偽）") }, "{claim} → {said}");
    }
}

#[test]
fn gaussians_with_irrational_rates() {
    check(&[], &[
        ("@int(x,-∞,∞)(e^(- pi x^(2))) =1", true),
        ("@int(x,-∞,∞)(e^(- pi x^(2))) =2", false),
        ("@int(x,0,∞)(e^(- pi x^(2))) =1/2", true),
        ("@int(x,-∞,∞)(x^2 e^(- pi x^(2))) =1/(2 pi)", true),
        ("@int(x,-∞,∞)(e^(- sqrt(2) x^(2)+x)) = sqrt(pi/sqrt(2)) e^(1/(4 sqrt(2)))", true),
        ("@int(x,0,∞)(x e^(- sqrt(2) x)) =1/2", true),
        ("@int(x,0,∞)(x e^(- sqrt(2) x)) =1/sqrt(2)", false),
    ]);
}

#[test]
fn laplace_transforms_from_the_definition() {
    check(&["F(s)=@int(t,0,∞)(e^(-st) sin t)"], &[("F(s)=1/(s^2+1)", true), ("F(s)=1/(s^2+2)", false), ("F(2)=1/5", true)]);
    check(&["g(t)=t^2", "G(s)=@int(t,0,∞)(g(t)e^(-st))"], &[("G(s)=2/s^3", true), ("G(s)=1/s^3", false)]);
    check(&[], &[("@at(@laplace(t)(t),x,s) =1/s^2", true), ("@at(@laplace(t)(t),x,s) =1/s", false)]);
}

#[test]
fn fourier_transforms_and_convolutions_from_the_definition() {
    let wave = ["f(x)=e^(- pi x^2)", "{hat_f}({xi})=@int(x,-∞,∞)(f(x)e^(-2 pi i x {xi}))"];
    check(&wave, &[("{hat_f}(0)=1", true), ("{hat_f}(0)=2", false)]);
    let folded = ["f(x)=e^(-x^2)", "g(x)=e^(-x^2)", "h(x)=@int(t,-∞,∞)(f(t)g(x-t))"];
    check(&folded, &[("h(0)=sqrt(pi/2)", true), ("h(0)=sqrt(pi)", false)]);
}
