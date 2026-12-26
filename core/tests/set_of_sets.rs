//! 集合の集合・行列の集合・成分 4 つの集合（文書 26 の SN21・SN20）。答えは手計算。
//!
//! 文は、保存した行（`latexToText`）と新しく打った行（`latexToSetText`。定義は `A=(⦃0,1⦄)`）の両方の形で試す

#[path = "common/sets.rs"]
mod sets;

use graph_core::equation::{Plot, Space};
use graph_core::eval::Params;
use graph_core::expand::{install, Defs};
use graph_core::scene::{Role, Scene};
use graph_core::views::Look;
use sets::Sets;

/// 行 1 つを読む（ほかの行・スライダー・次元・⚙ の値つき）
fn look(defs: &[&str], params: &[(&str, f64)], dims: usize, settings: &str, half: f64, row: &str) -> Result<Look, String> {
    let params: Params = params.iter().map(|(n, v)| (n.to_string(), num_complex::Complex64::new(*v, 0.0))).collect();
    let flat = dims == 2;
    graph_core::mesh::set_fixed_timing(true);
    graph_core::equation::set_flat_view(flat);
    let _defs = install(Defs::parse(&defs.join("\n"), &params));
    let dims = dims.max(3);
    let space = Space::basic(dims, [0, 1, 2], vec![0.0; dims]);
    graph_core::views::look(row, &params, &space, [-half, half, -half, half, -half, half], flat, settings)
}

fn scene_of(look: Look) -> Scene {
    match look.plot {
        Plot::Scene(s) => *s,
        _ => panic!("機能の絵のはず: {}", look.kind),
    }
}

/// 2D の図
#[track_caller]
fn scene(defs: &[&str], row: &str) -> Scene {
    scene_of(look(defs, &[], 2, "", 7.5, row).unwrap_or_else(|e| panic!("{row}: {e}")))
}

#[track_caller]
fn kind(defs: &[&str], row: &str) -> String {
    look(defs, &[], 2, "", 7.5, row).unwrap_or_else(|e| panic!("{row}: {e}")).kind
}

fn error(defs: &[&str], row: &str) -> String {
    look(defs, &[], 2, "", 7.5, row).map(|l| l.kind).expect_err(row)
}

/// 札（要素の名前）。下の段から
fn labels(s: &Scene) -> Vec<String> {
    s.labels.iter().map(|l| l.text.clone()).collect()
}

/// 線の本数
fn edges(s: &Scene) -> usize {
    s.lines.iter().flat_map(|l| l.points.chunks_exact(3)).filter(|p| p[0].is_nan()).count()
}

#[track_caller]
fn holds(defs: &[&str], rows: &[(&str, bool)]) {
    for (row, want) in rows {
        let k = kind(defs, row);
        assert_eq!(k.starts_with("成り立つ（真）"), *want, "{row}: {k}");
        assert_eq!(k.starts_with("成り立たない（偽）"), !*want, "{row}: {k}");
    }
}

const NEW: [&str; 4] = ["A=(⦃0,1⦄)", "B=(⦃1,2⦄)", "E=(⦃1,2,3⦄)", "U=⦃x∣x∈([0,2])⦄"];
const OLD: [&str; 4] = ["A=⦃0,1⦄", "B=⦃1,2⦄", "E=⦃1,2,3⦄", "U=⦃x∣0<=x<=2⦄"];

// ---------------------------------------------------------------------------
// 冪集合と、集合を並べた集合
// ---------------------------------------------------------------------------

#[test]
fn power_set_lists_the_subsets() {
    for defs in [NEW, OLD] {
        for row in ["{cal_P}(⦃0,1⦄)", " {cal_P} (A)", "{scr_P}(A)", "{wp}(A)", "Q={cal_P}(A)"] {
            let s = scene(&defs, row);
            assert_eq!(s.kind, "冪集合（2² = 4 個: ∅, {0}, {1}, {0, 1}）", "{row}");
            assert_eq!(labels(&s), ["∅", "{0}", "{1}", "{0, 1}"]);
            // ひし形: 辺は 2·2¹ = 4 本
            assert_eq!(edges(&s), 4, "{row}");
        }
    }
    // 3 個なら 8 個の部分集合と、立方体の 12 本の辺
    let s = scene(&NEW, "{cal_P}(E)");
    assert_eq!((s.points[0].len(), edges(&s)), (8, 12));
    // 空集合の冪集合は {∅}、その冪集合は {∅, {∅}}
    assert_eq!(scene(&[], "{cal_P}(∅)").kind, "冪集合（2⁰ = 1 個: ∅）");
    assert_eq!(scene(&[], "{cal_P}({cal_P}(∅))").kind, "冪集合（2¹ = 2 個: ∅, {∅}）");
    assert_eq!(kind(&[], "abs({cal_P}({cal_P}({cal_P}(∅))))=4"), "成り立つ（真）");
}

#[test]
fn sets_in_braces_are_elements() {
    let s = scene(&NEW, "⦃∅,⦃0⦄⦄");
    assert_eq!(s.kind, "集合の集合（2 個: ∅, {0}）");
    assert_eq!(edges(&s), 1);
    // 同じ集合は 1 つ（並べる順・分数の書き方によらない）
    assert_eq!(scene(&[], "⦃⦃2,1⦄,⦃1,2⦄,⦃1,1,2⦄⦄").kind, "集合の集合（1 個: {1, 2}）");
    assert_eq!(scene(&[], "⦃⦃1/3⦄,⦃2/6⦄⦄").kind, "集合の集合（1 個: {1/3}）");
    // 新しい行の名前は集合。1 要素の {5} も数 5 にはしない
    for row in ["⦃A,B,A∪B⦄", "F=(⦃A,B,A∪B⦄)", "F=⦃A,B,A∪B⦄"] {
        assert_eq!(scene(&NEW, row).kind, "集合の集合（3 個: {0, 1}, {1, 2}, {0, 1, 2}）", "{row}");
    }
    assert_eq!(scene(&["C=(⦃5⦄)", "B=(⦃1,2⦄)"], "⦃C,B⦄").kind, "集合の集合（2 個: {5}, {1, 2}）");
    // 点 (0, 1) と集合 {0, 1} は違う要素。数と集合も混ぜられる
    assert_eq!(scene(&[], "⦃(0,1),⦃0,1⦄⦄").kind, "集合の集合（2 個: (0, 1), {0, 1}）");
    let s = scene(&[], "⦃1,⦃1⦄,⦃1,2⦄⦄");
    assert_eq!((s.points.iter().filter(|l| l.role == Role::Open).count(), edges(&s)), (1, 1));
    // 数だけの並びは、今までの行
    assert_eq!(Sets::new().set("line=true").read("⦃0,1,2⦄").unwrap(), "有限集合（3 個: 0, 1, 2）");
}

#[test]
fn infinite_members_and_bases() {
    // 区間を要素に: [0,1] ⊂ [0,2] ⊂ ℝ の鎖（間に要素のある [0,1]—ℝ は引かない）
    let s = scene(&[], "⦃ℝ,[0,1],[0,2]⦄");
    assert_eq!((s.kind.as_str(), edges(&s)), ("集合の集合（3 個: [0, 1], [0, 2], ℝ）", 2));
    // 開閉だけ違う区間は別の要素で、(0,1) ⊂ [0,1]
    let s = scene(&["V=⦃x∣0<x<1⦄", "W=⦃x∣0<=x<=1⦄"], "⦃V,W⦄");
    assert_eq!((s.points[0].len(), edges(&s)), (2, 1));
    // 無限の集合の冪集合は、図にできない理由
    for row in ["{cal_P}(ℝ)", "{cal_P}(U)", "{cal_P}([0,2])"] {
        let s = scene(&NEW, row);
        assert!(s.notes.iter().any(|n| n.contains("点の図にできません")) && s.points.is_empty(), "{row}: {:?}", s.notes);
    }
    holds(&NEW, &[
        ("⦃0⦄∈{cal_P}(ℝ)", true),
        ("U∈{cal_P}(ℝ)", true),
        ("ℤ∈{cal_P}(ℝ)", true),
        ("ℝ∈{cal_P}(ℤ)", false),
        ("[0,1]∈{cal_P}(U)", true),
        ("[0,3]∈{cal_P}(U)", false),
        ("{cal_P}(A)⊆{cal_P}(U)", true),
        ("{cal_P}(U)⊆{cal_P}(A)", false),
        ("∅∈{cal_P}(U)", true),
    ]);
    // 無限集合の冪集合の個数は、濃度（文書 42 の ST9。前は「無限個」の誤り）
    assert!(kind(&NEW, "abs({cal_P}(U))").contains("2^𝔠"));
}

// ---------------------------------------------------------------------------
// ∈・⊆・= と個数
// ---------------------------------------------------------------------------

#[test]
fn membership_and_inclusion() {
    for defs in [NEW, OLD] {
        holds(&defs, &[
            ("⦃0⦄∈{cal_P}(A)", true),
            ("⦃0⦄∈ {cal_P} (⦃0,1⦄)", true),
            ("⦃0,2⦄∈{cal_P}(A)", false),
            ("⦃0,2⦄∉{cal_P}(A)", true),
            ("0∈{cal_P}(A)", false),
            ("∅∈{cal_P}(A)", true),
            ("A∈{cal_P}(A)", true),
            ("∅⊆A", true),
            ("∅∈A", false),
            ("⦃0⦄∈⦃∅,⦃0⦄⦄", true),
            ("0∈⦃∅,⦃0⦄⦄", false),
            ("⦃∅⦄∈⦃∅,⦃0⦄⦄", false),
            ("⦃∅⦄⊆⦃∅,⦃0⦄⦄", true),
            ("⦃∅⦄∈{cal_P}({cal_P}(A))", true),
            ("{cal_P}(⦃0⦄)⊆{cal_P}(A)", true),
            ("{cal_P}(A)⊆{cal_P}(B)", false),
            ("{cal_P}(A)=⦃∅,⦃0⦄,⦃1⦄,⦃0,1⦄⦄", true),
            ("{cal_P}(A)=⦃∅,⦃0⦄,⦃0,1⦄⦄", false),
            ("{cal_P}(A)≠{cal_P}(B)", true),
            // 𝒫(A) ∩ 𝒫(B) = 𝒫(A ∩ B)。∪ のほうは ⊆ だけ
            ("{cal_P}(A)∩{cal_P}(B)={cal_P}(A∩B)", true),
            ("{cal_P}(A)∪{cal_P}(B)={cal_P}(A∪B)", false),
            ("{cal_P}(A)∪{cal_P}(B)⊆{cal_P}(A∪B)", true),
            ("{cal_P}(A)∪{cal_P}(B)⊊{cal_P}(A∪B)", true),
        ]);
    }
    // 偽の理由
    assert_eq!(kind(&NEW, "⦃0,2⦄∈{cal_P}(A)"), "成り立たない（偽）: {0, 2} の要素 2 が {0, 1} にありません");
    assert_eq!(kind(&NEW, "{cal_P}(A)=⦃∅,⦃0⦄,⦃1⦄⦄"), "成り立たない（偽）: {0, 1} は左にあって右にありません");
}

#[test]
fn named_families() {
    let defs = ["A=(⦃0,1⦄)", "F=(⦃∅,⦃0⦄⦄)", "G=F∪⦃A⦄", "H={cal_P}(A)"];
    holds(&defs, &[
        ("⦃0⦄∈F", true),
        ("A∈F", false),
        ("A∈G", true),
        ("F⊆G", true),
        ("F⊆H", true),
        ("G=H", false),
        ("H∖G=⦃⦃1⦄⦄", true),
    ]);
    assert_eq!(scene(&defs, "G").kind, "集合の集合（3 個: ∅, {0}, {0, 1}）");
    assert_eq!(kind(&defs, "G=F∪⦃A⦄"), "G の定義（集合の集合（3 個: ∅, {0}, {0, 1}））");
    // 使った行は、族ともとの集合の両方
    let used = look(&defs, &[], 2, "", 7.5, "F⊆H").unwrap().used;
    assert!(["A", "F", "H"].iter().all(|n| used.iter().any(|u| u == n)), "{used:?}");
    assert!(error(&["F=⦃F,∅⦄"], "F").contains("自分自身"));
    assert!(error(&defs, "y=F x").contains("集合の集合"));
}

#[test]
fn counts() {
    for (row, want) in [
        ("abs({cal_P}(A))=4", true),
        ("abs( {cal_P} (E))=8", true),
        ("{count} {cal_P} (E)=8", true),
        ("{count}({cal_P}(E))=2^3", true),
        ("abs({cal_P}(E))=2^(abs(E))", true),
        ("abs({cal_P}(∅))=1", true),
        ("abs(⦃∅,⦃0⦄⦄)=2", true),
        ("abs({cal_P}(A)∪{cal_P}(B))=6", true),
        ("abs({cal_P}(A))=3", false),
        ("abs({cal_P}({cal_P}(E)))=256", true),
    ] {
        // 保存した行の |E| は、今までどおりベクトルの長さ
        let k = kind(&NEW, row);
        assert_eq!(k.starts_with("成り立つ（真）"), want, "{row}: {k}");
    }
    // 式の中の数として
    let s = Sets::new().def("A=(⦃0,1⦄)");
    s.same("y=abs({cal_P}(A)) x/4", "y=x");
    // 100 個の集合の冪集合は、開かずに数える
    let big = format!("⦃{}⦄", (1..=100).map(|k| k.to_string()).collect::<Vec<_>>().join(","));
    assert!(kind(&[], &format!("abs({{cal_P}}({big}))=2^100")).starts_with("成り立つ（真）"));
}

// ---------------------------------------------------------------------------
// 条件で選んだ集合の集合
// ---------------------------------------------------------------------------

#[test]
fn chosen_families() {
    for (row, want) in [
        ("⦃X⊆E∣abs(X)=2⦄", "集合の集合（3 個: {1, 2}, {1, 3}, {2, 3}）"),
        ("⦃X∣(X∈{cal_P} (E))∧(abs(X)=2)⦄", "集合の集合（3 個: {1, 2}, {1, 3}, {2, 3}）"),
        ("⦃X⊆A∣0∈X⦄", "集合の集合（2 個: {0}, {0, 1}）"),
        ("⦃X⊆A∣0∉X⦄", "集合の集合（2 個: ∅, {1}）"),
        ("⦃X⊆E∣1<=abs(X)<=2⦄", "集合の集合（6 個: {1}, {2}, {3}, {1, 2}, {1, 3}, {2, 3}）"),
        ("⦃X⊆E∣X∩B=∅⦄", "集合の集合（2 個: ∅, {3}）"),
        ("⦃X⊆E∣⦃1⦄⊆X,X≠E⦄", "集合の集合（3 個: {1}, {1, 2}, {1, 3}）"),
        ("⦃X⊆E∣1∈X⇒2∈X⦄", "集合の集合（6 個: ∅, {2}, {3}, {1, 2}, {2, 3}, {1, 2, 3}）"),
        ("⦃X⊆E∣@forall(n∈X) n>=2⦄", "集合の集合（4 個: ∅, {2}, {3}, {2, 3}）"),
        ("⦃⦃n,2n⦄∣n∈E⦄", "集合の集合（3 個: {1, 2}, {2, 4}, {3, 6}）"),
        ("⦃[0,n]∣n∈A⦄", "集合の集合（2 個: {0}, [0, 1]）"),
        ("⦃X∪⦃9⦄∣X⊆A⦄", "集合の集合（4 個: {9}, {0, 9}, {1, 9}, {0, 1, 9}）"),
        ("⦃⦃m,n⦄∣m,n∈A⦄", "集合の集合（3 個: {0}, {1}, {0, 1}）"),
        ("⦃X∣0∈X,X⊆A⦄", "集合の集合（2 個: {0}, {0, 1}）"),
        ("⦃X⊆E∣abs(X)=7⦄", "空集合"),
    ] {
        assert_eq!(scene(&NEW, row).kind, want, "{row}");
    }
    // 名前を替えても同じ。同じ名前のスライダーがあっても、束縛した文字が勝つ
    let with = |row: &str, n: &str| look(&NEW, &[(n, 7.0)], 2, "", 7.5, row).unwrap().kind;
    for n in ["n", "k", "a", "m"] {
        assert_eq!(with(&format!("⦃⦃{n},{n}+1⦄∣{n}∈A⦄"), n), "集合の集合（2 個: {0, 1}, {1, 2}）");
    }
    // 外のスライダーは値になる
    assert_eq!(with("⦃X⊆E∣abs(X)=a-5⦄", "a"), "集合の集合（3 個: {1, 2}, {1, 3}, {2, 3}）");
    assert_eq!(with("⦃⦃a⦄,⦃7⦄⦄", "a"), "集合の集合（1 個: {7}）");
    // 決めていない文字・範囲の無い文字は誤り
    assert!(error(&NEW, "⦃⦃b⦄,∅⦄").contains("'b'"));
    assert!(error(&NEW, "⦃X∪⦃1⦄∣0∈X⦄").contains("範囲"));
    assert!(error(&NEW, "{cal_P}(K)").contains("集合 K の定義がありません"));
}

/// 性質: 選んだものと残りで全体になる・足して 2ⁿ
#[test]
fn choosing_splits_the_power_set() {
    let defs = ["E=(⦃1,2,3,5,8⦄)", "P=⦃X⊆E∣abs(X)<=2⦄", "R=⦃X⊆E∣abs(X)>2⦄"];
    holds(&defs, &[("P∪R={cal_P}(E)", true), ("P∩R=∅", true), ("{cal_P}(E)∖P=R", true), ("P△R={cal_P}(E)", true)]);
    assert!(kind(&defs, "abs(P)+abs(R)=2^5").starts_with("成り立つ（真）"));
}

/// 条件で決めた有限集合が、もとの集合・要素のとき
#[test]
fn bases_given_by_conditions() {
    for (set, want) in [
        ("⦃k∈ℤ∣1<=k<=3⦄", "{1, 2, 3}"),
        ("⦃k∣(k∈ℤ)∧(1<=k<=n)⦄", "{1, 2, 3}"),
        ("⦃x∣x^2=4⦄", "{-2, 2}"),
        ("⦃2k+1∣(k∈ℤ)∧(0<=k<3)⦄", "{1, 3, 5}"),
        ("⦃m^2∣m∈⦃-1,0,1⦄⦄", "{0, 1}"),
        ("⦃x∣x^2<0⦄", "∅"),
    ] {
        let def = format!("A={}", set.replace("k∈ℤ∣", "k∣(k∈ℤ)∧"));
        let read = |row: &str| look(&[&def], &[("n", 3.0)], 2, "", 7.5, row).unwrap_or_else(|e| panic!("{set}: {e}")).kind;
        assert!(read("⦃A,⦃99⦄⦄").replace('−', "-").contains(want), "{set}: {}", read("⦃A,⦃99⦄⦄"));
    }
    let read = |n: f64| look(&["A=⦃k∣(k∈ℤ)∧(1<=k<=n)⦄"], &[("n", n)], 2, "", 7.5, "abs({cal_P}(A))=2^n").unwrap();
    for n in 0..=5 {
        assert!(read(n as f64).kind.starts_with("成り立つ（真）"), "{n}");
    }
    // スライダーを動かすと計算し直される
    assert!(read(3.0).used_params.iter().any(|p| p == "n"));
}

/// 時間で区切って続けた答えは、1 回で調べた答えと同じ
#[test]
fn choosing_resumes() {
    use graph_core::timing;
    let row = "⦃X⊆⦃1,2,3,4,5,6,7,8,9,10,11,12⦄∣abs(X)=2⦄";
    let once = scene(&[], row).kind;
    assert!(once.starts_with("集合の集合（66 個"), "{once}");
    graph_core::mesh::set_fixed_timing(false);
    timing::forget_all();
    timing::set_work_slice(1e-6);
    let read = || {
        let _slice = timing::begin_slice();
        let _defs = install(Defs::default());
        let look = graph_core::views::look(row, &Params::default(), &Space::standard(), [-7.5, 7.5, -7.5, 7.5, -7.5, 7.5], true, "").unwrap();
        (look.kind, timing::take_unfinished())
    };
    let last = (0..100_000).map(|_| read()).find(|r| r.1.is_empty()).unwrap();
    timing::set_work_slice(0.0);
    assert_eq!(last.0, once);
}

// ---------------------------------------------------------------------------
// 図
// ---------------------------------------------------------------------------

#[test]
fn the_picture_stays_and_fits() {
    let place = |settings: &str, half: f64| {
        let s = scene_of(look(&NEW, &[], 2, settings, half, "{cal_P}(E)").unwrap());
        (s.points[0].points.clone(), s.keep.clone())
    };
    // 画面は、計算する範囲の 1/1.5（±5）。段は下から ∅・1 個・2 個・3 個
    let (p, keep) = place("", 7.5);
    assert!(p.iter().all(|v| v.abs() <= 5.0));
    let heights: Vec<f64> = p.chunks_exact(3).map(|c| c[1]).collect();
    assert!(heights[0] < heights[1] && heights[1] == heights[3] && heights[3] < heights[4] && heights[6] < heights[7]);
    // 覚えた枠があれば、拡大しても動かない
    let kept = format!("box={}", keep[0].1);
    let (q, again) = place(&kept, 1.0);
    assert!(again.is_empty());
    // 見えている点だけなので、残った点は前と同じ位置
    assert!(q.chunks_exact(3).all(|a| p.chunks_exact(3).any(|b| (a[0] - b[0]).abs() < 1e-12 && a[1] == b[1])));
}

#[test]
fn big_power_sets_are_bars_until_zoomed() {
    let set = |n: usize| format!("{{cal_P}}(⦃{}⦄)", (1..=n).map(|k| k.to_string()).collect::<Vec<_>>().join(","));
    // C(12, 6) = 924 個は画素より詰まるので、段ごとの帯
    let s = scene(&[], &set(12));
    assert!(s.points.is_empty() && s.labels.iter().any(|l| l.text == "6 個の部分集合: 924 通り"), "{:?}", labels(&s));
    assert!(s.kind.contains("2¹² = 4096 個"));
    // 100 個でも同じ速さ
    assert!(scene(&[], &set(100)).kind.contains("2¹⁰⁰ 個"));
    // 拡大すると 1 つずつ（見えている所だけ）
    let whole = scene_of(look(&[], &[], 2, "box=-5,5,-3,3", 0.5, &set(12)).unwrap());
    let n = whole.points[0].len();
    assert!(n > 100 && n < 4096, "{n}");
    assert!(whole.points[0].points.chunks_exact(3).all(|p| p[0].abs() <= 0.5));
    // 点をたたくと名前が出る
    assert_eq!((whole.points[0].pieces.len(), whole.points[0].tags.len()), (n, n));
}

#[test]
fn cover_lines_only() {
    // ∅ ⊂ {1} ⊂ {1,2} ⊂ {1,2,3} の鎖は 3 本
    assert_eq!(edges(&scene(&[], "⦃∅,⦃1⦄,⦃1,2⦄,⦃1,2,3⦄⦄")), 3);
    // 並べる順によらない
    assert_eq!(edges(&scene(&[], "⦃⦃1,2,3⦄,⦃1⦄,∅,⦃1,2⦄⦄")), 3);
    // 比べられない 3 つ
    assert_eq!(edges(&scene(&[], "⦃⦃1⦄,⦃2⦄,⦃3⦄⦄")), 0);
    // 𝒫(E) と、同じものを条件で選んだ族の線の数は同じ
    assert_eq!(edges(&scene(&NEW, "⦃X∣X⊆E⦄")), 12);
}

// ---------------------------------------------------------------------------
// 行列の集合
// ---------------------------------------------------------------------------

const M: [&str; 5] = ["G= ⦃⟦a,b;0,1⟧∣a>0,b∈ℝ⦄", "D=⦃⟦a,0;0,1⟧∣a>0⦄", "S=⦃⟦a,b;c,d⟧∣ad-bc=1⦄", "J= ⟦0,-1;1,0⟧", "K=(⦃⟦1,0;0,1⟧,⟦0,1;1,0⟧⦄)"];

#[test]
fn matrix_sets_are_drawn_by_their_moving_entries() {
    let s = Sets::new();
    // 平面に: 動く成分の条件だけの集合と同じ図
    s.same("⦃⟦a,b;0,a⟧∣0<=a<=1,0<=b<=2⦄", "⦃(x,y)∣0<=x<=1,0<=y<=2⦄");
    s.same("⦃⟦a,b;b,-a⟧∣a^(2)+b^(2)<1⦄", "⦃(x,y)∣x^2+y^2<1⦄");
    s.same("⦃⟦1,b;c,1⟧∣b^2+c^2=1⦄", "⦃(x,y)∣x^2+y^2=1⦄");
    // 行列を足し引きした式・M = … と書いて条件に M を使った式
    s.same("⦃⟦a,0;0,1⟧+b⟦0,1;0,0⟧∣0<=a<=1,0<=b<=2⦄", "⦃(x,y)∣0<=x<=1,0<=y<=2⦄");
    s.same("⦃M=⟦a,-b;b,a⟧∣M^(T)M=I⦄", "⦃(x,y)∣x^2+y^2=1⦄");
    s.same("⦃M=⟦a,1;1,d⟧∣@det M=1⦄", "⦃(x,y)∣x y=2⦄");
    // 文字のままの成分が無ければ、違う式の成分（回転の行列は cos と sin）
    s.same("⦃⟦cos t,- sin t;sin t,cos t⟧∣t∈[0,pi]⦄", "⦃(cos t,sin t)∣t∈[0,pi]⦄");
    // 縦のベクトル
    s.same("⦃⟦a;b⟧∣a^(2)+b^(2)<=1⦄", "⦃(x,y)∣x^2+y^2<=1⦄");
    // 動く成分が 1 つなら数直線
    let line = kind(&[], "⦃⟦1,b;0,1⟧∣b∈[0,2)⦄");
    assert!(line.starts_with("数直線の集合 [0, 2)"), "{line}");
    // どの成分が横・縦か
    // ベクトルは、動かない成分も座標のまま
    s.same("⦃⟦a;1⟧∣a∈[0,2]⦄", "⦃(p,1)∣p∈[0,2]⦄");
    // 番号の累乗は、番号を入れた行列の並び（90° ずつの回転は 4 つ）
    let g = scene(&["J= ⟦0,-1;1,0⟧"], "⦃J^(k)∣k∈⦃0,1,2,3,4,5⦄⦄");
    assert_eq!(g.kind, "有限集合（4 個: (1, 0), (0, −1), (−1, 0), (0, 1)）");
    // 動く成分が無ければ、点を打たない
    let one = scene(&[], "⦃⟦1,2;3,4⟧⦄");
    assert!(one.points.is_empty() && one.kind.contains("動く成分が無い"), "{}", one.kind);
    let k = kind(&[], "⦃⟦a,b;0,a⟧∣a,b∈ℝ⦄");
    assert!(k.contains("2×2 の行列の集合: 横が (1, 1) 成分 a、縦が (1, 2) 成分 b（(2, 2) 成分は a）"), "{k}");
    // 並べた行列は点
    let g = Sets::new().set("line=true").shape("⦃⟦1,0;0,1⟧,⟦0,1;1,0⟧⦄");
    assert_eq!(g.points, [[0.0, 1.0, 0.0], [1.0, 0.0, 0.0]]);
    // 3 つ動けば空間
    let k = look(&[], &[], 3, "", 5.0, "⦃⟦a,b;b,d⟧∣@det ⟦a,b;b,d⟧ =1⦄").unwrap().kind;
    assert!(k.contains("高さが (2, 2) 成分 d"), "{k}");
}

#[test]
fn matrix_membership() {
    holds(&M, &[
        ("⟦1,2;0,1⟧ ∈G", true),
        ("⟦-1,2;0,1⟧ ∈G", false),
        ("⟦0,2;0,1⟧ ∈G", false),
        ("⟦1,2;1,1⟧ ∈G", false),
        ("⟦1,2;0,1⟧ ∉G", false),
        ("⟦1,2,3;0,1,1⟧ ∈G", false),
        ("⟦2,3;1,2⟧ ∈S", true),
        ("J∈S", true),
        ("2J∈S", false),
        ("J^2∈S", true),
        ("⟦0,1;1,0⟧ ∈K", true),
        ("J∈K", false),
        ("G⊆D", false),
        ("⟦2,0;0,1⟧ ∈G∩D", true),
        ("⟦2,1;0,1⟧ ∈G∖D", true),
        ("J∈⦃M∣(M∈M_2(ℝ))∧(M^(T)M=I)⦄", true),
        ("2J∈⦃M∣(M∈ℝ^(2×2))∧(M^(T)M=I)⦄", false),
        ("⟦1,1;0,1⟧∈⦃M∣(M∈ℝ^(2×2))∧(@det M=1)⦄", true),
    ]);
    // 成分の多項式の条件は、式のまま決まる
    assert_eq!(kind(&M, "D⊆G"), "成り立つ（真）");
    // 定義の行にも「内部エラー」は出ない
    for row in M {
        assert!(!kind(&M, row).contains("内部エラー"), "{row}");
    }
    assert!(!error(&[], "( ⟦1,0;0,1⟧ , ⟦0,1;1,0⟧ )").contains("内部エラー"));
}

#[test]
fn sliders_and_matrix_sets() {
    // 条件に出てこないスライダーは値、条件が宣言した文字は同じ名前のスライダーより強い
    let read = |row: &str, a: f64| {
        let l = look(&[], &[("a", a)], 2, "", 7.5, row).unwrap();
        let notes = if let Plot::Scene(s) = &l.plot { s.notes.join(" ") } else { String::new() };
        format!("{} {notes}", l.kind)
    };
    assert!(read("⦃⟦a,b;0,1⟧∣b∈[0,2]⦄", 3.0).contains("横が (1, 2) 成分 b"));
    assert!(read("⦃⟦a,b;0,a⟧∣a,b∈ℝ⦄", 3.0).contains("横が (1, 1) 成分 a、縦が (1, 2) 成分 b"));
    assert!(read("⟦3,1;0,1⟧ ∈⦃⟦a,b;0,1⟧∣b∈[0,2]⦄", 3.0).starts_with("成り立つ（真）"));
    assert!(read("⟦2,1;0,1⟧ ∈⦃⟦a,b;0,1⟧∣b∈[0,2]⦄", 3.0).starts_with("成り立たない（偽）"));
}

// ---------------------------------------------------------------------------
// 成分 4 つ
// ---------------------------------------------------------------------------

#[test]
fn four_components() {
    let ball = "⦃(x,y,z,w)∣x^(2)+y^(2)+z^(2)+w^(2)<=1⦄";
    let sphere = "⦃(x,y,z,w)∣x^(2)+y^(2)+z^(2)+w^(2)=1⦄";
    // 次元が足りなければ、誤りでなく案内（画面が「次元を 4 にする」のボタンを出す文）
    for row in [ball, sphere, "⦃(a,b,c,d)∣ad-bc=1⦄", "⦃⟦a,b;c,d⟧∣ad-bc=1⦄", "⦃(1,0,0,1),(0,1,2,0)⦄"] {
        assert!(look(&[], &[], 3, "", 5.0, row).unwrap().kind.contains("次元を 4 にしてください"), "{row}");
    }
    // 次元 4 では切り口（w = 0 で単位球）
    let at = |row: &str| look(&[], &[], 4, "", 5.0, row).unwrap_or_else(|e| panic!("{row}: {e}")).kind;
    assert!(at(sphere).starts_with("陰関数"));
    assert!(at(ball).starts_with("不等式の領域"));
    assert!(at("⦃⟦a,b;c,d⟧∣ad-bc=1⦄").contains("4 つ目が (2, 2) 成分 d"));
    assert_eq!(at("T=⦃(x,y,z,w)∣x+y+z+w=1⦄").split('（').next(), Some("T の定義"));
    // 点は影、像も影
    let s = scene_of(look(&[], &[], 4, "line=true", 5.0, "⦃(1,0,0,1),(0,1,2,0)⦄").unwrap());
    assert_eq!(s.points[0].points, [1.0, 0.0, 0.0, 0.0, 1.0, 2.0]);
    assert!(at("⦃(cos s,sin s,cos t,sin t)∣s,t∈[0,2 pi )⦄").contains("像集合"));
    // 判定は、次元が足りなくても
    holds(&[], &[(&format!("(1,0,0,0)∈{ball}"), true), (&format!("(1,1,0,0)∈{ball}"), false)]);
}

/// 面と線と点の和（SN20）
#[test]
fn mixed_dimensions_in_space() {
    let disk = "⦃(x,y,0)∣x^2+y^2<=1⦄";
    let pole = "⦃(0,0,z)∣-1<=z<=1⦄";
    let s = Sets::new().solid();
    let both = s.shape(&format!("{disk}∪{pole}"));
    // 円板の面積 π と、長さ 2 の線
    assert!((both.area - std::f64::consts::PI).abs() < 0.03, "{}", both.area);
    let line = s.shape(pole);
    assert!((line.solid - 2.0).abs() < 1e-3);
    let three = s.shape(&format!("{disk}∪{pole}∪⦃(2,2,2)⦄"));
    assert!(three.points.iter().any(|p| *p == [2.0, 2.0, 2.0]), "{:?}", three.points);
}

/// 並べられない理由は、無限個と決まったときだけ「無限個」と言う
#[test]
fn unlisted_sets_are_called_infinite_only_when_they_are() {
    let said = |row: &str| look(&[], &[], 2, "", 7.5, row).map(|l| l.kind).unwrap_or_else(|e| e);
    for base in ["ℤ", "⦃x∣0<x<1⦄", "ℝ"] {
        let got = said(&format!("⦃(A,1)∣A∈ {{cal_P}} ({base})⦄"));
        assert!(got.contains("無限個"), "{base}: {got}");
    }
    let got = said(" ⦃(A,1)∣A∈ {cal_P} (⦃j∣(j∈ℤ)∧(1<=j<=10^(9))⦄)⦄");
    assert!(!got.contains("無限個ある"), "{got}");
}
