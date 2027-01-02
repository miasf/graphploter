//! シートのほかの行が決めた文字の種類（実数・複素数・整数・行列。`core/src/letter_kinds.rs`）の下の、値と真偽。
//! 答えは手計算で決めた `data/letter_kinds.tsv`、届く行は `data/letter_kinds.txt`（web の `letterKinds.test.ts` が、今の画面の渡し方と同じかを見る）

#[allow(dead_code)]
#[path = "../examples/row_table.rs"]
mod tool;

struct Row {
    name: String,
    want: &'static str,
    how: &'static str,
    line: &'static str,
}

fn rows() -> Vec<Row> {
    let table: Vec<Vec<&str>> = include_str!("data/letter_kinds.tsv").lines().filter(|l| !l.starts_with('#') && !l.is_empty()).map(|l| l.split('\t').collect()).collect();
    let sent: Vec<&str> = include_str!("data/letter_kinds.txt").lines().filter(|l| !l.is_empty()).collect();
    assert_eq!(table.len(), sent.len(), "表と、画面の渡す行の数が違う");
    table
        .iter()
        .zip(sent)
        .map(|(t, s)| {
            let (mark, line) = s.split_once('\t').expect("印 TAB 行");
            Row { name: format!("{} 番 {}", t[0], t[2]), want: t[3], how: if mark == "line" { "line view=10 value" } else { "view=10 value" }, line }
        })
        .collect()
}

/// 答えの段（`core/scripts/rows/compare.mjs` の verdict と同じ読み方）
fn verdict(end: &str, kind: &str) -> &'static str {
    let first = |words: &[&str]| words.iter().filter_map(|w| kind.find(w)).min().unwrap_or(usize::MAX);
    let (yes, no) = (first(&["（真）"]), first(&["（偽）", "としては偽", "の下では偽"]));
    match (end == "答えた", yes.cmp(&no)) {
        (false, _) => "誤り",
        (_, std::cmp::Ordering::Less) => "真",
        (_, std::cmp::Ordering::Greater) => "偽",
        _ => "図や値",
    }
}

fn fits(want: &str, [end, kind, exact, value]: &[String; 4]) -> bool {
    let v = verdict(end, kind);
    let said = format!("{kind} {exact}");
    match want {
        "真" | "偽" => v == want,
        "≠真" => v != "真",
        "≠偽" => v != "偽",
        "中" => v != "真" && v != "偽",
        w if w.starts_with('文') => said.contains(&w['文'.len_utf8()..]),
        w if w.starts_with('非') => !said.contains(&w['非'.len_utf8()..]),
        w => value.parse::<f64>().is_ok_and(|v| (v - w.parse::<f64>().expect("答えの数")).abs() <= 1e-7 * (1.0 + v.abs())),
    }
}

fn table(part: usize) {
    let mut wrong = Vec::new();
    for r in rows().into_iter().skip(part).step_by(4) {
        // 画面と同じく、1 行ごとに新しいスレッドで
        let got = std::thread::Builder::new().stack_size(64 << 20).spawn(move || tool::answer(r.how, r.line)).unwrap().join().expect("落ちた");
        if !fits(r.want, &got) {
            wrong.push(format!("{}\n    答え {}、今 {got:?}", r.name, r.want));
        }
    }
    assert!(wrong.is_empty(), "{} 個が違う:\n{}", wrong.len(), wrong.join("\n"));
}

#[test]
fn answers_first() {
    table(0);
}

#[test]
fn answers_second() {
    table(1);
}

#[test]
fn answers_third() {
    table(2);
}

#[test]
fn answers_fourth() {
    table(3);
}

/// 正しい主張と間違った主張の対が、十分にある
#[test]
fn the_table_has_pairs() {
    let count = |w: &str| rows().iter().filter(|r| r.want == w).count();
    assert!(count("真") >= 100 && count("偽") >= 100, "真 {}・偽 {}", count("真"), count("偽"));
}
