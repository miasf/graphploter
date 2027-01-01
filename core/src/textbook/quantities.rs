//! 集合と関数の量の短い名前（文書 36 の RG4）を、今までの形の文に直す。どれも教科書の定義の行と同じ計算になる:
//!
//! | 書き方 | 直した文 |
//! |---|---|
//! | $\operatorname{diam}A$ | `@setdiam(⟬A⟭)`（`views/setmath/extent.rs`。$\sup\{\lVert p-q\rVert\mid p,q\in A\}$ の行も） |
//! | $\operatorname{dist}(A,B)$・$d(A,B)$ | `@setdist(⟬A⟭,⟬B⟭)`（$\inf\{\lVert a-b\rVert\mid a\in A,\,b\in B\}$ の行も） |
//! | $\operatorname{osc}_{[a,b]}f$・$\operatorname{osc}_{x\in A}f(x)$・$\operatorname{osc}(f,A)$ | 関数の名前なら $\omega_f(A)$、式なら $\sup_A f-\inf_A f$ |
//! | $\langle f,g\rangle_{L^2(A)}$ | $\int_Af(x)\overline{g(x)}\,dx$ |
//! | $\langle f,g\rangle=\int_a^bf(x)g(x)\,dx$ の行と $\langle x,x^2\rangle$ | 右辺の f・g に入れた式 |
//! | $\lVert\sin\rVert_\infty$ | $\lVert\sin x\rVert_\infty$ |
//!
//! 同じ名前を利用者が決めていれば、そちらを使う（直さない）

use super::{Read, Sheet};
use crate::generic::Scan;
use crate::parser::Tok;
use crate::views::set_of_sets::{bare, braced, matching, name_of, split};
use crate::views::setmath::hidden;

/// 直した内積の定義の名前
const INNER: &str = "inner";

/// 一覧の行 `名前(引数)=右辺` か `名前=右辺` の、名前・引数の数（引数が無ければ 0）・右辺
fn definitions<'a>(sheet: &'a Sheet<'_>) -> impl Iterator<Item = (String, usize, &'a str)> {
    sheet.lines.iter().filter_map(|l| {
        let (head, right) = l.split_once('=')?;
        let head = head.trim();
        match head.split_once('(') {
            Some((h, args)) if !h.ends_with('_') => Some((name_of(h)?, split(args.strip_suffix(')')?, |c| c == ',').len(), right.trim())),
            Some(_) => None,
            None => Some((name_of(head)?, 0, right.trim())),
        }
    })
}

/// 利用者が決めた名前か。`{diam}(A)=4`（A はほかの行の集合）は、diam の定義でなく値の主張
fn taken(name: &str, sheet: &Sheet) -> bool {
    let claims = |l: &str| {
        let own = l.split_once('=').and_then(|(h, _)| h.trim().split_once('('));
        own.is_some_and(|(h, args)| name_of(h).is_some_and(|n| n == name) && args.strip_suffix(')').is_some_and(|a| !super::counts::defines(a, sheet)))
    };
    sheet.params.contains_key(name) || definitions(sheet).any(|d| d.0 == name) && !sheet.lines.iter().filter(|l| definitions_of(l).is_some_and(|n| n == name)).all(|l| claims(l))
}

/// 定義の形の行の、左辺の名前
fn definitions_of(line: &str) -> Option<String> {
    let head = line.split_once('=')?.0.trim();
    name_of(head.split_once('(').filter(|(h, _)| !h.ends_with('_')).map_or(head, |(h, _)| h))
}

/// 1 変数の関数の名前か
fn is_function(name: &str, sheet: &Sheet) -> bool {
    !sheet.params.contains_key(name) && definitions(sheet).any(|d| d.0 == name && d.1 == 1)
}

/// 集合と分かる文か: 書いた形か、一覧で集合に決めた名前
fn is_set(text: &str, sheet: &Sheet) -> bool {
    let written = |t: &str| {
        let t = bare(t);
        let half = t.starts_with('(') && t.ends_with(']') || t.starts_with('[') && t.ends_with([']', ')']);
        braced(t).is_some() || t.starts_with(['⟪', 'ℝ', 'ℤ', 'ℕ', 'ℚ']) || (half || t.contains(['∪', '∩', '∖', '×'])) && crate::parser::parse_set(t, &[]).is_ok() && !t.contains("((")
    };
    match name_of(bare(text)) {
        Some(n) => {
            // 保存した行の波括弧の並び A=⦃1,2,3⦄ は、式の中ではベクトルなので、集合とみなさない。[a,b] だけの行も並び
            let own = |r: &str| match braced(r) {
                Some(inner) => inner.contains('∣'),
                None => r.starts_with("(⦃") || written(r) && (r.contains(['∪', '∩', '∖', '×']) || !(r.starts_with('[') && r.ends_with(']'))),
            };
            !sheet.params.contains_key(&n) && definitions(sheet).any(|d| d.0 == n && d.1 == 0 && own(d.2))
        }
        None => written(text),
    }
}

/// 文の頭の集合 1 つ（括弧でくくったもの・名前）と、その長さ（バイト）
fn leading_set(text: &str) -> Option<(String, usize)> {
    let t = text.trim_start();
    let skip = text.len() - t.len();
    if t.starts_with(['(', '[', '⦃']) {
        let end = matching(t)?;
        let end = end + t[end..].chars().next().map_or(1, char::len_utf8);
        let group = &t[..end];
        let inner = &group[group.chars().next().map_or(1, char::len_utf8)..end - t[..end].chars().last().map_or(1, char::len_utf8)];
        // diam((0,1))・diam([0,1]) は中身が集合、diam(0,1) は区間そのもの
        let own = group.starts_with('(') && split(inner, |c| c == ',').len() == 1;
        return Some((if own { inner.trim().into() } else { group.into() }, skip + end));
    }
    let len: usize = if t.starts_with('{') { t.find('}')? + 1 } else { t.chars().next().filter(|c| c.is_alphabetic()).map(char::len_utf8)? };
    let sub: usize = t[len..].chars().take_while(|c| c.is_ascii_digit() || *c == '_').count();
    name_of(&t[..len + sub]).map(|_| (t[..len + sub].into(), skip + len + sub))
}

pub(super) fn read(line: &str, sheet: &Sheet, notes: &mut Vec<String>) -> Read {
    let mut now = line.to_string();
    for step in [regions, farthest, bounds, distances, swings, products, norms] {
        if let Some(t) = step(&now, sheet, notes)? {
            now = t;
        }
    }
    Ok((now != line).then_some(now))
}

/// 測度の中の、条件だけを波括弧に並べた領域 `mu(⦃x^2+y^2<=1,x+y>1⦄)`: 使っている座標の組の集合 `⦃(x,y)∣…⦄` に。
/// 波括弧の外で同じ座標を使う行 `y=mu(⦃x^2<x⦄)`・関数の名前だけの条件 `⦃f>x⦄`（高さが x）は、座標が動く点ではないので直さない
fn regions(line: &str, sheet: &Sheet, _: &mut Vec<String>) -> Read {
    let (mut out, mut rest) = (String::new(), line);
    let mut hit = false;
    while let Some(k) = rest.find('⦃') {
        let Some(end) = matching(&rest[k..]).map(|e| k + e) else { return Ok(None) };
        let inner = &rest[k + '⦃'.len_utf8()..end];
        let items = split(inner, |c| c == ',');
        let related = |t: &&str| !crate::views::set_of_sets::outside(t, |c| "<>≤≥".contains(c)).is_empty();
        let used: Vec<&str> = ["x", "y", "z"].into_iter().filter(|v| crate::generic::uses(inner, v) && !sheet.params.contains_key(*v)).collect();
        let before = &line[..line.len() - rest.len() + k];
        let outer: String = format!("{before} {}", &rest[end + '⦄'.len_utf8()..]).chars().map(|c| if "()⦃⦄,∣".contains(c) { ' ' } else { c }).collect();
        let outside = |v: &str| outer.split(|c: char| !c.is_alphanumeric()).any(|w| w == v);
        // 引数の無い関数の名前
        let bare_name = |t: &str| {
            let call = |s: &Scan, k: usize| s.tok(k + 1) == Some(&Tok::LParen);
            Scan::new(t).is_some_and(|s| (0..s.len_tokens()).any(|k| matches!(s.tok(k), Some(Tok::Var(n)) if definitions(sheet).any(|d| d.0 == *n && d.1 > 0) && !call(&s, k))))
        };
        let measured = before.trim_end().strip_suffix('(').is_some_and(|h| h.trim_end().ends_with(|c: char| c.is_alphanumeric() || matches!(c, '}' | ')')));
        let plain = measured && !inner.contains(['∣', '∈', '⦃']) && items.iter().all(|i| related(&i) && !bare_name(i)) && !["x", "y", "z"].into_iter().any(outside);
        let point = match used.as_slice() {
            ["x"] => "x",
            ["x", "y"] | ["y"] => "(x,y)",
            [_, _, _] => "(x,y,z)",
            _ => "",
        };
        out.push_str(&rest[..k + '⦃'.len_utf8()]);
        if plain && !point.is_empty() {
            hit = true;
            out.push_str(&format!("{point}∣{inner}⦄"));
            rest = &rest[end + '⦄'.len_utf8()..];
        } else {
            rest = &rest[k + '⦃'.len_utf8()..];
        }
    }
    out.push_str(rest);
    Ok(hit.then_some(out))
}

/// $\operatorname{diam}A$
fn farthest(line: &str, sheet: &Sheet, _: &mut Vec<String>) -> Read {
    const WORD: &str = "{diam}";
    if !line.contains(WORD) || taken("diam", sheet) {
        return Ok(None);
    }
    let mut out = String::new();
    let mut rest = line;
    while let Some(k) = rest.find(WORD) {
        out.push_str(&rest[..k]);
        rest = &rest[k + WORD.len()..];
        let Some((set, len)) = leading_set(rest) else { return Err("diam の後ろに、集合を書いてください（diam(A)・diam [0, 1]）".into()) };
        out.push_str(&format!("@setdiam({})", hidden(&set)));
        rest = &rest[len..];
    }
    out.push_str(rest);
    Ok(Some(out))
}

/// 定義の行 $\sup\{\lVert p-q\rVert\mid p,q\in A\}$・$\inf\{\lVert a-b\rVert\mid a\in A,\ b\in B\}$: 2 つの文字が別々の集合を
/// 1 つずつ動き、要素が差の長さだけのとき
fn bounds(line: &str, sheet: &Sheet, _: &mut Vec<String>) -> Read {
    let mut from = 0;
    while let Some(k) = line[from..].find("@supof(").or_else(|| line[from..].find("@infof(")).map(|k| k + from) {
        let up = line[k..].starts_with("@supof(");
        let open = k + "@supof".len();
        let Some(end) = matching(&line[open..]).map(|e| e + open) else { return Ok(None) };
        if let Some((a, b)) = moving_pair(&line[open + 1..end]) {
            // 直径は、同じ集合の中の上限だけ
            let set = |t: &str| is_set(t, sheet) || name_of(bare(t)).is_some_and(|n| n.starts_with(|c: char| c.is_uppercase()) && !sheet.params.contains_key(&n));
            let new = match up {
                true if bare(&a) == bare(&b) && set(&a) => Some(format!("@setdiam({})", hidden(&a))),
                false if set(&a) && set(&b) => Some(format!("@setdist({},{})", hidden(&a), hidden(&b))),
                _ => None,
            };
            if let Some(new) = new {
                return Ok(Some(format!("{}{new}{}", &line[..k], &line[end + 1..])));
            }
        }
        from = end;
    }
    Ok(None)
}

/// `⦃@norm(p-q)∣p,q∈A⦄`・`⦃abs(a-b)∣a∈A,b∈B⦄` の、2 つの集合の文（差の左の文字の集合・右の文字の集合）
fn moving_pair(text: &str) -> Option<(String, String)> {
    let parts = split(braced(bare(text))?, |c| c == '∣');
    let [size, cond] = parts.as_slice() else { return None };
    let size = bare(size);
    let inner = ["@norm", "abs", "@dist", "d"].iter().find_map(|h| {
        let t = size.strip_prefix(h)?.trim_start();
        (t.starts_with('(') && matching(t) == Some(t.len() - 1)).then(|| (*h, &t[1..t.len() - 1]))
    })?;
    let sides = match inner.0 {
        "@dist" | "d" => split(inner.1, |c| c == ','),
        _ => split(inner.1, |c| matches!(c, '-' | '−')),
    };
    let [p, q] = sides.as_slice() else { return None };
    let (p, q) = (name_of(bare(p))?, name_of(bare(q))?);
    if p == q {
        return None;
    }
    // 文字ごとの集合。`p,q∈A` は、∈ の無い文字を次の集合に
    let mut waiting: Vec<String> = Vec::new();
    let mut found: Vec<(String, String)> = Vec::new();
    for part in split(cond, |c| c == ',' || c == '∧').into_iter().map(bare) {
        match part.split_once('∈') {
            None => waiting.push(name_of(part)?),
            Some((v, set)) => {
                for w in waiting.drain(..).chain([name_of(v)?]) {
                    found.push((w, set.trim().to_string()));
                }
            }
        }
    }
    let set = |v: &str| found.iter().find(|f| f.0 == v).map(|f| f.1.clone());
    (waiting.is_empty() && found.len() == 2).then(|| Some((set(&p)?, set(&q)?)))?
}

/// 集合どうし・点と集合の $\operatorname{dist}$・$d$
fn distances(line: &str, sheet: &Sheet, _: &mut Vec<String>) -> Read {
    if !line.contains("@dist") && !line.contains("d(") {
        return Ok(None);
    }
    let Some(s) = Scan::new(line) else { return Ok(None) };
    let own = !taken("d", sheet) && !line.contains("@dist");
    let (mut out, mut from) = (String::new(), 0);
    for k in 0..s.len_tokens() {
        let head = match s.tok(k) {
            Some(Tok::Op(n)) => n == "dist",
            Some(Tok::Var(n)) => n == "d" && own,
            _ => false,
        };
        if !head || s.start(k) < from || s.tok(k + 1) != Some(&Tok::LParen) {
            continue;
        }
        let Some(end) = s.close(k + 1) else { return Ok(None) };
        let args = s.arguments(k + 1, end);
        let [a, b] = args.as_slice() else { continue };
        let point = |t: &str| t.trim().starts_with(|c: char| c == '(' || c == '-' || c.is_ascii_digit()) && !is_set(t, sheet);
        if !is_set(b, sheet) || !(is_set(a, sheet) || point(a)) {
            continue;
        }
        let first = if is_set(a, sheet) { hidden(a.trim()) } else { a.trim().to_string() };
        out.push_str(&s.chars(from, s.start(k)));
        out.push_str(&format!("@setdist({first},{})", hidden(b.trim())));
        from = s.end(end);
    }
    if from == 0 {
        return Ok(None);
    }
    out.push_str(&s.chars(from, s.len()));
    Ok(Some(out))
}

/// 振れ幅 $\operatorname{osc}$
fn swings(line: &str, sheet: &Sheet, _: &mut Vec<String>) -> Read {
    if !line.contains("{osc}") || taken("osc", sheet) {
        return Ok(None);
    }
    const FORM: &str = "振れ幅は osc_{[0, 2]} f・osc_{x ∈ A} f(x)・osc(f, A) の形で書いてください";
    let Some(s) = Scan::new(line) else { return Ok(None) };
    let (mut out, mut from) = (String::new(), 0);
    for k in 0..s.len_tokens() {
        if !matches!(s.tok(k), Some(Tok::Var(n)) if n == "osc") || s.start(k) < from {
            continue;
        }
        let (var, set, body, end);
        if s.tok(k + 1) == Some(&Tok::Sub) && s.tok(k + 2) == Some(&Tok::LParen) {
            let close = s.close(k + 2).ok_or(FORM)?;
            let place = s.chars(s.end(k + 2), s.start(close));
            (var, set) = match place.split_once('∈') {
                Some((v, t)) => (name_of(v).ok_or(FORM)?, t.trim().to_string()),
                None => ("x".into(), place.trim().to_string()),
            };
            // 掛かる所は、次の ± か関係の記号の前まで（sup と同じ）
            let first = close + 1;
            let mut j = first;
            while let Some(t) = s.tok(j) {
                if j > first && matches!(t, Tok::Plus | Tok::Minus) || matches!(t, Tok::Rel(_) | Tok::Comma | Tok::RParen | Tok::RBracket | Tok::Sym('⦄' | '∣' | '∧' | '∨')) {
                    break;
                }
                j = s.close(j).filter(|_| matches!(t, Tok::LParen | Tok::LBracket)).unwrap_or(j) + 1;
            }
            if j == first {
                return Err(FORM.into());
            }
            let last = j - 1;
            body = s.chars(s.start(first), s.end(last));
            end = last;
        } else if s.tok(k + 1) == Some(&Tok::LParen) {
            let close = s.close(k + 1).ok_or(FORM)?;
            let inside = s.chars(s.end(k + 1), s.start(close));
            let parts = split(&inside, |c| c == ',' || c == ';');
            let f = parts.first().filter(|_| parts.len() > 1).ok_or(FORM)?.trim().to_string();
            // 区間は、括弧ごと 1 つ
            (var, set, end) = ("x".into(), inside.trim_start()[f.len()..].trim_start().trim_start_matches([',', ';']).trim().to_string(), close);
            body = f;
        } else {
            return Err(FORM.into());
        }
        out.push_str(&s.chars(from, s.start(k)));
        let inner = bare(&body);
        let head = inner.split('(').next().and_then(name_of).filter(|n| is_function(n, sheet));
        let whole = head.as_ref().is_some_and(|_| match inner.find('(') {
            None => true,
            Some(p) => matching(&inner[p..]) == Some(inner.len() - p - 1) && name_of(&inner[p + 1..inner.len() - 1]).as_deref() == Some(&var),
        });
        match head.filter(|_| whole) {
            Some(f) => out.push_str(&format!(" {{omega}}_({})({set})", crate::views::written(&f))),
            None => {
                let at = applied(&body, &var, sheet).ok_or(FORM)?;
                out.push_str(&format!("(@sup({var}∈{set}) ({at})-@inf({var}∈{set}) ({at}))"));
            }
        }
        from = s.end(end);
    }
    if from == 0 {
        return Ok(None);
    }
    out.push_str(&s.chars(from, s.len()));
    Ok(Some(out))
}

// ---------------------------------------------------------------------------
// 関数の内積
// ---------------------------------------------------------------------------

/// 関数を表す文（名前 `f`・`sin`・式 $x^2$・定数 1）の、点 `at` での値の文。関数と読めなければ None
fn applied(f: &str, at: &str, sheet: &Sheet) -> Option<String> {
    let f = bare(f);
    let s = Scan::new(f)?;
    if s.len_tokens() == 1 {
        match s.tok(0)? {
            Tok::Func(_) => return Some(format!("{f}({at})")),
            Tok::Var(n) if is_function(n, sheet) => return Some(format!("{f}({at})")),
            _ => {}
        }
    }
    let mut letters: Vec<String> = Vec::new();
    for k in 0..s.len_tokens() {
        let Some(Tok::Var(n)) = s.tok(k) else { continue };
        if sheet.params.contains_key(n) || letters.contains(n) {
            continue;
        }
        if let Some(d) = definitions(sheet).find(|d| d.0 == *n) {
            // 決めた名前は、関数の呼び出しか、数
            let vector = d.1 == 0 && (d.2.starts_with('⟦') || d.2.starts_with('(') && super::classes::tuple(d.2).is_some() || is_set(n, sheet));
            if vector || d.1 > 0 && s.tok(k + 1) != Some(&Tok::LParen) {
                return None;
            }
            continue;
        }
        letters.push(n.clone());
    }
    let letter = match letters.as_slice() {
        [] => return (super::classes::tuple(f).is_none() && !f.starts_with(['⟦', '['])).then(|| format!("({f})")),
        [one] => one.clone(),
        _ => letters.iter().find(|l| *l == "x").or_else(|| letters.iter().find(|l| *l == "t"))?.clone(),
    };
    // 大文字・決めていない名前だけの ⟨u, v⟩ は、関数と決められない
    if super::classes::tuple(f).is_some() || !matches!(letter.as_str(), "x" | "t" | "s" | "y" | "z" | "u" | "theta" | "phi") || letter == "u" && f == "u" {
        return None;
    }
    let (mut out, mut from) = (String::new(), 0);
    for k in s.uses(&letter) {
        // sin 2x の x に (x) を入れると sin 2·(x) と読まれるので、括弧の無い引数は全体を囲む
        let head = (0..k).rev().take_while(|j| matches!(s.tok(*j), Some(Tok::Num(_) | Tok::Var(_) | Tok::Const(_) | Tok::Func(_)))).find(|j| matches!(s.tok(*j), Some(Tok::Func(_))));
        match head.filter(|h| s.end(*h) >= from && h + 1 < k) {
            Some(h) => {
                let end = (k + 1..s.len_tokens()).take_while(|j| matches!(s.tok(*j), Some(Tok::Num(_) | Tok::Var(_) | Tok::Const(_)))).last().unwrap_or(k);
                // sin 2x^2・sin x(1+x) は、どこまでが引数か決めない
                if s.tok(end) != s.tok(k) || matches!(s.tok(end + 1), Some(Tok::Caret | Tok::LParen)) {
                    return None;
                }
                out.push_str(&s.chars(from, s.end(h)));
                out.push_str(&format!("({}({at}))", s.chars(s.end(h), s.start(k)).trim()));
            }
            None => {
                out.push_str(&s.chars(from, s.start(k)));
                out.push_str(&format!("({at})"));
            }
        }
        from = s.end(k);
    }
    out.push_str(&s.chars(from, s.len()));
    Some(format!("({out})"))
}

#[cfg(test)]
mod substitution {
    use super::*;

    /// sin 2x の x に値を入れても、引数は 2x のまま
    #[test]
    fn open_arguments_stay_whole() {
        let params = crate::eval::Params::default();
        let sheet = Sheet::new(&params, &[], &[]);
        let at = |f: &str, at: &str| applied(f, at, &sheet).map(|t| t.replace(' ', ""));
        assert_eq!(at("sin 2x", "x").as_deref(), Some("(sin(2(x)))"));
        assert_eq!(at("sin x", "x-t").as_deref(), Some("(sin(x-t))"));
        assert_eq!(at("x^(2)", "3").as_deref(), Some("((3)^(2))"));
    }
}

/// 内積の定義の行 `@dot(f,g)=右辺`: 2 つの文字と右辺
fn rule(line: &str) -> Option<([String; 2], &str)> {
    let rest = line.trim_start().strip_prefix("@dot")?.trim_start();
    let end = matching(rest).filter(|_| rest.starts_with('('))?;
    let right = rest[end + 1..].trim_start().strip_prefix('=')?.trim();
    let args: Vec<String> = split(&rest[1..end], |c| c == ',').into_iter().map(name_of).collect::<Option<_>>()?;
    let [a, b] = <[String; 2]>::try_from(args).ok()?;
    let used = |n: &str| Scan::new(right).is_some_and(|s| s.uses(n).any(|k| s.tok(k + 1) == Some(&Tok::LParen)));
    (a != b && used(&a) && used(&b)).then_some(([a, b], right))
}

/// 右辺の `f(式)` に、渡した関数の値を入れた文
fn put(right: &str, names: &[String; 2], given: [&str; 2], sheet: &Sheet) -> Option<String> {
    let s = Scan::new(right)?;
    let (mut out, mut from) = (String::new(), 0);
    let mut k = 0;
    while k < s.len_tokens() {
        let which = match s.tok(k) {
            Some(Tok::Var(n)) if s.tok(k + 1) == Some(&Tok::LParen) => names.iter().position(|m| m == n),
            _ => None,
        };
        let Some(i) = which else {
            k += 1;
            continue;
        };
        let end = s.close(k + 1)?;
        out.push_str(&s.chars(from, s.start(k)));
        let at = put(&s.chars(s.end(k + 1), s.start(end)), names, given, sheet)?;
        out.push_str(&format!("({})", applied(given[i], &at, sheet)?));
        from = s.end(end);
        k = end + 1;
    }
    out.push_str(&s.chars(from, s.len()));
    Some(out)
}

/// 虚数単位を使う文か
fn complex(text: &str) -> bool {
    Scan::new(text).is_some_and(|s| (0..s.len_tokens()).any(|k| matches!(s.tok(k), Some(Tok::Const(crate::parser::Constant::I)))))
}

/// 複素数の値を取りうる関数の文か（その名前の定義も見る）
fn imaginary(f: &str, sheet: &Sheet) -> bool {
    let named = |n: &String| definitions(sheet).any(|d| d.0 == *n && complex(d.2));
    complex(f) || Scan::new(f).is_some_and(|s| s.names().iter().any(named))
}

fn products(line: &str, sheet: &Sheet, notes: &mut Vec<String>) -> Read {
    if !line.contains("@dot") && !line.contains("{inneron}") && !line.contains("{innerin}") {
        return Ok(None);
    }
    if rule(line).is_some() && !taken(INNER, sheet) {
        let (names, right) = rule(line).unwrap_or_default();
        notes.push("関数の内積の決まり。⟨x, x²⟩ のように、関数の名前か x の式を入れて使います".into());
        return Ok(Some(format!("{{{INNER}}}({},{})={right}", crate::views::written(&names[0]), crate::views::written(&names[1]))));
    }
    let known = sheet.lines.iter().find_map(|l| rule(l));
    let Some(s) = Scan::new(line) else { return Ok(None) };
    let (mut out, mut from) = (String::new(), 0);
    for k in 0..s.len_tokens() {
        let name = match s.tok(k) {
            Some(Tok::Op(n)) if n == "dot" => "dot",
            Some(Tok::Var(n)) if n == "innerin" => "in",
            Some(Tok::Var(n)) if n == "inneron" => "on",
            _ => continue,
        };
        if s.start(k) < from || s.tok(k + 1) != Some(&Tok::LParen) {
            continue;
        }
        let Some(end) = s.close(k + 1) else { return Ok(None) };
        let args = s.arguments(k + 1, end);
        let [f, g, place @ ..] = args.as_slice() else { continue };
        let new = if name == "dot" {
            let Some((names, right)) = &known else { continue };
            // 実数の関数どうしなら、共役は要らない
            let real = ![f, g].iter().any(|t| imaginary(t, sheet));
            let right = if real { right.replace("conj(", "(") } else { right.to_string() };
            let Some(t) = put(&right, names, [f, g], sheet).filter(|_| place.is_empty()) else { continue };
            format!("({t})")
        } else {
            const FUNCTIONS: &str = "⟨f, g⟩_{L²(A)} の f・g は、1 変数の関数の名前か、x の式にしてください";
            let (a, b) = (applied(f, "x", sheet).ok_or(FUNCTIONS)?, applied(g, "x", sheet).ok_or(FUNCTIONS)?);
            // 内積の 2 つ目は共役（実数の関数なら、そのまま）
            let b = if imaginary(g, sheet) { format!("conj({b})") } else { b };
            let body = format!("({a}{b})");
            let place = place.join(",");
            let place = place.trim();
            let ends = split(place.get(1..place.len().saturating_sub(1)).unwrap_or_default(), |c| c == ',');
            let interval = place.starts_with(['[', '(']) && place.ends_with([']', ')']) && ends.len() == 2;
            if place.is_empty() || place == "ℝ" {
                format!("(@int(x,-∞,∞)({body}))")
            } else if name == "in" {
                format!("(@lebint(ℝ; {place}; x)({body}))")
            } else if interval {
                format!("(@int(x,{},{})({body}))", ends[0].trim(), ends[1].trim())
            } else {
                format!("(@lebint({place}; {{lambda}}; x)({body}))")
            }
        };
        out.push_str(&s.chars(from, s.start(k)));
        out.push_str(&new);
        from = s.end(end);
    }
    if from == 0 {
        return Ok(None);
    }
    out.push_str(&s.chars(from, s.len()));
    if out.contains(&"@dot(".to_string()) || !line.contains("@dot") {
        return Ok(Some(out));
    }
    super::depends(&out, vec![INNER.into()]);
    Ok(Some(out))
}

/// 決まった関数の名前だけのノルム $\lVert\sin\rVert_\infty$
fn norms(line: &str, _: &Sheet, _: &mut Vec<String>) -> Read {
    if !line.contains("@lpnorm") {
        return Ok(None);
    }
    let Some(s) = Scan::new(line) else { return Ok(None) };
    let (mut out, mut from) = (String::new(), 0);
    for k in 0..s.len_tokens() {
        let head = matches!(s.tok(k), Some(Tok::Op(n)) if n == "lpnorm" || n == "lpnormon") && s.tok(k + 1) == Some(&Tok::LParen);
        if head && matches!(s.tok(k + 2), Some(Tok::Func(_))) && s.tok(k + 3) == Some(&Tok::Comma) {
            out.push_str(&s.chars(from, s.end(k + 2)));
            out.push_str("(x)");
            from = s.end(k + 2);
        }
    }
    if from == 0 {
        return Ok(None);
    }
    out.push_str(&s.chars(from, s.len()));
    Ok(Some(out))
}
