//! 範囲や向きを略した書き方を、もう読める形に（行のはじめに、どれも順に掛ける段）。
//!
//! | 書き方 | 読み |
//! |---|---|
//! | $\sup_nn<\infty$・$\inf_n\frac1n=0$（$n$ の範囲が無く、決めた数列も無い） | $n\in\mathbb N$ |
//! | $a_n\to\sqrt2$（$a_n$ は漸化式の行で決まる） | $\lim_{n\to\infty}a_n=\sqrt2$（不動点の道で決まる） |
//! | $\int_a^bf(x)\,dx=\int_\alpha^\beta\dots\ (a=g(\alpha),\ b=g(\beta))$ | 後ろに決めた文字を、式に入れる |
//! | $f_n(x)=\frac xn$ の下の $\sup_{x\in[0,1]}\lvert f_n(x)\rvert=\frac1n$ | どの番号 $n$ でも |
//! | $\sup_na_n<\infty$ | 上に有界 $\exists M\,\forall n\ a_n\le M$ |
//! | $1+\frac1{2^2}+\cdots+\frac1{n^2}$ | $\sum_{k=1}^n\frac1{k^2}$（前の項が、最後の項に 1・2 を入れた値と同じとき） |

use super::{Read, Sheet};
use crate::views::set_of_sets::{matching, outside, split};

pub(crate) fn read(line: &str, sheet: &Sheet, notes: &mut Vec<String>) -> Read {
    let mut t = line.trim().to_string();
    let mut changed = false;
    for step in [listed, whole, bounded, arrow, placed, termwise] {
        if let Some(new) = step(&t, sheet, notes) {
            t = new;
            changed = true;
        }
    }
    Ok(changed.then_some(t))
}

/// $1+\frac1{2^2}+\cdots+\frac1{n^2}$: 前の項が、最後の項の n に 1・2 を入れた値と同じなら、和の記号に
fn listed(t: &str, sheet: &Sheet, _: &mut Vec<String>) -> Option<String> {
    let at = t.find('…')?;
    if t.matches('…').count() != 1 || sheet.params.contains_key("n") {
        return None;
    }
    let mut depth = 0i32;
    let from = t[..at].char_indices().rev().find_map(|(k, c)| {
        match c {
            ')' => depth += 1,
            '(' => depth -= 1,
            _ => {}
        }
        (depth < 0 || depth == 0 && "=<>≤≥,⇒".contains(c)).then_some(k + c.len_utf8())
    }).unwrap_or(0);
    let parts = split(&t[from..at], |c| c == '+' || c == '-');
    let ([first @ .., last], false) = (parts.as_slice(), t[from..at].contains('-')) else { return None };
    if !last.trim().is_empty() || !(2..=3).contains(&first.len()) {
        return None;
    }
    let tail = t[at + '…'.len_utf8()..].trim_start().strip_prefix('+')?;
    let mut depth = 0i32;
    let end = tail.char_indices().find_map(|(k, c)| {
        match c {
            '(' => depth += 1,
            ')' => depth -= 1,
            _ => {}
        }
        (depth < 0 || depth == 0 && "+-=<>≤≥,⇒".contains(c)).then_some(k)
    }).unwrap_or(tail.len());
    let term = tail[..end].trim();
    let names = crate::generic::Scan::new(term)?.names();
    if names != ["n"] {
        return None;
    }
    let value = |t: &str| crate::expand::isolated(|| crate::equation::eval_constant_with(t, sheet.params)).ok().map(|v| v.0);
    let fits = first.iter().enumerate().all(|(k, p)| {
        let own = crate::basis::replaced(term, "n", &format!("({})", k + 1));
        own.and_then(|o| value(&o)).zip(value(p)).is_some_and(|(a, b)| (a - b).abs() < 1e-12 * (1.0 + a.abs()))
    });
    // 1/1+1/2+… のように、前から読めているものは、そのまま
    let plain = first[0].trim() != "1" || first[1].chars().filter(|c| !c.is_whitespace()).collect::<String>() == "((1)/(2))";
    if !fits || plain {
        return None;
    }
    Some(format!("{}@sum(k,1,n) ({}){}", &t[..from], crate::basis::replaced(term, "n", "k")?, &tail[end..]))
}

/// $\sup_nn<\infty$ は、上に有界なこと（$\inf_n a_n>-\infty$ は、下に有界）
fn bounded(t: &str, _: &Sheet, _: &mut Vec<String>) -> Option<String> {
    let (w, sign, end) = if t.starts_with("@choicesup(") { ("@choicesup(", "<=", "<∞") } else if t.starts_with("@choiceinf(") { ("@choiceinf(", ">=", ">-∞") } else { return None };
    let inner = t.strip_prefix(w)?;
    let (head, body) = inner.split_once(')')?;
    let n = head.strip_suffix("∈ℕ")?;
    let body = body.trim_end().strip_suffix(end)?;
    if !outside(body, |c| "=<>≤≥".contains(c)).is_empty() || body.contains('M') {
        return None;
    }
    Some(format!("@exists(M∈ℝ) @forall({n}∈ℕ) {body}{sign}M"))
}

/// $\sup_n$ の範囲
fn whole(t: &str, sheet: &Sheet, notes: &mut Vec<String>) -> Option<String> {
    if !t.contains("@choice") || t.contains("_(") || t.contains(['⇒', '⇔', '∈']) || outside(t, |c| "=<>≤≥≠".contains(c)).is_empty() {
        return None;
    }
    let mut out = t.to_string();
    for w in ["@choicesup(", "@choiceinf(", "@choicemax(", "@choicemin("] {
        for n in ["n", "k", "m"] {
            if !sheet.params.contains_key(n) && !sheet.lines.iter().any(|l| l.contains(&format!("{n}∈")) || l.trim_start().starts_with(&format!("{n}="))) {
                out = out.replace(&format!("{w}{n})"), &format!("{w}{n}∈ℕ)"));
            }
        }
    }
    (out != t).then(|| {
        notes.push("番号は自然数の全体を動くと読みました".into());
        out
    })
}

/// 関数の列の行 $f_n(x)=\frac xn$ の下の、番号を 1 つ止めた文 $\sup_{x\in[0,1]}\lvert f_n(x)\rvert=\frac1n$ は、式を入れて、どの番号でも
fn termwise(t: &str, sheet: &Sheet, notes: &mut Vec<String>) -> Option<String> {
    let ranged = ["@max(x", "@min(x", "@sup(x", "@inf(x"].iter().any(|w| t.contains(w));
    if !ranged || ["@lim", "@forall", "@exists", "@sum", "⇒", "⇔", "@choice"].iter().any(|w| t.contains(w)) || sheet.params.contains_key("n") || outside(t, |c| "=<>≤≥".contains(c)).is_empty() {
        return None;
    }
    let name = t.find("_(n)(x)").and_then(|k| t[..k].chars().next_back()).filter(char::is_ascii_lowercase)?;
    let head = format!("{name}_(n)(x)");
    let mut found = sheet.lines.iter().filter(|l| l.trim() != t).filter_map(|l| l.trim().strip_prefix(head.as_str())?.trim_start().strip_prefix('='));
    let (body, None) = (found.next()?.trim(), found.next()) else { return None };
    if body.contains([';', ',', '=', '<', '>']) || body.contains("_(") {
        return None;
    }
    notes.push("どの自然数 n でもと読みました".into());
    Some(format!("@forall(n∈ℕ) {}", t.replace(&head, &format!("({body})"))))
}

/// 漸化式の数列の `@tends((a_(n)),(c))`
fn arrow(t: &str, sheet: &Sheet, _: &mut Vec<String>) -> Option<String> {
    let inner = t.strip_prefix("@tends(")?.strip_suffix(')')?;
    let [l, r] = <[&str; 2]>::try_from(split(inner, |c| c == ',')).ok()?;
    let (l, r) = (l.trim(), r.trim());
    let name = l.trim_start_matches('(').split("_(").next().filter(|n| n.chars().count() == 1)?;
    let ruled = sheet.lines.iter().any(|o| o.split('=').next().is_some_and(|h| h.contains(&format!("{name}_(n+1)")) || h.contains(&format!("{name}_(n+2)"))) && o.trim() != t);
    ruled.then(|| format!("@lim(n,∞) {l}={r}"))
}

/// 後ろの括弧で決めた文字 `… (a=g(α),b=g(β))`
fn placed(t: &str, sheet: &Sheet, notes: &mut Vec<String>) -> Option<String> {
    if !t.ends_with(')') || !t.contains('=') {
        return None;
    }
    let open = t.char_indices().filter(|c| c.1 == '(').map(|c| c.0).find(|k| matching(&t[*k..]) == Some(t.len() - 1 - k))?;
    let before = t[..open].trim_end();
    if open == 0 || !t[..open].ends_with(' ') || outside(before, |c| "=<>≤≥".contains(c)).is_empty() {
        return None;
    }
    let mut out = before.to_string();
    let mut shown = Vec::new();
    for part in split(&t[open + 1..t.len() - 1], |c| c == ',') {
        let (v, e) = part.split_once('=').filter(|(_, e)| !e.contains(['=', '<', '>']))?;
        let v = v.trim();
        let plain = v.chars().count() == 1 && v.starts_with(|c: char| c.is_ascii_lowercase()) && !matches!(v, "x" | "y" | "z" | "e" | "i");
        if !plain || sheet.params.contains_key(v) || crate::generic::uses(e, v) {
            return None;
        }
        out = crate::basis::replaced(&out, v, &format!("({})", e.trim()))?;
        shown.push(v.to_string());
    }
    notes.push(format!("{} は、後ろの括弧で決めた式です", shown.join("・")));
    Some(out)
}
