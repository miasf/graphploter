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

// ---------------------------------------------------------------- X3: 級数・広義積分を極限の仲間として出す

/// 級数・広義積分の行の結果: 極限のパネルの数（[`limit`] と同じ 8 個）と、判定の目安（`convergence` の並び）
struct Shown {
    limit: Vec<f64>,
    head: Vec<f64>,
    /// (種類, 値, 値 2, 安定, 向き, 端)
    hints: Vec<[f64; 6]>,
    kind: String,
    sequence: bool,
    samples: Vec<f64>,
}

impl Shown {
    /// 右（∞ の端・下の端）か左（−∞ の端・上の有限の端）の状態と値（0 判定できない・1 有限・2 無限・3 振動）
    fn verdict(&self) -> (f64, f64) {
        let left = self.limit[0] == f64::NEG_INFINITY || self.limit[1] < 0.0;
        if left { (self.limit[2], self.limit[3]) } else { (self.limit[4], self.limit[5]) }
    }
    fn hint(&self, kind: f64) -> Option<[f64; 6]> {
        self.hints.iter().copied().find(|h| h[0] == kind)
    }
    /// 「収束の目安」（向き 1）か「収束」（ライプニッツ）を出したか
    fn says_converges(&self) -> bool {
        self.hints.iter().any(|h| h[4] == 1.0 || (h[0] == 4.0 && h[1] == 1.0))
    }
    /// 「発散の目安」（向き −1）か「項が 0 に近づかない」を出したか
    fn says_diverges(&self) -> bool {
        self.hints.iter().any(|h| h[4] == -1.0 || h[0] == 1.0)
    }
}

const TERM_NOT_ZERO: f64 = 1.0;
const RATIO: f64 = 2.0;
const POWER: f64 = 3.0;
const ALTERNATING: f64 = 4.0;
const END_POWER: f64 = 5.0;

fn shown(src: &str) -> Shown {
    let mut m = run(src, &[]);
    let limit = m.limit_values();
    assert_eq!(limit.len(), 8, "{src}: 極限のパネルが無い（{}）", m.kind());
    let c = m.convergence();
    assert!(c.len() >= 4, "{src}: 判定の目安が無い");
    let hints = c[4..].chunks_exact(6).map(|h| [h[0], h[1], h[2], h[3], h[4], h[5]]).collect();
    Shown { limit, head: c[..4].to_vec(), hints, kind: m.kind(), sequence: m.limit_sequence(), samples: m.take_limit_samples() }
}

/// 値が出る行は今と同じ（値だけ。パネルは出さない）
fn value_only(src: &str, expected: f64, tol: f64) {
    let m = run(src, &[]);
    assert!(m.limit_values().is_empty() && m.convergence().is_empty(), "{src}: 値が出るのにパネルが出た");
    let v = m.values();
    assert_eq!(v.len(), 7, "{src}: 値が無い {v:?}");
    assert!((v[5] - expected).abs() <= tol, "{src}: {} ≠ {expected}", v[5]);
}

/// 今までの誤りのまま（`plot` は誤りを JsError にするので、`compile_with` で確かめる）
fn still_refused(src: &str, why: &str) {
    match graph_core::equation::compile_with(src, &graph_core::eval::Params::new(), &graph_core::equation::Space::standard()) {
        Ok(p) => panic!("{src}: 誤りのはずが {} になった", p.kind_label()),
        Err(e) => assert!(e.contains(why), "{src}: 「{e}」（{why}と出すはず）"),
    }
}

/// 計画の完了の条件の表（文書 2 の X3）
#[test]
fn series_and_integrals_of_the_plan() {
    // Σ 1/k: +∞ に発散、p ≈ 1.00（発散の目安）
    let s = shown("@sum(k,1,∞) 1/k");
    assert_eq!(s.verdict(), (2.0, f64::INFINITY), "Σ 1/k: {:?}", s.limit);
    let p = s.hint(POWER).expect("Σ 1/k: べきの目安が無い");
    assert!((p[2] - 1.0).abs() < 1e-3 && p[3] == 1.0 && p[4] == -1.0, "Σ 1/k: {p:?}");
    assert!(s.hint(RATIO).is_some_and(|r| r[4] == 0.0), "Σ 1/k: 比は 1（比では決まらない）");
    assert_eq!(s.head[..2], [1.0, 1.0]);
    assert!(s.sequence && s.kind.starts_with("級数"), "{}", s.kind);
    // Σ (−1)^k: 振動、項が 0 に近づかない（確かな理由があれば、目安は出さない）
    let s = shown("@sum(k,1,∞) (-1)^k");
    assert_eq!(s.verdict().0, 3.0, "Σ (−1)^k: {:?}", s.limit);
    assert_eq!(s.hints.len(), 1);
    assert_eq!(s.hints[0][..2], [TERM_NOT_ZERO, 1.0]);
    // Σ 1/k^1.01: 判定できない（値は出ない）、p = 1.01 ± 0.005（収束の目安）
    let s = shown("@sum(k,1,∞) 1/k^1.01");
    assert_eq!(s.verdict().0, 0.0, "Σ 1/k^1.01: {:?}", s.limit);
    assert!(s.limit[7].is_nan());
    let p = s.hint(POWER).expect("Σ 1/k^1.01: べきの目安が無い");
    assert!((p[2] - 1.01).abs() <= 0.005 && p[3] == 1.0 && p[4] == 1.0, "Σ 1/k^1.01: {p:?}");
    // Σ_{k≥2} 1/(k ln k): 収束と言わない・収束の目安を出さない
    let s = shown("@sum(k,2,∞) 1/(k ln(k))");
    assert_ne!(s.verdict().0, 1.0, "Σ 1/(k ln k): {:?}", s.limit);
    assert!(!s.says_converges(), "Σ 1/(k ln k): 収束の目安を出した {:?}", s.hints);
    let p = s.hint(POWER).expect("Σ 1/(k ln k): べきの目安が無い");
    assert!(p[3] == 0.0 || p[4] == -1.0, "Σ 1/(k ln k): {p:?}");
    // Σ 1/(k ln(k+1)²): 収束と言わない（値が出ない）。収束の目安は出してよい
    let s = shown("@sum(k,1,∞) 1/(k ln(k+1)^2)");
    assert_ne!(s.verdict().0, 1.0, "Σ 1/(k ln² (k+1)): {:?}", s.limit);
    assert!(!s.says_diverges(), "Σ 1/(k ln² (k+1)): 発散の目安を出した {:?}", s.hints);
    // Σ (−1)^(k+1)/k・Σ 1/k²・∫_0^∞ sin x / x: 値（今と同じ。パネルは出さない）
    value_only("@sum(k,1,∞) (-1)^(k+1)/k", std::f64::consts::LN_2, 1e-10);
    value_only("@sum(k,1,∞) 1/k^2", std::f64::consts::PI.powi(2) / 6.0, 1e-10);
    value_only("@int(x,0,∞) sin(x)/x", std::f64::consts::FRAC_PI_2, 1e-8);
    // ∫_1^∞ dx/x・∫_0^1 dx/x: +∞ に発散、p ≈ 1
    for src in ["@int(x,1,∞) 1/x", "@int(x,0,1) 1/x"] {
        let s = shown(src);
        assert_eq!(s.verdict(), (2.0, f64::INFINITY), "{src}: {:?}", s.limit);
        let p = s.hint(END_POWER).expect("端のべきが無い");
        assert!((p[2] - 1.0).abs() < 1e-3 && p[4] == -1.0, "{src}: {p:?}");
        assert!(!s.sequence && s.kind.starts_with("広義積分"), "{src}: {}", s.kind);
    }
    // 下の端 0 を R にする（右から近づく）
    assert_eq!(shown("@int(x,0,1) 1/x").limit[..2], [0.0, 1.0]);
    // ∫_1^∞ x^(−1.01): 判定できない、p ≈ 1.01（収束の目安）
    let s = shown("@int(x,1,∞) x^(-1.01)");
    assert_eq!(s.verdict().0, 0.0, "∫ x^(−1.01): {:?}", s.limit);
    let p = s.hint(END_POWER).expect("∫ x^(−1.01): 端のべきが無い");
    assert!((p[2] - 1.01).abs() <= 0.005 && p[4] == 1.0, "∫ x^(−1.01): {p:?}");
    // ∫_0^∞ sin x: 振動
    for src in ["@int(x,0,∞) sin(x)", "@int(t,0,∞) cos(t)"] {
        let s = shown(src);
        assert_eq!(s.verdict().0, 3.0, "{src}: {:?}", s.limit);
    }
}

/// 落とし穴: とても遅く発散するものに「収束」「収束の目安」を出さない（p の推定がずれる。計画の 6 章）
#[test]
fn slow_divergence_is_not_called_convergent() {
    for src in [
        "@sum(k,2,∞) 1/(k ln(k))",
        "@sum(k,2,∞) 1/(k sqrt(ln(k)))",
        "@sum(k,2,∞) 1/(k ln(k)^0.2)",
        "@sum(k,3,∞) 1/(k ln(k) ln(ln(k)))",
        "@sum(k,1,∞) 1/(k-0.5)",
        "@sum(k,1,∞) 1/sqrt(k)",
        "@sum(k,1,∞) k/(k^2+1)",
        "@int(x,2,∞) 1/(x ln(x))",
        "@int(x,2,∞) 1/(x sqrt(ln(x)))",
        "@int(x,0,0.5) 1/(x sqrt(abs(ln(x))))",
        "@int(x,0,1) 1/x",
        "@int(x,0,∞) 1/x",
        "@int(x,1,∞) 1/sqrt(x)",
    ] {
        let s = shown(src);
        assert_ne!(s.verdict().0, 1.0, "{src}: 収束と出た {:?}", s.limit);
        assert!(!s.says_converges(), "{src}: 収束の目安を出した {:?}", s.hints);
    }
    // 発散の向き
    assert_eq!(shown("@sum(k,1,∞) -1/k").verdict(), (2.0, f64::NEG_INFINITY));
    assert_eq!(shown("@int(x,0,∞) 1/x").verdict(), (2.0, f64::INFINITY));
    assert_eq!(shown("@int(x,-∞,0) e^(-x)").verdict(), (2.0, f64::INFINITY), "あふれる中身");
    assert_eq!(shown("@int(x,1,∞) 1/sqrt(x)").verdict(), (2.0, f64::INFINITY));
}

/// 落とし穴: ゆっくり収束するものに「発散」「振動」「項が 0 に近づかない」「発散の目安」を出さない
#[test]
fn slow_convergence_is_not_called_divergent() {
    for src in [
        "@sum(k,1,∞) 1/k^1.01",
        "@sum(k,1,∞) (-1)^k/k^0.01",
        "@sum(k,1,∞) (-1)^k/ln(k+1)",
        "@sum(k,1,∞) sin(k)/k^0.01",
        "@sum(k,1,∞) cos(k)/ln(k+1)",
        "@int(x,1,∞) x^(-1.01)",
        "@int(x,0,1) x^(-0.97)",
        "@int(t,1,∞) sin(t)/t^0.1",
    ] {
        let s = shown(src);
        assert!(![2.0, 3.0].contains(&s.verdict().0), "{src}: 発散・振動と出た {:?}", s.limit);
        assert!(!s.says_diverges(), "{src}: 発散の目安を出した {:?}", s.hints);
    }
    // 交代級数: 符号が交互で |a_k| は減るが、0 に近づくかは確かめられない（k^{0.01}）
    let s = shown("@sum(k,1,∞) (-1)^k/k^0.01");
    assert_eq!(s.hint(ALTERNATING).map(|h| h[1]), Some(0.0), "{:?}", s.hints);
    // 項の符号が変わるので、|a_k| の p ≤ 1 から発散とは言わない
    assert!(s.hint(POWER).is_some_and(|h| h[3] == 1.0 && h[4] == 0.0), "{:?}", s.hints);
    // 振動し続けるものは振動のまま（幅が縮まない）
    for src in ["@sum(k,1,∞) sin(k)", "@sum(k,1,∞) (-1)^k (1+1/k)", "@sum(k,1,∞) (-1)^k k"] {
        let s = shown(src);
        assert_eq!(s.verdict().0, 3.0, "{src}: {:?}", s.limit);
        assert_eq!(s.hint(TERM_NOT_ZERO).map(|h| h[0]), Some(TERM_NOT_ZERO), "{src}: {:?}", s.hints);
    }
}

/// X3 の道に入らない行: 値が出る・区間の中の特異点・初めの項が実数でない・eval_constant（`core/tests/improper.rs` と同じ誤り）
#[test]
fn other_lines_keep_their_errors() {
    still_refused("@sum(k,1,∞) 1/(k-5)", "実数");
    // 区間の中の特異点・式の一部の ∞ の和は、パネルでなく、値の状態の文（文書 41 の CG3。tests/limits_state.rs）
    for (src, says) in [("@int(x,-1,1) 1/x", "∞ − ∞"), ("@int(x,0,2) tan(x)", "∞ − ∞"), ("@int(x,0,∞) 1/(x-1)^2", "+∞ に発散"), ("1 + @sum(k,1,∞) 1/k", "+∞ に発散")] {
        let m = run(src, &[]);
        assert!(m.convergence().is_empty() && m.values().is_empty(), "{src}: パネルか値が出た");
        assert!(m.kind().contains(says), "{src}: 「{}」（{says}と出すはず）", m.kind());
    }
    // eval_constant は今のまま誤り
    for src in ["@sum(k,1,∞) 1/k", "@int(x,1,∞) 1/x", "@int(x,0,∞) sin(x)", "@sum(k,1,∞) (-1)^k"] {
        assert!(graph_core::equation::eval_constant(src).is_err(), "{src}: eval_constant が値を返した");
    }
    // 極限の行は今までの道（目安は出さない）
    let m = run("@lim(n,∞) @sum(k,1,n) 1/k", &[]);
    assert!(m.convergence().is_empty());
}

/// 結果のパネルの中身: 部分和の点（N = 2^20 まで）、F(R) の線、変数の名前、両方の端が広義の積分を分けた点
#[test]
fn panel_contents() {
    let s = shown("@sum(k,1,∞) 1/k");
    assert!(s.samples.chunks_exact(2).any(|p| p[0] == 1_048_576.0), "2^20 の部分和が無い");
    assert!(s.samples.chunks_exact(2).all(|p| p[0].fract() == 0.0));
    assert_eq!(run("@sum(k,1,∞) 1/k", &[]).limit_variable(), "n");
    assert_eq!(run("@sum(k,1,∞) 1/k", &[]).convergence_index(), "k");
    // 添字が n・項に n を使えば、別の文字
    assert_eq!(run("@sum(n,1,∞) 1/n", &[]).limit_variable(), "m");
    assert_eq!(run("@sum(k,1,∞) 1/(k+n)", &[("n", 1.0)]).limit_variable(), "m");
    let s = shown("@int(t,1,∞) 1/t");
    assert!(s.samples.is_empty(), "積分には学習表示の標本を出さない");
    assert_eq!(s.head[..2], [2.0, 1.0]);
    assert!(s.head[2].is_nan(), "分けていない積分");
    let m = run("@int(t,1,∞) 1/t", &[]);
    assert_eq!((m.limit_variable(), m.convergence_index()), ("R".to_string(), "t".to_string()));
    // 両方の端が広義: 1 で分ける（∫_0^∞ dx/x は両方の端で発散。上の端を見せる）
    let s = shown("@int(x,0,∞) 1/x");
    assert_eq!(s.head[..3], [2.0, 1.0, 1.0]);
    assert_eq!(s.hints.iter().filter(|h| h[0] == END_POWER).count(), 2);
    // 両方の端が広義で、一方だけ発散: 発散する端を見せる（∫_0^∞ e^{−x}/x は 0 の端で発散）
    let s = shown("@int(x,0,∞) e^(-x)/x");
    assert_eq!((s.limit[0], s.head[1]), (0.0, -1.0), "{:?} {:?}", s.limit, s.head);
    assert_eq!(s.verdict(), (2.0, f64::INFINITY));
    // スライダーを使えば、使ったパラメータに数える
    let m = run("@sum(k,1,∞) 1/k^a", &[("a", 1.0)]);
    assert_eq!(m.used_params(), "a");
}

/// X2 の道（数列の極限）も、振動の幅が縮む部分和を「振動」と言わない
#[test]
fn shrinking_oscillation_of_partial_sums_is_unknown() {
    let v = limit("@lim(n,∞) @sum(k,1,n) (-1)^k/ln(k+1)");
    assert_eq!(v[4], 0.0, "{v:?}");
    assert_eq!(limit("@lim(n,∞) @sum(k,1,n) (-1)^k")[4], 3.0);
    assert_eq!(limit("@lim(n,∞) @sum(k,1,n) sin(k)")[4], 3.0);
}

/// 計画の完了の条件の時間（1 行 200 ms 以内）
#[test]
#[cfg_attr(any(debug_assertions, not(feature = "timing")), ignore = "時間を測るテスト。区切りで cargo test --release --features timing")]
fn convergence_lines_are_fast() {
    for src in [
        "@sum(k,1,∞) 1/k",
        "@sum(k,1,∞) (-1)^k",
        "@sum(k,1,∞) 1/k^1.01",
        "@sum(k,2,∞) 1/(k ln(k))",
        "@sum(k,1,∞) 1/(k ln(k+1)^2)",
        "@int(x,1,∞) 1/x",
        "@int(x,0,1) 1/x",
        "@int(x,1,∞) x^(-1.01)",
        "@int(x,0,∞) sin(x)",
        "@int(x,2,∞) 1/(x ln(x))",
        // 積のパネル（文書 19 の EL15）
        "@prod(k,1,∞) (1+1/k)",
        "@prod(k,1,∞) (1+i/k)",
        "@prod(k,2,∞) (1+(-1)^k/k^(0.75))",
    ] {
        run(src, &[]);
        let t = std::time::Instant::now();
        run(src, &[]);
        let ms = t.elapsed().as_secs_f64() * 1e3;
        println!("{src}: {ms:.1} ms");
        assert!(ms < 200.0, "{src}: {ms:.1} ms");
    }
}

/// ∞ までの積のパネル（文書 19 の EL15・D21）: 部分積 P_n の極限。`convergence` の種類は 3、目安は |a_k − 1| のべき
#[test]
fn product_panels() {
    // Π(1 + 1/k): P_n = n + 1 → +∞。|a_k − 1| = 1/k で p = 1、符号が一定なので発散の目安
    let m = run("@prod(k,1,∞) (1+1/k)", &[]);
    let v = m.limit_values();
    assert_eq!((v[4], v[5]), (2.0, f64::INFINITY), "{v:?}");
    let c = m.convergence();
    assert_eq!((c[0], c[3], c[4], c[8]), (3.0, 1.0, 3.0, -1.0), "{c:?}");
    assert!((c[6] - 1.0).abs() < 1e-6, "{c:?}");
    // 項が 1 に近づかない: 理由に a_k の行き先。2^n は +∞、(1/2)^n は 0（画面は「0 に発散」）
    let m = run("@prod(k,1,∞) 2", &[]);
    assert_eq!((m.limit_values()[4], m.limit_values()[5]), (2.0, f64::INFINITY));
    let c = m.convergence();
    assert_eq!((c[0], c[3], c[4], c[5]), (3.0, 1.0, 1.0, 2.0), "{c:?}");
    let m = run("@prod(k,1,∞) (1/2)", &[]);
    assert_eq!((m.limit_values()[4], m.limit_values()[5]), (1.0, 0.0));
    assert_eq!((m.convergence()[4], m.convergence()[5]), (1.0, 0.5));
    // 複素数の項で偏角が回り続ける: 振動。理由に大きさの行き先 √(sinh π / π)
    let m = run("@prod(k,1,∞) (1+i/k)", &[]);
    assert_eq!(m.limit_values()[4], 3.0);
    let c = m.convergence();
    assert_eq!(c[4], 6.0, "{c:?}");
    assert!((c[5] - 1.917_310_071_525_985).abs() < 1e-10, "{c:?}");
    // 値が出る積はパネルを出さない（0 に発散する積の値 0 と注も今のまま）
    for src in ["@prod(k,1,∞) (1+1/k^2)", "@prod(k,2,∞) (1-1/k)", "@prod(k,1,∞) (1+i/k^2)"] {
        assert!(run(src, &[]).limit_values().is_empty(), "{src}");
    }
}

/// ∫_0^∞ sin²x / x² = π/2（収束する。#258）。符号の変わらない振動は、|f| が 0 に触れる極小で区切って外挿する（文書 8 の LM4）。
/// 発散する sin²x / x は値を出さない
#[test]
fn sin_squared_over_x_squared_converges() {
    value_only("@int(x,0,∞) sin(x)^2/x^2", std::f64::consts::FRAC_PI_2, 1e-8);
    value_only("@int(x,1,∞) cos(x)^4/(1+x^2)", 0.195_178_035_699_066_2, 1e-8);
    let m = run("@int(x,1,∞) sin(x)^2/x", &[]);
    assert_ne!(m.values().len(), 7, "∫ sin²x/x は発散するのに値が出た");
}

/// 収束の判定（パネルが出るなら「収束」とその値、出ないなら値の行の値）。値が無ければ None
fn converged_value(src: &str) -> Option<f64> {
    let m = run(src, &[]);
    let lim = m.limit_values();
    if lim.len() == 8 {
        let left = lim[0] == f64::NEG_INFINITY || lim[1] < 0.0;
        let (state, v) = if left { (lim[2], lim[3]) } else { (lim[4], lim[5]) };
        return (state == 1.0).then_some(v);
    }
    let v = m.values();
    (v.len() == 7).then(|| v[5])
}

/// ∫_0^∞ x/(e^x − 1) dx = π²/6、∫_0^∞ x³/(e^x − 1) dx = π⁴/15（プランクの積分）。x = 0 は 0/0 の除ける点（値 1・0）なのに広義の端とみなし、
/// e^x − 1 の桁落ちで揺れる F(R) = ∫_R^1 の R → 0⁺ の極限を「判定できません」にする（桁落ちしない同じ関数 x e^{−x/2} / (2 sinh(x/2)) なら収束と出る）。
/// #259。本線 bc4bcda では値の道で値が出るので、収束のパネルに回らない（テストを足した 2952ee3 の後のどれかの変更で直った。
/// CF0 の `eval::div`（#257）か LM4 の振動の加速の見込みで、特定していない）
#[test]
fn removable_end_with_cancellation_converges() {
    let pi = std::f64::consts::PI;
    for (src, want) in [("@int(x,0,∞) x/(e^x-1)", pi * pi / 6.0), ("@int(x,0,∞) x^3/(e^x-1)", pi.powi(4) / 15.0)] {
        let v = converged_value(src).unwrap_or_else(|| panic!("{src}: 値が出ない（判定できない）"));
        assert!((v - want).abs() < 1e-8, "{src}: {v} ≠ {want}");
    }
}

/// 標本が浅い所で f64 をあふれる発散（有限の標本が 6 個未満）を「判定できない」にしない
/// （x → ∞ と x → 0⁺ はどちらも右の欄。同じ行の厳密値の欄は +∞ を出すが、数値のパネルが「判定できません」だった。#319）。
/// e^{1000/x} は近づく所の標本が初めからあふれるので、遠ざかる向きの標本であふれる前の増え方を見る
#[test]
fn overflowing_divergence_in_one_variable() {
    for src in ["@lim(x,∞) e^(x^2)", "@lim(x,0,1) e^(10/x)", "@lim(x,0,1) e^(1000/x)"] {
        let v = limit(src);
        assert_eq!((v[4], v[5]), (2.0, f64::INFINITY), "{src}: {v:?}");
    }
}

/// ゆっくりしたべきの発散（x^{−1/3} の 0⁺・x^{1/3}・n^{1/3}・n^{0.45}）を「判定できない」にしない（#320）
#[test]
fn slow_power_divergence_in_one_variable() {
    for src in ["@lim(x,0,1) x^(-1/3)", "@lim(x,∞) x^(1/3)", "@lim(n,∞) n^(1/3)", "@lim(n,∞) n^(0.45)"] {
        let v = limit(src);
        assert_eq!((v[4], v[5]), (2.0, f64::INFINITY), "{src}: {v:?}");
    }
}

/// あふれる発散（#319）・ゆっくりしたべきの発散（#320）の判定が、発散しない式を ±∞ と言わない:
/// ゆっくり収束する 1000(1 − n^{−0.001})（添字 4,096 までは ln n とほとんど同じに増える）、定数があふれる x e^{1000}、
/// 極限が f64 の最大の近くの 10^{308}(2 − x)、中身があふれて ∞ になる (e^{1000/x})^{x²}（本当は 1 に近づく）。値の出る式は今のまま
#[test]
fn overflow_and_slow_power_do_not_invent_divergence() {
    for src in ["@lim(n,∞) 1000(1-n^(-0.001))", "@lim(x,0,1) x e^(1000)", "@lim(x,0,1) 10^308 (2-x)", "@lim(x,0,1) (e^(1000/x))^(x^2)"] {
        let v = limit(src);
        assert_ne!(v[4], 2.0, "{src}: ±∞ と言った {v:?}");
    }
    converges_to("@lim(x,0,1) (e^(1/x))^x", std::f64::consts::E, 1e-12);
    converges_to("@lim(x,0,1) sin(x)/x", 1.0, 1e-12);
}
