//! 1 行を読む仕事の量の守り（全部の段に共通の 1 つの数え方）。
//!
//! 行は、たくさんの段が順に・何通りもの読み方で調べる。段の 1 つずつに上限を付けても、読み方の数だけ掛け合わさって終わらない行が残る。
//! そこで、どの段も通る土台（字句に切る・式を展開する・多項式を掛ける・論理の文を組み立てる・式を数にする）で仕事の量を数え、
//! 1 回の読み（[`within`]）で [`MOST`] を超えたら、土台がどれも誤り（か値なし）を返す。上の段は残りをすぐに終えるので、行は理由を書いて断れる。
//!
//! 数えるのは時計でなく量なので、機械の速さ・混み具合によらず、いつも同じ行で止まる。
//!
//! - 利用者の点の数・分割の数・範囲の設定には、上限を付けない: [`within`] の外（図を作る計算）と、見方の標本（[`samples`]）では数えない。読みの中の長い和は、
//!   1 回の頼みの持ち時間（[`crate::timing::job`]）で区切って続きから進むので、1 回分の量はここの上限よりずっと少ない
//! - 超えた読みの答えは、途中で切れたものなので使わない。[`within`] の出口がいつも誤りに替える
//! - 超えた後に段が覚えた「決まらなかった」は、次の行で使わない: 覚えた答えの鍵（[`crate::timing::digest`]）に [`age`] を混ぜてあり、
//!   断るたびに番号が進む。鍵が文のままの覚え書きは、超えた後（[`over`]）には書かない
//! - 断った行は覚えておき、2 回目も断る（1 回目に覚えた途中の結果で 2 回目だけ答えが出ると、同じ行の答えが変わる）

use std::cell::{Cell, RefCell};

/// 1 回の読みの仕事の量（1 がおよそ 1 万分の 1 ミリ秒。答えの表の 2 万 9 千行とサンプルの行で、いちばん重い行が入る大きさ）
pub const MOST: u64 = 140_000_000;

/// 断る行に出す文
pub const TOO_BIG: &str = "計算が大きすぎます。答えは決められません（数・べき・入れ子を小さくするか、途中の式に名前を付けて行を分けてください）";

thread_local! {
    /// 数えている読みの、ここまでの量。None は数えていない
    static SPENT: Cell<Option<u64>> = const { Cell::new(None) };
    static LIMIT: Cell<u64> = const { Cell::new(MOST) };
    static AGE: Cell<u64> = const { Cell::new(0) };
    /// 終わった読みの量の合計（調べるため）
    static TOTAL: Cell<u64> = const { Cell::new(0) };
    /// 点の値の計算を数えない間（[`samples`]）
    static SAMPLING: Cell<bool> = const { Cell::new(false) };
    /// 断った行（新しいものが後ろ）
    static REFUSED: RefCell<Vec<u64>> = const { RefCell::new(Vec::new()) };
}

/// 覚えておく、断った行の数
const KEPT: usize = 256;

/// 仕事を `n` だけ数える
#[inline]
pub(crate) fn charge(n: u64) {
    SPENT.with(|s| {
        if let Some(v) = s.get() {
            let new = v.saturating_add(n);
            s.set(Some(new));
            let most = LIMIT.with(Cell::get);
            if v <= most && new > most {
                // 時間の守りで切れたときと同じに: 段は、この後の「決まらなかった」を覚えない
                crate::timing::note_cut();
            }
        }
    });
}

/// 点の値の計算を `n` だけ数える（[`samples`] の中では数えない）
#[inline]
pub(crate) fn charge_points(n: u64) {
    if !SAMPLING.with(Cell::get) {
        charge(n);
    }
}

/// 分野ごとの見方の計算: 標本・刻みの数は利用者が決めるので、その点の値の計算は数えない（長ければ、頼みの持ち時間で区切って続きから進む）
pub(crate) fn samples<T>(f: impl FnOnce() -> T) -> T {
    struct Back(bool);
    impl Drop for Back {
        fn drop(&mut self) {
            SAMPLING.with(|s| s.set(self.0));
        }
    }
    let _back = Back(SAMPLING.with(|s| s.replace(true)));
    f()
}

/// 今の読みの量が [`MOST`] を超えたか
#[inline]
pub(crate) fn over() -> bool {
    SPENT.with(Cell::get).is_some_and(|v| v > LIMIT.with(Cell::get))
}

/// 仕事を数え、もう超えていれば誤り
#[inline]
pub(crate) fn pay(n: u64) -> Result<(), String> {
    charge(n);
    if over() { Err(TOO_BIG.into()) } else { Ok(()) }
}

/// 読みの途中か
pub(crate) fn counting() -> bool {
    SPENT.with(Cell::get).is_some()
}

/// 覚えた答えの世代（断るたびに進む）
pub(crate) fn age() -> u64 {
    AGE.with(Cell::get)
}

/// 読みの間の印（落ちても戻す）
struct Counting;

impl Drop for Counting {
    fn drop(&mut self) {
        TOTAL.with(|l| l.set(l.get() + SPENT.with(|s| s.take()).unwrap_or(0)));
    }
}

/// 1 回の読み。入れ子にしたら、外側の数え方のまま。`row` は行と、答えを決めるほかの文・値（断ったときにだけ、覚える鍵にする）
pub(crate) fn within<T>(row: &[&dyn std::fmt::Debug], f: impl FnOnce() -> Result<T, String>) -> Result<T, String> {
    if SPENT.with(Cell::get).is_some() {
        return f();
    }
    let key = || crate::timing::fingerprint(&[&row, &LIMIT.with(Cell::get)]);
    if REFUSED.with(|r| !r.borrow().is_empty()) && REFUSED.with(|r| r.borrow().contains(&key())) {
        return Err(TOO_BIG.into());
    }
    SPENT.with(|s| s.set(Some(0)));
    let counting = Counting;
    let out = f();
    let late = over();
    drop(counting);
    if !late {
        return out;
    }
    let key = key();
    refuse(key);
    Err(TOO_BIG.into())
}

/// 断ったものを覚え、覚えた答えの世代を進める
fn refuse(key: u64) {
    REFUSED.with(|r| {
        let mut r = r.borrow_mut();
        if r.len() >= KEPT {
            r.remove(0);
        }
        r.push(key);
    });
    AGE.with(|a| a.set(a.get() + 1));
}

/// 無くてもよい段（反例探し・図に添える説明）を、量 `most` までで試す。超えたら None で、行の残りの段はそのまま続く。
/// `row` は段の名前と、答えを決める文・値。超えたものは覚えておいて、次からは試さない（断るたびに [`age`] が進むと、続きから進む仕事がいつも始めに戻る）
pub(crate) fn portion<T>(row: &[&dyn std::fmt::Debug], most: u64, f: impl FnOnce() -> Option<T>) -> Option<T> {
    struct Back(u64);
    impl Drop for Back {
        fn drop(&mut self) {
            LIMIT.with(|l| l.set(self.0));
        }
    }
    let Some(spent) = SPENT.with(Cell::get) else { return f() };
    let whole = LIMIT.with(Cell::get);
    if spent.saturating_add(most) >= whole {
        return f();
    }
    let key = crate::timing::fingerprint(&[&row, &most]);
    if REFUSED.with(|r| r.borrow().contains(&key)) {
        return None;
    }
    LIMIT.with(|l| l.set(spent + most));
    let back = Back(whole);
    let out = f();
    let late = over();
    drop(back);
    if late {
        // 途中で切れた「決まらなかった」を、残りの段が使わない
        refuse(key);
        return None;
    }
    out
}

/// 終わった読みの仕事の量の合計。前後の差を見る（調べるため・テスト用）
#[doc(hidden)]
pub fn total() -> u64 {
    TOTAL.with(Cell::get)
}

/// 仕事の量の上限を替えて `f` を動かす（テスト用）
#[doc(hidden)]
pub fn with_limit<T>(most: u64, f: impl FnOnce() -> T) -> T {
    let before = LIMIT.with(|l| l.replace(most));
    let out = f();
    LIMIT.with(|l| l.set(before));
    out
}
