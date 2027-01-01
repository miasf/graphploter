//! 1 回の頼みの間、[`super::Page::term`] の答えを覚える（`docs/perf/frames.md`）。
//!
//! 式の文を 1 つ値の式にするたびに、一覧の定義を全部読み直している。和の番号の端 `1`・`n`、集合の並びの `0`・`1` のように、同じ文を
//! 別々の段が何度も頼むので、1 行を描く間に同じ読み直しをくり返していた。
//!
//! 鍵は、答えを決めるもの全部（一覧の行・文・値を決めない文字とその性質・スライダーの値）。頼みをまたいでは覚えない: ほかの行の書き方や ⚙ のように、
//! 鍵に無いもので答えが変わりうるし、スライダーを動かせば鍵も変わって、どのみち使えない。
//! 時間の守りで切れた答え・途中で止めた頼みの答えは覚えない。使った定義とスライダーの記録も、計算したときと同じものを残す
//! （定義を読み直すと、前の記録は消える）。

use super::Page;
use crate::exact::assume::Props;
use crate::exact::term::Term;
use std::cell::RefCell;
use std::collections::HashMap;
use std::fmt::Write;

#[derive(Clone)]
struct Known {
    answer: Result<Term, String>,
    used: Vec<String>,
    sliders: Vec<String>,
}

thread_local! {
    static KNOWN: RefCell<(u64, HashMap<String, Known>)> = RefCell::new((0, HashMap::new()));
}

fn key(page: &Page, text: &str, letters: &[(&str, Term, Props)]) -> String {
    let mut out = page.lines.join("\n");
    let _ = write!(out, "\u{1}{text}\u{1}{letters:?}");
    let mut names: Vec<_> = page.params.iter().collect();
    names.sort_by(|a, b| a.0.cmp(b.0));
    for (n, v) in names {
        let _ = write!(out, "\u{1}{n}={:x},{:x}", v.re.to_bits(), v.im.to_bits());
    }
    out
}

/// `make` の答え。同じ頼みの中で同じものを求めてあれば、その答え
pub(super) fn term(page: &Page, text: &str, letters: &[(&str, Term, Props)], make: impl FnOnce() -> Result<Term, String>) -> Result<Term, String> {
    // 0・1/4 のような数は、定義を読まなくても決まる
    if crate::plain_numbers::literal(text) {
        let answer = crate::expand::isolated(|| crate::exact::with_work_limit(super::WORK, || super::settled(text, letters, page.params)).0);
        crate::expand::set_used(Vec::new(), Vec::new());
        crate::derivatives::forget_told();
        return answer;
    }
    let Some(request) = crate::timing::request_number() else { return make() };
    let key = key(page, text, letters);
    let found = KNOWN.with(|k| {
        let mut k = k.borrow_mut();
        if k.0 != request {
            *k = (request, HashMap::new());
        }
        k.1.get(&key).cloned()
    });
    if let Some(k) = found {
        crate::expand::set_used(k.used, k.sliders);
        crate::derivatives::forget_told();
        return k.answer;
    }
    let cuts = crate::timing::cuts();
    let answer = make();
    if crate::timing::cuts() == cuts && !crate::timing::is_paused() {
        let (used, sliders) = crate::expand::used_record();
        KNOWN.with(|k| k.borrow_mut().1.insert(key, Known { answer: answer.clone(), used, sliders }));
    }
    answer
}
