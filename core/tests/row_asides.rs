//! 図を描く行に添える、「どの点でも成り立つか」の答え（`high_rows/asides.rs`）。図の種類の文は変わらないこと、真と偽の対。答えは手計算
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
fn told(truth: bool, figure: &str, rows: &[&str]) {
    let k = kind(rows);
    assert!(k.starts_with(figure), "{rows:?}: {k}");
    assert_eq!((k.contains("（真）"), k.contains("（偽）")), (truth, !truth), "{rows:?}: {k}");
}

#[test]
fn implications_without_a_quantifier() {
    let region = "不等式の領域";
    told(true, region, &["x>2⇒x^(2)>4"]);
    told(false, region, &["x^(2)>4⇒x>2"]);
    told(true, region, &["x=2⇒x^(2)=4"]);
    told(false, region, &["x^(2)=4⇒x=2"]);
    told(true, region, &["x>y⇒x+1>y"]);
    told(false, region, &["x>y⇒x>y+1"]);
    told(false, region, &["x^(2)=4⇔x=2"]);
    // スライダーの値で変わる
    let at = |a: f64| Sheet::new(&["x>a⇒x>2"]).set("line", true).param("a", a).read(0).unwrap().kind;
    assert!(at(3.0).contains("（真）") && at(1.0).contains("（偽）"), "{} {}", at(3.0), at(1.0));
}
