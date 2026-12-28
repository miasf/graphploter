//! 微分のある等式の、どの点でも成り立つか（1 変数の $f'(x)=\dots$・$(fg)'=f'g+fg'$・$\frac d{dx}\int_0^{x^2}f(t)\,dt=2xf(x^2)$ と、
//! ベクトルの $\nabla f=(\dots)$・$\operatorname{rot}F=(\dots)$・$\nabla\cdot F=\dots$）。
//!
//! [`super::partials`] が、決めた 2 変数以上の関数の等式に言うことを、ほかの微分の等式にも同じ決まりで言う:
//!
//! - 成分の差が全部、式のまま 0 と示せたときだけ「真」
//! - 0 でない点が見つかったら、今までの図（成り立つ点）のまま「恒等式としては偽」と、外れる点を注に添える
//! - 片側が数だけの等式 $f'(x)=0$・$\nabla f=(1,1)$ は、点を求める方程式とも読めるので、偽とは言わない（図だけ）。どちらとも決められないときも、図だけ

use super::Row;
use crate::exact::vanish::{self, Zero};
use crate::parser::Expr;
use crate::scene::Scene;

const MARKS: [&str; 6] = ["@diff(", "@grad", "@div", "@rot", "@curl", "@lap"];

/// 式のプライムを、決めた関数か関数の式だけが持つか（未知関数の $y'$ のある微分方程式ではない）
fn slopes_of_functions(e: &Expr) -> bool {
    let unknown = std::cell::Cell::new(false);
    let _ = e.rewrite(&|x| {
        let bad = match x {
            Expr::Prime { .. } => true,
            // dy/dx の y は、決まっていない関数
            Expr::Binder { op, var, body, .. } => op == "diff" && matches!(&**body, Expr::Var(v) if v != var),
            _ => false,
        };
        unknown.set(unknown.get() || bad);
        None
    });
    !unknown.get()
}

/// 等式の両辺（決める行・関係の 2 つある行・集合や論理のある行は None）
fn sides(source: &str) -> Option<(Expr, Expr)> {
    if !(source.contains('\'') || MARKS.iter().any(|m| source.contains(m))) || source.contains(['<', '>', '≤', '≥', '≠', '∣', '⦃', '⇔', '⇒', '∈', '∧', '∨', '¬', '∼', ';', '≈']) {
        return None;
    }
    let (l, r) = source.split_once('=').filter(|(_, r)| !r.contains('='))?;
    // h(x)=…・y=… は、式を決める行。微分の付いた左辺だけを、確かめる式と読む
    let named = l.trim().chars().all(|c| c.is_alphanumeric() || "(){}_, ".contains(c));
    if named {
        return None;
    }
    let names = crate::expand::names();
    let read = |s: &str| crate::parser::parse_with(s.trim(), &names).ok().filter(slopes_of_functions);
    Some((read(l)?, read(r)?))
}

fn components(e: &Expr, params: &crate::eval::Params) -> Option<Vec<Expr>> {
    Some(match crate::expand::expand(e, params).ok()? {
        Expr::Tuple(v) => v,
        Expr::Matrix { .. } | Expr::List(..) => return None,
        e => vec![e],
    })
}

/// 真と示せた文。偽なら、注を足して None（図は今までの道が描く）
pub(super) fn judged(row: &Row) -> Option<Scene> {
    let (l, r) = sides(row.source)?;
    let params = row.params;
    let mut used = Vec::new();
    [&l, &r].iter().for_each(|e| e.collect_vars(&mut used));
    used.retain(|v| !params.contains_key(v) && !crate::expand::is_defined(v));
    // 数だけの等式は、数の比べの道。座標でない文字の残る式は、ほかの道
    if used.iter().any(|v| crate::equation::coord_index(v).is_none()) {
        return None;
    }
    let (mut a, mut b) = (components(&l, params)?, components(&r, params)?);
    let n = a.len().max(b.len());
    for v in [&mut a, &mut b] {
        if n > 1 && matches!(v.as_slice(), [Expr::Num(z)] if *z == 0.0) {
            *v = vec![Expr::Num(0.0); n];
        }
        // 平面の場は、空間の成分 0 まで出る（∇f = (f_x, f_y, 0)）
        if v.len() + 1 == n && n == 3 {
            v.push(Expr::Num(0.0));
        }
    }
    if a.len() != b.len() {
        return None;
    }
    let free = |v: &[Expr]| {
        let mut out = Vec::new();
        v.iter().for_each(|e| e.collect_vars(&mut out));
        out.retain(|v| !params.contains_key(v));
        out
    };
    let (left, right) = (free(&a), free(&b));
    let letters: Vec<String> = ["x", "y", "z"].iter().filter(|c| left.iter().chain(&right).any(|v| v == *c)).map(|c| c.to_string()).collect();
    if letters.is_empty() {
        return None;
    }
    let verdicts: Vec<Zero> = a
        .iter()
        .zip(&b)
        .map(|(p, q)| match vanish::expr_with(&crate::diff::sub(p.clone(), q.clone()), params, &[]) {
            Ok((t, asm)) => vanish::decide(&t, &asm, &[], params),
            Err(_) => Zero::Unknown,
        })
        .collect();
    if verdicts.iter().all(|v| matches!(v, Zero::Always(_))) {
        let now = if verdicts.iter().any(|v| matches!(v, Zero::Always(true))) { "スライダーの今の値で、" } else { "" };
        let point = if let [v] = letters.as_slice() { v.clone() } else { format!("({})", letters.join(", ")) };
        return Some(Scene::new(format!("成り立つ（真）。{now}両辺が決まるどの {point} でも等しい（恒等式）")));
    }
    if left.is_empty() || right.is_empty() {
        return None;
    }
    let (k, point, gap) = verdicts.into_iter().enumerate().find_map(|(k, v)| if let Zero::Never(p, d) = v { Some((k, p, d)) } else { None })?;
    let which = if n > 1 { format!("{} 番目の成分の ", k + 1) } else { String::new() };
    let at = if point.is_empty() { "どの点でも、".to_string() } else { format!("{} で ", vanish::point_text(&point)) };
    crate::expand::add_note(&format!("恒等式としては偽: {at}{which}左 − 右 = {}。図は、成り立つ点", crate::critical::num_text(gap)));
    None
}
