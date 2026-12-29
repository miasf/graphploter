//! 折れ線の道の反復積分 $S^{i_1\cdots i_n}=\int_{t_1<\cdots<t_n}dX^{i_1}_{t_1}\cdots dX^{i_n}_{t_n}$。
//!
//! まっすぐな 1 本 $v$ の値は $\frac{1}{n!}v^{i_1}\cdots v^{i_n}$、2 つの道をつなぐと
//! $S^{w}(X*Y)=\sum_{w=uv}S^u(X)S^v(Y)$（語を 2 つに切る全部の切り方）。この 2 つだけで、折れ線の値は有理数の計算で厳密に決まる。
//! 数の種類は決めずに、足す・掛ける・自然数で割るをもらう（小数でも、分数でも、式でも同じ手順）。

/// 数の計算（足す・掛ける・自然数で割る）
pub trait Numbers {
    type N: Clone;
    fn zero(&self) -> Self::N;
    fn one(&self) -> Self::N;
    fn add(&self, a: &Self::N, b: &Self::N) -> Self::N;
    fn mul(&self, a: &Self::N, b: &Self::N) -> Self::N;
    fn over(&self, a: &Self::N, k: u64) -> Self::N;
}

/// 小数
pub struct Plain;

impl Numbers for Plain {
    type N = f64;
    fn zero(&self) -> f64 {
        0.0
    }
    fn one(&self) -> f64 {
        1.0
    }
    fn add(&self, a: &f64, b: &f64) -> f64 {
        a + b
    }
    fn mul(&self, a: &f64, b: &f64) -> f64 {
        a * b
    }
    fn over(&self, a: &f64, k: u64) -> f64 {
        a / k as f64
    }
}

/// 語 `word`（座標の番号。0 から）の、頭からの全部の部分 $S^{\varnothing},S^{i_1},S^{i_1i_2},\dots$ を、1 本ずつ進める
#[derive(Debug, Clone)]
pub struct Word<N> {
    word: Vec<usize>,
    /// 頭から k 文字の語の、今までの道の値
    pub heads: Vec<N>,
}

impl<N: Clone> Word<N> {
    pub fn new<F: Numbers<N = N>>(f: &F, word: &[usize]) -> Word<N> {
        let mut heads = vec![f.zero(); word.len() + 1];
        heads[0] = f.one();
        Word { word: word.to_vec(), heads }
    }

    /// まっすぐな 1 本 `step`（座標ごとの増え）をつなぐ
    pub fn push<F: Numbers<N = N>>(&mut self, f: &F, step: &[N]) {
        // 後ろの語から直すので、前の道の値がまだ残っている
        for n in (1..=self.word.len()).rev() {
            let mut sum = self.heads[n].clone();
            // 切り方: 前の道が頭の k 文字、この 1 本が残りの n−k 文字
            let mut line = f.one();
            for k in (0..n).rev() {
                line = f.over(&f.mul(&line, &step[self.word[k]]), (n - k) as u64);
                sum = f.add(&sum, &f.mul(&self.heads[k], &line));
            }
            self.heads[n] = sum;
        }
    }

    /// 語の全体の値
    pub fn value(&self) -> &N {
        self.heads.last().expect("空の語も 1 個")
    }
}

/// 折れ線の点の並びの、語の値
pub fn along(points: &[Vec<f64>], word: &[usize]) -> f64 {
    let mut w = Word::new(&Plain, word);
    for p in points.windows(2) {
        let step: Vec<f64> = p[1].iter().zip(&p[0]).map(|(b, a)| b - a).collect();
        w.push(&Plain, &step);
    }
    *w.value()
}

/// 座標 `i`・`j` の平面で、始点と終点をまっすぐ結んで閉じた道の囲む、符号つきの面積 $\frac12(S^{ij}-S^{ji})$
pub fn area(points: &[Vec<f64>], i: usize, j: usize) -> f64 {
    0.5 * (along(points, &[i, j]) - along(points, &[j, i]))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn path(p: &[[f64; 2]]) -> Vec<Vec<f64>> {
        p.iter().map(|p| p.to_vec()).collect()
    }

    /// 全部の順に混ぜた語（シャッフル）
    fn shuffles(a: &[usize], b: &[usize]) -> Vec<Vec<usize>> {
        match (a, b) {
            ([], _) => vec![b.to_vec()],
            (_, []) => vec![a.to_vec()],
            ([x, xs @ ..], [y, ys @ ..]) => {
                let put = |h: usize, rest: Vec<Vec<usize>>| rest.into_iter().map(move |mut w| { w.insert(0, h); w }).collect::<Vec<_>>();
                [put(*x, shuffles(xs, b)), put(*y, shuffles(a, ys))].concat()
            }
        }
    }

    const ODD: [[f64; 2]; 5] = [[0.0, 0.0], [1.0, 0.5], [0.25, 2.0], [-1.0, 0.5], [0.5, -0.75]];

    #[test]
    fn right_then_up_and_up_then_right() {
        let (a, b) = (path(&[[0.0, 0.0], [1.0, 0.0], [1.0, 1.0]]), path(&[[0.0, 0.0], [0.0, 1.0], [1.0, 1.0]]));
        assert_eq!((along(&a, &[0]), along(&a, &[1])), (along(&b, &[0]), along(&b, &[1])));
        assert_eq!((along(&a, &[0, 1]), along(&a, &[1, 0])), (1.0, 0.0));
        assert_eq!((along(&b, &[0, 1]), along(&b, &[1, 0])), (0.0, 1.0));
        assert_eq!((area(&a, 0, 1), area(&b, 0, 1)), (0.5, -0.5));
    }

    #[test]
    fn one_line_is_a_power_over_a_factorial() {
        let a = path(&[[1.0, 2.0], [3.0, 5.0]]);
        assert!((along(&a, &[0, 1, 1]) - 2.0 * 9.0 / 6.0).abs() < 1e-14);
        // 途中に点を足しても同じ
        let b = path(&[[1.0, 2.0], [2.0, 3.5], [3.0, 5.0]]);
        assert!((along(&b, &[0, 1, 1]) - 3.0).abs() < 1e-14);
    }

    #[test]
    fn a_product_is_the_sum_over_shuffles() {
        let p = path(&ODD);
        for (u, v) in [(vec![0], vec![1]), (vec![0], vec![0, 1]), (vec![0, 1], vec![1, 0]), (vec![1, 1, 0], vec![0])] {
            let sum: f64 = shuffles(&u, &v).iter().map(|w| along(&p, w)).sum();
            assert!((along(&p, &u) * along(&p, &v) - sum).abs() < 1e-12, "{u:?} {v:?}");
        }
    }

    #[test]
    fn joining_cuts_the_word_and_going_back_cancels() {
        let p = path(&ODD);
        let w = [0, 1, 1, 0];
        let (first, second) = (&p[..3], &p[2..]);
        let cut: f64 = (0..=w.len()).map(|k| along(first, &w[..k]) * along(second, &w[k..])).sum();
        assert!((along(&p, &w) - cut).abs() < 1e-12);
        let mut back = p.clone();
        back.extend(p.iter().rev().skip(1).cloned());
        for w in [&[0][..], &[0, 1], &[1, 0, 1], &[0, 0, 1, 1]] {
            assert!(along(&back, w).abs() < 1e-12);
            // 逆の道は、語を逆に読んで符号 (−1)^n
            let turned: Vec<Vec<f64>> = p.iter().rev().cloned().collect();
            let read: Vec<usize> = w.iter().rev().copied().collect();
            assert!((along(&turned, w) - (-1f64).powi(w.len() as i32) * along(&p, &read)).abs() < 1e-12);
        }
    }

    #[test]
    fn the_area_is_the_shoelace() {
        let p = path(&ODD);
        let mut closed = p.clone();
        closed.push(p[0].clone());
        let shoe: f64 = closed.windows(2).map(|s| 0.5 * (s[0][0] * s[1][1] - s[1][0] * s[0][1])).sum();
        assert!((area(&p, 0, 1) - shoe).abs() < 1e-14);
    }
}
