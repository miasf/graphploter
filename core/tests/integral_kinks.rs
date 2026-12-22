//! 折れ目・跳びのある関数の、座標を含む積分（#378）。$y = \int_0^x \max(0, s-1)\,ds$・$y = \int_0^1 \mathbf 1_{[0,x]}(f(s))\,ds$ など。
//! 正しい値は、手で分かる式（閉じた形）と比べる。

use graph_core::eval::{Params, Program};
use graph_core::{definitions, expand, plot};
use std::f64::consts::PI;

fn expanded(src: &str) -> graph_core::parser::Expr {
    let params = Params::new();
    let _d = expand::install(expand::Defs::parse("", &params));
    let e = graph_core::parser::parse(src).unwrap_or_else(|e| panic!("{src}: {e}"));
    expand::expand(&e, &params).unwrap_or_else(|e| panic!("{src}: {e}"))
}

/// 式を (x, y) の関数として展開・命令列にした値（実数でなければ NaN）
fn values2(src: &str, xs: &[f64], ys: &[f64]) -> Vec<f64> {
    let p = Program::compile_with(&expanded(src), &["x", "y"], &Params::new()).unwrap_or_else(|e| panic!("{src}: {e}"));
    let mut out = vec![num_complex::Complex64::new(0.0, 0.0); xs.len()];
    p.eval_batch(&[xs, ys], &mut out);
    out.iter().map(|c| if c.im == 0.0 { c.re } else { f64::NAN }).collect()
}

fn values(src: &str, xs: &[f64]) -> Vec<f64> {
    values2(src, xs, &vec![0.0; xs.len()])
}

fn grid(lo: f64, hi: f64, n: usize) -> Vec<f64> {
    (0..=n).map(|k| lo + (hi - lo) * k as f64 / n as f64).collect()
}

/// どの x でも値が出て、閉じた形と `tol`（相対と絶対）で合う
fn check(src: &str, xs: &[f64], tol: f64, want: &dyn Fn(f64) -> f64) {
    let bad: Vec<String> = xs
        .iter()
        .zip(values(src, xs))
        .filter(|&(&x, v)| !((v - want(x)).abs() <= tol * (1.0 + want(x).abs())))
        .map(|(&x, v)| format!("x = {x}: {v}（正しくは {}）", want(x)))
        .collect();
    assert!(bad.is_empty(), "{src}: {} / {} 点が違う。{}", bad.len(), xs.len(), bad[..bad.len().min(5)].join("、"));
}

/// $\int_0^x \max(\sin s, 0)\,ds$
fn half_wave(x: f64) -> f64 {
    let n = (x / (2.0 * PI)).floor();
    let r = x - 2.0 * PI * n;
    2.0 * n + if r < PI { 1.0 - r.cos() } else { 2.0 }
}

/// 折れ目が 1 次式の max・min
#[test]
fn max_and_min_of_linear_forms() {
    let xs = grid(-10.0, 10.0, 401);
    check("@int(s,0,x) max(0,s-1)", &xs, 1e-10, &|x| if x > 1.0 { (x - 1.0).powi(2) / 2.0 } else { 0.0 });
    check("@int(s,0,x) min(s,1)", &xs, 1e-10, &|x| if x > 1.0 { x - 0.5 } else { x * x / 2.0 });
    check("@int(s,x,3) max(0,s-1)", &xs, 1e-10, &|x| 2.0 - if x > 1.0 { (x - 1.0).powi(2) / 2.0 } else { 0.0 });
    check("@int(s,0,1) max(s,x)", &xs, 1e-10, &|x| {
        if x <= 0.0 { 0.5 } else if x >= 1.0 { x } else { (1.0 + x * x) / 2.0 }
    });
    // 3 つの max・遠い x
    let hat = |x: f64| if x < 1.0 { x } else if x < 2.0 { 1.0 + (x * x - 1.0) / 2.0 } else { 2.5 + 2.0 * (x - 2.0) };
    check("@int(s,0,x) max(1,min(s,2))", &xs, 1e-10, &hat);
    check("@int(s,0,x) max(0,s-1)", &[1e3, 12345.6], 1e-10, &|x| (x - 1.0).powi(2) / 2.0);
}

/// 指示関数の中が 1 次式でないもの（値の分布関数 $\int_0^1 \mathbf 1_{[0,x]}(f(s))\,ds$）
#[test]
fn distribution_of_a_function() {
    let xs = grid(-0.5, 1.5, 400);
    let clamp = |x: f64| x.clamp(0.0, 1.0);
    check("@int(s,0,1) @indicator(@cases(1,0<=s^2<=x;0))", &xs, 1e-10, &|x| clamp(x).sqrt());
    check("@int(s,0,1) @indicator(@cases(1,0<=4s(1-s)<=x;0))", &xs, 1e-10, &|x| 1.0 - (1.0 - clamp(x)).sqrt());
    check("@int(s,0,1) @indicator(@cases(1,0<=sin(2π s)<=x;0))", &xs, 1e-10, &|x| if x < 0.0 { 0.0 } else { clamp(x).asin() / PI });
    check("@int(s,0,1) @indicator(@cases(1,e^s<=x;0))", &grid(0.5, 3.2, 300), 1e-10, &|x| if x < 1.0 { 0.0 } else { x.ln().min(1.0) });
    check("@int(s,0,1) @indicator(@cases(1,abs(s-1/2)<=x;0))", &xs, 1e-10, &|x| (2.0 * x).clamp(0.0, 1.0));
    // 解けない f: s + sin(s) ≤ x の長さ t は t + sin t = x
    let ts = grid(0.05, 0.95, 60);
    let at: Vec<f64> = ts.iter().map(|t| t + t.sin()).collect();
    for ((t, x), v) in ts.iter().zip(&at).zip(values("@int(s,0,1) @indicator(@cases(1,s+sin(s)<=x;0))", &at)) {
        assert!((v - t).abs() < 1e-10, "x = {x}: {v}（正しくは {t}）");
    }
    // 頂点のすぐ下（根の組が標本の間に入る）でも、欠けた長さを黙って落とさない
    let near: Vec<f64> = (2..14).map(|k| 1.0 - 10f64.powi(-k)).collect();
    check("@int(s,0,1) @indicator(@cases(1,4s(1-s)<=x;0))", &near, 1e-10, &|x| 1.0 - (1.0 - x).sqrt());
}

/// 中身がたくさん振動する分布: $\sin(200\pi s)$・$\sin(2000\pi s)$ の値が x 以下の長さは $\frac12 + \frac{\arcsin x}{\pi}$。
/// 粗い標本では根を見落とすので、値が出るなら正しいこと（出せないなら NaN）を確かめる
#[test]
fn oscillating_functions_are_never_silently_wrong() {
    let xs = grid(-0.99, 0.99, 40);
    let want = |x: f64| 0.5 + x.asin() / PI;
    check("@int(s,0,1) @cases(1,sin(200π s)<=x;0)", &xs, 1e-9, &want);
    for src in ["@int(s,0,1) @cases(1,sin(2000π s)<=x;0)", "@int(s,0,1) @cases(1,sin(100000π s)<=x;0)"] {
        for (&x, v) in xs.iter().zip(values(src, &xs)) {
            assert!(v.is_nan() || (v - want(x)).abs() < 1e-8, "{src}（x = {x}）: {v}（正しくは {}）", want(x));
        }
    }
}

/// 折れ目がたくさんある・床関数・場合分け・動く 2 次式の跳び
#[test]
fn many_kinks_floor_and_cases() {
    let xs = grid(-20.0, 20.0, 401);
    check("@int(s,0,x) max(sin(s),0)", &xs, 1e-10, &half_wave);
    check("@int(s,0,x) abs(sin(s))", &xs, 1e-10, &|x| {
        let n = (x / PI).floor();
        2.0 * n + 1.0 - (x - PI * n).cos()
    });
    check("@int(s,0,x) floor(s)", &xs, 1e-10, &|x| x.floor() * (x - x.floor()) + x.floor() * (x.floor() - 1.0) / 2.0);
    check("@int(s,0,x) mod(s,1)", &xs, 1e-10, &|x| x.floor() / 2.0 + (x - x.floor()).powi(2) / 2.0);
    // round は半整数で跳ぶ: ∫_0^x (s − round s) ds = (x − round x)²/2
    check("@int(s,0,x)(s-round(s))", &xs, 1e-10, &|x| (x - x.round()).powi(2) / 2.0);
    check("@int(s,0,x) @cases(s^2,s<1;2-s,1<=s<2;0)", &xs, 1e-10, &|x| {
        if x < 1.0 { x.powi(3) / 3.0 } else if x < 2.0 { 1.0 / 3.0 + 0.5 - (2.0 - x).powi(2) / 2.0 } else { 5.0 / 6.0 }
    });
    check("@int(s,0,2) sign(s^2-x)", &xs, 1e-10, &|x| 2.0 - 2.0 * x.clamp(0.0, 4.0).sqrt());
    check("@int(s,0,2) floor(x-s)", &xs, 1e-10, &|x| {
        let g = |u: f64| u.floor() * (u - u.floor()) + u.floor() * (u.floor() - 1.0) / 2.0;
        g(x) - g(x - 2.0)
    });
    check("@int(s,0,x) max(0,s^2-1)", &xs, 1e-10, &|x| {
        let g = |u: f64| u.powi(3) / 3.0 - u;
        if x > 1.0 { g(x) + 2.0 / 3.0 } else if x < -1.0 { g(x) - 2.0 / 3.0 } else { 0.0 }
    });
}

/// 半無限の区間: $\int_{-\infty}^x e^{-s}\,$ の形・$\int_0^\infty \lfloor s\rfloor e^{-xs}ds = \frac{1}{x(e^x - 1)}$（x > 0）
#[test]
fn half_infinite_with_jumps() {
    check("@int(s,0,∞)(floor(s) e^(-x s))", &grid(0.5, 5.0, 45), 1e-9, &|x| 1.0 / (x * (x.exp() - 1.0)));
    check("@int(s,-∞,x)(max(0,1-s^2) e^s)", &grid(-4.0, 4.0, 80), 1e-9, &|x| {
        // (1 − s²)e^s の原始関数は (1 + 2s − s² − 2)e^s = −(s − 1)² e^s
        let g = |s: f64| -(s - 1.0).powi(2) * s.exp();
        g(x.clamp(-1.0, 1.0)) - g(-1.0)
    });
}

/// 発散する積分を有限の値にしない（極の両側が打ち消し合わない・跳びと一緒でも）
#[test]
fn divergent_integrals_have_no_value() {
    for src in ["@int(s,1,x)(max(1,s^2)/s)", "@int(s,1,x)(max(1,s^2)/s^2)"] {
        for (x, v) in [-2.0, -1.0, -0.5].iter().zip(values(src, &[-2.0, -1.0, -0.5])) {
            assert!(v.is_nan(), "{src}（x = {x}）: {v}");
        }
        assert!(values(src, &[2.0])[0].is_finite(), "{src}");
    }
    // 端で積分できる特異点は値を出す: ∫_0^x max(1, s²)/√s ds
    check("@int(s,0,x)(max(1,s^2)/sqrt(s))", &grid(0.1, 4.0, 39), 1e-9, &|x| if x < 1.0 { 2.0 * x.sqrt() } else { 2.0 + 0.4 * (x.powf(2.5) - 1.0) });
}

/// 微分: 微分積分学の基本定理（$\frac{d}{dx}\int_0^x f = f(x)$）と、跳びの位置が x で動く積分
#[test]
fn derivatives() {
    let xs = [-3.3, -0.4, 0.3, 0.8, 1.7, 2.6, 4.1];
    check("@diff(x) @int(s,0,x) max(0,s-1)", &xs, 1e-8, &|x| (x - 1.0).max(0.0));
    check("@diff(x) @int(s,0,x) max(sin(s),0)", &xs, 1e-8, &|x| x.sin().max(0.0));
    check("@diff(x) @int(s,0,x) floor(s)", &xs, 1e-8, &|x| x.floor());
    check("@diff(x) @int(s,0,1) @cases(1,s^2<=x;0)", &[0.1, 0.25, 0.7], 1e-4, &|x| 0.5 / x.sqrt());
}

/// 座標が 2 つの積分・積分の変数が座標と同じ名前・もう一度外の積分に入れない形
#[test]
fn two_coordinates_and_shadowed_names() {
    let (mut xs, mut ys) = (Vec::new(), Vec::new());
    for x in grid(-2.0, 2.0, 16) {
        for y in grid(-1.0, 2.0, 12) {
            xs.push(x);
            ys.push(y);
        }
    }
    let src = "@int(s,0,x) max(0,s^2-y)";
    for ((&x, &y), v) in xs.iter().zip(&ys).zip(values2(src, &xs, &ys)) {
        let g = |u: f64| u.powi(3) / 3.0 - y * u;
        let r = y.max(0.0).sqrt();
        let want = if y <= 0.0 { g(x) } else if x.abs() <= r { 0.0 } else { x.signum() * (g(x.abs()) - g(r)) };
        assert!((v - want).abs() < 1e-9, "{src}（{x}, {y}）: {v}（正しくは {want}）");
    }
    check("@int(x,0,x) max(sin(x),0)", &grid(-9.0, 9.0, 36), 1e-10, &half_wave);
}

/// 曲線の (頂点の数, 切れ目の数, 頂点)。x は [lo, hi]
fn curve(src: &str, lo: f64, hi: f64) -> (usize, Vec<[f32; 3]>) {
    graph_core::mesh::set_fixed_timing(true);
    definitions("");
    let m = plot(
        src, &[lo, hi, -2.0, 8.0, -3.0, 3.0], 40, 24, "t", &[0.0, 5.0], "", &[], "", 3, &[0, 1, 2], &[0.0; 3],
        &[f64::NAN; 6], "", &[], 16, &[0.0; 10], &[0.0; 5], 0.0, 0, false, true, 1, false, 1,
    )
    .unwrap_or_else(|_| panic!("{src} が描けない"));
    let pts: Vec<[f32; 3]> = m.positions().chunks_exact(3).map(|p| [p[0], p[1], p[2]]).collect();
    let finite: Vec<bool> = pts.iter().map(|p| p[0].is_finite() && p[1].is_finite()).collect();
    let first = finite.iter().position(|&f| f).unwrap_or_else(|| panic!("{src}: 頂点が無い"));
    let last = finite.iter().rposition(|&f| f).unwrap();
    let breaks = finite[first..=last].iter().filter(|&&f| !f).count();
    (breaks, pts.into_iter().filter(|p| p[0].is_finite() && p[1].is_finite()).collect())
}

/// issue の 2 つの式と仲間の曲線が、表示範囲の全体で切れない
#[test]
fn curves_are_unbroken() {
    let root = |x: f64| x.clamp(0.0, 1.0).sqrt();
    let ramp = |x: f64| if x > 1.0 { (x - 1.0).powi(2) / 2.0 } else { 0.0 };
    let cases: [(&str, f64, f64, &dyn Fn(f64) -> f64); 4] = [
        ("y=@int(s,0,x) max(0,s-1)", -4.0, 4.0, &ramp),
        ("y=@int(s,0,1) @indicator(@cases(1,0<=s^2<=x;0))", -1.0, 2.0, &root),
        ("y=@int(s,0,1) @indicator(@cases(1,0<=4s(1-s)<=x;0))", -1.0, 2.0, &|x| 1.0 - (1.0 - x.clamp(0.0, 1.0)).sqrt()),
        ("y=@int(s,0,x) max(sin(s),0)", -3.0, 12.0, &half_wave),
    ];
    for (src, lo, hi, want) in cases {
        let (breaks, pts) = curve(src, lo, hi);
        let (a, b) = pts.iter().fold((f32::INFINITY, f32::NEG_INFINITY), |(a, b), p| (a.min(p[0]), b.max(p[0])));
        assert_eq!(breaks, 0, "{src}: 切れ目 {breaks}");
        assert!(a <= lo as f32 + 0.01 && b >= hi as f32 - 0.01, "{src}: x が {a}〜{b} だけ");
        for p in &pts {
            let y = want(f64::from(p[0]));
            // 頂点の x は f32 なので、傾きの急な所（√x の 0）はその分ゆるめる
            let slack = (want(f64::from(p[0]) + 1e-6) - want(f64::from(p[0]) - 1e-6)).abs();
            assert!((f64::from(p[1]) - y).abs() < 1e-5 + slack, "{src}: {p:?}（正しくは {y}）");
        }
    }
}

/// 折れ目の無い積分の、展開した式の大きさ（#378 では変わらない。5861・5029・24227 だったのは #376 で端の寄せ方と誤差の余裕の式を短くして減った）
#[test]
fn smooth_integrals_keep_their_size() {
    for (src, before) in [
        ("@int(t,0,x) e^(-t^2)", 5693),
        ("@int(t,0,x) sin(t^2)", 4261),
        ("@int(t,-∞,x) e^(-t^2/2)/sqrt(2π)", 21227),
    ] {
        let n = expanded(src).node_count();
        assert_eq!(n, before, "{src}");
    }
}

/// 描く時間（timing の印。`--no-capture` で数が見える）
#[test]
#[cfg_attr(not(feature = "timing"), ignore = "timing")]
fn kinked_integral_times() {
    for (src, limit) in [
        ("y=@int(t,0,x) e^(-t^2)", 60.0),
        ("y=@int(t,-∞,x) e^(-t^2/2)/sqrt(2π)", 200.0),
        ("y=@int(t,0,x) sin(t^2)", 80.0),
        ("y=@int(s,0,x) abs(s-1)", 300.0),
        ("y=@int(s,0,x) max(0,s-1)", 300.0),
        ("y=@int(s,0,1) @cases(1,0<=s^2<=x;0)", 600.0),
        ("y=@int(s,0,1) @cases(1,sin(20s)<=x;0)", 1500.0),
        ("y=@int(s,0,x) max(sin(s),0)", 1500.0),
        ("y=@int(s,0,x) floor(s)", 1500.0),
    ] {
        let mut ms = f64::INFINITY;
        for _ in 0..5 {
            let t = std::time::Instant::now();
            let _ = curve(src, -10.0, 10.0);
            ms = ms.min(t.elapsed().as_secs_f64() * 1e3);
        }
        eprintln!("{src}: {ms:.1} ms・節 {}", expanded(&src[2..]).node_count());
        assert!(ms <= limit, "{src}: {ms:.1} ms（上限 {limit} ms）");
    }
}

/// 閉じた形の無いもの: 端・座標が数の積分（`eval_constant`。別の道）と比べる。定義した関数の値の分布・細い山と折れ目・広い区間
#[test]
fn agrees_with_the_constant_integral() {
    for (src, xs, tol) in [
        ("@int(s,0,1) @cases(1,s^3-s+cos(5s)<={x};0)", grid(-1.5, 1.5, 30), 1e-9),
        ("@int(s,0,{x})(e^(-(s-5)^2/0.0001) max(0,s^2-24))", grid(4.5, 40.3, 40), 1e-9),
        ("@int(s,-2,2) abs(s^3-{x} s)", grid(-3.0, 5.0, 40), 1e-9),
        ("@int(s,0,3)(min(s^2,{x}) sqrt(s))", grid(-1.0, 10.0, 40), 1e-9),
        ("@int(s,0,{x}) max(ln(s),cos(s))", grid(0.1, 9.0, 40), 1e-9),
        ("@int(s,-∞,∞)(e^(-s^2) floor(s+{x}))", grid(-2.0, 2.0, 16), 1e-9),
        ("@int(s,0,{x}) abs(s^2+1)", grid(-3.0, 3.0, 12), 1e-9),
    ] {
        let vs = values(&src.replace("{x}", "x"), &xs);
        for (&x, v) in xs.iter().zip(vs) {
            let want = graph_core::equation::eval_constant(&src.replace("{x}", &format!("({x})"))).unwrap_or_else(|e| panic!("{src}（{x}）: {e}"));
            assert!((v - want).abs() <= tol * (1.0 + want.abs()), "{src}（x = {x}）: {v}（端が数の積分 {want}）");
        }
    }
}
