//! 2 つの複素数の経路の直積の上の積分 $\iint_D\lvert dz\rvert\,\lvert dw\rvert$・$\iint_D\frac{dz\,dw}{zw}$ を、経路ごとの 1 重の積分の入れ子に直す。
//!
//! 範囲の書き方:
//! - 別の行の $D=\{(z,w)\mid\lvert z\rvert=1,\lvert w\rvert=2\}$（条件は、どれも片方の文字だけ）
//! - $D=C_1\times C_2$（それぞれ、名前の経路か $\{z\mid\lvert z\rvert=1\}$）と、積分の下にじかに書いた $C_1\times C_2$
//!
//! 条件をじかに書いた $\iint_{\lvert z\rvert=1,\lvert w\rvert=2}$ は、画面が入れ子にして送る。

use super::{Read, Sheet};
use crate::views::set_of_sets::{bare, braced, matching, name_of, split};

/// 積分の文字ごとの、`@intset` の範囲の文
type Pair = [String; 2];

/// 式 `text` の文字 `from` を `to` に
fn renamed(text: &str, from: &str, to: &str) -> String {
    let word = |c: char| c.is_alphanumeric() || c == '_';
    let mut out = String::new();
    let mut run = String::new();
    let put = |run: &mut String, out: &mut String| {
        // 並べて書いた文字は 1 つずつ（関数の名前は 2 文字以上の英字）
        out.push_str(if run == from { to } else { run });
        run.clear();
    };
    for c in text.chars() {
        if word(c) {
            run.push(c);
        } else {
            put(&mut run, &mut out);
            out.push(c);
        }
    }
    put(&mut run, &mut out);
    out
}

fn uses(text: &str, letter: &str) -> bool {
    crate::parser::tokenize(text).is_ok_and(|v| v.iter().any(|t| matches!(&t.tok, crate::parser::Tok::Var(n) if n == letter)))
}

/// 1 つの経路: 名前か、`{z | 条件}`
fn curve(part: &str, letter: &str) -> Option<String> {
    let t = bare(part);
    if let Some(inner) = braced(t) {
        let [own, conds] = split(inner, |c| c == '∣')[..] else { return None };
        let own = name_of(own.split('∈').next()?)?;
        return Some(format!("({letter}),{}", renamed(conds.trim(), &own, letter)));
    }
    name_of(t).map(|_| t.to_string())
}

/// 集合の文を、2 つの経路に
fn pair(set: &str, letters: &[String; 2]) -> Option<Pair> {
    let t = bare(set);
    if let [a, b] = split(t, |c| c == '×')[..] {
        return Some([curve(a, &letters[0])?, curve(b, &letters[1])?]);
    }
    let [point, conds] = split(braced(t)?, |c| c == '∣')[..] else { return None };
    let point = bare(point.split('∈').next()?);
    let point = point.strip_prefix('(').filter(|_| matching(point) == Some(point.len() - 1)).map(|p| &p[..p.len() - 1])?;
    let [a, b] = split(point, |c| c == ',')[..] else { return None };
    let own = [name_of(a)?, name_of(b)?];
    // 同じ 2 つの文字なら名前で、違う文字なら並びの順で対応させる
    let at = |k: usize| own.iter().position(|n| *n == letters[k]).filter(|_| own.contains(&letters[1 - k])).unwrap_or(k);
    let mut out: [Vec<String>; 2] = Default::default();
    for c in split(conds, |c| c == ',' || c == '∧') {
        let c = bare(c);
        match (uses(c, &own[0]), uses(c, &own[1])) {
            (true, false) => out[0].push(c.to_string()),
            (false, true) => out[1].push(c.to_string()),
            _ => return None,
        }
    }
    if out.iter().any(|v| !v.iter().any(|c| c.contains('='))) {
        return None;
    }
    Some([0, 1].map(|k| format!("({}),{}", letters[k], renamed(&out[at(k)].join(","), &own[at(k)], &letters[k]))))
}

/// 積分の印 `{absd_z},{absd_w}` の、2 つの文字
fn letters(marks: &str) -> Option<([String; 2], &'static str)> {
    let parts: Vec<&str> = marks.split(',').map(str::trim).collect();
    let [a, b] = parts.as_slice() else { return None };
    for head in ["absd_", "d_"] {
        let of = |m: &str| m.strip_prefix('{')?.strip_suffix('}')?.strip_prefix(head).map(String::from);
        if let (Some(a), Some(b)) = (of(a), of(b)) {
            let complex = |n: &str| matches!(n, "z" | "w" | "zeta" | "xi");
            return (complex(&a) && complex(&b) && a != b).then_some(([a, b], head));
        }
    }
    None
}

pub(super) fn read(line: &str, sheet: &Sheet, _: &mut Vec<String>) -> Read {
    const HEAD: &str = "@intset";
    if !line.contains(HEAD) || !line.contains("d_z}") && !line.contains("d_w}") {
        return Ok(None);
    }
    for (at, _) in line.match_indices(HEAD) {
        let rest = &line[at + HEAD.len()..];
        let Some(close) = rest.starts_with('(').then(|| matching(rest)).flatten() else { continue };
        let [region, marks] = split(&rest[1..close], |c| c == ';')[..] else { continue };
        let Some((names, head)) = letters(marks) else { continue };
        let tail = &rest[close + 1..];
        let Some(end) = tail.starts_with('(').then(|| matching(tail)).flatten() else { continue };
        // D か、(x,y)∈D
        let region = region.trim();
        let region = region.strip_prefix("(x,y),(x,y)∈").unwrap_or(region).trim();
        let set = match name_of(region) {
            Some(n) => sheet.lines.iter().find_map(|l| l.split_once('=').filter(|(h, _)| name_of(h).as_deref() == Some(n.as_str())).map(|(_, r)| r.to_string())),
            None => Some(region.to_string()),
        };
        let Some(p) = set.as_deref().and_then(|s| pair(s, &names)) else {
            if head == "d_" {
                continue;
            }
            return Err(format!("∬ … |d{}||d{}| の範囲は、経路の直積にしてください（例: D = {{(z, w) | |z| = 1, |w| = 2}}・C × C）", names[0], names[1]));
        };
        let of = |n: &str| if n.len() > 1 { format!("{{{n}}}") } else { n.to_string() };
        let shown = [0, 1].map(|k| p[k].replacen(&format!("({})", names[k]), &format!("({})", of(&names[k])), 1));
        let body = &tail[1..end];
        return Ok(Some(format!(
            "{}@intset({}; {{{head}{}}})(@intset({}; {{{head}{}}})({body})){}",
            &line[..at], shown[0], names[0], shown[1], names[1], &tail[end + 1..]
        )));
    }
    Ok(None)
}
