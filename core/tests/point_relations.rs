//! 自分で決めた関係に点を入れた文 $u\sim-u$ と、1 つだけの波括弧の集合の列 $A_n=\{(-1)^n\}$（文書 42 の点検で見つけた誤り）。
//! 真になる文と偽になる文を対にする
#[path = "common/sets.rs"]
mod sets;

use sets::Sets;

#[track_caller]
fn kind(text: &str) -> String {
    let mut parts: Vec<&str> = text.split(" ; ").collect();
    let row = parts.pop().unwrap();
    let c = parts.iter().fold(Sets::new().set("line=true"), |c, p| c.def(p));
    c.read(row).unwrap_or_else(|e| panic!("{text}: {e}"))
}

#[track_caller]
fn pair(defs: &str, yes: &str, no: &str) {
    for (row, want) in [(yes, "（真）"), (no, "（偽）")] {
        let k = kind(&format!("{defs} ; {row}"));
        assert!(k.contains(want), "{defs} ; {row} は{want}のはず: {k}");
    }
}

#[test]
fn relations_take_points() {
    let sign = "x∼y⇔(x=y∨x=-y)";
    // 名前の点・そのまま書いた点・数
    pair(&format!("{sign} ; u=(1,0,0) ; v=(0,1,0)"), "u∼-u", "u∼v");
    pair(sign, "(2,3)∼(-2,-3)", "(2,3)∼(-2,3)");
    pair(sign, "3∼-3", "3∼2");
    pair(&format!("{sign} ; u=(1,0) ; v=(0,1)"), "u∼-u∧v∼v", "¬(u∼-u)");
    // すべての点
    let all = "@forall(p∈[-∞,∞]×[-∞,∞])";
    pair(sign, &format!("{all} p∼-p"), &format!("{all} p∼2p"));
}

#[test]
fn conditions_use_lengths_and_components() {
    pair("p∼q⇔ abs(p)= abs(q)", "(3,4)∼(5,0)", "(3,4)∼(5,1)");
    pair("p∼q⇔p_1q_2=p_2q_1 ; a=(1,2) ; b=(3,6) ; c=(3,7)", "a∼b", "a∼c");
    pair("(a,b)∼(c,d)⇔ad=bc ; u=(1,2) ; v=(3,6) ; w=(3,7)", "u∼v", "u∼w");
    pair("x∼y⇔x-y∈ℤ", "1/3∼4/3", "1/3∼1/2");
}

#[test]
fn sequences_of_one_element_sets() {
    let a = "A_(n)=⦃(-1)^(n)⦄";
    // 上極限は {−1, 1}、下極限は空
    pair(a, "1∈ @limsup(n,∞) A_(n)", "1∈ @liminf(n,∞) A_(n)");
    pair(a, "@limsup(n,∞) A_(n)=⦃-1,1⦄", "@limsup(n,∞) A_(n)=⦃1⦄");
    // 定義のとおりの書き方でも
    pair(a, "1∈ @bigcap(N; 1<=N<=∞) @bigcup(n; N<=n<=∞) A_(n)", "2∈ @bigcap(N; 1<=N<=∞) @bigcup(n; N<=n<=∞) A_(n)");
}
