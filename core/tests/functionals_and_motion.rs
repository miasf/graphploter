//! 式を関数として渡す汎関数 $J(x^2)$（$J(f)=\int_0^1f'(x)^2dx$）と、$x(t)$ を使って決めた速さ・エネルギー

#[path = "common/view.rs"]
mod view;
use view::Sheet;

fn truth(rows: &[&str]) -> (Option<bool>, String) {
    let k = Sheet::new(rows).set("line", true).read(rows.len() - 1).map(|l| l.kind).unwrap_or_else(|e| e);
    ([("成り立つ（真）", true), ("（偽）", false)].iter().find(|p| k.contains(p.0)).map(|p| p.1), k)
}

#[test]
fn an_expression_is_passed_as_a_function() {
    let energy = "J(f)= @int(x,0,1)(f'(x)^(2))";
    let size = "J(f)= @int(x,0,1)(f(x)^(2))";
    let pair = "B(f,g)= @int(x,-1,1)(f(x)g(x))";
    for (rows, want) in [
        ([energy, "J(x^(2))=((4)/(3))"], true),
        ([energy, "J(x^(2))=((5)/(3))"], false),
        ([energy, "J(x)=1"], true),
        ([size, "J(t^(2))=((1)/(5))"], true),
        ([size, "J(e^(x))=((e^(2)-1)/(2))"], true),
        ([size, "J(3)=9"], true),
        ([pair, "B(x,x^(2))=0"], true),
        ([pair, "B(x,x^(2))=1"], false),
        (["E(f)=f(1)", "E(x+1)=2"], true),
        (["E(f)=f(1)", "E(x+1)=1"], false),
    ] {
        // 画面と同じに、自分の行を定義として渡さない
        let k = Sheet::new(&rows).set("line", true).read(1).map(|l| l.kind).unwrap_or_else(|e| e);
        assert!(k.contains(if want { "成り立つ（真）" } else { "（偽）" }), "{rows:?}: {k}");
    }
}

#[test]
fn quantities_of_a_motion() {
    let (x, y) = ("x(t)= cos t", "y(t)= sin t");
    for (rows, want) in [
        (&[x, "E(t)=((1)/(2))x'(t)^(2)+((1)/(2))x(t)^(2)", "E'(t)=0"][..], true),
        (&[x, "E(t)=((1)/(2))x'(t)^(2)-((1)/(2))x(t)^(2)", "E'(t)=0"], false),
        (&[x, y, "A(t)=x(t)y'(t)-x'(t)y(t)", "A(t)=1"], true),
        (&[x, y, "A(t)=x(t)y'(t)-x'(t)y(t)", "A(t)=2"], false),
        (&[x, y, "v(t)= sqrt(x'(t)^(2)+y'(t)^(2))", "v(1)=1"], true),
    ] {
        let (got, k) = truth(rows);
        assert_eq!(got, Some(want), "{rows:?}: {k}");
    }
}

#[test]
fn roots_of_negative_quotients_keep_their_branch() {
    // [2, 3] では、左は +i∫、右は −i∫
    let (got, k) = truth(&["@int(x,2,3)(sqrt(((1)/(1-x^(2))))) = @int(x,2,3)(((1)/(sqrt(1-x^(2)))))"]);
    assert_ne!(got, Some(true), "{k}");
    let (got, k) = truth(&["@int(x,-1,1)(sqrt(1+((x^(2))/(1-x^(2))))) = pi"]);
    assert_eq!(got, Some(true), "{k}");
}
