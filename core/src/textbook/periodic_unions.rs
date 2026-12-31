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
use crate::views::set_of_sets::{matching, name_of, outside, split};

const HEAD: &str = "@bigcup(";

pub(super) fn read(line: &str, sheet: &Sheet, notes: &mut Vec<String>) -> Read {
    if !line.contains(HEAD) {
        return Ok(None);
    }
    let marks = outside(line, |c| "=≠⊆⊂⊊⊇⊃⊋⊈⊄".contains(c));
    let named = line.split_once('=').is_some_and(|(l, _)| name_of(l).is_some() && !matches!(l.trim(), "ℤ" | "ℝ" | "ℚ"));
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
    // ℝ=… は ℝ の定義の行と読まれるので、入れ替える
    if let Some(r) = out.strip_prefix("ℝ=").filter(|_| changed).map(str::trim).map(String::from) {
        out = if r == "ℝ" { "ℝ⊆ℝ".into() } else { format!("{r}=ℝ") };
    }
    if changed {
        notes.push("区間が等しい間でくり返すので、1 つ分の長さと間を比べて、番号の無い集合にしました".into());
    }
    Ok(changed.then_some(out))
}

/// 番号の範囲 `n∈ℤ`・`n∈ℕ`・`0<=n<=∞` の、初めの番号（ℤ なら Some(None)）
pub(super) fn first(n: &str, cond: &str) -> Option<Option<i64>> {
    let t = cond.replace(' ', "");
    if let Some(r) = t.strip_prefix(n) {
        return match r.strip_prefix('∈')? {
            "ℤ" => Some(None),
            "ℕ" => Some(Some(1)),
            _ => None,
        };
    }
    let k = t.strip_suffix("<=∞").or_else(|| t.strip_suffix("<∞"))?.strip_suffix(n)?.strip_suffix("<=")?;
    k.parse().ok().map(Some)
}

/// `A_(n)` の頭なら、別の行で決めた区間（番号を n に替えたもの）と、`A_(n)` の長さ
fn numbered(text: &str, n: &str, sheet: &Sheet) -> Option<(String, usize)> {
    let at = text.find("_(")?;
    let name = name_of(&text[..at])?;
    let len = at + 1 + matching(&text[at + 1..])? + 1;
    (text[at + 2..len - 1].trim() == n).then_some(())?;
    sheet.others.iter().find_map(|l| {
        let (head, right) = l.split_once('=')?;
        let (own, index) = head.trim().strip_suffix(')')?.split_once("_(")?;
        (name_of(own)? == name).then_some(())?;
        let right = right.trim();
        crate::views::set_of_sets::round(right).filter(|e| *e == right.len() - 1)?;
        super::depends(&format!("{name}_({n})"), vec![name.clone()]);
        Some((super::index_sets::put(right, index.trim(), n)?, len))
    })
}

/// 位置 `open`（頭の後ろ）からの ⋃ の、終わりの位置と、番号の無い集合の文
fn union(line: &str, open: usize, sheet: &Sheet) -> Option<(usize, String)> {
    let close = open - 1 + matching(&line[open - 1..])?;
    let (n, cond) = line[open..close].split_once(';')?;
    let n = n.trim();
    // 初めの番号（ℤ なら無い）
    let start = first(n, cond)?;
    if sheet.params.contains_key(n) {
        return None;
    }
    let lead = line[close + 1..].len() - line[close + 1..].trim_start().len();
    let from = close + 1 + lead;
    let body = &line[from..];
    // 別の行の区間の列 A_n=(n,n+1)
    let listed = numbered(body, n, sheet);
    let (body, width) = match &listed {
        Some((t, len)) => (t.as_str(), Some(*len)),
        None => (body, None),
    };
    let end = crate::views::set_of_sets::round(body)?;
    let [a, b] = split(&body[1..end], |c| c == ',')[..] else { return None };
    let circle = a.contains("pi") || b.contains("pi");
    let ends = |t: &str| {
        // π の倍数の端は、π を文字にして、その係数で
        let e = crate::parser::parse(t).ok()?.rewrite(&|x| matches!(x, crate::parser::Expr::Const(crate::parser::Constant::Pi)).then(|| crate::parser::Expr::Var("π′".into())));
        let p = crate::judge::polynomial_of(&e, &[name_of(n)?, "π′".into()])?;
        let times = u32::from(circle);
        let c = |k: u32| p.t.iter().find(|(e, _)| e[0] == k).map_or(Rat::ZERO, |x| x.1.clone());
        (p.deg_in(0) <= 1 && p.t.keys().all(|e| e[1] == times)).then(|| (c(1), c(0)))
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
    let stop = from + width.unwrap_or(end + 1);
    // 開いた端がちょうど並ぶと、並ぶ点だけが抜ける
    let gaps = long == step && low_open && high_open;
    let unit = if circle { "pi*" } else { "" };
    let lattice = || {
        let turns = lo.clone() / step.clone();
        if !circle && *step.denominator() == dashu::integer::UBig::ONE && *turns.denominator() == dashu::integer::UBig::ONE {
            if step == Rat::ONE { "ℤ".to_string() } else { format!("{}ℤ", step.numerator()) }
        } else {
            format!("⦃{unit}({}*k+{})∣k∈ℤ⦄", x(&step), x(&lo))
        }
    };
    if let Some(k) = start {
        // 並ぶ点だけが抜ける形（ほかは、番号を消す道がある）
        let first = lo.clone() + s.clone() * Rat::from(k);
        return (gaps && s > Rat::ZERO).then(|| (stop, format!("({unit}{},∞)∖{}", x(&first), lattice())));
    }
    if gaps {
        return Some((stop, format!("ℝ∖{}", lattice())));
    }
    if long >= step {
        return Some((stop, "ℝ".into()));
    }
    let rest = format!("mod({}-{},{})", if circle { "x/pi" } else { "x" }, x(&lo), x(&step));
    let low = if low_open { format!("0<{rest}∧") } else { String::new() };
    Some((stop, format!("⦃x∣{low}{rest}{}{}⦄", if high_open { "<" } else { "<=" }, x(&long))))
}
