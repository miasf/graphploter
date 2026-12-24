//! ブール関数の値の表・差分・影響度・代数標準形（文書 32 の BA3）。式を知らない純粋な関数だけを置く。
//!
//! 今あるのは、BA3・BA4・BA8 が一緒に使う **n 次元の立方体の頂点の置き場所と辺** だけ。
//!
//! 頂点は番号 `code`（0 〜 2ⁿ−1）で表し、**先頭の変数が最上位のビット**（[`bit`]。`exact/bool_props.rs`・真理値の表
//! `value_logic/table.rs` と同じ）。n = 3 の `0b110` は x = 1, y = 1, z = 0

/// 変数 `k`（0 から）のビット
pub fn bit(n: usize, k: usize) -> usize {
    1 << (n - 1 - k)
}

/// n = 4 の内側の立方体（4 番目の変数が 1）の大きさ
const INNER: f64 = 0.4;
/// 2D 表示の立方体の、3 番目の座標の向き（右上の奥へ）。n = 4 の 16 点が、どれもほかの辺から 0.1 以上離れる向き
const DEPTH: [f64; 2] = [0.6, 0.25];

/// 頂点 `code` の置き場所。`flat` は 2D 表示（3 つ目の座標は 0）
///
/// - n ≤ 3: 本当の座標 (x, y, z)。2D では、立方体を斜めから見た形（外の形は六角形。8 個の点は重ならない）
/// - n = 4: 大小 2 つの立方体（4 番目の変数が 0 なら外、1 なら内）
/// - n ≥ 5: 1 の個数ごとに段に並べる（段の高さは 1 の個数、いちばん広い段の幅は n。同じ段は、先頭の変数が 1 のものほど左）
///
/// 2D は (横, 縦, 0)、3D は (x, y, z) で、n ≥ 5 の段は 3D では z の向きに積む。表示の回転は使う側が `Row::place` で掛ける
pub fn place(n: usize, code: usize, flat: bool) -> [f64; 3] {
    if n >= 5 {
        let (across, up) = level(n, code);
        return if flat { [across, up, 0.0] } else { [across, 0.0, up] };
    }
    let mut p = [0.0; 3];
    for (k, v) in p.iter_mut().enumerate().take(n) {
        *v = if code & bit(n, k) != 0 { 1.0 } else { 0.0 };
    }
    if n == 4 && code & 1 != 0 {
        p = p.map(|v| 0.5 + INNER * (v - 0.5));
    }
    if flat { [p[0] + DEPTH[0] * p[2], p[1] + DEPTH[1] * p[2], 0.0] } else { p }
}

/// 段の図での (横, 段の高さ)
fn level(n: usize, code: usize) -> (f64, f64) {
    let weight = code.count_ones() as usize;
    // 同じ個数の番号の中で、大きいほうから何番目か（大きい番号の個数を、上のビットから数える）
    let mut rank = 0.0;
    let mut left = weight;
    for k in 0..n {
        let below = n - 1 - k;
        if code & bit(n, k) != 0 {
            left -= 1;
        } else if left > 0 {
            // ここが 1 の番号は、どれも大きい
            rank += choose(below, left - 1);
        }
    }
    let gap = n as f64 / (choose(n, n / 2) - 1.0);
    ((rank - (choose(n, weight) - 1.0) / 2.0) * gap, weight as f64)
}

/// 組合せの数
fn choose(n: usize, k: usize) -> f64 {
    if k > n { 0.0 } else { (0..k).fold(1.0, |c, i| (c * (n - i) as f64 / (i + 1) as f64).round()) }
}

/// 辺の全部（n · 2ⁿ⁻¹ 本）: (変数 k が 0 の端, 1 の端, 変数 k)。変数の順、同じ変数は番号の順
pub fn edges(n: usize) -> Vec<(usize, usize, usize)> {
    (0..n).flat_map(|k| (0..1usize << n).filter(move |c| c & bit(n, k) == 0).map(move |c| (c, c | bit(n, k), k))).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn vertices_of_the_real_cube() {
        assert_eq!(place(1, 1, false), [1.0, 0.0, 0.0]);
        assert_eq!(place(2, 0b01, false), [0.0, 1.0, 0.0]);
        assert_eq!(place(2, 0b10, true), [1.0, 0.0, 0.0]);
        assert_eq!(place(3, 0b110, false), [1.0, 1.0, 0.0]);
        assert_eq!(place(3, 0b001, false), [0.0, 0.0, 1.0]);
        assert_eq!(place(3, 0b110, true), [1.0, 1.0, 0.0]);
        assert_eq!(place(3, 0b101, true), [1.6, 0.25, 0.0]);
        // 0 変数（定数）は 1 点
        assert_eq!(place(0, 0, false), [0.0; 3]);
        assert!(edges(0).is_empty());
    }

    #[test]
    fn small_cube_is_inside() {
        assert_eq!(place(4, 0b0000, false), [0.0, 0.0, 0.0]);
        for (code, want) in [(0b0001, 0.3), (0b1111, 0.7)] {
            assert!(place(4, code, false).iter().all(|v| (v - want).abs() < 1e-12));
        }
    }

    /// 段: 高さは 1 の個数、左右で釣り合い、先頭の変数が 1 のものが左
    #[test]
    fn levels() {
        assert_eq!(place(5, 0, true), [0.0, 0.0, 0.0]);
        assert_eq!(place(5, 0b11111, true), [0.0, 5.0, 0.0]);
        let first = place(5, 0b10000, true);
        let last = place(5, 0b00001, true);
        assert!(first[0] < last[0] && (first[0] + last[0]).abs() < 1e-12 && first[1] == 1.0);
        // 2 個の段は 10 個。端の 2 つの間が 5
        assert!((place(5, 0b00011, true)[0] - place(5, 0b11000, true)[0] - 5.0).abs() < 1e-12);
        assert_eq!(place(6, 0b010100, false)[1..], [0.0, 2.0]);
    }

    /// どの n でも、頂点は重ならず、2D でも関係の無い辺の上に頂点が乗らない（n ≤ 4）
    #[test]
    fn vertices_are_apart() {
        for flat in [true, false] {
            for n in 1..=8 {
                let p: Vec<[f64; 3]> = (0..1 << n).map(|c| place(n, c, flat)).collect();
                let apart = |a: [f64; 3], b: [f64; 3]| (0..3).map(|k| (a[k] - b[k]).powi(2)).sum::<f64>().sqrt();
                for i in 0..p.len() {
                    for j in 0..i {
                        assert!(apart(p[i], p[j]) > 0.05, "n = {n}: {i} と {j}");
                    }
                }
                if n > 4 {
                    continue;
                }
                for (a, b, _) in edges(n) {
                    for (c, q) in p.iter().enumerate().filter(|(c, _)| *c != a && *c != b) {
                        // 三角形の 2 辺の和と、残りの辺の差が 0 なら、辺の上
                        assert!(apart(p[a], *q) + apart(*q, p[b]) - apart(p[a], p[b]) > 1e-3, "n = {n}: 頂点 {c} が辺 {a}–{b} の上");
                    }
                }
            }
        }
    }

    #[test]
    fn edges_flip_one_variable() {
        assert_eq!(edges(2), [(0b00, 0b10, 0), (0b01, 0b11, 0), (0b00, 0b01, 1), (0b10, 0b11, 1)]);
        for n in 1..=10 {
            let e = edges(n);
            assert_eq!(e.len(), n << (n - 1));
            assert!(e.iter().all(|&(a, b, k)| a ^ b == bit(n, k) && a < b));
        }
    }
}
