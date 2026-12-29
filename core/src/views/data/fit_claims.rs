//! 当てはめた式の等式 $\operatorname{fit}(P,ax+b)=\frac{15}{56}x+\frac{83}{20}$ の真偽を、正規方程式を分数で解いて決める。
//!
//! 決める文字がどれも 1 次の式（直線・放物線・$ae^x+b$ でない、値が分数になる式）だけ。右辺が入れる値の文字の式なら、
//! どの $x$ でも等しいかの文（恒等式）にする

use super::*;
use crate::exact::num::Rat;
use crate::judge::literal;
use crate::parser::{Chain, Formula as Text, Rel};

/// 決めた文字と値・決まった値を入れた式・入れる値の文字
struct Exact {
    values: Vec<(String, Rat)>,
    body: Expr,
    inputs: Vec<String>,
}

fn solved(x: &mut Expander, args: &[Expr]) -> Option<Exact> {
    let (p, e, []) = fit_args(args).ok()? else { return None };
    let d = data(x, p).ok()?;
    let f = Formula::new(x, &d, e).ok()?;
    let n = f.unknowns.len();
    if n == 0 || f.linear.len() != n || f.inputs.iter().any(|i| i.starts_with('#')) {
        return None;
    }
    let params = x.params;
    let number = |v: f64| literal::exact(v).filter(|_| !crate::belongs::is_rounded(v));
    // 決める文字ごとの式と、文字の無い所
    let mut columns: Vec<Expr> = f.unknowns.iter().map(|u| diff(&f.body, u).ok()).collect::<Option<_>>()?;
    let rest = f.body.substitute(&|v: &str| f.unknowns.iter().any(|u| u == v).then(|| num(0.0)));
    columns.push(rest);
    let mut rows: Vec<Vec<Rat>> = Vec::new();
    let mut want: Vec<Rat> = Vec::new();
    for q in &d.points {
        let at: Vec<Rat> = q.iter().map(|v| number(*v)).collect::<Option<_>>()?;
        let put = |e: &Expr| e.substitute(&|v: &str| f.inputs.iter().position(|i| i == v).map(|k| literal::written(&at[k])));
        let mut row: Vec<Rat> = columns.iter().map(|c| crate::judge::fraction_of(&put(c), params)).collect::<Option<_>>()?;
        want.push(at.last()? - &row.pop()?);
        rows.push(row);
    }
    let dot = |a: &dyn Fn(usize) -> Rat, b: &dyn Fn(usize) -> Rat| (0..rows.len()).fold(Rat::ZERO, |s, i| s + a(i) * b(i));
    let square: Vec<Vec<Rat>> = (0..n).map(|j| (0..n).map(|k| dot(&|i| rows[i][j].clone(), &|i| rows[i][k].clone())).collect()).collect();
    let right: Vec<Rat> = (0..n).map(|j| dot(&|i| rows[i][j].clone(), &|i| want[i].clone())).collect();
    let back = crate::views::random::inverse(&square)?;
    let found: Vec<Rat> = back.iter().map(|r| r.iter().zip(&right).fold(Rat::ZERO, |s, (a, b)| s + a * b)).collect();
    let body = f.body.substitute(&|v: &str| f.unknowns.iter().position(|u| u == v).map(|k| literal::written(&found[k])));
    Some(Exact { values: f.unknowns.iter().cloned().zip(found).collect(), body, inputs: f.inputs })
}

/// 行の全体が、当てはめと式の等式 1 つなら
pub(super) fn row(row: &Row) -> Option<Shaped> {
    if !row.source.contains("{fit}") {
        return None;
    }
    let Ok(chains) = crate::parser::parse_system_with(row.source, &crate::expand::names()) else { return None };
    let [c] = chains.as_slice() else { return None };
    let ([a, b], [Rel::Eq]) = (c.exprs.as_slice(), c.rels.as_slice()) else { return None };
    let command = |e: &Expr| if let Expr::Op { op, args } = e { (op == "fit").then(|| args.clone()) } else { None };
    let (args, other) = match (command(a), command(b)) {
        (Some(v), None) => (v, b),
        (None, Some(v)) => (v, a),
        _ => return None,
    };
    // y = fit(…)・f(x) = fit(…) は、曲線・定義
    let mut letters = Vec::new();
    other.collect_vars(&mut letters);
    if matches!(other, Expr::Var(_) | Expr::Apply { .. }) || letters.is_empty() {
        return None;
    }
    let defs = current_defs();
    let mut x = Expander::new(&defs, row.params);
    let f = crate::expand::isolated(|| solved(&mut x, &args))?;
    if letters.iter().any(|v| !f.inputs.contains(v) && !row.params.contains_key(v)) || !letters.iter().any(|v| f.inputs.contains(v)) {
        return None;
    }
    let same = Text::Chain(Chain { exprs: vec![f.body, other.clone()], rels: vec![Rel::Eq], pos: vec![0; 2] });
    let all = f.inputs.iter().rev().fold(same, |body, v| Text::Quant { exists: false, var: v.clone(), range: Some(Box::new(SetE::Numbers('ℝ'))), body: Box::new(body) });
    let (truth, at) = crate::judge::known(&all, row.params)?;
    let mut used: Vec<String> = letters.into_iter().filter(|v| row.params.contains_key(v)).collect();
    used.dedup();
    crate::expand::note_params(&used);
    let shown = at.iter().map(|(n, v)| format!("{} {v}", name_text(n))).collect::<Vec<_>>().join("、");
    let mut s = Scene::new(match truth {
        true => format!("成り立つ（真）。どの {} でも等しい", f.inputs.join(", ")),
        false if shown.is_empty() => "成り立たない（偽）".to_string(),
        false => format!("成り立たない（偽）。反例: {shown}"),
    });
    let fraction = |v: &Rat| if v.denominator().to_string() == "1" { v.numerator().to_string() } else { format!("{}/{}", v.numerator(), v.denominator()) };
    s.note(format!("当てはめで決まる値（分数の計算）: {}", f.values.iter().map(|(n, v)| format!("{} = {}", name_text(n), fraction(v).replace('-', "−"))).collect::<Vec<_>>().join("、")));
    Some(Shaped::Scene(s))
}
