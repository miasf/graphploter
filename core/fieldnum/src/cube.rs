//! ブール関数の値の表・差分・影響度・代数標準形（文書 32 の BA3）。式を知らない純粋な関数だけを置く。
//!
//! - n 次元の立方体の頂点の置き場所と辺（[`place`]・[`edges`]）は、BA4・BA8 も使う
//! - 値の表 `values` は、組の番号の順の 2ⁿ 個。変数の組 S・向き v は、番号と同じビットの並び（`mask`）で渡す
//! - 差分 f(x) ⊕ f(x ⊕ v)（[`difference`]）、D_S f = S の変数で順に差分（[`higher`]）、影響度の個数（[`changes`]）・
//!   感度（[`sensitivity`]）、代数標準形（[`anf`]）、点を選んだ展開（[`expansion`]）、∂f/∂x = g の解（[`antiderivative`]）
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

/// 番号 `mask` の変数の番号（0 から。先頭の変数から順）
pub fn members(n: usize, mask: usize) -> Vec<usize> {
    (0..n).filter(|&k| mask & bit(n, k) != 0).collect()
}

/// `mask` のビットだけでできた番号の全部（0 と `mask` を含む 2^|mask| 個。小さい順）
pub fn subsets(mask: usize) -> Vec<usize> {
    let mut out = vec![0];
    let mut s = 0usize;
    while s != mask {
        s = s.wrapping_sub(mask) & mask;
        out.push(s);
    }
    out
}

/// 向き `v`（1 の変数を同時に反転する）の差分 f(x) ⊕ f(x ⊕ v)
pub fn difference(values: &[bool], v: usize) -> Vec<bool> {
    (0..values.len()).map(|x| values[x] ^ values[x ^ v]).collect()
}

/// 変数の組 `mask` の高階の差分（変数 1 つずつの差分を重ねる。順によらない）。頂点 x を含む面・立体の、角の値の XOR
pub fn higher(n: usize, values: &[bool], mask: usize) -> Vec<bool> {
    members(n, mask).into_iter().fold(values.to_vec(), |v, k| difference(&v, bit(n, k)))
}

/// 変数 k を反転すると値が変わる組の数（影響度は、これを 2ⁿ で割ったもの）
pub fn changes(n: usize, values: &[bool], k: usize) -> usize {
    let b = bit(n, k);
    (0..values.len()).filter(|x| values[*x] != values[x ^ b]).count()
}

/// 感度: 頂点 `code` から 1 つの変数を反転して、値が変わる変数の数
pub fn sensitivity(n: usize, values: &[bool], code: usize) -> usize {
    (0..n).filter(|&k| values[code] != values[code ^ bit(n, k)]).count()
}

/// 代数標準形 ⊕ a_S ∏_{i∈S} x_i の係数 a_S = ⊕_{b⊆S} f(b)（番号 S の順）。もう 1 回掛けると、値の表に戻る
pub fn anf(values: &[bool]) -> Vec<bool> {
    let mut a = values.to_vec();
    let mut half = 1;
    while half < a.len() {
        for block in a.chunks_mut(2 * half) {
            let (low, high) = block.split_at_mut(half);
            high.iter_mut().zip(low).for_each(|(h, l)| *h ^= *l);
        }
        half *= 2;
    }
    a
}

/// 点 `at` での展開 f(a ⊕ h) = ⊕_S D_S f(a) ∏_{i∈S} h_i の係数 D_S f(a)（番号 S の順。S = 0 は f(a)）
pub fn expansion(values: &[bool], at: usize) -> Vec<bool> {
    anf(&(0..values.len()).map(|h| values[at ^ h]).collect::<Vec<_>>())
}

/// ∂f/∂x_k = g の、x_k = 0 で 0 になる解 f = x_k ∧ g。g が x_k によるなら解は無く、違いの出る組（x_k が 0 の側）を返す。
/// 全部の解は、これに x_k によらない関数を足した 2^(2^(n−1)) 個
pub fn antiderivative(n: usize, g: &[bool], k: usize) -> Result<Vec<bool>, usize> {
    let b = bit(n, k);
    match (0..g.len()).find(|x| x & b == 0 && g[*x] != g[x | b]) {
        Some(x) => Err(x),
        None => Ok((0..g.len()).map(|x| x & b != 0 && g[x]).collect()),
    }
}

/// 係数が 1 の単項式の、文字の番号の並び（次数の小さい順。同じ次数は先頭の変数を含むものから）
pub fn monomials(n: usize, coefficients: &[bool]) -> Vec<Vec<usize>> {
    let mut out: Vec<Vec<usize>> = (0..coefficients.len()).filter(|&s| coefficients[s]).map(|s| members(n, s)).collect();
    out.sort_by(|a, b| a.len().cmp(&b.len()).then_with(|| a.cmp(b)));
    out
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

    fn bits(text: &str) -> Vec<bool> {
        text.chars().map(|c| c == '1').collect()
    }

    fn shown(v: &[bool]) -> String {
        v.iter().map(|b| if *b { '1' } else { '0' }).collect()
    }

    /// f = (x∧¬y)∨z、多数決、x⊕y⊕z
    const F: &str = "01011101";
    const MAJ: &str = "00010111";
    const PARITY: &str = "01101001";

    #[test]
    fn differences_of_the_example() {
        let f = bits(F);
        // ∂f/∂x = ¬y∧¬z、∂f/∂z = ¬x∨y、D_xD_y f = ¬z
        assert_eq!(shown(&difference(&f, 0b100)), "10001000");
        assert_eq!(shown(&difference(&f, 0b001)), "11110011");
        assert_eq!(shown(&higher(3, &f, 0b110)), "10101010");
        // 3 階は、8 個の値の XOR（5 個が 1）。空の組は f のまま
        assert_eq!(shown(&higher(3, &f, 0b111)), "11111111");
        assert_eq!(higher(3, &f, 0), f);
        // x と y を同時に反転: f(000)⊕f(110) = 0、f(100)⊕f(010) = 1
        let d = difference(&f, 0b110);
        assert!(!d[0b000] && d[0b100] && d[0b010] && !d[0b001]);
        // 面の値は、4 つの角の XOR
        for x in 0..8 {
            assert_eq!(higher(3, &f, 0b011)[x], subsets(0b011).iter().fold(false, |s, h| s ^ f[x ^ h]));
        }
    }

    #[test]
    fn influence_and_sensitivity() {
        let all = |t: &str| (0..3).map(|k| changes(3, &bits(t), k)).collect::<Vec<_>>();
        assert_eq!((all(F), all(MAJ), all(PARITY)), (vec![2, 2, 6], vec![4; 3], vec![8; 3]));
        // 感度の合計は、変わる組の数の合計
        let f = bits(F);
        assert_eq!((0..8).map(|c| sensitivity(3, &f, c)).sum::<usize>(), 10);
        // 000 は x か z で変わる。111 は z を反転して 110 = 0 になるときだけ
        assert_eq!((sensitivity(3, &f, 0b000), sensitivity(3, &f, 0b111), sensitivity(3, &f, 0b011)), (2, 1, 1));
    }

    #[test]
    fn algebraic_normal_forms() {
        let terms = |t: &str, n: usize| monomials(n, &anf(&bits(t)));
        // x⊕z⊕xy⊕xz⊕xyz、xy⊕xz⊕yz、x⊕y⊕z
        assert_eq!(terms(F, 3), [vec![0], vec![2], vec![0, 1], vec![0, 2], vec![0, 1, 2]]);
        assert_eq!(terms(MAJ, 3), [[0, 1], [0, 2], [1, 2]]);
        assert_eq!(terms(PARITY, 3), [[0], [1], [2]]);
        // x∨y = x⊕y⊕xy、¬x = 1⊕x、0 と 1
        assert_eq!(terms("0111", 2), [vec![0], vec![1], vec![0, 1]]);
        assert_eq!(terms("10", 1), [vec![], vec![0]]);
        assert!(terms("0000", 2).is_empty());
        assert_eq!(terms("1111", 2), [Vec::<usize>::new()]);
        // 2 回で元に戻る（3 変数の 256 個の全部）
        for c in 0..256usize {
            let f: Vec<bool> = (0..8).map(|k| c >> k & 1 == 1).collect();
            assert_eq!(anf(&anf(&f)), f);
        }
    }

    #[test]
    fn expansion_at_a_point() {
        // x∨y を (1,0) で: 1⊕h₁⊕h₁h₂
        assert_eq!(monomials(2, &expansion(&bits("0111"), 0b10)), [vec![], vec![0], vec![0, 1]]);
        // どの点でも、h を入れると f(a⊕h)、係数は D_S f(a)
        let f = bits(F);
        for a in 0..8 {
            let c = expansion(&f, a);
            for h in 0..8 {
                assert_eq!(subsets(h).iter().fold(false, |s, t| s ^ c[*t]), f[a ^ h]);
                assert_eq!(c[h], higher(3, &f, h)[a]);
            }
        }
    }

    #[test]
    fn solutions_of_a_derivative() {
        // ∂f/∂x = ¬y∧¬z: 256 個の関数を全部調べて 16 個。f もその 1 つ
        let g = bits("10001000");
        let all: Vec<Vec<bool>> = (0..256usize).map(|c| (0..8).map(|k| c >> k & 1 == 1).collect::<Vec<_>>()).filter(|f| difference(f, 0b100) == g).collect();
        assert_eq!(all.len(), 16);
        assert!(all.contains(&bits(F)));
        let one = antiderivative(3, &g, 0).unwrap();
        assert_eq!(shown(&one), "00001000");
        assert!(all.contains(&one));
        // x による右辺には解が無い（y = z = 0 で違う）
        assert_eq!(antiderivative(3, &bits("00001111"), 0), Err(0));
        assert_eq!(antiderivative(2, &bits("0001"), 0), Err(1));
    }

    /// 積の微分 D(fg) = f·Dg ⊕ g·Df ⊕ Df·Dg（2 変数の 16 × 16 組の全部）。最後の項を落とすと成り立たない
    #[test]
    fn product_rule() {
        let table = |c: usize| -> Vec<bool> { (0..4).map(|k| c >> k & 1 == 1).collect() };
        let mut without = 0;
        for f in (0..16).map(table) {
            for g in (0..16).map(table) {
                let fg: Vec<bool> = (0..4).map(|x| f[x] & g[x]).collect();
                for v in 1..4 {
                    let (d, df, dg) = (difference(&fg, v), difference(&f, v), difference(&g, v));
                    for x in 0..4 {
                        assert_eq!(d[x], (f[x] & dg[x]) ^ (g[x] & df[x]) ^ (df[x] & dg[x]));
                        without += usize::from(d[x] != (f[x] & dg[x]) ^ (g[x] & df[x]));
                    }
                }
            }
        }
        assert!(without > 0);
    }

    #[test]
    fn subsets_of_a_mask() {
        assert_eq!(subsets(0b101), [0b000, 0b001, 0b100, 0b101]);
        assert_eq!(subsets(0), [0]);
        assert_eq!(members(3, 0b101), [0, 2]);
    }
}
