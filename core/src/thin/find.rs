//! 細い形が「無い」と示す（区間の計算）・いちばん深い点を探す。

use super::slope::Slopes;
use super::{lerp, P3};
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
/// `first` なら、反対の符号の点が見つかった所は、そこでやめる（有るか無いかだけを知りたいとき）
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
            let on: Vec<usize> = live.iter().copied().filter(|&k| a < places[k].axes.len() && !(first && best[k].1 < 0.0)).collect();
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
    /// 上限に当たって、決められなかった所がある
    pub unsure: bool,
}

/// 片の付かなかった小さい箱
pub(crate) type Leaf = (P3, P3);

impl<'a> Search<'a> {
    /// `work` は命令の数の上限
    pub fn new(g: &'a Program, slopes: &'a Slopes, work: usize) -> Search<'a> {
        Search { g, slopes, left: work / slopes.cost(), unsure: false }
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

    /// 表示範囲の中の、G = 0 の細い形の面の上の点（格子の 1 マス `h` ほどごとに 1 つ）。面が箱の角をまたいで見えている所の点も入る
    pub fn hidden(&mut self, dom: Domain, h: f64) -> Vec<P3> {
        let mut open = self.leaves(vec![(dom.lo, dom.hi)], h);
        let mut found = Vec::new();
        for deeper in 0..4 {
            if open.is_empty() {
                break;
            }
            let (ends, rest) = self.flips(&open);
            found.extend(crossing(self.g, &ends));
            open = if deeper < 3 { self.leaves(rest, h * 0.5f64.powi(deeper + 1)) } else { rest };
        }
        // 1/8 マスまで分けても、反対の符号の点が無いとは言えない所
        self.unsure |= !open.is_empty();
        found
    }

    /// 箱ごとに、符号の違う 2 点。見つからない箱は、0 に触れるだけと分かったものを除いて返す
    pub fn flips(&self, open: &[Leaf]) -> (Vec<(P3, P3)>, Vec<Leaf>) {
        let corners: Vec<P3> = open.iter().flat_map(|(lo, hi)| (0..8).map(move |k| [0, 1, 2].map(|a| if k >> a & 1 == 0 { lo[a] } else { hi[a] }))).collect();
        let v = crate::system::values_of(self.g)(&corners);
        let mut ends = Vec::new();
        let (mut places, mut from, mut scale, mut around) = (Vec::new(), Vec::new(), Vec::new(), Vec::new());
        for (k, (lo, hi)) in open.iter().enumerate() {
            let v = &v[8 * k..8 * k + 8];
            let Some(first) = (0..8).find(|&c| v[c].is_finite()) else { continue };
            match (0..8).find(|&c| v[c].is_finite() && (v[c] <= 0.0) != (v[first] <= 0.0)) {
                Some(c) => ends.push((corners[8 * k + first], corners[8 * k + c])),
                None => {
                    places.push(Place::of_box(*lo, *hi, if v[first] <= 0.0 { -1.0 } else { 1.0 }));
                    from.push(k);
                    around.push(corners[8 * k + first]);
                    scale.push(v.iter().filter(|x| x.is_finite()).fold(0.0f64, |m, x| m.max(x.abs())));
                }
            }
        }
        let mut rest = Vec::new();
        for (j, (u, v)) in dive(self.g, &places, true).into_iter().enumerate() {
            let p = &places[j];
            if v < 0.0 {
                ends.push((p.at(u), around[j]));
            } else if v > 1e-7 * scale[j] {
                rest.push(open[from[j]]);
            }
        }
        (ends, rest)
    }
}
