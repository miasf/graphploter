//! 決めた関数の性質 $f(-x)=f(x)$・$g(x+y)=g(x)+g(y)$・$h(x+\pi)=h(x)$ が成り立たないとき、外れる点を注に書く。描くのは今までの道（成り立つ点の図）。
//!
//! 成り立つときは、図の道が「恒等式: 定義される所の全体」と言う（`mesh.rs`）。片側に関数の値の無い $f(x-2)=3x$・$f(f(x))=x$ や、
//! 両辺の文字の違う等高線の式 $E(1,2)=E(x,y)$ は方程式なので、何も足さない

use super::{Row, Shaped};
use crate::parser::Expr;

/// 決めた関数の値 $f(-x)$ があるか
fn applied(e: &Expr) -> bool {
    let hit = std::cell::Cell::new(false);
    let _ = e.rewrite(&|x| {
        hit.set(hit.get() || matches!(x, Expr::Apply { name, primes: 0, .. } if crate::expand::is_defined(name)));
        None
    });
    hit.get()
}

fn number(e: &Expr, at: &[(String, f64)], params: &crate::eval::Params) -> Option<f64> {
    let names: Vec<&str> = at.iter().map(|a| a.0.as_str()).collect();
    let p = crate::eval::Program::compile_with(e, &names, params).ok()?;
    let columns: Vec<[f64; 1]> = at.iter().map(|a| [a.1]).collect();
    let point: Vec<&[f64]> = columns.iter().map(|c| c.as_slice()).collect();
    let mut out = [num_complex::Complex64::new(0.0, 0.0)];
    p.eval_batch(&point, &mut out);
    (out[0].re.is_finite() && out[0].im.abs() < 1e-9).then_some(out[0].re)
}

/// 決めた関数の合成を式で書いた行 $(f\circ g)(x)=x^2$（右辺は $x$ の式で、$x$ だけ・数だけではない）が、恒等式でないときの注
fn composed(s: &str, l: &Expr, r: &Expr, params: &crate::eval::Params) -> Option<String> {
    let (left, _) = s.split_once('=')?;
    let left: String = left.chars().filter(|c| !c.is_whitespace()).collect();
    let free = ["x".to_string()];
    let plain = |e: &Expr| {
        let mut v = Vec::new();
        e.collect_vars(&mut v);
        v.retain(|v| !crate::expand::is_defined(v));
        v.iter().all(|v| v == "x") && e.uses_var("x")
    };
    if !left.starts_with('(') || !left.ends_with(")(x)") || !left.contains('∘') || matches!(r, Expr::Var(_)) || applied(r) || !plain(r) || params.contains_key("x") {
        return None;
    }
    let open = |e: &Expr| crate::expand::isolated(|| crate::expand::expand(e, params)).ok().filter(|e| !matches!(e, Expr::Tuple(_) | Expr::Matrix { .. } | Expr::List(..)));
    let (l, r) = (open(l)?, open(r)?);
    [1.0, 2.0, 0.5, -1.0, 3.0].into_iter().find_map(|x| {
        let at = [(free[0].clone(), x)];
        let gap = number(&l, &at, params)? - number(&r, &at, params)?;
        (gap.abs() > 1e-6).then(|| format!("恒等式としては偽: x = {} で 左 − 右 = {}。図は、成り立つ点", crate::critical::num_text(x), crate::critical::num_text(gap)))
    })
}

pub(super) fn row(row: &Row) -> Result<Shaped, String> {
    note(row);
    Ok(Shaped::No)
}

fn note(row: &Row) -> Option<()> {
    let s = row.source;
    if s.matches('=').count() != 1 || s.contains(['<', '>', '≤', '≥', '≠', '@', '⦃', '⟦', '[', '∈', '∣', ';', '⇔', '⇒', '∧', '∨', '¬', '\'', '∼', '≈', '…', '_']) {
        return None;
    }
    let (l, r) = s.split_once('=')?;
    let names = crate::expand::names();
    let read = |t: &str| crate::parser::parse_with(t.trim(), &names).ok();
    let (l, r) = (read(l)?, read(r)?);
    if crate::expand::definition_line(&l).is_some() {
        return None;
    }
    if let Some(n) = composed(s, &l, &r, row.params) {
        crate::expand::add_note(&n);
        return Some(());
    }
    if !applied(&l) || !applied(&r) {
        return None;
    }
    let letters = |e: &Expr| {
        let mut v = Vec::new();
        e.collect_vars(&mut v);
        v.retain(|v| !row.params.contains_key(v) && !crate::expand::is_defined(v));
        v.sort();
        v.dedup();
        v
    };
    let free = letters(&l);
    if free.is_empty() || free != letters(&r) || free.len() > 2 || !free.iter().all(|v| matches!(v.as_str(), "x" | "y")) {
        return None;
    }
    let open = |e: &Expr| crate::expand::isolated(|| crate::expand::expand(e, row.params)).ok().filter(|e| !matches!(e, Expr::Tuple(_) | Expr::Matrix { .. } | Expr::List(..)));
    let (l, r) = (open(&l)?, open(&r)?);
    // わかりやすい点から
    for p in [[1.0, 2.0], [2.0, 1.0], [0.5, 1.5], [3.0, -1.0], [-1.0, 0.5], [1.3, 2.1]] {
        let at: Vec<(String, f64)> = free.iter().cloned().zip(p).collect();
        let (Some(u), Some(v)) = (number(&l, &at, row.params), number(&r, &at, row.params)) else { continue };
        if (u - v).abs() > 1e-6 * u.abs().max(v.abs()).max(1.0) {
            let at = at.iter().map(|(n, v)| format!("{n} = {}", crate::critical::num_text(*v))).collect::<Vec<_>>().join("、");
            crate::expand::add_note(&format!("恒等式としては偽: {at} で 左 − 右 = {}。図は、成り立つ点", crate::critical::num_text(u - v)));
            return Some(());
        }
    }
    None
}
