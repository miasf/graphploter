//! 一様分布・指数分布・正規分布・コーシー分布の乱数 1 つの、2 次までの条件の確率の厳密な式。
//!
//! $P(X^2-2X\le0)$（$X\sim U(-1,3)$）は、条件の成り立つ区間 $[0,2]$ の長さを 4 で割った $\frac12$。
//! 区間の端は係数の式のまま（$\frac13$・$\sqrt2$ も厳密）。順番と、値の範囲に入るかは数で比べ、近すぎて決められなければ作らない

use super::*;

/// 区間の端: 値と式（無限なら式は無い）
type End = (f64, Option<Expr>);
type Span = (End, End);

const LINE: Span = ((-INF, None), (INF, None));

/// a と b の小さいほう（`less`）・大きいほう。差が丸めの範囲なら、同じ値の書き方違いとして片方
fn pick(a: &End, b: &End, less: bool) -> End {
    if (a.0 < b.0) == less { a.clone() } else { b.clone() }
}

fn meet(a: &[Span], b: &[Span]) -> Vec<Span> {
    let pairs = a.iter().flat_map(|x| b.iter().map(move |y| (pick(&x.0, &y.0, false), pick(&x.1, &y.1, true))));
    pairs.filter(|(l, h)| h.0 - l.0 > 1e-9 * l.0.abs().min(h.0.abs()).max(1.0)).collect()
}

/// 余裕 `margin`（変数 [`V`]）が 0 以上の区間
fn spans(margin: &Expr, params: &Params, depth: usize) -> Option<Vec<Span>> {
    if let Some(inner) = first_abs(margin).filter(|_| depth < 3) {
        let side = |sign: f64| {
            let signed = if sign > 0.0 { inner.clone() } else { Expr::Neg(Box::new(inner.clone())) };
            let own = put_abs(margin, &inner, &signed);
            Some(meet(&spans(&signed, params, depth + 1)?, &spans(&own, params, depth + 1)?))
        };
        let mut out = side(1.0)?;
        out.extend(side(-1.0)?);
        return Some(out);
    }
    let degree = crate::solve::form::degree(margin, &[V], &[V], params)?;
    let at = |v: f64| margin.substitute(&|n: &str| (n == V).then(|| num(v)));
    let value = |e: &Expr| constant(e, params).filter(|v| v.is_finite());
    let c = at(0.0);
    let (c0, up, down) = (value(&c)?, value(&at(1.0))?, value(&at(-1.0))?);
    let size = c0.abs().max(up.abs()).max(down.abs());
    match degree {
        0 => Some(if c0 >= 0.0 { vec![LINE] } else { vec![] }),
        1 => {
            let slope = sub(at(1.0), c.clone());
            let d = up - c0;
            (d.abs() > 1e-9 * size).then_some(())?;
            let end = (-c0 / d, Some(div(Expr::Neg(Box::new(c)), slope)));
            Some(vec![if d > 0.0 { (end, LINE.1) } else { (LINE.0, end) }])
        }
        2 => {
            // a = (p(1) + p(−1))/2 − p(0)、b = (p(1) − p(−1))/2
            let (a, b) = (sub(div(add(at(1.0), at(-1.0)), num(2.0)), c.clone()), div(sub(at(1.0), at(-1.0)), num(2.0)));
            let (av, bv) = (value(&a)?, value(&b)?);
            (av.abs() > 1e-9 * size).then_some(())?;
            let gap = bv * bv - 4.0 * av * c0;
            let near = 1e-9 * (bv * bv).max((av * c0).abs());
            if gap <= near {
                // 接する点の確率は 0
                return (gap < -near || gap == 0.0).then(|| if av > 0.0 { vec![LINE] } else { vec![] });
            }
            let root = call(Func::Sqrt, vec![sub(bin(BinOp::Pow, b.clone(), num(2.0)), mul(num(4.0), mul(a.clone(), c)))]);
            let end = |sign: f64| -> End {
                let top = if sign > 0.0 { sub(root.clone(), b.clone()) } else { sub(Expr::Neg(Box::new(b.clone())), root.clone()) };
                ((-bv + sign * gap.sqrt()) / (2.0 * av), Some(div(top, mul(num(2.0), a.clone()))))
            };
            let (low, high) = if av > 0.0 { (end(-1.0), end(1.0)) } else { (end(1.0), end(-1.0)) };
            Some(if av > 0.0 { vec![(LINE.0, low), (high, LINE.1)] } else { vec![(low, high)] })
        }
        _ => None,
    }
}

/// 変数の入った、初めの絶対値の中身
fn first_abs(e: &Expr) -> Option<Expr> {
    match e {
        Expr::Call(Func::Abs, a) => Some(a[0].clone()),
        Expr::Bin(_, a, b) => first_abs(a).or_else(|| first_abs(b)),
        Expr::Neg(a) => first_abs(a),
        _ => None,
    }
}

fn put_abs(e: &Expr, inner: &Expr, to: &Expr) -> Expr {
    match e {
        Expr::Call(Func::Abs, a) if a[0] == *inner => to.clone(),
        Expr::Bin(op, a, b) => bin(*op, put_abs(a, inner, to), put_abs(b, inner, to)),
        Expr::Neg(a) => Expr::Neg(Box::new(put_abs(a, inner, to))),
        _ => e.clone(),
    }
}

/// 確率の式
pub(super) fn chance(event: &Expr, params: &Params) -> Option<Expr> {
    let names = nodes(event)?;
    // 独立な正規分布の和は、正規分布の乱数 1 つに
    let own = if names.len() > 1 { Some(sums::merged(&events_of(event)?, params)?) } else { None };
    let names = match &own {
        Some(m) => vec![nodes(&m.first()?.0)?.into_iter().next()?],
        None => names,
    };
    let [node] = names.as_slice() else { return None };
    let law = if own.is_some() { law_of_node(node)?.0 } else { named_law(node)? };
    let whole: Span = match law {
        Dist::Uniform { a, b } if a < b => ((a, Some(fraction(a)?)), (b, Some(fraction(b)?))),
        Dist::Exp { .. } => ((0.0, Some(num(0.0))), LINE.1),
        Dist::Normal { mean, var } if var > 0.0 => {
            fraction(mean).and(fraction(var))?;
            LINE
        }
        Dist::Cauchy { at, width } if width > 0.0 => {
            fraction(at).and(fraction(width))?;
            LINE
        }
        _ => return None,
    };
    let mut kept = vec![whole];
    let margins = match own {
        Some(m) => m,
        None => events_of(event)?,
    };
    for (margin, _) in margins {
        let own = in_letter(&margin, node);
        if random(&own) || !crate::judge::literal::faithful(&own) {
            return None;
        }
        kept = meet(&kept, &spans(&own, params, 0)?);
    }
    let parts: Vec<Expr> = kept
        .into_iter()
        .map(|((l, low), (h, high))| match law {
            // Φ の差 (erf(h') − erf(l'))/2、x' = (x − μ)/√(2σ²)
            Dist::Normal { mean, var } => {
                let edge = |v: f64, e: Option<Expr>| Some(odd(Func::Erf, v - mean, sub(e?, fraction(mean)?), call(Func::Sqrt, vec![fraction(2.0 * var)?])));
                let (top, bottom) = (if h.is_infinite() { num(1.0) } else { edge(h, high)? }, if l.is_infinite() { num(-1.0) } else { edge(l, low)? });
                Some(div(sub(top, bottom), num(2.0)))
            }
            // (arctan h' − arctan l')/π
            Dist::Cauchy { at, width } => {
                let half = div(num(1.0), num(2.0));
                let edge = |v: f64, e: Option<Expr>| Some(div(odd(Func::Atan, v - at, sub(e?, fraction(at)?), fraction(width)?), Expr::Const(Constant::Pi)));
                let (top, bottom) = (if h.is_infinite() { half.clone() } else { edge(h, high)? }, if l.is_infinite() { Expr::Neg(Box::new(half)) } else { edge(l, low)? });
                Some(sub(top, bottom))
            }
            Dist::Uniform { a, b } => Some(div(sub(high?, low?), fraction(b - a)?)),
            Dist::Exp { rate } => {
                let tail = |e: Option<Expr>| -> Option<Expr> { Some(e.map_or(num(0.0), |e| bin(BinOp::Pow, Expr::Const(Constant::E), Expr::Neg(Box::new(mul(fraction(rate).unwrap_or(num(rate)), e)))))) };
                fraction(rate)?;
                Some(sub(tail(low)?, tail(high)?))
            }
            _ => None,
        })
        .collect::<Option<_>>()?;
    let sum = parts.into_iter().reduce(add).unwrap_or(num(0.0));
    // 端の選び方の間違いを、式の値の範囲でも守る
    constant(&sum, params).filter(|p| (-1e-9..=1.0 + 1e-9).contains(p))?;
    Some(sum)
}

/// 奇関数の値 $f(e/s)$。中身が負なら $-f(-e/s)$（左右の端が打ち消し合うように）、0 なら 0
fn odd(f: Func, v: f64, e: Expr, scale: Expr) -> Expr {
    if v == 0.0 {
        num(0.0)
    } else if v > 0.0 {
        call(f, vec![div(e, scale)])
    } else {
        Expr::Neg(Box::new(call(f, vec![div(sub(num(0.0), e), scale)])))
    }
}

/// 乱数の節 `node` を変数 [`V`] に替えた式
fn in_letter(e: &Expr, node: &Expr) -> Expr {
    if e == node {
        return Expr::Var(V.into());
    }
    match e {
        Expr::Bin(op, a, b) => bin(*op, in_letter(a, node), in_letter(b, node)),
        Expr::Neg(a) => Expr::Neg(Box::new(in_letter(a, node))),
        Expr::Call(f, a) => Expr::Call(*f, a.iter().map(|x| in_letter(x, node)).collect()),
        _ => e.clone(),
    }
}
