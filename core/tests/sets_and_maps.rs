//! 担当 kc4: 集合・論理・位相・写像・濃度の、教科書の書き方のままの行（∀ を省いた形・上の行を条件にした形・\to を「ならば」に使った形）の答え。
//!
//! 文の答えは `data/sets_and_maps.tsv`（番号・分野・行（LaTeX）・答え・理由）。`data/sets_and_maps.txt` は、その行を画面が計算エンジンの文に
//! 直したもの（同じ順。web の `latexSetsAndMaps.test.ts` が、今の変換と同じかを見る）。
//! 答えの `真?`・`偽?` は、まだ決められない行（反対の答えを言わないことだけを見る）
use graph_core::equation::{Plot, Space};
use graph_core::eval::Params;
use num_complex::Complex64;

const WIDE: [f64; 6] = [-30.0, 30.0, -30.0, 30.0, -30.0, 30.0];

/// 最後の行の答えの文と、図の注
fn answer(rows: &[&str], sliders: &[(&str, f64)]) -> String {
    graph_core::mesh::set_fixed_timing(true);
    let params: Params = sliders.iter().map(|(n, v)| (n.to_string(), Complex64::new(*v, 0.0))).collect();
    let (row, defs) = rows.split_last().unwrap();
    let mut own = [row.to_string()];
    let opened = graph_core::generic::install(&defs.join("\n"), &mut own, &params);
    if let Err(e) = &opened {
        return format!("誤り: {e}");
    }
    match graph_core::views::look(&own[0], &params, &Space::standard(), WIDE, true, "line=true") {
        Ok(l) => match &l.plot {
            Plot::Scene(s) => format!("{} ‖ {}", l.kind, s.notes.join(" / ")),
            _ => l.kind,
        },
        Err(e) => format!("誤り: {e}"),
    }
}

/// 表を分けて流す（1 つのテストが長くならないように）
fn table(part: usize) {
    const PARTS: usize = 6;
    let pick = |t: &'static str| t.lines().filter(|l| !l.is_empty() && !l.starts_with('#')).skip(part).step_by(PARTS).collect::<Vec<&str>>();
    let (want, rows) = (pick(include_str!("data/sets_and_maps.tsv")), pick(include_str!("data/sets_and_maps.txt")));
    assert_eq!(want.len(), rows.len(), "表と、直した行の数が違う");
    // 名前の表はスレッドごとなので、行ごとに新しいスレッドで読む（スタックも大きくする）
    let wrong: Vec<String> = want.iter().zip(rows).filter_map(|(w, line)| {
        let w: Vec<&str> = w.split('\t').collect();
        let got = std::thread::Builder::new().stack_size(64 << 20).spawn(move || answer(&line.split(" ; ").collect::<Vec<_>>(), &[])).unwrap().join().unwrap_or("落ちた".into());
        let (truth, open) = (w[3].starts_with('真'), w[3].ends_with('?'));
        let (own, other) = if truth { ("（真）", "（偽）") } else { ("（偽）", "（真）") };
        (got.contains(other) || !open && !got.contains(own)).then(|| format!("{} 番 {}\n    答え {}（{}）、判定 {got}", w[0], w[2], w[3], w[4]))
    }).collect();
    assert!(wrong.is_empty(), "{} 個が違う:\n{}", wrong.len(), wrong.join("\n"));
}

#[test]
fn rows_get_the_right_answer_1() {
    table(0);
}

#[test]
fn rows_get_the_right_answer_2() {
    table(1);
}

#[test]
fn rows_get_the_right_answer_3() {
    table(2);
}

#[test]
fn rows_get_the_right_answer_4() {
    table(3);
}

#[test]
fn rows_get_the_right_answer_5() {
    table(4);
}

#[test]
fn rows_get_the_right_answer_6() {
    table(5);
}
