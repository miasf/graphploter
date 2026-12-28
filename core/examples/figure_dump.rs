//! 行を画面と同じ入口（`plot`）で描いて、頂点・三角形・線・印をそのまま書き出す（図が式と合っているかを、別の道具で確かめるため。
//! 相手は `core/scripts/figure_check.py`）。
//!
//!     cargo run --profile fasttest --example figure_dump < 文 > 図
//!
//! 1 行に 1 つ、エンジンの文。ほかの行の定義は `;;` で区切って前に置く。`$a=0.5` はスライダーの値。
//! `%dims=4`・`%slice=0,0,0,0.6`・`%rot=xw:20,yz:5`（度）・`%half=2.5`・`%box=x0,x1,y0,y1,z0,z1`・`%flags=65536`・`%flat`（2D）・
//! `%t=-1,1`（媒介変数 t, u, v, t1…t6 の全部の範囲）・`%span=u:0,2`（1 つだけの範囲）・`%set=鍵=値`（⚙）・`%range=3:-1,1`（座標 3 = w を −1〜1 の範囲で重ねる）・`%res=80`（陰関数の細かさ）・
//! `%coord=(x cos(y), x sin(y), z)|r,theta,z`（座標系の式と名前。`%box` は座標の値の範囲で、書き出すのは移した先）
//!
//! 出すもの: 1 行ごとに、見出しの行（タブ区切り: `ok`／`誤り`／`落ちた`、種類の文か誤りの文、数の並びの長さ 10 個、時間 ms）と、
//! その長さの分の 32 ビットの並び（頂点・三角形の番号（u32）・実線・破線・○・●・添え・機能の絵の線・機能の絵の塗り・値）

use graph_core::equation::{coord_index, rot_dims, Plot, Space};
use graph_core::eval::Params;
use graph_core::scene::{Role, Scene};
use graph_core::{coord_system, definitions, mesh, plot, view_settings};
use num_complex::Complex64;
use std::io::{BufRead, Write};

fn main() {
    std::panic::set_hook(Box::new(|_| {}));
    mesh::set_fixed_timing(true);
    for line in std::io::stdin().lock().lines().map(|l| l.expect("文")).filter(|l| !l.is_empty()) {
        let start = std::time::Instant::now();
        let (state, kind, data) = match std::panic::catch_unwind(|| one(&line)) {
            Ok(Ok((kind, data))) => ("ok", kind, data),
            Ok(Err(e)) => ("誤り", e, Vec::new()),
            Err(_) => ("落ちた", String::new(), Vec::new()),
        };
        let sizes: Vec<String> = data.iter().map(|d| d.len().to_string()).collect();
        let mut out = std::io::stdout().lock();
        writeln!(out, "{state}\t{}\t{}\t{}", kind.replace(['\t', '\n'], " "), sizes.join(","), start.elapsed().as_millis()).expect("書き出し");
        for d in &data {
            out.write_all(&d.iter().flat_map(|x| x.to_le_bytes()).collect::<Vec<u8>>()).expect("書き出し");
        }
        out.flush().expect("書き出し");
    }
}

/// 機能の絵の、実線の線（点は同じ点 2 つ）・塗り・○・●
fn scene_layers(s: &Scene, out: &mut [Vec<u32>]) {
    let push = |to: &mut Vec<u32>, v: &[f64]| to.extend(v.iter().map(|&c| (c as f32).to_bits()));
    for l in &s.lines {
        push(&mut out[7], &l.points);
        push(&mut out[7], &[f64::NAN; 3]);
    }
    for p in &s.points {
        for c in p.points.chunks_exact(3) {
            match p.role {
                Role::Open => push(&mut out[4], c),
                Role::Closed => push(&mut out[5], c),
                _ => {
                    push(&mut out[7], c);
                    push(&mut out[7], c);
                    push(&mut out[7], &[f64::NAN; 3]);
                }
            }
        }
    }
    s.fills.iter().for_each(|f| push(&mut out[8], &f.points));
}

fn one(line: &str) -> Result<(String, Vec<Vec<u32>>), String> {
    let (mut dims, mut view, mut flags, mut flat, mut res) = (3usize, [-5.0, 5.0, -5.0, 5.0, -5.0, 5.0], 0u32, false, 80u32);
    let mut coord = ("", "");
    let mut spans: Vec<(String, f64, f64)> = Vec::new();
    let (mut slice, mut rot, mut t) = (Vec::new(), Vec::new(), [0.0, std::f64::consts::TAU]);
    let mut stacked: Vec<(usize, f64, f64)> = Vec::new();
    let (mut rows, mut settings, mut names, mut values) = (Vec::new(), Vec::new(), Vec::new(), Vec::new());
    let numbers = |s: &str| s.split(',').map(|v| v.parse::<f64>().expect("数")).collect::<Vec<_>>();
    for r in line.split(";;") {
        if let Some(set) = r.strip_prefix('%') {
            match set.split_once('=').unwrap_or((set, "")) {
                ("dims", v) => dims = v.parse().expect("次元"),
                ("half", v) => {
                    let h: f64 = v.parse().expect("半幅");
                    view = [-h, h, -h, h, -h, h];
                }
                ("box", v) => view = numbers(v).try_into().expect("6 個"),
                ("flags", v) => flags = v.parse().expect("ビット"),
                ("res", v) => res = v.parse().expect("細かさ"),
                ("slice", v) => slice = numbers(v),
                ("t", v) => t = [numbers(v)[0], numbers(v)[1]],
                ("span", v) => {
                    let (n, r) = v.split_once(':').expect("名前:範囲");
                    spans.push((n.to_string(), numbers(r)[0], numbers(r)[1]));
                }
                ("range", v) => {
                    let (k, r) = v.split_once(':').expect("座標:範囲");
                    stacked.push((k.parse().expect("座標の番号"), numbers(r)[0], numbers(r)[1]));
                }
                ("flat", _) => flat = true,
                ("coord", v) => coord = v.split_once('|').expect("式|名前"),
                ("set", v) => settings.push(v.to_string()),
                ("rot", v) => rot = v.split(',').map(|p| p.split_once(':').map(|(a, d)| (a.to_string(), d.parse::<f64>().expect("角度"))).expect("組:角度")).collect(),
                _ => panic!("{set}"),
            }
        } else if let Some((n, v)) = r.strip_prefix('$').and_then(|r| r.split_once('=')) {
            names.push(n.trim().to_string());
            values.extend([v.trim().parse::<f64>().expect("スライダー"), 0.0]);
        } else {
            rows.push(r.to_string());
        }
    }
    slice.resize(dims, 0.0);
    let m = rot_dims(dims);
    let mut angles = vec![0.0; m * (m - 1) / 2];
    for (pair, deg) in &rot {
        let mut c = pair.chars().map(|c| coord_index(&c.to_string()).expect("座標"));
        let (i, j) = (c.next().expect("座標"), c.next().expect("座標"));
        angles[(0..i).map(|k| m - 1 - k).sum::<usize>() + j - i - 1] = f64::to_radians(*deg);
    }
    let params: Params = names.iter().zip(values.chunks_exact(2)).map(|(n, v): (&String, &[f64])| (n.clone(), Complex64::new(v[0], v[1]))).collect();
    let src = rows.pop().expect("行");
    let defs = rows.join("\n");
    let text = settings.join("\n");
    let mut out = vec![Vec::new(); 10];
    // 誤りの行は、描く入口だと文が読めずに止まるので、先に読む
    let kind = {
        graph_core::equation::set_flat_view(flat);
        let mut own = [src.clone()];
        let _kept = graph_core::generic::install(&defs, &mut own, &params)?;
        let mut space = Space::basic(dims, [0, 1, 2], slice.clone());
        space.rotation = angles.clone();
        space.coord_names = coord.1.split(',').map(String::from).collect::<Vec<_>>().try_into().ok();
        let look = graph_core::views::look(&own[0], &params, &space, view, flat, &text)?;
        if let Plot::Scene(s) = &look.plot {
            scene_layers(s, &mut out);
        }
        look.over.iter().for_each(|s| scene_layers(s, &mut out));
        look.kind
    };
    let mut spread = vec![f64::NAN; 2 * dims];
    for (k, a, b) in stacked {
        (spread[2 * k], spread[2 * k + 1]) = (a, b);
    }
    const LETTERS: &str = "t,u,v,t1,t2,t3,t4,t5,t6";
    let ranges: Vec<f64> = LETTERS.split(',').flat_map(|n| spans.iter().find(|s| s.0 == n).map_or(t, |s| [s.1, s.2])).collect();
    definitions(&defs);
    view_settings(&text);
    coord_system(coord.0, coord.1);
    let mut drawn = plot(
        &src, &view, 150, res, LETTERS, &ranges, &names.join(","), &values, "", dims as u32, &[0, 1, 2], &slice, &spread, "", &[], 16, &angles,
        &vec![0.0; m], 0.0, 0, false, flat, 1, false, flags,
    )
    .map_err(|_| "描けない".to_string())?;
    let bits = |v: Vec<f32>| v.into_iter().map(f32::to_bits).collect::<Vec<u32>>();
    let moved = |v: Vec<f32>, to: Vec<f32>| bits(if to.is_empty() { v } else { to });
    out[0] = moved(drawn.positions(), drawn.take_target());
    out[1] = drawn.indices();
    out[2] = moved(drawn.take_outline(), drawn.take_outline_target());
    out[3] = moved(drawn.take_outline_dashed(), drawn.take_outline_dashed_target());
    out[4].extend(moved(drawn.take_holes(), drawn.take_holes_target()));
    out[5].extend(moved(drawn.take_marks(), drawn.take_marks_target()));
    out[6] = moved(drawn.take_extra(), drawn.take_extra_target());
    out[9] = drawn.values().iter().map(|&v| (v as f32).to_bits()).collect();
    let shown = drawn.kind();
    Ok((if shown == kind { kind } else { format!("{kind} ／ {shown}") }, out))
}
