//! 関数がまだ決まっていない行を、決まったものとして計算して「真」と言わないための、終わりの段。
//!
//! - $g(c)=0$ だけの行は 1 点での値なのに、式の上では「いつも 0 の関数」になり、$\lim_{x\to c}\frac{g(x)}{(x-c)^2}=g''(c)$ が 0 = 0 になる
//! - 決めていない $f$ の $f(z)$ は、式の上では積 $f\cdot z$ になり、$\max_{|z|\le1}|f(z)|=\max_{|z|=1}|f(z)|$ がいつでも真になる（[`inside`]。円板の最大の段が使う）
//!
//! 決めていない関数を知っている段（[`crate::derivatives`] の any_function など）が全部見た後に置く。条件がそろって答えられる行は、そちらがもう答えている

use super::{Read, Sheet};
use crate::derivatives::{answer, Answer};
use crate::generic::Scan;
use crate::parser::Tok;

pub(super) fn read(line: &str, sheet: &Sheet, _: &mut Vec<String>) -> Read {
    Ok(told(line.trim(), sheet))
}

fn told(t: &str, sheet: &Sheet) -> Option<String> {
    if let Some(f) = operated(t, sheet) {
        return Some(refusal(&f));
    }
    if t.matches('=').count() == 0 || t.contains(['⇒', '⇔', '⦃', '∀', '∃']) || t.contains("@forall") || t.contains("@exists") || !t.contains("@lim(") {
        return None;
    }
    let s = Scan::new(t)?;
    // 呼び出し f(…) の名前と、引数が文字 1 つならその字
    let calls: Vec<(String, Option<String>)> = (0..s.len_tokens())
        .filter_map(|k| {
            let Some(Tok::Var(f)) = s.tok(k) else { return None };
            let open = if s.tok(k + 1) == Some(&Tok::Prime) { s.after_primes(k) } else { k + 1 };
            let end = s.close(open).filter(|_| s.tok(open) == Some(&Tok::LParen))?;
            let one = if end == open + 2 { if let Some(Tok::Var(x)) = s.tok(open + 1) { Some(x.clone()) } else { None } } else { None };
            Some((f.clone(), one))
        })
        .collect();
    let heads: Vec<(String, Vec<String>, String)> = sheet.others.iter().filter(|l| l.trim() != t).filter_map(|l| crate::parser::definition_head(l).map(|h| (h.0, h.1, l.split_once('=').map_or(String::new(), |x| x.1.to_string())))).collect();
    let at_a_point = |f: &str| {
        let mut mine = heads.iter().filter(|h| h.0 == f).peekable();
        mine.peek().is_some() && mine.all(|(_, args, right)| matches!(args.as_slice(), [c] if c.len() == 1 && "abcdhmpqrs".contains(c.as_str()) && !crate::generic::uses(right, c)))
    };
    let unsettled = |f: &str, x: &Option<String>| at_a_point(f) && !heads.iter().any(|h| h.0 == *f && x.as_ref() == h.1.first());
    let (f, _) = calls.iter().find(|(f, x)| unsettled(f, x))?;
    Some(refusal(f))
}

/// 関数の名前 `f` が、行 `row` のほかの行にもスライダーにも無いか（画面は、行そのものも一覧に入れて渡すことがある）
fn nowhere(f: &str, row: &str, sheet: &Sheet) -> bool {
    matches!(f, "f" | "g" | "h" | "F" | "G" | "H") && !sheet.params.contains_key(f) && !sheet.others.iter().any(|l| l.trim() != row.trim() && crate::generic::uses(l, f))
}

/// 行 `row` の中身 `body` が、どこにも決めていない関数の $f(z)$ を含めば、その名前（積 $f\cdot z$ と読んで計算しないため）
pub(super) fn inside(body: &str, row: &str, sheet: &Sheet) -> Option<String> {
    let s = Scan::new(body)?;
    (0..s.len_tokens()).find_map(|k| match s.tok(k) {
        Some(Tok::Var(f)) if s.tok(k + 1) == Some(&Tok::LParen) && nowhere(f, row, sheet) => Some(f.clone()),
        _ => None,
    })
}

fn refusal(f: &str) -> String {
    let f = crate::expand::screen_name(f);
    answer(Answer { kind: format!("真か偽か、この方法では決められません（{f} がまだ決まっていません。{f} を決める行か、{f} の条件の行を足してください）"), latex: String::new() })
}

/// 値の文（数の等式・点が集合に入るか）の中の、どこにも決めていない名前で、計算すると消えるもの:
/// $(3,2)\in\{(x,y)\mid\Delta g(x,y)=0\}$ の $g$・$\int_0^{2\pi}F(c(t))\cdot c'(t)\,dt=0$ の $F$（$c$ は決めてある）・$3\in\{|Av|\mid v\in\mathbb R^2,\ |v|=1\}$ の $A$。
/// 定数と読むと、微分は 0・周回積分は 0 になり、いつでも真になる
fn operated(t: &str, sheet: &Sheet) -> Option<String> {
    if t.contains(['⇒', '⇔', '∀', '∃']) || t.starts_with("@forall") || t.starts_with("@exists") {
        return None;
    }
    let member = t.split_once('∈').is_some_and(|(a, b)| b.trim_start().starts_with('⦃') && !a.contains(['=', '⦃']));
    let path = t.starts_with("@int(") && t.contains(")'") | t.contains("'(") && t.contains('=');
    if !member && !path {
        return None;
    }
    let s = Scan::new(t)?;
    let open = |n: &str| !sheet.params.contains_key(n) && !sheet.others.iter().any(|l| l.trim() != t && crate::generic::uses(l, n));
    let defined = |n: &str| sheet.others.iter().any(|l| crate::parser::definition_head(l).is_some_and(|h| h.0 == n));
    let word = |k: usize| if let Some(Tok::Var(n)) = s.tok(k) { Some(n.as_str()) } else { None };
    let paren = |k: usize| s.tok(k) == Some(&Tok::LParen);
    (0..s.len_tokens()).find_map(|k| {
        let n = word(k)?;
        let differentiated = member && paren(k + 1) && k > 0 && matches!(s.tok(k - 1), Some(Tok::Op(o)) if o == "lap" || o == "grad");
        let along = path && paren(k + 1) && word(k + 2).is_some_and(defined) && paren(k + 3) && n.len() == 1;
        let mapped = member && n.len() == 1 && n.starts_with(|c: char| c.is_ascii_uppercase()) && word(k + 1).is_some_and(|v| (k + 2..s.len_tokens()).any(|j| word(j) == Some(v) && s.tok(j + 1) == Some(&Tok::Sym('∈')) && t.contains("]×[")));
        ((differentiated || along || mapped) && open(n)).then(|| n.to_string())
    })
}
