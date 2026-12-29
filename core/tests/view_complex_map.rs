//! 複素関数による写像（`views/complex_map.rs`）。答えは手計算:
//! $z^2$ は $f_z=2z$、$\bar z$ は $f_{\bar z}=1$、$|z|^2=z\bar z$ は $(\bar z,z)$、$z^2\bar z$ は $(2|z|^2,z^2)$
#[path = "common/view.rs"]
mod view;
use graph_core::equation::Plot;
use graph_core::scene::Scene;
use view::Sheet;

const DISC: &str = "D=⦃z∣(z∈ℂ)∧(abs(z)<=1)⦄";

fn drawn(s: &Sheet, k: usize) -> Scene {
    let l = s.read(k).unwrap_or_else(|e| panic!("{e}"));
    match l.plot {
        Plot::Scene(s) if s.feature == "complex_map" => *s,
        _ => panic!("写し方の図でない: {}（{:?}）", l.kind, l.over.map(|o| o.notes)),
    }
}

fn bend(f: &str, z: [f64; 2]) -> Scene {
    let s = drawn(&Sheet::new(&[f]).set("cm", "bend").set("cmx", z[0]).set("cmy", z[1]).set("cmh", 0.5), 0);
    assert_eq!(s.notes.len(), 5, "{f}: {:?}", s.notes);
    s
}

fn has(s: &Scene, words: &[&str]) {
    for w in words {
        assert!(s.notes.iter().any(|n| n.contains(w)), "「{w}」が無い: {:#?}", s.notes);
    }
}

fn hasnt(s: &Scene, words: &[&str]) {
    for w in words {
        assert!(!s.notes.iter().any(|n| n.contains(w)), "「{w}」がある: {:#?}", s.notes);
    }
}

#[test]
fn holomorphic_points() {
    let s = bend("f(z)=z^2", [1.0, 0.0]);
    has(&s, &["f_z ≈ 2・f_z̄ ≈ 0", "長半径 |f_z| + |f_z̄| ≈ 2・短半径 ||f_z| − |f_z̄|| ≈ 2", "向きは保ちます", "|f_z̄/f_z| ≈ 0", "複素微分できます", "（h に比例）"]);
    // 差は h e^{2iθ}・h: h = 0.5, 0.25, 0.125
    has(&s, &["h = 0.5 で 0.5、h = 0.25 で 0.25、h = 0.125 で 0.125"]);
    has(&bend("f(z)=e^z", [0.0, 0.0]), &["f_z ≈ 1・f_z̄ ≈ 0", "複素微分できます"]);
    // z^3 の微分は 3z^2 = 3(2i) = 6i
    has(&bend("g(z)=z^3", [1.0, 1.0]), &["f_z ≈ 6i・f_z̄ ≈ 0"]);
}

#[test]
fn points_where_both_parts_are_zero() {
    for (f, rate) in [("f(z)=z^2", "h に比例"), ("f(z)=abs(z)^2", "h に比例"), ("f(z)=z*conj(z)", "h に比例"), ("f(z)=z^2*conj(z)", "h² に比例"), ("f(z)=z^3", "h² に比例")] {
        let s = bend(f, [0.0, 0.0]);
        has(&s, &["f_z ≈ 0・f_z̄ ≈ 0", "決まりません", "0/0", "1 点に退化します", rate]);
        hasnt(&s, &["∞"]);
    }
}

#[test]
fn only_the_first_part_is_zero() {
    for f in ["f(z)=conj(z)", "f(z)=conj(z)+3"] {
        let s = bend(f, [1.0, 0.5]);
        has(&s, &["f_z ≈ 0・f_z̄ ≈ 1", "= ∞", "向きは逆になります", "θ と逆に回ります", "どれでも ≈ 0"]);
        hasnt(&s, &["0/0", "複素微分できます"]);
    }
    // z̄^2 の i: f_z̄ = 2z̄ = −2i
    has(&bend("f(z)=conj(z)^2", [0.0, 1.0]), &["f_z ≈ 0・f_z̄ ≈ −2i", "= ∞", "向きは逆になります"]);
}

#[test]
fn ellipses() {
    has(&bend("f(z)=z+1/2*conj(z)", [1.0, 0.5]), &["f_z ≈ 1・f_z̄ ≈ 0.5", "≈ 1.5・", "≈ 0.5。向きは保ちます", "|f_z̄/f_z| ≈ 0.5", "どれでも ≈ 0", "0.5〜1.5"]);
    has(&bend("f(z)=1/2*z+conj(z)", [1.0, 0.5]), &["|f_z̄/f_z| ≈ 2", "向きは逆になります"]);
    // |z|^2 の 1: 2 つとも 1 で、線分につぶれる
    has(&bend("f(z)=abs(z)^2", [1.0, 0.0]), &["f_z ≈ 1・f_z̄ ≈ 1", "短半径 ||f_z| − |f_z̄|| ≈ 0", "線分に退化します", "|f_z̄/f_z| ≈ 1", "0〜2"]);
    // z^2 z̄ の 1+i: 2|z|^2 = 4, z^2 = 2i
    has(&bend("f(z)=z^2*conj(z)", [1.0, 1.0]), &["f_z ≈ 4・f_z̄ ≈ 2i", "≈ 6・", "≈ 2。向きは保ちます", "|f_z̄/f_z| ≈ 0.5"]);
    // |z| の 3+4i: z̄/(2|z|)
    has(&bend("f(z)=abs(z)", [3.0, 4.0]), &["f_z ≈ 0.3 − 0.4i・f_z̄ ≈ 0.3 + 0.4i", "線分に退化します"]);
}

#[test]
fn places_without_a_derivative() {
    for f in ["f(z)=abs(z)", "f(z)=abs(Re z)", "f(z)=conj(z)^2/z+abs(Im z)"] {
        let s = bend(f, if f.contains('/') { [1.0, 0.0] } else { [0.0, 0.0] });
        has(&s, &["微分できません"]);
        hasnt(&s, &["複素微分できます", "f_z ≈"]);
    }
    has(&bend("f(z)=sqrt(z)", [-1.0, 0.0]), &["値が不連続"]);
    has(&bend("f(z)=1/z", [0.0, 0.0]), &["値がありません"]);
    has(&bend("f(z)=sqrt(z)", [1.0, 0.0]), &["f_z ≈ 0.5・f_z̄ ≈ 0"]);
}

/// ▶ のコマ: 矢印の先が f_z e^{iθ} + f_z̄ e^{−iθ}
#[test]
fn turning_the_arrow() {
    let s = bend("f(z)=z+1/2*conj(z)", [1.0, 0.0]);
    let frames = s.frames.as_ref().expect("コマ");
    assert_eq!(frames.times.len(), 72);
    let data = &frames.tracks[0].data;
    let each = 6 * s.arrows.len();
    assert_eq!(data.len(), 72 * each);
    assert_eq!(s.arrows[3].tag, "速度");
    for (k, t) in frames.times.iter().enumerate() {
        let a = &data[k * each + 18..k * each + 24];
        let (c, d) = (t.to_radians().cos(), t.to_radians().sin());
        // h = 0.5。f(1) = 1.5
        assert!((a[0] - 1.5).abs() < 1e-12 && (a[3] - 1.5 - 0.75 * c).abs() < 1e-12 && (a[4] - 0.25 * d).abs() < 1e-12, "{t}: {a:?}");
    }
    // 層に入れた矢印は、at のコマと同じ
    assert_eq!(frames.times[frames.at], 45.0);
    assert!((s.arrows[3].to[0] - data[frames.at * each + 21]).abs() < 1e-12);
    // 正則なら、どの向きでも同じ長さ
    let flat = bend("f(z)=z^2", [1.0, 0.0]);
    let speed = &flat.graphs[0].series[0].ys;
    assert!(speed.iter().all(|v| *v == speed[0]), "{speed:?}");
    // 半端な向きも、そのままの値で
    let s = drawn(&Sheet::new(&["f(z)=z^2"]).set("cm", "bend").set("cmt", 37.25), 0);
    let f = s.frames.unwrap();
    assert_eq!(f.times[f.at], 37.25);
    assert!(f.texts[f.at].starts_with("θ = 37.25°"), "{}", f.texts[f.at]);
}

fn sheets(rows: &[&str], w: [f64; 2]) -> Scene {
    let s = drawn(&Sheet::new(rows).set("cm", "sheets").set("cmu", w[0]).set("cmv", w[1]), rows.len() - 1);
    assert_eq!(s.notes.len(), 6, "{:?}", s.notes);
    s
}

/// 文の中の `after` の後ろの数
fn number(s: &Scene, after: &str) -> f64 {
    let text = s.notes.iter().find(|n| n.contains(after)).unwrap_or_else(|| panic!("「{after}」が無い: {:#?}", s.notes));
    let digits: String = text[text.find(after).unwrap() + after.len()..].trim_start().chars().take_while(|c| c.is_ascii_digit() || *c == '.').collect();
    digits.parse().unwrap_or_else(|_| panic!("数が無い: {text}"))
}

fn close(a: f64, b: f64, tol: f64) {
    assert!((a - b).abs() <= tol * b.abs(), "{a} ≠ {b}");
}

const PI: f64 = std::f64::consts::PI;

#[test]
fn the_square_covers_the_disc_twice() {
    let s = sheets(&["f(z)=z^2", DISC, "f(D)"], [0.25, 0.0]);
    has(&s, &["2 枚が 100%", "異なる点 2 個・重複度を足して 2", "z ≈ 0 の像 0 では異なる点 1 個・重複度を込めてで 2"]);
    // ∬|2z|^2 = 2π、像の面積は π
    close(number(&s, "∬|det DF| ≈"), 2.0 * PI, 2e-3);
    close(number(&s, "像そのものの面積 ≈"), PI, 2e-3);
    has(&sheets(&["f(z)=z^2", DISC, "f(D)"], [0.0, 0.0]), &["異なる点 1 個（うち臨界点 1 個）・重複度を足して 2"]);
    has(&sheets(&["f(z)=z^2", DISC, "f(D)"], [2.0, 0.0]), &["見つかりません"]);
}

#[test]
fn a_cubic_with_two_critical_points() {
    let rows = ["p(z)=z^3-3z", "K=⦃z∣(z∈ℂ)∧(abs(z)<=3)⦄", "p(K)"];
    // z^3 − 3z − 2 = (z+1)^2 (z−2)
    let s = sheets(&rows, [2.0, 0.0]);
    has(&s, &["異なる点 2 個（うち臨界点 1 個）・重複度を足して 3", "3 枚が", "の像 2 では異なる点 2 個・重複度を込めてで 3", "の像 −2 では異なる点 2 個・重複度を込めてで 3"]);
    has(&sheets(&rows, [0.0, 0.0]), &["異なる点 3 個・重複度を足して 3"]);
    // 9∬|z^2 − 1|^2 = 9π(R^6/3 + R^2)、R = 3
    close(number(&s, "∬|det DF| ≈"), 2268.0 * PI, 2e-3);
}

#[test]
fn the_exponential_on_strips() {
    for (top, n) in [("2 pi", 1.0), ("4 pi", 2.0), ("6 pi", 3.0)] {
        let set = format!("S=⦃z∣(z∈ℂ)∧(0<=Re z<=1, 0<=Im z<={top})⦄");
        let s = sheets(&["f(z)=e^z", &set, "f(S)"], [2.0, 0.3]);
        has(&s, &[&format!("{n} 枚が 100%"), &format!("異なる点 {n} 個"), "見つかりません（数値による探索）"]);
        close(number(&s, "∬|det DF| ≈"), n * PI * (2f64.exp() - 1.0), 2e-3);
        close(number(&s, "像そのものの面積 ≈"), PI * (2f64.exp() - 1.0), 3e-3);
    }
}

/// 極があっても、見えている範囲に写る所は数える
#[test]
fn rational_functions_with_poles() {
    // 1/z の円板: |w| ≥ 1 が 1 枚ずつ。±10 の範囲の中の面積は 400 − π
    let s = sheets(&["f(z)=1/z", DISC, "f(D)"], [2.0, 1.0]);
    has(&s, &["1 枚が 100%", "見えている範囲の中", "異なる点 1 個", "∬|det DF| は数を出しません"]);
    close(number(&s, "見えている範囲の中の面積 ≈"), 400.0 - PI, 2e-3);
    // z + 1/z の |z| ≤ 2: 楕円（半径 2.5 と 1.5）の中は 2 枚、外は 1 枚
    let rows = ["f(z)=(z^2+1)/z", "K=⦃z∣(z∈ℂ)∧(abs(z)<=2)⦄", "f(K)"];
    let s = sheets(&rows, [1.0, 0.5]);
    has(&s, &["1 枚が 97%・2 枚が 2.9%", "異なる点 2 個"]);
    has(&sheets(&rows, [5.0, 0.0]), &["異なる点 1 個"]);
    // 値の無い点の向こうへ、果てしなく重なる（e^{1/z}）: 数を言わない
    let s = sheets(&["f(z)=e^(1/z)", DISC, "f(D)"], [2.0, 0.0]);
    hasnt(&s, &["枚が 100%"]);
}

/// 裏返る所のある写像: 折り目の線と、向き
#[test]
fn folds_of_a_map_with_z_bar() {
    // z + z̄²/2: |f_z̄/f_z| = |z|。|z| = 1 が折り目
    let s = sheets(&["f(z)=z+1/2*conj(z)^2", "K=⦃z∣(z∈ℂ)∧(abs(z)<=3)⦄", "f(K)"], [0.0, 0.0]);
    assert!(s.lines.iter().any(|l| l.name.starts_with("折り目の像")), "{:?}", s.lines.iter().map(|l| &l.name).collect::<Vec<_>>());
    // z = −z̄²/2 の解: 0 と、|z| = 2 の 3 点（z³ = −8 の向き）
    has(&s, &["異なる点 4 個"]);
}

/// 枝の切れ目をまたぐ領域で、すき間を埋めて数えない
#[test]
fn cuts_are_not_filled() {
    let s = sheets(&["f(z)=ln(z)", "A=⦃z∣(z∈ℂ)∧(1<=abs(z)<=2)⦄", "f(A)"], [0.3, 0.5]);
    has(&s, &["1 枚が 100%", "異なる点 1 個"]);
    // 像は長方形 0 ≤ u ≤ ln 2, −π < v ≤ π。∬1/|z|^2 も同じ
    close(number(&s, "像そのものの面積 ≈"), 2.0 * PI * 2f64.ln(), 3e-3);
}

/// 値の無い点のまわりで |det Df| が桁違いに大きくても、無い臨界点を言わない（1/z は 0 にならない）
#[test]
fn no_critical_points_are_invented() {
    for f in ["f(z)=ln(z)", "f(z)=1/z", "f(z)=1/z^2"] {
        let s = sheets(&[f, DISC, "f(D)"], [-0.8, 0.6]);
        has(&s, &["det Df = 0 になる点）: 見つかりません"]);
    }
}

/// 像の書き方のどれでも、同じ答え
#[test]
fn every_way_to_write_the_image() {
    let base = sheets(&["f(z)=z^2", DISC, "f(D)"], [0.25, 0.0]).notes;
    for last in [
        "E=f(D)",
        "f(⦃z∣(z∈ℂ)∧(abs(z)<=1)⦄)",
        "⦃f(z)∣z∈D⦄",
        "E=⦃f(z)∣z∈D⦄",
        "⦃w∣(w∈ℂ)∧(@exists(z∈D) f(z)=w)⦄",
        "⦃w∣(w∈ℂ)∧(@exists(z∈D) w=f(z))⦄",
        "⦃z^2∣z∈D⦄",
        "⦃w^2∣w∈D⦄",
        "⦃z^2∣(z∈ℂ)∧(abs(z)<=1)⦄",
    ] {
        assert_eq!(sheets(&["f(z)=z^2", DISC, last], [0.25, 0.0]).notes, base, "{last}");
    }
    // 定義の名前は残る
    let l = Sheet::new(&["f(z)=z^2", DISC, "E=f(D)"]).set("cm", "sheets").read(2).unwrap();
    assert_eq!(l.def.as_deref(), Some("E"));
    assert!(l.used.contains(&"f".to_string()) && l.used.contains(&"D".to_string()), "{:?}", l.used);
}

#[test]
fn sliders_are_noted() {
    let s = Sheet::new(&["f(z)=z+k*conj(z)", "D=⦃z∣(z∈ℂ)∧(abs(z)<=a)⦄", "f(D)"]).param("k", 0.5).param("a", 2.0).set("cm", "sheets");
    let used = s.read(2).unwrap().used_params;
    assert!(used.contains(&"k".to_string()) && used.contains(&"a".to_string()), "{used:?}");
    // (1 − k²)·π a² = 0.75·4π
    close(number(&drawn(&s, 2), "像そのものの面積 ≈"), 3.0 * PI, 3e-3);
}

fn checker(rows: &[&str]) -> Scene {
    let s = drawn(&Sheet::new(rows).set("cm", "checker").set("cms", 0.25), rows.len() - 1);
    assert_eq!(s.notes.len(), 5, "{:?}", s.notes);
    s
}

fn names(s: &Scene) -> Vec<&str> {
    s.fills.iter().map(|l| l.name.as_str()).collect()
}

#[test]
fn checkers() {
    let s = checker(&["f(z)=z^2", DISC, "f(D)"]);
    has(&s, &["どれも 90°", "どの升目でも保ちます", "正方形のまま", "z = 0（辺の長さが 0"]);
    assert_eq!(names(&s), ["向きを保つ・濃い升目", "向きを保つ・薄い升目"]);
    let s = checker(&["f(z)=conj(z)", DISC, "f(D)"]);
    has(&s, &["どれも 90°", "どの升目でも逆になります", "正方形のまま"]);
    assert_eq!(names(&s), ["向きが逆・濃い升目", "向きが逆・薄い升目"]);
    // 横に 1.5 倍・縦に 0.5 倍: 角は直角のままでも、正方形ではない
    let s = checker(&["f(z)=z+1/2*conj(z)", DISC, "f(D)"]);
    has(&s, &["どれも 90°", "正方形のままではありません", "拡大率の比 3"]);
    // (1, ½) と (½, 1) の間の角 = acos(0.8) = 36.87°
    has(&checker(&["f(z)=z+i/2*conj(z)", DISC, "f(D)"]), &["36.87°", "直角は保ちません"]);
    // z + z̄²/2 は |z| = 1 で裏返る: |z| ≤ 2 の面積の 1/4 が表
    let s = checker(&["f(z)=z+1/2*conj(z)^2", "K=⦃z∣(z∈ℂ)∧(abs(z)<=2)⦄", "f(K)"]);
    close(number(&s, "向き: 元の面積の"), 25.0, 0.02);
    // 関数の行だけなら、右上の正方形 [0, 2]²（幅 20 の 0.15 倍に近い数）から
    let s = checker(&["f(z)=z^2+0.4*conj(z)"]);
    assert!(s.kind.contains("0 ≤ Re z ≤ 2"), "{}", s.kind);
    // |z| < 0.2 だけ裏返る: 四分円の面積 π/100 は 4 の 0.785%
    has(&s, &["で向きが逆になります"]);
    close(number(&s, "向き: 元の面積の"), 99.215, 1e-3);
    // 市松の面積は、濃い升目と薄い升目を合わせて像の全体
    let s = checker(&["f(z)=2z", "Q=⦃z∣(z∈ℂ)∧(0<=Re z<=1, 0<=Im z<=1)⦄", "f(Q)"]);
    let area = |l: &graph_core::scene::Layer| l.points.chunks_exact(9).map(|t| 0.5 * ((t[3] - t[0]) * (t[7] - t[1]) - (t[4] - t[1]) * (t[6] - t[0])).abs()).sum::<f64>();
    let list: Vec<f64> = s.fills.iter().map(area).collect();
    close(list[0], 2.0, 1e-3);
    close(list[1], 2.0, 1e-3);
}

/// 4 次元の図では、入力を z の平面・像を w の平面に置く
#[test]
fn four_dimensions() {
    use graph_core::equation::Space;
    graph_core::generic::install("f(z)=z^2", &mut ["f(z)=z^2".to_string()], &Default::default()).map(|_defs| {
        let see = |axes: [usize; 3]| {
            let l = graph_core::views::look("f(z)=z^2", &Default::default(), &Space::basic(4, axes, vec![0.0; 4]), [-3.0, 3.0, -3.0, 3.0, -3.0, 3.0], false, "cm=bend\ncmx=1\ncmy=1\ncmh=0.5").unwrap();
            let Plot::Scene(s) = l.plot else { panic!("{}", l.kind) };
            s
        };
        // (Re z, Im z, Re w): z₀ = 1 + i は (1, 1, 0)、f(z₀) = 2i は (0, 0, 0)
        let s = see([0, 1, 2]);
        assert_eq!(&s.points[0].points[..3], [1.0, 1.0, 0.0]);
        assert_eq!(&s.points[1].points[..3], [0.0, 0.0, 0.0]);
        // (Re w, Im w, Re z): (0, 0, 1) と (0, 2, 0)
        let s = see([2, 3, 0]);
        assert_eq!(&s.points[0].points[..3], [0.0, 0.0, 1.0]);
        assert_eq!(&s.points[1].points[..3], [0.0, 2.0, 0.0]);
    }).unwrap();
}

/// 使えない行では、わけを書いて今までの図のまま
#[test]
fn rows_without_a_map() {
    let l = Sheet::new(&["y=x^2"]).set("cm", "bend").read(0).unwrap();
    assert!(l.over.expect("注").notes[0].contains("写像の図を描けません"));
    let l = Sheet::new(&["f(z)=z^2", DISC, "f(D)"]).set("cm", "bend").read(2).unwrap();
    let notes = match l.plot {
        Plot::Scene(s) => s.notes,
        _ => l.over.expect("注").notes,
    };
    assert!(notes.iter().any(|n| n.contains("f(z) = … の行で見られます")), "{notes:?}");
}
