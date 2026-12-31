//! 数論の関数（文書 36 の RG3）: メビウスの $\mu$・フォン・マンゴルトの $\Lambda$・約数の累乗の和 $\sigma_k$・素因数の個数 $\omega$, $\Omega$・
//! 素数の個数 $\pi_{\mathbb P}(x)$・ルジャンドルとヤコビの記号。どれも整数の引数でだけ値がある（$\pi_{\mathbb P}$ は実数の引数の階段）。
//!
//! - 素因数分解（[`factor`]）は、小さい数なら最小の素因数の表（ふるい。[`least_factors`]）を引き、大きい数は試し割りとポラードの ρ 法。
//!   表は、続けて何度も聞かれたとき（$\sum_{n\le x}\mu(n)$ のグラフ）だけ、聞かれた大きさの 2 の累乗まで作る
//! - $\pi_{\mathbb P}(x)$ は、$2^{22}$ までは表、その先は $n^{3/4}$ の時間の数え上げ（[`count_primes`]）
//! - 教科書の 1 文字の書き方 $\varphi(n)$・$\mu(n)$・$d(n)$ などの読みは [`letter`]（解析器が形を見て、展開の段が、同じ名前の行・スライダー・
//!   測度が無いことを確かめる）。引数が整数の式（[`integer_shape`]）のときだけ

use crate::functions::Func;
use crate::parser::{BinOp, Expr};
use std::cell::Cell;
use std::sync::{Arc, Mutex, PoisonError};

/// 表（最小の素因数・素数の個数）を作る大きさの上限。超えた数は、1 つずつ計算する
const TABLE_MAX: u64 = 1 << 22;
/// 表の大きさの下限
const TABLE_MIN: u64 = 1 << 12;
/// 表に無い数をこの回数聞かれたら、表を広げる
const ASKED: u32 = 64;
/// $\pi_{\mathbb P}(x)$ を計算する x の上限（この先は数え上げが数秒を超える。値なし）
const COUNT_MAX: f64 = 1e12;

static LEAST: Mutex<Option<Arc<Vec<u32>>>> = Mutex::new(None);
static COUNTS: Mutex<Option<Arc<Vec<u32>>>> = Mutex::new(None);

thread_local! {
    /// 表に無い数を聞かれた回数
    static MISSES: Cell<u32> = const { Cell::new(0) };
    /// 表を引くための写し（頼みのたびに鍵を取らない）
    static MINE: std::cell::RefCell<Option<Arc<Vec<u32>>>> = const { std::cell::RefCell::new(None) };
    /// 大きい x の素数の個数の覚え（$\lfloor x\rfloor$ の小さい順）
    static FAR: std::cell::RefCell<std::collections::BTreeMap<u64, u64>> = const { std::cell::RefCell::new(std::collections::BTreeMap::new()) };
}

/// `n` 以上の表の大きさ（2 の累乗）
fn table_size(n: u64) -> usize {
    n.max(TABLE_MIN).next_power_of_two().min(TABLE_MAX) as usize
}

/// 0 〜 `size` の最小の素因数（0 と 1 は 0）
fn sieve_least(size: usize) -> Vec<u32> {
    let mut least = vec![0u32; size + 1];
    let mut primes: Vec<u32> = Vec::new();
    for i in 2..=size {
        if least[i] == 0 {
            least[i] = i as u32;
            primes.push(i as u32);
        }
        for &p in &primes {
            let m = i * p as usize;
            if p > least[i] || m > size {
                break;
            }
            least[m] = p;
        }
    }
    least
}

/// `n` まである最小の素因数の表。まだ無ければ、何度も聞かれたときだけ作る
fn least_factors(n: u64) -> Option<Arc<Vec<u32>>> {
    if n > TABLE_MAX {
        return None;
    }
    let long_enough = |t: &Arc<Vec<u32>>| t.len() as u64 > n;
    if let Some(t) = MINE.with(|m| m.borrow().clone()).filter(long_enough) {
        return Some(t);
    }
    let mut shared = LEAST.lock().unwrap_or_else(PoisonError::into_inner);
    if !shared.as_ref().is_some_and(long_enough) {
        let asked = MISSES.with(|m| {
            m.set(m.get() + 1);
            m.get()
        });
        if asked < ASKED {
            return None;
        }
        MISSES.with(|m| m.set(0));
        *shared = Some(Arc::new(sieve_least(table_size(n))));
    }
    let t = shared.clone();
    MINE.with(|m| m.borrow_mut().clone_from(&t));
    t
}

fn mul_mod(a: u64, b: u64, m: u64) -> u64 {
    (u128::from(a) * u128::from(b) % u128::from(m)) as u64
}

/// 合成数 `n`（小さい素因数の無い数）の、1 でも n でもない約数（ポラードの ρ 法。c を変えてくり返すので必ず見つかる）
fn split(n: u64) -> u64 {
    let root = (n as f64).sqrt().round() as u64;
    if root * root == n {
        return root;
    }
    for c in 1.. {
        let step = |v: u64| (mul_mod(v, v, n) + c) % n;
        let (mut slow, mut fast) = (2u64, 2u64);
        loop {
            slow = step(slow);
            fast = step(step(fast));
            match gcd(slow.abs_diff(fast), n) {
                1 => {}
                g if g == n => break,
                g => return g,
            }
        }
    }
    unreachable!("c は尽きない")
}

pub(crate) fn gcd(mut a: u64, mut b: u64) -> u64 {
    while b != 0 {
        (a, b) = (b, a % b);
    }
    a
}

/// 素因数分解（素数と重複度。素数の小さい順。n ≥ 1）
pub fn factor(n: u64) -> Vec<(u64, u32)> {
    let mut out: Vec<(u64, u32)> = Vec::new();
    let mut push = |p: u64| match out.iter_mut().find(|f| f.0 == p) {
        Some(f) => f.1 += 1,
        None => out.push((p, 1)),
    };
    let mut m = n;
    if let Some(least) = least_factors(n) {
        while m > 1 {
            let p = u64::from(least[m as usize]);
            push(p);
            m /= p;
        }
        return out;
    }
    let mut p = 2u64;
    while p * p <= m && p < 1000 {
        while m % p == 0 {
            push(p);
            m /= p;
        }
        p += if p == 2 { 1 } else { 2 };
    }
    let mut rest = if m > 1 { vec![m] } else { Vec::new() };
    while let Some(m) = rest.pop() {
        if p * p > m || crate::functions::is_prime(m as i64) {
            push(m);
        } else {
            let d = split(m);
            rest.extend([d, m / d]);
        }
    }
    out.sort_unstable();
    out
}

/// $\mu(n)$: 平方数で割り切れれば 0、そうでなければ $(-1)^{素因数の個数}$
pub fn moebius(n: u64) -> f64 {
    let f = factor(n);
    if f.iter().any(|(_, e)| *e > 1) {
        0.0
    } else if f.len() % 2 == 0 {
        1.0
    } else {
        -1.0
    }
}

/// $\Lambda(n)$ の $n$ が素数のべき $p^k$（$k\ge1$）なら p
pub fn prime_power_base(n: u64) -> Option<u64> {
    match factor(n).as_slice() {
        [(p, _)] => Some(*p),
        _ => None,
    }
}

/// $\sigma_k(n)=\sum_{d\mid n}d^k$
pub fn divisor_sigma(k: f64, n: u64) -> f64 {
    if k < 0.0 {
        return divisor_sigma(-k, n) / (n as f64).powf(-k);
    }
    factor(n)
        .into_iter()
        .map(|(p, e)| {
            let q = if k.fract() == 0.0 && k < 64.0 { (p as f64).powi(k as i32) } else { (p as f64).powf(k) };
            // 1 + q + … + q^e（大きいほうから。整数の間は丸めが無い）
            (0..e).fold(1.0, |s, _| s * q + 1.0)
        })
        .product()
}

/// ヤコビの記号 $\left(\frac an\right)$（n は正の奇数。そうでなければ None）
pub fn jacobi(a: i64, n: i64) -> Option<i32> {
    if n <= 0 || n % 2 == 0 {
        return None;
    }
    let (mut a, mut n, mut sign) = (a.rem_euclid(n), n, 1);
    while a != 0 {
        while a % 2 == 0 {
            a /= 2;
            // (2/n) = −1 は n ≡ ±3 (mod 8)
            if matches!(n % 8, 3 | 5) {
                sign = -sign;
            }
        }
        // 相互法則: どちらも 4 で割って 3 余るときだけ符号が変わる
        (a, n) = (n, a);
        if a % 4 == 3 && n % 4 == 3 {
            sign = -sign;
        }
        a %= n;
    }
    Some(if n == 1 { sign } else { 0 })
}

/// ルジャンドルの記号 $\left(\frac ap\right)$（p は奇素数。そうでなければ None）
pub fn legendre(a: i64, p: i64) -> Option<i32> {
    if p % 2 == 0 || !crate::functions::is_prime(p) { None } else { jacobi(a, p) }
}

/// $\pi_{\mathbb P}(x)=\#\{p\le x\mid p\ \text{は素数}\}$。計算できない大きさ・実数でない x は NaN
pub fn prime_count(x: f64) -> f64 {
    if x.is_nan() || x > COUNT_MAX {
        return f64::NAN;
    }
    if x < 2.0 {
        return 0.0;
    }
    let n = x.floor() as u64;
    if n < TABLE_MAX {
        let mut shared = COUNTS.lock().unwrap_or_else(PoisonError::into_inner);
        if !shared.as_ref().is_some_and(|t| t.len() as u64 > n) {
            let mut counts = Vec::with_capacity(table_size(n) + 1);
            let mut seen = 0;
            for (i, p) in sieve_least(table_size(n)).into_iter().enumerate() {
                seen += u32::from(i >= 2 && p as usize == i);
                counts.push(seen);
            }
            *shared = Some(Arc::new(counts));
        }
        return shared.as_ref().map_or(f64::NAN, |t| f64::from(t[n as usize]));
    }
    FAR.with(|far| {
        let mut far = far.borrow_mut();
        // 近くの分かっている所から、間の素数だけを数える（グラフは近い x を続けて聞く）
        const NEAR: u64 = 1 << 20;
        let before = far.range(..=n).next_back().filter(|(m, _)| n - **m <= NEAR).map(|(m, c)| (*m, *c));
        let count = match before {
            Some((m, c)) if m == n => c,
            Some((m, c)) => {
                let mut more = 0;
                crate::primes::for_each_segment(m + 1, n, |ps| {
                    more += ps.len() as u64;
                    true
                });
                c + more
            }
            None => count_primes(n),
        };
        if far.len() > 1 << 14 {
            far.clear();
        }
        far.insert(n, count);
        count as f64
    })
}

/// n 以下の素数の個数。$\lfloor n/i\rfloor$ の値ごとに「p 未満の素数でふるった残り」を覚え、p を順に進める（$n^{3/4}$ の時間）
fn count_primes(n: u64) -> u64 {
    let mut r = (n as f64).sqrt() as u64;
    while r * r > n {
        r -= 1;
    }
    while (r + 1) * (r + 1) <= n {
        r += 1;
    }
    let r = r as usize;
    // small[v] は v 以下、large[i] は n/i 以下の残り
    let mut small: Vec<u64> = (0..=r as u64).map(|v| v.saturating_sub(1)).collect();
    let mut large: Vec<u64> = (0..=r as u64).map(|i| if i == 0 { 0 } else { n / i - 1 }).collect();
    for p in 2..=r {
        if small[p] == small[p - 1] {
            continue;
        }
        let (before, square) = (small[p - 1], (p * p) as u64);
        for i in 1..=r.min((n / square) as usize) {
            let at = i * p;
            let left = if at <= r { large[at] } else { small[(n / at as u64) as usize] };
            large[i] -= left - before;
        }
        for v in (p * p..=r).rev() {
            small[v] -= small[v / p] - before;
        }
    }
    large[1]
}

/// 関数の f64 の値（整数でない引数・定義されない引数は None）。[`Func::call`] から
pub fn call(f: Func, x: &[f64]) -> Option<f64> {
    let whole = |v: f64| (v.fract() == 0.0 && v.abs() <= 9_007_199_254_740_992.0).then_some(v as i64);
    let natural = |v: f64| whole(v).filter(|n| *n >= 1).map(|n| n as u64);
    Some(match (f, x) {
        (Func::Moebius, [n]) => moebius(natural(*n)?),
        (Func::Mangoldt, [n]) => prime_power_base(natural(*n)?).map_or(0.0, |p| (p as f64).ln()),
        (Func::DivisorSigma, [k, n]) if k.is_finite() => divisor_sigma(*k, natural(*n)?),
        (Func::PrimeOmega, [n]) => factor(natural(*n)?).len() as f64,
        (Func::PrimeBigOmega, [n]) => factor(natural(*n)?).iter().map(|(_, e)| f64::from(*e)).sum(),
        (Func::PrimePi, [x]) => prime_count(*x),
        (Func::LegendreSymbol, [a, p]) => f64::from(legendre(whole(*a)?, whole(*p)?)?),
        (Func::JacobiSymbol, [a, n]) => f64::from(jacobi(whole(*a)?, whole(*n)?)?),
        _ => return None,
    })
}

/// 1 文字の書き方の読み
pub struct Letter {
    pub func: Func,
    /// 日本語の名前（読み方の文）
    pub what: &'static str,
    /// 引数の前に足す数（$d(n)=\sigma_0(n)$・$\sigma(n)=\sigma_1(n)$）
    pub before: Option<f64>,
}

/// 名前・添字があるか → 数論の関数。無ければ None
pub fn letter(name: &str, sub: bool) -> Option<Letter> {
    let (func, what, before) = match (name, sub) {
        ("phi", false) => (Func::Totient, "オイラーの φ 関数", None),
        ("mu", false) => (Func::Moebius, "メビウスの μ 関数", None),
        ("Lambda", false) => (Func::Mangoldt, "フォン・マンゴルト関数", None),
        ("sigma", true) => (Func::DivisorSigma, "約数の累乗の和", None),
        ("sigma", false) => (Func::DivisorSigma, "約数の和", Some(1.0)),
        ("d" | "tau", false) => (Func::DivisorSigma, "約数の個数", Some(0.0)),
        ("omega", false) => (Func::PrimeOmega, "異なる素因数の個数", None),
        ("Omega", false) => (Func::PrimeBigOmega, "重複を込めた素因数の個数", None),
        _ => return None,
    };
    Some(Letter { func, what, before })
}

/// 引数が整数の式の形か: 整数の数と、教科書で整数に使う文字（$n, m, k, p, \dots$。番号の付いた $n_1$ も）の、和・差・積・累乗・最大公約数など。
/// 分数は $\frac nd$ のように文字のあるものだけ（値が整数でなければ、関数の値が無い）。
/// $\omega(a)$・$d(x)$ のような、ふつうの掛け算でありうる形は入れない
pub fn integer_shape(name: &str, e: &Expr) -> bool {
    let letters: &[&str] = match name {
        "phi" | "mu" | "Lambda" => &["n", "m", "k", "d", "p", "q", "N", "M", "a", "b", "c", "i", "j", "l"],
        "omega" => &["n", "m", "p", "q", "N", "M"],
        // $\sum_{d\mid n}\tau(d)$・$\sum_{d\mid n}\sigma(d)$
        "tau" | "sigma" => &["n", "m", "k", "d", "p", "q", "N", "M"],
        _ => &["n", "m", "k", "p", "q", "N", "M"],
    };
    fn shape(e: &Expr, letters: &[&str]) -> bool {
        match e {
            Expr::Num(v) => v.fract() == 0.0,
            Expr::Var(v) => letters.contains(&v.trim_end_matches(|c: char| c.is_ascii_digit())),
            Expr::Neg(a) => shape(a, letters),
            Expr::Bin(BinOp::Div, a, b) => {
                let mut free = Vec::new();
                e.collect_vars(&mut free);
                !free.is_empty() && shape(a, letters) && shape(b, letters)
            }
            Expr::Bin(_, a, b) => shape(a, letters) && shape(b, letters),
            Expr::Call(Func::Gcd | Func::Lcm | Func::Totient | Func::Mod | Func::NCr | Func::DivisorSigma, args) => args.iter().all(|a| shape(a, letters)),
            // 階乗 n! は Γ(n + 1)
            Expr::Call(Func::Gamma, args) => matches!(args.as_slice(), [a] if shape(a, letters)),
            Expr::Op { op, args } if op == crate::parser::SUBCALL => args.iter().skip(3).all(|a| shape(a, letters)),
            _ => false,
        }
    }
    shape(e, letters)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn divisors(n: u64) -> Vec<u64> {
        (1..=n).filter(|d| n % d == 0).collect()
    }

    /// 定義から数えた値と、300 まで全部同じ（表を引く道・試し割りの道の両方を通る）
    #[test]
    fn values_match_the_definitions() {
        for n in 1..=300u64 {
            let ds = divisors(n);
            let primes: Vec<u64> = ds.iter().copied().filter(|&p| p > 1 && divisors(p).len() == 2).collect();
            assert_eq!(factor(n).iter().map(|f| f.0).collect::<Vec<_>>(), primes, "{n}");
            assert_eq!(factor(n).iter().map(|(p, e)| p.pow(*e)).product::<u64>(), n);
            for k in 0..=3 {
                assert_eq!(divisor_sigma(f64::from(k), n), ds.iter().map(|d| d.pow(k as u32) as f64).sum::<f64>(), "σ_{k}({n})");
            }
            let squarefree = (2..=n).all(|q| n % (q * q) != 0);
            let mu = if !squarefree { 0.0 } else if primes.len() % 2 == 0 { 1.0 } else { -1.0 };
            assert_eq!(moebius(n), mu, "μ({n})");
            assert_eq!(prime_count(n as f64 + 0.5), (2..=n).filter(|m| divisors(*m).len() == 2).count() as f64);
        }
        assert_eq!(prime_power_base(8), Some(2));
        assert_eq!(prime_power_base(1), None);
        assert_eq!(prime_power_base(12), None);
        assert!((divisor_sigma(-1.0, 6) - 2.0).abs() < 1e-15);
    }

    /// 大きい数（2 つの大きい素数の積・素数の 2 乗）と、大きい x の素数の個数
    #[test]
    fn large_arguments() {
        assert_eq!(factor(1_000_003 * 1_000_033), vec![(1_000_003, 1), (1_000_033, 1)]);
        assert_eq!(factor(94_906_249 * 94_906_249), factor(94_906_249).into_iter().map(|(p, e)| (p, 2 * e)).collect::<Vec<_>>());
        assert_eq!(factor(1 << 52), vec![(2, 52)]);
        assert_eq!(prime_count(1e6), 78_498.0);
        assert_eq!(prime_count(1e8), 5_761_455.0);
        assert_eq!(prime_count(1e8 + 1000.0), 5_761_455.0 + 54.0);
        assert_eq!(prime_count(1.99), 0.0);
        assert!(prime_count(1e13).is_nan());
    }

    /// 平方剰余（1 〜 p − 1 の 2 乗を並べる）と比べる
    #[test]
    fn symbols() {
        for p in [3i64, 5, 7, 11, 13, 101] {
            for a in -20..=120i64 {
                let want = if a.rem_euclid(p) == 0 { 0 } else if (1..p).any(|x| x * x % p == a.rem_euclid(p)) { 1 } else { -1 };
                assert_eq!(legendre(a, p), Some(want), "({a}/{p})");
            }
        }
        // ヤコビ: (a/15) = (a/3)(a/5)、(2/15) = 1 でも 2 は平方剰余でない
        for a in 0..40 {
            assert_eq!(jacobi(a, 15), Some(legendre(a, 3).unwrap() * legendre(a, 5).unwrap()), "{a}");
        }
        assert_eq!(jacobi(1001, 9907), Some(-1));
        assert_eq!(legendre(2, 15), None);
        assert_eq!(legendre(1, 2), None);
        assert_eq!(jacobi(3, 8), None);
        assert_eq!(jacobi(3, -7), None);
        assert_eq!(jacobi(5, 1), Some(1));
    }
}
