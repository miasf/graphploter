//! 2D の複素数の色（[`crate::mesh::flat_map`]）で、1 マスの間に値が速く回る・変わる所のマスを細かくする。
//!
//! 画面は頂点の $\frac w{|w|}$・$\log_2|w|$ を三角形の中で補間して色にするので、1 マスで偏角が 1 rad ほど変わると
//! 偏角が 0.1 ほどずれ、$\pi$ を超えると縞の向きまで変わる（$e^{z^2}$ の外側）。

use num_complex::Complex64 as C;

/// 1 マスの中で許す、偏角（rad）と $\ln|w|$ の変わり方
const STEP: f64 = 0.3;
/// 1 マスを分ける数の上限（2D の表示の 1 マスは 8 画素ほどなので、これで 1 画素ほど）
const MOST: usize = 8;

/// マスの 4 隅の値から、1 辺を分ける数。正則な関数の $\ln|w|$ と偏角は同じ速さで変わるので、偏角が 1 周を超えて
/// 隣どうしの差では見えない所も、大きさの差で分かる
pub(crate) fn cuts(corners: [C; 4]) -> usize {
    let [a, b, c, d] = corners;
    if corners.iter().any(|z| !(z.re.is_finite() && z.im.is_finite() && z.norm() > 0.0)) {
        return 1;
    }
    let most = [(a, b), (c, d), (a, c), (b, d)].into_iter().map(|(p, q)| (q / p).arg().abs().max((q.norm() / p.norm()).ln().abs())).fold(0.0, f64::max);
    if most.is_finite() { ((most / STEP).ceil() as usize).clamp(1, MOST) } else { MOST }
}
