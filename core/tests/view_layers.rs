//! 値域を刻む和・層の積み重ね・収束の種類の表（文書 28 の RL7。`core/src/views/lebesgue/` の `slices.rs`・`layers.rs`・`converge.rs`）のテスト。
//! 答えは手で計算したもの
#[path = "common/view.rs"]
mod view;

use graph_core::scene::Scene;
use view::Sheet;

const Q: &str = "@indicator( @cases(1, x∈ℚ; 0) )";
const SQUARE: &str = "f(x)=x^(2)";
const MIXED: &str = "mu =2 {lambda} +3 {delta}_1";

/// 最後の行を読む図（時間で区切らない）
fn sheet(rows: &[&str]) -> Sheet {
    graph_core::mesh::set_fixed_timing(true);
    let mut s = Sheet::new(rows);
    s.view = [-1.0, 3.0, -1.0, 3.0, -1.0, 1.0];
    s
}

#[track_caller]
fn close(a: f64, b: f64) {
    assert!(a == b || (a - b).abs() < 1e-8 * (1.0 + b.abs()), "{a} は {b} のはず");
}

/// 値域を刻んだ絵（⚙ `slicen`・`slicenodes`）
fn sliced(rows: &[&str], key: &str, set: &str) -> Scene {
    sheet(rows).set("slice", true).set(key, set).over(rows.len() - 1)
}

/// 段ごとの和（小さなグラフの 1 本目）
fn sums(s: &Scene) -> &[f64] {
    &s.graphs.first().unwrap_or_else(|| panic!("小さなグラフが無い: {:?}", s.notes)).series[0].ys
}

/// 名前の付いた系列
fn series<'a>(s: &'a Scene, name: &str) -> &'a [f64] {
    &s.graphs[0].series.iter().find(|g| g.name.contains(name)).unwrap_or_else(|| panic!("{name} が無い")).ys
}

// ---------------------------------------------------------------------------
// 値域を刻む和
// ---------------------------------------------------------------------------

#[test]
fn sums_of_the_plan() {
    // x² を [0,1] で、値域を [0, 1/4, 1] で刻む: 下 1/8・上 5/8
    let s = sliced(&["@lebint([0,1]; {lambda})(x^(2))"], "slicenodes", "[0,1/4,1]");
    close(sums(&s)[0], 0.125);
    close(series(&s, "外の目盛り")[0], 0.625);
    close(series(&s, "∫")[0], 1.0 / 3.0);
    assert!(s.notes.iter().any(|n| n.contains("\\frac{1}{8}")), "{:?}", s.notes);
}

#[test]
fn nodes_from_a_partition_row() {
    for (row, name) in [("{Delta}=[0,((1)/(4)),1]", "Δ"), ("{Delta}_1=[0,((1)/(4)),1]", "Δ_1"), ("0=y_0<((1)/(4))=y_1<1=y_2", "Δ")] {
        let s = sliced(&[row, "@lebint([0,1]; {lambda})(x^(2))"], "slicenodes", name);
        close(sums(&s)[0], 0.125);
        assert!(s.handles.is_empty());
    }
}

#[test]
fn equal_steps_by_hand() {
    // (1/4)·Σ_{k=1}^4 (1 − √(k/4))
    let s = sliced(&["@lebint([0,1]; {lambda})(x^(2))"], "slicen", "4");
    close(sums(&s)[0], 0.25 * (4.0 - 0.5 - 0.5f64.sqrt() - 0.75f64.sqrt() - 1.0));
    // 定数は、いちばん上の目盛りちょうどなので、いつも正しい
    close(sums(&sliced(&["@lebint([0,2]; {lambda})(5)"], "slicen", "3"))[0], 10.0);
    // 𝟏_{[0,1]} は 1 段でも正しい（下も ℝ のまま）
    close(sums(&sliced(&["@lebint(ℝ; {lambda})( @indicator( @cases(1, 0<=x<=1; 0) ) )"], "slicen", "1"))[0], 1.0);
}

#[test]
fn doubling_goes_up_to_the_integral() {
    let s = sliced(&["@lebint([0,1]; {lambda})(x^(2))"], "slicen", "4");
    let v = sums(&s);
    assert!(v.len() >= 7 && v.windows(2).all(|w| w[1] >= w[0] - 1e-12), "{v:?}");
    // n 等分の和は、∫ より小さく、差は 1/n まで
    for (n, v) in s.graphs[0].xs.iter().zip(v) {
        assert!(*v <= 1.0 / 3.0 + 1e-12 && 1.0 / 3.0 - v <= 1.0 / n, "{n}: {v}");
    }
    let f = s.frames.as_ref().expect("▶ が無い");
    assert_eq!(f.times, s.graphs[0].xs);
    assert_eq!((f.at, f.times[0], f.times[1]), (0, 4.0, 8.0));
}

#[test]
fn positive_and_negative_values_are_apart() {
    // sin を [0, 2π] で、±1/2, ±1 の目盛り: どちらも (1/2)·(2π/3)
    let s = sliced(&["@lebint([0,2 pi ]; {lambda})(sin x)"], "slicen", "2");
    assert!(sums(&s)[0].abs() < 1e-9);
    assert!(s.notes.iter().any(|n| n.contains("正の部分の和 1.047") && n.contains("負の部分の和 1.047")), "{:?}", s.notes);
    // −x を [0,1] で 2 等分: −(1/2)·λ(x ≥ 1/2) = −1/4
    close(sums(&sliced(&["@lebint([0,1]; {lambda})(-x)"], "slicen", "2"))[0], -0.25);
    // 負の側の目盛りを書いた分割: x を [−1,1] で [−1,−1/2,0,1]。正の側 0、負の側 −(1/2)(1/2)
    close(sums(&sliced(&["@lebint([-1,1]; {lambda})(x)"], "slicenodes", "[-1,-1/2,0,1]"))[0], -0.25);
}

#[test]
fn weights_counts_and_rationals() {
    // μ = 2λ + 3δ_1、x²、2 等分: (1/2)·μ(x² ≥ 1/2) + (1/2)·μ(x² ≥ 1) = (1/2)(2(1−√(1/2)) + 3) + (1/2)·3
    let s = sliced(&[MIXED, "@lebint([0,1]; mu)(x^(2))"], "slicen", "2");
    close(sums(&s)[0], 0.5 * (2.0 * (1.0 - 0.5f64.sqrt()) + 3.0) + 1.5);
    // 個数で: {1,2,5} の n を [0,2,4] で刻むと 0 + 2 + 4
    close(sums(&sliced(&["@lebint(⦃1,2,5⦄; {count})(n)"], "slicenodes", "[0,2,4]"))[0], 6.0);
    // Σ 2^{-n} δ_{1/n} の x を [0,1/2,1] で: 1·(1/2) + (1/2)·(1/4)
    let s = sliced(&["mu = @sum(n,1,∞) 2^(-n) @pointmass(1/n)", "@lebint([0,1]; mu)(x)"], "slicenodes", "[0,1/2,1]");
    close(sums(&s)[0], 0.625);
    // 𝟏_ℚ: 1 の帯に入るのは有理数だけなので、和はいつも 0。x = 1 に重みがあれば 3
    let row = format!("@lebint([0,1]; {{lambda}})({Q})");
    let s = sliced(&[&row], "slicen", "2");
    assert!(sums(&s).iter().all(|v| *v == 0.0) && s.notes.iter().any(|n| n.contains("有理数")), "{:?}", s.notes);
    let row = format!("@lebint([0,1]; mu)({Q})");
    close(sums(&sliced(&[MIXED, &row], "slicen", "2"))[0], 3.0);
}

#[test]
fn unbounded_functions_reach_higher() {
    // 1/√x を (0,1] で: 目盛り 0,1,2,3,4 で 1 + 1/4 + 1/9 + 1/16。値は 2
    let s = sliced(&["@lebint((0,1]; {lambda})(1/(sqrt(x)))"], "slicen", "4");
    close(sums(&s)[0], 1.0 + 0.25 + 1.0 / 9.0 + 1.0 / 16.0);
    let v = sums(&s);
    assert!(v.windows(2).all(|w| w[1] > w[0]) && 2.0 - v[v.len() - 1] < 0.03 && v[v.len() - 1] < 2.0, "{v:?}");
    assert!(s.notes.iter().any(|n| n.contains("外まで続く")), "{:?}", s.notes);
}

/// 塗りの四角 1 つ: 左・右・下・上・色
fn blocks(s: &Scene, from: usize, count: usize) -> Vec<[f64; 5]> {
    let l = &s.fills[0];
    (from / 6..(from + count) / 6)
        .map(|k| {
            let p = &l.points[18 * k..18 * k + 18];
            let of = |j: usize| p.iter().skip(j).step_by(3).copied();
            let (min, max) = (|j| of(j).fold(f64::INFINITY, f64::min), |j| of(j).fold(f64::NEG_INFINITY, f64::max));
            [min(0), max(0), min(1), max(1), f64::from(l.values[6 * k])]
        })
        .collect()
}

#[test]
fn colors_say_which_band() {
    let s = sliced(&["@lebint([0,1]; {lambda})(x^(2))"], "slicen", "4");
    let shown = s.frames.as_ref().unwrap().tracks[0].data[..2].to_vec();
    let all = blocks(&s, shown[0] as usize, shown[1] as usize);
    // 縦の目盛りの帯（[y_{k−1}, y_k] の高さで、集合の左にある）
    let scale: Vec<&[f64; 5]> = all.iter().filter(|b| b[1] < 0.0).collect();
    assert_eq!(scale.len(), 4);
    // 軸の下の x の集まりと、柱
    let (axis, columns): (Vec<&[f64; 5]>, Vec<_>) = all.iter().filter(|b| b[1] > 0.0).partition(|b| b[3] < 0.0);
    assert_eq!((axis.len(), columns.len()), (4, 3));
    for b in &axis {
        let mid = 0.5 * (b[0] + b[1]);
        let band = scale.iter().find(|s| s[2] <= mid * mid && mid * mid < s[3]).expect("帯");
        assert_eq!(b[4], band[4], "x = {mid} の色が、帯の色と違う");
        // 帯の端は √(k/4)
        assert!((b[0] * b[0] - band[2]).abs() < 1e-6 && (b[1] * b[1] - band[3]).abs() < 1e-6, "{b:?} {band:?}");
    }
    for c in &columns {
        let a = axis.iter().find(|a| a[0] == c[0]).expect("軸の上の色");
        assert_eq!((a[1], a[4]), (c[1], c[4]));
        // 高さは、帯の下の目盛り
        assert!(scale.iter().any(|s| (s[2] - c[3]).abs() < 1e-9 && s[4] == c[4]), "{c:?}");
    }
}

#[test]
fn a_node_can_be_moved() {
    let rows = ["@lebint([0,1]; {lambda})(x^(2))"];
    let s = sliced(&rows, "slicen", "2");
    assert_eq!(s.handles.len(), 1);
    assert_eq!(s.handles[0].at[1], 0.5);
    let graph_core::scene::Write::Share(key, a, b) = &s.handles[0].write[1] else { panic!("{:?}", s.handles[0].write) };
    assert_eq!((key.as_str(), *a, *b), ("cut.2.1", 0.0, 1.0));
    // 1/4 へ動かすと 1/8
    let s = sheet(&rows).set("slice", true).set("slicen", 2).set(key, 0.25).over(0);
    close(sums(&s)[0], 0.125);
    assert_eq!(s.handles[0].at[1], 0.25);
    // 負の側: −x の −1/2 を −1/4 へ（割合は −1 から 0 までの 3/4）
    let s = sheet(&["@lebint([0,1]; {lambda})(-x)"]).set("slice", true).set("slicen", 2).set("cut.2.m1", 0.75).over(0);
    assert_eq!(s.handles[0].at[1], -0.25);
    close(sums(&s)[0], -0.25 * 0.75);
}

#[test]
fn the_sum_can_be_a_row() {
    // 点の重みは、柱を細く分けて描き、印と重さの札を付ける
    let s = sliced(&[MIXED, "@lebint([0,1]; mu)(x^(2))"], "slicen", "4");
    assert!(s.labels.iter().any(|l| l.text == "×3") && !s.points[0].is_empty());
    let s = sliced(&[SQUARE, "@lebint([0,1]; {lambda})(f)"], "slicen", "4");
    let graph_core::scene::Act::AddRows(rows) = &s.actions[0].what else { panic!("{:?}", s.actions) };
    assert_eq!(rows.len(), 2, "{rows:?}");
    assert!(rows[0].contains("y_0<\\cdots<y_4=1"), "{rows:?}");
    assert!(rows[1].contains("y_{k-1}") && rows[1].contains("f^{-1}"), "{rows:?}");
}

#[test]
fn a_written_sum_has_the_same_value_and_picture() {
    let rows = [SQUARE, "0=y_0<((1)/(4))=y_1<1=y_2", "@sum(k,1,2) y_(k-1) {lambda} (f^(-1)([y_(k-1),y_(k)))∩[0,1])"];
    let s = sheet(&rows);
    close(s.mesh(2).values()[5], 0.125);
    let over = s.over(2);
    assert!(over.fills.iter().any(|l| !l.values.is_empty()), "{:?}", over.notes);
    // 区間の数の文字 n のまま
    let rows = [SQUARE, "0=y_0<…<y_(4)=1", "@sum(k,1,n) y_(k-1) {lambda} (f^(-1)([y_(k-1),y_(k)))∩[0,1])"];
    let s = sheet(&rows);
    close(s.mesh(2).values()[5], 0.25 * (4.0 - 0.5 - 0.5f64.sqrt() - 0.75f64.sqrt() - 1.0));
    assert!(!s.over(2).fills.is_empty());
}

#[test]
fn the_usual_row_stays() {
    // ⚙ を入れていない行は、今までの塗りのまま（刻みの層・ボタン・▶ が無い）
    let rows = [MIXED, "@lebint([0,1]; mu)(x^(2))"];
    let s = sheet(&rows).over(1);
    assert!(s.frames.is_none() && s.actions.is_empty() && s.handles.is_empty() && s.graphs.is_empty());
    assert!(s.fills.iter().all(|l| l.values.is_empty()));
    let (a, b) = (sheet(&rows), sheet(&rows).set("slice", true));
    assert_eq!(a.kind(1), b.kind(1));
    assert_eq!(a.mesh(1).values(), b.mesh(1).values());
}

#[test]
fn plane_sums() {
    // x を [0,1]² で 2 等分: (1/2)·(1/2) = 1/4
    let s = sliced(&["@lebint([0,1]×[0,1]; {lambda})(x)"], "slicen", "2");
    close(sums(&s)[0], 0.25);
    assert!(!s.fills.is_empty());
}

// ---------------------------------------------------------------------------
// 層の積み重ね
// ---------------------------------------------------------------------------

/// 最後の行 `y=…` の曲線の値
fn curve(rows: &[&str], xs: &[f64]) -> Vec<f64> {
    sheet(rows).graph(rows.len() - 1, xs)
}

/// 最後の行の値の欄の数
#[track_caller]
fn value(rows: &[&str]) -> f64 {
    let s = sheet(rows);
    let v = s.mesh(rows.len() - 1).values();
    assert!(v.len() == 7, "数 1 つの値でない: {v:?}（{}）", s.kind(rows.len() - 1));
    v[5]
}

#[track_caller]
fn all_close(got: Vec<f64>, want: &[f64]) {
    assert_eq!(got.len(), want.len());
    for (g, w) in got.iter().zip(want) {
        assert!(g == w || (g - w).abs() < 1e-8 * (1.0 + w.abs()), "{got:?} は {want:?} のはず");
    }
}

/// 0 から top までの、曲線の下の面積（中点で n 個）
fn area(rows: &[&str], top: f64, n: usize) -> f64 {
    let xs: Vec<f64> = (0..n).map(|k| top * (k as f64 + 0.5) / n as f64).collect();
    curve(rows, &xs).iter().sum::<f64>() * top / n as f64
}

#[test]
fn level_sizes_are_a_curve() {
    // λ({t ∈ [0,1] ∣ t² > x}) = 1 − √x（0 ≤ x ≤ 1）。0 より下は全部、1 から上は 0
    let xs = [-0.5, 0.0, 0.25, 0.81, 1.0, 2.0];
    let want = [1.0, 1.0, 0.5, 0.1, 0.0, 0.0];
    all_close(curve(&[SQUARE, "y={lambda} (⦃t∣(t∈[0,1])∧(f(t)>x)⦄)"], &xs), &want);
    // 書いた式のまま・≥・左右を逆に
    all_close(curve(&["y={lambda} (⦃t∣(t∈[0,1])∧(t^(2)>=x)⦄)"], &xs), &want);
    all_close(curve(&["y={lambda} (⦃t∣(t∈[0,1])∧(x<t^(2))⦄)"], &xs), &want);
    // 下の側
    all_close(curve(&["y={lambda} (⦃t∣(t∈[0,1])∧(t^(2)<=x)⦄)"], &xs), &[0.0, 0.0, 0.5, 0.9, 1.0, 1.0]);
}

#[test]
fn a_bare_name_is_a_level_set() {
    let rows = ["f(x)=x^(2)", "mu = @restrict({lambda},[0,1])", "y=mu (⦃f>x⦄)"];
    all_close(curve(&rows, &[0.25, 0.81]), &[0.5, 0.1]);
    // |f| の水準集合
    let rows = ["f(x)=x", "mu = @restrict({lambda},[-1,1])", "y=mu (⦃abs(f)>x⦄)"];
    all_close(curve(&rows, &[0.25, 0.5]), &[1.5, 1.0]);
}

#[test]
fn levels_go_up_and_down() {
    // sin を [0, 2π] で: 0 ≤ x < 1 なら π − 2 arcsin x、負なら π + 2 arcsin|x|
    let rows = ["y={lambda} (⦃t∣(t∈[0,2 pi ])∧(sin t>x)⦄)"];
    let pi = std::f64::consts::PI;
    all_close(curve(&rows, &[0.5, 0.0, -0.5, 1.5]), &[pi - pi / 3.0, pi, pi + pi / 3.0, 0.0]);
    // 逆に解けない式: t + e^t を [0,1] で。f(1/2) = 1/2 + √e の所で 1/2
    let at = 0.5 + 0.5f64.exp();
    all_close(curve(&["y={lambda} (⦃t∣(t∈[0,1])∧(t+e^(t)>x)⦄)"], &[at, 0.9, 4.0]), &[0.5, 1.0, 0.0]);
    // 終わりの無い区間: e^{-t} を [0,∞) で −ln x。ℝ の e^{-|t|} は 0 以下で ∞
    all_close(curve(&["y={lambda} (⦃t∣(t>=0)∧(e^(-t)>x)⦄)"], &[0.5, 0.1]), &[2f64.ln(), 10f64.ln()]);
    let v = curve(&["y={lambda} (⦃t∣(t∈ℝ)∧(e^(- abs(t))>x)⦄)"], &[0.5, -1.0]);
    assert!((v[0] - 2.0 * 2f64.ln()).abs() < 1e-8 && !v[1].is_finite(), "{v:?}");
}

#[test]
fn flat_parts_and_weights_jump() {
    // 段の関数: [0,1) で 1、[1,3) で 2 → x < 1 で 3、1 ≤ x < 2 で 2、2 から 0（> なので、ちょうどの高さは入らない）
    let rows = ["y={lambda} (⦃t∣(t∈[0,3))∧( @cases(1, t<1; 2)>x)⦄)"];
    all_close(curve(&rows, &[0.0, 0.999, 1.0, 1.999, 2.0]), &[3.0, 3.0, 2.0, 2.0, 0.0]);
    // ≥ なら、ちょうどの高さも入る
    let rows = ["y={lambda} (⦃t∣(t∈[0,3))∧( @cases(1, t<1; 2)>=x)⦄)"];
    all_close(curve(&rows, &[1.0, 2.0, 2.001]), &[3.0, 2.0, 0.0]);
    // μ = 2λ + 3δ_1 の t²（[0,1]）: 2(1 − √x) + 3·[x < 1]
    let rows = [MIXED, "y=mu (⦃t∣(t∈[0,1])∧(t^(2)>x)⦄)"];
    all_close(curve(&rows, &[0.25, 0.81, 1.0]), &[4.0, 3.2, 0.0]);
    // 個数: {1,2,5} のうち x より大きいもの
    all_close(curve(&["y={count} (⦃t∣(t∈⦃1,2,5⦄)∧(t>x)⦄)"], &[0.0, 1.0, 1.5, 4.0, 5.0]), &[3.0, 2.0, 2.0, 1.0, 0.0]);
    // 𝟏_ℚ は、長さでは 0
    let row = format!("y={{lambda}} (⦃t∣(t∈[0,1])∧({}>x)⦄)", "@indicator( @cases(1, t∈ℚ; 0) )");
    all_close(curve(&[&row], &[-0.5, 0.0, 0.5]), &[1.0, 0.0, 0.0]);
    // 密度のある測度: e^{-t}dt、f = t → e^{-x}
    all_close(curve(&["d mu =e^(-x)dx,x>=0", "y=mu (⦃t∣(t>=0)∧(t>x)⦄)"], &[0.5, 2.0]), &[(-0.5f64).exp(), (-2f64).exp()]);
}

#[test]
fn stacked_layers_are_the_integral() {
    // 曲線の下の面積 = 元の積分
    assert!((area(&["y={lambda} (⦃t∣(t∈[0,1])∧(t^(2)>x)⦄)"], 1.0, 4000) - 1.0 / 3.0).abs() < 1e-5);
    let rows = [MIXED, "y=mu (⦃t∣(t∈[0,1])∧(t^(2)>x)⦄)"];
    assert!((area(&rows, 1.0, 4000) - 11.0 / 3.0).abs() < 1e-4);
    assert!((area(&["y={lambda} (⦃t∣(t∈[0,3))∧( @cases(1, t<1; 2)>x)⦄)"], 2.0, 4000) - 5.0).abs() < 1e-9);
}

#[test]
fn the_layer_integral_is_a_value() {
    let level = |set: &str, m: &str| format!("@int(t,0,∞)({m} (⦃u∣(u∈{set})∧(f(u)>t)⦄))");
    let l = level("[0,1]", "{lambda}");
    close(value(&[SQUARE, &l]), 1.0 / 3.0);
    let l = level("[0,1]", "mu");
    close(value(&[SQUARE, MIXED, &l]), 11.0 / 3.0);
    let l = level("[0,2 pi ]", "{lambda}");
    // |sin| の積分は 4
    close(value(&["f(x)= abs(sin x)", &l]), 4.0);
    let l = level("[0,∞)", "{lambda}");
    close(value(&["f(x)=e^(-x)", &l]), 1.0);
    // 段の関数: 1·1 + 2·2
    let l = level("[0,3)", "{lambda}");
    close(value(&["f(x)= @cases(1, x<1; 2)", &l]), 5.0);
    // 名前だけで書いた形と、関数の行 G(t)
    let m = "mu = @restrict({lambda},[0,1])";
    close(value(&[SQUARE, m, "@int(t,0,∞)(mu (⦃f>t⦄))"]), 1.0 / 3.0);
    close(value(&[SQUARE, m, "G(t)=mu (⦃f>t⦄)", "@int(t,0,1)(G(t))"]), 1.0 / 3.0);
}

#[test]
fn undecided_levels_say_so() {
    let e = sheet(&["y={lambda} (⦃t∣(t∈[0,1])∧(sin((1)/(t))>x)⦄)"]).error(0);
    assert!(e.contains("数値では決められません"), "{e}");
    let e = sheet(&["mu = @sum(n,1,∞) 2^(-n) @pointmass(1/n)", "y=mu (⦃t∣(t∈[0,1])∧(t>x)⦄)"]).error(1);
    assert!(e.contains("数値では決められません"), "{e}");
    // 決まっていない文字は、今までどおりスライダーを勧める
    let e = sheet(&["{lambda} (⦃t∣(t∈[0,1])∧(t>k)⦄)"]).error(0);
    assert!(e.contains("'k'"), "{e}");
}

#[test]
fn narrow_steps_are_not_missed() {
    // 幅の狭い 𝟏_{(0,1/n)}: 標本の間に隠れても、積分・上限・水準集合は正しい
    for n in [9.0, 10.0, 100.0, 1e6] {
        let f = format!("@indicator( @cases(1, 0<x<((1)/({n})); 0) )");
        close(value(&[&format!("@lebint([0,1]; {{lambda}})({f})")]), 1.0 / n);
        close(value(&[&format!("@esssup({f},[0,1])")]), 1.0);
        close(value(&[&format!("{{lambda}} (⦃x∣(x∈[0,1])∧({f}>((1)/(2)))⦄)")]), 1.0 / n);
    }
}

// ---------------------------------------------------------------------------
// 収束の種類の表
// ---------------------------------------------------------------------------

const PEAK: &str = "f_(n)(x)=n @indicator( @cases(1, 0<x<((1)/(n)); 0) )";
const POWER: &str = "f_(n)(x)=x^(n)";
/// すべるこぶ: n = 2^k + j のとき [j/2^k, (j+1)/2^k] で 1
const SLIDING: &str = "f_(n)(x)= @indicator( @cases(1, ((n)/(2^(floor( @logbase(2) n))))-1<=x<=((n+1)/(2^(floor( @logbase(2) n))))-1; 0) )";
/// 右へ逃げる幅 1 のこぶ
const LEAVING: &str = "f_(n)(x)= @indicator( @cases(1, n<=x<=n+1; 0) )";
const ON_UNIT: &str = "@tends((f_(n)),(0 a.e. ,0<=x<=1))";

fn modes(rows: &[&str]) -> Scene {
    sheet(rows).set("modes", true).scene(rows.len() - 1)
}

/// 種類の文の答え（各点・一様・a.e.・測度・L^p の順）
fn says(s: &Scene) -> Vec<&str> {
    assert!(s.kind.contains("収束の種類の表"), "{}", s.kind);
    s.notes[0].split('、').map(|p| p.split_once(": ").unwrap().1).collect()
}

const YES: &str = "する";
const NO: &str = "しない";

#[test]
fn three_sequences_disagree() {
    // n·𝟏_{(0,1/n)}: 各点・a.e.・測度でする。sup は n、L¹ ノルムはいつも 1
    let s = modes(&[PEAK, ON_UNIT]);
    assert_eq!(says(&s), [YES, NO, YES, YES, NO], "{:?}", s.notes);
    // x^n: x = 1 だけで近づかない
    let s = modes(&[POWER, ON_UNIT]);
    assert_eq!(says(&s), [NO, NO, YES, YES, YES], "{:?}", s.notes);
    assert!(s.notes.iter().any(|n| n.contains("x = 1") && n.contains("長さ 0")), "{:?}", s.notes);
    // すべるこぶ: 測度と L¹ だけ
    let s = modes(&[SLIDING, ON_UNIT]);
    assert_eq!(says(&s), [NO, NO, NO, YES, YES], "{:?}", s.notes);
    // x/n は全部
    assert_eq!(says(&modes(&["f_(n)(x)=((x)/(n))", ON_UNIT])), [YES; 5]);
}

#[test]
fn a_bump_that_leaves_the_line() {
    // 𝟏_{[n,n+1]} の ℝ: どの点でも近づくが、測度でも L¹ でもしない
    let s = modes(&[LEAVING, "@tends((f_(n)),(0 a.e.))"]);
    assert_eq!(says(&s), [YES, NO, YES, NO, NO], "{:?}", s.notes);
}

#[test]
fn the_power_of_the_norm_matters() {
    // √n·𝟏_{(0,1/n)}: L¹ ノルムは 1/√n、L² ノルムはいつも 1
    let row = "f_(n)(x)=sqrt(n) @indicator( @cases(1, 0<x<((1)/(n)); 0) )";
    assert_eq!(says(&modes(&[row, ON_UNIT]))[4], YES);
    let s = sheet(&[row, ON_UNIT]).set("modes", true).set("modesp", 2).scene(1);
    assert_eq!(says(&s)[4], NO, "{:?}", s.notes);
}

#[test]
fn the_table_has_the_three_numbers() {
    let s = modes(&[PEAK, ON_UNIT]);
    // n = 10: sup 10、大きさ 1/10、ノルム 1
    let g = &s.graphs[0];
    let k = g.xs.iter().position(|n| *n == 10.0).unwrap();
    let at: Vec<f64> = g.series.iter().map(|s| s.ys[k]).collect();
    all_close(at, &[10.0, 0.1, 1.0]);
    let t = s.notes.iter().find(|n| n.contains("array")).expect("表");
    assert!(t.contains("10&10&0.1&1"), "{t}");
    // x^n の n = 100、ε = 0.1: 大きさは 1 − 0.1^{1/100}、ノルムは 1/101
    let s = modes(&[POWER, ON_UNIT]);
    let k = s.graphs[0].xs.iter().position(|n| *n == 100.0).unwrap();
    all_close(s.graphs[0].series.iter().map(|s| s.ys[k]).collect(), &[1.0, 1.0 - 0.1f64.powf(0.01), 1.0 / 101.0]);
    assert!(s.frames.is_some());
}

#[test]
fn slow_sequences_stay_undecided() {
    let s = modes(&["f_(n)(x)=((x)/(ln(n+2)))", ON_UNIT]);
    assert!(says(&s).iter().skip(1).any(|t| t.contains("決められません")), "{:?}", s.notes);
    assert!(!says(&s).contains(&NO), "{:?}", s.notes);
}

#[test]
fn the_almost_everywhere_row_sees_returning_bumps() {
    let k = sheet(&[SLIDING, ON_UNIT]).kind(1);
    assert!(k.contains("（偽"), "{k}");
    // ⚙ を入れていない行は、今までの答えのまま
    let s = sheet(&[POWER, ON_UNIT]).scene(1);
    assert!(s.kind.contains("ほとんど至る所で近づく（真") && s.graphs.is_empty() && s.frames.is_none());
}

#[test]
fn claims_with_a_range_open_the_table() {
    let rows = [POWER, "@tends((x^(n)),(0),x,0,1)"];
    let plain = sheet(&rows).kind(1);
    let s = sheet(&rows).set("modes", true);
    assert_eq!(s.kind(1), plain);
    assert!(says(&s.over(1))[4] == YES);
    // 関数の列の名前で書いた主張（今までは誤り）
    let k = |t: &str| sheet(&[POWER, t]).kind(1);
    assert!(k("@tends((f_(n)(x)),(0),x,0,1)").contains("（偽）: 反例: x = 1（"));
    assert!(k("@tends((f_(n)(x)),(0),x,0,((1)/(2)))").contains("（真）"));
    assert!(k("@unif((f_(n)(x)),(0),x,0,1)").contains("（偽）"));
    assert!(k("@unif((f_(n)(x)),(0),x,0,((1)/(2)))").contains("（真）"));
    let s = sheet(&[POWER, "@unif((f_(n)(x)),(0),x,0,1)"]).set("modes", true).scene(1);
    assert_eq!(says(&s), [NO, NO, YES, YES, YES]);
    // 数列の極限の行は、今までどおり何も重ねない
    let s = sheet(&["a=1", "@tends((((1)/(n))),(0))"]);
    assert!(s.read(1).unwrap().over.is_none());
}

// ---------------------------------------------------------------------------
// サンプル
// ---------------------------------------------------------------------------

#[test]
fn samples_work_over_the_sliders() {
    // 縦に刻む和と横に刻む和: どの n でも、値は ∫_0^3 (1 + sin(2x − 1)) dx
    let rows = ["f(x)=1+ sin (2x-1)", "@lebint([4,7]; {lambda})(f(x-4))"];
    let whole = 3.0 + 0.5 * (1f64.cos() - 5f64.cos());
    for n in 1..=30 {
        let mut s = sheet(&rows).set("slice", true).set("slicen", n);
        s.view = [-0.7, 7.5, -0.6, 2.6, -3.0, 3.0];
        let o = s.over(1);
        // 下からの和は ∫ より小さく、差は 1 段の高さ × 幅まで
        let v = sums(&o)[0];
        assert!(v <= whole + 1e-9 && whole - v <= 3.0 * 2.0 / f64::from(n) + 1e-9, "{n}: {v} と {whole}");
    }
    // 高さごとの長さ: f = 1 − cos π(x − 3) の {f > c} は 2 − (2/π) arccos(1 − c)
    let level = |c: &str| format!("{{lambda}} (⦃u∣(u∈[3,5])∧(1- cos (pi (u-3))>{c})⦄)");
    for k in 0..=22 {
        let c = f64::from(k) * 0.1;
        let s = sheet(&[&level("c")]).param("c", c);
        let want = if c >= 2.0 { 0.0 } else { 2.0 - 2.0 / std::f64::consts::PI * (1.0 - c).acos() };
        let v = s.mesh(0).values();
        assert!((v[5] - want).abs() < 1e-6, "c = {c}: {v:?} は {want} のはず");
        assert!(!s.kind(0).is_empty());
    }
    close(value(&[&format!("@int(t,0,2)({})", level("t"))]), 2.0);
    // 重い点: μ = λ + δ_1 + δ_2/2、f = x(4 − x)/2
    let rows = ["mu = {lambda} + {delta}_1+((1)/(2)) {delta}_2", "f(x)=((x(4-x))/(2))", "@lebint([0,3]; mu)(f)"];
    let s = sliced(&rows, "slicen", "4");
    // ∫ = 9/2 + 3/2 + 1。最後の段との差は、刻み 2/512 × 測度 4.5 まで
    let v = sums(&s);
    assert!((7.0 - v[v.len() - 1]).abs() < 4.5 * 2.0 / 256.0, "{v:?}");
    assert_eq!(s.handles.len(), 3);
}
