//! 行の判定の時間を、段（`core/src/derivatives/ahead.rs`）ごとに分けて測る（開発用。画面には出さない）。
//!
//!     cargo run --profile fasttest --example step_times -- 出力.tsv [並べる数] [--samples 行.tsv] [--only 行に入る字] [--ms 100]
//!
//! `core/tests/data/` の表の全部の行と、`--samples` があればサンプルの行（`web/scripts/sample-rows.mjs 行.tsv --all` が作る）を、
//! 1 行ずつ新しいスレッドで、画面と同じ入口（`generic::install` → `views::look`）で読む。
//! 画面に出すもの: `--ms`（既定 100）を超える行（遅い順に 40 行）と、段ごとの「答えない呼び出し」に使った時間（大きい順）。
//! 出力の欄（全部の行。遅い順）: 全体の ms・段の外の ms・行の場所・行・時間の長い段 5 つ（名前=ms。答えた段に ○）。
//! 時間は機械の速さと混み具合で変わるので、前後を比べるときは同じ機械で続けて流す

#[path = "../tests/common/tables.rs"]
mod tables;

use graph_core::equation::Space;
use graph_core::eval::Params;
use graph_core::step_answers::{timed, StepTime};
use num_complex::Complex64;
use std::collections::BTreeMap;
use std::io::Write;
use std::time::{Duration, Instant};
use tables::Entry;

/// サンプルの行（`row_digest` と同じ欄）。スライダーの値は、数で書いたものだけ
fn samples(path: &str) -> Vec<Entry> {
    let text = std::fs::read_to_string(path).expect("サンプルの行");
    let parts = |t: &str| t.split('␞').filter(|p| !p.is_empty()).map(String::from).collect::<Vec<_>>();
    let row = |l: &str| {
        let c: Vec<&str> = l.split('\t').collect();
        let sliders = parts(c[4]).iter().filter_map(|p| p.split_once('=').and_then(|(n, v)| Some((n.trim().to_string(), v.trim().parse().ok()?)))).collect();
        Entry { place: c[0].into(), truth: None, before: parts(c[5]), sliders, row: c[6].into(), own: false }
    };
    text.lines().map(row).collect()
}

fn work(e: &Entry) -> (Duration, Vec<StepTime>) {
    graph_core::mesh::set_fixed_timing(true);
    graph_core::equation::set_flat_view(true);
    let params: Params = e.sliders.iter().map(|(n, v)| (n.clone(), Complex64::new(*v, 0.0))).collect();
    let mut own = [e.row.clone()];
    let t = Instant::now();
    let ((), steps) = timed(|| {
        let defs = graph_core::generic::install(&e.before.join("\n"), &mut own, &params);
        if defs.is_ok() {
            let _ = graph_core::views::look(&own[0], &params, &Space::standard(), [-10.0, 10.0, -10.0, 10.0, -10.0, 10.0], true, "line=true");
        }
    });
    (t.elapsed(), steps)
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let after = |n: &str| args.iter().position(|a| a == n).and_then(|k| args.get(k + 1));
    let out = args.first().expect("使い方: step_times <出力.tsv> [並べる数] [--samples 行.tsv] [--only 字] [--ms 100]");
    let jobs = args.get(1).and_then(|j| j.parse().ok()).unwrap_or(4);
    let limit: u128 = after("--ms").map_or(100, |v| v.parse().expect("ms"));
    let mut rows = tables::all();
    if let Some(f) = after("--samples") {
        rows.extend(samples(f));
    }
    if let Some(w) = after("--only") {
        rows.retain(|e| e.place.contains(w.as_str()) || e.row.contains(w.as_str()));
    }
    let names: BTreeMap<&str, Vec<String>> = ["FIRST", "BEFORE", "CLAIMS", "STEPS", "LATER"].into_iter().map(|l| (l, tables::step_names(l))).collect();
    let name = |s: &StepTime| names[s.list][s.at].clone();
    let t = Instant::now();
    let got = tables::run(&rows, jobs, work);
    let ms = |d: Duration| d.as_secs_f64() * 1000.0;
    let mut all: Vec<(Duration, &Entry, Vec<StepTime>)> = rows.iter().zip(got).filter_map(|(e, g)| g.map(|(d, s)| (d, e, s))).collect();
    let stopped = rows.len() - all.len();
    all.sort_by_key(|r| std::cmp::Reverse(r.0));

    // 段ごと: 答えない呼び出しの回数と時間、答えた呼び出しの回数と時間
    let mut by: BTreeMap<String, [(usize, Duration); 2]> = BTreeMap::new();
    let mut file = std::io::BufWriter::new(std::fs::File::create(out).expect("出力"));
    let mut shown = Vec::new();
    for (whole, e, steps) in &all {
        let mut own: BTreeMap<String, (Duration, bool)> = BTreeMap::new();
        for s in steps {
            let cell = &mut by.entry(name(s)).or_default()[usize::from(s.answered)];
            *cell = (cell.0 + 1, cell.1 + s.own);
            let of = own.entry(name(s)).or_default();
            *of = (of.0 + s.own, of.1 || s.answered);
        }
        let inside: Duration = steps.iter().map(|s| s.own).sum();
        let mut own: Vec<_> = own.into_iter().collect();
        own.sort_by_key(|o| std::cmp::Reverse(o.1 .0));
        let long: Vec<String> = own.iter().take(5).map(|(n, (d, yes))| format!("{}{n}={:.1}", if *yes { "○" } else { "" }, ms(*d))).collect();
        let text = e.sliders.iter().map(|(n, v)| format!("${n}={v}")).chain(e.before.iter().cloned()).chain([e.row.clone()]).collect::<Vec<_>>().join(" ; ");
        let line = format!("{:.1}\t{:.1}\t{}\t{text}\t{}", ms(*whole), ms(whole.saturating_sub(inside)), e.place, long.join(" "));
        writeln!(file, "{line}").expect("書く");
        if whole.as_millis() >= limit {
            shown.push(line);
        }
    }
    let total: Duration = all.iter().map(|r| r.0).sum();
    println!("{} 行・{} 秒（並べずに {:.1} 秒）・止まった {stopped}・{limit} ms を超えた {} 行", rows.len(), t.elapsed().as_secs(), total.as_secs_f64(), shown.len());
    shown.iter().take(40).for_each(|l| println!("{l}"));
    let sum = |k: usize| by.values().map(|v| v[k].1).sum::<Duration>().as_secs_f64();
    println!("答えない段の時間の合計 {:.1} 秒・答えた段 {:.1} 秒。段ごと（答えない ms・回数 / 答えた ms・回数）:", sum(0), sum(1));
    let mut by: Vec<_> = by.into_iter().collect();
    by.sort_by_key(|b| std::cmp::Reverse(b.1[0].1));
    by.iter().for_each(|(n, [no, yes])| println!("{:.0}\t{}\t{:.0}\t{}\t{n}", ms(no.1), no.0, ms(yes.1), yes.0));
}
