//! ∀ を省いた文のうち、`judge/unsaid.rs` が読まない形に、「どの実数でも」を補う。
//!
//! | 行 | 読み |
//! |---|---|
//! | $(\forall\varepsilon>0\ \lvert a-b\rvert<\varepsilon)\Rightarrow a=b$ | 括弧の中だけの ∀ があり、外に文字 $a,b$ が残る |
//! | $d(x,z)\le d(x,y)+d(y,z)$（$d(x,y)=\lvert x-y\rvert$ の下） | 決めた 2 変数の関数 1 つに、座標の文字を入れ替えて入れた文。領域の式ではない |
//! | $f(x_1)=f(x_2)\Rightarrow x_1=x_2$（$f(x)=\dots$ の下） | 番号つきの文字を、決めた関数に入れた「ならば」の文 |
//! | $(a,b)\sim(a,b)$（$(a,b)\sim(c,d)\Leftrightarrow\dots$ の下） | 決めた関係の、両側に同じ文字のある文 |
//!
//! 合同式の $a'$・$b'$ は、微分でなく別の文字（[`unprimed`]）

use super::{Read, Sheet};
use crate::generic::Scan;
use crate::parser::Tok;
use crate::views::set_of_sets::{matching, outside, split};

/// 合同式・約数の行の $a'$ を、どの行にも無い（スライダーの名前でもない）1 文字に。替えた文字の組も返す
pub(crate) fn unprimed(rows: &mut [String], params: &crate::eval::Params) -> Vec<(String, char)> {
    let mut made: Vec<(String, char)> = Vec::new();
    if !rows.iter().any(|r| r.contains('\'')) {
        return made;
    }
    let all: String = rows.concat();
    for r in rows.iter_mut().filter(|r| r.contains('\'') && (r.contains("mod(") || r.contains("%%") || r.contains('∣') && !r.contains('⦃'))) {
        let c: Vec<char> = r.chars().collect();
        let mut out = String::new();
        let mut k = 0;
        while k < c.len() {
            let alone = c[k].is_ascii_lowercase() && c.get(k + 1) == Some(&'\'') && !matches!(c.get(k + 2), Some('(' | '\''));
            if !alone {
                out.push(c[k]);
                k += 1;
                continue;
            }
            let name = format!("{}'", c[k]);
            let letter = match made.iter().find(|m| m.0 == name) {
                Some(m) => m.1,
                None => match "cdpqrstuvklhj".chars().find(|l| !all.contains(*l) && !params.contains_key(l.encode_utf8(&mut [0; 4]) as &str) && !made.iter().any(|m| m.1 == *l)) {
                    Some(l) => {
                        made.push((name, l));
                        l
                    }
                    None => return Vec::new(),
                },
            };
            out.push(letter);
            k += 2;
        }
        *r = out;
    }
    made
}

/// 替えた文字の注
pub(crate) fn primes_note(made: &[(String, char)]) -> String {
    format!("{} と書いて調べました", made.iter().map(|(p, l)| format!("{} を {l}", p.replace('\'', "′"))).collect::<Vec<_>>().join("、"))
}

/// 2 変数の関数を決めた行 `d(x,y)=…` の、関数の名前。右辺にも同じ名前のある $D(u,v)=-D(v,u)$ は、性質の行
fn binary(line: &str) -> Option<String> {
    let (head, right) = line.split_once('=')?;
    let (name, args) = head.trim().strip_suffix(')')?.split_once('(')?;
    let args: Vec<&str> = args.split(',').map(str::trim).collect();
    // ベクトルの u_1v_2 − u_2v_1・p 進の距離 |x−y|_p は、ほかの段
    let plain = |t: &str| matches!(t, "x" | "y" | "z" | "a" | "b" | "c" | "s" | "t") && !right.contains(['_', '@']);
    (args.len() == 2 && args.iter().all(|a| plain(a)) && name.trim().chars().all(char::is_alphanumeric) && !name.trim().is_empty() && !right.contains(&format!("{}(", name.trim()))).then(|| name.trim().to_string())
}

/// 3 文字以上の $d(x,z)\le d(x,y)+d(y,z)$ の、動かす文字（$d(x,y)=d(y,x)$ は、恒等式の道が読む）
fn metric(row: &str, sheet: &Sheet) -> Option<Vec<String>> {
    let d = sheet.lines.iter().filter(|l| l.trim() != row).find_map(|l| binary(l).filter(|d| row.contains(d.as_str())))?;
    let s = Scan::new(row)?;
    let mut pairs: Vec<(String, String)> = Vec::new();
    let mut covered = vec![false; s.len_tokens()];
    for k in 0..s.len_tokens() {
        if !matches!(s.tok(k), Some(Tok::Var(v)) if *v == d) || s.tok(k + 1) != Some(&Tok::LParen) {
            continue;
        }
        let (Some(Tok::Var(a)), Some(Tok::Comma), Some(Tok::Var(b)), Some(Tok::RParen)) = (s.tok(k + 2), s.tok(k + 3), s.tok(k + 4), s.tok(k + 5)) else { return None };
        covered[k..=k + 5].fill(true);
        if !pairs.contains(&(a.clone(), b.clone())) {
            pairs.push((a.clone(), b.clone()));
        }
    }
    let rest = (0..s.len_tokens()).all(|k| covered[k] || !matches!(s.tok(k), Some(Tok::Var(_) | Tok::Comma)));
    let mut letters: Vec<String> = pairs.iter().flat_map(|(a, b)| [a.clone(), b.clone()]).collect();
    letters.sort();
    letters.dedup();
    (rest && pairs.len() > 1 && letters.len() > 2 && letters.iter().all(|n| !sheet.params.contains_key(n))).then_some(letters)
}

/// 決めていない、動かす文字（座標も。大文字・決めた名前があれば None）
fn free(row: &str, sheet: &Sheet, fits: impl Fn(&str) -> bool) -> Option<Vec<String>> {
    let s = Scan::new(row)?;
    let mut out: Vec<String> = s.names().into_iter().filter(|n| !sheet.params.contains_key(n) && !crate::expand::is_defined(n) && !sheet.lines.iter().any(|l| l.trim() != row && crate::views::unnamed_sets::settles(l, n))).collect();
    out.sort();
    out.dedup();
    (!out.is_empty() && out.len() <= 6 && out.iter().all(|n| fits(n))).then_some(out)
}

fn number(n: &str) -> bool {
    n.len() == 1 && n.starts_with(|c: char| matches!(c, 'a'..='d' | 'p'..='w')) || matches!(n, "alpha" | "beta" | "gamma" | "L" | "M")
}

/// $x_1$・$x_2$（計算エンジンの名前では `x_1`・`x1`）
fn numbered(n: &str) -> bool {
    let rest = n.trim_start_matches(|c: char| matches!(c, 'x' | 'y' | 't'));
    rest.len() + 1 == n.len() && rest.trim_start_matches('_').parse::<u32>().is_ok()
}

fn written(n: &str) -> String {
    if numbered(n) && !n.contains('_') { format!("{}_{}", &n[..1], &n[1..]) } else { crate::generic::body::written(n) }
}

pub(crate) fn read(line: &str, sheet: &Sheet, notes: &mut Vec<String>) -> Read {
    Ok(told(line.trim(), sheet, notes))
}

fn told(row: &str, sheet: &Sheet, notes: &mut Vec<String>) -> Option<String> {
    let logic = !outside(row, |c| matches!(c, '⇒' | '⇔')).is_empty();
    let all = |letters: &[String], text: &str| format!("{}({text})", letters.iter().map(|n| format!("@forall({}) ", written(n))).collect::<String>());
    let note = |letters: &[String]| format!("∀ が省かれていると読みました（どの実数 {} でも）", letters.iter().map(|n| crate::views::choice::greek(n)).collect::<Vec<_>>().join("、"));

    // 括弧の中だけの ∀ε
    if logic && row.contains("(@forall(") || logic && row.contains("( @forall(") {
        let parts = split(row, |c| matches!(c, '⇒' | '⇔'));
        let closed = |p: &&str| !p.trim().starts_with('@') && !p.contains(['⦃', '⟦', ';', '\'']);
        let whole = parts.iter().any(|p| p.trim().starts_with('(') && matching(p.trim()) == Some(p.trim().len() - 1) && p.contains("@forall("));
        // ∀ の変数と同じ文字が外にあるときは、読まない
        let bound: Vec<String> = row.match_indices("@forall(").chain(row.match_indices("@exists(")).filter_map(|(k, h)| row[k + h.len()..].split(['∈', ',', ')']).next().map(|n| crate::views::unwritten(n.trim()))).collect();
        if whole && parts.iter().all(closed) && !row.contains("_(") {
            let mut letters = free(row, sheet, |n| number(n) || bound.iter().any(|b| b == n))?;
            let outer = parts.iter().filter(|p| !p.contains("@forall(")).any(|p| Scan::new(p).is_some_and(|s| s.names().iter().any(|n| bound.contains(n))));
            letters.retain(|n| !bound.contains(n));
            if !letters.is_empty() && !outer && !applied(row) {
                notes.push(note(&letters));
                return Some(all(&letters, row));
            }
        }
    }
    // 組の関係を「かつ」で並べた $(a,b)\sim(c,d)\land(c,d)\sim(e,f)\Rightarrow\dots$ は、(c,d)∧(c,d) を外積と読まないように括弧でくくる
    if let Some(text) = linked(row, sheet) {
        if text.contains("@forall(") {
            return Some(text);
        }
        let letters = free(&text, sheet, |n| n.len() == 1 && n.starts_with(|c: char| c.is_ascii_lowercase()))?;
        notes.push(note(&letters));
        return Some(all(&letters, &text));
    }
    if row.contains(['@', '⦃', '⟦', ';', '∈', '…']) {
        return None;
    }
    // 番号つきの文字を、決めた関数に
    if logic && row.contains("_1") {
        let functions: Vec<String> = sheet.lines.iter().filter(|l| l.trim() != row).filter_map(|l| l.split_once('=')?.0.trim().strip_suffix(')')?.split_once('(').map(|h| h.0.trim().to_string())).filter(|f| f.len() == 1 && row.contains(&format!("{f}("))).collect();
        if !functions.is_empty() {
            if let Some(letters) = free(row, sheet, numbered).filter(|v| v.len() > 1) {
                notes.push(note(&letters));
                return Some(all(&letters, row));
            }
        }
    }
    if let Some(letters) = metric(row, sheet) {
        notes.push(note(&letters));
        return Some(all(&letters, row));
    }
    // 決めた関係の「ならば」の文 $a\sim b\land c\sim d\Rightarrow a+c\sim b+d$（整数の関係は `judge/unsaid.rs`）
    let defined = sheet.lines.iter().find(|l| l.trim() != row && l.contains('∼') && l.contains('⇔'));
    if logic && row.contains('∼') && (row.contains(['+', '-', '*']) || row.contains("^(") || joined(row)) && defined.is_some_and(|l| !l.contains('∣') && !l.contains("mod(") && !(joined(row) && l.contains(['ℤ', 'ℚ']))) {
        let letters = free(row, sheet, |n| n.len() == 1 && n.starts_with(|c: char| c.is_ascii_lowercase()))?;
        notes.push(note(&letters));
        return Some(all(&letters, row));
    }
    if row.contains('∼') && !logic && defined.is_some() {
        let letters = free(row, sheet, |n| n.len() == 1 && n.starts_with(|c: char| c.is_ascii_lowercase()))?;
        // 右と左の文字が違う (a,b) ∼ (c,d) は、次の行の条件かもしれない
        let sides = split(row, |c| c == '∼');
        let own = |t: &str| Scan::new(t).map(|s| s.names().into_iter().collect::<std::collections::BTreeSet<String>>());
        if sides.len() == 2 && own(sides[0]) == own(sides[1]) {
            notes.push(note(&letters));
            return Some(all(&letters, row));
        }
    }
    None
}

/// 並べて書いた積 ac があるか
fn joined(row: &str) -> bool {
    let c: Vec<char> = row.chars().collect();
    c.windows(2).any(|w| w.iter().all(char::is_ascii_lowercase))
}

/// 組の関係を「かつ」で並べた文の、関係を 1 つずつ括弧でくくった文。文字 e は自然対数の底でないので、別の文字に
fn linked(row: &str, sheet: &Sheet) -> Option<String> {
    if !row.contains("∧(") || !row.contains(")∼(") || !sheet.lines.iter().any(|l| l.trim() != row && l.contains(")∼(") && l.contains('⇔')) {
        return None;
    }
    let pair = |t: &str| -> Option<usize> {
        let e = matching(t)?;
        (split(&t[1..e], |c| c == ',').len() == 2).then_some(e + 1)
    };
    let (mut out, mut k) = (String::new(), 0);
    while k < row.len() {
        let rest = &row[k..];
        if rest.starts_with('(') {
            if let Some(a) = pair(rest) {
                if let Some(b) = rest[a..].strip_prefix('∼').filter(|r| r.starts_with('(')).and_then(pair) {
                    let end = a + '∼'.len_utf8() + b;
                    out += &format!("({})", &rest[..end]);
                    k += end;
                    continue;
                }
            }
        }
        let c = rest.chars().next()?;
        out.push(c);
        k += c.len_utf8();
    }
    let alone = |t: &str, k: usize| !t[..k].ends_with(|c: char| c.is_alphanumeric() || c == '{') && !t[k + 1..].starts_with(|c: char| c.is_alphanumeric());
    if let Some(l) = ['h', 'u', 'k', 'l'].into_iter().find(|l| !row.contains(*l)) {
        let hits: Vec<usize> = out.match_indices('e').map(|m| m.0).filter(|k| alone(&out, *k)).collect();
        for k in hits.into_iter().rev() {
            out.replace_range(k..=k, &l.to_string());
        }
    }
    Some(out)
}

/// 決めていない関数・数列の入った文か
fn applied(row: &str) -> bool {
    let Some(s) = Scan::new(row) else { return true };
    (0..s.len_tokens()).any(|k| matches!((s.tok(k), s.tok(k + 1)), (Some(Tok::Var(n)), Some(Tok::LParen)) if matches!(n.as_str(), "f" | "g" | "h" | "F" | "G" | "P" | "Q") && !crate::expand::is_defined(n)))
}
