//! 置換の計算（文書 35 の DT1）。置換 $\sigma\in S_n$ の値は、1 から n までの番号を並べ替えた列 $(\sigma(1),\dots,\sigma(n))$ の**辞書順の番号**
//! 1, 2, …, n!（恒等置換が 1）。番号は 1 つの整数なので、Σ・Π・∀・集合・個数・＝ は、整数の今までの道がそのまま答える。
//!
//! - 式の中の計算は、組み込みの関数 [`Func::Perm`] 1 つ（計算エンジンの文では `@permute(何, n, σ, b)`。利用者は $\sigma(i)$・$\operatorname{sgn}(\sigma)$・
//!   $\sigma\circ\tau$ で書く。書き直すのは [`crate::textbook`] の `permutations`）
//! - 番号が整数でない・範囲の外なら値なし（NaN）。黙って近くの置換にしない
//! - n は [`MAX`] まで（18! は f64 でちょうど持てる）
//! - テストは `core/tests/determinant_definition.rs`

use crate::functions::Func;
use crate::parser::Expr;

/// n の上限（18! < 2^53）
pub(crate) const MAX: usize = 18;

/// [`Func::Perm`] の 1 つ目の引数（何を計算するか）
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum What {
    /// $\sigma(b)$
    At = 0,
    /// $\operatorname{sgn}(\sigma)$
    Sign = 1,
    /// $\sigma\circ b$（先に b）
    Compose = 2,
    /// $\sigma^{-1}$
    Inverse = 3,
    /// 転倒の数
    Inversions = 4,
    /// $\sigma^b$（b は整数）
    Power = 5,
    /// $S_b$ の置換 σ を、残りの番号を動かさない $S_n$ の置換と見る
    Extend = 6,
    /// 巡回の書き方の置換の値 σ(b): 書いていない番号（$n$ を超える番号も）は動かない
    Free = 7,
}

const ALL: [What; 8] = [What::At, What::Sign, What::Compose, What::Inverse, What::Inversions, What::Power, What::Extend, What::Free];

/// 計算エンジンの文での名前（`@` を付けて書く）
pub(crate) const NAME: &str = "permute";

/// 計算エンジンの文
pub(crate) fn text(what: What, n: usize, a: &str, b: &str) -> String {
    format!("@{NAME}({},{n},{a},{b})", what as u8)
}

/// n!（n ≤ [`MAX`]）
pub(crate) fn factorial(n: usize) -> u64 {
    (1..=n as u64).product()
}

/// $n!$ の全部の桁（$S_{25}$ の元の個数は u64 に入らない）
pub(crate) fn order(n: usize) -> String {
    match n {
        0..=20 => factorial(n).to_string(),
        _ => (21..=n).fold(crate::exact::num::Int::from(factorial(20)), |p, k| p * crate::exact::num::Int::from(k)).to_string(),
    }
}

/// 番号の並び（1 始まり）の、辞書順の番号。1 から n の並べ替えでなければ None
pub(crate) fn rank(images: &[usize]) -> Option<u64> {
    let n = images.len();
    if n > MAX || (1..=n).any(|k| !images.contains(&k)) {
        return None;
    }
    let smaller = |i: usize| images[i + 1..].iter().filter(|v| **v < images[i]).count() as u64;
    Some(1 + (0..n).map(|i| smaller(i) * factorial(n - 1 - i)).sum::<u64>())
}

/// 辞書順の番号の置換
pub(crate) fn unrank(n: usize, rank: u64) -> Option<Vec<usize>> {
    if n > MAX || rank == 0 || rank > factorial(n) {
        return None;
    }
    let mut left: Vec<usize> = (1..=n).collect();
    let mut r = rank - 1;
    Some(
        (0..n)
            .map(|i| {
                let f = factorial(n - 1 - i);
                let k = (r / f) as usize;
                r %= f;
                left.remove(k)
            })
            .collect(),
    )
}

/// 転倒の数 $\#\{(i,j)\mid i<j,\ \sigma(i)>\sigma(j)\}$
pub(crate) fn inversions(p: &[usize]) -> usize {
    (0..p.len()).map(|i| p[i + 1..].iter().filter(|v| **v < p[i]).count()).sum()
}

/// $\sigma\circ\tau$（先に τ）
pub(crate) fn compose(a: &[usize], b: &[usize]) -> Vec<usize> {
    let n = a.len().max(b.len());
    let at = |p: &[usize], k: usize| p.get(k - 1).copied().unwrap_or(k);
    (1..=n).map(|k| at(a, at(b, k))).collect()
}

pub(crate) fn inverse(p: &[usize]) -> Vec<usize> {
    let mut out = vec![0; p.len()];
    p.iter().enumerate().for_each(|(k, v)| out[v - 1] = k + 1);
    out
}

pub(crate) fn power(p: &[usize], k: i64) -> Vec<usize> {
    let base = if k < 0 { inverse(p) } else { p.to_vec() };
    // 番号ごとに、輪の中を進める（何乗でも速い）
    (1..=p.len())
        .map(|start| {
            let mut ring = vec![start];
            while base[ring[ring.len() - 1] - 1] != start {
                ring.push(base[ring[ring.len() - 1] - 1]);
            }
            ring[(k.unsigned_abs() % ring.len() as u64) as usize]
        })
        .collect()
}

/// 巡回置換の積の書き方 $(1\ 2\ 3)(4\ 5)$。動かさない番号は書かない。恒等置換は id
pub(crate) fn cycles(p: &[usize]) -> String {
    let mut seen = vec![false; p.len()];
    let mut out = String::new();
    for s in 0..p.len() {
        if seen[s] || p[s] == s + 1 {
            continue;
        }
        let mut ring = Vec::new();
        let mut k = s;
        while !seen[k] {
            seen[k] = true;
            ring.push((k + 1).to_string());
            k = p[k] - 1;
        }
        out += &format!("({})", ring.join(" "));
    }
    if out.is_empty() { "id".into() } else { out }
}

/// 説明に出す書き方: 行き先の並び $(2, 1, 3)$ と巡回の書き方
pub(crate) fn shown(p: &[usize]) -> String {
    format!("({}) = {}", p.iter().map(ToString::to_string).collect::<Vec<_>>().join(", "), cycles(p))
}

/// [`Func::Perm`] の値（決まらなければ None）
pub(crate) fn value(args: &[f64]) -> Option<f64> {
    let whole = |v: f64| (v.fract() == 0.0 && v.abs() < 9e15).then_some(v as i64);
    let [what, n, a, b] = args else { return None };
    let what = ALL.iter().find(|w| **w as u8 as f64 == *what)?;
    let n = usize::try_from(whole(*n)?).ok().filter(|n| *n <= MAX)?;
    let (a, b) = (u64::try_from(whole(*a)?).ok()?, whole(*b)?);
    let small = |v: i64| usize::try_from(v).ok().filter(|v| *v <= n);
    let p = unrank(if *what == What::Extend { small(b)? } else { n }, a)?;
    Some(match what {
        What::At => p[small(b)?.checked_sub(1)?] as f64,
        What::Free => match usize::try_from(b).ok().filter(|b| *b >= 1)? {
            b if b <= n => p[b - 1] as f64,
            b => b as f64,
        },
        What::Sign => if inversions(&p) % 2 == 0 { 1.0 } else { -1.0 },
        What::Inversions => inversions(&p) as f64,
        What::Compose => rank(&compose(&p, &unrank(n, u64::try_from(b).ok()?)?))? as f64,
        What::Inverse => rank(&inverse(&p))? as f64,
        What::Power => rank(&power(&p, b))? as f64,
        What::Extend => rank(&p.iter().copied().chain(p.len() + 1..=n).collect::<Vec<_>>())? as f64,
    })
}

/// 引数が全部数なら、その場で計算した式（展開の段が、行列の添字 $A_{i,\sigma(i)}$ の番号を数にするのに使う）
pub(crate) fn folded(args: Vec<Expr>) -> Expr {
    let numbers: Option<Vec<f64>> = args.iter().map(|a| if let Expr::Num(v) = a { Some(*v) } else { None }).collect();
    match numbers.and_then(|v| value(&v)) {
        Some(v) => Expr::Num(v),
        None => Expr::Call(Func::Perm, args),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ranks_go_through_every_permutation_in_order() {
        for n in 0..6 {
            let all: Vec<Vec<usize>> = (1..=factorial(n)).map(|r| unrank(n, r).unwrap()).collect();
            assert!(all.windows(2).all(|w| w[0] < w[1]), "{n}");
            assert!(all.iter().enumerate().all(|(k, p)| rank(p) == Some(k as u64 + 1)), "{n}");
        }
        assert_eq!(unrank(3, 7), None);
        assert_eq!(unrank(3, 0), None);
        assert_eq!(rank(&[1, 1, 3]), None);
        assert_eq!(rank(&[2, 3, 4]), None);
        let last: Vec<usize> = (1..=MAX).rev().collect();
        assert_eq!(rank(&last), Some(factorial(MAX)));
        assert_eq!(unrank(MAX, factorial(MAX)), Some(last));
    }

    #[test]
    fn products_and_powers() {
        // σ = (1 2 3)、τ = (1 2): σ∘τ は 1 → 2 → 3、2 → 1 → 2、3 → 1
        let (s, t) = (vec![2, 3, 1], vec![2, 1]);
        assert_eq!(compose(&s, &t), [3, 2, 1]);
        assert_eq!(compose(&t, &s), [1, 3, 2]);
        assert_eq!(inverse(&s), [3, 1, 2]);
        assert_eq!(power(&s, 3), [1, 2, 3]);
        assert_eq!(power(&s, -4), [3, 1, 2]);
        assert_eq!((inversions(&s), inversions(&t), inversions(&[4, 3, 2, 1])), (2, 1, 6));
        assert_eq!(cycles(&[2, 1, 4, 3]), "(1 2)(3 4)");
        assert_eq!(cycles(&[1, 2]), "id");
    }

    #[test]
    fn values_outside_the_group_are_missing() {
        // (2, 1, 3) は 3 番目
        assert_eq!(value(&[0.0, 3.0, 3.0, 1.0]), Some(2.0));
        assert_eq!(value(&[1.0, 3.0, 3.0, 0.0]), Some(-1.0));
        for bad in [[0.0, 3.0, 3.0, 4.0], [0.0, 3.0, 3.0, 0.0], [0.0, 3.0, 7.0, 1.0], [0.0, 3.0, 2.5, 1.0], [1.0, 19.0, 1.0, 0.0], [9.0, 3.0, 1.0, 1.0]] {
            assert_eq!(value(&bad), None, "{bad:?}");
        }
        // S_2 の (1 2) を S_3 で見ると (2, 1, 3)
        assert_eq!(value(&[6.0, 3.0, 2.0, 2.0]), Some(3.0));
    }
}
