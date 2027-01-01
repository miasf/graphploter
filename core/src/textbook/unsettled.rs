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
    let f = crate::expand::screen_name(f);
    Some(answer(Answer { kind: format!("真か偽か、この方法では決められません（{f} がまだ決まっていません。{f}(x) = … の行か、{f} の条件の行を足してください）"), latex: String::new() }))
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
