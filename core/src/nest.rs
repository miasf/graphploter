//! 入れ子の … の値（計画 `docs/plan-ellipsis.md` = 文書 19 の 2.4・EL3）。
//!
//! 読み取り（`ellipsis::nest`）は、入れ子を `@seqlim(m, ∞) #nest(m, 文脈, 種, 前置き, 確かめ)` に書き直す。
//! 文脈 $C_j(T)$ は穴 `#T` と周期の番号 `#j`（1 から）の式、種は `#j` の式（$m$ 段の打ち切りでは $j = m + 1$ の値）、
//! 前置き $P(T)$ は `#T` の式。$m$ 段の打ち切りの値は $T^{(m)} = P\bigl(C_1(C_2(\cdots C_m(t_0)\cdots))\bigr)$。
//! 展開の段（`expand.rs` の数列の極限）がこれを命令列にして [`Nest`] を作り、数列の極限の判定に渡す。
//!
//! - 自分に似た入れ子（B。文脈が `#j` を使わない）は前から $T_{j+1} = F(T_j)$ と計算し、計算した段を覚えて続きから計算する。
//!   1 段の計算は、漸化式の行（`a_{n+1} = F(a_n)`）の項と同じ道（複素数の命令列を 1 点で計算し、虚部が無視できれば実部）なので、
//!   同じ式を漸化式で書いた行の $\lim a_n$ とビットまで同じ値になる
//! - 番号が進む入れ子（C）は、段の数 $m$ ごとに内側から $j = m, m - 1, \dots, 1$ の順に計算し直す（頼まれた段をまとめて、
//!   同じ $j$ の所を 1 回の命令列の計算で）
//! - 座標を使う入れ子（$x^{x^{\cdots}}$。EL4）は、点ごとの極限（`pointwise.rs`）が点ごとに [`Nest::at`] で座標の値を入れた入れ子を作る。
//!   文脈・種・前置きの命令列の変数は、座標の後ろに穴・番号を並べたもの
//! - B は、ある段の値が $p$（1〜4）段前の値とビットまで同じになったら、そこから先は周期 $p$ でくり返す（$F$ は段によらない）。
//!   そこで計算をやめ、深い段はくり返しから読む（収束した点・あふれた点・値の無い点は数段〜数千段でそうなる。点ごとの極限が添字
//!   $2^{20}$ まで調べ直しても重くならない）

use crate::eval::{as_real, Program};
use num_complex::Complex64 as C;

/// 書き直した入れ子の記法の名前（`Expr::Op`）
pub const OP: &str = "#nest";
/// 文脈・前置きの穴の名前
pub const HOLE: &str = "#T";
/// 文脈・種の周期の番号の名前（1 から）
pub const INDEX: &str = "#j";

/// 覚えておく段の数の上限（B。これより深い段は覚えずに計算する）
const MAX_TRACE: usize = 1 << 22;

/// 入れ子の値（[`Nest::values`]）
#[derive(Clone)]
pub struct Nest {
    /// 文脈 $C_j(T)$（変数は [`HOLE`]・[`INDEX`] の順）
    step: Program,
    /// 種（変数は [`INDEX`]）
    seed: Program,
    /// 前置き $P(T)$（変数は [`HOLE`]）。無ければ $P(T) = T$
    prefix: Option<Program>,
    /// 文脈か種が番号を使う（C）
    progressive: bool,
    /// 種を数に置き換える（D11 の確かめ）
    seed_value: Option<f64>,
    /// B の計算した段 $T_0, T_1, \dots$（前置きの前）
    trace: Vec<f64>,
    /// B の段がくり返しに入ったか（くり返しの長さ $p$。`trace` の最後の $p$ 個がくり返す。EL4）
    period: Option<usize>,
    /// 座標の値（命令列の最初の変数。座標を使わない入れ子では空。EL4）
    at: Vec<f64>,
}

/// 2 つの段の値が同じ（ビットまで。NaN どうしも同じ）
fn same_bits(a: f64, b: f64) -> bool {
    a.to_bits() == b.to_bits() || (a.is_nan() && b.is_nan())
}

/// 漸化式の項と同じ実数の値（虚部が無視できないほど大きければ NaN）
fn real(v: C) -> f64 {
    if v.im == 0.0 || as_real(v).is_finite() {
        v.re
    } else {
        f64::NAN
    }
}

impl Nest {
    pub fn new(step: Program, seed: Program, prefix: Option<Program>, progressive: bool) -> Nest {
        Nest { step, seed, prefix, progressive, seed_value: None, trace: Vec::new(), period: None, at: Vec::new() }
    }

    /// 種を数 `t0` にした入れ子（D11: 種で値が変わるかの確かめ）
    pub fn with_seed(&self, t0: f64) -> Nest {
        Nest { seed_value: Some(t0), trace: Vec::new(), period: None, ..self.clone() }
    }

    /// 座標の値 `at` を入れた入れ子（EL4。命令列の最初の変数が座標）
    pub fn at(&self, at: &[f64]) -> Nest {
        Nest { at: at.to_vec(), trace: Vec::new(), period: None, ..self.clone() }
    }

    /// 番号が進む入れ子（C）か
    pub fn progressive(&self) -> bool {
        self.progressive
    }

    /// 命令列を `n` 点で計算する。入力は座標の値（`n` 個ずつくり返す）の後ろに `tail`
    fn eval(&self, prog: &Program, tail: &[&[f64]], out: &mut [C]) {
        if self.at.is_empty() {
            prog.eval_batch(tail, out);
            return;
        }
        let n = out.len();
        // 1 点（B の 1 段）は、入力の並びを作らずに座標の値をそのまま渡す（点ごとの極限は 1 点で数千段を計算する）
        if n == 1 && self.at.len() + tail.len() <= 8 {
            let mut inputs: [&[f64]; 8] = [&[]; 8];
            for (slot, v) in inputs.iter_mut().zip(&self.at) {
                *slot = std::slice::from_ref(v);
            }
            inputs[self.at.len()..self.at.len() + tail.len()].copy_from_slice(tail);
            prog.eval_batch(&inputs[..self.at.len() + tail.len()], out);
            return;
        }
        let columns: Vec<Vec<f64>> = self.at.iter().map(|&v| vec![v; n]).collect();
        let mut inputs: Vec<&[f64]> = columns.iter().map(Vec::as_slice).collect();
        inputs.extend_from_slice(tail);
        prog.eval_batch(&inputs, out);
    }

    fn seed_at(&self, j: f64) -> f64 {
        if let Some(t0) = self.seed_value {
            return t0;
        }
        let mut out = [C::default()];
        self.eval(&self.seed, &[&[j]], &mut out);
        real(out[0])
    }

    /// 段の数 `ms`（0 以上の整数。ほかは NaN）ごとの打ち切りの値 $T^{(m)}$
    pub fn values(&mut self, ms: &[f64]) -> Vec<f64> {
        let out = if self.progressive { self.progressive_values(ms) } else { self.self_similar_values(ms) };
        self.with_prefix(out)
    }

    /// 前置きの前の値 $T$ に前置き $P(T)$ を付ける
    fn with_prefix(&self, out: Vec<f64>) -> Vec<f64> {
        let Some(prefix) = &self.prefix else { return out };
        let mut v = vec![C::default(); out.len()];
        self.eval(prefix, &[&out], &mut v);
        v.into_iter().map(real).collect()
    }

    /// B の入れ子に、点ごとの座標 `ats` を入れた列（[`Lane`]。EL4）。段は種 $T_0$ だけ計算してある。
    /// 続きは [`Nest::advance`] で全部の点をそろえて計算する（1 段の命令列の計算 1 回で全部の点。1 点ずつより呼び出しの手間が少ない）
    pub fn lanes(&self, ats: &[Vec<f64>]) -> Vec<Lane> {
        ats.iter()
            .map(|at| {
                let nest = self.at(at);
                let t0 = nest.seed_at(1.0);
                Lane { nest, dense: vec![t0], marks: Vec::new(), cycle: None, tip: 0, recent: vec![t0] }
            })
            .collect()
    }

    /// 列 `lanes` のうち `which` の点を、段 `last` まで（くり返しに入ったらそこまで）そろえて前から計算する（B だけ）。
    /// 段 `dense` より前の値は全部、それより先は `marks`（小さい順）の段の値だけを覚える。`which` の点は同じ段まで計算してあること
    pub fn advance(&self, lanes: &mut [Lane], which: &[usize], dense: usize, marks: &[usize], last: usize) {
        let mut active: Vec<usize> = which.iter().copied().filter(|&i| lanes[i].cycle.is_none() && lanes[i].tip < last).collect();
        let Some(&first) = active.first() else { return };
        let mut j = lanes[first].tip + 1;
        let coords = self.at.len().max(lanes[first].nest.at.len());
        let mut columns: Vec<Vec<f64>> = vec![Vec::new(); coords];
        let (mut t, mut js, mut out): (Vec<f64>, Vec<f64>, Vec<C>) = (Vec::new(), Vec::new(), Vec::new());
        let mut changed = true;
        let mut mark = marks.partition_point(|&m| m < j);
        while !active.is_empty() && j <= last {
            if changed {
                for (k, col) in columns.iter_mut().enumerate() {
                    col.clear();
                    col.extend(active.iter().map(|&i| lanes[i].nest.at[k]));
                }
                js.resize(active.len(), 0.0);
                out.resize(active.len(), C::default());
            }
            t.clear();
            t.extend(active.iter().map(|&i| lanes[i].recent[0]));
            js.fill(j as f64);
            let mut inputs: Vec<&[f64]> = columns.iter().map(Vec::as_slice).collect();
            inputs.push(&t);
            inputs.push(&js);
            self.step.eval_batch(&inputs, &mut out);
            while mark < marks.len() && marks[mark] < j {
                mark += 1;
            }
            let marked = mark < marks.len() && marks[mark] == j;
            for (k, &i) in active.iter().enumerate() {
                let lane = &mut lanes[i];
                let v = real(out[k]);
                if j < dense {
                    lane.dense.push(v);
                }
                if marked {
                    lane.marks.push((j, v));
                }
                lane.recent.insert(0, v);
                lane.recent.truncate(5);
                lane.tip = j;
                // p 段前とビットまで同じなら、ここから先は周期 p でくり返す（[`Nest::values`] と同じ）
                if let Some(p) = (1..=4).find(|&p| lane.recent.len() > p && same_bits(v, lane.recent[p])) {
                    lane.cycle = Some((j + 1 - p, lane.recent[..p].iter().rev().copied().collect()));
                }
            }
            let before = active.len();
            active.retain(|&i| lanes[i].cycle.is_none());
            changed = active.len() != before;
            j += 1;
        }
    }

    /// B: 前から $T_{j+1} = F(T_j)$
    fn self_similar_values(&mut self, ms: &[f64]) -> Vec<f64> {
        let usable = |m: f64| m.is_finite() && m >= 0.0 && m.fract() == 0.0;
        if self.trace.is_empty() {
            let t0 = self.seed_at(1.0);
            self.trace.push(t0);
        }
        let want = ms.iter().copied().filter(|&m| usable(m)).fold(0.0, f64::max) as usize;
        let mut out = [C::default()];
        let keep = want.min(MAX_TRACE);
        while self.period.is_none() && self.trace.len() <= keep {
            let j = self.trace.len() as f64;
            let t = *self.trace.last().unwrap();
            self.eval(&self.step, &[&[t], &[j]], &mut out);
            let v = real(out[0]);
            self.trace.push(v);
            // p 段前とビットまで同じなら、ここから先は周期 p でくり返す
            let len = self.trace.len();
            self.period = (1..=4).find(|&p| len > p && same_bits(v, self.trace[len - 1 - p]));
        }
        ms.iter()
            .map(|&m| {
                if !usable(m) {
                    return f64::NAN;
                }
                let m = m as usize;
                if m < self.trace.len() {
                    return self.trace[m];
                }
                let last = self.trace.len() - 1;
                if let Some(p) = self.period {
                    return self.trace[last - p + 1 + (m - last - 1) % p];
                }
                // 覚えておく上限より深い段は、覚えた最後の段から計算する
                let mut t = self.trace[last];
                for j in self.trace.len()..=m {
                    self.eval(&self.step, &[&[t], &[j as f64]], &mut out);
                    t = real(out[0]);
                }
                t
            })
            .collect()
    }

    /// C: 段の数ごとに、種 $S(m + 1)$ から $j = m, m - 1, \dots, 1$ の順に $T \leftarrow C_j(T)$
    fn progressive_values(&self, ms: &[f64]) -> Vec<f64> {
        let mut out = vec![f64::NAN; ms.len()];
        // 段の数の大きい順に並べ、j が段の数以下の所だけを計算する（並べた列の先頭から）
        let mut lanes: Vec<(usize, u64)> = ms
            .iter()
            .enumerate()
            .filter(|(_, m)| m.is_finite() && **m >= 0.0 && m.fract() == 0.0)
            .map(|(i, m)| (i, *m as u64))
            .collect();
        lanes.sort_by(|a, b| b.1.cmp(&a.1));
        let Some(&(_, top)) = lanes.first() else { return out };
        let mut t: Vec<f64> = lanes.iter().map(|&(_, m)| self.seed_at(m as f64 + 1.0)).collect();
        let mut js = vec![0.0; lanes.len()];
        let mut v = vec![C::default(); lanes.len()];
        let mut active = 0;
        for j in (1..=top).rev() {
            while active < lanes.len() && lanes[active].1 >= j {
                active += 1;
            }
            js[..active].fill(j as f64);
            self.eval(&self.step, &[&t[..active], &js[..active]], &mut v[..active]);
            for (x, y) in t[..active].iter_mut().zip(&v[..active]) {
                *x = real(*y);
            }
        }
        for (&(i, _), value) in lanes.iter().zip(t) {
            out[i] = value;
        }
        out
    }
}

thread_local! {
    /// 選んだ段（D13。座標を使う入れ子の行を、極限でなくこの段で打ち切った値で描く。None なら極限。`lib.rs` の `ellipsis_style`）
    static STAGE: std::cell::Cell<Option<f64>> = const { std::cell::Cell::new(None) };
}

/// 座標を使う入れ子を描く段を決める（D13。None なら極限）。戻り値を捨てると極限に戻る（`plot` の 1 回だけ効かせる）
#[must_use]
pub fn set_stage(m: Option<f64>) -> StageGuard {
    STAGE.with(|s| s.set(m.filter(|m| m.is_finite() && *m >= 0.0).map(f64::floor)));
    StageGuard
}

/// [`set_stage`] の段を、捨てたときに極限に戻す
pub struct StageGuard;

impl Drop for StageGuard {
    fn drop(&mut self) {
        STAGE.with(|s| s.set(None));
    }
}

/// 選んだ段（[`set_stage`]）
pub fn stage() -> Option<f64> {
    STAGE.with(std::cell::Cell::get)
}

/// 座標を入れた B の入れ子の、そろえて計算した段（[`Nest::lanes`]・[`Nest::advance`]。点ごとの極限が使う。EL4）
pub struct Lane {
    /// 座標を入れた入れ子（覚えていない段はこれで計算し直す）
    nest: Nest,
    /// 段 $T_0, T_1, \dots$（前置きの前。[`Nest::advance`] の `dense` まで）
    dense: Vec<f64>,
    /// それより先の、覚えた段（段の小さい順）
    marks: Vec<(usize, f64)>,
    /// くり返しに入った段 $s$ と、$T_s, \dots, T_{s+p-1}$
    cycle: Option<(usize, Vec<f64>)>,
    /// 計算した最後の段
    tip: usize,
    /// 最後の段から前へ 5 段まで（新しい順）
    recent: Vec<f64>,
}

impl Lane {
    /// 段の数 `ms` ごとの打ち切りの値（[`Nest::values`] と同じ値。覚えていない段は、この点だけ計算し直す）
    pub fn values(&mut self, ms: &[f64]) -> Vec<f64> {
        let raw: Vec<f64> = ms
            .iter()
            .map(|&m| {
                if !(m.is_finite() && m >= 0.0 && m.fract() == 0.0) {
                    return f64::NAN;
                }
                let m = m as usize;
                if m < self.dense.len() {
                    return self.dense[m];
                }
                if let Some((s, c)) = &self.cycle {
                    if m >= *s {
                        return c[(m - s) % c.len()];
                    }
                }
                if let Ok(k) = self.marks.binary_search_by_key(&m, |e| e.0) {
                    return self.marks[k].1;
                }
                self.nest.self_similar_values(&[m as f64])[0]
            })
            .collect();
        self.nest.with_prefix(raw)
    }

    /// くり返しに入っていれば、くり返す値（前置きを付けた値）
    pub fn settled(&self) -> Option<Vec<f64>> {
        self.cycle.as_ref().map(|(_, c)| self.nest.with_prefix(c.clone()))
    }
}
