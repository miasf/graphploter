//! 関数の性質の文（`core/src/textbook/map_words.rs`）: 「f は全単射」などが、教科書の定義をそのまま書いたときと同じ答えになる

#[path = "common/view.rs"]
mod view;

use view::Sheet;

fn kind(rows: &str) -> String {
    let rows: Vec<&str> = rows.split(";;").collect();
    Sheet::new(&rows).read(rows.len() - 1).map(|l| l.kind).unwrap_or_else(|e| format!("誤り: {e}"))
}

/// 文と、定義の式。どちらも `want`
fn same(sheet: &str, said: &str, written: &str, want: bool) {
    let mark = if want { "（真）" } else { "（偽）" };
    for row in [said, written] {
        let k = kind(&format!("{sheet};;{row}"));
        assert!(k.contains(mark), "{sheet} / {row}: {k}");
    }
}

#[test]
fn one_to_one_and_onto() {
    let into = "f:ℝ→ℝ;;f(x)=x^(2)";
    same(into, "f は 単射", "@forall(x) @forall(y) (f(x)=f(y)⇒x=y)", false);
    same(into, "f は 全射", "@forall(y) @exists(x) f(x)=y", false);
    same(into, "f は 全単射ではない", "¬(@forall(y) @exists(x) f(x)=y)", true);
    let onto = "f:[0,1]→[0,1];;f(x)=x^(2)";
    same(onto, "f は 全単射", "(@forall(x∈[0,1]) @forall(y∈[0,1]) (f(x)=f(y)⇒x=y))∧(@forall(y∈[0,1]) @exists(x∈[0,1]) f(x)=y)", true);
    same("g:ℝ→ℝ;;g(t)=t^(3)+t", "g(t) は 全単射である", "(@forall(x) @forall(y) (g(x)=g(y)⇒x=y))∧(@forall(y) @exists(x) g(x)=y)", true);
    same("h:ℤ→ℤ;;h(n)=2n", "h は 単射", "@forall(n∈ℤ) @forall(m∈ℤ) (h(n)=h(m)⇒n=m)", true);
    same("h:ℤ→ℤ;;h(n)=2n", "h issurjective", "@forall(m∈ℤ) @exists(n∈ℤ) h(n)=m", false);
    // 終域が無ければ、全射かは決まらない
    assert!(kind("f(x)=x^(3);;f は 全射").contains("終域"));
    // 式の無い写像なら、種類を決める行（declaration_rows.rs）
    assert!(kind("u は 全射").contains("種類を決める行"));
}

#[test]
fn even_odd_and_bounded() {
    same("f(x)=x^(2)", "f は 偶関数", "@forall(x) f(-x)=f(x)", true);
    same("f(x)=x^(3)+x", "f は 奇関数", "@forall(x) f(-x)=-f(x)", true);
    same("f(x)=x^(3)+1", "f は 奇関数", "@forall(x) f(-x)=-f(x)", false);
    // 式は偶でも、始域が左右で同じでなければ偶関数ではない
    same("f:[0,1]→ℝ;;f(x)=x^(2)", "f は 偶関数", "@forall(x∈[0,1]) ((-x)∈[0,1]∧f(-x)=f(x))", false);
    same("f(x)=((x)/(1+x^(2)))", "f は 有界", "@exists(M) @forall(x) abs(f(x))<=M", true);
    same("f(x)=x^(2)", "f は 有界", "@exists(M) @forall(x) abs(f(x))<=M", false);
}

#[test]
fn increasing_and_convex() {
    same("f(x)=x^(2)", "f は [0,∞) で 狭義単調増加", "@forall(x∈[0,∞)) @forall(y∈[0,∞)) (x<y⇒f(x)<f(y))", true);
    same("f(x)=x^(2)", "f は 狭義単調増加", "@forall(x) @forall(y) (x<y⇒f(x)<f(y))", false);
    same("f(x)=5", "f は 単調増加", "@forall(x) @forall(y) (x<y⇒f(x)<=f(y))", true);
    same("f(x)=5", "f は 狭義単調増加", "@forall(x) @forall(y) (x<y⇒f(x)<f(y))", false);
    same("a=3;;f(x)=x^(2)+x", "f は 下に凸", "@forall(p) @forall(q) @forall(t,0,1) f(t*p+(1-t)*q)<=t*f(p)+(1-t)*f(q)", true);
    same("f(x)=x^(3)", "f は 下に凸", "@forall(p) @forall(q) @forall(t,0,1) f(t*p+(1-t)*q)<=t*f(p)+(1-t)*f(q)", false);
    same("f(x)=e^(x)+x;;@mapdecl(f;1;1)", "f は 全単射", "@forall(y) @exists(x) f(x)=y", true);
    same("f(x)= sin(3x)+ cos(2x)", "f は周期関数", "@exists(T∈(0,∞)) @forall(x) f(x+T)=f(x)", true);
    same("f(x)=x^(2)", "f は連続", "@forall(a) @lim(x,a) f(x)=f(a)", true);
    same("f(x)=x^(2)", "f は 上に凸", "@forall(p) @forall(q) @forall(t,0,1) f(t*p+(1-t)*q)>=t*f(p)+(1-t)*f(q)", false);
}
