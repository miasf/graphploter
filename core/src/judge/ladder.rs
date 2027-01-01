//! 今までの道で決まらなかった 1 変数の不等式の文。
//!
//! - 鎖 $\forall n\ \ln(n+1)<H_n\le1+\ln n$ は、となりどうしの文に分ける（どれも真なら真、1 つでも偽なら偽）
//! - 条件で書いた範囲 $\forall x\ (0<x<\frac\pi2\Rightarrow\dots)$ は、範囲の文に直す
//! - 有界な区間の $F\ge0$ は、区間を分けて丸めを入れた区間の計算で。端で $F$ が 0 になる（$\sin x<x$・$\frac2\pi x\le\sin x$）ときは、
//!   その端の細かい区間で、初めて 0 でなくなる階の導関数の符号で（テイラーの定理）。$\tan$ などの分数は、分母の正を確かめて払う
//! - 階乗・二項係数の積の不等式 $n!\le\left(\frac{n+1}2\right)^n$・$\frac{n!}{n^n}\le\frac1n$ は、$n=1$ で成り立ち、$\ln\frac{右辺}{左辺}$ が
//!   $n$ を 1 進めても減らないこと（$\ln\Gamma(n+2)-\ln\Gamma(n+1)=\ln(n+1)$）から。減らないことは、実数 $x\ge1$ の不等式として確かめる
//! - 和のある不等式 $\frac1{n+1}+\cdots+\frac1{2n}\ge\frac12$ は、両辺の差が $n$ を 1 進めても縮まらないことから

use super::monotone::{chain, quant, smooth, told};
use super::{Answer, Params};
use crate::eval::Program;
use crate::functions::Func;
use crate::interval::{Dec, Interval};
use crate::parser::{BinOp, Chain, Expr, Formula, Rel, SetE};

/// 区間を半分にする深さ
const HALVES: usize = 22;
/// 端で 0 になる階数の上限
const ORDER: usize = 7;

fn bin(op: BinOp, a: Expr, b: Expr) -> Expr {
    Expr::Bin(op, Box::new(a), Box::new(b))
}

fn num(v: f64) -> Expr {
    Expr::Num(v)
}

/// 条件の 1 変数の範囲 `lo < x < hi`
fn range_of(f: &Formula, x: &str) -> Option<SetE> {
    let Formula::Chain(c) = f else { return None };
    let is = |e: &Expr| matches!(e, Expr::Var(v) if v == x);
    let far = |s: f64| num(s * f64::INFINITY);
    let fixed = |e: &Expr| !e.uses_var(x);
    let open = |r: &Rel| matches!(r, Rel::Lt | Rel::Gt);
    match (c.exprs.as_slice(), c.rels.as_slice()) {
        ([a, m, b], [p, q]) if is(m) && fixed(a) && fixed(b) => {
            if matches!((p, q), (Rel::Lt | Rel::Le, Rel::Lt | Rel::Le)) {
                return Some(SetE::Interval { lo: a.clone(), hi: b.clone(), lo_open: open(p), hi_open: open(q) });
            }
            matches!((p, q), (Rel::Gt | Rel::Ge, Rel::Gt | Rel::Ge)).then(|| SetE::Interval { lo: b.clone(), hi: a.clone(), lo_open: open(q), hi_open: open(p) })
        }
        ([a, b], [r]) => {
            let (e, up) = if is(a) && fixed(b) { (b, matches!(r, Rel::Gt | Rel::Ge)) } else if is(b) && fixed(a) { (a, matches!(r, Rel::Lt | Rel::Le)) } else {
                // |x| < a
                let (Expr::Call(Func::Abs, v), true, true) = (a, fixed(b), matches!(r, Rel::Lt | Rel::Le)) else { return None };
                return is(&v[0]).then(|| SetE::Interval { lo: Expr::Neg(Box::new(b.clone())), hi: b.clone(), lo_open: open(r), hi_open: open(r) });
            };
            (*r != Rel::Eq).then_some(())?;
            Some(if up { SetE::Interval { lo: e.clone(), hi: far(1.0), lo_open: open(r), hi_open: true } } else { SetE::Interval { lo: far(-1.0), hi: e.clone(), lo_open: true, hi_open: open(r) } })
        }
        _ => None,
    }
}

/// 割り算・tan などを、分子と分母に
pub(super) fn fraction(e: &Expr) -> (Expr, Expr) {
    let one = num(1.0);
    match e {
        Expr::Neg(a) => {
            let (n, d) = fraction(a);
            (Expr::Neg(Box::new(n)), d)
        }
        Expr::Bin(op @ (BinOp::Add | BinOp::Sub), a, b) => {
            let ((p, q), (r, s)) = (fraction(a), fraction(b));
            if q == one && s == one {
                return (bin(*op, p, r), one);
            }
            if q == s {
                return (bin(*op, p, r), q);
            }
            (bin(*op, bin(BinOp::Mul, p, s.clone()), bin(BinOp::Mul, r, q.clone())), bin(BinOp::Mul, q, s))
        }
        Expr::Bin(BinOp::Mul, a, b) => {
            let ((p, q), (r, s)) = (fraction(a), fraction(b));
            (bin(BinOp::Mul, p, r), if q == one { s } else if s == one { q } else { bin(BinOp::Mul, q, s) })
        }
        Expr::Bin(BinOp::Div, a, b) => {
            let ((p, q), (r, s)) = (fraction(a), fraction(b));
            (if s == one { p } else { bin(BinOp::Mul, p, s) }, if q == one { r } else { bin(BinOp::Mul, q, r) })
        }
        Expr::Call(f @ (Func::Tan | Func::Cot | Func::Sec | Func::Csc), v) => {
            let (s, c) = (Expr::Call(Func::Sin, v.clone()), Expr::Call(Func::Cos, v.clone()));
            match f {
                Func::Tan => (s, c),
                Func::Cot => (c, s),
                Func::Sec => (one, c),
                _ => (one, s),
            }
        }
        e => (e.clone(), one),
    }
}

/// 有界な区間の上で $F\ge0$（`strict` なら中で $F>0$、入っている端でも）
struct Field {
    /// $F,F',F'',\dots$
    slopes: Vec<Expr>,
    programs: Vec<Option<Program>>,
}

impl Field {
    fn new(f: &Expr, x: &str, params: &Params) -> Option<Field> {
        let mut slopes = vec![f.clone()];
        for _ in 0..ORDER {
            let Ok(d) = crate::diff::diff(slopes.last()?, x) else { break };
            slopes.push(d);
        }
        let programs = slopes.iter().map(|e| Program::compile_with(e, &[x], params).ok().filter(Program::supports_interval)).collect();
        Some(Field { slopes, programs })
    }

    /// k 階の導関数の、区間の上の値の範囲（決まっていない所があれば None）
    fn over(&self, k: usize, lo: f64, hi: f64) -> Option<(f64, f64)> {
        let v = self.programs.get(k)?.as_ref()?.eval_interval_dec(&[Interval::new(lo, hi)]);
        if v.is_empty() || v.dec < Dec::Def {
            return None;
        }
        let i = v.interval();
        Some((i.lo, i.hi))
    }
}

/// 閉区間の中で $f>0$ か（端では 0 でもよい）。答えは、左右の端で 0 でないか
pub(super) fn positive_on(f: &Expr, x: &str, lo: &Expr, hi: &Expr, params: &Params) -> Option<(bool, bool)> {
    let set = SetE::Interval { lo: lo.clone(), hi: hi.clone(), lo_open: false, hi_open: false };
    let (a, b, _) = super::crossing::ends(Some(&set), params)?;
    if !(a.is_finite() && b.is_finite() && a < b) {
        return None;
    }
    let field = Field::new(f, x, params)?;
    // 端で 0 になる階数
    let zeros = |end: &Expr| -> usize {
        field.slopes.iter().take_while(|d| crate::belongs::is_exact_zero(&d.substitute(&|v| (v == x).then(|| end.clone())), params)).count()
    };
    let (left, right) = (zeros(lo), zeros(hi));
    if left == field.slopes.len() || right == field.slopes.len() {
        return None;
    }
    // 端の値は、区間の端の丸めの外側まで
    let (lo, hi) = (a.next_down(), b.next_up());
    let mut stack = vec![(lo, hi, 0usize)];
    while let Some((p, q, deep)) = stack.pop() {
        if field.over(0, p, q).is_some_and(|v| v.0 > 0.0) {
            continue;
        }
        // 端で k 階まで 0 なら、k 階の導関数の符号で: F(x)=F^(k)(ξ)(x−a)^k/k!
        if p == lo && left > 0 && field.over(left, p, q).is_some_and(|v| v.0 > 0.0) {
            continue;
        }
        if q == hi && right > 0 && field.over(right, p, q).is_some_and(|v| if right % 2 == 0 { v.0 > 0.0 } else { v.1 < 0.0 }) {
            continue;
        }
        if deep >= HALVES {
            return None;
        }
        let m = (p + q) / 2.0;
        stack.push((p, m, deep + 1));
        stack.push((m, q, deep + 1));
    }
    Some((left == 0, right == 0))
}

/// 有界な区間の `l r e`
fn bounded(l: &Expr, r: Rel, e: &Expr, x: &str, set: &SetE, params: &Params) -> Option<bool> {
    let SetE::Interval { lo, hi, lo_open, hi_open } = set else { return None };
    let (low, high, strict) = match r {
        Rel::Lt => (l, e, true),
        Rel::Le => (l, e, false),
        Rel::Gt => (e, l, true),
        Rel::Ge => (e, l, false),
        Rel::Eq => return None,
    };
    let gap = bin(BinOp::Sub, super::crossing::opened(high, x, params)?, super::crossing::opened(low, x, params)?);
    let inside = SetE::Interval { lo: lo.clone(), hi: hi.clone(), lo_open: true, hi_open: true };
    if !smooth(&gap, x, Some(&inside), params) && !gap_is_fraction(&gap) {
        return None;
    }
    let (top, bottom) = fraction(&gap);
    // 分母が正（負なら符号を替える）
    let (top, edges) = if bottom == num(1.0) { (top, (true, true)) } else if let Some(e) = positive_on(&bottom, x, lo, hi, params) { (top, e) } else {
        let e = positive_on(&Expr::Neg(Box::new(bottom)), x, lo, hi, params)?;
        (Expr::Neg(Box::new(top)), e)
    };
    // 入っている端で分母が 0 なら、そこでは値が無い
    if !lo_open && !edges.0 || !hi_open && !edges.1 {
        return None;
    }
    let (left, right) = positive_on(&top, x, lo, hi, params)?;
    (!strict || (*lo_open || left) && (*hi_open || right)).then_some(true)
}

fn gap_is_fraction(e: &Expr) -> bool {
    fraction(e).1 != num(1.0)
}

/// どの $n\ge1$ でも正と、形から分かる式か
fn plainly_positive(e: &Expr, n: &str) -> bool {
    match e {
        Expr::Num(v) => *v > 0.0,
        Expr::Const(crate::parser::Constant::E | crate::parser::Constant::Pi) => true,
        Expr::Var(v) => v == n,
        Expr::Bin(BinOp::Add | BinOp::Mul | BinOp::Div, a, b) => plainly_positive(a, n) && plainly_positive(b, n),
        Expr::Bin(BinOp::Pow, a, _) => plainly_positive(a, n),
        Expr::Call(Func::Gamma | Func::Sqrt | Func::Exp, v) => plainly_positive(&v[0], n) || matches!(e, Expr::Call(Func::Exp, _)),
        Expr::Call(Func::Surd, v) => plainly_positive(&v[0], n),
        _ => false,
    }
}

fn ln(e: &Expr) -> Expr {
    match e {
        Expr::Const(crate::parser::Constant::E) => num(1.0),
        Expr::Num(v) if *v == 1.0 => num(0.0),
        e => Expr::Call(Func::Ln, vec![e.clone()]),
    }
}

/// $\ln e(n+1)-\ln e(n)$
fn step(e: &Expr, n: &str) -> Option<Expr> {
    let next = |e: &Expr| e.substitute(&|v| (v == n).then(|| bin(BinOp::Add, Expr::Var(n.into()), num(1.0))));
    if !e.uses_var(n) {
        return Some(num(0.0));
    }
    Some(match e {
        Expr::Bin(BinOp::Mul, a, b) => bin(BinOp::Add, step(a, n)?, step(b, n)?),
        Expr::Bin(BinOp::Div, a, b) => bin(BinOp::Sub, step(a, n)?, step(b, n)?),
        Expr::Bin(BinOp::Pow, a, b) if !b.uses_var(n) => bin(BinOp::Mul, (**b).clone(), step(a, n)?),
        Expr::Bin(BinOp::Pow, a, b) => {
            if !plainly_positive(a, n) || factorial(a) {
                return None;
            }
            bin(BinOp::Sub, bin(BinOp::Mul, next(b), ln(&next(a))), bin(BinOp::Mul, (**b).clone(), ln(a)))
        }
        Expr::Call(Func::Sqrt, v) => bin(BinOp::Div, step(&v[0], n)?, num(2.0)),
        Expr::Call(Func::Gamma, v) => {
            let (l, _) = super::induction::linear(&v[0], n).filter(|l| (1..=4).contains(&l.0))?;
            (plainly_positive(&v[0], n)).then_some(())?;
            (0..l).fold(num(0.0), |s, k| bin(BinOp::Add, s, ln(&bin(BinOp::Add, v[0].clone(), num(k as f64)))))
        }
        e => {
            plainly_positive(e, n).then_some(())?;
            bin(BinOp::Sub, ln(&next(e)), ln(e))
        }
    })
}

/// $\ln\frac ab=\ln a-\ln b$・$\ln(ab)=\ln a+\ln b$（どれも正）
fn split_logs(e: &Expr) -> Expr {
    e.rewrite(&|x| match x {
        Expr::Call(Func::Ln, v) => match &v[0] {
            Expr::Bin(BinOp::Div, a, b) => Some(bin(BinOp::Sub, split_logs(&ln(a)), split_logs(&ln(b)))),
            Expr::Bin(BinOp::Mul, a, b) => Some(bin(BinOp::Add, split_logs(&ln(a)), split_logs(&ln(b)))),
            _ => None,
        },
        _ => None,
    })
}

fn factorial(e: &Expr) -> bool {
    let hit = std::cell::Cell::new(false);
    e.rewrite(&|x| {
        hit.set(hit.get() || matches!(x, Expr::Call(Func::Gamma | Func::NCr, _)));
        None
    });
    hit.get()
}

/// 二項係数を階乗に
fn binomials(e: &Expr) -> Expr {
    e.rewrite(&|x| match x {
        Expr::Call(Func::NCr, v) => {
            let f = |e: Expr| Expr::Call(Func::Gamma, vec![bin(BinOp::Add, e, num(1.0))]);
            let (n, k) = (binomials(&v[0]), binomials(&v[1]));
            // 2n − n は n
            let rest = match (super::induction::linear(&n, "n"), super::induction::linear(&k, "n")) {
                (Some((a, b)), Some((c, d))) => bin(BinOp::Add, bin(BinOp::Mul, num((a - c) as f64), Expr::Var("n".into())), num((b - d) as f64)),
                _ => bin(BinOp::Sub, n.clone(), k.clone()),
            };
            Some(bin(BinOp::Div, f(n), bin(BinOp::Mul, f(k), f(rest))))
        }
        _ => None,
    })
}

/// 階乗のある、正の数どうしの `l r e`
fn products(l: &Expr, r: Rel, e: &Expr, n: &str, from: i64, params: &Params) -> Option<bool> {
    let (low, high, r) = match r {
        Rel::Lt | Rel::Le => (binomials(l), binomials(e), r),
        Rel::Gt => (binomials(e), binomials(l), Rel::Lt),
        Rel::Ge => (binomials(e), binomials(l), Rel::Le),
        Rel::Eq => return None,
    };
    if !factorial(&low) && !factorial(&high) {
        return None;
    }
    // 0 ≤ 正の式
    if matches!(low, Expr::Num(z) if z <= 0.0) && plainly_positive(&high, n) {
        return Some(true);
    }
    // n 乗根は、両辺を n 乗
    let (low, high) = match (&low, &high) {
        (Expr::Call(Func::Surd, v), h) if matches!(&v[1], Expr::Var(k) if k == n) => (v[0].clone(), bin(BinOp::Pow, h.clone(), Expr::Var(n.into()))),
        (l, Expr::Call(Func::Surd, v)) if matches!(&v[1], Expr::Var(k) if k == n) => (bin(BinOp::Pow, l.clone(), Expr::Var(n.into())), v[0].clone()),
        _ => (low, high),
    };
    (plainly_positive(&low, n) && plainly_positive(&high, n)).then_some(())?;
    let first = |e: &Expr| e.substitute(&|v| (v == n).then(|| num(from as f64)));
    crate::belongs::holds(&chain(first(&low), r, first(&high)), params).filter(|t| *t)?;
    let d = split_logs(&bin(BinOp::Sub, step(&high, n)?, step(&low, n)?));
    let range = SetE::Interval { lo: num(from as f64), hi: num(f64::INFINITY), lo_open: false, hi_open: true };
    // 実数の変数として。決まらなければ、始めの値が 0 以上で、導関数も 0 以上なことから
    let d = d.substitute(&|v| (v == n).then(|| Expr::Var("x".into())));
    let rising = |e: Expr| told(&quant("x", Some(&range), chain(num(0.0), Rel::Le, e)), params) == Some(true);
    if rising(d.clone()) {
        return Some(true);
    }
    let start = d.substitute(&|v| (v == "x").then(|| num(from as f64)));
    (crate::belongs::holds(&chain(num(0.0), Rel::Le, start), params) == Some(true) && rising(crate::diff::diff(&d, "x").ok()?)).then_some(true)
}

/// 番号の入った和 $\sum_{k=\alpha n+a}^{\beta n+b}t_k$（$t_k$ に n は無い）のある式の、$n$ を 1 進めたときに増える分
fn growth(e: &Expr, n: &str, summed: &std::cell::Cell<bool>) -> Option<Expr> {
    if !e.uses_var(n) {
        return Some(num(0.0));
    }
    match e {
        Expr::Binder { op, var, args, body } if op == "sum" && !body.uses_var(n) => {
            let [lo, hi] = args.as_slice() else { return None };
            let ends = |e: &Expr| if e.uses_var(n) { super::index_form(e, n) } else { Some((0, 0)) };
            let ((up, _), (top, _)) = (ends(lo)?, ends(hi)?);
            ((0..=6).contains(&up) && (0..=6).contains(&top)).then_some(())?;
            summed.set(true);
            let at = |end: &Expr, i: i64| body.substitute(&|v| (v == var).then(|| bin(BinOp::Add, end.clone(), num(i as f64))));
            let gained = (1..=top).map(|i| at(hi, i)).fold(num(0.0), |s, t| bin(BinOp::Add, s, t));
            Some((0..up).map(|i| at(lo, i)).fold(gained, |s, t| bin(BinOp::Sub, s, t)))
        }
        Expr::Neg(a) => Some(Expr::Neg(Box::new(growth(a, n, summed)?))),
        Expr::Bin(op @ (BinOp::Add | BinOp::Sub), a, b) => Some(bin(*op, growth(a, n, summed)?, growth(b, n, summed)?)),
        Expr::Bin(op @ (BinOp::Mul | BinOp::Div), a, b) if !b.uses_var(n) => Some(bin(*op, growth(a, n, summed)?, (**b).clone())),
        Expr::Bin(BinOp::Mul, a, b) if !a.uses_var(n) => Some(bin(BinOp::Mul, (**a).clone(), growth(b, n, summed)?)),
        e => {
            let hit = std::cell::Cell::new(false);
            e.rewrite(&|x| {
                hit.set(hit.get() || matches!(x, Expr::Binder { .. }));
                None
            });
            (!hit.get()).then(|| bin(BinOp::Sub, e.substitute(&|v| (v == n).then(|| bin(BinOp::Add, Expr::Var(n.into()), num(1.0)))), e.clone()))
        }
    }
}

/// 和のある `l r e`: 始めの番号で成り立ち、両辺の差が、n を 1 進めても 0 へ近づかない（$\frac1{n+1}+\dots+\frac1{2n}\ge\frac12$）
fn sums(l: &Expr, r: Rel, e: &Expr, n: &str, from: i64, params: &Params) -> Option<bool> {
    let (low, high, r) = match r {
        Rel::Lt | Rel::Le => (l, e, r),
        Rel::Gt => (e, l, Rel::Lt),
        Rel::Ge => (e, l, Rel::Le),
        Rel::Eq => return None,
    };
    let summed = std::cell::Cell::new(false);
    let d = growth(&bin(BinOp::Sub, high.clone(), low.clone()), n, &summed)?;
    summed.get().then_some(())?;
    let first = |e: &Expr| e.substitute(&|v| (v == n).then(|| num(from as f64)));
    crate::belongs::holds(&chain(first(low), r, first(high)), params).filter(|t| *t)?;
    let range = SetE::Interval { lo: num(from as f64), hi: num(f64::INFINITY), lo_open: false, hi_open: true };
    let d = d.substitute(&|v| (v == n).then(|| Expr::Var("x".into())));
    (told(&quant("x", Some(&range), chain(num(0.0), Rel::Le, d)), params) == Some(true)).then_some(true)
}

const PAIRS: &str = "となりどうしの大小に分けて確かめました";
const ENDS: &str = "区間を分けて、丸めを入れた計算で差の符号を確かめました（端で 0 になる所は、導関数の符号で）";
const GROWS: &str = "始めの番号で成り立ち、n を 1 進めても両辺の差が縮まらないことから（帰納法）";
const STEPS: &str = "n を 1 進めても、両辺の比の対数が減らないことから（帰納法）";

/// ほかの道より先に [`decide`] で調べる文か: 番号の文で、和・階乗のある鎖か、階乗と $n^n$ の形の累乗のある不等式。
/// ほかの道は、大きな番号まで値を求めるので時間がかかる
pub(super) fn first(f: &Formula) -> bool {
    let Formula::Quant { exists: false, var, range, body } = f else { return false };
    let (Some(SetE::Numbers('ℕ')), Formula::Chain(c)) = (range.as_deref(), &**body) else { return false };
    let (summed, towers) = (std::cell::Cell::new(false), std::cell::Cell::new(false));
    for e in &c.exprs {
        e.rewrite(&|x| {
            summed.set(summed.get() || matches!(x, Expr::Binder { op, .. } if op == "sum"));
            towers.set(towers.get() || matches!(x, Expr::Bin(BinOp::Pow, a, b) if a.uses_var(var) && b.uses_var(var)));
            None
        });
    }
    let fact = c.exprs.iter().any(factorial);
    !c.rels.contains(&Rel::Eq) && (c.rels.len() > 1 && (summed.get() || fact) || fact && towers.get())
}

/// 決まらなかった文 `f` の答えと、確かめ方
pub(super) fn decide(f: &Formula, params: &Params) -> Option<(Answer, &'static str)> {
    let Formula::Quant { exists: false, var, range, body } = f else { return None };
    let mut first = 1;
    // 範囲を条件で書いた文
    let (range, body) = match &**body {
        Formula::Implies(c, b) if matches!(range.as_deref(), Some(SetE::Numbers('ℕ'))) => {
            let SetE::Interval { lo: Expr::Num(lo), hi, lo_open, .. } = range_of(c, var)? else { return None };
            (hi.infinity_sign() == Some(1)).then_some(())?;
            first = if lo_open { lo.floor() as i64 + 1 } else { lo.ceil() as i64 }.max(1);
            (range.clone(), b)
        }
        Formula::Implies(c, b) if range.is_none() || matches!(range.as_deref(), Some(SetE::Numbers('ℝ'))) => (Some(Box::new(range_of(c, var)?)), b),
        _ => (range.clone(), body),
    };
    let chains: Vec<&Chain> = match &**body {
        Formula::Chain(c) => vec![c],
        Formula::And(v) => v.iter().map(|g| if let Formula::Chain(c) = g { Some(c) } else { None }).collect::<Option<_>>()?,
        _ => return None,
    };
    let pairs: Vec<(&Expr, Rel, &Expr)> = chains.iter().flat_map(|c| c.rels.iter().enumerate().map(|(k, r)| (&c.exprs[k], *r, &c.exprs[k + 1]))).collect();
    if pairs.is_empty() || pairs.iter().any(|p| p.1 == Rel::Eq) || pairs.iter().all(|p| !p.0.uses_var(var) && !p.2.uses_var(var)) {
        return None;
    }
    let natural = matches!(range.as_deref(), Some(SetE::Numbers('ℕ')));
    let split = pairs.len() > 1 || matches!(&**body, Formula::Implies(..));
    let mut why = PAIRS;
    for (l, r, e) in &pairs {
        // 和・階乗の帰納法は速いので、先に
        let quick = |f: &dyn Fn() -> Option<bool>| natural && crate::expand::isolated(f).is_some();
        if quick(&|| sums(l, *r, e, var, first, params)) {
            why = GROWS;
            continue;
        }
        if quick(&|| products(l, *r, e, var, first, params)) {
            why = STEPS;
            continue;
        }
        // もとのままの 1 つの文は、もう調べてある
        let asked = (first == 1 && (split || range != f_range(f))).then(|| quant(var, range.as_deref(), chain((*l).clone(), *r, (*e).clone())));
        let known = asked.and_then(|g| crate::expand::isolated(|| super::known(&g, params)));
        match known {
            Some((true, _)) => continue,
            Some((false, at)) => return Some((Answer::Known(false, at), PAIRS)),
            None => {}
        }
        if natural {
            return None;
        } else {
            bounded(l, *r, e, var, range.as_deref()?, params)?;
            why = ENDS;
        }
    }
    Some((Answer::Known(true, Vec::new()), why))
}

fn f_range(f: &Formula) -> Option<Box<SetE>> {
    if let Formula::Quant { range, .. } = f { range.clone() } else { None }
}
