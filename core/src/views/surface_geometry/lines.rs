//! 面の全体に引くもの: 主方向の線（曲率線）の 2 組・臍点・ガウス曲率の符号が変わる境目。

use std::collections::HashMap;

use super::shape::{dot, finite, length, plus, scaled, unit, Kind, Local, Shape, State, V3};
use crate::timing::{self, Resumed};

/// 面の全体に置いた点と三角形（線の始まり・臍点の見当・境目に使う）
#[derive(Clone, Debug, Default)]
pub struct Sheet {
    pub verts: Vec<Option<Local>>,
    pub tris: Vec<[usize; 3]>,
    /// 面の広がり（点の箱の対角線の長さ）
    pub extent: f64,
}

impl Sheet {
    fn new(shape: &Shape, verts: Vec<Option<Local>>, tris: Vec<[usize; 3]>) -> Sheet {
        let mut b = [(f64::INFINITY, f64::NEG_INFINITY); 3];
        for l in verts.iter().flatten().filter(|l| shape.inside(l.at, l.p)) {
            b.iter_mut().zip(l.p).for_each(|(b, v)| *b = (b.0.min(v), b.1.max(v)));
        }
        let extent = length(b.map(|(lo, hi)| (hi - lo).max(0.0)));
        Sheet { verts, tris, extent: if extent > 0.0 { extent } else { shape.size } }
    }

    /// 媒介変数の範囲（陽関数は表示範囲）を n × n に刻む。つながる向きの両端は同じ点が 2 つになる
    pub fn grid(shape: &Shape, range: [(f64, f64); 2], n: usize) -> Sheet {
        let m = n + 1;
        let at: Vec<State> = (0..m * m)
            .map(|k| [(k % m, range[0]), (k / m, range[1])].map(|(i, (a, b))| a + (b - a) * i as f64 / n as f64))
            .map(|[u, v]| [u, v, 0.0])
            .collect();
        let tris = (0..n * n)
            .flat_map(|k| {
                let a = k / n * m + k % n;
                [[a, a + 1, a + m + 1], [a, a + m + 1, a + m]]
            })
            .collect();
        Sheet::new(shape, shape.locals(&at), tris)
    }

    /// 描いたメッシュの頂点（陰関数）
    pub fn mesh(shape: &Shape, points: &[V3], tris: Vec<[usize; 3]>) -> Sheet {
        let at: Vec<Option<State>> = points.iter().map(|p| shape.settle(*p)).collect();
        let good: Vec<State> = at.iter().flatten().copied().collect();
        let mut found = shape.locals(&good).into_iter();
        let verts = at.iter().map(|a| a.and_then(|_| found.next().flatten())).collect();
        Sheet::new(shape, verts, tris)
    }

    /// 点のまわりの曲がりの大きさ: その点の値と、面の真ん中くらいの値の大きいほう（たまたま平らな点でも、波打つ面なら小さく取る）
    pub fn bent(&self, l: &Local) -> f64 {
        let mut all: Vec<f64> = self.verts.iter().flatten().map(Local::size).filter(|v| v.is_finite()).collect();
        let k = all.len() / 2;
        let middle = if all.is_empty() { 0.0 } else { *all.select_nth_unstable_by(k, f64::total_cmp).1 };
        l.size().max(middle).max(1e-300)
    }

    /// この面で見える曲がりの大きさ
    pub fn floor(&self) -> f64 {
        1.0 / self.extent
    }
}

/// 臍点（2 つの主曲率が等しい所）
#[derive(Clone, Debug, PartialEq)]
pub enum Umbilics {
    /// 面の全部（球・平面）
    Everywhere,
    /// 点ごと
    Points(Vec<V3>),
}

pub fn umbilics(shape: &Shape, sheet: &Sheet) -> Umbilics {
    let floor = sheet.floor();
    let seen: Vec<usize> = (0..sheet.verts.len()).filter(|k| sheet.verts[*k].is_some_and(|l| shape.inside(l.at, l.p))).collect();
    let near = |l: &Local| l.split() <= 1e-5 * l.size().max(floor) + 10.0 * l.noise;
    let flat: Vec<usize> = seen.iter().copied().filter(|k| sheet.verts[*k].is_some_and(|l| near(&l))).collect();
    if !seen.is_empty() && flat.len() * 100 >= 99 * seen.len() {
        return Umbilics::Everywhere;
    }
    let mut out: Vec<V3> = Vec::new();
    let mut add = |p: V3| {
        if finite(p) && out.iter().all(|q| length(plus(*q, -1.0, p)) > 4e-3 * sheet.extent) {
            out.push(p);
        }
    };
    // 面の一部がまるごと臍点（球のふたの付いた筒など）なら、その点を並べる
    let patch = flat.len() * 50 >= seen.len();
    if patch {
        flat.iter().for_each(|k| add(sheet.verts[*k].unwrap().p));
    }
    // 差がまわりより小さい頂点から、ニュートン法で 0 の所へ
    let split: Vec<f64> = sheet.verts.iter().map(|l| l.map_or(f64::INFINITY, |l| l.split() / l.size().max(floor))).collect();
    let mut low: Vec<bool> = split.iter().map(|v| *v < 0.5).collect();
    let mut cell = vec![0.0f64; split.len()];
    for t in &sheet.tris {
        for (i, j) in [(0, 1), (1, 2), (2, 0)].map(|(i, j)| (t[i], t[j])) {
            if split[i] < split[j] { low[j] = false } else if split[j] < split[i] { low[i] = false }
            if let (Some(a), Some(b)) = (sheet.verts[i], sheet.verts[j]) {
                let d = length(plus(a.p, -1.0, b.p));
                cell[i] = cell[i].max(d);
                cell[j] = cell[j].max(d);
            }
        }
    }
    for k in (0..split.len()).filter(|k| low[*k] && !(patch && flat.contains(k))) {
        if let Some(l) = sheet.verts[k].and_then(|l| refined(shape, l, 4.0 * cell[k], floor)) {
            if shape.inside(l.at, l.p) {
                add(l.p);
            }
        }
    }
    collapsed(shape, floor).into_iter().for_each(add);
    Umbilics::Points(out)
}

/// 臍点の近くから、差が 0 の点へ。`reach` より遠くへ動いたら、その近くには無い
fn refined(shape: &Shape, start: Local, reach: f64, floor: f64) -> Option<Local> {
    let value = |l: &Local| [0.5 * (l.bend[0] - l.bend[2]), l.bend[1]];
    let mut l = start;
    let small = 1e-5 * reach;
    for _ in 0..60 {
        let v = value(&l);
        if v[0].hypot(v[1]) <= 1e-9 * l.size().max(floor) + l.noise {
            break;
        }
        let along = |w: V3| Some(value(&shape.local(shape.moved(&l, w)?)?));
        let (a, b) = (along(scaled(l.e, small))?, along(scaled(l.g, small))?);
        let j = [[(a[0] - v[0]) / small, (b[0] - v[0]) / small], [(a[1] - v[1]) / small, (b[1] - v[1]) / small]];
        // 最小二乗の 1 歩（重なった 0 では、行列がつぶれかけるので、わずかに足す）
        let (p, q, r) = (j[0][0] * j[0][0] + j[1][0] * j[1][0], j[0][0] * j[0][1] + j[1][0] * j[1][1], j[0][1] * j[0][1] + j[1][1] * j[1][1]);
        let (p, r) = (p + 1e-12 * (p + r), r + 1e-12 * (p + r));
        let det = p * r - q * q;
        let (x, y) = (j[0][0] * v[0] + j[1][0] * v[1], j[0][1] * v[0] + j[1][1] * v[1]);
        let mut move_by = [-(r * x - q * y) / det, -(p * y - q * x) / det];
        let far = move_by[0].hypot(move_by[1]);
        if !far.is_finite() {
            return None;
        }
        if far > 0.25 * reach {
            move_by = move_by.map(|m| m * 0.25 * reach / far);
        }
        l = shape.local(shape.moved(&l, plus(scaled(l.e, move_by[0]), move_by[1], l.g))?)?;
        if length(plus(l.p, -1.0, start.p)) > reach {
            return None;
        }
        if far < 1e-10 * reach {
            break;
        }
    }
    // 端の 1 点に集まる所のすぐそばは、差分の誤差で決められない（[`collapsed`] で見る）
    let sure = l.noise <= 1e-6 * l.size().max(floor);
    (sure && l.umbilic(floor)).then_some(l)
}

/// 範囲の端が 1 点に集まる所（回転面の極）: 差分では見られないので、近づいたときの差で見る
fn collapsed(shape: &Shape, floor: f64) -> Vec<V3> {
    let Kind::Param { range, .. } = &shape.kind else { return Vec::new() };
    poles(shape)
        .into_iter()
        .filter(|&(k, high)| {
            let (lo, hi) = range[k];
            let o = range[1 - k];
            let at = |inner: f64, t: f64| {
                let mut s = [0.0; 3];
                s[k] = if high { hi - inner * (hi - lo) } else { lo + inner * (hi - lo) };
                s[1 - k] = o.0 + t * (o.1 - o.0);
                shape.local(s)
            };
            let split = |inner: f64| [0.13, 0.41, 0.77].into_iter().map(|t| at(inner, t).map_or(f64::INFINITY, |l| l.split() / l.size().max(floor))).fold(0.0, f64::max);
            let (far, near) = (split(2e-2), split(4e-3));
            near < 0.02 && (near < 0.3 * far || near < 1e-4)
        })
        .map(|(k, high)| edge_point(shape, k, high, 0.0))
        .collect()
}

fn edge_point(shape: &Shape, k: usize, high: bool, t: f64) -> V3 {
    let Kind::Param { range, .. } = &shape.kind else { return [f64::NAN; 3] };
    let mut s = [0.0; 3];
    s[k] = if high { range[k].1 } else { range[k].0 };
    s[1 - k] = range[1 - k].0 + t * (range[1 - k].1 - range[1 - k].0);
    shape.places(&[s])[0]
}

/// 1 点に集まっている端: (どちらの媒介変数の端か, 上の端か)
pub fn poles(shape: &Shape) -> Vec<(usize, bool)> {
    if !shape.is_param() {
        return Vec::new();
    }
    [(0, false), (0, true), (1, false), (1, true)]
        .into_iter()
        .filter(|&(k, high)| {
            let p: Vec<V3> = (0..=8).map(|j| edge_point(shape, k, high, j as f64 / 8.0)).collect();
            p.iter().all(|q| length(plus(*q, -1.0, p[0])) <= 1e-9 * shape.size)
        })
        .collect()
}

/// 線 1 本: 点と、その点の法線
#[derive(Clone, Debug)]
pub struct Path {
    /// 0: k₁（大きいほう）の向き、1: k₂ の向き
    pub family: usize,
    pub points: Vec<(V3, V3)>,
}

/// 主方向の線を引く途中
#[derive(Clone, Debug, Default)]
struct Drawn {
    paths: Vec<Path>,
    /// 次に見る始まりの点（組ごとの頂点の番号）
    family: usize,
    next: usize,
}

/// もう引いた線の点（近すぎる線を引かないため）
struct Near {
    cell: f64,
    map: HashMap<[i64; 3], Vec<(V3, V3)>>,
}

impl Near {
    fn new(cell: f64) -> Near {
        Near { cell, map: HashMap::new() }
    }
    fn key(&self, p: V3) -> [i64; 3] {
        p.map(|v| (v / self.cell).floor() as i64)
    }
    fn put(&mut self, p: V3, n: V3) {
        let k = self.key(p);
        self.map.entry(k).or_default().push((p, n));
    }
    /// 距離 d（格子の幅まで）の中に、同じ側の面の線があるか
    fn has(&self, p: V3, n: V3, d: f64) -> bool {
        let k = self.key(p);
        (-1..=1).any(|a| (-1..=1).any(|b| (-1..=1).any(|c| self.map.get(&[k[0] + a, k[1] + b, k[2] + c]).is_some_and(|l| l.iter().any(|(q, m)| length(plus(*q, -1.0, p)) < d && dot(*m, n) > 0.3)))))
    }
}

/// 主方向の線の 2 組。線の間は `gap`。時間を過ぎたら途中まで（同じ頼みで続きから）
pub fn curvature_lines(shape: &Shape, sheet: &Sheet, gap: f64, key: &str) -> Vec<Path> {
    let total = sheet.verts.len();
    let whole = |d: &Drawn| d.family >= 2;
    let drawn = match timing::resume::<Drawn>(key) {
        Resumed::Done(d) | Resumed::Paused(d) => d,
        Resumed::Continue(d) => {
            let mut d = d.unwrap_or_default();
            let job = timing::job();
            let hop = stride(total) as u64;
            while !whole(&d) {
                let mut near = Near::new(gap);
                d.paths.iter().filter(|p| p.family == d.family).for_each(|p| p.points.iter().for_each(|(p, n)| near.put(*p, *n)));
                while d.next < total {
                    // 端から順に始めると線が片側に寄るので、飛び飛びに見る（7919 は素数）
                    let l = sheet.verts[(d.next as u64 * hop % total as u64) as usize];
                    d.next += 1;
                    let Some(l) = l.filter(|l| shape.inside(l.at, l.p) && !l.umbilic(sheet.floor()) && !near.has(l.p, l.n, gap)) else { continue };
                    let points = trace(shape, l, d.family, gap, sheet, &near);
                    points.iter().for_each(|(p, n)| near.put(*p, *n));
                    if points.len() > 2 {
                        d.paths.push(Path { family: d.family, points });
                    }
                    if job.out_of_time() {
                        break;
                    }
                }
                if d.next < total {
                    break;
                }
                (d.family, d.next) = (d.family + 1, 0);
            }
            d
        }
    };
    timing::save(key, drawn.clone(), whole(&drawn));
    if !whole(&drawn) {
        timing::note_unfinished(&format!("主方向の線 {} 本まで", drawn.paths.len()));
    }
    drawn.paths
}

/// 頂点を 1 回ずつ全部見る飛び幅（個数と互いに素）
fn stride(n: usize) -> usize {
    let gcd = |mut a: usize, mut b: usize| {
        while b > 0 {
            (a, b) = (b, a % b);
        }
        a
    };
    let mut s = (n as f64 * 0.618) as usize + 1;
    while gcd(s, n) != 1 {
        s += 1;
    }
    s
}

/// 主方向の線の進む向き: 前の向きに近いほうの符号。向きが決まらなければ `None`
fn along(l: &Local, family: usize, before: V3, floor: f64) -> Option<V3> {
    if l.split() <= 1e-4 * l.size().max(floor) + 10.0 * l.noise {
        return None;
    }
    let d = l.principal().dir[family];
    Some(if dot(d, before) < 0.0 { scaled(d, -1.0) } else { d })
}

/// 点 l を通る主方向の線を両側へ。範囲の端・臍点・ほかの線の近く・1 周した所で止まる
fn trace(shape: &Shape, l: Local, family: usize, gap: f64, sheet: &Sheet, near: &Near) -> Vec<(V3, V3)> {
    let h = (0.2 * gap).min(sheet.extent / 200.0);
    let first = l.principal().dir[family];
    let mut out: Vec<(V3, V3)> = Vec::new();
    for side in [-1.0, 1.0] {
        let run = follow(shape, l, scaled(first, side), h, sheet, family, &mut |p, n| near.has(p, n, 0.5 * gap), 40.0 * sheet.extent);
        if side < 0.0 {
            out = run.0.into_iter().rev().collect();
            out.push((l.p, l.n));
            if run.1 {
                return out;
            }
        } else {
            out.extend(run.0);
        }
    }
    out
}

/// 主方向に沿って進んだ点と、1 周して戻ったか
#[allow(clippy::too_many_arguments)]
fn follow(shape: &Shape, from: Local, dir: V3, h: f64, sheet: &Sheet, family: usize, stop: &mut dyn FnMut(V3, V3) -> bool, most: f64) -> (Vec<(V3, V3)>, bool) {
    let floor = sheet.floor();
    let (mut l, mut w) = (from, dir);
    let mut out = Vec::new();
    let mut gone = 0.0;
    while gone < most {
        let before = w;
        let turn = |l: &Local, _: V3| along(l, family, before, floor).map(|d| (d, [0.0; 3]));
        let Some((next, _)) = shape.step(&l, w, h, &turn) else {
            // 端で値が無くなる・範囲の端が 1 点に集まる所: 端まで縮めて届かせる
            if let Some(p) = to_edge(shape, &l, w, h) {
                out.push((p, l.n));
            }
            break;
        };
        // 急に向きが変わる（臍点のすぐそば）・1 歩が長すぎる所では止まる
        let Some(d) = along(&next, family, w, floor) else { break };
        let gap = length(plus(next.p, -1.0, l.p));
        if dot(d, w) < 0.5 || !(0.5 * h..2.0 * h).contains(&gap) {
            break;
        }
        if !shape.inside(next.at, next.p) {
            if let Some(p) = to_edge(shape, &l, w, h) {
                out.push((p, l.n));
            }
            break;
        }
        gone += h;
        // 始まりの点を通り過ぎた（1 周した）
        let back = plus(from.p, -1.0, next.p);
        if gone > 4.0 * h && length(back) < h && dot(back, d) <= 0.0 && dot(d, dir) > 0.5 {
            out.push((from.p, from.n));
            return (out, true);
        }
        if stop(next.p, next.n) {
            break;
        }
        out.push((next.p, next.n));
        (l, w) = (next, d);
    }
    (out, false)
}

/// 端までの残りを、2 分して届いた点
fn to_edge(shape: &Shape, l: &Local, w: V3, h: f64) -> Option<V3> {
    let (mut lo, mut hi) = (0.0, h);
    let mut best = None;
    for _ in 0..30 {
        let mid = 0.5 * (lo + hi);
        let at = shape.moved(l, scaled(w, mid));
        let p = at.map(|a| (a, shape.places(&[a])[0])).filter(|(a, p)| finite(*p) && shape.inside(*a, *p));
        match p {
            Some((_, p)) => {
                best = Some(p);
                lo = mid;
            }
            None => hi = mid,
        }
    }
    best.filter(|p| length(plus(*p, -1.0, l.p)) < 2.0 * h)
}

/// 点を通る主方向の線 1 本（選んだ点の太い線。ほかの線では止めない）
pub fn through(shape: &Shape, l: Local, family: usize, sheet: &Sheet) -> Path {
    let near = Near::new(sheet.extent);
    Path { family, points: trace(shape, l, family, 0.02 * sheet.extent, sheet, &near) }
}

/// 法断面の曲線: 点 l を通り、法線と向き `dir` を含む平面で切った線を、両側へ長さ `reach` ずつ。
/// 答えは点・法線と、平面の中の横（向き）・縦（法線）の長さ
pub fn section(shape: &Shape, l: &Local, dir: V3, reach: f64) -> (Vec<(V3, V3)>, Vec<[f64; 2]>) {
    const STEPS: usize = 60;
    let across = super::shape::cross(l.n, dir);
    let h = reach / STEPS as f64;
    let run = |sign: f64| {
        let mut out = Vec::new();
        let mut now = *l;
        let mut w = scaled(dir, sign);
        for _ in 0..STEPS {
            let before = w;
            let turn = |q: &Local, _: V3| {
                let d = unit(super::shape::cross(across, q.n))?;
                Some((if dot(d, before) < 0.0 { scaled(d, -1.0) } else { d }, [0.0; 3]))
            };
            let Some((next, _)) = shape.step(&now, w, h, &turn) else { break };
            if !shape.inside(next.at, next.p) {
                break;
            }
            let Some((d, _)) = turn(&next, w) else { break };
            out.push((next.p, next.n));
            (now, w) = (next, d);
        }
        out
    };
    let mut points = run(-1.0);
    points.reverse();
    points.push((l.p, l.n));
    points.extend(run(1.0));
    let flat = points.iter().map(|(p, _)| plus(*p, -1.0, l.p)).map(|d| [dot(d, dir), dot(d, l.n)]).collect();
    (points, flat)
}

/// ガウス曲率の符号が変わる境目: 線分ごとの (点, 法線) の組。符号がはっきり両方あるときだけ
pub fn turning(shape: &Shape, sheet: &Sheet) -> Vec<[(V3, V3); 2]> {
    // 丸めの誤差で 0 の両側に揺れる面（円柱）を拾わない
    let sure = |l: &Local| l.gauss().abs() > (1e-6 * l.size() + 20.0 * l.noise) * l.size();
    let has = |sign: f64| sheet.verts.iter().flatten().filter(|l| shape.inside(l.at, l.p) && sure(l) && l.gauss() * sign > 0.0).count() > 2;
    if !has(1.0) || !has(-1.0) {
        return Vec::new();
    }
    let mut out = Vec::new();
    for t in &sheet.tris {
        let [Some(a), Some(b), Some(c)] = t.map(|k| sheet.verts[k]) else { continue };
        let mut hit: Vec<(V3, V3)> = Vec::new();
        for (p, q) in [(a, b), (b, c), (c, a)] {
            let (x, y) = (p.gauss(), q.gauss());
            if (x > 0.0) != (y > 0.0) {
                let s = x / (x - y);
                let at = plus(scaled(p.p, 1.0 - s), s, q.p);
                if let Some(n) = unit(plus(scaled(p.n, 1.0 - s), s, q.n)) {
                    hit.push((at, n));
                }
            }
        }
        let shown = hit.iter().all(|(p, _)| shape.within.as_ref().is_none_or(|d| (0..3).all(|k| p[k] >= d.lo[k] && p[k] <= d.hi[k])));
        if let ([p, q], true) = (hit.as_slice(), shown) {
            out.push([*p, *q]);
        }
    }
    out
}
