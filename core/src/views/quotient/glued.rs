//! 同一視の商の絵（文書 27 の NQ3）: 貼った形（▶）・基本の領域（貼る辺の矢印）・元の点（同じ類どうしを結ぶ線）と、S^n・D^n の行

use std::f64::consts::{PI, TAU};

use fieldnum::lattice::V2;

use super::super::table::number_text;
use super::super::Row;
use super::identify::{self, interval_text, point_text, surface_text, Found, Glue, Kind, Sewn, Side};
use super::shapes::Shape;
use super::{decimal, fine, float, pretty, rough_note, term_text, Body, Drawing, Factor, Piece, View, Written};
use crate::exact::term::Term;
use crate::scene::{Arrow, Label, Layer, Palette, Role, Scene, P3};

/// 絵の座標: 1 次元は (値, 横へのずれ)、円周は (回転の数, 半径のずれ)、球面は (経度の回転の数, 北極からの角 / π)、
/// 長方形は辺の長さを 1 にした座標、円板は座標そのもの
struct Figure<'a> {
    glue: &'a Glue,
    /// 区間・長方形の端
    ends: Vec<V2>,
    /// 貼った形。式がまだ無ければ `None`
    shape: Option<Shape>,
}

impl Body for Figure<'_> {
    fn stage<'s>(&'s self, view: View, q: f64) -> Box<dyn Fn(V2) -> P3 + 's> {
        if let (View::Glued, Some(shape)) = (view, &self.shape) {
            let stage = shape.stage(q);
            return Box::new(move |p| stage.at(p));
        }
        let (a, l) = (|k: usize| self.ends[k][0], |k: usize| self.ends[k][1] - self.ends[k][0]);
        match self.glue.kind {
            Kind::Ring => Box::new(move |p| [a(0) + p[0] * l(0), p[1], 0.0]),
            Kind::Fold(..) | Kind::Collapse { disc: true } => Box::new(|p| [p[0], p[1], 0.0]),
            Kind::Opposite(1) => Box::new(|p| {
                let (s, c) = (TAU * p[0]).sin_cos();
                [c * (1.0 + p[1]), s * (1.0 + p[1]), 0.0]
            }),
            Kind::Opposite(_) => Box::new(|p| {
                let ((s, c), (sin, cos)) = ((TAU * p[0]).sin_cos(), (PI * p[1]).sin_cos());
                [c * sin, s * sin, cos]
            }),
            _ => Box::new(move |p| [a(0) + p[0] * l(0), a(1) + p[1] * l(1), 0.0]),
        }
    }
}

impl<'a> Figure<'a> {
    fn new(glue: &'a Glue) -> Self {
        let ends: Vec<V2> = glue.ends.iter().map(|e| [float(&e[0]), float(&e[1])]).collect();
        let size = || [ends[0][1] - ends[0][0], ends[1][1] - ends[1][0]];
        let shape = match &glue.kind {
            Kind::Ring => Some(Shape::Ring { from: ends[0][0], long: ends[0][1] - ends[0][0] }),
            Kind::Fold(m, _) => Some(Shape::Fold { m: float(m) }),
            Kind::Opposite(1) => Some(Shape::Double),
            Kind::Opposite(_) => Some(Shape::Opposite),
            Kind::Collapse { disc: true } => Some(Shape::Disc),
            Kind::Collapse { .. } => Some(Shape::Purse { size: size() }),
            Kind::Rect(seams) => {
                // 向かい合う辺の組なら、その向き（横 = 左右の辺）と逆向きか
                let facing: Vec<Option<(bool, bool)>> = seams.iter().map(|s| (s.from.axis == s.to.axis).then_some((s.from.axis == 1, s.flip))).collect();
                match facing.as_slice() {
                    [Some((turned, false))] => Some(Shape::Tube { turned: *turned, size: size() }),
                    [Some((turned, true))] => Some(Shape::Moebius { turned: *turned, size: size() }),
                    [Some((_, false)), Some((_, false))] => Some(Shape::Torus { size: size() }),
                    [Some((_, true)), Some((_, true))] => Some(Shape::Plane { size: size() }),
                    [Some((a, flip)), Some((b, _))] => Some(Shape::Bottle { turned: if *flip { *a } else { *b }, size: size() }),
                    [None, None] => pillow(seams.iter().map(|s| (s.from, s.to, s.flip)).collect::<Vec<_>>().as_slice()),
                    _ => None,
                }
            }
        };
        Figure { glue, ends, shape }
    }

    /// 面か（2D 表示では、貼った形を描けない）
    fn solid(&self) -> bool {
        !matches!(self.glue.kind, Kind::Ring | Kind::Fold(..) | Kind::Opposite(1))
    }

    /// 表示で使える見方と、代えた理由
    fn usable(&self, row: &Row, asked: View) -> (View, Option<String>) {
        if asked != View::Glued {
            return (asked, None);
        }
        if self.shape.is_none() {
            return (View::Domain, Some("この貼り方の貼った形は、まだ描けないので、基本の領域を出しています（名前と χ は、辺の貼り方から決めたもの）".into()));
        }
        if self.solid() && row.flat {
            let name = self.glue.surface().map_or(String::new(), |g| surface_text(&g).split('。').next().unwrap_or("").into());
            return (View::Domain, Some(format!("2D 表示なので、貼った形（{name}）の代わりに基本の領域を出しています。3D にすると、{name}が出ます")));
        }
        (View::Glued, None)
    }

    /// 辺の上の点（`u` は 0〜1。貼る 2 つの辺で、同じ u が同じ点になる）
    fn on(&self, side: Side, flip: bool, u: f64) -> V2 {
        let mut p = [0.0; 2];
        p[side.axis] = f64::from(u8::from(side.high));
        p[1 - side.axis] = if flip { 1.0 - u } else { u };
        p
    }

    /// 類の点の、絵の座標
    fn spots(&self, class: &identify::Class, view: View) -> Vec<V2> {
        let near = |p: &[Term]| p.iter().map(float).collect::<Vec<f64>>();
        let all = class.points.iter().map(|p| (near(p), p));
        match &self.glue.kind {
            Kind::Ring => all.map(|(p, _)| [(p[0] - self.ends[0][0]) / (self.ends[0][1] - self.ends[0][0]), 0.0]).collect(),
            Kind::Fold(m, _) => all.filter(|(p, _)| view != View::Domain || p[0] >= float(m)).map(|(p, _)| [p[0], 0.0]).collect(),
            Kind::Opposite(1) => {
                let turns = all.map(|(p, _)| (p[1].atan2(p[0]) / TAU).rem_euclid(1.0));
                // 基本の領域（上の半分）では、端の (1, 0) と (−1, 0) だけ 2 つとも
                turns.filter(|t| view != View::Domain || *t <= 0.5 + 1e-12).map(|t| [t, 0.0]).collect()
            }
            Kind::Opposite(_) => all
                .filter(|(p, _)| view == View::Cover || p[2] >= -1e-15)
                .map(|(p, _)| [(p[1].atan2(p[0]) / TAU).rem_euclid(1.0), p[2].clamp(-1.0, 1.0).acos() / PI])
                .collect(),
            Kind::Collapse { disc: true } => all.map(|(p, _)| [p[0], p[1]]).collect(),
            _ => all.map(|(p, _)| [0, 1].map(|k| (p[k] - self.ends[k][0]) / (self.ends[k][1] - self.ends[k][0]))).collect(),
        }
    }

    /// 縁を一回りする線
    fn rim(&self) -> Vec<Option<V2>> {
        if self.glue.kind == (Kind::Collapse { disc: true }) {
            return (0..=128).map(|k| (TAU * f64::from(k) / 128.0).sin_cos()).map(|(s, c)| Some([c, s])).collect();
        }
        let corners = [[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0], [0.0, 0.0]];
        (0..=128).map(|k| (k / 32, f64::from(k % 32) / 32.0)).map(|(j, u)| {
            let (a, b) = (corners[j as usize], corners[(j as usize + 1).min(4)]);
            Some([a[0] + (b[0] - a[0]) * u, a[1] + (b[1] - a[1]) * u])
        }).collect()
    }
}

/// 角を挟む辺の 2 組が、対角線の折り返しか
fn pillow(seams: &[(Side, Side, bool)]) -> Option<Shape> {
    let low = |s: &(Side, Side, bool)| s.0.high == s.1.high;
    match seams {
        // 左 ∼ 下・右 ∼ 上（(0, t) ∼ (t, 0)）か、左 ∼ 上・右 ∼ 下（(0, t) ∼ (1 − t, 1)）
        [a, b] if !a.2 && !b.2 && low(a) && low(b) => Some(Shape::Pillow { turned: false }),
        [a, b] if a.2 && b.2 && !low(a) && !low(b) => Some(Shape::Pillow { turned: true }),
        _ => None,
    }
}

// ---------------------------------------------------------------------------
// 商の行
// ---------------------------------------------------------------------------

/// 商の行の絵
pub(super) fn space_row(row: &Row, sewn: &Sewn) -> Result<Scene, String> {
    let mut glue = match Glue::new(row, sewn)? {
        Found::Group(w) => return super::space_row(row, &w),
        Found::Glue(g) => g,
    };
    let mut s = Scene::new(format!("{}（{}）", glue.label, describe(&glue)));
    if !row.draw {
        return Ok(s);
    }
    let point = row.settings.text("a").map(str::trim).filter(|t| !t.is_empty()).map(|t| (t, glue.point(row, t)));
    let figure = Figure::new(&glue);
    let (view, why) = figure.usable(row, View::read(row.settings.text("view")));
    s.notes.extend(why);
    let mut d = Drawing::new(row, &figure);
    draw(&mut d, &mut s, view);
    match point {
        Some((text, Ok(p))) => {
            let dec = decimal(row, text);
            let class = glue.class(&p);
            mark(&mut d, &[view], &class, &Layer { role: Role::Result, name: format!("[{}] の類", point_text(&p, dec)), ..Default::default() });
            s.note(format!("点 a = {}{}{}", point_text(&p, dec), others(&glue, &class, dec), rough_note(glue.rough)));
        }
        Some((_, Err(e))) => s.note(format!("点 a: {e}")),
        None => {}
    }
    explain(&figure, view, &mut s);
    let shape = figure.shape.clone();
    d.finish(&mut s, &|q| shape.as_ref().map_or("", |f| f.story(q)).into());
    super::offer_zoom(row, &mut s);
    Ok(s)
}

/// 名前・χ・縁・向き
fn describe(g: &Glue) -> String {
    if let Some(c) = g.surface() {
        return surface_text(&c);
    }
    match &g.kind {
        Kind::Ring => format!("周の長さ {} の円。χ = 0・端なし・向き付け可能", number_text(float(&g.ends[0][1]) - float(&g.ends[0][0]))),
        Kind::Fold(m, true) => format!("半直線 [{}, ∞)。χ = 1・端 1 つ・向き付け可能", term_text(m, false)),
        Kind::Fold(m, _) => format!("区間 {}。χ = 1・端 2 つ・向き付け可能", interval_text(&[m.clone(), g.ends[0][1].clone()])),
        _ => "周の長さ π の円。χ = 0・端なし・向き付け可能".into(),
    }
}

/// 「と同じ類の点: …」
fn others(g: &Glue, class: &identify::Class, decimal: bool) -> String {
    if class.ring {
        return " は境界の点なので、境界全体が同じ類".into();
    }
    match &class.points[1..] {
        [] if matches!(g.kind, Kind::Fold(..)) => " の類は、この 1 点だけ（折り目）".into(),
        [] => " の類は、この 1 点だけ".into(),
        list => format!(" と同じ類の点は {}", list.iter().map(|p| point_text(p, decimal)).collect::<Vec<_>>().join("・")),
    }
}

fn explain(f: &Figure, view: View, s: &mut Scene) {
    let g = f.glue;
    match (&g.kind, view) {
        (Kind::Rect(_), View::Domain) => s.note("同じ色の辺どうしが、矢印の向きに貼り合わさって 1 本になります"),
        (Kind::Rect(_), View::Cover) => s.note("線で結んだ 2 点が、同じ類。中の点は、1 点だけで 1 つの類です"),
        (Kind::Ring, View::Domain) => s.note(format!("右の端 {} は {} と同じ点", term_text(&g.ends[0][1], false), term_text(&g.ends[0][0], false))),
        (Kind::Fold(m, _), _) => s.note(format!("{} の類だけが 1 点で、ほかの類はどれも 2 点", term_text(m, false))),
        (Kind::Opposite(_), View::Domain) => s.note("どの類も、向かい合う 2 点。半分だけ取れば、どの類も 1 度ずつ出ます（端だけは 2 度）"),
        (Kind::Opposite(_), _) => s.note("どの類も、向かい合う 2 点 p と −p"),
        (Kind::Collapse { .. }, _) => s.note("境界の点は全体で 1 つの類。内部の点は、1 点だけで 1 つの類です"),
        _ => {}
    }
    if view == View::Glued && f.solid() {
        s.note("大きさは見やすく決めたもの。元の長さや角とは違います");
    }
    if view == View::Glued && f.shape.as_ref().is_some_and(Shape::crosses) {
        s.note("3D では自分と交わって見えるが、交わる所で重なる 2 点は、同じ点ではない（同じ点なのは、貼る辺の上で対応する点だけ）");
    }
}

/// 類 1 つを、見方の全部に描く
fn mark(d: &mut Drawing<Figure>, views: &[View], class: &identify::Class, look: &Layer) {
    let f = d.quot;
    for v in views {
        if class.ring {
            d.line(*v, look.clone(), f.rim());
            // 貼り終わると縁の線の長さが 0 になるので、集まった所に点も置く
            if *v == View::Glued {
                d.point(*v, Layer { name: String::new(), ..look.clone() }, f.rim().into_iter().flatten().take(1));
            }
        } else {
            d.point(*v, look.clone(), f.spots(class, *v));
        }
    }
}

fn main_line() -> Layer {
    Layer { role: Role::Main, ..Default::default() }
}

fn faint(name: &str) -> Layer {
    Layer { role: Role::Faint, name: name.into(), ..Default::default() }
}

/// 曲がった線（座標の線分を n 個に分ける）
fn path(p: V2, q: V2, n: usize) -> impl Iterator<Item = Option<V2>> {
    (0..=n).map(move |k| k as f64 / n as f64).map(move |u| Some([p[0] + (q[0] - p[0]) * u, p[1] + (q[1] - p[1]) * u]))
}

/// 数直線の上の 2 点を結ぶ、上へふくらんだ弧
fn arch(out: &mut Vec<Option<V2>>, a: f64, b: f64, height: f64) {
    out.extend((0..=24).map(|k| PI * f64::from(k) / 24.0).map(|t| Some([0.5 * (a + b) - 0.5 * (b - a) * t.cos(), height * t.sin()])));
    out.push(None);
}

/// 三角形の並び: nx × ny のマス
fn grid(nx: usize, ny: usize, at: impl Fn(f64, f64) -> V2) -> Vec<Option<V2>> {
    let corner = |i: usize, j: usize| Some(at(i as f64 / nx as f64, j as f64 / ny as f64));
    let cell = |(i, j): (usize, usize)| [corner(i, j), corner(i + 1, j), corner(i + 1, j + 1), corner(i, j), corner(i + 1, j + 1), corner(i, j + 1)];
    (0..nx).flat_map(|i| (0..ny).map(move |j| (i, j))).flat_map(cell).collect()
}

fn fill(d: &mut Drawing<Figure>, view: View, at: Vec<Option<V2>>) {
    let role = if view == View::Domain { Role::Main } else { Role::Aux };
    d.fills.push(Piece { view, layer: Layer { role, ..Default::default() }, at });
}

/// 見方 1 つの絵
fn draw(d: &mut Drawing<Figure>, s: &mut Scene, view: View) {
    let f = d.quot;
    // 細かさ（動かしている間は半分）
    let half = |n: usize| if d.row.coarse { n / 2 } else { n };
    let end = |role: Role| Layer { role, tone: 1, ..Default::default() };
    match &f.glue.kind {
        Kind::Ring => {
            let mut at = Vec::new();
            fine(&mut at, ([0.0, 0.0], [1.0, 0.0]), view, false);
            at.pop();
            d.line(view, main_line(), at);
            let [a, b] = [0, 1].map(|k| term_text(&f.glue.ends[0][k], false));
            match view {
                View::Glued => d.point(view, end(Role::Aux).named("貼る点"), [[0.0, 0.0], [1.0, 0.0]]),
                View::Domain => {
                    d.point(view, end(Role::Closed).named("同じ点"), [[0.0, 0.0]]);
                    d.point(view, end(Role::Open), [[1.0, 0.0]]);
                    s.labels.push(Label { at: d.place(view, [1.0, 0.0], 1.0), text: format!("{a} と同じ点"), role: Role::Aux });
                }
                View::Cover => {
                    let mut link = Vec::new();
                    arch(&mut link, 0.0, 1.0, 0.25 * (f.ends[0][1] - f.ends[0][0]));
                    d.line(view, faint("同じ類"), link);
                    d.point(view, end(Role::Closed).named(&format!("{a} と {b} の類")), [[0.0, 0.0], [1.0, 0.0]]);
                }
            }
        }
        Kind::Fold(m, line) => {
            let m = float(m);
            let v = d.row.view;
            let far = if *line { (v[1] - m).abs().max((v[0] - m).abs()) } else { f.ends[0][1] - m };
            let from = if view == View::Domain { m } else { m - far };
            d.line(view, main_line(), vec![Some([from, 0.0]), Some([m, 0.0]), Some([m + far, 0.0])]);
            if view == View::Cover {
                let mut links = Vec::new();
                (1..=4).map(|k| far * f64::from(k) / 5.0).for_each(|r| arch(&mut links, m - r, m + r, 0.6 * r));
                d.line(view, faint("同じ類"), links);
            }
            d.point(view, end(Role::Closed).named("折り目"), [[m, 0.0]]);
        }
        Kind::Opposite(1) => {
            let long = if view == View::Domain { 0.5 } else { 1.0 };
            d.line(view, main_line(), path([0.0, 0.0], [long, 0.0], 256).collect());
            match view {
                View::Glued => {}
                View::Domain => {
                    d.point(view, end(Role::Closed).named("同じ点"), [[0.0, 0.0]]);
                    d.point(view, end(Role::Open), [[0.5, 0.0]]);
                }
                View::Cover => {
                    let links = (0..6).map(|k| f64::from(k) / 12.0).flat_map(|t| [Some([t, 0.0]), Some([t, -2.0]), None]).collect();
                    d.line(view, faint("同じ類"), links);
                }
            }
        }
        Kind::Opposite(_) => {
            let deep = if view == View::Cover { 1.0 } else { 0.5 };
            fill(d, view, grid(half(64), half(if view == View::Cover { 32 } else { 24 }), |s, t| [s, t * deep]));
            let mut net = Vec::new();
            for k in 0..12 {
                let s = f64::from(k) / 12.0;
                net.extend(path([s, 0.0], [s, deep], 48).chain([None]));
            }
            for k in 1..6 {
                let t = f64::from(k) / 6.0 * deep;
                net.extend(path([0.0, t], [1.0, t], 96).chain([None]));
            }
            d.line(view, faint(""), net);
            if view == View::Cover {
                let spots = [[0.05, 0.3], [0.2, 0.42], [0.35, 0.2], [0.45, 0.55]];
                let at = spots.iter().flat_map(|p: &V2| [*p, [p[0] + 0.5, 1.0 - p[1]]]);
                let layer = main_line().named("同じ色の 2 点が同じ類").colored((0..8).map(|k| (k / 2) as f32).collect(), Palette::Class);
                d.point(view, layer, at);
                return;
            }
            // 縁は、向かい合う半周どうしを貼る
            let halves = [0.0, 0.5].map(|s| ([s, 0.5], [s + 0.5, 0.5]));
            seam(d, view, "a", 1, halves);
        }
        Kind::Collapse { disc } => {
            let mut net = Vec::new();
            if *disc {
                let polar = |r: f64, t: f64| [r * (TAU * t).cos(), r * (TAU * t).sin()];
                fill(d, view, grid(half(64), half(24), |t, r| polar(r, t)));
                for k in 0..12 {
                    let [x, y] = polar(1.0, f64::from(k) / 12.0);
                    net.extend(path([0.0, 0.0], [x, y], 48).chain([None]));
                }
                for k in 1..5 {
                    net.extend((0..=96).map(|j| Some(polar(f64::from(k) / 5.0, f64::from(j) / 96.0))).chain([None]));
                }
            } else {
                fill(d, view, grid(half(48), half(48), |s, t| [s, t]));
                squares(&mut net, view);
            }
            d.line(view, faint(""), net);
            d.line(view, Layer { tone: 1, name: "1 点にする縁".into(), ..main_line() }, f.rim());
            if view == View::Glued {
                d.point(view, end(Role::Aux), f.rim().into_iter().flatten().take(1));
            }
            if view == View::Cover {
                let rim = f.rim();
                let at: Vec<V2> = (0..7).filter_map(|k| rim[(k * 128 + 9) / 7]).collect();
                let links = at.iter().skip(1).flat_map(|p| [Some(at[0]), Some(*p), None]).collect();
                d.line(view, faint("同じ類"), links);
                d.point(view, end(Role::Closed), at);
            }
        }
        Kind::Rect(seams) => {
            let (nx, ny) = match (view, &f.shape) {
                (View::Glued, Some(Shape::Bottle { .. })) => (half(72), half(72)),
                (View::Glued, _) => (half(64), half(48)),
                _ => (1, 1),
            };
            fill(d, view, grid(nx, ny, |s, t| [s, t]));
            if view == View::Glued {
                let mut net = Vec::new();
                squares(&mut net, view);
                d.line(view, faint(""), net);
            }
            // 縁（貼らない辺）
            let sides = [(1, false), (0, true), (1, true), (0, false)].map(|(axis, high)| Side { axis, high });
            let free = sides.iter().filter(|e| !seams.iter().any(|s| s.from == **e || s.to == **e));
            let edge: Vec<Option<V2>> = free.flat_map(|e| path(f.on(*e, false, 0.0), f.on(*e, false, 1.0), 96).chain([None])).collect();
            if !edge.is_empty() {
                d.line(view, Layer { tone: 3, name: "縁".into(), ..main_line() }, edge);
            }
            for (k, s) in seams.iter().enumerate() {
                let pair = [(s.from, false), (s.to, s.flip)].map(|(e, flip)| (f.on(e, flip, 0.0), f.on(e, flip, 1.0)));
                let (tag, tone) = [("a", 1), ("b", 2)][k.min(1)];
                if view == View::Cover {
                    let at: Vec<V2> = (0..5).map(|j| (f64::from(j) + 0.5) / 5.0).flat_map(|u| [f.on(s.from, false, u), f.on(s.to, s.flip, u)]).collect();
                    let links = at.chunks_exact(2).flat_map(|c| [Some(c[0]), Some(c[1]), None]).collect();
                    d.line(view, Layer { role: Role::Aux, tone, name: format!("同じ類（{tag}）"), ..Default::default() }, links);
                    d.point(view, Layer { role: Role::Aux, tone, ..Default::default() }, at);
                } else {
                    seam(d, view, tag, tone, pair);
                }
            }
        }
    }
}

/// 平らなときの升目
fn squares(net: &mut Vec<Option<V2>>, view: View) {
    for k in 1..8 {
        let u = f64::from(k) / 8.0;
        fine(net, ([u, 0.0], [u, 1.0]), view, false);
        fine(net, ([0.0, u], [1.0, u]), view, false);
    }
}

/// 貼る 2 つの辺（同じ色）と、向きの矢印。同じ割合の所どうしが、同じ点になる
fn seam(d: &mut Drawing<Figure>, view: View, tag: &str, tone: u8, pair: [(V2, V2); 2]) {
    let mut at = Vec::new();
    for (p, q) in pair {
        at.extend(path(p, q, 96).chain([None]));
        let on = |u: f64| [p[0] + (q[0] - p[0]) * u, p[1] + (q[1] - p[1]) * u];
        let (from, to) = if view == View::Glued { (0.47, 0.55) } else { (0.35, 0.58) };
        d.arrows.push((view, Arrow { tone, tag: tag.into(), ..Default::default() }, on(from), on(to)));
    }
    d.line(view, Layer { tone, name: format!("貼る辺 {tag}"), ..main_line() }, at);
}

// ---------------------------------------------------------------------------
// 類の行
// ---------------------------------------------------------------------------

/// 類 `[a]_X` と、比べ `[a]_X = [b]_X`
pub(super) fn class_row(row: &Row, list: &[(&str, &Sewn)]) -> Result<Scene, String> {
    if list.iter().any(|c| (&c.1.left, &c.1.right) != (&list[0].1.left, &list[0].1.right)) {
        return Err("違う商の類どうしは比べられません。下付きを同じ商にしてください".into());
    }
    let mut glue = match Glue::new(row, list[0].1)? {
        Found::Group(w) => return super::class_row(row, &list.iter().map(|c| (c.0.to_string(), w.clone())).collect::<Vec<_>>()),
        Found::Glue(g) => g,
    };
    let points = list.iter().map(|c| glue.point(row, c.0)).collect::<Result<Vec<_>, _>>()?;
    let dec = list.iter().any(|c| decimal(row, c.0));
    let name = |p: &[Term]| format!("[{}]", point_text(p, dec));
    let class = glue.class(&points[0]);
    let mut s = match points.as_slice() {
        [p, q] => {
            let same = glue.same(p, q);
            let (word, sign) = if same { ("同じ類", "=") } else { ("違う類", "≠") };
            Scene::new(format!("{word}（{} {sign} {}）{}", name(p), name(q), rough_note(glue.rough)))
        }
        _ => {
            let rest = others(&glue, &class, dec);
            Scene::new(format!("{} の類（{} の点。{}{rest}）{}", name(&points[0]), glue.label, point_text(&points[0], dec), rough_note(glue.rough)))
        }
    };
    if !row.draw {
        return Ok(s);
    }
    let figure = Figure::new(&glue);
    let mut views: Vec<View> = Vec::new();
    for v in row.settings.text("follow").unwrap_or(row.settings.text("view").unwrap_or("")).split(',') {
        let v = figure.usable(row, View::read(Some(v))).0;
        if !views.contains(&v) {
            views.push(v);
        }
    }
    let mut d = Drawing::new(row, &figure);
    for (k, p) in points.iter().enumerate() {
        if k > 0 && glue.same(&points[0], p) {
            break;
        }
        let look = Layer { role: if k == 0 { Role::Closed } else { Role::Aux }, tone: k as u8, name: if points.len() > 1 { name(p) } else { String::new() }, ..Default::default() };
        mark(&mut d, &views, &glue.class(p), &look);
    }
    d.finish(&mut s, &|_| String::new());
    if let Some(f) = &mut s.frames {
        f.texts.clear();
    }
    Ok(s)
}

// ---------------------------------------------------------------------------
// S^n・D^n・S¹×S¹ の行
// ---------------------------------------------------------------------------

/// 元の座標のまま描く絵
struct Plain;

impl Body for Plain {
    /// 点は (経度の回転の数, 北極からの角 / π) か、(回転の数, 1 + 中心からの長さ)
    fn stage<'s>(&'s self, _: View, _: f64) -> Box<dyn Fn(V2) -> P3 + 's> {
        Box::new(|p| {
            let (s, c) = (TAU * p[0]).sin_cos();
            if p[1] >= 1.0 {
                return [c * (p[1] - 1.0), s * (p[1] - 1.0), 0.0];
            }
            let (sin, cos) = (PI * p[1]).sin_cos();
            [c * sin, s * sin, cos]
        })
    }
}

/// S^n・D^n（単位の球面・閉じた単位球）と S¹×S¹。S・D をこの図で定義してあれば `None`（今までの読み方）
pub(super) fn ball_row(row: &Row) -> Option<Result<Scene, String>> {
    let text = row.source;
    if !text.starts_with(['S', 'D', '(']) || !text.contains('^') || text.contains(['/', '=']) {
        return None;
    }
    let torus = matches!(text, "S^(1)×S^(1)" | "(S^(1))^(2)" | "(S^(1))×(S^(1))");
    let (letter, n) = if torus { ('S', "1") } else { identify::ball_name(text)? };
    let name = letter.to_string();
    let defs = crate::expand::current_defs();
    if row.params.contains_key(&name) || defs.get(&name).is_some() || defs.views.get(&name).is_some() || crate::expand::is_set_name(&name) {
        return None;
    }
    if torus {
        // S¹ = ℝ/2πℤ なので、S¹×S¹ = ℝ²/(2πℤ)²
        let one = || Factor { left: vec!['ℝ'], right: Some("2 pi ℤ".into()) };
        let w = Written { text: pretty(text), factors: vec![one(), one()] };
        return Some(super::space_row(row, &w).map(|mut s| {
            s.note("S¹×S¹ は、2 つの角の組。4 次元の中の面なので、同じ形のトーラスで描いています");
            s
        }));
    }
    Some(identify::size(row, n, letter).map(|n| ball(row, letter, n)))
}

fn ball(row: &Row, letter: char, n: usize) -> Scene {
    let (name, about) = match (letter, n) {
        ('S', 1) => ("S¹", "単位円周 x² + y² = 1。χ = 0・端なし・向き付け可能"),
        ('S', _) => ("S²", "単位球面 x² + y² + z² = 1。χ = 2・縁なし・向き付け可能"),
        (_, 1) => ("D¹", "区間 [−1, 1]。χ = 1・端 2 つ・向き付け可能"),
        _ => ("D²", "単位円板 x² + y² ≤ 1。χ = 1・縁 1 本・向き付け可能"),
    };
    let mut s = Scene::new(format!("{name}（{about}）"));
    if !row.draw {
        return s;
    }
    let mut d = Drawing::new(row, &Plain);
    let view = View::Cover;
    let ring = |r: f64| path([0.0, 1.0 + r], [1.0, 1.0 + r], 256).collect::<Vec<_>>();
    let disc = |r: usize| grid(96, r, |t, r| [t, 1.0 + r]);
    match (letter, n) {
        ('S', 1) => d.line(view, main_line(), ring(1.0)),
        ('S', _) if row.flat => {
            d.fills.push(Piece { view, layer: Layer { role: Role::Aux, ..Default::default() }, at: disc(1) });
            d.line(view, main_line(), ring(1.0));
            s.note("2D 表示なので、球面を真上から見ています。3D にすると、球面が出ます");
        }
        ('S', _) => {
            d.fills.push(Piece { view, layer: main_line(), at: grid(96, 48, |s, t| [s, t.min(1.0 - 1e-12)]) });
        }
        (_, 1) => {
            let ends = [[0.5, 2.0], [0.0, 2.0]];
            d.line(view, main_line(), vec![Some(ends[0]), Some(ends[1])]);
            d.point(view, Layer { role: Role::Closed, ..Default::default() }, ends);
        }
        _ => {
            d.fills.push(Piece { view, layer: main_line(), at: disc(1) });
            d.line(view, Layer { name: "縁 S¹".into(), ..main_line() }, ring(1.0));
        }
    }
    d.finish(&mut s, &|_| String::new());
    super::offer_zoom(row, &mut s);
    s
}
