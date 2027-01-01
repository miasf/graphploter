//! 前の項 1 つだけで決まる漸化式 $a_{n+1}=f(a_n)$ の、上下の限り・単調の文: $\forall n\in\mathbb N\ a_n<2$・
//! $\forall n\in\mathbb N\ a_n<a_{n+1}$（$a_{n+1}=\sqrt{2+a_n},\ a_1=1$）。
//!
//! 項を数値で追うと、$a_{28}$ は f64 で 2 になり、$a_n<2$ が偽に見える。項の値でなく、$f$ の性質で示す:
//!
//! 初めの項 $a$ と限り $c$ の間の区間 $J$ で $f'>0$（区間の計算）なら、$f$ は $J$ で増加。端で $f(a)$ が $a$ より $c$ の側にあり、
//! $f(c)$ が $c$ を越えなければ、$f(J)\subseteq J$ なので、どの項も $J$ の中で、$c$ の側へ単調に動く。
//! $a\ne c$ なら $f$ が 1 対 1 なので、どの項も $c$ にはならない

use crate::eval::{Params, Program};
use crate::interval::{Interval, Range};
use crate::parser::{BinOp, Chain, Expr, Formula, Rel};

pub(super) const WHY: &str = "項の動く範囲で漸化式の右辺が増加し、範囲の外へ出ないことから、どの番号でも成り立つ";

/// 前の項を置く文字
pub(super) const X: &str = "ξ";

struct Orbit<'a> {
    params: &'a Params,
    f: Expr,
    slope: Program,
    start: Expr,
}

pub(super) fn value(e: &Expr, params: &Params) -> Option<f64> {
    let mut out = [num_complex::Complex64::default()];
    Program::compile_with(e, &[], params).ok()?.eval_batch(&[], &mut out);
    (out[0].im == 0.0 && out[0].re.is_finite()).then_some(out[0].re)
}

impl Orbit<'_> {
    fn at(&self, e: &Expr) -> Expr {
        self.f.substitute(&|v| (v == X).then(|| e.clone()))
    }

    /// `a` は `b` より `way` の側に離れているか（等しいかは厳密値の道で）
    fn beyond(&self, a: &Expr, b: &Expr, way: f64, strict: bool) -> bool {
        let (Some(p), Some(q)) = (value(a, self.params), value(b, self.params)) else { return false };
        if (p - q).abs() > 1e-9 * (1.0 + p.abs() + q.abs()) {
            return (p - q) * way > 0.0;
        }
        let same = Formula::Chain(Chain { exprs: vec![a.clone(), b.clone()], rels: vec![Rel::Eq], pos: vec![0; 2] });
        !strict && crate::belongs::holds(&same, self.params) == Some(true)
    }

    /// 初めの項と `c` の間で増加し、`c` を越えず、`c` の側へ動くか
    fn trapped(&self, c: &Expr, way: f64) -> bool {
        let (Some(a), Some(b)) = (value(&self.start, self.params), value(c, self.params)) else { return false };
        let slack = 1e-9 * (1.0 + a.abs() + b.abs());
        let rising = matches!(self.slope.eval_interval(&[Interval::new(a.min(b) - slack, a.max(b) + slack)]), Range::Known(i) if i.lo > 0.0);
        rising && self.beyond(c, &self.start, way, true) && self.beyond(&self.at(&self.start), &self.start, way, false) && !self.beyond(&self.at(c), c, way, true) && (self.beyond(c, &self.at(c), way, false))
    }

    /// 初めの項と `c` の間のどの x でも、$f(x)$ が $x$ と `c` の間にあるか（$f$ が増加でなくてもよい。$\frac12(x+\frac2x)$ と $c=\sqrt2$）
    fn squeezed(&self, c: &Expr, way: f64) -> bool {
        let x = Expr::Var(X.into());
        let gap = |a: &Expr, b: &Expr| Expr::Bin(BinOp::Sub, Box::new(a.clone()), Box::new(b.clone()));
        if !self.beyond(c, &self.start, way, true) {
            return false;
        }
        let (lo, hi) = if way > 0.0 { (&self.start, c) } else { (c, &self.start) };
        let (ahead, inside) = if way > 0.0 { (gap(&self.f, &x), gap(c, &self.f)) } else { (gap(&x, &self.f), gap(&self.f, c)) };
        let own = |e: (bool, bool)| if way > 0.0 { e.0 } else { e.1 };
        [ahead, inside].iter().all(|g| super::ladder::positive_on(g, X, lo, hi, self.params).is_some_and(own))
    }

    /// 項が `way` の側へ、ちょうど単調に動くか。行き先の少し先に限りを取る
    fn moves(&self, way: f64) -> bool {
        if !self.beyond(&self.at(&self.start), &self.start, way, true) {
            return false;
        }
        let Some(mut now) = value(&self.start, self.params) else { return false };
        let Ok(go) = Program::compile_with(&self.f, &[X], self.params) else { return false };
        for _ in 0..2_000 {
            let mut out = [num_complex::Complex64::default()];
            go.eval_batch(&[&[now]], &mut out);
            if out[0].im != 0.0 || !out[0].re.is_finite() {
                return false;
            }
            now = out[0].re;
        }
        // 傾きが 1 の行き先（$a-a^2$ の 0）は、少し先へ進むと離れていくので、行き先そのものを限りに
        let whole = (1..=12).map(|q| Expr::Bin(BinOp::Div, Box::new(Expr::Num((now * f64::from(q)).round())), Box::new(Expr::Num(f64::from(q)))));
        if whole.filter(|c| value(c, self.params).is_some_and(|v| (v - now).abs() < 0.01 * (1.0 + v.abs()))).any(|c| self.trapped(&c, way)) {
            return true;
        }
        // 行き先が平方根のとき
        let square = now * now;
        let roots = (1..=12).map(|q| (f64::from(q), (square * f64::from(q)).round())).filter(|(q, p)| *p > 0.0 && (p / q - square).abs() < 1e-9 * (1.0 + square));
        let whole = (1..=12).map(|q| (f64::from(q), (now * f64::from(q)).round())).filter(|(q, p)| (p / q - now).abs() < 1e-6 * (1.0 + now.abs()));
        let ratio = |(q, p): (f64, f64)| Expr::Bin(BinOp::Div, Box::new(Expr::Num(p)), Box::new(Expr::Num(q)));
        let found = whole.map(ratio).chain(roots.map(|r| {
            let root = Expr::Call(crate::functions::Func::Sqrt, vec![ratio(r)]);
            if now < 0.0 { Expr::Neg(Box::new(root)) } else { root }
        })).take(3).any(|c| self.squeezed(&c, way));
        if found {
            return true;
        }
        [1e-3, 1e-2, 0.1, 1.0].iter().any(|room| self.trapped(&Expr::Num(now + way * room * (1.0 + now.abs())), way))
    }
}

/// 漸化式 1 行 $a_{n+1}=f(a_n)$ の `f`（前の項は [`X`]）と、番号 `at`（無ければ、分かっているいちばん後の初項）の項の式
pub(super) fn step(name: &str, at: Option<i64>, params: &Params) -> Option<(Expr, Expr)> {
    let defs = crate::expand::current_defs();
    let (v, left, rule) = defs.seq(name)?.single_step()?;
    let odd = std::cell::Cell::new(false);
    let g = rule.rewrite(&|x| {
        let Expr::Index { name: m, index } = x else { return None };
        odd.set(odd.get() || *m != name || super::induction::linear(index, v) != Some((1, left - 1)));
        Some(Expr::Var(X.into()))
    });
    if odd.get() || g.uses_var(v) || !g.uses_var(X) {
        return None;
    }
    // 初めの番号の項は、項の値そのもの（スライダーか、同じ行の初項）
    let first = params.keys().filter_map(|p| crate::expand::split_subscript(p).filter(|(h, _)| *h == name)?.1.parse::<i64>().ok()).max()?;
    let at = at.unwrap_or(first);
    if first > at {
        return None;
    }
    let start = (first..at).fold(Expr::Var(format!("{name}{first}")), |e, _| g.substitute(&|v| (v == X).then(|| e.clone())));
    Some((g, start))
}

/// 項が、限りを越えずに単調に動くか
pub(super) fn monotone(f: &Expr, start: &Expr, params: &Params) -> bool {
    let Some(slope) = crate::diff::diff(f, X).ok().and_then(|d| Program::compile_with(&d, &[X], params).ok()) else { return false };
    let o = Orbit { params, f: f.clone(), slope, start: start.clone() };
    o.moves(1.0) || o.moves(-1.0)
}

/// $\forall n$ の文が真と示せるか（偽とは言わない）
pub(super) fn holds(f: &Formula, params: &Params) -> bool {
    shown(f, params).unwrap_or(false)
}

fn shown(f: &Formula, params: &Params) -> Option<bool> {
    let Formula::Quant { exists: false, var, range, body } = f else { return None };
    let from = super::recurring::first(range.as_deref())?;
    let Formula::Chain(c) = &**body else { return None };
    let mut found: Option<(String, Orbit)> = None;
    let term = |e: &Expr| if let Expr::Index { name, index } = e { super::induction::linear(index, var).filter(|(c, _)| *c == 1).map(|(_, d)| (name.clone(), d)) } else { None };
    // 文に出てくる、いちばん前の項から
    let shift = c.exprs.iter().filter_map(term).map(|t| t.1).min()?;
    // 0 < a_n < 2 のような並びは、1 つずつ
    for (k, rel) in c.rels.iter().enumerate() {
        let (l, r) = (&c.exprs[k], &c.exprs[k + 1]);
        // 左の項が、右よりどちら側か
        let (way, strict) = match rel {
            Rel::Lt => (1.0, true),
            Rel::Le => (1.0, false),
            Rel::Gt => (-1.0, true),
            Rel::Ge => (-1.0, false),
            Rel::Eq => return None,
        };
        let (name, _) = term(l).or_else(|| term(r))?;
        if found.is_none() {
            let (g, start) = step(&name, Some(from + shift), params)?;
            let slope = Program::compile_with(&crate::diff::diff(&g, X).ok()?, &[X], params).ok()?;
            found = Some((name.clone(), Orbit { params, f: g, slope, start }));
        }
        let (own, o) = found.as_ref()?;
        if *own != name {
            return None;
        }
        let ok = match (term(l), term(r)) {
            (Some((a, i)), Some((b, j))) if a == b && a == *own && i != j => {
                // a_n < a_{n+1} は way の側へ、a_{n+1} < a_n はその逆へ
                o.moves(if j > i { way } else { -way })
            }
            (Some(_), None) if !r.uses_var(var) => {
                // 限りから遠ざかる向きの動きなら、初めの項だけでよい
                (o.beyond(r, &o.start, way, strict) && o.moves(-way)) || o.trapped(r, way)
            }
            (None, Some(_)) if !l.uses_var(var) => (o.beyond(l, &o.start, -way, strict) && o.moves(way)) || o.trapped(l, -way),
            _ => return None,
        };
        if !ok {
            return Some(false);
        }
    }
    found.map(|_| true)
}
