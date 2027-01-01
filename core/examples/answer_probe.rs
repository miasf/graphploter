//! 行を標準入力から 1 行ずつ読み、エンジンの答えを TSV で 1 行ずつ返す（`core/scripts/check_calculus.py` が使う。開発用）。
//!
//! 入力: 行の文。ほかの行の定義は `;;` で区切って前に置き、`$a=0.5` はスライダー。
//! 出力の列: 厳密値の状態（found・guess・notfound・rejected・notexist・panic）・LaTeX・近似値の実部・虚部・理由・
//! 値の計算の実部・虚部（か誤り）・種類の文・注

use graph_core::equation::Space;
use graph_core::eval::Params;
use graph_core::exact::Outcome;
use num_complex::Complex64;
use std::io::{BufRead, Write};
use std::panic::{catch_unwind, AssertUnwindSafe};

fn answer(line: &str) -> Vec<String> {
    let mut params = Params::new();
    let mut rows: Vec<&str> = line.split(";;").map(str::trim).collect();
    rows.retain(|r| match r.strip_prefix('$').and_then(|r| r.split_once('=')) {
        Some((n, v)) => {
            params.insert(n.to_string(), Complex64::new(v.parse().expect("スライダーの値"), 0.0));
            false
        }
        None => true,
    });
    graph_core::exact::convert::set_written("");
    let row = rows.pop().unwrap_or_default();
    let mut own = [row.to_string()];
    let _defs = match graph_core::generic::install(&rows.join("\n"), &mut own, &params) {
        Ok(d) => d,
        Err(e) => {
            let mut out = vec![String::new(); 9];
            out[0] = "rejected".into();
            out[4] = e;
            return out;
        }
    };
    let src = own[0].as_str();
    let mut out = match catch_unwind(AssertUnwindSafe(|| graph_core::exact::evaluate(src, &params))) {
        Ok(r) => {
            let (status, why) = match &r.outcome {
                Outcome::Found(_) => ("found", String::new()),
                Outcome::Guess(_) => ("guess", String::new()),
                Outcome::NotFound(s) => ("notfound", s.clone()),
                Outcome::Rejected(s) => ("rejected", s.clone()),
                Outcome::NotExist(s) => ("notexist", s.clone()),
            };
            let (re, im) = r.approx.map_or((String::new(), String::new()), |(a, b)| (format!("{a:e}"), format!("{b:e}")));
            vec![status.to_string(), r.latex, re, im, why]
        }
        Err(_) => vec!["panic".into(), String::new(), String::new(), String::new(), String::new()],
    };
    out.extend(match catch_unwind(AssertUnwindSafe(|| graph_core::equation::eval_constant_with(src, &params).map(|v| v.0))) {
        Ok(Ok(v)) => [format!("{v:e}"), "0".into()],
        Ok(Err(e)) => ["err".into(), e],
        Err(_) => ["panic".into(), String::new()],
    });
    let view = [-10.0, 10.0, -10.0, 10.0, -10.0, 10.0];
    out.push(match catch_unwind(AssertUnwindSafe(|| graph_core::views::look(src, &params, &Space::standard(), view, true, "line=true"))) {
        Ok(Ok(l)) => l.kind,
        Ok(Err(e)) => format!("誤り: {e}"),
        Err(_) => "panic".into(),
    });
    out.push(graph_core::expand::notes().join(" ／ "));
    // SCREEN=1: 画面に出る値（1 つの数の行だけ）の実部と虚部も。誤りの行は描くとプロセスごと止まるので描かない
    if std::env::var("SCREEN").is_ok() {
        let shown = if out[7].starts_with("誤り") || out[7] == "panic" { String::new() } else { on_screen(src, &rows.join("\n"), &params) };
        out.push(shown);
    }
    out
}

/// 画面と同じ入口で描いて読んだ、定数の式の値「実部 虚部」。値の行でなければ空
fn on_screen(src: &str, defs: &str, params: &Params) -> String {
    graph_core::definitions(defs);
    let names: Vec<&str> = params.keys().map(String::as_str).collect();
    let values: Vec<f64> = params.values().flat_map(|v| [v.re, v.im]).collect();
    let view = [-10.0, 10.0, -10.0, 10.0, -10.0, 10.0];
    let drawn = graph_core::plot(
        src, &view, 20, 20, "", &[], &names.join(","), &values, "", 3, &[0, 1, 2], &[0.0; 3], &[f64::NAN; 6], "", &[], 16, &[0.0; 10], &[0.0; 5], 0.0, 0, false, true, 1, false, 0,
    );
    match drawn.ok().map(|m| m.values()).as_deref() {
        Some([shape, _, len, _, _, re, im]) if *shape == 1.0 && *len == 1.0 => format!("{re:e} {im:e}"),
        _ => String::new(),
    }
}

fn main() {
    graph_core::mesh::set_fixed_timing(true);
    let work = || {
        for line in std::io::stdin().lock().lines() {
            let out: Vec<String> = answer(&line.expect("読めない")).iter().map(|s| s.replace(['\t', '\n'], " ")).collect();
            println!("{}", out.join("\t"));
            std::io::stdout().flush().expect("書けない");
        }
    };
    std::thread::Builder::new().stack_size(64 << 20).spawn(work).expect("スレッド").join().expect("落ちた");
}
