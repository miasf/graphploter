//! 番号で並べた終わりの無い集合の列: 上極限・下極限 $\limsup A_n$・$\liminf A_n$ と、$\bigcup_n A_n$・$\bigcap_n A_n$ を、区間の和に直す（文書 28 の 2.7a）。
//!
//! - $A_n$ は、端が番号の式の区間・有限集合（と、番号の無い集合）の ∪・∩・∖。条件 $a_n \le x \le b_n$ も区間にする
//! - 番号を周期 $p = 1, 2, \dots, 12$ で分けて、どの類でも端が収束する（か、変わらない・±∞ へ行く）$p$ を探す。類ごとの極限は、端がどちら側から
//!   近づくかで開閉が決まる区間 1 つになり、$\limsup$ はその和、$\liminf$ は共通部分（類ごとに 1 点ずつの極限があるので、∪・∩・∖ と順番を替えられる）
//! - $\bigcup_n$・$\bigcap_n$ は、類ごとに増えていく・減っていく列なら同じ道で集合に、重ならない区間の列なら [`Apart`]（長さは Σ）にする
//! - 端の近づき方は `ends.rs`。決まらなければ集合にしない（使う側が「決められません」と言う）

use super::ends::{way, Way, FAR};
pub(in crate::views) use super::ends::{compare_size, settled_signs, sign_near, Class};
use super::exprs::{self, num, var};
use crate::eval::Params;
use crate::parser::{Expr, Formula, Rel, SetE};
use crate::views::nets::{self, Net, To};

/// 調べる周期の最大
pub(in crate::views) const PERIODS: i64 = 12;
fn two(a: &SetE, b: &SetE, f: &mut dyn FnMut(&SetE) -> Option<SetE>) -> Option<(Box<SetE>, Box<SetE>)> {
    Some((Box::new(f(a)?), Box::new(f(b)?)))
}

/// 集合の演算の葉ごとに f を行う
fn leaves(s: &SetE, f: &mut dyn FnMut(&SetE) -> Option<SetE>) -> Option<SetE> {
    Some(match s {
        SetE::Union(a, b) => two(a, b, &mut |s| leaves(s, f)).map(|(a, b)| SetE::Union(a, b))?,
        SetE::Inter(a, b) => two(a, b, &mut |s| leaves(s, f)).map(|(a, b)| SetE::Inter(a, b))?,
        SetE::Diff(a, b) => two(a, b, &mut |s| leaves(s, f)).map(|(a, b)| SetE::Diff(a, b))?,
        SetE::SymDiff(a, b) => two(a, b, &mut |s| leaves(s, f)).map(|(a, b)| SetE::SymDiff(a, b))?,
        SetE::Complement(a) => SetE::Complement(Box::new(leaves(a, f)?)),
        s => f(s)?,
    })
}

fn uses(s: &SetE, name: &str) -> bool {
    let mut vars = Vec::new();
    Formula::Set(s.clone()).collect_vars(&mut vars);
    vars.iter().any(|v| v == name)
}

fn join(or: bool, items: Vec<SetE>) -> SetE {
    items
        .into_iter()
        .reduce(|a, b| if or { SetE::Union(Box::new(a), Box::new(b)) } else { SetE::Inter(Box::new(a), Box::new(b)) })
        .unwrap_or(if or { SetE::Empty } else { SetE::Numbers('ℝ') })
}

// ---------------------------------------------------------------------------
// 条件を区間に
// ---------------------------------------------------------------------------

/// x だけの条件を、区間の ∪・∩・補集合に直す（どの比べも、片側が x そのもの）。ほかの条件があれば None
fn intervals(f: &Formula, x: &str) -> Option<SetE> {
    let whole = || SetE::Numbers('ℝ');
    let ray = |e: &Expr, up: bool, open: bool| match up {
        true => SetE::Interval { lo: e.clone(), hi: num(f64::INFINITY), lo_open: open, hi_open: true },
        false => SetE::Interval { lo: num(f64::NEG_INFINITY), hi: e.clone(), lo_open: true, hi_open: open },
    };
    let is_x = |e: &Expr| matches!(e, Expr::Var(v) if v == x);
    let all = |v: &[Formula]| v.iter().map(|g| intervals(g, x)).collect::<Option<Vec<_>>>();
    Some(match f {
        Formula::True => whole(),
        Formula::False => SetE::Empty,
        Formula::And(v) => join(false, all(v)?),
        Formula::Or(v) => join(true, all(v)?),
        Formula::Not(a) => SetE::Complement(Box::new(intervals(a, x)?)),
        Formula::Ne(a, b) => SetE::Complement(Box::new(intervals(&Formula::Chain(crate::parser::Chain { exprs: vec![a.clone(), b.clone()], rels: vec![Rel::Eq], pos: vec![0, 0] }), x)?)),
        Formula::In(p, s) if is_x(p) => plain(s, x)?,
        Formula::Set(s) => plain(s, x)?,
        Formula::Chain(c) => {
            // a <= x <= b は 1 つの区間
            if let ([a, m, b], [r, s]) = (c.exprs.as_slice(), c.rels.as_slice()) {
                let small = |r: &Rel| matches!(r, Rel::Lt | Rel::Le);
                if is_x(m) && small(r) && small(s) && !a.uses_var(x) && !b.uses_var(x) {
                    return Some(SetE::Interval { lo: a.clone(), hi: b.clone(), lo_open: *r == Rel::Lt, hi_open: *s == Rel::Lt });
                }
            }
            let mut parts = Vec::new();
            for (k, r) in c.rels.iter().enumerate() {
                let (a, b) = (&c.exprs[k], &c.exprs[k + 1]);
                // x を左に
                let (e, r) = if is_x(a) && !b.uses_var(x) {
                    (b, *r)
                } else if is_x(b) && !a.uses_var(x) {
                    (a, match r {
                        Rel::Lt => Rel::Gt,
                        Rel::Le => Rel::Ge,
                        Rel::Gt => Rel::Lt,
                        Rel::Ge => Rel::Le,
                        Rel::Eq => Rel::Eq,
                    })
                } else {
                    return None;
                };
                parts.push(match r {
                    Rel::Eq => SetE::Finite(vec![e.clone()]),
                    r => ray(e, matches!(r, Rel::Gt | Rel::Ge), matches!(r, Rel::Lt | Rel::Gt)),
                });
            }
            join(false, parts)
        }
        _ => return None,
    })
}

/// 内包・名前を、区間の演算に開く（開けない葉は None）
fn plain(s: &SetE, x: &str) -> Option<SetE> {
    leaves(s, &mut |s| match s {
        SetE::Builder { point: Expr::Var(v), cond } => {
            let here = |n: &str| (n == v).then(|| var(x));
            if v == x { intervals(cond, x) } else { intervals(&crate::logic::substitute(cond, &here), x) }
        }
        SetE::Interval { .. } | SetE::Finite(_) | SetE::Empty | SetE::Numbers(_) | SetE::Named(_) => Some(s.clone()),
        _ => None,
    })
}

// ---------------------------------------------------------------------------
// 端の動き
// ---------------------------------------------------------------------------

/// 番号の式が、いつも 0 か（$c_n\cdot c_n-c_n^2$ のように、書き方が違って記号では消えないもの。標本の番号の全部で、丸めの大きさまで）
pub(in crate::views) fn vanishes(parts: &[Expr], n: &str, class: &Class, params: &Params) -> bool {
    let Some(ks) = class.samples(params) else { return false };
    let Some(v) = parts.iter().map(|e| exprs::values(e, n, &ks, params)).collect::<Option<Vec<_>>>() else { return false };
    (0..ks.len()).all(|k| {
        let (sum, size) = v.iter().fold((0.0, 0.0f64), |(s, m), c| (s + c[k], m.max(c[k].abs())));
        sum.abs() <= 1e-13 * size
    })
}

/// 葉 1 つの、類の中での極限（番号が大きくなる・文字が近づくと、どの点も入りっぱなしか、出たまま）
pub(in crate::views) fn limit_leaf(s: &SetE, n: &str, class: &Class, params: &Params) -> Option<SetE> {
    if !uses(s, n) {
        return Some(s.clone());
    }
    let go = |e: &Expr| if e.infinity_sign().is_some() { Some(Way::Still(e.clone())) } else { way(e, n, class, params) };
    match s {
        SetE::Interval { lo, hi, lo_open, hi_open } => {
            let (lo, lo_open) = match go(lo)? {
                Way::Still(e) => (e, *lo_open),
                Way::Toward(e, side) => (e, side > 0),
                Way::Away(s) if s < 0 => (num(f64::NEG_INFINITY), true),
                Way::Away(_) => return Some(SetE::Empty),
            };
            let (hi, hi_open) = match go(hi)? {
                Way::Still(e) => (e, *hi_open),
                Way::Toward(e, side) => (e, side < 0),
                Way::Away(s) if s > 0 => (num(f64::INFINITY), true),
                Way::Away(_) => return Some(SetE::Empty),
            };
            Some(SetE::Interval { lo, hi, lo_open, hi_open })
        }
        // 動いていく点は、どの x にも 1 度しか当たらない
        SetE::Finite(items) => {
            let mut kept = Vec::new();
            for e in items {
                if let Way::Still(e) = go(e)? {
                    kept.push(e);
                }
            }
            Some(if kept.is_empty() { SetE::Empty } else { SetE::Finite(kept) })
        }
        _ => None,
    }
}

/// 上極限（`upper`）・下極限の集合
fn limit_set(body: &SetE, n: &str, upper: bool, params: &Params) -> Option<SetE> {
    (1..=PERIODS).find_map(|p| {
        let parts = (0..p).map(|j| leaves(body, &mut |s| limit_leaf(s, n, &Class::Index { p, j }, params))).collect::<Option<Vec<_>>>()?;
        Some(join(upper, parts))
    })
    // 端が振動する列（周期の類・値の詰まる波）
    .or_else(|| crate::set_limit::classes(body, n, params)?.iter().map(|b| limit_set(b, n, upper, params)).collect::<Option<Vec<_>>>().map(|v| join(upper, v)))
    .or_else(|| crate::set_limit::swinging(body, n, upper, params, &|s| limit_leaf(s, n, &Class::Index { p: 1, j: 0 }, params)))
}

/// 集合の極限（[`nets`]）の、数直線の集合。実数の文字なら、近づく側ごとの極限の和（上極限）・共通部分（下極限）
pub(in crate::views) fn net_set(net: &Net, x: &str, params: &Params) -> Option<SetE> {
    if x == net.letter {
        return None;
    }
    let body = intervals(&inner_condition(&net.body, x), x)?;
    let t = net.letter.as_str();
    match &net.to {
        To::Index => limit_set(&body, t, net.upper, params),
        To::Real { to, sides, center } => {
            let one = |side: &i32| leaves(&body, &mut |s| limit_leaf(s, t, &Class::Side { to: to.clone(), side: *side }, params));
            let mut parts = sides.iter().map(one).collect::<Option<Vec<_>>>()?;
            if *center {
                parts.push(body.rewrite_exprs(&|e| matches!(e, Expr::Var(v) if v == t).then(|| to.clone())));
            }
            Some(join(net.upper, parts))
        }
    }
}

// ---------------------------------------------------------------------------
// ⋃_n・⋂_n
// ---------------------------------------------------------------------------

/// 番号の列（from, from + step, …）
#[derive(Debug, Clone, Copy, PartialEq)]
struct Count {
    from: i64,
    step: i64,
}

/// 葉が、類の中でどう変わるか: 増える（1）・減る（−1）・変わらない（0）。どちらでもなければ None
pub(in crate::views) fn growth(s: &SetE, n: &str, at: &dyn Fn(f64) -> f64, params: &Params) -> Option<i32> {
    if !uses(s, n) {
        return Some(0);
    }
    let SetE::Interval { lo, hi, .. } = s else { return None };
    let ks: Vec<f64> = (0..200).map(f64::from).chain(FAR).map(at).collect();
    // 端が増えていく（1）・減っていく（−1）
    let slope = |e: &Expr| -> Option<i32> {
        if e.infinity_sign().is_some() || !e.uses_var(n) {
            return Some(0);
        }
        let v = exprs::values(e, n, &ks, params)?;
        if v.iter().any(|v| v.is_nan()) {
            return None;
        }
        let (up, down) = (v.windows(2).any(|w| w[1] > w[0]), v.windows(2).any(|w| w[1] < w[0]));
        match (up, down) {
            (false, false) => Some(0),
            (true, false) => Some(1),
            (false, true) => Some(-1),
            _ => None,
        }
    };
    match (-slope(lo)?, slope(hi)?) {
        (0, k) | (k, 0) => Some(k),
        (a, b) if a == b => Some(a),
        _ => None,
    }
}

/// $\bigcup_n A_n$（`or`）・$\bigcap_n A_n$ を、類ごとに増える・減る列として集合に
fn whole(body: &SetE, n: &str, or: bool, count: Count, params: &Params) -> Option<SetE> {
    // ∖・補集合があると、増える向きが葉から決まらない
    fn monotone(s: &SetE, n: &str) -> bool {
        match s {
            SetE::Union(a, b) | SetE::Inter(a, b) => monotone(a, n) && monotone(b, n),
            SetE::Diff(..) | SetE::SymDiff(..) | SetE::Complement(_) => !uses(s, n),
            _ => true,
        }
    }
    if !monotone(body, n) {
        return None;
    }
    (1..=PERIODS).find_map(|p| {
        let parts = (0..p)
            .map(|j| {
                let first = count.from + count.step * j;
                let at = |m: f64| first as f64 + (count.step * p) as f64 * m;
                let mut way = 0;
                let same = leaves(body, &mut |s| {
                    let g = growth(s, n, &at, params)?;
                    if g != 0 && way == -g {
                        return None;
                    }
                    way = if way == 0 { g } else { way };
                    Some(s.clone())
                });
                same?;
                if way == 0 || (way > 0) != or {
                    // いちばん大きい（小さい）のは初めの 1 つ
                    let start = num(first as f64);
                    return Some(body.rewrite_exprs(&|e| matches!(e, Expr::Var(v) if v == n).then(|| start.clone())));
                }
                leaves(body, &mut |s| limit_leaf(s, n, &Class::Index { p: count.step * p, j: first }, params))
            })
            .collect::<Option<Vec<_>>>()?;
        Some(join(or, parts))
    })
}

// ---------------------------------------------------------------------------
// 集合の中の ⋃・⋂
// ---------------------------------------------------------------------------

/// 終わりの無い ⋃・⋂（中身を区間の演算に直したもの）
struct Endless {
    or: bool,
    n: String,
    count: Count,
    body: SetE,
}

/// 番号の条件（$n \in \mathbb N$・$1 \le n \le \infty$・$n \equiv 1$ など）が、終わりの無い等差の列なら、初めと差
pub(in crate::views) fn endless_count(n: &str, cond: &Formula, params: &Params) -> Option<(i64, i64)> {
    let mut parts = Vec::new();
    crate::relation::conjuncts(cond, &mut parts);
    let is_n = |e: &Expr| matches!(e, Expr::Var(v) if v == n);
    let mut from = f64::NEG_INFINITY;
    let mut rest = Vec::new();
    for f in parts {
        match f {
            Formula::True => {}
            Formula::In(p, SetE::Numbers('ℕ')) if is_n(&p) => from = from.max(1.0),
            Formula::In(p, SetE::Numbers('ℤ')) if is_n(&p) => {}
            Formula::Chain(c) => {
                for (k, r) in c.rels.iter().enumerate() {
                    let (a, b) = (&c.exprs[k], &c.exprs[k + 1]);
                    let (low, high, strict) = match r {
                        Rel::Lt => (a, b, true),
                        Rel::Le => (a, b, false),
                        Rel::Gt => (b, a, true),
                        Rel::Ge => (b, a, false),
                        Rel::Eq => return None,
                    };
                    if is_n(high) && !low.uses_var(n) {
                        let v = exprs::value(low, params)?;
                        from = from.max(if strict { v.floor() + 1.0 } else { v.ceil() });
                    } else if !(is_n(low) && high.infinity_sign() == Some(1)) {
                        return None;
                    }
                }
            }
            f => rest.push(f),
        }
    }
    if rest.is_empty() {
        return from.is_finite().then_some((from as i64, 1));
    }
    match crate::expand::index_set(true, &var(n), cond, params) {
        Ok((_, crate::expand::IndexSet::Arithmetic { from, step })) => Some((from, step)),
        _ => None,
    }
}

/// `x ∈ {x ∣ 条件}` を条件に（⋃・⋂ の中身は、集合の内包で包まれて来る）
fn inner_condition(f: &Formula, x: &str) -> Formula {
    let set = match f {
        Formula::In(Expr::Var(p), s) if p == x => s,
        Formula::Set(s) => s,
        f => return f.clone(),
    };
    match set {
        SetE::Builder { point: Expr::Var(v), cond } if matches!(**cond, Formula::Big { .. }) => {
            inner_condition(&crate::logic::substitute(cond, &|n: &str| (n == v).then(|| var(x))), x)
        }
        _ => f.clone(),
    }
}

fn endless(f: &Formula, x: &str, params: &Params) -> Option<Endless> {
    let Formula::Big { or, vars: Expr::Var(n), cond, body } = f else { return None };
    let body = &inner_condition(body, x);
    if matches!(body, Formula::Big { .. }) {
        return None;
    }
    let (from, step) = endless_count(n, cond, params)?;
    Some(Endless { or: *or, n: n.clone(), count: Count { from, step }, body: intervals(body, x)? })
}

/// 重ならない区間の列 $\bigcup_n [a_n, b_n]$
#[derive(Debug, Clone)]
pub(super) struct Apart {
    pub n: String,
    pub from: i64,
    pub step: i64,
    pub lo: Expr,
    pub hi: Expr,
}

/// 集合の全体が、重ならない（と標本で確かめた）区間の列なら、その列
pub(super) fn apart(s: &SetE, params: &Params) -> Option<Apart> {
    let SetE::Builder { point: Expr::Var(x), cond } = s else { return None };
    let e = endless(cond, x, params).filter(|e| e.or)?;
    let SetE::Interval { lo, hi, .. } = e.body else { return None };
    let far = (11..40).flat_map(|k| (0..4).map(move |i| f64::from(i) + 2f64.powi(k)));
    let ks: Vec<f64> = (0..2048).map(f64::from).chain(far).collect();
    let at = |m: f64| e.count.from as f64 + e.count.step as f64 * m;
    let xs: Vec<f64> = ks.iter().map(|k| at(*k)).collect();
    let (a, b) = (exprs::values(&lo, &e.n, &xs, params)?, exprs::values(&hi, &e.n, &xs, params)?);
    let whole = a.iter().zip(&b).all(|(a, b)| a.is_finite() && b.is_finite() && a <= b);
    let rising = (1..a.len()).all(|k| a[k] >= b[k - 1]);
    let falling = (1..a.len()).all(|k| b[k] <= a[k - 1]);
    // 端がちょうど触れ合う点は、長さには関わらない
    (whole && (rising || falling)).then_some(Apart { n: e.n, from: e.count.from, step: e.count.step, lo, hi })
}

/// 集合の中の終わりの無い ⋃・⋂・上極限・下極限を、区間の和に直したもの。直す所が無いか、直せなければ None
pub(super) fn open(s: &SetE, params: &Params) -> Option<SetE> {
    let deep = |s: &SetE| s.has_big() || nets::nested(s);
    if !deep(s) {
        return None;
    }
    leaves(s, &mut |s| match s {
        s if !deep(s) => Some(s.clone()),
        SetE::Builder { point: Expr::Var(x), cond } => open_condition(cond, x, params),
        _ => None,
    })
}

fn open_condition(f: &Formula, x: &str, params: &Params) -> Option<SetE> {
    let all = |v: &[Formula]| v.iter().map(|g| open_condition(g, x, params)).collect::<Option<Vec<_>>>();
    // ⋂_n ⋃_{k≥n}・⋂_{r>0} ⋃_{0<t<r} などは、上極限・下極限
    if let Some(net) = nets::read(f, params) {
        return net_set(&net, x, params);
    }
    match f {
        Formula::Big { .. } => {
            let e = endless(f, x, params)?;
            whole(&e.body, &e.n, e.or, e.count, params)
        }
        Formula::And(v) => all(v).map(|v| join(false, v)),
        Formula::Or(v) => all(v).map(|v| join(true, v)),
        Formula::Not(a) => open_condition(a, x, params).map(|a| SetE::Complement(Box::new(a))),
        f => Some(SetE::Builder { point: var(x), cond: Box::new(f.clone()) }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn opened(text: &str) -> Option<String> {
        let s = crate::parser::parse_set(text, &[]).unwrap();
        open(&s, &Params::default()).map(|s| format!("{s:?}"))
    }

    #[test]
    fn ends_know_their_side() {
        let p = Params::default();
        let way = |t: &str, p_: i64, j| way(&crate::parser::parse(t).unwrap(), "n", &Class::Index { p: p_, j }, &p);
        assert!(matches!(way("1/n", 1, 0), Some(Way::Toward(_, 1))));
        assert!(matches!(way("1-1/n", 1, 0), Some(Way::Toward(_, -1))));
        assert!(matches!(way("n", 1, 0), Some(Way::Away(1))));
        assert!(way("(-1)^n", 1, 0).is_none());
        assert!(matches!(way("(-1)^n", 2, 1), Some(Way::Still(_))));
        assert!(way("sin(n)", 12, 5).is_none());
        // 丸めで 1 になっても、1 には届かない
        assert!(matches!(way("1-e^(-n)", 1, 0), Some(Way::Toward(_, -1))));
        assert!(matches!(way("floor(5/n)", 1, 0), Some(Way::Still(_))));
    }

    #[test]
    fn unions_without_end() {
        assert!(opened("@bigcup(n; 1<=n<=∞) [0,1-1/n]").is_some());
        // 有限個・重ならない列は、集合に直さない
        assert!(opened("@bigcup(n; 1<=n<=∞) [n,n+1/2]").is_none());
        assert!(opened("[0,1]").is_none());
    }
}
