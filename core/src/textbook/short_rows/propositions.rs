//! 命題の「ならば」の古い書き方 $p\supset q$。集合の $A\supset B$ とは、文字の使われ方で分ける。
//!
//! 行が論理の記号と名前だけで、名前がどれも決められていないときに、次のどちらかなら命題と読む:
//!
//! - 名前がどれも小文字 1 つ（$p,q,r,\dots$）
//! - 名前のどれかに ¬・∧・∨・⇒・⇔ が直に付いている（$(P\supset Q)\Leftrightarrow(\lnot P\lor Q)$）
//!
//! それ以外の $A\supset B$ は、今までどおり集合。$p\to q$・$p\leftrightarrow q$ は、画面の変換（`latex.ts`）が ⇒・⇔ にする

use super::Edit;
use crate::complex_rows::{Page, Told};
use crate::generic::Scan;
use crate::parser::Tok;

pub(super) fn read(page: &Page, rows: &[String]) -> Result<Edit, String> {
    let mut edit = Edit::default();
    for (r, row) in rows.iter().enumerate() {
        let line = row.trim();
        // ∀p,q∈{⊤,⊥} は ∀p,q と同じ
        let (q, body) = super::quantified(line);
        let truths = |r: &str| matches!(r.replace(' ', "").as_str(), "⦃⊤,⊥⦄" | "⦃⊥,⊤⦄" | "(⦃⊤,⊥⦄)" | "(⦃⊥,⊤⦄)");
        let ranged = q.iter().any(|x| x.range.is_some());
        if q.iter().any(|x| x.range.as_deref().is_some_and(|r| !truths(r))) {
            continue;
        }
        let arrow = body.contains('⊃') && implies(&body, page);
        if !arrow && !ranged {
            continue;
        }
        let mut told = Told::default();
        let head: String = q.iter().map(|x| format!("@{}({}) ", if x.exists { "exists" } else { "forall" }, x.letter)).collect();
        if !arrow {
            edit.rows.push((r, head + &body, told));
            continue;
        }
        told.note("⊃ は「ならば」（⇒）と読みました。集合の包含なら、名前の集合を決める行を足してください");
        edit.rows.push((r, head + &body.replace('⊃', "⇒"), told));
    }
    Ok(edit)
}

fn implies(line: &str, page: &Page) -> bool {
    let Some(s) = Scan::new(line) else { return false };
    let n = s.len_tokens();
    let joins = |t: Option<&Tok>| matches!(t, Some(Tok::Sym('∧' | '∨' | '⇒' | '⇔' | '⇐' | '⊕')));
    let (mut small, mut direct) = (true, false);
    for k in 0..n {
        match s.tok(k) {
            Some(Tok::Var(v)) => {
                if page.taken(v) || v.chars().count() != 1 {
                    return false;
                }
                small &= v.chars().all(|c| c.is_ascii_lowercase()) && !matches!(v.as_str(), "x" | "y" | "z");
                let before = k.checked_sub(1).and_then(|j| s.tok(j));
                let after = s.tok(k + 1);
                direct |= before == Some(&Tok::Sym('¬')) || joins(before) && after != Some(&Tok::Sym('⊃')) || joins(after) && before != Some(&Tok::Sym('⊃'));
            }
            Some(Tok::LParen | Tok::RParen | Tok::Sym('⊃' | '∧' | '∨' | '¬' | '⇒' | '⇔' | '⇐' | '⊕' | '⊤' | '⊥')) => {}
            _ => return false,
        }
    }
    small || direct
}
