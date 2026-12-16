//! 極限（計画 `docs/plan-exact-areas.md` の LM1 の完了の条件）

use graph_core::eval::Params;
use graph_core::exact::{evaluate, Outcome};
use graph_core::expand;

fn run(src: &str) -> Outcome {
    let params = Params::new();
    let _d = expand::install(expand::Defs::parse("", &params));
    evaluate(src, &params).outcome
}

fn latex(src: &str) -> String {
    let params = Params::new();
    let _d = expand::install(expand::Defs::parse("", &params));
    let r = evaluate(src, &params);
    match r.outcome {
        Outcome::Found(_) => r.latex,
        other => panic!("{src}: {other:?}"),
    }
}

#[test]
fn limits() {
    assert_eq!(latex("@lim(x,0) (1-cos(x))/x^2"), r"\frac{1}{2}");
    assert_eq!(latex("@lim(x,0) (tan(x)-sin(x))/x^3"), r"\frac{1}{2}");
    assert_eq!(latex("@lim(x,∞) (sqrt(x^2+x)-x)"), r"\frac{1}{2}");
    assert_eq!(latex("@lim(x,0,1) x^x"), "1");
    assert_eq!(latex("@lim(x,∞) (1+1/x)^x"), "e");
    assert_eq!(latex("@lim(x,∞) (1-1/x)^x"), r"\frac{1}{e}");
    assert_eq!(latex("@lim(x,0) (e^x-1-x)/x^2"), r"\frac{1}{2}");
    assert_eq!(latex("@lim(x,0,1) x ln(x)"), "0");
    assert_eq!(latex("@lim(x,0) (2^x-1)/x"), r"\ln 2");
    assert_eq!(latex("@lim(x,2) (x^3-8)/(x-2)"), "12");
    assert_eq!(latex("@lim(x,∞) x^(1/x)"), "1");
    // 片側だけ定義される: √x の 0 は右からの値（両側の書き方では、今の道が数値で確かめられないので照らし合わせの相手が無く、出さない）
    assert_eq!(latex("@lim(x,0,1) sqrt(x)"), "0");
    assert!(matches!(run("@lim(x,0) sqrt(x)"), Outcome::NotFound(_)));
    // 極限の中の式に組み込める
    assert_eq!(latex("1+@lim(x,0) sin(x)/x"), "2");
}

#[test]
fn not_exist() {
    let reason = |src: &str| match run(src) {
        Outcome::NotExist(r) => r,
        other => panic!("{src}: {other:?}"),
    };
    assert!(reason("@lim(x,0) abs(x)/x").contains("左からは $-1$、右からは $1$"));
    assert!(reason("@lim(x,0) 1/x").contains("左からは −∞、右からは +∞"));
    assert!(reason("@lim(x,0) 1/x^2").contains("+∞ に発散"));
    assert!(reason("@lim(x,0) sin(1/x)").contains("振動"));
    // x sin(1/x) は振動しない（0 に近づく。はさみうち。LM4）。「存在しない」と言わない
    assert_eq!(latex("@lim(x,0) x sin(1/x)"), "0");
}

/// はさみうち（文書 8 の LM4 の完了の条件）: 有界な振動 × 0 に近づくもの。理由の文を `notes` に出す
#[test]
fn squeeze() {
    let report = |src: &str| {
        let params = Params::new();
        let _d = expand::install(expand::Defs::parse("", &params));
        evaluate(src, &params)
    };
    for (src, want, note) in [
        ("@lim(x,0) x^2 sin(1/x)", "0", r"$\lvert \sin\left(\frac{1}{x}\right)\rvert \le 1$ と $x^{2} \to 0$ から（はさみうち）"),
        ("@lim(x,∞) sin(x)/x", "0", r"$\lvert \sin x\rvert \le 1$ と $\frac{1}{x} \to 0$ から（はさみうち）"),
        ("@int(x,0,∞) e^(-x) sin(x)", r"\frac{1}{2}", "はさみうち"),
        ("@int(x,0,∞) e^(-2x) cos(3x)", r"\frac{2}{13}", "はさみうち"),
    ] {
        let r = report(src);
        assert!(matches!(r.outcome, Outcome::Found(_)), "{src}: {:?}", r.outcome);
        assert_eq!(r.latex, want, "{src}");
        assert!(r.notes.iter().any(|n| n.contains(note)), "{src}: {:?}", r.notes);
        assert!(r.rules.iter().any(|n| n.contains("はさみうち")), "{src}: {:?}", r.rules);
    }
    // 割り算の形・和・残りが 0 に行く積
    assert_eq!(latex("@lim(x,∞) sin(x)/(x+cos(x))"), "0");
    assert_eq!(latex("@lim(x,∞) (x+sin(x))/x"), "1");
    assert_eq!(latex("@lim(x,0) x^2 sin(1/x)/sin(x)"), "0");
    assert_eq!(latex("@lim(x,0) (x^2 sin(1/x)+x)/x"), "1");
    // はさみうちを使わない式には理由の文を付けない
    assert!(report("@lim(x,0) sin(x)/x").notes.is_empty());
}

/// 有界でない振動 × ∞・0 に行かないものに 0 を出さない（LM4 の担当 A の理由）
#[test]
fn squeeze_does_not_claim_zero() {
    for src in ["@lim(x,∞) x sin(x)", "@lim(x,∞) (1+1/x) sin(x)", "@lim(x,∞) x(sin(x)+2)", "@lim(x,∞) sin(x)", "@lim(x,0) sin(1/x)/x"] {
        match run(src) {
            Outcome::Found(t) => panic!("{src}: {t:?}"),
            Outcome::Guess(t) => panic!("{src}: 推定 {t:?}"),
            _ => {}
        }
    }
}

/// 定義域の外の側（x < 0 の ln x・√x）を実数の ±∞ や 0 とみなして「存在しません」と言わない。
/// 片側だけで定義されるので、もう片側の値（ln(x)/x と 1/(x ln x) は −∞、√x e^{1/x} は +∞。ln(x)/x² は今も −∞）
#[test]
fn outside_the_domain_is_not_a_real_side() {
    for (src, want) in [
        ("@lim(x,0) ln(x)/x", "−∞ に発散します"),
        ("@lim(x,0) 1/(x ln(x))", "−∞ に発散します"),
        ("@lim(x,0) sqrt(x) e^(1/x)", "+∞ に発散します"),
        // 今までも言えたもの（定義域の確かめで変わらない）
        ("@lim(x,0) ln(x)/x^2", "−∞ に発散します"),
        ("@lim(x,0) ln(x)", "−∞ に発散します"),
        // 右が定義域の外（中身が負の ln）
        ("@lim(x,0) ln(-x)/x", "+∞ に発散します"),
        ("@lim(x,1) ln(1-x)/(1-x)", "−∞ に発散します"),
    ] {
        match run(src) {
            Outcome::NotExist(s) => assert_eq!(s, want, "{src}"),
            other => panic!("{src}: {other:?}"),
        }
    }
}

/// 定義域の外の側で展開が失敗しても、片側だけの定義域として、もう片側の発散を言う（ln x の 0 は今も「−∞ に発散します」）
#[test]
fn one_sided_divergence_when_the_other_side_fails() {
    for src in ["@lim(x,0) 1/sqrt(x)", "@lim(x,0) x^(-1/2)"] {
        match run(src) {
            Outcome::NotExist(s) => assert_eq!(s, "+∞ に発散します", "{src}"),
            other => panic!("{src}: {other:?}"),
        }
    }
    // arcsin・arccos の 1 は右が定義域の外。有限の値は照らし合わせが要るので見つからないままでよいが、理由は内部の言葉（符号の決まらない係数）でない
    for src in ["@lim(x,1) arcsin(x)", "@lim(x,1) arccos(x)"] {
        match run(src) {
            Outcome::Found(_) => {}
            Outcome::NotFound(s) => assert!(!s.contains("符号の決まらない"), "{src}: {s}"),
            other => panic!("{src}: {other:?}"),
        }
    }
}

/// 片側の展開の係数に実数でない定数があれば（左の ln(−h) = ℓ + iπ）、その側を ±∞ と言わない（#322）
#[test]
fn complex_side_is_not_plus_or_minus_infinity() {
    for src in ["@lim(x,0,-1) ln(x)/x", "@lim(x,0,-1) 1/(x ln(x))"] {
        assert!(!matches!(run(src), Outcome::NotExist(_) | Outcome::Found(_)), "{src}: {:?}", run(src));
    }
}

/// ∞ − ∞ の和は、項の順によらず勝つ側の無限大になる（#358）。
/// 極限の中身は直後の項なので（README「極限の中身は直後の項で、和・差全体の極限を取るときは括弧で囲む」）、和全体の極限は括弧で囲む
#[test]
fn infinity_minus_infinity_with_ln_first() {
    for (src, want) in [
        ("@lim(x,0,1) (ln(x)+1/x)", "+∞"),
        ("@lim(x,0,1) (1/x+ln(x))", "+∞"),
        ("@lim(x,0,1) (ln(x)+2/x)", "+∞"),
        ("@lim(x,∞) (ln(x)-x)", "−∞"),
        ("@lim(x,∞) (-x+ln(x))", "−∞"),
    ] {
        let o = run(src);
        assert!(matches!(&o, graph_core::exact::Outcome::NotExist(m) if m.contains(want)), "{src}: {o:?}");
    }
    // 括弧が無ければ、極限は先頭の項だけ（\lim_{x\to0^+}\ln x の −∞ に 1/x を足す形）。issue の「−∞」はこの読み方どおり
    for (src, want) in [("@lim(x,0,1) ln(x)+1/x", "−∞"), ("@lim(x,∞) ln(x)-x", "+∞")] {
        let o = run(src);
        assert!(matches!(&o, graph_core::exact::Outcome::NotExist(m) if m.contains(want)), "{src}: {o:?}");
    }
}
