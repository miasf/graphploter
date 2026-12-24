//! 上限・下限の証拠の絵（文書 33 の TS1）。答えは手計算

#[path = "common/view.rs"]
mod view;

use graph_core::scene::{Role, Scene, Write};
use view::{points, Sheet};

fn sheet(rows: &[&str]) -> Sheet {
    let mut s = Sheet::new(rows).set("supev", true);
    s.view = [-4.0, 4.0, -2.0, 2.0, -4.0, 4.0];
    s
}

/// 最後の行に重ねた絵
fn drawn(rows: &[&str], eps: f64) -> Scene {
    sheet(rows).set("supeps", eps).over(rows.len() - 1)
}

fn notes(s: &Scene) -> String {
    s.notes.join("\n")
}

/// 役目の点の、横の座標
fn xs(s: &Scene, role: Role) -> Vec<f64> {
    s.points.iter().filter(|l| l.role == role).flat_map(points).map(|p| p[0]).filter(|v| v.is_finite()).collect()
}

fn has(s: &Scene, role: Role, x: f64) -> bool {
    xs(s, role).iter().any(|v| (v - x).abs() < 1e-9)
}

/// 帯（塗り）の横の範囲
fn strip(s: &Scene, name: &str) -> Option<(f64, f64)> {
    let l = s.fills.iter().find(|l| l.name.contains(name))?;
    let xs: Vec<f64> = points(l).iter().map(|p| p[0]).collect();
    Some((xs.iter().copied().fold(f64::INFINITY, f64::min), xs.iter().copied().fold(f64::NEG_INFINITY, f64::max)))
}

fn close(a: Option<(f64, f64)>, b: (f64, f64)) -> bool {
    a.is_some_and(|a| (a.0 - b.0).abs() < 1e-9 && (a.1 - b.1).abs() < 1e-9)
}

/// 絵の中身（層・札・つまみ・注）が同じか
fn same(a: &Scene, b: &Scene) -> bool {
    let layers = |s: &Scene| format!("{:?}{:?}{:?}{:?}{:?}", s.lines, s.points, s.fills, s.labels, s.handles);
    layers(a) == layers(b) && a.notes == b.notes
}

/// ⚙ を入れなければ、今までの点 1 つ。入れても、その点に重ねるだけで、種類の文は同じ（画面の ⚙ の項目が増減しないように）
#[test]
fn off_is_unchanged() {
    for (rows, name) in [(["S=⦃x∣0<=x<1⦄", "@supof(S)"], None), (["S=⦃x∣0<=x<1⦄", "b= @supof(S)"], Some("b"))] {
        let off = Sheet::new(&rows).read(1).unwrap();
        assert!(off.over.is_none() && !matches!(off.plot, graph_core::equation::Plot::Scene(_)));
        let on = sheet(&rows).read(1).unwrap();
        assert_eq!((on.kind, on.def.as_deref()), (off.kind, name));
        assert!(on.over.is_some() && on.plot.kind_label() == off.plot.kind_label());
        assert_eq!(on.used, off.used);
    }
}

/// [0, 1): 上限 1 は入らない（○）。上界の側 [1, 4]、帯 [0.75, 1]、例は 0.75 と 1 の間
#[test]
fn half_open_interval() {
    for row in ["@supof(S)", "b= @supof(S)", "@supof(⦃x∣0<=x<1⦄)", "@supof(⦃x∣x∈([0,1))⦄)", "@maxof(S)"] {
        let s = drawn(&["S=⦃x∣0<=x<1⦄", row], 0.25);
        assert!(has(&s, Role::Open, 1.0) && !has(&s, Role::Closed, 1.0) && has(&s, Role::Closed, 0.0), "{row}");
        assert!(close(strip(&s, "上界"), (1.0, 4.0)) && close(strip(&s, "ε"), (0.75, 1.0)), "{row}");
        let mark = xs(&s, Role::Result);
        assert!(mark.len() == 1 && 0.75 < mark[0] && mark[0] < 1.0, "{row} {mark:?}");
        let n = notes(&s);
        assert!(n.contains("どの要素も 1 以下（証明できた）"), "{row} {n}");
        assert!(n.contains("ε = 0.25 のとき、b − ε = 0.75 を超える要素の例: s = "), "{row} {n}");
        assert!(n.contains("どの ε > 0 でも見つかる（証明できた）ので、b はいちばん小さい上界"), "{row} {n}");
    }
}

/// 閉じた端は ●、b 自身が例になる。離れた最大 {3} だけの所でも
#[test]
fn attained_ends_are_filled() {
    let s = drawn(&["@supof(⦃x∣0<=x<=1⦄)"], 0.5);
    assert!(has(&s, Role::Closed, 1.0) && !has(&s, Role::Open, 1.0));
    assert!(notes(&s).contains("b は S の要素（●）") && notes(&s).contains("最大でもある"), "{}", notes(&s));
    let s = drawn(&["S=⦃x∣(0<x<1)∨(x=3)⦄", "@supof(S)"], 0.5);
    assert!(has(&s, Role::Closed, 3.0) && xs(&s, Role::Result).iter().all(|v| (*v - 3.0).abs() < 1e-9), "{:?}", notes(&s));
}

/// 下の側は左右が逆: (0, 2] の下限 0 は ○、下界の側 [−4, 0]、帯 [0, 0.5]
#[test]
fn lower_side_is_mirrored() {
    let s = drawn(&["S=⦃x∣0<x<=2⦄", "@infof(S)"], 0.5);
    assert!(has(&s, Role::Open, 0.0) && has(&s, Role::Closed, 2.0));
    assert!(close(strip(&s, "下界"), (-4.0, 0.0)) && close(strip(&s, "ε"), (0.0, 0.5)));
    let n = notes(&s);
    assert!(n.contains("どの要素も 0 以上（証明できた）") && n.contains("b + ε = 0.5 を下回る要素の例") && n.contains("いちばん大きい下界"), "{n}");
    let mark = xs(&s, Role::Result);
    assert!(mark.len() == 1 && 0.0 < mark[0] && mark[0] < 0.5, "{mark:?}");
}

/// 番号で並べた集合: 1 − 1/n > 1 − ε となる初めの番号は n > 1/ε
#[test]
fn numbered_elements() {
    for (eps, n, v) in [(0.5, 3, "2/3"), (0.3, 4, "0.75"), (0.2, 6, "5/6"), (0.1, 11, "10/11"), (0.01, 101, "100/101")] {
        for set in ["1-1/n∣n∈ℕ", "1-((1)/(n))∣n∈ℕ", "1-1/k∣k∈ℕ"] {
            let row = format!("@supof(⦃{set}⦄)");
            let s = drawn(&[&row], eps);
            let letter = if set.contains('k') { "k" } else { "n" };
            assert!(notes(&s).contains(&format!("例: s = {v}（{letter} = {n}）")), "{row} {eps}: {}", notes(&s));
            assert!(has(&s, Role::Open, 1.0));
        }
    }
    // 同じ名前のスライダーがあっても、番号は番号
    let s = sheet(&["@supof(⦃1-1/n∣n∈ℕ⦄)"]).param("n", 2.0).set("supeps", 0.3).over(0);
    assert!(notes(&s).contains("（n = 4）"), "{}", notes(&s));
    // (−1)^n (1 − 1/n) の下限 −1: −(1 − 1/n) < −0.9 は n > 10 の奇数から
    let s = drawn(&["@infof(⦃(-1)^n*(1-1/n)∣n∈ℕ⦄)"], 0.1);
    assert!(notes(&s).contains("s = −10/11（n = 11）"), "{}", notes(&s));
}

/// 有限集合は全部を比べる。b − ε を超えるもののうち、いちばん近いもの
#[test]
fn finite_sets() {
    let s = drawn(&["A=⦃1,3,2⦄", "@supof(A)"], 1.5);
    let n = notes(&s);
    assert!(has(&s, Role::Closed, 3.0) && n.contains("（全部の要素を比べた）") && n.contains("例: s = 2"), "{n}");
    // max{1, 3, 2} も同じ絵
    let (a, b) = (drawn(&["max (1,3,2)"], 1.5), drawn(&["@supof(⦃1,3,2⦄)"], 1.5));
    assert!(same(&a, &b), "{}", notes(&a));
    let s = drawn(&["@infof(⦃-1/2,1/3⦄)"], 0.1);
    assert!(notes(&s).contains("例: s = −0.5"), "{}", notes(&s));
}

/// 端が無理数: √2 は小数で外側へ丸めた数で確かめる
#[test]
fn irrational_end() {
    let root = 2f64.sqrt();
    for row in ["@supof(⦃x∣x^(2)<2⦄)", "@supof(⦃x∣(x∈ℚ)∧(x^(2)<2)⦄)"] {
        let s = drawn(&[row], 0.1);
        let n = notes(&s);
        assert!(has(&s, Role::Open, root) || xs(&s, Role::Open).iter().any(|v| (v - root).abs() < 1e-6), "{row} {:?}", xs(&s, Role::Open));
        assert!(n.contains("どの要素も 1.41421"), "{row} {n}");
        let mark = xs(&s, Role::Result);
        assert!(mark.iter().any(|v| root - 0.1 < *v && *v < root), "{row} {mark:?} {n}");
    }
    // 有理数だけの集合は、詰まっている所を薄い線で
    let s = drawn(&["@supof(⦃x∣(x∈ℚ)∧(x^(2)<2)⦄)"], 0.1);
    assert!(s.lines.iter().any(|l| l.role == Role::Faint) && notes(&s).contains("全部 S に入るわけではない"), "{}", notes(&s));
}

/// 上に有界でなければ、試す b を超える要素。どこへ動かしても見つかる
#[test]
fn unbounded_sets() {
    for (row, b, side) in [("@supof(⦃x∣x>=1⦄)", 2.5, 1.0), ("@supof(⦃x∣x>=1⦄)", -3.0, 1.0), ("@supof(⦃n^2∣n∈ℕ⦄)", 50.0, 1.0), ("@infof(⦃x∣x<3⦄)", -100.0, -1.0), ("@supof(ℤ)", 7.0, 1.0), ("@maxof(⦃x∣x>=1⦄)", 2.0, 1.0)] {
        let s = sheet(&[row]).set("supb", b).over(0);
        let n = notes(&s);
        assert!(n.contains("どの b にも、それを") && n.contains("（証明できた）"), "{row} {n}");
        let v: f64 = n.split("s = ").nth(1).unwrap().split(['（', '\n']).next().unwrap().replace('−', "-").parse().unwrap();
        assert!(side * (v - b) > 0.0, "{row} {n}");
        assert!(strip(&s, "界").is_none() && s.handles[0].write[0] == Write::Setting("supb".into()));
    }
    let s = sheet(&["@supof(⦃n^2∣n∈ℕ⦄)"]).set("supb", 50).over(0);
    assert!(notes(&s).contains("s = 64（n = 8）"), "{}", notes(&s));
}

/// 上限の値そのもの: 文の判定で決まらない集合も、番号の極限・閉包の形から決める。どれも前は「決められません」か誤り
#[test]
fn ends_from_limits_and_closures() {
    for (row, want) in [
        ("@supof(⦃n^2∣n∈ℕ⦄)", "sup S は無い（上に有界でない）"),
        ("@supof(⦃sqrt(n)∣n∈ℕ⦄)", "sup S は無い（上に有界でない）"),
        ("@supof(⦃2^n∣n∈ℕ⦄)", "sup S は無い（上に有界でない）"),
        ("@infof(⦃n^3∣n∈ℤ⦄)", "inf S は無い（下に有界でない）"),
        ("@supof(⦃n^3∣n∈ℤ⦄)", "sup S は無い（上に有界でない）"),
        ("@infof(⦃n^2∣n∈ℤ⦄)", "inf S = 0"),
        ("@supof(⦃(1+1/n)^n∣n∈ℕ⦄)", "sup S = e ≈ 2.718282"),
        ("@supof(⦃ln(n)/n∣n∈ℕ⦄)", "≈ 0.366204"),
        ("@supof(⦃(-1)^n/n∣n∈ℕ⦄)", "sup S = 0.5"),
        ("@supof(ℤ)", "sup S は無い（上に有界でない）"),
        ("@infof(ℕ)", "inf S = 1 · min S = 1"),
        ("@supof(ℚ)", "sup S は無い（上に有界でない）"),
        ("@supof(⦃x∣(x∈ℚ)∧(x^(2)<2)⦄)", "sup S = √2 ≈ 1.414214 · max S は無い"),
        ("@infof(⦃x∣(x∈ℚ)∧(x^(2)<2)⦄)", "inf S = −√2 ≈ −1.414214 · min S は無い"),
        ("@supof(ℚ∩[0,1])", "sup S = 1 · max S = 1"),
        ("@supof([0,1]∖ℚ)", "sup S = 1 · max S は無い"),
        ("@supof([0,1))", "sup S = 1 · max S は無い"),
        // 前は「max S = 1」。sin(1/x) < 1/x なので、1 は取られない
        ("@supof(⦃x*sin(1/x)∣x>0⦄)", "sup S = 1 · max S は無い"),
        ("@supof(⦃u∣(u∈ℚ)∧(e^u<5)⦄)", "sup S = ln 5 ≈ 1.609438 · max S は無い"),
        ("@supof(⦃u∣(u∈ℚ)∧(sqrt(u)<=3)⦄)", "sup S = 9 · max S = 9"),
    ] {
        let kind = Sheet::new(&[row]).kind(0);
        assert!(kind.contains(want), "{row}: {kind}");
    }
    // 前は、整数を数える上限の 40000 を上限と言っていた
    let kind = Sheet::new(&["@supof(⦃u∣(u∈ℤ)∧(sin(u)>1/2)⦄)"]).kind(0);
    assert!(kind.contains("sup S は決められません"), "{kind}");
    // 途中までの項から決めた値には、注が付く
    assert!(Sheet::new(&["@supof(⦃sin(n)/n∣n∈ℕ⦄)"]).kind(0).contains("の項と、番号 → ∞ の極限から"));
    // 番号の全部について証明できた値には、付かない（文書 33 の残りの組 2）
    assert!(!Sheet::new(&["@supof(⦃ln(n)/n∣n∈ℕ⦄)"]).kind(0).contains("極限から"));
}

/// 決められない集合: 有界でないとも、上限だとも言わない
#[test]
fn undecided_is_said_so() {
    let s = sheet(&["@supof(⦃u∣(u∈ℤ)∧(sin(u)>1/2)⦄)"]).over(0);
    let n = notes(&s);
    assert!(!n.contains("証明できた") && !n.contains("いちばん小さい上界") && n.contains("言えない"), "{n}");
    // 書いた b のあるときも、途中で止まった値を上限と言わない
    let text = "( @forall(s∈S) s<=b)∧( @forall({varepsilon}∈(0,∞)) @exists(s∈S) s>b- {varepsilon} )";
    let s = sheet(&["S=⦃u∣(u∈ℤ)∧(sin(u)>1/2)⦄", text]).param("b", 40000.0).over(1);
    let n = notes(&s);
    assert!(!n.contains("上限は") && !n.contains("いちばん小さい上界") && !n.contains("以下（証明できた）"), "{n}");
    let s = drawn(&["@supof(⦃sin(x)+x/9∣x∈[0,3]⦄)"], 0.1);
    let n = notes(&s);
    assert!(!n.contains("証明できた") || n.contains("以下（証明できた）"), "{n}");
}

/// 空集合: どの数も上界
#[test]
fn empty_set() {
    let s = drawn(&["@supof(⦃x∣x^(2)+1<0⦄)"], 0.5);
    assert!(notes(&s).contains("どの数も上界") && s.points.is_empty(), "{}", notes(&s));
}

/// 平面の集合・ほかの順序には使えないと言い、もとの点は残す
#[test]
fn only_on_the_number_line() {
    let s = drawn(&["S=⦃(x,y)∣x^(2)+y^(2)<=1⦄", "@supof(S)"], 0.5);
    assert!(notes(&s).contains("数直線の集合で使えます"));
}

/// 定義どおりの「上界の中の最小」は、sup と同じ絵（名前・向き・⇒ の書き方によらない）
#[test]
fn least_upper_bound_by_definition() {
    let want = drawn(&["S=⦃x∣0<=x<1⦄", "@supof(S)"], 0.3);
    for row in [
        "min ⦃b∣@forall(s∈S) s<=b⦄",
        "min ⦃b∣(b∈ℝ)∧(@forall(s∈S) s<=b)⦄",
        "min ⦃u∣@forall(t∈S) u>=t⦄",
        "min ⦃b∣@forall(s) (s∈S⇒s<=b)⦄",
        "@minof( @ub(S) )",
        "@infof(⦃b∣@forall(s∈S) s<=b⦄)",
    ] {
        let rows = ["S=⦃x∣0<=x<1⦄", row];
        let l = sheet(&rows).set("supeps", 0.3).read(1).unwrap_or_else(|e| panic!("{row}: {e}"));
        let s = l.over.unwrap_or_else(|| panic!("{row} に絵が無い: {}", l.kind));
        assert!(same(&s, &want), "{row}\n{}\n{}", notes(&s), notes(&want));
    }
    // 上界の集合に名前を付けても
    let s = drawn(&["S=⦃x∣0<=x<1⦄", "U=⦃b∣@forall(s∈S) s<=b⦄", "@minof(U)"], 0.3);
    assert!(same(&s, &want), "{}", notes(&s));
    // 下の側: 下界の中の最大
    let want = drawn(&["S=⦃x∣0<x<1⦄", "@infof(S)"], 0.3);
    let s = drawn(&["S=⦃x∣0<x<1⦄", "L=⦃b∣@forall(s∈S) b<=s⦄", "@maxof(L)"], 0.3);
    assert!(same(&s, &want), "{}", notes(&s));
    // 上界の集合の最大は、上限ではない
    let s = sheet(&["S=⦃x∣0<=x<1⦄", "U=⦃b∣@forall(s∈S) s<=b⦄", "@supof(U)"]).over(2);
    assert!(notes(&s).contains("どの b にも"), "{}", notes(&s));
}

/// 下に範囲・条件を書いた上限は、値の集合の上限と同じ絵
#[test]
fn ranges_below_the_sign() {
    for (row, set) in [
        ("@choicesup(n∈ℕ) ((n)/(n+1))", "@supof(⦃n/(n+1)∣n∈ℕ⦄)"),
        ("@sup(x; x^(2)<2) x", "@supof(⦃x∣x^(2)<2⦄)"),
        ("@sup(t∈(0,1)) t", "@supof(⦃t∣t∈(0,1)⦄)"),
        ("@max(t,0,1) (t-t^2)", "@supof(⦃t-t^2∣t∈[0,1]⦄)"),
        ("b= @inf(t∈(0,1)) t^2", "@infof(⦃t^2∣t∈(0,1)⦄)"),
    ] {
        let (a, b) = (drawn(&[row], 0.2), drawn(&[set], 0.2));
        assert!(same(&a, &b), "{row}\n{}\n--\n{}", notes(&a), notes(&b));
    }
}

/// 上限の定義の文。b が上限なら同じ絵、小さければ b を超える例、大きければ要素の無い ε
#[test]
fn definition_as_a_statement() {
    let set = "S=⦃x∣0<=x<1⦄";
    let want = drawn(&[set, "@supof(S)"], 0.25);
    for text in [
        "( @forall(s∈S) s<=b)∧( @forall({varepsilon}∈(0,∞)) @exists(s∈S) s>b- {varepsilon} )",
        "( @forall(s∈S) b>=s)∧( @forall({varepsilon}∈(0,∞)) @exists(t∈S) b-{varepsilon}<t )",
        "( @forall(s∈S) s<=b)∧( @forall(d∈(0,∞)) @exists(s∈S) s+d>b )",
        "@forall({varepsilon}∈(0,∞)) @exists(s∈S) b-{varepsilon}<s<=b",
    ] {
        let at = |b: f64, eps: f64| sheet(&[set, text]).param("b", b).set("supeps", eps);
        let one = at(1.0, 0.25);
        assert!(one.kind(1).contains("成り立つ"), "{text} {}", one.kind(1));
        assert!(same(&one.over(1), &want), "{text}\n{}\n--\n{}", notes(&one.over(1)), notes(&want));
        // b = 0.5 は上界でない
        let s = at(0.5, 0.25).over(1);
        assert!(notes(&s).contains("b = 0.5 は上界ではない") && xs(&s, Role::Warn).iter().any(|v| 0.5 < *v && *v < 1.0), "{text} {}", notes(&s));
        assert!(strip(&s, "上界").is_none());
        // b = 1.5 は上界だが、ε = 0.25 では要素が無く、ε = 1 ならある
        let s = at(1.5, 0.25).over(1);
        let n = notes(&s);
        assert!(n.contains("要素は無い（証明できた）") && n.contains("b は上界だが、上限ではない（上限は 1）") && n.contains("0.5 より小さく"), "{text} {n}");
        assert!(notes(&at(1.3, 0.25).over(1)).contains("ε を 0.3 より小さく"), "{text}");
        assert!(xs(&s, Role::Result).is_empty() && notes(&at(1.5, 1.0).over(1)).contains("例: s = "), "{text}");
    }
    // 番号の列でも。下限の定義も
    let text = "( @forall(n∈ℕ) b<=1/n)∧( @forall({varepsilon}∈(0,∞)) @exists(n∈ℕ) 1/n<b+{varepsilon} )";
    let s = sheet(&[text]).param("b", 0.0).set("supeps", 0.3).over(0);
    assert!(notes(&s).contains("s = 0.25（n = 4）") && has(&s, Role::Open, 0.0), "{}", notes(&s));
}

/// スライダーで動く集合。使ったスライダーに数える。空になる値でも誤りにならない
#[test]
fn sliders_move_the_set() {
    let s = sheet(&["S=⦃x∣0<x<a⦄", "@supof(S)"]).set("supeps", 0.5);
    for (a, open) in [(2.0, true), (3.0, true), (0.25, true)] {
        let l = s.clone().param("a", a);
        assert!(has(&l.over(1), Role::Open, a) == open, "{a}");
        assert!(l.read(1).unwrap().used_params.contains(&"a".to_string()));
    }
    assert!(notes(&s.clone().param("a", -1.0).over(1)).contains("空集合"));
}

/// つまみ: b − ε の点を左へ引くと ε が増える。ε が 0 以下・数でなければ既定
#[test]
fn handle_and_settings() {
    let s = drawn(&["@supof(⦃x∣0<=x<1⦄)"], 0.25);
    let Write::Slide { key, value, slope, .. } = &s.handles[0].write[0] else { panic!("{:?}", s.handles) };
    assert_eq!((key.as_str(), *value, slope[0], s.handles[0].at[0]), ("supeps", 0.25, -1.0, 0.75));
    for bad in ["-1", "0", "a"] {
        let s = sheet(&["@supof(⦃x∣0<=x<1⦄)"]).set("supeps", bad).over(0);
        assert!(close(strip(&s, "ε"), (0.5, 1.0)), "{bad}");
    }
}
