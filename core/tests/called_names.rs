//! 定義の行が無い名前の、教科書で決まっている使い方: C(5,2)・P(5,2)・B(2,3)・(12,18)=6・内積の (a,b)・成分の式を続けて書いた行列

#[path = "common/view.rs"]
mod view;
use view::Sheet;

fn kind(lines: &[&str]) -> String {
    Sheet::new(lines).set("line", true).kind(lines.len() - 1)
}

fn all(rows: &[(&[&str], bool)]) {
    for (lines, truth) in rows {
        let k = kind(lines);
        assert!(k.starts_with(if *truth { "成り立つ（真）" } else { "成り立たない（偽）" }), "{lines:?}: {k}");
    }
}

#[test]
fn counts_and_the_beta_function() {
    all(&[
        (&["C(5,2)=10"], true),
        (&["C(5,2)=11"], false),
        (&["C(10,3)=C(10,7)"], true),
        (&["C(5,2)+C(5,3)=C(6,3)"], true),
        (&["C(5,2)+C(5,3)=C(6,2)"], false),
        (&["P(5,2)=20"], true),
        (&["P(5,2)=10"], false),
        (&["B(2,3)=((1)/(12))"], true),
        (&["B(2,3)=((1)/(6))"], false),
        (&["B(((1)/(2)),((1)/(2)))=pi"], true),
    ]);
    assert!(kind(&["C(5,2)=10"]).contains("組合せの数"));
}

#[test]
fn own_definitions_win() {
    all(&[
        (&["C(n,k)=n+k", "C(5,2)=7"], true),
        (&["C(n,k)=n+k", "C(5,2)=10"], false),
        (&["B(x,y)=x*y", "B(2,3)=6"], true),
        (&["P(x,y)=x-y", "P(5,2)=3"], true),
    ]);
}

#[test]
fn greatest_common_divisor_or_inner_product() {
    all(&[
        (&["(12,18)=6"], true),
        (&["(12,18)=3"], false),
        (&["(8,15)=1"], true),
        (&["a=(1,2,3)", "b=(4,5,6)", "(a,b)=32"], true),
        (&["a=(1,2,3)", "b=(4,5,6)", "(a,b)=31"], false),
        // 点どうしの等式は、今までどおり
        (&["(1,2)=(1,2)"], true),
        (&["(1,2)=(2,1)"], false),
    ]);
}

#[test]
fn entries_written_after_the_matrix() {
    let a = "A=@matrixof(i,1,2;j,1,2)(a_(ij)) , a_(ij)=i+j";
    all(&[(&[a, "@tr A=6"], true), (&[a, "@tr A=5"], false), (&[a, "@det A=-1"], true)]);
}

#[test]
fn slopes_with_the_range_written() {
    // {s ∈ ℝ | ∀y f(y) ≥ f(0) + s(y−0)}: s(y−0) は積（左からの極限でない）
    let set = "⦃s∣(s∈ℝ)∧(@forall(y) f(y)>=f(0)+( @lim(t,y,-1) s(t)))⦄";
    let row = |r: &str| kind(&["f(x)=abs(x)", &format!("{set}={r}")]);
    assert!(row("[-1,1]").starts_with("成り立つ（真）"), "{}", row("[-1,1]"));
    assert!(row("[0,1]").starts_with("成り立たない（偽）"), "{}", row("[0,1]"));
}

#[test]
fn sizes_of_the_symmetric_group_and_distances() {
    all(&[
        (&["abs(S_(n))=n!"], true),
        (&["n=4", "abs(S_(4))=24"], true),
        (&["u,v∈ℝ^(2)", "d(u,v)>=0"], true),
        (&["u,v,w∈ℝ^(3)", "d(u,w)<=d(u,v)+d(v,w)"], true),
        (&["u,v∈ℝ^(2)", "d(u,v)>=1"], false),
        (&["u,v,w∈ℝ^(2)", "d(u,w)>=d(u,v)+d(v,w)"], false),
        (&["u,v,w∈ℝ^(3)", "abs(u-w)>=abs(u-v)+abs(v-w)"], false),
        (&["u,v,w∈ℝ^(3)", "abs(u+v+w)<=abs(u)+abs(v)+abs(w)"], true),
        (&["u,v,w∈ℝ^(3)", "abs(u+v+w)>=abs(u)+abs(v)+abs(w)"], false),
        (&["u,v,w∈ℝ^(3)", "abs(u+v-w)<=abs(u)+abs(v)"], false),
    ]);
}

/// 初項の足りない漸化式の項は値が決まらない。飛ばして「調べた値では成り立つ」と言わず、足りない初項を伝える
#[test]
fn statements_need_the_first_terms() {
    let rule = "F_(n+2)=F_(n+1)+F_(n)";
    for claim in ["@forall(n∈ℕ) F_(n)=7", "@forall(n∈ℕ) @sum(k,1,n) F_(2k)=F_(2n+1)", "@exists(n∈ℕ) F_(n)=7"] {
        let e = Sheet::new(&[rule, claim]).error(1);
        assert!(e.contains("初項 F_"), "{claim}: {e}");
        let e = Sheet::new(&[rule, claim]).param("F0", 0.0).error(1);
        assert!(e.contains("初項 F_1"), "{claim}: {e}");
    }
    let given = |claim: &str| Sheet::new(&[rule, claim]).param("F0", 0.0).param("F1", 1.0).kind(1);
    assert!(given("@forall(n∈ℕ) @sum(k,1,n) F_(2k)=F_(2n+1)-1").starts_with("成り立つ（真）"));
    assert!(given("@forall(n∈ℕ) @sum(k,1,n) F_(2k)=F_(2n+1)").starts_with("成り立たない（偽）"));
}
