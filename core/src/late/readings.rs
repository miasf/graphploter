//! 今までの読みでは誤り・「決められません」になる書き方の、もう 1 つの読み（偽になる行の読み直しは [`crate::second_reading`]）。
//!
//! | 書き方 | 読み |
//! |---|---|
//! | $\frac d{dt}\left\{\frac t{t^2+1}\right\}=\dots$ | 波括弧は小数部分でなく、ふつうの括弧 |
//! | $(-8)^{\frac13}=-2$ | 分母が奇数の指数は、実数の 3 乗根 |
//! | $\det Hf(1,1)=27$（$f$ は決めた関数、$H$ の行は無い） | $Hf$ は $f$ のヘッセ行列 |
//! | $u(x)=x+\frac12\int_0^1xy\,u(y)\,dy$ の下の $u(x)=\frac65x$ | その式を方程式に入れて確かめる |
//! | $(T_hf)(x)=f(x+h)$ の下の $(T_1(T_4f))(x)=(T_5f)(x)$（$f$ の行は無い） | どの関数 $f$ でも。作用素を開いた式の、$f$ の値の等式 |
//! | $\{x\in(0,\infty)\mid x^x=1\}$ | 底が正の $u^v=1$ は $u=1\lor v=0$ |

use super::letters::always_equal;
use super::{integer, Ask, Found};
use crate::exact::vanish::Zero;
use crate::functions::Func;
use crate::generic::Scan;
use crate::parser::{BinOp, Expr, Tok};
use crate::views::set_of_sets::{matching, split};

/// 空白を除いた文
fn tight(t: &str) -> String {
    t.chars().filter(|c| !c.is_whitespace()).collect()
}

/// 小数部分と読んだ波括弧を、ふつうの括弧に
pub(super) fn braces(ask: &Ask) -> Option<Found> {
    const HEAD: &str = "@fracpart(";
    if !ask.source.contains(HEAD) || !ask.source.contains("@diff(") && !ask.source.contains("@int(") {
        return None;
    }
    let text = ask.source.replace(HEAD, "(");
    let (l, r) = text.split_once('=').filter(|(_, r)| !r.contains('='))?;
    let names = crate::expand::names();
    let read = |t: &str| crate::parser::parse_with(t.trim(), &names).ok();
    let (l, r) = (read(l)?, read(r)?);
    let letters = super::free(&l, ask.params);
    const WHY: &str = "波括弧 { } は、小数部分でなく、ふつうの括弧と読みました";
    match always_equal(&l, &r, &letters, ask.params) {
        Zero::Always(_) => Found::yes(format!("{WHY}。両辺の決まるどの値でも")),
        Zero::Never(at, _) if !at.is_empty() => Found::no(format!("{WHY}。反例: {}", crate::exact::vanish::point_text(&at))),
        _ => None,
    }
}

/// 負の数の、分母が奇数の分数乗を、実数の根に
pub(super) fn real_root(ask: &Ask) -> Option<Found> {
    let f = ask.formula?;
    let hit = std::cell::Cell::new(false);
    let root = |e: &Expr| {
        let Expr::Bin(BinOp::Pow, a, n) = e else { return None };
        let Expr::Bin(BinOp::Div, p, q) = &**n else { return None };
        let (p, q) = (integer(p)?, integer(q).filter(|q| q % 2 == 1 && *q > 1)?);
        let mut names = Vec::new();
        a.collect_vars(&mut names);
        if !names.is_empty() || super::value_at(a, &[], ask.params)? >= 0.0 {
            return None;
        }
        hit.set(true);
        Some(Expr::Bin(BinOp::Pow, Box::new(Expr::Call(Func::Surd, vec![(**a).clone(), Expr::Num(q as f64)])), Box::new(Expr::Num(p as f64))))
    };
    let open = f.rewrite_exprs(&|e| Some(e.rewrite(&root)));
    if !hit.get() {
        return None;
    }
    let truth = crate::belongs::holds(&open, ask.params)?;
    // 主値は e^{iπp/q}|a|^{p/q} で、実数にならない
    Some(Found { truth, why: format!("分母が奇数の分数乗は、実数の根（(−8)^(1/3) = −2）と読みました。複素数の主値と読むと実数にならないので、{}", if truth { "成り立ちません" } else { "どちらの読みでも成り立ちません" }) })
}

/// $Hf(a,b)$ をヘッセ行列 $H_f(a,b)$ に
pub(super) fn hessian(ask: &Ask) -> Option<Found> {
    let s = Scan::new(ask.source)?;
    let defined = |n: &str| matches!(crate::expand::current_defs().get(n), Some(crate::expand::Def::Function { args, .. }) if args.len() > 1);
    let at = (0..s.len_tokens()).find(|k| {
        matches!((s.tok(*k), s.tok(k + 1), s.tok(k + 2)), (Some(Tok::Var(h)), Some(Tok::Var(f)), Some(Tok::LParen)) if h == "H" && defined(f)) && !ask.params.contains_key("H") && !crate::expand::is_defined("H")
    })?;
    let Some(Tok::Var(f)) = s.tok(at + 1) else { return None };
    let text = format!("{}H_({f}){}", s.chars(0, s.start(at)), s.from(at + 2));
    let truth = reread(&text, ask)?;
    Some(Found { truth, why: format!("H{f} は、{f} のヘッセ行列（2 階の偏導関数を並べた行列）と読みました") })
}

/// 書き直した文を、ふつうの 1 行として読んだ真偽
fn reread(text: &str, ask: &Ask) -> Option<bool> {
    crate::expand::isolated(|| {
        let plot = crate::equation::compile_one(text, ask.params, &crate::equation::Space::standard()).ok()?;
        let k = crate::expand::kind_label().unwrap_or_else(|| plot.kind_label());
        if k.starts_with("成り立つ（真）") {
            Some(true)
        } else if k.starts_with("成り立たない（偽）") {
            Some(false)
        } else {
            None
        }
    })
}

/// 名前と変数が `u(x)` の行の、上にある積分方程式 $u(x)=\cdots\int\cdots u(y)\,dy$ の右辺
fn equation_above(source: &str) -> Option<(String, String, String)> {
    let (head, right) = source.split_once('=').filter(|(_, r)| !r.contains('='))?;
    let head = tight(head);
    let (name, x) = head.strip_suffix(')')?.split_once('(')?;
    if name.chars().count() != 1 || x.chars().count() != 1 || right.contains(&format!("{name}(")) {
        return None;
    }
    let found = super::lines().into_iter().take_while(|l| l.trim() != source.trim()).find_map(|l| {
        let (h, r) = l.split_once('=')?;
        (tight(h) == head && r.contains("@int(") && r.contains(&format!("{name}("))).then(|| r.to_string())
    })?;
    Some((name.to_string(), x.to_string(), found))
}

/// 積分方程式で決めた関数の、2 つ目の行か
pub(super) fn solution_row(source: &str) -> bool {
    source.contains('(') && equation_above(source).is_some()
}

/// 積分方程式で決めた $u$ の、もう 1 つの行 $u(x)=\frac65x$
pub(super) fn substituted(ask: &Ask) -> Option<Found> {
    let (_, right) = ask.source.split_once('=')?;
    let (name, x, equation) = equation_above(ask.source)?;
    let names: Vec<String> = crate::expand::names().into_iter().filter(|n| *n != name).collect();
    let value = crate::parser::parse_with(right.trim(), &names).ok()?;
    // u(y) を、右辺の x を y に替えた式に
    let s = Scan::new(&equation)?;
    let (mut out, mut from) = (String::new(), 0);
    let mut k = 0;
    while k < s.len_tokens() {
        if s.tok(k) == Some(&Tok::Var(name.clone())) {
            let end = s.close(k + 1).filter(|_| s.tok(k + 1) == Some(&Tok::LParen))?;
            let inner = s.chars(s.end(k + 1), s.start(end));
            let own = Scan::new(right.trim())?;
            let mut put = String::new();
            let mut at = 0;
            for j in (0..own.len_tokens()).filter(|j| own.tok(*j) == Some(&Tok::Var(x.clone()))) {
                put += &own.chars(at, own.start(j));
                put += &format!("({inner})");
                at = own.end(j);
            }
            put += &own.chars(at, own.len());
            out += &s.chars(from, s.start(k));
            out += &format!("({put})");
            from = s.end(end);
            k = end;
        }
        k += 1;
    }
    out += &s.chars(from, s.len());
    let side = crate::parser::parse_with(out.trim(), &names).ok()?;
    match always_equal(&value, &side, std::slice::from_ref(&x), ask.params) {
        Zero::Always(false) => Found::yes(format!("この式を、上の積分方程式の右辺の {name} に入れると、同じ式に戻ります")),
        Zero::Never(at, v) => Found::no(format!("この式を、上の積分方程式に入れると、{} で 左 − 右 = {} になり、方程式を満たしません", crate::exact::vanish::point_text(&at), crate::critical::num_text(v))),
        _ => None,
    }
}

/// 作用素 $(T_hf)(x)=f(x+h)$ の行: 名前・添字の文字・関数の文字・点の文字・右辺
struct Operator {
    name: String,
    index: String,
    f: String,
    x: String,
    body: String,
}

fn operators(src: &str) -> Vec<Operator> {
    src.lines()
        .filter_map(|l| {
            let (h, body) = l.split_once('=').filter(|(_, r)| !r.contains('='))?;
            let h = tight(h);
            // (T_(h)f)(x)
            let (head, x) = h.strip_prefix('(')?.strip_suffix(')')?.split_once(")(")?;
            let (name, rest) = head.split_once("_(")?;
            let (index, f) = rest.split_once(')')?;
            let one = |t: &str| t.chars().count() == 1 && t.chars().all(|c| c.is_ascii_alphabetic());
            ([name, index, f, x].iter().all(|t| one(t)) && !body.contains(['@', '⦃', ','])).then(|| Operator { name: name.into(), index: index.into(), f: f.into(), x: x.into(), body: body.trim().to_string() })
        })
        .collect()
}

/// 字句の名前 `from` を、括弧つきの `to` に
fn put(text: &str, from: &str, to: &str) -> Option<String> {
    let s = Scan::new(text)?;
    let (mut out, mut at) = (String::new(), 0);
    for k in (0..s.len_tokens()).filter(|k| s.tok(*k) == Some(&Tok::Var(from.to_string()))) {
        out += &s.chars(at, s.start(k));
        out += &format!("({to})");
        at = s.end(k);
    }
    Some(out + &s.chars(at, s.len()))
}

/// 作用素を掛けた関数 `what`（`f`・`T_1(T_4f)`・`(T_4f)`）の、点 `at` での値の文
fn applied(what: &str, at: &str, ops: &[Operator], depth: u8) -> Option<String> {
    let what = crate::views::set_of_sets::bare(what).trim();
    if depth > 6 {
        return None;
    }
    if what.chars().count() == 1 {
        return Some(format!("{what}({at})"));
    }
    let op = ops.iter().find(|o| what.starts_with(&format!("{}_", o.name)))?;
    let rest = &what[op.name.len() + 1..];
    let (index, inner) = if rest.starts_with('(') {
        let end = matching(rest)?;
        (rest[1..end].to_string(), &rest[end + 1..])
    } else {
        let end = rest.find(|c: char| !c.is_ascii_digit()).filter(|k| *k > 0)?;
        (rest[..end].to_string(), &rest[end..])
    };
    // 右辺の f(u) を、中の関数の u での値に。先に h・x を入れる
    let body = put(&put(&op.body, &op.index, &index)?, &op.x, at)?;
    let s = Scan::new(&body)?;
    let (mut out, mut from, mut k) = (String::new(), 0, 0);
    while k < s.len_tokens() {
        if s.tok(k) == Some(&Tok::Var(op.f.clone())) {
            let end = s.close(k + 1).filter(|_| s.tok(k + 1) == Some(&Tok::LParen))?;
            out += &s.chars(from, s.start(k));
            out += &format!("({})", applied(inner, &s.chars(s.end(k + 1), s.start(end)), ops, depth + 1)?);
            from = s.end(end);
            k = end;
        }
        k += 1;
    }
    Some(out + &s.chars(from, s.len()))
}

pub(super) fn operators_opened(src: &str, row: &str, params: &crate::eval::Params) -> Option<String> {
    if !row.contains("_") || !row.contains(")(") || !row.contains('=') || row.contains(['@', '⦃', '⇒', '⇔', '∈', ';']) {
        return None;
    }
    let ops = operators(src);
    if ops.is_empty() || src.lines().any(|l| l.trim() == row.trim() && operators(l).len() == 1) {
        return None;
    }
    // 掛ける関数は、どの行でも決めていない f・g・h
    let free = |n: char| "fghFGu".contains(n) && !params.contains_key(&n.to_string()) && !src.lines().any(|l| l.trim_start().starts_with(n) && l.contains('=') || l.contains(&format!("@arrow {n}")));
    let sides = split(row, |c| c == '=');
    let [l, r] = sides.as_slice() else { return None };
    let open = |side: &str| -> Option<(String, bool)> {
        // (…)(x) の並びを、値の文に
        let t = tight(side);
        let (mut out, mut k, mut found) = (String::new(), 0, false);
        while k < t.len() {
            let rest = &t[k..];
            if let Some(end) = rest.starts_with('(').then(|| matching(rest)).flatten() {
                let after = &rest[end + 1..];
                let own = crate::views::set_of_sets::bare(&rest[..=end]);
                if let Some(stop) = after.starts_with('(').then(|| matching(after)).flatten().filter(|_| ops.iter().any(|o| own.starts_with(&format!("{}_", o.name)))) {
                    if !own.trim_end_matches(')').chars().last().is_some_and(free) {
                        return None;
                    }
                    out += &format!("({})", applied(own, &after[1..stop], &ops, 0)?);
                    k += end + 1 + stop + 1;
                    found = true;
                    continue;
                }
            }
            let c = rest.chars().next()?;
            out.push(c);
            k += c.len_utf8();
        }
        Some((out, found))
    };
    let ((a, p), (b, q)) = (open(l)?, open(r)?);
    if !p && !q {
        return None;
    }
    let text = format!("{a}={b}");
    let found = crate::expand::isolated(|| super::letters::function_rows(&text, params, true));
    let Some(f) = found else { return Some(text) };
    let kind = format!("{}。作用素を、定義の式に開いて比べました。{}", if f.truth { "成り立つ（真）" } else { "成り立たない（偽）" }, f.why);
    Some(crate::derivatives::answer(crate::derivatives::Answer { kind, latex: String::new() }))
}

/// 集合の条件 $u^v=1$（$u>0$）を $u=1\lor v=0$ に
pub(super) fn unit_power(ask: &Ask) -> Option<Found> {
    // ⦃x∣(x∈(0,∞))∧(x^(x)=1)⦄=…
    let t = tight(ask.source);
    let rest = t.strip_prefix('⦃')?;
    let (x, rest) = rest.split_once('∣')?;
    let rest = rest.strip_prefix(&format!("({x}∈(0,"))?;
    let (hi, rest) = rest.split_once("))∧(")?;
    let power = rest.strip_prefix(&format!("{x}^("))?;
    let end = matching(&format!("({power}"))?;
    let v = &power[..end - 1];
    let after = power[end..].strip_prefix("=1)⦄")?;
    let text = format!("⦃{x}∣({x}∈(0,{hi}))∧(({x}=1)∨(({v})=0))⦄{after}");
    let truth = reread(&text, ask)?;
    Some(Found { truth, why: format!("{x} > 0 では、{x}^({v}) = 1 は {v}·ln {x} = 0、つまり {x} = 1 か {v} = 0 と同じです").replace(&format!("は {v}·ln"), &if v.len() > 1 { format!("は ({v})·ln") } else { format!("は {v}·ln") }) })
}
