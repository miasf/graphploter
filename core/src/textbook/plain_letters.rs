//! 決めていない $H(x)$ を段の関数に、引数の名前に使った $e$・$i$ を数でなく名前に。
//!
//! - $f(x)=xH(x)$・$\int_{-\infty}^\infty H(x)e^{-x^2}dx$: $H$ を決めた行もスライダーも無ければ、ヘヴィサイドの段の関数
//!   （超関数の行 [`crate::derivatives`] の $H$ と同じ読み）。$H'$ や $H(0)=2$ のある一覧は、微分方程式の未知の関数かもしれないので触らない
//! - $f(e)=e+1$・$h((a,e))=a+e$: 左辺で引数にした文字は、右辺でも引数（$e=2.718\ldots$・虚数単位ではない）

use super::{Read, Sheet};
use crate::generic::Scan;
use crate::parser::{Constant, Tok};

/// 段の関数としての `H(`…`)` を `heaviside(`…`)` に
pub(super) fn steps(line: &str, sheet: &Sheet, _notes: &mut Vec<String>) -> Read {
    if !line.contains("H(") && !line.contains("H (") || crate::derivatives::taken(sheet, "H") {
        return Ok(None);
    }
    // 微分方程式の未知の関数
    let unknown = |l: &String| (l.contains("H'") || l.contains("(H)")) && !l.contains("{delta}") && !l.contains("@int");
    if sheet.lines.iter().any(unknown) {
        return Ok(None);
    }
    let Some(s) = Scan::new(line) else { return Ok(None) };
    let is_h = |k: usize| matches!(s.tok(k), Some(Tok::Var(v)) if v == "H");
    let calls: Vec<usize> = (0..s.len_tokens()).filter(|&k| is_h(k)).collect();
    // H が関数でない所（文字・行列・集合の H）が 1 つでもあれば、段の関数ではない
    let called = |k: usize| {
        s.tok(k + 1) == Some(&Tok::LParen)
            && s.close(k + 1).is_some_and(|e| s.arguments(k + 1, e).len() == 1 && (k + 2..e).any(|j| matches!(s.tok(j), Some(Tok::Var(_)))))
    };
    if calls.is_empty() || !calls.iter().all(|&k| called(k)) {
        return Ok(None);
    }
    let (mut out, mut from) = (String::new(), 0);
    for k in calls {
        out.push_str(&s.chars(from, s.start(k)));
        out.push_str(" heaviside ");
        from = s.end(k);
    }
    out.push_str(&s.chars(from, s.len()));
    Ok(Some(out))
}

/// 引数にした e・i を `{arg_e}`・`{arg_i}` に
pub(super) fn arguments(line: &str, sheet: &Sheet, _notes: &mut Vec<String>) -> Read {
    let Some((head, body)) = line.split_once('=').filter(|(h, _)| h.contains(['e', 'i']) && h.trim_end().ends_with(')')) else { return Ok(None) };
    let Some(h) = Scan::new(head) else { return Ok(None) };
    let Some(Tok::Var(name)) = h.tok(0) else { return Ok(None) };
    if sheet.params.contains_key(name) || h.tok(1) != Some(&Tok::LParen) || h.close(1) != Some(h.len_tokens() - 1) {
        return Ok(None);
    }
    // 名前・カンマ・括弧だけの左辺（f(e^x) や f(ei) は、値の文）
    let letter = |k: usize| matches!(h.tok(k), Some(Tok::Var(_) | Tok::Const(Constant::E | Constant::I)));
    let last = h.len_tokens() - 1;
    let plain = (2..last).all(|k| match h.tok(k) {
        Some(Tok::Comma) => true,
        Some(Tok::LParen) => matches!(h.tok(k - 1), Some(Tok::LParen | Tok::Comma)),
        Some(Tok::RParen) => matches!(h.tok(k + 1), Some(Tok::RParen | Tok::Comma)),
        _ => letter(k) && !letter(k - 1) && !letter(k + 1),
    });
    let pair = (2..last).any(|k| h.tok(k) == Some(&Tok::LParen));
    let has = |c: Constant| (2..last).any(|k| h.tok(k) == Some(&Tok::Const(c)));
    // 番号の i の並んだ c(i, j) は、行列の成分の定義の読みがある（組の中の i だけを直す）。f(i)=… は、虚数単位での値の文
    let (e, i) = (has(Constant::E), has(Constant::I) && pair);
    // 引数が e だけの f(e)=2 は、値の文かもしれない: 右辺に e があり、f を決めた行がほかに無いときだけ
    let Some(b) = Scan::new(body) else { return Ok(None) };
    let used = (0..b.len_tokens()).any(|k| b.tok(k) == Some(&Tok::Const(Constant::E)));
    let alone = last == 3 && (!used || sheet.lines.iter().any(|l| l != line && crate::parser::definition_head(l).is_some_and(|d| d.0 == *name)));
    if !plain || !(e || i) || alone {
        return Ok(None);
    }
    let renamed = |s: &Scan| {
        let (mut out, mut from) = (String::new(), 0);
        for k in 0..s.len_tokens() {
            let new = match s.tok(k) {
                Some(Tok::Const(Constant::E)) if e => "{arg_e}",
                Some(Tok::Const(Constant::I)) if i => "{arg_i}",
                _ => continue,
            };
            out.push_str(&s.chars(from, s.start(k)));
            out.push_str(new);
            from = s.end(k);
        }
        out.push_str(&s.chars(from, s.len()));
        out
    };
    Ok(Some(format!("{}={}", renamed(&h), renamed(&b))))
}
