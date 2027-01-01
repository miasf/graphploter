//! 答えの表を 1 回の組み立てで流す道具（`examples/row_table.rs`・`core/scripts/rows/`）の確かめ: 1 組ごとに新しいスレッドで読めば、
//! 同じ名前を違う意味に使う行を続けて流しても、どの順でも、答えは 1 行だけのときと同じ。行は `data/row_states.txt`

#[allow(dead_code)]
#[path = "../examples/row_table.rs"]
mod tool;

fn rows() -> Vec<(&'static str, &'static str)> {
    include_str!("data/row_states.txt").lines().filter(|l| !l.starts_with('#') && !l.is_empty()).map(|l| l.split_once(" | ").expect("答え | 行")).collect()
}

/// 道具と同じく、1 組ごとに新しいスレッドで
fn fresh(line: &'static str) -> [String; 4] {
    std::thread::Builder::new().stack_size(64 << 20).spawn(move || tool::answer("line all view=10 value", line)).unwrap().join().expect("落ちた")
}

#[test]
fn answers_do_not_depend_on_the_rows_before() {
    let rows = rows();
    let (yes, no) = (rows.iter().filter(|r| r.0 == "真").count(), rows.iter().filter(|r| r.0 == "偽").count());
    assert!(yes >= 15 && yes == no, "真 {yes}・偽 {no}");
    let forward: Vec<[String; 4]> = rows.iter().map(|r| fresh(r.1)).collect();
    let mut back: Vec<[String; 4]> = rows.iter().rev().map(|r| fresh(r.1)).collect();
    back.reverse();
    let mut bad = Vec::new();
    for (((want, line), a), b) in rows.iter().zip(&forward).zip(&back) {
        if a != b {
            bad.push(format!("{line}\n    前から {a:?}\n    後ろから {b:?}"));
        }
        let other = if *want == "真" { "（偽）" } else { "（真）" };
        if a[0] != "答えた" || !a[1].contains(&format!("（{want}）")) || a[1].contains(other) {
            bad.push(format!("{line}\n    {want} のはず: {a:?}"));
        }
    }
    assert!(bad.is_empty(), "{} 行が違う:\n{}", bad.len(), bad.join("\n"));
}

/// 読めない行・スライダーの値の書き間違いは、落ちずに「誤り」
#[test]
fn unreadable_rows_are_errors() {
    for (how, line) in [("line view=10", "f(x)=(("), ("読めない", "画面の変換: 括弧"), ("line view=10", "$a=x ; a=1"), ("line view=10", "$a=1")] {
        let got = tool::answer(how, line);
        assert!(got[0] == "誤り" && !got[1].is_empty(), "{line}: {got:?}");
    }
}
