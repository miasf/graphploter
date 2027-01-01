//! 座標の文字だけの、関数の等式が恒等式なら、そう注に書く（core/src/views/function_identities.rs）。図は今までの「成り立つ点」のまま。
//! 方程式 $\sin x=\cos x$ には、真偽を言わない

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

#[test]
fn identities_are_told() {
    for rows in [
        &["sin 2x=2 sin x cos x"] as &[&str],
        &["sin ^(2)x+ cos ^(2)x=1"],
        &["cosh ^(2)x- sinh ^(2)x=1"],
        &["sin (x+y)= sin x cos y+ cos x sin y"],
        &["cos 3x=4 cos ^(3)x-3 cos x"],
        &["f(x)=((1)/(1+x^(2)))", "f(-x)=f(x)"],
        &["f(x)=((x)/(1+x^(2)))", "f(-x)=-f(x)"],
        &["f(x)=((x)/(1+x^(2)))", "f(((1)/(x)))=f(x)"],
        &["f(x)=x^(2)", "f(x+1)-f(x)=2x+1"],
        &["g(x)=e^(x)", "g(x+y)=g(x)g(y)"],
        &["h(x)= sin x", "h(x+2 pi)=h(x)"],
    ] {
        let got = kind(rows);
        assert!(got.contains("（真。恒等式）"), "{rows:?}: {got}");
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

/// 方程式・グラフ・定義の行には、真偽を足さない
#[test]
fn equations_stay_equations() {
    for rows in [&["sin x= cos x"] as &[&str], &["sin 2x= sin x"], &["y= sin x"], &["f(x)= sin x"], &["f(x)=x^(2)-1", "f(f(x))=x"], &["x sin y=y sin x+1"], &["sqrt(x^(2))=x"], &["ln (x^(2))=2 ln x+1"], &["E(x,y)=x^(2)+2y^(2)", "E(1,2)=E(x,y)"]] {
        let got = kind(rows);
        assert!(!got.contains("恒等式") && !got.contains("（真）") && !got.contains("（偽）"), "{rows:?}: {got}");
    }
}
