//! 式を決めていない関数の微分の公式（core/src/derivatives/unknown.rs）と、決めていない場の ∇（core/src/derivatives/any_field.rs）。
//! $f\cdot x$ と読んで $\frac d{dx}f(x)=f$、$\nabla(fg)=\mathbf 0$ と答えないこと

#[path = "common/view.rs"]
mod view;

use view::Sheet;

fn read(rows: &[&str]) -> Result<String, String> {
    Sheet::new(rows).set("line", true).read(rows.len() - 1).map(|l| l.kind)
}

#[test]
fn rules_of_differentiation() {
    for (rows, want) in [
        (&["@diff(x) f(x)"][..], "f′(x)"),
        (&["@diff(x,2) f(x)"], "f″(x)"),
        (&["@diff(y) f(y)"], "f′(y)"),
        (&["@diff(x) (f(x)g(x))"], "f(x)g′(x)+g(x)f′(x)"),
        (&["@diff(x) (u(x)v(x))"], "u(x)v′(x)+v(x)u′(x)"),
        (&["@diff(x) ((f(x))/(g(x)))"], "(g(x)f′(x)−f(x)g′(x))/(g(x)²)"),
        (&["@diff(x) f(g(x))"], "g′(x)f′(g(x))"),
        (&["@diff(x) f(x)^(2)"], "2f(x)f′(x)"),
        (&["@diff(x) ln f(x)"], "(f′(x))/(f(x))"),
        (&["@diff(x) c f(2x)"], "2cf′(2x)"),
        (&["@diff(x) f^(-1)(x)"], "1/f′(f⁻¹(x))"),
        (&["@diff(x) @int(t,0,x) f(t)"], "f(x)"),
        (&["@diff(t) f(x(t),y(t))"], "x′(t)f_x(x(t), y(t))+y′(t)f_y(x(t), y(t))"),
        (&["@diff(x) f(2x,x^(2))"], "2xf_y(2x, x²)+2f_x(2x, x²)"),
        (&["f(x)=x^(2)", "@diff(x) (f(x)g(x))"], "g′(x)x²+2xg(x)"),
        // 数の文字は今までどおり
        (&["@diff(x) a(x+1)"], "a"),
    ] {
        let got = read(rows);
        assert_eq!(got.as_deref(), Ok(format!("式のまま計算すると: {want}").as_str()), "{rows:?}");
    }
}

#[test]
fn nabla_of_unknown_fields_is_not_zero() {
    for row in ["@grad (fg)", "@lap (fg)", "@grad (f/g)", "@grad ( {vec_F} * {vec_G} )", "@div ( {vec_F} × {vec_G} )"] {
        let got = read(&[row]);
        assert!(got.as_ref().is_err_and(|e| e.contains("決まっていません")), "{row}: {got:?}");
    }
    let got = read(&["@grad (fg)=f @grad g+g @grad f"]);
    assert!(got.as_ref().is_ok_and(|k| k.starts_with("成り立つ（真）")), "{got:?}");
}
