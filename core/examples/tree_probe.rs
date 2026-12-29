//! 行の文が、書き直した後にどんな文・構文木になるかを見る道具（開発用）。1 行に 1 つ、前の行の定義は ` ; ` で区切る。
//!
//!     cargo run --profile fasttest --example tree_probe -- 文のファイル

use graph_core::eval::Params;

fn main() {
    let text = std::fs::read_to_string(std::env::args().nth(1).expect("文のファイル")).unwrap();
    for line in text.lines() {
        let mut rows: Vec<&str> = line.split(" ; ").collect();
        let mut own = [rows.pop().unwrap().to_string()];
        let mut params = Params::new();
        rows.retain(|r| match r.strip_prefix('$').and_then(|r| r.split_once('=')) {
            Some((n, v)) => {
                params.insert(n.into(), num_complex::Complex64::new(v.parse().unwrap(), 0.0));
                false
            }
            None => true,
        });
        let r = graph_core::generic::install(&rows.join("\n"), &mut own, &params);
        println!("{line}\n    → {}{}", own[0], r.err().map_or(String::new(), |e| format!("（誤り: {e}）")));
        println!("    {:?}", graph_core::parser::parse_system_with(&own[0], &graph_core::expand::names()).map(|c| c.into_iter().map(|c| c.exprs).collect::<Vec<_>>()).map_err(|e| e.message));
    }
}
