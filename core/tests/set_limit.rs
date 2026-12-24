//! 集合の列の極限 $\lim_{n\to\infty}A_n$・$A_\infty$（`core/src/set_limit.rs`。2026-12-24 の利用者の頼み）。
//! 期待は手計算: 点 x が、ある番号から先でずっと入るか、ずっと出ているかを 1 点ずつ見た。

#[path = "common/sets.rs"]
mod sets;
use sets::Sets;

fn new() -> Sets {
    Sets::new().set("line=true")
}

fn truth(s: &Sets, row: &str, want: &str) {
    let got = s.read(row).unwrap_or_else(|e| format!("誤り: {e}"));
    assert!(got.contains(want), "{row} → {got}（期待: {want}）");
}

fn none(def: &str, row: &str) {
    let e = new().def(def).read(row).expect_err(def);
    assert!(e.contains("極限はありません"), "{def} ; {row} → {e}");
}

#[test]
fn intervals_go_to_the_set_of_points_that_stay() {
    for (def, want) in [
        ("A_(n)=([0,1+((1)/(n))])", "([0,1])"),
        // 1 はどの番号でも入らない。式に 1/∞ = 0 を入れた [0,1] ではない
        ("A_(n)=([0,1-((1)/(n))])", "[0,1)"),
        ("A_(n)=⦃x∣((1)/(n))<=x<=2⦄", "(0,2]"),
        ("A_(n)=⦃x∣0<x<=((1)/(n))⦄", "∅"),
        ("A_(n)=([n,n+1])", "∅"),
        ("A_(n)=⦃x∣0<=x<=((n)/(n+1))⦄∪([3,4])", "[0,1)∪([3,4])"),
        // 符号を変えながら縮む端
        ("A_(n)=⦃x∣-((1)/(n))<=x<=2+((-1)^(n))/(n)⦄∩([0,1])", "([0,1])"),
        // 変わらない列
        ("A_(n)=⦃x∣1<=x<=2⦄", "([1,2])"),
    ] {
        let s = new().def(def);
        if want == "∅" {
            truth(&s, "@lim(n,∞) A_(n)=∅", "（真）");
        } else {
            s.same("@lim(n,∞) A_(n)", want);
            s.same("{A_infty}", want);
            truth(&s, &format!("@lim(n,∞) A_(n)={want}"), "（真）");
        }
    }
    // {1, 2, …, n} の極限は自然数の全体（画面はこの文で送る）
    let s = new().def("A_(n)=⦃j∣(j∈ℤ)∧(1<=j<=n)⦄");
    truth(&s, "1000∈ {A_infty}", "（真）");
    truth(&s, "0∈ {A_infty}", "（偽）");
    truth(&s, "((1)/(2))∈ {A_infty}", "（偽）");
    // 保存した行の書き方（角括弧の並びの列）と、名前の無い集合・ほかの番号の文字
    new().def("A_(n)=[0,1-((1)/(n))]").same("@lim(n,∞) A_(n)", "[0,1)");
    new().same("@lim(n,∞) [0,1-((1)/(n))]", "[0,1)");
    new().def("D_(k)=([0,2-((1)/(k))])").same("@lim(k,∞) D_(k)", "[0,2)");
}

#[test]
fn regions_of_the_plane() {
    let disc = |r: &str| new().def(&format!("A_(n)= ⦃(x,y)∣x^(2)+y^(2)<={r}⦄"));
    disc("1+((1)/(n))").same("@lim(n,∞) A_(n)", "⦃(x,y)∣x^(2)+y^(2)<=1⦄");
    disc("1-((1)/(n))").same("@lim(n,∞) A_(n)", "⦃(x,y)∣x^(2)+y^(2)<1⦄");
    disc("1-((1)/(n))").same("{A_infty}", "⦃(x,y)∣x^(2)+y^(2)<1⦄");
    truth(&disc("1-((1)/(n))"), "(1,0)∈ {A_infty}", "（偽）");
    truth(&disc("1+((1)/(n))"), "(1,0)∈ {A_infty}", "（真）");
    new().same("@lim(n,∞) ⦃(x,y)∣x^(2)+y^(2)<=1+((1)/(n))⦄", "⦃(x,y)∣x^(2)+y^(2)<=1⦄");
}

#[test]
fn sequences_that_keep_changing_have_no_limit() {
    none("A_(n)=([0,2+(-1)^(n)])", "@lim(n,∞) A_(n)");
    none("A_(n)=([0,2+(-1)^(n)])", "{A_infty}");
    // 0 は奇数番目にだけ入る。端は 1 点に近づくのに、集合の極限は無い
    none("A_(n)=⦃x∣((-1)^(n))/(n)<=x<=1⦄", "@lim(n,∞) A_(n)");
    none("A_(n)= ⦃(x,y)∣(x-(-1)^(n))^(2)+y^(2)<=1⦄", "@lim(n,∞) A_(n)");
    // 上極限・下極限は、極限が無くても決まる
    let s = new().def("A_(n)=([0,2+(-1)^(n)])");
    s.same("@limsup(n,∞) A_(n)", "([0,3])");
    s.same("@liminf(n,∞) A_(n)", "([0,1])");
}

#[test]
fn the_limit_is_a_set_for_other_rows() {
    let s = new().def("A_(n)=([0,1-((1)/(n))])").def("B= @lim(n,∞) A_(n)").def("C={A_infty}∪([2,3])");
    s.same("B", "[0,1)");
    s.same("C", "[0,1)∪([2,3])");
    truth(&s, "1∈B", "（偽）");
    truth(&s, "((1)/(2))∈B", "（真）");
    truth(&s, "B⊆([0,1])", "（真）");
    truth(&s, "@limsup(n,∞) A_(n)=[0,1)", "（真）");
    truth(&s, "@limsup(n,∞) A_(n)=@liminf(n,∞) A_(n)", "（真）");
    truth(&s, "{A_infty}=[0,1)", "定義");
    // 直積の列
    new().def("P_(n)=([0,1-((1)/(n))])×([0,1])").same("{P_infty}", "[0,1)×([0,1])");
    // 自分で決めた A_∞ は、そのまま
    new().def("A_(n)=([0,1-((1)/(n))])").def("{A_infty}=⦃x∣x∈([5,6])⦄").same("{A_infty}", "([5,6])");
}

#[test]
fn stages_built_from_the_one_before() {
    // 段ごとに縮む列の極限は ⋂。真ん中を抜き続けた集合に 1/4 は入り、1/2 は入らない
    let s = new().def("C_0=⦃x∣x∈([0,1])⦄").def("C_(n+1)=((1)/(3))C_(n)∪(((2)/(3))+((1)/(3))C_(n))");
    let (limit, all) = (s.read("@lim(n,∞) C_(n)").unwrap(), s.read("@bigcap(n; 0<=n<=∞) C_(n)").unwrap());
    assert!(limit.starts_with(all.split('（').next().unwrap()), "{limit} / {all}");
    // 元の数や点の列の極限は、今までどおり
    let s = new().def("a_(n)=((n)/(n+1))");
    truth(&s, "@lim(n,∞) a_(n)=1", "（真）");
}

#[test]
fn the_definition_row_offers_the_limit() {
    let label = |def: &str| -> Vec<String> {
        match new().plot(def) {
            Ok(graph_core::equation::Plot::Scene(s)) => s.actions.iter().map(|a| a.label.clone()).collect(),
            _ => Vec::new(),
        }
    };
    assert!(label("A_(n)=([0,1-((1)/(n))])").iter().any(|l| l == "n → ∞ の極限を描く"));
    assert!(label("A_(n)= ⦃(x,y)∣x^(2)+y^(2)<=1+((1)/(n))⦄").iter().any(|l| l == "n → ∞ の極限を描く"));
    // 番号でない文字には出さない
    assert!(!label("F_(a)= ⦃(x,y)∣y>=a x^(2)⦄").iter().any(|l| l.contains("極限")));
}

/// 書体・言葉の添字の付いた集合の名前も、ほかの行で使える（前は、定義の行は描けるのに、使うと「定義されていません」）
#[test]
fn sets_named_with_scripts_and_infinity() {
    for name in ["{cal_C}", "{C_infty}", "{C_A}"] {
        let s = new().def(&format!("{name}=⦃x∣0<=x<2⦄")).def("D=⦃x∣1<=x<=3⦄");
        s.same(name, "[0,2)");
        s.same(&format!("{name}∩D"), "[1,2)");
        truth(&s, &format!("2∈{name}"), "（偽）");
        truth(&s, &format!("1∈{name}"), "（真）");
        let p = new().def(&format!("{name}=⦃(x,y)∣x^(2)+y^(2)<1⦄"));
        p.same(name, "⦃(x,y)∣x^(2)+y^(2)<1⦄");
        truth(&p, &format!("(0,0)∈{name}"), "（真）");
        p.same(&format!("{name}∪⦃(x,y)∣x>2⦄"), "⦃(x,y)∣x^(2)+y^(2)<1⦄∪⦃(x,y)∣x>2⦄");
    }
    // 数の名前は、数のまま
    assert!(new().slider("C_infty", 3.0).read("y={C_infty}").is_ok());
}
