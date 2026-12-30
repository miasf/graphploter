//! 複素数の成分のベクトルを動く文 $\exists v\in\mathbb C^n\ (v\ne0\land Av=\lambda v)$ を、行列式の条件に直す。
//!
//! 成分に開いた等式が全部、$v$ の成分の斉次 1 次式 $M v=0$（係数に $\lambda$ などのほかの文字があってもよい）なら、
//! 0 でない解があることは $\operatorname{rank}M<n$、つまり $n$ 次の小行列式が全部 0 であることと同じ。
//! 固有値・固有ベクトルの定義の文が、どれも $\det(A-\lambda I)=0$ の文になる。

use super::condition::{and, chain};
use super::region;
use super::statement::AXIS;
use crate::eval::Params;
use crate::logic::conjuncts;
use crate::parser::{BinOp, Expr, Formula, Rel, SetE};

/// 小行列式の数の上限（等式が多すぎる文は、直さずにほかの道へ）
const MINORS: usize = 60;

/// 行列・ベクトルの演算の残る辺（$\det(A-\lambda I)$・$z^\dagger Hz$）を、成分の式に開く。ベクトルの等式は成分ごとに分ける
pub(super) fn opened(f: &Formula, params: &Params) -> Formula {
    let f = lengths(f, params);
    let f = crate::logic::vectors::split(&f, params).unwrap_or(f);
    // 大きい式の一部だけを開くと、行列のまま残るので、辺の全体を見る
    sides(&f, &|e| {
        let vectors = std::cell::Cell::new(false);
        e.rewrite(&|x| {
            let hit = match x {
                Expr::Tuple(_) | Expr::Matrix { .. } => true,
                Expr::Op { op, .. } => matches!(op.as_str(), "det" | "tr" | "transpose" | "dot" | "norm" | "inv"),
                Expr::Var(n) => crate::expand::is_defined(n) && matches!(crate::expand::matrix_value(x, params), Ok(Some((r, c, _))) if r * c > 1),
                _ => false,
            };
            vectors.set(vectors.get() || hit);
            None
        });
        if !vectors.get() {
            return None;
        }
        crate::logic::vectors::strictly(e, params).filter(|e| !matches!(e, Expr::Tuple(_) | Expr::Matrix { .. }))
    })
}

/// ベクトルの成分
fn components(e: &Expr, params: &Params) -> Option<Vec<Expr>> {
    match crate::logic::vectors::strictly(e, params)? {
        Expr::Tuple(v) => Some(v),
        Expr::Matrix { cols: 1, items, .. } => Some(items),
        _ => None,
    }
}

/// 複素数の成分のベクトルの長さ $\lvert v\rvert=\sqrt{\sum\lvert v_k\rvert^2}$。両辺とも長さ（の 0 以上の数の倍）の等式・不等式は、2 乗どうしで比べる
fn lengths(f: &Formula, params: &Params) -> Formula {
    let sum = |v: Vec<Expr>| -> Expr {
        let square = |e: Expr| Expr::Bin(BinOp::Pow, Box::new(Expr::Call(crate::functions::Func::Abs, vec![e])), Box::new(Expr::Num(2.0)));
        v.into_iter().map(square).reduce(|a, b| Expr::Bin(BinOp::Add, Box::new(a), Box::new(b))).unwrap_or(Expr::Num(0.0))
    };
    let inside = |e: &Expr| -> Option<Vec<Expr>> {
        match e {
            Expr::Call(crate::functions::Func::Abs, v) if v.len() == 1 => components(&v[0], params),
            Expr::Op { op, args } if op == "norm" && args.len() == 1 => components(&args[0], params),
            _ => None,
        }
    };
    let squared = |e: &Expr| -> Option<Expr> {
        if let Some(v) = inside(e) {
            return Some(sum(v));
        }
        let Expr::Bin(BinOp::Mul, a, b) = e else { return None };
        let (c, v) = inside(b).map(|v| (a, v)).or_else(|| inside(a).map(|v| (b, v)))?;
        let mut names = Vec::new();
        c.collect_vars(&mut names);
        let known = names.iter().all(|n| params.contains_key(n)) && crate::belongs::order(c, &Expr::Num(0.0), params)? >= 0;
        known.then(|| Expr::Bin(BinOp::Mul, Box::new(Expr::Bin(BinOp::Pow, c.clone(), Box::new(Expr::Num(2.0)))), Box::new(sum(v))))
    };
    let whole = f.clone();
    let f = pairs(&whole, &|l, r| Some((squared(l)?, squared(r)?)));
    sides(&f, &|e| {
        let hit = std::cell::Cell::new(false);
        let new = e.rewrite(&|x| {
            if let Expr::Bin(BinOp::Pow, a, k) = x {
                if **k == Expr::Num(2.0) {
                    let v = inside(a)?;
                    hit.set(true);
                    return Some(sum(v));
                }
            }
            let v = inside(x)?;
            hit.set(true);
            Some(Expr::Call(crate::functions::Func::Sqrt, vec![sum(v)]))
        });
        hit.get().then_some(new)
    })
}

/// 関係 1 つの等式・不等式の、両辺を一緒に書き直す
fn pairs(f: &Formula, put: &dyn Fn(&Expr, &Expr) -> Option<(Expr, Expr)>) -> Formula {
    let bx = |g: &Formula| Box::new(pairs(g, put));
    match f {
        Formula::Chain(c) if c.rels.len() == 1 => match put(&c.exprs[0], &c.exprs[1]) {
            Some((a, b)) => chain(a, c.rels[0], b),
            None => f.clone(),
        },
        Formula::Not(a) => Formula::Not(bx(a)),
        Formula::And(v) => Formula::And(v.iter().map(|g| pairs(g, put)).collect()),
        Formula::Or(v) => Formula::Or(v.iter().map(|g| pairs(g, put)).collect()),
        Formula::Implies(a, b) => Formula::Implies(bx(a), bx(b)),
        Formula::Iff(a, b) => Formula::Iff(bx(a), bx(b)),
        Formula::Quant { exists, var, range, body } => Formula::Quant { exists: *exists, var: var.clone(), range: range.clone(), body: bx(body) },
        f => f.clone(),
    }
}

/// 等式・不等式の辺だけを書き直す
fn sides(f: &Formula, put: &dyn Fn(&Expr) -> Option<Expr>) -> Formula {
    let bx = |g: &Formula| Box::new(sides(g, put));
    let new = |e: &Expr| put(e).unwrap_or_else(|| e.clone());
    match f {
        Formula::Chain(c) => Formula::Chain(crate::parser::Chain { exprs: c.exprs.iter().map(new).collect(), rels: c.rels.clone(), pos: c.pos.clone() }),
        Formula::Ne(a, b) => Formula::Ne(new(a), new(b)),
        Formula::Not(a) => Formula::Not(bx(a)),
        Formula::And(v) => Formula::And(v.iter().map(|g| sides(g, put)).collect()),
        Formula::Or(v) => Formula::Or(v.iter().map(|g| sides(g, put)).collect()),
        Formula::Implies(a, b) => Formula::Implies(bx(a), bx(b)),
        Formula::Iff(a, b) => Formula::Iff(bx(a), bx(b)),
        Formula::Xor(a, b) => Formula::Xor(bx(a), bx(b)),
        Formula::Quant { exists, var, range, body } => Formula::Quant { exists: *exists, var: var.clone(), range: range.clone(), body: bx(body) },
        f => f.clone(),
    }
}

/// 0 でない解の有る無しを、行列式の条件に直した文。直す所が無ければ None
pub(super) fn solved(f: &Formula) -> Option<Formula> {
    let both = |a: &Formula, b: &Formula| match (solved(a), solved(b)) {
        (None, None) => None,
        (p, q) => Some((Box::new(p.unwrap_or_else(|| a.clone())), Box::new(q.unwrap_or_else(|| b.clone())))),
    };
    let all = |v: &[Formula]| {
        let new: Vec<Option<Formula>> = v.iter().map(solved).collect();
        new.iter().any(Option::is_some).then(|| new.into_iter().zip(v).map(|(n, g)| n.unwrap_or_else(|| g.clone())).collect::<Vec<_>>())
    };
    match f {
        Formula::Quant { exists: true, .. } => block(f).or_else(|| below(f)),
        // ∀v (Av = λv ⇒ v = 0) は、¬∃v (Av = λv ∧ v ≠ 0)
        Formula::Quant { exists: false, .. } => denied(f).and_then(|g| block(&g)).map(|g| Formula::Not(Box::new(g))).or_else(|| below(f)),
        Formula::Not(a) => solved(a).map(|a| Formula::Not(Box::new(a))),
        Formula::And(v) => all(v).map(Formula::And),
        Formula::Or(v) => all(v).map(Formula::Or),
        Formula::Implies(a, b) => both(a, b).map(|(a, b)| Formula::Implies(a, b)),
        Formula::Iff(a, b) => both(a, b).map(|(a, b)| Formula::Iff(a, b)),
        _ => None,
    }
}

fn below(f: &Formula) -> Option<Formula> {
    let Formula::Quant { exists, var, range, body } = f else { return None };
    Some(Formula::Quant { exists: *exists, var: var.clone(), range: range.clone(), body: Box::new(solved(body)?) })
}

/// 成分の並び v‿1, v‿2, … を動く ∀ の、否定の ∃
fn denied(f: &Formula) -> Option<Formula> {
    let Formula::Quant { exists: false, var, range, body } = f else { return None };
    let (name, _) = var.split_once(AXIS)?;
    let body = match &**body {
        g @ Formula::Quant { exists: false, var: w, .. } if w.split_once(AXIS).is_some_and(|(n, _)| n == name) => denied(g)?,
        Formula::Implies(a, b) => {
            // 入れ子の P ⇒ (Q ⇒ R) は P ∧ Q ⇒ R
            let mut given = vec![(**a).clone()];
            let mut last = &**b;
            while let Formula::Implies(p, q) = last {
                given.push((**p).clone());
                last = q;
            }
            given.push(opposite(last)?);
            Formula::And(given)
        }
        _ => return None,
    };
    Some(Formula::Quant { exists: true, var: var.clone(), range: range.clone(), body: Box::new(body) })
}

/// 成分ごとの等式 v = 0 の否定
fn opposite(f: &Formula) -> Option<Formula> {
    let parts: Option<Vec<Formula>> = conjuncts(f)
        .into_iter()
        .map(|g| match region::single(g) {
            Some((a, Rel::Eq, b)) => Some(Formula::Ne(a.clone(), b.clone())),
            _ => None,
        })
        .collect();
    parts.map(Formula::Or)
}

/// ∃v‿1 … ∃v‿n（v ≠ 0 ∧ 斉次 1 次の等式 ∧ v の無い条件）
fn block(f: &Formula) -> Option<Formula> {
    let Formula::Quant { exists: true, var, .. } = f else { return None };
    let (name, _) = var.split_once(AXIS)?;
    let mut names: Vec<String> = Vec::new();
    let mut at = f;
    while let Formula::Quant { exists: true, var, range: None, body } = at {
        if var.split_once(AXIS).is_none_or(|(n, _)| n != name) {
            break;
        }
        names.push(var.clone());
        at = body;
    }
    if names.len() < 2 {
        return None;
    }
    let uses = |f: &Formula| {
        let mut v = Vec::new();
        f.collect_vars(&mut v);
        v.iter().any(|v| names.contains(v))
    };
    let (mut rows, mut rest, mut nonzero, mut inside) = (Vec::new(), Vec::new(), false, false);
    for g in conjuncts(at) {
        if !uses(g) {
            rest.push(g.clone());
            continue;
        }
        match g {
            // 動く範囲 ℂⁿ
            Formula::In(Expr::Tuple(p), SetE::Product(s)) if p.len() == names.len() && s.iter().all(|s| *s == SetE::Numbers('ℂ')) => inside = true,
            Formula::Or(v) => {
                let mut left: Vec<&String> = names.iter().collect();
                for g in v {
                    let one = match g {
                        Formula::Ne(Expr::Var(n), Expr::Num(0.0)) | Formula::Ne(Expr::Num(0.0), Expr::Var(n)) => n,
                        _ => return None,
                    };
                    left.retain(|m| *m != one);
                }
                if !left.is_empty() {
                    return None;
                }
                nonzero = true;
            }
            Formula::Chain(c) if c.rels.iter().all(|r| *r == Rel::Eq) => {
                for w in c.exprs.windows(2) {
                    rows.push(coefficients(&Expr::Bin(BinOp::Sub, Box::new(w[0].clone()), Box::new(w[1].clone())), &names)?);
                }
            }
            _ => return None,
        }
    }
    if !inside || !nonzero {
        return None;
    }
    let n = names.len();
    if rows.len() < n {
        return Some(and(rest));
    }
    let picks = choose(rows.len(), n)?;
    rest.extend(picks.iter().map(|p| chain(sorted(determinant(&p.iter().map(|&k| rows[k].clone()).collect::<Vec<_>>())), Rel::Eq, Expr::Num(0.0))));
    Some(if rest.len() == 1 { rest.remove(0) } else { Formula::And(rest) })
}

/// 文字が 1 つだけの多項式は、次数ごとにまとめる（$(1-\mu)^2+1$ を $\mu^2-2\mu+2$ に）
fn sorted(e: Expr) -> Expr {
    use crate::diff::{add, mul};
    let mut names = Vec::new();
    e.collect_vars(&mut names);
    names.retain(|n| !crate::expand::is_slider(n));
    names.sort();
    names.dedup();
    let [z] = names.as_slice() else { return e };
    let Some(c) = region::polynomial(&e, z) else { return e };
    let mut out = Expr::Num(0.0);
    for (k, c) in c.iter().enumerate() {
        let (a, b) = region::split(c);
        let c = region::number(&region::fold(a), &region::fold(b));
        let power = match k {
            0 => c,
            1 => mul(c, Expr::Var(z.clone())),
            _ => mul(c, Expr::Bin(BinOp::Pow, Box::new(Expr::Var(z.clone())), Box::new(Expr::Num(k as f64)))),
        };
        out = add(out, power);
    }
    out
}

/// 斉次 1 次式の係数（`names` の順）
fn coefficients(e: &Expr, names: &[String]) -> Option<Vec<Expr>> {
    let free = |e: &Expr| !names.iter().any(|n| e.uses_var(n));
    let mut rest = e.clone();
    let mut out = Vec::with_capacity(names.len());
    for n in names {
        // 係数には μ などの文字が残るので、0 と分かる高い次だけを落とす
        let mut c = region::coefficients(&rest, n)?;
        if c.iter().skip(2).any(|c| !nothing(c)) {
            return None;
        }
        c.truncate(2);
        let slope = if c.len() == 2 { c.pop()? } else { Expr::Num(0.0) };
        if !free(&slope) {
            return None;
        }
        out.push(slope);
        rest = c.pop()?;
    }
    // 定数の項は 0
    (free(&rest) && nothing(&rest)).then_some(out)
}

/// 式が 0 の多項式か
fn nothing(e: &Expr) -> bool {
    let mut names = Vec::new();
    e.collect_vars(&mut names);
    names.retain(|n| !crate::expand::is_slider(n));
    match names.first() {
        None => region::zero(e) == Some(true),
        Some(n) => region::coefficients(e, n).is_some_and(|c| c.iter().all(nothing)),
    }
}

/// 0 … m−1 から n 個を選ぶ選び方の全部（多すぎれば None）
fn choose(m: usize, n: usize) -> Option<Vec<Vec<usize>>> {
    let mut out: Vec<Vec<usize>> = vec![Vec::new()];
    for _ in 0..n {
        out = out.into_iter().flat_map(|p| (p.last().map_or(0, |k| k + 1)..m).map(move |k| [p.clone(), vec![k]].concat())).collect();
        if out.len() > MINORS * 8 {
            return None;
        }
    }
    (out.len() <= MINORS).then_some(out)
}

fn determinant(m: &[Vec<Expr>]) -> Expr {
    use crate::diff::{add, mul, sub};
    if let [r] = m {
        return r[0].clone();
    }
    let mut out = Expr::Num(0.0);
    for (j, top) in m[0].iter().enumerate() {
        if *top == Expr::Num(0.0) {
            continue;
        }
        let small: Vec<Vec<Expr>> = m[1..].iter().map(|r| r.iter().enumerate().filter(|(k, _)| *k != j).map(|(_, e)| e.clone()).collect()).collect();
        let term = mul(top.clone(), determinant(&small));
        out = if j % 2 == 0 { add(out, term) } else { sub(out, term) };
    }
    out
}
