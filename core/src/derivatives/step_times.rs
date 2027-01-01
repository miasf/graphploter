//! 行を答えに替える段（[`super::ahead`]）の、段ごとの時間（開発用。画面には出さない）。
//!
//! [`timed`] の中で読んだ行だけ測る。ふだんは印を 1 つ見るだけで、時計も見ない（wasm では時計が無いので、測るのは手元の道具だけ）。
//! 表とサンプルの全部の行で測る道具は `core/examples/step_times.rs`

use std::cell::{Cell, RefCell};
use std::time::{Duration, Instant};

/// 1 つの段の、1 回の呼び出し
#[derive(Clone, Debug)]
pub struct StepTime {
    /// 段の並びの名前（`FIRST`・`BEFORE`・`CLAIMS`・`STEPS`・`LATER`）と、その中の番号
    pub list: &'static str,
    pub at: usize,
    /// 中で呼ばれたほかの段を除いた時間
    pub own: Duration,
    /// 答えたか、行を書き直したか
    pub answered: bool,
}

thread_local! {
    static ON: Cell<bool> = const { Cell::new(false) };
    static SEEN: RefCell<Vec<StepTime>> = const { RefCell::new(Vec::new()) };
    /// 今の段の中で呼ばれた、ほかの段の時間の合計
    static INNER: Cell<Duration> = const { Cell::new(Duration::ZERO) };
}

/// `f` の中で呼ばれた段の時間
pub fn timed<T>(f: impl FnOnce() -> T) -> (T, Vec<StepTime>) {
    ON.set(true);
    let out = f();
    ON.set(false);
    (out, SEEN.take())
}

/// 測っているときだけ、段の 1 回の呼び出し `f` の時間を覚える
pub(super) fn step<T, E>(list: &'static str, at: usize, f: impl FnOnce() -> Result<Option<T>, E>) -> Result<Option<T>, E> {
    if !ON.get() {
        return f();
    }
    let outer = INNER.replace(Duration::ZERO);
    let t = Instant::now();
    let got = f();
    let whole = t.elapsed();
    let own = whole.saturating_sub(INNER.get());
    INNER.set(outer + whole);
    SEEN.with(|s| s.borrow_mut().push(StepTime { list, at, own, answered: !matches!(got, Ok(None)) }));
    got
}
