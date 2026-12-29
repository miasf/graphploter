//! 種類を広げたリーマン和の行の絵（文書 28 の 2.5a の (c)）。2 重は柱（2D 表示では色の付いた長方形）、線は弦と、曲線の上に立てた短冊
//! （ベクトル場なら接ベクトルの向きの成分）、面は接する小片（色が値）、流束は小片の法線の矢印と柱、3 重以上で恒等なら小さな箱、3 次元以上の図形は小片の場所の点
//!
//! ⚙: `bars`（柱・短冊・小片。既定は入）・`arrows`（矢印。既定は入）・`graph`（小さなグラフ。既定は入）

use super::super::super::choice::greek;
use super::super::draw::{halved, missing, told};
use super::super::{number, Kind, Sum, Tags, MISSING};
use super::form::{self, stages};
use super::read::{self, Found};
use super::{cross, measure, steps, through, wanted, Block, Pieces, Sort, DRAWN};
use crate::expand::Expander;
use crate::parser::Expr;
use crate::scene::{Act, Action, Arrow, Frames, InputPoint, Layer, MiniSeries, Palette, Part, Role, Scene, Series, Target, Track, Write, BREAK, P3};
use crate::timing::{note_unfinished, resume, save, Resumed};
use crate::views::partition::{letter_for, nodes_of, short, Nodes};
use crate::views::{Row, Shaped};

/// 輪郭・丸・矢印を付ける小片の数の目安
const FINE: usize = 400;
/// 小さなグラフの段の数（1 段ごとに、どの分割の区間も半分に）
const LEVELS: usize = 7;
/// 小さなグラフの 1 段の小片の数の目安（点の由来が要る関数では [`SLOW`]）
const SMALL: f64 = 65_536.0;
const SLOW: f64 = 1024.0;
/// 一番長い矢印の、表示範囲の幅に対する長さ
const ARROW: f64 = 0.12;
/// 3 重の小さな箱の、小片に対する大きさ
const BOX: f64 = 0.55;

/// 命令 `rsum`・`upsum`・`downsum` の行
pub(crate) fn sum_row(row: &Row, x: &mut Expander, e: &Expr, op: &str, args: &[Expr]) -> Result<Shaped, String> {
    match Pieces::of(x, op, args) {
        Ok(p) => of_sum(row, x, e, &p),
        Err(e) => undefined(x, args, e),
    }
}

/// 決める行の無い代表点: 足すボタンを付けた誤り
fn undefined(x: &mut Expander, args: &[Expr], e: String) -> Result<Shaped, String> {
    let Some(text) = e.find(MISSING).map(|k| e[k..].to_string()).filter(|t| t.contains("決める行")) else { return Err(e) };
    let (Some(partition), Some(tag)) = (args.get(2), args.get(3)) else { return Err(e) };
    let parts = super::factors(partition);
    let names = match tag {
        Expr::Tuple(v) => v.clone(),
        t => vec![t.clone()],
    };
    let mapped = args.get(4).is_some();
    for (d, n) in names.iter().enumerate() {
        let Expr::Var(z) = n else { continue };
        if !text.starts_with(&format!("{MISSING}{} ", greek(z))) {
            continue;
        }
        let Some(l) = parts.get(d).and_then(|p| letter_for(x, p, wanted(mapped, parts.len(), d))) else { return missing(args, text) };
        let (t, k) = (super::super::form::name_tex(z), if parts.len() == 1 { "k" } else { ["i", "j", "k", "l", "m"].get(d).unwrap_or(&"k") });
        let mut s = Scene { problem: Some(format!("{MISSING}{0} を決める行がありません（{0}_{k} ∈ [{l}_{{{k}-1}}, {l}_{k}] の行を足してください）", greek(z))), ..Default::default() };
        s.actions.push(Action { label: format!("{}_{k} を選ぶ行を足す", greek(z)), what: Act::AddRows(vec![format!("{t}_{k}\\in\\left[{l}_{{{k}-1}},{l}_{k}\\right]")]) });
        return Ok(Shaped::Scene(s));
    }
    Err(e)
}

/// Σ で書いた行（この種類の和でなければ `None`）
pub(crate) fn series_row(row: &Row, x: &mut Expander, e: &Expr) -> Result<Option<Shaped>, String> {
    Ok(match read::read(x, e) {
        None => None,
        Some(Found::Outside(why)) => {
            let mut out = Scene::default();
            out.note(why);
            Some(Shaped::Over(out))
        }
        Some(Found::Sum(p)) => Some(of_sum(row, x, e, &p)?),
    })
}

/// リーマン和と読めた行
fn of_sum(row: &Row, x: &mut Expander, e: &Expr, p: &Pieces) -> Result<Shaped, String> {
    if p.arbitrary() {
        return any(row, x, e, p);
    }
    if !row.draw {
        return Ok(Shaped::No);
    }
    // 値の誤りは、今までの道が出す
    let Ok(v) = crate::expand::isolated(|| number(x, e)) else { return Ok(Shaped::No) };
    // 高さが和の値の平面 z = 定数 は、柱や小片を隠すので描かない
    let mut out = Scene { value_only: true, ..Default::default() };
    let st = crate::expand::isolated(|| stages(x, p, Some(v)));
    manner(x, p, &mut out);
    told(&st, &mut out);
    if p.written.is_empty() {
        out.note(p.label());
    }
    measured(x, p, Some(v), &mut out);
    if let Some((d, k, t)) = p.outside(x) {
        let n = &p.axes[d].nodes;
        out.note(format!("代表点 {} は [{}, {}] の外です（{} つ目の分割の {k} 番目の小区間）", short(t), short(n.at(k - 1)), short(n.at(k)), d + 1));
    }
    picture(row, x, p, &mut out)?;
    // R・U・L の行は、種類の文も自分で。Σ で書いた行は今までの文のまま
    if !p.written.is_empty() {
        crate::expand::set_kind(p.label());
    }
    Ok(Shaped::Over(out))
}

/// 任意の代表点: 値の範囲と、今つかんでいる 1 つの選び方の絵
fn any(row: &Row, x: &mut Expander, e: &Expr, p: &Pieces) -> Result<Shaped, String> {
    let mut out = Scene::new(format!("任意の代表点の{}", p.label()));
    if !row.draw {
        return Ok(Shaped::Scene(out));
    }
    let (r, exact) = p.range(x)?;
    manner(x, p, &mut out);
    let left = if p.written.is_empty() { form::written(x, p).map_or("\\text{（値）}".into(), |t| t.0.tex()) } else { form::head(p) };
    out.note(format!("${}$", r.tex(&left)));
    if exact {
        r.notes().into_iter().for_each(|n| out.note(n));
    } else {
        out.note("小片ごとの下限・上限の和なので、この外へは出ませんが、端に近づけるとは限りません（同じ番号の代表点は、いくつもの小片で同じ点）");
    }
    let st = crate::expand::isolated(|| stages(x, p, None));
    told(&st, &mut out);
    let v = crate::expand::isolated(|| number(x, e)).ok();
    measured(x, p, v, &mut out);
    picture(row, x, p, &mut out)?;
    Ok(Shaped::Scene(out))
}

/// 代表点の今の取り方の 1 行（軸ごとに違えば「・」で並べる）
fn manner(x: &mut Expander, p: &Pieces, out: &mut Scene) {
    if p.kind != Kind::Tagged {
        return;
    }
    let mut names: Vec<String> = Vec::new();
    for a in &p.axes {
        // 書いた名前は、和の全体のほうに付いている
        let a = Sum { kind: Kind::Tagged, written: p.written.clone(), ..a.clone() };
        match crate::expand::isolated(|| a.manner(x)) {
            Some(m) if !names.contains(&m) => names.push(m),
            Some(_) => {}
            None => return,
        }
    }
    if !names.is_empty() {
        out.note(format!("代表点の取り方: {}", names.join("・")));
    }
}

/// 小片の数・一番広い幅・∫ との差の 1 行
fn measured(x: &mut Expander, p: &Pieces, v: Option<f64>, out: &mut Scene) {
    let counts: Vec<String> = p.axes.iter().map(|a| a.nodes.count().to_string()).collect();
    let mut t = if counts.len() == 1 { format!("小片 {} 個", counts[0]) } else { format!("小片 {} 個（{}）", short(p.count()), counts.join(" × ")) };
    t.push_str(&format!("、一番広い幅 {}", short(p.mesh())));
    if let (Some(i), Some(v)) = (p.integral(x), v.filter(|v| v.is_finite())) {
        let d = super::super::tidy(v - i);
        let d = if d.abs() < 1e-12 * i.abs().max(1.0) { 0.0 } else { d };
        t.push_str(&format!("、∫ = {} との差 {}{}", short(i), if d > 0.0 { "+" } else { "" }, short(d).replace('-', "−")));
    }
    out.note(t);
}

/// 図の材料: 三角形・線を、点の列から作る
struct Ink<'a, 'r> {
    row: &'a Row<'r>,
    fill: Vec<P3>,
    line: Vec<P3>,
    /// 頂点ごとの値（値で塗るとき）
    fills: Vec<f32>,
    /// 輪郭も描くか
    fine: bool,
}

impl<'a, 'r> Ink<'a, 'r> {
    fn new(row: &'a Row<'r>, fine: bool) -> Self {
        Ink { row, fill: Vec::new(), line: Vec::new(), fills: Vec::new(), fine }
    }

    /// 平行四辺形などの 4 点の面（輪郭は `edge` のときだけ）
    fn quad(&mut self, c: &[Vec<f64>; 4], v: f64, edge: bool) {
        let c = [0, 1, 2, 3].map(|k| self.row.place(&c[k]));
        if c.iter().flatten().any(|v| !v.is_finite()) {
            return;
        }
        self.fill.extend([c[0], c[1], c[2], c[0], c[2], c[3]]);
        self.fills.extend([v as f32; 6]);
        if edge && self.fine {
            self.line.extend([c[0], c[1], c[2], c[3], c[0], BREAK]);
        }
    }

    /// 底面 `base`（4 点）を `up` だけ動かした柱
    fn prism(&mut self, base: &[Vec<f64>; 4], up: &[f64], v: f64) {
        let top = [0, 1, 2, 3].map(|k| plus(&base[k], up, 1.0));
        self.quad(&top, v, true);
        self.quad(base, v, true);
        for k in 0..4 {
            let j = (k + 1) % 4;
            self.quad(&[base[k].clone(), base[j].clone(), top[j].clone(), top[k].clone()], v, false);
            if self.fine {
                let (a, b) = (self.row.place(&base[k]), self.row.place(&top[k]));
                self.line.extend([a, b, BREAK]);
            }
        }
    }
}

fn plus(a: &[f64], b: &[f64], s: f64) -> Vec<f64> {
    (0..a.len().max(b.len())).map(|k| a.get(k).unwrap_or(&0.0) + s * b.get(k).unwrap_or(&0.0)).collect()
}

/// 平面・空間の点（足りない成分は 0）
fn solid(p: &[f64]) -> Vec<f64> {
    let mut p = p.to_vec();
    p.resize(p.len().max(3), 0.0);
    p
}

/// 描く小片（隣をまとめたもの）
struct Drawn {
    block: Block,
    n: usize,
    /// まとめたか
    merged: bool,
}

fn drawn(x: &mut Expander, p: &Pieces) -> Result<Drawn, String> {
    let counts: Vec<usize> = p.axes.iter().map(|a| a.nodes.count()).collect();
    let step = steps(&counts, DRAWN);
    let shown: Vec<Vec<usize>> = counts.iter().zip(&step).map(|(n, s)| (1..=*n).step_by(*s).collect()).collect();
    let mut ks: Vec<Vec<usize>> = vec![Vec::new()];
    for list in &shown {
        ks = ks.iter().flat_map(|k| list.iter().map(|j| k.iter().copied().chain([*j]).collect())).collect();
    }
    let mut kernel = p.kernel(x)?;
    let n = ks.len();
    let block = p.block(x, &mut kernel, &ks, &step)?;
    Ok(Drawn { block, n, merged: step.iter().any(|s| *s > 1) })
}

/// 分割の組ごとの小片の絵を、▶ のコマにして足す（分割の幅が 0 に近づく極限の行。矢印は出さない）
pub(crate) fn levels(row: &Row, x: &mut Expander, list: &[Pieces], s: &mut Scene, frames: &mut Frames) {
    let scenes: Vec<Scene> = list
        .iter()
        .map(|p| {
            let mut o = Scene::default();
            // 描けない段は空のコマ
            let _ = crate::expand::isolated(|| figure(row, x, p, &mut o));
            o
        })
        .collect();
    let kinds: [fn(&Scene) -> &Vec<Layer>; 3] = [|s| &s.fills, |s| &s.lines, |s| &s.points];
    for (kind, layers) in kinds.into_iter().enumerate() {
        // 層は、名前・色の番号と、その何番目かで見分ける（負の柱は、無い段がある）
        let mut keys: Vec<(String, u8, usize)> = Vec::new();
        let find = |s: &Scene, (name, tone, nth): &(String, u8, usize)| layers(s).iter().filter(|l| l.name == *name && l.tone == *tone).nth(*nth).cloned();
        for s in &scenes {
            for (i, l) in layers(s).iter().enumerate() {
                let nth = layers(s)[..i].iter().filter(|o| o.name == l.name && o.tone == l.tone).count();
                let key = (l.name.clone(), l.tone, nth);
                if !keys.contains(&key) {
                    keys.push(key);
                }
            }
        }
        for key in &keys {
            let own: Vec<Option<Layer>> = scenes.iter().map(|s| find(s, key)).collect();
            let n = own.iter().flatten().map(Layer::len).max().unwrap_or(0);
            let Some(head) = own.iter().flatten().next().filter(|_| n > 0).cloned() else { continue };
            // コマごとの点の数をそろえる: 塗りはつぶれた三角形、線と点は切れ目
            let mut data = Vec::with_capacity(3 * n * own.len());
            let mut values: Vec<f64> = Vec::new();
            let colored = !head.values.is_empty();
            for l in &own {
                let points = l.as_ref().map_or(&[][..], |l| &l.points);
                data.extend_from_slice(points);
                let pad = if kind == 0 { points.last_chunk::<3>().copied().unwrap_or([0.0; 3]) } else { BREAK };
                (points.len() / 3..n).for_each(|_| data.extend(pad));
                if colored {
                    let v = l.as_ref().map_or(&[][..], |l| &l.values);
                    values.extend(v.iter().map(|v| f64::from(*v)));
                    values.extend(std::iter::repeat_n(v.last().map_or(0.0, |v| f64::from(*v)), n - v.len()));
                }
            }
            let mut layer = Layer { points: data[..3 * n].to_vec(), values: values.iter().take(n).map(|v| *v as f32).collect(), ..head };
            if colored {
                // どのコマでも同じ色の目盛り
                let ends = own.iter().flatten().flat_map(|l| &l.values).filter(|v| v.is_finite()).fold((f64::INFINITY, f64::NEG_INFINITY), |(a, b), v| (a.min(f64::from(*v)), b.max(f64::from(*v))));
                if own.iter().flatten().any(|l| l.palette == Palette::Diverging) {
                    layer.palette = Palette::Diverging;
                } else if ends.0 < ends.1 {
                    layer.range = Some(ends);
                }
            }
            let target = match kind {
                0 => Target::Fills(s.fill(layer)),
                1 => Target::Lines(s.line(layer)),
                _ => Target::Points(s.point(layer)),
            };
            if own.len() > 1 {
                frames.tracks.push(Track { target, part: Part::All, data });
                if colored {
                    frames.tracks.push(Track { target, part: Part::Values, data: values });
                }
            }
        }
    }
}

/// 柱・短冊・小片・矢印と、小さなグラフ
fn picture(row: &Row, x: &mut Expander, p: &Pieces, out: &mut Scene) -> Result<(), String> {
    crate::expand::isolated(|| {
        figure(row, x, p, out)?;
        if row.settings.on("graph", true) && p.kind == Kind::Tagged {
            out.graphs.extend(refined(row, x, p));
        }
        Ok(())
    })
}

/// 柱・短冊・小片・矢印
fn figure(row: &Row, x: &mut Expander, p: &Pieces, out: &mut Scene) -> Result<(), String> {
    {
        let sort = p.sort()?;
        let shown = match sort {
            Sort::Volume => p.dims() == 2 || !row.flat,
            Sort::Curve | Sort::Work => p.space <= 3,
            Sort::Surface => p.space <= 3,
            Sort::Flux => true,
            Sort::Body | Sort::HyperFlux => !row.flat,
        };
        if !shown && p.dims() >= 3 {
            out.note(if sort == Sort::Volume { "3 重以上の和の小さな箱は、3D 表示で描きます" } else { "小片の場所の点は、3D 表示で描きます" });
        }
        if shown {
            let d = drawn(x, p)?;
            let extremes = if p.kind == Kind::Tagged || d.merged { None } else { Some(p.extremes(x)?) };
            if d.merged {
                out.note("図は、隣の小片をまとめて描いています（値は、すべての小片で計算したもの）");
            }
            let bars = row.settings.on("bars", true);
            match sort {
                Sort::Volume if p.dims() == 2 => columns(row, x, p, &d, extremes.map(|e| e.cells), bars, out),
                Sort::Volume => boxes(row, &d, bars, out),
                Sort::Curve | Sort::Work => strips(row, p, &d, bars, out),
                Sort::Body | Sort::HyperFlux => cloud(row, &d, bars, out),
                _ => tiles(row, p, &d, bars, out),
            }
        }
        Ok(())
    }
}

/// 符号ごとの層にする
fn signed(out: &mut Scene, name: &str, minus: &str, parts: [Ink; 2]) {
    for (tone, ink) in parts.into_iter().enumerate() {
        if ink.fill.is_empty() {
            continue;
        }
        out.fill(Layer::new(Role::Main, &ink.fill).tone(tone as u8).named(if tone == 0 { name } else { minus }));
        if !ink.line.is_empty() {
            out.line(Layer::new(Role::Main, &ink.line).tone(tone as u8));
        }
    }
}

/// 値で塗る層にする（正と負がどちらもあれば、0 を中心にした 2 色）
fn colored(out: &mut Scene, name: &str, ink: Ink) {
    if ink.fill.is_empty() {
        return;
    }
    let minus = ink.fills.iter().any(|v| *v < 0.0);
    let layer = Layer::new(Role::Main, &ink.fill).named(name).colored(ink.fills, if minus { Palette::Diverging } else { Palette::Value });
    out.fill(layer);
    if !ink.line.is_empty() {
        out.line(Layer::new(Role::Main, &ink.line));
    }
}

/// 2 重: 長方形の上の柱。2D 表示では、色の付いた長方形
fn columns(row: &Row, x: &mut Expander, p: &Pieces, d: &Drawn, cells: Option<Vec<[f64; 2]>>, bars: bool, out: &mut Scene) {
    let b = &d.block;
    let side = usize::from(p.kind == Kind::Upper);
    let fine = d.n <= FINE;
    let height = |i: usize| match &cells {
        Some(c) => c.get(i).map_or(f64::NAN, |c| c[side]),
        None => b.value[0][i],
    };
    let base = |i: usize| {
        let (u, v) = (b.span[0][i], b.span[1][i]);
        [vec![u[0], v[0], 0.0], vec![u[1], v[0], 0.0], vec![u[1], v[1], 0.0], vec![u[0], v[1], 0.0]]
    };
    let far = 2.0 * (row.view[5] - row.view[4]).abs().max(1.0);
    if bars && row.flat {
        let mut ink = Ink::new(row, fine);
        for i in 0..d.n {
            if height(i).is_finite() {
                ink.quad(&base(i), height(i), true);
            }
        }
        colored(out, "長方形（色が関数の値）", ink);
    } else if bars {
        let mut parts = [Ink::new(row, fine), Ink::new(row, fine)];
        for i in 0..d.n {
            let h = height(i);
            if !h.is_nan() {
                parts[usize::from(h < 0.0)].prism(&base(i), &[0.0, 0.0, h.clamp(-far, far)], h);
            }
        }
        signed(out, "柱", "負の柱", parts);
    }
    if !fine || p.kind != Kind::Tagged {
        return;
    }
    if !row.settings.on("points", true) {
        return;
    }
    // 代表点。つかむと、代表点の行の割合が変わる
    let mut dots = Vec::new();
    let hold = |a: &Sum, k: usize, x: &mut Expander| -> Write {
        let Tags::Chosen(c) = &a.tags else { return Write::None };
        let own = c.nodes().is_some() && c.index.is_some() && a.named_terms(x).is_some();
        own.then(|| c.share_key(x, k as i64)).flatten().map_or(Write::None, |(key, lo, hi)| Write::ShareOf(c.name().into(), key, lo, hi))
    };
    let m = p.axes[1].nodes.count();
    for i in 0..d.n {
        let h = if row.flat { 0.0 } else { height(i) };
        let at = row.place(&[b.at[0][i], b.at[1][i], h]);
        if at.iter().any(|v| !v.is_finite()) {
            continue;
        }
        dots.push(at);
        if !d.merged {
            let write = [hold(&p.axes[0], i / m + 1, x), hold(&p.axes[1], i % m + 1, x), Write::None];
            if write.iter().any(|w| *w != Write::None) {
                out.handles.push(InputPoint { at, write, within: None });
            }
        }
    }
    out.point(Layer::new(Role::Main, &dots).named("代表点"));
}

/// 3 次元以上の図形: 小片ごとに、代表点の写った先の初めの 3 つの座標に点を打つ（色は 4 つ目の座標。3 つまでなら関数の値）
fn cloud(row: &Row, d: &Drawn, bars: bool, out: &mut Scene) {
    let b = &d.block;
    if !bars || b.point.len() < 3 {
        return;
    }
    let deep = b.point.len() > 3;
    let color = if deep { &b.point[3] } else { &b.value[0] };
    let mut dots = Vec::new();
    let mut values = Vec::new();
    for i in 0..d.n {
        let at = row.place(&[b.point[0][i], b.point[1][i], b.point[2][i]]);
        if at.iter().chain([&color[i]]).all(|v| v.is_finite()) {
            dots.push(at);
            values.push(color[i] as f32);
        }
    }
    if dots.is_empty() {
        return;
    }
    let minus = values.iter().any(|v| *v < 0.0);
    let name = if deep { "小片の場所（初めの 3 つの座標。色が 4 つ目の座標）" } else { "小片の場所（色が関数の値）" };
    out.point(Layer::new(Role::Main, &dots).named(name).colored(values, if minus { Palette::Diverging } else { Palette::Value }));
}

/// 3 重: 代表点のまわりの小さな箱（色が値）。4 重以上なら、初めの 3 つの軸の箱に、残りの軸で足した値を塗る
fn boxes(row: &Row, d: &Drawn, bars: bool, out: &mut Scene) {
    if !bars {
        return;
    }
    let span = &d.block.span;
    // 初めの 3 つの軸の小区間が同じものは、続いて並んでいる（後ろの軸ほど速く動く）
    let same = |i: usize| (0..d.n - i).take_while(|k| span[..3].iter().all(|s| s[i + k] == s[i])).count().max(1);
    let group = if d.n == 0 { 1 } else { same(0) };
    let mut ink = Ink::new(row, d.n / group <= FINE);
    for i in (0..d.n).step_by(group) {
        let wide = |k: usize| span[3..].iter().map(|s| s[k][1] - s[k][0]).product::<f64>();
        let v: f64 = (i..i + group).map(|k| d.block.value[0][k] * wide(k)).sum();
        if !v.is_finite() {
            continue;
        }
        let ends: Vec<[f64; 2]> = span[..3].iter().map(|s| {
            let (c, h) = (0.5 * (s[i][0] + s[i][1]), 0.5 * BOX * (s[i][1] - s[i][0]));
            [c - h, c + h]
        }).collect();
        let (a, b, z) = (ends[0], ends[1], ends[2]);
        let base = [vec![a[0], b[0], z[0]], vec![a[1], b[0], z[0]], vec![a[1], b[1], z[0]], vec![a[0], b[1], z[0]]];
        ink.prism(&base, &[0.0, 0.0, z[1] - z[0]], v);
    }
    colored(out, if span.len() > 3 { "小さな箱（色が、残りの軸で足した値）" } else { "小さな箱（色が関数の値）" }, ink);
}

/// 線: 弦と、弦の上に立てた短冊。ベクトル場なら、弦の向きの成分の高さと色・場の矢印
fn strips(row: &Row, p: &Pieces, d: &Drawn, bars: bool, out: &mut Scene) {
    let b = &d.block;
    let work = p.f.parts.is_some();
    let n = d.n;
    let point = |i: usize| -> Vec<f64> { solid(&b.point.iter().map(|c| c[i]).collect::<Vec<_>>()) };
    let edge = |i: usize| b.edges(i).remove(0);
    // 弦 1 本ずつの始まりの点: 初めの点から弦を足していくと丸めがたまるので、図形の点は作り直さず、弦の終わりを次の始まりにする
    let height = |i: usize| -> f64 {
        let e = edge(i);
        if work { through(&b.value.iter().map(|c| c[i]).collect::<Vec<_>>(), &[e.clone()]) / measure(&[e]) } else { b.value[0][i] }
    };
    let starts = &b.start;
    let mut chords = Vec::new();
    let mut values = Vec::new();
    let mut parts = [Ink::new(row, n <= FINE), Ink::new(row, n <= FINE)];
    let far = 2.0 * (row.view[5] - row.view[4]).abs().max(1.0);
    for i in 0..n {
        let from = solid(&starts.iter().map(|c| c[i]).collect::<Vec<_>>());
        let to = solid(&plus(&from, &edge(i), 1.0));
        let h = height(i);
        if h.is_nan() || from.iter().chain(&to).any(|v| !v.is_finite()) {
            continue;
        }
        chords.extend([row.place(&from), row.place(&to), BREAK]);
        values.extend([h as f32; 3]);
        if bars && !row.flat {
            let up = [0.0, 0.0, h.clamp(-far, far)];
            let quad = [from.clone(), to.clone(), plus(&to, &up, 1.0), plus(&from, &up, 1.0)];
            parts[usize::from(h < 0.0)].quad(&quad, h, true);
        }
    }
    if !row.flat {
        let (plus, minus) = if work { ("短冊（場の、進む向きの成分）", "負の短冊（逆らって進む所）") } else { ("短冊", "負の短冊") };
        signed(out, plus, minus, parts);
        out.line(Layer::new(Role::Result, &chords).named("弦"));
    } else {
        let minus = values.iter().any(|v| *v < 0.0);
        let name = if work { "弦（色が、場の進む向きの成分）" } else { "弦（色が関数の値）" };
        out.line(Layer::new(Role::Main, &chords).named(name).colored(values, if minus { Palette::Diverging } else { Palette::Value }));
    }
    // 代表点の印: 立てた短冊では、高さを測った上の辺に置く（底の弦を隠さない）。弦の色が値を表す図では、初めは描かない
    let raised = bars && !row.flat && !work;
    if n <= FINE && row.settings.on("points", !row.flat) {
        let at = |i: usize| if raised { plus(&point(i), &[0.0, 0.0, height(i).clamp(-far, far)], 1.0) } else { point(i) };
        let dots: Vec<P3> = (0..n).map(|i| row.place(&at(i))).filter(|p| p.iter().all(|v| v.is_finite())).collect();
        out.point(Layer::new(Role::Main, &dots).named("代表点"));
    }
    if work && row.settings.on("arrows", true) {
        arrows(row, out, (0..n).map(|i| (point(i), solid(&b.value.iter().map(|c| c[i]).collect::<Vec<_>>()))).collect(), "場");
    }
}

/// 面: 代表点で接する平行四辺形（色が値）。流束なら、法線の向きに $F\cdot n$ だけ伸ばした柱と、法線の矢印
fn tiles(row: &Row, p: &Pieces, d: &Drawn, bars: bool, out: &mut Scene) {
    let b = &d.block;
    let flux = p.f.parts.is_some();
    let mut flat = Ink::new(row, d.n <= FINE);
    let mut parts = [Ink::new(row, d.n <= FINE), Ink::new(row, d.n <= FINE)];
    let mut normals = Vec::new();
    for i in 0..d.n {
        let e: Vec<Vec<f64>> = b.edges(i).iter().map(|e| solid(e)).collect();
        let at = solid(&b.point.iter().map(|c| c[i]).collect::<Vec<_>>());
        // 小片の中の、代表点の割合
        let share: Vec<f64> = (0..2).map(|k| { let [lo, hi] = b.span[k][i]; (b.at[k][i] - lo) / (hi - lo) }).collect();
        let corner = |s: f64, t: f64| plus(&plus(&at, &e[0], s - share[0]), &e[1], t - share[1]);
        let base = [corner(0.0, 0.0), corner(1.0, 0.0), corner(1.0, 1.0), corner(0.0, 1.0)];
        if base.iter().flatten().any(|v| !v.is_finite()) {
            continue;
        }
        if !flux {
            if b.value[0][i].is_finite() {
                flat.quad(&base, b.value[0][i], true);
            }
            continue;
        }
        let n = cross(&e[0], &e[1]);
        let size = measure(&[n.clone()]);
        if size == 0.0 {
            continue;
        }
        let unit: Vec<f64> = n.iter().map(|v| v / size).collect();
        let h: f64 = b.value.iter().zip(&unit).map(|(f, n)| f[i] * n).sum();
        if h.is_nan() {
            continue;
        }
        let up: Vec<f64> = unit.iter().map(|v| v * h).collect();
        parts[usize::from(h < 0.0)].prism(&base, &up, h);
        normals.push((at, unit));
    }
    if bars && flux {
        signed(out, "柱（面を通り抜ける量）", "負の柱（逆向きに通り抜ける量）", parts);
    } else if bars {
        colored(out, "接する小片（色が関数の値）", flat);
    }
    if d.n <= FINE && !flux && row.settings.on("points", true) {
        let dots: Vec<P3> = (0..d.n).map(|i| row.place(&b.point.iter().map(|c| c[i]).collect::<Vec<_>>())).filter(|p| p.iter().all(|v| v.is_finite())).collect();
        out.point(Layer::new(Role::Main, &dots).named("代表点"));
    }
    if flux && row.settings.on("arrows", true) {
        arrows(row, out, normals, "法線");
    }
}

/// 矢印。一番長いものが、表示範囲の幅の決まった割合になるように伸び縮みさせる
fn arrows(row: &Row, out: &mut Scene, list: Vec<(Vec<f64>, Vec<f64>)>, name: &str) {
    let longest = list.iter().map(|a| measure(&[a.1.clone()])).filter(|v| v.is_finite()).fold(0.0, f64::max);
    if longest == 0.0 {
        return;
    }
    let scale = ARROW * (row.view[1] - row.view[0]).abs() / longest;
    // 多すぎる矢印は、とびとびに
    let step = list.len().div_ceil(FINE);
    for (at, v) in list.iter().step_by(step) {
        let (from, to) = (row.place(at), row.place(&plus(at, v, scale)));
        if from.iter().chain(&to).all(|v| v.is_finite()) {
            out.arrows.push(Arrow { role: Role::Aux, tone: 0, from, to, tag: String::new() });
        }
    }
    if name == "場" {
        out.note(format!("矢印は場の向きと強さ（長さは {} 倍で描いています）", short(scale)));
    } else {
        out.note(format!("矢印は小片の{name}（向きだけ。S_u×S_v の向き）"));
    }
}

/// 分割を細かくしたときの小さなグラフ: 横が一番広い幅、縦が和。選び方ごとに 1 本と、∫ の値
fn refined(row: &Row, x: &mut Expander, p: &Pieces) -> Option<MiniSeries> {
    let mut names: Vec<(String, Option<f64>)> = Vec::new();
    if p.share().is_none() && !p.arbitrary() && p.on(&p.nodes()).is_some() {
        names.push(("この選び方".into(), None));
    }
    let now = p.share().filter(|_| p.kind == Kind::Tagged);
    names.extend([("左端", 0.0), ("右端", 1.0), ("真ん中", 0.5)].map(|(n, t)| (if now == Some(t) { format!("{n}（今）") } else { n.to_string() }, Some(t))));
    let most = if p.quick(x) { SMALL } else { SLOW };
    // もう十分に細かい分割では、粗い等分から（等分でなければ出さない）
    let start: Vec<Nodes> = if p.count() * 2f64.powi(p.dims() as i32) <= most {
        p.nodes()
    } else {
        p.nodes()
            .iter()
            .map(|n| {
                let (a, b, _) = n.even()?;
                nodes_of(x, &Expr::Op { op: "partition".into(), args: vec![Expr::list(vec![a, b]), Expr::Num(2.0)] }).ok()
            })
            .collect::<Option<_>>()?
    };
    type Levels = (Vec<f64>, Vec<Vec<f64>>, Vec<Nodes>);
    let key = row.key("riemann.pieces.levels");
    let (mut xs, mut ys, mut nodes, mut done) = match resume::<Levels>(&key) {
        Resumed::Done((a, b, d)) => (a, b, d, true),
        Resumed::Paused((a, b, d)) | Resumed::Continue(Some((a, b, d))) => (a, b, d, false),
        Resumed::Continue(None) => (Vec::new(), vec![Vec::new(); names.len()], start, false),
    };
    let levels = if row.coarse { LEVELS / 2 } else { LEVELS };
    let job = crate::timing::job();
    let mut first = true;
    while !done && xs.len() < levels {
        if !xs.is_empty() {
            let next: Vec<Nodes> = nodes.iter().map(|n| halved(x, n)).collect::<Option<_>>()?;
            if next.iter().map(|n| n.count() as f64).product::<f64>() > most {
                done = true;
                break;
            }
            if !first && job.out_of_time() {
                note_unfinished(&format!("小さなグラフ {} 段目まで", xs.len()));
                save(&key, (xs.clone(), ys.clone(), nodes.clone()), false);
                break;
            }
            nodes = next;
        }
        first = false;
        for (j, (_, t)) in names.iter().enumerate() {
            let sum = match t {
                Some(t) => p.on(&nodes).map(|p| p.with_share(*t)).or_else(|| p.with_share(*t).on(&nodes)),
                None => p.on(&nodes),
            };
            ys[j].push(sum.and_then(|s| s.whole(x)).unwrap_or(f64::NAN));
        }
        xs.push(nodes.iter().map(|n| n.mesh()).fold(0.0, f64::max));
        done = xs.len() == levels;
    }
    if done {
        save(&key, (xs.clone(), ys.clone(), nodes), true);
    }
    if xs.len() < 2 {
        return None;
    }
    let finite = |v: Vec<f64>| -> Vec<f64> { v.into_iter().map(|v| if v.is_finite() { v } else { f64::NAN }).collect() };
    let mut series: Vec<Series> = names.into_iter().zip(ys).map(|((name, _), ys)| Series { name, ys: finite(ys) }).collect();
    if let Some(i) = p.integral(x) {
        series.push(Series { name: "∫".into(), ys: vec![i; xs.len()] });
    }
    series.retain(|s| s.ys.iter().any(|v| v.is_finite()));
    let title = if p.dims() == 1 { "幅 |Δ| を半分ずつにしたときの和" } else { "どの分割の幅も半分ずつにしたときの和（横は一番広い幅）" };
    Some(MiniSeries { title: title.into(), xs, series, log: [true, false], ..Default::default() })
}
