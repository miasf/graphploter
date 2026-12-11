//! 見落としやすい恒等式（`core/src/exact/identities.rs`、`exact/mod.rs` の推定、`exact/expression.rs` の簡単にした形）

use graph_core::eval::Params;
use graph_core::exact::{evaluate, Outcome, Report};

fn run(src: &str) -> Report {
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

fn guess(src: &str) -> String {
    let r = run(src);
    match r.outcome {
        Outcome::Guess(_) => r.latex,
        other => panic!("{src}: 推定でない {other:?}"),
    }
}

fn nothing(src: &str) {
    let r = run(src);
    assert!(!matches!(r.outcome, Outcome::Found(_) | Outcome::Guess(_)), "{src}: 出してはいけない {}", r.latex);
}

#[test]
fn squares() {
    assert_eq!(found("sin^(2)(1)+cos^(2)(1)"), "1");
    assert_eq!(found("sin(1)^2+cos(1)^2"), "1");
    assert_eq!(found("sin^(2)(π/7)+cos^(2)(π/7)"), "1");
    assert_eq!(found("3sin(1)^2+2cos(1)^2"), r"2+\sin^{2} 1");
    assert_eq!(found("cosh(1)^2-sinh(1)^2"), "1");
    assert_eq!(found("1+tan(1)^2-1/cos(1)^2"), "0");
    // cos²u − sin²u は 1 にしない。簡約の探索（EX9）が 2 倍角を減らす向きにして cos 2u
    assert_eq!(found("cos(1)^2-sin(1)^2"), r"\cos 2");
}

#[test]
fn parity_and_shifts() {
    assert_eq!(found("sin(-1)"), r"-\sin 1");
    assert_eq!(found("sin(-1)+sin(1)"), "0");
    assert_eq!(found("cos(-1)-cos(1)"), "0");
    assert_eq!(found("sin(π-1)-sin(1)"), "0");
    assert_eq!(found("cos(π/2+1)"), r"-\sin 1");
    assert_eq!(found("tan(1+π)"), r"\tan 1");
}

#[test]
fn inverse_compositions() {
    assert_eq!(found("sin(arcsin(1/3))"), r"\frac{1}{3}");
    assert_eq!(found("arcsin(sin(2))"), r"\pi-2");
    assert_eq!(found("arcsin(sin(1/2))"), r"\frac{1}{2}");
    assert_eq!(found("arccos(cos(4))"), r"2\pi-4");
    assert_eq!(found("arctan(tan(3))"), r"3-\pi");
    assert_eq!(found("cos(arcsin(1/3))"), r"\frac{2\sqrt{2}}{3}");
    assert_eq!(found("tan(arccos(1/3))"), r"2\sqrt{2}");
    assert_eq!(found("sin(arctan(2))"), r"\frac{2\sqrt{5}}{5}");
    // 虚部が和なので括弧（前は 4-2\pi i と書いて 4 − 2πi と読めた。文書 8 の CF0）
    assert_eq!(found("ln(e^(i·4))"), r"\left(4-2\pi\right)i");
}

#[test]
fn logarithms() {
    assert_eq!(found("log(8)/log(2)"), "3");
    assert_eq!(found("2^(log(3)/log(2))"), "3");
    assert_eq!(found("log(1/27)"), r"-3\log 3");
}

#[test]
fn missed_identities_are_guesses() {
    // 規則では簡単にならないが、値が簡単な数に一致するもの: 入力を書き直しただけの答えは出さず、推定にする
    // 2 倍角の式は、簡約の探索（EX9）が 2 倍角を減らす向きに変形して 0 を示す（推定ではなく見つかった答え）
    assert_eq!(found("2sin(1)cos(1)-sin(2)"), "0");
    assert_eq!(found("cos^(2)(1)-sin^(2)(1)-cos(2)"), "0");
    assert_eq!(guess("arctan(1)+arctan(2)+arctan(3)"), r"\pi");
    assert_eq!(guess("4arctan(1/5)-arctan(1/239)"), r"\frac{\pi}{4}");
    assert_eq!(guess("arcsin(1/3)+arccos(1/3)"), r"\frac{\pi}{2}");
    assert_eq!(guess("cos(π/7)+cos(3π/7)+cos(5π/7)"), r"\frac{1}{2}");
    // 簡単な数でないものは、そのまま見つかった答え
    assert_eq!(found("sin(6)"), r"\sin 6");
    assert_eq!(found("e^(sin(1))"), r"e^{\sin 1}");
}

#[test]
fn inside_calculus() {
    assert_eq!(found("@lim(x,0) (sin^(2)(x)+cos^(2)(x)-1)/x^2"), "0");
    assert_eq!(found("@lim(x,∞) (sin^(2)(x)+cos^(2)(x))"), "1");
    assert_eq!(found("@sum(k,1,10) (sin(k)^2+cos(k)^2)"), "10");
    assert_eq!(found("@int(x,0,π) (sin^(2)(x)+cos^(2)(x))"), r"\pi");
}

#[test]
fn simplified_rows() {
    assert_eq!(found("sin^(2)(x)+cos^(2)(x)"), "1");
    assert_eq!(found("y=sin^(2)(x)+cos^(2)(x)"), "1");
    assert_eq!(found("y=sin^(2)((x+x))"), r"\sin^{2} 2x");
    assert_eq!(found("2x+3x"), "5x");
    assert_eq!(found("cos(arcsin(x))"), r"\sqrt{1-x^{2}}");
    assert_eq!(found("z=sin(x)^2+cos(x)^2+y"), "y+1");
    assert_eq!(found("y=cosh(x)^2-sinh(x)^2"), "1");
    // もともと簡単な行には出さない
    for src in ["y=x^2", "y=x^2+2x+1", "y=(x+1)^2", "y=sqrt(x)", "y=exp(x)", "y=e^x", "y=sin(2x)", "y=x sin(x)", "y=ln(x)/x", "y=1/x", "y=x/2", "y=abs(x)", "z=x^2+y^2", "x^2+y^2=1", "y=sin(x)^2", "y=tan(x)", "x^2", "sin(x)"] {
        nothing(src);
    }
}
