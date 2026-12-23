//! 分割の幅が 0 に近づく極限（文書 28 の RL6。`core/src/netlimit/partitions.rs`）のテスト。答えはどれも手で計算したもの
//! （文書 28 の 2.3a・2.4・2.8 の表と、ここで足した例）
#[path = "common/view.rs"]
mod view;

use graph_core::scene::{Follow, Scene, Target};
use view::Sheet;

const F: &str = "f(x)=x^(2)";
const DELTA: &str = "{Delta} =[0,0.3,0.5,1]";
const ZETA: &str = "{zeta}_(k)∈[x_(k-1),x_(k)]";
/// $\mathbf1_{\mathbb Q}$
const Q: &str = "f(x)= @indicator( @cases(1, x∈ℚ; 0) )";
const TO0: &str = "@mlim((abs( {Delta} )),(0))";
const R: &str = "R(f, {Delta} , {zeta} )";

fn sheet(rows: &[&str], last: &str, sets: &[(&str, &str)]) -> Sheet {
    let rows: Vec<&str> = rows.iter().copied().chain([last]).collect();
    sets.iter().fold(Sheet::new(&rows), |s, (k, v)| s.set(k, v))
}

/// 行だけの極限の絵
fn scene(rows: &[&str], last: &str, sets: &[(&str, &str)]) -> Scene {
    sheet(rows, last, sets).scene(rows.len())
}

/// 式の中の値 `y=…`
fn value(rows: &[&str], last: &str, sets: &[(&str, &str)]) -> f64 {
    sheet(rows, &format!("y={last}"), sets).graph(rows.len(), &[0.3])[0]
}

fn refused(rows: &[&str], last: &str, sets: &[(&str, &str)]) -> String {
    sheet(rows, &format!("y={last}"), sets).error(rows.len())
}

#[track_caller]
fn near(got: f64, want: f64, tol: f64) {
    assert!((got - want).abs() <= tol, "{got} は {want} のはず");
}

fn notes(s: &Scene) -> String {
    format!("{}\n{}", s.kind, s.notes.join("\n"))
}

#[track_caller]
fn has(s: &Scene, text: &str) {
    assert!(notes(s).contains(text), "「{text}」が無い:\n{}", notes(s));
}

const RULES: [&str; 8] = ["left", "right", "middle", "share", "random", "rational", "irrational", "any"];

// ---------------------------------------------------------------- 書き方

#[test]
fn every_way_to_write_the_width() {
    // ∫_0^1 x² dx = 1/3
    for q in ["abs( {Delta} )", "@norm({Delta})", "d( {Delta} )", " {mesh} ( {Delta} )", " @mesh(x) "] {
        let row = format!("@mlim(({q}),(0)) {R}");
        near(value(&[F, DELTA, ZETA], &row, &[]), 1.0 / 3.0, 1e-12);
        let s = scene(&[F, DELTA, ZETA], &row, &[]);
        assert!(s.kind.starts_with("極限 ≈ 0.333333"), "{}", s.kind);
    }
    // 0 へ右から（|Δ| > 0 なので同じ）
    near(value(&[F, DELTA, ZETA], &format!("@mlim((abs( {{Delta}} )),(0),1) {R}"), &[]), 1.0 / 3.0, 1e-12);
    // ほかの名前: ∫_0^2 x³ dx = 4
    near(value(&["P= {partition} ([0,2],3)"], "@mlim((abs(P)),(0)) R(x^(3),P)", &[]), 4.0, 1e-12);
    near(value(&[F, "{Delta}_1 =[0,0.5,3]"], "@mlim((abs( {Delta}_1 )),(0)) R(f, {Delta}_1 )", &[]), 9.0, 1e-11);
}

#[test]
fn what_cannot_be_written() {
    let e = |rows: &[&str], last: &str| sheet(rows, last, &[]).error(rows.len());
    assert!(e(&[F], &format!("{TO0} R(f, {{Delta}} )")).contains("Δ を決める行がありません"));
    assert!(e(&[F, DELTA], "@mlim((abs( {Delta} )),(1)) R(f, {Delta} )").contains("0 に近づける"));
    assert!(e(&[F, "{Delta}_(n) = {partition} ([0,1],n)"], "@mlim((abs( {Delta}_(n) )),(0)) R(f, {Delta}_(n) )").contains("lim_{n→∞}"));
    // 点ごとの極限（座標を使う中身）は、まだ
    let c = e(&[F, DELTA], &format!("y={TO0} (x+R(f, {{Delta}} ))"));
    assert!(c.contains("座標を使う"), "{c}");
}

// ---------------------------------------------------------------- 2 段の答え

#[test]
fn an_integrable_function_has_one_limit_for_every_choice() {
    for pick in RULES {
        let sets = [("@zeta pick", pick)];
        near(value(&[F, DELTA, ZETA], &format!("{TO0} {R}"), &sets), 1.0 / 3.0, 1e-12);
        let s = scene(&[F, DELTA, ZETA], &format!("{TO0} {R}"), &sets);
        assert!(s.kind.contains("0.333333（どの選び方でも）"), "{pick}: {}", s.kind);
        has(&s, "リーマン積分できる");
        has(&s, "証明ずみ");
        // 積分の形と厳密値
        has(&s, "\\int_{0}^{1}x^{2}\\,dx=\\frac{1}{3}");
        has(&s, "\\lim_{\\left|\\Delta\\right|\\to0}R\\left(f,\\Delta,\\zeta\\right)=");
        has(&s, "数値判定");
    }
}

#[test]
fn points_picked_by_hand_keep_their_share() {
    // 手で選んだもの（⚙ の割合）・並べて書いたもの
    let sets = [("@zeta at.1", "0.9"), ("@zeta at.3", "0.1")];
    near(value(&[F, DELTA, ZETA], &format!("{TO0} {R}"), &sets), 1.0 / 3.0, 1e-12);
    let rows = [F, DELTA, "{zeta} =[0.1,0.4,0.9]"];
    let s = scene(&rows, &format!("{TO0} {R}"), &[]);
    assert!(s.kind.contains("0.333333（どの選び方でも）"), "{}", s.kind);
    has(&s, "割合");
    near(value(&rows, &format!("{TO0} @sum(k,1,3) f( {{zeta}}_(k)) @lap x_(k)"), &[]), 1.0 / 3.0, 1e-12);
    // 𝟏_ℚ では、並べた点からは決まらない
    let s = scene(&[Q, DELTA, "{zeta} =[0.1,0.4,0.9]"], &format!("{TO0} {R}"), &[]);
    has(&s, "決められません");
    has(&s, "選び方で 0 から 1 まで");
}

#[test]
fn the_dirichlet_function_depends_on_the_choice() {
    let row = format!("{TO0} {R}");
    let at = |pick: &str| scene(&[Q, DELTA, ZETA], &row, &[("@zeta pick", pick)]);
    // 有理数から → 1、無理数から → 0
    for (pick, want) in [("rational", 1.0), ("irrational", 0.0)] {
        assert_eq!(value(&[Q, DELTA, ZETA], &row, &[("@zeta pick", pick)]), want);
        let s = at(pick);
        assert_eq!(s.kind, format!("極限 ≈ {want}（この選び方のとき）"));
        has(&s, "選び方で 0 から 1 まで変わります（リーマン積分できない");
        has(&s, "証明ずみ");
        assert!(!notes(&s).contains("\\int"), "{}", notes(&s));
    }
    // 任意: 値の所に範囲
    let s = at("any");
    assert_eq!(s.kind, "極限なし（代表点の選び方で 0 から 1 まで）");
    let e = refused(&[Q, DELTA, ZETA], &row, &[("@zeta pick", "any")]);
    assert!(e.contains("極限は決まりません") && e.contains("0 から 1 まで"), "{e}");
    // 左端は、分割の点が有理数なら 1、無理数なら 0 の近く: 分割の作り方で違う
    assert_eq!(at("left").kind, "極限なし（分割の作り方で 0 から 1 まで）");
}

#[test]
fn an_unbounded_function_is_not_integrable() {
    // 1/√x: 右端の和は 2 に近づき、上の和はいつも ∞、下の和は 2 へ
    let rows = ["f(x)=((1)/(sqrt(x)))", "{Delta} = {partition} ([0,1],4)", ZETA];
    let s = scene(&rows, &format!("{TO0} {R}"), &[("@zeta pick", "right")]);
    assert_eq!(s.kind, "極限 ≈ 2（この選び方のとき）", "{}", notes(&s));
    has(&s, "選び方で 2 から +∞ まで変わります");
    // 左端は x = 0 で値が無い。それでも、選び方の話はする
    let s = scene(&rows, &format!("{TO0} {R}"), &[("@zeta pick", "left")]);
    has(&s, "この行の選び方では計算できません");
    has(&s, "選び方で 2 から +∞ まで変わります");
}

#[test]
fn a_jump_does_not_matter() {
    // ⌊x⌋ の [0, 5/2]: 0 + 1 + 2·(1/2) = 2
    let s = scene(&["{Delta} =[0,1.2,2.5]"], &format!("{TO0} R(floor(x), {{Delta}} )"), &[]);
    assert!(s.kind.starts_with("極限 = 2"), "{}", notes(&s));
    has(&s, "不連続点は 2 個");
}

// ---------------------------------------------------------------- 分割から決まる数なら何でも

#[test]
fn any_number_made_from_the_partition() {
    let rows = [F, DELTA, ZETA];
    let at = |e: &str| value(&rows, &format!("{TO0} {e}"), &[]);
    let third = 1.0 / 3.0;
    // 本来の形・|Δ| と一緒に
    near(at("@sum(k,1,n) f( {zeta}_(k)) @lap x_(k)"), third, 1e-12);
    near(at("@sum(k,1,n) f( {zeta}_(k))(x_(k)-x_(k-1))"), third, 1e-12);
    // 2R + 1 → 5/3、R − U → 0、R² → 1/9
    near(at(&format!("(2{R}+1)")), 5.0 / 3.0, 1e-12);
    near(at(&format!("({R}-U(f, {{Delta}} ))")), 0.0, 1e-12);
    near(at(&format!("{R}^(2)")), 1.0 / 9.0, 1e-12);
    near(at(&format!("({R}+abs( {{Delta}} ))")), third, 1e-12);
    // Σ(Δx_k)² ≤ |Δ|(b − a) → 0
    near(at("@sum(k,1,n) ( @lap x_(k))^(2)"), 0.0, 1e-9);
    // 式で書いた真ん中の点・端の差の和 x_n² − x_0² = 1
    near(at("@sum(k,1,n) f(((x_(k-1)+x_(k))/(2))) @lap x_(k)"), third, 1e-9);
    near(at("@sum(k,1,n) (f(x_(k))-f(x_(k-1)))"), 1.0, 1e-9);
    // Σ 2x_k Δx_k は、上の形でなくても ∫ 2x dx = 1
    near(at("@sum(k,1,n) (x_(k)+x_(k-1))( @lap x_(k))"), 1.0, 1e-9);
    // Π(1 + Δx_k) → e^{1−0}
    near(at("@prod(k,1,n) (1+ @lap x_(k))"), std::f64::consts::E, 1e-6);
    // 5/3 の厳密値と、どの選び方でも
    let s = scene(&rows, &format!("{TO0} (2{R}+1)"), &[]);
    has(&s, "\\frac{5}{3}");
    has(&s, "どの選び方でも 1.66667 です");
    // 𝟏_ℚ の 2R + 1 は、選び方で 1 から 3
    let s = scene(&[Q, DELTA, ZETA], &format!("{TO0} (2{R}+1)"), &[("@zeta pick", "rational")]);
    assert_eq!(s.kind, "極限 ≈ 3（この選び方のとき）");
    has(&s, "選び方で 1 から 3 まで変わります");
}

#[test]
fn the_number_of_points_and_the_length_of_a_broken_line() {
    // 区間の数 → ∞。n |Δ| は等分なら 1、片側を細かくすればいくらでも大きい
    let s = scene(&[DELTA], &format!("{TO0} n"), &[]);
    assert_eq!(s.kind, "極限 = +∞");
    let s = scene(&[DELTA], &format!("{TO0} n abs( {{Delta}} )"), &[]);
    assert_eq!(s.kind, "極限なし（分割の作り方で 1 から +∞ まで）", "{}", notes(&s));
    // 折れ線の長さ: y = (2/3) x^{3/2}（0 ≤ x ≤ 3）は ∫ √(1 + x) dx = (2/3)(8 − 1) = 14/3
    let rows = ["f(x)=((2)/(3))x^(((3)/(2)))", "{Delta} =[0,1,3]"];
    let row = format!("{TO0} @sum(k,1,n) sqrt(( @lap x_(k))^(2)+(f(x_(k))-f(x_(k-1)))^(2))");
    near(value(&rows, &row, &[]), 14.0 / 3.0, 1e-6);
    // 直線 y = 3x/4 なら、どの分割でも 5/4
    near(value(&["f(x)=((3)/(4))x", DELTA], &row, &[]), 1.25, 1e-12);
}

#[test]
fn a_slider_for_the_number_of_intervals() {
    // Δ = partition([0,1], n) の n は、細かくした分割の区間の数
    let rows = [F, "{Delta} = {partition} ([0,1],n)", ZETA, &format!("y={TO0} @sum(k,1,n) f( {{zeta}}_(k)) @lap x_(k)")];
    near(Sheet::new(&rows).param("n", 4.0).graph(3, &[0.0])[0], 1.0 / 3.0, 1e-12);
    // 終わりを数 3 で書いても
    near(value(&[F, DELTA, ZETA], &format!("{TO0} @sum(k,1,3) f( {{zeta}}_(k)) @lap x_(k)"), &[]), 1.0 / 3.0, 1e-12);
    // 端がスライダー: ∫_0^c x² = c³/3
    let rows = [F, "{Delta} =[0,1,c]", &format!("y={TO0} R(f, {{Delta}} )")];
    near(Sheet::new(&rows).param("c", 2.0).graph(2, &[0.0])[0], 8.0 / 3.0, 1e-11);
}

#[test]
fn stieltjes_sums() {
    // ∫_0^1 x d(x²) = 2/3、∫_0^2 x d⌊x⌋ = 1 + 2 = 3
    let rows = ["f(x)=x", "g(x)=x^(2)", DELTA, ZETA];
    near(value(&rows, &format!("{TO0} R(f, {{Delta}} , {{zeta}} ;g)"), &[]), 2.0 / 3.0, 1e-6);
    let rows = ["f(x)=x", "g(x)=floor(x)", "{Delta} =[0,0.7,2]", ZETA];
    let s = scene(&rows, &format!("{TO0} R(f, {{Delta}} , {{zeta}} ;g)"), &[]);
    assert!(s.kind.starts_with("極限 ≈ 3"), "{}", notes(&s));
    // ⌊x⌋ d⌊x⌋: x = 1・2 の跳びで、代表点の側によって 0 か 1・1 か 2 → 1 から 3
    let rows = ["f(x)=floor(x)", "g(x)=floor(x)", "{Delta} =[0,0.7,2]", ZETA];
    let s = scene(&rows, &format!("{TO0} R(f, {{Delta}} , {{zeta}} ;g)"), &[("@zeta pick", "any")]);
    assert_eq!(s.kind, "極限なし（代表点の選び方で 1 から 3 まで）", "{}", notes(&s));
}

// ---------------------------------------------------------------- 上限・下限

#[test]
fn upper_and_lower_sums() {
    let up = |rows: &[&str], e: &str| value(rows, e, &[]);
    near(up(&[F, DELTA], &format!("{TO0} U(f, {{Delta}} )")), 1.0 / 3.0, 1e-12);
    near(up(&[F, DELTA], &format!("{TO0} conj(S) (f, {{Delta}} )")), 1.0 / 3.0, 1e-12);
    assert_eq!(up(&[Q, DELTA], &format!("{TO0} U(f, {{Delta}} )")), 1.0);
    assert_eq!(up(&[Q, DELTA], &format!("{TO0} L(f, {{Delta}} )")), 0.0);
    // x·𝟏_ℚ: 上積分 1/2・下積分 0
    let xq = "f(x)=x @indicator( @cases(1, x∈ℚ; 0) )";
    near(up(&[xq, DELTA], &format!("{TO0} U(f, {{Delta}} )")), 0.5, 1e-12);
    let s = scene(&[xq, DELTA], &format!("{TO0} (U(f, {{Delta}} )-L(f, {{Delta}} ))"), &[]);
    has(&s, "\\frac{1}{2}");
    assert!(!notes(&s).contains("選び方"), "{}", notes(&s));
}

#[test]
fn suprema_inside_and_outside_the_limit() {
    let up = "@choicesup({zeta})";
    let low = "@choiceinf({zeta})";
    let third = 1.0 / 3.0;
    let rows = [F, DELTA, ZETA];
    for e in [format!("{TO0} {up} {R}"), format!("{TO0} {low} {R}"), format!("{up} {TO0} {R}"), format!("{low} {TO0} {R}")] {
        near(value(&rows, &e, &[]), third, 1e-12);
    }
    near(value(&rows, "@infpart U(f, {Delta} )", &[]), third, 1e-12);
    // 𝟏_ℚ: 上は 1、下は 0。sup − inf は 1
    let rows = [Q, DELTA, ZETA];
    for (e, want) in [(format!("{TO0} {up} {R}"), 1.0), (format!("{TO0} {low} {R}"), 0.0), (format!("{up} {TO0} {R}"), 1.0), (format!("{low} {TO0} {R}"), 0.0), (format!("{TO0} ({up} {R}- {low} {R})"), 1.0)] {
        assert_eq!(value(&rows, &e, &[]), want, "{e}");
    }
    let s = scene(&rows, &format!("{up} {TO0} {R}"), &[]);
    has(&s, "極限の上限 ≈ 1");
    has(&s, "選び方で 0 から 1 まで");
    let s = scene(&[F, DELTA, ZETA], &format!("{up} {TO0} {R}"), &[]);
    has(&s, "\\sup_{\\zeta}\\lim");
    has(&s, "\\frac{1}{3}");
}

// ---------------------------------------------------------------- 分割が 2 つ以上

#[test]
fn two_partitions_at_once() {
    let to = "@mlim((abs( {Delta}_1 ),abs( {Delta}_2 )),(0,0))";
    let rows = [F, "{Delta}_1 =[0,0.4,1]", "{Delta}_2 =[0,1,2]"];
    // (1/3)·(8/3) = 8/9
    near(value(&rows, &format!("{to} R(f, {{Delta}}_1 )R(f, {{Delta}}_2 )"), &[]), 8.0 / 9.0, 1e-12);
    // 幅の比は、近づき方で違う
    let s = scene(&rows, &format!("{to} ((abs( {{Delta}}_1 ))/(abs( {{Delta}}_2 )))"), &[]);
    assert!(s.kind.starts_with("極限なし（分割の作り方で"), "{}", s.kind);
    // 片方しか近づかないときは、使っていない分割だと言う
    let s = scene(&rows, "@mlim((abs( {Delta}_2 )),(0)) R(f, {Delta}_1 )", &[]);
    has(&s, "使っていない");
}

// ---------------------------------------------------------------- 厳密値の道

#[test]
fn exact_values_only_when_every_choice_agrees() {
    let exact = |rows: &[&str], last: &str| {
        let rows: Vec<&str> = rows.iter().copied().chain([last]).collect();
        let r = graph_core::exact_eval(last, &rows.join("\n"), "", &[], "", 0.0);
        r.latex()
    };
    assert_eq!(exact(&[F, DELTA, ZETA], &format!("{TO0} {R}")), r"\frac{1}{3}");
    assert_eq!(exact(&[F, DELTA, ZETA], &format!("{TO0} (2{R}+1)")), r"\frac{5}{3}");
    // e^x の [0, 2]: e² − 1
    assert_eq!(exact(&["{Delta} =[0,1,2]"], &format!("{TO0} R(e^(x), {{Delta}} )")), "e^{2}-1");
    // ⚙ の選び方は厳密値の計算に届かないので、選び方で変わる値は出さない
    assert_eq!(exact(&[Q, DELTA, ZETA], &format!("{TO0} {R}")), "");
}

// ---------------------------------------------------------------- 絵

#[test]
fn the_band_closes_or_stays_open() {
    let s = scene(&[F, DELTA, ZETA], &format!("{TO0} {R}"), &[]);
    let g = &s.graphs[0];
    assert!(s.band && g.follow == Follow::Frames && g.log == [true, false]);
    assert_eq!(g.series[0].name, "上の和");
    assert_eq!(g.series[1].name, "下の和");
    let width = |s: &Scene, k: usize| s.graphs[0].series[0].ys[k] - s.graphs[0].series[1].ys[k];
    let last = g.xs.len() - 1;
    // x² の上の和 − 下の和 ≤ |Δ|·(1 − 0) < δ
    assert!(width(&s, 0) > 0.1 && (0.0..g.xs[last]).contains(&width(&s, last)), "{:?}", g.series);
    // どの段でも、極限は帯の中
    assert!((0..=last).all(|k| g.series[1].ys[k] <= 1.0 / 3.0 && 1.0 / 3.0 <= g.series[0].ys[k]));
    let q = scene(&[Q, DELTA, ZETA], &format!("{TO0} {R}"), &[("@zeta pick", "rational")]);
    assert_eq!(width(&q, last), 1.0);
}

#[test]
fn points_written_by_a_formula_follow_the_partition() {
    // ζ_k = (x_{k−1} + x_k)/2 の行。n 等分の真ん中の和は 1/3 − 1/(12n²)（等分は 4, 8, 16, … 個）
    let rows = [F, DELTA, "{zeta}_(k)=((x_(k-1)+x_(k))/(2))"];
    let s = scene(&rows, &format!("{TO0} {R}"), &[]);
    let even = &s.graphs[0].series.iter().find(|v| v.name.contains("この選び方")).unwrap().ys;
    for (k, v) in even.iter().enumerate() {
        let n = 4.0 * (k as f64).exp2();
        near(*v, 1.0 / 3.0 - 1.0 / (12.0 * n * n), 1e-12);
    }
    // 図の短冊も: 初めの小区間 [0, 0.3] の高さは 0.15²
    let bars = s.fills.iter().find(|l| l.name == "短冊").unwrap();
    let top = bars.points.chunks(3).filter(|p| p[0] < 0.1).map(|p| p[1]).fold(0.0, f64::max);
    near(top, 0.0225, 1e-9);
}

#[test]
fn playing_makes_the_bars_finer() {
    let s = scene(&[F, DELTA, ZETA], &format!("{TO0} {R}"), &[]);
    let f = s.frames.as_ref().unwrap();
    assert_eq!(f.times.len(), s.graphs[0].xs.len());
    assert_eq!(f.texts.len(), f.times.len());
    // 塗り（帯と短冊）は、どれもコマごとに点の数がそろう。初めのコマは |Δ| < 1/2 の短冊
    let mut fills = 0;
    for t in &f.tracks {
        let n = match t.target {
            Target::Fills(k) => {
                fills += 1;
                s.fills[k].points.len()
            }
            Target::Lines(k) => s.lines[k].points.len(),
            _ => continue,
        };
        assert_eq!(t.data.len(), n * f.times.len());
    }
    assert_eq!(fills, 2);
    // [0, 0.3]・[0.3, 0.5]・[0.5, 1] のうち、幅が 1/2 の [0.5, 1] だけを 2 つに: 4 個。|Δ| < 1/4 なら 2 + 1 + 3 = 6 個
    assert!(f.texts[0].contains("小区間 4 個"), "{}", f.texts[0]);
    assert!(f.texts[1].contains("小区間 6 個"), "{}", f.texts[1]);
    // ⚙ で短冊だけ・描かない・段の数
    let none = scene(&[F, DELTA, ZETA], &format!("{TO0} {R}"), &[("show", "none")]);
    // 空の塗りの層だけ（⚙ の「面の濃さ」の欄が消えないように）
    assert!(none.fills.iter().all(|l| l.points.is_empty()) && none.fills.len() == 1 && none.lines.is_empty());
    let bars = scene(&[F, DELTA, ZETA], &format!("{TO0} {R}"), &[("show", "ring"), ("steps", "7")]);
    assert_eq!(bars.fills.len(), 1);
    assert_eq!(bars.graphs[0].xs.len(), 7);
}

#[test]
fn the_picture_reaches_the_screen() {
    let row = format!("{TO0} {R}");
    let m = Sheet::new(&[F, DELTA, ZETA, &row]).mesh(3);
    assert!(m.kind().contains("0.333333"), "{}", m.kind());
}

// ---------------------------------------------------------------- n → ∞ と |Δ| → 0 は別のもの

/// $[0,\frac12]$ を割らずに、残りを n 等分
const UNEVEN: [&str; 2] = ["x_(k)= @cases(0, k=0; ((1)/(2))+((k-1)/(2n)), k>0)", "{Delta} = @nodes(x_(k),k,0,n+1)"];

#[test]
fn an_index_going_to_infinity_does_not_narrow_the_partition() {
    let rows = [F, UNEVEN[0], UNEVEN[1], "@lim(n,∞) R(f, {Delta} )"];
    let s = Sheet::new(&rows).param("n", 4.0).scene(3);
    assert!(s.kind.contains("0.291667"), "{}", notes(&s));
    has(&s, "\\frac{7}{24}");
    has(&s, "|Δ| は 0.5 のままで、0 に近づきません");
    has(&s, "0.333333");
    // 式の中でも。|Δ| → 0 なら 1/3
    let y = format!("y={}", rows[3]);
    near(Sheet::new(&[F, UNEVEN[0], UNEVEN[1], &y]).param("n", 4.0).graph(3, &[0.0])[0], 7.0 / 24.0, 1e-9);
    let y = format!("y={TO0} R(f, {{Delta}} )");
    near(Sheet::new(&[F, UNEVEN[0], UNEVEN[1], &y]).param("n", 4.0).graph(3, &[0.0])[0], 1.0 / 3.0, 1e-12);
    // 右端なら 1/4·1/2 + 7/24 = 5/12
    let rows = [F, UNEVEN[0], UNEVEN[1], ZETA, "y=@lim(n,∞) R(f, {Delta} , {zeta} )"];
    near(Sheet::new(&rows).param("n", 4.0).set("@zeta pick", "right").graph(4, &[0.0])[0], 5.0 / 12.0, 1e-9);
    // 任意なら 7/24 から 5/12
    let e = Sheet::new(&rows).param("n", 4.0).set("@zeta pick", "any").error(4);
    assert!(e.contains("0.291667 から 0.416667"), "{e}");
}

#[test]
fn an_index_that_narrows_the_partition() {
    // スライダー n の等分・番号つきの分割 Δ_n: 1/3
    for rows in [[F, "{Delta} = {partition} ([0,1],n)", "@lim(n,∞) R(f, {Delta} )"], [F, "{Delta}_(n) = {partition} ([0,1],n)", "@lim(n,∞) R(f, {Delta}_(n) )"]] {
        let s = Sheet::new(&rows).param("n", 4.0).scene(2);
        has(&s, "0 に近づきます");
        has(&s, "\\frac{1}{3}");
        let y = format!("y={}", rows[2]);
        near(Sheet::new(&[rows[0], rows[1], &y]).param("n", 4.0).graph(2, &[0.0])[0], 1.0 / 3.0, 1e-12);
    }
    // 2^n 等分
    let y = "y=@lim(n,∞) R(f, {Delta}_(n) )";
    near(Sheet::new(&[F, "{Delta}_(n) = {partition} ([0,1],2^(n))", y]).graph(2, &[0.0])[0], 1.0 / 3.0, 1e-9);
}

#[test]
fn a_partition_without_the_index_does_not_change() {
    // Δ = [0, 0.3, 0.5, 1] の左端の和 0.143 のまま。0 に近づかないと知らせる
    let look = Sheet::new(&[F, DELTA, "@lim(n,∞) R(f, {Delta} )"]).read(2).unwrap();
    let over = look.over.expect("知らせ");
    assert!(over.notes[0].contains("0.5 のままで、0 に近づきません"), "{:?}", over.notes);
    near(value(&[F, DELTA], "@lim(n,∞) R(f, {Delta} )", &[]), 0.143, 1e-12);
}

// ---------------------------------------------------------------- 今までの動き

#[test]
fn usual_limits_stay() {
    let at = |rows: &[&str]| Sheet::new(rows).graph(rows.len() - 1, &[0.0])[0];
    near(at(&[DELTA, "y=@lim(n,∞) (1+1/n)^(n)"]), std::f64::consts::E, 1e-6);
    near(at(&[DELTA, "y=@lim(n,∞) @sum(k,1,n) ((k)/(n))^(2)((1)/(n))"]), 1.0 / 3.0, 1e-6);
    near(at(&[DELTA, "y=@lim(h,0) ((sin h)/(h))"]), 1.0, 1e-9);
    near(at(&[DELTA, "y=@mlim((abs(h)),(0)) ((sin h)/(h))"]), 1.0, 1e-6);
    for row in ["@lim(n,∞) (1+1/n)^(n)", "@mlim((abs(h)),(0)) ((sin h)/(h))", "@lim(h,0) ((sin h)/(h))"] {
        let look = Sheet::new(&[F, DELTA, ZETA, row]).read(3).unwrap();
        assert!(!matches!(look.plot, graph_core::equation::Plot::Scene(_)) && look.over.is_none(), "{row}: {}", look.kind);
    }
}

#[test]
fn a_slider_named_delta_wins() {
    // |Δ| は、スライダー Δ の絶対値。極限には使えないと言う
    assert_eq!(Sheet::new(&["y=abs( {Delta} )"]).param("Delta", -0.5).graph(0, &[0.0])[0], 0.5);
    let e = Sheet::new(&[&format!("{TO0} 3")]).param("Delta", 0.5).error(0);
    assert!(e.contains("近づける変数が決まりません"), "{e}");
}

// ---------------------------------------------------------------- 種類を広げた和（n 重・線・面・流束。RL9 とのつなぎ）

const TO00: &str = "@mlim((abs( {Delta}_1 ),abs( {Delta}_2 )),(0,0))";
const PRODUCT: &str = "@mlim((abs( {Delta}_1×{Delta}_2 )),(0))";
const PLANE: [&str; 5] = ["f(x,y)=x^(2)y", "{Delta}_1={partition}([0,1],2)", "{Delta}_2=[0,0.3,1]", "{xi}_(i)∈[x_(i-1),x_(i)]", "{eta}_(j)∈[y_(j-1),y_(j)]"];
const SUM2: &str = "R(f,{Delta}_1×{Delta}_2,({xi},{eta}))";

#[test]
fn double_sums() {
    // ∫_0^1∫_0^1 x²y dx dy = 1/3 · 1/2
    for to in [TO00, PRODUCT] {
        for sets in [&[][..], &[("@xi pick", "any"), ("@eta pick", "any")]] {
            let s = scene(&PLANE, &format!("{to} {SUM2}"), sets);
            has(&s, "どの選び方でも");
            has(&s, "証明ずみ");
            has(&s, "\\int_{0}^{1}\\int_{0}^{1}x^{2}y\\,dx\\,dy=\\frac{1}{6}");
            assert!(s.frames.is_some_and(|f| f.times.len() == 7 && !f.tracks.is_empty()), "小片が細かくなる ▶");
        }
        near(value(&PLANE, &format!("{to} {SUM2}"), &[]), 1.0 / 6.0, 1e-9);
    }
    near(value(&PLANE, &format!("{TO00} L(f,{{Delta}}_1×{{Delta}}_2)"), &[]), 1.0 / 6.0, 1e-9);
}

#[test]
fn only_one_of_two_widths_goes_to_zero() {
    // Σ_j の側は [0, 0.3, 1] のまま: 1/3 · Σ η_j Δy_j。真ん中なら 1/2、左端なら 0.21、右端なら 0.79
    let s = scene(&PLANE, &format!("@mlim((abs( {{Delta}}_1 )),(0)) {SUM2}"), &[]);
    has(&s, "選び方で 0.07 から 0.26 まで変わります");
    assert!(!notes(&s).contains("\\int"), "積分ではない: {}", notes(&s));
}

#[test]
fn width_of_a_product() {
    // 一番広い辺
    near(Sheet::new(&["{Delta}_1={partition}([0,1],2)", "{Delta}_2=[0,0.3,1]", "y=abs( {Delta}_1×{Delta}_2 )"]).graph(2, &[0.0])[0], 0.7, 1e-12);
}

#[test]
fn curves_and_surfaces() {
    let half = ["{Delta}={partition}([0,pi],4)", "{tau}_(k)∈[t_(k-1),t_(k)]"];
    // 半円の長さ・その上の (−y, x) の線積分はどちらも π
    for f in ["1", "(-y,x)"] {
        let row = format!("@mlim((abs( {{Delta}} )),(0)) R({f},{{Delta}},{{tau}};( cos t, sin t))");
        near(value(&half, &row, &[]), std::f64::consts::PI, 1e-9);
        has(&scene(&half, &row, &[]), "証明ずみ");
    }
    // 単位球の面積と、(x, y, z) の流束はどちらも 4π
    let ball = ["S(u,v)=( sin u cos v, sin u sin v, cos u)", "{Delta}_1={partition}([0,pi],4)", "{Delta}_2={partition}([0,2pi],8)", "{sigma}_(i)∈[u_(i-1),u_(i)]", "{tau}_(j)∈[v_(j-1),v_(j)]"];
    for f in ["1", "(x,y,z)"] {
        let s = scene(&ball, &format!("{TO00} R({f},{{Delta}}_1×{{Delta}}_2,({{sigma}},{{tau}});S)"), &[]);
        has(&s, "12.5664（どの選び方でも）");
    }
}

#[test]
fn a_disk_keeps_only_sure_digits() {
    // 四分円の面積 π/4 = 0.7854。縁の小片の体積は 0 へ縮むので積分できる。値は、そろわない列から確かな桁までしか言わない（0.789779 と出ていた）
    let s = scene(&["f(x,y)=@cases(1, x^(2)+y^(2)<=1; 0)", "{Delta}_1={partition}([0,1],2)", "{Delta}_2={partition}([0,1],2)"], &format!("{PRODUCT} R(f,{{Delta}}_1×{{Delta}}_2)"), &[]);
    has(&s, "0.79（どの選び方でも）");
    has(&s, "有界で、不連続な所を含む小片の体積の合計が、細かくすると 0 に近づく");
}

#[test]
fn double_dirichlet() {
    let rows = ["f(x,y)= @indicator( @cases(1, x∈ℚ; 0) )", "{Delta}_1={partition}([0,1],2)", "{Delta}_2={partition}([0,1],2)", "{xi}_(i)∈[x_(i-1),x_(i)]", "{eta}_(j)∈[y_(j-1),y_(j)]"];
    // 極限なしの和は 1（真ん中の点は有理数）。「f の定義が f 自身を使っています」になっていた
    near(value(&rows, SUM2, &[]), 1.0, 1e-12);
    has(&scene(&rows, &format!("{TO00} {SUM2}"), &[]), "選び方で 0 から 1 まで変わります");
}
