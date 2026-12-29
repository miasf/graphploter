//! 像の 1 点に、元の点がいくつ来ているか（⚙「元の点を見る」・行の下の同じ名前のボタン）。
//!
//! 行の絵（数直線の点・平面の点・分布の棒）は変えず、その上に重ねる。集合の要素の数え方も変えない（重なりは 1 つ）。
//!
//! - 有限個の元（[`read`]・[`board`]）: 元の点を下の段に並べ、像へ矢印を引く。像の点を 1 つたたくと、来る元が全部光り、個数・
//!   （どの元も同じ確率としたときの）確率・⚙ に書いた重みの和が図の中に出る。重みは負でもよい（和が 0 でも、来る点は 0 個とは限らない）
//! - 関係の合成 $S\circ R$: 成り立つ組をたたくと、理由になる間の点の全部。集合の漸化式の段 $X_n$: その点へ合流した道の全部
//! - 区間からの写像・乱数の量 $Y=g(X)$（[`line`]・[`folded`]）: つかめる $y$ へ来る元と、個数の段・密度の曲線・$P(Y\le y)$
//!
//! ⚙ の鍵: `fibre`（入り切り）・`fibat`（たたいた点か組の番号）・`fiby`（区間からの写像の $y$）・`fibw`（重みの式）。
//! 説明は、注でなく図の中の札にする（押しても、スライダーを動かしても、式の一覧の行の位置が動かない）。
//! テストは `core/tests/view_fibres.rs`

mod board;
pub(crate) mod folded;
pub(crate) mod line;
mod read;

use super::setmath::Num;
use super::{Row, Shaped};
use crate::parser::Expr;
use crate::scene::{Act, Action, Scene};
use read::Found;

pub(super) const ON: &str = "fibre";
const AT: &str = "fibat";
const PLACE: &str = "fiby";
const WEIGHT: &str = "fibw";

fn point_text(p: &[Num]) -> String {
    super::point_words(p)
}

fn number_text(n: &Num) -> String {
    super::point_words(std::slice::from_ref(n))
}

/// 数・点の、計算エンジンの文
fn written(p: &[Num]) -> Result<String, String> {
    super::set_of_sets::Item::Point(p.to_vec()).written().ok_or_else(|| "分数で書けない点があるので、道をたどれません".into())
}

/// 重みの式の、説明に出す文
fn shown(e: &Expr, _names: &[String]) -> String {
    crate::ellipsis::show::plain(e)
}

/// 上に重ねる絵を、行の絵に足す
fn together(mut a: Scene, b: Scene) -> Scene {
    a.lines.extend(b.lines);
    a.points.extend(b.points);
    a.arrows.extend(b.arrows);
    a.labels.extend(b.labels);
    a.handles.extend(b.handles);
    a.actions.extend(b.actions);
    b.notes.into_iter().for_each(|n| a.note(n));
    a
}

/// 図（読めない行は None）
fn picture(row: &Row, on: bool) -> Option<Scene> {
    let mut s = Scene::default();
    let found = read::find(row);
    let random = if found.is_none() { super::random::folded_row(row) } else { None };
    if found.is_none() && random.is_none() {
        return None;
    }
    s.actions.push(Action { label: if on { "元の点をしまう" } else { "元の点を見る" }.into(), what: Act::Set(ON.into(), if on { "false" } else { "true" }.into()) });
    if !on {
        return Some(s);
    }
    let sliders = crate::expand::sliders();
    let text = row.settings.text(WEIGHT).map(str::trim).filter(|t| !t.is_empty());
    let mut draw = || -> Result<(), String> {
        let board = match (&found, &random) {
            (Some(Found::Finite(m)), _) => {
                let weight = text.map(|t| crate::parser::parse_with(t, &crate::expand::names()).map_err(|e| format!("重みの式を読めません: {e}"))).transpose()?;
                let name = text.map(|t| crate::own_letters::plain(t).replace('-', "−")).unwrap_or_default();
                read::arrows(m, weight.as_ref().map(|e| (e, name.as_str())), &sliders)?
            }
            (Some(Found::Compose(r, t)), _) => read::composed(r, t, &sliders)?,
            (Some(Found::Stage(name, k)), _) => read::stages(name, *k, &sliders)?,
            (Some(Found::Interval(m, set)), _) => return line::from_set(row, &mut s, m, set),
            (None, Some((g, var, law))) => return line::draw(row, &mut s, g, var, law, false),
            (None, None) => return Ok(()),
        };
        board::draw(&board, row, &mut s);
        Ok(())
    };
    if let Err(why) = draw() {
        s.note(why);
    }
    Some(s)
}

/// 行の絵に、ボタンと図を足す（`mod.rs` の [`super::row`] から）
pub(super) fn attach(row: &Row, feature: &'static str, shaped: Shaped) -> (&'static str, Shaped) {
    if !row.draw || !matches!(shaped, Shaped::No | Shaped::Scene(_) | Shaped::Over(_) | Shaped::Rewrite(_)) {
        return (feature, shaped);
    }
    // どの機能の行でもなければ、機能の名前は空
    let feature = if matches!(shaped, Shaped::No) { "" } else { feature };
    // 写像・商・集合の集合の行には、もう矢印の図がある
    if !matches!(feature, "" | "lines" | "numbers" | "setmath" | "families" | "family" | "random" | "general") {
        return (feature, shaped);
    }
    let on = row.settings.on(ON, false);
    let Some(s) = crate::expand::trial(|| picture(row, on)) else { return (feature, shaped) };
    let own = if feature.is_empty() { "fibres" } else { feature };
    match shaped {
        Shaped::No => ("fibres", Shaped::Over(s)),
        Shaped::Scene(a) => (own, Shaped::Scene(together(a, s))),
        Shaped::Over(a) => (own, Shaped::Over(together(a, s))),
        Shaped::Rewrite(t) => (own, Shaped::Recast(t, s)),
        other => (feature, other),
    }
}
