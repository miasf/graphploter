//! 零点の重複度（位数）$\operatorname{ord}_{z=a}f$ と、その定義の式。
//!
//! | 書き方 | 読み |
//! |---|---|
//! | $\operatorname{ord}_{z=a}f$・$\operatorname{ord}_af$・$\operatorname{ord}_{\lambda=0}F(p+\lambda v)$・$\operatorname{mult}$ | $a$ のまわりの展開の、一番低い次数（極なら負の数） |
//! | $\operatorname{ord}(f,a)$ | $\operatorname{ord}_af$ と同じ |
//! | $\sum_k\operatorname{ord}_{z_k}f$・$\sum_{f(a)=0}\operatorname{ord}_af$・$\forall k\in\{1,2\}\ \operatorname{ord}_kf=k$ | 番号・点を 1 つずつ入れる（[`super::order_sums`]） |
//! | $\operatorname{ord}_pF$（$F$ は文字 2 つ以上の多項式、$p$ は点） | $p$ のまわりの、一番低い次数の部分の次数 |
//! | $f(z)=z^kg(z)$、$g(a)\ne0$（$\exists g$ があってもよい。$g$ を決めた行があれば、その $g$） | $a$ のまわりで正則な $g$ が、そう取れるか |
//! | $\min\{k\in\mathbb N\mid f^{(k)}(a)\ne0\}$ | 展開の、番号の範囲の中で一番低い次数 |
//! | $\oint_{\lvert\lambda\rvert=1}\frac{g'(\lambda)}{g(\lambda)}\,d\lambda$ | 積分の文字が $z,w$ でない周回積分。文字を $z$ に替えて、今までの道へ |
//!
//! - 位数は、先頭の係数が 0 でないと厳密に分かったときだけ答える。係数に文字が残れば、その文字の値で変わると言う
//! - $p$ 進の付値 $\operatorname{ord}_p(n)$・法の位数 $\operatorname{ord}_n(a)$ とは、引数が関数か、添字に $=$ があるかで分ける

use fieldnum::trees::CollectTree as _;
use super::field::Poly;
use super::normals::function;
use super::pieces::{fraction, Pc};
use crate::complex_rows::{sym, term_of, words, Page, Told};
use crate::exact::assume::Props;
use crate::exact::laurent_value::{at, At};
use crate::exact::term::{add, mul, pow, sub, Term};
use crate::exact::{commands, solve, vanish, winding};
use crate::generic::Scan;
use crate::parser::{Rel, Tok};
use crate::views::set_of_sets::{bare, matching, name_of, split};
use crate::views::singular::numbers::Cx;

/// 上付きの指数
fn raised(k: i64) -> String {
    k.to_string().chars().map(|c| match c { '-' => '⁻', '1' => '¹', '2' => '²', '3' => '³', c => char::from_u32(0x2070 + c.to_digit(10).unwrap_or(0)).unwrap_or(c) }).collect()
}

fn screen(n: &str) -> String {
    crate::expand::screen_name(n)
}

/// 1 つの文字の関数の、引数の名前
pub(super) fn single(page: &Page, name: &str) -> Option<String> {
    let (args, _) = page.function(name)?;
    let [a] = args.as_slice() else { return None };
    Some(a.clone())
}

/// 文の中の、引数を書いていない 1 変数の関数の名前に `(var)` を付ける（$fg$・$f'$ も）。どの関数の引数の文字だったかも
fn with_argument(page: &Page, text: &str, var: Option<&str>) -> Option<(String, Option<String>)> {
    let s = Scan::new(text)?;
    let (mut out, mut from, mut letter) = (String::new(), 0, None);
    for k in 0..s.len_tokens() {
        // 引数の無い sin・exp
        if matches!(s.tok(k), Some(Tok::Func(_))) && k + 1 == s.len_tokens() {
            let v = letter.clone().or_else(|| var.map(String::from)).unwrap_or_else(|| "z".into());
            out.push_str(&s.chars(from, s.len()));
            out.push_str(&format!("({})", crate::views::written(&v)));
            return Some((out, Some(v)));
        }
        let Some(Tok::Var(n)) = s.tok(k) else { continue };
        let next = s.after_primes(k);
        let Some(a) = single(page, n) else { continue };
        if s.tok(next) == Some(&Tok::LParen) {
            continue;
        }
        let v = var.map(String::from).unwrap_or_else(|| letter.clone().unwrap_or_else(|| a.clone()));
        let end = s.end(next - 1);
        out.push_str(&s.chars(from, end));
        out.push_str(&format!("({})", crate::views::written(&v)));
        from = end;
        letter.get_or_insert(v);
    }
    out.push_str(&s.chars(from, s.len()));
    Some((out, letter))
}

/// 行の中の `ord_{z=a} E` 1 つ
struct Found {
    /// 書いてある所（字の番号）
    start: usize,
    end: usize,
    /// 添字に書いた文字
    letter: Option<String>,
    at: String,
    body: String,
}

/// 字句 `k` の `ord` から
fn read(s: &Scan, k: usize) -> Option<Found> {
    if !matches!(s.tok(k), Some(Tok::Var(n)) if n == "ord" || n == "mult") || s.tok(k + 1) != Some(&Tok::Sub) {
        return None;
    }
    let (index, first) = if s.tok(k + 2) == Some(&Tok::LParen) {
        let e = s.close(k + 2)?;
        (s.chars(s.end(k + 2), s.start(e)), e + 1)
    } else {
        s.tok(k + 2)?;
        (s.chars(s.start(k + 2), s.end(k + 2)), k + 3)
    };
    let (letter, at) = match split(&index, |c| c == '=')[..] {
        [a, b] => (Some(name_of(a)?), b.trim().to_string()),
        [_] => (None, index.trim().to_string()),
        _ => return None,
    };
    // 引数の終わり: 括弧の外の関係・+ − ・論理の記号・次の ord
    let n = s.len_tokens();
    let mut j = first;
    while j < n {
        match s.tok(j)? {
            Tok::LParen => j = s.close(j)?,
            Tok::Var(n) if j > first && (n == "ord" || n == "mult") => break,
            Tok::Plus | Tok::Minus if j == first => {}
            Tok::Plus | Tok::Minus | Tok::Rel(_) | Tok::Comma | Tok::RParen | Tok::Sym(_) => break,
            // 書いた掛け算の記号は、引数の外（ord_0 f · ord_0 g）
            Tok::Star if s.chars(s.end(j - 1), s.start(j + 1)).contains(['*', '·']) => break,
            _ => {}
        }
        j += 1;
    }
    (j > first).then(|| Found { start: s.start(k), end: s.end(j - 1), letter, at, body: s.chars(s.start(first), s.end(j - 1)) })
}

/// 点 $a$ のまわりの、先頭の次数と係数。積とべきは因子ごとに、多項式は係数の並びで（展開を打ち切らない）
pub(super) fn first(t: &Term, var: &str, a: &Term) -> Option<(i64, Term)> {
    match t {
        t if !solve::contains(t, var) => (!vanish::vanishes(t)).then(|| (0, t.clone())),
        Term::Mul(v) => v.iter().try_fold((0, Term::one()), |s, f| { let (k, c) = first(f, var, a)?; Some((s.0 + k, mul(vec![s.1, c]))) }),
        Term::Pow(b, e) if e.as_rat().is_some_and(|q| q.is_int()) => {
            let n = i64::try_from(crate::exact::num::as_int(e.as_rat()?)?).ok()?;
            let (k, c) = first(b, var, a)?;
            Some((k.checked_mul(n)?, pow(c, Term::int(n))))
        }
        t => {
            let near = || crate::exact::diff::subst(t, var, &add(vec![a.clone(), sym(var)]));
            if let Some(c) = solve::poly_in(t, var).and_then(|_| solve::poly_in(&commands::expand(&near()), var)) {
                // 係数に文字が残れば、0 かどうかは文字の値で変わる（先頭の候補を返し、呼ぶ側が言う）
                return c.into_iter().enumerate().find(|(_, c)| !vanish::vanishes(c)).map(|(k, c)| (k as i64, c));
            }
            // 和: 次数がいちばん低い項の係数の和が 0 でなければ、それが先頭
            if let Term::Add(v) = t {
                if let Some(parts) = v.iter().map(|x| first(x, var, a)).collect::<Option<Vec<_>>>() {
                    let k = parts.iter().map(|p| p.0).min()?;
                    let c = add(parts.into_iter().filter(|p| p.0 == k).map(|p| p.1).collect());
                    if !vanish::vanishes(&c) {
                        return Some((k, c));
                    }
                }
            }
            let k = match at(t, var, a)? { At::Regular(_, k) => k, At::Pole(k) => -k };
            winding::order(t, var, a).filter(|l| l.0 == k)
        }
    }
}

/// 位数と、説明の文
fn order(page: &Page, f: &Found) -> Option<Result<(i64, String, Vec<String>), String>> {
    let body = bare(f.body.trim()).trim().to_string();
    if body.is_empty() {
        return None;
    }
    // 多項式 F と点 p
    if let (None, Some((args, p))) = (&f.letter, name_of(&body).and_then(|n| function(page, &n))) {
        return Some(lowest(page, &args, &p, &f.at, &body));
    }
    let (text, own) = with_argument(page, &body, f.letter.as_deref())?;
    let mut names = Scan::new(&text)?.names();
    names.retain(|n| page.free(n) && n != "Re" && n != "Im");
    // 書いてある文字が複素数の文字 1 つだけなら、その文字で
    let usual = || names.iter().find(|n| matches!(n.as_str(), "z" | "w" | "zeta" | "lambda")).cloned();
    let var = f.letter.clone().or(own).or_else(usual)?;
    // この行自身や、ほかの ord の行は定義でない
    let page = &Page { lines: page.lines.iter().filter(|l| !l.contains("{ord}") && !l.contains("{mult}")).cloned().collect(), params: page.params };
    let letters: Vec<(&str, Term, Props)> = std::iter::once((var.as_str(), sym(&var), Props::NONE)).chain(names.iter().filter(|n| **n != var).map(|n| (n.as_str(), sym(n), Props::NONE))).collect();
    let term = page.with(&text, |t| {
        let e = crate::parser::parse_with(t, &crate::expand::names()).map_err(|e| e.to_string())?;
        // 点の引数 F(p+λv) は、成分に開いてから
        term_of(&e, &letters, page.params).or_else(|w| crate::expand::expand(&e, page.params).map_err(|_| w).and_then(|e| term_of(&e, &letters, page.params)))
    });
    let term = match term { Ok(t) => t, Err(e) => return Some(Err(e)) };
    let point = match page.term(&f.at, &[]) { Ok(p) if p.is_number() => p, Ok(_) => return Some(Err("ord の添字の点が、数になりません".into())), Err(e) => return Some(Err(e)) };
    let of = |n: &str| if name_of(&body).is_some() { format!("{}({}) ", screen(&body), screen(n)) } else { "この式".to_string() };
    let place = format!("{} = {}", screen(&var), words(&point));
    if vanish::vanishes(&commands::expand(&term)) {
        return Some(Err(format!("{}は恒等的に 0 なので、{place} での位数は有限の数になりません（ord = ∞ と決めることがあります）", of(&var))));
    }
    let undecided = || if crate::exact::laurent_value::essential(&term, &var, &point) {
        format!("{}の {place} は真性特異点（まわりの展開に負のべきの項が限り無く続く点）なので、位数はありません", of(&var))
    } else {
        format!("{}の {place} での位数を決められません（√ や log の分岐点のように、まわりで整数のべきの級数に展開できない形か、先頭の係数が 0 か決まりません）", of(&var))
    };
    let Some((k, lead)) = first(&term, &var, &point) else { return Some(Err(undecided())) };
    let lead = Some(crate::complex_rows::neat(&lead));
    if let Some(c) = lead.as_ref().filter(|c| !c.is_number()) {
        return Some(Err(format!("{place} での位数は、{} ≠ 0 なら {k} ですが、0 になる文字の値では変わります", words(c))));
    }
    let short = |t: &Term| { let w = words(t); if w.contains([' ', '+', '−', '/']) { format!("({w})") } else { w } };
    let base = if point.is_zero() { screen(&var) } else if words(&point).starts_with('−') { format!("({} + {})", screen(&var), words(&crate::complex_rows::neat(&crate::exact::term::neg(point.clone())))) } else { format!("({} − {})", screen(&var), short(&point)) };
    let power = match k { 1 => base, k => format!("{base}{}", raised(k)) };
    let shape = lead.map_or(String::new(), |c| {
        let c = words(&c);
        let c = match c.as_str() { "1" => String::new(), "−1" => "−".into(), c if c.contains([' ', '+']) => format!("({c}) "), c => format!("{c} ") };
        format!("、先頭の項が {c}{power}")
    });
    let why = match k {
        0 => format!("{}は {place} で正則で、0 でもないので、位数は 0 です", of(&var)),
        k if k > 0 => format!("{place} のまわりの展開は{shape} なので、{place} は {k} 位の零点（重複度 {k}）です").replace("は、先頭", "は先頭"),
        k => format!("{place} のまわりの展開は{shape} なので、{place} は {} 位の極です（位数 {}）", -k, format!("{k}").replace('-', "−")).replace("は、先頭", "は先頭"),
    };
    let used = Scan::new(&format!("{text} , {}", f.at)).map_or(Vec::new(), |s| s.names()).into_iter().filter(|n| page.taken(n)).collect();
    Some(Ok((k, why, used)))
}

/// 多項式 $F$ の点 $p$ での重複度（$p$ のまわりの、一番低い次数）
fn lowest(page: &Page, args: &[String], f: &Pc, at: &str, name: &str) -> Result<(i64, String, Vec<String>), String> {
    let n = args.len();
    let texts = {
        let t = at.trim();
        let t = name_of(t).and_then(|n| page.value(&n)).unwrap_or_else(|| t.to_string());
        let t = t.trim();
        if !t.starts_with('(') || matching(t) != Some(t.len() - 1) {
            return Err(format!("{} は {n} 個の文字の関数なので、添字には点（成分 {n} 個の組）を書いてください。向き v に沿った重複度なら ord_(λ=0) {0}(p+λv) です", screen(name)));
        }
        split(&t[1..t.len() - 1], |c| c == ',').into_iter().map(str::to_string).collect::<Vec<_>>()
    };
    if texts.len() != n {
        return Err(format!("{} は {n} 個の文字の関数ですが、点の成分は {} 個です", screen(name), texts.len()));
    }
    let p: Vec<Cx> = texts.iter().map(|t| page.with(t, |t| {
        let e = crate::parser::parse_with(t, &crate::expand::names()).map_err(|e| e.to_string())?;
        Ok(crate::expand::expand(&e, page.params).ok().and_then(|e| fraction(&e, &[], page.params)?.poly()?.as_constant()))
    }).ok().flatten()).collect::<Option<_>>().ok_or("点の成分を、有理数と平方根の数で表せません")?;
    let into: Vec<Pc> = p.iter().enumerate().map(|(k, c)| Poly::var(n, k).add(&Poly::constant(n, c.clone()))).collect();
    let near = f.composed(&into, n);
    let Some(d) = near.t.keys().map(|e| e.iter().sum::<u32>()).min() else {
        return Err(format!("{} は恒等的に 0 なので、位数は有限の数になりません", screen(name)));
    };
    let low = Poly { n, t: near.t.iter().filter(|(e, _)| e.iter().sum::<u32>() == d).map(|(e, c)| (e.clone(), c.clone())).collect_tree() };
    let faces: Vec<String> = args.iter().zip(&p).map(|(a, c)| if *c == Cx::zero() { screen(a) } else { format!("({} − ({}))", screen(a), super::pieces::number(c)) }).collect();
    let used = Scan::new(at).map_or(Vec::new(), |s| s.names()).into_iter().filter(|n| page.taken(n)).chain([name.to_string()]).collect();
    Ok((i64::from(d), format!("点のまわりで一番低い次数の部分は {} で、その次数が {} のこの点での重複度です（向き v に沿った重複度 ord_(λ=0) {1}(p+λv) は、この数以上）", super::pieces::text(&low, &faces), screen(name)), used))
}

/// 引数が関数か（$p$ 進の付値・法の位数でないか）
fn analytic(page: &Page, f: &Found) -> bool {
    if f.letter.is_some() {
        return true;
    }
    let Some(s) = Scan::new(&f.body) else { return false };
    let names = s.names();
    if matches!((s.len_tokens(), s.tok(0)), (1, Some(Tok::Func(_)))) {
        return true;
    }
    let bare_function = (0..s.len_tokens()).any(|k| matches!(s.tok(k), Some(Tok::Var(n)) if s.tok(s.after_primes(k)) != Some(&Tok::LParen) && page.function(n).is_some()));
    bare_function || names.iter().any(|n| matches!(n.as_str(), "z" | "zeta" | "lambda") && page.free(n)) && Scan::new(&f.at).is_some_and(|s| s.names().iter().all(|n| page.taken(n)))
}

/// 関数と点を並べた `{ord}(f,a)` を、`{ord}_(a)(f)` に（位数の引数が関数でないものは、そのまま）
pub(super) fn paired(page: &Page, line: &str) -> String {
    let mut out = line.to_string();
    for head in ["{ord}", "{mult}"] {
        let mut from = 0;
        while let Some(k) = out[from..].find(head).map(|k| from + k) {
            let open = k + head.len();
            from = open;
            let gap = out[open..].len() - out[open..].trim_start().len();
            let inner = open + gap;
            if !out[inner..].starts_with('(') {
                continue;
            }
            let Some(end) = matching(&out[inner..]) else { break };
            let args: Vec<String> = split(&out[inner + 1..inner + end], |c| matches!(c, ',' | ';')).into_iter().map(str::to_string).collect();
            let [f, a] = &args[..] else { continue };
            let a = a.split_once('=').map_or(a.as_str(), |x| x.1.trim());
            // 引数が関数か、複素数の文字の式（a や n の並んだ法の位数・群の元の位数でない）
            let own = Scan::new(f).is_some_and(|s| s.names().iter().any(|n| page.function(n).is_some() || matches!(n.as_str(), "z" | "w" | "zeta" | "x") && page.free(n)));
            if own {
                out.replace_range(k..inner + end + 1, &format!("{head}_({a})({f})"));
            }
        }
    }
    out
}

/// 数字の添字 `{ord}_0` を `{ord}_(0)` に（字句では 1 つの名前 `ord0` になる）
fn indexed(line: &str) -> String {
    let mut out = line.to_string();
    for head in ["{ord}_", "{mult}_"] {
        let mut from = 0;
        while let Some(k) = out[from..].find(head).map(|k| from + k + head.len()) {
            let d = out[k..].find(|c: char| !c.is_ascii_digit()).unwrap_or(out.len() - k);
            if d > 0 {
                out = format!("{}({}){}", &out[..k], &out[k..k + d], &out[k + d..]);
            }
            from = k;
        }
    }
    out
}

/// 文の中の ord を、位数の数に
fn replaced(page: &Page, line: &str) -> Option<Result<(String, Told), String>> {
    if !line.contains("{ord}") && !line.contains("{mult}") {
        return None;
    }
    let line = &paired(page, line);
    let line = &match super::order_sums::opened(page, line) { Some(Ok(t)) => t, Some(Err(e)) => return Some(Err(e)), None => line.to_string() };
    let (mut now, mut told, mut any) = (indexed(line), Told::default(), false);
    let mut from = 0;
    loop {
        let s = Scan::new(&now)?;
        let Some(f) = (from..s.len_tokens()).find_map(|k| read(&s, k).map(|f| (k, f))) else { break };
        let (k, f) = f;
        from = k + 1;
        if !analytic(page, &f) {
            continue;
        }
        let (n, why, used) = match order(page, &f)? { Ok(v) => v, Err(e) => return Some(Err(e)) };
        let v = if n < 0 { format!("({n})") } else { n.to_string() };
        now = format!("{}{v}{}{}", s.chars(0, f.start), if s.chars(f.end, s.len()).starts_with(|c: char| c.is_ascii_digit() || c == '(') { "*" } else { "" }, s.chars(f.end, s.len()));
        told.note(why);
        told.uses(used);
        any = true;
    }
    any.then_some(Ok((now, told)))
}

/// `f(z)=z^2 g(z) ∧ g(0)≠0` の部分
struct Split {
    left: String,
    right: String,
    g: String,
    var: String,
    at: String,
}

/// 行の頭の `@exists(g)`・`@forall(z∈ℂ)` を外す
fn heads(line: &str) -> (Vec<String>, &str) {
    let (mut names, mut t) = (Vec::new(), bare(line.trim()).trim());
    while let Some(rest) = t.strip_prefix("@exists").or_else(|| t.strip_prefix("@forall")).map(str::trim_start).filter(|r| r.starts_with('(')) {
        let Some(e) = matching(rest) else { break };
        let own = rest[1..e].split(['∈', ':']).next().unwrap_or("").trim();
        if t.starts_with("@exists") {
            names.extend(name_of(own));
        }
        t = bare(rest[e + 1..].trim().trim_start_matches(':').trim()).trim();
    }
    if let Some(inner) = t.strip_prefix("@mapexists(").and_then(|r| r.strip_suffix(')')) {
        if let Some((_, r)) = split(inner, |c| c == ',').first().map(|h| (h, inner[h.len()..].trim_start_matches(',').trim())) {
            return (names, r);
        }
    }
    (names, t)
}

fn factored(line: &str) -> Option<Split> {
    let (_, t) = heads(line);
    let parts: Vec<&str> = split(t, |c| matches!(c, '∧' | ',')).into_iter().map(str::trim).filter(|p| !p.is_empty()).collect();
    let [a, b] = parts[..] else { return None };
    let (a, b) = (bare(a), bare(b));
    let (eq, ne) = if b.contains('≠') { (a, b) } else { (b, a) };
    let (h, zero) = ne.split_once('≠')?;
    if zero.trim() != "0" {
        return None;
    }
    // g(0)
    let s = Scan::new(h.trim())?;
    let Some(Tok::Var(g)) = s.tok(0) else { return None };
    if s.tok(1) != Some(&Tok::LParen) || s.close(1)? + 1 != s.len_tokens() {
        return None;
    }
    let at = s.chars(s.end(1), s.start(s.len_tokens() - 1));
    let [left, right] = split(eq, |c| c == '=')[..] else { return None };
    // g(z) が右に 1 つ
    let r = Scan::new(right)?;
    let k = r.uses(g).collect::<Vec<_>>();
    let [k] = k[..] else { return None };
    if r.tok(k + 1) != Some(&Tok::LParen) || Scan::new(left)?.uses(g).next().is_some() {
        return None;
    }
    let var = name_of(&r.chars(r.end(k + 1), r.start(r.close(k + 1)?)))?;
    Some(Split { left: left.trim().into(), right: right.trim().into(), g: g.clone(), var, at })
}

/// $f(z)=h(z)g(z)$、$g(a)\ne0$ となる、$a$ のまわりで正則な $g$ があるか
fn split_claim(page: &Page, line: &str) -> Option<Result<(String, Told), String>> {
    if !line.contains('≠') || !line.contains('=') {
        return None;
    }
    let x = factored(line)?;
    if page.params.contains_key(&x.var) {
        return None;
    }
    let page = &Page { lines: page.lines.iter().filter(|l| l.trim() != line.trim() && factored(l).is_none()).cloned().collect(), params: page.params };
    let given = page.function(&x.g).is_some();
    let letters = [(x.var.as_str(), sym(&x.var), Props::NONE)];
    let f = page.term(&x.left, &letters).ok()?;
    if solve::contains(&f, &x.var) == f.is_number() {
        return None;
    }
    let point = page.term(&x.at, &[]).ok().filter(Term::is_number)?;
    let r = Scan::new(&x.right)?;
    let k = r.uses(&x.g).next()?;
    let end = r.close(k + 1)?;
    let put = |t: &str| format!("{}({t}){}", r.chars(0, r.start(k)), r.chars(r.end(end), r.len()));
    let (one, zero) = (page.term(&put("1"), &letters).ok()?, page.term(&put("0"), &letters).ok()?);
    if !vanish::vanishes(&zero) || vanish::vanishes(&one) {
        return None;
    }
    let of = |t: &Term| first(t, &x.var, &point).filter(|f| f.1.is_number()).map(|f| f.0);
    let (g, var, place) = (screen(&x.g), screen(&x.var), format!("{} = {}", screen(&x.var), words(&point)));
    let mut told = Told::default();
    told.uses(Scan::new(line).map_or(Vec::new(), |s| s.names()).into_iter().filter(|n| page.taken(n)));
    let undecided = || format!("{place} のまわりの展開の先頭が決まらないので、真偽を決められません");
    if given {
        let own = page.term(&format!("{}({})", crate::views::written(&x.g), crate::views::written(&x.var)), &letters).ok()?;
        let gap = commands::expand(&sub(f, mul(vec![one, own.clone()])));
        let Some(k) = of(&own) else { return Some(Err(undecided())) };
        if !vanish::vanishes(&gap) {
            let sample = crate::exact::num::rat_of_literal(0.73).map(Term::Num).and_then(|p| crate::exact::diff::subst_checked(&gap, &x.var, &p).ok()).and_then(|v| crate::complex_rows::number(&v)).is_some_and(|v| v.norm() > 1e-9);
            return sample.then(|| Ok((super::verdict(false, &format!("2 つの式は {var} の関数として等しくありません（{var} = 0.73 で値が違います）")), told)));
        }
        let whole = crate::exact::diff::subst_checked(&own, &x.var, &point).is_ok_and(|t| !t.has_division_by_zero());
        let value = match at(&own, &x.var, &point) { Some(At::Regular(v, 0)) => Some(words(&crate::complex_rows::neat(&v))), _ => None };
        let ext = if whole { String::new() } else { format!("。{g} の式は {place} で値を持たないので、除去可能特異点を埋めた値を使いました") };
        return Some(Ok((match (k, value) {
            (0, Some(v)) => super::verdict(true, &format!("等式は恒等式で、{g}({}) = {v} ≠ 0{ext}", words(&point))),
            (k, _) if k > 0 => super::verdict(false, &format!("等式は恒等式ですが、{g}({}) = 0 です{ext}", words(&point))),
            _ => super::verdict(false, &format!("{g} は {place} で極をもつので、{place} で正則ではありません")),
        }, told)));
    }
    told.note(format!("{g} は、{place} のまわりで正則な関数と読みました"));
    let (Some(a), Some(b)) = (of(&f), of(&one)) else { return Some(Err(undecided())) };
    let left = format!("左辺の {place} での位数は {a}");
    Some(Ok(if a == b {
        (super::verdict(true, &format!("{left}、{g} に掛かる式の位数も {b} なので、商は {place} で正則で 0 でない値をとります")), told)
    } else {
        (super::verdict(false, &format!("{left}、{g} に掛かる式の位数は {b} なので、商は {place} で {}", if a > b { "0 になります" } else { "極をもちます" })), told)
    }))
}

/// `min ⦃k∣(k∈ℕ)∧(f^((k))(0)≠0)⦄` を、番号に
fn least(page: &Page, line: &str) -> Option<Result<(String, Told), String>> {
    let open = line.find("min ⦃").or_else(|| line.find("min⦃"))?;
    let brace = open + line[open..].find('⦃')?;
    let close = brace + matching(&line[brace..])?;
    let (head, cond) = line[brace + '⦃'.len_utf8()..close].split_once('∣')?;
    let k = name_of(head)?;
    let parts = split(cond, |c| matches!(c, '∧' | ','));
    let [range, body] = parts[..] else { return None };
    let range = bare(range.trim()).trim();
    let tight: String = range.split_once('∈')?.1.chars().filter(|c| !c.is_whitespace()).collect();
    let low = match bare(&tight) { "ℕ" => 1, "ℤ∩[0,∞)" | "ℕ∪⦃0⦄" | "ℕ_0" => 0, _ => return None };
    let (value, zero) = bare(body.trim()).split_once('≠')?;
    let s = Scan::new(value.trim())?;
    let Some(Tok::Var(f)) = s.tok(0) else { return None };
    let var = single(page, f)?;
    // f ^ ( (k) ) (a)
    let tail: String = s.from(1).chars().filter(|c| !c.is_whitespace()).collect();
    let at = tail.strip_prefix(&format!("^(({}))(", crate::views::written(&k))).or_else(|| tail.strip_prefix(&format!("^(({k}))(")))?.strip_suffix(')')?;
    if zero.trim() != "0" {
        return None;
    }
    let letters = [(var.as_str(), sym(&var), Props::NONE)];
    let t = page.term(&format!("{}({})", crate::views::written(f), crate::views::written(&var)), &letters).ok()?;
    let a = page.term(at, &[]).ok().filter(Term::is_number)?;
    let base = match winding::order(&t, &var, &a) {
        Some((n, c)) if n == 0 && low == 1 => sub(t.clone(), c),
        Some((n, _)) if n < 0 => return Some(Err(format!("{} は {} = {} で正則でないので、微分係数がありません", screen(f), screen(&var), words(&a)))),
        _ => t.clone(),
    };
    if vanish::vanishes(&commands::expand(&base)) {
        return Some(Err(format!("{} は定数なので、0 でない微分係数がありません（最小の番号は決まりません）", screen(f))));
    }
    let n = match at_order(&base, &var, &a) { Some(n) if n >= 0 => n, _ => return Some(Err("微分係数の並びが 0 かを決められません".into())) };
    let mut told = Told::default();
    told.note(format!("{} = {} のまわりの展開で、{low} 次以上の一番低い次数の項の番号です", screen(&var), words(&a)));
    told.uses([f.clone()]);
    Some(Ok((format!("{}{n}{}", &line[..open], &line[close + '⦄'.len_utf8()..]), told)))
}

fn at_order(t: &Term, var: &str, a: &Term) -> Option<i64> {
    first(t, var, a).filter(|f| f.1.is_number()).map(|f| f.0)
}

/// 積分の文字が z・w でない、円の上の周回積分の文字を替える
fn contour(page: &Page, line: &str) -> Option<String> {
    let start = line.find("@intset(")?;
    let open = start + "@intset".len();
    let close = open + matching(&line[open..])?;
    if line[close..].contains("@int") {
        return None;
    }
    let inner = &line[open + 1..close];
    let (cond, mode) = inner.split_once(';')?;
    let gap = line[close + 1..].len() - line[close + 1..].trim_start().len();
    let body = close + 1 + gap;
    let end = body + line[body..].starts_with('(').then(|| matching(&line[body..])).flatten()?;
    let inside = &line[body..=end];
    let mode = mode.trim();
    let var = match mode {
        "{form}" => {
            // 中身の d λ は 1 つだけ
            let s = Scan::new(inside)?;
            let d: Vec<usize> = (0..s.len_tokens()).filter(|k| matches!(s.tok(*k), Some(Tok::Var(d)) if d == "d") && matches!(s.tok(k + 1), Some(Tok::Var(_)))).collect();
            let [k] = d[..] else { return None };
            let Some(Tok::Var(v)) = s.tok(k + 1) else { return None };
            v.clone()
        }
        m => m.strip_prefix("{d_")?.strip_suffix('}')?.to_string(),
    };
    if matches!(var.as_str(), "z" | "w" | "x" | "y") || page.params.contains_key(&var) || page.taken(&var) {
        return None;
    }
    // 条件は |E(λ)| = r だけで、λ のほかの座標を使わない
    let cond = cond.split_once("),").map(|x| x.1)?;
    let c = Scan::new(cond)?;
    if !cond.trim_start().starts_with("abs(") || !c.names().contains(&var) || c.names().iter().any(|n| matches!(n.as_str(), "x" | "y" | "z")) || (0..c.len_tokens()).filter(|k| matches!(c.tok(*k), Some(Tok::Rel(r)) if *r == Rel::Eq)).count() != 1 {
        return None;
    }
    let to = if Scan::new(inside)?.names().iter().any(|n| n == "z") { "w" } else { "z" };
    if Scan::new(inside)?.names().iter().any(|n| n == to) {
        return None;
    }
    let turn = |t: &str, drop_d: bool| -> Option<String> {
        let s = Scan::new(t)?;
        let (mut out, mut from) = (String::new(), 0);
        for k in 0..s.len_tokens() {
            let after = drop_d && matches!(s.tok(k), Some(Tok::Var(d)) if d == "d") && matches!(s.tok(k + 1), Some(Tok::Var(v)) if *v == var);
            if after {
                // 分数の上にひとりでいる dλ は 1
                let lone = k > 0 && s.tok(k - 1) == Some(&Tok::LParen) && s.tok(k + 2) == Some(&Tok::RParen);
                out.push_str(&s.chars(from, s.start(k)));
                out.push_str(if lone { "1" } else { "" });
                from = s.end(k + 1);
            } else if matches!(s.tok(k), Some(Tok::Var(v)) if *v == var) && s.start(k) >= from {
                out.push_str(&s.chars(from, s.start(k)));
                out.push_str(&format!(" {to} "));
                from = s.end(k);
            }
        }
        out.push_str(&s.chars(from, s.len()));
        Some(out)
    };
    Some(format!("{}@intset(({to}),{}; {{d_{to}}}){}{}", &line[..start], turn(cond, false)?.trim(), turn(inside, mode == "{form}")?, &line[end + 1..]))
}

/// $\oint_C\frac{df}f$: 積分の文字が関数の名前なら、$df=f'(z)\,dz$
fn along_function(page: &Page, line: &str) -> Option<String> {
    let start = line.find("@intset((")?;
    let open = start + "@intset".len();
    let close = open + matching(&line[open..])?;
    let (cond, mode) = line[open + 1..close].rsplit_once(';')?;
    let f = mode.trim().strip_prefix("{d_")?.strip_suffix('}')?;
    let z = single(page, f)?;
    let (head, cond) = cond.split_once("),")?;
    if name_of(head.trim_start_matches('(')).as_deref() != Some(f) || !matches!(z.as_str(), "z" | "w") {
        return None;
    }
    let gap = line[close + 1..].len() - line[close + 1..].trim_start().len();
    let body = close + 1 + gap;
    let end = body + line[body..].starts_with('(').then(|| matching(&line[body..])).flatten()?;
    let (inside, _) = with_argument(page, &line[body..=end], Some(&z))?;
    Some(format!("{}@intset(({z}),{cond}; {{d_{z}}})({inside}*{}'({z})){}", &line[..start], crate::views::written(f), &line[end + 1..]))
}

/// 行の答え（読めない行は None）
pub(super) fn answer(page: &Page, line: &str) -> Option<Result<(String, Told), String>> {
    if let Some(t) = along_function(page, line).or_else(|| contour(page, line)) {
        return Some(Ok((t, Told::default())));
    }
    replaced(page, line).or_else(|| split_claim(page, line)).or_else(|| least(page, line))
}

/// 名前の付いた定義の行 `m = ord_0 f`
pub(super) fn definition(page: &Page, line: &str) -> Option<String> {
    if !line.contains("{ord}") && !line.contains("{mult}") {
        return None;
    }
    let (head, right) = line.split_once('=')?;
    name_of(head)?;
    let (t, _) = replaced(page, right)?.ok()?;
    Some(format!("{}={t}", head.trim()))
}
