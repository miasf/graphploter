//! 行列の集合 $S$ の像 $f(S)=\{f(X)\mid X\in S\}$・$\{XH+HX\mid X\in S\}$ を、成分の式の集合に開く。
//!
//! $S=\{\begin{pmatrix}a&b\\0&a\end{pmatrix}\mid a,b\in\mathbb R\}$・$f(X)=X^2$ なら
//! $f(S)=\{\begin{pmatrix}a^2&2ab\\0&a^2\end{pmatrix}\mid a,b\in\mathbb R\}$。図・$\in$・$\subseteq$ は、今までの行列の集合（`views/matrix_sets.rs`）の道がそのまま読む。
//! $\det$・$\operatorname{tr}$ のように値が数なら、数の集合になる。並べた集合は、行列 1 つずつの値の集合。
//!
//! $S$ が成分の文字で書いてない集合（$\{M\in M_2(\mathbb R)\mid M^{\mathsf T}=M\}$・$\cup$）の像は、まだ開けないので断る（黙って違う答えを出さない）

use super::{function, taken, with_definitions};
use crate::exact::latex::to_engine;
use crate::exact::term::Term;
use crate::generic::Scan;
use crate::parser::Tok;
use crate::textbook::Sheet;

/// 行列の全体 `M_2(ℝ)`・`ℝ^(2×2)` を範囲に書いた文か（直積 `[0,1]×[0,1]` は違う）
fn sized(t: &str) -> bool {
    t.contains("∈M_") || t.contains("∈ M_") || t.split("ℝ^(").skip(1).any(|r| r.split(')').next().is_some_and(|n| n.contains('×')))
}

/// 行列の集合の行 `S=…` の、右辺
fn set<'a>(sheet: &'a Sheet, name: &str) -> Option<&'a str> {
    sheet.lines.iter().filter_map(|l| l.split_once('=')).find(|(h, _)| crate::views::unwritten(h.trim()) == name).map(|(_, r)| r.trim()).filter(|r| r.contains('⦃') && (r.contains('⟦') || sized(r)))
}

/// 括弧の外の `sign` で分ける
fn split(text: &str, sign: char) -> Vec<String> {
    let (mut depth, mut out) = (0i32, vec![String::new()]);
    for c in text.chars() {
        depth += i32::from(matches!(c, '(' | '⦃' | '[' | '⟦')) - i32::from(matches!(c, ')' | '⦄' | ']' | '⟧'));
        if c == sign && depth == 0 {
            out.push(String::new());
        } else if let Some(l) = out.last_mut() {
            l.push(c);
        }
    }
    out.iter().map(|s| s.trim().to_string()).collect()
}

/// 1 つの波括弧の中
fn braced(text: &str) -> Option<&str> {
    let t = text.trim();
    let s = t.strip_prefix('⦃')?;
    let mut depth = 1;
    for (k, c) in s.char_indices() {
        depth += i32::from(c == '⦃') - i32::from(c == '⦄');
        if depth == 0 {
            return s[k + '⦄'.len_utf8()..].trim().is_empty().then_some(&s[..k]);
        }
    }
    None
}

/// 式 `body`（文字 `x`）の、行列 `m` での値の文。`own` は集合の中で宣言した文字（同じ名前のスライダーより強い）
fn value(body: &str, x: &str, m: &str, own: &[String], sheet: &Sheet) -> Option<String> {
    let free: Vec<String> = Scan::new(m)?.names().into_iter().filter(|n| own.contains(n) || !sheet.params.contains_key(n) && !taken(sheet, n)).collect();
    let t = with_definitions(sheet, || {
        // X の所に行列の式を入れる（文で入れると、A(…) が関数の呼び出しと読まれる）
        let names = crate::expand::names();
        let m = crate::parser::parse_with(m, &names).ok()?;
        let e = crate::parser::parse_with(body, &names).ok()?.substitute(&|v| (v == x).then(|| m.clone()));
        super::letters::settled(&e, &free, sheet)
    })?;
    let one = |t: &Term| to_engine(&super::letters::neat(t.clone()));
    Some(match &t {
        Term::Matrix(_, n, v) => format!("⟦{}⟧", v.chunks(*n).map(|r| r.iter().map(one).collect::<Vec<_>>().join(",")).collect::<Vec<_>>().join(";")),
        t => one(t),
    })
}

/// $S$ の像の集合の文。`more` は、ほかの条件
fn image(name: &str, body: &str, x: &str, more: &[String], sheet: &Sheet) -> Result<Option<String>, String> {
    let Some(right) = set(sheet, name) else { return Ok(None) };
    let shown = crate::expand::screen_name(name);
    let refuse = || format!("行列の集合 {shown} の像は、{shown} を成分の文字で {{(a, b; 0, a) | a, b ∈ ℝ}} のように書いたときに計算できます");
    let mut inner = braced(right).ok_or_else(refuse)?.to_string();
    // 集合の中の文字が、像の式の文字（スライダーなど）と重なるなら、別の文字に
    let outer = Scan::new(body).map(|s| s.names()).unwrap_or_default();
    let mine = Scan::new(&inner).map(|s| s.names()).unwrap_or_default();
    let cond = split(&inner, '∣').get(1).cloned().unwrap_or_default();
    // a∈ℝ・a,b∈ℝ・0≤a≤1 と、条件で宣言した文字か
    let stated = |cond: &str, v: &String| {
        split(cond, '∧').iter().any(|c| match c.trim_matches(['(', ')']).split_once('∈') {
            Some((l, _)) => l.split(',').any(|n| crate::views::unwritten(n) == *v),
            None => crate::generic::uses(c, v) && c.contains(['<', '>', '≤', '≥']),
        })
    };
    for v in mine.iter().filter(|v| *v != x && outer.contains(v)) {
        let declared = stated(&cond, v);
        if declared || !sheet.params.contains_key(v) && !taken(sheet, v) {
            let new = ["p", "q", "r", "s", "u", "v", "c", "d"].into_iter().find(|n| !outer.iter().chain(&mine).any(|m| m == n) && !taken(sheet, n) && !sheet.params.contains_key(*n)).ok_or_else(refuse)?;
            inner = split(&inner, '∣').iter().map(|t| super::direction::renamed(t, v, new)).collect::<Vec<_>>().join("∣");
        }
    }
    let parts = split(&inner, '∣');
    let (heads, cond) = match parts.as_slice() {
        [list] => (split(list, ','), None),
        [head, cond] => (vec![head.clone()], Some(cond.clone())),
        _ => return Err(refuse()),
    };
    if heads.iter().any(|h| !h.contains('⟦') || h.contains(['=', '∈'])) {
        return Err(refuse());
    }
    let own: Vec<String> = match &cond {
        Some(c) => Scan::new(&heads[0]).map(|s| s.names()).unwrap_or_default().into_iter().filter(|v| stated(c, v)).collect(),
        None => Vec::new(),
    };
    let mut values: Vec<String> = Vec::new();
    for h in &heads {
        let v = value(body, x, h, &own, sheet).ok_or_else(|| format!("行列の集合 {shown} の像の、成分の式を計算できません（大きさが合わないか、逆行列の無い行列があるか、まだ計算できない式です）"))?;
        if !values.contains(&v) {
            values.push(v);
        }
    }
    if cond.is_none() && !more.is_empty() {
        return Err(refuse());
    }
    let conds: Vec<String> = cond.into_iter().chain(more.iter().cloned()).collect();
    Ok(Some(if conds.is_empty() { format!("⦃{}⦄", values.join(",")) } else { format!("⦃{}∣{}⦄", values[0], conds.join("∧")) }))
}

/// 文の中の像を開く。無ければ None
fn opened(line: &str, sheet: &Sheet) -> Result<Option<String>, String> {
    let sets: Vec<String> = Scan::new(line).map(|s| s.names()).unwrap_or_default().into_iter().filter(|n| set(sheet, n).is_some()).collect();
    if sets.is_empty() {
        return Ok(None);
    }
    let mut out = line.to_string();
    let mut changed = false;
    // ⦃G∣X∈S⦄
    let mut from = 0;
    while let Some(k) = out[from..].find('⦃').map(|k| k + from) {
        let mut depth = 0;
        let Some(end) = out[k..].char_indices().find(|(_, c)| { depth += i32::from(*c == '⦃') - i32::from(*c == '⦄'); depth == 0 }).map(|(e, c)| k + e + c.len_utf8()) else { break };
        from = k + '⦃'.len_utf8();
        let text = out[k..end].to_string();
        let parts = split(braced(&text).unwrap_or_default(), '∣');
        let [head, cond] = parts.as_slice() else { continue };
        let conds = split(cond, '∧');
        let member = |c: &String| {
            let c = c.trim();
            let c = c.strip_prefix('(').and_then(|c| c.strip_suffix(')')).unwrap_or(c);
            let (x, s) = c.split_once('∈')?;
            let (x, s) = (crate::views::unwritten(x), crate::views::unwritten(s));
            sets.contains(&s).then_some((x, s))
        };
        let Some((at, (x, s))) = conds.iter().enumerate().find_map(|(k, c)| member(c).map(|m| (k, m))) else { continue };
        let more: Vec<String> = conds.iter().enumerate().filter(|(k, _)| *k != at).map(|p| p.1.clone()).collect();
        // {X∣X∈S∧条件} は、部分集合
        if crate::views::unwritten(head) == x {
            continue;
        }
        if more.iter().any(|c| crate::generic::uses(c, &x)) {
            return Err(format!("{} についての条件が 2 つ以上ある像は、まだ計算できません", crate::expand::screen_name(&x)));
        }
        if let Some(t) = image(&s, head, &x, &more, sheet)? {
            out.replace_range(k..end, &t);
            from = k + t.len();
            changed = true;
        }
    }
    // f(S)・det(S)
    let mut now = out.clone();
    'again: loop {
        let Some(s) = Scan::new(&now) else { break };
        for k in 0..s.len_tokens() {
            let (Some(Tok::Var(f)), Some(Tok::LParen), Some(Tok::Var(n)), Some(Tok::RParen)) = (s.tok(k), s.tok(k + 1), s.tok(k + 2), s.tok(k + 3)) else { continue };
            if !sets.contains(n) {
                continue;
            }
            let Some((args, body)) = function(sheet, f) else { continue };
            let [x] = args.as_slice() else { continue };
            let Some(t) = image(n, &body, x, &[], sheet)? else { continue };
            now = format!("{}{t}{}", s.chars(0, s.start(k)), s.chars(s.end(k + 3), s.len()));
            changed = true;
            continue 'again;
        }
        break;
    }
    Ok(changed.then_some(now))
}

/// 一覧の行と、読む行の像を開く。一覧の行が変わったときだけ、その文を返す（ほかの行の誤りは、その行を読むときに言う）
pub(super) fn open(src: &str, rows: &mut [String], params: &crate::eval::Params, told: &mut dyn FnMut(&str, String, Vec<String>)) -> Result<Option<String>, String> {
    if !src.lines().any(|l| l.contains('⦃') && (l.contains('⟦') || sized(l))) {
        return Ok(None);
    }
    let lines: Vec<String> = src.lines().map(|l| l.trim().to_string()).collect();
    let sheet = Sheet::new(params, &lines, &[]);
    for r in rows.iter_mut() {
        if let Some(t) = opened(r.trim(), &sheet)? {
            let names = Scan::new(r).map(|s| s.names()).unwrap_or_default().into_iter().filter(|n| taken(&sheet, n)).collect();
            told(&t, "行列の集合の像を、成分の式の集合に直しました".into(), names);
            *r = t;
        }
    }
    let new: Vec<String> = lines.iter().map(|l| opened(l, &sheet).ok().flatten().unwrap_or_else(|| l.clone())).collect();
    Ok((new != lines).then(|| new.join("\n")))
}
