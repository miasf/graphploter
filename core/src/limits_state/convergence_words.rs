//! 積分・級数の収束を言葉や $<\infty$ で書いた文: $\int_1^\infty\frac1{x^2}dx$ は収束・$\int_0^\infty\frac{\sin x}xdx$ は条件収束・
//! $\sum_{n=1}^\infty\frac1{n^s}<\infty\Leftrightarrow s>1$・$p\le1\Rightarrow\int_1^\infty\frac{dx}{x^p}$ は発散。
//!
//! - 収束は [`super::State`] が有限の値か。絶対収束は中身の絶対値で、条件収束は「収束し、絶対収束しない」
//! - 文字の条件との同値は、文字の範囲ごとの状態（[`super::row::of_letter`]）と条件を、境目の全部・境目の間の点で比べる。
//!   どちらも境目の間では変わらないので、それで全部の値が決まる

use super::cases::Range;
use super::State;
use crate::derivatives::{answer, Answer};
use crate::exact::term::Term;
use crate::eval::Params;
use crate::functions::Func;
use crate::parser::Expr;
use crate::textbook::{Read, Sheet};
use crate::views::set_of_sets::{bare, outside, split};

/// 1 つの積分・級数にかける仕事の量
const WORK: u64 = 400_000;

#[derive(Clone, Copy, PartialEq)]
enum Word {
    Converges,
    Absolutely,
    Conditionally,
}

/// 「… は収束」「… < ∞」の、式・言葉・否定でないか
fn sentence(t: &str) -> Option<(Expr, Word, bool)> {
    let t = bare(t.trim());
    let (head, word, truth) = if let Some(at) = outside(t, |c| c == 'は' || c == 'が').last().map(|x| x.0) {
        let said = t[at + 'は'.len_utf8()..].trim().trim_end_matches("する").trim();
        let (word, truth) = match said {
            "収束" => (Word::Converges, true),
            "発散" | "収束しない" => (Word::Converges, false),
            "絶対収束" => (Word::Absolutely, true),
            "絶対収束しない" => (Word::Absolutely, false),
            "条件収束" => (Word::Conditionally, true),
            _ => return None,
        };
        let head = t[..at].trim();
        (["広義積分", "積分", "級数"].iter().find_map(|w| head.strip_prefix(w)).unwrap_or(head), word, truth)
    } else {
        let (at, c) = *outside(t, |c| "<=".contains(c)).first()?;
        let truth = match (c, t[at + 1..].trim()) {
            ('<', "∞") => true,
            ('=', "∞") => false,
            _ => return None,
        };
        (&t[..at], Word::Converges, truth)
    };
    let e = crate::parser::parse_with(head.trim(), &crate::expand::names()).ok()?;
    matches!(&e, Expr::Binder { op, args, .. } if matches!(op.as_str(), "int" | "sum") && args.len() == 2).then_some((e, word, truth))
}

fn sizes(e: &Expr) -> Expr {
    match e {
        Expr::Binder { op, var, args, body } => Expr::Binder { op: op.clone(), var: var.clone(), args: args.clone(), body: Box::new(Expr::Call(Func::Abs, vec![(**body).clone()])) },
        e => e.clone(),
    }
}

fn finite(s: &State) -> bool {
    matches!(s, State::Value(_) | State::Finite)
}

fn converges(e: &Expr, params: &Params) -> Option<bool> {
    super::eval::of_expr(e, params, WORK).0.ok().map(|s| finite(&s))
}

fn holds(e: &Expr, word: Word, params: &Params) -> Option<bool> {
    match word {
        Word::Converges => converges(e, params),
        Word::Absolutely => absolutely(e, params),
        Word::Conditionally => Some(converges(e, params)? && !absolutely(e, params)?),
    }
}

/// 文字 `s` の範囲ごとに、文の左の辺が成り立つか
fn ranges(e: &Expr, word: Word, s: &str, params: &Params) -> Option<Vec<(Range, bool)>> {
    let own = match word {
        Word::Converges => e.clone(),
        Word::Absolutely => sizes(e),
        Word::Conditionally => return None,
    };
    super::row::of_letter(&own, s, params)?.into_iter().map(|r| {
        let t = finite(r.state.as_ref()?);
        Some((r, t))
    }).collect()
}

/// 条件の文（文字 `s` と数だけの不等式）の、値 `v` での真偽
fn condition(text: &str, s: &str, v: &Term, params: &Params) -> Option<bool> {
    let value = crate::judge::closed::expr(v)?;
    let f = crate::parser::parse_formula(text, &crate::expand::names()).ok()?;
    let f = f.rewrite_exprs(&|e| match e {
        Expr::Var(n) if n == s => Some(value.clone()),
        _ => None,
    });
    crate::judge::truth(&f, params)
}

/// 条件に書いた数
fn numbers(text: &str, s: &str) -> Option<Vec<Term>> {
    let mut out = Vec::new();
    for part in split(text, |c| "∧∨,⇒".contains(c)) {
        let squared = part.replace("abs(", "(");
        for side in split(bare(&squared), |c| "=<>≤≥≠".contains(c)) {
            let side = side.trim_start_matches('=').trim();
            if side.is_empty() || crate::views::unwritten(bare(side)) == s {
                continue;
            }
            let t = crate::exact::evaluate_term(side, &Params::new()).ok()?.0;
            t.is_number().then_some(())?;
            out.push(crate::exact::term::neg(t.clone()));
            out.push(t);
        }
    }
    Some(out)
}

pub(crate) fn read(line: &str, sheet: &Sheet, _: &mut Vec<String>) -> Read {
    Ok(told(line.trim(), sheet))
}

/// 一般項の行 `a_(n)=…` を開いた文
fn with_terms(t: &str, sheet: &Sheet) -> Option<String> {
    let mut out = t.to_string();
    for l in sheet.lines.iter().filter(|l| l.trim() != t) {
        let Some((h, body)) = l.split_once('=') else { continue };
        let h = h.trim();
        let plain = h.chars().count() == 5 && h.ends_with("_(n)") && !body.contains("_(") && !body.contains(['=', '<', '>', ',', '∈']);
        if plain && out.contains(h) && sheet.lines.iter().filter(|o| o.trim_start().starts_with(&h[..h.len() - 2])).count() == 1 {
            out = out.replace(h, &format!("({})", body.trim()));
        }
    }
    (out != t).then_some(out)
}

/// 中身が $\sin(cx+d)$・$\cos$ と、振動しない式の積なら、その式（絶対収束は、その式の積分の収束と同じ）
fn steady_part(e: &Expr) -> Option<Expr> {
    let Expr::Binder { op, var, args, body } = e else { return None };
    fn split_off(e: &Expr, v: &str) -> Option<Expr> {
        let wave = |e: &Expr| matches!(e, Expr::Call(Func::Sin | Func::Cos, a) if crate::diff::diff(&a[0], v).is_ok_and(|d| !d.uses_var(v)) && a[0].uses_var(v));
        let calm = |e: &Expr| {
            let hit = std::cell::Cell::new(false);
            e.rewrite(&|x| {
                hit.set(hit.get() || matches!(x, Expr::Call(Func::Sin | Func::Cos | Func::Tan, _)));
                None
            });
            !hit.get()
        };
        use crate::parser::BinOp;
        match e {
            e if wave(e) => Some(Expr::Num(1.0)),
            Expr::Bin(BinOp::Mul, a, b) if calm(b) => Some(Expr::Bin(BinOp::Mul, Box::new(split_off(a, v)?), b.clone())),
            Expr::Bin(BinOp::Mul, a, b) if calm(a) => Some(Expr::Bin(BinOp::Mul, a.clone(), Box::new(split_off(b, v)?))),
            Expr::Bin(BinOp::Div, a, b) if calm(b) => Some(Expr::Bin(BinOp::Div, Box::new(split_off(a, v)?), b.clone())),
            Expr::Neg(a) => split_off(a, v),
            _ => None,
        }
    }
    let ([_, hi], "int") = (args.as_slice(), op.as_str()) else { return None };
    (hi.infinity_sign() == Some(1)).then_some(())?;
    let g = Expr::Call(Func::Abs, vec![split_off(body, var)?]);
    Some(Expr::Binder { op: op.clone(), var: var.clone(), args: vec![Expr::Num(1.0), hi.clone()], body: Box::new(g) })
}

/// 中身の絶対値が収束するか
fn absolutely(e: &Expr, params: &Params) -> Option<bool> {
    converges(&sizes(e), params).or_else(|| {
        // 下の端の近くは、条件収束が言えているときだけ問題ない
        let tail = converges(&steady_part(e)?, params)?;
        (!tail).then_some(false)
    })
}

/// $c_nx^{an+b}$ の $c_n$
fn coefficient(e: &Expr, x: &str, n: &str) -> Option<Expr> {
    use crate::parser::BinOp;
    if !e.uses_var(x) {
        return Some(e.clone());
    }
    match e {
        Expr::Bin(BinOp::Pow, a, k) if matches!(&**a, Expr::Var(v) if v == x) && !k.uses_var(x) && crate::diff::diff(k, n).is_ok_and(|d| !d.uses_var(n)) => Some(Expr::Num(1.0)),
        Expr::Bin(BinOp::Mul, a, b) => Some(Expr::Bin(BinOp::Mul, Box::new(coefficient(a, x, n)?), Box::new(coefficient(b, x, n)?))),
        Expr::Bin(BinOp::Div, a, b) if !b.uses_var(x) => Some(Expr::Bin(BinOp::Div, Box::new(coefficient(a, x, n)?), b.clone())),
        Expr::Neg(a) => coefficient(a, x, n),
        _ => None,
    }
}

/// 文字の入った級数 $\sum\frac{\cos nx}{n^2}$・$\sum\frac{x^n}{n!}$ が、文字のどの値でも絶対収束するか（言えるときだけ）
fn everywhere(e: &Expr, letters: &[String], params: &Params) -> Option<String> {
    let Expr::Binder { op, var, args, body } = e else { return None };
    if op != "sum" {
        return None;
    }
    let names = letters.iter().map(|v| crate::expand::screen_name(v)).collect::<Vec<_>>().join("、");
    // |sin|・|cos| は 1 以下
    fn calm(e: &Expr) -> Expr {
        use crate::parser::BinOp;
        match e {
            Expr::Call(Func::Sin | Func::Cos, _) => Expr::Num(1.0),
            Expr::Bin(BinOp::Mul, a, b) => Expr::Bin(BinOp::Mul, Box::new(calm(a)), Box::new(calm(b))),
            Expr::Bin(BinOp::Div, a, b) => Expr::Bin(BinOp::Div, Box::new(calm(a)), b.clone()),
            Expr::Neg(a) => calm(a),
            e => e.clone(),
        }
    }
    let over = Expr::Binder { op: op.clone(), var: var.clone(), args: args.clone(), body: Box::new(Expr::Call(Func::Abs, vec![calm(body)])) };
    if over != *e && letters.iter().all(|v| !over.uses_var(v)) {
        return converges(&over, params)?.then(|| format!("成り立つ（真）。どの {names} でも（絶対値を、収束する正の級数で抑えられます）"));
    }
    let [s] = letters else { return None };
    // 係数の比が 0 に近づくべき級数
    if let Some(c) = coefficient(body, s, var) {
        use crate::parser::BinOp;
        let next = c.substitute(&|v: &str| (v == var).then(|| Expr::Bin(BinOp::Add, Box::new(Expr::Var(var.clone())), Box::new(Expr::Num(1.0)))));
        let ratio = Expr::Call(Func::Abs, vec![Expr::Bin(BinOp::Div, Box::new(next), Box::new(c))]);
        if crate::views::landau::exact_limit(&ratio, var, &Expr::Num(f64::INFINITY), 0, params) == crate::views::landau::Limit::Value(0.0) {
            return Some(format!("成り立つ（真）。どの {names} でも（となりの係数の比が 0 に近づくので、収束半径は ∞）"));
        }
    }
    ranges(e, Word::Absolutely, s, params)?.iter().all(|r| r.1).then(|| format!("成り立つ（真）。どの {names} でも"))
}

fn told(t: &str, sheet: &Sheet) -> Option<String> {
    let opened = with_terms(t, sheet);
    let terms = opened.is_some();
    let t = opened.as_deref().unwrap_or(t);
    if !t.contains("@int(") && !t.contains("@sum(") || t.contains([';', '⦃', '⟦', '\'']) || t.contains("@forall") || t.contains("@exists") || !(t.contains('∞') || t.contains("収束") || t.contains("発散")) {
        return None;
    }
    let say = |kind: String| Some(answer(Answer { kind, latex: String::new() }));
    let parts = split(t, |c| c == '⇔' || c == '⇒');
    let params = sheet.params;
    let free = |e: &Expr| {
        let mut v = Vec::new();
        e.collect_vars(&mut v);
        v.retain(|v| !params.contains_key(v) && !crate::expand::is_defined(v));
        v
    };
    if let [one] = parts.as_slice() {
        // 級数の言葉は、前からの道が読む
        let (e, word, truth) = sentence(one)?;
        if word == Word::Absolutely && truth && !free(&e).is_empty() {
            return everywhere(&e, &free(&e), params).and_then(say);
        }
        if !terms && (matches!(&e, Expr::Binder { op, .. } if op == "sum") || !(one.contains("収束") || one.contains("発散"))) || !free(&e).is_empty() {
            return None;
        }
        let found = holds(&e, word, params)?;
        let what = if matches!(&e, Expr::Binder { op, .. } if op == "sum") { "和" } else { "積分" };
        let why = format!("{what}は有限の値に{}", if found { "なります" } else { "なりません" });
        let why = if word == Word::Converges { format!("。{why}") } else { String::new() };
        return say(if found == truth { format!("成り立つ（真）{why}") } else { format!("成り立たない（偽）{why}") });
    }
    let [a, b] = parts.as_slice() else { return None };
    let both = t.contains('⇔');
    // 収束の文がどちら側か
    let (first, (e, word, truth), cond) = match (sentence(a), sentence(b)) {
        (Some(s), None) => (true, s, *b),
        (None, Some(s)) => (false, s, *a),
        _ => return None,
    };
    let letters = free(&e);
    let [s] = letters.as_slice() else { return None };
    if cond.contains(['@', '∈', '→']) {
        return None;
    }
    let list = ranges(&e, word, s, params)?;
    let mut cuts: Vec<Term> = list.iter().flat_map(|r| [&r.0.lo, &r.0.hi]).flatten().map(|e| e.0.clone()).collect();
    cuts.extend(numbers(cond, s)?);
    let mut at: Vec<(f64, Term)> = cuts.into_iter().filter_map(|t| Some((crate::exact::ball::eval(&t, 80).ok()?.to_f64().0, t))).collect();
    at.sort_by(|a, b| a.0.total_cmp(&b.0));
    at.dedup_by(|a, b| (a.0 - b.0).abs() < 1e-12);
    // 境目と、その間
    let mut points: Vec<Term> = at.iter().map(|a| a.1.clone()).collect();
    let rational = |v: f64| Term::Num(crate::exact::num::rat_of_literal(v).unwrap_or(crate::exact::num::Rat::ZERO));
    let round = |v: f64| (v * 64.0).round() / 64.0;
    match (at.first(), at.last()) {
        (Some(lo), Some(hi)) => points.extend([rational(round(lo.0 - 1.0)), rational(round(hi.0 + 1.0))]),
        _ => points.push(Term::int(0)),
    }
    points.extend(at.windows(2).map(|w| rational((w[0].0 + w[1].0) / 2.0)));
    let mut exception = None;
    for p in points {
        let Some(conv) = list.iter().find(|r| r.0.contains(&p)).map(|r| r.1 == truth) else { return None };
        let cond = condition(cond, s, &p, params)?;
        let (left, right) = if first { (conv, cond) } else { (cond, conv) };
        let ok = if both { left == right } else { !left || right };
        if !ok && exception.is_none() {
            exception = Some((p, conv == truth));
        }
    }
    let name = crate::expand::screen_name(s);
    let found = super::cases::text(&list.iter().map(|r| r.0.clone()).collect::<Vec<_>>(), &name);
    let _ = found;
    say(match exception {
        None => format!("成り立つ（真）。どの {name} でも（収束するのは {} のとき）", region(&list, &name)),
        Some((p, c)) => format!("成り立たない（偽）。反例: {name} = {}（{}）", super::number(&p), if c { "収束する" } else { "収束しない" }),
    })
}

/// 収束する範囲の文
fn region(list: &[(Range, bool)], name: &str) -> String {
    let all: Vec<String> = list.iter().filter(|r| r.1).map(|r| r.0.condition(name)).collect();
    if all.is_empty() { "無い".into() } else if all.iter().any(String::is_empty) { "いつも".into() } else { all.join("、") }
}
