//! 全体の集合を添えた補集合。
//!
//! | 書き方 | 届く文 | 直した文 |
//! |---|---|---|
//! | $A^{c_{\mathbb R}}$・$A^{c_X}$・$(A\cup B)^{c_X}$ | `A^(c_(ℝ))`・`A^({c_X})` | `(ℝ∖A)` |
//! | $\complement_XA$・$\complement_X(A\cup B)$ | `∁_(X)A` | `(X∖A)` |
//!
//! $X$ が集合と分からないとき（$2^{c_1}$ の $c_1$ が数など）は、ふつうの肩のまま

use super::{factor, factor_before, placed, Page, Told};
use crate::views::set_of_sets::{matching, split};

/// 肩の中身 `c_(ℝ)`・`{c_X}`・`c_X` の、全体の集合
fn index<'a>(text: &'a str, page: &Page) -> Option<&'a str> {
    let t = text.trim();
    let t = t.strip_prefix('{').and_then(|r| r.strip_suffix('}')).unwrap_or(t).trim();
    let i = t.strip_prefix("c_").or_else(|| t.strip_prefix("C_")).or_else(|| t.strip_prefix("∁_"))?.trim();
    let i = i.strip_prefix('(').filter(|_| matching(i) == Some(i.len() - 1)).map_or(i, |r| &r[..r.len() - 1]);
    // c_X という名前を自分で決めていれば、その数の肩
    let own = t.replace(['(', ')'], "");
    let taken = [own.clone(), own.replace('_', "")].iter().any(|n| page.params.contains_key(n) || page.right(n).is_some());
    (page.is_set(i) && !taken).then_some(i)
}

/// 差 `X∖A` の文
fn difference(whole: &str, set: &str) -> String {
    let own = |t: &str| if split(t, |c| "∪∩∖△".contains(c)).len() > 1 { format!("({t})") } else { t.to_string() };
    format!("{}∖{}", own(whole.trim()), own(set.trim()))
}

pub(super) fn read(line: &str, page: &Page, told: &mut Told) -> Result<Option<String>, String> {
    if !line.contains("c_") && !line.contains("C_") && !line.contains("∁_") {
        return Ok(None);
    }
    let mut out = line.to_string();
    let mut changed = false;
    // 前に付ける記号（中の補集合も読めるように、後ろから）
    while let Some(k) = out.rfind("∁_(").filter(|_| !changed || out.contains("∁_(")) {
        let from = k + "∁_".len();
        let Some(end) = matching(&out[from..]).map(|e| from + e) else { break };
        let whole = out[from + 1..end].to_string();
        if !page.is_set(&whole) {
            return Err(format!("∁ の添字 {whole} が、集合と分かりません（{whole} = {{…}} の行を足してください）"));
        }
        let Some(len) = factor(&out[end + 1..]) else { return Err("∁ の後ろに、補集合を取る集合を書いてください（例: ∁_X A）".into()) };
        let set = out[end + 1..end + 1 + len].trim().to_string();
        out = placed(&out[..k], &difference(&whole, &set), &out[end + 1 + len..]);
        changed = true;
    }
    let mut from = 0;
    while let Some(k) = out[from..].find("^(").map(|k| k + from) {
        from = k + 1;
        let Some(end) = matching(&out[k + 1..]).map(|e| k + 1 + e) else { break };
        let Some(whole) = index(&out[k + 2..end], page).map(String::from) else { continue };
        let Some(a) = factor_before(&out[..k]) else { continue };
        let set = out[a..k].trim().to_string();
        // 数の肩でないことを、底でも確かめる
        if !page.is_set(&set) && !set.starts_with(|c: char| c.is_ascii_uppercase()) {
            continue;
        }
        out = placed(&out[..a], &difference(&whole, &set), &out[end + 1..]);
        changed = true;
        from = 0;
    }
    if changed {
        told.note("X を添えた補集合は、X の中の補集合 X ∖ A です");
    }
    Ok(changed.then_some(out))
}
