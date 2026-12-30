//! 複素数の座標が 2 つ以上ある零点の集合の行。中身は [`crate::varieties`]。

use super::*;

pub(super) fn read(page: &Page, rows: &[String]) -> Result<Edit, String> {
    let mut edit = Edit::default();
    for (r, row) in rows.iter().enumerate() {
        if let Some((text, told)) = crate::varieties::row(page, row)? {
            edit.rows.push((r, text, told));
        }
    }
    // 正確に決まる形に直せる定義の行（解が有限個の偏角の方程式の集合・{t(1,i) ∣ t∈ℂ}）
    for (k, line) in page.lines.iter().enumerate() {
        if let Some(text) = crate::varieties::definition(page, line) {
            edit.lines.push((k, text));
        }
    }
    Ok(edit)
}
