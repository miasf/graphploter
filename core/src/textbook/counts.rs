//! 集合の量・集合の等式の行のうち、定義の行と取り違えていたもの・定義の式のまま書いたものを、今までの形の文に直す:
//!
//! | 書き方 | 直した文 |
//! |---|---|
//! | $\operatorname{supp}f=[-1,1]$・$\operatorname{supp}(f)\subseteq A$（f はほかの行で決めた関数） | `⟪{supp} f⟫=[-1,1]`（supp という関数の定義と読まない） |
//! | $\sup_{s,t\in A}\lvert f(s)-f(t)\rvert$ | $\sup_Af-\inf_Af$（振れ幅の定義の式。2 つの文字を別々に動かして探すと、跳ぶ関数で端の外の値を拾う） |
//! | $\prod_{i=1}^3A_i$（$A_i=[0,i]$ などの集合の行があるとき） | `A_1×A_2×A_3` の、右辺を開いたもの |
//!
//! 同じ名前を利用者が決めていれば、そちらを使う（直さない）

use super::coproducts::Reading;
use super::{Read, Sheet};
use crate::generic::Scan;
use crate::parser::Tok;
use crate::views::set_of_sets::{bare, braced, matching, name_of, outside, split};

/// 並べる直積の因子の数（座標の数）
const FACTORS: usize = 8;

/// 集合・関数の量の名前の行 `{diam}(A)=4`・`{supp}(f)=[-1,1]` が、その名前の関数の定義か。引数が、ほかの行で決めた集合・関数の
/// 名前か、名前でない文（`⦃1,4,9⦄`）なら、値についての主張
pub(super) fn defines(args: &str, sheet: &Sheet) -> bool {
    split(args, |c| c == ',').into_iter().all(|a| match name_of(a) {
        Some(n) => !sheet.others.iter().any(|l| {
            let Some((head, _)) = l.split_once('=') else { return false };
            let head = head.trim();
            let head = head.split_once('(').filter(|(h, _)| !h.ends_with('_')).map_or(head, |(h, _)| h);
            name_of(head).is_some_and(|h| h == n)
        }),
        None => false,
    })
}

pub(super) fn read(line: &str, sheet: &Sheet, notes: &mut Vec<String>) -> Read {
    let mut now = line.to_string();
    for step in [supports, spreads, boxes] {
        if let Some(t) = step(&now, sheet, notes)? {
            now = t;
        }
    }
    Ok((now != line).then_some(now))
}

/// $\operatorname{supp}f=[-1,1]$: 頭の `{supp} f` を、計算で決まる集合の名前 1 つに包む
fn supports(line: &str, sheet: &Sheet, _: &mut Vec<String>) -> Read {
    const WORD: &str = "{supp}";
    let t = line.trim_start();
    let Some(rest) = t.strip_prefix(WORD) else { return Ok(None) };
    if sheet.params.contains_key("supp") {
        return Ok(None);
    }
    let Some((at, _)) = outside(rest, |c| "=≠⊆⊂⊇⊃⊊⊋⊄⊈".contains(c)).into_iter().next() else { return Ok(None) };
    let inner = rest[..at].trim();
    let f = bare(inner);
    // f が決めた関数でなければ、supp という名前の定義かもしれない
    if defines(f, sheet) && name_of(f).is_some() || inner.is_empty() {
        return Ok(None);
    }
    super::depends(line, name_of(f).into_iter().collect());
    let new = format!("{}{}", crate::views::setmath::carried(&format!("{WORD} {f}")), &rest[at..]);
    super::carry(line, &new);
    Ok(Some(new))
}

/// 文の名前 `v` を `w` に替えた文（字句ごと。空きは除く）
fn renamed(text: &str, v: &str, w: &str) -> Option<String> {
    let s = Scan::new(text)?;
    let mut out = String::new();
    for k in 0..s.len_tokens() {
        let own = s.chars(s.start(k), s.end(k));
        let own = own.trim();
        out.push_str(if matches!(s.tok(k), Some(Tok::Var(n)) if n == v) { w } else { own });
        out.push(' ');
    }
    Some(out)
}

/// $\sup\{\lvert f(s)-f(t)\rvert\mid s,t\in A\}$: 同じ式の、2 つの点での差の大きさ
fn spreads(line: &str, sheet: &Sheet, _: &mut Vec<String>) -> Read {
    const HEAD: &str = "@supof(";
    let mut from = 0;
    while let Some(k) = line[from..].find(HEAD).map(|k| k + from) {
        let open = k + HEAD.len() - 1;
        let Some(end) = matching(&line[open..]).map(|e| e + open) else { return Ok(None) };
        if let Some((v, body, set)) = spread(&line[open + 1..end]) {
            // 振れ幅 osc と同じ文（次の段 `quantities.rs` が計算に直す）
            let new = if crate::generic::uses(line, "osc") || sheet.params.contains_key("osc") { format!("(@sup({v}∈{set}) ({body})-@inf({v}∈{set}) ({body}))") } else { format!("{{osc}}_({v}∈{set})({body})") };
            return Ok(Some(format!("{}{new}{}", &line[..k], &line[end + 1..])));
        }
        from = end;
    }
    Ok(None)
}

/// `⦃abs(f(s)-f(t))∣s,t∈A⦄` の、文字・式・集合
fn spread(text: &str) -> Option<(String, String, String)> {
    let parts = split(braced(bare(text))?, |c| c == '∣');
    let [size, cond] = parts.as_slice() else { return None };
    let size = bare(size).strip_prefix("abs")?.trim_start();
    let inner = (size.starts_with('(') && matching(size) == Some(size.len() - 1)).then(|| &size[1..size.len() - 1])?;
    // 文字と集合: `s,t∈A`・`s∈A,t∈A`
    let items = split(cond, |c| c == ',' || c == '∧');
    let [a, b] = items.as_slice() else { return None };
    let (a, b) = (bare(a), bare(b));
    let (t, set) = b.split_once('∈')?;
    let s = match a.split_once('∈') {
        Some((s, own)) if bare(own) == bare(set) => s,
        Some(_) => return None,
        None => a,
    };
    let (s, t) = (name_of(s)?, name_of(t)?);
    if s == t || inner.trim() == s {
        return None;
    }
    // 差の、左の s を t に替えると右になる所
    outside(inner, |c| matches!(c, '-' | '−')).into_iter().find_map(|(at, c)| {
        let (l, r) = (inner[..at].trim(), inner[at + c.len_utf8()..].trim());
        // 点どうしの差 |s − t| は直径（`quantities.rs`）
        let plain = name_of(l).is_some();
        let same = !plain && !l.is_empty() && !crate::generic::uses(l, &t) && !crate::generic::uses(r, &s) && renamed(l, &s, &t)? == renamed(r, &t, &t)?;
        // 右が和 `g(t)+1` なら、引くのは始めの項だけ
        let single = outside(bare(r), |c| matches!(c, '+' | '-' | '−')).is_empty();
        (same && single).then(|| (s.clone(), l.to_string(), set.trim().to_string()))
    })
}

/// $\prod_{i=1}^3A_i$（A_i が集合の行）を、並べた直積に
fn boxes(line: &str, sheet: &Sheet, _: &mut Vec<String>) -> Read {
    const HEAD: &str = "@prod(";
    let Some(k) = line.find(HEAD) else { return Ok(None) };
    let open = k + HEAD.len() - 1;
    let Some(end) = matching(&line[open..]).map(|e| e + open) else { return Ok(None) };
    let head = split(&line[open + 1..end], |c| c == ',');
    let [v, lo, hi] = head.as_slice() else { return Ok(None) };
    let rest = &line[end + 1..];
    let body = rest.trim_start();
    // 番号だけを添えた名前 `A_(i)`
    let Some(at) = body.find("_(") else { return Ok(None) };
    let Some(close) = matching(&body[at + 1..]).map(|e| e + at + 1) else { return Ok(None) };
    if name_of(&body[..at]).is_none() || body[at + 2..close].trim() != v.trim() {
        return Ok(None);
    }
    let after = body[close + 1..].trim_start();
    if after.starts_with(|c: char| c.is_alphanumeric() || "(^*/".contains(c)) {
        return Ok(None);
    }
    let number = |t: &str| crate::equation::eval_constant_with(t.trim(), sheet.params).ok().map(|v| v.0).filter(|v| v.fract() == 0.0 && v.abs() < 1e9);
    let (Some(lo), Some(hi)) = (number(lo), number(hi)) else { return Ok(None) };
    if hi < lo || hi - lo >= FACTORS as f64 {
        return Ok(None);
    }
    let mut r = Reading::new(sheet);
    let mut factors = Vec::new();
    for i in lo as i64..=hi as i64 {
        // 数の番号つきの行 a_i = 2i の積は、今までの積
        let Some(set) = r.set(&format!("{}_({i})", &body[..at])) else { return Ok(None) };
        // `([0,(2)])` の外の括弧は、直積の読み手の前で外す
        factors.push(bare(&set).to_string());
    }
    super::depends(line, r.used());
    let product = factors.join("×");
    let new = format!("{}{product}{}", &line[..k], after);
    super::carry(line, &new);
    Ok(Some(new))
}

#[cfg(test)]
mod tests {
    use super::spread;

    #[test]
    fn spreads_are_read() {
        let some = |t: &str| spread(t).map(|(v, f, s)| format!("{v}|{f}|{s}"));
        assert_eq!(some("⦃abs(f(s)-f(t))∣s,t∈[0,2)⦄").as_deref(), Some("s|f(s)|[0,2)"));
        assert_eq!(some("⦃abs(p^(2)-q^(2))∣p∈A,q∈A⦄").as_deref(), Some("p|p^(2)|A"));
        for no in ["⦃abs(s-t)∣s,t∈A⦄", "⦃abs(f(s)-g(t))∣s,t∈A⦄", "⦃abs(f(s)-f(t))∣s∈A,t∈B⦄", "⦃abs(f(s)-f(t)-1)∣s,t∈A⦄", "⦃f(s)-f(t)∣s,t∈A⦄"] {
            assert_eq!(some(no), None, "{no}");
        }
    }
}
