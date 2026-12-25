//! 漸化式で決めた段の終わりの無い ⋂（文書 42 の ST9）: 有理数の所属・長さ・内部・和と差。答えは手計算（真と偽を対で）。

#[path = "common/sets.rs"]
mod sets;

use sets::Sets;

const THIRDS: &str = "C_(n+1)=((C_(n))/(3))∪(((2)/(3))+((C_(n))/(3)))";
const LIMIT: &str = "C= @bigcap(n; 0<=n<=∞) C_(n)";

/// 保存した行の文と、新しく打った行の文
fn stages(step: &str) -> [Sets; 2] {
    ["C_0=[0,1]", "C_0=⦃x∣x∈([0,1])⦄"].map(|first| Sets::new().def(first).def(step).def(LIMIT))
}

#[track_caller]
fn truths(s: &Sets, rows: &[(&str, bool)]) {
    for (row, v) in rows {
        let got = s.read(row).unwrap_or_else(|e| panic!("{row}: {e}"));
        assert!(got.contains(if *v { "（真）" } else { "（偽）" }), "{row}: {got}");
    }
}

#[track_caller]
fn unsure(s: &Sets, row: &str) {
    let got = match s.read(row) {
        Ok(k) => k,
        Err(e) => e,
    };
    assert!(got.contains("決められません"), "{row}: {got}");
}

/// 1/4 = 0.020202…₍₃₎・3/10 = 0.0220022…₍₃₎ は 1 の無い 3 進の展開を持つ。1/2・1/5 = 0.01210121…₍₃₎ は持たない
#[test]
fn rationals_are_decided_exactly() {
    for s in stages(THIRDS) {
        truths(&s, &[
            ("((1)/(4))∈C", true),
            ("((3)/(10))∈C", true),
            ("((1)/(13))∈C", true),
            ("((1)/(3))∈C", true),
            ("1∈C", true),
            ("((1)/(2))∈C", false),
            ("((1)/(5))∈C", false),
            ("((4)/(9))∈C", false),
            ("((5)/(4))∈C", false),
            ("((1)/(5))∉C", true),
            ("((1)/(4))∈ @bigcap(n; 0<=n<=∞) C_(n)", true),
            ("((1)/(4))∈ @bigcap(n; 5<=n<=∞) C_(n)", true),
            ("((1)/(2))∈ @bigcap(n; n∈ℕ) C_(n)", false),
            ("((1)/(4))∈C∧((1)/(2))∉C", true),
            ("((1)/(4))∈C⇒((1)/(2))∈C", false),
            // 無理数: 1/√2 = 0.2010021…₍₃₎ は 3 段目までで外れる
            ("((1)/(sqrt(2)))∈C", false),
        ]);
    }
}

/// ⋂ の名前は、段と違う字でも同じ
#[test]
fn another_name() {
    let s = Sets::new().def("A_1=[0,1]").def("A_(k)=((1)/(3))A_(k-1)∪(((1)/(3))A_(k-1)+((2)/(3)))").def("K=@bigcap(k; 1<=k<=∞) A_(k)");
    truths(&s, &[("((1)/(4))∈K", true), ("((1)/(2))∈K", false), ("K⊆A_3", true), ("A_3⊆K", false), ("{lambda} (K)=0", true)]);
    assert!(s.used("((1)/(4))∈K").unwrap().iter().any(|n| n == "K"));
}

/// 縮める比と、写像の数を変える。1/4 倍の 2 つ: 桁は 0 と 3 だけ（4 進）
#[test]
fn other_ratios_and_more_maps() {
    for s in stages("C_(n+1)=((C_(n))/(4))∪(((3)/(4))+((C_(n))/(4)))") {
        // 1/5 = 0.030303…₍₄₎、1/3 = 0.1111…₍₄₎
        truths(&s, &[("((1)/(5))∈C", true), ("((4)/(5))∈C", true), ("((1)/(3))∈C", false), ("((1)/(4))∈C", true), ("((1)/(2))∈C", false)]);
        truths(&s, &[("C+C=[0,2]", false), ("C-C=[-1,1]", false), ("C^(°)=∅", true)]);
    }
    // 1/5 倍の 3 つ: 桁は 0・2・4（5 進）。1/3 = 0.1313…₍₅₎、1/12 = 0.0202…₍₅₎
    for s in stages("C_(n+1)=((C_(n))/(5))∪(((2)/(5))+((C_(n))/(5)))∪(((4)/(5))+((C_(n))/(5)))") {
        truths(&s, &[("((1)/(12))∈C", true), ("((1)/(2))∈C", true), ("((1)/(3))∈C", false), ("((1)/(4))∈C", false), ("{lambda} (C)=0", true), ("C+C=[0,2]", true)]);
    }
    // 逆の像が 2 つ重なる: x/2 と x/2 + 1/4 は [0, 1/2] を作る
    for s in stages("C_(n+1)=((C_(n))/(2))∪(((1)/(4))+((C_(n))/(2)))") {
        truths(&s, &[("((1)/(3))∈C", true), ("((1)/(2))∈C", true), ("((3)/(5))∈C", false), ("C=[0,((1)/(2))]", true), ("C=[0,1]", false), ("{lambda} (C)=((1)/(2))", true), ("C^(°)=∅", false)]);
    }
    // 裏返す写像 1 − x/3 と x/3（同じ集合になる）
    for s in stages("C_(n+1)=((C_(n))/(3))∪(1-((C_(n))/(3)))") {
        truths(&s, &[("((1)/(4))∈C", true), ("((1)/(2))∈C", false)]);
    }
    // 写像が 1 つなら、残るのは動かない点だけ: x/2 + 1/4 の動かない点は 1/2
    // （保存した行の `C_0=[0,1]` は、ベクトルの漸化式と見分けが付かない。新しい行だけ）
    {
        let s = &stages("C_(n+1)=((1)/(4))+((C_(n))/(2))")[1];
        truths(s, &[("((1)/(2))∈C", true), ("((1)/(3))∈C", false), ("C=⦃((1)/(2))⦄", true), ("C=⦃((1)/(3))⦄", false)]);
    }
}

/// 分母の増える係数 2/5: 有限個で終わらない点は「決められません」、外れる点は偽
#[test]
fn a_ratio_that_is_not_one_over_an_integer() {
    for s in stages("C_(n+1)=((2)/(5))C_(n)∪(((3)/(5))+((2)/(5))C_(n))") {
        truths(&s, &[("0∈C", true), ("((3)/(5))∈C", true), ("((1)/(2))∈C", false), ("{lambda} (C)=0", true)]);
    }
}

/// 前の段によらない部分のある段: C₁ = [0, 1/2] ∪ {1}、… の ⋂ は {0} ∪ {1, 1/2, 1/4, …}
#[test]
fn a_fixed_part() {
    for s in stages("C_(n+1)=((C_(n))/(2))∪⦃1⦄") {
        truths(&s, &[("((1)/(8))∈C", true), ("0∈C", true), ("((1)/(3))∈C", false), ("((3)/(4))∈C", false)]);
    }
}

/// 開いた区間から始めれば、端は入らない
#[test]
fn an_open_start() {
    let s = Sets::new().def("C_0=(0,1)").def(THIRDS).def(LIMIT);
    truths(&s, &[("((1)/(4))∈C", true), ("0∈C", false), ("((1)/(3))∈C", false)]);
    // 閉じていないので、極限の集合の決まりは使えない
    unsure(&s, "C+C=[0,2]");
}

/// 縮める比のスライダー: 1/3 なら 1/4 が入り、1/4 なら入る点が変わる
#[test]
fn a_ratio_slider() {
    let s = Sets::new().def("C_0=[0,1]").def("C_(n+1)=aC_(n)∪(1-a+aC_(n))").def(LIMIT);
    truths(&s.clone().slider("a", 0.25), &[("((1)/(5))∈C", true), ("((1)/(3))∈C", false)]);
    truths(&s.clone().slider("a", 0.5), &[("((1)/(3))∈C", true), ("C=[0,1]", true)]);
    assert!(s.slider("a", 0.25).used_sliders("((1)/(5))∈C").unwrap().contains(&"a".to_string()));
}

/// 集合どうしの文
#[test]
fn statements_about_the_limit() {
    for s in stages(THIRDS) {
        truths(&s, &[
            ("C^(°)=∅", true),
            ("@interior (C)=∅", true),
            ("C^(°)≠∅", false),
            ("conj(C) =C", true),
            ("C=∅", false),
            ("C≠∅", true),
            ("C+C=[0,2]", true),
            ("C+C=[0,1]", false),
            ("C-C=[-1,1]", true),
            ("C-C=[0,1]", false),
            ("((1)/(2))C+((1)/(2))C=[0,1]", true),
            ("C+C+C=[0,3]", true),
            ("C=((C)/(3))∪(((2)/(3))+((C)/(3)))", true),
            ("C=((C)/(3))∪(((1)/(3))+((C)/(3)))", false),
            ("((C)/(3))⊆C", true),
            ("((C)/(2))⊆C", false),
            ("C⊆C_2", true),
            ("C_2⊆C", false),
            ("C⊆[0,1]", true),
            ("C⊆[0,((1)/(2))]", false),
            ("⦃0,((1)/(4)),1⦄⊆C", true),
            ("⦃0,((1)/(2)),1⦄⊆C", false),
            ("C=[0,1]", false),
            ("{lambda} (C)=0", true),
            ("{lambda} (C)>0", false),
        ]);
        assert_eq!(s.mesh("mu (C)").values()[5], 0.0);
    }
}

/// 定義の行と、名前だけの行の図と注
#[test]
fn the_picture_tells_what_is_known() {
    for s in stages(THIRDS) {
        for row in ["C", LIMIT, "@bigcap(n; 0<=n<=∞) C_(n)"] {
            let g = s.clone().half(2.0).shape(row);
            for word in ["まで調べた図", "コンパクト", "長さ 0", "(2/3)ⁿ", "孤立点が無い"] {
                assert!(g.kind.contains(word), "{row}: {} に {word} が無い", g.kind);
            }
        }
    }
}

/// 1 次の写像でない段は、今までの道（途中までの段から真とは言わない）
#[test]
fn other_steps_stay_undecided() {
    let s = Sets::new().def("C_0=[0,1]").def("C_(n+1)=C_(n)∖(((1)/(2^(n+1))),((1)/(2^(n))))").def(LIMIT);
    truths(&s, &[("((3)/(4))∈C", false)]);
    unsure(&s, "((1)/(2))∈C");
    unsure(&s, "C+C=[0,2]");
}
