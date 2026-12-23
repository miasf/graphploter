//! 推移の図の絵（文書 30 の DF11）: 状態の丸・太さが確率の矢印・分布の棒と、▶（分布を進める・1 本の道すじ）。
//!
//! 円の上の並べ方は、文書 13 の有向の図（[`crate::diagram::digraph`]）と同じ。矢印は太さを変えるので、線でなく塗りで描く

use fieldnum::markov::draw as pick;
use fieldnum::rng::{name_id, unit};

use super::{fate, tuple, Rat, Show, Start, Study, Table};
use crate::equation::format_number;
use crate::linalg::literal_rat;
use crate::scene::{Act, Action, Arrow, Follow, Frames, InputPoint, Layer, MiniSeries, Palette, Part, Role, Scene, Series, Target, Track, Write, BREAK, P3};
use crate::timing::{self, Resumed};
use crate::views::Row;

type P = [f64; 2];

/// 丸を作る三角形の数
const ROUND: usize = 24;
/// コマの数のおよその上限（これより長い歩みは、間を飛ばして見せる。計算は 1 歩ずつ）
const SHOTS: usize = 600;
/// 2D で計算する範囲が、画面の何倍か（`web/src/lib/flatView.ts` の VIEW_MARGIN。端の丸めで少し広い）
const MARGIN: f64 = 1.6;

fn add(a: P, b: P, t: f64) -> P {
    [a[0] + b[0] * t, a[1] + b[1] * t]
}

fn away(a: P, b: P) -> f64 {
    (b[0] - a[0]).hypot(b[1] - a[1])
}

fn turn(a: f64) -> P {
    [a.cos(), a.sin()]
}

/// 角 a と b の間（0〜π）
fn between(a: f64, b: f64) -> f64 {
    let d = (a - b).rem_euclid(std::f64::consts::TAU);
    d.min(std::f64::consts::TAU - d)
}

/// 角の並び `busy` からいちばん離れた角。同じくらいなら `want` に近いほう
fn free(busy: &[f64], want: f64) -> f64 {
    let score = |a: f64| busy.iter().map(|b| between(a, *b)).fold(1.2, f64::min) - 0.15 * between(a, want);
    (0..48).map(|k| want + k as f64 * std::f64::consts::TAU / 48.0).fold(want, |best, a| if score(a) > score(best) + 1e-9 { a } else { best })
}

/// 矢印の数字: 書いた小数が短ければそのまま、分数で短く書ければ分数、ほかは小数
fn weight_text(v: f64, q: Option<&Rat>) -> String {
    let short = format_number(v);
    if literal_rat(v).is_some() && short.chars().count() <= 5 {
        return short;
    }
    q.map(|q| q.0.to_string().replace('-', "−")).filter(|s| s.chars().count() <= 6).unwrap_or_else(|| format_number((v * 1000.0).round() / 1000.0))
}

/// 矢印 1 本の形: 帯の両側の点と、矢じり
struct Shaft {
    left: Vec<P>,
    right: Vec<P>,
    head: [P; 3],
    /// 真ん中の線
    mid: Vec<P>,
}

/// 図を描く場所
pub(super) struct Board<'a> {
    row: &'a Row<'a>,
    t: &'a Table,
    names: &'a [String],
    study: Option<&'a Study>,
    center: P,
    /// 丸を並べる円の半径
    size: f64,
    /// 棒を下に置くか（横長の図では右）
    below: bool,
    /// 丸を横 1 列に並べるか
    line: bool,
    nodes: Vec<P>,
    /// 丸の半径
    r: f64,
    /// 丸ごとの、輪と名前の向き
    outward: Vec<(f64, f64)>,
}

impl<'a> Board<'a> {
    pub(super) fn new(row: &'a Row<'a>, t: &'a Table, names: &'a [String], study: Option<&'a Study>) -> Board<'a> {
        let n = t.n;
        let (center, size, below) = room(row);
        let line = row.settings.text("mclayout") == Some("line");
        let usual: Vec<P> = if line {
            (0..n).map(|k| [center[0] + 1.35 * size * if n > 1 { 2.0 * k as f64 / (n - 1) as f64 - 1.0 } else { 0.0 }, center[1]]).collect()
        } else {
            // 有向の図は、枠の短い辺の 0.36 倍の円に並べる
            let h = size / 0.72;
            crate::diagram::digraph((0..n).map(|k| vec![k as f64]).collect(), &|_, _| false, [center[0] - h, center[0] + h, center[1] - h, center[1] + h]).map(|d| d.nodes).unwrap_or_default()
        };
        let gap = usual.windows(2).map(|w| away(w[0], w[1])).fold(2.0 * size, f64::min);
        let r = (0.2 * size).min(0.26 * gap);
        let nodes: Vec<P> = usual.iter().enumerate().map(|(k, p)| [row.settings.number(&format!("mcx{k}"), p[0]), row.settings.number(&format!("mcy{k}"), p[1])]).collect();
        let middle = nodes.iter().fold([0.0, 0.0], |s, p| add(s, *p, 1.0 / n.max(1) as f64));
        let outward = (0..n)
            .map(|i| {
                let busy: Vec<f64> = (0..n)
                    .filter(|&j| j != i && (t.at(i, j) != 0.0 || t.at(j, i) != 0.0) && away(nodes[i], nodes[j]) > 0.0)
                    .map(|j| (nodes[j][1] - nodes[i][1]).atan2(nodes[j][0] - nodes[i][0]))
                    .collect();
                let d = [nodes[i][0] - middle[0], nodes[i][1] - middle[1]];
                let want = if line || d[0].hypot(d[1]) < 1e-6 * size { std::f64::consts::FRAC_PI_2 } else { d[1].atan2(d[0]) };
                let ring = free(&busy, want);
                let mut all = busy;
                if t.at(i, i) != 0.0 {
                    // 輪の幅の分も空ける
                    all.extend([ring, ring - 0.5, ring + 0.5]);
                    let down = if line { -want } else { want };
                    (ring, free(&all, down))
                } else {
                    (ring, ring)
                }
            })
            .collect();
        Board { row, t, names, study, center, size, below, line, nodes, r, outward }
    }

    fn place(&self, p: P) -> P3 {
        self.row.place(&[p[0], p[1], 0.0])
    }

    /// 道すじの点が、状態 i で休む所（つまむ点に隠れないように、丸の真ん中から少し上）
    fn seat(&self, i: usize) -> P {
        add(self.nodes[i], [0.0, 1.0], 0.55 * self.r)
    }

    /// 状態の色の番号（かたまりごと）
    fn tone(&self, i: usize) -> u8 {
        self.study.map_or(0, |s| (s.class_of(i) % 200) as u8)
    }

    /// 点 `at` の外（向き `dir`）に出す短い字。矢印の先の字は先の向こうに真ん中をそろえて出るので、見えないほど短い矢印に付ける
    fn mark(&self, out: &mut Scene, at: P, dir: P, text: &str, tone: u8, role: Role) {
        out.arrows.push(Arrow { role, tone, from: self.place(at), to: self.place(add(at, dir, 1e-3 * self.r)), tag: text.into() });
    }

    /// i から j への道（丸の縁から縁まで。先は矢じりの先）
    fn route(&self, i: usize, j: usize) -> Vec<P> {
        let (p, q, r) = (self.nodes[i], self.nodes[j], self.r);
        let curve: Vec<P> = if i == j {
            let o = turn(self.outward[i].0);
            let c = add(p, o, 1.45 * r);
            let back = (-o[1]).atan2(-o[0]);
            // 輪は反時計回り
            (0..=64).map(|k| add(c, turn(back + std::f64::consts::TAU * k as f64 / 64.0), 0.8 * r)).collect()
        } else {
            let len = away(p, q).max(1e-9);
            let right = [(q[1] - p[1]) / len, (p[0] - q[0]) / len];
            // 両向きの組と、ほかの丸の上を通る矢印は、進む向きの右へ曲げる
            let crossed = (0..self.t.n).filter(|&k| k != i && k != j).any(|k| {
                let d = [self.nodes[k][0] - p[0], self.nodes[k][1] - p[1]];
                let along = (d[0] * (q[0] - p[0]) + d[1] * (q[1] - p[1])) / len;
                along > 0.0 && along < len && (d[0] * right[0] + d[1] * right[1]).abs() < 1.4 * r
            });
            let bend = if crossed { (0.2 * len).max(2.0 * r) } else if self.t.at(j, i) != 0.0 { (0.12 * len).max(0.45 * r) } else { 0.0 };
            let c = add(add(p, [q[0] - p[0], q[1] - p[1]], 0.5), right, 2.0 * bend);
            (0..=64)
                .map(|k| {
                    let s = k as f64 / 64.0;
                    let u = 1.0 - s;
                    [0, 1].map(|a| u * u * p[a] + 2.0 * u * s * c[a] + s * s * q[a])
                })
                .collect()
        };
        cut(cut(curve, p, r).into_iter().rev().collect(), q, 1.06 * r).into_iter().rev().collect()
    }

    /// 道を太さ `w` の矢印の形にする
    fn shaft(&self, path: &[P], w: f64) -> Option<Shaft> {
        let tip = *path.last()?;
        let long = path.windows(2).map(|s| away(s[0], s[1])).sum::<f64>();
        let head = (0.45 * self.r + 0.5 * w).min(0.6 * long);
        let mid: Vec<P> = cut(path.iter().rev().copied().collect(), tip, head).into_iter().rev().collect();
        if mid.len() < 2 || !(long > 0.0) {
            return None;
        }
        let side = |k: usize| {
            let (a, b) = (mid[k.saturating_sub(1)], mid[(k + 1).min(mid.len() - 1)]);
            let l = away(a, b).max(1e-300);
            [-(b[1] - a[1]) / l, (b[0] - a[0]) / l]
        };
        let edge = |h: f64| (0..mid.len()).map(|k| add(mid[k], side(k), h)).collect::<Vec<P>>();
        let base = mid[mid.len() - 1];
        let l = away(base, tip).max(1e-300);
        let across = [-(tip[1] - base[1]) / l, (tip[0] - base[0]) / l];
        let wing = 0.22 * self.r + 0.55 * w;
        Some(Shaft { left: edge(w / 2.0), right: edge(-w / 2.0), head: [add(base, across, wing), tip, add(base, across, -wing)], mid })
    }

    /// 丸・矢印・数字・名前
    pub(super) fn graph(&self, out: &mut Scene) {
        let n = self.t.n;
        let most = self.t.p.iter().map(|v| v.abs()).fold(0.0, f64::max);
        let full = if self.study.is_some() { 1.0 } else { most.max(1e-300) };
        // 色（かたまり）と役目（負の重みは注意の色）ごとに 1 層
        let mut layers: Vec<Layer> = Vec::new();
        let mut thin: Vec<Layer> = Vec::new();
        for i in 0..n {
            for j in (0..n).filter(|&j| self.t.at(i, j) != 0.0) {
                let v = self.t.at(i, j);
                let w = 0.55 * self.r * (v.abs() / full).min(1.0);
                let path = self.route(i, j);
                let Some(s) = self.shaft(&path, w) else { continue };
                let (role, tone) = if v < 0.0 { (Role::Warn, 0) } else { (Role::Main, self.tone(i)) };
                let at = layers.iter().position(|l| l.role == role && l.tone == tone).unwrap_or_else(|| {
                    layers.push(Layer { role, tone, ..Default::default() });
                    thin.push(Layer { role: if role == Role::Warn { role } else { Role::Aux }, tone, ..Default::default() });
                    layers.len() - 1
                });
                let layer = &mut layers[at];
                layer.pieces.push(layer.len() as u32);
                let text = weight_text(v, self.t.exact.as_ref().map(|q| &q[i * n + j]));
                layer.tags.push(format!("{} → {}: {text}", self.names[i], self.names[j]));
                let mut face = |p: [P; 3]| p.iter().for_each(|p| layer.points.extend(self.place(*p)));
                for k in 1..s.mid.len() {
                    face([s.left[k - 1], s.right[k - 1], s.right[k]]);
                    face([s.left[k - 1], s.right[k], s.left[k]]);
                }
                face(s.head);
                // 細い矢印（小さい確率）も見えるように、真ん中の線と矢じりの縁
                let line = &mut thin[at];
                s.mid.iter().for_each(|p| line.points.extend(self.place(*p)));
                line.points.extend(BREAK);
                [0, 1, 2, 0].iter().for_each(|&k| line.points.extend(self.place(s.head[k])));
                line.points.extend(BREAK);
                // 数字は道の中ほどの、曲げた側
                let k = path.len() / 2;
                let l = away(path[k - 1], path[k]).max(1e-300);
                let dir = if i == j { turn(self.outward[i].0) } else { [(path[k][1] - path[k - 1][1]) / l, (path[k - 1][0] - path[k][0]) / l] };
                self.mark(out, add(path[k], dir, w / 2.0), dir, &text, tone, role);
            }
        }
        out.fills.extend(layers);
        thin.into_iter().for_each(|l| {
            out.line(l);
        });
        self.discs(out);
        for i in 0..n {
            let dir = turn(self.outward[i].1);
            self.mark(out, add(self.nodes[i], dir, self.r), dir, &self.names[i], self.tone(i), Role::Main);
            let key = |a: &str| Write::Setting(format!("mc{a}{i}"));
            out.handles.push(InputPoint { at: self.place(self.nodes[i]), write: [key("x"), key("y"), Write::None], within: None });
        }
        if self.row.settings.text("mcframe").is_none() {
            out.keep.push(("mcframe".into(), format!("{},{},{},{}", self.center[0], self.center[1], self.size, if self.below { "below" } else { "right" })));
        }
    }

    /// 丸（たたくと、そこから始める）と、かたまりの色の縁。出られないかたまりは縁を 2 重に
    fn discs(&self, out: &mut Scene) {
        let n = self.t.n;
        let mut layer = Layer { role: if self.study.is_some() { Role::Main } else { Role::Faint }, ..Default::default() };
        let round = |c: P, r: f64, k: usize| add(c, turn(std::f64::consts::TAU * k as f64 / ROUND as f64), r);
        for (i, &c) in self.nodes.iter().enumerate() {
            layer.pieces.push(layer.len() as u32);
            layer.tags.push(self.note(i));
            for k in 0..ROUND {
                [c, round(c, self.r, k), round(c, self.r, k + 1)].iter().for_each(|p| layer.points.extend(self.place(*p)));
            }
        }
        if self.study.is_some() {
            layer.pick = "mcinit".into();
        }
        out.fill(layer);
        for tone in 0..self.study.map_or(1, |s| s.classes.len().min(200)) as u8 {
            let mut ring = Layer { tone, ..Default::default() };
            for i in (0..n).filter(|&i| self.tone(i) == tone) {
                let twice = self.study.is_some_and(|s| s.classes.len() > 1 && s.classes[s.class_of(i)].closed);
                for r in if twice { vec![self.r, 0.84 * self.r] } else { vec![self.r] } {
                    (0..=2 * ROUND).for_each(|k| ring.points.extend(self.place(add(self.nodes[i], turn(std::f64::consts::PI * k as f64 / ROUND as f64), r))));
                    ring.points.extend(BREAK);
                }
            }
            out.line(ring);
        }
    }

    /// 丸の札
    fn note(&self, i: usize) -> String {
        let Some(s) = self.study else { return self.names[i].clone() };
        let c = &s.classes[s.class_of(i)];
        if !c.closed {
            return format!("{}: {}", self.names[i], fate(s, i, &s.closed(), self.names));
        }
        let k = s.classes.iter().filter(|c| c.closed).position(|c| c.states.contains(&i)).unwrap_or(0);
        let share = &s.still[k][i];
        let back = if s.exact { self.back(i, k) } else { format_number(1.0 / share.v) };
        format!("{}: 入った後にいる割合 {}、平均 {back} 歩ごとに戻る", self.names[i], share.text)
    }

    /// 戻るまでの平均の歩数 1/π_i（分数）
    fn back(&self, i: usize, k: usize) -> String {
        let Some((s, q)) = self.study.zip(self.t.exact.as_ref()) else { return String::new() };
        let c = s.closed()[k];
        let v = fieldnum::markov::stationary(self.t.n, q, &c.states);
        c.states.iter().position(|&x| x == i).map_or_else(String::new, |x| fieldnum::markov::Number::div(&Rat::one(), &v[x]).cell().text)
    }

    /// 棒を描く四角 [左, 右, 下, 上]
    fn bar_box(&self) -> [f64; 4] {
        let (c, s) = (self.center, self.size);
        if self.below && self.line {
            // 横 1 列なら、丸のすぐ下から
            [c[0] - 1.5 * s, c[0] + 1.5 * s, c[1] - 2.3 * s, c[1] - 0.9 * s]
        } else if self.below {
            [c[0] - 1.35 * s, c[0] + 1.35 * s, c[1] - 3.3 * s, c[1] - 2.0 * s]
        } else {
            [c[0] + 1.95 * s, c[0] + 4.1 * s, c[1] - 1.05 * s, c[1] + 1.05 * s]
        }
    }

    /// ▶ と、棒・丸の濃さ・小さなグラフ
    pub(super) fn play(&mut self, out: &mut Scene, start: &Start) {
        let path = self.row.settings.text("mcplay") == Some("path");
        let want = self.row.settings.number(if path { "mcwalk" } else { "mcn" }, if path { 100.0 } else { 20.0 });
        let steps = if want >= 1.0 { want.min(1e12).round() as u64 } else { 1 };
        let run = if path { self.walk(start, steps) } else { self.spread(start, steps) };
        let n = self.t.n;
        let study = self.study.expect("確率の行列");
        // 近づく先: 分布なら遠い先、道すじなら入ったかたまりの定常分布
        let goal: Option<(Vec<f64>, &str)> = if path {
            let c = study.class_of(run.last);
            let k = study.classes[..c].iter().filter(|c| c.closed).count();
            study.classes[c].closed.then(|| (study.still[k].iter().map(|c| c.v).collect(), "定常分布"))
        } else {
            study.average().map(|v| (v, if study.far.len() > 1 { "1 周期の平均" } else { "落ち着く先" }))
        };
        let count = run.times.len();
        let mut tracks = Vec::new();
        // 丸の濃さ: 0 は白、1 は濃い赤（値の色を、0 を中心にした 2 色の片側で）
        let disc = out.fills.len() - 1;
        let shade = |v: &[f64]| v.iter().flat_map(|p| std::iter::repeat_n(*p, 3 * ROUND)).collect::<Vec<f64>>();
        out.fills[disc].values = shade(&run.shares[0]).iter().map(|v| *v as f32).collect();
        out.fills[disc].palette = Palette::Diverging;
        out.fills[disc].range = Some((-1.0, 1.0));
        tracks.push(Track { target: Target::Fills(disc), part: Part::Values, data: run.shares.iter().flat_map(|v| shade(v)).collect() });
        if self.row.settings.on("mcbars", true) {
            let [x0, x1, y0, y1] = self.bar_box();
            let top = scale_top(run.shares.iter().flatten().chain(goal.iter().flat_map(|g| &g.0)).copied().fold(0.0, f64::max));
            let w = (x1 - x0) / n as f64;
            let height = |v: f64| y0 + (y1 - y0) * v / top;
            let spot = |i: usize| (x0 + w * (i as f64 + 0.14), x0 + w * (i as f64 + 0.86));
            let bar = |v: &[f64], i: usize| -> Vec<f64> {
                let ((a, b), h) = (spot(i), height(v[i]));
                [[a, y0], [b, y0], [b, h], [a, y0], [b, h], [a, h]].iter().flat_map(|p| self.place(*p)).collect()
            };
            out.line(Layer::new(Role::Aux, &[self.place([x0, y0]), self.place([x1, y0]), BREAK, self.place([x0, y1]), self.place([x1, y1])]));
            for tone in 0..study.classes.len().min(200) as u8 {
                let mine: Vec<usize> = (0..n).filter(|&i| self.tone(i) == tone).collect();
                let shape = |v: &[f64]| mine.iter().flat_map(|&i| bar(v, i)).collect::<Vec<f64>>();
                let at = out.fill(Layer { role: Role::Result, tone, points: shape(&run.shares[0]), ..Default::default() });
                // 結果の役目で色の番号 0 は別の色になるので、行の色の棒は本体の役目
                if tone == 0 {
                    out.fills[at].role = Role::Main;
                }
                tracks.push(Track { target: Target::Fills(at), part: Part::All, data: run.shares.iter().flat_map(|v| shape(v)).collect() });
            }
            if let Some((g, name)) = &goal {
                let lines: Vec<P3> = (0..n).flat_map(|i| { let (a, b) = (spot(i), height(g[i])); [self.place([a.0 - 0.1 * w, b]), self.place([a.1 + 0.1 * w, b]), BREAK] }).collect();
                out.line(Layer::new(Role::Result, &lines).named(name));
            }
            for i in 0..n {
                self.mark(out, [(spot(i).0 + spot(i).1) / 2.0, y0], [0.0, -1.0], &self.names[i], self.tone(i), Role::Main);
            }
            self.mark(out, [x0, y1], [-1.0, 0.0], &format_number(top), 0, Role::Aux);
            self.mark(out, [x0, y0], [-1.0, 0.0], "0", 0, Role::Aux);
        }
        if !run.spots.is_empty() {
            let at = out.point(Layer::new(Role::Result, &[self.place(run.spots[0])]).named("いま居る所"));
            tracks.push(Track { target: Target::Points(at), part: Part::All, data: run.spots.iter().flat_map(|p| self.place(*p)).collect() });
        }
        let series = (0..n).map(|i| Series { name: self.names[i].clone(), ys: run.shares.iter().map(|v| v[i]).collect() }).collect();
        out.graphs.push(MiniSeries { title: if path { "いた回数の割合" } else { "n 歩後の分布" }.into(), xs: run.times.clone(), series, log: [false, false], follow: Follow::Frames });
        if let Some((g, name)) = goal.filter(|_| path || study.far.len() == 1) {
            // 差は、割合の食い違いの合計の半分（全変動の距離。0〜1）
            let ys: Vec<f64> = run.shares.iter().map(|v| 0.5 * v.iter().zip(&g).map(|(a, b)| (a - b).abs()).sum::<f64>()).map(|d| if d < 1e-15 { 0.0 } else { d }).collect();
            let log = !path && ys.iter().any(|v| *v > 0.0);
            out.graphs.push(MiniSeries { title: format!("{name}との差（食い違いの合計の半分）"), xs: run.times.clone(), series: vec![Series { name: String::new(), ys }], log: [false, log], follow: Follow::Frames });
        }
        if path {
            let last = run.shares.last().expect("コマ");
            out.note(format!("{} 歩で、いた回数の割合は {}", run.done, tuple(&last.iter().map(|v| ((v * 1000.0).round() / 1000.0).cell()).collect::<Vec<_>>())));
            let seed = self.seed();
            out.actions.push(Action { label: "引き直す".into(), what: Act::Set("seed".into(), (seed + 1).to_string()) });
        }
        if run.stride > 1 {
            out.note(format!("▶ は {} 歩おきに見せています（計算は 1 歩ずつ）", run.stride));
        }
        if run.done < steps {
            timing::note_unfinished(&format!("{} 歩まで", timing::count_text(run.done as f64)));
        }
        if count > 1 {
            out.frames = Some(Frames { name: "n".into(), times: run.times, at: 0, tracks, texts: run.texts });
        }
    }

    fn seed(&self) -> u64 {
        self.row.settings.number("seed", 1.0).abs().min(9e15) as u64
    }

    /// 何歩おきにコマにするか（状態が多いほど 1 コマが重いので、コマを減らす）
    fn stride(&self, steps: u64) -> u64 {
        let shots = (40_000 / self.t.n).clamp(100, SHOTS) as u64;
        steps.div_ceil(shots)
    }

    /// 分布を 1 歩ずつ進める
    fn spread(&self, start: &Start, steps: u64) -> Run {
        let n = self.t.n;
        let stride = self.stride(steps);
        let key = self.row.key("推移の分布");
        let mut state = match timing::resume::<(u64, Vec<f64>, Vec<Vec<f64>>)>(&key) {
            Resumed::Done(s) | Resumed::Paused(s) => s,
            Resumed::Continue(s) => {
                let mut s = s.unwrap_or_else(|| (0, start.v.clone(), vec![start.v.clone()]));
                let job = timing::job();
                while s.0 < steps {
                    s.1 = fieldnum::markov::step(n, &self.t.p, &s.1);
                    s.0 += 1;
                    if s.0 % stride == 0 || s.0 == steps {
                        s.2.push(s.1.clone());
                    }
                    if s.0 % 1024 == 0 && job.out_of_time() {
                        break;
                    }
                }
                s
            }
        };
        timing::save(&key, state.clone(), state.0 >= steps);
        if state.0 % stride != 0 && state.0 < steps {
            state.2.push(state.1.clone());
        }
        let times: Vec<f64> = (0..state.2.len()).map(|k| (k as u64 * stride).min(state.0) as f64).collect();
        // 分数で書けるうちは、文は分数で
        let mut exact = self.t.exact.clone().zip(start.exact.clone()).filter(|_| stride == 1);
        let texts = times
            .iter()
            .zip(&state.2)
            .map(|(k, v)| {
                let head = format!("n = {k}");
                if n > 6 {
                    return head;
                }
                let mut text = None;
                if let Some((p, now)) = &mut exact {
                    let list = super::cells(now);
                    if list.iter().all(|c| !c.text.starts_with('約')) {
                        text = Some(tuple(&list));
                        *now = fieldnum::markov::step(n, p, now);
                    }
                }
                if text.is_none() {
                    exact = None;
                }
                format!("{head}: {}", text.unwrap_or_else(|| tuple(&v.iter().map(|x| ((x * 1e4).round() / 1e4).cell()).collect::<Vec<_>>())))
            })
            .collect();
        Run { times, shares: state.2, spots: Vec::new(), texts, last: 0, done: state.0, stride }
    }

    /// 1 本の道すじ: 種と歩の番号だけで決まる乱数で、丸から丸へ
    fn walk(&self, start: &Start, steps: u64) -> Run {
        let n = self.t.n;
        let stride = self.stride(steps);
        let id = name_id("chain");
        let seed = self.seed();
        let first = pick(&start.v, unit(seed, id, 0, 0, 0));
        let key = self.row.key("推移の道すじ");
        let state = match timing::resume::<Walk>(&key) {
            Resumed::Done(w) | Resumed::Paused(w) => w,
            Resumed::Continue(w) => {
                let mut w = w.unwrap_or_else(|| {
                    let mut counts = vec![0; n];
                    counts[first] = 1;
                    Walk { k: 0, at: first, shots: vec![(0, first, counts.clone())], counts }
                });
                let job = timing::job();
                while w.k < steps {
                    w.k += 1;
                    w.at = pick(&self.t.p[w.at * n..(w.at + 1) * n], unit(seed, id, 0, w.k, 0));
                    w.counts[w.at] += 1;
                    if w.k % stride == 0 || w.k == steps {
                        w.shots.push((w.k, w.at, w.counts.clone()));
                    }
                    if w.k % (1 << 16) == 0 && job.out_of_time() {
                        break;
                    }
                }
                w
            }
        };
        timing::save(&key, state.clone(), state.k >= steps);
        // 歩みが短ければ、矢印に沿って動く間のコマも作る
        let between = if stride > 1 { 1 } else { (SHOTS as u64 / steps.max(1)).clamp(1, 6) as usize };
        let mut run = Run { times: vec![0.0], shares: Vec::new(), spots: vec![self.seat(first)], texts: Vec::new(), last: state.at, done: state.k, stride };
        let share = |c: &[u64]| -> Vec<f64> {
            let all = c.iter().sum::<u64>().max(1) as f64;
            c.iter().map(|v| *v as f64 / all).collect()
        };
        let say = |k: u64, at: usize| format!("n = {k}: {}", self.names[at]);
        run.shares.push(share(&state.shots[0].2));
        run.texts.push(say(0, first));
        for w in state.shots.windows(2) {
            let ((_, a, before), (k, b, after)) = (&w[0], &w[1]);
            let path = if between > 1 { self.route(*a, *b) } else { Vec::new() };
            for m in 1..=between {
                let done = m == between;
                run.times.push(if done { *k as f64 } else { (*k - 1) as f64 + m as f64 / between as f64 });
                run.spots.push(if done { self.seat(*b) } else { path[m * (path.len() - 1) / between] });
                run.shares.push(share(if done { after } else { before }));
                run.texts.push(if done { say(*k, *b) } else { format!("n = {}: {} → {}", k - 1, self.names[*a], self.names[*b]) });
            }
        }
        run
    }
}

/// 道すじの途中
#[derive(Clone)]
struct Walk {
    k: u64,
    at: usize,
    counts: Vec<u64>,
    /// コマごとの、歩数・居る所・いた回数
    shots: Vec<(u64, usize, Vec<u64>)>,
}

/// ▶ のコマ
struct Run {
    times: Vec<f64>,
    /// コマごとの、状態の割合
    shares: Vec<Vec<f64>>,
    /// コマごとの、居る所（道すじだけ）
    spots: Vec<P>,
    texts: Vec<String>,
    /// 終わりに居る状態
    last: usize,
    /// 計算した歩数
    done: u64,
    stride: u64,
}

/// 棒の縦の目盛りの上の端（1・0.5・0.2・0.1、…）
fn scale_top(v: f64) -> f64 {
    [1.0, 0.5, 0.2, 0.1, 0.05, 0.02, 0.01].into_iter().rfind(|t| v <= t * (1.0 + 1e-9)).unwrap_or(1.0)
}

/// 折れ線の初めの、点 `c` から長さ `r` までの部分を切り取る
fn cut(path: Vec<P>, c: P, r: f64) -> Vec<P> {
    let Some(k) = (1..path.len()).find(|&k| away(path[k], c) > r) else { return Vec::new() };
    let (a, b) = (path[k - 1], path[k]);
    let (mut lo, mut hi) = (0.0, 1.0);
    for _ in 0..40 {
        let t = 0.5 * (lo + hi);
        if away(add(a, [b[0] - a[0], b[1] - a[1]], t), c) > r { hi = t } else { lo = t }
    }
    let mut out = vec![add(a, [b[0] - a[0], b[1] - a[1]], hi)];
    out.extend_from_slice(&path[k..]);
    out
}

/// 図の置き場所（中心・円の半径・棒を下に置くか）: 覚えたものか、今の表示範囲から
fn room(row: &Row) -> (P, f64, bool) {
    let kept: Option<Vec<&str>> = row.settings.text("mcframe").map(|t| t.split(',').collect());
    if let Some([x, y, s, side]) = kept.as_deref() {
        if let (Ok(x), Ok(y), Ok(s)) = (x.parse::<f64>(), y.parse::<f64>(), s.parse::<f64>()) {
            if x.is_finite() && y.is_finite() && s > 0.0 && s.is_finite() {
                return ([x, y], s, *side == "below");
            }
        }
    }
    let [x0, x1, y0, y1, ..] = row.view;
    // 2D の表示範囲には、画面の外の余白（画面の幅の MARGIN 倍まで）も入っている
    let seen = if row.flat { MARGIN } else { 1.0 };
    let (w, h) = ((x1 - x0) / seen, (y1 - y0) / seen);
    if !(w > 0.0 && h > 0.0 && w.is_finite() && h.is_finite()) {
        return ([0.0, 0.0], 3.0, false);
    }
    let below = w < 1.15 * h;
    // 全体の大きさ（円の半径の何倍か）と、その中での円の中心の位置
    let (wide, tall) = if below { (3.8, 5.6) } else { (6.4, 3.7) };
    let raw = (w / wide).min(h / tall);
    let digit = 10f64.powf(raw.log10().floor() - 1.0);
    let size = (raw / digit).floor() * digit;
    let shift = if below { [0.0, 0.85 * size] } else { [-1.25 * size, 0.0] };
    let tidy = |v: f64| (v / digit).round() * digit;
    ([tidy((x0 + x1) / 2.0 + shift[0]), tidy((y0 + y1) / 2.0 + shift[1])], size, below)
}
