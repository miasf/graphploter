//! 文書 32（`docs/plan-boolean-algebra.md`）の対の答え合わせ: 短い名前の行と、教科書の定義を書いた行が、同じ答え・同じ絵になるか。
//! 表は `data/boolean.tsv`（LaTeX の行・答え・今の状態）、行を画面と同じ変換で計算エンジンの文にしたものは `data/boolean.txt`
//! （同じ順。web の `booleanTable.test.ts` が作り、今の変換と同じかを見る）。
//!
//! 「通る」の行が 1 つでも通らなくなったら落ちる。「まだ」の行は、通るようになっても落ちない（一覧に出すので、表を「通る」に直す）:
//!
//! ```text
//! cargo test --profile fasttest --test boolean_pairs -- --nocapture                    # 全部
//! BOOLEAN_ROW=8 cargo test --profile fasttest --test boolean_pairs -- --nocapture     # 8 番だけ、読んだ文と答えを出す
//! ```
#[path = "common/sets.rs"]
mod sets;

use sets::{same_points, Sets, Shape, P3};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Mutex;

/// 行 1 つの答え
struct Answer {
    kind: String,
    value: Option<f64>,
    shape: Shape,
}

/// 値が無いことを言う誤りの文（読めない式の誤りを「値なし」に数えないため）
const NO_VALUE: [&str; 3] = ["0 と 1", "max S は無い", "min S は無い"];

/// ␞ で並べた行の、最後の行の答え
fn answer(rows: &str) -> Result<Answer, String> {
    if let Some(e) = rows.split('␞').find_map(|r| r.strip_prefix('!')) {
        return Err(format!("画面が読めない: {e}"));
    }
    let mut parts: Vec<&str> = rows.split('␞').collect();
    let row = parts.pop().unwrap_or_default();
    let mut ctx = Sets::new().set("line=true");
    for p in parts {
        // x≼y⇔y%%x=0 は、値 0 のスライダーではない
        ctx = match p.split_once('=').filter(|(n, _)| !n.contains('⇔')).and_then(|(n, v)| Some((n.trim().replace('_', ""), v.trim().parse::<f64>().ok()?))) {
            Some((n, v)) => ctx.slider(&n, v),
            _ => ctx.def(p),
        };
    }
    let ctx = ctx.def(row);
    let kind = ctx.read(row)?;
    // 値: [形, 個数, 長さ, 数値か, 全部の個数, (re, im)…]
    let values = ctx.mesh(row).values();
    let mut value = (values.first() == Some(&1.0)).then(|| values.get(5).copied()).flatten();
    let shape = ctx.shape(row);
    // 上限・最大の行は、数直線の点で答える
    if let (None, true, [p]) = (value, kind.starts_with(['上', '下', '最']), shape.points.as_slice()) {
        value = Some(p[0]);
    }
    Ok(Answer { kind, value, shape })
}

/// 答えの欄の数（`1/4`・`0.2`）
fn number(text: &str) -> Option<f64> {
    match text.split_once('/') {
        Some((a, b)) => Some(a.parse::<f64>().ok()? / b.parse::<f64>().ok()?),
        None => text.parse().ok(),
    }
}

/// `点 (0,1) (1,0)` の点
fn points(text: &str) -> Vec<P3> {
    text.split(['(', ')'])
        .filter_map(|p| p.split_once(','))
        .map(|(x, y)| [x.trim().parse().expect("答えの点"), y.trim().parse().expect("答えの点"), 0.0])
        .collect()
}

/// 塗った点の全部
fn filled(s: &Shape) -> Vec<P3> {
    s.points.iter().chain(&s.marks).copied().collect()
}

/// 答えが表のとおりか（違えば、その理由）
fn check(rows: &str, want: &str) -> Result<Option<Shape>, String> {
    let got = match (answer(rows), want) {
        (Err(e), "値なし") if NO_VALUE.iter().any(|n| e.contains(n)) => return Ok(None),
        (Err(e), _) => return Err(e),
        (Ok(a), _) => a,
    };
    let shown = || match got.value {
        Some(v) => format!("{v}（{}）", got.kind),
        None => got.kind.clone(),
    };
    let ok = match want {
        "真" | "偽" => got.kind.contains(&format!("（{want}）")),
        "値なし" => got.value.is_some_and(f64::is_nan) || got.value.is_none() && NO_VALUE.iter().any(|n| got.kind.contains(n)),
        "絵" => !got.shape.is_empty(),
        w if w.starts_with('点') => got.shape.solid == 0.0 && got.shape.area == 0.0 && same_points(&filled(&got.shape), &points(w)),
        w => {
            let w = number(w).unwrap_or_else(|| panic!("答えの欄が読めない: {w}"));
            got.value.is_some_and(|v| (v - w).abs() < 1e-6)
        }
    };
    if !ok {
        return Err(if want.starts_with('点') { format!("{} 点 {:?}", got.kind, filled(&got.shape)) } else { shown() });
    }
    Ok((want == "絵").then_some(got.shape))
}

/// 1 組（短い行・定義の行）を調べる
fn pair(short: &str, long: &str, want: &str) -> Result<(), String> {
    let side = |rows: &str, name: &str| {
        std::panic::catch_unwind(|| check(rows, want)).unwrap_or_else(|_| Err("止まった".into())).map_err(|e| format!("{name}の行 {}: {e}", rows.replace('␞', " ; ")))
    };
    match (side(short, "短い"), side(long, "定義")) {
        (Ok(Some(a)), Ok(Some(b))) => a.differs(&b).map_or(Ok(()), |what| Err(format!("2 つの行の絵の{what}が違う"))),
        (Ok(_), Ok(_)) => Ok(()),
        (a, b) => Err([a.err(), b.err()].into_iter().flatten().collect::<Vec<_>>().join("\n    ")),
    }
}

#[test]
fn short_names_and_definitions_agree() {
    let only: Option<usize> = std::env::var("BOOLEAN_ROW").ok().and_then(|v| v.parse().ok());
    let table: Vec<Vec<&str>> = include_str!("data/boolean.tsv").lines().filter(|l| !l.starts_with('#') && !l.is_empty()).map(|l| l.split('\t').collect()).collect();
    let texts: Vec<Vec<&str>> = include_str!("data/boolean.txt").lines().filter(|l| !l.is_empty()).map(|l| l.split('\t').collect()).collect();
    assert_eq!(table.len(), texts.len(), "表と、直した行の数が違う");
    let next = AtomicUsize::new(0);
    let done = Mutex::new(Vec::new());
    // 名前の表はスレッドごとなので、並べて流せる
    let threads = std::thread::available_parallelism().map_or(2, |n| (n.get() / 2).clamp(1, 8));
    std::thread::scope(|s| {
        for _ in 0..threads {
            std::thread::Builder::new()
                .stack_size(64 << 20)
                .spawn_scoped(s, || loop {
                    let k = next.fetch_add(1, Ordering::SeqCst);
                    let (Some(row), Some(text)) = (table.get(k), texts.get(k)) else { break };
                    if only.is_some_and(|n| n != k + 1) {
                        continue;
                    }
                    let want = row[4];
                    // 新しく打った行の文と、保存した行の文（違うときだけ）
                    let mut out = pair(text[0], text[1], want);
                    if out.is_ok() && text[..2] != text[2..] {
                        out = pair(text[2], text[3], want).map_err(|e| format!("保存した行: {e}"));
                    }
                    if only.is_some() {
                        println!("{}\n{out:?}", text.join("\n").replace('␞', " ; "));
                    }
                    done.lock().unwrap().push((k, out));
                })
                .unwrap();
        }
    });
    let mut done = done.into_inner().unwrap();
    done.sort_by_key(|d| d.0);
    let line = |k: usize, e: &str| format!("{} 番（{}）答え {}（{}）\n    {e}", table[k][0], table[k][1], table[k][4], table[k][6]);
    let passed: Vec<usize> = done.iter().filter(|d| d.1.is_ok()).map(|d| d.0).collect();
    println!("通った対 {} / {}", passed.len(), done.len());
    let news: Vec<&str> = passed.iter().filter(|&&k| table[k][5] == "まだ").map(|&k| table[k][0]).collect();
    println!("新しく通った（表を「通る」に直す）: {}", news.join(","));
    for (k, e) in done.iter().filter_map(|(k, r)| Some((*k, r.as_ref().err()?))).filter(|(k, _)| table[*k][5] == "まだ") {
        println!("まだ: {}", line(k, e));
    }
    let lost: Vec<String> = done.iter().filter_map(|(k, r)| Some((*k, r.as_ref().err()?))).filter(|(k, _)| table[*k][5] == "通る").map(|(k, e)| line(k, e)).collect();
    assert!(lost.is_empty(), "通っていた対が {} 個通らない:\n{}", lost.len(), lost.join("\n"));
}
