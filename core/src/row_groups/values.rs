//! 文字の値を結論に書いた行 $a=2$（画面ではスライダー）が、上の行の条件から決まる値か。
//!
//! 1. 条件の等式（定義した関数の値 $p(1)=0$ は開く）の分母を払い、その文字だけの多項式に消去して、実数の根を全部求める。
//!    不等式の条件に合わない根を除き、残りが全部この行の値なら真、どれでもなければ偽。いくつかの 1 つなら、値を並べるだけ
//! 2. 多項式にならない条件（ベクトルの垂直・大きさ）は、同じ意味の等式 $2=a$ と $2\ne a$ を今までの段に聞く
//!
//! 条件だけからは決まらない文字（$a+b=3$ の下の $a=1$）は、値を決めた行なので何も言わない

use super::{ask, equation, filled, names, note_values, number, single, valued, Group, Told};
use crate::critical::num_text;
use crate::exact::num::{rat_of_literal, Int, Rat};
use crate::exact::Budget;
use crate::parser::{BinOp, Expr};
use crate::textbook::chance::poly::{read as fraction, Frac, Poly};

/// 変数の数（文字と、分母の逆数）
const MOST: usize = 8;
const WORK: u64 = 1_500_000;

/// 実数の文字か。$\omega$ は 1 の 3 乗根のことが多いので除く
fn letter(n: &str) -> bool {
    n.len() == 1 && n.starts_with(|c: char| c.is_ascii_lowercase()) && !matches!(n, "x" | "y" | "z" | "w" | "e" | "i")
        || ["alpha", "beta", "gamma", "delta", "lambda", "theta", "phi", "mu", "nu", "rho", "sigma", "tau"].contains(&n)
        || n.len() > 1 && n.starts_with(|c: char| c.is_ascii_lowercase()) && n[1..].bytes().all(|c| c.is_ascii_digit())
}

pub(super) fn read(group: &Group) -> Option<Told> {
    let (left, right) = equation(group.row)?;
    let name = single(left).filter(|n| letter(n))?;
    let own = values_above(group);
    let right = filled(right, &own)?;
    let value = number(&right)?;
    let conditions: Vec<String> = group.above.iter().filter(|l| valued(l).is_none()).map(|l| filled(l, &own)).collect::<Option<_>>()?;
    if conditions.is_empty() || own.iter().any(|(n, _)| *n == name) {
        return None;
    }
    // 定義の行。値を決めた行は、もう入れてある
    let lines: Vec<String> = group.lines.iter().filter(|l| equation(l).and_then(|(l, _)| single(l)).is_none_or(|n| n != name && !own.iter().any(|v| v.0 == n))).map(|l| filled(l, &own)).collect::<Option<_>>()?;
    let shown = crate::expand::screen_name(&name);
    let told = match solved(&lines, &conditions, &name) {
        Some(found) => compared(&found, &right, value, &shown),
        None => asked(&lines, &conditions, &name, &right, group, &shown),
    };
    if told.is_some() {
        note_values(group, &own);
    }
    told
}

/// 上の、値を決めた行（同じ文字が 2 度あれば、始めの行）
pub(super) fn values_above(group: &Group) -> Vec<(String, String)> {
    let mut out: Vec<(String, String)> = Vec::new();
    for (n, t) in group.above.iter().filter_map(|l| valued(l)) {
        if !out.iter().any(|(m, _)| *m == n) {
            out.push((n, t));
        }
    }
    out
}

/// 消去して求めた、文字の値
struct Found {
    /// その文字だけの多項式（係数は低い次数から）
    poly: Vec<Rat>,
    roots: Vec<f64>,
}

fn shown_value(v: f64) -> String {
    let t = num_text(v);
    let back: Option<f64> = t.replace('−', "-").parse().ok();
    if back.is_some_and(|b| (b - v).abs() > 1e-12 * (1.0 + v.abs())) { format!("約 {t}") } else { t }
}

fn compared(found: &Found, right: &str, value: f64, shown: &str) -> Option<Told> {
    let near = |r: &f64| (r - value).abs() <= 1e-6 * (1.0 + value.abs());
    let list = || found.roots.iter().map(|r| shown_value(*r)).collect::<Vec<_>>().join("、");
    match (found.roots.len(), found.roots.iter().filter(|r| near(r)).count()) {
        (0, _) => None,
        (1, 1) => {
            // 根は近似なので、値を入れて 0 になることを正確に確かめる
            exactly_zero(&found.poly, right)?.then(|| Told::new(true, format!("上の行の条件から、{shown} はこの値に決まります（真）")))
        }
        (1, 0) => Some(Told::new(false, format!("上の行の条件から決まる {shown} は {} なので、成り立たない（偽）", list()))),
        (_, 0) => Some(Told::new(false, format!("上の行の条件を満たす {shown} は {} だけなので、成り立たない（偽）", list()))),
        _ => Some(Told { truth: None, firm: false, text: format!("上の行の条件を満たす {shown} は {} で、1 つには決まりません", list()) }),
    }
}

fn exactly_zero(poly: &[Rat], right: &str) -> Option<bool> {
    let v = crate::parser::parse(right).ok()?;
    let mut sum = Expr::Num(0.0);
    for c in poly.iter().rev() {
        let n = c.to_f64().value();
        (rat_of_literal(n).as_ref() == Some(c)).then_some(())?;
        sum = Expr::Bin(BinOp::Add, Box::new(Expr::Bin(BinOp::Mul, Box::new(sum), Box::new(v.clone()))), Box::new(Expr::Num(n)));
    }
    crate::belongs::equal(&sum, &Expr::Num(0.0), &crate::eval::Params::new())
}

/// 不等式の条件 1 つ
struct Bound {
    left: Expr,
    right: Expr,
    sign: char,
    strict: bool,
}

impl Bound {
    fn read(line: &str) -> Option<Bound> {
        let t = line.replace("<=", "≤").replace(">=", "≥");
        let at = t.find(['<', '>', '≤', '≥', '≠'])?;
        let sign = t[at..].chars().next()?;
        let (l, r) = (&t[..at], &t[at + sign.len_utf8()..]);
        if r.contains(['<', '>', '≤', '≥', '≠', '=']) || l.contains('=') {
            return None;
        }
        let all = crate::expand::names();
        let side = |t: &str| crate::expand::expand(&crate::parser::parse_with(t.trim(), &all).ok()?, &crate::eval::Params::new()).ok();
        Some(Bound { left: side(l)?, right: side(r)?, sign: if sign == '≤' { '<' } else if sign == '≥' { '>' } else { sign }, strict: !matches!(sign, '≤' | '≥') })
    }

    /// 点 `at` で成り立つか。値が出なければ、除かない
    fn holds(&self, at: &[(&str, f64)]) -> bool {
        let value = |e: &Expr| crate::late::value_at(e, at, &crate::eval::Params::new());
        let (Some(l), Some(r)) = (value(&self.left), value(&self.right)) else { return true };
        let (d, slack) = (l - r, 1e-9 * (1.0 + l.abs() + r.abs()));
        match self.sign {
            '<' if self.strict => d < -slack,
            '<' => d <= slack,
            '>' if self.strict => d > slack,
            '>' => d >= -slack,
            _ => d.abs() > slack,
        }
    }
}

/// 条件の等式を、`name` だけの多項式に消去して解く。消去しても決まらなければ None
fn solved(lines: &[String], conditions: &[String], name: &str) -> Option<Found> {
    crate::expand::isolated(|| {
        let mut own = ["0=0".to_string()];
        let none = crate::eval::Params::new();
        let _defs = crate::generic::install(&lines.join("\n"), &mut own, &none).ok()?;
        let all = crate::expand::names();
        let leaf = |n: &str| letter(n).then(|| Frac::of(Poly::var(n)));
        let side = |t: &str| fraction(&crate::expand::expand(&crate::parser::parse_with(t.trim(), &all).ok()?, &none).ok()?, &leaf);
        let mut rows: Vec<Frac> = Vec::new();
        for c in conditions {
            if let Some(d) = equation(c).and_then(|(l, r)| side(l)?.sub(&side(r)?)) {
                if !d.0.is_zero() && !d.letters().is_empty() {
                    rows.push(d);
                }
            }
        }
        // 文字でつながる行だけ
        let mut letters = vec![name.to_string()];
        let mut used = vec![false; rows.len()];
        while let Some(k) = (0..rows.len()).find(|&k| !used[k] && rows[k].letters().iter().any(|n| letters.contains(n))) {
            used[k] = true;
            for n in rows[k].letters() {
                if !letters.contains(&n) {
                    letters.push(n);
                }
            }
        }
        let rows: Vec<Frac> = rows.into_iter().zip(used).filter(|(_, u)| *u).map(|(r, _)| r).collect();
        if rows.is_empty() {
            return None;
        }
        let bounds: Vec<Bound> = conditions.iter().filter_map(|c| Bound::read(c)).collect();
        // 分母 d には u d = 1
        let mut ps: Vec<Poly> = rows.iter().map(|r| r.0.clone()).collect();
        let mut order: Vec<String> = Vec::new();
        for (k, d) in rows.iter().filter(|r| !r.1.letters().is_empty()).map(|r| &r.1).enumerate() {
            let u = format!("#u{k}");
            ps.push(d.mul(&Poly::var(&u))?.sub(&Poly::num(Rat::ONE)));
            order.push(u);
        }
        // 前の変数から消えるので、求める文字は最後
        order.extend(letters[1..].iter().cloned());
        order.push(name.to_string());
        if order.len() > MOST {
            return None;
        }
        let poly = last_only(&ps, &order)?;
        let mut roots = crate::groebner::real_roots(&poly.iter().map(|c| c.to_f64().value()).collect::<Vec<_>>());
        // ほかの文字の条件も使えるように、文字が 2・3 個なら組ごとに
        if order.len() == letters.len() && (2..=3).contains(&letters.len()) && bounds.iter().any(|b| !b.holds(&[]) || uses_other(b, name)) {
            let terms: Vec<_> = ps.iter().map(|p| integral::<3>(p, &order)).collect::<Option<_>>()?;
            if let Some(points) = crate::groebner::solve_terms(&terms, order.len(), &Budget::new(WORK), f64::INFINITY) {
                let at = |p: &[f64; 3]| order.iter().enumerate().map(|(k, n)| (n.as_str(), p[k])).collect::<Vec<_>>();
                let fits: Vec<f64> = points.iter().filter(|p| bounds.iter().all(|b| b.holds(&at(p)))).map(|p| p[order.len() - 1]).collect();
                roots.retain(|r| fits.iter().any(|f| (f - r).abs() <= 1e-5 * (1.0 + r.abs())));
            }
        }
        roots.retain(|r| bounds.iter().all(|b| b.holds(&[(name, *r)])));
        Some(Found { poly, roots })
    })
}

fn uses_other(b: &Bound, name: &str) -> bool {
    let seen = std::cell::Cell::new(false);
    for e in [&b.left, &b.right] {
        let _ = e.clone().rewrite(&|e| {
            if matches!(e, Expr::Var(n) if n != name) {
                seen.set(true);
            }
            None
        });
    }
    seen.get()
}

/// 係数を整数にした項
fn integral<const N: usize>(p: &Poly, order: &[String]) -> Option<Vec<([u16; N], Int)>> {
    let mut scale = Int::ONE;
    for c in p.0.values() {
        let d: Int = c.denominator().clone().into();
        if (&scale % &d) != Int::ZERO {
            scale *= d;
        }
    }
    p.0.iter()
        .map(|(k, c)| {
            let mut at = [0u16; N];
            for (n, e) in k {
                at[order.iter().position(|m| m == n)?] = u16::try_from(*e).ok()?;
            }
            let v = c.clone() * Rat::from(scale.clone());
            v.is_int().then(|| (at, v.numerator().clone()))
        })
        .collect()
}

/// 最後の変数だけの多項式（消去イデアルの生成元）
fn last_only(ps: &[Poly], order: &[String]) -> Option<Vec<Rat>> {
    let terms: Vec<_> = ps.iter().map(|p| integral::<MOST>(p, order)).collect::<Option<_>>()?;
    let basis = crate::groebner::reduced_basis::<MOST>(terms, &Budget::new(WORK), f64::INFINITY, 200)?;
    let last = order.len() - 1;
    let alone = basis.iter().find(|p| p.iter().all(|(m, _)| m.iter().enumerate().all(|(k, e)| k == last || *e == 0)))?;
    let degree = alone.iter().map(|(m, _)| m[last]).max().filter(|d| (1..=12).contains(d))?;
    let mut out = vec![Rat::ZERO; usize::from(degree) + 1];
    for (m, c) in alone {
        out[usize::from(m[last])] = Rat::from(c.clone());
    }
    Some(out)
}

/// 同じ意味の等式を、今までの段に聞く
fn asked(lines: &[String], conditions: &[String], name: &str, right: &str, group: &Group, shown: &str) -> Option<Told> {
    // 条件にその文字が出てこなければ、決まらない
    let reaches = |l: &String| names(l).iter().any(|n| n == name);
    if !lines.iter().chain(conditions).any(reaches) {
        return None;
    }
    let all: Vec<String> = lines.iter().chain(conditions).cloned().collect();
    let none = crate::eval::Params::new();
    let word = crate::generic::body::written(name);
    let equal = ask(&all, &format!("{right}={word}"), &none, group.space)?;
    if equal.truth == Some(true) && equal.text.starts_with("成り立つ（真）") {
        return Some(Told::new(true, format!("上の行の条件から、{shown} はこの値に決まります（真）")));
    }
    // 反例が 1 つあるだけの「偽」は、ほかの値もあるという意味。どの値でも成り立たないときだけ
    let never = equal.truth == Some(false) && ["決して成り立ちません", "でも成り立ちません"].iter().any(|w| equal.text.contains(w));
    never.then(|| Told::new(false, format!("上の行の条件を満たす {shown} は、この値にならないので、成り立たない（偽）")))
}
