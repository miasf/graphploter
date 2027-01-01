//! 範囲を後ろに書いた、座標の等式・不等式の主張: $\frac1{1-x}=1+x+x^2+\cdots\ (\lvert x\rvert<1)$・$\ln x\le x-1\ (x>0)$・
//! $\sin x<x<\tan x\ (0<x<\frac\pi2)$。
//!
//! - ∞ までの和のある等式: 範囲のどの $x$ でも成り立てば「真」。外れる $x$ があれば、図のまま「恒等式としては偽」と、その $x$ を注に
//!   （範囲を書かない等式は [`super::identities`]）
//! - 関数のある不等式: 図のまま、どの $x$ でも成り立つか、外れる $x$ を注に。範囲が無い $e^x\ge1+x$ は、いつも成り立つときだけ言う
//!   （$\sin x>0$ は、領域を描くための式かもしれない）
//! - 多項式だけの不等式 $x^2<4,\ x>0$ は、連立不等式の図なので、何も言わない
//! - スライダーを使う行も何も言わない（動かすたびに調べ直さないため）

use super::Row;
use crate::parser::{Expr, Formula, Rel};
use crate::scene::Scene;
use crate::views::set_of_sets::split;

/// 式の中の、どこかで
fn any(e: &Expr, f: &dyn Fn(&Expr) -> bool) -> bool {
    let hit = std::cell::Cell::new(false);
    e.rewrite(&|x| {
        hit.set(hit.get() || f(x));
        None
    });
    hit.get()
}

fn series(e: &Expr) -> bool {
    any(e, &|x| matches!(x, Expr::Binder { op, args, .. } if op == "sum" && args.iter().any(|a| a.infinity_sign() == Some(1))) || matches!(x, Expr::Op { op, .. } if op == crate::nest::OP))
}

/// 初等関数か指数のある式か
fn curved(e: &Expr) -> bool {
    use crate::functions::Func::{Acos, Asin, Atan, Cos, Cosh, Exp, Ln, Log10, Sin, Sinh, Tan, Tanh};
    any(e, &|x| match x {
        Expr::Call(f, _) => matches!(f, Sin | Cos | Tan | Exp | Ln | Log10 | Asin | Acos | Atan | Sinh | Cosh | Tanh),
        Expr::Bin(crate::parser::BinOp::Pow, _, k) => any(k, &|v| matches!(v, Expr::Var(_))),
        _ => false,
    })
}

fn letters(f: &Formula, row: &Row) -> Vec<String> {
    let mut v = Vec::new();
    f.collect_vars(&mut v);
    v.sort();
    v.dedup();
    v.retain(|v| !crate::expand::is_defined(v) || row.params.contains_key(v));
    v
}

/// 前から n 個目までの主張と、残りの範囲
fn divided(source: &str) -> Option<(String, Vec<String>)> {
    let parts: Vec<String> = split(source, |c| c == ',').into_iter().map(|p| p.trim().to_string()).collect();
    let (first, rest) = parts.split_first()?;
    Some((first.clone(), rest.to_vec()))
}

pub(super) fn judged(row: &Row) -> Option<Scene> {
    let source = row.source;
    if source.contains(['∣', '⦃', '⇔', '⇒', '∈', '∧', '∨', '¬', '∼', ';', '≈', '≡', '≠', '@', '\'']) && !source.contains("@sum(") || !source.contains(['=', '<', '>', '≤', '≥']) || source.contains("@forall") || source.contains("@toward") {
        return None;
    }
    let (claim, range) = divided(source)?;
    // 定義の行 f(x)=…・y=…
    if range.is_empty() && !source.contains(['<', '>', '≤', '≥', '…']) {
        return None;
    }
    let names = crate::expand::names();
    let read = |t: &str| crate::parser::parse_formula(t, &names).ok();
    let Formula::Chain(c) = read(&claim)? else { return None };
    if c.rels.is_empty() || matches!(c.exprs[0], Expr::Var(_)) && c.rels == [Rel::Eq] && !series(&c.exprs[1]) || crate::expand::definition_line(&c.exprs[0]).is_some() && c.rels[0] == Rel::Eq {
        return None;
    }
    let equation = c.rels.iter().all(|r| *r == Rel::Eq);
    let whole = Formula::Chain(c.clone());
    let own = letters(&whole, row);
    let coordinates = |v: &[String]| !v.is_empty() && v.iter().all(|v| matches!(v.as_str(), "x" | "y") && !row.params.contains_key(v));
    if !coordinates(&own) || own.len() == 1 && own[0] != "x" {
        return None;
    }
    // 上の行で決めた f の f(x)≧2
    let applied = |e: &Expr| any(e, &|x| matches!(x, Expr::Apply { name, .. } if crate::expand::is_defined(name)));
    let fits = if equation { c.exprs.iter().any(series) && own == ["x"] } else { c.exprs.iter().any(|e| applied(e) || curved(e) || crate::expand::expand(e, row.params).is_ok_and(|e| curved(&e))) && !c.exprs.iter().any(series) };
    // 両側に文字のある等式だけ。数だけの側のある等式は、点を求める方程式
    let sided = c.exprs.iter().all(|e| own.iter().any(|v| e.uses_var(v)));
    if !fits || equation && !sided {
        return None;
    }
    // 範囲は、文字 x と数だけの不等式
    for r in &range {
        let f @ Formula::Chain(_) = read(r)? else { return None };
        let Formula::Chain(c) = &f else { return None };
        if c.rels.is_empty() || c.rels.contains(&Rel::Eq) || !coordinates(&letters(&f, row)) || c.exprs.iter().any(curved) {
            return None;
        }
    }
    if !equation && range.is_empty() && own.len() == 1 && !sided && !c.exprs.iter().any(applied) {
        // $\sin x\le1$ は言ってよいが、$e^x>0$ のような片側が数の式は、領域の図のまま
        return None;
    }
    let heads: String = own.iter().map(|v| format!("@forall({v}) ")).collect();
    let text = if range.is_empty() { format!("{heads}({claim})") } else { format!("{heads}(({})⇒({claim}))", range.join("∧")) };
    // ∞ までの和は、範囲を区間にして、各点の極限の道で
    let ranged = (equation && !range.is_empty()).then(|| interval(&range)).flatten().map(|i| format!("@forall(x∈{i}) ({claim})"));
    let says = crate::expand::isolated(|| {
        let mut asks = ranged.into_iter().collect::<Vec<_>>();
        asks.push(text);
        asks.iter().find_map(|t| {
            let f = read(t)?;
            let told = if equation { crate::limits_state::pointwise::judged(&f, row.params) } else { None };
            told.or_else(|| {
                crate::expand::clear_kind();
                crate::judge::statement_row(t, row.params)?.ok()?;
                crate::expand::kind_label()
            })
            .filter(|k| k.starts_with("成り立つ（真）") || k.starts_with("成り立たない（偽）"))
        })
    })?;
    let point = if own.len() == 1 { "x".to_string() } else { "x, y".to_string() };
    let on = if range.is_empty() { String::new() } else { format!("{} の", range.iter().map(|r| shown(r)).collect::<Vec<_>>().join("、")) };
    if says.starts_with("成り立つ（真）") {
        if equation {
            return Some(Scene::new(format!("成り立つ（真）。{on}どの {point} でも等しい（恒等式）")));
        }
        crate::expand::add_note(&format!("{on}どの {point} でも成り立つ（真）"));
        return None;
    }
    if range.is_empty() && !equation {
        return None;
    }
    // 片側が数で、$x$ が 1 か所だけの不等式 $2\sin x\ge1\ (0\le x\le2\pi)$ は、解く式。解は [`crate::first_sight::after`] が注に書く
    let once = |e: &Expr| {
        let count = std::cell::Cell::new(0);
        let _ = e.rewrite(&|x| {
            count.set(count.get() + usize::from(matches!(x, Expr::Var(v) if *v == own[0])));
            None
        });
        count.get() <= 1
    };
    if !equation && !sided && own.len() == 1 && c.exprs.iter().all(once) {
        return None;
    }
    let why = says.trim_start_matches("成り立たない（偽）").trim_start_matches('。').trim_start_matches("反例: ").trim();
    let why = if why.is_empty() { String::new() } else { format!(": {why}") };
    crate::expand::add_note(&format!("{}{why}。図は、成り立つ点", if equation { "恒等式としては偽" } else { "どの点でも成り立つ式としては偽" }));
    None
}

/// 範囲の見せ方
fn shown(r: &str) -> String {
    r.replace("abs(x)", "|x|").replace("<=", " ≤ ").replace(">=", " ≥ ").replace('<', " < ").replace('>', " > ").replace("pi", "π").replace("((π)/(2))", "π/2").replace("  ", " ").trim().to_string()
}

/// 範囲 1 つを区間に: `abs(x)<1`・`-1<x<=1`
fn interval(range: &[String]) -> Option<String> {
    let [r] = range else { return None };
    let t: String = r.chars().filter(|c| !c.is_whitespace()).collect();
    let t = t.replace('≤', "<=").replace('≥', ">=");
    if let Some(b) = t.strip_prefix("abs(x)<") {
        return Some(match b.strip_prefix('=') {
            Some(b) => format!("[-({b}),{b}]"),
            None => format!("(-({b}),{b})"),
        });
    }
    let (lo, hi) = t.split_once('x')?;
    if let (Some(lo), Some(hi)) = (lo.strip_suffix("<=").map(|l| (l, '[')).or_else(|| lo.strip_suffix('<').map(|l| (l, '('))), hi.strip_prefix("<=").map(|h| (h, ']')).or_else(|| hi.strip_prefix('<').map(|h| (h, ')')))) {
        return (!hi.0.contains('x')).then(|| format!("{}{},{}{}", lo.1, lo.0, hi.0, hi.1));
    }
    None
}
