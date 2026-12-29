//! ハッセ図・推移閉包（`docs/plan-relations.md` の FN2。文書 13）と、要素が多い有限の台の格子の点（#287 の申し送り）。
//! 式は latex.ts が変えた後の、計算エンジンの文字で書く（`A=\{1,\dots,12\}` は 12 個を並べたもの、`a\mid b` は `a∣b`）

use graph_core::diagram::{self, Diagram, Layout, Request, CLOSURE, DASHED, DIGRAPH, HASSE, SOLID};
use graph_core::equation::{compile_with, Plot, Space};
use graph_core::eval::Params;
use graph_core::expand::{install, kind_label, notes, Defs};
use graph_core::relation::judge::screen::{show_on, Spec};
use graph_core::relation::judge::COMPLETE;

const FRAME: [f64; 4] = [-10.0, 10.0, -6.0, 6.0];

fn upto(name: &str, n: usize) -> String {
    format!("{name}=⦃{}⦄", (1..=n).map(|k| k.to_string()).collect::<Vec<_>>().join(","))
}

/// 行 `src` を、見せ方 `view` を頼んで組み立てる: (描いた形, 説明, 図, 注記)
fn drawn(src: &str, defs: &str, view: u32) -> (Plot, Option<String>, Option<Diagram>, Vec<String>) {
    let _d = install(Defs::parse(defs, &Params::new()));
    let mut space = Space::standard();
    space.flat_slice = true;
    diagram::set_request(Some(Request { view, frame: FRAME }));
    let plot = compile_with(src, &Params::new(), &space);
    diagram::set_request(None);
    let d = diagram::take_drawn().and_then(|d| d.diagram);
    (plot.unwrap_or_else(|e| panic!("{src}: {e}")), kind_label(), d, notes())
}

/// 折れ線の並び（NaN で区切る）の数
fn runs(plot: &Plot) -> usize {
    let Plot::Points { points, line: true, .. } = plot else { panic!("線にならない: {}", plot.kind_label()) };
    let mut count = 0;
    let mut open = false;
    for p in points {
        if p[0].is_nan() {
            open = false;
        } else if !open {
            open = true;
            count += 1;
        }
    }
    count
}

fn divides(n: usize) -> (String, &'static str) {
    let line = "R= ⦃(a,b)∣((a,b)∈A×A)∧(a∣b)⦄";
    (format!("{}\n{line}", upto("A", n)), line)
}

/// 完了の条件: 整除（1〜12）の被覆の辺 14 本、段 0（1）・1（2, 3, 5, 7, 11）・2（4, 6, 9, 10）・3（8, 12）。
/// 交差の数が並べ替えの前より増えない。情報の行「極大元 7, 8, 9, 10, 11, 12 · 極小元 1 · 最小元 1」
#[test]
fn divisibility_hasse() {
    let (defs, line) = divides(12);
    let (plot, kind, d, _) = drawn(line, &defs, HASSE);
    let d = d.expect("ハッセ図");
    assert_eq!(d.layout, Layout::Hasse);
    assert_eq!(d.edges.len(), 14);
    assert!(d.edges.iter().all(|e| e.style == SOLID && e.from != e.to));
    // 被覆の辺は a ∣ b で、間に入る要素が無い（例: 1 → 2 はあるが 1 → 4 は無い）
    let has = |a: usize, b: usize| d.edges.iter().any(|e| e.from == a - 1 && e.to == b - 1);
    assert!(has(1, 2) && has(2, 4) && has(4, 8) && has(6, 12) && has(4, 12) && has(5, 10) && has(1, 11));
    assert!(!has(1, 4) && !has(2, 8) && !has(2, 12) && !has(3, 12));
    let tier = |l: usize| (1..=12).filter(|&k| d.levels[k - 1] == l).collect::<Vec<_>>();
    assert_eq!((tier(0), tier(1), tier(2), tier(3)), (vec![1], vec![2, 3, 5, 7, 11], vec![4, 6, 9, 10], vec![8, 12]));
    // 下から上へ: 段が上ほど縦の位置が大きく、辺はいつも下から上
    for e in &d.edges {
        assert!(d.nodes[e.to][1] > d.nodes[e.from][1], "{e:?}");
    }
    for k in 0..12 {
        for j in 0..12 {
            if d.levels[k] == d.levels[j] {
                assert_eq!(d.nodes[k][1], d.nodes[j][1]);
            }
        }
    }
    // 枠の中
    assert!(d.nodes.iter().all(|p| p[0] > FRAME[0] && p[0] < FRAME[1] && p[1] > FRAME[2] && p[1] < FRAME[3]));
    // 交差は並べ替えの前より増えない
    let inside = |i: usize, j: usize| (j + 1) % (i + 1) == 0;
    let els: Vec<Vec<f64>> = (1..=12).map(|k| vec![k as f64]).collect();
    let before = diagram::hasse(els.clone(), &inside, FRAME, 0).unwrap();
    assert_eq!(before.edges.len(), 14);
    assert!(diagram::crossings(&d) <= diagram::crossings(&before), "{} > {}", diagram::crossings(&d), diagram::crossings(&before));
    assert_eq!(diagram::hasse(els, &inside, FRAME, 4).unwrap(), d);
    // 線: 点 12 個（長さ 0）と辺 14 本。矢じりは無い
    assert_eq!(runs(&plot), 12 + 14);
    assert_eq!(
        kind.as_deref(),
        Some("ハッセ図（点 12 個・被覆の辺 14 本・4 段） · 極大元 7, 8, 9, 10, 11, 12 · 極小元 1 · 最小元 1")
    );
    // 札: 極小元 1 は下。どの札もつながる辺から 60° 以上離れた向き。札は点と重ならない
    assert_eq!(d.labels, (1..=12).map(|k| k.to_string()).collect::<Vec<_>>());
    let a = d.label_anchors();
    let dir = |k: usize| [a[4 * (k - 1) + 2], a[4 * (k - 1) + 3]];
    assert!(dir(1)[1] < -0.99, "{:?}", dir(1));
    for e in &d.edges {
        for (v, w) in [(e.from, e.to), (e.to, e.from)] {
            let (o, p, q) = (dir(v + 1), d.nodes[v], d.nodes[w]);
            let (ex, ey) = (q[0] - p[0], q[1] - p[1]);
            let cos = (o[0] * ex + o[1] * ey) / ex.hypot(ey);
            assert!(cos < 0.5, "札 {} が辺 {e:?} に近い（{o:?}）", v + 1);
        }
    }
    for k in 0..12 {
        assert!((a[4 * k] - d.nodes[k][0]).hypot(a[4 * k + 1] - d.nodes[k][1]) > 0.0);
    }
}

/// 鎖（≤ の全順序）は 1 列に縦に並ぶ。最大元・最小元がある
#[test]
fn chain_and_antichain() {
    let line = "R= ⦃(a,b)∣((a,b)∈A×A)∧(a<=b)⦄";
    let defs = format!("{}\n{line}", upto("A", 5));
    let (_, kind, d, _) = drawn(line, &defs, HASSE);
    let d = d.expect("ハッセ図");
    assert_eq!(d.edges.len(), 4);
    assert_eq!(d.levels, vec![0, 1, 2, 3, 4]);
    assert!(d.nodes.iter().all(|p| p[0] == d.nodes[0][0]));
    assert_eq!(kind.as_deref(), Some("ハッセ図（点 5 個・被覆の辺 4 本・5 段） · 極大元 5 · 極小元 1 · 最大元 5 · 最小元 1"));
    // 等号だけ（反鎖）: 辺 0 本・1 段。全部が極大元で極小元
    let line = "R= ⦃(a,b)∣((a,b)∈A×A)∧(a=b)⦄";
    let defs = format!("{}\n{line}", upto("A", 3));
    let (_, kind, d, _) = drawn(line, &defs, HASSE);
    assert_eq!(d.expect("ハッセ図").edges.len(), 0);
    assert_eq!(kind.as_deref(), Some("ハッセ図（点 3 個・被覆の辺 0 本・1 段） · 極大元 1, 2, 3 · 極小元 1, 2, 3"));
}

/// 半順序でなければ、成り立たない法則を注記して有向グラフで描く（BF18 で上限を外した。25 個以上も有向グラフ）
#[test]
fn hasse_needs_partial_order() {
    let a = upto("A", 6);
    for (cond, law) in [("mod((a)-(b),3)=0", "反対称律"), ("a<b", "反射律"), ("abs(a-b)<=1", "反対称律")] {
        let line = format!("R= ⦃(a,b)∣((a,b)∈A×A)∧({cond})⦄");
        let (_, kind, d, notes) = drawn(&line, &format!("{a}\n{line}"), HASSE);
        assert!(notes.iter().any(|n| n == &format!("ハッセ図は半順序だけ（{law} ✗）。有向グラフで描いています")), "{cond}: {notes:?}");
        assert_eq!(d.expect("有向グラフ").layout, Layout::Circle, "{cond}");
        assert!(kind.is_some_and(|k| k.starts_with("有向グラフ")));
    }
    // 推移律だけが成り立たない（反射的で反対称）: 1 ≤ 2 ≤ 3 の隣だけ
    let line = "R= ⦃(a,b)∣((a,b)∈A×A)∧(b=a∨b=a+1)⦄";
    let (_, _, _, notes) = drawn(line, &format!("{}\n{line}", upto("A", 3)), HASSE);
    assert!(notes.iter().any(|n| n.contains("（推移律 ✗）")), "{notes:?}");
    // 25 個以上で半順序でなくても、有向グラフ（BF18 の決めたこと 1。前は格子の点）
    let line = "R= ⦃(a,b)∣((a,b)∈A×A)∧(a<b)⦄";
    let (plot, _, d, notes) = drawn(line, &format!("{}\n{line}", upto("A", 30)), HASSE);
    assert!(d.is_some_and(|d| d.layout == Layout::Circle) && matches!(plot, Plot::Points { line: true, .. }));
    assert!(notes.iter().any(|n| n == "ハッセ図は半順序だけ（反射律 ✗）。有向グラフで描いています"), "{notes:?}");
}

/// ハッセ図は多くの要素を並べられる（BF18 で 128 個の上限を外した）
#[test]
fn hasse_beyond_digraph_limit() {
    let (defs, line) = divides(60);
    let (_, kind, d, _) = drawn(line, &defs, HASSE);
    let d = d.expect("60 個のハッセ図");
    assert_eq!(d.nodes.len(), 60);
    // 最長の鎖 1 | 2 | 4 | 8 | 16 | 32
    assert_eq!(d.levels.iter().max(), Some(&5));
    assert!(kind.is_some_and(|k| k.contains("最小元 1") && k.contains("ほか ")));
    let (defs, line) = divides(129);
    let (plot, _, d, notes) = drawn(line, &defs, HASSE);
    assert!(d.is_some_and(|d| d.nodes.len() == 129) && matches!(plot, Plot::Points { line: true, .. }));
    assert!(notes.is_empty(), "{notes:?}");
}

/// 完了の条件: {(1, 2), (2, 3)} の推移閉包で (1, 3) が破線で足される
#[test]
fn transitive_closure_dashed() {
    let line = "R= ⦃(a,b)∣((a,b)∈A×A)∧(b=a+1)⦄";
    let defs = format!("{}\n{line}", upto("A", 3));
    let (plot, kind, d, _) = drawn(line, &defs, CLOSURE);
    let d = d.expect("有向グラフ");
    let pairs: Vec<(usize, usize, u8)> = d.edges.iter().map(|e| (e.from, e.to, e.style)).collect();
    assert_eq!(pairs, vec![(0, 1, SOLID), (0, 2, DASHED), (1, 2, SOLID)]);
    assert_eq!(kind.as_deref(), Some("有向グラフ（点 3 個・矢印 2 本。うち輪 0 本）。推移閉包で足した 1 本を破線で"));
    // 破線は短い線の並び（実線の辺 1 本 + 矢じり 1 つ より多い）
    let (plain, _, _, _) = drawn(line, &defs, DIGRAPH);
    assert_eq!(runs(&plain), 3 + 2 * 2);
    assert!(runs(&plot) > 3 + 2 * 3, "{}", runs(&plot));
    // 閉包の輪: 両向きの組 1 ⇄ 2 からは、輪 (1, 1)・(2, 2) が足される
    let extra = diagram::closure_extra(3, &|i, j| matches!((i, j), (0, 1) | (1, 0)));
    assert_eq!(extra, vec![(0, 0), (1, 1)]);
    // 推移的なら何も足さない
    let (defs, line) = divides(6);
    let (_, kind, d, _) = drawn(line, &defs, CLOSURE);
    assert!(d.expect("有向グラフ").edges.iter().all(|e| e.style == SOLID));
    assert!(kind.is_some_and(|k| k.ends_with("推移閉包で足す矢印は無い（推移的）")));
}

/// FN1 の有向グラフは前のまま（推移閉包を頼まなければ破線は無い）
#[test]
fn digraph_unchanged() {
    let (defs, line) = divides(12);
    let (_, kind, d, _) = drawn(line, &defs, DIGRAPH);
    let d = d.expect("有向グラフ");
    assert_eq!((d.layout, d.edges.len()), (Layout::Circle, 35));
    assert_eq!(kind.as_deref(), Some("有向グラフ（点 12 個・矢印 35 本。うち輪 12 本）"));
}

/// ハッセ図の上の反例の印（完全律 ✗ (2, 3): 比べられない 2 つの組の白丸 2 つ）
#[test]
fn witness_on_hasse() {
    let (defs, line) = divides(12);
    let (_, _, d, _) = drawn(line, &defs, HASSE);
    let d = d.expect("ハッセ図");
    let params = Params::new();
    let _g = install(Defs::parse(&defs, &params));
    let s = show_on(Some("R"), Some(Spec { mode: 2, witness: COMPLETE as i32, view: [-5.0, 5.0, -5.0, 5.0] }), &defs, &params, true, Some(&d));
    assert_eq!((s.marks.len(), s.holes.len()), (0, 6));
    assert!(!s.lines.is_empty());
}

/// #287 の申し送り: 要素が 65 個以上の台の関係の格子の点（A × A が 4096 個を超える）。前は直積をまとめて数え上げて上限に当たり、
/// 「条件が複雑すぎます」の誤りになっていた
#[test]
fn many_elements_grid_dots() {
    let line = "R= ⦃(a,b)∣((a,b)∈A×A)∧(a<=b)⦄";
    for n in [64usize, 65, 129, 300] {
        let defs = format!("{}\n{line}", upto("A", n));
        let (plot, kind, _, _) = drawn(line, &defs, 0);
        let Plot::Points { points, line: false, .. } = &plot else { panic!("{n}: {}", plot.kind_label()) };
        assert_eq!(points.len(), n * (n + 1) / 2, "{n}");
        assert_eq!(kind, Some(format!("有限集合の点 {} 個（すべての点 {} 個を調べた）", n * (n + 1) / 2, n * n)));
    }
    // 台が違う A × B（名前の直積）・3 つ組も
    let defs = format!("{}\n{}", upto("A", 100), upto("B", 50));
    let (plot, _, _, _) = drawn("⦃(a,b)∣((a,b)∈A×B)∧(b∣a)⦄", &defs, 0);
    let want: usize = (1..=100).map(|a| (1..=50).filter(|b| a % b == 0).count()).sum();
    assert!(matches!(&plot, Plot::Points { points, .. } if points.len() == want), "{}", plot.kind_label());
    let defs = upto("A", 20);
    let (plot, _, _, _) = drawn("⦃(a,b,c)∣((a,b,c)∈A×A×A)∧(a+b=c)⦄", &defs, 0);
    let want = (1..=20).flat_map(|a| (1..=20).map(move |b| a + b)).filter(|c| *c <= 20).count();
    assert!(matches!(&plot, Plot::Points { points, .. } if points.len() == want), "{}", plot.kind_label());
}

/// 並べ替えで交差が減る（整除（1〜30）: 46 → 23）。手間の上限で止めても、前より増えない
#[test]
fn reordering_reduces_crossings() {
    let inside = |i: usize, j: usize| (j + 1) % (i + 1) == 0;
    for n in [30usize, 60] {
        let els: Vec<Vec<f64>> = (1..=n).map(|k| vec![k as f64]).collect();
        let (before, after) = (diagram::hasse(els.clone(), &inside, FRAME, 0).unwrap(), diagram::hasse(els, &inside, FRAME, 4).unwrap());
        assert!(diagram::crossings(&after) * 3 <= diagram::crossings(&before) * 2, "{n}: {} → {}", diagram::crossings(&before), diagram::crossings(&after));
    }
}

/// 時間: 整除（1〜128）のハッセ図（被覆 224 本・並べ替えは手間の上限で止まる）が 300 ms 以内
#[test]
#[cfg_attr(not(feature = "timing"), ignore = "時間だけを測る（--features timing）")]
fn hasse_128_time() {
    let (defs, line) = divides(128);
    let t = std::time::Instant::now();
    let (_, _, d, _) = drawn(line, &defs, HASSE);
    let ms = t.elapsed().as_secs_f64() * 1e3;
    let d = d.expect("128 個のハッセ図");
    assert_eq!(d.nodes.len(), 128);
    eprintln!("整除（1〜128）のハッセ図: {ms:.1} ms（交差 {}）", diagram::crossings(&d));
    assert!(ms < 300.0, "{ms} ms");
}
