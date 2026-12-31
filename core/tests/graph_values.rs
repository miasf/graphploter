//! グラフの行 $y=x^2$（画面は $y(x)=x^2$ もこの形で送る）の関数の値 $y(3)$・$y'(1)$・$\int_0^1y(x)\,dx$ と、積のままの $y(1-y)$

#[path = "common/view.rs"]
mod view;

use view::Sheet;

fn sheet(lines: &[&str]) -> Sheet {
    Sheet::new(lines).set("line", true)
}

fn kind(lines: &[&str]) -> String {
    match sheet(lines).read(lines.len() - 1) {
        Ok(l) => l.kind,
        Err(e) => format!("誤り: {e}"),
    }
}

#[test]
fn values_of_a_graph() {
    for (row, truth) in [
        ("y(3)=9", true),
        ("y(3)=8", false),
        ("y'(1)=2", true),
        ("y'(1)=3", false),
        ("@int(x,0,1)(y(x))=(1)/(3)", true),
        ("@int(x,0,1)(y(x))=(1)/(2)", false),
        ("@lim(x,2) y(x)=4", true),
        ("@forall(x∈ℝ) y(-x)=y(x)", true),
        ("@forall(x∈ℝ) y(x)>0", false),
        ("@forall(t∈ℝ) y(t)=t^(2)", true),
    ] {
        for head in ["y=x^(2)", "y(x)=x^(2)"] {
            let k = kind(&[head, row]);
            assert!(k.starts_with(if truth { "成り立つ（真）" } else { "成り立たない（偽）" }), "{head} {row}: {k}");
        }
    }
    for (row, truth) in [("z(1,2)=5", true), ("z(1,2)=4", false), ("@forall(x∈ℝ) @forall(y∈ℝ) z(x,y)=z(y,x)", true)] {
        let k = kind(&["z=x^(2)+y^(2)", row]);
        assert!(k.starts_with(if truth { "成り立つ（真）" } else { "成り立たない（偽）" }), "{row}: {k}");
    }
}

/// 束縛されていない座標の入る括弧・同じ文字の行が 2 本ある一覧・微分方程式のある一覧は、今までどおり
#[test]
fn products_and_conditions_stay() {
    for rows in [&["y=x^(2)", "y(1-y)=0"][..], &["y=x^(2)", "y(x+1)=3"], &["y=x^(2)", "y=x+1", "y(3)=9"]] {
        assert_eq!(kind(rows), "陰関数", "{rows:?}");
    }
    let k = kind(&["y=e^(x)", "y'=y"]);
    assert!(k.starts_with("常微分方程式"), "{k}");
}

/// 引数を略した $\int_0^1y\,dx$ の y は、グラフの行の関数。積分の外に y のある行・y での積分のある行は、座標のまま
#[test]
fn an_integral_of_y_reads_the_graph_row() {
    for (row, truth) in [
        ("@int(x,0,1)(y) =((1)/(3))", true),
        ("@int(x,0,1)(y) =((1)/(2))", false),
        ("@int(x,0,1)(y(1-y))=((2)/(15))", true),
        ("((@int(x,0,1)(xy))/(@int(x,0,1)(y)))=((3)/(4))", true),
        ("((@int(x,0,1)(xy))/(@int(x,0,1)(y)))=((2)/(3))", false),
        ("@int(x,0,1)(@int(y,0,x)(y))=((1)/(6))", true),
    ] {
        for head in ["y=x^(2)", "y(x)=x^(2)"] {
            let k = kind(&[head, row]);
            assert!(k.starts_with(if truth { "成り立つ（真）" } else { "成り立たない（偽）" }), "{head} {row}: {k}");
        }
    }
    // 名前を付けた体積 V=π∫y²dx と、それを使う行
    for (row, truth) in [("V-((pi)/(5))=0", true), ("V-((pi)/(4))=0", false)] {
        let k = kind(&["y=x^(2)", "V= pi @int(x,0,1)(y^(2))", row]);
        assert!(k.starts_with(if truth { "成り立つ（真）" } else { "成り立たない（偽）" }), "{row}: {k}");
    }
    for rows in [&["y=x^(2)", "y=@int(x,0,1)(xy)"][..], &["@int(x,0,1)(y) =((1)/(3))"], &["y=x^(2)", "y=x+1", "@int(x,0,1)(y) =((1)/(3))"]] {
        let k = kind(rows);
        assert!(k.starts_with("陰関数"), "{rows:?}: {k}");
    }
}
