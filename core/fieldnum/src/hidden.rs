//! 見えない状態の列（隠れマルコフ）: 前向きの和・後ろ向きの和・一番起きやすい道。推移の行列は、時刻ごとに違ってよい。
//!
//! 状態は $n$ 個、時刻は $0,\dots,T-1$。`start[i]` は初めの確率、`moves[t][i·n+j]` は時刻 $t$ から $t+1$ へ $i\to j$ の確率、
//! `seen[t][i]` は時刻 $t$ に状態 $i$ で、その観測が出る確率。数の型は [`Number`]（分数なら答えも正確）。
//! 浮動小数点数では、長い列で 0 につぶれないように時刻ごとに割って、割った数の対数を別に持つ（[`Forward::logs`]）

use crate::markov::Number;

/// 大小を比べられる数
pub trait Compared: Number {
    fn more(&self, o: &Self) -> bool;
    /// 割って大きさをそろえるときの、割る数（分数なら割らない）
    fn scale(sum: &Self) -> Option<Self>;
    fn ln(&self) -> f64;
}

impl Compared for f64 {
    fn more(&self, o: &f64) -> bool {
        // 丸めだけの差では、大きいと言わない
        *self > *o + 1e-12 * self.abs().max(o.abs())
    }
    fn scale(sum: &f64) -> Option<f64> {
        (*sum > 0.0).then_some(*sum)
    }
    fn ln(&self) -> f64 {
        f64::ln(*self)
    }
}

/// 列の決め方
pub struct Chain<'a, T> {
    pub n: usize,
    pub start: &'a [T],
    pub moves: &'a [Vec<T>],
    pub seen: &'a [Vec<T>],
}

/// 前向きの和
pub struct Forward<T> {
    /// 時刻ごとの $\alpha_t(j)=P(o_0,\dots,o_t,\ s_t=j)$ ÷ $e^{\text{logs}[t]}$
    pub table: Vec<Vec<T>>,
    pub logs: Vec<f64>,
}

/// 一番起きやすい道
pub struct Best<T> {
    pub path: Vec<usize>,
    /// 道の確率 ÷ $e^{\text{log}}$
    pub chance: T,
    pub log: f64,
    /// 同じ確率の道がほかにもあるか
    pub tied: bool,
}

fn total<T: Number>(v: &[T]) -> T {
    v.iter().fold(T::zero(), |s, x| s.add(x))
}

impl<T: Compared> Chain<'_, T> {
    fn shrink(v: &mut [T], log: &mut f64) {
        if let Some(s) = T::scale(&total(v)) {
            v.iter_mut().for_each(|x| *x = x.div(&s));
            *log += s.ln();
        }
    }

    pub fn forward(&self) -> Forward<T> {
        let (mut table, mut logs, mut log): (Vec<Vec<T>>, Vec<f64>, f64) = (Vec::new(), Vec::new(), 0.0);
        for (t, seen) in self.seen.iter().enumerate() {
            let mut now: Vec<T> = (0..self.n)
                .map(|j| {
                    let into = match table.last() {
                        None => self.start[j].clone(),
                        Some(p) => (0..self.n).fold(T::zero(), |s, i| s.add(&p[i].mul(&self.moves[t - 1][i * self.n + j]))),
                    };
                    into.mul(&seen[j])
                })
                .collect();
            Self::shrink(&mut now, &mut log);
            table.push(now);
            logs.push(log);
        }
        Forward { table, logs }
    }

    /// 後ろ向きの和 $\beta_t(i)=P(o_{t+1},\dots\mid s_t=i)$（時刻ごとの定数倍）
    pub fn backward(&self) -> Vec<Vec<T>> {
        let steps = self.seen.len();
        let mut out = vec![vec![T::one(); self.n]; steps];
        for t in (0..steps.saturating_sub(1)).rev() {
            let mut now: Vec<T> = (0..self.n).map(|i| (0..self.n).fold(T::zero(), |s, j| s.add(&self.moves[t][i * self.n + j].mul(&self.seen[t + 1][j]).mul(&out[t + 1][j])))).collect();
            Self::shrink(&mut now, &mut 0.0);
            out[t] = now;
        }
        out
    }

    /// 観測の全部を知ったときの、時刻ごとの状態の確率 $P(s_t=j\mid o)$。観測の確率が 0 なら `None`
    pub fn posterior(&self) -> Option<Vec<Vec<T>>> {
        let (f, b) = (self.forward(), self.backward());
        f.table
            .iter()
            .zip(&b)
            .map(|(p, q)| {
                let v: Vec<T> = p.iter().zip(q).map(|(a, b)| a.mul(b)).collect();
                let s = total(&v);
                (!s.is_zero()).then(|| v.iter().map(|x| x.div(&s)).collect())
            })
            .collect()
    }

    /// 一番起きやすい道（同じ確率なら、番号の小さい状態）。どの道の確率も 0 なら `None`
    pub fn best(&self) -> Option<Best<T>> {
        let mut now: Vec<T> = (0..self.n).map(|j| self.start[j].mul(&self.seen[0][j])).collect();
        let mut log = 0.0;
        // 同じ確率の道が 2 本以上で届くか
        let mut many = vec![false; self.n];
        Self::shrink(&mut now, &mut log);
        let mut from: Vec<Vec<usize>> = Vec::new();
        for t in 1..self.seen.len() {
            let mut back = vec![0; self.n];
            let mut next = vec![T::zero(); self.n];
            let mut more = vec![false; self.n];
            for j in 0..self.n {
                let ways: Vec<T> = (0..self.n).map(|i| now[i].mul(&self.moves[t - 1][i * self.n + j])).collect();
                let k = largest(&ways);
                more[j] = many[k] || ways.iter().enumerate().any(|(i, v)| i != k && !v.is_zero() && !ways[k].more(v));
                back[j] = k;
                next[j] = ways[k].mul(&self.seen[t][j]);
            }
            Self::shrink(&mut next, &mut log);
            (now, many) = (next, more);
            from.push(back);
        }
        let last = largest(&now);
        if now[last].is_zero() {
            return None;
        }
        let tied = many[last] || now.iter().enumerate().any(|(i, v)| i != last && !now[last].more(v));
        let mut path = vec![last];
        for back in from.iter().rev() {
            path.push(back[path[path.len() - 1]]);
        }
        path.reverse();
        Some(Best { path, chance: now[last].clone(), log, tied })
    }
}

/// いちばん大きい値の番号（同じなら小さい番号）
pub fn largest<T: Compared>(v: &[T]) -> usize {
    (1..v.len()).fold(0, |k, j| if v[j].more(&v[k]) { j } else { k })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 全部の道を並べた答え: 道の確率・時刻ごとの和
    fn listed(c: &Chain<f64>) -> (Vec<(Vec<usize>, f64)>, f64) {
        let steps = c.seen.len();
        let all: Vec<(Vec<usize>, f64)> = (0..c.n.pow(steps as u32))
            .map(|mut k| {
                let path: Vec<usize> = (0..steps)
                    .map(|_| {
                        let s = k % c.n;
                        k /= c.n;
                        s
                    })
                    .collect();
                let mut p = c.start[path[0]] * c.seen[0][path[0]];
                for t in 1..steps {
                    p *= c.moves[t - 1][path[t - 1] * c.n + path[t]] * c.seen[t][path[t]];
                }
                (path, p)
            })
            .collect();
        let whole = all.iter().map(|a| a.1).sum();
        (all, whole)
    }

    #[test]
    fn sums_and_the_best_path_match_the_list_of_all_paths() {
        let start = [0.5, 0.3, 0.2];
        let moves: Vec<Vec<f64>> = (0..4).map(|t| {
            let e = 0.05 * f64::from(t);
            vec![0.6 - e, 0.3 + e, 0.1, 0.2, 0.5, 0.3, 0.25, 0.25, 0.5]
        }).collect();
        let seen = [vec![0.1, 0.6, 0.3], vec![0.7, 0.2, 0.1], vec![0.2, 0.2, 0.6], vec![0.5, 0.4, 0.1], vec![0.35, 0.3, 0.35]];
        let c = Chain { n: 3, start: &start, moves: &moves, seen: &seen };
        let (all, whole) = listed(&c);
        let f = c.forward();
        assert!((f.logs[4].exp() * f.table[4].iter().sum::<f64>() - whole).abs() < 1e-15);
        let p = c.posterior().unwrap();
        for t in 0..5 {
            for j in 0..3 {
                let want: f64 = all.iter().filter(|a| a.0[t] == j).map(|a| a.1).sum::<f64>() / whole;
                assert!((p[t][j] - want).abs() < 1e-14);
            }
        }
        let best = c.best().unwrap();
        let top = all.iter().max_by(|a, b| a.1.total_cmp(&b.1)).unwrap();
        assert_eq!(best.path, top.0);
        assert!((best.chance * best.log.exp() - top.1).abs() < 1e-15 && !best.tied);
    }

    #[test]
    fn long_lists_do_not_vanish() {
        let (moves, seen) = (vec![vec![0.5; 4]; 4999], vec![vec![0.25, 0.25]; 5000]);
        let c = Chain { n: 2, start: &[0.5, 0.5], moves: &moves, seen: &seen };
        assert!((c.forward().logs[4999] - 5000.0 * 0.25f64.ln()).abs() < 1e-8);
        assert!(c.best().unwrap().tied);
    }

    #[test]
    fn impossible_observations_have_no_answer() {
        let c = Chain { n: 2, start: &[1.0, 0.0], moves: &[vec![1.0, 0.0, 0.0, 1.0]], seen: &[vec![1.0, 1.0], vec![0.0, 1.0]] };
        assert!(c.best().is_none() && c.posterior().is_none());
    }
}
