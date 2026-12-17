//! 振れながら 0 に近づく数列の極限（sin n / n）。2026-12-17 に文書 21 の RD14 で見つけた弱さ（#361）。
//! 値は Wolfram の DiscreteLimit で確かめた（sin n / n → 0、cos n / n² → 0、1 + sin n / n → 1、(−1)ⁿ / n → 0、(−1)ⁿ・sin n は極限なし）
//!
//! 文書 22 の RC8（D8・#362）: 振れ幅が n^(−p)（p ≥ 0.25）でそろって縮む列は、振れの中心に収束と言い、
//! 説明に縮み方と n = 2^47 に残る振れ幅（誤差）を出す。そろわなければ「振動」と言わずに「確認できません」

use graph_core::equation::eval_constant;
use graph_core::eval::Params;
use graph_core::expand;

/// 値と、そのとき出た説明の注
fn value_and_notes(src: &str) -> (Result<f64, String>, String) {
    let _d = expand::install(expand::Defs::parse("", &Params::new()));
    let v = eval_constant(src);
    (v, expand::notes().join(" "))
}

/// 数列の n → ∞ で、項の符号が不規則に振れながら近づく式
#[test]
fn oscillating_sequences_converge() {
    for (src, want) in [
        ("@lim(n,∞) sin(n)/n", 0.0),
        ("@lim(n,∞) cos(n)/n^2", 0.0),
        ("@lim(n,∞) (1+sin(n)/n)", 1.0),
        ("@lim(n,∞) (-1)^n/n", 0.0),
        ("@lim(n,∞) sin(n)/n^0.75", 0.0),
    ] {
        let (v, notes) = value_and_notes(src);
        let v = v.unwrap_or_else(|e| panic!("{src}: {e}"));
        assert!((v - want).abs() < 1e-9, "{src} = {v}");
        // 遠くの項の値がそろう列（#361 の道）には、残る振れ幅の説明は付かない
        assert!(!notes.contains("振れ幅"), "{src}: {notes}");
    }
}

/// 遠くの添字 2^k だけを見ると値がそろって見える列も、続いた項が縮まなければ極限にしない
#[test]
fn far_terms_alone_do_not_decide() {
    // (−1)ⁿ は 2^k ではどれも 1、sin n は振れたまま
    for src in ["@lim(n,∞) (-1)^n", "@lim(n,∞) sin(n)", "@lim(n,∞) ((-1)^n (1+1/n))"] {
        let e = eval_constant(src).expect_err(src);
        assert!(e.contains("振動"), "{src}: {e}");
    }
    // sin(ln n) は続いた項がほとんど動かない（添字 4,096 の手前の 24 個で 0.006）ので、RC8 の前から「確認できません」。
    // 遠くの区間ごとの振れ幅は縮まず（区間の中の振れ幅は 1/n でも、区間 [2^k, 2^{k+1}] では ln 2 ほど動く）、値にはしない
    let e = eval_constant("@lim(n,∞) sin(ln(n))").expect_err("sin(ln n)");
    assert!(e.contains("確認できません") || e.contains("振動"), "{e}");
}

/// 今までも正しかったもの
#[test]
fn monotone_and_continuous_limits() {
    assert_eq!(eval_constant("@lim(n,∞) 1/n").unwrap(), 0.0);
    assert!(eval_constant("@lim(x,∞) sin(x)/x").unwrap().abs() < 1e-9);
    assert!((eval_constant("@lim(n,∞) (1+1/n)^n").unwrap() - std::f64::consts::E).abs() < 1e-9);
}

/// 残る振れ幅の説明の数（「±7.8×10⁻⁸ ほど」の 7.8×10⁻⁸）
fn residual_in(notes: &str) -> f64 {
    let after = notes.split("2^47 で ±").nth(1).unwrap_or_else(|| panic!("残る振れ幅がない: {notes}"));
    let text = after.split(" ほど").next().unwrap();
    let (mantissa, exponent) = text.split_once("×10").unwrap_or_else(|| panic!("{text}"));
    let digits: String = exponent
        .chars()
        .map(|c| match c {
            '⁻' => '-',
            c => char::from_digit("⁰¹²³⁴⁵⁶⁷⁸⁹".chars().position(|d| d == c).unwrap() as u32, 10).unwrap(),
        })
        .collect();
    mantissa.parse::<f64>().unwrap() * 10f64.powi(digits.parse().unwrap())
}

/// 振れ幅がゆっくり縮む（1/√n）列は、振れの中心 0 に収束と言い、n = 2^47 に残る振れ幅（10⁻⁷ の桁）を誤差として出す（#362）
#[test]
fn slow_decay_is_not_called_oscillation() {
    for (src, var) in [("@lim(n,∞) sin(n)/sqrt(n)", "n"), ("@lim(x,∞) sin(x)/sqrt(x)", "x")] {
        let (v, notes) = value_and_notes(src);
        let v = v.unwrap_or_else(|e| panic!("{src}: {e}"));
        assert!(v.abs() < 1e-6, "{src} = {v}");
        assert!(notes.contains(&format!("振れ幅は {var}^(−0.5) ほどで縮みます")), "{src}: {notes}");
        assert!(notes.contains(&format!("{var} = 2^47 で ±")) && notes.contains("値はその桁まで"), "{src}: {notes}");
        // 1/√(2^47) ≈ 8.4 × 10⁻⁸
        let r = residual_in(&notes);
        assert!((2e-8..5e-7).contains(&r), "{src}: {r:e} {notes}");
    }
}

/// 振れの中心が 0 でない列・n^(−0.3) の列・x → −∞
#[test]
fn slow_decay_other_centers() {
    let (v, notes) = value_and_notes("@lim(n,∞) (1+sin(n)/sqrt(n))");
    assert_eq!(v, Ok(1.0), "{notes}");
    assert!(notes.contains("n^(−0.5)"), "{notes}");
    // sin n / n^0.3 は n = 2^47 でも 10⁻⁴ ほど振れる（値は 3〜4 桁しか確かでない）
    let (v, notes) = value_and_notes("@lim(n,∞) sin(n)/n^0.3");
    assert_eq!(v, Ok(0.0), "{notes}");
    assert!(notes.contains("n^(−0.3)"), "{notes}");
    let r = residual_in(&notes);
    assert!((1e-5..1e-3).contains(&r), "{r:e} {notes}");
    let (v, notes) = value_and_notes("@lim(x,-∞) cos(x)/sqrt(-x)");
    assert_eq!(v, Ok(0.0), "{notes}");
    assert!(notes.contains("x = −2^47 で ±"), "{notes}");
}

/// 振れ幅の縮みが遅すぎる（p < 0.25）列は「振動」とも収束とも言わない。ゆっくり 0 へ減るだけの列の途中の値を極限にしない
#[test]
fn too_slow_decay_is_unknown() {
    for src in ["@lim(n,∞) (-1)^n n^(-0.1)", "@lim(x,∞) x^(-0.1) sin(x)"] {
        match value_and_notes(src) {
            (Ok(v), _) => assert!(v.abs() < 1e-6, "{src} = {v}"),
            (Err(e), _) => assert!(!e.contains("振動"), "{src}: {e}"),
        }
    }
    // 振れの中心が 1/ln n で動く列は、最後の区間の中心（0.03）を値にしない
    match eval_constant("@lim(n,∞) (1/ln(n) + sin(n)/sqrt(n))") {
        Ok(v) => assert!(v.abs() < 1e-6, "{v}"),
        Err(e) => assert!(!e.contains("振動"), "{e}"),
    }
}
