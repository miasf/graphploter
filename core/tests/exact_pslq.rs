//! 形の推定（計画 `docs/plan-exact-core.md` の EX11）。
//!
//! - 完了の条件: $\int_0^1\frac{\arctan x}{x}dx \to G$、$\sum\frac{1}{k^2\binom{2k}{k}} \to \frac{\pi^2}{18}$、$\int_0^\infty\frac{x}{e^x-1}dx \to \frac{\pi^2}{6}$、
//!   $\sqrt2 + \sqrt3$ の数値 → $x^4 - 10x^2 + 1$ の根
//! - 関係の無い値（乱数の 100 個）・近いが違う値（$\frac{\pi^2}{6} + 10^{-40}$ など）で推定を出さない
//! - 値が 100 桁なければ推定しない。厳密値の道の答え（見つかった）は推定に変わらない

use graph_core::exact::ball::{self, Ball, Mag, F};
use graph_core::exact::hiprec::{self, HiValue};
use graph_core::exact::num::Int;
use graph_core::exact::pslq::{self, Area};
use graph_core::exact::term::Term;
use graph_core::exact::{latex, Budget, Outcome};
use std::time::Instant;

fn params() -> graph_core::eval::Params {
    graph_core::eval::Params::new()
}

/// 式（エンジンの文字列）を厳密値の道で作り、400 ビットで計算した値を 110 桁の値にする（真の値を推定に渡す）
fn value_of(expr: &str) -> HiValue {
    let p = params();
    let _d = graph_core::expand::install(graph_core::expand::Defs::parse("", &p));
    let (t, _) = graph_core::exact::evaluate_term(expr, &p).unwrap_or_else(|e| panic!("{expr}: {e:?}"));
    let b = ball::value(&t, 420).unwrap();
    HiValue { re: b.re, im: b.im, err: b.rad.add(Mag::pow2(-400)), digits: 110 }
}

/// 元の問題を、厳密値の規則を使わずに 105 桁で計算する（EX10）
fn hi100(source: &str) -> HiValue {
    let p = params();
    let _d = graph_core::expand::install(graph_core::expand::Defs::parse("", &p));
    // 予算は 1 問の既定の 4 倍（∫ arctan(x)/x は 100 桁に約 700 万要る。画面ではこの問題は厳密値の道で G が見つかる）
    let budget = Budget::new(4 * graph_core::exact::DEFAULT_WORK);
    let t0 = Instant::now();
    let v = hiprec::evaluate_full(source, &p, pslq::HI_DIGITS, &budget).unwrap_or_else(|e| panic!("{source}: 100 桁の値が出ない（{e:?}）"));
    println!("{source}: {} 桁、{:.0} ms、仕事 {}", v.digits, t0.elapsed().as_secs_f64() * 1e3, budget.used());
    v
}

fn guess_latex(v: &HiValue, area: Area) -> Option<String> {
    let budget = Budget::new(graph_core::exact::DEFAULT_WORK);
    let t0 = Instant::now();
    let g = pslq::guess(v, area, &budget);
    println!("  推定 {:?}（{:.1} ms、仕事 {}）", g.as_ref().map(|g| g.how), t0.elapsed().as_secs_f64() * 1e3, budget.used());
    g.map(|g| latex::to_latex(&g.term, &latex::Style { decimal: false, input: false }).replace("\\,", ""))
}

/// 完了の条件（元の問題の高い精度の数値から推定する）
#[test]
fn completion_guesses() {
    let cases = [
        ("@int(x,0,1) arctan(x)/x", Area::Integral, "G"),
        ("@sum(k,1,∞) 1/(k^2 nCr(2k,k))", Area::Sum, "\\frac{\\pi^{2}}{18}"),
        ("@int(x,0,∞) x/(e^x-1)", Area::Integral, "\\frac{\\pi^{2}}{6}"),
    ];
    for (src, area, want) in cases {
        let v = hi100(src);
        assert!(v.digits >= pslq::CHECK_DIGITS, "{src}: {} 桁しかない", v.digits);
        let got = guess_latex(&v, area).unwrap_or_else(|| panic!("{src}: 推定が出ない"));
        assert_eq!(got.replace(' ', ""), want.replace(' ', ""), "{src}");
    }
}

/// $\sqrt2 + \sqrt3$ の数値 → 最小多項式 $x^4 - 10x^2 + 1$（と、根号の形 $\sqrt2 + \sqrt3$）
#[test]
fn algebraic_number_guess() {
    let v = value_of("sqrt(2)+sqrt(3)");
    let x = Ball::new(v.re.clone(), v.im.clone(), v.err, 420);
    let budget = Budget::unlimited();
    assert!(pslq::min_poly(&x, 2, &budget).is_none(), "2 次の関係は無い");
    let c = pslq::min_poly(&x, 4, &budget).expect("4 次の関係が見つからない");
    let sign = if c[4] < Int::ZERO { -1 } else { 1 };
    let c: Vec<i64> = c.iter().map(|k| i64::try_from(k).unwrap() * sign).collect();
    assert_eq!(c, vec![1, 0, -10, 0, 1]);
    // 推定の式は 1 次結合（√2・√3 の組）か、複 2 次式の根の入れ子の根号を外した形。どちらも √2 + √3
    assert_eq!(guess_latex(&v, Area::Other).as_deref(), Some("\\sqrt{2}+\\sqrt{3}"));
    // 3 乗根・2 次の無理数・有理数
    assert_eq!(guess_latex(&value_of("2^(1/3)"), Area::Other).as_deref(), Some("\\sqrt[3]{2}"));
    assert_eq!(guess_latex(&value_of("(1+sqrt(5))/2"), Area::Other).as_deref(), Some("\\frac{1+\\sqrt{5}}{2}"));
    assert_eq!(guess_latex(&value_of("-22/7"), Area::Other).as_deref(), Some("-\\frac{22}{7}"));
}

/// 積の形・ほかの定数
#[test]
fn constant_guesses() {
    let cases = [
        ("sqrt(π)/2", "\\frac{\\sqrt{\\pi}}{2}"),
        ("2π/(3sqrt(3))", "\\frac{2\\sqrt{3}\\pi}{9}"),
        ("eulergamma", "\\gamma"),
        ("zeta(3)", "\\zeta(3)"),
    ];
    for (expr, want) in cases.iter() {
        let got = guess_latex(&value_of(expr), Area::Other).unwrap_or_else(|| panic!("{expr}: 推定が出ない"));
        println!("{expr} → {got}");
        assert_eq!(got.replace(' ', ""), want.replace(' ', ""), "{expr}");
    }
    // 1 次結合（π² と ln 2 と 1）
    let got = guess_latex(&value_of("π^2/12 - 1 + ln(2)"), Area::Sum).expect("推定が出ない");
    println!("π^2/12 - 1 + ln(2) → {got}");
    assert!(got.contains("\\ln") && got.contains("\\pi^{2}"), "{got}");
}

/// 1 次分数の形 $\frac{a + b c_0}{c + d c_0}$（文書 19 の D14。今の形で見つからないときだけ試す）
#[test]
fn linear_fraction_guesses() {
    assert_eq!(guess_latex(&value_of("1/(e-1)"), Area::Other).as_deref(), Some("\\frac{1}{e-1}"));
    let got = guess_latex(&value_of("(3+2π)/(1+π)"), Area::Other).expect("推定が出ない");
    println!("(3+2π)/(1+π) → {got}");
    assert!(got.contains("\\pi") && got.starts_with("\\frac"), "{got}");
    // 近いが違う値は出さない
    for expr in ["1/(e-1) + 10^(-60)", "(3+2π)/(1+π) - 10^(-80)"] {
        let g = guess_latex(&value_of(expr), Area::Other);
        assert!(g.is_none(), "{expr}: 偽の推定 {g:?}");
    }
}

/// 近いが違う値（50 桁では関係が成り立つが 100 桁では成り立たない値も）で推定を出さない
#[test]
fn close_values_are_not_guessed() {
    for expr in [
        "π^2/6 + 10^(-40)",
        "π^2/6 + 10^(-60)",
        "π^2/6 - 10^(-90)",
        "catalan + 10^(-45)",
        "1/3 + 10^(-42)",
        "sqrt(2)+sqrt(3) + 10^(-55)",
        "zeta(3)/7 + 10^(-70)",
        "2π/(3sqrt(3)) + 10^(-80)",
    ] {
        let g = guess_latex(&value_of(expr), Area::Sum);
        assert!(g.is_none(), "{expr}: 偽の推定 {g:?}");
    }
}

/// 関係の無い値（乱数の 100 個。110 桁）で推定を 1 つも出さない
#[test]
fn random_values_are_not_guessed() {
    let mut state: u64 = 0x9e37_79b9_7f4a_7c15;
    let mut next = || {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        state
    };
    let t0 = Instant::now();
    for k in 0..100 {
        // 368 ビットの乱数の仮数 × 2^e（大きさは 10^{-3}〜10^{5}。符号もまちまち）
        let mut m = Int::ZERO;
        for _ in 0..6 {
            m = (m << 64) + Int::from(next());
        }
        m >>= 16;
        let e = (next() % 30) as isize - 10 - 368;
        let m = if next() % 3 == 0 { -m } else { m };
        let re = F::from_parts(m, e).with_precision(420).value();
        let v = HiValue { re, im: F::ZERO, err: Mag::pow2(-400), digits: 110 };
        let budget = Budget::new(graph_core::exact::DEFAULT_WORK);
        let g = pslq::guess(&v, [Area::Sum, Area::Integral, Area::Limit, Area::Other][k % 4], &budget);
        assert!(g.is_none(), "乱数 {k}（{}）: 偽の推定 {:?}", ball::to_decimal(&v.re, 30), g.map(|g| g.term));
    }
    println!("乱数 100 個: {:.0} ms", t0.elapsed().as_secs_f64() * 1e3);
}

/// 値が 100 桁なければ推定しない
#[test]
fn needs_100_digits() {
    let mut v = value_of("π^2/6");
    v.digits = 99;
    assert!(guess_latex(&v, Area::Sum).is_none());
    v.digits = 100;
    assert_eq!(guess_latex(&v, Area::Sum).as_deref(), Some("\\frac{\\pi^{2}}{6}"));
}

/// PSLQ そのもの: 知られた関係を見つけ、係数の上限を超える関係は返さない
#[test]
fn pslq_finds_relations() {
    let budget = Budget::unlimited();
    let bits = 170;
    let val = |e: &str| value_of(e).re.with_precision(bits).value();
    // 3 + 2π − 5ζ(3) − x = 0
    let x = val("3 + 2π - 5zeta(3)");
    let c = pslq::pslq(&[x, val("1"), val("π"), val("zeta(3)")], bits, 10_000, &budget).expect("関係が見つからない");
    let c0 = i64::try_from(&c[0]).unwrap();
    let c: Vec<i64> = c.iter().map(|k| i64::try_from(k).unwrap() * c0.signum()).collect();
    assert_eq!(c, vec![1, -3, -2, 5]);
    // 係数 12345 の関係は上限 10^4 では返さない
    let y = val("12345π/7");
    assert!(pslq::pslq(&[y.clone(), val("π")], bits, 10_000, &budget).is_none());
    assert!(pslq::pslq(&[y, val("π")], bits, 100_000, &budget).is_some());
}

/// 厳密値の道の入口: 見つからない問題は 50 桁の値と推定、見つかる問題は今までどおり「見つかった」
#[test]
fn evaluate_guesses_when_not_found() {
    let p = params();
    let _d = graph_core::expand::install(graph_core::expand::Defs::parse("", &p));
    let t0 = Instant::now();
    let r = graph_core::exact::evaluate("@sum(k,1,∞) (-1)^(k+1)/(k^3 nCr(2k,k))", &p);
    println!("Σ (−1)^(k+1)/(k³ C(2k,k)): {:?} {}（{:.0} ms、仕事 {}）", r.outcome, r.latex, t0.elapsed().as_secs_f64() * 1e3, r.work);
    assert!(matches!(r.outcome, Outcome::Guess(_)), "{:?}", r.outcome);
    assert_eq!(r.latex.replace(' ', ""), "\\frac{2\\zeta(3)}{5}");
    let digits = r.digits.expect("50 桁が無い");
    assert!(digits.starts_with("0.4808227612638377141598952646045799963059945169"), "{digits}");
    assert!(r.rules.iter().any(|s| s.contains("推定")));
    // 見つかる問題は推定にならない（壊してはいけないもの）
    for (src, want) in [("@sum(k,1,∞) 1/k^2", "\\frac{\\pi^{2}}{6}"), ("@sum(k,1,∞) 1/(k^2 nCr(2k,k))", "\\frac{\\pi^{2}}{18}"), ("@int(x,0,1) arctan(x)/x", "G"), ("1/3+1/6", "\\frac{1}{2}")] {
        let r = graph_core::exact::evaluate(src, &p);
        assert!(matches!(r.outcome, Outcome::Found(_)), "{src}: {:?}", r.outcome);
        assert_eq!(r.latex.replace(' ', ""), want, "{src}");
    }
    // 発散する和は値も推定も出さない
    let r = graph_core::exact::evaluate("@sum(k,1,∞) 1/k", &p);
    assert!(!matches!(r.outcome, Outcome::Guess(_) | Outcome::Found(_)), "{:?}", r.outcome);
    assert!(r.digits.is_none());
    let _ = Term::zero();
}

/// 測るだけ（`--ignored`）: 元の問題の 60 桁と 100 桁の数値の時間と仕事の量（予算を決めるため）
#[test]
#[ignore]
fn measure_hi_digits() {
    let p = params();
    let _d = graph_core::expand::install(graph_core::expand::Defs::parse("", &p));
    for src in ["@int(x,0,1) arctan(x)/x", "@sum(k,1,∞) 1/(k^2 nCr(2k,k))", "@int(x,0,∞) x/(e^x-1)", "@lim(n,∞) ((@sum(k,1,n) 1/k) - ln(n))", "@int(x,0,∞) e^(-x^2)", "@sum(k,1,∞) 1/k^2", "@int(x,0,2π) 1/(2+cos(x))", "@int(x,0,1) ln(x)"] {
        for d in [60u32, pslq::HI_DIGITS] {
            let budget = Budget::unlimited();
            let t0 = Instant::now();
            let v = hiprec::evaluate_full(src, &p, d, &budget);
            println!("{src} @{d}: {:?} 桁、{:.0} ms、仕事 {}", v.map(|v| v.digits), t0.elapsed().as_secs_f64() * 1e3, budget.used());
        }
    }
}
