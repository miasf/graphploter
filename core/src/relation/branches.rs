//! 逆関数の枝（`docs/plan-relations.md` の MP1）。
//!
//! $\sin x$ のように単射でない 1 変数の関数を、増えるだけ・減るだけの区間（単調な区間）に分ける。区間ごとに逆関数があり、
//! そのグラフは $(f(t), t)$（$y = x$ での折り返し）。$[-\pi/2, \pi/2]$ の枝が $\arcsin$。
//!
//! - 区間の端: $f'$ の符号が変わる点。停留点は [`crate::critical::find_with`]（ニュートン法で詰める。極大・極小だけを端にし、
//!   $x^3$ の $0$ のように符号の変わらない停留点は端にしない）。$\lvert x\rvert$ の角のように $f' = 0$ にならずに符号が変わる点は、
//!   標本の $f'$ の符号の変化を二分法で詰める
//! - 値の無い所（定義域の外）と極（$\tan x$ の $\pi/2$。$f'$ の符号は同じなのに値が逆向きに飛ぶ所）でも切る。その端は含まない
//! - 調べるのは渡した範囲だけ（範囲の外は調べない。範囲の端は「範囲の端」と印を付ける）
//!
//! 画面へ渡す数の並び・線は `lib.rs` の [`crate::branch_style`] が作る。文は画面（`branchText.ts`）が作る

use crate::critical::{find_with, Class, FindOpts};
use crate::eval::{as_real, Params, Program};
use crate::parser::Expr;
use num_complex::Complex64 as C;

/// 単調な区間の数の上限（超えたら「区間が多すぎます（範囲を狭めてください）」。計画の MP1 の 2）
pub const MAX_MONOTONE: usize = 12;

/// 範囲を調べる標本の数（等分の数）
const SAMPLES: usize = 2048;

/// 単調な区間 1 つ
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Monotone {
    pub lo: f64,
    pub hi: f64,
    /// 1: 増える、−1: 減る、0: 一定
    pub dir: i8,
    /// 端を含まないか（極・定義域の外との境で、端に値が無い）
    pub lo_open: bool,
    pub hi_open: bool,
    /// 端が調べた範囲の端か（範囲の外は調べていないので、区間はその先へ続くかもしれない）
    pub lo_edge: bool,
    pub hi_edge: bool,
}

/// [`monotone`] で区間に分けられなかったとき
#[derive(Debug, Clone, PartialEq)]
pub enum BranchError {
    /// 区間が [`MAX_MONOTONE`] より多い（見つけた数。停留点が多すぎて打ち切ったときは、それまでの数）
    TooMany(usize),
    /// 範囲の中に値が無い・式が作れない
    Failed(String),
}

fn eval(p: &Program, ts: &[f64]) -> Vec<f64> {
    let mut out = vec![C::new(0.0, 0.0); ts.len()];
    p.eval_batch(&[ts], &mut out);
    out.into_iter().map(as_real).collect()
}

fn sign(v: f64) -> i8 {
    if v > 0.0 {
        1
    } else if v < 0.0 {
        -1
    } else {
        0
    }
}

/// 傾き f′ を計算するもの（記号微分の式。作れなければ f の差分）
struct Slope<'a> {
    f: &'a Program,
    d: Option<Program>,
    h: f64,
}

impl Slope<'_> {
    fn at(&self, ts: &[f64]) -> Vec<f64> {
        match &self.d {
            Some(d) => eval(d, ts),
            None => {
                let a: Vec<f64> = ts.iter().map(|t| t + self.h).collect();
                let b: Vec<f64> = ts.iter().map(|t| t - self.h).collect();
                eval(self.f, &a).into_iter().zip(eval(self.f, &b)).map(|(p, q)| (p - q) / (2.0 * self.h)).collect()
            }
        }
    }
    fn sign(&self, t: f64, tiny: f64) -> i8 {
        let v = self.at(&[t])[0];
        if v.abs() <= tiny {
            0
        } else {
            sign(v)
        }
    }
}

/// 二分法: `inside(a)` が真・`inside(b)` が偽（a と b の大小は問わない）のまま 80 回縮めた (a, b)
fn bisect(mut a: f64, mut b: f64, inside: &dyn Fn(f64) -> bool) -> (f64, f64) {
    for _ in 0..80 {
        let m = 0.5 * (a + b);
        if m == a || m == b {
            break;
        }
        if inside(m) {
            a = m;
        } else {
            b = m;
        }
    }
    (a, b)
}

/// 値のあるひと続きの区間（値の無い所・極で切ったもの）
#[derive(Debug, Clone, Copy)]
struct Piece {
    lo: f64,
    hi: f64,
    lo_open: bool,
    hi_open: bool,
    lo_edge: bool,
    hi_edge: bool,
}

/// 値の無い所との境 `a`（値のある側の点）を、近くのきりのよい数（整数・0）にそろえる。そろえた点で値があれば端を含む
fn snap_end(fp: &Program, a: f64, span: f64) -> (f64, bool) {
    let cand = a.round();
    let near = (cand - a).abs() <= 1e-9 * span.max(1.0);
    let t = if near { cand } else { a };
    let v = eval(fp, &[t])[0];
    (t, v.is_finite())
}

/// 1 変数の関数 `f`（変数 `var`）の、範囲 `range` の中の単調な区間（左から順に）。区間が [`MAX_MONOTONE`] より多ければ [`BranchError::TooMany`]
pub fn monotone(f: &Expr, var: &str, range: (f64, f64), params: &Params) -> Result<Vec<Monotone>, BranchError> {
    monotone_upto(f, var, range, params, MAX_MONOTONE)
}

/// [`monotone`] の、区間の数の上限 `limit` を選べるもの（画面より広い計算する範囲で求めてから、画面の中の区間を数えるため）
pub fn monotone_upto(f: &Expr, var: &str, range: (f64, f64), params: &Params, limit: usize) -> Result<Vec<Monotone>, BranchError> {
    let (lo, hi) = range;
    if !(lo.is_finite() && hi.is_finite() && lo < hi) {
        return Err(BranchError::Failed("範囲が正しくありません".into()));
    }
    let span = hi - lo;
    let fp = Program::compile_with(f, &[var], params).map_err(BranchError::Failed)?;
    let dp = crate::diff::diff(f, var).ok().and_then(|d| Program::compile_with(&d, &[var], params).ok());
    let slope = Slope { f: &fp, d: dp, h: 1e-7 * span };
    let ts: Vec<f64> = (0..=SAMPLES).map(|k| if k == SAMPLES { hi } else { lo + span * k as f64 / SAMPLES as f64 }).collect();
    let fv = eval(&fp, &ts);
    let dv = slope.at(&ts);
    // 値の大きさの目安（傾きを 0 とみなす大きさ・飛びの大きさを決める）
    let finite: Vec<f64> = fv.iter().copied().filter(|v| v.is_finite()).collect();
    if finite.is_empty() {
        return Err(BranchError::Failed("範囲の中に値がありません".into()));
    }
    let vmin = finite.iter().copied().fold(f64::INFINITY, f64::min);
    let vmax = finite.iter().copied().fold(f64::NEG_INFINITY, f64::max);
    let vscale = (vmax - vmin).abs().max(vmax.abs()).max(vmin.abs()).max(1e-300);
    // 傾きを 0 とみなす大きさ（丸めの誤差。cos(π/2) ≈ 6e−17 を 0 と見る）
    let tiny = 1e-12 * vscale / span;
    let dsign = |v: f64| if v.abs() <= tiny || !v.is_finite() { 0 } else { sign(v) };

    // 1. 値のある所のひと続き
    let mut pieces: Vec<Piece> = Vec::new();
    let mut i = 0;
    while i <= SAMPLES {
        if !fv[i].is_finite() {
            i += 1;
            continue;
        }
        let i0 = i;
        while i < SAMPLES && fv[i + 1].is_finite() {
            i += 1;
        }
        let i1 = i;
        i += 1;
        let at = |t: f64| eval(&fp, &[t])[0].is_finite();
        let (plo, lo_open, lo_edge) = if i0 == 0 {
            (lo, false, true)
        } else {
            let (a, _) = bisect(ts[i0], ts[i0 - 1], &at);
            let (t, closed) = snap_end(&fp, a, span);
            (t, !closed, false)
        };
        let (phi, hi_open, hi_edge) = if i1 == SAMPLES {
            (hi, false, true)
        } else {
            let (a, _) = bisect(ts[i1], ts[i1 + 1], &at);
            let (t, closed) = snap_end(&fp, a, span);
            (t, !closed, false)
        };
        if phi - plo <= 1e-9 * span {
            continue;
        }
        // 極（傾きの符号は両側で同じなのに、値が逆向きに大きく飛ぶ所。tan x の π/2）で切る
        let mut start = (plo, lo_open, lo_edge);
        for k in i0..i1 {
            let (s0, s1) = (dsign(dv[k]), dsign(dv[k + 1]));
            let df = fv[k + 1] - fv[k];
            if s0 == 0 || s0 != s1 || sign(df) != -s0 || df.abs() <= 1e-6 * vscale {
                continue;
            }
            // 飛びのある小さなマスへ詰める（マスの両端の値の差が、傾きと逆向き）
            let jump = |a: f64, b: f64| {
                let v = eval(&fp, &[a, b]);
                v[0].is_finite() && v[1].is_finite() && sign(v[1] - v[0]) == -s0
            };
            let (mut a, mut b) = (ts[k], ts[k + 1]);
            for _ in 0..80 {
                let m = 0.5 * (a + b);
                if m == a || m == b {
                    break;
                }
                if jump(a, m) {
                    b = m;
                } else if jump(m, b) {
                    a = m;
                } else {
                    break;
                }
            }
            let v = eval(&fp, &[a, b]);
            // 詰めても差が残るものだけ極（細い山・谷の組は停留点として下で見る）
            if !((v[1] - v[0]).abs() > 1e-6 * vscale) {
                continue;
            }
            let pole = 0.5 * (a + b);
            if pole - start.0 > 1e-9 * span {
                pieces.push(Piece { lo: start.0, hi: pole, lo_open: start.1, hi_open: true, lo_edge: start.2, hi_edge: false });
            }
            start = (pole, true, false);
        }
        if phi - start.0 > 1e-9 * span {
            pieces.push(Piece { lo: start.0, hi: phi, lo_open: start.1, hi_open, lo_edge: start.2, hi_edge });
        }
    }

    // 2. ひと続きの区間ごとに、f′ の符号が変わる点で切る
    let names = [var.to_string()];
    let mut out: Vec<Monotone> = Vec::new();
    for p in &pieces {
        let tol = 1e-9 * span;
        // 停留点（極大・極小だけ。符号の変わらない停留点は端にしない）。端を含まない区間は、少し内側で探す
        let inner = (p.lo + if p.lo_open { 1e-9 * span } else { 0.0 }, p.hi - if p.hi_open { 1e-9 * span } else { 0.0 });
        let mut cuts: Vec<f64> = Vec::new();
        if let Ok(found) = find_with(f, &names, &[inner], params, FindOpts { limit: 200, proxy: false, drop_flat: true }) {
            if found.more {
                return Err(BranchError::TooMany(found.points.len() + out.len() + 1));
            }
            for c in &found.points {
                let t = c.point[0];
                if t <= p.lo + tol || t >= p.hi - tol {
                    continue;
                }
                let turn = match c.class {
                    Class::Min | Class::Max => true,
                    Class::NotExtremum => false,
                    // 高い階の導関数でも決まらない停留点: 両側の傾きの符号で決める
                    Class::Saddle | Class::Degenerate => {
                        let d = 1e-4 * span;
                        let (a, b) = (slope.sign((t - d).max(p.lo), tiny), slope.sign((t + d).min(p.hi), tiny));
                        a != 0 && b != 0 && a != b
                    }
                };
                if turn {
                    cuts.push(t);
                }
            }
        }
        // 傾きの符号が変わるのに停留点の無い所（|x| の角・見落とした停留点）: 標本の符号の変化を二分法で詰める
        let idx: Vec<usize> = (0..=SAMPLES).filter(|&k| ts[k] > p.lo + tol && ts[k] < p.hi - tol).collect();
        let mut last: Option<(usize, i8)> = None;
        for &k in &idx {
            let s = dsign(dv[k]);
            if s == 0 {
                continue;
            }
            if let Some((j, sj)) = last {
                if sj != s {
                    let (a, b) = (ts[j], ts[k]);
                    if !cuts.iter().any(|&c| c >= a - tol && c <= b + tol) {
                        let (x, y) = bisect(a, b, &|t| slope.sign(t, tiny) == sj);
                        cuts.push(0.5 * (x + y));
                    }
                }
            }
            last = Some((k, s));
        }
        cuts.sort_by(f64::total_cmp);
        cuts.dedup_by(|a, b| (*a - *b).abs() <= tol);
        // 区間の向き: 中の標本の傾きの符号の多いほう。標本の無い細い区間は、両端の値の差
        let mut ends = vec![p.lo];
        ends.extend(&cuts);
        ends.push(p.hi);
        let mut mine: Vec<Monotone> = Vec::new();
        for w in ends.windows(2) {
            let (a, b) = (w[0], w[1]);
            let (mut up, mut down) = (0usize, 0usize);
            for k in 0..=SAMPLES {
                if ts[k] > a && ts[k] < b {
                    match dsign(dv[k]) {
                        1 => up += 1,
                        -1 => down += 1,
                        _ => {}
                    }
                }
            }
            let dir = if up + down == 0 {
                let e = 1e-9 * span;
                let v = eval(&fp, &[a + e, b - e]);
                let df = v[1] - v[0];
                if !df.is_finite() || df.abs() <= 1e-12 * vscale { 0 } else { sign(df) }
            } else if up > down {
                1
            } else if down > up {
                -1
            } else {
                0
            };
            let first = mine.is_empty();
            // 同じ向きが続いた（符号の変化を取り違えた）ら 1 つにまとめる
            if let Some(prev) = mine.last_mut().filter(|m| m.dir == dir) {
                prev.hi = b;
                continue;
            }
            mine.push(Monotone {
                lo: a,
                hi: b,
                dir,
                lo_open: first && p.lo_open,
                hi_open: false,
                lo_edge: first && p.lo_edge,
                hi_edge: false,
            });
        }
        if let Some(m) = mine.last_mut() {
            m.hi_open = p.hi_open;
            m.hi_edge = p.hi_edge;
        }
        out.extend(mine);
        if out.len() > limit {
            return Err(BranchError::TooMany(out.len()));
        }
    }
    if out.is_empty() {
        return Err(BranchError::Failed("範囲の中に値がありません".into()));
    }
    Ok(out)
}

/// 区間 `m` の上のグラフの点 (t, f(t)) の列（線の切れ目は NaN の組）。等分 `n` 点から始め、`scale` 倍した長さが
/// 0.004 より長い線分を 2 つに分けていく（深さ 14 まで。分けても縮まない所は飛びとして切る）。端を含まない区間は 10⁻⁹ だけ内側から。
/// 値が `far` より大きい点は描かない（極の近く）
pub fn trace(f: &Expr, var: &str, m: &Monotone, params: &Params, n: usize, scale: f64, far: f64) -> Result<Vec<(f64, f64)>, String> {
    let fp = Program::compile_with(f, &[var], params)?;
    let span = m.hi - m.lo;
    let a = m.lo + if m.lo_open { 1e-9 * span.max(1e-300) } else { 0.0 };
    let b = m.hi - if m.hi_open { 1e-9 * span.max(1e-300) } else { 0.0 };
    let n = n.max(2);
    let ts: Vec<f64> = (0..n).map(|k| if k == n - 1 { b } else { a + (b - a) * k as f64 / (n - 1) as f64 }).collect();
    let vs = eval(&fp, &ts);
    let ok = |v: f64| v.is_finite() && v.abs() <= far;
    let mut out: Vec<(f64, f64)> = Vec::with_capacity(2 * n);
    let mut total = n;
    let len = |t0: f64, v0: f64, t1: f64, v1: f64| ((t1 - t0) * scale).hypot((v1 - v0) * scale);
    for k in 0..n {
        let (t0, v0) = (ts[k], vs[k]);
        if !ok(v0) {
            if out.last().is_some_and(|p| !p.0.is_nan()) {
                out.push((f64::NAN, f64::NAN));
            }
            continue;
        }
        out.push((t0, v0));
        if k + 1 == n {
            break;
        }
        let (t1, v1) = (ts[k + 1], vs[k + 1]);
        if !ok(v1) {
            continue;
        }
        // 線分 (t0, v0)〜(t1, v1) を細かくする（深さ優先。右の端は次の回で入れる）
        let mut stack = vec![(t0, v0, t1, v1, 0u32)];
        while let Some((p, pv, q, qv, depth)) = stack.pop() {
            if len(p, pv, q, qv) <= 0.004 || total > 200_000 {
                if !(p == t0) {
                    out.push((p, pv));
                }
                continue;
            }
            if depth >= 14 {
                if !(p == t0) {
                    out.push((p, pv));
                }
                // 分けても縮まない（飛び）なら切る
                if len(p, pv, q, qv) > 0.05 {
                    out.push((f64::NAN, f64::NAN));
                }
                continue;
            }
            let mid = 0.5 * (p + q);
            let mv = eval(&fp, &[mid])[0];
            total += 1;
            if !ok(mv) {
                if !(p == t0) {
                    out.push((p, pv));
                }
                out.push((f64::NAN, f64::NAN));
                continue;
            }
            // 右半分を先に積む（左半分から取り出す）
            stack.push((mid, mv, q, qv, depth + 1));
            stack.push((p, pv, mid, mv, depth + 1));
        }
    }
    while out.last().is_some_and(|p| p.0.is_nan()) {
        out.pop();
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse(s: &str) -> Expr {
        crate::parser::parse(s).unwrap()
    }

    #[test]
    fn sign_changes_of_slope() {
        let p = Params::new();
        let m = monotone(&parse("x^2"), "x", (-3.0, 3.0), &p).unwrap();
        assert_eq!(m.iter().map(|m| m.dir).collect::<Vec<_>>(), vec![-1, 1]);
        assert!(m[0].hi.abs() < 1e-9);
        let m = monotone(&parse("x^3"), "x", (-3.0, 3.0), &p).unwrap();
        assert_eq!(m.len(), 1);
        // |x| の角（f′ = 0 にならずに符号が変わる）
        let m = monotone(&parse("abs(x - 0.3)"), "x", (-3.0, 3.0), &p).unwrap();
        assert_eq!(m.len(), 2);
        assert!((m[0].hi - 0.3).abs() < 1e-9, "{m:?}");
    }
}
