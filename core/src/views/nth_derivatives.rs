//! 階数が文字の導関数の公式 $f^{(n)}(x)=(x+n)e^x$・$\frac{d^n}{dx^n}\ln x=\frac{(-1)^{n-1}(n-1)!}{x^n}$ の真偽（検算 q12）。
//!
//! 右辺 $G(n,x)$ を、数学的帰納法で確かめる: $G(0,x)=f(x)$（だめなら $G(1,x)=f'(x)$ で $n\ge1$）と
//! $\frac{\partial}{\partial x}G(n,x)=G(n+1,x)$ が、式のまま示せたときだけ真。
//! 小さい $n$ で $f^{(n)}(x)\ne G(n,x)$ となる点が見つかれば偽（その $n$ と $x$ が反例）。どちらでもなければ、今までの道に渡す。
//!
//! 受けるのは、左辺がその導関数 1 つで、階数の文字が決まっていない等式 1 つの行（頭の $\forall n\in\mathbb N$ は書いてもよい）

use super::{Row, Shaped};
use crate::exact::vanish::{self, Zero};
use crate::generic::Scan;
use crate::parser::{BinOp, Expr, Rel, Tok};
use crate::scene::Scene;

/// 左辺の導関数: 階数の文字・変数・微分する式の文
struct Claim {
    order: String,
    var: String,
    body: String,
}

fn var(s: &Scan, k: usize) -> Option<String> {
    if let Some(Tok::Var(v)) = s.tok(k) { Some(v.clone()) } else { None }
}

/// 字句 `..cut` が `@diff(x,n) 式` か `f^((n))(x)` か
fn claim(s: &Scan, from: usize, cut: usize) -> Option<Claim> {
    if matches!(s.tok(from), Some(Tok::Op(o)) if o == "diff") {
        let e = s.close(from + 1).filter(|e| *e == from + 5 && s.tok(from + 3) == Some(&Tok::Comma) && e + 1 < cut)?;
        let body = s.chars(s.start(e + 1), s.end(cut - 1));
        // d^n/dx^n の後ろの和 A+B は、A だけに掛かる
        let mut depth = 0i32;
        let sum = (e + 1..cut).any(|k| {
            depth += i32::from(matches!(s.tok(k), Some(Tok::LParen | Tok::LBracket | Tok::LMat))) - i32::from(matches!(s.tok(k), Some(Tok::RParen | Tok::RBracket | Tok::RMat)));
            depth == 0 && k > e + 1 && matches!(s.tok(k), Some(Tok::Plus | Tok::Minus))
        });
        return (!sum).then_some(Claim { order: var(s, from + 4)?, var: var(s, from + 2)?, body });
    }
    // f ^ ( ( n ) ) ( x )
    let shape = [Tok::Caret, Tok::LParen, Tok::LParen].iter().enumerate().all(|(i, t)| s.tok(from + 1 + i) == Some(t));
    let tail = s.tok(from + 5) == Some(&Tok::RParen) && s.tok(from + 6) == Some(&Tok::RParen) && s.tok(from + 7) == Some(&Tok::LParen) && s.tok(from + 9) == Some(&Tok::RParen);
    if !(shape && tail && from + 10 == cut) {
        return None;
    }
    let (f, x) = (var(s, from)?, var(s, from + 8)?);
    Some(Claim { order: var(s, from + 4)?, body: format!("{}({})", super::written(&f), super::written(&x)), var: x })
}

fn put(e: &Expr, v: &str, to: &Expr) -> Expr {
    e.substitute(&|n| (n == v).then(|| to.clone()))
}

fn slope(e: &Expr, x: &str, order: usize) -> Expr {
    let args = if order > 1 { vec![Expr::Num(order as f64)] } else { Vec::new() };
    if order == 0 { e.clone() } else { Expr::Binder { op: "diff".into(), var: x.into(), args, body: Box::new(e.clone()) } }
}

pub fn row(row: &Row) -> Result<Shaped, String> {
    let source = row.source.trim();
    if !(source.contains("@diff(") || source.contains("^((")) || source.contains(['⇒', '⇔', '∨', '∧', '¬', '<', '>', '≤', '≥', '≠', '⦃', '⟦', ';', '∣', '∞']) {
        return Ok(Shaped::No);
    }
    let Some(s) = Scan::new(source) else { return Ok(Shaped::No) };
    let n = s.len_tokens();
    let cuts: Vec<usize> = (0..n).filter(|k| matches!(s.tok(*k), Some(Tok::Rel(_)))).collect();
    let [cut] = cuts[..] else { return Ok(Shaped::No) };
    if s.tok(cut) != Some(&Tok::Rel(Rel::Eq)) {
        return Ok(Shaped::No);
    }
    // 頭の ∀n∈ℕ・∀x∈ℝ
    let mut from = 0;
    while matches!(s.tok(from), Some(Tok::Op(o)) if o == "forall") {
        let Some(e) = s.close(from + 1) else { return Ok(Shaped::No) };
        if !["∈ℕ", "∈ℝ"].iter().any(|t| s.chars(s.start(from + 2), s.start(e)).replace(' ', "").ends_with(t)) {
            return Ok(Shaped::No);
        }
        from = e + 1;
    }
    let Some(c) = claim(&s, from, cut) else { return Ok(Shaped::No) };
    let known = |v: &str| row.params.contains_key(v) || crate::expand::is_defined(v);
    if known(&c.order) || known(&c.var) || c.order == c.var || c.order == "i" || c.order == "e" {
        return Ok(Shaped::No);
    }
    let names = crate::expand::names();
    let read = |t: &str| crate::parser::parse_with(t.trim(), &names).ok();
    let (Some(f), Some(g)) = (read(&c.body), read(&s.from(cut + 1))) else { return Ok(Shaped::No) };
    let free = [c.order.clone(), c.var.clone()];
    let mut used = Vec::new();
    [&f, &g].iter().for_each(|e| e.collect_vars(&mut used));
    if used.iter().any(|v| !known(v) && !free.contains(v)) || f.uses_var(&c.order) || !f.uses_var(&c.var) {
        return Ok(Shaped::No);
    }
    let int = |k: usize| Expr::Num(k as f64);
    let (order, x) = (crate::expand::screen_name(&c.order).to_string(), crate::expand::screen_name(&c.var).to_string());
    let same = |a: &Expr, b: &Expr, whole: &[String]| crate::discrete::letters::proved(a, b, &free, whole, row.params);
    // 反例を先に: 小さい階数で、値の違う点
    for k in 1..=4 {
        let gap = crate::diff::sub(slope(&f, &c.var, k), put(&g, &c.order, &int(k)));
        let Ok((t, asm)) = vanish::expr_with(&gap, row.params, &free[1..]) else { continue };
        if let Zero::Never(at, d) = vanish::decide(&t, &asm, &[], row.params) {
            let place = if at.is_empty() { String::new() } else { format!("、{}", vanish::point_text(&at)) };
            super::note_sliders(source, row.params);
            return Ok(Shaped::Scene(Scene::new(format!("成り立たない（偽）。反例: {order} = {k}{place} で 左 − 右 = {}", crate::critical::num_text(d)))));
        }
    }
    let next = put(&g, &c.order, &Expr::Bin(BinOp::Add, Box::new(Expr::Var(c.order.clone())), Box::new(int(1))));
    if !same(&slope(&g, &c.var, 1), &next, &free[..1]) {
        return Ok(Shaped::No);
    }
    let start = (0..=1).find(|k| same(&slope(&f, &c.var, *k), &put(&g, &c.order, &int(*k)), &[]));
    let Some(start) = start else { return Ok(Shaped::No) };
    super::note_sliders(source, row.params);
    Ok(Shaped::Scene(Scene::new(format!("成り立つ（真）。{order} ≥ {start} の全部の整数と、両辺が決まるどの {x} でも等しい（{order} の数学的帰納法: {order} = {start} で等しく、右辺を {x} で微分すると {order} を 1 増やした式になる）"))))
}
