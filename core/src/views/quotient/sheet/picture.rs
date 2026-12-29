//! 商の行の図: 有限の写像の矢印・円からの写像のグラフ・トーラスの上の関数の面・円の上の点・球面の点

use super::super::{float, Axis, Quot};
use super::map::{Checked, MapText};
use super::space::{Flat, Kind};
use crate::scene::{Label, Layer, Palette, Role, Scene, BREAK, P3};
use crate::views::Row;
use std::f64::consts::{PI, TAU};

/// 字を書く点の数・矢印を引く元の数の上限
const LETTERED: usize = 40;
const DRAWN: usize = 400;

fn label(row: &Row, s: &mut Scene, at: [f64; 2], text: &str, role: Role) {
    s.labels.push(Label { at: row.place(&at), text: text.into(), role });
}

/// 写像の図
pub(super) fn map(row: &Row, m: &MapText, c: &Checked, s: &mut Scene) {
    if let Some(t) = &c.table {
        let n = t.from.len();
        if n > DRAWN || t.to.len() > DRAWN {
            s.note(format!("元が {n} 個あるので、矢印の図は出していません"));
            return;
        }
        let high = |k: usize, n: usize| 4.0 * (1.0 - 2.0 * (k as f64 + 0.5) / n as f64);
        let (l, r) = (-2.5, 2.5);
        for (k, v) in t.image.iter().enumerate() {
            let join = [row.place(&[l, high(k, n)]), row.place(&[r, high(*v, t.to.len())])];
            s.line(Layer::new(Role::Aux, &join).tone((*v % 8) as u8));
        }
        let column = |x: f64, n: usize| (0..n).map(|k| row.place(&[x, high(k, n)])).collect::<Vec<P3>>();
        s.point(Layer::new(Role::Main, &column(l, n)));
        s.point(Layer::new(Role::Result, &column(r, t.to.len())));
        if n <= LETTERED && t.to.len() <= LETTERED {
            t.from.iter().enumerate().for_each(|(k, x)| label(row, s, [l - 0.6, high(k, n)], x, Role::Main));
            t.to.iter().enumerate().for_each(|(k, x)| label(row, s, [r + 0.25, high(k, t.to.len())], x, Role::Result));
        }
        s.note(format!("左が {} の元、右が {} の元。線が値を表します", m.from.label(), m.to.label()));
        return;
    }
    let (Ok(Some(f)), Ok(to)) = (Flat::new(row, &m.from), Flat::new(row, &m.to)) else { return };
    if !f.axes.iter().all(|a| *a == Axis::Real) || matches!(m.to.kind, Kind::Circle) {
        return;
    }
    let Some(t) = to.filter(|t| t.axes == [Axis::Real]) else { return };
    let vars: Vec<&str> = m.vars.iter().map(String::as_str).collect();
    let Ok(program) = row.program(&m.body, &vars) else { return };
    let [program] = program.as_slice() else { return };
    let high = t.quot.as_ref().map(|q| float(&q.basis[0][0]));
    let level = |z: num_complex::Complex64| if z.im.abs() < 1e-9 { high.map_or(z.re, |l| z.re.rem_euclid(l)) } else { f64::NAN };
    let near = f.quot.as_ref().map(|q: &Quot| q.near.clone()).unwrap_or_default();
    if f.axes.len() == 1 {
        let (a, b) = near.first().map_or((row.view[0], row.view[1]), |l| (0.0, l[0]));
        let n = 1200;
        let xs: Vec<f64> = (0..=n).map(|k| a + (b - a) * f64::from(k) / f64::from(n)).collect();
        let mut out = vec![num_complex::Complex64::new(0.0, 0.0); xs.len()];
        program.eval_batch(&[&xs], &mut out);
        let mut line: Vec<P3> = Vec::new();
        let mut before = f64::NAN;
        for (x, z) in xs.iter().zip(&out) {
            let y = level(*z);
            if !y.is_finite() || high.is_some_and(|l| (y - before).abs() > 0.5 * l) {
                line.push(BREAK);
            }
            if y.is_finite() {
                line.push(row.place(&[*x, y]));
            }
            before = y;
        }
        s.line(Layer::new(Role::Main, &line));
        if let Some(l) = high {
            let frame = [[a, 0.0], [b, 0.0], [b, l], [a, l], [a, 0.0]].map(|p| row.place(&p));
            s.line(Layer::new(Role::Aux, &frame));
            s.note(format!("横が {} の代表、縦が値の代表（どちらも 0 以上 1 周期未満）。上の辺と下の辺は同じ点です", m.from.label()));
        }
        return;
    }
    let ([p, q], 2) = (near.as_slice(), vars.len()) else { return };
    // トーラスの上の関数: 基本の平行四辺形の上の面
    let n = 48usize;
    let spot = |i: usize, j: usize| {
        let (u, v) = (i as f64 / n as f64, j as f64 / n as f64);
        [u * p[0] + v * q[0], u * p[1] + v * q[1]]
    };
    let at: Vec<[f64; 2]> = (0..=n).flat_map(|i| (0..=n).map(move |j| (i, j))).map(|(i, j)| spot(i, j)).collect();
    let (xs, ys): (Vec<f64>, Vec<f64>) = at.iter().map(|p| (p[0], p[1])).unzip();
    let mut out = vec![num_complex::Complex64::new(0.0, 0.0); at.len()];
    program.eval_batch(&[&xs, &ys], &mut out);
    let value: Vec<f64> = out.iter().map(|z| level(*z)).collect();
    if value.iter().any(|v| !v.is_finite()) || high.is_some() {
        return;
    }
    let (mut points, mut color) = (Vec::new(), Vec::new());
    for i in 0..n {
        for j in 0..n {
            for (a, b) in [(0, 0), (1, 0), (1, 1), (0, 0), (1, 1), (0, 1)] {
                let k = (i + a) * (n + 1) + j + b;
                points.push(row.place(&[at[k][0], at[k][1], value[k]]));
                color.push(value[k] as f32);
            }
        }
    }
    s.fill(Layer::new(Role::Main, &points).colored(color, Palette::Value));
    let glued = if matches!(c.well, super::map::Truth::Yes) { "向かい合う辺の値が等しいので、貼り合わせても 1 つの関数です" } else { "向かい合う辺で値が違う所があるので、貼り合わせると 1 つの関数になりません" };
    s.note(format!("{} の基本の領域の上の値。{glued}", m.from.label()));
}

/// 円の上の点（周の長さ l の円の、0 以上 l 未満の数）
pub(super) fn circle(row: &Row, s: &mut Scene, l: f64, at: &[f64], texts: &[String]) {
    let r = l / TAU;
    let spot = |x: f64, r: f64| row.place(&[r * (TAU * x / l).cos(), r * (TAU * x / l).sin()]);
    let ring: Vec<P3> = (0..=240).map(|k| spot(l * f64::from(k) / 240.0, r)).collect();
    s.line(Layer::new(Role::Aux, &ring));
    s.point(Layer::new(Role::Main, &at.iter().map(|x| spot(*x, r)).collect::<Vec<_>>()));
    if texts.len() <= LETTERED {
        at.iter().zip(texts).for_each(|(x, t)| s.labels.push(Label { at: spot(*x, 1.25 * r), text: t.clone(), role: Role::Main }));
    }
    super::super::offer_zoom(row, s);
}

/// トーラスの基本の領域の上の点（格子の座標）
pub(super) fn sheet(row: &Row, s: &mut Scene, q: &Quot, at: &[[f64; 2]]) {
    let put = |p: [f64; 2]| {
        let [x, y] = q.plane(p);
        row.place(&[x, y])
    };
    s.line(Layer::new(Role::Aux, &[[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0], [0.0, 0.0]].map(put)));
    s.point(Layer::new(Role::Main, &at.iter().map(|p| put(*p)).collect::<Vec<_>>()));
    super::super::offer_zoom(row, s);
}

/// 球面と、その上の点 [z : w]（z/w = u + iv。w = 0 は北極）
pub(super) fn sphere(row: &Row, s: &mut Scene, points: &[(String, Option<[f64; 2]>)]) {
    if row.flat {
        // 平面の点 z/w
        let shown: Vec<P3> = points.iter().filter_map(|p| p.1).map(|p| row.place(&p)).collect();
        s.point(Layer::new(Role::Result, &shown));
        points.iter().filter_map(|(t, p)| p.map(|p| (t, p))).for_each(|(t, p)| label(row, s, [p[0] + 0.15, p[1] + 0.25], t, Role::Result));
        let unit: Vec<P3> = (0..=120).map(|k| TAU * f64::from(k) / 120.0).map(|t| row.place(&[t.cos(), t.sin()])).collect();
        s.line(Layer::new(Role::Aux, &unit));
        s.note("2D 表示なので、球面の代わりに z/w の平面を出しています（w = 0 の点は無限の遠く）。3D にすると、球面の点が出ます");
        return;
    }
    let place = |lon: f64, lat: f64| row.place(&[lat.cos() * lon.cos(), lat.cos() * lon.sin(), lat.sin()]);
    let mut net: Vec<P3> = Vec::new();
    for k in 0..12 {
        net.extend((0..=48).map(|j| place(TAU * f64::from(k) / 12.0, PI * (f64::from(j) / 48.0 - 0.5))));
        net.push(BREAK);
    }
    for k in 1..6 {
        net.extend((0..=72).map(|j| place(TAU * f64::from(j) / 72.0, PI * (f64::from(k) / 6.0 - 0.5))));
        net.push(BREAK);
    }
    s.line(Layer::new(Role::Aux, &net));
    for (t, p) in points {
        let at = on_sphere(*p);
        s.point(Layer::new(Role::Result, &[row.place(&at)]));
        s.labels.push(Label { at: row.place(&at.map(|x| 1.15 * x)), text: t.clone(), role: Role::Result });
    }
}

/// 複素数 u + iv の、球面の点（無限は北極）
pub(super) fn on_sphere(p: Option<[f64; 2]>) -> [f64; 3] {
    match p {
        None => [0.0, 0.0, 1.0],
        Some([u, v]) => {
            let l = u * u + v * v;
            [2.0 * u / (l + 1.0), 2.0 * v / (l + 1.0), (l - 1.0) / (l + 1.0)]
        }
    }
}
