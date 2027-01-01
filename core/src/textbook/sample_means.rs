//! 標本平均 $\bar X_n$ の極限の行 $\bar X_n\xrightarrow{P}2$・$\frac{\bar X_n-3}{2/\sqrt n}\xrightarrow{d}N(0,1)$ を、和 $\frac1n\sum_{k=1}^nX_k$ の極限に。
//!
//! 分布の母数が文字の行（$X_1,\dots,X_n\sim N(\mu,\sigma^2)$）は、先に `chance/tendency.rs` が答える。ここへ来るのは、数で決めた乱数の行
//! （$X_k\sim U(0,4)$・$X_1,\dots,X_n\sim U(0,6)$）。和の極限は `views/random/limits.rs` が、平均と分散から決める。

use super::{Read, Sheet};

pub(super) fn read(line: &str, sheet: &Sheet, notes: &mut Vec<String>) -> Read {
    Ok(opened(line, sheet, notes))
}

fn opened(line: &str, sheet: &Sheet, notes: &mut Vec<String>) -> Option<String> {
    if !line.trim_start().starts_with("@converges(") {
        return None;
    }
    let (from, rest) = line.split_once("{bar_")?;
    let (name, _) = rest.split_once('}')?;
    let x = name.strip_suffix("_n").filter(|x| x.len() == 1 && x.chars().all(|c| c.is_ascii_uppercase()))?;
    let mark = format!("{{bar_{name}}}");
    let others = || sheet.lines.iter().map(|l| l.trim()).filter(|l| *l != line.trim());
    // 自分で決めた X̄_n・n のスライダー・番号 k の付かない乱数なら、触らない
    let drawn = |l: &str| l.split_once('∼').is_some_and(|(h, _)| h.trim() == format!("{x}_(k)") || h.trim().starts_with(&format!("{x}_1,")) && h.contains('…'));
    if others().any(|l| l.starts_with(&mark)) || sheet.params.contains_key("n") || !others().any(drawn) {
        return None;
    }
    let mean = format!("(((1)/(n)) @sum(k,1,n) {x}_(k))");
    notes.push(format!("{x}\u{304}_n は、標本平均 ({x}_1 + ⋯ + {x}_n)/n と読みました"));
    Some(format!("{from}{}", line[from.len()..].replace(&mark, &mean)))
}
