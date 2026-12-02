//! 画素ごとの流れの絵（吸引域・FTLE・LIC）の時間を測る（文書 4 の B8 の 1）。
//!
//! `cargo run --release --example flow_speed`。3 回のうち最短を出す。

use graph_core::basin::{self, BasinOptions};
use graph_core::equation::compile_vars;
use graph_core::eval::{Params, Program};
use graph_core::flowmap::FlowSystem;
use graph_core::{ftle, lic};
use std::time::Instant;

fn system(srcs: &[&str]) -> Vec<Program> {
    srcs.iter().map(|s| compile_vars(s, &["x", "y", "t"], &Params::new()).unwrap()).collect()
}

fn best<T>(f: impl Fn() -> T) -> (f64, T) {
    let mut best = f64::INFINITY;
    let mut out = None;
    for _ in 0..3 {
        let t = Instant::now();
        let r = f();
        best = best.min(t.elapsed().as_secs_f64());
        out = Some(r);
    }
    (best, out.unwrap())
}

fn main() {
    let only = std::env::args().nth(1).unwrap_or_default();
    let cases: [(&str, [&str; 2], [f64; 4], usize, usize, f64); 5] = [
        ("ダフィング 512×307 T=30", ["y", "x - x^3 - 0.3 y"], [-10.0, 10.0, -6.0, 6.0], 512, 307, 30.0),
        ("振り子 400×240 T=30", ["y", "-sin(x) - 0.5 y"], [-10.0, 10.0, -6.0, 6.0], 400, 240, 30.0),
        ("二重井戸 c=0.3 400×400 T=30", ["y", "x - x^3 - 0.3 y"], [-3.0, 3.0, -3.0, 3.0], 400, 400, 30.0),
        ("二重井戸 c=0.3 200×200 T=30（操作中）", ["y", "x - x^3 - 0.3 y"], [-3.0, 3.0, -3.0, 3.0], 200, 200, 30.0),
        ("二重井戸 c=0.3 100×100 T=30（操作中・小）", ["y", "x - x^3 - 0.3 y"], [-3.0, 3.0, -3.0, 3.0], 100, 100, 30.0),
    ];
    for (name, srcs, rect, w, h, time) in cases {
        if !name.contains(&only) {
            continue;
        }
        let rhs = system(&srcs);
        let sys = FlowSystem { rhs: &rhs, dims: 2 };
        let reach = rect.iter().fold(0.0f64, |m, v| m.max(v.abs()));
        let opt = BasinOptions { t0: 0.0, time, limit: 8.0 * reach, swap: false, targets: None };
        let (t, b) = best(|| basin::basin(&sys, rect, w, h, &opt));
        println!("吸引域 {name}: {:.3} 秒（行き先 {}・無限へ {}・打ち切り {}）", t, b.dests.len(), b.escaped, b.truncated);
        for (levels, settle) in [(vec![2, 1], false), (vec![2, 1], true), (vec![4, 2, 1], true)] {
            let (tp, plan) = best(|| basin::basin_plan_with(&sys, rect, w, h, &opt, levels.clone(), settle));
            let (tr, ends) = best(|| basin::basin_rows(&sys, &plan, 0..h));
            let (tf, _) = best(|| basin::basin_finish(&plan, &ends));
            let flowed = ends.iter().filter(|e| **e != basin::PixelEnd::Copied).count();
            let res = basin::basin_finish(&plan, &ends);
            let agree = if std::env::var("AGREE").is_ok() {
                let class: Box<dyn Fn([f64; 2]) -> i64> = if name.starts_with("振り子") { Box::new(|p: [f64; 2]| (p[0] / std::f64::consts::TAU).round() as i64) } else { Box::new(|p: [f64; 2]| if p[0] > 0.0 { 1 } else { -1 }) };
                agreement(&sys, rect, w, h, time, &res, &*class)
            } else { f64::NAN };
            println!("    間隔 {levels:?}・早く止める {settle}: 計画 {tp:.3}・行 {tr:.3}・仕上げ {tf:.3} 秒（流した画素 {flowed}・群れ {} 点・一致 {agree:.5}）", plan.cloud.len());
        }
    }
    if "FTLE".contains(&only) || only.is_empty() {
        let rhs = system(&["-0.1*pi*sin(pi*x)*cos(pi*y)", "0.1*pi*cos(pi*x)*sin(pi*y)"]);
        let sys = FlowSystem { rhs: &rhs, dims: 2 };
        let (t, _) = best(|| ftle::ftle(&sys, [-1.0, 1.0, -1.0, 1.0], 256, 256, 0.0, 15.0, 8.0, false));
        println!("FTLE ダブルジャイア（サンプル）256² T=15 前向き: {t:.3} 秒");
    }
    if "LIC".contains(&only) || only.is_empty() {
        let rhs: Vec<Program> = ["y", "-sin(x) - 0.2 y"].iter().map(|s| compile_vars(s, &["x", "y"], &Params::new()).unwrap()).collect();
        let (t, _) = best(|| {
            let g = lic::sample_field(&rhs, [-5.0, 5.0, -5.0, 5.0], 512, 512, 0.0, lic::pad_for(20));
            lic::lic(&g, 20)
        });
        println!("LIC 振り子の場 512² 長さ 20: {t:.3} 秒");
    }
}

/// 1 点ずつ流した答え（止めずに T まで。B1 で ode::solve とビット単位で同じ）と、吸引域の行き先の一致率
#[allow(dead_code)]
pub fn agreement(sys: &FlowSystem, rect: [f64; 4], w: usize, h: usize, time: f64, b: &basin::BasinResult, class: &dyn Fn([f64; 2]) -> i64) -> f64 {
    use graph_core::flowmap::{flow_batch, FlowOptions};
    let (xs, ys) = b.raster.centers();
    let starts: Vec<Vec<f64>> = xs.iter().zip(&ys).map(|(&x, &y)| vec![x, y]).collect();
    let reach = rect.iter().fold(0.0f64, |m, v| m.max(v.abs()));
    let ends = flow_batch(sys, &starts, FlowOptions::new(0.0, time, 8.0 * reach), &mut |_, _, _, _| false);
    let _ = (w, h);
    let same = ends.iter().enumerate().filter(|(i, e)| {
        let k = b.dest_of[*i];
        k >= 0 && class(b.dests[k as usize].center) == class([e.state[0], e.state[1]])
    }).count();
    same as f64 / ends.len() as f64
}
