//! 計算時間の計測（ベンチマークと、画面側の内訳の表示に使う）と、止まらない守りの器（作業の切れ目。後半）。
//!
//! 式の計算（`eval` の命令列の実行）にかかった時間と点の数を、スレッドごとに足し合わせておく。
//! メッシュを作る関数は `reset` してから呼び、終わったら `take` で取り出す。

use std::any::Any;
use std::cell::{Cell, RefCell};

#[cfg(all(target_arch = "wasm32", target_os = "unknown"))]
mod clock {
    use wasm_bindgen::prelude::*;

    #[wasm_bindgen]
    extern "C" {
        // Worker でも画面でも使える `self.performance.now()`
        #[wasm_bindgen(js_namespace = performance, js_name = now)]
        fn performance_now() -> f64;
    }

    pub fn now_ms() -> f64 {
        performance_now()
    }
}

#[cfg(not(all(target_arch = "wasm32", target_os = "unknown")))]
mod clock {
    use std::sync::OnceLock;
    use std::time::Instant;

    static START: OnceLock<Instant> = OnceLock::new();

    pub fn now_ms() -> f64 {
        START.get_or_init(Instant::now).elapsed().as_secs_f64() * 1e3
    }
}

thread_local! {
    /// テストの時計: (今まで進めた時間, 1 回見るごとに進む時間)
    static STEPS: Cell<Option<(f64, f64)>> = const { Cell::new(None) };
}

/// 今の時刻（ミリ秒。差だけに意味がある）
pub fn now_ms() -> f64 {
    match STEPS.with(Cell::get) {
        None => clock::now_ms(),
        Some((at, step)) => {
            STEPS.with(|s| s.set(Some((at + step, step))));
            at + step
        }
    }
}

/// テストの時計で動いているか（[`with_test_clock`]）
pub(crate) fn on_test_clock() -> bool {
    STEPS.with(Cell::get).is_some()
}

/// 時計を、見るたびに `step` ミリ秒進むものにして `f` を動かす（テスト用）。どの時間の守りも、機械の速さ・混み具合によらず同じ所で切れる。
/// 間は `mesh::set_fixed_timing`（時間で変えない）を外す
#[doc(hidden)]
pub fn with_test_clock<T>(step: f64, f: impl FnOnce() -> T) -> T {
    struct Back(Option<(f64, f64)>);
    impl Drop for Back {
        fn drop(&mut self) {
            STEPS.with(|s| s.set(self.0));
        }
    }
    let _back = Back(STEPS.with(|s| s.replace(Some((clock::now_ms(), step)))));
    f()
}

thread_local! {
    /// 判定が時間の守りで切れた回数（スレッドごと。増えるだけ）
    static CUTS: Cell<u64> = const { Cell::new(0) };
}

/// 判定が時間の守りで切れたと覚える（切れたのに、別の道の誤りをそのまま答えにしないため。[`crate::views::hurried`]）
pub(crate) fn note_cut() {
    CUTS.with(|c| c.set(c.get() + 1));
}

/// 今までに時間の守りで切れた回数。前後で比べて使う
pub(crate) fn cuts() -> u64 {
    CUTS.with(Cell::get)
}

thread_local! {
    static EVAL_MS: Cell<f64> = const { Cell::new(0.0) };
    static POINTS: Cell<f64> = const { Cell::new(0.0) };
}

/// 式の計算 1 回分（`points` 個の点で `ms` ミリ秒）を記録する
pub(crate) fn record_eval(ms: f64, points: usize) {
    EVAL_MS.with(|c| c.set(c.get() + ms));
    POINTS.with(|c| c.set(c.get() + points as f64));
}

/// 記録を 0 に戻す
pub fn reset() {
    EVAL_MS.with(|c| c.set(0.0));
    POINTS.with(|c| c.set(0.0));
}

/// `reset` してからの (式の計算の時間 [ms], 計算した点の数) を取り出して、0 に戻す
pub fn take() -> (f64, f64) {
    let r = (EVAL_MS.with(|c| c.get()), POINTS.with(|c| c.get()));
    reset();
    r
}

// ---------------------------------------------------------------------------
// 止まらない守りの器（docs/plan-bugfix.md の 2.3。BF16 が作り、BF17・BF18 も使う）
//
// 利用者の設定に上限を付けない代わりに、終わりの無い仕事は 1 回の頼みの持ち時間（作業の切れ目）で区切る。
// 使い方:
// 1. 頼みの入口（`plot`）が [`begin_slice`] を呼ぶ（戻り値を持っている間が 1 回の頼み）。入口の外（`eval_constant`・テスト）では区切らない
// 2. 仕事は、式とパラメータの値から作った鍵で [`resume`] を呼び、`Resumed::Continue` なら覚えた所から（初めてなら最初から）進める。
//    始めに [`job`] を取り、1 区切り（篩の 1 区間・項の 2¹⁶ 個・図形 1 つ）ごとに [`Job::out_of_time`] を見て、時間を過ぎたら
//    [`save`]（`done = false`）して、途中の値を返す。
//    最後まで行ったら [`save`]（`done = true`）。1 回の頼みでは、少なくとも 1 区切りは進める（同じ頼みの中の 2 つ目の仕事も止まらない）
// 3. 途中で返すときは [`note_unfinished`] で知らせ（「k ≤ 3.2×10⁹ まで」）、値の説明にも「途中の値（k ≤ 3.2×10⁹ まで）」と書く
//    （途中の値を答えのように出さない）。`plot` の返り値の `MeshResult::unfinished()` が空でなければ、画面は説明に「· 計算中」、
//    値に「（途中）」を足し、同じ頼みをすぐもう一度出す
// 4. `mesh::set_fixed_timing(true)` の間は区切らない（今までどおり最後まで）
// ---------------------------------------------------------------------------

/// 作業の切れ目の既定 [ms]
pub const DEFAULT_WORK_SLICE_MS: f64 = 250.0;

/// 覚えておく仕事の数（古いものから忘れる）
const RESUME_SLOTS: usize = 16;

/// 覚えた仕事の状態
struct Stored {
    key: String,
    state: Box<dyn Any>,
    done: bool,
    /// 最後に進めた頼みの番号
    slice: u64,
}

thread_local! {
    /// 今の頼みで、値の決まらないまま止めた計算があるか（[`pause`]）
    static PAUSED: Cell<bool> = const { Cell::new(false) };
    static WORK_SLICE_MS: Cell<f64> = const { Cell::new(DEFAULT_WORK_SLICE_MS) };
    /// 今の頼みの (番号, 締め切りの時刻 [ms])
    static SLICE: Cell<Option<(u64, f64)>> = const { Cell::new(None) };
    static SLICE_COUNT: Cell<u64> = const { Cell::new(0) };
    static UNFINISHED: RefCell<Vec<String>> = const { RefCell::new(Vec::new()) };
    /// 新しいものが後ろ
    static RESUME: RefCell<Vec<Stored>> = const { RefCell::new(Vec::new()) };
    /// 試しの計算（[`trial`]）の間の仕事の状態。ほかの行の仕事を押し出さないように、別に覚える
    static TRIALS: RefCell<Vec<Stored>> = const { RefCell::new(Vec::new()) };
    static IN_TRIAL: Cell<bool> = const { Cell::new(false) };
}

/// 1 回の頼みで使ってよい時間 [ms] を決める（利用者の機械に合わせる設定。正でない・NaN は既定に戻す）
pub fn set_work_slice(ms: f64) {
    WORK_SLICE_MS.with(|w| w.set(if ms > 0.0 { ms } else { DEFAULT_WORK_SLICE_MS }));
}

/// 1 回の頼みで使ってよい時間 [ms]
pub fn work_slice() -> f64 {
    WORK_SLICE_MS.with(Cell::get)
}

/// 1 回の頼み（[`begin_slice`] の戻り値。捨てると前の状態に戻る）
pub struct Slice {
    prev: Option<(u64, f64)>,
}

impl Drop for Slice {
    fn drop(&mut self) {
        SLICE.with(|s| s.set(self.prev));
    }
}

/// 1 回の頼みを始める: 締め切りを今 + [`work_slice`] にして、知らせを空にする。入れ子にしたら外側の締め切りと番号を使う
pub fn begin_slice() -> Slice {
    let prev = SLICE.with(Cell::get);
    if prev.is_none() {
        let id = SLICE_COUNT.with(|c| {
            c.set(c.get() + 1);
            c.get()
        });
        SLICE.with(|s| s.set(Some((id, now_ms() + work_slice()))));
        UNFINISHED.with(|u| u.borrow_mut().clear());
        PAUSED.with(|p| p.set(false));
    }
    Slice { prev }
}

/// 1 回の頼みが、これだけ [ms] かかっても終わらなければ、その行をあきらめて理由を書く（最後の守り）。
/// ふだんの仕事は [`work_slice`] ごとに区切って続きから進むので、ここまで来るのは、区切れない段（式を開く・論理を調べる・入れ子の積分）が
/// とても大きい数・とても多い組み合わせに当たったとき。これが無いと、行が「計算中」のまま、同じ計算担当のほかの行も待ち続ける
pub const OVERTIME_MS: f64 = 30_000.0;

/// [`overtime`] でやめた行に出す文
pub const OVERTIME: &str = "計算に時間がかかりすぎるので、途中で止めました（数を小さくするか、式を分けてください）";

/// 今の頼みが長すぎるか。頼みの外・`set_fixed_timing(true)`・テストの時計（1 回見ると 1000 秒進むものもある）ではいつも false
pub fn overtime() -> bool {
    !crate::mesh::fixed_timing() && !on_test_clock() && SLICE.with(Cell::get).is_some_and(|(_, end)| now_ms() - (end - work_slice()) > OVERTIME_MS)
}

/// [`overtime`] を、何万回も通る所から見る版（時計は 256 回に 1 回だけ見る）
pub(crate) fn overtime_now_and_then() -> bool {
    thread_local! {
        static CALLS: Cell<u32> = const { Cell::new(0) };
    }
    let n = CALLS.with(|c| {
        c.set(c.get().wrapping_add(1));
        c.get()
    });
    n % 256 == 0 && overtime()
}

/// 今の頼みの番号（区切らないとき: 頼みの外・`set_fixed_timing(true)` は None）
fn slice_id() -> Option<u64> {
    if crate::mesh::fixed_timing() {
        return None;
    }
    SLICE.with(Cell::get).map(|(id, _)| id)
}

/// 今の頼みの番号。区切らない頼み（`set_fixed_timing(true)`）でも番号はある。頼みの外では None。1 回の頼みの中だけ覚える答えの鍵に使う
pub(crate) fn request_number() -> Option<u64> {
    SLICE.with(Cell::get).map(|(id, _)| id)
}

/// 今の頼みの番号（区切らないときは None）。同じ頼みの中で同じ仕事を何度も呼ぶもの（点ごとの累積の命令。BF17）が、
/// 頼みが変わったかを見るのに使う
pub(crate) fn current_slice() -> Option<u64> {
    slice_id()
}

/// 仕事 1 つの区切り（[`job`]）
pub struct Job {
    /// 締め切りの時刻 [ms]（区切らないときは ∞）
    deadline: f64,
}

/// 仕事を始める: 締め切りは頼みの締め切りか、頼みの始めからこの仕事までにかかった時間と同じだけ先の、遅いほう
/// （前の段（式の展開・要素ごとの式の命令列）が持ち時間を使い切っていても、1 回の頼みの半分以上は仕事を進める。
/// 進めないと、続きの頼みが前の段をくり返すだけになる）
/// 延ばすのは区切りの 1000 倍まで（ふだんの 250 ms では届かない。区切りをとても小さくしたテストが、機械がよそに取られた間の分だけ
/// 1 回で終わりまで進んで落ちた。2026-12-25 の CI）
pub fn job() -> Job {
    let deadline = match SLICE.with(Cell::get) {
        Some((_, end)) if !crate::mesh::fixed_timing() => {
            let now = now_ms();
            let begin = end - work_slice();
            end.max(now + (now - begin).min(1e3 * work_slice()))
        }
        _ => f64::INFINITY,
    };
    Job { deadline }
}

/// [`job`] の締め切りを、少なくとも今から区切りの `times` 倍まで延ばしたもの（途中の図を出せず、頼み直す手間の大きい仕事）
pub fn job_of(times: f64) -> Job {
    Job { deadline: job().deadline.max(now_ms() + times * work_slice()) }
}

impl Job {
    /// この仕事の締め切りを過ぎたか（区切らないときはいつも false）
    pub fn out_of_time(&self) -> bool {
        self.deadline.is_finite() && now_ms() >= self.deadline
    }
}

/// 途中で返したことを知らせる（「k ≤ 3.2×10⁹ まで」。同じ文は 1 回）
pub fn note_unfinished(what: &str) {
    UNFINISHED.with(|u| {
        let mut u = u.borrow_mut();
        if !u.iter().any(|x| x == what) {
            u.push(what.to_string());
        }
    });
}

/// 式の中の値 1 つ（漸化式の遠い項・多重の和）が、時間の中で終わらなかった。途中の値は答えに使えない（真偽・図が変わる）ので、
/// 仮の値を返して先を続け、頼みの入口（`plot`）が、この頼みの図を捨てて「計算中」だけを返す。続きは [`resume`] で進める
pub(crate) fn pause(what: &str) -> crate::parser::Expr {
    note_unfinished(what);
    PAUSED.with(|p| p.set(true));
    crate::parser::Expr::Num(f64::NAN)
}

/// 今の頼みで [`pause`] したか。この頼みの図は使われないので、図を作る側は残りの仕事をやめてよい
pub(crate) fn is_paused() -> bool {
    PAUSED.with(Cell::get)
}

/// 今の頼みの全部の入力の指紋（[`request_key`] の、呼んだ回数を付けないもの）
pub(crate) fn request() -> Option<String> {
    REQUEST_KEY.with(|k| k.borrow().clone())
}

/// 今の頼みで [`pause`] したか（読むと消える）
pub(crate) fn take_paused() -> bool {
    PAUSED.with(|p| p.replace(false))
}

/// 今の頼みで途中で返した知らせ（「、」でつなぐ。空なら全部終わった）。取り出すと空になる
pub fn take_unfinished() -> String {
    UNFINISHED.with(|u| std::mem::take(&mut *u.borrow_mut())).join("、")
}

/// 覚えた仕事の続き（[`resume`]）
pub enum Resumed<S> {
    /// 前の頼みで最後まで終わった（覚えた結果）
    Done(S),
    /// この頼みの中ですでに進めた（同じ頼みで同じ仕事をもう一度呼んだ）: 進めずに、覚えた途中の状態を使う
    Paused(S),
    /// 続きから進める（初めてなら None）
    Continue(Option<S>),
}

/// 状態を覚える所（試しの計算の間は別の所）
fn stored<T>(f: impl FnOnce(&mut Vec<Stored>) -> T) -> T {
    let place = if IN_TRIAL.with(Cell::get) { &TRIALS } else { &RESUME };
    place.with(|r| f(&mut r.borrow_mut()))
}

/// [`resume`] の、型によらない所（型ごとの写しを小さくする）
fn take_stored(key: &str) -> Option<Stored> {
    stored(|r| r.iter().position(|s| s.key == key).map(|at| r.remove(at)))
}

/// [`save`] の、型によらない所
fn put_stored(new: Stored) {
    stored(|r| {
        r.retain(|s| s.key != new.key);
        if r.len() >= RESUME_SLOTS {
            r.remove(0);
        }
        r.push(new);
    });
}

/// 値を何度も入れ替えて試す計算（分割の幅を縮める極限）の 1 回分。途中で区切られたら真も返し（値は途中のもの。使わない）、
/// 次の頼みで同じ計算をもう一度呼べば続きから進む。途中の知らせ（[`note_unfinished`]）は、この行の知らせにしない
pub(crate) fn trial<T>(f: impl FnOnce() -> T) -> (T, bool) {
    let before = UNFINISHED.with(|u| std::mem::take(&mut *u.borrow_mut()));
    let outer = IN_TRIAL.with(|t| t.replace(true));
    let out = f();
    IN_TRIAL.with(|t| t.set(outer));
    let paused = UNFINISHED.with(|u| std::mem::replace(&mut *u.borrow_mut(), before));
    (out, !paused.is_empty())
}

/// 時間で区切らずに、最後まで計算する（式の中の極限の値。途中の値を答えにしないため）
pub(crate) fn whole<T>(f: impl FnOnce() -> T) -> T {
    let slice = SLICE.with(|s| s.replace(None));
    let out = f();
    SLICE.with(|s| s.set(slice));
    out
}

/// 鍵 `key`（式とパラメータの値から作る）の仕事の覚えた状態を取り出す（覚えた所からは消える。使い終わったら [`save`] で戻す）。
/// 型が違うものは無いものとする
pub fn resume<S: 'static>(key: &str) -> Resumed<S> {
    let now = slice_id();
    let Some(stored) = take_stored(key) else { return Resumed::Continue(None) };
    let (done, slice) = (stored.done, stored.slice);
    match stored.state.downcast::<S>() {
        Err(_) => Resumed::Continue(None),
        Ok(s) if done => Resumed::Done(*s),
        Ok(s) if now.is_some() && now == Some(slice) => Resumed::Paused(*s),
        Ok(s) => Resumed::Continue(Some(*s)),
    }
}

/// 仕事の状態を覚える（`done` なら最後まで終わった結果）。区切らないとき（頼みの外・`set_fixed_timing(true)`）の途中の状態は覚えない
pub fn save<S: 'static>(key: &str, state: S, done: bool) {
    let slice = slice_id();
    if !done && slice.is_none() {
        return;
    }
    put_stored(Stored { key: key.to_string(), state: Box::new(state), done, slice: slice.unwrap_or(0) });
}

/// 覚えた仕事を全部忘れる（テスト用）
#[doc(hidden)]
pub fn forget_all() {
    RESUME.with(|r| r.borrow_mut().clear());
    TRIALS.with(|r| r.borrow_mut().clear());
}

/// 途中の値の説明に使う数（「3.2×10⁹」。10⁶ 未満はそのまま「123,456」）
pub fn count_text(n: f64) -> String {
    if !n.is_finite() {
        return n.to_string();
    }
    if n.abs() < 1e6 {
        let s = format!("{}", n.abs() as u64);
        let mut out = String::new();
        for (i, c) in s.chars().enumerate() {
            if i > 0 && (s.len() - i) % 3 == 0 {
                out.push(',');
            }
            out.push(c);
        }
        return if n < 0.0 { format!("−{out}") } else { out };
    }
    let e = n.abs().log10().floor() as i32;
    let mut m = n / 10f64.powi(e);
    let mut e = e;
    if format!("{:.1}", m.abs()) == "10.0" {
        m /= 10.0;
        e += 1;
    }
    const SUP: [char; 10] = ['⁰', '¹', '²', '³', '⁴', '⁵', '⁶', '⁷', '⁸', '⁹'];
    let exp: String = e.to_string().chars().map(|c| SUP[c.to_digit(10).unwrap_or(0) as usize]).collect();
    let m = format!("{m:.1}").replace('-', "−");
    format!("{m}×10{exp}")
}

/// 値の並びの指紋（16 桁の 16 進。`Debug` の文字を順に混ぜる。大きなリストでも長い文字列を作らない）。鍵に使う
///
/// 仕事の量を超えて行を断るたびに、世代（[`crate::effort::age`]）が進んで指紋が変わる: 途中で切れた計算の「決まらなかった」を、次の行が使わない
pub fn digest(parts: &[&dyn std::fmt::Debug]) -> String {
    match crate::effort::age() {
        0 => format!("{:016x}", fingerprint(parts)),
        age => format!("{:016x}", fingerprint(&[&age, &fingerprint(parts)])),
    }
}

/// 値の並びの指紋。[`digest`] の、世代を混ぜないもの
pub(crate) fn fingerprint(parts: &[&dyn std::fmt::Debug]) -> u64 {
    use std::hash::Hasher;
    struct Feed(std::collections::hash_map::DefaultHasher);
    impl std::fmt::Write for Feed {
        fn write_str(&mut self, s: &str) -> std::fmt::Result {
            self.0.write(s.as_bytes());
            Ok(())
        }
    }
    let mut f = Feed(std::collections::hash_map::DefaultHasher::new());
    for p in parts {
        let _ = std::fmt::write(&mut f, format_args!("{p:?}\u{1}"));
    }
    f.0.finish()
}

thread_local! {
    /// 今の頼みの全部の入力（式・定義・範囲・細かさ・パラメータ・回転など）の指紋（[`set_request_key`]）
    static REQUEST_KEY: RefCell<Option<String>> = const { RefCell::new(None) };
    /// [`request_key`] を呼んだ回数（[`set_request_key`] で 0 に戻す）
    static REQUEST_SERIAL: Cell<u64> = const { Cell::new(0) };
}

/// 今の頼みの全部の入力の指紋を決める（`plot` の入口。図を作る途中の状態の鍵に使う: 同じ頼みをもう一度出したときだけ続きから）
pub fn set_request_key(key: Option<String>) -> Option<String> {
    REQUEST_SERIAL.with(|c| c.set(0));
    REQUEST_KEY.with(|k| std::mem::replace(&mut *k.borrow_mut(), key))
}

/// 今の頼みの全部の入力の指紋に、この頼みの中で何番目に呼んだかを足したもの（頼みの外なら None）。
/// 同じ頼みは同じ順に呼ぶので、続きの頼みでも同じ鍵になる（1 つの頼みで図形のまとまりを 2 つ作っても混ざらない）
pub fn request_key() -> Option<String> {
    let k = REQUEST_KEY.with(|k| k.borrow().clone())?;
    let n = REQUEST_SERIAL.with(|c| {
        c.set(c.get() + 1);
        c.get()
    });
    Some(format!("{k}#{n}"))
}
