//! 行列のべき級数と、$e^A$ を決める極限を、行列の関数の式に直す。
//!
//! $\sum_{k=a}^\infty c_k\,L\,P^{pk+q}\,R$（L・R は k の無い行列・ベクトル、$c_k$ は $r^{sk+u}$ と階乗の積）を、項の形から
//!
//! | 項 | 値 |
//! |---|---|
//! | $\frac{c^kP^k}{k!}$ | $e^{cP}$ |
//! | $\frac{(\mp1)^kP^{2k}}{(2k)!}$・$\frac{(\mp1)^kP^{2k+1}}{(2k+1)!}$ | $\cos P$・$\cosh P$・$\sin P$・$\sinh P$ |
//! | $c^kP^{pk+q}$ | $P^q(I-cP^p)^{-1}$（スペクトル半径が 1 より小さいときだけ） |
//!
//! とし、始まりの番号 a が 0 でなければ、前の項を引く。$\lim_{n\to\infty}(I+\frac Xn)^{cn}=e^{cX}$。
//! 展開の段（図）と厳密値の道が、同じ式を使う。どれでもない形は None（今までの道）

use crate::diff::{mul, sub};
use crate::eval::Params;
use crate::expand::linalg::Mat;
use crate::functions::Func;
use crate::parser::{BinOp, Constant, Expr};

fn num(v: f64) -> Expr {
    if v < 0.0 { Expr::Neg(Box::new(Expr::Num(-v))) } else { Expr::Num(v) }
}

fn times(a: Expr, b: Expr) -> Expr {
    match (&a, &b) {
        (Expr::Num(v), _) if *v == 1.0 => b,
        (_, Expr::Num(v)) if *v == 1.0 => a,
        _ => Expr::Bin(BinOp::Mul, Box::new(a), Box::new(b)),
    }
}

fn raised(a: Expr, k: i64) -> Expr {
    match k {
        1 => a,
        k => Expr::Bin(BinOp::Pow, Box::new(a), Box::new(num(k as f64))),
    }
}

/// 値が行列・ベクトルなら、その大きさ
fn size(e: &Expr, params: &Params) -> Option<(usize, usize)> {
    crate::expand::isolated(|| crate::expand::matrix_value(e, params)).ok().flatten().map(|(r, c, _)| (r, c))
}

/// 番号 `var` の 1 次式 $pk+q$（整数の係数）
fn linear(e: &Expr, var: &str, params: &Params) -> Option<(i64, i64)> {
    let at = |k: f64| crate::expand::numbers(&[e.substitute(&|n| (n == var).then_some(Expr::Num(k)))], params).map(|v| v[0]);
    let (a, b, c) = (at(0.0)?, at(1.0)?, at(2.0)?);
    (a.fract() == 0.0 && b.fract() == 0.0 && c - b == b - a && a.abs().max(b.abs()) < 1e6).then_some(((b - a) as i64, a as i64))
}

/// 積・商を、書いた順の因子に分ける（真なら分母）
fn factors(e: &Expr, below: bool, out: &mut Vec<(Expr, bool)>) {
    match e {
        Expr::Bin(BinOp::Mul, a, b) => {
            factors(a, below, out);
            factors(b, below, out);
        }
        Expr::Bin(BinOp::Div, a, b) => {
            factors(a, below, out);
            factors(b, !below, out);
        }
        Expr::Neg(a) => {
            out.push((num(-1.0), false));
            factors(a, below, out);
        }
        e => out.push((e.clone(), below)),
    }
}

/// 級数の項 $c_0\,r^k\,L\,P^{pk+q}\,R/(f_1k+f_0)!$
struct Term {
    /// k の無い数
    scale: Expr,
    /// $(b, s, u)$: $b^{sk+u}$
    powers: Vec<(Expr, i64, i64)>,
    left: Option<Expr>,
    base: Expr,
    at: (i64, i64),
    right: Option<Expr>,
    factorial: Option<(i64, i64)>,
}

fn read(var: &str, body: &Expr, params: &Params) -> Option<Term> {
    let mut parts = Vec::new();
    factors(body, false, &mut parts);
    let mut t = Term { scale: Expr::Num(1.0), powers: Vec::new(), left: None, base: Expr::Num(0.0), at: (0, 0), right: None, factorial: None };
    let mut found = false;
    for (e, below) in parts {
        if !e.uses_var(var) {
            if size(&e, params).is_some() {
                if below {
                    return None;
                }
                let side = if found { &mut t.right } else { &mut t.left };
                *side = Some(match side.take() {
                    Some(s) => times(s, e),
                    None => e,
                });
            } else {
                t.scale = if below { crate::diff::div(t.scale, e) } else { mul(t.scale, e) };
            }
            continue;
        }
        match &e {
            Expr::Bin(BinOp::Pow, b, k) if !b.uses_var(var) => {
                let (p, q) = linear(k, var, params)?;
                match size(b, params) {
                    Some((r, c)) if r == c && r > 1 && !below && !found && p > 0 && q >= 0 => {
                        t.base = (**b).clone();
                        t.at = (p, q);
                        found = true;
                    }
                    Some(_) => return None,
                    None => t.powers.push(((**b).clone(), if below { -p } else { p }, if below { -q } else { q })),
                }
            }
            // 1 乗のべき A^k の k = 1 の書き方 A は、番号を含まないのでここには来ない。n! は Γ(n+1)
            Expr::Call(Func::Gamma, a) if below && t.factorial.is_none() && a.len() == 1 => {
                let (p, q) = linear(&a[0], var, params)?;
                t.factorial = Some((p, q - 1));
            }
            _ => return None,
        }
    }
    found.then_some(t)
}

fn identity(n: usize) -> Expr {
    Mat::identity(n).into_expr()
}

fn call(f: Func, x: Expr) -> Expr {
    Expr::Call(f, vec![x])
}

/// 級数の値
fn sum(var: &str, from: i64, body: &Expr, params: &Params) -> Option<Expr> {
    let t = read(var, body, params)?;
    let n = size(&t.base, params)?.0;
    let (p, q) = t.at;
    // 数のべき b^{sk+u} は、b^u を外へ、b^s を公比へ
    let mut scale = t.scale.clone();
    let mut ratio = Expr::Num(1.0);
    let mut minus = false;
    let mut inside = Expr::Num(1.0);
    for (b, s, u) in &t.powers {
        let one = matches!(b, Expr::Neg(v) if **v == Expr::Num(1.0)) || *b == Expr::Num(-1.0);
        if one {
            minus ^= s % 2 != 0;
            if u % 2 != 0 {
                scale = mul(scale, num(-1.0));
            }
            continue;
        }
        // $t^{2k+1}P^{2k+1}=(tP)^{2k+1}$
        if (*s, *u) == t.at {
            inside = mul(inside, b.clone());
            continue;
        }
        if *u != 0 {
            scale = mul(scale, raised(b.clone(), *u));
        }
        ratio = mul(ratio, raised(b.clone(), *s));
    }
    let plain = |e: &Expr| *e == Expr::Num(1.0);
    let base = times(inside, t.base.clone());
    let signed = |e: Expr| if minus { times(num(-1.0), e) } else { e };
    let whole = match t.factorial {
        // Σ c^k P^{k+q}/k! = P^q e^{cP}、Σ P^{k+q}/(k+q)! は e^P の後ろの項
        Some((1, f)) if p == 1 && (f == 0 || f == q && plain(&ratio) && !minus) => {
            let x = signed(times(ratio, base.clone()));
            let whole = call(Func::Exp, x.clone());
            let start = from + f;
            let rest = if start > LONG {
                // 前の項が多ければ、有限個の和のまま引く
                let index = Expr::Var(var.into());
                let term = Expr::Bin(BinOp::Div, Box::new(Expr::Bin(BinOp::Pow, Box::new(x.clone()), Box::new(index.clone()))), Box::new(call(Func::Gamma, crate::diff::add(index, Expr::Num(1.0)))));
                let first = Expr::Binder { op: "sum".into(), var: var.into(), args: vec![Expr::Num(0.0), Expr::Num((start - 1) as f64)], body: Box::new(term) };
                sub(whole, first)
            } else {
                (0..start).fold(whole, |s, k| sub(s, over_factorial(&x, k, n)))
            };
            if f == 0 && q > 0 { times(raised(base, q), rest) } else { rest }
        }
        Some((2, f)) if p == 2 && from <= LONG && f == q && (q == 0 || q == 1) && plain(&ratio) => {
            let f = match (q, minus) {
                (0, true) => Func::Cos,
                (0, false) => Func::Cosh,
                (_, true) => Func::Sin,
                (_, false) => Func::Sinh,
            };
            (0..from).fold(call(f, base.clone()), |s, k| {
                let term = over_factorial(&base, 2 * k + q, n);
                if minus && k % 2 != 0 { crate::diff::add(s, term) } else { sub(s, term) }
            })
        }
        None => {
            let step = signed(times(ratio, raised(base.clone(), p)));
            // 発散する級数・境目は、ここでは答えない
            let (_, _, items) = crate::expand::isolated(|| crate::expand::matrix_value(&step, params)).ok()??;
            let a = crate::expand::numbers(&items, params)?;
            let z: Vec<(f64, f64)> = a.iter().map(|v| (*v, 0.0)).collect();
            if fieldnum::matrices::spectral_radius(n, &z) >= 1.0 - 1e-9 {
                return None;
            }
            let whole = Expr::Op { op: "inv".into(), args: vec![Expr::Bin(BinOp::Sub, Box::new(identity(n)), Box::new(step.clone()))] };
            let whole = if from > 0 { times(raised(step, from), whole) } else { whole };
            if q > 0 { times(raised(base, q), whole) } else { whole }
        }
        _ => return None,
    };
    let whole = t.left.into_iter().fold(whole, |w, l| times(l, w));
    let whole = t.right.into_iter().fold(whole, times);
    Some(times(scale, whole))
}

/// 1 つずつの式にして引く、前の項の数
const LONG: i64 = 64;

/// $X^k/k!$
fn over_factorial(x: &Expr, k: i64, n: usize) -> Expr {
    if k == 0 {
        return identity(n);
    }
    let e = raised(x.clone(), k);
    // 18! までは、小数でもちょうどの整数
    let by = if k <= 18 { Expr::Num((1..=k).map(|j| j as f64).product()) } else { call(Func::Gamma, Expr::Num((k + 1) as f64)) };
    if k == 1 { e } else { Expr::Bin(BinOp::Div, Box::new(e), Box::new(by)) }
}

/// $\lim_{n\to\infty}(I+\frac Xn)^{cn}=e^{cX}$
fn power_limit(var: &str, body: &Expr, params: &Params) -> Option<Expr> {
    let mut parts = Vec::new();
    factors(body, false, &mut parts);
    let at = parts.iter().position(|(e, _)| e.uses_var(var))?;
    if parts.iter().any(|(_, below)| *below) || parts.iter().filter(|(e, _)| e.uses_var(var)).count() != 1 {
        return None;
    }
    let Expr::Bin(BinOp::Pow, b, k) = &parts[at].0 else { return None };
    let (c, 0) = linear(k, var, params)? else { return None };
    let (unit, rest) = match &**b {
        Expr::Bin(BinOp::Add, a, x) if !a.uses_var(var) => (a, (**x).clone()),
        Expr::Bin(BinOp::Add, x, a) if !a.uses_var(var) => (a, (**x).clone()),
        Expr::Bin(BinOp::Sub, a, x) if !a.uses_var(var) => (a, Expr::Neg(x.clone())),
        _ => return None,
    };
    // 残りの項は X/n（n = 1・2・3 で、X・X/2・X/3）
    let put = |v: f64| rest.substitute(&|n| (n == var).then_some(Expr::Num(v)));
    let value = |e: &Expr| crate::expand::isolated(|| crate::expand::matrix_value(e, params)).ok().flatten();
    let (rows, cols, x) = value(&put(1.0))?;
    if rows != cols || rows < 2 || c == 0 {
        return None;
    }
    let one = matches!(&**unit, Expr::Var(n) if matches!(n.as_str(), "I" | "E") && super::matrix_words::free(n))
        || value(unit).is_some_and(|(r, c, u)| (r, c) == (rows, cols) && crate::expand::numbers(&u, params).is_some_and(|u| u.iter().enumerate().all(|(k, v)| *v == f64::from(u8::from(k / rows == k % rows)))));
    if !one {
        return None;
    }
    let mut names = Vec::new();
    x.iter().for_each(|e| e.collect_vars(&mut names));
    let mut with = params.clone();
    for (k, n) in names.into_iter().enumerate() {
        with.entry(n).or_insert(num_complex::Complex64::new(0.75 + 0.5 * k as f64, 0.0));
    }
    let whole = crate::expand::numbers(&x, &with)?;
    for by in [2.0, 3.0, 8.0] {
        let part = crate::expand::numbers(&value(&put(by))?.2, &with)?;
        if part.iter().zip(&whole).any(|(p, w)| (p * by - w).abs() > 1e-12 * (1.0 + w.abs())) {
            return None;
        }
    }
    let written = without_division(&rest, var)?;
    let e = call(Func::Exp, times(num(c as f64), written));
    Some(parts.into_iter().enumerate().map(|(k, (p, _))| if k == at { e.clone() } else { p }).reduce(times)?)
}

/// 有理数の行列の $\lim_{n\to\infty}L\,A^{pn+q}R$（[`super::matrix_limits`]）
fn plain_power(var: &str, body: &Expr, params: &Params) -> Option<Expr> {
    let t = read(var, body, params).filter(|t| t.factorial.is_none() && t.powers.is_empty())?;
    let (n, _, items) = crate::expand::isolated(|| crate::expand::matrix_value(&raised(t.base.clone(), t.at.0), params)).ok()??;
    let a = crate::linalg::Matrix::from_items(n, n, &items, params)?.rationals()?;
    let whole = super::matrix_limits::power(&a.into_iter().map(|v| v.0).collect::<Vec<_>>(), n)??;
    let items = whole.into_iter().map(|v| super::subspaces::values::fraction(&crate::groebner::Rat(v))).collect::<Option<Vec<_>>>()?;
    let limit = Expr::Matrix { rows: n, cols: n, items };
    let whole = if t.at.1 > 0 { times(raised(t.base, t.at.1), limit) } else { limit };
    let whole = t.left.into_iter().fold(whole, |w, l| times(l, w));
    Some(times(t.scale, t.right.into_iter().fold(whole, times)))
}

/// $\lim_{n\to\infty}L\,A^{pn+q}R$ の $A^{pn}$ が収束しないと、分数の計算で分かるとき、その知らせ
pub(crate) fn no_limit(op: &str, var: &str, args: &[Expr], body: &Expr, params: &Params) -> Option<String> {
    let (true, [to]) = (matches!(op, "lim" | "seqlim"), args) else { return None };
    if to.infinity_sign() != Some(1) || !super::matrix_language::may_be_matrix(body) && !may_hold_matrix(body) {
        return None;
    }
    // 両側に掛けた行列で、発散する向きが消えることがある
    let t = read(var, body, params).filter(|t| t.factorial.is_none() && t.powers.is_empty() && t.left.is_none() && t.right.is_none())?;
    let (n, _, items) = crate::expand::isolated(|| crate::expand::matrix_value(&raised(t.base.clone(), t.at.0), params)).ok()??;
    let a = crate::linalg::Matrix::from_items(n, n, &items, params)?.rationals()?;
    super::matrix_limits::power(&a.into_iter().map(|v| v.0).collect::<Vec<_>>(), n)?.is_none().then(|| "行列のべきの極限はありません（絶対値が 1 より大きい固有値か、1 のほかの絶対値 1 の固有値か、重なりのある固有値 1 がある）".into())
}

/// $\frac{tB}n$ から、書いた $tB$
fn without_division(e: &Expr, var: &str) -> Option<Expr> {
    match e {
        Expr::Neg(a) => Some(Expr::Neg(Box::new(without_division(a, var)?))),
        Expr::Bin(BinOp::Div, a, b) if !a.uses_var(var) && matches!(&**b, Expr::Var(n) if n == var) => Some((**a).clone()),
        Expr::Bin(BinOp::Mul, a, b) if !b.uses_var(var) => Some(times(without_division(a, var)?, (**b).clone())),
        Expr::Bin(BinOp::Mul, a, b) if !a.uses_var(var) => Some(times((**a).clone(), without_division(b, var)?)),
        Expr::Num(v) if *v == 1.0 => Some(e.clone()),
        _ => None,
    }
}

/// $\sum_{k=a}^\infty$・$\lim_{n\to\infty}$ の値が行列の関数なら、その式
pub(crate) fn closed(op: &str, var: &str, args: &[Expr], body: &Expr, params: &Params) -> Option<Expr> {
    let endless = |e: &Expr| e.infinity_sign() == Some(1);
    if !super::matrix_language::may_be_matrix(body) && !may_hold_matrix(body) {
        return None;
    }
    match (op, args) {
        ("sum", [a, b]) if endless(b) => {
            let from = crate::expand::numbers(std::slice::from_ref(a), params)?[0];
            (from.fract() == 0.0 && (0.0..9e15).contains(&from)).then(|| sum(var, from as i64, body, params)).flatten()
        }
        ("lim" | "seqlim", [a]) if endless(a) => power_limit(var, body, params).or_else(|| plain_power(var, body, params)),
        _ => None,
    }
}

/// `(1/k!)A^k` の割り算の中・`(I+A/n)^n` の土台に行列の名前があるか
fn may_hold_matrix(e: &Expr) -> bool {
    match e {
        Expr::Bin(_, a, b) => may_hold_matrix(a) || may_hold_matrix(b),
        Expr::Neg(a) => may_hold_matrix(a),
        e => !matches!(e, Expr::Const(Constant::E)) && super::matrix_language::may_be_matrix(e),
    }
}
