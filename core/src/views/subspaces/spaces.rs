//! 空間と写像の行の図（文書 37 の LN5）。答えは `crate::space` が決めたもの（[`crate::space::shown`]）で、ここは描くだけ。
//!
//! | 行 | 図 | 動かせるもの |
//! |---|---|---|
//! | $U\cap W$・$U+W$・$U=W$・$T^{-1}(\{b\})$ | 材料の空間を薄く、答えを太く | |
//! | $V/U$ | U に平行な層 | 代表の点 v をつかむと、v + U の層が付いてくる |
//! | 写像 $T$・$V/\ker T\simeq\operatorname{Im}T$ | 左に核に平行な層、右に像。層 1 枚が 1 点に写る | v をつかむ。▶ で核に沿って動かすと、T(v) は動かない |
//! | 多項式の空間 | 基底の多項式のグラフ | |
//! | $\operatorname{relations}(v_1,v_2,\dots)$ | $c_1v_1+c_2v_2+\cdots$ をつないだ、閉じた折れ線 | 係数の棒をつかむ。▶ でも閉じたまま |

use super::figure::{size, Panel, Stage};
use super::{Row, Shaped};
use crate::linalg::orthonormalize;
use crate::scene::{Frames, InputPoint, Label, Layer, Part, Role, Scene, Target, Track, Write, BREAK, P3};
use crate::space::{Flat, Picture};

type V = Vec<f64>;

/// 材料の空間の色の番号（答えは行の色）
const TONES: [u8; 5] = [2, 4, 5, 3, 6];

pub fn row(row: &Row) -> Result<Shaped, String> {
    let Some(s) = crate::space::shown(row.source) else { return Ok(Shaped::No) };
    crate::space::note(&s.uses, row.params);
    if let Some(n) = &s.defines {
        crate::expand::mark_def_line(n, None);
    }
    crate::expand::set_kind(s.kind.clone());
    let mut out = Scene::new(s.kind.clone());
    s.notes.iter().for_each(|n| out.note(n.clone()));
    if row.draw {
        match &s.picture {
            Some(Picture::Flats(v)) => flats(row, v, &mut out),
            Some(Picture::Layers { flat, across }) => layers(row, flat, across, &mut out),
            Some(Picture::Map { name, from, to, matrix, kernel, image }) => map(row, name, (*from, *to), matrix, (kernel, image), &mut out),
            Some(Picture::Polys(v)) => polys(row, v, &mut out),
            Some(Picture::Chain { vectors, basis }) => chain(row, vectors, basis, &mut out),
            None => {}
        }
    }
    Ok(Shaped::Scene(out))
}

fn add(a: &[f64], b: &[f64], t: f64) -> V {
    a.iter().zip(b).map(|(x, y)| x + t * y).collect()
}

fn dot(a: &[f64], b: &[f64]) -> f64 {
    a.iter().zip(b).map(|(x, y)| x * y).sum()
}

/// 向き `unit`（正規直交）の成分を除いた、原点から見た足
fn foot(v: &[f64], unit: &[V]) -> V {
    unit.iter().fold(v.to_vec(), |o, u| { let c = dot(&o, u); add(&o, u, -c) })
}

/// 原点に 1 つだけ置く図の場所
fn alone(row: &Row, dims: usize, out: &mut Scene) -> Option<Panel> {
    let half = (row.view[1] - row.view[0]).min(row.view[3] - row.view[2]) / 2.0;
    if row.flat && dims == 3 {
        out.note("空間の図です（3D 表示にすると描けます）");
        return None;
    }
    Stage::laid(row, out, dims, 0, "input", 0.8 * half).input
}

fn flats(row: &Row, v: &[Flat], out: &mut Scene) {
    let dims = v[0].dims;
    let Some(p) = alone(row, dims, out) else { return };
    p.frame(row, out, "", false);
    out.labels.pop();
    let mut used = 0;
    for f in v {
        let unit = orthonormalize(f.basis.clone());
        let through = foot(&f.shift, &unit);
        let (role, tone) = if f.answer { (Role::Main, 0) } else { used += 1; (Role::Aux, TONES[(used - 1) % TONES.len()]) };
        p.flat(row, out, &unit, &through, role, tone, &f.label);
        // 札は、空間ごとに違う端に
        let end = match unit.first() {
            Some(u) => { let s = [0.86, -0.86, 0.6, -0.6][used % 4]; let mut e = add(&through, u, s * p.reach); if let Some(w) = unit.get(1) { e = add(&e, w, s * p.reach); } e }
            None => add(&through, &[1.0, 1.0, 1.0][..dims], 0.06 * p.reach),
        };
        p.label(row, out, &end, &f.label, role);
    }
    if v.iter().any(|f| f.answer && size(&f.shift) > 1e-9) {
        out.point(Layer::new(Role::Faint, &[p.at(row, &vec![0.0; dims])]).named("0"));
    }
}

/// つかめる点 v（`keys` の設定に、画面の座標で覚える）
fn grip(row: &Row, p: &Panel, keys: [&str; 3], first: &[f64], out: &mut Scene) -> V {
    let v: V = (0..p.dims).map(|k| { let c = if k == 0 { p.center } else { 0.0 }; row.settings.number(keys[k], c + first[k]) - c }).collect();
    let mut write = [Write::None, Write::None, Write::None];
    (0..p.dims).for_each(|k| write[k] = Write::Setting(keys[k].into()));
    out.handles.push(InputPoint { at: p.at(row, &v), write, within: None });
    v
}

/// 初めの点の座標（広さの割合）
fn start(p: &Panel) -> V {
    [0.45, 0.3, 0.35][..p.dims].iter().map(|x| (x * p.reach * 10.0).round() / 10.0).collect()
}

/// 層の、U の外への置き場所
fn places(across: &[V], reach: f64) -> Vec<V> {
    let zero = vec![0.0; across[0].len()];
    let gap = 0.28 * reach;
    match across {
        [a] => (-3..=3).map(|k| add(&zero, a, f64::from(k) * gap)).collect(),
        [a, b, ..] => (-2..=2).flat_map(|i| (-2..=2).map(move |j| (i, j))).map(|(i, j)| add(&add(&zero, a, 1.5 * f64::from(i) * gap), b, 1.5 * f64::from(j) * gap)).collect(),
        [] => Vec::new(),
    }
}

fn layers(row: &Row, f: &Flat, across: &[V], out: &mut Scene) {
    let Some(p) = alone(row, f.dims, out) else { return };
    let unit = orthonormalize(f.basis.clone());
    // U と直交する向きに、層を並べる
    let sides = orthonormalize(across.iter().map(|v| foot(v, &unit)).collect());
    if sides.is_empty() {
        return;
    }
    let zero = vec![0.0; f.dims];
    for at in places(&sides, p.reach).iter().filter(|v| size(v) > 1e-9) {
        p.flat(row, out, &unit, at, Role::Faint, 0, "");
    }
    p.flat(row, out, &unit, &zero, Role::Aux, TONES[0], &format!("{} = 0 の層", f.label));
    let v = grip(row, &p, ["qx", "qy", "qz"], &start(&p), out);
    p.flat(row, out, &unit, &foot(&v, &unit), Role::Main, 0, &format!("v + {}（商の元 1 つ）", f.label));
    p.arrow(row, out, &zero, &v, Role::Result, 0, "v");
}

fn times(m: &[f64], v: &[f64]) -> V {
    m.chunks(v.len()).map(|r| dot(r, v)).collect()
}

fn map(row: &Row, name: &str, (from, to): (usize, usize), m: &[f64], (kernel, image): (&[V], &[V]), out: &mut Scene) {
    let half = (row.view[1] - row.view[0]).min(row.view[3] - row.view[2]) / 2.0;
    let stage = Stage::laid(row, out, from, to, "both", (0.42 * half * 10.0).round() / 10.0);
    let (ker, im) = (orthonormalize(kernel.to_vec()), orthonormalize(image.to_vec()));
    let zero = |n: usize| vec![0.0; n];
    // 核と直交する向き（層の並ぶ向き）
    let basis = |n: usize| (0..n).map(|i| (0..n).map(|k| if i == k { 1.0 } else { 0.0 }).collect::<V>()).collect::<Vec<_>>();
    let sides: Vec<V> = orthonormalize(basis(from).iter().map(|e| foot(e, &ker)).filter(|v| size(v) > 1e-9).collect());
    // 右の図に収まる倍率（目盛りをそろえず、矢印の長さだけ縮める）
    let long = sides.iter().map(|s| size(&times(m, s))).fold(0.0f64, f64::max).max(1.0);
    let fit = 1.0 / long;
    if fit < 1.0 {
        out.note(format!("右の図は、{} 倍に縮めて描いています", crate::equation::format_number((fit * 100.0).round() / 100.0)));
    }
    let spots: Vec<V> = if sides.is_empty() || ker.is_empty() { Vec::new() } else { places(&sides[..1], stage.input.as_ref().map_or(1.0, |p| p.reach)) };
    if let Some(p) = &stage.input {
        p.frame(row, out, "始域", stage.pair);
        for (k, at) in spots.iter().enumerate() {
            p.flat(row, out, &ker, at, if size(at) < 1e-9 { Role::Main } else { Role::Aux }, TONES[k % 5], if size(at) < 1e-9 { "核 ker" } else { "" });
        }
    }
    if let Some(p) = &stage.output {
        p.frame(row, out, "終域", stage.pair);
        p.flat(row, out, &im, &zero(to), Role::Faint, 0, "像 Im");
        for (k, at) in spots.iter().enumerate() {
            out.point(Layer::new(Role::Main, &[p.at(row, &times(m, at).iter().map(|x| x * fit).collect::<V>())]).tone(TONES[k % 5]));
        }
    }
    let Some(p) = &stage.input else { return };
    let keys = if stage.pair { ["px", "py", "pz"] } else { ["qx", "qy", "qz"] };
    let v = grip(row, p, keys, &start(p), out);
    let to_text = |v: &[f64]| crate::equation::vector_text(&v.iter().map(|x| (x * 1e4).round() / 1e4).collect::<Vec<_>>());
    out.note(format!("v = {} → {name} = {}", to_text(&v), to_text(&times(m, &v))));
    // 核の向きに ±
    let along = ker.first().cloned();
    let slide = |t: f64| along.as_ref().map_or_else(|| v.clone(), |k| add(&v, k, t));
    let mut data: Vec<Vec<f64>> = Vec::new();
    let ts: Vec<f64> = (0..=48).map(|k| (std::f64::consts::TAU * f64::from(k) / 48.0).sin() * 0.6 * p.reach).collect();
    p.flat(row, out, &ker, &foot(&v, &ker), Role::Main, 0, if ker.is_empty() { "" } else { "v + ker（同じ値になる層）" });
    p.arrow(row, out, &zero(from), &v, Role::Result, 0, "v");
    if size(&v) > 1e-12 * p.reach {
        data.push(ts.iter().flat_map(|t| [p.at(row, &zero(from)), p.at(row, &slide(*t))]).flatten().collect());
    }
    if let Some(q) = &stage.output {
        let y: V = times(m, &v).iter().map(|x| x * fit).collect();
        q.arrow(row, out, &zero(to), &y, Role::Result, 0, name);
        if size(&y) > 1e-12 * q.reach {
            data.push(ts.iter().flat_map(|_| [q.at(row, &zero(to)), q.at(row, &y)]).flatten().collect());
        } else {
            out.point(Layer::new(Role::Result, &[q.at(row, &zero(to))]).named(&format!("{name} = 0")));
        }
    }
    if along.is_none() || data.is_empty() || data.len() != out.arrows.len() {
        return;
    }
    let per = 6;
    let joined: Vec<f64> = (0..ts.len()).flat_map(|k| data.iter().flat_map(move |d| d[k * per..(k + 1) * per].to_vec())).collect();
    out.frames = Some(Frames {
        name: "核に沿って動かす".into(),
        times: (0..ts.len()).map(|k| k as f64).collect(),
        at: 0,
        tracks: vec![Track { target: Target::Arrows, part: Part::All, data: joined }],
        texts: ts.iter().map(|_| format!("v を核の向きに動かしても、{name} は動かない")).collect(),
    });
}

/// 基底の多項式のグラフ
fn polys(row: &Row, v: &[(V, String)], out: &mut Scene) {
    let (a, b) = (row.view[0], row.view[1]);
    let (low, high) = (row.view[2], row.view[3]);
    const N: usize = 240;
    for (k, (c, name)) in v.iter().enumerate() {
        let f = |x: f64| c.iter().rev().fold(0.0, |s, c| s * x + c);
        let mut points: Vec<P3> = Vec::new();
        for i in 0..=N {
            let x = a + (b - a) * i as f64 / N as f64;
            let y = f(x);
            // 画面の外へ大きく出た所は切る
            if y > high + 2.0 * (high - low) || y < low - 2.0 * (high - low) {
                points.push(BREAK);
            } else {
                points.push(row.place(&[x, y, 0.0]));
            }
        }
        out.line(Layer::new(Role::Main, &points).tone(if k == 0 { 0 } else { TONES[(k - 1) % 5] }).named(&format!("y = {name}")));
    }
}

/// 1 次関係の折れ線
fn chain(row: &Row, vectors: &[V], basis: &[V], out: &mut Scene) {
    let dims = vectors[0].len();
    let Some(p) = alone(row, dims, out) else { return };
    let zero = vec![0.0; dims];
    if basis.is_empty() {
        for (k, v) in vectors.iter().enumerate() {
            p.arrow(row, out, &zero, v, Role::Main, TONES[k % 5], &format!("v{}", ['₁', '₂', '₃', '₄', '₅', '₆', '₇', '₈', '₉'].get(k).unwrap_or(&'ₙ')));
        }
        return;
    }
    let corners = |s: &[f64]| -> Vec<V> {
        let c: V = (0..vectors.len()).map(|j| basis.iter().zip(s).map(|(b, s)| b[j] * s).sum()).collect();
        let mut at = zero.clone();
        std::iter::once(zero.clone()).chain(vectors.iter().zip(&c).map(|(v, c)| { at = add(&at, v, *c); at.clone() })).collect()
    };
    // 折れ線が枠に収まる目盛り
    let far = (0..basis.len()).map(|i| { let mut s = vec![0.0; basis.len()]; s[i] = 1.0; corners(&s).iter().map(|v| size(v)).fold(0.0f64, f64::max) }).fold(0.0f64, f64::max).max(1e-9);
    let unit = 0.55 * p.reach / far / (basis.len() as f64).sqrt();
    // 係数の棒: 下に横に並べる。つまみの位置が係数
    let bar = 0.7 * p.reach;
    let height = |i: usize| -(0.98 + 0.11 * i as f64) * p.reach;
    let s: Vec<f64> = (0..basis.len())
        .map(|i| {
            let key = format!("rel{i}");
            let x = row.settings.number(&key, if i == 0 { 0.8 * bar } else { 0.5 * bar }).clamp(-bar, bar);
            let y = height(i);
            let place = |x: f64| if dims == 3 && !row.flat { row.place(&[x, 0.0, y]) } else { row.place(&[x, y, 0.0]) };
            out.line(Layer::new(Role::Faint, &[place(-bar), place(bar)]));
            out.handles.push(InputPoint { at: place(x), write: [Write::Setting(key), Write::None, Write::None], within: Some([-bar, bar]) });
            out.labels.push(Label { at: place(-1.12 * bar), text: ["s", "t", "u", "w"].get(i).unwrap_or(&"c").to_string(), role: Role::Aux });
            x / bar
        })
        .collect();
    let scaled = |s: &[f64]| corners(&s.iter().map(|x| x * unit).collect::<Vec<_>>());
    let now = scaled(&s);
    for (k, w) in now.windows(2).enumerate() {
        out.arrows.push(crate::scene::Arrow { role: Role::Main, tone: TONES[k % 5], from: p.at(row, &w[0]), to: p.at(row, &w[1]), tag: format!("c{0}v{0}", ['₁', '₂', '₃', '₄', '₅', '₆', '₇', '₈', '₉'].get(k).unwrap_or(&'ₙ')) });
    }
    out.point(Layer::new(Role::Result, &[p.at(row, &zero)]).named("始めと終わり（和は 0）"));
    // ▶: 係数を 1 周させる
    const FRAMES: usize = 72;
    let data: Vec<f64> = (0..=FRAMES)
        .flat_map(|f| {
            let a = std::f64::consts::TAU * f as f64 / FRAMES as f64;
            let v: Vec<f64> = s.iter().enumerate().map(|(i, x)| if i == 0 { x * a.cos() } else { x * (a * (i as f64 + 1.0)).cos() }).collect();
            scaled(&v).windows(2).flat_map(|w| [p.at(row, &w[0]), p.at(row, &w[1])]).flatten().collect::<Vec<f64>>()
        })
        .collect();
    out.frames = Some(Frames {
        name: "係数を動かす".into(),
        times: (0..=FRAMES).map(|k| k as f64).collect(),
        at: 0,
        tracks: vec![Track { target: Target::Arrows, part: Part::All, data }],
        texts: (0..=FRAMES).map(|_| "係数を動かしても、つないだ矢印は 0 に戻る".into()).collect(),
    });
}
