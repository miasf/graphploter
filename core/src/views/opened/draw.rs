//! 番号ごとの項の図: 掛け算の形に並べた表 2 枚か、中間の点を通る道と、番号ごとの棒。
//!
//! ```text
//!            右の表 (k, j) │ k = 1 の棒      始点 ── 中間の点 k ── 終点   k ごとの棒
//!   左の表    答えの表     │ 足した棒
//!   (i, k)    (i, j)       │
//! ```
//!
//! 右の表の行 k と、項 k の棒が同じ高さに、答えの行 i と、足した棒が同じ高さに並ぶ。図の中の長さは升 1 つが 1。置く所と大きさは
//! ⚙ の `opframe`（真ん中の x, y と、升 1 つの大きさ）

use super::ways::{Fold, Num};
use super::{Shown, Tables};
use crate::scene::{Knob, Label, Layer, Palette, Role, Scene, BREAK, P3};
use crate::views::table::{board, Color, Paint, Place};
use crate::views::Row;

type P = [f64; 2];

/// 2D で計算する範囲が、画面の何倍か（`web/src/lib/flatView.ts` の VIEW_MARGIN）
const MARGIN: f64 = 1.6;
/// 項の文を全部書く、項の数の目安（多ければ、答えを決めた番号と止めた番号だけ）
const WRITTEN: usize = 40;
/// 升に数を書く、升の数の目安
const NUMBERED: usize = 900;
/// 丸を作る三角形の数と、丸の半径・列の間・行の間
const ROUND: usize = 28;
const DOT: f64 = 0.42;
const REACH: f64 = 4.0;
const STEP: f64 = 1.6;
/// 棒の太さの半分
const THICK: f64 = 0.32;
/// 表の無い図で、項の棒を並べる高さの目安（項が多ければ、細くして入れる）
const TALL: f64 = 20.0;
/// 項の文の幅（升の数で）
const WORDS: f64 = 4.2;

/// 図の中の座標を、図形の座標に
struct Pen<'a> {
    row: &'a Row<'a>,
    at: P,
    unit: f64,
    /// 図の真ん中
    mid: P,
}

impl Pen<'_> {
    fn put(&self, p: P) -> P3 {
        self.row.place(&[self.at[0] + self.unit * (p[0] - self.mid[0]), self.at[1] + self.unit * (p[1] - self.mid[1]), 0.0])
    }
    fn label(&self, out: &mut Scene, at: P, text: String, role: Role) {
        out.labels.push(Label { at: self.put(at), text, role });
    }
    fn frame(&self, x: f64, y: f64, w: f64, h: f64, inset: f64) -> [P3; 6] {
        let (x0, x1, y0, y1) = (x + inset, x + w - inset, y - inset, y - h + inset);
        [self.put([x0, y0]), self.put([x1, y0]), self.put([x1, y1]), self.put([x0, y1]), self.put([x0, y0]), BREAK]
    }
}

/// 図の置き場所: 覚えた所か、今の表示範囲に収まる所（初めの 1 回だけ決めて、覚えておく）
fn pen<'a>(row: &'a Row<'a>, out: &mut Scene, (x0, x1, y0, y1): (f64, f64, f64, f64)) -> Pen<'a> {
    let mid = [(x0 + x1) / 2.0, (y0 + y1) / 2.0];
    let kept: Option<Vec<f64>> = row.settings.text("opframe").and_then(|t| t.split(',').map(|v| v.trim().parse::<f64>().ok().filter(|v| v.is_finite())).collect());
    if let Some([x, y, u]) = kept.as_deref().filter(|v| v.len() == 3 && v[2] > 0.0) {
        return Pen { row, at: [*x, *y], unit: *u, mid };
    }
    let [a, b, c, d, ..] = row.view;
    let seen = if row.flat { MARGIN } else { 1.0 };
    let (w, h) = ((b - a) / seen, (d - c) / seen);
    if !(w > 0.0 && h > 0.0 && w.is_finite() && h.is_finite()) {
        return Pen { row, at: [0.0, 0.0], unit: 1.0, mid };
    }
    let raw = 0.94 * (w / (x1 - x0)).min(h / (y1 - y0));
    let digit = 10f64.powf(raw.log10().floor() - 1.0);
    let unit = (raw / digit).floor() * digit;
    let tidy = |v: f64| (v / digit).round() * digit;
    let at = [tidy((a + b) / 2.0), tidy((c + d) / 2.0)];
    out.keep.push(("opframe".into(), format!("{:.6},{:.6},{:.6e}", at[0], at[1], unit)));
    Pen { row, at, unit, mid }
}

/// 四角の三角形 2 つ
fn slab(pen: &Pen, x0: f64, x1: f64, y: f64, half: f64) -> [P3; 6] {
    let [a, b, c, d] = [[x0, y - half], [x1, y - half], [x1, y + half], [x0, y + half]].map(|p| pen.put(p));
    [a, b, c, a, c, d]
}

fn disc(pen: &Pen, c: P) -> Vec<P3> {
    let rim = |k: usize| {
        let a = std::f64::consts::TAU * k as f64 / ROUND as f64;
        pen.put([c[0] + DOT * a.cos(), c[1] + DOT * a.sin()])
    };
    (0..ROUND).flat_map(|k| [pen.put(c), rim(k), rim(k + 1)]).collect()
}

/// たたくと番号を書き込む三角形の層。空のかたまりは、番号をそろえるため
fn pieces(role: Role, name: &str, key: &str, list: Vec<(Vec<P3>, String)>) -> Layer {
    let mut points: Vec<P3> = Vec::new();
    let (mut starts, mut tags) = (Vec::new(), Vec::new());
    for (p, tag) in list {
        starts.push(points.len() as u32);
        tags.push(tag);
        points.extend(p);
    }
    Layer { pieces: starts, tags, pick: key.into(), ..Layer::new(role, &points).named(name) }
}

/// 棒を描く所: 左の端・長さ・番号ごとの高さ・答えの高さ
struct Lanes {
    left: f64,
    long: f64,
    each: Vec<f64>,
    /// 項の棒の太さの半分
    half: f64,
    total: f64,
}

pub(super) fn draw(row: &Row, out: &mut Scene, s: &Shown) {
    match &s.tables {
        Some(t) if s.paths => paths(row, out, s, t),
        t => grid(row, out, s, t.as_ref()),
    }
}

/// 表 2 枚（分かれなければ、答えの表だけ）と棒
fn grid(row: &Row, out: &mut Scene, s: &Shown, t: Option<&Tables>) {
    let (m, n, count) = (s.rows, s.cols, s.terms.len());
    let answers = s.answers.as_ref().filter(|_| m * n > 1 || t.is_some());
    // 表の左上の角からの、答えの表の左上
    let (top, side) = if t.is_some() { (count as f64 + 1.0, count as f64 + 1.0) } else { (0.0, 0.0) };
    let wide = if answers.is_some() || t.is_some() { side + n as f64 } else { 0.0 };
    let left = if wide > 0.0 { wide + 1.6 } else { 1.0 };
    let step = if t.is_some() { 1.0 } else { (TALL / count.max(1) as f64).min(1.0) };
    let low = if t.is_some() { top + m as f64 } else { (step * count as f64 + 1.0).max(if answers.is_some() { m as f64 } else { 0.0 }) };
    let long = (0.45 * wide.max(low)).max(3.2);
    let pen = pen(row, out, (-1.0, left + long + WORDS, -low - 0.5, 1.4));
    let (i, j) = s.cell;
    if let Some(v) = answers {
        let (h, w) = (low as usize, wide as usize);
        let h = if t.is_some() { h } else { m };
        let mut values = vec![f64::NAN; h * w];
        let mut texts = vec![String::new(); h * w];
        let mut put = |r: usize, c: usize, x: &Num, text: String| {
            let at = (h - 1 - r) * w + c;
            (values[at], texts[at]) = (if x.v.is_finite() { x.v } else { f64::NAN }, text);
        };
        let (dy, dx) = (top as usize, side as usize);
        if let Some(t) = t {
            for r in 0..t.k {
                (0..m).for_each(|q| put(dy + q, r, &t.a[q * t.k + r], t.a[q * t.k + r].text()));
                (0..n).for_each(|q| put(r, dx + q, &t.b[r * n + q], t.b[r * n + q].text()));
            }
        }
        v.iter().enumerate().for_each(|(c, x)| put(dy + c / n, dx + c % n, x, if x.v.is_nan() { "なし".into() } else { s.value_text(x) }));
        let place = Place { corner: [0.5, 0.5 - h as f64], index: None, ..Place::matrix([0, 0], h, w) };
        let paint = Paint::new(values.iter().copied(), Color::Value);
        let mut cells = board(&values, &place, &paint, texts, h * w <= NUMBERED);
        let (a, b) = (pen.put([0.0, -(h as f64)]), pen.put([w as f64, 0.0]));
        cells.raster.rect = [a[0], b[0], a[1], b[1]];
        out.cells = Some(cells);
        let ends = values.iter().copied().filter(|v| v.is_finite()).fold((0.0, 1.0), |(a, b), v| (f64::min(a, v), f64::max(b, v)));
        out.cell_style.range = Some(ends);
        // たたくと選ぶ、答えの成分
        let list = (0..m * n).map(|c| (slab(&pen, side + (c % n) as f64, side + (c % n) as f64 + 1.0, -(top + (c / n) as f64 + 0.5), 0.5).to_vec(), format!("{} = {}", s.cell_name(c / n, c % n), s.value_text(&v[c])))).collect();
        out.fill(pieces(Role::Faint, "", "opcell", list));
        let mut lane: Vec<P3> = Vec::new();
        if t.is_some() {
            lane.extend(pen.frame(0.0, -(top + i as f64), top - 1.0, 1.0, 0.03));
            lane.extend(pen.frame(side + j as f64, 0.0, 1.0, top - 1.0, 0.03));
        }
        out.line(Layer::new(Role::Aux, &lane).named(if t.is_some() { "行 i と列 j" } else { "" }));
        out.line(Layer::new(Role::Result, &pen.frame(side + j as f64, -(top + i as f64), 1.0, 1.0, 0.03)).named("見ている成分"));
        headings(&pen, out, s, t, (top, side));
    }
    let each = (0..count).map(|k| -step * (k as f64 + 0.5)).collect();
    let total = if t.is_some() { -(top + i as f64) - 0.5 } else { -step * count as f64 - 0.5 };
    bars(&pen, out, s, &Lanes { left, long, each, half: step * THICK, total });
    // 止めた番号の、表の列と行
    if let (Some(k), Some(_), Some(_)) = (s.held, t, answers) {
        let mut held = pen.frame(k as f64, -top, 1.0, m as f64, 0.06).to_vec();
        held.extend(pen.frame(side, -(k as f64), n as f64, 1.0, 0.06));
        out.line(Layer::new(Role::Result, &held).named("止めた番号の列と行"));
    }
}

/// 表の名前と番号
fn headings(pen: &Pen, out: &mut Scene, s: &Shown, t: Option<&Tables>, (top, side): (f64, f64)) {
    let (m, n) = (s.rows as f64, s.cols as f64);
    let name = if s.name.is_empty() { "答え".to_string() } else { s.name.clone() };
    if t.is_some() {
        let k = top - 1.0;
        pen.label(out, [0.5 * k, -k - 0.15], format!("{}（i, {}）", s.titles[0], s.letter), Role::Aux);
        pen.label(out, [side + 0.5 * n, 0.95], format!("{}（{}, j）", s.titles[1], s.letter), Role::Aux);
        pen.label(out, [side + 0.5 * n, -k - 0.5], name, Role::Aux);
        if s.rows + s.cols + k as usize <= 60 {
            (0..k as usize).for_each(|a| pen.label(out, [a as f64 + 0.5, -k - 0.7], (a + 1).to_string(), Role::Aux));
            (0..k as usize).for_each(|a| pen.label(out, [side - 0.35, -(a as f64) - 0.5], s.terms.get(a).map_or(String::new(), |t| t.k.clone()), Role::Aux));
        }
    } else {
        pen.label(out, [0.5 * n, 0.95], name, Role::Aux);
    }
    if s.rows + s.cols <= 60 {
        (0..s.rows).for_each(|i| pen.label(out, [if t.is_some() { -0.35 } else { side - 0.35 }, -top - i as f64 - 0.5], (s.base[0] + i as i64).to_string(), Role::Aux));
        (0..s.cols).for_each(|j| pen.label(out, [side + j as f64 + 0.5, 0.4], (s.base[1] + j as i64).to_string(), Role::Aux));
    }
    let _ = m;
}

/// 番号ごとの棒と、和なら足した棒。`(左の端の番号の文)` は、棒の左
fn bars(pen: &Pen, out: &mut Scene, s: &Shown, l: &Lanes) {
    let count = s.terms.len();
    let logical = s.fold.logical();
    // 棒の長さ: 0 と、項・途中までの和の全部が入る幅
    let mut sums = vec![0.0];
    if s.fold == Fold::Sum {
        for t in &s.terms {
            let last = sums[sums.len() - 1];
            sums.push(last + t.value.v);
        }
    }
    let all = s.terms.iter().map(|t| t.value.v).chain(sums.iter().copied()).filter(|v| v.is_finite());
    let (lo, hi) = all.fold((0.0, if logical { 3.0 } else { 0.0 }), |(a, b), v| (f64::min(a, v), f64::max(b, v)));
    let hi = pen.row.settings.text("opscale").and_then(|t| t.trim().parse::<f64>().ok()).filter(|v| *v > lo && v.is_finite()).unwrap_or(hi);
    out.knobs.push(Knob { key: "opscale", name: String::new(), value: hi, slider: None });
    let scale = if hi > lo { l.long / (hi - lo) } else { 0.0 };
    let x = |v: f64| l.left + scale * (v - lo);
    let solid = |k: usize| match s.fold {
        Fold::Sum | Fold::Prod => s.held.is_none_or(|h| h == k),
        _ => s.made.by.contains(&k),
    };
    let shape = |k: usize| {
        let v = s.terms[k].value.v;
        if v.is_finite() && v != 0.0 { slab(pen, x(0.0), x(v), l.each[k], l.half).to_vec() } else { Vec::new() }
    };
    let tag = |k: usize| format!("{} = {}: {}", s.letter, s.terms[k].k, s.term_text(&s.terms[k]));
    let split = |on: bool| (0..count).map(|k| (if solid(k) == on { shape(k) } else { Vec::new() }, tag(k))).collect::<Vec<_>>();
    let summed = matches!(s.fold, Fold::Sum | Fold::Prod);
    let class = |list: &[(Vec<P3>, String)]| -> Vec<f32> { list.iter().enumerate().flat_map(|(k, p)| vec![k as f32; p.0.len()]).collect() };
    let on = split(true);
    let colors = class(&on);
    let mut top = pieces(if summed { Role::Main } else { Role::Result }, if summed { "" } else { "答えを決めた番号" }, "opk", on);
    if summed {
        top = top.colored(colors, Palette::Class);
    }
    out.fill(top);
    out.fill(pieces(Role::Aux, "", "opk", split(false)));
    // 0 の線
    let ends = l.each.iter().copied().chain([l.total]).fold((f64::INFINITY, f64::NEG_INFINITY), |(a, b), v| (a.min(v), b.max(v)));
    out.line(Layer::new(Role::Aux, &[pen.put([x(0.0), ends.0 - 0.5]), pen.put([x(0.0), ends.1 + 0.5])]));
    // 足した棒: 項の棒を、頭と尾でつなぐ
    if s.fold == Fold::Sum && count > 0 {
        let list: Vec<(Vec<P3>, String)> = (0..count)
            .map(|k| (if sums[k].is_finite() && sums[k + 1].is_finite() && sums[k] != sums[k + 1] { slab(pen, x(sums[k]), x(sums[k + 1]), l.total, THICK).to_vec() } else { Vec::new() }, format!("{} = {} まで足すと {}", s.letter, s.terms[k].k, crate::equation::format_number(sums[k + 1]))))
            .collect();
        let colors = class(&list);
        out.fill(pieces(Role::Main, "", "opk", list).colored(colors, Palette::Class));
        // 項が多いときは、上から順に足していった値の線
        if count > WRITTEN && sums.iter().all(|v| v.is_finite()) {
            let line: Vec<P3> = (0..count).map(|k| pen.put([x(sums[k + 1]), l.each[k]])).collect();
            out.line(Layer::new(Role::Aux, &line).tone(2).named("ここまでの和"));
        }
    }
    let far = l.left + l.long;
    for k in 0..count {
        let told = count <= WRITTEN || s.held == Some(k) || (s.made.by.len() < 4 && s.made.by.contains(&k));
        if told {
            pen.label(out, [far, l.each[k]], s.term_text(&s.terms[k]), if s.held == Some(k) || s.made.by.contains(&k) { Role::Result } else { Role::Main });
        }
        // 表の行の番号が無い図では、棒の左に番号
        if s.tables.is_none() && count <= WRITTEN {
            pen.label(out, [l.left - 0.6, l.each[k]], s.terms[k].k.clone(), Role::Aux);
        }
    }
    let end = s.made.value.as_ref().map_or("値なし".into(), |v| s.value_text(v));
    pen.label(out, [far, l.total], format!("{} = {end}{}", s.cell_name(s.cell.0, s.cell.1), if s.cut { "（途中まで）" } else { "" }), Role::Result);
    if s.tables.is_none() && count > 0 {
        pen.label(out, [l.left - 0.6, 0.3], s.letter.clone(), Role::Aux);
    }
}

/// 始点 → 中間の点 → 終点の道
fn paths(row: &Row, out: &mut Scene, s: &Shown, t: &Tables) {
    let (m, n, k) = (s.rows, s.cols, t.k);
    let tall = STEP * m.max(n).max(k) as f64;
    let spot = |col: usize, r: usize, of: usize| [REACH * col as f64, -0.5 * tall + STEP * (0.5 * (of as f64 - 1.0) - r as f64)];
    let left = 2.0 * REACH + 2.8;
    let long = 3.2f64.max(0.3 * tall);
    let pen = pen(row, out, (-1.4, left + long + WORDS, -tall - 1.4, 1.2));
    let (i, j) = s.cell;
    let gone = |v: &Num| s.way.map_or(v.v == 0.0, |w| w.absent(v));
    // 答えに入る道か: 選ぶ見方なら決めた番号だけ、止めた番号があればそれだけ
    let counted = |r: usize| match s.held {
        Some(h) => h == r,
        None => !(s.fold.chooses() || s.fold.logical()) || s.made.by.contains(&r),
    };
    let passes = |r: usize| !gone(&t.a[i * k + r]) && !gone(&t.b[r * n + j]);
    let (mut faint, mut main, mut thick): (Vec<P3>, Vec<P3>, Vec<P3>) = Default::default();
    let mut words: Vec<(P, String, bool)> = Vec::new();
    let mut edge = |from: P, to: P, w: &Num, ours: bool, through: bool, share: f64| {
        if gone(w) {
            return;
        }
        let len = (to[0] - from[0]).hypot(to[1] - from[1]).max(1e-9);
        let at = |d: f64| [from[0] + (to[0] - from[0]) * d / len, from[1] + (to[1] - from[1]) * d / len];
        let line = [pen.put(at(DOT)), pen.put(at(len - DOT)), BREAK];
        (if !ours { &mut faint } else if through { &mut thick } else { &mut main }).extend(line);
        if ours {
            words.push((at(share * len), s.value_text(w), through));
        }
    };
    for r in 0..k {
        for q in 0..m {
            edge(spot(0, q, m), spot(1, r, k), &t.a[q * k + r], q == i, counted(r) && passes(r), 0.62);
        }
        for q in 0..n {
            edge(spot(1, r, k), spot(2, q, n), &t.b[r * n + q], q == j, counted(r) && passes(r), 0.38);
        }
    }
    out.line(Layer::new(Role::Faint, &faint).named("ほかの辺"));
    out.line(Layer::new(Role::Main, &main));
    out.line(Layer::new(Role::Result, &thick).named(if s.fold.chooses() { "答えを決めた道" } else { "答えに入る道" }));
    // 丸。始点・終点をたたくと見る成分、中間の点をたたくと止める番号
    let pad = |skip: usize, list: Vec<(Vec<P3>, String)>| std::iter::repeat_with(|| (Vec::new(), String::new())).take(skip).chain(list).collect::<Vec<_>>();
    let starts = (0..m * n).map(|c| if c % n == j { (disc(&pen, spot(0, c / n, m)), format!("始点 {}", c / n + 1)) } else { (Vec::new(), String::new()) }).collect();
    out.fill(pieces(Role::Main, "", "opcell", starts));
    out.fill(pieces(Role::Main, "", "opk", (0..k).map(|r| (disc(&pen, spot(1, r, k)), format!("中間の点 {}: {}", r + 1, s.term_text(&s.terms[r])))).collect()));
    let told = |q: usize| s.answers.as_ref().map_or(String::new(), |v| s.value_text(&v[i * n + q]));
    let ends = (0..n).map(|q| (disc(&pen, spot(2, q, n)), format!("終点 {}: {}", s.base[1] + q as i64, told(q)))).collect();
    out.fill(pieces(Role::Main, "", "opcell", pad(i * n, ends)));
    let ring = |c: P| -> Vec<P3> {
        (0..=ROUND)
            .map(|a| {
                let a = std::f64::consts::TAU * a as f64 / ROUND as f64;
                pen.put([c[0] + 1.18 * DOT * a.cos(), c[1] + 1.18 * DOT * a.sin()])
            })
            .chain([BREAK])
            .collect()
    };
    let mut rings = [ring(spot(0, i, m)), ring(spot(2, j, n))].concat();
    if let Some(h) = s.held.filter(|h| *h < k) {
        rings.extend(ring(spot(1, h, k)));
    }
    out.line(Layer::new(Role::Result, &rings));
    for (at, text, _) in words {
        pen.label(out, at, text, Role::Aux);
    }
    (0..m).for_each(|q| pen.label(out, spot(0, q, m), if m == 1 { "始".into() } else { (s.base[0] + q as i64).to_string() }, Role::Aux));
    (0..k).for_each(|r| pen.label(out, spot(1, r, k), s.terms[r].k.clone(), Role::Aux));
    (0..n).for_each(|q| pen.label(out, spot(2, q, n), (s.base[1] + q as i64).to_string(), Role::Aux));
    let head = |c: usize| [REACH * c as f64, 0.75];
    pen.label(out, head(0), "始点".into(), Role::Aux);
    pen.label(out, head(1), format!("中間の点 {}", s.letter), Role::Aux);
    pen.label(out, head(2), "終点 j".into(), Role::Aux);
    for q in 0..n {
        let c = spot(2, q, n);
        pen.label(out, [c[0] + 1.2 * DOT, c[1]], told(q), if q == j { Role::Result } else { Role::Main });
    }
    let each = (0..k).map(|r| spot(1, r, k)[1]).collect();
    bars(&pen, out, s, &Lanes { left, long, each, half: THICK, total: -tall - 0.5 });
}
