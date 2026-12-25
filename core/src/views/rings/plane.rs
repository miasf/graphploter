//! 平面に描く図: 2 次の体の元と共役・$\mathbb Z^2/A\mathbb Z^2$ の基本の領域・体を変えた根の集合。

use super::super::Row;
use crate::rings::grid::Grid;
use crate::rings::ring::field_name;
use crate::rings::roots::Roots;
use crate::scene::{Arrow, Frames, InputPoint, Label, Layer, Part, Role, Scene, Target, Track, Write, BREAK, P3};

/// 描く整数の点の数の上限
const POINTS: usize = 6000;

/// $a+b\sqrt d$ を点 $(a,b)$ に。共役は横の軸で折り返した点で、2 つとも同じノルムの曲線 $x^2-dy^2=N$ の上
pub(super) fn conjugate(row: &Row, d: i128, a: f64, b: f64, names: &[String; 2], out: &mut Scene) {
    let d = d as f64;
    let n = a * a - d * b * b;
    let [x0, x1, y0, y1, ..] = row.view;
    let at = |x: f64, y: f64| row.place(&[x, y]);
    let mut curve: Vec<P3> = Vec::new();
    if d < 0.0 {
        let (p, q) = (n.max(0.0).sqrt(), (n.max(0.0) / -d).sqrt());
        curve.extend((0..=240).map(|k| { let t = std::f64::consts::TAU * f64::from(k) / 240.0; at(p * t.cos(), q * t.sin()) }));
    } else {
        for s in [-1.0, 1.0] {
            // 枝が横に開くか、縦に開くか
            if n >= 0.0 {
                curve.extend((0..=300).map(|k| y0 + (y1 - y0) * f64::from(k) / 300.0).map(|y| at(s * (n + d * y * y).sqrt(), y)));
            } else {
                curve.extend((0..=300).map(|k| x0 + (x1 - x0) * f64::from(k) / 300.0).map(|x| at(x, s * ((x * x - n) / d).sqrt())));
            }
            curve.push(BREAK);
        }
    }
    out.line(Layer::new(Role::Aux, &curve).tone(3).named("ノルムが同じ所"));
    if b != 0.0 {
        out.line(Layer::new(Role::Faint, &[at(a, b), at(a, -b)]));
        out.point(Layer::new(Role::Main, &[at(a, -b)]).tone(1).named(&names[1]));
    }
    out.point(Layer::new(Role::Result, &[at(a, b)]).named(&names[0]));
    let lift = 0.035 * (y1 - y0);
    let (up, down) = if b >= 0.0 { (b + lift, -b - lift) } else { (b - lift, -b + lift) };
    out.labels.push(Label { at: at(a, up), text: names[0].clone(), role: Role::Main });
    if b != 0.0 {
        out.labels.push(Label { at: at(a, down), text: names[1].clone(), role: Role::Aux });
    }
    out.note("横が a、縦が b。共役は上下の折り返しで、同じノルムの曲線の上にあります");
}

/// 基本の領域と、つかめる点 v
pub(super) fn grid(row: &Row, g: &Grid, out: &mut Scene) {
    let [[a, b], [c, d]] = g.m.map(|r| r.map(|v| v as f64));
    let at = |x: f64, y: f64| row.place(&[x, y]);
    let [x0, x1, y0, y1, ..] = row.view;
    let (cols, rows) = (x0.ceil() as i128..=x1.floor() as i128, y0.ceil() as i128..=y1.floor() as i128);
    let count = (x1 - x0).max(0.0) * (y1 - y0).max(0.0);
    let zero = g.det() == 0;
    if !zero {
        let corner = [at(0.0, 0.0), at(a, c), at(a + b, c + d), at(b, d)];
        out.fill(Layer::new(Role::Main, &[corner[0], corner[1], corner[2], corner[0], corner[2], corner[3]]).tone(0).named("基本の領域"));
        out.line(Layer::new(Role::Aux, &[corner[0], corner[1], corner[2], corner[3], corner[0]]));
    }
    for (x, y, tag) in [(a, c, "Ae₁"), (b, d, "Ae₂")] {
        if (x, y) != (0.0, 0.0) {
            out.arrows.push(Arrow { role: Role::Main, tone: 2, from: at(0.0, 0.0), to: at(x, y), tag: tag.into() });
        }
    }
    if count as usize > POINTS {
        out.note("拡大すると、整数の点が出ます");
        return;
    }
    if zero {
        let all: Vec<P3> = cols.flat_map(|x| rows.clone().map(move |y| (x, y))).map(|(x, y)| at(x as f64, y as f64)).collect();
        out.point(Layer::new(Role::Faint, &all));
        return;
    }
    // つかめる点 v（整数の点に止まる）と、同じ類の点
    let v = [row.settings.number("v0", 3.0).round(), row.settings.number("v1", 4.0).round()];
    let home = g.reduced(v[0] as i128, v[1] as i128);
    let (mut same, mut inside, mut rest) = (Vec::new(), Vec::new(), Vec::new());
    for x in cols {
        for y in rows.clone() {
            let r = g.reduced(x, y);
            let p = at(x as f64, y as f64);
            if r == home { &mut same } else if r == [x, y] { &mut inside } else { &mut rest }.push(p);
        }
    }
    out.point(Layer::new(Role::Faint, &rest));
    if !inside.is_empty() {
        out.point(Layer::new(Role::Main, &inside).tone(0).named("領域の中の代表元"));
    }
    if !same.is_empty() {
        out.point(Layer::new(Role::Main, &same).tone(1).named("v と同じ類の点"));
    }
    let home_at = at(home[0] as f64, home[1] as f64);
    let from = at(v[0], v[1]);
    if from != home_at {
        out.arrows.push(Arrow { role: Role::Result, tone: 1, from, to: home_at, tag: String::new() });
    }
    out.handles.push(InputPoint { at: from, write: [Write::Setting("v0".into()), Write::Setting("v1".into()), Write::None], within: None });
    let n = |v: f64| format!("{v}").replace('-', "−");
    out.note(format!("つかめる点 v = ({}, {}) は、領域の中の ({}, {}) と同じ類", n(v[0]), n(v[1]), n(home[0] as f64), n(home[1] as f64)));
}

/// 4 つの枠（ℚ・ℝ・ℂ・𝔽ₚ）に、同じ式の根を並べる
pub(super) fn roots(row: &Row, r: &Roots, out: &mut Scene) {
    const HALF: f64 = 3.6;
    let middle = [[-4.5, 4.4], [4.5, 4.4], [-4.5, -4.8], [4.5, -4.8]];
    let at = |k: usize, x: f64, y: f64| row.place(&[middle[k][0] + x, middle[k][1] + y]);
    let far = r.complex.iter().map(|z| z[0].abs().max(z[1].abs())).fold(0.0, f64::max);
    let scale = if far > 0.0 { 2.6 / far } else { 1.0 };
    let chosen = ['ℚ', 'ℝ', 'ℂ', 'F'].iter().position(|c| *c == r.field).unwrap_or(0);
    let frame = |k: usize| [at(k, -HALF, -HALF), at(k, HALF, -HALF), at(k, HALF, HALF), at(k, -HALF, HALF), at(k, -HALF, -HALF), BREAK];
    out.line(Layer::new(Role::Faint, &(0..4).filter(|k| *k != chosen).flat_map(frame).collect::<Vec<P3>>()));
    out.line(Layer::new(Role::Result, &frame(chosen)).named("書いた体"));
    // 軸（ℚ と ℝ は横の線、ℂ は 2 本）
    let across = |k: usize| [at(k, -HALF, 0.0), at(k, HALF, 0.0), BREAK];
    out.line(Layer::new(Role::Aux, &[across(0), across(1), across(2), [at(2, 0.0, -HALF), at(2, 0.0, HALF), BREAK]].concat()));
    let sets: [Vec<[f64; 2]>; 3] = [r.rational.iter().map(|q| [q.f(), 0.0]).collect(), r.real.iter().map(|x| [*x, 0.0]).collect(), r.complex.clone()];
    for (k, name) in ["ℚ", "ℝ", "ℂ"].iter().enumerate() {
        out.labels.push(Label { at: at(k, 0.0, HALF + 0.55), text: format!("{name}: {} 個", sets[k].len()), role: Role::Main });
        // 0 の印
        out.point(Layer::new(Role::Faint, &[at(k, 0.0, 0.0)]).named("0"));
        if !sets[k].is_empty() {
            let pts: Vec<P3> = sets[k].iter().map(|z| at(k, z[0] * scale, z[1] * scale)).collect();
            out.point(Layer::new(Role::Main, &pts).tone(1).named("根"));
        }
    }
    // 𝔽ₚ: p 個の点の円。▶ で p を変える
    out.labels.push(Label { at: at(3, 0.0, HALF + 0.55), text: format!("{}: {} 個", field_name(r.p), r.modulo(r.p).len()), role: Role::Main });
    let on = |x: u64, p: u64| { let t = std::f64::consts::FRAC_PI_2 - std::f64::consts::TAU * x as f64 / p as f64; at(3, 2.7 * t.cos(), 2.7 * t.sin()) };
    if r.p > 400 {
        return;
    }
    let mut primes = Roots::primes();
    if !primes.contains(&r.p) {
        primes = vec![r.p];
    }
    let now = primes.iter().position(|p| *p == r.p).unwrap_or(0);
    let (mut dots, mut hits) = (Vec::new(), Vec::new());
    let (mut dot_spans, mut hit_spans, mut texts) = (Vec::new(), Vec::new(), Vec::new());
    for p in &primes {
        let v = r.modulo(*p);
        dot_spans.extend([dots.len() as f64, *p as f64]);
        hit_spans.extend([hits.len() as f64, v.len() as f64]);
        dots.extend((0..*p).map(|x| on(x, *p)));
        hits.extend(v.iter().map(|x| on(*x, *p)));
        let list = if v.is_empty() { "∅".to_string() } else { format!("{{{}}}", v.iter().map(u64::to_string).collect::<Vec<_>>().join(", ")) };
        texts.push(format!("{} では {list}（{} 個）", field_name(*p), v.len()));
    }
    let many = primes.len() > 1;
    let mut tracks = Vec::new();
    let k = out.point(Layer::new(Role::Faint, &dots));
    tracks.push(Track { target: Target::Points(k), part: Part::Shown, data: dot_spans });
    if !hits.is_empty() {
        let k = out.point(Layer::new(Role::Main, &hits).tone(1).named("根"));
        tracks.push(Track { target: Target::Points(k), part: Part::Shown, data: hit_spans });
    }
    if many {
        out.frames = Some(Frames { name: "p".into(), times: primes.iter().map(|p| *p as f64).collect(), at: now, tracks, texts });
    }
}
