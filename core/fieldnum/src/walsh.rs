//! ウォルシュ変換・雑音安定性・多重線形の拡張（文書 32 の BA4）。式を知らない純粋な関数だけを置く。
//!
//! 今あるのは係数だけ。番号は、先頭の変数が最上位のビット（`cube.rs` と同じ）

/// 係数 $\hat f(S) = 2^{-n} \sum_x (-1)^{f(x) + S \cdot x}$（2ⁿ 個。番号 S の順）
pub fn coefficients(values: &[bool]) -> Vec<f64> {
    let size = values.len();
    let mut a: Vec<f64> = values.iter().map(|v| if *v { -1.0 } else { 1.0 }).collect();
    let mut half = 1;
    while half < size {
        for i in (0..size).filter(|i| i & half == 0) {
            (a[i], a[i | half]) = (a[i] + a[i | half], a[i] - a[i | half]);
        }
        half *= 2;
    }
    a.iter().map(|v| v / size as f64).collect()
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

    /// 二乗和は 1（3 変数の 256 個の関数の全部）
    #[test]
    fn squares_add_up_to_one() {
        for f in 0..256u32 {
            let v: Vec<bool> = (0..8).map(|k| f >> k & 1 == 1).collect();
            assert_eq!(coefficients(&v).iter().map(|c| c * c).sum::<f64>(), 1.0);
        }
    }
}
