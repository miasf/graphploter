//! 体を変えたときの根の集合 $V_K(f)$（$K=\mathbb Q,\mathbb R,\mathbb C,\mathbb F_p$）。$f$ は 1 変数で、係数は有理数。
//!
//! 有理数の根は、分母を払った整数の係数の約数の比を全部試す。実数の根の数は符号の変わり方（スツルム）で、複素数の根は重なりを除いた式で求める。

use super::numbers::{divrem, mul, Poly, Q};
use super::ring::is_prime;

/// 次数の上限
const DEGREE: usize = 12;

#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Roots {
    /// 書いた式の文
    pub text: String,
    /// 書いた体: 'ℚ'・'ℝ'・'ℂ'・'F'
    pub field: char,
    /// 図に並べる $\mathbb F_p$ の $p$
    pub p: u64,
    /// 整数にそろえた係数（低い次数から）
    pub whole: Vec<i128>,
    pub rational: Vec<Q>,
    /// 実数の根（小さい順）
    pub real: Vec<f64>,
    pub complex: Vec<[f64; 2]>,
    /// 根の文（複素数の並びと同じ順）
    pub names: Vec<String>,
}

fn derivative(a: &[Q]) -> Option<Poly> {
    a.iter().enumerate().skip(1).map(|(k, c)| c.mul(Q(k as i128, 1))).collect()
}

fn gcd(a: &[Q], b: &[Q]) -> Option<Poly> {
    let (mut a, mut b) = (a.to_vec(), b.to_vec());
    while !b.is_empty() {
        let mut r = divrem(&a, &b)?.1;
        if let Some(l) = r.last().and_then(|c| c.inv()) {
            r = mul(&r, &[l])?;
        }
        (a, b) = (b, r);
    }
    Some(a)
}

/// 分母を払い、共通の約数で割った整数の係数
fn whole(f: &[Q]) -> Option<Vec<i128>> {
    let g = super::numbers::gcd;
    let d = f.iter().try_fold(1i128, |s, c| (s / g(s, c.1).max(1)).checked_mul(c.1))?;
    let v: Vec<i128> = f.iter().map(|c| c.0.checked_mul(d / c.1)).collect::<Option<_>>()?;
    let k = v.iter().fold(0, |s, c| g(s, *c)).max(1);
    Some(v.into_iter().map(|c| c / k).collect())
}

fn at(f: &[Q], x: Q) -> Option<Q> {
    f.iter().rev().try_fold(Q::ZERO, |s, c| s.mul(x)?.add(*c))
}

fn divisors(n: i128) -> Option<Vec<i128>> {
    let n = n.abs();
    if n > 1_000_000_000_000 {
        return None;
    }
    let mut out = Vec::new();
    let mut d = 1;
    while d * d <= n {
        if n % d == 0 {
            out.push(d);
            if d * d != n {
                out.push(n / d);
            }
        }
        d += 1;
    }
    Some(out)
}

/// $\mathbb R$ の全体での、符号の変わる数の差（重なりの無い $f$ の実数の根の数）
fn sturm(f: &[Q]) -> Option<usize> {
    let mut chain = vec![f.to_vec(), derivative(f)?];
    while chain[chain.len() - 1].len() > 1 {
        let n = chain.len();
        let r = divrem(&chain[n - 2], &chain[n - 1])?.1;
        if r.is_empty() {
            break;
        }
        // 正の数を掛けても符号は変わらない（桁をそろえて、大きくなりすぎないように）
        let l = r[r.len() - 1];
        chain.push(mul(&r, &[Q::new(-l.1, l.0.abs())])?);
    }
    let changes = |low: bool| {
        let signs: Vec<i128> = chain.iter().map(|c| { let s = c[c.len() - 1].0.signum(); if low && c.len() % 2 == 0 { -s } else { s } }).collect();
        signs.windows(2).filter(|w| w[0] != w[1]).count()
    };
    changes(true).checked_sub(changes(false))
}

type C = num_complex::Complex64;

/// 重なりの無い式の、複素数の根（同時反復）
fn numeric(f: &[f64]) -> Vec<C> {
    let n = f.len() - 1;
    let lead = f[n];
    let value = |z: C| f.iter().rev().fold(C::new(0.0, 0.0), |s, c| s * z + c / lead);
    let size = 1.0 + f[..n].iter().map(|c| (c / lead).abs()).fold(0.0, f64::max);
    let mut z: Vec<C> = (0..n).map(|k| C::from_polar(size.min(4.0), 0.4 + std::f64::consts::TAU * k as f64 / n as f64)).collect();
    for _ in 0..2000 {
        let mut moved: f64 = 0.0;
        for i in 0..n {
            let d = (0..n).filter(|j| *j != i).fold(C::new(1.0, 0.0), |s, j| s * (z[i] - z[j]));
            let step = value(z[i]) / d;
            if step.is_finite() {
                z[i] -= step;
                moved = moved.max(step.norm());
            }
        }
        if moved < 1e-15 {
            break;
        }
    }
    z
}

impl Roots {
    /// 係数（低い次数から）の根。次数が高すぎる・桁が大きすぎるときは、理由の文
    pub(super) fn new(f: &[Q], text: String, field: char, p: u64) -> Result<Roots, String> {
        let big = || "計算が大きすぎます（係数の桁が多すぎます）".to_string();
        if f.len() < 2 {
            return Err(if f.is_empty() { "0 の根は、体のすべての元です".into() } else { "0 でない定数には、根がありません".into() });
        }
        if f.len() > DEGREE + 1 {
            return Err(format!("V(f) の f は、{DEGREE} 次までにしてください"));
        }
        let g = gcd(f, &derivative(f).ok_or_else(big)?).ok_or_else(big)?;
        let mut simple = divrem(f, &g).ok_or_else(big)?.0;
        let ints = whole(&simple).ok_or_else(big)?;
        let count = sturm(&simple).ok_or_else(big)?;
        let low = ints.iter().position(|c| *c != 0).unwrap_or(0);
        let mut rational = if low > 0 { vec![Q::ZERO] } else { Vec::new() };
        for n in divisors(ints[low]).ok_or_else(big)? {
            for d in divisors(ints[ints.len() - 1]).ok_or_else(big)? {
                for x in [Q::new(n, d), Q::new(-n, d)] {
                    if !rational.contains(&x) && at(&simple, x).is_some_and(|v| v.0 == 0) {
                        rational.push(x);
                    }
                }
            }
        }
        rational.sort_by(|a, b| a.f().total_cmp(&b.f()));
        for x in &rational {
            simple = divrem(&simple, &[x.neg(), Q::ONE]).ok_or_else(big)?.0;
        }
        let mut all: Vec<([f64; 2], String)> = rational.iter().map(|x| ([x.f(), 0.0], x.text())).collect();
        let more = count - rational.len();
        if simple.len() == 3 {
            // (−b ± √D)/2a
            let i = whole(&simple).ok_or_else(big)?;
            let d = i[1] * i[1] - 4 * i[0] * i[2];
            let [lo, hi] = quadratic(&i, d);
            all.extend([lo, hi]);
        } else if simple.len() > 1 {
            let mut z = numeric(&simple.iter().map(|c| c.f()).collect::<Vec<f64>>());
            // 実数の根の数は分かっているので、虚部の小さい順にその数だけ
            z.sort_by(|a, b| a.im.abs().total_cmp(&b.im.abs()));
            for (k, c) in z.iter().enumerate() {
                let v = if k < more { [c.re, 0.0] } else { [c.re, c.im] };
                all.push((v, decimal(v)));
            }
        }
        all.sort_by(|a, b| a.0[0].total_cmp(&b.0[0]).then(a.0[1].total_cmp(&b.0[1])));
        let real = all.iter().filter(|x| x.0[1] == 0.0).map(|x| x.0[0]).collect();
        Ok(Roots { text, field, p, whole: whole(f).ok_or_else(big)?, rational, real, complex: all.iter().map(|x| x.0).collect(), names: all.into_iter().map(|x| x.1).collect() })
    }

    /// $\mathbb F_p$ の根。係数の分母は払ってあるので、いつも読める
    pub fn modulo(&self, p: u64) -> Vec<u64> {
        let n = i128::from(p);
        (0..p).filter(|x| self.whole.iter().rev().fold(0i128, |s, c| (s * i128::from(*x) + c).rem_euclid(n)) == 0).collect()
    }

    /// 書いた体での根の文の並び
    pub fn listed(&self) -> Vec<String> {
        match self.field {
            'ℚ' => self.rational.iter().map(|x| x.text()).collect(),
            'ℝ' => self.complex.iter().zip(&self.names).filter(|x| x.0[1] == 0.0).map(|x| x.1.clone()).collect(),
            'ℂ' => self.names.clone(),
            _ => self.modulo(self.p).iter().map(u64::to_string).collect(),
        }
    }

    /// ▶ で動かす素数: `p` までの、終わりの 12 個
    pub fn primes(p: u64) -> Vec<u64> {
        let mut v: Vec<u64> = (2..=p).rev().filter(|q| is_prime(*q)).take(12).collect();
        v.reverse();
        v
    }
}

/// 整数の係数の 2 次式の根 $(-b\pm\sqrt D)/2a$（$D$ は平方数でない）
fn quadratic(i: &[i128], d: i128) -> [([f64; 2], String); 2] {
    // √D = m√k
    let (mut k, mut m) = (d.abs(), 1i128);
    let mut q = 2;
    while q * q <= k && q < 10_000 {
        while k % (q * q) == 0 {
            k /= q * q;
            m *= q;
        }
        q += 1;
    }
    let a = Q::new(-i[1], 2 * i[2]);
    let b = Q::new(m, 2 * i[2].abs());
    let size = (d.abs() as f64).sqrt() / (2 * i[2].abs()) as f64;
    let sign = if d < 0 { "i" } else { "" };
    let body = |b: Q| {
        let root = if k == 1 { String::new() } else { format!("√{k}") };
        let n = if b.0 == 1 && !(root.is_empty() && sign.is_empty()) { String::new() } else { b.0.to_string() };
        let top = format!("{n}{root}{sign}");
        if b.1 == 1 { top } else { format!("{top}/{}", b.1) }
    };
    let made = |up: bool| {
        let t = body(b);
        let text = match (a.0, up) {
            (0, true) => t,
            (0, false) => format!("−{t}"),
            (_, true) => format!("{} + {t}", a.text()),
            (_, false) => format!("{} − {t}", a.text()),
        };
        let s = if up { size } else { -size };
        (if d < 0 { [a.f(), s] } else { [a.f() + s, 0.0] }, text)
    };
    [made(false), made(true)]
}

fn decimal([x, y]: [f64; 2]) -> String {
    let n = |v: f64| format!("{v:.4}").trim_end_matches('0').trim_end_matches('.').replace('-', "−");
    if y == 0.0 { format!("{}…", n(x)) } else { format!("{} {} {}i…", n(x), if y < 0.0 { "−" } else { "+" }, n(y.abs())) }
}

/// $x^2-2$ の文
pub(super) fn text(f: &[i128], letter: &str) -> String {
    let q: Poly = f.iter().map(|c| Q(*c, 1)).collect();
    super::numbers::poly_text(&q, letter)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn of(f: &[i128], field: char, p: u64) -> Roots {
        Roots::new(&f.iter().map(|c| Q(*c, 1)).collect::<Vec<_>>(), String::new(), field, p).unwrap()
    }

    #[test]
    fn the_field_changes_the_roots() {
        // x²−2・x²+1・x³−2・(x−1)²(2x+3)
        for (f, q, r, c, f5, f7) in [
            (vec![-2, 0, 1], 0, 2, 2, vec![], vec![3, 4]),
            (vec![1, 0, 1], 0, 0, 2, vec![2, 3], vec![]),
            (vec![-2, 0, 0, 1], 0, 1, 3, vec![3], vec![]),
            (vec![3, -4, -1, 2], 2, 2, 2, vec![1], vec![1, 2]),
            (vec![0, 0, 1], 1, 1, 1, vec![0], vec![0]),
        ] {
            let v = of(&f, 'ℚ', 5);
            assert_eq!((v.rational.len(), v.real.len(), v.complex.len()), (q, r, c), "{f:?}");
            assert_eq!((v.modulo(5), v.modulo(7)), (f5, f7), "{f:?}");
        }
        assert_eq!(of(&[-2, 0, 1], 'ℝ', 5).listed(), ["−√2", "√2"]);
        assert_eq!(of(&[1, 0, 1], 'ℂ', 5).listed(), ["−i", "i"]);
        assert_eq!(of(&[1, 1, 1], 'ℂ', 5).listed(), ["−1/2 − √3i/2", "−1/2 + √3i/2"]);
        assert_eq!(of(&[-1, -1, 1], 'ℝ', 5).listed(), ["1/2 − √5/2", "1/2 + √5/2"]);
    }
}
