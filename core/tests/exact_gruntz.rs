//! Gruntz のアルゴリズム（計画 `docs/plan-exact-areas.md` の LM2 の完了の条件）。
//! 答えは手計算・Gruntz の論文・Wolfram で知られている値

use graph_core::eval::Params;
use graph_core::exact::gruntz::limit_inf;
use graph_core::exact::limit::Lim;
use graph_core::exact::term::{add, call, mul, neg, pow, Atom, Term};
use graph_core::exact::{evaluate, Outcome};
use graph_core::expand;
use graph_core::functions::Func;

fn x() -> Term {
    Term::Sym("x".into())
}

fn e(a: Term) -> Term {
    pow(Term::Atom(Atom::E), a)
}

fn ln(a: Term) -> Term {
    call(Func::Ln, vec![a])
}

fn inv(a: Term) -> Term {
    pow(a, Term::int(-1))
}

fn lim(t: Term) -> Lim {
    match limit_inf(&t, "x") {
        Ok(l) => l,
        Err(err) => panic!("{t:?}: {err:?}"),
    }
}

fn val(l: Lim) -> Term {
    match l {
        Lim::Value(v) => v,
        other => panic!("値でない: {other:?}"),
    }
}

fn run(src: &str) -> (Outcome, String) {
    let params = Params::new();
    let _d = expand::install(expand::Defs::parse("", &params));
    let r = evaluate(src, &params);
    (r.outcome, r.latex)
}

fn latex(src: &str) -> String {
    match run(src) {
        (Outcome::Found(_), l) => l,
        (other, _) => panic!("{src}: {other:?}"),
    }
}

#[test]
fn power_over_exponential() {
    assert_eq!(val(lim(mul(vec![pow(x(), Term::int(100)), e(neg(x()))]))), Term::zero());
    assert_eq!(val(lim(mul(vec![pow(x(), Term::int(2)), e(neg(x()))]))), Term::zero());
    assert_eq!(lim(mul(vec![e(x()), pow(x(), Term::int(-100))])), Lim::PlusInf);
    assert_eq!(lim(neg(mul(vec![e(x()), pow(x(), Term::int(-100))]))), Lim::MinusInf);
}

#[test]
fn nested_logs() {
    assert_eq!(val(lim(mul(vec![ln(ln(x())), inv(ln(x()))]))), Term::zero());
    assert_eq!(val(lim(mul(vec![pow(ln(x()), Term::int(2)), pow(x(), Term::rat(-1, 2))]))), Term::zero());
}

#[test]
fn essential() {
    // (x/(x+1))^x → 1/e
    let t = pow(mul(vec![x(), inv(add(vec![x(), Term::one()]))]), x());
    assert_eq!(val(lim(t)), e(Term::int(-1)));
    // ((x+1)/(x-1))^x → e²
    let t = pow(mul(vec![add(vec![x(), Term::one()]), inv(add(vec![x(), Term::int(-1)]))]), x());
    assert_eq!(val(lim(t)), e(Term::int(2)));
    // (1+1/x)^{x²}/e^x → e^{−1/2}
    let t = mul(vec![pow(add(vec![Term::one(), inv(x())]), pow(x(), Term::int(2))), e(neg(x()))]);
    assert_eq!(val(lim(t)), e(Term::rat(-1, 2)));
    // e^x / e^{x + 1/x} → 1
    let t = mul(vec![e(x()), inv(e(add(vec![x(), inv(x())])))]);
    assert_eq!(val(lim(t)), Term::one());
}

#[test]
fn cancellation_inside_exponentials() {
    // x − ln(e^x + 1) → 0（ln ω を x の式にして打ち消す）
    let t = add(vec![x(), neg(ln(add(vec![e(x()), Term::one()])))]);
    assert_eq!(val(lim(t)), Term::zero());
    // e^{x + e^{−x}} − e^x → 1（入れ子の指数）
    let t = add(vec![e(add(vec![x(), e(neg(x()))])), neg(e(x()))]);
    assert_eq!(val(lim(t)), Term::one());
    // e^x (e^{1/x + e^{−x}} − e^{1/x}) → 1、e^x (e^{1/x − e^{−x}} − e^{1/x}) → −1（Gruntz の論文の例）
    let t = mul(vec![e(x()), add(vec![e(add(vec![inv(x()), e(neg(x()))])), neg(e(inv(x())))])]);
    assert_eq!(val(lim(t)), Term::one());
    let t = mul(vec![e(x()), add(vec![e(add(vec![inv(x()), neg(e(neg(x())))])), neg(e(inv(x())))])]);
    assert_eq!(val(lim(t)), Term::int(-1));
}

#[test]
fn stirling() {
    // (x!)^{1/x}/x → 1/e
    let t = mul(vec![pow(call(Func::Gamma, vec![add(vec![x(), Term::one()])]), inv(x())), inv(x())]);
    assert_eq!(val(lim(t)), e(Term::int(-1)));
}

/// 完了の条件と、2026-12-10 に足した目標（例題の表の行と同じもの）
#[test]
fn completion_conditions() {
    assert_eq!(latex("@lim(x,∞) x^100/e^x"), "0");
    assert_eq!(latex("@lim(x,∞) ln(ln(x))/ln(x)"), "0");
    assert_eq!(latex("@lim(x,∞) x^(1/x)"), "1");
    assert_eq!(latex("@lim(x,∞) e^x/e^(x+1/x)"), "1");
    assert_eq!(latex("@lim(n,∞) ((@sum(k,1,n) 1/k) - ln(n))"), r"\gamma");
    assert_eq!(latex("@lim(x,∞) (x/(x+1))^x"), r"\frac{1}{e}");
    assert_eq!(latex("@lim(x,∞) ln(x)^2/sqrt(x)"), "0");
    assert_eq!(latex("@lim(x,∞) x^2 e^(-x)"), "0");
    assert_eq!(latex("@lim(x,∞) ((x+1)/(x-1))^x"), "e^{2}");
    assert_eq!(latex("@seqlim(n,∞) (1+1/n)^(n^2)/e^n"), r"e^{-\frac{1}{2}}");
    assert_eq!(latex("@seqlim(n,∞) n^(1/n)"), "1");
    assert_eq!(latex("@seqlim(n,∞) (n!)^(1/n)/n"), r"\frac{1}{e}");
    // 広義積分の端の極限（原始関数 −e^{−x²}/2 などの ∞ の値）
    assert_eq!(latex("@int(x,0,∞) x e^(-x^2)"), r"\frac{1}{2}");
    assert_eq!(latex("@int(x,0,∞) x^5 e^(-x^2)"), "1");
    // 偶数次は原始関数に erf が要るので、表の型 Γ(j + ½)/(2c^{j+½})
    assert_eq!(latex("@int(x,0,∞) x^2 e^(-x^2)"), r"\frac{\sqrt{\pi}}{4}");
}

#[test]
fn more_limits() {
    // 有限の点の本質的特異点（x = a ± 1/t に置き換えて Gruntz へ）
    assert_eq!(latex("@lim(x,0,1) e^(-1/x)/x^5"), "0");
    assert_eq!(latex("@lim(x,0) e^(-1/x^2)/x^10"), "0");
    assert!(matches!(run("@lim(x,0) e^(-1/x)").0, Outcome::NotExist(_)));
    assert_eq!(latex("@lim(x,0,1) x^(1/x)"), "0");
    // −∞
    assert_eq!(latex("@lim(x,-∞) x^2 e^x"), "0");
    // 指数と対数の打ち消し
    assert_eq!(latex("@lim(x,∞) (x-ln(e^x+1))"), "0");
    assert_eq!(latex("@lim(x,∞) ln(e^x+x)/x"), "1");
    assert_eq!(latex("@lim(x,∞) x^(1/ln(x))"), "e");
    assert_eq!(latex("@lim(x,∞) tanh(x)"), "1");
    assert_eq!(latex("@lim(x,∞) sinh(x)/e^x"), r"\frac{1}{2}");
    // ディガンマ・スターリング（漸近展開の表）
    assert_eq!(latex("@lim(x,∞) x (psi(x)-ln(x))"), r"-\frac{1}{2}");
    assert_eq!(latex("@lim(n,∞) ((@sum(k,1,n) ln(k)) - (n ln(n) - n) - ln(n)/2)"), r"\frac{\ln\left(2\pi\right)}{2}");
    assert_eq!(latex("@lim(n,∞) 2^n/n!"), "0");
    assert!(matches!(run("@lim(x,∞) x^x/gamma(x+1)").0, Outcome::NotExist(_)));
    // 振動するものに 0 を出さない
    assert!(!matches!(run("@lim(x,∞) x sin(x)").0, Outcome::Found(_)));
    assert!(!matches!(run("@lim(x,∞) e^x sin(x)").0, Outcome::Found(_)));
}

/// 大きな正の実数でのスターリングの式（球の計算。照らし合わせの数値の相手が Γ(e^t) を使う）。参照値は mpmath 1.3.0
#[test]
fn stirling_ball() {
    use graph_core::exact::ball;
    let close = |t: Term, want: f64| {
        let b = ball::value(&t, 200).unwrap_or_else(|e| panic!("{t:?}: {e:?}"));
        let got = b.to_f64().0;
        assert!(((got - want) / want).abs() < 1e-15, "{t:?}: {got} ≠ {want}");
        assert!(b.rel_log2() < -150.0, "半径が大きい: {}", b.rel_log2());
    };
    let e20 = e(Term::int(20));
    close(call(Func::LogGamma, vec![e20.clone()]), 9218138703.704953814789465);
    close(call(Func::Digamma, vec![e20]), 19.999999998969423188426691);
    close(call(Func::LogGamma, vec![e(Term::int(16))]), 133291650.726556632134049324);
}

/// 照らし合わせの数値の相手: 大きな引数の arctan の半径（導関数 1/(1+t²) で小さくする）。前は e^x の半径のまま広がり、
/// $\lim_{x\to\infty}\arctan e^x = \frac{\pi}{2}$ の数値の極限が定まらず「照らし合わせの相手がありません」だった
#[test]
fn arctan_of_huge_argument() {
    assert_eq!(latex("@lim(x,∞) atan(e^x)"), r"\frac{\pi}{2}");
    let b = graph_core::exact::ball::value(&call(Func::Atan, vec![e(Term::int(1000))]), 200).unwrap();
    assert!(b.rel_log2() < -150.0, "半径が大きい: {}", b.rel_log2());
}
