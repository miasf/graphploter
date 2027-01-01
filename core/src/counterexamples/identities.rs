//! 条件の行は無いが、公式として書いたと分かる等式の書き間違い（図は、成り立つ点のまま）。
//!
//! | 形 | 例 |
//! |---|---|
//! | 加法定理の形: 片側が $\sin(x+y)$ だけ、もう片側が同じ仲間の関数の積 | $\cos(x+y)=\cos x\cos y+\sin x\sin y$ |
//! | 決めた関数の、階数の違う導関数が 2 つ以上ある等式 | $f(x)=e^{2x}\sin x$ の下の $f''+4f'+5f=0$ |
//! | 決めた関数の合成だけの左辺と、$x$ の式の右辺 | $f(g(x))=x^2+1$ |
//!
//! $\sin x=\cos x$・$f(x)=2x+3$・$f'(x)=0$・$f(f(x))=x$ は、$x$ を求める方程式なので何も言わない

use super::Asked;
use crate::critical::num_text;
use crate::eval::{Params, Program};
use crate::functions::Func;
use crate::parser::{BinOp, Expr, Formula, Rel};
use num_complex::Complex64;

/// 三角関数・双曲線関数の仲間（1: 三角、2: 双曲線）
fn family(f: &Func) -> u8 {
    match f {
        Func::Sin | Func::Cos => 1,
        Func::Sinh | Func::Cosh => 2,
        _ => 0,
    }
}

fn any(e: &Expr, f: &dyn Fn(&Expr) -> bool) -> bool {
    let hit = std::cell::Cell::new(false);
    let _ = e.rewrite(&|x| {
        hit.set(hit.get() || f(x));
        None
    });
    hit.get()
}

/// $\sin(x\pm y)$ と、$\sin x\cos y\pm\cos x\sin y$ の形の 2 つの積
fn addition(l: &Expr, r: &Expr) -> bool {
    let Expr::Call(f, v) = l else { return false };
    let own = family(f);
    let apart = |e: &Expr| matches!(e, Expr::Bin(BinOp::Add | BinOp::Sub, a, b) if matches!((&**a, &**b), (Expr::Var(a), Expr::Var(b)) if a != b));
    let one = |e: &Expr| matches!(e, Expr::Call(f, v) if family(f) == own && matches!(v.as_slice(), [Expr::Var(_)]));
    let product = |e: &Expr| matches!(e, Expr::Bin(BinOp::Mul, a, b) if one(a) && one(b));
    own != 0 && matches!(v.as_slice(), [a] if apart(a)) && matches!(r, Expr::Bin(BinOp::Add | BinOp::Sub, a, b) if product(a) && product(b))
}

/// 決めた関数の、導関数の階数の種類
fn orders(e: &Expr) -> Vec<u8> {
    let found = std::cell::RefCell::new(Vec::new());
    let _ = e.rewrite(&|x| {
        if let Expr::Apply { name, primes, args } = x {
            if crate::expand::is_defined(name) && matches!(args.as_slice(), [Expr::Var(_)]) {
                found.borrow_mut().push(*primes);
            }
        }
        None
    });
    let mut v = found.into_inner();
    v.sort_unstable();
    v.dedup();
    v
}

/// $f(g(x))$: 決めた関数だけの合成（$f(f(x))$ は除く）
fn composed(l: &Expr, r: &Expr) -> bool {
    let Expr::Apply { name, primes: 0, args } = l else { return false };
    let inner = matches!(args.as_slice(), [Expr::Apply { name: g, primes: 0, args }] if g != name && crate::expand::is_defined(g) && matches!(args.as_slice(), [Expr::Var(_)]));
    inner && crate::expand::is_defined(name) && matches!(r, Expr::Bin(..)) && !any(r, &|e| matches!(e, Expr::Apply { .. }))
}

pub(super) fn note(asked: &Asked, params: &Params) -> Option<String> {
    if asked.row.contains(['<', '>', '≤', '≥', '≠', '@', '⦃', '⟦', '[', '∈', '∣', ';', '⇔', '⇒', '∧', '∨', '¬', '∼', '≈', '…']) {
        return None;
    }
    let Formula::Chain(c) = crate::parser::parse_formula(&asked.row, &crate::expand::names()).ok()? else { return None };
    let ([l, r], [Rel::Eq]) = (c.exprs.as_slice(), c.rels.as_slice()) else { return None };
    let gap = crate::diff::sub(l.clone(), r.clone());
    let mut letters = Vec::new();
    gap.collect_vars(&mut letters);
    letters.retain(|n| !crate::expand::is_defined(n));
    letters.sort();
    letters.dedup();
    if letters.is_empty() || letters.len() > 2 || !letters.iter().all(|n| matches!(n.as_str(), "x" | "y")) {
        return None;
    }
    let both = [l, r].iter().all(|e| letters.iter().all(|n| e.uses_var(n)));
    if !(addition(l, r) || addition(r, l) || orders(&gap).len() > 1 && (both || matches!(r, Expr::Num(v) if *v == 0.0)) || composed(l, r) && both) {
        return None;
    }
    let (open, rounded) = crate::expand::expand_exactly(&gap, params);
    let open = open.ok()?;
    let names: Vec<&str> = letters.iter().map(String::as_str).collect();
    let p = Program::compile_with(&open, &names, params).ok().filter(|p| p.used_params().is_empty())?;
    let least = if rounded { 1e-3 } else { 1e-6 };
    [[1.0, 2.0], [2.0, 1.0], [0.5, 1.5], [3.0, -1.0], [-1.0, 0.5]].iter().find_map(|at| {
        let columns: Vec<[f64; 1]> = at.iter().take(names.len()).map(|v| [*v]).collect();
        let point: Vec<&[f64]> = columns.iter().map(|c| c.as_slice()).collect();
        let mut out = [Complex64::new(0.0, 0.0)];
        p.eval_batch(&point, &mut out);
        let v = out[0].re;
        let place = names.iter().zip(at).map(|(n, v)| format!("{n} = {}", num_text(*v))).collect::<Vec<_>>().join("、");
        (v.is_finite() && out[0].im.abs() < 1e-9 && v.abs() > least).then(|| format!("恒等式としては偽: {place} で 左 − 右 = {}。図は、成り立つ点", num_text(v)))
    })
}
