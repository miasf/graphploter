//! 次元が文字の箱の上の積分 $\int_{[a,b]^n}f(x)\,dx$（expand/boxes.rs）。答えは手計算。1 変数ずつに分かれる式と、分かれない式を対に置く。

#[path = "common/sets.rs"]
mod sets;

use graph_core::equation::{eval_constant_with, Plot};
use graph_core::eval::Params;
use graph_core::exact::Outcome;
use sets::Sets;

fn params(sliders: &[(&str, f64)]) -> Params {
    sliders.iter().map(|(n, v)| (n.to_string(), (*v).into())).collect()
}

fn value(row: &str, sliders: &[(&str, f64)]) -> Result<f64, String> {
    graph_core::definitions("");
    eval_constant_with(row, &params(sliders)).map(|v| v.0)
}

#[track_caller]
fn near(row: &str, sliders: &[(&str, f64)], want: f64) {
    let got = value(row, sliders).unwrap_or_else(|e| panic!("{row}: {e}"));
    assert!((got - want).abs() <= 1e-10 * want.abs().max(1.0), "{row} {sliders:?}: {got} ≠ {want}");
}

#[track_caller]
fn exact(row: &str, sliders: &[(&str, f64)], want: &str) {
    graph_core::definitions("");
    let r = graph_core::exact::evaluate(row, &params(sliders));
    assert!(matches!(r.outcome, Outcome::Found(_)), "{row}: 見つからない");
    assert_eq!(r.latex, want, "{row}");
}

#[test]
fn products_split_into_one_variable() {
    let row = "@boxint(x;0;1;n)(@prod(i,1,n) (1+x_(i)))";
    for n in [0.0, 1.0, 2.0, 3.0, 10.0, 100.0] {
        near(row, &[("n", n)], 1.5f64.powf(n));
    }
    // 名前・端・番号の文字・係数を変えて
    near("@boxint(y;0;2;m)(@prod(k,1,m) y_(k))", &[("m", 5.0)], 32.0);
    near("@boxint(x;-1;1;n)(@prod(i,1,n) x_(i)^(2))", &[("n", 4.0)], (2.0f64 / 3.0).powi(4));
    // 番号の入った因子: Π (2 + 2i) = 4 · 6 · 8
    near("@boxint(x;0;a;n)(@prod(i,1,n) (1+i x_(i)))", &[("n", 3.0), ("a", 2.0)], 192.0);
    // 指数の和は積に: π^{n/2}・(1 − 1/e)^n
    near("@boxint(x;-∞;∞;n)(e^(- @sum(i,1,n) x_(i)^(2)))", &[("n", 4.0)], std::f64::consts::PI.powi(2));
    near("@boxint(x;0;1;n)(exp(- @sum(i,1,n) x_(i)))", &[("n", 30.0)], (1.0 - (-1.0f64).exp()).powi(30));
    // 割り算: ∫ x/(1 + y) = (1/2) ln 2
    near("@boxint(x;0;1;2)(((x_1)/(1+x_2)))", &[], 0.5 * 2.0f64.ln());
    near("@boxint(x;0;1;2)(@prod(i,1,2) (1+x_(i)))", &[], 2.25);
    exact(row, &[("n", 3.0)], r"\frac{27}{8}");
    exact("@boxint(x;0;1;2)(@prod(i,1,2) (1+x_(i)))", &[], r"\frac{9}{4}");
}

#[test]
fn sums_split_term_by_term() {
    for n in [1.0, 2.0, 7.0, 100.0] {
        near("@boxint(x;0;1;n)(@sum(i,1,n) x_(i)^(2))", &[("n", n)], n / 3.0);
        // (Σx)²: 平均 n/2・分散 n/12
        near("@boxint(x;0;1;n)(( @sum(i,1,n) x_(i))^(2))", &[("n", n)], n * n / 4.0 + n / 12.0);
    }
    // 使わない変数の分は幅を掛ける
    near("@boxint(x;0;2;n)(x_1)", &[("n", 3.0)], 2.0 * 4.0);
    near("@boxint(x;0;2;n)(3)", &[("n", 3.0)], 24.0);
    // 分かれない積 x_1 x_2 + x_2 x_3 と、べきの積
    near("@boxint(x;0;1;3)(x_1x_2+x_2x_3)", &[], 0.5);
    near("@boxint(x;0;1;2)(x_1(x_1+x_2))", &[], 1.0 / 3.0 + 0.25);
    // (Σx)³: E[S³] = μ³ + 3μσ² （対称なので 3 次の中心の積率は 0）
    near("@boxint(x;0;1;n)(( @sum(i,1,n) x_(i))^(3))", &[("n", 4.0)], 8.0 + 3.0 * 2.0 / 3.0);
    // 係数の違う和の 2 乗: Σ i² /12 + (Σ i/2)²
    near("@boxint(x;0;1;n)(( @sum(i,1,n) i x_(i))^(2))", &[("n", 5.0)], 55.0 / 12.0 + 7.5 * 7.5);
    // 重みつき: ∫ (x + y)² e^{−x²−y²} = π
    near("@boxint(x;-∞;∞;2)((x_1+x_2)^(2)e^(-x_1^(2)-x_2^(2)))", &[], std::f64::consts::PI);
    // |x|² は成分の 2 乗の和
    near("@boxint(x;0;1;n)(abs(x)^(2))", &[("n", 4.0)], 4.0 / 3.0);
    exact("@boxint(x;0;1;n)(@sum(i,1,n) x_(i)^(2))", &[("n", 100.0)], r"\frac{100}{3}");
}

/// 1 変数ずつに分かれない式は、残った変数だけの重積分
#[test]
fn what_does_not_split_is_a_multiple_integral() {
    // ∫∫ 1/(1 + x + y) = 3 ln 3 − 4 ln 2
    near("@boxint(x;0;1;2)(((1)/(1+x_1+x_2)))", &[], 3.0 * 3.0f64.ln() - 4.0 * 2.0f64.ln());
    // 使う変数だけの重積分に、残りの幅を掛ける
    near("@boxint(x;0;2;n)(((1)/(1+x_1+x_2)))", &[("n", 5.0)], 8.0 * (5.0 * 5.0f64.ln() - 6.0 * 3.0f64.ln()));
    // 単位正方形の点の、原点からの距離の平均 (√2 + ln(1 + √2))/3
    let v = value("@boxint(x;0;1;n)(sqrt(@sum(i,1,n) x_(i)^(2)))", &[("n", 2.0)]).unwrap();
    assert!((v - (2.0f64.sqrt() + (1.0 + 2.0f64.sqrt()).ln()) / 3.0).abs() < 1e-8, "{v}");
}

/// 次元の高い、分かれない積分は乱数の点での近似で、そう書く。分かれる積分は、次元によらず正確
#[test]
fn high_dimensions() {
    // Σ x_i² の平均 n/3 のまわりに集まる: E|x| は √(n/3) より少し小さい（E[S]=20/3、Var[S]=20·4/45 → √(20/3) − Var/(8 (20/3)^{3/2})）
    let row = "@boxint(x;0;1;n)(sqrt(@sum(i,1,n) x_(i)^(2)))";
    let mean = 20.0f64 / 3.0;
    let v = value(row, &[("n", 20.0)]).unwrap();
    assert!((v - (mean.sqrt() - 80.0 / 45.0 / (8.0 * mean.powf(1.5)))).abs() < 5e-3, "{v}");
    let notes = Sets::new().slider("n", 20.0).read(&format!("(0,{row})")).unwrap();
    assert!(notes.contains("近似") && notes.contains('±'), "{notes}");
    // 厳密値とは言わない
    graph_core::definitions("");
    assert!(!matches!(graph_core::exact::evaluate(row, &params(&[("n", 20.0)])).outcome, Outcome::Found(_)));
    near("@boxint(x;0;1;n)(@sum(i,1,n) x_(i)^(2))", &[("n", 100_000.0)], 100_000.0 / 3.0);
    near("@boxint(x;0;1;n)(@prod(i,1,n) (2x_(i)))", &[("n", 100_000.0)], 1.0);
}

#[test]
fn functions_and_sequences() {
    let s = Sets::new().def("f(x)= @prod(i,1,n) (1+x_(i))").def("I_(n)= @boxint(x;0;1;n)(f(x))");
    // 数列の点 (n, (3/2)^n)
    match s.plot("I_(n)= @boxint(x;0;1;n)(f(x))").unwrap() {
        Plot::Points { points, .. } => {
            for p in points.iter().filter(|p| p[0] <= 5.0) {
                assert!((p[1] - 1.5f64.powf(p[0])).abs() < 1e-9, "{p:?}");
            }
            assert!(points.iter().any(|p| p[0] == 3.0));
        }
        p => panic!("{}", p.kind_label()),
    }
    // ほかの関数の中・2 つの引数・スライダーと一緒に
    let sliders = params(&[("n", 3.0)]);
    let at = |e: &str| {
        let mut rows = [format!("@boxint(x;0;1;n)({e})")];
        let _defs = graph_core::generic::install("f(x)= @prod(i,1,n) (1+x_(i))\ng(x)=2f(x)+x_1\nh(x,c)=c @sum(i,1,n) x_(i)", &mut rows, &sliders).unwrap();
        eval_constant_with(&rows[0], &sliders).unwrap_or_else(|m| panic!("{e}: {m}")).0
    };
    assert!((at("f(x)") - 3.375).abs() < 1e-12);
    assert!((at("g(x)") - 7.25).abs() < 1e-12);
    assert!((at("h(x,4)") - 6.0).abs() < 1e-12);
    assert!((at("f(x)^(2)") - (7.0f64 / 3.0).powi(3)).abs() < 1e-12);
}

#[test]
fn refusals_say_what_is_missing() {
    let e = |row: &str, s: &[(&str, f64)]| value(row, s).unwrap_err();
    assert!(e("@boxint(x;0;1;2)(x_3)", &[]).contains("x_3 はありません"));
    assert!(e("@boxint(x;0;1;n)(@prod(i,1,n) x_(i))", &[]).contains("'n'"));
    assert!(e("@boxint(x;0;1;n)(x_1)", &[("n", 2.5)]).contains("整数"));
    assert!(e("@boxint(x;0;1;n)(x_1)", &[("n", -1.0)]).contains("0 以上"));
    assert!(e("@boxint(x;0;1;n)(x)", &[("n", 2.0)]).contains("数にしてください"));
    // 積分しない変数の幅が無限
    assert!(e("@boxint(x;-∞;∞;n)(e^(-x_1^(2)))", &[("n", 2.0)]).contains("有限になりません"));
}
