//! 微分形式に $\partial/\partial x$ を入れた値 $dx(\partial_x)=1$・$\omega(\partial_x)$・$df(X)$（$X=x\,\partial_x+y\,\partial_y$）。
//!
//! $\partial_x$ の後ろに掛ける相手が無いので、作用素の積でなく、ベクトル $(1,0)$ を入れた値。$dx(\cdot)$ は成分そのもの、
//! ほかの形式には成分の組を渡す（[`crate::forms`] が計算する）。$(dx)^{-1}$ は、1 次元で $dx$ と対になる $\partial/\partial x$ と読む。

use super::{Edit, Page, Scan, Told, Tok};

/// 微分の記号を並べた 1 次式 $a\,\partial_x+b\,\partial_y$ の、座標と係数。ほかのものがあれば None
fn field(text: &str) -> Option<Vec<(String, String)>> {
    let s = Scan::new(text)?;
    let mut out: Vec<(String, String)> = Vec::new();
    let mut from = 0;
    let mut k = 0;
    while k < s.len_tokens() {
        match s.tok(k)? {
            Tok::LParen | Tok::LBracket | Tok::LMat => k = s.close(k)?,
            Tok::Op(o) if o == "diff" => {
                let end = s.close(k + 1)?;
                let [v] = &s.arguments(k + 1, end)[..] else { return None };
                // 後ろに掛ける相手があれば、関数の微分
                if !matches!(s.tok(end + 1), None | Some(Tok::Plus | Tok::Minus | Tok::Eof)) {
                    return None;
                }
                let c = s.chars(s.start(from), s.start(k));
                let c = c.trim().trim_end_matches(['*', '·']).trim();
                let c = match c {
                    "" | "+" => "1".to_string(),
                    "-" => "-1".to_string(),
                    c => c.trim_start_matches('+').to_string(),
                };
                match out.iter_mut().find(|x| x.0 == v.trim()) {
                    Some(x) => x.1 = format!("{}+({c})", x.1),
                    None => out.push((v.trim().to_string(), c)),
                }
                k = end;
                from = end + 1;
            }
            Tok::Eof => break,
            // 係数の途中の符号は、項の区切りと決まらない
            Tok::Plus | Tok::Minus if k > from => return None,
            _ => {}
        }
        k += 1;
    }
    (!out.is_empty() && (from >= s.len_tokens() || s.tok(from) == Some(&Tok::Eof))).then_some(out)
}

/// ベクトル: その場の式か、`X=…` の行の名前
fn vector(text: &str, page: &Page, told: &mut Told) -> Option<Vec<(String, String)>> {
    if let Some(f) = field(text) {
        return Some(f);
    }
    let n = text.trim();
    let right = page.lines.iter().find_map(|l| l.split_once('=').filter(|(h, _)| h.trim() == n).map(|p| p.1.to_string()))?;
    let f = field(&right)?;
    told.uses([crate::views::unwritten(n)]);
    Some(f)
}

fn var<'a>(s: &'a Scan, k: usize) -> Option<&'a str> {
    match s.tok(k)? {
        Tok::Var(v) => Some(v),
        _ => None,
    }
}

/// 座標の文字。形式の成分の組は、この順（[`crate::forms`] と同じ）
const LETTERS: [&str; 13] = ["x", "y", "z", "w", "r", "s", "t", "u", "v", "theta", "phi", "q", "p"];

/// 文の中の `d x` の座標
fn moving(text: &str) -> Vec<String> {
    let Some(s) = Scan::new(text) else { return Vec::new() };
    (1..s.len_tokens()).filter(|k| var(&s, k - 1) == Some("d")).filter_map(|k| var(&s, k)).filter(|v| LETTERS.contains(v)).map(str::to_string).collect()
}

/// 名前 `name` の行の右辺
fn right<'a>(name: &str, page: &'a Page) -> Option<&'a str> {
    page.lines.iter().find_map(|l| l.split_once('=').filter(|(h, _)| crate::views::unwritten(h.trim()) == name).map(|p| p.1))
}

/// 微分形式を決めた名前か
fn form(name: &str, page: &Page) -> bool {
    right(name, page).is_some_and(|r| !moving(r).is_empty())
}

/// 成分を並べる座標: 形式・係数とベクトルに出る文字（1 つだけなら、組になる相手を足す）
fn coordinates(form: &str, page: &Page, vectors: &[Vec<(String, String)>]) -> Vec<&'static str> {
    let mut seen: Vec<String> = moving(form);
    let mut todo = vec![form.to_string()];
    let mut read: Vec<String> = Vec::new();
    while let Some(t) = todo.pop() {
        for n in Scan::new(&t).map(|s| s.names()).unwrap_or_default() {
            if read.contains(&n) {
                continue;
            }
            read.push(n.clone());
            if let Some(r) = right(&n, page) {
                todo.push(r.to_string());
            } else if let Some((args, body)) = page.function(&n) {
                seen.extend(args);
                todo.push(body);
            } else if !page.params.contains_key(&n) {
                seen.push(n);
            }
        }
    }
    seen.extend(vectors.iter().flatten().map(|x| x.0.clone()));
    let mut out: Vec<&str> = LETTERS.into_iter().filter(|l| seen.iter().any(|v| v == l)).collect();
    if let [one] = out[..] {
        let other = match one { "y" => "x", "q" => "p", "p" => "q", "r" => "theta", "theta" => "r", "u" => "v", "v" => "u", "s" => "t", "t" => "s", _ => "y" };
        out = LETTERS.into_iter().filter(|l| *l == one || *l == other).collect();
    }
    out
}

/// 位置 `open` の括弧の前の、形式の始まり。$dx$ なら、その座標も
fn head(s: &Scan, open: usize, page: &Page) -> Option<(usize, Option<String>)> {
    if s.tok(open - 1) == Some(&Tok::RParen) {
        let from = (0..open).find(|j| s.tok(*j) == Some(&Tok::LParen) && s.close(*j) == Some(open - 1))?;
        return (from + 1..open).any(|j| s.tok(j) == Some(&Tok::Sym('∧'))).then_some((from, None));
    }
    let v = var(s, open - 1)?;
    if open >= 2 && var(s, open - 2) == Some("d") && !page.params.contains_key("d") {
        let known = page.function(v).is_some();
        return Some((open - 2, (!known).then(|| v.to_string())));
    }
    form(v, page).then_some((open - 1, None))
}

fn paired(line: &str, page: &Page, told: &mut Told) -> Option<String> {
    let s = Scan::new(line)?;
    let (mut out, mut from) = (String::new(), 0);
    let mut k = 1;
    while k < s.len_tokens() {
        let found = (s.tok(k) == Some(&Tok::LParen)).then(|| {
            let (start, coord) = head(&s, k, page)?;
            let end = s.close(k)?;
            let vectors = s.arguments(k, end).iter().map(|a| vector(a, page, told)).collect::<Option<Vec<_>>>()?;
            let part = |v: &[(String, String)], c: &str| v.iter().find(|x| x.0 == c).map_or("0".to_string(), |x| format!("({})", x.1));
            let new = match (&coord, vectors.as_slice()) {
                // x·∂_x のように動く成分の等式は、関数の等式（曲線の式でない）
                (Some(c), [v]) if line.contains('=') && Scan::new(&part(v, c)).is_some_and(|s| LETTERS.iter().any(|n| !page.params.contains_key(*n) && s.uses(n).next().is_some())) => {
                    let coords = coordinates(&format!("d{c}"), page, &vectors);
                    format!("d{c}(({}))", coords.iter().map(|c| part(v, c)).collect::<Vec<_>>().join(","))
                }
                (Some(c), [v]) => format!("({})", part(v, c)),
                (Some(_), _) => return None,
                (None, many) => {
                    let coords = coordinates(&s.chars(s.start(start), s.start(k)), page, many);
                    if many.iter().flatten().any(|x| !coords.contains(&x.0.as_str())) {
                        return None;
                    }
                    let tuple = |v: &Vec<(String, String)>| format!("({})", coords.iter().map(|c| part(v, c)).collect::<Vec<_>>().join(","));
                    format!("{}({})", s.chars(s.start(start), s.start(k)), many.iter().map(tuple).collect::<Vec<_>>().join(","))
                }
            };
            Some((start, end, new))
        });
        match found.flatten() {
            Some((start, end, new)) => {
                out += &s.chars(from, s.start(start));
                out += &new;
                from = s.end(end);
                k = end + 1;
            }
            None => k += 1,
        }
    }
    (from > 0).then(|| out + &s.chars(from, s.len()))
}

/// $(dx)^{-1}$ → $\partial/\partial x$。積分の中と、ほかの座標の $dy$ がある行では、読み方が決まらない
fn inverse(line: &str) -> Result<Option<String>, String> {
    let t: String = line.chars().filter(|c| !c.is_whitespace()).collect();
    let Some(at) = t.find(")^(-1)") else { return Ok(None) };
    let Some((c, from)) = t[..at].rfind("(d").map(|k| (t[k + 2..at].to_string(), k)) else { return Ok(None) };
    if !matches!(c.as_str(), "x" | "y" | "z" | "t" | "s" | "u" | "r" | "theta") {
        return Ok(None);
    }
    let shown = crate::expand::screen_name(&c);
    if t.contains("@int") {
        return Err(format!("(d{shown})⁻¹ は、d{shown} と対になるベクトル ∂/∂{shown} のことなので、積分できません"));
    }
    if t.contains('∧') || ["dx", "dy", "dz"].iter().any(|d| *d != format!("d{c}") && t.contains(d)) {
        return Err(format!("(d{shown})⁻¹ は、1 次元のときだけ ∂/∂{shown} と読みます。2 次元以上では、d{shown} の逆は 1 つに決まりません"));
    }
    // 同じ行の 1/dx も、同じ読み
    let rest = |s: &str| s.replace(&format!("((1)/(d{c}))"), &format!(" @diff({c}) "));
    Ok(Some(format!("{} @diff({c}) {}", rest(&t[..from]), rest(&t[at + ")^(-1)".len()..]))))
}

pub(super) fn read(page: &Page, rows: &[String]) -> Result<Edit, String> {
    let mut edit = Edit::default();
    for (r, line) in rows.iter().enumerate() {
        let mut told = Told::default();
        let turned = if line.contains("(-1)") || line.contains("( - 1 )") { inverse(line)? } else { None };
        if turned.is_some() {
            let c = line.split("(d").nth(1).and_then(|t| t.split(')').next()).map_or("x".into(), |c| crate::expand::screen_name(c.trim()));
            told.note(format!("(d{c})⁻¹ を、d{c} と対になるベクトル ∂/∂{c} と読みました（d{c}(∂/∂{c}) = 1）"));
        }
        let now = turned.as_deref().unwrap_or(line);
        let fields = now.contains("@diff(") || page.lines.iter().any(|l| l.contains("@diff("));
        let pair = if fields && now.contains('(') { paired(now, page, &mut told) } else { None };
        if let Some(t) = pair.or(turned) {
            edit.rows.push((r, t, told));
        }
    }
    Ok(edit)
}
