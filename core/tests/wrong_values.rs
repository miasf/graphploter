//! 誤った確定の値を出さない（文書 33 の「誤った値の直し 1」）。正しい答えは手計算
//!
//! 直す前は、厳密値の道が振動する数列に「推定 1」を、遠い山の積分に「推定 0」を出し、確率の裾が「0（正確）」になっていた

#[path = "common/view.rs"]
mod view;

use graph_core::equation::eval_constant;
use graph_core::eval::Params;
use graph_core::exact::{self, Outcome, Report};
use graph_core::expand::{install, Defs};
use std::f64::consts::{E, PI};
use view::Sheet;

fn exact(src: &str) -> Report {
    let p = Params::new();
    let _d = install(Defs::parse("", &p));
    exact::evaluate(src, &p)
}

fn value(src: &str) -> Result<f64, String> {
    let _d = install(Defs::parse("", &Params::new()));
    graph_core::mesh::set_fixed_timing(true);
    eval_constant(src)
}

/// 厳密値の道が、値も桁も出さない
#[track_caller]
fn silent(src: &str) {
    let r = exact(src);
    assert!(!matches!(r.outcome, Outcome::Guess(_) | Outcome::Found(_)) && r.digits.is_none(), "{src}: {:?} {:?}", r.outcome, r.digits);
}

/// 厳密値の道が、正しい値を出す（見つかった・推定のどちらでも）
#[track_caller]
fn finds(src: &str, want: f64) {
    let r = exact(src);
    let v = r.approx.unwrap_or_else(|| panic!("{src}: {:?}", r.outcome)).0;
    assert!(matches!(r.outcome, Outcome::Guess(_) | Outcome::Found(_)), "{src}: {:?}", r.outcome);
    assert!((v - want).abs() <= 1e-12 * want.abs().max(1e-3), "{src}: {v}（答えは {want}）");
}

/// 近似の値が正しい
#[track_caller]
fn near(src: &str, want: f64, tol: f64) {
    let v = value(src).unwrap_or_else(|e| panic!("{src}: {e}"));
    assert!((v - want).abs() <= tol * want.abs(), "{src}: {v}（答えは {want}）");
}

// ---- 1. 振動する数列・関数 ----

#[test]
fn oscillating_limits_have_no_guess() {
    for body in [
        "(-1)^n", "(1+(-1)^n)/2", "(3+(-1)^n*n)/n", "(-1)^(n(n+1)/2)", "2^((-1)^n)", "e^((-1)^n)", "cos(n π/4)", "cos(π n^2)", "cos(π n^2/2)",
        "cos(2π n/3)", "(1+(-1)^n/n)^n", "(2+(-1)^n/n)^n/2^n", "(-1)^n*n/(n+1)", "sqrt(1+(-1)^n+1/n)", "sin(n π/2+1/n)",
        "(sqrt(n)+(-1)^n*sqrt(n))/sqrt(n+1)",
        // 名前・周期・ずれを変えたもの
        "5-2(-1)^n", "sin(n π/6)^2", "cos(2π n/3)+1/n^2", "cos(2π (n+1)/3)", "(-1)^n/10^9+1/n",
    ] {
        silent(&format!("@lim(n,∞) {body}"));
    }
    silent("@lim(m,∞) (-1)^m (1+1/m)");
}

#[test]
fn limits_periodic_in_the_logarithm_have_no_digits() {
    for src in [
        "@lim(x,∞) sin(2π ln(x)/ln(2))", "@lim(x,0,1) cos(2π ln(x)/ln(2))", "@lim(t,∞) cos(4π ln(t)/ln(2))", "@lim(x,0,1) (3+sin(2π ln(x)/ln(2)))",
    ] {
        silent(src);
    }
}

/// 振れても収束する数列は、今までどおり値を出す
#[test]
fn convergent_sequences_keep_their_guess() {
    finds("@lim(n,∞) (2+(-1)^n)^(1/n)", 1.0);
    finds("@lim(n,∞) e^((-1)^n/n)", 1.0);
    finds("@lim(n,∞) n sin(2π sqrt(n^2+1))", PI);
    finds("@lim(n,∞) (1+1/n)^n", E);
    finds("@lim(n,∞) (3-(-1)^n)^(1/n)", 1.0);
}

// ---- 2. 山の見落とし ----

#[test]
fn far_peaks_are_not_zero() {
    let root = PI.sqrt();
    for (src, want) in [
        ("@int(x,-∞,∞) 1/(2 sqrt(2π)) e^(-(x-50)^2/8)", 1.0),
        ("@int(x,-∞,∞) 1/(6 sqrt(2π)) e^(-(x-170)^2/72)", 1.0),
        ("@int(x,-∞,∞) 1/sqrt(2π) e^(-(x-40)^2/2)", 1.0),
        ("@int(x,-∞,∞) e^(-(x-20)^2)", root),
        ("@int(x,-∞,∞) e^(-100(x-5)^2)", root / 10.0),
        ("@int(x,-∞,∞) e^(-(x-100)^2)", root),
        ("@int(t,-∞,∞) e^(-(t+1000)^2)", root),
        ("@int(x,-∞,∞) (x-100)^2 e^(-(x-100)^2/2)", (2.0 * PI).sqrt()),
        ("@int(x,-∞,∞) e^(-10^6 (x-3)^2)", root / 1000.0),
        // ∫ x e^{−(x−3)²} = 3√π、∫ e^{−x²+2x} = e√π
        ("@int(x,-∞,∞) x e^(-(x-3)^2)", 3.0 * root),
        ("@int(x,-∞,∞) e^(-x^2+2x)", E * root),
    ] {
        finds(src, want);
        near(src, want, 1e-9);
    }
}

/// 初等的な形の無いものは、近似の値だけが正しく出る
#[test]
fn narrow_peaks_in_an_interval() {
    let root = PI.sqrt();
    for (src, want) in [
        ("@int(x,0,∞) e^(-(x-200)^2)", root),
        ("@int(x,0,10) e^(-10^6 (x-π)^2)", root / 1e3),
        ("@int(x,-10,10) e^(-10^6 (x-1/7)^2)", root / 1e3),
        ("@int(x,0,100) e^(-10^8 (x-π)^2)", root / 1e4),
        ("@int(x,0,1000) e^(-(x-333.3)^2)", root),
        ("@int(x,0,1) e^(-(x-0.3)^2/(2*10^(-7)))/0.001", (2.0 * PI * 1e-7).sqrt() / 0.001),
        ("@int(s,0,50) 2^(-(s-31)^2)", (PI / 2f64.ln()).sqrt()),
    ] {
        silent(src);
        near(src, want, 1e-8);
    }
    // 山が遠い和は、上り坂の間は待つ。Σ e^{−n²}（n は整数の全部）= 1.77263720482665…
    let r = exact("@sum(n,1,∞) e^(-(n-1000)^2)");
    assert!(r.digits.is_some_and(|d| d.starts_with("1.7726372048266521530")));
}

/// 肩が 2 次式でない遠い山は、0 と言わない
#[test]
fn an_unseen_peak_gives_no_value() {
    let v = value("@int(x,-∞,∞) e^(-(x-3000)^4)");
    assert!(v.is_err() || (v.clone().unwrap() - 1.8128049541109541).abs() < 1e-6, "{v:?}");
    silent("@int(x,-∞,∞) e^(-(x-3000)^4)");
}

/// 本当に 0 の積分は、今までどおり 0
#[test]
fn true_zeros_stay_zero() {
    for src in ["@int(x,0,∞) ln(x)/(1+x^2)", "@int(x,-∞,∞) sin(x)/(1+x^2)", "@int(x,-∞,∞) x e^(-x^2)", "@int(x,-1,1) x^3 cos(x)"] {
        finds(src, 0.0);
    }
}

// ---- 3. 確率の裾 ----

#[track_caller]
fn probability(law: &str, src: &str, want: f64) {
    let s = Sheet::new(&[law, src]);
    assert!(s.kind(1).contains("正確"), "{law} {src}: {}", s.kind(1));
    let p = Params::new();
    let _d = install(Defs::parse(&format!("{law}\n{src}"), &p));
    let v = eval_constant(src).unwrap_or_else(|e| panic!("{src}: {e}"));
    assert!((v - want).abs() <= 1e-6 * want, "{law} {src}: {v:e}（答えは {want:e}）");
}

#[test]
fn upper_tails_keep_their_digits() {
    let normal = "X∼N(0,1)";
    probability(normal, "@prob(@cases(1,X>9;0),@cases(1,X>8;0))", 1.814_170_6e-4);
    probability(normal, "@prob(@cases(1,X>8.2;0),@cases(1,X>8;0))", 0.193_207_33);
    probability(normal, "@prob(@cases(1,X>8;0))", 6.220_960_574e-16);
    probability(normal, "@prob(@cases(1,8<X<9;0))", 6.219_831_986e-16);
    probability(normal, "@prob(@cases(1, abs(X)>9;0))", 2.257_176_812e-19);
    probability(normal, "@prob(@cases(1,X<-8;0))", 6.220_960_574e-16);
    // 平均と分散を変えたもの: (30 − 10)/2 = 10
    probability("Y∼N(10,4)", "@prob(@cases(1,Y>=30;0))", 7.619_853_024e-24);
    probability("X∼ {Exp} (1)", "@prob(@cases(1,X>40;0))", (-40f64).exp());
    probability("X∼ {Exp} (2)", "@prob(@cases(1,20<X<21;0))", (-40f64).exp() - (-42f64).exp());
    probability("X∼ {Poisson} (1)", "@prob(@cases(1,X>20;0))", 7.542_625_08e-21);
    // P(X ≥ 100) = 0.1¹⁰⁰、P(X ≥ 99) = 100·0.1⁹⁹·0.9 + 0.1¹⁰⁰
    probability("X∼ {Bin} (100,0.1)", "@prob(@cases(1,X>60;0))", 1.591_250_997e-35);
    probability("X∼ {Bin} (100,0.1)", "@prob(@cases(1,X>=99;0))", 901e-100);
    // Gamma(3, 2): e^{−50}(1 + 50 + 1250)、Beta(2, 3) の上の端: 4(1 − v)³ − 3(1 − v)⁴
    probability("X∼ {Gamma} (3,2)", "@prob(@cases(1,X>100;0))", (-50f64).exp() * 1301.0);
    probability("X∼ {Beta} (2,3)", "@prob(@cases(1,X>0.9999;0))", 4e-12 - 3e-16);
    // とても狭い範囲: φ(1) · 10⁻¹²
    let (a, b) = (1.0, 1.0 + 1e-10);
    probability(normal, "@prob(@cases(1,1<X<1+10^(-10);0))", 0.241_970_724_519_143_37 * (b - a));
}

/// 端のそばの確率（全部・空・段の上）
#[test]
fn whole_and_empty_events() {
    for (law, src, want) in [
        ("X∼ {Poisson} (2)", "@prob(@cases(1,X>=0;0))", 1.0),
        ("X∼ {Poisson} (2)", "@prob(@cases(1,X>0;0))", 1.0 - (-2f64).exp()),
        ("X∼ {Bin} (3,0.5)", "@prob(@cases(1,X>=0;0))", 1.0),
        ("X∼ {Bin} (3,0.5)", "@prob(@cases(1,X>1;0))", 0.5),
        ("X∼U(0,1)", "@prob(@cases(1,X>-1;0))", 1.0),
        ("X∼N(0,1)", "@prob(@cases(1, abs(X)>-1;0))", 1.0),
        ("X∼U(0,4)", "@prob(@cases(1,3<X<3.5;0))", 0.125),
    ] {
        probability(law, src, want);
    }
    let p = Params::new();
    for (law, src) in [("X∼ {Bin} (3,0.5)", "@prob(@cases(1,X>3;0))"), ("X∼U(0,1)", "@prob(@cases(1,X>2;0))")] {
        let _d = install(Defs::parse(&format!("{law}\n{src}"), &p));
        assert_eq!(eval_constant(src), Ok(0.0), "{law} {src}");
    }
}

// ---- 4. 穴・段差・極のある式の上限 ----

/// (上限か下限の文, 最大か最小の文) が、集合の行の説明に出る
#[track_caller]
fn extent(src: &str, parts: &[&str]) {
    let kind = Sheet::new(&[src]).kind(0);
    for p in parts {
        assert!(kind.contains(p), "{src}: {kind}（「{p}」が無い）");
    }
}

#[test]
fn suprema_at_holes_and_steps_are_not_attained() {
    extent("@maxof(⦃x-floor(x)∣0<=x<=3⦄)", &["sup S = 1 ", "max S は無い"]);
    extent("@maxof(⦃2x-floor(2x)∣0<=x<=1⦄)", &["sup S = 1 ", "max S は無い"]);
    extent("@maxof(⦃floor(x)∣0<=x<3⦄)", &["sup S = 2 ", "max S = 2"]);
    extent("@minof(⦃ceil(x)∣0<x<=2⦄)", &["inf S = 1 ", "min S = 1"]);
    extent("@maxof(⦃(x^2-1)/(x-1)∣0<=x<=1⦄)", &["sup S = 2 ", "max S は無い"]);
    extent("@maxof(⦃(x^2-1)/(x-1)∣0<=x<1⦄)", &["sup S = 2 ", "max S は無い"]);
    extent("@maxof(⦃sin(x)/x∣x>0⦄)", &["sup S = 1 ", "max S は無い"]);
    extent("@maxof(⦃sin(x)/x∣x≠0⦄)", &["sup S = 1 ", "max S は無い"]);
    extent("@maxof(⦃sin(x)/x∣0<x<1⦄)", &["sup S = 1 ", "max S は無い"]);
    extent("@supof(⦃tan(x)∣0<=x<π/2⦄)", &["上に有界でない"]);
    // 名前・向き・段の上の点を変えたもの: ⌊t⌋ − t の下限 −1、⌊x²⌋ は x = 2 で 4、1/x は正の側で 0 に近づく
    extent("@minof(⦃floor(t)-t∣0<=t<=5⦄)", &["inf S = −1 ", "min S は無い"]);
    extent("@maxof(⦃floor(x^2)∣0<=x<=2⦄)", &["sup S = 4 ", "max S = 4"]);
    extent("@maxof(⦃floor(x^2)∣0<=x<2⦄)", &["sup S = 3 ", "max S = 3"]);
    extent("@minof(⦃1/x∣x>0⦄)", &["inf S = 0 ", "min S は無い"]);
    extent("@supof(⦃1/(x-1)∣0<=x<=2⦄)", &["上に有界でない"]);
    // √3 での ⌊x²⌋ は、f64 では 2 とも 3 とも出る: 決めない
    extent("@maxof(⦃floor(x^2)∣0<=x<=sqrt(3)⦄)", &["決められません"]);
    // 穴のある式でも、ほかの所で取る最大: (x² − 1)/(x − 1) = x + 1 の x = 3
    extent("@maxof(⦃(x^2-1)/(x-1)∣0<=x<=3⦄)", &["sup S = 4 ", "max S = 4"]);
    // x + 1/x は x = 1 で最小 2
    extent("@minof(⦃x+1/x∣x>0⦄)", &["inf S = 2 ", "min S = 2"]);
    // 条件を下付きにした形も同じ
    assert!(value("@max(x; 0<=x<=3) (x-floor(x))").unwrap_err().contains("sup S = 1 "));
    assert_eq!(value("@max(x; 0<=x<3) floor(x)"), Ok(2.0));
    assert!(value("@sup(x; 0<=x<π/2) tan(x)").unwrap_err().contains("有界でありません"));
}

// ---- 5. 固有値 ----

fn eigen(m: &str) -> String {
    Sheet::new(&[&format!("A= {m}"), "@eig A"]).kind(1)
}

#[test]
fn diagonalizable_matrices_are_not_called_defective() {
    for m in [
        "⟦1,1;1,1.0000001⟧", "⟦1,10^(-6);10^(-6),1⟧", "⟦1,0;0,1.00000001⟧", "⟦2,10^(-7);10^(-7),2⟧", "⟦1,0,0;0,1.000000001,0;0,0,1⟧",
        "⟦1,1;0,1.0000001⟧", "⟦2,0;0,2⟧", "⟦1,10^(-6);4*10^(-6),1⟧",
    ] {
        let kind = eigen(m);
        assert!(!kind.contains("対角化できない") && !kind.contains("= {0}"), "{m}: {kind}");
    }
    let kind = eigen("⟦1,0;0,1.00000001⟧");
    assert!(kind.contains("λ = 1: E(1) = span{(1, 0)}") && kind.contains("λ = 1.00000001: E(1.00000001) = span{(0, 1)}"), "{kind}");
}

#[test]
fn defective_matrices_are_still_found() {
    for m in ["⟦2,1;0,2⟧", "⟦1/3,1;0,1/3⟧", "⟦3,1;-1,1⟧", "⟦0.5,2;0,0.5⟧", "⟦1,1,0;0,1,1;0,0,1⟧", "⟦2,1,0;0,2,0;0,0,2⟧"] {
        let kind = eigen(m);
        assert!(kind.contains("対角化できない"), "{m}: {kind}");
    }
}

// ---- 6. 正しい厳密値を捨てない ----

#[track_caller]
fn found(src: &str, latex: &str) {
    let r = exact(src);
    assert!(matches!(r.outcome, Outcome::Found(_)), "{src}: {:?}", r.outcome);
    assert_eq!(r.latex, latex, "{src}");
}

#[test]
fn cancelling_sums_and_matrices_are_found() {
    found("@sum(k,0,60) (-1)^k nCr(60,k)", "0");
    // Σ(−1)ᵏ C(n, k) (x − k)ⁿ = n!
    found("@sum(k,0,40) (-1)^k nCr(40,k) (50-k)^40", "815915283247897734345611269596115894272000000000");
    found("@sum(j,0,30) (-1)^j nCr(30,j) (7-j)^30", "265252859812191058636308480000000");
    found("@sum(k,0,70) (-1)^k nCr(70,k)", "0");
    found("@inv(⟦1,1;1,1+10^(-12)⟧)", r"\begin{pmatrix}1000000000001 & -1000000000000\\-1000000000000 & 1000000000000\end{pmatrix}");
    found("@rank(⟦1,1;1,1.0000000000000002⟧)", "2");
    found("@rank(⟦1,2;3,6.0000000000000001⟧)", "1"); // 字句は f64 で 6
    found("@sum(n,0,∞) 1000^n/n! e^(-1000)", "1");
    found("@int(x,0,∞) x^100 e^(-x)/100!", "1");
    found("@int(t,0,∞) t^60 e^(-t)/60!", "1");
}

// ---- 7. 桁落ち・整数だけの標本 ----

/// 近似の極限が、正しい値か「判定できない」
#[track_caller]
fn right_or_silent(src: &str, want: Option<f64>) {
    match (value(src), want) {
        (Ok(v), Some(w)) => assert!((v - w).abs() <= 1e-6 * w.abs(), "{src}: {v}（答えは {w}）"),
        (Ok(v), None) => panic!("{src}: {v}（極限は無い）"),
        (Err(_), _) => {}
    }
}

#[test]
fn cancellation_does_not_make_a_limit() {
    for (src, want) in [
        ("@lim(x,0) (sin(x)-x+x^3/6)/x^5", 1.0 / 120.0),
        ("@lim(x,0) (1/sin(x)^2-1/x^2)", 1.0 / 3.0),
        ("@lim(x,0) (1/x^2-1/(x tan(x)))", 1.0 / 3.0),
        ("@lim(x,0) (1/x-1/(e^x-1))", 0.5),
        ("@lim(x,0) (sin(tan(x))-tan(sin(x)))/x^7", -1.0 / 30.0),
        ("@lim(x,∞) x^3 (sin(1/x)-1/x)", -1.0 / 6.0),
        // 係数・位置を変えたもの: 2/x − 2/(eˣ − 1) → 1、(1 − cos t)/t² → 1/2
        ("@lim(x,0) (2/x-2/(e^x-1))", 1.0),
        ("@lim(t,0) (t-sin(t))/t^3", 1.0 / 6.0),
        ("@lim(x,1) (1/(x-1)-1/ln(x))", -0.5),
    ] {
        right_or_silent(src, Some(want));
    }
}

#[test]
fn integer_samples_do_not_hide_oscillation() {
    for src in [
        "@lim(x,∞) sin(π x)", "@lim(x,∞) cos(2π x)", "@lim(x,∞) (x+x sin(π x))/x", "@lim(x,∞) (x-floor(x))", "@lim(x,-∞) cos(2π x)",
        "@lim(t,∞) (2t-floor(2t))", "@lim(n,∞) abs(sin(n π/2))^(1/n)", "@lim(n,∞) abs(cos(n π/2))^(1/n)", "@lim(n,∞) sin(n π/2)",
    ] {
        right_or_silent(src, None);
    }
}

/// 山の遠くだけの積分は、0 に近い値のまま（山の場所が式から分かるので、見落としではない）
#[test]
fn the_far_side_of_a_known_peak_is_zero() {
    for src in ["@int(t,0,1) e^(-(t-5)^2/0.01)", "@int(t,6.5,10) e^(-(t-5)^2/0.01)", "@int(t,0,10) e^(-(t+1)^2/0.0001)"] {
        assert!(value(src).unwrap_or_else(|e| panic!("{src}: {e}")).abs() < 1e-90, "{src}");
    }
    // 山の半分: √(π/100)/2
    near("@int(t,0,10) e^(-(t-10)^2/0.01)", PI.sqrt() / 20.0, 1e-9);
}

/// 本当に大きくなる・0 に落ち着く極限は変わらない
#[test]
fn true_limits_are_unchanged() {
    for (src, want) in [("@lim(x,∞) x^10 e^(-x)", 0.0), ("@lim(x,∞) floor(100/x)", 0.0), ("@lim(x,∞) sin(x)/x", 0.0), ("@lim(x,∞) (1+e^(-x))", 1.0), ("@lim(x,0) sin(x)/x", 1.0)] {
        let v = value(src).unwrap_or_else(|e| panic!("{src}: {e}"));
        assert!((v - want).abs() < 1e-9, "{src}: {v}");
    }
    let up = Sheet::new(&["@lim(x,0,1) (1+1/(10^6 x))"]).mesh(0).limit_values();
    assert_eq!((up[4], up[5]), (2.0, f64::INFINITY), "{up:?}");
}

/// 番号が整数なので、sin πn はちょうど 0
#[test]
fn integer_multiples_of_pi() {
    assert_eq!(value("@lim(n,∞) sin(n π)"), Ok(0.0));
    assert_eq!(value("@sum(n,1,∞) sin(π n)"), Ok(0.0));
    assert_eq!(value("@lim(n,∞) n sin(2π n)"), Ok(0.0));
    near("@lim(n,∞) cos(2π n)", 1.0, 1e-15);
    near("@lim(n,∞) (tan(π n)+3)", 3.0, 1e-15);
    // Σ sin(nπ/2)/n = π/4、Σ cos(nπ/3)/n² = π²/36
    near("@sum(n,1,∞) cos(π n)/n^2", -PI * PI / 12.0, 1e-9);
}

// ---- 8. ∞ − ∞ の積分 ----

#[test]
fn opposite_infinities_are_not_plus_infinity() {
    for body in ["x", "x/(1+x^2)", "x/sqrt(x^4+1)", "-x^3", "(e^x-e^(-x))"] {
        let v = Sheet::new(&[&format!("@int(x,-∞,∞) {body}")]).mesh(0).limit_values();
        assert!(v[7].is_nan() && v[4] != 2.0, "{body}: {v:?}");
    }
    for (body, want) in [("e^x", f64::INFINITY), ("(x+x^2)", f64::INFINITY), ("(-x^2)", f64::NEG_INFINITY), ("e^(-x)", f64::INFINITY)] {
        let v = Sheet::new(&[&format!("@int(x,-∞,∞) {body}")]).mesh(0).limit_values();
        assert_eq!(v[7], want, "{body}: {v:?}");
    }
}

// ---- 10. 整数の境目 ----

#[test]
fn steps_at_integers() {
    found("floor(0.3/0.1)", "3");
    found("floor(log(1000))", "3");
    found("mod(9007199254740993,2)", "1");
    found("floor(-2.5)", "-3");
    found("ceil(-2.5)", "-2");
    found("ceil(0.7/0.1)", "7");
    found("floor(sqrt(2)*100)", "141");
    found("floor(sqrt(2)^2)", "2");
    found("floor(-π)", "-4");
    found("sign(sqrt(2)-3/2)", "-1");
    found("sign(sqrt(8)-2sqrt(2))", "0");
    found("mod(10000000000000000000001,10)", "1");
    // 近似の値の行も同じ整数
    let shown = |src: &str| Sheet::new(&[src]).mesh(0).values()[5];
    assert_eq!(shown("floor(0.3/0.1)"), 3.0);
    assert_eq!(shown("floor(log(1000))"), 3.0);
    assert_eq!(shown("floor(-2.5)"), -3.0);
    assert_eq!(shown("floor(2.7)"), 2.0);
}

// ---- 11. 桁の残らない数 ----

#[test]
fn chaotic_terms_are_refused() {
    let term = |rule: &str, a1: f64, k: usize| {
        let mut p = Params::new();
        p.insert("a1".into(), num_complex::Complex64::new(a1, 0.0));
        let _d = install(Defs::parse(rule, &p));
        graph_core::equation::eval_constant_with(&format!("a_({k})"), &p).map(|v| v.0)
    };
    let e = term("a_(n+1)=4a_(n)(1-a_(n))", 0.1, 100).unwrap_err();
    assert!(e.contains("丸め"), "{e}");
    assert!(term("a_(n+1)=3.9a_(n)(1-a_(n))", 0.3, 200).is_err());
    // 早い項・収束する列・倍々の列・整数の規則は、今までどおり
    let x2: f64 = 4.0 * 0.1 * 0.9;
    assert!((term("a_(n+1)=4a_(n)(1-a_(n))", 0.1, 3).unwrap() - 4.0 * x2 * (1.0 - x2)).abs() < 1e-14);
    assert!((term("a_(n+1)=(a_(n)+2/a_(n))/2", 1.5, 100).unwrap() - 2f64.sqrt()).abs() < 1e-15);
    assert_eq!(term("a_(n+1)=2a_(n)", 0.5, 101), Ok(2f64.powi(99)));
    assert!((term("a_(n+1)=2.5a_(n)(1-a_(n))", 0.1, 500).unwrap() - 0.6).abs() < 1e-12);
}

#[test]
fn cancelling_series_are_refused() {
    // 閉じた形の無いものは、今も断る
    for src in ["@sum(n,0,∞) (-25)^n/(n! sqrt(n+1))", "@sum(n,0,∞) (-20)^n/(n!)^1.1"] {
        assert!(value(src).is_err(), "{src}: {:?}", value(src));
    }
    // 閉じた形のあるものは、前は断っていた。今は厳密値（cos 30・e⁻²⁰・e⁻²⁵）から値を出す（検算 q11。`expand/vanishing_terms.rs` の closed）
    near("@sum(n,0,∞) (-1)^n 30^(2n)/(2n)!", 0.15425144988758405, 1e-14);
    near("@sum(n,0,∞) (-20)^n/n!", 2.0611536224385579e-9, 1e-14);
    near("@sum(k,0,∞) (-25)^k/k!", 1.3887943864964021e-11, 1e-14);
    near("@sum(n,0,∞) (-3)^n/n!", (-3f64).exp(), 1e-12);
    near("@sum(n,0,∞) 20^n/n!", 20f64.exp(), 1e-12);
    // 厳密値の道の桁は残る（cos 30）
    let r = exact("@sum(n,0,∞) (-1)^n 30^(2n)/(2n)!");
    assert!(r.digits.unwrap().starts_with("0.154251449887584050718"));
}

#[test]
fn endless_means_have_no_estimate() {
    for (law, src) in [("X∼U(0,1)", "@mean(1/X)"), ("X∼N(0,1)", "@mean(1/X)"), ("X∼N(0,1)", "@mean(e^(X^2))"), ("Y∼N(2,1)", "@mean(1/(Y-1))"), ("X∼ {Exp} (1)", "@mean(e^(2X))"), ("X∼U(0,1)", "@var(1/sqrt(X))")] {
        let kind = Sheet::new(&[law, src]).kind(1);
        assert!(kind.contains("有限になりません") && !kind.contains('±'), "{law} {src}: {kind}");
        // ほかの式の中では、値にしない
        let e = Sheet::new(&[law, &format!("y=x+{src}")]).error(1);
        assert!(e.contains("有限になりません"), "{law} {src}: {e}");
    }
    // 有限なものは値を出す（文書 36 の RG1 からは、標本でなく密度の積分）: 3・√e・ln 2・4/3・(1 − e⁻²)/2
    for (law, src, want) in [
        ("X∼N(0,1)", "@mean(X^4)", 3.0),
        ("X∼N(0,1)", "@mean(e^X)", 0.5f64.exp()),
        ("X∼U(1,2)", "@mean(1/X)", 2f64.ln()),
        ("X∼ {Exp} (1)", "@mean(e^(X/4))", 4.0 / 3.0),
        ("X∼N(0,1)", "@var(sin(X))", 0.5 * (1.0 - (-2f64).exp())),
    ] {
        let s = Sheet::new(&[law, src]).scene(1);
        assert!(s.kind.contains("積分から") && s.notes.iter().any(|n| n.contains('±')), "{law} {src}: {} {:?}", s.kind, s.notes);
        let v = Sheet::new(&[law, &format!("y={src}")]).graph(1, &[0.0])[0];
        assert!((v - want).abs() < 1e-9 * want, "{law} {src}: {v}");
    }
    // E[1/√X] = 2 だが E[1/X] = ∞: 値は出すが、標本からの値に ± は付けない
    let s = Sheet::new(&["X∼U(0,1)", "@mean(1/sqrt(X))"]).scene(1);
    assert!(s.kind.starts_with("値 2（") && s.notes.iter().any(|n| n.contains("± は出せません")), "{} {:?}", s.kind, s.notes);
}
