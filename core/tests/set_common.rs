//! 量化の範囲の口（文書 26 の SN1）: 範囲を集合で書いた形 `@exists(t∈[0,1])` が今までの `@exists(t,0,1)` と同じ図・同じ説明になること、
//! 区間でない範囲が読めること（消すのは SN7）と、テストの道具 `common/sets.rs` の確かめ

#[path = "common/sets.rs"]
mod sets;

use graph_core::expand::set_def;
use graph_core::logic::{eliminate, QuantOptions};
use graph_core::parser::{parse_formula, Expr, Formula, SetE};
use sets::{inside, openings, points_of, Sets};

/// 範囲の書き方だけを替えた 2 つの行（`@R1(…)` を (名前, 下の端, 上の端) と (名前∈[下の端, 上の端]) に）が、説明の文までビットまで同じ
#[track_caller]
fn same_range(s: &Sets, row: &str, range: [&str; 3]) {
    let [v, lo, hi] = range;
    let (old, new) = (row.replace("RANGE", &format!("({v},{lo},{hi})")), row.replace("RANGE", &format!("({v}∈[{lo},{hi}])")));
    match (s.read(&old), s.read(&new)) {
        (Ok(_), Ok(_)) => assert_eq!(s.shape(&old), s.shape(&new), "{old}"),
        (a, b) => assert_eq!(a, b, "{old}"),
    }
}

#[test]
fn closed_intervals_read_the_same_both_ways() {
    let s = Sets::new();
    for (row, range) in [
        // 行の先頭（equation.rs の道）: 重ねる曲線・曲線・不等式・論理の中身
        ("@existsRANGE x^2+y^2=t", ["t", "0", "1"]),
        ("@existsRANGE x=t,y=t^2", ["t", "0", "1"]),
        ("@existsRANGE (x-a)^2+y^2<=1", ["a", "0", "2"]),
        ("@forallRANGE x<=a", ["a", "0", "2"]),
        ("@existsRANGE x^2+y^2≤a ∨ y>2", ["a", "0", "1"]),
        // 1 点・空・片側が無限・入れ子
        ("@existsRANGE x^2+y^2=a", ["a", "2", "2"]),
        ("@existsRANGE x=a", ["a", "2", "1"]),
        ("@forallRANGE x>=a", ["a", "2", "1"]),
        ("@existsRANGE y=x+a", ["a", "0", "∞"]),
        ("@existsRANGE @exists(b,0,1) x=a+b", ["a", "0", "1"]),
        // 集合の中（logic.rs の道）
        ("⦃x∣@existsRANGE x=t^2⦄", ["t", "0", "2"]),
        ("⦃(x,y)∣@existsRANGE y=t x⦄", ["t", "0", "1"]),
        ("⦃(x,y)∣@forallRANGE x+t y<=1⦄", ["t", "-1", "1"]),
        ("x>0∧@existsRANGE y=t", ["t", "0", "1"]),
        ("¬(@existsRANGE x=t)", ["t", "0", "1"]),
        // 誤りの文
        ("@existsRANGE x=t", ["x", "0", "1"]),
        ("@existsRANGE x=t", ["t", "0", "y"]),
        ("⦃x∣@existsRANGE x=t⦄", ["t", "0", "x"]),
        ("⦃x∣@existsRANGE x=t⦄", ["t", "0", "q"]),
    ] {
        same_range(&s, row, range);
    }
    // 端がスライダー・定義の式
    let s = Sets::new().slider("b", 1.5).def("f(x)=x^2+1").def("A=⦃x∣@exists(t∈[0,b]) x=t⦄").def("B=⦃x∣@exists(t,0,b) x=t⦄");
    same_range(&s, "@existsRANGE x^2+y^2=t", ["t", "0", "b"]);
    same_range(&s, "@existsRANGE x^2+y^2<=t", ["t", "b", "f(1)"]);
    same_range(&s, "⦃x∣@existsRANGE x=t^2⦄", ["t", "b/2", "f(1)"]);
    s.same("A", "B");
    s.same_at("A", "B", &[-1.0, 0.0, 1.0, 1.5, 2.0]);
}

/// 端の開閉は、縁の線の種類と ○ だけを変える（くわしくは `set_quant_ends.rs`）
#[test]
fn open_ends_change_only_the_edge() {
    let s = Sets::new();
    let lt = |open: bool| if open { "<" } else { "<=" };
    for (range, lo_open, hi_open) in openings("0", "1") {
        s.same(&format!("@exists(t∈{range}) x^2+y^2<=t"), &format!("x^2+y^2{}1", lt(hi_open)));
        s.same(&format!("⦃x∣@exists(t∈{range}) x=t^2⦄"), &format!("⦃x∣0{}x{}1⦄", lt(lo_open), lt(hi_open)));
    }
}

/// 頭だけを読む: (∃ か, 名前, 範囲) の並び（入れ子は外から）と、中身
fn heads(src: &str) -> (Vec<(bool, String, Option<SetE>)>, Formula) {
    let mut f = parse_formula(src, &["A".into(), "R".into()]).unwrap_or_else(|e| panic!("{src}: {e}"));
    let mut out = Vec::new();
    while let Formula::Quant { exists, var, range, body } = f {
        out.push((exists, var, range.map(|s| *s)));
        f = *body;
    }
    (out, f)
}

fn num(v: f64) -> Expr {
    Expr::Num(v)
}

/// 範囲に書ける集合（SN2・SN7 が使う形）が、全部 1 つの口に入る
#[test]
fn every_kind_of_range_parses() {
    let range = |src: &str| {
        let (h, body) = heads(&format!("@exists(k∈{src}) x=k"));
        assert_eq!((h.len(), h[0].0, h[0].1.as_str()), (1, true, "k"), "{src}");
        assert!(matches!(body, Formula::Chain(_)), "{src}: {body:?}");
        h[0].2.clone().expect("範囲が無い")
    };
    let interval = |lo: f64, hi: f64, lo_open, hi_open| SetE::Interval { lo: num(lo), hi: num(hi), lo_open, hi_open };
    for (text, a, b) in openings("0", "1") {
        assert_eq!(range(&text), interval(0.0, 1.0, a, b), "{text}");
    }
    assert_eq!(range("[0,∞)"), interval(0.0, f64::INFINITY, false, true));
    assert_eq!(range("⦃0,1,2⦄"), SetE::Finite(vec![num(0.0), num(1.0), num(2.0)]));
    assert_eq!(range("[0,1]∪(2,3)"), SetE::Union(Box::new(interval(0.0, 1.0, false, false)), Box::new(interval(2.0, 3.0, true, true))));
    assert_eq!(range("ℤ"), SetE::Numbers('ℤ'));
    assert_eq!(range("ℤ∩[0,5]"), SetE::Inter(Box::new(SetE::Numbers('ℤ')), Box::new(interval(0.0, 5.0, false, false))));
    assert_eq!(range("A"), SetE::Named("A".into()));
    assert_eq!(range("∅"), SetE::Empty);
    assert!(matches!(range("⦃t∣t^2<2⦄"), SetE::Builder { .. }));
    assert!(matches!(range("[0,2x]"), SetE::Interval { .. }));
    // 今までの形
    assert_eq!(heads("@forall(k,0,1) x>=k").0, [(false, "k".into(), Some(SetE::closed(num(0.0), num(1.0))))]);
    assert_eq!(heads("@forall(k) x>=k").0, [(false, "k".into(), None)]);
}

/// 組の範囲は、名前ごとの入れ子になる
#[test]
fn tuple_ranges_become_nested() {
    let product = heads("@forall((a,b)∈[0,1]×⦃0,2⦄) x+a+b∈A");
    let unit = SetE::closed(num(0.0), num(1.0));
    assert_eq!(product.0, [(false, "a".into(), Some(unit)), (false, "b".into(), Some(SetE::Finite(vec![num(0.0), num(2.0)])))]);
    assert_eq!(product, heads("@forall(a∈[0,1]) @forall(b∈⦃0,2⦄) x+a+b∈A"));
    // 直積に分けられない集合は、所属を条件に
    assert_eq!(heads("@exists((a,b)∈R) x+a+b∈A"), heads("@exists(a) @exists(b) ((a,b)∈R∧x+a+b∈A)"));
    assert_eq!(heads("@forall((a,b)∈R) x+a+b∈A"), heads("@forall(a) @forall(b) ((a,b)∈R⇒x+a+b∈A)"));
    // 区間どうしの直積は、今の計算でそのまま消える
    Sets::new().same("⦃x∣@exists((a,b)∈[0,1]×[0,1]) x=a+b⦄", "⦃x∣@exists(a,0,1) @exists(b,0,1) x=a+b⦄");
    // 変数の i は、虚数単位でなく名前（SN3）
    assert_eq!(heads("@exists(i∈⦃1,2⦄) x=1").0, [(true, "i".into(), Some(SetE::Finite(vec![num(1.0), num(2.0)])))]);
    for bad in ["@exists((a,b)) x=a", "@exists((a,2)∈R) x=a", "@exists(2∈A) x=1", "@exists((a,b),0,1) x=a"] {
        assert!(parse_formula(bad, &[]).is_err(), "{bad}");
    }
}

/// 区間でない範囲も、行の先頭と集合の中で読める（くわしくは `set_quant_ranges.rs`）
#[test]
fn other_ranges_are_read() {
    let s = Sets::new().def("A=⦃1,4⦄");
    for range in ["⦃0,1,2⦄", "[0,1]∪[2,3]", "ℤ", "A", "∅"] {
        for row in [format!("@exists(k∈{range}) x=k"), format!("⦃x∣@exists(k∈{range}) x=k⦄")] {
            assert!(s.read(&row).is_ok(), "{row}: {:?}", s.read(&row));
        }
        assert!(s.read(&format!("@forall(k∈{range}) x>=k")).is_ok(), "{range}");
    }
}

/// 外の値を入れる置き換えは、範囲の中の名前にも届く（範囲の中の同じ名前は、量化した名前でなく外の名前）
#[test]
fn substitution_reaches_the_range() {
    let f = parse_formula("@exists(t∈[a,b)∪⦃t⦄) x=t a", &[]).unwrap();
    let mut vars = Vec::new();
    f.collect_vars(&mut vars);
    assert_eq!(vars, ["a", "b", "t", "x"]);
    let put = |n: &str| match n {
        "a" => Some(num(2.0)),
        "t" => Some(num(7.0)),
        _ => None,
    };
    assert_eq!(graph_core::logic::substitute(&f, &put), parse_formula("@exists(t∈[2,b)∪⦃7⦄) x=t*2", &[]).unwrap());
    // 入れる式が量化した名前を使えば、量化した名前のほうを替える（範囲はそのまま）
    let g = parse_formula("@exists(t∈[0,x]) y=t+x", &[]).unwrap();
    let Formula::Quant { var, range, .. } = graph_core::logic::substitute(&g, &|n| (n == "x").then(|| Expr::Var("t".into()))) else { panic!("量化が消えた") };
    assert_eq!((var.as_str(), range.map(|r| *r)), ("t'", Some(SetE::closed(num(0.0), Expr::Var("t".into())))));
    // 端にスライダーがあれば消える
    let opts = QuantOptions { samples: 16, view: (-5.0, 5.0), coords: vec!["x".into(), "y".into()], ranges: Vec::new() };
    let params = [("b".to_string(), num_complex::Complex64::new(3.0, 0.0))].into_iter().collect();
    let h = parse_formula("@exists(t∈[0,b]) x=t", &[]).unwrap();
    assert!(eliminate(&h, &params, &opts, &set_def).is_ok());
}

/// 道具の確かめ（今正しく描ける集合だけ）
#[test]
fn tools_see_points_lines_and_membership() {
    let s = Sets::new();
    let g = s.shape("⦃(k,k^2)∣k∈⦃0,1,2⦄⦄");
    assert_eq!(g.points, [[0.0, 0.0, 0.0], [1.0, 1.0, 0.0], [2.0, 4.0, 0.0]]);
    assert!(g.solid == 0.0 && g.ends.is_empty() && !g.is_empty());
    let arc = s.shape("⦃(t,2t)∣0<=t<=1⦄");
    assert!((arc.solid - 5f64.sqrt()).abs() < 1e-3 && arc.points.is_empty(), "{arc:?}");
    assert!(sets::same_points(&arc.ends, &[[0.0; 3], [1.0, 2.0, 0.0]]), "{arc:?}");
    let disk = s.shape("⦃(x,y)∣x^2+y^2<1⦄");
    let tau = std::f64::consts::TAU;
    assert!((disk.dashed - tau).abs() < 0.01 * tau && disk.solid == 0.0 && (disk.area - tau / 2.0).abs() < 0.03, "{disk:?}");
    let punctured = s.shape("0<x^2+y^2<=1");
    assert!(sets::same_points(&punctured.holes, &[[0.0; 3]]) && punctured.ends.is_empty(), "{punctured:?}");
    assert_eq!(points_of(&["A=⦃(1,2),(3,4)⦄", "A∪⦃(1,2)⦄"], 5.0).xs(), [1.0, 3.0]);
    assert!(s.shape("⦃(x,y)∣x^2+y^2<-1⦄").is_empty());

    s.member("⦃x∣x^2<4⦄", &[0.0, -1.5], &[2.0, 3.0]);
    s.member("⦃(x,y)∣y>=x⦄", &[(0.0, 0.0), (-1.0, 0.5)], &[(1.0, 0.0)]);
    s.member("⦃x∣3x=1⦄", &["1/3"], &["0.33"]);
    assert_eq!(inside("⦃1,4⦄", &[1.0, 2.0]), [true, false]);
    s.same("⦃(x,y)∣x^2+y^2<=1⦄", "⦃(x,y)∣1>=y^2+x^2⦄");
    let ab = Sets::new().def("A=⦃x∣0<=x<=2⦄").def("B=⦃x∣x>=1⦄");
    ab.same_at("A∖B", "⦃x∣0<=x<1⦄", &[-1.0, 0.0, 0.5, 1.0, 2.0]);
    s.same("⦃x∣@exists(t,0,2) x=t^2⦄", "⦃x∣0<=x<=4⦄");
    let half = s.shape("⦃x∣0<x<=1⦄");
    assert!(sets::same_points(&half.holes, &[[0.0; 3]]) && sets::same_points(&half.ends, &[[0.0; 3], [1.0, 0.0, 0.0]]) && (half.solid - 1.0).abs() < 1e-3, "{half:?}");
    s.names("⦃($,$^2)∣0<=$<=1⦄", &["t", "s", "k"]);
    s.steady("⦃(k,k^2)∣k∈⦃0,1,2⦄⦄");
}

#[test]
#[should_panic(expected = "入らないはずの点が入る [\"1\"]")]
fn a_wrong_member_is_reported() {
    Sets::new().member("⦃x∣x^2<4⦄", &[0.0], &[1.0]);
}

#[test]
#[should_panic(expected = "破線の長さが違う")]
fn a_wrong_edge_is_reported() {
    Sets::new().same("⦃(x,y)∣x^2+y^2<1⦄", "⦃(x,y)∣x^2+y^2<4⦄");
}
