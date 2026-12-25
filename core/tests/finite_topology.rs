//! 有限の位相 $(X,T)$（文書 42 の ST6）。答えは手計算。短い書き方と定義のままの行を対で、真と偽を同じ数だけ。

#[path = "common/sets.rs"]
mod sets;

use graph_core::equation::Plot;
use graph_core::scene::{Act, Role, Scene};
use sets::Sets;

fn new() -> Sets {
    Sets::new().set("line=true")
}

/// $X=\{1,2,3\}$ と、入れ子の開集合 $\varnothing\subset\{1\}\subset\{1,2\}\subset X$
fn chain() -> Sets {
    new().def("X=(⦃1,2,3⦄)").def("T=(⦃∅,⦃1⦄,⦃1,2⦄,X⦄)").def("A=(⦃2⦄)")
}

#[track_caller]
fn says(s: &Sets, row: &str, words: &[&str]) -> String {
    let got = s.read(row).unwrap_or_else(|e| panic!("{row}: {e}"));
    for w in words {
        assert!(got.contains(w), "{row}: {got} に {w} が無い");
    }
    assert!(!got.contains("8192") && !got.contains(".00"), "{row}: {got}");
    got
}

#[track_caller]
fn truths(s: &Sets, rows: &[(&str, bool)]) {
    for (row, v) in rows {
        let got = s.read(row).unwrap_or_else(|e| panic!("{row}: {e}"));
        assert!(got.contains(if *v { "（真）" } else { "（偽）" }), "{row}: {got}");
    }
}

#[track_caller]
fn refuses(s: &Sets, row: &str, words: &[&str]) {
    let e = s.error(row);
    for w in words {
        assert!(e.contains(w), "{row}: {e} に {w} が無い");
    }
}

#[track_caller]
fn scene(s: &Sets, row: &str) -> Scene {
    match s.plot(row) {
        Ok(Plot::Scene(p)) => *p,
        Ok(_) => panic!("{row}: 図が無い"),
        Err(e) => panic!("{row}: {e}"),
    }
}

#[track_caller]
fn notes(s: &Sets, row: &str, words: &[&str]) {
    let all = scene(s, row).notes.join("\n");
    for w in words {
        assert!(all.contains(w), "{row}: {all}\nに {w} が無い");
    }
}

// ---------------------------------------------------------------------------
// 1. 空間の行と公理
// ---------------------------------------------------------------------------

#[test]
fn a_space_from_named_rows() {
    for row in ["(X,T)", "S=(X,T)"] {
        says(&chain(), row, &["位相空間", "点 3 個・開集合 4 個"]);
        notes(&chain(), row, &["○ ∅ と全体が入る", "○ 2 つの和集合が入る", "○ 2 つの共通部分が入る"]);
    }
    // 名前・数・文字を変えて
    let s = new().def("Y=(⦃a,b⦄)").def("{T_Y}=(⦃∅,⦃a⦄,Y⦄)");
    says(&s, "(Y,{T_Y})", &["位相空間", "点 2 個・開集合 3 個"]);
    says(&new().def("M=(⦃0,5⦄)"), "(M,{cal_P} (M))", &["位相空間", "開集合 4 個"]);
}

#[test]
fn broken_axioms_are_named_one_by_one() {
    let of = |t: &str| new().def("X=(⦃1,2,3⦄)").def(&format!("O=(⦃{t}⦄)"));
    // 和集合が足りない
    let s = of("∅,⦃1⦄,⦃2⦄,X");
    notes(&s, "(X,O)", &["○ ∅ と全体が入る", "× 2 つの和集合が入る", "{1} ∪ {2} = {1, 2}", "○ 2 つの共通部分が入る", "足りない集合: {1, 2}"]);
    // 共通部分が足りない
    notes(&of("∅,⦃1,2⦄,⦃2,3⦄,X"), "(X,O)", &["○ 2 つの和集合が入る", "× 2 つの共通部分が入る", "{2} が入っていない"]);
    // ∅・全体が足りない
    notes(&of("⦃1⦄,X"), "(X,O)", &["× ∅ と全体が入る", "∅ が入っていない"]);
    notes(&of("∅,⦃1⦄"), "(X,O)", &["全体 {1, 2, 3} が入っていない"]);
    // 足りない集合は破線で、押すと O の行に足せる
    let p = scene(&s, "(X,O)");
    assert!(p.lines.iter().any(|l| l.role == Role::Warn && l.name.contains("{1, 2} が足りない")));
    assert_eq!(p.actions[0].what, Act::PutMember("O".into(), r"\left\{1,2\right\}".into()));
    // 条件で決めた族には足せない
    let p = scene(&new().def("X=(⦃1,2,3⦄)").def("O=⦃U∣(U∈{cal_P} (X))∧({count}(U)=1)⦄"), "(X,O)");
    assert!(!p.actions.iter().any(|a| matches!(a.what, Act::PutMember(..))));
}

#[test]
fn a_family_that_is_not_a_topology_is_refused() {
    let s = new().def("X=(⦃1,2,3⦄)").def("O=(⦃∅,⦃1⦄,⦃2⦄,X⦄)").def("A=(⦃2⦄)");
    refuses(&s, "@relcl(O) (A)", &["位相になっていません", "足りない集合: {1, 2}"]);
    refuses(&s.clone().def("(X,O)"), "conj(A)", &["位相になっていません"]);
    refuses(&s, "@forall(B∈{cal_P} (X)) B⊆ @relcl(O) (B)", &["位相になっていません"]);
    // 足せば読める
    says(&new().def("X=(⦃1,2,3⦄)").def("O=(⦃∅,⦃1⦄,⦃2⦄,⦃1,2⦄,X⦄)").def("A=(⦃2⦄)"), "@relcl(O) (A)", &["2 個: 2, 3"]);
    // 台に無い元の入った族・部分集合
    refuses(&new().def("X=(⦃1,2⦄)").def("O=(⦃∅,⦃7⦄,X⦄)"), "(X,O)", &["台に無い元 7"]);
    refuses(&chain(), "@relcl(T) (⦃5⦄)", &["台に無い元 5"]);
}

// ---------------------------------------------------------------------------
// 2. T の中の閉包など
// ---------------------------------------------------------------------------

#[test]
fn operations_inside_the_topology() {
    let s = chain();
    says(&s, "@relcl(T) (A)", &["有限集合（2 個: 2, 3）"]);
    says(&s, "@relint(T) (A)", &["空集合"]);
    says(&s, "@relint(T) (⦃1,3⦄)", &["有限集合（1 個: 1）"]);
    says(&s, "@relbd(T) (A)", &["2 個: 2, 3"]);
    says(&s, "@diff(T) A", &["2 個: 2, 3"]);
    says(&s, "@relext(T) (A)", &["1 個: 1"]);
    says(&s, "{der_T} (A)", &["1 個: 3"]);
    // 保存した行の波括弧
    says(&s, "@relcl(T) ((2,3))", &["2 個: 2, 3"]);
    says(&s, "@relcl(T) ( @fracpart(1) )", &["3 個: 1, 2, 3"]);
    // ほかの行・式で
    truths(&s, &[("3∈ @relcl(T) (A)", true), ("1∈ @relcl(T) (A)", false), ("@relcl(T) (A)=⦃2,3⦄", true), ("@relcl(T) (A)=⦃2⦄", false), ("@relint(T) (X∖A)⊆X∖A", true), ("@relcl(T) (⦃1⦄)⊆A", false)]);
    assert_eq!(s.mesh("abs( @relcl(T) (A))").values()[5], 2.0);
    assert_eq!(s.mesh("{count} ( @relcl(T) (⦃1⦄))+1").values()[5], 4.0);
    // 名前を付けて、順番を逆に書いても
    let s = chain().def("C= @relint(T) (B)").def("B= @relcl(T) (⦃1⦄)");
    says(&s, "C", &["3 個: 1, 2, 3"]);
    says(&s, "C∪⦃9⦄", &["4 個: 1, 2, 3, 9"]);
    says(&s, "@relcl(T) @relint(T) (⦃1,3⦄)", &["3 個: 1, 2, 3"]);
}

/// 添字の無い形は、空間の行が 1 つだけのとき
#[test]
fn without_an_index() {
    let s = chain().def("(X,T)");
    let inside = "(X, T) の中で読みました";
    for (row, want) in [("conj(A)", "2 個: 2, 3"), ("A^(°)", "空集合"), ("∂A", "2 個: 2, 3"), ("A'", "1 個: 3"), ("@cl(A∪⦃3⦄)", "2 個: 2, 3"), ("@interior (⦃1,2⦄)", "2 個: 1, 2"), ("∂⦃1⦄", "2 個: 2, 3")] {
        says(&s, row, &[want, inside]);
    }
    // 前の行が無ければ ℝ の中
    let r = says(&chain(), "conj(A)", &["1 個: 2"]);
    assert!(!r.contains("読みました"), "{r}");
    // ℝ の部分集合の行があれば、ℝ のままで、そう書く。添字を書けば T の中
    let both = s.clone().def("D=[0,1)");
    says(&both, "conj(A)", &["1 個: 2", "ℝ の中で読みました"]);
    says(&both, "conj(D)", &["[0, 1]"]);
    says(&both, "@relcl(T) (A)", &["2 個: 2, 3"]);
    // 台に入らない集合・空間の行が 2 つ
    let r = says(&s, "@cl(⦃7,8⦄)", &["2 個: 7, 8"]);
    assert!(!r.contains("読みました"), "{r}");
    says(&s.clone().def("O=(⦃∅,X⦄)").def("(X,O)"), "conj(A)", &["1 個: 2", "ℝ の中で読みました"]);
    // 数の共役・微分は、そのまま
    says(&s, "conj(2+3i)", &["点"]);
    // 台の名前の添字
    says(&s, "@relcl(X) (A)", &["2 個: 2, 3"]);
}

/// 短い書き方と、定義のまま書いた行が、X の部分集合の全部で同じ答え
#[test]
fn short_forms_match_their_definitions() {
    let families = ["∅,⦃1⦄,⦃1,2⦄,X", "∅,X", "∅,⦃1⦄,⦃2,3⦄,X", "∅,⦃2⦄,⦃1,2⦄,⦃2,3⦄,X", "∅,⦃1⦄,⦃2⦄,⦃1,2⦄,X"];
    let pairs = [
        ("@relcl(T)", "⦃x∣(x∈X)∧(@forall(U∈T) (x∈U⇒U∩B≠∅))⦄"),
        ("@relint(T)", "⦃x∣(x∈X)∧(@exists(U∈T) (x∈U∧U⊆B))⦄"),
        ("@relbd(T)", "⦃x∣(x∈X)∧(@forall(U∈T) (x∈U⇒(U∩B≠∅∧U∖B≠∅)))⦄"),
        ("@relext(T)", "⦃x∣(x∈X)∧(@exists(U∈T) (x∈U∧U∩B=∅))⦄"),
        ("{der_T}", "⦃x∣(x∈X)∧(@forall(U∈T) (x∈U⇒U∩(B∖⦃x⦄)≠∅))⦄"),
    ];
    for t in families {
        let s = new().def("X=(⦃1,2,3⦄)").def(&format!("T=(⦃{t}⦄)"));
        for (short, long) in pairs {
            truths(&s, &[(&format!("@forall(B∈{{cal_P}} (X)) {short} (B)={long}"), true)]);
            // 文字の無い行は、計算した有限集合（上とは別の道）
            for b in ["∅", "⦃1⦄", "⦃2⦄", "⦃3⦄", "⦃1,3⦄", "⦃2,3⦄", "X"] {
                let b = format!("B=({b})");
                let (one, two) = (s.clone().def(&b).read(&format!("{short} (B)")).unwrap(), s.clone().def(&b).read(long).unwrap());
                let list = |t: &str| if t.contains("空集合") { "∅".to_string() } else { t.split("（").nth(1).unwrap_or(t).to_string() };
                assert_eq!(list(&one), list(&two), "{t} {b} {short}");
            }
        }
        // ⋃・⋂ で書いた定義
        truths(&s, &[("@forall(B∈{cal_P} (X)) @relint(T) (B)=@cupof ⦃U∣(U∈T)∧(U⊆B)⦄", true), ("@forall(B∈{cal_P} (X)) @relcl(T) (B)=X∖ @relint(T) (X∖B)", true)]);
    }
}

/// 閉包の法則（T の中の全部の部分集合で）と、成り立たない式
#[test]
fn laws_of_closure() {
    let s = chain();
    let all = "@forall(M∈{cal_P} (X)) @forall(N∈{cal_P} (X))";
    truths(&s, &[
        ("@forall(M∈{cal_P} (X)) @relcl(T) ( @relcl(T) (M))= @relcl(T) (M)", true),
        ("@forall(M∈{cal_P} (X)) @relcl(T) (M)=M", false),
        (&format!("{all} @relcl(T) (M∪N)= @relcl(T) (M)∪ @relcl(T) (N)"), true),
        (&format!("{all} @relcl(T) (M∩N)= @relcl(T) (M)∩ @relcl(T) (N)"), false),
        ("@forall(M∈{cal_P} (X)) {der_T} (M)∪M= @relcl(T) (M)", true),
        ("@forall(M∈{cal_P} (X)) {der_T} (M)= @relcl(T) (M)", false),
        ("@forall(M∈{cal_P} (X)) (M∈T⇔ @relint(T) (M)=M)", true),
        ("@forall(M∈{cal_P} (X)) (M∈T⇔ @relcl(T) (M)=M)", false),
    ]);
    truths(&s.def("(X,T)"), &[("@forall(M∈{cal_P} (X)) conj(conj(M)) = conj(M)", true), ("@forall(M∈{cal_P} (X)) M^(°)=M", false)]);
}

#[test]
fn letters_work_the_same() {
    let s = new().def("X=(⦃a,b,c⦄)").def("T=(⦃∅,⦃a⦄,⦃a,b⦄,X⦄)").def("A=(⦃b⦄)").def("(X,T)");
    says(&s, "@relcl(T) (A)", &["2 個: b, c"]);
    says(&s, "conj(A)", &["2 個: b, c", "(X, T) の中で読みました"]);
    truths(&s, &[("c∈ conj(A)", true), ("a∈ conj(A)", false), ("@forall(x∈X) x∈ @relcl(T) (⦃x⦄)", true), ("@forall(x∈X) @relcl(T) (⦃x⦄)=⦃x⦄", false)]);
    notes(&s, "(X,T)", &["b の {a, b}", "b ≤ a", "閉包 {b, c}"]);
    // 図の点に名前が付き、名前を付けた行の文にも目印の数が出ない
    let p = scene(&s, "conj(A)");
    assert_eq!(p.labels.iter().map(|l| l.text.as_str()).collect::<Vec<_>>(), ["b", "c"]);
    for row in ["B=conj(A)", "@relcl(T) (A)", "⦃x∣(x∈X)∧(@forall(U∈T) (x∈U⇒U∩A≠∅))⦄"] {
        assert!(!s.mesh(row).kind().contains("8192"), "{row}: {}", s.mesh(row).kind());
    }
    // 空間の行が無ければ、文字の元の閉包は決まらない
    assert!(new().def("X=(⦃a,b,c⦄)").def("A=(⦃b⦄)").read("conj(A)").is_err());
    assert!(s.def("O=(⦃∅,X⦄)").def("(X,O)").read("conj(A)").is_err());
}

#[test]
fn sliders_are_followed() {
    let s = new().def("X=(⦃1,2,3⦄)").def("T=(⦃∅,⦃1⦄,⦃1,2⦄,X⦄)").def("A=(⦃n⦄)").def("(X,T)");
    for (n, want) in [(1.0, "3 個: 1, 2, 3"), (2.0, "2 個: 2, 3"), (3.0, "1 個: 3")] {
        let s = s.clone().slider("n", n);
        for row in ["@relcl(T) (A)", "conj(A)"] {
            says(&s, row, &[want]);
            assert!(s.used_sliders(row).unwrap().contains(&"n".to_string()));
            let used = s.used(row).unwrap();
            assert!(["A", "T", "X"].iter().all(|n| used.iter().any(|u| u == n)), "{used:?}");
        }
        // 名前を通しても
        assert!(s.clone().def("B= @relcl(T) (A)").used("B∪⦃9⦄").unwrap().contains(&"T".to_string()));
    }
}

// ---------------------------------------------------------------------------
// 3. 近傍・順序・分離・連結・作る位相
// ---------------------------------------------------------------------------

#[test]
fn neighborhoods_and_the_order() {
    let s = chain().def("(X,T)");
    notes(&s, "(X,T)", &["最小の開近傍: 1 の {1}、2 の {1, 2}、3 の {1, 2, 3}", "2 ≤ 1、3 ≤ 1、3 ≤ 2"]);
    says(&s, "@capof ⦃U∣(U∈T)∧(2∈U)⦄", &["2 個: 1, 2"]);
    // 順序の行: 短い書き方・添字つき・定義のまま
    for row in ["x<=y⇔x∈ @cl(⦃y⦄)", "x<=y⇔x∈ conj(@fracpart(y))", "x≼y⇔x∈ @relcl(T) ( @fracpart(y) )", "x<=y⇔ @forall(U∈T) (x∈U⇒y∈U)"] {
        let p = scene(&s, row);
        assert!(p.kind.contains("3 組"), "{row}: {}", p.kind);
        let list = p.notes.join("").replace('≼', "≤");
        assert!(list.contains("2 ≤ 1、3 ≤ 1、3 ≤ 2"), "{row}: {list}");
    }
    // 逆の向きなら、逆の組
    let p = scene(&s, "x<=y⇔y∈ @cl(⦃x⦄)");
    assert!(p.notes.join("").contains("1 ≤ 2、1 ≤ 3、2 ≤ 3"), "{:?}", p.notes);
}

/// 開集合が多い空間と、多すぎて断る空間
#[test]
fn large_spaces() {
    let s = new().def("X=(⦃1,2,3,4,5,6,7,8,9,10⦄)").def("D={cal_P} (X)");
    says(&s, "(X,D)", &["位相空間", "点 10 個・開集合 1024 個"]);
    says(&s, "@relcl(D) (⦃3,4⦄)", &["2 個: 3, 4"]);
    says(&s, "@relcl( {top_X} (⦃⦃1⦄⦄) ) (⦃1⦄)", &["10 個"]);
    refuses(&new().def("X=⦃k∣(k∈ℤ)∧(1<=k<=13)⦄"), "(X,{cal_P} (X))", &["計算が大きすぎます"]);
}

/// 性質と、定義のまま書いた行
#[test]
fn separation_and_connectedness() {
    let t0 = "@forall(x∈X) @forall(y∈X) (x≠y⇒ @exists(U∈T) (x∈U∧y∉U∨y∈U∧x∉U))";
    let t1 = "@forall(x∈X) @forall(y∈X) (x≠y⇒ @exists(U∈T) (x∈U∧y∉U))";
    let t2 = "@forall(x∈X) @forall(y∈X) (x≠y⇒ @exists(U∈T) @exists(V∈T) (x∈U∧y∈V∧U∩V=∅))";
    let split = "@exists(U∈T) @exists(V∈T) (U≠∅∧V≠∅∧U∩V=∅∧U∪V=X)";
    // 族・T₀・T₁・ハウスドルフ・連結
    for (t, want) in [
        ("∅,⦃1⦄,⦃1,2⦄,X", [true, false, false, true]),
        ("∅,X", [false, false, false, true]),
        ("∅,⦃1⦄,⦃2,3⦄,X", [false, false, false, false]),
        ("∅,⦃1⦄,⦃2⦄,⦃3⦄,⦃1,2⦄,⦃1,3⦄,⦃2,3⦄,X", [true, true, true, false]),
        ("∅,⦃1⦄,⦃2⦄,⦃1,2⦄,X", [true, false, false, true]),
    ] {
        let s = new().def("X=(⦃1,2,3⦄)").def(&format!("T=(⦃{t}⦄)"));
        let all = scene(&s, "(X,T)").notes;
        for (name, v) in ["T₀", "T₁", "ハウスドルフ", "連結"].iter().zip(want) {
            let mark = format!("{} {name}", if v { "○" } else { "×" });
            assert!(all.iter().any(|n| n.starts_with(&mark)), "{t}: {mark}: {all:?}");
        }
        truths(&s, &[(t0, want[0]), (t1, want[1]), (t2, want[2]), (split, !want[3])]);
        assert!(all.iter().any(|n| n.contains("○ コンパクト")));
    }
    notes(&new().def("X=(⦃1,2,3⦄)").def("T=(⦃∅,⦃1⦄,⦃2,3⦄,X⦄)"), "(X,T)", &["連結成分: {1}、{2, 3}"]);
}

#[test]
fn generated_subspace_and_product_topologies() {
    let s = new().def("X=(⦃1,2,3⦄)").def("B=(⦃⦃1,2⦄,⦃2,3⦄⦄)").def("Y=(⦃1,2⦄)").def("Z=(⦃0,1⦄)").def("U=(⦃∅,⦃1⦄,Z⦄)").def("V=(⦃∅,⦃1⦄,Y⦄)");
    // 準開基 {1,2},{2,3}: 共通部分 {2} も入る
    for row in ["{top_X} (B)", "{top}_(X)(B)", "O= {top_X} (B)"] {
        says(&s, row, &["5 個: ∅, {2}, {1, 2}, {2, 3}, {1, 2, 3}"]);
    }
    // 定義のまま: 有限個の共通部分を全部合わせたもの
    let long = "⦃@cupof C∣C⊆⦃@capof D∣(D⊆B)∧(D≠∅)⦄∪⦃X⦄⦄";
    says(&s, long, &["5 個: ∅, {2}, {1, 2}, {2, 3}, {1, 2, 3}"]);
    truths(&s, &[(&format!("{{top_X}} (B)={long}"), true), ("{top_X} (B)=B", false)]);
    // 部分空間
    says(&s, "⦃W∩Y∣W∈ {top_X} (B)⦄", &["3 個: ∅, {2}, {1, 2}"]);
    // 直積: {0,1} の Sierpinski どうしは、開集合 6 個
    let s = s.def("P= {top}_(Z×Y)( ⦃M×N∣M∈U,N∈V⦄ )");
    says(&s, "P", &["6 個"]);
    says(&s, "(Z×Y,P)", &["位相空間", "点 4 個・開集合 6 個"]);
    truths(&s, &[("⦃1⦄×⦃1⦄∈P", true), ("⦃0⦄×⦃1⦄∈P", false)]);
    says(&s, "@relcl(P) (⦃(1,1)⦄)", &["4 個"]);
}

// ---------------------------------------------------------------------------
// 4. 連続
// ---------------------------------------------------------------------------

#[test]
fn continuity_by_preimages() {
    let s = new().def("X=(⦃1,2,3⦄)").def("S=(⦃∅,⦃1⦄,⦃1,2⦄,X⦄)").def("T=(⦃∅,⦃3⦄,⦃2,3⦄,X⦄)").def("D={cal_P} (X)").def("f(x)=4-x").def("g(x)=x").def("h=(⦃(1,1),(2,1),(3,1)⦄)");
    truths(&s, &[
        ("f:(X,S)→(X,T)", true),
        ("f:(X,S)→(X,S)", false),
        ("g:(X,S)→(X,S)", true),
        ("g:(X,S)→(X,T)", false),
        ("g:(X,D)→(X,T)", true),
        ("g:(X,T)→(X,D)", false),
        ("h:(X,S)→(X,T)", true),
    ]);
    says(&s, "f:(X,S)→(X,S)", &["開集合 {1} の逆像 {3}"]);
    // 同相・連続な全単射だが同相でない・1 対 1 でない
    notes(&s, "f:(X,S)→(X,T)", &["同相写像", "1 ↦ 3"]);
    notes(&s, "g:(X,D)→(X,T)", &["逆写像は連続でない", "同相写像ではない"]);
    notes(&s, "h:(X,S)→(X,T)", &["1 対 1 でない", "h(1) = h(2) = 1"]);
    // 定義の行と同じ
    truths(&s, &[
        ("@forall(U∈T) f^(-1)(U)∈S", true),
        ("@forall(U∈S) f^(-1)(U)∈S", false),
        ("@forall(U∈T) g^(-1)(U)∈S", false),
        ("@forall(U∈T) h^(-1)(U)∈S", true),
        ("@forall(U∈T) g^(-1)(U)∈D", true),
        ("@forall(U∈D) g^(-1)(U)∈T", false),
    ]);
    // 名前の付いた空間・行き先が台の外
    let s = s.def("P=(X,S)").def("Q=(X,T)").def("k(x)=x+1");
    truths(&s, &[("f:P→Q", true), ("f:Q→Q", false)]);
    refuses(&s, "k:P→Q", &["k(3) = 4", "台 {1, 2, 3}"]);
    refuses(&s, "m:P→Q", &["値が決まっていません"]);
}

#[test]
fn preimages_in_a_finite_set() {
    let s = chain().def("(X,T)").def("f(x)=(x-2)^2").def("h=(⦃(1,2),(2,2),(3,1)⦄)");
    says(&s, "f^(-1)(⦃1⦄)", &["2 個: 1, 3"]);
    says(&s, "f^(-1)(⦃5⦄)", &["空集合"]);
    says(&s, "h^(-1)(A)", &["2 個: 1, 2"]);
    says(&s, "@relcl(T) (h^(-1)(⦃1⦄))", &["1 個: 3"]);
    truths(&s, &[("3∈h^(-1)(⦃1⦄)", true), ("1∈h^(-1)(⦃1⦄)", false)]);
    // 空間の行も族も無い一覧では、今までの道（数の逆像）
    says(&new().def("f(x)=x^2"), "f^(-1)([1,4])", &["像集合"]);
    // 写像の行が決めた定義域・保存した行の波括弧
    let m = new().def("X=(⦃1,2,3⦄)").def("Y=(⦃5,6⦄)").def("S=(⦃∅,⦃1⦄,X⦄)").def("U=(⦃∅,⦃5⦄,Y⦄)").def("g=(⦃(1,5),(2,6),(3,6)⦄)").def("f(x)=x+4").def("g:(X,S)→(Y,U)");
    says(&m, "g^(-1)(⦃6⦄)", &["2 個: 2, 3"]);
    truths(&m, &[("g:(X,S)→(Y,U)", true), ("@forall(V∈U) g^(-1)(V)∈S", true), ("@forall(V∈U) g^(-1)(V)=∅", false)]);
    says(&m.def("(X,S)"), "f^(-1)( @fracpart(5) )", &["1 個: 1"]);
    // 行き先の無い・2 つある点
    refuses(&chain().def("(X,T)").def("h=(⦃(1,2),(2,2)⦄)"), "h^(-1)(A)", &["3 の行き先がありません"]);
    refuses(&chain().def("(X,T)").def("h=(⦃(1,2),(1,3),(2,2),(3,1)⦄)"), "h^(-1)(A)", &["行き先が 2 個"]);
}

/// 開区間 (0,1) と空間 (X,T) は同じ形: 空間の行がある一覧でも、区間の間の写像は区間のまま
#[test]
fn an_interval_is_not_a_space() {
    let s = chain().def("(X,T)").def("f(x)=x+1");
    says(&s, "f:(0,1)→(1,2)", &["全単射"]);
    says(&new().def("f(x)=x^2"), "f:(0,1)→[0,2)", &["単射。全射でない"]);
}

// ---------------------------------------------------------------------------
// 5. 位相の全部
// ---------------------------------------------------------------------------

#[test]
fn all_topologies_are_counted() {
    for (x, n, kinds) in [("⦃7⦄", 1, 1), ("⦃1,2⦄", 4, 3), ("⦃p,q⦄", 4, 3), ("⦃1,2,3⦄", 29, 9), ("⦃0,1,2,5⦄", 355, 33)] {
        let s = new().def(&format!("X=({x})"));
        says(&s, "{Top} (X)", &[&format!("位相の全部（{n} 個）")]);
        notes(&s, "{Top} (X)", &[&format!("{kinds} 種類")]);
        assert_eq!(s.mesh("{count} {Top} (X)").values()[5], f64::from(n));
        assert_eq!(s.mesh("abs( {Top} (X))").values()[5], f64::from(n));
    }
    // 定義のまま数える
    let s = new().def("X=(⦃1,2,3⦄)");
    let long = "⦃T⊆ {cal_P} (X)∣∅∈T∧X∈T∧(@forall(P∈T) @forall(Q∈T) (P∪Q∈T∧P∩Q∈T))⦄";
    assert_eq!(s.mesh(&format!("{{count}} ({long})")).values()[5], 29.0);
    truths(&s, &[(&format!("{{Top}} (X)={long}"), true), ("⦃∅,⦃1⦄,X⦄∈ {Top} (X)", true), ("⦃∅,⦃1⦄,⦃2⦄,X⦄∈ {Top} (X)", false), ("⦃∅,⦃1⦄⦄∈ {Top} (X)", false)]);
    refuses(&new(), "{Top} (⦃1,2,3,4,5⦄)", &["2^30 個"]);
}

// ---------------------------------------------------------------------------
// 6. 図
// ---------------------------------------------------------------------------

#[test]
fn tapping_a_point_moves_it_in_and_out() {
    let s = chain();
    let p = scene(&s, "(X,T)");
    let dots = p.points.iter().find(|l| l.pick == "topflip~").expect("押せる点が無い");
    assert_eq!(dots.pieces.len(), 3);
    let spots = dots.points.clone();
    notes(&s, "(X,T)", &["A = {2}", "閉包 {2, 3}・内部 ∅・境界 {2, 3}・外部 {1}・導集合 {3}"]);
    // 1 を足し、2 を外す
    let t = s.clone().set("topflip=0 1");
    notes(&t, "(X,T)", &["A = {1}", "閉包 {1, 2, 3}・内部 {1}・境界 {2, 3}・外部 ∅・導集合 {2, 3}"]);
    let q = scene(&t, "(X,T)");
    assert_eq!(q.points.iter().find(|l| l.pick == "topflip~").unwrap().points, spots, "点の場所は動かない");
    assert_eq!((p.notes.len(), p.actions.len(), p.labels.len()), (q.notes.len(), q.actions.len(), q.labels.len()));
    assert!(q.labels.iter().any(|l| l.text == "1（内部）") && q.labels.iter().any(|l| l.text == "2（境界）"));
    // 囲みの図・描かない
    let sets = scene(&s.clone().set("draw=sets"), "(X,T)");
    assert!(sets.points.iter().all(|l| l.pick.is_empty()) && sets.lines.len() >= 4);
    assert!(scene(&s.set("draw=none"), "(X,T)").points.is_empty());
}
