//! 行ごとに、種類の文・注・実線と破線の長さ・孤立した点・三角形の数・囲む箱・時間（`Stats` の点の数と ms）を並べる（接する・細かい・あふれる図形の調べ。開発用）。
//!
//! ```text
//! cargo run --profile fasttest --example shape_probe -- 文のファイル
//! ```
//!
//! 1 行に 1 つ、`;;` の前は定義。頭の `3!` は 3D 表示（既定は 2D）、`h=10!` は箱の半径。行ごとに別のプロセスで描く（描く途中の誤りで止まっても続く）
#[allow(dead_code)]
#[path = "../tests/common/sets.rs"]
mod sets;

fn one(line: &str) {
    let (mut s, mut row) = (sets::Sets::new(), line);
    loop {
        if let Some(rest) = row.strip_prefix("3!") {
            s = s.solid();
            row = rest;
        } else if let Some((h, rest)) = row.strip_prefix("h=").and_then(|r| r.split_once('!')) {
            s = s.half(h.parse().expect("箱の半径"));
            row = rest;
        } else {
            break;
        }
    }
    let parts: Vec<&str> = row.split(";;").collect();
    let (row, defs) = parts.split_last().expect("空");
    s = defs.iter().fold(s, |s, d| s.def(d));
    let start = std::time::Instant::now();
    let kind = match s.read(row) {
        Err(e) => return println!("    誤り: {e}"),
        Ok(k) => k,
    };
    println!("    {kind}");
    for n in s.over(row).iter().flat_map(|o| &o.notes) {
        println!("    注: {n}");
    }
    let g = s.shape(row);
    let mut m = s.mesh(row);
    if g.kind != kind {
        println!("    描いた後: {}", g.kind);
    }
    println!(
        "    実線 {:.4} 破線 {:.4} 三角形 {} 面積 {:.4} 端 {} ○ {} ● {} GPU {}",
        g.solid,
        g.dashed,
        g.triangles,
        g.area,
        g.ends.len(),
        g.holes.len(),
        g.marks.len(),
        m.gpu2d_glsl().len()
    );
    println!("    点 {} 個 {:.4?}", g.points.len(), &g.points[..g.points.len().min(4)]);
    let mut all = m.positions();
    all.extend(m.take_outline());
    let (mut lo, mut hi) = ([f32::INFINITY; 3], [f32::NEG_INFINITY; 3]);
    for p in all.chunks_exact(3).filter(|p| p.iter().all(|c| c.is_finite())) {
        for k in 0..3 {
            lo[k] = lo[k].min(p[k]);
            hi[k] = hi[k].max(p[k]);
        }
    }
    println!("    箱 {lo:.4?} 〜 {hi:.4?}  Stats {:.1?}  全部 {} ms", m.stats(), start.elapsed().as_millis());
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args[1] == "--row" {
        return one(&args[2]);
    }
    for line in std::fs::read_to_string(&args[1]).expect("読めない").lines().filter(|l| !l.trim().is_empty() && !l.starts_with('#')) {
        println!("■ {line}");
        let run = std::process::Command::new(&args[0]).args(["--row", line]).output().unwrap();
        print!("{}", String::from_utf8_lossy(&run.stdout));
        if !run.status.success() {
            println!("    落ちた: {}", String::from_utf8_lossy(&run.stderr).lines().take(3).collect::<Vec<_>>().join(" "));
        }
    }
}
