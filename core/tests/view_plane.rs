//! 平面の点の図形（文書 25 の FV12。凸包・三角形分割・いちばん近い点の領分）のテスト。中身は `core/src/views/data/plane.rs`、
//! 計算の芯のテストは `core/fieldnum/src/plane.rs`。流すのは
//! `cd core && cargo nextest run --cargo-profile fasttest -E 'binary(view_plane)' < /dev/null`
//!
//! 正解は手で計算したもの
#[path = "common/view.rs"]
mod view;

use graph_core::equation::Plot;
use graph_core::scene::{Layer, Role, Scene, Write, P3};
use view::{points, Sheet};

/// 底辺 4・高さ 3 の直角三角形の角と、中の点 (1, 1)
const P: &str = "P=[(0,0),(4,0),(0,3),(1,1)]";

/// 点の並びの定義の行
fn list(p: impl IntoIterator<Item = (f64, f64)>) -> String {
    format!("P=[{}]", p.into_iter().map(|(x, y)| format!("({x:?},{y:?})")).collect::<Vec<_>>().join(","))
}

/// 0〜1 の、でたらめに見える並び（どの機械でも同じ）
fn scattered(n: usize) -> Vec<(f64, f64)> {
    let mut s = 12345u64;
    let mut next = || {
        s = s.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        ((s >> 33) as f64) / (1u64 << 31) as f64
    };
    (0..n).map(|_| (next(), next())).collect()
}

/// 点を P に入れて、命令 1 つを描いた絵
fn drawn(name: &str, p: &[(f64, f64)]) -> Scene {
    Sheet::new(&[&list(p.iter().copied()), &format!("{{{name}}} (P)")]).scene(1)
}

/// 名前の付いた線の層
fn line<'a>(s: &'a Scene, name: &str) -> &'a Layer {
    s.lines.iter().find(|l| l.name == name).unwrap_or_else(|| panic!("線 {name} が無い: {:?}", s.lines.iter().map(|l| &l.name).collect::<Vec<_>>()))
}

/// 線分（NaN で切れた 2 点ずつ）
fn segments(l: &Layer) -> Vec<[P3; 2]> {
    points(l).chunks(3).map(|c| [c[0], c[1]]).collect()
}

fn far(a: P3, b: (f64, f64)) -> f64 {
    (a[0] - b.0).hypot(a[1] - b.1)
}

fn about(got: f64, want: f64) {
    assert!((got - want).abs() <= 1e-9 * want.abs().max(1.0), "{got} {want}");
}

fn has(s: &Scene, text: &str) {
    assert!(s.notes.iter().any(|n| n.contains(text)) || s.kind.contains(text), "{text} が無い: {} {:?}", s.kind, s.notes);
}

/// 1 行を y = 0x + 式 にして読んだ値
fn number(rows: &[&str], text: &str) -> f64 {
    let row = format!("y=0x+{text}");
    let rows: Vec<&str> = rows.iter().copied().chain([row.as_str()]).collect();
    Sheet::new(&rows).graph(rows.len() - 1, &[1.0])[0]
}

// ---------------------------------------------------------------------------
// 凸包
// ---------------------------------------------------------------------------

#[test]
fn hull_of_a_named_list() {
    let s = drawn("hull", &[(0.0, 0.0), (4.0, 0.0), (0.0, 3.0), (1.0, 1.0)]);
    assert_eq!(s.feature, "data");
    has(&s, "頂点 3 個");
    has(&s, "点 4 個のうち 3 個が頂点。面積 6、周の長さ 12");
    assert_eq!(points(line(&s, "凸包")), [[0.0, 0.0, 0.0], [4.0, 0.0, 0.0], [0.0, 3.0, 0.0], [0.0, 0.0, 0.0]]);
    assert_eq!(s.fills[0].len(), 3);
    // 使った点と、頂点
    assert_eq!((s.points[0].len(), s.points[1].len()), (4, 3));
}

#[test]
fn lists_can_be_written_in_the_row() {
    // 画面から届くいろいろな書き方
    for row in ["{hull} ([(0,0),(4,0),(0,3),(1,1)])", "{hull} (((0,0),(4,0),(0,3),(1,1)))", "{hull} ((0,0),(4,0),(0,3),(1,1))", "@hull([(0,0),(4,0),(0,3),(1,1)])", "{hull} ( ⦃(0,0),(4,0),(0,3),(1,1)⦄ )"] {
        has(&Sheet::new(&[row]).scene(0), "面積 6、");
    }
    // 名前の付いた有限集合（波括弧の並び・新しい行の形・条件で書いた集合）
    for set in ["P=⦃(0,0),(4,0),(0,3),(1,1)⦄", "P=(⦃(0,0),(4,0),(0,3),(1,1)⦄)", "P=⦃p∣p∈(⦃(0,0),(4,0),(0,3),(1,1)⦄)⦄"] {
        has(&Sheet::new(&[set, "{hull} (P)"]).scene(1), "面積 6、");
    }
    // (k, k²)、k = 0〜3: 頂点の外積の和は 2 + 6 で、面積 4
    has(&Sheet::new(&["P= ⦃(k,k^(2))∣k∈⦃0,1,2,3⦄⦄", "{hull} (P)"]).scene(1), "面積 4、");
    has(&Sheet::new(&["{hull} ( ⦃(k,k^(2))∣k∈⦃0,1,2,3⦄⦄ )"]).scene(0), "面積 4、");
    // 終わりがスライダーの番号・2 つの番号・整数でない番号
    has(&Sheet::new(&["P= ⦃(k,k^(2))∣(k∈ℤ)∧(0<=k<=n)⦄", "{hull} (P)"]).param("n", 3.0).scene(1), "面積 4、");
    has(&Sheet::new(&["P= ⦃(j,k)∣j∈⦃0,0.5⦄,k∈⦃0,1,2⦄⦄", "{hull} (P)"]).scene(1), "点 6 個のうち 4 個が頂点。面積 1、");
    // 有限個でない集合は、そう言う
    for set in ["P= ⦃(k,k^(2))∣0<=k<=3⦄", "P= ⦃(x,y)∣x^(2)+y^(2)<=1⦄", "P= ⦃(k,k^(2))∣k∈ℤ⦄"] {
        assert!(Sheet::new(&[set, "{hull} (P)"]).error(1).contains("点を並べられません"), "{set}");
    }
}

#[test]
fn points_in_the_row_can_be_grabbed() {
    let s = Sheet::new(&["{hull} ([(0,0),(a,0),(0,3)])"]).param("a", 4.0).scene(0);
    has(&s, "面積 6、");
    assert_eq!(s.handles.len(), 3);
    assert_eq!(s.handles[1].write[0], Write::Param("a".into()));
    assert_eq!(s.handles[2].at, [0.0, 3.0, 0.0]);
    // 並びの角括弧の無い書き方でも、書き戻す数の番号は同じ
    let plain = Sheet::new(&["{delaunay} ((0,0),(4,0),(0,3))"]).scene(0);
    let listed = Sheet::new(&["{delaunay} ([(0,0),(4,0),(0,3)])"]).scene(0);
    let writes = |s: &Scene| s.handles.iter().map(|h| h.write.clone()).collect::<Vec<_>>();
    assert_eq!(writes(&plain), writes(&listed));
    assert_eq!(plain.handles[2].write[1], Write::Number(5));
}

#[test]
fn a_slider_moves_the_picture() {
    let sheet = |a: f64| Sheet::new(&["P=[(0,0),(a,0),(0,3)]", "{hull} (P)", "{voronoi} (P)"]).param("a", a);
    has(&sheet(4.0).scene(1), "面積 6、");
    has(&sheet(2.0).scene(1), "面積 3、");
    for k in [1, 2] {
        let l = sheet(4.0).read(k).unwrap();
        assert!(l.used_params.contains(&"a".to_string()) && l.used.contains(&"P".to_string()), "{:?} {:?}", l.used_params, l.used);
    }
}

#[test]
fn flat_and_empty_sets_say_what_they_are() {
    for name in ["hull", "delaunay", "voronoi"] {
        has(&Sheet::new(&["P=[]", &format!("{{{name}}} (P)")]).scene(1), "点が 1 つも無い");
        has(&drawn(name, &[(1.0, 2.0)]), "点 1 個。");
    }
    let row: Vec<(f64, f64)> = (0..5).map(|k| (k as f64, k as f64)).collect();
    let s = drawn("hull", &row);
    has(&s, "線分（長さ 5.65685、面積 0）");
    let s = drawn("delaunay", &row);
    has(&s, "三角形は無く、隣どうしを結びます");
    assert_eq!(segments(line(&s, "辺")).len(), 4);
    let s = drawn("voronoi", &row);
    has(&s, "境目は平行な直線");
    assert_eq!(segments(line(&s, "境目")).len(), 4);
    // 十進で書いた一直線（0.3・3 = 0.9 は倍精度では等しくない）
    has(&drawn("hull", &[(0.1, 0.3), (0.2, 0.6), (0.3, 0.9)]), "一直線に並ぶ");
    // 重なった点
    has(&drawn("hull", &[(1.0, 2.0), (1.0, 2.0)]), "どれも同じ点");
    has(&drawn("delaunay", &[(0.0, 0.0), (1.0, 0.0), (0.0, 1.0), (1.0, 0.0)]), "点 3 個（重なった 1 個は除く）");
}

#[test]
fn wrong_arguments_say_why() {
    let error = |rows: &[&str]| Sheet::new(rows).error(rows.len() - 1);
    assert!(error(&["{hull} (Q)"]).contains("点の並び Q がありません"));
    assert!(error(&["{hull} ()"]).contains("hull(P) の形で"));
    assert!(error(&["P=[(0,0,0),(1,0,0)]", "{voronoi} (P)"]).contains("2 成分にしてください（P は 3 成分です）"));
    assert!(error(&["{delaunay} ([1,2,3])"]).contains("数でなく点を"));
    assert!(error(&["L=[1,2,3]", "{delaunay} (L)"]).contains("数でなく点を"));
    assert!(error(&["{hull} ([(0,b),(1,0)])"]).contains("'b'"));
}

#[test]
fn random_pairs_are_sampled() {
    let rows = ["X∼U(0,1)", "Y∼U(0,1)", "Z=(X,Y)", "{hull} ((X,Y))", "{delaunay} (Z)", "{voronoi} ((X,2Y))", "{hull} (X,Y)"];
    let s = Sheet::new(&rows).set("n", 200).scene(3);
    has(&s, "標本の点 200 個のうち");
    assert!(points(&s.points[0]).iter().all(|p| (0.0..1.0).contains(&p[0]) && (0.0..1.0).contains(&p[1])));
    let t = Sheet::new(&rows).set("n", 200).scene(4);
    assert_eq!(points(&s.points[0]), points(&t.points[0]));
    has(&Sheet::new(&rows).set("n", 200).scene(5), "標本の点 200 個。");
    // 括弧を省いた組
    assert_eq!(points(&s.points[0]), points(&Sheet::new(&rows).set("n", 200).scene(6).points[0]));
    // 種を替えると、違う点
    let other = Sheet::new(&rows).set("n", 200).set("@X seed", 2).scene(3);
    assert_ne!(points(&s.points[0]), points(&other.points[0]));
}

// ---------------------------------------------------------------------------
// 三角形分割
// ---------------------------------------------------------------------------

#[test]
fn delaunay_of_a_kite() {
    // 横に長いひし形: 短いほうの対角線で切る
    let s = drawn("delaunay", &[(-2.0, 0.0), (0.0, -1.0), (2.0, 0.0), (0.0, 1.0)]);
    has(&s, "点 4 個、辺 5 本、三角形 2 個（外の縁の上の点は 4 個）");
    let short = segments(line(&s, "辺")).iter().any(|[a, b]| a[0] == 0.0 && b[0] == 0.0);
    assert!(short);
    // 縦に長くすると、切り方が入れ替わる
    let s = drawn("delaunay", &[(-2.0, 0.0), (0.0, -3.0), (2.0, 0.0), (0.0, 3.0)]);
    assert!(segments(line(&s, "辺")).iter().any(|[a, b]| a[1] == 0.0 && b[1] == 0.0));
    // 正方形は、どちらでもよい
    has(&drawn("delaunay", &[(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)]), "ほかの切り方もあります");
}

#[test]
fn random_points_follow_euler_and_the_empty_circle() {
    let p = scattered(300);
    let s = drawn("delaunay", &p);
    // 外の縁の上の点（乱数なので、凸包の頂点と同じ）
    let h = points(line(&drawn("hull", &p), "凸包")).len() - 1;
    let t = s.fills[0].len() / 3;
    assert_eq!(t, 2 * p.len() - 2 - h);
    assert_eq!(segments(line(&s, "辺")).len(), 3 * p.len() - 3 - h);
    let q = points(&s.fills[0]);
    for v in q.chunks(3) {
        // 外接円の中心: 2 本の垂直二等分線の交点
        let (a, b, c) = (v[0], v[1], v[2]);
        let d = 2.0 * ((b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0]));
        let (u, w) = ((b[0] - a[0]).powi(2) + (b[1] - a[1]).powi(2), (c[0] - a[0]).powi(2) + (c[1] - a[1]).powi(2));
        let o = (a[0] + ((c[1] - a[1]) * u - (b[1] - a[1]) * w) / d, a[1] + ((b[0] - a[0]) * w - (c[0] - a[0]) * u) / d);
        let r = far(a, o);
        assert!(p.iter().all(|q| (q.0 - o.0).hypot(q.1 - o.1) >= r * (1.0 - 1e-9)));
    }
}

#[test]
fn circles_and_the_spanning_tree() {
    let rows = [P, "{delaunay} (P)"];
    let plain = Sheet::new(&rows).scene(1);
    has(&plain, "三角形 3 個");
    has(&plain, "たたくと、その外接円");
    assert_eq!((plain.fills[0].pick.as_str(), plain.fills[0].pieces.as_slice(), plain.fills[0].tags.len()), ("triangle", &[0u32, 3, 6][..], 3));
    let s = Sheet::new(&rows).set("circles", true).set("tree", true).scene(1);
    assert_eq!(points(line(&s, "外接円")).iter().filter(|p| p[0].is_nan()).count(), 3);
    // (1,1) から (0,0) へ √2、(0,3) へ √5、(4,0) へ √10
    assert_eq!(segments(line(&s, "最小全域木")).len(), 3);
    has(&s, "長さ 6.81256");
    // たたいた三角形の外接円: 3 つの角を通る
    for k in 0..3 {
        let s = Sheet::new(&rows).set("triangle", k).scene(1);
        let arc = points(line(&s, "たたいた三角形の外接円"));
        let own = points(s.fills.iter().find(|f| f.role == Role::Result).unwrap());
        for v in own {
            let near = arc.iter().filter(|p| !p[0].is_nan()).map(|p| far(*p, (v[0], v[1]))).fold(f64::INFINITY, f64::min);
            assert!(near < 0.3, "{near}");
        }
    }
    // もう無い番号は、何もしない
    has(&Sheet::new(&rows).set("triangle", 99).scene(1), "たたくと");
}

// ---------------------------------------------------------------------------
// いちばん近い点の領分
// ---------------------------------------------------------------------------

#[test]
fn borders_are_equally_far_from_two_points() {
    let p: Vec<(f64, f64)> = scattered(200).iter().map(|p| (p.0 * 16.0 - 8.0, p.1 * 16.0 - 8.0)).collect();
    let s = drawn("voronoi", &p);
    let borders = segments(line(&s, "境目"));
    assert!(borders.len() > 400);
    for [a, b] in borders {
        let m = [(a[0] + b[0]) / 2.0, (a[1] + b[1]) / 2.0, 0.0];
        let mut d: Vec<f64> = p.iter().map(|q| far(m, *q)).collect();
        d.sort_by(f64::total_cmp);
        assert!((d[0] - d[1]).abs() < 1e-9, "{} {}", d[0], d[1]);
    }
    // 領分は、枠（表示範囲の 2 倍）をちょうど埋める
    let area: f64 = points(&s.fills[0]).chunks(3).map(|t| ((t[1][0] - t[0][0]) * (t[2][1] - t[0][1]) - (t[1][1] - t[0][1]) * (t[2][0] - t[0][0])) / 2.0).sum();
    about(area, 1600.0);
}

#[test]
fn voronoi_of_a_cross() {
    // 真ん中の点の領分は、1 辺 2 の正方形
    let s = drawn("voronoi", &[(0.0, 0.0), (2.0, 0.0), (0.0, 2.0), (-2.0, 0.0), (0.0, -2.0)]);
    has(&s, "囲まれた領分 1 個、限りなく広がる領分 4 個");
    assert_eq!(s.fills[0].tags[0], "(0, 0) の領分: 面積 4");
    assert_eq!(s.fills[0].tags[1], "(2, 0) の領分: 限りなく広がる");
    // 正方形の 4 辺と、角から斜めに延びる 4 本
    assert_eq!(segments(line(&s, "境目")).len(), 8);
    // 隣の領分は違う色（真ん中の点は、ほかの 4 つの全部と隣り合う）
    let color = |k: usize| s.fills[0].values[s.fills[0].pieces[k] as usize];
    assert!((1..5).all(|k| color(k) != color(0)));
    let many = drawn("voronoi", &(0..81).map(|k| ((k % 9) as f64 - 4.0, (k / 9) as f64 - 4.0)).collect::<Vec<_>>());
    let color = |k: usize| many.fills[0].values[many.fills[0].pieces[k] as usize];
    assert!((0..81).all(|k| (k % 9 == 8 || color(k) != color(k + 1)) && (k >= 72 || color(k) != color(k + 9))));
    // 色なし
    let p = "P=[(0,0),(2,0),(0,2),(-2,0),(0,-2)]";
    let plain = Sheet::new(&[p, "{voronoi} (P)"]).set("colors", false).scene(1);
    assert!(plain.fills[0].values.is_empty() && plain.fills[0].role == Role::Faint && plain.fills[0].tags == s.fills[0].tags);
    // 見えている範囲の外まで広がる領分の面積も、枠で切る前の大きさ
    let mut far_away = Sheet::new(&[p, "{voronoi} (P)"]);
    far_away.view = [0.9, 1.1, 0.9, 1.1, -1.0, 1.0];
    assert_eq!(far_away.scene(1).fills[0].tags[0], "(0, 0) の領分: 面積 4");
}

#[test]
fn a_cut_calculation_goes_on() {
    use graph_core::timing;
    // 1 回の頼みの時間をごく短くしても、頼みを続ければ、区切らない図と同じになる（どこで区切られるかは機械の速さ次第なので見ない。
    // 途中の状態が正しい三角形分割であることは core/fieldnum/src/plane.rs のテスト）
    let sheet = Sheet::new(&["X∼U(0,1)", "Y∼U(0,1)", "{delaunay} ((X,Y))"]).set("n", 20_000);
    timing::set_work_slice(0.01);
    let mut cuts = Vec::new();
    let last = loop {
        let _slice = timing::begin_slice();
        let s = sheet.scene(2);
        let told = timing::take_unfinished();
        if told.is_empty() {
            break s;
        }
        cuts.push(told);
        assert!(cuts.len() < 100_000, "進まない: {}", cuts[cuts.len() - 1]);
    };
    timing::set_work_slice(timing::DEFAULT_WORK_SLICE_MS);
    timing::forget_all();
    let whole = sheet.scene(2);
    assert_eq!((last.kind, last.notes, last.lines[0].len()), (whole.kind, whole.notes, whole.lines[0].len()));
}

#[test]
fn a_long_list_is_finished() {
    let side = 60;
    let p: Vec<(f64, f64)> = (0..side * side).map(|k| ((k % side) as f64 / 10.0, (k / side) as f64 / 10.0)).collect();
    let s = drawn("delaunay", &p);
    has(&s, "点 3,600 個、辺 10,561 本、三角形 6,962 個（外の縁の上の点は 236 個）");
    has(&drawn("voronoi", &p), "囲まれた領分 3,364 個、限りなく広がる領分 236 個");
}

// ---------------------------------------------------------------------------
// 集合としての凸包
// ---------------------------------------------------------------------------

#[test]
fn the_hull_is_a_set() {
    // 面積・長さ
    about(number(&[P], "{area} ( {hull} (P))"), 6.0);
    about(number(&[P], "2{area} ( {hull} (P))+1"), 13.0);
    about(number(&[P], "{length} (∂ {hull} (P))"), 12.0);
    about(number(&[P], "abs( {hull} (P))"), 6.0);
    about(number(&[P], "mu ( {hull} (P))"), 6.0);
    about(number(&[], "{area} ( {hull} ([(0,0),(4,0),(0,3)]))"), 6.0);
    about(number(&[P, "A= {hull} (P)"], "{area} (A)"), 6.0);
    // 一直線なら 0
    about(number(&["P=[(0,0),(1,1),(3,3)]"], "{area} ( {hull} (P))"), 0.0);
    // ほかの集合との共通部分: x ≥ 2 の所は、底辺 2・高さ 1.5 の三角形
    let cut = number(&[P], "{area} ( {hull} (P)∩ ⦃(x,y)∣x>=2⦄ )");
    assert!((cut - 1.5).abs() < 1e-3, "{cut}");
}

#[test]
fn points_in_the_hull() {
    let answer = |rows: &[&str], a: f64| {
        let s = rows.iter().any(|r| r.contains("(a,")).then(|| Sheet::new(rows).param("a", a)).unwrap_or_else(|| Sheet::new(rows));
        s.kind(rows.len() - 1)
    };
    let truth = |k: &str| k.contains("成り立つ") && !k.contains("成り立たない");
    assert!(truth(&answer(&[P, "(1,1)∈ {hull} (P)"], 0.0)), "{}", answer(&[P, "(1,1)∈ {hull} (P)"], 0.0));
    let out = answer(&[P, "(3,3)∈ {hull} (P)"], 0.0);
    assert!(!truth(&out), "{out}");
    // 斜めの辺の上: 3·2 + 4·1.5 = 12
    assert!(truth(&answer(&[P, "(2,1.5)∈ {hull} (P)"], 0.0)));
    assert!(!truth(&answer(&[P, "(2,1.500001)∈ {hull} (P)"], 0.0)));
    // 名前を付けた集合・新しく打った行の形
    for a in ["A= {hull} (P)", "A= ⦃(x,y)∣(x,y)∈ {hull} (P)⦄", "A=⦃(x,y)∣(x,y)∈( {hull} (P))⦄"] {
        assert!(truth(&answer(&[P, a, "(1,1)∈A"], 0.0)), "{a}");
        assert!(!truth(&answer(&[P, a, "(3,3)∈A"], 0.0)), "{a}");
    }
    assert!(truth(&answer(&[P, "(a,1)∈ {hull} (P)"], 2.0)));
    assert!(!truth(&answer(&[P, "(a,1)∈ {hull} (P)"], 3.0)));
}

#[test]
fn a_named_hull_is_drawn_as_a_hull() {
    let s = Sheet::new(&[P, "A= {hull} (P)", "A∩ ⦃(x,y)∣x>=2⦄"]);
    let own = s.scene(1);
    assert!(s.kind(1).starts_with("A の定義") && own.kind.contains("頂点 3 個"), "{}", own.kind);
    assert_eq!(s.read(1).unwrap().def.as_deref(), Some("A"));
    assert!(s.read(1).unwrap().used.contains(&"P".to_string()));
    // 点が動けば、使う行も計算し直す
    let l = s.read(2).unwrap();
    assert!(l.used.contains(&"P".to_string()) && l.used.contains(&"A".to_string()), "{:?}", l.used);
}

/// 頂点が 10 個を超える凸包（原点が中心の円に近い形）
fn round(name: &str, n: usize, at: f64) -> String {
    let p: Vec<String> = (0..n).map(|k| (k as f64 * std::f64::consts::TAU / n as f64).sin_cos()).map(|(s, c)| format!("({:.3},{:.3})", at + 3.0 * c, 3.0 * s)).collect();
    format!("{name}=[{}]", p.join(","))
}

#[test]
fn hulls_with_many_corners_are_sets_too() {
    let (p, q) = (round("P", 24, 0.0), round("Q", 30, 3.0));
    let kind = |row: &str| Sheet::new(&[&p, &q, row]).kind(2);
    for row in ["{hull} (P)∩ {hull} (Q)", "{hull} (P)∪ {hull} (Q)", "A= {hull} (P)∖ {hull} (Q)", "∂ {hull} (P)", "{hull} (P)∩ ⦃(x,y)∣x>0,y>0,x+y<2⦄"] {
        assert!(!kind(row).is_empty());
    }
    assert!(kind("(0,0)∈ {hull} (P)").contains("成り立つ"));
    assert!(!kind("(-1,0)∈ {hull} (Q)").contains("成り立つ"));
    // 頂点そのもの
    assert!(kind("(3,0)∈ {hull} (P)").contains("成り立つ"));
    // 半径 3 の円 2 つ（中心の間 3）の重なりは 2・9·arccos(1/2) − (3/2)√27 = 11.055。多角形なので少し小さい
    let both = number(&[&p, &q], "{area} ( {hull} (P)∩ {hull} (Q))");
    assert!((10.6..11.06).contains(&both), "{both}");
}

#[test]
fn hulls_can_be_compared() {
    let rows = [P, "Q=[(0,0),(2,0),(0,1.5),(2,1.5)]", "S=(⦃(0,0),(4,0),(1,1)⦄)"];
    let kind = |row: &str| Sheet::new(&[rows[0], rows[1], rows[2], row]).kind(3);
    // Q の角 (2, 1.5) は、P の斜めの辺の上
    assert!(kind("{hull} (Q)⊆ {hull} (P)").contains("成り立つ"), "{}", kind("{hull} (Q)⊆ {hull} (P)"));
    let no = kind("{hull} (P)⊆ {hull} (Q)");
    assert!(no.contains("成り立たない") || no.contains("(4, 0)"), "{no}");
    assert!(kind("S⊆ {hull} (P)").contains("成り立つ"));
}

#[test]
fn unreadable_points_are_explained() {
    for row in ["{area} ( {hull} (Z))", "(1,1)∈ {hull} (Z)"] {
        let e = Sheet::new(&[P, row]).error(1);
        assert!(e.contains("点の並び Z がありません"), "{e}");
    }
}

// ---------------------------------------------------------------------------
// 今までの読み方が変わらないこと
// ---------------------------------------------------------------------------

#[test]
fn own_functions_win() {
    // 利用者が自分で決めた hull(x)
    let s = Sheet::new(&["{hull} (x)=2x", "y= {hull} (x)+1"]);
    assert_eq!(s.graph(1, &[1.0, 2.0]), [3.0, 5.0]);
    assert_eq!(number(&["{hull} (x)=2x"], "{hull} (3)"), 6.0);
}

#[test]
fn other_rows_stay_the_same() {
    // 点の並びの行・当てはめ・区間の集合
    assert!(matches!(Sheet::new(&[P, "P"]).read(1).unwrap().plot, ref p if !matches!(p, Plot::Scene(_))));
    about(number(&["A=[0,1]∪[2,4]"], "{length} (A)"), 3.0);
    about(number(&[], "{area} ( ⦃(x,y)∣x^(2)+y^(2)<=1⦄ )"), std::f64::consts::PI);
    let e = Sheet::new(&["{length} ( ⦃(x,y)∣x^(2)+y^(2)<=1⦄ )"]).error(0);
    assert!(e.contains("数直線"), "{e}");
}
