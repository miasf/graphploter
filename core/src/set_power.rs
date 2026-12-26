//! 名前で書いた集合の冪 $A^2=A\\times A$（2026-12-24 の利用者の頼み）。直に書いた冪 $[0,1]^2$・$\\{0,1\\}^3$・$(A\\times B)^2$ は解析器が読む。
//!
//! 行と定義の行の文の `A^(n)`（n は 2〜9）を、`A` がほかの行で決めた集合なら `A×A×…` に書き直してから読む:
//! - 集合が来ると分かる所（∈・⊆ の右、∪・∩・∖・△・× の隣）は、いつも。前は誤りだった書き方だけなので、保存した行の答えは変わらない
//! - 行の全体・等号の辺・要素の数 |A^2| は、新しい行だけ。保存した行の $\\{1,2\\}^2$ は今までどおり要素ごとの 2 乗 $\\{1,4\\}$。
//!   新しい行の印は、画面（latex.ts の latexToSetText）が指数の前に置く空白 `A^( 2)`（ほかの読み手には、空白の無い文と同じ）
//!
//! 行列 $A^2$・数の並びの 2 乗・関数の引数の中 $\\operatorname{total}(A^2)$ は、名前が集合でないか、集合の来る所でないので、変わらない

use crate::eval::Params;
use crate::parser::SetE;

/// 書き直した文（変わらなければ None）
fn rewritten(text: &str, is_set: &dyn Fn(&str) -> bool) -> Option<String> {
    if !text.contains("^(") {
        return None;
    }
    let chars: Vec<char> = text.chars().collect();
    let (mut out, mut from) = (String::new(), 0);
    for at in 0..chars.len() {
        if chars[at..].get(..2) != Some(&['^', '('][..]) || at < from {
            continue;
        }
        let new = chars.get(at + 2) == Some(&' ');
        let k = at + 2 + usize::from(new);
        let Some(n) = chars.get(k).and_then(|c| c.to_digit(10)).filter(|n| *n >= 2 && chars.get(k + 1) == Some(&')')) else { continue };
        // 底の名前（A・A1・{cal_A}）
        let start = if at > 0 && chars[at - 1] == '}' {
            chars[..at].iter().rposition(|c| *c == '{')
        } else {
            Some(chars[..at].iter().rposition(|c| !(c.is_alphanumeric() || *c == '_')).map_or(0, |p| p + 1))
        };
        let Some(start) = start.filter(|s| *s < at && *s >= from) else { continue };
        let name: String = chars[start..at].iter().collect();
        let before: String = chars[..start].iter().collect();
        let (before, after) = (before.trim_end(), chars[k + 2..].iter().find(|c| !c.is_whitespace()).copied());
        let side = |c: char| "⊆⊂⊇⊃⊊⊋⊄∪∩∖△×".contains(c);
        let sure = before.ends_with(|c| side(c) || "∈∉∋".contains(c)) || after.is_some_and(side);
        let end = |c: Option<char>| c.is_none_or(|c| "=≠".contains(c));
        let whole = end(before.chars().last()) && end(after);
        let counted = after == Some(')') && ["abs(", "#("].iter().any(|h| before.ends_with(h));
        if !(sure || new && (whole || counted)) || !is_set(&crate::expand::set_def_name(&name)) {
            continue;
        }
        out.extend(&chars[from..start]);
        out.push_str(&vec![name.as_str(); n as usize].join("×"));
        from = k + 2;
    }
    if from == 0 {
        return None;
    }
    out.extend(&chars[from..]);
    Some(out)
}

/// 名前の冪を全部開いた文（定義の一覧の文と、書いたままの行の文を比べる）
pub(crate) fn flat(text: &str) -> String {
    rewritten(text, &|_| true).unwrap_or_else(|| text.into())
}

/// 行の文
pub(crate) fn row(source: &str, params: &Params) -> Option<String> {
    rewritten(source, &|n| !params.contains_key(n) && crate::expand::is_set_name(n))
}

/// 集合に付けた名前を写す行 `B=A` を、集合の定義と分かる `B=(A)` に（A は集合と決まっている名前。文書 34 の NS1）。
/// 波括弧の並び・区間をそのまま保存した行の名前は、数の並びとしても使うので、今までどおり
fn renamed(lines: &[&str], params: &Params) -> Option<Vec<String>> {
    let sides = |l: &str| l.split_once('=').map(|(a, b)| (crate::expand::set_def_name(a), b.trim().to_string()));
    let plain = |t: &str| !t.is_empty() && t.starts_with(|c: char| c.is_alphabetic() || c == '{') && t.chars().all(|c| c.is_alphanumeric() || matches!(c, '_' | '{' | '}'));
    let heads: Vec<(String, String)> = lines.iter().filter_map(|l| sides(l)).filter(|(n, _)| crate::expand::definable(n) && !params.contains_key(n)).collect();
    // 名前だけの右辺を持つ行（ほかの行が左辺の名前を決めていれば、B=A は等しさの主張）
    let copies: Vec<&(String, String)> = heads.iter().filter(|(n, r)| plain(r) && *n != crate::expand::set_def_name(r) && heads.iter().filter(|h| h.0 == *n).count() == 1).collect();
    if copies.is_empty() {
        return None;
    }
    let set = |l: &&str| crate::expand::brace_list_line(l).is_none() && sides(l).is_some_and(|(_, r)| crate::parser::parse_set(&r, &[]).is_ok_and(|s| !matches!(s, SetE::Named(_) | SetE::Interval { .. })));
    let mut sets: Vec<String> = lines.iter().filter(|l| set(l)).filter_map(|l| sides(l)).map(|s| s.0).filter(|n| heads.iter().any(|h| h.0 == *n)).collect();
    let mut found: Vec<&str> = Vec::new();
    // C=B、B=A と続くもの
    while let Some((n, _)) = copies.iter().find(|(n, r)| !found.contains(&n.as_str()) && sets.contains(&crate::expand::set_def_name(r))) {
        found.push(n);
        sets.push(n.clone());
    }
    if found.is_empty() {
        return None;
    }
    let one = |l: &&str| match l.split_once('=') {
        Some((a, b)) if found.contains(&crate::expand::set_def_name(a).as_str()) => format!("{a}=({})", b.trim()),
        _ => l.to_string(),
    };
    Some(lines.iter().map(one).collect())
}

/// 定義の行（どの行も変わらなければ None）。`B=A^2`・`C=B^2` のように続くので、増えなくなるまで
pub(crate) fn definitions(lines: &[&str], params: &Params) -> Option<Vec<String>> {
    if let Some(v) = renamed(lines, params) {
        let lines: Vec<&str> = v.iter().map(String::as_str).collect();
        return powers(&lines, params).or(Some(v));
    }
    powers(lines, params)
}

fn powers(lines: &[&str], params: &Params) -> Option<Vec<String>> {
    if !lines.iter().any(|l| l.contains("^(")) {
        return None;
    }
    let mut out: Vec<String> = lines.iter().map(|l| l.to_string()).collect();
    let mut changed = false;
    for _ in 0..4 {
        let names: Vec<String> = out
            .iter()
            .filter_map(|l| l.split_once('='))
            .filter(|(_, r)| crate::parser::parse_set(r.trim(), &[]).is_ok_and(|s| !matches!(s, SetE::Named(_) | SetE::Interval { .. })))
            .map(|(l, _)| crate::expand::set_def_name(l))
            .filter(|n| crate::expand::definable(n) && !params.contains_key(n))
            .collect();
        let is_set = |n: &str| names.iter().any(|m| m == n);
        let mut now = false;
        for l in &mut out {
            if let Some(t) = rewritten(l, &is_set) {
                *l = t;
                now = true;
            }
        }
        if !now {
            break;
        }
        changed = true;
    }
    changed.then_some(out)
}

#[cfg(test)]
mod tests {
    use super::rewritten;

    #[test]
    fn powers_open_only_where_a_set_stands() {
        let go = |t: &str| rewritten(t, &|n| ["A", "B", "cal_A"].contains(&n) || n == "{cal_A}");
        for (from, to) in [
            ("A^( 2)", "A×A"),
            ("C=A^( 3)", "C=A×A×A"),
            ("(1,2)∈A^(2)", "(1,2)∈A×A"),
            ("A^(2)∪B^(2)", "A×A∪B×B"),
            ("A^( 2)=A×A", "A×A=A×A"),
            ("abs(A^( 2))=4", "abs(A×A)=4"),
            ("⦃x+y∣(x,y)∈A^( 2)⦄", "⦃x+y∣(x,y)∈A×A⦄"),
            ("A^(2)×A", "A×A×A"),
        ] {
            assert_eq!(go(from).as_deref(), Some(to), "{from}");
        }
        // 保存した行の全体・集合でない名前・関数の引数・ほかの指数
        for same in ["A^(2)", "C=A^(2)", "abs(A^(2))", "M^( 2)", "y=A^( 2)x", "@total(A^( 2))", "A^(-1)", "A^(c)", "A^( n)", "xA^( 2)", "x^(2)+1"] {
            assert_eq!(go(same), None, "{same}");
        }
    }
}
