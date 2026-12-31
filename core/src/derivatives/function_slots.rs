//! 引数に関数の式を入れる、ロンスキー行列式とラプラス変換の決まり。
//!
//! | 書いた行 | 読む行 |
//! |---|---|
//! | `W(f,g)=fg'-f'g`（か行列式）と `W(cos x,sin x)=1` | `∀x` を付けて、右辺の f・g・f'・g' に式とその導関数を入れた文 |
//! | $W$ を決めていない `W(e^x,xe^x)=e^{2x}` | $W(f_1,\dots,f_n)=\det(f_j^{(i-1)})$ |
//! | $\mathcal L[f''](s)=s^2\mathcal L[f](s)-sf(0)-f'(0)$ | 決めていない $f$ の導関数の変換を、部分積分した $s^k\mathcal L[f]-\sum_j s^{k-1-j}f^{(j)}(0)$ に |
//!
//! ラプラス変換の決まりは、$f$ とその導関数が指数関数の大きさで押さえられ、積分が収束する $s$ について

use super::{answer, taken, with_definitions, Answer};
use crate::exact::vanish::{self, Zero};
use crate::generic::Scan;
use crate::parser::{Rel, Tok};
use crate::textbook::{Read, Sheet};

/// 右辺に仮引数の導関数のある関数の行 `W(f,g)=fg'-f'g`
fn slotted(line: &str) -> Option<(String, Vec<String>, String)> {
    let s = Scan::new(line)?;
    let (Some(Tok::Var(name)), Some(Tok::LParen)) = (s.tok(0), s.tok(1)) else { return None };
    let end = s.close(1)?;
    if s.tok(end + 1) != Some(&Tok::Rel(Rel::Eq)) {
        return None;
    }
    let args: Vec<String> = s.arguments(1, end).iter().map(|a| a.trim().to_string()).collect();
    let body = s.from(end + 2);
    let b = Scan::new(&body)?;
    let primed = args.iter().any(|a| b.uses(a).any(|k| b.tok(k + 1) == Some(&Tok::Prime)));
    let letter = |a: &String| a.chars().count() == 1 && a.chars().all(char::is_alphabetic);
    (primed && args.iter().all(letter)).then(|| (name.clone(), args, body))
}

/// 式 `a` の k 回の導関数（x で）
fn derived(a: &str, k: usize, x: &str) -> String {
    match k {
        0 => format!("({a})"),
        1 => format!("(@diff({x}) ({a}))"),
        k => format!("(@diff({x},{k}) ({a}))"),
    }
}

fn put(body: &str, names: &[String], values: &[String], x: &str) -> Option<String> {
    let s = Scan::new(body)?;
    let (mut out, mut from) = (String::new(), 0);
    for k in 0..s.len_tokens() {
        let Some(Tok::Var(v)) = s.tok(k) else { continue };
        let Some(i) = names.iter().position(|n| n == v) else { continue };
        let next = s.after_primes(k);
        out += &s.chars(from, s.start(k));
        out += &derived(&values[i], next - k - 1, x);
        from = s.end(next - 1);
    }
    Some(out + &s.chars(from, s.len()))
}

pub(super) fn wronskian(line: &str, sheet: &Sheet, notes: &mut Vec<String>) -> Read {
    let line = line.trim();
    if !line.contains('=') || line.contains(['∈', '⇒', '⇔', '⦃', '∣', '⟦']) {
        return Ok(None);
    }
    let Some(s) = Scan::new(line) else { return Ok(None) };
    let given: Vec<_> = sheet.lines.iter().filter(|l| l.trim() != line).filter_map(|l| slotted(l)).collect();
    let own = !taken(sheet, "W") && !sheet.params.contains_key("W");
    let (mut out, mut from) = (String::new(), 0);
    let mut letter: Option<String> = None;
    let mut used = Vec::new();
    for k in 0..s.len_tokens() {
        let (Some(Tok::Var(v)), Some(Tok::LParen)) = (s.tok(k), s.tok(k + 1)) else { continue };
        let known = given.iter().find(|g| g.0 == *v);
        if s.start(k) < from || known.is_none() && !(own && v == "W") {
            continue;
        }
        let Some(end) = s.close(k + 1) else { return Ok(None) };
        let args: Vec<String> = s.arguments(k + 1, end).iter().map(|a| a.trim().to_string()).collect();
        // 引数の式の文字: x か t
        let names: Vec<String> = args.iter().filter_map(|a| Scan::new(a)).flat_map(|a| a.names()).collect();
        let Some(x) = ["x", "t"].into_iter().find(|x| names.iter().any(|n| n == x) && !sheet.params.contains_key(*x)) else {
            if known.is_none() { return Ok(None) } else { continue }
        };
        if letter.as_deref().is_some_and(|l| l != x) || args.len() < 2 || args.len() > 4 {
            return Ok(None);
        }
        letter = Some(x.into());
        let new = match known {
            Some((_, formal, body)) if formal.len() == args.len() => match put(body, formal, &args, x) {
                Some(t) => t,
                None => return Ok(None),
            },
            Some(_) => return Ok(None),
            None => {
                let rows: Vec<String> = (0..args.len()).map(|i| args.iter().map(|a| derived(a, i, x)).collect::<Vec<_>>().join(",")).collect();
                notes.push("W(f, g, …) は、ロンスキー行列式（関数とその導関数を、行に並べた行列式）と読みました".into());
                format!("@det(⟦{}⟧)", rows.join(";"))
            }
        };
        out += &s.chars(from, s.start(k));
        out += &format!("({new})");
        from = s.end(end);
        used.push(v.clone());
    }
    let Some(x) = letter else { return Ok(None) };
    out += &s.chars(from, s.len());
    super::remember(used);
    if line.starts_with("@forall") {
        return Ok(Some(out));
    }
    // どの x でも（決めていない文字 a, b のどの値でも）等しいか
    let letters: Vec<String> = Scan::new(&out).map(|t| t.names()).unwrap_or_default().into_iter().filter(|n| !sheet.params.contains_key(n) && !taken(sheet, n) && !matches!(n.as_str(), "e" | "i" | "pi")).collect();
    if let Some((l, r)) = out.split_once('=').filter(|(_, r)| !r.contains('=')) {
        let found = with_definitions(sheet, || {
            let (t, a) = vanish::term_with(&format!("({l})-({r})"), sheet.params, &letters).ok()?;
            Some(vanish::decide(&t, &a, &[], sheet.params))
        });
        let shown = letters.iter().map(|n| crate::expand::screen_name(n)).collect::<Vec<_>>().join("、");
        match found {
            Some(Zero::Always(_)) => return Ok(Some(answer(Answer { kind: format!("成り立つ（真）。両辺が決まるどの {shown} でも等しい"), latex: String::new() }))),
            Some(Zero::Never(p, d)) => return Ok(Some(answer(Answer { kind: format!("成り立たない（偽）。反例: {}（左 − 右 = {}）", vanish::point_text(&p), crate::critical::num_text(d)), latex: String::new() }))),
            _ => {}
        }
    }
    Ok(Some(format!("@forall({x}) {out}")))
}

/// 決めていない関数 f の導関数の、ラプラス変換の式
pub(super) fn laplace(line: &str, sheet: &Sheet, _: &mut Vec<String>) -> Read {
    if let Some(t) = inverted(line, sheet) {
        return Ok(Some(t));
    }
    if line.matches("@laplace(").count() < 1 || line.contains(['⇒', '⇔', '⦃', '∣', '⟦', '<', '>', '≠', '∧']) {
        return Ok(None);
    }
    let Some(s) = Scan::new(line) else { return Ok(None) };
    let (mut out, mut from) = (String::new(), 0);
    let mut function: Option<String> = None;
    let mut at: Option<String> = None;
    for k in 0..s.len_tokens() {
        if s.start(k) < from {
            continue;
        }
        // @at(@laplace(t)(…),x,s)
        if !matches!(s.tok(k), Some(Tok::Op(o)) if o == "at") {
            continue;
        }
        let Some(end) = s.close(k + 1) else { return Ok(None) };
        let args = s.arguments(k + 1, end);
        let [inner, _, place] = args.as_slice() else { continue };
        let Some(i) = Scan::new(inner).filter(|i| matches!(i.tok(0), Some(Tok::Op(o)) if o == "laplace")) else { continue };
        let Some(close) = i.close(1) else { return Ok(None) };
        let t = i.arguments(1, close).first().map(|t| t.trim().to_string()).unwrap_or_default();
        let place = place.trim().to_string();
        if at.as_ref().is_some_and(|a| *a != place) || place.chars().count() != 1 || sheet.params.contains_key(&place) {
            return Ok(None);
        }
        at = Some(place.clone());
        let Some(b) = Scan::new(&i.from(close + 1)) else { return Ok(None) };
        // 中身: f の導関数の 1 次式。f^{(k)} を s^k F − … に替える
        let (mut text, mut last) = (String::new(), 0);
        let mut hits = 0;
        let mut j = 0;
        while j < b.len_tokens() {
            let Some(Tok::Var(v)) = b.tok(j) else {
                j += 1;
                continue;
            };
            let after = b.after_primes(j);
            let own = v.len() == 1 && matches!(v.as_str(), "f" | "g" | "h" | "u" | "v" | "y") && !taken(sheet, v);
            if !own {
                // t そのもの・ほかの関数を掛けた式は、この決まりでは直せない
                if *v == t {
                    return Ok(if hits == 0 && function.is_none() { by_integral(line, sheet) } else { None });
                }
                j += 1;
                continue;
            }
            let mut stop = after;
            if b.tok(after) == Some(&Tok::LParen) {
                let Some(c) = b.close(after) else { return Ok(None) };
                if b.chars(b.end(after), b.start(c)).trim() != t {
                    return Ok(None);
                }
                stop = c + 1;
            }
            if function.as_ref().is_some_and(|f| f != v) {
                return Ok(None);
            }
            function = Some(v.clone());
            hits += 1;
            let order = after - j - 1;
            let mut piece = format!("({place})^({order})*{{atomu}}");
            for d in 0..order {
                piece += &format!("-({place})^({})*{{atomv{d}}}", order - 1 - d);
            }
            text += &b.chars(last, b.start(j));
            text += &format!("({piece})");
            last = b.end(stop - 1);
            j = stop;
        }
        if hits == 0 {
            return Ok(by_integral(line, sheet));
        }
        text += &b.chars(last, b.len());
        // 関数どうしの積でないこと: 1 次の同次式
        let linear = with_definitions(sheet, || {
            let names = Scan::new(&text).map(|t| t.names()).unwrap_or_default();
            let scaled = names.iter().filter(|n| n.starts_with("atom")).try_fold(text.clone(), |t, n| crate::basis::replaced(&t, n, &format!("({{atomk}}*{{{n}}})")))?;
            let letters: Vec<String> = names.into_iter().chain(["atomk".to_string()]).collect();
            let (t, a) = vanish::term_with(&format!("({scaled})-{{atomk}}*({text})"), sheet.params, &letters).ok()?;
            Some(matches!(vanish::decide(&t, &a, &[], sheet.params), Zero::Always(_)))
        });
        if linear != Some(true) {
            return Ok(None);
        }
        out += &s.chars(from, s.start(k));
        out += &format!("({text})");
        from = s.end(end);
    }
    let (Some(f), Some(place)) = (function, at) else { return Ok(None) };
    out += &s.chars(from, s.len());
    // 残りの f(0)・f'(0)
    let Some(rest) = Scan::new(&out) else { return Ok(None) };
    let (mut text, mut last) = (String::new(), 0);
    for k in rest.uses(&f).collect::<Vec<_>>() {
        let after = rest.after_primes(k);
        let Some(c) = rest.close(after).filter(|_| rest.tok(after) == Some(&Tok::LParen)) else { return Ok(None) };
        if rest.chars(rest.end(after), rest.start(c)).trim() != "0" {
            return Ok(None);
        }
        text += &rest.chars(last, rest.start(k));
        text += &format!("{{atomv{}}}", after - k - 1);
        last = rest.end(c);
    }
    text += &rest.chars(last, rest.len());
    let Some((l, r)) = text.split_once('=').filter(|(_, r)| !r.contains('=')) else { return Ok(None) };
    let letters: Vec<String> = Scan::new(&text).map(|t| t.names()).unwrap_or_default().into_iter().filter(|n| !sheet.params.contains_key(n) && !taken(sheet, n)).collect();
    let found = with_definitions(sheet, || {
        let (t, a) = vanish::term_with(&format!("({l})-({r})"), sheet.params, &letters).ok()?;
        Some(vanish::decide(&t, &a, &[], sheet.params))
    });
    let name = crate::expand::screen_name(&f);
    let kind = match found {
        Some(Zero::Always(_)) => format!("成り立つ（真）。部分積分から（{name} とその導関数が指数関数の大きさで押さえられ、積分が収束するどの {place} でも）"),
        Some(Zero::Never(..)) => format!("一般には成り立たない（偽）。部分積分すると、𝓛[{name}′]({place}) = {place}𝓛[{name}]({place}) − {name}(0) なので、両辺の係数が違います"),
        _ => return Ok(None),
    };
    Ok(Some(answer(Answer { kind, latex: String::new() })))
}

/// 決めた式の変換 $\mathcal L[e^{at}\cos bt](s)=\dots$ を、定義の積分 $\int_0^\infty e^{-st}e^{at}\cos bt\,dt$ の等式に
fn by_integral(line: &str, sheet: &Sheet) -> Option<String> {
    let s = Scan::new(line)?;
    if s.names().iter().any(|n| crate::antiderivatives::GENERAL.contains(&n.as_str()) && (0..s.len_tokens()).any(|k| matches!(s.tok(k), Some(Tok::Var(v)) if v == n && s.tok(s.after_primes(k)) == Some(&Tok::LParen)))) {
        return None;
    }
    let (mut out, mut from) = (String::new(), 0);
    for k in 0..s.len_tokens() {
        if s.start(k) < from || !matches!(s.tok(k), Some(Tok::Op(o)) if o == "at") {
            continue;
        }
        let end = s.close(k + 1)?;
        let args = s.arguments(k + 1, end);
        let [inner, _, place] = args.as_slice() else { continue };
        let i = Scan::new(inner)?;
        if !matches!(i.tok(0), Some(Tok::Op(o)) if o == "laplace") {
            continue;
        }
        let close = i.close(1)?;
        let t = i.arguments(1, close).first()?.trim().to_string();
        if Scan::new(place)?.uses(&t).next().is_some() {
            return None;
        }
        out += &s.chars(from, s.start(k));
        out += &format!("(@int({t},0,∞)(e^(-({})*{t})*({})))", place.trim(), i.from(close + 1));
        from = s.end(end);
    }
    // 決めていない文字が s のほかにも要るものだけ（数だけの式は、変換の表で計算する）
    let _ = sheet;
    (from > 0).then(|| out + &s.chars(from, s.len()))
}

/// 逆変換の等式 $\mathcal L^{-1}\left[\frac1{s(s+1)}\right](t)=1-e^{-t}$: 部分分数で計算した式と比べる
fn inverted(line: &str, sheet: &Sheet) -> Option<String> {
    if line.matches("@ilaplace(").count() != 1 || line.contains(['⇒', '⇔', '⦃', '∣', '⟦', '<', '>', '≠', '∧']) {
        return None;
    }
    let s = Scan::new(line)?;
    let k = (0..s.len_tokens()).find(|k| matches!(s.tok(*k), Some(Tok::Op(o)) if o == "at"))?;
    let end = s.close(k + 1)?;
    let args = s.arguments(k + 1, end);
    let [inner, _, place] = args.as_slice() else { return None };
    let i = Scan::new(inner)?;
    if !matches!(i.tok(0), Some(Tok::Op(o)) if o == "ilaplace") {
        return None;
    }
    let close = i.close(1)?;
    let v = i.arguments(1, close).first()?.trim().to_string();
    let t = place.trim().to_string();
    if t.chars().count() != 1 || sheet.params.contains_key(&t) || t == v {
        return None;
    }
    with_definitions(sheet, || {
        let (f, _) = vanish::term_with(&i.from(close + 1), sheet.params, std::slice::from_ref(&v)).ok()?;
        let style = crate::exact::latex::Style { decimal: false, input: false };
        let g = crate::exact::laplace::inverse(&f, &v, &t, &style, &crate::exact::Budget::new(200_000)).ok()?.value;
        if crate::exact::laplace::has_step(&g) {
            return None;
        }
        let text = format!("{}({}){}", s.chars(0, s.start(k)), crate::exact::latex::to_engine(&g), s.chars(s.end(end), s.len()));
        let (l, r) = text.split_once('=').filter(|(_, r)| !r.contains('='))?;
        let (gap, a) = vanish::term_with(&format!("({l})-({r})"), sheet.params, std::slice::from_ref(&t)).ok()?;
        let kind = match vanish::decide(&gap, &a, &[], sheet.params) {
            Zero::Always(_) => format!("成り立つ（真）。どの {t} > 0 でも（部分分数に分けて計算した逆変換と、もう片方の式が同じ）"),
            Zero::Never(p, d) => format!("成り立たない（偽）。反例: {}（左 − 右 = {}）", vanish::point_text(&p), crate::critical::num_text(d)),
            Zero::Unknown => return None,
        };
        Some(answer(Answer { kind, latex: String::new() }))
    })
}
