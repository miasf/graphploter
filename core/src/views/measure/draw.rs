//! 測度の絵: 密度の下の塗り・点の重みの棒と ●、$\mu(A)$ の集合とその上の部分、外測度・容積の被覆（文書 28 の 2.6・2.7a）

use super::exprs::{self, num};
use super::mass::{self, Kind, Mass, Measure, Meter, Part, COORDS};
use super::sets::{self, Rationals, Sets};
use super::short;
use crate::expand::Expander;
use crate::line_set::Span;
use crate::parser::{Expr, Formula, SetE};
use crate::scene::{Frames, Layer, Palette, Part as Moves, Role, Scene, Target, Track, BREAK, P3};
use crate::views::function_spaces::image::{flat, Flat};
use crate::views::Row;

/// 密度の曲線の点の数の目安（表示範囲の幅あたり）
const SAMPLES: usize = 480;
/// 写した測度・分布関数の、帯の数
const BINS: usize = 240;
/// 写した測度の標本の数
const PUSHED: usize = 60_000;
/// 平面の密度のマスの数（1 辺）
const GRID: usize = 64;
/// 被覆の ▶ の段の数の既定（⚙ `stages`。画面の MeasureSettings.svelte と同じ数に）
const STAGES: f64 = 7.0;
/// 段の数の上限（区間の数 2^段 を、番号のまま数えられる所まで）
const DEEPEST: f64 = 50.0;
/// 1 段に描く区間の数（これより細かい区間は、画素より狭い）
const DRAWN: f64 = 4096.0;
/// 被覆の絵に出す有理数の数の目安（数の上限ではなく、これより細かい区間は画素より小さい）
const COVERED: usize = 60;

const DENSITY: &str = "密度";
pub(super) const POINTS: &str = "点の重み";
const ABOVE: &str = "集合の上の部分";

/// 数直線の密度を、x の並びで計算する道具
pub(super) struct Line<'a, 'r> {
    pub row: &'a Row<'r>,
    pub lo: f64,
    pub hi: f64,
    /// 表示範囲の高さ
    pub tall: f64,
}

/// ⚙ の段の数
fn stages(row: &Row) -> u32 {
    row.settings.number("stages", STAGES).floor().clamp(1.0, DEEPEST) as u32
}

/// ⚙ で、点の重み・塗りを描くか
pub(super) fn shows(row: &Row, key: &str) -> bool {
    row.settings.on(key, true)
}

/// 点の重み（位置, 重み）
type Atom = (f64, f64);

impl Line<'_, '_> {
    fn value(&self, e: &Expr) -> f64 {
        exprs::value(e, self.row.params).unwrap_or(f64::NAN)
    }

    /// 制限の集合の、見えている所
    fn spans(&self, on: Option<&SetE>) -> Vec<Span> {
        match on {
            None => vec![Span::closed(self.lo, self.hi)],
            Some(s) => mass::seen(s, self.row.params, self.lo, self.hi).unwrap_or_default(),
        }
    }

    /// 部分の密度の高さ（区間ごとの折れ線 (x, y)）と、点の重み
    fn part(&self, p: &Part, x: &mut Expander) -> (Vec<Vec<[f64; 2]>>, Vec<Atom>) {
        let c = self.value(&p.scale);
        let (mut curves, mut atoms) = (Vec::new(), Vec::new());
        let on = self.spans(p.on.as_ref());
        let inside = |v: f64| on.iter().any(|s| s.contains(v));
        match &p.kind {
            Kind::Density(g) => {
                for s in on.iter().filter(|s| s.hi > s.lo) {
                    let n = ((SAMPLES as f64 * (s.hi - s.lo) / (self.hi - self.lo)).ceil() as usize).max(2);
                    // 端の値が無い密度（1/x の 0）は、すぐ内側から
                    let xs: Vec<f64> = (0..=n).map(|k| s.lo + (s.hi - s.lo) * (k as f64).clamp(1e-6, n as f64 - 1e-6) / n as f64).collect();
                    let xs = if g.uses_var("x") { xs } else { vec![s.lo, s.hi] };
                    let ys = exprs::values(g, "x", &xs, self.row.params).unwrap_or_default();
                    curves.push(xs.iter().zip(ys).map(|(x, y)| [*x, c * y]).collect());
                }
            }
            Kind::Point(at) => {
                let v = self.value(&at[0]);
                if inside(v) {
                    atoms.push((v, c));
                }
            }
            Kind::Points { n, from, to, weight, at } => {
                // 見える高さのものだけ（1/2000 より低い棒は、画面の線の太さに隠れる）
                let count = to.map_or(100_000, |t| t - from + 1).clamp(0, 100_000) as usize;
                let ks: Vec<f64> = (0..count).map(|k| (from + k as i64) as f64).collect();
                let (ws, xs) = (exprs::values(weight, n, &ks, self.row.params), exprs::values(&at[0], n, &ks, self.row.params));
                let low = self.tall / 2000.0;
                atoms.extend(xs.unwrap_or_default().into_iter().zip(ws.unwrap_or_default()).map(|(x, w)| (x, c * w)).filter(|(x, w)| w.abs() > low && inside(*x)));
            }
            Kind::Count => {
                // 点の集まりに制限した、数える測度
                if p.on.is_some() && on.iter().all(Span::is_point) {
                    atoms.extend(on.iter().map(|s| (s.lo, c)));
                }
            }
            Kind::Cdf { ends, size, .. } => {
                let between = exprs::of_ends(size, ends, self.row.params);
                let step = (self.hi - self.lo) / BINS as f64;
                let mut flat = Vec::new();
                for k in 0..BINS {
                    let (a, b) = (self.lo + step * k as f64, self.lo + step * (k + 1) as f64);
                    let all = between(a, b);
                    // 帯を半分に割っていって、大きさの減らない側に跳びがある
                    let (mut p, mut q) = (a, b);
                    for _ in 0..40 {
                        let m = 0.5 * (p + q);
                        if between(p, m) >= between(m, q) { q = m } else { p = m }
                    }
                    let jump = between(p, q);
                    let jump = if jump > 1e-6 { jump } else { 0.0 };
                    if jump > 0.0 && inside(q) {
                        let round = (q * 1e6).round() / 1e6;
                        atoms.push((round, c * jump));
                    }
                    let y = c * (all - jump) / step;
                    flat.extend([[a, y], [b, y]]);
                }
                curves.push(flat);
            }
            Kind::Increment { name, f, weight } => {
                // 見えている範囲の、密度と点の重み
                let seen = SetE::Interval { lo: num(self.lo), hi: num(self.hi), lo_open: false, hi_open: false };
                let own = super::increment::parts(&mut Meter { x }, name, f, weight, &seen).map(|l| l.parts).unwrap_or_default();
                for q in own {
                    let (cs, points) = self.part(&q, x);
                    curves.extend(cs.into_iter().filter(|_| p.on.is_none()).map(|l| l.into_iter().map(|[x, y]| [x, c * y]).collect()));
                    atoms.extend(points.into_iter().filter(|a| inside(a.0)).map(|(x, w)| (x, c * w)));
                    // 制限した測度は、密度を制限の集合の上だけに
                    if let (Some(on), true) = (&p.on, matches!(q.kind, Kind::Density(_))) {
                        let (cs, _) = self.part(&q.clone().within(on), x);
                        curves.extend(cs.into_iter().map(|l| l.into_iter().map(|[x, y]| [x, c * y]).collect()));
                    }
                }
            }
            Kind::Similar { maps, weight, .. } => {
                // 写しの行き先ごとの、大きさ ÷ 幅の帯
                let step = (self.hi - self.lo) / BINS as f64;
                for (a, b, w) in super::selfsimilar::cells(maps, self.row.params, step).into_iter().filter(|s| s.1 >= self.lo && s.0 <= self.hi && inside(0.5 * (s.0 + s.1))) {
                    let g = exprs::values(weight, "x", &[0.5 * (a + b)], self.row.params).map_or(1.0, |v| v[0]);
                    let y = c * g * w / (b - a);
                    curves.push(vec![[a, y], [b, y]]);
                }
            }
            // 折れ目が全部分かる写像は、式のままの密度と点の重み
            Kind::Image { map, of } if self.exact_image(map, of).is_some() => {
                let Some(flat) = self.exact_image(map, of) else { return (curves, atoms) };
                for l in flat.curves(c) {
                    if p.on.is_none() {
                        curves.push(l);
                        continue;
                    }
                    curves.extend(on.iter().map(|s| l.iter().filter(|q| s.contains(q[0])).copied().collect()));
                }
                atoms.extend(flat.atoms(c).into_iter().filter(|a| inside(a.0)));
            }
            Kind::Image { map, of } => {
                // もとの密度の標本を写して、帯ごとに集める（点の重みは写してある）
                let mut bins = vec![0.0; BINS];
                let step = (self.hi - self.lo) / BINS as f64;
                for (at, w) in self.source(of, x) {
                    let Some(v) = exprs::values(&map[0], "x", &at, self.row.params) else { break };
                    for (v, w) in v.iter().zip(&w) {
                        let k = ((v - self.lo) / step).floor();
                        if (0.0..BINS as f64).contains(&k) {
                            bins[k as usize] += w;
                        }
                    }
                }
                curves.push(bins.iter().enumerate().flat_map(|(k, w)| {
                    let (a, y) = (self.lo + step * k as f64, c * w / step);
                    [[a, y], [a + step, y]]
                }).collect());
            }
            Kind::Product(..) => {}
        }
        (curves, atoms)
    }

    fn exact_image(&self, map: &[Expr], of: &Measure) -> Option<std::rc::Rc<Flat>> {
        let [map] = map else { return None };
        flat(map, of, self.row.params)
    }

    /// もとの測度の密度の標本（点と、点の受け持つ大きさ）。1 次元の密度だけ
    fn source(&self, of: &Measure, x: &mut Expander) -> Vec<(Vec<f64>, Vec<f64>)> {
        let reach = 10.0 * self.lo.abs().max(self.hi.abs()).max(1.0);
        let mut out = Vec::new();
        for p in &of.parts {
            let c = self.value(&p.scale);
            match &p.kind {
                Kind::Density(g) if p.dim <= 1 => {
                    let wide = Line { row: self.row, lo: -reach, hi: reach, tall: self.tall };
                    let on = wide.spans(p.on.as_ref());
                    let total: f64 = on.iter().map(|s| s.hi - s.lo).sum();
                    for s in on.iter().filter(|s| s.hi > s.lo) {
                        let n = ((PUSHED as f64 * (s.hi - s.lo) / total).ceil() as usize).max(16);
                        let h = (s.hi - s.lo) / n as f64;
                        let xs: Vec<f64> = (0..n).map(|k| s.lo + h * (k as f64 + 0.5)).collect();
                        let w = exprs::values(g, "x", &xs, self.row.params).unwrap_or_default();
                        out.push((xs, w.into_iter().map(|w| if w.is_finite() { c * w * h } else { 0.0 }).collect()));
                    }
                }
                // 写した測度を、もう一度写すとき
                Kind::Image { map, of } => {
                    for (at, w) in self.source(of, x) {
                        let v = exprs::values(&map[0], "x", &at, self.row.params).unwrap_or_default();
                        out.push((v, w.into_iter().map(|w| c * w).collect()));
                    }
                }
                _ => {}
            }
        }
        out
    }
}

/// 折れ線の和を、区切り `spans` の中で塗る。`tops` は上の線
struct Painted {
    fills: Vec<P3>,
    tops: Vec<P3>,
}

/// 折れ線の集まりの和の高さ（折れ線の外は 0。左から見るか右から見るかは `side`）
fn height(curves: &[Vec<[f64; 2]>], x: f64, side: f64) -> f64 {
    curves
        .iter()
        .map(|c| {
            let (first, last) = (c[0][0], c[c.len() - 1][0]);
            let out = x < first || x > last || (x == first && side < 0.0) || (x == last && side > 0.0);
            if out || c.len() < 2 {
                return 0.0;
            }
            // 同じ x が 2 つ続く所（段）は、見る側の値
            let k = if side > 0.0 { c.partition_point(|p| p[0] <= x) } else { c.partition_point(|p| p[0] < x) }.clamp(1, c.len() - 1);
            let (p, q) = (c[k - 1], c[k]);
            if q[0] == p[0] { q[1] } else { p[1] + (q[1] - p[1]) * ((x - p[0]) / (q[0] - p[0])).clamp(0.0, 1.0) }
        })
        .sum()
}

fn paint(line: &Line, curves: &[Vec<[f64; 2]>], spans: &[Span]) -> Painted {
    let mut xs: Vec<f64> = curves.iter().flatten().map(|p| p[0]).collect();
    xs.extend(spans.iter().flat_map(|s| [s.lo, s.hi]));
    xs.sort_by(f64::total_cmp);
    xs.dedup();
    // とても高い所は、画面の外で切る
    let cap = |y: f64| if y.is_nan() { 0.0 } else { y.clamp(-50.0 * line.tall, 50.0 * line.tall) };
    let mut out = Painted { fills: Vec::new(), tops: Vec::new() };
    let at = |x: f64, y: f64| line.row.place(&[x, y, 0.0]);
    for s in spans.iter().filter(|s| s.hi > s.lo) {
        let inner: Vec<f64> = xs.iter().copied().filter(|x| (s.lo..=s.hi).contains(x)).collect();
        for w in inner.windows(2) {
            let (a, b) = (w[0], w[1]);
            let (p, q) = (cap(height(curves, a, 1.0)), cap(height(curves, b, -1.0)));
            if p == 0.0 && q == 0.0 {
                continue;
            }
            out.fills.extend([at(a, 0.0), at(b, 0.0), at(b, q), at(a, 0.0), at(b, q), at(a, p)]);
            out.tops.extend([at(a, p), at(b, q), BREAK]);
        }
    }
    out
}

/// 塗りの層。⚙ で塗らないときは、見えない三角形 1 つにする（塗りが無くなると ⚙ の「面の濃さ」の欄が消えて、下の欄の位置が動くため）
fn painted(scene: &mut Scene, row: &Row, fills: &[P3], role: Role, name: &str) {
    if shows(row, "paint") {
        scene.fill(Layer::new(role, fills).named(name));
    } else if let Some(p) = fills.first() {
        scene.fill(Layer::new(role, &[*p; 3]));
    }
}

/// [`painted`] の、名前・色の付いた層のもの
pub(super) fn painted_named(scene: &mut Scene, row: &Row, layer: Layer) {
    let points: Vec<P3> = layer.points.chunks_exact(3).map(|p| [p[0], p[1], p[2]]).collect();
    if shows(row, "paint") {
        scene.fill(layer);
    } else if let (Some(p), true) = (points.first(), scene.fills.is_empty()) {
        scene.fill(Layer::new(layer.role, &[*p; 3]));
    }
}

fn layers(scene: &mut Scene, line: &Line, atoms: &[Atom], role: Role) {
    if atoms.is_empty() || !shows(line.row, "atoms") {
        return;
    }
    let at = |x: f64, y: f64| line.row.place(&[x, y, 0.0]);
    let sticks: Vec<P3> = atoms.iter().flat_map(|(x, w)| [at(*x, 0.0), at(*x, *w), BREAK]).collect();
    let tops: Vec<P3> = atoms.iter().map(|(x, w)| at(*x, *w)).collect();
    scene.line(Layer::new(role, &sticks).named(POINTS));
    scene.point(Layer::new(if role == Role::Main { Role::Closed } else { role }, &tops).named(POINTS));
}

/// 同じ点の重みを 1 つに足す
fn gathered(mut atoms: Vec<Atom>) -> Vec<Atom> {
    atoms.sort_by(|a, b| a.0.total_cmp(&b.0));
    let mut out: Vec<Atom> = Vec::new();
    for (x, w) in atoms {
        match out.last_mut() {
            Some(l) if (l.0 - x).abs() <= 1e-12 * (1.0 + x.abs()) => l.1 += w,
            _ => out.push((x, w)),
        }
    }
    out
}

fn line_parts(line: &Line, m: &Measure, x: &mut Expander) -> (Vec<Vec<[f64; 2]>>, Vec<Atom>) {
    let (mut curves, mut atoms) = (Vec::new(), Vec::new());
    for p in &m.parts {
        let (c, a) = line.part(p, x);
        curves.extend(c.into_iter().filter(|c| c.len() >= 2));
        atoms.extend(a);
    }
    (curves, gathered(atoms))
}

pub(super) fn axis<'a, 'r>(row: &'a Row<'r>) -> Line<'a, 'r> {
    Line { row, lo: row.view[0], hi: row.view[1], tall: (row.view[3] - row.view[2]).abs() }
}

/// 部分の説明（「密度＋点の重み 1 個」）
fn describe(m: &Measure) -> String {
    let mut out: Vec<String> = Vec::new();
    let mut points = 0usize;
    let mut add = |t: &str| {
        if !out.iter().any(|o| o == t) {
            out.push(t.into());
        }
    };
    for p in &m.parts {
        match &p.kind {
            Kind::Density(_) => add(DENSITY),
            Kind::Point(_) => points += 1,
            Kind::Points { from, to: Some(to), .. } => points += (to - from + 1).max(0) as usize,
            Kind::Points { .. } => add("終わりの無い列の点の重み"),
            Kind::Count => add("数える測度"),
            Kind::Cdf { .. } => add("区間の大きさで決めた測度"),
            Kind::Increment { name, .. } => add(&format!("{name} の増分")),
            Kind::Similar { .. } => add("自己相似な測度"),
            Kind::Image { .. } => add("写した測度"),
            Kind::Product(..) => add("積の測度"),
        }
    }
    if points > 0 {
        add(&format!("{POINTS} {points} 個"));
    }
    out.join("＋")
}

/// 測度の行の絵
pub(super) fn measure_scene(row: &Row, m: &Measure, name: &str) -> Result<Scene, String> {
    let defs = crate::expand::current_defs();
    let mut x = Expander::new(&defs, row.params);
    let dim = m.dim().max(1);
    let mut s = Scene::new(format!("測度{name}（{}）", if m.parts.is_empty() { "0".to_string() } else { describe(m) }));
    if !row.draw {
        return Ok(s);
    }
    // 全体の大きさ
    let whole = if dim == 1 { SetE::Numbers('ℝ') } else { SetE::Product(vec![SetE::Numbers('ℝ'); dim]) };
    if dim == 1 || !m.parts.iter().any(|p| matches!(p.kind, Kind::Image { .. } | Kind::Product(..))) {
        if let Ok(all) = (Meter { x: &mut x }).measure(m, &whole) {
            let v = all.value;
            s.note(if v.is_infinite() {
                "全体の大きさは ∞".to_string()
            } else if (v - 1.0).abs() < 1e-9 {
                "全体の大きさは 1（確率の測度）".to_string()
            } else {
                format!("全体の大きさは {}", short(v))
            });
        }
    }
    match dim {
        1 => {
            let line = axis(row);
            let (curves, atoms) = line_parts(&line, m, &mut x);
            if let Some(low) = curves.iter().flatten().find(|p| p[1] < -1e-9) {
                s.note(format!("密度が負の所があります（x = {} の近く）。符号つきの大きさとして足します", short(low[0])));
            }
            let p = paint(&line, &curves, &[Span::closed(line.lo, line.hi)]);
            painted(&mut s, row, &p.fills, Role::Main, DENSITY);
            s.line(Layer::new(Role::Main, &p.tops).named(DENSITY));
            layers(&mut s, &line, &atoms, Role::Main);
            for p in &m.parts {
                if let Kind::Similar { name, maps, .. } = &p.kind {
                    if let Ok((sys, _)) = super::selfsimilar::system(maps, row.params) {
                        s.note(super::selfsimilar::nature_note(name, &sys));
                        s.note("帯の高さは、写しの行き先ごとの大きさ ÷ 幅です（細かくするほど高くなり、密度には落ち着きません）");
                    }
                }
            }
            if m.parts.iter().any(|p| matches!(p.kind, Kind::Image { .. })) {
                // 写した部分ごとの、密度と点の重みの式
                let exact: Option<Vec<String>> = m
                    .parts
                    .iter()
                    .filter_map(|p| if let Kind::Image { map, of } = &p.kind { Some((map, of, p)) } else { None })
                    .map(|(map, of, p)| if p.on.is_none() && exprs::value(&p.scale, row.params) == Some(1.0) { line.exact_image(map, of).map(|f| f.note()) } else { None })
                    .collect();
                s.note(exact.map(|v| v.join("。")).unwrap_or_else(|| "写した測度の密度は、標本を帯に集めた見積もりです（大きさの計算には使いません）".into()));
            }
        }
        2 => plane(&mut s, row, m, None),
        _ => {}
    }
    Ok(s)
}

/// 平面の点が、集合に入るか（まとめて。条件が計算できなければ None）
fn mask(s: &SetE, xs: &[f64], ys: &[f64], row: &Row) -> Option<Vec<bool>> {
    let names = &COORDS[..2];
    let f = sets::flat(&Formula::In(sets::point_of(names), s.clone()), names, Rationals::None, row.params, 0).ok()?;
    if f == Formula::True || f == Formula::False {
        return Some(vec![f == Formula::True; xs.len()]);
    }
    let clauses = crate::logic::clauses(&f, &[], &crate::expand::set_def).ok()?;
    let mut out = vec![false; xs.len()];
    for clause in clauses {
        let mut ok = vec![true; xs.len()];
        for l in clause {
            let d = crate::expand::expand(&exprs::sub(l.l, l.r), row.params).ok()?;
            let p = crate::eval::Program::compile_with(&d, names, row.params).ok()?;
            let mut v = vec![0.0; xs.len()];
            p.eval_batch_real(&[xs, ys], &mut v);
            for (o, v) in ok.iter_mut().zip(&v) {
                *o &= match l.op {
                    crate::logic::Op::Eq => *v == 0.0,
                    crate::logic::Op::Ne => *v != 0.0,
                    crate::logic::Op::Le => *v <= 0.0,
                    crate::logic::Op::Lt => *v < 0.0,
                };
            }
        }
        out.iter_mut().zip(ok).for_each(|(a, b)| *a |= b);
    }
    Some(out)
}

/// 平面の測度: 密度は色のマス、点の重みは ●、点 × 長さは線。`within` があれば、その集合の中だけ
pub(super) fn plane(scene: &mut Scene, row: &Row, m: &Measure, within: Option<&SetE>) {
    let (x0, x1, y0, y1) = (row.view[0], row.view[1], row.view[2], row.view[3]);
    let (dx, dy) = ((x1 - x0) / GRID as f64, (y1 - y0) / GRID as f64);
    let cell = |k: usize| (x0 + dx * (k % GRID) as f64, y0 + dy * (k / GRID) as f64);
    let (xs, ys): (Vec<f64>, Vec<f64>) = (0..GRID * GRID).map(cell).map(|(x, y)| (x + 0.5 * dx, y + 0.5 * dy)).unzip();
    let mut heat = vec![0.0; GRID * GRID];
    let mut dots: Vec<(P3, f64)> = Vec::new();
    let mut lines: Vec<P3> = Vec::new();
    let both = |on: Option<&SetE>| match (on, within) {
        (Some(a), Some(b)) => Some(SetE::Inter(Box::new(a.clone()), Box::new(b.clone()))),
        (a, b) => a.or(b).cloned(),
    };
    for p in &m.parts {
        let c = exprs::value(&p.scale, row.params).unwrap_or(f64::NAN);
        let on = both(p.on.as_ref());
        let seen = |x: f64, y: f64| on.as_ref().is_none_or(|s| mask(s, &[x], &[y], row).is_some_and(|m| m[0]));
        match &p.kind {
            Kind::Density(g) => {
                let Ok(prog) = crate::eval::Program::compile_with(g, &COORDS[..2], row.params) else { continue };
                let mut v = vec![0.0; xs.len()];
                prog.eval_batch_real(&[&xs, &ys], &mut v);
                let ok = on.as_ref().map_or(Some(vec![true; xs.len()]), |s| mask(s, &xs, &ys, row)).unwrap_or_default();
                heat.iter_mut().zip(v).zip(ok).filter(|(_, ok)| *ok).for_each(|((h, v), _)| *h += c * v);
            }
            Kind::Point(at) => {
                let v: Vec<f64> = at.iter().map(|e| exprs::value(e, row.params).unwrap_or(f64::NAN)).collect();
                if within.is_none() || crate::claim::line::belongs(&Expr::Tuple(at.clone()), within.unwrap_or(&SetE::Empty), row.params).is_some_and(|(a, _)| a == crate::belongs::Answer::Yes) {
                    dots.push((row.place(&v), c));
                }
            }
            Kind::Product(a, b) => {
                for (p, other, upright) in [(a, b, true), (b, a, false)] {
                    let (Kind::Point(at), Kind::Density(_)) = (&p.kind, &other.kind) else { continue };
                    let v = exprs::value(&at[0], row.params).unwrap_or(f64::NAN);
                    let (lo, hi) = if upright { (y0, y1) } else { (x0, x1) };
                    let n = 400;
                    let at = |t: f64| if upright { (v, t) } else { (t, v) };
                    for k in 0..n {
                        let (s, t) = (lo + (hi - lo) * k as f64 / n as f64, lo + (hi - lo) * (k + 1) as f64 / n as f64);
                        let (mx, my) = at(0.5 * (s + t));
                        if seen(mx, my) {
                            let ((a, b), (c, d)) = (at(s), at(t));
                            lines.extend([row.place(&[a, b, 0.0]), row.place(&[c, d, 0.0]), BREAK]);
                        }
                    }
                }
            }
            _ => {}
        }
    }
    let role = if within.is_some() { Role::Result } else { Role::Main };
    let (mut fills, mut values) = (Vec::new(), Vec::new());
    for (k, h) in heat.iter().enumerate().filter(|(_, h)| **h != 0.0 && h.is_finite()) {
        let (x, y) = cell(k);
        let at = |i: f64, j: f64| row.place(&[x + i * dx, y + j * dy, 0.0]);
        fills.extend([at(0.0, 0.0), at(1.0, 0.0), at(1.0, 1.0), at(0.0, 0.0), at(1.0, 1.0), at(0.0, 1.0)]);
        values.extend([*h as f32; 6]);
    }
    let level = values.first().is_none_or(|v| values.iter().all(|w| w == v));
    if !fills.is_empty() {
        let layer = Layer::new(role, &fills).named(if within.is_some() { ABOVE } else { DENSITY });
        scene.fill(if level { layer } else { layer.colored(values, Palette::Value) });
    }
    if !lines.is_empty() {
        scene.line(Layer::new(role, &lines).named("線の上の長さ"));
    }
    if !dots.is_empty() {
        scene.point(Layer::new(Role::Closed, &dots.iter().map(|d| d.0).collect::<Vec<_>>()).named(POINTS));
        for (at, w) in dots {
            scene.labels.push(crate::scene::Label { at, text: short(w), role: Role::Main });
        }
    }
}

/// 数直線の集合を軸の上に（区間は太い線、点と端は ● ○）
pub(super) fn set_on_axis(scene: &mut Scene, line: &Line, spans: &[Span]) {
    let at = |x: f64| line.row.place(&[x, 0.0, 0.0]);
    let thick: Vec<P3> = spans.iter().filter(|s| s.hi > s.lo).flat_map(|s| [at(s.lo), at(s.hi), BREAK]).collect();
    if !thick.is_empty() {
        scene.line(Layer::new(Role::Result, &thick).named("集合"));
    }
    // 画面の端で切った所には、印を付けない
    let own = |x: f64| x > line.lo && x < line.hi;
    let (mut closed, mut open): (Vec<P3>, Vec<P3>) = (Vec::new(), Vec::new());
    // 多ければ印を省く（画素より細かい）
    if spans.len() <= 200 {
        for s in spans {
            for (x, is_open) in [(s.lo, s.lo_open), (s.hi, s.hi_open)] {
                if own(x) {
                    if is_open { open.push(at(x)) } else { closed.push(at(x)) }
                }
                if s.is_point() {
                    break;
                }
            }
        }
    }
    if !closed.is_empty() {
        scene.point(Layer::new(Role::Closed, &closed).named("集合"));
    }
    if !open.is_empty() {
        scene.point(Layer::new(Role::Open, &open).named("集合"));
    }
}

/// $\mu(A)$ の行に重ねる絵: 集合と、その上の部分
pub(super) fn set_scene(row: &Row, m: &Measure, s: &SetE, text: &str) -> Scene {
    let mut scene = Scene::default();
    let dim = crate::logic::arity(&sets::opened(s, row.params), &crate::expand::set_def).unwrap_or(0);
    let defs = crate::expand::current_defs();
    let mut x = Expander::new(&defs, row.params);
    match dim {
        1 => {
            let line = axis(row);
            let Some(spans) = mass::seen(s, row.params, line.lo, line.hi) else { return scene };
            let (curves, atoms) = line_parts(&line, m, &mut x);
            // 有理数だけの所は、長さが無いので塗らない
            let thick = Sets::new(row.params)
                .line(&SetE::Inter(Box::new(SetE::closed(num(line.lo), num(line.hi))), Box::new(s.clone())))
                .map(|c| c.irrational.spans.iter().filter(|s| s.hi > s.lo).copied().collect::<Vec<_>>())
                .unwrap_or_default();
            let p = paint(&line, &curves, &thick);
            if !p.fills.is_empty() {
                painted(&mut scene, row, &p.fills, Role::Result, ABOVE);
            }
            // 点の重みは、本当に集合に入るものだけ
            let set = sets::opened(s, row.params);
            let inside = |v: f64| crate::claim::line::belongs(&num(v), &set, row.params).map_or_else(|| spans.iter().any(|s| s.contains(v)), |(a, _)| a == crate::belongs::Answer::Yes);
            let atoms: Vec<Atom> = atoms.into_iter().filter(|(v, _)| inside(*v)).collect();
            layers(&mut scene, &line, &atoms, Role::Result);
            set_on_axis(&mut scene, &line, &spans);
        }
        2 if row.flat => {
            // 滑らかな形で描ける集合は、いつもの領域の絵で
            let plain = m.parts.iter().all(|p| matches!(&p.kind, Kind::Density(g) if !COORDS.iter().any(|n| g.uses_var(n))) && p.on.is_none());
            let figure = plain.then(|| crate::figure_of(text, row, &row.view, &[(0.0, std::f64::consts::TAU); 3]).ok()).flatten();
            match figure {
                Some(f) if !f.fills.is_empty() => {
                    let place = |v: &[f64]| -> Vec<P3> { v.chunks_exact(3).map(|p| row.place(p)).collect() };
                    scene.fill(Layer::new(Role::Result, &place(&f.fills)).named(ABOVE));
                    if !f.lines.is_empty() {
                        scene.line(Layer::new(Role::Result, &place(&f.lines)).named("集合"));
                    }
                }
                _ => plane(&mut scene, row, m, Some(s)),
            }
        }
        _ => {}
    }
    scene
}

// ---------------------------------------------------------------------------
// 被覆
// ---------------------------------------------------------------------------

/// コマごとに別の線の集まり（▶ で 1 つずつ見せる）
struct Stages {
    points: Vec<P3>,
    shown: Vec<f64>,
    times: Vec<f64>,
    texts: Vec<String>,
}

impl Stages {
    fn new() -> Stages {
        Stages { points: Vec::new(), shown: Vec::new(), times: Vec::new(), texts: Vec::new() }
    }

    fn push(&mut self, time: f64, lines: Vec<P3>, text: String) {
        self.shown.extend([self.points.len() as f64, lines.len() as f64]);
        self.points.extend(lines);
        self.times.push(time);
        self.texts.push(text);
    }

    fn finish(self, scene: &mut Scene, name: &str, layer: &str) {
        if self.points.is_empty() {
            return;
        }
        let line = scene.line(Layer::new(Role::Main, &self.points).named(layer));
        let at = self.times.len().min(3) - 1;
        scene.frames = Some(Frames { name: name.into(), times: self.times, at, tracks: vec![Track { target: Target::Lines(line), part: Moves::Shown, data: self.shown }], texts: self.texts });
    }
}

/// 軸の上の箱（`tall` が負なら下側）
fn block(row: &Row, a: f64, b: f64, tall: f64) -> [P3; 6] {
    let at = |x: f64, y: f64| row.place(&[x, y, 0.0]);
    [at(a, 0.0), at(a, tall), at(b, tall), at(b, 0.0), at(a, 0.0), BREAK]
}

fn coprime(mut a: f64, mut b: f64) -> bool {
    while b != 0.0 {
        (a, b) = (b, a % b);
    }
    a == 1.0
}

/// 分母の小さい順の有理数（[lo, hi] の中）
fn rationals(lo: f64, hi: f64, count: usize) -> Vec<f64> {
    let mut out: Vec<f64> = Vec::new();
    let mut q = 1.0;
    while out.len() < count && q < 400.0 {
        let mut p = (lo * q).ceil();
        while p <= hi * q && out.len() < count {
            if coprime(p.abs(), q) {
                out.push(p / q);
            }
            p += 1.0;
        }
        q += 1.0;
    }
    out
}

/// 外測度・内測度の行の絵: 集合を、長さの合計が大きさに近い（可算個の）区間で覆う
pub(super) fn cover_scene(row: &Row, s: &SetE, size: &Mass, inner: bool) -> Scene {
    let mut scene = Scene::default();
    let line = axis(row);
    let Some(spans) = mass::seen(s, row.params, line.lo, line.hi) else { return scene };
    set_on_axis(&mut scene, &line, &spans);
    // 軸の下側に描く（容積の行の、有限個の区間は上側。並べて見比べられるように）
    let tall = -0.05 * line.tall;
    let Some(c) = Sets::new(row.params).line(&SetE::Inter(Box::new(SetE::closed(num(line.lo), num(line.hi))), Box::new(s.clone()))) else { return scene };
    let thick: Vec<Span> = c.irrational.spans.iter().filter(|s| s.hi > s.lo).copied().collect();
    // 長さの無い所の点: 有理数だけの区間は分母の小さい順、ほかは点そのもの
    let mut thin: Vec<f64> = c.rational.spans.iter().filter(|s| s.hi > s.lo).flat_map(|s| rationals(s.lo, s.hi, COVERED)).chain(spans.iter().filter(|s| s.is_point()).map(|s| s.lo)).collect();
    thin.retain(|x| !thick.iter().any(|s| s.contains(*x)));
    thin.truncate(4 * COVERED);
    let mut steps = Stages::new();
    let width: f64 = thick.iter().map(|s| s.hi - s.lo).sum();
    let count = thick.len().max(1) as f64;
    for k in 0..stages(row) {
        let e = 0.5f64.powi(k as i32);
        let mut lines = Vec::new();
        for t in &thick {
            // 覆うなら少し広く、中に入れるなら少し狭く
            let d = 0.25 * e / count * if inner { -1.0 } else { 1.0 };
            if t.lo - d < t.hi + d {
                lines.extend(block(row, t.lo - d, t.hi + d, tall));
            }
        }
        if !inner {
            // j 番目の点は幅 ε/2^{j+2} の区間で
            lines.extend(thin.iter().enumerate().flat_map(|(j, x)| block(row, x - e * 0.5f64.powi(j as i32 + 3), x + e * 0.5f64.powi(j as i32 + 3), tall)));
        }
        if lines.is_empty() {
            break;
        }
        let total = if inner { (width - 0.5 * e).max(0.0) } else { width + e };
        let text = if inner { format!("中に入れた閉じた区間の長さの合計 {}", short(total)) } else { format!("ε = {}: 区間の長さの合計は {} より小さい", short(e), short(total)) };
        steps.push(f64::from(k), lines, text);
    }
    steps.finish(&mut scene, "段", if inner { "中に入れた区間" } else { "覆う区間" });
    if size.value.is_infinite() {
        scene.note("見えている所だけの絵です");
    }
    scene
}

/// ジョルダン外容積・内容積の行の絵: 同じ幅の、有限個の区間で外と内から
pub(super) fn grid_scene(row: &Row, s: &SetE, text: &str) -> Scene {
    let mut scene = Scene::default();
    let set = sets::opened(s, row.params);
    let dim = crate::logic::arity(&set, &crate::expand::set_def).unwrap_or(0);
    if dim == 2 && row.flat {
        // 平面はマス目の絵（文書 25 の FV13）。マスで調べられない集合（有理点など）は絵なし
        let h = 2f64.powf(((row.view[1] - row.view[0]) / 16.0).log2().round());
        let source = format!("{{cells}} ({text},{h})");
        let settings = crate::views::Settings::parse("steps=4");
        let cells = Row { source: &source, settings: &settings, ..*row };
        return match crate::views::cells::row(&cells) {
            Ok(crate::views::Shaped::Scene(s)) => s,
            _ => scene,
        };
    }
    if dim != 1 {
        return scene;
    }
    let line = axis(row);
    let Some(c) = Sets::new(row.params).line(&SetE::Inter(Box::new(SetE::closed(num(line.lo), num(line.hi))), Box::new(s.clone()))) else { return scene };
    let (outer, inner) = (c.closure(), c.interior());
    let spans = mass::seen(s, row.params, line.lo, line.hi).unwrap_or_default();
    set_on_axis(&mut scene, &line, &spans);
    let (Some(lo), Some(hi)) = (outer.spans.first().map(|s| s.lo), outer.spans.last().map(|s| s.hi)) else { return scene };
    if hi <= lo {
        return scene;
    }
    let tall = 0.06 * line.tall;
    let mut steps = Stages::new();
    for k in 1..=stages(row) {
        let n = 2f64.powi(k as i32);
        let h = (hi - lo) / n;
        // 区間の番号の範囲（端のちょうど触れるだけの所は数えない）
        let cells = |spans: &[Span], outside: bool| -> Vec<(f64, f64)> {
            let mut out: Vec<(f64, f64)> = Vec::new();
            for s in spans {
                let (a, b) = ((s.lo - lo) / h, (s.hi - lo) / h);
                let (first, last) = if s.is_point() {
                    let j = a.floor().min(n - 1.0);
                    (j, j)
                } else if outside {
                    ((a + 1e-9).floor(), (b - 1e-9).ceil() - 1.0)
                } else {
                    ((a - 1e-9).ceil(), (b + 1e-9).floor() - 1.0)
                };
                let first = out.last().map_or(first, |l| first.max(l.1 + 1.0));
                if first <= last {
                    out.push((first, last));
                }
            }
            out
        };
        let (covers, within) = (cells(&outer.spans, true), cells(&inner.spans, false));
        let count = |v: &[(f64, f64)]| v.iter().map(|(a, b)| b - a + 1.0).sum::<f64>();
        let mut lines = Vec::new();
        for (v, tall) in [(&covers, tall), (&within, 0.5 * tall)] {
            if count(v) > DRAWN {
                // 線が詰まるので、外枠だけ
                lines.extend(v.iter().flat_map(|(a, b)| block(row, lo + h * a, lo + h * (b + 1.0), tall)));
                continue;
            }
            for (a, b) in v {
                let mut j = *a;
                while j <= *b {
                    lines.extend(block(row, lo + h * j, lo + h * (j + 1.0), tall));
                    j += 1.0;
                }
            }
        }
        let (c, w) = (count(&covers), count(&within));
        let text = format!("幅 {} の区間で: 中に入るのは {} 個で合計 {}、触れるのは {} 個で合計 {}", short(h), short(w), short(h * w), short(c), short(h * c));
        steps.push(f64::from(k), lines, text);
    }
    steps.finish(&mut scene, "段", "有限個の区間");
    scene
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn heights_add_up() {
        let c = vec![vec![[0.0, 1.0], [2.0, 1.0]], vec![[1.0, 0.0], [3.0, 2.0]]];
        assert_eq!([height(&c, 0.5, 1.0), height(&c, 2.0, -1.0), height(&c, 2.0, 1.0), height(&c, 4.0, 1.0)], [1.0, 2.0, 1.0, 0.0]);
        assert_eq!(rationals(0.0, 1.0, 5), [0.0, 1.0, 0.5, 1.0 / 3.0, 2.0 / 3.0]);
    }
}
