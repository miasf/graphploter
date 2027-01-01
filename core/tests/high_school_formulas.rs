//! 高校・大学初年の式を、教科書の書き方のまま入れた行の答え合わせ。表は `data/high_school.tsv`（答え・LaTeX の行・計算エンジンの文）。
//!
//! - 答えは手で決めた: `真`・`偽`・`別`（どちらとも言ってはいけない行: 条件が足りない・次の行の条件かもしれない）。`=` で始まれば、答えの文に入っている文字
//! - 行は ` ;; `（LaTeX）・` ; `（計算エンジンの文）で区切り、最後の行を読む。`$a=2` はスライダー
//! - LaTeX と計算エンジンの文が今の変換と同じか、条件の行が画面でも渡るかは、web の `highSchoolRows.test.ts` が見る
//!
//! 読む段: textbook の function_conditions・coefficients・angle_ranges・exponent_equations・sequence_letters・quantified_above・induction_axiom・multinomials・
//! vector_points、judge の solution_sets・two_points、high_rows の same_sides

use graph_core::equation::{Plot, Space};
use graph_core::eval::Params;
use num_complex::Complex64;

fn kind(line: &str) -> String {
    graph_core::mesh::set_fixed_timing(true);
    let (sliders, mut rows): (Vec<&str>, Vec<&str>) = line.split(" ; ").partition(|r| r.starts_with('$'));
    let params: Params = sliders.iter().filter_map(|s| s[1..].split_once('=')).map(|(n, v)| (n.to_string(), Complex64::new(v.parse().expect("スライダーの値"), 0.0))).collect();
    let mut own = [rows.pop().expect("行").to_string()];
    let _defs = match graph_core::generic::install(&rows.join("\n"), &mut own, &params) {
        Ok(d) => d,
        Err(e) => return format!("誤り: {e}"),
    };
    match graph_core::views::look(&own[0], &params, &Space::standard(), [-30.0, 30.0, -30.0, 30.0, -30.0, 30.0], true, "line=true") {
        Ok(l) => {
            let notes = if let Plot::Scene(s) = &l.plot { s.notes.join(" / ") } else { String::new() };
            format!("{} {notes}", l.kind)
        }
        Err(e) => format!("誤り: {e}"),
    }
}

/// 答えの文から、真・偽・どちらでもない
fn verdict(kind: &str) -> &'static str {
    let yes = kind.starts_with("成り立つ（真）") || ["でも成り立つ（真）", "でも同じ（真）", "でも等しい（真）"].iter().any(|w| kind.contains(w));
    let no = kind.starts_with("成り立たない（偽）") || kind.starts_with("一般には成り立たない（偽）") || ["成り立つ文ではない（偽）", "とは違う（偽）"].iter().any(|w| kind.contains(w));
    match (yes, no) {
        (true, false) => "真",
        (false, true) => "偽",
        _ => "別",
    }
}

fn check(part: usize, parts: usize) {
    let bad: Vec<String> = include_str!("data/high_school.tsv")
        .lines()
        .filter(|l| !l.is_empty() && !l.starts_with('#'))
        .enumerate()
        .filter(|(k, _)| k % parts == part)
        .filter_map(|(_, l)| {
            let [want, latex, text] = l.split('\t').collect::<Vec<_>>()[..] else { panic!("欄の数: {l}") };
            let got = kind(text);
            let good = match want.strip_prefix('=') {
                Some(w) => got.contains(w),
                None => verdict(&got) == want,
            };
            (!good).then(|| format!("[{want}] {latex}\n    {text}\n    → {got}"))
        })
        .collect();
    assert!(bad.is_empty(), "{} 行が違う:\n{}", bad.len(), bad.join("\n"));
}

// 並べて流せるように、6 つに分ける
#[test]
fn part_1() {
    check(0, 6);
}

#[test]
fn part_2() {
    check(1, 6);
}

#[test]
fn part_3() {
    check(2, 6);
}

#[test]
fn part_4() {
    check(3, 6);
}

#[test]
fn part_5() {
    check(4, 6);
}

#[test]
fn part_6() {
    check(5, 6);
}

/// 前の行の状態が残らないように、微分方程式の行を自分で確かめないこと（f'(x)=2 の行から f=2x と決めて「真」と答えていた）
#[test]
fn a_slope_row_does_not_prove_itself() {
    for row in ["f(x+y)=f(x)+f(y) ; f'(x)=2", "f(2x)=f(x) ; f'(x)=2", "f(x+1)=f(x)+2 ; f'(x)=3", "f(x+y)=f(x)f(y) ; f'(x)=2"] {
        let got = kind(row);
        assert!(verdict(&got) != "真", "{row} → {got}");
    }
}

/// 行列・関数の名前を、数の文字と読まないこと
#[test]
fn matrices_and_functions_are_not_numbers() {
    for (row, want) in [
        ("A= ⟦1,2;3,4⟧ ; B= ⟦0,1;1,1⟧ ; S(X)=XX^(T) ; S(A+B)=S(A)+S(B)", "偽"),
        ("A= ⟦1,2;3,4⟧ ; B= ⟦0,1;1,1⟧ ; S(X)=X+X^(T) ; S(A+B)=S(A)+S(B)", "真"),
        ("f(x)=e^(x) ; f^(-1)(1)=0", "真"),
    ] {
        let got = kind(row);
        assert_eq!(verdict(&got), want, "{row} → {got}");
    }
}
