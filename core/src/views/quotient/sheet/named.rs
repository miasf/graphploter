//! 商でない所の写像の宣言（$\varphi:\mathbb R\to(-1,1),\ \varphi(x)=\tanh x$・$f:\mathbb R\to\mathbb C,\ f(t)=e^{2\pi it}$）の、値 $\varphi(\frac13)$。
//!
//! 宣言の行は、グラフの集合（`@arrow {phi}=⦃(x,y)∣…∧(y=…)⦄`）か写像の空間の行（`@spacemap(f;ℝ;ℂ;t;…)`）になる。英字 1 字の `@arrow` と、
//! 組を取る `@spacemap` の値は、今までの道が読む。残り（ギリシャ文字の名前・数 1 つを取る `@spacemap`）は、名前が関数と分からず、
//! $f(0)=1$ の f をスライダーのように読んで「偽」と答えていた。値を使う行にだけ、関数の定義 `f(t)=…` として渡す

use super::{matching, plain_name, split, Page};

/// 座標の名前と同じギリシャ文字は、集合の名前にならないので、別の字形の名前で
const SHAPES: [(&str, &str); 3] = [("{phi}", "{varphi}"), ("{rho}", "{varrho}"), ("{theta}", "{vartheta}")];

pub(super) fn maybe(line: &str) -> bool {
    line.starts_with("@arrow {") || line.starts_with("@spacemap(")
}

/// 宣言の行そのもの `@arrow {phi}=…`
pub(super) fn renamed(line: &str) -> Option<String> {
    let rest = line.strip_prefix("@arrow ")?.trim_start();
    SHAPES.iter().find_map(|(a, b)| rest.strip_prefix(a).filter(|r| r.trim_start().starts_with('=')).map(|r| format!("@arrow {b}{r}")))
}

/// 宣言の行の、名前・引数・値の式
fn read(line: &str) -> Option<(String, String, String)> {
    let word = |t: &str| !t.is_empty() && t.chars().all(|c| c.is_alphanumeric() || c == '_');
    let (name, var, body) = if let Some(inner) = line.strip_prefix("@spacemap(").and_then(|t| t.strip_suffix(')')) {
        let parts = split(inner, |c| c == ';');
        let [name, from, _, var, body] = parts.as_slice() else { return None };
        if !matches!(from.trim(), "ℝ" | "ℂ") {
            return None;
        }
        (plain_name(name), plain_name(var), body.trim().to_string())
    } else {
        let (name, set) = line.strip_prefix("@arrow ")?.split_once('=')?;
        let name = plain_name(name);
        // 英字 1 字の名前は、今までの道
        if name.chars().count() < 2 {
            return None;
        }
        let inner = crate::views::set_of_sets::braced(set.trim())?;
        let (point, cond) = inner.split_once('∣')?;
        let (var, value) = point.trim().strip_prefix('(')?.strip_suffix(')')?.split_once(',')?;
        let rest = cond.trim();
        let end = matching(rest).filter(|_| rest.starts_with('('))?;
        let last = rest[end + 1..].trim().strip_prefix('∧')?.trim();
        let whole = matching(last).filter(|e| last.starts_with('(') && e + 1 == last.len())?;
        let body = last[1..whole].trim().strip_prefix(value.trim())?.trim_start().strip_prefix('=')?;
        (name, plain_name(var), body.trim().to_string())
    };
    (word(&name) && word(&var) && !body.is_empty()).then_some((name, var, body))
}

/// 行が `name(数)` の形で値を使い、ほかの使い方をしていないか
fn asks(row: &str, name: &str, page: &Page) -> bool {
    let (mut from, mut found) = (0, false);
    while let Some(k) = row[from..].find(name).map(|k| k + from) {
        from = k + name.len();
        let edge = |c: Option<char>| c.is_some_and(|c| c.is_alphanumeric() || "_@".contains(c));
        let rest = &row[from..];
        if edge(row[..k].trim_end_matches('{').chars().next_back()) || edge(rest.chars().next()) {
            continue;
        }
        let rest = rest.trim_start_matches('}').trim_start();
        let Some(end) = matching(rest).filter(|_| rest.starts_with('(')) else { return false };
        // ∀x φ(x)… の文字の入った値は、ここでは読まない
        let number = crate::parser::tokenize(&rest[1..end]).is_ok_and(|t| t.iter().all(|t| if let crate::parser::Tok::Var(v) = &t.tok { page.params.contains_key(v) } else { true }));
        if !number {
            return false;
        }
        found = true;
    }
    found
}

/// 値を使う行に渡す、（宣言の行, 関数の定義）の並び
pub(super) fn values(page: &Page, rows: &[String]) -> Vec<(String, String)> {
    let maps: Vec<(&String, (String, String, String))> = page.lines.iter().filter_map(|l| read(l).map(|m| (l, m))).collect();
    if maps.is_empty() || rows.iter().any(|r| r.starts_with('@') && !r.starts_with("@forall") && !r.starts_with("@exists")) {
        return Vec::new();
    }
    let one = |n: &str| maps.iter().filter(|m| m.1 .0 == n).count() == 1;
    maps.iter()
        .filter(|(_, (n, ..))| one(n) && rows.iter().any(|r| asks(r, n, page)))
        .map(|(l, (n, v, b))| ((*l).clone(), format!("{}({v})={b}", if n.chars().count() > 1 { format!("{{{n}}}") } else { n.clone() })))
        .collect()
}
