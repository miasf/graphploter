//! 検算の道具: 標準入力の行（`番号 <TAB> 定義 ;; … ;; 調べる行`。計算エンジンの文）を 1 つずつ答え、TSV で出す（`core/scripts/qa7/run.py` が動かす）。
//!
//! 出力の欄: 番号・種類の文（誤りは「誤り: 文」、落ちたら「落ちた」）・厳密値の結果・厳密値の LaTeX・厳密値の近似・値（計算の道）・ms。
//! 1 行ごとに書き出すので、途中で止まった・落ちた行がどれかを、動かす側が知ることができる

use graph_core::equation::Space;
use graph_core::eval::Params;
use graph_core::exact::Outcome;
use std::io::{BufRead, Write};
use std::panic::{catch_unwind, AssertUnwindSafe};

fn clean(s: &str) -> String {
    s.replace(['\t', '\n', '\r'], " ")
}

fn main() {
    graph_core::mesh::set_fixed_timing(true);
    std::panic::set_hook(Box::new(|_| {}));
    // QA_OWN=1 なら、画面と同じく、調べる行そのものも一覧に入れて渡す（主張の行が定義と読まれないかを見る）
    let own_too = std::env::var("QA_OWN").is_ok_and(|v| v == "1");
    let mut out = std::io::stdout().lock();
    for line in std::io::stdin().lock().lines().map_while(Result::ok) {
        let Some((id, text)) = line.split_once('\t') else { continue };
        let started = std::time::Instant::now();
        // `$s=0.5` はスライダー
        let (sliders, rows): (Vec<&str>, Vec<&str>) = text.split(";;").map(str::trim).partition(|r| r.starts_with('$'));
        let (src, defs) = rows.split_last().expect("空の行");
        let params: Params = sliders.iter().filter_map(|s| s[1..].split_once('=')).map(|(n, v)| (n.trim().into(), num_complex::Complex64::new(v.trim().parse().expect("スライダーの値"), 0.0))).collect();
        let kind = catch_unwind(AssertUnwindSafe(|| {
            graph_core::equation::set_flat_view(true);
            let mut own = [src.to_string()];
            let listed = if own_too { rows.join("\n") } else { defs.join("\n") };
            let _d = graph_core::generic::install(&listed, &mut own, &params)?;
            graph_core::views::look(&own[0], &params, &Space::standard(), [-5.0, 5.0, -5.0, 5.0, -5.0, 5.0], true, "line=true\n").map(|l| l.kind)
        }));
        let kind = match kind {
            Ok(Ok(k)) => k,
            Ok(Err(e)) => format!("誤り: {e}"),
            Err(_) => "落ちた".into(),
        };
        let exact = catch_unwind(AssertUnwindSafe(|| {
            let mut own = [src.to_string()];
            let _d = graph_core::generic::install(&rows.join("\n"), &mut own, &params).ok()?;
            let r = graph_core::exact::evaluate(&own[0], &params);
            let state = match &r.outcome {
                Outcome::Found(_) => "見つかった".to_string(),
                Outcome::Guess(_) => "推定".into(),
                Outcome::NotFound(s) => format!("見つからない: {s}"),
                Outcome::Rejected(s) => format!("捨てた: {s}"),
                Outcome::NotExist(s) => format!("存在しない: {s}"),
            };
            let value = graph_core::equation::eval_constant_with(&own[0], &params).map(|v| format!("{:?}", v.0)).unwrap_or_default();
            Some((state, r.latex.clone(), r.approx.map(|(a, b)| format!("{a:?},{b:?}")).unwrap_or_default(), value))
        }));
        let (state, latex, approx, value) = match exact {
            Ok(Some(r)) => r,
            Ok(None) => Default::default(),
            Err(_) => ("落ちた".into(), String::new(), String::new(), String::new()),
        };
        let ms = started.elapsed().as_millis();
        writeln!(out, "{id}\t{}\t{}\t{}\t{approx}\t{value}\t{ms}", clean(&kind), clean(&state), clean(&latex)).unwrap();
        out.flush().unwrap();
    }
}
