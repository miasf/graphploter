//! 写した先とゆがみ（文書 25 の FV14b）: 平面から平面への写像の行（`F(x,y)=(…)`・`f(z)=…`・`(x,y)↦(…)`・`z↦f(z)`・`x↦Ax`）で、
//! 本体の格子・図形・点を写した先を、小窓の絵（[`Scene`]）にする。
//!
//! 行の絵（本体）は変えない。画面が `askView('imagepane', …)` で頼む口（[`answer`]）だけがある。頼む行は写像の行、引数の文は、
//! 1 行目が「仕事;数,…」、図形を使う仕事では 2 行目が図形の行の媒介変数の範囲（`t=0,2π;u=…`）、3 行目からが図形の行の文。
//!
//! | 仕事 | 1 行目 | 答え |
//! |---|---|---|
//! | `points` | `points;x,y,x,y,…`（`;1` を付けると、等角の破れの文も） | 見出し `{"ok":[[u, v, det, 長い軸, 短い軸], …]}`（値が無ければ `null`。`;1` なら `"bends":[文, …]` も） |
//! | `grid` | `grid;本体の x0,x1,y0,y1;小窓の x0,x1,y0,y1;間隔;倍率の色 0/1;円 0/1` | 格子の写した先の [`Scene`] |
//! | `circles` | `grid` と同じ | 本体に重ねる、写す前の小さな円 |
//! | `figure` | `figure;本体の範囲;小窓の範囲` | 図形の写した先 |
//! | `checks`・`checksfrom` | [`super::map_checks`] | 重なりの枚数・像の縁・面積・等角の破れ（小窓の絵と、本体の絵） |
//! | `turns` | `turns;本体の範囲;小窓の範囲;中心の点 u,v` | 偏角の移り変わりのグラフと回った回数（文は `notes`） |
//!
//! 写像の計算は [`map`]、曲線・三角形を細かくして写すのは [`trace`]、回った回数は [`turns`]。

mod map;
mod trace;
mod turns;

pub use map::{Bend, PlaneMap};
pub(super) use trace::{curve, join, to_segment, Path, Window};

use super::{Answer, Figure, Row, Shaped};
use crate::equation::Plot;
use crate::scene::{Act, Action, Layer, Palette, Role, Scene, P3};

/// 小さな円の半径（格子の間隔の何倍か）
const CIRCLE: f64 = 0.25;
/// 倍率の色を塗る格子の、間隔 1 つあたりの分け方
const SHADES: usize = 4;
/// 画面が小窓を出すかを覚える鍵（`web/src/lib/imagePane.ts` の `IMAGE_ON`）
const SHOWN: &str = "panel.image";

/// 名前の無い写像の行 `{mapping}((x,y),(…))`（`(x,y)↦(…)`）。本体には何も描かず、小窓を出すボタンを付ける
pub fn row(row: &Row) -> Result<Shaped, String> {
    // 値が 0・1 の論理の演算だけの写像 (x,y)↦(x⊕y,x) は、状態の動きの図（文書 32 の BA8。`SHAPES` の transitions が描く）
    if super::transitions::unnamed(row).is_some() {
        return Ok(Shaped::No);
    }
    if let Some(text) = space_map(row) {
        return Ok(Shaped::Rewrite(text));
    }
    let map = PlaneMap::read(row)?;
    let mut out = Scene::new(format!("写像 {}", map.label));
    out.actions.push(Action { label: "写した先を小窓に出す".into(), what: Act::Set(SHOWN.into(), "true".into()) });
    Ok(Shaped::Scene(out))
}

/// 3 成分の写像 `(a,b,c)↦(b,c,a)`（文書 32 の BA1。前は読めなかった）は、点 (x, y, z) から出る値の矢印（ベクトル場）として描く:
/// 引数の文字を x, y, z に替えた組。値が組でなければ、3 変数の関数の式
fn space_map(row: &Row) -> Option<String> {
    let args = row.args();
    let [vars, value] = args.as_slice() else { return None };
    let names = super::split_args(vars.text.strip_prefix('(')?.strip_suffix(')')?)?;
    if names.len() != 3 {
        return None;
    }
    let toks = crate::parser::tokenize(&value.text).ok()?;
    let chars: Vec<char> = value.text.chars().collect();
    let mut out = String::new();
    for w in toks.windows(2) {
        let text: String = chars[w[0].pos..w[1].pos].iter().collect();
        let at = if let crate::parser::Tok::Var(v) = &w[0].tok { names.iter().position(|n| super::unwritten(&n.text) == *v) } else { None };
        out += &match at {
            Some(k) => format!("{}{}", ["x", "y", "z"][k], &text[text.trim_end().len()..]),
            None => text,
        };
    }
    Some(out)
}

/// 頼みに答える
pub fn answer(row: &Row, args: &str) -> Result<Answer, String> {
    // 前の図の基準点（文書 3 の K0）を使わない: 小窓の絵は元の座標のまま渡す
    let _origin = crate::origin::Scope::enter([0.0; 3]);
    let (first, rest) = args.split_once('\n').unwrap_or((args, ""));
    let parts: Vec<&str> = first.split(';').collect();
    let nums = |k: usize| -> Vec<f64> { parts.get(k).map_or(Vec::new(), |s| s.split(',').filter_map(|v| v.trim().parse().ok()).collect()) };
    let bad = || "内部エラー: 写した先の頼みの形が合っていません".to_string();
    let rect = |k: usize| <[f64; 4]>::try_from(nums(k)).ok().filter(|r| r.iter().all(|v| v.is_finite()) && r[0] < r[1] && r[2] < r[3]).ok_or_else(bad);
    let map = PlaneMap::read(row)?;
    if parts[0] == "points" {
        let at: Vec<[f64; 2]> = nums(1).chunks_exact(2).map(|p| [p[0], p[1]]).collect();
        return Ok(Answer { head: points(&map, &at, parts.get(2).is_some_and(|v| *v == "1")), data: Vec::new() });
    }
    let (area, pane) = (rect(1)?, Window::new(rect(2)?));
    let on = |k: usize| parts.get(k).is_some_and(|v| *v == "1");
    let scene = match parts[0] {
        "grid" | "circles" => {
            let step = *nums(3).first().filter(|s| **s > 0.0).ok_or_else(bad)?;
            if parts[0] == "grid" {
                grid(&map, &area, &pane, step, on(4), on(5))
            } else {
                circles(&area, step)
            }
        }
        "checks" | "checksfrom" => {
            let about = <[f64; 2]>::try_from(nums(3)).map_err(|_| bad())?;
            super::map_checks::scene(row, &map, &area, about, rest, parts[0] == "checksfrom", on(4))?
        }
        "figure" | "turns" => {
            let (ranges, source) = rest.split_once('\n').ok_or_else(bad)?;
            let shape = Shape::read(row, source.trim(), ranges, &area)?;
            if parts[0] == "figure" {
                figure(&map, &shape, &pane)
            } else {
                let [u, v] = <[f64; 2]>::try_from(nums(3)).map_err(|_| bad())?;
                turns::scene(&map, &shape, [u, v])?
            }
        }
        _ => return Err(bad()),
    };
    scene.check()?;
    let p = scene.pack(false);
    Ok(Answer { head: p.head, data: p.data })
}

fn finite(p: &[f64; 2]) -> bool {
    p[0].is_finite() && p[1].is_finite()
}

/// 点ごとの写した先・面積の倍率・小さな円の写した先（楕円）の長い軸と短い軸
fn points(map: &PlaneMap, at: &[[f64; 2]], bends: bool) -> String {
    let (to, bend) = (map.at(at), map.bend(at));
    let items: Vec<String> = to
        .iter()
        .zip(&bend)
        .map(|(p, j)| {
            if !finite(p) {
                return "null".into();
            }
            let [long, short] = j.axes();
            let num = |v: f64| if v.is_finite() { format!("{v}") } else { "null".into() };
            format!("[{}]", [p[0], p[1], j.det(), long, short].map(num).join(","))
        })
        .collect();
    let more = if bends { format!(",\"bends\":[{}]", bend.iter().map(|b| format!("\"{}\"", super::map_checks::point_text(b))).collect::<Vec<_>>().join(",")) } else { String::new() };
    format!("{{\"ok\":[{}]{more}}}", items.join(","))
}

/// 範囲 `lo`〜`hi` の、間隔の倍数の並び
fn ticks(lo: f64, hi: f64, step: f64) -> Vec<f64> {
    let (a, b) = ((lo / step - 1e-9).ceil(), (hi / step + 1e-9).floor());
    if !(a.is_finite() && b.is_finite()) || b < a {
        return Vec::new();
    }
    (0..=(b - a) as usize).map(|k| (a + k as f64) * step).collect()
}

/// 平面の点の列を、絵の点（切れ目は NaN のまま）に
fn lift(list: &[[f64; 2]]) -> Vec<P3> {
    list.iter().map(|p| if finite(p) { [p[0], p[1], 0.0] } else { crate::scene::BREAK }).collect()
}

/// 格子の写した先。横の線と縦の線は色を分け、座標軸は太くする。線は本体の細い線と同じく間隔の半分ごと、円は間隔ごと
fn grid(map: &PlaneMap, area: &[f64; 4], pane: &Window, step: f64, shade: bool, round: bool) -> Scene {
    let mut out = Scene::new("写した先");
    let (xs, ys) = (ticks(area[0], area[1], step / 2.0), ticks(area[2], area[3], step / 2.0));
    if shade {
        shades(&mut out, map, area, pane, step);
    }
    for (tone, across) in [(1u8, true), (2u8, false)] {
        let (fixed, ends) = if across { (&ys, (area[0], area[1])) } else { (&xs, (area[2], area[3])) };
        for (role, axis) in [(Role::Aux, false), (Role::Main, true)] {
            let mut line: Vec<[f64; 2]> = Vec::new();
            for &c in fixed.iter().filter(|c| (c.abs() < 1e-9 * step) == axis) {
                let source = |s: &[f64]| s.iter().map(|&s| if across { [s, c] } else { [c, s] }).collect();
                trace::append(&mut line, trace::curve(map, &source, trace::even(ends, 64), pane));
            }
            if !line.is_empty() {
                out.line(Layer::new(role, &lift(&line)).tone(tone));
            }
        }
    }
    if round {
        ellipses(&mut out, map, &ticks(area[0], area[1], step), &ticks(area[2], area[3], step), step);
    }
    out
}

/// 面積の倍率の色: 表の向き（正）と裏返る所（負）を違う色にする。0 を真ん中にそろえるので、色だけで向きが分かる
fn shades(out: &mut Scene, map: &PlaneMap, area: &[f64; 4], pane: &Window, step: f64) {
    let n = |lo: f64, hi: f64| (((hi - lo) / step * SHADES as f64).ceil() as usize).max(8);
    let (w, h) = (n(area[0], area[1]), n(area[2], area[3]));
    let at = |i: usize, j: usize| [area[0] + (area[1] - area[0]) * i as f64 / w as f64, area[2] + (area[3] - area[2]) * j as f64 / h as f64];
    let mut cells = Vec::with_capacity(2 * w * h);
    for j in 0..h {
        for i in 0..w {
            let (a, b, c, d) = (at(i, j), at(i + 1, j), at(i + 1, j + 1), at(i, j + 1));
            cells.push([a, b, c]);
            cells.push([a, c, d]);
        }
    }
    let cells = trace::triangles(map, cells, pane);
    let source: Vec<[f64; 2]> = cells.iter().flat_map(|c| c.from).collect();
    let values: Vec<f64> = map.bend(&source).iter().map(|j| j.det()).collect();
    let mut sizes: Vec<f64> = values.iter().map(|v| v.abs()).filter(|v| v.is_finite()).collect();
    if sizes.is_empty() {
        out.note("面積の倍率を計算できる所がありません");
        return;
    }
    let ends = values.iter().filter(|v| v.is_finite()).fold((f64::INFINITY, f64::NEG_INFINITY), |(a, b), v| (a.min(*v), b.max(*v)));
    // 1 点だけ大きい倍率（極のそば）で全体が薄くならないよう、色の端は大きさの順で 95% の所
    let k = (sizes.len() - 1) * 95 / 100;
    let top = *sizes.select_nth_unstable_by(k, f64::total_cmp).1;
    let top = if top > 0.0 { top } else { 1.0 };
    // 折り重なった所では、裏返った面を上に描く（下に隠れると、裏返ったことが見えない）
    for flipped in [false, true] {
        let (mut points, mut colors) = (Vec::new(), Vec::new());
        for (c, v) in cells.iter().zip(values.chunks_exact(3)).filter(|(_, v)| (v.iter().sum::<f64>() < 0.0) == flipped) {
            points.extend(c.to.map(|p| [p[0], p[1], 0.0]));
            colors.extend(v.iter().map(|v| *v as f32));
        }
        if !points.is_empty() {
            let mut layer = Layer::new(Role::Main, &points).colored(colors, Palette::Diverging);
            layer.range = Some((-top, top));
            out.fill(layer);
        }
    }
    // 丸めの誤差を「裏返る」と言わない
    let (lo, hi) = ends;
    let tiny = 1e-9 * lo.abs().max(hi.abs());
    let side = match (lo < -tiny, hi > tiny) {
        (true, true) => "向きを保つ所と、裏返る所があります",
        (true, false) => "調べた所では、裏返します",
        (false, true) => "調べた所では、向きを保ちます",
        (false, false) => "調べた所では、面積が 0 につぶれます",
    };
    out.note(format!("面積の倍率は {}〜{}（小窓に写る所。負は裏返り）。{side}", short(lo, tiny), short(hi, tiny)));
}

/// 数を短く（`tiny` 以下は 0）
pub(super) fn short(v: f64, tiny: f64) -> String {
    if v.abs() <= tiny {
        return "0".into();
    }
    if v.abs() >= 1e5 || v.abs() < 1e-3 {
        return format!("{v:.2e}").replace('-', "−");
    }
    let digits = if v.abs() >= 100.0 { 0 } else if v.abs() >= 10.0 { 1 } else { 2 };
    let s = format!("{v:.digits$}");
    let s = if s.contains('.') { s.trim_end_matches('0').trim_end_matches('.') } else { &s };
    s.replace('-', "−")
}

/// 1 周の向きの並び
fn directions(n: usize) -> impl Iterator<Item = [f64; 2]> {
    (0..=n).map(move |k| {
        let (s, c) = (std::f64::consts::TAU * k as f64 / n as f64).sin_cos();
        [c, s]
    })
}

/// 本体に重ねる、写す前の小さな円
fn circles(area: &[f64; 4], step: f64) -> Scene {
    let mut out = Scene::new("小さな円");
    let mut line = Vec::new();
    for y in ticks(area[2], area[3], step) {
        for x in ticks(area[0], area[1], step) {
            trace::append(&mut line, directions(32).map(|[c, s]| [x + CIRCLE * step * c, y + CIRCLE * step * s]).collect());
        }
    }
    out.line(Layer::new(Role::Main, &lift(&line)));
    out
}

/// 小さな円の写した先: 格子の点 p ごとに、1 次の近似 $F(p) + DF(p)\,\rho$ の楕円。裏返る所は注意の色。たたくと軸の比と倍率
fn ellipses(out: &mut Scene, map: &PlaneMap, xs: &[f64], ys: &[f64], step: f64) {
    let at: Vec<[f64; 2]> = ys.iter().flat_map(|y| xs.iter().map(|x| [*x, *y])).collect();
    let (to, bend) = (map.at(&at), map.bend(&at));
    for (role, flipped) in [(Role::Main, false), (Role::Warn, true)] {
        let mut layer = Layer::new(role, &[]);
        for (p, j) in to.iter().zip(&bend) {
            if !(finite(p) && j.finite()) || (j.det() < 0.0) != flipped {
                continue;
            }
            if !layer.points.is_empty() {
                layer.points.extend(crate::scene::BREAK);
            }
            layer.pieces.push(layer.len() as u32);
            let [long, thin] = j.axes();
            let ratio = if thin > 1e-9 * long { format!("長い軸 : 短い軸 = {} : 1", short(long / thin, 0.0)) } else { "線につぶれる".into() };
            layer.tags.push(format!("{ratio}・面積の倍率 {}", short(j.det(), 1e-12)));
            for d in directions(32) {
                let e = j.apply([d[0] * CIRCLE * step, d[1] * CIRCLE * step]);
                layer.points.extend([p[0] + e[0], p[1] + e[1], 0.0]);
            }
        }
        if !layer.points.is_empty() {
            out.line(layer);
        }
    }
}

/// 図形の写した先
fn figure(map: &PlaneMap, shape: &Shape, pane: &Window) -> Scene {
    let mut out = Scene::new("写した先");
    if !shape.fills.is_empty() {
        let cells = trace::triangles(map, shape.fills.clone(), pane);
        out.fill(Layer::new(Role::Main, &cells.iter().flat_map(|c| c.to).map(|p| [p[0], p[1], 0.0]).collect::<Vec<_>>()));
    }
    let mut line = Vec::new();
    for path in &shape.paths {
        trace::append(&mut line, path.image(map, pane));
    }
    if !line.is_empty() {
        out.line(Layer::new(Role::Main, &lift(&line)));
    }
    let dots: Vec<[f64; 2]> = map.at(&shape.points).into_iter().filter(finite).collect();
    if !dots.is_empty() {
        out.point(Layer::new(Role::Main, &lift(&dots)));
    }
    out
}

/// 平面の図形として写せる行か。場・値の塗り・数だけの行は、平面の全体を覆うか形が無いので写さない
fn drawable(plot: &Plot) -> bool {
    match plot {
        Plot::Explicit { axis, .. } => *axis < 2,
        Plot::Multi(list) => !list.is_empty() && list.iter().all(drawable),
        Plot::ComplexPlane { inner, .. } | Plot::Envelope { inner, .. } => drawable(inner),
        Plot::Implicit { .. } | Plot::System { .. } | Plot::Solid { .. } | Plot::SetImage(_) => true,
        Plot::Curve { .. } | Plot::Surface { .. } | Plot::Points { .. } | Plot::Locus(_) | Plot::Scene(_) => true,
        _ => false,
    }
}

/// 写す前の図形
pub(super) struct Shape {
    pub(super) paths: Vec<trace::Path>,
    pub(super) fills: Vec<[[f64; 2]; 3]>,
    points: Vec<[f64; 2]>,
}

impl Shape {
    /// 図形の行の文から。`ranges` は媒介変数の範囲（`t=0,2π;u=…`）
    pub(super) fn read(row: &Row, source: &str, ranges: &str, area: &[f64; 4]) -> Result<Shape, String> {
        let written = |name: &str| {
            let ends = ranges.split(';').filter_map(|r| r.split_once('=')).find(|(n, _)| *n == name).and_then(|(_, r)| super::split_args(r))?;
            match ends.as_slice() {
                [a, b] => Some((row.number(&a.text, "範囲").ok()?, row.number(&b.text, "範囲").ok()?)),
                _ => None,
            }
        };
        let of = ["t", "u", "v"].map(|n| written(n).filter(|(a, b)| a < b).unwrap_or((0.0, std::f64::consts::TAU)));
        let view = [area[0], area[1], area[2], area[3], row.view[4], row.view[5]];
        // 式の分かる曲線は、点の列でなく式のまま写す（折れ線の弦のずれが無く、回った回数も確かに数えられる）
        crate::with_plot(source, row, |plot, space| {
            if !drawable(plot) {
                return Err(format!("写せる図形ではありません（{}）", plot.kind_label()));
            }
            if let Some(paths) = trace::exact_curves(plot, of[0]) {
                return Ok(Shape { paths, fills: Vec::new(), points: Vec::new() });
            }
            crate::figure_built(plot, row, space, &view, &of).map(|f| Shape::flat(&f))
        })
    }

    fn flat(f: &Figure) -> Shape {
        let xy = |p: &[f64]| [p[0], p[1]];
        let points: Vec<&[f64]> = f.lines.chunks_exact(3).collect();
        let runs = points.split(|p| p[0].is_nan()).filter(|r| r.len() > 1).map(|r| r.iter().map(|p| xy(p)).collect()).collect();
        Shape {
            paths: trace::join(runs).into_iter().map(trace::Path::Line).collect(),
            fills: f.fills.chunks_exact(9).map(|t| [xy(t), xy(&t[3..]), xy(&t[6..])]).collect(),
            points: f.points.iter().map(|p| [p[0], p[1]]).collect(),
        }
    }
}

/// 図形の縁の線（無ければ、三角形の並びから作る）
pub(super) fn outline_of(shape: Shape) -> Vec<Path> {
    if shape.paths.is_empty() { outline(&shape.fills) } else { shape.paths }
}

/// 三角形の並びの、1 枚だけが使う辺
fn outline(cells: &[[[f64; 2]; 3]]) -> Vec<Path> {
    let mut seen = std::collections::BTreeMap::new();
    let bits = |p: [f64; 2]| p.map(|v| (v + 0.0).to_bits());
    for t in cells {
        for k in 0..3 {
            let (a, b) = (t[k], t[(k + 1) % 3]);
            let key = if bits(a) < bits(b) { (bits(a), bits(b)) } else { (bits(b), bits(a)) };
            seen.entry(key).or_insert((0, a, b)).0 += 1;
        }
    }
    join(seen.into_values().filter(|e| e.0 == 1).map(|e| vec![e.1, e.2]).collect()).into_iter().map(Path::Line).collect()
}
