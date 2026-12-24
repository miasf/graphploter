//! 大きさが数の行列の、正確な行列式と階数。成分は整数（分数の行は、使う側が分母を払う）。
//!
//! 62 ビットまでの素数ごとに掃き出し、アダマールの上限を超えるまで素数を足す。余りから 1 つの整数を組み立てるのは、桁の多い整数を持つ使う側。
//! 分数を作らない消去より、途中の数が大きくならないぶん速い（200 次の小さい整数で 1 秒以内）

/// 余りの掛け算を割り算なしで行う数（モンゴメリの形。m は奇数で 2^62 未満）
struct Field {
    m: u64,
    /// $-m^{-1}\bmod2^{64}$
    inv: u64,
    /// $2^{128}\bmod m$
    r2: u64,
}

impl Field {
    fn new(m: u64) -> Field {
        let inv = (0..6).fold(m, |x, _| x.wrapping_mul(2u64.wrapping_sub(m.wrapping_mul(x))));
        let r = ((1u128 << 64) % m as u128) as u64;
        Field { m, inv: inv.wrapping_neg(), r2: (r as u128 * r as u128 % m as u128) as u64 }
    }

    #[inline]
    fn mul(&self, a: u64, b: u64) -> u64 {
        let t = a as u128 * b as u128;
        let q = (t as u64).wrapping_mul(self.inv);
        let r = ((t + q as u128 * self.m as u128) >> 64) as u64;
        if r >= self.m { r - self.m } else { r }
    }

    fn enter(&self, v: i128) -> u64 {
        self.mul(v.rem_euclid(self.m as i128) as u64, self.r2)
    }

    fn pow(&self, mut a: u64, mut k: u64) -> u64 {
        let mut out = self.enter(1);
        while k > 0 {
            if k & 1 == 1 {
                out = self.mul(out, a);
            }
            a = self.mul(a, a);
            k >>= 1;
        }
        out
    }
}

/// 奇数 m が素数か（64 ビットまで正しい）
pub fn is_prime(m: u64) -> bool {
    const SMALL: [u64; 12] = [2, 3, 5, 7, 11, 13, 17, 19, 23, 29, 31, 37];
    if m < 2 || SMALL.iter().any(|p| m % p == 0) {
        return SMALL.contains(&m);
    }
    let (s, d) = ((m - 1).trailing_zeros(), (m - 1) >> (m - 1).trailing_zeros());
    SMALL.iter().all(|a| {
        let mut x = super::pow_mod(*a, d as u128, m);
        x == 1
            || (0..s).any(|_| {
                let hit = x == m - 1;
                x = super::mul_mod(x, x, m);
                hit
            })
    })
}

/// 掃き出して、(行列式の余り, 階数)
fn sweep(a: &[i128], rows: usize, cols: usize, m: u64) -> (u64, usize) {
    let f = Field::new(m);
    let mut a: Vec<u64> = a.iter().map(|v| f.enter(*v)).collect();
    let mut det = f.enter(1);
    let mut rank = 0;
    for c in 0..cols {
        let Some(r) = (rank..rows).find(|r| a[r * cols + c] != 0) else {
            det = 0;
            continue;
        };
        if r != rank {
            (c..cols).for_each(|k| a.swap(r * cols + k, rank * cols + k));
            det = if det == 0 { 0 } else { m - det };
        }
        let lead = a[rank * cols + c];
        det = f.mul(det, lead);
        let inv = f.pow(lead, m - 2);
        let (top, below) = a.split_at_mut((rank + 1) * cols);
        let top = &top[rank * cols + c + 1..];
        for row in below.chunks_exact_mut(cols) {
            let k = f.mul(row[c], inv);
            if k == 0 {
                continue;
            }
            let k = m - k;
            for (x, y) in row[c + 1..].iter_mut().zip(top) {
                let v = *x + f.mul(k, *y);
                *x = if v >= m { v - m } else { v };
            }
            row[c] = 0;
        }
        rank += 1;
        if rank == rows {
            break;
        }
    }
    (f.mul(det, 1), rank)
}

/// 途中の計算（素数 1 つずつ進める。使う側が時計を見て区切れるように）
pub struct Work {
    a: Vec<i128>,
    n: usize,
    /// 値の絶対値の 2 を底とする対数の上限（アダマール。行と列の小さいほう）
    bits: f64,
    next: u64,
    /// (素数, 行列式の余り)
    pub parts: Vec<(u64, u64)>,
}

impl Work {
    pub fn new(a: Vec<i128>, n: usize) -> Work {
        let norm = |at: &dyn Fn(usize, usize) -> i128| (0..n).map(|i| ((0..n).map(|j| (at(i, j) as f64).powi(2)).sum::<f64>().sqrt()).max(1.0).log2()).sum::<f64>();
        let bits = norm(&|i, j| a[i * n + j]).min(norm(&|i, j| a[j * n + i]));
        Work { a, n, bits, next: (1 << 61) - 1, parts: Vec::new() }
    }

    /// 要る素数の数
    pub fn needed(&self) -> usize {
        // 符号のぶん 1 ビットと、丸めの余裕
        ((self.bits + 3.0) / 60.99).floor() as usize + 1
    }

    pub fn done(&self) -> bool {
        self.parts.len() >= self.needed()
    }

    /// 次に使う素数
    pub fn prime(&mut self) -> u64 {
        while !is_prime(self.next) {
            self.next -= 2;
        }
        self.next
    }

    /// 素数 1 つ分進める。余りが分かっていれば `known`（[`Work::prime`] で割った余り）
    pub fn step(&mut self, known: Option<u64>) {
        let m = self.prime();
        self.next -= 2;
        self.parts.push((m, known.unwrap_or_else(|| sweep(&self.a, self.n, self.n, m).0)));
    }
}

/// 階数の下の端（素数で割った余りの階数。元の行列の階数は、これより小さくならない）
pub fn rank_at_least(a: &[i128], rows: usize, cols: usize) -> usize {
    sweep(a, rows, cols, (1 << 61) - 1).1
}
