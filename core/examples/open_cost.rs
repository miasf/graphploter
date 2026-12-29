//! 足した番号を開く行（`views/opened.rs`）の、見ている項だけの計算と、$n^3$ 個の項を全部並べる計算の、時間とメモリを比べる（開発用）。
//!
//!     cargo run --profile fasttest --example open_cost
//!
//! 「全部」は、同じ式の項 $A_{ik}B_{kj}$ を (i, j, k) の順に f64 で並べたもの。メモリは配列の大きさ（メガバイト）。

use graph_core::equation::Space;
use graph_core::eval::Params;
use std::time::Instant;

fn main() {
    println!("| n | 見ている項だけ | 項の全部 | 全部のメモリ |");
    println!("|---|---|---|---|");
    for n in [8usize, 64, 128, 256, 512] {
        let rows = [format!("A_(ij)=1/(i+j),1<=i<={n},1<=j<={n}"), format!("B_(ij)=i-j,1<=i<={n},1<=j<={n}"), format!("C_(ij)=@sumset(k; ⊤) A_(ik)B_(kj),1<=i<={n},1<=j<={n}")];
        let params = Params::new();
        // 3 回のうちの真ん中
        let mut times: Vec<f64> = (0..3)
            .map(|_| {
                let t = Instant::now();
                let mut own = [rows[2].clone()];
                let _defs = graph_core::generic::install(&rows.join("\n"), &mut own, &params).unwrap();
                let set = format!("opensum=true\nopcell={}", 2 * n + 6);
                let look = graph_core::views::look(&own[0], &params, &Space::standard(), [-10.0, 10.0, -10.0, 10.0, -10.0, 10.0], true, &set).unwrap();
                assert!(look.kind.contains("ごとの項"), "{}", look.kind);
                t.elapsed().as_secs_f64() * 1e3
            })
            .collect();
        times.sort_by(f64::total_cmp);
        let t = Instant::now();
        let a = |i: usize, j: usize| 1.0 / (i + j + 2) as f64;
        let b = |i: usize, j: usize| i as f64 - j as f64;
        let mut all = Vec::with_capacity(n * n * n);
        for i in 0..n {
            for j in 0..n {
                all.extend((0..n).map(|k| a(i, k) * b(k, j)));
            }
        }
        let sum: f64 = std::hint::black_box(&all)[(2 * n + 6) * n..(2 * n + 7) * n].iter().sum();
        let whole = t.elapsed().as_secs_f64() * 1e3;
        println!("| {n} | {:.1} ms・{n} 個 | {whole:.1} ms・{} 個 | {:.1} MB（C₃₇ = {sum:.4}） |", times[1], n * n * n, (n * n * n * 8) as f64 / 1e6);
    }
}
