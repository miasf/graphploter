//! 作用素の行の図。
//!
//! | 行 | 図 | 動かせるもの |
//! |---|---|---|
//! | 数列の作用素 $S$ | 上に数列 a の棒、下に S(a) の棒 | 棒の高さをつかむ。▶ で、項が元の場所から新しい場所へ動く（使われない項は消え、空いた所は 0） |
//! | 決まった数列 | 初めの項の棒と点 | |
//! | 多項式の作用素 | 終わりの無い行列の左上の色のマス目 | |
//!
//! どれも初めの何項かの図で、右の「…」が、その先もあることを表す

use crate::raster::{Raster, RasterKind};
use crate::scene::{CellIndex, CellStyle, Cells, Frames, InputPoint, Label, Layer, Part, Role, Scene, Target, Track, Write, P3};
use crate::views::Row;

use super::Picture;

/// 図の横に並べる項の数
const COLUMNS: usize = 8;
/// 番号ごとの色
const TONES: [u8; 6] = [2, 4, 5, 3, 6, 1];

pub(super) fn picture(row: &Row, p: &Picture, out: &mut Scene) {
    match p {
        Picture::Moves { start, rows, input, names } => moves(row, *start, rows, input, names, out),
        Picture::Terms { start, series } => terms(row, *start, series, out),
        Picture::Table { name, rows, var } => table(row, name, rows, var, out),
    }
}

/// 図を置く枠: 中心と、横・縦の半分の幅
struct Frame {
    cx: f64,
    cy: f64,
    w: f64,
    h: f64,
}

impl Frame {
    fn new(row: &Row) -> Frame {
        let v = row.view;
        let (w, h) = ((v[1] - v[0]) / 2.0, (v[3] - v[2]) / 2.0);
        // 縦に長い画面でも、文字が重ならない比に
        Frame { cx: (v[0] + v[1]) / 2.0, cy: (v[2] + v[3]) / 2.0, w: 0.84 * w, h: 0.72 * h.min(1.1 * w) }
    }

    fn at(&self, row: &Row, x: f64, y: f64) -> P3 {
        row.place(&[self.cx + x * self.w, self.cy + y * self.h, 0.0])
    }
}

/// 棒（長方形 = 三角形 2 つ）
fn bar(f: &Frame, row: &Row, x: f64, half: f64, low: f64, high: f64) -> [P3; 6] {
    let p = |x: f64, y: f64| f.at(row, x, y);
    let (a, b, c, d) = (p(x - half, low), p(x + half, low), p(x + half, high), p(x - half, high));
    [a, b, c, a, c, d]
}

fn low(k: i64) -> String {
    k.to_string().bytes().filter_map(|b| "₀₁₂₃₄₅₆₇₈₉".chars().nth(usize::from(b.wrapping_sub(b'0')))).collect()
}

/// 番号 i（0 から）の列の横の位置（−1〜1）
fn column(i: f64) -> f64 {
    -1.0 + 2.0 * (i + 0.5) / (COLUMNS as f64 + 0.8)
}

fn moves(row: &Row, start: i64, rows: &[Vec<(i64, f64)>], input: &[f64], names: &[String; 2], out: &mut Scene) {
    let f = Frame::new(row);
    let half = 0.32 * 2.0 / (COLUMNS as f64 + 0.8);
    // 上の段の底と、下の段の底。棒は 1 で段の高さ
    const TOP: f64 = 0.2;
    const DOWN: f64 = -0.95;
    const TALL: f64 = 0.8;
    let first = input[0].max(1e-9);
    let a: Vec<f64> = (0..COLUMNS).map(|k| {
        let x = row.settings.number(&format!("seq{k}"), input[k] / first);
        x.clamp(-0.05, 1.0)
    }).collect();
    let column_of = |m: i64| usize::try_from(m - start).ok().filter(|k| *k < COLUMNS);
    let value = |n: usize| -> f64 { rows[n].iter().map(|(m, c)| c * column_of(*m).map_or(0.0, |k| a[k])).sum() };
    // 枠の外の項を使う列は、描かない
    let shown = |n: usize| n < rows.len() && rows[n].iter().all(|(m, _)| column_of(*m).is_some());
    let most = (0..COLUMNS).filter(|n| shown(*n)).flat_map(|n| rows[n].iter().map(|(m, c)| (c * column_of(*m).map_or(0.0, |k| a[k])).abs()).chain([value(n).abs()])).fold(1.0f64, f64::max);
    if most > 1.0 + 1e-9 {
        out.note(format!("下の段の棒は、{} 倍に縮めて描いています", crate::equation::format_number((100.0 / most).round() / 100.0)));
    }
    for y in [TOP, DOWN] {
        out.line(Layer::new(Role::Aux, &[f.at(row, -1.0, y), f.at(row, 1.0, y)]));
        out.labels.push(Label { at: f.at(row, column(COLUMNS as f64 - 0.15), y + 0.1), text: "…".into(), role: Role::Aux });
    }
    out.labels.push(Label { at: f.at(row, -1.02, TOP + TALL + 0.1), text: names[0].clone(), role: Role::Main });
    out.labels.push(Label { at: f.at(row, -1.02, DOWN + TALL + 0.1), text: names[1].clone(), role: Role::Result });
    // 上の段: つかめる棒
    for (k, v) in a.iter().enumerate() {
        let x = column(k as f64);
        out.fill(Layer::new(Role::Faint, &bar(&f, row, x, half, TOP, TOP + TALL * v)).tone(TONES[k % TONES.len()]));
        out.labels.push(Label { at: f.at(row, x, TOP - 0.09), text: format!("a{}", low(start + k as i64)), role: Role::Aux });
        let key = format!("seq{k}");
        out.handles.push(InputPoint { at: f.at(row, x, TOP + TALL * v), write: [Write::None, Write::Share(key, f.cy + f.h * TOP, f.cy + f.h * (TOP + TALL)), Write::None], within: Some([f.cy + f.h * TOP, f.cy + f.h * (TOP + TALL)]) });
    }
    // 動く棒: 元の項 → 使う所（足し算なら、積み上げる）。使われない項は、その場で低くなる
    struct Mover {
        from: (f64, f64, f64),
        to: (f64, f64, f64),
        tone: u8,
    }
    let mut movers: Vec<Mover> = Vec::new();
    let mut used = [false; COLUMNS];
    for n in (0..COLUMNS).filter(|n| shown(*n)) {
        let (mut up, mut under) = (0.0, 0.0);
        for (m, c) in &rows[n] {
            let Some(k) = column_of(*m) else { continue };
            used[k] = true;
            let h = c * a[k] / most;
            let base = if h >= 0.0 { &mut up } else { &mut under };
            movers.push(Mover { from: (column(k as f64), TOP, TOP + TALL * a[k]), to: (column(n as f64), DOWN + TALL * *base, DOWN + TALL * (*base + h)), tone: TONES[k % TONES.len()] });
            *base += h;
        }
        out.labels.push(Label { at: f.at(row, column(n as f64), DOWN - 0.09), text: (start + n as i64).to_string(), role: Role::Aux });
        if rows[n].is_empty() {
            out.point(Layer::new(Role::Result, &[f.at(row, column(n as f64), DOWN)]).named("0"));
            out.labels.push(Label { at: f.at(row, column(n as f64), DOWN + 0.1), text: "0".into(), role: Role::Result });
        }
    }
    let last = (0..COLUMNS).filter(|n| shown(*n)).count();
    let lost: Vec<usize> = (0..COLUMNS).filter(|k| !used[*k] && (*k as i64) < last as i64 - 1).collect();
    for k in &lost {
        let x = column(*k as f64);
        movers.push(Mover { from: (x, TOP, TOP + TALL * a[*k]), to: (x, TOP - 0.25, TOP - 0.25), tone: TONES[k % TONES.len()] });
        out.labels.push(Label { at: f.at(row, x, TOP - 0.22), text: "消える".into(), role: Role::Warn });
    }
    if movers.is_empty() {
        return;
    }
    const FRAMES: usize = 60;
    let ease = |t: f64| t * t * (3.0 - 2.0 * t);
    let at = |m: &Mover, t: f64| {
        let mix = |p: f64, q: f64| p + (q - p) * t;
        bar(&f, row, mix(m.from.0, m.to.0), half * 0.8, mix(m.from.1, m.to.1), mix(m.from.2, m.to.2))
    };
    let mut tracks = Vec::new();
    for m in &movers {
        let k = out.fill(Layer::new(Role::Main, &at(m, 1.0)).tone(m.tone));
        let data = (0..=FRAMES).flat_map(|i| at(m, ease(i as f64 / FRAMES as f64))).flatten().collect();
        tracks.push(Track { target: Target::Fills(k), part: Part::All, data });
    }
    let end = if lost.is_empty() { format!("a の項が、{} の場所へ動いた", names[1]) } else { format!("a{} は、どこにも使われずに消えた", low(start + lost[0] as i64)) };
    out.frames = Some(Frames {
        name: "項を動かす".into(),
        times: (0..=FRAMES).map(|k| k as f64).collect(),
        at: FRAMES,
        tracks,
        texts: (0..=FRAMES).map(|k| if k == 0 { "はじめの数列 a".to_string() } else if k == FRAMES { end.clone() } else { format!("{} をつくっている", names[1]) }).collect(),
    });
}

/// 決まった数列: 表示範囲の中の、番号と値のとおりの所に
fn terms(row: &Row, start: i64, series: &[(String, Vec<f64>)], out: &mut Scene) {
    for (s, (name, v)) in series.iter().enumerate() {
        let shift = if series.len() > 1 { 0.12 * (s as f64 - (series.len() - 1) as f64 / 2.0) } else { 0.0 };
        let tone = if s == 0 { 0 } else { TONES[(s - 1) % TONES.len()] };
        let mut points = Vec::new();
        for (k, y) in v.iter().enumerate() {
            let x = (start + k as i64) as f64;
            if x + shift < row.view[0] || x + shift > row.view[1] || !y.is_finite() {
                continue;
            }
            let top = y.clamp(row.view[2] * 1.5, row.view[3] * 1.5);
            out.line(Layer::new(if s == 0 { Role::Main } else { Role::Aux }, &[row.place(&[x + shift, 0.0, 0.0]), row.place(&[x + shift, top, 0.0])]).tone(tone));
            if top == *y {
                points.push(row.place(&[x + shift, *y, 0.0]));
            }
        }
        out.point(Layer::new(Role::Main, &points).tone(tone).named(name));
    }
}

/// 基底 1, x, x², … での行列の左上
fn table(row: &Row, name: &str, rows: &[Vec<f64>], var: &str, out: &mut Scene) {
    let n = rows.len();
    let f = Frame::new(row);
    // 正方形のマス
    let side = 1.55 * f.h.min(f.w) / n as f64;
    let (x0, y0) = (f.cx - side * n as f64 / 2.0 + 0.3 * side, f.cy - side * n as f64 / 2.0 - 0.25 * side);
    let show = |v: f64| if v == 0.0 { "0".into() } else { crate::equation::format_number((v * 1e3).round() / 1e3) };
    let mut data = Vec::new();
    let mut texts = Vec::new();
    // 下の行から
    for r in rows.iter().rev() {
        for v in r {
            data.push(*v as f32);
            texts.push(show(*v));
        }
    }
    let most = rows.iter().flatten().fold(1.0f64, |m, v| m.max(v.abs()));
    out.cells = Some(Cells {
        raster: Raster { data, ..Raster::new(RasterKind::Value, [x0, x0 + side * n as f64, y0, y0 + side * n as f64], n, n, 1) },
        numbers: true,
        texts,
        index: Some(CellIndex { first: [n as i64 - 1, 0], right: [0, 1], up: [-1, 0] }),
    });
    out.cell_style = CellStyle { range: Some((-most, most)), over: true, ..Default::default() };
    let power = |k: usize| match k {
        0 => "1".into(),
        1 => var.to_string(),
        k => format!("{var}{}", super::fun::raised(k as i64)),
    };
    let label = |x: f64, y: f64, text: String, role: Role| Label { at: row.place(&[x, y, 0.0]), text, role };
    let top = y0 + side * n as f64;
    for k in 0..n {
        let c = x0 + side * (k as f64 + 0.5);
        out.labels.push(label(c, top + 0.32 * side, power(k), Role::Aux));
        out.labels.push(label(x0 - 0.42 * side, top - side * (k as f64 + 0.5), power(k), Role::Aux));
    }
    out.labels.push(label(x0 + side * (n as f64 + 0.35), top - side * 0.5, "…".into(), Role::Aux));
    out.labels.push(label(x0 + side * 0.5, y0 - side * 0.3, "⋮".into(), Role::Aux));
    let name = if name.is_empty() { "行列".to_string() } else { name.to_string() };
    out.labels.push(label(x0 - 0.42 * side, top + 0.32 * side, name, Role::Result));
}
