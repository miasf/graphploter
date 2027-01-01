//! 文字の残る式で決めた数列 $a_n=a+(n-1)d$・$a_n=ar^{n-1}$ を、もう一度左辺に書いた行 $2a_{n+1}=a_n+a_{n+2}$・
//! $S_n=\frac n2(2a+(n-1)d)$（前の行は $S_n=\sum_{k=1}^na_k$）。
//!
//! $a$・$d$ の値が決まっていないので、項の数は比べられない。前の行の式で開いて、どの番号・どの値でも等しいかを文として判定する。
//! 累乗の底・分母の文字は、その式に値のある所（分母が 0 でない）だけを動かす

use std::cell::RefCell;

use crate::eval::Params;
use crate::parser::{BinOp, Chain, Expr, Formula, Rel, SetE};

/// 分母のうち、文字のあるもの
pub(crate) fn denominators(e: &Expr) -> Vec<Expr> {
    let out = RefCell::new(Vec::new());
    let _ = e.rewrite(&|x| {
        if let Expr::Bin(BinOp::Div, _, d) = x {
            let mut v = Vec::new();
            d.collect_vars(&mut v);
            if !v.is_empty() && !out.borrow().contains(&**d) {
                out.borrow_mut().push((**d).clone());
            }
        }
        None
    });
    out.into_inner()
}

/// 番号の文字の累乗の底に使う文字
fn bases(e: &Expr, n: &str, out: &RefCell<Vec<String>>) {
    let _ = e.rewrite(&|x| {
        if let Expr::Bin(BinOp::Pow, b, k) = x {
            if k.uses_var(n) {
                b.collect_vars(&mut out.borrow_mut());
            }
        }
        None
    });
}

/// 数列を決めた行そのもの `a_(n)=a_(n-1)+d` か（ほかに先に決めた行が無い。番号のずれはそろえて比べる）
pub(crate) fn defining(lhs: &Expr, rhs: &Expr) -> bool {
    let Expr::Index { name, index } = lhs else { return false };
    let defs = crate::expand::current_defs();
    let Some((n, shift, body)) = defs.seq(name).and_then(|s| s.first_rule()) else { return false };
    let mut own = Vec::new();
    index.collect_vars(&mut own);
    let [var] = own.as_slice() else { return false };
    let Some((1, d)) = crate::judge::index_form(index, var) else { return false };
    // 先の行の n に、この行の番号 var + (d − shift) を入れる
    let at = crate::diff::sub(Expr::Var(var.clone()), Expr::Num((shift - d) as f64));
    body == rhs || crate::textbook::number_names::alike(&body.substitute(&|v| (v == n).then(|| at.clone())), rhs)
}

/// 行の答えの文。文字の残らない数列・読めない行は None
pub(crate) fn said(head: &crate::expand::SequenceHead, lhs: &Expr, rhs: &Expr, params: &Params) -> Option<String> {
    let (var, _) = crate::expand::sequence_twice(head, rhs)?;
    let (mut l, mut r) = (crate::judge::opened_terms(lhs), crate::judge::opened_terms(rhs));
    if defining(lhs, rhs) {
        return None;
    }
    // $g\in G$ の文字は、積の順を替えられないことがある
    {
        let mut used = Vec::new();
        [&l, &r].into_iter().for_each(|e| e.collect_vars(&mut used));
        if crate::textbook::sequence_letters::elements(&crate::expand::current_defs().views.lines(), &|m| used.contains(m)) {
            return None;
        }
    }
    // 1 階の漸化式 a_{n+1} = r a_n なら、番号の小さい項に戻してから
    {
        let defs = crate::expand::current_defs();
        if let Some((n, shift, body)) = defs.seq(&head.name).and_then(|s| s.first_rule()) {
            l = crate::textbook::indexed_claims::lowered(&l, &head.name, n, shift, body);
            r = crate::textbook::indexed_claims::lowered(&r, &head.name, n, shift, body);
        }
    }
    let same = |e: &Expr| {
        use crate::textbook::chance::poly::{read, Frac, Poly};
        // 残った項 a_n は、どの値でもよい 1 つの文字
        let e = e.rewrite(&|x| if let Expr::Index { name, index } = x { Some(Expr::Var(format!("{name}ʺ{index:?}"))) } else { None });
        read(&e, &|n| (!params.contains_key(n)).then(|| Frac::of(Poly::var(n))))
    };
    if let (Some(p), Some(q)) = (same(&l), same(&r)) {
        let free = [&l, &r].iter().any(|e| {
            let mut v = Vec::new();
            e.collect_vars(&mut v);
            v.iter().any(|n| *n != var && !params.contains_key(n))
        });
        if free && p.same(&q) == Some(true) {
            return Some(format!("前の行の {}_n で、どの番号でも成り立つ（真）", crate::expand::screen_name(&head.name)));
        }
    }
    let mut letters = Vec::new();
    [&l, &r].into_iter().for_each(|e| e.collect_vars(&mut letters));
    letters.sort();
    letters.dedup();
    letters.retain(|n| *n != var && !params.contains_key(n) && !crate::expand::is_defined(n));
    let plain = |n: &String| (n.len() == 1 && n.starts_with(|c: char| c.is_ascii_lowercase()) && !matches!(n.as_str(), "x" | "y" | "z")) || ["alpha", "beta", "gamma", "lambda", "mu", "theta", "omega"].contains(&n.as_str());
    if letters.is_empty() || letters.len() > 4 || !letters.iter().all(plain) {
        return None;
    }
    let name = format!("{}_n", crate::expand::screen_name(&head.name));
    // 式の計算だけで同じになれば
    let all: Vec<String> = letters.iter().cloned().chain([var.clone()]).collect();
    if crate::expand::isolated(|| super::letters::proved(&l, &r, &all, std::slice::from_ref(&var), params)) {
        return Some(format!("前の行の {name} で、どの番号でも成り立つ（真）"));
    }
    let under = RefCell::new(Vec::new());
    [&l, &r].into_iter().for_each(|e| bases(e, &var, &under));
    let under = under.into_inner();
    let positive = SetE::Interval { lo: Expr::Num(0.0), hi: crate::parser::parse("∞").ok()?, lo_open: true, hi_open: true };
    let mut claim = Formula::Chain(Chain { exprs: vec![lhs.clone(), rhs.clone()], rels: vec![Rel::Eq], pos: vec![0; 2] });
    let mut given: Vec<Formula> = [lhs, rhs, &l, &r].into_iter().flat_map(denominators).map(|d| Formula::Ne(d, Expr::Num(0.0))).collect();
    given.dedup();
    if !given.is_empty() {
        let given = if given.len() == 1 { given.remove(0) } else { Formula::And(given) };
        claim = Formula::Implies(Box::new(given), Box::new(claim));
    }
    for n in letters.iter().rev() {
        let range = if under.contains(n) { positive.clone() } else { SetE::Numbers('ℝ') };
        claim = Formula::Quant { exists: false, var: n.clone(), range: Some(Box::new(range)), body: Box::new(claim) };
    }
    let all = Formula::Quant { exists: false, var: var.clone(), range: Some(Box::new(SetE::Numbers('ℕ'))), body: Box::new(claim) };
    Some(match crate::expand::isolated(|| crate::judge::known(&all, params)) {
        Some((true, _)) => format!("前の行の {name} で、どの番号でも成り立つ（真）"),
        Some((false, at)) => {
            let at: Vec<String> = at.iter().map(|(n, v)| format!("{} {v}", crate::expand::screen_name(n))).collect();
            format!("前の行の {name} では成り立たない（偽）{}。ほかの行の {name} には、前の行を使います", if at.is_empty() { String::new() } else { format!("（反例: {}）", at.join("、")) })
        }
        None => format!("前の行の {name} で成り立つかは、この方法では決められません"),
    })
}
