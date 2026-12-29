//! 位相の全部 `{Top}(X)`（台が 4 個まで）。候補の族を 1 つずつ、定義の条件で調べて数える（個数の表は持たない）。

use super::super::set_of_sets::{bare, matching, name_of, value_of, Item, Set};
use super::super::Row;
use super::{draw, points_of, Space};
use crate::scene::Scene;

/// 全部を並べる台の点の数。5 個だと候補の族が 2³⁰ 個になる
const MOST: usize = 4;

/// `text` の全体が `{Top}(X)` なら、X の文
pub(crate) fn alone(text: &str) -> Option<&str> {
    let rest = bare(text).strip_prefix("{Top}")?.trim_start();
    let mine = crate::expand::is_slider("Top") || crate::expand::is_defined("Top");
    (!mine && rest.starts_with('(') && matching(rest) == Some(rest.len() - 1)).then(|| rest[1..rest.len() - 1].trim())
}

/// 候補の族の数: ∅ と全体のほかの部分集合を、入れるか入れないか
fn candidates(n: usize) -> u64 {
    1 << (1u64 << n).saturating_sub(2)
}

/// n 個の点のすべての位相（点の番号のビットの並び）
fn topologies(n: usize) -> Vec<Vec<u64>> {
    let whole = (1u64 << n) - 1;
    let middle: Vec<u64> = (1..whole).collect();
    let mut out = Vec::new();
    for pick in 0..candidates(n) {
        // ビット c: 部分集合 c が族に入っているか
        let family = middle.iter().enumerate().filter(|(k, _)| pick >> k & 1 == 1).fold(1u64 | 1 << whole, |f, (_, c)| f | 1 << c);
        let has = |c: u64| family >> c & 1 == 1;
        let sets: Vec<u64> = (0..=whole).filter(|c| has(*c)).collect();
        if sets.iter().enumerate().all(|(k, a)| sets[k..].iter().all(|b| has(a | b) && has(a & b))) {
            out.push(sets);
        }
    }
    out
}

/// 点の付け替えで重なるものどうしを 1 組に（同相の類）
fn classes(n: usize, all: &[Vec<u64>]) -> Vec<Vec<usize>> {
    let mut orders: Vec<Vec<usize>> = vec![Vec::new()];
    for _ in 0..n {
        orders = orders.iter().flat_map(|o| (0..n).filter(|k| !o.contains(k)).map(|k| o.iter().copied().chain([k]).collect::<Vec<_>>())).collect();
    }
    let moved = |t: &[u64], o: &[usize]| -> Vec<u64> {
        let mut v: Vec<u64> = t.iter().map(|c| (0..n).filter(|k| c >> k & 1 == 1).fold(0, |s, k| s | 1 << o[k])).collect();
        v.sort_unstable();
        v
    };
    let mut found: Vec<(Vec<u64>, Vec<usize>)> = Vec::new();
    for (k, t) in all.iter().enumerate() {
        let least = orders.iter().map(|o| moved(t, o)).min().unwrap_or_default();
        match found.iter_mut().find(|f| f.0 == least) {
            Some(f) => f.1.push(k),
            None => found.push((least, vec![k])),
        }
    }
    let mut out: Vec<Vec<usize>> = found.into_iter().map(|f| f.1).collect();
    out.sort_by_key(|c| (all[c[0]].len(), c.len()));
    out
}

/// 台の点と、位相の全部
fn listed(x: &str) -> Result<(Vec<Item>, Vec<Vec<u64>>), String> {
    let points = points_of(&value_of(x)?)?;
    let n = points.len();
    if n > MOST {
        let up = if n < 40 { format!("2^{}", (1u64 << n) - 2) } else { format!("2^(2^{n} − 2)") };
        return Err(format!("計算が大きすぎます（点が {n} 個の台では、∅ と全体を含む族の候補が {up} 個あります。{MOST} 個の台まで並べます）"));
    }
    let all = if n == 0 { vec![vec![0]] } else { topologies(n) };
    Ok((points, all))
}

/// 位相の全部の集まりの値（集合の族の集合）
pub(crate) fn all(x: &str) -> Result<Set, String> {
    let (points, all) = listed(x)?;
    let one = |c: &u64| Item::Set(Set::of((0..points.len()).filter(|k| c >> k & 1 == 1).map(|k| points[k].clone()).collect()));
    Ok(Set::of(all.iter().map(|t| Item::Set(Set::of(t.iter().map(one).collect()))).collect()))
}

/// 行 `{Top}(X)`・`Z={Top}(X)`
pub(super) fn row(row: &Row, text: &str) -> Result<Option<Scene>, String> {
    let (name, body) = match text.split_once('=') {
        Some((l, r)) => match name_of(l) {
            Some(n) => (Some(n), r),
            None => return Ok(None),
        },
        None => (None, text),
    };
    let Some(x) = alone(body) else { return Ok(None) };
    let (points, all) = listed(x)?;
    let n = points.len();
    let kinds = classes(n, &all);
    let mut s = Scene::new(format!("すべての位相（{} 個）", all.len()));
    s.note(format!("∅ と全体を含む族の候補 {} 個を 1 つずつ調べて数えました", crate::timing::count_text(candidates(n) as f64)));
    s.note(format!("点の付け替えで重なるもの（同相）を 1 つと数えると {} 種類", kinds.len()));
    if row.draw && (1..=3).contains(&n) {
        let of = |k: &usize| Space { names: points.iter().map(Item::text).collect(), points: points.clone(), sets: all[*k].clone() }.sorted();
        draw::gallery(&mut s, &kinds.iter().map(|c| c.iter().map(of).collect()).collect::<Vec<Vec<Space>>>());
    } else if n > 3 {
        s.note("一覧の図は、点が 3 個までの台で描きます");
    }
    if let Some(n) = name {
        crate::expand::mark_def_line(&n, Some(s.kind.clone()));
    }
    Ok(Some(s))
}
