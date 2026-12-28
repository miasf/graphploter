//! 順序と履歴を忘れない展開: 道の反復積分（[`paths`]）・遅れの積（[`lags`]）・順番のある指数と行列のべきの和（[`orders`]）・
//! 遠くから見た電荷（[`poles`]）。計算の芯は `core/fieldnum`（`path_words`・`ordered`・`multipole`）。
//!
//! # 見せ方の共通の決まり
//!
//! 式の行はふだん今までどおりに描き、行の下の 1 つのボタンで、同じ図の場所を展開の図に替える（[`open_button`]）。展開の図は、
//! 元の式・選んだ 1 項・足した所まで・元との差（[`Show`]）を、⚙ の 1 つの欄で切り替える。範囲・色の帯・目盛りは 4 つで同じ。
//!
//! | ⚙ の鍵 | 意味 |
//! |---|---|
//! | `exopen` | 展開の図を出すか |
//! | `exshow` | `whole` 元の式・`term` 選んだ 1 項・`sum` 足した所まで・`rest` 元との差 |
//! | `exn` | 項の番号（次数） |
//! | `exat` | 遅れの積の時刻 |
//! | `excx`・`excy` | 電荷を見る中心 |
//! | `exswap` | 順番のある指数の、交換した差の矢印を出すか |
//!
//! 有限個の項の和は、いつでも計算できる多項式で、無限個の和が元の値に近づくか（収束）は別のこと。注の文もそのように分けて書く。

pub(crate) mod lags;
pub(crate) mod orders;
pub(crate) mod paths;
pub(crate) mod poles;

use super::{Row, Shaped};
use crate::scene::{Act, Action, Scene};

/// 展開の 4 つの見方
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Show {
    Whole,
    Term,
    Sum,
    Rest,
}

impl Show {
    pub(crate) fn of(row: &Row) -> Show {
        match row.settings.text("exshow") {
            Some("whole") => Show::Whole,
            Some("term") => Show::Term,
            Some("rest") => Show::Rest,
            _ => Show::Sum,
        }
    }
}

/// 項の番号（⚙ の `exn`。無ければ `default`）
pub(crate) fn order(row: &Row, default: usize) -> usize {
    row.settings.number("exn", default as f64).round().clamp(0.0, 1e6) as usize
}

pub(crate) fn opened(row: &Row) -> bool {
    row.settings.on("exopen", false)
}

/// 行の下の、展開の図を開く・閉じるボタン。位置が動かないように、開いた後も同じ 1 つ
pub(crate) fn button(open: bool, label: &str) -> Action {
    let (label, to) = if open { ("元の図に戻す", "false") } else { (label, "true") };
    Action { label: label.into(), what: Act::Set("exopen".into(), to.into()) }
}

/// 桁をそろえた数（スライダーで値が変わっても、文の長さが変わらない）
pub(crate) fn even(v: f64) -> String {
    if !v.is_finite() {
        return "値なし".into();
    }
    if v != 0.0 && !(1e-4..1e6).contains(&v.abs()) {
        return super::random::short(v);
    }
    let v = (v * 1e4).round() / 1e4 + 0.0;
    format!("{}{:.4}", if v < 0.0 { '−' } else { '\u{2007}' }, v.abs())
}

/// 形で見つける行: 道の反復積分と、入力が並びの遅れの積（並びより後の番号では値が無いので、閉じていても自分で描く）
pub(crate) fn row(row: &Row) -> Result<Shaped, String> {
    if lags::listed(row) {
        let Some(mut scene) = lags::scene(row)? else { return Ok(Shaped::No) };
        scene.actions.push(button(opened(row), GRID));
        return Ok(Shaped::Scene(scene));
    }
    paths::row(row)
}

const GRID: &str = "効いた組を格子で見る";

/// 機能が答えを決めた後の行に、展開のボタンか、展開の図を付ける（[`super::row`] が呼ぶ）
pub(crate) fn decorate(row: &Row, feature: &'static str, shaped: Shaped) -> Result<(&'static str, Shaped), String> {
    let (label, made): (&str, Option<Scene>) = if feature == "product_integral" && matches!(shaped, Shaped::Scene(_)) || orders::mentioned(row.source) {
        ("順に開いた和で見る", orders::scene(row)?)
    } else if matches!(shaped, Shaped::No) && poles::mentioned(row.source) {
        ("遠くから見た近似を出す", poles::scene(row)?)
    } else if matches!(shaped, Shaped::No) && lags::mentioned(row.source) {
        (GRID, lags::scene(row)?)
    } else {
        return Ok((feature, shaped));
    };
    // 形の合わない行は、今までのまま
    let Some(mut scene) = made else { return Ok((feature, shaped)) };
    if opened(row) {
        scene.actions.push(button(true, label));
        return Ok(("histories", Shaped::Scene(scene)));
    }
    // 誤りの文の行は、閉じていても自分で描く
    if scene.problem.is_some() {
        scene.actions.push(button(false, label));
        return Ok(("histories", Shaped::Scene(scene)));
    }
    Ok(match shaped {
        Shaped::Scene(mut s) => {
            s.actions.push(button(false, label));
            (feature, Shaped::Scene(s))
        }
        Shaped::No => ("histories", Shaped::Over(Scene { actions: vec![button(false, label)], ..Scene::default() })),
        other => (feature, other),
    })
}
