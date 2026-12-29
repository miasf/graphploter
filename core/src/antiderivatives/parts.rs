//! 関数 $f,g$ で書いた $\int f\,dg$ を、$\int f(x)g'(x)\,dx$ に直す。
//!
//! | 書き方 | 読み |
//! |---|---|
//! | $\int f(x)\,dg(x)$・$\int f(x)\,d(g(x)^2)$（決めていない $f,g$） | $\int f(x)\cdot\frac d{dx}(\dots)\,dx$ |
//! | $\int f\,dg$（$f(x)=\dots$・$g(x)=\dots$ の行がある） | $\int f(x)g'(x)\,dx$。式の中の $f,g$ も $f(x),g(x)$ |
//! | $\int u\,dv=uv-\int v\,du$（$u,v$ のどちらでも積む式） | $u,v$ は同じ変数の関数 |

use super::formal::LETTERS;
use super::read::Ctx;
use crate::generic::Scan;
use crate::parser::{Rel, Tok};
use crate::views::{unwritten, written};

struct Integral {
    /// `@int` から中身の終わりまで（字の位置）
    from: usize,
    to: usize,
    var: String,
    body: String,
}

fn integrals(s: &Scan) -> Vec<Integral> {
    (0..s.len_tokens())
        .filter(|k| matches!(s.tok(*k), Some(Tok::Op(o)) if o == "int"))
        .filter_map(|k| {
            let close = s.close(k + 1).filter(|_| s.tok(k + 1) == Some(&Tok::LParen))?;
            let end = s.close(close + 1).filter(|_| s.tok(close + 1) == Some(&Tok::LParen))?;
            let [var] = <[String; 1]>::try_from(s.arguments(k + 1, close)).ok()?;
            Some(Integral { from: s.start(k), to: s.end(end), var: unwritten(&var), body: s.chars(s.end(close + 1), s.start(end)) })
        })
        .collect()
}

/// 名前だけで書いた関数を `f(x)` に
fn called(text: &str, var: &str, function: &dyn Fn(&str) -> bool) -> Option<String> {
    let s = Scan::new(text)?;
    let (mut out, mut at) = (String::new(), 0);
    for k in 0..s.len_tokens() {
        let Some(Tok::Var(n)) = s.tok(k) else { continue };
        let after = s.after_primes(k);
        if function(n) && s.tok(after) != Some(&Tok::LParen) {
            let end = s.end(after - 1);
            out.push_str(&s.chars(at, end));
            out.push_str(&format!("({})", written(var)));
            at = end;
        }
    }
    out.push_str(&s.chars(at, s.len()));
    Some(out)
}

/// 中身 `f(x) d(g(x))` の、`d` の前と、`d` の中
fn differential(body: &str) -> Option<(String, String)> {
    let s = Scan::new(body)?;
    let n = s.len_tokens();
    let k = (0..n).rev().find(|k| s.tok(*k) == Some(&Tok::Var("d".into())) && s.close(k + 1) == Some(n - 1))?;
    let mut depth = 0;
    let sum = (0..k).any(|j| {
        depth += i32::from(matches!(s.tok(j), Some(Tok::LParen))) - i32::from(matches!(s.tok(j), Some(Tok::RParen)));
        depth == 0 && matches!(s.tok(j), Some(Tok::Plus | Tok::Minus))
    });
    (!sum).then(|| (s.until(k).trim().to_string(), s.chars(s.end(k + 1), s.start(n - 1))))
}

/// 決めていない関数の呼び出し `g(x)` の引数の文字（1 つに決まるときだけ）
fn argument(text: &str, ctx: &Ctx) -> Option<String> {
    let s = Scan::new(text)?;
    let mut found: Vec<String> = Vec::new();
    for k in 0..s.len_tokens() {
        let Some(Tok::Var(n)) = s.tok(k) else { continue };
        let open = s.after_primes(k);
        if !LETTERS.contains(&n.as_str()) || !ctx.open(n) || s.tok(open) != Some(&Tok::LParen) {
            continue;
        }
        let (Some(Tok::Var(v)), Some(Tok::RParen)) = (s.tok(open + 1), s.tok(open + 2)) else { return None };
        if !found.contains(v) {
            found.push(v.clone());
        }
    }
    <[String; 1]>::try_from(found).ok().map(|[v]| v)
}

/// 書き直した行（直す所が無ければ None）
pub(super) fn opened(line: &str, ctx: &Ctx) -> Option<String> {
    if !line.contains("@int(") {
        return None;
    }
    let s = Scan::new(line)?;
    let list = integrals(&s);
    let mut names: Vec<String> = list.iter().map(|i| i.var.clone()).filter(|v| v != "auto").collect();
    names.sort();
    names.dedup();
    // ∫u dv = uv − ∫v du: 積む文字どうしが、互いの中身にいる等式
    let equal = (0..s.len_tokens()).any(|k| s.tok(k) == Some(&Tok::Rel(Rel::Eq)));
    let like = |v: &String| (LETTERS.contains(&v.as_str()) || matches!(v.as_str(), "v" | "w")) && ctx.open(v);
    let inside = |v: &String, w: &String| list.iter().any(|i| i.var == *v && super::read::letters(&i.body).contains(w));
    let known = s.names();
    let free = ["x", "t", "s"].into_iter().find(|v| ctx.open(v) && !known.iter().any(|n| n == v));
    if let ([a, b], true, Some(x)) = (names.as_slice(), equal, free) {
        if like(a) && like(b) && inside(a, b) && inside(b, a) {
            return rewritten(line, x, &|n| n == a || n == b);
        }
    }
    // f(x)=…・g(x)=… の行がある ∫f dg
    if let Some(v) = names.iter().find(|v| ctx.function(v)) {
        let x = ctx.lines.iter().find_map(|l| crate::parser::definition_head(l).filter(|h| h.0 == *v && h.1.len() == 1).map(|h| h.1[0].clone()))?;
        return rewritten(line, &x, &|n| ctx.function(n));
    }
    // ∫f(x) d(g(x))
    let (mut out, mut at, mut any) = (String::new(), 0, false);
    for i in list.iter().filter(|i| i.var == "auto") {
        let Some((front, inner)) = differential(&i.body) else { continue };
        let Some(x) = argument(&inner, ctx).filter(|_| i.from >= at) else { continue };
        let front = if front.is_empty() { "1".into() } else { front };
        out.push_str(&s.chars(at, i.from));
        out.push_str(&format!("@int({0})(({front})*(@diff({0}) ({inner})))", written(&x)));
        at = i.to;
        any = true;
    }
    out.push_str(&s.chars(at, s.len()));
    any.then_some(out)
}

/// 積む文字の関数 `v` を `v(x)` に、`@int(v)(u)` を `@int(x)(u(x) v'(x))` に
fn rewritten(line: &str, x: &str, function: &dyn Fn(&str) -> bool) -> Option<String> {
    let s = Scan::new(line)?;
    let (mut out, mut at) = (String::new(), 0);
    for i in integrals(&s).into_iter().filter(|i| function(&i.var)) {
        if i.from < at {
            return None;
        }
        out.push_str(&called(&s.chars(at, i.from), x, function)?);
        let body = called(&i.body, x, function)?;
        out.push_str(&format!("@int({0})(({body})*{1}'({0}))", written(x), written(&i.var)));
        at = i.to;
    }
    out.push_str(&called(&s.chars(at, s.len()), x, function)?);
    Some(out)
}
