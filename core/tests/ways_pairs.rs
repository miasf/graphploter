//! 意味を変えない書き換えで、行の答えが変わらないこと（`data/ways_pairs.tsv`。答え・行）。
//!
//! 表の行は、両辺の入れ替え・かっこ・移項・束縛変数の名前・前提の順番・関係の無い定義で答えが変わっていた行の、書き換えた形と、
//! 名前・式・次元を変えた自分の例。正しい主張と間違った主張の両方を入れてある。表の全部の行を書き換えて比べる道具は `core/scripts/rows/ways.mjs`

#[path = "common/tables.rs"]
mod tables;

use tables::{Entry, Verdict};

fn rows() -> Vec<Entry> {
    tables::lines("ways_pairs.tsv", include_str!("data/ways_pairs.tsv"))
}

/// 一覧に自分の行を入れない読み方と、入れる読み方（画面は、条件の形の行をこう渡す）の両方
#[test]
fn rewritten_rows_keep_their_answers() {
    let rows = rows();
    let count = |t: bool| rows.iter().filter(|e| e.truth == Some(t)).count();
    assert!(count(true) >= 40 && count(false) >= 40, "真 {}・偽 {}", count(true), count(false));
    let rows = [tables::with_own(&rows), rows].concat();
    let jobs = std::thread::available_parallelism().map_or(2, |n| n.get().min(8));
    let bad: Vec<String> = tables::run(&rows, jobs, |e| {
        let last = tables::answers(e, true).0;
        let want = if e.truth == Some(true) { Verdict::True } else { Verdict::False };
        (tables::verdict(&last) != want).then(|| format!("{}（{:?}・自分の行 {}） {} ; {}\n    {last}", e.place, e.truth, e.own, e.before.join(" ; "), e.row))
    })
    .into_iter()
    .flat_map(|f| f.expect("止まった行"))
    .collect();
    assert!(bad.is_empty(), "{} 行が違う:\n{}", bad.len(), bad.join("\n"));
}

/// 名前を決める行は、両辺を入れ替えて「偽」と答えない（`g(x)=f(x)+1` は、主張でなく定義かもしれない）
#[test]
fn definitions_are_not_claims() {
    let text = "f(-x)=f(x) ; g(x)=f(x)+1\na^(2)=b^(2)+c^(2) ; a=b+c\ny=f^(-1)(x)\nS(a)= @int(x,0,a)(f(x))\nf(x)=x^(3)-5x ; g(x)=x-((f(x))/(f'(x)))\n0=∅";
    for e in tables::lines("行", text) {
        let last = tables::answers(&e, true).0;
        assert_ne!(tables::verdict(&last), Verdict::False, "{}: {last}", e.row);
    }
}
