//! 細い形が「無い」と示す（区間の計算）・いちばん深い点を探す。

use super::slope::Slopes;
use super::{lerp, norm, sub, P3};
use crate::eval::Program;
use crate::mesh::Domain;

/// [`dive`] で点を探す所: 始めの点 `base` と、動かす向き `axes`（1〜3 本）。点は base + Σ uₖ axesₖ（0 ≤ uₖ ≤ 1）
#[derive(Clone)]
pub(crate) struct Place {
    pub base: P3,
    pub axes: Vec<P3>,
    /// 三角形（u₀ + u₁ ≤ 1）
    pub triangle: bool,
    /// 探し始める所
    pub start: [f64; 3],
    /// まわりの符号（1 か −1）。この符号の逆の値の点を探す
    pub sign: f64,
}

impl Place {
    /// 箱（幅のある向きだけを動かす）
    pub fn of_box(lo: P3, hi: P3, sign: f64) -> Place {
        let axes: Vec<P3> = (0..3)
            .filter(|&a| hi[a] > lo[a])
            .map(|a| {
                let mut d = [0.0; 3];
                d[a] = hi[a] - lo[a];
                d
            })
            .collect();
        Place { base: lo, axes, triangle: false, start: [0.5; 3], sign }
    }

    pub fn at(&self, u: [f64; 3]) -> P3 {
        let mut p = self.base;
        for (d, u) in self.axes.iter().zip(u) {
            for c in 0..3 {
                p[c] += u * d[c];
            }
        }
        p
    }

    /// 向き `a` に動かせる範囲（ほかの向きは今のまま）
    fn range(&self, u: [f64; 3], a: usize) -> f64 {
        if self.triangle && a < 2 {
            (1.0 - u[1 - a]).max(0.0)
        } else {
            1.0
        }
    }
}

/// 1 つの向きに初めに調べる点の数
const PROBES: usize = 9;
/// 黄金分割の回数
const STEPS: usize = 40;
/// 向きを一巡りする回数の上限
const TURNS: usize = 4;

/// それぞれの所で、`sign` × G がいちばん小さい点（座標の向きに 1 本ずつ、黄金分割で探す。折れ目のある式でもよい）。
/// 戻り値は、点の u と、`sign` × G の値（値の無い点しか無ければ ∞）
/// `first` なら、反対の符号の点が見つかった所は、一巡りでやめる
pub(crate) fn dive(g: &Program, places: &[Place], first: bool) -> Vec<([f64; 3], f64)> {
    let mut value = crate::system::values_of(g);
    let mut eval = |pts: &[(usize, [f64; 3])]| -> Vec<f64> {
        let at: Vec<P3> = pts.iter().map(|&(k, u)| places[k].at(u)).collect();
        value(&at).into_iter().zip(pts).map(|(v, &(k, _))| if v.is_nan() { f64::INFINITY } else { places[k].sign * v }).collect()
    };
    let starts: Vec<(usize, [f64; 3])> = places.iter().enumerate().map(|(k, p)| (k, p.start)).collect();
    let v = eval(&starts);
    let mut best: Vec<([f64; 3], f64)> = starts.iter().zip(v).map(|(&(_, u), v)| (u, v)).collect();
    let mut live: Vec<usize> = (0..places.len()).collect();
    for turn in 0..TURNS {
        let before: Vec<f64> = live.iter().map(|&k| best[k].1).collect();
        for a in 0..3 {
            let on: Vec<usize> = live.iter().copied().filter(|&k| a < places[k].axes.len()).collect();
            if on.is_empty() {
                continue;
            }
            let with = |u: [f64; 3], x: f64| {
                let mut u = u;
                u[a] = x;
                u
            };
            let ends: Vec<f64> = on.iter().map(|&k| places[k].range(best[k].0, a)).collect();
            let mut pts = Vec::with_capacity(on.len() * PROBES);
            for (&k, &end) in on.iter().zip(&ends) {
                for i in 0..PROBES {
                    pts.push((k, with(best[k].0, end * i as f64 / (PROBES - 1) as f64)));
                }
            }
            let v = eval(&pts);
            // いちばん小さい点の両脇を挟む（今の点のほうが小さければ、その両脇）
            let mut span: Vec<(f64, f64)> = Vec::with_capacity(on.len());
            for (j, (&k, &end)) in on.iter().zip(&ends).enumerate() {
                let mine = &v[j * PROBES..(j + 1) * PROBES];
                let i = (0..PROBES).min_by(|&p, &q| mine[p].total_cmp(&mine[q])).unwrap_or(0);
                let step = end / (PROBES - 1) as f64;
                let c = if mine[i] < best[k].1 {
                    best[k] = (with(best[k].0, step * i as f64), mine[i]);
                    step * i as f64
                } else {
                    best[k].0[a]
                };
                span.push(((c - step).max(0.0), (c + step).min(end)));
            }
            let r = 0.5 * (5f64.sqrt() - 1.0);
            let inner = |(l, h): (f64, f64)| (h - r * (h - l), l + r * (h - l));
            let firsts: Vec<(usize, [f64; 3])> = on.iter().zip(&span).flat_map(|(&k, &s)| [(k, with(best[k].0, inner(s).0)), (k, with(best[k].0, inner(s).1))]).collect();
            let mut pair: Vec<[f64; 2]> = eval(&firsts).chunks_exact(2).map(|c| [c[0], c[1]]).collect();
            for _ in 0..STEPS {
                let mut next = Vec::with_capacity(on.len());
                let mut left = Vec::with_capacity(on.len());
                for (j, &k) in on.iter().enumerate() {
                    let (x, y) = inner(span[j]);
                    let l = pair[j][0] <= pair[j][1];
                    if l {
                        span[j].1 = y;
                    } else {
                        span[j].0 = x;
                    }
                    let (x, y) = inner(span[j]);
                    left.push(l);
                    next.push((k, with(best[k].0, if l { x } else { y })));
                }
                for (j, v) in eval(&next).into_iter().enumerate() {
                    pair[j] = if left[j] { [v, pair[j][0]] } else { [pair[j][1], v] };
                }
            }
            for (j, &k) in on.iter().enumerate() {
                let (x, y) = inner(span[j]);
                let (x, v) = if pair[j][0] <= pair[j][1] { (x, pair[j][0]) } else { (y, pair[j][1]) };
                if v < best[k].1 {
                    best[k] = (with(best[k].0, x), v);
                }
            }
        }
        if turn + 1 < TURNS {
            live = live.into_iter().zip(before).filter(|&(k, b)| best[k].1 < b - 1e-9 * b.abs() && !(first && best[k].1 < 0.0)).map(|(k, _)| k).collect();
            if live.is_empty() {
                break;
            }
        }
    }
    best
}

/// a から b へ符号の変わる線分の上の、G = 0 の点
pub(crate) fn crossing(g: &Program, ends: &[(P3, P3)]) -> Vec<P3> {
    let mut value = crate::system::values_of(g);
    let all: Vec<P3> = ends.iter().flat_map(|e| [e.0, e.1]).collect();
    let v = value(&all);
    // 中（G ≤ 0）の端から外の端へ
    let ends: Vec<(P3, P3, f64, f64)> = ends.iter().zip(v.chunks_exact(2)).map(|(&(a, b), v)| if v[0] <= 0.0 { (a, b, v[0], v[1]) } else { (b, a, v[1], v[0]) }).collect();
    let t = crate::system::edge_cuts(&ends, &mut value, 40);
    ends.iter().zip(t).map(|(e, t)| lerp(e.0, e.1, t)).collect()
}

/// 1 本の式の、箱の中の細い形を探す
pub(crate) struct Search<'a> {
    g: &'a Program,
    slopes: &'a Slopes,
    /// 残りの手間（区間の計算の回数）
    left: usize,
    /// 動かせる座標（平面の上だけで探すときは 2 つ）
    free: [bool; 3],
    /// 上限に当たって、決められなかった所がある
    pub unsure: bool,
}

/// 値の大きさに対する丸めの見積もり。これより小さい値は 0 とみなす
pub(crate) const ROUND: f64 = 1e-13;

/// 箱を半分ずつ分ける回数の上限（始めの大きさの 2¹⁵ 分の 1 まで。手間の上限のほうが先に来ることが多い）
const LEVELS: i32 = 16;

/// 片の付かなかった小さい箱
pub(crate) type Leaf = (P3, P3);

impl<'a> Search<'a> {
    /// `work` は命令の数の上限
    pub fn new(g: &'a Program, slopes: &'a Slopes, work: usize) -> Search<'a> {
        Search { g, slopes, left: work / slopes.cost(), free: [true; 3], unsure: false }
    }

    /// 箱の中に、値の符号が 2 度変わる線が無いと示せない小さい箱（どの辺も `size` 以下）の列。
    /// 値が 0 をまたがない箱と、動かせる向き（幅のある向き）のどれかで値が増えるだけ・減るだけの箱は除く。
    /// 値の範囲が分からない箱（極・定義されない所）は、分けても分からなければ除く（今までの探し方に任せる）
    pub fn leaves(&mut self, from: Vec<Leaf>, size: f64) -> Vec<Leaf> {
        let mut out = Vec::new();
        let mut level = from;
        while !level.is_empty() {
            let mut next = Vec::new();
            for (lo, hi) in level {
                if self.left == 0 {
                    self.unsure = true;
                    return out;
                }
                self.left -= 1;
                let wide: Vec<usize> = (0..3).filter(|&a| hi[a] - lo[a] > size * (1.0 + 1e-9)).collect();
                match self.slopes.bound(lo, hi) {
                    Some(b) => {
                        let away = b.value.lo > 0.0 || b.value.hi < 0.0;
                        if away || (0..3).any(|a| hi[a] > lo[a] && b.slope[a].has_sign()) {
                            continue;
                        }
                        if wide.is_empty() {
                            out.push((lo, hi));
                            continue;
                        }
                    }
                    None if wide.is_empty() => continue,
                    None => {}
                }
                let mut parts = vec![(lo, hi)];
                for a in wide {
                    let m = 0.5 * (lo[a] + hi[a]);
                    parts = parts
                        .into_iter()
                        .flat_map(|(l, h)| {
                            let (mut h1, mut l2) = (h, l);
                            h1[a] = m;
                            l2[a] = m;
                            [(l, h1), (l2, h)]
                        })
                        .collect();
                }
                next.extend(parts);
            }
            level = next;
        }
        out
    }

    /// 表示範囲の中の、G = 0 の細い形の面の上の点（格子の 1 マス `h` ほどごとに、両側の 2 つ）と、そこでの細さ（いちばん深い点までの距離）
    pub fn hidden(&mut self, dom: Domain, h: f64) -> Vec<(P3, f64)> {
        self.thin(vec![off_grid(dom.lo, dom.hi, h)], h).into_iter().flat_map(|w| [(w.sides[0], norm(sub(w.sides[0], w.deep))), (w.sides[1], norm(sub(w.sides[1], w.deep)))]).collect()
    }

    /// 細い形（どれかの座標の向きに、両側の面までが `size` より近い所）。`size` ごとの箱で始めて、片の付かない箱は半分ずつ分ける。
    /// 太い形・交わる面・尖った先のまわりの箱は、分けるうちに片が付くか、両側の面が見つからない
    pub fn thin(&mut self, from: Vec<Leaf>, size: f64) -> Vec<Thin> {
        self.free = [0, 1, 2].map(|a| from.iter().any(|(lo, hi)| hi[a] > lo[a]));
        let mut open = self.leaves(from, size);
        let mut found = Vec::new();
        for deeper in 1..=LEVELS {
            if open.is_empty() {
                break;
            }
            let (thin, mixed, rest) = self.sort(&open, size);
            found.extend(thin);
            // 符号の混ざった箱が最後まで残るのは、尖った先・面の交わる所。そろった箱は、無いと示せるまで分ける
            let mixed = if deeper < 4 { mixed } else { Vec::new() };
            if deeper == LEVELS {
                self.unsure |= !rest.is_empty();
                break;
            }
            open = self.leaves(rest.into_iter().chain(mixed).collect(), size * 0.5f64.powi(deeper));
        }
        self.slender(found, size)
    }

    /// 太い部分のすぐそば（尖った先・2 つの面が交わる線のまわり）を除く: 深い点から、まわりの `size` の箱のうち全部の角が同じ符号の箱まで、
    /// まっすぐ同じ符号のまま行ければ、そこは格子から見えている形の一部
    fn slender(&self, found: Vec<Thin>, size: f64) -> Vec<Thin> {
        if found.is_empty() {
            return found;
        }
        let free: Vec<usize> = self.free.iter().enumerate().filter(|(_, f)| **f).map(|(a, _)| a).collect();
        let mut value = crate::system::values_of(self.g);
        // まわりの 4 × 4 × 4 の点（平面の上では 6 × 6）
        let wide = if free.len() == 3 { 4usize } else { 6 };
        let grid = wide.pow(free.len() as u32);
        let spot = |p: P3, k: usize, shift: f64| {
            let mut q = p;
            for (i, &a) in free.iter().enumerate() {
                q[a] += size * ((k / wide.pow(i as u32) % wide) as f64 - 0.5 * (wide - 1) as f64 + shift);
            }
            q
        };
        let deep = value(&found.iter().map(|w| w.deep).collect::<Vec<_>>());
        let mut fat: Vec<(usize, P3)> = Vec::new();
        for (part, first) in found.chunks(4096).zip((0..).step_by(4096)) {
            let pts: Vec<P3> = part.iter().flat_map(|w| (0..grid).map(move |k| (w.deep, k))).map(|(p, k)| spot(p, k, 0.0)).collect();
            let v = value(&pts);
            for j in 0..part.len() {
                let same = |k: usize| v[j * grid + k] * deep[first + j] > 0.0;
                for k in (0..grid).filter(|&k| (0..free.len()).all(|i| k / wide.pow(i as u32) % wide < wide - 1)) {
                    let corner = |c: usize| (0..free.len()).map(|i| (c >> i & 1) * wide.pow(i as u32)).sum::<usize>();
                    if (0..1 << free.len()).all(|c| same(k + corner(c))) {
                        fat.push((first + j, spot(part[j].deep, k, 0.5)));
                    }
                }
            }
        }
        const STEPS: usize = 24;
        let line: Vec<P3> = fat.iter().flat_map(|&(j, q)| (1..=STEPS).map(move |s| (j, q, s))).map(|(j, q, s)| lerp(found[j].deep, q, s as f64 / STEPS as f64)).collect();
        let v = value(&line);
        let mut seen = vec![false; found.len()];
        for (&(j, _), v) in fat.iter().zip(v.chunks_exact(STEPS)) {
            seen[j] |= v.iter().all(|x| x * deep[j] > 0.0);
        }
        found.into_iter().zip(seen).filter(|(_, s)| !s).map(|(w, _)| w).collect()
    }

    /// 箱ごとに、細い形・角の符号がそろわず細い形も見つからない箱・片の付かなかった箱（0 に触れるだけと分かったものは除く）
    fn sort(&self, open: &[Leaf], size: f64) -> (Vec<Thin>, Vec<Leaf>, Vec<Leaf>) {
        let corners: Vec<P3> = open.iter().flat_map(|(lo, hi)| (0..8).map(move |k| [0, 1, 2].map(|a| if k >> a & 1 == 0 { lo[a] } else { hi[a] }))).collect();
        let v = crate::system::values_of(self.g)(&corners);
        // 角の符号がそろわない箱の、角から外へ箱の半分・1 つ分だけ離れた点: 同じ符号なら、その側は太い（格子から見えている）
        let across: Vec<usize> = (0..open.len()).filter(|&k| (0..8).any(|c| v[8 * k + c] > 0.0) && (0..8).any(|c| v[8 * k + c] < 0.0)).collect();
        let outer: Vec<P3> = across
            .iter()
            .flat_map(|&k| (0..16).map(move |i| (k, i % 8, if i < 8 { 0.5 } else { 1.0 })))
            .map(|(k, c, t)| {
                let (lo, hi) = open[k];
                [0, 1, 2].map(|a| corners[8 * k + c][a] + t * if c >> a & 1 == 0 { lo[a] - hi[a] } else { hi[a] - lo[a] })
            })
            .collect();
        let w = crate::system::values_of(self.g)(&outer);
        let mut fat = vec![[false; 2]; open.len()];
        for (j, &k) in across.iter().enumerate() {
            for c in 0..8 {
                let x = v[8 * k + c];
                if x * w[16 * j + c] > 0.0 && x * w[16 * j + 8 + c] > 0.0 {
                    fat[k][(x > 0.0) as usize] = true;
                }
            }
        }
        // 探す所と、箱の番号・角の符号がそろっているか・値の大きさ
        let (mut places, mut from) = (Vec::new(), Vec::new());
        for (k, (lo, hi)) in open.iter().enumerate() {
            let v = &v[8 * k..8 * k + 8];
            let big = v.iter().filter(|x| x.is_finite()).fold(0.0f64, |m, x| m.max(x.abs()));
            // 丸めほどの値は、0 に触れているだけとみなす
            let has = |s: f64| v.iter().any(|&x| x.is_finite() && s * x > ROUND * big);
            let (plus, minus) = (has(1.0), has(-1.0));
            // `sign` のまわりから探すのは、その逆の符号の深い点。逆の側が太ければ探さない
            for (sign, on) in [(1.0, plus), (-1.0, minus)] {
                if on && !(plus && minus && fat[k][(sign < 0.0) as usize]) {
                    places.push(Place::of_box(*lo, *hi, sign));
                    from.push((k, plus && minus, big));
                }
            }
        }
        let mut found = Vec::new();
        let mut state = vec![0u8; open.len()];
        let dived = dive(self.g, &places, true);
        let mut ask = Vec::new();
        for (j, &(u, v)) in dived.iter().enumerate() {
            let (k, both, big) = from[j];
            if v < -ROUND * big {
                // 箱の縁でない向き（深い点がその向きの途中にある）
                let mut inner = [false; 3];
                for (i, a) in (0..3).filter(|&a| open[k].1[a] > open[k].0[a]).enumerate() {
                    inner[a] = !both || (u[i] > 1e-3 && u[i] < 1.0 - 1e-3);
                }
                ask.push((places[j].at(u), places[j].sign, inner));
                state[k] |= if both { 1 } else { 0 };
            } else if both {
                state[k] |= 1;
            } else if v > 1e-7 * big {
                state[k] |= 2;
            }
        }
        found.extend(self.walls(&ask, size).into_iter().flatten());
        let pick = |s: u8| open.iter().zip(&state).filter(|(_, x)| **x == s).map(|(l, _)| *l).collect();
        (found, pick(1), pick(2))
    }

    /// 深い点から、座標の向き（許す向きだけ）に両側へ進んで、どちらも `size` より近くで符号が変わる向きのうち、いちばん細い向きの両側の面
    fn walls(&self, from: &[(P3, f64, [bool; 3])], size: f64) -> Vec<Option<Thin>> {
        const HOPS: usize = 16;
        let mut value = crate::system::values_of(self.g);
        let step = |k: usize| size * 4f64.powi(k as i32 + 1 - HOPS as i32);
        let mut pts = Vec::with_capacity(from.len() * 6 * HOPS);
        for (p, _, _) in from {
            for a in 0..3 {
                for s in [1.0, -1.0] {
                    for k in 0..HOPS {
                        let mut q = *p;
                        q[a] += s * step(k);
                        pts.push(q);
                    }
                }
            }
        }
        let v = value(&pts);
        let mut ends = Vec::new();
        let mut at = Vec::new();
        for (j, (p, sign, inner)) in from.iter().enumerate() {
            // まわりの符号に戻る、いちばん近い所
            let back = |d: usize| (0..HOPS).find(|&k| sign * v[(6 * j + d) * HOPS + k] > 0.0);
            let best = (0..3).filter(|&a| inner[a]).filter_map(|a| Some((back(2 * a)?.max(back(2 * a + 1)?), a))).min();
            let Some((_, a)) = best else { continue };
            for d in [2 * a, 2 * a + 1] {
                let k = back(d).unwrap_or(0);
                let base = (6 * j + d) * HOPS + k;
                ends.push((if k == 0 { *p } else { pts[base - 1] }, pts[base]));
            }
            at.push(j);
        }
        let q = crossing(self.g, &ends);
        let mut out = vec![None; from.len()];
        for (q, j) in q.chunks_exact(2).zip(at) {
            out[j] = Some(Thin { deep: from[j].0, sides: [q[0], q[1]] });
        }
        out
    }
}

/// 見つけた細い形: いちばん深い点と、両側の面の上の点
#[derive(Clone, Copy, Debug)]
pub(crate) struct Thin {
    pub deep: P3,
    pub sides: [P3; 2],
}

/// 箱を、辺ごとに少しずつ違う長さだけ外へ広げる。半分ずつ分けた箱の面が、きりのよい座標（穴の軸など）に乗らないように
pub(crate) fn off_grid(lo: P3, hi: P3, h: f64) -> Leaf {
    let (mut l, mut r) = (lo, hi);
    for (a, (x, y)) in [(0.213, 0.347), (0.171, 0.271), (0.339, 0.123)].into_iter().enumerate() {
        if hi[a] > lo[a] {
            l[a] -= x * h;
            r[a] += y * h;
        }
    }
    (l, r)
}
