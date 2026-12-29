//! 1 コマ（スライダーを動かしたときの描き直し）の時間を、組み立て直しと値の計算に分けて測る（`docs/perf/eval.md`）。
//!
//! ```text
//! cargo run --profile fasttest --example eval_cost -- rows.tsv [回数]      … 式の表（`web/scripts/sample-rows.mjs`）を 1 行ずつ（子のプロセスで）測る
//! cargo run --profile fasttest --example eval_cost -- --row '表の 1 行' 回数  … 1 行だけ
//! cargo run --profile fasttest --example eval_cost -- --build '表の 1 行' 回数 … 組み立て直しだけを回す（callgrind 用）
//! ```
//!
//! 欄（ミリ秒。どれも最小と中央値）: 定義を入れる（`generic::install`）・行を読む（構文 → 展開 → 簡約 → 命令の列。`views::look`）・
//! 描く全体（`plot`。前の 2 つを含む）・そのうち式の値の計算（`timing::record_eval`）・計算した点の数・名前。
//! スライダーは回ごとに少しずつ動かす（同じ入力の答えを覚えている所で、2 回目からが速く見えないように）

use graph_core::equation::Space;
use graph_core::eval::Params;
use graph_core::{definitions, mesh, plot};
use num_complex::Complex64;
use std::process::Command;
use std::time::Instant;

struct Row<'a> {
    name: &'a str,
    dims: usize,
    flat: bool,
    view: [f64; 6],
    params: Vec<(String, Complex64)>,
    defs: String,
    src: &'a str,
}

fn row(line: &str) -> Row<'_> {
    let [name, dims, flat, view, params, defs, src] = line.split('\t').collect::<Vec<_>>()[..] else { panic!("行の形が違う: {line}") };
    let view: Vec<f64> = view.split(',').map(|v| v.parse().unwrap()).collect();
    let mut known = Params::new();
    let mut list = Vec::new();
    for p in params.split('␞') {
        let Some((n, v)) = p.split_once('=') else { continue };
        let Ok(v) = graph_core::equation::eval_constant_complex(v, &known) else { continue };
        let n = n.trim().replace(['_', '{', '}', ' '], "");
        known.insert(n.clone(), v);
        list.push((n, v));
    }
    Row { name, dims: dims.parse().unwrap(), flat: flat == "1", view: view.try_into().unwrap(), params: list, defs: defs.replace('␞', "\n"), src }
}

/// k コマ目のスライダーの値（整数のものは動かさない）
fn moved(r: &Row, k: usize) -> Params {
    r.params.iter().map(|(n, v)| (n.clone(), if v.re.fract() == 0.0 { *v } else { *v + 1e-6 * k as f64 })).collect()
}

/// 組み立て直し。定義を入れる時間と、行を読む時間（ミリ秒）
fn build(r: &Row, params: &Params) -> Result<(f64, f64), String> {
    let t = Instant::now();
    let mut rows = [r.src.to_string()];
    let _defs = graph_core::generic::install(&r.defs, &mut rows, params)?;
    let installed = t.elapsed().as_secs_f64() * 1e3;
    let t = Instant::now();
    graph_core::views::look(&rows[0], params, &Space::basic(r.dims, [0, 1, 2], vec![0.0; r.dims]), r.view, r.flat, "")?;
    Ok((installed, t.elapsed().as_secs_f64() * 1e3))
}

/// 描く。全体の時間・値の計算の時間・点の数
fn draw(r: &Row, params: &Params) -> (f64, f64, f64) {
    let names: Vec<&str> = params.keys().map(String::as_str).collect();
    let values: Vec<f64> = params.values().flat_map(|c| [c.re, c.im]).collect();
    let (n, tau) = (r.dims, std::f64::consts::TAU);
    let turns = graph_core::equation::rot_dims(n);
    let t = Instant::now();
    definitions(&r.defs);
    let m = plot(
        r.src, &r.view, 100, 60, "t,u,v", &[0.0, tau, 0.0, tau, 0.0, tau], &names.join(","), &values, "", n as u32, &[0, 1, 2], &vec![0.0; n],
        &vec![f64::NAN; 2 * n], "", &[], 16, &vec![0.0; turns * (turns - 1) / 2], &vec![0.0; turns], 0.0, 0, false, r.flat, 1, false, 1,
    )
    .ok()
    .expect("描けない");
    let all = t.elapsed().as_secs_f64() * 1e3;
    let s = m.stats();
    (all, s[0], s[3])
}

fn two(mut v: Vec<f64>) -> String {
    v.sort_by(f64::total_cmp);
    format!("{:.3}\t{:.3}", v[0], v[v.len() / 2])
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    mesh::set_fixed_timing(true);
    match args[1..] {
        ["--build", line, turns] => {
            let r = row(line);
            for k in 0..turns.parse().unwrap() {
                build(&r, &moved(&r, k)).expect("読めない");
            }
        }
        ["--row", line, turns] => {
            let r = row(line);
            let (mut a, mut b, mut c, mut d, mut points) = (Vec::new(), Vec::new(), Vec::new(), Vec::new(), 0.0);
            for k in 0..turns.parse().unwrap() {
                let params = moved(&r, k);
                let (x, y) = build(&r, &params).expect("読めない");
                let (all, eval, n) = draw(&r, &params);
                a.push(x);
                b.push(y);
                c.push(all);
                d.push(eval);
                points = n;
            }
            println!("{}\t{}\t{}\t{}\t{points}\t{}", two(a), two(b), two(c), two(d), r.name);
        }
        [table, ref more @ ..] => {
            println!("定義\t(中央)\t読む\t(中央)\t全体\t(中央)\t値\t(中央)\t点\t名前");
            for line in std::fs::read_to_string(table).unwrap().lines() {
                let run = Command::new(args[0]).args(["--row", line, more.first().unwrap_or(&"7")]).output().unwrap();
                match run.status.success() {
                    true => print!("{}", String::from_utf8_lossy(&run.stdout)),
                    false => println!("描けない\t{}", line.split('\t').next().unwrap()),
                }
            }
        }
        [] => panic!("使い方: eval_cost <式の表.tsv> [回数]"),
    }
}
