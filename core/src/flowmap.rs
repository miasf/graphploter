//! 点をまとめて流す解法（文書 4 `docs/plan-visual-extras.md` の B1・2.3）。
//!
//! 吸引域・FTLE では、画素の数（6 万個ほど）だけ常微分方程式を解く。1 点ずつ [`crate::ode::solve`] で解くと、
//! 式を読む手間が 1 回の右辺ごとにかかって遅い。ここではすべての点を並べ、**点ごとに時刻・刻み幅を持ったまま**、
//! まだ進めている点の全部に 1 歩を試す。右辺は、進めている点だけを詰めた列で [`Program::eval_batch`] を 1 回ずつ呼ぶ。
//!
//! 1 歩の中身（係数・誤差の見積もり・受け入れ・やり直し・刻み幅の直し方・止め方）は [`crate::ode::solve_with`] と 1 文字ずつ同じ。
//! なので答えは 1 点ずつ解いたものと（`eval_batch` の丸めを除いて）同じになる（`core/tests/flow_pictures.rs`）。
//!
//! 点の並び: 進めている点を「枠」に詰めて持つ（`Live`）。止まった点は、その歩の終わりに枠から外して前に詰める（順は保つ）。

use crate::eval::Program;
use crate::ode::{floor_scale, min_step, A, B5, C, E};

/// 解く方程式 $\mathbf y' = \mathbf f(\mathbf y, t)$
pub struct FlowSystem<'a> {
    /// 成分ごとの右辺。変数は状態の `dims` 個と、最後に $t$（式が使う所までの先頭の変数だけを渡す。`lib.rs` の `ode_rhs` と同じ）
    pub rhs: &'a [Program],
    pub dims: usize,
}

/// 点が止まった理由
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Stop {
    /// 時刻 `t1` に着いた
    Reached,
    /// 呼び出し側の `stop` が真を返した
    Asked,
    /// 状態のどれかの成分の絶対値が `limit` を超えた（表示範囲の 8 倍の箱を出た）
    Escaped,
    /// 右辺の値が有限でなく、刻みを小さくしても進めなかった（初めの点で右辺が有限でないときも）
    NotFinite,
    /// 誤差が許しを超えたまま、刻みが小さくなりすぎた（[`crate::ode::solve_with`] が黙って止まる所。値は有限）
    Stalled,
    /// 歩数（やり直しも数える）の上限
    StepLimit,
}

/// 点ごとの結果
#[derive(Debug, Clone, PartialEq)]
pub struct FlowEnd {
    /// 最後の状態（止まった時刻の）
    pub state: Vec<f64>,
    /// 止まった時刻
    pub t: f64,
    pub stop: Stop,
    /// 試した歩の数（やり直しも数える。[`crate::ode::solve_with`] の歩数と同じ数え方）
    pub steps: u32,
}

/// 解き方
#[derive(Debug, Clone, Copy)]
pub struct FlowOptions {
    pub t0: f64,
    /// 着く時刻（`t1 < t0` なら過去へ）
    pub t1: f64,
    /// 状態の成分の絶対値がこれを超えたら止める（[`crate::ode::Options::limit`] と同じ）
    pub limit: f64,
    /// 1 点の歩数の上限（2.3 の 2 万歩）
    pub max_steps: u32,
}

/// 1 点の歩数の上限の既定（2.3）
pub const MAX_STEPS: u32 = 20_000;

impl FlowOptions {
    pub fn new(t0: f64, t1: f64, limit: f64) -> FlowOptions {
        FlowOptions { t0, t1, limit, max_steps: MAX_STEPS }
    }
}

/// 進めている点（枠ごとに詰めた列）
struct Live {
    /// 枠ごとの、元の点の番号
    idx: Vec<usize>,
    t: Vec<f64>,
    h: Vec<f64>,
    steps: Vec<u32>,
    /// 誤差の許しの絶対の床（10⁻⁹·[`floor_scale`]。初めの状態で決まる）
    atol: Vec<f64>,
    /// y[c][枠]: 状態の成分 c
    y: Vec<Vec<f64>>,
    /// k[s][c][枠]: 歩の s 段目の右辺の成分 c（k[0] は今の点での右辺）
    k: Vec<Vec<Vec<f64>>>,
}

impl Live {
    fn len(&self) -> usize {
        self.idx.len()
    }

    /// `keep` が偽の枠を外して前に詰める（順は保つ）
    fn compact(&mut self, keep: &[bool]) {
        let mut w = 0;
        for r in 0..self.len() {
            if !keep[r] {
                continue;
            }
            if w != r {
                self.idx[w] = self.idx[r];
                self.t[w] = self.t[r];
                self.h[w] = self.h[r];
                self.steps[w] = self.steps[r];
                self.atol[w] = self.atol[r];
                for col in self.y.iter_mut() {
                    col[w] = col[r];
                }
                // k[1..6] は歩ごとに書き直すので、持ち越すのは k[0] だけ
                for col in self.k[0].iter_mut() {
                    col[w] = col[r];
                }
            }
            w += 1;
        }
        self.idx.truncate(w);
        self.t.truncate(w);
        self.h.truncate(w);
        self.steps.truncate(w);
        self.atol.truncate(w);
        for col in self.y.iter_mut() {
            col.truncate(w);
        }
        for stage in self.k.iter_mut() {
            for col in stage.iter_mut() {
                col.truncate(w);
            }
        }
    }
}

/// 右辺をまとめて計算する。`cols` は状態の `dims` 列と時刻の列（どれも同じ長さ）。結果を `out[c][at..]` に書く
fn eval_rhs(sys: &FlowSystem, cols: &[&[f64]], out: &mut [Vec<f64>], at: usize) {
    let n = cols[0].len();
    if n == 0 {
        return;
    }
    for (c, p) in sys.rhs.iter().enumerate() {
        p.eval_batch_real(&cols[..p.vars().len()], &mut out[c][at..at + n]);
    }
}

/// `Sum` の初めの値（`(0..s).map(..).sum::<f64>()` と同じ丸めにするため、その初めの値から足す）
fn sum_zero() -> f64 {
    std::iter::empty::<f64>().sum()
}

/// `out[r] = y[r] + h[r]·Σ_j w[j]·k[j][r]`（j の小さい順に左から足す。[`crate::ode::solve_with`] の
/// `y + h·(0..s).map(..).sum()` と同じ順・同じ丸め）。段の数 S は定数にして、点の向きにまとめて計算させる
#[inline(always)]
fn combine<const S: usize>(out: &mut [f64], y: &[f64], h: &[f64], k: [&[f64]; S], w: [f64; S]) {
    let zero = sum_zero();
    let len = out.len();
    let (y, h) = (&y[..len], &h[..len]);
    let k = k.map(|col| &col[..len]);
    for r in 0..len {
        let mut a = zero;
        for j in 0..S {
            a += w[j] * k[j][r];
        }
        out[r] = y[r] + h[r] * a;
    }
}

/// 誤差の比: `err[r] = max(err[r], |h[r]·Σ_j w[j]·k[j][r]| / (atol[r] + 10⁻⁶·max(|y[r]|, |y5[r]|)))`（成分ごとの許し。#315。
/// [`crate::ode::solve_with`] と同じ順・同じ丸め。NaN の成分は max に入らない）
#[inline(always)]
fn error_max<const S: usize>(err: &mut [f64], h: &[f64], k: [&[f64]; S], w: [f64; S], y: &[f64], y5: &[f64], atol: &[f64]) {
    let zero = sum_zero();
    let len = err.len();
    let (h, y, y5, atol) = (&h[..len], &y[..len], &y5[..len], &atol[..len]);
    let k = k.map(|col| &col[..len]);
    for r in 0..len {
        let mut a = zero;
        for j in 0..S {
            a += w[j] * k[j][r];
        }
        let big = f64::max(f64::max(0.0, y[r].abs()), y5[r].abs());
        err[r] = f64::max(err[r], (h[r] * a).abs() / (atol[r] + 1e-6 * big));
    }
}

/// 成分 `c` の、枠 `b0..b0 + out.len()` の [`combine`]（`w.len()` 段）
fn stage_combine(out: &mut [f64], y: &[f64], h: &[f64], k: &[Vec<Vec<f64>>], w: &[f64], c: usize, b0: usize) {
    let b1 = b0 + out.len();
    macro_rules! go {
        ($stages:literal) => {
            combine::<$stages>(out, &y[b0..b1], &h[b0..b1], std::array::from_fn(|j| &k[j][c][b0..b1]), std::array::from_fn(|j| w[j]))
        };
    }
    match w.len() {
        1 => go!(1),
        2 => go!(2),
        3 => go!(3),
        4 => go!(4),
        5 => go!(5),
        6 => go!(6),
        7 => go!(7),
        _ => unreachable!("ドルマン・プリンス法は 7 段"),
    }
}

/// 1 歩を、この数の枠ずつまとめて試す（全部の枠を 1 段ずつ進めると、段の列（7 段 × 成分 × 点）がキャッシュに収まらない）
const BLOCK: usize = 1024;

/// 刻み幅を直す倍率の `powf` を省ける範囲（答えは同じ）: 受け入れた歩の倍率 `(0.9·err^(−1/5)).min(5)` は、
/// err ≤ 0.18⁵ = 1.89×10⁻⁴ なら 5（err = 1.8×10⁻⁴ で 0.9·err^(−1/5) = 5.05。`powf` の丸めの誤差はずっと小さい）。
/// やり直す歩の倍率 `(0.9·err^(−1/5)).max(0.2)` は、err ≥ 4.5⁵ = 1845 なら 0.2（err = 1900 で 0.197）
const GROW_CAPPED_BELOW: f64 = 1.8e-4;
const SHRINK_CAPPED_ABOVE: f64 = 1900.0;

/// 止める判定（[`flow_batch`]）: `(点の番号, 状態, 時刻, その点の右辺)` が真なら、その点を止める
pub type StopFn<'a> = dyn FnMut(usize, &[f64], f64, &[f64]) -> bool + 'a;

/// 点 `starts` を、時刻 `opt.t0` から `opt.t1` へまとめて流す。`stop(点の番号, 状態, 時刻, 右辺)` が真なら、その点を止める
/// （受け入れた歩ごとに呼ぶ。初めの点では呼ばない。右辺は新しい点での値で、ドルマン・プリンス法の 7 段目そのもの）。結果は `starts` と同じ順
///
/// 速さのための形（文書 4 の B8 の 6。答えは [`crate::ode::solve_with`] とビット単位で同じまま）:
/// 段の和は 1 回のなめで足す（[`combine`]）、右辺は実数の列に直に書く、誤差の比は列ごとにまとめて求め、
/// 刻み幅の倍率の `powf` は上下の端で値が決まっている所では呼ばない、止まった点の詰め直しは 1 歩に 1 回
pub fn flow_batch(sys: &FlowSystem, starts: &[Vec<f64>], opt: FlowOptions, stop: &mut StopFn) -> Vec<FlowEnd> {
    flow_batch_with(sys, starts, opt, stop, &mut || {})
}

/// [`flow_batch`] と同じ。1 歩ごと（すべての点の受け入れ・やり直しが済んだ後）に `between` を呼ぶ
/// （`stop` でためた点を、歩の間にまとめて調べるため。吸引域の「安定な平衡点の近くで止める」判定。B8 の 4）
pub fn flow_batch_with(sys: &FlowSystem, starts: &[Vec<f64>], opt: FlowOptions, stop: &mut StopFn, between: &mut dyn FnMut()) -> Vec<FlowEnd> {
    let n = sys.dims;
    assert_eq!(sys.rhs.len(), n);
    let (t0, t1) = (opt.t0, opt.t1);
    let mut ends: Vec<Option<FlowEnd>> = vec![None; starts.len()];
    let finish = |ends: &mut Vec<Option<FlowEnd>>, i: usize, state: Vec<f64>, t: f64, why: Stop, steps: u32| {
        ends[i] = Some(FlowEnd { state, t, stop: why, steps });
    };
    if t1 == t0 || n == 0 {
        return starts.iter().map(|s| FlowEnd { state: s.clone(), t: t0, stop: Stop::Reached, steps: 0 }).collect();
    }
    let dir = (t1 - t0).signum();
    let span = (t1 - t0).abs();
    let h0 = (span / 100.0).min(0.01 * span.max(1.0)) * dir;
    let m = starts.len();
    let mut live = Live {
        idx: (0..m).collect(),
        t: vec![t0; m],
        h: vec![h0; m],
        steps: vec![0; m],
        atol: starts.iter().map(|s| 1e-9 * floor_scale(s)).collect(),
        y: (0..n).map(|c| starts.iter().map(|s| s[c]).collect()).collect(),
        k: (0..7).map(|_| vec![vec![0.0; m]; n]).collect(),
    };
    let mut tcol = vec![t0; m];
    let mut tmp: Vec<Vec<f64>> = vec![vec![0.0; m]; n];
    let mut y5: Vec<Vec<f64>> = vec![vec![0.0; m]; n];
    let mut errmax = vec![0.0; m];
    // 枠ごとの、誤差 / 許し（5 次の解に有限でない値があれば NaN）
    let mut ratio = vec![0.0; m];
    let mut keep = vec![true; m];
    let mut state = vec![0.0; n];
    let mut slope = vec![0.0; n];

    // 初めの点の右辺。有限でなければ解き始められない（solve_with と同じ）
    {
        let mut cols: Vec<&[f64]> = live.y.iter().map(|c| &c[..]).collect();
        cols.push(&tcol);
        let (k0, _) = live.k.split_at_mut(1);
        eval_rhs(sys, &cols, &mut k0[0], 0);
    }
    for r in 0..m {
        keep[r] = (0..n).all(|c| live.k[0][c][r].is_finite());
        if !keep[r] {
            finish(&mut ends, r, starts[r].clone(), t0, Stop::NotFinite, 0);
        } else if opt.max_steps == 0 {
            // 歩数の上限 0: 1 歩も試さない（t0 ≠ t1 なので、着いてはいない）
            finish(&mut ends, r, starts[r].clone(), t0, Stop::StepLimit, 0);
            keep[r] = false;
        }
    }
    live.compact(&keep);

    while live.len() > 0 {
        let len = live.len();
        // 歩の前: 歩数を数え、最後の歩は t1 ちょうどに合わせる（着いた・歩数の上限の点は、前の歩の終わりで外してある）
        for r in 0..len {
            live.steps[r] += 1;
            if (live.t[r] + live.h[r] - t1) * dir > 0.0 {
                live.h[r] = t1 - live.t[r];
            }
        }

        // 6 段（1〜6）の右辺を、詰めた列でまとめて（BLOCK 個の枠ずつ）。5 次の解と誤差も。
        // 和は solve_with の `(0..s).map(..).sum()` と同じ順（j の小さい順に左から足す。初めの値も `Sum` と同じ）
        for b0 in (0..len).step_by(BLOCK) {
            let b1 = (b0 + BLOCK).min(len);
            for s in 1..7 {
                for c in 0..n {
                    stage_combine(&mut tmp[c][b0..b1], &live.y[c], &live.h, &live.k, &A[s][..s], c, b0);
                }
                for ((t, t0), h) in tcol[b0..b1].iter_mut().zip(&live.t[b0..b1]).zip(&live.h[b0..b1]) {
                    *t = t0 + C[s] * h;
                }
                let mut cols: Vec<&[f64]> = tmp.iter().map(|c| &c[b0..b1]).collect();
                cols.push(&tcol[b0..b1]);
                eval_rhs(sys, &cols, &mut live.k[s], b0);
            }
            errmax[b0..b1].fill(0.0);
            for c in 0..n {
                stage_combine(&mut y5[c][b0..b1], &live.y[c], &live.h, &live.k, &B5, c, b0);
                let k: [&[f64]; 7] = std::array::from_fn(|j| &live.k[j][c][b0..b1]);
                error_max::<7>(&mut errmax[b0..b1], &live.h[b0..b1], k, E, &live.y[c][b0..b1], &y5[c][b0..b1], &live.atol[b0..b1]);
            }
        }

        // 誤差の比（列ごと）: 成分ごとの比の最大（error_max。solve_with と同じ。NaN の成分は最大に入らない（f64::max）ので、
        // 並べる順によらない）。5 次の解に有限でない値があれば NaN にしておく
        let big = &mut ratio[..len];
        big.copy_from_slice(&errmax[..len]);
        for col in y5.iter() {
            for (b, v) in big.iter_mut().zip(&col[..len]) {
                if !v.is_finite() {
                    *b = f64::NAN;
                }
            }
        }

        // 点ごとに受け入れ・やり直し・止める。止まらなかった点は、着いた・歩数の上限も見る（次の歩の前に見るのと同じ）
        keep.clear();
        keep.resize(len, true);
        for r in 0..len {
            let i = live.idx[r];
            let h = live.h[r];
            let err = ratio[r];
            if !err.is_finite() {
                // 値が有限でない: 刻みを小さくしてやり直す。小さくしすぎたら、そこで止める
                live.h[r] = h * 0.25;
                if live.h[r].abs() < min_step(span, live.t[r]) {
                    let st = (0..n).map(|c| live.y[c][r]).collect();
                    finish(&mut ends, i, st, live.t[r], Stop::NotFinite, live.steps[r]);
                    keep[r] = false;
                    continue;
                }
            } else if err > 1.0 {
                let f = if err >= SHRINK_CAPPED_ABOVE { 0.2 } else { (0.9 * err.powf(-0.2)).max(0.2) };
                live.h[r] = h * f;
                if live.h[r].abs() < min_step(span, live.t[r]) {
                    let st = (0..n).map(|c| live.y[c][r]).collect();
                    finish(&mut ends, i, st, live.t[r], Stop::Stalled, live.steps[r]);
                    keep[r] = false;
                    continue;
                }
            } else {
                // 受け入れる
                for c in 0..n {
                    state[c] = y5[c][r];
                    slope[c] = live.k[6][c][r];
                }
                let asked = stop(i, &state, live.t[r] + h, &slope);
                live.t[r] += h;
                for c in 0..n {
                    live.y[c][r] = state[c];
                    live.k[0][c][r] = slope[c];
                }
                let why = if asked {
                    Some(Stop::Asked)
                } else if state.iter().any(|v| v.abs() > opt.limit) {
                    Some(Stop::Escaped)
                } else {
                    None
                };
                if let Some(why) = why {
                    finish(&mut ends, i, state.clone(), live.t[r], why, live.steps[r]);
                    keep[r] = false;
                    continue;
                }
                let e = err.max(1e-10);
                let f = if e < GROW_CAPPED_BELOW { 5.0 } else { (0.9 * e.powf(-0.2)).min(5.0) };
                live.h[r] = h * f;
                // 刻みが時刻の丸めより小さい: 進めない（solve_with の受け入れの後の t + h = t と同じ。#316）
                if (t1 - live.t[r]) * dir > 0.0 && live.t[r] + live.h[r] == live.t[r] {
                    let st = (0..n).map(|c| live.y[c][r]).collect();
                    finish(&mut ends, i, st, live.t[r], Stop::Stalled, live.steps[r]);
                    keep[r] = false;
                    continue;
                }
            }
            if (t1 - live.t[r]) * dir <= 0.0 {
                let st = (0..n).map(|c| live.y[c][r]).collect();
                finish(&mut ends, i, st, live.t[r], Stop::Reached, live.steps[r]);
                keep[r] = false;
            } else if live.steps[r] >= opt.max_steps {
                let st = (0..n).map(|c| live.y[c][r]).collect();
                finish(&mut ends, i, st, live.t[r], Stop::StepLimit, live.steps[r]);
                keep[r] = false;
            }
        }
        if keep.iter().any(|k| !k) {
            live.compact(&keep);
        }
        between();
    }
    ends.into_iter().map(|e| e.expect("すべての点が止まる")).collect()
}
