//! ウォルシュ変換・雑音安定性・多重線形の拡張（文書 32 の BA4）。式を知らない純粋な関数だけを置く。
//!
//! 番号は、先頭の変数が最上位のビット（`cube.rs` と同じ）。係数の番号 S は、選んだ変数のビットが 1

/// 係数 $\hat f(S) = 2^{-n} \sum_x (-1)^{f(x) + S \cdot x}$（2ⁿ 個。番号 S の順）
pub fn coefficients(values: &[bool]) -> Vec<f64> {
    let mut a: Vec<f64> = values.iter().map(|v| if *v { -1.0 } else { 1.0 }).collect();
    butterfly(&mut a);
    a.iter().map(|v| v / values.len() as f64).collect()
}

/// $a_x \to \sum_S a_S (-1)^{S \cdot x}$
fn butterfly(a: &mut [f64]) {
    let mut half = 1;
    while half < a.len() {
        for i in (0..a.len()).filter(|i| i & half == 0) {
            (a[i], a[i | half]) = (a[i] + a[i | half], a[i] - a[i | half]);
        }
        half *= 2;
    }
}

/// 模様 $(-1)^{S \cdot x}$ が −1 の頂点か
pub fn odd(s: usize, x: usize) -> bool {
    (s & x).count_ones() % 2 == 1
}

/// 次数 $|S|$ ごとの二乗和（0 次から n 次まで）
pub fn weights(c: &[f64]) -> Vec<f64> {
    let mut out = vec![0.0; c.len().trailing_zeros() as usize + 1];
    for (s, v) in c.iter().enumerate() {
        out[s.count_ones() as usize] += v * v;
    }
    out
}

/// 影響度 $\operatorname{Inf}_k = \sum_{S \ni k} \hat f(S)^2$（先頭の変数から）
pub fn influences(c: &[f64]) -> Vec<f64> {
    let n = c.len().trailing_zeros() as usize;
    (0..n).map(|k| c.iter().enumerate().filter(|(s, _)| s & crate::cube::bit(n, k) != 0).fold(0.0, |a, (_, v)| a + v * v)).collect()
}

/// 番号 S を、次数の順（同じ次数は、先頭の変数を含むものが先）に並べたもの
pub fn by_degree(size: usize) -> Vec<usize> {
    let mut out: Vec<usize> = (0..size).collect();
    out.sort_by_key(|s| (s.count_ones(), std::cmp::Reverse(*s)));
    out
}

/// 0 でない係数の番号を、大きい順（同じ大きさは次数の低い順）に並べたもの
pub fn largest_first(c: &[f64]) -> Vec<usize> {
    let mut out: Vec<usize> = by_degree(c.len()).into_iter().filter(|s| c[*s] != 0.0).collect();
    out.sort_by(|a, b| c[*b].abs().total_cmp(&c[*a].abs()));
    out
}

/// 選んだ係数だけの和 $\sum_S \hat f(S) (-1)^{S \cdot x}$（番号 x の順。逆向きの速い変換）
pub fn sums(c: &[f64], keep: &[usize]) -> Vec<f64> {
    let mut a = vec![0.0; c.len()];
    keep.iter().for_each(|&s| a[s] = c[s]);
    butterfly(&mut a);
    a
}

/// 多重線形の拡張 $\sum_S a_S \prod_{i \in S} x_i$ の係数 $a_S$（整数。番号 S の順）
pub fn multilinear(values: &[bool]) -> Vec<f64> {
    let mut a: Vec<f64> = values.iter().map(|v| f64::from(u8::from(*v))).collect();
    let mut half = 1;
    while half < a.len() {
        for i in (0..a.len()).filter(|i| i & half != 0) {
            a[i] -= a[i ^ half];
        }
        half *= 2;
    }
    a
}

#[cfg(test)]
mod tests {
    use super::*;

    fn bits(s: &str) -> Vec<bool> {
        s.bytes().map(|b| b == b'1').collect()
    }

    #[test]
    fn known_spectra() {
        // (x∧¬y)∨z。並びは ∅, z, y, yz, x, xz, xy, xyz
        assert_eq!(coefficients(&bits("01011101")), [-0.25, 0.75, -0.25, -0.25, 0.25, 0.25, 0.25, 0.25]);
        // 多数決: 1 次が 1/2、3 次が −1/2
        assert_eq!(coefficients(&bits("00010111")), [0.0, 0.5, 0.5, 0.0, 0.5, 0.0, 0.0, -0.5]);
        // x⊕y⊕z は 1 つだけ
        assert_eq!(coefficients(&bits("01101001")), [0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1.0]);
        assert_eq!(coefficients(&bits("1")), [-1.0]);
    }

    #[test]
    fn degrees_and_influences() {
        // (x∧¬y)∨z: 0 次 1/16、1 次 1/16+1/16+9/16、2 次 3/16、3 次 1/16
        let c = coefficients(&bits("01011101"));
        assert_eq!(weights(&c), [0.0625, 0.6875, 0.1875, 0.0625]);
        assert_eq!(influences(&c), [0.25, 0.25, 0.75]);
        assert_eq!(influences(&coefficients(&bits("00010111"))), [0.5; 3]);
        assert_eq!(influences(&coefficients(&bits("01101001"))), [1.0; 3]);
        assert_eq!(by_degree(8), [0b000, 0b100, 0b010, 0b001, 0b110, 0b101, 0b011, 0b111]);
        assert_eq!(largest_first(&c)[..2], [0b001, 0b000]);
        // 定数: 影響度は無い（変数 0 個）か 0
        assert_eq!(weights(&coefficients(&bits("1"))), [1.0]);
        assert_eq!(influences(&coefficients(&bits("1111"))), [0.0, 0.0]);
        assert_eq!(largest_first(&coefficients(&bits("1111"))), [0]);
    }

    /// 全部の係数を足すと (−1)^f に戻る。途中では、残した係数の二乗和だけ近い（3 変数の全部）
    #[test]
    fn sums_come_back() {
        for f in 0..256u32 {
            let v: Vec<bool> = (0..8).map(|k| f >> k & 1 == 1).collect();
            let c = coefficients(&v);
            let order = largest_first(&c);
            let want: Vec<f64> = v.iter().map(|b| if *b { -1.0 } else { 1.0 }).collect();
            assert_eq!(sums(&c, &order), want);
            for k in 0..order.len() {
                let kept: f64 = order[..k].iter().map(|s| c[*s] * c[*s]).sum();
                let far = sums(&c, &order[..k]).iter().zip(&want).map(|(a, b)| (a - b) * (a - b)).sum::<f64>() / 8.0;
                assert!((kept + far - 1.0).abs() < 1e-12);
            }
        }
    }

    /// 影響度は、反転して値の変わる割合（3 変数の全部）
    #[test]
    fn influence_is_the_flipped_share() {
        for f in 0..256u32 {
            let v: Vec<bool> = (0..8).map(|k| f >> k & 1 == 1).collect();
            for (k, g) in influences(&coefficients(&v)).iter().enumerate() {
                let b = crate::cube::bit(3, k);
                assert_eq!(*g, (0..8).filter(|x| v[*x] != v[x ^ b]).count() as f64 / 8.0);
            }
        }
    }

    #[test]
    fn extensions() {
        // 並びは ∅, y, x, xy
        assert_eq!(multilinear(&bits("0111")), [0.0, 1.0, 1.0, -1.0]);
        assert_eq!(multilinear(&bits("0110")), [0.0, 1.0, 1.0, -2.0]);
        // x + z − xy − xz + xyz（∅, z, y, yz, x, xz, xy, xyz）
        assert_eq!(multilinear(&bits("01011101")), [0.0, 1.0, 0.0, 0.0, 1.0, -1.0, -1.0, 1.0]);
    }

    /// 二乗和は 1（3 変数の 256 個の関数の全部）
    #[test]
    fn squares_add_up_to_one() {
        for f in 0..256u32 {
            let v: Vec<bool> = (0..8).map(|k| f >> k & 1 == 1).collect();
            assert_eq!(coefficients(&v).iter().map(|c| c * c).sum::<f64>(), 1.0);
        }
    }
}
