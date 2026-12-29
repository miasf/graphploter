//! 添字を共有するテンソルの、厳密な計算（式の文と図は知らない）。
//!
//! - 凸包の周の半分に出る辺の並び（[`outline`]）と、線で結んだときの楕円
//! - 0 でない成分だけのテンソル（[`Sparse`]）と、2 つに分けた切り方の階数（[`Sparse::rank_across`]）
//! - $\sum_ic_iT_i^{\otimes n}$ の形の式（[`Powers`]）: 成分を並べずに、等しいか・2 で割れる回数・ノルムを決める。
//!   $T_1,\dots,T_r$ の同じ場所の成分の組 $(T_1[k],\dots,T_r[k])$ は有限種類なので、$n$ 個の並びは「どの種類が何個か」だけで値が決まる
//!
//! 成分の添字は 0 始まり（画面の文は 1 始まり。読む側で 1 を引く）

use std::collections::BTreeMap;

use crate::exact::num::{Int, Rat};
use crate::padic;

/// 平面の点
pub(crate) type P2 = [f64; 2];

/// 点の並びの凸包を一周する、頂点の番号。同じ場所の点は 1 つに数え、辺の途中の点は入れない（1 直線なら両端の 2 つ、1 点なら 1 つ）
pub(crate) fn outline(at: &[P2]) -> Vec<usize> {
    let mut order: Vec<usize> = (0..at.len()).collect();
    order.sort_by(|a, b| at[*a][0].total_cmp(&at[*b][0]).then(at[*a][1].total_cmp(&at[*b][1])));
    order.dedup_by(|a, b| at[*a] == at[*b]);
    if order.len() < 3 {
        return order;
    }
    let size = at.iter().flatten().fold(0.0f64, |m, v| m.max(v.abs()));
    // 左に曲がるか（丸めの誤差の範囲は、まっすぐ）
    let left = |a: usize, b: usize, c: usize| {
        let (a, b, c) = (at[a], at[b], at[c]);
        let v = (b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0]);
        let long = (b[0] - a[0]).abs() + (b[1] - a[1]).abs() + (c[0] - a[0]).abs() + (c[1] - a[1]).abs();
        v > 1e-15 * size * long
    };
    let half = |order: &mut dyn Iterator<Item = usize>| {
        let mut out: Vec<usize> = Vec::new();
        for k in order {
            while out.len() >= 2 && !left(out[out.len() - 2], out[out.len() - 1], k) {
                out.pop();
            }
            out.push(k);
        }
        out.pop();
        out
    };
    let mut out = half(&mut order.iter().copied());
    out.extend(half(&mut order.iter().rev().copied()));
    out
}

/// [`outline`] の辺（周の半分に足す長さの両端）。線分は 1 本（往復の半分なので長さそのもの）、1 点は無し。
/// 2 つ目は、半分にするか
pub(crate) fn sides(outline: &[usize]) -> (Vec<[usize; 2]>, bool) {
    match outline {
        [] | [_] => (Vec::new(), false),
        [a, b] => (vec![[*a, *b]], false),
        v => ((0..v.len()).map(|k| [v[k], v[(k + 1) % v.len()]]).collect(), true),
    }
}

/// 周の半分の値
pub(crate) fn half_perimeter(at: &[P2]) -> f64 {
    let (sides, half) = sides(&outline(at));
    let sum: f64 = sides.iter().map(|[a, b]| (at[*a][0] - at[*b][0]).hypot(at[*a][1] - at[*b][1])).sum();
    if half { sum / 2.0 } else { sum }
}

/// 0 でない成分だけを持つテンソル（添字の並び → 成分）
#[derive(Debug, Clone, PartialEq, Default)]
pub(crate) struct Sparse {
    /// 軸ごとの大きさ
    pub shape: Vec<usize>,
    pub entries: BTreeMap<Vec<usize>, Rat>,
}

impl Sparse {
    /// 成分を足す（0 になれば消す）。軸は、添字が入るまで広げる
    pub fn put(&mut self, at: Vec<usize>, v: &Rat) {
        if self.shape.len() < at.len() {
            self.shape.resize(at.len(), 0);
        }
        for (n, k) in self.shape.iter_mut().zip(&at) {
            *n = (*n).max(k + 1);
        }
        let e = self.entries.entry(at.clone()).or_insert(Rat::ZERO);
        *e += v;
        if e.is_zero() {
            self.entries.remove(&at);
        }
    }

    /// 共有の積 $\bigotimes_\nu D_{I_\nu}(d_\nu)$。軸は点（`axes` 個）、`shares` は（点の番号の並び, 値の個数）。同じ点に来る添字は、書いた順に 1 つにまとめる（後ろが速い）
    pub fn shared(axes: usize, shares: &[(Vec<usize>, usize)]) -> Sparse {
        let mut out = Sparse { shape: vec![1; axes], entries: BTreeMap::from([(vec![0; axes], Rat::ONE)]) };
        for (points, d) in shares {
            let mut entries = BTreeMap::new();
            for (at, v) in &out.entries {
                for j in 0..*d {
                    let mut at = at.clone();
                    points.iter().for_each(|p| at[*p] = at[*p] * d + j);
                    entries.insert(at, v.clone());
                }
            }
            out.entries = entries;
            points.iter().for_each(|p| out.shape[*p] *= d);
        }
        out
    }

    /// 行の側の軸 `side` と残りに分けて平らにした行列の階数。`stop` が真を返したら None
    pub fn rank_across(&self, side: &[bool], stop: &dyn Fn() -> bool) -> Option<usize> {
        let mut rows: BTreeMap<Vec<usize>, BTreeMap<Vec<usize>, Rat>> = BTreeMap::new();
        for (at, v) in &self.entries {
            let part = |keep: bool| at.iter().zip(side).filter(|(_, s)| **s == keep).map(|(k, _)| *k).collect::<Vec<_>>();
            rows.entry(part(true)).or_default().insert(part(false), v.clone());
        }
        // 頭の列の番号ごとに 1 行
        let mut pivots: BTreeMap<Vec<usize>, BTreeMap<Vec<usize>, Rat>> = BTreeMap::new();
        for (_, mut row) in rows {
            while let Some((k, top)) = row.first_key_value().map(|(k, v)| (k.clone(), v.clone())) {
                if stop() {
                    return None;
                }
                let Some(p) = pivots.get(&k) else {
                    pivots.insert(k, row);
                    break;
                };
                let q = -(top / p[&k].clone());
                for (j, v) in p {
                    let e = row.entry(j.clone()).or_insert(Rat::ZERO);
                    *e += v * &q;
                    if e.is_zero() {
                        row.remove(j);
                    }
                }
            }
        }
        Some(pivots.len())
    }

    /// 内積 $\sum_kA[k]B[k]$
    pub fn dot(&self, o: &Sparse) -> Rat {
        self.entries.iter().filter_map(|(k, v)| o.entries.get(k).map(|w| v * w)).fold(Rat::ZERO, |a, b| a + b)
    }
}

/// 2 つに分ける切り方の全部（1 つ目の軸を、いつも左に置く。`axes` 個の軸に $2^{m-1}-1$ 通り）
pub(crate) fn cuts(axes: usize) -> impl Iterator<Item = Vec<bool>> {
    let count = if axes < 2 { 0u64 } else { (1u64 << (axes - 1).min(62)) - 1 };
    // 1 点だけを切り離すものから
    let mut masks: Vec<u64> = if axes <= 16 { (0..count).collect() } else { Vec::new() };
    let size = move |m: &u64| {
        let left = m.count_ones() as usize + 1;
        left.min(axes - left)
    };
    masks.sort_by_key(size);
    let rest = if axes > 16 { 0..count } else { 0..0 };
    masks.into_iter().chain(rest).map(move |m| (0..axes).map(|k| k == 0 || m >> (k - 1) & 1 == 1).collect())
}

/// $\sum_ic_iT_i^{\otimes n}$（$T_i$ は番号。同じ番号の項はまとめる）
#[derive(Debug, Clone, PartialEq, Default)]
pub(crate) struct Powers(pub BTreeMap<usize, Rat>);

impl Powers {
    pub fn add(&mut self, base: usize, c: &Rat) {
        let e = self.0.entry(base).or_insert(Rat::ZERO);
        *e += c;
        if e.is_zero() {
            self.0.remove(&base);
        }
    }

    pub fn join(&mut self, o: &Powers, c: &Rat) {
        o.0.iter().for_each(|(b, v)| self.add(*b, &(v * c)));
    }

    /// フロベニウスのノルムの 2 乗 $\sum_{i,j}c_ic_j\langle T_i,T_j\rangle^n$
    pub fn norm_squared(&self, tensors: &[Sparse], n: u32) -> Rat {
        let mut out = Rat::ZERO;
        for (i, a) in &self.0 {
            for (j, b) in &self.0 {
                out += a * b * padic::power(&tensors[*i].dot(&tensors[*j]), i64::from(n));
            }
        }
        out
    }

    /// 出てくる成分の値を 1 つずつ `see` に渡す（0 も）。`see` が偽を返したら終わり。`stop` が真になったら None
    pub fn values(&self, tensors: &[Sparse], n: u32, stop: &dyn Fn() -> bool, see: &mut dyn FnMut(&Rat) -> bool) -> Option<()> {
        let used: Vec<(&Sparse, &Rat)> = self.0.iter().map(|(b, c)| (&tensors[*b], c)).collect();
        if used.is_empty() {
            return Some(());
        }
        // 成分の組の種類
        let mut kinds: Vec<Vec<Rat>> = used.iter().flat_map(|(t, _)| t.entries.keys()).map(|k| used.iter().map(|(t, _)| t.entries.get(k).cloned().unwrap_or(Rat::ZERO)).collect()).collect();
        kinds.sort();
        kinds.dedup();
        if kinds.is_empty() || n == 0 {
            return Some(());
        }
        // 種類ごとの冪
        let powers: Vec<Vec<Vec<Rat>>> = kinds
            .iter()
            .map(|k| {
                let mut now = vec![Rat::ONE; k.len()];
                (0..=n)
                    .map(|_| {
                        let out = now.clone();
                        now.iter_mut().zip(k).for_each(|(a, b)| *a *= b);
                        out
                    })
                    .collect()
            })
            .collect();
        struct Walk<'a> {
            powers: &'a [Vec<Vec<Rat>>],
            weights: Vec<&'a Rat>,
            stop: &'a dyn Fn() -> bool,
            see: &'a mut dyn FnMut(&Rat) -> bool,
        }
        impl Walk<'_> {
            /// `Err(None)` は時間切れ、`Err(Some(()))` は `see` が終わりと言った
            fn go(&mut self, k: usize, left: u32, now: &[Rat]) -> Result<(), Option<()>> {
                if now.iter().all(Rat::is_zero) {
                    // どの項も 0
                    return Ok(());
                }
                if k + 1 == self.powers.len() {
                    if (self.stop)() {
                        return Err(None);
                    }
                    let v = now.iter().zip(&self.powers[k][left as usize]).zip(&self.weights).fold(Rat::ZERO, |s, ((a, b), c)| s + a * b * *c);
                    return if (self.see)(&v) { Ok(()) } else { Err(Some(())) };
                }
                for m in 0..=left {
                    let next: Vec<Rat> = now.iter().zip(&self.powers[k][m as usize]).map(|(a, b)| a * b).collect();
                    self.go(k + 1, left - m, &next)?;
                }
                Ok(())
            }
        }
        let ones = vec![Rat::ONE; used.len()];
        let mut walk = Walk { powers: &powers, weights: used.iter().map(|u| u.1).collect(), stop, see };
        match walk.go(0, n, &ones) {
            Err(None) => None,
            _ => Some(()),
        }
    }

    /// 全部の成分が 0 か
    pub fn vanishes(&self, tensors: &[Sparse], n: u32, stop: &dyn Fn() -> bool) -> Option<bool> {
        let mut zero = true;
        self.values(tensors, n, stop, &mut |v| {
            zero = v.is_zero();
            zero
        })?;
        Some(zero)
    }

    /// 成分の、2 で割れる回数のいちばん小さいもの（全部 0 なら `Some(None)`）と、分母の奇数の部分の積（1 なら、分母は 2 の冪だけ）
    pub fn dyadic(&self, tensors: &[Sparse], n: u32, stop: &dyn Fn() -> bool) -> Option<(Option<i64>, bool)> {
        let two = Int::from(2);
        let (mut least, mut clean) = (None, true);
        let mut see = |v: &Rat| {
            if let Some(k) = padic::valuation(v, &two) {
                least = Some(least.map_or(k, |l: i64| l.min(k)));
                let under = Int::from(v.denominator().clone());
                clean &= under == two.pow(under.trailing_zeros().unwrap_or(0));
            }
            true
        };
        if let (1, Some((b, c))) = (self.0.len(), self.0.iter().next()) {
            // 項 1 つなら、割れる回数は成分ごとに足し算: いちばん小さい成分を n 個並べたもの
            let mut worst: Option<Rat> = None;
            for v in tensors[*b].entries.values() {
                let k = padic::valuation(v, &two);
                if worst.as_ref().is_none_or(|w| k < padic::valuation(w, &two)) {
                    worst = Some(v.clone());
                }
                let odd = |q: &Rat| {
                    let under = Int::from(q.denominator().clone());
                    under != two.pow(under.trailing_zeros().unwrap_or(0))
                };
                // 奇数の分母は、同じ成分を並べれば残る（係数と約せるときだけ、値を見る）
                if n > 0 && odd(v) {
                    see(&(c * padic::power(v, i64::from(n))));
                }
            }
            if let Some(w) = worst {
                see(&(c * padic::power(&w, i64::from(n))));
            }
            return Some((least, clean));
        }
        self.values(tensors, n, stop, &mut see)?;
        Some((least, clean))
    }
}

/// 種類ごとの個数で決まる、項の数 $m^n$ の文に使う: 組の数
pub(crate) fn times(m: usize, n: u32) -> Int {
    Int::from(m).pow(n as usize)
}

/// $\lvert XP\rvert+\lvert XQ\rvert-\lvert PQ\rvert=2c$ の楕円の、長半径と短半径（$D=\lvert PQ\rvert$）
pub(crate) fn ellipse(d: f64, c: f64) -> (f64, f64) {
    (d / 2.0 + c, (c * (c + d)).sqrt())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn q(a: i64, b: u64) -> Rat {
        Rat::from_parts(Int::from(a), crate::exact::num::Nat::from(b))
    }

    const GO: &dyn Fn() -> bool = &|| false;

    #[test]
    fn half_perimeters() {
        let h = 3f64.sqrt() / 2.0;
        let near = |a: f64, b: f64| assert!((a - b).abs() < 1e-12, "{a} {b}");
        near(half_perimeter(&[[0.0, 0.0], [1.0, 0.0], [0.5, h]]), 1.5);
        near(half_perimeter(&[[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]]), 2.0);
        // 中心・辺の途中・同じ場所の点は増えない
        near(half_perimeter(&[[0.0, 0.0], [0.5, 0.5], [1.0, 0.0], [0.5, 0.0], [1.0, 1.0], [0.0, 1.0], [0.0, 1.0]]), 2.0);
        near(half_perimeter(&[[2.0, 5.0]]), 0.0);
        near(half_perimeter(&[[0.0, 0.0], [3.0, 4.0]]), 5.0);
        // 1 直線の 3 点は、両端の距離
        near(half_perimeter(&[[1.0, 1.0], [3.0, 3.0], [2.0, 2.0]]), 8f64.sqrt());
        near(half_perimeter(&[[0.1, 0.3], [0.2, 0.6], [0.3, 0.9]]), 0.2f64.hypot(0.6));
    }

    fn u(d: usize) -> Sparse {
        let mut t = Sparse::default();
        for j in 1..d {
            for at in [[0, j, j], [j, 0, j], [j, j, 0]] {
                t.put(at.to_vec(), &Rat::ONE);
            }
        }
        t
    }

    fn ranks(t: &Sparse) -> Vec<usize> {
        cuts(t.shape.len()).map(|c| t.rank_across(&c, GO).unwrap()).collect()
    }

    /// 1 つの添字を 3 点で共有するテンソルと、線 3 組の和は、どの切り方でも階数 d
    #[test]
    fn cut_ranks_agree() {
        for d in 2..7 {
            assert_eq!(ranks(&Sparse::shared(3, &[(vec![0, 1, 2], d)])), vec![d; 3]);
            assert_eq!(ranks(&u(d)), vec![d; 3]);
        }
        // 3 辺に 1 本ずつ: 2·3, 2·5, 3·5 のどれか
        let mut r = ranks(&Sparse::shared(3, &[(vec![0, 1], 2), (vec![1, 2], 3), (vec![2, 0], 5)]));
        r.sort_unstable();
        assert_eq!(r, vec![6, 10, 15]);
        // 階数の落ちる行列 [[1,2],[2,4]]
        let mut t = Sparse::default();
        for (i, j, v) in [(0, 0, 1), (0, 1, 2), (1, 0, 2), (1, 1, 4)] {
            t.put(vec![i, j], &q(v, 1));
        }
        assert_eq!(ranks(&t), vec![1]);
    }

    #[test]
    fn number_of_cuts() {
        assert_eq!([0, 1, 2, 3, 4, 6].map(|m| cuts(m).count()), [0, 0, 1, 3, 7, 31]);
        // 1 点だけを切り離すものが先
        assert!(cuts(4).take(4).all(|c| [1, 3].contains(&c.iter().filter(|x| **x).count())));
    }

    /// (1 + 2ⁿ)·Yⁿ − 2ⁿ·Yⁿ = Yⁿ と、種類が 2 つある和の割れる回数
    #[test]
    fn sums_of_powers() {
        let y = Sparse::shared(3, &[(vec![0, 1, 2], 2)]);
        // 成分 1 と 3 の対角
        let mut t = Sparse::default();
        t.put(vec![0, 0, 0], &Rat::ONE);
        t.put(vec![1, 1, 1], &q(3, 1));
        let all = [y, t];
        // T^{⊗n} − Y^{⊗n} の成分は 3^k − 1（k = 0..n）なので、いつも 2 で割れて、4 では割れない（k = 1）
        let g = Powers(BTreeMap::from([(1, Rat::ONE), (0, q(-1, 1))]));
        for n in [1, 2, 7, 40] {
            assert_eq!(g.dyadic(&all, n, GO), Some((Some(1), true)));
            assert_eq!(g.vanishes(&all, n, GO), Some(false));
        }
        // ノルムの 2 乗: Σ (3^k − 1)² = 10ⁿ − 2·4ⁿ + 2ⁿ
        assert_eq!(g.norm_squared(&all, 3), q(1000 - 128 + 8, 1));
        let mut zero = g.clone();
        zero.join(&g, &q(-1, 1));
        assert_eq!(zero.vanishes(&all, 40, GO), Some(true));
        // 分母: 2^{-5}·Yⁿ は 2 の冪だけ、Yⁿ/3 は違う
        assert_eq!(Powers(BTreeMap::from([(0, q(1, 32))])).dyadic(&all, 9, GO), Some((Some(-5), true)));
        assert_eq!(Powers(BTreeMap::from([(0, q(1, 3))])).dyadic(&all, 9, GO), Some((Some(0), false)));
    }

    /// 同じ値になる別の書き方: (2T)^{⊗n} = 2ⁿ T^{⊗n}
    #[test]
    fn equal_by_components() {
        let y = Sparse::shared(2, &[(vec![0, 1], 2)]);
        let mut double = Sparse::default();
        y.entries.keys().for_each(|k| double.put(k.clone(), &q(2, 1)));
        let all = [y, double];
        let z = Powers(BTreeMap::from([(1, Rat::ONE), (0, q(-32, 1))]));
        assert_eq!(z.vanishes(&all, 5, GO), Some(true));
        assert_eq!(z.vanishes(&all, 4, GO), Some(false));
    }

    #[test]
    fn axes_of_the_ellipse() {
        // P, Q の距離 1、正三角形の頂点: 追加 1/2 → 長半径 1、短半径 √3/2
        let (a, b) = ellipse(1.0, 0.5);
        assert!((a - 1.0).abs() < 1e-15 && (b - 0.75f64.sqrt()).abs() < 1e-15);
        assert_eq!(ellipse(4.0, 0.0), (2.0, 0.0));
    }
}
