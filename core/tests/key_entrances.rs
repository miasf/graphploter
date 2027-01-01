//! 担当 kc15: 2026-12-23 より後に足した記法・言葉の文の、数式キーボードの入れ口（`web/src/lib/keyMore.ts`）。
//! キーか長押しの候補で打った行が、正しい答え（手計算）になること。
//!
//! 表は `data/key_entrances.tsv`（番号・頁とキー・行（LaTeX）・答え・理由）。`data/key_entrances.txt` は、その行を画面が計算エンジンの文に直したもの
//! （同じ順。web の `keyEntrances.test.ts` が、今の変換と同じか・その行が書いてあるキーで打てるかを見る）
#[path = "common/sets.rs"]
mod sets;

/// 表を分けて流す（1 つのテストが長くならないように）
fn table(part: usize) {
    const PARTS: usize = 4;
    let pick = |t: &str| t.lines().filter(|l| !l.is_empty() && !l.starts_with('#')).skip(part).step_by(PARTS).collect::<Vec<_>>().join("\n");
    sets::check_table(&pick(include_str!("data/key_entrances.tsv")), &pick(include_str!("data/key_entrances.txt")));
}

#[test]
fn the_sphere_key_draws_its_picture() {
    let shown = sets::Sets::new().def("A=⦃z∣abs(z)=1⦄").set("line=true").read("A の球の図");
    assert!(format!("{shown:?}").starts_with("Ok"), "{shown:?}");
    // 決めていない名前では、描けたことにしない
    let unknown = sets::Sets::new().set("line=true").read("Q の球の図");
    assert!(format!("{unknown:?}").starts_with("Err"), "{unknown:?}");
}

#[test]
fn every_key_gives_the_right_answer_1() {
    table(0);
}

#[test]
fn every_key_gives_the_right_answer_2() {
    table(1);
}

#[test]
fn every_key_gives_the_right_answer_3() {
    table(2);
}

#[test]
fn every_key_gives_the_right_answer_4() {
    table(3);
}
