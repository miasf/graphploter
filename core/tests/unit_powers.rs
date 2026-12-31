//! 負の数と $i$ を底にしたべき $(-1)^n$・$(-2)^n$・$i^n$・$e^{i\pi n}$ の、方程式・集合・整数の文。間の実数では値が無いので、
//! 「整数でない所に値が無い」ことから、整数の点まで無いと言わない。真と偽を対で確かめる。

#[path = "common/view.rs"]
mod view;

use graph_core::eval::Params;
use graph_core::exact::{evaluate, Outcome};
use view::Sheet;

const TRUE: &str = "成り立つ（真）";
const FALSE: &str = "成り立たない（偽）";

fn told(row: &str, want: &str) {
    let kind = Sheet::new(&[row]).set("line", true).kind(0);
    assert!(kind.starts_with(want), "{row}: {kind}");
}

fn solved(src: &str) -> String {
    let r = evaluate(src, &Params::new());
    match r.outcome {
        Outcome::Found(_) => r.latex,
        other => format!("{other:?}"),
    }
}

#[test]
fn equations_have_every_real_solution() {
    let all = "\\quad\\left(k\\in\\mathbb{Z}\\right)";
    let none = "\\text{実数の解はありません}";
    for (row, want) in [
        ("(-1)^(n)=1", format!("n=2k{all}")),
        ("(-1)^(n)=-1", format!("n=1+2k{all}")),
        ("(-1)^(n+1)=1", format!("n=1+2k{all}")),
        ("2(-1)^(n)+1=3", format!("n=2k{all}")),
        ("(-1)^(n)=2", none.into()),
        ("(-2)^(n)=4", "n=2".into()),
        ("(-2)^(n)=1/4", "n=-2".into()),
        ("(-2)^(n)=-4", none.into()),
        ("(-2)^(n)=3", none.into()),
        ("(-3)^(n)=-27", "n=3".into()),
        ("i^(n)=1", format!("n=4k{all}")),
        ("i^(n)=-1", format!("n=2+4k{all}")),
        ("i^(n)=i", format!("n=1+4k{all}")),
        ("(-i)^(n)=i", format!("n=3+4k{all}")),
        ("i^(n)=2", none.into()),
        ("e^(i pi n)=-1", format!("n=1+2k{all}")),
        ("cos(n pi)=1", format!("n=2k{all}")),
        ("e^(i x)=1", "x=2\\pi n\\quad\\left(n\\in\\mathbb{Z}\\right)".into()),
        ("e^(i x)=-1", "x=\\pi+2\\pi n\\quad\\left(n\\in\\mathbb{Z}\\right)".into()),
        ("2^(n)=8", "n=3".into()),
    ] {
        assert_eq!(solved(row), want, "{row}");
    }
}

#[test]
fn sets_of_integers_keep_their_isolated_points() {
    for (row, want) in [
        ("⦃n∣(n∈ℤ)∧((-1)^(n)=1)⦄=2ℤ", TRUE),
        ("⦃n∣(n∈ℤ)∧((-1)^(n)=1)⦄=⦃0⦄", FALSE),
        ("⦃n∣(n∈ℤ)∧((-1)^(n)=1)⦄⊆4ℤ", FALSE),
        ("⦃n∣(n∈ℤ)∧((-1)^(n)=-1)⦄⊆2ℤ+1", TRUE),
        ("⦃n∣(n∈ℕ)∧((-1)^(n)=1)⦄=2ℕ", TRUE),
        ("⦃n∣(n∈ℕ)∧((-1)^(n)=1)⦄=4ℕ", FALSE),
        ("⦃n∣(n∈ℤ)∧(i^(n)=1)⦄=4ℤ", TRUE),
        ("⦃n∣(n∈ℤ)∧(i^(n)=1)⦄⊆8ℤ", FALSE),
        ("⦃n∣(n∈ℤ)∧(i^(n)=i)⦄=4ℤ+1", TRUE),
        ("⦃n∣(n∈ℤ)∧(i^(n)=i)⦄=4ℤ+3", FALSE),
        ("⦃n∣(n∈ℤ)∧((-2)^(n)=4)⦄=∅", FALSE),
        ("⦃n∣(n∈ℤ)∧((-2)^(n)=4)⦄=⦃3⦄", FALSE),
        ("⦃n∣(n∈ℕ)∧((-2)^(n)>0)⦄⊆4ℤ", FALSE),
        ("⦃n∣(n∈ℤ)∧(n^(n)=1/4)⦄=∅", FALSE),
        ("⦃n∣(n∈ℕ)∧(n^(n)=4)⦄=⦃2⦄", TRUE),
        ("⦃n∣(n∈ℤ)∧(mod((n^(2))-(1),8)=0)⦄=2ℤ+1", TRUE),
        ("⦃n∣(n∈ℤ)∧(mod((n^(2))-(0),4)=0)⦄=4ℤ", FALSE),
        ("⦃x∣(x∈ℝ)∧(2^(x)=8)⦄=⦃3⦄", TRUE),
    ] {
        told(row, want);
    }
    // 図も、空集合とは言わない
    let kind = Sheet::new(&["⦃n∣(n∈ℤ)∧((-1)^(n)=1)⦄"]).set("line", true).kind(0);
    assert!(!kind.contains("空集合"), "{kind}");
    told("⦃n∣(n∈ℤ)∧(0<=n)∧(n<=100)∧((-1)^(n)=1)⦄", "有限集合（51 個");
}

#[test]
fn statements_about_integers_become_congruences() {
    for (body, want) in [
        ("i^(n)=1⇔4∣n", TRUE),
        ("i^(n)=1⇔2∣n", FALSE),
        ("e^((2 pi i n)/(6))=1⇔6∣n", TRUE),
        ("e^((2 pi i n)/(6))=1⇒4∣n", FALSE),
        ("i^(n+2)=-i^(n)", TRUE),
        ("i^(n+2)=i^(n)", FALSE),
        ("floor((n)/(2))=(2n-1+(-1)^(n))/(4)", TRUE),
        ("floor((n)/(2))=(2n+1+(-1)^(n))/(4)", FALSE),
    ] {
        told(&format!("@forall(n∈ℤ) {body}"), want);
    }
    told("@exists(n∈ℤ) (i^(n)=-1)∧(3∣n)", TRUE);
    told("@exists(n∈ℤ) (i^(n)=-1)∧((-1)^(n)=-1)", FALSE);
}

#[test]
fn multiples_are_read_in_ranges_and_in_listed_statements() {
    for (row, want) in [
        ("@forall(n∈4ℤ) i^(n)=1", TRUE),
        ("@forall(n∈2ℤ) i^(n)=1", FALSE),
        ("@forall(n∈4ℤ+1) i^(n)=i", TRUE),
        ("@forall(n∈⦃4,8⦄) n∈4ℤ", TRUE),
        ("@forall(n∈⦃1,2⦄) n∈4ℤ", FALSE),
        ("@exists(n∈⦃1,2,3⦄) n∈3ℤ", TRUE),
        ("@exists(n∈⦃1,2⦄) n∈3ℤ", FALSE),
        ("@forall(n∈⦃n∣(n∈ℤ)∧(i^(n)=1)⦄) n∈4ℤ", TRUE),
        ("@forall(n∈⦃n∣(n∈ℤ)∧(i^(n)=1)⦄) n∈8ℤ", FALSE),
    ] {
        told(row, want);
    }
}
