//! 定義で書いたフーリエ変換 $F(\xi)=\int_{-\infty}^\infty f(x)e^{-2\pi ix\xi}dx$（文書 36 の RG3）。答えは手計算:
//! ガウス $e^{-\pi x^2}\to e^{-\pi\xi^2}$、片側の指数 $e^{-x}\ (x>0)\to\frac{1}{1+2\pi i\xi}$、
//! 箱 $\mathbf 1_{|x|<1/2}\to\frac{\sin\pi\xi}{\pi\xi}$、三角 $\max(1-|x|,0)\to\left(\frac{\sin\pi\xi}{\pi\xi}\right)^2$

use graph_core::equation::{eval_constant, Plot, Space};
use graph_core::eval::Params;

const PI: f64 = std::f64::consts::PI;

/// 定義の行 `defs` のもとでの、式の値
fn value(defs: &str, row: &str) -> f64 {
    let mut own = [row.to_string()];
    let _d = graph_core::generic::install(defs, &mut own, &Params::new()).unwrap();
    eval_constant(&own[0]).unwrap_or_else(|e| panic!("{row}: {e}"))
}

/// `y = f(x)` の行の、x の並びでの値
fn graph(defs: &str, row: &str, xs: &[f64]) -> Vec<f64> {
    let mut own = [row.to_string()];
    let _d = graph_core::generic::install(defs, &mut own, &Params::new()).unwrap();
    let look = graph_core::views::look(&own[0], &Params::new(), &Space::standard(), [-5.0, 5.0, -5.0, 5.0, -5.0, 5.0], true, "").unwrap_or_else(|e| panic!("{row}: {e}"));
    let Plot::Explicit { axis: 1, prog, .. } = look.plot else { panic!("{row}: {}", look.kind) };
    let mut out = vec![0.0; xs.len()];
    prog.eval_batch_real(&[xs, &vec![0.0; xs.len()]], &mut out);
    out
}

fn sinc(x: f64) -> f64 {
    if x == 0.0 { 1.0 } else { (PI * x).sin() / (PI * x) }
}

const GAUSS: &str = "F( {xi} )= @int(x,-∞,∞)(e^(- pi x^(2))e^(-2 pi ix {xi}))";
const ONE_SIDED: &str = "F( {xi} )= @int(x,0,∞)(e^(-x)e^(-2 pi ix {xi}))";
const BOX: &str = "f(x)= @cases(1, abs(x)<((1)/(2)); 0)\nF( {xi} )= @int(x,-∞,∞)(f(x)e^(-2 pi ix {xi}))";
const TRIANGLE: &str = "F( {xi} )= @int(x,-∞,∞)( max (1- abs(x),0)e^(-2 pi ix {xi}))";

#[track_caller]
fn close(got: f64, want: f64, what: &str) {
    assert!((got - want).abs() < 1e-10, "{what}: {got}（正解 {want}）");
}

#[test]
fn numbers() {
    for xi in [0.0, 0.25, 1.0, -1.0, 2.0, 3.5] {
        let at = |defs: &str| (value(defs, &format!("Re(F({xi}))")), value(defs, &format!("Im(F({xi}))")));
        let real = [(GAUSS, (-PI * xi * xi).exp()), (BOX, sinc(xi)), (TRIANGLE, sinc(xi).powi(2))];
        for (defs, want) in real {
            let (re, im) = at(defs);
            close(re, want, &format!("{defs} の Re F({xi})"));
            // 偶関数の変換は実数: 虚部はちょうど 0
            assert_eq!(im, 0.0, "{defs} の Im F({xi})");
        }
        let w = 2.0 * PI * xi;
        let (re, im) = at(ONE_SIDED);
        close(re, 1.0 / (1.0 + w * w), "片側の指数の実部");
        close(im, -w / (1.0 + w * w), "片側の指数の虚部");
    }
    close(value(GAUSS, "F(1)"), (-PI).exp(), "F(1)");
    // 定義を通さずに、数を書いた積分
    close(value("", "@int(x,-∞,∞)(e^(- pi x^(2))e^(-2 pi ix))"), (-PI).exp(), "じかに書いた積分");
    // 角周波数の書き方（e^{-iωx}）と、ずらした山（位相だけ変わる）
    close(value("G( {omega} )= @int(t,-∞,∞)(e^(-t^(2))e^(-i {omega} t))", "G(2)"), PI.sqrt() * (-1f64).exp(), "e^{-t²} の G(2)");
    close(value("H(k)= @int(x,-∞,∞)(e^(- pi (x-1)^(2))e^(-2 pi ixk))", "abs(H(1))"), (-PI).exp(), "ずらした山の |H(1)|");
}

#[test]
fn graphs() {
    let xs = [-2.0, -0.7, 0.0, 0.3, 1.0, 2.5];
    for (k, x) in xs.iter().enumerate() {
        close(graph(GAUSS, "y=F(x)", &xs)[k], (-PI * x * x).exp(), "ガウスの y = F(x)");
        close(graph(ONE_SIDED, "y= abs(F(x))", &xs)[k], (1.0 + (2.0 * PI * x).powi(2)).powf(-0.5), "片側の指数の |F(x)|");
        close(graph(TRIANGLE, "y= Re (F(x))", &xs)[k], sinc(*x).powi(2), "三角の Re F(x)");
        close(graph(BOX, "y=F(x)", &xs)[k], sinc(*x), "箱の y = F(x)");
    }
}

/// 収束しない積分・範囲の途中で値の無い中身には、値を出さない
#[test]
fn no_value_without_convergence() {
    for (defs, row) in [
        ("F( {xi} )= @int(x,-∞,∞)(e^(-2 pi ix {xi}))", "Re(F(1))"),
        ("F( {xi} )= @int(x,-∞,∞)(e^(x)e^(-2 pi ix {xi}))", "Re(F(1))"),
        ("F( {xi} )= @int(x,-∞,∞)(((e^(-2 pi ix {xi}))/(x)))", "Im(F(1))"),
    ] {
        let mut own = [row.to_string()];
        let _d = graph_core::generic::install(defs, &mut own, &Params::new()).unwrap();
        assert!(eval_constant(&own[0]).map_or(true, |v| v.is_nan()), "{defs}: {:?}", eval_constant(&own[0]));
    }
}
