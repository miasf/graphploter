//! 場とポテンシャル・曲線の上の積分・曲面の第一基本量。
//!
//! - $\exists\varphi:\mathbb R^2\to\mathbb R\ \nabla\varphi=F$: $\mathbb R^n$ の全体で滑らかな場は、回転が 0 のときだけポテンシャルを持つ（$\mathbb R^n$ は単連結）
//! - $c(t)=(\cos t,\sin t)$ の下の $\frac12\int_0^{2\pi}(x\,dy-y\,dx)$: 決めた曲線が 1 つだけなら、その曲線に沿う積分と読む
//! - $S(u,v)=(\dots)$ の下の $E=1+4u^2$: $E=S_u\cdot S_u$・$F=S_u\cdot S_v$・$G=S_v\cdot S_v$ と比べた注（[`fundamental`]。行は今までどおり $E$ の定義）

use super::{Ask, Found};
use crate::diff::{add, mul, sub};
use crate::exact::vanish::{self, Zero};
use crate::expand::Def;
use crate::functions::Func;
use crate::parser::{BinOp, Expr};

/// 実数の全体で滑らかな式か（割り算・対数・根号の無い形だけ）
fn smooth(e: &Expr) -> bool {
    match e {
        Expr::Num(_) | Expr::Const(_) | Expr::Var(_) => true,
        Expr::Neg(a) => smooth(a),
        Expr::Bin(BinOp::Add | BinOp::Sub | BinOp::Mul, a, b) => smooth(a) && smooth(b),
        Expr::Bin(BinOp::Div, a, b) => smooth(a) && matches!(**b, Expr::Num(v) if v != 0.0),
        Expr::Bin(BinOp::Pow, a, n) => match &**a {
            Expr::Const(_) => smooth(n),
            a => smooth(a) && super::integer(n).is_some_and(|n| n >= 0),
        },
        Expr::Call(Func::Sin | Func::Cos | Func::Exp | Func::Sinh | Func::Cosh | Func::Tanh | Func::Atan, v) => v.iter().all(smooth),
        _ => false,
    }
}

/// 引数つきで決めた関数の、値の組
fn mapped(name: &str) -> Option<(Vec<String>, Vec<Expr>)> {
    let defs = crate::expand::current_defs();
    let Some(Def::Function { args, body: Expr::Tuple(v) }) = defs.get(name) else { return None };
    Some((args.clone(), v.clone()))
}

fn zero(e: &Expr, ask: &Ask, names: &[String]) -> Zero {
    vanish::expr_with(e, ask.params, names).map_or(Zero::Unknown, |(t, a)| vanish::decide(&t, &a, &[], ask.params))
}

pub(super) fn potential(ask: &Ask) -> Option<Found> {
    // @mapexists(any;ℝ^(2);ℝ @grad phi =F)
    let inner = ask.source.trim().strip_prefix("@mapexists(any;")?.strip_suffix(')')?;
    let (space, rest) = inner.split_once(';')?;
    let n: usize = space.trim().strip_prefix("ℝ^(")?.strip_suffix(')')?.parse().ok().filter(|n| (2..=4).contains(n))?;
    let (_, field) = rest.trim().strip_prefix('ℝ')?.trim_start().strip_prefix("@grad")?.split_once('=')?;
    let field = field.trim();
    let (names, parts) = mapped(field).or_else(|| match crate::parser::parse_with(field, &crate::expand::names()).ok()? {
        Expr::Tuple(v) => Some((["x", "y", "z", "w"][..n].iter().map(|s| s.to_string()).collect(), v)),
        _ => None,
    })?;
    if names.len() != n || parts.len() != n {
        return None;
    }
    let parts: Vec<Expr> = parts.iter().map(|e| crate::expand::expand(e, ask.params).ok()).collect::<Option<_>>()?;
    let known = parts.iter().all(|e| {
        let mut v = Vec::new();
        e.collect_vars(&mut v);
        v.iter().all(|v| names.contains(v) || ask.params.contains_key(v))
    });
    if !known || !parts.iter().all(smooth) {
        return None;
    }
    for i in 0..n {
        for j in i + 1..n {
            let gap = sub(crate::diff::diff(&parts[j], &names[i]).ok()?, crate::diff::diff(&parts[i], &names[j]).ok()?);
            let (x, y) = (&names[i], &names[j]);
            match zero(&gap, ask, &names) {
                Zero::Always(_) => {}
                Zero::Never(at, v) => {
                    let at = if at.is_empty() { "どの点でも".to_string() } else { format!("{} で", vanish::point_text(&at)) };
                    return Found::no(format!("∇φ = {field} なら、第 {} 成分の {x} での偏微分と、第 {} 成分の {y} での偏微分が同じ（φ の 2 階の偏微分）はずですが、{at}差が {} になります", j + 1, i + 1, crate::critical::num_text(v)));
                }
                Zero::Unknown => return None,
            }
        }
    }
    Found::yes(format!("成分の偏微分がどれも入れ替えて同じ（回転が 0）で、ℝ^{n} には穴が無いので、ポテンシャル φ(p) = ∫₀¹ {field}(sp)·p ds があります"))
}

/// $P\,dx+Q\,dy$ の、座標ごとの係数の文
fn one_form(text: &str) -> Option<Vec<(String, String)>> {
    let text = text.trim();
    let text = text.strip_prefix('(').and_then(|t| t.strip_suffix(')')).filter(|t| !t.contains(['(', ')'])).unwrap_or(text);
    let (mut out, mut from) = (Vec::new(), 0);
    let bytes: Vec<(usize, char)> = text.char_indices().collect();
    let mut depth = 0;
    for (k, (at, c)) in bytes.iter().enumerate() {
        depth += i32::from(*c == '(') - i32::from(*c == ')');
        let next = bytes.get(k + 1).map(|x| x.1);
        let ended = bytes.get(k + 2).is_none_or(|x| x.1.is_whitespace() || "+-".contains(x.1));
        if depth == 0 && *c == 'd' && matches!(next, Some('x' | 'y' | 'z')) && ended {
            let own = text[from..*at].trim().trim_end_matches('*').trim();
            let own = match own {
                "" | "+" => "1".to_string(),
                "-" => "-1".to_string(),
                t => t.trim_start_matches('+').trim().to_string(),
            };
            out.push((own, next?.to_string()));
            from = at + 2;
        }
    }
    (!out.is_empty() && text[from..].trim().is_empty()).then_some(out)
}

pub(super) fn along(ask: &Ask) -> Option<Found> {
    const HEAD: &str = "@int({auto},";
    let at = ask.source.find(HEAD)?;
    if ask.source.matches(HEAD).count() != 1 {
        return None;
    }
    let close = at + "@int".len() + crate::views::set_of_sets::matching(&ask.source[at + "@int".len()..])?;
    let ends = ask.source[at + HEAD.len()..close].trim();
    let rest = &ask.source[close + 1..];
    let gap = rest.len() - rest.trim_start().len();
    let stop = crate::views::set_of_sets::matching(rest.trim_start())?;
    let form = one_form(&rest[gap + 1..gap + stop])?;
    // 1 変数の、平面か空間の曲線が 1 つだけ
    let defs = crate::expand::current_defs();
    let curves: Vec<(String, String, Vec<Expr>)> = crate::expand::names()
        .into_iter()
        .filter_map(|n| match defs.get(&n) {
            Some(Def::Function { args, body: Expr::Tuple(v) }) if args.len() == 1 && (2..=3).contains(&v.len()) => Some((n, args[0].clone(), v.clone())),
            _ => None,
        })
        .collect();
    let [(name, t, point)] = curves.as_slice() else { return None };
    let names = crate::expand::names();
    let axis = |v: &str| ["x", "y", "z"].iter().position(|a| *a == v).filter(|k| *k < point.len());
    let mut total = Expr::Num(0.0);
    for (c, v) in form {
        let c = crate::parser::parse_with(&c, &names).ok()?.substitute(&|n: &str| axis(n).map(|k| point[k].clone()));
        total = add(total, mul(c, crate::diff::diff(&crate::expand::expand(&point[axis(&v)?], ask.params).ok()?, t).ok()?));
    }
    let text = format!("{}@int({t},{ends})(1){}", &ask.source[..at], &rest[gap + stop + 1..]);
    let f = crate::parser::parse_formula(&text, &names).ok()?;
    let f = f.rewrite_exprs(&|e| {
        Some(e.rewrite(&|x| match x {
            Expr::Binder { op, var, args, body } if op == "int" && var == t && **body == Expr::Num(1.0) => Some(Expr::Binder { op: op.clone(), var: var.clone(), args: args.clone(), body: Box::new(total.clone()) }),
            _ => None,
        }))
    });
    let truth = crate::belongs::holds(&f, ask.params).or_else(|| crate::judge::known(&f, ask.params).map(|k| k.0))?;
    let name = crate::expand::screen_name(name);
    Some(Found { truth, why: format!("曲線 {name}({t}) に沿う積分と読みました（座標に {name}({t}) の成分を入れました）") })
}

/// 第一基本量の注
pub(super) fn fundamental(source: &str, params: &crate::eval::Params) -> Option<String> {
    let (name, right) = source.split_once('=').filter(|(_, r)| !r.contains('='))?;
    let (i, j) = match name.trim() {
        "E" => (0, 0),
        "F" => (0, 1),
        "G" => (1, 1),
        _ => return None,
    };
    let defs = crate::expand::current_defs();
    let surfaces: Vec<(String, Vec<String>, Vec<Expr>)> = crate::expand::names()
        .into_iter()
        .filter_map(|n| match defs.get(&n) {
            Some(Def::Function { args, body: Expr::Tuple(v) }) if args.len() == 2 && v.len() == 3 => Some((n, args.clone(), v.clone())),
            _ => None,
        })
        .collect();
    let [(own, args, point)] = surfaces.as_slice() else { return None };
    let right = crate::parser::parse_with(right.trim(), &crate::expand::names()).ok()?;
    let mut used = Vec::new();
    right.collect_vars(&mut used);
    if used.iter().any(|v| !args.contains(v) && !params.contains_key(v)) {
        return None;
    }
    let slope = |k: usize| point.iter().map(|e| crate::diff::diff(&crate::expand::expand(e, params).ok()?, &args[k]).ok()).collect::<Option<Vec<_>>>();
    let value = slope(i)?.into_iter().zip(slope(j)?).map(|(a, b)| mul(a, b)).reduce(add)?;
    let (u, v) = (&args[i], &args[j]);
    let told = format!("曲面 {own} の第一基本量 {} = {own}_{u}·{own}_{v} と読むと", name.trim());
    let ask = Ask { source, formula: None, params };
    match zero(&sub(value, right), &ask, args) {
        Zero::Always(_) => Some(format!("{told}、成り立つ（真）")),
        Zero::Never(at, _) => Some(format!("{told}、成り立たない（偽）{}", if at.is_empty() { String::new() } else { format!("。反例: {}", vanish::point_text(&at)) })),
        _ => None,
    }
}

/// $X\sim U(0,1)$・$Y\sim U(0,1)$（独立）の下の $P(X^2+Y^2<1)=\frac\pi4$ の注: 領域の面積を正確に求めて比べる
pub(super) fn chance(source: &str, params: &crate::eval::Params) -> Option<String> {
    use crate::parser::Rel;
    const HEAD: &str = "@prob(@cases(1,";
    let rest = source.trim().strip_prefix(HEAD)?;
    let (cond, right) = rest.split_once(";0))")?;
    let right = right.trim().strip_prefix('=').filter(|r| !r.contains('='))?;
    // 一様分布の乱数と、上の端（下の端は 0）
    let uniform: Vec<(String, f64)> = super::lines()
        .iter()
        .filter_map(|l| {
            let (n, law) = l.split_once('∼')?;
            let ends = law.trim().strip_prefix("U(0,")?.strip_suffix(')')?;
            Some((n.trim().to_string(), ends.trim().parse().ok()?))
        })
        .collect();
    let names: Vec<String> = uniform.iter().map(|u| u.0.clone()).collect();
    let crate::parser::Formula::Chain(c) = crate::parser::parse_formula(cond, &[]).ok()? else { return None };
    // 乱数の名前は式として読めないので、ふつうの文字 x・y に
    let plain = |e: &Expr| e.substitute(&|v: &str| names.iter().position(|n| n == v).filter(|k| *k < 2).map(|k| Expr::Var(["x", "y"][k].into())));
    let exprs: Vec<Expr> = c.exprs.iter().map(plain).collect();
    let ([l, r], [rel]) = (exprs.as_slice(), c.rels.as_slice()) else { return None };
    let names = if names.len() == 2 && names[0] != names[1] { vec!["x".to_string(), "y".to_string()] } else { return None };
    let (small, big) = match rel {
        Rel::Lt | Rel::Le => (l, r),
        Rel::Gt | Rel::Ge => (r, l),
        Rel::Eq => return None,
    };
    let mut used = Vec::new();
    small.collect_vars(&mut used);
    big.collect_vars(&mut used);
    if used.len() != 2 || !used.iter().all(|v| names.contains(v)) {
        return None;
    }
    // 0 以上の係数の多項式 ≤ 数 で、長方形の上と右の辺には届かないこと
    let p = crate::judge::polynomial_of(&sub(small.clone(), big.clone()), &names)?;
    let rising = p.t.iter().all(|(m, c)| m.iter().all(|k| *k == 0) || crate::exact::num::sign(c) > 0);
    let inside = (0..2).all(|k| super::value_at(&sub(small.clone(), big.clone()), &[(&names[k], uniform[k].1), (&names[1 - k], 0.0)], params).is_some_and(|v| v >= 0.0));
    if !rising || !inside {
        return None;
    }
    use crate::exact::term::{pow, Term};
    let conds = vec![vanish::expr_with(&sub(big.clone(), small.clone()), params, &names).ok()?.0, Term::Sym(names[0].clone()), Term::Sym(names[1].clone())];
    let (area, _) = crate::exact::with_work_limit(1_000_000, || crate::exact::dirichlet::region(&Term::int(1), &names, &conds));
    let whole = crate::exact::num::rat_of_literal(uniform[0].1 * uniform[1].1)?;
    let p = crate::exact::term::mul(vec![area?, pow(Term::Num(whole), Term::int(-1))]);
    let value = crate::judge::closed::expr(&p)?;
    let right = crate::parser::parse_with(right.trim(), &crate::expand::names()).ok()?;
    let told = "独立な一様分布なので、確率は領域の面積の比";
    match crate::belongs::equal(&value, &right, params)? {
        true => Some(format!("{told}で、正確に等しい: 成り立つ（真）")),
        false => Some(format!("{told}で {}: 成り立たない（偽）", crate::critical::num_text(super::value_at(&value, &[], params)?))),
    }
}
