//! 2 つの量の点の図の見方（文書 30 の DF2）: 周りに 1 つずつの分布・マス目の数・範囲を選んだ点だけの分布。
//!
//! # 相手は 1 つの口 [`read`] にまとめる（点の横の値と縦の値の列を返す）
//!
//! 乱数の組 `(X,Y)`・組で作った量 `Z=(X,Y)`・点の有限集合からの乱数、点の並び `P=[(0,1),(1,2)]`・点の有限集合、
//! 個数の同じデータの組 `(L,M)`（同じ番号どうしを点にする。⚙ を入れるまでは、今までどおり全部の組み合わせの点）
//!
//! # 絵
//!
//! 行の絵（点と ▶）はそのままで、[`decorate`] が ⚙ を入れた行だけに重ねる。
//! - 周りの分布 [`sides`]: 棒と滑らかな密度は DF1 の部品（[`super::random::bars`]・[`super::spread::smooth`]）が横軸の上に描いた絵を、
//!   点の図の上と右に写す（[`Side::put`]）。高さは、いちばん高い所をそろえて縮める。乱数の行の下と左の縁の棒は、重なるので消す
//! - マス目 [`tiles`]: 点のあるマスだけを三角形で塗る（計算の芯は `core/fieldnum/src/bins.rs`）
//! - 範囲 [`choose`]: 端を含む範囲。もう片方の量の、選んだ点だけの分布を、すべての点の分布に重ねる
//! - ▶ で標本が増えるときは、どれも初めの N 個だけの絵になる
//!
//! ⚙ の鍵: `jointSides`（`bars`・`smooth`）・`jointTiles`（`square`・`hex`）・`jointTile`・`jointTileTall`（マスの横・縦の幅。0 は自動）・
//! `jointTop`（色の目盛りの上の端の個数。0 は自動）・`jointDots`（マス目に点も描く）・`jointPick`（`x`・`y`）・`jointFrom`・`jointTo`。
//! 棒の幅 `width`・滑らかにする幅 `band` は、ほかの見せ方と同じ。テストは `core/tests/view_joint.rs`

use fieldnum::bins::{nice, Shape, Tiling};
use fieldnum::spread as core;

use super::random::{self, short, width_text};
use super::spread::{self, rough};
use super::{split_outside, Row, Settings, Shaped};
use crate::equation::Space;
use crate::expand::{current_defs, Expander, Val};
use crate::parser::{Expr, SetE};
use crate::scene::{Follow, InputPoint, Layer, Palette, Part, Role, Scene, Target, Track, Write, P3};
use crate::timing::count_text;

/// 選んだ点と、その分布の色の番号
const CHOSEN: u8 = 1;

/// 点の図の、横と縦の値の列
struct Pair {
    names: [String; 2],
    cols: [Vec<f64>; 2],
    /// 乱数の標本か（偽ならデータ）
    drawn: bool,
    /// データの組 `(L,M)` か（今までの道の、全部の組み合わせの点の代わりに、同じ番号どうしの点を描く）
    lists: bool,
}

impl Pair {
    fn len(&self) -> usize {
        self.cols[0].len()
    }

    /// 文に出す数（標本は有効数字 4 桁）
    fn say(&self, v: f64) -> String {
        if self.drawn { rough(v) } else { short(v) }
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Style {
    Bars,
    Smooth,
}

/// ⚙ で選んだ見方
struct Wanted {
    sides: Option<Style>,
    tiles: Option<Shape>,
    /// 選ぶ範囲の向き（0 は横の値、1 は縦の値）
    pick: Option<usize>,
}

impl Wanted {
    fn read(s: &Settings) -> Option<Wanted> {
        let of = |key: &str| s.text(key).map(str::trim).unwrap_or("");
        let w = Wanted {
            sides: match of("jointSides") {
                "bars" => Some(Style::Bars),
                "smooth" => Some(Style::Smooth),
                _ => None,
            },
            tiles: match of("jointTiles") {
                "square" => Some(Shape::Square),
                "hex" => Some(Shape::Hex),
                _ => None,
            },
            pick: match of("jointPick") {
                "x" => Some(0),
                "y" => Some(1),
                _ => None,
            },
        };
        (w.sides.is_some() || w.tiles.is_some() || w.pick.is_some()).then_some(w)
    }
}

/// 点の図の行の絵に、⚙ で選んだ見方を重ねる（`views/mod.rs` の `row` から）
pub(super) fn decorate(row: &Row, feature: &'static str, shaped: Shaped) -> Result<(&'static str, Shaped), String> {
    let Some(wanted) = Wanted::read(row.settings).filter(|_| row.draw && spread::asked(row.settings).is_none()) else { return Ok((feature, shaped)) };
    let text = match &shaped {
        Shaped::Rewrite(t) => t.clone(),
        Shaped::Each(_) | Shaped::Recast(..) => return Ok((feature, shaped)),
        _ => row.source.to_string(),
    };
    let own = if feature.is_empty() || matches!(shaped, Shaped::No) { "joint" } else { feature };
    let pair = match read(row, &text) {
        Ok(Some(p)) => p,
        Ok(None) => return Ok((feature, shaped)),
        // 描けない行なら誤り、もとの絵があれば、そのわけを添える
        Err(e) => {
            return Ok(match shaped {
                Shaped::No => return Err(e),
                Shaped::Scene(mut s) => {
                    s.note(e);
                    (feature, Shaped::Scene(s))
                }
                other => (feature, other),
            })
        }
    };
    let out = |mut s: Scene| -> Scene {
        draw(row, &mut s, &pair, &wanted);
        s
    };
    let merged = match shaped {
        Shaped::Scene(s) => Shaped::Scene(out(s)),
        // 点の並びの行に書き直して、今までの道で描く（⚙ の点の大きさなどの欄が、選ぶ前と同じ所に残る）
        Shaped::No if pair.lists => {
            let dots: Vec<String> = pair.cols[0].iter().zip(&pair.cols[1]).map(|(x, y)| format!("({x},{y})")).collect();
            let mut s = Scene::default();
            s.note(format!("{} と {} の、同じ番号の数どうしを点にしました（⚙ をすべて「なし」にすると、すべての組み合わせの点）", pair.names[0], pair.names[1]));
            Shaped::Recast(if dots.len() == 1 { dots[0].clone() } else { format!("[{}]", dots.join(",")) }, out(s))
        }
        Shaped::No => Shaped::Over(out(Scene::default())),
        Shaped::Over(s) => Shaped::Over(out(s)),
        Shaped::Rewrite(t) => Shaped::Recast(t, out(Scene::default())),
        other => other,
    };
    Ok((own, merged))
}

// ---------------------------------------------------------------------------
// 相手の点
// ---------------------------------------------------------------------------

fn read(row: &Row, text: &str) -> Result<Option<Pair>, String> {
    let defs = current_defs();
    let names = crate::expand::names();
    // 宣言 X ∼ {(1, 2), …} は名前（番号つきなら 1 番）、定義 Z = … は右辺
    let (left, body) = match split_outside(text, '∼').as_deref() {
        Some([left, _]) => {
            let first = super::split_args(&left.text).and_then(|v| v.into_iter().next()).map_or(String::new(), |a| a.text);
            let one = match first.split_once("_(") {
                Some((head, index)) if index.contains(',') => format!("{head}_(1,1)"),
                Some((head, _)) => format!("{head}_(1)"),
                None => first,
            };
            (String::new(), one)
        }
        _ => match split_outside(text, '=').as_deref() {
            Some([left, right]) => (left.text.clone(), right.text.clone()),
            Some([one]) => (String::new(), one.text.clone()),
            _ => return Ok(None),
        },
    };
    // 関数の定義 f(t) = (…) は点の図ではない
    if left.contains('(') {
        return Ok(None);
    }
    let parts = body.strip_prefix('(').and_then(|t| t.strip_suffix(')')).and_then(super::split_args).filter(|p| p.len() == 2);
    // 成分の式が短ければ、文と凡例にそのまま出す
    let labels = [0, 1].map(|k| {
        let own = parts.as_ref().map(|p| spread::pretty(&p[k].text)).filter(|t| t.chars().count() <= 8);
        own.unwrap_or_else(|| ["横の値", "縦の値"][k].into())
    });
    let mut x = Expander::new(&defs, row.params);
    if random::mentions(&body, &defs.views) {
        let Ok(e) = crate::parser::parse_with(&body, &names) else { return Ok(None) };
        return Ok(random::cloud_of(&e, row.params)?.and_then(|points| pair_of(labels, points, true)));
    }
    if let Some(points) = points(&mut x, &body, &names)? {
        return Ok(pair_of(labels, points, false));
    }
    let Some(items) = spread::pair(&mut x, &body, &defs.views)?.filter(|v| v.len() == 2) else { return Ok(None) };
    let [a, b] = [&items[0].values, &items[1].values];
    if a.len() != b.len() {
        return Err(format!("{} は {} 個、{} は {} 個なので、番号で組にできません（個数をそろえてください）", labels[0], a.len(), labels[1], b.len()));
    }
    Ok(Some(Pair { names: labels, cols: [a.clone(), b.clone()], drawn: false, lists: true }))
}

/// 点の並びか、点の有限集合の点（そうでなければ `None`）
fn points(x: &mut Expander, text: &str, names: &[String]) -> Result<Option<Vec<Vec<f64>>>, String> {
    let of_set = |x: &mut Expander, s: &SetE| {
        let found = super::data::set_points(x, s, 0).filter(|v| !v.is_empty());
        crate::expand::note_params(&x.params.keys().cloned().collect::<Vec<_>>());
        found
    };
    if text.contains(['⦃', '∪', '∩', '∖']) {
        return Ok(crate::parser::parse_set(text, names).ok().and_then(|s| of_set(x, &s)));
    }
    let Ok(e) = crate::parser::parse_with(text, names) else { return Ok(None) };
    if let Expr::Var(n) = &e {
        if !x.params.contains_key(n) && crate::expand::is_set_name(n) {
            return Ok(crate::expand::set_def(n).and_then(|s| of_set(x, &s)));
        }
    }
    let items = match x.val(&e) {
        Ok(Val::S(Expr::List(items, ..) | Expr::Tuple(items))) => items,
        _ => return Ok(None),
    };
    let mut out = Vec::with_capacity(items.len());
    for (k, item) in items.iter().enumerate() {
        let Expr::Tuple(c) = item else { return Ok(None) };
        out.push(c.iter().map(|c| super::data::value(x, c, "並び", k + 1)).collect::<Result<Vec<_>, _>>()?);
    }
    Ok(Some(out).filter(|v| !v.is_empty()))
}

/// 成分が 2 つの点だけ
fn pair_of(names: [String; 2], points: Vec<Vec<f64>>, drawn: bool) -> Option<Pair> {
    let flat = !points.is_empty() && points.iter().all(|p| p.len() == 2);
    flat.then(|| Pair { names, cols: [0, 1].map(|k| points.iter().map(|p| p[k]).collect()), drawn, lists: false })
}

// ---------------------------------------------------------------------------
// 絵
// ---------------------------------------------------------------------------

/// 列の最小と最大
fn ends(v: &[f64]) -> (f64, f64) {
    v.iter().fold((f64::INFINITY, f64::NEG_INFINITY), |(a, b), v| (a.min(*v), b.max(*v)))
}

/// 画面の横と縦の範囲（元の座標）。軸を回している・入れ替えているときは `None`
fn window(row: &Row) -> Option<[(f64, f64); 2]> {
    let plain = row.place(&[0.0, 0.0]) == [0.0; 3] && row.place(&[1.0, 0.0]) == [1.0, 0.0, 0.0] && row.place(&[0.0, 1.0]) == [0.0, 1.0, 0.0];
    let logs = crate::log_axes::now();
    let real = |k: usize, v: f64| if logs[k] { 10f64.powf(v) } else { v };
    plain.then(|| [0, 1].map(|k| (real(k, row.view[2 * k]), real(k, row.view[2 * k + 1]))))
}

fn draw(row: &Row, s: &mut Scene, pair: &Pair, wanted: &Wanted) {
    // ▶ が標本を増やすコマなら、その個数
    let times: Option<Vec<usize>> = s.frames.as_ref().filter(|f| pair.drawn && f.name == "N" && f.times.last() == Some(&(pair.len() as f64))).map(|f| f.times.iter().map(|&n| n as usize).collect());
    if wanted.sides.is_some() || wanted.pick.is_some() {
        // 乱数の行の縁の棒（下と左）は、周りの分布と同じものなので消す
        s.fills.clear();
        if let Some(f) = &mut s.frames {
            f.tracks.retain(|t| !matches!(t.target, Target::Fills(_)));
        }
    }
    let mut tracks = Vec::new();
    let dots = wanted.tiles.is_none() || row.settings.on("jointDots", false) || !pair.drawn;
    if let Some(shape) = wanted.tiles {
        if !dots {
            s.points.clear();
            if let Some(f) = &mut s.frames {
                f.tracks.retain(|t| !matches!(t.target, Target::Points(_)));
            }
        }
        tiles(row, s, pair, shape, times.as_deref(), &mut tracks);
    }
    let chosen = wanted.pick.map(|axis| choose(row, s, pair, axis, dots, times.as_deref(), &mut tracks));
    sides(row, s, pair, wanted, chosen.as_ref(), times.as_deref(), &mut tracks);
    match &mut s.frames {
        Some(f) if times.is_some() => f.tracks.append(&mut tracks),
        _ => {}
    }
    if s.frames.as_ref().is_some_and(|f| f.tracks.is_empty()) {
        s.frames = None;
        s.graphs.iter_mut().filter(|g| g.follow == Follow::Frames).for_each(|g| g.follow = Follow::None);
    }
}

// ---- 周りの分布 ----

/// 周りの分布の置き場所: 点の図の、上（横の値の分布）か右（縦の値の分布）
struct Side {
    /// どちらの量の分布か（0 なら上、1 なら右）
    axis: usize,
    /// 高さ 0 の所と、いちばん高い所までの長さ
    base: f64,
    size: f64,
}

impl Side {
    fn new(row: &Row, pair: &Pair, axis: usize) -> Side {
        let (lo, hi) = ends(&pair.cols[1 - axis]);
        let wide = if hi > lo { hi - lo } else { 1.0 };
        let (mut base, mut size) = (hi + 0.06 * wide, 0.2 * wide);
        // 点の外側が画面に入らないほど拡大していれば、画面の端に置く
        if let Some(w) = window(row) {
            let (from, to) = w[1 - axis];
            size = size.min(0.2 * (to - from));
            base = base.min(to - 1.05 * size);
        }
        Side { axis, base, size }
    }

    /// 値 `v`・高さの割合 `h` の点
    fn put(&self, row: &Row, v: f64, h: f64) -> P3 {
        let up = self.base + self.size * h;
        if self.axis == 0 { row.place(&[v, up]) } else { row.place(&[up, v]) }
    }
}

/// 分布 1 つの、横軸の上に描いた絵（`counts` はコマごとの、初めの何個か）
fn shape_of(row: &Row, style: Style, values: &[f64], all: &[f64], counts: Option<&[usize]>) -> Scene {
    let mut sorted = all.to_vec();
    sorted.sort_by(f64::total_cmp);
    // 選んだ点だけの棒も、すべての点の棒と同じ幅・同じ種類（棒か、重さのある点）にして比べる
    let settings = Settings::parse(&format!("width={}\nband={}", random::bin_width(row, &sorted), row.settings.number("band", 0.0)));
    let space = Space::standard();
    let flat = Row { space: &space, settings: &settings, flat: true, ..*row };
    let mut s = Scene::default();
    match style {
        Style::Bars => random::bars_like(&flat, &mut s, values, &sorted, 0, counts),
        Style::Smooth => spread::smooth(&flat, &mut s, &spread::Item { name: String::new(), values: values.to_vec(), drawn: true, node: None }, 0, counts),
    }
    s
}

fn sides(row: &Row, s: &mut Scene, pair: &Pair, wanted: &Wanted, chosen: Option<&Chosen>, times: Option<&[usize]>, tracks: &mut Vec<Track>) {
    let style = wanted.sides.unwrap_or(Style::Bars);
    let mut widths = Vec::new();
    for axis in 0..2 {
        // 選んだ範囲の、もう片方の量
        let part = chosen.filter(|c| c.axis != axis && !c.at.is_empty());
        if wanted.sides.is_none() && chosen.is_none_or(|c| c.axis == axis) {
            continue;
        }
        let side = Side::new(row, pair, axis);
        let values = &pair.cols[axis];
        let all = shape_of(row, style, values, values, times);
        let some = part.map(|c| {
            let picked: Vec<f64> = c.at.iter().map(|&k| values[k]).collect();
            let counts: Option<Vec<usize>> = times.map(|t| t.iter().map(|&m| c.at.partition_point(|&k| k < m)).collect());
            (shape_of(row, style, &picked, values, counts.as_ref().map(|c| c.iter().map(|&m| m.max(1)).collect::<Vec<_>>()).as_deref()), counts)
        });
        let high = |s: &Scene| s.lines.iter().chain(&s.points).flat_map(|l| l.points.chunks_exact(3)).map(|p| p[1]).filter(|h| h.is_finite()).fold(0.0, f64::max);
        let top = high(&all).max(some.as_ref().map_or(0.0, |(s, _)| high(s)));
        let name = &pair.names[axis];
        let role = if part.is_some() { Role::Aux } else { Role::Main };
        place(row, s, &side, all, top, (role, 0, &format!("{name} の分布")), None, tracks);
        if let Some((some, counts)) = some {
            place(row, s, &side, some, top, (Role::Main, CHOSEN, &format!("選んだ点だけの {name}")), counts.as_deref(), tracks);
        }
        let mut sorted = values.clone();
        sorted.sort_by(f64::total_cmp);
        let own = row.settings.number("band", 0.0);
        widths.push(pair.say(if style == Style::Bars { random::bin_width(row, &sorted) } else if own > 0.0 { own } else { core::bandwidth(&sorted) }));
    }
    if wanted.sides.is_some() {
        let how = if style == Style::Bars { "棒の幅" } else { "滑らかにする幅" };
        s.note(format!("上は {}、右は {} だけの分布（{}。{how} {}。高さは、最大値をそろえて縮めた）", pair.names[0], pair.names[1], counted(pair), widths.join(" と ")));
    }
}

fn counted(pair: &Pair) -> String {
    format!("{} {} 個", if pair.drawn { "標本" } else { "データ" }, count_text(pair.len() as f64))
}

/// 横軸の上に描いた分布 `from`（高さ `top` まで）を、点の図の周りへ写す。`counts` が 0 のコマは何も描かない
#[allow(clippy::too_many_arguments)]
fn place(row: &Row, s: &mut Scene, side: &Side, from: Scene, top: f64, (role, tone, name): (Role, u8, &str), counts: Option<&[usize]>, tracks: &mut Vec<Track>) {
    let top = if top > 0.0 { top } else { 1.0 };
    let map = |p: &[f64]| if p[0].is_finite() && p[1].is_finite() { side.put(row, p[0], (p[1] / top).min(1.0)) } else { [f64::NAN; 3] };
    let start = (s.lines.len(), s.points.len(), s.fills.len());
    let put = |l: Layer| Layer { role, tone, name: String::new(), points: l.points.chunks_exact(3).flat_map(map).collect(), ..Default::default() };
    s.lines.extend(from.lines.into_iter().map(put));
    s.points.extend(from.points.into_iter().map(put));
    s.fills.extend(from.fills.into_iter().map(put));
    // 凡例の名前は 1 つ
    if let Some(l) = s.lines[start.0..].first_mut() {
        l.name = name.into();
    }
    let Some(f) = from.frames.filter(|f| counts.is_none_or(|c| c.len() == f.times.len())) else { return };
    let n = f.times.len();
    for t in f.tracks {
        let target = match t.target {
            Target::Lines(k) => Target::Lines(k + start.0),
            Target::Points(k) => Target::Points(k + start.1),
            Target::Fills(k) => Target::Fills(k + start.2),
            _ => continue,
        };
        let per = (t.data.len() / n).max(1);
        let data = t.data.chunks_exact(per).enumerate().flat_map(|(k, c)| {
            let none = counts.is_some_and(|c| c[k] == 0);
            c.chunks_exact(3).flat_map(|p| if none { [f64::NAN; 3] } else { map(p) }).collect::<Vec<f64>>()
        });
        tracks.push(Track { target, part: Part::All, data: data.collect() });
    }
}

// ---- マス目の数 ----

/// 自動のマスの幅: 点のほとんど（1〜99 %）が、横にも縦にも 2n^(1/3) 個ほどのマスに入る、きりのよい数
fn auto_tile(cols: &[Vec<f64>; 2]) -> [f64; 2] {
    let n = cols[0].len() as f64;
    let many = (2.0 * n.cbrt()).round().clamp(5.0, 40.0);
    let wide = [0, 1].map(|k| {
        let mut v = cols[k].clone();
        v.sort_by(f64::total_cmp);
        let near = core::quantile(&v, 0.99) - core::quantile(&v, 0.01);
        if near > 0.0 { near } else { v[v.len() - 1] - v[0] }
    });
    let most = wide[0].max(wide[1]);
    let each = wide.map(|w| nice(if w > 0.0 { w } else { most } / many));
    // 広がりが同じくらいなら、縦横の幅をそろえる
    let size = if wide[0].min(wide[1]) * 4.0 >= most { [nice(most / many); 2] } else { each };
    // 整数だけの量のマスは 1 より細かくしない
    [0, 1].map(|k| if cols[k].iter().all(|v| v.fract() == 0.0) { size[k].max(1.0) } else { size[k] })
}

fn tiles(row: &Row, s: &mut Scene, pair: &Pair, shape: Shape, times: Option<&[usize]>, tracks: &mut Vec<Track>) {
    let auto = auto_tile(&pair.cols);
    let own = |key: &str| Some(row.settings.number(key, 0.0)).filter(|v| *v > 0.0);
    let w = own("jointTile").unwrap_or(auto[0]);
    // 正六角形の縦の幅は、横の 2/√3 倍
    let round = if shape == Shape::Hex { 2.0 / 3f64.sqrt() } else { 1.0 };
    let tall = own("jointTileTall").unwrap_or(w * auto[1] / auto[0] * round);
    // 整数だけの量で幅が 1 なら、整数をマスの真ん中に
    let shift = |k: usize, size: f64| if shape == Shape::Square && size == 1.0 && pair.cols[k].iter().all(|v| v.fract() == 0.0) { -0.5 } else { 0.0 };
    let tiling = Tiling { shape, w, h: if shape == Shape::Hex { 0.75 * tall } else { tall }, at: [shift(0, w), shift(1, tall)] };
    let cells = tiling.sort(&pair.cols[0], &pair.cols[1]);
    let n = pair.len() as f64;
    let most = cells.values().map(Vec::len).max().unwrap_or(1) as f64;
    let top = own("jointTop").unwrap_or(most);
    let corners = if shape == Shape::Hex { 6 } else { 4 };
    let per = 3 * (corners - 2);
    let mut layer = Layer { palette: Palette::Value, range: Some((0.0, top)), ..Default::default() }.named("マスの個数");
    for (cell, at) in &cells {
        let c: Vec<P3> = tiling.corners(*cell).iter().map(|p| row.place(p)).collect();
        layer.pieces.push(layer.len() as u32);
        layer.tags.push(format!("{} 個（{}）", count_text(at.len() as f64), percent(at.len() as f64 / n)));
        for k in 1..corners - 1 {
            layer.points.extend([c[0], c[k], c[k + 1]].iter().flatten());
        }
        layer.values.extend(vec![at.len() as f32; per]);
    }
    let k = s.fill(layer);
    if let Some(times) = times {
        let data = times.iter().flat_map(|&m| cells.values().flat_map(move |at| vec![at.partition_point(|&k| k < m) as f64; per])).collect();
        tracks.push(Track { target: Target::Fills(k), part: Part::Values, data });
    }
    let what = if shape == Shape::Hex { "六角" } else { "四角" };
    s.note(format!(
        "{what}のマス（横 {}・縦 {}）の中の個数を色で（{}。点のあるマスは {} 個、最も多いマスは {} 個 = {}）",
        short(w), short(tall), counted(pair), count_text(cells.len() as f64), count_text(most), percent(most / n)
    ));
    let over = if most > top { format!("。{} 個を超えるマス {} 個も同じ黄", short(top), cells.values().filter(|v| v.len() as f64 > top).count()) } else { String::new() };
    s.note(format!("色の目盛りは、濃い紫が 0 個、黄が {} 個{}{over}。点の無いマスは塗りません", short(top), if own("jointTop").is_some() { "" } else { "（点が最も多いマス）" }));
}

fn percent(v: f64) -> String {
    format!("{} %", rough(100.0 * v))
}

// ---- 範囲を選ぶ ----

/// 選んだ点
struct Chosen {
    /// 範囲の向き（0 は横の値の範囲）
    axis: usize,
    /// 選んだ点の番号（並びの順）
    at: Vec<usize>,
}

fn choose(row: &Row, s: &mut Scene, pair: &Pair, axis: usize, dots: bool, times: Option<&[usize]>, tracks: &mut Vec<Track>) -> Chosen {
    let (picked, other) = (&pair.cols[axis], &pair.cols[1 - axis]);
    // はじめの範囲: 真ん中より少し大きいほうの、きりのよい所（少ない点でも 1 つは入るように、点の値から外へ広げる）
    let mut sorted = picked.clone();
    sorted.sort_by(f64::total_cmp);
    let step = nice((core::quantile(&sorted, 0.9) - core::quantile(&sorted, 0.1)) / 20.0);
    let last = (sorted.len() - 1) as f64;
    let tidy = |v: f64| if step >= 1e-6 { (v * step * 1e9).round() / 1e9 } else { v * step };
    let (from, to) = (tidy((sorted[(0.6 * last).floor() as usize] / step + 1e-9).floor()), tidy((sorted[(0.85 * last).ceil() as usize] / step - 1e-9).ceil()));
    let (a, b) = (row.settings.number("jointFrom", from), row.settings.number("jointTo", to));
    let (lo, hi) = (a.min(b), a.max(b));
    // 書いた端の丸めで、ちょうど端の点を取りこぼさない
    let slack = 1e-12 * lo.abs().max(hi.abs());
    let at: Vec<usize> = (0..picked.len()).filter(|&k| picked[k] >= lo - slack && picked[k] <= hi + slack).collect();

    // 帯: 点の図と、画面の端から端まで
    let (from, to) = ends(other);
    let pad = 0.1 * if to > from { to - from } else { 1.0 };
    let (mut from, mut to) = (from - pad, to + pad);
    let mut mid = 0.5 * (from + to);
    if let Some(w) = window(row) {
        let (a, b) = w[1 - axis];
        // つまむ所は、点と画面の両方に入る所の真ん中
        let (l, h) = (from.max(a), to.min(b));
        mid = if l < h { 0.5 * (l + h) } else { 0.5 * (a + b) };
        (from, to) = (from.min(a), to.max(b));
    }
    let put = |v: f64, across: f64| if axis == 0 { row.place(&[v, across]) } else { row.place(&[across, v]) };
    let q = [put(lo, from), put(hi, from), put(hi, to), put(lo, to)];
    s.fill(Layer::new(Role::Aux, &[q[0], q[1], q[2], q[0], q[2], q[3]]).tone(CHOSEN));
    for (key, v) in [("jointFrom", a), ("jointTo", b)] {
        s.line(Layer::new(Role::Main, &[put(v, from), put(v, to)]).tone(CHOSEN));
        if row.flat {
            let mut write = [Write::None, Write::None, Write::None];
            write[axis] = Write::Setting(key.into());
            s.handles.push(InputPoint { at: put(v, mid), write, within: None });
        }
    }
    if dots {
        let layer: Vec<P3> = at.iter().map(|&k| row.place(&[pair.cols[0][k], pair.cols[1][k]])).collect();
        let k = s.point(Layer::new(Role::Main, &layer).tone(CHOSEN).named("選んだ点"));
        if let Some(times) = times {
            tracks.push(Track { target: Target::Points(k), part: Part::Shown, data: times.iter().flat_map(|&m| [0.0, at.partition_point(|&k| k < m) as f64]).collect() });
        }
    }

    // 選んだ点だけの平均と、すべての点の平均
    let (name, of) = (&pair.names[axis], &pair.names[1 - axis]);
    let range = format!("{name} が {} 以上 {} 以下の点", short(lo), short(hi));
    if at.is_empty() {
        s.note(format!("{range}は 0 個。選んだ点が無いので、{of} の平均も分布も決まりません（範囲を広げるか、{}）", if pair.drawn { "標本の数を増やす" } else { "点のある所へ動かす" }));
        return Chosen { axis, at };
    }
    let values: Vec<f64> = at.iter().map(|&k| other[k]).collect();
    let (mean, var) = core::moments(&values);
    let (whole, all) = core::moments(other);
    let ends = [put(lo, mean), put(hi, mean)];
    s.line(Layer::new(Role::Result, &ends).named(&format!("選んだ点の {of} の平均")));
    let m = at.len() as f64;
    // ± は標準誤差の 2 倍（ほかの見積もりと同じ）
    let error = if pair.drawn && at.len() > 1 { format!("（±{}）", width_text(2.0 * (var / m).sqrt())) } else { String::new() };
    s.note(format!("{range}だけ: {} 個（{}）。その中の {of} は、平均 {}{error}、標準偏差 {}", count_text(m), percent(m / pair.len() as f64), pair.say(mean), pair.say(var.sqrt())));
    s.note(format!(
        "すべての点では、{of} の平均 {}、標準偏差 {}。{}の 2 つの分布は、すべての点の {of} と、{name} をこの範囲に限ったときの {of}（条件つきの分布。面積はどちらも 1）",
        pair.say(whole), pair.say(all.sqrt()), if axis == 0 { "右" } else { "上" }
    ));
    Chosen { axis, at }
}
