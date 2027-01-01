//! 無限の側（文書 42 の ST9）の行: 段で決めた集合の極限・$p$ 進・可算個の直積・濃度・順序数・逆極限。
//!
//! 1 つの読み方が 1 つのファイル。どれも、自分の記号が文に無ければすぐ [`Shaped::No`] を返す。有限の図で全体を表したことにせず、
//! 示せない文は「決められません」と理由を言う（文書 42 の D6）

use super::{Row, Shaped};
use crate::scene::Scene;

pub(crate) mod cardinals;
mod inverse;
pub(crate) mod ordinals;
pub(crate) mod padic;
pub(crate) mod products;
pub(crate) mod stages;
mod tree;

/// 上から順に試す
const READERS: &[super::ViewFn] = &[stages::row, padic::row, inverse::row, products::row, cardinals::row, ordinals::row];

pub fn row(row: &Row) -> Result<Shaped, String> {
    for f in READERS {
        match f(row)? {
            Shaped::No => {}
            s => return Ok(s),
        }
    }
    Ok(Shaped::No)
}

/// 濃度・順序数の文か（$\aleph_0<2^{\aleph_0}$ を分割の端、$\omega\in\omega+1$ を選んだ元の宣言と、引き受けさせない。`views::claimed_by` から）
pub(crate) fn owns(line: &str, params: &crate::eval::Params, lines: &[&str]) -> bool {
    line.starts_with("{aleph}_") && !line.contains(['…', '⋯']) && !line.contains("_(n)") || line.contains("{omega}") && ordinals::ours(line, params, lines)
}

/// 真偽の文だけの行
pub(in crate::views) fn truth(v: bool, why: &str) -> Scene {
    let mut s = Scene::new(if v { "成り立つ（真）" } else { "成り立たない（偽）" });
    if !why.is_empty() {
        s.note(why);
    }
    s
}

/// 計算エンジンの文を、説明に出す形に（`(-((1)/(n)),((1)/(n)))` は `(−1/n, 1/n)`）
pub(in crate::views) fn tidy(text: &str) -> String {
    let mut t = text.trim().to_string();
    // 分数 ((a)/(b)) の、かたまり 1 つずつの括弧
    while let Some(k) = t.find("((") {
        let Some(end) = super::set_of_sets::matching(&t[k..]).map(|e| k + e) else { break };
        let inner = &t[k + 1..end];
        let parts = inner.split_once(")/(").map(|(a, b)| (a.trim_start_matches('(').to_string(), b.trim_end_matches(')').to_string()));
        let plain = |s: &str| s.chars().all(char::is_alphanumeric);
        match parts {
            Some((a, b)) if plain(&a) && plain(&b) => t.replace_range(k..=end, &format!("{a}/{b}")),
            _ => break,
        }
    }
    super::set_of_sets::quoted(&t).replace("^(ℕ)", "^ℕ").replace('-', "−").replace(',', ", ").replace('*', "·").split_whitespace().collect::<Vec<_>>().join(" ")
}

/// 決められない行（理由）
pub(in crate::views) fn open(why: &str) -> Scene {
    Scene::new(format!("真偽は決められません（{why}）"))
}
