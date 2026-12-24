//! 集合だけで作る世界（文書 31 の LF7）: 段 $V_n$・数の入れ子・順序対・階数・小さい世界 $(M,\in)$ の公理・∈ の図。
//!
//! 答えは手計算と、別の台本（Python の frozenset で、公理の文を定義のまま全部の組で調べたもの）の両方で確かめた。
//! 文は、画面が送る形（`latexToSetText`）で書く

#[path = "common/sets.rs"]
mod sets;

use graph_core::equation::{Plot, Space};
use graph_core::scene::{Role, Scene};
use sets::Sets;

#[track_caller]
fn truths(s: &Sets, rows: &[(&str, bool)]) {
    for (row, v) in rows {
        let got = s.read(row).unwrap_or_else(|e| panic!("{row}: {e}"));
        assert!(got.contains(if *v { "（真）" } else { "（偽）" }), "{row}: {got}");
    }
}

/// 新しく打った行（画面が付ける印 `line`）
fn new() -> Sets {
    Sets::new().set("line=true")
}

/// 累積階層 V_0 = ∅, V_{n+1} = 𝒫(V_n)
fn stages() -> Sets {
    new().def("V_0=∅").def("V_(n+1)= {cal_P} (V_(n))")
}

/// 0 = ∅ と決めたグラフ
fn zero() -> Sets {
    new().def("0=∅")
}

// ---------------------------------------------------------------------------
// 数・順序対・推移的・階数
// ---------------------------------------------------------------------------

#[test]
fn stages_of_the_universe() {
    let v = stages();
    truths(&v, &[
        ("abs(V_0)=0", true), ("abs(V_1)=1", true), ("abs(V_2)=2", true), ("abs(V_3)=4", true), ("abs(V_4)=16", true), ("abs(V_5)=65536", true),
        ("abs(V_3)=8", false), ("abs(V_4)=8", false), ("abs(V_5)=65535", false),
        ("⦃∅,⦃∅⦄⦄=V_2", true), ("⦃⦃∅⦄,∅,∅⦄=V_2", true), ("⦃∅,⦃⦃∅⦄⦄⦄=V_2", false),
        ("V_3∈V_4", true), ("V_3⊆V_4", true), ("V_4∈V_4", false), ("V_4⊆V_3", false),
    ]);
}

/// `0=∅` と書いたグラフの中だけ、数字が集合
#[test]
fn digits_are_sets_only_after_zero_is_defined() {
    truths(&zero(), &[
        ("2∈3", true), ("2⊆3", true), ("3=⦃0,1,2⦄", true), ("3=⦃2,1,0,1⦄", true), ("1=⦃0⦄", true), ("⦃0⦄∈2", true), ("3=2∪⦃2⦄", true), ("⦃1⦄∈⦃⦃1⦄,3⦄", true), ("0∈1", true),
        ("3∈2", false), ("3⊆2", false), ("3=⦃0,1⦄", false), ("2=⦃1⦄", false), ("1=∅", false), ("⦃1⦄∈2", false), ("3=2∪⦃1⦄", false), ("⦃2⦄∈⦃⦃1⦄,3⦄", false), ("3∈3", false),
        // 数の式・数の集合は、今までどおり数
        ("1+1=2", true), ("2=3", false), ("abs(3)=3", true), ("2∈[0,3]", true), ("4∈[0,3]", false), ("2∈ℤ", true),
        // 集合の中に数で出てきた元も同じ集合
        ("⦃k∣(k∈ℤ)∧(1<=k<=3)⦄=⦃1,2,3⦄", true), ("⦃k∣(k∈ℤ)∧(1<=k<=3)⦄=3", false),
        // ∈ は <
        ("@forall(x∈5) @forall(y∈5) x∈y⇔x<y", true), ("@forall(x∈5) @forall(y∈5) x⊆y⇔x<y", false),
    ]);
    // 偽の理由も、数に見えるものは数で
    assert!(zero().read("3=⦃0,1⦄").unwrap().contains("2 は左にあって右にありません"), "{:?}", zero().read("3=⦃0,1⦄"));
    // 数のグラフ・スライダーは変わらない
    for row in ["y=3", "x=3"] {
        assert_eq!(zero().read(row), new().read(row), "{row}");
    }
    assert!(zero().read("3").unwrap().contains("3 個: ∅, {∅}, {∅, {∅}}"));
    // 0=∅ が無ければ、今までの読み
    let plain = new();
    assert!(plain.read("2∈3").is_err());
    truths(&plain, &[("⦃1⦄∈⦃⦃1⦄,3⦄", true), ("⦃0⦄∈⦃⦃1⦄,1⦄", false)]);
    assert!(plain.read("3=⦃0,1,2⦄").unwrap().contains("定義"));
    assert!(new().def("1=∅").read("2∈3").is_err());
}

/// 次の数: 自作の S と、別の決め方（ツェルメロ）
#[test]
fn successors() {
    let s = zero().def("S(x)=x∪⦃x⦄");
    truths(&s, &[("S(2)=3", true), ("S(∅)=1", true), ("S(S(1))=3", true), ("S(2)=2", false), ("S(1)=⦃1⦄", false), ("S(S(1))=2", false)]);
    truths(&s, &[("@forall(x∈4) S(x)⊆4", true), ("@forall(x∈4) S(x)∈4", false)]);
    let z = zero().def("n+1=⦃n⦄");
    truths(&z, &[("3=⦃2⦄", true), ("2∈3", true), ("3=⦃⦃⦃∅⦄⦄⦄", true), ("1∈3", false), ("3=⦃0,1,2⦄", false), ("2⊆3", false)]);
    assert_eq!(notes(&["0=∅", "n+1=⦃n⦄"], "n+1=⦃n⦄"), "0 = ∅、1 = {∅}、2 = {{∅}}、3 = {{{∅}}}");
    truths(&zero().def("n+1=n∪⦃n⦄"), &[("1∈3", true), ("3∈1", false)]);
}

#[test]
fn ordered_pairs() {
    let p = |s: Sets| s.def("p(a,b)=⦃⦃a⦄,⦃a,b⦄⦄");
    for s in [p(new()), p(zero())] {
        truths(&s, &[
            ("p(1,2)=⦃⦃1⦄,⦃1,2⦄⦄", true), ("p(1,1)=⦃⦃1⦄⦄", true), ("p(3,2)=⦃⦃2,3⦄,⦃3⦄⦄", true), ("p(1,2)≠p(2,1)", true), ("p(∅,1)=⦃⦃∅⦄,⦃1,∅⦄⦄", true),
            ("p(1,2)=p(2,1)", false), ("p(1,1)=⦃1⦄", false), ("p(3,2)=⦃⦃2⦄,⦃3,2⦄⦄", false), ("p(1,2)=p(1,3)", false), ("p(∅,1)=⦃⦃1⦄,⦃1,∅⦄⦄", false),
        ]);
        assert!(s.read("p(a,b)=⦃⦃a⦄,⦃a,b⦄⦄").unwrap().starts_with("p(a,b) の定義"));
        assert!(s.read("p(1,2)").unwrap().contains("2 個"));
    }
    // 小さい世界の全部の組で: 対の成分は 1 通りに決まる
    let law = |pair: &str| format!("@forall(a∈M) @forall(b∈M) @forall(c∈M) @forall(d∈M) {}={}⇔a=c∧b=d", pair, pair.replace('a', "c").replace('b', "d"));
    for m in ["M=(⦃∅,⦃∅⦄⦄)", "M=(⦃∅,⦃∅⦄,⦃⦃∅⦄⦄,⦃∅,⦃∅⦄⦄⦄)"] {
        // ただの {a, b} では順が残らない
        truths(&new().def(m), &[(&law("⦃⦃a⦄,⦃a,b⦄⦄"), true), (&law("⦃a,b⦄"), false)]);
        truths(&p(new()).def(m), &[(&law("p(a,b)"), true), (&law("p(b,b)"), false)]);
    }
    // {a, {b}} は V_2 の中では決まるが、V_3 では (1, 1) と (2, 0) が同じになる
    let v = stages();
    let law = |m: &str| format!("@forall(a∈{m}) @forall(b∈{m}) @forall(c∈{m}) @forall(d∈{m}) ⦃a,⦃b⦄⦄=⦃c,⦃d⦄⦄⇔a=c∧b=d");
    truths(&v, &[(&law("V_2"), true), (&law("V_3"), false)]);
}

#[test]
fn transitive_sets() {
    let t = stages().def("T(x):⇔@forall(y∈x) y⊆x");
    truths(&t, &[
        ("T(V_3)", true), ("T(V_4)", true), ("T(⦃∅,⦃∅⦄⦄)", true), ("T(∅)", true), ("@forall(y∈V_4) y⊆V_4", true),
        ("T(⦃⦃∅⦄⦄)", false), ("T(⦃∅,⦃⦃∅⦄⦄⦄)", false), ("@forall(y∈⦃⦃∅⦄⦄) y⊆⦃⦃∅⦄⦄", false), ("T(⦃V_2⦄)", false),
        // V_4 の推移的な元は 6 個
        ("abs(⦃x∣(x∈V_4)∧(@forall(y∈x) y⊆x)⦄)=6", true), ("abs(⦃x∣(x∈V_4)∧(@forall(y∈x) y⊆x)⦄)=5", false),
    ]);
    truths(&zero().def("T(x):⇔@forall(y∈x) y⊆x"), &[("T(3)", true), ("T(⦃1,2⦄)", false)]);
    // スライダーの段
    for (n, count) in [(0.0, 0), (1.0, 1), (3.0, 4), (4.0, 16)] {
        let s = stages().slider("n", n);
        truths(&s, &[("@forall(y∈V_(n)) y⊆V_(n)", true), (&format!("abs(V_(n))={count}"), true), (&format!("abs(V_(n))={}", count + 1), false)]);
    }
}

/// 短い名前 rank と、階数の決め方の文（どの元よりも大きい・ちょうど 1 大きい元がある）
#[test]
fn ranks() {
    let v = stages();
    truths(&v, &[
        ("@rank (V_0)=0", true), ("@rank (V_3)=3", true), ("@rank (V_5)=5", true), ("@rank (⦃∅,⦃⦃∅⦄⦄⦄)=3", true), ("@rank (⦃⦃∅⦄⦄)=2", true),
        ("@rank (V_3)=4", false), ("@rank (V_5)=65536", false), ("@rank (⦃∅,⦃∅⦄⦄)=1", false), ("@rank (⦃⦃∅⦄⦄)=1", false),
        ("@forall(x∈V_4) @forall(y∈x) @rank (y)< @rank (x)", true),
        ("@forall(x∈V_4) @forall(y∈x) @rank (y)+1= @rank (x)", false),
        ("@forall(x∈V_4) x≠∅⇒ @exists(y∈x) @rank (x)= @rank (y)+1", true),
        ("@forall(x∈V_4) @exists(y∈x) @rank (x)= @rank (y)+1", false),
        ("⦃x∣(x∈V_4)∧(@rank (x)=2)⦄=⦃⦃⦃∅⦄⦄,⦃∅,⦃∅⦄⦄⦄", true),
        ("abs(⦃x∣(x∈V_4)∧(@rank (x)=3)⦄)=12", true),
        ("abs(⦃x∣(x∈V_4)∧(@rank (x)=3)⦄)=13", false),
    ]);
    truths(&zero(), &[("@rank (4)=4", true), ("@rank (⦃1,3⦄)=4", true), ("@rank (⦃⦃1⦄,⦃1,2⦄⦄)=4", true), ("@rank (4)=3", false), ("@rank (⦃1,3⦄)=2", false), ("@rank (⦃⦃1⦄,⦃1,2⦄⦄)=3", false)]);
    // 数の入った集合の階数は言わない。行列の階数は今までどおり
    assert!(new().error("@rank (⦃⦃1⦄,2⦄)").contains("階数は決まりません"));
    assert!(new().read("@rank ⟦1,2;2,4⟧").unwrap().contains("rank = 1"));
}

/// 書いた順・重なった元で、値も札も変わらない
#[test]
fn order_does_not_matter() {
    let s = zero();
    for (a, b) in [("⦃1,2⦄", "⦃2,1⦄"), ("⦃1,⦃1⦄,1⦄", "⦃⦃1⦄,1⦄"), ("⦃⦃0,2⦄,∅,3⦄", "⦃3,⦃2,0,2⦄,0⦄")] {
        truths(&s, &[(&format!("{a}={b}"), true)]);
        assert_eq!(s.read(a), s.read(b));
        for draw in ["in", "nest", "tree"] {
            let get = |row: &str| {
                let g = scene(&["0=∅"], &[], &format!("draw={draw}"), row);
                (labels(&g), points(&g), g.notes.clone())
            };
            assert_eq!(get(a), get(b), "{a} {draw}");
        }
    }
}

// ---------------------------------------------------------------------------
// 小さい世界の公理
// ---------------------------------------------------------------------------

/// 公理の文（量化の範囲は全部 M）
const AXIOMS: [(&str, &str); 8] = [
    ("外延性", "@forall(x∈M) @forall(y∈M) ( @forall(z∈M) (z∈x⇔z∈y))⇒x=y"),
    ("空集合", "@exists(e∈M) @forall(z∈M) z∉e"),
    ("対", "@forall(a∈M) @forall(b∈M) @exists(p∈M) @forall(z∈M) z∈p⇔z=a∨z=b"),
    ("和集合", "@forall(x∈M) @exists(u∈M) @forall(z∈M) z∈u⇔ @exists(y∈M) y∈x∧z∈y"),
    ("べき集合", "@forall(x∈M) @exists(p∈M) @forall(z∈M) z∈p⇔ @forall(w∈M) (w∈z⇒w∈x)"),
    ("分出", "@forall(x∈M) @forall(s∈{cal_P} (x)) @exists(y∈M) @forall(z∈M) z∈y⇔z∈x∧z∈s"),
    ("無限", "@exists(w∈M) ∅∈w∧ @forall(x∈w) x∪⦃x⦄∈w"),
    ("正則性", "@forall(x∈M) x≠∅⇒ @exists(y∈x) y∩x=∅"),
];

/// 行の注（反例・例）
#[track_caller]
fn notes(defs: &[&str], row: &str) -> String {
    scene(defs, &[], "", row).notes.join(" · ")
}

#[track_caller]
fn world(s: Sets, want: [bool; 8]) {
    for ((name, row), v) in AXIOMS.iter().zip(want) {
        let got = s.read(row).unwrap_or_else(|e| panic!("{name}: {e}"));
        assert!(got.contains(if v { "（真）" } else { "（偽）" }), "{name}: {got}");
    }
}

#[test]
fn axioms_in_small_worlds() {
    let usual = [true, true, false, true, false, true, false, true];
    for m in ["M=V_1", "M=V_2", "M=V_3", "M=V_4"] {
        world(stages().def(m), usual);
    }
    // スライダーの段でも
    world(stages().def("M=V_(n)").slider("n", 3.0), usual);
    // 外延性の反例: ∅ と {{∅}} は、この中ではどちらも元が無い
    world(new().def("M=(⦃∅,⦃⦃∅⦄⦄⦄)"), [false, true, false, true, false, true, false, true]);
    // 間の {∅} を足すと、外延性が戻る
    world(new().def("M=(⦃∅,⦃∅⦄,⦃⦃∅⦄⦄⦄)"), usual);
    // 数 4 = {0, 1, 2, 3} の世界: 部分集合 {1} が無いので、分出も壊れる
    world(zero().def("M=(⦃0,1,2,3⦄)"), [true, true, false, true, false, false, false, true]);
}

/// 反例・例の値
#[test]
fn counterexamples_are_named() {
    assert_eq!(notes(&[STAGES[0], STAGES[1], "M=V_2"], AXIOMS[2].1), "反例: a = ∅、b = {∅}");
    assert_eq!(notes(&["M=(⦃∅,⦃⦃∅⦄⦄⦄)"], AXIOMS[0].1), "反例: x = ∅、y = {{∅}}");
    assert_eq!(notes(&["0=∅"], "@forall(x∈3) x∈2"), "反例: x = 2");
    let defs = [STAGES[0], STAGES[1], "M=V_3"];
    assert_eq!(notes(&defs, AXIOMS[1].1), "例: e = ∅");
    assert!(notes(&defs, AXIOMS[7].1).contains("範囲の元 4 個の全部"));
    // 𝒫({{∅}}) = {∅, {{∅}}} が V_3 に無い
    assert_eq!(notes(&defs, AXIOMS[4].1), "反例: x = {{∅}}");
    let three = stages().def("M=V_3");
    truths(&three, &[
        ("@exists(p∈M) @forall(z∈M) z∈p⇔ @forall(w∈M) (w∈z⇒w∈V_1)", true), ("@exists(p∈M) @forall(z∈M) z∈p⇔ @forall(w∈M) (w∈z⇒w∈V_2)", false),
        // ∃! は、ただ 1 つのときだけ
        ("@unique(e∈M) @forall(z∈M) z∉e", true), ("@unique(x∈M) @rank (x)=1", true), ("@unique(x∈M) ∅∈x", false), ("@unique(x∈M) x∈x", false),
    ]);
}

/// 段 V_5（65536 個）でも答える
#[test]
fn five_stages() {
    truths(&stages().def("M=V_5"), &[(AXIOMS[7].1, true), (AXIOMS[1].1, true), (AXIOMS[2].1, false)]);
}

/// 全部の有限の段の和は、調べ切れないと言う
#[test]
fn the_union_of_all_stages_is_not_decided() {
    let v = stages().def("W= @bigcup(n; 0<=n<=∞) V_(n)");
    for row in ["W", "@bigcup(n; 0<=n<=∞) V_(n)", "@forall(x∈W) {cal_P} (x)∈W"] {
        assert!(v.error(row).contains("調べ切れません"), "{row}: {}", v.error(row));
    }
}

/// 時間を区切っても、途中で真偽を言わず、続きから進んで同じ答えになる
#[test]
fn long_sentences_go_on() {
    graph_core::mesh::set_fixed_timing(false);
    graph_core::timing::forget_all();
    let all = "@forall(x∈V_3) @forall(y∈V_3) @forall(z∈V_3)";
    for (row, want) in [(format!("{all} (x∈y∧y∈z)⇒ @rank (x)< @rank (z)"), "成り立つ（真）"), (format!("{all} (x∈y∧y∈z)⇒x∈z"), "成り立たない（偽）")] {
        // 1 回の頼みで、少なくとも 1 組は進む
        graph_core::timing::set_work_slice(0.001);
        let mut last = String::new();
        for _ in 0..200 {
            let _slice = graph_core::timing::begin_slice();
            last = look(&STAGES, &[], "", &row).unwrap().kind;
            if !last.contains("途中") {
                break;
            }
            assert!(!last.contains('（'), "{last}");
        }
        graph_core::timing::set_work_slice(f64::NAN);
        assert!(last.starts_with(want), "{row}: {last}");
    }
}

// ---------------------------------------------------------------------------
// ∈ の図
// ---------------------------------------------------------------------------

const VIEW: [f64; 6] = [-10.0, 10.0, -7.0, 7.0, -10.0, 10.0];

fn look(defs: &[&str], params: &[(&str, f64)], settings: &str, row: &str) -> Result<graph_core::views::Look, String> {
    let params = params.iter().map(|(n, v)| (n.to_string(), num_complex::Complex64::new(*v, 0.0))).collect();
    graph_core::equation::set_flat_view(true);
    let mut rows = [row.to_string()];
    let _defs = graph_core::generic::install(&defs.join("\n"), &mut rows, &params)?;
    graph_core::views::look(&rows[0], &params, &Space::standard(), VIEW, true, settings)
}

#[track_caller]
fn scene(defs: &[&str], params: &[(&str, f64)], settings: &str, row: &str) -> Scene {
    graph_core::mesh::set_fixed_timing(true);
    match look(defs, params, settings, row).unwrap_or_else(|e| panic!("{row}: {e}")).plot {
        Plot::Scene(s) => *s,
        _ => panic!("{row}: 機能の絵のはず"),
    }
}

fn labels(s: &Scene) -> Vec<String> {
    let mut v: Vec<String> = s.labels.iter().map(|l| l.text.clone()).collect();
    v.sort();
    v
}

/// 点の全部（場所, 札, 役目）。番号の順
fn points(s: &Scene) -> Vec<([f64; 2], String, Role)> {
    let n = s.points.iter().map(|l| l.tags.len()).max().unwrap_or(0);
    (0..n)
        .filter_map(|k| {
            let l = s.points.iter().find(|l| l.points.get(3 * k).is_some_and(|x| x.is_finite()) && l.tags.len() == n)?;
            Some(([l.points[3 * k], l.points[3 * k + 1]], l.tags[k].clone(), l.role))
        })
        .collect()
}

const STAGES: [&str; 2] = ["V_0=∅", "V_(n+1)= {cal_P} (V_(n))"];

#[test]
fn membership_picture_of_the_stages() {
    // 点は |V_n| 個、矢印は元の数の和（V_4 は 16 個の部分集合の大きさの和 4·2³ = 32 本）
    for (n, dots, arrows) in [(0.0, 0, 0), (1.0, 1, 0), (2.0, 2, 1), (3.0, 4, 4), (4.0, 16, 32)] {
        let s = scene(&STAGES, &[("n", n)], "draw=in", "V_(n)");
        assert_eq!((points(&s).len(), s.arrows.len()), (dots, arrows), "n = {n}");
        s.check().unwrap();
    }
    // 矢印は全部、下から上
    let s = scene(&STAGES, &[("n", 4.0)], "draw=in", "V_(n)");
    assert!(s.arrows.iter().all(|a| a.to[1] > a.from[1]));
    // 札は、数に見えるものは数
    let names: Vec<String> = points(&s).into_iter().map(|p| p.1).collect();
    assert_eq!(names[..4], ["0", "1", "{1}", "2"]);
    assert!(names.contains(&"3".to_string()) && names.contains(&"{0,{1}}".to_string()), "{names:?}");
    let s = scene(&STAGES, &[("n", 3.0)], "draw=in\nnames=braces", "V_(n)");
    assert_eq!(points(&s).into_iter().map(|p| p.1).collect::<Vec<_>>(), ["∅", "{∅}", "{{∅}}", "{∅,{∅}}"]);
    // ⚙ が無ければ、今までの包含の図
    assert!(scene(&STAGES, &[("n", 3.0)], "", "V_(n)").arrows.is_empty());
}

/// 段を増やしても、前からある点と番号は動かない
#[test]
fn growing_does_not_move_the_old_dots() {
    let at = |n: f64| points(&scene(&STAGES, &[("n", n)], "draw=in\nbox=-7,7,-4,4", "V_(n)"));
    let all: Vec<_> = (1..=5).map(|n| at(n as f64)).collect();
    for w in all.windows(2) {
        assert_eq!(w[0][..], w[1][..w[0].len()]);
    }
}

/// V_5 は 65536 個: 下の段だけ点にして、階数ごとの個数を言う
#[test]
fn big_stages_are_counted() {
    let s = scene(&STAGES, &[("n", 5.0)], "draw=in", "V_(n)");
    assert_eq!(points(&s).len(), 16);
    assert!(s.notes.iter().any(|n| n == "階数 0 から順に 1, 1, 2, 12, 65520 個"), "{:?}", s.notes);
    assert!(labels(&s).contains(&"階数 4: 65520 個".to_string()));
    let s = scene(&STAGES, &[("n", 6.0)], "draw=in", "V_(n)");
    assert!(s.notes.iter().any(|n| n == "階数 0 から順に 1, 1, 2, 12, 65520, 2⁶⁵⁵³⁶ − 65536 個"), "{:?}", s.notes);
    assert_eq!(s.kind, "集合の集合（2⁶⁵⁵³⁶ 個）");
    // ▶ の間、注の行の数は同じ
    for n in 0..=5 {
        let s = scene(&STAGES, &[("n", n as f64)], "draw=in", "V_(n)");
        assert_eq!((s.notes.len(), s.kind), (2, format!("集合の集合（{} 個）", [0, 1, 2, 4, 16, 65536][n])));
    }
    for draw in ["nest", "tree"] {
        let s = scene(&STAGES, &[("n", 5.0)], &format!("draw={draw}"), "V_(n)");
        assert!(s.points.is_empty() && !s.notes.is_empty(), "{draw}");
    }
}

/// 中身の図（同じ集合は 1 つの点）と、括弧の入れ子のままの木
#[test]
fn nested_and_tree() {
    // 3 = {0, 1, 2}: 中身は 0, 1, 2, 3 の 4 点と 0+1+2+3 = 6 本。木は 1 + 1 + 2 + 4 = 8 点と 7 本
    let s = scene(&["0=∅"], &[], "draw=nest", "3");
    assert_eq!((points(&s).len(), s.arrows.len()), (4, 6));
    assert_eq!(points(&s).last().unwrap().1, "3");
    let s = scene(&["0=∅"], &[], "draw=tree", "3");
    assert_eq!((points(&s).len(), s.arrows.len()), (8, 7));
    // 順序対 (1, 2) = {{1}, {1, 2}}: 0, 1, {1}, 2, {1,2}, 全体 の 6 点
    let pair = ["0=∅", "p(a,b)=⦃⦃a⦄,⦃a,b⦄⦄"];
    let s = scene(&pair, &[], "draw=nest", "p(1,2)");
    // 0→1, 0→2, 1→2, 1→{1}, 1→{1,2}, 2→{1,2}, {1}→全体, {1,2}→全体
    assert_eq!((points(&s).len(), s.arrows.len()), (6, 8));
    // 数を元に持つ集合では、数は数の点（0 と ∅ を混ぜない）
    let s = scene(&["p(a,b)=⦃⦃a⦄,⦃a,b⦄⦄"], &[], "draw=nest", "p(1,2)");
    assert_eq!((points(&s).len(), s.arrows.len()), (5, 5));
    let s = scene(&[], &[], "draw=nest", "⦃∅,0,⦃∅⦄⦄");
    let names: Vec<String> = points(&s).into_iter().map(|p| p.1).collect();
    assert_eq!(names, ["0", "∅", "{∅}", "{0,∅,{∅}}"]);
}

/// 世界の外の元は ○
#[test]
fn outsiders_are_hollow() {
    let s = scene(&[], &[], "draw=in", "M=(⦃∅,⦃⦃∅⦄⦄⦄)");
    let roles: Vec<(String, Role)> = points(&s).into_iter().map(|p| (p.1, p.2)).collect();
    assert_eq!(roles, [("0".into(), Role::Main), ("1".into(), Role::Open), ("{1}".into(), Role::Main)]);
    let s = scene(&STAGES, &[("n", 3.0)], "draw=in", "V_(n)");
    assert!(points(&s).iter().all(|p| p.2 == Role::Main));
}

/// 押した集合の、元（下）と、それを元に持つもの（上）
#[test]
fn a_picked_set_lights_its_members_and_holders() {
    let set = |pick: i32| scene(&STAGES, &[("n", 3.0)], &format!("draw=in\npick={pick}"), "V_(n)");
    let tones = |s: &Scene| -> Vec<(String, Role, u8)> {
        let mut v: Vec<_> = s.points.iter().flat_map(|l| (0..l.tags.len()).filter(|k| l.points[3 * k].is_finite()).map(|k| (l.tags[k].clone(), l.role, l.tone)).collect::<Vec<_>>()).collect();
        v.sort_by(|a, b| a.0.cmp(&b.0));
        v
    };
    // 1 = {0}。1 を元に持つのは {1} と 2
    let s = set(1);
    assert_eq!(tones(&s), [("0".into(), Role::Closed, 1), ("1".into(), Role::Result, 0), ("2".into(), Role::Closed, 2), ("{1}".into(), Role::Closed, 2)]);
    assert!(s.notes.iter().any(|n| n.contains("押した 1: 元（下）は 0（1 個）、これを元に持つもの（上）は {1}、2（2 個）")), "{:?}", s.notes);
    // 注の行の数と、点の場所は、押す前と同じ
    assert_eq!(s.notes.len(), set(-1).notes.len());
    let place = |s: &Scene| points(s).into_iter().map(|p| p.0).collect::<Vec<_>>();
    assert_eq!(place(&s), place(&set(-1)));
    // 無い番号は、押していないのと同じ
    assert_eq!(tones(&set(99)), tones(&set(-1)));
}

/// 反例の元が、M の図の点の上で光る
#[test]
fn counterexamples_shine_on_the_picture() {
    let defs = [STAGES[0], STAGES[1], "M=V_2"];
    let world = points(&scene(&defs, &[], "draw=in\nbox=-7,7,-4,4", "M=V_2"));
    let s = scene(&defs, &[], "@M draw=in\n@M box=-7,7,-4,4", AXIOMS[2].1);
    let shine = &s.points[0];
    assert_eq!(shine.role, Role::Warn);
    // a = ∅（0）, b = {∅}（1）
    assert_eq!(shine.points.chunks(3).map(|p| [p[0], p[1]]).collect::<Vec<_>>(), [world[0].0, world[1].0]);
    assert_eq!(labels(&s), ["a", "b"]);
    // 真の文・図の無い M では光らせない
    assert!(scene(&defs, &[], "@M draw=in\n@M box=-7,7,-4,4", AXIOMS[0].1).points.is_empty());
    assert!(scene(&defs, &[], "", AXIOMS[2].1).points.is_empty());
}

/// 点が重ならず、矢印がほかの点の上を通らない
#[test]
fn dots_and_arrows_keep_apart() {
    for (defs, params, set, row) in [
        (&STAGES[..], vec![("n", 4.0)], "draw=in", "V_(n)"),
        (&["0=∅"][..], vec![], "draw=nest", "6"),
        (&["0=∅"][..], vec![], "draw=nest", "⦃⦃1⦄,⦃1,2⦄⦄"),
        (&["0=∅"][..], vec![], "draw=tree", "4"),
    ] {
        let s = scene(defs, &params, set, row);
        let at: Vec<[f64; 2]> = points(&s).into_iter().map(|p| p.0).collect();
        let px = 20.0 / 1350.0;
        for (i, a) in at.iter().enumerate() {
            for b in &at[..i] {
                assert!((a[0] - b[0]).hypot(a[1] - b[1]) > 14.0 * px, "{row}: 点 {a:?} と {b:?}");
            }
            for r in &s.arrows {
                let (p, d) = (r.from, [r.to[0] - r.from[0], r.to[1] - r.from[1]]);
                let t = (((a[0] - p[0]) * d[0] + (a[1] - p[1]) * d[1]) / (d[0] * d[0] + d[1] * d[1])).clamp(0.0, 1.0);
                let near = (a[0] - p[0] - d[0] * t).hypot(a[1] - p[1] - d[1] * t);
                assert!(near > 4.0 * px, "{row}: 矢印 {:?} → {:?} が点 {a:?} の上", r.from, r.to);
            }
        }
    }
}
