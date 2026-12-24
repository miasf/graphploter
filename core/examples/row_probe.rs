//! 行の文を 1 行ずつ、厳密値の道・値の計算・画面の入口（`plot`）の 3 つにかけて並べる（食い違いを探す道具。開発用）。
//!
//!     cargo run --profile fasttest --example row_probe -- 文のファイル
//!
//! 1 行に 1 つ、エンジンの文（`latexToText` の出力）。ほかの行の定義は `;;` で区切って前に置く（`X~@N(0,1);;P(X>8)`）

use graph_core::equation::Space;
use graph_core::eval::Params;
use graph_core::exact::Outcome;
use graph_core::expand::{install, Defs};

fn main() {
    let path = std::env::args().nth(1).expect("文のファイルを渡してください");
    let text = std::fs::read_to_string(&path).expect("文のファイルが読めません");
    graph_core::mesh::set_fixed_timing(true);
    for line in text.lines().map(str::trim).filter(|l| !l.is_empty() && !l.starts_with('#')) {
        let rows: Vec<&str> = line.split(";;").collect();
        let (defs, src) = (rows.join("\n"), rows[rows.len() - 1]);
        let params = Params::new();
        println!("■ {line}");
        let t = std::time::Instant::now();
        {
            let _d = install(Defs::parse(&defs, &params));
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
            let _d = install(Defs::parse(&defs, &params));
            println!("  値: {:?}", std::panic::catch_unwind(|| graph_core::equation::eval_constant(src)));
        }
        let start = std::time::Instant::now();
        let kind = {
            let _d = install(Defs::parse(&defs, &params));
            graph_core::views::look(src, &params, &Space::standard(), [-10.0, 10.0, -10.0, 10.0, -10.0, 10.0], true, "").map(|l| l.kind)
        };
        println!("  種類: {kind:?} [{} ms]", start.elapsed().as_millis());
    }
}
