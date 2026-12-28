//! 文を字句に分けた答えを覚える（`docs/perf/eval.md`）。
//!
//! 行を読む段（一般の定義・集合・宣言・見方の書き直し）は、どれも定義の一覧の同じ文を自分で字句に分け直す。スライダーを 1 コマ動かすたびに
//! それを全部くり返していて、組み立て直しの命令の 3 割だった。字句は文だけで決まるので、コマをまたいで使い回す。
//! 文だけで決まらないもの（定義の表を見る個数の命令・自分で決めた `{Log}`・束縛している名前）は、覚えずにその場で決める

use super::{read_tokens, ParseError, Token};
use std::cell::RefCell;
use std::collections::HashMap;

type Answer = Result<Vec<Token>, ParseError>;

/// 覚えておく文の数。超えたら全部忘れて、また覚え直す（答えは変わらない）
const KEEP: usize = 4096;

thread_local! {
    /// 文 → 字句と、個数の命令（[`crate::views::set_of_sets::counted`]）の書き方が出てこない文か
    static KNOWN: RefCell<HashMap<String, (Answer, bool)>> = RefCell::new(HashMap::new());
}

/// 覚えている `src` の字句。後ろが偽なら、使う前に、今の定義の表で個数の命令に替わらないかを確かめる
pub(super) fn known(src: &str) -> Option<(Answer, bool)> {
    KNOWN.with(|k| k.borrow().get(src).cloned())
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
