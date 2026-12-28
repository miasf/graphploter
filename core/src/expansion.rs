//! 多項式で展開した行の、見せ方と収束する範囲。
//!
//! 計算（係数）は、今ある `@taylor`（[`crate::expand`]）。ここは、その行の
//!
//! - [`view`]: 元の式・選んだ 1 項・足した所まで・元との差、の切り替え（⚙ の 1 つの欄）と、中心のつまみ
//! - [`reach`]: 無限に足したときに収束する範囲（いちばん近い特異点まで）。有限個の項の多項式とは別のこと
//! - [`powers`]: 別の関数の差の冪 $\sum c_k(\varphi(x)-\varphi(a))^k$ での展開

pub(crate) mod powers;
pub(crate) mod reach;
pub(crate) mod view;

/// 説明の多項式の頭 `T₃(x, y) = …` を、選んだ項だけのときの言葉に
pub(crate) fn part_text(text: String, n: usize, least: usize, only: &Option<Vec<usize>>) -> String {
    let what = match only {
        Some(a) => format!("({}) 次の混合項だけ", a.iter().map(usize::to_string).collect::<Vec<_>>().join(", ")),
        None if least == 0 => return text,
        None if least == n => format!("{n} 次の項だけ"),
        None => format!("{least} 次から {n} 次の項だけ"),
    };
    match text.split_once(" = ") {
        Some((_, t)) => format!("{what} = {t}"),
        None => text,
    }
}
