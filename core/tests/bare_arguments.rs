//! 括弧の無い関数の引数をどこで切るか（#377）。左の書き方が、右の括弧を全部付けた書き方と同じ構文木になる。
//! 文字列は latex.ts が LaTeX から作る形（`y=\cos\omega t` → `y= cos {omega} t`）。

use graph_core::parser::{parse, parse_with};

fn table(rows: &[(&str, &str)]) {
    let bad: Vec<String> = rows
        .iter()
        .filter_map(|(a, b)| {
            let (x, y) = (parse(a).unwrap_or_else(|e| panic!("{a}: {}", e.message)), parse(b).unwrap_or_else(|e| panic!("{b}: {}", e.message)));
            (x != y).then(|| format!("{a}\n  期待 {b} = {y:?}\n  実際 {x:?}"))
        })
        .collect();
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}

/// 係数の文字（座標でない文字）で始まり座標で終わる積は、全体が引数
#[test]
fn letter_coefficients_belong_to_the_argument() {
    table(&[
        ("cos bx", "cos(b*x)"),
        ("sin ax", "sin(a*x)"),
        ("ln bx", "ln(b*x)"),
        ("log ax", "log(a*x)"),
        ("arcsin ax", "arcsin(a*x)"),
        ("exp ax", "exp(a*x)"),
        ("sech ax", "sech(a*x)"),
        ("@logbase(2) bx", "@logbase(2)(b*x)"),
        ("sin ax+b", "sin(a*x)+b"),
        ("sin ax-b", "sin(a*x)-b"),
        ("cos ^(2)bx", "(cos(b*x))^(2)"),
        ("sin 2 pi fx", "sin(2*pi*f*x)"),
        ("cos {omega} t", "cos({omega}*t)"),
        ("cos {omega}_0t", "cos({omega}_0*t)"),
        ("cos {omega}_(n)t", "cos({omega}_(n)*t)"),
        ("cos {k_N} x", "cos({k_N}*x)"),
        ("sin nx", "sin(n*x)"),
        ("sin a_1x", "sin(a_1*x)"),
        ("sin a_(n)x", "sin(a_(n)*x)"),
        ("sin 2ax", "sin(2*a*x)"),
        ("sin abx", "sin(a*b*x)"),
        ("sin n theta", "sin(n*theta)"),
        ("sin kr", "sin(k*r)"),
        ("sin a^(2)x^(3)", "sin(a^(2)*x^(3))"),
        ("cos 3^(n)x", "cos(3^(n)*x)"),
        // 定数の係数（同じ所で切れていた: sin(π)·x）
        ("sin pi x", "sin(pi*x)"),
        ("sin n pi x", "sin(n*pi*x)"),
        // 座標で終わらなくても、π の後ろの文字は引数（sin 2πa と同じ）
        ("sin pi a", "sin(pi*a)"),
        ("sin ^(2) pi a", "(sin(pi*a))^(2)"),
        ("cos pi {alpha}+1", "cos(pi*{alpha})+1"),
        ("sin pi ab", "sin(pi*a)*b"),
        ("cos ix", "cos(i*x)"),
        // 前後の因子
        ("a sin bx", "a*sin(b*x)"),
        ("e^(-x) cos bx", "e^(-x)*cos(b*x)"),
        ("cos bxe^(x)", "cos(b*x)*e^(x)"),
        ("sin n theta cos m phi", "sin(n*theta)*cos(m*phi)"),
        ("(( sin nx)/(n))", "sin(n*x)/n"),
        ("sin a x y", "sin(a*x)*y"),
    ]);
}

/// 続きが別の因子の形は、前のまま
#[test]
fn separate_factors_stay_outside() {
    table(&[
        ("sin x cos y", "sin(x)*cos(y)"),
        ("cos xe^(x)", "cos(x)*e^(x)"),
        ("sin a cos b", "sin(a)*cos(b)"),
        ("ln xy", "ln(x)*y"),
        ("x sin x", "x*sin(x)"),
        ("sin xx", "sin(x)*x"),
        ("sin x a", "sin(x)*a"),
        ("sin theta phi", "sin(theta)*phi"),
        ("cos theta x", "cos(theta)*x"),
        ("cos t x", "cos(t)*x"),
        ("sin 2t y", "sin(2*t)*y"),
        ("sin 2 cos x", "sin(2)*cos(x)"),
        // 括弧・掛け算の記号で切った形
        ("cos (b)x", "cos(b)*x"),
        ("sin b*x", "sin(b)*x"),
        // 座標で終わらない積（sin(a)·b とも sin(ab) とも書く）
        ("sin ab", "sin(a)*b"),
        ("sin ab cos x", "sin(a)*b*cos(x)"),
        ("ln a sin x", "ln(a)*sin(x)"),
        ("sin a e^(x)", "sin(a)*e^(x)"),
        ("sin b(x+1)", "sin(b)*(x+1)"),
        ("sin a^(x)x", "sin(a^(x))*x"),
        // 微分形式の dx
        ("sin a dx", "sin(a)*d*x"),
    ]);
}

/// 定義した関数の名前は係数にしない
#[test]
fn defined_functions_are_not_coefficients() {
    let names = ["f".to_string()];
    let same = |a: &str, b: &str| assert_eq!(parse_with(a, &names).unwrap(), parse_with(b, &names).unwrap(), "{a}");
    same("sin f(x)", "sin(f(x))");
    same("sin a f(x)", "sin(a)*f(x)");
    same("sin af(x)y", "sin(a)*f(x)*y");
}
