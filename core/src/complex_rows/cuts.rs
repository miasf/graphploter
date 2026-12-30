//! 零点の集合の切り方・閉路・計量・入力と出力の行。中身は [`crate::views::complex_cuts`]。
//!
//! $\theta=\frac\pi2$ の行は、図としては偏角の半直線なのでスライダーにならない。複素数の集合・交わりの行では、その値を $\theta$ に入れて読む

use super::*;
use crate::views::complex_cuts;

pub(super) fn read(page: &Page, rows: &[String]) -> Result<Edit, String> {
    let mut edit = Edit::default();
    let fixed = angles(page, rows);
    for (r, row) in rows.iter().enumerate() {
        let filled = fixed.iter().find(|_| wanted(row));
        let found = match filled {
            Some(f) => {
                let own = f.put(row);
                let page = Page { lines: page.lines.iter().map(|l| f.put(l)).collect(), params: page.params };
                let mut out = complex_cuts::read(&page, &own)?.unwrap_or((own, Told::default()));
                out.1.note(f.note.clone());
                Some(out)
            }
            None => complex_cuts::read(page, row)?,
        };
        if let Some((text, told)) = found.filter(|x| x.0 != *row || filled.is_none()) {
            edit.rows.push((r, text, told));
        }
    }
    if let Some(f) = fixed.iter().find(|_| rows.iter().any(|r| wanted(r))) {
        edit.lines.extend(page.lines.iter().enumerate().map(|(k, l)| (k, f.put(l))).filter(|(k, t)| *t != page.lines[*k]));
    }
    Ok(edit)
}

/// 値を決めた角の文字（文字と値の文）
struct Fixed {
    letters: Vec<(String, String)>,
    note: String,
}

impl Fixed {
    /// 集合・点・関数の定義の中の角を、値に。値を決めた行と、曲線の行 r=cos θ はそのまま
    fn put(&self, line: &str) -> String {
        let own = line.split_once('=').and_then(|(h, _)| crate::views::set_of_sets::name_of(h)).is_some_and(|n| self.letters.iter().any(|l| l.0 == n));
        let tuple = line.split_once('=').is_some_and(|(_, r)| r.trim_start().starts_with('('));
        if own || !(line.contains(['⦃', '∩']) || tuple) || !names(line).iter().any(|n| self.letters.iter().any(|l| l.0 == *n)) {
            return line.into();
        }
        complex_cuts::put(line, &self.letters).unwrap_or_else(|| line.into())
    }
}

/// 複素数の集合・交わりの行か
fn wanted(row: &str) -> bool {
    row.contains(['ℂ', '∩']) || row.contains('⦃') && (row.contains("i theta") || row.contains("i phi"))
}

fn angles(page: &Page, rows: &[String]) -> Option<Fixed> {
    if !rows.iter().any(|r| wanted(r)) {
        return None;
    }
    let mut letters = Vec::new();
    for n in ["theta", "phi"] {
        let Some(v) = page.value(n).filter(|_| !page.params.contains_key(n)) else { continue };
        if names(&v).is_empty() && !v.contains(['⦃', '[', ',', '@', '⟦', '=', '<', '>', '∈']) {
            letters.push((n.to_string(), v));
        }
    }
    if letters.is_empty() || !page.lines.iter().any(|l| (Fixed { letters: letters.clone(), note: String::new() }).put(l) != *l) {
        return None;
    }
    let list: Vec<String> = letters.iter().map(|(n, _)| crate::expand::screen_name(n)).collect();
    Some(Fixed { letters, note: format!("{} は、値を決めた行の値にしました", list.join(", ")) })
}
