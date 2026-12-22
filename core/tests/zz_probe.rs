//! 手元だけの覗き穴（コミットしない）。/tmp/probe.txt を読む: 空行で区切った図、`#n=3` はスライダー、`!鍵=値` は ⚙、最後の行を見る
#[path = "common/view.rs"]
mod view;
use graph_core::equation::Plot;
use view::Sheet;

#[test]
fn probe() {
    let text = std::fs::read_to_string("/tmp/probe.txt").unwrap();
    for block in text.split("\n\n") {
        let rows: Vec<&str> = block.lines().filter(|l| !l.is_empty() && !l.starts_with(['#', '!'])).collect();
        if rows.is_empty() {
            continue;
        }
        let mut s = Sheet::new(&rows);
        s.view = [-0.5, 1.5, -0.5, 1.5, -1.0, 1.0];
        for l in block.lines() {
            if let Some((k, v)) = l.strip_prefix('#').and_then(|l| l.split_once('=')) {
                s = s.param(k, v.parse().unwrap());
            }
            if let Some((k, v)) = l.strip_prefix('!').and_then(|l| l.split_once('=')) {
                s = s.set(k, v);
            }
        }
        println!("================ {}", block.replace('\n', " | "));
        let at = std::time::Instant::now();
        let k = rows.len() - 1;
        match s.read(k) {
            Err(e) => println!("  誤り: {e}"),
            Ok(l) => {
                println!("  種類: {}", l.kind);
                let y = if let Plot::Explicit { axis: 1, prog, .. } = &l.plot {
                    let mut out = vec![0.0; 1];
                    prog.eval_batch_real(&[&[0.3], &[0.0]], &mut out);
                    Some(out[0])
                } else {
                    None
                };
                if let Some(y) = y {
                    println!("  値: {y}");
                }
                let scene = match l.plot {
                    Plot::Scene(s) => Some(*s),
                    _ => l.over,
                };
                if let Some(s) = scene {
                    println!("  絵 kind={}", s.kind);
                    for n in &s.notes {
                        println!("   注 {n}");
                    }
                    for g in &s.graphs {
                        println!("   グラフ {} x={:?}", g.title, g.xs);
                        for v in &g.series {
                            println!("     {} {:?}", v.name, v.ys);
                        }
                    }
                    if let Some(f) = &s.frames {
                        println!("   コマ {} {:?}", f.times.len(), f.texts.iter().take(3).collect::<Vec<_>>());
                    }
                    println!("   塗り {} 線 {} 点 {} 動き {}", s.fills.len(), s.lines.len(), s.points.len(), s.actions.iter().map(|a| a.label.clone()).collect::<Vec<_>>().join("・"));
                }
            }
        }
        println!("  {:.0} ms", at.elapsed().as_secs_f64() * 1e3);
    }
}
