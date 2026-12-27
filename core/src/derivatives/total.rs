//! 常微分の記号 $\frac d{dx}$ を、$y$ の入った式に掛けた行 $\frac d{dx}(y^2)$（文書 44）。前は、$y$ を座標と読んで黙って 0 にした。
//!
//! 画面は、$\partial$ でない微分で中身に $x$ 以外の座標の文字があるとき、`@diff( x) (y^(2))` と空白の印を付けて渡す（$\frac{\partial}{\partial x}$ は印なし。
//! 空白は、ほかの読み手には無いのと同じ）。
//!
//! | 行 | 読み |
//! |---|---|
//! | ほかの行に $y=x^3$ | $y$ に $x^3$ を入れて微分する |
//! | $y(x)$・$y'$・$\frac{dy}{dx}$ が行にある、ほかの行に $y=y(x)$ | $y$ は $x$ の関数。式を決めずに $2y(x)y'(x)$ と計算する。どの関数でも成り立つとは限らない等式は、微分方程式 |
//! | どれも無い | $y$ は $x$ に関係しない文字。そう読んだことを注に書く |

use std::collections::BTreeSet;

use super::formula;
use crate::generic::dependent::letter as dependent_letter;
use crate::textbook::{Read, Sheet};

/// 印
const MARK: &str = "@diff( ";

/// 印の付いた微分 1 つ: 始まり・変数・階数・中身の範囲（字の番号）
struct Mark {
    from: usize,
    by: char,
    order: usize,
    body: (usize, usize),
}

fn marks(chars: &[char]) -> Vec<Mark> {
    let head: Vec<char> = MARK.chars().collect();
    let mut out = Vec::new();
    for from in 0..chars.len() {
        if !chars[from..].starts_with(&head) {
            continue;
        }
        let Some(close) = crate::views::matching(chars, from + 5) else { continue };
        let inner: String = chars[from + 6..close].iter().collect();
        let (by, order) = inner.split_once(',').map_or((inner.trim(), Some(1)), |(b, n)| (b.trim(), n.trim().parse().ok()));
        let (Some(by), Some(order), true) = (by.chars().next(), order, by.chars().count() == 1) else { continue };
        let start = (close + 1..chars.len()).find(|k| chars[*k] != ' ').unwrap_or(chars.len());
        // 中身は、同じ深さの + − = などまでの積（解析器と同じ）
        let (mut depth, mut end) = (0i32, chars.len());
        for (k, c) in chars.iter().enumerate().skip(start) {
            match c {
                '(' | '[' | '⟦' => depth += 1,
                ')' | ']' | '⟧' if depth == 0 => { end = k; break; }
                ')' | ']' | '⟧' => depth -= 1,
                '+' | '-' | '=' | '<' | '>' | '≤' | '≥' | '≠' | ',' | ';' | '⇔' | '⇒' | '∧' | '∨' if depth == 0 && k > start => { end = k; break; }
                _ => {}
            }
        }
        out.push(Mark { from, by, order, body: (start, end) });
    }
    out
}

fn plain(line: &str) -> String {
    line.replace(MARK, "@diff(")
}

/// 文字 `c` を `put` に。`c'` は `prime(階数)` に、`c(v)` は 1 つの呼び出しとして読む
fn replaced(chars: &[char], c: char, v: char, put: &str, prime: &dyn Fn(usize) -> String) -> String {
    let (mut out, mut k) = (String::new(), 0);
    while k < chars.len() {
        if chars[k] != c || !dependent_letter(chars, k) {
            out.push(chars[k]);
            k += 1;
            continue;
        }
        let order = chars[k + 1..].iter().take_while(|p| **p == '\'').count();
        k += 1 + order;
        if chars[k..].starts_with(&['(', v, ')']) {
            k += 3;
        } else if chars.get(k) == Some(&'(') && order > 0 {
            // y'(0) は、点での値
            out.push(c);
            out.extend(std::iter::repeat_n('\'', order));
            continue;
        }
        out.push_str(&if order == 0 { put.to_string() } else { prime(order) });
    }
    out
}

/// ほかの行の `y=x^3` の右辺
fn formula_of(sheet: &Sheet, c: char, v: char) -> Option<String> {
    sheet.others.iter().rev().find_map(|l| {
        let (l, r) = l.split_once('=')?;
        let r = r.trim();
        if l.trim() != c.to_string() || r.contains(|x| "=<>≤≥≠∈⦃[;,'∼⇔⇒∧∨¬∣@".contains(x)) {
            return None;
        }
        let chars: Vec<char> = r.chars().collect();
        let uses = |x: char| (0..chars.len()).any(|k| chars[k] == x && dependent_letter(&chars, k));
        (uses(v) && !["x", "y", "z", "t"].iter().any(|o| !o.starts_with(v) && uses(o.chars().next().unwrap_or('x')))).then(|| r.to_string())
    })
}

/// 行か、ほかの行が、`c` を `v` の関数と書いているか
fn declared(sheet: &Sheet, chars: &[char], line: &str, c: char, v: char) -> bool {
    let call = format!("{c}({v})");
    let told = sheet.others.iter().any(|l| l.replace(' ', "") == format!("{c}={call}"));
    let primed = (0..chars.len()).any(|k| chars[k] == c && dependent_letter(chars, k) && chars.get(k + 1) == Some(&'\''));
    let bare = line.replace(' ', "");
    let ratio = [format!("@diff({v}){c}"), format!("@diff({v})({c})")].iter().any(|w| {
        bare.match_indices(w.as_str()).any(|(k, _)| !bare[k + w.len()..].starts_with(|n: char| n.is_alphanumeric() || matches!(n, '^' | '\'')))
    });
    told || primed || ratio || bare.contains(&call)
}

/// 決めた $x(t)$・$y(t)$・$z(t)$ の呼び出しを、その式に（座標と同じ名前の関数は、名前で呼べないため）
fn inlined(line: &str, sheet: &Sheet) -> String {
    use crate::parser::Tok;
    let Some(s) = crate::generic::Scan::new(line) else { return line.into() };
    let (mut out, mut from) = (String::new(), 0);
    for k in 0..s.len_tokens() {
        let Some(Tok::Var(c)) = s.tok(k).filter(|c| matches!(c, Tok::Var(c) if matches!(c.as_str(), "x" | "y" | "z")) && s.start(k) >= from) else { continue };
        let Some((letters, body)) = super::function(sheet, c).filter(|f| f.0.len() == 1 && s.tok(k + 1) == Some(&Tok::LParen)) else { continue };
        let Some(end) = s.close(k + 1) else { continue };
        let arg = inlined(&s.arguments(k + 1, end).join(","), sheet);
        out.push_str(&s.chars(from, s.start(k)));
        let Some(b) = crate::generic::Scan::new(&body) else { return line.into() };
        let (mut put, mut at) = (String::new(), 0);
        for j in b.uses(&letters[0]).collect::<Vec<_>>() {
            put.push_str(&b.chars(at, b.start(j)));
            put.push_str(&format!("({arg})"));
            at = b.end(j);
        }
        out.push_str(&format!("({}{})", put, b.chars(at, b.len())));
        from = s.end(end);
    }
    out + &s.chars(from, s.len())
}

pub(super) fn read(line: &str, sheet: &Sheet, notes: &mut Vec<String>) -> Read {
    if !line.contains(MARK) {
        return Ok(None);
    }
    let chars: Vec<char> = line.chars().collect();
    let found = marks(&chars);
    let Some(v) = found.first().map(|m| m.by).filter(|v| found.iter().all(|m| m.by == *v)) else { return Ok(Some(plain(line))) };
    // d/dt (x,y) = … は、x・y を決める連立の微分方程式
    if v == 't' && crate::views::matrix_values::is_flow(&plain(line)) && !['x', 'y', 'z'].iter().any(|c| super::function(sheet, &c.to_string()).is_some()) {
        return Ok(Some(plain(line)));
    }
    // 変数によって変わるかもしれない座標の文字
    let candidates: &[char] = match v {
        'x' => &['y', 'z'],
        'y' => &['x', 'z'],
        't' => &['x', 'y', 'z'],
        _ => &[],
    };
    // x(t)=t^3 と決めた行があれば、その式で（決まっていない関数ではない）
    let known = |c: char| super::function(sheet, &c.to_string()).is_some_and(|f| f.0.len() == 1);
    let written = |c: char| chars.windows(2).any(|w| w[0] == c && w[1] == '(') && !line.contains(&format!("{c}'"));
    let inside = |c: char| found.iter().any(|m| (m.body.0..m.body.1).any(|k| chars[k] == c && dependent_letter(&chars, k)));
    let moving: Vec<char> = candidates.iter().copied().filter(|c| inside(*c) && !sheet.params.contains_key(&c.to_string()) && !(known(*c) && written(*c))).collect();
    // 決めた x(t) だけの等式は、式のまま両辺を比べる
    if moving.is_empty() && line.matches('=').count() == 1 && candidates.iter().any(|c| known(*c) && written(*c)) && !line.contains(|c| "∈⦃⇔⇒∧∨¬∀∃".contains(c)) {
        return formula::row(&inlined(&plain(line), sheet), BTreeSet::new(), sheet, "式のまま計算すると", notes).map(Some);
    }
    if moving.is_empty() || line.contains(|c| "∈⦃⇔⇒∧∨¬∀∃".contains(c)) {
        return Ok(Some(plain(line)));
    }
    let list = |v: &[char]| v.iter().map(char::to_string).collect::<Vec<_>>().join("・");
    // z = d/dx(…)・y = d/dx(…) は、導関数のグラフ（真偽の文でない）
    let graph = line.split_once('=').filter(|(l, r)| matches!(l.trim(), "x" | "y" | "z") && !r.contains('='));
    if let Some((left, right)) = graph {
        let own = left.trim().chars().next().unwrap_or(' ');
        let known: Option<Vec<(char, String)>> = moving.iter().map(|c| formula_of(sheet, *c, v).map(|g| (*c, g))).collect();
        return Ok(Some(match known.filter(|k| k.iter().all(|(c, _)| *c != own)) {
            Some(known) => {
                let mut text = right.to_string();
                for (c, g) in &known {
                    let now: Vec<char> = text.chars().collect();
                    text = replaced(&now, *c, v, &format!("({g})"), &|n| format!("(@diff({v},{n}) ({g}))"));
                    notes.push(format!("{c} には、ほかの行の {c} の式を入れて微分しました"));
                }
                plain(&format!("{left}={text}"))
            }
            None => {
                notes.push(format!("{} は {v} に関係しない文字と読みました（{v} で微分すると 0）", list(&moving)));
                plain(line)
            }
        }));
    }
    let equality = line.contains('=');
    let functions: Vec<char> = moving.iter().copied().filter(|c| declared(sheet, &chars, line, *c, v)).collect();
    if functions.len() == moving.len() {
        let mut text = line.to_string();
        for c in &functions {
            let now: Vec<char> = text.chars().collect();
            text = replaced(&now, *c, v, &format!("{c}({v})"), &|n| format!("{c}{}({v})", "'".repeat(n)));
        }
        let opaque: BTreeSet<String> = functions.iter().map(char::to_string).collect();
        let mut own = Vec::new();
        let answer = formula::row(&plain(&text), opaque, sheet, "式のまま計算すると", &mut own);
        let sure = answer.as_deref().ok().and_then(super::answered).is_some_and(|a| !equality || a.kind.starts_with("成り立つ（真）"));
        if let (Ok(t), true) = (&answer, sure) {
            notes.push(format!("{} は {v} の関数と読みました（{v} で微分すると {}）", list(&functions), functions.iter().map(|c| format!("{c}′")).collect::<Vec<_>>().join("・")));
            notes.extend(own);
            return Ok(Some(t.clone()));
        }
        // 解いた式がほかの行にあれば、それで確かめる
        if functions.iter().any(|c| formula_of(sheet, *c, v).is_none()) {
            // y を決める等式: 微分方程式
            if let ([c], 'x', true) = (functions.as_slice(), v, *functions.first().unwrap_or(&' ') == 'y' && equality && found.iter().all(|m| m.order == 1)) {
                let mut out = String::new();
                let mut at = 0;
                for m in &found {
                    let h: String = chars[m.body.0..m.body.1].iter().collect::<String>().replace(&format!("{c}({v})"), &c.to_string());
                    out.extend(&chars[at..m.from]);
                    out.push_str(&format!("((@diff({v}) ({h}))+(@diff({c}) ({h}))*{c}')"));
                    at = m.body.1;
                }
                out.extend(&chars[at..]);
                notes.push(format!("{c} は {v} の関数と読みました。どの関数でも成り立つ等式ではないので、{c} を決める微分方程式です"));
                return Ok(Some(out.replace(&format!("{c}({v})"), &c.to_string())));
            }
            return answer.map(Some);
        }
    }
    let known: Vec<Option<String>> = moving.iter().map(|c| formula_of(sheet, *c, v)).collect();
    if let Some(known) = known.into_iter().collect::<Option<Vec<String>>>() {
        let mut text = line.to_string();
        for (c, g) in moving.iter().zip(&known) {
            let now: Vec<char> = text.chars().collect();
            text = replaced(&now, *c, v, &format!("({g})"), &|n| format!("(@diff({v},{n}) ({g}))"));
            notes.push(format!("{c} には、ほかの行の {c} の式を入れて微分しました"));
        }
        let text = plain(&text);
        return if equality { formula::row(&text, BTreeSet::new(), sheet, "式のまま計算すると", notes).map(Some) } else { Ok(Some(text)) };
    }
    notes.push(format!(
        "{0} は {v} に関係しない文字と読みました（{v} で微分すると 0）。{0} が {v} の関数なら、{1} と書くか、{2} の行を足してください",
        list(&moving),
        moving.iter().map(|c| format!("{c}({v})")).collect::<Vec<_>>().join("・"),
        moving.iter().map(|c| format!("{c} = {c}({v})")).collect::<Vec<_>>().join("・"),
    ));
    Ok(Some(plain(line)))
}
