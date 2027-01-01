//! 「真」「偽」と答えた行を、判定の段とは別の道で検算する（道具は `core/tests/recheck/`）。
//!
//!     cargo run --profile fasttest --example recheck -- 行.tsv 答え.tsv 出力.tsv
//!
//! 行.tsv は `core/scripts/rows/tables.mjs`、答え.tsv は `row_table` の出力。出力の欄: 結果・答え・理由・文・答えの文・ms。
//! 計算エンジンを使わないので、`rustc -O --edition 2021 core/examples/recheck.rs` だけでも組み立てられる

#[path = "../tests/recheck/mod.rs"]
mod recheck;

use recheck::{recheck, verdict, Found};
use std::collections::{BTreeMap, HashMap};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Mutex;

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let [_, rows, answers, out] = &a[..] else { panic!("使い方: recheck <行.tsv> <答え.tsv> <出力.tsv>") };
    let (rows, answers) = (std::fs::read_to_string(rows).expect("行"), std::fs::read_to_string(answers).expect("答え"));
    let text: HashMap<&str, &str> = rows.lines().filter_map(|l| l.split_once('\t')).map(|(k, r)| (k, r.split_once('\t').map_or("", |x| x.1))).collect();
    let mut work = vec![];
    for l in answers.lines() {
        let c: Vec<&str> = l.split('\t').collect();
        if let (Some(line), Some(said)) = (text.get(c[0]), verdict(c[2])) {
            if c[1] == "答えた" {
                work.push((*line, said, c[2]));
            }
        }
    }
    work.sort();
    work.dedup();
    let (next, done) = (AtomicUsize::new(0), Mutex::new(vec![]));
    std::thread::scope(|s| {
        for _ in 0..std::thread::available_parallelism().map_or(4, |n| n.get()) {
            let run = || loop {
                let k = next.fetch_add(1, Ordering::Relaxed);
                let Some((line, said, kind)) = work.get(k) else { break };
                let t = std::time::Instant::now();
                let f = recheck(line, *said, kind);
                done.lock().unwrap().push((k, f, t.elapsed().as_millis()));
            };
            std::thread::Builder::new().stack_size(256 << 20).spawn_scoped(s, run).unwrap();
        }
    });
    let mut done = done.into_inner().unwrap();
    done.sort_by_key(|d| d.0);
    let (mut count, mut why) = (BTreeMap::new(), BTreeMap::new());
    let mut lines = vec![];
    for (k, f, ms) in &done {
        let (line, said, kind) = work[*k];
        let (name, note) = match f {
            Found::Agree(n) => ("合った", n.to_string()),
            Found::FalseTrue(s) => ("真が破れる", s.clone()),
            Found::BadCase(s) => ("反例が条件を満たさない", s.clone()),
            Found::NotBroken(s) => ("反例で破れない", s.clone()),
            Found::Doubt(n) => ("偽が怪しい", n.to_string()),
            Found::Cannot(s) => ("検算できない", s.clone()),
        };
        let said = if said { "真" } else { "偽" };
        *count.entry((said, name)).or_insert(0) += 1;
        if let Found::Cannot(s) = f {
            *why.entry(s.clone()).or_insert(0) += 1;
        }
        lines.push(format!("{name}\t{said}\t{note}\t{line}\t{kind}\t{ms}"));
    }
    std::fs::write(out, lines.join("\n") + "\n").expect("書く");
    println!("真偽を答えた行 {}", work.len());
    for ((s, n), c) in count {
        println!("  {s}・{n}: {c}");
    }
    let mut why: Vec<_> = why.into_iter().collect();
    why.sort_by_key(|w| std::cmp::Reverse(w.1));
    for (w, c) in why.iter().take(60) {
        println!("    {c}\t{w}");
    }
}
