//! 級数の収束（計画 `docs/plan-analysis.md` の X2・X3）。
//!
//! X2: $\lim_{n\to\infty}\sum_{k=a}^{n} t(k)$ の部分和 $S_n$ を、項を 1 回ずつだけ計算して累積で求める
//! （今までは $S_n$ を添字ごとに $\Sigma$ を展開し直していたので、添字は 4,096 まで・項が 2,000 を超えると 512 までだった）。

use crate::eval::Program;

/// 部分和の極限で調べる上の端の添字の上限（$2^{20}$）
pub(crate) const MAX_TERMS: u64 = 1 << 20;

/// 1 つの部分和で足す項の数の上限（始まりの添字が 0 や負でも、上の端 $2^{20}$ まで足せるように、その 2 倍）
const MAX_COUNT: u64 = 2 * MAX_TERMS;

/// 項をまとめて計算する数。途中の和（チェックポイント）もこの間隔で覚える
const BLOCK: usize = 4096;

/// 和に効かない項（和の 10⁻¹⁷ 倍以下）がこれだけ続いた後は、実数にならない項を飛ばす
const SETTLED: u32 = 64;

/// Neumaier の補償つき和（`sum_to_infinity` と同じ）の途中の状態
#[derive(Clone, Copy, Default)]
struct Acc {
    sum: f64,
    comp: f64,
    /// 和に効かない項が続いた数
    small: u32,
}

impl Acc {
    fn add(&mut self, t: f64) {
        if !t.is_finite() {
            // 1/2^k・1/k! は k が大きいと途中の 2^k・k! があふれて NaN になる（1/∞ は NaN）。その前に項が和に効かなくなって
            // いれば（f64 の和はもう変わらない）、飛ばす。そうでなければ、その先の和は NaN
            if self.small < SETTLED {
                self.sum = f64::NAN;
            }
            return;
        }
        let n = self.sum + t;
        self.comp += if self.sum.abs() >= t.abs() { (self.sum - n) + t } else { (t - n) + self.sum };
        self.sum = n;
        let total = self.value();
        self.small = if total != 0.0 && t.abs() <= 1e-17 * total.abs() { self.small.saturating_add(1) } else { 0 };
    }

    fn value(self) -> f64 {
        self.sum + self.comp
    }
}

/// 項 term(k)（k = start, start + 1, …）の部分和。項は 1 回ずつだけ計算し、[`BLOCK`] 項ごとの途中の和を覚えておいて、
/// 後から別の添字を聞かれても、近いチェックポイントから続きを足す
pub(crate) struct PartialSums<'a> {
    term: &'a Program,
    start: i64,
    /// `checkpoints[i]`: 初めの `i · BLOCK` 項の和
    checkpoints: Vec<Acc>,
}

impl<'a> PartialSums<'a> {
    pub(crate) fn new(term: &'a Program, start: i64) -> Self {
        Self { term, start, checkpoints: vec![Acc::default()] }
    }

    /// 項 term(start + i)（i = from, from + 1, …, from + count − 1）
    fn terms(&self, from: u64, count: usize) -> Vec<f64> {
        let ks: Vec<f64> = (0..count as u64).map(|i| (self.start + (from + i) as i64) as f64).collect();
        let mut out = vec![0.0; count];
        self.term.eval_batch_real(&[&ks], &mut out);
        out
    }

    /// 初めの `count` 項の和（`count` ≤ [`MAX_COUNT`]）。実数でない項（NaN・∞）があれば、それより先は NaN（[`Acc::add`]）
    fn first(&mut self, count: u64, cursor: &mut Option<(u64, Acc)>) -> f64 {
        let block = (count / BLOCK as u64) as usize;
        while self.checkpoints.len() <= block {
            let last = *self.checkpoints.last().unwrap();
            let next = if last.value().is_finite() {
                let from = (self.checkpoints.len() - 1) as u64 * BLOCK as u64;
                let mut acc = last;
                self.terms(from, BLOCK).into_iter().for_each(|t| acc.add(t));
                acc
            } else {
                Acc { sum: f64::NAN, comp: 0.0, small: 0 }
            };
            self.checkpoints.push(next);
        }
        // 前に聞かれた添字が同じブロックの中で手前なら、そこから続ける（連続した添字の区間を 1 回で足す）
        let base = block as u64 * BLOCK as u64;
        let (from, mut acc) = match *cursor {
            Some((done, acc)) if done >= base && done <= count => (done, acc),
            _ => (base, self.checkpoints[block]),
        };
        if count > from && acc.value().is_finite() {
            self.terms(from, (count - from) as usize).into_iter().for_each(|t| acc.add(t));
        }
        *cursor = Some((count, acc));
        acc.value()
    }

    /// 添字 n（上の端）ごとの部分和 $S_n = \sum_{k=\text{start}}^{n} t(k)$。n < start は 0（空の和）。
    /// n が整数でない・項が [`MAX_COUNT`] 個を超える・それまでの項に実数でないもの（和に効かなくなった後のものは除く）があれば NaN
    pub(crate) fn values(&mut self, ns: &[f64]) -> Vec<f64> {
        let mut order: Vec<usize> = (0..ns.len()).collect();
        order.sort_by(|&i, &j| ns[i].total_cmp(&ns[j]));
        let mut out = vec![f64::NAN; ns.len()];
        let mut cursor = None;
        for i in order {
            let n = ns[i];
            if !n.is_finite() || n.fract() != 0.0 {
                continue;
            }
            let count = n - self.start as f64 + 1.0;
            out[i] = if count <= 0.0 {
                0.0
            } else if count <= MAX_COUNT as f64 {
                self.first(count as u64, &mut cursor)
            } else {
                f64::NAN
            };
        }
        out
    }
}

/// 項 term(k)（k = start, start + 1, …）の部分和 $S_n$ を、n = `at`（上の端の添字）の所だけ返す
pub fn partial_sums(term: &Program, start: i64, at: &[u64]) -> Vec<f64> {
    let ns: Vec<f64> = at.iter().map(|&n| n as f64).collect();
    PartialSums::new(term, start).values(&ns)
}
