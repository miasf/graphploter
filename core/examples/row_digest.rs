//! 図が変わらないことの確かめ: 式の表（`web/scripts/sample-rows.mjs` が作る）を 1 行ずつ描き、種類の文・三角形・線・点の数と、
//! 座標まで全部のハッシュを 1 行ずつ書く。変更の前と後で流して `diff` する（同じ版で 2 回流して違う行は、時間で変わる行）。
//!
//! ```text
//! cargo run --profile fasttest --example row_digest -- rows.tsv 出力.tsv [並べる数]
//! ```
//!
//! 欄: 名前・種類の文（描けなければ「誤り: 文」）・頂点・三角形・実線・破線・○・そのほかの線・ハッシュ・途中で区切った知らせ・画素ごとに描く GLSL の長さ

use graph_core::equation::Space;
use graph_core::eval::Params;
use graph_core::{definitions, mesh, plot, MeshResult};
use num_complex::Complex64;
use std::io::Write;
use std::process::Command;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Mutex;

struct Row<'a> {
    name: &'a str,
    dims: u32,
    flat: bool,
    view: [f64; 6],
    params: &'a str,
    defs: &'a str,
    src: &'a str,
}

/// 画面と同じ入口で描く。誤りの行は None: wasm でない所では `JsError` を作る所でプロセスごと止まるので、文を先に [`read`] で確かめる
fn draw(src: &str, defs: &str, names: &str, values: &[f64], r: &Row) -> Option<MeshResult> {
    definitions(defs);
    let n = r.dims as usize;
    let tau = std::f64::consts::TAU;
    plot(
        src, &r.view, 100, 60, "t,u,v", &[0.0, tau, 0.0, tau, 0.0, tau], names, values, "", r.dims, &[0, 1, 2], &vec![0.0; n],
        &vec![f64::NAN; 2 * n], "", &[], 16, &[0.0; 10], &[0.0; 5], 0.0, 0, false, r.flat, 1, false, 0,
    )
    .ok()
}

/// 行の種類の文か、誤りの文
fn read(src: &str, defs: &str, r: &Row, names: &[String], values: &[f64]) -> Result<String, String> {
    let params: Params = names.iter().zip(values.chunks_exact(2)).map(|(n, v)| (n.clone(), Complex64::new(v[0], v[1]))).collect();
    let mut rows = [src.to_string()];
    let _defs = graph_core::generic::install(defs, &mut rows, &params)?;
    graph_core::views::look(&rows[0], &params, &Space::basic(r.dims as usize, [0, 1, 2], vec![0.0; r.dims as usize]), r.view, r.flat, "").map(|l| l.kind)
}

fn digest(r: &Row) -> String {
    mesh::set_fixed_timing(true);
    let (mut names, mut values): (Vec<String>, Vec<f64>) = (Vec::new(), Vec::new());
    for p in r.params.split('␞').filter(|p| !p.is_empty()) {
        if read(p, "", r, &names, &values).is_err() {
            continue;
        }
        let Some(m) = draw(p, "", &names.join(","), &values, r) else { continue };
        let (name, value) = (m.param_name(), m.param_value());
        if value.len() == 2 && !name.is_empty() && !names.contains(&name) {
            names.push(name);
            values.extend(value);
        }
    }
    let defs = r.defs.replace('␞', "\n");
    let clean = |s: &str| s.replace(['\t', '\n'], " ");
    match read(r.src, &defs, r, &names, &values) {
        Err(e) => return format!("{}\t誤り: {}", r.name, clean(&e)),
        // 描く途中の誤りは、このプロセスが止まる。そのときに残る文を先に出しておく
        Ok(k) => eprintln!("{}", clean(&k)),
    }
    let Some(mut m) = draw(r.src, &defs, &names.join(","), &values, r) else { return format!("{}\t誤り（描くとき）", r.name) };
    let mut h = 0xcbf2_9ce4_8422_2325u64;
    let mut eat = |x: u32| x.to_le_bytes().iter().for_each(|b| h = (h ^ *b as u64).wrapping_mul(0x0100_0000_01b3));
    let (pos, idx) = (m.positions(), m.indices());
    let lists = [m.take_outline(), m.take_outline_dashed(), m.take_holes(), m.take_extra(), m.take_marks(), m.take_scene_data()];
    pos.iter().chain(lists.iter().flatten()).for_each(|v| eat(v.to_bits()));
    idx.iter().for_each(|&i| eat(i));
    let count = |v: &[f32]| v.chunks(3).filter(|c| c[0].is_finite()).count();
    let extra: usize = lists[3..].iter().map(Vec::len).sum();
    format!(
        "{}\t{}\t{}\t{}\t{}\t{}\t{}\t{extra}\t{h:016x}\t{}\t{}",
        r.name,
        clean(&m.kind()),
        count(&pos),
        idx.len() / 3,
        count(&lists[0]),
        count(&lists[1]),
        count(&lists[2]),
        m.unfinished(),
        m.gpu2d_glsl().len()
    )
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    // 自分で起こす子: 1 行だけ描いて、結果を標準出力へ
    if let [_, flag, line] = args.as_slice() {
        if flag == "--row" {
            println!("{}", digest(&row(line)));
            return;
        }
    }
    let [me, table, out, jobs @ ..] = args.as_slice() else { panic!("使い方: row_digest <式の表.tsv> <出力.tsv> [並べる数]") };
    let jobs: usize = jobs.first().map_or(3, |j| j.parse().expect("並べる数"));
    let text = std::fs::read_to_string(table).unwrap();
    let lines: Vec<&str> = text.lines().collect();
    let (next, done) = (AtomicUsize::new(0), Mutex::new(vec![String::new(); lines.len()]));
    std::thread::scope(|s| {
        for _ in 0..jobs {
            s.spawn(|| loop {
                let k = next.fetch_add(1, Ordering::Relaxed);
                let Some(line) = lines.get(k) else { break };
                let t = std::time::Instant::now();
                // 1 行 1 プロセス: 前の行の状態が残らず、描く途中の誤りで止まってもほかの行は続く
                let run = Command::new(me).args(["--row", line]).output().unwrap();
                let name = row(line).name;
                let got = if run.status.success() {
                    String::from_utf8_lossy(&run.stdout).trim_end_matches('\n').to_string()
                } else {
                    format!("{name}\t誤り（描くとき）: {}", String::from_utf8_lossy(&run.stderr).lines().next().unwrap_or(""))
                };
                if t.elapsed().as_secs() >= 10 {
                    eprintln!("{} 秒: {name}", t.elapsed().as_secs());
                }
                done.lock().unwrap()[k] = got;
            });
        }
    });
    let mut f = std::fs::File::create(out).unwrap();
    for l in done.into_inner().unwrap() {
        writeln!(f, "{l}").unwrap();
    }
}

fn row(line: &str) -> Row<'_> {
    let [name, dims, flat, view, params, defs, src] = line.split('\t').collect::<Vec<_>>()[..] else { panic!("行の形が違う: {line}") };
    let view: Vec<f64> = view.split(',').map(|v| v.parse().unwrap()).collect();
    Row { name, dims: dims.parse().unwrap(), flat: flat == "1", view: view.try_into().unwrap(), params, defs, src }
}
