//! `walsh(f)` の行の絵: 係数の棒（次数でまとめる）・大きい順に足した分・立方体に重ねる模様。
//!
//! ```text
//!  棒: 係数 f̂(S)（上が正、下が負）      立方体: 選んだ S の模様 (−1)^(S·x)
//!  下: 足した分と (−1)^f（▶ で 1 つずつ）
//! ```
//!
//! - 縦の値は本当の値（係数は −1〜1）。横の位置は並びだけで、値ではない。2D は (横, 縦)、3D は (横, 0, 縦)
//! - 係数が多く、棒が細くなりすぎるときは、隣どうしをまとめて、いちばん大きい正と負だけを描く（[`BARS`]）

use fieldnum::cube::{edges, place};
use fieldnum::walsh as spec;

use super::super::Row;
use super::{degree_note, product, share};
use crate::equation::format_number;
use crate::expand::screen_name;
use crate::scene::{Act, Action, Arrow, Follow, Frames, Layer, MiniSeries, Palette, Part, Role, Scene, Series, Target, Track, BREAK, P3};
use crate::value_logic::table::Table;

/// 1 つの棒の幅（すき間も）と、全部の幅の上限
const STEP: f64 = 0.45;
const WIDE: f64 = 5.4;
/// 次数の間のすき間（棒の幅の何倍か）
const GAP: f64 = 0.7;
/// 棒の左端
const LEFT: f64 = 0.25;
/// 下の並び（足した分）の 0 の高さ
const SUMS: f64 = -2.7;
/// 棒の数がこれより多ければまとめる
const BARS: usize = 1024;
/// ▶ のコマに入れる数の合計（これより多くなるなら、1 コマで足す個数を増やす）
const FRAME_NUMBERS: usize = 1_500_000;
/// まだ足していない棒の、色の濃さ
const PALE: f64 = 0.22;
/// 立方体の幅と、棒との間
const CUBE: f64 = 1.5;
const APART: f64 = 0.9;
/// 模様を重ねる立方体の、変数の数の上限（頂点 1024 個。これより多いと点がつながって読めない）
const CUBE_VARS: usize = 10;

struct Sheet<'a> {
    row: &'a Row<'a>,
    n: usize,
    vars: Vec<String>,
    values: &'a [bool],
    c: Vec<f64>,
    /// 左から並べた S
    order: Vec<usize>,
    /// 1 つの棒の幅（すき間も）
    step: f64,
}

pub(super) fn spectrum(row: &Row, t: &Table, name: &str) -> Result<Scene, String> {
    let n = t.n();
    let size = t.values.len();
    let mut s = Scene::new(format!("{name} のスペクトル（{n} 変数。変数の組ごとの係数 {size} 個）"));
    if !row.draw {
        return Ok(s);
    }
    let c = spec::coefficients(&t.values);
    let gaps = GAP * n as f64;
    let sheet = Sheet {
        row,
        n,
        vars: t.vars.iter().map(|v| screen_name(v)).collect(),
        values: &t.values,
        c,
        order: spec::by_degree(size),
        step: STEP.min(WIDE / (size as f64 + gaps)),
    };
    let largest = spec::largest_first(&sheet.c);
    s.note(format!("棒は、変数の組 S ごとの係数 $2^{{-{n}}}\\sum_x(-1)^{{{name}(x)+S\\cdot x}}$。組に入れた変数の 1 の個数の偶奇と、{name} がどれだけ合うか（1 ならいつも合う、−1 ならいつも逆、0 なら半々）"));
    if let Some(first) = largest.first() {
        s.note(format!("いちばん大きい係数: {}。{}", sheet.named(*first), degree_note(&spec::weights(&sheet.c), size)));
    }
    if n <= 8 {
        let inf: Vec<String> = sheet.vars.iter().zip(spec::influences(&sheet.c)).map(|(v, i)| format!("{v} {}", share(i, size))).collect();
        s.note(format!("変数を含む組の二乗和（= その変数を反転すると値が変わる割合）: {}", inf.join("・")));
    }
    let shown = sheet.bars(&mut s);
    let sums = row.settings.on("wsum", true) && size <= BARS;
    let strip = sums.then(|| sheet.strip(&mut s));
    if sheet.order.len() > BARS {
        s.note(format!("係数が多いので、隣どうしの棒をまとめて、いちばん大きい正と負だけを描いています（{} 個ずつ）", size / BARS));
    }
    if shown {
        sheet.frames(&mut s, &largest, strip);
    }
    let picked = row.settings.text("wpick").and_then(|v| v.trim().parse::<f64>().ok()).filter(|k| *k >= 0.0 && *k < size as f64).map(|k| k as usize);
    let mut right = sheet.right();
    match picked {
        Some(k) if n <= CUBE_VARS => right = sheet.pattern(&mut s, sheet.order[k]),
        Some(_) => s.note(format!("模様を重ねる立方体は、{CUBE_VARS} 変数までです")),
        None if n <= CUBE_VARS => s.note("棒をたたくと、その組の模様を立方体に重ねます"),
        None => {}
    }
    zoom(row, &mut s, right, if sums { SUMS - 1.3 } else { -1.3 });
    Ok(s)
}

impl Sheet<'_> {
    /// (横, 高さ) の画面の点
    fn at(&self, x: f64, h: f64) -> P3 {
        place_at(self.row, x, h)
    }

    /// k 番目の棒の真ん中
    fn middle(&self, k: usize) -> f64 {
        LEFT + self.step * (k as f64 + 0.5 + GAP * f64::from(self.order[k].count_ones()))
    }

    fn right(&self) -> f64 {
        self.middle(self.order.len() - 1) + 0.5 * self.step
    }

    /// 組の名前「∅」「xz」
    fn set(&self, s: usize) -> String {
        if s == 0 { "∅".into() } else { product(s, &self.vars) }
    }

    fn named(&self, s: usize) -> String {
        format!("{} の {}", self.set(s), share(self.c[s], self.c.len()))
    }

    fn bar(&self, x: f64, half: f64, a: f64, b: f64) -> [P3; 6] {
        bar(self.row, x, half, a, b)
    }

    /// 係数の棒。1 本ずつ描けたら真
    fn bars(&self, s: &mut Scene) -> bool {
        let size = self.order.len();
        s.line(Layer::new(Role::Aux, &[self.at(LEFT, 0.0), self.at(self.right(), 0.0)]));
        // 目盛りの 1 と −1
        let marks = [1.0, -1.0].map(|h| [self.at(LEFT, h), self.at(self.right(), h), BREAK]);
        s.line(Layer::new(Role::Faint, &marks.concat()));
        let group = size.div_ceil(BARS);
        let half = 0.4 * self.step * group as f64;
        let (mut points, mut signs, mut tags) = (Vec::new(), Vec::new(), Vec::new());
        for part in (0..size).step_by(group).map(|a| &self.order[a..(a + group).min(size)]) {
            let x = self.middle(self.order.iter().position(|v| *v == part[0]).unwrap_or(0));
            let (low, high) = part.iter().fold((0.0f64, 0.0f64), |(l, h), v| (l.min(self.c[*v]), h.max(self.c[*v])));
            for h in if group == 1 { vec![self.c[part[0]]] } else { vec![low, high] } {
                points.extend(self.bar(x, half, 0.0, h));
                signs.extend([if h < 0.0 { -1.0 } else { 1.0 }; 6]);
            }
            if group == 1 {
                tags.push(format!("組 {}: 係数 {}", self.set(part[0]), share(self.c[part[0]], size)));
            }
        }
        let pieces = if group == 1 { (0..size as u32).map(|k| 6 * k).collect() } else { Vec::new() };
        let pick = if group == 1 && self.n <= CUBE_VARS { "wpick".into() } else { String::new() };
        s.fill(Layer { pieces, tags, pick, range: Some((-1.0, 1.0)), ..Layer::new(Role::Main, &points).colored(signs, Palette::Diverging) });
        self.names(s);
        group == 1
    }

    fn mark(&self, s: &mut Scene, at: P3, up: bool, text: String) {
        mark(self.row, s, at, up, text);
    }

    /// 狭い画面でも隣の字と重ならないように、1 つおきに下げる幅
    fn lower(&self, k: usize) -> f64 {
        if k % 2 == 1 { 0.36 } else { 0.0 }
    }

    /// 棒の下の名前: 4 変数までは組、多ければ次数。軸の目盛りの数と重ならないように、−1 の線の下に並べる
    fn names(&self, s: &mut Scene) {
        if self.n <= 4 {
            for (k, set) in self.order.iter().enumerate() {
                self.mark(s, self.at(self.middle(k), -1.0 - if self.n == 4 { self.lower(k) } else { 0.0 }), false, self.set(*set));
            }
            return;
        }
        for d in 0..=self.n as u32 {
            let ks: Vec<usize> = (0..self.order.len()).filter(|k| self.order[*k].count_ones() == d).collect();
            let (Some(a), Some(b)) = (ks.first(), ks.last()) else { continue };
            // 幅の狭い次数（両端）の字は、隣と重なるので書かない
            if self.middle(*b) - self.middle(*a) > 0.35 {
                self.mark(s, self.at(0.5 * (self.middle(*a) + self.middle(*b)), -1.0), false, format!("{d} 次"));
            }
        }
    }

    /// 下の並びの、点 x の横の真ん中と、棒の幅の半分
    fn slot(&self, x: usize) -> (f64, f64) {
        let step = (self.right() - LEFT) / self.values.len() as f64;
        (LEFT + step * (x as f64 + 0.5), 0.4 * step)
    }

    /// 足した分の棒の頂点（全部の点）
    fn heights(&self, sums: &[f64]) -> Vec<P3> {
        sums.iter()
            .enumerate()
            .flat_map(|(x, v)| {
                let (mid, half) = self.slot(x);
                self.bar(mid, half, SUMS, SUMS + v)
            })
            .collect()
    }

    /// 下の並び: (−1)^f の枠と、足した分の棒（番号を返す）
    fn strip(&self, s: &mut Scene) -> usize {
        let mut frame = vec![self.at(LEFT, SUMS), self.at(self.right(), SUMS), BREAK];
        for (x, one) in self.values.iter().enumerate() {
            let (mid, half) = self.slot(x);
            let h = SUMS + if *one { -1.0 } else { 1.0 };
            frame.extend([self.at(mid - half, SUMS), self.at(mid - half, h), self.at(mid + half, h), self.at(mid + half, SUMS), BREAK]);
        }
        let all: Vec<f64> = self.values.iter().map(|v| if *v { -1.0 } else { 1.0 }).collect();
        let tags = (0..all.len()).map(|x| format!("({}): (−1)^f = {}", self.code(x, ", "), format_number(all[x]))).collect();
        let bars = s.fill(Layer { pieces: (0..all.len() as u32).map(|k| 6 * k).collect(), tags, ..Layer::new(Role::Aux, &self.heights(&all)) }.named("足した分"));
        s.line(Layer::new(Role::Result, &frame).named("(−1)^f（f = 1 なら下）"));
        if self.n <= 4 {
            for x in 0..self.values.len() {
                self.mark(s, self.at(self.slot(x).0, SUMS - 1.0 - if self.n >= 3 { self.lower(x) } else { 0.0 }), false, self.code(x, ""));
            }
        }
        bars
    }

    /// 点 x の成分「1, 0, 1」
    fn code(&self, x: usize, between: &str) -> String {
        (0..self.n).map(|k| if x & fieldnum::cube::bit(self.n, k) != 0 { "1" } else { "0" }).collect::<Vec<_>>().join(between)
    }

    /// ▶: 係数を大きい順に足す
    fn frames(&self, s: &mut Scene, largest: &[usize], strip: Option<usize>) {
        let size = self.order.len();
        let fills = 6 * size * if strip.is_some() { 4 } else { 1 };
        let most = (FRAME_NUMBERS / fills).max(2);
        let jump = largest.len().div_ceil(most - 1).max(1);
        let mut counts: Vec<usize> = (0..largest.len()).step_by(jump).collect();
        counts.push(largest.len());
        let mut place_of = vec![0; size];
        self.order.iter().enumerate().for_each(|(k, set)| place_of[*set] = k);
        let (mut signs, mut heights, mut texts) = (Vec::new(), Vec::new(), Vec::new());
        let (mut kept, mut far) = (Vec::new(), Vec::new());
        let (mut energy, mut before) = (0.0, 0);
        let mut tone: Vec<f64> = self.order.iter().map(|v| if self.c[*v] < 0.0 { -PALE } else { PALE }).collect();
        for &k in &counts {
            for set in &largest[before..k] {
                energy += self.c[*set] * self.c[*set];
                tone[place_of[*set]] = self.c[*set].signum();
            }
            let sums = spec::sums(&self.c, &largest[..k]);
            let off = sums.iter().zip(self.values).map(|(v, one)| (v - if *one { -1.0 } else { 1.0 }).abs()).fold(0.0, f64::max);
            signs.extend(tone.iter().flat_map(|v| [*v; 6]));
            if strip.is_some() {
                heights.extend(self.heights(&sums).into_iter().flatten());
            }
            let last = if k > before && jump == 1 { format!("{} まで足した分。", self.named(largest[k - 1])) } else { String::new() };
            texts.push(format!("{last}{k} 個: 二乗和 {}、いちばん大きいずれ {}", share(energy, size * size), share(off, size)));
            kept.push(energy);
            far.push(off);
            before = k;
        }
        let mut tracks = vec![Track { target: Target::Fills(0), part: Part::Values, data: signs }];
        if let Some(bars) = strip {
            tracks.push(Track { target: Target::Fills(bars), part: Part::All, data: heights });
        }
        let times: Vec<f64> = counts.iter().map(|k| *k as f64).collect();
        s.graphs.push(MiniSeries {
            title: "大きい順に足した係数の数と、二乗和".into(),
            xs: times.clone(),
            series: vec![Series { name: "二乗和".into(), ys: kept }, Series { name: "いちばん大きいずれ".into(), ys: far }],
            log: [false, false],
            follow: Follow::Frames,
        });
        s.frames = Some(Frames { name: "足した数".into(), at: times.len() - 1, times, tracks, texts });
    }

    /// 選んだ組 S の模様を立方体に重ねる。右端を返す
    fn pattern(&self, s: &mut Scene, set: usize) -> f64 {
        let (n, size) = (self.n, self.values.len());
        let left = self.right() + APART;
        // 段の図（5 変数以上）は横が n、高さが n。斜めから見た立方体は横が 1.6
        let scale = if n >= 5 { CUBE / n as f64 } else { CUBE / 1.6 };
        let shift = if n >= 5 { 0.5 * CUBE } else { 0.0 };
        let spot = |x: usize| {
            let p = place(n, x, self.row.flat);
            if self.row.flat {
                self.at(left + shift + scale * p[0], scale * p[1] - 0.5 * CUBE)
            } else {
                self.row.place(&[left + shift + scale * p[0], scale * p[1], scale * p[2] - 0.5 * CUBE])
            }
        };
        let lines: Vec<P3> = edges(n).into_iter().flat_map(|(a, b, _)| [spot(a), spot(b), BREAK]).collect();
        s.line(Layer::new(Role::Aux, &lines));
        // f と符号の違う頂点を四角で囲む
        let r = if n <= 4 { 0.13 } else { 0.35 * scale };
        let mut wrong = Vec::new();
        let mut groups = [(Role::Closed, "S·x が奇数（−1）", Vec::new(), Vec::new()), (Role::Open, "S·x が偶数（+1）", Vec::new(), Vec::new())];
        let mut misses = 0;
        for x in 0..size {
            let odd = spec::odd(set, x);
            let p = spot(x);
            let g = &mut groups[usize::from(!odd)];
            g.2.push(p);
            g.3.push(format!("({}): 模様 {}、(−1)^f = {}", self.code(x, ", "), if odd { "−1" } else { "1" }, if self.values[x] { "−1" } else { "1" }));
            if odd != self.values[x] {
                misses += 1;
                let up = if self.row.flat { 1 } else { 2 };
                let corner = |a: f64, b: f64| {
                    let mut q = p;
                    q[0] += a * r;
                    q[up] += b * r;
                    q
                };
                wrong.extend([corner(-1.0, -1.0), corner(1.0, -1.0), corner(1.0, 1.0), corner(-1.0, 1.0), corner(-1.0, -1.0), BREAK]);
            }
        }
        for (role, name, points, tags) in groups.into_iter().filter(|g| !g.2.is_empty()) {
            s.point(Layer { pieces: (0..points.len() as u32).collect(), tags, ..Layer::new(role, &points) }.named(name));
        }
        if !wrong.is_empty() {
            s.line(Layer::new(Role::Warn, &wrong).named("f と符号の違う頂点"));
        }
        // 辺の向きの名前
        if (1..=3).contains(&n) {
            for k in 0..n {
                let (a, b) = (spot(0), spot(fieldnum::cube::bit(n, k)));
                let mut at = [0, 1, 2].map(|i| 0.5 * (a[i] + b[i]));
                // 縦の辺（2D の y・3D の z）は左に、ほかは下に
                if k == if self.row.flat { 1 } else { 2 } {
                    at[0] -= 0.1;
                }
                self.mark(s, at, false, self.vars[k].clone());
            }
        }
        self.mark(s, self.at(left + 0.5 * CUBE, 0.5 * CUBE + 0.15), true, format!("{} の模様", self.set(set)));
        let hits = size - misses;
        s.note(format!(
            "{} の模様: 符号が (−1)^f と同じ頂点 {hits} 個 − 違う頂点 {misses} 個 = {}。{size} で割って、係数 {}",
            self.set(set),
            format_number(hits as f64 - misses as f64),
            share(self.c[set], size)
        ));
        left + CUBE
    }
}

/// (横, 高さ) の画面の点
pub(in crate::views) fn place_at(row: &Row, x: f64, h: f64) -> P3 {
    if row.flat { row.place(&[x, h, 0.0]) } else { row.place(&[x, 0.0, h]) }
}

/// 棒 1 本の三角形 2 つ（真ん中 x・幅の半分 `half`・高さ a から b）
pub(in crate::views) fn bar(row: &Row, x: f64, half: f64, a: f64, b: f64) -> [P3; 6] {
    let (p, q, r, t) = (place_at(row, x - half, a), place_at(row, x + half, a), place_at(row, x + half, b), place_at(row, x - half, b));
    [p, q, r, p, r, t]
}

/// 点の下（`up` なら上）に真ん中をそろえた短い字。矢印の先の字がその向きに出るので、見えないほど短い矢印に付ける
pub(in crate::views) fn mark(row: &Row, s: &mut Scene, at: P3, up: bool, text: String) {
    let mut from = at;
    from[if row.flat { 1 } else { 2 }] += if up { -1e-4 } else { 1e-4 };
    s.arrows.push(Arrow { role: Role::Aux, tone: 0, from, to: at, tag: text });
}

/// 図が表示範囲からはみ出すか、小さすぎるときの「図に合わせて拡大」
fn zoom(row: &Row, s: &mut Scene, right: f64, bottom: f64) {
    let up = if row.flat { 2 } else { 4 };
    let v = &row.view;
    let half = 0.56 * right.max(1.3 - bottom);
    let inside = v[0] <= 0.0 && v[1] >= right && v[up] <= bottom + 0.2 && v[up + 1] >= 1.0;
    if !inside || v[1] - v[0] > 5.0 * half {
        let (x, h) = (0.5 * right, 0.5 * (1.3 + bottom));
        s.actions.push(Action { label: "図に合わせて拡大".into(), what: Act::Zoom(if row.flat { [x, h, 0.0, half] } else { [x, 0.0, h, half] }) });
    }
}
