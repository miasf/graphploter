//! 厳密値の道に式を 1 行ずつかけて、結果を TSV で出す（弱い所を探す道具。開発用）。
//!
//!     cargo run --profile fasttest --example exact_probe -- 問題のファイル > 結果.tsv
//!
//! 問題のファイル: 1 行に 1 つ、例題の表（`core/tests/exact_cases/*.tsv`）の「入力」の列と同じ書き方。`#` で始まる行と空の行は飛ばす。
//! 出力の列: 入力・結果（正しい形の見込み / 推定 / 見つからない / 捨てた / 存在しない）・答えの LaTeX・近似値・理由・時間（ms）。
//! 答えが正しいかは見ない（それは別の数式処理で確かめて、`tools/exact/cases.py` の表に足す）

use graph_core::exact::Outcome;
use std::time::Instant;

fn main() {
    let path = std::env::args().nth(1).expect("問題のファイルを渡してください");
    let text = std::fs::read_to_string(&path).expect("問題のファイルが読めません");
    println!("入力\t結果\t答え\t近似値\t理由\tms");
    for line in text.lines().map(str::trim).filter(|l| !l.is_empty() && !l.starts_with('#')) {
        let params = graph_core::eval::Params::new();
        let _d = graph_core::expand::install(graph_core::expand::Defs::parse("", &params));
        let t = Instant::now();
        let r = std::panic::catch_unwind(|| graph_core::exact::evaluate(line, &params));
        let ms = t.elapsed().as_secs_f64() * 1e3;
        let (kind, why) = match &r {
            Ok(r) => match &r.outcome {
                Outcome::Found(_) => ("見つかった", String::new()),
                Outcome::Guess(_) => ("推定", String::new()),
                Outcome::NotFound(s) => ("見つからない", s.clone()),
                Outcome::Rejected(s) => ("捨てた", s.clone()),
                Outcome::NotExist(s) => ("存在しない", s.clone()),
            },
            Err(_) => ("落ちた", String::new()),
        };
        let (latex, approx) = match &r {
            Ok(r) => (r.latex.clone(), r.approx.map(|(re, im)| if im == 0.0 { format!("{re}") } else { format!("{re}{im:+}i") }).unwrap_or_default()),
            Err(_) => (String::new(), String::new()),
        };
        println!("{line}\t{kind}\t{latex}\t{approx}\t{}\t{ms:.1}", why.replace(['\t', '\n'], " "));
    }
}
