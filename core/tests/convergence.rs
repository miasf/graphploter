//! 部分和の列を累積で計算する（文書 2 `docs/plan-analysis.md` の X2）。
//! $\lim_{n\to\infty}\sum_{k=a}^{n}$ 項 を、画面と同じ入口（`plot`。極限だけの行）で確かめる
use graph_core::convergence::partial_sums;
use graph_core::eval::Program;
use graph_core::{definitions, parser, plot, MeshResult};

/// `plot` を、表示範囲 [−3, 3]³ で呼ぶ。`params` は (名前, 値) の並び
fn run(src: &str, params: &[(&str, f64)]) -> MeshResult {
    graph_core::mesh::set_fixed_timing(true);
    definitions("");
    let names: Vec<&str> = params.iter().map(|p| p.0).collect();
    let values: Vec<f64> = params.iter().flat_map(|p| [p.1, 0.0]).collect();
    plot(
        src,
        &[-3.0, 3.0, -3.0, 3.0, -3.0, 3.0],
        40,
        24,
        "t",
        &[0.0, 5.0],
        &names.join(","),
        &values,
        "",
        3,
        &[0, 1, 2],
        &[0.0; 3],
        &[f64::NAN; 6],
        "",
        &[],
        16,
        &[0.0; 10],
        &[0.0; 5],
        0.0,
        0,
        false,
        false,
        1,
        false,
        0,
    )
    .ok()
    .unwrap_or_else(|| panic!("{src} が描けない"))
}

/// 極限のパネルの数（`limit_values`: [近づく先, 向き, 左の状態, 左の値, 右の状態, 右の値, 定義された値, 極限]）。
/// 状態は 0 判定できない・1 有限・2 無限・3 振動
fn limit(src: &str) -> Vec<f64> {
    let v = run(src, &[]).limit_values();
    assert_eq!(v.len(), 8, "{src}: 極限のパネルが無い");
    v
}

fn converges_to(src: &str, expected: f64, tol: f64) {
    let v = limit(src);
    assert_eq!(v[4], 1.0, "{src}: 有限の値に収束と出ない {v:?}");
    assert!((v[7] - expected).abs() <= tol, "{src}: {} ≠ {expected}（差 {:e}）", v[7], v[7] - expected);
}

/// 収束と言わない（有限の値を出さない）
fn not_finite(src: &str) -> Vec<f64> {
    let v = limit(src);
    assert_ne!(v[4], 1.0, "{src}: 発散・振動するのに収束と出た {v:?}");
    assert!(!v[7].is_finite(), "{src}: 有限の極限 {}", v[7]);
    v
}

/// 計画の完了の条件の表
#[test]
fn partial_sums_of_the_plan() {
    let pi = std::f64::consts::PI;
    converges_to("@lim(n,∞) @sum(k,1,n) 1/k^2", pi * pi / 6.0, 1e-8);
    converges_to("@lim(n,∞) @sum(k,1,n) 1/k^1.5", 2.612375348685488, 1e-6);
    let harmonic = limit("@lim(n,∞) @sum(k,1,n) 1/k");
    assert_eq!([harmonic[4], harmonic[7]], [2.0, f64::INFINITY], "Σ 1/k: {harmonic:?}");
    let alternating = limit("@lim(n,∞) @sum(k,1,n) (-1)^k");
    assert_eq!(alternating[4], 3.0, "Σ (−1)^k: {alternating:?}");
    assert!(alternating[7].is_nan());
    // 今と同じ
    converges_to("@lim(n,∞) @sum(k,1,n) 1/2^k", 1.0, 1e-8);
    converges_to("@lim(n,∞) (1+1/n)^n", std::f64::consts::E, 1e-8);
}

/// 発散・振動する級数を収束と言わない（とても遅い発散 Σ 1/(k ln k) は「確認できません」でよい）
#[test]
fn divergent_series_are_not_called_convergent() {
    for src in [
        "@lim(n,∞) @sum(k,2,n) 1/(k ln(k))",
        "@lim(n,∞) @sum(k,2,n) 1/(k ln(k) ln(ln(k)+1))",
        "@lim(n,∞) @sum(k,1,n) ln(k)/k",
        "@lim(n,∞) @sum(k,1,n) 1/k^0.99",
        "@lim(n,∞) @sum(k,1,n) 1/sqrt(k)",
        "@lim(n,∞) @sum(k,1,n) (-1)^k k",
        "@lim(n,∞) @sum(k,1,n) (-1)^k/k^0.01",
        "@lim(n,∞) @sum(k,1,n) sin(k)",
        "@lim(n,∞) @sum(k,1,n) (cos(k)/ln(k+1)^0.1 + 1/k)",
        "@lim(n,∞) @sum(k,1,n) k/(k+1)",
    ] {
        not_finite(src);
    }
    // 発散の向き
    assert_eq!(limit("@lim(n,∞) @sum(k,1,n) -1/k")[7], f64::NEG_INFINITY);
    assert_eq!(limit("@lim(n,∞) @sum(k,1,n) 1/(2k+1)")[7], f64::INFINITY);
    assert_eq!(limit("@lim(n,∞) @sum(k,1,n) 1/sqrt(k)")[7], f64::INFINITY);
    assert_eq!(limit("@lim(n,∞) @sum(k,1,n) k/(k+1)")[7], f64::INFINITY);
    let oscillation = limit("@lim(n,∞) @sum(k,1,n) (-1)^k k");
    assert_eq!(oscillation[4], 3.0, "Σ (−1)^k k: {oscillation:?}");
}

/// ゆっくり収束する級数・交代級数・始まりの添字・スライダー
#[test]
fn convergent_series() {
    let ln2 = std::f64::consts::LN_2;
    converges_to("@lim(n,∞) @sum(k,1,n) (-1)^(k+1)/k", ln2, 1e-8);
    converges_to("@lim(n,∞) @sum(k,0,n) 1/2^k", 2.0, 1e-8);
    converges_to("@lim(n,∞) @sum(k,2,n) 1/(k^2-1)", 0.75, 1e-8);
    converges_to("@lim(n,∞) @sum(k,1,n) 1/k^3", 1.2020569031595942, 1e-8);
    converges_to("@lim(n,∞) @sum(k,0,n) 1/k!", std::f64::consts::E, 1e-8);
    converges_to("@lim(n,∞) @seqlim(m,∞) @sum(k,1,m) 1/k^2", std::f64::consts::PI.powi(2) / 6.0, 1e-8);
    let mut m = run("@lim(n,∞) @sum(k,1,n) a^k", &[("a", 0.5)]);
    assert!((m.limit_values()[7] - 1.0).abs() < 1e-8);
    assert_eq!(m.used_params(), "a");
    // 部分和の点は 2^20 項まで
    assert!(m.limit_sequence());
    let samples = m.take_limit_samples();
    assert!(samples.chunks_exact(2).any(|p| p[0] == 1_048_576.0), "2^20 の部分和が無い");
    assert!(samples.chunks_exact(2).all(|p| p[0].fract() == 0.0));
}

/// 項が n を使う和は今までの道（添字ごとに展開し直す）のまま
#[test]
fn terms_using_the_limit_variable_keep_the_old_path() {
    // 今までの道（Σ の項が 2,000 を超えると添字 512 まで）では「確認できません」（X2 の前と同じ。debug-log）。違う値は出さない
    let mut m = run("@lim(n,∞) @sum(k,1,n) 1/(n+k)", &[]);
    let v = m.limit_values();
    assert!(v[7].is_nan() || (v[7] - std::f64::consts::LN_2).abs() < 1e-6, "{v:?}");
    let samples = m.take_limit_samples();
    assert!(samples.chunks_exact(2).all(|p| p[0] <= 4_096.0), "今までの道の添字は 4,096 まで");
}

/// `partial_sums` そのもの: 累積の値、空の和、項が実数でなくなった先、順番に関係なく同じ値
#[test]
fn partial_sums_accumulate_each_term_once() {
    let term = |src: &str| Program::compile(&parser::parse(src).unwrap(), &["k"]).unwrap();
    let k = term("k");
    let at = [1, 2, 10, 4_095, 4_096, 4_097, 100_000, 1 << 20];
    let sums = partial_sums(&k, 1, &at);
    for (n, s) in at.iter().zip(&sums) {
        assert_eq!(*s, (n * (n + 1) / 2) as f64, "Σ_{{k=1}}^{n} k");
    }
    // 順番を入れ替えても、同じブロックの中で行き来しても同じ値
    let reversed: Vec<u64> = at.iter().rev().copied().collect();
    let back = partial_sums(&k, 1, &reversed);
    assert_eq!(back.iter().rev().copied().collect::<Vec<_>>(), sums);
    // 始まりより前は空の和 0、項の数が 2^21 を超えると NaN
    let from_ten = partial_sums(&k, 10, &[5, 9, 10, 12, (1 << 21) + 9, (1 << 21) + 10]);
    assert_eq!(&from_ten[..4], &[0.0, 0.0, 10.0, 33.0]);
    assert!(from_ten[4].is_finite() && from_ten[5].is_nan());
    // 項が ∞ になった所から先は NaN
    let pole = partial_sums(&term("1/(k-5)"), 1, &[4, 5, 6, 10_000]);
    assert!(pole[0].is_finite() && pole[1..].iter().all(|s| s.is_nan()), "{pole:?}");
    // 1/2^k は k ≥ 1024 で途中の 2^k があふれて NaN（1/∞）になるが、その前に項は和に効かなくなっているので飛ばす
    let half = partial_sums(&term("1/2^k"), 1, &[1_000, 1_100, 1 << 20]);
    assert_eq!(half, vec![1.0; 3]);
    // 補償つきの和: 0.1 を 2^20 回足しても丸めの誤差がたまらない（そのまま足すと 10⁻⁶ ほどずれる）
    let tenth = partial_sums(&term("0.1"), 1, &[1 << 20]);
    assert!((tenth[0] - 104_857.6).abs() <= 2e-11, "{}", tenth[0]);
}

/// 計画の完了の条件の時間（1 行 100 ms 以内）
#[test]
#[cfg_attr(any(debug_assertions, not(feature = "timing")), ignore = "時間を測るテスト。区切りで cargo test --release --features timing")]
fn partial_sums_are_fast() {
    for src in [
        "@lim(n,∞) @sum(k,1,n) 1/k^2",
        "@lim(n,∞) @sum(k,1,n) 1/k^1.5",
        "@lim(n,∞) @sum(k,1,n) 1/k",
        "@lim(n,∞) @sum(k,1,n) (-1)^k",
    ] {
        run(src, &[]);
        let t = std::time::Instant::now();
        run(src, &[]);
        let ms = t.elapsed().as_secs_f64() * 1e3;
        println!("{src}: {ms:.1} ms");
        assert!(ms < 100.0, "{src}: {ms:.1} ms");
    }
}
