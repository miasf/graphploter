//! でたらめな行を流して、止まる・落ちる・終わらない・メモリがあふれる行を探す（開発用。流し方は `core/scripts/fuzz/README.md`）。
//!
//!     cargo run --profile fasttest --example fuzz_rows -- 文のファイル 出力.tsv [--jobs 3] [--secs 10] [--mem 3] [--stack 4096] [--small] [--fixed] [--stages]
//!
//! 文のファイルは 1 行に 1 つ、「ほかの行 ; 見る行」（`row_answers` と同じ。`$a=2`・`$c=1,2` はスライダー）。
//! 出力の欄: 番号・分類（ok・err・panic・stack・memory・time・died・changed）・落ちた所か答え・ms・行。
//! 行は、メモリとスタックの上限を付けた別のプロセスで順に流し、落ちたら作り直す。落ちた行は新しいプロセスで 1 行だけ流し直して確かめる
//! （それで落ちなければ「前の行が残した状態で落ちた」として `state:` を付ける）。
//! `--small`: 落ちた所ごとに 1 つ、行を縮めて（最小の再現）`出力.tsv.small` に書く。`--fixed`: 時間で描き方を変えない（答えを比べるとき）。
//! `--stages`: 答えの終わりに、段ごとの時間と仕事の量を「‖‖ 定義 1/20・種類 250/3100」（ms と、`graph_core::effort` の千単位）の形で付ける（遅い行が、どの段で遅いか）。

use graph_core::equation::{Plot, Space};
use graph_core::eval::Params;
use graph_core::exact::Outcome;
use num_complex::Complex64;
use std::collections::BTreeMap;
use std::io::{BufRead, BufReader, Read, Write};
use std::process::{Child, ChildStdin, Command, Stdio};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::mpsc::{channel, Receiver, RecvTimeoutError};
use std::sync::Mutex;
use std::time::{Duration, Instant};

const VIEW: [f64; 6] = [-5.0, 5.0, -5.0, 5.0, -5.0, 5.0];

thread_local! {
    /// 1 行の段と、始まった時刻（`--stages`）
    static STAGES: std::cell::RefCell<Vec<(&'static str, Instant, u64)>> = const { std::cell::RefCell::new(Vec::new()) };
}

/// 覚えた段ごとの時間と、数えた仕事の量（「定義 1/20・種類 250/3100」。ms と、`effort` の千単位）。読むと消える
fn stage_times() -> String {
    let all = STAGES.with(std::cell::RefCell::take);
    let ends = all.iter().skip(1).map(|x| (x.1, x.2)).chain([(Instant::now(), graph_core::effort::total())]);
    all.iter().zip(ends).map(|((s, from, n), (to, m))| format!("{s} {}/{}", to.duration_since(*from).as_millis(), (m - n) / 1000)).collect::<Vec<_>>().join("・")
}

/// 画面と同じ順に、定義を開く → 種類と注 → 厳密値 → 図（2D と 3D）。答えの文と図のハッシュを返す
fn answer(line: &str) -> String {
    let (sliders, mut rows): (Vec<&str>, Vec<&str>) = line.split(" ; ").partition(|r| r.starts_with('$') && r.contains('='));
    let mut params = Params::new();
    for s in sliders {
        let (n, v) = s[1..].split_once('=').unwrap_or(("a", "0"));
        let (re, im) = v.split_once(',').unwrap_or((v, "0"));
        let num = |x: &str| x.trim().parse().unwrap_or(0.0);
        params.insert(n.trim().into(), Complex64::new(num(re), num(im)));
    }
    let Some(last) = rows.pop() else { return "err\t行が無い".into() };
    let mut own = [last.to_string()];
    let clean = |s: &str| s.replace(['\t', '\n', '\r'], " ");
    let defs = rows.join("\n");
    let stage = |s: &'static str| {
        eprintln!("段: {s}");
        STAGES.with(|t| t.borrow_mut().push((s, Instant::now(), graph_core::effort::total())));
    };
    stage("定義");
    // 画面（`plot`）と同じく、2D かどうかは定義を開く前に決める（ℂ の宣言の行を、空間で z = 0 の上に置くかが変わる）
    graph_core::equation::set_flat_view(true);
    let _opened = match graph_core::generic::install(&defs, &mut own, &params) {
        Ok(o) => o,
        Err(e) => return format!("err\t{}", clean(&e)),
    };
    let src = own[0].as_str();
    stage("種類");
    // 画面と同じく、1 回の頼みの持ち時間の中で（長い仕事は途中の答えを返す）
    let slice = graph_core::timing::begin_slice();
    let key = graph_core::timing::digest(&[&line]);
    graph_core::timing::set_request_key(Some(key.clone()));
    let (kind, notes) = match graph_core::views::look(src, &params, &Space::standard(), VIEW, true, "line=true") {
        Ok(l) => (l.kind.clone(), if let Plot::Scene(s) = &l.plot { s.notes.join(" / ") } else { String::new() }),
        Err(e) => return format!("err\t{}", clean(&e)),
    };
    drop(slice);
    stage("厳密値");
    let r = graph_core::exact::evaluate(src, &params);
    let exact = match &r.outcome {
        Outcome::Found(_) | Outcome::Guess(_) => r.latex.clone(),
        Outcome::NotExist(s) => format!("無: {s}"),
        _ => String::new(),
    };
    stage("値");
    let slice = graph_core::timing::begin_slice();
    let value = graph_core::equation::eval_constant_with(src, &params).map_or(String::new(), |v| v.0.to_string());
    drop(slice);
    let names: Vec<&str> = params.keys().map(String::as_str).collect();
    let values: Vec<f64> = params.values().flat_map(|v| [v.re, v.im]).collect();
    let mut hashes = Vec::new();
    let tau = std::f64::consts::TAU;
    // 2D で描けない行が 3D で描けることもある。描く途中の誤りは JsError を作る所で止まるので、親が「誤り」と読む
    for flat in [true, false] {
        stage(if flat { "図 2D" } else { "図 3D" });
        {
            let _slice = graph_core::timing::begin_slice();
            graph_core::timing::set_request_key(Some(key.clone()));
            if graph_core::views::look(src, &params, &Space::standard(), VIEW, flat, "").is_err() {
                continue;
            }
        }
        graph_core::definitions(&defs);
        let drawn = graph_core::plot(
            last, &VIEW, 60, 40, "t,u,v", &[0.0, tau, 0.0, tau, 0.0, tau], &names.join(","), &values, "", 3, &[0, 1, 2], &[0.0; 3], &[f64::NAN; 6], "", &[], 16, &[0.0; 10],
            &[0.0; 5], 0.0, 0, false, flat, 1, false, 0,
        );
        let Ok(mut m) = drawn else { continue };
        // 図の中身ごとのハッシュ（全部・頂点・三角形・線・破線・○・そのほかの線・印・場面の順。空は -）
        let hash = |bits: &mut dyn Iterator<Item = u32>| {
            let mut n = 0;
            let h = bits.fold(0xcbf2_9ce4_8422_2325u64, |h, x| {
                n += 1;
                x.to_le_bytes().iter().fold(h, |h, b| (h ^ *b as u64).wrapping_mul(0x0100_0000_01b3))
            });
            if n == 0 { "-".to_string() } else { format!("{:08x}", h as u32 ^ (h >> 32) as u32) }
        };
        let lists = [m.positions(), m.take_outline(), m.take_outline_dashed(), m.take_holes(), m.take_extra(), m.take_marks(), m.take_scene_data()];
        let mut all: Vec<String> = lists.iter().map(|l| hash(&mut l.iter().map(|v| v.to_bits()))).collect();
        all.insert(1, hash(&mut m.indices().into_iter()));
        // 全部をつないだハッシュ（始めの 1 つ）
        let whole = lists.iter().flatten().map(|v| v.to_bits()).chain(m.indices()).fold(0xcbf2_9ce4_8422_2325u64, |h, x| {
            x.to_le_bytes().iter().fold(h, |h, b| (h ^ *b as u64).wrapping_mul(0x0100_0000_01b3))
        });
        all.insert(0, format!("{whole:016x}"));
        hashes.push(all.join("/"));
    }
    format!("ok\t{} ‖ {} ‖ {} ‖ {value} ‖ {}", clean(&kind), clean(&notes), clean(&exact), hashes.join(","))
}

fn serve(stack: usize, fixed: bool, stages: bool) {
    // 画面の WASM のスタックは 4 MB（web/scripts/wasm.mjs の STACK）。同じ大きさの糸で流す（値はスレッドごとなので、1 つの糸で全部流す）
    // FUZZ_MOST: 仕事の量の上限を替える（上限に届く行が、ほんとうはどれだけ要るかを測る）
    let most = std::env::var("FUZZ_MOST").ok().and_then(|v| v.parse().ok()).unwrap_or(graph_core::effort::MOST);
    let run = move || {
        graph_core::mesh::set_fixed_timing(fixed);
        let stdin = std::io::stdin();
        for line in stdin.lock().lines().map_while(Result::ok) {
            // 「⟲」でつないだ行は、順に流して、始めと終わりの答えと図が同じかを見る（スライダーを動かして戻す）
            let all: Vec<String> = graph_core::effort::with_limit(most, || line.split('⟲').map(answer).collect());
            let times = stage_times();
            let got = match all.as_slice() {
                [a, .., b] if a != b => format!("changed\t{} ⟲ {}", a.replace('\t', " "), b.replace('\t', " ")),
                [.., b] => b.clone(),
                [] => String::new(),
            };
            let got = if stages { format!("{got} ‖‖ {times}") } else { got };
            let mut out = std::io::stdout().lock();
            writeln!(out, "{got}").and_then(|_| out.flush()).expect("親が居ない");
        }
    };
    std::thread::Builder::new().stack_size(stack * 1024).spawn(run).expect("糸").join().expect("糸が落ちた");
}

struct Limits {
    me: String,
    secs: u64,
    mem: u64,
    stack: usize,
    fixed: bool,
    stages: bool,
}

struct Server {
    child: Child,
    to: ChildStdin,
    from: Receiver<String>,
    said: std::thread::JoinHandle<String>,
}

impl Server {
    fn start(l: &Limits) -> Self {
        // メモリの上限はシェルの ulimit で（エンジンに新しい依存を足さない）
        // （Windows のシェルは exec で入れ替わらず、止めても中身のプロセスが残るので、じかに起こす）
        let mut c = Command::new(if cfg!(windows) { l.me.as_str() } else { "sh" });
        if !cfg!(windows) {
            c.args(["-c", &format!("ulimit -v {}; ulimit -c 0; exec \"$0\" \"$@\"", l.mem * 1024 * 1024), &l.me]);
        }
        c.args(["--serve", &l.stack.to_string()]);
        if l.fixed {
            c.arg("--fixed");
        }
        if l.stages {
            c.arg("--stages");
        }
        let mut child = c.stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped()).spawn().expect("子を起こせない");
        let to = child.stdin.take().expect("入力");
        let out = child.stdout.take().expect("出力");
        let mut err = child.stderr.take().expect("誤り");
        let (tx, from) = channel();
        std::thread::spawn(move || {
            for l in BufReader::new(out).lines().map_while(Result::ok) {
                if tx.send(l).is_err() {
                    break;
                }
            }
        });
        // 終わりの 8 KB ほどだけを残す
        let said = std::thread::spawn(move || {
            let (mut kept, mut buf) = (Vec::new(), [0u8; 4096]);
            while let Ok(n @ 1..) = err.read(&mut buf) {
                kept.extend_from_slice(&buf[..n]);
                if kept.len() > 16384 {
                    kept.drain(..kept.len() - 8192);
                }
            }
            String::from_utf8_lossy(&kept).into_owned()
        });
        Self { child, to, from, said }
    }

    fn end(mut self) -> String {
        let _ = self.child.kill();
        let _ = self.child.wait();
        self.said.join().unwrap_or_default()
    }
}

/// 1 行を流す。落ちたら子を捨てる（`server` は None に戻る）。返すのは (分類, 答えか落ちた所)
fn run(server: &mut Option<Server>, l: &Limits, line: &str) -> (String, String) {
    let s = server.get_or_insert_with(|| Server::start(l));
    let sent = writeln!(s.to, "{line}").and_then(|_| s.to.flush());
    let got = if sent.is_ok() { s.from.recv_timeout(Duration::from_secs(l.secs)) } else { Err(RecvTimeoutError::Disconnected) };
    if let Ok(g) = got {
        let (class, rest) = g.split_once('\t').unwrap_or((&g, ""));
        return (class.into(), rest.into());
    }
    let late = matches!(got, Err(RecvTimeoutError::Timeout));
    let said = server.take().expect("子").end();
    let stage = said.lines().rev().find_map(|x| x.strip_prefix("段: ")).unwrap_or("?").to_string();
    if late {
        return ("time".into(), stage);
    }
    if said.contains("non-wasm") {
        return ("err".into(), format!("描くときの誤り（{stage}）"));
    }
    if said.contains("overflowed its stack") {
        return ("stack".into(), stage);
    }
    if said.contains("memory allocation of") {
        return ("memory".into(), stage);
    }
    let mut lines = said.lines().skip_while(|x| !x.contains("panicked at"));
    match lines.next() {
        Some(at) => {
            let place = at.split("panicked at ").nth(1).unwrap_or(at).trim_end_matches(':');
            ("panic".into(), format!("{place} {} [{stage}]", lines.next().unwrap_or("").chars().take(120).collect::<String>()))
        }
        None => ("died".into(), stage),
    }
}

fn bad(class: &str) -> bool {
    !matches!(class, "ok" | "err")
}

/// 同じ落ち方か（パニックは場所まで、ほかは分類と段）
fn cause(got: &(String, String)) -> String {
    if got.0.ends_with("panic") {
        format!("{} {}", got.0, got.1.split(' ').next().unwrap_or(""))
    } else if got.0 == "changed" {
        got.0.clone()
    } else {
        format!("{} {}", got.0, got.1)
    }
}

/// 同じ落ち方のまま、行を縮める（行を抜く → 字のかたまりを半分ずつの大きさで抜く）。時間の上限は 1 つ 3 分
fn shrink(l: &Limits, line: &str, want: &str) -> String {
    let start = Instant::now();
    let mut server = None;
    let mut fails = |s: &str| start.elapsed().as_secs() < 180 && cause(&run(&mut server, l, s)) == want;
    let mut rows: Vec<String> = line.split(" ; ").map(String::from).collect();
    let mut k = 0;
    while rows.len() > 1 && k < rows.len() {
        let mut less = rows.clone();
        less.remove(k);
        if fails(&less.join(" ; ")) {
            rows = less;
        } else {
            k += 1;
        }
    }
    let mut chars: Vec<char> = rows.join(" ; ").chars().collect();
    let mut size = chars.len() / 2;
    while size > 0 {
        let (mut at, mut cut) = (0, false);
        while at < chars.len() {
            let less: String = chars[..at].iter().chain(&chars[(at + size).min(chars.len())..]).collect();
            if !less.is_empty() && fails(&less) {
                (chars, cut) = (less.chars().collect(), true);
            } else {
                at += size;
            }
        }
        if !(cut && size == 1) {
            size /= 2;
        }
    }
    if let Some(s) = server {
        s.end();
    }
    chars.into_iter().collect()
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let flag = |n: &str| args.iter().any(|a| a == n);
    if args.get(1).is_some_and(|a| a == "--serve") {
        return serve(args[2].parse().expect("KB"), flag("--fixed"), flag("--stages"));
    }
    let opt = |n: &str, d: u64| args.iter().position(|a| a == n).and_then(|k| args.get(k + 1)).map_or(d, |v| v.parse().expect("数"));
    let (Some(input), Some(out)) = (args.get(1), args.get(2)) else {
        panic!("使い方: fuzz_rows <文のファイル> <出力.tsv> [--jobs 3] [--secs 10] [--mem 3] [--stack 4096] [--small] [--fixed] [--stages]")
    };
    let l = Limits { me: args[0].clone(), secs: opt("--secs", 10), mem: opt("--mem", 3), stack: opt("--stack", 4096) as usize, fixed: flag("--fixed"), stages: flag("--stages") };
    let text = std::fs::read_to_string(input).expect("文のファイル");
    let lines: Vec<&str> = text.lines().collect();
    let next = AtomicUsize::new(0);
    // 途中で止めても残るように、終わった順に書く
    let file = Mutex::new(std::fs::File::create(out).expect("出力"));
    let found: Mutex<BTreeMap<String, (usize, String)>> = Mutex::default();
    std::thread::scope(|s| {
        for _ in 0..opt("--jobs", 3) {
            s.spawn(|| {
                let mut server = None;
                loop {
                    let k = next.fetch_add(1, Ordering::Relaxed);
                    let Some(line) = lines.get(k) else { break };
                    let t = Instant::now();
                    let mut got = run(&mut server, &l, line);
                    let ms = t.elapsed().as_millis();
                    if bad(&got.0) {
                        let mut alone = None;
                        let again = run(&mut alone, &l, line);
                        if let Some(s) = alone {
                            s.end();
                        }
                        got = if bad(&again.0) { again } else { (format!("state:{}", got.0), got.1) };
                        let mut f = found.lock().expect("鍵");
                        let e = f.entry(cause(&got)).or_insert((0, line.to_string()));
                        e.0 += 1;
                        if line.len() < e.1.len() {
                            e.1 = line.to_string();
                        }
                    }
                    writeln!(file.lock().expect("鍵"), "{k}\t{}\t{}\t{ms}\t{line}", got.0, got.1).expect("書く");
                }
                if let Some(s) = server {
                    s.end();
                }
            });
        }
    });
    let found = found.into_inner().expect("鍵");
    let mut small = flag("--small").then(|| std::fs::File::create(format!("{out}.small")).expect("出力"));
    println!("{} 行・落ち方 {} 通り", lines.len(), found.len());
    for (why, (n, line)) in &found {
        let line = match &mut small {
            Some(f) if !why.starts_with("state:") => {
                let least = shrink(&l, line, why);
                writeln!(f, "{why}\t{n}\t{least}").expect("書く");
                least
            }
            _ => line.clone(),
        };
        println!("{n}\t{why}\t{}", line.chars().take(300).collect::<String>());
    }
}
