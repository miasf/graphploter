//! 有限集合の関係の図（`docs/plan-relations.md` の FN1。文書 13）と、FN0 の後に分かった直し（要素の次元・⇔ の台）。
//! 式は latex.ts が変えた後の、計算エンジンの文字で書く（`A=\{1,\dots,12\}` は 12 個を並べたもの、`a\mid b` は `a∣b`）

use graph_core::diagram::{self, Diagram, Request};
use graph_core::equation::{compile_with, Plot, Space};
use graph_core::eval::Params;
use graph_core::expand::{install, kind_label, notes, Defs};
use graph_core::relation::judge::screen::{show_on, witness_marks, Spec};
use graph_core::relation::judge::{self, Grade, Report, ANTISYMMETRIC, COMPLETE, REFLEXIVE, SYMMETRIC, TRANSITIVE};
use graph_core::relation;

const VIEW: [f64; 4] = [-5.0, 5.0, -5.0, 5.0];
const FRAME: [f64; 4] = [-10.0, 10.0, -6.0, 6.0];

fn upto(name: &str, n: usize) -> String {
    format!("{name}=⦃{}⦄", (1..=n).map(|k| k.to_string()).collect::<Vec<_>>().join(","))
}

/// 行 `src` を、見せ方 `view` を頼んで組み立てる: (描いた形, 説明, 図)
fn drawn(src: &str, defs: &str, view: u32) -> (Plot, Option<String>, Option<diagram::Drawn>) {
    let (p, k, d, _) = drawn_with_notes(src, defs, view);
    (p, k, d)
}

fn drawn_with_notes(src: &str, defs: &str, view: u32) -> (Plot, Option<String>, Option<diagram::Drawn>, Vec<String>) {
    let _d = install(Defs::parse(defs, &Params::new()));
    let mut space = Space::standard();
    space.flat_slice = true;
    diagram::set_request(Some(Request { view, frame: FRAME }));
    let plot = compile_with(src, &Params::new(), &space);
    diagram::set_request(None);
    let d = diagram::take_drawn();
    (plot.unwrap_or_else(|e| panic!("{src}: {e}")), kind_label(), d, notes())
}

fn judged(defs: &str, name: &str) -> Report {
    let params = Params::new();
    let _d = install(Defs::parse(defs, &params));
    let r = relation::of(name).unwrap_or_else(|| panic!("{defs}: {name} が関係にならない"));
    judge::judge_within(&r, &params, VIEW, 1e6)
}

/// 折れ線の並び（NaN で区切る）を、折れ線ごとに分ける
fn runs(points: &[[f64; 3]]) -> Vec<Vec<[f64; 2]>> {
    let mut out = vec![Vec::new()];
    for p in points {
        if p[0].is_nan() {
            out.push(Vec::new());
        } else {
            out.last_mut().unwrap().push([p[0], p[1]]);
        }
    }
    out.retain(|r| !r.is_empty());
    out
}

fn dist(a: [f64; 2], b: [f64; 2]) -> f64 {
    (a[0] - b[0]).hypot(a[1] - b[1])
}

/// 完了の条件: 整除（1〜12）で点 12 個・矢印 35 本（輪 12 本を含む）・札 12 枚、矢じりの向きが a → b
#[test]
fn divisibility_digraph() {
    let line = "R= ⦃(a,b)∣((a,b)∈A×A)∧(a∣b)⦄";
    let defs = format!("{}\n{line}", upto("A", 12));
    let (plot, kind, d) = drawn(line, &defs, 1);
    let Plot::Points { points, line: true, .. } = plot else { panic!("有向グラフの線にならない: {}", plot.kind_label()) };
    assert_eq!(kind.as_deref(), Some("有向グラフ（点 12 個・矢印 35 本。うち輪 12 本）"));
    let d: Diagram = d.and_then(|d| d.diagram).expect("図が残らない");
    assert_eq!(d.nodes.len(), 12);
    assert_eq!(d.edges.len(), 35);
    assert_eq!(d.edges.iter().filter(|e| e.from == e.to).count(), 12);
    assert_eq!(d.labels, (1..=12).map(|k| k.to_string()).collect::<Vec<_>>());
    assert_eq!(d.label_anchors().len(), 4 * 12);
    // 円は枠の中央（横 20 × 縦 12 の枠なら、半径は縦に合わせる）
    assert_eq!(d.center, [0.0, 0.0]);
    assert!(d.nodes.iter().all(|p| (dist(*p, d.center) - d.radius).abs() < 1e-9 && d.radius < 6.0));
    // 線: 点 12 個（長さ 0）、辺ごとに道と矢じり
    let rs = runs(&points);
    assert_eq!(rs.len(), 12 + 2 * 35);
    for (k, r) in rs[..12].iter().enumerate() {
        assert!(r.iter().all(|p| *p == d.nodes[k]), "点 {k}");
    }
    for (e, pair) in d.edges.iter().zip(rs[12..].chunks(2)) {
        let (path, head) = (&pair[0], &pair[1]);
        assert_eq!(head.len(), 3);
        let tip = head[1];
        assert_eq!(tip, *path.last().unwrap(), "矢じりは道の終わり");
        if e.from != e.to {
            // 矢じりは行き先 b の近く（a → b）
            assert!(dist(tip, d.nodes[e.to]) < dist(tip, d.nodes[e.from]), "{e:?}");
            assert!(dist(path[0], d.nodes[e.from]) < dist(path[0], d.nodes[e.to]), "{e:?}");
        }
    }
    // 札は点と重ならない（外向き・輪の先）
    for (k, a) in d.label_anchors().chunks(4).enumerate() {
        assert!(dist([a[0], a[1]], d.center) > d.radius, "札 {k} が円の内側");
        assert!(((a[2] * a[2] + a[3] * a[3]) - 1.0).abs() < 1e-12);
    }
}

/// 既定（格子の点）は FN0 の絵のまま。有向グラフにできる行かは覚える
#[test]
fn grid_dots_stay_by_default() {
    let line = "R= ⦃(a,b)∣((a,b)∈A×A)∧(a∣b)⦄";
    let defs = format!("{}\n{line}", upto("A", 12));
    let (plot, kind, d) = drawn(line, &defs, 0);
    assert!(matches!(&plot, Plot::Points { points, line: false, .. } if points.len() == 35));
    assert_eq!(kind.as_deref(), Some("有限集合の点 35 個（すべての点 144 個を調べた）"));
    let d = d.expect("有向グラフにできる行");
    assert!(d.available && d.diagram.is_none());
    // 台が違う A × B・実数の台・関係でない行は、有向グラフにできない
    let defs2 = format!("{}\nB=⦃0,1⦄", upto("A", 3));
    for (src, defs) in [
        ("⦃(a,b)∣((a,b)∈A×B)∧(a<=b)⦄", defs2.as_str()),
        ("⦃(x,y)∣x<=y⦄", ""),
        ("y=x", ""),
    ] {
        let (_, _, d) = drawn(src, defs, 1);
        assert!(d.is_none_or(|d| !d.available), "{src}");
    }
}

/// 24 個を超える台も有向グラフ（BF18 の決めたこと 1 で上限を外した。前は注記を出して格子の点）
#[test]
fn many_nodes() {
    let line = "R= ⦃(a,b)∣((a,b)∈A×A)∧(a<=b)⦄";
    let defs = format!("{}\n{line}", upto("A", 25));
    let (plot, _, d, notes) = drawn_with_notes(line, &defs, 1);
    assert!(matches!(&plot, Plot::Points { line: true, .. }));
    assert!(d.is_some_and(|d| d.available && d.diagram.is_some_and(|g| g.nodes.len() == 25)));
    assert!(notes.is_empty(), "{notes:?}");
}

/// FN0 の質問 3: ⇔ の定義で台を条件に書いた形も、全数の判定に回り、有向グラフにできる
#[test]
fn iff_with_carrier_is_finite() {
    let a = upto("A", 12);
    let iff = format!("{a}\nx∼y⇔(x,y)∈A×A∧x∣y");
    let set = format!("{a}\nR= ⦃(a,b)∣((a,b)∈A×A)∧(a∣b)⦄");
    let (r1, r2) = (judged(&iff, "∼"), judged(&set, "R"));
    assert_eq!((r1.carrier, r1.pairs), (2, 144));
    assert_eq!(r1.verdicts.map(|v| v.grade), r2.verdicts.map(|v| v.grade));
    for k in [REFLEXIVE, ANTISYMMETRIC, TRANSITIVE] {
        assert_eq!((r1.verdicts[k].grade, r1.verdicts[k].reason), (Grade::Proved, 1));
    }
    // 定義の行は有向グラフにできる（矢印 35 本）
    let (_, _, d) = drawn("x∼y⇔(x,y)∈A×A∧x∣y", &iff, 1);
    assert_eq!(d.and_then(|d| d.diagram).map(|d| d.edges.len()), Some(35));
    // 条件が 2 つ以上（∧ の入れ子）・左右を別々に書いた台も、全数の判定（mod 3 の合同 → 同値関係）
    let cong = "mod((x)-(y),3)=0";
    for line in [format!("x∼y⇔(x,y)∈A×A∧x<=12∧{cong}"), format!("x∼y⇔x∈A∧y∈A∧{cong}"), format!("x∼y⇔{cong}∧(x,y)∈A×A∧y>=1")] {
        let defs = format!("{a}\n{line}");
        let rep = judged(&defs, "∼");
        assert_eq!((rep.carrier, rep.pairs), (2, 144), "{line}");
        for k in [REFLEXIVE, SYMMETRIC, TRANSITIVE] {
            assert_eq!((rep.verdicts[k].grade, rep.verdicts[k].reason), (Grade::Proved, 1), "{line}: 性質 {k}");
        }
        // 定義の行の格子の点（FN0 の絵）: 合同な組 48 個
        let (plot, _, _) = drawn(&line, &defs, 0);
        assert!(matches!(&plot, Plot::Points { points, line: false, .. } if points.len() == 48), "{line}: {}", plot.kind_label());
    }
    // 集合の定義で左右を別々に書いた台は、有限集合のときだけ台にする（区間の [0, 1] は積分の領域にも使うので、台つきの関係にしない）
    let rep = judged(&format!("{a}\nR= ⦃(a,b)∣a∈A∧b∈A∧{}⦄", cong.replace('x', "a").replace('y', "b")), "R");
    assert_eq!(rep.carrier, 2);
    let _d = install(Defs::parse("D= ⦃(x,y)∣x∈[0,1]∧y∈[0,1]⦄", &Params::new()));
    let d = relation::of("D").expect("D は 2 つ組の集合");
    assert!(d.left.set.is_none() && d.right.set.is_none(), "{d:?}");
}

/// FN0 の残り: 平面の点の有限集合を台にした 4 つ組の関係。証拠は要素の次元（2）ごとに読む
#[test]
fn plane_point_elements() {
    let defs = "P=⦃(0,0),(1,0),(1,1)⦄\nR= ⦃(x,y,u,v)∣((x,y,u,v)∈P×P)∧(x<=u∧y<=v)⦄";
    let rep = judged(defs, "R");
    assert_eq!((rep.carrier, rep.dims, rep.pairs), (2, (2, 2), 9));
    assert_eq!(rep.verdicts[REFLEXIVE].grade, Grade::Proved);
    assert_eq!(rep.verdicts[TRANSITIVE].grade, Grade::Proved);
    assert_eq!(rep.verdicts[SYMMETRIC].grade, Grade::Refuted);
    // 対称律の証拠 a = (0, 0), b = (1, 0)（2 成分ずつ）
    assert_eq!(rep.verdicts[SYMMETRIC].witness[..4], [0.0, 0.0, 1.0, 0.0]);
    let flat = rep.flatten();
    assert_eq!(flat[88..], [2.0, 2.0]);
    // 格子の印は平面の点（a・b の 2 点を結ぶ）
    let (filled, open, lines) = witness_marks(&rep, SYMMETRIC);
    assert_eq!(filled, vec![[0.0, 0.0], [1.0, 0.0]]);
    assert!(open.is_empty() && lines.len() == 1);
    // 有向グラフ: 札は (0, 0) など、矢印は ≤ の組の 6 本
    let (_, _, d) = drawn("R= ⦃(x,y,u,v)∣((x,y,u,v)∈P×P)∧(x<=u∧y<=v)⦄", defs, 1);
    let d = d.and_then(|d| d.diagram).expect("平面の点の有向グラフ");
    assert_eq!(d.labels, ["(0, 0)", "(1, 0)", "(1, 1)"]);
    assert_eq!(d.edges.len(), 6);
    // 既定（格子の点）では 4 次元なので描かないが、有向グラフにできることを添える
    let (plot, _, d, notes) = drawn_with_notes("R= ⦃(x,y,u,v)∣((x,y,u,v)∈P×P)∧(x<=u∧y<=v)⦄", defs, 0);
    assert!(matches!(plot, Plot::Multi(ref v) if v.is_empty()));
    assert!(d.is_some_and(|d| d.available) && notes.iter().any(|n| n.contains("有向グラフにできます")));
    // ⇔ で書いた平面の点どうしの関係も
    let iff = "P=⦃(0,0),(1,0),(1,1)⦄\n(x,y)≼(u,v)⇔(x,y,u,v)∈P×P∧x<=u∧y<=v";
    let (_, _, d) = drawn("(x,y)≼(u,v)⇔(x,y,u,v)∈P×P∧x<=u∧y<=v", iff, 1);
    assert_eq!(d.and_then(|d| d.diagram).map(|d| d.edges.len()), Some(6));
    // 左右を別々に書いた台（latex.ts の `\left(x,y\right)\in P\land\left(u,v\right)\in P\land…`）も
    let iff = "P=⦃(0,0),(1,0),(1,1)⦄\n(x,y)≼(u,v)⇔(x,y)∈P∧(u,v)∈P∧x<=u∧y<=v";
    let rep = judged(iff, "≼");
    assert_eq!((rep.carrier, rep.dims, rep.pairs), (2, (2, 2), 9));
    let (_, _, d) = drawn("(x,y)≼(u,v)⇔(x,y)∈P∧(u,v)∈P∧x<=u∧y<=v", iff, 1);
    assert_eq!(d.and_then(|d| d.diagram).map(|d| d.edges.len()), Some(6));
}

/// 有向グラフの上の反例の印: 組は辺の中ほどの点（入る組は塗った丸、入らない組は白丸と、その辺の道）
#[test]
fn witness_on_digraph() {
    // 1 → 2 → 3 だけ（推移律 ✗: (1, 3) が入らない）
    let line = "R= ⦃(a,b)∣((a,b)∈A×A)∧(b=a+1)⦄";
    let defs = format!("{}\n{line}", upto("A", 3));
    let (_, _, d) = drawn(line, &defs, 1);
    let d = d.and_then(|d| d.diagram).expect("図");
    let params = Params::new();
    let _g = install(Defs::parse(&defs, &params));
    let s = show_on(Some("R"), Some(Spec { mode: 2, witness: TRANSITIVE as i32, view: VIEW }), &defs, &params, true, Some(&d));
    let w = &s.info[7 + 8 * TRANSITIVE..13 + 8 * TRANSITIVE];
    assert_eq!(w[..3], [1.0, 2.0, 3.0]);
    let pts = |v: &[f32]| v.chunks_exact(3).map(|p| [p[0] as f64, p[1] as f64]).collect::<Vec<_>>();
    let (filled, holes) = (pts(&s.marks), pts(&s.holes));
    assert_eq!((filled.len(), holes.len()), (2, 1));
    // 塗った丸は 1 → 2・2 → 3 の辺の上（2 つの点の間）、白丸は 1 と 3 の間
    // 辺の中ほど: 2 つの点から同じくらい離れ、2 点を結ぶ線から遠くない
    let between = |p: [f64; 2], i: usize, j: usize| {
        let (a, b, l) = (dist(p, d.nodes[i]), dist(p, d.nodes[j]), dist(d.nodes[i], d.nodes[j]));
        (a - b).abs() < 0.05 * l && a + b < 1.2 * l
    };
    assert!(between(filled[0], 0, 1) && between(filled[1], 1, 2), "{filled:?}");
    assert!(between(holes[0], 0, 2), "{holes:?}");
    assert!(!s.lines.is_empty(), "入らない組の道");
    // 完全律の ✗（1 と 3 はどちら向きも入らない）: 白丸 2 つ
    let s = show_on(Some("R"), Some(Spec { mode: 2, witness: COMPLETE as i32, view: VIEW }), &defs, &params, true, Some(&d));
    assert_eq!((s.marks.len(), s.holes.len()), (0, 6));
}

