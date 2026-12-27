//! 関数の名前だけを分子に書いた偏微分の、点での値 $\frac{\partial f}{\partial x}(1,5)$（画面が `@argat(@diff(x) f,1,5)` と書く）。
//!
//! $\partial x$ は「$f$ の行で $x$ と名付けた引数での微分」、$(1,5)$ は引数を書いた順の値: $f(t,x)=tx^2$ なら $2tx$ の $t=1,\ x=5$ の値 10。
//! $f$ の行に無い文字は、今までどおり $(x,y,z)$ か $(u,v,w)$ の順の座標と読む

use crate::generic::Scan;
use crate::parser::Tok;
use crate::textbook::{Read, Sheet};

pub(super) const NAME: &str = "@argat(";

/// 引数を数で書いた $\frac{\partial}{\partial x}f(1,2)$ は、点での値（数を微分した 0 ではない）
pub(super) fn valued(line: &str, sheet: &Sheet) -> Option<String> {
    if !line.contains("@diff(") {
        return None;
    }
    let s = Scan::new(line)?;
    let (mut out, mut from) = (String::new(), 0);
    let mut k = 0;
    while k < s.len_tokens() {
        let start = k;
        let mut vars = Vec::new();
        while s.tok(k) == Some(&Tok::Op("diff".into())) {
            let end = s.close(k + 1)?;
            vars.push(crate::views::unwritten(s.arguments(k + 1, end).first()?.trim()));
            k = end + 1;
        }
        let Some(Tok::Var(f)) = s.tok(k).filter(|_| !vars.is_empty()) else {
            k = k.max(start + 1);
            continue;
        };
        let Some((letters, _)) = super::function(sheet, f).filter(|(l, _)| l.len() > 1 && vars.iter().all(|v| l.contains(v)) && s.tok(k + 1) == Some(&Tok::LParen)) else { continue };
        let end = s.close(k + 1)?;
        let at = s.arguments(k + 1, end);
        // 文字の入った引数 f(x, 2) は、その式の微分
        let plain = |t: &String| Scan::new(t).is_some_and(|s| s.names().iter().all(|n| sheet.params.contains_key(n)));
        if at.len() == letters.len() && at.iter().all(plain) {
            out.push_str(&s.chars(from, s.start(start)));
            out.push_str(&format!(" {NAME}{},{}) ", s.chars(s.start(start), s.end(k)), at.join(",")));
            from = s.end(end);
        }
        k = end + 1;
    }
    (from > 0).then(|| out + &s.chars(from, s.len()))
}

pub(super) fn read(line: &str, sheet: &Sheet, _: &mut Vec<String>) -> Read {
    if !line.contains(NAME) {
        return Ok(None);
    }
    let Some(s) = Scan::new(line) else { return Ok(None) };
    let (mut out, mut from) = (String::new(), 0);
    for k in 0..s.len_tokens() {
        if s.tok(k) != Some(&Tok::Op("argat".into())) || s.start(k) < from {
            continue;
        }
        let Some(end) = s.close(k + 1) else { return Ok(None) };
        let args = s.arguments(k + 1, end);
        let Some((what, point)) = args.split_first() else { return Ok(None) };
        out.push_str(&s.chars(from, s.start(k)));
        out.push_str(&opened(what, point, sheet)?);
        from = s.end(end);
    }
    out.push_str(&s.chars(from, s.len()));
    // 引数の式の中の @argat も
    Ok(Some(match read(&out, sheet, &mut Vec::new())? {
        Some(t) => t,
        None => out,
    }))
}

pub(super) fn opened(what: &str, point: &[String], sheet: &Sheet) -> Result<String, String> {
    let what = what.trim();
    let s = Scan::new(what).ok_or("式を読めません")?;
    let last = s.len_tokens().saturating_sub(1);
    let Some(Tok::Var(name)) = s.tok(last) else { return Err("微分する関数の名前を読めません".into()) };
    let mut vars: Vec<String> = Vec::new();
    for k in 0..last {
        if s.tok(k) == Some(&Tok::Op("diff".into())) {
            if let Some(v) = s.close(k + 1).and_then(|e| s.arguments(k + 1, e).into_iter().next()) {
                vars.push(crate::views::unwritten(v.trim()));
            }
        }
    }
    let n = point.len();
    let args = super::function(sheet, name).map(|f| f.0).unwrap_or_default();
    // ∂f/∂v（v は決めたベクトル）は、向き v の微分
    if let [v] = vars.as_slice() {
        if n > 1 && !args.contains(v) && super::direction::vector(sheet, v) {
            if let Some(t) = super::direction::value(name, point, &[crate::views::written(v)], sheet)? {
                return Ok(t);
            }
        }
    }
    // 4 変数以上: ほかの引数には値を入れて、1 つの文字だけの関数の微分に
    if let ([v], true) = (vars.as_slice(), n > 3 && args.len() == n) {
        if let Some(k) = args.iter().position(|a| a == v) {
            let h = super::letter(sheet, &[&point.join(",")]);
            let put: Vec<String> = point.iter().enumerate().map(|(i, p)| if i == k { h.clone() } else { p.trim().to_string() }).collect();
            let times = s.chars(0, s.start(last)).replacen(&crate::views::written(v), &h, 1);
            return Ok(format!(" @at({times}{}({}),{h},{}) ", crate::views::written(name), put.join(","), point[k].trim()));
        }
    }
    let own = super::function(sheet, name).map(|f| f.0).filter(|l| l.len() == n && vars.iter().all(|v| l.contains(v)));
    let usual = || if n == 1 { vars.first().map(|v| vec![v.clone()]) } else { [["x", "y", "z"], ["u", "v", "w"]].into_iter().map(|l| l[..n.min(3)].iter().map(|v| v.to_string()).collect::<Vec<_>>()).find(|l| l.len() == n && vars.iter().all(|v| l.contains(v))) };
    let Some(letters) = own.or_else(usual) else {
        let v = vars.iter().map(|v| crate::expand::screen_name(v)).collect::<Vec<_>>().join("・");
        let f = crate::expand::screen_name(name);
        return Err(format!("{v} が {f} の何番目の引数か決められません（{f} の行の引数の名前で微分してください）"));
    };
    let letters: Vec<String> = letters.iter().map(|l| crate::views::written(l)).collect();
    let puts: Vec<String> = letters.iter().zip(point).map(|(l, p)| format!("{l},{}", p.trim())).collect();
    Ok(format!(" @at({}{}({}),{}) ", s.chars(0, s.start(last)), crate::views::written(name), letters.join(","), puts.join(",")))
}
