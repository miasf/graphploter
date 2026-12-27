//! べき級数の収束半径「$\sum a_n(z-a)^n$ の収束半径」。
//!
//! 級数を読むのは [`crate::views::disc::read`]、半径は [`crate::exact::circle`]（コーシー・アダマールの式 $R=1/\limsup\sqrt[n]{\lvert a_n\rvert}$ を、
//! 係数の増え方から計算したもの）。行の全体がこの言葉なら、収束する範囲も言う答えに、式の中なら値に直す。
//! 数の並びから見積もっただけの半径は、近似と書き、式の中では使わない

use super::*;
use crate::exact::circle::{Circle, Radius};
use crate::exact::term::sub;
use crate::expand::Expander;

const WORDS: [&str; 5] = ["の収束半径", "の 収束半径", "のべき級数の収束半径", "の冪級数の収束半径", "の整級数の収束半径"];

/// 書き方 1 つ: 級数の文の始まりと終わり、言葉の終わり（バイト）
fn find(line: &str) -> Option<(usize, usize, usize)> {
    // Σ… の収束半径
    if let Some((at, w)) = WORDS.iter().filter_map(|w| line.find(w).map(|k| (k, w))).min() {
        let from = crate::views::set_of_sets::split(&line[..at], |c| c == '=').last().map(|p| p.as_ptr() as usize - line.as_ptr() as usize).unwrap_or(0);
        return Some((from, at, at + w.len()));
    }
    // {radius} Σ…・{radius} (Σ…)
    let at = line.find("{radius}")?;
    let from = at + "{radius}".len();
    let to = crate::views::set_of_sets::split(&line[from..], |c| c == '=').first().map_or(line.len(), |p| p.as_ptr() as usize - line.as_ptr() as usize + p.len());
    Some((at, to, to))
}

/// 級数の半径: 値の文（∞ もある）と、見せる文・証明できたか
struct Found {
    radius: Radius,
    proven: bool,
    center: Term,
    letter: String,
}

fn found(series: &str, page: &Page) -> Result<Found, String> {
    // 名前だけなら f(z)
    let name = crate::views::set_of_sets::name_of(series);
    let text = match name.as_deref().and_then(|n| page.function(n).map(|f| (n, f.0))) {
        Some((_, args)) if args.len() == 1 => format!("{}({})", series.trim(), args[0]),
        _ => series.trim().to_string(),
    };
    page.with(&text, |t| {
        let e = crate::parser::parse_with(t, &crate::expand::names()).map_err(|e| e.to_string())?;
        let defs = crate::expand::current_defs();
        let mut x = Expander::new(&defs, page.params);
        let (s, _) = crate::views::disc::read::find(&mut x, &e, false)?;
        let c: Circle = s.circle.clone().ok_or("この級数の収束半径は、まだ計算できません")?;
        Ok(Found { radius: c.radius, proven: c.proven, center: c.center, letter: s.letter })
    })
}

pub(super) fn read(page: &Page, rows: &[String]) -> Result<Edit, String> {
    let mut edit = Edit::default();
    let ours = |l: &str| l.contains("収束半径") || l.contains("{radius}") && l.contains('@');
    if !page.lines.iter().any(|l| ours(l)) {
        return Ok(edit);
    }
    for (k, l) in page.lines.iter().enumerate().filter(|(_, l)| ours(l)) {
        let row = rows.iter().position(|r| r.trim() == l);
        let Some((from, to, end)) = find(l) else { continue };
        let series = &l[from..to];
        let series = series.trim_start_matches("{radius}").trim();
        let after = l[end..].trim().trim_start_matches(['は', '？', '?', '。']).trim();
        let alone = l[..from].trim().is_empty() && after.is_empty();
        let f = match found(series, page) {
            Ok(f) => f,
            // ほかの行の誤りは、その行を読むときに言う
            Err(_) if row.is_none() => continue,
            Err(e) => return Err(e),
        };
        let used: Vec<String> = names(series).into_iter().filter(|n| page.taken(n)).collect();
        let mut told = Told { names: used, ..Told::default() };
        let z = crate::expand::screen_name(&f.letter);
        let d = if f.center.is_zero() { format!("|{z}|") } else { format!("|{}|", words(&sub(sym(&f.letter), f.center.clone()))) };
        let (value, shown) = match &f.radius {
            Radius::Zero => ("0".to_string(), Some(("0".to_string(), "0".to_string()))),
            Radius::Infinite => ("∞".to_string(), Some(("∞".to_string(), r"\infty".to_string()))),
            Radius::At(Some(t), _) if f.proven => (text(t), Some((words(t), latex(t)))),
            Radius::At(_, v) => (format!("{v}"), None),
        };
        if alone {
            let Some(r) = row else { continue };
            let text = match (&f.radius, &shown) {
                (Radius::Zero, Some((_, tex))) => said(format!("収束半径は 0。中心 {z} = {} だけで収束します", words(&f.center)), tex.clone()),
                (Radius::Infinite, Some((_, tex))) => said(format!("収束半径は ∞。どの {z} でも収束します"), tex.clone()),
                (_, Some((w, tex))) => said(format!("収束半径は {w}。{d} < {w} で収束し、{d} > {w} で発散します"), tex.clone()),
                _ => said(format!("収束半径は約 {}（係数の並びから見積もった近似です）", crate::exact::circle::number(value.parse().unwrap_or(f64::NAN))), String::new()),
            };
            edit.rows.push((r, text, told));
            continue;
        }
        if !f.proven && shown.is_none() {
            return Err("この級数の収束半径は近似でしか分からないので、式の中では使えません".into());
        }
        // は 3・= 3 も等式
        let rest = l[end..].trim();
        let rest = rest.strip_prefix('は').map_or_else(|| rest.to_string(), |t| format!("={}", t.trim().trim_start_matches('=')));
        let t = format!("{}{value}{rest}", &l[..from]);
        told.note(format!("収束半径は {}", shown.map_or(value, |s| s.0)));
        match row {
            Some(r) => edit.rows.push((r, t, told)),
            None => edit.lines.push((k, t)),
        }
    }
    Ok(edit)
}
