//! 無限の側（文書 42 の ST9）の行: 段で決めた集合の極限・$p$ 進・可算個の直積・濃度・順序数・逆極限。
//!
//! 1 つの読み方が 1 つのファイル。どれも、自分の記号が文に無ければすぐ [`Shaped::No`] を返す。有限の図で全体を表したことにせず、
//! 示せない文は「決められません」と理由を言う（文書 42 の D6）

use super::{Row, Shaped};
use crate::scene::Scene;

pub(crate) mod padic;
pub(crate) mod stages;
mod tree;

/// 上から順に試す
const READERS: &[super::ViewFn] = &[stages::row, padic::row];

pub fn row(row: &Row) -> Result<Shaped, String> {
    for f in READERS {
        match f(row)? {
            Shaped::No => {}
            s => return Ok(s),
        }
    }
    Ok(Shaped::No)
}

/// 真偽の文だけの行
pub(super) fn truth(v: bool, why: &str) -> Scene {
    let mut s = Scene::new(if v { "成り立つ（真）" } else { "成り立たない（偽）" });
    if !why.is_empty() {
        s.note(why);
    }
    s
}

/// 決められない行（理由）
pub(super) fn open(why: &str) -> Scene {
    Scene::new(format!("真偽は決められません（{why}）"))
}
