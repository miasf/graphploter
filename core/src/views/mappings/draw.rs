//! 写像の図（文書 42 の ST3）。
//!
//! - 有限集合: 元を縦の列に並べ、$x$ から $f(x)$ へ矢印（合成 $g\circ f$ は 3 列より多く）。**2 本以上届く元**は色を変えて二重の丸、
//!   **届かない元**は ○、行き先が $Y$ に無い元は注意の色で、矢印を列の下の「外」の点へ引く（色だけで分けない）。
//!   点を押すと（⚙ `mapat`。点の番号）、左の元ならその行き先、右の元なら**逆像**の矢印と点が光る。▶ は、元を 1 つずつ写す
//! - 数直線: $X$ の上のグラフと、つかめる高さ $c$（⚙ `mapc`）。高さ $c$ の線とグラフの交わりが、逆像 $f^{-1}(\{c\})$

use super::{Declared, Finite};
use crate::parser::Expr;
use crate::scene::{Arrow, Frames, InputPoint, Label, Layer, Part, Role, Scene, Target, Track, Write, BREAK, P3};
use crate::views::set_of_sets::{Item, Set};
use crate::views::Row;

/// 列の間と、列の中の点の間
const WIDE: f64 = 4.0;
const STEP: f64 = 1.0;
/// 名前を書く、いちばん多い点の数（列ごと）
const NAMED: usize = 40;
/// 描く、いちばん多い点の数（列ごと。超えたら文だけ）
const MOST: usize = 400;

/// 列の点 1 つ
struct Node {
    text: String,
    at: P3,
    column: usize,
    /// 行き先の集合の外の値か
    outside: bool,
}

/// 図の点の全部と、矢印（点の番号）
struct Board {
    nodes: Vec<Node>,
    arrows: Vec<(usize, usize)>,
    columns: usize,
}

impl Board {
    /// 列 `items` を足す。返すのは初めの点の番号
    fn column(&mut self, items: &[(String, bool)]) -> usize {
        let start = self.nodes.len();
        let n = items.len() as f64;
        for (k, (text, outside)) in items.iter().enumerate() {
            let y = ((n - 1.0) / 2.0 - k as f64) * STEP;
            self.nodes.push(Node { text: text.clone(), at: [self.columns as f64 * WIDE, y, 0.0], column: self.columns, outside: *outside });
        }
        self.columns += 1;
        start
    }
}

/// 列を中央に寄せ、画面の軸に合わせる
fn centered(row: &Row, b: &mut Board) {
    let shift = (b.columns as f64 - 1.0) * WIDE / 2.0;
    for n in &mut b.nodes {
        let p = [n.at[0] - shift, n.at[1]];
        n.at = if row.flat { row.place(&[p[0], p[1], 0.0]) } else { row.place(&[p[0], 0.0, p[1]]) };
    }
}

/// 有限集合の写像 1 つ
pub(super) fn arrows(row: &Row, s: &mut Scene, name: &str, f: &Finite) {
    chain_of(row, s, std::slice::from_ref(f), Some(name));
}

/// 合成（右から順の写像）
pub(super) fn chain(row: &Row, s: &mut Scene, stages: &[Finite]) {
    chain_of(row, s, stages, None);
}

fn chain_of(row: &Row, s: &mut Scene, stages: &[Finite], name: Option<&str>) {
    let mut b = Board { nodes: Vec::new(), arrows: Vec::new(), columns: 0 };
    // 左の列
    let mut left: Vec<Item> = stages[0].xs.clone();
    if left.len() > MOST {
        s.note(format!("元が {} 個あるので、図は描きません", left.len()));
        return;
    }
    let mut start = b.column(&left.iter().map(|i| (i.text(), false)).collect::<Vec<_>>());
    for (k, f) in stages.iter().enumerate() {
        // 行き先の元（並べられなければ、届いた値だけ）と、外へ出た値
        let mut right: Vec<Item> = f.to.listed().ok().and_then(|t| t.items().map(<[Item]>::to_vec)).unwrap_or_default();
        let listed = !right.is_empty();
        let known = right.len();
        for v in f.values.iter().flatten() {
            if !right.iter().any(|r| r.same(v) == Some(true)) {
                right.push(v.clone());
            }
        }
        if !listed {
            right.sort_by(Item::cmp);
        }
        // 次の写像の、届かない元も同じ列に
        if let Some(next) = stages.get(k + 1) {
            for v in &next.xs {
                if !right.iter().any(|r| r.same(v) == Some(true)) {
                    right.push(v.clone());
                }
            }
        }
        if right.len() > MOST {
            s.note(format!("行き先の元が {} 個あるので、図は描きません", right.len()));
            return;
        }
        let texts: Vec<(String, bool)> = right.iter().enumerate().map(|(j, i)| (i.text(), listed && j >= known && k + 1 == stages.len())).collect();
        let next = b.column(&texts);
        for (i, x) in left.iter().enumerate() {
            let Some(at) = f.xs.iter().position(|y| y.same(x) == Some(true)) else { continue };
            let Ok(v) = &f.values[at] else { continue };
            if let Some(j) = right.iter().position(|r| r.same(v) == Some(true)) {
                b.arrows.push((start + i, next + j));
            }
        }
        left = right;
        start = next;
    }
    centered(row, &mut b);
    paint(row, s, &b, name);
}

/// 押した点から、矢印をたどって光る矢印（左へ・右へ）
fn traced(b: &Board, at: usize) -> Vec<bool> {
    let mut lit = vec![false; b.arrows.len()];
    // 右の元なら逆像（左へたどる）、左端の元なら行き先（右へたどる）
    let back = b.nodes[at].column > 0;
    let mut now = vec![at];
    while let Some(p) = now.pop() {
        for (k, (from, to)) in b.arrows.iter().enumerate() {
            let (here, there) = if back { (*to, *from) } else { (*from, *to) };
            if here == p && !lit[k] {
                lit[k] = true;
                now.push(there);
            }
        }
    }
    lit
}

fn paint(row: &Row, s: &mut Scene, b: &Board, name: Option<&str>) {
    let n = b.nodes.len();
    let into = |k: usize| b.arrows.iter().filter(|a| a.1 == k).count();
    let out = |k: usize| b.arrows.iter().filter(|a| a.0 == k).count();
    let picked = row.settings.text("mapat").and_then(|t| t.trim().parse::<usize>().ok()).filter(|k| *k < n);
    let lit = picked.map_or(vec![false; b.arrows.len()], |k| traced(b, k));
    let glowing = |k: usize| picked == Some(k) || b.arrows.iter().zip(&lit).any(|(a, l)| *l && (a.0 == k || a.1 == k));
    let across = |p: P3, by: f64| if row.flat { let q = row.place(&[by, 0.0, 0.0]); let o = row.place(&[0.0; 3]); [p[0] + q[0] - o[0], p[1] + q[1] - o[1], p[2]] } else { [p[0] + by, p[1], p[2]] };
    for (k, (from, to)) in b.arrows.iter().enumerate() {
        let (p, q) = (b.nodes[*from].at, b.nodes[*to].at);
        let cut = |p: P3, q: P3, d: f64| {
            let v = [q[0] - p[0], q[1] - p[1], q[2] - p[2]];
            let l = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt().max(1e-9);
            [p[0] + v[0] * d / l, p[1] + v[1] * d / l, p[2] + v[2] * d / l]
        };
        let role = if b.nodes[*to].outside { Role::Warn } else if lit[k] { Role::Result } else if picked.is_some() { Role::Aux } else { Role::Main };
        s.arrows.push(Arrow { role, tone: 0, from: cut(p, q, 0.18), to: cut(q, p, 0.18), tag: String::new() });
    }
    // 点の層。どの層も全部の点の場所を持ち、押した点の番号が点の番号になる
    let last = b.columns - 1;
    let kind = |k: usize| -> usize {
        let node = &b.nodes[k];
        if node.outside || node.column == 0 && out(k) == 0 {
            3
        } else if node.column == 0 {
            0
        } else {
            match into(k) {
                0 => 2,
                1 => 0,
                _ => 1,
            }
        }
    };
    let tags: Vec<String> = (0..n)
        .map(|k| {
            let own = &b.nodes[k].text;
            let from: Vec<&str> = b.arrows.iter().filter(|a| a.1 == k).map(|a| b.nodes[a.0].text.as_str()).collect();
            match (b.nodes[k].column, name) {
                (0, _) => b.arrows.iter().find(|a| a.0 == k).map_or(format!("{own}: 行き先なし"), |a| format!("{own} → {}", b.nodes[a.1].text)),
                (_, Some(f)) => format!("{f}⁻¹({{{own}}}) = {}", if from.is_empty() { "∅".into() } else { format!("{{{}}}", from.join(", ")) }),
                _ => format!("{own} ← {}", if from.is_empty() { "なし".into() } else { from.join(", ") }),
            }
        })
        .collect();
    let layer = |which: &dyn Fn(usize) -> bool, role: Role, tone: u8, title: &str| {
        let points: Vec<P3> = (0..n).map(|k| if which(k) { b.nodes[k].at } else { BREAK }).collect();
        let mut l = Layer::new(role, &points).tone(tone).named(title);
        l.pieces = (0..n as u32).collect();
        l.tags = tags.clone();
        l.pick = "mapat".into();
        l
    };
    let many = if b.columns == 2 { "2 本以上届く" } else { "2 本以上の矢印が届く" };
    for (which, role, tone, title) in [(0, Role::Closed, 0, ""), (1, Role::Closed, 2, many), (2, Role::Open, 0, "届かない"), (3, Role::Warn, 0, "行き先が集合の外")] {
        if (0..n).any(|k| kind(k) == which) {
            s.point(layer(&|k| kind(k) == which, role, tone, title));
        }
    }
    // 2 本以上届く元の、外の丸（色だけで分けない）
    let ring = |k: usize, r: f64| {
        let c = b.nodes[k].at;
        (0..=32).map(move |j| f64::from(j) * std::f64::consts::TAU / 32.0).map(move |t| if row.flat { [c[0] + r * t.cos(), c[1] + r * t.sin(), c[2]] } else { [c[0] + r * t.cos(), c[1], c[2] + r * t.sin()] }).chain([BREAK])
    };
    let double: Vec<P3> = (0..n).filter(|k| kind(*k) == 1).flat_map(|k| ring(k, 0.16)).collect();
    if !double.is_empty() {
        s.line(Layer::new(Role::Main, &double).tone(2));
    }
    let glow: Vec<P3> = (0..n).filter(|k| glowing(*k)).flat_map(|k| ring(k, 0.24)).collect();
    if !glow.is_empty() {
        s.line(Layer::new(Role::Result, &glow));
    }
    // 押す前も後も同じ行数（押したときに、下の行が動かないように）
    s.note("点を押すと、左の元は行き先、右の元は逆像が光ります。▶ は元を 1 つずつ写します");
    s.note(format!("押した点: {}", picked.map_or("まだありません", |k| tags[k].as_str())));
    // 名前は、左の列は左、右の列は右、間の列は上
    let tallest = (0..b.columns).map(|c| b.nodes.iter().filter(|x| x.column == c).count()).max().unwrap_or(1);
    if tallest <= NAMED {
        let px = crate::views::numbers::pixel(row);
        for node in &b.nodes {
            let long: f64 = node.text.chars().map(|c| if c.is_ascii() { 8.0 } else { 14.0 }).sum();
            let at = match node.column {
                0 => across(node.at, -(0.28 + (long + 8.0) * px)),
                c if c == last => across(node.at, 0.28),
                // 間の列は、点の真上（右へ出る矢印に重ならないように）
                _ => across(node.at, -(14.0 + long / 2.0) * px),
            };
            s.labels.push(Label { at, text: node.text.clone(), role: if node.outside { Role::Warn } else { Role::Main } });
        }
    }
    // ▶ 元を 1 つずつ（左の列の元の順に、その道の矢印まで）
    let count = b.arrows.len();
    if count > 1 {
        let firsts = b.arrows.iter().filter(|a| b.nodes[a.0].column == 0).count();
        if b.columns == 2 {
            let data: Vec<f64> = (0..=count).flat_map(|k| [0.0, k as f64]).collect();
            let texts: Vec<String> = (0..=count).map(|k| k.checked_sub(1).map_or("まだ写していない".into(), |j| format!("{} → {}", b.nodes[b.arrows[j].0].text, b.nodes[b.arrows[j].1].text))).collect();
            s.frames = Some(Frames { name: "元".into(), times: (0..=count).map(|k| k as f64).collect(), at: count, tracks: vec![Track { target: Target::Arrows, part: Part::Shown, data }], texts });
        } else {
            // 合成は、列ごとに
            let ends: Vec<usize> = (0..=last).map(|c| b.arrows.iter().filter(|a| b.nodes[a.0].column < c).count()).collect();
            debug_assert!(ends.get(1) == Some(&firsts));
            let data: Vec<f64> = ends.iter().flat_map(|k| [0.0, *k as f64]).collect();
            let texts = (0..=last).map(|c| if c == 0 { "まだ写していない".into() } else { format!("{c} つ目の写像まで") }).collect();
            s.frames = Some(Frames { name: "段".into(), times: (0..=last).map(|k| k as f64).collect(), at: last, tracks: vec![Track { target: Target::Arrows, part: Part::Shown, data }], texts });
        }
    }
}

/// 数直線の写像: X の上のグラフと、高さ c の線
pub(super) fn graph(row: &Row, s: &mut Scene, d: &Declared, from: &Set, to: &Set, e: Option<&Expr>, dots: bool) {
    let Some(e) = e.filter(|_| row.flat) else {
        s.note("図は、2D の表示で、式で決めた写像のときに描きます");
        return;
    };
    let sliders = crate::expand::sliders();
    let var = "#map";
    let Ok(p) = crate::eval::Program::compile_with(e, &[var], &sliders) else { return };
    let at = |xs: &[f64]| {
        let mut out = vec![f64::NAN; xs.len()];
        p.eval_batch_real(&[xs], &mut out);
        out
    };
    let (x0, x1, y0, y1) = (row.view[0], row.view[1], row.view[2], row.view[3]);
    let inside = |v: f64| from.has(&crate::views::set_of_sets::real_item(v)) == Some(true);
    let mut runs: Vec<(f64, f64)> = Vec::new();
    let mut line: Vec<P3> = Vec::new();
    let mut points: Vec<P3> = Vec::new();
    if dots {
        let xs: Vec<f64> = (x0.ceil() as i64..=x1.floor() as i64).take(2000).map(|k| k as f64).filter(|v| inside(*v)).collect();
        points = xs.iter().zip(at(&xs)).filter(|p| p.1.is_finite()).map(|(x, y)| [*x, y, 0.0]).collect();
    } else {
        let region = from.region();
        let ends = region.as_ref().and_then(|r| crate::views::line_ends(r, &sliders)).unwrap_or_else(|| vec![((x0, Expr::Num(x0), false), (x1, Expr::Num(x1), false))]);
        let (mut open, mut closed) = (Vec::new(), Vec::new());
        for ((a, _, ao), (b, _, bo)) in ends {
            let (l, r) = (a.max(x0), b.min(x1));
            if l > r {
                continue;
            }
            runs.push((l, r));
            let n = 1200;
            let xs: Vec<f64> = (0..=n).map(|k| l + (r - l) * f64::from(k) / f64::from(n)).collect();
            let ys = at(&xs);
            let jump = 4.0 * (y1 - y0);
            for (k, (x, y)) in xs.iter().zip(&ys).enumerate() {
                if !y.is_finite() || k > 0 && (y - ys[k - 1]).abs() > jump {
                    line.push(BREAK);
                }
                if y.is_finite() {
                    line.push([*x, *y, 0.0]);
                }
            }
            line.push(BREAK);
            for (v, o) in [(a, ao), (b, bo)] {
                let y = at(&[v])[0];
                if v.is_finite() && y.is_finite() {
                    if o { open.push([v, y, 0.0]) } else { closed.push([v, y, 0.0]) }
                }
            }
        }
        if !open.is_empty() {
            s.point(Layer::new(Role::Open, &open));
        }
        if !closed.is_empty() {
            s.point(Layer::new(Role::Closed, &closed));
        }
    }
    if !line.is_empty() {
        s.line(Layer::new(Role::Main, &line));
    }
    if !points.is_empty() {
        s.point(Layer::new(Role::Main, &points));
    }
    // 高さ c と、逆像
    let start = {
        let v: Vec<f64> = line.iter().chain(&points).map(|p| p[1]).filter(|v| v.is_finite() && *v >= y0 && *v <= y1).collect();
        let (lo, hi) = v.iter().fold((f64::INFINITY, f64::NEG_INFINITY), |(a, b), v| (a.min(*v), b.max(*v)));
        if dots { points.iter().map(|p| p[1]).filter(|v| *v > 0.0).fold(f64::INFINITY, f64::min).min(hi) } else if lo.is_finite() { ((lo + hi) / 2.0 * 2.0).round() / 2.0 } else { 1.0 }
    };
    let c = row.settings.number("mapc", if start.is_finite() { start } else { 1.0 });
    let c = if dots { c.round() } else { c };
    let mut hits: Vec<P3> = Vec::new();
    if dots {
        hits.extend(points.iter().filter(|p| (p[1] - c).abs() < 1e-9));
    }
    for w in line.windows(2) {
        let (a, b) = (w[0][1] - c, w[1][1] - c);
        if !a.is_finite() || !b.is_finite() || a * b > 0.0 || a == 0.0 && b == 0.0 {
            continue;
        }
        let t = if a == b { 0.0 } else { a / (a - b) };
        let q = [w[0][0] + (w[1][0] - w[0][0]) * t, c, 0.0];
        if hits.last().is_none_or(|h| (h[0] - q[0]).abs() > 1e-6 * (x1 - x0)) {
            hits.push(q);
        }
    }
    s.line(Layer::new(Role::Aux, &[[x0, c, 0.0], [x1, c, 0.0]]));
    let mut drops: Vec<P3> = Vec::new();
    for h in &hits {
        drops.extend([*h, [h[0], 0.0, 0.0], BREAK]);
    }
    if !hits.is_empty() {
        s.line(Layer::new(Role::Aux, &drops));
        s.point(Layer::new(Role::Result, &hits.iter().flat_map(|h| [*h, [h[0], 0.0, 0.0]]).collect::<Vec<_>>()).named("逆像"));
    }
    // `row.view` は見えている範囲より広い（まわりの分も計算する）ので、つかむ点は真ん中寄りに置く
    let hx = x0 + 0.72 * (x1 - x0);
    s.handles.push(InputPoint { at: [hx, c, 0.0], write: [Write::None, Write::Setting("mapc".into()), Write::None], within: None });
    let t = |v: f64| crate::sig3(v).replace('-', "−");
    let name = crate::expand::pretty_name(&d.name);
    let place = if to.has(&crate::views::set_of_sets::real_item(c)) == Some(false) { format!("（{} は行き先 {} の外）", t(c), to.text()) } else { String::new() };
    let found = match hits.len() {
        0 => "∅（見えている範囲）".into(),
        n if n <= 6 => {
            // きりのよい値（0.5 刻み）でなければ、近い値
            let near = |v: f64| if (2.0 * v - (2.0 * v).round()).abs() < 1e-7 { t((2.0 * v).round() / 2.0) } else { format!("≈ {}", t(v)) };
            format!("{{{}}}", hits.iter().map(|h| near(h[0])).collect::<Vec<_>>().join(", "))
        }
        n => format!("{{…}}（見えている範囲に {n} 個）"),
    };
    s.note(format!("横の線の点をつかんで上下に動かすと、高さ c と逆像 {name}⁻¹({{c}}) が変わる"));
    s.note(format!("c = {}: {name}⁻¹({{c}}) = {found}{place}", t(c)));
}
