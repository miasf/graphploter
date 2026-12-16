//! 関係と写像 2（`docs/plan-bugfix.md` の BF18）: ハッセ図・矢印図・有向グラフの要素の数の上限を外して時間で区切る（決めたこと 1）、
//! 画面からの関係の判定は 200 ms（決めたこと 6）、写像どうしの合成 `Q ∘ P` は代入した関数として説明する（決めたこと 8）。
//! 式は latex.ts が変えた後の、計算エンジンの文字で書く（`A=\{1,\dots,12\}` は 12 個を並べたもの、`a\mid b` は `a∣b`）

use graph_core::diagram::{self, Layout, Request, CLOSURE, DASHED, DIGRAPH, HASSE};
use graph_core::equation::{compile_with, Plot, Space};
use graph_core::eval::Params;
use graph_core::expand::{install, kind_label, notes, Defs};
use graph_core::relation::judge::screen::{show, Spec};
use graph_core::relation::judge::{self, BUDGET_MS, SCREEN_BUDGET_MS};
use graph_core::{definitions, diagram_style, mesh, plot, timing, MeshResult};

const FRAME: [f64; 4] = [-10.0, 10.0, -6.0, 6.0];

fn upto(name: &str, n: usize) -> String {
    format!("{name}=⦃{}⦄", (1..=n).map(|k| k.to_string()).collect::<Vec<_>>().join(","))
}

fn divides(n: usize) -> (String, &'static str) {
    let line = "R= ⦃(a,b)∣((a,b)∈A×A)∧(a∣b)⦄";
    (format!("{}\n{line}", upto("A", n)), line)
}

/// 行 `src` を、見せ方 `view` を頼んで組み立てる（頼みの外なので区切らない）: (描いた形, 説明, 図, 注記)
fn drawn(src: &str, defs: &str, view: u32) -> (Plot, Option<String>, Option<diagram::Diagram>, Vec<String>) {
    let _d = install(Defs::parse(defs, &Params::new()));
    let mut space = Space::standard();
    space.flat_slice = true;
    diagram::set_request(Some(Request { view, frame: FRAME }));
    let plot = compile_with(src, &Params::new(), &space);
    diagram::set_request(None);
    let d = diagram::take_drawn().and_then(|d| d.diagram);
    (plot.unwrap_or_else(|e| panic!("{src}: {e}")), kind_label(), d, notes())
}

/// 画面と同じ入口（2D 表示、表示範囲 ±3）で、見せ方 `view` を頼んで描く
fn run(src: &str, defs: &str, view: Option<u32>) -> MeshResult {
    definitions(defs);
    if let Some(v) = view {
        diagram_style(v, &FRAME);
    }
    plot(src, &[-3.0, 3.0, -3.0, 3.0, -3.0, 3.0], 150, 80, "t", &[0.0, 5.0], "", &[], "", 3, &[0, 1, 2], &[0.0; 3], &[f64::NAN; 6], "", &[], 16, &[0.0; 10], &[0.0; 5], 0.0, 0, false, true, 1, false, 0)
        .unwrap_or_else(|_| panic!("{src} が描けない"))
}

/// 作業の切れ目 `slice_ms` で区切って、知らせが消えるまで同じ頼みを出す: (途中の結果の並び, 最後)
fn until_done(src: &str, defs: &str, view: u32, slice_ms: f64) -> (Vec<MeshResult>, MeshResult) {
    mesh::set_fixed_timing(false);
    timing::forget_all();
    timing::set_work_slice(slice_ms);
    let mut partial = Vec::new();
    let mut last = run(src, defs, Some(view));
    while !last.unfinished().is_empty() {
        assert!(partial.len() < 100_000, "{src}: 終わらない");
        partial.push(last);
        last = run(src, defs, Some(view));
    }
    timing::set_work_slice(timing::DEFAULT_WORK_SLICE_MS);
    (partial, last)
}

/// 頂点の並びのビット（区切りの NaN も比べる）
fn bits(v: &[f32]) -> Vec<u32> {
    v.iter().map(|x| x.to_bits()).collect()
}

/// 区切らずに 1 回で描く
fn at_once(src: &str, defs: &str, view: u32) -> MeshResult {
    timing::forget_all();
    mesh::set_fixed_timing(true);
    let r = run(src, defs, Some(view));
    mesh::set_fixed_timing(false);
    r
}

// ---------------------------------------------------------------------------
// 決めたこと 1: 上限を外す
// ---------------------------------------------------------------------------

/// 整除（1〜200）のハッセ図が描ける（前は 128 個まで）。段は最長の鎖 1 | 2 | 4 | … | 128 の 8 段
#[test]
fn divisibility_hasse_200() {
    let (defs, line) = divides(200);
    let (plot, kind, d, notes) = drawn(line, &defs, HASSE);
    let d = d.expect("200 個のハッセ図");
    assert!(matches!(plot, Plot::Points { line: true, .. }));
    assert_eq!((d.layout, d.nodes.len()), (Layout::Hasse, 200));
    assert_eq!(d.levels.iter().max(), Some(&7));
    // 被覆の辺は b = a·p（p は素数）の組
    let is_prime = |p: usize| p >= 2 && (2..p).all(|q| p % q != 0);
    let want = (1..=200usize).flat_map(|a| (1..=200usize).filter(move |b| b % a == 0 && is_prime(b / a))).count();
    assert_eq!(d.edges.len(), want);
    let kind = kind.unwrap();
    assert!(kind.starts_with(&format!("ハッセ図（点 200 個・被覆の辺 {want} 本・8 段） · 極大元 ")) && kind.ends_with("最小元 1"), "{kind}");
    assert!(notes.is_empty(), "{notes:?}");
}

/// 時間で区切る（画面と同じ入口）: 整除（1〜300）のハッセ図は、作業の切れ目が小さいと途中まで描いて知らせ
/// （交差を減らす並べ替えの途中なら「辺の交差を減らす並べ替えの途中です」）、続けると知らせが消えて、1 回で描いたものとビットまで同じ。
/// 要素を 1 つずつ足す所の区切りは `diagram.rs` の単体のテスト（画面の入口では、前の段（組の所属）の時間だけ進めるので、整除ではまず区切られない）
#[test]
fn hasse_is_sliced_and_resumed() {
    let (defs, line) = divides(300);
    let once = at_once(line, &defs, HASSE);
    assert!(once.unfinished().is_empty());
    assert!(once.kind().starts_with("ハッセ図（点 300 個・"), "{}", once.kind());
    let (partial, last) = until_done(line, &defs, HASSE, 0.05);
    assert!(!partial.is_empty(), "区切られなかった");
    for r in &partial {
        let u = r.unfinished();
        if u == "ハッセ図の並べ替え" {
            assert!(r.kind().starts_with("ハッセ図（点 300 個・") && r.kind().ends_with("（辺の交差を減らす並べ替えの途中です）"), "{}", r.kind());
        } else {
            assert!(u.starts_with("ハッセ図の要素 300 個のうち "), "{u}");
            assert!(r.kind().contains("（要素 300 個のうち "), "{}", r.kind());
        }
    }
    assert!(last.unfinished().is_empty());
    assert_eq!(last.kind(), once.kind());
    assert_eq!(bits(&last.positions()), bits(&once.positions()));
    assert_eq!(last.label_texts(), once.label_texts());
}

/// 半順序でない 30 個の台のハッセ図は、法則を書いて有向グラフで描く（前は 24 個を超えると格子の点）
#[test]
fn not_partial_order_draws_digraph() {
    let line = "R= ⦃(a,b)∣((a,b)∈A×A)∧(a<b)⦄";
    let (plot, kind, d, notes) = drawn(line, &format!("{}\n{line}", upto("A", 30)), HASSE);
    assert!(matches!(plot, Plot::Points { line: true, .. }));
    assert_eq!(d.expect("有向グラフ").layout, Layout::Circle);
    assert!(notes.iter().any(|n| n == "ハッセ図は半順序だけ（反射律 ✗）。有向グラフで描いています"), "{notes:?}");
    assert_eq!(kind.as_deref(), Some("有向グラフ（点 30 個・矢印 435 本。うち輪 0 本）"));
    // 推移律だけが成り立たない大きな台（隣だけの ≤）も
    let line = "R= ⦃(a,b)∣((a,b)∈A×A)∧(b=a∨b=a+1)⦄";
    let (_, _, d, notes) = drawn(line, &format!("{}\n{line}", upto("A", 150)), HASSE);
    assert!(notes.iter().any(|n| n.contains("（推移律 ✗）")), "{notes:?}");
    assert_eq!(d.expect("有向グラフ").nodes.len(), 150);
}

/// 30 個の有向グラフ（前は 24 個まで）と、その推移閉包
#[test]
fn digraph_of_30() {
    let line = "R= ⦃(a,b)∣((a,b)∈A×A)∧(b=a+1)⦄";
    let defs = format!("{}\n{line}", upto("A", 30));
    let (plot, kind, d, notes) = drawn(line, &defs, DIGRAPH);
    let d = d.expect("有向グラフ");
    assert!(matches!(plot, Plot::Points { line: true, .. }));
    assert_eq!((d.layout, d.nodes.len(), d.edges.len()), (Layout::Circle, 30, 29));
    assert_eq!(kind.as_deref(), Some("有向グラフ（点 30 個・矢印 29 本。うち輪 0 本）"));
    assert!(notes.is_empty(), "{notes:?}");
    // 推移閉包: 足される組は i < j − 1 の組（30·29/2 − 29 = 406 本）
    let (_, kind, d, _) = drawn(line, &defs, CLOSURE);
    let d = d.expect("有向グラフ");
    assert_eq!(d.edges.iter().filter(|e| e.style == DASHED).count(), 406);
    assert_eq!(kind.as_deref(), Some("有向グラフ（点 30 個・矢印 29 本。うち輪 0 本）。推移閉包で足した 406 本を破線で"));
    // 閉包の組は、語の集合の Warshall と素朴な 3 重の繰り返しで同じ
    let inside = |i: usize, j: usize| (i * 7 + j * 3) % 11 == 0 || j == (i * i + 1) % 30;
    let n = 30;
    let mut m: Vec<bool> = (0..n * n).map(|k| inside(k / n, k % n)).collect();
    for k in 0..n {
        for i in 0..n {
            for j in 0..n {
                if m[i * n + k] && m[k * n + j] {
                    m[i * n + j] = true;
                }
            }
        }
    }
    let want: Vec<(usize, usize)> = (0..n * n).filter(|&k| m[k] && !inside(k / n, k % n)).map(|k| (k / n, k % n)).collect();
    assert_eq!(diagram::closure_extra(n, &inside), want);
}

/// 矢印図の 1 列も 128 個を超えてよい（前は注記して格子の点）
#[test]
fn arrows_beyond_128() {
    let list = (1..=129).map(|k| k.to_string()).collect::<Vec<_>>().join(",");
    let defs = format!("A=⦃{list}⦄\nR= ⦃(a,b)∣((a,b)∈A×A)∧(b=a)⦄");
    let (plot, kind, d, notes) = drawn("R^(-1)", &defs, diagram::ARROWS);
    assert!(matches!(plot, Plot::Points { line: true, .. }));
    let d = d.expect("矢印図");
    assert_eq!((d.layout, d.nodes.len(), d.edges.len()), (Layout::Columns, 258, 129));
    assert!(kind.unwrap().starts_with("矢印図（右の 129 個から左の 129 個へ・矢印 129 本）"));
    assert!(notes.is_empty(), "{notes:?}");
}

// ---------------------------------------------------------------------------
// 決めたこと 6: 画面からの判定は 200 ms
// ---------------------------------------------------------------------------

#[test]
fn screen_budget_is_200ms() {
    assert_eq!((BUDGET_MS, SCREEN_BUDGET_MS), (50.0, 200.0));
    // 画面からの判定（show）は、50 ms の判定より調べた点が少なくならない
    let defs = "x∼y⇔x-y∈ℤ";
    let params = Params::new();
    let _d = install(Defs::parse(defs, &params));
    let r = graph_core::relation::of("∼").unwrap();
    let view = [-5.0, 5.0, -5.0, 5.0];
    let quick = judge::judge(&r, &params, view);
    let s = show(Some("∼"), Some(Spec { mode: 2, witness: -1, view }), defs, &params, true);
    assert!(s.info[3] >= quick.samples as f64, "{} < {}", s.info[3], quick.samples);
}

/// 時間: 画面からの判定は 50 ms を超えて 200 ms まで使い、200 ms で止まる（重い条件の関係。`--features timing`）。
/// BF20: 前は項 2000 の和で、標本の判定が 50 ms でも行の表（97 × 97）が終わらず点 0 のまま、式の形の確かめ（区切らない）に 400 ms かかって
/// 画面の判定が 614 ms だった。式の形の確かめを時間の半分までに区切り（`exact::with_deadline`）、推移律の中間の点ごとに時間を見る
#[test]
#[cfg_attr(not(feature = "timing"), ignore = "時間だけを測る（--features timing）")]
fn screen_judge_uses_200ms() {
    let view = [-5.0, 5.0, -5.0, 5.0];
    let params = Params::new();
    let run = |terms: usize| {
        let defs = format!("x∼y⇔@sum(k,1,{terms}) ((sin(k x)-sin(k y))^(2))<=1");
        let _d = install(Defs::parse(&defs, &params));
        let r = graph_core::relation::of("∼").unwrap();
        let t0 = timing::now_ms();
        let quick = judge::judge(&r, &params, view);
        let quick_ms = timing::now_ms() - t0;
        let s = show(Some("∼"), Some(Spec { mode: 2, witness: -1, view }), &defs, &params, true);
        let ms = s.info[91];
        eprintln!("項 {terms}: 50 ms: {} / {} 点・{quick_ms:.0} ms、画面: {} 点・{ms:.0} ms", quick.samples, quick.planned, s.info[3]);
        (quick, quick_ms, s.info[3], ms)
    };
    // 項 200（手元の release で 50 ms は 0 / 105 点、画面は 42 点・203 ms）: 50 ms では途中まで、画面はそれより多くの点を 200 ms ほどで
    let (quick, quick_ms, samples, ms) = run(200);
    assert!(quick.partial(), "50 ms で終わった（重さが足りない）");
    assert!(samples > quick.samples as f64 && ms > 150.0 && ms < 400.0, "{samples} 点・{ms} ms");
    assert!(quick_ms < 100.0, "{quick_ms} ms");
    // 項 2000（前は 614 ms、今は 219 ms）: 1 回の標本も式の形も重いが、上限で止まる
    let (_, quick_ms, _, ms) = run(2000);
    assert!(ms < 400.0 && quick_ms < 100.0, "{ms} ms・{quick_ms} ms");
}

// ---------------------------------------------------------------------------
// 決めたこと 8: 写像どうしの合成
// ---------------------------------------------------------------------------

/// サンプル「関係の合成 Q∘P」: 式で解ける写像どうしの合成は、代入した関数 y = 2(x + 1) の行（前の説明は「像集合（近似）」）
#[test]
fn map_composition_is_substituted_function() {
    let defs = "P= ⦃(x,y)∣y=x+1⦄\nQ= ⦃(x,y)∣y=2x⦄";
    let r = run("Q∘P", defs, None);
    assert_eq!(r.kind(), "写像の合成 Q ∘ P（P を Q に代入した関数 y = 2(x + 1)）");
    let pts: Vec<(f64, f64)> = r.positions().chunks_exact(3).filter(|c| c.iter().all(|v| v.is_finite())).map(|c| (c[0] as f64, c[1] as f64)).collect();
    assert!(pts.len() > 100 && pts.iter().all(|(x, y)| (y - 2.0 * x - 2.0).abs() < 1e-5), "{}", pts.len());
    let r = run("P∘Q", defs, None);
    assert_eq!(r.kind(), "写像の合成 P ∘ Q（Q を P に代入した関数 y = 2x + 1）");
    // 定義の行は今までどおり「T の定義」で、同じ絵
    let r = run("T=Q∘P", &format!("{defs}\nT=Q∘P"), None);
    assert_eq!(r.kind(), "T の定義");
    // 写像でない関係の合成は、今までどおり像集合（近似）
    let r = run("R∘R", "R= ⦃(x,y)∣x^(2)+y^(2)<=1⦄", None);
    assert!(!r.kind().starts_with("写像の合成"), "{}", r.kind());
    // 書けない式（場合分けの写像）は y = Q(P(x))
    let r = run("Q∘P", "P= ⦃(x,y)∣((x,y)∈[0,∞]×ℝ)∧(y=sqrt(x))⦄\nQ= ⦃(x,y)∣y=sin(x)⦄", None);
    assert!(r.kind().starts_with("写像の合成 Q ∘ P（P を Q に代入した関数 y = "), "{}", r.kind());
}
