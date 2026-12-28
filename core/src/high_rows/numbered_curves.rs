//! とびとびの座標との組 $(x,k)\in\mathbb R\times\mathbb Z$ の宣言の下で、組に入っていない座標も使う行 $y=x^2+k$: 番号 k ごとの曲線の族。
//!
//! 宣言は「k は整数」と言っているだけなので、族は $\{(x,y)\mid\exists k\in\mathbb Z,\ y=x^2+k\}$ と同じ点の集まり。教科書の書き方のその集合に直して、
//! 今までの道が描く。整数の文字が 2 つでも同じ。実数の文字が座標でなければ（$(t,n)\in\mathbb R\times\mathbb Z$）、横の座標にとる。

use crate::equation::coord_index;
use crate::eval::Params;
use crate::generic::{left_name, Scan};
use crate::parser::Tok;

pub(super) fn open(src: &str, rows: &mut [String], params: &Params) -> Option<String> {
    let whole = rows.first()?.trim().to_string();
    // 1 行に並べた `(x,k)∈ℝ×ℤ, y=x^(2)+k` は、宣言と等式に
    let parts = crate::views::split_args(&whole)?;
    let (row, own) = match parts.as_slice() {
        [a, b] if a.text.contains('∈') != b.text.contains('∈') => if a.text.contains('∈') { (b.text.clone(), Some(a.text.clone())) } else { (a.text.clone(), Some(b.text.clone())) },
        [_] => (whole.clone(), None),
        _ => return None,
    };
    // 不等式の族は、合わせると平面のほとんど全部になって番号が見えないので、今までどおり断る
    if !row.contains('=') || row.contains(['<', '>', '≤', '≥', '∈', '⦃', '⇒', '⇔', '∧', '∨', '¬', '∣', '@']) || !src.contains(['ℤ', 'ℕ', '⦃']) && own.is_none() {
        return None;
    }
    let s = Scan::new(&row)?;
    let names = s.names();
    let (reals, wholes) = match &own {
        Some(l) => declared(l, &names)?,
        None => src.lines().find_map(|l| declared(l, &names))?,
    };
    let decided = |v: &str| params.contains_key(v) || src.lines().any(|l| l.trim() != whole && left_name(l).as_deref() == Some(v));
    if reals.iter().chain(wholes.iter().map(|(n, _)| n)).any(|v| decided(v)) || !wholes.iter().any(|(n, _)| names.contains(n)) {
        return None;
    }
    // 組に入っていない座標が 1 つ以上ある（ほかに決まっていない文字があれば、その文字の誤りになる）
    let extra: Vec<String> = names.iter().filter(|v| !reals.contains(v) && !wholes.iter().any(|(n, _)| n == *v) && coord_index(v).is_some()).cloned().collect();
    if extra.is_empty() {
        return None;
    }
    // 座標でない実数の文字は、空いている座標に
    let mut free = ["x", "y", "z"].iter().filter(|c| !names.iter().any(|v| v == *c) && !reals.iter().any(|v| v == *c));
    let mut axes: Vec<(String, String)> = Vec::new();
    for v in reals.iter().filter(|v| names.contains(v)) {
        axes.push((v.clone(), if coord_index(v).is_some() { v.clone() } else { free.next()?.to_string() }));
    }
    let mut points: Vec<String> = axes.iter().map(|a| a.1.clone()).chain(extra).collect();
    points.sort_by_key(|v| coord_index(v));
    if !matches!(points.len(), 2 | 3) || points.iter().enumerate().any(|(k, v)| coord_index(v) != Some(k)) {
        return None;
    }
    let (mut body, mut at) = (String::new(), 0);
    for k in 0..s.len_tokens() {
        let Some(Tok::Var(v)) = s.tok(k) else { continue };
        let Some((_, to)) = axes.iter().find(|(from, to)| from == v && from != to) else { continue };
        body.push_str(&s.chars(at, s.start(k)));
        body.push_str(to);
        at = s.end(k);
    }
    body.push_str(&s.chars(at, s.len()));
    let used: Vec<&(String, String)> = wholes.iter().filter(|(n, _)| names.contains(n)).collect();
    let heads: String = used.iter().map(|(n, set)| format!("@exists({}∈{set}) ", crate::views::written(n))).collect();
    let now = format!("⦃({})∣{heads}{body}⦄", points.join(","));
    let shape = if points.len() == 2 { "曲線" } else { "曲面" };
    let list = used.iter().map(|(n, set)| format!("{} ∈ {}", crate::expand::screen_name(n), set.replace('⦃', "{").replace('⦄', "}"))).collect::<Vec<_>>().join("、");
    super::inline::tell(format!("番号ごとに 1 つの{shape}の族（{list}）"));
    let out: Vec<String> = src.lines().map(|l| if l.trim() == whole { now.clone() } else { l.to_string() }).collect();
    rows[0] = now;
    Some(out.join("\n"))
}

/// 組の宣言 `(x,k)∈ℝ×ℤ` の、実数の文字と、整数の文字（台も）。行の文字を 1 つも含まなければ None
fn declared(line: &str, names: &[String]) -> Option<(Vec<String>, Vec<(String, String)>)> {
    let t: String = line.chars().filter(|c| !c.is_whitespace()).collect();
    let (left, right) = t.split_once('∈')?;
    let inner = left.strip_prefix('(')?.strip_suffix(')')?;
    let letters: Vec<String> = inner
        .split(',')
        .map(|p| {
            let s = Scan::new(p)?;
            match (s.len_tokens(), s.tok(0)?) {
                (1, Tok::Var(v)) => Some(v.clone()),
                _ => None,
            }
        })
        .collect::<Option<_>>()?;
    let mut kinds = Vec::new();
    for f in right.split('×') {
        let (set, n) = match f.split_once('^') {
            Some((s, k)) if !s.starts_with('⦃') => (s, k.trim_matches(['(', ')']).parse::<usize>().ok().filter(|n| *n <= 10)?),
            _ => (f, 1),
        };
        let kind = match set {
            "ℝ" | "[-∞,∞]" => "ℝ",
            // 書き並べた番号 {0, 1, 2} も
            "ℤ" | "ℕ" => set,
            s if s.starts_with('⦃') && s.ends_with('⦄') && !s.contains('∣') => s,
            _ => return None,
        };
        kinds.extend(std::iter::repeat_n(kind.to_string(), n));
    }
    if kinds.len() != letters.len() || !letters.iter().any(|v| names.contains(v)) {
        return None;
    }
    let (reals, wholes): (Vec<_>, Vec<_>) = letters.into_iter().zip(kinds).partition(|(_, k)| k == "ℝ");
    // 番号に使う文字が座標の名前なら、その座標の格子の図（今までの読み）
    if reals.is_empty() || wholes.is_empty() || wholes.iter().any(|(n, _)| coord_index(n).is_some()) {
        return None;
    }
    Some((reals.into_iter().map(|(n, _)| n).collect(), wholes))
}
