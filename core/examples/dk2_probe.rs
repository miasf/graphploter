//! 微分の点検 dk2 の道具: 標準入力の行（終わりが見る行。`$a=1` はスライダー、`%line=true` は ⚙）を読み、答えを 1 行の JSON で出す
use graph_core::equation::Space;
use graph_core::eval::Params;
use num_complex::Complex64;
use std::io::{Read, Write};
fn q(s: &str) -> String {
    let mut o = String::from("\"");
    for c in s.chars() {
        match c {
            '"' => o += "\\\"",
            '\\' => o += "\\\\",
            '\n' => o += "\\n",
            c if (c as u32) < 32 => o += " ",
            c => o.push(c),
        }
    }
    o + "\""
}
fn main() {
    let mut t = String::new();
    std::io::stdin().read_to_string(&mut t).unwrap();
    let h = std::thread::Builder::new().stack_size(256 << 20).spawn(move || run(&t)).unwrap();
    if h.join().is_err() {
        println!("{{\"panic\":true}}");
    }
}
fn run(t: &str) {
    graph_core::mesh::set_fixed_timing(true);
    let mut params = Params::new();
    let (mut rows, mut set, mut names, mut vals) = (vec![], vec![], vec![], vec![]);
    for l in t.lines().filter(|l| !l.trim().is_empty()) {
        if let Some(s) = l.strip_prefix('%') {
            set.push(s.to_string());
        } else if let Some((n, v)) = l.strip_prefix('$').and_then(|r| r.split_once('=')) {
            let v: f64 = v.parse().unwrap();
            let n = n.trim().replace(['_', '{', '}', ' '], "");
            params.insert(n.clone(), Complex64::new(v, 0.0));
            names.push(n);
            vals.extend([v, 0.0]);
        } else {
            rows.push(l.to_string());
        }
    }
    let src = rows.last().unwrap().clone();
    let defs = rows.join("\n");
    let mut own = [src.clone()];
    let r = graph_core::generic::install(&defs, &mut own, &params);
    let (kind, err, val) = match &r {
        Err(e) => (String::new(), e.clone(), None),
        Ok(_) => {
            let v = graph_core::equation::eval_constant_with(&own[0], &params).ok().map(|v| v.0);
            match graph_core::views::look(&own[0], &params, &Space::standard(), [-10., 10., -10., 10., -10., 10.], true, &set.join("\n")) {
                Ok(l) => (l.kind, String::new(), v),
                Err(e) => (String::new(), e, v),
            }
        }
    };
    println!("{{\"kind\":{},\"err\":{},\"val\":{}}}", q(&kind), q(&err), val.filter(|v| v.is_finite()).map_or("null".into(), |v| format!("{v}")));
    drop(r);
    std::io::stdout().flush().unwrap();
    let e = graph_core::exact_eval(&src, &defs, &names.join(","), &vals, "", 0.0);
    println!("{{\"st\":{},\"latex\":{},\"why\":{}}}", e.status(), q(&e.latex()), q(&e.reason()));
}
