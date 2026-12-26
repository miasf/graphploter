//! 定義域を行の終わりに書いた関数 $f(x)=\dots,\ x\in S$ を、場合分け `f(x)=@cases(…, x∈S)` に直す（S の外では値が無い）。
//! $x\in\mathbb R$・$x\in\mathbb R^n$・$z\in\mathbb C$ は、書かないのと同じ。
//!
//! 点 $x\in\{0,1\}^n$ を取る関数を、その点を動かす文の中で使ったもの（$\#\{x\in\{0,1\}^n\mid f(x)=1\}$・$\sum_{x\in\{0,1\}^n}f(x)$）は、
//! 右辺をその場に入れる。成分がいくつでも、書き並べた点を 1 つずつ入れる今までの道（`value_logic/vectors.rs`）が、そのまま答える。
//!
//! 読むのは、引数だけの所属が後ろに並んだ行だけ。同じ名前の定義がほかの行にもあれば（$f(x)=g(x),\ x\in A$ は主張）触らない

use super::{Read, Sheet};
use crate::generic::body::written;
use crate::generic::Scan;
use crate::parser::Tok;
use crate::views::set_of_sets::{matching, name_of, outside, split};

/// 関数の定義の行
struct Rule<'a> {
    name: String,
    left: &'a str,
    params: Vec<String>,
    body: &'a str,
    /// 引数（組なら括弧つき）と、入る集合の文
    domain: Vec<(String, String)>,
}

/// 書かないのと同じ範囲か
fn whole(set: &str) -> bool {
    ["ℝ", "ℂ"].iter().any(|f| set == *f || set.strip_prefix(&format!("{f}^(")).is_some_and(|r| r.ends_with(')') && !r[..r.len() - 1].contains(['(', ')'])))
}

/// 行を、名前・引数・右辺・後ろの所属に分ける
fn rule(line: &str) -> Option<Rule<'_>> {
    let (at, _) = *outside(line, |c| c == '=').first()?;
    let (left, right) = (line[..at].trim(), line[at + 1..].trim());
    let open = left.find('(')?;
    if left[..open].ends_with(['_', '^']) || matching(&left[open..]) != Some(left.len() - open - 1) {
        return None;
    }
    let name = name_of(&left[..open])?;
    let params: Vec<String> = split(&left[open + 1..left.len() - 1], |c| c == ',').into_iter().map(name_of).collect::<Option<_>>()?;
    let parts = split(right, |c| c == ',');
    let (body, rest) = parts.split_first()?;
    let mut domain = Vec::new();
    // x, y ∈ S は、x ∈ S, y ∈ S
    let mut held: Vec<String> = Vec::new();
    let ours = |p: &str| {
        let inner = p.strip_prefix('(').and_then(|r| r.strip_suffix(')'));
        match inner {
            Some(list) => split(list, |c| c == ',').into_iter().map(name_of).collect::<Option<Vec<_>>>().is_some_and(|v| v == params),
            None => name_of(p).is_some_and(|n| params.contains(&n)),
        }
    };
    for p in rest {
        match outside(p, |c| "∈∉=<>≤≥≠∧∨⇒⇔¬∣".contains(c)).as_slice() {
            [(k, '∈')] => {
                let (point, set) = (p[..*k].trim().to_string(), p[k + '∈'.len_utf8()..].trim());
                held.push(point);
                if set.is_empty() || !held.iter().all(|h| ours(h)) {
                    return None;
                }
                domain.extend(held.drain(..).map(|h| (h, set.to_string())));
            }
            [] => held.push(p.trim().to_string()),
            _ => return None,
        }
    }
    (held.is_empty() && !body.trim().is_empty() && outside(body, |c| "∈=<>≤≥≠∧∨⇒⇔".contains(c)).is_empty()).then(|| Rule { name, left, params, body: body.trim(), domain })
}

/// 成分ごとに調べる集合の、成分の数の上限
const MOST: f64 = 64.0;

/// 冪 `⦃0,1⦄^(n)`・`[0,1]^(n)` を、直積 `⦃0,1⦄×…×⦃0,1⦄` に（条件の中の集合は、冪の指数に数しか書けない）。使ったスライダーは `used` に
fn product(set: &str, sheet: &Sheet, used: &mut Vec<String>) -> Option<String> {
    let end = matching(set)?;
    let base = &set[..end + set[end..].chars().next()?.len_utf8()];
    let power = set[base.len()..].trim().strip_prefix("^(")?.strip_suffix(')')?.trim();
    let n = match power.parse::<f64>() {
        Ok(n) => n,
        Err(_) => {
            let name = name_of(power)?;
            let n = sheet.params.get(&name)?.re;
            used.push(name);
            n
        }
    };
    (n.fract() == 0.0 && (1.0..=MOST).contains(&n)).then(|| vec![base; n as usize].join("×"))
}

/// 定義域つきの右辺
fn guarded(body: &str, domain: &[(String, String)], sheet: &Sheet, used: &mut Vec<String>) -> String {
    let conditions: String = domain.iter().filter(|(_, s)| !whole(s)).map(|(p, s)| format!(",{p}∈{}", product(s, sheet, used).unwrap_or_else(|| s.clone()))).collect();
    if conditions.is_empty() { body.into() } else { format!("@cases({body}{conditions})") }
}

/// 名前 `name` の定義の行（1 行だけのとき）
fn only<'a>(name: &str, sheet: &'a Sheet) -> Option<Rule<'a>> {
    let mut found: Vec<&String> = sheet.lines.iter().filter(|l| rule(l).is_some_and(|r| r.name == name)).collect();
    found.sort();
    found.dedup();
    if let [l] = found.as_slice() { rule(l) } else { None }
}

/// 右辺の引数 `x` を、文字 `v` に替えた文。v を別の意味で使っていれば None
fn moved(body: &str, x: &str, v: &str) -> Option<String> {
    if x == v {
        return Some(body.into());
    }
    let s = Scan::new(body)?;
    let part = |n: &str, of: &str| n.strip_prefix(of).filter(|d| !d.is_empty() && d.bytes().all(|b| b.is_ascii_digit())).map(String::from);
    let mut out = String::new();
    let mut from = 0;
    for k in 0..s.len_tokens() {
        let Some(Tok::Var(n)) = s.tok(k) else { continue };
        if n == v || part(n, v).is_some() {
            return None;
        }
        let new = if n == x { written(v) } else if let Some(d) = part(n, x) { format!("{}_({d})", written(v)) } else { continue };
        out += &s.chars(from, s.start(k));
        out += &new;
        from = s.end(k);
    }
    Some(out + &s.chars(from, s.len()))
}

/// 成分を使う 1 つの点の関数の `f(v)` で、v が書き並べた点 `v∈⦃0,1⦄^(n)` を動くものを、右辺に
fn opened(line: &str, sheet: &Sheet) -> Option<String> {
    let mut now: Option<String> = None;
    let mut used = Vec::new();
    // 1 度に 1 つずつ。自分を呼ぶ定義で終わらなくならないように、回数を決める
    for _ in 0..32 {
        let text = now.as_deref().unwrap_or(line);
        let s = Scan::new(text)?;
        let found = (0..s.len_tokens()).find_map(|k| {
            let (Some(Tok::Var(f)), Some(Tok::LParen), Some(Tok::Var(v)), Some(Tok::RParen)) = (s.tok(k), s.tok(k + 1), s.tok(k + 2), s.tok(k + 3)) else { return None };
            // 定義の行の左辺 f(x)=
            if k == 0 && matches!(s.tok(4), Some(Tok::Rel(crate::parser::Rel::Eq))) {
                return None;
            }
            // v が動く範囲 ⦃…⦄^(…)
            let range = s.uses(v).find_map(|j| {
                let set = s.tok(j + 1) == Some(&Tok::Sym('∈')) && s.tok(j + 2) == Some(&Tok::Sym('⦃'));
                let close = set.then(|| s.close(j + 2)).flatten()?;
                let end = (s.tok(close + 1) == Some(&Tok::Caret) && s.tok(close + 2) == Some(&Tok::LParen)).then(|| s.close(close + 2)).flatten()?;
                Some(s.chars(s.start(j + 2), s.end(end)))
            })?;
            let r = only(f, sheet)?;
            let [x] = r.params.as_slice() else { return None };
            let body = Scan::new(r.body)?;
            let points = body.components(x).is_some() || body.uses(x).any(|j| body.tok(j + 1) == Some(&Tok::Sub));
            if !points || body.uses(f).next().is_some() {
                return None;
            }
            let own: Vec<(String, String)> = r.domain.iter().filter(|(_, s)| s.replace(' ', "") != range.replace(' ', "")).map(|(_, s)| (v.clone(), s.clone())).collect();
            let mut names = vec![f.clone()];
            Some((k, guarded(&moved(r.body, x, v)?, &own, sheet, &mut names), names))
        });
        let Some((k, body, names)) = found else { break };
        used.extend(names);
        now = Some(format!("{}({body}){}", s.chars(0, s.start(k)), s.chars(s.end(k + 3), s.len())));
    }
    let out = now?;
    super::depends(&out, used);
    Some(out)
}

pub(super) fn read(line: &str, sheet: &Sheet, _: &mut Vec<String>) -> Read {
    if line.contains("⦄^(") {
        if let Some(new) = opened(line, sheet) {
            return Ok(Some(new));
        }
    }
    if !line.contains('∈') || !line.contains(',') || line.starts_with('@') {
        return Ok(None);
    }
    let Some(r) = rule(line).filter(|r| !r.domain.is_empty() && !sheet.params.contains_key(&r.name)) else { return Ok(None) };
    if !crate::expand::callable(&r.name) && !crate::expand::definable(&r.name) || only(&r.name, sheet).is_none() {
        return Ok(None);
    }
    let mut used = Vec::new();
    let out = format!("{}={}", r.left, guarded(r.body, &r.domain, sheet, &mut used));
    if !used.is_empty() {
        crate::expand::note_params(&used);
        super::depends(&out, used);
    }
    Ok(Some(out))
}
