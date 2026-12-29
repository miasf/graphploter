//! 測度で積む（文書 41 の CG1）: 跳びの前後の値・増分 dF・カントール関数・密度と ≪・⊥・δ(g(x))・𝓗¹。
//! 文は `latexToText` の出力（LaTeX からの読みは web/src/lib/measureIncrement.test.ts）。答えは手計算で、同じ値を別の書き方（分割の和・定義の式）でも確かめる。

#[path = "common/view.rs"]
mod view;

use graph_core::eval::Params;
use view::Sheet;

fn params(ps: &[(&str, f64)]) -> Params {
    ps.iter().map(|(n, v)| (n.to_string(), num_complex::Complex64::new(*v, 0.0))).collect()
}

/// 最後の行の値（今の道）と、厳密値の道の LaTeX
fn value(rows: &[&str], ps: &[(&str, f64)]) -> (Result<f64, String>, String) {
    let params = params(ps);
    let mut own = [rows[rows.len() - 1].to_string()];
    let _defs = graph_core::generic::install(&rows.join("\n"), &mut own, &params).unwrap();
    let v = graph_core::equation::eval_constant_with(&own[0], &params).map(|v| v.0);
    (v, graph_core::exact::evaluate(&own[0], &params).latex)
}

fn is(rows: &[&str], want: f64, exact: &str) {
    let (v, latex) = value(rows, &[]);
    let v = v.unwrap_or_else(|e| panic!("{rows:?}: {e}"));
    assert!((v - want).abs() < 1e-9 * (1.0 + want.abs()), "{rows:?}: {v} ≠ {want}");
    assert_eq!(latex, exact, "{rows:?}");
}

/// 数値だけの答え
fn near(rows: &[&str], want: f64) {
    let v = value(rows, &[]).0.unwrap_or_else(|e| panic!("{rows:?}: {e}"));
    assert!((v - want).abs() < 1e-9 * (1.0 + want.abs()), "{rows:?}: {v} ≠ {want}");
}

fn refused(rows: &[&str], why: &str) {
    let (v, latex) = value(rows, &[]);
    assert!(latex.is_empty(), "{rows:?}: {latex}");
    match v {
        Ok(v) => panic!("{rows:?}: 断るはずが {v}"),
        Err(e) => assert!(e.contains(why), "{rows:?}: {e}"),
    }
}

fn kind(rows: &[&str]) -> String {
    Sheet::new(rows).kind(rows.len() - 1)
}

fn holds(rows: &[&str], want: bool) {
    let k = kind(rows);
    assert!(k.starts_with(if want { "成り立つ（真）" } else { "成り立たない（偽）" }), "{rows:?}: {k}");
}

// ---- 1. 跳びの前後の値 ----

#[test]
fn values_beside_a_jump() {
    let left = |f: &str, a: &str| format!("( @lim(t,{a},-1) {f}(t))");
    let right = |f: &str, a: &str| format!("( @lim(t,{a},1) {f}(t))");
    is(&["F(x)=floor(x)", &left("F", "2")], 1.0, "1");
    is(&["F(x)=floor(x)", &right("F", "2")], 2.0, "2");
    is(&["G(x)=ceil(x)", &right("G", "2")], 3.0, "3");
    is(&["h(x)=sqrt(2) heaviside(x-1)", &right("h", "1")], 2f64.sqrt(), r"\sqrt{2}");
    // 値がどちらとも違う点: F(1−) = 1・F(1) = 5・F(1+) = 8
    let f = "F(x)=@cases(x^(2), x<1; 5, x=1; x+7)";
    is(&[f, &format!("{}-{}", right("F", "1"), left("F", "1"))], 7.0, "7");
    // 無理数の点の跳び: ⌊x²⌋ は √2 で 1 → 2
    is(&["F(x)=floor(x^(2))", &format!("{}-{}", right("F", "sqrt(2)"), left("F", "sqrt(2)"))], 1.0, "1");
    // 番号の点の跳びの和 Σ(F(n) − F(n−)) = F(4) − F(0)
    is(&["F(x)=floor(x)", "@sum(n,1,4) (F(n)-( @lim(t,n,-1) F(t)))"], 4.0, "4");
    // 等式は、真と偽を同じ数だけ
    holds(&["F(x)=floor(x)", &format!("{}=1", left("F", "2"))], true);
    holds(&["F(x)=floor(x)", &format!("{}=2", left("F", "2"))], false);
    holds(&["g(x)=x+floor(2x)", &format!("{}=((3)/(2))", left("g", "((3)/(2))"))], false);
    holds(&["g(x)=x+floor(2x)", &format!("{}=((7)/(2))", left("g", "((3)/(2))"))], true);
}

#[test]
fn the_curve_of_left_values() {
    // y = F(x−): 整数の点では 1 つ下
    let s = Sheet::new(&["F(x)=floor(x)", "y=( @lim(t,x,-1) F(t))"]);
    assert_eq!(s.graph(1, &[-1.0, 0.0, 0.5, 2.0, 2.5]), [-2.0, -1.0, 0.0, 1.0, 2.0]);
}

// ---- 2. 増分の測度 ----

const FLOOR: &str = "F(x)=floor(x)";

#[test]
fn the_ends_of_the_range_decide_which_jumps_count() {
    // Σ_{k ∈ 範囲} (k + 1)
    for (set, want) in [("(0,4]", 14), ("[0,4]", 15), ("(0,4)", 9), ("[0,4)", 10), ("⦃2⦄", 3), ("⦃5/2⦄", 0), ("(0,1]∪(2,3]", 6), ("(1/2,7/2)", 9), ("(0,4]∩ℚ", 14), ("(0,4]∖⦃3⦄", 10)] {
        is(&[FLOOR, &format!("@lebint({set}; {{dx}}; F)((x+1))")], f64::from(want), &want.to_string());
        // 別の書き方: d⌊t⌋・測度の名前 μ_F・測度の行
        is(&[&format!("@lebint({set}; @increment(t)(floor(t)); t)((t+1))")], f64::from(want), &want.to_string());
        is(&[FLOOR, &format!("@lebint({set}; {{mu_F}})(x+1)")], f64::from(want), &want.to_string());
        is(&[FLOOR, "d nu=dF", &format!("@lebint({set}; nu; x)(x+1)")], f64::from(want), &want.to_string());
    }
    // ∫_a^b は今までのスティルチェス積分（範囲の中での動きだけ）
    is(&[FLOOR, "@int(F,0,4)(x+1)"], 14.0, "14");
    let k = kind(&[FLOOR, "@int(F,0,4)(x+1)"]);
    assert!(k.contains("範囲の外へ出る x = 0 の左側の跳び 1 は入らない"), "{k}");
    assert!(!kind(&["F(x)=floor(x)", "@int(F,1/2,7/2)(x+1)"]).contains("範囲の外へ"));
    // 名前で書いた集合
    is(&[FLOOR, "A=[0,1]∪(2,3]", "@intset((x,y),(x,y)∈A; {d_F})(x)"], 4.0, "4");
}

#[test]
fn mixed_decreasing_and_not_right_continuous() {
    // x² + 3H(x−1) on [0,2]: ∫2x² + 3 = 25/3
    is(&["F(x)=x^(2)+3heaviside(x-1)", "@lebint([0,2]; {dx}; F)(x)"], 25.0 / 3.0, r"\frac{25}{3}");
    // 跳びの点の値 9 は使わない: 2/3 + 3/2 + (8 − 1)
    is(&["F(x)=@cases(x^(2), x<1; 9, x=1; x+7)", "@lebint([0,2]; {dx}; F)(x)"], 55.0 / 6.0, r"\frac{55}{6}");
    // 左連続の ⌈x⌉ も、跳びは同じ
    is(&["F(x)=ceil(x)", "@lebint((0,4]; {dx}; F)((x+1))"], 14.0, "14");
    is(&["F(x)=-floor(x)", "@lebint([0,2]; {dx}; F)((x+1))"], -6.0, "-6");
    is(&["F(x)=floor(-2x)", "@lebint([0,1]; {dx}; F)(x)"], -1.5, r"-\frac{3}{2}");
    // なめらかな F は ∫ f F′
    is(&["F(x)=x^(3)", "@lebint([0,1]; {dx}; F)(x)"], 0.75, r"\frac{3}{4}");
    is(&["F(x)=atan(x)", "@lebint(ℝ; {dx}; F)(1)"], std::f64::consts::PI, r"\pi");
    // 長さ 0 の集合は、跳びの無い F では 0
    is(&["F(x)=x^(3)", "@lebint([0,1]∩ℚ; {dx}; F)(x)"], 0.0, "0");
    // 無理数の点の跳び n/√2（n = 0..4）
    is(&["F(x)=floor(sqrt(2)x)", "@lebint([0,3]; {dx}; F)(x)"], 5.0 * 2f64.sqrt(), r"5\sqrt{2}");
    // 分数の点の跳び・境目
    is(&["F(x)=heaviside(x-((1)/(3)))", "@lebint([0,1]; {dx}; F)(x)"], 1.0 / 3.0, r"\frac{1}{3}");
    is(&["F(x)=@cases(0, x<((2)/(7)); x+1)", "@lebint([0,1]; {dx}; F)(1)"], 2.0, "2");
    // 1/x の跳び: 1/4・1/3・1/2・1 で 1 ずつ下がる
    is(&["F(x)=floor(((1)/(x)))", "@lebint([1/4,2]; {dx}; F)(x)"], -25.0 / 12.0, r"-\frac{25}{12}");
}

#[test]
fn endless_steps_and_sliders() {
    is(&[FLOOR, "@lebint([0,∞); {dx}; F)(2^(-x))"], 2.0, "2");
    is(&[FLOOR, "@lebint((0,∞); {dx}; F)(2^(-x))"], 1.0, "1");
    near(&["F(x)=floor(x)-e^(-x)", "@lebint([0,∞); {dx}; F)(2^(-x))"], 2.0 + 1.0 / (1.0 + 2f64.ln()));
    // 段の高さ・場所のスライダー: h·f(a)
    let rows = ["F(x)=h heaviside(x-a)", "@lebint([0,5]; {dx}; F)(x^(2))"];
    for (h, a) in [(1.0, 2.0), (3.0, 2.0), (-2.0, 1.5)] {
        let v = value(&rows, &[("h", h), ("a", a)]).0.unwrap();
        assert!((v - h * a * a).abs() < 1e-12, "h = {h}, a = {a}: {v}");
    }
}

#[test]
fn a_slider_that_does_nothing_yet_is_still_used() {
    // 高さ 0 の段・範囲の外の段でも、スライダーを動かしたら計算し直す（前は、曲線だけが動いて積分が止まっていた）
    let used = |rows: &[&str], ps: &[(&str, f64)]| {
        let s = ps.iter().fold(Sheet::new(rows), |s, (n, v)| s.param(n, *v));
        s.read(rows.len() - 1).unwrap_or_else(|e| panic!("{rows:?}: {e}")).used_params
    };
    let f = "F(x)=((x)/(2))+h heaviside(x-a)";
    let left = "( @lim(t,1,-1) F(t))";
    for row in ["@lebint([0,3]; {dx}; F)(x)", "{mu_F}", "{mu_F} ([0,3])", "@int(F,0,3)(x)", left, "@ll(({mu_F}),({lambda}))"] {
        let u = used(&[f, row], &[("h", 0.0), ("a", 5.0)]);
        assert!(u.contains(&"h".to_string()) && u.contains(&"a".to_string()), "{row}: {u:?}");
    }
    let u = used(&["C(x)=cantor(x,s)", "@lebint([0,1]; {dx}; C)(1+k x)"], &[("s", 0.5), ("k", 0.0)]);
    assert!(u.contains(&"s".to_string()) && u.contains(&"k".to_string()), "{u:?}");
    let u = used(&["@int(x,0,3)(dirac (x^(2)-c)(1+k x))"], &[("c", -1.0), ("k", 0.0)]);
    assert!(u.contains(&"c".to_string()) && u.contains(&"k".to_string()), "{u:?}");
}

#[test]
fn a_moving_end() {
    // y = ∫_{[0,x]} dF は、跳びの前後で決まる階段（0 の跳びも入る）。長さの x とは違う
    let s = Sheet::new(&[FLOOR, "y=@lebint([0,x]; {dx}; F)(1)", "y=@lebint((0,x); {dx}; F)(1)", "G(x)=x+heaviside(x-1)", "y=@lebint([0,x]; {mu_G}; t)(t)"]);
    assert_eq!(s.graph(1, &[-1.0, 0.0, 0.5, 2.0, 2.5]), [0.0, 1.0, 1.0, 3.0, 3.0]);
    assert_eq!(s.graph(2, &[-1.0, 0.5, 2.0, 2.5]), [0.0, 0.0, 1.0, 2.0]);
    // ∫ t dG = x²/2 + 1（x ≥ 1）
    for (y, want) in s.graph(4, &[0.5, 2.0]).iter().zip([0.125, 3.0]) {
        assert!((y - want).abs() < 1e-9, "{y} ≠ {want}");
    }
}

#[test]
fn increments_without_a_value_are_refused() {
    refused(&["F(x)=floor(((1)/(x)))", "@lebint([0,2]; {dx}; F)(x)"], "分けきれない");
    refused(&["F(x)=((1)/(x))", "@lebint([-1,2]; {dx}; F)(x)"], "有界でない");
    refused(&["F(x)=@cases(1,x∈ℚ;0)", "@lebint((0,4]; {dx}; F)(x)"], "限りなく跳ぶ");
    refused(&["F(x)=sqrt(x)", "@lebint([-1,1]; {dx}; F)(x)"], "値が");
    // 範囲に入らない端で限りなく大きくなるのは、よい: ∫_{(0,1]} x d(ln x) = 1。端が入れば断る
    is(&["F(x)=ln(x)", "@lebint((0,1]; {dx}; F)(x)"], 1.0, "1");
    refused(&["F(x)=ln(x)", "@lebint([0,1]; {dx}; F)(x)"], "x = 0");
    // 数の文字・座標は、今までどおり長さ
    is(&[FLOOR, "@lebint((0,4]; {dx}; x)(x)"], 8.0, "8");
}

#[test]
fn increment_measures_are_measures() {
    let f = "F(x)=x^(2)+floor(x)";
    is(&[f, "{mu_F} ([0,2])"], 7.0, "7");
    is(&[f, "{mu_F} ((0,2))"], 5.0, "5");
    is(&[f, "d mu=dF", "mu ((0,2])"], 6.0, "6");
    // x dF + 2dx on [0,2]: ∫2x² + (1 + 2) + 4
    is(&[f, "d mu=x dF+2dx", "mu ([0,2])"], 37.0 / 3.0, r"\frac{37}{3}");
    is(&[f, "nu=2{mu_F}+{delta}_1", "nu (⦃1⦄)"], 3.0, "3");
    holds(&[f, "{mu_F} ([0,2])=7"], true);
    holds(&[f, "{mu_F} ([0,2])=6"], false);
    assert!(kind(&[f, "d mu=dF"]).contains("測度 μ"));
}

#[test]
fn limits_of_partitions_agree_with_the_increment() {
    // Σ f(x_k)(F(x_k) − F(x_{k−1})) を細かくしたもの（(0, 2] の上。跳びは 1・2）
    let f = |x: f64| x.exp();
    let g = |x: f64| x.sin() + 3.0 * x.floor();
    let n = 1 << 20;
    let at = |k: usize| 2.0 * k as f64 / n as f64;
    let sum: f64 = (1..=n).map(|k| f(at(k)) * (g(at(k)) - g(at(k - 1)))).sum();
    let v = value(&["F(x)=sin(x)+3floor(x)", "@lebint((0,2]; {dx}; F)(e^(x))"], &[]).0.unwrap();
    assert!((v - sum).abs() < 1e-4, "{v} ≠ {sum}");
}

// ---- 3. 測度の値の等号 ----

#[test]
fn exact_equalities_of_measures() {
    let m = "mu=((1)/(3)){lambda}+((1)/(4)){delta}_1";
    is(&[m, "mu([0,2])"], 11.0 / 12.0, r"\frac{11}{12}");
    holds(&[m, "mu([0,2])=((11)/(12))"], true);
    holds(&[m, "mu([0,2])=((10)/(12))"], false);
    // 名前で書いた集合（前は、関数 μ の定義の行と読んでいた）
    holds(&["A=[0,2]", m, "mu(A)=((11)/(12))"], true);
    holds(&["A=[0,2]", m, "mu(A)=((10)/(12))"], false);
    holds(&["B=⦃x∣0<x<1⦄", m, "mu(B)=((1)/(3))"], true);
    holds(&["B=⦃x∣0<x<1⦄", m, "mu(B)=((7)/(12))"], false);
    // 集合の記号のある等式（前は「座標を使った式にしてください」と断っていた）
    for (row, truth) in [
        ("{lambda}([0,1]∪[2,3])=2", true),
        ("{lambda}([0,1]∪[2,3])=3", false),
        ("{lambda}(ℚ∩[0,1])=0", true),
        ("{lambda}([0,1]∖ℚ)=0", false),
        ("mu([0,1]∪[2,3])=((11)/(12))", true),
        ("mu([0,1)∪[2,3])=((11)/(12))", false),
        ("@lebint(ℝ; {dx}; x)(e^(-x^(2)))=sqrt(pi)", true),
        ("@lebint(ℝ; {dx}; x)(e^(-x^(2)))=((7)/(4))", false),
        ("@lebint([0,1]∪[2,3]; {dx}; x)(x)=3", true),
        ("@lebint([0,1]∪[2,3]; {dx}; x)(x)=4", false),
    ] {
        holds(&[m, row], truth);
    }
    holds(&["m={lambda}+sqrt(2){delta}_1", "m([0,2])=2+sqrt(2)"], true);
    holds(&["m={lambda}+sqrt(2){delta}_1", "m([0,2])=((17)/(5))"], false);
    holds(&["d mu=2x dx", "mu([0,1/2])=((1)/(4))"], true);
    holds(&["d mu=2x dx", "mu([0,1/2])=((1)/(5))"], false);
    holds(&["d mu=e^(-x)dx,x>=0", "mu([0,1])=1-((1)/(e))"], true);
    holds(&["d mu=e^(-x)dx,x>=0", "mu([0,1])=((63)/(100))"], false);
}

// ---- 4. 密度・≪・⊥ ----

#[test]
fn absolute_continuity_and_singularity() {
    for (rows, less, apart) in [
        (vec!["d nu=2x dx,0<=x<=1", "mu={lambda}"], true, false),
        (vec!["nu={lambda}", "d mu=2x dx,0<=x<=1"], false, false),
        (vec!["nu={lambda}+3{delta}_1", "mu={lambda}"], false, false),
        (vec!["nu={delta}_1", "mu={lambda}+3{delta}_1"], true, false),
        (vec!["nu={delta}_1", "mu={lambda}+3{delta}_2"], false, true),
        (vec!["nu={delta}_1+{delta}_2", "mu={delta}_2+{delta}_3"], false, false),
        (vec!["d nu=dx,0<=x<=1", "d mu=dx,1<=x<=2"], false, true),
        (vec!["d nu=dx,0<=x<=1", "d mu=x dx,0<=x<=2"], true, false),
        // 打ち消し合う重みは、足してから
        (vec!["nu={lambda}+{delta}_1-{delta}_1", "mu={lambda}"], true, false),
        (vec!["nu={lambda}", "mu={count}"], true, false),
        (vec!["F(x)=floor(x)", "nu={mu_F}", "mu={lambda}"], false, true),
        (vec!["C(x)=cantor(x)", "nu={mu_C}", "mu={lambda}+{delta}_0"], false, true),
        (vec!["C(x)=cantor(x)", "nu={mu_C}", "mu={lambda}+2{mu_C}"], true, false),
    ] {
        let mut a = rows.clone();
        a.push("@ll((nu),(mu))");
        holds(&a, less);
        let mut b = rows.clone();
        b.push("nu ⟂ mu");
        holds(&b, apart);
    }
    // 終わりの無い点の重み・正規分布
    let endless = "nu=@sum(n,1,∞) ((1)/(2^(n)))@pointmass(n)";
    holds(&[endless, "@ll((nu),({lambda}))"], false);
    holds(&[endless, "nu ⟂ {lambda}"], true);
    holds(&["X∼N(0,1)", "@ll(({P_X}),({lambda}))"], true);
    holds(&["X∼N(0,1)", "@ll(({lambda}),({P_X}))"], true);
    // 決めていない ν は、長さと読んで真偽を言わない
    assert!(Sheet::new(&["mu={lambda}", "@ll((nu),(mu))"]).error(1).contains("決める行がありません"));
    // 理由の点
    let k = kind(&["nu={lambda}+3{delta}_1", "mu={lambda}", "@ll((nu),(mu))"]);
    assert!(k.contains("x = 1") && k.contains("測ると 3"), "{k}");
    // f ≪ g は今までどおり、大きさの比べ
    assert!(!kind(&["@toward(x,∞)@ll((x),(x^(2)))"]).contains("測度"));
}

#[test]
fn densities_give_the_measure_back() {
    let rows = ["nu={lambda}+3{delta}_1", "mu=2{lambda}+{delta}_1"];
    // 密度は、点 1 で 3、ほかで 1/2
    is(&[rows[0], rows[1], "@rnd(nu,mu,1)"], 3.0, "3");
    is(&[rows[0], rows[1], "@rnd(nu,mu,2)"], 0.5, r"\frac{1}{2}");
    // ∫_A (dν/dμ) dμ = ν(A)、∫ f (dν/dμ) dμ = ∫ f dν
    for (set, want, exact) in [("[0,2]", 5.0, "5"), ("(1,2]", 1.0, "1"), ("⦃1⦄", 3.0, "3")] {
        is(&[rows[0], rows[1], &format!("@lebint({set}; mu; x)( @rnd(nu,mu,x))")], want, exact);
        is(&[rows[0], rows[1], &format!("@lebint({set}; mu)( @rnd(nu,mu))")], want, exact);
        is(&[rows[0], rows[1], &format!("nu({set})")], want, exact);
    }
    is(&[rows[0], rows[1], "@lebint([0,2]; mu; x)(x^(2) @rnd(nu,mu,x))"], 17.0 / 3.0, r"\frac{17}{3}");
    is(&["d nu=6x^(2)dx", "@rnd(nu,{lambda},((1)/(2)))"], 1.5, r"\frac{3}{2}");
    // 密度の無い組
    refused(&["nu={lambda}+3{delta}_1", "mu={lambda}", "@rnd(nu,mu,2)"], "絶対連続でない");
    // 測度でなければ、今までの微分
    is(&["@rnd(mu^(2),mu,3)"], 6.0, "6");
}

#[test]
fn the_parts_of_a_measure() {
    let m = "nu=2{lambda}+3{delta}_1";
    is(&[m, "{nu}_(ac)([0,2])"], 4.0, "4");
    is(&[m, "{nu}_(s)([0,2])"], 3.0, "3");
    is(&["F(x)=x+cantor(x)+floor(x)", "nu={mu_F}", "{nu}_(ac)([0,1])"], 1.0, "1");
    is(&["F(x)=x+cantor(x)+floor(x)", "nu={mu_F}", "{nu}_(pp)([0,1])"], 2.0, "2");
    is(&["F(x)=x+cantor(x)+floor(x)", "nu={mu_F}", "{nu}_(sc)([0,1])"], 1.0, "1");
}

// ---- 5. δ(g(x)) ----

#[test]
fn a_delta_of_a_function() {
    let e2 = 2f64.exp();
    let want = (e2 * e2 * 0.0 + (e2 + 1.0 / e2)) / 4.0;
    for row in ["@int(x,-∞,∞)(dirac (x^(2)-4)e^(x))", "@lebint(ℝ; {dx}; x)(dirac (x^(2)-4)e^(x))"] {
        near(&[row], want);
    }
    // 等式（前は、ℝ のある文を集合の条件と読んで断っていた）
    holds(&["@lebint(ℝ; {dx}; x)(dirac (x^(2)-4)e^(x))=((e^(2)+e^(-2))/(4))"], true);
    holds(&["@lebint(ℝ; {dx}; x)(dirac (x^(2)-4)e^(x))=((e^(2)+e^(-2))/(2))"], false);
    // 片方の根だけの範囲
    near(&["@int(x,0,3)(dirac (x^(2)-4)e^(x))"], e2 / 4.0);
    is(&["@int(t,0,3)(t dirac (t^(2)-4))"], 0.5, r"\frac{1}{2}");
    is(&["@int(x,3,5)(dirac (x^(2)-4))"], 0.0, "0");
    // δ の無い項・向きの逆な範囲
    is(&["@int(x,0,3)(x+dirac (x^(2)-4))"], 4.75, r"\frac{19}{4}");
    is(&["@int(x,3,0)(dirac (x^(2)-4))"], -0.25, r"-\frac{1}{4}");
    near(&["@int(x,1,5)(dirac (sin(x)))"], 1.0);
    // 傾きの符号の違う 2 つの根（3 点の値だけ見ると 1 次式に見える）
    is(&["@int(x,-3,3)(dirac (abs(x)-1))"], 2.0, "2");
    is(&["@int(x,1,20)(dirac (sin(x)))"], 6.0, "6");
    // 重なった根・端の根・終わりの無い根・跳ぶ関数
    refused(&["@int(x,-1,1)(dirac (x^(2)))"], "重なった根");
    refused(&["@int(x,0,2)(dirac (x^(2)-4))"], "端");
    refused(&["@lebint([0,2]; {dx}; x)(dirac (x^(2)-4))"], "端");
    refused(&["@int(x,-∞,∞)(e^(-x^(2)) dirac (sin(x)))"], "すべてを見つけられない");
    refused(&["@int(x,0,3)(floor(x) dirac (x^(2)-4))"], "跳ぶ");
    // 名前で呼んだ δ（前は、重さを落として 0 と答えた）
    is(&["f(t)=dirac(t^(2)-4)", "@int(t,0,3)(f(t))"], 0.25, r"\frac{1}{4}");
    is(&["f(x)=x dirac(x-1)", "g(x)=2f(x)", "@int(x,0,3)(g(x))"], 2.0, "2");
    // 1 次式は今までどおり
    is(&["@int(x,-∞,∞)(dirac (2x-3)x)"], 0.75, r"\frac{3}{4}");
}

#[test]
fn definitions_give_the_same_values() {
    // δ(g(x)) は、細い山 e^{-(g/ε)²}/(ε√π) の極限（ε を 10 分の 1 にすると、ずれは 100 分の 1）
    let exact = value(&["@int(x,0,3)(dirac (x^(2)-4)e^(x))"], &[]).0.unwrap();
    let bump = |eps: f64| {
        let n = 2_000_000;
        let h = 3.0 / f64::from(n);
        (0..n).map(|k| (f64::from(k) + 0.5) * h).map(|x| x.exp() * (-((x * x - 4.0) / eps).powi(2)).exp()).sum::<f64>() * h / (eps * std::f64::consts::PI.sqrt())
    };
    let (coarse, fine) = ((bump(1e-1) - exact).abs(), (bump(1e-2) - exact).abs());
    assert!(fine < 1e-4 && fine < 0.02 * coarse, "{coarse} → {fine}");
    // F(2−) は F(2 − 1/n) の極限、F(2+) は F(2 + 1/n) の極限
    let f = "F(x)=x floor(x)+@cases(x, x<2; 7, x=2; 3x)";
    for (side, sign) in [("-1", "-"), ("1", "+")] {
        let here = value(&[f, &format!("( @lim(t,2,{side}) F(t))")], &[]).0.unwrap();
        let near = value(&[f, &format!("F(2{sign}10^(-9))")], &[]).0.unwrap();
        assert!((here - near).abs() < 1e-7, "{side}: {here} ≠ {near}");
    }
    // ν = ν_ac + ν_s を、集合ごとに
    let m = "d nu=2x dx+3{delta}_1";
    for set in ["[0,1]", "[0,1)", "(1/2,3]"] {
        holds(&[m, &format!("{{nu}}_(ac)({set})+{{nu}}_(s)({set})=nu({set})")], true);
        holds(&[m, &format!("{{nu}}_(ac)({set})+{{nu}}_(s)({set})=nu({set})+1")], false);
    }
}

// ---- 6. カントール関数 ----

const CANTOR: &str = "C(x)=cantor(x)";

#[test]
fn values_and_integrals_of_the_cantor_function() {
    is(&[CANTOR, "C(((1)/(4)))"], 1.0 / 3.0, r"\frac{1}{3}");
    is(&[CANTOR, "C(((1)/(3)))"], 0.5, r"\frac{1}{2}");
    for row in ["@int(C,0,1)(x(1-x))", "@intset(x,0<=x<=1; {d_C})(x(1-x))", "@lebint((0,1); {dx}; C)(x(1-x))", "@lebint([0,1]; {mu_C})(x(1-x))"] {
        is(&[CANTOR, row], 0.125, r"\frac{1}{8}");
    }
    // 同じ測度を、自己相似の等式で
    let own = ["f(x)=((x)/(3))", "g(x)=((x)/(3))+((2)/(3))", "mu=((1)/(2))f_(*) mu+((1)/(2))g_(*) mu"];
    is(&[own[0], own[1], own[2], "@lebint([0,1]; mu; x)(x(1-x))"], 0.125, r"\frac{1}{8}");
    is(&[own[0], own[1], own[2], "mu([0,1/4])"], 1.0 / 3.0, r"\frac{1}{3}");
    // μ = ½f_*μ + ½g_*μ の両辺を、集合 [0, 1/9] で別々に
    is(&[own[0], own[1], own[2], "f_(*)mu([0,1/9])"], 0.5, r"\frac{1}{2}");
    is(&[own[0], own[1], own[2], "mu([0,1/9])"], 0.25, r"\frac{1}{4}");
    // 重みを変えた組: E = (2/3)(E/3 + 2/3) + (1/3)(E/3) → E = 2/3
    is(&[own[0], own[1], "mu=((1)/(3))f_(*) mu+((2)/(3))g_(*) mu", "@lebint([0,1]; mu; x)(x)"], 2.0 / 3.0, r"\frac{2}{3}");
    // 抜き方を変える: 残す割合 1/4 なら ∫x² = 2/5、1/2 なら長さ
    is(&["C(x)=cantor(x,((1)/(4)))", "@lebint([0,1]; {dx}; C)(x^(2))"], 0.4, r"\frac{2}{5}");
    is(&["C(x)=cantor(x,((1)/(2)))", "@lebint([0,1]; {dx}; C)(x^(2))"], 1.0 / 3.0, r"\frac{1}{3}");
}

#[test]
fn a_part_of_the_cantor_measure_and_mixtures() {
    // 左半分: ∫_{[0,1/3]} x dC = 1/12。端は含んでも含まなくても同じ
    for set in ["[0,1/3]", "(0,1/3)", "[-1,1/2]", "[0,1/2]"] {
        is(&[CANTOR, &format!("@lebint({set}; {{dx}}; C)(x)")], 1.0 / 12.0, r"\frac{1}{12}");
    }
    is(&[CANTOR, "@lebint(⦃1/3⦄; {dx}; C)(1)"], 0.0, "0");
    is(&[CANTOR, "@lebint([0,1]∩ℚ; {dx}; C)(1)"], 0.0, "0");
    // なめらかな所・跳び・特異な所の 3 つ: ∫x dx + ∫x dC + (1/2 + 1)
    is(&["F(x)=x+cantor(x)+floor(2x)", "@lebint([0,1]; {dx}; F)(x)"], 2.5, r"\frac{5}{2}");
    // 移した・裏返したもの: cantor(2x−1) は [1/2, 1] に、E = 3/4
    is(&["F(x)=cantor(2x-1)", "@lebint([0,1]; {dx}; F)(x)"], 0.75, r"\frac{3}{4}");
    is(&["F(x)=cantor(-x)", "@lebint([-1,0]; {dx}; F)(x)"], 0.5, r"\frac{1}{2}");
    // 行の下の文の名前は、積む側の関数（積む関数 g と取り違えない）
    assert!(kind(&[CANTOR, "g(x)=x(1-x)", "@int(C,0,1)(g(x))"]).contains("C は特異"));
    let k = kind(&[CANTOR, "@lebint([0,1]; {dx}; C)(x)"]);
    assert!(k.contains("密度も点の重みも無"), "{k}");
}

#[test]
fn other_functions_on_the_cantor_measure() {
    // ∫ e^{x} dC = e^{1/2} ∏ cosh(3^{-k})（k ≥ 1）
    let want = 0.5f64.exp() * (1..40).map(|k| 3f64.powi(-k).cosh()).product::<f64>();
    near(&[CANTOR, "@lebint([0,1]; {dx}; C)(e^(x))"], want);
    assert!(kind(&[CANTOR, "@lebint([0,1]; {dx}; C)(e^(x))"]).contains("誤差は"));
    // 段を細かくした和（2^14 個の行き先の左端と右端）で挟む
    let mut cells = vec![(0.0f64, 1.0f64)];
    for _ in 0..14 {
        cells = cells.iter().flat_map(|(a, w)| [(*a, w / 3.0), (a + 2.0 * w / 3.0, w / 3.0)]).collect();
    }
    let n = cells.len() as f64;
    let (lo, hi) = (cells.iter().map(|c| c.0.exp()).sum::<f64>() / n, cells.iter().map(|c| (c.0 + c.1).exp()).sum::<f64>() / n);
    assert!(lo < want && want < hi);
    // 段・折れ目のある関数は、区間ごとに厳密に: ⌊3x⌋ は右半分で 2、|x − 1/3| は 1/12 + 1/4
    is(&[CANTOR, "@lebint([0,1]; {dx}; C)(floor(3x))"], 1.0, "1");
    is(&[CANTOR, "@lebint([0,1]; {dx}; C)(abs(x-((1)/(3))))"], 1.0 / 3.0, r"\frac{1}{3}");
    // 0 で傾きが限りない √x: 自己相似の和 S = Σ_{n ≥ 0} 2^{-n-1} 3^{-n/2} M（M は右半分の平均）と
    let m = value(&[CANTOR, "@lebint([2/3,1]; {dx}; C)(sqrt(x))"], &[]).0.unwrap();
    near(&[CANTOR, "@lebint([0,1]; {dx}; C)(sqrt(x))"], m / (1.0 - 0.5 / 3f64.sqrt()));
    refused(&[CANTOR, "@lebint([0,1]; {dx}; C)(((1)/(x)))"], "有界と言えない");
    refused(&["F(x)=cantor(x)^(2)", "@lebint([0,1]; {dx}; F)(x)"], "和の形");
    refused(&["f(x)=((x)/(3))", "mu=((1)/(3))f_(*) mu", "mu([0,1])"], "和が 1");
}

// ---- 7. 𝓗¹ と曲線の長さ ----

#[test]
fn the_length_of_an_image() {
    let pi = std::f64::consts::PI;
    is(&["C=⦃(cos(t),sin(t))∣0<=t<=2 pi⦄", "{length}(C)"], 2.0 * pi, r"2\pi");
    // 2 周・1 周半（同じ所を重ねて通る）は、道の長さと違う
    is(&["C=⦃(cos(t),sin(t))∣0<=t<=4 pi⦄", "{length}(C)"], 2.0 * pi, r"2\pi");
    is(&["C=⦃(3cos(t),3sin(t))∣0<=t<=6 pi⦄", "{length}(C)"], 6.0 * pi, r"6\pi");
    near(&["C=⦃(cos(t),sin(t))∣0<=t<=3 pi⦄", "{length}(C)"], 2.0 * pi);
    // 行って戻る線分（折り返しで速さ 0）
    is(&["C=⦃(cos(t),0)∣0<=t<=2 pi⦄", "{length}(C)"], 2.0, "2");
    let k = kind(&["C=⦃(cos(t),sin(t))∣0<=t<=4 pi⦄", "{length}(C)"]);
    assert!(k.contains("道の長さ") && k.contains("12.57"), "{k}");
    // 道の像 γ([0, 4π])・等式で書いた円
    let g = "{gamma}(t)=(cos(t),sin(t))";
    is(&[g, "{length}({gamma}([0,4 pi]))"], 2.0 * pi, r"2\pi");
    holds(&[g, "{length}({gamma}([0,4 pi]))=2 pi"], true);
    holds(&[g, "{length}({gamma}([0,4 pi]))=4 pi"], false);
    holds(&["C=⦃(x,y)∣x^(2)+y^(2)=1⦄", "{length}(C)=2 pi"], true);
    holds(&["C=⦃(x,y)∣x^(2)+y^(2)=1⦄", "{length}(C)=6"], false);
    // 1 点で交わるだけの 8 の字は、道の長さのまま
    let eight = value(&["C=⦃(sin(2t),sin(t))∣0<=t<=2 pi⦄", "{length}(C)"], &[]).0.unwrap();
    let path = value(&["@int(t,0,2 pi)(sqrt(4cos(2t)^(2)+cos(t)^(2)))"], &[]).0.unwrap();
    assert!((eight - path).abs() < 1e-9, "{eight} ≠ {path}");
}
