//! 漸化式と一般項のように、同じ数列を 2 行で書いたとき: どちらの行も点を描き、同じ数列かを言う

#[path = "common/view.rs"]
mod view;
use view::Sheet;

const FIBONACCI: &str = "F_(n+2)=F_(n+1)+F_(n)";
const BINET: &str = "F_(n)=((1)/(sqrt(5)))((((1+ sqrt(5))/(2)))^(n)-(((1- sqrt(5))/(2)))^(n))";
const LUCAS: &str = "F_(n)=((1)/(sqrt(5)))((((1+ sqrt(5))/(2)))^(n)+(((1- sqrt(5))/(2)))^(n))";
const BELL: &str = "B_(n+1)= @sum(k,0,n) nCr(n,k) B_(k)";
const DOBINSKI: &str = "B_(n)=((1)/(e)) @sum(k,0,∞) ((k^(n))/(k!))";

fn sheet(rows: &[&str]) -> Sheet {
    let first = if rows[0].starts_with('F') { [("F1", 1.0), ("F2", 1.0)].to_vec() } else { [("B0", 1.0)].to_vec() };
    first.into_iter().fold(Sheet::new(rows), |s, (n, v)| s.param(n, v))
}

#[test]
fn both_rows_draw_their_points() {
    for rows in [[FIBONACCI, BINET], [BINET, FIBONACCI], [BELL, DOBINSKI], [DOBINSKI, BELL]] {
        for k in 0..2 {
            assert!(!sheet(&rows).mesh(k).positions().is_empty(), "{rows:?} の {k} 行目に点が無い");
        }
    }
}

#[test]
fn the_same_sequence_is_proved() {
    for rows in [[FIBONACCI, BINET], [BINET, FIBONACCI], [BELL, DOBINSKI], [DOBINSKI, BELL]] {
        let k = sheet(&rows).kind(1);
        assert!(k.contains("どの番号でも同じ（真）"), "{rows:?}: {k}");
    }
}

#[test]
fn another_sequence_is_told_apart() {
    for rows in [[FIBONACCI, LUCAS], [BELL, "B_(n)=((2)/(e)) @sum(k,0,∞) ((k^(n))/(k!))"]] {
        let k = sheet(&rows).kind(1);
        assert!(k.contains("違う数列です"), "{rows:?}: {k}");
        assert!(!sheet(&rows).mesh(1).positions().is_empty());
    }
}
