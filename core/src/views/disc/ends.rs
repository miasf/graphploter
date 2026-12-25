//! 数直線の見方の、収束する範囲の端の点（issue 126）: 収束するなら、絶対収束か条件収束かと和の値、発散するなら、どう決まらないか
//! （±∞ へ・決まった値を行き来・振れ幅が縮まない）。
//!
//! 収束するか発散するかは [`crate::exact::circle`] の答えのまま。和の値は厳密値の道で求め、はじめの項の和と離れていれば出さない。
//! 発散のしかたは、はじめの [`SEEN`] 項の並びから言う

use super::read::Series;
use crate::exact::circle::{number, Circle, Edge, Verdict};
use crate::exact::latex;
use crate::expand::Expander;

/// 発散のしかたと、和の値の確かめに見る項の数
const SEEN: usize = 400;

/// 端 `at`（向き `turn`。0 が右、½ が左）の文
pub(super) fn told(x: &mut Expander, series: &Series, c: &Circle, turn: f64, at: f64) -> String {
    let (verdict, why) = c.judge(turn);
    let head = format!("{} = {} では", super::shown(&series.letter), number(at));
    let sums = sums(x, series, c.value(), turn);
    let more = match verdict {
        Verdict::Unknown => return format!("{head}{}（{why}）", super::verdict(verdict)),
        Verdict::Converges => {
            // 証明した絶対収束だけを「絶対」と言う
            let how = match (&c.edge, c.proven) {
                (Edge::All, true) => "絶対収束",
                (Edge::Except(_), true) => "条件収束",
                _ => "収束",
            };
            return match sum_at(x, series, at, &sums) {
                Some(t) => format!("{head}{how}し、和は ${t}$（{why}）"),
                None => format!("{head}{how}します（{why}）"),
            };
        }
        Verdict::Diverges => way(&sums),
    };
    match more {
        Some(t) => format!("{head}発散: {t}（{why}）"),
        None => format!("{head}{}（{why}）", super::verdict(verdict)),
    }
}

/// 端での、はじめの項からの和 $S_1,S_2,\dots$（実数でなければ空）
fn sums(x: &mut Expander, series: &Series, radius: f64, turn: f64) -> Vec<f64> {
    let left = turn != 0.0;
    let mut total = 0.0;
    let mut out = Vec::new();
    for (e, u) in series.units(x, SEEN, radius) {
        if u.im != 0.0 || !u.re.is_finite() {
            return Vec::new();
        }
        total += if left && e % 2 != 0 { -u.re } else { u.re };
        out.push(total);
    }
    out
}

/// 和の厳密値（LaTeX）。項が交互の和でも、隣り合う 2 つの部分和の平均は和に近い。それと離れていれば出さない
fn sum_at(x: &Expander, series: &Series, at: f64, sums: &[f64]) -> Option<String> {
    let [.., a, b] = sums else { return None };
    // 端が √2 のような数だと、丸めた数での和になるので出さない
    if (64.0 * at).fract() != 0.0 {
        return None;
    }
    let t = crate::exact::term_of(&series.at(at), x.params)?;
    let (re, im) = crate::exact::ball::value(&t, 64).ok()?.to_f64();
    let near = (0.5 * (a + b) - re).abs() <= 0.02 * (1.0 + re.abs());
    (im == 0.0 && near).then(|| latex::to_latex(&t, &latex::Style::default()))
}

/// 発散のしかた
fn way(sums: &[f64]) -> Option<String> {
    let n = sums.len();
    if n < SEEN / 2 {
        return None;
    }
    let tail = &sums[n / 2..];
    let steps: Vec<f64> = tail.windows(2).map(|w| w[1] - w[0]).collect();
    if steps.iter().all(|d| *d >= 0.0) {
        return Some("部分和が +∞ へ増え続けます".into());
    }
    if steps.iter().all(|d| *d <= 0.0) {
        return Some("部分和が −∞ へ減り続けます".into());
    }
    let size = tail.iter().fold(1.0f64, |m, v| m.max(v.abs()));
    let turns = (2..=4).find(|p| tail.iter().zip(&tail[*p..]).all(|(a, b)| (a - b).abs() <= 1e-9 * size));
    Some(match turns {
        Some(p) => format!("部分和が {} をくり返して、1 つに決まりません", sums[..p].iter().map(|v| number(*v)).collect::<Vec<_>>().join("・")),
        None => "部分和の振れ幅が 0 に縮まず、1 つに決まりません".into(),
    })
}
