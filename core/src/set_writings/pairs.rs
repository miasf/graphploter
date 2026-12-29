//! 元の並びで書いた部分集合の族 $\{\{a,b\}\subseteq S\mid a\ne b\}$・$\{\{a,b,c\}\subseteq S\mid a+b=c\}$ を、文字の動く範囲を書いた形
//! $\{\{a,b\}\mid a\in S,\ b\in S,\ a\ne b\}$ に。順の無い組なので、$\{1,2\}$ と $\{2,1\}$ は同じ 1 個（集合の集合の道が重なりを 1 つにする）。
//!
//! 条件の中の $\{a,b\}\subseteq S$（$\{\{a,b\}\mid\{a,b\}\subseteq S,\ a<b\}$）も同じ

use super::{braced, conditions, sets_in, Page, Told};
use crate::views::set_of_sets::{name_of, outside, split};

/// `⦃a,b⦄⊆S` の、文字の並びと S
fn listed(text: &str) -> Option<(Vec<&str>, &str)> {
    let marks = outside(text, |c| "⊆⊂=∈∣∧∨".contains(c));
    let [(k, c @ ('⊆' | '⊂'))] = marks[..] else { return None };
    let letters = split(braced(text[..k].trim())?, |c| c == ',');
    let plain = letters.iter().enumerate().all(|(k, l)| name_of(l).is_some_and(|n| n.starts_with(|c: char| c.is_lowercase())) && !letters[..k].contains(l));
    let set = text[k + c.len_utf8()..].trim();
    (plain && !set.is_empty()).then_some((letters, set))
}

/// 集合 1 つの中身を直す
fn opened(inner: &str) -> Option<String> {
    let bar = outside(inner, |c| c == '∣');
    let [(k, bar)] = bar[..] else { return None };
    let (head, cond) = (inner[..k].trim(), inner[k + bar.len_utf8()..].trim());
    let ranges = |letters: &[&str], set: &str| letters.iter().map(|l| format!("{l}∈{set}")).collect::<Vec<_>>().join(", ");
    if let Some((letters, set)) = listed(head) {
        return Some(format!("⦃{}∣{}, {cond}⦄", head[..head.find('⊆').or_else(|| head.find('⊂'))?].trim(), ranges(&letters, set)));
    }
    let own = split(braced(head)?, |c| c == ',');
    let parts = conditions(cond);
    let at = parts.iter().position(|p| listed(p).is_some_and(|(l, _)| l.len() == own.len() && l.iter().all(|x| own.contains(x))))?;
    let (letters, set) = listed(parts[at])?;
    let rest: Vec<&str> = parts.iter().enumerate().filter(|(k, _)| *k != at).map(|p| *p.1).collect();
    Some(format!("⦃{head}∣{}⦄", std::iter::once(ranges(&letters, set).as_str()).chain(rest).collect::<Vec<_>>().join(", ")))
}

pub(super) fn read(line: &str, _: &Page, _: &mut Told) -> Result<Option<String>, String> {
    if !line.contains(['⊆', '⊂']) || !line.contains('∣') {
        return Ok(None);
    }
    let mut out = line.to_string();
    let (mut from, mut changed) = (0, false);
    while let Some((a, b)) = sets_in(&out, from) {
        match braced(&out[a..b]).and_then(opened) {
            Some(new) => {
                out.replace_range(a..b, &new);
                from = a + new.len();
                changed = true;
            }
            // 中の集合も
            None => from = a + '⦃'.len_utf8(),
        }
    }
    // 保存した行の {2,1} は、組 (2,1) と同じ字で届く。集合の集合の元かを、組のまま「偽」と答えない
    if changed && out.split_once(['∈', '∉']).is_some_and(|(l, r)| super::tuple(l).is_some() && r.trim_start().starts_with("⦃⦃")) {
        return Err("集合の集合の元は、{1, 2} の形の集合です。左辺を波括弧で書き直してください".into());
    }
    Ok(changed.then_some(out))
}
