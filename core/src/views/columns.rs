//! 測度の積分・スティルチェス積分の「柱」の図（文書 41 の CG7）: 密度のある所は曲線 $f\,g$（$g$ は密度。増分なら $F'$）の下を塗り、
//! 重みのある点は**高さ $f(a)\times$ 重み**の柱にして並べる。塗った面積と柱の高さの合計が、積分の値になる。
//!
//! - 材料 [`Found`] は、値の計算と同じ部品（`measure/lebesgue/draw.rs` の `gather`・`darboux.rs` の `weight`）が作る。ここは描くだけ
//! - 増分 $dF$ のときは、$F$ の段（跳び）も描く。段の上の端と柱の上の端はつかめる: 動かすと、段の高さを決めている数・スライダーが変わり、柱の高さと
//!   値が変わる（どの数かは [`super::grips`] が、数を変えてみて決める）
//! - ▶ は、左から順に足していく。小さなグラフは「ここまでの合計」（重みのある点で跳ぶ）
//!
//! ⚙: 測度の行は `bars=column`、スティルチェス積分の行は `plane=column`。どちらも無ければ前からある絵（保存した行・サンプルは変わらない）。
//! 新しく打った行には、画面が印を付ける（`web/src/lib/views/lineMark.ts`）

use super::grips::{grips, Mark};
use super::Row;
use crate::eval::Program;
use crate::parser::Expr;
use crate::scene::{Follow, Frames, InputPoint, Label, Layer, MiniSeries, Part, Role, Scene, Series, Target, Track, Write, BREAK, P3};

/// 重みのある点 1 つ
#[derive(Debug, Clone, Copy)]
pub(crate) struct Bar {
    pub x: f64,
    /// $f(a)$
    pub height: f64,
    pub weight: f64,
}

/// 図の材料
#[derive(Default)]
pub(crate) struct Found {
    /// 密度のある所: 細かい区間 (左, 右) と、両端の $f\times$ 密度。左から順
    pub cells: Vec<([f64; 2], [f64; 2])>,
    pub bars: Vec<Bar>,
    /// 増分で測るとき、その関数（変数は x）
    pub stairs: Option<Expr>,
    /// 積分する範囲が、表示範囲の外へ続くか
    pub beyond: bool,
}

/// ▶ のコマの数
const STEPS: usize = 48;
/// 式の札を付ける柱の数（これより多ければ重なって読めない）
const TAGS: usize = 6;
/// つかめる段の数
const HELD: usize = 12;
/// $F$ の曲線の標本の数
const SAMPLES: usize = 600;
/// 柱の幅（表示範囲の幅との割合）
const WIDE: f64 = 0.045;

fn short(v: f64) -> String {
    super::table::number_text((v * 1e4).round() / 1e4 + 0.0)
}

fn signed(v: f64) -> String {
    if v < 0.0 { format!("({})", short(v)) } else { short(v) }
}

impl Found {
    /// 同じ点の重みを 1 つに足し、左から順に並べる
    pub fn gathered(mut self) -> Found {
        self.bars.retain(|b| b.x.is_finite() && b.height.is_finite() && b.weight.is_finite());
        self.bars.sort_by(|a, b| a.x.total_cmp(&b.x));
        let mut out: Vec<Bar> = Vec::new();
        for b in self.bars {
            match out.last_mut() {
                Some(l) if (l.x - b.x).abs() <= 1e-12 * (1.0 + b.x.abs()) => l.weight += b.weight,
                _ => out.push(b),
            }
        }
        self.bars = out;
        self.cells.sort_by(|a, b| a.0[0].total_cmp(&b.0[0]));
        self
    }
}

/// $F(a-)$・$F(a+)$
fn sides(stairs: &Program, a: f64) -> [f64; 2] {
    let near = 1e-9 * (1.0 + a.abs());
    let mut out = [f64::NAN; 2];
    stairs.eval_batch_real(&[&[a - near, a + near]], &mut out);
    out
}

/// つかめる点: $F$ の段の上の端（あれば）と、柱の上の端
fn marks(f: &Found, stairs: Option<&Program>) -> Vec<Mark> {
    let mut out = Vec::new();
    for b in f.bars.iter().take(HELD) {
        let own = [b.x, b.weight];
        if let Some(p) = stairs {
            out.push(Mark { at: [b.x, sides(p, b.x)[1]], own });
        }
        if b.height * b.weight != 0.0 {
            out.push(Mark { at: [b.x, b.height * b.weight], own });
        }
    }
    out
}

fn program(row: &Row, f: &Found) -> Option<Program> {
    row.compile(f.stairs.as_ref()?, &["x"]).ok()
}

/// 図。`read` は、数を変えた行から材料を読み直す（つかむ相手を探すため）
pub(crate) fn scene(row: &Row, f: &Found, read: &dyn Fn(&Row) -> Option<Found>) -> Scene {
    let mut s = Scene::default();
    let at = |x: f64, y: f64| row.place(&[x, y, 0.0]);
    let (left, right) = (row.view[0], row.view[1]);
    let tall = (row.view[3] - row.view[2]).abs();
    let cap = |y: f64| y.clamp(-50.0 * tall, 50.0 * tall);
    let seen: Vec<Bar> = f.bars.iter().filter(|b| (left..=right).contains(&b.x)).copied().collect();
    // ▶ の止まる所: 図のある所の左の端から右の端まで
    let ends = f.cells.iter().map(|c| c.0).chain(seen.iter().map(|b| [b.x, b.x])).fold([f64::INFINITY, f64::NEG_INFINITY], |e, c| [e[0].min(c[0]), e[1].max(c[1])]);
    if ends[0] > ends[1] {
        s.note("この範囲に、密度も重みのある点もありません");
        return s;
    }
    // 端の値の無い関数のために、すぐ内側から始めた区間の端は、もとの数に
    let ends = ends.map(|v| if ((v * 1e4).round() / 1e4 - v).abs() < 1e-7 * (right - left) { (v * 1e4).round() / 1e4 } else { v });
    let mut stops: Vec<f64> = (0..=STEPS).map(|k| ends[0] + (ends[1] - ends[0]) * k as f64 / STEPS as f64).collect();
    // 柱の立つ所でも 1 度止まる
    if seen.len() <= STEPS {
        stops.extend(seen.iter().map(|b| b.x));
    }
    stops.sort_by(f64::total_cmp);
    stops.dedup_by(|a, b| (*a - *b).abs() <= 1e-9 * (right - left));

    // 塗り（正と負）
    let mut fills: [Vec<P3>; 2] = Default::default();
    let mut tops: [Vec<P3>; 2] = Default::default();
    let mut shown: [[Vec<f64>; 2]; 2] = Default::default();
    let mut areas = Vec::new();
    let mut area = 0.0;
    let mut next = 0;
    for x in &stops {
        while let Some(([a, b], [p, q])) = f.cells.get(next).copied().filter(|c| c.0[1] <= x + 1e-9 * (right - left)) {
            next += 1;
            if !p.is_finite() || !q.is_finite() {
                continue;
            }
            area += 0.5 * (p + q) * (b - a);
            // 途中で 0 を横切る所は、そこで分ける
            let m = a + (b - a) * p / (p - q);
            let pieces = if p * q < 0.0 { vec![([a, m], [p, 0.0]), ([m, b], [0.0, q])] } else { vec![([a, b], [p, q])] };
            for ([a, b], [p, q]) in pieces {
                let k = usize::from(p + q < 0.0);
                let (p, q) = (cap(p), cap(q));
                if p != 0.0 || q != 0.0 {
                    fills[k].extend([at(a, 0.0), at(b, 0.0), at(b, q), at(a, 0.0), at(b, q), at(a, p)]);
                }
                tops[k].extend([at(a, p), at(b, q), BREAK]);
            }
        }
        for k in 0..2 {
            shown[k][0].extend([0.0, fills[k].len() as f64]);
            shown[k][1].extend([0.0, tops[k].len() as f64]);
        }
        areas.push(area);
    }
    let mut tracks = Vec::new();
    for (k, name) in ["密度のある所（面積を足す）", "密度のある所（面積を引く）"].into_iter().enumerate() {
        let [fill, top] = std::mem::take(&mut shown[k]);
        if !fills[k].is_empty() {
            let n = s.fill(Layer::new(Role::Main, &fills[k]).tone(k as u8).named(name));
            tracks.push(Track { target: Target::Fills(n), part: Part::Shown, data: fill });
        }
        if !tops[k].is_empty() {
            let n = s.line(Layer::new(Role::Main, &tops[k]).tone(k as u8));
            tracks.push(Track { target: Target::Lines(n), part: Part::Shown, data: top });
        }
    }

    // 柱。隣の柱と重ならない幅に
    let gap = seen.windows(2).map(|w| w[1].x - w[0].x).fold(f64::INFINITY, f64::min);
    let half = 0.5 * (WIDE * (right - left)).min(0.8 * gap);
    let (mut boxes, mut edges): (Vec<P3>, Vec<P3>) = Default::default();
    // 高さ 0 の柱（f(a) = 0）は描かない
    let tall_ones: Vec<Bar> = seen.iter().filter(|b| b.height * b.weight != 0.0).copied().collect();
    for b in &tall_ones {
        let (l, r, h) = (b.x - half, b.x + half, cap(b.height * b.weight));
        boxes.extend([at(l, 0.0), at(r, 0.0), at(r, h), at(l, 0.0), at(r, h), at(l, h)]);
        edges.extend([at(l, 0.0), at(l, h), at(r, h), at(r, 0.0), BREAK]);
    }
    let bars: Vec<f64> = stops.iter().map(|x| seen.iter().filter(|b| b.x <= x + 1e-9 * (right - left)).map(|b| b.height * b.weight).sum()).collect();
    if !tall_ones.is_empty() {
        let count = |x: &f64| tall_ones.iter().filter(|b| b.x <= x + 1e-9 * (right - left)).count();
        let part = |unit: usize| stops.iter().flat_map(|x| [0.0, (unit * count(x)) as f64]).collect::<Vec<f64>>();
        let n = s.fill(Layer::new(Role::Main, &boxes).tone(2).named("柱（高さ f × 重み）"));
        tracks.push(Track { target: Target::Fills(n), part: Part::Shown, data: part(6) });
        let n = s.line(Layer::new(Role::Main, &edges).tone(2));
        tracks.push(Track { target: Target::Lines(n), part: Part::Shown, data: part(5) });
        if tall_ones.len() <= TAGS {
            for b in &tall_ones {
                s.labels.push(Label { at: at(b.x, b.height * b.weight), text: format!("{}×{}", signed(b.height), signed(b.weight)), role: Role::Main });
            }
        }
    }

    // 増分の関数と、その段
    let stairs = program(row, f);
    if let Some(p) = &stairs {
        let cut = |a: f64, b: f64| -> Vec<P3> {
            let near = 1e-9 * (1.0 + a.abs().max(b.abs()));
            let n = ((SAMPLES as f64 * (b - a) / (right - left)).ceil() as usize).max(2);
            let xs: Vec<f64> = (0..=n).map(|k| (a + (b - a) * k as f64 / n as f64).clamp(a + near, b - near)).collect();
            let mut ys = vec![f64::NAN; xs.len()];
            p.eval_batch_real(&[&xs], &mut ys);
            xs.iter().zip(&ys).map(|(x, y)| if y.is_finite() { at(*x, cap(*y)) } else { BREAK }).chain([BREAK]).collect()
        };
        let nodes: Vec<f64> = std::iter::once(left).chain(seen.iter().map(|b| b.x).filter(|x| *x > left && *x < right)).chain([right]).collect();
        let curve: Vec<P3> = nodes.windows(2).flat_map(|w| cut(w[0], w[1])).collect();
        s.line(Layer::new(Role::Faint, &curve).named("増分をとる関数"));
        let steps: Vec<P3> = seen.iter().flat_map(|b| { let [l, h] = sides(p, b.x); [at(b.x, cap(l)), at(b.x, cap(h)), BREAK] }).collect();
        if !steps.is_empty() {
            s.line(Layer::new(Role::Aux, &steps).tone(2).named("段（跳び）"));
        }
    }

    // つかめる点
    let now = marks(f, stairs.as_ref());
    let held = grips(row, &now, &|r| read(r).map(|f| marks(&f, program(r, &f).as_ref())));
    let mut any = false;
    for (m, w) in now.iter().zip(held) {
        let Some(write) = w.filter(|_| (left..=right).contains(&m.at[0]) && m.at[1].is_finite()) else { continue };
        any |= matches!(write[1], Write::Slide { .. });
        s.handles.push(InputPoint { at: at(m.at[0], m.at[1]), write, within: None });
    }

    // 合計
    let total: Vec<f64> = areas.iter().zip(&bars).map(|(a, b)| a + b).collect();
    let (area, bar) = (areas[areas.len() - 1], bars[bars.len() - 1]);
    let part = if f.beyond { "画面の中の" } else { "" };
    if f.cells.is_empty() {
        s.note(format!("{part}柱の高さの合計 {}（柱 1 本は f × 重み）", short(bar)));
    } else {
        s.note(format!("{part}面積 {} + 柱の高さの合計 {}（柱 1 本は f × 重み）", signed(area), signed(bar)));
    }
    if !seen.is_empty() {
        s.note(match (any, stairs.is_some()) {
            (true, true) => "段の上の端・柱の上の端をつかんで動かすと、段の高さと値が変わります",
            (true, false) => "柱の上の端をつかんで動かすと、重みと値が変わります",
            (false, _) => "重みに数かスライダーが掛かっていれば（h⌊x⌋・hδ₁）、柱をつかんで動かせます",
        });
    }
    let texts = stops.iter().zip(areas.iter().zip(&bars)).map(|(x, (a, b))| format!("x ≤ {}: 面積 {} + 柱 {} = {}", short(*x), signed(*a), signed(*b), short(a + b))).collect();
    if stops.len() > 1 {
        s.graphs.push(MiniSeries { title: "左から足した、ここまでの合計".into(), xs: stops.clone(), series: vec![Series { name: "合計".into(), ys: total }], log: [false, false], follow: Follow::Frames });
        s.frames = Some(Frames { name: "x".into(), at: stops.len() - 1, times: stops, tracks, texts });
    }
    s
}


/// ⚙ で、柱の図を選んでいるか
pub(crate) fn on(row: &Row, key: &str) -> bool {
    row.settings.text(key).map(str::trim) == Some("column")
}
