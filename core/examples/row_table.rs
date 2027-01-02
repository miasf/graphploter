//! 真偽の表の行を、1 回の組み立てで全部流す（流し方は `core/scripts/rows/README.md`。ふだんは `run.mjs` が起こす）。
//!
//!     cargo run --profile fasttest --example row_table -- 行.tsv 出力.tsv [--jobs 4] [--secs 30] [--part 1/5] [--solo]
//!
//! 行.tsv の欄: 鍵・読み方・文。文は「前の行 ; 調べる行」（`$a=2` はスライダー）。読み方は空白区切りの言葉で、
//! `読めない`（画面の変換が断った行。計算エンジンには渡さない）・`line`（新しく打った行。⚙ の `line=true`）・`all`（定義の一覧に、調べる行も入れる）・`view=30`（表示範囲の半分。既定は 10）・
//! `値`（式で決めた数の行の値を、スライダーの値として入れる）・`value`（厳密値と値も出す）・`box=-1,1,-2,2`（表示範囲）・`3D`（3D の表示）。
//! `↓` で始まる行は、調べる行より下にある行。` ⏭ ` でつないだ文は、同じスレッドで左から続けて読み、最後の組だけを答える（scripts/fuzz/around.mjs）。
//! 出力の欄: 鍵・終わり方（答えた・誤り・時間切れ・止まった）・種類の文と図の注・厳密値・値・ms。
//!
//! 1 組ごとに新しいスレッドで読む（計算エンジンの状態はスレッドごとなので、前の組の記録は残らない）。組は、起こしたままの処理に順に渡す。
//! 時間切れ・あふれで処理ごと終わったら起こし直す。時間切れ・止まった組は、全部が終わってから、並べる数を半分にして、
//! 新しい処理で流し直す（混んでいたせいの時間切れを除く）。`--solo` は全部の組を 1 組 1 処理で流す（スレッドで流した答えと同じになることの確かめ用）。

use graph_core::equation::{Plot, Space};
use graph_core::eval::Params;
use graph_core::exact::Outcome;
use num_complex::Complex64;
use std::io::{BufRead, BufReader, Write};
use std::process::{Child, ChildStdin, Command, Stdio};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::mpsc::{channel, Receiver, RecvTimeoutError};
use std::sync::Mutex;
use std::time::{Duration, Instant};

/// 1 組の答え（終わり方・種類の文・厳密値・値）
pub fn answer(how: &str, line: &str) -> [String; 4] {
    let sets: Vec<&str> = line.split(" ⏭ ").collect();
    let (last, before) = sets.split_last().expect("1 つはある");
    for before in before {
        // 前の組の答えは捨てる。読むときに止まっても、後の組は読む
        let _ = std::panic::catch_unwind(|| answer_one(how, before));
    }
    answer_one(how, last)
}

fn answer_one(how: &str, line: &str) -> [String; 4] {
    graph_core::mesh::set_fixed_timing(true);
    let wrong = |e: String| ["誤り".to_string(), e, String::new(), String::new()];
    let (sliders, rows): (Vec<&str>, Vec<&str>) = line.split(" ; ").partition(|r| r.starts_with('$') && r.contains('='));
    let mut params = Params::new();
    for s in sliders {
        let (n, v) = s[1..].split_once('=').unwrap_or_default();
        let Ok(v) = v.trim().parse() else { return wrong(format!("スライダーの値が数でない: {s}")) };
        params.insert(n.trim().into(), Complex64::new(v, 0.0));
    }
    let (below, rows): (Vec<&str>, Vec<&str>) = rows.into_iter().partition(|r| r.starts_with('↓'));
    let Some((last, above)) = rows.split_last() else { return wrong("調べる行が無い".into()) };
    let has = |w: &str| how.split(' ').any(|h| h == w);
    // 定義の行の族の座標の数は、表示の次元で決まる（画面の `plot` も、定義より先に入れる）
    let flat = !has("3D");
    graph_core::equation::set_flat_view(flat);
    if has("読めない") {
        // 画面の変換が断った行。文の欄は、その誤りの文
        return wrong(line.to_string());
    }
    let half: f64 = how.split(' ').find_map(|h| h.strip_prefix("view=")).map_or(10.0, |v| v.parse().expect("表示範囲"));
    let mut own = [last.to_string()];
    let mut defs = if has("all") { rows.clone() } else { above.to_vec() };
    defs.extend(below.iter().map(|r| r.trim_start_matches('↓')));
    if has("値") {
        written_values(&defs.join("\n"), above, &mut params);
    }
    let _defs = match graph_core::generic::install(&defs.join("\n"), &mut own, &params) {
        Ok(d) => d,
        Err(e) => return wrong(e),
    };
    let mut view = [-half, half, -half, half, -half, half];
    if let Some(b) = how.split(' ').find_map(|h| h.strip_prefix("box=")) {
        b.split(',').zip(view.iter_mut()).for_each(|(t, v)| *v = t.parse().expect("表示範囲"));
    }
    let look = graph_core::views::look(&own[0], &params, &Space::standard(), view, flat, if has("line") { "line=true" } else { "" });
    let (end, kind) = match look {
        Ok(l) => {
            let notes = if let Plot::Scene(s) = &l.plot { s.notes.join(" / ") } else { String::new() };
            ("答えた", if notes.is_empty() { l.kind } else { format!("{} ‖ {notes}", l.kind) })
        }
        Err(e) => ("誤り", e),
    };
    let (mut exact, mut value) = (String::new(), String::new());
    if has("value") {
        let params = graph_core::unrelated_rows::seen(&own[0], &params);
        let r = graph_core::exact::evaluate(&own[0], &params);
        exact = match &r.outcome {
            Outcome::Found(_) | Outcome::Guess(_) => r.latex.clone(),
            Outcome::NotExist(s) => format!("無: {s}"),
            _ => String::new(),
        };
        value = graph_core::equation::eval_constant_with(&own[0], &params).map_or(String::new(), |v| v.0.to_string());
    }
    [end.into(), kind, exact, value]
}

/// `m={ord}_0f`・`z_1=i` のように、式で決めた数の行の値を、画面と同じくスライダーの値として入れる（値は、画面と同じ入口で描いて読む）
fn written_values(defs: &str, above: &[&str], params: &mut Params) {
    for row in above {
        let Some((name, _)) = row.split_once('=') else { continue };
        if name.contains(['(', '⇔', '⦃']) || row.contains(['⦃', '⟦']) {
            continue;
        }
        let view = [-5.0, 5.0, -5.0, 5.0, -5.0, 5.0];
        let mut own = [row.to_string()];
        let named = graph_core::generic::install(defs, &mut own, params)
            .and_then(|_d| graph_core::views::look(&own[0], params, &Space::standard(), view, true, "line=true").map(|l| l.kind.contains("パラメータ")));
        if named != Ok(true) {
            continue;
        }
        graph_core::definitions(defs);
        let names: Vec<&str> = params.keys().map(String::as_str).collect();
        let values: Vec<f64> = params.values().flat_map(|v| [v.re, v.im]).collect();
        let drawn = graph_core::plot(
            row, &view, 20, 20, "", &[], &names.join(","), &values, "", 3, &[0, 1, 2], &[0.0; 3], &[f64::NAN; 6], "", &[], 16, &[0.0; 10], &[0.0; 5], 0.0, 0, false, true, 1, false, 0,
        );
        let Ok(m) = drawn else { continue };
        if let ([re, im], false) = (&m.param_value()[..], m.param_name().is_empty()) {
            params.insert(m.param_name(), Complex64::new(*re, *im));
        }
    }
}

/// 起こしたままの処理: 標準入力の「読み方 TAB 文」を 1 つ読むごとに、新しいスレッドで答える
fn serve() {
    static AT: Mutex<String> = Mutex::new(String::new());
    std::panic::set_hook(Box::new(|p| *AT.lock().unwrap_or_else(|e| e.into_inner()) = p.to_string()));
    for line in std::io::stdin().lock().lines().map_while(Result::ok) {
        let t = Instant::now();
        let work = move || {
            let (how, text) = line.split_once('\t').expect("読み方と文");
            answer(how, text)
        };
        // 大きさは、表を読む core のテスト（tests/common/sets.rs の check_table）と同じ 64 MB
        let got = std::thread::Builder::new().stack_size(64 << 20).spawn(work).expect("スレッド").join();
        let got = got.unwrap_or_else(|_| ["止まった".into(), AT.lock().unwrap_or_else(|e| e.into_inner()).clone(), String::new(), String::new()]);
        let cells: Vec<String> = got.iter().map(|c| c.replace(['\t', '\n', '\r'], " ")).collect();
        let mut out = std::io::stdout().lock();
        if writeln!(out, "{}\t{}", cells.join("\t"), t.elapsed().as_millis()).and_then(|_| out.flush()).is_err() {
            return;
        }
    }
}

struct Server {
    child: Child,
    to: ChildStdin,
    from: Receiver<String>,
}

impl Server {
    fn start(me: &str) -> Self {
        // メモリの上限（4 GB）はシェルの ulimit で。使い切った組だけが「止まった」になる
        let mut c = Command::new(if cfg!(windows) { me } else { "sh" });
        if !cfg!(windows) {
            c.args(["-c", "ulimit -v 4194304; ulimit -c 0; exec \"$0\" \"$@\"", me]);
        }
        let mut child = c.arg("--serve").stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::null()).spawn().expect("処理を起こせない");
        let to = child.stdin.take().expect("入力");
        let out = child.stdout.take().expect("出力");
        let (tx, from) = channel();
        std::thread::spawn(move || {
            for l in BufReader::new(out).lines().map_while(Result::ok) {
                if tx.send(l).is_err() {
                    break;
                }
            }
        });
        Self { child, to, from }
    }

    fn end(mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

/// 1 組を流す。時間切れ・処理ごと終わったときは、処理を捨てる（次の組で起こし直す）
fn run(server: &mut Option<Server>, me: &str, secs: u64, row: &str) -> String {
    let t = Instant::now();
    let s = server.get_or_insert_with(|| Server::start(me));
    let sent = writeln!(s.to, "{row}").and_then(|_| s.to.flush());
    let got = if sent.is_ok() { s.from.recv_timeout(Duration::from_secs(secs)) } else { Err(RecvTimeoutError::Disconnected) };
    got.unwrap_or_else(|e| {
        if let Some(s) = server.take() {
            s.end();
        }
        let end = if matches!(e, RecvTimeoutError::Timeout) { format!("時間切れ\t{secs} 秒で終わらない") } else { "止まった\t処理ごと終わった（スタックかメモリ）".into() };
        format!("{end}\t\t\t{}", t.elapsed().as_millis())
    })
}

/// 新しい処理で 1 組だけ
fn alone(me: &str, secs: u64, row: &str) -> String {
    let mut server = None;
    let got = run(&mut server, me, secs, row);
    if let Some(s) = server {
        s.end();
    }
    got
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.get(1).is_some_and(|a| a == "--serve") {
        return serve();
    }
    let opt = |n: &str| args.iter().position(|a| a == n).and_then(|k| args.get(k + 1)).map(String::as_str);
    let number = |n: &str, d: usize| opt(n).map_or(d, |v| v.parse().expect("数"));
    let (me, Some(input), Some(out)) = (&args[0], args.get(1), args.get(2)) else {
        panic!("使い方: row_table <行.tsv> <出力.tsv> [--jobs 4] [--secs 30] [--part 1/5] [--solo]")
    };
    let (jobs, secs, solo) = (number("--jobs", 4), number("--secs", 30) as u64, args.iter().any(|a| a == "--solo"));
    let (part, parts) = opt("--part").map_or((1, 1), |p| p.split_once('/').map(|(a, b)| (a.parse::<usize>().expect("何台目"), b.parse::<usize>().expect("台数"))).expect("--part 1/5"));
    assert!((1..=parts).contains(&part), "--part {part}/{parts}");
    let text = std::fs::read_to_string(input).expect("行の表");
    // 並びの近い行は重さも近いので、1 つおきに配る
    let rows: Vec<(&str, &str)> = text.lines().skip(part - 1).step_by(parts).map(|l| l.split_once('\t').expect("鍵 TAB 読み方 TAB 文")).collect();
    let (next, done) = (AtomicUsize::new(0), Mutex::new(vec![String::new(); rows.len()]));
    std::thread::scope(|s| {
        for _ in 0..jobs {
            s.spawn(|| {
                let mut server = None;
                loop {
                    let k = next.fetch_add(1, Ordering::Relaxed);
                    let Some((_, row)) = rows.get(k) else { break };
                    let got = if solo { alone(me, secs, row) } else { run(&mut server, me, secs, row) };
                    done.lock().expect("鍵")[k] = got;
                }
                if let Some(s) = server {
                    s.end();
                }
            });
        }
    });
    let broken: Vec<usize> = (0..rows.len()).filter(|k| done.lock().expect("鍵")[*k].starts_with(['時', '止'])).collect();
    let next = AtomicUsize::new(0);
    std::thread::scope(|s| {
        for _ in 0..(jobs / 2).max(1) {
            s.spawn(|| {
                while let Some(&k) = broken.get(next.fetch_add(1, Ordering::Relaxed)) {
                    let got = alone(me, secs, rows[k].1);
                    done.lock().expect("鍵")[k] = got;
                }
            });
        }
    });
    let done = done.into_inner().expect("鍵");
    let mut f = std::io::BufWriter::new(std::fs::File::create(out).expect("出力"));
    for ((key, _), got) in rows.iter().zip(&done) {
        writeln!(f, "{key}\t{got}").expect("書く");
    }
    f.flush().expect("書く");
}
