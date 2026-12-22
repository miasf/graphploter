//! 偏微分方程式の時間発展（1 次元）（文書 25 の FV3）のテスト。中身は `core/src/views/evolve.rs`、計算の芯のテストは `core/fieldnum/`。
//! 書き方の見本は `core/tests/view_probe.rs`、図を文の並びで書く道具 `Sheet` は `core/tests/common/view.rs`。流すのは
//! `cd core && cargo nextest run --cargo-profile fasttest -E 'binary(view_evolve)' < /dev/null`
#[path = "common/view.rs"]
mod view;
