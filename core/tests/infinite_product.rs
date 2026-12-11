//! ∞ までの Π（数値と厳密値）と、座標の入る Σ の打ち切り（計画 `docs/plan-exact-areas.md` の LM5 の完了の条件）

use graph_core::eval::Params;
use graph_core::exact::{evaluate, Outcome};
use graph_core::expand;

fn exact(src: &str) -> (Outcome, String) {
    let params = Params::new();
    let _d = expand::install(expand::Defs::parse("", &params));
    let r = evaluate(src, &params);
    (r.outcome, r.latex)
}

fn latex(src: &str) -> String {
    match exact(src) {
        (Outcome::Found(_), l) => l,
        (other, _) => panic!("{src}: {other:?}"),
    }
}

fn value(src: &str) -> Result<f64, String> {
    let _d = expand::install(expand::Defs::parse("", &Params::new()));
    graph_core::equation::eval_constant(src)
}

#[test]
fn wallis_product() {
    // 数値: π/2 と 10⁻¹⁰ 以内（項 − 1 = 1/(4k² − 1) を厳密値の道で作り、ln(1 + h) で足す）
    let v = value("@prod(k,1,∞) (4k^2/(4k^2-1))").unwrap();
    assert!((v - std::f64::consts::FRAC_PI_2).abs() < 1e-10, "{v}");
    // 厳密値
    assert_eq!(latex("@prod(k,1,∞) (4k^2/(4k^2-1))"), r"\frac{\pi}{2}");
    assert_eq!(latex("@prod(k,1,∞) ((2k)^2/((2k-1)(2k+1)))"), r"\frac{\pi}{2}");
}

#[test]
fn telescoping_products() {
    for src in ["@prod(k,1,∞) (1-1/(k+1)^2)", "@prod(k,2,∞) (1-1/k^2)"] {
        let v = value(src).unwrap();
        assert!((v - 0.5).abs() < 1e-10, "{src}: {v}");
        assert_eq!(latex(src), r"\frac{1}{2}", "{src}");
    }
    let v = value("@prod(k,2,∞) ((k^3-1)/(k^3+1))").unwrap();
    assert!((v - 2.0 / 3.0).abs() < 1e-10, "{v}");
    // ガンマの値の表に無い引数でも、差が整数の組は有理数に: Π_{k≥1} (k + 1/3)(k + 5/3)/((k + 2/3)(k + 4/3)) = Γ(5/3)Γ(7/3)/(Γ(4/3)Γ(8/3))
    // = (2/3)·Γ(2/3)·(4/3)(1/3)Γ(1/3) / ((1/3)Γ(1/3)·(5/3)(2/3)Γ(2/3)) = 4/5
    assert_eq!(latex("@prod(k,1,∞) ((k+1/3)(k+5/3)/((k+2/3)(k+4/3)))"), r"\frac{4}{5}");
    // 既約な 2 次の因数も、ずらすと重なれば消える: (k³ − 1)/(k³ + 1) の k² + k + 1 と k² − k + 1 = (k − 1)² + (k − 1) + 1
    assert_eq!(latex("@prod(k,2,∞) ((k^3-1)/(k^3+1))"), r"\frac{2}{3}");
    // 相補の公式 Γ(x)Γ(1 − x) = π/sin πx: Π(1 − 1/(9k²)) = sin(π/3)/(π/3)
    assert_eq!(latex("@prod(k,1,∞) (1-1/(9k^2))"), r"\frac{3\sqrt{3}}{2\pi}");
    // 消えない 2 次の因数（Π(1 + 1/k²) = sinh π / π）はまだ出さない（数値は出る）
    assert!(matches!(exact("@prod(k,1,∞) (1+1/k^2)").0, Outcome::NotFound(_)));
    let v = value("@prod(k,1,∞) (1+1/k^2)").unwrap();
    assert!((v - std::f64::consts::PI.sinh() / std::f64::consts::PI).abs() < 1e-12, "{v}");
}

#[test]
fn divergent_products() {
    // 項が 1 + 1/k: 対数の和が発散する
    let e = value("@prod(k,1,∞) (1+1/k)").unwrap_err();
    assert!(e.contains("発散"), "{e}");
    assert!(matches!(exact("@prod(k,1,∞) (1+1/k)").0, Outcome::NotExist(_)));
    // 項が 1 に近づかない
    let e = value("@prod(k,1,∞) (1/2)").unwrap_err();
    assert!(e.contains("1 に近づかない"), "{e}");
    assert!(matches!(exact("@prod(k,1,∞) ((k+1)/(2k))").0, Outcome::NotExist(_)));
    // 0 に発散する（1 − 1/k、k ≥ 2）: 値は 0
    assert_eq!(value("@prod(k,2,∞) (1-1/k)").unwrap(), 0.0);
    assert!(matches!(exact("@prod(k,2,∞) (1-1/k)").0, Outcome::NotExist(_)));
    // 項が 0 になる k がある: 0
    assert_eq!(value("@prod(k,1,∞) (1-1/k^2)").unwrap(), 0.0);
    assert_eq!(latex("@prod(k,1,∞) (1-1/k^2)"), "0");
}

#[test]
fn signs_and_other_terms() {
    // k = 0 の項だけが負（−3）: Π_{k≥0} (k − 1/2)(k + 3/2)/(k + 1/2)² = Γ(1/2)²/(Γ(−1/2)Γ(3/2)) = π/(−2√π · √π/2) = −1
    let v = value("@prod(k,0,∞) ((k-1/2)(k+3/2)/(k+1/2)^2)").unwrap();
    assert!((v + 1.0).abs() < 1e-10, "{v}");
    assert_eq!(latex("@prod(k,0,∞) ((k-1/2)(k+3/2)/(k+1/2)^2)"), "-1");
    // 有理関数でない項（数値だけ）: Π (1 + 1/2^k) は 1 + h の形（k ≥ 1024 で 2^k があふれる前に積は決まる）
    let v = value("@prod(k,1,∞) (1+1/2^k)").unwrap();
    assert!((v - 2.384231029031371).abs() < 1e-12, "{v}");
    // 項 − 1 の式が作れない cos(1/k): 部分和の外挿（和公式の ∫ は大きな x で項が 1 に丸まって定まらない）
    let v = value("@prod(k,1,∞) cos(1/k)").unwrap();
    assert!((v - 0.388536153335).abs() < 1e-10, "{v}");
    // 有限の Π は今までどおり
    assert_eq!(value("@prod(k,1,5) k").unwrap(), 120.0);
}

/// Σ xᵏ/k! を x ∈ [−20, 20] で描く: e^x と相対 10⁻⁹ 以内（x ≥ 0）。x < 0 は交代級数の打ち消し合いで、f64 の和は
/// 10⁻¹⁶·e^{|x|} ほどの誤差を持つので（x = −20 で e^x = 2·10⁻⁹ に 5·10⁻⁸）、表示範囲の大きさ e²⁰ に対して 10⁻⁹ 以内を確かめる
#[test]
fn exponential_series_on_wide_view() {
    graph_core::mesh::set_fixed_timing(true);
    let params = Params::new();
    let _d = expand::install(expand::Defs::parse("", &params));
    expand::set_view_x(-20.0, 20.0);
    expand::set_view_box([-20.0, 20.0, -20.0, 20.0, -20.0, 20.0]);
    let e = graph_core::parser::parse("@sum(k,0,∞) x^k/k!").unwrap();
    let s = expand::expand(&e, &params).unwrap();
    let prog = graph_core::eval::Program::compile_with(&s, &["x"], &params).unwrap();
    let xs: Vec<f64> = (0..=400).map(|i| -20.0 + 0.1 * i as f64).collect();
    let mut out = vec![num_complex::Complex64::new(0.0, 0.0); xs.len()];
    prog.eval_batch(&[&xs], &mut out);
    let scale = 20f64.exp();
    for (x, v) in xs.iter().zip(&out) {
        let want = x.exp();
        let err = (v.re - want).abs();
        if *x >= 0.0 {
            assert!(err <= 1e-9 * want, "x = {x}: {} と {want}", v.re);
        }
        assert!(err <= 1e-9 * scale, "x = {x}: {} と {want}", v.re);
    }
    let notes = expand::notes().join(" ");
    assert!(notes.contains("までの和") && notes.contains("表示範囲の外では、まだ収束していないかもしれません"), "{notes}");
    expand::set_view_box([-10.0, 10.0, -10.0, 10.0, -10.0, 10.0]);
}
