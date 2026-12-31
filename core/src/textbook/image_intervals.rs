//! 楕円（の内側）を動く 2 次以上の式の値の集合 $\{xy\mid x^2+y^2\le1\}=[-\frac12,\frac12]$ を、値の範囲の文に。
//!
//! 正定値の 2 次式の条件 $q\le c$・$q=c$・$q<c$ の点の集まりはつながっているので、連続な $g$ の値の集合は区間。だから $\{g\mid q\le c\}=[a,b]$ は
//! 「どの点でも $a\le g\le b$ で、$a$ も $b$ も値になる」と同じ。条件が $q<c$ のときの開いた端は「値にならないが、上限（下限）」

use super::{Read, Sheet};
use crate::exact::mpoly::MPoly;
use crate::exact::num::Rat;
use crate::views::set_of_sets::{braced, outside, split};

pub(super) fn read(line: &str, sheet: &Sheet, notes: &mut Vec<String>) -> Read {
    if !line.contains('⦃') || !line.contains('∣') {
        return Ok(None);
    }
    let marks = outside(line, |c| "=≠⊆⊂⊊⊇⊃⊋⊈⊄∪∩∖△∧∨⇒⇔∈".contains(c));
    let [(at, '=')] = marks[..] else { return Ok(None) };
    let (l, r) = (line[..at].trim(), line[at + 1..].trim());
    let Some(new) = statement(l, r, sheet).or_else(|| statement(r, l, sheet)) else { return Ok(None) };
    notes.push("条件の点の集まりはつながっているので、値の集合は区間です。端の値をとるかと、はみ出さないかを調べました".into());
    Ok(Some(new))
}

fn statement(set: &str, span: &str, sheet: &Sheet) -> Option<String> {
    let inner = braced(set)?;
    let [g, cond] = split(inner, |c| c == '∣')[..] else { return None };
    if cond.contains(['∈', '∧', '∨', ',', '⦃', '|']) {
        return None;
    }
    let (at, _) = *outside(cond, |c| "<>=".contains(c)).first()?;
    let op = ["<=", ">=", "<", ">", "="].into_iter().find(|o| cond[at..].starts_with(o))?;
    let (small, large) = (cond[..at].trim(), cond[at + op.len()..].trim());
    if large.contains(['<', '>', '=']) {
        return None;
    }
    let (small, large) = if op.starts_with('>') { (large, small) } else { (small, large) };
    let names = crate::generic::Scan::new(small)?.names();
    let taken = |n: &String| sheet.params.contains_key(n) || sheet.functions().contains_key(n) || sheet.lines.iter().any(|l| super::laws::left_name(l).as_ref() == Some(n));
    if !(2..=3).contains(&names.len()) || names.iter().any(taken) {
        return None;
    }
    let poly = |t: &str| crate::judge::polynomial_of(&crate::parser::parse(t).ok()?, &names);
    let (q, value) = (poly(small)?, poly(g)?);
    let most = |p: &MPoly| p.t.keys().map(|e| e.iter().sum::<u32>()).max().unwrap_or(0);
    // 1 次式の値は、今までの道で解ける
    if !positive(&q, names.len()) || most(&value) < 2 || poly(large)?.as_constant().is_none() {
        return None;
    }
    let end = crate::views::set_of_sets::round(span).filter(|e| *e == span.len() - 1)?;
    let [lo, hi] = split(&span[1..end], |c| c == ',')[..] else { return None };
    if lo.contains('∞') || hi.contains('∞') {
        return None;
    }
    let (low_open, high_open) = (span.starts_with('('), span.ends_with(')'));
    let heads = |q: &str| names.iter().map(|n| format!("@{q}({}) ", crate::views::written(n))).collect::<String>();
    let sign = |open: bool| if open { "<" } else { "<=" };
    let mut out = vec![format!("({}(({cond})⇒({lo}){}({g}){}({hi})))", heads("forall"), sign(low_open), sign(high_open))];
    for (open, v, best) in [(low_open, lo, "@infof"), (high_open, hi, "@supof")] {
        out.push(if open { format!("({best}(⦃({g})∣{cond}⦄)={v})") } else { format!("({}(({cond})∧({g})=({v})))", heads("exists")) });
    }
    Some(out.join("∧"))
}

/// 2 次式で、2 次の項が正定値か
fn positive(q: &MPoly, n: usize) -> bool {
    if q.t.keys().any(|e| e.iter().sum::<u32>() > 2) {
        return false;
    }
    let two = Rat::from(2);
    let entry = |i: usize, j: usize| {
        q.t.iter().find(|(e, _)| (0..n).all(|k| e[k] == u32::from(k == i) + u32::from(k == j))).map_or(Rat::ZERO, |(_, c)| if i == j { c.clone() } else { c.clone() / two.clone() })
    };
    let mut m: Vec<Vec<Rat>> = (0..n).map(|i| (0..n).map(|j| entry(i, j)).collect()).collect();
    // 掃き出しの軸が、どれも正
    for k in 0..n {
        if m[k][k] <= Rat::ZERO {
            return false;
        }
        for i in k + 1..n {
            let f = m[i][k].clone() / m[k][k].clone();
            for j in k..n {
                let v = f.clone() * m[k][j].clone();
                m[i][j] = m[i][j].clone() - v;
            }
        }
    }
    true
}
