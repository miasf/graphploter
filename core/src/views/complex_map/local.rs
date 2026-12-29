//! 1 点のまわりの写し方: 微分の 2 つの成分 $f_z,f_{\bar z}$ と、方向ごとの微分。
//!
//! - $f(z_0+he^{i\theta})\approx f(z_0)+h\bigl(f_ze^{i\theta}+f_{\bar z}e^{-i\theta}\bigr)$。右辺は楕円で、長い半径 $h(|f_z|+|f_{\bar z}|)$・短い半径
//!   $h\bigl||f_z|-|f_{\bar z}|\bigr|$。$|f_z|<|f_{\bar z}|$ なら向きが裏返る
//! - $f_z,f_{\bar z}$ は $DF$ の成分から定義の式のとおりに。式の微分が値を持たない点（$|z|^2$ を $|z|\cdot|z|$ と微分した 0 など）と、値は出ても微分できない点
//!   （$|\operatorname{Re}z|$ の 0）があるので、いつも差分で確かめる（[`slope`]）
//! - 矢印の向き $\theta$ は ▶ のコマ。押しても、⚙ の値を変えても、説明の行の数は変わらない

use super::super::image_pane::{Bend, PlaneMap};
use super::super::map_checks::{ratio, wirtinger, Ratio};
use super::{complex, figure, grips, knobs, put, put_all, round, setting, width, Plane, Row, P};
use crate::scene::{Arrow, Follow, Frames, InputPoint, Label, Layer, MiniSeries, Part, Role, Scene, Series, Target, Track};
use std::f64::consts::TAU;

/// 説明の行の数
pub const NOTES: usize = 5;
/// 円を分ける数
const TURN: usize = 180;
/// ▶ のコマの数（5 度ごと）
const FRAMES: usize = 72;
/// 差分で確かめる向きの数
const AROUND: usize = 24;
/// 矢印のほかの、像の側の色
const FROM_TONE: u8 = 2;

fn add(a: P, b: P) -> P {
    [a[0] + b[0], a[1] + b[1]]
}

fn sub(a: P, b: P) -> P {
    [a[0] - b[0], a[1] - b[1]]
}

fn scale(a: P, k: f64) -> P {
    [k * a[0], k * a[1]]
}

fn mul(a: P, b: P) -> P {
    [a[0] * b[0] - a[1] * b[1], a[0] * b[1] + a[1] * b[0]]
}

fn size(a: P) -> f64 {
    a[0].hypot(a[1])
}

fn unit(t: f64) -> P {
    [t.cos(), t.sin()]
}

/// 点での微分の様子
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Slope {
    /// $f_z,f_{\bar z}$
    Known(P, P),
    /// 実数の写像としても微分できない（方向ごとの極限が $f_ze^{i\theta}+f_{\bar z}e^{-i\theta}$ の形にならない）
    None,
    /// 値が跳んでいる
    Jump,
    /// 差分の縮み方から決められない
    Unknown,
}

/// 刻み h の差分 $\frac{f(z_0+he^{i\theta})-f(z_0)}h$ を、向きごとに
fn quotients(map: &PlaneMap, z: P, f: P, h: f64, turns: &[f64]) -> Vec<P> {
    let at: Vec<P> = turns.iter().map(|t| add(z, scale(unit(*t), h))).collect();
    // 丸めた後の本当の刻みで割る
    map.at(&at).into_iter().zip(&at).map(|(w, q)| scale(sub(w, f), 1.0 / size(sub(*q, z)))).collect()
}

fn velocity(a: P, b: P, t: f64) -> P {
    add(mul(a, unit(t)), mul(b, unit(-t)))
}

pub fn slope(map: &PlaneMap, z: P, f: P) -> Slope {
    let turns: Vec<f64> = (0..AROUND).map(|k| TAU * (k as f64 + 0.37) / AROUND as f64).collect();
    let far = size(z).max(1.0);
    let steps = [1e-2, 1e-3, 1e-4].map(|h| h * far);
    let list: Vec<Vec<P>> = steps.iter().map(|h| quotients(map, z, f, *h, &turns)).collect();
    let last = &list[2];
    if last.iter().any(|v| !(v[0].is_finite() && v[1].is_finite())) {
        return Slope::Unknown;
    }
    let mean = |of: &dyn Fn(usize) -> P| scale((0..AROUND).map(of).fold([0.0; 2], add), 1.0 / AROUND as f64);
    let own = map.bend(&[z])[0];
    let (a, b) = if own.finite() {
        wirtinger(&own)
    } else {
        // 差分を、向きの波に分けて読む
        (mean(&|k| mul(last[k], unit(-turns[k]))), mean(&|k| mul(last[k], unit(turns[k]))))
    };
    let gap = |list: &[P], a: P, b: P| list.iter().zip(&turns).map(|(v, t)| size(sub(*v, velocity(a, b, *t)))).fold(0.0, f64::max);
    let top = list.iter().flatten().map(|v| size(*v)).filter(|v| v.is_finite()).fold(0.0, f64::max);
    let noise = 1e-6 * top + 1e-15 * size(f) / steps[2];
    let (first, end) = (gap(&list[0], a, b), gap(last, a, b));
    let known = |a: P, b: P| {
        // 差分で読んだ成分の、丸めの分を 0 に
        let clean = |v: P| v.map(|x| if x.abs() <= if own.finite() { 4e-15 * size(a).max(size(b)) } else { noise } { 0.0 } else { x });
        Slope::Known(clean(a), clean(b))
    };
    if end <= noise || end <= 0.4 * first {
        return known(a, b);
    }
    // 式の微分が違っている所: 差分の側の形でも確かめる
    if own.finite() {
        let (p, q) = (mean(&|k| mul(last[k], unit(-turns[k]))), mean(&|k| mul(last[k], unit(turns[k]))));
        let (first, end) = (gap(&list[0], p, q), gap(last, p, q));
        if end <= noise || end <= 0.1 * first {
            return Slope::Known(p, q);
        }
    }
    let moved = |k: usize| list[k].iter().map(|v| size(*v)).fold(0.0, f64::max) * steps[k];
    if moved(2) > 0.5 * moved(1) && moved(2) > 1e-9 * far {
        Slope::Jump
    } else if end >= 0.9 * first || end >= 0.9 * gap(&list[1], a, b) {
        Slope::None
    } else {
        Slope::Unknown
    }
}

/// 度の、いちばん近いコマに今の向きを入れた並びと、その番号
fn turns(now: f64) -> (Vec<f64>, usize) {
    let each = 360.0 / FRAMES as f64;
    let at = (now / each).round() as usize % FRAMES;
    let mut list: Vec<f64> = (0..FRAMES).map(|k| each * k as f64).collect();
    list[at] = if at == 0 && now > 180.0 { now - 360.0 } else { now };
    (list, at)
}

/// 差の縮み方の文
fn shrinking(gaps: [f64; 3], h: f64, top: f64) -> String {
    let steps = [h, h / 2.0, h / 4.0];
    if gaps.iter().any(|g| !g.is_finite()) {
        return "差分との差: 円の上に値の無い所があるので、出せません".into();
    }
    if gaps.iter().all(|g| *g <= 1e-9 * top.max(1e-300)) {
        return format!("差分 (f(z₀+he^iθ) − f(z₀))/h との差: h = {}・{}・{} のどれでも ≈ 0", figure(steps[0], 0.0), figure(steps[1], 0.0), figure(steps[2], 0.0));
    }
    let list: Vec<String> = steps.iter().zip(gaps).map(|(h, g)| format!("h = {} で {}", figure(*h, 0.0), figure(g, 0.0))).collect();
    let rate = gaps[2] / gaps[1];
    let how = if (rate - 0.5).abs() < 0.06 {
        "h を半分にすると半分（h に比例）".to_string()
    } else if (rate - 0.25).abs() < 0.04 {
        "h を半分にすると 1/4（h² に比例）".into()
    } else {
        format!("h を半分にすると {} 倍", figure(rate, 0.0))
    };
    format!("差分 (f(z₀+he^iθ) − f(z₀))/h との差の最大 ≈ {}。{how}", list.join("、"))
}

pub fn scene(row: &Row, map: &PlaneMap) -> Result<Scene, String> {
    let v = row.view;
    // 見る点の既定は、よく知られた例の特別な点（0・±1）を避けた所。見えていなければ、範囲の真ん中
    let inside = |p: P| v[0] < p[0] && p[0] < v[1] && v[2] < p[1] && p[1] < v[3];
    let home = [[1.0, 0.5], [0.5 * (v[0] + v[1]), 0.5 * (v[2] + v[3])]].into_iter().find(|p| inside(*p)).unwrap_or([1.0, 0.5]);
    let z = [setting(row, "cmx", home[0]), setting(row, "cmy", home[1])];
    let h = setting(row, "cmh", round(0.05 * width(row)));
    if !(h > 0.0) {
        return Err("円の半径 h は、正の数にしてください".into());
    }
    let (angles, start) = turns(setting(row, "cmt", 45.0).rem_euclid(360.0));
    let f = map.at(&[z])[0];
    let mut s = Scene::new(format!("微分の 2 つの成分（{} の、点 z₀ = {} のまわり）", map.label, complex(z)));

    s.knobs = knobs(&[("cmx", z[0]), ("cmy", z[1]), ("cmh", h), ("cmt", angles[start].rem_euclid(360.0))]);

    let circle: Vec<f64> = (0..=TURN).map(|k| TAU * k as f64 / TURN as f64).collect();
    let hue: Vec<f32> = circle.iter().map(|t| t.to_degrees() as f32).collect();
    let around = |r: f64| circle.iter().map(|t| add(z, scale(unit(*t), r))).collect::<Vec<P>>();
    let ring = around(h);
    let colored = |list: &[P], plane: Plane, name: &str| {
        let mut l = Layer::new(Role::Main, &put_all(row, plane, list)).colored(hue.clone(), crate::scene::Palette::Value).named(name);
        l.range = Some((0.0, 360.0));
        l
    };
    s.line(colored(&ring, Plane::From, "z₀ のまわりの円（色は向き θ）"));
    s.point(Layer::new(Role::Main, &put_all(row, Plane::From, &[z])).tone(FROM_TONE));
    s.labels.push(Label { at: put(row, Plane::From, z), text: "z₀".into(), role: Role::Main });
    let write = grips(row, Plane::From, ["cmx", "cmy"]);
    if write.iter().any(|w| *w != crate::scene::Write::None) {
        s.handles.push(InputPoint { at: put(row, Plane::From, z), write, within: None });
    }
    if !(f[0].is_finite() && f[1].is_finite()) {
        s.notes = vec![
            format!("点 z₀ = {} で f に値がありません", complex(z)),
            "f_z・f_z̄: ありません".into(),
            "比 |f_z̄/f_z|: ありません".into(),
            "方向ごとの微分: ありません".into(),
            "差分: ありません".into(),
        ];
        return Ok(s);
    }
    let kind = slope(map, z, f);
    let known = if let Slope::Known(a, b) = kind { Some((a, b)) } else { None };
    s.point(Layer::new(Role::Result, &put_all(row, Plane::To, &[f])));
    s.labels.push(Label { at: put(row, Plane::To, f), text: "f(z₀)".into(), role: Role::Result });
    s.line(Layer::new(Role::Aux, &put_all(row, Plane::To, &map.at(&ring))).tone(1).named("円の本当の像"));
    if let Some((a, b)) = known {
        let ellipse: Vec<P> = circle.iter().map(|t| add(f, scale(velocity(a, b, *t), h))).collect();
        s.line(colored(&ellipse, Plane::To, "1 次の近似の像（楕円）"));
        // 長い軸の向き: 2 つの矢印がそろう θ = (arg f_z̄ − arg f_z)/2
        if size(a) > 0.0 && size(b) > 0.0 {
            let long = 0.5 * (b[1].atan2(b[0]) - a[1].atan2(a[0]));
            let axes: Vec<P> = [long, long + TAU / 4.0].into_iter().flat_map(|t| [f, add(f, scale(velocity(a, b, t), h)), [f64::NAN; 2]]).collect();
            s.line(Layer::new(Role::Aux, &put_all(row, Plane::To, &axes)).tone(3).named("長い半径・短い半径"));
        }
    }

    // ▶: 矢印の向き θ
    let radians: Vec<f64> = angles.iter().map(|t| t.to_radians()).collect();
    let quotient = quotients(map, z, f, h, &radians);
    let speed: Vec<P> = radians.iter().map(|t| known.map_or([f64::NAN; 2], |(a, b)| velocity(a, b, *t))).collect();
    let mut arrows = vec![(Plane::From, Role::Main, FROM_TONE, "θ")];
    if known.is_some() {
        arrows.push((Plane::To, Role::Aux, 4, "f_z"));
        arrows.push((Plane::To, Role::Aux, 5, "f_z̄"));
        arrows.push((Plane::To, Role::Result, 0, "速度"));
    }
    // 差分の先は、本当の像の線の上（速度の先と近いので、札は付けない）
    arrows.push((Plane::To, Role::Main, 1, ""));
    let ends = |k: usize| -> Vec<(P, P)> {
        let t = radians[k];
        let mut out = vec![(z, add(z, scale(unit(t), h)))];
        if let Some((a, _)) = known {
            let half = add(f, scale(mul(a, unit(t)), h));
            let tip = add(f, scale(speed[k], h));
            out.extend([(f, half), (half, tip), (f, tip)]);
        }
        // 値の無い向きでは、長さ 0 の矢印
        let to = add(f, scale(quotient[k], h));
        out.push((f, if to[0].is_finite() && to[1].is_finite() { to } else { f }));
        out
    };
    let mut data = Vec::new();
    for k in 0..FRAMES {
        for ((from, to), a) in ends(k).into_iter().zip(&arrows) {
            data.extend(put(row, a.0, from));
            data.extend(put(row, a.0, to));
        }
    }
    for ((from, to), (plane, role, tone, tag)) in ends(start).into_iter().zip(&arrows) {
        s.arrows.push(Arrow { role: *role, tone: *tone, from: put(row, *plane, from), to: put(row, *plane, to), tag: tag.to_string() });
    }
    let word = |v: P| if v[0].is_finite() && v[1].is_finite() { complex(v) } else { "なし".into() };
    let texts = (0..FRAMES)
        .map(|k| {
            let head = format!("θ = {}°: ", figure(angles[k], 1e-9));
            let q = format!("差分 ≈ {}", word(quotient[k]));
            match known {
                Some(_) => format!("{head}速度 ≈ {}（長さ {}）・{q}（h = {}）", word(speed[k]), figure(size(speed[k]), 1e-12), figure(h, 0.0)),
                None => format!("{head}{q}（h = {}）", figure(h, 0.0)),
            }
        })
        .collect();
    s.frames = Some(Frames { name: "θ".into(), times: angles.clone(), at: start, tracks: vec![Track { target: Target::Arrows, part: Part::All, data }], texts });

    // 向きごとの長さのグラフ（同じ長さなら水平の線。丸めの差で波に見えないように、桁をそろえる）
    let top = known.map_or(0.0, |(a, b)| size(a) + size(b)).max(quotient.iter().map(|v| size(*v)).filter(|v| v.is_finite()).fold(0.0, f64::max));
    let tidy = |v: f64| if top > 0.0 { (v / top * 1e9).round() / 1e9 * top } else { v };
    let xs: Vec<f64> = (0..=FRAMES).map(|k| 360.0 * k as f64 / FRAMES as f64).collect();
    let rad: Vec<f64> = xs.iter().map(|t| t.to_radians()).collect();
    let mut series = vec![Series { name: "差分の長さ".into(), ys: quotients(map, z, f, h, &rad).iter().map(|v| tidy(size(*v))).collect() }];
    if let Some((a, b)) = known {
        series.insert(0, Series { name: "速度の長さ".into(), ys: rad.iter().map(|t| tidy(size(velocity(a, b, *t)))).collect() });
    }
    s.graphs.push(MiniSeries { title: "向き θ ごとの、像の速さ".into(), xs, series, log: [false; 2], follow: Follow::Frames });

    s.notes = notes(map, z, f, h, kind);
    debug_assert_eq!(s.notes.len(), NOTES);
    Ok(s)
}

fn notes(map: &PlaneMap, z: P, f: P, h: f64, kind: Slope) -> Vec<String> {
    let head = format!("f(z₀) ≈ {}", complex(f));
    let Slope::Known(a, b) = kind else {
        let why = match kind {
            Slope::Jump => "値が跳んでいるので、微分できません（数値で見た）",
            Slope::None => "向きごとの差分が f_z e^iθ + f_z̄ e^−iθ の形に近づかないので、実数の写像としても微分できません（数値で見た）",
            _ => "差分の縮み方からは、微分できるかを決められません",
        };
        return vec![head, format!("f_z・f_z̄: {why}"), "比 |f_z̄/f_z|: ありません".into(), "向き: ありません".into(), "差分: 図の矢印と下の文で、向きごとの値を見られます".into()];
    };
    let (p, q) = (size(a), size(b));
    // DF に直して、今ある比の決め方（0/0 と ∞ を分ける）を使う
    let bend = Bend([[a[0] + b[0], b[1] - a[1]], [a[1] + b[1], a[0] - b[0]]]);
    let share = match ratio(&bend, 0.0) {
        Ratio::Infinite => "比 |f_z̄/f_z| = ∞（分母 f_z だけが 0）".to_string(),
        Ratio::Undefined => "比 |f_z̄/f_z| は決まりません（f_z も f_z̄ も 0 で、0/0）".into(),
        Ratio::Value(v) => format!("比 |f_z̄/f_z| ≈ {}", figure(v, 0.0)),
    };
    let top = p.max(q);
    let (long, short) = (p + q, (p - q).abs());
    let level = short <= 4e-15 * top;
    let side = if top == 0.0 {
        "円は 1 点につぶれます（1 次の項が無い。形は 2 次の項で決まる）"
    } else if level {
        "円は線分につぶれます（向きは決まらない）"
    } else if p > q {
        "向きは保ちます"
    } else {
        "向きは裏返ります"
    };
    let axes = format!("長い半径 |f_z| + |f_z̄| ≈ {}・短い半径 ||f_z| − |f_z̄|| ≈ {}。{side}", figure(long, 0.0), figure(short, 4e-15 * top));
    let even = if top == 0.0 {
        "どの向きの速度も 0 です（z₀ で複素微分でき、f′(z₀) = 0）".to_string()
    } else if q <= 4e-15 * top {
        "f_z̄ = 0 なので、z₀ で複素微分できます。どの向きの速度も長さは同じで、向きだけ θ と一緒に回ります（正則かは、近くの点でも f_z̄ = 0 かで決まる）".into()
    } else if p <= 4e-15 * top {
        "f_z = 0 なので、どの向きの速度も長さは同じですが、θ と逆に回ります。複素微分はできません".into()
    } else {
        format!("速度の長さは向きで {}〜{} と変わるので、複素微分はできません", figure(short, 4e-15 * top), figure(long, 0.0))
    };
    let turns: Vec<f64> = (0..AROUND * 3).map(|k| TAU * k as f64 / (AROUND * 3) as f64).collect();
    let gap = |h: f64| quotients(map, z, f, h, &turns).iter().zip(&turns).map(|(v, t)| size(sub(*v, velocity(a, b, *t)))).fold(0.0, |m: f64, v| if v.is_nan() { f64::NAN } else { m.max(v) });
    vec![
        format!("{head}・f_z ≈ {}・f_z̄ ≈ {}", complex(a), complex(b)),
        axes,
        share,
        even,
        shrinking([gap(h), gap(h / 2.0), gap(h / 4.0)], h, top.max(size(f))),
    ]
}
