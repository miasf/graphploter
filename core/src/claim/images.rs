//! 平面・空間の集合の包含で、格子と境目（[`super::points`]）のほかに調べる点（文書 26 の SN12）:
//! 左の像 $\{(\cos t, \sin t) \mid 0 \le t \le 2\pi\}$ の点と、両側に書いてある有限集合の点（数の上限は無い）。
//! 像の点は、名前ごとの範囲を等分して作る標本なので、反例が無いことは証明ではない

use crate::eval::{Params, Program};
use crate::logic::{Lit, Op};
use crate::parser::{Expr, Formula, SetE};
use num_complex::Complex64 as C;

pub(super) struct Points {
    /// 左の像の点（必ず左にある）
    pub image: Vec<Vec<f64>>,
    /// 書いてある有限集合の点（左にあるとは限らない）
    pub listed: Vec<Vec<f64>>,
}

/// 名前の数ごとの、1 つの名前の標本の数
fn samples(names: usize) -> usize {
    match names {
        1 => 2001,
        2 => 61,
        3 => 15,
        _ => 7,
    }
}

/// 要素が式の内包（像）が中にあるか
pub(super) fn has_image(s: &SetE) -> bool {
    match super::sets::open(s) {
        SetE::Builder { point, .. } => crate::bound::distinct_names(&point).is_none(),
        SetE::Union(a, b) | SetE::Inter(a, b) | SetE::Diff(a, b) | SetE::SymDiff(a, b) => has_image(&a) || has_image(&b),
        SetE::Complement(a) => has_image(&a),
        _ => false,
    }
}

pub(super) fn points(left: &SetE, right: &SetE, dim: usize, params: &Params) -> Points {
    let mut listed = Vec::new();
    collect_listed(left, params, &mut listed, 0);
    collect_listed(right, params, &mut listed, 0);
    listed.retain(|p| p.len() == dim);
    let mut image = image_points(&super::sets::open(left), params).unwrap_or_default();
    image.retain(|p| p.len() == dim);
    Points { image, listed }
}

fn collect_listed(s: &SetE, params: &Params, out: &mut Vec<Vec<f64>>, depth: usize) {
    if depth > super::sets::MAX_NAMES {
        return;
    }
    match super::sets::open(s) {
        f @ SetE::Finite(_) => out.extend(crate::relation::enumerate(&f, params).unwrap_or_default()),
        SetE::Union(a, b) | SetE::Inter(a, b) | SetE::Diff(a, b) | SetE::SymDiff(a, b) => {
            collect_listed(&a, params, out, depth + 1);
            collect_listed(&b, params, out, depth + 1);
        }
        SetE::Complement(a) => collect_listed(&a, params, out, depth + 1),
        _ => {}
    }
}

/// 像 {(f, g) ∣ 条件} の点。名前の範囲が分からなければ None
fn image_points(s: &SetE, params: &Params) -> Option<Vec<Vec<f64>>> {
    let SetE::Builder { point, cond } = s else { return None };
    if crate::bound::distinct_names(point).is_some() {
        return None;
    }
    let sets = crate::expand::set_def;
    let names = crate::bound::names(point, cond, &crate::expand::is_slider);
    if names.is_empty() || names.len() > 4 {
        return None;
    }
    let vars: Vec<String> = (0..names.len()).map(|k| format!("#im{k}")).collect();
    let put = |v: &str| names.iter().position(|n| n == v).map(|k| Expr::Var(vars[k].clone()));
    let refs: Vec<&str> = vars.iter().map(String::as_str).collect();
    let compile = |e: &Expr| -> Option<Program> { Program::compile_with(&crate::expand::expand(e, params).ok()?, &refs, params).ok() };
    let coords: Vec<Program> = crate::logic::components(point).iter().map(|e| compile(&e.substitute(&put))).collect::<Option<_>>()?;
    let clauses = crate::logic::clauses(&crate::logic::substitute(cond, &put), &[], &sets).ok()?;
    let mut out = Vec::new();
    for clause in &clauses {
        // 名前ごとの値: その名前だけの条件の範囲から
        let mut axes: Vec<Vec<f64>> = Vec::new();
        for v in &vars {
            let own = |l: &&Lit| {
                let mut used = Vec::new();
                l.l.collect_vars(&mut used);
                l.r.collect_vars(&mut used);
                used.iter().any(|u| u == v) && used.iter().all(|u| u == v || !vars.contains(u))
            };
            let f = Formula::And(clause.iter().filter(own).cloned().map(crate::logic::lit_formula).collect());
            axes.push(super::line::values(&f, v, params, samples(vars.len()))?);
        }
        let total: usize = axes.iter().map(Vec::len).product();
        let mut cols: Vec<Vec<f64>> = vec![Vec::with_capacity(total); vars.len()];
        for i in 0..total {
            let mut rest = i;
            for (k, a) in axes.iter().enumerate() {
                cols[k].push(a[rest % a.len()]);
                rest /= a.len();
            }
        }
        if total == 0 {
            continue;
        }
        let columns: Vec<&[f64]> = cols.iter().map(Vec::as_slice).collect();
        let values = |p: &Program| -> Vec<f64> {
            let mut v = vec![C::new(0.0, 0.0); total];
            p.eval_batch(&columns, &mut v);
            v.into_iter().map(crate::eval::as_real).collect()
        };
        let mut keep = vec![true; total];
        for l in clause {
            let (a, b) = (values(&compile(&l.l)?), values(&compile(&l.r)?));
            for (k, (a, b)) in keep.iter_mut().zip(a.into_iter().zip(b)) {
                let tol = 1e-12 * (1.0 + a.abs().max(b.abs()));
                *k &= match l.op {
                    Op::Lt => a < b,
                    Op::Le => a <= b + tol,
                    Op::Eq => (a - b).abs() <= tol,
                    Op::Ne => (a - b).abs() > tol,
                };
            }
        }
        let made: Vec<Vec<f64>> = coords.iter().map(values).collect();
        out.extend((0..total).filter(|&i| keep[i]).map(|i| made.iter().map(|c| c[i] + 0.0).collect::<Vec<f64>>()));
    }
    Some(out)
}
