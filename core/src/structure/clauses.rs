//! 名前を付けた文 $\operatorname{Gr}(G):\Leftrightarrow(\dots)\land(\dots)$ の行の、条件ごとの答え。
//!
//! 全体が偽のとき、どの条件が壊れたかを注に書く。条件の中身（群・位相など）は何も知らない: 括弧で囲んだ文を ∧ でつないだ行なら、どれでも

use crate::scene::Scene;
use crate::views::{split_outside, Row, Shaped};

/// 行の文を、∧ でつないだ条件に分ける。どれも（最後のほかは）全体が括弧で囲まれていなければ None:
/// `@forall(a∈G) A∧B` の ∧ は ∀ の中なので分けない
fn parts(text: &str) -> Option<Vec<String>> {
    let mut t = text.trim();
    // 文の定義を開いた所は、全体が括弧で囲まれている
    while let Some(inner) = whole(t) {
        t = inner;
    }
    let v: Vec<String> = split_outside(t, '∧')?.into_iter().map(|a| a.text).collect();
    let closed = v[..v.len().saturating_sub(1)].iter().all(|p| whole(p).is_some());
    (v.len() > 1 && closed && split_outside(t, '⇒')?.len() == 1 && split_outside(t, '⇔')?.len() == 1 && split_outside(t, '∨')?.len() == 1).then_some(v)
}

/// 全体を囲む括弧の中身
fn whole(t: &str) -> Option<&str> {
    let t = t.trim();
    let mut depth = 0;
    for (k, c) in t.char_indices() {
        match c {
            '(' | '[' | '⦃' => depth += 1,
            ')' | ']' | '⦄' => {
                depth -= 1;
                if depth == 0 && k + c.len_utf8() < t.len() {
                    return None;
                }
            }
            _ => {}
        }
    }
    t.strip_prefix('(')?.strip_suffix(')')
}

/// 文 1 つの答えの文
fn answer(text: &str, row: &Row) -> Option<String> {
    crate::expand::isolated(|| {
        let made = crate::value_logic::finite::statement(text, row.params, true).or_else(|| crate::judge::statement_row(text, row.params))?;
        made.ok()?;
        crate::expand::kind_label()
    })
}

pub(crate) fn note(row: &Row) -> Shaped {
    if !crate::generic::stated() || row.settings.on("evon", false) || !row.source.contains('∧') {
        return Shaped::No;
    }
    let Some(v) = parts(row.source) else { return Shaped::No };
    if !v.iter().all(|p| p.contains("@forall") || p.contains("@exists") || p.contains("@unique")) {
        return Shaped::No;
    }
    let mut s = Scene::default();
    for (k, p) in v.iter().enumerate() {
        let told = answer(p, row).unwrap_or_else(|| "この方法では決められません".into());
        let mark = if told.contains("（真）") { "○" } else if told.contains("（偽）") { "×" } else { "？" };
        s.note(format!("{mark} {} つ目の条件: {told}", k + 1));
    }
    Shaped::Over(s)
}
