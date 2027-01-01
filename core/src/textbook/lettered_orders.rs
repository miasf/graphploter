//! 階数が文字の導関数 $f^{(m)}(0)$・$f^{(m-1)}(a)$・$\frac{d^m}{dx^m}x^3$ の $m$ を、上の行で決めた整数に。
//!
//! | 上の行 | 行 | 読み |
//! |---|---|---|
//! | $f(z)=z^3-z^5,\ m=\operatorname{ord}_0f$ | $f^{(m-1)}(0)\ne0$ | $f^{(2)}(0)\ne0$ |
//! | $m=3$ | $\frac{d^m}{dx^m}x^3=6$ | $\frac{d^3}{dx^3}x^3=6$ |
//!
//! 階数の中の文字が、全部、値の整数に決まる行で決めてあるときだけ。スライダーの文字は、今までの道が値を入れる。
//! 決めていない文字・$\sum_k$ や $\forall k$ の動く文字・負の数になる階数は、そのまま

use super::{Read, Sheet};
use crate::generic::Scan;
use crate::parser::Tok;

/// 位数を調べる、微分の回数の上限。これまでに 0 でない値が無ければ、答えない
const MOST: i64 = 200;

pub(crate) fn read(line: &str, sheet: &Sheet, notes: &mut Vec<String>) -> Read {
    Ok(opened(line.trim(), sheet, notes))
}

fn opened(t: &str, sheet: &Sheet, notes: &mut Vec<String>) -> Option<String> {
    if !t.contains("^((") && !t.contains("@diff(") || t.contains('…') {
        return None;
    }
    let s = Scan::new(t)?;
    // 階数の式の字句の範囲と、0 階のときに消す範囲
    let mut orders: Vec<(usize, usize, usize, usize)> = Vec::new();
    for k in 0..s.len_tokens() {
        match s.tok(k) {
            Some(Tok::Var(_)) if s.tok(k + 1) == Some(&Tok::Caret) && s.tok(k + 2) == Some(&Tok::LParen) && s.tok(k + 3) == Some(&Tok::LParen) => {
                let (outer, inner) = (s.close(k + 2)?, s.close(k + 3)?);
                if inner + 1 == outer && s.tok(outer + 1) == Some(&Tok::LParen) {
                    orders.push((k + 4, inner, k + 1, outer));
                }
            }
            Some(Tok::Op(o)) if o == "diff" && matches!(s.tok(k + 2), Some(Tok::Var(_))) && s.tok(k + 3) == Some(&Tok::Comma) => {
                let end = s.close(k + 1)?;
                orders.push((k + 4, end, k, end));
            }
            _ => {}
        }
    }
    let bound: Vec<&String> = (0..s.len_tokens()).filter(|k| matches!(s.tok(*k), Some(Tok::Op(o)) if o != "diff")).filter_map(|k| if let (Some(Tok::LParen), Some(Tok::Var(v))) = (s.tok(k + 1), s.tok(k + 2)) { Some(v) } else { None }).collect();
    let fixed = |n: &String| !bound.contains(&n) && !sheet.params.contains_key(n) && sheet.others.iter().any(|l| l.trim() != t && crate::parser::assigns(l, n));
    orders.retain(|(from, to, ..)| {
        let names: Vec<&String> = (*from..*to).filter_map(|k| if let Some(Tok::Var(n)) = s.tok(k) { Some(n) } else { None }).collect();
        !names.is_empty() && names.into_iter().all(fixed)
    });
    if orders.is_empty() {
        return None;
    }
    // m = ord₀ f の行は、先に位数の数に
    let others: Vec<String> = sheet.others.iter().filter(|l| l.trim() != t).cloned().collect();
    let sheet = &Sheet::new(sheet.params, &others, &[]);
    let lines: Vec<String> = others.iter().map(|l| counted(l, sheet).unwrap_or_else(|| l.clone())).collect();
    let sheet = &Sheet::new(sheet.params, &lines, &[]);
    let (mut out, mut from, mut said) = (String::new(), 0, Vec::new());
    for (a, b, first, last) in orders {
        let text = s.chars(s.start(a), s.start(b));
        let n = value(&text, sheet).filter(|v| v.fract() == 0.0 && (0.0..=1e3).contains(v))? as i64;
        if n == 0 {
            out += &s.chars(from, s.start(first));
            from = s.end(last);
        } else {
            out += &format!("{}{n}", s.chars(from, s.start(a)));
            from = s.start(b);
        }
        let note = format!("微分の回数 {} は {n}", text.split_whitespace().collect::<String>());
        if !said.contains(&note) {
            said.push(note);
        }
    }
    notes.push(format!("{}（上の行の値）", said.join("、")));
    Some(out + &s.chars(from, s.len()))
}

/// 一覧の定義の中の、式の値。数の行 `k=2` は定義の表に入らない（画面ではスライダーになる）ので、右辺を文字に入れてから
fn value(text: &str, sheet: &Sheet) -> Option<f64> {
    let mut text = text.to_string();
    for _ in 0..8 {
        let s = Scan::new(&text)?;
        let found = s.names().into_iter().find_map(|n| {
            let line = sheet.others.iter().find(|l| crate::parser::assigns(l, &n))?;
            Some((n, line.split_once('=')?.1.trim().to_string()))
        });
        let Some((n, to)) = found else { break };
        text = crate::varieties::order_sums::put(&text, &n, &to)?;
    }
    let text = text.as_str();
    crate::derivatives::with_definitions(sheet, || {
        let e = crate::parser::parse_with(text.trim(), &crate::expand::names()).ok()?;
        crate::discrete::letters::number(&e, sheet.params).map(|v| v.0)
    })
}

/// 位数の行 $m=\operatorname{ord}_af$・$m=\operatorname{ord}(f,a)$ の、関数と点
fn order(line: &str) -> Option<(String, String, String)> {
    let tight: String = line.chars().filter(|c| !c.is_whitespace()).collect();
    let (head, right) = tight.split_once('=')?;
    let rest = right.strip_prefix("{ord}")?;
    let (f, a) = if let Some(r) = rest.strip_prefix('_') {
        let (a, f) = if let Some(r) = r.strip_prefix('(') { r.split_once(')')? } else { r.split_at(r.find(|c: char| !c.is_ascii_digit())?) };
        (f.strip_prefix('(').and_then(|f| f.strip_suffix(')')).unwrap_or(f).to_string(), a.rsplit('=').next()?.to_string())
    } else {
        let (f, a) = rest.strip_prefix('(')?.strip_suffix(')')?.split_once(',')?;
        (f.to_string(), a.to_string())
    };
    (f.chars().count() == 1 && !a.is_empty()).then(|| (head.to_string(), f, a))
}

/// 位数の行を、数の行 `m=3` に。位数は、点での値が 0 でない初めの導関数の階数（テイラーの定理）
fn counted(line: &str, sheet: &Sheet) -> Option<String> {
    let (head, f, a) = order(line)?;
    sheet.others.iter().chain(&sheet.lines).any(|l| crate::parser::definition_head(l).is_some_and(|h| h.0 == f && h.1.len() == 1)).then_some(())?;
    for k in 0..MOST {
        let call = if k == 0 { format!("{f}({a})") } else { format!("{f}^(({k}))({a})") };
        let v = value(&call, sheet)?;
        if v.abs() > 1e-9 {
            return Some(format!("{head}={k}"));
        }
        // 0 か、丸めの誤差か分からない
        if v != 0.0 {
            return None;
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rows_of_orders() {
        for (t, want) in [("m= {ord}_0f", Some(("f", "0"))), ("m= {ord}_(2)(g)", Some(("g", "2"))), ("k= {ord} (f,1)", Some(("f", "1"))), ("m={ord}_(z=1)f", Some(("f", "1"))), ("m=3", None), ("n={ord}_7(2)", None)] {
            assert_eq!(order(t).map(|(_, f, a)| (f, a)).filter(|x| x.0.starts_with(char::is_alphabetic)), want.map(|(f, a)| (f.to_string(), a.to_string())), "{t}");
        }
    }
}
