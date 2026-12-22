//! 升目に並べた数と、整数の点の等式（文書 25 の FV5）のテスト。中身は `core/src/views/table.rs`、計算の芯のテストは `core/fieldnum/`。
//! 書き方の見本は `core/tests/view_probe.rs`、図を文の並びで書く道具 `Sheet` は `core/tests/common/view.rs`。流すのは
//! `cd core && cargo nextest run --cargo-profile fasttest -E 'binary(view_table)' < /dev/null`
#[path = "common/view.rs"]
mod view;
