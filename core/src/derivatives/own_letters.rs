//! 極限・和・積分の変数と、同じ名前の関数の行が別にあるとき、変数の名前を替える。
//!
//! $h(x)=x^5$ の行があっても、$\lim_{h\to0}\frac{f(a+h)-f(a-h)}{2h}=f'(a)$ の $h$ は極限の変数で、関数 $h$ ではない。
//! 行の中に $h(\dots)$ と書いた呼び出しがあれば、関数のつもりかもしれないので替えない

use super::function;
use crate::eval::Params;
use crate::generic::Scan;
use crate::parser::Tok;
use crate::textbook::Sheet;

/// 読む行と、一覧の同じ行の変数の名前を替えた一覧。替える行が無ければ None
pub(super) fn open(src: &str, rows: &mut [String], params: &Params) -> Option<String> {
    if !rows.iter().any(|r| ["@lim(", "@sum(", "@prod(", "@int("].iter().any(|w| r.contains(w))) {
        return None;
    }
    let lines: Vec<String> = src.lines().map(|l| l.trim().to_string()).collect();
    let mut out = lines.clone();
    let mut changed = false;
    for r in rows.iter_mut() {
        let Some(new) = renamed(r.trim(), &Sheet::new(params, &lines, std::slice::from_ref(r))) else { continue };
        out.iter_mut().filter(|l| l.as_str() == r.trim()).for_each(|l| l.clone_from(&new));
        *r = new;
        changed = true;
    }
    changed.then(|| out.join("\n"))
}

fn renamed(line: &str, sheet: &Sheet) -> Option<String> {
    let mut out = line.to_string();
    for (op, whole) in [("@lim(", false), ("@sum(", true), ("@prod(", true), ("@int(", false)] {
        for (at, _) in line.match_indices(op) {
            let rest = &line[at + op.len()..];
            let v = rest.split(',').next()?.trim();
            if v.chars().count() != 1 || !v.starts_with(|c: char| c.is_ascii_lowercase()) || function(sheet, v).is_none() {
                continue;
            }
            let s = Scan::new(&out)?;
            let used: Vec<usize> = (0..s.len_tokens()).filter(|k| matches!(s.tok(*k), Some(Tok::Var(n)) if n == v)).collect();
            // ∫ f dg の g は関数（中身に出てこない）
            if used.len() < 2 || used.iter().any(|k| matches!(s.tok(k + 1), Some(Tok::LParen | Tok::Prime))) {
                continue;
            }
            let far = whole || rest.split_once(',').is_some_and(|(_, to)| to.trim_start().starts_with('∞'));
            let names = s.names();
            let free = |n: &&&str| !names.iter().any(|m| m == **n) && !sheet.params.contains_key(**n) && function(sheet, n).is_none();
            let new = if far { ["m", "j", "l", "i", "k", "n"].iter().find(free) } else { ["s", "u", "p", "q", "t", "h"].iter().find(free) };
            let Some(new) = new else { continue };
            if let Some(text) = crate::basis::replaced(&out, v, new) {
                out = text;
            }
        }
    }
    (out != line).then_some(out)
}
