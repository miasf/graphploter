//! 割り算の等式 $n=qd+r,\ 0\le r<d$ の下の、余りと商の主張: $n\bmod d=r$・$\left\lfloor\frac nd\right\rfloor=q$・$n\bmod d+d\left\lfloor\frac nd\right\rfloor=n$。
//!
//! 条件の下では、余りはちょうど $r$、商はちょうど $q$（割り算の原理）なので、主張の中の $n\bmod d$・$\lfloor n/d\rfloor$ を $r$・$q$ に替え、
//! 残りが $q,d,r$ の同じ式なら真、整数の小さい値で違えば偽と反例。文字は全部、整数と読む。
//! 範囲は $0\le r<d$ の 1 行か、$0\le r$ と $r<d$ の 2 行。ほかに、文字についての条件の行があれば、真のときだけ答える（反例がその条件を満たすとは限らない）

use super::{Read, Sheet};
use crate::derivatives::{answer, Answer};
use crate::eval::Params;
use crate::functions::Func;
use crate::parser::{BinOp, Expr, Rel};

/// 上の行から分かった割り算
struct Division {
    n: String,
    d: String,
    q: String,
    r: String,
    rows: usize,
    /// ほかの条件の行があるか
    more: bool,
}

fn var(e: &Expr) -> Option<&str> {
    if let Expr::Var(v) = e { Some(v) } else { None }
}

/// 1 つの鎖の行（$a,b>0$ のような並びは読まない）
fn chain(line: &str) -> Option<(Vec<Expr>, Vec<Rel>)> {
    crate::views::set_of_sets::split(line, |c| c == ',').get(1).is_none().then_some(())?;
    if line.contains(['@', '⦃', '⟦', '∈', '⇒', '⇔', '∧', '∨', '¬', '≠', '∣', ';', '…']) {
        return None;
    }
    let chains = crate::parser::parse_system_with(line, &[]).ok()?;
    let [c] = chains.as_slice() else { return None };
    (!c.rels.is_empty()).then(|| (c.exprs.clone(), c.rels.clone()))
}

/// $n=qd+r$・$n=r+dq$・$n-r=qd$ の、$n$ と余りと、積の 2 つの文字
fn equation(line: &str) -> Option<(String, String, [String; 2])> {
    let (e, rels) = chain(line)?;
    let ([l, right], [Rel::Eq]) = (e.as_slice(), rels.as_slice()) else { return None };
    let product = |e: &Expr| if let Expr::Bin(BinOp::Mul, a, b) = e { Some([var(a)?.to_string(), var(b)?.to_string()]) } else { None };
    if let (Some(n), Expr::Bin(BinOp::Add, a, b)) = (var(l), right) {
        return product(a).zip(var(b)).or_else(|| product(b).zip(var(a))).map(|(p, r)| (n.into(), r.into(), p));
    }
    let Expr::Bin(BinOp::Sub, n, r) = l else { return None };
    Some((var(n)?.into(), var(r)?.into(), product(right)?))
}

/// 余りの範囲の行: $0\le r$ と $r<d$ のどちらが分かるか。$d$ の名前も
fn range(line: &str, r: &str) -> Option<(bool, Option<String>)> {
    let (mut e, mut rels) = chain(line)?;
    if rels.iter().all(|x| matches!(x, Rel::Gt | Rel::Ge)) {
        e.reverse();
        rels.reverse();
        rels = rels.iter().map(|x| if *x == Rel::Gt { Rel::Lt } else { Rel::Le }).collect();
    }
    let zero = |e: &Expr| matches!(e, Expr::Num(v) if *v == 0.0);
    match (e.as_slice(), rels.as_slice()) {
        ([z, m, d], [Rel::Le, Rel::Lt]) if zero(z) && var(m) == Some(r) => Some((true, Some(var(d)?.into()))),
        ([z, m], [Rel::Le]) if zero(z) && var(m) == Some(r) => Some((true, None)),
        ([m, d], [Rel::Lt]) if var(m) == Some(r) => Some((false, Some(var(d)?.into()))),
        _ => None,
    }
}

fn division(t: &str, sheet: &Sheet) -> Option<Division> {
    let end = sheet.lines.iter().position(|l| l.trim() == t).unwrap_or(sheet.lines.len());
    let above: Vec<&str> = sheet.lines[..end].iter().map(|l| l.trim()).filter(|l| !l.is_empty()).collect();
    above.iter().find_map(|l| {
        let (n, r, [a, b]) = equation(l)?;
        let names = [&n, &r, &a, &b];
        if (1..4).any(|k| names[..k].contains(&names[k])) || names.iter().any(|x| sheet.params.contains_key(*x)) {
            return None;
        }
        let (mut low, mut d, mut rows, mut more) = (false, None, 1, false);
        for other in above.iter().filter(|o| *o != l) {
            if !crate::generic::Scan::new(other)?.names().iter().any(|x| names.contains(&x)) {
                continue;
            }
            // n∈ℤ の宣言は、いつもの読みと同じ
            if other.split_once('∈').is_some_and(|(_, set)| set.trim() == "ℤ") {
                continue;
            }
            let Some((l, h)) = range(other, &r) else {
                more = true;
                continue;
            };
            low |= l;
            d = d.or(h);
            rows += 1;
        }
        let d = d.filter(|d| low && (*d == a || *d == b))?;
        let q = if d == a { b } else { a };
        Some(Division { n, d, q, r, rows, more })
    })
}

pub(crate) fn read(line: &str, sheet: &Sheet, notes: &mut Vec<String>) -> Read {
    Ok(told(line.trim(), sheet, notes))
}

fn told(t: &str, sheet: &Sheet, notes: &mut Vec<String>) -> Option<String> {
    if !t.contains("mod(") && !t.contains("%%") && !t.contains("floor(") {
        return None;
    }
    let (exprs, rels) = chain(t)?;
    let ([l, r], [Rel::Eq]) = (exprs.as_slice(), rels.as_slice()) else { return None };
    let x = division(t, sheet)?;
    let used = std::cell::Cell::new(false);
    let to = |e: &Expr| -> Option<Expr> {
        let is = |e: &Expr, n: &str| var(e) == Some(n);
        let name = match e {
            Expr::Call(Func::Mod, a) if matches!(a.as_slice(), [a, b] if is(a, &x.n) && is(b, &x.d)) => &x.r,
            Expr::Call(Func::Floor, a) if matches!(a.as_slice(), [Expr::Bin(BinOp::Div, a, b)] if is(a, &x.n) && is(b, &x.d)) => &x.q,
            Expr::Var(n) if *n == x.n => {
                let v = |n: &str| Box::new(Expr::Var(n.into()));
                return Some(Expr::Bin(BinOp::Add, Box::new(Expr::Bin(BinOp::Mul, v(&x.q), v(&x.d))), v(&x.r)));
            }
            _ => return None,
        };
        used.set(true);
        Some(Expr::Var(name.clone()))
    };
    let (l, r) = (l.rewrite(&to), r.rewrite(&to));
    // 残りは、q・d・r の四則の式だけ
    fn polynomial(e: &Expr, of: &[&str]) -> bool {
        match e {
            Expr::Num(_) => true,
            Expr::Var(n) => of.contains(&n.as_str()),
            Expr::Neg(a) => polynomial(a, of),
            Expr::Bin(BinOp::Add | BinOp::Sub | BinOp::Mul, a, b) => polynomial(a, of) && polynomial(b, of),
            _ => false,
        }
    }
    let of = [x.q.as_str(), x.d.as_str(), x.r.as_str()];
    if !used.get() || !polynomial(&l, &of) || !polynomial(&r, &of) {
        return None;
    }
    let shown = |n: &str| crate::expand::screen_name(n);
    let free: Vec<String> = of.iter().map(|n| n.to_string()).collect();
    let kind = if l == r || crate::discrete::letters::proved(&l, &r, &free, &free, &Params::new()) {
        format!("成り立つ（真）。{} を {} で割った余りは {}、商は {} です（余りが 0 以上で割る数より小さい割り方は 1 通り）", shown(&x.n), shown(&x.d), shown(&x.r), shown(&x.q))
    } else if x.more {
        return None;
    } else {
        let points = (1..7_i32).flat_map(|d| (-2..4_i32).flat_map(move |q| (0..d).map(move |r| (q, d, r))));
        let at = points.into_iter().find(|(q, d, r0)| {
            let p: Params = [(&x.q, q), (&x.d, d), (&x.r, r0)].into_iter().map(|(n, v)| (n.clone(), num_complex::Complex64::new(f64::from(*v), 0.0))).collect();
            let value = |e: &Expr| crate::discrete::letters::number(e, &p).map(|v| v.0);
            matches!((value(&l), value(&r)), (Some(a), Some(b)) if (a - b).abs() > 0.5)
        })?;
        let (q, d, r) = at;
        format!("成り立たない（偽）。反例: {} = {}、{} = {q}、{} = {d}、{} = {r}", shown(&x.n), q * d + r, shown(&x.q), shown(&x.d), shown(&x.r))
    };
    notes.push(format!("上の {} 行を条件にしました。文字は全部、整数と読みました", x.rows));
    Some(answer(Answer { kind, latex: String::new() }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_equation_of_division() {
        let of = |t: &str| equation(t).map(|(n, r, p)| format!("{n} {r} {}{}", p[0], p[1]));
        for (t, want) in [("n=qd+r", Some("n r qd")), ("a=r+bq", Some("a r bq")), ("n-r=qd", Some("n r qd")), ("n=q+r", None), ("n=2d+r", None)] {
            assert_eq!(of(t).as_deref(), want, "{t}");
        }
        for (t, want) in [("0<=r<d", Some((true, Some("d")))), ("d>r>=0", Some((true, Some("d")))), ("0<=r", Some((true, None))), ("r<d", Some((false, Some("d")))), ("0<r<=d", None), ("0<=r<=d", None)] {
            assert_eq!(range(t, "r"), want.map(|(l, d)| (l, d.map(String::from))), "{t}");
        }
    }
}
