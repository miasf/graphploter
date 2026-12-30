//! 言葉で書いた、数列の収束・単調・有界と、1 点での連続・微分可能、一様連続、周期（complex_rows/limit_words.rs・textbook/map_words.rs）
#[path = "common/view.rs"]
mod view;
use view::Sheet;

fn kind(rows: &[&str]) -> String {
    match Sheet::new(rows).set("line", true).read(rows.len() - 1) {
        Ok(l) => l.kind,
        Err(e) => format!("誤り: {e}"),
    }
}

#[track_caller]
fn judged(truth: bool, rows: &[&str]) {
    let k = kind(rows);
    assert!(k.starts_with(if truth { "成り立つ（真）" } else { "成り立たない（偽）" }), "{rows:?}: {k}");
}

/// 数列を、実数の全部で決まった関数と読まない（a_n = n² は番号の上で増える）
#[test]
fn sequences_grow_along_the_indices() {
    judged(true, &["a_(n)=n^(2)", "a_(n) は単調増加"]);
    judged(true, &["b_(n)=n^(2)", "b_(n) は狭義単調増加"]);
    judged(false, &["a_(n)=(-1)^(n)", "a_(n) は単調増加"]);
    judged(true, &["a_(n)=((1)/(n))", "a_(n) は単調減少"]);
    judged(true, &["a_(n)=((1)/(n))", "a_(n) は有界"]);
    judged(false, &["a_(n)=n^(2)", "a_(n) は有界"]);
    // 番号 0 の項があれば、0 から
    let k = kind(&["a_(n)=(n-1)^(2)", "a_(0)=1", "a_(n) は単調増加"]);
    assert!(k.starts_with("成り立たない（偽）"), "{k}");
    judged(true, &["a_(n)=(n-1)^(2)", "a_(n) は単調増加"]);
}

#[test]
fn convergence() {
    judged(true, &["a_(n)=((1)/(n))", "a_(n) は収束する"]);
    judged(false, &["a_(n)=((1)/(n))", "a_(n) は発散する"]);
    judged(true, &["a_(n)=(-1)^(n)", "a_(n) は発散する"]);
    judged(false, &["a_(n)=(-1)^(n)", "a_(n) は収束する"]);
    judged(true, &["a_(n)=(((-1)^(n))/(n))", "a_(n) は収束する"]);
    judged(true, &["a_(n)=((1)/(n))", "a_(n) は 0 に収束する"]);
    judged(false, &["a_(n)=((1)/(n))", "a_(n) は 1 に収束する"]);
    judged(true, &["a_(n)=n^(2)", "a_(n) は ∞ に発散する"]);
    judged(true, &["(1+((1)/(n)))^(n) は e に収束する"]);
    judged(false, &["(1+((1)/(n)))^(n) は 2.718 に収束する"]);
    // 実数の極限が無いだけでは、数列の発散と言わない
    let k = kind(&["a_(n)=sin n", "a_(n) は収束する"]);
    assert!(!k.starts_with("成り立"), "{k}");
}

#[test]
fn at_a_point() {
    judged(true, &["f(x)=abs(x)", "f は x=0 で連続"]);
    judged(false, &["f(x)=abs(x)", "f は x=0 で微分可能"]);
    judged(true, &["f(x)=abs(x)", "f は x=1 で微分可能"]);
    judged(true, &["f(x)=abs(x)", "f は x=0 で微分可能でない"]);
    judged(false, &["g(t)= @cases(t^(2), t>1; t+1)", "g は t=1 で連続"]);
    judged(true, &["g(t)= @cases(t^(2), t>1; t)", "g は t=1 で連続"]);
    judged(false, &["g(t)= @cases(t^(2), t>1; t)", "g は t=1 で微分可能"]);
    let k = kind(&["f(x)=x^(3)", "f は 2 で微分可能"]);
    assert!(k.starts_with("成り立つ（真）") && k.contains("12"), "{k}");
}

#[test]
fn uniform_and_periodic() {
    judged(false, &["f(x)=x^(2)", "f は一様連続"]);
    judged(true, &["f(x)=3x", "f は一様連続"]);
    judged(true, &["f(x)=sin x", "f は周期 2 pi の周期関数"]);
    judged(false, &["f(x)=sin x", "f は周期 pi の周期関数"]);
    let k = kind(&["f(x)=sin x", "f は周期 pi の周期関数"]);
    assert!(k.contains("a = π/2"), "{k}");
    judged(true, &["A=⦃x∣x^(2)<2⦄", "A は有界"]);
    judged(false, &["A=⦃x∣x>0⦄", "A は有界"]);
}
    judged(false, &["A=⦃x∣x>0⦄", "A は有界"]);
}

/// 中身に座標が残る「収束する」は、数列の文と読まない（列の列 $x^{(n)}$・関数の列は、ほかの読み）
#[test]
fn a_row_with_a_coordinate_is_not_a_number_sequence() {
    let page = Sheet::new(&["x^((n))=(((1)/(n)),((1)/(n)),…)", "x^((n)) は 0 に収束する"]).set("line", true);
    assert!(page.kind(1).contains("成り立つ（真）"), "{}", page.kind(1));
}
