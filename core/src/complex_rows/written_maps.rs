//! 複素関数の写し方の、教科書の定義の式のままの行を、今までの道が読める書き方にそろえる（図は [`crate::views::complex_map`]）。
//!
//! | 書き方 | 直し方 |
//! |---|---|
//! | $\{w\mid\exists z\in D,\ f(z)=w\}$ | $\{f(z)\mid z\in D\}$ |
//! | $f^{-1}(\{p\})\cap D$ | $\{z\mid z\in D,\ f(z)=p\}$ |
//! | $z\in D$ と等式で決めた集合 | $D$ の条件を開く |
//! | 集合・$\forall$・$\max$・$\min$・$\lim$・$\iint_D$・$\det Df$ と同じ行の $f_z(p)$・$f_{\bar z}(p)$ | 計算した式 |
//! | $\frac12\left(\frac{\partial f}{\partial x}+i\frac{\partial f}{\partial y}\right)$ | $f_x=f_z+f_{\bar z}$・$f_y=i(f_z-f_{\bar z})$ を計算した式 |
//! | $\left\lvert\frac{f_{\bar z}(p)}{f_z(p)}\right\rvert$ の分母が 0 | ∞ と「決まらない」（0/0）を分ける |
//! | $\iint_D\lvert f'(z)\rvert^2$（$f$ は正則） | $x,y$ の式 |
//! | $\max_\theta\lvert Ae^{i\theta}+Be^{-i\theta}\rvert$（$2\pi$ の区間） | $\lvert A\rvert+\lvert B\rvert$（$\min$ は $\bigl\lvert\lvert A\rvert-\lvert B\rvert\bigr\rvert$） |

use super::plane_maps::{engine, map_of, named_slope, read_term, real_form, slope, verdict, Map};
use super::*;
use crate::derivatives::wirtinger::{split, BAR, Z};
use crate::exact::term::{add, mul, neg};
use crate::exact::{commands, diff, vanish};
use crate::functions::Func;

const PARTS: &str = "F_z = ½(∂_x − i∂_y)F、F_z̄ = ½(∂_x + i∂_y)F で計算しました";

fn complex_map(page: &Page, f: &str) -> Option<Map> {
    map_of(page, f).filter(Map::complex)
}

fn outer(t: &str) -> &str {
    let mut t = t.trim();
    while let Some(s) = Scan::new(t) {
        if s.tok(0) == Some(&Tok::LParen) && s.close(0) == Some(s.len_tokens() - 1) && s.arguments(0, s.len_tokens() - 1).len() == 1 {
            t = t[1..t.len() - 1].trim();
        } else {
            break;
        }
    }
    t
}

/// $f_z(p)$ の 1 つ: 終わりの字句と、計算した式。点が無ければ $z$ の式
fn part_at(page: &Page, s: &Scan, k: usize) -> Option<Result<(usize, Term), String>> {
    let (f, bar, e, _) = named_slope(s, k)?;
    let m = complex_map(page, &f)?;
    let mut go = || -> Result<(usize, Term), String> {
        let t = slope(page, &m, bar)?;
        if s.tok(e + 1) != Some(&Tok::LParen) {
            return Ok((e, t));
        }
        let c = s.close(e + 1).ok_or("括弧が閉じていません")?;
        let at = s.arguments(e + 1, c);
        let [p] = &at[..] else { return Err("複素関数の微分には、点を 1 つ書いてください".into()) };
        if tight(p) == "z" {
            return Ok((c, t));
        }
        let p = read_term(page, p)?;
        Ok((c, neat(&diff::subst(&diff::subst(&t, BAR, &split(&p, true)?), Z, &p))))
    };
    Some(go())
}

/// 行の $f_z,f_{\bar z}$ の全部を、計算した式の文に
fn put_parts(page: &Page, line: &str) -> Result<Option<String>, String> {
    let Some(s) = Scan::new(line) else { return Ok(None) };
    let (mut out, mut from, mut k) = (String::new(), 0, 0);
    while k < s.len_tokens() {
        let Some(found) = part_at(page, &s, k) else {
            k += 1;
            continue;
        };
        let (e, t) = found?;
        out.push_str(&s.chars(from, s.start(k)));
        out.push_str(&format!("({})", engine(&t)));
        from = s.end(e);
        k = e + 1;
    }
    out.push_str(&s.chars(from, s.len()));
    Ok((from > 0).then_some(out))
}

/// 波括弧の集合の 1 つずつを `f` で替える（いちばん内側から）
fn each_set(line: &str, f: &dyn Fn(&str) -> Option<String>) -> Option<String> {
    let mut now = line.to_string();
    let mut any = false;
    let mut from = 0;
    while let Some(a) = now[from..].find('⦃').map(|k| from + k) {
        let mut depth = 0;
        let end = now[a..].char_indices().find_map(|(k, c)| {
            depth += match c {
                '⦃' => 1,
                '⦄' => -1,
                _ => 0,
            };
            (depth == 0).then_some(a + k + c.len_utf8())
        })?;
        match f(&now[a..end]) {
            Some(new) => {
                now = format!("{}{new}{}", &now[..a], &now[end..]);
                from = a + new.len();
                any = true;
            }
            None => from = a + '⦃'.len_utf8(),
        }
    }
    any.then_some(now)
}

/// $\{w\mid\exists z\in D,\ \dots\}$ → $\{f(z)\mid z\in D\}$。∃ の中の、w の等式のほかの条件は D の側へ
fn built(set: &str) -> Option<String> {
    let inside = set.strip_prefix('⦃')?.strip_suffix('⦄')?;
    let (left, cond) = inside.split_once('∣')?;
    let w = crate::views::set_of_sets::name_of(left.trim().trim_end_matches("∈ℂ"))?;
    let mut all = Vec::new();
    conditions(cond, &mut all);
    // w∈ℂ と、∃ が 1 つ
    let rest: Vec<&String> = all.iter().filter(|c| tight(c) != format!("{w}∈ℂ")).collect();
    let [one] = rest[..] else { return None };
    let s = Scan::new(one)?;
    if !matches!(s.tok(0), Some(Tok::Op(o)) if o == "exists") {
        return None;
    }
    let e = s.close(1)?;
    let range = s.chars(s.end(1), s.start(e));
    let (z, set) = range.split_once('∈')?;
    let (z, set) = (z.trim(), set.trim());
    if !matches!(z, "z" | "w" | "zeta" | "u" | "v") || z == w {
        return None;
    }
    let mut parts = Vec::new();
    conditions(&s.from(e + 1), &mut parts);
    let value = |c: &String| -> Option<String> {
        let (a, b) = sides(c)?;
        let other = if tight(b) == w { a } else if tight(a) == w { b } else { return None };
        (!names(other).contains(&w) && names(other).iter().any(|n| n == z)).then(|| other.trim().to_string())
    };
    let at = parts.iter().position(|c| value(c).is_some())?;
    let v = value(&parts[at])?;
    parts.remove(at);
    if parts.iter().any(|c| names(c).contains(&w)) {
        return None;
    }
    if parts.is_empty() && set != "ℂ" {
        return Some(format!("⦃{v}∣{z}∈{set}⦄"));
    }
    let more: String = parts.iter().map(|c| format!("∧({c})")).collect();
    Some(format!("⦃{v}∣({z}∈{set}){more}⦄"))
}

/// 条件を「かつ」と、いちばん外のカンマで分ける（∃ の文は、そこから後ろの全部で 1 つ）
fn conditions(text: &str, out: &mut Vec<String>) {
    let t = outer(text);
    let Some(s) = Scan::new(t) else { return out.push(t.into()) };
    let mut from = 0;
    for k in 0..s.len_tokens() {
        if !s.around(k).is_empty() {
            continue;
        }
        if matches!(s.tok(k), Some(Tok::Op(o)) if matches!(o.as_str(), "exists" | "forall")) {
            break;
        }
        let cut = matches!(s.tok(k), Some(Tok::Comma)) || tight(&s.chars(s.start(k), s.end(k))) == "∧";
        if cut {
            let one = s.chars(from, s.start(k));
            if outer(&one) == t { out.push(one) } else { conditions(&one, out) }
            from = s.end(k);
        }
    }
    let last = s.chars(from, s.len());
    if from == 0 { out.push(last.trim().into()) } else { conditions(&last, out) }
}

/// 複素数の集合の名前 D の条件（$D=\{z\mid\dots\}$ の右。文字は z に直す）
fn condition_of(page: &Page, name: &str, z: &str) -> Option<String> {
    let right = page.value(name)?;
    let t = outer(&right).strip_prefix('⦃')?.strip_suffix('⦄')?.to_string();
    let (left, cond) = t.split_once('∣')?;
    let own = left.trim();
    if !cond.contains(&format!("{own}∈ℂ")) || cond.contains('⦃') || cond.contains("@exists") || cond.contains("@forall") {
        return None;
    }
    let s = Scan::new(cond)?;
    let (mut out, mut from) = (String::new(), 0);
    for k in 0..s.len_tokens() {
        if s.tok(k) == Some(&Tok::Var(own.into())) {
            out.push_str(&s.chars(from, s.start(k)));
            out.push_str(z);
            from = s.end(k);
        }
    }
    out.push_str(&s.chars(from, s.len()));
    Some(out)
}

/// $\{z\mid z\in D,\ f(z)=p\}$ の $z\in D$ を、D の条件に
fn solved(page: &Page, set: &str) -> Option<String> {
    let inside = set.strip_prefix('⦃')?.strip_suffix('⦄')?;
    let (left, cond) = inside.split_once('∣')?;
    let z = left.trim();
    if !matches!(z, "z" | "w" | "zeta") || cond.contains('⦃') || cond.contains("@exists") || cond.contains("@forall") {
        return None;
    }
    let mut all = Vec::new();
    conditions(cond, &mut all);
    let equation = |c: &String| sides(c).is_some_and(|(a, b)| names(a).iter().chain(&names(b)).any(|n| n == z));
    if !all.iter().any(equation) {
        return None;
    }
    let mut any = false;
    let list: Vec<String> = all
        .iter()
        .map(|c| match tight(c).strip_prefix(&format!("{z}∈")).and_then(|n| condition_of(page, n, z)) {
            Some(own) => {
                any = true;
                let mut parts = Vec::new();
                conditions(&own, &mut parts);
                parts.iter().map(|p| format!("({p})")).collect::<Vec<_>>().join("∧")
            }
            None => format!("({c})"),
        })
        .collect();
    any.then(|| format!("⦃{z}∣{}⦄", list.join("∧")))
}

/// $f^{-1}(\{p\})\cap D$・$D\cap f^{-1}(\{p\})$
fn cut_fibre(page: &Page, line: &str) -> Option<String> {
    let s = Scan::new(line)?;
    (0..s.len_tokens()).find_map(|k| {
        let (end, set) = super::plane_maps::fibre(&s, page, k, true)?;
        let Some(Tok::Var(f)) = s.tok(k) else { return None };
        complex_map(page, f)?;
        let cap = |j: usize| j < s.len_tokens() && tight(&s.chars(s.start(j), s.end(j))) == "∩";
        let name = |j: usize| if let Some(Tok::Var(d)) = s.tok(j) { page.value(d).filter(|r| r.contains('⦃')).map(|_| d.clone()) } else { None };
        let (a, b, d) = if cap(end + 1) {
            (k, end + 2, name(end + 2)?)
        } else if k >= 2 && cap(k - 1) {
            (k - 2, end, name(k - 2)?)
        } else {
            return None;
        };
        let new = set.replacen("∈ℂ)", &format!("∈{d})"), 1);
        Some(format!("{}{new}{}", s.until(a), s.from(b + 1)))
    })
}

/// 分数の全部が $[\lvert]f_{\bar z}(p)[\rvert]/[\lvert]f_z(p)[\rvert]$（全体の絶対値つきでもよい）で、分母の値が 0 のとき
fn point_ratio(page: &Page, line: &str) -> Result<Option<(String, Told)>, String> {
    let both = sides(line);
    let left = both.map_or(line, |b| b.0);
    let bars = |t: &str| -> String {
        let t = outer(t);
        let Some(s) = Scan::new(t) else { return t.into() };
        let whole = matches!(s.tok(0), Some(Tok::Func(Func::Abs))) && s.tok(1) == Some(&Tok::LParen) && s.close(1) == Some(s.len_tokens() - 1);
        if whole { outer(&s.chars(s.end(1), s.start(s.len_tokens() - 1))).to_string() } else { t.to_string() }
    };
    let t = bars(left);
    let Some(s) = Scan::new(&t) else { return Ok(None) };
    let Some(k) = (0..s.len_tokens()).find(|k| s.tok(*k) == Some(&Tok::Slash) && s.around(*k).is_empty()) else { return Ok(None) };
    let value = |t: &str| -> Option<Result<Term, String>> {
        let t = bars(t);
        let s = Scan::new(&t)?;
        let called = s.tok(s.len_tokens() - 1) == Some(&Tok::RParen);
        part_at(page, &s, 0).filter(|r| called && r.as_ref().map_or(true, |r| r.0 + 1 == s.len_tokens())).map(|r| r.map(|r| r.1))
    };
    let (Some(n), Some(d)) = (value(&s.until(k)), value(&s.from(k + 1))) else { return Ok(None) };
    let (n, d) = (n?, d?);
    if !d.is_number() || !vanish::vanishes(&d) {
        return Ok(None);
    }
    let undecided = vanish::vanishes(&n);
    let infinite = both.map(|b| matches!(tight(b.1).as_str(), "∞" | "inf" | "infinity" | "(∞)"));
    let kind = match (undecided, infinite) {
        (true, None) => "決まりません: 分子も分母も 0 です（0/0）",
        (false, None) => "∞: 分母だけが 0 です",
        (false, Some(true)) => "成り立つ（真）。分母だけが 0 なので ∞",
        (false, Some(false)) => "成り立たない（偽）。左辺は ∞（分母だけが 0）",
        (true, _) => "真偽を決められません。左辺が 0/0 で、値がありません",
    };
    Ok(Some((said(kind.into(), String::new()), Told { names: names(line), notes: vec![PARTS.into()] })))
}

/// $\frac{\partial f}{\partial x}$・$\frac{\partial f}{\partial y}$（f は複素関数）を、計算した式に
fn real_parts(page: &Page, line: &str) -> Result<Option<String>, String> {
    if !line.contains("@diff(x)") && !line.contains("@diff(y)") || page.taken("x") || page.taken("y") {
        return Ok(None);
    }
    let Some(s) = Scan::new(line) else { return Ok(None) };
    let (mut out, mut from) = (String::new(), 0);
    for k in 0..s.len_tokens() {
        let along = match (s.tok(k), s.tok(k + 2), s.tok(k + 3), s.tok(k + 4)) {
            (Some(Tok::Op(o)), Some(Tok::Var(v)), Some(Tok::RParen), Some(Tok::Var(f))) if o == "diff" && matches!(v.as_str(), "x" | "y") => complex_map(page, f).map(|m| (m, v == "y")),
            _ => None,
        };
        let Some((m, up)) = along else { continue };
        // f(z) と書いてもよい。点を入れたものは、今までの道
        let end = match s.tok(k + 5) {
            Some(Tok::LParen) => match s.close(k + 5) {
                Some(c) if s.arguments(k + 5, c) == m.args => c,
                _ => return Ok(None),
            },
            _ => k + 4,
        };
        let (a, b) = (slope(page, &m, false)?, slope(page, &m, true)?);
        let t = if up { mul(vec![i(), add(vec![a, neg(b)])]) } else { add(vec![a, b]) };
        out.push_str(&s.chars(from, s.start(k)));
        out.push_str(&format!("({})", engine(&neat(&commands::expand(&t)))));
        from = s.end(end);
    }
    out.push_str(&s.chars(from, s.len()));
    Ok((from > 0).then_some(out))
}

/// 積分の中の $\lvert f'(z)\rvert^2$（f は正則）を、x, y の式に
fn squared_slope(page: &Page, line: &str) -> Result<Option<String>, String> {
    let Some(s) = Scan::new(line) else { return Ok(None) };
    let (mut out, mut from) = (String::new(), 0);
    for k in 0..s.len_tokens() {
        if !matches!(s.tok(k), Some(Tok::Func(Func::Abs))) || s.tok(k + 1) != Some(&Tok::LParen) {
            continue;
        }
        let Some(e) = s.close(k + 1) else { continue };
        let inside = tight(&s.chars(s.end(k + 1), s.start(e)));
        let Some((f, rest)) = inside.split_once('\'') else { continue };
        let Some(m) = crate::views::set_of_sets::name_of(f).and_then(|n| complex_map(page, &n)).filter(|m| m.args[0] == "z") else { continue };
        if !matches!(rest, "" | "(z)") || s.tok(e + 1) != Some(&Tok::Caret) {
            continue;
        }
        let end = if s.tok(e + 2) == Some(&Tok::LParen) { s.close(e + 2).unwrap_or(e + 2) } else { e + 2 };
        if !matches!(tight(&s.chars(s.start(e + 2), s.end(end))).as_str(), "2" | "(2)") || !vanish::vanishes(&slope(page, &m, true)?) {
            continue;
        }
        let Ok(t) = super::jacobian::determinant(page, &m.name) else { return Ok(None) };
        out.push_str(&s.chars(from, s.start(k)));
        out.push_str(&format!("({})", text(&neat(&real_form(&t)))));
        from = s.end(end);
    }
    out.push_str(&s.chars(from, s.len()));
    Ok((from > 0).then_some(out))
}

/// $\max_{0\le\theta\le2\pi}\lvert Ae^{i\theta}+Be^{-i\theta}\rvert$ → $\lvert A\rvert+\lvert B\rvert$
fn turned(page: &Page, line: &str) -> Option<String> {
    let s = Scan::new(line)?;
    (0..s.len_tokens()).find_map(|k| {
        let big = match s.tok(k)? {
            Tok::Op(o) if o == "max" || o == "sup" => true,
            Tok::Op(o) if o == "min" || o == "inf" => false,
            _ => return None,
        };
        let e = s.close(k + 1)?;
        let head = s.arguments(k + 1, e);
        let [v, a, b] = &head[..] else { return None };
        let v = crate::views::set_of_sets::name_of(v)?;
        let none: [(&str, Term, Props); 0] = [];
        let long = add(vec![page.term(b, &none).ok()?, neg(page.term(a, &none).ok()?), neg(mul(vec![Term::int(2), page.term("pi", &none).ok()?]))]);
        if !vanish::vanishes(&neat(&long)) || !matches!(s.tok(e + 1), Some(Tok::Func(Func::Abs))) || s.tok(e + 2) != Some(&Tok::LParen) {
            return None;
        }
        let c = s.close(e + 2)?;
        let body = s.chars(s.end(e + 2), s.start(c));
        let t = |text: &str| page.term(text, &[(&v, sym(&v), Props::REAL)]).ok();
        let put = |at: &str| -> Option<Term> { Some(neat(&diff::subst_checked(&t(&body)?, &v, &page.term(at, &none).ok()?).ok()?)) };
        // t(0) = A + B、t(π/2) = i(A − B)
        let (p, q) = (put("0")?, neat(&mul(vec![neg(i()), put("pi/2")?])));
        if !p.is_number() || !q.is_number() {
            return None;
        }
        let half = |t: Term| neat(&mul(vec![Term::rat(1, 2), t]));
        let (x, y) = (half(add(vec![p.clone(), q.clone()])), half(add(vec![p, neg(q)])));
        let word = crate::views::written(&v);
        let same = t(&format!("({body})-(({})*e^(i*{word})+({})*e^(-i*{word}))", text(&x), text(&y)))?;
        if !vanish::vanishes(&neat(&commands::expand(&same))) {
            return None;
        }
        let (x, y) = (format!("abs({})", text(&x)), format!("abs({})", text(&y)));
        let new = if big { format!("({x}+{y})") } else { format!("abs({x}-{y})") };
        Some(format!("{}{new}{}", s.until(k), s.from(c + 1)))
    })
}

fn one(page: &Page, line: &str) -> Result<Option<(String, Told)>, String> {
    if let Some(found) = point_ratio(page, line)? {
        return Ok(Some(found));
    }
    let mut told = Told { names: names(line), notes: Vec::new() };
    let mut now = line.to_string();
    if now.contains("@exists") && now.contains('⦃') {
        now = each_set(&now, &built).unwrap_or(now);
    }
    if now.contains("^(-1)") && now.contains('∩') {
        now = cut_fibre(page, &now).unwrap_or(now);
    }
    if now.contains('⦃') && now.contains('=') && now.contains('∈') {
        now = each_set(&now, &|t| solved(page, t)).unwrap_or(now);
    }
    // f_z・f_z̄ だけの行は、今までの道（値・真偽の文が付く）
    let packed = tight(&now);
    let mixed = ["⦃", "@max", "@min", "@sup", "@inf", "@intset", "@det", "@lim"].iter().any(|m| packed.contains(m)) || packed.starts_with("@forall(") && packed.contains('=');
    if mixed && ["_(conj(z))", "_(z)", "{bar_z}", "@diff(z)"].iter().any(|m| packed.contains(m)) && !line.contains("{form}") {
        if let Some(t) = put_parts(page, &now)? {
            now = t;
            told.notes.push(PARTS.into());
        }
    }
    if let Some(t) = real_parts(page, &now)? {
        told.notes.push("z = x + iy と読み、∂_x = ∂_z + ∂_z̄、∂_y = i(∂_z − ∂_z̄) で計算しました".into());
        return match sides(&t) {
            Some((a, b)) if !t.contains('@') => Ok(Some((verdict(page, &neat(&read_term(page, a)?), &read_term(page, b)?, "")?, told))),
            _ => Ok(Some((t, told))),
        };
    }
    if now.contains("@intset((x,y)") && now.contains('\'') {
        now = squared_slope(page, &now)?.unwrap_or(now);
    }
    if ["@max", "@min", "@sup", "@inf"].iter().any(|m| now.contains(m)) && now.contains("abs") {
        now = turned(page, &now).unwrap_or(now);
    }
    Ok((now != line).then_some((now, told)))
}

pub(super) fn read(page: &Page, rows: &[String]) -> Result<Edit, String> {
    let mut edit = Edit::default();
    for (r, row) in rows.iter().enumerate() {
        let line = row.trim();
        let marks = ["_(", "@diff(", "@exists", "^(-1)", "'", "⦃", "@max", "@min", "@sup", "@inf"];
        if !marks.iter().any(|m| line.contains(m)) || crate::parser::definition_head(line).is_some() {
            continue;
        }
        let rest = Page { lines: page.lines.iter().filter(|l| l.as_str() != line).cloned().collect(), params: page.params };
        // 複素関数を使うか、複素数の集合の行だけ
        let uses = names(line);
        let near = uses.iter().any(|n| complex_map(&rest, n).is_some()) || line.contains('ℂ') || uses.iter().any(|n| rest.value(n).is_some_and(|v| v.contains('ℂ'))) || line.contains("e^(i");
        if !near {
            continue;
        }
        let Some((t, told)) = one(&rest, line)? else { continue };
        // E={w ∣ ∃…} は、一覧の側の同じ行も
        if line.split_once('=').is_some_and(|(l, _)| crate::views::set_of_sets::name_of(l).is_some()) {
            edit.lines.extend(page.lines.iter().position(|l| l == line).map(|k| (k, t.clone())));
        }
        edit.rows.push((r, t, told));
    }
    // 定義の行（E={w ∣ ∃z∈D, f(z)=w}）を、ほかの行から使うとき
    for (k, line) in page.lines.iter().enumerate() {
        if line.contains("@exists") && line.contains('⦃') && line.contains('ℂ') && !edit.lines.iter().any(|e| e.0 == k) && line.split_once('=').is_some_and(|(l, _)| crate::views::set_of_sets::name_of(l).is_some()) {
            edit.lines.extend(each_set(line, &built).map(|t| (k, t)));
        }
    }
    Ok(edit)
}
