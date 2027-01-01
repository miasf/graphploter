//! 行を読む順番で答えが変わらないかを確かめる（前の行の覚え書きが残って、答えが変わる所を探す。開発用）。
//!
//!     cargo run --profile fasttest --example row_order -- 文のファイル 出力.tsv [--jobs 4] [--chunk 1] [--secs 20] [--alone]
//!
//! 文のファイルは 1 行に 1 組、「 ; 」でつないだ行（`row_answers` と同じ。`$a=2` はスライダー）。組の全部の行を、画面と同じく
//! 組の全部の行を定義として渡して読む。読み方は 3 通り: 1 行ずつ別のプロセス（単独）・1 つのプロセスで上から（順）・下から（逆順）。
//! `--chunk n`: n 組を続けて 1 つのプロセスで読む（ほかの図の行が残した覚え書きも見る）。
//! `--alone`: 組の終わりの行だけを、単独でだけ読む（答えと時間の表を作る。直す前と後で比べる）。
//!
//! 出力の欄: 組の番号・行の番号・違い（同じ・順・逆順・時間切れ・止まった）・単独の ms・順の ms・行・単独の答え・違った答え。
//! 終わりに、違う行の数と、単独で 1 秒を超えた行の数を出す。

use graph_core::equation::{Plot, Space};
use graph_core::eval::Params;
use graph_core::exact::Outcome;
use num_complex::Complex64;
use std::io::{BufRead, BufReader, Write};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::mpsc::channel;
use std::sync::Mutex;
use std::time::{Duration, Instant};

/// 組の中の、スライダーでない行
fn rows_of(line: &str) -> Vec<&str> {
    line.split(" ; ").filter(|r| !r.starts_with('$')).collect()
}

/// 組 `line` の `k` 行目の答え（種類の文・注・厳密値・値）
fn answer(line: &str, k: usize) -> String {
    graph_core::mesh::set_fixed_timing(true);
    let mut params = Params::new();
    for s in line.split(" ; ").filter_map(|r| r.strip_prefix('$')) {
        let (n, v) = s.split_once('=').unwrap_or(("a", "0"));
        let (re, im) = v.split_once(',').unwrap_or((v, "0"));
        let num = |x: &str| x.trim().parse().unwrap_or(0.0);
        params.insert(n.trim().into(), Complex64::new(num(re), num(im)));
    }
    let rows = rows_of(line);
    let Some(row) = rows.get(k) else { return String::new() };
    let mut own = [row.to_string()];
    graph_core::equation::set_flat_view(true);
    let opened = graph_core::generic::install(&rows.join("\n"), &mut own, &params);
    let text = match &opened {
        Err(e) => format!("誤り: {e}"),
        Ok(_) => {
            let src = own[0].as_str();
            let kind = match graph_core::views::look(src, &params, &Space::standard(), [-10.0, 10.0, -10.0, 10.0, -10.0, 10.0], true, "line=true") {
                Ok(l) => format!("{} ‖ {}", l.kind, if let Plot::Scene(s) = &l.plot { s.notes.join(" / ") } else { String::new() }),
                Err(e) => format!("誤り: {e}"),
            };
            if kind.starts_with("成り立") {
                kind
            } else {
                let r = graph_core::exact::evaluate(src, &params);
                let exact = match &r.outcome {
                    Outcome::Found(_) | Outcome::Guess(_) => r.latex.clone(),
                    Outcome::NotExist(s) => format!("無: {s}"),
                    _ => String::new(),
                };
                let value = graph_core::equation::eval_constant_with(src, &params).map_or(String::new(), |v| v.0.to_string());
                format!("{kind} ‖ {exact} ‖ {value}")
            }
        }
    };
    text.replace(['\t', '\n', '\r'], " ")
}

/// 子のプロセスで、`tasks`（組の文と行の番号）を順に読む。終わらなければ、そこから先は別の子で続ける。返すのは (答え, ms)
fn read(me: &str, tasks: &[(&str, usize)], secs: u64) -> Vec<(String, u128)> {
    let mut out: Vec<(String, u128)> = Vec::new();
    while out.len() < tasks.len() {
        let mut child = Command::new(me).arg("--serve").stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::null()).spawn().expect("子");
        let (mut to, from) = (child.stdin.take().expect("入力"), child.stdout.take().expect("出力"));
        let (tx, rx) = channel();
        std::thread::spawn(move || BufReader::new(from).lines().map_while(Result::ok).for_each(|l| drop(tx.send(l))));
        while let Some((line, k)) = tasks.get(out.len()) {
            let t = Instant::now();
            let sent = writeln!(to, "{k}\t{line}").and_then(|_| to.flush()).is_ok();
            let got = if sent { rx.recv_timeout(Duration::from_secs(secs)).ok() } else { None };
            let ms = t.elapsed().as_millis();
            let stop = got.is_none();
            out.push((got.unwrap_or_else(|| if ms >= u128::from(secs) * 1000 { "時間切れ".into() } else { "止まった".into() }), ms));
            if stop {
                break;
            }
        }
        let _ = child.kill();
        let _ = child.wait();
    }
    out
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.get(1).is_some_and(|a| a == "--serve") {
        // 画面の WASM と同じ 4 MB のスタックで
        let run = || {
            for l in std::io::stdin().lock().lines().map_while(Result::ok) {
                let (k, line) = l.split_once('\t').expect("番号");
                println!("{}", answer(line, k.parse().expect("番号")));
            }
        };
        std::thread::Builder::new().stack_size(4 << 20).spawn(run).expect("糸").join().expect("糸が落ちた");
        return;
    }
    let opt = |n: &str, d: u64| args.iter().position(|a| a == n).and_then(|k| args.get(k + 1)).map_or(d, |v| v.parse().expect("数"));
    let (Some(input), Some(out)) = (args.get(1), args.get(2)) else {
        panic!("使い方: row_order <文のファイル> <出力.tsv> [--jobs 4] [--chunk 1] [--secs 20] [--alone]")
    };
    let (secs, chunk, alone_only) = (opt("--secs", 20), opt("--chunk", 1).max(1) as usize, args.iter().any(|a| a == "--alone"));
    let text = std::fs::read_to_string(input).expect("文のファイル");
    let groups: Vec<(usize, &str)> = text.lines().enumerate().filter(|(_, l)| !rows_of(l).is_empty()).collect();
    let chunks: Vec<&[(usize, &str)]> = groups.chunks(if alone_only { 1 } else { chunk }).collect();
    let (next, file) = (AtomicUsize::new(0), Mutex::new(std::io::BufWriter::new(std::fs::File::create(out).expect("出力"))));
    let (differ, slow) = (AtomicUsize::new(0), AtomicUsize::new(0));
    std::thread::scope(|s| {
        for _ in 0..opt("--jobs", 4) {
            s.spawn(|| {
                while let Some(part) = chunks.get(next.fetch_add(1, Ordering::Relaxed)) {
                    let all = part.iter().flat_map(|&(g, l)| {
                        let n = rows_of(l).len();
                        (if alone_only { n - 1 } else { 0 }..n).map(move |k| (g, l, k))
                    });
                    let list: Vec<(usize, &str, usize)> = all.collect();
                    let tasks: Vec<(&str, usize)> = list.iter().map(|t| (t.1, t.2)).collect();
                    let alone: Vec<(String, u128)> = tasks.iter().flat_map(|t| read(&args[0], &[*t], secs)).collect();
                    let down = if alone_only { alone.clone() } else { read(&args[0], &tasks, secs) };
                    let up = if alone_only {
                        alone.clone()
                    } else {
                        let back: Vec<(&str, usize)> = tasks.iter().rev().copied().collect();
                        let mut up = read(&args[0], &back, secs);
                        up.reverse();
                        up
                    };
                    for (i, (g, line, k)) in list.iter().enumerate() {
                        let a = &alone[i];
                        let (word, other) = match () {
                            _ if matches!(a.0.as_str(), "時間切れ" | "止まった") => (a.0.as_str(), ""),
                            _ if down[i].0 != a.0 => ("順", down[i].0.as_str()),
                            _ if up[i].0 != a.0 => ("逆順", up[i].0.as_str()),
                            _ => ("同じ", ""),
                        };
                        differ.fetch_add(usize::from(matches!(word, "順" | "逆順")), Ordering::Relaxed);
                        slow.fetch_add(usize::from(a.1 > 1000), Ordering::Relaxed);
                        let shown = if alone_only { line } else { rows_of(line)[*k] };
                        writeln!(file.lock().expect("鍵"), "{g}\t{k}\t{word}\t{}\t{}\t{shown}\t{}\t{other}", a.1, down[i].1, a.0).expect("書く");
                    }
                }
            });
        }
    });
    println!("{} 組・順番で答えの違う行 {}・1 秒を超えた行 {}", groups.len(), differ.load(Ordering::Relaxed), slow.load(Ordering::Relaxed));
}
