//! ε–δ・ε–N の文で省いた ∀（judge/implied.rs）。∀ を書いた文と同じ答えになること、点の文字には補わないこと
#[path = "common/view.rs"]
mod view;
use view::Sheet;

fn read(rows: &[&str]) -> (String, String) {
    match Sheet::new(rows).set("line", true).read(rows.len() - 1) {
        Ok(l) => (l.kind.clone(), format!("{l:?}")),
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

/// 点の文字 a には補わない（一様連続の文にしない）。書いてある ∀ の文は、そのまま
#[test]
fn points_stay_free() {
    let (k, _) = read(&[&format!("{E} @exists({{delta}}∈(0,∞)) (abs(x-a)<{{delta}} ⇒ abs(x^(2)-a^(2))<{{varepsilon}})")]);
    assert!(!k.starts_with("成り立"), "{k}");
    let (k, all) = read(&[&format!("{E} @exists({{delta}}∈(0,∞)) @forall(x) (abs(x)<{{delta}} ⇒ abs(x^(2))<{{varepsilon}})")]);
    assert!(k.starts_with("成り立つ（真）") && !all.contains("省かれている"), "{k} {all}");
}
