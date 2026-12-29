//! データの並び $x=[1,2,3,4]$ と平均 $\bar x$（高校の「データの分析」の書き方）。
//!
//! - $x_1$・$\sum_{i=1}^4x_i$ を使う行では、座標と同じ字の並び $x=[1,2,3,4]$ も、$x=(1,2,3,4)$ と同じに番号を付けて使う（[`super::listed_terms`]）。
//!   使う行が無ければ、今までどおり $x=1$・$x=2$・… の直線
//! - $\bar x$ は、角括弧で書いた並びの平均。丸括弧の $\bar p$ は、点（ベクトル）の共役のまま

use super::listed_terms::indexed;
use super::{shown, Edit};
use crate::complex_rows::{Page, Told};
use crate::functions::Func;
use crate::generic::body::written;
use crate::generic::Scan;
use crate::parser::Tok;

/// 角括弧の中の数の並び（スライダーの式もよい）
fn entries(right: &str, page: &Page) -> Option<Vec<String>> {
    let t = right.trim();
    let inner = t.strip_prefix('[')?.strip_suffix(']')?;
    let s = Scan::new(&format!("({inner})")).filter(|s| s.close(0) == Some(s.len_tokens() - 1))?;
    let v = s.arguments(0, s.len_tokens() - 1);
    let plain = !inner.contains(['…', '[', '=', '<', '>', ';', '∞']) && s.names().iter().all(|n| page.params.contains_key(n));
    (v.len() > 1 && plain).then_some(v)
}

/// `conj(x)` の並び
fn barred(line: &str, name: &str) -> Vec<(usize, usize)> {
    let Some(s) = Scan::new(line) else { return Vec::new() };
    (0..s.len_tokens())
        .filter(|k| matches!(s.tok(*k), Some(Tok::Func(Func::Conj))) && s.close(*k + 1).is_some_and(|e| e == *k + 3) && matches!(s.tok(*k + 2), Some(Tok::Var(v)) if v == name))
        .map(|k| (s.start(k), s.end(k + 3)))
        .collect()
}

pub(super) fn read(page: &Page, rows: &[String]) -> Result<Edit, String> {
    let mut edit = Edit::default();
    let lists: Vec<(String, String, Vec<String>)> = page
        .lines
        .iter()
        .filter_map(|l| {
            let (a, b) = l.split_once('=')?;
            // 大文字の A = [0, 1] は区間（A̅ は閉包）
            let name = crate::views::set_of_sets::name_of(a).filter(|n| !n.starts_with(char::is_uppercase))?;
            Some((name, l.clone(), entries(b, page)?))
        })
        .collect();
    for (name, line, items) in &lists {
        // 座標の字の並びは、番号を付けて使う行があるときだけ、並びに
        let used = |row: &String| row.trim() != line && Scan::new(row).is_some_and(|s| (0..s.len_tokens()).any(|k| indexed(&s, k).is_some_and(|t| t.0 == *name)));
        if matches!(name.as_str(), "x" | "y" | "z") && rows.iter().any(used) {
            edit.lines.push((line.clone(), vec![format!("{}=({})", written(name), items.join(","))]));
        }
    }
    for (r, row) in rows.iter().enumerate() {
        let mut text = row.trim().to_string();
        let mut told = Told::default();
        for (name, line, items) in &lists {
            let spots = if text == *line { Vec::new() } else { barred(&text, name) };
            if spots.is_empty() {
                continue;
            }
            let mean = format!("(({})/({}))", items.iter().map(|t| format!("({})", t.trim())).collect::<Vec<_>>().join("+"), items.len());
            let c: Vec<char> = text.chars().collect();
            let (mut out, mut from) = (String::new(), 0);
            for (a, b) in spots {
                out.extend(&c[from..a]);
                out += &mean;
                from = b;
            }
            out.extend(&c[from..]);
            text = out;
            told.note(format!("{0}̄ は、並び {0} の平均と読みました", shown(name)));
            told.uses([name.clone()]);
        }
        if text != row.trim() {
            edit.rows.push((r, text, told));
        }
    }
    Ok(edit)
}
