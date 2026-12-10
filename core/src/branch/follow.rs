//! 経路に沿って値を続ける（文書 1 `docs/plan-riemann-topology.md` の R5）。軌跡の L7（交点で決まる点）と、
//! 複素積分の Z5（多価関数を経路に沿って続ける）から使う公開の入口と、R2・R3 が使う値の集合の対応（[`match_sets`]）。
//!
//! - [`follow`]・[`continue_along`]: 値の集合（[`ValueSet`]）の 1 つの値を、経路（複素数の点の列。点のあいだは線分）に沿って、
//!   となりの点の一番近い値を選んで続ける。**並びの番号では追わない**（方程式の根は点ごとに並びが変わる。R4）。
//!   1 歩で続ける値が「その値とほかの値の間隔の最小（両方の点の小さいほう）」の [`STEP`] 倍以上動くなら、区間を二分して点を足す
//!   （区間の 2⁻²⁴ まで。計画 R5 の「あいまいな所は自動で細かくする」）。打ち切っていない関数は、値の重心（一価）を引いてから比べる（R2・R3 と同じ）
//! - 値の数が変わる集合（L7: 判別式が負になると 2 → 0）: 有限でない値は「その点に無い値」。続けている値が無くなる所・
//!   ほかの値と合流する所（判別式の零点）では、そこまで詰めて止まり、止まった所（[`Stop`]）を返す
//! - 打ち切った関数（$\log$ の仲間）: 続けている値が窓の端の枝に来たら、その枝を真ん中にして窓を作り直す（[`ValueSet::recenter`]）。
//!   $\log z$ を何周しても $2\pi i$ ずつ増える（R3 の申し送り: 窓をそのままにすると、1 周で端の値が窓から出る）
//! - [`follow_all`]: 全部の値を続けた入れ替わり（R3 の [`super::monodromy::monodromy`] はこの経路が円の場合）。
//!   全部の値が両方の点の値の最小の間隔の [`STEP`] 倍より動かないときだけ対応を信じる（R3 と同じ）
//!
//! [`match_sets`] は R2 のメッシュの辺の対応と、R3 の円・輪の 1 歩の対応の両方が使う（差の小さい組から貪欲に採り、
//! 互いに一番近い組か（`clear`）を返す。R0 で決めた形）。

use super::ValueSet;
use num_complex::Complex64 as C;
use std::f64::consts::TAU;
use std::sync::Arc;

/// 1 歩で値が動いてよい量（値の最小の間隔との比。計画 R3）
pub(crate) const STEP: f64 = 0.25;
/// 二分の回数の上限（区間を 2⁻²⁴ まで細かくする）
pub(crate) const MAX_ROUNDS: usize = 24;
/// 枝の数の上限（[`super::MAX_BRANCHES`]）
pub(crate) const MAXB: usize = super::MAX_BRANCHES;
/// [`follow`]・[`follow_all`] で計算する値の数の上限（点の数 × 値の数。Z5 の 4096 点 × 64 枚の 32 倍）
const FOLLOW_BUDGET: usize = 1 << 23;
/// [`follow`] が経路の点の値をまとめて計算する数
const CHUNK: usize = 512;
const NAN: C = C::new(f64::NAN, f64::NAN);

// ---- 値の集合の対応（R2・R3 で共通） ----

/// 値の集合の対応。`perm[k]` = p[k] に対応する q の番号。`clear[k]` = その組が互いに一番近い（R0）
#[derive(Clone, Copy)]
pub(crate) struct Match {
    pub perm: [u8; MAXB],
    pub clear: [bool; MAXB],
}

impl Match {
    pub fn inverse(&self, n: usize) -> Match {
        let mut m = Match { perm: [0; MAXB], clear: [false; MAXB] };
        for k in 0..n {
            let l = self.perm[k] as usize;
            m.perm[l] = k as u8;
            m.clear[l] = self.clear[k];
        }
        m
    }
}

/// 2 つの値の集合（同じ数。[`MAXB`] まで）の対応: 差の小さい組から貪欲に採る（R0）。全部の組が互いに一番近ければ、並べ替えずに済ませる
/// （貪欲法でも同じ組になる）。差は `p[k] − q[l] − off`（`off` は 2 つの集合の重心の差。打ち切った関数は 0）
pub(crate) fn match_sets(p: &[C], q: &[C], off: C) -> Match {
    let n = p.len();
    let mut m = Match { perm: [0; MAXB], clear: [false; MAXB] };
    if n == 1 {
        m.clear[0] = true;
        return m;
    }
    let inf = f64::INFINITY;
    let (mut bq, mut d1, mut d2) = ([0u8; MAXB], [inf; MAXB], [inf; MAXB]);
    let (mut bp, mut e1, mut e2) = ([0u8; MAXB], [inf; MAXB], [inf; MAXB]);
    for k in 0..n {
        for l in 0..n {
            let d = (p[k] - q[l] - off).norm_sqr();
            if d < d1[k] {
                d2[k] = d1[k];
                d1[k] = d;
                bq[k] = l as u8;
            } else if d < d2[k] {
                d2[k] = d;
            }
            if d < e1[l] {
                e2[l] = e1[l];
                e1[l] = d;
                bp[l] = k as u8;
            } else if d < e2[l] {
                e2[l] = d;
            }
        }
    }
    // 全部の組が互いに一番近い（貪欲法でも同じ組になり、どれも「互いに一番近い」）
    if (0..n).all(|k| {
        let l = bq[k] as usize;
        bp[l] as usize == k && d1[k] < d2[k] && e1[l] < e2[l]
    }) {
        for k in 0..n {
            m.perm[k] = bq[k];
            m.clear[k] = true;
        }
        return m;
    }
    // 貪欲法（差の小さい組から、まだ使っていない番号の組を採る）
    let d = |k: usize, l: usize| (p[k] - q[l] - off).norm_sqr();
    let mut pairs: Vec<(f64, u8, u8)> = Vec::with_capacity(n * n);
    for k in 0..n {
        for l in 0..n {
            pairs.push((d(k, l), k as u8, l as u8));
        }
    }
    pairs.sort_unstable_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)).then(a.2.cmp(&b.2)));
    let (mut used_p, mut used_q) = ([false; MAXB], [false; MAXB]);
    for &(dkl, k, l) in &pairs {
        let (k, l) = (k as usize, l as usize);
        if !used_p[k] && !used_q[l] {
            used_p[k] = true;
            used_q[l] = true;
            m.perm[k] = l as u8;
            m.clear[k] = (0..n).all(|j| j == l || dkl < d(k, j)) && (0..n).all(|j| j == k || dkl < d(j, l));
        }
    }
    m
}

pub(crate) fn finite(z: C) -> bool {
    z.re.is_finite() && z.im.is_finite()
}

pub(crate) fn all_finite(v: &[C]) -> bool {
    v.iter().all(|z| finite(*z))
}

/// 値の集合の、値どうしの差の最小（有限でない値は除く）
pub(crate) fn min_gap(set: &[C]) -> f64 {
    let mut g = f64::INFINITY;
    for (k, a) in set.iter().enumerate() {
        for b in &set[k + 1..] {
            g = g.min((a - b).norm_sqr());
        }
    }
    g.sqrt()
}

/// 一番近い値の番号と距離（有限でない値は選ばない。全部有限でなければ距離は無限大）
pub(crate) fn nearest(set: &[C], w: C) -> (usize, f64) {
    let mut best = (0, f64::INFINITY);
    for (k, v) in set.iter().enumerate() {
        let d = (v - w).norm_sqr();
        if d < best.1 {
            best = (k, d);
        }
    }
    (best.0, best.1.sqrt())
}

/// 値 `set[k]` とほかの有限な値との間隔の最小（ほかに無ければ無限大）
fn gap_of(set: &[C], k: usize) -> f64 {
    let mut g = f64::INFINITY;
    for (j, v) in set.iter().enumerate() {
        if j != k {
            g = g.min((v - set[k]).norm_sqr());
        }
    }
    g.sqrt()
}

// ---- 全部の値を続ける（R3 の円・輪と [`follow_all`]） ----

/// 経路に沿って続けた値の入れ替わり
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Loop {
    /// `perm[k]` = 始めの値 k が、終わりの点で移った値の番号
    pub perm: Vec<usize>,
    /// `jumped[k]` = 始めの値 k を続ける途中で、窓の外へ出た（打ち切った関数だけ）
    pub jumped: Vec<bool>,
}

impl Loop {
    pub(crate) fn identity(n: usize) -> Loop {
        Loop { perm: (0..n).collect(), jumped: vec![false; n] }
    }

    /// 先に self、続けて `next` をたどる
    pub(crate) fn then(&self, next: &Loop) -> Loop {
        let perm = self.perm.iter().map(|&k| next.perm[k]).collect();
        let jumped = self.perm.iter().zip(&self.jumped).map(|(&k, &j)| j || next.jumped[k]).collect();
        Loop { perm, jumped }
    }

    /// 逆向きにたどる
    pub(crate) fn inverse(&self) -> Loop {
        let n = self.perm.len();
        let mut perm = vec![0; n];
        let mut jumped = vec![false; n];
        for k in 0..n {
            perm[self.perm[k]] = k;
            jumped[self.perm[k]] = self.jumped[k];
        }
        Loop { perm, jumped }
    }

    /// 巡回に分ける: (窓の外へ出ない巡回の長さ（長い順。分岐しない枚の 1 も含む）, 対数の分岐点か)。
    /// 窓の外へ出た値を含む巡回は、外へ出ずに別の値へ移った値もあれば対数の分岐点（値が次々に隣の枚へ移り、端の値が外へ出る）、
    /// 全部が外へ出たなら、打ち切った窓の端どうしの入れ替わり（$\arcsin$ の $-1$ のように、窓の外の値と組になる所。数えない）
    pub fn split(&self) -> (Vec<usize>, bool) {
        let n = self.perm.len();
        let mut seen = vec![false; n];
        let mut lens = Vec::new();
        let mut log = false;
        for s in 0..n {
            if seen[s] {
                continue;
            }
            let mut members = Vec::new();
            let mut x = s;
            while !seen[x] {
                seen[x] = true;
                members.push(x);
                x = self.perm[x];
            }
            let jumps = members.iter().filter(|&&m| self.jumped[m]).count();
            if jumps == 0 {
                lens.push(members.len());
            } else if jumps < members.len() {
                log = true;
            }
        }
        lens.sort_unstable_by(|a, b| b.cmp(a));
        (lens, log)
    }

    /// 入れ替わらない（巡回が全部長さ 1。窓の端どうしの入れ替わりは数えない）
    pub fn trivial(&self) -> bool {
        let (lens, log) = self.split();
        !log && lens.iter().all(|&l| l == 1)
    }
}

#[derive(Clone, Debug)]
pub(crate) enum Curve {
    Line(C, C),
    /// 中心・半径（t ∈ [0, 1] で反時計回りに 1 周）
    Circle(C, f64),
    /// 折れ線（t ∈ [0, 点の数 − 1]。整数の t が点）
    Poly(Arc<[C]>),
}

impl Curve {
    pub fn at(&self, t: f64) -> C {
        match self {
            Curve::Line(a, b) => a + (b - a) * t,
            Curve::Circle(c, r) => c + C::from_polar(*r, TAU * t),
            Curve::Poly(p) => {
                let i = (t.floor().max(0.0) as usize).min(p.len().saturating_sub(2));
                let f = t - i as f64;
                if f == 0.0 {
                    p[i]
                } else {
                    p[i] + (p[i + 1] - p[i]) * f
                }
            }
        }
    }
}

/// 1 本の経路の点の列（二分して足していく）
pub(crate) struct Track {
    curve: Curve,
    ts: Vec<f64>,
    /// 点ごとの全部の枝の値（n 個ずつ）
    vals: Vec<C>,
    /// 点ごとの値の最小の間隔
    gaps: Vec<f64>,
    /// 区間ごとに、動きが小さいと確かめたか
    good: Vec<bool>,
    /// 結果（None: まだ、Some(None): 続けられなかった）
    result: Option<Option<Loop>>,
    /// 両端での値の速さ（最初と最後の区間の、値の動きの最大 ÷ z の動き）
    pub speed: [f64; 2],
}

impl Track {
    pub fn new(curve: Curve, ts: Vec<f64>, vals: Vec<C>, n: usize) -> Track {
        let gaps = vals.chunks_exact(n).map(min_gap).collect();
        let good = vec![false; ts.len().saturating_sub(1)];
        Track { curve, ts, vals, gaps, good, result: None, speed: [0.0; 2] }
    }

    pub fn at(&self, i: usize, n: usize) -> &[C] {
        &self.vals[i * n..(i + 1) * n]
    }

    pub fn outcome(&self) -> Option<&Loop> {
        self.result.as_ref().and_then(|r| r.as_ref())
    }

    /// 区間 `at[k].1` の真ん中に点を足す（`vals` は足す点の値を n 個ずつ。区間の番号は小さい順）
    fn insert(&mut self, at: &[usize], vals: &[C], n: usize) {
        let len = self.ts.len() + at.len();
        let mut ts = Vec::with_capacity(len);
        let mut v = Vec::with_capacity(len * n);
        let mut gaps = Vec::with_capacity(len);
        let mut good = Vec::with_capacity(len - 1);
        let mut m = 0;
        for i in 0..self.ts.len() {
            ts.push(self.ts[i]);
            v.extend_from_slice(self.at(i, n));
            gaps.push(self.gaps[i]);
            if i + 1 == self.ts.len() {
                break;
            }
            if m < at.len() && at[m] == i {
                let w = &vals[m * n..(m + 1) * n];
                ts.push(0.5 * (self.ts[i] + self.ts[i + 1]));
                v.extend_from_slice(w);
                gaps.push(min_gap(w));
                good.extend([false, false]);
                m += 1;
            } else {
                good.push(self.good[i]);
            }
        }
        (self.ts, self.vals, self.gaps, self.good) = (ts, v, gaps, good);
    }
}

/// 値を計算し、経路を続ける（R3 の円・輪と [`follow_all`]）
pub(crate) struct Engine<'a> {
    vs: &'a dyn ValueSet,
    /// 値の数・打ち切りか（[`ValueSet::sheets`]・[`ValueSet::truncated`]）
    pub n: usize,
    pub truncated: bool,
    /// 計算した値の数と上限
    used: usize,
    budget: usize,
    /// 上限を超えた
    pub over: bool,
}

impl<'a> Engine<'a> {
    pub fn new(vs: &'a dyn ValueSet, budget: usize) -> Self {
        Engine { vs, n: vs.sheets(), truncated: vs.truncated(), used: 0, budget, over: false }
    }

    /// 点の列での全部の枝の値。上限を超えたら None
    pub fn eval(&mut self, zs: &[C]) -> Option<Vec<C>> {
        let n = self.n;
        if zs.is_empty() {
            return Some(Vec::new());
        }
        if self.over || self.used + zs.len() * n > self.budget {
            self.over = true;
            return None;
        }
        self.used += zs.len() * n;
        let xs: Vec<f64> = zs.iter().map(|z| z.re).collect();
        let ys: Vec<f64> = zs.iter().map(|z| z.im).collect();
        let out = self.vs.values(&xs, &ys);
        (out.len() == zs.len() * n).then_some(out)
    }

    /// 比べる前に値から引く量（重心。打ち切った関数は 0）
    fn shift(&self, v: &[C]) -> C {
        if self.truncated || v.len() < 2 {
            C::new(0.0, 0.0)
        } else {
            v.iter().sum::<C>() / v.len() as f64
        }
    }

    /// p → q の対応（[`match_sets`]）。どの値も、両方の点の値の最小の間隔の [`STEP`] 倍より動かないときだけ
    /// （そのときは貪欲法の組が一番近いものどうしの組と同じ）。(置換, 動きの最大)
    fn step(&self, p: &[C], gp: f64, q: &[C], gq: f64) -> Option<(Vec<usize>, f64)> {
        let n = p.len();
        if !all_finite(p) || !all_finite(q) {
            return None;
        }
        if n == 1 {
            return Some((vec![0], (p[0] - q[0]).norm()));
        }
        let g = gp.min(gq);
        if !(g > 0.0) {
            return None;
        }
        let off = self.shift(p) - self.shift(q);
        let lim = STEP * g;
        let m = match_sets(p, q, off);
        let mut perm = vec![0; n];
        let mut worst = 0.0f64;
        for k in 0..n {
            let l = m.perm[k] as usize;
            let d = (q[l] - (p[k] - off)).norm();
            if !(d < lim) {
                return None;
            }
            perm[k] = l;
            worst = worst.max(d);
        }
        Some((perm, worst))
    }

    /// 打ち切った関数で、二分しきっても動きが大きい区間: 差の小さい組から貪欲に対応させ（[`match_sets`]）、動きが大きい組を飛びにする
    fn force(&self, p: &[C], gp: f64, q: &[C], gq: f64) -> Option<(Vec<usize>, Vec<bool>)> {
        if !all_finite(p) || !all_finite(q) {
            return None;
        }
        let n = p.len();
        let lim = STEP * gp.min(gq);
        let m = match_sets(p, q, C::new(0.0, 0.0));
        let perm: Vec<usize> = (0..n).map(|k| m.perm[k] as usize).collect();
        let jump = (0..n).map(|k| !((p[k] - q[perm[k]]).norm() < lim)).collect();
        Some((perm, jump))
    }

    /// 経路を全部続ける（足す点はまとめて計算する）
    pub fn run(&mut self, tracks: &mut [Track]) {
        let n = self.n;
        for round in 0..=MAX_ROUNDS {
            let mut mids: Vec<(usize, usize)> = Vec::new();
            for (ti, tr) in tracks.iter_mut().enumerate() {
                if tr.result.is_some() {
                    continue;
                }
                // 値が有限でない点がある経路は続けられない（二分しても直らない）
                if !all_finite(&tr.vals) {
                    tr.result = Some(None);
                    continue;
                }
                let mut bad = false;
                for i in 0..tr.good.len() {
                    if tr.good[i] {
                        continue;
                    }
                    if self.step(tr.at(i, n), tr.gaps[i], tr.at(i + 1, n), tr.gaps[i + 1]).is_some() {
                        tr.good[i] = true;
                    } else {
                        bad = true;
                        if round < MAX_ROUNDS {
                            mids.push((ti, i));
                        }
                    }
                }
                if !bad || round == MAX_ROUNDS {
                    let r = self.finish(tr);
                    tr.result = Some(r);
                }
            }
            if mids.is_empty() {
                return;
            }
            let zs: Vec<C> = mids
                .iter()
                .map(|&(ti, i)| {
                    let tr = &tracks[ti];
                    tr.curve.at(0.5 * (tr.ts[i] + tr.ts[i + 1]))
                })
                .collect();
            let Some(vals) = self.eval(&zs) else {
                for tr in tracks.iter_mut().filter(|t| t.result.is_none()) {
                    tr.result = Some(None);
                }
                return;
            };
            let mut k = 0;
            while k < mids.len() {
                let ti = mids[k].0;
                let mut e = k;
                while e < mids.len() && mids[e].0 == ti {
                    e += 1;
                }
                let at: Vec<usize> = mids[k..e].iter().map(|m| m.1).collect();
                tracks[ti].insert(&at, &vals[k * n..e * n], n);
                k = e;
            }
        }
    }

    /// 区間ごとの対応をつないで、始めの値が終わりの点で移った番号を求める
    fn finish(&self, tr: &mut Track) -> Option<Loop> {
        let n = self.n;
        let segs = tr.good.len();
        let mut at: Vec<usize> = (0..n).collect();
        let mut jumped = vec![false; n];
        for i in 0..segs {
            let (p, q) = (tr.at(i, n), tr.at(i + 1, n));
            let (perm, jump) = if tr.good[i] {
                let (perm, worst) = self.step(p, tr.gaps[i], q, tr.gaps[i + 1])?;
                let dz = (tr.curve.at(tr.ts[i + 1]) - tr.curve.at(tr.ts[i])).norm();
                let speed = if dz > 0.0 { worst / dz } else { 0.0 };
                if i == 0 {
                    tr.speed[0] = speed;
                }
                if i + 1 == segs {
                    tr.speed[1] = speed;
                }
                (perm, None)
            } else if self.truncated {
                let (perm, jump) = self.force(p, tr.gaps[i], q, tr.gaps[i + 1])?;
                (perm, Some(jump))
            } else {
                return None;
            };
            for s in 0..n {
                let cur = at[s];
                if jump.as_ref().is_some_and(|j| j[cur]) {
                    jumped[s] = true;
                }
                at[s] = perm[cur];
            }
        }
        Some(Loop { perm: at, jumped })
    }
}

/// 経路 `path`（複素数の点の列。点のあいだは線分）に沿って、全部の値を続けた入れ替わり（R3 の [`super::monodromy::monodromy`] の一般形）。
/// `perm[k]` は始めの点の値 k（`values` の並び）が、終わりの点で移った値の番号。**終わりの点が始めの点と同じ**（閉じた経路）なら、
/// 終わりの点の値は始めの点の値と同じ並びにする（並びが点ごとに変わる集合でも、置換として読める）。
/// 全部の値が両方の点の値の最小の間隔の [`STEP`] 倍より動かないように二分する（R3 と同じ）。
/// 打ち切った関数では、窓の外へ出た値に `jumped` の印を付ける（窓は動かさない）。
/// 続けられなければ None（どこかの点で値が有限でない・値が重なる点を通る・値の数が [`MAXB`] を超える・計算の上限）
pub fn follow_all(vs: &dyn ValueSet, path: &[C]) -> Option<Loop> {
    let n = vs.sheets();
    if n == 0 || n > MAXB || path.is_empty() {
        return None;
    }
    if path.len() == 1 {
        return Some(Loop::identity(n));
    }
    let mut eng = Engine::new(vs, FOLLOW_BUDGET);
    let last = path.len() - 1;
    let closed = path[0] == path[last];
    let mut vals = eng.eval(if closed { &path[..last] } else { path })?;
    if closed {
        vals.extend_from_within(0..n);
    }
    let ts = (0..path.len()).map(|i| i as f64).collect();
    let mut tr = [Track::new(Curve::Poly(Arc::from(path)), ts, vals, n)];
    eng.run(&mut tr);
    tr[0].outcome().cloned()
}

// ---- 1 つの値を続ける（[`follow`]） ----

/// 経路に沿って 1 つの値を続けた結果（[`follow`]）
#[derive(Clone, Debug)]
pub struct Followed {
    /// 経路の点ごとの続けた値（止まった区間の先は NaN）
    pub values: Vec<C>,
    /// 終わりまで続けられなかったときの止まった所
    pub stop: Option<Stop>,
}

/// 続けられなかった所
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Stop {
    /// 止まった区間（`path[seg]` → `path[seg + 1]`。出発できなければ 0）
    pub seg: usize,
    /// 続けられた最後の点と、そこでの値（区間を二分して詰めた所）
    pub z: C,
    pub w: C,
    /// 続けられなかった最初の点（`z` のすぐ先。区間の 2⁻²⁴ 以内）
    pub next: C,
    pub why: StopWhy,
}

/// 止まった理由
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StopWhy {
    /// 出発の値が、出発の点の値の集合に無い（一番近い値がほかの値と区別できない・有限な値が無い）
    Start,
    /// 続けている値が無くなった（次の点で有限な値が減った・空になった。L7 の判別式が負になる所）
    Vanished,
    /// 続けている値が、ほかの値と区別できなくなった（値が合流する所・分岐点の上を通る所。L7 の判別式の零点）
    Ambiguous,
    /// 計算する値の数の上限を超えた
    Budget,
}

/// 経路 `path`（複素数の点の列。点のあいだは線分）に沿って、`start`（`path[0]` での値の 1 つ）から続けた値の列
/// （点ごとに 1 つ。止まった区間の先は NaN）。[`follow`] の値だけを返す形（計画 R5 の `continue_along`）
pub fn continue_along(vs: &dyn ValueSet, path: &[C], start: C) -> Vec<C> {
    follow(vs, path, start).values
}

/// 持っている値の集合（窓を動かすと作り直したものを持つ）
enum Held<'a> {
    Borrowed(&'a dyn ValueSet),
    Owned(Box<dyn ValueSet>),
}

impl Held<'_> {
    fn get(&self) -> &dyn ValueSet {
        match self {
            Held::Borrowed(v) => *v,
            Held::Owned(b) => b.as_ref(),
        }
    }
}

/// 経路の上の点（t は経路の番号。整数が `path` の点）
struct Pt {
    t: f64,
    z: C,
    vals: Vec<C>,
}

struct Walk<'a> {
    set: Held<'a>,
    n: usize,
    used: usize,
    /// まだ窓を動かせるか
    movable: bool,
}

impl Walk<'_> {
    fn eval(&mut self, zs: &[C]) -> Option<Vec<C>> {
        if self.used + zs.len() * self.n > FOLLOW_BUDGET {
            return None;
        }
        self.used += zs.len() * self.n;
        let xs: Vec<f64> = zs.iter().map(|z| z.re).collect();
        let ys: Vec<f64> = zs.iter().map(|z| z.im).collect();
        let v = self.set.get().values(&xs, &ys);
        (v.len() == zs.len() * self.n).then_some(v)
    }

    /// p の値 k から q のどの値へ続くか。続けた値が、その値とほかの値の間隔（両方の点の小さいほう）の [`STEP`] 倍より動かないときだけ
    fn step(&self, p: &[C], k: usize, q: &[C]) -> Result<usize, StopWhy> {
        let count = |v: &[C]| v.iter().filter(|z| finite(**z)).count();
        let (np, nq) = (count(p), count(q));
        if nq == 0 {
            return Err(StopWhy::Vanished);
        }
        // 重心（一価）を引いて比べる（全部の値が両方の点で有限なときだけ。R2・R3 と同じ）
        let off = if !self.set.get().truncated() && p.len() >= 2 && np == p.len() && nq == q.len() {
            (p.iter().sum::<C>() - q.iter().sum::<C>()) / p.len() as f64
        } else {
            C::new(0.0, 0.0)
        };
        let (l, d) = nearest(q, p[k] - off);
        let g = gap_of(p, k).min(gap_of(q, l));
        if d < STEP * g {
            Ok(l)
        } else if nq < np {
            Err(StopWhy::Vanished)
        } else {
            Err(StopWhy::Ambiguous)
        }
    }

    /// 打ち切った関数で、続けている値 k が窓の端の枝なら、窓を動かして `cur` の値を計算し直す（動かしたら true）
    fn recenter(&mut self, cur: &mut Pt, k: &mut usize) -> bool {
        if !self.movable || !self.set.get().truncated() || !self.set.get().at_edge(*k) {
            return false;
        }
        let Some(new) = self.set.get().recenter(*k) else {
            self.movable = false;
            return false;
        };
        let n = new.sheets();
        let xs = [cur.z.re];
        let ys = [cur.z.im];
        let vals = new.values(&xs, &ys);
        if vals.len() != n {
            self.movable = false;
            return false;
        }
        let w = cur.vals[*k];
        let (l, d) = nearest(&vals, w);
        // 同じ枝の式なので値は同じ（丸めの差だけ）
        if !(d <= 1e-9 * (1.0 + w.norm()) || d < STEP * gap_of(&vals, l)) {
            self.movable = false;
            return false;
        }
        if new.at_edge(l) {
            self.movable = false;
        }
        self.used += n;
        self.set = Held::Owned(new);
        self.n = n;
        cur.vals = vals;
        *k = l;
        true
    }
}

/// 出発の値の番号: 一番近い有限な値で、ほかの値と区別できるもの（ほかに値が無ければ、丸めの差の内で同じ値）
fn pick(vals: &[C], w: C) -> Option<usize> {
    let (l, d) = nearest(vals, w);
    let g = gap_of(vals, l);
    let ok = if g.is_finite() { d < STEP * g } else { d <= 1e-9 * (1.0 + w.norm()) };
    ok.then_some(l)
}

/// 経路 `path`（複素数の点の列。点のあいだは線分）に沿って、`start` から 1 つの値を続ける（計画 R5。R3 の円の追跡を 1 つの値・折れ線にしたもの）。
/// `start` は `path[0]` の値の集合の 1 つ（一番近い値から始める。ほかの値と区別できなければ [`StopWhy::Start`]）。
/// となりの点では一番近い値を選び（並びの番号では追わない）、続けた値がその値とほかの値の間隔の [`STEP`] 倍以上動く区間は二分する。
/// 打ち切った関数（$\log$ の仲間）は窓の端の枝に来ると窓を動かす（[`ValueSet::recenter`]）ので、何周しても続けられる。
/// 続けている値が無くなる・ほかの値と区別できなくなる所では、そこまで詰めて止まる（[`Stop`]。先の値は NaN）
pub fn follow(vs: &dyn ValueSet, path: &[C], start: C) -> Followed {
    let m = path.len();
    let mut out = vec![NAN; m];
    if m == 0 {
        return Followed { values: out, stop: None };
    }
    let stop = |seg: usize, z: C, w: C, next: C, why: StopWhy| Some(Stop { seg, z, w, next, why });
    let mut wk = Walk { set: Held::Borrowed(vs), n: vs.sheets(), used: 0, movable: true };
    let Some(v0) = wk.eval(&path[..1]) else {
        return Followed { values: out, stop: stop(0, path[0], start, path[0], StopWhy::Budget) };
    };
    let mut cur = Pt { t: 0.0, z: path[0], vals: v0 };
    // 打ち切った関数で出発の値が窓に無ければ、一番近い端の枝へ窓を動かしていく
    let mut k = pick(&cur.vals, start);
    for _ in 0..64 {
        if k.is_some() {
            break;
        }
        let mut l = nearest(&cur.vals, start).0;
        if !wk.recenter(&mut cur, &mut l) {
            break;
        }
        k = pick(&cur.vals, start);
    }
    let Some(mut k) = k else {
        return Followed { values: out, stop: stop(0, path[0], start, path[0], StopWhy::Start) };
    };
    wk.recenter(&mut cur, &mut k);
    out[0] = cur.vals[k];
    // 経路の点の値（CHUNK 個ずつまとめて計算する。窓を動かしたら計算し直す）
    let mut cache: Vec<C> = Vec::new();
    let mut cache_from = 1usize;
    let mut cache_len = 0usize;
    let min_width = 0.5f64.powi(MAX_ROUNDS as i32);
    for j in 1..m {
        if j >= cache_from + cache_len {
            let end = (j + CHUNK).min(m);
            let Some(v) = wk.eval(&path[j..end]) else {
                return Followed { values: out, stop: stop(j - 1, cur.z, cur.vals[k], path[j], StopWhy::Budget) };
            };
            (cache, cache_from, cache_len) = (v, j, end - j);
        }
        let n = wk.n;
        let i = j - cache_from;
        let mut pending = vec![Pt { t: j as f64, z: path[j], vals: cache[i * n..(i + 1) * n].to_vec() }];
        let (a, b) = (path[j - 1], path[j]);
        while let Some(top) = pending.last() {
            match wk.step(&cur.vals, k, &top.vals) {
                Ok(l) => {
                    cur = pending.pop().expect("点");
                    k = l;
                    if wk.recenter(&mut cur, &mut k) {
                        // 窓を動かした: まだ通っていない点の値を計算し直す
                        let zs: Vec<C> = pending.iter().map(|p| p.z).collect();
                        let Some(v) = wk.eval(&zs) else {
                            return Followed { values: out, stop: stop(j - 1, cur.z, cur.vals[k], b, StopWhy::Budget) };
                        };
                        let n = wk.n;
                        for (q, p) in pending.iter_mut().enumerate() {
                            p.vals = v[q * n..(q + 1) * n].to_vec();
                        }
                        cache_len = 0;
                        cache_from = j + 1;
                    }
                }
                Err(why) => {
                    if top.t - cur.t <= min_width {
                        return Followed { values: out, stop: stop(j - 1, cur.z, cur.vals[k], top.z, why) };
                    }
                    let t = 0.5 * (cur.t + top.t);
                    let f = t - (j - 1) as f64;
                    let z = a + (b - a) * f;
                    let Some(v) = wk.eval(&[z]) else {
                        return Followed { values: out, stop: stop(j - 1, cur.z, cur.vals[k], top.z, StopWhy::Budget) };
                    };
                    pending.push(Pt { t, z, vals: v });
                }
            }
        }
        out[j] = cur.vals[k];
    }
    Followed { values: out, stop: None }
}
