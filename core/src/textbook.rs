//! 教科書の定義の書き方（文書 34 の NS6・NS7）を、計算エンジンがもう読める文に直す段。
//!
//! 入口は [`open`]: [`crate::generic::open`] の頭で、定義の行の全部とこれから読む行の文を書き直す。どの段も、書いた形から**集合・文を計算して**
//! 今までの形（条件で書いた集合 `⦃k∣…⦄`・関係 `p∼q`・点の引数 `p_(1)`）にするので、∈・⊆・∀・図・名前は今までの道がそのまま答える。
//!
//! | 段 | 書き方 |
//! |---|---|
//! | [`endless`] | 終わりの無い列挙 `⦃1,2,3,…⦄`・`⦃…,-1,0,1,…⦄` |
//! | [`patterns`] | 引数を組で書いた関数 `M((a,b),(c,d))=(…)` |
//! | [`classes`] | 下付きの無い同値類 `[(1,3)]=[(2,4)]` と、`x≈y⇔…` で決めた関係の `≈` |
//! | [`again`] | もう決めた集合の名前を左に書いた等式 `A=ℕ`（これから読む行だけ） |
//!
//! - 読んだ規則は、その行の注に出す（[`explain`]）。注は書き直した行の文で覚えるので、使うだけの行には付かない
//! - ほかの行の誤りは、その行を読むときに出す（[`open`] が Err にするのは、これから読む行の誤りだけ）
//! - 読む形が無ければ、字の並びだけ見てすぐ帰る

use std::cell::RefCell;

use crate::eval::Params;

mod again;
mod classes;
mod endless;
mod patterns;

/// 書き直した文（変わらなければ None）
pub(crate) type Read = Result<Option<String>, String>;

/// 式の一覧から分かること
pub(crate) struct Sheet<'a> {
    pub params: &'a Params,
    /// 式の一覧の行の全部（定義と、これから読む行）
    pub lines: Vec<String>,
    /// そのうち、定義として渡された行
    pub others: Vec<String>,
}

/// 書き直しの段（上から順に掛ける）。`Vec` には行の注を足す
type Step = fn(&str, &Sheet, &mut Vec<String>) -> Read;
const STEPS: &[Step] = &[classes::approx, endless::read, patterns::read, classes::read];
/// これから読む行だけに掛ける段
const ROW_STEPS: &[Step] = &[again::read];

thread_local! {
    /// 書き直した行の文と、その注
    static NOTES: RefCell<Vec<(String, Vec<String>)>> = const { RefCell::new(Vec::new()) };
}

/// 式の一覧の行 `src`（改行区切り）とこれから読む行 `rows` を書き直す。返すのは書き直した `src`（変わらなければ None）
pub(crate) fn open(src: &str, rows: &mut [String], params: &Params) -> Read {
    NOTES.with(|n| n.borrow_mut().clear());
    let mut now: Option<Vec<String>> = None;
    for step in STEPS {
        let mut lines: Vec<String> = now.take().unwrap_or_else(|| src.lines().map(|l| l.trim().to_string()).collect());
        let sheet = Sheet::new(params, &lines, rows);
        for l in lines.iter_mut() {
            let mut notes = Vec::new();
            if let Ok(Some(t)) = step(l, &sheet, &mut notes) {
                remember(l, &t, notes);
                *l = t;
            }
        }
        step_rows(*step, &sheet, rows)?;
        now = Some(lines);
    }
    let sheet = Sheet::new(params, now.as_deref().unwrap_or_default(), rows);
    let before: Vec<String> = rows.iter().map(|r| r.trim().to_string()).collect();
    for step in ROW_STEPS {
        step_rows(*step, &sheet, rows)?;
    }
    // 定義でなくなった行は、定義の一覧からも外す
    for old in before.iter().zip(rows.iter()).filter(|(old, new)| old != new).map(|p| p.0) {
        now.as_mut().into_iter().for_each(|l| l.retain(|x| x != old));
    }
    Ok(now.map(|l| l.join("\n")).filter(|t| t != src))
}

impl<'a> Sheet<'a> {
    fn new(params: &'a Params, others: &[String], rows: &[String]) -> Sheet<'a> {
        Sheet { params, lines: others.iter().map(String::as_str).chain(rows.iter().map(|r| r.trim())).map(String::from).collect(), others: others.to_vec() }
    }
}

fn step_rows(step: Step, sheet: &Sheet, rows: &mut [String]) -> Result<(), String> {
    for r in rows.iter_mut() {
        let mut notes = Vec::new();
        if let Some(t) = step(r.trim(), sheet, &mut notes)? {
            remember(r.trim(), &t, notes);
            *r = t;
        }
    }
    Ok(())
}

/// `new` に書き直した行の注（前の段の注も引き継ぐ）
fn remember(old: &str, new: &str, mut notes: Vec<String>) {
    NOTES.with(|n| {
        let mut n = n.borrow_mut();
        if let Some((_, before)) = n.iter().find(|x| x.0 == old) {
            notes = before.iter().cloned().chain(notes).collect();
        }
        if !notes.is_empty() && !n.iter().any(|x| x.0 == new) {
            n.push((new.into(), notes));
        }
    });
}

/// 行を読んだ後に、その行の注を付ける
pub(crate) fn explain(source: &str) {
    NOTES.with(|n| {
        for (_, notes) in n.borrow().iter().filter(|x| x.0 == source.trim()) {
            notes.iter().for_each(|t| crate::expand::add_note(t));
        }
    });
}

/// 書き直した集合で動かす文字。行の中・スライダー・ほかの行の名前と重ならないもの
fn letter(sheet: &Sheet, busy: &str) -> String {
    let taken = |l: &str| {
        busy.contains(l) || sheet.params.contains_key(l) || sheet.lines.iter().any(|x| x.split(['=', '(', '∼', '⇔']).next().is_some_and(|h| h.trim() == l))
    };
    ["k", "j", "m", "n", "l", "q", "s"].into_iter().find(|l| !taken(l)).map_or_else(|| "{rank}".into(), String::from)
}
