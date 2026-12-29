//! 辺の集合の図: 集合・置換の組の集合 $\{(A,B)\in V^2\mid A\subsetneq B\}$ は向きのある辺（矢印）、2 つずつの組 $\{\{\sigma,\tau\}\mid\dots\}$ は
//! 向きの無い辺。点は、どれかの辺の端になる元の全部（辺の無い元は、辺の集合だけからは分からないので描かない）。
//!
//! - どの辺も隣り合う段を結ぶように段に分けられる図（冪集合の被覆・隣どうしの互換で移る置換）は、段に並べる。分けられなければ円の上に並べる
//!   （段を飛ばす辺は、間の点に重なって見えなくなる）
//! - 数・点どうしの順序のある組は、平面・空間の点の集合なので、ここでは受けない。数・点の 2 つずつの組 $E=\{\{1,2\},\dots\}$ は、
//!   頂点の集合が分かり（$G=(V,E)$ の行か、名前 V と E）、どの組もその元 2 つのときだけ辺にする（[`linked`]。辺の無い頂点も描く）。
//!   ほかは包含の図のまま。⚙ の `draw=order` で、いつでも包含の図に戻せる

use std::cmp::Ordering;

use super::draw::Place;
use super::value::{Item, Set};
use super::Row;
use crate::scene::{Arrow, Label, Layer, Role, Scene, BREAK, P3};

/// 札の 1 文字の幅と、文字の高さ [画素]
const LETTER: f64 = 8.0;
const LINE: f64 = 16.0;
/// 矢印の端と点の間 [画素]
const APART: f64 = 7.0;
/// 段の並べ替えをする、点の数の目安（多いときは並べ替えずに置く）
const SWEPT: usize = 400;

/// 行の文が、2 つずつの組 {{A, B} ∣ …} で決めた集合か
fn unordered(text: &str) -> bool {
    let right = super::definition(text).map_or(text, |d| d.1);
    // 名前だけの行は、その定義
    let named = super::name_of(right).and_then(|n| crate::expand::current_defs().views.get(&n).map(|c| c.line.clone()));
    let right = named.as_deref().and_then(|l| l.split_once('=')).map_or(right, |p| p.1);
    super::braced(super::bare(right)).is_some_and(|inner| {
        let sides = super::split(inner, |c| c == '∣');
        sides.len() == 2 && super::braced(sides[0]).is_some_and(|h| super::split(h, |c| c == ',').len() == 2)
    })
}

/// 辺の両端と、向きがあるか。辺の集合でなければ None
fn ends(row: &Row, items: &[Item]) -> Option<(Vec<(Item, Item)>, bool)> {
    let directed: Option<Vec<(Item, Item)>> = items.iter().map(|i| if let Item::Tuple(v) = i { if let [a, b] = v.as_slice() { Some((a.clone(), b.clone())) } else { None } } else { None }).collect();
    if let Some(v) = directed {
        return Some((v, true));
    }
    let pair = |i: &Item| {
        let Item::Set(s) = i else { return None };
        let v = s.items()?;
        // 数・点・文字の組 {1, 2} は、今までどおり包含の図
        if v.iter().any(|x| matches!(x, Item::Point(_) | Item::Tag(_))) {
            return None;
        }
        match v {
            [a] => Some((a.clone(), a.clone())),
            [a, b] => Some((a.clone(), b.clone())),
            _ => None,
        }
    };
    let v: Vec<(Item, Item)> = items.iter().map(pair).collect::<Option<_>>()?;
    (v.iter().any(|(a, b)| a.cmp(b) != Ordering::Equal) && unordered(row.source)).then_some((v, false))
}

/// 頂点の集合の名前・頂点の全部・辺: 行 $E=\{\{a,b\},\dots\}$ の組が、どれも頂点の集合 $V$ の元 2 つのとき
fn linked(row: &Row, items: &[Item]) -> Option<(String, Set, Vec<(Item, Item)>)> {
    let edges: Vec<(Item, Item)> = items
        .iter()
        .map(|i| match i {
            Item::Set(s) => match s.items()? {
                [a, b] => Some((a.clone(), b.clone())),
                _ => None,
            },
            _ => None,
        })
        .collect::<Option<_>>()?;
    let name = super::definition(row.source).map(|d| d.0).or_else(|| super::name_of(row.source))?;
    let first = crate::views::finite_topology::vertices_of(&name)?;
    // V の行が後から変わっても、描き直す
    if let Some(v) = super::name_of(&first).filter(|v| *v != name) {
        crate::expand::note_used(&v);
    }
    let all = super::value_of(&first).ok()?.listed().ok()?;
    let own = all.items()?;
    let has = |i: &Item| own.binary_search_by(|x| x.cmp(i)).is_ok() || own.iter().any(|x| x.same(i) == Some(true));
    edges.iter().all(|(a, b)| has(a) && has(b)).then_some(())?;
    let shown = super::name_of(&first).map_or_else(|| super::quoted(&first), |n| crate::expand::screen_name(&n));
    Some((shown, all, edges))
}

/// 段: どの辺も 1 段だけ上がる（向きのある辺は a から b へ）ように分けられれば、点ごとの段
fn levels(n: usize, edges: &[(usize, usize)], directed: bool) -> Option<Vec<usize>> {
    let mut near: Vec<Vec<(usize, i64)>> = vec![Vec::new(); n];
    for &(a, b) in edges {
        if a == b {
            return None;
        }
        near[a].push((b, 1));
        near[b].push((a, -1));
    }
    let mut at: Vec<Option<i64>> = vec![None; n];
    for s in 0..n {
        if at[s].is_some() {
            continue;
        }
        at[s] = Some(0);
        let mut seen = vec![s];
        let mut k = 0;
        while k < seen.len() {
            let v = seen[k];
            k += 1;
            let here = at[v]?;
            for &(w, step) in &near[v] {
                match at[w] {
                    None => {
                        at[w] = Some(if directed { here + step } else { here + 1 });
                        seen.push(w);
                    }
                    Some(l) if directed && l != here + step || !directed && l == here => return None,
                    _ => {}
                }
            }
        }
        // つながった部分ごとに、いちばん下を 0 段目に
        let low = seen.iter().filter_map(|v| at[*v]).min()?;
        seen.iter().for_each(|v| at[*v] = at[*v].map(|l| l - low));
    }
    at.into_iter().map(|l| usize::try_from(l?).ok()).collect()
}

/// 集合が辺の集まりなら、図を描く
pub(super) fn scene(row: &Row, s: &mut Scene, set: &Set) -> bool {
    let Some(items) = set.items().filter(|v| !v.is_empty()) else { return false };
    if row.settings.text("draw") == Some("order") {
        return false;
    }
    let (vertices, all, ends, directed) = match linked(row, items) {
        Some((v, all, edges)) => (Some(v), all, edges, false),
        None => {
            let Some((ends, directed)) = ends(row, items) else { return false };
            let all = Set::of(ends.iter().flat_map(|(a, b)| [a.clone(), b.clone()]).collect());
            (None, all, ends, directed)
        }
    };
    let nodes = all.items().unwrap_or_default();
    // 並べられない集合（区間など）の混ざるものは、順で引けないので 1 つずつ比べる
    let index = |i: &Item| nodes.binary_search_by(|x| x.cmp(i)).ok().or_else(|| nodes.iter().position(|x| x.same(i) == Some(true)));
    let Some(edges) = ends.iter().map(|(a, b)| index(a).zip(index(b))).collect::<Option<Vec<_>>>() else { return false };
    let n = nodes.len();
    let place = Place::new(row, s);
    let level = levels(n, &edges, directed);
    let places: Vec<[f64; 2]> = match &level {
        Some(l) => {
            let up: Vec<(usize, usize)> = edges.iter().map(|&(a, b)| if l[a] <= l[b] { (a, b) } else { (b, a) }).collect();
            crate::diagram::hasse_places_by(n, &up, l, place.frame, if n <= SWEPT { 4 } else { 0 })
        }
        None => {
            let [a, b, c, d] = place.frame;
            let (center, radius) = ([(a + b) / 2.0, (c + d) / 2.0], 0.38 * (b - a).min(d - c));
            (0..n).map(|k| std::f64::consts::FRAC_PI_2 - std::f64::consts::TAU * k as f64 / n as f64).map(|t| [center[0] + radius * t.cos(), center[1] + radius * t.sin()]).collect()
        }
    };
    let middle = [(place.frame[0] + place.frame[1]) / 2.0, (place.frame[2] + place.frame[3]) / 2.0];
    let mut line: Vec<P3> = Vec::new();
    let mut loops: Vec<P3> = Vec::new();
    for &(a, b) in &edges {
        let (p, q) = (places[a], places[b]);
        if a == b {
            // 自分への辺は、外向きの小さな輪
            let d = [p[0] - middle[0], p[1] - middle[1]];
            let l = d[0].hypot(d[1]);
            let (o, r) = (if l > 0.0 { [d[0] / l, d[1] / l] } else { [0.0, 1.0] }, 9.0 * place.px);
            loops.extend((0..=24).map(|k| std::f64::consts::TAU * f64::from(k) / 24.0).map(|t| place.at([p[0] + o[0] * r + r * t.cos(), p[1] + o[1] * r + r * t.sin()])));
            loops.push(BREAK);
        } else if directed {
            let l = (q[0] - p[0]).hypot(q[1] - p[1]);
            let t = (APART * place.px / l.max(1e-300)).min(0.4);
            let cut = |p: [f64; 2], q: [f64; 2]| [p[0] + (q[0] - p[0]) * t, p[1] + (q[1] - p[1]) * t];
            s.arrows.push(Arrow { role: Role::Aux, tone: 0, from: place.at(cut(p, q)), to: place.at(cut(q, p)), tag: String::new() });
        } else {
            line.extend([place.at(p), place.at(q), BREAK]);
        }
    }
    line.extend(loops);
    if !line.is_empty() {
        s.line(Layer::new(Role::Aux, &line));
    }
    let at: Vec<P3> = places.iter().map(|p| place.at(*p)).collect();
    let tags: Vec<String> = nodes.iter().map(Item::text).collect();
    // 札: 段の中か、円の隣との間に入れば書く
    let mut hidden = false;
    let width = |k: usize| tags[k].chars().count() as f64 * LETTER + 10.0;
    match &level {
        Some(l) => {
            for v in 0..=l.iter().copied().max().unwrap_or(0) {
                let mut of: Vec<usize> = (0..n).filter(|k| l[*k] == v).collect();
                of.sort_by(|a, b| places[*a][0].total_cmp(&places[*b][0]));
                let gap = of.windows(2).map(|w| places[w[1]][0] - places[w[0]][0]).fold(f64::INFINITY, f64::min) / place.px;
                let fits = of.iter().map(|k| width(*k)).fold(0.0, f64::max) <= gap;
                hidden |= !fits;
                s.labels.extend(of.into_iter().filter(|_| fits).map(|k| Label { at: at[k], text: tags[k].clone(), role: Role::Main }));
            }
        }
        None => {
            let gap = if n > 1 { (places[0][0] - places[1][0]).hypot(places[0][1] - places[1][1]) / place.px } else { f64::INFINITY };
            hidden = gap < LINE;
            // 円の外側へ、札の半分だけずらす
            for k in (0..n).filter(|_| !hidden) {
                let d = [places[k][0] - middle[0], places[k][1] - middle[1]];
                let l = d[0].hypot(d[1]).max(1e-300);
                let (x, y) = (d[0] / l * (width(k) / 2.0 + 4.0) * place.px, d[1] / l * LINE * place.px);
                s.labels.push(Label { at: place.at([places[k][0] + x, places[k][1] + y]), text: tags[k].clone(), role: Role::Main });
            }
        }
    }
    s.point(Layer { pieces: (0..n as u32).collect(), tags, ..Layer::new(Role::Main, &at) });
    if let Some(v) = vertices {
        s.note(format!("{v} の元を点、1 つの組 {{a, b}} を a と b を結ぶ辺にした図（頂点 {n} 個・辺 {} 本）。⚙ の「図」で、⊆ で結ぶ図にも変えられます", edges.len()));
    } else if directed {
        s.note(format!("1 つの組 (a, b) を、a から b への矢印にした図（点 {n} 個・矢印 {} 本）。どの組にも出ない元は描いていません", edges.len()));
    } else {
        s.note(format!("1 つの組 {{a, b}} を、a と b を結ぶ辺にした図（点 {n} 個・辺 {} 本）。どの組にも出ない元は描いていません", edges.len()));
    }
    if hidden {
        s.note("ラベルが重なる所は、名前を省いています（点を押すか、拡大すると表示します）");
    }
    true
}
