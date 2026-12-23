//! 文書 31 の LF2: 判定の芯の答え合わせ。`data/statements.tsv`（LaTeX の文と、手で決めた答え）と、その行を画面が計算エンジンの記法に直した
//! `data/statements.txt`（同じ順。web の `latexStatements.test.ts` が、今の変換と同じかを見る）。
//! 「決められない」も、ここでは落とす（前に答えられた文が答えられなくなったら気づけるように）
#[path = "common/sets.rs"]
mod sets;

use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Mutex;

#[test]
fn every_statement_gets_the_right_answer() {
    let table = include_str!("data/statements.tsv");
    let want: Vec<Vec<&str>> = table.lines().filter(|l| !l.starts_with('#') && !l.is_empty()).map(|l| l.split('\t').collect()).collect();
    let rows: Vec<&str> = include_str!("data/statements.txt").lines().filter(|l| !l.is_empty()).collect();
    assert_eq!(want.len(), rows.len(), "表と、直した行の数が違う");
    // 名前の表はスレッドごとなので、文ごとに読み直せば並べて流せる
    let next = AtomicUsize::new(0);
    let wrong = Mutex::new(Vec::new());
    let threads = std::thread::available_parallelism().map_or(2, |n| (n.get() / 2).clamp(1, 8));
    std::thread::scope(|s| {
        for _ in 0..threads {
            std::thread::Builder::new()
                .stack_size(64 << 20)
                .spawn_scoped(s, || loop {
                    let k = next.fetch_add(1, Ordering::SeqCst);
                    let (Some(line), Some(w)) = (rows.get(k), want.get(k)) else { break };
                    let mut parts: Vec<&str> = line.split(" ; ").collect();
                    let row = parts.pop().unwrap();
                    let mut ctx = sets::Sets::new().set("line=true");
                    for p in parts {
                        ctx = match p.split_once('=').and_then(|(n, v)| Some((n.trim(), v.trim().parse::<f64>().ok()?))) {
                            Some((n, v)) => ctx.slider(n, v),
                            None => ctx.def(p),
                        };
                    }
                    let got = format!("{:?}", ctx.read(row));
                    if !got.contains(&format!("（{}）", w[3])) {
                        wrong.lock().unwrap().push(format!("{} 番 {}\n    答え {}（{}）、判定 {got}", w[0], w[2], w[3], w[4]));
                    }
                })
                .unwrap();
        }
    });
    let wrong = wrong.into_inner().unwrap();
    assert!(wrong.is_empty(), "{} 個が違う:\n{}", wrong.len(), wrong.join("\n"));
}
