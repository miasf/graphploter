//! ε–δ・ε–N の文で省いた ∀（judge/implied.rs）。∀ を書いた文と同じ答えになること、点の文字には補わないこと
#[path = "common/view.rs"]
mod view;
use view::Sheet;

fn read(rows: &[&str]) -> (String, String) {
    match Sheet::new(rows).set("line", true).read(rows.len() - 1) {
        Ok(l) => (l.kind.clone(), l.kind),
        Err(e) => (format!("誤り: {e}"), String::new()),
    }
}

#[track_caller]
fn judged(truth: bool, rows: &[&str]) {
    let (k, all) = read(rows);
    assert!(k.starts_with(if truth { "成り立つ（真）" } else { "成り立たない（偽）" }), "{rows:?}: {k}");
    assert!(all.contains("∀ が省かれている"), "{rows:?} の注: {all}");
}

const E: &str = "@forall({varepsilon}∈(0,∞))";

#[test]
fn epsilon_delta() {
    let row = |f: &str| format!("{E} @exists({{delta}}∈(0,∞)) (abs(x)<{{delta}} ⇒ abs({f})<{{varepsilon}})");
    judged(true, &[&row("x^(2)")]);
    judged(true, &[&row("3x")]);
    judged(false, &[&row("x^(2)+1")]);
    // 文字を変えても
    judged(true, &[&format!("{E} @exists({{delta}}∈(0,∞)) (abs(t-1)<{{delta}} ⇒ abs(2t-2)<{{varepsilon}})")]);
    judged(false, &[&format!("{E} @exists({{delta}}∈(0,∞)) (abs(t-1)<{{delta}} ⇒ abs(2t-3)<{{varepsilon}})")]);
}

#[test]
fn epsilon_n() {
    let row = |a: &str| format!("{E} @exists(N∈ℕ) (n>=N ⇒ abs({a})<{{varepsilon}})");
    judged(true, &[&row("((1)/(n))")]);
    judged(false, &[&row("1+((1)/(n))")]);
}

/// 極限の定義の文は、極限の正確な値で（judge/limit_forms.rs）。書いた ∀ でも、省いた ∀ でも
#[test]
fn limits_by_definition() {
    let claim = |truth: bool, premise: &str, near: &str, g: &str, v: &str| {
        for all in ["@forall(x) ", ""] {
            let row = format!("{E} {near} {all}({premise} ⇒ abs({g}-({v}))<{{varepsilon}})");
            let (k, _) = read(&[&row]);
            assert!(k.starts_with(if truth { "成り立つ（真）" } else { "成り立たない（偽）" }), "{row}: {k}");
        }
    };
    let (d, m) = ("@exists({delta}∈(0,∞))", "@exists(M∈(0,∞))");
    claim(true, "0<abs(x)<{delta}", d, "(sin x)/(x)", "1");
    claim(false, "0<abs(x)<{delta}", d, "(sin x)/(x)", "0.999");
    claim(true, "0<abs(x)<{delta}", d, "(1-cos x)/(x^(2))", "1/2");
    claim(false, "0<abs(x)<{delta}", d, "(1-cos x)/(x^(2))", "0.4999");
    claim(true, "x>M", m, "arctan x", "pi/2");
    claim(false, "x>M", m, "arctan x", "1.57");
    claim(true, "x<-M", m, "arctan x", "-pi/2");
    claim(false, "x<-M", m, "arctan x", "pi/2");
    // 右からと左からで違う極限
    claim(true, "0<x<{delta}", d, "arctan ((1)/(x))", "pi/2");
    claim(false, "-{delta}<x<0", d, "arctan ((1)/(x))", "pi/2");
    let n = |v: &str| read(&[&format!("{E} @exists(N∈ℕ) @forall(n∈ℤ∩[N,∞)) abs((1+((1)/(n)))^(n)-{v})<{{varepsilon}}")]).0;
    assert!(n("e").starts_with("成り立つ（真）"), "{}", n("e"));
    assert!(n("2.718").starts_with("成り立たない（偽）"), "{}", n("2.718"));
    // 点 x = 0 も条件に入り、そこで値が無い文は、真とも偽とも言わない
    let (k, _) = read(&[&format!("{E} {d} @forall(x) (abs(x)<{{delta}} ⇒ abs((sin x)/(x)-1)<{{varepsilon}})")]);
    assert!(k.contains("決められません"), "{k}");
}

/// 点の文字 a には補わない（一様連続の文にしない）。書いてある ∀ の文は、そのまま
#[test]
fn points_stay_free() {
    let (k, _) = read(&[&format!("{E} @exists({{delta}}∈(0,∞)) (abs(x-a)<{{delta}} ⇒ abs(x^(2)-a^(2))<{{varepsilon}})")]);
    assert!(!k.starts_with("成り立"), "{k}");
    let (k, all) = read(&[&format!("{E} @exists({{delta}}∈(0,∞)) @forall(x) (abs(x)<{{delta}} ⇒ abs(x^(2))<{{varepsilon}})")]);
    assert!(k.starts_with("成り立つ（真）") && !all.contains("省かれている"), "{k} {all}");
}
