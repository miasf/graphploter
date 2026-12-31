//! 上の端に番号 n のある和・積の等式 $\sum_{k=a}^{n+c}f(k)=G(n)$・$\prod_{k=a}^{n+c}f(k)=G(n)$ を、番号の帰納法で。
//!
//! 初めの番号で $G=f(a)$、次の番号で $G(n+1)-G(n)=f(n+c+1)$（積は $G(n+1)=G(n)f(n+c+1)$）を、文字のまま確かめる。
//! $\sum_{k=1}^n\cos kx=\frac{\sin\frac{nx}2\cos\frac{(n+1)x}2}{\sin\frac x2}$ は、通分した分子で三角関数の等式になる。
//! $2^n$ の入った $\prod_{k=1}^n\cos\frac x{2^k}$ は、$2^{n+1}=2\cdot2^n$ と書いて $2^n$ を 1 つの文字に

use crate::diff::{add, mul, sub};
use crate::eval::Params;
use crate::parser::{BinOp, Expr, Formula, Rel, SetE};

/// 分子と、分母の因子（式と指数）
type Ratio = (Expr, Vec<(Expr, u32)>);

fn product(factors: &[(Expr, u32)]) -> Expr {
    factors.iter().fold(Expr::Num(1.0), |p, (e, k)| if *k == 0 { p } else { mul(p, if *k == 1 { e.clone() } else { crate::diff::pow(e.clone(), Expr::Num(f64::from(*k))) }) })
}

/// 通分。分母は因子ごとに持ち、同じ因子は 1 度だけ掛ける（$\sin x\cos^nx$ の入った和で、分子を大きくしない）
fn ratio(e: &Expr) -> Ratio {
    let join = |mut a: Vec<(Expr, u32)>, b: Vec<(Expr, u32)>| {
        for (e, k) in b {
            match a.iter_mut().find(|f| f.0 == e) {
                Some(f) => f.1 += k,
                None => a.push((e, k)),
            }
        }
        a
    };
    match e {
        Expr::Bin(BinOp::Div, a, b) => {
            let ((p, q), (r, s)) = (ratio(a), ratio(b));
            let mut parts = Vec::new();
            factors(&r, 1, &mut parts);
            (mul(p, product(&s)), join(q, parts))
        }
        Expr::Bin(BinOp::Mul, a, b) => {
            let ((p, q), (r, s)) = (ratio(a), ratio(b));
            (mul(p, r), join(q, s))
        }
        Expr::Bin(op @ (BinOp::Add | BinOp::Sub), a, b) => {
            let ((p, q), (r, s)) = (ratio(a), ratio(b));
            let of = |v: &[(Expr, u32)], e: &Expr| v.iter().find(|f| f.0 == *e).map_or(0, |f| f.1);
            let mut all = q.clone();
            for (e, k) in &s {
                match all.iter_mut().find(|f| f.0 == *e) {
                    Some(f) => f.1 = f.1.max(*k),
                    None => all.push((e.clone(), *k)),
                }
            }
            let missing = |own: &[(Expr, u32)]| product(&all.iter().map(|(e, k)| (e.clone(), k - of(own, e))).collect::<Vec<_>>());
            let (p, r) = (mul(p, missing(&q)), mul(r, missing(&s)));
            (if *op == BinOp::Add { add(p, r) } else { sub(p, r) }, all)
        }
        Expr::Neg(a) => {
            let (p, q) = ratio(a);
            (crate::diff::neg(p), q)
        }
        e => (e.clone(), Vec::new()),
    }
}

/// 積の因子（1 は除く）
fn factors(e: &Expr, times: u32, out: &mut Vec<(Expr, u32)>) {
    match e {
        Expr::Bin(BinOp::Mul, a, b) => {
            factors(a, times, out);
            factors(b, times, out);
        }
        Expr::Bin(BinOp::Pow, a, k) if matches!(&**k, Expr::Num(k) if k.fract() == 0.0 && (1.0..=9.0).contains(k)) => {
            let Expr::Num(k) = &**k else { return };
            factors(a, times * *k as u32, out);
        }
        Expr::Num(v) if *v == 1.0 => {}
        e => match out.iter_mut().find(|f| f.0 == *e) {
            Some(f) => f.1 += times,
            None => out.push((e.clone(), times)),
        },
    }
}

struct Sum {
    product: bool,
    var: String,
    lo: f64,
    hi: Expr,
    body: Expr,
}

/// 両辺を通して 1 つだけの和（か積）
fn only(l: &Expr, r: &Expr) -> Option<Sum> {
    let found = std::cell::RefCell::new(Vec::new());
    for e in [l, r] {
        let _ = e.rewrite(&|x| {
            if let Expr::Binder { op, var, args, body } = x {
                found.borrow_mut().push(match (op.as_str(), args.as_slice()) {
                    ("sum" | "prod", [Expr::Num(a), hi]) if a.fract() == 0.0 => Some(Sum { product: op == "prod", var: var.clone(), lo: *a, hi: hi.clone(), body: (**body).clone() }),
                    _ => None,
                });
            }
            None
        });
    }
    let mut found = found.into_inner();
    if found.len() == 1 { found.pop()? } else { None }
}

/// `n` に数 `by` を足した式。$b^{n+c}$ は $b^c\cdot b^n$ の形に
fn shifted(e: &Expr, n: &str, by: f64) -> Expr {
    let plus = |by: f64| if by == 0.0 { Expr::Var(n.into()) } else { add(Expr::Var(n.into()), Expr::Num(by)) };
    e.substitute(&|v| (v == n).then(|| plus(by)))
}

/// $n+c$・$c+n$・$n-c$・$n$ の c
fn offset(e: &Expr, n: &str) -> Option<f64> {
    let at = |v: f64| {
        let e = e.substitute(&|x| (x == n).then_some(Expr::Num(v)));
        let mut out = [0.0];
        crate::eval::Program::compile(&e, &[]).ok()?.eval_batch_real(&[], &mut out);
        out[0].is_finite().then_some(out[0])
    };
    let a = at(0.0).filter(|a| a.fract() == 0.0)?;
    let letter = [n.to_string()];
    crate::discrete::letters::proved(e, &add(Expr::Var(n.into()), Expr::Num(a)), &letter, &letter, &Params::new()).then_some(a)
}

/// $b^{n+c}$（b は n の無い式。数なら 2 以上の整数）を $b^cq$ に。q は $b^n$ の文字
fn powers(e: &Expr, n: &str) -> Option<(Expr, String)> {
    let q = "bǀn".to_string();
    let base = std::cell::RefCell::new(None::<Expr>);
    let ok = std::cell::Cell::new(true);
    let out = e.rewrite(&|x| {
        let Expr::Bin(BinOp::Pow, b, k) = x else { return None };
        if !k.uses_var(n) {
            return None;
        }
        let fits = match &**b {
            Expr::Num(b) => *b >= 2.0 && b.fract() == 0.0,
            b => !b.uses_var(n),
        };
        let same = fits && base.borrow().as_ref().is_none_or(|a| *a == **b);
        let Some(c) = offset(k, n).filter(|c| same && c.abs() <= 8.0) else {
            ok.set(false);
            return None;
        };
        *base.borrow_mut() = Some((**b).clone());
        let times = |c: f64| if let Expr::Num(b) = **b { Expr::Num(b.powf(c)) } else { crate::diff::pow((**b).clone(), Expr::Num(c)) };
        Some(if c >= 0.0 { mul(times(c), Expr::Var(q.clone())) } else { crate::diff::div(Expr::Var(q.clone()), times(-c)) })
    });
    (ok.get() && base.borrow().is_some()).then_some((out, q))
}

/// 等式を示せたか。`sure` は、番号の範囲と「値がある」ことの確かめ
pub(crate) fn proved(l: &Expr, r: &Expr, free: &[String], whole: &[String], sure: &dyn Fn(Formula) -> bool, params: &Params) -> bool {
    shown(l, r, free, whole, sure, params) == Some(true)
}

fn shown(l: &Expr, r: &Expr, free: &[String], whole: &[String], sure: &dyn Fn(Formula) -> bool, params: &Params) -> Option<bool> {
    const S: &str = "Sǀ";
    let s = only(l, r)?;
    let n = whole.iter().find(|n| s.hi.uses_var(n))?;
    let c = offset(&s.hi, n)?;
    if s.body.uses_var(n) || free.contains(&s.var) && s.var == *n {
        return None;
    }
    // 差 l − r は、和 S の 1 次式 αS + β
    let gap = sub(l.clone(), r.clone()).rewrite(&|x| matches!(x, Expr::Binder { op, .. } if op == "sum" || op == "prod").then(|| Expr::Var(S.into())));
    let at = |v: f64| gap.substitute(&|x| (x == S).then_some(Expr::Num(v)));
    // 角が nx の三角関数の等式は、「どの整数 n・実数 x でも」の文で
    let stated = |top: &Expr, free: &[String]| {
        let equal = Formula::Chain(crate::parser::Chain { exprs: vec![top.clone(), Expr::Num(0.0)], rels: vec![Rel::Eq], pos: vec![0; 2] });
        let all = free.iter().rev().fold(equal, |f, v| {
            let range = SetE::Numbers(if whole.contains(v) { 'ℤ' } else { 'ℝ' });
            Formula::Quant { exists: false, var: v.clone(), range: Some(Box::new(range)), body: Box::new(f) }
        });
        top.uses_var(n) && crate::expand::isolated(|| crate::judge::truth(&all, params)) == Some(true)
    };
    let zero = |e: &Expr| {
        let nothing = Expr::Num(0.0);
        // $r^n$ は、通分の前に 1 つの文字 q に（どの q でも 0 なら、$q=r^n$ でも 0）
        if let Some((e, q)) = powers(e, n) {
            let top = ratio(&e).0;
            let mut free = free.to_vec();
            free.push(q);
            if crate::discrete::letters::proved(&top, &nothing, &free, whole, params) || stated(&top, &free) {
                return true;
            }
        }
        let top = ratio(e).0;
        if crate::discrete::letters::proved(&top, &nothing, free, whole, params) {
            return true;
        }
        // 底の違うべきが残る式は、時間がかかるだけ
        let power = std::cell::Cell::new(false);
        let _ = top.rewrite(&|x| {
            power.set(power.get() || matches!(x, Expr::Bin(BinOp::Pow, _, k) if k.uses_var(n)));
            None
        });
        !power.get() && stated(&top, free)
    };
    // S について 1 次なので、導関数が係数
    let beta = at(0.0);
    let alpha = crate::diff::diff(&gap, S).ok()?;
    if alpha.uses_var(S) || !zero(&sub(shifted(&alpha, n, 1.0), alpha.clone())) || zero(&alpha) {
        return Some(false);
    }
    // 分母が 0 にならないこと・和が空でないこと
    let relation = |a: Expr, rel: Rel, b: Expr| Formula::Chain(crate::parser::Chain { exprs: vec![a, b], rels: vec![rel], pos: vec![0; 2] });
    let bottom = product(&ratio(&beta).1);
    if !matches!(bottom, Expr::Num(_)) && !sure(Formula::Not(Box::new(relation(bottom, Rel::Eq, Expr::Num(0.0))))) || !sure(relation(Expr::Num(s.lo), Rel::Le, s.hi.clone())) {
        return Some(false);
    }
    let body = |k: Expr| crate::bound::put(&s.body, &s.var, &k);
    let next = body(if c + 1.0 == 0.0 { Expr::Var(n.clone()) } else { add(Expr::Var(n.clone()), Expr::Num(c + 1.0)) });
    let first = |e: &Expr| e.substitute(&|v| (v == n).then_some(Expr::Num(s.lo - c)));
    let start = add(mul(first(&alpha), body(Expr::Num(s.lo))), first(&beta));
    let later = shifted(&beta, n, 1.0);
    let step = if s.product { sub(later, mul(beta, next)) } else { add(sub(later, beta), mul(alpha, next)) };
    Some(zero(&start) && zero(&step))
}
