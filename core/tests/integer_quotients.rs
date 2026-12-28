//! 整数の台を関係で割った商 $\mathbb Z/{\sim}$（`views/quotient/integers.rs`）。類の数は、周期を示せたときだけ言う
//! 期待値は手計算（式は計算エンジンの文）
#[path = "common/sets.rs"]
mod sets;

use sets::Sets;

fn list(rows: &[&str]) -> Sets {
    rows.iter().fold(Sets::new().set("line=true"), |s, r| s.def(r))
}

#[track_caller]
fn says(rows: &[&str], line: &str, part: &str) {
    let k = list(rows).shape(line).kind;
    assert!(k.contains(part), "{rows:?} {line}: {k}");
}

const FOUR: &str = "a∼b⇔mod(a-b,4)=0";

#[test]
fn classes_are_counted_by_a_proved_period() {
    says(&[FOUR], "ℤ/(∼)", "（4 個の類）");
    says(&[FOUR], "ℤ/∼", "（4 個の類）");
    says(&[FOUR], "(ℤ∩[0,∞))/(∼)", "（4 個の類）");
    // 2 乗の余り 0, 1, 4 で 3 つ
    says(&["a∼b⇔mod(a^2-b^2,5)=0"], "ℤ/(∼)", "（3 個の類）");
    says(&["a∼b⇔mod(a-b,2)=0∧mod(a-b,3)=0"], "ℤ/(∼)", "（6 個の類）");
}

#[test]
fn relations_written_in_place() {
    says(&[], "ℤ/(mod((a)-(b),6)=0)", "（6 個の類）");
    says(&[], "ℤ/(n∼n+4)", "（4 個の類）");
    says(&[], "ℕ/(mod((a)-(b),3)=0)", "（3 個の類）");
}

#[test]
fn numbers_of_classes_in_claims() {
    says(&[FOUR], "abs(ℤ/(∼))=4", "成り立つ（真）");
    says(&[FOUR], "abs(ℤ/(∼))=5", "成り立たない（偽）");
}

#[test]
fn endless_classes_are_not_counted() {
    for (rows, line) in [(&["a∼b⇔a^2=b^2"][..], "ℤ/(∼)"), (&[], "ℤ/(n∼-n)")] {
        let s = list(rows).shape(line);
        assert!(!s.kind.contains("個の類）"), "{line}: {}", s.kind);
        assert!(s.kind.contains("類に分けた図"), "{line}: {}", s.kind);
    }
    assert!(list(&["a∼b⇔a^2=b^2"]).read("abs(ℤ/(∼))=7").is_err());
    // 反射律が壊れた関係は、例を付けて断る
    let e = list(&["a∼b⇔a<b"]).read("ℤ/(∼)").err().unwrap();
    assert!(e.contains("反射律"), "{e}");
}

#[test]
fn groups_and_divisions_stay_as_they_were() {
    says(&[], "ℤ/4ℤ", "円周の上の点");
    says(&["X=(⦃1,2,3,4,5,6⦄)", "a∼b⇔mod(a-b,2)=0"], "X/(∼)", "商 X/∼（2 個の類）");
}
