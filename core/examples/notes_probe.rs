//! 式の行の説明の文を 1 行ずつ出す（文書 33 の TI13 の調べ）。
//!
//! - `cargo run --profile fasttest --example notes_probe -- 式.txt`: 1 行に「定義␞定義␞式」、スライダーは `s:a=2`、⚙ は `set:line=true`。
//!   種類の文・絵に付く注・頂点の数・右下の厳密値を出す
//! - `… -- --scan rows.tsv`: `web/scripts/sample-rows.mjs` の表の全部の行の、種類の文・絵の注・読む時間（同じ注が 2 回出る行を探すため）
#[allow(dead_code)]
#[path = "../tests/common/sets.rs"]
mod sets;

use graph_core::equation::{Plot, Space};
use graph_core::views::Look;

fn notes(l: &Look) -> Vec<String> {
    let own = if let Plot::Scene(s) = &l.plot { s.notes.clone() } else { Vec::new() };
    own.into_iter().chain(l.over.iter().flat_map(|s| s.notes.clone())).collect()
}

fn look(defs: &str, row: &str, names: &[String], values: &[f64], view: [f64; 6], flat: bool, settings: &str) -> Result<Look, String> {
    graph_core::mesh::set_fixed_timing(true);
    let params = names.iter().zip(values.chunks_exact(2)).map(|(n, v)| (n.clone(), num_complex::Complex64::new(v[0], v[1]))).collect();
    graph_core::equation::set_flat_view(flat);
    let mut rows = [row.to_string()];
    let _defs = graph_core::generic::install(defs, &mut rows, &params)?;
    graph_core::views::look(&rows[0], &params, &Space::standard(), view, flat, settings)
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args[1] == "--scan" {
        return scan(&args[2]);
    }
    let text = std::fs::read_to_string(&args[1]).expect("読めない");
    for line in text.lines().filter(|l| !l.trim().is_empty()) {
        let parts: Vec<&str> = line.split('␞').collect();
        let (row, defs) = parts.split_last().expect("空");
        let (mut s, mut lines, mut names, mut values, mut settings) = (sets::Sets::new(), Vec::new(), Vec::new(), Vec::new(), String::new());
        for d in defs {
            s = if let Some((n, v)) = d.strip_prefix("s:").and_then(|d| d.split_once('=')) {
                let v: f64 = v.parse().expect("数");
                names.push(n.to_string());
                values.extend([v, 0.0]);
                s.slider(n, v)
            } else if let Some(d) = d.strip_prefix("set:") {
                settings.push_str(&format!("{d}\n"));
                s.set(d)
            } else {
                lines.push(*d);
                s.def(d)
            };
        }
        let defs = lines.join("\n");
        println!("{line}");
        match look(&defs, row, &names, &values, [-5.0, 5.0, -5.0, 5.0, -5.0, 5.0], true, &settings) {
            Ok(l) => println!("    → {} 〔頂点 {}〕 {}", l.kind, s.mesh(row).positions().len() / 3, notes(&l).join(" ／ ")),
            Err(e) => println!("    → 誤り: {e}"),
        }
        let r = graph_core::exact_eval(row, &defs, &names.join(","), &values, "", 0.0);
        println!("    <{} | {} | {}>", r.latex(), r.reason(), r.notes());
    }
}

/// スライダーの行「a=2」の名前と値
fn slider(row: &str) -> Option<(String, [f64; 2])> {
    match graph_core::equation::compile(row) {
        Ok(Plot::Param { name, value, .. }) => Some((name, [value.re, value.im])),
        _ => None,
    }
}

fn scan(path: &str) {
    let text = std::fs::read_to_string(path).expect("読めない");
    let lines: Vec<&str> = text.lines().collect();
    let next = std::sync::atomic::AtomicUsize::new(0);
    let work = || {
        while let Some(l) = lines.get(next.fetch_add(1, std::sync::atomic::Ordering::Relaxed)) {
            let c: Vec<&str> = l.split('\t').collect();
            let [name, _, flat, view, params, defs, src] = c[..] else { continue };
            let view: Vec<f64> = view.split(',').map(|v| v.parse().unwrap()).collect();
            let sliders: Vec<(String, [f64; 2])> = params.split('␞').filter(|p| !p.is_empty()).filter_map(slider).collect();
            let names: Vec<String> = sliders.iter().map(|s| s.0.clone()).collect();
            let values: Vec<f64> = sliders.iter().flat_map(|s| s.1).collect();
            let start = std::time::Instant::now();
            let got = std::panic::catch_unwind(|| look(&defs.replace('␞', "\n"), src, &names, &values, view.try_into().unwrap(), flat == "1", ""));
            let (kind, notes) = match got {
                Ok(Ok(l)) => (l.kind.clone(), notes(&l).join(" ／ ")),
                Ok(Err(e)) => (format!("誤り: {e}"), String::new()),
                Err(_) => ("止まった".into(), String::new()),
            };
            println!("{}\t{}", [name, &kind, &notes].map(|s| s.replace(['\n', '\t'], " ")).join("\t"), start.elapsed().as_millis());
        }
    };
    std::thread::scope(|t| {
        for _ in 0..3 {
            std::thread::Builder::new().stack_size(64 << 20).spawn_scoped(t, work).unwrap();
        }
    });
}
