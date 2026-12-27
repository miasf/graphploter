//! 行の文を 1 行ずつ、厳密値の道・値の計算・画面の入口（`plot`）の 3 つにかけて並べる（食い違いを探す道具。開発用）。
//!
//!     cargo run --profile fasttest --example row_probe -- 文のファイル
//!
//! 1 行に 1 つ、エンジンの文（`latexToText` の出力）。ほかの行の定義は `;;` で区切って前に置く（`X~@N(0,1);;P(X>8)`）。
//! `$a=0.5`・`$c=1+2i` はスライダーの行（式で書いてよい）、`%line=true` は見る行の ⚙ の値

use graph_core::equation::Space;
use graph_core::eval::Params;
use graph_core::exact::Outcome;

fn main() {
    let path = std::env::args().nth(1).expect("文のファイルを渡してください");
    let text = std::fs::read_to_string(&path).expect("文のファイルが読めません");
    graph_core::mesh::set_fixed_timing(true);
    for line in text.lines().map(str::trim).filter(|l| !l.is_empty() && !l.starts_with('#')) {
        let mut params = Params::new();
        let mut rows: Vec<&str> = line.split(";;").collect();
        let settings: Vec<&str> = rows.iter().filter_map(|r| r.strip_prefix('%')).collect();
        let settings = settings.join("\n");
        rows.retain(|r| !r.starts_with('%'));
        let mut written = Vec::new();
        rows.retain(|r| match r.strip_prefix('$').and_then(|r| r.split_once('=')) {
            Some((n, v)) => {
                let value = graph_core::equation::eval_constant_complex(v, &params).expect("スライダーの値");
                params.insert(n.trim().replace(['_', '{', '}'], ""), value);
                // 数だけの行は、画面と同じく送らない
                if v.trim().parse::<f64>().is_err() {
                    written.push(format!("{}={v}", n.trim()));
                }
                false
            }
            None => true,
        });
        graph_core::exact::convert::set_written(&written.join("\n"));
        // 画面と同じく、引数に関数・集合を取る定義も開いてから
        let mut own = [rows[rows.len() - 1].to_string()];
        let opened = graph_core::generic::install(&rows.join("\n"), &mut own, &params);
        let src = own[0].as_str();
        println!("■ {line}");
        if src != rows[rows.len() - 1] {
            println!("  開いた文: {src}");
        }
        let _ = graph_core::ellipsis::take_readings();
        if let Err(e) = &opened {
            println!("  読めない: {e}");
            continue;
        }
        let t = std::time::Instant::now();
        {
            match std::panic::catch_unwind(|| graph_core::exact::evaluate(src, &params)) {
                Ok(r) => {
                    let what = match &r.outcome {
                        Outcome::Found(_) => "見つかった".to_string(),
                        Outcome::Guess(_) => "推定".to_string(),
                        Outcome::NotFound(s) => format!("見つからない（{s}）"),
                        Outcome::Rejected(s) => format!("捨てた（{s}）"),
                        Outcome::NotExist(s) => format!("存在しない（{s}）"),
                    };
                    println!("  厳密: {what} {} 桁={:?} [{} ms・仕事 {}]", r.latex, r.digits, t.elapsed().as_millis(), r.work);
                }
                Err(_) => println!("  厳密: 落ちた"),
            }
        }
        {
            println!("  値: {:?}", std::panic::catch_unwind(|| graph_core::equation::eval_constant_with(src, &params).map(|v| v.0)));
        }
        let start = std::time::Instant::now();
        let _ = graph_core::ellipsis::take_readings();
        let look = graph_core::views::look(src, &params, &Space::standard(), [-10.0, 10.0, -10.0, 10.0, -10.0, 10.0], true, &settings);
        println!("  種類: {:?} [{} ms]", look.as_ref().map(|l| &l.kind), start.elapsed().as_millis());
        // 数 1 つの行の、画面に出る値（ほかの行の書き直しを通した後の答え）
        if look.is_ok() {
            graph_core::definitions(&rows.join("\n"));
            graph_core::view_settings(&settings);
            let names: Vec<String> = params.keys().cloned().collect();
            let values: Vec<f64> = names.iter().flat_map(|n| [params[n].re, params[n].im]).collect();
            let drawn = std::panic::catch_unwind(|| {
                graph_core::plot(
                    src, &[-10.0, 10.0, -10.0, 10.0, -10.0, 10.0], 20, 20, "", &[], &names.join(","), &values, "", 3, &[0, 1, 2], &[0.0; 3], &[f64::NAN; 6], "", &[], 16, &[0.0; 10],
                    &[0.0; 5], 0.0, 0, false, true, 1, false, 0,
                )
                .ok()
                .map(|m| m.values())
            });
            if let Ok(Some(v)) = drawn {
                if v.len() == 7 && v[6] == 0.0 {
                    println!("  行の値: {}", v[5]);
                }
            }
        }
        // 図に付く注
        if let Ok(l) = &look {
            let own = if let graph_core::equation::Plot::Scene(s) = &l.plot { s.notes.clone() } else { Vec::new() };
            for n in own.into_iter().chain(l.over.iter().flat_map(|s| s.notes.clone())) {
                println!("  図の注: {n}");
            }
        }
        for n in graph_core::expand::notes() {
            println!("  注: {n}");
        }
        for r in graph_core::ellipsis::take_readings() {
            println!("  読み方: {}", r.latex);
        }
    }
}
