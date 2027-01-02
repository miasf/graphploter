//! 決めた関数の性質 $f(-x)=f(x)$ が成り立たないとき、外れる点を注に書く（core/src/views/function_identities.rs）。図は今までの「成り立つ点」のまま。
//! 成り立つ等式と、方程式 $f(f(x))=x$・$\sin x=\cos x$ には、何も足さない

#[path = "common/view.rs"]
mod view;

use view::Sheet;

fn kind(rows: &[&str]) -> String {
    graph_core::mesh::set_fixed_timing(true);
    match Sheet::new(rows).set("line", true).read(rows.len() - 1) {
        Ok(l) => l.kind,
        Err(e) => format!("誤り: {e}"),
    }
}

/// 両辺とも決めた関数の値の等式が違えば、外れる点を書く
#[test]
fn broken_symmetries_are_told() {
    for rows in [
        &["f(x)=((x)/(1+x^(2)))", "f(-x)=f(x)"],
        &["f(x)=x^(2)+x", "f(-x)=f(x)"],
        &["f(x)=x^(3)+1", "f(-x)=-f(x)"],
        &["g(x)=x^(2)", "g(x+y)=g(x)+g(y)"],
        &["h(x)= sin x", "h(x+ pi)=h(x)"],
    ] {
        let got = kind(rows);
        assert!(got.contains("恒等式としては偽"), "{rows:?}: {got}");
    }
}

/// 決めた関数の偶奇・周期・和の公式が、どこでも成り立つとき
#[test]
fn identities_of_defined_functions_are_true() {
    for rows in [&["f(x)=((1)/(1+x^(2)))", "f(-x)=f(x)"], &["f(x)=((x)/(1+x^(2)))", "f(-x)=-f(x)"], &["g(x)=e^(x)", "g(x+y)=g(x)g(y)"], &["h(x)= sin x", "h(x+2 pi)=h(x)"]] {
        let got = kind(rows);
        assert!(got.contains("（真）。恒等式です") && !got.contains("（偽）"), "{rows:?}: {got}");
    }
}

/// 方程式・グラフ・定義の行には、真偽を足さない
#[test]
fn equations_stay_equations() {
    for rows in [&["sin x= cos x"] as &[&str], &["sin 2x= sin x"], &["y= sin x"], &["f(x)= sin x"], &["f(x)=x^(2)-1", "f(f(x))=x"], &["x sin y=y sin x+1"], &["sqrt(x^(2))=x"], &["ln (x^(2))=2 ln x+1"], &["E(x,y)=x^(2)+2y^(2)", "E(1,2)=E(x,y)"]] {
        let got = kind(rows);
        assert!(!got.contains("恒等式") && !got.contains("（真）") && !got.contains("（偽）"), "{rows:?}: {got}");
    }
}
