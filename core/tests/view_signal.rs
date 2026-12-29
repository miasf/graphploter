//! 畳み込みとスペクトル（文書 25 の FV8）のテスト。中身は `core/src/views/signal.rs`、計算の芯は `core/src/views/signal/pieces.rs`
//! （芯だけのテストはその中）。正解は手計算（閉じた形）か、ここに書き直した別の計算で出す。流すのは
//! `cd core && cargo test --profile fasttest --test view_signal`
#[path = "common/view.rs"]
mod view;

use std::f64::consts::{E, PI};

use graph_core::scene::{Part, Role, Scene, Target};
use view::{points, Sheet};

/// 区間 [a, b] の指示関数の行
fn unit(name: &str, a: &str, b: &str) -> String {
    format!("{name}(x)= @indicator( @cases(1, {a}<=x<={b}; 0) )")
}

const GAUSS: &str = "g(x)=((1)/(sqrt(2 pi)))e^(-((x^(2))/(2)))";
const DECAY: &str = "k(x)=e^(-x) @indicator( @cases(1, 0<=x; 0) )";
const STEP: &str = "s(x)= @indicator( @cases(1, 0<=x; 0) )";

fn sheet(rows: &[&str]) -> Sheet {
    Sheet::new(rows)
}

/// `rows` の後ろに足した行 `last` の、`y = …` の値
fn values(rows: &[&str], last: &str, xs: &[f64]) -> Vec<f64> {
    let mut all = rows.to_vec();
    all.push(last);
    sheet(&all).graph(all.len() - 1, xs)
}

#[track_caller]
fn near(got: &[f64], xs: &[f64], want: impl Fn(f64) -> f64, tol: f64) {
    for (g, &x) in got.iter().zip(xs) {
        assert!((g - want(x)).abs() <= tol, "x = {x}: {g} と {}", want(x));
    }
}

fn grid(a: f64, b: f64, n: usize) -> Vec<f64> {
    (0..=n).map(|k| a + (b - a) * k as f64 / n as f64).collect()
}

fn normal(x: f64, variance: f64) -> f64 {
    (-x * x / (2.0 * variance)).exp() / (2.0 * PI * variance).sqrt()
}

// ---- 文書 25 の FV8 の節の数値: 畳み込み ----

#[test]
fn two_boxes_make_a_trapezoid() {
    // 𝟏[0,2] ∗ 𝟏[0,1]: 0 から 1 で上がり、2 まで 1、3 で 0
    let (f, g) = (unit("f", "0", "2"), unit("g", "0", "1"));
    let xs = grid(-4.0, 6.0, 997);
    let want = |x: f64| x.clamp(0.0, 1.0) - (x - 2.0).clamp(0.0, 1.0);
    near(&values(&[&f, &g], "y=(f ⊛ g)(x)", &xs), &xs, want, 1e-13);
    // 画面の外の点・値だけの行
    near(&values(&[&f, &g], "y=(f ⊛ g)(x)", &[-1e6, 1e9]), &[0.0; 2], |_| 0.0, 0.0);
    near(&sheet(&[&f, &g, "y=(f ⊛ g)(1.5)"]).graph(2, &[7.0]), &[1.0], |v| v, 1e-13);
}

#[test]
fn two_gaussians_make_a_gaussian() {
    // N(0,1) ∗ N(0,1) = N(0,2)、3 つなら N(0,3)
    let xs = grid(-9.0, 9.0, 600);
    near(&values(&[GAUSS], "y=(g ⊛ g)(x)", &xs), &xs, |x| normal(x, 2.0), 1e-10);
    near(&values(&[GAUSS], "y=(g ⊛ g ⊛ g)(x)", &xs), &xs, |x| normal(x, 3.0), 1e-10);
}

#[test]
fn a_named_convolution_is_a_function() {
    // h = f ∗ g を、値・さらに畳み込む・微分に使う。3 つの箱: 区分 2 次（真ん中の高さ 3/4）
    let f = unit("f", "0", "1");
    let rows = [f.as_str(), "h=f ⊛ f"];
    let spline = |x: f64| {
        let p = |t: f64| t.max(0.0).powi(2) / 2.0;
        p(x) - 3.0 * p(x - 1.0) + 3.0 * p(x - 2.0) - p(x - 3.0)
    };
    let xs = grid(-1.0, 4.0, 500);
    near(&values(&rows, "y=h(x)", &xs), &xs, |x| (1.0 - (x - 1.0).abs()).max(0.0), 1e-13);
    near(&values(&rows, "y=(h ⊛ f)(x)", &xs), &xs, spline, 1e-12);
    near(&values(&rows, "y=(f ⊛ f ⊛ f)(x)", &xs), &xs, spline, 1e-12);
    // 傾き: 0〜1 で 1、1〜2 で −1
    near(&values(&rows, "y=h'(x)", &[0.3, 0.8, 1.4, 2.5]), &[1.0, 1.0, -1.0, 0.0], |v| v, 1e-12);
    // 引数に式・面の中
    near(&values(&rows, "y=3h(2x)-1", &[0.25, 0.5]), &[0.5, 2.0], |v| v, 1e-12);
    let s = sheet(&[&f, "h=f ⊛ f"]);
    assert_eq!(s.read(1).unwrap().def.as_deref(), Some("h"));
}

#[test]
fn tails_and_growing_functions() {
    // 階段の入力と e^{−x}（1 次の遅れ）: 1 − e^{−x}
    let xs = grid(-3.0, 9.5, 300);
    let rise = |x: f64| if x > 0.0 { 1.0 - (-x).exp() } else { 0.0 };
    near(&values(&[STEP, DECAY], "y=(s ⊛ k)(x)", &xs), &xs, rise, 1e-9);
    // 計算した範囲より、ずっと外の点でも同じ値
    near(&values(&[STEP, DECAY], "y=(s ⊛ k)(x)", &[60.0, 5000.0]), &[1.0; 2], |v| v, 1e-7);
    // sin と e^{−x}H: (sin x − cos x)/2（ずっと外は点ごとの積分）
    let settled = |x: f64| (x.sin() - x.cos()) / 2.0;
    near(&values(&["f(x)=sin(x)", DECAY], "y=(f ⊛ k)(x)", &xs), &xs, settled, 1e-8);
    near(&values(&["f(x)=sin(x)", DECAY], "y=(f ⊛ k)(x)", &[2000.3, -777.0]), &[2000.3, -777.0], settled, 1e-6);
    // 裾の長い 1/(1+x²) どうし: 2π/(4+x²)
    let xs = grid(-9.0, 9.0, 200);
    near(&values(&["f(x)=1/(1+x^2)"], "y=(f ⊛ f)(x)", &xs), &xs, |x| 2.0 * PI / (4.0 + x * x), 1e-9);
    // 3 つなら 3π²/(9+x²)
    near(&values(&["f(x)=1/(1+x^2)"], "y=(f ⊛ f ⊛ f)(x)", &xs), &xs, |x| 3.0 * PI * PI / (9.0 + x * x), 1e-7);
    // Γ(x) のように、遠くで桁違いに大きくなる関数: ∫_{x−1}^{x} Γ（1 〜 2 の真ん中あたりの値を、ここで足し直す）
    let g = unit("g", "0", "1");
    let gamma = |x: f64| { let n = 20_000; (0..n).map(|k| (f64::from(k) + 0.5) / f64::from(n) * 1.0 + x - 1.0).map(|t| { let u = t + 8.0; let s = (u - 0.5) * u.ln() - u + 0.5 * (2.0 * PI).ln() + 1.0 / (12.0 * u) - 1.0 / (360.0 * u.powi(3)) + 1.0 / (1260.0 * u.powi(5)); s.exp() / (0..8).map(|j| t + f64::from(j)).product::<f64>() }).sum::<f64>() / f64::from(n) };
    near(&values(&["f(x)=gamma(x)", &g], "y=(f ⊛ g)(x)", &[2.0, 3.0, 5.0]), &[2.0, 3.0, 5.0], gamma, 1e-6);
    // e^{x²/2} のように大きくなる相手: ∫ e^{−s²} e^{(x−s)²/2} ds = √(2π) e^{x²}
    let xs = grid(-2.0, 2.0, 50);
    near(&values(&["f(x)=e^(-x^2)", "q(x)=e^(x^2/2)"], "y=(f ⊛ q)(x)/e^(x^2)", &xs), &xs, |_| (2.0 * PI).sqrt(), 1e-6);
}

#[test]
fn far_and_narrow_functions_are_not_missed() {
    // 遠くの箱（1000 だけの遅れ）・幅 0.001 の山
    let (f, g) = (unit("f", "0", "2"), unit("g", "1000", "1001"));
    near(&values(&[&f, &g], "y=(f ⊛ g)(x)", &[1000.5, 1001.5, 1002.75, 5.0]), &[0.5, 1.0, 0.25, 0.0], |v| v, 1e-10);
    let narrow = "n(x)=1000/sqrt(pi) e^(-(1000(x-3))^2)";
    let xs = [3.5, 4.5, 2.5, 5.5];
    near(&values(&[&f, narrow], "y=(f ⊛ n)(x)", &xs), &[1.0, 1.0, 0.0, 0.0], |v| v, 1e-8);
}

#[test]
fn endless_jumps() {
    // 矩形波 sign(sin(πx)) を幅 1 の箱でならすと、三角波: x = 0 で −1、1 で 1、2 で −1
    let g = unit("g", "0", "1");
    let xs = grid(-8.0, 8.0, 321);
    let triangle = |x: f64| { let t = x.rem_euclid(2.0); if t < 1.0 { 2.0 * t - 1.0 } else { 3.0 - 2.0 * t } };
    near(&values(&["f(x)=sign(sin(pi x))", &g], "y=(f ⊛ g)(x)", &xs), &xs, triangle, 1e-9);
    // 矩形波を入れた 1 次の遅れ（e^{−x}）: 周期 2 の落ち着いた波。上がる半周期 0 ≤ t ≤ 1 で 1 − A e^{−t}、A = 2/(1 + e^{−1})
    let xs = [0.0, 0.25, 0.9, 4.5, -5.75];
    near(&values(&["f(x)=sign(sin(pi x))", DECAY], "y=(f ⊛ k)(x)", &xs), &[0.0, 0.25, 0.9, 0.5, 0.25], |t| 1.0 - 2.0 / (1.0 + 1.0 / E) * (-t).exp(), 1e-9);
    // 続けて 2 回ならすと、三角波を箱でならしたもの（2 次の山と谷）: x = 1/2 の所で 0 をまたぐ曲線の、x = 1 での値 1/2
    near(&values(&["f(x)=sign(sin(pi x))", &g], "y=(f ⊛ g ⊛ g)(x)", &[1.0, 2.0, 1.5, 0.5]), &[0.0, 0.0, 0.5, -0.5], |v| v, 1e-9);
    near(&values(&["f(x)=sign(sin(pi x))", &g, "h=f ⊛ g"], "y=(g ⊛ h)(x)", &[1.0, 2.0, 1.5, 0.5]), &[0.0, 0.0, 0.5, -0.5], |v| v, 1e-9);
    // ⌊x⌋ をならすと、折れ線 x − 1
    near(&values(&["f(x)=floor(x)", &g], "y=(f ⊛ g)(x)", &xs), &xs, |x| x - 1.0, 1e-9);
}

#[test]
fn derivatives_and_singular_ends() {
    // g′ ∗ g = (g ∗ g)′
    let xs = grid(-5.0, 5.0, 100);
    near(&values(&[GAUSS], "y=(g' ⊛ g)(x)", &xs), &xs, |x| -x / 2.0 * normal(x, 2.0), 1e-9);
    // x^{−1/2}（x > 0。場合分け）と箱: 2√x − 2√(x−1)
    let f = "f(x)= @cases(1/sqrt(x), x>0; 0)";
    let g = unit("g", "0", "1");
    let xs = grid(-1.0, 6.0, 100);
    near(&values(&[f, &g], "y=(f ⊛ g)(x)", &xs), &xs, |x| 2.0 * x.max(0.0).sqrt() - 2.0 * (x - 1.0).max(0.0).sqrt(), 1e-7);
}

#[test]
fn delta_functions_shift() {
    // δ(x − 2) ∗ k = k(x − 2)、δ(2x) の重さは 1/2。和の形は、黙って 0 にせず誤り
    let rows = ["d(x)=dirac(x-2)", "k(x)=e^(-x^2)", "c(x)=dirac(2x)", "m(x)=dirac(x)+x"];
    near(&values(&rows, "y=(d ⊛ k)(x)", &[2.0, 3.0]), &[1.0, 1.0 / E], |v| v, 1e-14);
    near(&values(&rows, "y=(k ⊛ c)(x)", &[0.0, 1.0]), &[0.5, 0.5 / E], |v| v, 1e-14);
    let s = sheet(&[rows[0], rows[1], rows[2], rows[3], "y=(m ⊛ k)(x)"]);
    assert!(s.error(4).contains("デルタ関数"), "{}", s.error(4));
}

#[test]
fn fast_waves() {
    // sin(200x) を箱でならす: (cos(200(x−1)) − cos(200x))/200
    let g = unit("g", "0", "1");
    let xs = grid(-9.0, 9.0, 37);
    near(&values(&["f(x)=sin(200x)", &g], "y=(f ⊛ g)(x)", &xs), &xs, |x| ((200.0 * (x - 1.0)).cos() - (200.0 * x).cos()) / 200.0, 1e-9);
}

// ---- 積のままのもの（D6） ----

#[test]
fn stars_that_stay_products() {
    let rows = ["f(x)=x+1", "g(x)=2x", "y=2 ⊛ 3", "y=a ⊛ f(x)", "y=f(x) ⊛ g(x)", "M=⟦1,2;3,4⟧", "N=⟦0,1;1,0⟧", "y=@det(M ⊛ N+N)", "y=(f*g)(3)", "y=(f*g)(x)", "y=2 ⊛ x", "y=((f+g) ⊛ g)(x)"];
    let s = sheet(&rows).param("a", 3.0);
    // M N = (2 1; 4 3)、+ N = (2 2; 5 3) → 6 − 10
    for (k, want, said) in [(2, 6.0, true), (3, 9.0, true), (4, 12.0, true), (7, -4.0, true), (8, 24.0, false), (9, 12.0, false), (10, 4.0, true), (11, 28.0, true)] {
        assert_eq!(s.graph(k, &[2.0]), [want], "{}", rows[k]);
        assert_eq!(s.kind(k).contains("∗ は積と読みました"), said, "{}: {}", rows[k], s.kind(k));
        assert!(!s.kind(k).contains("は畳み込み"), "{}", s.kind(k));
    }
    // 行列どうしは、行の全体でも積
    let s = sheet(&["M=⟦1,2;3,4⟧", "N=⟦0,1;1,0⟧", "M ⊛ N", "M N"]);
    assert!(s.kind(2).contains("∗ は積と読みました"));
    assert_eq!(s.mesh(2).positions(), s.mesh(3).positions());
}

#[test]
fn conjugates_and_defined_operations_are_unchanged() {
    // 共役 z^∗ には ∗ の文が出ない。(1+2i)^∗ の虚部は −2
    let s = sheet(&["y=@im((1+2i)^∗)", "y=c^∗"]).param("c", 1.5);
    assert!(!s.kind(1).contains('∗'), "{}", s.kind(1));
    assert_eq!(s.graph(1, &[0.0]), [1.5]);
    // 演算の定義の形 a ∗ b = … は、今までどおり（文字の積の等式と読む）
    let (star, dot) = (sheet(&["a ⊛ b=a+b+a b"]).param("a", 2.0).param("b", 3.0), sheet(&["a*b=a+b+a b"]).param("a", 2.0).param("b", 3.0));
    match (star.read(0), dot.read(0)) {
        (Ok(p), Ok(q)) => assert_eq!(p.kind.split('（').next(), q.kind.split('（').next()),
        (Err(p), Err(q)) => assert_eq!(p, q),
        (p, q) => panic!("{:?} と {:?}", p.map(|l| l.kind), q.map(|l| l.kind)),
    }
}

#[test]
fn the_reading_is_said_in_one_line() {
    let (f, g) = (unit("f", "0", "2"), unit("g", "0", "1"));
    let s = sheet(&[&f, &g, "y=(f ⊛ g)(x)", "h=f ⊛ g", "y=(f ⊛ g ⊛ g)(x)", "y=2 ⊛ x+(f ⊛ g)(x)", "f ⊛ g", "y=(h ⊛ g)(x)", "y=h(x)", "y=(g' ⊛ f)(x)"]);
    assert!(s.kind(2).contains("f ∗ g は畳み込み"), "{}", s.kind(2));
    assert!(s.kind(3).contains("f ∗ g は畳み込み") && s.kind(3).contains("h の定義"), "{}", s.kind(3));
    assert!(s.kind(4).contains("f ∗ g ∗ g は畳み込み"), "{}", s.kind(4));
    assert!(s.kind(5).contains("f ∗ g は畳み込み。ほかの ∗ は積と読みました"), "{}", s.kind(5));
    // 関数だけの行は、そのグラフ
    near(&s.graph(6, &[0.5, 1.5]), &[0.5, 1.0], |v| v, 1e-13);
    assert!(s.kind(7).contains("h ∗ g は畳み込み"), "{}", s.kind(7));
    assert!(!s.kind(8).contains('∗'), "{}", s.kind(8));
    assert!(s.kind(9).contains("g′ ∗ f は畳み込み"), "{}", s.kind(9));
}

// ---- スライダー・定義が変わったとき ----

#[test]
fn sliders_and_definitions_are_followed() {
    // 𝟏[0,a] ∗ 𝟏[0,1] の x = 10 での値（表示範囲の中）と、ずっと大きい所
    let rows = ["f(x)= @indicator( @cases(1, 0<=x<=a; 0) )", "g(x)=b @indicator( @cases(1, 0<=x<=1; 0) )", "y=(f ⊛ g)(x)", "h=f ⊛ g", "y=h(x)", "y=(h ⊛ g)(x)"];
    for (a, b) in [(2.0, 1.0), (4.0, 1.0), (4.0, 3.0), (2.0, 1.0)] {
        let s = sheet(&rows).param("a", a).param("b", b).param("c", 5.0);
        for k in [2, 4] {
            near(&s.graph(k, &[3.5, 0.5]), &[b * (a - 2.5f64).clamp(0.0, 1.0), 0.5 * b], |v| v, 1e-12);
        }
        // 式に残らないスライダーも、使ったと数える（使わない c は数えない）
        for k in 2..6 {
            assert_eq!(s.read(k).unwrap().used_params, ["a", "b"], "{}", rows[k]);
        }
        // 面積の積: ∫ (h ∗ g) = a b²
        let xs = grid(0.0, 8.0, 800);
        let total: f64 = s.graph(5, &xs).iter().sum::<f64>() * 0.01;
        assert!((total - a * b * b).abs() < 1e-4, "{total}");
    }
    // 定義を変えると、値も変わる（使った定義の名前にも入る）
    let (f, wide, g) = (unit("f", "0", "2"), unit("f", "0", "4"), unit("g", "0", "1"));
    for (f, want) in [(&f, 0.0), (&wide, 1.0), (&f, 0.0)] {
        near(&values(&[f, &g], "y=(f ⊛ g)(x)", &[3.5]), &[want], |v| v, 1e-13);
    }
    let used = sheet(&[&f, &g, "y=(f ⊛ g)(x)"]).read(2).unwrap().used;
    assert!(used.contains(&"f".into()) && used.contains(&"g".into()), "{used:?}");
}

#[test]
fn an_undecided_letter_asks_for_a_slider() {
    let s = sheet(&["f(x)=e^(-a x^2)", "y=(f ⊛ f)(x)", "h=f ⊛ f", "y=h(x)"]);
    for k in [1, 3] {
        assert!(s.error(k).starts_with("変数 'a' はここでは使えません"), "{}", s.error(k));
    }
}

// ---- 動く窓 ----

/// 三角形の層の面積（s 軸より下は負）
fn area(p: &[f64]) -> f64 {
    p.chunks_exact(9).map(|t| (t[3] - t[0]) * (t[7] - t[1]) - (t[6] - t[0]) * (t[4] - t[1])).sum::<f64>() / 2.0
}

fn track(s: &Scene, target: Target) -> (&[f64], usize) {
    let f = s.frames.as_ref().expect("コマ");
    let t = f.tracks.iter().find(|t| t.target == target).expect("コマの相手");
    assert_eq!(t.part, Part::All);
    (&t.data, t.data.len() / f.times.len())
}

#[test]
fn the_window_moves_and_the_area_is_the_height() {
    // f = 𝟏[0,1]、g = e^{−x}H(x): x > 1 で (e − 1)e^{−x}
    let f = unit("f", "0", "1");
    let mut s = sheet(&[&f, DECAY, "y=(f ⊛ k)(x)", "h=f ⊛ k", "y=h(x)"]);
    s.view = [-2.0, 6.0, -1.0, 2.0, -1.0, 1.0];
    let o = s.over(2);
    assert_eq!(o.feature, "signal");
    let frames = o.frames.as_ref().unwrap();
    let n = frames.times.len();
    assert_eq!((n, frames.name.as_str(), frames.times[0], frames.times[n - 1]), (121, "x", -2.0, 6.0));
    let height = |x: f64| if x < 0.0 { 0.0 } else if x < 1.0 { 1.0 - (-x).exp() } else { (E - 1.0) * (-x).exp() };
    let (fill, len) = track(&o, Target::Fills(0));
    let (dots, _) = track(&o, Target::Points(0));
    for (k, &x) in frames.times.iter().enumerate() {
        let (dot, sum) = (&dots[3 * k..3 * k + 3], area(&fill[k * len..(k + 1) * len]));
        assert!((dot[0] - x).abs() < 1e-12 && (dot[1] - height(x)).abs() < 1e-9, "x = {x}: 点 {dot:?}");
        assert!((sum - dot[1]).abs() < 2e-4, "x = {x}: 面積 {sum}、点の高さ {}", dot[1]);
    }
    // 窓は、裏返した k が形を変えずに動く: いちばん高い点（s = x）の右には何も無い
    let (line, len) = track(&o, Target::Lines(1));
    for (k, &x) in frames.times.iter().enumerate() {
        let top = line[k * len..(k + 1) * len].chunks_exact(3).filter(|p| p[1] > 0.5).map(|p| p[0]).fold(f64::NEG_INFINITY, f64::max);
        assert!((top - x).abs() < 1e-6, "{top} と {x}");
    }
    // 初めの絵は、結果のいちばん大きい所（x = 1）
    assert!((frames.times[frames.at] - 1.0).abs() < 0.04 && frames.texts[frames.at].contains("面積 0.6"), "{}", frames.texts[frames.at]);
    assert_eq!(points(&o.points[0])[0][0], frames.times[frames.at]);
    assert_eq!((o.lines.len(), o.fills[0].role), (2, Role::Result));
    // h = f ∗ k の行にも出る。h(x) と書いた行は、ふつうのグラフ
    assert!(s.over(3).frames.is_some());
    assert!(s.read(4).unwrap().over.is_none());
    // ⚙ で消せる（⚙ を出すための機能の名前は残る）・3D では重ねない
    let off = s.clone().set("sweep", false).over(2);
    assert!(off.frames.is_none() && off.feature == "signal");
    assert!(s.clone().solid().over(2).frames.is_none());
    // 画面と同じ入口で、曲線と一緒に渡る
    let m = s.mesh(2);
    assert!(m.scene_head().contains("\"over\":true") && !m.positions().is_empty(), "{}", m.kind());
}

// ---- 節の数値: スペクトル ----

/// 棒（周波数, 高さ）
fn bars(s: &Scene) -> Vec<[f64; 2]> {
    points(&s.lines[0]).chunks_exact(3).map(|p| [p[1][0], p[1][1]]).collect()
}

fn top(s: &Scene) -> [f64; 2] {
    bars(s).into_iter().fold([0.0; 2], |m, b| if b[1] > m[1] { b } else { m })
}

fn notes(s: &Scene) -> String {
    s.notes.join(" / ")
}

#[test]
fn a_sine_has_one_peak() {
    // sin(2π·5x) の山は 5 で、高さは振幅 1
    let s = sheet(&["h(x)=sin(2 pi *5x)", "{spectrum} (h)"]);
    let p = s.scene(1);
    let t = top(&p);
    assert!((t[0] - 5.0).abs() < 1e-9 && (t[1] - 1.0).abs() < 1e-9, "{t:?}");
    assert!(p.kind.contains("h のスペクトル") && p.feature == "signal" && notes(&p).contains("山の周波数: 5（大きさ 1）"), "{}", notes(&p));
    assert!(p.keep.contains(&("from".into(), "-10".into())) && p.keep.contains(&("to".into(), "10".into())));
    // 1 あたり 8 点では、8 − 5 = 3 に見える
    let p = s.clone().set("rate", 8).scene(1);
    assert!((top(&p)[0] - 3.0).abs() < 1e-9, "{:?}", top(&p));
    assert!(notes(&p).contains("周波数 5 の波が 3 に折り返して"), "{}", notes(&p));
    // 1 あたり 20 点なら 5 のまま、化けたとは言わない
    let p = s.clone().set("rate", 20).scene(1);
    assert!((top(&p)[0] - 5.0).abs() < 1e-9 && !notes(&p).contains("折り返して"), "{}", notes(&p));
    // 関数の名前を付けない書き方・高い周波数（自動の間隔が足りるまで細かくなる）
    for (row, want) in [("{spectrum} (sin(2 pi*5x))", 5.0), ("{spectrum} (3cos(2 pi*1000t))", 1000.0)] {
        let p = sheet(&[row]).scene(0);
        assert!(notes(&p).contains(&format!("山の周波数: {want}")), "{}", notes(&p));
    }
}

#[test]
fn a_short_interval_joins_two_waves() {
    let s = sheet(&["h(x)=sin(2 pi *5x)+sin(2 pi *5.5x)", "{spectrum} (h)"]);
    let list = |s: &Scene| notes(s).split("山の周波数: ").nth(1).unwrap().split('。').next().unwrap().to_string();
    let long = list(&s.scene(1));
    assert!(long.contains("5（") && long.contains("5.5（") && long.matches('（').count() == 2, "{long}");
    let short = list(&s.clone().set("from", 0).set("to", 1).scene(1));
    assert_eq!(short.matches('（').count(), 1, "{short}");
}

#[test]
fn known_transforms() {
    // 区間に 1 回だけの箱 𝟏[0,1]（窓なし、T = 20）: 2|sin(πν)/(πν)|/T
    let f = unit("f", "0", "1");
    let p = sheet(&[&f, "{spectrum} (f)"]).set("window", "none").scene(1);
    for b in bars(&p).into_iter().filter(|b| b[0] > 0.0 && b[0] < 4.0) {
        let w = 2.0 * ((PI * b[0]).sin() / (PI * b[0])).abs() / 20.0;
        assert!((b[1] - w).abs() < 1e-3, "{b:?} と {w}");
    }
    // 定数 2 と cos: 0 の棒が 2、1 の棒が 0.5
    let p = sheet(&["{spectrum} (2+0.5cos(2 pi x))"]).set("window", "none").scene(0);
    let b = bars(&p);
    assert!((b[0][1] - 2.0).abs() < 1e-9 && b[0][0] == 0.0 && (b[20][1] - 0.5).abs() < 1e-9 && (b[20][0] - 1.0).abs() < 1e-12);
    // e^{2πi·3x} は正の側だけ、e^{−2πi·2x} は負の側だけ
    let p = sheet(&["{spectrum} (e^(2 pi i*3x)+0.5e^(-2 pi i*2x))"]).scene(0);
    let b = bars(&p);
    let at = |v: f64| b.iter().find(|p| (p[0] - v).abs() < 1e-9).unwrap()[1];
    assert!((at(3.0) - 1.0).abs() < 1e-9 && at(-3.0) < 1e-9 && (at(-2.0) - 0.5).abs() < 1e-9 && at(2.0) < 1e-9);
    // 標本の数が 2 の累乗でないときも、定義どおりの和（ここで足し直した値と比べる）
    let p = sheet(&["h(x)=e^(-abs(x))+0.3cos(4x)", "{spectrum} (h)"]).set("rate", 3.7).set("window", "none").scene(1);
    let n = 74;
    let x: Vec<f64> = (0..n).map(|k| -10.0 + f64::from(k) / 3.7).collect();
    let b = bars(&p);
    assert_eq!(b.len(), 38);
    for (k, b) in b.iter().enumerate() {
        let (mut re, mut im) = (0.0, 0.0);
        for (j, x) in x.iter().enumerate() {
            let (v, t) = ((-x.abs()).exp() + 0.3 * (4.0 * x).cos(), 2.0 * PI * (j * k) as f64 / f64::from(n));
            re += v * t.cos();
            im += v * t.sin();
        }
        let scale = if k == 0 || k == 37 { 1.0 } else { 2.0 } / f64::from(n);
        assert!((b[1] - scale * re.hypot(im)).abs() < 1e-12, "{k}");
    }
}

#[test]
fn the_map_shows_when_each_frequency_sounds() {
    // x < 0 で周波数 1、x > 0 で 4
    let mut s = sheet(&["h(x)= @cases(sin(2 pi x), x<0; sin(8 pi x))", "{spectrum} (h)"]).set("map", true);
    s.view = [-10.0, 10.0, 0.0, 6.0, -1.0, 1.0];
    let p = s.scene(1);
    let r = &p.cells.as_ref().unwrap().raster;
    let peak = |x: f64| {
        let i = ((x - r.rect[0]) / (r.rect[1] - r.rect[0]) * r.w as f64) as usize;
        let j = (0..r.h).max_by(|a, b| r.data[a * r.w + i].total_cmp(&r.data[b * r.w + i])).unwrap();
        r.rect[2] + (r.rect[3] - r.rect[2]) * (j as f64 + 0.5) / r.h as f64
    };
    assert!((peak(-5.0) - 1.0).abs() < 0.05 && (peak(5.0) - 4.0).abs() < 0.05, "{} {}", peak(-5.0), peak(5.0));
    assert!(p.kind.contains("時間ごと"));
}

#[test]
fn sliders_reach_the_spectrum() {
    let s = sheet(&["h(x)=sin(2 pi b x)", "{spectrum} (h)"]);
    for b in [2.0, 4.0, 2.0] {
        let s = s.clone().param("b", b);
        assert!((top(&s.scene(1))[0] - b).abs() < 1e-9);
        assert_eq!(s.read(1).unwrap().used_params, ["b"]);
    }
}

// ---- 書き間違い・計算できないもの ----

#[test]
fn mistakes_say_how_to_fix_them() {
    let (f, g) = (unit("f", "0", "2"), unit("g", "0", "1"));
    for (rows, want) in [
        // 収束しない（どちらも遠くで小さくならない）
        (vec!["P(x)=x+1", "Q(x)=2x", "y=(P ⊛ Q)(x)"], "収束しません"),
        (vec!["P(x)=sin(x)", "y=(P ⊛ P)(x)"], "範囲を限った形"),
        (vec!["P(x)=1", "Q(x)=1/(1+abs(x))", "y=(P ⊛ Q)(x)"], "収束しません"),
        // 値の無い所
        (vec!["P(x)=sqrt(-1-x^2)", &g, "y=(P ⊛ g)(x)"], "P に、値の無い所"),
        (vec!["P(x)=e^(2i x)", &g, "y=(P ⊛ g)(x)"], "実部と虚部"),
        // ほかの変数・まだ無い名前
        (vec!["P(x)=x y", &g, "y=(P ⊛ g)(x)"], "P の中に、y があります"),
        (vec!["P(x)=x y", &g, "y=(g ⊛ P)(x)"], "P の中に、y があります"),
        (vec![&f, "y=(f ⊛ q)(x)"], "'q'"),
        // 値がベクトル
        (vec!["P(x)=(x,1)", &g, "y=(P ⊛ g)(x)"], "数 1 つ"),
        // スペクトル
        (vec!["{spectrum} (N)"], "N(x) = … の行を足して"),
        (vec!["{spectrum} (3)"], "x の式"),
        (vec![&f, "{spectrum} (f,3)"], "関数を 1 つだけ"),
        (vec!["P(x,y)=x y", "{spectrum} (P)"], "1 変数の関数"),
        (vec!["P(x)=sqrt(-1-x^2)", "{spectrum} (P)"], "値がありません"),
        (vec!["{spectrum} (sin(m x))"], "変数 'm' はここでは使えません"),
    ] {
        let e = sheet(&rows).error(rows.len() - 1);
        assert!(e.contains(want), "{rows:?}: {e}");
        assert!(!e.contains('#') && !e.contains("内部エラー"), "{rows:?}: {e}");
    }
    let s = sheet(&[&f, "{spectrum} (f)"]);
    assert!(s.clone().set("from", 3).set("to", 1).error(1).contains("左の端"));
    assert!(s.clone().set("rate", 0.01).error(1).contains("標本が 0 個しかありません"));
    assert!(s.clone().set("rate", "x").error(1).contains("0 より大きい数"));
}

#[test]
fn places_without_a_value_are_left_out() {
    // √x は x < 0 で値が無い: 箱 [0,1] との畳み込みは、[x−1, x] が x ≥ 0 に入る x ≥ 1 だけ
    let g = unit("g", "0", "1");
    let v = values(&["f(x)=sqrt(x)", &g], "y=(f ⊛ g)(x)", &[-2.0, 0.5, 2.0, 5.0]);
    assert!(v[0].is_nan() && v[1].is_nan(), "{v:?}");
    near(&v[2..], &[2.0, 5.0], |x: f64| 2.0 / 3.0 * (x.powf(1.5) - (x - 1.0).powf(1.5)), 1e-9);
    // 1/x は 0 をまたぐと積分できない。またがなければ ln(x/(x−1))
    let v = values(&["f(x)=1/x", &g], "y=(f ⊛ g)(x)", &[0.5, 3.0, -2.0]);
    assert!(v[0].is_nan(), "{v:?}");
    near(&v[1..], &[1.5f64.ln(), -(1.5f64.ln())], |v| v, 1e-9);
    // 1 点だけの穴（sin x / x の 0）は、値を変えない: Si(x) − Si(x−1) の x = 1 は Si(1)
    let v = values(&["f(x)=sin(x)/x", &g], "y=(f ⊛ g)(x)", &[1.0]);
    assert!((v[0] - 0.946_083_070_367_183).abs() < 1e-10, "{v:?}");
    // スペクトルの標本の穴は、数えて知らせる
    let p = sheet(&["{spectrum} (sqrt(x))"]).scene(0);
    assert!(notes(&p).contains("値の無い標本") && notes(&p).contains("0 として"), "{}", notes(&p));
}

// ---- 止まらない守り ----

#[test]
fn a_long_sum_stops_and_goes_on() {
    // 持ち時間を短くして、画面と同じ入口で続けて頼む。途中は「畳み込み … %」・「標本 … 個まで」と言い、最後は言わない
    graph_core::timing::set_work_slice(0.5);
    let ask = |s: &Sheet, rows: &[&str], k: usize, settings: &str| {
        graph_core::definitions(&rows.join("\n"));
        graph_core::view_settings(settings);
        graph_core::plot(
            rows[k], &s.view, 60, 40, "", &[], "", &[], "", 3, &[0, 1, 2], &[0.0; 3], &[f64::NAN; 6], "", &[], 16, &[0.0; 10], &[0.0; 5], 0.0, 0, false, true, 1, true, 0,
        )
        .unwrap_or_else(|_| panic!("{} が描けない", rows[k]))
        .unfinished()
    };
    let rows = ["f(x)=1/(1+x^2)", "q(x)=1/(2+x^4)", "y=(f ⊛ q)(x)", "{spectrum} (f)"];
    let s = sheet(&rows);
    let mut left = 4000;
    for (k, settings, want) in [(2, "", "畳み込み"), (3, "rate=50000", "個まで")] {
        // 機械がよそに取られた間の分だけ締め切りが延びて、1 回で終わることがある（timing::job）ので、止まるまで式を少しずつ変えて頼む
        let first = (1..=8)
            .map(|c| if c == 1 { ask(&s, &rows, k, settings) } else { ask(&s, &[&format!("f(x)=1/({c}+x^2)"), rows[1], rows[2], rows[3]], k, settings) })
            .find(|t| !t.is_empty())
            .unwrap_or_default();
        assert!(first.contains(want), "{first}");
        while !ask(&s, &rows, k, settings).is_empty() {
            left -= 1;
            assert!(left > 0, "終わらない");
        }
    }
    // 終わった結果は、止めずに計算したものと同じ
    let xs = [0.0, 1.3, -4.0];
    let direct = |x: f64| { let h = 1e-3; (-400_000..400_000).map(|k| f64::from(k) * h).map(|t| h / (1.0 + t * t) / (2.0 + (x - t).powi(4))).sum::<f64>() };
    near(&s.graph(2, &xs), &xs, direct, 1e-6);
    graph_core::timing::set_work_slice(0.0);
}
