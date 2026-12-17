//! 振れながら 0 に近づく数列の極限（sin n / n）。2026-12-17 に文書 21 の RD14 で見つけた弱さ（#361）。
//! 値は Wolfram の DiscreteLimit で確かめた（sin n / n → 0、cos n / n² → 0、1 + sin n / n → 1、(−1)ⁿ / n → 0、(−1)ⁿ・sin n は極限なし）

use graph_core::equation::eval_constant;

/// 数列の n → ∞ で、項の符号が不規則に振れながら近づく式
#[test]
fn oscillating_sequences_converge() {
    for (src, want) in [
        ("@lim(n,∞) sin(n)/n", 0.0),
        ("@lim(n,∞) cos(n)/n^2", 0.0),
        ("@lim(n,∞) (1+sin(n)/n)", 1.0),
        ("@lim(n,∞) (-1)^n/n", 0.0),
        // n^0.75 まで。sin n / √n は 2^47 でも 1e-7 振れて、連続の sin x / √x と同じく確かめられない
        ("@lim(n,∞) sin(n)/n^0.75", 0.0),
    ] {
        let v = eval_constant(src).unwrap_or_else(|e| panic!("{src}: {e}"));
        assert!((v - want).abs() < 1e-9, "{src} = {v}");
    }
}

/// 遠くの添字 2^k だけを見ると値がそろって見える列も、続いた項が縮まなければ極限にしない
#[test]
fn far_terms_alone_do_not_decide() {
    // (−1)ⁿ は 2^k ではどれも 1、sin n は振れたまま
    for src in ["@lim(n,∞) (-1)^n", "@lim(n,∞) sin(n)", "@lim(n,∞) ((-1)^n (1+1/n))"] {
        assert!(eval_constant(src).is_err(), "{src} = {:?}", eval_constant(src));
    }
}

/// 今までも正しかったもの
#[test]
fn monotone_and_continuous_limits() {
    assert_eq!(eval_constant("@lim(n,∞) 1/n").unwrap(), 0.0);
    assert!(eval_constant("@lim(x,∞) sin(x)/x").unwrap().abs() < 1e-9);
    assert!((eval_constant("@lim(n,∞) (1+1/n)^n").unwrap() - std::f64::consts::E).abs() < 1e-9);
}

/// 振れ幅がゆっくり縮む（1/√n）列は、値を出せなくても「振動」とは言わない
#[test]
#[ignore = "#362: sin(n)/√n を「振動のため」と言う（0 に収束する）"]
fn slow_decay_is_not_called_oscillation() {
    match eval_constant("@lim(n,∞) sin(n)/sqrt(n)") {
        Ok(v) => assert!(v.abs() < 1e-6, "{v}"),
        Err(e) => assert!(!e.contains("振動"), "{e}"),
    }
}
