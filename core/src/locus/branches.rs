//! 交点で決まる点（値が 2 つ以上ある点）の軌跡を、枝ごとにつながった折れ線にする（`docs/plan-locus-complex-integral.md` の L7）。
//!
//! 点の値の集合 $\{Q_k(t)\}$（`sets` の k 番目。円と直線の交点なら 2 次方程式の根の符号ごと）を、文書 1 の R5 の
//! [`crate::branch::follow`] で媒介変数 $t$ に沿って続ける（並びの番号では追わず、となりの $t$ で一番近い値を選ぶ）。
//! 点は複素数 $x + iy$ として渡す。値が無くなる所・2 つの値が合流する所（判別式の零点 = 重解）では、追跡がそこまで詰めて止まるので、
//! 同じ所で止まった 2 本の端を 1 本につなぐ（単位円と直線 $y = t$ の交点 2 つは、$t = \pm 1$ でつながった 1 つの円になる）。
//! 3 本以上が同じ所で止まったら（接したまま通り過ぎる重解）、向きがなめらかに続く組からつなぐ。

use super::Locus;
use crate::branch::{follow, StopWhy, ValueFn};
use crate::eval::Program;
use crate::mesh::NdShape;
use num_complex::Complex64 as C;

/// 枝の数の上限（交点の選び方の組み合わせ。2 つの値の `@meet` 4 つまで）
pub const MAX_SHEETS: usize = 16;

const NAN: C = C::new(f64::NAN, f64::NAN);

fn finite(z: C) -> bool {
    z.re.is_finite() && z.im.is_finite()
}

/// 枝の 1 本（媒介変数の値と点 x + iy の列。t の小さい順）と、両端（始め・終わり）が「値が無くなる・合流する所」で止まった端か
struct Piece {
    pts: Vec<(f64, C)>,
    stopped: [bool; 2],
}

impl Piece {
    fn end(&self, side: usize) -> (f64, C) {
        if side == 0 { self.pts[0] } else { self.pts[self.pts.len() - 1] }
    }

    /// 端へ近づく向き（端の点 − となりの点）
    fn approach(&self, side: usize) -> C {
        let k = self.pts.len();
        if k < 2 {
            return C::new(0.0, 0.0);
        }
        if side == 0 { self.pts[0].1 - self.pts[1].1 } else { self.pts[k - 1].1 - self.pts[k - 2].1 }
    }
}

/// 枝ごとの点の値（点ごとに `sets.len()` 個ずつ x + iy。実数でない・有限でない・`far` より遠い値は NaN）
fn values(sets: &[Vec<Program>], ts: &[f64], far: f64) -> Vec<C> {
    let n = sets.len();
    let mut out = vec![NAN; ts.len() * n];
    let mut buf = vec![C::new(0.0, 0.0); ts.len()];
    let real = |z: C| if z.re.is_finite() && z.im.abs() <= 1e-9 * (1.0 + z.re.abs()) && z.re.abs() <= far { z.re } else { f64::NAN };
    for (k, progs) in sets.iter().enumerate() {
        progs[0].eval_batch(&[ts], &mut buf);
        let xs: Vec<f64> = buf.iter().map(|&z| real(z)).collect();
        progs[1].eval_batch(&[ts], &mut buf);
        for (i, (&x, &y)) in xs.iter().zip(&buf).enumerate() {
            let y = real(y);
            if x.is_finite() && y.is_finite() {
                out[i * n + k] = C::new(x, y);
            }
        }
    }
    out
}

/// 3 つ目からの成分が、どの枝でも 0 か（空間の点 (x, y, 0)。そうでなければ x + iy で追えないので、この描き方はしない）
fn flat(sets: &[Vec<Program>], ts: &[f64]) -> bool {
    let mut buf = vec![C::new(0.0, 0.0); ts.len()];
    sets.iter().all(|progs| {
        progs[2..].iter().all(|p| {
            p.eval_batch(&[ts], &mut buf);
            buf.iter().all(|z| !(z.norm() > 1e-12))
        })
    })
}

/// 枝を追って、つないだ曲線（[`Locus::curve_ts`] と同じ形: 点と、点ごとの媒介変数の値。線の切れ目は NaN）。
/// `sets` が 1 つ以下・[`MAX_SHEETS`] より多い・3 つ目の成分が 0 でない（追えない）なら None
pub fn curve(sets: &[Vec<Program>], range: (f64, f64), n: usize, tol: f64) -> Option<(NdShape, Vec<f64>)> {
    let sheets = sets.len();
    let dims = sets.first()?.len();
    if !(2..=MAX_SHEETS).contains(&sheets) || dims < 2 || sets.iter().any(|s| s.len() != dims) {
        return None;
    }
    // 経路の t: n 等分の格子（端が ±∞ なら t = tan τ）と、枝ごとの曲線の適応サンプリングの点（曲がる所・値が無くなる所の近くが細かい）
    let n = n.max(2);
    let mut ts: Vec<f64> = (0..=n).map(|k| Locus::t_at(range, k as f64 / n as f64)).collect();
    let (_, sampled) = Locus::curve_ts(sets, range, n, tol);
    ts.extend(sampled);
    ts.retain(|t| t.is_finite());
    ts.sort_by(f64::total_cmp);
    ts.dedup();
    if ts.len() < 2 || (dims > 2 && !flat(sets, &ts)) {
        return None;
    }
    // 端が ±∞ の範囲は、遠い点を描かない（[`crate::mesh::parametric_curve_nd_ts_warped`] と同じ）
    let far = if range.0.is_finite() && range.1.is_finite() { f64::INFINITY } else { tol * 1e6 };
    let m = ts.len();
    let vals = values(sets, &ts, far);
    let vs = ValueFn { sheets, f: |xs: &[f64], _: &[f64]| values(sets, xs, far) };
    let path: Vec<C> = ts.iter().map(|&t| C::new(t, 0.0)).collect();

    // 1. まだどの枝にも入っていない値から、両向きに追う
    let mut covered = vec![false; m * sheets];
    let mut pieces: Vec<Piece> = Vec::new();
    let mark = |covered: &mut [bool], j: usize, w: C| {
        let row = &vals[j * sheets..(j + 1) * sheets];
        let best = (0..sheets).filter(|&l| finite(row[l])).min_by(|&a, &b| (row[a] - w).norm().total_cmp(&(row[b] - w).norm()));
        if let Some(l) = best {
            if (row[l] - w).norm() <= 1e-9 * (1.0 + w.norm()) {
                covered[j * sheets + l] = true;
            }
        }
    };
    let merge = |why: StopWhy| matches!(why, StopWhy::Vanished | StopWhy::Ambiguous);
    for i in 0..m {
        for k in 0..sheets {
            let w0 = vals[i * sheets + k];
            if !finite(w0) || covered[i * sheets + k] {
                continue;
            }
            let fwd = follow(&vs, &path[i..], w0);
            // ほかの値と重なっていて出発できない（重解がちょうど格子の点なら、となりの点から追った枝が通る。
            // いつも重なっている枝（いつも接する直線）は、4. で枝の番号のまま結ぶ）
            if fwd.stop.is_some_and(|s| s.why == StopWhy::Start) {
                continue;
            }
            covered[i * sheets + k] = true;
            let back: Vec<C> = path[..=i].iter().rev().copied().collect();
            let bwd = follow(&vs, &back, w0);
            let mut pts: Vec<(f64, C)> = Vec::new();
            let mut stopped = [false; 2];
            if let Some(s) = bwd.stop.filter(|s| merge(s.why)) {
                stopped[0] = true;
                pts.push((s.z.re, s.w));
            }
            for jj in (0..bwd.values.len()).rev() {
                let w = bwd.values[jj];
                if finite(w) {
                    pts.push((ts[i - jj], w));
                    mark(&mut covered, i - jj, w);
                }
            }
            for (jj, &w) in fwd.values.iter().enumerate().skip(1) {
                if finite(w) {
                    pts.push((ts[i + jj], w));
                    mark(&mut covered, i + jj, w);
                }
            }
            if let Some(s) = fwd.stop.filter(|s| merge(s.why)) {
                stopped[1] = true;
                pts.push((s.z.re, s.w));
            }
            // 止まった点が格子の点と同じなら 1 つに
            pts.dedup_by(|a, b| a.0 == b.0 && a.1 == b.1);
            pieces.push(Piece { pts, stopped });
        }
    }

    // 2. 同じ所で止まった端どうしをつなぐ（t が同じで、点が描く細かさの 10 倍より近い。3 本以上なら向きがなめらかに続く組から）
    let join = 10.0 * tol;
    let mut ends: Vec<(usize, usize)> = Vec::new();
    for (p, piece) in pieces.iter().enumerate() {
        for side in 0..2 {
            if piece.stopped[side] {
                ends.push((p, side));
            }
        }
    }
    let unit = |z: C| if z.norm() > 0.0 { z / z.norm() } else { C::new(0.0, 0.0) };
    let mut pairs: Vec<(f64, usize, usize)> = Vec::new();
    for a in 0..ends.len() {
        for b in a + 1..ends.len() {
            let ((pa, sa), (pb, sb)) = (ends[a], ends[b]);
            if pa == pb {
                continue;
            }
            let ((ta, wa), (tb, wb)) = (pieces[pa].end(sa), pieces[pb].end(sb));
            if (ta - tb).abs() <= 1e-6 * (1.0 + ta.abs()) && (wa - wb).norm() <= join {
                let (da, db) = (unit(pieces[pa].approach(sa)), unit(pieces[pb].approach(sb)));
                // 近づく向きが逆（なめらかに続く）ほど小さい
                pairs.push((da.re * db.re + da.im * db.im, a, b));
            }
        }
    }
    pairs.sort_by(|x, y| x.0.total_cmp(&y.0));
    let mut partner: Vec<[Option<(usize, usize)>; 2]> = vec![[None; 2]; pieces.len()];
    for (_, a, b) in pairs {
        let ((pa, sa), (pb, sb)) = (ends[a], ends[b]);
        if partner[pa][sa].is_none() && partner[pb][sb].is_none() {
            partner[pa][sa] = Some((pb, sb));
            partner[pb][sb] = Some((pa, sa));
        }
    }

    // 3. つないだ枝を折れ線にする（つないだ所には、2 つの端の真ん中 = 重解の点を入れる）
    let mut used = vec![false; pieces.len()];
    let mut chains: Vec<Vec<(f64, C)>> = Vec::new();
    let mut walk = |p0: usize, s0: usize, used: &mut Vec<bool>| {
        let mut out: Vec<(f64, C)> = Vec::new();
        let (mut p, mut s) = (p0, s0);
        loop {
            used[p] = true;
            let pts = &pieces[p].pts;
            if s == 0 {
                out.extend(pts.iter().copied());
            } else {
                out.extend(pts.iter().rev().copied());
            }
            let exit = 1 - s;
            let Some((q, f)) = partner[p][exit] else { break };
            let ((ta, wa), (tb, wb)) = (pieces[p].end(exit), pieces[q].end(f));
            out.push((0.5 * (ta + tb), 0.5 * (wa + wb)));
            if (q, f) == (p0, s0) {
                // 1 周した: 始めの点に戻って閉じる
                out.push(out[0]);
                break;
            }
            if used[q] {
                break;
            }
            (p, s) = (q, f);
        }
        chains.push(out);
    };
    // 端のある鎖（つないでいない端から）、それから輪
    for p in 0..pieces.len() {
        if !used[p] {
            if let Some(side) = (0..2).find(|&s| partner[p][s].is_none()) {
                walk(p, side, &mut used);
            }
        }
    }
    for p in 0..pieces.len() {
        if !used[p] {
            walk(p, 0, &mut used);
        }
    }
    // 4. 追えなかった値（どこでもほかの値と重なっている枝など）は、枝の番号のまま続く所を結ぶ
    for k in 0..sheets {
        let mut run: Vec<(f64, C)> = Vec::new();
        for j in 0..=m {
            let w = if j < m && !covered[j * sheets + k] { vals[j * sheets + k] } else { NAN };
            if finite(w) {
                run.push((ts[j], w));
            } else {
                if run.len() >= 2 {
                    chains.push(std::mem::take(&mut run));
                }
                run.clear();
            }
        }
    }

    let mut points = Vec::new();
    let mut out_ts = Vec::new();
    for (c, chain) in chains.iter().enumerate() {
        if c > 0 {
            points.extend(std::iter::repeat_n(f64::NAN, dims));
            out_ts.push(f64::NAN);
        }
        for &(t, w) in chain {
            points.extend([w.re, w.im]);
            points.extend(std::iter::repeat_n(0.0, dims - 2));
            out_ts.push(t);
        }
    }
    Some((NdShape { dims, points, ..Default::default() }, out_ts))
}
