//! 「ある $T$ で、どの $x$ でも等しい」（$\exists T\in I\ \forall x\in J\ F(T,x)=G(T,x)$）を、片方の文字に数を入れて決める。
//!
//! - 偽: ある $x_0\in J$ で $\exists T\in I\ F(T,x_0)=G(T,x_0)$ が偽なら、元の文も偽。
//!   $\exists T>0\ \forall x\ (x+T)+\sin(x+T)=x+\sin x$ は、$x_0=0$ の $T+\sin T=0$ に正の解が無いので偽
//! - 真: ある $T_0\in I$ で $\forall x\in J\ F(T_0,x)=G(T_0,x)$ が真なら真。$T_0$ は、書きやすい数
//!   （分数・$\pi$ の分数倍・$\ln$・平方根）のうち、いくつかの $x$ で両辺が近い値になるものだけを試す
//!
//! $\forall T\ \exists x$ の文は、否定が同じ形ではないので扱わない。

use super::monotone::quant;
use super::Answer;
use crate::eval::{Params, Program};
use crate::functions::Func;
use crate::parser::{BinOp, Chain, Constant, Expr, Formula, Rel, SetE};

/// 真かどうかを正確に調べる $T_0$ の数の上限
const TRIED: usize = 4;

pub(super) struct Found {
    pub truth: bool,
    pub why: String,
    pub shown: Vec<(String, String)>,
}

pub(super) fn decide(f: &Formula, params: &Params) -> Option<Found> {
    let f = &super::induction::unfolded(f);
    let Formula::Quant { exists: true, var: t, range: ti, body } = f else { return None };
    let Formula::Quant { exists: false, var: x, range: xi, body } = &**body else { return None };
    let Formula::Chain(Chain { exprs, rels, .. }) = &**body else { return None };
    let ([l, r], [Rel::Eq]) = (exprs.as_slice(), rels.as_slice()) else { return None };
    if t == x || !line(ti.as_deref()) || !line(xi.as_deref()) || ![t, x].iter().all(|v| l.uses_var(v) || r.uses_var(v)) {
        return None;
    }
    let inside = |v: &Expr, s: Option<&SetE>| match s {
        None | Some(SetE::Numbers('ℝ')) => true,
        Some(s) => crate::belongs::holds(&Formula::In(v.clone(), s.clone()), params) == Some(true),
    };
    let sides = [l, r].map(|e| Program::compile_with(e, &[t.as_str(), x.as_str()], params).ok());
    let [Some(p), Some(q)] = &sides else { return None };
    let gap = |t0: f64, x0: f64| {
        let at = |g: &Program| {
            let mut out = [f64::NAN];
            g.eval_batch_real(&[&[t0], &[x0]], &mut out);
            out[0]
        };
        let (a, b) = (at(p), at(q));
        (a.is_finite() && b.is_finite()).then(|| (a - b).abs() / (1.0 + a.abs().max(b.abs())))
    };
    // 真: 書きやすい数のうち、近似で合うもの
    let points: Vec<f64> = [0.3, 1.1, -2.7, 5.9, 0.77, -0.41, 13.3].into_iter().filter(|v| inside(&num(*v), xi.as_deref())).collect();
    let fits = |t0: f64| {
        let gaps: Vec<f64> = points.iter().filter_map(|x0| gap(t0, *x0)).collect();
        gaps.len() >= 3 && gaps.iter().all(|g| *g < 1e-10)
    };
    let mut near: Vec<(f64, Expr, String)> = simple_numbers().into_iter().filter(|s| fits(s.0)).collect();
    near.retain(|s| inside(&s.1, ti.as_deref()));
    for (_, e, said) in near.iter().take(TRIED) {
        let rest = super::fill(&quant(x, xi.as_deref(), (**body).clone()), t, e);
        if told(&rest, params) == Some(true) {
            let name = crate::expand::screen_name(t);
            return Some(Found { truth: true, why: format!("この {name} を入れて、どの点でも等しいことを確かめました"), shown: vec![(t.clone(), format!("= {said}"))] });
        }
    }
    if !near.is_empty() {
        return None;
    }
    // 偽: 1 つの点だけで、もう合わない
    let half_turn = bin(BinOp::Div, Expr::Const(Constant::Pi), Expr::Num(2.0));
    [Expr::Num(0.0), Expr::Num(1.0), half_turn, num(-1.0), Expr::Num(2.0)].iter().filter(|v| inside(v, xi.as_deref())).find_map(|x0| {
        let one = super::fill(&quant_some(t, ti.as_deref(), (**body).clone()), x, x0);
        // 解があるかは、まず符号と区間の計算で（速い）
        let any = super::crossing::decide(&one, params).map(|r| r.truth).or_else(|| told(&one, params));
        (any == Some(false)).then(|| {
            let (name, other) = (crate::expand::screen_name(x), crate::expand::screen_name(t));
            Found { truth: false, why: format!("{name} {} だけでも、等しくなる {other} がありません", super::told(&super::Given::Exact(x0.clone()))), shown: Vec::new() }
        })
    })
}

/// 実数の範囲か（書いていないときは ℝ）
fn line(s: Option<&SetE>) -> bool {
    matches!(s, None | Some(SetE::Numbers('ℝ') | SetE::Interval { .. }))
}

fn quant_some(v: &str, range: Option<&SetE>, body: Formula) -> Formula {
    Formula::Quant { exists: true, var: v.to_string(), range: range.cloned().map(Box::new), body: Box::new(body) }
}

fn bin(op: BinOp, a: Expr, b: Expr) -> Expr {
    Expr::Bin(op, Box::new(a), Box::new(b))
}

fn num(v: f64) -> Expr {
    if v < 0.0 { Expr::Neg(Box::new(Expr::Num(-v))) } else { Expr::Num(v) }
}

/// 書きやすい数（値・式・書き方）を、簡単なものから: $\frac pq$・$\frac pq\pi$・$\ln\frac pq$・$\sqrt n$ と、その符号を変えたもの
fn simple_numbers() -> Vec<(f64, Expr, String)> {
    let mut ratios: Vec<(u32, u32)> = (1..=12).flat_map(|q| (1..=24).map(move |p| (p, q))).filter(|(p, q)| (2..=*q).all(|d| p % d != 0 || q % d != 0)).collect();
    ratios.sort_by_key(|(p, q)| (p + 2 * q, *q));
    let mut out = vec![(0.0, Expr::Num(0.0), "0".to_string())];
    let mut push = |v: f64, e: Expr, said: String| {
        out.push((v, e.clone(), said.clone()));
        out.push((-v, Expr::Neg(Box::new(e)), format!("−{said}")));
    };
    for (p, q) in ratios {
        let (a, b) = (f64::from(p), f64::from(q));
        let over = |top: Expr| if q == 1 { top } else { bin(BinOp::Div, top, Expr::Num(b)) };
        let under = |top: String| if q == 1 { top } else { format!("{top}/{q}") };
        push(a / b, over(Expr::Num(a)), under(p.to_string()));
        let pi = Expr::Const(Constant::Pi);
        push(a / b * std::f64::consts::PI, over(if p == 1 { pi } else { bin(BinOp::Mul, Expr::Num(a), pi) }), under(if p == 1 { "π".into() } else { format!("{p}π") }));
        if p > q {
            push((a / b).ln(), Expr::Call(Func::Ln, vec![over(Expr::Num(a))]), if q == 1 { format!("ln {p}") } else { format!("ln({p}/{q})") });
        }
        if q == 1 && a.sqrt().fract() != 0.0 {
            push(a.sqrt(), Expr::Call(Func::Sqrt, vec![Expr::Num(a)]), format!("√{p}"));
        }
    }
    out
}

fn told(f: &Formula, params: &Params) -> Option<bool> {
    match super::decide(f, params)?.0 {
        Answer::Known(t, _) => Some(t),
        Answer::Open { .. } => None,
    }
}
