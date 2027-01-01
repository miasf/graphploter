//! 上端が対数の和 $\sum_{k=0}^{\log_2n}\frac n{2^k}=2n-1$（再帰の木の段の和）。
//!
//! 上端が整数になるのは $n=2^m$ のときだけなので、$n$ を $2^m$ と置いた文 $\sum_{k=0}^m\frac{2^m}{2^k}=2\cdot2^m-1$ にして、いつもの和の判定に聞く

use super::{depends, Read, Sheet};
use crate::generic::Scan;
use crate::parser::Tok;
use crate::views::set_of_sets::{matching, outside, split};

pub(crate) fn read(line: &str, sheet: &Sheet, notes: &mut Vec<String>) -> Read {
    Ok(told(line.trim(), sheet, notes))
}

fn told(t: &str, sheet: &Sheet, notes: &mut Vec<String>) -> Option<String> {
    if !t.contains("@logbase(") || !t.contains("@sum(") || t.contains(['⦃', '⟦', '∈', '⇒', '⇔', '∞']) || outside(t, |c| "=<>≤≥≠".contains(c)).is_empty() {
        return None;
    }
    // 上端が `@logbase(b) n`（と整数の足し引き）の和
    let (mut base, mut from) = (None, 0);
    let mut bound: Vec<String> = Vec::new();
    while let Some(at) = t[from..].find("@sum(") {
        let open = from + at + "@sum".len();
        let end = open + matching(&t[open..])?;
        let args = split(&t[open + 1..end], |c| c == ',');
        let [v, _, top] = args.as_slice() else { return None };
        bound.push(v.trim().to_string());
        if let Some(r) = top.trim().strip_prefix("@logbase") {
            let close = matching(r)?;
            let b: u32 = r[1..close].trim().parse().ok().filter(|b| *b >= 2)?;
            let rest: String = r[close + 1..].chars().filter(|c| !c.is_whitespace()).collect();
            let shift = rest.strip_prefix('n')?;
            (shift.is_empty() || shift.starts_with(['+', '-']) && shift[1..].parse::<u32>().is_ok()).then_some(())?;
            (base.is_none() || base == Some(b)).then_some(())?;
            base = Some(b);
        }
        from = end;
    }
    let b = base?;
    let s = Scan::new(t)?;
    let names = s.names();
    if crate::derivatives::taken(sheet, "n") || names.iter().any(|v| v != "n" && !bound.contains(v) && !sheet.params.contains_key(v)) {
        return None;
    }
    let m = ["m", "r", "q"].into_iter().find(|m| !names.iter().any(|n| n == m) && !sheet.params.contains_key(*m))?;
    let (mut out, mut last, mut k) = (String::new(), 0, 0);
    while k < s.len_tokens() {
        let is_n = |j: usize| matches!(s.tok(j), Some(Tok::Var(v)) if v == "n");
        // $\log_bn$ は m
        let log = matches!(s.tok(k), Some(Tok::Op(o)) if o == "logbase").then(|| s.close(k + 1)).flatten().filter(|e| is_n(e + 1) && s.chars(s.start(k + 2), s.start(*e)).trim() == b.to_string());
        let (by, end) = match log {
            Some(e) => (format!("({m})"), e + 1),
            None if is_n(k) => (format!("(({b})^({m}))"), k),
            None => {
                k += 1;
                continue;
            }
        };
        out += &s.chars(last, s.start(k));
        out += &by;
        last = s.end(end);
        k = end + 1;
    }
    out += &s.chars(last, s.len());
    depends(&out, Vec::new());
    notes.push(format!("和の上端が整数になる n = {b}^{m}（{m} = 0, 1, 2, …）のときと読みました"));
    Some(out)
}
