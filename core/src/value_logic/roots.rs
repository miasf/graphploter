//! 動く範囲を書かない、条件つきの値域 $\max\{t\mid t^3-t\le x\}$（文書 33 の残りの組 2）。式で解ける形は [`crate::judge::bounds`] が先に答える。
//!
//! - 条件がどれも $t$ の多項式なら、根はどれも $|t|<R$、$R=1+2\max_k\lvert c_{n-k}/c_n\rvert^{1/k}$ にある（藤原の上界）。$R$ は座標の式のまま、
//!   $t=Rs$ として $s\in[-1,1]$ を細かく分け、条件に合ういちばん大きい所を二分法で詰める（[`crate::sweep::LAST`]）。
//!   $t=R$ で条件に合えば、その先もずっと合うので、上に有界でない。その点と、合う $t$ の無い点は描かない（値は NaN）
//! - 条件がどれも $t$ について同じ周期の関数なら、集合は空か、上にも下にも有界でないかのどちらか。上限はどこにも無い

use crate::diff::{add, div, mul, neg, sub};
use crate::functions::Func;
use crate::parser::{BinOp, Constant, Expr};

/// $[-R,R]$ を等分する数
const STEPS: f64 = 256.0;
/// 多項式の次数の限り
const DEGREE: usize = 12;

/// t の多項式の係数（低い次数から）。多項式でなければ None
fn coefficients(e: &Expr, t: &str) -> Option<Vec<Expr>> {
    if !e.uses_var(t) {
        return Some(vec![e.clone()]);
    }
    let zero = || Expr::Num(0.0);
    let go = |e: &Expr| coefficients(e, t);
    let joined = |a: Vec<Expr>, b: Vec<Expr>, op: fn(Expr, Expr) -> Expr| -> Vec<Expr> {
        (0..a.len().max(b.len())).map(|k| op(a.get(k).cloned().unwrap_or_else(zero), b.get(k).cloned().unwrap_or_else(zero))).collect()
    };
    let product = |a: &[Expr], b: &[Expr]| -> Option<Vec<Expr>> {
        let n = a.len() + b.len() - 1;
        (n <= DEGREE + 1).then(|| {
            let mut out = vec![zero(); n];
            for (i, x) in a.iter().enumerate() {
                for (j, y) in b.iter().enumerate() {
                    out[i + j] = add(out[i + j].clone(), mul(x.clone(), y.clone()));
                }
            }
            out
        })
    };
    match e {
        Expr::Var(_) => Some(vec![zero(), Expr::Num(1.0)]),
        Expr::Neg(a) => Some(go(a)?.into_iter().map(neg).collect()),
        Expr::Bin(BinOp::Add, a, b) => Some(joined(go(a)?, go(b)?, add)),
        Expr::Bin(BinOp::Sub, a, b) => Some(joined(go(a)?, go(b)?, sub)),
        Expr::Bin(BinOp::Mul, a, b) => product(&go(a)?, &go(b)?),
        Expr::Bin(BinOp::Div, a, b) if !b.uses_var(t) => Some(go(a)?.into_iter().map(|c| div(c, (**b).clone())).collect()),
        Expr::Bin(BinOp::Pow, a, k) => {
            let Expr::Num(k) = **k else { return None };
            if k.fract() != 0.0 || !(1.0..=DEGREE as f64).contains(&k) {
                return None;
            }
            let a = go(a)?;
            (1..k as usize).try_fold(a.clone(), |p, _| product(&p, &a))
        }
        _ => None,
    }
}

/// 数だけの式の値
fn number(e: &Expr) -> Option<f64> {
    match e {
        Expr::Num(v) => Some(*v),
        Expr::Const(Constant::Pi) => Some(std::f64::consts::PI),
        Expr::Const(Constant::E) => Some(std::f64::consts::E),
        Expr::Neg(a) => number(a).map(|v| -v),
        Expr::Bin(op, a, b) => {
            let (a, b) = (number(a)?, number(b)?);
            Some(match op {
                BinOp::Add => a + b,
                BinOp::Sub => a - b,
                BinOp::Mul => a * b,
                BinOp::Div => a / b,
                BinOp::Pow => a.powf(b),
            })
        }
        _ => None,
    }
}

/// 根の絶対値を超える数の式。t の無い条件なら None
fn beyond(c: &[Expr]) -> Option<Expr> {
    let n = c.iter().rposition(|c| !matches!(c, Expr::Num(v) if *v == 0.0)).filter(|n| *n > 0)?;
    let abs = |e: Expr| Expr::Call(Func::Abs, vec![e]);
    let most = (1..=n)
        .filter(|k| !matches!(c[n - k], Expr::Num(v) if v == 0.0))
        .map(|k| {
            let q = abs(div(c[n - k].clone(), c[n].clone()));
            if k == 1 { q } else { Expr::Bin(BinOp::Pow, Box::new(q), Box::new(Expr::Num(1.0 / k as f64))) }
        })
        .reduce(|a, b| Expr::Call(Func::Max, vec![a, b]));
    Some(add(Expr::Num(1.0), most.map_or(Expr::Num(0.0), |m| mul(Expr::Num(2.0), m))))
}

/// $t\to+\infty$ での多項式の符号（最高次の係数が数のとき）
fn far(c: &[Expr]) -> Option<f64> {
    let top = c.iter().rev().find(|c| !matches!(c, Expr::Num(v) if *v == 0.0))?;
    number(top).filter(|v| *v != 0.0).map(f64::signum)
}

/// 式の中の t が、どれも $\sin(kt+c)$・$\cos(kt+c)$ の中にあって、係数 $k$ が 1 つの数の整数倍か（全体が周期を持つ）
fn repeats(all: &[&Expr], t: &str) -> bool {
    fn visit(e: &Expr, t: &str, out: &mut Vec<f64>) -> bool {
        if !e.uses_var(t) {
            return true;
        }
        match e {
            Expr::Call(Func::Sin | Func::Cos | Func::Tan, a) if a.len() == 1 => {
                let Ok(k) = crate::diff::diff(&a[0], t) else { return false };
                let Some(k) = number(&k) else { return false };
                out.push(k);
                true
            }
            Expr::Neg(a) => visit(a, t, out),
            Expr::Bin(_, a, b) => visit(a, t, out) && visit(b, t, out),
            Expr::Call(_, a) => a.iter().all(|a| visit(a, t, out)),
            _ => false,
        }
    }
    let mut ks = Vec::new();
    if !all.iter().all(|e| visit(e, t, &mut ks)) {
        return false;
    }
    // 係数がどれも、初めの係数の分数倍（分母 12 まで）
    let Some(first) = ks.first().copied().filter(|k| *k != 0.0) else { return false };
    ks.iter().all(|k| (1..=12).any(|d| (k / first * f64::from(d)).fract() == 0.0))
}

/// 条件つきの値域の、点ごとの上限（`up` でなければ下限）の式。`margins` は「0 以上なら成り立つ」余裕。この道で決まらなければ None、
/// どの点でも無ければ `Err(どの点でも)`
pub(super) fn extent(margins: &[Expr], t: &str, up: bool) -> Option<Result<Expr, String>> {
    let side = if up { "上" } else { "下" };
    if margins.is_empty() {
        return None;
    }
    let moving: Vec<&Expr> = margins.iter().filter(|m| m.uses_var(t)).collect();
    if repeats(&moving, t) {
        return Some(Err(format!("条件が {t} について周期的なので、この集合は空か、{side}に有界でないかのどちらかです。{t} ∈ [0, 2π] のように、動く範囲を書いてください")));
    }
    // 下の端は、t の向きを逆にして上の端として求める
    let turned = |e: &Expr| if up { e.clone() } else { e.substitute(&|n: &str| (n == t).then(|| neg(Expr::Var(t.into())))) };
    let all: Vec<Expr> = margins.iter().map(turned).collect();
    let forms = all.iter().map(|e| coefficients(e, t)).collect::<Option<Vec<_>>>()?;
    // t の大きい所で、どの条件も成り立つ
    let moved: Vec<&Vec<Expr>> = forms.iter().zip(&all).filter(|(_, e)| e.uses_var(t)).map(|p| p.0).collect();
    if moved.len() == all.len() && moved.iter().all(|c| far(c) == Some(1.0)) {
        return Some(Err(format!("この集合はどの点でも{side}に有界でないので、{}がありません", if up { "上限・最大" } else { "下限・最小" })));
    }
    let r = forms.iter().filter_map(|c| beyond(c)).reduce(|a, b| Expr::Call(Func::Max, vec![a, b]))?;
    // 余裕の全部が 0 以上 ⇔ max(−余裕) ≤ 0
    let body = all.into_iter().map(neg).reduce(|a, b| Expr::Call(Func::Max, vec![a, b]))?;
    let at = |v: Expr| body.substitute(&|n: &str| (n == t).then(|| v.clone()));
    let last = Expr::Binder {
        op: crate::sweep::OP.into(),
        var: t.into(),
        args: vec![Expr::Num(-1.0), Expr::Num(1.0), Expr::Num(STEPS), Expr::Num(crate::sweep::LAST)],
        body: Box::new(at(mul(r.clone(), Expr::Var(t.into())))),
    };
    let value = mul(r.clone(), last);
    // 上の端 R で条件に合えば、有界でない
    let bounded = Expr::Call(Func::Guard, vec![value, at(r)]);
    Some(Ok(if up { bounded } else { neg(bounded) }))
}
