//! 同値関係と商の残り（文書 42 の ST7）: 商の元としての類・組を並べた関係の類・点の類・別の行で決めたはり合わせ・商の上の写像。
//! 答えは手計算。真と偽を対で。短い書き方と、定義のまま書いた行が同じ答えになることも見る

#[path = "common/sets.rs"]
mod sets;

use graph_core::equation::Plot;
use graph_core::scene::Scene;
use sets::Sets;

#[track_caller]
fn truths(s: &Sets, rows: &[(&str, bool)]) {
    for (row, v) in rows {
        let got = s.read(row).unwrap_or_else(|e| panic!("{row}: {e}"));
        let (yes, no) = (got.contains("（真）"), got.contains("（偽）"));
        assert!(yes != no && yes == *v, "{row}: {got}");
        assert!(!got.contains("1.000") && !got.contains("8192"), "{row}: {got}");
    }
}

#[track_caller]
fn says(s: &Sets, row: &str, words: &[&str]) {
    let got = s.read(row).unwrap_or_else(|e| panic!("{row}: {e}"));
    for w in words {
        assert!(got.contains(w), "{row}: {got} に {w} が無い");
    }
}

#[track_caller]
fn refuses(s: &Sets, row: &str, word: &str) {
    let e = s.error(row);
    assert!(e.contains(word), "{row}: {e}");
}

#[track_caller]
fn scene(s: &Sets, row: &str) -> Scene {
    match s.plot(row) {
        Ok(Plot::Scene(p)) => *p,
        other => panic!("{row}: 絵が無い {:?}", other.err()),
    }
}

/// X = {1, …, 6} と、n を法とする合同
fn six(n: u32) -> Sets {
    Sets::new().def("X=(⦃1,2,3,4,5,6⦄)").def(&format!("x∼y⇔mod((x)-(y),{n})=0"))
}

const PAIRS: &str = "R=(⦃(1,2),(2,1),(1,1),(2,2),(3,3)⦄)";
const LETTERS: &str = "R=(⦃(a,b),(b,a),(a,a),(b,b),(c,c)⦄)";
const SQUARE: &str = "X=⦃(x,y)∣(x,y)∈[0,1]×[0,1]⦄";

// ---------------------------------------------------------------------------
// 商の元としての類
// ---------------------------------------------------------------------------

#[test]
fn classes_belong_to_the_quotient() {
    truths(&six(3), &[
        ("@gauss(2) ∈X/(∼)", true),
        ("@class(2,∼) ∈X/(∼)", true),
        ("@gauss(2) ∉X/(∼)", false),
        ("@gauss(7) ∈X/(∼)", false),
        ("@class(7,∼) ∉X/(∼)", true),
        ("@gauss(1/2) ∈X/(∼)", false),
        ("@forall(a∈X) @gauss(a) ∈X/(∼)", true),
        ("@forall(a∈⦃1,7⦄) @gauss(a) ∈X/(∼)", false),
        ("@exists(a∈⦃1,7⦄) @gauss(a) ∉X/(∼)", true),
        ("@gauss(2) ∈X/(∼)∧ @gauss(8) ∈X/(∼)", false),
        // 定義のまま
        ("⦃r∣(r∈X)∧(2∼r)⦄ ∈X/(∼)", true),
        ("⦃2,5⦄∈X/(∼)", true),
        ("⦃2,4⦄∈X/(∼)", false),
        // 類を並べた商
        ("X/(∼)=⦃@gauss(1) , @gauss(2) , @gauss(3)⦄", true),
        ("X/(∼)=⦃@gauss(4) , @gauss(5) , @gauss(6)⦄", true),
        ("X/(∼)=⦃@gauss(1) , @gauss(2) , @gauss(5)⦄", false),
        ("X/(∼)=⦃[a]∣a∈X⦄", true),
    ]);
    says(&six(3), "@gauss(7) ∈X/(∼)", &["7 は X の元でない"]);
    // 法を変えると、類の組も変わる
    truths(&six(2), &[("X/(∼)=⦃@gauss(1) , @gauss(2)⦄", true), ("X/(∼)=⦃@gauss(1) , @gauss(3)⦄", false)]);
    // 名前・スライダー・ほかの台の名前
    truths(&six(3).def("Q=X/(∼)"), &[("@gauss(2) ∈Q", true), ("@gauss(9) ∈Q", false)]);
    let s = Sets::new().def("Y=(⦃0,3,5⦄)").def("a∼b⇔2∣a-b").slider("p", 3.0);
    truths(&s, &[("@gauss(p) ∈Y/(∼)", true), ("@gauss(p+1) ∈Y/(∼)", false)]);
    assert!(s.used_sliders("@gauss(p) ∈Y/(∼)").unwrap().contains(&"p".to_string()));
}

#[test]
fn infinite_carriers_and_points() {
    let s = Sets::new().def("x∼y⇔mod((x)-(y),3)=0");
    truths(&s, &[("@gauss(2) ∈ℤ/(∼)", true), ("@gauss(1/2) ∈ℤ/(∼)", false), ("@gauss(-7) ∈ℤ/(∼)", true)]);
    // 整数の上でだけ同値関係（実数の全体では、1/3 + 1/3 が偶数でないので反射しない）。台は ℤ なので、整除の計算で示せる
    let s = Sets::new().def("x∼y⇔mod(x+y,2)=0");
    truths(&s, &[("@gauss(3) ∈ℤ/(∼)", true), ("@gauss(1/2) ∈ℤ/(∼)", false)]);
    let e = Sets::new().def("x∼y⇔mod(x+y,3)=0").read("@gauss(3) ∈ℤ/(∼)");
    assert!(!e.as_ref().is_ok_and(|k| k.contains("（真）")), "{e:?}");
    let s = Sets::new().def("A=(⦃(1,1),(2,2),(1,2)⦄)").def("(a,b)∼(c,d)⇔a+d=b+c");
    truths(&s, &[("@gauss((1,1)) ∈A/(∼)", true), ("@gauss((3,3)) ∈A/(∼)", false), ("A/(∼)=⦃@gauss((1,1)) , @gauss((1,2))⦄", true), ("A/(∼)=⦃@gauss((1,1)) , @gauss((2,2))⦄", false)]);
}

/// 同値関係でなければ、商が決まらないと言う
#[test]
fn not_an_equivalence() {
    let s = Sets::new().def("X=(⦃1,2⦄)").def("x∼y⇔x<=y");
    refuses(&s, "@gauss(1) ∈X/(∼)", "対称律");
    refuses(&Sets::new().def("X=(⦃1,2,3⦄)").def("R=(⦃(1,2),(2,1),(1,1),(2,2)⦄)"), "@gauss(1) ∈X/R", "反射律");
    refuses(&six(3).def("x≈y⇔mod((x)-(y),2)=0"), "@class(1,≈) ∈X/(∼)", "違います");
}

/// 関係が 1 つだけの一覧の [2] の行。座標を使う [x] は床関数のまま
#[test]
fn a_bracket_alone() {
    let s = Sets::new().def("x∼y⇔mod((x)-(y),3)=0").slider("a", 2.0);
    says(&s, "[2]", &["同値類 [2]"]);
    says(&s, "[a]", &["同値類 [2]"]);
    for row in ["[x]", "y= @gauss(x)", "q(x)= @gauss(x)"] {
        assert_eq!(s.read(row), Sets::new().slider("a", 2.0).read(row), "{row}");
    }
    assert!(!Sets::new().read("[2]").unwrap().contains("同値類"));
    // 関係が 2 つなら、今までどおり
    assert!(!s.def("x≈y⇔mod((x)-(y),2)=0").read("[2]").unwrap().contains("同値類"));
}

// ---------------------------------------------------------------------------
// 組を並べた関係
// ---------------------------------------------------------------------------

#[test]
fn classes_of_listed_pairs() {
    let s = Sets::new().def(PAIRS);
    says(&s, "@class(1,R)", &["2 個: 1, 2", "同値類"]);
    says(&s, "@class(4,R)", &["空集合"]);
    truths(&s, &[
        ("@class(1,R) = @class(2,R)", true),
        ("@class(1,R) = @class(3,R)", false),
        ("@class(1,R) ≠ @class(3,R)", true),
        ("2∈ @class(1,R)", true),
        ("3∈ @class(1,R)", false),
        ("3∉ @class(1,R)", true),
        ("@class(1,R)∩@class(3,R)=∅", true),
        ("@class(1,R)∩@class(2,R)=∅", false),
        ("@class(1,R)∪@class(3,R)=⦃1,2,3⦄", true),
        ("@class(1,R)=⦃1,3⦄", false),
        // 定義のまま
        ("@class(1,R)=⦃r∣(1,r)∈R⦄", true),
        ("@class(1,R)=⦃r∣(3,r)∈R⦄", false),
        ("⦃r∣(1,r)∈R⦄=⦃r∣(2,r)∈R⦄", true),
        ("⦃r∣(1,r)∈R⦄=⦃r∣(3,r)∈R⦄", false),
    ]);
    says(&s, "⦃r∣(1,r)∈R⦄", &["2 個: 1, 2"]);
    says(&s, "⦃k∣(3,k)∈R⦄", &["1 個: 3"]);
    truths(&s.clone().def("X=(⦃1,2,3⦄)"), &[
        ("@forall(a∈X) @forall(b∈X) @class(a,R) = @class(b,R) ⇔(a,b)∈R", true),
        ("@forall(a∈X) @forall(b∈X) @class(a,R) = @class(b,R)", false),
        ("@forall(a∈X) a∈ @class(a,R)", true),
        ("@forall(a∈X) 1∈ @class(a,R)", false),
    ]);
    // スライダーの点
    truths(&s.clone().slider("a", 2.0), &[("@class(a,R) = @class(1,R)", true)]);
    truths(&s.slider("a", 3.0), &[("@class(a,R) = @class(1,R)", false)]);
}

/// 商の行があれば、下付きの無い [1] = [2] も
#[test]
fn without_a_subscript() {
    let s = Sets::new().def(PAIRS).def("X=(⦃1,2,3⦄)").def("X/R");
    truths(&s, &[("@gauss(1) = @gauss(2)", true), ("@gauss(1) = @gauss(3)", false), ("@gauss(1)∩@gauss(3)=∅", true), ("@gauss(1)=⦃1,2⦄", true), ("@gauss(3)=⦃1,2⦄", false)]);
    says(&s, "[3]", &["1 個: 3"]);
    // 商の行が無ければ、ガウス記号のまま
    truths(&Sets::new().def(PAIRS), &[("@gauss(1) = @gauss(2)", false), ("@gauss(1.5) = @gauss(1)", true)]);
}

#[test]
fn letters_and_points() {
    let s = Sets::new().def("X=(⦃a,b,c⦄)").def(LETTERS).def("X/R");
    says(&s, "@class(a,R)", &["2 個: a, b"]);
    truths(&s, &[
        ("@class(a,R) = @class(b,R)", true),
        ("@class(a,R) = @class(c,R)", false),
        ("@gauss(a) = @gauss(b)", true),
        ("@gauss(a) = @gauss(c)", false),
        ("@gauss(a)=⦃a,b⦄", true),
        ("@class(b,R)=⦃b,c⦄", false),
        ("@gauss(a) ∈X/R", true),
        ("@forall(x∈X) @gauss(x) ∈X/R", true),
        ("X/R=⦃@gauss(a) , @gauss(c)⦄", true),
        ("X/R=⦃@gauss(a) , @gauss(b)⦄", false),
    ]);
    for def in ["S=(⦃(1,1,2,2),(2,2,1,1),(1,1,1,1),(2,2,2,2),(3,3,3,3)⦄)", "S=(⦃((1,1),(2,2)),((2,2),(1,1)),((1,1),(1,1)),((2,2),(2,2)),((3,3),(3,3))⦄)"] {
        truths(&Sets::new().def(def), &[("@class((1,1),S) = @class((2,2),S)", true), ("@class((1,1),S) = @class((3,3),S)", false)]);
    }
}

/// 同値関係でない R は、そのまま集合として比べ、そう書く
#[test]
fn pairs_that_are_not_an_equivalence() {
    let s = Sets::new().def("R=(⦃(1,2),(3,2),(2,3)⦄)");
    truths(&s, &[("@class(1,R) = @class(3,R)", true), ("@class(1,R) = @class(2,R)", false)]);
    says(&s, "@class(1,R) = @class(3,R)", &["同値関係でない"]);
    assert!(!Sets::new().def(PAIRS).read("@class(1,R) = @class(2,R)").unwrap().contains("同値関係でない"));
}

// ---------------------------------------------------------------------------
// 点の類
// ---------------------------------------------------------------------------

#[test]
fn rational_differences() {
    let s = Sets::new().def("x∼y⇔x-y∈ℚ");
    truths(&s, &[
        ("@gauss(1/2) = @gauss(1/3)", true),
        ("@gauss(sqrt(2)) = @gauss(sqrt(2)+1/2)", true),
        ("@gauss(sqrt(2)) = @gauss(1/3)", false),
        ("@gauss(sqrt(2)) ≠ @gauss(sqrt(3))", true),
    ]);
    truths(&Sets::new().def("a∼b⇔a^(2)-b^(2)∈ℚ"), &[("@gauss(sqrt(2)) = @gauss(1)", true), ("@gauss(1+sqrt(2)) = @gauss(1)", false)]);
}

#[test]
fn classes_of_vectors() {
    for def in ["x∼y⇔(x=y∨x=-y)", "x∼y⇔x=±y", "a∼b⇔b=±a"] {
        let s = Sets::new().def(def).def("u=(1,2)").def("v=(-1,-2)").def("w=(2,1)");
        truths(&s, &[
            ("@gauss((1,0,0)) = @gauss((-1,0,0))", true),
            ("@gauss((1,0,0)) = @gauss((0,1,0))", false),
            ("@gauss((1,0,0)) ≠ @gauss((0,1,0))", true),
            ("@gauss(u) = @gauss(v)", true),
            ("@gauss(u) = @gauss(w)", false),
            ("@gauss(u) = @gauss(-u)", true),
            ("@class(u,∼) = @class(w,∼)", false),
            ("@gauss(u) = @gauss(v) = @gauss(-v)", true),
            ("@gauss(u) = @gauss(v) = @gauss(w)", false),
            ("@gauss(u)∩@gauss(w)=∅", true),
            ("@gauss(u)∩@gauss(v)=∅", false),
            ("(-1,-2)∈[(1,2)]", true),
            ("(2,1)∈[(1,2)]", false),
            ("@forall(u∈[-∞,∞]×[-∞,∞]×[-∞,∞]) @gauss(u) = @gauss(-u)", true),
            // 数の類
            ("@gauss(2) = @gauss(-2)", true),
            ("@gauss(2) = @gauss(3)", false),
        ]);
    }
}

#[test]
fn group_actions_and_kernels() {
    let s = Sets::new().def("x∼y⇔ @exists(k) k≠0∧x=ky");
    truths(&s, &[("@gauss((1,2)) = @gauss((2,4))", true), ("@gauss((1,2)) = @gauss((2,5))", false), ("@class((1,2,0),∼) = @class((-2,-4,0),∼)", true)]);
    // 正の数だけなら、反対向きは違う類
    let s = Sets::new().def("x∼y⇔ @exists(k) k>0∧x=ky");
    truths(&s, &[("@gauss((1,2)) = @gauss((2,4))", true), ("@gauss((1,2)) = @gauss((-1,-2))", false)]);
    truths(&Sets::new().def("x∼y⇔abs(x)=abs(y)"), &[("@gauss((3,4)) = @gauss((0,5))", true), ("@gauss((3,4)) = @gauss((0,6))", false)]);
    truths(&Sets::new().def("x∼y⇔x-y∈ℤ×ℤ"), &[("@gauss((1/2,0)) = @gauss((3/2,1))", true), ("@gauss((1/2,0)) = @gauss((3/2,1/2))", false)]);
}

/// 数では同値関係でも、点の上で言えない関係は断る。p ∼ q はそのまま答える
#[test]
fn no_grounds_on_points() {
    // 内積の符号: 数では同値関係、平面では推移しない（(1, 0)・(1, 2)・(−1, 1)）
    let s = Sets::new().def("x∼y⇔x*y>0");
    refuses(&s, "@gauss((1,2)) = @gauss((2,4))", "確かめられません");
    truths(&s, &[("(1,0)∼(1,2)", true), ("(1,0)∼(-1,1)", false)]);
    refuses(&Sets::new().def("x∼y⇔ @exists(k) x=ky"), "@gauss((1,2)) = @gauss((2,4))", "確かめられません");
    refuses(&Sets::new().def("x∼y⇔x=2y"), "@gauss((2,4)) = @gauss((1,2))", "同値関係ではない");
}

// ---------------------------------------------------------------------------
// 別の行で決めたはり合わせ
// ---------------------------------------------------------------------------

/// 名前の X と、別の行の ∼ は、1 行で書いた商と同じ
#[test]
fn gluings_on_their_own_rows() {
    let band = Sets::new().def("(0,t)∼(1,1-t)").def(SQUARE).def("X/(∼)");
    for row in ["X/(∼)", "[0,1]×[0,1]/(∼)", "X/((0,t)∼(1,1-t))"] {
        assert_eq!(band.read(row), Sets::new().read("[0,1]×[0,1]/((0,t)∼(1,1-t))"), "{row}");
    }
    says(&band, "X/(∼)", &["メビウスの帯"]);
    says(&band, "(0,t)∼(1,1-t)", &["はり合わせ"]);
    says(&Sets::new().def("(0,t)∼(1,t)").def("(s,0)∼(1-s,1)").def(SQUARE), "X/(∼)", &["クラインの壺"]);
    says(&Sets::new().def("(0,t)∼(1,t),(t,0)∼(t,1)").def("I=⦃x∣x∈([0,1])⦄"), "I×I/(∼)", &["トーラス"]);
    says(&Sets::new().def("(0,t)∼(1,t)").def("I=[0,1]"), "I^(2)/(∼)", &["円柱"]);
    says(&Sets::new().def("x∼-x"), "S^(2)/(∼)", &["射影平面"]);
    says(&Sets::new().def("x∼-x").def("X=S^( 2)").def("M=X/(∼)"), "M", &["射影平面"]);
}

/// 文字の無い p ∼ q は問い。宣言と取り違えない
#[test]
fn questions_about_glued_points() {
    let band = Sets::new().def("(0,t)∼(1,1-t)").def(SQUARE).def("X/(∼)").def("M=X/(∼)");
    truths(&band, &[
        ("(0,((1)/(3)))∼(1,((2)/(3)))", true),
        ("(0,((1)/(3)))∼(1,((1)/(3)))", false),
        ("(0,1/3)∼(0,1/3)", true),
        ("(1/2,1/3)∼(1/2,2/3)", false),
        ("@gauss((0,1/3)) ≠ @gauss((1,2/3))", false),
        ("@gauss((0,1/3)) ≠ @gauss((1,1/3))", true),
        ("@class((0,1/3),∼) ≠ @class((1,1/3),∼)", true),
        ("@class((0,1/3),M) ≠ @class((1,2/3),M)", false),
        ("(0,1/3)∼(1,2/3)∧(0,0)∼(1,1)", true),
        ("(0,1/3)∼(1,2/3)∧(0,0)∼(1,0)", false),
        ("(0,0)∼(1,0)∨(0,0)∼(1,1)", true),
    ]);
    for row in ["@gauss((0,1/3)) = @gauss((1,2/3))", "@class((0,1/3),M) = @class((1,2/3),M)"] {
        says(&band, row, &["同じ類"]);
    }
    for row in ["@gauss((0,1/3)) = @gauss((1,1/3))", "@class((0,1/3),M) = @class((1,1/3),M)"] {
        says(&band, row, &["違う類"]);
    }
    refuses(&band, "(2,1/3)∼(1,2/3)", "入っていません");
    refuses(&band, "@forall(t,0,1) (0,t)∼(1,1-t)", "値が決まっていない");
    // 角は、貼る相手をたどって 4 つとも同じ点
    truths(&Sets::new().def("(0,t)∼(1,t)").def("(s,0)∼(s,1)").def(SQUARE).def("X/(∼)"), &[("(0,0)∼(1,1)", true), ("(1/4,0)∼(1/4,1)", true), ("(1/4,0)∼(3/4,1)", false)]);
    let ball = Sets::new().def("x∼-x").def("S^(2)/(∼)");
    truths(&ball, &[("(1,0,0)∼(-1,0,0)", true), ("(1,0,0)∼(0,1,0)", false), ("(0,3/5,4/5)∼(0,-3/5,-4/5)", true)]);
    truths(&Sets::new().def("x∼-x").def("ℝ/(∼)"), &[("2∼-2", true), ("2∼-3", false)]);
}

/// スライダーだけの行は、今の値についての問い。宣言にはならない
#[test]
fn sliders_do_not_declare() {
    let s = |a: f64| Sets::new().def("(0,t)∼(1,1-t)").def(SQUARE).def("X/(∼)").slider("a", a);
    truths(&s(0.25), &[("(0,a)∼(1,1-a)", true), ("(0,a)∼(1,a)", false)]);
    truths(&s(0.5), &[("(0,a)∼(1,a)", true)]);
    says(&s(0.25), "(0,a)∼(1,a)", &["a はスライダー"]);
    assert!(s(0.25).used_sliders("(0,a)∼(1,a)").unwrap().contains(&"a".to_string()));
    // 円柱の宣言と読んでいれば (0, a) ∼ (1, a) は真になってしまう
    let only = Sets::new().def("(0,a)∼(1,a)").def(SQUARE).def("X/(∼)").slider("a", 0.25);
    refuses(&only, "X/(∼)", "スライダーの文字だけ");
    refuses(&only, "(0,a)∼(1,a)", "∼ を決める行がありません");
    refuses(&Sets::new().def("(0,1/3)∼(1,2/3)").def(SQUARE), "X/(∼)", "決める行がありません");
}

/// ⇔ で決めた ∼ から
#[test]
fn gluings_from_a_formula() {
    for def in ["x∼y⇔x=±y", "x∼y⇔(x=y∨x=-y)", "a∼b⇔(a-b=0∨a+b=0)", "x∼y⇔ @exists(k) k≠0∧x=ky"] {
        says(&Sets::new().def(def), "S^(2)/(∼)", &["射影平面"]);
    }
    for def in ["x∼y⇔x=±y", "x∼y⇔x^(2)=y^(2)", "x∼y⇔abs(x)=abs(y)"] {
        says(&Sets::new().def(def), "ℝ/(∼)", &["半直線"]);
    }
    says(&Sets::new().def("x∼y⇔x-y∈ℤ"), "ℝ/(∼)", &["周の長さ 1 の円"]);
    says(&Sets::new().def("x∼y⇔mod((x)-(y),3)=0"), "ℝ/∼", &["周の長さ 3 の円"]);
    says(&Sets::new().def("x∼y⇔x-y∈ℤ").def("X=[0,1]"), "X/(∼)", &["周の長さ 1 の円"]);
    says(&Sets::new().def("(a,b)∼(c,d)⇔(a-c∈ℤ∧b-d∈ℤ)"), "ℝ^(2)/(∼)", &["トーラス"]);
    says(&Sets::new().def("(a,b)∼(c,d)⇔a-c∈ℤ∧b=d"), "ℝ^(2)/(∼)", &["円柱"]);
    // 読み取れない形は、理由を言って断る
    for (def, row) in [("x∼y⇔x<=y", "ℝ/(∼)"), ("x∼y⇔ @exists(k) k>0∧x=ky", "S^(2)/(∼)"), ("x∼y⇔x^(2)=y^(2)", "S^(2)/(∼)"), ("x∼y⇔x=y", "S^(2)/(∼)")] {
        refuses(&Sets::new().def(def), row, "読み取れません");
    }
    refuses(&Sets::new().def("x∼y⇔x-y∈ℤ").def("X=[0,2]"), "X/(∼)", "読み取れません");
    // 差の集合が群の倍数でない
    refuses(&Sets::new().def("x∼y⇔x-y∈1+3ℤ"), "ℝ/(∼)", "読み取れません");
    refuses(&Sets::new().def("x∼y⇔x-y∈2ℤ∪3ℤ"), "ℝ/(∼)", "読み取れません");
}

/// 前からある読みは、そのまま
#[test]
fn old_readings_stay() {
    // 乱数の宣言・1 行で書いた商・名前つきの商
    let s = Sets::new().def("X∼N(0,1)");
    assert!(s.read("X").unwrap().contains("分布"));
    says(&s, "S^(2)/(p∼-p)", &["射影平面"]);
    let t = Sets::new().def("T=ℝ/ℤ");
    says(&t, "@class(1/2,T) = @class(3/2,T)", &["同じ類"]);
    truths(&t, &[("@class(1/2,T) ≠ @class(3/2,T)", false), ("@class(1/2,T) ≠ @class(1/3,T)", true)]);
    refuses(&Sets::new(), "x∼-x", "定義されていません");
}

// ---------------------------------------------------------------------------
// 商の写像と、商の上の写像
// ---------------------------------------------------------------------------

#[test]
fn the_projection() {
    let s = six(3).def("X/(∼)").def("q(x)= @gauss(x)");
    says(&s, "q(x)= @gauss(x)", &["商の写像 q", "6 個の元を 3 個の類へ"]);
    truths(&s, &[
        ("q(1)=q(4)", true),
        ("q(1)=q(5)", false),
        ("q(2)∈X/(∼)", true),
        ("q(7)∈X/(∼)", false),
        ("@forall(a∈X) @forall(b∈X) q(a)=q(b)⇔a∼b", true),
        ("@forall(a∈X) @forall(b∈X) q(a)=q(b)", false),
    ]);
    let s = Sets::new().def("X=(⦃a,b,c⦄)").def(LETTERS).def("X/R").def("p(x)= @class(x,R)");
    truths(&s, &[("p(a)=p(b)", true), ("p(a)=p(c)", false)]);
}

#[test]
fn maps_on_the_quotient() {
    let s = six(3).def("X/(∼)").def("f(x)=x^(2)").def("h(x)=mod(x^(2),3)");
    truths(&s, &[
        ("conj(f) ( @gauss(x) )=f(x)", false),
        ("g( @gauss(x) )=h(x)", true),
        ("g( @gauss(x) )= @gauss(x^(2))", true),
        ("g( @gauss(x) )= @gauss(floor(x/2))", false),
        ("g( @class(x,∼) )=mod(x,3)", true),
        ("g( @class(t,∼) )=t", false),
        // 定義のまま
        ("@forall(x∈X) @forall(y∈X) x∼y⇒f(x)=f(y)", false),
        ("@forall(x∈X) @forall(y∈X) x∼y⇒h(x)=h(y)", true),
    ]);
    // 反例は、手で確かめられる組: 1 ∼ 4 で 1² = 1、4² = 16
    says(&s, "conj(f) ( @gauss(x) )=f(x)", &["1 ∼ 4", "1 の値は 1", "4 の値は 16"]);
    let s = Sets::new().def("X=(⦃1,2,3⦄)").def(PAIRS).def("X/R");
    truths(&s, &[("g( @gauss(x) )=(x-1)(x-2)", true), ("g( @gauss(x) )=x-1", false)]);
}

#[test]
fn maps_on_infinite_quotients() {
    truths(&Sets::new().def("x∼y⇔mod((x)-(y),3)=0"), &[("g( @gauss(x) )= @gauss(x^(2)+1)", true), ("g( @gauss(x) )=x^(2)", false), ("g( @gauss(x) )= @gauss(2^(x))", false)]);
    truths(&Sets::new().def("x∼y⇔x-y∈ℤ"), &[
        ("g( @gauss(x) )= sin (2 pi x)", true),
        ("g( @gauss(x) )=x^(2)", false),
        ("g( @gauss(x) )= @gauss(2x)", true),
        ("g( @gauss(x) )= @gauss(((x)/(2)))", false),
    ]);
    // 差が 1, 4, 7, … の関係は、周期 4 と読まない: f(0) = 0 と f(1) = 1
    assert!(!Sets::new().def("x∼y⇔x-y∈1+3ℤ").read("g( @gauss(x) )= sin ( pi x/2)").is_ok_and(|k| k.contains("（真）")));
    truths(&Sets::new().def("x∼y⇔x=±y"), &[("g( @gauss(x) )=x^(2)", true), ("g( @gauss(x) )=x^(3)", false)]);
    truths(&Sets::new().def("(a,b)∼(c,d)⇔a+d=b+c"), &[("g( @gauss((a,b)) )=a-b", true), ("g( @gauss((a,b)) )=a+b", false)]);
}

/// 値は、代表元によらないときだけ
#[test]
fn values_on_the_quotient() {
    let s = six(3).def("X/(∼)").def("g( @gauss(x) )=mod(x,3)").def("h( @gauss(x) )=x^(2)").def("k( @gauss(x) )= @gauss(x^(2))");
    truths(&s, &[("g( @gauss(5) )=2", true), ("g( @gauss(5) )=1", false), ("g( @gauss(1) )=g( @gauss(4) )", true), ("k( @gauss(2) )= @gauss(1)", true), ("k( @gauss(2) )= @gauss(2)", false)]);
    refuses(&s, "h( @gauss(5) )", "代表元の選び方で値が変わる");
    refuses(&Sets::new().def("x∼y⇔x-y∈ℤ").def("g( @gauss(x) )=x^(2)"), "g( @gauss(1/4) )", "代表元の選び方で値が変わる");
}

/// 分割から決まる関係と、商から元の分割
#[test]
fn partitions_and_relations() {
    let from = |p: &str| Sets::new().def("X=(⦃1,2,3⦄)").def(p).def("x∼y⇔ @exists(A∈P) x∈A∧y∈A");
    let s = from("P=(⦃⦃1,2⦄,⦃3⦄⦄)");
    truths(&s, &[("1∼2", true), ("1∼3", false), ("X/(∼)=P", true), ("X/(∼)=⦃⦃1⦄,⦃2,3⦄⦄", false), ("@gauss(1) = @gauss(2)", true), ("@gauss(1) = @gauss(3)", false)]);
    says(&s, "X/(∼)", &["2 個の類"]);
    // 重なりのある集まり・覆わない集まりは、分割でない
    refuses(&from("P=(⦃⦃1,2⦄,⦃2,3⦄⦄)"), "X/(∼)", "推移律");
    refuses(&from("P=(⦃⦃1,2⦄⦄)"), "X/(∼)", "反射律");
    let s = Sets::new().def("X=(⦃a,b,c⦄)").def("P=(⦃⦃a,b⦄,⦃c⦄⦄)").def("x∼y⇔ @exists(A∈P) x∈A∧y∈A");
    truths(&s, &[("X/(∼)=P", true), ("@gauss(a) = @gauss(c)", false)]);
}

// ---------------------------------------------------------------------------
// 図
// ---------------------------------------------------------------------------

/// 押した元と関係のある元だけに線。点・囲み・字の場所と注の数は変わらない
#[test]
fn pressing_a_point_shows_its_relatives() {
    for (s, row, layout) in [
        (six(3), "X/(∼)", "lay=line"),
        (six(3), "X/(∼)", "lay=group"),
        (Sets::new().def("X=(⦃a,b,c⦄)").def(LETTERS), "X/R", ""),
    ] {
        let s = if layout.is_empty() { s } else { s.set(layout) };
        let before = scene(&s, row);
        let after = scene(&s.clone().set("pick=0"), row);
        let places = |p: &Scene| -> Vec<Vec<u64>> { p.points.iter().map(|l| l.points.iter().map(|v| if v.is_nan() { 0 } else { v.to_bits() }).collect()).collect() };
        assert_eq!(places(&before), places(&after), "{row}");
        assert_eq!(before.labels.iter().map(|l| l.at).collect::<Vec<_>>(), after.labels.iter().map(|l| l.at).collect::<Vec<_>>());
        assert_eq!(before.notes, after.notes);
        // 元 1（a）の類は 2 つなので、線は 1 本
        let ties = |p: &Scene| p.lines.iter().filter(|l| l.role == graph_core::scene::Role::Aux).map(|l| l.points.chunks(3).filter(|q| q[0].is_nan()).count()).sum::<usize>();
        assert_eq!(ties(&after), 1, "{row}");
        assert!(after.points[0].tags[0].contains(", "), "{:?}", after.points[0].tags);
    }
}

/// 文字の元は、類ごとに囲む。囲みは重ならず、元は自分の類の囲みの中だけ
#[test]
fn classes_are_circled() {
    let p = scene(&six(3).set("lay=group"), "X/(∼)");
    let rims: Vec<([f64; 2], f64)> = p
        .lines
        .iter()
        .map(|l| {
            let q: Vec<&[f64]> = l.points.chunks(3).collect();
            let half = q.len() / 2;
            let c = [(q[0][0] + q[half][0]) / 2.0, (q[0][1] + q[half][1]) / 2.0];
            (c, (q[0][0] - c[0]).hypot(q[0][1] - c[1]))
        })
        .collect();
    assert_eq!(rims.len(), 3);
    for (i, a) in rims.iter().enumerate() {
        for b in &rims[i + 1..] {
            assert!((a.0[0] - b.0[0]).hypot(a.0[1] - b.0[1]) > a.1 + b.1);
        }
    }
    for (k, l) in p.points.iter().enumerate() {
        for q in l.points.chunks(3).filter(|q| q[0].is_finite()) {
            for (j, r) in rims.iter().enumerate() {
                assert_eq!((q[0] - r.0[0]).hypot(q[1] - r.0[1]) < r.1, j == k);
            }
        }
    }
}
