//! 写像の矢印図・有限集合の像と逆像（`docs/plan-relations.md` の FN3。文書 13）。
//! 式は latex.ts が変えた後の、計算エンジンの文字で書く（`\{1,2\}` は `⦃1,2⦄`、矢印の書き方は `@arrow`、`f^{-1}[B]` は `f^(-1)[B]`）

use graph_core::diagram::{self, Diagram, Layout, Request, ARROWS, DOTS, TONE_GRAY, TONE_PICKED, TONE_PLAIN, TONE_RED};
use graph_core::equation::{compile_with, Plot, Space};
use graph_core::eval::Params;
use graph_core::expand::{install, kind_label, notes, Defs};
use graph_core::relation::judge::screen::{show_on, Spec};
use graph_core::relation::judge::{INJECTIVE, SURJECTIVE};

const FRAME: [f64; 4] = [-10.0, 10.0, -6.0, 6.0];
const VIEW: [f64; 4] = [-5.0, 5.0, -5.0, 5.0];

/// 完了の条件の f: A = {1, 2, 3, 4}、B = {0, 1, 2}、f(a) = ⌊a/2⌋（矢印の書き方）
const FLOOR: &str = "A=⦃1,2,3,4⦄\nB=⦃0,1,2⦄\n@arrow f= ⦃(a,y)∣((a,y)∈A×B)∧(y= floor(a/2))⦄";
const FLOOR_LINE: &str = "@arrow f= ⦃(a,y)∣((a,y)∈A×B)∧(y= floor(a/2))⦄";

struct Out {
    plot: Plot,
    kind: Option<String>,
    drawn: Option<diagram::Drawn>,
    notes: Vec<String>,
}

/// 行 `src` を、見せ方 `view` を頼んで組み立てる（`view` が None なら頼まない）
fn drawn(src: &str, defs: &str, view: Option<u32>) -> Out {
    let _d = install(Defs::parse(defs, &Params::new()));
    let mut space = Space::standard();
    space.flat_slice = true;
    diagram::set_request(view.map(|view| Request { view, frame: FRAME }));
    let plot = compile_with(src, &Params::new(), &space);
    diagram::set_request(None);
    let drawn = diagram::take_drawn();
    Out { plot: plot.unwrap_or_else(|e| panic!("{src}: {e}")), kind: kind_label(), drawn, notes: notes() }
}

fn diagram_of(o: &Out) -> Diagram {
    o.drawn.as_ref().and_then(|d| d.diagram.clone()).expect("図が残らない")
}

/// 列 c の札（上から）
fn column_labels(d: &Diagram, c: usize) -> Vec<String> {
    (0..d.nodes.len()).filter(|&i| d.column[i] == c).map(|i| d.labels[i].clone()).collect()
}

/// 点 i の列の中の番号の札（列 c の札）
fn node(d: &Diagram, c: usize, label: &str) -> usize {
    (0..d.nodes.len()).find(|&i| d.column[i] == c && d.labels[i] == label).unwrap_or_else(|| panic!("列 {c} に {label} が無い"))
}

/// 矢印（列 c1 の札 a → 列 c2 の札 b）
fn arrows_between(d: &Diagram, c1: usize, c2: usize) -> Vec<(String, String)> {
    d.edges.iter().filter(|e| d.column[e.from] == c1 && d.column[e.to] == c2).map(|e| (d.labels[e.from].clone(), d.labels[e.to].clone())).collect()
}

fn pairs(v: &[(&str, &str)]) -> Vec<(String, String)> {
    v.iter().map(|(a, b)| (a.to_string(), b.to_string())).collect()
}

/// 完了の条件: f(a) = ⌊a/2⌋ の矢印図は矢印 4 本、B の 1 が赤（2 本）、灰色 0 個
#[test]
fn floor_map_arrows() {
    for (line, defs) in [
        (FLOOR_LINE, FLOOR.to_string()),
        // 集合の形で書いた定義も同じ
        ("f= ⦃(a,b)∣((a,b)∈A×B)∧(b= floor(((a)/(2))))⦄", "A=⦃1,2,3,4⦄\nB=⦃0,1,2⦄\nf= ⦃(a,b)∣((a,b)∈A×B)∧(b= floor(((a)/(2))))⦄".to_string()),
    ] {
        let o = drawn(line, &defs, Some(ARROWS));
        let Plot::Points { line: true, .. } = o.plot else { panic!("矢印図の線にならない: {}", o.plot.kind_label()) };
        assert_eq!(o.kind.as_deref(), Some("矢印図（左の 4 個から右の 3 個へ・矢印 4 本） · 赤: 2 本以上来る 1"), "{line}");
        let dr = o.drawn.as_ref().unwrap();
        assert!(!dr.available && dr.arrows == 1, "A × B は有向グラフにしない・矢印図にはできる");
        let d = diagram_of(&o);
        assert_eq!(d.layout, Layout::Columns);
        assert_eq!(column_labels(&d, 0), ["1", "2", "3", "4"]);
        assert_eq!(column_labels(&d, 1), ["0", "1", "2"]);
        assert_eq!(arrows_between(&d, 0, 1), pairs(&[("1", "0"), ("2", "1"), ("3", "1"), ("4", "2")]));
        // 色分け: 右の 1 だけ赤、灰色は無い
        let red: Vec<usize> = (0..d.nodes.len()).filter(|&i| d.tones[i] == TONE_RED).collect();
        assert_eq!(red, vec![node(&d, 1, "1")]);
        assert!(!d.tones.contains(&TONE_GRAY));
        assert_eq!(d.node_marks(), vec![d.nodes[red[0]][0], d.nodes[red[0]][1], TONE_RED as f64]);
        // 左の列は左、右の列は右（札も外向き）。上から並ぶ
        let (l, r) = (node(&d, 0, "1"), node(&d, 1, "0"));
        assert!(d.nodes[l][0] < d.nodes[r][0]);
        assert!(d.nodes[node(&d, 0, "1")][1] > d.nodes[node(&d, 0, "4")][1]);
        let anchors = d.label_anchors();
        assert_eq!((anchors[4 * l + 2], anchors[4 * r + 2]), (-1.0, 1.0));
        // 矢じりは右の点の近く
        let Plot::Points { points, .. } = &o.plot else { unreachable!() };
        assert!(points.iter().any(|p| p[0].is_nan()), "NaN で区切った線");
    }
}

/// 既定（格子の点）は FN0 の絵のまま。矢印図にできることは覚える（有向グラフにはしない）
#[test]
fn rectangular_carrier_stays_dots() {
    let o = drawn(FLOOR_LINE, FLOOR, Some(DOTS));
    assert!(matches!(&o.plot, Plot::Points { points, line: false, .. } if points.len() == 4));
    assert_eq!(o.kind.as_deref(), Some("有限集合の点 4 個（全部の点 12 個を調べた）"));
    let d = o.drawn.expect("矢印図にできる行");
    assert!(!d.available && d.arrows == 1 && d.diagram.is_none());
    // 有向グラフを頼まれても、A × B は格子の点のまま（注記）
    let o = drawn(FLOOR_LINE, FLOOR, Some(1));
    assert!(matches!(&o.plot, Plot::Points { line: false, .. }));
    assert!(o.notes.iter().any(|n| n.contains("台が A × A（左右が同じ集合）のときだけ")), "{:?}", o.notes);
}

/// 完了の条件: f[{1, 2}] = {0, 1}、f⁻¹[{1}] = {2, 3}。既定は数直線の点、矢印図では部分集合と像を塗った丸にして枠で囲む
#[test]
fn images_and_preimages() {
    let o = drawn("f[⦃1,2⦄]", FLOOR, None);
    assert_eq!(o.kind.as_deref(), Some("f[{1, 2}] = {0, 1}（数直線の点 2 個）"));
    assert!(matches!(&o.plot, Plot::Points { points, line: false, .. } if points == &vec![[0.0, 0.0, 0.0], [1.0, 0.0, 0.0]]));
    assert!(o.drawn.is_some_and(|d| d.arrows == 3 && !d.available), "頼まなくても、矢印図にできることを返す");
    let o = drawn("f^(-1)[⦃1⦄]", FLOOR, Some(DOTS));
    assert_eq!(o.kind.as_deref(), Some("f⁻¹[{1}] = {2, 3}（数直線の点 2 個）"));
    assert!(matches!(&o.plot, Plot::Points { points, .. } if points == &vec![[2.0, 0.0, 0.0], [3.0, 0.0, 0.0]]));

    // 矢印図: 像
    let o = drawn("f[⦃1,2⦄]", FLOOR, Some(ARROWS));
    assert_eq!(o.kind.as_deref(), Some("f[{1, 2}] = {0, 1} · 矢印図（左の 4 個から右の 3 個へ・矢印 4 本）"));
    let d = diagram_of(&o);
    let picked: Vec<String> = (0..d.nodes.len()).filter(|&i| d.tones[i] == TONE_PICKED).map(|i| format!("{}{}", d.column[i], d.labels[i])).collect();
    assert_eq!(picked, ["01", "02", "10", "11"]);
    assert_eq!(d.frames.len(), 2);
    // 枠は、囲む点を中に、ほかの点を外に
    for f in &d.frames {
        assert_eq!(f.first(), f.last(), "閉じた折れ線");
    }
    let inside = |f: &Vec<[f64; 2]>, p: [f64; 2]| {
        let (x0, x1) = f.iter().fold((f64::INFINITY, f64::NEG_INFINITY), |(a, b), q| (a.min(q[0]), b.max(q[0])));
        let (y0, y1) = f.iter().fold((f64::INFINITY, f64::NEG_INFINITY), |(a, b), q| (a.min(q[1]), b.max(q[1])));
        (x0..=x1).contains(&p[0]) && (y0..=y1).contains(&p[1])
    };
    for i in 0..d.nodes.len() {
        let framed = d.frames.iter().any(|f| inside(f, d.nodes[i]));
        assert_eq!(framed, d.tones[i] == TONE_PICKED, "点 {} {}", d.column[i], d.labels[i]);
    }
    // 左の枠は札（左側）も囲む
    let a1 = node(&d, 0, "1");
    let anchor = [d.label_anchors()[4 * a1], d.label_anchors()[4 * a1 + 1]];
    assert!(inside(&d.frames[0], anchor) && d.frames[0].iter().any(|p| p[0] < anchor[0] - 0.1));

    // 矢印図: 逆像。部分集合（右の 1）と逆像（左の 2, 3）
    let o = drawn("f^(-1)[⦃1⦄]", FLOOR, Some(ARROWS));
    let d = diagram_of(&o);
    let picked: Vec<String> = (0..d.nodes.len()).filter(|&i| d.tones[i] == TONE_PICKED).map(|i| format!("{}{}", d.column[i], d.labels[i])).collect();
    assert_eq!(picked, ["02", "03", "11"]);
    assert!(o.kind.unwrap().starts_with("f⁻¹[{1}] = {2, 3} · 矢印図"));
}

/// 部分集合の要素は、列の中で続けて並べる（オイラー図。ほかの順は変えない）。名前の部分集合は名前で書く
#[test]
fn subsets_are_grouped() {
    let defs = format!("{FLOOR}\nA_0=⦃1,3⦄");
    let o = drawn("f[A_0]", &defs, Some(ARROWS));
    let d = diagram_of(&o);
    assert_eq!(column_labels(&d, 0), ["1", "3", "2", "4"]);
    assert_eq!(column_labels(&d, 1), ["0", "1", "2"]);
    assert!(o.kind.as_deref().unwrap().starts_with("f[A₀] = {0, 1} · "), "{:?}", o.kind);
    // 矢印は並べ替えても同じ組
    let mut got = arrows_between(&d, 0, 1);
    got.sort();
    assert_eq!(got, pairs(&[("1", "0"), ("2", "1"), ("3", "1"), ("4", "2")]));
    // 像が空なら ∅（台に無い要素は図に無いと書く）
    let o = drawn("f[⦃7⦄]", FLOOR, None);
    assert_eq!(o.kind.as_deref(), Some("f[{7}] = ∅（数直線の点 0 個）"));
    let o = drawn("f[⦃1,7⦄]", FLOOR, Some(ARROWS));
    assert!(o.kind.as_deref().unwrap().contains("左の列に無い 7 は描いていない"), "{:?}", o.kind);
}

/// 逆関係は同じ列のまま矢印を右から左へ。色分けは逆関係で（出る側が右の列）
#[test]
fn inverse_reverses_arrows() {
    let o = drawn("f^(-1)", FLOOR, Some(ARROWS));
    let d = diagram_of(&o);
    assert_eq!(column_labels(&d, 0), ["1", "2", "3", "4"]);
    assert_eq!(arrows_between(&d, 1, 0), pairs(&[("0", "1"), ("1", "2"), ("1", "3"), ("2", "4")]));
    assert!(arrows_between(&d, 0, 1).is_empty());
    // f⁻¹ では右の 1 から 2 本出る（赤）
    assert_eq!(o.kind.as_deref(), Some("矢印図（右の 3 個から左の 4 個へ・矢印 4 本） · 赤: 2 本以上出る 1"));
    assert_eq!(d.tones[node(&d, 1, "1")], TONE_RED);
    assert_eq!(d.pair_columns, (1, 0));
    // 既定は (b, a) の格子の点
    let o = drawn("f^(-1)", FLOOR, None);
    let Plot::Points { points, line: false, .. } = o.plot else { panic!() };
    assert_eq!(points, vec![[0.0, 1.0, 0.0], [1.0, 2.0, 0.0], [1.0, 3.0, 0.0], [2.0, 4.0, 0.0]]);
    assert!(o.drawn.is_some_and(|d| d.arrows == 1 && !d.available));
    // 定義の行 Q = f⁻¹ も同じ
    let defs = format!("{FLOOR}\nQ=f^(-1)");
    let o = drawn("Q=f^(-1)", &defs, Some(ARROWS));
    assert_eq!(arrows_between(&diagram_of(&o), 1, 0).len(), 4);
}

/// 合成 S ∘ R（R で行ってから S）は 3 列。色分けは合成の組で、左と右の列だけ
#[test]
fn composition_has_three_columns() {
    // R: A → B（a ↦ ⌊a/2⌋）、S: B → C（b ↦ b mod 2）
    let defs = format!("{FLOOR}\nC=⦃0,1⦄\nS= ⦃(b,c)∣((b,c)∈B×C)∧(c=mod(b,2))⦄");
    let o = drawn("S∘f", &defs, Some(ARROWS));
    let d = diagram_of(&o);
    assert_eq!(column_labels(&d, 0), ["1", "2", "3", "4"]);
    assert_eq!(column_labels(&d, 1), ["0", "1", "2"]);
    assert_eq!(column_labels(&d, 2), ["0", "1"]);
    assert_eq!(arrows_between(&d, 0, 1).len(), 4);
    assert_eq!(arrows_between(&d, 1, 2), pairs(&[("0", "0"), ("1", "1"), ("2", "0")]));
    let kind = o.kind.unwrap();
    assert!(kind.starts_with("矢印図（S ∘ f: 左の 4 個 → 真ん中の 3 個 → 右の 2 個・f の矢印 4 本・S の矢印 3 本。S ∘ f の組 4 個）"), "{kind}");
    // 右の 0 には 1, 4 から、1 には 2, 3 から来る（赤）。真ん中は色を付けない
    assert!(kind.contains("赤: 左の列の 2 つ以上から来る 0, 1"), "{kind}");
    assert_eq!(d.tones[node(&d, 2, "0")], TONE_RED);
    assert!((0..d.nodes.len()).filter(|&i| d.column[i] == 1).all(|i| d.tones[i] == TONE_PLAIN));
    let dr = o.drawn.as_ref().unwrap();
    assert_eq!(dr.arrows, 2);
    // 既定は合成の組の格子の点（1, 0)・(2, 1)・(3, 1)・(4, 0)
    let o = drawn("S∘f", &defs, None);
    let Plot::Points { points, .. } = o.plot else { panic!() };
    assert_eq!(points, vec![[1.0, 0.0, 0.0], [2.0, 1.0, 0.0], [3.0, 1.0, 0.0], [4.0, 0.0, 0.0]]);
    assert_eq!(o.kind.as_deref(), Some("有限集合の点 4 個（全部の点 8 個を調べた）"));
    // 定義の行 T = S ∘ f と名前だけの行 T も
    let defs2 = format!("{defs}\nT=S∘f");
    for src in ["T=S∘f", "T"] {
        let o = drawn(src, &defs2, Some(ARROWS));
        assert_eq!(diagram_of(&o).column.iter().filter(|c| **c == 2).count(), 2, "{src}");
    }
}

/// 台が A × A の関係も矢印図にできる（左右に同じ A）。有向グラフもそのまま
#[test]
fn square_relation_as_arrows() {
    let defs = "A=⦃1,2,3⦄\nR= ⦃(a,b)∣((a,b)∈A×A)∧(a<b)⦄";
    let line = "R= ⦃(a,b)∣((a,b)∈A×A)∧(a<b)⦄";
    let o = drawn(line, defs, Some(ARROWS));
    let d = diagram_of(&o);
    assert_eq!(column_labels(&d, 0), column_labels(&d, 1));
    assert!(o.drawn.as_ref().is_some_and(|d| d.available && d.arrows == 1));
    // 3 から出る矢印が無い（灰色）、1 から 2 本出る（赤）、1 に来ない（灰色）、3 に 2 本来る（赤）
    assert_eq!(o.kind.as_deref(), Some("矢印図（左の 3 個から右の 3 個へ・矢印 3 本） · 灰色: 矢印の出ない 3 · 赤: 2 本以上出る 1 · 灰色: 矢印の来ない 1 · 赤: 2 本以上来る 3"));
    let o = drawn(line, defs, Some(1));
    assert_eq!(o.kind.as_deref(), Some("有向グラフ（点 3 個・矢印 3 本。うち輪 0 本）"));
    // 全単射なら色は付かない
    let defs = "A=⦃1,2,3⦄\nB=⦃4,5,6⦄\nR= ⦃(a,b)∣((a,b)∈A×B)∧(b=a+3)⦄";
    let o = drawn("R= ⦃(a,b)∣((a,b)∈A×B)∧(b=a+3)⦄", defs, Some(ARROWS));
    assert_eq!(o.kind.as_deref(), Some("矢印図（左の 3 個から右の 3 個へ・矢印 3 本） · どの点も矢印 1 本（全単射）"));
    assert!(diagram_of(&o).node_marks().is_empty());
}

/// 反例の印は、左の列の x と右の列の y の矢印の上（単射 ✗ は 2 → 1・3 → 1、全射 ✗ は右の点）
#[test]
fn witness_on_arrows() {
    let o = drawn(FLOOR_LINE, FLOOR, Some(ARROWS));
    let d = diagram_of(&o);
    let params = Params::new();
    let _g = install(Defs::parse(FLOOR, &params));
    let s = show_on(Some("f"), Some(Spec { mode: 2, witness: INJECTIVE as i32, view: VIEW }), FLOOR, &params, true, Some(&d));
    let pts = |v: &[f32]| v.chunks_exact(3).map(|p| [p[0] as f64, p[1] as f64]).collect::<Vec<_>>();
    let filled = pts(&s.marks);
    assert_eq!(filled.len(), 2, "{:?}", s.info);
    let one = d.nodes[node(&d, 1, "1")];
    for (p, a) in filled.iter().zip(["2", "3"]) {
        let from = d.nodes[node(&d, 0, a)];
        // 矢印の中ほど（2 点の真ん中の近く）
        let mid = [(from[0] + one[0]) / 2.0, (from[1] + one[1]) / 2.0];
        assert!((p[0] - mid[0]).hypot(p[1] - mid[1]) < 0.1 * (from[0] - one[0]).abs(), "{p:?} {mid:?}");
    }
    // 全射の反例は無い（右の点は全部に来る）。A を 1〜2 にすると右の 2 に来ない
    let defs = "A=⦃1,2⦄\nB=⦃0,1,2⦄\n@arrow f= ⦃(a,y)∣((a,y)∈A×B)∧(y= floor(a/2))⦄";
    let o = drawn(FLOOR_LINE, defs, Some(ARROWS));
    let d = diagram_of(&o);
    let _g = install(Defs::parse(defs, &params));
    let s = show_on(Some("f"), Some(Spec { mode: 2, witness: SURJECTIVE as i32, view: VIEW }), defs, &params, true, Some(&d));
    let holes = pts(&s.holes);
    let two = d.nodes[node(&d, 1, "2")];
    assert!(holes.len() == 1 && (holes[0][0] - two[0]).hypot(holes[0][1] - two[1]) < 1e-5, "{holes:?}");
    assert_eq!(d.tones[node(&d, 1, "2")], TONE_GRAY);
}

/// 像の要素は 16 個まで並べる。1 列が 128 個を超える矢印図は注記を出して既定の絵
#[test]
fn long_lists_and_many_elements() {
    let list = |n: usize| (1..=n).map(|k| k.to_string()).collect::<Vec<_>>().join(",");
    let defs = format!("A=⦃{}⦄\nR= ⦃(a,b)∣((a,b)∈A×A)∧(b=a)⦄", list(20));
    let o = drawn(&format!("R[⦃{}⦄]", list(20)), &defs, None);
    let kind = o.kind.unwrap();
    assert!(kind.contains("= {1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, …}（20 個）"), "{kind}");
    let defs = format!("A=⦃{}⦄\nR= ⦃(a,b)∣((a,b)∈A×A)∧(b=a)⦄", list(129));
    let o = drawn("R^(-1)", &defs, Some(ARROWS));
    assert!(matches!(o.plot, Plot::Points { line: false, .. }));
    assert!(o.notes.iter().any(|n| n.contains("矢印図は 1 列 128 個まで（今は 129 個）")), "{:?}", o.notes);
}

/// 実数の台の逆関係・合成・像は、今までの道のまま（矢印図にできない）
#[test]
fn real_carriers_untouched() {
    let defs = "f(x)=x^(2)\nA= ⦃x∣-1<=x<=2⦄\nR= ⦃(x,y)∣y=x+1⦄\nS= ⦃(x,y)∣y=2x⦄\nP= ⦃(x,y)∣((x,y)∈ℝ×ℝ)∧(y=x^(2))⦄";
    for src in ["f[A]", "R^(-1)", "S∘R", "P[⦃1,2⦄]"] {
        let o = drawn(src, defs, None);
        assert!(o.drawn.is_none_or(|d| d.arrows == 0 && !d.available), "{src}");
        assert!(!o.kind.unwrap_or_default().contains("矢印図"), "{src}");
    }
}

/// FN2 の申し送り: 整除（1〜12）のハッセ図は、となりの 2 つの段を同時に動かす仕上げで交差 0
#[test]
fn hasse_divisibility_has_no_crossings() {
    let defs = "A=⦃1,2,3,4,5,6,7,8,9,10,11,12⦄\nR= ⦃(a,b)∣((a,b)∈A×A)∧(a∣b)⦄";
    let o = drawn("R= ⦃(a,b)∣((a,b)∈A×A)∧(a∣b)⦄", defs, Some(2));
    let d = diagram_of(&o);
    assert_eq!(d.edges.len(), 14);
    assert_eq!(diagram::crossings(&d), 0);
}
