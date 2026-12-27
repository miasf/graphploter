//! 4 次元以上の行を画面と同じ入口（`plot`）で描いて、種類の文・数・箱の端を並べる（多次元の書き方の洗い出しの道具。開発用）。
//!
//!     cargo run --profile fasttest --example nd_probe -- 文のファイル
//!
//! 1 行に 1 つ、エンジンの文。ほかの行の定義は `;;` で区切って前に置く。`$a=0.5` はスライダーの値。
//! `%dims=4`・`%slice=0,0,0,0.6`・`%rot=xw:20,yz:5`（度）・`%half=2.5`・`%flags=65536`（ビット 15 は外側の境界、16 は断面）・
//! `%t=-1,1`（媒介変数 t, u, v, t1…t6 の範囲）・`%set=鍵=値`（⚙）・`%flat`（2D の投影）・`%range=3:-1,1`（座標 3 = w を −1〜1 の範囲で重ねる）

use graph_core::equation::{coord_index, rot_dims, Space};
use graph_core::eval::Params;
use graph_core::{definitions, mesh, plot, view_settings};
use num_complex::Complex64;

fn main() {
    let path = std::env::args().nth(1).expect("文のファイルを渡してください");
    std::panic::set_hook(Box::new(|_| {}));
    mesh::set_fixed_timing(true);
    for line in std::fs::read_to_string(&path).expect("文のファイルが読めません").lines().map(str::trim).filter(|l| !l.is_empty() && !l.starts_with('#')) {
        println!("■ {line}");
        one(line);
    }
}

fn one(line: &str) {
    let (mut dims, mut half, mut flags, mut flat) = (4usize, 3.0f64, 0u32, false);
    let (mut slice, mut rot, mut t) = (Vec::new(), Vec::new(), [0.0, std::f64::consts::TAU]);
    let mut stacked: Vec<(usize, f64, f64)> = Vec::new();
    let (mut rows, mut settings, mut names, mut values) = (Vec::new(), Vec::new(), Vec::new(), Vec::new());
    let numbers = |s: &str| s.split(',').map(|v| v.parse::<f64>().expect("数")).collect::<Vec<_>>();
    for r in line.split(";;") {
        if let Some(set) = r.strip_prefix('%') {
            match set.split_once('=').unwrap_or((set, "")) {
                ("dims", v) => dims = v.parse().expect("次元"),
                ("half", v) => half = v.parse().expect("半幅"),
                ("flags", v) => flags = v.parse().expect("ビット"),
                ("slice", v) => slice = numbers(v),
                ("t", v) => t = [numbers(v)[0], numbers(v)[1]],
                ("range", v) => {
                    let (k, r) = v.split_once(':').expect("座標:範囲");
                    stacked.push((k.parse().expect("座標の番号"), numbers(r)[0], numbers(r)[1]));
                }
                ("flat", _) => flat = true,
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
    let many = dims > graph_core::many_axes::DENSE;
    let mut angles = if many { Vec::new() } else { vec![0.0; m * (m - 1) / 2] };
    for (pair, deg) in &rot {
        let mut c = pair.char_indices().map(|(i, _)| i).skip(1);
        let cut = c.next().expect("座標の組");
        let (i, j) = (coord_index(&pair[..cut]).expect("座標"), coord_index(&pair[cut..]).expect("座標"));
        if many {
            angles.extend([i as f64, j as f64, deg.to_radians()]);
            continue;
        }
        angles[(0..i).map(|k| m - 1 - k).sum::<usize>() + j - i - 1] = deg.to_radians();
    }
    let params: Params = names.iter().zip(values.chunks_exact(2)).map(|(n, v)| (n.clone(), Complex64::new(v[0], v[1]))).collect();
    let view = [-half, half, -half, half, -half, half];
    let src = rows.pop().expect("行");
    let defs = rows.iter().chain([&src]).cloned().collect::<Vec<_>>().join("\n");
    let mut own = [src.clone()];
    let text = settings.join("\n");
    let start = std::time::Instant::now();
    {
        let kept = match graph_core::generic::install(&defs, &mut own, &params) {
            Ok(k) => k,
            Err(e) => return println!("  読めない: {e}"),
        };
        let mut space = Space::basic(dims, [0, 1, 2], slice.clone());
        space.rotation = angles.clone();
        match std::panic::catch_unwind(|| graph_core::views::look(&own[0], &params, &space, view, flat, &text).map(|l| l.kind)) {
            Ok(Ok(_)) => {}
            Ok(Err(e)) => return println!("  誤り: {e}"),
            Err(_) => return println!("  落ちた（読むとき）"),
        }
        drop(kept);
    }
    let mut spread = vec![f64::NAN; 2 * dims];
    for (k, a, b) in stacked {
        (spread[2 * k], spread[2 * k + 1]) = (a, b);
    }
    let ranges: Vec<f64> = (0..9).flat_map(|_| t).collect();
    let out = std::panic::catch_unwind(|| {
        definitions(&defs);
        view_settings(&text);
        plot(
            &src, &view, 100, 60, "t,u,v,t1,t2,t3,t4,t5,t6", &ranges, &names.join(","), &values, "", dims as u32, &[0, 1, 2], &slice, &spread, "", &[], 16,
            &angles, &vec![0.0; m], 0.0, 0, false, flat, 1, false, flags,
        )
    });
    let Ok(Ok(mut m)) = out else { return println!("  描けない") };
    println!("  図の文: {}", m.kind());
    let (pos, idx) = (m.positions(), m.indices());
    let lists = [m.take_outline(), m.take_extra(), m.take_marks()];
    let mut far = [[f64::INFINITY, f64::NEG_INFINITY]; 3];
    let mut eat = |v: &[f32]| {
        for p in v.chunks_exact(3).filter(|p| p.iter().all(|c| c.is_finite())) {
            for (a, c) in far.iter_mut().zip(p) {
                *a = [a[0].min(f64::from(*c)), a[1].max(f64::from(*c))];
            }
        }
    };
    if idx.is_empty() {
        eat(&pos);
    }
    idx.iter().for_each(|&i| eat(&pos[3 * i as usize..3 * i as usize + 3]));
    eat(&lists[0]);
    eat(&lists[1]);
    let scene = m.take_scene_data();
    eat(&scene);
    let mut volume = 0.0;
    for f in idx.chunks_exact(3) {
        let p = |i: usize| [0, 1, 2].map(|k| f64::from(pos[3 * f[i] as usize + k]));
        let (a, b, c) = (p(0), p(1), p(2));
        let v = a[0] * (b[1] * c[2] - b[2] * c[1]) - a[1] * (b[0] * c[2] - b[2] * c[0]) + a[2] * (b[0] * c[1] - b[1] * c[0]);
        if v.is_finite() {
            volume += v / 6.0;
        }
    }
    println!(
        "  頂点 {} 三角形 {} 線 {} 添え {} 印 {} 場面 {} | x [{:.4}, {:.4}] y [{:.4}, {:.4}] z [{:.4}, {:.4}] 体積 {volume:.4} [{} ms]",
        pos.len() / 3,
        idx.len() / 3,
        lists[0].len() / 3,
        lists[1].len(),
        lists[2].len(),
        scene.len(),
        far[0][0], far[0][1], far[1][0], far[1][1], far[2][0], far[2][1],
        start.elapsed().as_millis()
    );
}
