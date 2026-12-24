//! 集合の極限を、和集合・共通部分の定義どおりに書いた形（文書 34 の「集合の極限の書き方」）。
//!
//! - 番号: $\limsup_{n\to\infty}A_n=\bigcap_{n\ge1}\bigcup_{k\ge n}A_k$、$\liminf_{n\to\infty}A_n=\bigcup_{n\ge1}\bigcap_{k\ge n}A_k$
//! - 実数の文字: $\limsup_{t\to a}A_t=\bigcap_{r>0}\bigcup_{0<\lvert t-a\rvert<r}A_t$、$\liminf$ は ⋃⋂。右は $a<t<a+r$、左は $a-r<t<a$、
//!   $t\to\infty$ は $t>r$
//!
//! 記号 `@limsup(t,0,1) A_(t)` は [`definition`] がこの形の式にし、手で書いた ⋂⋃ と、量化で書いた $\forall n\,\exists k\ge n$ は [`read`] が同じ
//! [`Net`] に読む。それで、どの書き方でも同じ集合になる。読むのは、外側の文字を動かすと内側の範囲がいくらでも狭く（遠く）なるときだけ
//!
//! 内側の範囲に近づく先そのものが入っていれば（$\lvert t-a\rvert<r$）、$A_a$ も ⋃ に足す・⋂ に掛ける

use crate::diff::{add, mul, sub};
use crate::eval::Params;
use crate::functions::Func;
use crate::parser::{Expr, Formula, Rel, SetE};

/// 近づき方
#[derive(Debug, Clone)]
pub(crate) enum To {
    /// 番号 → ∞
    Index,
    /// 実数の文字 → `to`（±∞ でもよい）。`sides` は近づく側（右 1・左 −1）、`center` は `to` そのものも範囲に入るか
    Real { to: Expr, sides: Vec<i32>, center: bool },
}

/// 集合の極限 1 つ
#[derive(Debug, Clone)]
pub(crate) struct Net {
    /// 上極限か（⋂⋃）
    pub upper: bool,
    pub letter: String,
    pub to: To,
    pub body: Formula,
}

fn num(v: f64) -> Expr {
    Expr::Num(v)
}

fn var(v: &str) -> Expr {
    Expr::Var(v.into())
}

fn put(e: &Expr, v: &str, to: &Expr) -> Expr {
    e.substitute(&|w: &str| (w == v).then(|| to.clone()))
}

fn mentions(f: &Formula, v: &str) -> bool {
    let mut vars = Vec::new();
    f.collect_vars(&mut vars);
    vars.iter().any(|w| w == v)
}

/// 文字が、束縛した所も入れて、どこかに書いてあるか
pub(crate) fn written(f: &Formula, v: &str) -> bool {
    let found = std::cell::Cell::new(false);
    let _ = f.rewrite_exprs(&|e| {
        found.set(found.get() || matches!(e, Expr::Var(w) if w == v));
        None
    });
    found.get()
}

/// ふつう番号に使う文字か（$n\to\infty$ は番号、$t\to\infty$ は実数）
pub(crate) fn index_letter(v: &str) -> bool {
    let head = v.trim_start_matches('{').split(['_', '′', '\'', '#']).next().unwrap_or(v);
    matches!(head.trim_end_matches(|c: char| c.is_ascii_digit()), "i" | "j" | "k" | "l" | "m" | "n" | "p" | "q" | "kk" | "K" | "L" | "M" | "N")
}

// ---------------------------------------------------------------------------
// 記号から定義の形へ
// ---------------------------------------------------------------------------

/// 実数の文字 `t` の上極限（`upper`）・下極限を、定義の ⋂⋃・⋃⋂ に（`side` は右 1・左 −1・両側 0）
pub(crate) fn definition(upper: bool, t: &str, to: &Expr, side: i32, body: Formula) -> Formula {
    let r = ["r", "s", "h", "q"].iter().find(|c| **c != t && !to.uses_var(c) && !written(&body, c)).map_or_else(|| crate::bound::fresh(0, "r"), |c| c.to_string());
    let open = |lo: Expr, hi: Expr| Formula::In(var(t), SetE::Interval { lo, hi, lo_open: true, hi_open: true });
    let inf = || num(f64::INFINITY);
    let (left, right) = (|| sub(to.clone(), var(&r)), || add(to.clone(), var(&r)));
    let near = match (to.infinity_sign(), side) {
        (Some(s), _) if s > 0 => open(var(&r), inf()),
        (Some(_), _) => open(num(f64::NEG_INFINITY), sub(num(0.0), var(&r))),
        (None, 1) => open(to.clone(), right()),
        (None, -1) => open(left(), to.clone()),
        _ => Formula::And(vec![open(left(), right()), Formula::Ne(var(t), to.clone())]),
    };
    let inner = Formula::Big { or: upper, vars: var(t), cond: Box::new(near), body: Box::new(body) };
    let positive = Formula::In(var(&r), SetE::Interval { lo: num(0.0), hi: inf(), lo_open: true, hi_open: true });
    Formula::Big { or: !upper, vars: var(&r), cond: Box::new(positive), body: Box::new(inner) }
}

// ---------------------------------------------------------------------------
// 定義の形を読む
// ---------------------------------------------------------------------------

/// 文字の範囲
#[derive(Default)]
struct Range {
    /// 整数と書いてある
    whole: bool,
    /// 実数の範囲と書いてある
    real: bool,
    lo: Vec<(Expr, bool)>,
    hi: Vec<(Expr, bool)>,
    /// 除いた点
    hole: Option<Expr>,
}

impl Range {
    fn end(&mut self, e: &Expr, open: bool, low: bool) {
        if e.infinity_sign().is_none() {
            if low { &mut self.lo } else { &mut self.hi }.push((e.clone(), open));
        }
    }

    fn set(&mut self, s: &SetE) -> Option<()> {
        match s {
            SetE::Numbers('ℝ') => self.real = true,
            SetE::Numbers('ℤ') => self.whole = true,
            SetE::Numbers('ℕ') => {
                self.whole = true;
                self.lo.push((num(1.0), false));
            }
            SetE::Interval { lo, hi, lo_open, hi_open } => {
                self.real = true;
                self.end(lo, *lo_open, true);
                self.end(hi, *hi_open, false);
            }
            SetE::Inter(a, b) => {
                self.set(a)?;
                self.set(b)?;
            }
            SetE::Diff(a, b) => {
                self.set(a)?;
                let SetE::Finite(v) = &**b else { return None };
                let [c] = v.as_slice() else { return None };
                self.hole = Some(c.clone());
            }
            _ => return None,
        }
        Some(())
    }

    /// 比べ $a<b$（`open` でなければ $\le$）
    fn compare(&mut self, v: &str, a: &Expr, b: &Expr, open: bool) -> Option<()> {
        let is_v = |e: &Expr| matches!(e, Expr::Var(w) if w == v);
        if is_v(a) && !b.uses_var(v) {
            self.end(b, open, false);
        } else if is_v(b) && !a.uses_var(v) {
            self.end(a, open, true);
        } else if let (Some(c), false) = (center(a, v), b.uses_var(v)) {
            // |t − c| < ρ
            self.end(&sub(c.clone(), b.clone()), open, true);
            self.end(&add(c, b.clone()), open, false);
        } else if let (Some(c), Expr::Num(0.0), true) = (center(b, v), a, open) {
            self.hole = Some(c);
        } else {
            return None;
        }
        Some(())
    }
}

/// $\lvert t-c\rvert$ の c
fn center(e: &Expr, v: &str) -> Option<Expr> {
    let Expr::Call(Func::Abs, a) = e else { return None };
    let u = &a[0];
    let slope = crate::belongs::exact_rational(&crate::diff::diff(u, v).ok()?, &Params::default())?;
    let one = crate::exact::num::Rat::ONE;
    let at = put(u, v, &num(0.0));
    if slope == one {
        Some(sub(num(0.0), at))
    } else if slope == -one {
        Some(at)
    } else {
        None
    }
}

fn range(v: &str, cond: &Formula) -> Option<Range> {
    let mut parts = Vec::new();
    crate::relation::conjuncts(cond, &mut parts);
    let mut out = Range::default();
    let is_v = |e: &Expr| matches!(e, Expr::Var(w) if w == v);
    for f in &parts {
        match f {
            Formula::True => {}
            Formula::In(p, s) if is_v(p) => out.set(s)?,
            Formula::Ne(a, b) if is_v(a) && !b.uses_var(v) => out.hole = Some(b.clone()),
            Formula::Chain(c) => {
                for (k, r) in c.rels.iter().enumerate() {
                    let (a, b) = (&c.exprs[k], &c.exprs[k + 1]);
                    match r {
                        Rel::Lt | Rel::Le => out.compare(v, a, b, *r == Rel::Lt)?,
                        Rel::Gt | Rel::Ge => out.compare(v, b, a, *r == Rel::Gt)?,
                        Rel::Eq => return None,
                    }
                }
            }
            _ => return None,
        }
    }
    Some(out)
}

/// ⋃・∃（真）か ⋂・∀ の 1 段: 文字・範囲の条件・中身
fn level(f: &Formula) -> Option<(bool, String, Formula, Formula)> {
    match f {
        Formula::Big { or, vars: Expr::Var(v), cond, body } => Some((*or, v.clone(), (**cond).clone(), unwrapped(body))),
        Formula::Quant { exists, var: v, range, body } => {
            let set = range.as_deref().cloned().unwrap_or(SetE::Numbers('ℝ'));
            let own = Formula::In(var(v), set);
            // 範囲の続きの条件 ∃k (k ≥ n ∧ …)・∀k (k ≥ n ⇒ …)
            let only = |g: &Formula| !matches!(g, Formula::Quant { .. } | Formula::Big { .. }) && range_only(g, v);
            let (more, rest): (Vec<Formula>, Formula) = match (&**body, exists) {
                (Formula::And(w), true) => {
                    let (a, b): (Vec<Formula>, Vec<Formula>) = w.iter().cloned().partition(only);
                    (a, if b.len() == 1 { b.into_iter().next()? } else { Formula::And(b) })
                }
                (Formula::Implies(m, b), false) if only(m) => (vec![(**m).clone()], (**b).clone()),
                (b, _) => (Vec::new(), b.clone()),
            };
            Some((*exists, v.clone(), Formula::And(std::iter::once(own).chain(more).collect()), unwrapped(&rest)))
        }
        _ => None,
    }
}

/// 文字の範囲だけを書いた条件か
fn range_only(f: &Formula, v: &str) -> bool {
    mentions(f, v) && range(v, f).is_some()
}

/// 点を集合に包んだ所属 `p ∈ {p ∣ ⋃ …}` の中の ⋃・⋂
fn unwrapped(f: &Formula) -> Formula {
    let deep = |g: &Formula| matches!(g, Formula::Big { .. } | Formula::Quant { .. });
    match f {
        Formula::In(Expr::Var(p), SetE::Builder { point: Expr::Var(q), cond }) if deep(cond) => {
            if p == q { (**cond).clone() } else { crate::logic::substitute(cond, &|n: &str| (n == q).then(|| var(p))) }
        }
        Formula::In(p, SetE::Builder { point, cond }) if p == point && deep(cond) => (**cond).clone(),
        Formula::Set(SetE::Builder { cond, .. }) if deep(cond) => (**cond).clone(),
        f => f.clone(),
    }
}

/// 実数の範囲を動く文字の 1 次式の、傾きの符号
fn slope(e: &Expr, v: &str, params: &Params) -> Option<i32> {
    let d = crate::diff::diff(e, v).ok().filter(|d| !d.uses_var(v))?;
    crate::belongs::order(&d, &num(0.0), params)
}

fn is_zero(e: &Expr, params: &Params) -> bool {
    crate::belongs::order(e, &num(0.0), params) == Some(0)
}

/// 外側の文字
struct Outer {
    v: String,
    range: Range,
    whole: bool,
}

impl Outer {
    /// 整数なら、初めの番号
    fn first(&self, params: &Params) -> Option<i64> {
        let mut from: Option<i64> = None;
        for (e, open) in &self.range.lo {
            let q = crate::belongs::exact_rational(e, params)?;
            let least = if *open { q.floor() + crate::exact::num::Int::ONE } else { q.ceil() };
            let least = i64::try_from(&least).ok()?;
            from = Some(from.map_or(least, |f| f.max(least)));
        }
        from
    }

    /// 幅 `e` が、どの所でも正で、いくらでも 0 に近くなる
    fn shrinks(&self, e: &Expr, params: &Params) -> bool {
        if !e.uses_var(&self.v) || self.range.hole.is_some() {
            return false;
        }
        if self.whole {
            return self.range.hi.is_empty() && self.first(params).is_some_and(|from| crate::logic::endless::falls_to_zero(e, &self.v, from, params));
        }
        let start = |ends: &[(Expr, bool)]| match ends {
            [(c, true)] => is_zero(&put(e, &self.v, c), params),
            _ => false,
        };
        match slope(e, &self.v, params) {
            Some(1) => start(&self.range.lo),
            Some(-1) => start(&self.range.hi),
            _ => false,
        }
    }

    /// 端 `e` が、いくらでも大きくなる
    fn grows(&self, e: &Expr, params: &Params) -> bool {
        if !e.uses_var(&self.v) || !self.range.hi.is_empty() {
            return false;
        }
        if self.whole {
            return crate::logic::endless::rises_without_end(e, &self.v, self.first(params).unwrap_or(1), params);
        }
        slope(e, &self.v, params) == Some(1)
    }
}

/// 条件が、集合の極限の定義の形なら、その極限
pub(crate) fn read(f: &Formula, params: &Params) -> Option<Net> {
    let (or, v, outer, inside) = level(f)?;
    let (or_in, t, inner, body) = level(&inside)?;
    if or == or_in || v == t || mentions(&body, &v) || !mentions(&inner, &v) {
        return None;
    }
    let range_out = range(&v, &outer)?;
    let near = range(&t, &inner)?;
    let whole = range_out.whole || !range_out.real && index_letter(&v);
    let outer = Outer { v, range: range_out, whole };
    let net = |to: To| Some(Net { upper: or_in, letter: t.clone(), to, body: body.clone() });
    let moves = |e: &Expr| e.uses_var(&outer.v);
    if near.whole || !near.real && index_letter(&t) {
        // k ≥ n。ほかの下の端（k ∈ ℕ）は、遠くでは効かない
        let mut ends = near.lo.iter().filter(|(e, _)| moves(e));
        let (Some((e, _)), None) = (ends.next(), ends.next()) else { return None };
        return (near.hi.is_empty() && near.hole.is_none() && outer.grows(e, params)).then(|| net(To::Index)).flatten();
    }
    let real = |to: Expr, sides: &[i32], center: bool| net(To::Real { to, sides: sides.to_vec(), center });
    match (near.lo.as_slice(), near.hi.as_slice()) {
        ([(a, open)], [(b, _)]) if !moves(a) => {
            let holed = near.hole.as_ref().is_some_and(|h| is_zero(&sub(h.clone(), a.clone()), params));
            (outer.shrinks(&sub(b.clone(), a.clone()), params) && (near.hole.is_none() || holed)).then(|| real(a.clone(), &[1], !open && !holed)).flatten()
        }
        ([(a, _)], [(b, open)]) if !moves(b) => {
            let holed = near.hole.as_ref().is_some_and(|h| is_zero(&sub(h.clone(), b.clone()), params));
            (outer.shrinks(&sub(b.clone(), a.clone()), params) && (near.hole.is_none() || holed)).then(|| real(b.clone(), &[-1], !open && !holed)).flatten()
        }
        ([(a, _)], [(b, _)]) => {
            let to = match &near.hole {
                Some(c) => c.clone(),
                // 真ん中
                None => mul(num(0.5), add(a.clone(), b.clone())),
            };
            // 文字の消えた形に（(a − r + a + r)/2）
            let to = if moves(&to) {
                let at = outer.range.lo.first().or(outer.range.hi.first())?.0.clone();
                crate::diff::diff(&to, &outer.v).ok().filter(|d| is_zero(d, params))?;
                put(&to, &outer.v, &at)
            } else {
                to
            };
            (outer.shrinks(&sub(b.clone(), to.clone()), params) && outer.shrinks(&sub(to.clone(), a.clone()), params)).then(|| real(to, &[1, -1], near.hole.is_none())).flatten()
        }
        ([(a, _)], []) if near.hole.is_none() => outer.grows(a, params).then(|| real(num(f64::INFINITY), &[-1], false)).flatten(),
        ([], [(b, _)]) if near.hole.is_none() => outer.grows(&sub(num(0.0), b.clone()), params).then(|| real(num(f64::NEG_INFINITY), &[1], false)).flatten(),
        _ => None,
    }
}

/// ⋃_{0<t<1}・⋂_{r>0} の範囲が、実数の区間か（$t\in(0,1)$ と書いたものか、ふつう実数に使う文字の
/// 端の入らない範囲。$1\le t\le2$ は、番号の範囲 1, 2 と読む今までのまま）。区間なら、それ
pub(crate) fn real_range(v: &Expr, cond: &Formula) -> Option<SetE> {
    let Expr::Var(v) = v else { return None };
    let name = v.trim_matches(['{', '}', '\'', '′']);
    let usual = matches!(name, "r" | "s" | "t" | "u" | "v" | "w" | "x" | "y" | "z" | "h" | "R" | "T" | "epsilon" | "varepsilon" | "delta" | "eta");
    let open = |r: &Range| r.lo.iter().chain(&r.hi).all(|(_, open)| *open);
    let r = range(v, cond).filter(|r| !r.whole && (r.real || usual && open(r)) && r.hole.is_none())?;
    let one = |ends: Vec<(Expr, bool)>, far: f64| match <[_; 1]>::try_from(ends) {
        Ok([e]) => Some(e),
        Err(v) => v.is_empty().then(|| (num(far), true)),
    };
    let ((lo, lo_open), (hi, hi_open)) = (one(r.lo, f64::NEG_INFINITY)?, one(r.hi, f64::INFINITY)?);
    Some(SetE::Interval { lo, hi, lo_open, hi_open })
}

/// ⋂_{r>0} ⋃_{0<t<r} のように、内側の範囲が実数で、外側の文字で決まるか（解析器が、番号の ⋃ と分ける。端の値はまだ見ない）
pub(crate) fn looks_real(outer: &Expr, inner: &Expr, near: &Formula) -> bool {
    let (Expr::Var(v), Expr::Var(t)) = (outer, inner) else { return false };
    mentions(near, v) && range(t, near).is_some_and(|r| !r.whole && (r.real || !index_letter(t)))
}

/// 集合の全体が、定義の形で書いた極限か
pub(crate) fn defines(s: &SetE, params: &Params) -> bool {
    matches!(s, SetE::Builder { cond, .. } if read(cond, params).is_some())
}

/// 量化を 2 段重ねた条件の集合か（$\{x\mid\forall n\,\exists k\ge n,\ x\in A_k\}$。⋃・⋂ の印が無いので、[`SetE::has_big`] では見つからない）
pub(crate) fn nested(s: &SetE) -> bool {
    let SetE::Builder { cond, .. } = s else { return false };
    let Formula::Quant { exists, body, .. } = &**cond else { return false };
    let inside = match &**body {
        Formula::And(v) => v.last().unwrap_or(body),
        Formula::Implies(_, b) => b,
        b => b,
    };
    matches!(inside, Formula::Quant { exists: other, .. } if other != exists)
}
