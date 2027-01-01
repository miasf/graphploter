//! 中身を決めていない条件 $P(n)$ の、数学的帰納法の原理の文:
//! $(P(1)\land\forall n\in\mathbb N\ (P(n)\Rightarrow P(n+1)))\Rightarrow\forall n\in\mathbb N\ P(n)$。
//!
//! 仮定から成り立つと分かる番号の全部 $S$ は、始めの番号から「ならば」をくり返してたどれる番号。結論の番号がどれも $S$ に入れば真。入らない番号があれば、
//! 「$P(n)$ は $n\in S$」が反例（仮定を全部満たし、結論を満たさない）

use super::{Read, Sheet};
use crate::derivatives::{answer, Answer};
use crate::views::set_of_sets::{bare, matching, split};

/// たどる番号の数。進み方は幅 [`STEP`] までなので、これだけ続けば先もずっと同じ
const REACH: usize = 240;
const STEP: usize = 12;

/// $P(n+2)$・$P(3)$ の、番号（文字があれば文字からのずれ）
fn at(t: &str, p: char, n: Option<&str>) -> Option<(bool, usize)> {
    let t: String = bare(t).chars().filter(|c| !c.is_whitespace()).collect();
    let inside = t.strip_prefix(p)?.strip_prefix('(')?.strip_suffix(')')?;
    if let Ok(k) = inside.parse::<usize>() {
        return Some((false, k));
    }
    let rest = inside.strip_prefix(n?)?;
    if rest.is_empty() {
        return Some((true, 0));
    }
    rest.strip_prefix('+')?.parse().ok().map(|k| (true, k))
}

/// `@forall(n∈ℕ) 中身` の、文字と中身
fn every(t: &str) -> Option<(String, &str)> {
    let t = bare(t);
    let rest = t.strip_prefix("@forall")?;
    let close = matching(rest)?;
    let n = rest[1..close].strip_suffix("∈ℕ")?.trim();
    (n.len() == 1).then(|| (n.to_string(), bare(rest[close + 1..].trim())))
}

pub(crate) fn read(line: &str, sheet: &Sheet, _: &mut Vec<String>) -> Read {
    Ok(told(line.trim(), sheet))
}

fn told(t: &str, sheet: &Sheet) -> Option<String> {
    if !t.contains('⇒') || !t.contains("@forall(") {
        return None;
    }
    // 結論の ∀n n≥3⇒Q(n) の矢印は、括弧なしで届く
    let given = *split(t, |c| c == '⇒').first()?;
    let claim = t[t.find(given)? + given.len()..].trim_start().strip_prefix('⇒')?.trim();
    // 結論 P(3)
    let single = bare(claim).chars().next().filter(|c| c.is_ascii_uppercase()).and_then(|p| at(claim, p, None)).map(|(_, k)| k);
    let whole = format!("@forall(n∈ℕ) {}(n)", bare(claim).chars().next()?);
    let (n, body) = if single.is_some() { every(&whole)? } else { every(claim)? };
    // 結論 ∀n P(n)・∀n (n≥3 ⇒ P(n))
    let (from, last) = match split(body, |c| c == '⇒').as_slice() {
        [p] => (1, *p),
        [low, p] => (low.replace('≥', ">=").split_once(">=").filter(|(a, _)| a.trim() == n)?.1.trim().parse::<usize>().ok()?, *p),
        _ => return None,
    };
    let p = bare(last).chars().next().filter(|c| c.is_ascii_uppercase())?;
    if at(last, p, Some(&n))? != (true, 0) || sheet.lines.iter().any(|l| l.trim() != t && l.trim_start().starts_with(p)) || sheet.params.contains_key(&p.to_string()) {
        return None;
    }
    let mut known = vec![false; REACH + STEP + 1];
    let mut rules: Vec<(Vec<usize>, usize)> = Vec::new();
    for g in split(bare(given), |c| c == '∧') {
        if let Some((false, k)) = at(g, p, None) {
            (k <= REACH).then(|| known[k] = true)?;
            continue;
        }
        let (m, rule) = every(g)?;
        let sides = split(rule, |c| c == '⇒');
        let [need, next] = sides.as_slice() else { return None };
        let needs = split(bare(need), |c| c == '∧').iter().map(|q| at(q, p, Some(&m)).filter(|x| x.0).map(|x| x.1)).collect::<Option<Vec<_>>>()?;
        let (true, next) = at(next, p, Some(&m))? else { return None };
        if next > STEP || needs.iter().any(|k| *k > STEP) {
            return None;
        }
        rules.push((needs, next));
    }
    if rules.is_empty() {
        return None;
    }
    loop {
        let mut more = false;
        for (needs, next) in &rules {
            for k in 1..=REACH {
                if !known[k + next] && needs.iter().all(|d| known[k + d]) {
                    known[k + next] = true;
                    more = true;
                }
            }
        }
        if !more {
            break;
        }
    }
    let (from, until) = single.map_or((from.max(1), REACH), |k| (k, k.min(REACH)));
    let kind = match (from..=until).find(|k| !known[*k]) {
        None => format!("成り立つ（真）。数学的帰納法の原理です（{p} がどんな条件でも）"),
        Some(k) => {
            let list: Vec<String> = (0..=REACH).filter(|j| known[*j]).take(4).map(|j| j.to_string()).collect();
            let set = if list.is_empty() { "どの番号でも成り立たない条件".to_string() } else { format!("{} 番{}でだけ成り立つ条件", list.join("、"), if (0..=REACH).filter(|j| known[*j]).count() > 4 { "、…" } else { "" }) };
            format!("成り立たない（偽）。反例: {p}({n}) が{set}なら、仮定は全部成り立ち、{p}({k}) は成り立ちません")
        }
    };
    Some(answer(Answer { kind, latex: String::new() }))
}
