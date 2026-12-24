//! 文書 31 の LF2: 判定の芯の答え合わせ。`data/statements.tsv`（LaTeX の文と、手で決めた答え）と、その行を画面が計算エンジンの記法に直した
//! `data/statements.txt`（同じ順。web の `latexStatements.test.ts` が、今の変換と同じかを見る）。
//! 「決められない」も、ここでは落とす（前に答えられた文が答えられなくなったら気づけるように）
#[path = "common/sets.rs"]
mod sets;

#[test]
fn every_statement_gets_the_right_answer() {
    sets::check_table(include_str!("data/statements.tsv"), include_str!("data/statements.txt"));
}
