//! 「十分先の番号で」の文 $\exists N\ \forall n\ge N\ P(n)$ に $(-1)^n$ のあるもの（収束・コーシー列の定義で書いた、振動する数列）。
//!
//! 番号を偶数と奇数に分けた $\exists N\ \forall n\ge N\ \bigl(P(2n)\land P(2n+1)\bigr)$ と同じなので、$(-1)^n$ を $\pm1$ に替えた文を調べる。
//! 番号が 2 つ（$\forall m,n\ge N$）なら 4 通り

use super::{decide as judged, Answer};
use crate::eval::Params;
use crate::parser::{BinOp, Expr, Formula, Rel, SetE};

/// 偶奇に分ける番号の数の上限
const LETTERS: usize = 2;

/// 真偽と、例・反例の値
pub(super) fn decide(f: &Formula, params: &Params) -> Option<Answer> {
    let opened = f.rewrite_exprs(&sequence);
    if let Some(truth) = cauchy(&opened, params) {
        return Some(Answer::Known(truth, Vec::new()));
    }
    let (split, changed) = by_parity(&opened)?;
    if !changed {
        return None;
    }
    match judged(&split, params)?.0 {
        known @ Answer::Known(..) => Some(known),
        Answer::Open { .. } => None,
    }
}

/// コーシー列の定義 $\forall\varepsilon>0\,\exists N\,\forall m,n\ge N\ \lvert a_m-a_n\rvert<\varepsilon$。実数の数列では、収束することと同じ。
/// 一般項の極限が有限の値なら真、±∞ なら偽。極限が分からなければ None（振動する数列は、ほかの調べ方で）
fn cauchy(f: &Formula, params: &Params) -> Option<bool> {
    let Formula::Quant { exists: false, var: eps, range, body } = f else { return None };
    let Formula::Quant { exists: true, var: start, range: Some(whole), body } = &**body else { return None };
    if !super::limit_forms::positive(range.as_deref(), false) || !matches!(**whole, SetE::Numbers('ℕ' | 'ℤ')) {
        return None;
    }
    let moved = ranged(body, start);
    let mut inner = moved.as_ref().unwrap_or(body);
    let mut letters = Vec::new();
    while let Formula::Quant { exists: false, var, range: Some(r), body } = inner {
        from(r, start).then_some(())?;
        letters.push(var.clone());
        inner = body;
    }
    let ([m, n], Formula::Chain(c)) = (letters.as_slice(), inner) else { return None };
    let (gap, edge) = match (c.exprs.as_slice(), c.rels.as_slice()) {
        ([a, b], [Rel::Lt | Rel::Le]) => (a, b),
        ([b, a], [Rel::Gt | Rel::Ge]) => (a, b),
        _ => return None,
    };
    let (Expr::Call(crate::functions::Func::Abs, v), Expr::Var(e)) = (gap, edge) else { return None };
    let [Expr::Bin(BinOp::Sub, a, b)] = v.as_slice() else { return None };
    let swapped = a.substitute(&|v| if v == m { Some(Expr::Var(n.clone())) } else { None });
    if e != eps || a.uses_var(n) || b.uses_var(m) || !a.uses_var(m) || swapped != **b {
        return None;
    }
    let term = crate::exact::term_in(a, params, std::slice::from_ref(m))?;
    use crate::exact::limit::{limit, Lim, Point};
    match crate::exact::with_work_limit(crate::exact::DEFAULT_WORK / 5, || limit(&term, m, &Point::PlusInf, 0)).0 {
        Ok(Lim::Value(v)) if crate::complex_rows::number(&v).is_some_and(|v| v.im == 0.0 && v.re.is_finite()) => Some(true),
        Ok(Lim::PlusInf | Lim::MinusInf) => Some(false),
        _ => None,
    }
}

/// 一般項を決めた数列の項 $a_n$ を、その式に
fn sequence(e: &Expr) -> Option<Expr> {
    let Expr::Index { name, index } = e else { return None };
    let defs = crate::expand::current_defs();
    let (letter, term) = defs.seq(name)?.explicit()?;
    let index = index.rewrite(&sequence);
    Some(term.substitute(&|v| (v == letter).then(|| index.clone())))
}

/// ∃N のすぐ中の ∀n ≥ N を、偶数と奇数に分ける。形の合わない所があれば None
fn by_parity(f: &Formula) -> Option<(Formula, bool)> {
    match f {
        Formula::Quant { exists: true, var, range, body } => {
            let whole = matches!(range.as_deref(), Some(SetE::Numbers('ℕ' | 'ℤ')));
            let mut letters = Vec::new();
            // ∀m, n ∈ ℕ (m ≥ N ∧ n ≥ N ⇒ …) は ∀m, n ≥ N (…) と同じ
            let moved = ranged(body, var);
            let body = moved.as_ref().unwrap_or(body);
            let mut inner = body;
            while let Formula::Quant { exists: false, var: n, range: Some(r), body } = inner {
                if !whole || !from(r, var) {
                    break;
                }
                letters.push((n.clone(), r.clone()));
                inner = body;
            }
            let signed: Vec<String> = letters.iter().map(|(n, _)| n.clone()).filter(|n| oscillates(inner, n)).collect();
            if signed.is_empty() {
                let (body, changed) = by_parity(body)?;
                return Some((Formula::Quant { exists: true, var: var.clone(), range: range.clone(), body: Box::new(body) }, changed));
            }
            if signed.len() > LETTERS {
                return None;
            }
            let mut parts = vec![inner.clone()];
            for n in &signed {
                parts = parts.iter().flat_map(|p| [0.0, 1.0].map(|odd| at(p, n, odd))).collect();
            }
            // 番号の残らない文は、その番号の量化を外す（範囲 n ≥ N は空でない）
            let all = letters.iter().rev().fold(Formula::And(parts), |body, (n, r)| {
                let mut used = Vec::new();
                body.collect_vars(&mut used);
                if used.contains(n) { Formula::Quant { exists: false, var: n.clone(), range: Some(r.clone()), body: Box::new(body) } } else { body }
            });
            let mut used = Vec::new();
            all.collect_vars(&mut used);
            Some((if used.contains(var) { Formula::Quant { exists: true, var: var.clone(), range: range.clone(), body: Box::new(all) } } else { all }, true))
        }
        Formula::Quant { exists, var, range, body } => {
            let (body, changed) = by_parity(body)?;
            Some((Formula::Quant { exists: *exists, var: var.clone(), range: range.clone(), body: Box::new(body) }, changed))
        }
        f => Some((f.clone(), false)),
    }
}

/// 条件に書いた n ≥ N を、範囲に移した文。どの番号にも条件があるときだけ
fn ranged(f: &Formula, start: &str) -> Option<Formula> {
    let mut heads = Vec::new();
    let mut inner = f;
    while let Formula::Quant { exists: false, var, range: Some(r), body } = inner {
        if !matches!(**r, SetE::Numbers('ℕ' | 'ℤ')) {
            return None;
        }
        heads.push((var.clone(), (**r).clone()));
        inner = body;
    }
    let Formula::Implies(given, claim) = inner else { return None };
    let mut rest: Vec<Formula> = crate::logic::conjuncts(given).into_iter().cloned().collect();
    let mut out = Vec::new();
    for (n, r) in heads {
        let open = |c: &Formula| -> Option<bool> {
            let Formula::Chain(c) = c else { return None };
            let ([a, b], [rel]) = (c.exprs.as_slice(), c.rels.as_slice()) else { return None };
            let is = |e: &Expr, v: &str| matches!(e, Expr::Var(w) if w == v);
            match rel {
                Rel::Ge | Rel::Gt if is(a, &n) && is(b, start) => Some(*rel == Rel::Gt),
                Rel::Le | Rel::Lt if is(b, &n) && is(a, start) => Some(*rel == Rel::Lt),
                _ => None,
            }
        };
        let k = rest.iter().position(|c| open(c).is_some())?;
        let lo_open = open(&rest.remove(k))?;
        let tail = SetE::Interval { lo: Expr::Var(start.into()), hi: Expr::Num(f64::INFINITY), lo_open, hi_open: true };
        out.push((n, SetE::Inter(Box::new(r), Box::new(tail))));
    }
    if out.is_empty() {
        return None;
    }
    let body = match rest.len() {
        0 => (**claim).clone(),
        1 => Formula::Implies(Box::new(rest.remove(0)), claim.clone()),
        _ => Formula::Implies(Box::new(Formula::And(rest)), claim.clone()),
    };
    Some(out.into_iter().rev().fold(body, |g, (n, r)| Formula::Quant { exists: false, var: n, range: Some(Box::new(r)), body: Box::new(g) }))
}

/// $n\ge N$・$n>N$ の整数の範囲か
pub(super) fn from(r: &SetE, start: &str) -> bool {
    let SetE::Inter(a, b) = r else { return false };
    let whole = |s: &SetE| matches!(s, SetE::Numbers('ℤ' | 'ℕ'));
    let tail = |s: &SetE| matches!(s, SetE::Interval { lo: Expr::Var(v), hi, .. } if v == start && hi.infinity_sign() == Some(1));
    whole(a) && tail(b) || whole(b) && tail(a)
}

/// $(-1)^{an+b}$（$a$・$b$ は整数）か
fn sign_power(e: &Expr, n: &str) -> Option<(i64, i64)> {
    let Expr::Bin(BinOp::Pow, base, power) = e else { return None };
    if !base.is_minus_one() || !power.uses_var(n) {
        return None;
    }
    linear(power, n)
}

/// 整数の係数の 1 次式 $an+b$
fn linear(e: &Expr, n: &str) -> Option<(i64, i64)> {
    Some(match e {
        Expr::Var(v) if v == n => (1, 0),
        Expr::Num(v) if v.fract() == 0.0 && v.abs() < 1e6 => (0, *v as i64),
        Expr::Neg(a) => linear(a, n).map(|(a, b)| (-a, -b))?,
        Expr::Bin(op @ (BinOp::Add | BinOp::Sub | BinOp::Mul), a, b) => {
            let ((a, b), (c, d)) = (linear(a, n)?, linear(b, n)?);
            match op {
                BinOp::Add => (a + c, b + d),
                BinOp::Sub => (a - c, b - d),
                _ if a == 0 || c == 0 => (a * d + b * c, b * d),
                _ => return None,
            }
        }
        _ => return None,
    })
}

fn oscillates(f: &Formula, n: &str) -> bool {
    let found = std::cell::Cell::new(false);
    let _ = f.rewrite_exprs(&|e| {
        found.set(found.get() || sign_power(e, n).is_some_and(|(a, _)| a % 2 != 0));
        None
    });
    found.get()
}

/// `n` に $2n+$`odd` を入れた文
fn at(f: &Formula, n: &str, odd: f64) -> Formula {
    let next = Expr::Bin(BinOp::Add, Box::new(Expr::Bin(BinOp::Mul, Box::new(Expr::Num(2.0)), Box::new(Expr::Var(n.into())))), Box::new(Expr::Num(odd)));
    f.rewrite_exprs(&|e| match e {
        Expr::Var(v) if v == n => Some(next.clone()),
        e => sign_power(e, n).map(|(a, b)| if (a * odd as i64 + b) % 2 == 0 { Expr::Num(1.0) } else { Expr::Neg(Box::new(Expr::Num(1.0))) }),
    })
}
