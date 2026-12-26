//! 引数と同じ文字を使う値の定義 $a=(2,b,1)$ を、関数の定義 $m(b)=\max_{x\in D}a^\top x$ の右辺で使うと、$a$ の中の $b$ は $m$ の引数。
//! `a` の右辺をその場に入れて、$m(3)$ が $b=3$ の値になるようにする（前は、$b$ のスライダーの値のままだった。スライダーが無ければ誤り）。
//!
//! 座標と媒介変数（x, y, z, w, t, u, v）は、値の定義がそのまま関数・曲線になるので、今までの読みのまま。
//! 右辺の文字が、使う側で別の意味に縛られている（$\sum_c$・$x\in D$）ときも触らない

use super::{fills, Read, Sheet};
use crate::generic::body::written;
use crate::generic::Scan;
use crate::parser::Tok;
use crate::views::set_of_sets::{matching, name_of, outside, split};

/// 定義をたどる深さ
const DEEP: usize = 8;

/// 値の定義 `a = 右辺` の右辺（後ろの所属 `∈ℝ^(n)` は落とす）。同じ名前の定義が 2 つあれば None
fn value(name: &str, sheet: &Sheet) -> Option<String> {
    let of = |line: &str| {
        let (at, _) = *outside(line, |c| c == '=').first()?;
        (name_of(line[..at].trim())? == name).then(|| line[at + 1..].trim().to_string())
    };
    let mut found: Vec<(String, &String)> = sheet.lines.iter().filter_map(|l| Some((of(l)?, l))).collect();
    found.dedup_by(|a, b| a.0 == b.0);
    let [(_, line)] = found.as_slice() else { return None };
    // … と 𝟏 は、成分の数の分かる元の行で並べてから
    let whole = fills::read(line, sheet, &mut Vec::new()).ok()?.unwrap_or_else(|| line.to_string());
    let right = of(&whole)?;
    let right = match outside(&right, |c| "∈=<>≤≥≠∧∨⇒⇔∣".contains(c)).as_slice() {
        [] => right,
        [(k, '∈')] => right[..*k].trim().to_string(),
        _ => return None,
    };
    (!right.is_empty() && !right.contains('⦃') && split(&right, |c| c == ',').len() == 1).then_some(right)
}

/// 右辺 `text` が、たどった先の定義まで含めて、文字 `v` を自由に使うか
fn reaches(text: &str, v: &str, sheet: &Sheet, depth: usize) -> bool {
    let Some(s) = Scan::new(text) else { return false };
    let bound = s.bound(&|_| false);
    if bound.contains(v) {
        return false;
    }
    s.names().iter().any(|n| n == v || depth < DEEP && !bound.contains(n) && value(n, sheet).is_some_and(|r| reaches(&r, v, sheet, depth + 1)))
}

pub(super) fn read(line: &str, sheet: &Sheet, notes: &mut Vec<String>) -> Read {
    Ok(captured(line, sheet, notes))
}

fn captured(line: &str, sheet: &Sheet, notes: &mut Vec<String>) -> Option<String> {
    let (at, _) = *outside(line, |c| c == '=').first()?;
    let (left, right) = (line[..at].trim(), line[at + 1..].trim());
    let open = left.find('(')?;
    if left[..open].ends_with(['_', '^']) || matching(&left[open..]) != Some(left.len() - open - 1) {
        return None;
    }
    let head = name_of(&left[..open])?;
    let params: Vec<String> = split(&left[open + 1..left.len() - 1], |c| c == ',').into_iter().map(name_of).collect::<Option<_>>()?;
    let watched: Vec<&String> = params.iter().filter(|p| !matches!(p.as_str(), "x" | "y" | "z" | "w" | "t" | "u" | "v")).collect();
    if watched.is_empty() {
        return None;
    }
    let (mut now, mut used) = (right.to_string(), Vec::<(String, Vec<&String>)>::new());
    for _ in 0..DEEP {
        let s = Scan::new(&now)?;
        let bound = s.bound(&|_| false);
        let found = s.names().into_iter().filter(|n| *n != head && !params.contains(n) && !bound.contains(n)).find_map(|n| {
            let r = value(&n, sheet)?;
            let inside: Vec<&String> = watched.iter().copied().filter(|p| reaches(&r, p, sheet, 0)).collect();
            // 右辺の文字が、使う側では別のものを動く
            let clash = Scan::new(&r)?.names().iter().any(|m| bound.contains(m));
            (!inside.is_empty() && !clash).then_some((n, r, inside))
        });
        let Some((name, r, inside)) = found else { break };
        let text = if r.starts_with('(') && matching(&r) == Some(r.len() - 1) { r } else { format!("({r})") };
        let (mut out, mut from) = (String::new(), 0);
        for k in 0..s.len_tokens() {
            if matches!(s.tok(k), Some(Tok::Var(v)) if *v == name) {
                out += &s.chars(from, s.start(k));
                out += &text;
                from = s.end(k);
            }
        }
        now = out + &s.chars(from, s.len());
        used.push((name, inside));
    }
    if used.is_empty() {
        return None;
    }
    for (name, inside) in &used {
        let list = inside.iter().map(|p| crate::expand::screen_name(p)).collect::<Vec<_>>().join(", ");
        notes.push(format!("{} の中の {list} は、{} の引数の {list} と読みました", crate::expand::screen_name(name), crate::expand::screen_name(&head)));
    }
    let new = format!("{left}={now}");
    super::depends(&new, used.into_iter().map(|u| written(&u.0)).collect());
    Some(new)
}
