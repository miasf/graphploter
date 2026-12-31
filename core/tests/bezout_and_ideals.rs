//! 係数に文字のある 1 次の不定方程式（ベズーの等式）と、括弧の数で書いた整数の環のイデアル。真と偽を対で確かめる。

#[path = "common/view.rs"]
mod view;

use view::Sheet;

fn told(rows: &[&str], want: &str) {
    let k = rows.len() - 1;
    let kind = Sheet::new(rows).set("line", true).kind(k);
    assert!(kind.starts_with(want), "{rows:?}: {kind}");
}

const TRUE: &str = "成り立つ（真）";
const FALSE: &str = "成り立たない（偽）";

#[test]
fn linear_equations_with_letters_are_solved_by_the_gcd() {
    let all = "@forall(a∈ℤ) @forall(b∈ℤ) ";
    let some = "@exists(x∈ℤ) @exists(y∈ℤ) ";
    for (body, want) in [
        ("ax+by=gcd(a,b)", TRUE),
        ("ax+by=2 gcd(a,b)", TRUE),
        ("ax+by=a^(2)-3ab", TRUE),
        ("ax+by=1", FALSE),
        ("ax+by=a^(2)+1", FALSE),
        ("2ax+2by=gcd(a,b)", FALSE),
    ] {
        told(&[&format!("{all}{some}{body}")], want);
    }
    told(&["@forall(m∈ℕ) @forall(n∈ℕ) @exists(s∈ℤ) @exists(t∈ℤ) ms-nt=gcd(m,n)"], TRUE);
    told(&[&format!("{all}(gcd(a,b)=1⇒{some}ax+by=1)")], TRUE);
    told(&[&format!("{all}(gcd(a,b)=2⇒{some}ax+by=3)")], FALSE);
    told(&[&format!("@forall(a∈ℤ) {some}ax+(a+1)y=1")], TRUE);
    told(&[&format!("@forall(a∈ℤ) {some}ax+(a+2)y=1")], FALSE);
    // 自然数の範囲では、一般には解けない
    told(&["@forall(a∈ℕ) @forall(b∈ℕ) @exists(x∈ℕ) @exists(y∈ℕ) ax+by=gcd(a,b)"], FALSE);
}

#[test]
fn ideals_of_the_integers() {
    for (row, want) in [
        ("(4)+(6)=(2)", TRUE),
        ("(4)+(6)=ℤ", FALSE),
        ("(2)+(3)=ℤ", TRUE),
        ("(4)∩(6)=(12)", TRUE),
        ("(4)∩(6)=(24)", FALSE),
        ("(2)(3)=(2)∩(3)", TRUE),
        ("(2)(4)=(2)∩(4)", FALSE),
        ("(6)⊆(2)", TRUE),
        ("(2)⊆(6)", FALSE),
        // 数の計算のまま
        ("(1)+(2)=(3)", TRUE),
        ("(2)(3)=(7)", FALSE),
    ] {
        told(&[row], want);
    }
}
