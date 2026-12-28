//! 行の答えだけを 1 行ずつ TSV で出す（別の方法で計算した答えと突き合わせる道具。開発用）。
//!
//!     cargo run --profile fasttest --example row_answers -- 文のファイル 出力.tsv [並べる数] [1 行の秒]
//!
//! 1 行に 1 つ、エンジンの文。前の行の定義は ` ; ` で区切って前に置き、`$a=2` はスライダー。行は新しく打った行（⚙ の `line=true`）として読む。
//! 出力の欄: 行・種類の文（誤りは「誤り: 文」、落ちれば「止まった」、長すぎれば「時間切れ」）・厳密値の LaTeX・値・ms

use graph_core::equation::{Plot, Space};
use graph_core::eval::Params;
use graph_core::exact::Outcome;
use num_complex::Complex64;
use std::io::{Read, Write};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Mutex;

fn answer(line: &str) -> String {
    graph_core::mesh::set_fixed_timing(true);
    let (sliders, mut rows): (Vec<&str>, Vec<&str>) = line.split(" ; ").partition(|r| r.starts_with('$'));
    let mut params = Params::new();
    for s in sliders {
        let (n, v) = s[1..].split_once('=').expect("スライダー");
        params.insert(n.trim().into(), Complex64::new(v.trim().parse().expect("スライダーの値"), 0.0));
    }
    let mut own = [rows.pop().expect("行").to_string()];
    let clean = |s: &str| s.replace(['\t', '\n'], " ");
    let opened = graph_core::generic::install(&rows.join("\n"), &mut own, &params);
    if let Err(e) = &opened {
        return format!("誤り: {}\t\t", clean(e));
    }
    let src = own[0].as_str();
    let view = [-30.0, 30.0, -30.0, 30.0, -30.0, 30.0];
    let kind = match graph_core::views::look(src, &params, &Space::standard(), view, true, "line=true") {
        Ok(l) => {
            let notes = if let Plot::Scene(s) = &l.plot { s.notes.join(" / ") } else { String::new() };
            format!("{} ‖ {notes}", l.kind)
        }
        Err(e) => format!("誤り: {e}"),
    };
    let (mut exact, mut value) = (String::new(), String::new());
    if !kind.starts_with("成り立") {
        let r = graph_core::exact::evaluate(src, &params);
        exact = match &r.outcome {
            Outcome::Found(_) | Outcome::Guess(_) => r.latex.clone(),
            Outcome::NotExist(s) => format!("無: {s}"),
            _ => String::new(),
        };
        value = graph_core::equation::eval_constant_with(src, &params).map_or(String::new(), |v| v.0.to_string());
    }
    format!("{}\t{}\t{value}", clean(&kind), clean(&exact))
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    // 自分で起こす子: 1 行だけ読んで、答えを標準出力へ
    if let [_, flag, line] = args.as_slice() {
        if flag == "--row" {
            println!("{}", answer(line));
            return;
        }
    }
    let [me, input, out, rest @ ..] = args.as_slice() else { panic!("使い方: row_answers <文のファイル> <出力.tsv> [並べる数] [1 行の秒]") };
    let jobs: usize = rest.first().map_or(4, |j| j.parse().expect("並べる数"));
    let limit: u64 = rest.get(1).map_or(20, |j| j.parse().expect("秒"));
    let text = std::fs::read_to_string(input).unwrap();
    let lines: Vec<&str> = text.lines().collect();
    let (next, done) = (AtomicUsize::new(0), Mutex::new(vec![String::new(); lines.len()]));
    std::thread::scope(|s| {
        for _ in 0..jobs {
            s.spawn(|| loop {
                let k = next.fetch_add(1, Ordering::Relaxed);
                let Some(line) = lines.get(k) else { break };
                let t = std::time::Instant::now();
                // 1 行 1 プロセス: 前の行の状態が残らず、落ちてもほかの行は続く
                let mut child = Command::new(me).args(["--row", line]).stdout(Stdio::piped()).stderr(Stdio::null()).spawn().unwrap();
                let status = loop {
                    if let Some(s) = child.try_wait().unwrap() {
                        break Some(s);
                    }
                    if t.elapsed().as_secs() >= limit {
                        let _ = child.kill();
                        let _ = child.wait();
                        break None;
                    }
                    std::thread::sleep(std::time::Duration::from_millis(3));
                };
                let mut got = String::new();
                child.stdout.take().unwrap().read_to_string(&mut got).unwrap();
                let got = match status {
                    None => "時間切れ\t\t",
                    Some(s) if !s.success() => "止まった\t\t",
                    _ => got.trim_end_matches('\n'),
                };
                done.lock().unwrap()[k] = format!("{line}\t{got}\t{}", t.elapsed().as_millis());
            });
        }
    });
    let mut f = std::fs::File::create(out).unwrap();
    for l in done.into_inner().unwrap() {
        writeln!(f, "{l}").unwrap();
    }
}
