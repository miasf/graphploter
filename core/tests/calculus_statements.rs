//! 関数の性質を定義のまま書いた文を、微積分の定理で（`core/src/judge/calculus.rs`）と、限られた区間の不等式（`judge/compact.rs`）。真と偽、示せない形を対で

#[path = "common/view.rs"]
mod view;

use view::Sheet;

fn kind(rows: &str) -> String {
    let rows: Vec<&str> = rows.split(";;").collect();
    Sheet::new(&rows).read(rows.len() - 1).map(|l| l.kind).unwrap_or_else(|e| format!("誤り: {e}"))
}

fn check(yes: &[&str], no: &[&str], open: &[&str]) {
    let mut bad = Vec::new();
    for row in yes {
        let k = kind(row);
        if !k.starts_with("成り立つ（真）") {
            bad.push(format!("真のはず {row}: {k}"));
        }
    }
    for row in no {
        let k = kind(row);
        if !k.starts_with("成り立たない（偽）") {
            bad.push(format!("偽のはず {row}: {k}"));
        }
    }
    // 真ではない文。偽と言えなくてもよいが、真と言ってはいけない
    for row in open {
        let k = kind(row);
        if k.contains("（真）") {
            bad.push(format!("真と言ってはいけない {row}: {k}"));
        }
    }
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}

#[test]
fn order_from_the_derivative() {
    check(
        &[
            "f(x)=e^(x)-x;;@forall(x∈(0,∞)) @forall(y∈(0,∞)) (x<y⇒f(x)<f(y))",
            "f(x)=x+ sin x;;@forall(x) @forall(y) (x<y⇒f(x)<f(y))",
            "@forall(u∈[0,∞)) @forall(v∈[0,∞)) (u<v⇒sqrt(u)+u^(2)<sqrt(v)+v^(2))",
            "f(x)=e^(-x)-x;;@forall(x) @forall(y) (x<y⇒f(x)>f(y))",
        ],
        &["f(x)=e^(x)-x;;@forall(x) @forall(y) (x<y⇒f(x)<f(y))", "f(x)=e^(-x)-x;;@forall(x) @forall(y) (x<y⇒f(x)<f(y))"],
        &["f(x)=((1)/(x));;@forall(x) @forall(y) (x<y⇒f(x)>f(y))", "@forall(x) @forall(y) (x<y⇒floor(x)<floor(y))"],
    );
}

#[test]
fn one_to_one_and_onto() {
    check(
        &[
            "@forall(x) @forall(y) (2x+ cos x=2y+ cos y⇒x=y)",
            "f(x)=e^(x)+x;;@forall(y) @exists(x) f(x)=y",
            "@forall(y) @exists(x∈(-((pi)/(2)),((pi)/(2)))) tan x=y",
            "@forall(y∈(0,∞)) @exists(x) e^(x)=y",
            "@forall(y∈(0,1)) @exists(x) ((1)/(1+e^(-x)))=y",
        ],
        &["@forall(x) @forall(y) (x+2 cos x=y+2 cos y⇒x=y)", "@forall(y) @exists(x) e^(x)=y"],
        &["@forall(y) @exists(x) e^(x)-x=y", "@forall(y∈[0,1]) @exists(x) ((1)/(1+e^(-x)))=y", "@forall(y) @exists(x∈(0,∞)) ((1)/(x-1))=y"],
    );
}

#[test]
fn convex_by_the_second_derivative() {
    let chord = |f: &str, on: &str, rel: &str| format!("f(x)={f};;@forall(a{on}) @forall(b{on}) @forall(t,0,1) f(ta+(1-t)b){rel}tf(a)+(1-t)f(b)");
    for (f, on, up, down) in [("e^(x)", "", true, false), ("sqrt(x)", "∈[0,∞)", false, true), ("ln x", "∈(0,∞)", false, true), ("x^(4)+e^(2x)", "", true, false), ("sin x", "", false, false)] {
        for (rel, want) in [("<=", up), (">=", down)] {
            let k = kind(&chord(f, on, rel));
            assert_eq!(k.contains("（真）"), want, "{f} {rel}: {k}");
        }
    }
    check(
        // 関数の名前を使わない形・狭い意味・重みを逆に付けた形
        &[
            "@forall(a) @forall(b) @forall(t,0,1) e^(ta+(1-t)b)<=te^(a)+(1-t)e^(b)",
            "@forall(a) @forall(b) @forall(t,0,1) e^((1-t)a+tb)<=(1-t)e^(a)+te^(b)",
            "f(x)=e^(x);;@forall(a) @forall(b) @forall(t∈(0,1)) (a≠b⇒f(ta+(1-t)b)<tf(a)+(1-t)f(b))",
        ],
        &[],
        // 重みの食い違い・端を含む狭い不等式
        &["@forall(a) @forall(b) @forall(t,0,1) e^(ta+(1-t)b)<=(1-t)e^(a)+te^(b)", "f(x)=e^(x);;@forall(a) @forall(b) @forall(t∈[0,1]) f(ta+(1-t)b)<tf(a)+(1-t)f(b)"],
    );
}

#[test]
fn continuous_everywhere() {
    check(
        &[
            "f(x)=x^(2);;@forall(a) @lim(x,a) f(x)=f(a)",
            "f(x)=abs(x)+ sin x;;@forall(a) @lim(x,a) f(x)=f(a)",
            "f(x)=((1)/(x));;@forall(a∈(0,∞)) @lim(x,a) f(x)=f(a)",
        ],
        &[],
        &["f(x)=@cases(1,x>0;0);;@forall(a) @lim(x,a) f(x)=f(a)", "f(x)=floor(x);;@forall(a) @lim(x,a) f(x)=f(a)", "f(x)=((1)/(x));;@forall(a) @lim(x,a) f(x)=f(a)", "f(x)=((x^(2))/(x));;@forall(a) @lim(x,a) f(x)=f(a)", "f(x)=abs(x);;@forall(x) @lim(h,0) ((f(x+h)-f(x))/(h))=f'(x)", "f(x)=ln(x);;@forall(a) @lim(x,a) f(x)=f(a)", "@forall(v∈ℝ^(2)) ((abs(v)^(2))/(abs(v)))=abs(v)"],
    );
}

#[test]
fn periodic() {
    check(
        &["f(x)= sin x;;@exists(T∈(0,∞)) @forall(x) f(x+T)=f(x)", "f(x)= sin(3x)+ cos(2x);;@exists(T∈(0,∞)) @forall(x) f(x+T)=f(x)", "f(x)= sin(pi x);;@exists(T∈(0,∞)) @forall(x) f(T+x)=f(x)"],
        &["f(x)=x^(2);;@exists(T∈(0,∞)) @forall(x) f(x+T)=f(x)"],
        &["f(x)=x+ sin x;;@exists(T∈(0,∞)) @forall(x) f(x+T)=f(x)", "f(x)= sin(x)+ sin(sqrt(2) x);;@exists(T∈(0,∞)) @forall(x) f(x+T)=f(x)"],
    );
}

/// 区間の端で両辺が等しくなる不等式。内側で破れるもの・端が入って等号になるものは、真と言わない
#[test]
fn inequalities_on_an_interval() {
    check(
        &[
            "@forall(x∈(-((pi)/(2)),((pi)/(2)))) cos x>0",
            "@forall(x∈(0,((pi)/(2)))) sin x<x<tan x",
            "@forall(x∈(0,((pi)/(2)))) ((2x)/(pi))<sin x",
            "@forall(x∈(0,pi)) sin x>0",
            "@forall(x∈[0,pi]) sin x>=0",
            "@forall(x∈(0,1)) e^(x)<((1)/(1-x))",
            "f(x)= sin x-x cos x;;@forall(t∈(0,3)) f(t)>0",
        ],
        &["@forall(x∈(0,2)) x<sin(2x)", "@forall(x∈[0,pi]) sin x>0"],
        &["@forall(x∈(0,((pi)/(2)))) ((2x)/(pi))+0.000001<sin x", "@forall(x∈(0,3.2)) sin x>0", "@forall(x∈(0,2)) tan x>x", "@forall(x∈(0,((pi)/(2)))) ((sin x)/(x))<0.99999"],
    );
}

/// 偽のときは、確かめた反例を見せる
#[test]
fn counterexamples_are_shown() {
    for (row, part) in [
        ("f(x)= sin x;;@forall(x) @forall(y) (x<y⇒f(x)<=f(y))", "反例: x = "),
        ("f(x)= sin x;;@forall(a) @forall(b) @forall(t,0,1) f(ta+(1-t)b)<=tf(a)+(1-t)f(b)", "t = 1/2"),
    ] {
        let k = kind(row);
        assert!(k.starts_with("成り立たない（偽）") && k.contains(part), "{row}: {k}");
    }
}
