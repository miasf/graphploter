//! 2D の格子の値 `f`（m × m 個）を見て回る所。曲線の通る辺・0 に接する所は格子のごく一部なのに、1 点ずつ割り算と分かれ道で調べていたので、
//! 条件の多い集合（300 個の円の合併）では、条件ごとのこの走査が時間の 4 割だった。
//! ここでは、行ごとに「調べる見込みのある点」の印をまとめて付け、印のある点だけを元の条件で調べる（印は広めに付けるので、答えは変わらない）。
//! 呼ぶ順は、1 点ずつ見ていたときと同じ

/// 印のある番号を、小さい順に。`f` が偽を返したらやめて偽
fn each_marked(mask: &[u8], mut f: impl FnMut(usize, u8) -> bool) -> bool {
    for (c, eight) in mask.chunks(8).enumerate() {
        if eight.iter().fold(0, |a, b| a | b) == 0 {
            continue;
        }
        for (i, &b) in eight.iter().enumerate() {
            if b != 0 && !f(8 * c + i, b) {
                return false;
            }
        }
    }
    true
}

/// 格子の点の座標（横は行ごとに同じ列、縦は行の中で同じ数）
pub(super) fn nodes(m: usize, x: impl Fn(usize) -> f64, y: impl Fn(usize) -> f64) -> (Vec<f64>, Vec<f64>) {
    let row: Vec<f64> = (0..m).map(x).collect();
    let (mut xs, mut ys) = (Vec::with_capacity(m * m), Vec::with_capacity(m * m));
    for j in 0..m {
        xs.extend_from_slice(&row);
        ys.resize((j + 1) * m, y(j));
    }
    (xs, ys)
}

/// 両端の符号（F < 0 か）が違い、両端とも有限な辺。`hit(始点, 向き（0: 横, 1: 縦）)` を、始点の順に、横から
pub(super) fn sign_edges(f: &[f64], m: usize, mut hit: impl FnMut(usize, usize)) {
    let mut mask = vec![0u8; m];
    for j in 0..m {
        let row = &f[j * m..(j + 1) * m];
        for ((o, a), b) in mask.iter_mut().zip(row).zip(&row[1..]) {
            *o = u8::from((*a < 0.0) != (*b < 0.0));
        }
        mask[m - 1] = 0;
        if j + 1 < m {
            for ((o, a), b) in mask.iter_mut().zip(row).zip(&f[(j + 1) * m..]) {
                *o |= u8::from((*a < 0.0) != (*b < 0.0)) << 1;
            }
        }
        each_marked(&mask, |i, b| {
            let k = j * m + i;
            for (dir, to) in [(0, k + 1), (1, k + m)] {
                if b >> dir & 1 == 1 && f[k].is_finite() && f[to].is_finite() {
                    hit(k, dir);
                }
            }
            true
        });
    }
}

/// `step` 離れた 4 点 a, b, c, d（b が番号 k）で |b| < |a|・|c| < |d| の辺。`hit(k)` を行の順に。偽を返したらやめて偽
pub(super) fn valley_edges(f: &[f64], m: usize, dir: usize, mut hit: impl FnMut(usize) -> bool) -> bool {
    let step = if dir == 0 { 1 } else { m };
    let (rows, from, to) = if dir == 0 { (0..m, 1, m.saturating_sub(2)) } else { (1..m.saturating_sub(2), 0, m) };
    if to <= from {
        return true;
    }
    let n = to - from;
    let mut mask = vec![0u8; n];
    for j in rows {
        let k = j * m + from;
        let (a, b, c, d) = (&f[k - step..][..n], &f[k..][..n], &f[k + step..][..n], &f[k + 2 * step..][..n]);
        for i in 0..n {
            mask[i] = u8::from(b[i].abs() < a[i].abs()) & u8::from(c[i].abs() < d[i].abs()) & u8::from((a[i] > 0.0) == (d[i] > 0.0));
        }
        if !each_marked(&mask, |i, _| hit(k + i)) {
            return false;
        }
    }
    true
}

/// |F| が上下左右の 4 点のどれよりも小さい、内側の格子点。`hit(i, j)` を行の順に。偽を返したらやめる
pub(super) fn valley_nodes(f: &[f64], m: usize, mut hit: impl FnMut(usize, usize) -> bool) {
    if m < 3 {
        return;
    }
    let n = m - 2;
    let mut mask = vec![0u8; n];
    for j in 1..m - 1 {
        let k = j * m + 1;
        let (c, l, r, u, d) = (&f[k..][..n], &f[k - 1..][..n], &f[k + 1..][..n], &f[k - m..][..n], &f[k + m..][..n]);
        for i in 0..n {
            let v = c[i].abs();
            mask[i] = u8::from(l[i].abs() > v) & u8::from(r[i].abs() > v) & u8::from(u[i].abs() > v) & u8::from(d[i].abs() > v);
        }
        if !each_marked(&mask, |i, _| hit(i + 1, j)) {
            return;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 1 点ずつ見る、元の決まりのままの数え方と比べる（±0・NaN・±∞ を混ぜた、でたらめな格子）
    #[test]
    fn same_as_looking_one_by_one() {
        let mut seed = 7u64;
        let mut next = || {
            seed = seed.wrapping_mul(0x5851_F42D_4C95_7F2D).wrapping_add(0x1405_7B7E_F767_814F);
            seed >> 40
        };
        for m in [3usize, 4, 5, 9, 17, 40] {
            for _ in 0..40 {
                let f: Vec<f64> = (0..m * m)
                    .map(|_| match next() % 23 {
                        0 => 0.0,
                        1 => -0.0,
                        2 => f64::NAN,
                        3 => f64::INFINITY,
                        4 => f64::NEG_INFINITY,
                        v => (next() % 9) as f64 - 4.0 + v as f64 / 64.0,
                    })
                    .collect();
                let mut want = Vec::new();
                for k in 0..m * m {
                    for (dir, to) in [(0, (k % m + 1 < m).then_some(k + 1)), (1, (k / m + 1 < m).then_some(k + m))] {
                        let Some(to) = to else { continue };
                        if (f[k] < 0.0) != (f[to] < 0.0) && f[k].is_finite() && f[to].is_finite() {
                            want.push((k, dir));
                        }
                    }
                }
                let mut got = Vec::new();
                sign_edges(&f, m, |k, dir| got.push((k, dir)));
                assert_eq!(got, want);
                for dir in 0..2 {
                    let step = if dir == 0 { 1 } else { m };
                    let real = |k: usize| {
                        let [a, b, c, d] = [f[k - step], f[k], f[k + step], f[k + 2 * step]];
                        let s = a.signum();
                        b.abs() < a.abs() && c.abs() < d.abs() && a.is_finite() && d.is_finite() && d * s > 0.0 && b * s >= 0.0 && c * s >= 0.0
                    };
                    let inner = 1..m - 2;
                    let (rows, cols) = if dir == 0 { (0..m, inner) } else { (inner, 0..m) };
                    let want: Vec<usize> = rows.flat_map(|j| cols.clone().map(move |i| j * m + i)).filter(|k| real(*k)).collect();
                    let mut got = Vec::new();
                    valley_edges(&f, m, dir, |k| {
                        got.push(k);
                        true
                    });
                    got.retain(|k| real(*k));
                    assert_eq!(got, want);
                }
                let around = |k: usize| [k - m - 1, k - m, k - m + 1, k - 1, k + 1, k + m - 1, k + m, k + m + 1].iter().all(|&q| f[q].abs() > f[k].abs());
                let want: Vec<usize> = (1..m - 1).flat_map(|j| (1..m - 1).map(move |i| j * m + i)).filter(|k| around(*k)).collect();
                let mut got = Vec::new();
                valley_nodes(&f, m, |i, j| {
                    got.push(j * m + i);
                    true
                });
                got.retain(|k| around(*k));
                assert_eq!(got, want);
            }
        }
    }
}
