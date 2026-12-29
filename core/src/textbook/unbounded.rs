//! 無限の側の書き方（文書 42 の ST9）のうち、名前を定義の式に開く所。
//!
//! 漸化式で決めた段の終わりの無い共通部分・合併に付けた名前 $C=\bigcap_{n=0}^{\infty}C_n$（段と同じ字 $C$ でも、ほかの字でもよい）は、
//! 使う行の中で右辺の式に開く。所属・∧・⇒ の中は、じかに書いた $\bigcap$ と同じ道（`views/recursion/limit.rs`）が答える。
//! 段の名前 `C_(n)`・`C_0` は、そのまま

use super::{Read, Sheet};
use crate::views::set_of_sets::{matching, name_of};

/// 定義の行 `C=@bigcap(n;0<=n<=∞) C_(n)` の、名前と右辺（中身は、漸化式で決めた段そのもの）
fn definition<'a>(line: &'a str, lines: &[&str]) -> Option<(String, &'a str)> {
    let (left, right) = line.split_once('=')?;
    let right = right.trim();
    let open = "@bigcap".len();
    if !right.starts_with("@bigcap(") && !right.starts_with("@bigcup(") {
        return None;
    }
    let name = name_of(left)?;
    let end = open + matching(&right[open..])?;
    let letter = right[open + 1..end].split(';').next()?.trim();
    let family = right[end + 1..].trim().strip_suffix(&format!("_({letter})"))?;
    let family = name_of(family)?;
    lines.iter().any(|l| crate::views::recursion::of(l, lines).is_some_and(|r| r.name() == family)).then_some((name, right))
}

/// 文 `text` の中の、段の番号の付いていない名前 `name` を `to` に（もう括弧の中にそれだけがある `mu (C)` のほかは、括弧でくくる）
fn replaced(text: &str, name: &str, to: &str) -> Option<String> {
    let part = |c: char| c.is_alphanumeric() || matches!(c, '_' | '}' | '{' | crate::generic::MARK);
    let mut out = String::new();
    let mut from = 0;
    let mut hit = false;
    for (k, _) in text.match_indices(name) {
        let end = k + name.len();
        if k < from || text[..k].ends_with(part) || text[end..].starts_with(part) || text[end..].starts_with('(') || text[..k].trim_end().ends_with("{table} (") {
            continue;
        }
        out.push_str(&text[from..k]);
        let alone = text[..k].trim_end().ends_with(['(', '=', '∈', '∉']) && matches!(text[end..].trim_start().chars().next(), None | Some(')' | '=' | '∧' | '∨'));
        out.push_str(&if alone || text.trim() == name { to.to_string() } else { format!("({to})") });
        from = end;
        hit = true;
    }
    out.push_str(&text[from..]);
    hit.then_some(out)
}

/// 並べた集合のある順序数の行 $\omega=\{0,1,2,\dots\}$・$\sup\{\omega,\omega^2,\dots\}$ を、終わりの無い列挙の段より先に取り分ける
pub(super) fn ordinals(line: &str, sheet: &Sheet, _: &mut Vec<String>) -> Read {
    if !line.contains("{omega}") || !line.contains('⦃') {
        return Ok(None);
    }
    let lines: Vec<&str> = sheet.lines.iter().map(String::as_str).collect();
    Ok(crate::views::unbounded::ordinals::ours(line, sheet.params, &lines).then(|| crate::views::unbounded::ordinals::wrapped(line)))
}

/// 全部の座標が同じ写像 $f(x)=(x,x,\dots)$ の逆像 $f^{-1}(\prod_nX_n)$ を、$\bigcap_nX_n$ に
fn preimage(line: &str, sheet: &Sheet, notes: &mut Vec<String>) -> Option<String> {
    let k = line.find("^(-1)(")?;
    let name = line[..k].trim();
    let open = k + "^(-1)".len();
    let end = open + matching(&line[open..])?;
    let lines: Vec<&str> = sheet.lines.iter().map(String::as_str).collect();
    let ((n, from), body) = crate::views::unbounded::products::head(&line[open + 1..end], &lines)?;
    crate::views::unbounded::products::diagonal(name, &lines)?;
    notes.push(format!("{name}⁻¹(∏Xₙ) は、どの Xₙ にも入る x のすべて ⋂Xₙ"));
    let out = format!("@bigcap({n}; {from}<={n}<=∞) {body}{}", line[end + 1..].trim());
    super::depends(&out, vec![name.to_string()]);
    Some(out)
}

pub(super) fn read(line: &str, sheet: &Sheet, notes: &mut Vec<String>) -> Read {
    if line.contains("^(-1)(") && line.contains("@prod") {
        if let Some(t) = preimage(line, sheet, notes) {
            return Ok(Some(t));
        }
    }
    if !sheet.lines.iter().any(|l| l.contains("=@big") || l.contains("= @big")) {
        return Ok(None);
    }
    let lines: Vec<&str> = sheet.lines.iter().map(String::as_str).collect();
    if definition(line, &lines).is_some() {
        return Ok(None);
    }
    let own = line.split_once('=').and_then(|(l, _)| name_of(l));
    let mut out = line.to_string();
    let mut used = Vec::new();
    for (name, right) in lines.iter().filter_map(|l| definition(l, &lines)) {
        // 段の行 C_(n+1)=… と、同じ名前を決める行の左辺は、名前のまま
        if used.contains(&name) || own.as_ref() == Some(&name) && !sheet.others.iter().any(|l| definition(l, &lines).is_some_and(|d| d.0 == name)) {
            continue;
        }
        if let Some(t) = replaced(&out, &name, right) {
            out = t;
            used.push(name);
        }
    }
    if used.is_empty() {
        return Ok(None);
    }
    super::depends(&out, used);
    Ok(Some(out))
}

#[cfg(test)]
mod tests {
    use super::replaced;

    #[test]
    fn only_the_bare_name() {
        assert_eq!(replaced("C_(n)∪C", "C", "#").unwrap(), "C_(n)∪(#)");
        assert_eq!(replaced("mu (C)=0", "C", "#").unwrap(), "mu (#)=0");
        assert!(replaced("C_0⊆C1", "C", "#").is_none());
        assert!(replaced("C(x)=x", "C", "#").is_none());
    }
}
