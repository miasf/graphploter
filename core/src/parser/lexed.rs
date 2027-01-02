//! 文を字句に分けた答えを覚える（`docs/perf/eval.md`）。
//!
//! 行を読む段（一般の定義・集合・宣言・見方の書き直し）は、どれも定義の一覧の同じ文を自分で字句に分け直す。スライダーを 1 コマ動かすたびに
//! それを全部くり返していて、組み立て直しの命令の 3 割だった。字句は文だけで決まるので、コマをまたいで使い回す。
//! 文だけで決まらないもの（定義の表を見る個数の命令・自分で決めた `{Log}`・束縛している名前）は、覚えずにその場で決める

use super::{read_tokens, ParseError, Token};
use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::rc::Rc;

type Answer = Result<Vec<Token>, ParseError>;

/// 文の字の並びと字句
pub(crate) type Spread = (Rc<Vec<char>>, Rc<Vec<Token>>);

/// 覚えておく文の数。超えたら全部忘れて、また覚え直す（答えは変わらない）
const KEEP: usize = 4096;

thread_local! {
    /// 文 → 字句と、個数の命令（[`crate::views::set_of_sets::counted`]）の書き方が出てこない文か
    static KNOWN: RefCell<HashMap<String, (Answer, bool)>> = RefCell::new(HashMap::new());
    /// 文 → [`super::spread`] の答え（何にもよらない文だけ）
    static SPREADS: RefCell<HashMap<String, Spread>> = RefCell::new(HashMap::new());
    /// 字句を求められた回数（覚えていた文も数える）
    static ASKED: Cell<usize> = const { Cell::new(0) };
}

/// 字句を求められた回数。段が文を何回読み直したかを、時計を見ずに数える（`core/tests/sheet_work.rs`）
pub fn asked() -> usize {
    ASKED.get()
}

/// 覚えている `src` の字句。後ろが偽なら、使う前に、今の定義の表で個数の命令に替わらないかを確かめる
pub(super) fn known(src: &str) -> Option<(Answer, bool)> {
    ASKED.set(ASKED.get() + 1);
    KNOWN.with(|k| k.borrow().get(src).cloned())
}

/// 覚えている [`super::spread`] の答え
pub(super) fn spread(text: &str) -> Option<Spread> {
    ASKED.set(ASKED.get() + 1);
    SPREADS.with(|k| k.borrow().get(text).cloned())
}

/// 文だけで決まる文（個数の命令の書き方も無い）なら、答えを覚える
pub(super) fn keep_spread(text: &str, answer: &Spread) {
    if !KNOWN.with(|k| k.borrow().get(text).is_some_and(|k| k.1)) {
        return;
    }
    SPREADS.with(|k| {
        let mut k = k.borrow_mut();
        if k.len() >= KEEP {
            k.clear();
        }
        k.insert(text.to_string(), answer.clone());
    });
}

/// `src` を字句に分ける（[`read_tokens`]）。文だけで決まるなら覚える
pub(super) fn read(src: &str) -> Answer {
    let new = read_tokens(src);
    if !crate::textbook::principal::mentioned(src) {
        KNOWN.with(|k| {
            let mut k = k.borrow_mut();
            if k.len() >= KEEP {
                k.clear();
            }
            k.insert(src.to_string(), (new.clone(), !crate::views::set_of_sets::counts(src)));
        });
    }
    new
}
