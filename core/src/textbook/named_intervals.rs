//! `U=(0,1)`・`K=[0,1]` と決めた名前を、集合の話だと決まっている文の中で、区間の内包 `⦃x∣x∈((0,1))⦄` に入れ替える。
//!
//! 保存した行では、`(0,1)` は点とも、`[0,1]` は数の並びとも読めるので、名前のままでは集合にならない

use crate::views::set_of_sets::{bare, matching, name_of, split};

/// 数 2 つの区間の文なら、集合と読める文
pub(crate) fn as_set(text: &str) -> Option<String> {
    let t = text.trim();
    (t.starts_with(['(', '[']) && t.ends_with([')', ']']) && matching(t) == Some(t.len() - 1) && split(&t[1..t.len() - 1], |c| c == ',').len() == 2).then(|| format!("⦃x∣x∈({t})⦄"))
}

/// 文の中の、区間に決めた名前を入れ替える。返すのは書き直した文と、使った名前（無ければ None）
pub(crate) fn opened(text: &str, lines: &[String]) -> Option<(String, Vec<String>)> {
    let part = |c: char| c.is_alphanumeric() || matches!(c, '_' | '{' | '}');
    let mut out = text.to_string();
    let mut used: Vec<String> = Vec::new();
    for l in lines {
        let Some((n, right)) = l.split_once('=').and_then(|(h, r)| Some((name_of(h)?, r))) else { continue };
        let Some(right) = as_set(right).or_else(|| as_set(bare(right))).filter(|_| !used.contains(&n)) else { continue };
        let (mut next, mut from) = (String::new(), 0);
        for (k, _) in out.match_indices(n.as_str()) {
            let end = k + n.len();
            if k < from || out[..k].ends_with(part) || out[end..].starts_with(|c: char| part(c) || c == '(') {
                continue;
            }
            // 片側の全部がその名前なら、括弧は要らない
            let ends = |c: Option<char>| c.is_none_or(|c| "=≠⊆⊂⊇⊃∈∉(".contains(c));
            let closes = |c: Option<char>| c.is_none_or(|c| "=≠⊆⊂⊇⊃)".contains(c));
            let alone = ends(out[..k].trim_end().chars().last()) && closes(out[end..].trim_start().chars().next());
            next.push_str(&out[from..k]);
            next.push_str(&if alone { right.clone() } else { format!("({right})") });
            from = end;
        }
        if from > 0 {
            out = next + &out[from..];
            used.push(n);
        }
    }
    (!used.is_empty()).then_some((out, used))
}

#[cfg(test)]
mod tests {
    use super::opened;

    #[test]
    fn whole_names_only() {
        let lines = ["U=(0,1)".to_string(), "K=[2,3]".into(), "P=(1,2,3)".into()];
        assert_eq!(opened("ℝ∖U", &lines).unwrap().0, "ℝ∖(⦃x∣x∈((0,1))⦄)");
        assert_eq!(opened("K=U", &lines).unwrap().0, "⦃x∣x∈([2,3])⦄=⦃x∣x∈((0,1))⦄");
        assert!(opened("P∪U_1∪K(x)", &lines).is_none());
    }
}
