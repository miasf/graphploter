//! メッシュを作る所を直しても、出る数が 1 ビットも変わらないことの確かめ（`docs/perf/mesh-build.md`）。
//!
//! ```text
//! cargo run --profile fasttest --example mesh_bits -- 出力.tsv [並べる数]     … 自分の行（mesh_bits.txt と、式の計算向けの eval_bits.txt）を全部描く。変更の前と後で diff する
//! cargo run --profile fasttest --example mesh_bits -- --time '行' [回数]       … 1 行を何回か描いて、かかった時間の最小（ミリ秒）
//! ```
//!
//! 1 行 = `;;` で区切った設定と定義と式（最後が描く式）。`$a=0.5` はスライダー、`%dims=4`・`%flat`・`%slice=0,0,0,0.6`・
//! `%rot=0,0,0,0.3,…`（座標の組ごとの角度、ラジアン）・`%half=2.5`・`%t=-1,1`（媒介変数の範囲）・`%axes=0,2,4`・
//! `%over=w:-1,1`（重ねる座標と範囲。`inf` も書ける）・`%res=100,80`（陽関数・陰関数の分割数）・`%flags=…`。
//!
//! 欄: 式・文・頂点・三角形・線の点の数と、頂点／法線／番号／格子の座標と色／粗い版／線と印／文と数の、7 つのハッシュ。
//! 線のうち輪郭だけは、線分の順番を見ない（前から起動ごとに変わる。[`any_order`]）。
//! 時間は [`mesh::set_fixed_timing`] で止めるので、同じ版なら何回流しても同じになる

use graph_core::equation::rot_dims;
use graph_core::{definitions, mesh, plot, view_settings, MeshResult};
use std::io::Write;
use std::process::Command;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Mutex;

const ROWS: &str = concat!(include_str!("mesh_bits.txt"), include_str!("eval_bits.txt"));

fn numbers(s: &str) -> Vec<f64> {
    s.split(',').map(|v| v.trim().parse().unwrap_or_else(|_| panic!("数: {s}"))).collect()
}

/// 画面と同じ入口で描く。描けない行は、ここでプロセスごと止まる（wasm でない所では `JsError` を作れない）
fn draw(line: &str) -> MeshResult {
    let (mut dims, mut half, mut flags, mut flat, mut res) = (3usize, 3.0, 0u32, false, [100u32, 80]);
    let (mut slice, mut rot, mut axes, mut t) = (Vec::new(), Vec::new(), vec![0u32, 1, 2], [0.0, std::f64::consts::TAU]);
    let (mut rows, mut names, mut values) = (Vec::new(), Vec::new(), Vec::new());
    let (mut over, mut spans): (Vec<String>, Vec<f64>) = (Vec::new(), Vec::new());
    for part in line.split(";;") {
        if let Some(set) = part.strip_prefix('%') {
            let (key, v) = set.split_once('=').unwrap_or((set, ""));
            match key {
                "dims" => dims = v.parse().expect("次元"),
                "half" => half = v.parse().expect("半幅"),
                "flags" => flags = v.parse().expect("ビット"),
                "flat" => flat = true,
                "slice" => slice = numbers(v),
                "rot" => rot = numbers(v),
                "t" => t = [numbers(v)[0], numbers(v)[1]],
                "axes" => axes = numbers(v).iter().map(|a| *a as u32).collect(),
                "res" => res = [numbers(v)[0] as u32, numbers(v)[1] as u32],
                "over" => {
                    let (name, r) = v.split_once(':').expect("座標:範囲");
                    over.push(name.to_string());
                    spans.extend(numbers(r));
                }
                _ => panic!("{set}"),
            }
        } else if let Some((n, v)) = part.strip_prefix('$').and_then(|r| r.split_once('=')) {
            names.push(n.trim().to_string());
            values.extend([v.trim().parse::<f64>().expect("スライダー"), 0.0]);
        } else {
            rows.push(part);
        }
    }
    let m = rot_dims(dims);
    slice.resize(dims, 0.0);
    rot.resize(m * (m - 1) / 2, 0.0);
    let view = [-half, half, -half, half, -half, half];
    let ranges: Vec<f64> = (0..9).flat_map(|_| t).collect();
    mesh::set_fixed_timing(true);
    definitions(&rows.join("\n"));
    view_settings("");
    plot(
        rows.last().expect("式"), &view, res[0], res[1], "t,u,v,t1,t2,t3,t4,t5,t6", &ranges, &names.join(","), &values, "", dims as u32, &axes, &slice,
        &vec![f64::NAN; 2 * dims], &over.join(","), &spans, 16, &rot, &vec![0.0; m], 0.0, 0, false, flat, 1, false, flags,
    )
    .ok()
    .expect("描けない")
}

/// 数の列の並びのハッシュ（長さと、どの数のビットも入る）
#[derive(Clone, Copy)]
struct Hash(u64);

impl Hash {
    fn new() -> Hash {
        Hash(0xcbf2_9ce4_8422_2325)
    }
    fn eat(&mut self, bytes: &[u8]) {
        bytes.iter().for_each(|b| self.0 = (self.0 ^ u64::from(*b)).wrapping_mul(0x0100_0000_01b3));
    }
    fn floats(mut self, lists: &[Vec<f32>]) -> Hash {
        for l in lists {
            self.eat(&(l.len() as u64).to_le_bytes());
            l.iter().for_each(|v| self.eat(&v.to_bits().to_le_bytes()));
        }
        self
    }
    fn doubles(mut self, lists: &[Vec<f64>]) -> Hash {
        for l in lists {
            self.eat(&(l.len() as u64).to_le_bytes());
            l.iter().for_each(|v| self.eat(&v.to_bits().to_le_bytes()));
        }
        self
    }
    fn whole(mut self, lists: &[Vec<u32>]) -> Hash {
        for l in lists {
            self.eat(&(l.len() as u64).to_le_bytes());
            l.iter().for_each(|v| self.eat(&v.to_le_bytes()));
        }
        self
    }
    fn words(mut self, list: &[String]) -> Hash {
        for w in list {
            self.eat(w.as_bytes());
            self.eat(&[0]);
        }
        self
    }
}

/// 箱の面の上の縁（`mesh::box_edge_lines`）は、起動ごとに種の変わるハッシュの表の順に出てくる。NaN で区切った線分を並べ直して、
/// 順番だけの違いを消す
fn any_order(line: &[f32]) -> Vec<f32> {
    let bits: Vec<[u32; 3]> = line.chunks_exact(3).map(|p| [p[0], p[1], p[2]].map(f32::to_bits)).collect();
    let mut pieces: Vec<&[[u32; 3]]> = bits.split(|p| f32::from_bits(p[0]).is_nan()).collect();
    pieces.sort_unstable();
    pieces.iter().flat_map(|p| p.iter().flatten().map(|b| f32::from_bits(*b)).chain([f32::NAN])).collect()
}

fn digest(line: &str) -> String {
    let mut m = draw(line);
    let (pos, idx) = (m.positions(), m.indices());
    let counts = (pos.len() / 3, idx.len() / 3);
    let words = [
        m.kind(), m.undefined_note(), m.unfinished(), m.near_text(), m.params(), m.used_params(), m.label_texts(), m.gpu2d_glsl(), m.gpu3d_glsl(), m.gpu_reason(), m.limit_variable(),
    ];
    let nums = [m.value_range(), m.near(), m.transform(), m.values(), m.origin(), m.topology(), m.volume_box(), m.gpu2d_values(), m.gpu3d_values(), m.labels()];
    let mut text = Hash::new().words(&words).doubles(&nums);
    text.eat(&[u8::from(m.curve()), u8::from(m.solid()), u8::from(m.has_lod_mesh())]);
    let normals = Hash::new().floats(&[m.normals()]);
    let colors = Hash::new().floats(&[m.grid_coords(), m.source_values(), m.take_complex_values()]);
    let coarse = Hash::new()
        .whole(&[m.lod_indices(), m.take_lod_mesh_indices()])
        .floats(&[m.take_lod_positions(), m.take_lod_normals(), m.take_lod_complex_values()]);
    let lines = [
        any_order(&m.take_outline()), m.take_outline_dashed(), m.take_extra(), m.take_holes(), m.take_marks(), m.take_scene_data(), m.take_volume(), m.take_volume_edge(), m.take_slice_volume(), m.take_outline_values(),
    ];
    let points: usize = lines.iter().map(|l| l.len() / 3).sum();
    let hashes = [Hash::new().floats(&[pos]), normals, Hash::new().whole(&[idx]), colors, coarse, Hash::new().floats(&lines), text];
    let hashes: Vec<String> = hashes.iter().map(|h| format!("{:016x}", h.0)).collect();
    format!("{line}\t{}\t{}\t{}\t{points}\t{}", words[0].replace(['\t', '\n'], " "), counts.0, counts.1, hashes.join("\t"))
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    match args[1..] {
        ["--row", line] => println!("{}", digest(line)),
        ["--time", line, ref more @ ..] => {
            let turns: usize = more.first().map_or(5, |n| n.parse().expect("回数"));
            let all: Vec<(f64, usize)> = (0..turns)
                .map(|_| {
                    let t = std::time::Instant::now();
                    let m = draw(line);
                    (t.elapsed().as_secs_f64() * 1e3, m.indices().len() / 3)
                })
                .collect();
            println!("初回 {:.1} ms・最小 {:.1} ms・三角形 {}\t{line}", all[0].0, all.iter().map(|a| a.0).fold(f64::INFINITY, f64::min), all[0].1);
        }
        [out, ref jobs @ ..] => table(args[0], out, jobs.first().map_or(3, |j| j.parse().expect("並べる数"))),
        [] => panic!("使い方: mesh_bits <出力.tsv> [並べる数]"),
    }
}

/// 1 行 1 プロセスで全部描く（前の行の状態が残らず、描けない行で止まってもほかの行は続く）
fn table(me: &str, out: &str, jobs: usize) {
    let lines: Vec<&str> = ROWS.lines().map(str::trim).filter(|l| !l.is_empty() && !l.starts_with('#')).collect();
    let (next, done) = (AtomicUsize::new(0), Mutex::new(vec![(String::new(), 0.0); lines.len()]));
    std::thread::scope(|s| {
        for _ in 0..jobs {
            s.spawn(|| loop {
                let k = next.fetch_add(1, Ordering::Relaxed);
                let Some(line) = lines.get(k) else { break };
                let t = std::time::Instant::now();
                let run = Command::new(me).args(["--row", line]).output().expect("子を起こせない");
                let got = if run.status.success() { String::from_utf8_lossy(&run.stdout).trim_end().to_string() } else { format!("{line}\t描けない") };
                done.lock().unwrap()[k] = (got, t.elapsed().as_secs_f64());
            });
        }
    });
    let done = done.into_inner().unwrap();
    let mut f = std::fs::File::create(out).expect("書けない");
    done.iter().for_each(|(l, _)| writeln!(f, "{l}").expect("書けない"));
    let mut slow: Vec<(f64, &str)> = done.iter().zip(&lines).map(|(d, l)| (d.1, *l)).collect();
    slow.sort_by(|a, b| b.0.total_cmp(&a.0));
    let bad = done.iter().filter(|d| d.0.ends_with("\t描けない")).count();
    println!("{} 行（描けない {bad}）・合計 {:.1} 秒。重い順:", lines.len(), slow.iter().map(|s| s.0).sum::<f64>());
    slow.iter().take(12).for_each(|(t, l)| println!("  {t:.2} 秒  {l}"));
}
