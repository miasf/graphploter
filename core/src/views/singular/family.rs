//! 判別式・終結式の行に付ける、多項式の族 $f_s(x)$ の、根の数が変わる $s$。
//!
//! 根が重なる $s$（判別式が 0 で、先頭の係数は 0 でない）と、根が無限遠へ行く $s$（先頭の係数が 0）を分けて書く。
//! 終結式 $\operatorname{Res}_x(f,f_x)$ は先頭の係数と判別式の積なので、両方で 0 になる。
//! $s$ がスライダーでも、書くのは族の全体のことなので、文は動かない

use fieldnum::trees::CollectTree as _;
use std::cell::RefCell;

use super::germ::Cx;
use super::words::{decimal, number};
use crate::exact::mpoly::MPoly;
use crate::exact::num::Rat;
use crate::exact::poly::{self, Poly};
use crate::exact::Budget;

/// 計算した判別式・終結式
#[derive(Clone)]
struct Seen {
    line: String,
    names: Vec<String>,
    x: usize,
    f: MPoly,
    discriminant: MPoly,
    /// 終結式 Res(f, f_x) で書いたか
    resultant: bool,
}

thread_local! {
    static SEEN: RefCell<Vec<Seen>> = const { RefCell::new(Vec::new()) };
}

pub(super) fn forget() {
    SEEN.with(|s| s.borrow_mut().clear());
}

/// 判別式を計算した行を覚える（[`crate::textbook::resultants`] が呼ぶ）
pub(crate) fn remember(line: &str, names: &[String], x: &str, f: &MPoly, discriminant: &MPoly, resultant: bool) {
    let Some(x) = names.iter().position(|n| n == x) else { return };
    let new = Seen { line: line.trim().into(), names: names.to_vec(), x, f: f.clone(), discriminant: discriminant.clone(), resultant };
    SEEN.with(|s| {
        let mut s = s.borrow_mut();
        if !s.iter().any(|o| o.line == new.line && o.f == new.f && o.x == new.x) {
            s.push(new);
        }
    });
}

/// 文字 s の値 1 つ
struct Value {
    exact: Option<Cx>,
    approx: f64,
}

impl Value {
    fn text(&self) -> String {
        self.exact.as_ref().map_or_else(|| format!("≈{}", decimal(self.approx)), number)
    }
}

/// 1 変数の多項式の実根と、実数でない根の数。計算が長ければ None
fn roots(p: &Poly) -> Option<(Vec<Value>, usize)> {
    let budget = Budget::new(2_000_000);
    let f = poly::factor(p, &budget);
    if !f.complete {
        return None;
    }
    let (mut out, mut other) = (Vec::new(), 0);
    for (g, _) in f.factors.iter().filter(|(g, _)| g.deg() > 0) {
        let real = crate::exact::roots::real_roots_f64(g, &budget).ok()?;
        other += g.deg() as usize - real.len();
        let exact: Vec<Option<Cx>> = match g.0.as_slice() {
            [a, b] => vec![Some(Cx::rational(-a.clone() / b))],
            [a, b, c] if real.len() == 2 => {
                let d = crate::exact::algebraic::QRad::sqrt_rational(&(b * b - Rat::from(4) * a * c));
                let mid = -b.clone() / (Rat::from(2) * c);
                let half = Rat::ONE / (Rat::from(2) * c);
                let half = if half < Rat::ZERO { -half } else { half };
                [-1, 1].map(|s| d.as_ref().map(|d| Cx { re: d.scale(&(half.clone() * Rat::from(s))), im: Cx::zero().re }.add(&Cx::rational(mid.clone())))).to_vec()
            }
            _ => vec![None; real.len()],
        };
        out.extend(real.into_iter().zip(exact).map(|(approx, exact)| Value { exact, approx }));
    }
    out.sort_by(|a, b| a.approx.total_cmp(&b.approx));
    Some((out, other))
}

fn single(p: &MPoly, v: usize) -> Option<Poly> {
    let mut c = vec![Rat::ZERO; p.deg_in(v) as usize + 1];
    for (e, a) in &p.t {
        if e.iter().enumerate().any(|(k, m)| k != v && *m > 0) {
            return None;
        }
        c[e[v] as usize] = a.clone();
    }
    Some(Poly::new(c))
}

/// 値 s を入れた x の多項式（低い次数から）
fn fibre(f: &MPoly, x: usize, s: usize, at: &Cx) -> Vec<Cx> {
    let mut c = vec![Cx::zero(); f.deg_in(x) as usize + 1];
    for (e, a) in &f.t {
        let v = (0..e[s]).fold(Cx::rational(a.clone()), |v, _| v.mul(at));
        c[e[x] as usize] = c[e[x] as usize].add(&v);
    }
    while c.last().is_some_and(Cx::is_zero) {
        c.pop();
    }
    c
}

/// 行の注。族の文字が 1 つに決まらない・1 次以下の族なら空
pub(super) fn notes(lines: &[&str]) -> Vec<String> {
    let seen: Vec<Seen> = SEEN.with(|s| s.borrow().iter().filter(|o| lines.iter().any(|l| l.trim() == o.line)).cloned().collect());
    seen.iter().filter_map(told).flatten().collect()
}

fn told(o: &Seen) -> Option<Vec<String>> {
    let used: Vec<usize> = (0..o.names.len()).filter(|k| *k != o.x && o.f.deg_in(*k) > 0).collect();
    let ([s], d) = (used.as_slice(), o.f.deg_in(o.x)) else { return None };
    if d < 2 {
        return None;
    }
    let s = *s;
    let (letter, x) = (crate::expand::screen_name(&o.names[s]), crate::expand::screen_name(&o.names[o.x]));
    let lead = MPoly { n: o.f.n, t: o.f.t.iter().filter(|(e, _)| e[o.x] == d).map(|(e, c)| { let mut e = e.clone(); e[o.x] = 0; (e, c.clone()) }).collect_tree().into() };
    let (lead, disc) = (single(&lead, s)?, single(&o.discriminant, s)?);
    if disc.is_zero() {
        return Some(vec![format!("判別式がいつも 0 なので、どの {letter} でも根が重なります")]);
    }
    let extra = |n: usize| if n == 0 { String::new() } else { format!("（ほかに、実数でない {letter} が {n} 個）") };
    // 先頭の係数が 0 の s では、判別式の 0 は「重なる」とは別の話
    let shared = poly::gcd(&lead, &disc);
    let mut only = disc.clone();
    while shared.deg() > 0 && poly::gcd(&only, &shared).deg() > 0 {
        only = only.divrem(&poly::gcd(&only, &shared)).0;
    }
    let (meet, odd) = roots(&only)?;
    let list: Vec<String> = meet
        .iter()
        .map(|v| {
            let Some(at) = &v.exact else { return format!("{letter} {}", v.text()) };
            let c: Option<Vec<Rat>> = fibre(&o.f, o.x, s, at).iter().map(Cx::as_rational).collect();
            // 重なる根は gcd(f, f′) の根
            let twice = c.map(Poly::new).and_then(|p| roots(&poly::gcd(&p, &p.deriv())));
            let where_ = match twice {
                Some((r, 0)) if !r.is_empty() => format!("（重なる根 {x} = {}）", r.iter().map(Value::text).collect::<Vec<_>>().join(", ")),
                Some((r, _)) if r.is_empty() => format!("（重なるのは、実数でない {x}）"),
                _ => String::new(),
            };
            format!("{letter} = {}{where_}", v.text())
        })
        .collect();
    let first = if list.is_empty() { format!("根が重なる実数の {letter}（判別式 = 0、先頭の係数 ≠ 0）: 無い{}", extra(odd)) } else { format!("根が重なる {letter}（判別式 = 0、先頭の係数 ≠ 0）: {}{}", list.join("、"), extra(odd)) };
    let (gone, odd) = if lead.deg() > 0 { roots(&lead)? } else { (Vec::new(), 0) };
    let list: Vec<String> = gone
        .iter()
        .map(|v| {
            let how = v.exact.as_ref().map(|at| {
                let left = fibre(&o.f, o.x, s, at);
                // 残った式の根も重なっているか
                let again = left.iter().map(Cx::as_rational).collect::<Option<Vec<_>>>().map(Poly::new).is_some_and(|p| poly::gcd(&p, &p.deriv()).deg() > 0);
                match left.len() {
                    0 => "（式の全体が 0 になる）".to_string(),
                    n => format!("（次数が {d} から {} に下がり、根が {} 個無限遠へ行く{}）", n - 1, d as usize + 1 - n, if again { "。残りの根も重なる" } else { "" }),
                }
            });
            format!("{letter} {}{}", if v.exact.is_some() { format!("= {}", v.text()) } else { v.text() }, how.unwrap_or_default())
        })
        .collect();
    let second = if lead.deg() < 1 { "先頭の係数は 0 にならない定数なので、根は無限遠へ行きません".to_string() } else if list.is_empty() { format!("根が無限遠へ行く実数の {letter}（先頭の係数 = 0）: 無い{}", extra(odd)) } else { format!("根が無限遠へ行く {letter}（先頭の係数 = 0）: {}{}", list.join("、"), extra(odd)) };
    let mut out = vec![first, second];
    if o.resultant {
        out.push(format!("{x} で微分した式との終結式は ±（先頭の係数）×（判別式）なので、上の 2 種類の {letter} の両方で 0 になります"));
    }
    Some(out)
}
