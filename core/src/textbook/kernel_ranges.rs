//! 行列の核・像を動く文 $\forall v\in\ker A$・$\exists y\in\operatorname{im}A$ を、ベクトルの全体を動く文に。
//!
//! | 書き方 | 直した文 |
//! |---|---|
//! | $\forall v\in\ker A\ P(v)$ | $\forall v\in\mathbb R^n\ (Av=0\Rightarrow P(v))$ |
//! | $\exists v\in\ker(A-2I)\ P(v)$ | $\exists v\in\mathbb R^n\ ((A-2I)v=0\land P(v))$ |
//! | $\forall y\in\operatorname{im}A\ P(y)$ | $\forall x\in\mathbb R^n\ P(Ax)$ |
//!
//! $n$ は、成分を並べて決めた行列の行から読む。宣言した写像 $T:\mathbb R^2\to\mathbb R^2$ の核・像も同じ（$T(v)=0$・$T(x)$）。
//! 剰余類の写像の核は [`super::class_maps`]

use crate::views::set_of_sets::{bare, matching, outside, split};

/// 量化の頭
const HEADS: [&str; 2] = ["@forall(", "@exists("];
/// 像の元 $y=Ax$ の x に使う字
const FRESH: [char; 6] = ['x', 'w', 'u', 's', 'r', 'z'];

/// 成分を並べて決めた行列 `A=⟦1,2;2,4⟧` の、名前・行の数・列の数
fn matrices(src: &str) -> Vec<(char, usize, usize)> {
    let read = |l: &str| {
        let (name, right) = l.split_once('=')?;
        let mut letters = name.trim().chars();
        let name = letters.next().filter(|c| c.is_ascii_uppercase() && letters.next().is_none())?;
        let right = right.trim();
        let inner = right.strip_prefix('⟦')?.strip_suffix('⟧').filter(|_| matching(right) == Some(right.len() - '⟧'.len_utf8()))?;
        let rows = split(inner, |c| c == ';');
        let cols = split(rows.first()?, |c| c == ',').len();
        Some((name, rows.len(), cols))
    };
    src.lines().filter_map(read).collect()
}

/// 宣言した写像 `@spacemap(T;ℝ^(2);ℝ^(2);x,y;(x+y,2x+2y))`
struct Map {
    name: String,
    from: usize,
    vars: Vec<String>,
    parts: Vec<String>,
}

fn maps(src: &str) -> Vec<Map> {
    let read = |l: &str| {
        let [name, from, _, vars, rule] = split(l.trim().strip_prefix("@spacemap(")?.strip_suffix(')')?, |c| c == ';')[..] else { return None };
        let from: usize = from.trim().strip_prefix("ℝ^(")?.strip_suffix(')')?.parse().ok()?;
        let vars: Vec<String> = split(vars, |c| c == ',').iter().map(|v| v.trim().to_string()).collect();
        let rule = rule.trim();
        let parts = rule.strip_prefix('(').and_then(|r| r.strip_suffix(')')).filter(|_| matching(rule) == Some(rule.len() - 1));
        let parts = parts.map_or_else(|| vec![rule], |r| split(r, |c| c == ',')).iter().map(|p| p.trim().to_string()).collect();
        (vars.len() == from).then(|| Map { name: name.trim().into(), from, vars, parts })
    };
    src.lines().filter_map(read).collect()
}

/// 行の中の、宣言した写像の核・像を動く量化を、$\mathbb R^n$ を動く量化に
fn mapped(line: &str, all: &[Map]) -> Option<String> {
    let mut now = line.to_string();
    let mut hit = false;
    for m in all {
        for (head, kernel) in [("@ker", true), ("Im", false)] {
            while let Some((q, start, over, end)) = HEADS.iter().flat_map(|q| now.match_indices(q).map(|(k, _)| (*q, k))).find_map(|(q, start)| {
                let open = start + q.len() - 1;
                let end = matching(&now[open..])? + open;
                let over = now[open..end].find('∈')? + open;
                let set = bare(now[over + '∈'.len_utf8()..end].trim());
                (bare(set.strip_prefix(head)?.trim()) == m.name).then_some((q, start, over, end))
            }) {
                let v = now[start + q.len()..over].trim().to_string();
                let mut letters = v.chars();
                letters.next().filter(|c| c.is_ascii_lowercase() && letters.next().is_none())?;
                let body = now[end + 1..].trim();
                let (body, letter) = if kernel {
                    let link = if q == HEADS[0] { "⇒" } else { "∧" };
                    (format!("({}({v})=0{link}({body}))", m.name), v)
                } else {
                    let x = FRESH.into_iter().find(|c| !line.contains(*c) && !m.vars.iter().any(|v| v.contains(*c)))?.to_string();
                    // 成分 y_k は規則の k 番目の式、y そのものは T(x)
                    let mut body = body.to_string();
                    for (k, part) in m.parts.iter().enumerate() {
                        let mut value = part.clone();
                        for (i, var) in m.vars.iter().enumerate() {
                            value = crate::basis::replaced(&value, var, &format!("({x}_{})", i + 1)).unwrap_or(value);
                        }
                        body = body.replace(&format!("{v}_{}", k + 1), &format!("({value})"));
                    }
                    (put(&body, v.chars().next()?, &format!("({}({x}))", m.name), &[])?, x)
                };
                now = format!("{}{q}{letter}∈{}) {body}", &now[..start], if m.from == 1 { "ℝ".to_string() } else { vec!["[-∞,∞]"; m.from].join("×") });
                hit = true;
            }
        }
    }
    hit.then_some(now)
}

/// 核・像を取る行列の式と、その列の数
fn operator(text: &str, all: &[(char, usize, usize)]) -> Option<(String, usize)> {
    let t = bare(text);
    let known = |c: char| all.iter().find(|m| m.0 == c).copied();
    let names: Vec<(char, usize, usize)> = t.chars().filter_map(known).collect();
    let first = *names.first()?;
    let single = t.chars().count() == 1;
    // 式の中の行列は、どれも同じ大きさの正方行列（単位行列 I は、合わせた大きさ）
    let square = names.iter().all(|m| (m.1, m.2) == (first.1, first.1)) && t.chars().all(|c| !c.is_alphabetic() || known(c).is_some() || c.is_ascii_lowercase() || matches!(c, 'I' | 'T'));
    (single || square).then(|| (if single { t.to_string() } else { format!("({t})") }, first.2))
}

/// 文の中の文字 `y` を `value` に。別の名前の一部かもしれないときは None
fn put(text: &str, y: char, value: &str, all: &[(char, usize, usize)]) -> Option<String> {
    let chars: Vec<char> = text.chars().collect();
    let mut out = String::new();
    for (k, &c) in chars.iter().enumerate() {
        if c != y {
            out.push(c);
            continue;
        }
        let before = k.checked_sub(1).map(|j| chars[j]);
        let after = chars.get(k + 1);
        let joined = |c: char| c.is_ascii_alphabetic() || matches!(c, '_' | '@' | '{' | '}');
        if before.is_some_and(|b| joined(b) && !all.iter().any(|m| m.0 == b)) || after.is_some_and(|a| joined(*a) || *a == '(') {
            return None;
        }
        out.push_str(value);
    }
    Some(out)
}

struct Head<'a> {
    quantifier: &'static str,
    names: &'a str,
    /// 動く集合（端で書いた範囲と、範囲の無い頭では空）
    over: &'a str,
    /// 書いたままの頭
    whole: &'a str,
}

/// 文の頭に並ぶ量化と、残りの文
fn heads(line: &str) -> Option<(Vec<Head<'_>>, &str)> {
    let mut out = Vec::new();
    let mut rest = line.trim();
    while let Some(q) = HEADS.into_iter().find(|h| rest.starts_with(h)) {
        let end = matching(&rest[q.len() - 1..])? + q.len() - 1;
        let inner = &rest[q.len()..end];
        let (names, over) = inner.split_once('∈').unwrap_or((inner, ""));
        out.push(Head { quantifier: q, names: names.trim(), over: over.trim(), whole: &rest[..=end] });
        rest = rest[end + 1..].trim();
    }
    (!out.is_empty()).then_some((out, rest))
}

/// 中身の所属 $u+v\in\ker A$ を $A(u+v)=0$ に（論理のつなぎで分けた文ごと）
fn members(text: &str, all: &[(char, usize, usize)]) -> String {
    let mut out = String::new();
    let mut from = 0;
    let ends = outside(text, |c| matches!(c, '∧' | '∨' | '⇒' | '⇔')).into_iter().map(|(k, c)| (k, c.len_utf8())).chain([(text.len(), 0)]);
    for (k, long) in ends {
        let atom = &text[from..k];
        let read = || {
            let [(at, sign)] = outside(atom, |c| matches!(c, '∈' | '∉' | '=' | '≠'))[..] else { return None };
            let (a, _) = operator(atom[at + sign.len_utf8()..].trim().strip_prefix("@ker").filter(|r| r.starts_with([' ', '(']))?, all)?;
            Some(format!("{a}({}){}0", atom[..at].trim(), match sign { '∈' => '=', '∉' => '≠', _ => return None }))
        };
        out += &read().unwrap_or_else(|| atom.to_string());
        out += &text[k..k + long];
        from = k + long;
    }
    out
}

fn rewritten(line: &str, all: &[(char, usize, usize)]) -> Option<String> {
    if !line.contains("∈@ker") && !line.contains("∈ @ker") && !line.contains("∈Im") {
        return None;
    }
    let (heads, body) = heads(line)?;
    let mut used: Vec<char> = line.chars().collect();
    // 後ろの量化から組み立てる。同じ種類が続く間は、条件を 1 つにまとめて頭の外に出さない
    let mut now = members(body, all);
    let mut conditions: Vec<String> = Vec::new();
    let mut front = String::new();
    let mut hit = false;
    let close = |now: &str, conditions: &mut Vec<String>, q: &str| {
        if conditions.is_empty() {
            return now.to_string();
        }
        let all = std::mem::take(conditions).join("∧");
        if q == HEADS[0] { format!("({all}⇒({now}))") } else { format!("{all}∧({now})") }
    };
    for (k, h) in heads.iter().enumerate().rev() {
        let last = heads.get(k + 1).map(|n| n.quantifier);
        if last.is_some_and(|q| q != h.quantifier) {
            now = format!("{front}{}", close(&now, &mut conditions, last.unwrap_or_default()));
            front.clear();
        }
        let whole = |n: usize| if n == 1 { "ℝ".to_string() } else { vec!["[-∞,∞]"; n].join("×") };
        let single = h.names.chars().next().filter(|c| h.names.chars().count() == 1 && c.is_ascii_lowercase());
        let kernel = h.over.strip_prefix("@ker").filter(|r| r.starts_with([' ', '(']));
        let image = h.over.strip_prefix("Im").filter(|r| r.starts_with([' ', '(']));
        if let (Some((a, n)), Some(v)) = (kernel.and_then(|r| operator(r, all)), single) {
            conditions.insert(0, format!("{a}{v}=0"));
            front = format!("{}{v}∈{}) {front}", h.quantifier, whole(n));
            hit = true;
        } else if let (Some((a, n)), Some(y)) = (image.and_then(|r| operator(r, all)), single) {
            let x = FRESH.into_iter().find(|c| !used.contains(c))?;
            used.push(x);
            let value = format!("({a}{x})");
            now = put(&now, y, &value, all)?;
            conditions = conditions.iter().map(|c| put(c, y, &value, all)).collect::<Option<_>>()?;
            front = format!("{}{x}∈{}) {front}", h.quantifier, whole(n));
            hit = true;
        } else {
            front = format!("{} {front}", h.whole);
        }
    }
    let first = heads.first()?.quantifier;
    hit.then(|| format!("{front}{}", close(&now, &mut conditions, first)))
}

/// 返すのは、書き直した一覧（変わらなければ None）
pub(crate) fn open(src: &str, rows: &mut [String]) -> Option<String> {
    let ours = |t: &str| t.contains("@ker") || t.contains("Im");
    if !ours(src) && !rows.iter().any(|r| ours(r)) {
        return None;
    }
    let all = matrices(src);
    let declared = maps(src);
    if all.is_empty() && declared.is_empty() {
        return None;
    }
    let rewritten = |l: &str| mapped(l, &declared).or_else(|| rewritten(l, &all));
    for r in rows.iter_mut() {
        if let Some(t) = rewritten(r) {
            *r = t;
        }
    }
    let mut changed = false;
    let lines: Vec<String> = src.lines().map(|l| rewritten(l).inspect(|_| changed = true).unwrap_or_else(|| l.to_string())).collect();
    changed.then(|| lines.join("\n"))
}
