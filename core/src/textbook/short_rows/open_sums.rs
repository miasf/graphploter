//! 下の端を書かない和分 $\sum_{k<n}a_k$ の等式。
//!
//! 上の端だけの $\sum_{k\le n}$・$\sum_{k<n}$ の番号は、1 からと読む決まり（注に出る）。差分の逆の和分 $\sum_{k<n}$ は 0 から数える本も多く、
//! $k=0$ の項が 0 でないと、等式の真偽が変わる。両方の読み方で調べ、違えば「偽」と言わずに、どちらで成り立つかを書く

use super::{answered, Edit};
use crate::complex_rows::{Page, Told};
use crate::equation::Space;
use crate::generic::Scan;
use crate::parser::Tok;

/// `@sumset(k; k<n)` の、番号の文字と条件の始まりの字（下の端が無いものだけ）
fn open_ended(line: &str) -> Option<(String, usize)> {
    if line.matches("@sumset(").count() != 1 {
        return None;
    }
    let s = Scan::new(line)?;
    let k = (0..s.len_tokens()).find(|k| matches!(s.tok(*k), Some(Tok::Op(o)) if o == "sumset"))?;
    let end = s.close(k + 1)?;
    let (Some(Tok::Var(v)), Some(Tok::Semi), Some(Tok::Var(w)), Some(Tok::Rel(crate::parser::Rel::Lt))) = (s.tok(k + 2), s.tok(k + 3), s.tok(k + 4), s.tok(k + 5)) else { return None };
    let plain = !(k + 6..end).any(|j| matches!(s.tok(j), Some(Tok::Rel(_) | Tok::Sym(_) | Tok::Comma)));
    (v == w && v != "p" && plain).then(|| (v.clone(), s.start(k + 4)))
}

pub(super) fn read(page: &Page, rows: &[String]) -> Result<Edit, String> {
    let mut edit = Edit::default();
    for (r, row) in rows.iter().enumerate() {
        let line = row.trim();
        if !line.contains("@sumset(") || !line.contains('=') || line.contains(['⦃', '∣', '⇒', '⇔', '∈']) || line.contains("@forall") {
            continue;
        }
        let Some((k, at)) = open_ended(line) else { continue };
        if crate::views::set_of_sets::split(line, |c| c == '=').len() < 2 {
            continue;
        }
        let from = |start: &str| -> Option<bool> {
            let cs: Vec<char> = line.chars().collect();
            let text = format!("{}{start}<={}", cs[..at].iter().collect::<String>(), cs[at..].iter().collect::<String>());
            let kind = page.with(&text, |t| crate::views::look(t, page.params, &Space::standard(), [-10.0, 10.0, -10.0, 10.0, -10.0, 10.0], true, "").map(|l| l.kind)).ok()?;
            if kind.starts_with("成り立つ（真）") || kind.starts_with("調べた") {
                Some(true)
            } else {
                kind.starts_with("成り立たない（偽）").then_some(false)
            }
        };
        let (Some(zero), Some(one)) = (from("0"), from("1")) else { continue };
        if zero == one {
            continue;
        }
        let word = |b: bool| if b { "成り立つ" } else { "成り立たない" };
        let kind = format!("{k} をどこから数えるかで変わります: 0 からなら{}、1 からなら{}（\\sum の下に 0 ≤ {k} < … か 1 ≤ {k} < … と書くと決まります）", word(zero), word(one)).replace("\\sum", "Σ");
        let mut told = Told::default();
        told.uses(Scan::new(line).map(|s| s.names()).unwrap_or_default().into_iter().filter(|n| page.taken(n)));
        edit.rows.push((r, answered(kind, "", None), told));
    }
    Ok(edit)
}
