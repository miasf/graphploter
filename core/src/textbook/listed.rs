//! 2 点の並びに名前を付けた行 $L=[A,B]$ と、並びの長さ $\operatorname{length}(L)$（文書 33 の残りの組 2）。
//!
//! $[a,b]$ は、中身が数なら区間、点なら点の並び。どちらかは字の形では決まらないので、式の一覧の中で名前の中身をたどって決める（[`is_point`]）:
//! 点の組・点の定義の名前・点の和と数の倍・点を返す関数。両方が点と分かったときだけ並びと読む（数の区間は今までどおり）。
//!
//! 新しく打った行は区間の集合の形 `L=⦃x∣x∈([A,B])⦄` で届くので、並びの形 `L=[A,B]` に直す。`length` は、並びの名前なら個数にする
//! （区間・集合の長さ λ はそのまま）

use super::{Read, Sheet};
use crate::generic::Scan;
use crate::parser::Tok;
use crate::views::set_of_sets::{bare, matching, name_of, split};

/// 名前をたどる深さ
const DEEP: usize = 12;

/// 行 `名前=右辺` の右辺（関数の定義なら、仮引数を付けた左辺から）。`call` なら関数の定義
fn value_of<'a>(name: &str, call: bool, sheet: &'a Sheet) -> Option<&'a str> {
    sheet.lines.iter().find_map(|l| {
        let (head, right) = l.split_once('=')?;
        let head = head.trim();
        let own = match head.split_once('(') {
            Some((h, _)) if call && !h.ends_with('_') => name_of(h)?,
            None if !call => name_of(head)?,
            _ => return None,
        };
        (own == name).then_some(right.trim())
    })
}

/// 式が点（成分が 2 つか 3 つの組）と分かるか
fn is_point(text: &str, sheet: &Sheet, depth: usize) -> bool {
    let t = bare(text);
    if depth > DEEP || t.is_empty() {
        return false;
    }
    let go = |t: &str| is_point(t, sheet, depth + 1);
    // 和・差は、どれかの項が点なら点
    let terms = split(t, |c| matches!(c, '+' | '-' | '−'));
    if terms.len() > 1 {
        return terms.iter().any(|t| go(t));
    }
    if t.starts_with('(') && matching(t) == Some(t.len() - 1) {
        let inner = split(&t[1..t.len() - 1], |c| c == ',');
        if (2..=3).contains(&inner.len()) && !inner.iter().any(|p| p.trim().is_empty()) {
            return true;
        }
        // (A+B)/(2) は 2 重の括弧で届く
        let parts = split(&t[1..t.len() - 1], |c| c == '/');
        return parts.len() == 2 && go(parts[0]) && !go(parts[1]);
    }
    if let Some(n) = name_of(t) {
        return value_of(&n, false, sheet).is_some_and(go);
    }
    let parts = split(t, |c| c == '/');
    if parts.len() == 2 {
        return go(parts[0]) && !go(parts[1]);
    }
    // 数の倍 2A・tA と、点を返す関数 P(s)
    let Some(s) = Scan::new(t) else { return false };
    let (mut k, mut points, mut others) = (0, 0, 0);
    while k < s.len_tokens() {
        match s.tok(k) {
            Some(Tok::Var(v)) => {
                let call = s.tok(k + 1) == Some(&Tok::LParen) && value_of(v, true, sheet).is_some();
                let point = value_of(v, call, sheet).is_some_and(go);
                points += usize::from(point);
                others += usize::from(!point);
                if call {
                    let Some(end) = s.close(k + 1) else { return false };
                    k = end;
                }
            }
            Some(Tok::LParen) => {
                let Some(end) = s.close(k) else { return false };
                let point = go(&s.chars(s.start(k), s.end(end)));
                points += usize::from(point);
                others += usize::from(!point);
                k = end;
            }
            Some(Tok::Num(_) | Tok::Star) => others += 1,
            _ => return false,
        }
        k += 1;
    }
    // 点が 2 つある積は内積で、数
    points == 1 && others < s.len_tokens()
}

/// 並びの定義の行 `L=[…]`（打った行の形も）の、名前と中身
fn list(line: &str) -> Option<(&str, Vec<&str>)> {
    let (head, right) = line.split_once('=')?;
    name_of(head)?;
    let right = right.trim();
    let body = match right.strip_prefix("⦃x∣x∈(") {
        Some(r) => r.strip_suffix(")⦄")?.trim(),
        None => right,
    };
    let inner = body.strip_prefix('[').filter(|_| matching(body) == Some(body.len() - 1))?.strip_suffix(']')?;
    let items = split(inner, |c| c == ',');
    (!items.iter().any(|i| i.trim().is_empty())).then(|| (head.trim(), items))
}

/// 並びの行なら、その要素の数（端が数の `[a,b]` は区間なので None）
fn count(line: &str, sheet: &Sheet) -> Option<usize> {
    let (_, items) = list(line)?;
    let two = items.len() == 2 && !items.iter().all(|i| is_point(i, sheet, 0));
    (items.len() > 1 && !two).then_some(items.len())
}

pub(super) fn read(line: &str, sheet: &Sheet, _: &mut Vec<String>) -> Read {
    if line.contains("⦃x∣x∈([") {
        if let Some((head, items)) = list(line).filter(|(_, i)| i.len() == 2 && i.iter().all(|i| is_point(i, sheet, 0))) {
            return Ok(Some(format!("{head}=[{}]", items.join(","))));
        }
    }
    const LENGTH: &str = "{length}";
    if !line.contains(LENGTH) {
        return Ok(None);
    }
    let (mut out, mut rest, mut used) = (String::new(), line, Vec::new());
    while let Some(k) = rest.find(LENGTH) {
        let after = &rest[k + LENGTH.len()..];
        let arg = after.trim_start();
        let gap = after.len() - arg.len();
        let hit = matching(arg).filter(|_| arg.starts_with('(')).and_then(|end| {
            let name = name_of(&arg[1..end])?;
            let n = sheet.lines.iter().find(|l| l.split_once('=').is_some_and(|(h, _)| name_of(h).as_ref() == Some(&name))).and_then(|l| count(l, sheet))?;
            Some((end, name, n))
        });
        match hit {
            Some((end, name, n)) => {
                out.push_str(&rest[..k]);
                out.push_str(&format!("({n})"));
                used.push(name);
                rest = &after[gap + end + 1..];
            }
            None => {
                out.push_str(&rest[..k + LENGTH.len()]);
                rest = after;
            }
        }
    }
    if used.is_empty() {
        return Ok(None);
    }
    out.push_str(rest);
    super::depends(&out, used);
    Ok(Some(out))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::eval::Params;

    #[test]
    fn two_points_are_a_list_and_two_numbers_are_an_interval() {
        let lines = ["A=(0,0)", "B=(2,1)", "C=((A+B)/(2))", "P(s)=(s,s^(2))", "f(s)=s^(2)", "u=3", "M=[A,B]", "K=[1,2,4]", "I=[1,4]"];
        let params = Params::new();
        let sheet = Sheet { params: &params, lines: lines.iter().map(|l| l.to_string()).collect(), others: Vec::new(), returning: Default::default(), families: Default::default(), functions: Default::default(), permutations: Default::default(), entries: Default::default() };
        for (text, want) in [
            ("A", true),
            ("C", true),
            ("2A", true),
            ("2A+(1,1)", true),
            ("P(3)", true),
            ("P(u)-A", true),
            ("((A+B)/(2))", true),
            ("u", false),
            ("f(2)", false),
            ("2u", false),
            // 内積は数
            ("AB", false),
            ("1+u", false),
            ("q", false),
        ] {
            assert_eq!(is_point(text, &sheet, 0), want, "{text}");
        }
        let go = |t: &str| read(t, &sheet, &mut Vec::new()).unwrap();
        assert_eq!(go("L=⦃x∣x∈([A,B])⦄").as_deref(), Some("L=[A,B]"));
        assert_eq!(go("L=⦃x∣x∈([A,2A+(1,1)])⦄").as_deref(), Some("L=[A,2A+(1,1)]"));
        for same in ["L=⦃x∣x∈([1,u])⦄", "L=⦃x∣x∈([f(1),f(2)])⦄", "L=⦃x∣x∈([A,u])⦄", "{length} (I)", "{length} ([0,2])"] {
            assert_eq!(go(same), None, "{same}");
        }
        assert_eq!(go("{length} (M)").as_deref(), Some("(2)"));
        assert_eq!(go("1+{length}(K)^(2)").as_deref(), Some("1+(3)^(2)"));
    }
}
