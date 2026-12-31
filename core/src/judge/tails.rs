//! 「十分先の番号で」の文 $\exists N\ \forall n\ge N\ P(n)$ に $(-1)^n$ のあるもの（収束・コーシー列の定義で書いた、振動する数列）。
//!
//! 番号を偶数と奇数に分けた $\exists N\ \forall n\ge N\ \bigl(P(2n)\land P(2n+1)\bigr)$ と同じなので、$(-1)^n$ を $\pm1$ に替えた文を調べる。
//! 番号が 2 つ（$\forall m,n\ge N$）なら 4 通り

use super::{decide as judged, Answer};
use crate::eval::Params;
use crate::exact::term::{self, Term};
use crate::functions::Func;
use crate::parser::{BinOp, Expr, Formula, Rel, SetE};

/// 偶奇に分ける番号の数の上限
const LETTERS: usize = 2;

/// 真偽と、例・反例の値
pub(super) fn decide(f: &Formula, params: &Params) -> Option<Answer> {
    let opened = f.rewrite_exprs(&sequence);
    // コーシー列でない $\exists\varepsilon>0\,\forall N\,\exists m,n\ge N\ \lvert a_m-a_n\rvert\ge\varepsilon$ は、否定で調べる
    let refuted = matches!(opened, Formula::Quant { exists: true, .. });
    let claim = if refuted { denied(&opened) } else { Some(opened.clone()) };
    if let Some(truth) = claim.and_then(|c| cauchy(&c, params)).map(|t| t != refuted) {
        return Some(Answer::Known(truth, Vec::new()));
    }
    // 収束しない $\neg\exists L\,\forall\varepsilon\,\exists N\,\forall n\ge N\dots$（$\forall L\,\exists\varepsilon\,\forall N\,\exists n\ge N\dots$）は、「∃L」の文にして調べ、逆にする
    if let Some(d) = denied(&opened).filter(converges) {
        return match judged(&d, params)?.0 {
            Answer::Known(t, _) => Some(Answer::Known(!t, Vec::new())),
            Answer::Open { .. } => None,
        };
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
/// 一般項の極限が有限の値なら真、±∞ なら偽。周期のある因子が付くときは、余りで分けた部分列の極限が同じかどうか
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
    let (Expr::Call(Func::Abs, v), Expr::Var(e)) = (gap, edge) else { return None };
    let [Expr::Bin(BinOp::Sub, a, b)] = v.as_slice() else { return None };
    let swapped = a.substitute(&|v| if v == m { Some(Expr::Var(n.clone())) } else { None });
    if e != eps || a.uses_var(n) || b.uses_var(m) || !a.uses_var(m) || swapped != **b {
        return None;
    }
    if let Some(whole) = eventual(a, m, params) {
        return Some(whole.is_some());
    }
    // 部分和の数列は、級数の収束・発散で
    if let Some(found) = super::limit_forms::series(a, m, params) {
        return Some(matches!(found, crate::exact::limit::Lim::Value(_)));
    }
    // 周期のある因子（$(-1)^n$・$\cos\pi n$・$\sin\frac{n\pi}2$）は、番号を余りで分けて、部分列の極限どうしを比べる
    let period = period(a, m).filter(|p| *p > 1)?;
    let mut first: Option<Term> = None;
    for r in 0..period {
        let Some(v) = eventual(&on_class(a, m, period, r), m, params)? else { return Some(false) };
        let Some(first) = &first else {
            first = Some(v);
            continue;
        };
        let gap = term::sub(v, first.clone());
        if !gap.is_zero() {
            return crate::complex_rows::number(&gap).filter(|g| g.norm() > 1e-9).map(|_| false);
        }
    }
    Some(true)
}

/// 量化が $\exists\,\forall\,\exists\,\forall$ の順に並ぶ文か（「ある値に収束する」の形）
fn converges(f: &Formula) -> bool {
    let mut inner = f;
    for want in [true, false, true, false] {
        match inner {
            Formula::Quant { exists, body, .. } if *exists == want => inner = body,
            _ => return false,
        }
    }
    true
}

/// 量化を並べた文の否定。中身は、不等式 1 つか、番号の条件と不等式の「かつ」
fn denied(f: &Formula) -> Option<Formula> {
    Some(match f {
        Formula::Quant { exists, var, range, body } => Formula::Quant { exists: !exists, var: var.clone(), range: range.clone(), body: Box::new(denied(body)?) },
        Formula::Not(a) => (**a).clone(),
        Formula::And(parts) => {
            let (claim, given) = parts.split_last()?;
            Formula::Implies(Box::new(Formula::And(given.to_vec())), Box::new(denied(claim)?))
        }
        Formula::Chain(c) => {
            let [rel] = c.rels.as_slice() else { return None };
            let rel = match rel {
                Rel::Lt => Rel::Ge,
                Rel::Le => Rel::Gt,
                Rel::Gt => Rel::Le,
                Rel::Ge => Rel::Lt,
                _ => return None,
            };
            let mut c = c.clone();
            c.rels = vec![rel];
            Formula::Chain(c)
        }
        _ => return None,
    })
}

/// 番号 `n` を大きくしたときの極限。±∞ なら `Some(None)`、分からなければ `None`
fn eventual(e: &Expr, n: &str, params: &Params) -> Option<Option<Term>> {
    use crate::exact::limit::{limit, Lim, Point};
    let term = crate::exact::term_in(e, params, &[n.to_string()])?;
    match crate::exact::with_work_limit(crate::exact::DEFAULT_WORK / 5, || limit(&term, n, &Point::PlusInf, 0)).0 {
        Ok(Lim::Value(v)) if crate::complex_rows::number(&v).is_some_and(|v| v.im == 0.0 && v.re.is_finite()) => Some(Some(v)),
        Ok(Lim::PlusInf | Lim::MinusInf) => Some(None),
        _ => None,
    }
}

/// $\pi\cdot\frac{an+b}{q}$ の (a, b, q)（どれも整数、q > 0）
fn turns(e: &Expr, n: &str) -> Option<(i64, i64, i64)> {
    use crate::parser::Constant;
    /// π の次数と、1 次式の (a, b, q)
    fn go(e: &Expr, n: &str) -> Option<(u8, (i64, i64, i64))> {
        let small = |v: (i64, i64, i64)| (v.0.abs().max(v.1.abs()).max(v.2) < 1_000_000).then_some(v);
        Some(match e {
            Expr::Const(Constant::Pi) => (1, (0, 1, 1)),
            Expr::Var(v) if v == n => (0, (1, 0, 1)),
            Expr::Num(v) if v.fract() == 0.0 && v.abs() < 1e6 => (0, (0, *v as i64, 1)),
            Expr::Neg(a) => go(a, n).map(|(d, (a, b, q))| (d, (-a, -b, q)))?,
            Expr::Bin(op, a, b) => {
                let ((d, (a, b, q)), (h, (c, e, r))) = (go(a, n)?, go(b, n)?);
                match op {
                    BinOp::Add | BinOp::Sub if d == h => {
                        let s = if *op == BinOp::Add { 1 } else { -1 };
                        (d, small((a * r + s * c * q, b * r + s * e * q, q * r))?)
                    }
                    BinOp::Mul if a == 0 || c == 0 => (d + h, small((a * e + b * c, b * e, q * r))?),
                    BinOp::Div if c == 0 && e != 0 && h == 0 => (d, small((a * r * e.signum(), b * r * e.signum(), q * e.abs()))?),
                    _ => return None,
                }
            }
            _ => return None,
        })
    }
    go(e, n).filter(|(d, (a, ..))| *d == 1 && *a != 0).map(|t| t.1)
}

/// 番号を 2 つおき・4 つおきなどに分けると定数になる因子の、共通の周期
fn period(e: &Expr, n: &str) -> Option<i64> {
    let gcd = |mut a: i64, mut b: i64| {
        while b != 0 {
            (a, b) = (b, a % b);
        }
        a.abs()
    };
    let found = std::cell::Cell::new(1i64);
    let _ = e.rewrite(&|e| {
        let p = match e {
            Expr::Call(Func::Sin | Func::Cos, v) => v.first().and_then(|v| turns(v, n)).map(|(a, _, q)| 2 * q / gcd(2 * q, a)),
            e => sign_power(e, n).map(|(a, _)| if a % 2 == 0 { 1 } else { 2 }),
        };
        if let Some(p) = p {
            found.set(found.get() / gcd(found.get(), p) * p);
        }
        None
    });
    Some(found.get())
}

/// 番号 `n` に、余りが r の番号 $pn+r$ を入れた式。周期のある因子は値に
fn on_class(e: &Expr, n: &str, p: i64, r: i64) -> Expr {
    let bin = |op, a, b| Expr::Bin(op, Box::new(a), Box::new(b));
    let int = |k: i64| if k < 0 { Expr::Neg(Box::new(Expr::Num(-k as f64))) } else { Expr::Num(k as f64) };
    let next = bin(BinOp::Add, bin(BinOp::Mul, int(p), Expr::Var(n.into())), int(r));
    e.rewrite(&|e| match e {
        Expr::Var(v) if v == n => Some(next.clone()),
        Expr::Call(f @ (Func::Sin | Func::Cos), v) => {
            let (a, b, q) = turns(v.first()?, n)?;
            let angle = bin(BinOp::Div, bin(BinOp::Mul, int((a * r + b).rem_euclid(2 * q)), Expr::Const(crate::parser::Constant::Pi)), int(q));
            Some(Expr::Call(*f, vec![angle]))
        }
        e => sign_power(e, n).map(|(a, b)| int(if (a * r + b).rem_euclid(2) == 0 { 1 } else { -1 })),
    })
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
