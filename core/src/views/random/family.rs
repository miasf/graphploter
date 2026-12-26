//! たくさんの独立な乱数の並び $X_1,\dots,X_n\sim U(0,1)$ と、その最大・最小。
//!
//! - 宣言の左 `X_1,…,X_(n)`（$n$ はスライダーでも決めていない文字でもよい）は、番号つきの乱数 `X_(k)` と同じ。番号は並びの中だけ（[`run_of`]・[`Run`]）
//! - $\max_{1\le i\le n}X_i$ は、番号を 1 つずつ入れた最大（[`extremum`]）
//! - $P(\max_iX_i\le a)$ は「全部の $i$ で $X_i\le a$」、$P(\max_iX_i>a)$ はその残り。独立なので、分布関数の積 $F(a)^n$ になる（[`chance`]）。
//!   分布関数は $a$ の式のままなので、$F(a)=P(M\le a)$ も標本を使わない

use super::*;
use crate::parser::{Formula, SetE};

/// 並び `X_1,…,X_(n)` の初めの番号と、終わりの番号の文
#[derive(Debug, Clone, PartialEq)]
pub(super) struct Run {
    pub(super) first: i64,
    pub(super) last: String,
}

/// 宣言の番号の文字（利用者は書けない名前。母数の文字と重ならない）
pub(super) const INDEX: &str = "#index";

/// 項 1 つ `X_1`・`X_(n)`・`X_(n+1)` を、名前と番号の文に
fn item(text: &str) -> Option<(String, String)> {
    let (base, sub) = text.trim().split_once('_')?;
    let sub = match sub.strip_prefix('(') {
        Some(s) => s.strip_suffix(')')?,
        None => sub,
    };
    let base = base.trim_matches(['{', '}', ' ']);
    (!base.is_empty() && base.chars().all(char::is_alphabetic) && !sub.is_empty()).then(|| (base.to_string(), sub.trim().to_string()))
}

/// 左辺の並び `X_1,…,X_(n)`・`X_1,X_2,…,X_(n)`・`X_(1),…,X_5`。番号は … の前まで 1 つずつ増えるものだけ
pub(super) fn run_of(left: &str) -> Option<(String, Run)> {
    let items: Vec<String> = split_args(left)?.into_iter().map(|a| a.text).collect();
    let dots = items.iter().position(|t| matches!(t.trim(), "…" | "⋯" | "..."))?;
    if dots == 0 || dots + 2 != items.len() {
        return None;
    }
    let (name, last) = item(&items[dots + 1])?;
    let mut first = None;
    for (k, t) in items[..dots].iter().enumerate() {
        let (n, d) = item(t)?;
        let d: i64 = d.parse().ok()?;
        if n != name || d != *first.get_or_insert(d) + k as i64 {
            return None;
        }
    }
    Some((name, Run { first: first?, last }))
}

impl Run {
    /// 番号 `k` が並びの外なら、その誤り（終わりの番号の値が決まらなければ、確かめない）
    pub(super) fn check(&self, x: &mut Expander, name: &str, k: f64) -> Result<(), String> {
        let last = crate::parser::parse_with(&self.last, &crate::expand::names()).ok().and_then(|e| x.scalar(&e).ok()).and_then(|e| constant(&e, x.params));
        let shown = if self.last.parse::<i64>().is_ok() { String::new() } else { last.map_or(String::new(), |v| format!("（{} = {}）", self.last, short(v))) };
        if k < self.first as f64 || last.is_some_and(|v| k > v) {
            return Err(format!("乱数の並びは {name}_{} から {name}_{}{shown} までです（{name}_{} はありません）", self.first, self.last, short(k)));
        }
        Ok(())
    }
}

/// 式に、乱数の名前（番号つき `X_(i)` も）があるか
fn uses_random(e: &Expr) -> bool {
    let defs = current_defs();
    let mut found = false;
    walk(e, &mut |n| {
        found |= matches!(n, Expr::Var(v) | Expr::Index { name: v, .. } if random_claim(&defs.views, v));
        found
    });
    found
}

const ENDLESS: &str = "乱数の最大・最小は、番号の範囲に終わりのあるものだけ計算できます（max_{1 ≤ i ≤ n} X_i の n にスライダーの行を足してください）";

/// `@maxof(…)` の引数が、番号の範囲を動く乱数の最大・最小か（ほかは今までの道）
pub(crate) fn over_numbers(args: &[Expr]) -> bool {
    let [Expr::Cond(f)] = args else { return false };
    let Formula::Set(SetE::Builder { point, cond }) = &**f else { return false };
    let mut parts = Vec::new();
    crate::relation::conjuncts(cond, &mut parts);
    let whole = |s: &SetE| matches!(s, SetE::Numbers('ℤ' | 'ℕ'));
    let numbered = parts.iter().any(|p| match p {
        Formula::In(Expr::Var(_), SetE::Inter(a, b)) => whole(a) || whole(b),
        Formula::In(Expr::Var(_), s) => whole(s) || matches!(s, SetE::Finite(_)),
        _ => false,
    });
    numbered && parts.iter().all(|p| matches!(p, Formula::In(..) | Formula::Chain(_) | Formula::Ne(..))) && uses_random(point)
}

/// 番号の範囲 $1\le i\le n$・$i\in\{1,3,4\}$ の数の並び（ほかの条件 $i\ne2$ に合うものだけ）。続いた値の範囲など、番号でなければ `None`
fn numbers(x: &mut Expander, k: &str, base: &SetE, more: &[Formula]) -> Option<Result<Vec<f64>, String>> {
    let mut value = |e: &Expr| {
        let e = x.scalar(e)?;
        constant(&e, x.params).ok_or_else(|| unknown(&e, x.params, "番号の範囲の端"))
    };
    let all: Result<Vec<f64>, String> = match base {
        SetE::Finite(v) => v.iter().map(&mut value).collect(),
        SetE::Inter(a, b) => {
            let ((SetE::Numbers('ℤ' | 'ℕ'), SetE::Interval { lo, hi, lo_open, hi_open }) | (SetE::Interval { lo, hi, lo_open, hi_open }, SetE::Numbers('ℤ' | 'ℕ'))) = (&**a, &**b) else { return None };
            if lo.infinity_sign().or(hi.infinity_sign()).is_some() {
                return Some(Err(ENDLESS.into()));
            }
            value(lo).and_then(|l| Ok((l, value(hi)?))).map(|(l, h)| {
                // 書いた数の丸めで、端の番号を落とさない
                let from = (l - 1e-9).ceil() + f64::from(u8::from(*lo_open && (l - l.round()).abs() <= 1e-9));
                let to = (h + 1e-9).floor() - f64::from(u8::from(*hi_open && (h - h.round()).abs() <= 1e-9));
                std::iter::successors(Some(from), |v| Some(v + 1.0)).take_while(|v| *v <= to).collect()
            })
        }
        SetE::Numbers('ℤ' | 'ℕ') => Err(ENDLESS.into()),
        _ => return None,
    };
    let all = match all {
        Ok(v) => v,
        Err(e) => return Some(Err(e)),
    };
    let mut kept = Vec::new();
    for v in all {
        let mut holds = true;
        for f in more {
            let f = crate::logic::substitute(f, &|n: &str| (n == k).then(|| num(v)));
            let (exprs, rels) = match &f {
                Formula::Chain(c) => (c.exprs.clone(), Some(c.rels.clone())),
                Formula::Ne(a, b) => (vec![a.clone(), b.clone()], None),
                _ => return None,
            };
            let v: Vec<f64> = match exprs.iter().map(&mut value).collect() {
                Ok(v) => v,
                Err(e) => return Some(Err(e)),
            };
            holds &= match rels {
                None => (v[0] - v[1]).abs() > 1e-9,
                Some(r) => v.windows(2).zip(r).all(|(w, r)| match r {
                    Rel::Eq => (w[0] - w[1]).abs() <= 1e-9,
                    Rel::Lt => w[0] < w[1] - 1e-9,
                    Rel::Le => w[0] <= w[1] + 1e-9,
                    Rel::Gt => w[0] > w[1] + 1e-9,
                    Rel::Ge => w[0] >= w[1] - 1e-9,
                }),
            };
        }
        if holds {
            kept.push(v);
        }
    }
    Some(Ok(kept))
}

/// 番号の動く最大・最小 $\max_{1\le i\le n}X_i$（`@maxof(…)` の引数）。中身が乱数でなければ `None`（今までの道）
pub(crate) fn extremum(x: &mut Expander, op: &str, args: &[Expr]) -> Option<Result<Val, String>> {
    let [Expr::Cond(f)] = args else { return None };
    let Formula::Set(SetE::Builder { point, cond }) = &**f else { return None };
    if !uses_random(point) {
        return None;
    }
    let mut parts = Vec::new();
    crate::relation::conjuncts(cond, &mut parts);
    let at = parts.iter().position(|p| matches!(p, Formula::In(Expr::Var(_), _)))?;
    let Formula::In(Expr::Var(k), base) = parts.remove(at) else { return None };
    let numbers = match numbers(x, &k, &base, &parts)? {
        Ok(v) => v,
        Err(e) => return Some(Err(e)),
    };
    if numbers.is_empty() {
        return Some(Err("最大・最小を取る番号が 1 つもありません（範囲の終わりを、初めの番号以上にしてください）".into()));
    }
    let pick = if matches!(op, "maxof" | "supof") { Func::Max } else { Func::Min };
    let terms: Result<Vec<Expr>, String> = numbers.iter().map(|v| x.scalar(&point.substitute(&|n| (n == k).then(|| num(*v))))).collect();
    Some(terms.map(|t| Val::S(balanced(t, pick))))
}

/// 平衡のとれた木で max・min を取る（項が多くても深くならない）
fn balanced(mut terms: Vec<Expr>, f: Func) -> Expr {
    while terms.len() > 1 {
        let mut next = Vec::with_capacity(terms.len().div_ceil(2));
        let mut it = terms.into_iter();
        while let Some(a) = it.next() {
            next.push(match it.next() {
                Some(b) => call(f, vec![a, b]),
                None => a,
            });
        }
        terms = next;
    }
    terms.pop().unwrap_or(num(0.0))
}

fn is_pick(e: &Expr) -> bool {
    matches!(e, Expr::Call(Func::Max | Func::Min, _)) && random(e)
}

/// 同じ種類の max・min の入れ子を、中身の並びに
fn flat(e: &Expr, f: Func, out: &mut Vec<Expr>) {
    match e {
        Expr::Call(g, args) if *g == f => args.iter().for_each(|a| flat(a, f, out)),
        e => {
            if !out.contains(e) {
                out.push(e.clone());
            }
        }
    }
}

/// 余裕 `rest + d·max(…)` の、最大・最小の並び（符号に合わせて (rest, d, 並び, 全部で成り立つか)）。最大・最小が 1 つだけでなければ `None`
fn picked(margin: &Expr, params: &Params) -> Option<(Expr, f64, Vec<Expr>, bool)> {
    let l = linear(margin, params, &|e| is_draw(e) || is_pick(e))?;
    let [(Expr::Call(f, args), d)] = l.terms.as_slice() else { return None };
    if !matches!(f, Func::Max | Func::Min) || *d == 0.0 {
        return None;
    }
    let mut all = Vec::new();
    args.iter().for_each(|a| flat(a, *f, &mut all));
    // c − max ≥ 0 と min − c ≥ 0 は、全部の中身で。max − c ≥ 0 は、どれかで
    Some((l.rest, *d, all, (*f == Func::Max) == (*d < 0.0)))
}

/// 最大・最小の入った条件（「かつ」）の、正確な確率の式。最大・最小が無い・この形でなければ `None`
pub(super) fn chance(margins: &[(Expr, bool)], params: &Params) -> Option<Expr> {
    if !margins.iter().any(|(m, _)| {
        let mut found = false;
        walk(m, &mut |e| {
            found |= is_pick(e);
            found
        });
        found
    }) {
        return None;
    }
    let mut out: Vec<(Expr, bool)> = Vec::new();
    let mut todo: Vec<(Expr, bool)> = margins.iter().rev().cloned().collect();
    while let Some((m, strict)) = todo.pop() {
        let Some((rest, d, all, every)) = picked(&m, params) else {
            out.push((m, strict));
            continue;
        };
        if every {
            todo.extend(all.into_iter().rev().map(|a| (add(rest.clone(), mul(num(d), a)), strict)));
        } else if margins.len() == 1 && out.is_empty() && todo.is_empty() {
            // どれかで成り立つ確率 = 1 − 全部で成り立たない確率
            let against = Expr::Neg(Box::new(m));
            return Some(sub(num(1.0), chance(&[(against, !strict)], params)?));
        } else {
            return None;
        }
    }
    exact_prob(&out, params)
}
