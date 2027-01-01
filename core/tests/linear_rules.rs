//! 線型代数・ベクトル・幾何の公式を、教科書に書いてあるとおりに打った行の真偽（上の行を条件にした行も）。
//! 行は `data/linear_rules.tsv`（LaTeX と正しい答え）で、`data/linear_rules.txt` はそれを画面と同じ変換
//! （`web/src/lib/latexLinearRules.test.ts` が確かめる）で計算エンジンの文にしたもの。答えは手計算

use graph_core::equation::Space;
use graph_core::eval::Params;

/// 画面と同じく、自分の行は一覧に入れずに頼む
fn kind(rows: &[&str]) -> String {
    let (own, above) = rows.split_last().unwrap();
    let (params, mut own) = (Params::new(), [own.to_string()]);
    let view = [-10.0, 10.0, -10.0, 10.0, -10.0, 10.0];
    let read = graph_core::generic::install(&above.join("\n"), &mut own, &params).and_then(|_defs| graph_core::views::look(&own[0], &params, &Space::standard(), view, true, "line=true"));
    match read {
        Ok(l) => l.kind,
        Err(e) => format!("誤り: {e}"),
    }
}

/// 表の、番号を 4 で割った余りが `part` の行（並べて流すため）
fn table(part: usize) {
    let answers: Vec<&str> = include_str!("data/linear_rules.tsv").lines().filter(|l| !l.is_empty() && !l.starts_with('#')).collect();
    let rows: Vec<&str> = include_str!("data/linear_rules.txt").lines().filter(|l| !l.is_empty()).collect();
    assert_eq!(answers.len(), rows.len());
    let mut bad = Vec::new();
    for (k, (a, r)) in answers.iter().zip(&rows).enumerate().filter(|(k, _)| k % 4 == part) {
        let mut a = a.split('\t');
        let (want, latex) = (a.next().unwrap(), a.next().unwrap());
        let got = kind(&r.split(" ; ").collect::<Vec<_>>());
        let fine = match want {
            "真" => got.contains("（真）"),
            "偽" => got.contains("（偽）"),
            // 真とも偽とも言わない行
            _ => !got.contains("（真）") && !got.contains("（偽）"),
        };
        if !fine {
            bad.push(format!("{}: {latex}\n    {want} のはずが {got}", k + 1));
        }
    }
    assert!(bad.is_empty(), "{} 行が違う:\n{}", bad.len(), bad.join("\n"));
}

#[test]
fn rows_1() {
    table(0);
}

#[test]
fn rows_2() {
    table(1);
}

#[test]
fn rows_3() {
    table(2);
}

#[test]
fn rows_4() {
    table(3);
}
