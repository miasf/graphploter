//! 差が ℤ・cℤ・ℚ に入るという関係の文（実数を動く文字のまま）: ℝ/ℤ・ℝ/ℚ の同値関係

#[path = "common/view.rs"]
mod view;
use view::Sheet;

fn all(rows: &[(&[&str], bool)]) {
    for (lines, truth) in rows {
        let k = Sheet::new(lines).set("line", true).kind(lines.len() - 1);
        assert!(k.starts_with(if *truth { "成り立つ（真）" } else { "成り立たない（偽）" }), "{lines:?}: {k}");
    }
}

#[test]
fn differences_in_the_integers() {
    all(&[
        (&["@forall(a) @forall(b) (a-b∈ℤ⇒b-a∈ℤ)"], true),
        (&["@forall(a) @forall(b) @forall(c) (a-b∈ℤ∧b-c∈ℤ⇒a-c∈ℤ)"], true),
        (&["@forall(a) @forall(b) (a-b∈ℤ⇒a+b∈ℤ)"], false),
        (&["@forall(a) @forall(b) @forall(c) (a-b∈ℤ∧b-c∈ℤ⇒a+c∈ℤ)"], false),
        (&["@forall(a) @forall(b) (a-b∈ℤ⇒2a-2b∈ℤ)"], true),
        (&["@forall(a) @forall(b) (2a-2b∈ℤ⇒a-b∈ℤ)"], false),
        (&["@forall(a) (a∈ℤ⇒a+((1)/(2))∈ℤ)"], false),
        (&["@forall(a) (2a∈ℤ∧3a∈ℤ⇒a∈ℤ)"], true),
        (&["@forall(a) (4a∈ℤ∧6a∈ℤ⇒a∈ℤ)"], false),
        (&["@forall(a) (a+((1)/(2))∈ℤ⇒2a∈ℤ)"], true),
    ]);
}

#[test]
fn relations_with_a_name() {
    let r = "a∼b⇔a-b∈ℤ";
    all(&[
        (&[r, "@forall(a) a∼a"], true),
        (&[r, "@forall(a) @forall(b) (a∼b⇒b∼a)"], true),
        (&[r, "@forall(a) @forall(b) @forall(c) (a∼b∧b∼c⇒a∼c)"], true),
        (&["a∼b⇔a+b∈ℤ", "@forall(a) @forall(b) @forall(c) (a∼b∧b∼c⇒a∼c)"], false),
        (&["a∼b⇔a-b∈3ℤ", "@forall(a∈ℤ) @forall(b∈ℤ) (a∼b⇒b∼a)"], true),
        (&["a∼b⇔a-b∈3ℤ", "@forall(a∈ℤ) @forall(b∈ℤ) @forall(c∈ℤ) (a∼b∧b∼c⇒a∼c)"], true),
        (&["a∼b⇔a+b∈3ℤ", "@forall(a∈ℤ) @forall(b∈ℤ) @forall(c∈ℤ) (a∼b∧b∼c⇒a∼c)"], false),
    ]);
}

#[test]
fn differences_in_the_rationals() {
    all(&[
        (&["@forall(a) @forall(b) (a-b∈ℚ⇒b-a∈ℚ)"], true),
        (&["@forall(a) @forall(b) @forall(c) (a-b∈ℚ∧b-c∈ℚ⇒a-c∈ℚ)"], true),
        (&["@forall(a) @forall(b) (a-b∈ℚ⇒a∈ℚ)"], false),
        (&["@forall(a) @forall(b) (a-b∈ℤ⇒((a-b)/(3))∈ℚ)"], true),
        (&["@forall(a) @forall(b) (a-b∈ℚ⇒a-b∈ℤ)"], false),
    ]);
}
