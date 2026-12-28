//! 体の拡大の元を $a+b\sqrt2$ と書いて決めた写像: 共役 $\sigma(a+b\sqrt2)=a-b\sqrt2$・ノルム $N(a+bi)=a^2+b^2$・行列での表現
//! $\varphi(a+bi)=\begin{pmatrix}a&-b\\b&a\end{pmatrix}$。
//!
//! - 使う行では、引数を基底 $1,\sqrt2$ の有理数の係数に分けて、右辺の文字に入れる。数の引数は厳密に分け（[`Rad`]）、
//!   文字の入った引数 $P$ は、$\sqrt2$ の符号を変えた $\bar P$ から $a=\frac{P+\bar P}2$・$b=\frac{P-\bar P}{2\sqrt2}$
//! - $\forall u\in\mathbb Q(\sqrt2)$ の $u$ は、有理数 $a,b$ の $a+b\sqrt2$ に開く（$\mathbb Z[\sqrt2]$ なら整数）
//! - $f(x+iy)=\dots$ は `textbook/complex_heads.rs`（$z$ の関数の定義）。同じ名前の 2 つ目の行は、等しいかの主張

use super::extensions::{self, open_letters};
use super::scaled;
use crate::eval::Params;
use crate::exact::radical_field::{coordinates, Rad};
use crate::exact::term::Term;
use crate::generic::body::Scan;
use crate::parser::Tok;
use crate::scene::Scene;
use crate::textbook::Sheet;
use crate::views::quotient::dense;
use crate::views::{Claim, Known, Row, Shaped};

/// 写像の定義の行
struct Rule {
    name: String,
    letters: Vec<String>,
    basis: Vec<Rad>,
    body: String,
    /// 引数の文（`a+b√2`）
    inside: String,
}

/// 1 つの項 `b√2`・`a`・`bi` の、文字と、掛けた数
fn term(minus: bool, text: &str, params: &Params) -> Option<(String, Rad)> {
    let s = Scan::new(text)?;
    let mut letter = None;
    for k in 0..s.len_tokens() {
        let Some(Tok::Var(v)) = s.tok(k) else { continue };
        if v != "i" && !params.contains_key(v) && letter.replace((k, v.clone())).is_some() {
            return None;
        }
    }
    let (k, v) = letter?;
    let rest = format!("{}{}", s.chars(0, s.start(k)), s.chars(s.end(k), s.len()));
    let rest = rest.trim().trim_matches('*').trim().to_string();
    if s.tok(k + 1) == Some(&Tok::LParen) || rest.contains(['/', '^']) && !rest.contains("sqrt") && !rest.contains("surd") {
        return None;
    }
    let by = if rest.is_empty() { Rad::rational(crate::exact::num::Rat::ONE) } else { extensions::value(&rest, params).ok()?? };
    Some((v, if minus { by.scale(&-crate::exact::num::Rat::ONE) } else { by }))
}

fn head(line: &str, params: &Params) -> Option<Rule> {
    let (h, body) = line.split_once('=')?;
    if !h.contains('(') || !h.contains(['i', '√', 's']) || body.contains('=') || h.contains(['@', '∈', '⦃', ',', '_']) {
        return None;
    }
    let s = Scan::new(h)?;
    let Some(Tok::Var(name)) = s.tok(0) else { return None };
    if s.tok(1) != Some(&Tok::LParen) || s.close(1)? + 1 != s.len_tokens() || params.contains_key(name) {
        return None;
    }
    let inside = s.chars(s.end(1), s.start(s.len_tokens() - 1));
    let (letters, basis): (Vec<String>, Vec<Rad>) = scaled::terms(&inside)?.into_iter().map(|(m, t)| term(m, &t, params)).collect::<Option<Vec<_>>>()?.into_iter().unzip();
    let distinct = letters.iter().enumerate().all(|(k, l)| !letters[..k].contains(l) && l != name);
    // z=x+iy の関数の定義
    let plane = letters.len() == 2 && letters.iter().all(|l| matches!(l.as_str(), "x" | "y"));
    let b = Scan::new(body)?;
    if letters.len() < 2 || !distinct || plane || basis.iter().all(|b| b.as_rational().is_some()) || !letters.iter().any(|l| b.uses(l).next().is_some()) {
        return None;
    }
    coordinates(&Rad::default(), &basis)?;
    Some(Rule { name: name.clone(), letters, basis, body: body.trim().into(), inside: dense::readable(&inside) })
}

fn rules(sheet: &Sheet) -> Vec<(usize, Rule)> {
    let mut out: Vec<(usize, Rule)> = Vec::new();
    for (k, l) in sheet.lines.iter().enumerate() {
        let Some(r) = head(l, sheet.params) else { continue };
        // 普通の定義 σ(x)=… が前にあれば、主張
        let taken = sheet.lines[..k].iter().any(|o| crate::parser::definition_head(o).is_some_and(|h| h.0 == r.name));
        if !taken && !out.iter().any(|o| o.1.name == r.name) {
            out.push((k, r));
        }
    }
    out
}

/// 文の文字を、いちどに替える
fn fill(body: &str, letters: &[String], with: &[String]) -> Option<String> {
    let s = Scan::new(body)?;
    let (mut out, mut from) = (String::new(), 0);
    for k in 0..s.len_tokens() {
        let Some(Tok::Var(v)) = s.tok(k) else { continue };
        let Some(at) = letters.iter().position(|l| l == v) else { continue };
        out += &s.chars(from, s.start(k));
        out += &with[at];
        from = s.end(k);
    }
    Some(out + &s.chars(from, s.len()))
}

/// 根号・虚数単位の符号を変えた文。√8 のような別の書き方があれば None
fn conjugate(text: &str, by: &Rad) -> Option<String> {
    if by.shown() == "i" {
        let s = Scan::new(text)?;
        let own = |k: usize| s.tok(k) == Some(&Tok::Var("i".into())) || s.chars(s.start(k), s.end(k)) == "i";
        let (mut out, mut from) = (String::new(), 0);
        for k in (0..s.len_tokens()).filter(|&k| own(k)) {
            out += &format!("{}(-i)", s.chars(from, s.start(k)));
            from = s.end(k);
        }
        return Some(out + &s.chars(from, s.len()));
    }
    let tight: String = text.split_whitespace().collect::<Vec<_>>().join(" ").replace(" (", "(").replace("( ", "(").replace(" )", ")");
    let root = by.engine();
    let left = tight.replace(&root, "");
    (root.starts_with("sqrt(") && !left.contains("sqrt") && !left.contains("surd") && !left.contains("^((")).then(|| tight.replace(&root, &format!("(-{root})")))
}

/// 引数の文を、基底の係数の文に
fn parts(text: &str, r: &Rule, params: &Params) -> Result<Option<Vec<String>>, String> {
    if !open_letters(text, params) {
        let Some(x) = extensions::value(text, params)? else {
            return Err(format!("{} の引数 {} を、{} の形に分けられません", r.name, dense::readable(text), r.inside));
        };
        let Some(c) = coordinates(&x, &r.basis).flatten() else {
            return Err(format!("{} は {}（{} は有理数）の形の数ではないので、{}(…) の値は決まっていません", dense::readable(text), r.inside, r.letters.join(", "), crate::expand::screen_name(&r.name)));
        };
        return Ok(Some(c.iter().map(|q| if *q.denominator() == crate::exact::num::Nat::ONE { format!("({})", q.numerator()) } else { format!("(({})/({}))", q.numerator(), q.denominator()) }).collect()));
    }
    let [one, by] = r.basis.as_slice() else { return Ok(None) };
    if one.shown() != "1" {
        return Ok(None);
    }
    let Some(bar) = conjugate(text, by) else { return Ok(None) };
    Ok(Some(vec![format!("(((({text})+({bar})))/(2))"), format!("(((({text})-({bar})))/(2*{}))", by.engine())]))
}

/// 体・環の元 1 つを動く文 $\exists u\in K\ P(u)=0$・$\forall u\in K\ P(u)\ne0$ を、多項式の根が入るかで決める。
/// $\exists v\,uv=1$ は、体ならいつも成り立つ
fn rooted(line: &str, sheet: &Sheet, notes: &mut Vec<String>) -> Option<bool> {
    let s = Scan::new(line)?;
    let head = |k: usize| -> Option<(bool, String, String, usize)> {
        let all = match s.tok(k)? {
            Tok::Op(q) if q == "forall" => true,
            Tok::Op(q) if q == "exists" => false,
            _ => return None,
        };
        let e = s.close(k + 1)?;
        let (Some(Tok::Var(v)), Some(Tok::Sym('∈'))) = (s.tok(k + 2), s.tok(k + 3)) else { return None };
        Some((all, v.clone(), s.chars(s.end(k + 3), s.start(e)).trim().to_string(), e + 1))
    };
    let (all, u, set, at) = head(0)?;
    let rest = |k: usize| s.chars(s.start(k), s.len()).split_whitespace().collect::<String>().replace('*', "");
    // 0 でない元の逆数
    if let (true, Some(set)) = (all, set.strip_suffix("∖⦃0⦄")) {
        let (all, v, other, from) = head(at)?;
        let fits = !all && other == set.trim() && [format!("{u}{v}=1"), format!("{v}{u}=1")].contains(&rest(from));
        if !fits {
            return None;
        }
        let half = Rad::rational(crate::exact::num::Rat::from_parts(1.into(), 2u8.into()));
        if extensions::module(set, sheet)?.0 == "ℚ" {
            notes.push("体なので、0 でない元には逆数があります".into());
            return Some(true);
        }
        let none = !extensions::contains(set, &half, sheet)?;
        return none.then(|| {
            notes.push("反例: u = 2（1/2 は入りません）".replace('u', &u));
            false
        });
    }
    extensions::module(&set, sheet)?;
    let body = s.chars(s.start(at), s.len());
    let (l, r, holds) = match (body.split_once('='), body.split_once('≠')) {
        (Some((l, r)), None) => (l, r, true),
        (None, Some((l, r))) => (l, r, false),
        _ => return None,
    };
    if all == holds || ["=", "<", ">", "∧", "∨", "¬", "⇒", "⇔", "∈", "@"].iter().any(|c| l.contains(c) || r.contains(c)) {
        return None;
    }
    // 整数の指数・数・根号の数だけの多項式。0 から 8 の値の差から、係数を求める
    let whole = format!("({l})-({r})");
    let p = Scan::new(&whole)?;
    for k in 0..p.len_tokens() {
        let fine = match p.tok(k)? {
            Tok::Var(v) => *v == u || v == "i",
            Tok::Num(_) | Tok::Plus | Tok::Minus | Tok::Star | Tok::Caret | Tok::LParen | Tok::RParen => true,
            Tok::Func(crate::functions::Func::Sqrt) => p.uses(&u).all(|j| j < k || p.close(k + 1).is_some_and(|e| j > e)),
            Tok::Eof => true,
            _ => false,
        };
        if !fine || p.tok(k) == Some(&Tok::Caret) && (k + 1..p.close(k + 1).unwrap_or(k + 2)).any(|j| matches!(p.tok(j), Some(Tok::Var(_)))) {
            return None;
        }
    }
    let at = |n: i64| extensions::value(&fill(&whole, &[u.clone()], &[format!("({n})")])?, sheet.params).ok()?;
    let v = (0..=8).map(at).collect::<Option<Vec<Rad>>>()?;
    let rat = |n: i64, d: u64| crate::exact::num::Rat::from_parts(n.into(), d.into());
    let less = |a: &Rad, b: &Rad| a.add(&b.scale(&rat(-1, 1)));
    let third = |k: usize| less(&less(&v[k + 3], &v[k]), &less(&v[k + 2], &v[k + 1]).scale(&rat(3, 1)));
    if !(0..=5).all(|k| third(k).is_zero()) {
        return None;
    }
    // P(u) = αu² + βu + γ
    let a = less(&v[2].add(&v[0]), &v[1].scale(&rat(2, 1))).scale(&rat(1, 2));
    let (c, b) = (v[0].clone(), less(&less(&v[1], &v[0]), &a));
    let inside = |x: &Rad| extensions::contains(&set, x, sheet);
    let roots: Vec<Rad> = if a.is_zero() {
        if b.is_zero() {
            return None;
        }
        vec![c.scale(&rat(-1, 1)).mul(&b.inverse()?)]
    } else {
        let d = less(&b.mul(&b), &a.mul(&c).scale(&rat(4, 1))).as_rational()?;
        let root = Rad::of_term(&crate::exact::term::pow(Term::Num(if d < rat(0, 1) { -d.clone() } else { d.clone() }), Term::rat(1, 2)))?;
        let root = if d < rat(0, 1) { root.mul(&Rad::i()) } else { root };
        let under = a.scale(&rat(2, 1)).inverse()?;
        [root.clone(), root.scale(&rat(-1, 1))].iter().map(|r| less(r, &b).mul(&under)).collect()
    };
    let mut found = None;
    for x in &roots {
        if inside(x)? {
            found = Some(x);
            break;
        }
    }
    let list = if roots.len() == 2 && roots[0] == roots[1] { roots[0].shown() } else { roots.iter().map(Rad::shown).collect::<Vec<_>>().join(", ") };
    notes.push(match found {
        Some(x) => format!("{u} = {}", x.shown()),
        None => format!("解は {u} = {list} で、{} に入りません", dense::readable(&set)),
    });
    Some(found.is_some() == holds)
}

/// 写像を使う行を、値の式に（`textbook.rs` の段）
pub(crate) fn read(line: &str, sheet: &Sheet, notes: &mut Vec<String>) -> Result<Option<String>, String> {
    if line.starts_with(['@']) && line.contains('∈') {
        if let Some(t) = rooted(line.trim(), sheet, notes) {
            return Ok(Some(if t { extensions::TRUE } else { extensions::FALSE }.into()));
        }
    }
    // 数だけの等式 (1+√−5)(1−√−5)=6
    let bare_root = |t: &str| t.trim().strip_prefix("sqrt").is_some_and(|r| crate::views::set_of_sets::matching(r) == Some(r.len() - 1));
    // √(−3)=2 のように片側が根号だけの行は、実数の等式として断る（前からの読み）
    if line.contains("sqrt(-") && !line.split(['=', '≠']).any(bare_root) && line.contains(['=', '≠']) && !line.contains(['∈', '@', '<', '>']) && !open_letters(&line.replace(['=', '≠'], "+"), sheet.params) {
        if let Some(t) = extensions::negative_roots(line) {
            notes.push("負の数の平方根 √(−a) は i√a と読みました".into());
            return Ok(Some(t));
        }
    }
    let opened = quantified(line, sheet, notes)?;
    let mut now = opened.clone().unwrap_or_else(|| line.to_string());
    if !sheet.lines.iter().any(|l| l.contains('(') && l.contains(")=") || l.contains(") =")) {
        return Ok(opened);
    }
    let known = rules(sheet);
    if known.iter().any(|(k, _)| sheet.lines[*k].trim() == line.trim()) {
        return Ok(None);
    }
    let mut used = Vec::new();
    for _ in 0..40 {
        let Some(s) = Scan::new(&now) else { break };
        let named = |k: usize| known.iter().find(|r| s.tok(k) == Some(&Tok::Var(r.1.name.clone())) && s.tok(k + 1) == Some(&Tok::LParen));
        // いちばん内側の呼び出しから
        let inner = (0..s.len_tokens()).find_map(|k| {
            let r = named(k)?;
            let e = s.close(k + 1)?;
            (!(k + 2..e).any(|j| named(j).is_some())).then_some((k, e, &r.1))
        });
        let Some((k, e, r)) = inner else { break };
        let Some(p) = parts(&s.chars(s.end(k + 1), s.start(e)), r, sheet.params)? else { return Ok(opened) };
        let Some(body) = fill(&r.body, &r.letters, &p) else { return Ok(opened) };
        used.push(r.name.clone());
        now = format!("{}({body}){}", s.chars(0, s.start(k)), s.chars(s.end(e), s.len()));
    }
    if used.is_empty() {
        return Ok(opened);
    }
    crate::textbook::depends(&now, used);
    Ok(Some(now))
}

/// `@forall(u∈ℚ(√2)) …` を、有理数の文字 2 つの文に
fn quantified(line: &str, sheet: &Sheet, notes: &mut Vec<String>) -> Result<Option<String>, String> {
    if !["@forall(", "@exists("].iter().any(|q| line.contains(q)) {
        return Ok(None);
    }
    let mut now = line.to_string();
    let mut told = false;
    for _ in 0..6 {
        let Some(s) = Scan::new(&now) else { break };
        let found = (0..s.len_tokens()).find_map(|k| {
            let q = match s.tok(k)? {
                Tok::Op(q) if q == "forall" || q == "exists" => q.clone(),
                _ => return None,
            };
            let e = s.close(k + 1)?;
            let (Some(Tok::Var(v)), Some(Tok::Sym('∈'))) = (s.tok(k + 2), s.tok(k + 3)) else { return None };
            let set = s.chars(s.end(k + 3), s.start(e));
            let (set, away) = match set.trim().strip_suffix("∖⦃0⦄") {
                Some(t) => (t.trim().to_string(), true),
                None => (set.trim().to_string(), false),
            };
            let (over, basis) = extensions::module(&set, sheet)?;
            Some((k, e, q, v.clone(), over, basis, away, set))
        });
        let Some((k, e, q, v, over, basis, away, set)) = found else { break };
        if basis.len() > 4 {
            return Err(format!("{} の元を動く文は、次数が 4 までのとき判定できます", dense::readable(&set)));
        }
        let busy = s.names();
        let free = |c: &&str| !busy.iter().any(|b| b == *c) && !sheet.params.contains_key(*c) && !sheet.functions().contains_key(*c);
        let letters: Vec<String> = ["a", "b", "c", "d", "p", "q", "r", "s", "m", "n", "k", "l", "h", "j", "g", "t", "u", "v", "w"].iter().copied().filter(free).filter(|c| *c != v).take(basis.len()).map(String::from).collect();
        if letters.len() < basis.len() {
            return Ok(None);
        }
        let value = letters.iter().zip(&basis).map(|(l, b)| if b.shown() == "1" { l.clone() } else { format!("{l}*{}", b.engine()) }).collect::<Vec<_>>().join("+");
        // 作用域は、囲む括弧の終わりか行の終わりまで
        let around = s.around(k);
        let end = around.last().and_then(|&o| s.close(o)).unwrap_or(s.len_tokens());
        let stop = if end < s.len_tokens() { s.start(end) } else { s.len() };
        let body = s.chars(s.end(e), stop);
        let Some(mut body) = fill(&body, &[v.clone()], &[format!("({value})")]) else { return Ok(None) };
        if away {
            let some = letters.iter().map(|l| format!("{l}≠0")).collect::<Vec<_>>().join("∨");
            body = format!("(({some}){}({body}))", if q == "forall" { "⇒" } else { "∧" });
        }
        let heads: String = letters.iter().map(|l| format!("@{q}({l}∈{over}) ")).collect();
        if !told {
            let shown = letters.iter().zip(&basis).map(|(l, b)| if b.shown() == "1" { l.clone() } else { format!("{l}{}", b.shown()) }).collect::<Vec<_>>().join(" + ");
            notes.push(format!("{} の元 {v} は {shown}（{} は{}）と置きました", dense::readable(&set), letters.join(", "), if over == "ℚ" { "有理数" } else { "整数" }));
            told = true;
        }
        now = format!("{}{heads}{body}{}", s.chars(0, s.start(k)), s.chars(stop, s.len()));
    }
    Ok(told.then_some(now))
}

/// 定義の行を引き受ける（ほかの読みが、方程式の行と読まないように）
pub(super) fn claim(line: &str, known: &Known) -> Option<Claim> {
    let r = head(line, known.params)?;
    Some(Claim::new("写像", line, &[&r.name]))
}

/// 定義の行
pub(super) fn row(row: &Row) -> Option<Shaped> {
    let r = head(row.source, row.params)?;
    let defs = crate::expand::current_defs();
    let first = defs.views.get(&r.name).is_none_or(|c| c.line.trim() == row.source.trim());
    if !first {
        return None;
    }
    let of = if r.basis.iter().all(|b| b.shown() == "1" || b.shown() == "i") && r.basis.len() == 2 { "複素数".to_string() } else { "数".into() };
    let kind = format!("{of} {} に値を決める写像", r.inside);
    crate::expand::mark_def_line(&r.name, Some(kind.clone()));
    Some(Shaped::Scene(Scene::new(kind)))
}
