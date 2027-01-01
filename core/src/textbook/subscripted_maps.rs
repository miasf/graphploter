//! 文字を下に添えた写像 $g_a(x)=ax$・$\varphi_g(h)=ghg^{-1}$・$g_A(X)=AXA^{-1}$ の文を、決めた式を入れて開く。
//!
//! | 行 | 開いた文 |
//! |---|---|
//! | $g_x(y)=x+y$ の下の $g_2(3)=5$ | $(2)+(3)=5$ |
//! | $g_a(x)=x+a$ の下の $g_a\circ g_b=g_{a+b}$ | $((x)+(b))+(a)=(x)+(a+b)$ |
//! | $g_A(X)=AXA^{-1}$ の下の $g_A(XY)=g_A(X)g_A(Y)$ | 行列の文として（積の順を保つ） |
//! | $\varphi_g(h)=ghg^{-1}$ の下の $\varphi_a\circ\varphi_b=\varphi_{ab}$ | 群の元の文として（積の順を保つ） |
//!
//! 数の関数の、今までの道が読める行（$g_a(g_b(x))=g_{ab}(x)$ で成り立つもの）には触らない。成り立たないときは、反例を答える

use super::chance::poly::{read as fraction, Frac, Poly};
use super::{matrix_rules, Sheet};
use crate::derivatives::{answer, answered, told_with, Answer};
use crate::eval::Params;
use crate::generic::Scan;
use crate::parser::{parse, BinOp, Expr, Rel, Tok};
use crate::views::set_of_sets::{matching, split};

/// 行 `g_(a)(x)=…` の名前・下の文字・引数・右辺
#[derive(Debug)]
struct Map {
    /// 書いたとおりの名前（`{phi}` など）
    name: String,
    under: String,
    at: String,
    body: String,
}

#[cfg(test)]
fn tight(t: &str) -> String {
    t.chars().filter(|c| !c.is_whitespace()).collect()
}

fn one_letter(t: &str) -> bool {
    t.len() == 1 && t.starts_with(|c: char| c.is_ascii_alphabetic())
}

/// 行の頭の名前 `g`・`{phi}` の終わり
fn name_end(t: &str) -> Option<usize> {
    if t.starts_with('{') { Some(t.find('}')? + 1) } else { t.starts_with(|c: char| c.is_ascii_alphabetic()).then_some(1) }
}

impl Map {
    fn read(line: &str) -> Option<Map> {
        let line = line.trim();
        let n = name_end(line)?;
        let rest = line[n..].strip_prefix("_(")?;
        let (under, rest) = rest.split_once(")(")?;
        let (at, body) = rest.split_once(')')?;
        let body = body.trim_start().strip_prefix('=')?;
        let (under, at) = (under.trim(), at.trim());
        let fine = one_letter(under) && one_letter(at) && under != at && !body.contains(['=', '⦃', '⟦', '[', '@', '∈', '⇒', '⇔', ';', ',', '\'', '<', '>', '∘']);
        // 前の番号で決める F_k(x)=F_{k-1}(x)+k は、開いても自分が残り続ける（関数の列として、今までの道が読む）
        let fine = fine && !body.contains(&format!("{}_", &line[..n]));
        fine.then(|| Map { name: line[..n].into(), under: under.into(), at: at.into(), body: body.trim().into() })
    }

    /// $g_u(x)$ の値の文
    fn value(&self, under: &str, at: &str) -> Option<String> {
        let s = Scan::new(&self.body)?;
        let mut out = String::new();
        let mut from = 0;
        for k in 0..s.len_tokens() {
            let Some(Tok::Var(v)) = s.tok(k) else { continue };
            let by = if *v == self.under { under } else if *v == self.at { at } else { continue };
            out += &s.chars(from, s.start(k));
            let by = by.trim();
            out += &if one_letter(by) { format!(" {by} ") } else { format!("({by})") };
            from = s.end(k);
        }
        Some(format!("({}{})", out, s.chars(from, s.len())))
    }

    /// 名前の使われ方 1 つ: 始まり・下の文・引数の括弧の始まり
    fn next(&self, text: &str, from: usize) -> Option<(usize, String, usize)> {
        let mut from = from;
        loop {
            let k = text[from..].find(&format!("{}_", self.name))? + from;
            let after = k + self.name.len() + 1;
            let before = text[..k].chars().last();
            if before.is_some_and(|c| c.is_ascii_lowercase() && !self.name.starts_with('{') || matches!(c, '@' | '{' | '_')) && !before.is_some_and(|c| c.is_ascii_lowercase() && text[..k].trim_end().len() < k) {
                from = after;
                continue;
            }
            if text[after..].starts_with('(') {
                let end = matching(&text[after..])? + after;
                return Some((k, text[after + 1..end].to_string(), end + 1));
            }
            let digits = text[after..].find(|c: char| !c.is_ascii_digit()).unwrap_or(text.len() - after);
            if digits == 0 {
                return None;
            }
            return Some((k, text[after..after + digits].to_string(), after + digits));
        }
    }

    /// 引数を書いた使い方を全部開く。合成・引数の無い使い方が残れば None
    fn opened(&self, text: &str) -> Option<String> {
        let mut text = text.to_string();
        while let Some((k, under, open)) = self.next(&text, 0) {
            let rest = text[open..].trim_start();
            let open = text.len() - rest.len();
            if !rest.starts_with('(') {
                return None;
            }
            let end = matching(rest)? + open;
            let inner = self.opened(&text[open + 1..end])?;
            let now = self.value(&under, &inner)?;
            text.replace_range(k..end + 1, &now);
        }
        Some(text)
    }

    /// $g_a\circ g_b$・$g_{ab}$（引数の無い辺）に、引数 x を付けて開く
    fn applied(&self, side: &str) -> Option<String> {
        let mut value = self.at.clone();
        for part in split(side.trim(), |c| c == '∘').iter().rev() {
            let part = crate::views::set_of_sets::bare(part);
            let (0, under, end) = self.next(part, 0)? else { return None };
            if !part[end..].trim().is_empty() {
                return None;
            }
            value = self.value(&under, &value)?;
        }
        Some(value)
    }
}

/// 積と逆だけの式か（群の元の式として読める）
fn words_only(t: &str) -> bool {
    Scan::new(t).is_some_and(|s| (0..s.len_tokens()).all(|k| match s.tok(k) {
        Some(Tok::Var(v)) => one_letter(v),
        Some(Tok::LParen | Tok::RParen | Tok::Caret | Tok::Star) => true,
        Some(Tok::Minus) => k > 1 && s.tok(k - 1) == Some(&Tok::LParen) && s.tok(k - 2) == Some(&Tok::Caret),
        Some(Tok::Num(v)) => *v == 1.0 || k > 1 && matches!(s.tok(k - 1), Some(Tok::Minus | Tok::LParen)),
        Some(Tok::Rel(Rel::Eq)) => true,
        _ => false,
    }))
}

/// 群の語（文字と、逆か）
type Word = Vec<(String, bool)>;

fn inverse(w: &Word) -> Word {
    w.iter().rev().map(|(n, i)| (n.clone(), !i)).collect()
}

/// 積・べきの式を、約した語に
fn word(e: &Expr) -> Option<Word> {
    let mut out: Word = match e {
        Expr::Var(n) => vec![(n.clone(), false)],
        // 単位元
        Expr::Num(v) if *v == 1.0 => Vec::new(),
        Expr::Bin(BinOp::Mul, a, b) => [word(a)?, word(b)?].concat(),
        Expr::Bin(BinOp::Pow, a, k) => {
            let (k, back) = match &**k {
                Expr::Num(k) => (*k, false),
                Expr::Neg(k) => match &**k {
                    Expr::Num(k) => (*k, true),
                    _ => return None,
                },
                _ => return None,
            };
            if k.fract() != 0.0 || !(0.0..=20.0).contains(&k) {
                return None;
            }
            let w = word(a)?;
            let w = if back { inverse(&w) } else { w };
            (0..k as usize).flat_map(|_| w.clone()).collect()
        }
        _ => return None,
    };
    let mut k = 0;
    while k + 1 < out.len() {
        if out[k].0 == out[k + 1].0 && out[k].1 != out[k + 1].1 {
            out.drain(k..k + 2);
            k = k.saturating_sub(1);
        } else {
            k += 1;
        }
    }
    Some(out)
}

/// 反例に入れてみる、整数の行列（行列式は 1 か −1）
const ELEMENTS: [[[i64; 2]; 2]; 4] = [[[1, 1], [0, 1]], [[1, 0], [1, 1]], [[0, 1], [1, 0]], [[1, 0], [0, 1]]];

fn product(w: &Word, at: &dyn Fn(&str) -> [[i64; 2]; 2]) -> [[i64; 2]; 2] {
    w.iter().fold([[1, 0], [0, 1]], |p, (n, back)| {
        let m = at(n);
        let d = m[0][0] * m[1][1] - m[0][1] * m[1][0];
        let m = if *back { [[d * m[1][1], -d * m[0][1]], [-d * m[1][0], d * m[0][0]]] } else { m };
        std::array::from_fn(|i| std::array::from_fn(|j| p[i][0] * m[0][j] + p[i][1] * m[1][j]))
    })
}

/// 群の元の等式: どの群でも成り立つことと、約した語が同じことは同じ（自由群）。違えば、整数の行列の群での反例
fn group(text: &str) -> Option<String> {
    let (l, r) = text.split_once('=')?;
    let (l, r) = (word(&parse(l).ok()?)?, word(&parse(r).ok()?)?);
    let mut letters: Vec<String> = l.iter().chain(&r).map(|x| x.0.clone()).collect();
    letters.sort();
    letters.dedup();
    let names: Vec<String> = Scan::new(text)?.names();
    if l == r {
        return Some(format!("成り立つ（真）。どの群の元 {} でも（積の順を保って、両辺を約した語が同じです）", names.join("、")));
    }
    let n = ELEMENTS.len();
    let hit = (0..n.pow(u32::try_from(letters.len()).ok().filter(|k| *k <= 6)?)).find(|k| {
        let at = |x: &str| ELEMENTS[letters.iter().position(|y| y == x).map_or(0, |j| k / n.pow(j as u32) % n)];
        product(&l, &at) != product(&r, &at)
    })?;
    let list: Vec<String> = letters.iter().enumerate().map(|(j, x)| {
        let m = ELEMENTS[hit / n.pow(j as u32) % n];
        format!("{x} = [[{}, {}], [{}, {}]]", m[0][0], m[0][1], m[1][0], m[1][1])
    }).collect();
    Some(format!("成り立たない（偽）。群の元として読んだ反例（正則な行列の積の群）: {}", list.join("、")))
}

fn read(own: &str, map: &Map, lines: &[String], params: &Params) -> Option<(String, Vec<String>)> {
    if own.contains(['⇒', '⇔', '⦃', '⟦', '∈', '<', '>', '≤', '≥', '≠', '\'']) || ["@det", "@tr", "@rank"].iter().fold(own.to_string(), |t, w| t.replace(w, "")).contains('@') {
        return None;
    }
    let sides = split(own, |c| c == '=');
    let [l, r] = sides.as_slice() else { return None };
    let composed = own.contains('∘') || map.applied(l).is_some() && map.applied(r).is_some();
    let now = if composed { format!("{}={}", map.applied(l)?, map.applied(r)?) } else { map.opened(own)? };
    let note = vec!["上の行の写像の式を入れて計算しました".to_string()];
    // 大文字は行列
    if map.at.starts_with(|c: char| c.is_ascii_uppercase()) {
        let mut all: Vec<String> = lines.iter().filter(|l| l.trim() != own && Map::read(l).is_none()).cloned().collect();
        all.push(now.clone());
        let sheet = Sheet::new(params, &all, std::slice::from_ref(&now));
        let mut more = note;
        return matrix_rules::sure(&now, &sheet, &mut more).map(|t| (t, more));
    }
    // g・h・k の積と逆だけの式は、群の元
    let grouped = matches!(map.under.as_str(), "g" | "h" | "k") || matches!(map.at.as_str(), "g" | "h") || map.body.contains("^(-1)");
    if grouped && words_only(&now) {
        let kind = group(&now)?;
        return Some((answer(Answer { kind, latex: String::new() }), note));
    }
    // 1 回だけ使う g_2(x)=5 は、x を求める式・図形の式のことがある
    let uses = {
        let (mut from, mut n) = (0, 0);
        while let Some((_, _, end)) = map.next(own, from) {
            n += 1;
            from = end;
        }
        n
    };
    let closed = !Scan::new(&now)?.names().iter().any(|n| !matches!(n.as_str(), "pi" | "e"));
    if composed || uses > 1 && !closed {
        if let Some(found) = gap(&[now.split_once('=')?]) {
            let kind = found.map_or_else(|| "成り立つ（真）。文字がどの値でも（写像の式を入れて展開した両辺が同じです）".to_string(), |at| format!("成り立たない（偽）。反例: {at}"));
            return Some((answer(Answer { kind, latex: String::new() }), note));
        }
    }
    // 引数が数の g_2(3)=5・合成と、下が数の g_0(y)=f(y) は、開いた文を今までの道へ
    // （番号・文字の添字 f_n(x)=x^n の f_2(x) は、今までの道が図・恒等式まで読む。座標の字を添えた g_x(y) の g_2(y) だけ）
    let numeric = matches!(map.under.as_str(), "x" | "y" | "z") && {
        let (mut from, mut hit) = (0, false);
        while let Some((_, u, end)) = map.next(own, from) {
            hit |= u.trim().parse::<f64>().is_ok();
            from = end;
        }
        hit
    };
    (composed || closed || numeric).then_some((now, note))
}

/// 四則の等式の組が、どの値でも成り立つか。成り立てば Some(None)、崩れれば反例の文、読めなければ None
pub(super) fn gap(pairs: &[(&str, &str)]) -> Option<Option<String>> {
    for (l, r) in pairs {
        if let Some(at) = one_gap(l, r)? {
            return Some(Some(at));
        }
    }
    Some(None)
}

fn one_gap(l: &str, r: &str) -> Option<Option<String>> {
    let of = |t: &str| fraction(&parse(t).ok()?, &|n| Some(Frac::of(Poly::var(n))));
    let names = Scan::new(&format!("({l})-({r})"))?.names();
    let value = |f: &Frac, at: &dyn Fn(&str) -> i64| f.eval(&|n| Some(crate::exact::num::Rat::from(at(n))));
    let (l, r) = (of(l)?, of(r)?);
    if l.sub(&r)?.0.0.is_empty() {
        return Some(None);
    }
    // 小さい整数を入れて、両辺が違えば反例（等しい式なら、どの組でも同じ）
    for k in 1..=60i64 {
        let at = |n: &str| names.iter().position(|m| m == n).map_or(0, |j| (k * (j as i64 * 2 + 1) + j as i64) % 7 + 1 - i64::from(k % 3 == 0));
        let (Some(a), Some(b)) = (value(&l, &at), value(&r, &at)) else { continue };
        if a != b {
            let list: Vec<String> = names.iter().map(|n| format!("{} = {}", crate::views::choice::greek(n), at(n))).collect();
            return Some(Some(format!("{} のとき、左辺 {a}・右辺 {b}", list.join("、"))));
        }
    }
    None
}

/// 1 つの名前になって届く `{rho_P} (X)` を `{rho}_(P)(X)` に
fn spelled(line: &str) -> String {
    let mut out = line.to_string();
    let mut from = 0;
    while let Some(k) = out[from..].find('{').map(|k| k + from) {
        let Some(end) = out[k..].find('}').map(|e| e + k) else { break };
        from = end + 1;
        let Some((name, under)) = out[k + 1..end].split_once('_') else { continue };
        if !one_letter(under) || !crate::parser::is_greek_letter(name) || !out[end + 1..].trim_start().starts_with('(') {
            continue;
        }
        let now = format!("{{{name}}}_({under})");
        let rest = out[end + 1..].trim_start().to_string();
        out = format!("{}{now}{rest}", &out[..k]);
        from = k + now.len();
    }
    out
}

/// 写像の文の行を開く
pub(crate) fn open(src: &str, rows: &mut [String], params: &Params) {
    if crate::implicit_maps::fragment() || !src.contains("_(") && !src.contains("_") {
        return;
    }
    let lines: Vec<String> = src.lines().map(|l| spelled(l.trim())).collect();
    // 前の番号で決める F_k(x)=F_{k-1}(x)+k・互いに使う列は、開いても自分が残る（関数の列として、今までの道が読む）
    let returning = crate::self_calls::names(&lines);
    for row in rows.iter_mut() {
        let own = spelled(row.trim());
        if !own.contains('=') || answered(&own).is_some() {
            continue;
        }
        // g_A(X)=X は、上に g を決める行があれば、その g についての文
        let end = lines.iter().position(|l| *l == own).unwrap_or(lines.len());
        let Some(map) = lines[..end].iter().chain(lines.iter().filter(|l| **l != own && Map::read(&own).is_none())).filter_map(|l| Map::read(l)).filter(|m| !returning.contains(m.name.trim_matches(['{', '}']))).find(|m| m.next(&own, 0).is_some()) else { continue };
        // 下の文字・引数に、値（スライダー）が決まっていれば今までの道
        if params.contains_key(&map.under) || Scan::new(&own).is_none() {
            continue;
        }
        if let Some((now, notes)) = read(&own, &map, &lines, params) {
            told_with(&now, notes, vec![map.name.trim_matches(['{', '}']).to_string()]);
            *row = now;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn maps_open() {
        let g = Map::read("g_(a)(x)=x+a").unwrap();
        assert_eq!(tight(&g.opened("g_(a)(g_(b)(x))=g_(a+b)(x)").unwrap()), "(((x+b))+a)=(x+(a+b))");
        assert_eq!(tight(&g.applied("g_(a)∘g_(b)").unwrap()), "(((x+b))+a)");
        assert_eq!(tight(&g.opened("g_2(3)=5").unwrap()), "((3)+(2))=5");
        let p = Map::read("{phi}_(g)(h)=ghg^(-1)").unwrap();
        assert_eq!(tight(&p.applied("{phi}_(ab)").unwrap()), "((ab)h(ab)^(-1))");
        assert!(Map::read("B_(r)(a)=⦃x∣abs(x-a)<r⦄").is_none());
        // 前の番号で決める列は、ここでは読まない（開き続けて終わらない）
        assert!(Map::read("F_(k)(s)=F_(k-1)(s)+k").is_none());
        assert!(Map::read("{phi}_(n)(t)=2{phi}_(n-1)(t)").is_none());
    }
}
