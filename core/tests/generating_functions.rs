//! 母関数の係数 $[x^n]f(x)$（`@coef(x, n) f`。文書 44）。真と偽を対で確かめる
#[path = "common/sets.rs"]
mod sets;

use sets::Sets;

fn sheet(defs: &[&str]) -> Sets {
    // 画面は、集合の行でない行に印を付けない（web の lineMark.ts）。印の無い行として
    defs.iter().fold(Sets::new(), |s, d| s.def(d))
}

fn kind(defs: &[&str], row: &str) -> String {
    sheet(defs).read(row).unwrap_or_else(|e| format!("誤り: {e}"))
}

#[test]
fn finite_and_infinite() {
    for (row, yes, no) in [
        ("@coef(x,3) (1+x)^(5)", "10", "11"),
        ("@coef(x,10) ((x)/(1-x-x^(2)))", "55", "54"),
        ("@coef(x,5) sin x", "1/120", "1/60"),
        ("@coef(x,2) @coef(y,3) (1+x+y)^(5)", "10", "20"),
        // 分割数・相異なる分割・オイラーの五角数
        ("@coef(q,10) @prod(k,1,∞) ((1)/(1-q^(k)))", "42", "41"),
        ("@coef(q,4) @prod(k,1,∞) (1+q^(k))", "2", "3"),
        ("@coef(q,12) @prod(k,1,∞) (1-q^(k))", "-1", "1"),
        // 2 つの平方数の和の表し方
        ("@coef(q,5) (@sum(n,-∞,∞) q^(n^(2)))^(2)", "8", "4"),
        ("@coef(q,25) (@sumset(n; n∈ℤ) q^(n^(2)))^(2)", "12", "8"),
        // 指数が一度小さくなる和（初めの項だけを見て止めない）
        ("@coef(q,100) @sum(n,0,∞) q^((n-10)^(2))", "2", "1"),
        // 負の番号・割り算の先頭が高いべき
        ("@coef(x,-1) ((e^(x))/(x^(3)))", "1/2", "1"),
        ("@sum(k,0,3) @coef(x,k) (1+x)^(3)", "8", "7"),
    ] {
        assert!(kind(&[], &format!("{row}={yes}")).contains("（真）"), "{row}={yes}: {}", kind(&[], &format!("{row}={yes}")));
        assert!(kind(&[], &format!("{row}={no}")).contains("（偽）"), "{row}={no}: {}", kind(&[], &format!("{row}={no}")));
    }
}

#[test]
fn defined_functions_and_letters() {
    let theta = &["theta(q)=@sum(n,-∞,∞) q^(n^(2))"][..];
    assert!(kind(theta, "@coef(q,5) theta(q)^(2)=8").contains("（真）"));
    // ルジャンドル多項式 P₃(x) = (5x³ − 3x)/2
    let p = &["f(x)=@coef(t,3) ((1)/(sqrt(1-2x t+t^(2))))"][..];
    assert!(kind(p, "f(2)=17").contains("（真）"), "{}", kind(p, "f(2)=17"));
    assert!(kind(p, "f(2)=16").contains("（偽）"));
}

/// 展開できないもの・決まらないものは、値を言わない
#[test]
fn refusals() {
    for row in ["@coef(x,2) ln x", "@coef(x,2) sqrt(x)", "@coef(x,3) @sum(n,0,∞) (1+x)^(n)", "@coef(x,1) @sum(n,0,∞) x"] {
        assert!(kind(&[], row).contains("取り出せません"), "{row}: {}", kind(&[], row));
    }
}
