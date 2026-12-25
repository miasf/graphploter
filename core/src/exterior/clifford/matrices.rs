//! 自分で決めた行列が、クリフォード代数の決まりを満たすかを確かめる行（文書 40 の EA6）。
//!
//! $\gamma_0=\begin{pmatrix}\cdots\end{pmatrix}$ などを行で決めてあれば、$\gamma_\mu\gamma_\nu+\gamma_\nu\gamma_\mu=2g_{\mu\nu}I$ は決まりではなく、番号の全部の組について
//! 行列の積を計算して確かめる等式。クリフォードの積の計算（`calc.rs`）は使わない、別の道

use std::collections::BTreeSet;

use fieldnum::canonical::Ring;

use super::super::answer::{self, Claim};
use super::super::read::{self, Def, Env, Reader, Sheet};
use super::super::say::Style;
use super::super::scalar::{Letter, C};
use super::super::value::{Got, Halt, How, Map, Value};
use super::super::{used, Fate, Field, Grade, Shown};
use super::rules;
use crate::eval::Params;
use crate::expand::screen_name;
use crate::generic::Scan;
use crate::parser::Tok;

/// `g={diag}(1,-1)` を、行列の形 `g=⟦1,0;0,-1⟧` に
pub(super) fn spelled(line: &str) -> String {
    let own = || {
        let s = Scan::new(line)?;
        let k = s.uses("diag").next()?;
        let close = s.close(k + 1).filter(|_| s.tok(k + 1) == Some(&Tok::LParen))?;
        let items = s.arguments(k + 1, close);
        let rows: Vec<String> = (0..items.len()).map(|i| (0..items.len()).map(|j| if i == j { items[i].as_str() } else { "0" }).collect::<Vec<_>>().join(",")).collect();
        Some(format!("{}⟦{}⟧{}", s.chars(0, s.start(k)), rows.join(";"), s.chars(s.end(close), s.len())))
    };
    own().unwrap_or_else(|| line.to_string())
}

/// 対角の行列の行の答え
pub(super) fn metric(line: &str, sheet: &Sheet) -> Option<Fate> {
    let (name, Def::Value(_)) = read::definition(line)? else { return None };
    let r = Reader::new(sheet, Field::R, None);
    let Ok(Value::Map(m)) = r.name(&name, &Env::new()) else { return None };
    let a = m.matrix()?;
    Some(Fate::Mine(Box::new(Shown { kind: format!("計量（{0}×{0} の行列）", a.cols), latex: Some(Style::Latex.matrix(&r.s, a)), name: Some(name), uses: used(&r, line, &[]), ..Shown::default() })))
}

/// 番号の文字で書いた決まりの行 `line` の答え。行列が決めてなければ None
pub(super) fn check(line: &str, sheet: &Sheet, params: &Params) -> Option<Fate> {
    let (base, letters) = rules::lettered_rule(line)?;
    let head = if base == "vec_e" { "e" } else { &base };

    let numbers: BTreeSet<usize> = sheet
        .defs
        .iter()
        .filter(|(_, d)| matches!(d, Def::Value(b) if b.trim_start().starts_with('⟦')))
        .filter_map(|(n, _)| n.strip_prefix(head)?.trim_start_matches('_').parse().ok())
        .collect();
    if numbers.is_empty() {
        return None;
    }
    let r = Reader::new(sheet, Field::R, None);
    r.sure.set(true);
    r.identity.set(true);
    let numbers: Vec<usize> = numbers.into_iter().collect();
    Some(match claims(&r, line, head, &letters, &numbers) {
        Ok(claims) => {
            let names = letters.iter().map(|l| screen_name(l)).collect::<Vec<_>>().join(", ");
            let range = numbers.iter().map(usize::to_string).collect::<Vec<_>>().join(", ");
            let mut out = answer::verdict(&r, claims, &format!("どの番号 {names}（{range}）でも"));
            out.notes.push("自分で決めた行列の積を、番号の組ごとに計算して比べました".into());
            let more: Vec<String> = numbers.iter().map(|k| format!("{head}{k}")).collect();
            out.uses = used(&r, line, &[out.uses, more].concat());
            out.add.retain(|n| !params.contains_key(n));
            Fate::Mine(Box::new(Shown { ..out }))
        }
        Err(Halt::Not) => return None,
        Err(e) => Fate::Fail(e.text()),
    })
}

fn claims(r: &Reader, line: &str, head: &str, letters: &[String], numbers: &[usize]) -> Got<Vec<Claim>> {
    let mut choices: Vec<Vec<usize>> = vec![Vec::new()];
    for _ in letters {
        choices = choices.into_iter().flat_map(|c| (0..numbers.len()).map(move |k| [c.clone(), vec![k]].concat())).collect();
    }
    let distinct = rules::soft(line);
    let mut out = Vec::new();
    for c in choices {
        if distinct && c.windows(2).any(|w| w[0] == w[1]) {
            continue;
        }
        let at: Vec<(&str, usize, usize)> = letters.iter().zip(&c).map(|(l, k)| (l.as_str(), numbers[*k], k + 1)).collect();
        let text = rules::numbered(line, head, &at).ok_or(Halt::Not)?;
        let place = at.iter().map(|(l, k, _)| format!("{} = {k}", screen_name(l))).collect::<Vec<_>>().join(", ");
        let (a, b) = text.split_once('=').ok_or(Halt::Not)?;
        let (a, b) = (matrix(r, a)?, matrix(r, b)?);
        let gap = a.plus(&r.s, &b, true)?;
        let cells: Vec<(String, C)> = match gap.table(&r.s)? {
            Some(t) => t.rows.iter().enumerate().flat_map(|(i, row)| row.iter().enumerate().map(move |(j, c)| (i, j, c.clone()))).map(|(i, j, c)| (format!("{place} のとき、行列の {} 行 {} 列", i + 1, j + 1), real(r, &c))).collect(),
            None => return Err(Halt::Not),
        };
        out.push(Claim::Gaps(cells));
    }
    Ok(out)
}

/// 辺の値。数は、単位行列の倍（物理の書き方では $I$ を省く）
fn matrix(r: &Reader, text: &str) -> Got<Map> {
    match r.text(text, &Env::new())? {
        Value::Map(m) => Ok(m),
        Value::Num(c) => Ok(Map { grade: Grade::K(1), how: How::Scalar(c) }),
        _ => Err(Halt::Not),
    }
}

/// 虚数単位の文字 $i$ の多項式を、$i^2=-1$ で 1 次までに
fn real(r: &Reader, c: &C) -> C {
    let Some(v) = c.letters().into_iter().find(|v| r.s.name(*v) == Letter::Named("i".into())) else { return c.clone() };
    let ring = &r.s.ring;
    let unit = ring.letter(v);
    c.split(|w| w == v).into_iter().fold(ring.zero(), |sum, (m, rest)| {
        let k = m.first().map_or(0, |x| x.1);
        let rest = if k % 4 >= 2 { ring.neg(&rest) } else { rest };
        ring.add(&sum, &if k % 2 == 1 { ring.mul(&rest, &unit) } else { rest })
    })
}
