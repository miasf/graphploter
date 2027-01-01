//! 段どうしの食い違いを無くすための、「この形の行は読まない」の決まりのうち、2 つ以上の段が使うもの（調べる道具は [`super::alone`]）。
//!
//! - [`own_line`]: 一覧の中の自分の行は、条件ではない
//! - [`settled`]: 「決められません」は、ほかの段が真か偽と決められる行では言わない
//! - [`slashes`]: 上の行の $x^2/4kt$ が、決まりどおりの $\frac{x^2}4kt$ では偽、分母の全部と読めば真なら、決まりどおりの「偽」を言わない

use std::cell::RefCell;

use crate::textbook::{Read, Sheet};

thread_local! {
    /// 今読んでいる行の、もとの文
    static GIVEN: RefCell<Option<String>> = const { RefCell::new(None) };
}

/// [`reading`] の間だけ覚える
pub(crate) struct Given(Option<String>);

impl Drop for Given {
    fn drop(&mut self) {
        GIVEN.with(|g| std::mem::swap(&mut *g.borrow_mut(), &mut self.0));
    }
}

/// 読む行（1 つだけのとき）の、もとの文を覚える。ほかの段が `N'=rN(1+N/K)` を `N'(t) =r N(t) *(1+…)` に書き直した後も、
/// 一覧の中の自分の行が分かるように（分からないと、段は自分の行を「上の行の条件」と読み、何でも真になる）
pub(crate) fn reading(rows: &[String]) -> Given {
    let own = if let [own] = rows { Some(own.trim().to_string()) } else { None };
    Given(GIVEN.with(|g| std::mem::replace(&mut *g.borrow_mut(), own)))
}

/// 一覧 `lines` の中の、自分の行の番号
pub(super) fn own_line(lines: &[String], rows: &[String]) -> Option<usize> {
    if rows.len() != 1 {
        return None;
    }
    GIVEN.with(|g| g.borrow().as_ref().and_then(|own| lines.iter().rposition(|l| l.trim() == own)))
}

type Step = fn(&str, &Sheet, &mut Vec<String>) -> Read;

/// `f` の間に覚えた「使った名前」を、元に戻す
fn quiet<T>(f: impl FnOnce() -> T) -> T {
    let used = super::USED.take();
    let out = f();
    super::USED.with(|u| u.replace(used));
    out
}

/// 段 `steps` のどれかが、この行を真か偽と決めるか
pub(crate) fn decides(steps: &[Step], line: &str, sheet: &Sheet) -> bool {
    quiet(|| {
        steps.iter().any(|s| {
            let found = s(line, sheet, &mut Vec::new()).ok().flatten().and_then(|t| super::answered(&t));
            found.is_some_and(|a| a.kind.contains("（真）") || a.kind.contains("（偽）"))
        })
    })
}

/// `out` が「決められません」で、`steps` のどれかが真か偽と決められる行なら、答えない
pub(crate) fn settled(out: Option<String>, steps: &[Step], line: &str, sheet: &Sheet, notes: &mut Vec<String>) -> Option<String> {
    let open = out.as_deref().and_then(super::answered).is_some_and(|a| a.kind.starts_with("真か偽か、この方法では決められません"));
    if open && decides(steps, line, sheet) {
        notes.clear();
        return None;
    }
    out
}

/// 上の行の / の後ろに数と文字を並べた $x^2/4kt$ を、分母の全部に括弧を付けた行（そういう行が無ければ None）
pub(super) fn slashes(line: &str, sheet: &Sheet) -> Option<Vec<String>> {
    if !sheet.lines.iter().any(|l| l.contains('/')) {
        return None;
    }
    let whole = |l: &String| -> String {
        let Some(s) = crate::generic::Scan::new(l) else { return l.clone() };
        let (mut out, mut from) = (String::new(), 0);
        for k in 0..s.len_tokens() {
            if s.tok(k) != Some(&crate::parser::Tok::Slash) || s.start(k) < from {
                continue;
            }
            let last = (k + 1..s.len_tokens()).take_while(|j| matches!(s.tok(*j), Some(crate::parser::Tok::Num(_) | crate::parser::Tok::Var(_)))).last();
            let Some(last) = last.filter(|j| *j > k + 1) else { continue };
            out += &format!("{}({})", s.chars(from, s.end(k)), s.chars(s.start(k + 1), s.end(last)));
            from = s.end(last);
        }
        out + &s.chars(from, s.len())
    };
    let own = line.trim();
    let others: Vec<&String> = sheet.lines.iter().filter(|l| l.trim() != own).collect();
    let now: Vec<String> = others.iter().map(|l| whole(l)).collect();
    now.iter().zip(others).any(|(a, b)| a != b).then_some(now)
}

/// 段 `step` の答え。決まりどおりでは偽でも、分母の全部と読めば真の行は読まない（[`super::ahead`] の `slashed` が、読み方を書いて答える）
pub(crate) fn unless_slashed(step: Step, line: &str, sheet: &Sheet, notes: &mut Vec<String>) -> Read {
    let out = step(line, sheet, notes)?;
    if !out.as_deref().and_then(super::answered).is_some_and(|a| a.kind.contains("成り立たない（偽）")) {
        return Ok(out);
    }
    let Some(others) = slashes(line, sheet) else { return Ok(out) };
    let rows = [line.to_string()];
    let other = quiet(|| step(line, &Sheet::new(sheet.params, &others, &rows), &mut Vec::new()))?;
    if other.as_deref().and_then(super::answered).is_some_and(|a| a.kind.starts_with("成り立つ（真）")) {
        notes.clear();
        return Ok(None);
    }
    Ok(out)
}
