//! ほかの行の式を、微分の入った行に入れて確かめる: $y=A\cos\omega t+B\sin\omega t$ と $\frac{d^2y}{dt^2}=-\omega^2y$、
//! $W=fg'-f'g$ と $W'=-pW$（$f''=-pf'-qf$ などの条件の下で）、$y(x)=\int_0^x\sin(x-s)f(s)\,ds$ と $y''+y=f(x)$。
//!
//! 微分方程式の図は、値の決まっていない定数や関数があると描けないので、前は「変数 'ω' はここでは使えません」の誤りだった。
//! 数の決まる方程式は、今までどおり解の図（解かどうかは注に書く）
//!
//! - 決めていない関数が残れば、値と導関数を文字とみなす段（[`super::any_function`]）へ
//! - 文字だけなら、左右の差がどの値でも 0 か（[`crate::exact::vanish`]）。初期値 $y(0)=1$ を $\land$ でつないだ文は、1 つずつ

use super::{answer, taken, with_definitions, Answer};
use crate::exact::vanish::{self, Zero};
use crate::generic::Scan;
use crate::matrix_letters::undeclared::{applied, curve};
use crate::parser::{Rel, Tok};
use crate::textbook::{Read, Sheet};

/// 式の行 `y=…`・`y(t)=…`: 名前・動く文字・右辺・書いたままの行
struct Curve {
    name: String,
    by: String,
    body: String,
    line: String,
}

const LOGIC: &str = "⇔⇒∨¬∈⦃∣≠<>≤≥;⟦[∪∩∀∃";

/// 行の文を、画面の字に近く: `{omega}` は ω、`T_(a)` は T_a
fn written(line: &str) -> String {
    let text = crate::generic::atoms::shown(line);
    let (mut out, mut rest) = (String::new(), text.as_str());
    while let Some((before, after)) = rest.split_once('{') {
        let Some((name, tail)) = after.split_once('}') else { break };
        out += before.trim_end_matches(' ');
        if before.ends_with(' ') && before.trim_end().ends_with(|c: char| c.is_alphabetic()) {
            out.push(' ');
        }
        out += &crate::expand::screen_name(name);
        rest = tail.strip_prefix(' ').unwrap_or(tail);
    }
    out += rest;
    let c: Vec<char> = out.chars().collect();
    let mut plain = String::new();
    let mut k = 0;
    while k < c.len() {
        if let ['_', '(', a, ')', ..] = c[k..] {
            plain.extend(['_', a]);
            k += 4;
        } else {
            plain.push(c[k]);
            k += 1;
        }
    }
    plain
}

/// 文字 `n` の微分があるか
fn moves(s: &Scan, n: &str) -> bool {
    s.uses(n).any(|k| {
        let behind = |j: usize| j >= 4 && s.tok(j - 1) == Some(&Tok::RParen) && {
            // @diff(t,2) y
            (0..j).rev().take(8).any(|i| matches!(s.tok(i), Some(Tok::Op(o)) if o == "diff") && s.close(i + 1) == Some(j - 1))
        };
        s.tok(k + 1) == Some(&Tok::Prime) || behind(k)
    })
}

/// 名前を決める行 $G(x)=x-\frac{f(x)}{f'(x)}$・$y=f'(c)(x-c)+f(c)$ か（同じ名前をほかの行が決めていれば、その名前についての主張。y・z の行は、右辺に $y'$ が無ければ曲線・曲面）
fn defining(line: &str, sheet: &Sheet) -> bool {
    crate::generic::left_name(line).is_some_and(|n| matches!(n.as_str(), "y" | "z") && !Scan::new(line).is_some_and(|s| moves(&s, &n)) || !sheet.lines.iter().any(|l| l.trim() != line.trim() && crate::generic::left_name(l).as_deref() == Some(&n)))
}

/// $T(t)=T_a+(T_0-T_a)e^{-kt}$ の $T_a$ は、関数 T と別の定数（添字の行 $T_a=\dots$・$T_n=\dots$ があれば、そのまま）
fn constants_apart(text: &str, sheet: &Sheet) -> String {
    let cs: Vec<char> = text.chars().collect();
    let (mut out, mut k) = (String::new(), 0);
    while k < cs.len() {
        if let [n, '_', '(', a, ')', ..] = cs[k..] {
            let alone = k == 0 || !cs[k - 1].is_alphanumeric() && !matches!(cs[k - 1], '_' | '{');
            let called = |l: &String| l.trim_start().starts_with(&format!("{n}("));
            let indexed = |l: &String| l.trim_start().starts_with(&format!("{n}_"));
            if alone && n.is_ascii_alphabetic() && a.is_ascii_alphabetic() && !matches!(a, 'x' | 'y' | 'z' | 't' | 'i' | 'j' | 'k' | 'n' | 'm') && sheet.lines.iter().any(called) && !sheet.lines.iter().any(indexed) {
                out += &format!("{{{n}_{a}}}");
                k += 5;
                continue;
            }
        }
        out.push(cs[k]);
        k += 1;
    }
    out
}

fn curves(line: &str, sheet: &Sheet) -> Vec<Curve> {
    let own = Scan::new(line);
    let mut out: Vec<Curve> = Vec::new();
    for given in sheet.lines.iter().map(|l| l.trim()).filter(|l| *l != line.trim() && !l.contains(|c| LOGIC.contains(c))) {
        let l = &constants_apart(given, sheet);
        let found = curve(l).or_else(|| {
            let s = Scan::new(l)?;
            let (Some(Tok::Var(n)), Some(Tok::Rel(Rel::Eq))) = (s.tok(0), s.tok(1)) else { return None };
            let body = s.from(2);
            let b = Scan::new(&body)?;
            // 動く文字: 行の微分の文字か、右辺の x・t・s
            let named = own.as_ref().and_then(|o| (0..o.len_tokens()).find_map(|k| match (o.tok(k), o.tok(k + 2)) {
                (Some(Tok::Op(d)), Some(Tok::Var(v))) if d == "diff" => Some(v.clone()),
                _ => None,
            }));
            let by = named.or_else(|| ["x", "t", "s"].into_iter().find(|v| b.uses(v).next().is_some()).map(String::from)).unwrap_or_else(|| "x".into());
            Some((n.clone(), by, body))
        });
        let Some((name, by, body)) = found else { continue };
        if body.contains('=') || Scan::new(&body).is_none_or(|b| b.uses(&name).next().is_some()) || out.iter().any(|c| c.name == name) {
            continue;
        }
        out.push(Curve { name, by, body, line: given.into() });
    }
    out
}

pub(super) fn read(line: &str, sheet: &Sheet, notes: &mut Vec<String>) -> Read {
    super::elsewhere::unless_slashed(read_as_written, line, sheet, notes)
}

/// [`read`] の、/ を決まりどおりに読んだ答え
pub(super) fn read_as_written(line: &str, sheet: &Sheet, notes: &mut Vec<String>) -> Read {
    let line = line.trim();
    if !line.contains(['\'']) && !line.contains("@diff(") || line.contains(|c| LOGIC.contains(c)) || line.starts_with('@') && !line.starts_with("@diff(") || line.contains("{bar_") || defining(line, sheet) {
        return Ok(None);
    }
    let all = curves(line, sheet);
    let line = &*all.iter().fold(constants_apart(line, sheet), |t, c| crate::textbook::motions::products(&t, &c.name));
    let Some(s) = Scan::new(line) else { return Ok(None) };
    let used: Vec<&Curve> = all.iter().filter(|c| moves(&s, &c.name)).collect();
    let Some(first) = used.first() else { return Ok(None) };
    if used.iter().any(|c| c.by != first.by) || first.by.chars().count() != 1 {
        return Ok(None);
    }
    // $F'(a)=f(x)$: 導関数の引数が x でないのに、ほかに x もある行は、2 つを同じ点とみなせない
    let elsewhere = used.iter().any(|c| s.uses(&c.name).any(|k| {
        let open = s.after_primes(k);
        open > k + 1 && s.tok(open) == Some(&Tok::LParen) && s.close(open).is_some_and(|e| !(open + 1..e).any(|j| matches!(s.tok(j), Some(Tok::Var(n)) if *n == first.by)))
    }));
    if elsewhere && s.uses(&first.by).next().is_some() {
        return Ok(None);
    }
    // H=p²/2m+V(q) の p・q の動き方を決める行か、自分の行の v' があれば、定数とは読まない（textbook/motions.rs）
    let moved: Vec<String> = sheet.lines.iter().map(String::as_str).chain([line]).flat_map(|l| {
        let slope = |n: &String| [format!("@diff({}) {n}", first.by), format!("@diff({},2) {n}", first.by), format!("{n}'"), format!("{{{n}}} '")].iter().any(|w| l.contains(w.as_str()));
        crate::textbook::motions::moving(l, &first.by).into_iter().filter(slope).collect::<Vec<_>>()
    }).filter(|n| !all.iter().any(|c| c.name == *n)).collect();
    if used.iter().any(|c| !matches!(c.name.as_str(), "y" | "z") && Scan::new(&c.body).is_some_and(|b| b.names().iter().any(|n| moved.contains(n)))) {
        return Ok(None);
    }
    // 右辺の中の、ほかの行の式（g(x)=… など）は、定義のまま。引数を書かない関数の式 W=fg'-f'g も
    let mut text = line.to_string();
    for c in all.iter().filter(|c| s.uses(&c.name).next().is_some()) {
        let Some(t) = applied(&text, &(c.name.clone(), c.by.clone(), c.body.clone())) else { return Ok(None) };
        text = t;
    }
    let told: Vec<&Curve> = all.iter().filter(|c| s.uses(&c.name).next().is_some()).collect();
    let shown = told.iter().map(|c| written(&c.line)).collect::<Vec<_>>().join("、");
    // 番号が文字の特殊関数 y=J_n(x)
    if let Some(t) = super::index_families::read(&text, sheet, &mut Vec::new())? {
        super::remember(told.iter().map(|c| c.name.clone()).collect());
        return Ok(Some(t));
    }
    // 決めていない関数の残る式
    let functions = |t: &str| {
        let bare = Scan::new(t).is_some_and(|s| (0..s.len_tokens()).any(|k| matches!(s.tok(k), Some(Tok::Var(n)) if s.tok(k + 1) == Some(&Tok::Prime) && !taken(sheet, n))));
        bare || crate::antiderivatives::general_names(t).iter().any(|n| !taken(sheet, n))
    };
    if functions(&text) {
        let others: Vec<String> = sheet.lines.iter().filter(|l| l.trim() != line && !told.iter().any(|c| c.line == l.trim())).cloned().collect();
        if let Some(t) = variation(line, &used, sheet) {
            super::remember(told.iter().map(|c| c.name.clone()).collect());
            return Ok(Some(t));
        }
        let bare = Sheet::new(sheet.params, &others, &[]);
        let text = super::any_function::with_argument(&text, &bare).unwrap_or(text);
        let rows = [text.clone()];
        let under = Sheet::new(sheet.params, &others, &rows);
        let mut notes = Vec::new();
        return Ok(super::any_function::read(&text, &under, &mut notes)?.filter(|t| super::answered(t).is_some()));
    }
    // 数の決まる方程式は、今までの図
    let settled = |n: &str| sheet.params.contains_key(n) || taken(sheet, n);
    let constants: Vec<String> = s.names().into_iter().filter(|n| !all.iter().any(|c| c.name == *n) && !settled(n) && *n != first.by && !matches!(n.as_str(), "x" | "y" | "z" | "t" | "e" | "i" | "pi")).collect();
    // Σ・∫・lim の番号と変数は、定数でない
    let bound = |n: &str| ["sum", "prod", "int", "lim"].iter().any(|o| line.contains(&format!("@{o}({n},")) || line.contains(&format!("@{o}({{{n}}},")));
    let constants: Vec<String> = constants.into_iter().filter(|n| !bound(n)).collect();
    let several = line.contains('∧');
    if constants.is_empty() && !several && !crate::property_words::not_solvable(line) {
        return Ok(None);
    }
    // 決めた関数 f(x)=x² だけの等式は、図と「恒等式としては偽」の注（`views/identities.rs`）
    if constants.is_empty() && !several && used.iter().all(|c| c.line.split('=').next().is_some_and(|h| h.contains('('))) {
        return Ok(None);
    }
    // 決めた式に無い文字（求める定数 k・作用素 D・δ・命令 S(f)）があれば、解の確かめではない
    let known = |n: &str| told.iter().any(|c| c.by == n || Scan::new(&c.body).is_some_and(|b| b.uses(n).next().is_some()));
    // 決めた式に無い定数 b の y''-(a+b)y'+aby=0 は、どの b でも成り立つときだけ答える（作用素 D や、求める k かもしれない）
    let stray = constants.iter().any(|n| !known(n));
    if constants.iter().any(|n| !known(n) && !n.starts_with(|c: char| c.is_ascii_lowercase()) || moves(&s, n)) || line.contains('δ') || line.contains("{delta}") {
        return Ok(None);
    }
    let Some(names) = Scan::new(&text).map(|t| t.names()) else { return Ok(None) };
    let letters: Vec<String> = std::iter::once(first.by.clone()).chain(names.into_iter().filter(|n| *n != first.by && !settled(n) && !matches!(n.as_str(), "e" | "i" | "pi"))).collect();
    let bodies: Vec<String> = told.iter().map(|c| c.body.clone()).collect();
    let mut broken: Option<String> = None;
    let mut open = false;
    let mut rooted = false;
    for part in crate::views::set_of_sets::split(&text, |c| c == '∧') {
        let part = crate::views::set_of_sets::bare(part).to_string();
        let Some((l, r)) = part.split_once('=').filter(|(_, r)| !r.contains('=')) else { return Ok(None) };
        let found = with_definitions(sheet, || {
            let (t, a) = vanish::term_with(&format!("({l})-({r})"), sheet.params, &letters).ok()?;
            let guards: Vec<_> = bodies.iter().filter_map(|b| vanish::term_with(b, sheet.params, &letters).ok().map(|t| t.0)).collect();
            let found = vanish::decide(&t, &a, &guards, sheet.params);
            // 根号の中の l/g のような文字は、正の数のつもりで書く（T=2π√(l/g) の dT/dl=π/√(lg)）
            if matches!(found, Zero::Never(..)) && text.contains("sqrt(") {
                let positive = letters.iter().filter(|n| **n != "x" && **n != "t").fold(a.clone(), |a, n| a.with(n, crate::exact::assume::Props::POSITIVE.closed()));
                let t = crate::exact::assume::refine(&t, &positive);
                if matches!(vanish::decide(&t, &positive, &guards, sheet.params), Zero::Always(_)) {
                    rooted = true;
                    return Some(Zero::Always(false));
                }
            }
            Some(found)
        });
        match found {
            Some(Zero::Always(_)) => {}
            Some(Zero::Never(p, d)) => {
                let at = if p.is_empty() { String::new() } else { format!("{} で ", vanish::point_text(&p)) };
                broken.get_or_insert(format!("{at}左 − 右 = {}", crate::critical::num_text(d)));
            }
            _ => open = true,
        }
    }
    let kind = match broken {
        Some(_) if stray => return Ok(None),
        Some(why) => format!("成り立たない（偽）。一覧の {shown} は、この式を満たしません。{why}"),
        None if open => return Ok(None),
        None => format!("成り立つ（真）。一覧の {shown} を入れると、値が決まるどの {} でも左右が等しくなります", letters.iter().map(|n| crate::expand::screen_name(n)).collect::<Vec<_>>().join("、")),
    };
    if rooted {
        notes.push("根号の中の文字は、正の数と読みました".into());
    }
    super::remember(told.iter().map(|c| c.name.clone()).collect());
    Ok(Some(answer(Answer { kind, latex: String::new() })))
}

/// 偏微分の行に入れる、ほかの行の式 $u=e^x\cos y$（引数は x と y）・$u(x,t)=\sin kx\cos ct$
struct Field {
    name: String,
    args: Vec<String>,
    body: String,
    /// 引数を書いて決めた関数か
    called: bool,
}

fn field(l: &str) -> Option<Field> {
    let s = Scan::new(l)?;
    let Some(Tok::Var(n)) = s.tok(0) else { return None };
    if crate::expand::screen_name(n).chars().count() != 1 || matches!(n.as_str(), "x" | "y" | "z") {
        return None;
    }
    let (args, called, from) = if s.tok(1) == Some(&Tok::LParen) {
        let c = s.close(1)?;
        (s.arguments(1, c).iter().map(|a| a.trim().to_string()).collect::<Vec<_>>(), true, c + 1)
    } else {
        (vec!["x".to_string(), "y".to_string()], false, 1)
    };
    if s.tok(from) != Some(&Tok::Rel(Rel::Eq)) || args.len() < 2 || args.iter().any(|a| a.chars().count() != 1 || !a.starts_with(|c: char| c.is_ascii_lowercase())) {
        return None;
    }
    let body = s.from(from + 1);
    let b = Scan::new(&body)?;
    let plain = called || args.iter().all(|v| b.uses(v).next().is_some()) && b.uses("z").next().is_none();
    (plain && !body.contains('=')).then(|| Field { name: n.clone(), args, body, called })
}

/// 引数を書かずに決めた $u=e^x\cos y,\ v=e^x\sin y$ の、偏微分の等式をつないだ文 $u_x=v_y\land u_y=-v_x$（コンマでも）と、
/// 決めていない定数の残る $u(x,t)=\sin kx\cos ckt$ の偏微分方程式 $u_{tt}=c^2u_{xx}$。
/// 片側が数だけの $u_x=0,\ u_y=0$ は点を求める連立方程式なので、読まない
pub(super) fn partial(line: &str, sheet: &Sheet, notes: &mut Vec<String>) -> Read {
    super::elsewhere::unless_slashed(partial_as_written, line, sheet, notes)
}

/// [`partial`] の、/ を決まりどおりに読んだ答え
pub(super) fn partial_as_written(line: &str, sheet: &Sheet, _: &mut Vec<String>) -> Read {
    let line = line.trim();
    if !line.contains('=') || !line.contains("_(") && !line.contains("@diff(") || line.contains(|c| LOGIC.contains(c)) || line.starts_with("@forall") || defining(line, sheet) {
        return Ok(None);
    }
    let given: Vec<Field> = sheet.lines.iter().map(|l| l.trim()).filter(|l| *l != line && !l.contains(|c| LOGIC.contains(c))).filter_map(field).collect();
    let parts = crate::views::set_of_sets::split(line, |c| matches!(c, '∧' | ','));
    if given.is_empty() {
        return Ok(None);
    }
    let slope = |body: &str, by: &str| by.chars().rev().fold(format!("({body})"), |b, v| format!("(@diff({v}) {b})"));
    let mut used: Vec<&Field> = Vec::new();
    let mut open = |text: &str| -> Option<String> {
        let s = Scan::new(text)?;
        let (mut out, mut from) = (String::new(), 0);
        for k in 0..s.len_tokens() {
            if s.start(k) < from {
                continue;
            }
            // u_(xy)
            let Some(Tok::Var(v)) = s.tok(k) else { continue };
            let (name, joined) = v.split_once('_').map_or((v.as_str(), None), |(h, b)| (h, Some(b.to_string())));
            let Some(g) = given.iter().find(|g| g.name == name) else { continue };
            let (by, mut last) = match joined {
                Some(b) => (b, k),
                None if s.tok(k + 1) == Some(&Tok::Sub) => {
                    let c = s.close(k + 2)?;
                    (s.chars(s.end(k + 2), s.start(c)).chars().filter(|c| !c.is_whitespace()).collect(), c)
                }
                None => (String::new(), k),
            };
            if !by.chars().all(|c| g.args.iter().any(|a| a.starts_with(c))) {
                return None;
            }
            // u(x,t)・u_(xx)(x,t)。ほかの点での値 u(0,t) は読まない
            if g.called && s.tok(last + 1) == Some(&Tok::LParen) {
                let c = s.close(last + 1)?;
                let own = s.arguments(last + 1, c);
                if own.len() == g.args.len() {
                    if own.iter().zip(&g.args).any(|(a, b)| a.trim() != b) {
                        return None;
                    }
                    last = c;
                }
            }
            if !used.iter().any(|u| u.name == g.name) {
                used.push(g);
            }
            out += &s.chars(from, s.start(k));
            out += &slope(&g.body, &by);
            from = s.end(last);
        }
        Some(out + &s.chars(from, s.len()))
    };
    let mut sides = Vec::new();
    for p in &parts {
        let Some((l, r)) = p.split_once('=').filter(|(_, r)| !r.contains('=')) else { return Ok(None) };
        let (Some(a), Some(b)) = (open(l), open(r)) else { return Ok(None) };
        // 片側だけに関数のある、点を求める式
        sides.push((a != l && b != r, format!("({a})-({b})")));
    }
    let Some(first) = used.first() else { return Ok(None) };
    if used.iter().any(|g| g.args != first.args) {
        return Ok(None);
    }
    // 決めていない定数（関数の形 f(x-ct) があれば、決めていない関数の段へ）
    let settled = |n: &str| sheet.params.contains_key(n) || taken(sheet, n) || matches!(n, "e" | "i" | "pi");
    if sides.iter().any(|(_, t)| crate::antiderivatives::general_names(t).iter().any(|n| !settled(n))) {
        return Ok(None);
    }
    let mut constants: Vec<String> = Vec::new();
    for n in used.iter().filter_map(|g| Scan::new(&g.body)).flat_map(|b| b.names()) {
        if !first.args.contains(&n) && !settled(&n) && !constants.contains(&n) && !matches!(n.as_str(), "x" | "y" | "z" | "t") {
            constants.push(n);
        }
    }
    if constants.is_empty() && (parts.len() < 2 || used.iter().any(|g| g.called) || sides.iter().any(|s| !s.0)) {
        return Ok(None);
    }
    let letters: Vec<String> = first.args.iter().chain(&constants).cloned().collect();
    // {mle}(f) のような命令の名前は、定数でない
    if constants.iter().any(|n| crate::expand::screen_name(n).chars().filter(|c| c.is_alphabetic()).count() > 1 && !n.contains('_')) {
        return Ok(None);
    }
    let extra = |t: &str| Scan::new(t).is_none_or(|s| s.names().iter().any(|n| !letters.contains(n) && !settled(n)));
    if sides.iter().any(|(_, t)| extra(t)) {
        return Ok(None);
    }
    let mut broken = None;
    for (k, (_, gap)) in sides.iter().enumerate() {
        let found = with_definitions(sheet, || {
            let (t, a) = vanish::term_with(gap, sheet.params, &letters).ok()?;
            Some(vanish::decide(&t, &a, &[], sheet.params))
        });
        match found {
            Some(Zero::Always(_)) => {}
            Some(Zero::Never(p, d)) => {
                let which = if sides.len() > 1 { format!("{} つ目の式は、", k + 1) } else { String::new() };
                broken.get_or_insert(format!("{which}{} で 左 − 右 = {}", vanish::point_text(&p), crate::critical::num_text(d)));
            }
            _ => return Ok(None),
        }
    }
    super::remember(used.iter().map(|g| g.name.clone()).collect());
    let kind = match broken {
        Some(why) => format!("成り立たない（偽）。反例: {why}"),
        None if constants.is_empty() => "成り立つ（真）。どの (x, y) でも、どの式も等しい".into(),
        None => format!("成り立つ（真）。値が決まるどの {} でも左右が等しくなります", letters.iter().map(|n| crate::expand::screen_name(n)).collect::<Vec<_>>().join("、")),
    };
    Ok(Some(answer(Answer { kind, latex: String::new() })))
}

/// 微分を済ませた式の文。決めていない文字は、文字のまま
pub(super) fn closed(text: &str, sheet: &Sheet) -> Option<String> {
    let free: Vec<String> = Scan::new(text)?.names().into_iter().filter(|n| !taken(sheet, n) && !matches!(n.as_str(), "e" | "i" | "pi")).collect();
    with_definitions(sheet, || {
        let (t, _) = vanish::term_with(text, &Default::default(), &free).ok()?;
        if t.has_division_by_zero() {
            return None;
        }
        // 2 字以上の名前は {…} で書く（atomu を文字の積と読まないように）
        let mut out = crate::exact::latex::to_engine(&t);
        for n in free.iter().filter(|n| n.chars().count() > 1) {
            let face = format!("{{{n}}}");
            if !out.contains(&face) {
                out = out.replace(n.as_str(), &face);
            }
        }
        Some(out)
    })
}

/// 定数変化法の式 $y=\int_{x_0}^xk(x,s)f(s)\,ds$（前に式を掛けてもよい）が、$y$ の 1 次の微分方程式を満たすか。
///
/// $\frac d{dx}\int_{x_0}^xk\,f\,ds=k(x,x)f(x)+\int_{x_0}^x\frac{\partial k}{\partial x}f\,ds$ をくり返すと、どの導関数も
/// 「積分の無い式」と「$\frac{\partial^ik}{\partial x^i}f$ の積分」の 1 次式になる。方程式に入れて、積分の中身と、残りの式が、どちらも 0 なら真。
/// どちらかが 0 でなければ、$f(s)=s^2+1$ などを入れて外れる点を探す
fn variation(line: &str, used: &[&Curve], sheet: &Sheet) -> Option<String> {
    let [c] = used else { return None };
    let (x, y) = (&c.by, &c.name);
    if c.body.matches("@int(").count() != 1 || line.contains("@int(") || line.contains('∧') || line.matches('=').count() != 1 {
        return None;
    }
    let b = Scan::new(&c.body)?;
    let k = (0..b.len_tokens()).find(|k| matches!(b.tok(*k), Some(Tok::Op(o)) if o == "int"))?;
    let end = b.close(k + 1)?;
    let args = b.arguments(k + 1, end);
    let [s, lo, hi] = args.as_slice() else { return None };
    let (s, lo) = (s.trim().to_string(), lo.trim());
    let last = b.close(end + 1).filter(|_| b.tok(end + 1) == Some(&Tok::LParen))?;
    if hi.trim() != x || Scan::new(lo)?.uses(x).next().is_some() {
        return None;
    }
    let kernel = b.chars(b.end(end + 1), b.start(last));
    let around = |v: &str| format!("({}({v}){})", b.chars(0, b.start(k)), b.chars(b.end(last), b.len()));
    // 決めていない関数は f(s) の形だけ
    let f = {
        let mut all = crate::antiderivatives::general_names(&kernel);
        all.retain(|n| !taken(sheet, n));
        let [f] = all.as_slice() else { return None };
        f.clone()
    };
    let call = |text: &str, to: &dyn Fn(&str) -> Option<String>| -> Option<String> {
        let t = Scan::new(text)?;
        let (mut out, mut from) = (String::new(), 0);
        for k in t.uses(&f).collect::<Vec<_>>() {
            let c = t.close(k + 1).filter(|_| t.tok(k + 1) == Some(&Tok::LParen))?;
            out += &t.chars(from, t.start(k));
            out += &to(t.chars(t.end(k + 1), t.start(c)).trim())?;
            from = t.end(c);
        }
        Some(out + &t.chars(from, t.len()))
    };
    let k0 = call(&kernel, &|a| (a == s).then(|| "{atomf}".to_string()))?;
    // y の導関数の階数と、方程式の左右の差
    let e = Scan::new(line)?;
    let gap = |to: &dyn Fn(usize) -> String| -> Option<String> {
        let (mut out, mut from) = (String::new(), 0);
        for k in e.uses(y).collect::<Vec<_>>() {
            let after = e.after_primes(k);
            let mut stop = after;
            if e.tok(after) == Some(&Tok::LParen) {
                let c = e.close(after)?;
                (e.chars(e.end(after), e.start(c)).trim() == x).then_some(())?;
                stop = c + 1;
            }
            out += &e.chars(from, e.start(k));
            out += &format!("({})", to(after - k - 1));
            from = e.end(stop - 1);
        }
        out += &e.chars(from, e.len());
        let (l, r) = out.split_once('=')?;
        Some(format!("({l})-({r})"))
    };
    if line.contains("@diff(") {
        return None;
    }
    let top = e.uses(y).map(|k| e.after_primes(k) - k - 1).max()?;
    if !(1..=4).contains(&top) {
        return None;
    }
    let free = |text: &str| Scan::new(text).map(|t| t.names()).unwrap_or_default().into_iter().filter(|n| !sheet.params.contains_key(n) && !taken(sheet, n) && !matches!(n.as_str(), "e" | "i" | "pi")).collect::<Vec<_>>();
    let zero = |text: &str| -> Option<Zero> {
        with_definitions(sheet, || {
            let r = vanish::term_with(text, sheet.params, &free(text));
            let (t, a) = r.ok()?;
            Some(vanish::decide(&t, &a, &[], sheet.params))
        })
    };
    // 方程式は y について 1 次か
    let scaled = gap(&|j| format!("{{atomt}}*{{atomy{j}}}"))?;
    let scaled = call(&scaled, &|_| Some("{atomg}".into()))?;
    if !matches!(zero(&format!("@diff({{atomt}},2) ({scaled})")), Some(Zero::Always(_))) {
        return None;
    }
    let slopes: Vec<String> = (0..=top).map(|i| if i == 0 { Some(k0.clone()) } else { closed(&format!("@diff({x},{i}) ({k0})"), sheet) }).collect::<Option<_>>()?;
    let edge = |i: usize| crate::basis::replaced(&slopes[i], &s, &format!("({x})")).map(|t| t.replace("{atomf}", &format!("{f}({x})")));
    // y^(j) = a_j + Σ b_ji ∫∂^i k f
    let mut now = (around("0"), vec![format!("({}-{})", around("1"), around("0"))]);
    let mut all = vec![now.clone()];
    for _ in 0..top {
        let mut a = format!("(@diff({x}) ({}))", now.0);
        let mut next = vec!["0".to_string(); now.1.len() + 1];
        for (i, c) in now.1.iter().enumerate() {
            a += &format!("+({c})*({})", edge(i)?);
            next[i] += &format!("+(@diff({x}) ({c}))");
            next[i + 1] += &format!("+({c})");
        }
        now = (format!("({a})"), next);
        all.push(now.clone());
    }
    let inside = gap(&|j| all[j].1.iter().enumerate().map(|(i, c)| format!("({c})*({})", slopes[i])).collect::<Vec<_>>().join("+"))?;
    let none = gap(&|_| "0".into())?;
    let inside = call(&format!("({inside})-({none})"), &|_| Some("{atomg}".into()))?;
    let rest = gap(&|j| all[j].0.clone())?;
    let names = [f.clone()];
    let same = matches!(zero(&inside), Some(Zero::Always(_))) && {
        let read = |t: &str| crate::parser::parse_with(t, &names).ok();
        let plain = with_definitions(sheet, || crate::antiderivatives::general(&read(&rest)?, &read("0")?, &names, sheet.params, &Default::default()));
        plain == Some(true)
    };
    let name = crate::expand::screen_name(&f);
    let shown = written(&c.line);
    let kind = if same {
        format!("成り立つ（真）。一覧の {shown} は、連続などんな {name} でも、この方程式を満たします（積分の端と中身を、分けて微分して確かめました）")
    } else {
        // 具体的な f で外れる点
        let why = [("s² + 1", "((#)^(2)+1)"), ("s", "(#)")].into_iter().find_map(|(face, form)| {
            let to = |a: &str| Some(form.replace('#', a));
            let body = call(&c.body, &to)?;
            let text = call(&gap(&|j| if j == 0 { format!("({body})") } else { format!("(@diff({x},{j}) ({body}))") })?, &to)?;
            match zero(&text)? {
                Zero::Never(p, d) => Some(format!("{name}(s) = {face} なら、{} で 左 − 右 = {}", vanish::point_text(&p), crate::critical::num_text(d))),
                _ => None,
            }
        })?;
        format!("一般には成り立たない（偽）。反例: {why}")
    };
    Some(answer(Answer { kind, latex: String::new() }))
}
