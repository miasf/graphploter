//! 有限の群の行の図（文書 42 の ST5）。答えは `crate::groups` が決めたもの（[`crate::groups::shown`]）で、ここは描くだけ。
//!
//! | 行 | 図 | 動かせるもの |
//! |---|---|---|
//! | $a+H$・$H\le\mathbb Z/n\mathbb Z$ | 時計の円に並べた元。剰余類ごとに色を分け、線で結ぶ | ▶ で a を動かすと $a+H$ が回る。a のスライダー |
//! | $gH$・$Hg$・$H\trianglelefteq G$ | 横が左の剰余類・縦が右の剰余類の升目。$gH$ は縦の列、$Hg$ は横の行 | ▶ で g を動かす。g の中のスライダー |
//! | $G/H$・$\{gH\mid g\in G\}$ | 剰余類の順に並べた演算表（正規なら、升のかたまりが 1 色になる） | |
//! | $\operatorname{Sub}(G)$ | 包含の束 | |
//! | 写像 $f$・$G/\ker f\cong\operatorname{im}f$ | 核の剰余類ごとの箱から、像の元への矢印 | |
//! | 作用・軌道 | 頂点を軌道ごとに色分けした正多角形 | ▶ で群の元を順に使う |
//!
//! 図はどれも第 1 象限の 0〜10 に置く（座標軸の線と目盛りが、札に重ならないように）

use std::rc::Rc;

use super::{Row, Shaped};
use crate::groups::eval::{text, Action, Map, V};
use crate::groups::table::{Group, Kind, Part};
use crate::groups::Picture;
use crate::scene::{Arrow, Cells, Frames, Label, Layer, Part as Moves, Role, Scene, Target, Track, BREAK, P3};

/// 色の番号の数（0 は行の色）
const TONES: usize = 7;
/// 札を書く元の数
const LABELS: usize = 60;
/// 図にする元の数
const DRAWN: usize = 240;

pub fn row(row: &Row) -> Result<Shaped, String> {
    let Some(s) = crate::groups::shown(row.source) else { return Ok(Shaped::No) };
    crate::groups::note(&s.uses, row.params);
    if let Some(n) = &s.defines {
        crate::expand::mark_def_line(n, None);
    }
    crate::expand::set_kind(s.kind.clone());
    let mut out = Scene::new(s.kind.clone());
    s.notes.iter().for_each(|n| out.note(n.clone()));
    if row.draw {
        match &s.picture {
            Some(Picture::Cosets { u, g, h, left, mark, still }) => {
                cosets(row, &mut out, u, g, h, *left, *mark);
                if *still {
                    out.frames = None;
                }
            }
            Some(Picture::Table { u, cosets, normal }) => table(row, &mut out, u, cosets, *normal),
            Some(Picture::Parts { u, parts }) => {
                let rows = parts.iter().map(|(n, p)| (n.clone(), p.iter().map(|k| u.labels[*k].clone()).collect())).collect::<Vec<_>>();
                boxes(row, &mut out, &rows);
            }
            Some(Picture::Lattice { nodes, edges }) => lattice(row, &mut out, nodes, edges),
            Some(Picture::Hom(f)) => arrows(row, &mut out, f),
            Some(Picture::Action { act, mark, mover }) => action(row, &mut out, act, *mark, *mover),
            None => {}
        }
    }
    Ok(Shaped::Scene(out))
}

fn tone(k: usize) -> u8 {
    (1 + k % (TONES - 1)) as u8
}

fn label(row: &Row, out: &mut Scene, at: [f64; 2], text: &str, role: Role) {
    out.labels.push(Label { at: row.place(&at), text: text.into(), role });
}

/// 四角の塗り（三角形 2 つ）
fn rect(row: &Row, a: [f64; 2], b: [f64; 2]) -> [P3; 6] {
    let p = |x: f64, y: f64| row.place(&[x, y]);
    [p(a[0], a[1]), p(b[0], a[1]), p(b[0], b[1]), p(a[0], a[1]), p(b[0], b[1]), p(a[0], b[1])]
}

/// 四角の枠
fn frame(row: &Row, a: [f64; 2], b: [f64; 2]) -> [P3; 6] {
    let p = |x: f64, y: f64| row.place(&[x, y]);
    [p(a[0], a[1]), p(b[0], a[1]), p(b[0], b[1]), p(a[0], b[1]), p(a[0], a[1]), BREAK]
}

/// 円の上の n 個の場所（上から時計回り）
fn around(k: usize, n: usize, middle: [f64; 2], r: f64) -> [f64; 2] {
    let t = std::f64::consts::TAU * k as f64 / n as f64;
    [middle[0] + r * t.sin(), middle[1] + r * t.cos()]
}

fn too_many(out: &mut Scene, n: usize) -> bool {
    if n > DRAWN {
        out.note(format!("元が {n} 個あるので、図は出していません（{DRAWN} 個まで）"));
    }
    n > DRAWN
}

fn cosets(row: &Row, out: &mut Scene, u: &Rc<Group>, g: &Part, h: &Part, left: bool, mark: Option<usize>) {
    if too_many(out, g.len()) {
        return;
    }
    if matches!(u.kind, Kind::Residues(_)) {
        clock(row, out, u, g, h, mark);
    } else {
        grid(row, out, u, g, h, left, mark);
    }
}

/// ℤ/nℤ の元を時計の円に並べ、H の剰余類を線で結ぶ
fn clock(row: &Row, out: &mut Scene, u: &Rc<Group>, g: &Part, h: &Part, mark: Option<usize>) {
    const MIDDLE: [f64; 2] = [5.0, 5.0];
    let n = u.len();
    let at = |k: usize| around(k, n, MIDDLE, 4.0);
    let ring: Vec<P3> = (0..=120).map(|k| row.place(&around(k, 120, MIDDLE, 4.0))).collect();
    out.line(Layer::new(Role::Faint, &ring));
    let all = u.cosets(g, h, true);
    for (k, c) in all.iter().enumerate() {
        let name = set_name(u, c[0]);
        if c.len() > 1 {
            let mut path: Vec<P3> = c.iter().map(|x| row.place(&at(*x))).collect();
            path.push(path[0]);
            out.line(Layer::new(Role::Aux, &path).tone(tone(k)));
        }
        let dots: Vec<P3> = c.iter().map(|x| row.place(&at(*x))).collect();
        out.point(Layer::new(Role::Main, &dots).tone(tone(k)).named(&name));
    }
    if n <= LABELS {
        for x in g {
            label(row, out, around(*x, n, MIDDLE, 4.55), &u.labels[*x], Role::Main);
        }
    }
    // 今の a + H: 太い線。▶ で a を 0 から順に
    let Some(a) = mark else { return };
    let path = |a: usize| -> Vec<P3> {
        let mut c: Vec<P3> = h.iter().map(|x| row.place(&at(u.op(*x, a)))).collect();
        c.push(c[0]);
        c
    };
    let line = out.line(Layer::new(Role::Result, &path(a)).named("a + H"));
    let dot = out.point(Layer::new(Role::Result, &path(a)));
    if g.len() > 1 && h.len() < g.len() {
        let track = |target| Track { target, part: Moves::All, data: g.iter().flat_map(|a| path(*a)).flatten().collect() };
        out.frames = Some(Frames {
            name: "a".into(),
            times: g.iter().map(|k| *k as f64).collect(),
            at: g.binary_search(&a).unwrap_or(0),
            tracks: vec![track(Target::Lines(line)), track(Target::Points(dot))],
            texts: g.iter().map(|a| format!("{} + H = {}", u.labels[*a], crate::groups::eval::set_text(u, &u.times(&[*a], h)))).collect(),
        });
    }
}

fn set_name(u: &Rc<Group>, x: usize) -> String {
    if u.additive() { format!("{} + H", u.labels[x]) } else if x == u.unit { "H".into() } else { format!("{} H", u.labels[x]) }
}

/// 横に左の剰余類・縦に右の剰余類を並べた升目。元は、自分の gH の列と Hg の行の升に入る
fn grid(row: &Row, out: &mut Scene, u: &Rc<Group>, g: &Part, h: &Part, left: bool, mark: Option<usize>) {
    let (lefts, rights) = (u.cosets(g, h, true), u.cosets(g, h, false));
    // 右の剰余類は、同じ元から始まる左の剰余類の順にそろえる（正規なら、対角線に並ぶ）
    let n = lefts.len();
    let (wide, tall) = (9.0 / n as f64, 8.6 / n as f64);
    const X: f64 = 1.6;
    const TOP: f64 = 9.0;
    let find = |all: &[Part], x: usize| all.iter().position(|c| c.binary_search(&x).is_ok()).unwrap_or(0);
    let cell = |i: usize, j: usize| ([X + i as f64 * wide, TOP - (j + 1) as f64 * tall], [X + (i + 1) as f64 * wide, TOP - j as f64 * tall]);
    // 1 つの升の元の数はどこも |gH ∩ Hx|。並べ方は升の形に合わせる
    let mut inside = vec![vec![Vec::new(); n]; n];
    for x in g {
        inside[find(&lefts, *x)][find(&rights, *x)].push(*x);
    }
    let most = inside.iter().flatten().map(Vec::len).max().unwrap_or(1).max(1);
    let widest = g.iter().map(|x| u.labels[*x].chars().count()).max().unwrap_or(1) as f64;
    let per = ((most as f64 * wide / (tall * widest * 0.45)).sqrt().ceil() as usize).clamp(1, most);
    let lines = most.div_ceil(per);
    for k in 0..n {
        let mut fills: Vec<P3> = Vec::new();
        for (i, column) in inside.iter().enumerate() {
            for (j, xs) in column.iter().enumerate() {
                if !xs.is_empty() && (if left { i } else { j }) == k {
                    let (a, b) = cell(i, j);
                    let (p, q) = (0.03 * wide, 0.03 * tall);
                    fills.extend(rect(row, [a[0] + p, a[1] + q], [b[0] - p, b[1] - q]));
                }
            }
        }
        let c = if left { &lefts[k] } else { &rights[k] };
        let name = if left { set_name(u, c[0]) } else if c[0] == u.unit { "H".into() } else { format!("H {}", u.labels[c[0]]) };
        out.fill(Layer::new(Role::Aux, &fills).tone(tone(k)).named(&name));
    }
    let mut net: Vec<P3> = Vec::new();
    for k in 0..=n {
        let (x, y) = (X + k as f64 * wide, TOP - k as f64 * tall);
        net.extend([row.place(&[x, TOP]), row.place(&[x, TOP - 8.6]), BREAK, row.place(&[X, y]), row.place(&[X + 9.0, y]), BREAK]);
    }
    out.line(Layer::new(Role::Faint, &net));
    if g.len() <= LABELS {
        for (i, column) in inside.iter().enumerate() {
            for (j, xs) in column.iter().enumerate() {
                let (a, b) = cell(i, j);
                for (k, x) in xs.iter().enumerate() {
                    let (p, q) = ((k % per) as f64, (k / per) as f64);
                    let at = [a[0] + (p + 0.5) * wide / per as f64, b[1] - (q + 0.5) * tall / lines as f64];
                    label(row, out, at, &u.labels[*x], Role::Main);
                }
            }
        }
    }
    if n <= 12 {
        for (k, (l, r)) in lefts.iter().zip(&rights).enumerate() {
            // 列が狭いときは、見出しを 2 段に分ける
            let up = if n > 6 && k % 2 == 1 { 0.75 } else { 0.35 };
            label(row, out, [X + (k as f64 + 0.5) * wide, TOP + up], &set_name(u, l[0]), Role::Aux);
            let name = if r[0] == u.unit { "H".into() } else { format!("H {}", u.labels[r[0]]) };
            label(row, out, [X / 2.0 - 0.1, TOP - (k as f64 + 0.5) * tall], &name, Role::Aux);
        }
    }
    let normal = u.abnormal(h, g).is_none();
    out.note(if normal { "横は左の剰余類 gH、縦は右の剰余類 Hg。どの元も対角線の升に入るので、左と右の分け方は同じです" } else { "横は左の剰余類 gH、縦は右の剰余類 Hg。1 つの列の元が、いくつもの行に散らばるので、左と右の分け方は違います" });
    // 今の g: gH の列と Hg の行の枠。▶ で g を順に
    let start = mark.unwrap_or(u.unit);
    let column = |x: usize| { let i = find(&lefts, x); frame(row, cell(i, n - 1).0, cell(i, 0).1) };
    let across = |x: usize| { let j = find(&rights, x); frame(row, cell(0, j).0, cell(n - 1, j).1) };
    let a = out.line(Layer::new(Role::Result, &column(start)).named("gH"));
    let b = out.line(Layer::new(Role::Warn, &across(start)).named("Hg"));
    if g.len() > 1 && n > 1 {
        let set = crate::groups::eval::set_text;
        out.frames = Some(Frames {
            name: "g".into(),
            times: (1..=g.len()).map(|k| k as f64).collect(),
            at: g.binary_search(&start).unwrap_or(0),
            tracks: vec![
                Track { target: Target::Lines(a), part: Moves::All, data: g.iter().flat_map(|x| column(*x)).flatten().collect() },
                Track { target: Target::Lines(b), part: Moves::All, data: g.iter().flat_map(|x| across(*x)).flatten().collect() },
            ],
            texts: g
                .iter()
                .map(|x| {
                    let (l, r) = (&lefts[find(&lefts, *x)], &rights[find(&rights, *x)]);
                    format!("g = {}: gH = {}、Hg = {}（{}）", u.labels[*x], set(u, l), set(u, r), if l == r { "同じ" } else { "違う" })
                })
                .collect(),
        });
    }
}

/// 剰余類の順に並べた演算表
fn table(row: &Row, out: &mut Scene, u: &Rc<Group>, cosets: &[Part], normal: bool) {
    let order: Part = cosets.iter().flatten().copied().collect();
    let n = order.len();
    if n > 80 {
        out.note(format!("元が {n} 個あるので、演算表の図は出していません（80 個まで）"));
        return;
    }
    if !row.flat {
        out.note("演算表の図は、2D 表示で出ます");
        return;
    }
    let mut class = vec![0usize; u.len()];
    cosets.iter().enumerate().for_each(|(k, c)| c.iter().for_each(|x| class[*x] = k));
    let mut values = Vec::with_capacity(n * n);
    let mut texts = Vec::with_capacity(n * n);
    for a in order.iter().rev() {
        for b in &order {
            let x = u.op(*a, *b);
            values.push(class[x] as f64);
            texts.push(u.labels[x].clone());
        }
    }
    // 1 升は 1 × 1。左下の升の中心
    let place = super::table::Place { w: n, h: n, corner: [1.5, 0.5], index: None };
    let paint = super::table::Paint::new((0..cosets.len()).map(|k| k as f64), super::table::Color::Class);
    let mut b: Cells = super::table::board(&values, &place, &paint, texts, true);
    b.raster.labels = cosets.iter().map(|c| set_name(u, c[0])).collect();
    out.cells = Some(b);
    if n <= 40 {
        for (k, x) in order.iter().enumerate() {
            label(row, out, [0.5, n as f64 - k as f64 - 0.5], &u.labels[*x], Role::Aux);
            label(row, out, [k as f64 + 1.5, n as f64 + 0.5], &u.labels[*x], Role::Aux);
        }
    }
    // 剰余類の区切り
    let mut lines = Vec::new();
    let mut at = 0;
    for c in cosets.iter().map(Vec::len).chain([0]) {
        let (x, y) = (1.0 + at as f64, (n - at) as f64);
        lines.extend([row.place(&[x, 0.0]), row.place(&[x, n as f64]), BREAK, row.place(&[1.0, y]), row.place(&[1.0 + n as f64, y]), BREAK]);
        at += c;
    }
    out.line(Layer::new(Role::Main, &lines));
    let sign = if u.additive() { "a + b" } else { "ab" };
    out.note(format!("図は {sign} の表（a は左、b は上の見出し。剰余類の順）。色は {sign} の剰余類。{}", if normal { "区切りの中が 1 色なので、剰余類どうしの演算が決まります" } else { "区切りの中に色が混ざるので、剰余類どうしの演算は決まりません" }));
}

/// 組分けの図: 組ごとに 1 行、元を箱に並べる
fn boxes(row: &Row, out: &mut Scene, rows: &[(String, Vec<String>)]) {
    let total: usize = rows.iter().map(|r| r.1.len()).sum();
    if too_many(out, total) || total == 0 {
        return;
    }
    let widest = rows.iter().flat_map(|r| &r.1).map(|t| t.chars().count()).max().unwrap_or(1) as f64;
    let side = 0.5 + 0.2 * widest;
    let per = ((8.4 / side) as usize).max(1).min(rows.iter().map(|r| r.1.len()).max().unwrap_or(1));
    let lines: usize = rows.iter().map(|r| r.1.len().div_ceil(per).max(1)).sum();
    let tall = (9.0 / lines as f64).min(1.0);
    let side = (8.4 / per as f64).min(side * 1.4);
    let mut y = 9.5;
    for (k, (name, items)) in rows.iter().enumerate() {
        let mut fills = Vec::new();
        for (j, t) in items.iter().enumerate() {
            let (c, r) = ((j % per) as f64, (j / per) as f64);
            let (a, b) = ([1.6 + c * side + 0.04, y - (r + 1.0) * tall + 0.05 * tall], [1.6 + (c + 1.0) * side - 0.04, y - r * tall - 0.05 * tall]);
            fills.extend(rect(row, a, b));
            if total <= LABELS * 2 {
                label(row, out, [(a[0] + b[0]) / 2.0, (a[1] + b[1]) / 2.0], t, Role::Main);
            }
        }
        out.fill(Layer::new(Role::Aux, &fills).tone(tone(k)).named(name));
        if rows.len() <= 24 {
            label(row, out, [0.75, y - 0.5 * tall], name, Role::Aux);
        }
        y -= items.len().div_ceil(per).max(1) as f64 * tall;
    }
}

/// 部分群の束
fn lattice(row: &Row, out: &mut Scene, nodes: &[(String, usize, bool)], edges: &[(usize, usize)]) {
    let mut orders: Vec<usize> = nodes.iter().map(|n| n.1).collect();
    orders.dedup();
    let level = |n: usize| orders.iter().position(|o| *o == n).unwrap_or(0);
    let rows: Vec<Vec<usize>> = orders.iter().map(|o| (0..nodes.len()).filter(|k| nodes[*k].1 == *o).collect()).collect();
    let step = if orders.len() > 1 { 8.4 / (orders.len() - 1) as f64 } else { 0.0 };
    // 段の中の順は、下の段のつながる相手の平均の位置で並べる（線の交わりを減らす）
    let mut x = vec![5.0; nodes.len()];
    let mut places = rows.clone();
    for _ in 0..6 {
        for r in &mut places {
            let mean = |k: usize| {
                let near: Vec<f64> = edges.iter().filter_map(|(a, b)| if *a == k { Some(x[*b]) } else if *b == k { Some(x[*a]) } else { None }).collect();
                near.iter().sum::<f64>() / near.len().max(1) as f64
            };
            r.sort_by(|a, b| mean(*a).total_cmp(&mean(*b)).then(a.cmp(b)));
            let w = 10.0 / r.len() as f64;
            let own: Vec<(usize, f64)> = r.iter().enumerate().map(|(j, k)| (*k, (j as f64 + 0.5) * w)).collect();
            own.into_iter().for_each(|(k, v)| x[k] = v);
        }
    }
    let at = |k: usize| [x[k], 0.8 + level(nodes[k].1) as f64 * step];
    let lines: Vec<P3> = edges.iter().flat_map(|(a, b)| [row.place(&at(*a)), row.place(&at(*b)), BREAK]).collect();
    if !lines.is_empty() {
        out.line(Layer::new(Role::Aux, &lines));
    }
    for (normal, name, t) in [(true, "正規な部分群", 1), (false, "正規でない部分群", 2)] {
        let dots: Vec<P3> = (0..nodes.len()).filter(|k| nodes[*k].2 == normal).map(|k| row.place(&at(k))).collect();
        if !dots.is_empty() {
            out.point(Layer::new(Role::Main, &dots).tone(t).named(name));
        }
    }
    if nodes.len() <= LABELS {
        for (r, places) in places.iter().enumerate() {
            // 札が隣とぶつかる段は、上下にずらす
            let room = 10.0 / places.len() as f64;
            let widest = places.iter().map(|k| nodes[*k].0.chars().count()).max().unwrap_or(1) as f64 * 0.17;
            let layers = (widest / room).ceil().clamp(1.0, 4.0) as usize;
            for (j, k) in places.iter().enumerate() {
                let [px, py] = at(*k);
                let up = if r + 1 == rows.len() { 0.4 } else { -0.4 };
                label(row, out, [px, py + up * (1 + j % layers) as f64], &nodes[*k].0, Role::Main);
            }
        }
    }
    for (k, o) in orders.iter().enumerate() {
        label(row, out, [-0.7, 0.8 + k as f64 * step], &format!("{o} 個"), Role::Aux);
    }
}

/// 準同型: 左に核の剰余類ごとの箱、右に終域の元
fn arrows(row: &Row, out: &mut Scene, f: &Rc<Map>) {
    let (g, k) = (&f.from.0, &f.to.0);
    if too_many(out, f.from.1.len().max(f.to.1.len())) {
        return;
    }
    // 行き先ごとの組（準同型なら、核の剰余類）
    let image = f.image();
    let fibers: Vec<Part> = image.iter().map(|y| f.from.1.iter().copied().filter(|x| f.at(*x) == *y).collect()).collect();
    let hom = f.broken().is_none();
    let most = fibers.iter().map(Vec::len).max().unwrap_or(1);
    let widest = f.from.1.iter().map(|x| g.labels[*x].chars().count()).max().unwrap_or(1) as f64;
    let per = ((5.4 / (0.45 + 0.17 * widest)) as usize).clamp(1, most.max(1));
    let lines: usize = fibers.iter().map(|p| p.len().div_ceil(per)).sum();
    // 組の間を少しあける
    let tall = (8.6 / (lines as f64 + 0.3 * fibers.len() as f64)).min(1.1);
    let side = 5.4 / per as f64;
    let side = side.min(0.9 + 0.2 * widest);
    let rest: Part = f.to.1.iter().copied().filter(|y| image.binary_search(y).is_err()).collect();
    let mut y = 9.0;
    let right = 9.0;
    for (j, (p, v)) in fibers.iter().zip(&image).enumerate() {
        let rows = p.len().div_ceil(per) as f64;
        let mut fills = Vec::new();
        for (m, x) in p.iter().enumerate() {
            let (c, r) = ((m % per) as f64, (m / per) as f64);
            let (a, b) = ([0.3 + c * side + 0.03, y - (r + 1.0) * tall + 0.03 * tall], [0.3 + (c + 1.0) * side - 0.03, y - r * tall - 0.03 * tall]);
            fills.extend(rect(row, a, b));
            if f.from.1.len() <= LABELS * 2 {
                label(row, out, [(a[0] + b[0]) / 2.0, (a[1] + b[1]) / 2.0], &g.labels[*x], Role::Main);
            }
        }
        let name = if hom { set_name(g, p[0]).replace('H', &format!("ker {}", f.name)) } else { format!("{} に行く元", k.labels[*v]) };
        out.fill(Layer::new(Role::Aux, &fills).tone(tone(j)).named(&name));
        let middle = y - rows * tall / 2.0;
        let edge = 0.3 + (p.len().min(per)) as f64 * side;
        out.arrows.push(Arrow { role: Role::Main, tone: tone(j), from: row.place(&[edge + 0.1, middle]), to: row.place(&[right - 0.35, middle]), tag: String::new() });
        out.point(Layer::new(Role::Main, &[row.place(&[right, middle])]).tone(tone(j)));
        label(row, out, [right + 0.6, middle], &k.labels[*v], Role::Main);
        y -= (rows + 0.3) * tall;
    }
    // 届かない元
    if !rest.is_empty() && rest.len() <= 24 {
        let gap = (0.7f64).min(tall.max(0.3));
        let dots: Vec<P3> = (0..rest.len()).map(|m| row.place(&[right + 1.6 + 0.9 * (m / 12) as f64, 9.0 - gap * ((m % 12) as f64 + 0.5)])).collect();
        out.point(Layer::new(Role::Open, &dots).named("像に入らない元"));
        for (m, y) in rest.iter().enumerate() {
            label(row, out, [right + 2.0 + 0.9 * (m / 12) as f64, 9.0 - gap * ((m % 12) as f64 + 0.5)], &k.labels[*y], Role::Aux);
        }
    }
    label(row, out, [0.3 + per as f64 * side / 2.0, 9.45], &g.name, Role::Aux);
    label(row, out, [right, 9.45], &k.name, Role::Aux);
    out.note(if hom { "左は核の剰余類ごとの箱、右はその行き先です。箱 1 つが、像の元 1 つに移ります" } else { "左は、行き先が同じ元の箱です" });
}

/// 作用の図: 番号なら正多角形の頂点、番号の並びなら色を塗った小さな多角形、ほかは軌道ごとの箱
fn action(row: &Row, out: &mut Scene, act: &Rc<Action>, mark: Option<usize>, mover: Option<usize>) {
    let orbits = act.orbits();
    let n = act.points.len();
    let mut class = vec![0; n];
    orbits.iter().enumerate().for_each(|(k, o)| o.iter().for_each(|x| class[*x] = k));
    let u = &act.group.0;
    if act.points.iter().all(|p| matches!(p, V::Num(..) | V::El(..))) && n <= 60 {
        const MIDDLE: [f64; 2] = [5.0, 5.0];
        let at = |k: usize| around(k, n, MIDDLE, 3.8);
        let mut path: Vec<P3> = (0..n).map(|k| row.place(&at(k))).collect();
        path.push(path[0]);
        out.line(Layer::new(Role::Faint, &path));
        for (k, o) in orbits.iter().enumerate() {
            let dots: Vec<P3> = o.iter().map(|x| row.place(&at(*x))).collect();
            out.point(Layer::new(Role::Main, &dots).tone(tone(k)).named(&format!("軌道 {}", k + 1)));
        }
        if let Some(m) = mark {
            out.point(Layer::new(Role::Result, &[row.place(&at(m))]).named("x"));
        }
        for (k, p) in act.points.iter().enumerate() {
            label(row, out, around(k, n, MIDDLE, 4.45), &text(p), Role::Main);
        }
        // g を 1 つ使ったときの、点の動き。▶ で g を順に
        let chords = |g: usize| -> Vec<P3> {
            (0..n)
                .flat_map(|k| {
                    let (a, b) = (at(k), at(act.moves[g][k]));
                    let t = |s: f64| row.place(&[a[0] + (b[0] - a[0]) * s, a[1] + (b[1] - a[1]) * s]);
                    // 行き先の少し手前まで
                    [t(0.0), t(0.86)]
                })
                .collect()
        };
        let start = mover.unwrap_or_else(|| (0..act.moves.len()).find(|g| act.moves[*g].iter().enumerate().any(|(k, v)| k != *v)).unwrap_or(0));
        for (k, p) in chords(start).chunks(2).enumerate() {
            out.arrows.push(Arrow { role: Role::Aux, tone: tone(class[k]), from: p[0], to: p[1], tag: String::new() });
        }
        if act.moves.len() > 1 {
            out.frames = Some(Frames {
                name: "g".into(),
                times: (1..=act.moves.len()).map(|k| k as f64).collect(),
                at: start,
                tracks: vec![Track { target: Target::Arrows, part: Moves::All, data: (0..act.moves.len()).flat_map(chords).flatten().collect() }],
                texts: act.group.1.iter().zip(&act.moves).map(|(g, m)| format!("g = {}: 動かない点 {} 個", u.labels[*g], m.iter().enumerate().filter(|(k, v)| k == *v).count())).collect(),
            });
        }
        out.note("点は作用する集合 X、色は軌道です。矢印は、群の元 g を 1 つ使ったときの動き（▶ で g を順に替える）");
        return;
    }
    if act.points.iter().all(|p| matches!(p, V::Tuple(v) if v.len() >= 3 && v.len() <= 12)) && n <= 400 {
        necklaces(row, out, act, &orbits);
        return;
    }
    let rows: Vec<(String, Vec<String>)> = orbits.iter().enumerate().map(|(k, o)| (format!("軌道 {}", k + 1), o.iter().map(|x| text(&act.points[*x])).collect())).collect();
    boxes(row, out, &rows);
}

/// 頂点の塗り分け: 1 行に 1 つの軌道、塗り分け 1 つが小さな多角形 1 つ
fn necklaces(row: &Row, out: &mut Scene, act: &Rc<Action>, orbits: &[Vec<usize>]) {
    let most = orbits.iter().map(Vec::len).max().unwrap_or(1);
    let gap = (9.0 / most as f64).min(9.4 / orbits.len() as f64);
    let r = 0.36 * gap;
    let mut kinds: Vec<&V> = Vec::new();
    for p in &act.points {
        if let V::Tuple(v) = p {
            for x in v {
                if !kinds.contains(&x) {
                    kinds.push(x);
                }
            }
        }
    }
    let mut dots = vec![Vec::new(); kinds.len()];
    let mut edges = Vec::new();
    for (j, o) in orbits.iter().enumerate() {
        let y = 9.7 - (j as f64 + 0.5) * gap;
        for (c, x) in o.iter().enumerate() {
            let V::Tuple(v) = &act.points[*x] else { continue };
            let middle = [1.0 + (c as f64 + 0.5) * gap, y];
            for (i, t) in v.iter().enumerate() {
                let p = row.place(&around(i, v.len(), middle, r));
                edges.push(p);
                if let Some(k) = kinds.iter().position(|q| *q == t) {
                    dots[k].push(p);
                }
            }
            edges.extend([row.place(&around(0, v.len(), middle, r)), BREAK]);
        }
        if orbits.len() <= 24 {
            label(row, out, [0.45, y], &format!("{} 個", o.len()), Role::Aux);
        }
    }
    out.line(Layer::new(Role::Faint, &edges));
    for (k, d) in dots.iter().enumerate() {
        out.point(Layer::new(Role::Main, d).tone(tone(k)).named(&format!("{} の頂点", text(kinds[k]))));
    }
    out.note("1 行が 1 つの軌道です（群の元で移り合う塗り分け）。頂点は、1 番を上にして時計回り");
}
