//! 点を書かずに条件だけを書いた集合 $\{f=0\}$・$\{\lvert f\rvert\le0.3\}$・$\{f=0,\ g>0\}$ に、点と引数を補う。
//!
//! - 引数を書いていない関数 $f(x,y)=\dots$ があれば、点は $f$ の引数の組: `⦃(x,y)∣f(x,y)=0⦄`。引数の個数の違う関数が混ざれば、そのまま（今までの誤りの文）
//! - 引数が $z$・$w$ の 1 つなら複素数の点: `⦃z∣(z∈ℂ)∧(abs(f(z))<=0.3)⦄`
//! - 関数が無く、座標の文字だけなら、行の全部の集合で使った座標の組

use super::{Read, Sheet};
use crate::generic::Scan;
use crate::parser::Tok;
use crate::views::set_of_sets::{matching, name_of, outside, split};
use crate::views::written;

/// 条件だけの波括弧の、中身の（始め, 終わり）
fn conditions(line: &str) -> Vec<(usize, usize)> {
    let sign = |c: char| matches!(c, '=' | '<' | '>' | '≠' | '≤' | '≥');
    line.match_indices('⦃')
        .filter_map(|(k, open)| {
            let from = k + open.len();
            let to = k + matching(&line[k..])?;
            let inner = &line[from..to];
            // 並びの要素が全部、条件（点の並び・要素の並びでない）
            let all = split(inner, |c| matches!(c, ',' | '∧' | '∨')).into_iter().all(|p| !outside(crate::views::set_of_sets::bare(p), sign).is_empty());
            (all && outside(inner, |c| matches!(c, '∣' | '∈' | ':' | '…')).is_empty()).then_some((from, to))
        })
        .collect()
}

/// 引数を書いていない関数に引数を付けた文と、点の文字
fn applied(inner: &str, sheet: &Sheet, letters: &mut Option<Vec<String>>) -> Option<String> {
    let s = Scan::new(inner)?;
    let (mut out, mut from) = (String::new(), 0);
    for k in 0..s.len_tokens() {
        let Some(Tok::Var(n)) = s.tok(k) else { continue };
        let Some((args, _)) = sheet.functions().get(n) else { continue };
        let next = s.after_primes(k);
        // 引数を書いてあれば、そのまま（文字は、その引数の中のもの）
        if s.tok(next) == Some(&Tok::LParen) {
            continue;
        }
        let own = letters.get_or_insert_with(|| args.clone());
        if own.len() != args.len() || args.is_empty() {
            return None;
        }
        out.push_str(&s.chars(from, s.end(next - 1)));
        out.push_str(&format!("({})", own.iter().map(|a| written(a)).collect::<Vec<_>>().join(",")));
        from = s.end(next - 1);
    }
    out.push_str(&s.chars(from, s.len()));
    Some(out)
}

/// グラフの行 $y=\dots$・$z=\dots$・$F(x)=\dots$ の、外で動く文字
fn moving(line: &str) -> Vec<String> {
    let Some((head, _)) = line.split_once('=') else { return Vec::new() };
    match head.trim() {
        "y" => vec!["x".into()],
        "z" => vec!["x".into(), "y".into()],
        h => h.strip_suffix(')').and_then(|h| h.split_once('(')).filter(|(n, _)| name_of(n).is_some()).map_or(Vec::new(), |(_, a)| split(a, |c| c == ',').into_iter().filter_map(name_of).collect()),
    }
}

pub(super) fn read(line: &str, sheet: &Sheet, notes: &mut Vec<String>) -> Read {
    let found = conditions(line);
    if found.is_empty() {
        return Ok(None);
    }
    let mut letters: Option<Vec<String>> = None;
    let mut texts = Vec::new();
    // 後ろの集合の関数から点の文字が決まることもあるので、2 回
    for _ in 0..2 {
        texts = match found.iter().map(|(a, b)| applied(&line[*a..*b], sheet, &mut letters)).collect::<Option<Vec<_>>>() { Some(t) => t, None => return Ok(None) };
    }
    let names: Vec<String> = found.iter().zip(&texts).filter_map(|(_, t)| Scan::new(t)).flat_map(|s| s.names()).collect();
    let letters = letters.unwrap_or_else(|| {
        let used = |c: &str| names.iter().any(|n| n == c) || line.contains(&format!(",{c})∣")) || line.contains(&format!(",{c},")) && line.contains('∣');
        let n = if used("z") { 3 } else if used("y") { 2 } else { 1 };
        ["x", "y", "z"][..n].iter().map(|c| c.to_string()).collect()
    });
    // y = μ({f > x}) の x は、外で動く文字。点の文字を x にすると f(x) > x になってしまうので、読まない
    let outer = moving(line);
    if found.iter().any(|(a, b)| Scan::new(&line[*a..*b]).is_some_and(|s| s.names().iter().any(|n| outer.contains(n) && letters.contains(n)))) {
        return Ok(None);
    }
    // 条件が点の文字を 1 つも使わない集合・スライダーと同じ名前は、読まない
    if letters.iter().any(|l| sheet.params.contains_key(l)) || texts.iter().any(|t| !Scan::new(t).is_some_and(|s| s.names().iter().any(|n| letters.contains(n)))) {
        return Ok(None);
    }
    let shown: Vec<String> = letters.iter().map(|l| written(l)).collect();
    let complex = letters.len() == 1 && matches!(letters[0].as_str(), "z" | "w" | "zeta");
    let point = if shown.len() == 1 { shown[0].clone() } else { format!("({})", shown.join(",")) };
    let mut out = line.to_string();
    for ((a, b), t) in found.iter().zip(&texts).rev() {
        out.replace_range(*a..*b, &if complex { format!("{point}∣({point}∈ℂ)∧({t})") } else { format!("{point}∣{t}") });
    }
    let screen = letters.iter().map(|l| crate::expand::screen_name(l)).collect::<Vec<_>>();
    let face = if screen.len() == 1 { screen[0].clone() } else { format!("({})", screen.join(", ")) };
    notes.push(format!("点を書いていない集合は、条件を満たす{} {face} の全体と読みました", if complex { "複素数" } else if screen.len() == 1 { "実数" } else { "点" }));
    Ok(Some(out))
}
