//! 方程式の解の個数で決めた集合 $\{x\mid\#\{t\in\mathbb R\mid t^3-3t=x\}=3\}$。条件 `#{t ∣ P(t)=x} = k` を、同じ意味の x の範囲に直す。
//!
//! 方程式を $x=Q(t)$（$Q$ は有理数係数の多項式）と解き、$Q'$ の零点で $t$ の直線を単調な区間に分ける。個数が変わるのは臨界値 $Q(t_i)$ の
//! 所だけなので、臨界値と、その間の区間ごとに数える（標本では決めない）。臨界値が式で書けないときは、読み替えない

use std::cmp::Ordering;

use super::known_names::given;
use super::{Read, Sheet};
use crate::exact::definite::cmp_points;
use crate::exact::limit::Point;
use crate::exact::poly::to_poly;
use crate::exact::diff::subst;
use crate::exact::term::Term;
use crate::functions::Func;
use crate::generic::body::Scan;
use crate::parser::{Rel, Tok};
use crate::views::set_of_sets::{bare, braced, outside, split};

/// 個数の比べ 1 つ: 書き直す字の範囲・中の集合・関係・数
struct Count {
    from: usize,
    to: usize,
    set: String,
    rel: Rel,
    number: i64,
}

/// `k` 番目の字句から始まる `abs(⦃…⦄) = 3`・`{count}(⦃…⦄) = 3`
fn count(s: &Scan, k: usize) -> Option<Count> {
    let counted = match s.tok(k)? {
        Tok::Func(Func::Abs) => true,
        Tok::Var(n) => n == "count" || n == "abs",
        _ => false,
    };
    if !counted || s.tok(k + 1) != Some(&Tok::LParen) {
        return None;
    }
    let end = s.close(k + 1)?;
    let Some(Tok::Rel(rel)) = s.tok(end + 1) else { return None };
    let Some(Tok::Num(v)) = s.tok(end + 2) else { return None };
    // 条件の終わりまでが、数 1 つ
    let last = match s.tok(end + 3) {
        None => true,
        Some(t) => matches!(t, Tok::RParen | Tok::Comma | Tok::Sym('∧' | '∨' | '⦄')),
    };
    (last && v.fract() == 0.0 && v.abs() < 1e6).then(|| Count { from: s.start(k), to: s.end(end + 2), set: s.chars(s.end(k + 1), s.start(end)), rel: *rel, number: *v as i64 })
}

/// 外の文字を x、中の文字を t にした文（厳密な式は、値の決まっていない a を読まない）
fn lettered(text: &str, outer: &str, inner: &str) -> Option<String> {
    let s = Scan::new(text)?;
    let (mut out, mut from) = (String::new(), 0);
    for k in 0..s.len_tokens() {
        let Some(Tok::Var(n)) = s.tok(k) else { continue };
        let to = if n == outer { "x" } else if n == inner { "t" } else { return None };
        out += &s.chars(from, s.start(k));
        out += to;
        from = s.end(k);
    }
    Some(out + &s.chars(from, s.len()))
}

fn term(text: &str) -> Option<Term> {
    crate::exact::convert_source_with(text, &Default::default(), 200_000).0.ok().map(|c| c.term)
}

/// 個数の条件を満たす x の範囲の文
fn spans(c: &Count, x: &str) -> Option<String> {
    let inner = braced(bare(c.set.trim()))?;
    let (bar, _) = *outside(inner, |ch| ch == '∣').first()?;
    let (t, cond) = (inner[..bar].trim(), &inner[bar + '∣'.len_utf8()..]);
    if t == x || t.chars().count() != 1 || !t.chars().all(char::is_alphabetic) {
        return None;
    }
    // 条件は、t∈ℝ と等式 1 本だけ
    let mut equation = None;
    for part in split(cond, |ch| ch == '∧' || ch == ',') {
        let p = bare(part.trim());
        if p.chars().filter(|ch| !ch.is_whitespace()).eq(format!("{t}∈ℝ").chars()) {
            continue;
        }
        if equation.replace(p).is_some() {
            return None;
        }
    }
    let (left, right) = equation?.split_once('=')?;
    if [left, right].iter().any(|e| e.contains(['=', '<', '>', '≤', '≥', '≠', '∈'])) {
        return None;
    }
    let (outer, name) = (x, x.to_string());
    let read = |e: &str| lettered(e, &name, t).and_then(|e| term(&e));
    let h = crate::exact::term::sub(read(left)?, read(right)?);
    // h = a·x + b(t)
    let (x, t) = ("x", "t");
    let (at0, at1) = (to_poly(&subst(&h, x, &Term::zero()), t)?, to_poly(&subst(&h, x, &Term::one()), t)?);
    let slope = at1.sub(&at0);
    if slope.deg() != 0 || to_poly(&subst(&h, x, &Term::int(2)), t)?.sub(&at1) != slope {
        return None;
    }
    let q = at0.scale(&(crate::exact::num::Rat::from(-1) / slope.lc()));
    if q.deg() < 1 {
        return None;
    }
    let budget = crate::exact::Budget::new(200_000);
    let turns = if q.deg() == 1 { Vec::new() } else { crate::exact::solve::real_poly_roots(&q.deriv(), &budget).ok()? };
    let body = crate::exact::poly::from_poly(&q, t);
    let mut points: Vec<Point> = turns.into_iter().map(Point::Finite).collect();
    let order = |a: &Point, b: &Point| cmp_points(a, b);
    sort(&mut points, &order)?;
    let values: Vec<Point> = points.iter().map(|p| if let Point::Finite(r) = p { Point::Finite(crate::exact::simplify::simplify(&subst(&body, t, r), &Default::default(), crate::exact::simplify::Prefer::default(), &budget)) } else { p.clone() }).collect();
    let mut levels = values.clone();
    sort(&mut levels, &order)?;
    levels.dedup_by(|a, b| order(a, b) == Some(Ordering::Equal));
    // 高さの番号: 臨界値は 2r+1、その間は 2r。±∞ は両端の外
    let rank = |v: &Point| levels.iter().position(|l| order(l, v) == Some(Ordering::Equal)).map(|r| 2 * r as i64 + 1);
    let top = 2 * levels.len() as i64 + 1;
    let up = q.lc() > crate::exact::num::Rat::ZERO;
    let first = if up == (q.deg() % 2 == 1) { -1 } else { top };
    let last = if up { top } else { -1 };
    let mut heights = vec![first];
    for v in &values {
        heights.push(rank(v)?);
    }
    heights.push(last);
    let number = |level: i64| -> i64 {
        let turning = heights[1..heights.len() - 1].iter().filter(|h| **h == level).count();
        let crossing = heights.windows(2).filter(|w| w[0].min(w[1]) < level && level < w[0].max(w[1])).count();
        (turning + crossing) as i64
    };
    let holds = |n: i64| match c.rel {
        Rel::Eq => n == c.number,
        Rel::Lt => n < c.number,
        Rel::Le => n <= c.number,
        Rel::Gt => n > c.number,
        Rel::Ge => n >= c.number,
    };
    let x = outer;
    let texts: Vec<String> = levels.iter().map(|l| if let Point::Finite(v) = l { format!("({})", crate::exact::latex::to_engine(v)) } else { String::new() }).collect();
    let good: Vec<bool> = (0..top).map(|l| holds(number(l))).collect();
    if good.iter().all(|g| *g) {
        return Some(format!("({x}={x})"));
    }
    // 続いている所を 1 つの範囲に
    let mut out: Vec<String> = Vec::new();
    let mut k = 0;
    while k < good.len() {
        if !good[k] {
            k += 1;
            continue;
        }
        let from = k;
        while k < good.len() && good[k] {
            k += 1;
        }
        let to = k - 1;
        if from == to && from % 2 == 1 {
            out.push(format!("({x}={})", texts[from / 2]));
            continue;
        }
        let mut parts = Vec::new();
        if from > 0 {
            parts.push(if from % 2 == 1 { format!("{x}>={}", texts[from / 2]) } else { format!("{x}>{}", texts[from / 2 - 1]) });
        }
        if to + 1 < good.len() {
            parts.push(if to % 2 == 1 { format!("{x}<={}", texts[to / 2]) } else { format!("{x}<{}", texts[to / 2]) });
        }
        out.push(format!("({})", parts.iter().map(|p| if parts.len() > 1 { format!("({p})") } else { p.clone() }).collect::<Vec<_>>().join("∧")));
    }
    if out.is_empty() {
        return Some(format!("({x}<{x})"));
    }
    Some(if out.len() == 1 { out.remove(0) } else { format!("({})", out.join("∨")) })
}

/// 小さい順に（比べられないものがあれば None）
fn sort(v: &mut [Point], order: &dyn Fn(&Point, &Point) -> Option<Ordering>) -> Option<()> {
    for i in 1..v.len() {
        let mut k = i;
        while k > 0 && order(&v[k - 1], &v[k])? == Ordering::Greater {
            v.swap(k - 1, k);
            k -= 1;
        }
    }
    Some(())
}

pub(super) fn read(line: &str, sheet: &Sheet, notes: &mut Vec<String>) -> Read {
    if !(line.contains("abs(") || line.contains("count")) || line.matches('⦃').count() < 2 {
        return Ok(None);
    }
    Ok(opened(line, sheet, notes))
}

fn opened(line: &str, sheet: &Sheet, notes: &mut Vec<String>) -> Option<String> {
    let s = Scan::new(line)?;
    let (mut out, mut from) = (String::new(), 0);
    // 外の集合 ⦃x ∣ …⦄ の文字と、その終わり
    let mut outer: Option<(String, usize)> = None;
    for k in 0..s.len_tokens() {
        if outer.as_ref().is_some_and(|o| k > o.1) {
            outer = None;
        }
        if let (None, Some(Tok::Sym('⦃')), Some(Tok::Var(x)), Some(Tok::Sym('∣'))) = (&outer, s.tok(k), s.tok(k + 1), s.tok(k + 2)) {
            outer = Some((x.clone(), s.close(k)?));
            continue;
        }
        let Some((x, _)) = &outer else { continue };
        if s.start(k) < from {
            continue;
        }
        let Some(c) = count(&s, k) else { continue };
        // 中の文字がスライダー・ほかの行の名前なら、その値で決まる
        if Scan::new(&c.set)?.names().iter().any(|n| n != x && given(sheet, n)) {
            continue;
        }
        let Some(new) = spans(&c, x) else { continue };
        out += &s.chars(from, c.from);
        out += &new;
        from = c.to;
        let note = "解の個数が変わるのは臨界値の所だけなので、臨界値で区切って数えました".to_string();
        if !notes.contains(&note) {
            notes.push(note);
        }
    }
    (from > 0).then(|| out + &s.chars(from, s.len()))
}
