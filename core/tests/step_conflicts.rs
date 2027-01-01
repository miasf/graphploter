//! 行を答えに替える段（`core/src/derivatives/ahead.rs`）どうしが、同じ行に食い違う答えを返さないこと。
//!
//! 落ちたら `cargo run --profile fasttest --example step_conflicts -- 出力.tsv --quick` で、どの段が何と答えたかを見て、間違っている段の側に
//! 「この形の行は読まない」条件を足す（段の順番を変えるだけで済ませない）。数を増やすのは、どちらの答えも正しいと確かめたときだけ

#[path = "common/tables.rs"]
mod tables;

use tables::{Entry, Verdict};

/// 種類ごとの、今ある食い違いの数（[`tables::KINDS`] の順）
const MOST: [usize; 5] = [0, 0, 0, 0, 0];

fn jobs() -> usize {
    std::thread::available_parallelism().map_or(2, |n| n.get().min(8))
}

fn shown(e: &Entry, row: &str, steps: &[graph_core::step_answers::StepAnswer]) -> String {
    let told: Vec<String> = steps.iter().filter(|s| s.row == row).map(|s| format!("    {}: {}", tables::step_names(s.list)[s.at], s.kind)).collect();
    format!("{}（{:?}） {} ; {row}\n{}", e.place, e.truth, e.before.join(" ; "), told.join("\n"))
}

/// `core/tests/data/` の全部の表の行で、段を 1 つずつ単独で呼ぶ。一覧に自分の行を入れない読み方と、入れる読み方の両方
#[test]
fn steps_do_not_contradict_each_other() {
    let rows = tables::all();
    assert!(rows.len() > 20_000, "表が短い: {}", rows.len());
    let rows = [tables::with_own(&rows), rows].concat();
    let found = tables::run(&rows, jobs(), |e| {
        let steps = tables::answers(e, false).1;
        tables::conflict_of(&steps).map(|k| {
            let row = steps.iter().map(|s| &s.row).find(|r| tables::conflict_of(&steps.iter().filter(|s| s.row == **r).cloned().collect::<Vec<_>>()) == Some(k)).cloned().unwrap_or_default();
            (k, shown(e, &row, &steps))
        })
    });
    let found: Vec<(&str, String)> = found.into_iter().map(|f| f.expect("途中で止まった行がある")).flatten().collect();
    for (kind, most) in tables::KINDS.iter().zip(MOST) {
        let of: Vec<&str> = found.iter().filter(|f| f.0 == *kind).map(|f| f.1.as_str()).collect();
        assert!(of.len() <= most, "「{kind}」が {most} 行から {} 行に増えた:\n{}", of.len(), of.join("\n"));
    }
}

/// 食い違っていた形の行: 終わりの答えが正しく、反対の答えを言う段が 1 つも無い
#[test]
fn every_step_is_right_about_the_repaired_forms() {
    let rows = tables::lines("step_conflicts.tsv", include_str!("data/step_conflicts.tsv"));
    let rows = [tables::with_own(&rows), rows].concat();
    let count = |t: bool| rows.iter().filter(|e| e.truth == Some(t)).count();
    assert!(count(true) >= 40 && count(false) >= 40, "真 {}・偽 {}", count(true), count(false));
    let bad: Vec<String> = tables::run(&rows, jobs(), |e| {
        let (last, steps) = tables::answers(e, true);
        let want = if e.truth == Some(true) { Verdict::True } else { Verdict::False };
        let against = if want == Verdict::True { Verdict::False } else { Verdict::True };
        let wrong = tables::verdict(&last) != want || steps.iter().any(|s| tables::verdict(&s.kind) == against);
        wrong.then(|| format!("{}\n    終わり: {last}", shown(e, steps.first().map_or(e.row.as_str(), |s| &s.row), &steps)))
    })
    .into_iter()
    .flat_map(|f| f.expect("止まった行"))
    .collect();
    assert!(bad.is_empty(), "{} 行が違う:\n{}", bad.len(), bad.join("\n"));
}

/// 見分け方そのもの: 食い違いを作ると見つかる
#[test]
fn conflicts_are_recognized() {
    let of = |kinds: &[&str]| {
        let steps: Vec<_> = kinds.iter().enumerate().map(|(at, k)| graph_core::step_answers::StepAnswer { list: "STEPS", at, row: "a=b".into(), kind: k.to_string(), ms: 0 }).collect();
        tables::conflict_of(&steps)
    };
    let (yes, no, open) = ("成り立つ（真）。どの x でも", "成り立たない（偽）。反例: x = 1", "真か偽か、この方法では決められません");
    assert_eq!(of(&[yes, open, no]), Some("真と偽"));
    assert_eq!(of(&["条件の式か、名前を決める式です", no]), Some("条件と偽"));
    assert_eq!(of(&[open, yes]), Some("真と決められない"));
    assert_eq!(of(&[no, open]), Some("偽と決められない"));
    assert_eq!(of(&["誤り: 変数 a は使えません", yes]), Some("誤りと真偽"));
    assert_eq!(of(&[yes, yes]), None);
    assert_eq!(of(&["一般には成り立たない（偽）。反例", no]), None);
    for list in ["FIRST", "BEFORE", "CLAIMS", "STEPS", "LATER"] {
        assert!(tables::step_names(list).len() > 5, "{list} の段の名前が読めない");
    }
}
