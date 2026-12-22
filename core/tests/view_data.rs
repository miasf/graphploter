//! 点の並びへの当てはめと、点から作る図形（文書 25 の FV2）のテスト。中身は `core/src/views/data.rs`、計算の芯のテストは `core/fieldnum/`。
//! 書き方の見本は `core/tests/view_probe.rs`、図を文の並びで書く道具 `Sheet` は `core/tests/common/view.rs`。流すのは
//! `cd core && cargo nextest run --cargo-profile fasttest -E 'binary(view_data)' < /dev/null`
#[path = "common/view.rs"]
mod view;
