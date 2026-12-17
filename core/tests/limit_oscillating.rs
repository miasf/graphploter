//! 振れながら 0 に近づく数列の極限（sin n / n）。2026-12-17 に文書 21 の RD14 で見つけた弱さ（#361）

use graph_core::equation::eval_constant;

/// 数列の n → ∞ で、項の符号が不規則に振れながら 0 に近づく式。連続の x → ∞ の道（sin(x)/x → 0）は今も正しい
#[test]
#[ignore = "#361: 数列の極限が sin(n)/n を確かめられない（「極限の収束を数値計算で確認できません」）"]
fn oscillating_sequences_tend_to_zero() {
    for src in ["@lim(n,∞) sin(n)/n", "@lim(n,∞) cos(n)/n^2"] {
        let v = eval_constant(src).unwrap_or_else(|e| panic!("{src}: {e}"));
        assert!(v.abs() < 1e-9, "{src} = {v}");
    }
}

/// 今も正しいもの（比べるため）
#[test]
fn monotone_and_continuous_limits() {
    assert_eq!(eval_constant("@lim(n,∞) 1/n").unwrap(), 0.0);
    assert!(eval_constant("@lim(x,∞) sin(x)/x").unwrap().abs() < 1e-9);
}
