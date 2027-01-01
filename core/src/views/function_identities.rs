//! 座標の文字だけの、関数の等式が恒等式なら、そう注に書く。描くのは今までの道（[`super::symmetry::identity`] の、多項式でない等式の分）。
//!
//! - $\sin2x=2\sin x\cos x$・$\sin(x+y)=\sin x\cos y+\cos x\sin y$・$\cosh^2x-\sinh^2x=1$
//! - 決めた関数の性質 $f(-x)=f(x)$・$f(x+1)-f(x)=2x+1$。両辺とも決めた関数の値なら（$f(-x)=f(x)$）、違うことも注に書く
//!
//! $\sin x=\cos x$ のような方程式には、何も足さない

use super::{Row, Shaped};
use crate::exact::vanish::{self, Zero};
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

fn calls(e: &Expr) -> bool {
    let hit = std::cell::Cell::new(false);
    let _ = e.rewrite(&|x| {
        hit.set(hit.get() || matches!(x, Expr::Call(..)));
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
    // y=sin x と、関数を決める行 f(x)=… は、等式の主張でない
    if matches!(l, Expr::Var(_)) || matches!(r, Expr::Var(_)) || crate::expand::definition_line(&l).is_some() {
        return None;
    }
    let own = [applied(&l), applied(&r)];
    if !(own[0] || own[1] || calls(&l) || calls(&r)) {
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
    let (a, b) = (letters(&l), letters(&r));
    let free = if a.len() >= b.len() { a.clone() } else { b.clone() };
    // 片側が数の cosh²x − sinh²x = 1 は、真のときだけ言うので、文字が片側だけでもよい
    if free.is_empty() || free.len() > 2 || !free.iter().all(|v| matches!(v.as_str(), "x" | "y")) || !a.iter().chain(&b).all(|v| free.contains(v)) {
        return None;
    }
    let open = |e: &Expr| crate::expand::isolated(|| crate::expand::expand(e, row.params)).ok().filter(|e| !matches!(e, Expr::Tuple(_) | Expr::Matrix { .. } | Expr::List(..)));
    let (l, r) = (open(&l)?, open(&r)?);
    let gap = crate::diff::sub(l.clone(), r.clone());
    // 先に数を入れて比べる。違う点があれば、式の計算はしない
    const AT: [[f64; 2]; 8] = [[0.7, 0.4], [1.3, 2.1], [-0.6, 1.7], [2.3, -0.8], [-1.9, 0.3], [0.35, 1.1], [1.0, 2.0], [-2.7, -1.2]];
    let mut same = 0;
    for p in AT {
        let at: Vec<(String, f64)> = free.iter().cloned().zip(p).collect();
        let (Some(u), Some(v)) = (number(&l, &at, row.params), number(&r, &at, row.params)) else { continue };
        if (u - v).abs() > 1e-6 * u.abs().max(v.abs()).max(1.0) {
            // 片側に文字の無い E(a,b)=E(x,y) は、等高線の式
            if own[0] && own[1] && a == b {
                let at = at.iter().map(|(n, v)| format!("{n} = {}", crate::critical::num_text(*v))).collect::<Vec<_>>().join("、");
                crate::expand::add_note(&format!("恒等式としては偽: {at} で 左 − 右 = {}。図は、成り立つ点", crate::critical::num_text(u - v)));
            }
            return None;
        }
        same += 1;
    }
    if same < 3 {
        return None;
    }
    let (t, asm) = vanish::expr_with(&gap, row.params, &[]).ok()?;
    if let Zero::Always(now) = vanish::decide(&t, &asm, &[], row.params) {
        let now = if now { "スライダーの今の値で、" } else { "" };
        crate::expand::add_note(&format!("{now}両辺が決まるどの {} でも成り立つ（真。恒等式）", free.join(", ")));
    }
    Some(())
}
