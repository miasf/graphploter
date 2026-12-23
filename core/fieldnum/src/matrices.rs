//! 小さな行列（実数・複素数）の特異値・スペクトル半径と、直交化の段（文書 30 の DF4）。
//!
//! 行列は行の順の並び。複素数は (実部, 虚部) の組で持つ（この箱は依存を持たない）。大きさに上限は無いが、式の成分から作る
//! 6 × 6 くらいまでを、点ごとに何万回も呼ぶ使い方を考えている。

/// 複素数 (実部, 虚部)
pub type Z = (f64, f64);

fn add(a: Z, b: Z) -> Z {
    (a.0 + b.0, a.1 + b.1)
}

fn sub(a: Z, b: Z) -> Z {
    (a.0 - b.0, a.1 - b.1)
}

fn mul(a: Z, b: Z) -> Z {
    (a.0 * b.0 - a.1 * b.1, a.0 * b.1 + a.1 * b.0)
}

fn conj(a: Z) -> Z {
    (a.0, -a.1)
}

fn scale(a: Z, k: f64) -> Z {
    (a.0 * k, a.1 * k)
}

fn abs(a: Z) -> f64 {
    a.0.hypot(a.1)
}

fn norm2(a: Z) -> f64 {
    a.0 * a.0 + a.1 * a.1
}

fn sqrt(a: Z) -> Z {
    let r = abs(a);
    if r == 0.0 {
        return (0.0, 0.0);
    }
    let re = ((r + a.0.abs()) / 2.0).sqrt();
    let im = a.1.abs() / (2.0 * re);
    let (re, im) = if a.0 >= 0.0 { (re, im) } else { (im, re) };
    (re, if a.1 < 0.0 { -im } else { im })
}

/// 行列 `a`（`rows` 行 `cols` 列）の特異値。大きい順に、小さい方の辺の数だけ（片側ヤコビ法。小さい特異値も、いちばん大きいものの丸めの分まで合う）。
/// 有限でない成分があれば、全部 NaN
pub fn singular_values(rows: usize, cols: usize, a: &[Z]) -> Vec<f64> {
    let (n, m) = (rows.min(cols), rows.max(cols));
    if a.iter().any(|z| !(z.0.is_finite() && z.1.is_finite())) {
        return vec![f64::NAN; n];
    }
    // 短い方の辺のベクトルを n 本持つ（行を並べたものは転置で、特異値は同じ）
    let mut w: Vec<Z> = Vec::with_capacity(n * m);
    for p in 0..n {
        for q in 0..m {
            w.push(if cols <= rows { a[q * cols + p] } else { a[p * cols + q] });
        }
    }
    for _ in 0..60 {
        let mut turned = false;
        for p in 0..n {
            for q in p + 1..n {
                let (mut alpha, mut beta, mut gamma) = (0.0, 0.0, (0.0, 0.0));
                for i in 0..m {
                    let (x, y) = (w[p * m + i], w[q * m + i]);
                    alpha += norm2(x);
                    beta += norm2(y);
                    gamma = add(gamma, mul(conj(x), y));
                }
                let g = abs(gamma);
                if g == 0.0 || g <= 1e-15 * (alpha * beta).sqrt() {
                    continue;
                }
                turned = true;
                let zeta = (beta - alpha) / (2.0 * g);
                let t = if zeta >= 0.0 { 1.0 } else { -1.0 } / (zeta.abs() + (1.0 + zeta * zeta).sqrt());
                let c = 1.0 / (1.0 + t * t).sqrt();
                let s = c * t;
                // q の向きの位相を合わせて、内積を正の実数にしてから回す
                let phase = scale(conj(gamma), 1.0 / g);
                for i in 0..m {
                    let (x, y) = (w[p * m + i], mul(w[q * m + i], phase));
                    w[p * m + i] = sub(scale(x, c), scale(y, s));
                    w[q * m + i] = add(scale(x, s), scale(y, c));
                }
            }
        }
        if !turned {
            break;
        }
    }
    let mut s: Vec<f64> = (0..n).map(|p| w[p * m..(p + 1) * m].iter().map(|z| norm2(*z)).sum::<f64>().sqrt()).collect();
    s.sort_by(|a, b| b.total_cmp(a));
    s
}

/// 正方行列の固有値（複素数。ヘッセンベルクの形にしてから、ずらしながら QR の段を回す）。有限でない成分があるか、収まらなければ None
pub fn eigenvalues(n: usize, a: &[Z]) -> Option<Vec<Z>> {
    if a.iter().any(|z| !(z.0.is_finite() && z.1.is_finite())) {
        return None;
    }
    let mut h = a.to_vec();
    let at = |i: usize, j: usize| i * n + j;
    // 掃き出し（行と列を同時に）でヘッセンベルクの形に
    for c in 0..n.saturating_sub(2) {
        let p = (c + 1..n).max_by(|&i, &j| abs(h[at(i, c)]).total_cmp(&abs(h[at(j, c)])))?;
        if abs(h[at(p, c)]) == 0.0 {
            continue;
        }
        if p != c + 1 {
            for j in 0..n {
                h.swap(at(p, j), at(c + 1, j));
            }
            for i in 0..n {
                h.swap(at(i, p), at(i, c + 1));
            }
        }
        for i in c + 2..n {
            let f = div(h[at(i, c)], h[at(c + 1, c)]);
            if f == (0.0, 0.0) {
                continue;
            }
            for j in 0..n {
                h[at(i, j)] = sub(h[at(i, j)], mul(f, h[at(c + 1, j)]));
            }
            for k in 0..n {
                h[at(k, c + 1)] = add(h[at(k, c + 1)], mul(f, h[at(k, i)]));
            }
            h[at(i, c)] = (0.0, 0.0);
        }
    }
    let mut out = Vec::with_capacity(n);
    let mut end = n;
    let mut steps = 0;
    while end > 0 {
        let e = end - 1;
        // 下から見て、切れている所
        let mut start = e;
        while start > 0 {
            let near = abs(h[at(start, start)]) + abs(h[at(start - 1, start - 1)]);
            if abs(h[at(start, start - 1)]) <= f64::EPSILON * near {
                h[at(start, start - 1)] = (0.0, 0.0);
                break;
            }
            start -= 1;
        }
        if start == e {
            out.push(h[at(e, e)]);
            end = e;
            steps = 0;
            continue;
        }
        let pair = roots2(h[at(e - 1, e - 1)], h[at(e - 1, e)], h[at(e, e - 1)], h[at(e, e)]);
        if start + 1 == e {
            out.extend(pair);
            end = e - 1;
            steps = 0;
            continue;
        }
        steps += 1;
        if steps > 200 {
            return None;
        }
        // 右下の 2 × 2 の、下の角に近い固有値だけずらす（ときどき、わざと外して輪から抜ける）
        let corner = h[at(e, e)];
        let shift = if steps % 11 == 0 {
            add(corner, (abs(h[at(e, e - 1)]), 0.0))
        } else if abs(sub(pair[0], corner)) < abs(sub(pair[1], corner)) {
            pair[0]
        } else {
            pair[1]
        };
        for k in start..end {
            h[at(k, k)] = sub(h[at(k, k)], shift);
        }
        let mut turns = Vec::with_capacity(e - start);
        for k in start..e {
            let (x, y) = (h[at(k, k)], h[at(k + 1, k)]);
            let r = abs(x).hypot(abs(y));
            let (c, s) = if r == 0.0 { ((1.0, 0.0), (0.0, 0.0)) } else { (scale(x, 1.0 / r), scale(y, 1.0 / r)) };
            for j in k..end {
                let (p, q) = (h[at(k, j)], h[at(k + 1, j)]);
                h[at(k, j)] = add(mul(conj(c), p), mul(conj(s), q));
                h[at(k + 1, j)] = sub(mul(c, q), mul(s, p));
            }
            turns.push((c, s));
        }
        for (k, (c, s)) in turns.into_iter().enumerate().map(|(k, t)| (k + start, t)) {
            for i in start..(k + 2).min(end) {
                let (p, q) = (h[at(i, k)], h[at(i, k + 1)]);
                h[at(i, k)] = add(mul(p, c), mul(q, s));
                h[at(i, k + 1)] = sub(mul(q, conj(c)), mul(p, conj(s)));
            }
        }
        for k in start..end {
            h[at(k, k)] = add(h[at(k, k)], shift);
        }
    }
    Some(out)
}

fn div(a: Z, b: Z) -> Z {
    let d = abs(b);
    scale(mul(scale(a, 1.0 / d), scale(conj(b), 1.0 / d)), 1.0)
}

/// 2 × 2 の行列 (a, b; c, d) の固有値
fn roots2(a: Z, b: Z, c: Z, d: Z) -> [Z; 2] {
    let half = scale(sub(a, d), 0.5);
    let r = sqrt(add(mul(half, half), mul(b, c)));
    let mid = scale(add(a, d), 0.5);
    [add(mid, r), sub(mid, r)]
}

/// スペクトル半径（固有値の絶対値の最大）。決まらなければ NaN
pub fn spectral_radius(n: usize, a: &[Z]) -> f64 {
    eigenvalues(n, a).map_or(f64::NAN, |v| v.into_iter().map(abs).fold(0.0, f64::max))
}

/// 直交化の 1 段: `k` 番目のベクトルから、前の `onto` 番目の向きの射影を引いた
#[derive(Debug, Clone, PartialEq)]
pub struct Shed {
    /// 何番目のベクトルか（0 から）
    pub k: usize,
    /// 引いた射影の相手（0 から。残ったベクトルの番号）
    pub onto: usize,
    /// 引く前
    pub before: Vec<f64>,
    /// 引いた射影
    pub part: Vec<f64>,
    /// 引いた後
    pub after: Vec<f64>,
}

/// グラム・シュミットの直交化（長さは変えない）の段と、残ったベクトル（0 になったものは None）。
/// `zero[k]` が分かっていれば（有理数で確かめたとき）それを使い、無ければ残りが元の長さの $10^{-9}$ 倍以下を 0 とみなす
pub fn orthogonalize(vs: &[Vec<f64>], zero: Option<&[bool]>) -> (Vec<Shed>, Vec<Option<Vec<f64>>>) {
    let dot = |a: &[f64], b: &[f64]| a.iter().zip(b).map(|(x, y)| x * y).sum::<f64>();
    let mut steps = Vec::new();
    let mut left: Vec<Option<Vec<f64>>> = Vec::new();
    for (k, v) in vs.iter().enumerate() {
        let mut w = v.clone();
        for (j, q) in left.iter().enumerate() {
            let Some(q) = q else { continue };
            let c = dot(&w, q) / dot(q, q);
            let part: Vec<f64> = q.iter().map(|x| c * x).collect();
            let after: Vec<f64> = w.iter().zip(&part).map(|(x, p)| x - p).collect();
            steps.push(Shed { k, onto: j, before: w, part, after: after.clone() });
            w = after;
        }
        let gone = zero.and_then(|z| z.get(k).copied()).unwrap_or_else(|| dot(&w, &w).sqrt() <= 1e-9 * dot(v, v).sqrt());
        if gone {
            if let Some(last) = steps.last_mut().filter(|s| s.k == k) {
                last.after = vec![0.0; v.len()];
            }
        }
        left.push((!gone).then_some(w));
    }
    (steps, left)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn real(a: &[f64]) -> Vec<Z> {
        a.iter().map(|x| (*x, 0.0)).collect()
    }

    fn near(a: f64, b: f64) {
        assert!((a - b).abs() <= 1e-12 * b.abs().max(1.0), "{a} と {b}");
    }

    #[test]
    fn singular_values_of_known_matrices() {
        let s = singular_values(2, 2, &real(&[3.0, 0.0, 4.0, 5.0]));
        near(s[0], 45f64.sqrt());
        near(s[1], 5f64.sqrt());
        // 正方でない: (1,2,2) は長さ 3。縦でも横でも同じ
        near(singular_values(1, 3, &real(&[1.0, 2.0, 2.0]))[0], 3.0);
        near(singular_values(3, 1, &real(&[1.0, 2.0, 2.0]))[0], 3.0);
        // 階数 1 の 3 × 2
        let s = singular_values(3, 2, &real(&[1.0, 2.0, 2.0, 4.0, 2.0, 4.0]));
        near(s[0], 45f64.sqrt());
        assert!(s[1] < 1e-14, "{}", s[1]);
        // 複素数: (1, i; i, 1) は 2 つとも √2（直交する列）
        let s = singular_values(2, 2, &[(1.0, 0.0), (0.0, 1.0), (0.0, 1.0), (1.0, 0.0)]);
        near(s[0], 2f64.sqrt());
        near(s[1], 2f64.sqrt());
        assert!(singular_values(2, 2, &real(&[f64::NAN, 0.0, 0.0, 1.0]))[0].is_nan());
    }

    #[test]
    fn radii_of_known_matrices() {
        // 回転は 1、入れ替え 3 つの輪も 1、三角の行列は対角の最大
        near(spectral_radius(2, &real(&[0.0, -1.0, 1.0, 0.0])), 1.0);
        near(spectral_radius(3, &real(&[0.0, 0.0, 1.0, 1.0, 0.0, 0.0, 0.0, 1.0, 0.0])), 1.0);
        near(spectral_radius(3, &real(&[2.0, 5.0, 7.0, 0.0, -3.0, 1.0, 0.0, 0.0, 1.0])), 3.0);
        near(spectral_radius(1, &[(3.0, 4.0)]), 5.0);
        near(spectral_radius(2, &real(&[0.0; 4])), 0.0);
        // 1 だけの 4 × 4 は 4
        near(spectral_radius(4, &real(&[1.0; 16])), 4.0);
    }

    #[test]
    fn eigenvalues_add_up_and_multiply() {
        // 固有値の和 = 対角の和。積 = 行列式（三重対角なので、左上から 1 つずつ計算できる）
        let a = real(&[1.0, 2.0, 0.0, 0.0, 3.0, -1.0, 4.0, 0.0, 0.0, 1.0, 2.0, 5.0, 0.0, 0.0, 1.0, 3.0]);
        let v = eigenvalues(4, &a).unwrap();
        let s = v.iter().fold((0.0, 0.0), |s, z| add(s, *z));
        let p = v.iter().fold((1.0, 0.0), |s, z| mul(s, *z));
        near(s.0, 5.0);
        // det: D1=1, D2=−1−6=−7, D3=2·(−7)−4·1=−18, D4=3·(−18)−5·(−7)=−19
        assert!((p.0 + 19.0).abs() < 1e-11 && p.1.abs() < 1e-11, "{p:?}");
    }

    #[test]
    fn projections_are_taken_off_one_by_one() {
        let (steps, left) = orthogonalize(&[vec![1.0, 1.0], vec![2.0, 0.0], vec![3.0, 1.0]], None);
        assert_eq!(steps[0], Shed { k: 1, onto: 0, before: vec![2.0, 0.0], part: vec![1.0, 1.0], after: vec![1.0, -1.0] });
        assert_eq!(left, [Some(vec![1.0, 1.0]), Some(vec![1.0, -1.0]), None]);
        assert_eq!(steps.len(), 3);
        assert_eq!(steps[2].after, [0.0, 0.0]);
        // 0 のベクトルは、引く相手が無くても 0
        assert_eq!(orthogonalize(&[vec![0.0, 0.0]], None).1, [None]);
    }
}
