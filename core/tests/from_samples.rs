//! 近似の値（探した最大・上限、見積もった極限・上極限、遠くで変わる和、領域の積分、格子の点での包含、期待値の積分）から、真・偽を言い切らない。
//! `data/from_samples.tsv` の 1 行が「答え | 定義 ; 文」。答えは手計算か、別の方法で確かめたもの。正しい主張と、少し違う主張を対にしてある:
//!
//! - `真`・`偽`: その答えになる
//! - `≠真`・`≠偽`: 本当の答えは逆。まだ決められないもの（逆の答えになればよいが、間違った側は言わない）
//!
//! `$a1=1` は初項などのスライダー。ほかの定義は ` ; ` で区切って前に置く
#[path = "common/sets.rs"]
mod sets;

use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Mutex;

fn wrong(rows: &[&str]) -> Vec<String> {
    let next = AtomicUsize::new(0);
    let wrong = Mutex::new(Vec::new());
    std::thread::scope(|s| {
        for _ in 0..4 {
            let work = || loop {
                let Some(line) = rows.get(next.fetch_add(1, Ordering::SeqCst)) else { break };
                let (want, text) = line.split_once(" | ").expect("答え | 文");
                let mut parts: Vec<&str> = text.split(" ; ").collect();
                let row = parts.pop().unwrap();
                let mut ctx = sets::Sets::new().set("line=true");
                for p in parts {
                    ctx = match p.strip_prefix('$').and_then(|p| p.split_once('=')) {
                        Some((n, v)) => ctx.slider(n, v.parse().expect("スライダーの値")),
                        None => ctx.def(p),
                    };
                }
                let got = ctx.read(row).unwrap_or_else(|e| format!("誤り: {e}"));
                let is = |t: &str| got.contains(&format!("（{t}）"));
                if !want.strip_prefix('≠').map_or_else(|| is(want), |t| !is(t)) {
                    wrong.lock().unwrap().push(format!("{want} のはず: {text}  →  {got}"));
                }
            };
            std::thread::Builder::new().stack_size(64 << 20).spawn_scoped(s, work).unwrap();
        }
    });
    wrong.into_inner().unwrap()
}

/// 表の `part` 番目の 1/4（並べて流れるように分ける）
fn quarter(part: usize) {
    let rows: Vec<&str> = include_str!("data/from_samples.tsv").lines().filter(|l| l.contains(" | ")).skip(part).step_by(4).collect();
    let wrong = wrong(&rows);
    assert!(wrong.is_empty(), "{} 個が違う:\n{}", wrong.len(), wrong.join("\n"));
}

#[test]
fn table_1() {
    quarter(0);
}

#[test]
fn table_2() {
    quarter(1);
}

#[test]
fn table_3() {
    quarter(2);
}

#[test]
fn table_4() {
    quarter(3);
}
