//! 量が近づく極限の行の絵: δ のグラフ（広がりの帯）と、$q = q_0 \pm \delta$ の線・端の値を取る点。δ は ▶ と棒で動かす。
//!
//! | $X$ | 図 |
//! |---|---|
//! | 2 変数の点 | $q = q_0 \pm \delta$ の線（円など。色が $E$ の値）と、$E$ が最大・最小の点。3D では高さが $E$ |
//! | 数 | 曲線 $y = E(x)$ と、$q = q_0 \pm \delta$ の縦の線 |
//! | 数列の番号 | 点 $(a_n, E)$ と、$q_0 \pm \delta$ の縦の線 |
//!
//! ⚙ の値: `steps`（δ の段の数）・`show`（空: 線と点、`ring`: 線だけ、`none`: 描かない）

use super::points::{contour, Points};
use super::spread::{cumulative, delta, Shell, Verdict};
use super::terms::Terms;
use super::{kind, number, power, Answer, Net, Source};
use crate::scene::{Follow, Frames, Layer, MiniSeries, Palette, Part, Role, Scene, Series, Target, Track, BREAK, P3};
use crate::views::Row;

pub(super) fn scene(row: &Row, net: &Net, a: &Answer, steps: usize) -> Result<Scene, String> {
    let mut s = Scene::new(kind(a, &net.shells));
    s.note(format!("数値判定: {}での値の広がりを、δ = 2⁻¹ から {} まで調べました", near(net), power(net.shells.last().map_or(1, |l| l.k))));
    for w in &a.why {
        s.note(w.clone());
    }
    if let (Verdict::Differ(..), Some(l)) = (a.verdict, net.shells.last()) {
        let shown: Vec<String> = [&l.hi, &l.lo].into_iter().filter(|e| e.e.is_finite()).map(|e| format!("{} では {}", net.source.label(&net.form, &e.at), number(e.e))).collect();
        if !shown.is_empty() {
            s.note(format!("例: {}", shown.join("、")));
        }
    }
    if let Source::Terms(t) = &net.source {
        if t.left_out() > 0 {
            s.note(format!("{} ちょうどの項は使っていません", net.form.target_text()));
        }
    }
    // 段ごとの広がり。使えなかった段は空ける
    let all = cumulative(&net.shells);
    let at = |k: usize| net.shells.iter().position(|s| s.k == k);
    let finite = |v: f64| if v.is_finite() { v } else { f64::NAN };
    let ks: Vec<usize> = (1..=steps).collect();
    let series = |name: &str, f: &dyn Fn((f64, f64)) -> f64| Series { name: name.into(), ys: ks.iter().map(|&k| at(k).map_or(f64::NAN, |i| finite(f(all[i])))).collect() };
    let mut lines = vec![series("最大", &|b| b.1), series("最小", &|b| b.0)];
    if let Verdict::Value(v) = a.verdict {
        lines.push(Series { name: "極限".into(), ys: vec![v; ks.len()] });
    }
    s.graphs = vec![MiniSeries { title: "δ と値の広がり".into(), xs: ks.iter().map(|&k| delta(k)).collect(), series: lines, log: [true, false], follow: Follow::Frames }];
    s.band = true;
    let texts = ks
        .iter()
        .map(|&k| match at(k) {
            Some(i) => format!("δ = {}: 値は {} から {} まで", power(k), number(all[i].0), number(all[i].1)),
            None => format!("δ = {}: 調べられる所がありません", power(k)),
        })
        .collect();
    let mut frames = Frames { name: "δ".into(), times: ks.iter().map(|&k| delta(k)).collect(), at: 0, tracks: Vec::new(), texts };
    let show = row.settings.text("show").unwrap_or("");
    if show != "none" {
        match &net.source {
            Source::Points(p) if net.form.vars.len() == 2 => plane(row, net, p, &ks, &mut s, &mut frames),
            Source::Points(p) if net.form.vars.len() == 1 => curve(row, p, &ks, &mut s, &mut frames),
            Source::Points(_) => {}
            Source::Terms(t) => terms(row, t, net.form.targets[0], &ks, &mut s, &mut frames),
        }
        if show != "ring" {
            ends(row, net, &ks, &mut s, &mut frames);
        }
    }
    s.frames = Some(frames);
    Ok(s)
}

/// 段 δ で調べる所の文（$0 < |q - q_0| < \delta$。∞ なら $q > 1/\delta$）
fn near(net: &Net) -> String {
    match net.form.targets.as_slice() {
        [t] if *t == f64::INFINITY => "→ の左が 1/δ より大きい所".into(),
        [t] if *t == f64::NEG_INFINITY => "→ の左が −1/δ より小さい所".into(),
        _ => format!("→ の左と {} の差が δ より小さい所（ちょうどは除く）", net.form.target_text()),
    }
}

/// 3D の高さに使う値（表示範囲の外は、範囲の端まで。2D の縦の軸の値は、軸の外でもそのまま）
fn height(row: &Row, e: f64) -> f64 {
    if e.is_nan() { 0.0 } else if row.flat { e } else { e.clamp(row.view[4].min(row.view[5]), row.view[4].max(row.view[5])) }
}

/// 平面の点（変数が y・x の順でも、書いた文字の軸に置く）
fn on_plane(row: &Row, vars: &[String], x: &[f64], e: f64) -> P3 {
    let mut p = [0.0; 3];
    let axis = |v: &str| ["x", "y"].iter().position(|a| *a == v);
    let own = vars.iter().map(|v| axis(v)).collect::<Option<Vec<_>>>().filter(|a| a[0] != a[1]).unwrap_or(vec![0, 1]);
    p[own[0]] = x[0];
    p[own[1]] = x[1];
    p[2] = if row.flat { 0.0 } else { height(row, e) };
    row.place(&p)
}

/// 線の層とコマ: コマごとの点の数をそろえて（足りない分は切れ目）足す
fn moving(s: &mut Scene, frames: &mut Frames, layer: Layer, runs: Vec<Vec<P3>>, values: Option<Vec<Vec<f32>>>) {
    let n = runs.iter().map(Vec::len).max().unwrap_or(0);
    if n == 0 {
        return;
    }
    let full: Vec<Vec<P3>> = runs.into_iter().map(|mut r| { r.resize(n, BREAK); r }).collect();
    let mut layer = Layer { points: full[0].iter().flatten().copied().collect(), ..layer };
    let k = s.lines.len();
    if let Some(mut v) = values {
        v.iter_mut().for_each(|v| v.resize(n, 0.0));
        layer.values = v[0].clone();
        layer.palette = Palette::Value;
        frames.tracks.push(Track { target: Target::Lines(k), part: Part::Values, data: v.iter().flatten().map(|v| f64::from(*v)).collect() });
    }
    frames.tracks.push(Track { target: Target::Lines(k), part: Part::All, data: full.iter().flatten().flatten().copied().collect() });
    s.line(layer);
}

/// 2 変数: $q = q_0 \pm \delta$ の線
fn plane(row: &Row, net: &Net, p: &Points, ks: &[usize], s: &mut Scene, frames: &mut Frames) {
    let vars = &net.form.vars;
    let swap = vars[0] == "y" && vars[1] == "x";
    let v = row.view;
    let window = if swap { [v[2], v[3], v[0], v[1]] } else { [v[0], v[1], v[2], v[3]] };
    let deltas: Vec<f64> = ks.iter().map(|&k| delta(k)).collect();
    let rings = contour(p, &deltas, window);
    let (mut runs, mut values) = (Vec::new(), Vec::new());
    for ring in rings {
        let good: Vec<usize> = (0..ring.len()).filter(|&i| ring[i][0].is_finite()).collect();
        let e = p.bodies(&good.iter().map(|&i| ring[i].clone()).collect::<Vec<_>>());
        let mut run = vec![BREAK; ring.len()];
        let mut value = vec![0.0f32; ring.len()];
        for (&i, e) in good.iter().zip(e) {
            run[i] = on_plane(row, vars, &ring[i], e);
            value[i] = if e.is_finite() { e as f32 } else { 0.0 };
        }
        runs.push(run);
        values.push(value);
    }
    // 色の範囲は、いちばん遠い段の広がり
    let range = net.shells.first().map(|f| (f.lo.e, f.hi.e)).filter(|(a, b)| a.is_finite() && b.is_finite() && a < b);
    moving(s, frames, Layer { range, name: "→ の左 = 近づく先 ± δ".into(), ..Layer::new(Role::Main, &[]) }, runs, range.map(|_| values));
}

/// 縦の線
fn uprights(row: &Row, xs: impl Iterator<Item = f64>) -> Vec<P3> {
    let (a, b) = if row.flat { (row.view[2], row.view[3]) } else { (row.view[4], row.view[5]) };
    let at = |x: f64, y: f64| if row.flat { row.place(&[x, y, 0.0]) } else { row.place(&[x, 0.0, y]) };
    xs.filter(|x| (row.view[0]..=row.view[1]).contains(x)).flat_map(|x| [at(x, a), at(x, b), BREAK]).collect()
}

/// 平面の点（横, 値）
fn point(row: &Row, x: f64, e: f64) -> P3 {
    if row.flat { row.place(&[x, e, 0.0]) } else { row.place(&[x, 0.0, e]) }
}

/// 1 変数: 曲線と、$q = q_0 \pm \delta$ の縦の線
fn curve(row: &Row, p: &Points, ks: &[usize], s: &mut Scene, frames: &mut Frames) {
    let (a, b) = (row.view[0], row.view[1]);
    let deltas: Vec<f64> = ks.iter().map(|&k| delta(k)).collect();
    let rings = contour(p, &deltas, [a, b, 0.0, 0.0]);
    moving(s, frames, Layer::new(Role::Aux, &[]).named("→ の左 = 近づく先 ± δ"), rings.iter().map(|r| uprights(row, r.iter().map(|x| x[0]))).collect(), None);
    let xs: Vec<f64> = (0..=800).map(|k| a + (b - a) * f64::from(k) / 800.0).collect();
    let e = p.bodies(&xs.iter().map(|x| vec![*x]).collect::<Vec<_>>());
    let far = 4.0 * (row.view[3] - row.view[2]).abs();
    s.line(Layer::new(Role::Main, &xs.iter().zip(&e).map(|(&x, &e)| if e.is_finite() && e.abs() < far { point(row, x, e) } else { BREAK }).collect::<Vec<_>>()));
}

/// 数列: 点 $(a_n, E)$ と、$q_0 \pm \delta$ の縦の線
fn terms(row: &Row, t: &Terms, target: f64, ks: &[usize], s: &mut Scene, frames: &mut Frames) {
    let runs = ks
        .iter()
        .map(|&k| {
            let d = delta(k);
            let xs = if target.is_infinite() { vec![target.signum() / d] } else { vec![target - d, target + d] };
            uprights(row, xs.into_iter())
        })
        .collect();
    moving(s, frames, Layer::new(Role::Aux, &[]).named("近づく先 ± δ"), runs, None);
    let dots: Vec<P3> = t.list.iter().take(512).filter(|t| t.e.is_finite()).map(|t| point(row, t.q, t.e)).collect();
    s.point(Layer::new(Role::Main, &dots).named("(→ の左, 値)"));
}

/// 段ごとの、最大・最小の点
fn ends(row: &Row, net: &Net, ks: &[usize], s: &mut Scene, frames: &mut Frames) {
    let Some(first) = net.shells.first() else { return };
    let vars = &net.form.vars;
    let place = |e: &super::spread::End| -> P3 {
        // 限りなく遠い点は、範囲の外へ（f32 であふれないように）
        let near = |p: P3| p.map(|v| v.clamp(-1e7, 1e7));
        near(match &net.source {
            Source::Points(_) if vars.len() == 2 => on_plane(row, vars, &e.at, e.e),
            Source::Points(_) if vars.len() == 1 => point(row, e.at[0], height(row, e.e)),
            Source::Points(_) if row.flat => row.place(&[e.at[0], e.at[1], 0.0]),
            Source::Points(_) => row.place(&e.at[..3]),
            Source::Terms(_) => point(row, e.at[1], height(row, e.e)),
        })
    };
    type Pick = fn(&Shell) -> &super::spread::End;
    let picks: [(&str, u8, Pick); 2] = [("値が最大の所", 0, |s| &s.hi), ("値が最小の所", 1, |s| &s.lo)];
    for (name, tone, pick) in picks {
        let mut now = place(pick(first));
        let track: Vec<f64> = ks
            .iter()
            .flat_map(|&k| {
                if let Some(s) = net.shells.iter().find(|s| s.k == k) {
                    now = place(pick(s));
                }
                now
            })
            .collect();
        let k = s.point(Layer::new(Role::Main, &[[track[0], track[1], track[2]]]).tone(tone).named(name));
        frames.tracks.push(Track { target: Target::Points(k), part: Part::All, data: track });
    }
}
