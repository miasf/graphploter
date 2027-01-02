//! 表もサンプルも見る前に書いた教科書の式 400 行（`data/unseen.tsv`。成績の記録は `docs/unseen-rows.md`）と、
//! そこで見つけた書き方を名前・式・次元を変えて書いた対（`data/first_sight_pairs.tsv`）。2 回目の 300 行は `data/unseen_third.tsv`・`data/unseen_third_pairs.tsv`。読む段は `core/src/first_sight` ほか。
//!
//! 行の文は、同じ名前の `.txt`（web の `unseenTables.test.ts` が、画面の変換で作る）。答えの欄は `core/scripts/rows/compare.mjs` の `fits` と同じ読み

#[allow(dead_code)]
#[path = "../examples/row_table.rs"]
mod tool;

fn number(t: &str) -> Option<f64> {
    match t.split_once('/') {
        Some((a, b)) => Some(a.trim().parse::<f64>().ok()? / b.trim().parse::<f64>().ok()?),
        None => t.trim().parse().ok(),
    }
}

/// 答えの欄と合うか
fn fits(want: &str, [end, kind, exact, value]: &[String; 4]) -> bool {
    if end == "時間切れ" || end == "止まった" {
        return false;
    }
    let (yes, no) = (kind.find("（真）"), ["（偽）", "としては偽", "の下では偽", "とは違う数列です", "この方程式の解ではありません"].iter().filter_map(|w| kind.find(w)).min());
    let yes = yes.into_iter().chain(kind.find("この方程式の解です")).min();
    let said = match (yes, no) {
        (Some(a), Some(b)) => if a < b { "真" } else { "偽" },
        (Some(_), None) => "真",
        (None, Some(_)) => "偽",
        _ => "",
    };
    let answered = end == "答えた";
    match want {
        "真" | "偽" => answered && said == want,
        "≠偽" => said != "偽",
        "≠真" => said != "真",
        "中" => said.is_empty(),
        _ => match want.strip_prefix('文') {
            Some(t) => answered && (kind.contains(t) || exact.contains(t)),
            None => {
                let want = want.strip_prefix('=').and_then(number).unwrap_or_else(|| panic!("答えの欄 {want}"));
                // 値の欄が空の行は、厳密値の整数・分数で
                let shown = if value.is_empty() { exact.replace("\\frac{", "").replace("}{", "/").replace('}', "") } else { value.clone() };
                number(&shown).is_some_and(|v| (v - want).abs() <= 1e-7 * (1.0 + want.abs()))
            }
        },
    }
}

fn check(table: &str, texts: &'static str, part: usize, parts: usize) {
    let rows: Vec<Vec<&str>> = table.lines().filter(|l| !l.is_empty() && !l.starts_with('#')).map(|l| l.split('\t').collect()).collect();
    let texts: Vec<&'static str> = texts.lines().collect();
    assert_eq!(rows.len(), texts.len(), "web の unseenTables.test.ts --write で .txt を作り直す");
    let bad: Vec<String> = rows
        .iter()
        .zip(&texts)
        .enumerate()
        .filter(|(k, _)| k % parts == part)
        .filter_map(|(_, (c, text))| {
            let text: &'static str = text;
            // 前の行の覚え書きが残らないように、1 組ごとに新しいスレッドで
            let got = std::thread::Builder::new().stack_size(64 << 20).spawn(move || tool::answer("line all view=10 value", text)).unwrap().join().unwrap_or_else(|_| ["止まった".into(), String::new(), String::new(), String::new()]);
            (!fits(c[3], &got)).then(|| format!("{} 番 {}\n    答え {}（{}）\n    今 {got:?}", c[0], c[2], c[3], c[4]))
        })
        .collect();
    assert!(bad.is_empty(), "{} 行が違う:\n{}", bad.len(), bad.join("\n"));
}

macro_rules! parts {
    ($($name:ident $part:expr;)*) => { $(#[test] fn $name() { check(include_str!("data/unseen.tsv"), include_str!("data/unseen.txt"), $part, 4); })* };
}
parts! {
    unseen_first 0;
    unseen_second_quarter 1;
    unseen_third 2;
    unseen_last 3;
}

#[test]
fn pairs_with_other_names() {
    let table = include_str!("data/first_sight_pairs.tsv");
    let count = |w: &str| table.lines().filter(|l| l.split('\t').nth(3) == Some(w)).count();
    assert!(count("真") >= 15 && count("偽") >= 15);
    check(table, include_str!("data/first_sight_pairs.txt"), 0, 1);
}

// 2 回目に書いた 300 行（kc41）と、そこで落ちた原因ごとの自分の例
macro_rules! more {
    ($($name:ident $table:literal $part:expr;)*) => { $(#[test] fn $name() { check(include_str!(concat!("data/", $table, ".tsv")), include_str!(concat!("data/", $table, ".txt")), $part, 3); })* };
}
more! {
    third_first "unseen_third" 0;
    third_second "unseen_third" 1;
    third_last "unseen_third" 2;
    causes_first "unseen_third_pairs" 0;
    causes_second "unseen_third_pairs" 1;
    causes_last "unseen_third_pairs" 2;
}
