//! 行を答えに替える段（[`super::ahead`]）を 1 つずつ単独で呼んで、段どうしの答えの食い違いを調べる（開発用。画面には出さない）。
//!
//! [`watch`] の中で読んだ行だけ、どの段が何と答えるかを覚える。ふだんは何もしない。表の全部の行で調べる道具は `core/examples/step_conflicts.rs`

use std::cell::RefCell;

use crate::textbook::{Read, Sheet};

type Step = fn(&str, &Sheet, &mut Vec<String>) -> Read;

/// 1 つの段の答え
#[derive(Clone, Debug, PartialEq)]
pub struct StepAnswer {
    /// 段の並びの名前（`FIRST`・`BEFORE`・`CLAIMS`・`STEPS`・`LATER`）と、その中の番号
    pub list: &'static str,
    pub at: usize,
    /// 段に渡した行の文
    pub row: String,
    /// 種類の文。誤りは「誤り: …」、答えでなく行の書き直しは「書き直し: …」
    pub kind: String,
    /// かかった時間（ミリ秒）
    pub ms: u128,
}

thread_local! {
    static SEEN: RefCell<Option<Vec<StepAnswer>>> = const { RefCell::new(None) };
    static OFF: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// 段を 1 つも使わずに `f` を動かす（段の後の、いつもの道の答えと比べるため）
pub fn without<T>(f: impl FnOnce() -> T) -> T {
    OFF.set(true);
    let out = f();
    OFF.set(false);
    out
}

/// [`without`] の中か
pub(super) fn off() -> bool {
    OFF.get()
}

/// `f` の中で読んだ行の、段ごとの答え
pub fn watch<T>(f: impl FnOnce() -> T) -> (T, Vec<StepAnswer>) {
    SEEN.with(|s| *s.borrow_mut() = Some(Vec::new()));
    let out = f();
    (out, SEEN.take().unwrap_or_default())
}

/// 調べているときだけ、`lists` の段を、`row` に 1 つずつ単独で掛ける。段が中で読むほかの文は数えない
pub(super) fn collect(row: &str, sheet: &Sheet, lists: &[(&'static str, &[Step])]) {
    let Some(mut seen) = SEEN.take() else { return };
    let used = super::USED.take();
    if !seen.iter().any(|a| a.row == row) {
        for (list, steps) in lists {
            for (at, step) in steps.iter().enumerate() {
                let t = std::time::Instant::now();
                let got = crate::textbook::letter_rows::aside(|| step(row, sheet, &mut Vec::new()));
                super::USED.take();
                let kind = match got {
                    Ok(None) => continue,
                    Ok(Some(new)) => super::answered(&new).map_or_else(|| format!("書き直し: {new}"), |a| a.kind),
                    Err(e) => format!("誤り: {e}"),
                };
                seen.push(StepAnswer { list, at, row: row.into(), kind, ms: t.elapsed().as_millis() });
            }
        }
    }
    super::USED.with(|u| u.replace(used));
    SEEN.with(|s| *s.borrow_mut() = Some(seen));
}
