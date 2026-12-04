//! 文字の性質と条件（`core/src/exact/assume.rs`。計画 `docs/plan-exact-core.md` の EX8 の完了の条件）

use graph_core::eval::Params;
use graph_core::exact::assume::{self, Assumptions, Condition, Props, Sign};
use graph_core::exact::term::{add, call, mul, neg, pow, Atom, Term};
use graph_core::exact::{ball, diff, evaluate, latex, Outcome};
use graph_core::functions::Func;

fn sym(s: &str) -> Term {
    Term::Sym(s.into())
}

fn pi() -> Term {
    Term::Atom(Atom::Pi)
}

fn sqrt(t: Term) -> Term {
    pow(t, Term::rat(1, 2))
}

fn sq(t: Term) -> Term {
    pow(t, Term::int(2))
}

fn abs(t: Term) -> Term {
    call(Func::Abs, vec![t])
}

fn minus_one_to(t: Term) -> Term {
    pow(Term::int(-1), t)
}

fn tex(t: &Term) -> String {
    latex::to_latex(t, &latex::Style::default())
}

fn integer(name: &str) -> Assumptions {
    Assumptions::new().with(name, Props::INTEGER)
}

/// 書き換えた式が、性質を満たす値（[`assume::sample_points`]）でもとの式と同じ値になる
fn same_values(t: &Term, u: &Term, a: &Assumptions) {
    let mut names = Vec::new();
    for v in ["n", "m", "k", "x", "y"] {
        if a.get(v) != Props::NONE {
            names.push(v.to_string());
        }
    }
    let mut checked = 0;
    for p in assume::sample_points(&names, a, 8) {
        let (mut x, mut y) = (t.clone(), u.clone());
        for (name, v) in &p {
            x = diff::subst(&x, name, v);
            y = diff::subst(&y, name, v);
        }
        let d = add(vec![x, neg(y)]);
        let Ok(b) = ball::value(&d, 128) else { continue };
        assert!(b.contains_zero(), "{} と {} が {p:?} で違う", tex(t), tex(u));
        checked += 1;
    }
    assert!(checked >= 3, "{} を確かめられた点が {checked} 個", tex(t));
}

#[test]
fn integer_multiples_of_pi() {
    let a = integer("n");
    let n = sym("n");
    let n_pi = mul(vec![n.clone(), pi()]);
    // n が整数で cos nπ = (−1)^n、sin nπ = 0、tan nπ = 0
    assert_eq!(assume::refine(&call(Func::Cos, vec![n_pi.clone()]), &a), minus_one_to(n.clone()));
    assert_eq!(assume::refine(&call(Func::Sin, vec![n_pi.clone()]), &a), Term::zero());
    assert_eq!(assume::refine(&call(Func::Tan, vec![n_pi.clone()]), &a), Term::zero());
    // sin (2n+1)π/2 = (−1)^n、cos (2n+1)π/2 = 0
    let odd_half = mul(vec![add(vec![mul(vec![Term::int(2), n.clone()]), Term::one()]), pi(), Term::rat(1, 2)]);
    assert_eq!(assume::refine(&call(Func::Sin, vec![odd_half.clone()]), &a), minus_one_to(n.clone()));
    assert_eq!(assume::refine(&call(Func::Cos, vec![odd_half.clone()]), &a), Term::zero());
    // cos 2nπ = 1、sin(x + nπ) = (−1)^n sin x
    let two_n_pi = mul(vec![Term::int(2), n.clone(), pi()]);
    assert_eq!(assume::refine(&call(Func::Cos, vec![two_n_pi]), &a), Term::one());
    let a2 = integer("n").with("x", Props::REAL);
    let shifted = call(Func::Sin, vec![add(vec![sym("x"), n_pi.clone()])]);
    assert_eq!(assume::refine(&shifted, &a2), mul(vec![minus_one_to(n.clone()), call(Func::Sin, vec![sym("x")])]));
    // e^{2πin} = 1、e^{iπn} = (−1)^n
    let i = Term::Atom(Atom::I);
    assert_eq!(assume::refine(&pow(Term::Atom(Atom::E), mul(vec![Term::int(2), pi(), i.clone(), n.clone()])), &a), Term::one());
    assert_eq!(assume::refine(&pow(Term::Atom(Atom::E), mul(vec![pi(), i, n.clone()])), &a), minus_one_to(n.clone()));
    // (−1)^{2n} = 1、(−1)^{2n+1} = −1、(−1)^{n+2} = (−1)^n、(−1)^{3n} = (−1)^n
    assert_eq!(assume::refine(&minus_one_to(mul(vec![Term::int(2), n.clone()])), &a), Term::one());
    assert_eq!(assume::refine(&minus_one_to(add(vec![mul(vec![Term::int(2), n.clone()]), Term::one()])), &a), Term::int(-1));
    assert_eq!(assume::refine(&minus_one_to(add(vec![n.clone(), Term::int(2)])), &a), minus_one_to(n.clone()));
    assert_eq!(assume::refine(&minus_one_to(mul(vec![Term::int(3), n.clone()])), &a), minus_one_to(n.clone()));
    // cos² nπ = 1（(−1)^n の 2 乗）
    assert_eq!(assume::refine(&sq(call(Func::Cos, vec![n_pi.clone()])), &a), Term::one());
    // 値が同じ（性質を満たす値で確かめる）
    for t in [call(Func::Cos, vec![n_pi.clone()]), call(Func::Sin, vec![odd_half]), shifted, minus_one_to(add(vec![n.clone(), Term::int(2)]))] {
        same_values(&t, &assume::refine(&t, &a2), &a2);
    }
}

#[test]
fn unknown_properties_keep_the_form() {
    let n = sym("n");
    let cos_n_pi = call(Func::Cos, vec![mul(vec![n.clone(), pi()])]);
    // n の性質が分からなければそのまま（実数と分かっても、整数でなければそのまま）
    assert_eq!(assume::refine(&cos_n_pi, &Assumptions::new()), cos_n_pi);
    assert_eq!(assume::refine(&cos_n_pi, &Assumptions::new().with("n", Props::REAL)), cos_n_pi);
    let a = integer("n");
    // 偶奇の分からない半分の倍・π の倍でない中身はそのまま
    for t in [
        call(Func::Cos, vec![mul(vec![n.clone(), pi(), Term::rat(1, 2)])]),
        call(Func::Sin, vec![n.clone()]),
        call(Func::Cos, vec![mul(vec![n.clone(), pi(), sym("x")])]),
        minus_one_to(mul(vec![n.clone(), Term::rat(1, 2)])),
    ] {
        assert_eq!(assume::refine(&t, &a.clone().with("x", Props::REAL)), t, "{}", tex(&t));
    }
}

#[test]
fn square_roots_of_squares() {
    let x = sym("x");
    let real = Assumptions::new().with("x", Props::REAL);
    let nonneg = Assumptions::new().with("x", Props::NONNEG);
    let root = sqrt(sq(x.clone()));
    // x が実数で √(x²) = |x|、0 以上で x、性質が無ければそのまま
    assert_eq!(assume::refine(&root, &real), abs(x.clone()));
    assert_eq!(assume::refine(&root, &nonneg), x.clone());
    assert_eq!(assume::refine(&root, &Assumptions::new()), root);
    // 0 でないと分かっても、実数と分からなければそのまま（複素数の √(z²) は ±z）
    assert_eq!(assume::refine(&root, &Assumptions::new().with("x", Props::NONZERO)), root);
    // |x| = x（0 以上）、−x（負）。実数だけならそのまま
    assert_eq!(assume::refine(&abs(x.clone()), &nonneg), x.clone());
    assert_eq!(assume::refine(&abs(x.clone()), &Assumptions::new().with("x", Props::NEGATIVE)), neg(x.clone()));
    assert_eq!(assume::refine(&abs(x.clone()), &real), abs(x.clone()));
    // (x⁴)^{1/2} = x²、(x²)^{3/2} = |x|³、√(4x²) = 2|x|、√(x²y²) = |x||y|
    assert_eq!(assume::refine(&sqrt(pow(x.clone(), Term::int(4))), &real), sq(x.clone()));
    assert_eq!(assume::refine(&pow(sq(x.clone()), Term::rat(3, 2)), &real), pow(abs(x.clone()), Term::int(3)));
    assert_eq!(assume::refine(&sqrt(mul(vec![Term::int(4), sq(x.clone())])), &real), mul(vec![Term::int(2), abs(x.clone())]));
    let xy = Assumptions::new().with("x", Props::REAL).with("y", Props::REAL);
    let y = sym("y");
    assert_eq!(assume::refine(&sqrt(mul(vec![sq(x.clone()), sq(y.clone())])), &xy), mul(vec![abs(x.clone()), abs(y.clone())]));
    // |x|² = x²（実数）
    assert_eq!(assume::refine(&sq(abs(x.clone())), &real), sq(x.clone()));
    // 奇数乗の根は、負の数の主値が複素数になるのでそのまま: (x³)^{1/3}
    let cube = pow(pow(x.clone(), Term::int(3)), Term::rat(1, 3));
    assert_eq!(assume::refine(&cube, &real), cube);
    assert_eq!(assume::refine(&cube, &nonneg), x.clone());
    // ln e^x = x（実数）、e^{2 ln x} = x²（正）
    assert_eq!(assume::refine(&call(Func::Ln, vec![pow(Term::Atom(Atom::E), x.clone())]), &real), x.clone());
    let pos = Assumptions::new().with("x", Props::POSITIVE);
    assert_eq!(assume::refine(&pow(Term::Atom(Atom::E), mul(vec![Term::int(2), call(Func::Ln, vec![x.clone()])])), &pos), sq(x.clone()));
    for t in [root, sqrt(mul(vec![Term::int(4), sq(x.clone())])), pow(sq(x.clone()), Term::rat(3, 2)), sq(abs(x.clone()))] {
        same_values(&t, &assume::refine(&t, &real), &real);
    }
}

#[test]
fn logarithm_of_products() {
    // ln(ab) = ln a + ln b は両方が正のときだけ（EX9 の変形に使う。正規化と refine ではしない）
    let (x, y) = (sym("x"), sym("y"));
    let t = call(Func::Ln, vec![mul(vec![x.clone(), y.clone()])]);
    let both = Assumptions::new().with("x", Props::POSITIVE).with("y", Props::POSITIVE);
    assert_eq!(assume::expand_log(&t, &both), add(vec![call(Func::Ln, vec![x.clone()]), call(Func::Ln, vec![y.clone()])]));
    assert_eq!(assume::expand_log(&t, &Assumptions::new().with("x", Props::POSITIVE).with("y", Props::REAL)), t);
    assert_eq!(assume::refine(&t, &both), t);
}

#[test]
fn signs() {
    let (x, y, n) = (sym("x"), sym("y"), sym("n"));
    let real = Assumptions::new().with("x", Props::REAL);
    assert_eq!(assume::sign(&add(vec![sq(x.clone()), Term::one()]), &real), Sign::Pos);
    assert_eq!(assume::sign(&sq(x.clone()), &real), Sign::NonNeg);
    assert_eq!(assume::sign(&neg(add(vec![sq(x.clone()), Term::one()])), &real), Sign::Neg);
    assert_eq!(assume::sign(&pow(Term::Atom(Atom::E), x.clone()), &real), Sign::Pos);
    assert_eq!(assume::sign(&abs(x.clone()), &real), Sign::NonNeg);
    assert_eq!(assume::sign(&x, &real), Sign::Unknown);
    assert_eq!(assume::sign(&x, &Assumptions::new()), Sign::Unknown);
    assert_eq!(assume::sign(&n, &Assumptions::new().with("n", Props::NATURAL)), Sign::Pos);
    let mixed = Assumptions::new().with("x", Props::POSITIVE).with("y", Props::NEGATIVE);
    assert_eq!(assume::sign(&mul(vec![x.clone(), y.clone()]), &mixed), Sign::Neg);
    assert_eq!(assume::sign(&add(vec![x.clone(), neg(y.clone())]), &mixed), Sign::Pos);
    assert_eq!(assume::sign(&add(vec![x.clone(), Term::int(-1)]), &mixed), Sign::Unknown);
    assert_eq!(assume::sign(&sqrt(x.clone()), &mixed), Sign::Pos);
    // 文字の無い数は値で決める（EX3）
    assert_eq!(assume::sign(&add(vec![sqrt(Term::int(2)), Term::int(-1)]), &Assumptions::new()), Sign::Pos);
    assert_eq!(assume::sign(&add(vec![Term::int(3), neg(pi())]), &Assumptions::new()), Sign::Neg);
    assert_eq!(assume::sign(&Term::zero(), &Assumptions::new()), Sign::Zero);
    // (−1)^n は 0 でない実数（符号は分からない）
    assert_eq!(assume::sign(&minus_one_to(n.clone()), &integer("n")), Sign::NonZero);
    // 整数・偶奇
    let a = integer("n");
    assert!(assume::is_integer(&add(vec![mul(vec![Term::int(2), n.clone()]), Term::one()]), &a));
    assert!(!assume::is_integer(&mul(vec![Term::rat(1, 2), n.clone()]), &a));
    assert_eq!(assume::parity(&mul(vec![Term::int(2), n.clone()]), &a), Some(true));
    assert_eq!(assume::parity(&add(vec![mul(vec![Term::int(4), n.clone()]), Term::int(3)]), &a), Some(false));
    assert_eq!(assume::parity(&n, &a), None);
    assert!(assume::is_real(&call(Func::Sin, vec![x.clone()]), &real));
    assert!(!assume::is_real(&call(Func::Sin, vec![x.clone()]), &Assumptions::new()));
}

#[test]
fn conditions_on_cases() {
    use graph_core::exact::integrate::power_cases;
    let n = sym("n");
    // ∫ xⁿ dx: n の性質が分からなければ、条件つきの 2 つの答え
    let cases = power_cases(&n, "x", &Assumptions::new());
    assert_eq!(cases.len(), 2);
    assert_eq!(tex(&cases[0].term), r"\frac{x^{n+1}}{n+1}");
    assert_eq!(cases[0].conditions, vec![Condition::Ne(n.clone(), Term::int(-1))]);
    assert_eq!(cases[0].conditions[0].latex(), r"n\ne -1");
    assert_eq!(tex(&cases[1].term), r"\ln\left|x\right|");
    assert_eq!(cases[1].conditions, vec![Condition::Eq(n.clone(), Term::int(-1))]);
    assert_eq!(cases[1].conditions[0].latex(), r"n=-1");
    // 性質で場合が決まれば 1 つ（条件なし）
    let natural = power_cases(&n, "x", &Assumptions::new().with("n", Props::NATURAL));
    assert_eq!(natural.len(), 1);
    assert!(natural[0].conditions.is_empty());
    assert_eq!(power_cases(&Term::int(-1), "x", &Assumptions::new())[0].term, abs_ln("x"));
    assert_eq!(tex(&power_cases(&Term::int(2), "x", &Assumptions::new())[0].term), r"\frac{x^{3}}{3}");
    // 条件の判定
    let nat = Assumptions::new().with("n", Props::NATURAL).with("x", Props::REAL);
    assert_eq!(Condition::Ne(n.clone(), Term::int(-1)).decide(&nat), Some(true));
    assert_eq!(Condition::Eq(n.clone(), Term::int(-1)).decide(&nat), Some(false));
    assert_eq!(Condition::Ne(n.clone(), Term::int(-1)).decide(&Assumptions::new()), None);
    assert_eq!(Condition::Gt(n.clone(), Term::zero()).decide(&nat), Some(true));
    assert_eq!(Condition::Ge(sq(sym("x")), Term::zero()).decide(&nat), Some(true));
    assert_eq!(Condition::IsInteger(add(vec![mul(vec![Term::int(2), n.clone()]), Term::one()])).decide(&nat), Some(true));
    assert_eq!(Condition::Gt(sym("a"), Term::zero()).latex(), "a>0");
}

fn abs_ln(x: &str) -> Term {
    call(Func::Ln, vec![abs(sym(x))])
}

#[test]
fn sample_values_satisfy_properties() {
    // 照らし合わせに入れる値が性質を満たす（整数の文字には整数、自然数には 1 以上、正の文字には正の数）
    let a = Assumptions::new()
        .with("n", Props::INTEGER)
        .with("m", Props::NATURAL)
        .with("x", Props::POSITIVE)
        .with("w", Props::NEGATIVE)
        .with("y", Props::REAL)
        .with("z", Props::NONNEG | Props::INTEGER);
    let names: Vec<String> = ["n", "m", "x", "w", "y", "z", "s"].iter().map(|s| s.to_string()).collect();
    let pts = assume::sample_points(&names, &a, 8);
    assert!(pts.len() >= 3);
    let mut negative_y = false;
    let mut distinct_n = std::collections::BTreeSet::new();
    for p in &pts {
        assert_eq!(p.len(), names.len());
        for (name, v) in p {
            let q = v.as_rat().unwrap_or_else(|| panic!("{name} の値が有理数でない"));
            let int = q.denominator() == &graph_core::exact::num::Nat::ONE;
            let s = graph_core::exact::num::sign(q);
            match name.as_str() {
                "n" => {
                    assert!(int, "n = {q}");
                    distinct_n.insert(q.clone());
                }
                "m" => assert!(int && s > 0, "m = {q}"),
                "x" => assert!(s > 0, "x = {q}"),
                "w" => assert!(s < 0, "w = {q}"),
                "z" => assert!(int && s >= 0, "z = {q}"),
                "y" => negative_y |= s < 0,
                _ => {}
            }
        }
    }
    // 実数の文字には負の値も入れる（√(x²) を x にするような誤りを見つけるため）。整数の文字の値もばらける
    assert!(negative_y);
    assert!(distinct_n.len() >= 3);
}

fn run(src: &str) -> graph_core::exact::Report {
    let params = Params::new();
    let _d = graph_core::expand::install(graph_core::expand::Defs::parse("", &params));
    evaluate(src, &params)
}

fn found(src: &str) -> String {
    let r = run(src);
    match r.outcome {
        Outcome::Found(_) => r.latex,
        other => panic!("{src}: {other:?}"),
    }
}

#[test]
fn properties_from_the_form() {
    // Σ の添字は整数（計画の 2.9）
    assert_eq!(found("@sum(k,1,∞) cos(kπ)/k^2"), r"-\frac{\pi^{2}}{12}");
    assert_eq!(found("@sum(k,1,∞) cos(kπ)/k"), r"-\ln 2");
    assert_eq!(found("@sum(k,0,∞) sin((2k+1)π/2)/(2k+1)"), r"\frac{\pi}{4}");
    // n → ∞ の n は自然数（数列の極限。今の道も n を自然数として計算する）
    assert_eq!(found("@lim(n,∞) cos(nπ)^2"), "1");
    // sin nπ → 0。今の道の f64 は sin(n·π) の丸めの誤差が n とともに育って「振動」と見るので照らし合わせの相手にならないが、
    // EX10 の高い精度の数値（元の数列を 60 桁で外挿した値）を相手にして出す。前は「関数の極限は存在しない」で止まっていた
    let r = run("@seqlim(n,∞) sin(nπ)");
    assert!(matches!(r.outcome, Outcome::Found(_)), "{:?}", r.outcome);
    assert_eq!(r.latex, "0");
    assert!(r.rules.iter().any(|s| s.contains("高い精度")), "{:?}", r.rules);
    // 実数の変数の極限では整数とみなさない（sin πx は振動する）
    assert!(matches!(run("@lim(x,∞) sin(πx)").outcome, Outcome::NotExist(_) | Outcome::NotFound(_)));
    // 積分の変数は積分の区間の中の実数
    assert_eq!(found("@int(x,0,1) sqrt(x^2)"), r"\frac{1}{2}");
    assert_eq!(found("@int(x,-1,1) sqrt(x^2)"), "1");
    assert_eq!(found("@int(x,-2,-1) sqrt(x^2)"), r"\frac{3}{2}");
    // 極限の変数は近づく先のそばの実数
    assert_eq!(found("@lim(x,0,1) sqrt(x^2)/x"), "1");
    assert_eq!(found("@lim(x,0,-1) sqrt(x^2)/x"), "-1");
    assert_eq!(found("@lim(x,∞) sqrt(x^2)/x"), "1");
    assert_eq!(found("@lim(x,-∞) sqrt(x^2)/x"), "-1");
    assert!(matches!(run("@lim(x,0) sqrt(x^2)/x").outcome, Outcome::NotExist(_)));
    // 座標は実数（式の行の簡単にした形。いくつかの点で今の道と比べる）
    assert_eq!(found("y=sqrt(x^2)+sqrt(x^2)"), r"2\left|x\right|");
    assert_eq!(found("y=abs(x)^2"), r"x^{2}");
}
