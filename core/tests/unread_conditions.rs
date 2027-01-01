//! 読めない条件の行を飛ばして「偽」と言わないこと（textbook/inner_products.rs）と、全微分の d を数の文字と読まないこと（textbook/motions.rs）

#[path = "common/view.rs"]
mod view;

use view::Sheet;

fn kind(rows: &[&str]) -> String {
    match Sheet::new(rows).set("line", true).read(rows.len() - 1) {
        Ok(l) => l.kind,
        Err(e) => format!("誤り: {e}"),
    }
}

#[test]
fn a_cross_product_condition_is_used() {
    let claim = "abs( {vec_a} * {vec_b} )= abs( {vec_a} ) abs( {vec_b} )";
    let k = kind(&["{vec_a} × {vec_b} =0", claim]);
    assert!(k.contains("（真）"), "{k}");
    // 条件が無ければ、偽
    let k = kind(&[claim]);
    assert!(k.contains("（偽）"), "{k}");
}

#[test]
fn total_differentials_are_forms() {
    let k = kind(&["f(x,y)=x^(2)y", "df= @diff(x) f dx+ @diff(y) f dy"]);
    assert!(k.contains("（真）"), "{k}");
    let k = kind(&["f(x,y)=x^(2)y", "df= @diff(x) f dx- @diff(y) f dy"]);
    assert!(k.contains("（偽）"), "{k}");
}
