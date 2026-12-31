//! 無限の直積・逆極限・商・コンパクトの残りの書き方。答えは手計算（真と偽を対で）。式は、画面が作る文（保存した行・新しく打った行）。

#[path = "common/sets.rs"]
mod sets;

use graph_core::equation::Plot;
use sets::Sets;

fn page(defs: &[&str]) -> Sets {
    defs.iter().fold(Sets::new().half(8.0), |s, d| s.def(d))
}

fn whole(s: &Sets, row: &str) -> String {
    match s.plot(row) {
        Ok(Plot::Scene(p)) => format!("{} ／ {}", s.read(row).unwrap_or_default(), p.notes.join(" ／ ")),
        Ok(_) => s.read(row).unwrap_or_default(),
        Err(e) => format!("誤り: {e}"),
    }
}

#[track_caller]
fn truths(s: &Sets, rows: &[(&str, bool)]) {
    for (row, v) in rows {
        let got = whole(s, row);
        assert!(got.starts_with(if *v { "成り立つ（真）" } else { "成り立たない（偽）" }), "{row}: {got}");
    }
}

#[track_caller]
fn says(s: &Sets, row: &str, words: &[&str]) {
    let got = whole(s, row);
    for w in words {
        assert!(got.contains(w), "{row}: {got} に {w} が無い");
    }
}

/// 決められない行は、真とも偽とも言わず、理由を書く
#[track_caller]
fn unsure(s: &Sets, rows: &[&str]) {
    for row in rows {
        let got = whole(s, row);
        assert!(got.contains("決められません") && !got.contains("（真）") && !got.contains("（偽）"), "{row}: {got}");
    }
}

// ---- 空の添字 ----

#[test]
fn empty_products_are_one_point() {
    for defs in [vec!["I=∅", "A_(i)=[0,i]"], vec!["I=∅", "A_(i)=([0,i])"], vec!["I=()", "A_(i)=[0,i]"], vec!["I=∅"]] {
        let s = page(&defs);
        says(&s, "@prodset(i; i∈I) A_(i)", &["1 点の集合", "空の組"]);
        truths(&s, &[("@prodset(i; i∈I) A_(i)=∅", false), ("@prodset(i; i∈I) A_(i)≠∅", true)]);
        assert_eq!(s.mesh("abs( @prodset(i; i∈I) A_(i))").values()[5], 1.0);
    }
    says(&page(&[]), "@prodset(j; j∈∅) B_(j)", &["1 点の集合"]);
    // 添字のあるとき: 族を並べた直積（[0,1]×[0,2] は面積 2）
    for a in ["A_(i)=[0,i]", "A_(i)=([0,i])"] {
        page(&["I=⦃1,2⦄", a]).same("@prodset(i; i∈I) A_(i)", "⦃(x,y)∣(x,y)∈[0,1]×[0,2]⦄");
    }
    // 数の積・和は、数のまま
    assert_eq!(page(&["J=∅"]).mesh("@prodset(j; j∈J) b_(j)").values()[5], 1.0);
    assert_eq!(page(&["J=∅", "B_(j)=j^(2)"]).mesh("@prodset(j; j∈J) B_(j)").values()[5], 1.0);
}

#[test]
fn empty_intersections_need_a_universe() {
    let s = page(&["I=∅", "X=⦃1,2,3⦄", "A_(i)=⦃1,i⦄"]);
    for row in ["@bigcap(i; i∈I) A_(i) (X の中で )", "@bigcap(i; i∈I) A_(i) in X", "X∩ @bigcap(i; i∈I) A_(i)"] {
        says(&s, row, &["X の全体"]);
        s.same(row, "⦃x∣x∈⦃1,2,3⦄⦄");
    }
    // 保存した行の区間
    let t = page(&["I=∅", "X=[0,1]", "A_(i)=[0,i]"]);
    t.same("X∩ @bigcap(i; i∈I) A_(i)", "⦃x∣0<=x<=1⦄");
    says(&s, "@bigcap(i; i∈I) A_(i)", &["決まりません"]);
    says(&s, "@bigcup(i; i∈I) A_(i)", &["空集合"]);
    // 定義の式: ∀ は条件が 1 つも無く、∃ は 1 つも無い
    says(&s, "⦃x∣(x∈X)∧(@forall(i∈I) x∈A_(i))⦄", &["1, 2, 3"]);
    says(&s, "⦃x∣(x∈X)∧(@exists(i∈I) x∈A_(i))⦄", &["空集合"]);
    // 添字のあるとき: A_1={1}・A_2={1,2}
    let s = page(&["I=⦃1,2⦄", "X=⦃1,2,3⦄", "A_(i)=⦃1,i⦄"]);
    says(&s, "⦃x∣(x∈X)∧(@forall(i∈I) x∈A_(i))⦄", &["1 個: 1"]);
    says(&s, "⦃x∣(x∈X)∧(@exists(i∈I) x∈A_(i))⦄", &["2 個: 1, 2"]);
}

/// 開集合を動く ∀U∈T は、族の番号でない（有限の位相の閉包の定義のまま）
#[test]
fn open_sets_are_not_indices() {
    let s = page(&["X=⦃1,2,3⦄", "T=⦃∅,⦃1⦄,⦃1,2⦄,X⦄", "A=⦃2⦄", "(X,T)"]);
    truths(&s, &[("@relcl(T) (A)= ⦃x∣(x∈X)∧(@forall(U∈T) x∈U⇒U∩A≠∅)⦄", true), ("@relcl(T) (A)= ⦃x∣(x∈X)∧(@exists(U∈T) x∈U∧U∩A≠∅)⦄", false)]);
}

// ---- コンパクト・開・閉 ----

#[test]
fn compact_sets_on_the_line() {
    // 新しく打った行と、保存した行
    for u in ["U=(0,1)", "U=⦃x∣x∈((0,1))⦄"] {
        let s = page(&[u, "K=[0,1]", "L=⦃x∣x∈([0,1])⦄"]);
        truths(&s, &[
            ("ℝ∖U はコンパクト", false),
            ("ℝ∖((-∞,0)∪(1,∞)) はコンパクト", true),
            ("U はコンパクト", false),
            ("U isnotcompact", true),
            ("K はコンパクト", true),
            ("L iscompact", true),
            ("K はコンパクトでない", false),
            ("ℝ∖U は閉集合", true),
            ("ℝ∖U は開集合", false),
            ("U は開集合", true),
            ("[0,1]∪[2,3] はコンパクト", true),
            ("[0,1]∪[2,3) はコンパクト", false),
            ("[0,∞) は有界", false),
            ("[0,∞) は閉集合", true),
            ("[0,1]∪[2,3] は連結", false),
            ("[0,1]∪[1,3] は連結", true),
            ("ℝ は開かつ閉", true),
            ("∅ はコンパクト", true),
            ("ℤ は閉集合", true),
            ("ℤ はコンパクト", false),
            ("ℚ は閉集合", false),
            ("⦃1,2,3⦄ はコンパクト", true),
            ("⦃x∣x^(2)<=2⦄ はコンパクト", true),
            ("⦃x∣x^(2)<2⦄ はコンパクト", false),
        ]);
    }
    says(&page(&["U=(0,1)"]), "ℝ∖U はコンパクト", &["有界でない", "閉"]);
    // 微分形式の「閉じている」は、集合の話でない
    says(&page(&["{omega}=2x dx+2y dy"]), "{omega} は閉じている", &["（真）", "dω"]);
}

#[test]
fn sequences_of_points_are_compact_with_their_limit() {
    let s = page(&[]);
    truths(&s, &[
        ("⦃((1)/(n))∣n∈ℕ⦄ はコンパクト", false),
        ("⦃((1)/(n))∣n∈ℕ⦄ ∪⦃0⦄ はコンパクト", true),
        ("⦃((1)/(n))∣n∈ℕ⦄ は有界", true),
        ("⦃n^(2)∣n∈ℕ⦄ は有界", false),
        ("⦃((1)/(n))∣n∈ℕ⦄ は連結", false),
    ]);
    // 抜けている集まる先は 1（0 は入っている）
    says(&s, "⦃((1)/(n))∣n∈ℕ⦄∪⦃1+((1)/(n))∣n∈ℕ⦄∪⦃0⦄ は閉集合", &["（真）"]);
    says(&s, "⦃((1)/(n))∣n∈ℕ⦄∪⦃3+((1)/(n))∣n∈ℕ⦄∪⦃0⦄ は閉集合", &["（偽）", "閉でない（3 は"]);
}

#[test]
fn compact_sets_in_the_plane() {
    let s = page(&[]);
    truths(&s, &[
        ("⦃(x,y)∣x^(2)+y^(2)<=1⦄ はコンパクト", true),
        ("⦃(x,y)∣x^(2)+y^(2)<1⦄ はコンパクト", false),
        ("⦃(x,y)∣x^(2)+y^(2)<1⦄ は開集合", true),
        ("[0,1]×[0,1] iscompact", true),
        ("[0,1]×[0,1) iscompact", false),
        ("⦃(x,y)∣xy=1⦄ は閉集合", true),
        // 双曲線は閉だが、いくらでも遠くに点がある
        ("⦃(x,y)∣xy=1⦄ はコンパクト", false),
        // 次数の高い条件の有界は、文の判定で
        ("⦃(x,y)∣x^(4)+y^(4)<=1⦄ はコンパクト", true),
        ("⦃(x,y)∣x^(2)-y^(4)<=1⦄ はコンパクト", false),
    ]);
    // 定義の式 S̄=S・S°=S（前は、横線を複素共役と読んで、開いた円板でも真と言っていた）
    let t = page(&["S=⦃(x,y)∣x^(2)+y^(2)<1⦄", "D=⦃(x,y)∣x^(2)+y^(2)<=1⦄"]);
    truths(&t, &[("conj(S)=S", false), ("conj(D)=D", true), ("conj(S)≠S", true), ("S^(°)=S", true), ("D^(°)=D", false)]);
    // 開と閉の条件が混ざる
    unsure(&s, &["⦃(x,y)∣x>0∧y>=0⦄ は開集合"]);
}

/// 点とも読める S=(0,1) の内部
#[test]
fn interiors_of_named_intervals() {
    truths(&page(&["S=(0,1)"]), &[("S^(°)=S", true)]);
    truths(&page(&["S=[0,1]"]), &[("S^(°)=S", false), ("S^(°)=(0,1)", true)]);
    let s = page(&["A=[0,1]", "B=[1,2]"]);
    truths(&s, &[("(A∪B)^(°)=A^(°)∪B^(°)", false), ("(A∩B)^(°)=A^(°)∩B^(°)", true)]);
}

#[test]
fn closures_of_intersections() {
    truths(&page(&["A=(0,1)", "B=(1,2)"]), &[("@cl(A∩B)=conj(A)∩conj(B)", false), ("@cl(A∪B)=conj(A)∪conj(B)", true), ("@cl(A∩B)⊆conj(A)∩conj(B)", true)]);
    says(&page(&["A=(0,1)", "B=(1,2)"]), "@cl(A∩B)=conj(A)∩conj(B)", &["1 は右にあって左にありません"]);
}

// ---- 逆極限 ----

#[test]
fn inverse_limits_of_residues() {
    let s = page(&[]);
    truths(&s, &[
        ("(1,1,1,1,…)∈ @invlim(n) ℤ/2^(n)ℤ", true),
        ("(1,3,7,15,…)∈ @invlim(n) ℤ/2^(n)ℤ", true),
        ("(1,3,7,15,…)∈ @invlim(n) ℤ/3^(n)ℤ", false),
        ("(1,2,3,…)∈ @invlim(n) ℤ/2^(n)ℤ", false),
        // 定義の式で書いた逆極限
        ("(1,1,1,1,…)∈⦃(x_(n))∣((x_(n))∈@prod(n,1,∞) ℤ/2^(n)ℤ)∧(mod((x_(n+1))-(x_(n)),2^(n))=0)⦄", true),
        ("(1,2,3,…)∈⦃(x_(n))∣((x_(n))∈@prod(n,1,∞) ℤ/2^(n)ℤ)∧(mod((x_(n+1))-(x_(n)),2^(n))=0)⦄", false),
    ]);
    says(&s, "(1,2,3,…)∈ @invlim(n) ℤ/2^(n)ℤ", &["元の条件", "割れること"]);
    // 規則の決まらない「…」
    unsure(&s, &["(1,3,3,11,…)∈ @invlim(n) ℤ/2^(n)ℤ", "@invlim(n) ℤ/nℤ"]);
    says(&page(&["X_(n)=ℤ/2^(n)ℤ"]), "@invlim(n) X_(n)", &["逆極限 lim ℤ/2ⁿℤ"]);
}

#[test]
fn inverse_limits_of_shrinking_intervals() {
    // 閉じた端は残る（{0}）・開いた端の 0 はどの区間にも入らない（∅）・[0,1]
    for (def, words) in [("X_(n)=[0,1/n]", "1 点"), ("X_(n)=([0,((1)/(n))])", "1 点"), ("X_(n)=[0,1/n)", "1 点"), ("X_(n)=(0,((1)/(n)))", "空集合"), ("X_(n)=([0,1+((1)/(n))])", "[0, 1] と同じ集まり"), ("X_(n)=([n,∞))", "空集合")] {
        says(&page(&[def]), "@invlim(n) X_(n)", &[words, "xₙ₊₁"]);
    }
    let s = page(&["X_(n)=([0,((1)/(n))])"]);
    truths(&s, &[("(0,0,0,…)∈ @invlim(n) X_(n)", true), ("(1,0,0,…)∈ @invlim(n) X_(n)", false), ("(1,1,1,…)∈ @invlim(n) X_(n)", false)]);
    says(&s, "⦃(x_(n))∣((x_(n))∈@prod(n,1,∞) X_(n))∧(x_(n+1)=x_(n))⦄", &["1 点"]);
    // 広がる族は、包含の向きが逆
    unsure(&page(&["X_(n)=([0,n])"]), &["@invlim(n) X_(n)"]);
}

// ---- 直積の部分集合 ----

const CANTOR: &str = "X= @prodsets(n;1) ⦃0,1⦄";

#[test]
fn subsets_of_the_cantor_space() {
    let s = page(&[CANTOR, "A= ⦃x∣(x∈X)∧(x_1=1)⦄", "B= ⦃x∣(x∈X)∧(@forall(n∈ℤ) x_(n)=0)⦄"]);
    truths(&s, &[
        ("A は開集合", true),
        ("A は閉集合", true),
        ("A は開かつ閉", true),
        ("A は閉集合でない", false),
        ("B は開集合", false),
        ("B は閉集合", true),
        ("B は箱の位相で開", true),
        ("B は箱の位相で閉", true),
        ("⦃x∣(x∈X)∧(@forall(n∈ℤ) x_(n)=0)⦄ ∈ {cal_T}_(box)", true),
        ("⦃x∣(x∈X)∧(@forall(n∈ℤ) x_(n)=0)⦄ ∈ {cal_T}_(prod)", false),
        ("A ∈ {cal_T}_(prod)", true),
        ("X はコンパクト", true),
        ("X は箱の位相でコンパクト", false),
        ("A はコンパクト", true),
        ("(1,0,0,…)∈A", true),
        ("(0,1,1,…)∈A", false),
        ("(0,0,0,…)∈B", true),
        ("(0,1,0,0,…)∈B", false),
    ]);
    says(&s, "⦃x∣(x∈X)∧(x_1=1)⦄", &["直積の位相でも箱の位相でも開かつ閉"]);
    says(&s, "B= ⦃x∣(x∈X)∧(@forall(n∈ℤ) x_(n)=0)⦄", &["直積の位相で閉（開でない）・箱の位相で開かつ閉"]);
    // 空間の定義の行と、その名前だけの行
    for def in [CANTOR, "X=⦃0,1⦄^(ℕ)", "X=(⦃0,1⦄^(ℕ))"] {
        says(&page(&[]), def, &["X の定義", "可算個の直積 ∏ {0, 1}"]);
        says(&page(&[def]), "X", &["可算個の直積 ∏ {0, 1}"]);
    }
    // 空間を書かない {x ∣ …}: 一覧の直積の点
    for (row, words) in [("⦃x∣x_1=1⦄", "でも開かつ閉"), ("⦃x∣@forall(n∈ℤ) x_(n)=0⦄", "直積の位相で閉（開でない）")] {
        says(&page(&["@prodsets(n;1) ⦃0,1⦄"]), row, &[words, "一覧にある直積"]);
    }
    // 直積の無い一覧では、今までの読み方のまま
    assert!(!whole(&page(&[]), "⦃x∣x_1=1⦄").contains("位相"));
}

/// 実数の列の空間: 1 つの座標の開区間は開・限りなく多くの開区間は箱でだけ開
#[test]
fn subsets_of_the_real_sequences() {
    let s = page(&[]);
    let of = |c: &str| format!("⦃x∣(x∈ℝ^(ℕ))∧({c})⦄");
    for (c, words) in [
        ("x_1∈(0,1)", "でも開（閉でない）"),
        ("x_1>=0", "でも閉（開でない）"),
        ("(x_1>0)∧(x_2>0)", "でも開（閉でない）"),
        // {x₁ > 0} ∪ {x₂ ≥ 1}: (0,1) は境で入る・(0,0) は入らない
        ("(x_1>0)∨(x_2>=1)", "でも開でも閉でもない"),
        ("(x_1>0)∨(x_1<=0)", "でも開かつ閉"),
        ("@forall(n∈ℕ) abs(x_(n))<1", "直積の位相で開でも閉でもない・箱の位相で開（閉でない）"),
        ("@forall(n∈ℕ) x_(n)>=0", "でも閉（開でない）"),
        ("@exists(n∈ℕ) x_(n)>0", "でも開（閉でない）"),
        // 補集合は ∏(0,∞)…: ∃ x_n ≤ 0 は、箱では閉・直積では閉でも開でもない
        ("@exists(n∈ℕ) x_(n)<=0", "直積の位相で開でも閉でもない・箱の位相で閉（開でない）"),
        ("@forall(n∈ℕ) x_(n+1)=x_(n)", "閉（開かは決められない）"),
        ("(x_1>1)∧(x_1<0)", "空集合"),
    ] {
        says(&s, &of(c), &[words]);
    }
    truths(&s, &[
        ("ℝ^(ℕ) はコンパクト", false),
        ("⦃x∣(x∈[0,1]^(ℕ))∧(@forall(n∈ℕ) x_(n)<=1/2)⦄ はコンパクト", true),
        ("⦃x∣(x∈[0,1]^(ℕ))∧(@forall(n∈ℕ) x_(n)<1/2)⦄ はコンパクト", false),
        ("⦃x∣(x∈[0,1]^(ℕ))∧(@forall(n∈ℕ) x_(n)<=1/2)⦄ は箱の位相でコンパクト", false),
        ("⦃x∣(x∈[0,1]^(ℕ))∧(@forall(n∈ℕ) x_(n)=0)⦄ は箱の位相でコンパクト", true),
        ("⦃x∣(x∈ℕ^(ℕ))∧(x_2>=3)⦄ は開かつ閉", true),
    ]);
    // 級数の条件は読まない
    unsure(&s, &["⦃x∣(x∈ℝ^(ℕ))∧(@sum(n,1,∞) x_(n)^(2)<1)⦄"]);
}

// ---- 数列の列の収束 ----

#[test]
fn convergence_of_sequences_of_sequences() {
    let s = page(&["x^((n))=(((1)/(n)),((1)/(n)),…)"]);
    truths(&s, &[
        ("@tends((x^((n))),(0))", true),
        ("@tends((x^((n))),((0,0,…)))", true),
        ("@tends((x^((n))),((1,1,…)))", false),
        ("@tends((x^((n))),((0,0,…) in ℝ^(ℕ)))", true),
        ("@tends((x^((n))),(0 ( box )))", false),
        ("@lim(n,∞) x^((n))=(0,0,…)", true),
        ("x^((n)) は収束する", true),
        ("x^((n)) は箱の位相で収束する", false),
        ("x^((n)) は箱の位相で収束しない", true),
        ("x^((n)) convergesintheboxtopology", false),
        ("x^((n)) は 0 に収束する", true),
    ]);
    for def in ["x^((n))=(1/n,1/n,…)", "x^((n))=(1/n,1/n,…) in ℝ^(ℕ)", "y^((m))=(1/m,1/m,…)"] {
        says(&s, def, &["直積の位相で (0, 0, 0, …) に収束・箱の位相では収束しない"]);
    }
}

#[test]
fn limits_coordinate_by_coordinate() {
    let s = page(&[]);
    for (def, words) in [
        // 動く座標が 1 つだけなら、箱の位相でも収束
        ("x^((n))=(1/n,0,0,…)", "箱の位相でも収束"),
        ("x^((n))=(1/n,1/n^(2),1/n^(3),…)", "箱の位相では収束しない"),
        ("x^((n))=(1/n,2/n,3/n,…)", "箱の位相では収束しない"),
        ("x^((n))=(1/2^(n),1/2^(n),…)", "箱の位相では収束しない"),
        ("x^((n))=(n,0,0,…)", "収束しない（直積の位相でも、箱の位相でも）"),
        ("x^((n))=((-1)^(n),0,0,…)", "収束しない（直積の位相でも、箱の位相でも）"),
        ("x^((n))=(2,2,2,…)", "直積の位相で (2, 2, 2, …) に収束・箱の位相でも収束"),
        // n 番の座標だけが 1 の列
        ("x^((n))=(0,…,0,1,0,…)", "直積の位相で (0, 0, 0, …) に収束・箱の位相では収束しない"),
    ] {
        says(&s, def, &[words]);
    }
    // 規則の決まらない並び
    unsure(&s, &["x^((n))=(3,1,4,…)"]);
    // k 番の座標の式・場合分け
    truths(&page(&["x_(k)^((n))= @cases(1, k<=n; 0, k>n)"]), &[("@tends((x^((n))),((1,1,…)))", true), ("@tends((x^((n))),(0))", false), ("x^((n)) は箱の位相で収束する", false)]);
    truths(&page(&["x_(k)^((n))=((k)/(n+k))"]), &[("@tends((x^((n))),(0))", true), ("@tends((x^((n))),((1,1,…)))", false)]);
    truths(&page(&["x_(k)^((n))=((n)/(n+k))"]), &[("@tends((x^((n))),(0))", false), ("@tends((x^((n))),((1,1,…)))", true)]);
    // 座標が有限個・数の列（前は、x の n 乗と読んで偽と言っていた）
    truths(&page(&["x^((n))=(1/n,1-1/n)"]), &[("@tends((x^((n))),((0,1)))", true), ("@tends((x^((n))),((0,0)))", false)]);
    truths(&page(&["x^((n))=((1)/(n))"]), &[("@tends((x^((n))),(0))", true), ("@tends((x^((n))),(1))", false)]);
}

// ---- 写像の値で決めた関係の商 ----

#[test]
fn quotients_by_the_values_of_a_map() {
    const REL: &str = "x∼y⇔q(x)=q(y)";
    // 値の表
    let s = page(&["X=⦃1,2,3⦄", "q(1)=5", "q(2)=5", "q(3)=7", REL]);
    says(&s, "X/(∼)", &["2 個の類", "{1, 2}・{3}"]);
    let s = page(&["X=⦃1,2,3⦄", "q:X→Y", "q(1)=5", "q(2)=5", "q(3)=7", REL]);
    says(&s, "X/(∼)", &["2 個の類"]);
    assert_eq!(s.mesh("abs(X/(∼))").values()[5], 2.0);
    // 値が同じか、字だけでは決まらない（√4 = 2）
    says(&page(&["X=⦃1,2⦄", "q(1)=sqrt(4)", "q(2)=2", REL]), "X/(∼)", &["足りない"]);
    // 式
    says(&page(&["X=⦃-2,-1,0,1,2⦄", "q(x)=x^(2)", REL]), "X/(∼)", &["3 個の類"]);
    // 区間は、像と同じ集まり: x² の像 [0, 1]
    for x in ["X=[-1,1]", "X=⦃x∣x∈([-1,1])⦄"] {
        let s = page(&[x, "q(x)=x^(2)", REL]);
        says(&s, "X/(∼)", &["1 対 1"]);
        s.same("X/(∼)", "⦃x∣0<=x<=1⦄");
    }
}

#[test]
fn quotients_say_what_is_missing() {
    const REL: &str = "x∼y⇔q(x)=q(y)";
    let s = page(&["q:X→Y", REL]);
    says(&s, "X/(∼)", &["q の像 q(X) と同じ集まり", "足りない", "X の元", "q の値"]);
    says(&s, REL, &["同値関係"]);
    says(&page(&["X=⦃1,2,3⦄", "q(1)=5", "q(2)=5", REL]), "X/(∼)", &["足りない", "q(3)"]);
    says(&page(&["X=⦃1,2,3⦄", "q:X→Y", REL]), "X/(∼)", &["足りない", "q(x)=…"]);
}

/// スライダーを動かしても、説明の行の数は変わらない・使ったスライダーを数える
#[test]
fn sliders_keep_the_number_of_notes() {
    let notes = |a: f64| match Sets::new().slider("a", a).plot("⦃x∣(x∈ℝ^(ℕ))∧(x_1<a)⦄") {
        Ok(Plot::Scene(p)) => p.notes.len(),
        _ => 0,
    };
    let n = notes(1.0);
    assert!(n > 0 && [-2.0, 0.0, 0.5, 3.0].iter().all(|a| notes(*a) == n));
    assert_eq!(Sets::new().slider("a", 1.0).used_sliders("⦃x∣(x∈ℝ^(ℕ))∧(x_1<a)⦄").unwrap(), ["a"]);
    assert_eq!(Sets::new().slider("a", 1.0).used_sliders("[0,a] はコンパクト").unwrap(), ["a"]);
}
