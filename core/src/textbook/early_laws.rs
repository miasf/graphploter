//! ほかの段より先に読む公式の行: 数体（[`super::number_fields`]・[`super::field_letters`]）・楕円関数（[`super::jacobi_laws`]・[`super::wp_laws`]）・
//! 変分（[`crate::derivatives::variations`]）・次元が文字の図形の不変量（[`crate::homotopy::families`]）・連続写像の不動点と写像度（[`super::fixed_points`]）・
//! 片方だけ決めた文字の文（[`super::given_rows`]）。
//!
//! どの段も自分の形の行だけを読み、答えの印 `@derived(番号)` か、今までの道が読む文に替える。ほかの行・一覧の定義には触らない。
//! 字の並びで見分けるので、関係のない行では何も読まない（[`maybe`]）

use super::{Read, Sheet};
use crate::eval::Params;

type Step = fn(&str, &Sheet, &mut Vec<String>) -> Read;

const STEPS: &[Step] = &[
    super::number_fields::read,
    super::field_letters::read,
    super::jacobi_laws::read,
    super::wp_laws::read,
    crate::homotopy::families::read,
    super::fixed_points::read,
    crate::derivatives::variations::read,
    super::given_rows::read,
];

/// 読む段があるかもしれない行か（行と、一覧の全部の行の字の並び）
fn maybe(row: &str, src: &str) -> bool {
    let both = |w: &str| row.contains(w) || src.contains(w);
    ["ℚ", "zeta", "surd", "jacobi", "{wp}", "sigma", "{chi}", "{pi}_", "H_", "b_", "H}_", "≃", "≅", "≇", "≄", "@deg", "{deg}", "delta}", "∂", "{Gal}", "N_(", "{Tr}", "最小多項式", "{Irr}", "phi (", "は連続", "E'", "@diff(k)", "[ℝ:", "[ℂ:", "@ind(", "{vec_F}", "C(", "C^(0)(", "{Phi}_", "は代数的", "は超越数", "次数は", "∂D", "は単連結", "は可縮", "{ns}", "{sd}", "@diff(x) y", "@diff( ", "@intset("].iter().any(|w| row.contains(w))
        || ["jacobi", "は連続", "@arrow", "→", "'", "{gamma}", "{wp}"].iter().any(|w| src.contains(w))
        || (both("sqrt") || ["surd", "{Gal}", "ℚ(", "pi i"].iter().any(|w| src.contains(w))) && row.contains('=')
        || row.contains('[') && row.contains(':')
        || src.contains("surd") || src.contains('ℚ')
        || src.contains("]=@int(")
        || super::given_rows::maybe(row, src)
}

/// これから読む行 `rows` を開く。返すのは、書き足した一覧（変わらなければ None）
pub(crate) fn open(src: &str, rows: &mut [String], params: &Params) -> Read {
    if crate::implicit_maps::fragment() {
        return Ok(None);
    }
    let mut changed = None;
    for k in 0..rows.len() {
        let row = rows[k].trim().to_string();
        if row.is_empty() || !maybe(&row, src) || row.contains('\n') || crate::derivatives::answered(&row).is_some() || crate::exact::convert::is_written_row(&row) {
            continue;
        }
        let mut lines: Vec<String> = src.lines().map(|l| l.trim().to_string()).collect();
        // 範囲を書いていない曲線
        let mut notes = Vec::new();
        if let Some(now) = super::fixed_points::ranged(&row, &Sheet::new(params, &lines, &[]), &mut notes) {
            changed = Some(now.join("\n"));
            lines = now;
        }
        let sheet = Sheet::new(params, &lines, std::slice::from_ref(&rows[k]));
        let mut done = None;
        for step in STEPS {
            crate::derivatives::used();
            let mut own = Vec::new();
            if let Some(new) = crate::textbook::letter_rows::aside(|| step(&row, &sheet, &mut own))? {
                notes.append(&mut own);
                done = Some((new, crate::derivatives::used()));
                break;
            }
        }
        if done.is_none() {
            super::given_rows::defining(&row, &sheet, &mut notes);
        }
        match done {
            Some((new, names)) => {
                crate::derivatives::told_with(&new, notes, names);
                rows[k] = new;
            }
            None if !notes.is_empty() => crate::derivatives::told_with(&row, notes, Vec::new()),
            None => {}
        }
    }
    Ok(changed)
}
