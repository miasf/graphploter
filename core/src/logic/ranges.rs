//! 量化の範囲の種類（文書 26 の SN7）: 有限集合・区間の和・整数・名前の集合・端が式の区間を、[`Eliminator`] が消せる形に開く。
//!
//! - 範囲の集合は、数だけで決まれば [`Domain`]（区間と点の並び・整数）にして、区間ごと・点ごと・整数ごとに消し、∃ は「または」・∀ は「かつ」でつなぐ
//! - 数だけで決まらない範囲（端に座標がある [0, 2x] など）は、所属を条件にする: ∃t (t ∈ S ∧ φ)・¬∃t (t ∈ S ∧ ¬φ)
//! - 整数の範囲は、表示範囲（中身のほかの変数が動く範囲）で成り立ちうる整数を、区間演算で漏れなく選んで代入する。
//!   ほかの変数の範囲が分からなければ、等式を解いて「その値が整数」にする
//! - 中身の、量化した変数だけの条件（0 ≤ t ≤ π・|t| ≤ 1・t ∈ S）も範囲にする（[`Eliminator::hoist`]）

use super::*;
use crate::eval::{Params, Program};
use crate::interval::{Interval, Range};
use crate::parser::BinOp;

/// 途中までしか調べていないことを言う注記の終わり（[`crate::belongs`] が、見つからなかった答えを「偽」としないために見る）
pub(crate) const PARTIAL_NOTE: &str = "は入っていない";
/// 終わりの無い整数の範囲（y = n x の n ∈ ℤ など、どの整数も図に関わるもの）を調べる時間の上限 [ms]
const TAIL_MS: f64 = 150.0;
/// 同じく、区間演算の回数の上限（時間で区切らないときも止まるように）
const TAIL_STEPS: usize = 1 << 18;
/// 動く範囲の分からない変数があるとき、等式を解く前に試す整数の数
const FIRST_TRY: usize = 256;
/// 終わりの無い整数の範囲で選ぶ整数の、描く時間の見積もりの上限 [ms]（曲線 1 つ [`BRANCH_MS`]・領域 1 つ [`REGION_MS`]・点 1 つ [`DOT_MS`]）
const TAIL_DRAW_MS: f64 = 400.0;
const BRANCH_MS: f64 = 4.0;
const REGION_MS: f64 = 8.0;
const DOT_MS: f64 = 0.02;
/// 有限集合の要素ごとの代入の時間の上限 [ms]（過ぎたら、調べた数を注記に出す）
const VALUES_MS: f64 = 1500.0;
/// 整数を調べる絶対値の上限（2⁵²。1 を足し引きしても丸めの無い大きさ）
const LARGEST: f64 = 4_503_599_627_370_496.0;
/// 名前の無い範囲（どこを動くか分からない変数）
pub(super) const ANYWHERE: (f64, f64) = (f64::NEG_INFINITY, f64::INFINITY);

/// たくさんの不等式 $g_k<0$ の「または」を、$\min_kg_k<0$ の 1 本に（∀n ∈ ℕ の、整数ごとの条件。1 本ずつでは、描ける不等式の数を超える）
fn gathered(f: Formula) -> Formula {
    const LINES: usize = 8;
    let Formula::Or(parts) = &f else { return f };
    if parts.len() <= LINES {
        return f;
    }
    let mut strict = None;
    let mut sides = Vec::with_capacity(parts.len());
    for p in parts {
        let Formula::Chain(c) = p else { return f };
        let ([l, r], [rel]) = (c.exprs.as_slice(), c.rels.as_slice()) else { return f };
        let (l, r, open) = match rel {
            Rel::Lt => (l, r, true),
            Rel::Le => (l, r, false),
            Rel::Gt => (r, l, true),
            Rel::Ge => (r, l, false),
            Rel::Eq => return f,
        };
        if *strict.get_or_insert(open) != open {
            return f;
        }
        sides.push(crate::diff::sub(l.clone(), r.clone()));
    }
    fn least(mut v: Vec<Expr>) -> Expr {
        if v.len() < 2 {
            return v.pop().unwrap_or(Expr::Num(f64::INFINITY));
        }
        let right = v.split_off(v.len() / 2);
        Expr::Call(crate::functions::Func::Min, vec![least(v), least(right)])
    }
    let op = if strict == Some(true) { Op::Lt } else { Op::Le };
    lit_formula(Lit { l: least(sides), op, r: Expr::Num(0.0) })
}

/// 伸ばした数の集合 `2ℤ+1`・`3ℕ`（`views/numbers/scaled.rs` が `⦃k∣((k-(1))/(2))∈ℤ⦄` と書き直した形）の、倍率・ずらし・ℤ か ℕ
fn stretched_whole(set: &SetE, sets: SetLookup) -> Option<(Expr, Expr, SetE)> {
    match set {
        SetE::Named(n) => stretched_whole(&sets(n)?, sets),
        SetE::Builder { point: Expr::Var(k), cond } => {
            let Formula::In(Expr::Bin(BinOp::Div, top, a), whole @ SetE::Numbers('ℤ' | 'ℕ')) = &**cond else { return None };
            let Expr::Bin(BinOp::Sub, p, b) = &**top else { return None };
            (**p == Expr::Var(k.clone()) && !a.uses_var(k) && !b.uses_var(k)).then(|| ((**a).clone(), (**b).clone(), whole.clone()))
        }
        _ => None,
    }
}

/// 数直線の範囲: 区間（点も）の並びと、整数だけを動く区間の並びの和
#[derive(Debug, Clone, PartialEq)]
pub(super) struct Domain {
    /// 小さい順で、重ならず、つながるものは 1 つにまとめた区間
    pub spans: Vec<Span>,
    /// 端が整数か無限の区間。その中の整数だけ
    pub ints: Vec<Span>,
}

thread_local! {
    /// [`limited`] の残りの仕事の量（限りが無ければ None）
    static LEFT: std::cell::Cell<Option<u64>> = const { std::cell::Cell::new(None) };
}

/// ∃・∀ を消すときに調べる原子の数を `most` までにして `f` を動かす（超えたら、消せない（誤り）とする）。
/// 真偽の決まった後の「例の値」探しのような、無くてもよい計算のための守り。時計でなく仕事の量なので、答えは機械の速さによらない
pub(crate) fn limited<T>(most: u64, f: impl FnOnce() -> T) -> T {
    struct Back(Option<u64>);
    impl Drop for Back {
        fn drop(&mut self) {
            LEFT.with(|l| l.set(self.0));
        }
    }
    let _back = Back(LEFT.with(|l| l.replace(Some(most))));
    f()
}

fn spend(n: u64) -> Result<(), String> {
    if crate::timing::overtime_now_and_then() {
        return Err(crate::timing::OVERTIME.into());
    }
    LEFT.with(|l| match l.get() {
        Some(left) if left < n => {
            l.set(Some(0));
            Err("∃・∀ を消す計算が重すぎます".into())
        }
        Some(left) => {
            l.set(Some(left - n));
            Ok(())
        }
        None => Ok(()),
    })
}

impl Domain {
    fn none() -> Domain {
        Domain { spans: Vec::new(), ints: Vec::new() }
    }

    fn all() -> Domain {
        Domain::of(vec![Span::new(ANYWHERE.0, ANYWHERE.1, true, true)])
    }

    fn of(mut spans: Vec<Span>) -> Domain {
        spans.retain(|s| !s.is_empty());
        spans.sort_by(|a, b| a.lo.total_cmp(&b.lo).then(a.lo_open.cmp(&b.lo_open)));
        let mut out: Vec<Span> = Vec::with_capacity(spans.len());
        for s in spans {
            match out.last_mut() {
                Some(t) if s.lo < t.hi || (s.lo == t.hi && !(s.lo_open && t.hi_open)) => {
                    if s.hi > t.hi || (s.hi == t.hi && !s.hi_open) {
                        (t.hi, t.hi_open) = (s.hi, s.hi_open);
                    }
                }
                _ => out.push(s),
            }
        }
        Domain { spans: out, ints: Vec::new() }
    }

    /// 区間の中の整数
    fn integers(s: Span) -> Domain {
        // 計算した端（0.3/0.1 など）は、丸めの大きさだけ整数に寄せる
        let snap = |x: f64| if (x - x.round()).abs() <= 1e-12 * (1.0 + x.abs()) { x.round() } else { x };
        let (lo, hi) = (snap(s.lo), snap(s.hi));
        let lo = if s.lo_open && lo.is_finite() && lo.fract() == 0.0 { lo + 1.0 } else { lo.ceil() };
        let hi = if s.hi_open && hi.is_finite() && hi.fract() == 0.0 { hi - 1.0 } else { hi.floor() };
        let s = Span::new(lo, hi, false, false);
        Domain { spans: Vec::new(), ints: if s.is_empty() { Vec::new() } else { vec![s] } }
    }

    fn union(self, other: Domain) -> Domain {
        Domain::union_all([self, other])
    }

    /// 和。項が 2 万個（1/n の点）でも速いように、並べるのは 1 回
    fn union_all(parts: impl IntoIterator<Item = Domain>) -> Domain {
        let (mut spans, mut ints) = (Vec::new(), Vec::new());
        for d in parts {
            spans.extend(d.spans);
            ints.extend(d.ints);
        }
        let mut out = Domain::of(spans);
        // 整数の並びは重なってもよい（∃ の「または」・∀ の「かつ」は変わらない）が、同じものは 1 つ
        for s in ints {
            if !out.ints.contains(&s) {
                out.ints.push(s);
            }
        }
        out
    }

    pub(super) fn inter(&self, other: &Domain) -> Domain {
        let mut spans = Vec::new();
        let mut ints: Vec<Span> = Vec::new();
        // 区間どうしは、どちらも左から並んで重ならないので、触れる所だけ
        for a in &self.spans {
            let from = other.spans.partition_point(|b| b.hi < a.lo);
            spans.extend(other.spans[from..].iter().take_while(|b| b.lo <= a.hi).map(|b| meet(a, b)));
        }
        for (a, b) in pairs(&self.spans, &other.ints).chain(pairs(&self.ints, &other.spans)).chain(pairs(&self.ints, &other.ints)) {
            ints.extend(Domain::integers(meet(a, b)).ints.into_iter().filter(|s| !ints.contains(s)).collect::<Vec<_>>());
        }
        Domain { ints, ..Domain::of(spans) }
    }

    /// 補集合。整数を抜いた直線のように、区間の並びで書けなければ None
    pub(super) fn complement(&self) -> Option<Domain> {
        let mut spans = self.spans.clone();
        for s in &self.ints {
            spans.extend(listed(s)?.into_iter().map(Span::point));
        }
        let mut out = Vec::new();
        let (mut lo, mut lo_open) = (f64::NEG_INFINITY, true);
        for s in Domain::of(spans).spans {
            out.push(Span::new(lo, s.lo, lo_open, !s.lo_open));
            (lo, lo_open) = (s.hi, !s.hi_open);
        }
        out.push(Span::new(lo, f64::INFINITY, lo_open, true));
        // 全体の補集合は、端が無限の「点」になるので外す
        out.retain(|s| s.lo < f64::INFINITY && s.hi > f64::NEG_INFINITY);
        Some(Domain::of(out))
    }

    /// 整数を除いた残り。整数が終わりなく入る区間があれば None
    fn without_integers(&self) -> Option<Domain> {
        let mut holes = Vec::new();
        for s in &self.spans {
            for i in Domain::integers(*s).ints {
                holes.extend(listed(&i)?.into_iter().map(Span::point));
            }
        }
        Some(Domain::of(self.spans.clone()).inter(&Domain::of(holes).complement()?))
    }

    pub(super) fn is_empty(&self) -> bool {
        self.spans.is_empty() && self.ints.is_empty()
    }

    /// 全体（ℝ）か
    fn is_all(&self) -> bool {
        matches!(self.spans.as_slice(), [s] if (s.lo, s.hi) == ANYWHERE)
    }
}

fn pairs<'a>(a: &'a [Span], b: &'a [Span]) -> impl Iterator<Item = (&'a Span, &'a Span)> {
    a.iter().flat_map(move |x| b.iter().map(move |y| (x, y)))
}

/// 2 つの区間の共通部分
fn meet(a: &Span, b: &Span) -> Span {
    let (lo, lo_open) = if a.lo > b.lo { (a.lo, a.lo_open) } else if a.lo < b.lo { (b.lo, b.lo_open) } else { (a.lo, a.lo_open || b.lo_open) };
    let (hi, hi_open) = if a.hi < b.hi { (a.hi, a.hi_open) } else if a.hi > b.hi { (b.hi, b.hi_open) } else { (a.hi, a.hi_open || b.hi_open) };
    Span::new(lo, hi, lo_open, hi_open)
}

/// 整数の区間（端は整数）の整数の並び。終わりが無いか、並べて調べるには多ければ None
fn listed(s: &Span) -> Option<Vec<f64>> {
    let n = s.hi - s.lo + 1.0;
    (n <= crate::relation::finite::MAX_ELEMENTS as f64).then(|| (0..n as usize).map(|k| s.lo + k as f64).collect())
}

/// 原子が、変数 `var` だけの条件なら、成り立つ範囲（2 次以下・|u|・整数の条件。ほかは None）
fn lit_domain(l: &Lit, var: &str, ps: &Params) -> Option<Domain> {
    if !(lit_uses(l, var) && only(&l.l, var, ps) && only(&l.r, var, ps)) {
        // 変数を使わない数だけの原子
        return settled(l, ps).map(|t| if t { Domain::all() } else { Domain::none() });
    }
    if let Some(p) = integer_term(l) {
        return matches!(p, Expr::Var(v) if v == var).then(|| Domain::integers(Span::new(ANYWHERE.0, ANYWHERE.1, true, true)));
    }
    let is_var = |e: &Expr| matches!(e, Expr::Var(v) if v == var);
    let ray = |c: f64, up: bool, open: bool| if up { Span::new(c, f64::INFINITY, open, true) } else { Span::new(f64::NEG_INFINITY, c, true, open) };
    // v ⋚ 数 は、書いた数のまま
    for (own, other, up) in [(&l.l, &l.r, false), (&l.r, &l.l, true)] {
        if is_var(own) && !other.uses_var(var) {
            let c = known_number(other, ps)?;
            return match l.op {
                Op::Lt => Some(Domain::of(vec![ray(c, up, true)])),
                Op::Le => Some(Domain::of(vec![ray(c, up, false)])),
                Op::Eq => Some(Domain::of(vec![Span::point(c)])),
                Op::Ne => Domain::of(vec![Span::point(c)]).complement(),
            };
        }
    }
    // |u| ⋚ c は、u ≥ 0 の側と u < 0 の側に分ける
    for left in [true, false] {
        let (own, other) = if left { (&l.l, &l.r) } else { (&l.r, &l.l) };
        let Expr::Call(crate::functions::Func::Abs, a) = own else { continue };
        let [u] = a.as_slice() else { continue };
        let zero = Expr::Num(0.0);
        let side = |v: Expr| if left { Lit { l: v, op: l.op, r: other.clone() } } else { Lit { l: other.clone(), op: l.op, r: v } };
        let plus = lit_domain(&Lit { l: zero.clone(), op: Op::Le, r: u.clone() }, var, ps)?.inter(&lit_domain(&side(u.clone()), var, ps)?);
        let minus = lit_domain(&Lit { l: u.clone(), op: Op::Lt, r: zero }, var, ps)?.inter(&lit_domain(&side(crate::diff::neg(u.clone())), var, ps)?);
        return Some(plus.union(minus));
    }
    let g = crate::diff::sub(l.l.clone(), l.r.clone());
    crate::sweep::degree(&g, var)?;
    let mut names = Vec::new();
    g.collect_vars(&mut names);
    let names: Vec<&str> = names.iter().map(|s| s.as_str()).collect();
    let (_, _, c, a, b) = crate::solve::quadratic(&g, var, &names, ps)?;
    let snap = |k: f64| if k.abs() <= 1e-12 { 0.0 } else { k };
    let (a, b, c) = (snap(a?), snap(b?), known_number(&c, ps)?);
    let every = |t: bool| if t { Domain::all() } else { Domain::none() };
    let (roots, inside_negative): (Vec<f64>, bool) = if a == 0.0 && b == 0.0 {
        return Some(every(match l.op {
            Op::Lt => c < 0.0,
            Op::Le => c <= 0.0,
            Op::Eq => c == 0.0,
            Op::Ne => c != 0.0,
        }));
    } else if a == 0.0 {
        (vec![-c / b], false)
    } else {
        let disc = b * b - 4.0 * a * c;
        if disc.abs() <= 1e-12 * (b * b + (4.0 * a * c).abs()) {
            (vec![-b / (2.0 * a)], a > 0.0)
        } else if disc < 0.0 {
            (Vec::new(), a > 0.0)
        } else {
            let (p, q) = ((-b - disc.sqrt()) / (2.0 * a), (-b + disc.sqrt()) / (2.0 * a));
            (vec![p.min(q), p.max(q)], a > 0.0)
        }
    };
    let zeros = Domain::of(roots.iter().map(|&r| Span::point(r)).collect());
    let below = match roots.as_slice() {
        // 符号の変わらない 2 次
        [] => every(!inside_negative),
        [r] if a == 0.0 => Domain::of(vec![ray(*r, b < 0.0, true)]),
        [r] if inside_negative => Domain::of(vec![Span::new(*r, *r, true, true)]),
        [r] => Domain::of(vec![ray(*r, false, true), ray(*r, true, true)]),
        [p, q] if inside_negative => Domain::of(vec![Span::new(*p, *q, true, true)]),
        [p, q, ..] => Domain::of(vec![ray(*p, false, true), ray(*q, true, true)]),
    };
    match l.op {
        Op::Lt => Some(below),
        Op::Le => Some(below.union(zeros)),
        Op::Eq => Some(zeros),
        Op::Ne => zeros.complement(),
    }
}

/// 整数の条件 sin(π p) = 0（[`member`] の ℤ）の p
pub(super) fn integer_term(l: &Lit) -> Option<&Expr> {
    use crate::parser::{BinOp, Constant};
    match (&l.l, l.op, &l.r) {
        (Expr::Call(crate::functions::Func::Sin, a), Op::Eq, Expr::Num(z)) if *z == 0.0 => match a.as_slice() {
            [Expr::Bin(BinOp::Mul, k, p)] if matches!(**k, Expr::Const(Constant::Pi)) => Some(p),
            _ => None,
        },
        _ => None,
    }
}

/// p が整数という条件
fn integer_lit(p: Expr) -> Lit {
    use crate::parser::{BinOp, Constant};
    let turn = Expr::Bin(BinOp::Mul, Box::new(Expr::Const(Constant::Pi)), Box::new(p));
    Lit { l: Expr::Call(crate::functions::Func::Sin, vec![turn]), op: Op::Eq, r: Expr::Num(0.0) }
}

/// 変数 `var` だけの条件の範囲（作れない原子があれば None）
fn nnf_domain(f: &Nnf, var: &str, ps: &Params) -> Option<Domain> {
    Some(match f {
        Nnf::True => Domain::all(),
        Nnf::False => Domain::none(),
        Nnf::Lit(l) => {
            let side = |e: &Expr| crate::expand::expand(e, ps).ok();
            lit_domain(&Lit { l: side(&l.l)?, op: l.op, r: side(&l.r)? }, var, ps)?
        }
        Nnf::Or(v) => Domain::union_all(v.iter().map(|g| nnf_domain(g, var, ps)).collect::<Option<Vec<_>>>()?),
        Nnf::And(v) => {
            // 「整数でない」は、ほかの条件の範囲から抜く
            fn alone(g: &Nnf) -> &Nnf {
                match g {
                    Nnf::And(v) | Nnf::Or(v) if v.len() == 1 => alone(&v[0]),
                    g => g,
                }
            }
            let hole = |g: &&Nnf| matches!(alone(g), Nnf::Lit(l) if l.op == Op::Ne && integer_term(&l.negate()).is_some_and(|p| matches!(p, Expr::Var(v) if v == var)));
            let mut out = v.iter().filter(|g| !hole(g)).try_fold(Domain::all(), |acc, g| Some(acc.inter(&nnf_domain(g, var, ps)?)))?;
            if v.iter().any(|g| hole(&g)) {
                out = out.without_integers()?;
            }
            out
        }
    })
}

/// 条件 `f`（変数は `var` だけ）の成り立つ区間（点も）の並び。整数の条件・解けない条件があれば None
pub(crate) fn line_spans(f: &Formula, var: &str, ps: &Params, sets: SetLookup) -> Option<Vec<Span>> {
    let resolved = resolve(f, &[var.to_string()], sets).ok().filter(|f| opened_size(f) <= MOST_OPENED)?;
    let d = nnf_domain(&nnf(&resolved, false), var, ps)?;
    d.ints.is_empty().then_some(d.spans)
}

/// 区間の並びを、`var` の条件に戻す
pub(crate) fn spans_formula(spans: &[Span], var: &str) -> Formula {
    or_of(spans.iter().map(|s| span_formula(s, &Expr::Var(var.into()))).collect())
}

/// v が区間に入る条件
fn span_formula(s: &Span, v: &Expr) -> Formula {
    let mut out = Vec::new();
    if s.is_point() {
        return lit_formula(Lit { l: v.clone(), op: Op::Eq, r: Expr::Num(s.lo) });
    }
    if s.lo.is_finite() {
        out.push(lit_formula(Lit { l: Expr::Num(s.lo), op: if s.lo_open { Op::Lt } else { Op::Le }, r: v.clone() }));
    }
    if s.hi.is_finite() {
        out.push(lit_formula(Lit { l: v.clone(), op: if s.hi_open { Op::Lt } else { Op::Le }, r: Expr::Num(s.hi) }));
    }
    if out.is_empty() { Formula::True } else { and_of(out) }
}

/// 関係 1 つの式なら、その原子
fn atom(f: &Formula) -> Option<Lit> {
    match nnf(f, false) {
        Nnf::Lit(l) => Some(l),
        Nnf::And(v) => match <[Nnf; 1]>::try_from(v) {
            Ok([Nnf::Lit(l)]) => Some(l),
            _ => None,
        },
        _ => None,
    }
}

/// 「または」（`or`）か「かつ」の項を平らに並べ、真・偽を畳み、同じ式を数と比べる項は 1 つにする
/// （∀k ∈ {1, …, 200}, x ≥ k/(k+1) は x ≥ 200/201 だけ）
fn combine(parts: Vec<Formula>, or: bool) -> Formula {
    fn flat(f: Formula, or: bool, out: &mut Vec<Formula>) {
        match f {
            Formula::Or(v) if or => v.into_iter().for_each(|g| flat(g, or, out)),
            Formula::And(v) if !or => v.into_iter().for_each(|g| flat(g, or, out)),
            f => out.push(f),
        }
    }
    let mut all = Vec::new();
    parts.into_iter().for_each(|p| flat(p, or, &mut all));
    let (absorbing, neutral) = if or { (Formula::True, Formula::False) } else { (Formula::False, Formula::True) };
    if all.contains(&absorbing) {
        return absorbing;
    }
    let mut out: Vec<Formula> = Vec::with_capacity(all.len());
    // 数と比べる項: (上からの限りか, 数, 端を含まないか, out の番号)。比べる相手は、近くの項だけ
    let mut seen: Vec<(Expr, bool, f64, bool, usize)> = Vec::new();
    for f in all {
        if f == neutral {
            continue;
        }
        let limit = match &f {
            Formula::Chain(_) => match atom(&f).as_ref().and_then(bound) {
                Some((e, Bound::Upper(c, s))) => Some((e.clone(), true, c, s)),
                Some((e, Bound::Lower(c, s))) => Some((e.clone(), false, c, s)),
                _ => None,
            },
            _ => None,
        };
        let Some((e, upper, c, strict)) = limit else {
            if out.last() != Some(&f) {
                out.push(f);
            }
            continue;
        };
        match seen.iter_mut().rev().take(8).find(|s| s.1 == upper && s.0 == e) {
            Some(s) => {
                // 「または」は緩いほう、「かつ」はきついほうを残す
                let looser = if c == s.2 { !strict && s.3 } else { (c > s.2) == upper };
                let same = c == s.2 && strict == s.3;
                if !same && looser == or {
                    (s.2, s.3) = (c, strict);
                    out[s.4] = f;
                }
            }
            None => {
                seen.push((e, upper, c, strict, out.len()));
                out.push(f);
            }
        }
    }
    // 「かつ」で同時に成り立たない原子（x = 1 ∧ x = 4）があれば偽
    if !or {
        let lits: Vec<Lit> = out
            .iter()
            .filter_map(atom)
            .collect();
        // 等式は少ないほうから見れば足りる（2 つの等式の値が違えば偽、同じなら 1 つ目と同じ）
        if lits.iter().filter(|l| l.op == Op::Eq).take(8).any(|p| lits.iter().any(|q| contradicts(p, q))) {
            return Formula::False;
        }
    }
    match (out.len(), or) {
        (0, _) => neutral,
        (_, true) => or_of(out),
        (_, false) => and_of(out),
    }
}

/// かたまりの数の上限を超える「または」が（「かつ」の中に）あれば、その項ごとに分けた並び（∃ は分けて消せる）
pub(super) fn split_wide(f: &Formula) -> Option<Vec<Formula>> {
    let wide = |g: &Formula| matches!(g, Formula::Or(v) if v.len() > MAX_CLAUSES / 2);
    match f {
        Formula::Or(v) if wide(f) || v.iter().any(|g| split_wide(g).is_some()) => Some(v.clone()),
        Formula::And(_) => {
            let terms = conjuncts(f);
            let k = terms.iter().position(|g| wide(g))?;
            let Formula::Or(v) = terms[k] else { return None };
            let rest: Vec<Formula> = terms.iter().enumerate().filter(|(j, _)| *j != k).map(|(_, g)| (*g).clone()).collect();
            Some(v.iter().map(|g| Formula::And(rest.iter().cloned().chain([g.clone()]).collect())).collect())
        }
        _ => None,
    }
}

/// 論理式の原子の数が `limit` 以下か
pub(crate) fn atoms_at_most(f: &Formula, limit: usize) -> bool {
    fn count(f: &Formula, left: &mut usize) -> bool {
        match f {
            Formula::True | Formula::False => true,
            Formula::Not(a) => count(a, left),
            Formula::And(v) | Formula::Or(v) => v.iter().all(|g| count(g, left)),
            Formula::Xor(a, b) | Formula::Iff(a, b) | Formula::Implies(a, b) | Formula::Nand(a, b) | Formula::Nor(a, b) => count(a, left) && count(b, left),
            _ => {
                let more = *left > 0;
                *left = left.saturating_sub(1);
                more
            }
        }
    }
    count(f, &mut { limit })
}

/// 選言標準形のかたまり（式は展開済み）。大きい「または」は項ごとに分けるので、数の上限は無い。大きい「または」が無ければ None
pub(crate) fn many_clauses(f: &Formula, params: &Params, coords: &[String], sets: SetLookup) -> Result<Option<Vec<Vec<Lit>>>, String> {
    if split_wide(f).is_none() {
        return Ok(None);
    }
    let opts = QuantOptions { samples: 2, view: (0.0, 1.0), coords: coords.to_vec(), ranges: Vec::new() };
    let e = Eliminator { params, opts: &opts, sets, n: 2, bound: Vec::new(), ranges: Vec::new(), notes: Vec::new() };
    e.expanded_clauses(f).map(Some)
}

/// かたまりの並びを論理式に戻す
pub(crate) fn clauses_formula(cs: &[Vec<Lit>]) -> Formula {
    or_of(cs.iter().map(|c| and_of(c.iter().cloned().map(lit_formula).collect())).collect())
}

/// かたまりが、`names` の全部を「名前 = 数」で決めているなら、その点（残りの条件が偽なら Some(None)）。決めていなければ None
pub(crate) fn single_point(c: &[Lit], names: &[String], ps: &Params) -> Option<Option<Vec<f64>>> {
    let at = |n: &String| {
        c.iter().filter(|l| l.op == Op::Eq).find_map(|l| {
            let is = |e: &Expr| matches!(e, Expr::Var(v) if v == n);
            if is(&l.l) { known_number(&l.r, ps) } else if is(&l.r) { known_number(&l.l, ps) } else { None }
        })
    };
    let p: Vec<f64> = names.iter().map(at).collect::<Option<_>>()?;
    let put = |e: &Expr| e.substitute(&|v: &str| names.iter().position(|n| n == v).map(|k| Expr::Num(p[k])));
    for l in c {
        if !settled(&Lit { l: put(&l.l), op: l.op, r: put(&l.r) }, ps)? {
            return Some(None);
        }
    }
    Some(Some(p))
}

/// 式を、`var` を含む分母を払った 分子 / 分母 にする。分母が無ければ 1
fn fraction(e: &Expr, var: &str) -> (Expr, Expr) {
    use crate::diff::{add, mul, neg, sub};
    use crate::parser::BinOp;
    let one = Expr::Num(1.0);
    if !e.uses_var(var) {
        return (e.clone(), one);
    }
    match e {
        Expr::Neg(a) => {
            let (n, d) = fraction(a, var);
            (neg(n), d)
        }
        Expr::Bin(op, a, b) => {
            let ((n, d), (m, k)) = (fraction(a, var), fraction(b, var));
            match op {
                BinOp::Add | BinOp::Sub => {
                    let join = if *op == BinOp::Add { add } else { sub };
                    if d == k { (join(n, m), d) } else { (join(mul(n, k.clone()), mul(m, d.clone())), mul(d, k)) }
                }
                BinOp::Mul => (mul(n, m), mul(d, k)),
                BinOp::Div => (mul(n, k), mul(d, m)),
                BinOp::Pow => (e.clone(), one),
            }
        }
        _ => (e.clone(), one),
    }
}

impl Eliminator<'_> {
    /// 数にして式から消えるスライダーを「使った」に数える（動いたら、行を計算し直すため）
    fn uses<'e>(&self, es: impl IntoIterator<Item = &'e Expr>) {
        let ps = self.params();
        let mut names = Vec::new();
        es.into_iter().for_each(|e| e.collect_vars(&mut names));
        names.retain(|n| ps.contains_key(n));
        crate::expand::note_params(&names);
    }

    /// 「かつ」の、数とスライダーだけの原子（0 ≤ t ≤ b から出る 0 ≤ b）を片付ける。座標の無い原子は、図にできないため
    pub(super) fn without_sliders(&self, f: Formula) -> Formula {
        let ps = self.params();
        let mut out = Vec::new();
        for g in conjuncts(&f) {
            let l = match atom(g) {
                Some(l) => l,
                None => return f,
            };
            match settled(&l, &ps) {
                Some(true) => self.uses([&l.l, &l.r]),
                Some(false) => {
                    self.uses([&l.l, &l.r]);
                    return Formula::False;
                }
                None => out.push(g.clone()),
            }
        }
        if out.is_empty() { Formula::True } else { and_of(out) }
    }

    /// 名前の動く範囲（表示中の座標は表示範囲、ほかは束縛したときに分かった範囲）
    fn range_of_name(&self, name: &str) -> (f64, f64) {
        self.ranges.iter().rev().find(|(n, _)| n == name).map_or(ANYWHERE, |(_, r)| *r)
    }

    /// 式の値の動く範囲（区間演算。分からなければ [`ANYWHERE`]）
    pub(super) fn range_of(&self, e: &Expr) -> (f64, f64) {
        let ps = self.params();
        if let Some(v) = known_number(e, &ps) {
            return (v, v);
        }
        if let Expr::Var(n) = e {
            return self.range_of_name(n);
        }
        let known = || {
            let e = crate::expand::expand(e, &ps).ok()?;
            let mut names = Vec::new();
            e.collect_vars(&mut names);
            names.retain(|n| !ps.contains_key(n));
            let boxes: Vec<Interval> = names.iter().map(|n| self.range_of_name(n)).map(|(a, b)| Interval::new(a, b)).collect();
            if boxes.iter().any(|b| !(b.lo.is_finite() && b.hi.is_finite())) {
                return None;
            }
            let names: Vec<&str> = names.iter().map(String::as_str).collect();
            match Program::compile_with(&e, &names, &ps).ok()?.eval_interval(&boxes) {
                Range::Known(i) => Some((i.lo, i.hi)),
                Range::Unknown => None,
            }
        };
        known().unwrap_or(ANYWHERE)
    }

    /// 集合 {点 ∣ 条件} の条件を、点の名前の範囲（`at` は点の成分の動く範囲）を覚えて消す
    pub(super) fn builder_cond(&mut self, point: &Expr, cond: &Formula, at: Option<&[(f64, f64)]>, depth: usize) -> Result<Formula, String> {
        let before = self.ranges.len();
        let plain = crate::bound::distinct_names(point);
        match (plain, at) {
            (Some(names), Some(at)) if names.len() <= at.len() => self.ranges.extend(names.into_iter().map(String::from).zip(at.iter().copied())),
            // 像 {f(t) ∣ 条件}: 要素が見える範囲に入る t の範囲（描かない像の中なら、分からないまま）
            (_, at) => {
                let mut names = Vec::new();
                point.collect_vars(&mut names);
                let drawn = at.is_some_and(|a| a.iter().all(|(lo, hi)| lo.is_finite() && hi.is_finite()));
                let elements = components(point);
                let hulls: Vec<(f64, f64)> = names.iter().map(|n| if drawn { self.input_hull(n, &elements, at.unwrap_or(&[])) } else { ANYWHERE }).collect();
                self.ranges.extend(names.into_iter().zip(hulls));
            }
        }
        let out = self.formula(cond, depth);
        self.ranges.truncate(before);
        out
    }

    /// 像の入力 `name` の動く範囲: `name` だけで決まる要素の成分が `at` に入りうる所（2 の累乗ごとの外側から区間演算で捨てる）。
    /// 絞れなければ、とても広い範囲
    fn input_hull(&self, name: &str, elements: &[Expr], at: &[(f64, f64)]) -> (f64, f64) {
        let ps = self.params();
        let (mut lo, mut hi) = (-1e100f64, 1e100f64);
        for (e, (a, b)) in elements.iter().zip(at).filter(|(e, _)| e.uses_var(name) && only(e, name, &ps)) {
            let program = crate::expand::expand(e, &ps).ok().and_then(|e| Program::compile_with(&e, &[name], &ps).ok());
            let Some(p) = program else { continue };
            let outside = |x: f64, y: f64| matches!(p.eval_interval(&[Interval::new(x, y)]), Range::Known(i) if i.hi < *a || i.lo > *b);
            let edge = |side: f64| {
                let out = |x: f64, y: f64| if side > 0.0 { outside(x, y) } else { outside(-y, -x) };
                let Some(mut near) = (-10..=60).rev().map(|k| 2f64.powi(k)).find(|&r| !out(r, 2.0 * r)) else { return 2f64.powi(-10) };
                let mut far = 2.0 * near;
                for _ in 0..20 {
                    let mid = 0.5 * (near + far);
                    if out(mid, far) { far = mid } else { near = mid }
                }
                far
            };
            let (down, up) = (edge(-1.0), edge(1.0));
            if up < 2f64.powi(60) {
                hi = hi.min(up);
            }
            if down < 2f64.powi(60) {
                lo = lo.max(-down);
            }
        }
        (lo, hi)
    }

    /// 区間でない範囲・端が座標の式の範囲の量化
    pub(super) fn over_set(&mut self, exists: bool, var: &str, set: &SetE, body: &Formula, depth: usize) -> Result<Formula, String> {
        let sym = if exists { "∃" } else { "∀" };
        let set = self.set(set, None, depth)?;
        // 伸ばした数の集合 2ℤ + 1 は、整数 m の 2m + 1（文書 26 の SN17）
        if let Some((a, b, whole)) = stretched_whole(&set, self.sets).filter(|(a, b, _)| !a.uses_var(var) && !b.uses_var(var)) {
            let value = crate::diff::add(crate::diff::mul(a, Expr::Var(var.into())), b);
            let body = substitute(body, &|v: &str| (v == var).then(|| value.clone()));
            return self.quant(exists, var, Some(&whole), &body, depth);
        }
        if complex_range(&set, self.sets, 0) {
            return Err(format!("{sym} の範囲に ℂ は使えません（実数の範囲を書いてください）"));
        }
        let ps = self.params();
        // 範囲の中の名前は、量化した名前でなく外の名前（t ∈ [0, t] の右の t）
        let mut inner = Vec::new();
        Formula::Set(set.clone()).collect_vars(&mut inner);
        let own = if inner.iter().any(|n| n == var) { format!("{var}'") } else { var.to_string() };
        let inside = Formula::In(Expr::Var(own.clone()), set.clone());
        let resolved = resolve(&inside, &self.opts.coords, self.sets)?;
        let mut names = Vec::new();
        resolved.collect_vars(&mut names);
        self.uses(&names.into_iter().filter(|n| *n != own).map(Expr::Var).collect::<Vec<_>>());
        let Some(domain) = nnf_domain(&nnf(&resolved, false), &own, &ps) else {
            self.known_names(sym, &resolved, &own, &ps)?;
            let body = if own == var { body.clone() } else { substitute(body, &|v: &str| (v == var).then(|| Expr::Var(own.clone()))) };
            // ∀t ∈ S, φ は ¬∃t (t ∈ S ∧ ¬φ)
            let body = if exists { body } else { Formula::Not(Box::new(body)) };
            let before = self.notes.clone();
            let mut out = self.quant(true, &own, None, &Formula::And(vec![inside, body.clone()]), depth);
            // 近似になる・解けないときは、[a, b] を a + s(b − a)（s ∈ [0, 1]）と書き直す
            if out.is_err() || self.notes != before {
                if let Some((first, body, range)) = stretched(&set, &own, &body) {
                    let after = std::mem::replace(&mut self.notes, before);
                    match self.quant(true, &own, Some(&range), &body, depth) {
                        Ok(f) => out = Ok(Formula::And(vec![first, f])),
                        Err(_) => self.notes = after,
                    }
                }
            }
            let out = out?;
            return Ok(if exists { out } else { Formula::Not(Box::new(out)) });
        };
        if domain.is_empty() {
            self.note(format!("{sym}{var} の範囲が空なので{}", if exists { "偽" } else { "真" }));
            return Ok(if exists { Formula::False } else { Formula::True });
        }
        if domain.is_all() {
            return self.quant(exists, var, None, body, depth);
        }
        self.over_domain(exists, var, &domain, body, depth)
    }

    /// 範囲の中の名前が決まっているか（決めていない名前なら、その名前の誤り。画面が「スライダーを追加」を出す）
    fn known_names(&self, sym: &str, f: &Formula, own: &str, ps: &Params) -> Result<(), String> {
        let mut names = Vec::new();
        f.collect_vars(&mut names);
        names.retain(|n| n != own && !ps.contains_key(n));
        for n in &names {
            let bound = self.bound.contains(n) || self.opts.coords.contains(n) || self.ranges.iter().any(|(m, _)| m == n);
            if !bound && crate::equation::coord_index(n).is_none() && !n.starts_with(PLACEHOLDER) && !n.starts_with(' ') {
                return Err(crate::eval::param_error_in(&Expr::Var(n.clone()), &[], ps).unwrap_or_else(|| format!("{sym} の範囲は、数とパラメータで書いてください")));
            }
        }
        Ok(())
    }

    /// 区間・点・整数の並びの上の量化: 1 つずつ消して、∃ は「または」・∀ は「かつ」でつなぐ
    fn over_domain(&mut self, exists: bool, var: &str, domain: &Domain, body: &Formula, depth: usize) -> Result<Formula, String> {
        let mut parts = Vec::new();
        for s in domain.spans.iter().filter(|s| !s.is_point()) {
            parts.push(self.over_span(exists, var, *s, body, depth)?);
        }
        let mut points: Vec<f64> = domain.spans.iter().filter(|s| s.is_point()).map(|s| s.lo).collect();
        for s in &domain.ints {
            match listed(s).filter(|v| !exists || v.len() <= MAX_CLAUSES) {
                Some(v) => points.extend(v),
                None => parts.push(self.over_integers(exists, var, *s, body, depth)?),
            }
        }
        if !points.is_empty() {
            parts.push(self.over_values(exists, var, &points, body, depth)?);
        }
        Ok(combine(parts, exists))
    }

    /// 値を 1 つずつ代入した「または」・「かつ」
    fn over_values(&mut self, exists: bool, var: &str, values: &[f64], body: &Formula, depth: usize) -> Result<Formula, String> {
        let ps = self.params();
        let done = if exists { Formula::True } else { Formula::False };
        let mut names = Vec::new();
        body.collect_vars(&mut names);
        self.uses(&names.into_iter().filter(|n| n != var).map(Expr::Var).collect::<Vec<_>>());
        let start = crate::timing::now_ms();
        let mut parts = Vec::with_capacity(values.len());
        let mut size = 0u64;
        for (k, v) in values.iter().enumerate() {
            if k > 0 && k % 64 == 0 && !crate::mesh::fixed_timing() && crate::timing::now_ms() - start > VALUES_MS {
                self.note(format!("{}{var} の範囲の {} 個のうち {k} 個までを調べた（残り{PARTIAL_NOTE}）", if exists { "∃" } else { "∀" }, values.len()));
                break;
            }
            let at = substitute(body, &|n: &str| (n == var).then_some(Expr::Num(*v)));
            let part = self.formula(&fold_known(&at, &ps, self.sets, 0), depth)?;
            if part == done {
                return Ok(done);
            }
            // 入れ子の ∃m∃n は、代入した数の積だけ条件が増える（2 万 × 2 万で、メモリを使い切る）
            size = size.saturating_add(opened_size(&part));
            if size > MOST_OPENED / 2 {
                return Err("∃・∀ を消すと条件が多すぎます（調べる整数の組が多すぎます。範囲を狭くしてください）".into());
            }
            parts.push(part);
        }
        Ok(combine(parts, exists))
    }

    /// 整数の区間の上の量化。∀ は ¬∃¬ で（成り立たない整数だけを探す）
    fn over_integers(&mut self, exists: bool, var: &str, span: Span, body: &Formula, depth: usize) -> Result<Formula, String> {
        if !exists {
            let out = gathered(self.over_integers(true, var, span, &Formula::Not(Box::new(body.clone())), depth)?);
            return Ok(match out {
                Formula::True => Formula::False,
                Formula::False => Formula::True,
                f => Formula::Not(Box::new(f)),
            });
        }
        // 中身が有限集合で動く値を決めている
        if let Some((values, _)) = finite_domain(var, body, &self.params()) {
            let inside = Domain::of(values.into_iter().map(Span::point).collect()).inter(&Domain::integers(span));
            let values: Vec<f64> = inside.ints.iter().map(|s| s.lo).collect();
            return self.over_values(true, var, &values, body, depth);
        }
        let inner = self.inside(var, (span.lo, span.hi), body, depth)?;
        // 中に ∃・∀ があれば、整数を代入してから中を消す（中で「その値が整数」の条件が残ると、点の位置が決まらないため）
        let nested = formula_has_quantifier(body, self.sets, 0).then_some(body);
        let mut parts = Vec::new();
        for clause in self.expanded_clauses(&inner)? {
            parts.push(self.integer_clause(var, &span, clause, nested, depth)?);
        }
        Ok(combine(parts, true))
    }

    /// 量化した変数を束縛して、中身の ∃・∀ を消す
    pub(super) fn inside(&mut self, var: &str, hull: (f64, f64), body: &Formula, depth: usize) -> Result<Formula, String> {
        self.bound.push(var.to_string());
        self.ranges.push((var.to_string(), hull));
        let out = self.formula(body, depth);
        self.ranges.pop();
        self.bound.pop();
        out
    }

    /// 選言標準形にして、原子の式を展開する。かたまりが多すぎるときは、大きい「または」で先に分ける
    pub(super) fn expanded_clauses(&self, body: &Formula) -> Result<Vec<Vec<Lit>>, String> {
        if let Some(parts) = split_wide(body) {
            let mut out = Vec::new();
            for p in &parts {
                out.extend(self.expanded_clauses(p)?);
            }
            return Ok(out);
        }
        let ps = self.params();
        let mut out = Vec::new();
        for clause in clauses(body, &self.opts.coords, self.sets)? {
            spend(clause.len() as u64 + 1)?;
            let mut lits = Vec::with_capacity(clause.len());
            for l in clause {
                lits.push(Lit { l: crate::expand::expand(&l.l, &ps)?, op: l.op, r: crate::expand::expand(&l.r, &ps)? });
            }
            let mut lits = split_tuples(lits);
            // 数とスライダーだけの原子（値を代入した後の 1 = 2・0 ≤ a）は片付ける
            let plain = |l: &Lit| settled(l, &ps);
            lits.iter().filter(|l| plain(l).is_some()).for_each(|l| self.uses([&l.l, &l.r]));
            if lits.iter().any(|l| plain(l) == Some(false)) {
                continue;
            }
            lits.retain(|l| plain(l).is_none());
            out.push(lits);
        }
        Ok(out)
    }

    /// ∃n ∈ 整数の区間（かたまり 1 つ）。`nested` は、中の ∃・∀ を消す前の中身（あれば）
    fn integer_clause(&mut self, var: &str, span: &Span, clause: Vec<Lit>, nested: Option<&Formula>, depth: usize) -> Result<Formula, String> {
        let ps = self.params();
        let (with, free): (Vec<Lit>, Vec<Lit>) = clause.into_iter().partition(|l| lit_uses(l, var));
        let free = || free.iter().cloned().map(lit_formula);
        // n だけの条件は、先に範囲へ
        let mut domain = Domain::integers(*span);
        let mut rest = Vec::new();
        for l in with {
            match lit_domain(&l, var, &ps) {
                Some(d) => {
                    self.uses([&l.l, &l.r]);
                    domain = domain.inter(&d);
                }
                None => rest.push(l),
            }
        }
        if domain.is_empty() {
            return Ok(Formula::False);
        }
        if rest.is_empty() {
            return Ok(combine(free().collect(), false));
        }
        let mut names = Vec::new();
        rest.iter().for_each(|l| {
            l.l.collect_vars(&mut names);
            l.r.collect_vars(&mut names);
        });
        names.retain(|n| n != var && !ps.contains_key(n));
        // 動く範囲の分からない変数があれば、等式を解いて「その値が整数」に
        let unbounded = names.iter().map(|n| self.range_of_name(n)).any(|(a, b)| !(a.is_finite() && b.is_finite()));
        // 座標が全部、等式で決まるなら点（描くのが速い）。ほかは、曲線・領域を 1 つずつ描く時間から
        let named = |n: &String, l: &Lit| l.op == Op::Eq && [(&l.l, &l.r), (&l.r, &l.l)].iter().any(|(a, b)| matches!(a, Expr::Var(v) if v == n) && names.iter().all(|m| !b.uses_var(m)));
        let dots = names.iter().all(|n| rest.iter().any(|l| named(n, l)));
        let region = rest.iter().all(|l| l.op != Op::Eq);
        let tail = (TAIL_DRAW_MS / if dots { DOT_MS } else if region { REGION_MS } else { BRANCH_MS }) as usize;
        let mut parts = Vec::new();
        for s in domain.ints.clone() {
            // 並べて調べられる数の整数なら、終わりまで
            let limit = if listed(&s).is_some() { usize::MAX } else { tail };
            let (mut values, mut upto) = self.possible_integers(var, &s, &rest, &names, if unbounded { FIRST_TRY } else { limit });
            if unbounded && upto.is_some() {
                if let Some(f) = self.integer_roots(var, &s, &rest, depth)? {
                    parts.push(f);
                    continue;
                }
                (values, upto) = self.possible_integers(var, &s, &rest, &names, limit);
            }
            let body = match nested {
                Some(f) if rest.iter().any(|l| integer_term(l).is_some()) => f.clone(),
                _ => and_of(rest.iter().cloned().map(lit_formula).collect()),
            };
            // 大きな整数で等式が合うのは、近似の偶然かもしれない（10¹² 個も試せば、log₂(k/π − 1) が 10⁻¹³ の差で整数になる k がある）。
            // それだけで「ある」とは言わない
            let (sure, large): (Vec<f64>, Vec<f64>) = if region { (values, Vec::new()) } else { values.into_iter().partition(|v| v.abs() <= 1e9) };
            let mut part = self.over_values(true, var, &sure, &body, depth)?;
            if part != Formula::True && !large.is_empty() {
                let more = self.over_values(true, var, &large, &body, depth)?;
                if more == Formula::True {
                    self.note(format!("{} = {} あたりの大きな整数は、近似では確かめられない（その分{PARTIAL_NOTE}）", crate::bound::shown(var), crate::critical::num_text(large[0])));
                } else {
                    part = combine(vec![part, more], true);
                }
            }
            if let Some((a, b)) = upto.filter(|_| part != Formula::True) {
                let (a, b) = (crate::critical::num_text(a), crate::critical::num_text(b));
                self.note(format!("{} は {a} から {b} までの整数を調べた（ほかの整数の分{PARTIAL_NOTE}）", crate::bound::shown(var)));
            }
            parts.push(part);
        }
        Ok(combine(free().chain([combine(parts, true)]).collect(), false))
    }

    /// 等式を n について解き、「解が整数で、範囲に入る」にする。解けなければ None
    fn integer_roots(&mut self, var: &str, span: &Span, clause: &[Lit], depth: usize) -> Result<Option<Formula>, String> {
        let ps = self.params();
        let best = clause.iter().enumerate().filter(|(_, l)| l.op == Op::Eq && integer_term(l).is_none()).filter_map(|(k, l)| solve_for(l, var, &ps).map(|r| (k, r))).min_by_key(|(_, r)| r.len());
        let Some((k, roots)) = best else { return Ok(None) };
        let rest: Vec<&Lit> = clause.iter().enumerate().filter(|(j, _)| *j != k).map(|(_, l)| l).collect();
        let mut alts = Vec::new();
        for root in roots {
            let conds: Vec<Lit> = root.conds.into_iter().map(|(e, c)| cond_lit(e, c)).collect();
            if conds.iter().any(|l| settled(l, &ps) == Some(false)) {
                continue;
            }
            let Some(value) = root.value else {
                let left = conds.into_iter().chain(rest.iter().map(|l| (*l).clone())).collect();
                alts.push(self.integer_clause(var, span, left, None, depth)?);
                continue;
            };
            let put = |e: &Expr| e.substitute(&|v: &str| (v == var).then(|| value.clone()));
            let lits = conds.into_iter().chain([integer_lit(value.clone())]).chain(rest.iter().map(|l| Lit { l: put(&l.l), op: l.op, r: put(&l.r) }));
            alts.push(combine([span_formula(span, &value)].into_iter().chain(lits.map(lit_formula)).collect(), false));
        }
        Ok(Some(combine(alts, true)))
    }

    /// 条件が（ほかの変数の動く範囲のどこかで）成り立ちうる整数の並びと、調べた範囲（全部を調べたら None）。0 に近い側から、
    /// 区間演算で「どこでも成り立たない」と分かる整数のかたまりを捨てる。`limit` は選ぶ数の上限
    fn possible_integers(&self, var: &str, span: &Span, clause: &[Lit], names: &[String], limit: usize) -> (Vec<f64>, Option<(f64, f64)>) {
        let ps = self.params();
        let vars: Vec<&str> = std::iter::once(var).chain(names.iter().map(String::as_str)).collect();
        // 表示範囲の縁の丸めの分だけ広げる。範囲の分からない変数は、大きい箱
        let wide = |x: f64, by: f64| if x.is_finite() { x + by * 1e-9 * (1.0 + x.abs()) } else { by * 1e100 };
        let hulls: Vec<Interval> = names.iter().map(|n| self.range_of_name(n)).map(|(a, b)| Interval::new(wide(a, -1.0), wide(b, 1.0))).collect();
        let programs: Vec<(Program, Op)> = clause
            .iter()
            .filter(|l| l.op != Op::Ne)
            .filter_map(|l| Program::compile_with(&crate::diff::sub(l.l.clone(), l.r.clone()), &vars, &ps).ok().map(|p| (p, l.op)))
            .filter(|(p, _)| p.supports_interval())
            .collect();
        let possible = |a: f64, b: f64| {
            let boxes: Vec<Interval> = std::iter::once(Interval::new(a, b)).chain(hulls.iter().copied()).collect();
            programs.iter().all(|(p, op)| match p.eval_interval(&boxes) {
                Range::Unknown => true,
                Range::Known(i) if *op == Op::Eq => i.lo <= 0.0 && 0.0 <= i.hi,
                Range::Known(i) => i.lo <= 0.0,
            })
        };
        let start = crate::timing::now_ms();
        let mut steps = 0usize;
        let mut late = |found: usize| {
            steps += 1;
            found >= limit || steps > TAIL_STEPS || (!crate::mesh::fixed_timing() && steps % 64 == 0 && crate::timing::now_ms() - start > TAIL_MS)
        };
        let (lo, hi) = (span.lo.max(-LARGEST), span.hi.min(LARGEST));
        let first = 0f64.clamp(lo, hi);
        // 上と下へ、幅を倍にしながら交互に進む。どちらも first に近い側から
        let (mut up, mut down, mut width) = (first, first - 1.0, 16.0);
        let mut out: Vec<f64> = Vec::new();
        while up <= hi || down >= lo {
            for rising in [true, false] {
                let (a, b) = if rising { (up, (up + width - 1.0).min(hi)) } else { ((down - width + 1.0).max(lo), down) };
                if a > b {
                    continue;
                }
                let mut stack = vec![(a, b)];
                while let Some((a, b)) = stack.pop() {
                    if late(out.len()) {
                        // 両側とも、同じ遠さまでにそろえる
                        let (a, b) = if rising { (down + 1.0, a - 1.0) } else { (b + 1.0, up - 1.0) };
                        let (a, b) = if hi >= LARGEST && lo <= -LARGEST { (a.max(-b), b.min(-a)) } else { (a, b) };
                        out.retain(|v| a <= *v && *v <= b);
                        out.sort_by(f64::total_cmp);
                        return (out, Some((a, b)));
                    }
                    if !possible(a, b) {
                        continue;
                    }
                    if a == b {
                        out.push(a);
                        continue;
                    }
                    let mid = ((a + b) / 2.0).floor();
                    let halves = [(a, mid), (mid + 1.0, b)];
                    stack.extend(if rising { [halves[1], halves[0]] } else { halves });
                }
                if rising { up = b + 1.0 } else { down = a - 1.0 }
            }
            width *= 2.0;
        }
        out.sort_by(f64::total_cmp);
        (out, None)
    }

    /// 両辺の a が打ち消し合う原子（t − x < t）は、a を含まない形に。a を含む原子はそのまま
    pub(super) fn cancelled(&self, l: Lit, var: &str, ps: &Params) -> Lit {
        let g = crate::diff::sub(l.l.clone(), l.r.clone());
        if !(l.l.uses_var(var) && l.r.uses_var(var)) || crate::sweep::degree(&g, var).is_none() {
            return l;
        }
        let mut names = Vec::new();
        g.collect_vars(&mut names);
        let names: Vec<&str> = names.iter().map(|s| s.as_str()).collect();
        match crate::solve::quadratic(&g, var, &names, ps) {
            Some((.., Some(a), Some(b))) if a.abs() <= 1e-12 && b.abs() <= 1e-12 => {
                Lit { l: tidy(&g.substitute(&|v: &str| (v == var).then_some(Expr::Num(0.0)))), op: l.op, r: Expr::Num(0.0) }
            }
            _ => l,
        }
    }

    /// ∃a（かたまり 1 つ）の、a だけの条件を範囲にして、残りの条件を消す。範囲にしなくても消せるとき（a について係数が数の 1 次の
    /// 等式がある・a だけの条件が無い）は None
    pub(super) fn hoist(&mut self, var: &str, span: &Span, with: &[Lit], ps: &Params, sym: &str) -> Result<Option<Formula>, String> {
        let (mut rest, mut own) = (Vec::new(), Vec::new());
        for l in with {
            match lit_domain(l, var, ps) {
                Some(d) => own.push((l, d)),
                None => rest.push(l.clone()),
            }
        }
        if own.is_empty() {
            return Ok(None);
        }
        let whole = own.iter().any(|(l, _)| integer_term(l).is_some());
        let linear = |l: &Lit| {
            let g = crate::diff::sub(l.l.clone(), l.r.clone());
            l.op == Op::Eq && crate::sweep::degree(&g, var) == Some(1) && crate::diff::diff(&g, var).is_ok_and(|k| known_number(&k, ps).is_some_and(|k| k != 0.0))
        };
        // a ≠ c だけなら、等式を解いてから入れるほうが簡単（解けない等式・不等式のときだけ範囲にする）
        let only_ne = own.iter().all(|(l, _)| l.op == Op::Ne) && rest.iter().any(|l| l.op == Op::Eq && solve_for(l, var, ps).is_some());
        // a について 1 次の不等式だけなら、下の限りと上の限りの組で（正確で、範囲の最小・最大の式より速い）
        let bounds = || with.iter().all(|l| matches!(l.op, Op::Lt | Op::Le)) && !has_open_end(span) && linear_exists(var, span, with, ps).is_some();
        if !whole && !rest.is_empty() && (rest.iter().any(linear) || only_ne || bounds()) {
            return Ok(None);
        }
        self.uses(own.iter().flat_map(|(l, _)| [&l.l, &l.r]));
        let domain = own.iter().fold(Domain::of(vec![*span]), |acc, (_, d)| acc.inter(d));
        if rest.is_empty() {
            return Ok(Some(if domain.is_empty() { Formula::False } else { Formula::True }));
        }
        let mut parts = Vec::new();
        let mut points: Vec<f64> = Vec::new();
        for s in &domain.spans {
            if s.is_point() {
                points.push(s.lo);
            } else {
                parts.push(self.exists_clause(var, *s, rest.clone(), ps, sym, false)?);
            }
        }
        for s in &domain.ints {
            parts.push(self.integer_clause(var, s, rest.clone(), None, 0)?);
        }
        if !points.is_empty() {
            let body = and_of(rest.into_iter().map(lit_formula).collect());
            parts.push(self.over_values(true, var, &points, &body, 0)?);
        }
        Ok(Some(combine(parts, true)))
    }

    /// ∀a（かたまりの並び）の、a だけのかたまり（0 ≤ a ≤ 1 ⇒ φ の a < 0・1 < a）が成り立つ所を範囲から除く。
    /// 返すのは残りの範囲と残りのかたまり。a だけのかたまりが無ければ None
    pub(super) fn narrowed(&self, var: &str, span: &Span, cs: &[Vec<Lit>], ps: &Params) -> Option<(Vec<Span>, Vec<Vec<Lit>>)> {
        let own = |c: &Vec<Lit>| {
            if !c.iter().all(|l| lit_uses(l, var)) {
                return None;
            }
            c.iter().try_fold(Domain::all(), |acc, l| Some(acc.inter(&lit_domain(l, var, ps)?)))
        };
        let (mut covered, mut rest) = (Domain::none(), Vec::new());
        for c in cs {
            match own(c).filter(|d| d.ints.is_empty()) {
                Some(d) => {
                    self.uses(c.iter().flat_map(|l| [&l.l, &l.r]));
                    covered = covered.union(d);
                }
                None => rest.push(c.clone()),
            }
        }
        if covered.is_empty() {
            return None;
        }
        Some((Domain::of(vec![*span]).inter(&covered.complement()?).spans, rest))
    }

    /// 等式の、a を含む分母を払う（x = a/(1 + a) は a − x (1 + a) = 0）。分母が範囲で 0 になりうれば、その条件（≠）も足す。
    /// a について 2 次以下にならなければ None
    pub(super) fn cleared(&self, l: &Lit, var: &str, span: &Span, ps: &Params) -> Option<Vec<Lit>> {
        let (n, d) = fraction(&crate::diff::sub(l.l.clone(), l.r.clone()), var);
        if !d.uses_var(var) {
            return None;
        }
        crate::sweep::degree(&n, var)?;
        let zero = || Expr::Num(0.0);
        let hole = Lit { l: d, op: Op::Ne, r: zero() };
        let mut out = vec![Lit { l: n, op: Op::Eq, r: zero() }];
        match lit_domain(&hole, var, ps) {
            // 分母の 0 が範囲の外
            Some(ok) if Domain::of(vec![*span]).inter(&ok) == Domain::of(vec![*span]) => {}
            _ => out.push(hole),
        }
        Some(out)
    }
}

/// 端が座標の式の区間 [a, b] の上の条件を、(a ≤ b, t に a + t(b − a) を入れた条件, [0, 1]) に。端が無限なら None
fn stretched(set: &SetE, var: &str, body: &Formula) -> Option<(Formula, Formula, SetE)> {
    use crate::diff::{add, mul, sub};
    let SetE::Interval { lo, hi, lo_open, hi_open } = set else { return None };
    let infinite = |e: &Expr| matches!(e, Expr::Num(v) if v.is_infinite()) || matches!(e, Expr::Neg(a) if matches!(**a, Expr::Num(v) if v.is_infinite()));
    if infinite(lo) || infinite(hi) {
        return None;
    }
    let at = add(lo.clone(), mul(Expr::Var(var.into()), tidy(&sub(hi.clone(), lo.clone()))));
    let first = lit_formula(Lit { l: lo.clone(), op: if *lo_open || *hi_open { Op::Lt } else { Op::Le }, r: hi.clone() });
    let body = substitute(body, &|v: &str| (v == var).then(|| at.clone()));
    Some((first, body, SetE::Interval { lo: Expr::Num(0.0), hi: Expr::Num(1.0), lo_open: *lo_open, hi_open: *hi_open }))
}

/// 範囲の集合が ℂ を含むか
fn complex_range(s: &SetE, sets: SetLookup, depth: usize) -> bool {
    if depth > MAX_SET_DEPTH {
        return false;
    }
    let go = |t: &SetE| complex_range(t, sets, depth + 1);
    match s {
        SetE::Numbers(c) => *c == 'ℂ',
        SetE::Named(n) => sets(n).is_some_and(|d| go(&d)),
        SetE::Union(a, b) | SetE::Inter(a, b) | SetE::Diff(a, b) | SetE::SymDiff(a, b) => go(a) || go(b),
        SetE::Complement(a) => go(a),
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn domain(src: &str) -> Option<Domain> {
        let f = crate::parser::parse_formula(&format!("t∈{src}"), &[]).unwrap();
        nnf_domain(&nnf(&resolve(&f, &[], &|_| None).unwrap(), false), "t", &Params::new())
    }

    fn text(d: &Domain) -> String {
        let one = |s: &Span| if s.is_point() { format!("{{{}}}", s.lo) } else { format!("{}{},{}{}", if s.lo_open { '(' } else { '[' }, s.lo, s.hi, if s.hi_open { ')' } else { ']' }) };
        d.spans.iter().map(one).chain(d.ints.iter().map(|s| format!("Z{}", one(s)))).collect::<Vec<_>>().join(" ")
    }

    /// 範囲の集合は、区間・点・整数の並びになる
    #[test]
    fn sets_become_spans() {
        for (src, want) in [
            ("⦃2,0,1⦄", "{0} {1} {2}"),
            ("[0,1]∪(1,2)∪⦃5⦄", "[0,2) {5}"),
            ("[0,1)∪(1,2]", "[0,1) (1,2]"),
            ("[0,3]∖[1,2)", "[0,1) [2,3]"),
            ("[0,3]∩ℤ", "Z[0,3]"),
            ("(0,3)∩ℤ", "Z[1,2]"),
            ("ℕ", "Z[1,inf)"),
            ("[0,2]∖ℤ", "(0,1) (1,2)"),
            ("ℤ∪[0,1]", "[0,1] Z(-inf,inf)"),
            ("⦃u∣u^2<4⦄", "(-2,2)"),
            ("⦃u∣u^2>=4∧u<5⦄", "(-inf,-2] [2,5)"),
            ("⦃u∣u^2-2u+1<=0⦄", "{1}"),
            ("⦃u∣abs(u-1)>=2⦄", "(-inf,-1] [3,inf)"),
            ("⦃u∣2u=3⦄", "{1.5}"),
            ("ℝ∖⦃0⦄", "(-inf,0) (0,inf)"),
            ("ℝ", "(-inf,inf)"),
            ("∅", ""),
            ("ℝ∖ℝ", ""),
            ("[0,1]△[1/2,2]", "[0,0.5) (1,2]"),
        ] {
            assert_eq!(text(&domain(src).unwrap_or_else(|| panic!("{src}"))), want, "{src}");
        }
        // 整数を抜いた直線・座標のある端は、条件のまま
        for src in ["ℝ∖ℤ", "[0,x]", "⦃u∣sin(u)>0⦄"] {
            assert_eq!(domain(src), None, "{src}");
        }
    }
}
