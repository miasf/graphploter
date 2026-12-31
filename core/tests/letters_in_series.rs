//! 担当 ka1: 文字の入った級数・無限積・極限と、決めていない数列の重なった和の行が、正しい真偽で答えること。
//!
//! 文の答えは `data/letters_in_series.tsv`（番号・分野・行（LaTeX）・答え・理由）。`data/letters_in_series.txt` は、その行を画面が
//! 計算エンジンの文に直したもの（同じ順。web の `latexLettersInSeries.test.ts` が、今の変換と同じかを見る）。
//! 分野の終わりに「未決」とある行は、まだ決められない行（反対の答えを言わないことだけを見る）
use graph_core::equation::Space;
use graph_core::eval::Params;

fn answer(line: &str) -> String {
    graph_core::mesh::set_fixed_timing(true);
    let mut rows: Vec<&str> = line.split(" ; ").collect();
    let mut own = [rows.pop().expect("行").to_string()];
    let params = Params::new();
    let _defs = match graph_core::generic::install(&rows.join("\n"), &mut own, &params) {
        Ok(d) => d,
        Err(e) => return format!("誤り: {e}"),
    };
    match graph_core::views::look(&own[0], &params, &Space::standard(), [-30.0, 30.0, -30.0, 30.0, -30.0, 30.0], true, "line=true") {
        Ok(l) => l.kind,
        Err(e) => format!("誤り: {e}"),
    }
}

/// 名前の表はスレッドごとなので、行ごとに新しいスレッドで読む（スタックも大きくする）
fn alone(line: &'static str) -> String {
    std::thread::Builder::new().stack_size(64 << 20).spawn(move || answer(line)).unwrap().join().unwrap_or("落ちた".into())
}

/// 表を分けて流す（1 つのテストが長くならないように）
fn table(part: usize) {
    const PARTS: usize = 8;
    let pick = |t: &'static str| t.lines().filter(|l| !l.is_empty() && !l.starts_with('#')).skip(part).step_by(PARTS).collect::<Vec<&str>>();
    let (want, rows) = (pick(include_str!("data/letters_in_series.tsv")), pick(include_str!("data/letters_in_series.txt")));
    assert_eq!(want.len(), rows.len(), "表と、直した行の数が違う");
    let wrong: Vec<String> = want.iter().zip(rows).filter_map(|(w, line)| {
        let w: Vec<&str> = w.split('\t').collect();
        let got = alone(line);
        let other = if w[3] == "真" { "（偽）" } else { "（真）" };
        let open = w[1].ends_with("未決");
        (!open && !got.contains(&format!("（{}）", w[3])) || got.contains(other)).then(|| format!("{} 番 {}\n    答え {}（{}）、判定 {got}", w[0], w[2], w[3], w[4]))
    }).collect();
    assert!(wrong.is_empty(), "{} 個が違う:\n{}", wrong.len(), wrong.join("\n"));
}

#[test]
fn every_row_gets_the_right_answer_1() {
    table(0);
}

#[test]
fn every_row_gets_the_right_answer_2() {
    table(1);
}

#[test]
fn every_row_gets_the_right_answer_3() {
    table(2);
}

#[test]
fn every_row_gets_the_right_answer_4() {
    table(3);
}

#[test]
fn every_row_gets_the_right_answer_5() {
    table(4);
}

#[test]
fn every_row_gets_the_right_answer_6() {
    table(5);
}

#[test]
fn every_row_gets_the_right_answer_7() {
    table(6);
}

#[test]
fn every_row_gets_the_right_answer_8() {
    table(7);
}

/// 範囲を書かない級数は、示せた範囲を答えに書く
#[test]
fn the_answer_tells_the_range() {
    let got = alone("@sumset(n; n>=0) nCr(2n,n) x^(n)=((1)/(sqrt(1-4x)))");
    assert!(got.contains("（真）") && got.contains("|x| < 0.25"), "{got}");
    let got = alone("@sum(n,1,∞) ((1)/(n^(2)+a^(2)))=((pi )/(2a)) coth(pi a)-((1)/(2a^(2)))");
    assert!(got.contains("（真）") && got.contains("a > 0"), "{got}");
    let got = alone("ln @prod(k,1,n) a_(k)= @sum(k,1,n) ln a_(k)");
    assert!(got.contains("（真）") && got.contains("どの項も正"), "{got}");
}

/// 恒等式でない x だけの等式は、今までどおり x の方程式。番号を写す σ(k) は、σ と k の積と読まない
#[test]
fn equations_and_unknown_maps_are_not_called_false() {
    for row in ["@sumset(n; n>=0) nCr(2n,n) x^(n)=((1)/(sqrt(1-2x)))", "@sum(k,1,n) a_({sigma} (k))= @sum(k,1,n) a_(k)"] {
        let got = alone(row);
        assert!(!got.contains("（真）") && !got.contains("（偽）"), "{row}: {got}");
    }
}

/// 集合の列の上極限は、数の列の定義の式と取り違えない
#[test]
fn limits_of_sets_are_not_limits_of_numbers() {
    let got = alone("A_(n)=[0,1+((1)/(n))) ; @limsup(n,∞) A_(n)= @liminf(n,∞) A_(n)");
    assert!(got.contains("（真）"), "{got}");
    let got = alone("@limsup(n,∞) A_(n)= @liminf(n,∞) A_(n)");
    assert!(!got.contains("（真）") && !got.contains("（偽）"), "{got}");
    let got = alone("@limsup(n,∞) a_(n)= @liminf(n,∞) a_(n)");
    assert!(got.contains("（偽）") && got.contains("(−1)^n"), "{got}");
}
