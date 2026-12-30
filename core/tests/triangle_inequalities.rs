//! 三角不等式の文（距離・ノルムの定義の式のまま）を、真と偽の対で確かめる
#[path = "common/view.rs"]
mod view;

use view::Sheet;

fn kind(def: &str, row: &str) -> String {
    let sheet = Sheet::new(&[def, row]).set("line", true);
    sheet.read(1).map(|l| l.kind).unwrap_or_else(|e| format!("誤り: {e}"))
}

const METRIC: &str = "@forall(x∈ℝ) @forall(y∈ℝ) @forall(z∈ℝ) d(x,z)<=d(x,y)+d(y,z)";
const NORM: &str = "@forall(a∈ℝ) @forall(b∈ℝ) @forall(c∈ℝ) @forall(d∈ℝ) N(a+c,b+d)<=N(a,b)+N(c,d)";

#[test]
fn distances_on_the_line() {
    for def in ["d(x,y)=(abs(x-y))/(1+abs(x-y))", "d(x,y)=sqrt(abs(x-y))", "d(x,y)=abs(x^(3)-y^(3))", "d(x,y)=(abs(x-y))/(1+abs(x-y))+abs(x-y)"] {
        let k = kind(def, METRIC);
        assert!(k.starts_with("成り立つ（真）"), "{def}: {k}");
    }
    for def in ["d(x,y)=abs(x-y)^(2)", "d(x,y)=(abs(x-y)^(2))/(1+abs(x-y))"] {
        let k = kind(def, METRIC);
        assert!(k.starts_with("成り立たない（偽）") && k.contains("反例"), "{def}: {k}");
    }
}

/// 関数の名前や変数の文字を変えても同じ
#[test]
fn other_letters() {
    let k = kind("rho(p,q)=sqrt(abs(p-q))", "@forall(u∈ℝ) @forall(v∈ℝ) @forall(w∈ℝ) rho(u,w)<=rho(u,v)+rho(v,w)");
    assert!(k.starts_with("成り立つ（真）"), "{k}");
}

#[test]
fn norms_on_the_plane() {
    for def in ["N(x,y)=abs(x)+abs(y)", "N(x,y)=sqrt(x^(2)+y^(2))"] {
        let k = kind(def, NORM);
        assert!(k.starts_with("成り立つ（真）"), "{def}: {k}");
    }
    for def in ["N(x,y)=(sqrt(abs(x))+sqrt(abs(y)))^(2)", "N(x,y)=sqrt(abs(x*y))"] {
        let k = kind(def, NORM);
        assert!(k.starts_with("成り立たない（偽）") && k.contains("反例"), "{def}: {k}");
    }
}

/// 整数の文の中の、別の行で定義した関数も開いて決める
#[test]
fn defined_functions_in_integer_statements() {
    let k = kind("f(n)=n+3", "@forall(n∈ℤ) @exists(m∈ℤ) f(m)=n");
    assert!(k.starts_with("成り立つ（真）"), "{k}");
    let k = kind("f(n)=2n+1", "@forall(n∈ℤ) @exists(m∈ℤ) f(m)=n");
    assert!(k.starts_with("成り立たない（偽）"), "{k}");
}
