//! $\int_Af\,d\mu$ の行の絵: A の上だけを、0 から f まで塗る（正と負で色を変え、密度の大きい所を濃く）。点の重みは、高さ $f(a)$ の棒と、重みの札

use super::super::draw::{axis, painted_named, plane, set_on_axis, shows, Line, POINTS};
use super::super::exprs::{self, num};
use super::super::mass::{self, Kind, Measure, Meter, Part};
use super::super::{sets::Sets, short};
use super::{almost, exactly, Ask};
use crate::expand::Expander;
use crate::line_set::Span;
use crate::parser::{Expr, SetE};
use crate::scene::{Label, Layer, Role, Scene, BREAK, P3};
use crate::views::{columns, Row};

/// 曲線の点の数の目安（表示範囲の幅あたり）
const SAMPLES: usize = 600;
/// 密度の段ごとの、塗りの重ね方（うすい順。画面の塗りの濃さは 0.08・0.14・0.3）
const SHADES: [&[Role]; 6] = [&[Role::Faint], &[Role::Aux], &[Role::Faint, Role::Aux], &[Role::Main], &[Role::Main, Role::Aux], &[Role::Main, Role::Aux, Role::Aux]];
/// 密度が一定のときの段
const PLAIN: usize = 3;
/// 札を付ける点の数（これより多ければ重なって読めない）
const TAGS: usize = 12;

/// 自己相似な測度の塗りの、表示範囲の幅あたりの帯の数の目安
const STRIPS: f64 = 160.0;

/// 塗りの高さと濃さ
struct Paint {
    /// 段ごとの三角形（正・負）
    fills: [Vec<Vec<P3>>; 2],
    tops: [Vec<P3>; 2],
}

/// 行の絵
pub(in crate::views::measure) fn scene(row: &Row, x: &mut Expander, q: &Ask) -> Scene {
    let mut s = Scene::default();
    match q.dim {
        1 => on_line(&mut s, row, x, q),
        // 平面: 値（f × 密度）の色のマス
        2 if row.flat => {
            if let Ok(e) = almost(x, &q.f, 2).and_then(|e| x.scalar(&e)) {
                let mut m = q.measure.clone();
                for p in &mut m.parts {
                    if let Kind::Density(g) = &mut p.kind {
                        *g = exprs::mul(e.clone(), g.clone());
                    }
                }
                plane(&mut s, row, &m, Some(&q.on));
            }
        }
        _ => {}
    }
    s
}

/// 写した測度は、もとの形のまま描けないので、棒と密度に直せる部分だけ。関数の増分は、密度と点の重みに。自己相似な測度は、`width` より短い
/// 写しの行き先ごとの、大きさ ÷ 幅の密度に
fn drawable(x: &mut Expander, m: &Measure, on: &SetE, width: f64) -> Vec<Part> {
    let mut out = Vec::new();
    for p in &m.parts {
        match &p.kind {
            Kind::Cdf { ends, size, .. } => {
                if let Ok(v) = super::steps::of_cdf(&mut Meter { x }, ends, size, on) {
                    out.extend(v.into_iter().map(|q| Part { scale: exprs::mul(p.scale.clone(), q.scale.clone()), ..q }));
                }
            }
            Kind::Increment { name, f, weight } => {
                if let Ok(v) = super::super::increment::parts(&mut Meter { x }, name, f, weight, on) {
                    let own = |q: Part| if let Some(o) = &p.on { q.within(o) } else { q };
                    out.extend(v.parts.into_iter().map(own).map(|q| Part { scale: exprs::mul(p.scale.clone(), q.scale.clone()), ..q }));
                }
            }
            Kind::Similar { maps, weight, .. } => {
                for (a, b, w) in super::super::selfsimilar::cells(maps, x.params, width) {
                    let q = Part::new(Kind::Density(exprs::mul(num(w / (b - a)), weight.clone())), 1).within(&SetE::closed(num(a), num(b)));
                    let q = if let Some(o) = &p.on { q.within(o) } else { q };
                    out.push(Part { scale: p.scale.clone(), ..q });
                }
            }
            _ => out.push(p.clone()),
        }
    }
    out
}

/// 「面積と柱」の図（文書 41 の CG7）の材料。数直線の上の積分だけ
pub(in crate::views::measure) fn found(row: &Row, x: &mut Expander, q: &Ask) -> Option<columns::Found> {
    let line = axis(row);
    let e = almost(x, &q.f, 1).ok().filter(|_| q.dim == 1)?;
    let (dense, bars) = gather(&line, x, q);
    let stairs = match q.measure.parts.as_slice() {
        [Part { scale, kind: Kind::Increment { f, weight, .. }, on: None, .. }] if [scale, weight].iter().all(|e| **e == num(1.0)) => Some(f.clone()),
        _ => None,
    };
    let reach = Sets::new(row.params).line(&q.on).and_then(|s| s.reach());
    let beyond = reach.is_none_or(|(a, b)| a < line.lo || b > line.hi);
    let cells = cells(&line, &e, &dense).into_iter().filter(|c| c.2.is_finite()).map(|(x, [p, q], g)| (x, [p * g, q * g])).collect();
    let bars = bars.into_iter().map(|(x, height, weight)| columns::Bar { x, height, weight }).collect();
    Some(columns::Found { cells, bars, stairs, beyond }.gathered())
}

/// 部分ごとの、見えている区間と密度
pub(super) type Dense = Vec<(Vec<Span>, Expr)>;

/// 積分する集合の見えている所: 密度の区間と、点の重み（位置, 関数の値, 重み）
pub(super) fn gather(line: &Line, x: &mut Expander, q: &Ask) -> (Dense, Vec<(f64, f64, f64)>) {
    let row = line.row;
    let parts = drawable(x, &q.measure, &q.on, (line.hi - line.lo) / STRIPS);
    let seen = |s: &SetE| mass::seen(s, row.params, line.lo, line.hi);
    let mut dense: Dense = Vec::new();
    let mut bars: Vec<(f64, f64, f64)> = Vec::new();
    for p in &parts {
        let on = match &p.on {
            Some(o) => SetE::Inter(Box::new(o.clone()), Box::new(q.on.clone())),
            None => q.on.clone(),
        };
        let c = exprs::value(&p.scale, row.params).unwrap_or(f64::NAN);
        match &p.kind {
            Kind::Density(g) => {
                let within = SetE::Inter(Box::new(SetE::closed(num(line.lo), num(line.hi))), Box::new(on));
                let Some(set) = Sets::new(row.params).line(&within) else { continue };
                let spans: Vec<Span> = set.irrational.spans.iter().filter(|s| s.hi > s.lo).copied().collect();
                dense.push((spans, exprs::mul(num(c), g.clone())));
            }
            Kind::Point(at) => {
                if (Meter { x }).inside(at, &on).unwrap_or(false) {
                    if let (Some(a), Ok(v)) = (exprs::value(&at[0], row.params), (Meter { x }).value_at(&q.f, at)) {
                        bars.push((a, v.value, c));
                    }
                }
            }
            Kind::Points { n, from, to, weight, at } => {
                let Some(ranges) = (Meter { x }).ranges(n, *from, *to, at, &on) else { continue };
                let count = (row.view[1] - row.view[0]).abs();
                let mut drawn = 0;
                for k in ranges.iter().flat_map(|(a, b)| *a..=b.unwrap_or(a + 400)) {
                    let k = num(k as f64);
                    let place: Vec<Expr> = at.iter().map(|a| exprs::put(a, n, &k)).collect();
                    let (Some(a), Some(w)) = (exprs::value(&place[0], row.params), exprs::value(&exprs::put(weight, n, &k), row.params)) else { continue };
                    if (line.lo..=line.hi).contains(&a) && count > 0.0 && drawn < 400 {
                        if let Ok(v) = (Meter { x }).value_at(&q.f, &place) {
                            bars.push((a, v.value, c * w));
                            drawn += 1;
                        }
                    }
                }
            }
            Kind::Count => {
                let Some(spans) = seen(&on) else { continue };
                if spans.iter().all(Span::is_point) {
                    for s in spans.iter().take(400) {
                        if let Ok(v) = (Meter { x }).value_at(&q.f, &[exactly(s.lo)]) {
                            bars.push((s.lo, v.value, c));
                        }
                    }
                }
            }
            _ => {}
        }
    }
    (dense, bars)
}

fn on_line(scene: &mut Scene, row: &Row, x: &mut Expander, q: &Ask) {
    let line: Line = axis(row);
    let Ok(e) = almost(x, &q.f, 1) else { return };
    let (dense, bars) = gather(&line, x, q);
    let seen = |s: &SetE| mass::seen(s, row.params, line.lo, line.hi);
    let p = painted(&line, &e, &dense);
    for (k, name) in [(0, "正の部分"), (1, "負の部分")] {
        let tone = k as u8;
        for (shade, fill) in p.fills[k].iter().enumerate().filter(|(_, f)| !f.is_empty()) {
            for (j, role) in SHADES[shade].iter().enumerate() {
                let layer = Layer::new(*role, fill).tone(tone);
                painted_named(scene, row, if j == 0 { layer.named(name) } else { layer });
            }
        }
        if !p.tops[k].is_empty() {
            scene.line(Layer::new(Role::Main, &p.tops[k]).tone(tone).named(name));
        }
    }
    if !bars.is_empty() && shows(row, "atoms") {
        let at = |x: f64, y: f64| row.place(&[x, y, 0.0]);
        for (tone, minus) in [(0u8, false), (1, true)] {
            let own: Vec<_> = bars.iter().filter(|b| (b.1 * b.2 < 0.0) == minus).collect();
            if own.is_empty() {
                continue;
            }
            let sticks: Vec<P3> = own.iter().flat_map(|b| [at(b.0, 0.0), at(b.0, b.1), BREAK]).collect();
            let tops: Vec<P3> = own.iter().map(|b| at(b.0, b.1)).collect();
            scene.line(Layer::new(Role::Main, &sticks).tone(tone).named(POINTS));
            scene.point(Layer::new(Role::Closed, &tops).tone(tone).named(POINTS));
        }
        if bars.len() <= TAGS {
            for b in bars.iter().filter(|b| b.2 != 1.0) {
                scene.labels.push(Label { at: at(b.0, b.1), text: format!("×{}", short(b.2)), role: Role::Main });
            }
        }
    }
    if let Some(spans) = seen(&q.on).filter(|s| s.len() <= 200) {
        // ℝ の全体なら、軸に印を付けない
        if !(spans.len() == 1 && spans[0].lo <= line.lo && spans[0].hi >= line.hi) {
            set_on_axis(scene, &line, &spans);
        }
    }
}

/// 細かい区間と、両端の $f$ の値、真ん中の密度（部分の密度の和）
type Cell = ([f64; 2], [f64; 2], f64);

fn cells(line: &Line, e: &Expr, dense: &[(Vec<Span>, Expr)]) -> Vec<Cell> {
    // 区間の端で切った、x の並び
    let mut cuts: Vec<f64> = dense.iter().flat_map(|(s, _)| s.iter().flat_map(|s| [s.lo, s.hi])).collect();
    if cuts.is_empty() {
        return Vec::new();
    }
    cuts.sort_by(f64::total_cmp);
    cuts.dedup();
    let row = line.row;
    let weight = |xs: &[f64], mid: f64| -> Vec<f64> {
        let mut sum = vec![0.0; xs.len()];
        for (_, g) in dense.iter().filter(|(s, _)| s.iter().any(|s| s.lo <= mid && mid <= s.hi)) {
            for (s, v) in sum.iter_mut().zip(exprs::values(g, "x", xs, row.params).unwrap_or_default()) {
                *s += v;
            }
        }
        sum
    };
    let mut cells: Vec<Cell> = Vec::new();
    for w in cuts.windows(2) {
        let mid = 0.5 * (w[0] + w[1]);
        if !dense.iter().any(|(s, _)| s.iter().any(|s| s.lo <= mid && mid <= s.hi)) {
            continue;
        }
        let n = ((SAMPLES as f64 * (w[1] - w[0]) / (line.hi - line.lo)).ceil() as usize).max(2);
        // 端の値が無い関数（1/√x の 0）は、すぐ内側から
        let xs: Vec<f64> = (0..=n).map(|k| w[0] + (w[1] - w[0]) * (k as f64).clamp(1e-6, n as f64 - 1e-6) / n as f64).collect();
        let mids: Vec<f64> = xs.windows(2).map(|p| 0.5 * (p[0] + p[1])).collect();
        let Some(ys) = exprs::values(e, "x", &xs, row.params) else { return Vec::new() };
        let g = weight(&mids, mid);
        cells.extend((0..n).map(|k| ([xs[k], xs[k + 1]], [ys[k], ys[k + 1]], g[k])));
    }
    cells
}

fn painted(line: &Line, e: &Expr, dense: &[(Vec<Span>, Expr)]) -> Paint {
    let steps = || vec![Vec::new(); SHADES.len()];
    let mut out = Paint { fills: [steps(), steps()], tops: [Vec::new(), Vec::new()] };
    let row = line.row;
    let cells = cells(line, e, dense);
    if cells.is_empty() {
        return out;
    }
    let level = |g: f64| g.abs();
    let top = cells.iter().map(|c| level(c.2)).filter(|v| v.is_finite()).fold(0.0, f64::max);
    let flat = cells.iter().all(|c| (level(c.2) - top).abs() <= 1e-9 * top);
    let cap = |y: f64| y.clamp(-50.0 * line.tall, 50.0 * line.tall);
    let at = |x: f64, y: f64| row.place(&[x, cap(y), 0.0]);
    for ([a, b], [p, q], g) in cells {
        if p.is_nan() || q.is_nan() || g == 0.0 || !g.is_finite() {
            continue;
        }
        let shade = if flat { PLAIN } else { ((level(g) / top).sqrt() * SHADES.len() as f64).ceil().clamp(1.0, SHADES.len() as f64) as usize - 1 };
        // 途中で 0 を横切る所は、そこで分ける
        let mut pieces = vec![(a, p, b, q)];
        if p * q < 0.0 {
            let m = a + (b - a) * p / (p - q);
            pieces = vec![(a, p, m, 0.0), (m, 0.0, b, q)];
        }
        for (a, p, b, q) in pieces {
            let k = usize::from((p + q) * g < 0.0);
            if p != 0.0 || q != 0.0 {
                out.fills[k][shade].extend([at(a, 0.0), at(b, 0.0), at(b, q), at(a, 0.0), at(b, q), at(a, p)]);
            }
            out.tops[k].extend([at(a, p), at(b, q), BREAK]);
        }
    }
    out
}
