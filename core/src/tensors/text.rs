//! テンソルの行の、文の上の下ごしらえ: 添字の並びの分け方・番号の文字の付け替え・`:` と `δ`・`ε` の印。
//!
//! 計算エンジンの解析器が読める形 `T_(a,b,c)` にそろえるだけで、値はここでは見ない。番号の文字は、その行の中だけの名前
//! `{ix…}` に替える（虚数単位 $i$・スライダー $k$・座標と紛れない。行の外には漏れない）

use crate::generic::Scan;
use crate::parser::Tok;
use crate::textbook::entries::{letter, plain_indices};

/// 番号の文字の、行の中だけの名前の頭
pub(super) const OWN: &str = "ix";
/// 全部の番号 `:`・`\cdot` の印
pub(super) const ALL: &str = "tnall";
/// $\delta_{ij}$・$\varepsilon_{ijk}$ の名前
pub(super) const DELTA: &str = "tndelta";
pub(super) const SIGN: &str = "tnsign";
/// 式の成分 $(A^2)_{ik}$ の命令
pub(super) const ENTRY: &str = "tnentry";

/// 行の中だけの名前
pub(super) fn own(v: &str) -> String {
    format!("{OWN}{v}")
}

/// 行の中だけの名前 `ixj` の、もとの文字
pub(super) fn plain(v: &str) -> Option<&str> {
    v.strip_prefix(OWN).filter(|r| !r.is_empty())
}

/// 番号に使える文字か（1 字の英字か、ギリシャ文字の名前）。座標の文字は、偏微分の添字 $u_{xy}$ と読む
pub(super) fn is_index(v: &str) -> bool {
    (v.chars().count() == 1 && v.chars().all(char::is_alphabetic) || crate::parser::is_greek_letter(v)) && !matches!(v, "x" | "y" | "z" | "w" | "t" | "u" | "v")
}

/// 添字の括弧の中の `:`・`*`（$T_{::1}$・$T_{\cdot\cdot1}$）を印に替え、`j1` を 2 つの字に離す
pub(super) fn marked(line: &str) -> String {
    let c: Vec<char> = line.chars().collect();
    let mut out = String::with_capacity(line.len());
    let mut k = 0;
    while k < c.len() {
        out.push(c[k]);
        if c[k] == '_' && c.get(k + 1) == Some(&'(') {
            let mut depth = 0;
            let end = (k + 1..c.len()).find(|&j| {
                depth += i32::from(c[j] == '(') - i32::from(c[j] == ')');
                depth == 0
            });
            if let Some(end) = end {
                let inner = &c[k + 2..end];
                // 掛け算 a_(2*n) の * は、そのまま
                let free = |j: usize| {
                    let near = |x: Option<&char>| x.is_none_or(|x| matches!(x, ',' | ':' | '*' | ' ') || x.is_alphanumeric());
                    let side = |x: Option<&char>| x.is_none_or(|x| matches!(x, ',' | ':' | '*'));
                    let (a, b) = (j.checked_sub(1).and_then(|j| inner.get(j)), inner.get(j + 1));
                    inner[j] == ':' || inner[j] == '*' && near(a) && near(b) && (side(a) || side(b))
                };
                // 押し出し f_*μ の * だけの添字は、断面の印ではない
                let written: Vec<&char> = inner.iter().filter(|x| **x != ' ').collect();
                // 点を書いた F_{*p} も
                let pushed = matches!(written.as_slice(), ['*'] | ['*', 'A'..='Z' | 'a'..='z']);
                let colons = !pushed && (inner.iter().any(|x| *x == ':') || (0..inner.len()).any(|j| inner[j] == '*' && free(j)));
                out.push('(');
                // `klij` の li を、対数積分の名前と読まないように、1 字ずつ離す（ギリシャ文字の名前・関数 max(…) は、そのまま）
                let plain = inner.iter().all(|x| x.is_ascii_alphanumeric() || *x == ' ');
                let word = |j: usize| {
                    let a = (0..=j).rev().take_while(|&k| inner[k].is_ascii_alphabetic()).last().unwrap_or(j);
                    let run: String = inner[a..].iter().take_while(|x| x.is_ascii_alphabetic()).collect();
                    crate::parser::is_greek_letter(&run) || matches!(run.as_str(), "max" | "min" | "tot" | "op")
                };
                for (j, x) in inner.iter().enumerate() {
                    if plain && j > 0 && x.is_ascii_alphabetic() && inner[j - 1].is_ascii_alphabetic() && !word(j) {
                        out.push(' ');
                    }
                    if colons && matches!(x, ':' | '*') {
                        out.push_str(&format!("{{{ALL}}}"));
                    } else {
                        if x.is_ascii_digit() && j > 0 && inner[j - 1].is_alphabetic() {
                            out.push(' ');
                        }
                        out.push(*x);
                    }
                }
                k = end;
                continue;
            }
        }
        // $T(\cdot,v,w)$ の、空けた所
        let side = |j: Option<usize>, near: [char; 2]| j.and_then(|j| c.get(j)).is_some_and(|x| near.contains(x));
        if c[k] == '*' && side(k.checked_sub(1), ['(', ',']) && side(Some(k + 1), [',', ')']) {
            out.pop();
            out.push_str(&format!("{{{ALL}}}"));
        }
        k += 1;
    }
    out
}

/// 説明の文の中の、行の中だけの名前を、もとの文字に
pub(super) fn restored(text: &str) -> String {
    let mut out = String::new();
    let mut rest = text;
    while let Some(k) = rest.find(OWN) {
        let after = &rest[k + OWN.len()..];
        let name: String = after.chars().take_while(|c| c.is_alphabetic()).collect();
        let before = rest[..k].chars().next_back();
        out += &rest[..k];
        if name.is_empty() || !is_index(&name) || before.is_some_and(char::is_alphanumeric) {
            out += OWN;
        }
        rest = after;
    }
    out + rest
}

/// 添字の並び `T_(…)`（`k` は名前の字句）の中身と、閉じ括弧の字句
pub(super) fn subscript(s: &Scan, k: usize) -> Option<(Vec<String>, usize)> {
    if s.tok(k + 1) != Some(&Tok::Sub) || s.tok(k + 2) != Some(&Tok::LParen) {
        return None;
    }
    let end = s.close(k + 2)?;
    Some((plain_indices(s, k + 3, end)?, end))
}

/// 1 つの字句だけの文字（番号の候補）
pub(super) fn single(text: &str) -> Option<String> {
    let s = Scan::new(text)?;
    if s.len_tokens() == 1 { letter(s.tok(0)) } else { None }
}

/// 文の中の `@cdiff(ij)`・`{varepsilon}_(ijk)` を、番号の付いた名前に（同じ名前を決めた行があれば、そのまま）
pub(super) fn symbols(text: &str, delta: bool, sign: bool) -> Option<String> {
    if !(delta && text.contains("@cdiff(")) && !(sign && text.contains("epsilon}_")) {
        return Some(text.into());
    }
    let s = Scan::new(text)?;
    let mut out = String::new();
    let mut at = 0;
    let mut k = 0;
    while k < s.len_tokens() {
        let found = match s.tok(k)? {
            Tok::Op(o) if delta && o == "cdiff" && s.tok(k + 1) == Some(&Tok::LParen) => {
                s.close(k + 1).and_then(|e| Some((plain_indices(&s, k + 2, e)?, e))).filter(|(l, _)| l.len() == 2).map(|(l, e)| (DELTA, l, e))
            }
            Tok::Var(v) if sign && matches!(v.as_str(), "varepsilon" | "epsilon") => subscript(&s, k).filter(|(l, _)| l.len() >= 2).map(|(l, e)| (SIGN, l, e)),
            _ => None,
        };
        if let Some((name, list, end)) = found {
            out += &s.chars(at, s.start(k));
            out += &format!("{{{name}}}_({})", list.join(","));
            at = s.end(end);
            k = end;
        }
        k += 1;
    }
    Some(out + &s.chars(at, s.len()))
}

/// `T_(ij1)`・`T_231` を `T_(i,j,1)`・`T_(2,3,1)` に。`axes(名前)` は、分けて読む名前の軸の数（分けないなら None）
pub(super) fn spread(text: &str, axes: &dyn Fn(&str) -> Option<usize>) -> Result<String, String> {
    let Some(s) = Scan::new(text) else { return Err("この行の字を読めません".into()) };
    let mut out = String::new();
    let mut at = 0;
    let mut k = 0;
    while k < s.len_tokens() {
        // $(A^2)_{ik}$・$(u\otimes v\otimes w)_{121}$ は下降階乗の形 `@falling(式,番号)` で届く。式がベクトル・行列なら、成分
        if let Some((base, list, end)) = entry_of_expression(&s, k, axes) {
            out += &s.chars(at, s.start(k));
            out += &format!("{{{ENTRY}}}({},({}))", spread(&base, axes)?, list.join(","));
            at = s.end(end);
            k = end + 1;
            continue;
        }
        let Some(Tok::Var(v)) = s.tok(k) else {
            k += 1;
            continue;
        };
        // T_231: 1 桁ずつの番号（σ∈S_3 の S_3 は、置換の集合）
        let set = k > 0 && s.tok(k - 1) == Some(&Tok::Sym('∈'));
        if let Some((name, digits)) = crate::expand::split_subscript(v).filter(|_| !set) {
            if let Some(n) = axes(name).filter(|n| *n > 1 && axes(v).is_none()) {
                if digits.len() != n {
                    return Err(format!("{} の番号は {n} 個です。2 桁の番号は {}_{{10,2,3}} のようにカンマで区切ってください", crate::expand::pretty_name(name), crate::expand::pretty_name(name)));
                }
                out += &s.chars(at, s.start(k));
                out += &format!("{}_({})", crate::views::written(name), digits.chars().map(String::from).collect::<Vec<_>>().join(","));
                at = s.end(k);
            }
            k += 1;
            continue;
        }
        let Some(n) = axes(v).filter(|n| *n > 1) else {
            k += 1;
            continue;
        };
        if let Some(end) = (s.tok(k + 1) == Some(&Tok::Sub) && s.tok(k + 2) == Some(&Tok::LParen)).then(|| s.close(k + 2)).flatten() {
            let (names, groups) = grouped(&s, k + 3, end).ok_or_else(|| format!("{} の番号の書き方を読めません", crate::expand::pretty_name(v)))?;
            if names.len() != n {
                return Err(format!("{} の番号は {n} 個ですが、{} 個あります", crate::expand::pretty_name(v), names.len()));
            }
            out += &s.chars(at, s.start(k));
            out += &averaged(&crate::views::written(v), &names, &groups);
            at = s.end(end);
            k = end;
        }
        k += 1;
    }
    Ok(out + &s.chars(at, s.len()))
}

/// 字句 `k` が、ベクトル・行列の式の成分 `@falling(p×q,i)` なら、式・番号の並び・閉じ括弧の字句
pub(super) fn entry_of_expression(s: &Scan, k: usize, axes: &dyn Fn(&str) -> Option<usize>) -> Option<(String, Vec<String>, usize)> {
    if !matches!(s.tok(k), Some(Tok::Op(o)) if o == "falling") || s.tok(k + 1) != Some(&Tok::LParen) {
        return None;
    }
    let end = s.close(k + 1)?;
    let comma = (k + 2..end).rev().find(|&j| s.tok(j) == Some(&Tok::Comma) && s.around(j).len() == s.around(k).len() + 1)?;
    let sized = (k + 2..comma).any(|j| matches!(s.tok(j), Some(Tok::Var(v)) if axes(v).is_some_and(|n| n > 0)));
    let list = plain_indices(s, comma + 1, end)?;
    sized.then(|| (s.chars(s.start(k + 2), s.start(comma)), list, end))
}

/// 対称化 $T_{(ij)k}$・交代化 $T_{[ij]k}$ の、かっこの範囲（始まり・終わり・交代か）
type Group = (usize, usize, bool);

/// 添字の並びと、かっこで囲んだ番号
fn grouped(s: &Scan, a: usize, b: usize) -> Option<(Vec<String>, Vec<Group>)> {
    let mut names: Vec<String> = Vec::new();
    let mut groups = Vec::new();
    let mut from = a;
    let mut k = a;
    let take = |x: usize, y: usize, names: &mut Vec<String>| -> Option<()> {
        // 分け目のカンマは、並びの端に残ることがある
        let (mut x, mut y) = (x, y);
        while x < y && s.tok(x) == Some(&Tok::Comma) {
            x += 1;
        }
        while x < y && s.tok(y - 1) == Some(&Tok::Comma) {
            y -= 1;
        }
        if x < y {
            names.extend(plain_indices(s, x, y)?);
        }
        Some(())
    };
    while k < b {
        let open = s.tok(k)?;
        // σ(i) の括弧は、番号の関数
        let called = k > from && letter(s.tok(k - 1)).is_some_and(|v| !is_index(&v) || v == "sigma" || v == "tau" || v == "pi");
        if matches!(open, Tok::LParen | Tok::LBracket) && !called {
            let end = s.close(k)?;
            let mut inner = Vec::new();
            let several = take(k + 1, end, &mut inner).is_some() && inner.len() > 1 && inner.iter().all(|t| single(t).is_some() || t.bytes().all(|b| b.is_ascii_digit()));
            if several {
                take(from, k, &mut names)?;
                groups.push((names.len(), names.len() + inner.len(), *open == Tok::LBracket));
                names.extend(inner);
                from = end + 1;
            }
            k = end;
        }
        k += 1;
    }
    take(from, b, &mut names)?;
    Some((names, groups))
}

/// かっこの中の番号の並べ替えの平均を、和の文に
fn averaged(name: &str, names: &[String], groups: &[Group]) -> String {
    let Some(&(a, b, alternate)) = groups.first() else { return format!("{name}_({})", names.join(",")) };
    let mut order: Vec<usize> = (0..b - a).collect();
    let mut sum = String::new();
    let mut count = 0;
    loop {
        let mut list = names.to_vec();
        order.iter().enumerate().for_each(|(k, &o)| list[a + k] = names[a + o].clone());
        sum += if alternate && super::value::odd(&order) { "-" } else { "+" };
        sum += &averaged(name, &list, &groups[1..]);
        count += 1;
        if !super::value::advance(&mut order) {
            break;
        }
    }
    format!("((1)/({count})(0{sum}))")
}

/// 文の中の番号の文字 `letters` を、行の中だけの名前に
pub(super) fn sealed(text: &str, letters: &[String]) -> Option<String> {
    let s = Scan::new(text)?;
    let mut out = String::new();
    let mut at = 0;
    for k in 0..s.len_tokens() {
        let Some(v) = letter(s.tok(k)).filter(|v| letters.contains(v)) else { continue };
        // 名前としての T_(…) の T と、番号の T は字が違うので、番号の文字だけを替える
        out += &s.chars(at, s.start(k));
        out += &format!("{{{}}}", own(&v));
        at = s.end(k);
    }
    Some(out + &s.chars(at, s.len()))
}

/// 標準の単位ベクトル $e_k$ の名前なら、その番号
pub(super) fn unit(name: &str) -> Option<usize> {
    let d = name.strip_prefix('e')?;
    let d = d.strip_prefix('_').unwrap_or(d);
    d.parse().ok().filter(|k| *k > 0 && !d.starts_with('0'))
}
