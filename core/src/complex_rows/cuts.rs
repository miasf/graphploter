//! 零点の集合の切り方・閉路・計量・入力と出力の行。中身は [`crate::views::complex_cuts`]。

use super::*;

pub(super) fn read(page: &Page, rows: &[String]) -> Result<Edit, String> {
    let mut edit = Edit::default();
    for (r, row) in rows.iter().enumerate() {
        if let Some((text, told)) = crate::views::complex_cuts::read(page, row)? {
            edit.rows.push((r, text, told));
        }
    }
    Ok(edit)
}
