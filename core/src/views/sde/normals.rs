//! ブラウン運動を作る標準正規分布の値を、コマをまたいで持ち越す（`docs/perf/frames.md`）。
//!
//! 道の細かい所は、種・名前・時刻・標本の番号だけで決まり、係数や初めの値のスライダーには依らない。スライダーを動かすたびに、
//! 同じ乱数と、その対数・平方根・余弦を計算し直していた。値は初めて使うときに計算する（使わない番号の分は計算しない）。

use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::rc::Rc;

/// 覚えておく値の数（1 つ 8 バイト）。超えたら全部忘れて、また計算する（値は変わらない）
const KEEP: usize = 1 << 21;

/// 種・名前・時刻の整数・初めの標本の番号・標本の数・刻みの段
type Key = (u64, u64, i64, usize, usize, u32);

/// 1 つの時刻の間の値。標本ごとに 2^段 個。まだ計算していない所は NaN
pub(super) struct Normals {
    key: Key,
    values: Vec<Cell<f64>>,
}

#[derive(Default)]
struct Kept {
    tables: HashMap<Key, Rc<Normals>>,
    count: usize,
}

thread_local! {
    static KEPT: RefCell<Kept> = RefCell::default();
}

pub(super) fn table(seed: u64, name: u64, unit: i64, base: usize, size: usize, fine: u32) -> Rc<Normals> {
    let key = (seed, name, unit, base, size, fine);
    KEPT.with(|k| {
        let mut k = k.borrow_mut();
        if let Some(t) = k.tables.get(&key) {
            return t.clone();
        }
        let n = size << fine;
        let new = Rc::new(Normals { key, values: vec![Cell::new(f64::NAN); n] });
        if k.count + n > KEEP {
            *k = Kept::default();
        }
        if n <= KEEP {
            k.count += n;
            k.tables.insert(key, new.clone());
        }
        new
    })
}

impl Normals {
    /// `i` 番目の標本の、`k` 番目の値
    pub(super) fn at(&self, i: usize, k: u32) -> f64 {
        let (seed, name, unit, base, _, fine) = self.key;
        let cell = &self.values[(i << fine) + k as usize];
        if cell.get().is_nan() {
            let sample = (base + i) as u64;
            let u = fieldnum::rng::unit(seed, name, unit, sample, 2 * k);
            let v = fieldnum::rng::unit(seed, name, unit, sample, 2 * k + 1);
            cell.set((-2.0 * u.ln()).sqrt() * (std::f64::consts::TAU * v).cos());
        }
        cell.get()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn same_values_in_any_order() {
        let all = |t: &Normals| (0..5).flat_map(|i| (0..16).map(move |k| (i, k))).map(|(i, k)| t.at(i, k).to_bits()).collect::<Vec<_>>();
        let first = all(&table(3, 7, 2, 10, 5, 4));
        // 2 度目・途中から始まる標本・逆の順
        assert_eq!(all(&table(3, 7, 2, 10, 5, 4)), first);
        let late = table(3, 7, 2, 12, 3, 4);
        assert!((0..3).rev().all(|i| (0..16).rev().all(|k| late.at(i, k).to_bits() == first[(i + 2) * 16 + k as usize])));
        // 種・名前・時刻が違えば別の値
        for other in [table(4, 7, 2, 10, 5, 4), table(3, 8, 2, 10, 5, 4), table(3, 7, 3, 10, 5, 4)] {
            assert!(all(&other).iter().zip(&first).all(|(a, b)| a != b));
        }
    }
}
