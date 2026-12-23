//! 曲線・三角形を、写した先が滑らかになるまで細かくして写す。
//!
//! 曲線は、区間の真ん中の点の像が弦から離れるか、弦が長すぎれば二分する。小窓の外だけにある区間は分けない。
//! 何回分けても弦が長いままなら、値が跳ぶ所（$\sqrt z$ の枝の切れ目など）なので線を切る。

use super::PlaneMap;
use crate::equation::Plot;
use crate::eval::{as_real, Program};
use num_complex::Complex64 as C;

type P = [f64; 2];

/// 二分する回数の上限（曲線）
const DEPTH: u32 = 12;
/// 二分する回数の上限（三角形の辺）
const FILL_DEPTH: u32 = 5;
const NONE: P = [f64::NAN; 2];

/// 小窓の範囲と、細かさの目安
pub struct Window {
    /// 分ける範囲（小窓の周りを少し広げたもの）
    near: [f64; 4],
    /// 曲がりの許し
    tol: f64,
    /// これより遠い像は描かない（無限遠）
    far: f64,
}

impl Window {
    pub fn new(r: [f64; 4]) -> Window {
        let (w, h) = (r[1] - r[0], r[3] - r[2]);
        let size = w.max(h);
        let reach = r.iter().fold(0.0f64, |a, v| a.max(v.abs()));
        Window { near: [r[0] - w / 2.0, r[1] + w / 2.0, r[2] - h / 2.0, r[3] + h / 2.0], tol: 1e-3 * size, far: 1e3 * (size + reach) }
    }

    /// 点の並びを囲む長方形が、小窓の近くに掛かるか
    fn meets(&self, list: &[P]) -> bool {
        let span = |k: usize| list.iter().fold((f64::INFINITY, f64::NEG_INFINITY), |(a, b), p| (a.min(p[k]), b.max(p[k])));
        let ((a, b), (c, d)) = (span(0), span(1));
        a <= self.near[1] && b >= self.near[0] && c <= self.near[3] && d >= self.near[2]
    }

    fn shown(&self, p: P) -> bool {
        p[0].is_finite() && p[1].is_finite() && p[0].abs().max(p[1].abs()) <= self.far
    }
}

pub fn distance(a: P, b: P) -> f64 {
    (a[0] - b[0]).hypot(a[1] - b[1])
}

/// 点 p と線分 ab の距離
pub fn to_segment(p: P, a: P, b: P) -> f64 {
    let d = [b[0] - a[0], b[1] - a[1]];
    let n = d[0] * d[0] + d[1] * d[1];
    let t = if n > 0.0 { (((p[0] - a[0]) * d[0] + (p[1] - a[1]) * d[1]) / n).clamp(0.0, 1.0) } else { 0.0 };
    distance(p, [a[0] + t * d[0], a[1] + t * d[1]])
}

/// 範囲を n 等分した点
pub fn even((a, b): (f64, f64), n: usize) -> Vec<f64> {
    (0..=n).map(|k| if k == n { b } else { a + (b - a) * k as f64 / n as f64 }).collect()
}

/// 線の後ろに、切れ目を入れてつなぐ
pub fn append(line: &mut Vec<P>, more: Vec<P>) {
    if !line.is_empty() && !more.is_empty() {
        line.push(NONE);
    }
    line.extend(more);
}

/// 曲線 `source`（パラメータの列 → 点の列）を写した点の列（切れ目は NaN）。`at` は初めの標本のパラメータ（小さい順）
pub fn curve(map: &PlaneMap, source: &dyn Fn(&[f64]) -> Vec<P>, at: Vec<f64>, pane: &Window) -> Vec<P> {
    if at.len() < 2 {
        return Vec::new();
    }
    let mut list: Vec<(f64, P)> = at.iter().copied().zip(map.at(&source(&at))).collect();
    // 分ける必要のある区間か（区間の番号ごと。新しくできた区間だけを次に調べる）
    let mut open = vec![true; list.len() - 1];
    for _ in 0..DEPTH {
        let asked: Vec<usize> = (0..open.len()).filter(|&k| open[k]).collect();
        if asked.is_empty() {
            break;
        }
        let mids: Vec<f64> = asked.iter().map(|&k| 0.5 * (list[k].0 + list[k + 1].0)).collect();
        let found = map.at(&source(&mids));
        let mut next = Vec::with_capacity(list.len() + asked.len());
        let mut wants = Vec::with_capacity(list.len() + asked.len());
        let mut m = 0;
        for k in 0..list.len() {
            next.push(list[k]);
            if k == open.len() {
                break;
            }
            if open[k] {
                let (a, b, c) = (list[k].1, found[m], list[k + 1].1);
                let split = split(a, b, c, pane);
                if split || pane.shown(b) {
                    next.push((mids[m], b));
                    wants.extend([split; 2]);
                } else {
                    wants.push(false);
                }
                m += 1;
            } else {
                wants.push(false);
            }
        }
        (list, open) = (next, wants);
    }
    // まだ長い弦は、値が跳ぶ所
    let mut out: Vec<P> = Vec::with_capacity(list.len());
    for k in 0..list.len() {
        let p = list[k].1;
        let gap = k > 0 && open[k - 1] && distance(list[k - 1].1, p) > 8.0 * pane.tol;
        if (gap || !pane.shown(p)) && out.last().is_some_and(|q| q[0].is_finite()) {
            out.push(NONE);
        }
        if pane.shown(p) {
            out.push(p);
        }
    }
    while out.last().is_some_and(|q| !q[0].is_finite()) {
        out.pop();
    }
    out
}

/// 区間 a–c を、真ん中 b で分けるか
fn split(a: P, b: P, c: P, pane: &Window) -> bool {
    let known: Vec<P> = [a, b, c].into_iter().filter(|p| pane.shown(*p)).collect();
    match known.len() {
        0 => false,
        3 => pane.meets(&known) && (to_segment(b, a, c) > pane.tol || distance(a, c) > 16.0 * pane.tol && uneven(a, b, c)),
        // 端の片方が無限遠・値の無い所: 際まで寄せる
        _ => pane.meets(&known),
    }
}

/// 真ん中の像が、弦の真ん中から大きく外れるか（跳ぶ所では、端の片方に寄る）
fn uneven(a: P, b: P, c: P) -> bool {
    let (p, q) = (distance(a, b), distance(b, c));
    p.max(q) > 3.0 * p.min(q)
}

/// 写す前と写した後の三角形
pub struct Cell {
    pub from: [P; 3],
    pub to: [P; 3],
}

/// 三角形の並びを写す。写した先の辺が曲がるものは分ける
pub fn triangles(map: &PlaneMap, list: Vec<[P; 3]>, pane: &Window) -> Vec<Cell> {
    let corners: Vec<P> = list.iter().flatten().copied().collect();
    let to = map.at(&corners);
    let mut work: Vec<Cell> = list.into_iter().zip(to.chunks_exact(3)).map(|(from, t)| Cell { from, to: [t[0], t[1], t[2]] }).collect();
    let mut out = Vec::new();
    for depth in 0..=FILL_DEPTH {
        // 小窓に掛からないものは描かない
        work.retain(|c| {
            let known: Vec<P> = c.to.into_iter().filter(|p| pane.shown(*p)).collect();
            !known.is_empty() && pane.meets(&known)
        });
        let mids: Vec<P> = work.iter().flat_map(|c| [0, 1, 2].map(|k| middle(c.from[k], c.from[(k + 1) % 3]))).collect();
        let seen = map.at(&mids);
        let mut next = Vec::new();
        for (c, (m, s)) in work.into_iter().zip(mids.chunks_exact(3).zip(seen.chunks_exact(3))) {
            let whole = c.to.iter().chain(s).all(|p| pane.shown(*p));
            let bent = !whole || (0..3).any(|k| distance(s[k], middle(c.to[k], c.to[(k + 1) % 3])) > 3.0 * pane.tol);
            if !bent {
                out.push(c);
            } else if depth == FILL_DEPTH {
                // 値の跳ぶ所・無限遠をまたぐものは捨てる
                let longest = (0..3).map(|k| distance(c.to[k], c.to[(k + 1) % 3])).fold(0.0, f64::max);
                if whole && longest < 100.0 * pane.tol {
                    out.push(c);
                }
            } else {
                let ([a, b, d], [p, q, r]) = (c.from, c.to);
                next.push(Cell { from: [a, m[0], m[2]], to: [p, s[0], s[2]] });
                next.push(Cell { from: [m[0], b, m[1]], to: [s[0], q, s[1]] });
                next.push(Cell { from: [m[2], m[1], d], to: [s[2], s[1], r] });
                next.push(Cell { from: [m[0], m[1], m[2]], to: [s[0], s[1], s[2]] });
            }
        }
        work = next;
    }
    out
}

fn middle(a: P, b: P) -> P {
    [0.5 * (a[0] + b[0]), 0.5 * (a[1] + b[1])]
}

/// 写す前の曲線 1 本
pub enum Path {
    /// 点をつないだ線（陰関数の曲線・領域の縁など）。パラメータは点の番号
    Line(Vec<P>),
    /// 式の分かる曲線 $(x(t), y(t))$
    Exact { parts: [Program; 2], range: (f64, f64) },
}

impl Path {
    /// パラメータの範囲
    pub fn range(&self) -> (f64, f64) {
        match self {
            Path::Line(p) => (0.0, (p.len() - 1) as f64),
            Path::Exact { range, .. } => *range,
        }
    }

    /// 初めの標本のパラメータ
    pub fn samples(&self) -> Vec<f64> {
        match self {
            Path::Line(p) => (0..p.len()).map(|k| k as f64).collect(),
            Path::Exact { range, .. } => even(*range, 256),
        }
    }

    pub fn at(&self, s: &[f64]) -> Vec<P> {
        match self {
            Path::Line(p) => s
                .iter()
                .map(|&s| {
                    let k = (s.max(0.0) as usize).min(p.len() - 2);
                    let f = s - k as f64;
                    [0, 1].map(|j| p[k][j] + f * (p[k + 1][j] - p[k][j]))
                })
                .collect(),
            Path::Exact { parts, .. } => {
                let one = |p: &Program| {
                    let mut out = vec![C::new(0.0, 0.0); s.len()];
                    p.eval_batch(&[s], &mut out);
                    out.into_iter().map(as_real).collect::<Vec<_>>()
                };
                one(&parts[0]).into_iter().zip(one(&parts[1])).map(|(x, y)| [x, y]).collect()
            }
        }
    }

    pub fn image(&self, map: &PlaneMap, pane: &Window) -> Vec<P> {
        curve(map, &|s| self.at(s), self.samples(), pane)
    }
}

/// 媒介変数の式が分かる曲線（点は除く）なら、式のままの曲線の並び
pub fn exact_curves(plot: &Plot, range: (f64, f64)) -> Option<Vec<Path>> {
    if plot.is_point() {
        return None;
    }
    match plot {
        Plot::Curve { sets, vars } if vars.len() == 1 => {
            let range = crate::expand::param_range(&vars[0]).unwrap_or(range);
            sets.iter().map(|s| Some(Path::Exact { parts: [s.first()?.clone(), s.get(1)?.clone()], range })).collect()
        }
        Plot::ComplexPlane { inner, .. } => exact_curves(inner, range),
        _ => None,
    }
}

/// 線の端の点に番号を付ける。`tol` より近い点は同じ番号（返すのは、線ごとの [始め, 終わり]）
fn number_ends(runs: &[Vec<P>], tol: f64) -> Vec<[usize; 2]> {
    use std::collections::HashMap;
    let mut seen: Vec<P> = Vec::new();
    let mut cells: HashMap<[i64; 2], Vec<usize>> = HashMap::new();
    let mut number = |p: P| {
        let at = p.map(|v| (v / tol).floor() as i64);
        let near = (-1..=1).flat_map(|i| (-1..=1).map(move |j| [at[0].saturating_add(i), at[1].saturating_add(j)]));
        if let Some(k) = near.filter_map(|c| cells.get(&c)).flatten().copied().find(|&k| distance(seen[k], p) <= tol) {
            return k;
        }
        seen.push(p);
        cells.entry(at).or_default().push(seen.len() - 1);
        seen.len() - 1
    };
    runs.iter().map(|r| [number(r[0]), number(r[r.len() - 1])]).collect()
}

/// 端の点が同じ線をつなぐ（陰関数の曲線は、短い線の並びで届く）。曲線が格子の点をちょうど通ると、
/// そこの極く短い線が抜けて端の数がそろわないので、線の長さの 1/1000 までのずれは同じ点と見る
pub fn join(mut runs: Vec<Vec<P>>) -> Vec<Vec<P>> {
    let mut steps: Vec<f64> = runs.iter().flat_map(|r| r.windows(2).map(|w| distance(w[0], w[1]))).filter(|d| *d > 0.0).collect();
    if steps.is_empty() {
        return Vec::new();
    }
    let half = steps.len() / 2;
    let tol = 1e-3 * *steps.select_nth_unstable_by(half, f64::total_cmp).1;
    let long = |r: &Vec<P>| r.iter().any(|p| distance(*p, r[0]) > tol);
    runs.retain(long);
    let ends = number_ends(&runs, tol);
    let mut at: Vec<Vec<usize>> = Vec::new();
    for (k, e) in ends.iter().enumerate() {
        for &n in e {
            if at.len() <= n {
                at.resize(n + 1, Vec::new());
            }
            at[n].push(k);
        }
    }
    // つなぐのは、2 本だけが出会う端（枝分かれの点ではつながない）
    let partner = |n: usize, k: usize| (at[n].len() == 2).then(|| at[n].iter().copied().find(|j| *j != k)).flatten();
    let mut used = vec![false; runs.len()];
    let mut out = Vec::new();
    for start in 0..runs.len() {
        if used[start] {
            continue;
        }
        used[start] = true;
        let mut line = std::collections::VecDeque::from(runs[start].clone());
        // 線の両端の番号
        let mut tips = ends[start];
        for back in [false, true] {
            let mut last = start;
            let tip = usize::from(!back);
            while let Some(k) = partner(tips[tip], last).filter(|k| !used[*k]) {
                used[k] = true;
                last = k;
                let r = &runs[k];
                let ahead = ends[k][0] == tips[tip];
                tips[tip] = ends[k][usize::from(ahead)];
                let rest: Vec<P> = if ahead { r[1..].to_vec() } else { r[..r.len() - 1].iter().rev().copied().collect() };
                for q in rest {
                    if back { line.push_front(q) } else { line.push_back(q) }
                }
            }
        }
        let mut line: Vec<P> = line.into();
        // 一周して戻ったら、ちょうど閉じる
        if tips[0] == tips[1] && line.len() > 2 {
            let n = line.len();
            line[n - 1] = line[0];
        }
        out.push(line);
    }
    out
}
