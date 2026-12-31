//! 部分和で決めた数列 $a_n=\sum_{k=1}^n g(k)$ の極限・$\varepsilon$–$N$ の文・コーシー列の定義（どれも真偽の対で）。

#[path = "common/view.rs"]
mod view;

use view::Sheet;

fn told(rows: &[&str], want: &str) {
    let k = rows.len() - 1;
    let kind = match Sheet::new(rows).set("line", true).read(k) {
        Ok(l) => l.kind,
        Err(e) => format!("誤り: {e}"),
    };
    assert!(kind.starts_with(want), "{rows:?}: {kind}");
}

const TRUE: &str = "成り立つ（真）";
const FALSE: &str = "成り立たない（偽）";
const HARMONIC: &str = "a_(n)= @sum(k,1,n) ((1)/(k))";
const SQUARES: &str = "a_(n)= @sum(k,1,n) ((1)/(k^(2)))";

#[test]
fn limits_of_partial_sums() {
    for (def, body, want) in [
        (SQUARES, "a_(n)=((pi ^(2))/(6))", TRUE),
        (SQUARES, "a_(n)=2", FALSE),
        ("a_(n)= @sum(k,0,n) ((1)/(k!))", "a_(n)=e", TRUE),
        ("a_(n)= @sum(k,0,n) ((1)/(k!))", "a_(n)=3", FALSE),
        (HARMONIC, "a_(n)=∞", TRUE),
        (HARMONIC, "((a_(n))/(n))=0", TRUE),
        // 部分和どうしの差
        (HARMONIC, "(a_(n+1)-a_(n))=0", TRUE),
        (HARMONIC, "(a_(n+1)-a_(n))=1", FALSE),
        ("a_(n)= @sum(k,1,n) k", "(a_(n+2)-a_(n))=∞", TRUE),
        // 振動する部分和は、偶数の番号だけの極限と混ぜない
        ("a_(n)= @sum(k,0,n) (-1)^(k)", "a_(n)=((1)/(2))", FALSE),
        ("b=1", "@sum(k,0,2n) (-1)^(k)=1", TRUE),
    ] {
        told(&[def, &format!("@lim(n,∞) {body}")], want);
    }
}

#[test]
fn definitions_of_convergence() {
    let near = |inner: &str| format!("@forall({{varepsilon}}∈(0,∞)) @exists(N∈ℤ) @forall(n∈ℤ∩[N,∞)) abs({inner})< {{varepsilon}}");
    let cauchy = "@forall({varepsilon}∈(0,∞)) @exists(N∈ℤ) @forall(m∈ℤ∩[N,∞)) @forall(n∈ℤ∩[N,∞)) abs(a_(m)-a_(n))< {varepsilon}";
    told(&[SQUARES, &near("a_(n)-((pi ^(2))/(6))")], TRUE);
    told(&[SQUARES, &near("a_(n)-1")], FALSE);
    told(&[SQUARES, cauchy], TRUE);
    // 調和級数: 隣どうしの差は 0 に近づくが、コーシー列ではない
    told(&[HARMONIC, &near("a_(n+1)-a_(n)")], TRUE);
    told(&[HARMONIC, cauchy], FALSE);
}
