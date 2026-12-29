//! クロネッカーの $\delta_{mn}$ の入った等式 $\int_0^\pi\sin mx\sin nx\,dx=\frac\pi2\delta_{mn}$（文書 44 の CN5）。$\delta$ は $1-\lvert\operatorname{sgn}(m-n)\rvert$ の式で持ち、
//! 等式は $m\ne n$（$\delta=0$）と $m=n$（$\delta=1$）に分けて、別々に確かめる

use super::letters::{proved, proved_by_primitives, value};
use super::shown;
use crate::eval::Params;
use crate::functions::Func;
use crate::parser::{BinOp, Expr};

/// $\delta_{ab}$ の式
pub(crate) fn node(a: Expr, b: Expr) -> Expr {
    let gap = Expr::Bin(BinOp::Sub, Box::new(a), Box::new(b));
    Expr::Bin(BinOp::Sub, Box::new(Expr::Num(1.0)), Box::new(Expr::Call(Func::Abs, vec![Expr::Call(Func::Sign, vec![gap])])))
}

/// 片方の番号が数の $\delta_{k0}$ なら、文字と数
fn fixed(e: &Expr) -> Option<(String, f64)> {
    let Expr::Bin(BinOp::Sub, one, size) = e else { return None };
    let (Expr::Num(1.0), Expr::Call(Func::Abs, s)) = (&**one, &**size) else { return None };
    let [Expr::Call(Func::Sign, g)] = s.as_slice() else { return None };
    match g.as_slice() {
        [Expr::Bin(BinOp::Sub, a, b)] => match (&**a, &**b) {
            (Expr::Var(a), Expr::Num(v)) | (Expr::Num(v), Expr::Var(a)) => Some((a.clone(), *v)),
            _ => None,
        },
        _ => None,
    }
}

/// $\frac1{2\pi i}\oint_{|z|=1}z^{k-1}dz=\delta_{k0}$ の答え
fn against_number(l: &Expr, r: &Expr, free: &[String], params: &Params) -> Option<String> {
    let found = std::cell::RefCell::new(Vec::new());
    for e in [l, r] {
        let _ = e.rewrite(&|x| {
            fixed(x).into_iter().for_each(|f| found.borrow_mut().push(f));
            None
        });
    }
    let mut found = found.into_inner();
    found.dedup();
    let [(k, v)] = found.as_slice() else { return None };
    let whole: Vec<String> = free.iter().filter(|n| matches!(n.as_str(), "i" | "j" | "k" | "l" | "m" | "n") || *n == k).cloned().collect();
    if !free.contains(k) {
        return None;
    }
    let name = crate::expand::screen_name(k);
    let (stray, all, _) = super::stray::find([l, r], free, &whole, params);
    if let Some(s) = stray {
        return Some(format!("成り立たない（偽）。反例: {} のとき、{}", s.when(), s.values()));
    }
    let off = |e: &Expr| e.rewrite(&|x| fixed(x).map(|_| Expr::Num(0.0)));
    let on = |e: &Expr| e.rewrite(&|x| fixed(x).map(|_| Expr::Num(1.0))).substitute(&|n: &str| (n == k).then_some(Expr::Num(*v)));
    let rest = |names: &[String]| names.iter().filter(|n| *n != k).cloned().collect::<Vec<_>>();
    let holds = |a: &Expr, b: &Expr, names: &[String], whole: &[String]| proved(a, b, names, whole, params) || proved_by_primitives(a, b, names, whole, params);
    // 例外の番号 k = v では、数を入れて比べた（[`super::stray`]）
    let same = match rest(free).is_empty() {
        true => true,
        false => holds(&on(l), &on(r), &rest(free), &rest(&whole)),
    };
    Some(if all && same && holds(&off(l), &off(r), free, &whole) {
        format!("成り立つ（真）。両辺が決まるどの 整数 {name} でも（{name} ≠ {0} と {name} = {0} に分けて計算した）", shown(*v))
    } else {
        "調べた番号では成り立つ（すべてで成り立つかは決められません）".into()
    })
}

fn pair(e: &Expr) -> Option<(&str, &str)> {
    let Expr::Bin(BinOp::Sub, one, size) = e else { return None };
    let (Expr::Num(1.0), Expr::Call(Func::Abs, s)) = (&**one, &**size) else { return None };
    let [Expr::Call(Func::Sign, g)] = s.as_slice() else { return None };
    match g.as_slice() {
        [Expr::Bin(BinOp::Sub, a, b)] => match (&**a, &**b) {
            (Expr::Var(a), Expr::Var(b)) if a != b => Some((a, b)),
            _ => None,
        },
        _ => None,
    }
}

/// 等式の行の答えの文。$\delta$ の番号が決めていない文字 2 つ（1 組だけ）のとき
pub(super) fn answer(exprs: &[Expr], free: &[String], params: &Params) -> Option<String> {
    let [l, r] = exprs else { return None };
    let found = std::cell::RefCell::new(Vec::new());
    for e in exprs {
        e.rewrite(&|x| {
            if let Some((a, b)) = pair(x) {
                found.borrow_mut().push((a.to_string(), b.to_string()));
            }
            None
        });
    }
    let mut found = found.into_inner();
    found.dedup();
    if found.is_empty() {
        return against_number(l, r, free, params);
    }
    let [(m, n)] = found.as_slice() else { return None };
    if !free.contains(m) || !free.contains(n) {
        return None;
    }
    let put = |e: &Expr, v: f64| e.rewrite(&|x| pair(x).map(|_| Expr::Num(v)));
    let same = |e: &Expr| put(e, 1.0).substitute(&|v: &str| (v == n).then(|| Expr::Var(m.clone())));
    let holds = |a: &Expr, b: &Expr, names: &[String], whole: &[String]| proved(a, b, names, whole, params) || proved_by_primitives(a, b, names, whole, params);
    let whole: Vec<String> = free.iter().filter(|v| matches!(v.as_str(), "i" | "j" | "k" | "l" | "m" | "n") || *v == m || *v == n).cloned().collect();
    let rest = |v: &[String]| v.iter().filter(|v| *v != n).cloned().collect::<Vec<_>>();
    let shown_formula = holds(&put(l, 0.0), &put(r, 0.0), free, &whole) && holds(&same(l), &same(r), &rest(free), &rest(&whole));

    let (a, b) = (crate::expand::screen_name(m), crate::expand::screen_name(n));
    let (mut wrong, mut good) = (Vec::new(), 0);
    for i in -2..=3i32 {
        for j in -2..=3i32 {
            let mut at = params.clone();
            let mut other = 0.0;
            for v in free {
                let value = if v == m { f64::from(i) } else if v == n { f64::from(j) } else { other += 1.0; 1.5 + other };
                at.insert(v.clone(), num_complex::Complex64::new(value, 0.0));
            }
            let (Some(p), Some(q)) = (value(l, &at), value(r, &at)) else { continue };
            if super::stray::differ(p, q) {
                wrong.push((i, j, p.0, q.0));
            } else if i > 0 && j > 0 {
                good += 1;
            }
        }
    }
    // 反例は、正の番号のものを先に
    let first = wrong.iter().find(|w| w.0 > 0 && w.1 > 0);
    if let Some((i, j, p, q)) = first {
        return Some(format!("成り立たない（偽）。反例: {a} = {i}、{b} = {j} のとき、{}", super::stray::both(*p, *q)));
    }
    if good == 0 {
        return None;
    }
    // 番号のずれた所だけ違う $\int_0^{2\pi}e^{i(m-n-7)x}dx=0\cdot\delta_{mn}$
    let shown_formula = shown_formula && {
        let (found, all, _) = super::stray::find([l, r], free, &whole, params);
        if let Some(s) = found.as_ref().filter(|s| s.at.iter().all(|a| a.1 > 0.0)) {
            return Some(format!("成り立たない（偽）。反例: {} のとき、{}", s.when(), s.values()));
        }
        all
    };
    let except = wrong.iter().min_by_key(|w| (w.0.abs() + w.1.abs(), -w.0)).map(|(i, j, p, q)| format!("{a} = {i}、{b} = {j} では、{}", super::stray::both(*p, *q)));
    Some(match (shown_formula, except) {
        (true, None) => format!("成り立つ（真）。両辺が決まるどの 整数 {a}、{b} でも（{a} ≠ {b} と {a} = {b} に分けて、文字のまま計算した）"),
        (true, Some(e)) => format!("正の整数 {a}、{b} のとき成り立つ（真）（{a} ≠ {b} と {a} = {b} に分けて、文字のまま計算した）。0 や負の番号では違うことがある: {e}"),
        (false, e) => format!("調べた {good} 組の正の番号では成り立つ（すべてで成り立つかは決められません）{}", e.map(|e| format!("。{e}")).unwrap_or_default()),
    })
}
