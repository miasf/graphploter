//! サンプルの説明が言っている数・式を、エンジンの答えで見張る（検算 sv1。2026-12-28）。
//! 直した間違い（ブリーザーの係数 $\frac34$、ディリクレ分布の係数 360、4 つの所を歩く連鎖の固有値 $\frac35$、ニュートン法の往復など）と、
//! 正しかった主張を、少しだけ違う主張との対で並べる。
//!
//! `data/sample_facts.tsv`: 答え <TAB> 行（` ; ` 区切り。最後が調べる行、`$n=3` はスライダー）。
//! 答え: 真・偽／`文` 種類の文に入る字／`非` 種類の文に入ってはいけない字

#[allow(dead_code)]
#[path = "common/sets.rs"]
mod sets;

use sets::Sets;

const TABLE: &str = include_str!("data/sample_facts.tsv");
/// 同じ主張を、短い書き方・教科書の定義のまま・名前や数を変えた例の 3 通りで書いた表（読み方は同じ）
const WAYS: &str = include_str!("data/sample_facts_ways.tsv");
/// 曲線と曲面・論理と集合・代数と数論・線型代数・離散の説明が言っていること（検算 sv2。読み方は同じ）
const SETS: &str = include_str!("data/sample_facts_sets.tsv");

fn wrong(want: &str, line: &str) -> Option<String> {
    let mut rows: Vec<&str> = line.split(" ; ").collect();
    let row = rows.pop().unwrap();
    let mut s = Sets::new().set("line=true");
    for r in rows {
        s = match r.strip_prefix('$').and_then(|r| r.split_once('=')) {
            Some((n, v)) => s.slider(n, v.parse().unwrap()),
            None => s.def(r),
        };
    }
    let kind = match s.read(row) {
        Ok(k) => k,
        Err(e) => return Some(format!("誤り: {e}")),
    };
    let ok = match want {
        "真" => kind.starts_with("成り立つ（真）"),
        "偽" => kind.starts_with("成り立たない（偽）"),
        w => match (w.strip_prefix('文'), w.strip_prefix('非')) {
            (Some(w), _) => kind.contains(w),
            (_, Some(w)) => !kind.contains(w),
            _ => panic!("答えの書き方が違う: {w}"),
        },
    };
    (!ok).then_some(kind)
}

fn all_right(table: &str, least: (usize, usize)) {
    graph_core::mesh::set_fixed_timing(true);
    let rows: Vec<(&str, &str)> = table.lines().filter(|l| !l.is_empty() && !l.starts_with('#')).map(|l| l.split_once('\t').unwrap()).collect();
    let (yes, no) = (rows.iter().filter(|r| r.0 == "真").count(), rows.iter().filter(|r| r.0 == "偽").count());
    assert!(yes >= least.0 && no >= least.1, "正しい主張 {yes}・間違った主張 {no}");
    let bad: Vec<String> = rows.iter().filter_map(|(w, l)| wrong(w, l).map(|k| format!("{l}\n    答え {w}、出たもの {k}"))).collect();
    assert!(bad.is_empty(), "{} 行のうち {} 行が違う:\n{}", rows.len(), bad.len(), bad.join("\n"));
}

#[test]
fn facts_told_in_sample_notes() {
    all_right(TABLE, (25, 20));
}

#[test]
fn the_same_facts_written_three_ways() {
    all_right(WAYS, (60, 60));
}

#[test]
fn facts_of_sets_numbers_and_matrices() {
    all_right(SETS, (35, 35));
}
