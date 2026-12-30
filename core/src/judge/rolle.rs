//! 方程式の解が、書いた数で全部であること $\forall x\in I\ (f(x)=g(x)\Leftrightarrow x=a\lor x=b)$ を、ロルの定理で。
//!
//! 区間 $I$ で滑らかな $h$ の $M$ 階の導関数がどこでも 0 でなければ、$h$ の零点は（重複度も数えて）$M$ 個以下。
//! 書いた数が全部 $h$ の零点で、その重複度の合計が $M$ なら、ほかに解は無い:
//!
//! - $2\ln x=\ln(x+2)\Leftrightarrow x=2$（$x>0$）: 差は増加するので、解は 1 つ
//! - $e^x=1+x\Leftrightarrow x=0$: 差の 2 階の導関数 $e^x$ は正で、0 は 2 重の零点
//!
//! $e^{\pm x}$ を掛けても零点は変わらないので、掛けた形でも試す

use super::crossing::opened;
use super::monotone::{chain, exponentials, quant, smooth, told};
use crate::eval::Params;
use crate::functions::Func;
use crate::parser::{BinOp, Expr, Formula, Rel, SetE};

/// 答えの注
pub(super) const WHY: &str = "書いた解の重複度の合計と同じ階数の導関数が 0 にならないので、ほかに解はありません（ロルの定理）";
/// 重複度の合計の上限
const MOST: usize = 5;

/// 零点と、重複度の合計が分かった式の、ほかの零点が無いか
fn only(h: &Expr, var: &str, range: Option<&SetE>, at: &[Expr], params: &Params) -> bool {
    if !smooth(h, var, range, params) {
        return false;
    }
    let zero = |e: &Expr, x: &Expr| crate::belongs::is_exact_zero(&e.substitute(&|v| (v == var).then(|| x.clone())), params);
    let mut slopes = vec![h.clone()];
    let mut total = 0;
    for x in at {
        let mut k = 0;
        loop {
            if slopes.len() <= k {
                let Ok(next) = crate::diff::diff(&slopes[k - 1], var) else { return false };
                slopes.push(exponentials(&next));
            }
            if !zero(&slopes[k], x) {
                break;
            }
            k += 1;
            total += 1;
            if total > MOST {
                return false;
            }
        }
        // 書いた数が、零点でない
        if k == 0 {
            return false;
        }
    }
    while slopes.len() <= total {
        let Ok(next) = crate::diff::diff(&slopes[slopes.len() - 1], var) else { return false };
        slopes.push(exponentials(&next));
    }
    let sign = |rel| told(&quant(var, range, chain(slopes[total].clone(), rel, Expr::Num(0.0))), params) == Some(true);
    total > 0 && (sign(Rel::Gt) || sign(Rel::Lt))
}

/// $x=a\lor x=b$ の数
fn listed(f: &Formula, var: &str, out: &mut Vec<Expr>) -> Option<()> {
    match f {
        Formula::Or(v) => v.iter().try_for_each(|f| listed(f, var, out)),
        Formula::Chain(c) if c.rels == [Rel::Eq] => {
            let own = |e: &Expr| matches!(e, Expr::Var(v) if v == var);
            let e = match c.exprs.as_slice() {
                [x, e] | [e, x] if own(x) && !e.uses_var(var) => e,
                _ => return None,
            };
            if !out.contains(e) {
                out.push(e.clone());
            }
            Some(())
        }
        Formula::In(Expr::Var(v), s) if v == var => match s {
            SetE::Finite(items) if items.iter().all(|e| !e.uses_var(var)) => {
                out.extend(items.iter().cloned());
                Some(())
            }
            _ => None,
        },
        _ => None,
    }
}


/// 真と示せるか（偽とは言わない）
pub(super) fn shown(f: &Formula, params: &Params) -> bool {
    let go = || -> Option<bool> {
        let Formula::Quant { exists: false, var, range, body } = f else { return None };
        let (when, then, both) = match &super::exponents::opened(body, var, 0)? {
            Formula::Implies(a, b) => (a.clone(), b.clone(), false),
            Formula::Iff(a, b) if listed(b, var, &mut Vec::new()).is_some() => (a.clone(), b.clone(), true),
            Formula::Iff(a, b) => (b.clone(), a.clone(), true),
            _ => return None,
        };
        // 前提の x∈ℝ・区間は、範囲に
        let mut range = range.as_deref().cloned();
        let mut equation = None;
        let mut parts = vec![*when];
        while let Some(p) = parts.pop() {
            match p {
                Formula::And(v) => parts.extend(v),
                Formula::True => {}
                Formula::In(Expr::Var(v), SetE::Numbers('ℝ')) if v == *var => {}
                Formula::In(Expr::Var(v), s @ SetE::Interval { .. }) if v == *var && matches!(range, None | Some(SetE::Numbers('ℝ'))) => range = Some(s),
                Formula::Chain(c) if c.rels == [Rel::Eq] && equation.is_none() => equation = Some((c.exprs[0].clone(), c.exprs[1].clone())),
                _ => return None,
            }
        }
        let (l, r) = equation?;
        let mut at = Vec::new();
        listed(&then, var, &mut at)?;
        // 範囲の外の数は、解でも、零点でもよい（⇒ だけ）。⇔ は、全部が範囲の中の解
        let inside = |x: &Expr| match &range {
            None | Some(SetE::Numbers('ℝ')) => Some(true),
            Some(s @ SetE::Interval { .. }) => crate::belongs::holds(&Formula::In(x.clone(), s.clone()), params),
            _ => None,
        };
        let mut own = Vec::new();
        for x in at {
            match inside(&x)? {
                true => own.push(x),
                false if both => return None,
                false => {}
            }
        }
        for (k, a) in own.iter().enumerate() {
            if own[..k].iter().any(|b| crate::belongs::equal(a, b, params) != Some(false)) {
                return None;
            }
        }
        let gap = exponentials(&opened(&Expr::Bin(BinOp::Sub, Box::new(l), Box::new(r)), var, params)?);
        let by = |s: f64| {
            let up = Expr::Call(Func::Exp, vec![Expr::Bin(BinOp::Mul, Box::new(Expr::Num(s)), Box::new(Expr::Var(var.clone())))]);
            fn spread(e: &Expr, up: &Expr) -> Expr {
                match e {
                    Expr::Bin(o @ (BinOp::Add | BinOp::Sub), a, b) => Expr::Bin(*o, Box::new(spread(a, up)), Box::new(spread(b, up))),
                    Expr::Neg(a) => Expr::Neg(Box::new(spread(a, up))),
                    e => crate::diff::mul(e.clone(), up.clone()),
                }
            }
            exponentials(&spread(&gap, &up))
        };
        Some([gap.clone(), by(-1.0), by(1.0)].iter().any(|h| only(h, var, range.as_ref(), &own, params)))
    };
    go() == Some(true)
}
