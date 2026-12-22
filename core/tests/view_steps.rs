//! 点の歩みと、関数の列（文書 25 の FV4）のテスト。中身は `core/src/views/steps.rs`、計算の芯のテストは `core/fieldnum/`。
//! 書き方の見本は `core/tests/view_probe.rs`、図を文の並びで書く道具 `Sheet` は `core/tests/common/view.rs`。流すのは
//! `cd core && cargo nextest run --cargo-profile fasttest -E 'binary(view_steps)' < /dev/null`
#[path = "common/view.rs"]
mod view;
