//! 名前のある不等式。
//!
//! | 文 | 決め方 |
//! |---|---|
//! | $\lfloor\log_2n\rfloor+1\ge\log_2(n+1)$ | $B^j\le n<B^{j+1}$ の間で $\lfloor\log_Bn\rfloor=j$。$\log_B(n+d)$ は増加なので、区間の端だけを比べる |
//! | $p\ln\frac pq+(1-p)\ln\frac{1-p}{1-q}\ge0$ | 対数の和の不等式 $\sum a_i\ln\frac{a_i}{b_i}\ge\left(\sum a_i\right)\ln\frac{\sum a_i}{\sum b_i}$ で、$\sum a_i=\sum b_i$ のとき |
//! | $\int_0^x\frac{\sin t}t\,dt>0$（$x>0$） | 正で減っていく関数を掛けた $\sin$ の積分は、1 つ前の山が次の谷より大きい |

use super::{any, chain, integer, sides, unwrapped, Ask, Found};
use crate::diff::{add, div, mul, sub};
use crate::exact::vanish::{self, Zero};
use crate::functions::Func;
use crate::parser::{BinOp, Expr, Formula, Rel, SetE};

/// $c_1f+c_2$ の形の、$f$ と整数 $c_2$
fn shifted(e: &Expr) -> (&Expr, i64) {
    match e {
        Expr::Bin(BinOp::Add, a, b) => match (integer(b), integer(a)) {
            (Some(c), _) => (a, c),
            (_, Some(c)) => (b, c),
            _ => (e, 0),
        },
        Expr::Bin(BinOp::Sub, a, b) => integer(b).map_or((e, 0), |c| (a, -c)),
        _ => (e, 0),
    }
}

/// $\log_B u$ の B と u
fn logarithm(e: &Expr) -> Option<(i64, &Expr)> {
    let Expr::Bin(BinOp::Div, a, b) = e else { return None };
    let (Expr::Call(Func::Ln, u), Expr::Call(Func::Ln, b)) = (&**a, &**b) else { return None };
    Some((integer(b.first()?).filter(|b| (2..=64).contains(b))?, u.first()?))
}

pub(super) fn bits(ask: &Ask) -> Option<Found> {
    let (names, body) = unwrapped(ask.formula?);
    let [(n, Some(range))] = names.as_slice() else { return None };
    if *range != &SetE::Numbers('ℕ') {
        return None;
    }
    let Formula::Chain(c) = body else { return None };
    let ([l, r], [rel]) = (c.exprs.as_slice(), c.rels.as_slice()) else { return None };
    // ⌊log_B n⌋+c と log_B(n+d) のどちらが左か
    let floor = |e: &Expr| -> Option<(i64, i64)> {
        let (f, c) = shifted(e);
        let Expr::Call(Func::Floor, v) = f else { return None };
        let (b, u) = logarithm(v.first()?)?;
        matches!(u, Expr::Var(v) if v == n).then_some((b, c))
    };
    let smooth = |e: &Expr| -> Option<(i64, i64)> {
        let (f, c) = shifted(e);
        let (b, u) = logarithm(f)?;
        let (v, d) = shifted(u);
        (c == 0 && matches!(v, Expr::Var(v) if v == n) && d >= 0).then_some((b, d))
    };
    let (b, c, d, rel) = match (floor(l), smooth(r), smooth(l), floor(r)) {
        (Some((b, c)), Some((p, d)), ..) if b == p => (b, c, d, *rel),
        (.., Some((p, d)), Some((b, c))) if b == p => {
            let turned = match rel {
                Rel::Lt => Rel::Gt,
                Rel::Le => Rel::Ge,
                Rel::Gt => Rel::Lt,
                Rel::Ge => Rel::Le,
                Rel::Eq => Rel::Eq,
            };
            (b, c, d, turned)
        }
        _ => return None,
    };
    if !(0..=4).contains(&c) || d > 1000 {
        return None;
    }
    // B^j ≤ n ≤ B^{j+1}−1 で、B^{j+c} と n+d を比べる。両端だけ見ればよく、j が進むと差は B^j 倍で開くので、初めの 16 個で決まる
    let holds = |j: u32, n: i128| {
        let (p, q) = (i128::from(b).pow(j + c as u32), n + i128::from(d));
        match rel {
            Rel::Ge => p >= q,
            Rel::Gt => p > q,
            Rel::Le => p <= q,
            Rel::Lt => p < q,
            Rel::Eq => p == q,
        }
    };
    for j in 0..16u32 {
        let (lo, hi) = (i128::from(b).pow(j), i128::from(b).pow(j + 1) - 1);
        if let Some(at) = [lo, hi].into_iter().find(|n| !holds(j, *n)) {
            return Found::no(format!("反例: {n} = {at}（⌊log_{b} {n}⌋ = {j}）"));
        }
    }
    Found::yes(format!("{b}ʲ ≤ {n} < {b}ʲ⁺¹ の間では ⌊log_{b} {n}⌋ = j で、右の対数は増えていくだけなので、区間の両端の {n} で比べました"))
}

/// 項 $a\ln\frac ab$ の並び
fn terms(e: &Expr, out: &mut Vec<(Expr, Expr)>) -> Option<()> {
    match e {
        Expr::Bin(BinOp::Add, a, b) => {
            terms(a, out)?;
            terms(b, out)
        }
        Expr::Bin(BinOp::Mul, a, l) => {
            let Expr::Call(Func::Ln, v) = &**l else { return None };
            let Expr::Bin(BinOp::Div, p, q) = v.first()? else { return None };
            // 前の因数と、対数の分子が同じ
            (**a == **p).then(|| out.push(((**a).clone(), (**q).clone())))
        }
        _ => None,
    }
}

fn zero(e: &Expr, ask: &Ask) -> Zero {
    let names = super::free(e, ask.params);
    vanish::expr_with(e, ask.params, &names).map_or(Zero::Unknown, |(t, a)| vanish::decide(&t, &a, &[], ask.params))
}

/// 外側の ∀ を、別の中身に付け替えた文
fn under(f: &Formula, body: Formula) -> Formula {
    match f {
        Formula::Quant { exists: false, var, range, body: inner } => Formula::Quant { exists: false, var: var.clone(), range: range.clone(), body: Box::new(under(inner, body)) },
        _ => body,
    }
}

pub(super) fn gibbs(ask: &Ask) -> Option<Found> {
    let f = ask.formula?;
    let (names, body) = unwrapped(f);
    let Formula::Chain(c) = body else { return None };
    let ([l, r], [rel]) = (c.exprs.as_slice(), c.rels.as_slice()) else { return None };
    let sum = match rel {
        Rel::Ge if integer(r) == Some(0) => l,
        Rel::Le if integer(l) == Some(0) => r,
        _ => return None,
    };
    let mut parts = Vec::new();
    terms(sum, &mut parts)?;
    if parts.len() < 2 || names.is_empty() {
        return None;
    }
    let total = |k: usize| parts.iter().map(|p| if k == 0 { p.0.clone() } else { p.1.clone() }).reduce(add).expect("項がある");
    if zero(&sub(total(0), total(1)), ask) != Zero::Always(false) {
        return None;
    }
    // どの a・b も、範囲の中で正
    let positive = |e: &Expr| crate::judge::tried(&under(f, chain(e.clone(), Rel::Gt, Expr::Num(0.0))), ask.params) == Some(true);
    parts.iter().all(|(a, b)| positive(a) && positive(b)).then_some(())?;
    Found::yes("対数の和の不等式 Σ aᵢ ln(aᵢ/bᵢ) ≥ (Σ aᵢ) ln(Σ aᵢ/Σ bᵢ) で、Σ aᵢ = Σ bᵢ の場合です（ギブスの不等式）")
}

/// $\sin(ct)$ を抜いた残り。抜けなければ None
fn without_wave(e: &Expr, t: &str) -> Option<Expr> {
    let wave = |e: &Expr| matches!(e, Expr::Call(Func::Sin, v) if matches!(v.first(), Some(Expr::Var(n)) if n == t) || matches!(v.first(), Some(Expr::Bin(BinOp::Mul, a, b)) if integer(a).is_some_and(|c| c > 0) && matches!(&**b, Expr::Var(n) if n == t)));
    Some(match e {
        e if wave(e) => Expr::Num(1.0),
        Expr::Bin(BinOp::Mul, a, b) => match (without_wave(a, t), without_wave(b, t)) {
            (Some(a), None) => mul(a, (**b).clone()),
            (None, Some(b)) => mul((**a).clone(), b),
            _ => return None,
        },
        Expr::Bin(BinOp::Div, a, b) => div(without_wave(a, t)?, (**b).clone()),
        _ => return None,
    })
}

pub(super) fn decaying_wave(ask: &Ask) -> Option<Found> {
    let (names, body) = unwrapped(ask.formula?);
    let [(x, Some(range))] = names.as_slice() else { return None };
    // x > 0 の範囲
    match range {
        SetE::Interval { lo, lo_open, .. } if integer(lo).is_some_and(|v| v > 0 || v == 0 && *lo_open) => {}
        _ => return None,
    }
    let Formula::Chain(c) = body else { return None };
    let ([l, r], [rel]) = (c.exprs.as_slice(), c.rels.as_slice()) else { return None };
    let whole = match rel {
        Rel::Gt | Rel::Ge if integer(r) == Some(0) => l,
        Rel::Lt | Rel::Le if integer(l) == Some(0) => r,
        _ => return None,
    };
    let Expr::Binder { op, var, args, body } = whole else { return None };
    let fits = op == "int" && args.len() == 2 && integer(&args[0]) == Some(0) && matches!(&args[1], Expr::Var(v) if v == x);
    if !fits || body.uses_var(x) {
        return None;
    }
    let h = without_wave(body, var)?;
    if any(&h, &|e| matches!(e, Expr::Binder { .. } | Expr::Apply { .. } | Expr::Call(Func::Floor | Func::Sign | Func::Piece, _))) {
        return None;
    }
    let slope = crate::diff::diff(&h, var).ok()?;
    let all = |e: Expr, rel: Rel| {
        let range = SetE::Interval { lo: Expr::Num(0.0), hi: Expr::Num(f64::INFINITY), lo_open: true, hi_open: true };
        let f = Formula::Quant { exists: false, var: var.clone(), range: Some(Box::new(range)), body: Box::new(chain(e, rel, Expr::Num(0.0))) };
        crate::judge::tried(&f, ask.params) == Some(true)
    };
    (all(h, Rel::Gt) && all(slope, Rel::Lt)).then_some(())?;
    // t = 0 の近くで積分できる（sin t で打ち消すか、もともと有界）ことを、値で見る
    super::value_at(whole, &[(x, 1.0)], ask.params).filter(|v| *v > 0.0)?;
    Found::yes("sin に掛かる関数が正で減っていくので、上へ出る山の面積が、次の下へ出る谷の面積より大きく、途中までの積分はいつも正です")
}

/// $F(x)=\int_0^x\operatorname{sgn}(t)\,dt$ の下の $\forall x\ F(x)=\lvert x\rvert$: $x>0$ と $x<0$ に分けると、積分の中の符号・絶対値が決まる
pub(super) fn halves(ask: &Ask) -> Option<Found> {
    let (names, body) = unwrapped(ask.formula?);
    let [(x, range)] = names.as_slice() else { return None };
    if range.is_some_and(|r| *r != SetE::Numbers('ℝ')) {
        return None;
    }
    let (l, r) = sides(body)?;
    let gap = crate::views::leibniz::inlined(&sub(l.clone(), r.clone()), 0);
    let split = std::cell::Cell::new(false);
    // x の側の符号を決めた式。積分の中の文字は 0 と x の間なので、同じ符号
    let on = |right: bool| {
        fn go(e: &Expr, names: &[String], right: bool, split: &std::cell::Cell<bool>) -> Expr {
            let own = |a: &Expr| matches!(a, Expr::Var(v) if names.contains(v));
            e.rewrite(&|e| match e {
                Expr::Binder { op, var, args, body } if op == "int" && args.len() == 2 && integer(&args[0]) == Some(0) && own(&args[1]) => {
                    let mut names = names.to_vec();
                    names.push(var.clone());
                    Some(Expr::Binder { op: op.clone(), var: var.clone(), args: args.clone(), body: Box::new(go(body, &names, right, split)) })
                }
                Expr::Call(Func::Sign, v) if own(v.first()?) => {
                    split.set(true);
                    Some(Expr::Num(if right { 1.0 } else { -1.0 }))
                }
                Expr::Call(Func::Abs, v) if own(v.first()?) => {
                    split.set(true);
                    Some(if right { v[0].clone() } else { crate::diff::neg(v[0].clone()) })
                }
                _ => None,
            })
        }
        go(&gap, &[x.to_string()], right, &split)
    };
    let parts = [on(true), on(false)];
    if !split.get() || parts.iter().any(|e| any(e, &|e| matches!(e, Expr::Call(Func::Sign | Func::Abs, _)))) {
        return None;
    }
    let start = gap.substitute(&|v: &str| (v == *x).then_some(Expr::Num(0.0)));
    let whole = parts.iter().all(|e| zero(e, ask) == Zero::Always(false)) && super::value_at(&start, &[], ask.params) == Some(0.0);
    whole.then(|| Found { truth: true, why: format!("{x} > 0・{x} = 0・{x} < 0 に分けると、積分の中の符号と絶対値が決まり、どれでも両辺が同じ式になります") })
}
