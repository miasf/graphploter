//! 0 に近づく極限で、外挿の丸めの残り（$2^{-47} \approx 7.1 \times 10^{-15}$ など）を値として出さないこと（docs/debug-log.md）。
//! 本当に小さい極限（$10^{-20}$ など）は 0 にしない。画面と同じ入口（`graph_core::plot`）で、1 変数・多変数・ベクトルの極限を確かめる

use graph_core::{plot, MeshResult};

fn run(src: &str) -> MeshResult {
    graph_core::mesh::set_fixed_timing(true);
    graph_core::definitions("");
    plot(
        src, &[-3.0, 3.0, -3.0, 3.0, -3.0, 3.0], 40, 24, "t", &[0.0, 5.0], "", &[], "", 3, &[0, 1, 2], &[0.0; 3],
        &[f64::NAN; 6], "", &[], 16, &[0.0; 10], &[0.0; 5], 0.0, 0, false, true, 1, false, 0,
    )
    .ok()
    .unwrap_or_else(|| panic!("{src} が描けない"))
}

/// 1 変数の極限のパネルの値（`limit_values` の最後）
fn one(src: &str) -> f64 {
    let v = run(src).limit_values();
    assert_eq!(v.len(), 8, "{src}: 極限のパネルが無い");
    v[7]
}

/// 多変数の極限の値（`multi_limit`: [n, 点 × n, 判定, 値, …]）
fn multi(src: &str) -> f64 {
    let f = run(src).multi_limit();
    assert!(!f.is_empty(), "{src}: 多変数の極限の結果が無い");
    let n = f[0] as usize;
    assert_eq!(f[1 + n], 1.0, "{src}: 近づいて見えると出ない {f:?}");
    f[2 + n]
}

/// ベクトルの極限の成分の値（`vector_limit`: [n, 点 × n, 向き, 数列, m, 名指し, (状態, 値, 左 2, 右 2) × m]）
fn vector(src: &str) -> Vec<f64> {
    let f = run(src).vector_limit();
    assert!(!f.is_empty(), "{src}: ベクトルの極限の結果が無い");
    let at = 1 + f[0] as usize + 2;
    let m = f[at] as usize;
    (0..m).map(|i| f[at + 3 + 6 * i]).collect()
}

#[test]
fn limits_of_zero_are_exactly_zero() {
    for src in ["@lim(t,∞) 1/t", "@lim(t,-∞) 1/t", "@lim(x,0) x^2", "@lim(x,0) x", "@lim(x,0) x sin(1/x)", "@lim(t,∞) 1/t^2", "@lim(t,∞) 1/sqrt(t)"] {
        let v = one(src);
        assert_eq!(v, 0.0, "{src}: {v:e}");
    }
    assert_eq!(vector("@lim(t,∞) (1/t, e^(-t), 1)"), [0.0, 0.0, 1.0]);
    assert_eq!(vector("@lim(t,0) (t^2, (sin(t))/t)"), [0.0, 1.0]);
    let v = multi("@mlim((x,y),(0,0)) (x^2+y^2)");
    assert_eq!(v, 0.0, "{v:e}");
}

#[test]
fn small_limits_are_kept() {
    for (src, want) in [
        ("@lim(x,0) 10^(-20) (sin(x))/x", 1e-20),
        ("@lim(t,∞) (10^(-12) + 1/t)", 1e-12),
        ("@lim(t,∞) (10^(-20) + 1/t)", 1e-20),
        ("@lim(x,0) 10^(-30) (1 + x)", 1e-30),
    ] {
        let v = one(src);
        assert!((v - want).abs() <= 1e-6 * want, "{src}: {v:e}（期待 {want:e}）");
    }
    let v = vector("@lim(x,0) (10^(-20) (sin(x))/x, x)");
    assert!((v[0] - 1e-20).abs() <= 1e-26 && v[1] == 0.0, "{v:?}");
}

