//! 長さを … で書いた組 $(1,\ldots,1)$・$(1,2,\ldots,16)$・$(2,b,1,\ldots,1)\in\mathbb R^n$・$f(1,\ldots,1,1+t)$ と、成分が全部 1 のベクトル $\mathbf 1_n$ を、
//! 成分を全部書いた形に開く。`latex.ts` は `(1,…,1)`・`{one_n}` の形で渡す。
//!
//! - … の前と後が同じ文なら、同じ成分を並べる。全体の長さは、行の終わりの $\in\mathbb R^m$ か、文字 $n$ の値で決める（どちらも無ければ、そう言う）
//! - … の前の数が等差で、後の数に届けば、その間を並べる（前が 1 つなら 1 ずつ）
//! - 決められない並び $(x_1,\ldots,x_n)$ は触らない

use super::{Read, Sheet};
use crate::exact::num::{as_int, Int, Rat};
use crate::views::set_of_sets::{matching, split};

/// 長さを決める文字
const LENGTH: &str = "n";
/// 1 行に開く成分の数の守り（文が大きくなりすぎて止まらないように）
const MOST: i64 = 100_000;

/// 文 `text` の値（ほかの行の定義 `n=4` も使う）。使った名前を `used` に
fn value(text: &str, sheet: &Sheet, used: &mut Vec<String>, depth: usize) -> Option<Rat> {
    let e = crate::parser::parse_with(text, &[]).ok()?;
    let mut names = Vec::new();
    e.collect_vars(&mut names);
    let mut params = sheet.params.clone();
    for name in names {
        if !params.contains_key(&name) {
            let line = sheet.lines.iter().find_map(|l| l.split_once('=').filter(|(h, _)| h.trim() == name))?;
            let q = value(line.1, sheet, used, depth.checked_sub(1)?)?;
            params.insert(name.clone(), num_complex::Complex64::new(q.to_f64().value(), 0.0));
        }
        used.push(name);
    }
    crate::belongs::exact_rational(&e, &params)
}

pub(super) fn whole(text: &str, sheet: &Sheet, used: &mut Vec<String>) -> Option<i64> {
    value(text, sheet, used, 4).and_then(|q| as_int(&q)).and_then(|k| i64::try_from(&k).ok())
}

/// 行の終わりの `∈ℝ^(m)` の m の文
fn room(line: &str) -> Option<&str> {
    let (_, r) = line.rsplit_once("∈ℝ^")?;
    r.trim().strip_prefix('(')?.strip_suffix(')')
}

/// 組の中身を開いたもの。触らない並びなら None
fn filled(items: &[&str], line: &str, sheet: &Sheet, used: &mut Vec<String>) -> Result<Option<Vec<String>>, String> {
    let Some(at) = items.iter().position(|i| *i == "…").filter(|&k| k > 0 && k + 1 < items.len()) else { return Ok(None) };
    let (before, after) = (&items[..at], &items[at + 1..]);
    if after.contains(&"…") {
        return Ok(None);
    }
    let shown = || format!("({})", items.join(", "));
    let same = before[at - 1] == after[0];
    // … の前の 2 つも同じなら、同じ成分の並び（(1,1,…,1)）
    if same {
        let size = room(line).unwrap_or(LENGTH);
        let n = whole(size, sheet, used).ok_or_else(|| format!("{} の長さが決まりません。n の値を決めるか、行の終わりに ∈ℝ⁵ のように書いてください", shown()))?;
        let others = (before.len() + after.len()) as i64 - 2;
        if n < others.max(1) || n > MOST {
            return Err(format!("{} は、長さ {n} の組にできません（{size} = {n} です）", shown()));
        }
        let mut out: Vec<String> = before[..at - 1].iter().map(|t| t.to_string()).collect();
        out.extend(std::iter::repeat_n(after[0].to_string(), (n - others) as usize));
        out.extend(after[1..].iter().map(|t| t.to_string()));
        return Ok(Some(out));
    }
    let mut mine = Vec::new();
    let mut number = |t: &str| value(t, sheet, &mut mine, 4);
    let (Some(last), Some(end)) = (number(before[at - 1]), number(after[0])) else { return Ok(None) };
    let step = match at {
        1 => Rat::ONE,
        _ => match number(before[at - 2]) {
            Some(p) => last.clone() - p,
            None => return Ok(None),
        },
    };
    if step == Rat::ZERO {
        return Ok(None);
    }
    let count = ((end - last.clone()) / step.clone()).clone();
    let Some(count) = as_int(&count).and_then(|k| i64::try_from(&k).ok()).filter(|k| (0..=MOST).contains(k)) else {
        return Err(format!("{} は、… の前の数を同じだけ進めても、後の {} に届きません", shown(), after[0]));
    };
    used.append(&mut mine);
    let mut out: Vec<String> = before.iter().map(|t| t.to_string()).collect();
    for k in 1..=count {
        let q = last.clone() + step.clone() * Rat::from(Int::from(k));
        out.push(as_int(&q).map_or_else(|| format!("(({})/({}))", q.numerator(), q.denominator()), |i| i.to_string()));
    }
    out.extend(after[1..].iter().map(|t| t.to_string()));
    Ok(Some(out))
}

/// 点の定義の後の `∈ℝ^(m)`（$a=(2,b,1,1)\in\mathbb R^n$）: 成分の数を確かめて、組だけの行に
fn placed(line: &str, sheet: &Sheet, used: &mut Vec<String>) -> Result<Option<String>, String> {
    let Some(size) = room(line) else { return Ok(None) };
    let (left, _) = line.rsplit_once("∈ℝ^").expect("今読んだ");
    let Some((head, right)) = left.split_once('=') else { return Ok(None) };
    let named = head.trim().trim_start_matches('{').starts_with(char::is_alphabetic) && !head.contains(['(', '∈', ',']);
    let right = right.trim();
    if !named || !right.starts_with('(') || matching(right) != Some(right.len() - 1) {
        return Ok(None);
    }
    let count = split(&right[1..right.len() - 1], |c| c == ',').len();
    match whole(size, sheet, used) {
        Some(n) if n == count as i64 => Ok(Some(left.trim().to_string())),
        Some(n) => Err(format!("成分が {count} 個なので、ℝ^{size}（{size} = {n}）の点ではありません").replace(&format!("（{n} = {n}）"), "")),
        None => Ok(None),
    }
}

/// 行の中の、… の入った組と $\mathbf 1_n$ を全部
pub(super) fn read(line: &str, sheet: &Sheet, notes: &mut Vec<String>) -> Read {
    let ones = line.contains("{one_");
    if !ones && !line.contains(",…,") && !line.contains(")∈ℝ^(") {
        return Ok(None);
    }
    let matrix = ["^(T)", "⟦", "I_", "@mul", "{diag}"].iter().any(|m| line.contains(m));
    let (mut now, mut used, mut hit) = (line.to_string(), Vec::new(), false);
    let mut from = 0;
    while let Some(k) = now[from..].find('(').map(|k| from + k) {
        from = k + 1;
        let Some(end) = matching(&now[k..]).map(|e| k + e) else { break };
        let inside = &now[k + 1..end];
        if !inside.contains(",…,") {
            continue;
        }
        let items = split(inside, |c| c == ',');
        let Some(parts) = filled(&items, line, sheet, &mut used)? else { continue };
        notes.push(format!("({}) は、成分が {} 個の並びと読みました", items.join(", "), parts.len()));
        let text = parts.join(",");
        now.replace_range(k + 1..end, &text);
        hit = true;
    }
    let mut from = 0;
    while let Some(k) = now[from..].find("{one_").map(|k| from + k).filter(|_| ones) {
        from = k + 1;
        let Some(end) = now[k..].find('}').map(|e| k + e) else { break };
        let size = now[k + "{one_".len()..end].to_string();
        if let Some(n) = whole(&size, sheet, &mut used).filter(|n| (1..=MOST).contains(n)) {
            // 転置や行列と一緒なら縦ベクトル、ほかは点。`a𝟏` は掛け算で、`a(1,1)`（関数の呼び出し）ではない
            let times = now[..k].trim_end().ends_with(|c: char| c.is_alphanumeric() || matches!(c, ')' | '}'));
            let text = if matrix { format!("{{one{n}}}") } else { format!("{}({})", if times { "*" } else { "" }, vec!["1"; n as usize].join(",")) };
            now.replace_range(k..=end, &text);
            hit = true;
        }
    }
    if let Some(t) = placed(&now, sheet, &mut used)? {
        now = t;
        hit = true;
    }
    if !hit {
        return Ok(None);
    }
    used.sort();
    used.dedup();
    super::depends(&now, used);
    Ok(Some(now))
}
