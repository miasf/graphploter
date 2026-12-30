//! 複素関数の写し方の、教科書の定義の式のままの行を、今までの道が読める書き方にそろえる（図は [`crate::views::complex_map`]）。
//!
//! | 書き方 | 直し方 |
//! |---|---|
//! | $\{w\mid\exists z\in D,\ f(z)=w\}$ | $\{f(z)\mid z\in D\}$ |
//! | $f^{-1}(\{p\})\cap D$ | $\{z\mid z\in D,\ f(z)=p\}$ |
//! | $f(D)$（f が $\bar z$・$\lvert z\rvert$ を含む） | $\{f(z)\mid z\in D\}$ |
//! | $z\in D$ と等式で決めた集合 | $D$ の条件を開く |
//! | $g(w)=\dots$ の $g_w,g_{\bar w}$ | 文字を z に替えて、上と同じ |
//! | $f_z(p)=c$ | 真偽（座標 z での偏微分と読まない） |
//! | 書き並べられない、有界な範囲の解の個数（帯の $e^z=2$） | 数値で探した数。等しいという主張には「近似では」と答える |
//! | 集合・$\forall$・$\max$・$\min$・$\lim$・$\iint_D$・$\det Df$ と同じ行の $f_z(p)$・$f_{\bar z}(p)$ | 計算した式 |
//! | $\frac12\left(\frac{\partial f}{\partial x}+i\frac{\partial f}{\partial y}\right)$ | $f_x=f_z+f_{\bar z}$・$f_y=i(f_z-f_{\bar z})$ を計算した式 |
//! | $\left\lvert\frac{f_{\bar z}(p)}{f_z(p)}\right\rvert$ の分母が 0 | ∞ と「決まらない」（0/0）を分ける |
//! | $\iint_D\lvert f'(z)\rvert^2$（$f$ は正則） | $x,y$ の式 |
//! | $\max_\theta\lvert Ae^{i\theta}+Be^{-i\theta}\rvert$（$2\pi$ の区間） | $\lvert A\rvert+\lvert B\rvert$（$\min$ は $\bigl\lvert\lvert A\rvert-\lvert B\rvert\bigr\rvert$） |

use super::plane_maps::{compared, engine, image_in, image_of, map_of, named_slope, read_term, real_form, slope, value_row, verdict, Map};
use super::*;
use crate::derivatives::wirtinger::{split, BAR, Z};
use crate::exact::term::{add, mul, neg};
use crate::exact::{commands, diff, vanish};
use crate::functions::Func;

thread_local! {
    /// 今読んでいる像の行の、直す前の写像・領域の文・使った名前
    static SEEN: std::cell::RefCell<Option<(String, String, Vec<String>)>> = const { std::cell::RefCell::new(None) };
}

/// 今読んでいる行が、直す前は像の行 $f(D)$ だったときの、写像の行の文・領域の文・使った名前
pub(crate) fn image_seen() -> Option<(String, String, Vec<String>)> {
    SEEN.with(|s| s.borrow().clone())
}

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
    let go = || -> Result<(usize, Term), String> {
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
    let mut t = outer(text);
    // カンマで並べた条件の括弧 (0≤Re z≤1, 0≤Im z≤1)
    while let Some(s) = Scan::new(t) {
        let whole = s.tok(0) == Some(&Tok::LParen) && s.close(0) == Some(s.len_tokens() - 1);
        if !whole || !s.arguments(0, s.len_tokens() - 1).iter().all(|a| a.contains(['<', '>', '=', '≤', '≥', '≠', '∈'])) {
            break;
        }
        t = t[1..t.len() - 1].trim();
    }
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
    let equation = |c: &String| compared(c).filter(|c| c.1 == "=").is_some_and(|(a, _, b)| names(a).iter().chain(&names(b)).any(|n| n == z));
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
        // 点を付けたものだけ。f_z̄/f_z のままの行は、今までの道が答える
        let called = named_slope(&s, 0).is_some_and(|n| n.2 + 1 < s.len_tokens());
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
    Ok(Some((said(kind, String::new()), Told { names: names(line), notes: vec![PARTS.into()] })))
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

/// $f(D)$ を $\{f(z)\mid z\in D\}$ に（$f$ が $\bar z$ を含み、閉じた形 $a\bar z+b$ でもないとき。括弧の外だけ）
fn image_by_points(page: &Page, line: &str) -> Result<Option<String>, String> {
    if line.contains(['∂', '⦃']) && !line.contains("∈ℂ") {
        return Ok(None);
    }
    let Some(s) = Scan::new(line) else { return Ok(None) };
    // 等式 f(D)=S は、今までの道。名前を付ける行 E=f(D) はここで（集合の条件の中の等号・大小は数えない）
    let from = match (0..s.len_tokens()).find(|&k| matches!(s.tok(k), Some(Tok::Rel(_))) && s.around(k).is_empty()) {
        Some(k) if tight(&s.chars(s.start(k), s.end(k))) == "=" && crate::views::set_of_sets::name_of(&s.until(k)).is_some() => s.end(k),
        Some(_) => return Ok(None),
        None => 0,
    };
    for k in 0..s.len_tokens() {
        let (Some(Tok::Var(f)), Some(Tok::LParen)) = (s.tok(k), s.tok(k + 1)) else { continue };
        if s.start(k) < from || !s.around(k).is_empty() {
            continue;
        }
        let Some(e) = s.close(k + 1) else { continue };
        let Some((m, set)) = complex_map(page, f).and_then(|_| image_of(page, &s.chars(s.start(k), s.end(e)))) else { continue };
        // 微分を計算できない式（|z| など）も、点ごとに写す
        let bar = slope(page, &m, true).map(|t| (vanish::vanishes(&t), t.is_number()));
        let one = slope(page, &m, false).map(|t| vanish::vanishes(&t));
        if matches!(bar, Ok((true, _))) || matches!((&bar, &one), (Ok((_, true)), Ok(true))) {
            continue;
        }
        let z = &m.args[0];
        // その場で書いた集合 {w ∣ …} は、条件をそのまま
        let own = set.strip_prefix('⦃').and_then(|t| t.strip_suffix('⦄')).and_then(|t| t.split_once('∣')).filter(|(_, c)| !c.contains('⦃'));
        let cond = match own {
            Some((w, c)) if crate::views::set_of_sets::name_of(w).is_some() => renamed(c, w.trim(), z),
            _ if set.contains('⦃') => format!("{z}∈({set})"),
            _ => format!("{z}∈{set}"),
        };
        return Ok(Some(format!("{}⦃{}({z})∣{cond}⦄{}", s.until(k), crate::views::written(&m.name), s.from(e + 1))));
    }
    Ok(None)
}

/// 有界な範囲の $\lvert\{z\mid\dots,\ g(z)=p\}\rvert$ で、解を書き並べられないものの個数の行
fn searched(page: &Page, line: &str) -> Result<Option<String>, String> {
    let both = compared(line);
    let left = both.map_or(line, |b| b.0);
    let Some(s) = Scan::new(left) else { return Ok(None) };
    let bars = matches!(s.tok(0), Some(Tok::Func(Func::Abs))) || matches!(s.tok(0), Some(Tok::Var(v)) if v == "count");
    if !bars || s.tok(1) != Some(&Tok::LParen) || s.close(1) != Some(s.len_tokens() - 1) {
        return Ok(None);
    }
    let set = s.chars(s.end(1), s.start(s.len_tokens() - 1));
    let set = set.trim();
    let Some((z, cond)) = set.strip_prefix('⦃').and_then(|t| t.strip_suffix('⦄')).and_then(|t| t.split_once('∣')) else { return Ok(None) };
    let z = z.trim();
    if !matches!(z, "z" | "w" | "zeta") || cond.contains('⦃') || !tight(cond).contains(&format!("{z}∈ℂ")) || cond.contains("@exists") || cond.contains("@forall") {
        return Ok(None);
    }
    let mut all = Vec::new();
    conditions(cond, &mut all);
    let at: Vec<usize> = (0..all.len()).filter(|&k| compared(&all[k]).is_some_and(|c| c.1 == "=")).collect();
    let ([at], true) = (&at[..], all.len() > 2) else { return Ok(None) };
    let equation = all.remove(*at);
    let Some((a, _, b)) = compared(&equation) else { return Ok(None) };
    if polynomial(page, a, z) && polynomial(page, b, z) {
        // 多項式の等式は、今までの道が解を全部書き並べる。空のときの等式だけ、個数 0 を入れて比べる
        let empty = both.is_some() && super::plane_maps::plain_number(page, left).is_ok_and(|n| n == 0.0);
        return Ok(both.filter(|_| empty).map(|(_, op, b)| format!("0{op}{b}")));
    }
    // 範囲の中の解を全部求められるもの（e^z = 1 のように周期で並ぶ解など）は、今までの道が数える
    let whole = page.with(set, |t| Ok(crate::parser::parse_set(t, &crate::expand::names()).is_ok_and(|s| crate::views::set_size::elements(&s, page.params).is_some())));
    if whole == Ok(true) {
        return Ok(None);
    }
    let map = format!("@conformal(({})-({}))", renamed(a, z, "z"), renamed(b, z, "z"));
    let region = format!("⦃{z}∣{}⦄", all.iter().map(|c| format!("({c})")).collect::<Vec<_>>().join("∧"));
    // 有界でない・決められないときは、今までの答え
    let Ok(n) = page.with("0", |_| crate::views::map_checks::measures::zeros(&map, &region, page.params)) else { return Ok(None) };
    let found = format!("数値で探すと、異なる解は {n} 個です");
    let Some((_, op, right)) = both else { return Ok(Some(said(format!("≈ {n}（{found}。見落としが無いことの証明ではありません）"), String::new()))) };
    let v = super::plane_maps::plain_number(page, right)?;
    let n = n as f64;
    // 見つけた解は確かにあるので、少なすぎる主張だけは偽と言える
    let kind = match op {
        "=" | "<=" | "<" if n > v + 0.5 => format!("成り立たない（偽）。{found}"),
        "=" if n == v => format!("近似では一致します。{found}（見落としが無いことの証明ではありません）"),
        ">=" if n >= v => format!("成り立つ（真）。{found}"),
        ">" if n > v => format!("成り立つ（真）。{found}"),
        _ => format!("真偽を決められません。{found}（見落としが無いことは確かめられません）"),
    };
    Ok(Some(said(kind, String::new())))
}

/// 文字 z の多項式か（$\bar z$・関数が無く、何回か微分すると 0）
fn polynomial(page: &Page, side: &str, z: &str) -> bool {
    let Ok(mut t) = page.term(side, &[(z, sym(Z), Props::NONE)]).and_then(|t| split(&t, false)) else { return false };
    if !diff::diff(&t, BAR).is_ok_and(|d| vanish::vanishes(&d)) {
        return false;
    }
    for _ in 0..40 {
        if vanish::vanishes(&t) {
            return true;
        }
        match diff::diff(&t, Z) {
            Ok(d) => t = neat(&d),
            Err(_) => return false,
        }
    }
    false
}

fn renamed(text: &str, from: &str, to: &str) -> String {
    let Some(s) = Scan::new(text) else { return text.into() };
    let (mut out, mut at) = (String::new(), 0);
    for k in 0..s.len_tokens() {
        if s.tok(k) == Some(&Tok::Var(from.into())) {
            out.push_str(&s.chars(at, s.start(k)));
            out.push_str(to);
            at = s.end(k);
        }
    }
    out.push_str(&s.chars(at, s.len()));
    out
}

/// 成分を入れた後の $\iint_D(\dots)$ の中身を、x, y の式に（根号や絶対値が残るときは、そのまま）
fn expanded_bodies(page: &Page, line: &str) -> Option<String> {
    let s = Scan::new(line)?;
    let (mut out, mut from) = (String::new(), 0);
    for k in 0..s.len_tokens() {
        if !matches!(s.tok(k), Some(Tok::Op(o)) if o == "intset") {
            continue;
        }
        let e = s.close(k + 1)?;
        let b = s.close(e + 1)?;
        // 面積分だけ。dz の線積分 ∮ 1/(z−w) dz の中身は、z の式のまま
        let head = tight(&s.chars(s.end(k + 1), s.start(e)));
        if !head.starts_with("(x,y),(x,y)∈") || head.contains('∂') || !(head.ends_with(";{d_A}") || head.ends_with(";{d_x},{d_y}")) {
            continue;
        }
        let Ok(t) = read_term(page, &s.chars(s.start(e + 1), s.end(b))) else { continue };
        let t = text(&neat(&real_form(&t)));
        if ["abs", "sqrt", "conj", "Re", "Im", "^(1/2)", "@"].iter().any(|w| t.contains(w)) || names(&t).iter().any(|n| n == "z") {
            continue;
        }
        out.push_str(&s.chars(from, s.start(e + 1)));
        out.push_str(&format!("({t})"));
        from = s.end(b);
    }
    out.push_str(&s.chars(from, s.len()));
    (from > 0).then_some(out)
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

/// 行の中の $\det Df(z)$（$\forall z$・集合の条件の中）を、z の式に
fn determinants(page: &Page, line: &str) -> Result<Option<String>, String> {
    let Some(s) = Scan::new(line) else { return Ok(None) };
    let (mut out, mut from) = (String::new(), 0);
    for k in 0..s.len_tokens() {
        let (Some(Tok::Op(o)), Some(Tok::Var(d)), Some(Tok::Var(f)), Some(Tok::LParen)) = (s.tok(k), s.tok(k + 1), s.tok(k + 2), s.tok(k + 3)) else { continue };
        let Some(e) = s.close(k + 3) else { continue };
        if o != "det" || d != "D" || page.taken("D") && page.function("D").is_some() || tight(&s.chars(s.end(k + 3), s.start(e))) != "z" || complex_map(page, f).is_none() {
            continue;
        }
        out.push_str(&s.chars(from, s.start(k)));
        out.push_str(&format!("({})", engine(&neat(&super::jacobian::determinant(page, f)?))));
        from = s.end(e);
    }
    out.push_str(&s.chars(from, s.len()));
    Ok((from > 0).then_some(out))
}

/// $f_z$ だけ（$f_{\bar z}$ が無い）の行: 値か、等式の真偽。z は座標でなく、f の変数
fn first_part(page: &Page, line: &str) -> Result<Option<String>, String> {
    let packed = tight(line);
    if !packed.contains("_(z)") || packed.contains("_(conj(") || packed.contains("bar_z") || packed.contains(['@', '⦃', '∈', '⇒', '⇔', '∧', '∨']) || line.contains("{form}") || page.taken("z") {
        return Ok(None);
    }
    // 添字の書き方のある行だけ
    let Some(s) = Scan::new(line) else { return Ok(None) };
    if !(0..s.len_tokens()).any(|k| named_slope(&s, k).is_some_and(|n| n.3 && complex_map(page, &n.0).is_some())) {
        return Ok(None);
    }
    let Some(t) = put_parts(page, line)? else { return Ok(None) };
    let term = |t: &str| -> Result<Term, String> { Ok(neat(&read_term(page, t)?)) };
    match compared(&t) {
        Some((a, "=", b)) => Ok(Some(verdict(page, &term(a)?, &term(b)?, "")?)),
        // 大小は、値を入れた式を今までの道が比べる
        Some(_) => Ok(Some(t)),
        None if !t.contains(['=', '<', '>', '≠', '≤', '≥']) => Ok(Some(value_row(&term(&t)?))),
        None => Ok(None),
    }
}

/// 変数が w・ζ の関数の微分の 2 つの成分（$g_{\bar w}(1)$・$\partial g/\partial\bar w$）: 文字を z に替えた行と、替えた定義（一覧の番号と文）
fn with_z(page: &Page, line: &str) -> Option<(String, Vec<(usize, String)>)> {
    let packed = tight(line);
    let v = ["w", "zeta"].into_iter().find(|v| [format!("_({v})"), format!("_(conj({v}))"), format!("{{bar_{v}}}"), format!("@diff({v})")].iter().any(|m| packed.contains(m)))?;
    let used = names(line);
    if page.taken("z") || page.taken(v) || used.iter().any(|n| n == "z") {
        return None;
    }
    let mut lines = Vec::new();
    for n in &used {
        let Some(m) = complex_map(page, n).filter(|m| m.args[0] == v) else { continue };
        let k = page.lines.iter().position(|l| l.split_once('=').is_some_and(|(h, _)| crate::parser::definition_head(&format!("{h}=0")).is_some_and(|(f, _)| f == m.name)))?;
        // 右辺に z があれば、替えられない
        if names(&page.lines[k]).iter().any(|n| n == "z") {
            return None;
        }
        lines.push((k, renamed(&page.lines[k], v, "z")));
    }
    if lines.is_empty() {
        return None;
    }
    Some((renamed(line, v, "z").replace(&format!("{{bar_{v}}}"), "{bar_z}"), lines))
}

fn one(page: &Page, line: &str) -> Result<Option<(String, Told)>, String> {
    if let Some(found) = point_ratio(page, line)? {
        return Ok(Some(found));
    }
    let mut told = Told { names: names(line), notes: Vec::new() };
    if let Some(t) = first_part(page, line)? {
        told.notes.push(PARTS.into());
        return Ok(Some((t, told)));
    }
    let mut now = line.to_string();
    if now.contains("@det") && (now.contains('⦃') || now.contains("@forall")) {
        now = determinants(page, &now)?.unwrap_or(now);
    }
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
            now = if t.contains("@intset((x,y)") { expanded_bodies(page, &t).unwrap_or(t) } else { t };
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
    // ∬|2z|² dA = … の中身も、x, y の式で比べる
    if now.contains("@intset((x,y)") && now.contains('=') && now.contains("abs") && !now.contains('\'') && now == line {
        now = expanded_bodies(page, &now).unwrap_or(now);
    }
    if now.contains("@intset((x,y)") && now.contains('\'') {
        now = squared_slope(page, &now)?.unwrap_or(now);
    }
    if ["@max", "@min", "@sup", "@inf"].iter().any(|m| now.contains(m)) && now.contains("abs") {
        now = turned(page, &now).unwrap_or(now);
    }
    now = image_by_points(page, &now)?.unwrap_or(now);
    if now.contains('⦃') && now.contains('ℂ') && (now.trim_start().starts_with("abs") || now.trim_start().starts_with("{count}")) {
        now = searched(page, &now)?.unwrap_or(now);
    }
    Ok((now != line).then_some((now, told)))
}

pub(super) fn read(page: &Page, rows: &[String]) -> Result<Edit, String> {
    let mut edit = Edit::default();
    SEEN.with(|s| *s.borrow_mut() = None);
    // f(D)・E=f(D) の定義の行を、ほかの行から使うとき
    let image = |line: &str| line.contains('(') && !line.contains(['∧', '∨', '⇒', '⇔']);
    for (r, row) in rows.iter().enumerate() {
        let line = row.trim();
        if image(line) {
            if let Some((map, set)) = image_in(page, line) {
                let used = names(&map).into_iter().chain(names(&set)).filter(|n| page.value(n).is_some() || page.function(n).is_some()).collect();
                SEEN.with(|s| *s.borrow_mut() = Some((map, set, used)));
            }
        }
        let marks = ["_(", "@det", "@intset", "@diff(", "@exists", "^(-1)", "'", "⦃", "@max", "@min", "@sup", "@inf"];
        let calls = || Scan::new(line).is_some_and(|s| (0..s.len_tokens()).any(|k| matches!((s.tok(k), s.tok(k + 1), s.tok(k + 2)), (Some(Tok::Var(f)), Some(Tok::LParen), Some(Tok::Var(d))) if complex_map(page, f).is_some() && page.value(d).is_some_and(|v| v.contains(['⦃', '×', '∪', '∩', '∖'])))));
        if !marks.iter().any(|m| line.contains(m)) && !calls() || crate::parser::definition_head(line).is_some() {
            continue;
        }
        let rest = Page { lines: page.lines.iter().filter(|l| l.as_str() != line).cloned().collect(), params: page.params };
        // 複素関数を使うか、複素数の集合の行だけ
        let uses = names(line);
        let near = uses.iter().any(|n| complex_map(&rest, n).is_some()) || line.contains('ℂ') || uses.iter().any(|n| rest.value(n).is_some_and(|v| v.contains('ℂ'))) || line.contains("e^(i");
        if !near {
            continue;
        }
        let (mut rest, mut line, mut turned) = (rest, line.to_string(), false);
        if let Some((l, defs)) = with_z(&rest, &line) {
            for (k, t) in defs {
                edit.lines.extend(page.lines.iter().position(|p| *p == rest.lines[k]).map(|at| (at, t.clone())));
                rest.lines[k] = t;
            }
            (line, turned) = (l, true);
        }
        let line = line.as_str();
        let (t, mut told) = match one(&rest, line)? {
            Some(f) => f,
            None if turned => (line.to_string(), Told { names: names(line), notes: Vec::new() }),
            None => continue,
        };
        if turned {
            told.notes.push("変数の文字を z に替えて計算しました".into());
        }
        // E={w ∣ ∃…} は、一覧の側の同じ行も
        if line.split_once('=').is_some_and(|(l, _)| crate::views::set_of_sets::name_of(l).is_some()) {
            edit.lines.extend(page.lines.iter().position(|l| l == line).map(|k| (k, t.clone())));
        }
        edit.rows.push((r, t, told));
    }
    // 定義の行（E={w ∣ ∃z∈D, f(z)=w}）を、ほかの行から使うとき
    for (k, line) in page.lines.iter().enumerate() {
        if edit.lines.iter().any(|e| e.0 == k) {
            continue;
        }
        if crate::parser::definition_head(line).is_some() {
            // 個数の関数 N(w)=|{z ∣ z∈D, f(z)=w}| を、ほかの行から使うとき
            if line.contains('⦃') && (line.contains("abs") || line.contains("{count}")) && !rows.iter().any(|r| r.trim() == line) {
                edit.lines.extend(each_set(line, &|t| solved(page, t)).map(|t| (k, t)));
            }
            continue;
        }
        let named = line.split_once('=').is_some_and(|(l, _)| crate::views::set_of_sets::name_of(l).is_some());
        if named && !line.contains('⦃') && names(line).iter().any(|n| complex_map(page, n).is_some()) {
            let rest = Page { lines: page.lines.iter().filter(|l| *l != line).cloned().collect(), params: page.params };
            edit.lines.extend(image_by_points(&rest, line)?.map(|t| (k, t)));
        }
        if line.contains("@exists") && line.contains('⦃') && line.contains('ℂ') && !edit.lines.iter().any(|e| e.0 == k) && line.split_once('=').is_some_and(|(l, _)| crate::views::set_of_sets::name_of(l).is_some()) {
            edit.lines.extend(each_set(line, &built).map(|t| (k, t)));
        }
    }
    Ok(edit)
}
