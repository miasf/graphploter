//! 多項式で展開した行の、見せ方と収束する範囲。
//!
//! 計算（係数）は、今ある `@taylor`（[`crate::expand`]）。ここは、その行の
//!
//! - [`view`]: 元の式・選んだ 1 項・足した所まで・元との差、の切り替え（⚙ の 1 つの欄）と、中心のつまみ
//! - [`reach`]: 無限に足したときに収束する範囲（いちばん近い特異点まで）。有限個の項の多項式とは別のこと
//! - [`powers`]: 別の関数の差の冪 $\sum c_k(\varphi(x)-\varphi(a))^k$ での展開

pub(crate) mod powers;
pub(crate) mod reach;
pub(crate) mod view;

/// 説明の多項式の頭 `T₃(x, y) = …` を、選んだ項だけのときの言葉に
pub(crate) fn part_text(text: String, n: usize, least: usize, only: &Option<Vec<usize>>) -> String {
    let what = match only {
        Some(a) => format!("({}) 次の混合項だけ", a.iter().map(usize::to_string).collect::<Vec<_>>().join(", ")),
        None if least == 0 => return text,
        None if least == n => format!("{n} 次の項だけ"),
        None => format!("{least} 次から {n} 次の項だけ"),
    };
    match text.split_once(" = ") {
        Some((_, t)) => format!("{what} = {t}"),
        None => text,
    }
}

/// `@taylor(f, x, a, n)`・`@taylor(f, (x, y), (a, b), n)` の厳密な多項式（係数は $\frac{\partial^\alpha f(a)}{\alpha!}$）。別の関数の冪は、ここでは計算しない
pub(crate) fn exact(c: &mut crate::exact::convert::Converter, args: &[crate::parser::Expr]) -> Result<crate::exact::term::Term, crate::exact::Stop> {
    use crate::exact::{diff, term, term::Term, Stop};
    use crate::parser::Expr;
    let no = || Stop::NotFound("テイラー多項式の係数を、式のまま計算できません".into());
    let (f, vars, center, order, least) = match args {
        [f, vars, center, order] => (f, vars, center, order, None),
        [f, vars, center, order, least] => (f, vars, center, order, Some(least)),
        _ => return Err(no()),
    };
    let names: Vec<String> = match vars {
        Expr::Var(v) => vec![v.clone()],
        Expr::Tuple(v) => v.iter().map(|v| if let Expr::Var(v) = v { Some(v.clone()) } else { None }).collect::<Option<_>>().ok_or_else(no)?,
        _ => return Err(no()),
    };
    let n = names.len();
    let at = match c.term(center)? {
        Term::Tuple(v) if v.len() == n => v,
        t if n == 1 => vec![t],
        _ => return Err(no()),
    };
    let small = |v: crate::exact::num::Int| u32::try_from(&v).ok().filter(|v| *v <= 20).ok_or_else(no);
    let only = match order {
        Expr::Tuple(v) if v.len() == n => Some(v.iter().map(|e| small(c.integer(e, "混合項の次数")?)).collect::<Result<Vec<u32>, Stop>>()?),
        _ => None,
    };
    let top = match &only {
        Some(a) => a.iter().sum(),
        None => small(c.integer(order, "展開の次数")?)?,
    };
    let least = match least {
        Some(l) => small(c.integer(l, "展開の、いちばん低い次数")?)?,
        None => 0,
    };
    // 展開する文字は、外の文字と別のものに
    let own: Vec<String> = (0..n).map(|i| format!("#x{i}")).collect();
    let body = match f {
        Expr::Var(g) if crate::expand::function_arity(g) == Some(n) => Expr::Apply { name: g.clone(), primes: 0, args: own.iter().map(|v| Expr::Var(v.clone())).collect() },
        f => f.substitute(&|v| names.iter().position(|m| m == v).map(|i| Expr::Var(own[i].clone()))),
    };
    let t = c.with_letters(&own, &[], &body)?;
    // 折れ目・段のある関数（|x| の 0）は、式の微分の値が本当の微分と違うことがあるので、数の道に任せる
    let place: Vec<f64> = at.iter().map(|a| crate::exact::ode::real_value(a).unwrap_or(0.0)).collect();
    reach::walls(&t, &own, &place, &mut Vec::new()).map_err(|_| no())?;
    let steps: Vec<Term> = names.iter().zip(&at).map(|(v, a)| Ok(term::sub(c.term(&Expr::Var(v.clone()))?, a.clone()))).collect::<Result<_, Stop>>()?;
    let mut sum = Vec::new();
    let mut layer = vec![(vec![0u32; n], t)];
    for k in 0..=top {
        for (alpha, d) in &layer {
            if k < least || only.as_ref().is_some_and(|o| o != alpha) {
                continue;
            }
            let value = own.iter().zip(&at).try_fold(d.clone(), |t, (v, a)| diff::subst_checked(&t, v, a)).map_err(|_| no())?;
            if value.has_division_by_zero() {
                return Err(no());
            }
            let count: u64 = alpha.iter().map(|a| (1..=u64::from(*a)).product::<u64>()).product();
            let mut parts = vec![Term::rat(1, count), value];
            parts.extend(steps.iter().zip(alpha).filter(|(_, a)| **a > 0).map(|(s, a)| term::pow(s.clone(), Term::int(i64::from(*a)))));
            sum.push(term::mul(parts));
        }
        if k == top {
            break;
        }
        let mut next = Vec::new();
        for (alpha, d) in &layer {
            // 最後に 0 でない成分から後だけを増やす（同じ指数を 2 回作らない）
            for j in alpha.iter().rposition(|a| *a > 0).unwrap_or(0)..n {
                let mut a = alpha.clone();
                a[j] += 1;
                let d = diff::diff(d, &own[j])?;
                if d.size() > 20_000 || crate::exact::exhausted() {
                    return Err(no());
                }
                next.push((a, d));
            }
        }
        layer = next;
    }
    Ok(term::add(sum))
}
