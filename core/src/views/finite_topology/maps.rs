//! 有限の空間の間の写像の行 `f:(X,S)→(Y,T)`: 全部の開集合の逆像を調べ、連続か・逆も連続（同相）かを、反例の開集合と逆像つきで答える。

use super::super::set_of_sets::{value_of, Item, Set};
use super::super::Row;
use super::{arrow, draw, settle::applied, side, written};
use crate::scene::Scene;

/// 点ごとの $f$ の値。`table`: 組 $(x,y)$ を並べた $f$
pub(super) fn values(f: &str, points: &[Item], table: Option<&Set>) -> Result<Vec<Item>, String> {
    let same = |a: &Item, b: &Item| a.same(b) == Some(true);
    let one = |x: &Item| -> Result<Item, String> {
        let Some(t) = table else {
            return applied(f, x).map_err(|e| format!("{}({}) の値が決まりません: {e}", written(f), x.text()));
        };
        let long = if let Item::Point(p) = x { p.len() } else { 1 };
        let mut hits: Vec<Item> = Vec::new();
        for i in t.items().unwrap_or_default() {
            let Item::Point(p) = i else { continue };
            if p.len() > long && same(&Item::Point(p[..long].to_vec()), x) {
                hits.push(Item::Point(p[long..].to_vec()));
            }
        }
        match hits.len() {
            1 => Ok(hits.remove(0)),
            0 => Err(format!("{} に、{} の行き先がありません", written(f), x.text())),
            n => Err(format!("{} に、{} の行き先が {n} 個あります（写像ではありません）", written(f), x.text())),
        }
    };
    points.iter().map(one).collect()
}

/// 写像の行。位相の付いた空間の間でなければ None
pub(super) fn row(row: &Row, text: &str) -> Result<Option<Scene>, String> {
    let Some((name, a, b)) = arrow(text) else { return Ok(None) };
    let (Some(from), Some(to)) = (side(&a), side(&b)) else { return Ok(None) };
    if !from.is_space() || !to.is_space() {
        return Ok(None);
    }
    for p in [&from, &to] {
        if let Some(n) = &p.name {
            crate::expand::note_used(n);
        }
    }
    let (x, y) = (from.space()?.checked(&from.shown())?, to.space()?.checked(&to.shown())?);
    let f = crate::views::written(&name);
    let table = value_of(&f).ok().filter(|s| s.items().is_some_and(|v| !v.is_empty() && v.iter().all(|i| matches!(i, Item::Point(p) if p.len() > 1))));
    if table.is_none() && !crate::expand::is_defined(&name) {
        return Err(format!("{0} の値が決まっていません（{0}(x)=… の行か、組を並べた {0} の行を足してください）", written(&f)));
    }
    crate::expand::note_used(&name);
    super::super::note_sliders(&format!("{f}(0)"), row.params);
    let mut at = Vec::new();
    for (p, v) in x.names.iter().zip(values(&f, &x.points, table.as_ref())?) {
        at.push(y.at(&v).ok_or_else(|| format!("{}({p}) = {} が、行き先の台 {} に入っていません", written(&f), v.text(), y.tell(y.whole())))?);
    }
    let shown = written(&f);
    let back = |v: u64| (0..at.len()).filter(|k| v >> at[*k] & 1 == 1).fold(0u64, |c, k| c | 1 << k);
    let ahead = |u: u64| x.members(u).fold(0u64, |c, k| c | 1 << at[k]);
    let broken = y.sets.iter().copied().find(|v| !x.has(back(*v)));
    let mut s = Scene::new(match broken {
        None => format!("成り立つ（真）: {shown} は連続（行き先の開集合 {} 個の逆像が、全部 開集合）", y.sets.len()),
        Some(v) => format!("成り立たない（偽）: {shown} は連続でない（開集合 {} の逆像 {} が、開集合でない）", y.tell(v), x.tell(back(v))),
    });
    s.note(format!("行き先: {}", x.names.iter().zip(&at).map(|(p, k)| format!("{p} ↦ {}", y.names[*k])).collect::<Vec<_>>().join("、")));
    let twice = (0..at.len()).find_map(|k| (0..k).find(|j| at[*j] == at[k]).map(|j| (j, k)));
    let lost = y.members(y.whole() & !ahead(x.whole())).next();
    match (twice, lost) {
        (Some((j, k)), _) => s.note(format!("1 対 1 でない（{shown}({}) = {shown}({}) = {}）ので、同相写像ではない", x.names[j], x.names[k], y.names[at[k]])),
        (None, Some(l)) => s.note(format!("1 対 1 だが、{} に届く点が無いので、同相写像ではない", y.names[l])),
        (None, None) => match (broken, x.sets.iter().copied().find(|u| !y.has(ahead(*u)))) {
            (None, None) => s.note("1 対 1 で全部に届き、逆写像も連続なので、同相写像"),
            (None, Some(u)) => s.note(format!("1 対 1 で全部に届くが、逆写像は連続でない（開集合 {} の像 {} が、開集合でない）ので、同相写像ではない", x.tell(u), y.tell(ahead(u)))),
            (Some(_), None) => s.note("1 対 1 で全部に届き、逆写像は連続だが、もとの写像が連続でないので、同相写像ではない"),
            (Some(_), Some(_)) => s.note("1 対 1 で全部に届くが、同相写像ではない"),
        },
    }
    if row.draw && x.names.len() <= draw::MOST && y.names.len() <= draw::MOST {
        let lit = broken.or_else(|| if twice.is_none() && lost.is_none() { x.sets.iter().copied().find(|u| !y.has(ahead(*u))).map(ahead) } else { None });
        draw::map(&mut s, [&x, &y], &at, lit.map(|v| (back(v), v)), [&from.shown(), &to.shown()]);
    }
    crate::expand::mark_def_line(&format!("{name}:{a}→{b}"), Some(s.kind.clone()));
    Ok(Some(s))
}
