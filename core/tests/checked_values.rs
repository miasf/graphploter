//! 別の計算（Wolfram・mpmath・手計算）と突き合わせて見つけた誤りの、くり返しを防ぐテスト

#[allow(dead_code)]
#[path = "common/sets.rs"]
mod sets;

use graph_core::equation::{eval_constant, Space};
use graph_core::eval::Params;
use graph_core::exact::{evaluate, Outcome};

fn solve(src: &str) -> String {
    let r = evaluate(src, &Params::new());
    match r.outcome {
        Outcome::Found(_) => r.latex,
        other => format!("{other:?}"),
    }
}

fn kind(row: &str) -> String {
    graph_core::mesh::set_fixed_timing(true);
    graph_core::equation::set_flat_view(true);
    match graph_core::views::look(row, &Params::new(), &Space::standard(), [-5.0, 5.0, -5.0, 5.0, -5.0, 5.0], true, "line=true\n") {
        Ok(l) => {
            let own = if let graph_core::equation::Plot::Scene(s) = &l.plot { s.notes.clone() } else { vec![] };
            let notes: Vec<String> = own.into_iter().chain(l.over.iter().flat_map(|s| s.notes.clone())).collect();
            format!("{} {}", l.kind, notes.join(" "))
        }
        Err(e) => e,
    }
}

fn near(row: &str, want: f64, rel: f64) {
    let got = eval_constant(row).unwrap_or_else(|e| panic!("{row}: {e}"));
    assert!((got - want).abs() <= rel * want.abs(), "{row}: {got}（正しくは {want}）");
}

/// |x| = x は x ≥ 0 でだけ成り立つ。場合分けの 1 つで恒等式になっただけで「すべての実数」としない
#[test]
fn an_equation_true_on_part_of_the_line_gives_that_part() {
    for row in ["abs(x) = x", "abs(x) = -x", "abs(x-1)+abs(x+1) = 2", "sqrt(x^2) = x", "abs(x^2-1) = 1-x^2", "sqrt(x) sqrt(x) = x", "sqrt((x-2)^2) = 2-x", "x abs(x) = x^2"] {
        let got = solve(row);
        println!("{row}  →  {got}");
        assert!(!got.contains("\\mathbb{R}") && !got.contains("Found"), "{row}: {got}");
    }
    assert!(solve("abs(x) = x").contains("x\\ge 0") || solve("abs(x) = x").contains("x\\geq 0"), "{}", solve("abs(x) = x"));
    // 本当にすべての実数の式は、そのまま
    for row in ["abs(x) = sqrt(x^2)", "(x+1)^2 = x^2+2x+1", "abs(-x) = abs(x)"] {
        assert!(solve(row).contains("\\mathbb{R}"), "{row}: {}", solve(row));
    }
}

/// 大きいだけの有限の上限を「∞。上に限りが無い」としない。遠くの高い山も詰める
#[test]
fn large_finite_suprema_stay_finite() {
    near("@sup(x∈(0,100)) e^x", 100f64.exp(), 1e-9);
    near("@inf(x∈ℝ) (x^2-10^40)", -1e40, 1e-12);
    near("@sup(x∈ℝ) e^(-10^6 (x-pi)^2)", 1.0, 1e-9);
    near("@sup(x∈(0,∞)) x^30 e^(-x)", 1.926651586769394e31, 1e-9);
    near("@sup(x∈(0,∞)) x^100 e^(-x)", 3.720075976020836e156, 1e-9);
    // 本当に限りの無いもの
    for row in ["@sup(x∈ℝ) e^x", "@sup(x∈(0,1]) 1/x", "@inf(x∈(0,1)) ln x"] {
        assert!(eval_constant(row).is_err(), "{row}");
    }
}

#[test]
fn images_past_ten_to_the_forty_stay_bounded() {
    let k = kind("⦃e^(x)∣x∈[0,100]⦄");
    assert!(!k.contains('∞') && k.contains("10⁴³"), "{k}");
    near("@supof(⦃e^(x)∣x∈[0,100]⦄)", 100f64.exp(), 1e-9);
    let k = kind("⦃e^(x)∣x∈[0,100]⦄ ⊂[0,10^(50)]");
    assert!(!k.contains("偽"), "{k}");
    let k = kind("⦃y∣y>0, ln y<=100⦄");
    assert!(!k.contains("長さ ∞"), "{k}");
}

/// ∫₀^∞ sin x sin x² dx = 0.4917 は収束する。収束しないと言い切らない。本当に収束しないものは今までどおり
#[test]
fn a_product_of_two_oscillations_is_not_called_divergent() {
    let sure = "積分は収束しません";
    let message = |row: &str| eval_constant(row).map_or_else(|e| e, |v| v.to_string());
    let got = message("@int(x,0,∞) (sin(x) sin(x^2))");
    assert!(!got.contains(sure), "{got}");
    for row in ["@int(x,0,∞) sin(x)", "@int(x,0,∞) (x sin(x))", "@int(x,0,∞) (x sin(x^2))", "@int(x,0,∞) (x^2 sin(x^3))"] {
        assert!(message(row).contains(sure), "{row}: {}", message(row));
    }
}

/// 飛ぶ所が何百もある積分（1 歩で整数を 2 つ以上またぐ標本・上限の 200 を超える分ける点）
#[test]
fn integrals_of_many_steps_count_every_step() {
    let steps = |n: u32| (0..n).map(|k| f64::from(k) * (f64::from(k + 1).sqrt() - f64::from(k).sqrt())).sum::<f64>();
    near("@int(x,0,10) floor(x^2)", steps(100), 1e-10);
    near("@int(x,0,30) floor(x^2)", steps(900), 1e-10);
    near("@int(x,0,100) floor(x^2)", steps(10_000), 1e-9);
    // max・絶対値で包んでも同じ（図の「正の部分」がこの形。0 に触れる点が段差を拾う上限を使い切り、30 まででは 8985.35 になっていた）
    for f in ["max(0, floor(x^2))", "abs(floor(x^2))", "max(floor(x^2), 0) + min(0, floor(x^2))"] {
        near(&format!("@int(x,0,15) ({f})"), steps(225), 1e-10);
        near(&format!("@int(x,0,30) ({f})"), steps(900), 1e-10);
    }
}

/// 場合分けの 1 つで恒等的に成り立つ陰関数は、その範囲を塗る
#[test]
fn implicit_solutions_with_area_are_filled() {
    let area = |row: &str| {
        let s = sets::Sets::new().set("line=true").shape(row);
        println!("{row}: {} 面積 {}", s.kind, s.area);
        s.area
    };
    // 表示範囲は −5 ≤ x, y ≤ 5
    for (row, want) in [("abs(x)+abs(y) = abs(x+y)", 50.0), ("abs(x-1)+abs(x+1) = 2", 20.0), ("abs(x) = x", 50.0), ("abs(x-y) = x-y", 50.0), ("max(x,y) = x", 50.0), ("sign(x) = 1", 50.0)] {
        let got = area(row);
        assert!((got - want).abs() < 0.02 * want, "{row}: {got}（正しくは {want}）");
    }
    // 面積の無い解
    for row in ["abs(x)+abs(y) = 1", "sqrt(x^2+y^2) = 2", "abs(x^2+y^2-4) = 0", "e^(-30abs(x)) = 0", "abs(x)^3 = y"] {
        assert_eq!(area(row), 0.0, "{row}");
    }
}

/// 展開した完全平方も、因数の形と同じ曲線
#[test]
fn expanded_squares_are_drawn_like_their_roots() {
    let length = |row: &str| {
        let p = sets::Sets::new().set("line=true").mesh(row).positions();
        p.windows(6).step_by(3).filter(|w| w.iter().all(|v| v.is_finite())).map(|w| f64::from(w[3] - w[0]).hypot(f64::from(w[4] - w[1]))).sum::<f64>()
    };
    for (a, b) in [("x^2-2x y+y^2 = 0", "x-y = 0"), ("x^4-2x^2 y^2+y^4 = 0", "x^2-y^2 = 0"), ("x^2-4x y+4y^2 = 0", "x-2y = 0"), ("4x^2+9y^2 = 12x y", "2x-3y = 0"), ("cos(x+y) = 1", "sin((x+y)/2) = 0"), ("sin(x y) = 1", "cos(x y/2+pi/4) = 0")] {
        let (got, want) = (length(a), length(b));
        assert!(want > 1.0 && (got - want).abs() < 1e-3 * want, "{a}: {got} と {want}");
    }
}

/// 計算機が重くて、値の範囲を調べる時間が足りないとき: 見つからなかっただけなのに「実数になる点が無い」と言わない
#[test]
fn a_supremum_without_time_is_not_called_empty() {
    // 時間のあるとき。本当に実数の値が無いものだけ「ありません」
    let none = "値が実数になる点がありません";
    assert!(eval_constant("@sup(x∈(0,1)) sqrt(-1-x^2)").unwrap_err().contains(none));
    graph_core::mesh::set_fixed_timing(false);
    graph_core::line_set::set_budget_ms(Some(-1.0));
    near("@sup(x∈(0,∞)) x^100 e^(-x)", 3.720075976020836e156, 1e-9);
    near("@sup(x∈(0,∞)) x^3 e^(-2x)", 27.0 / 8.0 * (-3f64).exp(), 1e-9);
    near("@inf(x∈ℝ) (x^2-4x+1)", -3.0, 1e-9);
    near("@sup(x∈[0,2]) x(2-x)", 1.0, 1e-9);
    let e = eval_constant("@sup(x∈(0,∞)) sqrt(-1-x^2)").unwrap_err();
    assert!(e.contains(none), "区間の計算だけで「無い」と示せるので、時間が無くても断言してよい: {e}");
    graph_core::line_set::set_budget_ms(None);
}

/// 時間が途中で切れたとき（範囲までは決まり、導関数の符号が決まらない）: 標本の間の山を見落としたまま「無い」・0 と言い切らない
#[test]
fn a_supremum_cut_short_halfway_does_not_miss_the_peak() {
    graph_core::mesh::set_fixed_timing(false);
    // 切れる所は計算機の速さで変わるので、いろいろな時間で確かめる
    for ms in [0.02, 0.05, 0.1, 0.2, 0.5, 1.0, 2.0, 5.0, 10.0] {
        graph_core::line_set::set_budget_ms(Some(ms));
        near("@sup(x∈(0,∞)) x^100 e^(-x)", 3.720075976020836e156, 1e-9);
        near("@sup(x∈(0,∞)) x^3 e^(-2x)", 27.0 / 8.0 * (-3f64).exp(), 1e-9);
        near("@inf(x∈ℝ) (-x^80 e^(-x^2))", -(40f64.ln() * 40.0 - 40.0).exp(), 1e-9);
    }
    graph_core::line_set::set_budget_ms(None);
    // 時間があっても、原点から遠い山（標本の間）を見落として 0 と言わない
    near("@sup(x∈ℝ) (x-300)^20 e^(-(x-300)^2)", 1e10 * (-10f64).exp(), 1e-9);
}
