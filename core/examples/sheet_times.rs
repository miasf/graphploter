//! 行の多いシートで 1 行を書き換えたときの時間と仕事の量（開発用。画面には出さない）。
//!
//!     cargo run --profile fasttest --example sheet_times -- [--each 5] [--row 行に入る字]
//!
//! 描く行とは関係の無い定義・条件・曲線の行を 0・5・20・50 行渡して、同じ行を画面と同じ入口（`generic::install` → `views::look`）で読む。
//! 出力は 1 行に 1 つの行: 渡した行の数ごとの ms（初めて読む時間 / 同じ計算担当で続けて読む時間。くり返しのいちばん短いもの）と、字句に分けた文の数・段の呼び出しの数。
//! 時間は機械の速さで変わるが、字句に分けた文の数と段の数は変わらない

use graph_core::equation::Space;
use graph_core::eval::Params;
use graph_core::step_answers::timed;
use std::time::Instant;

/// 描く行と関係の無い、番号の無い名前の行（番号の付いた名前の行は `needed_rows.rs` が外す）
const OTHERS: [&str; 10] = [
    "P(x,y)=x^(2)+3x y",
    "M=⟦1,2;3,4⟧",
    "S=⦃x∣(x∈ℝ)∧(x^(2)<2)⦄",
    "u=(1,2,3)",
    "G(s)=@int(t,0,s) t^(2)",
    "c_(n+1)=2c_(n)+1,c_0=1",
    "L=⦃1,2,3,4⦄",
    "Q(t)=(cos t,sin t)",
    "W(k)=@sum(j,1,k) j^(2)",
    "R(x)=(x^(2)+1)/(x-3)",
];

/// 描く行と、それが使う行
const ROWS: [(&str, &str); 8] = [
    ("", "y=x^(2)+1"),
    ("f(x)=x^(3)-x", "y=f(x)"),
    ("f(x)=x^(3)-x", "f(2)=6"),
    ("", "@forall(a∈ℝ) @forall(b∈ℝ) a^(2)+b^(2)>=2a b"),
    ("", "@int(x,0,1) x^(2)=1/3"),
    ("A=⟦1,2;2,1⟧", "@det A=-3"),
    ("", "x^(2)+y^(2)<=1"),
    ("", "sin(a+b)=sin(a)cos(b)+cos(a)sin(b)"),
];

fn work(defs: &str, row: &str) -> (f64, usize, usize) {
    let params = Params::new();
    let mut own = [row.to_string()];
    let before = graph_core::step_answers::lexed();
    let t = Instant::now();
    let ((), steps) = timed(|| {
        let defs = graph_core::generic::install(defs, &mut own, &params);
        if defs.is_ok() {
            let _ = graph_core::views::look(&own[0], &params, &Space::standard(), [-10.0, 10.0, -10.0, 10.0, -10.0, 10.0], true, "line=true");
        }
    });
    (t.elapsed().as_secs_f64() * 1000.0, graph_core::step_answers::lexed() - before, steps.len())
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let after = |n: &str| args.iter().position(|a| a == n).and_then(|k| args.get(k + 1));
    let each: usize = after("--each").map_or(5, |v| v.parse().expect("回数"));
    for (needs, row) in ROWS.iter().filter(|r| after("--row").is_none_or(|w| r.1.contains(w.as_str()))) {
        let mut line = String::new();
        for n in [0usize, 5, 20, 50] {
            // 同じ形の行を、数を変えて並べる
            let others = (0..n).map(|k| if k < OTHERS.len() { OTHERS[k].to_string() } else { format!("{{w{}}}={}", ["a", "b", "c", "d", "e"][k / 10], OTHERS[k % 10].split_once('=').unwrap().1).replace("{w", &format!("{{w{}", (b'a' + (k % 10) as u8) as char)) });
            let defs: Vec<String> = needs.lines().map(String::from).chain(others).collect();
            let defs = defs.join("\n");
            let (mut first, mut next) = (f64::INFINITY, f64::INFINITY);
            let (mut lexed, mut steps) = (0, 0);
            for _ in 0..each {
                let got = std::thread::scope(|s| {
                    let run = || {
                        graph_core::mesh::set_fixed_timing(true);
                        graph_core::equation::set_flat_view(true);
                        (work(&defs, row), work(&defs, row))
                    };
                    std::thread::Builder::new().stack_size(64 << 20).spawn_scoped(s, run).expect("糸").join().expect("止まった")
                });
                first = first.min(got.0 .0);
                next = next.min(got.1 .0);
                (lexed, steps) = (got.0 .1, got.0 .2);
            }
            line += &format!("\t{n}行 {first:.1}/{next:.1} ms 字句{lexed} 段{steps}");
        }
        println!("{row}{line}");
    }
}
