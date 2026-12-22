//! 番号で引ける乱数（文書 25 の FV1）: 種・名前・番号・標本の番号・引く回数から、直に 1 つの数を作る。
//!
//! 呼ぶ順番に依らない（同じ組なら、どの行の、どの Σ・数列の中でも同じ値）。前の値を順に引く作りにはしない

/// `splitmix64` の混ぜ方（64 ビットの 1 対 1 の写像）
fn mix(z: u64) -> u64 {
    let z = z.wrapping_add(0x9E37_79B9_7F4A_7C15);
    let z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    let z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^ (z >> 31)
}

/// 種・名前・番号・標本の番号・引く回数（棄却法で引き直すときに増やす）から直に 1 つの、$(0, 1)$ の一様な数。
/// 刻みは $2^{-52}$ で、両端の 0 と 1 にはならない（$\ln u$ がいつも有限）
pub fn unit(seed: u64, name: u64, index: i64, sample: u64, draw: u32) -> f64 {
    // 1 つ混ぜるごとに次を足すので、（番号 1, 標本 2）と（番号 2, 標本 1）のような入れ替えも別の値になる
    let h = [name, index as u64, sample, draw as u64].iter().fold(mix(seed), |h, &v| mix(h ^ mix(v)));
    ((h >> 12) as f64 + 0.5) / (1u64 << 52) as f64
}

/// 名前の番号（52 ビット。`f64` に入れても桁が落ちない）
pub fn name_id(name: &str) -> u64 {
    name.bytes().fold(0xCBF2_9CE4_8422_2325, |h, b| mix(h ^ b as u64)) >> 12
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_same_key_gives_the_same_number() {
        let a: Vec<f64> = (0..1000).map(|s| unit(3, name_id("X"), 5, s, 0)).collect();
        // 逆の順に引いても、間を飛ばしても同じ
        assert!((0..1000).rev().all(|s| unit(3, name_id("X"), 5, s, 0).to_bits() == a[s as usize].to_bits()));
        assert!(a.iter().all(|u| *u > 0.0 && *u < 1.0));
    }

    #[test]
    fn every_part_of_the_key_matters() {
        // 種・名前・番号・標本・回数のどれか 1 つを変えた列、番号と標本を入れ替えた列は、互いに相関が無い
        let x = name_id("X");
        let n = 20_000u64;
        type Key = Box<dyn Fn(u64) -> f64>;
        let columns: Vec<Key> = vec![
            Box::new(move |s| unit(1, x, 1, s, 0)),
            Box::new(move |s| unit(2, x, 1, s, 0)),
            Box::new(move |s| unit(1, name_id("Y"), 1, s, 0)),
            Box::new(move |s| unit(1, name_id("X1"), 1, s, 0)),
            Box::new(move |s| unit(1, x, 2, s, 0)),
            Box::new(move |s| unit(1, x, -1, s, 0)),
            Box::new(move |s| unit(1, x, s as i64, 1, 0)),
            Box::new(move |s| unit(1, x, 1, s, 1)),
            Box::new(move |s| unit(1, x, 1, s + 1, 0)),
        ];
        let cols: Vec<Vec<f64>> = columns.iter().map(|f| (0..n).map(f).collect()).collect();
        for (i, a) in cols.iter().enumerate() {
            let mean = a.iter().sum::<f64>() / n as f64;
            let se = (1.0 / 12.0 / n as f64).sqrt();
            assert!((mean - 0.5).abs() < 4.0 * se, "{i}: {mean}");
            for (j, b) in cols.iter().enumerate().skip(i + 1) {
                let r = 12.0 * a.iter().zip(b).map(|(p, q)| (p - 0.5) * (q - 0.5)).sum::<f64>() / n as f64;
                assert!(r.abs() < 4.5 / (n as f64).sqrt(), "{i} と {j} の相関 {r}");
            }
        }
    }

    #[test]
    fn the_numbers_fill_the_interval_evenly() {
        // 100 等分のカイ二乗（自由度 99。平均 99、標準偏差 14）
        let n = 100_000u64;
        let mut count = [0.0f64; 100];
        for s in 0..n {
            count[(unit(9, 9, 9, s, 0) * 100.0) as usize] += 1.0;
        }
        let e = n as f64 / 100.0;
        let chi: f64 = count.iter().map(|c| (c - e) * (c - e) / e).sum();
        assert!((40.0..160.0).contains(&chi), "{chi}");
    }
}
