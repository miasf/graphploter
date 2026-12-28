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
    static KNOWN: RefCell<HashMap<String, Answer>> = RefCell::new(HashMap::new());
}

/// `src` の字句（[`read_tokens`] と同じ答え）
pub(super) fn of(src: &str) -> Answer {
    if crate::textbook::principal::mentioned(src) {
        return read_tokens(src);
    }
    if let Some(known) = KNOWN.with(|k| k.borrow().get(src).cloned()) {
        return known;
    }
    let new = read_tokens(src);
    KNOWN.with(|k| {
        let mut k = k.borrow_mut();
        if k.len() >= KEEP {
            k.clear();
        }
        k.insert(src.to_string(), new.clone());
    });
    new
}
