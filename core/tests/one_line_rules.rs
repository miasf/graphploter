//! 1 行にまとめた漸化式（`one_line_rules.rs`）と、点の成分・符号の記号の値の主張。
//! 同じ数列を、1 行・2 行・順を替えて・番号をずらして書いた形が同じ答えになることを、真と偽の対で確かめる。答えは手計算
#[path = "common/view.rs"]
mod view;
use view::Sheet;

fn kind(rows: &[&str]) -> String {
    match Sheet::new(rows).read(rows.len() - 1) {
        Ok(l) => l.kind,
        Err(e) => format!("誤り: {e}"),
    }
}

#[track_caller]
fn judged(truth: bool, rows: &[&str]) {
    let k = kind(rows);
    let want = if truth { "（真）" } else { "（偽）" };
    assert!(k.contains(want), "{rows:?}: {k}");
}

#[test]
fn starts_may_come_first() {
    // 2, 6, 18, 54
    for row in ["a_1=2, a_(n+1)=3a_(n)", "a_1=2,a_(n)=3a_(n-1),n>=2", "a_(n+1)=3a_(n),a_1=2", "a_(1)=2,a_(n)=3a_(n-1),n>1", "a_1=2, a_(n)=3a_(n-1), n=[2,3,…]"] {
        judged(true, &[row, "a_4+0=54"]);
        judged(false, &[row, "a_4+0=53"]);
        // 値を書いた行（画面ではスライダーになる）も、式で決まる値と比べる
        judged(true, &[row, "a_4=54"]);
        judged(false, &[row, "a_4=53"]);
        judged(true, &[row, "@forall(n∈ℕ) a_(n)=2*3^(n-1)"]);
        judged(false, &[row, "@forall(n∈ℕ) a_(n)=2*3^(n)"]);
        assert!(kind(&[row]).starts_with("a の定義（数列"), "{row}: {}", kind(&[row]));
    }
}

#[test]
fn several_starts() {
    // 1, 1, 2, 3, 5, 8, 13, 21, 34, 55
    for row in ["a_(n+2)=a_(n+1)+a_(n), a_1=a_2=1", "a_1=1, a_2=1,a_(n+2)=a_(n+1)+a_(n)", "a_1=a_2=1,a_(n)=a_(n-1)+a_(n-2),n>=3"] {
        judged(true, &[row, "a_10=55"]);
        judged(false, &[row, "a_10=54"]);
    }
    // 名前と初めの番号を変えて: 0, 1, 1, 2, 3, 5, 8
    judged(true, &["F_0=0,F_1=1,F_(n)=F_(n-1)+F_(n-2)", "F_6=8"]);
    judged(false, &["F_0=0,F_1=1,F_(n)=F_(n-1)+F_(n-2)", "F_6=13"]);
}

/// 初項と規則の番号がつながらない行は、直さない
#[test]
fn a_gap_is_not_filled() {
    for row in ["a_1=2, a_(n)=3a_(n-1),n>=4", "a_1=1,a_3=2,a_(n+1)=a_(n)"] {
        let k = kind(&[row, "a_4+0=54"]);
        assert!(!k.contains("（真）") && !k.contains("（偽）"), "{row}: {k}");
    }
}

#[test]
fn braces_around_the_sequence() {
    judged(true, &["@fracpart(a_(n)) =(2n+1)", "a_5=11"]);
    judged(false, &["@fracpart(a_(n)) =(2n+1)", "a_5=10"]);
    judged(true, &["@fracpart(b_(k)) =(k^(2))", "b_3+0=9"]);
}

#[test]
fn components_of_a_point() {
    for (rows, yes, no) in [(&["a=(1,2,3)"][..], "a_2=2", "a_2=3"), (&["x=(1,2,3)"], "x_3=3", "x_3=1"), (&["a=(1,2,3)", "b=2a"], "b_2=4", "b_2=2"), (&["n=(1/2,5)"], "n_1=1/2", "n_1=5")] {
        judged(true, &[rows, &[yes]].concat());
        judged(false, &[rows, &[no]].concat());
    }
}

#[test]
fn values_of_the_sign_symbol() {
    for (row, truth) in [("{varepsilon}_123=1", true), ("{varepsilon}_132=1", false), ("{varepsilon}_132=-1", true), ("{varepsilon}_112=0", true), ("{epsilon}_231=1", true), ("{varepsilon}_1243=-1", true), ("{varepsilon}_1243=1", false)] {
        judged(truth, &[row]);
    }
}
