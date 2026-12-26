//! 複素数を動く Σ・Π の番号（文書 44 の CN5）: $\sum_{z\in\{1,i,-1,-i\}}z^2$・$\sum_{z\in G}z^2$（G は並べた集合の名前）・$\sum_{z^n=1}z$。
//! 番号を 1 つずつ入れた和・積、または $z=e^{2\pi ik/n}$ の番号 k の和・積に直す。実数だけの集合は、今までの道のまま

use crate::expand::set_def;
use crate::functions::Func;
use crate::parser::{BinOp, Constant, Expr, Formula, SetE};
use num_complex::Complex64 as C;

/// 値の決まった式の、複素数の値
fn value(e: &Expr, params: &crate::eval::Params) -> Option<C> {
    crate::expand::isolated(|| {
        let e = crate::expand::expand(e, params).ok()?;
        let p = crate::eval::Program::compile_with(&e, &[], params).ok()?;
        let mut out = [C::new(0.0, 0.0)];
        p.eval_batch(&[], &mut out);
        Some(out[0]).filter(|v| v.re.is_finite() && v.im.is_finite())
    })
}

fn joined(terms: Vec<Expr>, sum: bool) -> Expr {
    let op = if sum { BinOp::Add } else { BinOp::Mul };
    terms.into_iter().reduce(|a, b| Expr::Bin(op, Box::new(a), Box::new(b))).unwrap_or(Expr::Num(if sum { 0.0 } else { 1.0 }))
}

/// 並べた集合の要素（名前をたどる）
fn elements(set: &SetE, depth: usize) -> Option<Vec<Expr>> {
    match set {
        // 複素数を並べた集合の行 G = {1, i, −1, −i} は、点 (x, y) の並びで覚えてある
        SetE::Finite(items) => Some(items.iter().map(|e| if let Expr::Tuple(v) = e { complex(v) } else { Some(e.clone()) }).collect::<Option<Vec<_>>>()?),
        SetE::Named(n) if depth < 8 => elements(&set_def(n)?, depth + 1),
        _ => None,
    }
}

/// 点 (x, y) の複素数 x + y i
fn complex(v: &[Expr]) -> Option<Expr> {
    let [x, y] = v else { return None };
    let times = Expr::Bin(BinOp::Mul, Box::new(y.clone()), Box::new(Expr::Const(Constant::I)));
    Some(match (x, y) {
        (x, Expr::Num(0.0)) => x.clone(),
        (Expr::Num(0.0), _) => times,
        (x, _) => Expr::Bin(BinOp::Add, Box::new(x.clone()), Box::new(times)),
    })
}

/// 複素数を表す文字か（点の集合の番号 $\sum_{p\in A}$ と区別する）
fn complex_letter(n: &str) -> bool {
    matches!(n, "z" | "w" | "zeta" | "omega")
}

/// 格子の点の番号。利用者の書けない名前
const INDICES: [&str; 2] = ["z.1", "z.2"];

/// 格子 $\mathbb Z[i]$・$\mathbb Z+\tau\mathbb Z$（`views/numbers` が点 (x, y) と整数の条件 2 つで書いた集合）の点を、番号 2 つの複素数で
fn lattice(set: &SetE, depth: usize) -> Option<Expr> {
    let (point, cond) = match set {
        SetE::Named(n) if depth < 8 => return lattice(&set_def(n)?, depth + 1),
        SetE::Builder { point, cond } => (point, cond),
        _ => return None,
    };
    let (Expr::Tuple(p), Formula::And(parts)) = (point, &**cond) else { return None };
    let ([Expr::Var(x), Expr::Var(y)], [first, second]) = (p.as_slice(), parts.as_slice()) else { return None };
    // ((x − c₁)·p − (y − c₂)·q)/D ∈ ℤ の (q, p, c₁, c₂)
    let read = |f: &Formula| {
        let Formula::In(Expr::Bin(BinOp::Div, top, _), SetE::Numbers('ℤ')) = f else { return None };
        let Expr::Bin(BinOp::Sub, l, r) = &**top else { return None };
        let (Expr::Bin(BinOp::Mul, l, a), Expr::Bin(BinOp::Mul, r, b)) = (&**l, &**r) else { return None };
        let (Expr::Bin(BinOp::Sub, u, c), Expr::Bin(BinOp::Sub, v, d)) = (&**l, &**r) else { return None };
        Some((u.clone(), v.clone(), a.clone(), b.clone(), c.clone(), d.clone()))
    };
    let (one, two) = (read(first)?, read(second)?);
    // 1 つ目は (x, y, b_y, b_x)、2 つ目は (y, x, a_x, a_y)（`dense::lattice_condition` の書き方）
    if !matches!((&*one.0, &*one.1, &*two.0, &*two.1), (Expr::Var(a), Expr::Var(b), Expr::Var(c), Expr::Var(d)) if a == x && b == y && c == y && d == x) {
        return None;
    }
    let sum = |c: &Expr, a: &Expr, b: &Expr| {
        let items = [(c, None), (a, Some(INDICES[0])), (b, Some(INDICES[1]))];
        let items = items.into_iter().filter(|(e, _)| !matches!(e, Expr::Num(0.0))).map(|(e, n)| match n {
            None => e.clone(),
            Some(n) if matches!(e, Expr::Num(1.0)) => Expr::Var(n.into()),
            Some(n) => Expr::Bin(BinOp::Mul, Box::new(e.clone()), Box::new(Expr::Var(n.into()))),
        });
        joined(items.collect(), true)
    };
    complex(&[sum(&one.4, &two.2, &one.3), sum(&one.5, &two.3, &one.2)])
}

/// 整数の全体から数をいくつか除いた $\sum_{n\ne0}\frac1{n^2}$・$\sum_{n\in\mathbb Z\setminus\{0,1\}}$: 穴の左・間・右の和に分ける
fn punctured(v: &str, parts: &[Formula], body: &Expr, sum: bool) -> Option<Expr> {
    let is_v = |e: &Expr| matches!(e, Expr::Var(n) if n == v);
    let whole = |e: &Expr| match e {
        Expr::Num(x) if x.fract() == 0.0 && x.abs() < 1e6 => Some(*x as i64),
        Expr::Neg(a) => match **a {
            Expr::Num(x) if x.fract() == 0.0 && x.abs() < 1e6 => Some(-x as i64),
            _ => None,
        },
        _ => None,
    };
    let mut holes = Vec::new();
    for p in parts {
        match p {
            Formula::In(e, SetE::Numbers('ℤ')) if is_v(e) => {}
            Formula::In(e, SetE::Diff(all, out)) if is_v(e) && **all == SetE::Numbers('ℤ') => {
                let SetE::Finite(items) = &**out else { return None };
                holes.extend(items.iter().map(whole).collect::<Option<Vec<_>>>()?);
            }
            Formula::Ne(a, b) if is_v(a) => holes.push(whole(b)?),
            Formula::Ne(a, b) if is_v(b) => holes.push(whole(a)?),
            _ => return None,
        }
    }
    holes.sort_unstable();
    holes.dedup();
    let (first, last) = (*holes.first()?, *holes.last()?);
    if last - first > 1000 {
        return None;
    }
    let k = || Expr::Var("#k".into());
    let at = |e: Expr| body.substitute(&|n: &str| (n == v).then(|| e.clone()));
    let far = |from: i64, op: BinOp| {
        let e = if from == 0 && op == BinOp::Add { k() } else if from == 0 { Expr::Neg(Box::new(k())) } else { Expr::Bin(op, Box::new(Expr::Num(from as f64)), Box::new(k())) };
        Expr::Binder { op: if sum { "sum" } else { "prod" }.into(), var: "#k".into(), args: vec![Expr::Num(1.0), Expr::Num(f64::INFINITY)], body: Box::new(at(e)) }
    };
    let between = (first..last).filter(|j| !holes.contains(j)).map(|j| at(Expr::Num(j as f64)));
    let mut all = vec![far(first, BinOp::Sub)];
    all.extend(between);
    all.push(far(last, BinOp::Add));
    Some(joined(all, sum))
}

/// `args` は [番号, 条件, 中身]
pub(crate) fn rewritten(sum: bool, args: &[Expr], params: &crate::eval::Params) -> Option<Expr> {
    let [Expr::Var(z), Expr::Cond(cond), body] = args else { return None };
    let put = |e: &Expr| body.substitute(&|v: &str| (v == z).then(|| e.clone()));
    let parts = match &**cond {
        Formula::And(v) => v.clone(),
        f => vec![f.clone()],
    };
    let rest = |skip: usize| parts.iter().enumerate().filter(|(k, _)| *k != skip).map(|(_, f)| f.clone()).collect::<Vec<_>>();
    // z ∈ {1, i, −1, −i}
    let listed = parts.iter().enumerate().find_map(|(k, f)| match f {
        Formula::In(Expr::Var(v), set) if v == z && (complex_letter(z) || matches!(set, SetE::Finite(items) if !items.iter().any(|e| matches!(e, Expr::Tuple(_))))) => Some((k, elements(set, 0)?)),
        _ => None,
    });
    if let Some((k, items)) = listed {
        let values: Vec<C> = items.iter().map(|e| value(e, params)).collect::<Option<_>>()?;
        if values.iter().all(|v| v.im.abs() <= 1e-12 * (1.0 + v.re.abs())) || items.len() > 2000 || !rest(k).is_empty() {
            return None;
        }
        // 同じ要素は 1 回だけ
        let mut seen: Vec<C> = Vec::new();
        let mut terms = Vec::new();
        for (e, v) in items.iter().zip(values) {
            if !seen.iter().any(|s| (s - v).norm() <= 1e-9 * (1.0 + v.norm())) {
                seen.push(v);
                terms.push(put(e));
            }
        }
        return Some(joined(terms, sum));
    }
    // z ∈ ℤ[i], |z| ≤ 2
    let ring = parts.iter().enumerate().find_map(|(k, f)| match f {
        Formula::In(Expr::Var(v), set) if v == z && complex_letter(z) => Some((k, lattice(set, 0)?)),
        _ => None,
    });
    if let Some((k, point)) = ring {
        let whole = INDICES.map(|n| Formula::In(Expr::Var(n.into()), SetE::Numbers('ℤ')));
        let conds = whole.into_iter().chain(rest(k).iter().map(|f| crate::logic::substitute(f, &|v: &str| (v == z).then(|| point.clone())))).collect();
        let vars = Expr::Tuple(INDICES.map(|n| Expr::Var(n.into())).to_vec());
        let op = if sum { "sumset" } else { "prodset" };
        return Some(Expr::Op { op: op.into(), args: vec![vars, Expr::Cond(Box::new(Formula::And(conds))), put(&point)] });
    }
    if let Some(e) = punctured(z, &parts, body, sum) {
        return Some(e);
    }
    // zⁿ = 1
    let [Formula::Chain(chain)] = parts.as_slice() else { return None };
    let ([l, r], [crate::parser::Rel::Eq]) = (chain.exprs.as_slice(), chain.rels.as_slice()) else { return None };
    let (Expr::Bin(BinOp::Pow, base, n), Expr::Num(1.0)) = (l, r) else { return None };
    if !matches!(&**base, Expr::Var(v) if v == z) || n.uses_var(z) {
        return None;
    }
    let k = "#k".to_string();
    let turn = [Expr::Num(2.0), Expr::Const(Constant::Pi), Expr::Const(Constant::I), Expr::Var(k.clone())].into_iter().reduce(|a, b| Expr::Bin(BinOp::Mul, Box::new(a), Box::new(b)))?;
    let root = Expr::Call(Func::Exp, vec![Expr::Bin(BinOp::Div, Box::new(turn), n.clone())]);
    let last = Expr::Bin(BinOp::Sub, n.clone(), Box::new(Expr::Num(1.0)));
    Some(Expr::Binder { op: if sum { "sum" } else { "prod" }.into(), var: k, args: vec![Expr::Num(0.0), last], body: Box::new(put(&root)) })
}
