//! 不定積分の等式の真偽: $\int f\,dx=F+C$・$\{F\mid F'=f\}=\int f\,dx$・$\frac{x^2}2+3\in\int x\,dx$。
//!
//! 右辺を微分して中身と比べる所は [`crate::discrete::letters::antiderivative`]。ここで足すのは、微分だけでは分からないこと:
//! 右辺が定義域の区間の**途中で跳んでいれば**、跳ぶ点で微分できないので偽（$\int2x\,dx$ と、$x>0$ で $x^2+1$・$x\le0$ で $x^2$ の関数）。
//! 定義域が分かれている所（$\int\frac1x\,dx$ の $x=0$）では、左右で違う定数を足してよい

use super::domain::{self, Domain};
use super::named;
use super::read::{terms, Ctx};
use crate::discrete::letters;
use crate::eval::Params;
use crate::generic::Scan;
use crate::parser::{Expr, Tok};
use crate::views::{Row, Settings};

#[derive(Debug, Clone)]
pub(super) enum Right {
    /// 式。2 つ目は、集合の書き方（∈・`{F∣…}`）で書いてあり、x の方程式とは読まない行か
    Text(String, bool),
    /// もう 1 つの不定積分（文字・中身）
    Family(String, String),
    /// 1 つの定数だけを足した関数の集合 $\{G(x)+C\mid C\in\mathbb R\}$ の $G(x)+C$
    Shifts(String),
}

/// 右辺の、積む文字によらない決めていない関数 $C(y)$ を、文字 $C$ に
pub(super) fn constant_functions(text: &str, var: &str, ctx: &Ctx) -> String {
    let Some(s) = Scan::new(text) else { return text.into() };
    let mut out = String::new();
    let mut at = 0;
    for k in 0..s.len_tokens() {
        let (Some(Tok::Var(n)), Some(Tok::LParen)) = (s.tok(k), s.tok(k + 1)) else { continue };
        let Some(close) = s.close(k + 1).filter(|_| ctx.constant(n)) else { continue };
        let args = s.arguments(k + 1, close);
        let letter = |a: &String| Scan::new(a).is_some_and(|s| s.len_tokens() == 1 && s.names().iter().all(|v| v != var)) && !a.is_empty();
        if s.start(k) >= at && args.iter().all(letter) {
            out.push_str(&s.chars(at, s.end(k)));
            at = s.end(close);
        }
    }
    out.push_str(&s.chars(at, s.len()));
    out
}

/// 名前だけで書いた関数 f を f(x) に
pub(super) fn called(text: &str, var: &str, ctx: &Ctx) -> String {
    let name = crate::views::unwritten(text.trim());
    if crate::views::written(&name) == text.trim() && ctx.function(&name) { format!("{}({})", text.trim(), crate::views::written(var)) } else { text.into() }
}

/// 和の中の、決めていない定数の文字だけの項を外した式
pub(super) fn without_constants(text: &str, ctx: &Ctx) -> String {
    let Some(list) = terms(text) else { return text.into() };
    let free = |t: &str| Scan::new(t).is_some_and(|s| s.len_tokens() == 1 && s.names().iter().any(|n| ctx.constant(n)));
    let kept: Vec<String> = list.iter().filter(|(_, t)| !free(t)).map(|(neg, t)| format!("{}({t})", if *neg { "-" } else { "+" })).collect();
    if kept.is_empty() { "0".into() } else { kept.concat().trim_start_matches('+').to_string() }
}

const HOLDS: &str = "成り立つ（真）";
const FAILS: &str = "成り立たない（偽）";

/// $\int2xe^{x^2}dx=\int e^u\,du$ は、u と x の関係が書いてないので決められない
fn substituted(x: &str, right: &Right) -> String {
    let u = if let Right::Family(v, _) = right { crate::expand::screen_name(v) } else { x.into() };
    format!("決められません。右辺は別の文字 {u} での積分です。{u} を {x} の式に戻すと、真か偽かが分かります")
}

/// 置換積分 $\int f(g(x))g'(x)\,dx=\int f(u)\,du$: 左の関数の中 $g(x)$ が 1 通りで、右の関数の中が u だけなら、$u=g(x)$ と決まる。
/// 右の中身に $u=g(x)$ を入れて $g'(x)$ を掛けたものと、左の中身を比べた真偽と、$g(x)$
fn replaced(body: &str, inside: &str, u: &str, var: &str, names: &[String], params: &Params) -> Option<(bool, String)> {
    let values = |t: &str| -> Option<Vec<String>> {
        let s = Scan::new(t)?;
        let mut out: Vec<String> = Vec::new();
        for k in 0..s.len_tokens() {
            // 外側の関数だけ（f(g(x)) の g(x) は数えない）
            let covered = |k: usize| (0..k).any(|j| matches!(s.tok(j), Some(Tok::Var(n)) if names.contains(n)) && s.tok(s.after_primes(j)) == Some(&Tok::LParen) && s.close(s.after_primes(j)).is_some_and(|e| k < e));
            if !matches!(s.tok(k), Some(Tok::Var(n)) if names.contains(n)) || covered(k) {
                continue;
            }
            let open = s.after_primes(k);
            let arg = s.chars(s.end(open), s.start(s.close(open)?)).trim().to_string();
            if !out.contains(&arg) {
                out.push(arg);
            }
        }
        Some(out)
    };
    if values(inside)? != [u.to_string()] {
        return None;
    }
    // ∫f(g(x))g'(x)dx の g'(x) は、f(g(x)) の中の関数の導関数
    let all = values(body)?;
    let inner = all.iter().filter(|a| a.as_str() != var).collect::<Vec<_>>();
    let g = match (inner.as_slice(), all.as_slice()) {
        ([g], _) => (*g).clone(),
        ([], [g]) => g.clone(),
        _ => return None,
    };
    let right = format!("({})*(@diff({}) ({g}))", crate::basis::replaced(inside, u, &format!("({g})"))?, crate::views::written(var));
    super::formal::same(body, &right, var, names, params).map(|t| (t, g))
}

/// 等式の答え（この道で決めないなら None）
pub(super) fn judged(row: &Row, var: &str, body: &str, right: &Right) -> Option<String> {
    let x = crate::expand::screen_name(var);
    let text = match right {
        Right::Text(t, _) | Right::Family(_, t) | Right::Shifts(t) => t.as_str(),
    };
    let names = super::formal::unknown(&format!("{body}+({text})"), row.params);
    if !names.is_empty() {
        let shown = names.iter().map(|n| crate::expand::screen_name(n)).collect::<Vec<_>>().join("・");
        if let Right::Family(v, b) = right {
            if let Some((truth, g)) = (v != var).then(|| replaced(body, b, &crate::views::written(v), &crate::views::written(var), &names, row.params)).flatten() {
                let g = crate::derivatives::shown_text(&g).unwrap_or(g);
                let u = crate::expand::screen_name(v);
                return Some(if truth { format!("{HOLDS}。{u} = {g} と置いた置換積分（どの関数 {shown} でも）") } else { format!("{FAILS}。{u} = {g} と置いても、左右の被積分関数が同じになりません") });
            }
        }
        let answer = match right {
            Right::Family(v, b) => super::formal::same(body, &if v == var { b.clone() } else { super::read::renamed(b, v, var) }, var, &names, row.params),
            _ => super::formal::holds(body, text, var, &names, row.params),
        };
        return Some(match answer {
            Some(false) if matches!(right, Right::Family(v, _) if v != var) => substituted(&x, right),
            Some(true) => format!("{HOLDS}。どの関数 {shown} でも、右辺を {x} で微分すると、被積分関数と同じ（微分できて、式に値のある所で）"),
            Some(false) => format!("{FAILS}。どの {shown} でも成り立つ等式ではありません（右辺を {x} で微分しても、被積分関数と同じ式になりません）"),
            None => format!("決められません。関数 {shown} を決めた行（{}({x}) = …）を足すと、真か偽かが分かります", crate::expand::screen_name(&names[0])),
        });
    }
    match right {
        Right::Family(v, b) => {
            let b = if v == var { b.clone() } else { super::read::renamed(b, v, var) };
            let (p, q) = (named::parsed(body)?, named::parsed(&b)?);
            let mut free = vec![var.to_string()];
            p.collect_vars(&mut free);
            q.collect_vars(&mut free);
            free.retain(|n| !row.params.contains_key(n) && !crate::expand::is_defined(n));
            // 定義域が違えば、関数の集合も違う
            let (d, e) = (domain::of(&p, var, row.params), domain::of(&q, var, row.params));
            let apart = matches!((&d, &e), (Some(a), Some(b)) if !(a.within(b) && b.within(a)));
            if letters::proved(&p, &q, &free, &[], row.params) {
                return Some(if apart { format!("{FAILS}。被積分関数の式は同じでも、値を持つ {x} の範囲が違うので、関数の集合も違います") } else { format!("{HOLDS}。どちらも、微分すると同じ関数になる関数の集合です（被積分関数どうしが、どの {x} でも等しい）") });
            }
            for k in 0..16 {
                let mut params = row.params.clone();
                let at = |i: usize| [0.7, -0.4, 1.3, 2.1, -1.6, 0.25, 3.2, -2.7][(k + 3 * i) % 8] + 0.05 * (k / 8) as f64;
                free.iter().enumerate().for_each(|(i, n)| {
                    params.insert(n.clone(), num_complex::Complex64::new(at(i), 0.0));
                });
                let (Some(a), Some(b)) = (letters::number(&p, &params), letters::number(&q, &params)) else { continue };
                if (a.0 - b.0).abs() > if a.1 || b.1 { 1e-4 } else { 1e-8 } * a.0.abs().max(b.0.abs()).max(1.0) {
                    if v != var {
                        return Some(substituted(&x, right));
                    }
                    return Some(format!("{FAILS}。被積分関数が違います（{x} = {} のとき、左 {}・右 {}）", crate::discrete::shown(at(0)), crate::discrete::shown(a.0), crate::discrete::shown(b.0)));
                }
            }
            Some(format!("被積分関数が同じかを、式のまま決められません（調べた {x} の値では同じでした）"))
        }
        // 定義域が分かれていれば、区間ごとに別の定数の関数が、左にだけ入る
        Right::Shifts(text) => {
            let source = format!("@int({})({body})={text}", crate::views::written(var));
            let kind = judged(&Row { source: &source, ..*row }, var, body, &Right::Text(text.clone(), true))?;
            let split = named::parsed(body).and_then(|e| domain::of(&e, var, row.params)).is_some_and(|d| d.note(&x).is_some());
            Some(if kind.starts_with(HOLDS) && split { format!("{FAILS}。右の集合は、全部の区間で同じ C の関数だけです。左には、区間ごとに別の定数を足した関数も入ります") } else { kind })
        }
        Right::Text(text, _) if text.trim_start().starts_with("@cases(") => branches(row, var, body, text),
        Right::Text(text, sure) => {
            let line = Settings::parse("line=true");
            let own = Row { settings: if *sure { &line } else { row.settings }, ..*row };
            let kind = letters::antiderivative(&own)?;
            if !kind.starts_with(HOLDS) && !kind.starts_with("調べた") {
                return Some(kind);
            }
            let (e, r) = (named::parsed(body)?, named::parsed(text)?);
            let kind = if kind.starts_with(HOLDS) {
                kind
            } else {
                let mut free = vec![var.to_string()];
                e.collect_vars(&mut free);
                r.collect_vars(&mut free);
                free.retain(|n| !row.params.contains_key(n) && !crate::expand::is_defined(n));
                if by_signs(&e, &r, var, &free, row.params, None) { format!("{HOLDS}。右辺を {x} で微分すると、被積分関数と同じ（絶対値の中の符号で場合を分けて確かめました）") } else { kind }
            };
            if let Some((p, f, s)) = mismatch(&e, &r, var, row.params) {
                return Some(differs(&x, p, f, s));
            }
            match jumps(body, &e, &r, var, row.params) {
                Checked::Jump(a, b, p, q) => Some(format!("{FAILS}。{}", leap(&x, a, b, p, q))),
                Checked::Apart(note) => Some(format!("{kind}。{note}")),
                Checked::Fine => Some(kind),
            }
        }
    }
}

/// ≠・∉ の行の答え
pub(super) fn denied(kind: String) -> String {
    match (kind.strip_prefix(HOLDS), kind.strip_prefix(FAILS)) {
        (Some(why), _) => format!("{FAILS}{why}"),
        (_, Some(why)) => format!("{HOLDS}{why}"),
        _ => kind,
    }
}

enum Checked {
    Fine,
    /// 同じ区間の中の 2 点と、そこでの定数
    Jump(f64, f64, f64, f64),
    /// 区間ごとに定数が違う・右辺に値のない区間がある
    Apart(String),
}

/// 右辺 − 原始関数が、定義域の区間ごとに定数か
fn jumps(text_of: &str, body: &Expr, right: &Expr, var: &str, params: &Params) -> Checked {
    let Some(d) = domain::of(body, var, params) else { return Checked::Fine };
    // 決めていない文字（C・ほかの座標）は、動かない値に
    let mut fixed = params.clone();
    let mut names = Vec::new();
    body.collect_vars(&mut names);
    right.collect_vars(&mut names);
    for (k, n) in names.iter().filter(|n| *n != var && !params.contains_key(*n) && !crate::expand::is_defined(n)).enumerate() {
        fixed.insert(n.clone(), num_complex::Complex64::new(0.37 + 0.29 * k as f64, 0.0));
    }
    let base = named::base(var, text_of, params);
    let primitive = base.term.as_ref().and_then(|_| named::parsed(&base.text));
    // 右辺に出る数（場合分けの切れ目になりうる）の両側も見る
    let mut near: Vec<f64> = Vec::new();
    numbers(right, &mut near);
    let at = |e: &Expr, x: f64| {
        let mut p = fixed.clone();
        p.insert(var.to_string(), num_complex::Complex64::new(x, 0.0));
        letters::number(e, &p).map(|v| v.0)
    };
    let mut told = Vec::new();
    let words = d.words(&crate::expand::screen_name(var));
    let spans = d.shown(-12.0, 12.0);
    let several = spans.len() > 1;
    let mut missing = false;
    for (k, (lo, hi)) in spans.into_iter().enumerate() {
        let mut xs: Vec<f64> = (0..23).map(|j| lo + (hi - lo) * (j as f64 + 0.417) / 23.0).collect();
        xs.extend(near.iter().flat_map(|v| [v - 0.013, v + 0.013]));
        xs.retain(|x| lo < *x && *x < hi);
        xs.sort_by(f64::total_cmp);
        // 差の増え方を、原始関数（式が無ければ、中身を積み上げた値。端のそばは粗いので見ない）と比べる
        let mut constant: Option<(f64, f64)> = None;
        let mut sum = 0.0;
        // e^{x²} の x=−12 での値 e^{144} では、足した定数が丸めで消えるので、値の小さい所だけで比べる
        const LARGE: f64 = 1e6;
        let mut seen = false;
        let exact = primitive.is_some();
        if !exact {
            xs.retain(|x| x - lo > 0.05 * (hi - lo) && hi - x > 0.05 * (hi - lo));
        }
        for w in 0..xs.len() {
            let x = xs[w];
            if let Some(p) = &primitive {
                let Some(v) = at(p, x) else { continue };
                sum = v;
            } else if w > 0 {
                let Some(step) = gauss(&|t| at(body, t), xs[w - 1], x) else {
                    constant = None;
                    continue;
                };
                sum += step;
            }
            let Some(v) = at(right, x) else { continue };
            seen = true;
            if v.abs() + sum.abs() > LARGE {
                if !exact {
                    (constant, sum) = (None, 0.0);
                }
                continue;
            }
            let c = v - sum;
            match constant {
                Some((a, p)) if (c - p).abs() > if exact { 1e-7 } else { 1e-3 } * (1.0 + v.abs() + sum.abs()) => return Checked::Jump(a, x, 0.0, c - p),
                Some(_) => {}
                None => constant = Some((x, c)),
            }
        }
        seen |= constant.is_some();
        missing |= !seen;
        if seen {
            told.extend(words.get(k).cloned());
        }
    }
    if several && missing && !told.is_empty() {
        return Checked::Apart(format!("ただし、右辺に値があるのは {} だけです", told.join("・")));
    }
    match (&d, several) {
        (Domain::Spans(_), true) => Checked::Apart(format!("{}で別の定数でもかまいません", words.join(" と ") + " ")),
        (Domain::Periodic(_), _) => Checked::Apart("区切りの点をはさんだ区間ごとに、別の定数でもかまいません".into()),
        _ => Checked::Fine,
    }
}

/// 右辺が場合分け `@cases(式, 条件; …)`: 場合ごとに、その範囲で微分が中身と同じかと、同じ区間の中で跳んでいないか
fn branches(row: &Row, var: &str, body: &str, text: &str) -> Option<String> {
    let inner = text.trim().strip_prefix("@cases(")?.strip_suffix(')')?;
    let x = crate::expand::screen_name(var);
    let (e, r) = (named::parsed(body)?, named::parsed(text)?);
    let mut fixed = row.params.clone();
    let mut names = Vec::new();
    e.collect_vars(&mut names);
    r.collect_vars(&mut names);
    names.retain(|n| n != var && !row.params.contains_key(n) && !crate::expand::is_defined(n));
    for (k, n) in names.iter().enumerate() {
        fixed.insert(n.clone(), num_complex::Complex64::new(0.37 + 0.29 * k as f64, 0.0));
    }
    let at = |e: &Expr, x: f64| {
        let mut p = fixed.clone();
        p.insert(var.to_string(), num_complex::Complex64::new(x, 0.0));
        letters::number(e, &p).map(|v| v.0)
    };
    let mut sure = true;
    let mut seen = 0;
    for part in crate::views::split_outside(inner, ';')? {
        let pair = crate::views::split_args(&part.text)?;
        let value = named::parsed(&pair.first()?.text)?;
        // 条件の無い最後の場合は、ほかの場合に入らない所。条件の境目は見ない
        let holds = match pair.get(1) {
            Some(c) => named::parsed(&format!("@cases(1, {}; 0)", c.text)),
            None => None,
        };
        let mut free = names.clone();
        free.push(var.to_string());
        let slope = Expr::Binder { op: "diff".into(), var: var.into(), args: Vec::new(), body: Box::new(value.clone()) };
        let within = |p: f64| holds.as_ref().is_some_and(|h| at(h, p) == Some(1.0));
        let marks = pair.get(1).and_then(|c| named::parsed(&format!("@cases(1, {}; 0)", c.text))).map(|c| literals(&c)).unwrap_or_default();
        sure &= letters::proved(&e, &slope, &free, &[], row.params) || holds.is_some() && by_signs(&e, &value, var, &free, row.params, Some((&within, &marks)));
        for k in 0..97 {
            let p = -11.9 + 23.8 * (k as f64 + 0.417) / 97.0;
            let inside = |p: f64| match &holds {
                Some(h) => at(h, p) == Some(1.0),
                None => at(&r, p).zip(at(&value, p)).is_some_and(|(a, b)| (a - b).abs() < 1e-12),
            };
            let h = 1e-4;
            if !(inside(p) && inside(p - 2.0 * h) && inside(p + 2.0 * h)) {
                continue;
            }
            let (Some(f), Some(a), Some(b), Some(c), Some(d)) = (at(&e, p), at(&value, p - h), at(&value, p + h), at(&value, p - 2.0 * h), at(&value, p + 2.0 * h)) else { continue };
            let slope = (8.0 * (b - a) - (d - c)) / (12.0 * h);
            seen += 1;
            if (slope - f).abs() > 1e-5 * (1.0 + f.abs() + a.abs()) {
                return Some(format!("{FAILS}。右辺を {x} で微分しても、被積分関数になりません（{x} = {} のとき、被積分関数 {}・右辺の微分 {}）", crate::discrete::shown(p), crate::discrete::shown(f), crate::discrete::shown(slope)));
            }
        }
    }
    if seen == 0 {
        return Some(format!("決められません（右辺に値のある {x} が見つかりません）"));
    }
    let kind = if sure { format!("{HOLDS}。場合ごとに、右辺を {x} で微分すると、被積分関数と同じ") } else { format!("調べた {seen} 個の点では、右辺の微分が被積分関数と同じ（全部で同じかは決められません）") };
    Some(match jumps(body, &e, &r, var, row.params) {
        Checked::Jump(a, b, p, q) => format!("{FAILS}。{}", leap(&x, a, b, p, q)),
        Checked::Apart(note) => format!("{kind}。{note}"),
        Checked::Fine => kind,
    })
}

/// 式に書いてある数
fn literals(e: &Expr) -> Vec<f64> {
    format!("{e:?}").split("Num(").skip(1).filter_map(|p| p.split(')').next()?.parse::<f64>().ok()).flat_map(|v| [v, -v]).collect()
}

/// 絶対値 $\lvert u\rvert$ を $u$ か $-u$ に替えた式で、$F'=f$ を示せるか。`range` があれば、その範囲（と、範囲の切れ目になりうる数）で起きる符号の
/// 組だけ。起きる組は、$u=0$ の点を全部求められたときに、間の点で決める
fn by_signs(f: &Expr, value: &Expr, var: &str, free: &[String], params: &Params, range: Option<(&dyn Fn(f64) -> bool, &[f64])>) -> bool {
    use crate::functions::Func;
    let found = std::cell::RefCell::new(Vec::<Expr>::new());
    for e in [f, value] {
        let _ = e.rewrite(&|x| {
            if let Expr::Call(Func::Abs, v) = x {
                if v[0].uses_var(var) && !found.borrow().contains(&v[0]) {
                    found.borrow_mut().push(v[0].clone());
                }
            }
            None
        });
    }
    let inner = found.into_inner();
    if inner.is_empty() || inner.len() > 5 {
        return false;
    }
    let all = 1usize << inner.len();
    let patterns: Vec<usize> = match range {
        None => (0..all).collect(),
        Some((within, marks)) => {
            let mut cuts: Vec<f64> = marks.to_vec();
            for u in &inner {
                let roots = || -> Option<Vec<f64>> {
                    let (t, _) = crate::exact::vanish::expr_with(u, params, &[var.to_string()]).ok()?;
                    let t = crate::exact::vanish::at_sliders(&t, params)?;
                    let budget = crate::exact::Budget::new(crate::exact::DEFAULT_WORK);
                    let s = crate::exact::solve::verify(&t, var, crate::exact::solve::solve_zero(&t, var, &budget, 1).ok()?).ok()?;
                    (s.families.is_empty() && !s.all && s.spans.is_empty()).then(|| s.points.iter().map(domain::near).collect())?
                };
                match roots() {
                    Some(r) => cuts.extend(r),
                    None => return false,
                }
            }
            cuts.sort_by(f64::total_cmp);
            cuts.dedup();
            let mids: Vec<f64> = match (cuts.first(), cuts.last()) {
                (Some(a), Some(b)) => std::iter::once(a - 1.0).chain(cuts.windows(2).map(|w| (w[0] + w[1]) / 2.0)).chain([b + 1.0]).collect(),
                _ => vec![0.3],
            };
            let sign = |u: &Expr, x: f64| {
                let mut p = params.clone();
                p.insert(var.to_string(), num_complex::Complex64::new(x, 0.0));
                letters::number(u, &p).map(|v| v.0 < 0.0)
            };
            let mut out = Vec::new();
            for m in mids.into_iter().filter(|m| within(*m)) {
                let Some(signs) = inner.iter().map(|u| sign(u, m)).collect::<Option<Vec<bool>>>() else { return false };
                out.push(signs.iter().enumerate().map(|(k, s)| usize::from(*s) << k).sum());
            }
            out
        }
    };
    !patterns.is_empty() && patterns.into_iter().all(|bits| {
        let put = |e: &Expr| {
            e.rewrite(&|x| match x {
                Expr::Call(Func::Abs, v) => inner.iter().position(|u| *u == v[0]).map(|k| if bits >> k & 1 == 1 { Expr::Neg(Box::new(v[0].clone())) } else { v[0].clone() }),
                _ => None,
            })
        };
        let slope = Expr::Binder { op: "diff".into(), var: var.into(), args: Vec::new(), body: Box::new(put(value)) };
        letters::proved(&put(f), &slope, free, &[], params)
    })
}

fn differs(x: &str, p: f64, f: f64, s: f64) -> String {
    format!("{FAILS}。右辺を {x} で微分しても、被積分関数になりません（{x} = {} のとき、被積分関数 {}・右辺の微分 {}）", crate::discrete::shown(p), crate::discrete::shown(f), crate::discrete::shown((s * 1e5).round() / 1e5))
}

/// 右辺の微分が中身と違う点（点・中身・右辺の微分）。刻みを変えても違うときだけ
fn mismatch(e: &Expr, r: &Expr, var: &str, params: &Params) -> Option<(f64, f64, f64)> {
    let mut fixed = params.clone();
    let mut names = Vec::new();
    e.collect_vars(&mut names);
    r.collect_vars(&mut names);
    for (k, n) in names.iter().filter(|n| *n != var && !params.contains_key(*n) && !crate::expand::is_defined(n)).enumerate() {
        fixed.insert(n.clone(), num_complex::Complex64::new(0.37 + 0.29 * k as f64, 0.0));
    }
    let at = |e: &Expr, x: f64| {
        let mut p = fixed.clone();
        p.insert(var.to_string(), num_complex::Complex64::new(x, 0.0));
        letters::number(e, &p).map(|v| v.0)
    };
    (0..41).find_map(|k| {
        let p = -5.9 + 11.8 * (k as f64 + 0.417) / 41.0;
        let f = at(e, p)?;
        let slope = |h: f64| Some(((8.0 * (at(r, p + h)? - at(r, p - h)?) - (at(r, p + 2.0 * h)? - at(r, p - 2.0 * h)?)) / (12.0 * h), at(r, p)?.abs()));
        let off = |(s, size): (f64, f64)| (s - f).abs() > 1e-3 * (1.0 + f.abs()) + 1e-6 * size;
        let (a, b) = (slope(1e-3)?, slope(2e-4)?);
        (off(a) && off(b) && (a.0 - b.0).abs() < 1e-3 * (1.0 + a.0.abs())).then_some((p, f, b.0))
    })
}

fn leap(x: &str, a: f64, b: f64, p: f64, q: f64) -> String {
    let _ = p;
    format!("右辺は {x} = {} と {x} = {} の間で {} だけ跳びます。定義域の 1 つの区間の中で跳ぶ関数は、跳ぶ点で微分できません（定数を変えてよいのは、区間が分かれている所だけ）", crate::discrete::shown(a), crate::discrete::shown(b), crate::discrete::shown((q * 1e6).round() / 1e6))
}

fn numbers(e: &Expr, out: &mut Vec<f64>) {
    let seen = std::cell::RefCell::new(Vec::new());
    let _ = e.rewrite(&|x| {
        if let Expr::Num(v) = x {
            seen.borrow_mut().extend([*v, -*v]);
        }
        None
    });
    // 場合分けの条件の中の数も
    let text = format!("{e:?}");
    for part in text.split("Num(").skip(1) {
        if let Some(v) = part.split(')').next().and_then(|v| v.parse::<f64>().ok()) {
            seen.borrow_mut().extend([v, -v]);
        }
    }
    let mut v = seen.into_inner();
    v.push(0.0);
    v.retain(|x| x.is_finite() && x.abs() < 12.0);
    v.sort_by(f64::total_cmp);
    v.dedup();
    out.extend(v.into_iter().take(64));
}

/// 4 点のガウスの公式を 4 つに分けて。中身が決まらない点があれば None
pub(super) fn gauss(f: &dyn Fn(f64) -> Option<f64>, a: f64, b: f64) -> Option<f64> {
    const X: [(f64, f64); 4] = [(-0.861_136_311_594_052_6, 0.347_854_845_137_453_85), (-0.339_981_043_584_856_26, 0.652_145_154_862_546_1), (0.339_981_043_584_856_26, 0.652_145_154_862_546_1), (0.861_136_311_594_052_6, 0.347_854_845_137_453_85)];
    let h = (b - a) / 4.0;
    let mut sum = 0.0;
    for k in 0..4 {
        let mid = a + h * (k as f64 + 0.5);
        for (x, w) in X {
            sum += w * f(mid + x * h / 2.0)? * h / 2.0;
        }
    }
    Some(sum)
}
