//! 端が番号の整数の集合の列 $T_n=\{1,2,\dots,n\}$ の個数 $\lvert T_n\rvert$ を、番号の式 $n$ に（$n$ の値が決まっていない文の中で）。
//!
//! $\{j\in\mathbb Z\mid a\le j\le n+c\}$ の個数は $\max(0,\ n+c-a+1)$。どの番号でも 0 以上と分かる範囲（$\forall n\in\mathbb N$ など）では、$n+c-a+1$ と書く。
//! 番号が数の $\lvert T_5\rvert$ と、スライダーのある番号は、今までの数える道のまま

use super::{Read, Sheet};
use crate::generic::Scan;
use crate::parser::Tok;
use crate::views::set_of_sets::{bare, braced, matching, name_of, split};

fn tight(t: &str) -> String {
    t.chars().filter(|c| !c.is_whitespace()).collect()
}

/// 定義の行 `T_(n)=⦃j∣(j∈ℤ)∧(1<=j<=n)⦄` の（下の端の数, 上の端 $an+c$ の a と c）
fn range(name: &str, sheet: &Sheet) -> Option<(i64, i64, i64)> {
    sheet.others.iter().find_map(|l| {
        let (head, right) = l.split_once('=')?;
        let head = tight(head);
        let n = head.strip_prefix(name)?.strip_prefix("_(")?.strip_suffix(')')?.to_string();
        let (j, cond) = braced(bare(right.trim()))?.split_once('∣')?;
        let j = tight(j);
        let parts: Vec<String> = split(cond, |c| c == '∧').into_iter().map(|p| tight(bare(p))).collect();
        let [a, b] = <[String; 2]>::try_from(parts).ok()?;
        let ends = if a == format!("{j}∈ℤ") { b } else if b == format!("{j}∈ℤ") { a } else { return None };
        let [lo, mid, hi] = <[&str; 3]>::try_from(ends.split("<=").collect::<Vec<_>>()).ok()?;
        (mid == j && name_of(&n).is_some()).then_some(())?;
        let digits = hi.len() - hi.trim_start_matches(|c: char| c.is_ascii_digit()).len();
        let times = if digits == 0 { 1 } else { hi[..digits].parse::<i64>().ok().filter(|a| *a > 0)? };
        let c = hi[digits..].strip_prefix(&n)?;
        let c = if c.is_empty() { 0 } else { c.parse::<i64>().ok()? };
        Some((lo.parse().ok()?, times, c))
    })
}

/// 文字 `v` が、この行の中で決まっている（∀・∃・Σ・極限の番号か、左辺の番号・引数）か
fn bound(line: &str, v: &str) -> bool {
    let head = line.split_once('=').map_or("", |(l, _)| l);
    let opened = [format!("({v}∈"), format!("({v},"), format!("({v};"), format!("({v}>"), format!("({v}<")];
    opened.iter().any(|t| line.contains(t.as_str())) || !head.contains("abs(") && head.ends_with(&format!("({v})"))
}

pub(super) fn read(line: &str, sheet: &Sheet, notes: &mut Vec<String>) -> Read {
    if !line.contains("abs(") || !line.contains("_(") {
        return Ok(None);
    }
    let mut out = line.to_string();
    let mut from = 0;
    let mut changed = false;
    while let Some(k) = out[from..].find("abs(").map(|k| k + from) {
        from = k + "abs(".len();
        let Some(end) = matching(&out[from - 1..]).map(|e| e + from - 1) else { break };
        let inner = out[from..end].trim().to_string();
        let Some(s) = Scan::new(&inner) else { continue };
        let Some(Tok::Var(a)) = s.tok(0) else { continue };
        if s.tok(1) != Some(&Tok::Sub) || s.tok(2) != Some(&Tok::LParen) || s.close(2).map(|e| e + 1) != Some(s.len_tokens()) {
            continue;
        }
        let index = s.chars(s.end(2), s.start(s.len_tokens() - 1));
        // 値の決まっていない文字 1 つを含む番号だけ
        let names = Scan::new(&index).map(|s| s.names()).unwrap_or_default();
        let [v] = names.as_slice() else { continue };
        if sheet.params.contains_key(v) {
            continue;
        }
        // 番号の範囲も値も書いていない |S_n| = n^2 は、足りないものを言う（`row_hints.rs`）
        if !bound(&tight(&out), &tight(&crate::views::written(v))) {
            continue;
        }
        let Some((lo, times, c)) = range(&s.chars(s.start(0), s.end(0)), sheet) else { continue };
        let _ = a;
        let plus = c - lo + 1;
        let main = if times == 1 { format!("({index})") } else { format!("{times}({index})") };
        let count = match plus {
            0 => format!("({main})"),
            p if p > 0 => format!("({main}+{p})"),
            p => format!("({main}-{})", -p),
        };
        // 番号がどれでも 0 以上か: v そのものが番号で、動く範囲の初めから分かるとき
        let w = crate::views::written(v);
        let first = [("∈ℕ)", 1i64), ("∈(ℤ∩[0,∞)))", 0), ("∈ℤ∩[0,∞))", 0), ("∈ℤ∩[1,∞))", 1)].into_iter().find(|(t, _)| tight(&out[..k]).contains(&format!("({}{t}", w.trim()))).map(|x| x.1);
        let sure = tight(&index) == tight(&w) && first.is_some_and(|f| times * f + plus >= 0);
        let text = if sure { count } else { format!("max(0,{count})") };
        out.replace_range(k..=end, &text);
        from = k + text.len();
        changed = true;
        notes.push(format!("|{}| は、{lo} からの整数の個数の式で計算しました", crate::views::set_of_sets::quoted(&inner)));
    }
    Ok(changed.then_some(out))
}
