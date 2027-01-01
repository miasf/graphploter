//! 範囲を後ろに書いた、座標でない文字の方程式 $2\cos^2\theta-\cos\theta-1=0\ (0\le\theta<2\pi)$・$t^2-5t+6=0\ (0<t<\frac52)$。
//!
//! 今までは「範囲のどの $\theta$ でも成り立つか」と読んで、方程式を「偽」と言っていた。解が厳密に求まったとき
//! （[`crate::exact::solve::equation_report`]。元の式に入れて確かめてある）だけ、範囲の中の解を答える。
//! 右辺にも文字のある $\sqrt{1-\sin^2\theta}=\cos\theta\ (0\le\theta\le\pi)$ は主張とも読めるので、「いつでも成り立つ式ではない」ことも言う。
//! 範囲のどの値でも成り立つ式・解けない式は、今までの道へ

use crate::derivatives::{answer, Answer};
use crate::exact::term::Term;
use crate::exact::Outcome;
use crate::textbook::Sheet;
use crate::views::choice::greek;
use crate::views::set_of_sets::split;

/// 文に並べる解の数
const LISTED: usize = 12;

pub(super) fn read(line: &str, others: &[&str], sheet: &Sheet) -> Option<String> {
    if line.matches('=').count() > 4 || !line.contains(',') || line.contains(['@', ';', '⦃', '⟦', '∈', '⇒', '⇔', '≠', '∣', '\'', '_', '…']) {
        return None;
    }
    let parts = split(line, |c| c == ',');
    let (equation, range) = parts.split_first()?;
    // 一覧で決めた関数・数を使う式は、今までの道へ
    let used = super::names(equation);
    let [v] = used.as_slice() else { return None };
    let taken = sheet.params.contains_key(v) || sheet.names(v) || crate::expand::is_defined(v) || others.iter().any(|l| super::names(l).contains(v));
    if taken || matches!(v.as_str(), "x" | "y" | "z" | "w" | "r" | "n" | "k" | "m" | "p" | "q") || range.is_empty() || !range.iter().all(|r| super::names(r) == used) {
        return None;
    }
    let (left, right) = equation.split_once('=')?;
    if right.contains('=') || equation.contains(['<', '>', '≤', '≥']) || !super::names(left).contains(v) {
        return None;
    }
    let report = crate::exact::solve::equation_report(line, sheet.params, crate::exact::DEFAULT_WORK / 5)?;
    let Outcome::Found(Term::List(points)) = &report.outcome else { return None };
    let values: Vec<f64> = points.iter().map(|p| crate::exact::ball::value(p, 64).ok().map(|v| v.to_f64().0)).collect::<Option<_>>()?;
    let name = greek(v);
    let claim = super::names(right).contains(v);
    let list = values.iter().take(LISTED).map(|v| crate::critical::num_text(*v)).collect::<Vec<_>>().join("、");
    let solutions = match values.len() {
        0 => "この範囲に実数の解はありません".to_string(),
        n if n > LISTED => format!("この範囲の解は {n} 個: {list}、…"),
        n => format!("この範囲の解は {n} 個: {name} = {list}"),
    };
    let kind = if claim { format!("{name} の、いつでも成り立つ式ではありません（偽）。方程式と読むと、{solutions}") } else { format!("{name} の方程式。{solutions}") };
    Some(answer(Answer { kind, latex: report.latex }))
}
