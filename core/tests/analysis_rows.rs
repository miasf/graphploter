//! 数値解析・最適化・グラフ理論・情報の式を、教科書の書き方のまま入れた行の真偽（tests/data/analysis_rows.tsv）。
//! 表の欄: 番号・分野・LaTeX の行（`;;` でつなぐ。最後が調べる行）・答え（真・偽）。計算エンジンの文は analysis_rows.txt
//! （web/src/lib/analysisRows.test.ts が、今の変換と同じことを確かめる）

#[path = "common/view.rs"]
mod view;

use view::Sheet;

fn kind(rows: &str) -> String {
    graph_core::mesh::set_fixed_timing(true);
    let (sliders, rows): (Vec<&str>, Vec<&str>) = rows.split(" ; ").partition(|r| r.starts_with('$'));
    let mut sheet = Sheet::new(&rows).set("line", true);
    for s in sliders {
        let (n, v) = s[1..].split_once('=').unwrap();
        sheet = sheet.param(n, v.parse().unwrap());
    }
    sheet.read(rows.len() - 1).map_or_else(|e| format!("誤り: {e}"), |l| l.kind)
}

/// 表の、分野 `part` の行の答え
fn check(part: &str, least: usize) {
    let table = include_str!("data/analysis_rows.tsv").lines().filter(|l| !l.is_empty() && !l.starts_with('#'));
    let rows: Vec<&str> = include_str!("data/analysis_rows.txt").lines().collect();
    let (mut seen, mut bad) = (0, Vec::new());
    for (k, l) in table.enumerate() {
        let cells: Vec<&str> = l.split('\t').collect();
        if cells[1] != part {
            continue;
        }
        seen += 1;
        let got = kind(rows[k]);
        let truth = if got.contains("（偽）") || got.contains("恒等式としては偽") { "偽" } else if got.contains("（真）") { "真" } else { "？" };
        if truth != cells[3] {
            bad.push(format!("{} [{}] {}\n    {got}", cells[0], cells[3], rows[k]));
        }
    }
    assert!(seen >= least, "{part} の行が {seen} 個");
    assert!(bad.is_empty(), "{part}: {seen} 行のうち {} 行が違う\n{}", bad.len(), bad.join("\n"));
}

#[test]
fn numerical_analysis() {
    check("数値", 40);
}

#[test]
fn optimization() {
    check("最適", 40);
}

#[test]
fn graphs() {
    check("グラフ", 30);
}

#[test]
fn information() {
    check("情報", 40);
}

#[test]
fn computation() {
    check("計算", 60);
}

/// 決められない行を、真・偽と言わない
#[test]
fn says_so_when_it_cannot_decide() {
    for (rows, want) in [
        // 条件の行が無い分布の式
        ("@sum(i,1,n) p_(i) log ((p_(i))/(q_(i)))>=0", "条件 "),
        // 初めの項の無い漸化式
        ("T(n)=2T(((n)/(2)))+n ; T(n)=n @logbase(2) n", "誤り"),
        // 上の行の条件を、反例が満たすとは限らない
        ("f'(x)=0 ; @toward(h,0)f(x+h)=f(x)+O(h^(2))", "決められません"),
        ("AB=0 ; A⊕B=A+B", "決められません"),
        // 条件だけの行
        ("V-E+F=2", "条件"),
        ("f(n)=O(g(n))", "条件"),
    ] {
        let got = kind(rows);
        assert!(got.contains(want) && !got.contains("（真）") && !got.contains("（偽）"), "{rows}\n    {got}");
    }
    // 条件を満たす反例が見つかれば、偽（⌈log₂3⌉ = 2、⌊log₂3⌋ = 1。counterexamples.rs）
    let got = kind("n>=2 ; ceil( @logbase(2) n)= floor( @logbase(2) n)");
    assert!(got.starts_with("成り立たない（偽）") && got.contains("n = 3（左辺 2・右辺 1）"), "{got}");
}
