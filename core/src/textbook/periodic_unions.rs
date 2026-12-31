//! 等間隔にずらした区間の和 $\bigcup_{n\in\mathbb Z}(n,n+1)$・$\bigcup_{k\in\mathbb Z}[2k,2k+1]$・$\bigcup_{n\in\mathbb N}(n,n+1)$ を、番号の無い集合に。
//!
//! 端が番号の 1 次式 $sn+a$・$sn+b$（$s$ は同じ有理数）の区間は、間隔 $\lvert s\rvert$ で同じ長さ $L=b-a$ がくり返す:
//!
//! | 長さ | $n\in\mathbb Z$ の和 |
//! |---|---|
//! | $L>\lvert s\rvert$、$L=\lvert s\rvert$ で端のどちらかが閉じている | $\mathbb R$ |
//! | $L=\lvert s\rvert$ で両端が開いている | $\mathbb R\setminus\{\lvert s\rvert k+a\mid k\in\mathbb Z\}$ |
//! | $L<\lvert s\rvert$ | $x-a$ を $\lvert s\rvert$ で割った余りの条件 |
//!
//! 等式・包含の行だけを直す（和だけの行・名前を付ける行は、番号ごとの区間を描く今までの図のまま）

use super::{Read, Sheet};
use crate::exact::num::Rat;
use crate::exact::poly::to_poly;
use crate::views::set_of_sets::{matching, name_of, outside, split};

const HEAD: &str = "@bigcup(";

pub(super) fn read(line: &str, sheet: &Sheet, notes: &mut Vec<String>) -> Read {
    if !line.contains(HEAD) {
        return Ok(None);
    }
    let marks = outside(line, |c| "=≠⊆⊂⊊⊇⊃⊋⊈⊄".contains(c));
    let named = line.split_once('=').is_some_and(|(l, _)| name_of(l).is_some());
    if marks.is_empty() || named {
        return Ok(None);
    }
    let mut out = line.to_string();
    let mut from = 0;
    let mut changed = false;
    while let Some(at) = out[from..].find(HEAD).map(|k| k + from) {
        from = at + HEAD.len();
        let Some((stop, new)) = union(&out, from, sheet) else { continue };
        // 1 つだけの辺なら、括弧は要らない
        let beside = |c: Option<char>| c.is_none_or(|c| "=≠⊆⊂⊊⊇⊃⊋⊈⊄".contains(c));
        let alone = beside(out[..at].trim_end().chars().next_back()) && beside(out[stop..].trim_start().chars().next());
        let new = if alone || new == "ℝ" { new } else { format!("({new})") };
        out.replace_range(at..stop, &new);
        from = at + new.len();
        changed = true;
    }
    if changed {
        notes.push("区間が等しい間でくり返すので、1 つ分の長さと間を比べて、番号の無い集合にしました".into());
    }
    Ok(changed.then_some(out))
}

/// 位置 `open`（頭の後ろ）からの ⋃ の、終わりの位置と、番号の無い集合の文
fn union(line: &str, open: usize, sheet: &Sheet) -> Option<(usize, String)> {
    let close = open - 1 + matching(&line[open - 1..])?;
    let (n, cond) = line[open..close].split_once(';')?;
    let n = n.trim();
    let whole = match cond.trim().strip_prefix(n)?.trim_start().strip_prefix('∈')?.trim() {
        "ℤ" => true,
        "ℕ" => false,
        _ => return None,
    };
    if sheet.params.contains_key(n) {
        return None;
    }
    let lead = line[close + 1..].len() - line[close + 1..].trim_start().len();
    let start = close + 1 + lead;
    let body = &line[start..];
    let end = crate::views::set_of_sets::round(body)?;
    let [a, b] = split(&body[1..end], |c| c == ',')[..] else { return None };
    let ends = |t: &str| {
        let p = to_poly(&crate::exact::convert_source_with(t, sheet.params, 20_000).0.ok()?.term, n)?;
        (p.deg() <= 1).then(|| (p.coefficient(1), p.coefficient(0)))
    };
    // スライダーの入った端は、値で形が変わるので直さない
    if [a, b].into_iter().filter_map(crate::generic::Scan::new).flat_map(|s| s.names()).any(|v| v != n) {
        return None;
    }
    let ((s, lo), (t, hi)) = (ends(a)?, ends(b)?);
    let (low_open, high_open) = (body.starts_with('('), body[..=end].ends_with(')'));
    if s != t || s == Rat::ZERO {
        return None;
    }
    let long = hi.clone() - lo.clone();
    if long <= Rat::ZERO {
        return None;
    }
    let step = if s < Rat::ZERO { -s.clone() } else { s.clone() };
    let x = |q: &Rat| {
        let (p, d) = (q.numerator().to_string(), q.denominator().to_string());
        if d == "1" { format!("({p})") } else { format!("(({p})/{d})") }
    };
    let stop = start + end + 1;
    // 開いた端がちょうど並ぶと、並ぶ点だけが抜ける
    let gaps = long == step && low_open && high_open;
    let lattice = || {
        let turns = lo.clone() / step.clone();
        if *step.denominator() == dashu::integer::UBig::ONE && *turns.denominator() == dashu::integer::UBig::ONE {
            if step == Rat::ONE { "ℤ".to_string() } else { format!("{}ℤ", step.numerator()) }
        } else {
            format!("⦃{}*k+{}∣k∈ℤ⦄", x(&step), x(&lo))
        }
    };
    if !whole {
        // ℕ は、並ぶ点だけが抜ける形（ほかは、番号を消す道がある）
        let first = lo.clone() + s.clone();
        return (gaps && s > Rat::ZERO).then(|| (stop, format!("({},∞)∖{}", x(&first), lattice())));
    }
    if gaps {
        return Some((stop, format!("ℝ∖{}", lattice())));
    }
    if long >= step {
        return Some((stop, "ℝ".into()));
    }
    let rest = format!("mod(x-{},{})", x(&lo), x(&step));
    let low = if low_open { format!("0<{rest}∧") } else { String::new() };
    Some((stop, format!("⦃x∣{low}{rest}{}{}⦄", if high_open { "<" } else { "<=" }, x(&long))))
}
