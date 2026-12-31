//! 番号を動く上限・下限の等式（core/src/textbook/index_bounds.rs）: 集合の形で書いた文と同じ答え。正しい行と、少しだけ違う行。
//! 前は $\sup_{n\in\mathbb N}a_n=1$ が「数値では決められません」、$\sup_na_n=1$ が「n を選ぶ集合が分かりません」の誤りだった

#[path = "common/view.rs"]
mod view;

use view::Sheet;

fn kind(rows: &[&str]) -> String {
    match Sheet::new(rows).set("line", true).read(rows.len() - 1) {
        Ok(l) => l.kind,
        Err(e) => format!("誤り: {e}"),
    }
}

fn check(want: &str, rows: &[&[&str]]) {
    let bad: Vec<String> = rows.iter().map(|r| (r, kind(r))).filter(|(_, k)| !k.starts_with(want)).map(|(r, k)| format!("{r:?}: {k}")).collect();
    assert!(bad.is_empty(), "{want} のはず:\n{}", bad.join("\n"));
}

const A: &str = "a_(n)=((n)/(n+1))";
const B: &str = "b_(n)=((1)/(n))";
const P: &str = "a_(n)=(-1)^(n)";
const Q: &str = "b_(n)=(-1)^(n+1)";

#[test]
fn true_bounds() {
    check(
        "成り立つ（真）",
        &[
            &[A, "@choicesup(n∈ℕ) a_(n)=1"],
            &[A, "@choicesup(n) a_(n)=1"],
            &[A, "@choiceinf(n) a_(n)=((1)/(2))"],
            &[A, "@choicesup(n) a_(n)<2"],
            &[A, B, "@choicesup(n) (a_(n)+b_(n))=((3)/(2))"],
            &[P, Q, "@choicesup(n) (a_(n)+b_(n))<@choicesup(n) a_(n)+@choicesup(n) b_(n)"],
            &["@choicesup(n∈ℕ) ((1)/(n))+@choiceinf(n∈ℕ) ((1)/(n))=1"],
            &["@choicesup(n∈ℕ) n=∞"],
            &["@choiceinf(n∈ℕ) (-n)=-∞"],
            &["@choicemax(n∈ℤ∩[1,∞)) ((1)/(n))=1"],
        ],
    );
}

#[test]
fn false_bounds() {
    check(
        "成り立たない（偽）",
        &[
            &[A, "@choicemax(n) a_(n)=1"],
            &[A, "@choicesup(n∈ℕ) a_(n)=2"],
            &[A, B, "@choicesup(n) (a_(n)+b_(n))=2"],
            &[P, Q, "@choicesup(n) (a_(n)+b_(n))=@choicesup(n) a_(n)+@choicesup(n) b_(n)"],
            &["@choicesup(n∈ℕ) ((1)/(n))=∞"],
            &["@choicemin(n∈ℤ∩[1,∞)) ((1)/(n))=0"],
        ],
    );
}

/// 0 番の行がある数列・漸化式だけの数列では、範囲や値を言い切らない
#[test]
fn unsettled_ranges_are_not_claimed() {
    let k = kind(&["a_(0)=5", "a_(n)=((1)/(n))", "@choicesup(n) a_(n)=1"]);
    assert!(!k.contains("（真）"), "{k}");
    let k = kind(&["a_(1)=1", "a_(n+1)=sqrt(a_(n)+2)", "@choicesup(n) a_(n)=2"]);
    assert!(!k.contains("（偽）"), "{k}");
}
