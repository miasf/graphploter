//! 番号の組と値の組の集合 $T=\{((i,j,k),ijk)\mid i,j,k\in\{1,2\}\}$・$\{((1,1),5),((1,2),6),\dots\}$ を、テンソルとしても使う。
//!
//! 使えるのは、番号から値への対応が 1 つに決まり、1 から始まる番号の箱に抜けが無いときだけ。どちらかが欠ければ、集合のまま

use fieldnum::trees::CollectTree as _;
use std::collections::BTreeMap;
use std::rc::Rc;

use super::calc::{Env, Place, Rule, Sheet};
use super::{compile, own, ranges, Head};
use crate::generic::Scan;
use crate::parser::{Expr, Rel, Tok};
use crate::textbook::entries::letter;
use crate::views::set_of_sets::split;

/// 書き方が集合の形なら、（番号の並び, 値の文）と条件
struct Written<'a> {
    pairs: Vec<(Vec<String>, String)>,
    conditions: Vec<&'a str>,
}

/// 括弧 `(…)` の中身
fn inside(t: &str) -> Option<&str> {
    let t = t.trim();
    let s = Scan::new(t)?;
    (s.tok(0) == Some(&Tok::LParen) && s.close(0) == s.len_tokens().checked_sub(1)).then(|| t[1..t.len() - 1].trim())
}

/// 組 `((1,2,2),4)` の、番号と値の文
pub(super) fn pair(t: &str) -> Option<(Vec<String>, String)> {
    let parts = split(inside(t)?, |c| c == ',');
    let [index, value] = parts.as_slice() else { return None };
    let index: Vec<String> = split(inside(index)?, |c| c == ',').into_iter().map(String::from).collect();
    (index.len() > 1).then(|| (index, value.to_string()))
}

fn read(body: &str) -> Option<Written<'_>> {
    let inner = body.trim().strip_prefix('⦃')?.strip_suffix('⦄')?;
    let (left, conditions) = match split(inner, |c| c == '∣').as_slice() {
        [l] => (*l, Vec::new()),
        [l, c] => (*l, split(c, |c| c == ',' || c == '∧')),
        _ => return None,
    };
    let pairs = split(left, |c| c == ',').into_iter().map(pair).collect::<Option<Vec<_>>>()?;
    (pairs.len() == 1 || conditions.is_empty()).then_some(Written { pairs, conditions })
}

/// 行 `T=⦃((i,j),…)∣…⦄` の左辺と右辺
pub(super) fn head(line: &str) -> Option<Head> {
    if !line.contains("⦃((") {
        return None;
    }
    let s = Scan::new(line)?;
    let (Some(Tok::Var(name)), Some(Tok::Rel(Rel::Eq))) = (s.tok(0), s.tok(1)) else { return None };
    let body = s.from(2).trim().to_string();
    read(&body)?;
    Some(Head { name: name.clone(), places: None, body, tail: Vec::new() })
}

/// 集合で決めた行を、番号の行として読む（テンソルにならなければ None）
pub(super) fn rule(head: &Head, sheet: &Rc<Sheet>) -> Option<Rule> {
    if !head.body.starts_with('⦃') {
        return None;
    }
    let w = read(&head.body)?;
    if w.conditions.is_empty() {
        return listed(&w.pairs, sheet);
    }
    let [(index, value)] = w.pairs.as_slice() else { return None };
    let letters: Vec<String> = index.iter().map(|t| Scan::new(t).filter(|s| s.len_tokens() == 1).and_then(|s| letter(s.tok(0)))).collect::<Option<_>>()?;
    if letters.iter().enumerate().any(|(k, v)| letters[..k].contains(v)) {
        return None;
    }
    let tail: Vec<String> = w.conditions.iter().map(|c| inside(c).unwrap_or(c).to_string()).collect();
    let ranges = ranges(&tail, &letters, sheet)?;
    if !letters.iter().all(|v| ranges.contains_key(v)) {
        return None;
    }
    let body = compile(sheet, value, &letters).ok()?;
    Some(Rule { places: Some(letters.iter().map(|v| Place::Letter(own(v))).collect()), body, ranges: ranges.into_iter().map(|(v, n)| (own(&v), n)).collect_tree() })
}

/// 並べて書いた集合。同じ番号に違う値・抜けがあれば None
fn listed(pairs: &[(Vec<String>, String)], sheet: &Rc<Sheet>) -> Option<Rule> {
    let axes = pairs.first()?.0.len();
    let mut cells: BTreeMap<Vec<usize>, Expr> = BTreeMap::new();
    for (index, value) in pairs {
        let at: Vec<usize> = index.iter().map(|t| t.parse().ok().filter(|n| *n > 0)).collect::<Option<_>>()?;
        let e = compile(sheet, value, &[]).ok()?;
        if at.len() != axes {
            return None;
        }
        if let Some(old) = cells.get(&at) {
            // 同じ番号に 2 つの値があれば、対応が 1 つに決まらない
            let (a, b) = (sheet.number(old, &Env::new()).ok()?, sheet.number(&e, &Env::new()).ok()?);
            if a != b {
                return None;
            }
        }
        cells.insert(at, e);
    }
    let shape: Vec<usize> = (0..axes).map(|k| cells.keys().map(|at| at[k]).max().unwrap_or(0)).collect();
    if super::value::count(&shape) != crate::exact::num::Int::from(cells.len()) {
        return None;
    }
    // 番号の順に並べた値（`@tncells` は、`Sheet::value` が形に戻す）
    let mut args: Vec<Expr> = vec![Expr::Tuple(shape.iter().map(|n| Expr::Num(*n as f64)).collect())];
    args.extend(cells.into_values());
    Some(Rule { places: None, body: Expr::Op { op: CELLS.into(), args }, ranges: BTreeMap::new() })
}

/// 形と、行優先に並べた成分の節
pub(super) const CELLS: &str = "tncells";

/// 集合で決めたテンソルの、行の下の注
pub(super) fn note(line: &str) -> Option<String> {
    line.contains("⦃((").then(|| "番号と値の組の集合。番号ごとに値が 1 つに決まり、抜けが無いので、テンソルとしても使えます".into())
}
