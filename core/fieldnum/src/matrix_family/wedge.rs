//! 大きさが文字のままの、パフィアン $\operatorname{Pf}(K_{2n})$ と、小行列式の和 $\operatorname{tr}\Lambda^kK_n$（$K_n$ の固有値の $k$ 次の基本対称式 $e_k$）。
//!
//! 使うのは、どの大きさでも成り立つ規則だけ。出した式は、小さい大きさの値（掃き出し・固有多項式の係数）と照らし合わせ、1 つでも違えば出さない
//!
//! | 規則 | 式 |
//! |---|---|
//! | 上が $u_iv_j$ | $\operatorname{Pf}=\prod_iu_{2i-1}v_{2i}$（1 行目から 2 行目の倍を引くと、2 つ小さい大きさに戻る） |
//! | 三重対角 | $\operatorname{Pf}=\prod_ia_{2i-1,2i}$（1 行目で展開） |
//! | 階数 $s$ | $2n>s$ で 0 |
//! | シューア | $\operatorname{Pf}\frac{x_i-x_j}{x_i+x_j}=\prod_{i<j}\frac{x_i-x_j}{x_i+x_j}$ |
//! | ニュートン | $k\,e_k=\sum_{j=1}^k(-1)^{j-1}e_{k-j}\operatorname{tr}K^j$（$k$ が数） |
//! | $cI+UV^{\mathsf T}$ | $e_k=\sum_{j\le s}e_j(V^{\mathsf T}U)\binom{n-j}{k-j}c^{k-j}$（$k$ が文字でも） |

use super::closed::{product, residue, Prod, Product, H};
use super::det::{index, separate, uniform};
use super::field::{Lin, Table, F};
use super::matrix::{self, Shape};
use super::pieces::{resolve, split, Pieces, Region};
use super::{entries_mod, int_mod, inv_mod, mul_mod, num, pow_mod, var, Env, CHECKED, I, J, K, P, S, T};

/// 次数の文字 $k$ と、$\binom nk$ の文字
pub const W: &str = "#w";
pub const B: &str = "#B";

/// 使った規則
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Rule {
    Product,
    Tridiagonal,
    Rank(usize),
    Schur,
    Newton,
    Lemma(usize),
    Triangular,
}

/// パフィアンが出せない理由
#[derive(Debug, Clone, PartialEq)]
pub enum Lost {
    /// 交代行列でない
    Shape,
    /// 当てはまる規則が無い
    Rule,
}

/// $\operatorname{Pf}(K_{2n})$ の答え（[`S`] は、大きさ $2n$ の $n$）と、成り立つ $n$ の始まり
#[derive(Debug, Clone, PartialEq)]
pub struct Pf {
    pub answer: H,
    pub from: i64,
    pub rule: Rule,
}

/// $K^{\mathsf T}=-K$ で、対角が 0 か
fn alternating(tab: &Table, p: &Pieces) -> Option<bool> {
    let turned = p.transpose(tab)?;
    let opposite = |a: &F, b: &F| Some(tab.is_zero(&tab.add(a, b)?));
    let sides = opposite(p.low.as_ref()?, turned.low.as_ref()?)? && opposite(p.up.as_ref()?, turned.up.as_ref()?)?;
    let near = (-p.w..=p.w).map(|c| opposite(p.band(c)?, turned.band(c)?)).collect::<Option<Vec<_>>>()?;
    Some(sides && near.into_iter().all(|x| x) && tab.is_zero(p.diagonal()?))
}

/// 成分 `t` の行列族の $\operatorname{Pf}(K_{2n})$
pub fn pfaffian(tab: &Table, t: &T) -> Result<Pf, Lost> {
    let pieces = split(tab, &t.put(S, &var(P))).ok_or(Lost::Rule)?;
    if !alternating(tab, &pieces).ok_or(Lost::Rule)? {
        return Err(Lost::Shape);
    }
    let ways: [&dyn Fn() -> Option<Pf>; 4] = [&|| flat(tab, &pieces), &|| steps(tab, &pieces), &|| tridiagonal(tab, &pieces), &|| schur(tab, &pieces)];
    ways.iter().find_map(|w| w().filter(|d| agrees(tab, t, d))).ok_or(Lost::Rule)
}

/// 成分の中の大きさ N を $2n$ に
fn doubled(tab: &Table, f: &F) -> Option<F> {
    tab.put(f, P, &tab.mul(&tab.int(2), &tab.letter(S)?)?)
}

fn zero(tab: &Table) -> H {
    H::of(tab.int(0))
}

/// 階数 s が小さい
fn flat(tab: &Table, p: &Pieces) -> Option<Pf> {
    let s = separate(tab, uniform(tab, p)?)?.0.len();
    Some(Pf { answer: zero(tab), from: s as i64 / 2 + 1, rule: Rule::Rank(s) })
}

/// $\prod_{k=1}^nf(k)$（`f` の番号は [`K`]）
fn multiplied(tab: &Table, f: &F, rule: Rule) -> Option<Pf> {
    let (answer, from) = match product(tab, f, 1)? {
        Product::ZeroFrom(k) => (zero(tab), k.max(1)),
        Product::Is(h) => {
            let prods = h.prods.iter().map(|p| Some(match p {
                Prod::Single { from, f } => Prod::Single { from: *from, f: doubled(tab, f)? },
                _ => return None,
            })).collect::<Option<_>>()?;
            (H { f: doubled(tab, &h.f)?, prods, ..*h }, 1)
        }
    };
    Some(Pf { answer, from, rule })
}

fn at(tab: &Table, f: &F, v: &str, slope: i128, c: i128) -> Option<F> {
    tab.put(f, v, &tab.add(&tab.mul(&tab.int(slope), &tab.letter(K)?)?, &tab.int(c))?)
}

/// 上が $u_iv_j$
fn steps(tab: &Table, p: &Pieces) -> Option<Pf> {
    if p.w != 0 {
        return None;
    }
    let (u, v) = separate(tab, p.up.as_ref()?)?;
    let ([u], [v]) = (u.as_slice(), v.as_slice()) else { return None };
    multiplied(tab, &tab.mul(&at(tab, u, I, 2, -1)?, &at(tab, v, J, 2, 0)?)?, Rule::Product)
}

fn tridiagonal(tab: &Table, p: &Pieces) -> Option<Pf> {
    if p.w != 1 || !Pieces::is_zero(tab, &p.up) {
        return None;
    }
    multiplied(tab, &at(tab, p.band(1)?, I, 2, -1)?, Rule::Tridiagonal)
}

/// $f=\frac{x_i-x_j}{x_i+x_j}$ なら $\frac{1-f}{1+f}=\frac{x_j}{x_i}$ が、i だけの式と、その逆数の積に分かれる
fn schur(tab: &Table, p: &Pieces) -> Option<Pf> {
    let f = p.up.as_ref()?;
    if p.w != 0 || p.low.as_ref()? != f {
        return None;
    }
    let one = tab.int(1);
    let (u, v) = separate(tab, &tab.div(&tab.sub(&one, f)?, &tab.add(&one, f)?)?)?;
    let ([u], [v]) = (u.as_slice(), v.as_slice()) else { return None };
    tab.is_one(&tab.mul(&index(tab, u)?, &index(tab, v)?)?).then_some(())?;
    Some(Pf { answer: H::of(one).with(Prod::Doubled(doubled(tab, f)?)), from: 1, rule: Rule::Schur })
}

/// 交代行列の値（掃き出し。行と列を一緒に、2 つずつ）。奇数次なら 0
pub fn pf_mod(mut a: Vec<Vec<u64>>, m: u64) -> u64 {
    let n = a.len();
    if n % 2 == 1 {
        return 0;
    }
    let mut out = 1 % m;
    for k in (0..n).step_by(2) {
        let Some(j) = (k + 1..n).find(|j| a[k][*j] != 0) else { return 0 };
        if j != k + 1 {
            a.swap(j, k + 1);
            a.iter_mut().for_each(|r| r.swap(j, k + 1));
            out = (m - out) % m;
        }
        out = mul_mod(out, a[k][k + 1], m);
        let Some(by) = inv_mod(a[k][k + 1], m) else { return 0 };
        let (p, q) = (a[k].clone(), a[k + 1].clone());
        for row in a.iter_mut().skip(k + 2) {
            let (x, y) = (mul_mod(row[k + 1], by, m), mul_mod(row[k], by, m));
            for c in k + 2..n {
                row[c] = (row[c] + m - mul_mod(x, p[c], m) + mul_mod(y, q[c], m)) % m;
            }
        }
    }
    out
}

fn agrees(tab: &Table, t: &T, d: &Pf) -> bool {
    (1..=2).all(|seed| {
        (d.from..=CHECKED.max(d.from + 3)).all(|n| {
            let size = Env { seed, ..Env::new(&[(S, 2 * n)]) };
            entries_mod(t, 2 * n, 2 * n, &size).is_some_and(|a| d.answer.residue(tab, &Env { seed, ..Env::new(&[(S, n)]) }) == Some(pf_mod(a, size.modulus)))
        })
    })
}

/// 小さい $n$ の $\operatorname{Pf}(K_{2n})$ の式
pub fn small(tab: &Table, t: &T, n: i64) -> Option<F> {
    let size = 2 * n;
    let cell = |i: i64, j: i64| resolve(tab, &t.put(S, &num(size as i128)).put(I, &num(i as i128)).put(J, &num(j as i128)), Region::Band(0));
    fn go(tab: &Table, left: &[i64], cell: &dyn Fn(i64, i64) -> Option<F>) -> Option<F> {
        let Some((first, rest)) = left.split_first() else { return Some(tab.int(1)) };
        let mut sum = tab.int(0);
        for (k, j) in rest.iter().enumerate() {
            let others: Vec<i64> = rest.iter().copied().filter(|x| x != j).collect();
            let term = tab.mul(&cell(*first, *j)?, &go(tab, &others, cell)?)?;
            sum = if k % 2 == 1 { tab.sub(&sum, &term)? } else { tab.add(&sum, &term)? };
        }
        Some(sum)
    }
    (n <= 4).then(|| go(tab, &(1..=size).collect::<Vec<_>>(), &cell)).flatten()
}

// ---- 小行列式の和 ----

/// 全部の次数の $\operatorname{tr}\Lambda^kA$（$k=0,\dots,n$）。固有多項式の係数を、行列を掛けて求める（ファデーエフ–ルヴェリエ）
pub fn sums_mod(a: &[Vec<u64>], m: u64) -> Option<Vec<u64>> {
    let n = a.len();
    let mut out = vec![1 % m];
    // N_1 = I、c_k = tr(A N_k)/k、N_{k+1} = c_k I − A N_k
    let mut now: Vec<Vec<u64>> = (0..n).map(|i| (0..n).map(|j| u64::from(i == j)).collect()).collect();
    for k in 1..=n {
        let own: Vec<Vec<u64>> = a.iter().map(|r| (0..n).map(|j| r.iter().zip(&now).fold(0, |s, (x, row)| (s + mul_mod(*x, row[j], m)) % m)).collect()).collect();
        let sum = (0..n).fold(0, |s, i| (s + own[i][i]) % m);
        let c = mul_mod(sum, inv_mod(k as u64, m)?, m);
        out.push(c);
        now = own.iter().enumerate().map(|(i, r)| r.iter().enumerate().map(|(j, x)| (u64::from(i == j) * c + m - x) % m).collect()).collect();
    }
    Some(out)
}

/// 次数が数の $\operatorname{tr}\Lambda^kK_n$ の式と、成り立つ n の始まり
#[derive(Debug, Clone, PartialEq)]
pub struct Sum {
    pub f: F,
    pub from: i64,
    pub rule: Rule,
}

/// $\operatorname{tr}\Lambda^kK_n$（$k$ は数）
pub fn sum(tab: &Table, t: &T, k: usize) -> Option<Sum> {
    let fits = |s: &Sum| {
        (1..=2).all(|seed| {
            (s.from..=CHECKED.max(s.from + 3)).all(|n| {
                let env = Env { seed, ..Env::new(&[(S, n)]) };
                let own = entries_mod(t, n, n, &env).and_then(|a| sums_mod(&a, env.modulus)).map(|v| v.get(k).copied().unwrap_or(0));
                own.is_some() && residue(tab, &s.f, &env) == own
            })
        })
    };
    let lemma = || {
        let g = general(tab, t)?;
        // c = 0 なら、次数 k の項だけ
        if tab.is_zero(&g.c) {
            return Some(Sum { f: g.e.get(k).cloned().unwrap_or_else(|| tab.int(0)), from: 1, rule: g.rule });
        }
        let mut out = tab.int(0);
        for (j, e) in g.e.iter().enumerate().take(k + 1) {
            let own = tab.mul(&choose(tab, k, j)?, &tab.pow(&g.c, (k - j) as i64)?)?;
            out = tab.add(&out, &tab.mul(e, &own)?)?;
        }
        Some(Sum { f: out, from: 1, rule: g.rule })
    };
    lemma().filter(|s| fits(s)).or_else(|| newton(tab, t, k).filter(|s| fits(s)))
}

/// $\binom{n-j}{k-j}$（$k,j$ は数）
fn choose(tab: &Table, k: usize, j: usize) -> Option<F> {
    let n = tab.letter(S)?;
    (0..k - j).try_fold(tab.int(1), |s, t| tab.div(&tab.mul(&s, &tab.sub(&n, &tab.int((j + t) as i128))?)?, &tab.int(t as i128 + 1)))
}

fn newton(tab: &Table, t: &T, k: usize) -> Option<Sum> {
    if k > 8 {
        return None;
    }
    let mut powers: Vec<F> = Vec::new();
    let (mut now, mut from) = (t.clone(), 1);
    for j in 1..=k {
        let shape: Shape = if j == 1 { Shape::of(tab, t)? } else { matrix::product(tab, &now, t)? };
        from = from.max(shape.from);
        powers.push(shape.trace(tab)?);
        now = shape.entry(tab);
    }
    let mut e = vec![tab.int(1)];
    for m in 1..=k {
        let mut sum = tab.int(0);
        for j in 1..=m {
            let term = tab.mul(&e[m - j], &powers[j - 1])?;
            sum = if j % 2 == 0 { tab.sub(&sum, &term)? } else { tab.add(&sum, &term)? };
        }
        e.push(tab.div(&sum, &tab.int(m as i128))?);
    }
    Some(Sum { f: e.pop()?, from, rule: Rule::Newton })
}

/// $\operatorname{tr}\Lambda^kK_n=\sum_je_j\binom{n-j}{k-j}c^{k-j}$ の、$c$ と $e_j$（$j=0,\dots,s$）
#[derive(Debug, Clone, PartialEq)]
pub struct General {
    pub c: F,
    pub e: Vec<F>,
    pub rule: Rule,
}

/// 次数が文字のままの $\operatorname{tr}\Lambda^kK_n$。対角が一定の三角行列か、$cI$ ＋「i だけの式 × j だけの式」の和
pub fn general(tab: &Table, t: &T) -> Option<General> {
    let p = split(tab, &t.put(S, &var(P)))?;
    let back = |f: &F| tab.put(f, P, &tab.letter(S)?);
    let diagonal = index(tab, p.diagonal()?)?;
    let empty = |f: &Option<F>, sign: i64| Pieces::is_zero(tab, f) && (1..=p.w).all(|c| p.band(sign * c).is_some_and(|f| tab.is_zero(f)));
    let found = if (empty(&p.low, -1) || empty(&p.up, 1)) && !tab.uses(&diagonal, K) {
        General { c: back(&diagonal)?, e: vec![tab.int(1)], rule: Rule::Triangular }
    } else {
        let (low, up) = (p.low.as_ref()?, p.up.as_ref()?);
        if p.w != 0 || low != up {
            return None;
        }
        let (us, vs) = separate(tab, low)?;
        let c = tab.sub(&diagonal, &index(tab, low)?)?;
        let s = us.len();
        if s > 3 || tab.uses(&c, K) {
            return None;
        }
        // G = VᵀU
        let g: Vec<Vec<F>> = (0..s).map(|a| (0..s).map(|b| back(&tab.total(&index(tab, &tab.mul(&us[b], &vs[a])?)?, K, &tab.int(1), &tab.letter(P)?)?)).collect()).collect::<Option<_>>()?;
        let mut e = vec![tab.int(1)];
        for j in 1..=s {
            // 主小行列式の和
            let keys = crate::exterior::keys(s, j, 64)?;
            let mut sum = tab.int(0);
            for key in keys {
                let own = key.iter().map(|a| key.iter().map(|b| g[*a][*b].clone()).collect()).collect();
                sum = tab.add(&sum, &super::det::determinant(tab, own)?)?;
            }
            e.push(sum);
        }
        General { c: back(&c)?, e, rule: Rule::Lemma(s) }
    };
    // 小さい大きさの、全部の次数の値と照らし合わせる
    let fits = (1..=2).all(|seed| {
        (1..=CHECKED).all(|n| {
            let env = Env { seed, ..Env::new(&[(S, n)]) };
            let Some(own) = direct_mod(t, &env) else { return false };
            (0..=n).all(|k| found.residue(tab, &env, n, k) == own.get(k as usize).copied())
        })
    });
    fits.then_some(found)
}

impl General {
    /// 大きさ n・次数 k の値の余り
    fn residue(&self, tab: &Table, env: &Env, n: i64, k: i64) -> Option<u64> {
        let m = env.modulus;
        let c = residue(tab, &self.c, env)?;
        (0i64..).zip(&self.e).take_while(|(j, _)| *j <= k).try_fold(0, |s, (j, e)| {
            let own = mul_mod(binomial_mod(n - j, k - j, m), pow_mod(c, (k - j) as u128, m), m);
            Some((s + mul_mod(residue(tab, e, env)?, own, m)) % m)
        })
    }
}

/// 次数が文字の答えを 1 つの式に（$\binom nk$ は [`B`]、$k$ は [`W`]。$0\le k\le n$）。次数は $k+b$。$c=0$ なら None
pub fn joined(tab: &Table, g: &General, b: i64) -> Option<F> {
    if tab.is_zero(&g.c) {
        return None;
    }
    let mut out = tab.int(0);
    for (j, e) in g.e.iter().enumerate() {
        let power = tab.power(&g.c, &Lin::shifted(W, b - j as i64))?;
        out = tab.add(&out, &tab.mul(&tab.mul(e, &power)?, &shifted_binomial(tab, -(j as i64), b - j as i64)?)?)?;
    }
    Some(out)
}

/// $\binom{n+a}{k+b}$ を $\binom nk$ の倍で（$0\le k\le n$。分母が 0 になる所を除く）
pub fn shifted_binomial(tab: &Table, a: i64, b: i64) -> Option<F> {
    let (n, k) = (tab.letter(S)?, tab.letter(W)?);
    let plus = |x: &F, c: i64| tab.add(x, &tab.int(c as i128));
    let mut out = tab.letter(B)?;
    // 上の番号を 1 つずつ: C(m+1, k) = C(m, k)(m+1)/(m+1−k)、C(m−1, k) = C(m, k)(m−k)/m
    for t in 0..a.max(0) {
        let m = plus(&n, t + 1)?;
        out = tab.div(&tab.mul(&out, &m)?, &tab.sub(&m, &k)?)?;
    }
    for t in 0..(-a).max(0) {
        let m = plus(&n, -t)?;
        out = tab.div(&tab.mul(&out, &tab.sub(&m, &k)?)?, &m)?;
    }
    // 下の番号: C(m, k+1) = C(m, k)(m−k)/(k+1)、C(m, k−1) = C(m, k)k/(m−k+1)
    let m = plus(&n, a)?;
    for t in 0..b.max(0) {
        let own = plus(&k, t)?;
        out = tab.div(&tab.mul(&out, &tab.sub(&m, &own)?)?, &plus(&own, 1)?)?;
    }
    for t in 0..(-b).max(0) {
        let own = plus(&k, -t)?;
        out = tab.div(&tab.mul(&out, &own)?, &plus(&tab.sub(&m, &own)?, 1)?)?;
    }
    Some(out)
}

/// 大きさ n の、全部の次数の値の余り（じかに計算したもの）
pub fn direct_mod(t: &T, env: &Env) -> Option<Vec<u64>> {
    let n = *env.whole.get(S)?;
    sums_mod(&entries_mod(t, n, n, env)?, env.modulus)
}

/// $\binom nk$ の余り
pub fn binomial_mod(n: i64, k: i64, m: u64) -> u64 {
    if n < 0 || k < 0 {
        return 0;
    }
    crate::exterior::binomial(n as usize, k as usize).map_or(0, |v| int_mod((v % m as u128) as i128, m))
}
