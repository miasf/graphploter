//! 格子 Λ の計算（文書 27 の NQ2）: 平面の格子の座標・代表・平らな距離と、整数の格子の商の群の形。
//!
//! 「同じ類か」を元の値（分数・π・根号）で決めるのは使う側（`core/src/views/quotient.rs`）で、ここの `f64` の関数は絵の位置と距離に使う。
//! 整数の格子は `i128` でちょうど計算する（成分は $2^{53}$ までの整数）。

/// 平面の点・ベクトル
pub type V2 = [f64; 2];

/// 数 t を [0, 1) に直す（負の数でも。$-\frac14 \mapsto \frac34$）
pub fn wrap(t: f64) -> f64 {
    let r = t - t.floor();
    // −1e−20 − ⌊−1e−20⌋ は丸めで 1 になる
    if r >= 1.0 { 0.0 } else { r }
}

pub fn det(a: V2, b: V2) -> f64 {
    a[0] * b[1] - a[1] * b[0]
}

/// 点 p の、基底 a, b の座標 $(s, t)$（$p = sa + tb$）。a, b は 1 次独立
pub fn coords(a: V2, b: V2, p: V2) -> V2 {
    let d = det(a, b);
    [det(p, b) / d, det(a, p) / d]
}

/// 基底を縮める（ガウスの方法）: 同じ格子の、いちばん短い 2 本
pub fn reduce(a: V2, b: V2) -> (V2, V2) {
    reduction(a, b).0
}

/// [`reduce`] と、縮めた 2 本を元の基底で書いた整数の係数 $(m, n)$（$ma + nb$）の行。係数が正確に書けないほど大きくなる前に止まる
/// （厳密値の基底を縮める側は、係数から作り直した基底で、係数が変わらなくなるまで繰り返す）
pub fn reduction(mut a: V2, mut b: V2) -> ((V2, V2), [V2; 2]) {
    let dot = |a: V2, b: V2| a[0] * b[0] + a[1] * b[1];
    let mut u = [[1.0, 0.0], [0.0, 1.0]];
    loop {
        if dot(b, b) < dot(a, a) {
            std::mem::swap(&mut a, &mut b);
            u.swap(0, 1);
        }
        let k = (dot(a, b) / dot(a, a)).round();
        if k == 0.0 || !k.is_finite() {
            return ((a, b), u);
        }
        let next = [b[0] - k * a[0], b[1] - k * a[1]];
        let row = [u[1][0] - k * u[0][0], u[1][1] - k * u[0][1]];
        // 丸めで行ったり来たりしない
        if dot(next, next) >= dot(b, b) || row.iter().any(|v| v.abs() > 1e15) {
            return ((a, b), u);
        }
        (b, u[1]) = (next, row);
    }
}

/// 縮めた基底 a, b で、差 d（座標はどちらも $\pm\frac12$ くらいまで）にいちばん近い格子点の候補の係数 $(i, j)$。
/// 丸めの誤差で落とさないよう少し広めに返すので、同じ長さかは呼ぶ側が元の値で決める
pub fn candidates(a: V2, b: V2, d: V2) -> Vec<[i64; 2]> {
    let far = |[i, j]: [i64; 2]| (d[0] - i as f64 * a[0] - j as f64 * b[0]).hypot(d[1] - i as f64 * a[1] - j as f64 * b[1]);
    let all: Vec<[i64; 2]> = (-2..=2).flat_map(|i| (-2..=2).map(move |j| [i, j])).collect();
    let least = all.iter().map(|c| far(*c)).fold(f64::INFINITY, f64::min);
    let near = least + 1e-9 * (a[0].hypot(a[1]) + least);
    all.into_iter().filter(|c| far(*c) <= near).collect()
}

/// d にいちばん近い格子点の全部（同じ近さなら 2 個以上。小さい順）。代表の差を丸めるだけでは斜めの格子で外れるので、
/// 縮めた基底で丸めた所のまわりを全部比べる
pub fn nearest(a: V2, b: V2, d: V2) -> Vec<V2> {
    let (a, b) = reduce(a, b);
    let [s, t] = coords(a, b, d).map(f64::round);
    let mut all: Vec<(f64, V2)> = Vec::new();
    for i in -2..=2 {
        for j in -2..=2 {
            let (i, j) = (s + f64::from(i), t + f64::from(j));
            let v = [i * a[0] + j * b[0], i * a[1] + j * b[1]];
            all.push(((d[0] - v[0]).hypot(d[1] - v[1]), v));
        }
    }
    let least = all.iter().map(|x| x.0).fold(f64::INFINITY, f64::min);
    let near = least + 1e-12 * (a[0].hypot(a[1]) + least);
    let mut out: Vec<V2> = all.into_iter().filter(|x| x.0 <= near).map(|x| x.1).collect();
    out.sort_by(|p, q| p[0].total_cmp(&q[0]).then(p[1].total_cmp(&q[1])));
    out
}

/// 平らな距離 $\min_{\lambda \in \Lambda} |d - \lambda|$
pub fn distance(a: V2, b: V2, d: V2) -> f64 {
    nearest(a, b, d).first().map_or(f64::NAN, |v| (d[0] - v[0]).hypot(d[1] - v[1]))
}

/// 1 方向の格子 $\mathbb Z a$ での平らな距離（$\mathbb R/L\mathbb Z$・円柱）
pub fn distance_along(a: V2, d: V2) -> f64 {
    let k = ((d[0] * a[0] + d[1] * a[1]) / (a[0] * a[0] + a[1] * a[1])).round();
    (d[0] - k * a[0]).hypot(d[1] - k * a[1])
}

/// $(g, x, y)$: $g = \gcd(a, b) = xa + yb \ge 0$
pub fn gcd_ext(a: i128, b: i128) -> (i128, i128, i128) {
    let (mut r, mut x, mut y) = ((a, b), (1, 0), (0, 1));
    while r.1 != 0 {
        let q = r.0.div_euclid(r.1);
        r = (r.1, r.0 - q * r.1);
        x = (x.1, x.0 - q * x.1);
        y = (y.1, y.0 - q * y.1);
    }
    if r.0 < 0 { (-r.0, -x.0, -y.0) } else { (r.0, x.0, y.0) }
}

/// $\mathbb Z^2$ の部分群の決まった形の基底 $(a, b), (0, d)$（$a, d \ge 0$、$0 \le b < d$）。どんな生成元の並びから作っても、同じ群なら同じ
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Whole {
    pub a: i128,
    pub b: i128,
    pub d: i128,
}

/// 整数のベクトルの並びが作る群
pub fn whole(rows: &[[i128; 2]]) -> Whole {
    let mut h = Whole::default();
    for &[p, q] in rows {
        let (g, x, y) = gcd_ext(h.a, p);
        // (a, b) と (p, q) から、横の成分が g と 0 のベクトルを作る
        let rest = if g == 0 { q } else { (h.a / g) * q - (p / g) * h.b };
        if g != 0 {
            (h.a, h.b) = (g, x * h.b + y * q);
        }
        h.d = gcd_ext(h.d, rest).0;
        if h.d != 0 {
            h.b = h.b.rem_euclid(h.d);
        }
    }
    h
}

impl Whole {
    /// $\mathbb Z^2$ の中の類の数 $|\det|$（0 は無限）
    pub fn index(&self) -> i128 {
        self.a * self.d
    }

    /// 類の決まった代表（$0 \le x < a$、$0 \le y < d$。その向きに割っていなければ、そのまま）
    pub fn class(&self, [x, y]: [i128; 2]) -> [i128; 2] {
        let k = if self.a == 0 { 0 } else { x.div_euclid(self.a) };
        let y = y - k * self.b;
        [x - k * self.a, if self.d == 0 { y } else { y.rem_euclid(self.d) }]
    }

    pub fn same(&self, p: [i128; 2], q: [i128; 2]) -> bool {
        self.class(p) == self.class(q)
    }

    /// 商の群の形 $\mathbb Z/m \times \mathbb Z/n$（$m \mid n$。0 は $\mathbb Z$ そのもの）
    pub fn shape(&self) -> (i128, i128) {
        let m = gcd_ext(gcd_ext(self.a, self.b).0, self.d).0;
        (m, if m == 0 { 0 } else { self.index() / m })
    }
}

/// 整数の基底 a, b の平行四辺形に入る代表の座標（基底の座標に $D = |\det|$ を掛けた整数の組。どちらも 0 以上 D 未満）
pub fn cell(a: [i128; 2], b: [i128; 2], p: [i128; 2]) -> ([i128; 2], i128) {
    let d = a[0] * b[1] - a[1] * b[0];
    let s = p[0] * b[1] - p[1] * b[0];
    let t = a[0] * p[1] - a[1] * p[0];
    let sign = d.signum();
    ([(s * sign).rem_euclid(d.abs()), (t * sign).rem_euclid(d.abs())], d.abs())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn close(a: f64, b: f64) {
        assert!((a - b).abs() < 1e-12, "{a} と {b}");
    }

    #[test]
    fn negative_numbers_wrap_into_the_unit_interval() {
        assert_eq!([-0.25, 0.75, 1.75, -3.0, 0.0].map(wrap), [0.75, 0.75, 0.75, 0.0, 0.0]);
        assert!(wrap(-1e-20) < 1.0);
    }

    #[test]
    fn coordinates_follow_the_basis_and_its_order() {
        // (3, 2) = 2(1, 0) + 2(1/2, 1)
        assert_eq!(coords([1.0, 0.0], [0.5, 1.0], [3.0, 2.0]), [2.0, 2.0]);
        // 向きの逆な基底では、座標が入れ替わるだけ
        assert_eq!(coords([0.0, 1.0], [1.0, 0.0], [3.0, 2.0]), [2.0, 3.0]);
    }

    #[test]
    fn a_long_basis_is_reduced() {
        // ⟨(1,0),(7,1)⟩ = ℤ²
        let (a, b) = reduce([7.0, 1.0], [1.0, 0.0]);
        close(a[0].hypot(a[1]), 1.0);
        close(b[0].hypot(b[1]), 1.0);
        close(det(a, b).abs(), 1.0);
    }

    #[test]
    fn the_reduction_is_written_in_the_old_basis() {
        // ⟨(1,0),(9/10,1/10)⟩ の縮めた基底は (1/10,−1/10) と (1/2,1/2)
        let (a, b) = ([1.0, 0.0], [0.9, 0.1]);
        let ((p, q), u) = reduction(a, b);
        close(p[0].hypot(p[1]), 0.02f64.sqrt());
        close(q[0].hypot(q[1]), 0.5f64.sqrt());
        for (v, [m, n]) in [(p, u[0]), (q, u[1])] {
            close(v[0], m * a[0] + n * b[0]);
            close(v[1], m * a[1] + n * b[1]);
        }
        assert_eq!((u[0][0] * u[1][1] - u[0][1] * u[1][0]).abs(), 1.0);
        // もう縮んでいれば、そのまま
        assert_eq!(reduction([1.0, 0.0], [0.0, 1.0]).1, [[1.0, 0.0], [0.0, 1.0]]);
        assert_eq!(candidates([1.0, 0.0], [0.0, 1.0], [0.5, 0.5]).len(), 4);
        assert_eq!(candidates([1.0, 0.0], [0.0, 1.0], [0.5, 0.2]).len(), 2);
    }

    #[test]
    fn flat_distance_goes_around_the_edge() {
        let (a, b) = ([1.0, 0.0], [0.0, 1.0]);
        close(distance(a, b, [0.98 - 0.03, 0.0]), 0.05);
        // 角をまたぐ: (0.9, 0.9) と (0.1, 0.2) の差は (−0.2, −0.3)
        close(distance(a, b, [0.8, 0.7]), 0.13f64.sqrt());
        // 真ん中どうしは、4 本が同じ長さ
        assert_eq!(nearest(a, b, [0.5, 0.5]).len(), 4);
        close(distance_along([3.0, 0.0], [2.75, 2.0]), 0.25f64.hypot(2.0));
    }

    #[test]
    fn rounding_the_coordinates_misses_the_nearest_point_of_a_slanted_lattice() {
        // Λ = ⟨1, 1/2 + i/4⟩、p − q = 0.49 + 0.49(1/2 + i/4): 座標を丸めると 0 だが、いちばん近いのは 1/2 + i/4
        let (a, b) = ([1.0, 0.0], [0.5, 0.25]);
        let d = [0.49 + 0.49 * 0.5, 0.49 * 0.25];
        assert_eq!(coords(a, b, d).map(f64::round), [0.0, 0.0]);
        assert_eq!(nearest(a, b, d), vec![[0.5, 0.25]]);
        assert!(distance(a, b, d) < d[0].hypot(d[1]));
        // 全部の格子点を総当たりした値と同じ
        for (x, y) in [(0.3, 0.7), (-1.2, 0.4), (5.1, -3.3), (0.74, 0.12)] {
            let mut best = f64::INFINITY;
            for i in -60..=60 {
                for j in -60..=60 {
                    let (i, j) = (f64::from(i), f64::from(j));
                    best = best.min((x - i - 0.5 * j).hypot(y - 0.25 * j));
                }
            }
            close(distance(a, b, [x, y]), best);
        }
    }

    #[test]
    fn whole_lattices_have_one_normal_form() {
        // ⟨(2,1),(0,3)⟩: 6 個の類。(2,1) は 0 と同じで、(1,0) は違う
        let h = whole(&[[2, 1], [0, 3]]);
        assert_eq!((h, h.index()), (Whole { a: 2, b: 1, d: 3 }, 6));
        assert!(h.same([2, 1], [0, 0]) && !h.same([1, 0], [0, 0]));
        assert_eq!(h.shape(), (1, 6));
        // 基底を替えても、順を替えても、生成元を足しても同じ
        for rows in [&[[2, 4], [2, 1]][..], &[[0, -3], [-2, -1]], &[[2, 1], [0, 3], [4, 5]], &[[2, 1], [2, 1], [2, -2]]] {
            assert_eq!(whole(rows), h, "{rows:?}");
        }
        assert_eq!(whole(&[[2, 0], [0, 2]]).shape(), (2, 2));
        assert_eq!(whole(&[[4, 0], [0, 5]]).shape(), (1, 20));
        assert_eq!(whole(&[[4, 0], [0, 6]]).shape(), (2, 12));
        assert_eq!(whole(&[[3, 0]]).shape(), (3, 0));
        assert_eq!(whole(&[[0, 2], [0, 3]]), Whole { a: 0, b: 0, d: 1 });
    }

    #[test]
    fn every_class_has_one_place_in_the_parallelogram() {
        for (a, b) in [([2, 1], [0, 3]), ([0, 3], [2, 1]), ([-1, 4], [3, 2]), ([4, 0], [0, 5])] {
            let h = whole(&[a, b]);
            let mut seen = std::collections::BTreeMap::new();
            for x in -9i128..=9 {
                for y in -9i128..=9 {
                    let (c, d) = cell(a, b, [x, y]);
                    assert_eq!(d, h.index());
                    assert!((0..d).contains(&c[0]) && (0..d).contains(&c[1]));
                    assert_eq!(*seen.entry(h.class([x, y])).or_insert(c), c, "{a:?} {b:?} ({x}, {y})");
                }
            }
            assert_eq!(seen.len() as i128, h.index());
        }
    }

    #[test]
    fn neighbours_in_a_finite_torus() {
        // ℤ/4 × ℤ/5: 20 点で、どの点も隣は 4 つ
        let h = whole(&[[4, 0], [0, 5]]);
        for x in 0..4 {
            for y in 0..5 {
                let near: std::collections::BTreeSet<_> = [[x + 1, y], [x - 1, y], [x, y + 1], [x, y - 1]].iter().map(|p| h.class(*p)).collect();
                assert_eq!(near.len(), 4);
            }
        }
    }
}
