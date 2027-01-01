//! 担当 kc33: よそから貼り付けた LaTeX の書き方の違い（\dfrac・\leqslant・\operatorname{sin}・全角の字・Unicode の記号・$…$ の付いたままの式など）。
//! 正しい主張と間違った主張の対で、書き方をそろえた後の答えを確かめる。
//!
//! 表は `data/spellings.tsv`（番号・書き方・行（LaTeX）・答え・理由）。`data/spellings.txt` は、その行を画面が計算エンジンの文に直したもの
//! （同じ順。web の `latexSpelling.test.ts` が、今の変換と同じかを見る。作り直しは `SPELLINGS_WRITE=1 npm test -- latexSpelling`）

#[path = "common/view.rs"]
mod view;

use view::Sheet;

fn kind(line: &str) -> String {
    graph_core::mesh::set_fixed_timing(true);
    // `$a=5` はスライダー
    let (sliders, rows): (Vec<&str>, Vec<&str>) = line.split(" ; ").partition(|r| r.starts_with('$'));
    let mut sheet = Sheet::new(&rows).set("line", true);
    for s in sliders {
        let (name, value) = s[1..].split_once('=').expect("スライダーの形");
        sheet = sheet.param(name, value.parse().expect("スライダーの値"));
    }
    // 画面と同じく、上の行から順に読む
    for k in 0..rows.len() - 1 {
        let _ = sheet.read(k);
    }
    sheet.read(rows.len() - 1).map_or_else(|e| format!("誤り: {e}"), |l| l.kind)
}

#[test]
fn rows_get_the_right_answer() {
    let (want, rows) = (include_str!("data/spellings.tsv"), include_str!("data/spellings.txt"));
    assert_eq!(want.lines().count(), rows.lines().count(), "表と、直した行の数が違う");
    let wrong: Vec<String> = want
        .lines()
        .zip(rows.lines())
        .filter_map(|(w, line)| {
            let w: Vec<&str> = w.split('\t').collect();
            // 名前の表はスレッドごとなので、行ごとに新しいスレッドで読む
            let got = std::thread::Builder::new().stack_size(64 << 20).spawn(move || kind(line)).unwrap().join().unwrap_or("落ちた".into());
            let (own, other) = if w[3] == "真" { ("（真）", "（偽）") } else { ("（偽）", "（真）") };
            (got.contains(other) || !got.contains(own)).then(|| format!("{} 番 {}\n    答え {}（{}）、判定 {got}", w[0], w[2], w[3], w[4]))
        })
        .collect();
    assert!(wrong.is_empty(), "{} 行が違う:\n{}", wrong.len(), wrong.join("\n"));
}
