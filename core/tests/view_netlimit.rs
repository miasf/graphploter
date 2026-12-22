//! 量が近づく極限（文書 28 の RL3・RL6。`core/src/netlimit.rs`）のテスト。答えはどれも手で計算したもの。
//! 分割の極限は RL6 まで名指しの誤り、今までの極限（変数の数と成分の数が同じもの）は今までの答えのまま
#[path = "common/view.rs"]
mod view;

use graph_core::scene::{Follow, Scene};
use view::Sheet;

const DELTA: &str = "{Delta} =[0,0.3,0.5,1]";
const E: f64 = std::f64::consts::E;
const INVERSE: &str = "a_(n)=((1)/(n))";
/// $x^2 y / (x^4 + y^2)$: どの直線の上でも 0、$y = \pm x^2$ の上で $\pm 1/2$
const RIDGE: &str = "((x^(2) y)/(x^(4)+y^(2)))";

/// 行だけの極限の絵（最後の行）
fn scene(rows: &[&str]) -> Scene {
    Sheet::new(rows).scene(rows.len() - 1)
}

/// 式の中の値 `y = @mlim(…) …`（最後の行の前に `y=` を付ける）
fn value(rows: &[&str]) -> f64 {
    inside(&Sheet::new(&with_y(rows).iter().map(String::as_str).collect::<Vec<_>>()), rows.len() - 1)
}

fn with_y(rows: &[&str]) -> Vec<String> {
    let last = rows.len() - 1;
    rows.iter().enumerate().map(|(k, r)| if k == last { format!("y={r}") } else { r.to_string() }).collect()
}

fn inside(s: &Sheet, k: usize) -> f64 {
    s.graph(k, &[0.7])[0]
}

/// 式の中で使ったときの誤り
fn refused(rows: &[&str]) -> String {
    Sheet::new(&with_y(rows).iter().map(String::as_str).collect::<Vec<_>>()).error(rows.len() - 1)
}

fn near(got: f64, want: f64, tol: f64) {
    assert!((got - want).abs() <= tol, "{got} は {want} のはず");
}

/// 値がある極限: 行の文にも、式の中でも同じ値
fn has(rows: &[&str], want: f64, tol: f64) -> Scene {
    near(value(rows), want, tol);
    let s = scene(rows);
    assert!(s.kind.starts_with("極限 ≈ ") || s.kind.starts_with("極限 = "), "{rows:?}: {}", s.kind);
    assert!(s.notes.iter().any(|n| n.contains("数値判定")), "{:?}", s.notes);
    s
}

/// 近づき方で違う極限: 文に両端が出て、式の中では誤り
fn differs(rows: &[&str], lo: &str, hi: &str) -> Scene {
    let s = scene(rows);
    let want = format!("極限なし（近づき方で {lo} から {hi} まで）");
    assert_eq!(s.kind, want, "{rows:?}\n{:?}", s.notes);
    let e = refused(rows);
    assert!(e.contains("極限は存在しません") && e.contains(lo) && e.contains(hi), "{e}");
    s
}

// ---------------------------------------------------------------- 今までの形

#[test]
fn limits_over_partitions_are_not_ready() {
    for q in ["abs( {Delta} )", "@norm({Delta})", "d( {Delta} )", " @mesh(x) "] {
        for row in [format!("@mlim(({q}),(0)) x_1"), format!("y=@mlim(({q}),(0)) x_1")] {
            let e = Sheet::new(&[DELTA, &row]).error(1);
            assert!(e.contains("lim_{|Δ|→0}") && e.contains("準備中"), "{row}: {e}");
        }
    }
}

#[test]
fn usual_limits_stay() {
    // sin h / h → 1（|h| → 0）、(x² − 1)/(x − 1) → 2（2x → 2）
    let at = |rows: &[&str]| Sheet::new(rows).graph(rows.len() - 1, &[0.0])[0];
    for rows in [&["y=@mlim((abs(h)),(0)) ((sin h)/(h))"][..], &[DELTA, "y=@mlim((abs(h)),(0)) ((sin h)/(h))"]] {
        assert!((at(rows) - 1.0).abs() < 1e-6);
    }
    assert!((at(&["y=@mlim((2x),(2)) ((x^(2)-1)/(x-1))"]) - 2.0).abs() < 1e-6);
    assert!((at(&["y=@lim(n,∞) (1+1/n)^(n)"]) - E).abs() < 1e-6);
    // 行だけのときは、今までのパネル（行き先ごと・経路ごと）のまま
    for row in ["@mlim((abs(h)),(0)) ((sin h)/(h))", "@mlim((x^(2)),(1)) x", "@mlim((x,y),(0,0)) ((xy)/(x^(2)+y^(2)))", "@mlim((x+y,x-y),(2,0)) xy"] {
        let look = Sheet::new(&[row]).read(0).unwrap();
        assert!(!matches!(look.plot, graph_core::equation::Plot::Scene(_)), "{row}: {}", look.kind);
    }
}

// ---------------------------------------------------------------- 1 章の「できない」だった例

#[test]
fn a_sequence_going_to_zero_gives_e() {
    let row = "@mlim((a_(n)),(0)) (1+a_(n))^(((1)/(a_(n))))";
    // 1/n・正と負を行き来する (−1)^n/n・2^{−n}・漸化式（a_1 = 1、半分ずつ）
    for a in [INVERSE, "a_(n)=(((-1)^(n))/(n))", "a_(n)=2^(-n)"] {
        has(&[a, row], E, 1e-7);
    }
    let s = Sheet::new(&["a_(n+1)=((a_(n))/(2))", "y=@mlim((a_(n)),(0)) (1+a_(n))^(((1)/(a_(n))))"]).param("a1", 1.0);
    near(inside(&s, 1), E, 1e-7);
    // 式の中: 2 + 3e
    near(value(&[INVERSE, "2+3 @mlim((a_(n)),(0)) (1+a_(n))^(((1)/(a_(n))))"]), 2.0 + 3.0 * E, 1e-6);
}

#[test]
fn one_quantity_of_two_variables() {
    // sin t / t（t = x² + y²）→ 1
    has(&["@mlim((x^(2)+y^(2)),(0)) ((sin (x^(2)+y^(2)))/(x^(2)+y^(2)))"], 1.0, 1e-9);
    // 定義した関数・スライダー: sin(k t)/t → k
    let s = Sheet::new(&["f(t)=((sin (k t))/(t))", "y=@mlim((x^(2)+y^(2)),(0)) f(x^(2)+y^(2))"]).param("k", 2.5);
    near(inside(&s, 1), 2.5, 1e-8);
}

#[test]
fn norms_of_numbers_and_vectors_going_to_infinity() {
    has(&["@mlim((@norm(x)),(∞)) e^(- @norm(x))"], 0.0, 1e-9);
    has(&["@mlim((@norm((x,y))),(∞)) e^(- @norm((x,y)))"], 0.0, 1e-9);
    has(&["@mlim((@norm({vec_x})),(∞)) e^(- @norm({vec_x}))"], 0.0, 1e-9);
    // 右へ 1、左へ −1
    differs(&["@mlim((@norm(x)),(∞)) ((x)/(sqrt(x^(2)+1)))"], "−1", "1");
    // |x²/(x² + 1)| → 1
    has(&["@mlim((@norm(x)),(∞)) ((x^(2))/(x^(2)+1))"], 1.0, 1e-7);
}

// ---------------------------------------------------------------- 近づき方で違う

#[test]
fn a_limit_that_differs_only_along_a_parabola() {
    let s = differs(&[&format!("@mlim((x^(2)+y^(2)),(0)) {RIDGE}")], "−0.5", "0.5");
    // どの点の近くで端の値になるかも言う
    assert!(s.notes.iter().any(|n| n.contains("(x, y) = (")), "{:?}", s.notes);
    // 尾根が斜め（y = 2x + x²）でも・中心が原点でなくても見落とさない
    differs(&["@mlim((x^(2)+y^(2)),(0)) ((x^(2)(y-2x))/(x^(4)+(y-2x)^(2)))"], "−0.5", "0.5");
    differs(&["@mlim(((x-1)^(2)+(y+2)^(2)),(0)) (((x-1)^(2)(y+2))/((x-1)^(4)+(y+2)^(2)))"], "−0.5", "0.5");
}

#[test]
fn a_limit_that_differs_by_direction() {
    differs(&["@mlim((x^(2)+y^(2)),(0)) ((xy)/(x^(2)+y^(2)))"], "−0.5", "0.5");
    differs(&["@mlim((@norm((x,y))),(∞)) ((xy)/(x^(2)+y^(2)))"], "−0.5", "0.5");
    // 3 変数: x² + y² + z² ≥ 2|xy|
    differs(&["@mlim((x^(2)+y^(2)+z^(2)),(0)) ((xy)/(x^(2)+y^(2)+z^(2)))"], "−0.5", "0.5");
    // 正の項だけの数列なら 1、符号が入れ替わる数列なら −1 と 1
    has(&[INVERSE, "@mlim((a_(n)),(0)) ((abs(a_(n)))/(a_(n)))"], 1.0, 1e-9);
    differs(&["a_(n)=(((-1)^(n))/(n))", "@mlim((a_(n)),(0)) ((abs(a_(n)))/(a_(n)))"], "−1", "1");
    // 番号の偶奇で違う
    differs(&[INVERSE, "@mlim((a_(n)),(0)) (-1)^(n)"], "−1", "1");
}

#[test]
fn oscillation_is_a_difference() {
    differs(&["@mlim((x^(2)+y^(2)),(0)) sin(((1)/(x^(2)+y^(2))))"], "−1", "1");
}

#[test]
fn a_quantity_that_vanishes_on_lines() {
    // xy → 0 では x はどんな値でもよい（(1000, 0) のそばも含む）
    differs(&["@mlim((xy),(0)) x"], "−∞", "+∞");
    // xy の式なら決まる
    has(&["@mlim((xy),(0)) ((sin (xy))/(xy))"], 1.0, 1e-9);
    // (x − y)² → 0 で x − y → 0
    has(&["@mlim(((x-y)^(2)),(0)) (x-y)"], 0.0, 1e-5);
}

// ---------------------------------------------------------------- 値・発散

#[test]
fn limits_that_exist_but_are_not_functions_of_the_quantity() {
    // |x² y/(x² + y²)| ≤ |y|
    has(&["@mlim((x^(2)+y^(2)),(0)) ((x^(2) y)/(x^(2)+y^(2)))"], 0.0, 1e-6);
    // 中心が (1, −2): x + y → −1
    has(&["@mlim(((x-1)^(2)+(y+2)^(2)),(0)) (x+y)"], -1.0, 1e-6);
    // |xyz| ≤ r³
    has(&["@mlim((x^(2)+y^(2)+z^(2)),(0)) ((xyz)/(x^(2)+y^(2)+z^(2)))"], 0.0, 1e-5);
    // 桁落ち: s = x² + 2y² で (1 − cos s)/s² → 1/2（近すぎる所の標本は 0 になる）
    has(&["@mlim((x^(2)+y^(2)),(0)) ((1-cos (x^(2)+2y^(2)))/((x^(2)+2y^(2))^(2)))"], 0.5, 1e-6);
    // 軸のそばではいつも桁落ちする: (1 − cos xy)/(xy)² → 1/2
    has(&["@mlim((x^(2)+y^(2)),(0)) ((1-cos(x y))/(x^(2) y^(2)))"], 0.5, 1e-6);
    // 遠くでは 1 に見えるが、すぐそばで 0 に落ちる
    has(&["@mlim((x^(2)+y^(2)),(0)) tanh(1000000(x^(2)+2y^(2)))"], 0.0, 1e-4);
    // 1/x、x² → ∞
    has(&["@mlim((x^(2)),(∞)) ((1)/(x))"], 0.0, 1e-5);
}

#[test]
fn divergence() {
    let plus = scene(&["@mlim((x^(2)+y^(2)),(0)) ((1)/(x^(2)+2y^(2)))"]);
    assert_eq!(plus.kind, "極限 = +∞");
    let minus = scene(&["@mlim((x^(2)+y^(2)),(0)) ln(x^(2)+2y^(2))"]);
    assert_eq!(minus.kind, "極限 = −∞");
    // 片方の向きだけ限りなく大きい: x²/(x² + y²)² は x = 0 の上で 0
    let s = scene(&["@mlim((x^(2)+y^(2)),(0)) ((x^(2))/((x^(2)+y^(2))^(2)))"]);
    assert_eq!(s.kind, "極限なし（近づき方で 0 から +∞ まで）", "{:?}", s.notes);
}

#[test]
fn a_very_slow_limit_is_not_guessed() {
    // 1/ln(x² + 2y²) → 0 だが、δ = 2^{−40} でもまだ −0.036。値も「近づき方で違う」も言わない
    let s = scene(&["@mlim((x^(2)+y^(2)),(0)) ((1)/(ln(x^(2)+2y^(2))))"]);
    assert!(s.kind.contains("数値では決められません"), "{}", s.kind);
    // 量そのものの式なら、1 変数の極限の計算が使える（(1 + t)^{1/t} の t = 1/ln n）
    has(&["a_(n)=((1)/(ln(n+1)))", "@mlim((a_(n)),(0)) (1+a_(n))^(((1)/(a_(n))))"], E, 1e-7);
}

// ---------------------------------------------------------------- 数列の決めごと

#[test]
fn a_sequence_that_does_not_go_there() {
    for (a, q) in [("a_(n)=1+((1)/(n))", "0"), ("a_(n)=(-1)^(n)", "0"), ("a_(n)=((1)/(n))", "∞")] {
        let e = Sheet::new(&[a, &format!("@mlim((a_(n)),({q})) (1+a_(n))")]).error(1);
        assert!(e.contains("a_n は") && e.contains("に近づきません"), "{e}");
    }
    has(&["a_(n)=n^(2)", "@mlim((a_(n)),(∞)) ((a_(n))/(a_(n)+1))"], 1.0, 1e-7);
}

#[test]
fn terms_that_are_exactly_the_target_are_left_out() {
    // 奇数番目が 0 ちょうど: その項は使わない（極限は q ≠ q₀ の所で考える）
    let s = has(&["a_(n)=((1+(-1)^(n))/(2n))", "@mlim((a_(n)),(0)) (1+a_(n))^(((1)/(a_(n))))"], E, 1e-7);
    assert!(s.notes.iter().any(|n| n.contains("ちょうど")), "{:?}", s.notes);
    // sin(πn)/n は丸めの残りだけ、0n は全部 0: 近づき方が無い
    for a in ["a_(n)=0n", "a_(n)=((sin (pi n))/(n))"] {
        let e = Sheet::new(&[a, "@mlim((a_(n)),(0)) (1+a_(n))^(((1)/(a_(n))))"]).error(1);
        assert!(e.contains("ちょうど"), "{e}");
    }
}

#[test]
fn unreachable_targets_are_errors() {
    // x² + y² は −1 に近づけない
    let e = Sheet::new(&["@mlim((x^(2)+y^(2)),(-1)) x"]).error(0);
    assert!(e.contains("近づき方が見つかりません"), "{e}");
}

// ---------------------------------------------------------------- パネルと図

#[test]
fn the_panel_shows_the_band_and_the_circle() {
    let rows = [format!("@mlim((x^(2)+y^(2)),(0)) {RIDGE}")];
    let s = Sheet::new(&[&rows[0]]).scene(0);
    s.check().unwrap();
    let g = &s.graphs[0];
    assert!(s.band && g.log[0] && g.follow == Follow::Frames);
    // 横は δ = 2^{-1}, 2^{-2}, …、縦は広がりの下端と上端
    assert_eq!((g.xs[0], g.xs[1]), (0.5, 0.25));
    assert!(g.series[0].ys.iter().zip(&g.series[1].ys).all(|(hi, lo)| (hi - 0.5).abs() < 1e-3 && (lo + 0.5).abs() < 1e-3));
    let f = s.frames.as_ref().unwrap();
    assert_eq!(f.name, "δ");
    assert_eq!(f.times, g.xs);
    // 図の輪は x² + y² = δ
    let line = view::points(&s.lines[0]);
    let on: Vec<_> = line.iter().filter(|p| p[0].is_finite()).collect();
    assert!(on.len() > 60 && on.iter().all(|p| (p[0] * p[0] + p[1] * p[1] - f.times[f.at]).abs() < 0.01 * f.times[f.at]));
}

#[test]
fn a_closing_band_gets_narrower() {
    let s = has(&["@mlim((x^(2)+y^(2)),(0)) ((x^(2) y)/(x^(2)+y^(2)))"], 0.0, 1e-6);
    let g = &s.graphs[0];
    let width: Vec<f64> = g.series[0].ys.iter().zip(&g.series[1].ys).map(|(hi, lo)| hi - lo).collect();
    assert!(width.windows(2).all(|w| w[1] <= w[0]) && width[20] < 0.01 * width[0], "{width:?}");
}

#[test]
fn settings_change_the_steps_and_the_picture() {
    let row = "@mlim((x^(2)+y^(2)),(0)) ((xy)/(x^(2)+y^(2)))";
    let s = Sheet::new(&[row]).set("steps", 12).scene(0);
    assert_eq!(s.graphs[0].xs.len(), 12);
    let s = Sheet::new(&[row]).set("show", "none").scene(0);
    assert!(s.lines.is_empty() && s.points.is_empty() && s.graphs.len() == 1);
    // 3D では、輪を値の高さに持ち上げる
    let s = Sheet::new(&[row]).solid().scene(0);
    assert!(view::points(&s.lines[0]).iter().any(|p| p[2].abs() > 0.3));
}

#[test]
fn the_kind_is_enough_when_no_picture_is_needed() {
    let m = Sheet::new(&[INVERSE, "@mlim((a_(n)),(0)) (1+a_(n))^(((1)/(a_(n))))"]).mesh(1);
    assert!(m.kind().contains("極限 ≈ 2.71828"), "{}", m.kind());
}

// ---------------------------------------------------------------- 厳密な値

/// 厳密値の道の答え（LaTeX）
fn exact(rows: &[&str]) -> String {
    let r = graph_core::exact_eval(rows[rows.len() - 1], &rows.join("\n"), "", &[], 0.0);
    format!("{}{}", r.latex(), if r.latex().is_empty() { r.reason() } else { String::new() })
}

#[test]
fn exact_values() {
    let power = "@mlim((a_(n)),(0)) (1+a_(n))^(((1)/(a_(n))))";
    assert_eq!(exact(&[INVERSE, power]), "e");
    assert_eq!(exact(&["@mlim((x^(2)+y^(2)),(0)) ((sin (x^(2)+y^(2)))/(3(x^(2)+y^(2))))"]), r"\frac{1}{3}");
    assert_eq!(exact(&["@mlim((@norm(x)),(∞)) ((atan(@norm(x)))/(2))"]), r"\frac{\pi}{4}");
    // 量だけの式でない: n a_n² = 1/n → 0、x²y/(x² + y²) → 0（はさみうち）
    assert_eq!(exact(&[INVERSE, "@mlim((a_(n)),(0)) (3+n (a_(n))^(2))"]), "3");
    assert_eq!(exact(&["@mlim((x^(2)+y^(2)),(0)) ((x^(2) y)/(x^(2)+y^(2)))"]), "0");
    // 無い極限に値を付けない
    assert!(!exact(&[&format!("@mlim((x^(2)+y^(2)),(0)) {RIDGE}")]).starts_with('0'));
    assert_ne!(exact(&["a_(n)=1+((1)/(n))", power]), "e");
}

// ---------------------------------------------------------------- 口のまわり

#[test]
fn a_body_that_uses_coordinates_becomes_a_curve() {
    // (1 + x a)^{1/a} → e^x（量だけの式なので、点ごとの極限になる）
    near(value(&[INVERSE, "@mlim((a_(n)),(0)) (1+x a_(n))^(((1)/(a_(n))))"]), 0.7f64.exp(), 1e-6);
    // 量だけの式でなければ、書けないと言う
    let e = refused(&["@mlim((u^(2)+v^(2)),(0)) ((x u)/(u^(2)+v^(2)))"]);
    assert!(e.contains("座標を使う"), "{e}");
}

#[test]
fn the_norm_of_a_number_is_its_size() {
    near(value(&["@norm(-3x)"]), 2.1, 1e-12);
    assert!(refused(&["@norm({vec_u})"]).contains("@norm"));
}

#[test]
fn unbounded_inside_every_circle() {
    // 円の上で x = 0 に寄ると限りなく大きい
    let s = scene(&["@mlim((x^(2)+y^(2)),(0)) ((1)/(x))"]);
    assert_eq!(s.kind, "極限なし（近づき方で −∞ から +∞ まで）");
    s.check().unwrap();
}

#[test]
fn a_partition_can_be_added_as_another_source() {
    use graph_core::netlimit::spread::{delta, judge, End, Nearby, Shell, Verdict};
    // RL6 の形の見本: 幅 |Δ| の等分での x² の下の和・上の和（1/3 ∓ |Δ|/2 + |Δ|²/6）
    struct Sums;
    impl Nearby for Sums {
        fn shell(&mut self, k: usize) -> Result<Option<Shell>, String> {
            let h = delta(k);
            let end = |s: f64| End { e: 1.0 / 3.0 + s * h / 2.0 + h * h / 6.0, noise: 1e-16, at: vec![1.0 / h] };
            Ok(Some(Shell { k, lo: end(-1.0), hi: end(1.0) }))
        }
    }
    let shells: Vec<Shell> = (1..=16).filter_map(|k| Sums.shell(k).unwrap()).collect();
    assert!(matches!(judge(&shells, None), Verdict::Value(v) if (v - 1.0 / 3.0).abs() < 1e-5));
}

// ---------------------------------------------------------------- 標本では見落としやすいもの

#[test]
fn a_pole_on_a_thin_curve_is_found() {
    // y = x − c x³ に沿うと 2/c に近づく（c はどんな数でも）。45° のごく細い所だけ
    let s = scene(&["@mlim((x^(2)+y^(2)),(0)) ((x^(3)+y^(3))/(x-y))"]);
    assert_eq!(s.kind, "極限なし（近づき方で −∞ から +∞ まで）", "{:?}", s.notes);
    // 3 変数: 平面 x + y + z = 0 のそば
    let s = scene(&["@mlim((x^(2)+y^(2)+z^(2)),(0)) ((x^(2))/(x+y+z))"]);
    assert_eq!(s.kind, "極限なし（近づき方で −∞ から +∞ まで）", "{:?}", s.notes);
    // 分母は 0 になるが、分子も一緒に 0: (x³ − y³)/(x − y) = x² + xy + y² → 0
    has(&["@mlim((x^(2)+y^(2)),(0)) ((x^(3)-y^(3))/(x-y))"], 0.0, 1e-6);
    // 分母が 0 に近いだけの所は、限りなく大きくはならない: 値は 1 まで、±√2/4 まで
    differs(&["@mlim((x^(2)+y^(2)),(0)) ((x^(4))/((x-y^(2))^(2)+x^(4)))"], "0", "1");
    differs(&["@mlim((x^(2)+y^(2)+z^(2)),(0)) ((x y^(2) z^(2))/(x^(2)+y^(8)+z^(8)))"], "−0.35355", "0.35355");
    // 尾根が x = y の上（値 1）、ほかの直線では 0
    differs(&["@mlim((x^(2)+y^(2)),(0)) ((x^(2) y^(2))/(x^(2) y^(2)+(x-y)^(2)))"], "0", "1");
}

#[test]
fn targets_that_form_a_curve_are_walked() {
    // 単位円に近づくと、x は −1 から 1 まで
    differs(&["@mlim((x^(2)+y^(2)),(1)) x"], "−1", "1");
    differs(&["@mlim((x+y),(0)) (x+y+cos x)"], "−1", "1");
    // 直線の上をどこまでも: x は限りなく、arctan x は ±π/2 まで
    differs(&["@mlim((x+y),(0)) x"], "−∞", "+∞");
    differs(&["@mlim((x+y),(0)) atan(x)"], "−1.571", "1.571");
    // x² − y² < 0 の側では (x − y)/(x + y) = (x² − y²)/(x + y)² < 0
    differs(&["@mlim((x^(2)-y^(2)),(0),-1) ((x-y)/(x+y))"], "−∞", "0");
    has(&["@mlim((x^(2)+y^(2)),(1)) ((x^(2)+y^(2)-1)^(2)+3)"], 3.0, 1e-6);
}

#[test]
fn sampled_ends_are_rounded_to_what_is_known() {
    // sin n は [−1, 1] に詰まっている（標本の端は 0.99998 など）
    differs(&[INVERSE, "@mlim((a_(n)),(0)) sin(n)"], "−1", "1");
    // 小さい振れも 0 とは言わない
    let s = scene(&["@mlim((x^(2)+y^(2)),(0)) 0.000000001 sin(((1)/(x^(2)+y^(2))))"]);
    assert_eq!(s.kind, "極限なし（近づき方で −1.0×10⁻⁹ から 1.0×10⁻⁹ まで）");
}

#[test]
fn a_body_without_values_is_an_error() {
    let e = Sheet::new(&["@mlim((x^(2)+y^(2)),(0)) sqrt(-1-x^(2))"]).error(0);
    assert!(e.contains("値が見つかりません"), "{e}");
}

#[test]
fn the_ends_sit_on_the_points_in_a_thin_box() {
    // 2D の絵で、奥行きの範囲が狭くても、端の点は値の高さに置く（|a_n| < 1/2 で最大は n = 3 の (−1/3, 27/8)、最小は n = 4）
    let mut sheet = Sheet::new(&["a_(n)=(((-1)^(n))/(n))", "@mlim((a_(n)),(0)) (1+a_(n))^(((1)/(a_(n))))"]);
    sheet.view = [-1.0, 1.0, -1.0, 5.0, -2.0, 2.0];
    let s = sheet.scene(1);
    let at = |name: &str| s.points.iter().find(|l| l.name == name).map(|l| l.points[..2].to_vec()).unwrap();
    let near = |a: Vec<f64>, b: [f64; 2]| assert!((a[0] - b[0]).abs() < 1e-9 && (a[1] - b[1]).abs() < 1e-9, "{a:?} {b:?}");
    near(at("値が最大の所"), [-1.0 / 3.0, 27.0 / 8.0]);
    near(at("値が最小の所"), [0.25, 1.25f64.powi(4)]);
    assert!(s.notes.iter().any(|n| n.contains("0 の差が δ より小さい所")), "{:?}", s.notes);
}
