//! 決めていない定数の残る ∀・∃ の文。
//!
//! $\forall x\ (x+a)^2=x^2+2ax+a^2$・$\forall r>0\ \frac d{dr}\frac kr=-\frac k{r^2}$・$\forall n\in\mathbb N\ \sum_{k=1}^nc=nc$ のように、
//! 教科書では定数の文字を断らずに使う。省いた「どの $a$ でも」を補って決める（前は「等式は、まだ描けません」の誤りだった）。
//!
//! - どの値でも成り立てば、真
//! - 等式の公式で、外れる値があれば、偽と反例（成り立つ値があれば、それも書く）
//! - 不等式や ∃ の文 $\forall x\ x^2+a\ge0$ で、成り立つ値と成り立たない値の両方があれば、「$a$ の値によります」
//!
//! 座標 $x,y,z$ が残る文（図になる）・決めていない関数や数列のある文・大文字どうしの積（行列かもしれない）のある文には使わない

use super::*;
use crate::functions::Func;
use crate::parser::{Chain, Tok};

/// 個数として書く習慣のある文字
const COUNTS: [&str; 7] = ["n", "m", "k", "N", "M", "l", "j"];

/// 個数に使っている文字（Σ・Π の端、階乗・二項係数の中、$e$ でない底の肩）。自然数と読む。$\frac kr$ の $k$・質量 $m$・$e^{-kt}$ の $k$ は実数のまま
fn counting(f: &Formula) -> Vec<String> {
    let found = std::cell::RefCell::new(Vec::new());
    let take = |e: &Expr| e.collect_vars(&mut found.borrow_mut());
    let _ = f.rewrite_exprs(&|e| {
        match e {
            Expr::Binder { op, args, .. } if op == "sum" || op == "prod" => args.iter().for_each(take),
            Expr::Bin(BinOp::Pow, a, k) if !matches!(**a, Expr::Const(crate::parser::Constant::E)) => take(k),
            Expr::Call(Func::NCr | Func::Stirling1 | Func::Stirling2 | Func::Gamma, a) => a.iter().for_each(take),
            _ => {}
        }
        None
    });
    let mut out = found.into_inner();
    out.retain(|v| COUNTS.contains(&v.as_str()));
    out
}

fn is_capital(n: &str) -> bool {
    n.chars().next().is_some_and(char::is_uppercase)
}

/// 読めない所があるか: 決めていない関数・数列、大文字どうしの積
fn strange(f: &Formula) -> bool {
    let found = std::cell::Cell::new(false);
    let capitals = |e: &Expr| {
        let mut v = Vec::new();
        e.collect_vars(&mut v);
        v.retain(|n| is_capital(n) && !crate::expand::is_defined(n));
        v
    };
    let _ = f.rewrite_exprs(&|e| {
        let bad = match e {
            Expr::Apply { name, .. } => !crate::expand::is_defined(name),
            Expr::Index { name, .. } => !crate::expand::is_defined(name) && crate::expand::current_defs().seq(name).is_none(),
            Expr::Bin(BinOp::Mul, a, b) => {
                let (a, b) = (capitals(a), capitals(b));
                a.iter().any(|n| b.iter().any(|m| n != m))
            }
            _ => false,
        };
        found.set(found.get() || bad);
        None
    });
    found.get()
}

/// ∀ だけの後の、等式だけの文（公式の主張）か
fn formula(f: &Formula) -> bool {
    match f {
        Formula::Quant { exists: false, body, .. } => formula(body),
        Formula::And(v) => v.iter().all(formula),
        Formula::Chain(c) => c.rels.iter().all(|r| *r == Rel::Eq),
        _ => false,
    }
}

/// 補った文の真偽と、答えの文
fn told(text: &str, params: &Params) -> Option<(Option<bool>, String)> {
    crate::expand::clear_kind();
    let Some(Ok(_)) = super::statement_row(text, params) else { return None };
    let kind = crate::expand::kind_label()?;
    Some((if kind.contains("（真）") { Some(true) } else if kind.contains("（偽）") { Some(false) } else { None }, kind))
}

/// 決めていない文字だけで決まる、式に値のあるための条件（$\frac b{2a}$ の $a\ne0$・$\log_ax$ の $a>0,\ a\ne1$・$\sqrt a$ の $a\ge0$）
fn defined(f: &Formula, free: &[String]) -> Vec<Formula> {
    let found = std::cell::RefCell::new(Vec::new());
    let own = |e: &Expr| {
        let mut v = Vec::new();
        e.collect_vars(&mut v);
        !v.is_empty() && v.iter().all(|n| free.contains(n))
    };
    let above = |e: &Expr, rel: Rel| Formula::Chain(Chain { exprs: vec![e.clone(), Expr::Num(0.0)], rels: vec![rel], pos: vec![0, 0] });
    let _ = f.rewrite_exprs(&|e| {
        let add = |c: Formula| {
            let mut all = found.borrow_mut();
            if !all.contains(&c) {
                all.push(c);
            }
        };
        match e {
            Expr::Bin(BinOp::Div, _, b) if own(b) && !matches!(**b, Expr::Call(Func::Ln, _)) => add(Formula::Ne((**b).clone(), Expr::Num(0.0))),
            Expr::Call(Func::Sqrt, a) if a.len() == 1 && own(&a[0]) => add(above(&a[0], Rel::Ge)),
            Expr::Call(Func::Ln, a) => a.iter().filter(|a| own(a)).for_each(|a| add(above(a, Rel::Gt))),
            _ => {}
        }
        // 底の変換 $\frac{\ln x}{\ln a}$ の形
        if let Expr::Bin(BinOp::Div, _, b) = e {
            if let Expr::Call(Func::Ln, a) = &**b {
                if a.len() == 1 && own(&a[0]) {
                    add(Formula::Ne(a[0].clone(), Expr::Num(1.0)));
                }
            }
        }
        None
    });
    found.into_inner()
}

fn after<'a>(kind: &'a str, mark: &str) -> Option<&'a str> {
    kind.split_once(mark).map(|(_, t)| t)
}

pub(super) fn row(source: &str, params: &Params) -> Option<Result<Plot, String>> {
    if !["@forall(", "@exists("].iter().any(|w| source.trim_start().starts_with(w)) {
        return None;
    }
    let f = crate::parser::parse_formula(source, &crate::expand::names()).ok()?;
    // $\int_0^xe^{-a(x-s)}f(s)ds$ の f は、決めていない関数（f と s の積ではない）
    let called = |s: &crate::generic::Scan| (0..s.len_tokens()).any(|k| matches!(s.tok(k), Some(Tok::Var(v)) if matches!(v.as_str(), "f" | "g" | "h") && !params.contains_key(v) && !crate::expand::is_defined(v)) && s.tok(k + 1) == Some(&Tok::LParen) && matches!(s.tok(k + 2), Some(Tok::Var(_))) && s.tok(k + 3) == Some(&Tok::RParen));
    if crate::generic::Scan::new(source).is_some_and(|s| called(&s)) {
        return None;
    }
    if let Some(n) = crate::generic::Scan::new(source).and_then(|s| super::unread_names::first(&s, params)) {
        return Some(Err(format!("{0} がまだ決まっていないので、真偽を決められません（{0} を決める行を足してください）", crate::expand::screen_name(&n))));
    }
    let mut all = Vec::new();
    f.collect_vars(&mut all);
    let summed = super::sum_letters(&f);
    let mut free: Vec<String> = Vec::new();
    for v in all {
        if !params.contains_key(&v) && !crate::expand::is_defined(&v) && !summed.contains(&v) && !free.contains(&v) {
            free.push(v);
        }
    }
    // 一覧に `c=…` の行がある名前は、値を読めなかっただけで、決めていない定数ではない
    if free.iter().any(|v| crate::textbook::letter_rows::has_row(v)) {
        return None;
    }
    // 等式だけの文 $\forall n\in\mathbb N\ x^n-1=(x-1)\sum x^k$ は図にならないので、x・y も
    let same = formula(&f);
    let plain = |v: &String| (crate::equation::coord_index(v).is_none() || same && matches!(v.as_str(), "x" | "y")) && v.chars().all(|c| c.is_alphanumeric() || c == '_') && !v.starts_with("vec") && v != "T";
    if free.is_empty() || free.len() > 5 || !free.iter().all(plain) || strange(&f) {
        return None;
    }
    let field = if source.contains("∈ℂ") { "∈ℂ" } else { "" };
    let counted = counting(&f);
    let heads = |word: &str| -> String { free.iter().map(|v| if counted.contains(v) { format!("{word}({}∈ℕ) ", crate::generic::body::written(v)) } else { format!("{word}({}{field}) ", crate::generic::body::written(v)) }).collect() };
    let before = crate::expand::kind_label();
    // $a=1$ で $\log_ax$ に値が無いだけのことは、公式の誤りではない。定数は、式に値のある所だけを動かす
    let limits = if field.is_empty() { defined(&f, &free) } else { Vec::new() };
    let (truth, kind) = if limits.is_empty() {
        let Some(found) = told(&format!("{}{source}", heads("@forall")), params) else {
            before.map_or_else(crate::expand::clear_kind, crate::expand::set_kind);
            return None;
        };
        found
    } else {
        // 文字 1 つの正の条件は、範囲にする（底 $a$ は $(0,\infty)$ を動く。前提に書くより早く決まる）
        let positive = |c: &Formula, v: &String| match c {
            Formula::Chain(c) if matches!(&c.exprs[0], Expr::Var(n) if n == v) => Some(c.rels[0] == Rel::Gt),
            _ => None,
        };
        let rest: Vec<Formula> = limits.iter().filter(|c| !free.iter().any(|v| positive(c, v).is_some())).cloned().collect();
        let inner = match rest.as_slice() {
            [] => f.clone(),
            [one] => Formula::Implies(Box::new(one.clone()), Box::new(f.clone())),
            _ => Formula::Implies(Box::new(Formula::And(rest)), Box::new(f.clone())),
        };
        let closed = free.iter().rev().fold(inner, |g, v| {
            let signs: Vec<bool> = limits.iter().filter_map(|c| positive(c, v)).collect();
            let range = if counted.contains(v) {
                Some(SetE::Numbers('ℕ'))
            } else if signs.is_empty() {
                None
            } else {
                crate::parser::parse_set(if signs.contains(&true) { "(0,∞)" } else { "[0,∞)" }, &[]).ok()
            };
            Formula::Quant { exists: false, var: v.clone(), range: range.map(Box::new), body: Box::new(g) }
        });
        let answer = crate::expand::isolated(|| super::decide(&closed, params)).map_or(Answer::Open { tried: 0 }, |(a, _)| a);
        let truth = match &answer {
            Answer::Known(t, _) => Some(*t),
            Answer::Open { .. } => None,
        };
        report(answer, &[], params);
        crate::expand::add_note("式に値のある定数の値だけを考えました");
        (truth, crate::expand::kind_label()?)
    };
    let shown: Vec<String> = free.iter().map(|v| crate::expand::screen_name(v)).collect();
    let names = shown.join("・");
    let counts: Vec<String> = free.iter().filter(|v| counted.contains(v)).map(|v| crate::expand::screen_name(v)).collect();
    let numbers = if counts.is_empty() { String::new() } else { format!("（{} は自然数）", counts.join("・")) };
    let read = format!("{names} は決めていないので、どの値でもと読みました{numbers}");
    if truth != Some(false) {
        crate::expand::set_kind(kind);
        crate::expand::add_note(&read);
        return Some(Ok(Plot::Multi(Vec::new())));
    }
    // $\forall a\in[0,1]\ x=a$ は、点の集合の行（どの x も外れるので、空集合）
    if free.iter().any(|v| crate::equation::coord_index(v).is_some()) && !source.split(')').next().is_some_and(|h| h.contains(['ℕ', 'ℤ'])) {
        crate::expand::clear_kind();
        return None;
    }
    let notes = crate::expand::notes();
    let some = told(&format!("{}{source}", heads("@exists")), params);
    crate::expand::clear_notes();
    let example = some.as_ref().filter(|s| s.0 == Some(true)).map(|s| after(&s.1, "。例: ").unwrap_or("").to_string());
    match (some.as_ref().and_then(|s| s.0), example) {
        (Some(true), example) if !same || free.iter().any(|v| crate::equation::coord_index(v).is_some()) => {
            let good = example.filter(|e| !e.is_empty()).map_or("成り立つ値があり".to_string(), |e| format!("{e} なら成り立ち"));
            let bad = after(&kind, "。反例: ").map_or("成り立たない値もあります".to_string(), |e| format!("{e} では成り立ちません"));
            crate::expand::set_kind(format!("{names} の値によります（{good}、{bad}）"));
        }
        (Some(false), _) => {
            crate::expand::set_kind("成り立たない（偽）".into());
            crate::expand::add_note(&format!("{names} は決めていません。どの値にしても成り立ちません{numbers}"));
        }
        (_, example) => {
            crate::expand::set_kind(kind);
            notes.iter().for_each(|n| crate::expand::add_note(n));
            crate::expand::add_note(&read);
            if let Some(e) = example.filter(|e| !e.is_empty()) {
                crate::expand::add_note(&format!("{e} なら成り立ちます"));
            }
        }
    }
    Some(Ok(Plot::Multi(Vec::new())))
}
