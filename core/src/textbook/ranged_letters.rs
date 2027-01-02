//! 範囲の条件を別に書いた文字のある不等式: $f(\lambda x+(1-\lambda)y)\le\lambda f(x)+(1-\lambda)f(y)\quad(0\le\lambda\le1)$、
//! 上の行 $\lambda\in[0,1]$ の下の同じ式。
//!
//! 範囲のある文字はその範囲の、座標の文字は実数の「どの値でも」の文にして、いつもの判定に聞く。真と決まったときだけ答える
//! （$0\le a\le1$ の下の $y\le ax$ は、a の値を決めれば描ける領域）。範囲の無い文字が残れば読まない

use super::{depends, Read, Sheet};
use crate::generic::{written, Scan};
use crate::views::set_of_sets::{outside, split};

/// 1 文字の範囲 $0\le\lambda\le1$・$\lambda>0$・$\lambda\in[0,1]$ の、名前と ∀ の頭
pub(super) fn range(l: &str) -> Option<(String, String)> {
    let t: String = l.chars().filter(|c| !c.is_whitespace()).collect::<String>().replace('≤', "<=").replace('≥', ">=");
    let name = |s: &str| {
        let n = Scan::new(s)?.names();
        (n.len() == 1 && written(&n[0]) == *s).then(|| n[0].clone())
    };
    let number = |s: &str| crate::equation::eval_constant(s).is_ok();
    if let Some((n, set)) = t.split_once('∈') {
        let inner = set.strip_prefix(['[', '(']).and_then(|s| s.strip_suffix([']', ')']))?;
        let ends = split(inner, |c| c == ',');
        let [a, b] = ends.as_slice() else { return None };
        (number(a) && number(b)).then_some(())?;
        let n = name(n)?;
        return Some((n.clone(), format!("@forall({}∈{set}) ", written(&n))));
    }
    // 不等号の連鎖
    let cuts = outside(&t, |c| "<>".contains(c));
    let mut parts = Vec::new();
    let mut from = 0;
    for (k, c) in &cuts {
        let equal = t[k + 1..].starts_with('=');
        parts.push((&t[from..*k], Some((*c, equal))));
        from = k + 1 + usize::from(equal);
    }
    parts.push((&t[from..], None));
    let (n, lo, hi) = match parts.as_slice() {
        [(a, Some(('<', p))), (n, Some(('<', q))), (b, None)] => (n, Some((a, p)), Some((b, q))),
        [(n, Some(('<', q))), (b, None)] if number(b) => (n, None, Some((b, q))),
        [(n, Some(('>', p))), (a, None)] if number(a) => (n, Some((a, p)), None),
        [(a, Some(('<', p))), (n, None)] if number(a) => (n, Some((a, p)), None),
        _ => return None,
    };
    if lo.is_some_and(|x| !number(x.0)) || hi.is_some_and(|x| !number(x.0)) {
        return None;
    }
    let n = name(n)?;
    let (a, p) = lo.map_or(("-∞", false), |(a, p)| (*a, *p));
    let (b, q) = hi.map_or(("∞", false), |(b, q)| (*b, *q));
    Some((n.clone(), format!("@forall({}∈{}{a},{b}{}) ", written(&n), if p { '[' } else { '(' }, if q { ']' } else { ')' })))
}

pub(crate) fn read(line: &str, sheet: &Sheet, notes: &mut Vec<String>) -> Read {
    crate::letter_kinds::real_only(line, Ok(told(line.trim(), sheet, notes)))
}

fn told(t: &str, sheet: &Sheet, notes: &mut Vec<String>) -> Option<String> {
    if t.contains(['@', '⦃', '⟦', ';', '⇒', '⇔', '∧', '∨', '=']) && !t.contains("<=") && !t.contains(">=") || t.contains(['@', '⦃', '⟦', ';', '⇒', '⇔', '∧', '∨', '∈']) && !t.contains(',') {
        return None;
    }
    // 後ろに並べた範囲
    let parts = split(t, |c| c == ',');
    let (claim, after) = parts.split_first()?;
    let signs = outside(claim, |c| "<>≤≥".contains(c));
    if signs.len() != 1 || range(claim).is_some() || claim.contains(['@', '∈', '⦃', '⟦']) {
        return None;
    }
    let mut ranges: Vec<(String, String)> = after.iter().map(|p| range(p)).collect::<Option<_>>()?;
    let others: Vec<(String, String)> = sheet.others.iter().map(|l| l.trim()).filter(|l| *l != t).filter_map(range).collect();
    let names = Scan::new(claim)?.names();
    let functions = sheet.functions();
    ranges.extend(others);
    ranges.retain(|r| names.contains(&r.0));
    (!ranges.is_empty()).then_some(())?;
    let mut heads = String::new();
    for n in &names {
        if sheet.params.contains_key(n) || functions.contains_key(n) {
            continue;
        }
        let own: Vec<&(String, String)> = ranges.iter().filter(|r| r.0 == *n).collect();
        match own.as_slice() {
            [one] => heads += &one.1,
            [] if crate::equation::coord_index(n).is_some() => heads += &format!("@forall({n}) "),
            _ => return None,
        }
    }
    let full = format!("{heads}({claim})");
    let kind = crate::derivatives::with_definitions(sheet, || crate::judge::statement_row(&full, sheet.params)?.ok().map(|p| crate::expand::kind_label().unwrap_or_else(|| p.kind_label())))?;
    kind.starts_with("成り立つ（真）").then_some(())?;
    notes.push(format!("{} は、条件の範囲のどの値でもと読みました", ranges.iter().map(|r| crate::expand::screen_name(&r.0)).collect::<Vec<_>>().join("・")));
    depends(&full, names.into_iter().filter(|n| functions.contains_key(n)).collect());
    Some(full)
}
