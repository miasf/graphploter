//! 教科書の問題を、条件・定義・主張の数行のまま書いた組（`data/unseen_sets.tsv`・`data/unseen_sets_second.tsv`。成績の記録は `docs/unseen-sets.md`）と、
//! そこで見つけた形を名前・数・式を変えて書いた対（`data/sets_own_pairs.tsv`）。読む段は `core/src/row_groups` ほか。
//!
//! 計算エンジンに渡すのは、**画面が終わりの行と一緒に渡す行だけ**（同じ名前の `.txt`。web の `unseenSets.test.ts` が作り、今の画面の渡し方と同じかを見る）。
//! 答えは真・偽・中（真とも偽とも言わない）・図（誤りにならない）。理由が「未（」で始まる組は今は答えられない組で、逆の真偽を言わないことだけを見る

#[allow(dead_code)]
#[path = "../examples/row_table.rs"]
mod tool;

/// 種類の文の真偽（`core/scripts/rows/compare.mjs` の `verdict` と同じ読み）
fn said(kind: &str) -> &'static str {
    let first = |words: &[&str]| words.iter().filter_map(|w| kind.find(w)).min().unwrap_or(usize::MAX);
    let (yes, no) = (first(&["（真）", "この方程式の解です"]), first(&["（偽）", "としては偽", "とは違う数列です", "この方程式の解ではありません"]));
    match yes.cmp(&no) {
        std::cmp::Ordering::Less => "真",
        std::cmp::Ordering::Greater => "偽",
        std::cmp::Ordering::Equal => "",
    }
}

fn check(table: &str, texts: &'static str) {
    let rows: Vec<Vec<&str>> = table.lines().filter(|l| !l.is_empty() && !l.starts_with('#')).map(|l| l.split('\t').collect()).collect();
    let texts: Vec<&'static str> = texts.lines().filter(|l| !l.is_empty()).collect();
    assert_eq!(rows.len(), texts.len(), "WRITE=1 で web の unseenSets.test.ts を流して .txt を作り直す");
    let mut bad = Vec::new();
    for (c, text) in rows.iter().zip(&texts) {
        let (mark, line) = text.split_once('\t').expect("印 TAB 行");
        let how = if mark == "line" { "line view=10" } else { "view=10" };
        // 画面と同じく、1 行ごとに新しいスレッドで
        let [end, kind, ..] = std::thread::Builder::new().stack_size(64 << 20).spawn(move || tool::answer(how, line)).unwrap().join().unwrap_or_else(|_| ["止まった".into(), String::new(), String::new(), String::new()]);
        let (want, got) = (c[3], if end == "答えた" { said(&kind) } else { "誤り" });
        let fits = match want {
            // 整数の積とも読める ab=0（docs/unseen-sets.md の 45 番）
            _ if c[4].starts_with("未（読み方") => end == "答えた",
            _ if c[4].starts_with("未（") => got == want || !matches!(got, "真" | "偽") && end != "止まった",
            "真" | "偽" => got == want,
            "中" => got.is_empty(),
            "図" => end == "答えた" && got != "偽",
            _ => panic!("答えの欄 {want}"),
        };
        if !fits {
            bad.push(format!("{} 番［{want}］ {line}\n    {end} {kind}", c[0]));
        }
    }
    assert!(bad.is_empty(), "{} 組が違う:\n{}", bad.len(), bad.join("\n"));
}

#[test]
fn problems_written_in_several_rows() {
    check(include_str!("data/unseen_sets.tsv"), include_str!("data/unseen_sets.txt"));
    check(include_str!("data/unseen_sets_second.tsv"), include_str!("data/unseen_sets_second.txt"));
}

#[test]
fn own_pairs() {
    let table = include_str!("data/sets_own_pairs.tsv");
    let count = |w: &str| table.lines().filter(|l| l.split('\t').nth(3) == Some(w)).count();
    assert!(count("真") >= 15 && count("偽") >= 15, "真 {}・偽 {}", count("真"), count("偽"));
    check(table, include_str!("data/sets_own_pairs.txt"));
}
