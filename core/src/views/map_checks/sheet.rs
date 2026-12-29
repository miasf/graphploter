//! 領域の三角形を細かくして写したもの（[`Sheet`]）と、その上の量: $\iint\lvert\det DF\rvert$・$\iint\det DF$・$\det DF=0$ の線。
//!
//! 分けるかは辺ごとに決めるので、となりの三角形と必ず同じ所で分かれる（写した先にすき間ができない）。

use super::{distance, middle, P};
use crate::views::image_pane::{Bend, PlaneMap};
use std::collections::HashMap;

/// 領域の大きさを、辺の長さの上限の何倍にするか
const GRAIN: f64 = 80.0;
/// 写した先の辺の曲がりの許し（像の大きさとの比）
const BEND: f64 = 2e-5;
/// 三角形の数の目安。これを超えたら、もう分けない（細かさだけが変わる）
const ENOUGH: usize = 150_000;
/// 分ける回数
const ROUNDS: usize = 9;

pub struct Sheet {
    /// 写す前の頂点と、写した先（値が無ければ NaN）
    pub from: Vec<P>,
    pub to: Vec<P>,
    pub bend: Vec<Bend>,
    pub cells: Vec<[u32; 3]>,
    /// 領域・像の大きさ（囲む長方形の対角線）
    pub size: f64,
    pub reach: f64,
    /// 値の無い所か、像が果てしなく伸びる所（極）があるか
    pub broken: bool,
    /// 値が跳ぶ所（枝の切れ目）をまたぐ三角形か。写した先がすき間を埋めてしまうので、枚数には数えない
    pub torn: Vec<bool>,
    /// 値の無い所のまわりまで調べきれたか（[`Sheet::within`]。ほかはいつも真）
    pub sure: bool,
}

/// 点の並びを囲む長方形の対角線（有限な点だけ）
pub fn diagonal(list: &[P]) -> f64 {
    let mut r = [f64::INFINITY, f64::NEG_INFINITY, f64::INFINITY, f64::NEG_INFINITY];
    for p in list.iter().filter(|p| p[0].is_finite() && p[1].is_finite()) {
        r = [r[0].min(p[0]), r[1].max(p[0]), r[2].min(p[1]), r[3].max(p[1])];
    }
    if r[0] > r[1] { 0.0 } else { (r[1] - r[0]).hypot(r[3] - r[2]) }
}

fn finite(p: &P) -> bool {
    p[0].is_finite() && p[1].is_finite()
}

/// 極のまわりで、見る範囲の大きさの何倍より遠い像を捨てるか
const FAR: f64 = 4.0;
/// 見る範囲だけを調べるときの、曲がりの許し
const NEAR_BEND: f64 = 1e-4;

impl Sheet {
    /// 領域の全体。極か値の無い所があれば、像の `window` の範囲に写る所だけ
    pub fn whole_or_within(map: &PlaneMap, list: &[[P; 3]], window: &[f64; 4]) -> Option<Sheet> {
        match Sheet::new(map, list)? {
            s if s.broken => Sheet::within(map, list, window),
            s => Some(s),
        }
    }

    pub fn new(map: &PlaneMap, list: &[[P; 3]]) -> Option<Sheet> {
        Self::build(map, list, None)
    }

    /// 像の `window` の範囲に写る所だけ。極のまわりの、像の遠い三角形は捨てる
    pub fn within(map: &PlaneMap, list: &[[P; 3]], window: &[f64; 4]) -> Option<Sheet> {
        Self::build(map, list, Some(window))
    }

    fn build(map: &PlaneMap, list: &[[P; 3]], window: Option<&[f64; 4]>) -> Option<Sheet> {
        // 同じ場所の頂点は 1 つの番号に
        let mut number: HashMap<[u64; 2], u32> = HashMap::new();
        let mut from: Vec<P> = Vec::new();
        let mut cells: Vec<[u32; 3]> = Vec::new();
        for t in list {
            let c = t.map(|p| {
                let p = p.map(|v| if v == 0.0 { 0.0 } else { v });
                *number.entry(p.map(f64::to_bits)).or_insert_with(|| {
                    from.push(p);
                    from.len() as u32 - 1
                })
            });
            if c[0] != c[1] && c[1] != c[2] && c[2] != c[0] {
                cells.push(c);
            }
        }
        let size = diagonal(&from);
        if cells.is_empty() || !(size > 0.0 && size.is_finite()) {
            return None;
        }
        let mut to = map.at(&from);
        let (rounds, enough, least) = if window.is_some() { (26, 200_000, 1e-7) } else { (ROUNDS, ENOUGH, 1.0 / 2000.0) };
        let frame = window.map(|w| ([0.5 * (w[0] + w[1]), 0.5 * (w[2] + w[3])], (w[1] - w[0]).hypot(w[3] - w[2])));
        let away = |p: &P| frame.is_some_and(|(c, d)| finite(p) && distance(*p, c) > FAR * d);
        let mut settled = false;
        for _ in 0..rounds {
            if cells.len() >= enough {
                break;
            }
            // 捨てた所のまわりは、もう分けない
            if frame.is_some() {
                cells.retain(|c| !c.iter().all(|k| away(&to[*k as usize])) || c.iter().any(|k| distance(from[*k as usize], from[c[0] as usize]) > 1.01 * size / GRAIN));
            }
            let reach = frame.map_or_else(|| diagonal(&to), |f| f.1);
            let mut edges: HashMap<(u32, u32), u32> = HashMap::new();
            let mut order: Vec<(u32, u32)> = Vec::new();
            for c in &cells {
                for k in 0..3 {
                    let e = edge(c[k], c[(k + 1) % 3]);
                    edges.entry(e).or_insert_with(|| {
                        order.push(e);
                        u32::MAX
                    });
                }
            }
            let mids: Vec<P> = order.iter().map(|e| middle(from[e.0 as usize], from[e.1 as usize])).collect();
            let seen = map.at(&mids);
            let mut any = false;
            for (e, (m, s)) in order.iter().zip(mids.iter().zip(&seen)) {
                let (a, b) = (e.0 as usize, e.1 as usize);
                let long = distance(from[a], from[b]) > size / GRAIN;
                let ends = [&to[a], &to[b], s];
                // 跳び（枝の切れ目）は、まわりの傾きに比べて長い弦。それ以上寄せても同じ
                let gap = distance(from[a], from[b]);
                let off = distance(*s, middle(to[a], to[b]));
                let known = ends.into_iter().all(finite);
                let bent = match frame {
                    None => known && off > BEND * reach && gap > least * size,
                    Some(_) if !known => !(finite(s) && away(s) && (away(&to[a]) || away(&to[b]))) && gap > least * size,
                    Some((c, d)) => {
                        // 見る範囲から離れた所は、三角形が範囲へ掛からないだけの粗さでよい
                        let far = ends.into_iter().all(|p| distance(*p, c) > 1.2 * d);
                        let rough = off > if far { 0.1 * distance(to[a], to[b]) } else { NEAR_BEND * reach };
                        let any = ends.into_iter().any(|p| away(p));
                        rough && !ends.into_iter().all(|p| away(p)) && gap > if any { least * size } else { size / 8000.0 }
                    }
                };
                if long || bent {
                    edges.insert(*e, from.len() as u32);
                    from.push(*m);
                    to.push(*s);
                    any = true;
                }
            }
            if !any {
                settled = true;
                break;
            }
            cells = cells.iter().flat_map(|c| cut(*c, [0, 1, 2].map(|k| edges[&edge(c[k], c[(k + 1) % 3])]))).collect();
        }
        let mut sure = true;
        if frame.is_some() {
            // 値の無い頂点のまわりが遠くへ行ききっていれば極。そうでなければ、調べきれていない
            cells.retain(|c| {
                let far = c.iter().filter(|k| away(&to[**k as usize])).count();
                let none = c.iter().filter(|k| !finite(&to[**k as usize])).count();
                if none > 0 && far + none < 3 {
                    sure = false;
                }
                none == 0 && far < 3
            });
            sure &= settled;
            // 使う頂点だけにする
            let mut now = vec![u32::MAX; from.len()];
            let (mut kept, mut seen) = (Vec::new(), Vec::new());
            for k in cells.iter_mut().flatten() {
                let old = *k as usize;
                if now[old] == u32::MAX {
                    now[old] = kept.len() as u32;
                    kept.push(from[old]);
                    seen.push(to[old]);
                }
                *k = now[old];
            }
            (from, to) = (kept, seen);
            if cells.is_empty() {
                return None;
            }
        }
        let bend = map.bend(&from);
        // 極: 像の大きさが、ふつうの点の像の広がりから桁違いに外れる
        let mut far: Vec<f64> = to.iter().filter(|p| finite(p)).map(|p| p[0].hypot(p[1])).collect();
        let missing = far.len() < to.len();
        let mut broken = missing;
        if !far.is_empty() {
            let n = far.len();
            let top = far.iter().copied().fold(0.0, f64::max);
            let usual = *far.select_nth_unstable_by(n * 9 / 10, f64::total_cmp).1;
            broken |= top > 1e3 * usual && top > 1e-300;
        }
        let reach = frame.map_or_else(|| diagonal(&to), |f| f.1);
        let torn = cells
            .iter()
            .map(|c| {
                (0..3).any(|k| {
                    let (a, b) = (c[k] as usize, c[(k + 1) % 3] as usize);
                    let (jump, step) = (distance(to[a], to[b]), distance(from[a], from[b]));
                    let steep = bend[a].axes()[0].max(bend[b].axes()[0]);
                    jump > 1e-3 * reach && step <= size / 200.0 && steep.is_finite() && steep * step < 0.1 * jump
                })
            })
            .collect::<Vec<bool>>();
        if frame.is_some() && sure {
            // いちばん細かい辺でもまだ曲がっている所（e^{1/z} の 0 のまわりのように、果てしなく細かく振れる）は、調べきれていない
            let short: Vec<(usize, usize)> = cells
                .iter()
                .zip(&torn)
                .filter(|c| !c.1)
                .flat_map(|(c, _)| [0, 1, 2].map(|k| (c[k] as usize, c[(k + 1) % 3] as usize)))
                .filter(|(a, b)| a < b && distance(from[*a], from[*b]) <= size / 1000.0 && distance(to[*a], to[*b]) > 1e-3 * reach)
                // 極のそばの、見る範囲から遠い所の粗さは、範囲の中の枚数に効かない
                .filter(|(a, b)| frame.is_some_and(|(c, d)| distance(to[*a], c).min(distance(to[*b], c)) < d))
                .collect();
            let mids = map.at(&short.iter().map(|(a, b)| middle(from[*a], from[*b])).collect::<Vec<_>>());
            sure = short.iter().zip(&mids).all(|((a, b), m)| finite(m) && distance(*m, middle(to[*a], to[*b])) <= 0.2 * distance(to[*a], to[*b]));
        }
        Some(Sheet { from, to, bend, cells, size, reach, broken, torn, sure })
    }

    /// 値のある三角形の (写す前, 写した後)
    pub fn pairs(&self) -> Vec<([P; 3], [P; 3])> {
        self.cells.iter().zip(&self.torn).filter(|c| !c.1).map(|(c, _)| (c.map(|k| self.from[k as usize]), c.map(|k| self.to[k as usize]))).filter(|c| c.1.iter().all(finite)).collect()
    }

    /// $\det DF$ の、丸めの誤差と言える大きさ
    pub fn tiny(&self) -> f64 {
        let top = self.bend.iter().map(|b| b.axes()[0]).filter(|v| v.is_finite()).fold(0.0, f64::max);
        1e-13 * top * top
    }

    /// $\left(\iint\lvert\det DF\rvert,\ \iint\det DF\right)$。符号の変わる三角形は、細かく分けて足す
    pub fn integrals(&self, map: &PlaneMap) -> (f64, f64) {
        // 4 次まで正確な 6 点の公式
        const A: [(f64, f64); 2] = [(0.445_948_490_915_965, 0.223_381_589_678_011), (0.091_576_213_509_771, 0.109_951_743_655_322)];
        let mut work: Vec<[P; 3]> = self.cells.iter().map(|c| c.map(|k| self.from[k as usize])).collect();
        let (mut whole, mut signed) = (0.0, 0.0);
        for depth in 0..=5 {
            let points: Vec<P> = work
                .iter()
                .flat_map(|t| {
                    A.into_iter().flat_map(move |(a, _)| {
                        let b = 1.0 - 2.0 * a;
                        [[b, a, a], [a, b, a], [a, a, b]].map(|w| [0, 1].map(|j| w[0] * t[0][j] + w[1] * t[1][j] + w[2] * t[2][j]))
                    })
                })
                .collect();
            let dets: Vec<f64> = map.bend(&points).iter().map(|b| b.det()).collect();
            let mut next = Vec::new();
            for (t, d) in work.iter().zip(dets.chunks_exact(6)) {
                let mixed = d.iter().any(|v| *v > 0.0) && d.iter().any(|v| *v < 0.0);
                if mixed && depth < 5 {
                    let m = [middle(t[0], t[1]), middle(t[1], t[2]), middle(t[2], t[0])];
                    next.extend([[t[0], m[0], m[2]], [m[0], t[1], m[1]], [m[2], m[1], t[2]], [m[0], m[1], m[2]]]);
                    continue;
                }
                let area = 0.5 * ((t[1][0] - t[0][0]) * (t[2][1] - t[0][1]) - (t[1][1] - t[0][1]) * (t[2][0] - t[0][0])).abs();
                for (k, v) in d.iter().enumerate().filter(|(_, v)| v.is_finite()) {
                    let w = area * A[k / 3].1;
                    whole += w * v.abs();
                    signed += w * v;
                }
            }
            if next.is_empty() {
                break;
            }
            work = next;
        }
        (whole, signed)
    }

    /// $\det DF$ の符号が変わる線（写す前の点の並び）
    pub fn folds(&self, map: &PlaneMap) -> Vec<Vec<P>> {
        let tiny = self.tiny();
        let det: Vec<f64> = self.bend.iter().map(|b| b.det()).map(|v| if v.abs() <= tiny { 0.0 } else { v }).collect();
        // 三角形の中に正と負の頂点の両方がある所だけ。ちょうど 0 の頂点は正の側と見る（u = 0 が格子の線に乗るとき）が、
        // 0 の頂点のまわりに正の所が無ければ（−u² のように触れるだけ）、符号は変わらない
        let mut lifted = vec![false; det.len()];
        for c in &self.cells {
            if c.iter().any(|k| det[*k as usize] > 0.0) {
                c.iter().for_each(|k| lifted[*k as usize] = true);
            }
        }
        let mut edges: HashMap<(u32, u32), usize> = HashMap::new();
        let mut order: Vec<(u32, u32)> = Vec::new();
        let mut parts: Vec<[usize; 2]> = Vec::new();
        for c in &self.cells {
            let v = c.map(|k| det[k as usize]);
            let above = (0..3).any(|k| v[k] >= 0.0 && lifted[c[k] as usize]);
            if v.iter().any(|v| !v.is_finite()) || !above || v.iter().all(|v| *v >= 0.0) {
                continue;
            }
            let ends: Vec<usize> = (0..3)
                .filter(|&k| (v[k] >= 0.0) != (v[(k + 1) % 3] >= 0.0))
                .map(|k| {
                    let e = edge(c[k], c[(k + 1) % 3]);
                    *edges.entry(e).or_insert_with(|| {
                        order.push(e);
                        order.len() - 1
                    })
                })
                .collect();
            if let [a, b] = ends[..] {
                parts.push([a, b]);
            }
        }
        // 辺の上で、符号の変わる所を二分法で詰める
        let mut low: Vec<P> = order.iter().map(|e| if det[e.0 as usize] >= 0.0 { self.from[e.1 as usize] } else { self.from[e.0 as usize] }).collect();
        let mut high: Vec<P> = order.iter().map(|e| if det[e.0 as usize] >= 0.0 { self.from[e.0 as usize] } else { self.from[e.1 as usize] }).collect();
        for _ in 0..34 {
            let mid: Vec<P> = low.iter().zip(&high).map(|(a, b)| middle(*a, *b)).collect();
            for (k, b) in map.bend(&mid).iter().enumerate() {
                if b.det() >= 0.0 { high[k] = mid[k] } else { low[k] = mid[k] }
            }
        }
        join(&high, &parts)
    }

    /// ふつうの伸び（像の大きさ ÷ 領域の大きさ）
    pub fn slope(&self) -> f64 {
        self.reach / self.size
    }

    /// 符号を変えずに $\det DF=0$ になる点（$z^3$ の 0、$(u^3,v)$ の線 $u=0$ の上の点）と、そこの $DF$:
    /// $\lvert\det DF\rvert$ がまわりの頂点より小さい頂点から、だんだん狭く探す
    pub fn touches(&self, map: &PlaneMap) -> Vec<(P, Bend)> {
        let det: Vec<f64> = self.bend.iter().map(|b| b.det()).collect();
        // ふつうの大きさ（小さい順の 9 割の所）。値の無い点のまわりだけ桁違いに大きい（log z の 0）と、いちばん大きい値では 0 と見る基準が緩くなる
        let mut sizes: Vec<f64> = det.iter().map(|v| v.abs()).filter(|v| v.is_finite()).collect();
        if sizes.is_empty() {
            return Vec::new();
        }
        let at = sizes.len() * 9 / 10;
        let top = *sizes.select_nth_unstable_by(at, f64::total_cmp).1;
        let mut least: Vec<bool> = det.iter().map(|v| v.is_finite()).collect();
        for c in &self.cells {
            let v = c.map(|k| det[k as usize]);
            // 符号の変わる所は折り目の線が受け持つ
            let mixed = v.iter().any(|v| *v > 0.0) && v.iter().any(|v| *v < 0.0);
            let low = v.iter().map(|v| v.abs()).fold(f64::INFINITY, f64::min);
            for k in 0..3 {
                if mixed || !(v[k].abs() <= low) {
                    least[c[k] as usize] = false;
                }
            }
        }
        let start: Vec<usize> = (0..det.len()).filter(|&k| least[k] && det[k].abs() < 0.05 * top).collect();
        let mut at: Vec<P> = start.iter().map(|&k| self.from[k]).collect();
        let mut best: Vec<f64> = start.iter().map(|&k| det[k].abs()).collect();
        let sign: Vec<f64> = start.iter().map(|&k| det[k].signum()).collect();
        let mut turned = vec![false; at.len()];
        let mut h = self.size / GRAIN;
        for _ in 0..44 {
            let tries: Vec<P> = at.iter().flat_map(|p| (0..8).map(move |k| (std::f64::consts::FRAC_PI_4 * k as f64).sin_cos()).map(move |(s, c)| [p[0] + h * c, p[1] + h * s])).collect();
            let seen = map.bend(&tries);
            for k in 0..at.len() {
                for j in 0..8 {
                    let v = seen[8 * k + j].det();
                    // まわりで符号が変われば、折り目のそば
                    turned[k] |= v * sign[k] < -1e-9 * top;
                    if v.abs() < best[k] {
                        (best[k], at[k]) = (v.abs(), tries[8 * k + j]);
                    }
                }
            }
            h *= 0.6;
        }
        let near = self.size / GRAIN;
        let mut out: Vec<P> = Vec::new();
        for k in 0..at.len() {
            if !turned[k] && best[k] <= 1e-9 * top && !out.iter().any(|q| distance(*q, at[k]) < 0.3 * near) {
                out.push(at[k]);
            }
        }
        let bend = map.bend(&out);
        out.into_iter().zip(bend).collect()
    }
}

fn edge(a: u32, b: u32) -> (u32, u32) {
    (a.min(b), a.max(b))
}

/// 三角形を、辺の真ん中の番号（分けない辺は `u32::MAX`）で分ける
fn cut(c: [u32; 3], m: [u32; 3]) -> Vec<[u32; 3]> {
    const NO: u32 = u32::MAX;
    match m.map(|k| k != NO) {
        [false, false, false] => vec![c],
        [true, true, true] => vec![[c[0], m[0], m[2]], [m[0], c[1], m[1]], [m[2], m[1], c[2]], m],
        hit => {
            // 分ける辺が 1 本か 2 本: 回して、1 本なら 0 番、2 本なら 0・1 番の辺にする
            let k = (0..3).find(|&k| hit[k] && !hit[(k + 2) % 3]).unwrap_or(0);
            let (a, b, d) = (c[k], c[(k + 1) % 3], c[(k + 2) % 3]);
            let (p, q) = (m[k], m[(k + 1) % 3]);
            if hit[(k + 1) % 3] { vec![[a, p, d], [p, q, d], [p, b, q]] } else { vec![[a, p, d], [p, b, d]] }
        }
    }
}

/// 端の番号の対をつないで、折れ線にする
fn join(points: &[P], parts: &[[usize; 2]]) -> Vec<Vec<P>> {
    let mut near: Vec<Vec<usize>> = vec![Vec::new(); points.len()];
    for (k, p) in parts.iter().enumerate() {
        p.iter().for_each(|e| near[*e].push(k));
    }
    let mut used = vec![false; parts.len()];
    let mut out = Vec::new();
    // 先に端（1 本だけ・3 本以上の所）から、残りは輪
    let starts: Vec<usize> = (0..points.len()).filter(|&k| near[k].len() != 2).chain(0..points.len()).collect();
    for s in starts {
        while let Some(&first) = near[s].iter().find(|k| !used[**k]) {
            let (mut line, mut at, mut part) = (vec![points[s]], s, first);
            loop {
                used[part] = true;
                at = if parts[part][0] == at { parts[part][1] } else { parts[part][0] };
                line.push(points[at]);
                if near[at].len() != 2 {
                    break;
                }
                match near[at].iter().find(|k| !used[**k]) {
                    Some(k) => part = *k,
                    None => break,
                }
            }
            out.push(line);
        }
    }
    out
}
