//! 上積分・下積分・振れ幅・全変動・スティルチェス積分（文書 28 の RL4b。`core/src/views/darboux.rs`）のテスト。答えは手で計算したもの
#[path = "common/view.rs"]
mod view;

use graph_core::mesh::set_fixed_timing;
use view::Sheet;

/// $x\,\mathbf1_{\mathbb Q}(x)$・$\mathbf1_{\mathbb Q}(x)$（`latexToText` の出力）
const ONE_Q: &str = "@indicator( @cases(1, x∈ℚ; 0) )";
const DELTA: &str = "{Delta} =[0,0.3,0.5,1]";

/// 最後の行の値と、種類の文
fn read(rows: &[&str]) -> (f64, String) {
    set_fixed_timing(true);
    let k = rows.len() - 1;
    let row = format!("y={}", rows[k]);
    let mut all = rows.to_vec();
    all[k] = &row;
    let s = Sheet::new(&all);
    let v = match std::panic::catch_unwind(|| s.graph(k, &[0.0])[0]) {
        Ok(v) => v,
        Err(_) => panic!("{} が読めない: {:?}", rows[k], s.read(k).map(|l| l.kind)),
    };
    (v, s.kind(k))
}

fn value(rows: &[&str]) -> f64 {
    read(rows).0
}

fn error(rows: &[&str]) -> String {
    set_fixed_timing(true);
    Sheet::new(rows).error(rows.len() - 1)
}

/// 厳密値の LaTeX（求められなければ理由）
fn exact(rows: &[&str]) -> String {
    set_fixed_timing(true);
    let k = rows.len() - 1;
    let r = graph_core::exact_eval(rows[k], &rows[..k].join("\n"), "", &[], "", 0.0);
    if r.status() == 1 { r.latex() } else { format!("なし: {}", r.reason()) }
}

#[track_caller]
fn close(rows: &[&str], want: f64) {
    let (v, kind) = read(rows);
    let good = if want.is_infinite() { v == want } else { (v - want).abs() <= 1e-8 * want.abs().max(1.0) };
    assert!(good, "{:?} = {v}、答えは {want}（{kind}）", rows.last());
}

fn upper(f: &str, a: &str, b: &str) -> String {
    format!("@upint(x,{a},{b})({f})")
}

fn lower(f: &str, a: &str, b: &str) -> String {
    format!("@lowint(x,{a},{b})({f})")
}

#[test]
fn upper_and_lower_integrals() {
    let xq = format!("x {ONE_Q}");
    // 関数, a, b, 上積分, 下積分
    let table: &[(&str, &str, &str, f64, f64)] = &[
        ("x^(2)", "0", "1", 1.0 / 3.0, 1.0 / 3.0),
        (ONE_Q, "0", "1", 1.0, 0.0),
        (&xq, "0", "1", 0.5, 0.0),
        // [−1, 1] の x·1_ℚ: 上は max(x, 0)、下は min(x, 0)
        (&xq, "-1", "1", 0.5, -0.5),
        ("5", "2", "4", 10.0, 10.0),
        // 跳びが有限個: 0 + 1 + 2
        ("floor(x)", "0", "3", 3.0, 3.0),
        ("sign(x)", "-1", "2", 1.0, 1.0),
        ("abs(x)", "-1", "2", 2.5, 2.5),
        // 1 点だけの値・場合分け: ∫_0^1 x + ∫_1^2 3
        ("@cases(7, x=1; 2)", "0", "2", 4.0, 4.0),
        ("@cases(x, x<1; 3)", "0", "2", 3.5, 3.5),
        // 端で ∞: 上の和はいつも ∞、下は広義の積分
        ("1/sqrt(x)", "0", "1", f64::INFINITY, 2.0),
        ("ln(x)", "0", "1", -1.0, f64::NEG_INFINITY),
        ("1/x", "0", "1", f64::INFINITY, f64::INFINITY),
        ("1/x", "-1", "1", f64::INFINITY, f64::NEG_INFINITY),
        ("1/x^(2)", "-1", "1", f64::INFINITY, f64::INFINITY),
        // 向きが逆なら符号が変わる
        ("x^(2)", "1", "0", -1.0 / 3.0, -1.0 / 3.0),
    ];
    for (f, a, b, up, low) in table {
        close(&[&upper(f, a, b)], *up);
        close(&[&lower(f, a, b)], *low);
    }
    // sin(1/x) は 0 で限りなく振動するが、有界で不連続点は 1 個: 両方 ∫ = sin 1 − Ci(1)
    let v = 1.0_f64.sin() - 0.337_403_922_900_968_1;
    for q in [upper("sin(1/x)", "0", "1"), lower("sin(1/x)", "0", "1")] {
        assert!((value(&[&q]) - v).abs() < 1e-5, "{q}: {:?}", read(&[&q]));
    }
}

#[test]
fn riemann_integrability_is_told() {
    let kind = |f: &str, a: &str, b: &str| read(&[&upper(f, a, b)]).1;
    let k = kind("x^(2)", "0", "1");
    assert!(k.contains("リーマン積分できる（値 0.333333") && k.contains("証明ずみ"), "{k}");
    let k = kind("floor(x)", "0", "3");
    assert!(k.contains("リーマン積分できる（値 3") && k.contains("不連続点は 3 個"), "{k}");
    let k = kind(ONE_Q, "0", "1");
    assert!(k.contains("リーマン積分できない（上積分 1・下積分 0、差 1") && k.contains("証明ずみ"), "{k}");
    let k = kind("1/sqrt(x)", "0", "1");
    assert!(k.contains("リーマン積分できない（上積分 ∞・下積分 2") && k.contains("上に有界でない") && k.contains("証明ずみ"), "{k}");
    // 不連続点が限りなくある有界な関数は、上の和と下の和で挟む: x⌊1/x⌋ の [0,1] は π²/12
    let (v, k) = read(&[&upper("x floor(1/x)", "0", "1")]);
    assert!((v - std::f64::consts::PI.powi(2) / 12.0).abs() < 1e-4 && k.contains("数値で確かめました"), "{v} {k}");
}

#[test]
fn upper_integrals_have_exact_values() {
    assert_eq!(exact(&[&upper("x^(2)", "0", "1")]), "\\frac{1}{3}");
    assert_eq!(exact(&[&upper(&format!("x {ONE_Q}"), "0", "1")]), "\\frac{1}{2}");
    assert_eq!(exact(&[&lower(ONE_Q, "0", "1")]), "0");
    assert_eq!(exact(&["f(x)=x^(2)", DELTA, "@infpart U(f, {Delta} )"]), "\\frac{1}{3}");
    assert!(exact(&[&upper("1/x", "0", "1")]).starts_with("なし"));
}

#[test]
fn infimum_over_partitions() {
    let f = "f(x)=x^(2)";
    for q in ["@infpart U(f, {Delta} )", "@suppart L(f, {Delta} )", "@infpart @choicesup({zeta}) R(f, {Delta} , {zeta} )", "@suppart @choiceinf({zeta}) R(f, {Delta} , {zeta} )"] {
        close(&[f, DELTA, q], 1.0 / 3.0);
    }
    // 下の和の下限・上の和の上限は、分けないときの値: 0·1・1·1
    close(&[f, DELTA, "@infpart L(f, {Delta} )"], 0.0);
    close(&[f, DELTA, "@suppart U(f, {Delta} )"], 1.0);
    let g = format!("g(x)= {ONE_Q}");
    close(&[&g, DELTA, "@infpart U(g, {Delta} )"], 1.0);
    close(&[&g, DELTA, "@suppart @choiceinf({zeta}) R(g, {Delta} , {zeta} )"], 0.0);
    // 分割の行が無ければ、足し方を言う
    assert!(error(&[f, "@infpart U(f, {Delta} )"]).contains("Δ を決める行がありません"));
    assert!(error(&[f, DELTA, "@infpart f(1)"]).contains("U(f,Δ)"));
}

#[test]
fn oscillation_of_a_function() {
    close(&["f(x)=x^(2)", "{omega}_(f)([0,2])"], 4.0);
    close(&["f(x)=x^(2)", "{omega}_(f)([-1,2])"], 4.0);
    close(&["f(x)=x^(2)", "{omega}_(f)(1)"], 0.0);
    close(&["f(x)=sign(x)", "{omega}_(f)(0)"], 2.0);
    close(&["f(x)=floor(x)", "{omega}_(f)([0,2.5])"], 2.0);
    close(&["f(x)=floor(x)", "{omega}_(f)(1)"], 1.0);
    close(&["f(x)=sin(1/x)", "{omega}_(f)(0)"], 2.0);
    close(&["f(x)=x sin(1/x)", "{omega}_(f)(0)"], 0.0);
    close(&["f(x)=1/x", "{omega}_(f)(0)"], f64::INFINITY);
    let g = format!("f(x)= {ONE_Q}");
    close(&[&g, "{omega}_(f)([0,1])"], 1.0);
    close(&[&g, "{omega}_(f)(0.3)"], 1.0);
    // 曲線 y = ω_f(x): 1_ℚ は 1、x·1_ℚ は |x|、⌊x⌋ は整数の所だけ 1
    let curve = |f: &str, xs: &[f64]| Sheet::new(&[f, "y={omega}_(f)(x)"]).graph(1, xs);
    assert_eq!(curve(&g, &[-2.0, 0.3]), [1.0, 1.0]);
    assert_eq!(curve(&format!("f(x)=x {ONE_Q}"), &[-2.0, 0.5]), [2.0, 0.5]);
    assert_eq!(curve("f(x)=floor(x)", &[-2.0, 0.5, 1.0]), [1.0, 0.0, 1.0]);
}

#[test]
fn oscillation_sum_is_upper_minus_lower() {
    // x²・Δ = [0, 0.3, 0.5, 1]: 0.09·0.3 + 0.16·0.2 + 0.75·0.5 = 0.434
    close(&["f(x)=x^(2)", DELTA, "@sum(k,1,n) {omega}_(f)([x_(k-1),x_(k)]) @lap x_(k)"], 0.434);
    close(&["f(x)=x^(2)", DELTA, "{omega}_(k)= {omega}_(f)([x_(k-1),x_(k)])", "@sum(k,1,n) {omega}_(k) @lap x_(k)"], 0.434);
}

#[test]
fn total_variation() {
    let v = |f: &str, a: &str, b: &str| format!("@variation({f},{a},{b})");
    let tau = "2 pi";
    let table: &[(&str, &str, &str, f64)] = &[
        ("sin(x)", "0", tau, 4.0),
        ("sign(x)", "-1", "1", 2.0),
        ("floor(x)", "0", "3", 3.0),
        ("x^(2)", "-1", "2", 5.0),
        ("5", "0", "1", 0.0),
        // 山 1 つの多項式: x − x² は 0 → 1/4 → 0
        ("x-x^(2)", "0", "1", 0.5),
        // 1 点だけ高い: 上がって下がる
        ("@cases(1, x=1; 0)", "0", "2", 2.0),
        ("@cases(x, x<1; 3)", "0", "2", 3.0),
        ("x sin(1/x)", "0", "1", f64::INFINITY),
        ("sin(1/x)", "0", "1", f64::INFINITY),
        ("1/x", "0", "1", f64::INFINITY),
        (ONE_Q, "0", "1", f64::INFINITY),
        ("atan(x)", "-∞", "∞", std::f64::consts::PI),
        ("sin(x)", "0", "∞", f64::INFINITY),
        ("floor(x)", "0", "1000", 1000.0),
    ];
    for (f, a, b, want) in table {
        close(&[&v(f, a, b)], *want);
    }
    // x² sin(1/x) は有限: 山と谷の高さの和を、式を使わずに足したもの
    let g = |x: f64| x * x * (1.0 / x).sin();
    let steps = 4_000_000;
    let at = |k: usize| 1.0 / (1.0 + 4000.0 * k as f64 / steps as f64);
    let want: f64 = (0..steps).map(|k| (g(at(k)) - g(at(k + 1))).abs()).sum();
    let (got, kind) = read(&[&v("x^(2) sin(1/x)", "0", "1")]);
    assert!((got - want).abs() < 1e-3 && kind.contains("数値で確かめました"), "{got} {want} {kind}");
    // 正の変動・負の変動: x² の [−1, 2] は上がり 4・下がり 1
    close(&["@posvar(x^(2),-1,2)"], 4.0);
    close(&["@negvar(x^(2),-1,2)"], 1.0);
    close(&["f(x)=x^(2)", "P_(-1)^(2)(f)"], 4.0);
    close(&["f(x)=x^(2)", "N_(-1)^(2)(f)"], 1.0);
    // 書き方の違い
    close(&["f(x)=x^(2)", "V_(-1)^(2)(f)"], 5.0);
    close(&["V_0^(2 pi)( sin )"], 4.0);
    close(&["V_0^(3)( floor(x))"], 3.0);
    assert!(error(&["f(x)=x^(2)", "V_2^(1)(f)"]).contains("小さいほう"));
}

#[test]
fn variation_has_exact_values_and_a_curve() {
    assert_eq!(exact(&["V_0^(2 pi)( sin )"]), "4");
    assert_eq!(exact(&["@variation(x-x^(2),0,1)"]), "\\frac{1}{2}");
    assert_eq!(exact(&["@variation(sqrt(x),0,2)"]), "\\sqrt{2}");
    // V_0^x(sin): π/2 まで sin x、そこから 2 − sin x
    let y = Sheet::new(&["y=V_0^(x)( sin )"]).graph(0, &[0.0, 1.0, 2.0, -1.0]);
    let want = [0.0, 1f64.sin(), 2.0 - 2f64.sin()];
    assert!(y.iter().zip(want).all(|(a, b)| (a - b).abs() < 1e-12) && y[3].is_nan(), "{y:?}");
    // 跳びの所の値: V_0^x(⌊x⌋) = ⌊x⌋
    assert_eq!(Sheet::new(&["y=V_0^(x)( floor(x))"]).graph(0, &[0.0, 0.5, 1.0, 2.5]), [0.0, 0.0, 1.0, 2.0]);
}

#[test]
fn stieltjes_integrals() {
    let s = |f: &str, g: &str, a: &str, b: &str| format!("@stieltjes(x,{a},{b})({f},{g})");
    let table: &[(&str, &str, &str, &str, f64)] = &[
        ("x", "x^(2)", "0", "1", 2.0 / 3.0),
        ("x", "floor(x)", "0", "2", 3.0),
        ("x", "floor(x)", "0", "100", 5050.0),
        ("1", "x^(3)", "1", "2", 7.0),
        // なめらかな所と跳び: ∫_0^2 x dx + 1 の跳び（1·1）+ 2 の跳び（2·1）
        ("x", "x+floor(x)", "0", "2", 5.0),
        // f が跳ぶ所で g がなめらか: ∫_1^2 1 dx
        ("floor(x)", "x", "0", "2", 1.0),
        // 1 点だけ高い g: 上がって下がるので 0
        ("x", "@cases(5, x=1; 0)", "0", "2", 0.0),
        // 左の端の跳び: g(0+) − g(0) = 1
        ("cos(x)", "ceil(x)", "0", "1", 1.0),
        ("x", "x^(2)", "1", "0", -2.0 / 3.0),
    ];
    for (f, g, a, b, want) in table {
        close(&[&s(f, g, a, b)], *want);
    }
    close(&["f(x)=x", "g(x)=floor(x)", "@int(g,0,2)(f)"], 3.0);
    // 同じ所で跳ぶ・どこでも不連続
    let e = error(&["f(x)=floor(x)", "@stieltjes(x,0,2)(f(x),floor(x))"]);
    assert!(e.contains("値がありません") && e.contains("同じ x = 1"), "{e}");
    assert!(error(&[&s(ONE_Q, "x", "0", "1")]).contains("値がありません"));
    close(&[&s(ONE_Q, "3", "0", "1")], 0.0);
    assert_eq!(exact(&[&s("x", "x^(2)", "0", "1")]), "\\frac{2}{3}");
    assert_eq!(exact(&[&s("x", "floor(x)", "0", "2")]), "3");
}

#[test]
fn upper_and_lower_stieltjes_integrals() {
    let up = |f: &str, g: &str| format!("@upint(x,0,2)({f},{g})");
    let low = |f: &str, g: &str| format!("@lowint(x,0,2)({f},{g})");
    close(&[&up("x", "floor(x)")], 3.0);
    close(&[&low("x", "floor(x)")], 3.0);
    // ⌊x⌋ d⌊x⌋: 1 では左から 0・点で 1（跳びは左側）→ 上 1・下 0、2 では上 2・下 1
    close(&[&up("floor(x)", "floor(x)")], 3.0);
    close(&[&low("floor(x)", "floor(x)")], 1.0);
    // 1_ℚ d(x²)
    close(&[&up(ONE_Q, "x^(2)")], 4.0);
    close(&[&low(ONE_Q, "x^(2)")], 0.0);
    let (_, kind) = read(&[&up("floor(x)", "floor(x)")]);
    assert!(kind.contains("差 2"), "{kind}");
    assert!(error(&[&up("x", "-x")]).contains("g が増えるとき"));
    close(&["f(x)=x", "g(x)=x^(2)", "@upint(g,0,1)(f)"], 2.0 / 3.0);
}

#[test]
fn sliders_and_moving_ends() {
    set_fixed_timing(true);
    let at = |rows: &[&str], name: &str, v: f64, k: usize, xs: &[f64]| Sheet::new(rows).param(name, v).graph(k, xs);
    assert!((at(&["y=@upint(x,0,a)(x)"], "a", 3.0, 0, &[0.0])[0] - 4.5).abs() < 1e-12);
    // 端が動く: 上積分 ∫_0^x 1_ℚ = x、下積分は 0
    let y = Sheet::new(&[&format!("y=@upint(t,0,x)(@indicator( @cases(1, t∈ℚ; 0) ))")]).graph(0, &[1.0, 2.5]);
    assert!((y[0] - 1.0).abs() < 1e-12 && (y[1] - 2.5).abs() < 1e-12, "{y:?}");
}

#[test]
fn errors_say_why() {
    assert!(error(&[&upper("sqrt(x)", "-1", "1")]).contains("値の無い"));
    assert!(error(&["@upint(x,0,∞)(e^(-x))"]).contains("有界な区間"));
    assert!(error(&["@upint(x,0,1)(q x)"]).contains('q'));
}

#[test]
fn usual_readings_stay() {
    set_fixed_timing(true);
    let at = |t: &str, name: &str| Sheet::new(&[t]).param(name, 2.0).graph(0, &[0.0])[0];
    // ふつうの ∫・スライダー ω・V・P・N
    assert!((value(&["@int(x,0,1)(x^(2))"]) - 1.0 / 3.0).abs() < 1e-12);
    assert_eq!(at("y={omega} (3)", "omega"), 6.0);
    assert_eq!(at("y=V(3)", "V"), 6.0);
    assert_eq!(at("y=V_0^(2)(1+1)", "V0"), 8.0);
    assert_eq!(at("y=V_0^(2)(x+1)", "V0"), 4.0);
    assert_eq!(at("y=P_0^(2)(1+1)", "P0"), 8.0);
    assert_eq!(at("y=N_0^(2)", "N0"), 4.0);
    // 自分で決めた関数 V・P
    assert_eq!(Sheet::new(&["V(x)=x+1", "y=V(2)"]).graph(1, &[0.0]), [3.0]);
    assert_eq!(Sheet::new(&["P(x)=x+1", "y=P(2)^(2)"]).graph(1, &[0.0]), [9.0]);
}

// ---------------------------------------------------------------------------
// 絵
// ---------------------------------------------------------------------------

/// 塗った三角形の面積の合計（2D）
fn area(layer: &graph_core::scene::Layer, from: usize, count: usize) -> f64 {
    let p = view::points(layer);
    p[from..from + count].chunks_exact(3).map(|t| 0.5 * ((t[1][0] - t[0][0]) * (t[2][1] - t[0][1]) - (t[2][0] - t[0][0]) * (t[1][1] - t[0][1])).abs()).sum()
}

#[test]
fn bands_close_for_an_integrable_function() {
    set_fixed_timing(true);
    let s = Sheet::new(&["f(x)=x^(2)", &upper("f(x)", "0", "1")]).over(1);
    let frames = s.frames.as_ref().unwrap();
    assert_eq!(frames.times, [1.0, 2.0, 4.0, 8.0, 16.0, 32.0, 64.0, 128.0]);
    // 4 等分: 下の和 0.21875・上の和 0.46875、帯の面積は差の 1/n
    assert_eq!(frames.texts[2], "4 等分: 下の和 0.21875 ≤ 上の和 0.46875");
    let shown = &frames.tracks[1].data;
    for (k, n) in frames.times.iter().enumerate() {
        let gap = area(&s.fills[1], shown[2 * k] as usize, shown[2 * k + 1] as usize);
        assert!((gap - 1.0 / n).abs() < 1e-9, "{n}: {gap}");
    }
    assert_eq!(s.graphs[0].series[0].ys[2], 0.46875);
    // 閉じない: x·1_ℚ の帯は、上の和（1/2 + 1/(2n)）のまま
    let s = Sheet::new(&[&upper(&format!("x {ONE_Q}"), "0", "1")]).over(0);
    let shown = &s.frames.as_ref().unwrap().tracks[1].data;
    let last = area(&s.fills[1], shown[14] as usize, shown[15] as usize);
    assert!((last - 0.5 - 0.5 / 128.0).abs() < 1e-9, "{last}");
    // ⚙ で片方だけ
    let s = Sheet::new(&[&upper("x^(2)", "0", "1")]).set("bands", "upper").over(0);
    assert_eq!((s.fills.len(), s.fills[0].name.as_str()), (1, "上の和"));
}

#[test]
fn variation_is_drawn_in_two_colors() {
    set_fixed_timing(true);
    let s = Sheet::new(&["V_0^(2 pi)( sin )"]).over(0);
    assert_eq!(s.lines.iter().map(|l| (l.name.as_str(), l.tone)).collect::<Vec<_>>(), [("上がり", 1), ("下がり", 2)]);
    // 合計の曲線は、0 から 4 まで減らない
    let s = Sheet::new(&["V_0^(2 pi)( sin )"]).set("path", "curve").over(0);
    let ys: Vec<f64> = view::points(&s.lines[0]).iter().map(|p| p[1]).filter(|v| v.is_finite()).collect();
    assert!(ys.windows(2).all(|w| w[1] >= w[0] - 1e-12) && ys[0].abs() < 1e-12 && (ys[ys.len() - 1] - 4.0).abs() < 1e-12);
}

#[test]
fn stieltjes_area_is_the_value() {
    set_fixed_timing(true);
    // x d⌊x⌋ の [0, 2]: 幅 1・高さ 1 と 2 の四角
    let s = Sheet::new(&["@stieltjes(x,0,2)(x,floor(x))"]).over(0);
    let total: f64 = s.fills.iter().map(|l| area(l, 0, l.len())).sum();
    assert!((total - 3.0).abs() < 1e-9, "{total}");
    let s = Sheet::new(&["@stieltjes(x,0,1)(x,x^(2))"]).over(0);
    let total: f64 = s.fills.iter().map(|l| area(l, 0, l.len())).sum();
    assert!((total - 2.0 / 3.0).abs() < 1e-4, "{total}");
}

#[test]
fn oscillation_curve_marks_the_jumps() {
    set_fixed_timing(true);
    let mut s = Sheet::new(&["f(x)=floor(x)", "y={omega}_(f)(x)"]);
    s.view = [-2.5, 2.5, -1.0, 2.0, -1.0, 1.0];
    let s = s.over(1);
    assert_eq!(view::points(&s.points[0]), (-2..=2).map(|k| [k as f64, 1.0, 0.0]).collect::<Vec<_>>());
    // 値が無いときは、絵も無い
    let s = Sheet::new(&["f(x)=floor(x)", "@stieltjes(x,0,2)(f(x),floor(x))"]);
    assert!(s.read(1).is_err());
}

#[test]
fn value_rows_are_named() {
    set_fixed_timing(true);
    let kind = |t: &str| Sheet::new(&["f(x)=floor(x)", t]).kind(1);
    assert!(kind("@upint(x,0,1)(x)").starts_with("上積分の値"), "{}", kind("@upint(x,0,1)(x)"));
    assert!(kind("V_0^(3)(f)").starts_with("全変動の値"));
    // 曲線・ほかの値と組み合わせた行は、今までの説明
    assert!(!kind("y={omega}_(f)(x)").contains("値"));
    assert!(!kind("@upint(x,0,1)(x)+1").starts_with("上積分"));
}
