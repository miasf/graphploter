//! 点の集まりの、広がりの大きい順の向き（主成分分析）。
//!
//! 平均を引いた点を行に並べた行列を、列どうしが直交するまで回す（片側ヤコビ法）。共分散の行列を作ってから固有値を求めると、
//! 小さい広がりの桁が半分失われるので、作らない。成分が点より多いときは、転置した側を回す（回す組の数が、少ない方で決まる）。
//!
//! - 向き $k$ の広がり（分散）は $s_k^2/n$、全体に占める割合は $s_k^2/\sum s_j^2$
//! - 丸めの範囲で 0 の広がりは 0 にする。その向きは決まらないので、作らない
//! - 丸めの範囲で同じ広がりの向きは、1 つに決まらない（[`Spread::ties`]）。図が点の順番で変わらないように、座標の軸に近いものを選ぶ
//! - 向きの符号は、絶対値がいちばん大きい成分（同じなら前の成分）を正にする

/// 途中の状態（1 組の列ずつではなく、1 列の相手の全部を 1 歩に進める）
#[derive(Debug, Clone)]
pub struct Turning {
    /// 点の数と成分の数
    n: usize,
    d: usize,
    mean: Vec<f64>,
    /// 計算の間だけ割っておく大きさ（2 乗があふれないように）
    unit: f64,
    /// 元の成分の絶対値の最大（`unit` で割った後）。平均を引くときの丸めの大きさを決める
    raw: f64,
    /// 回す列。`turned` なら点ごとの列（長さ d）、でなければ成分ごとの列（長さ n）
    w: Vec<Vec<f64>>,
    /// 成分ごとの列を回したときの、回した回転（点ごとの列なら空）
    v: Vec<Vec<f64>>,
    turned: bool,
    /// 次に回す列・何周目か・この周で回したか
    at: usize,
    sweep: usize,
    moved: bool,
}

/// 収まらなくても止める周の数（ふつうは 10 周まで）
const SWEEPS: usize = 60;
/// 同じ広がりとみなす、いちばん大きい広がりとの比
const SAME: f64 = 1e-9;

fn dot(a: &[f64], b: &[f64]) -> f64 {
    a.iter().zip(b).map(|(x, y)| x * y).sum()
}

impl Turning {
    /// 点（どれも成分の数が同じ、有限の数）。点が無いか、成分が無ければ `None`
    pub fn new(points: &[Vec<f64>]) -> Option<Turning> {
        let (n, d) = (points.len(), points.first()?.len());
        if d == 0 || points.iter().any(|p| p.len() != d || p.iter().any(|v| !v.is_finite())) {
            return None;
        }
        let most = points.iter().flatten().fold(0.0f64, |m, v| m.max(v.abs()));
        // 大きすぎる・小さすぎる数だけ、2 のべきで割る（桁が変わらない）
        let unit = if most > 0.0 { most.log2().floor().clamp(-1000.0, 1000.0).exp2() } else { 1.0 };
        let first: Vec<f64> = points[0].iter().map(|v| v / unit).collect();
        // 初めの点からの差で平均を取る（同じ点ばかりなら、差がちょうど 0）
        let shift: Vec<f64> = (0..d).map(|j| points.iter().map(|p| p[j] / unit - first[j]).sum::<f64>() / n as f64).collect();
        let centred: Vec<Vec<f64>> = points.iter().map(|p| (0..d).map(|j| (p[j] / unit - first[j]) - shift[j]).collect()).collect();
        let turned = d > n;
        let (w, v) = if turned {
            (centred, Vec::new())
        } else {
            let columns = (0..d).map(|j| centred.iter().map(|p| p[j]).collect()).collect();
            (columns, (0..d).map(|j| (0..d).map(|i| f64::from(u8::from(i == j))).collect()).collect())
        };
        let mean = (0..d).map(|j| (first[j] + shift[j]) * unit).collect();
        Some(Turning { n, d, mean, unit, raw: most / unit, w, v, turned, at: 0, sweep: 0, moved: false })
    }

    /// 1 列を、後ろの列の全部と直交させる。終わったら真
    pub fn step(&mut self) -> bool {
        let count = self.w.len();
        if self.sweep >= SWEEPS || count < 2 {
            return true;
        }
        let p = self.at;
        for q in p + 1..count {
            let (a, b, g) = (dot(&self.w[p], &self.w[p]), dot(&self.w[q], &self.w[q]), dot(&self.w[p], &self.w[q]));
            if g == 0.0 || g.abs() <= 1e-15 * (a * b).sqrt() {
                continue;
            }
            self.moved = true;
            let zeta = (b - a) / (2.0 * g);
            let t = zeta.signum() / (zeta.abs() + zeta.hypot(1.0));
            let c = 1.0 / t.hypot(1.0);
            let s = c * t;
            for all in [&mut self.w, &mut self.v] {
                if all.is_empty() {
                    continue;
                }
                let (left, right) = all.split_at_mut(q);
                for (x, y) in left[p].iter_mut().zip(&mut right[0]) {
                    (*x, *y) = (c * *x - s * *y, s * *x + c * *y);
                }
            }
        }
        self.at += 1;
        if self.at + 1 < count {
            return false;
        }
        let done = !self.moved;
        (self.at, self.moved) = (0, false);
        self.sweep += 1;
        done || self.sweep >= SWEEPS
    }

    /// 進んだ周の数
    pub fn sweeps(&self) -> usize {
        self.sweep
    }

    /// 回し終わった列から、広がりと向きを作る
    pub fn finish(self) -> Spread {
        let (n, d) = (self.n, self.d);
        let norms: Vec<f64> = self.w.iter().map(|c| dot(c, c).sqrt()).collect();
        let mut order: Vec<usize> = (0..norms.len()).collect();
        order.sort_by(|&a, &b| norms[b].total_cmp(&norms[a]));
        let top = order.first().map_or(0.0, |&k| norms[k]);
        // 平均を引くときの丸めと、回すときの丸め
        let zero = 16.0 * f64::EPSILON * (((n * d) as f64).sqrt() * self.raw + d.min(n) as f64 * top);
        let kept: Vec<usize> = order.into_iter().filter(|&k| norms[k] > zero).collect();
        let sizes: Vec<f64> = kept.iter().map(|&k| norms[k]).collect();
        let mut axes: Vec<Vec<f64>> = kept.iter().map(|&k| if self.turned { self.w[k].iter().map(|x| x / norms[k]).collect() } else { self.v[k].clone() }).collect();
        // 同じ広がりの組
        let near = (SAME * top).max(zero);
        let mut ties = Vec::new();
        let mut from = 0;
        for k in 1..=sizes.len() {
            if k < sizes.len() && sizes[k - 1] - sizes[k] <= near {
                continue;
            }
            if k - from > 1 {
                settle(&mut axes[from..k], d);
                ties.push((from, k));
            }
            from = k;
        }
        axes.iter_mut().for_each(|a| face(a));
        let total: f64 = sizes.iter().map(|s| s * s).sum();
        let shares = sizes.iter().map(|s| s * s / total).collect();
        let variances = sizes.iter().map(|s| (s * self.unit) * (s * self.unit) / n as f64).collect();
        Spread { mean: self.mean, axes, variances, shares, ties }
    }
}

/// 向きの符号をそろえる: 絶対値がいちばん大きい成分（丸めの範囲で同じなら前のもの）を正に
fn face(a: &mut [f64]) {
    let most = a.iter().fold(0.0f64, |m, v| m.max(v.abs()));
    if a.iter().find(|v| v.abs() >= most * (1.0 - 1e-9)).is_some_and(|v| *v < 0.0) {
        a.iter_mut().for_each(|v| *v = -*v);
    }
}

/// 同じ広がりの向き `g`（直交する単位ベクトル）を、同じ部分空間の中で、座標の軸に近い向きに取り直す
fn settle(g: &mut [Vec<f64>], d: usize) {
    let k = g.len();
    // 座標の軸 e_i を部分空間に写したベクトル（部分空間の中での座標は、g の i 番目の成分の並び）
    let mut rows: Vec<Vec<f64>> = (0..d).map(|i| g.iter().map(|a| a[i]).collect()).collect();
    let mut chosen: Vec<Vec<f64>> = Vec::with_capacity(k);
    for _ in 0..k {
        let sizes: Vec<f64> = rows.iter().map(|r| dot(r, r)).collect();
        let most = sizes.iter().copied().fold(0.0, f64::max);
        let Some(i) = sizes.iter().position(|s| *s >= most * (1.0 - 1e-9)).filter(|_| most > 0.0) else { return };
        let mut c = rows[i].clone();
        for _ in 0..2 {
            for o in &chosen {
                let t = dot(&c, o);
                c.iter_mut().zip(o).for_each(|(x, y)| *x -= t * y);
            }
        }
        let size = dot(&c, &c).sqrt();
        c.iter_mut().for_each(|x| *x /= size);
        for r in &mut rows {
            let t = dot(r, &c);
            r.iter_mut().zip(&c).for_each(|(x, y)| *x -= t * y);
        }
        chosen.push(c);
    }
    let new: Vec<Vec<f64>> = chosen.iter().map(|c| (0..d).map(|i| g.iter().zip(c).map(|(a, t)| a[i] * t).sum()).collect()).collect();
    g.iter_mut().zip(new).for_each(|(old, new)| *old = new);
}

/// 点の集まりの広がり
#[derive(Debug, Clone, PartialEq)]
pub struct Spread {
    pub mean: Vec<f64>,
    /// 広がりのある向き（長さ 1、互いに直交。広がりの大きい順）
    pub axes: Vec<Vec<f64>>,
    /// 向きごとの広がり（分散。点の個数 n で割ったもの）
    pub variances: Vec<f64>,
    /// 広がりの全体に占める割合
    pub shares: Vec<f64>,
    /// 広がりが同じ（丸めの範囲）で、1 つに決まらない向きの範囲 [始まり, 終わり)
    pub ties: Vec<(usize, usize)>,
}

impl Spread {
    /// 点の広がり（途中で止めない）
    pub fn of(points: &[Vec<f64>]) -> Option<Spread> {
        let mut t = Turning::new(points)?;
        while !t.step() {}
        Some(t.finish())
    }

    /// 初めの `room` 個の向きに写した座標。広がりの無い向きは 0
    pub fn place(&self, p: &[f64], room: usize) -> Vec<f64> {
        (0..room).map(|k| self.axes.get(k).map_or(0.0, |a| a.iter().zip(p).zip(&self.mean).map(|((a, p), m)| a * (p - m)).sum())).collect()
    }

    /// 見せる向きの数 `room` が成分の数と同じとき、右手系にそろえる（裏返しの図にしない）
    pub fn right_handed(&mut self, room: usize) {
        let d = self.mean.len();
        if self.axes.len() != d || room != d {
            return;
        }
        let a = &self.axes;
        let det = match d {
            2 => a[0][0] * a[1][1] - a[0][1] * a[1][0],
            3 => (0..3).map(|i| a[0][i] * (a[1][(i + 1) % 3] * a[2][(i + 2) % 3] - a[1][(i + 2) % 3] * a[2][(i + 1) % 3])).sum(),
            _ => return,
        };
        if det < 0.0 {
            self.axes[d - 1].iter_mut().for_each(|v| *v = -*v);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn near(a: f64, b: f64) -> bool {
        (a - b).abs() <= 1e-12 * a.abs().max(b.abs()).max(1.0)
    }

    /// 点どうしの距離の表（図の形）
    fn distances(s: &Spread, points: &[Vec<f64>], room: usize) -> Vec<f64> {
        let q: Vec<Vec<f64>> = points.iter().map(|p| s.place(p, room)).collect();
        q.iter().flat_map(|a| q.iter().map(move |b| a.iter().zip(b).map(|(x, y)| (x - y) * (x - y)).sum::<f64>().sqrt())).collect()
    }

    /// でたらめな 5 成分の点（広がりが向きごとに違う）
    fn cloud(n: usize) -> Vec<Vec<f64>> {
        let mut seed = 7u64;
        let mut next = move || {
            seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
            (seed >> 33) as f64 / (1u64 << 31) as f64 - 0.5
        };
        (0..n).map(|_| (0..5).map(|j| next() * [9.0, 5.0, 3.0, 1.0, 0.4][j] + j as f64).collect()).collect()
    }

    /// 2 × 2 の共分散 [[1.25, 1.225], [1.225, 1.205]] の固有値は 1.2275 ± √(0.0225² + 1.225²)
    #[test]
    fn four_points_match_the_hand_calculation() {
        let s = Spread::of(&[vec![0.0, 0.0], vec![1.0, 1.0], vec![2.0, 2.1], vec![3.0, 2.9]]).unwrap();
        let r = 0.0225f64.hypot(1.225);
        assert!(near(s.variances[0], 1.2275 + r) && near(s.variances[1], 1.2275 - r), "{s:?}");
        assert!(near(s.shares.iter().sum(), 1.0) && s.ties.is_empty());
        // (C − λ) v = 0
        let v = &s.axes[0];
        assert!(near(1.25 * v[0] + 1.225 * v[1], s.variances[0] * v[0]) && v[0] > 0.0);
        assert_eq!(s.mean, [1.5, 1.5]);
    }

    #[test]
    fn undecided_directions_are_told() {
        // 円の上の点・正四面体・立方体の角は、どの向きの広がりも同じ
        let ring: Vec<Vec<f64>> = (0..12).map(|k| f64::from(k) * std::f64::consts::TAU / 12.0).map(|t| vec![t.cos(), t.sin(), 0.0, 0.0]).collect();
        let s = Spread::of(&ring).unwrap();
        assert_eq!((s.ties.clone(), s.axes.len()), (vec![(0, 2)], 2));
        // 選んだ向きは、座標の軸
        assert!(near(s.axes[0][0], 1.0) && near(s.axes[1][1], 1.0), "{s:?}");
        let cube: Vec<Vec<f64>> = (0..16).map(|k| (0..4).map(|j| f64::from(k >> j & 1)).collect()).collect();
        assert_eq!(Spread::of(&cube).unwrap().ties, [(0, 4)]);
        // 1 本の線・同じ点・点 1 つ
        let line: Vec<Vec<f64>> = (0..7).map(|k| f64::from(k) * 0.1).map(|t| vec![1.0 + t, 2.0 - 3.0 * t, t, 0.7]).collect();
        let s = Spread::of(&line).unwrap();
        assert_eq!((s.axes.len(), s.ties.len(), s.shares[0]), (1, 0, 1.0));
        for p in [vec![vec![0.1, 0.2, 0.3]; 5], vec![vec![4.0, 5.0]]] {
            let s = Spread::of(&p).unwrap();
            assert!(s.axes.is_empty() && s.shares.is_empty() && s.place(&p[0], 3) == [0.0; 3], "{s:?}");
        }
        assert!(Spread::of(&[]).is_none() && Spread::of(&[vec![1.0], vec![1.0, 2.0]]).is_none() && Spread::of(&[vec![f64::NAN]]).is_none());
    }

    /// 並べ替え・平行移動・回転で、図の形（点どうしの距離）が変わらない
    #[test]
    fn the_picture_keeps_its_shape() {
        let p = cloud(40);
        let s = Spread::of(&p).unwrap();
        let want = distances(&s, &p, 3);
        let moved: Vec<Vec<f64>> = p.iter().map(|q| q.iter().enumerate().map(|(j, v)| v + 100.0 * j as f64 - 30.0).collect()).collect();
        let mut turned = p.clone();
        for (a, b, t) in [(0usize, 1usize, 0.7f64), (1, 3, 1.1), (2, 4, -0.4), (0, 4, 2.0)] {
            for q in &mut turned {
                let (x, y) = (q[a], q[b]);
                (q[a], q[b]) = (t.cos() * x - t.sin() * y, t.sin() * x + t.cos() * y);
            }
        }
        for q in [&moved, &turned] {
            let t = Spread::of(q).unwrap();
            assert!(distances(&t, q, 3).iter().zip(&want).all(|(a, b)| (a - b).abs() < 1e-10));
            assert!(t.shares.iter().zip(&s.shares).all(|(a, b)| near(*a, *b)));
        }
        // 並べ替えでは、座標もそのまま
        let mut back = p.clone();
        back.reverse();
        let t = Spread::of(&back).unwrap();
        assert!(p.iter().all(|q| t.place(q, 3).iter().zip(s.place(q, 3)).all(|(a, b)| (a - b).abs() < 1e-10)));
    }

    /// 成分が点より多くても（転置した側を回しても）、同じ答え
    #[test]
    fn more_components_than_points() {
        let p = cloud(4);
        let s = Spread::of(&p).unwrap();
        assert_eq!(s.axes.len(), 3);
        // 4 点は 3 次元に収まるので、写しても距離が変わらない
        let real: Vec<f64> = p.iter().flat_map(|a| p.iter().map(move |b| a.iter().zip(b).map(|(x, y)| (x - y) * (x - y)).sum::<f64>().sqrt())).collect();
        assert!(distances(&s, &p, 3).iter().zip(&real).all(|(a, b)| (a - b).abs() < 1e-12));
        // 同じ点を 2 回ずつ書いて行を増やすと、点の側が多くなる。割合は同じ
        let twice: Vec<Vec<f64>> = p.iter().chain(&p).cloned().collect();
        let t = Spread::of(&twice).unwrap();
        assert!(s.shares.iter().zip(&t.shares).all(|(a, b)| near(*a, *b)) && s.variances.iter().zip(&t.variances).all(|(a, b)| near(*a, *b)));
        assert!(s.axes.iter().zip(&t.axes).all(|(a, b)| a.iter().zip(b).all(|(x, y)| (x - y).abs() < 1e-10)));
    }

    #[test]
    fn large_small_and_far_numbers() {
        let p = cloud(20);
        let s = Spread::of(&p).unwrap();
        for f in [1e200, 1e-200] {
            let q: Vec<Vec<f64>> = p.iter().map(|v| v.iter().map(|x| x * f).collect()).collect();
            assert!(Spread::of(&q).unwrap().shares.iter().zip(&s.shares).all(|(a, b)| near(*a, *b)), "{f}");
        }
        // 遠くの 1 本の線は、丸めの広がりを向きにしない
        let far: Vec<Vec<f64>> = (0..9).map(|k| vec![1e6 + 0.1 * f64::from(k), 2e6 - 0.3 * f64::from(k), 5e6 + 0.7 * f64::from(k)]).collect();
        assert_eq!(Spread::of(&far).unwrap().axes.len(), 1);
    }

    #[test]
    fn three_components_are_not_mirrored() {
        let p: Vec<Vec<f64>> = cloud(9).into_iter().map(|q| vec![q[1], q[0], q[2]]).collect();
        let mut s = Spread::of(&p).unwrap();
        s.right_handed(3);
        let a = &s.axes;
        let cross: Vec<f64> = (0..3).map(|i| a[0][(i + 1) % 3] * a[1][(i + 2) % 3] - a[0][(i + 2) % 3] * a[1][(i + 1) % 3]).collect();
        assert!(cross.iter().zip(&a[2]).all(|(x, y)| (x - y).abs() < 1e-12));
    }
}
