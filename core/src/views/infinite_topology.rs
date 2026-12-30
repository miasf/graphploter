//! 無限の直積・逆極限・コンパクトの行: 教科書の言葉のまま書いた位相の主張。
//!
//! | ファイル | 行 |
//! |---|---|
//! | [`words`] | 行の終わりの言葉 $\dots\text{ はコンパクト}$・`is closed`・「箱の位相で開」を、主語・位相・性質に分ける |
//! | [`line`] | 数直線の集合がコンパクト・開・閉・有界・連結か（平面は、条件の形から言えるときだけ） |
//! | [`spaces`] | 可算個の直積 $\prod X$ の部分集合 $\{x\mid x_1=1\}$・$\{x\mid\forall n,x_n=0\}$ が開か・閉か・コンパクトか |
//! | [`sequences`] | 数列の列 $x^{(n)}=(\frac1n,\frac1n,\dots)$ が、直積の位相・箱の位相で収束するか |
//! | [`quotients`] | 写像の値で決めた関係の商のうち、行が足りないもの |
//! | [`inverse`] | 縮んでいく区間の逆極限 $\varprojlim X_n$ |
//! | [`direct`] | 広がっていく区間・$\frac1{m^n}\mathbb Z$ の帰納極限 $\varinjlim X_n$ |
//! | [`terms`] | 番号 $n$・座標 $k$ の一般項の読み（並べた項から決めるときは、読んだ式を行に書く） |
//!
//! 証明器ではない。決まる形だけを決め、ほかは [`open`] で理由を言う。自分の言葉・記号が文に無ければ、すぐ帰る

use super::unbounded::{open, truth};
use super::{Row, Shaped};

mod connected;
mod direct;
mod inverse;
mod quotients;
mod line;
mod sequences;
mod spaces;
mod terms;
mod words;

/// 今の式の一覧の行
fn lines() -> Vec<String> {
    crate::expand::current_defs().views.lines().iter().map(|l| l.trim().to_string()).collect()
}

/// 集合の名前 1 つなら、その名前（ℝ・ℤ などの記号は名前でない）
fn named(text: &str) -> Option<String> {
    super::set_of_sets::name_of(text).filter(|n| !n.starts_with(['ℝ', 'ℤ', 'ℕ', 'ℚ', 'ℂ', '∅']))
}

/// 番号の文字の、上付き・下付きの字（無い字は n のもの）
fn small(n: &str) -> (&'static str, &'static str) {
    match n {
        "k" => ("ᵏ", "ₖ"),
        "m" => ("ᵐ", "ₘ"),
        "j" => ("ʲ", "ⱼ"),
        "i" => ("ⁱ", "ᵢ"),
        _ => ("ⁿ", "ₙ"),
    }
}

/// 決められない形（どの担当でも同じ言い方）
fn unknown(why: &str) -> Shaped {
    Shaped::Scene(open(&format!("この形はまだ決められません。{why}")))
}

/// 真偽か、決められない理由
fn told(v: Option<bool>, why: &str) -> Shaped {
    v.map_or_else(|| unknown(why), |v| Shaped::Scene(truth(v, why)))
}

pub fn row(row: &Row) -> Result<Shaped, String> {
    let text = row.source;
    // 空の添字の直積 ∏_{i∈∅}A_i（textbook/empty_index.rs）
    if text == crate::textbook::EMPTY_PRODUCT {
        let mut s = crate::scene::Scene::new("1 点の集合（空の組 () だけ）");
        s.note("∏ の元は、どの添字 i にも Aᵢ の元を 1 つずつ選ぶ並びです。添字が無いので、何も選ばない並びが 1 つだけあります");
        return Ok(Shaped::Scene(s));
    }
    if text.starts_with(crate::textbook::KERNEL) {
        return quotients::row(row);
    }
    if text.contains("@colim(") {
        return direct::row(row);
    }
    if text.contains("@invlim(") {
        return inverse::row(row);
    }
    if let Some(s) = words::read(text) {
        // 数列の列の収束
        if s.trait_ == words::Trait::Converges {
            return sequences::said(row, &s);
        }
        return match spaces::said(row, &s)? {
            Shaped::No => line::said(row, &s),
            s => Ok(s),
        };
    }
    for f in [sequences::row, inverse::written, spaces::row, spaces::member_row, line::row] {
        match f(row)? {
            Shaped::No => {}
            s => return Ok(s),
        }
    }
    Ok(Shaped::No)
}
