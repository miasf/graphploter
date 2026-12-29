//! テンソルの階数と分解。計算の芯は `fieldnum::tensor_ranks`（形と行優先の成分を受ける手順。証明の筋道もそこに書いた）で、
//! ここは成分の数（有理数・根号・虚数単位）をちょうどのまま通し、答えを文にする。
//!
//! | ファイル | 中身 |
//! |---|---|
//! | [`surds`] | 成分の数の体 |
//! | [`answers`] | 階数・展開・超行列式・分解の答えの文 |
//! | [`expr`] | $a\otimes b\otimes c+\cdots$ の式の、ちょうどの成分（文字 h を残したまま） |
//! | [`stated`] | 定義の式のまま書いた行（$\exists a,b,c,\ T=a\otimes b\otimes c$・$\forall\varepsilon\,\exists S$） |
//! | [`forms`] | 斉次多項式の等式・成分で書いた和・断面の束の行列式 |
//! | [`rows`] | 式の一覧の行の読み（`rank(T)`・`Det(T)`・$T_{(1)}$・$\lim_{h\to0}$） |
//! | [`pictures`] | 特異値・近づく列・HOSVD・TT・探した分解の図 |
//!
//! 階数には種類があるので、文ではいつも名前を付ける: **CP 階数**（単純テンソルの和の、いちばん少ない項の数。体で変わる）・
//! **展開の階数**（軸ごとに広げた行列の階数の並び）・**境界階数**（いくらでも近くまで行ける項の数）・**TT の内部の次元**。
//! 軸の数・軸の長さは「階数」と書かない

pub(crate) mod answers;
pub(crate) mod expr;
pub(crate) mod forms;
pub(crate) mod pictures;
pub(crate) mod rows;
pub(crate) mod stated;
pub(crate) mod surds;
#[cfg(test)]
mod tests;

use crate::exact::radical_field::Rad;

/// 答えを出すテンソル: 形と、行優先（後ろの添字がいちばん速く動く）の成分
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Given {
    /// 文に出す名前（`T`。式なら空）
    pub name: String,
    pub shape: Vec<usize>,
    pub items: Vec<Rad>,
}

impl Given {
    /// 数の成分に、実数でないものがあるか
    pub fn complex(&self) -> bool {
        self.items.iter().any(|x| !x.real())
    }

    fn called(&self) -> &str {
        if self.name.is_empty() { "このテンソル" } else { &self.name }
    }

    /// 小数の成分
    fn floats(&self) -> Vec<fieldnum::decompose::C> {
        self.items.iter().map(|x| { let z = surds::approx(x); fieldnum::decompose::C(z.0, z.1) }).collect()
    }
}
