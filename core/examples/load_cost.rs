//! 大きい入力の負荷を、画面と同じ入口（`plot`）で測る（`docs/perf/load.md`）。
//!
//! ```text
//! cargo run --profile fasttest --example load_cost -- [--limit 秒] [--only 名前の一部] [--times 回数] [--jobs 並べる数] [例のファイル]
//! cargo run --profile fasttest --example load_cost -- --row '例の 1 行'      … 1 行だけ、この中で（callgrind 用）
//! ```
//!
//! 例のファイル（既定は `load_cases.txt`）の 1 行 = 名前・タブ・`;;` で区切った行（最後が描く行）。`$a=0.5` はスライダー（1 歩で 0.001 動かす。
//! `$n=5+1` は 1 歩が 1）、`%flat` は 2D。`%list=1000` は、行の中の `#` を番号 1〜1000 に替えて並べた一覧（どの行も描く。1 歩では、
//! スライダーを使う行だけを描き直す。画面と同じく、ほかの行は定義として渡す）。`%only=200` は、その一覧の初めの 200 行だけを描く。
//! `%points=10000` は、行の `[…]` の中の `#` を番号に替えて、10000 個書き並べる
//!
//! 欄（ミリ秒。回数を増やしたら最小と中央値）: 初めの図・終わりまで・1 歩の後の初めの図・1 歩の終わりまで・1 回の頼みの最長・最大のメモリ（MB）・
//! 頼んだ回数・図と文のハッシュ・途中の知らせ・種類の文

use graph_core::{definitions, plot, MeshResult};
use std::io::Read;
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Mutex;
use std::time::{Duration, Instant};

const CASES: &str = include_str!("load_cases.txt");

struct Slider {
    name: String,
    value: f64,
    step: f64,
}

struct Case {
    sliders: Vec<Slider>,
    rows: Vec<String>,
    list: bool,
    only: usize,
    flat: bool,
}

fn case(line: &str) -> Case {
    let text = line.split_once('\t').map_or(line, |l| l.1);
    let mut c = Case { sliders: Vec::new(), rows: Vec::new(), list: false, only: usize::MAX, flat: false };
    let (mut count, mut copies) = (1, 0);
    let mut rows = Vec::new();
    for part in text.split(";;").map(str::trim) {
        if let Some(set) = part.strip_prefix('%') {
            match set.split_once('=') {
                None if set == "flat" => c.flat = true,
                Some(("list", n)) => (c.list, count) = (true, n.parse().expect("行の数")),
                Some(("points", n)) => copies = n.parse().expect("点の数"),
                Some(("only", n)) => c.only = n.parse().expect("描く行の数"),
                _ => panic!("{set}"),
            }
        } else if let Some((name, v)) = part.strip_prefix('$').and_then(|p| p.split_once('=')) {
            let (v, step) = v.split_once('+').unwrap_or((v, "0.001"));
            c.sliders.push(Slider { name: name.into(), value: v.parse().expect("スライダー"), step: step.parse().expect("1 歩") });
        } else {
            rows.push(part);
        }
    }
    if copies > 0 {
        c.rows = rows.iter().map(|r| match r.split_once('[') {
            Some((head, one)) if r.contains('#') => {
                let one = one.trim_end_matches(']');
                format!("{head}[{}]", (1..=copies).map(|k| one.replace('#', &k.to_string())).collect::<Vec<_>>().join(","))
            }
            _ => r.to_string(),
        }).collect();
        return c;
    }
    // 一覧: # のある行の束を、番号を替えて並べる。# の無い行は 1 度だけ、先頭に
    c.rows = rows.iter().filter(|r| !c.list || !r.contains('#')).map(|r| r.to_string()).collect();
    if c.list {
        let many: Vec<&&str> = rows.iter().filter(|r| r.contains('#')).collect();
        c.rows.extend((1..=count).flat_map(|k| many.iter().map(move |r| r.replace("##", &(k - 1).max(1).to_string()).replace('#', &k.to_string()))));
    }
    c
}

fn draw(c: &Case, at: usize, step: f64) -> MeshResult {
    let names: Vec<&str> = c.sliders.iter().map(|s| s.name.as_str()).collect();
    let values: Vec<f64> = c.sliders.iter().flat_map(|s| [s.value + step * s.step, 0.0]).collect();
    let tau = std::f64::consts::TAU;
    // 画面と同じく、描く行そのものも最後の定義として渡す（plot.worker.ts）
    // ほかの行の y=… は、名前を決めないので渡さない
    let defs: Vec<&str> = c.rows.iter().enumerate().filter(|(k, r)| *k != at && !r.starts_with("y=")).map(|(_, r)| r.as_str()).chain([c.rows[at].as_str()]).collect();
    definitions(&defs.join("\n"));
    plot(
        &c.rows[at], &[-10.0, 10.0, -10.0, 10.0, -10.0, 10.0], 100, 60, "t,u,v", &[0.0, tau, 0.0, tau, 0.0, tau], &names.join(","), &values, "", 3, &[0, 1, 2], &[0.0; 3],
        &[f64::NAN; 6], "", &[], 16, &[0.0; 10], &[0.0; 5], 0.0, 0, false, c.flat, 1, false, 0,
    )
    .ok()
    .expect("描けない")
}

/// 描けない行の理由（wasm でない所では、誤りの文を作る所でプロセスごと止まるので、親が別の子で聞く）
fn why(line: &str) -> String {
    let c = case(line);
    let params: graph_core::eval::Params = c.sliders.iter().map(|s| (s.name.clone(), s.value.into())).collect();
    let mut own = [c.rows[c.rows.len() - 1].clone()];
    let _defs = match graph_core::generic::install(&c.rows.join("\n"), &mut own, &params) {
        Ok(d) => d,
        Err(e) => return e,
    };
    let space = graph_core::equation::Space::basic(3, [0, 1, 2], vec![0.0; 3]);
    graph_core::views::look(&own[0], &params, &space, [-10.0, 10.0, -10.0, 10.0, -10.0, 10.0], c.flat, "").map_or_else(|e| e, |l| format!("（読めた: {}）", l.kind))
}

struct Drawn {
    first: f64,
    all: f64,
    longest: f64,
    calls: usize,
    mesh: MeshResult,
}

/// 途中で区切られたら、画面と同じく、同じ頼みを終わるまで出す
fn finish(c: &Case, at: usize, step: f64) -> Drawn {
    let start = Instant::now();
    let ms = |t: Instant| t.elapsed().as_secs_f64() * 1e3;
    let mut mesh = draw(c, at, step);
    let first = ms(start);
    // 終わらない例でも、初めの返事までの時間と中身は分かるように
    if !mesh.unfinished().is_empty() {
        eprintln!("初めの図 {first:.1} ms: {} {}", mesh.unfinished(), mesh.kind());
    }
    let (mut longest, mut calls) = (first, 1);
    while !mesh.unfinished().is_empty() {
        let t = Instant::now();
        mesh = draw(c, at, step);
        longest = f64::max(longest, ms(t));
        calls += 1;
    }
    Drawn { first, all: ms(start), longest, calls, mesh }
}

fn eat(h: &mut u64, bytes: &[u8]) {
    bytes.iter().for_each(|b| *h = (*h ^ *b as u64).wrapping_mul(0x0100_0000_01b3));
}

fn hash(h: &mut u64, m: &mut MeshResult) {
    let lists = [m.positions().to_vec(), m.take_outline(), m.take_outline_dashed(), m.take_holes(), m.take_extra(), m.take_marks(), m.take_scene_data()];
    lists.iter().flatten().for_each(|v| eat(h, &v.to_bits().to_le_bytes()));
    m.indices().iter().for_each(|i| eat(h, &i.to_le_bytes()));
    m.values().iter().for_each(|v| eat(h, &v.to_bits().to_le_bytes()));
    eat(h, m.kind().as_bytes());
}

/// 子のプロセス: 1 つの例を測って 1 行書く
fn measure(line: &str) -> String {
    let c = case(line);
    let drawn: Vec<usize> = if c.list { (0..c.rows.len().min(c.only)).collect() } else { vec![c.rows.len() - 1] };
    let mut h = 0xcbf2_9ce4_8422_2325u64;
    let (mut first, mut all, mut longest, mut calls, mut kind) = (f64::NAN, 0.0, 0.0f64, 0, String::new());
    let mut moving = Vec::new();
    for &k in &drawn {
        let mut d = finish(&c, k, 0.0);
        if first.is_nan() {
            first = d.first;
        }
        (all, longest, calls) = (all + d.all, longest.max(d.longest), calls + d.calls);
        if !c.sliders.is_empty() && (!c.list || c.sliders.iter().any(|s| d.mesh.used_params().split(',').any(|u| u == s.name))) {
            moving.push(k);
        }
        hash(&mut h, &mut d.mesh);
        kind = d.mesh.kind();
    }
    let (mut step_first, mut step_all) = (0.0, 0.0);
    for &k in &moving {
        let mut d = finish(&c, k, 1.0);
        (step_first, step_all, longest) = (step_first + d.first, step_all + d.all, longest.max(d.longest));
        hash(&mut h, &mut d.mesh);
    }
    let (step_first, step_all) = if moving.is_empty() { (f64::NAN, f64::NAN) } else { (step_first, step_all) };
    let status = std::fs::read_to_string("/proc/self/status").unwrap_or_default();
    let peak: f64 = status.lines().find_map(|l| l.strip_prefix("VmHWM:")).and_then(|l| l.trim().trim_end_matches(" kB").trim().parse().ok()).unwrap_or(f64::NAN);
    let kind: String = kind.replace(['\t', '\n'], " ").chars().take(70).collect();
    format!("{first:.1}\t{all:.1}\t{step_first:.1}\t{step_all:.1}\t{longest:.1}\t{:.1}\t{calls}\t{h:016x}\t{kind}", peak / 1024.0)
}

/// 子を起こして待つ（`limit` 秒で止める）
fn child(me: &str, line: &str, limit: f64) -> Result<Vec<String>, String> {
    let mut run = Command::new(me).args(["--row", line]).stdout(Stdio::piped()).stderr(Stdio::piped()).spawn().unwrap();
    let start = Instant::now();
    loop {
        if let Some(s) = run.try_wait().unwrap() {
            let (mut out, mut err) = (String::new(), String::new());
            run.stdout.take().unwrap().read_to_string(&mut out).ok();
            run.stderr.take().unwrap().read_to_string(&mut err).ok();
            return if s.success() { Ok(out.trim_end().split('\t').map(String::from).collect()) } else {
                // 描けない行は JsError を作る所で止まる。ほかの止まり方は、その文を出す
                let refused = err.contains("wasm-bindgen");
                let told = refused.then(|| Command::new(me).args(["--why", line]).output().ok()).flatten().map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string());
                Err(told.map_or_else(|| format!("止まった: {}", err.lines().take(2).collect::<Vec<_>>().join(" ")), |t| format!("断る: {t}")))
            };
        }
        if start.elapsed().as_secs_f64() > limit {
            let status = std::fs::read_to_string(format!("/proc/{}/status", run.id())).unwrap_or_default();
            let peak = status.lines().find_map(|l| l.strip_prefix("VmHWM:")).unwrap_or("").trim().to_string();
            run.kill().ok();
            run.wait().ok();
            let mut err = String::new();
            run.stderr.take().unwrap().read_to_string(&mut err).ok();
            let first = err.lines().find(|l| l.starts_with("初めの図")).unwrap_or("初めの図も出ない").to_string();
            return Err(format!("{limit} 秒で終わらない（{first}・メモリ {peak}）"));
        }
        std::thread::sleep(Duration::from_millis(5));
    }
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if let [_, flag, line] = args.as_slice() {
        if flag == "--row" {
            println!("{}", measure(line));
            return;
        }
        if flag == "--why" {
            println!("{}", why(line).replace('\n', " "));
            return;
        }
    }
    let (mut limit, mut only, mut times, mut jobs, mut file) = (60.0, String::new(), 1usize, 1usize, None);
    let mut rest = args[1..].iter();
    while let Some(a) = rest.next() {
        let mut value = || rest.next().expect("値").clone();
        match a.as_str() {
            "--limit" => limit = value().parse().unwrap(),
            "--only" => only = value(),
            "--times" => times = value().parse().unwrap(),
            "--jobs" => jobs = value().parse().unwrap(),
            _ => file = Some(a.clone()),
        }
    }
    let text = file.map_or(CASES.to_string(), |f| std::fs::read_to_string(f).unwrap());
    let lines: Vec<&str> = text.lines().filter(|l| !l.trim().is_empty() && !l.starts_with("//") && l.contains(&only)).collect();
    println!("名前\t初めの図\t終わり\t1 歩の初め\t1 歩の終わり\t最長\tMB\t回\tハッシュ\t種類");
    let (next, out) = (AtomicUsize::new(0), Mutex::new(vec![None; lines.len()]));
    std::thread::scope(|s| {
        for _ in 0..jobs {
            s.spawn(|| loop {
                let k = next.fetch_add(1, Ordering::Relaxed);
                let Some(line) = lines.get(k) else { break };
                let name = line.split('\t').next().unwrap();
                let runs: Result<Vec<_>, _> = (0..times).map(|_| child(&args[0], line, limit)).collect();
                let text = match runs {
                    Err(why) => format!("{name}\t{why}"),
                    Ok(r) => {
                        let cell = |i: usize| {
                            let mut v: Vec<f64> = r.iter().map(|r| r[i].parse().unwrap_or(f64::NAN)).collect();
                            v.sort_by(f64::total_cmp);
                            if times == 1 { format!("{:.1}", v[0]) } else { format!("{:.1}/{:.1}", v[0], v[v.len() / 2]) }
                        };
                        let cells: Vec<String> = (0..6).map(cell).collect();
                        let same = r.iter().all(|x| x[7] == r[0][7]);
                        format!("{name}\t{}\t{}\t{}{}\t{}", cells.join("\t"), r[0][6], r[0][7], if same { "" } else { "（回ごとに違う）" }, r[0][8])
                    }
                };
                // できた順に出す（順番どおりに）
                let mut o = out.lock().unwrap();
                o[k] = Some(text);
                eprintln!("{}", o[k].as_ref().unwrap());
            });
        }
    });
    for l in out.into_inner().unwrap().into_iter().flatten() {
        println!("{l}");
    }
}
