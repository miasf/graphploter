//! 三角関数の外に出る角: $\tan\alpha=2,\ \tan\beta=3$ と $0<\alpha<\frac\pi2,\ 0<\beta<\frac\pi2$ の下の $\alpha+\beta=\frac{3\pi}4$、
//! $0<\theta<\pi$ の下の $\sin\theta>0$。
//!
//! - 角の和の等式は、差 $D$ の $\cos D=1$ を [`super::angle_equations`] に聞き、範囲の条件から $-2\pi<D<2\pi$ なら $D=0$ と言う
//! - $\theta$・$\varphi$ だけの不等式は、上の範囲の行を ∀ の範囲にした文を、いつもの判定に渡す（座標のある行は、極座標の図の行）

use std::f64::consts::PI;

use super::angle_equations::{self, Turn};
use super::angle_ranges::{between, Limit};
use super::{Read, Sheet};
use crate::derivatives::{answer, answered, Answer};
use crate::exact::num::Rat;
use crate::generic::Scan;
use crate::parser::parse;
use crate::views::set_of_sets::split;

const ORDER: [char; 4] = ['<', '>', '≤', '≥'];

pub(crate) fn read(line: &str, sheet: &Sheet, notes: &mut Vec<String>) -> Read {
    let t = line.trim();
    if t.contains(['⇒', '⇔', '∧', '∨', '∈', '@', ',', ';', '⦃', '⟦', '[', '_', '≠', '\'']) {
        return Ok(None);
    }
    Ok(sum(t, sheet).or_else(|| ordered(t, sheet, notes)))
}

fn above<'a>(t: &str, sheet: &'a Sheet) -> Vec<&'a str> {
    let end = sheet.lines.iter().position(|l| l.trim() == t).unwrap_or(sheet.lines.len());
    sheet.lines[..end].iter().map(|l| l.trim()).filter(|l| *l != t).collect()
}

/// 角の和の等式
fn sum(t: &str, sheet: &Sheet) -> Option<String> {
    let sides = split(t, |c| c == '=');
    let [l, r] = sides.as_slice() else { return None };
    if t.contains(ORDER) {
        return None;
    }
    let d = Turn::of(&parse(l).ok()?)?.plus(&Turn::of(&parse(r).ok()?)?, &-Rat::ONE);
    let open = |n: &String| super::given_equations::letter(n) && !sheet.params.contains_key(n) && !crate::expand::is_defined(n);
    if d.letters.len() < 2 || d.plain != Rat::ZERO || !d.letters.keys().all(open) {
        return None;
    }
    let rows = above(t, sheet);
    // 差の範囲
    let f = |r: &Rat| r.to_f64().value();
    let (mut lo, mut hi) = (f(&d.pi) * PI, f(&d.pi) * PI);
    for (n, c) in &d.letters {
        let (mut a, mut b) = (f64::NEG_INFINITY, f64::INFINITY);
        for l in &rows {
            if let Some(Limit::Between(p, q)) = between(l, n, sheet) {
                (a, b) = (a.max(p), b.min(q));
            }
        }
        if !(a.is_finite() && b.is_finite() && a <= b) {
            return None;
        }
        let c = f(c);
        (lo, hi) = (lo + (c * a).min(c * b), hi + (c * a).max(c * b));
    }
    let lines: Vec<String> = rows.iter().map(|l| l.to_string()).collect();
    let whole = format!("cos(({l})-({r}))=1");
    let inner = Sheet::new(sheet.params, &lines, &[]);
    let kind = answered(&angle_equations::read(&whole, &inner, &mut Vec::new()).ok()??)?.kind;
    let kind = if kind.starts_with("成り立つ（真）") {
        // 端にちょうど 2π のあるときは、言わない
        const NEAR: f64 = 1e-9;
        if lo <= -2.0 * PI + NEAR || hi >= 2.0 * PI - NEAR {
            return None;
        }
        "成り立つ（真）。上の条件から、左辺と右辺の差の cos は 1 で、差の大きさは 2π より小さいので、差は 0 です".to_string()
    } else if kind.starts_with("成り立たない（偽）") {
        "成り立たない（偽）。上の条件を満たす角では、左辺と右辺の差の cos が 1 になりません".to_string()
    } else {
        return None;
    };
    Some(answer(Answer { kind, latex: String::new() }))
}

/// 角 θ・φ だけの不等式
fn ordered(t: &str, sheet: &Sheet, notes: &mut Vec<String>) -> Option<String> {
    if !t.contains(ORDER) {
        return None;
    }
    let names = Scan::new(t)?.names();
    if names.is_empty() || !names.iter().all(|n| matches!(n.as_str(), "theta" | "phi" | "varphi") && !sheet.params.contains_key(n) && !crate::expand::is_defined(n)) {
        return None;
    }
    if names.iter().any(|n| between(t, n, sheet).is_some()) {
        return None;
    }
    let rows = above(t, sheet);
    let (mut heads, mut unread) = (String::new(), false);
    for n in &names {
        let sets: Vec<String> = rows.iter().filter_map(|l| crate::high_rows::range_set(l, n, sheet.params)).collect();
        if sets.is_empty() {
            return None;
        }
        unread |= rows.iter().any(|l| crate::high_rows::range_set(l, n, sheet.params).is_none() && Scan::new(l).is_some_and(|s| s.names().contains(n)));
        let set = if let [one] = sets.as_slice() { one.clone() } else { sets.iter().map(|s| format!("({s})")).collect::<Vec<_>>().join("∩") };
        heads += &format!("@forall({}∈{set}) ", crate::views::written(n));
    }
    let kind = crate::expand::isolated(|| crate::judge::statement_row(&format!("{heads}{t}"), sheet.params)?.ok().map(|p| crate::expand::kind_label().unwrap_or_else(|| p.kind_label())))?;
    let truth = kind.starts_with("成り立つ（真）");
    // 読めない条件の行があれば、偽とは言わない
    if !truth && (unread || !kind.starts_with("成り立たない（偽）")) {
        return None;
    }
    notes.push("上の範囲の行を条件にしました".into());
    Some(answer(Answer { kind, latex: String::new() }))
}
