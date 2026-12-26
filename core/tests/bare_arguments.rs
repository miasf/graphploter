//! 括弧の無い関数の引数をどこで切るか（#377。12-26 に sin xy = sin(xy) へ）。左の書き方が、右の括弧を全部付けた書き方と同じ構文木になる。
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
        ("sin pi ab", "sin(pi*a*b)"),
        ("cos ix", "cos(i*x)"),
        // 前後の因子
        ("a sin bx", "a*sin(b*x)"),
        ("e^(-x) cos bx", "e^(-x)*cos(b*x)"),
        ("cos bxe^(x)", "cos(b*x)*e^(x)"),
        ("sin n theta cos m phi", "sin(n*theta)*cos(m*phi)"),
        ("(( sin nx)/(n))", "sin(n*x)/n"),
    ]);
}

/// 続けて書いた文字の積は、座標の後ろでも、座標が無くても、全体が引数（sin xy = sin(xy)）
#[test]
fn letters_written_together_are_one_argument() {
    table(&[
        ("sin xy", "sin(x*y)"),
        ("ln xy", "ln(x*y)"),
        ("cos xyz", "cos(x*y*z)"),
        ("sin a x y", "sin(a*x*y)"),
        ("sin 2t y", "sin(2*t*y)"),
        ("sin 2 pi xy", "sin(2*pi*x*y)"),
        ("sin xx", "sin(x*x)"),
        ("sin x a", "sin(x*a)"),
        ("sin x pi", "sin(x*pi)"),
        ("sin theta phi", "sin(theta*phi)"),
        ("cos theta x", "cos(theta*x)"),
        ("sin x^(2)y", "sin(x^(2)*y)"),
        ("sin ^(2)xy", "(sin(x*y))^(2)"),
        ("sin a^(x)x", "sin(a^(x)*x)"),
        ("(( sin xy)/(xy))", "sin(x*y)/(x*y)"),
        ("x sin xy cos yz", "x*sin(x*y)*cos(y*z)"),
        ("sin xye^(x)", "sin(x*y)*e^(x)"),
        ("sin ab", "sin(a*b)"),
        ("sin ab cos x", "sin(a*b)*cos(x)"),
        ("ln ab", "ln(a*b)"),
    ]);
}

/// 続きが別の因子の形は、前のまま
#[test]
fn separate_factors_stay_outside() {
    table(&[
        ("sin x cos y", "sin(x)*cos(y)"),
        ("cos xe^(x)", "cos(x)*e^(x)"),
        ("sin a cos b", "sin(a)*cos(b)"),
        ("x sin x", "x*sin(x)"),
        ("sin 2 cos x", "sin(2)*cos(x)"),
        // 括弧・掛け算の記号で切った形
        ("cos (b)x", "cos(b)*x"),
        ("sin b*x", "sin(b)*x"),
        ("ln a sin x", "ln(a)*sin(x)"),
        ("sin a e^(x)", "sin(a)*e^(x)"),
        ("sin b(x+1)", "sin(b)*(x+1)"),
        // 微分形式の dx
        ("sin a dx", "sin(a)*d*x"),
        ("sin x dy", "sin(x)*d*y"),
        ("cos xy d theta", "cos(x*y)*d*theta"),
        // 文字の後ろの虚数単位は、掛ける i
        ("cos t+ sin t i", "cos(t)+sin(t)*i"),
        // 足し引き・割り算・関係の前で終わる
        ("sin xy+z", "sin(x*y)+z"),
        ("sin xy-xy", "sin(x*y)-x*y"),
        ("sin xy/2", "sin(x*y)/2"),
        ("sin x(y+1)", "sin(x)*(y+1)"),
        ("sin xy(z+1)", "sin(x*y)*(z+1)"),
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

/// アプリの書き出しは、関数の後ろの文字を引数と読まれない形（前に置くか、`\,` で離す）にする
#[test]
fn printed_products_keep_letters_outside() {
    use graph_core::exact::{convert_source, latex};
    let params = graph_core::eval::Params::new();
    let _d = graph_core::expand::install(graph_core::expand::Defs::parse("", &params));
    for src in ["sin(x)*y", "x*sin(x)*y", "ln(x)*y", "cos(t)*x^2", "sin(z)*x*y", "sin(x)*pi", "sin(x)*cos(y)*z", "sin(x)^2*y", "ln(2)*x*pi", "sin(t)*u*cos(v)"] {
        let t = convert_source(src, &params).0.unwrap_or_else(|e| panic!("{src}: {e:?}")).term;
        let tex = latex::to_latex(&t, &latex::Style::default());
        println!("{src} → {tex}");
        // 関数の名前の後の 1 文字（か 1 つの数・命令）の次が、文字ならだめ
        for f in ["\\sin", "\\cos", "\\ln"] {
            for (at, _) in tex.match_indices(f) {
                let mut rest = tex[at + f.len()..].trim_start_matches(|c: char| c == '^' || c == '{' || c == '}' || c.is_ascii_digit() || c == ' ');
                rest = if let Some(r) = rest.strip_prefix('\\') { r.trim_start_matches(|c: char| c.is_ascii_alphabetic()) } else { rest.get(1..).unwrap_or("") };
                let next = rest.trim_start();
                let command = ["\\sin", "\\cos", "\\ln", "\\,", "\\left", "\\right"].iter().any(|c| next.starts_with(c));
                assert!(command || !next.starts_with(|c: char| c.is_ascii_alphabetic() || c == '\\'), "{src} → {tex}");
            }
        }
    }
}
