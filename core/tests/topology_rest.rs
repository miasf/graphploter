//! 担当 kc20: 連結・コンパクト・ハウスドルフ・可算の条件つきの文（textbook/spaces.rs）・集積点と、定理で決まる閉包（textbook/accumulation.rs）・
//! 商に落ちる演算（textbook/well_defined.rs）の、教科書の書き方のままの行。
//!
//! 表は `data/topology_rest.tsv`（番号・分野・行（LaTeX）・答え・理由）。`data/topology_rest.txt` は、その行を画面が計算エンジンの文に直したもの
//! （同じ順。web の `topologyRestRows.test.ts` が、今の変換と同じかを見る）。答えの `真?`・`偽?` は、反対の答えを言わないことだけを見る

#[path = "common/view.rs"]
mod view;

use view::Sheet;

fn kind(line: &str) -> String {
    graph_core::mesh::set_fixed_timing(true);
    let rows: Vec<&str> = line.split(" ; ").collect();
    let sheet = Sheet::new(&rows).set("line", true);
    // 画面と同じく、上の行から順に読む
    for k in 0..rows.len() - 1 {
        let _ = sheet.read(k);
    }
    sheet.read(rows.len() - 1).map_or_else(|e| format!("誤り: {e}"), |l| l.kind)
}

fn table(part: usize) {
    const PARTS: usize = 4;
    let (want, rows) = (include_str!("data/topology_rest.tsv"), include_str!("data/topology_rest.txt"));
    assert_eq!(want.lines().count(), rows.lines().count(), "表と、直した行の数が違う");
    let wrong: Vec<String> = want
        .lines()
        .zip(rows.lines())
        .skip(part)
        .step_by(PARTS)
        .filter_map(|(w, line)| {
            let w: Vec<&str> = w.split('\t').collect();
            // 名前の表はスレッドごとなので、行ごとに新しいスレッドで読む
            let got = std::thread::Builder::new().stack_size(64 << 20).spawn(move || kind(line)).unwrap().join().unwrap_or("落ちた".into());
            let (own, other) = if w[3].starts_with('真') { ("（真）", "（偽）") } else { ("（偽）", "（真）") };
            (got.contains(other) || !w[3].ends_with('?') && !got.contains(own)).then(|| format!("{} 番 {}\n    答え {}（{}）、判定 {got}", w[0], w[2], w[3], w[4]))
        })
        .collect();
    assert!(wrong.is_empty(), "{} 行が違う:\n{}", wrong.len(), wrong.join("\n"));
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

/// この段の言葉に似ていても、条件の足りない行・読めない条件のある行・次の行の条件のつもりの行には、真とも偽とも言わない
#[test]
fn open_rows_stay_open() {
    for row in [
        "A は連結",
        "K はコンパクト ; F⊂K ; F はコンパクト",
        "K はコンパクト ⇒K は閉集合",
        "A はコンパクト ∧B はコンパクト ⇒A∩B はコンパクト",
        "A は連結 ; A は凸集合 ; A^(°) は連結",
        "K はコンパクト ; A⊂B",
        "a∼b⇔a-b∈ℤ ; a∼b",
        "⦃m+n e∣m,n∈ℤ⦄ は閉集合",
    ] {
        let k = std::thread::Builder::new().stack_size(64 << 20).spawn(move || kind(row)).unwrap().join().unwrap();
        assert!(!k.contains("（真）") && !k.contains("（偽）"), "{row}: {k}");
    }
}
