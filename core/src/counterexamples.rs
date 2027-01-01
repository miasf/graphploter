//! 上の行を条件にした主張が成り立たないとき、反例を挙げて「偽」と言う段。
//!
//! ほかの段は、主張が正しければ証明して「真」と言うのに、正しくなければ、図・「変数 'a' はここでは使えません」・
//! 「決められません」のまま何も言わないことがあった（$x+y=5,\ xy=6$ の下の $x^2+y^2=12$）。
//! [`crate::equation::compile_with`] の終わりで呼び、**真偽を言わなかった行だけ**を受ける。
//!
//! | 行 | 答え | 置き場 |
//! |---|---|---|
//! | 誤り・「決められません」の行で、条件（上の行か、行の中の ∀・⇒）のあるもの | 成り立たない（偽）。反例: … | [`points`] |
//! | 陰関数・不等式の領域の図になる行で、上の行が同じ座標の条件のもの | 図はそのまま、注に偽と反例 | [`points`] |
//! | $y=x^3$・$xy=1$ の下の $\frac{dy}{dx}=2x^2$ | 図はそのまま、注に解かどうかと反例 | [`slopes`] |
//! | 決めた関数の微分方程式・合成・加法定理の形の書き間違い | 図はそのまま、注に「恒等式としては偽」 | [`identities`] |
//! | 決めていない $f$ の公式 $\lim\frac2n\sum f(\frac kn)=\int_0^1f$ | $f$ への条件と、満たさない例 | [`instances`] |
//!
//! - 反例は、条件を全部満たし、両辺の値がある点だけ。数値で大きく外れたときだけ偽と言う（真とは言わない）
//! - 読めない行が同じ文字の条件にあれば、何も言わない
//! - 文字を求める方程式（$x^2+y^2=1$・条件の無い $a^2-3a+2=0$・2 本目の直線 $x-y=2$）を偽と言わない。
//!   条件を満たす点が曲線や領域で、等式の片側が数だけのときは、次の条件かもしれないので何も言わない

use crate::equation::{Plot, Space};
use crate::eval::Params;
use std::cell::Cell;

mod identities;
mod instances;
mod points;
mod slopes;

thread_local! {
    static INSIDE: Cell<bool> = const { Cell::new(false) };
}

/// 調べる行と、その上の行（どちらも書いたまま）
#[derive(Debug, Clone)]
pub(crate) struct Asked {
    row: String,
    above: Vec<String>,
    /// 一覧の全部
    src: String,
}

/// 読む前に、書いたままの行を取っておく（読む間に、ほかの行の読み込みで消えるため）
pub(crate) fn asked(source: &str) -> Option<Asked> {
    if INSIDE.with(Cell::get) {
        return None;
    }
    crate::late::given(source).map(|(row, above, src)| Asked { row: row.trim().to_string(), above, src }).filter(|a| a.row.len() < 600 && a.above.len() < 40)
}

fn inside<T>(f: impl FnOnce() -> T) -> T {
    let before = INSIDE.with(|i| i.replace(true));
    let out = crate::expand::recorded(|| crate::expand::isolated(f)).0;
    INSIDE.with(|i| i.set(before));
    out
}

/// ほかの段が長くかかる（止まらない）形の文の、すぐ分かる反例
pub(crate) fn early(asked: Option<&Asked>, params: &Params) -> Option<Result<Plot, String>> {
    let asked = asked?;
    if !asked.row.starts_with("@forall(") || !asked.row.contains('⇒') {
        return None;
    }
    let heavy = points::heavy(&asked.row);
    if !heavy && !asked.row.contains("@int(") {
        return None;
    }
    inside(|| if heavy { points::refuted(asked, params, false) } else { points::whole_numbers(&asked.row, params) }).map(|f| answer(f, params))
}

/// 所属の否定 $A\notin\mathbb R^{2\times2}$ が読めないとき、所属の文が真なら偽
fn negated(asked: &Asked, params: &Params, space: &Space) -> Option<Found> {
    let row = &asked.row;
    if row.matches('∉').count() != 1 || row.contains(['⇒', '⇔', '∧', '∨', '¬', '=', '<', '>', ';', '⦃', '≠']) {
        return None;
    }
    let told = instances::kind(&asked.above.join("\n"), &row.replace('∉', "∈"), params, space);
    instances::restored(asked, params);
    let told = told?;
    told.starts_with("成り立つ（真）").then(|| Found { kind: "成り立たない（偽）。左辺は、右辺の集合の元です".into(), used: Vec::new() })
}

/// 見つけた答え
struct Found {
    /// 「成り立たない（偽）。反例: …」
    kind: String,
    /// 使ったスライダー
    used: Vec<String>,
}

/// もう真偽か、解かどうかを言ったか
fn told(t: &str) -> bool {
    ["（真", "（偽", "は偽", "の解です", "解ではありません", "恒等式"].iter().any(|w| t.contains(w))
}

pub(crate) fn settled(read: Result<Plot, String>, asked: Option<Asked>, params: &Params, space: &Space) -> Result<Plot, String> {
    let Some(asked) = asked else { return read };
    let kind = match &read {
        Ok(p) => crate::expand::kind_label().or_else(crate::expand::def_line_label).unwrap_or_else(|| p.kind_label()),
        Err(_) => String::new(),
    };
    if kind.starts_with("成り立つ（真）") {
        return contradicted(read, &kind);
    }
    if told(&kind) || crate::expand::noted(&|n| told(n)) {
        return read;
    }
    let Ok(plot) = &read else {
        // 誤りの行
        let err = read.as_ref().err().map(String::as_str).unwrap_or_default();
        if asked.row.contains('∉') {
            return inside(|| negated(&asked, params, space)).map_or(read, |f| answer(f, params));
        }
        if !letters_missing(err) {
            return read;
        }
        let found = inside(|| points::refuted(&asked, params, false).or_else(|| instances::refuted(&asked, err, params, space)));
        return found.map_or(read, |f| answer(f, params));
    };
    if kind.contains("決められません") {
        let every = crate::expand::noted(&|n| n.contains("∀ が省かれていると読みました"));
        return match inside(|| points::refuted(&asked, params, every)) {
            Some(found) => {
                crate::expand::clear_notes();
                answer(found, params)
            }
            None => read,
        };
    }
    let note = if kind.starts_with("常微分方程式の解曲線") {
        inside(|| slopes::note(&asked, params))
    } else if kind.starts_with("陰関数") || kind.starts_with("不等式の領域") || matches!(plot, Plot::Implicit { from: None, .. }) {
        inside(|| points::note(&asked, params).or_else(|| identities::note(&asked, params)))
    } else {
        None
    };
    if let Some(n) = note {
        crate::expand::add_note(&n);
    }
    read
}

fn answer(found: Found, params: &Params) -> Result<Plot, String> {
    crate::expand::note_params(&found.used);
    // スライダーの今の値での答えであることを、ほかの段（`judge::report`）と同じ書き方で断る
    let when: Vec<String> = found.used.iter().filter_map(|n| params.get(n).map(|v| format!("{} = {}", crate::expand::screen_name(n), v.re))).collect();
    let when = if when.is_empty() { String::new() } else { format!("（{} のとき）", when.join("、")) };
    crate::expand::set_kind(match found.kind.strip_prefix("成り立たない（偽）") {
        Some(rest) => format!("成り立たない（偽）{when}{rest}"),
        None => format!("{}{when}", found.kind),
    });
    Ok(Plot::Multi(Vec::new()))
}

/// 値の決まっていない文字・関数のための誤りか（書き方の誤りには、答えを出さない）
fn letters_missing(err: &str) -> bool {
    ["はここでは使えません", "表示中の座標（", "が決まっていません", "の作用域の中の等式は、まだ描けません"].iter().any(|w| err.contains(w))
}

/// 名前を決め直した行（$L=D-A$ の下の $L=\begin{pmatrix}\dots\end{pmatrix}$）: 自分どうしを比べて真と言ったのに、上の行からは偽と分かっているもの
fn contradicted(read: Result<Plot, String>, kind: &str) -> Result<Plot, String> {
    const HEAD: &str = "上の行だけから見ると: 成り立たない（偽）";
    if kind != "成り立つ（真）" {
        return read;
    }
    let Some(why) = crate::expand::notes().into_iter().find(|n| n.starts_with(HEAD)) else { return read };
    crate::expand::clear_notes();
    crate::expand::set_kind(why.trim_start_matches("上の行だけから見ると: ").to_string());
    read
}
