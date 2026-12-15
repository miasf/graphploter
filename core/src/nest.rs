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
        Nest { step, seed, prefix, progressive, seed_value: None, trace: Vec::new() }
    }

    /// 種を数 `t0` にした入れ子（D11: 種で値が変わるかの確かめ）
    pub fn with_seed(&self, t0: f64) -> Nest {
        Nest { seed_value: Some(t0), trace: Vec::new(), ..self.clone() }
    }

    fn seed_at(&self, j: f64) -> f64 {
        if let Some(t0) = self.seed_value {
            return t0;
        }
        let mut out = [C::default()];
        self.seed.eval_batch(&[&[j]], &mut out);
        real(out[0])
    }

    /// 段の数 `ms`（0 以上の整数。ほかは NaN）ごとの打ち切りの値 $T^{(m)}$
    pub fn values(&mut self, ms: &[f64]) -> Vec<f64> {
        let mut out = if self.progressive { self.progressive_values(ms) } else { self.self_similar_values(ms) };
        if let Some(prefix) = &self.prefix {
            let mut v = vec![C::default(); out.len()];
            prefix.eval_batch(&[&out], &mut v);
            out = v.into_iter().map(real).collect();
        }
        out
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
        while self.trace.len() <= keep {
            let j = self.trace.len() as f64;
            let t = *self.trace.last().unwrap();
            self.step.eval_batch(&[&[t], &[j]], &mut out);
            self.trace.push(real(out[0]));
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
                // 覚えておく上限より深い段は、覚えた最後の段から計算する
                let mut t = *self.trace.last().unwrap();
                for j in self.trace.len()..=m {
                    self.step.eval_batch(&[&[t], &[j as f64]], &mut out);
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
            self.step.eval_batch(&[&t[..active], &js[..active]], &mut v[..active]);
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
