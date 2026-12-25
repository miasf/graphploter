//! 大きさが文字 $n$ のままの行列式。使うのは証明のある規則だけで、どれで出たかを [`Rule`] に残す。
//!
//! 成分に大きさ n が入るときは、それを別の文字 N（[`P`]）として「N の行列の左上の k 次」の式を出してから $k=N=n$ にする
//! （左上の小行列が入れ子になり、大きさについての帰納が使えるように）。
//!
//! 出した式は [`check`] で $n=1,\dots,8$ の値と照らし合わせ、合わなければ次の規則へ

use super::closed::{product, residue, Prod, Product, H};
use super::field::{Atom, Lin, Table, F, N};
use super::pieces::{resolve, split, Pieces, Region};
use super::{check, entries, inv_mod, mul_mod, pow_mod, Env, CHECKED, I, J, K, P, S, T, X};
use crate::elimination::letters::Poly;
use crate::multilinear::Rat;

/// 使った規則
#[derive(Debug, Clone, PartialEq)]
pub enum Rule {
    /// 三角行列: 対角の積
    Triangular,
    /// 成分が $\sum_{r\le s}u_r(i)v_r(j)$: 階数は s 以下なので、$n>s$ で 0
    Separable(usize),
    /// 行列式の補題 $\det(D+UV^{\mathsf T})=\det D\det(I+V^{\mathsf T}D^{-1}U)$
    Lemma(usize),
    /// 終わりの行と列から、1 つ前の行と列の倍を引く
    Step,
    /// 三重対角の漸化式
    Tridiagonal,
    /// 掃き出しの途中の式を番号 k の式で表し、k から k+1 へ進むことを確かめた
    Induction,
    Vandermonde,
    /// 列が $x$ の $0,1,2,\dots$ 次式
    Polynomial,
    Cauchy,
    /// 最大公約数の行列（スミスの定理）
    Smith,
    /// 巡回行列: 1 のべき根の積
    Circulant,
    /// 列を逆の順に並べ替えてから
    Flipped(Box<Rule>),
    /// 帯の 1 本ずつが番号によらない行列: r 次以下の、係数の一定な漸化式（[`super::edge`]）
    Band(usize),
    /// 端の行・列を l 本除くと、階数が s 以下
    Edges(usize, usize),
    /// 角の成分だけ違う三重対角
    Corner,
    /// 1 行目と 1 列目のほかは対角行列
    Arrow,
    /// 小さい n の値だけから見つけた（証明していない）
    Guess(i64),
}

impl Rule {
    pub fn proved(&self) -> bool {
        match self {
            Rule::Guess(_) => false,
            Rule::Flipped(r) => r.proved(),
            _ => true,
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum Answer {
    Closed(H),
    /// $D_n=a(n)D_{n-1}-b(n)D_{n-2}$（$n\ge2$。$D_0=1$、$D_1$ は first）
    Recurrence { a: F, b: F, first: F },
    /// $D_n=c_1D_{n-1}+\dots+c_mD_{n-m}$（$n\ge m$）。first は $D_0,\dots,D_{m-1}$
    Linear { c: Vec<F>, first: Vec<F> },
    /// $\text{product}\cdot(1+\sum_{k=1}^n\text{term}(k))$
    Series { product: H, term: F },
    /// $\prod_{l=0}^{n-1}\sum_{k=0}^{n-1}c(k)\,\omega^{kl}$（ω は 1 の原始 n 乗根）
    Roots(F),
}

#[derive(Debug, Clone, PartialEq)]
pub struct Det {
    pub answer: Answer,
    /// この大きさから成り立つ（それより小さい n は [`small`]）
    pub from: i64,
    pub rule: Rule,
}

/// 照らし合わせの素数（$1$ の $n$ 乗根が $n\le12$ で全部ある）と、その原始根
pub const PRIME: u64 = 2_305_843_009_210_485_361;

pub fn det(tab: &Table, t: &T) -> Option<Det> {
    if let Some(d) = straight(tab, t) {
        return Some(d);
    }
    if let Some(d) = super::edge::edged(tab, t).into_iter().find_map(|d| settled(tab, t, d)) {
        return Some(d);
    }
    // 列を逆の順に: i+j で決まる成分が、i−j で決まる
    let turned = t.put(J, &T::Add(vec![T::Var(S.into()), T::Num(1, 1), T::Mul(vec![T::Num(-1, 1), T::Var(J.into())])]));
    if let Some(d) = straight(tab, &turned) {
        if let Answer::Closed(mut h) = d.answer {
            h.put_tri(&super::field::Base::Minus, 1);
            let out = Det { answer: Answer::Closed(h), from: d.from, rule: Rule::Flipped(Box::new(d.rule)) };
            if check(t, out.from, &|at| out.residue(tab, at)) {
                return Some(out);
            }
        }
    }
    guess(tab, t)
}

fn straight(tab: &Table, t: &T) -> Option<Det> {
    let fixed = t.put(S, &T::Var(P.into()));
    let pieces = split(tab, &fixed)?;
    let p = Some(&pieces);
    let ways: [&dyn Fn() -> Option<Det>; 10] = [
        &|| triangular(tab, p?),
        &|| separable(tab, p?),
        &|| vandermonde(tab, &fixed),
        &|| smith(tab, &fixed),
        &|| cauchy(tab, p?),
        &|| lemma(tab, p?),
        &|| step(tab, p?),
        &|| tridiagonal(tab, p?),
        &|| induction(tab, p?),
        &|| super::edge::toeplitz(tab, p?),
    ];
    ways.iter().find_map(|w| w().and_then(|d| settled(tab, t, d))).or_else(|| settled(tab, t, circulant(tab, &pieces)?))
}

/// N を n に戻して、小さい n の値と照らし合わせる
fn settled(tab: &Table, t: &T, d: Det) -> Option<Det> {
    let back = |f: &F| tab.put(f, P, &tab.letter(S)?);
    let whole = |h: &H| -> Option<H> {
        let prods = h.prods.iter().map(|p| Some(match p {
            Prod::Single { from, f } => Prod::Single { from: *from, f: back(f)? },
            Prod::Pairs(f) => Prod::Pairs(back(f)?),
            Prod::Doubled(f) => Prod::Doubled(back(f)?),
            Prod::Grid(f) => Prod::Grid(back(f)?),
            Prod::Divisors(f) => Prod::Divisors(back(f)?),
        })).collect::<Option<_>>()?;
        Some(H { f: back(&h.f)?, prods, ..h.clone() })
    };
    let answer = match &d.answer {
        Answer::Closed(h) => Answer::Closed(whole(h)?),
        // 漸化式の途中の D_k は N を止めた値なので、成分に大きさが入る行列では使えない
        Answer::Recurrence { a, b, first } => {
            if [a, b, first].iter().any(|f| tab.uses(f, P)) {
                return None;
            }
            d.answer.clone()
        }
        Answer::Linear { .. } => d.answer.clone(),
        Answer::Series { product, term } => Answer::Series { product: whole(product)?, term: back(term)? },
        Answer::Roots(f) => Answer::Roots(back(f)?),
    };
    let out = Det { answer, ..d };
    check(t, out.from, &|at| out.residue(tab, at)).then_some(out)
}

impl Det {
    /// 大きさ n の値の余り
    pub fn residue(&self, tab: &Table, at: &Env) -> Option<u64> {
        let m = at.modulus;
        let n = *at.whole.get(S)?;
        match &self.answer {
            Answer::Closed(h) => h.residue(tab, at),
            Answer::Recurrence { a, b, first } => {
                let (mut x, mut y) = (1, residue(tab, first, at)?);
                for k in 2..=n {
                    let at = at.clone().with(K, k);
                    let next = (mul_mod(residue(tab, a, &at)?, y, m) + m - mul_mod(residue(tab, b, &at)?, x, m)) % m;
                    (x, y) = (y, next);
                }
                Some(y)
            }
            Answer::Linear { c, first } => {
                let of = |l: &[F]| l.iter().map(|f| residue(tab, f, at)).collect::<Option<Vec<u64>>>();
                let (c, mut d) = (of(c)?, of(first)?);
                for k in d.len()..=n as usize {
                    d.push(c.iter().enumerate().fold(0, |s, (j, c)| (s + mul_mod(*c, d[k - j - 1], m)) % m));
                }
                d.get(n as usize).copied()
            }
            Answer::Series { product, term } => {
                let mut sum = 1;
                for k in 1..=n {
                    sum = (sum + residue(tab, term, &at.clone().with(K, k))?) % m;
                }
                Some(mul_mod(product.residue(tab, at)?, sum, m))
            }
            Answer::Roots(c) => {
                if (m - 1) % n as u64 != 0 {
                    return None;
                }
                let w = pow_mod(root(m)?, (m as u128 - 1) / n as u128, m);
                let row: Vec<u64> = (0..n).map(|k| residue(tab, c, &at.clone().with(K, k))).collect::<Option<_>>()?;
                Some((0..n).fold(1, |s, l| {
                    let sum = row.iter().enumerate().fold(0, |s, (k, c)| (s + mul_mod(*c, pow_mod(w, k as u128 * l as u128, m), m)) % m);
                    mul_mod(s, sum, m)
                }))
            }
        }
    }
}

/// $n\le12$ の 1 の原始 n 乗根を作れる数: 2・3・5・7・11 のどのべきでもない
fn root(m: u64) -> Option<u64> {
    (2..200).find(|g| [2, 3, 5, 7, 11].iter().all(|q| (m - 1) % q == 0 && pow_mod(*g, ((m - 1) / q) as u128, m) != 1))
}

/// 大きさ n（小さい数）の行列式の式
pub fn small(tab: &Table, t: &T, n: i64) -> Option<F> {
    let rows: Vec<Vec<F>> = (1..=n)
        .map(|i| {
            (1..=n)
                .map(|j| {
                    let at = t.put(S, &super::num(n as i128)).put(I, &super::num(i as i128)).put(J, &super::num(j as i128));
                    resolve(tab, &at, Region::Band(0))
                })
                .collect()
        })
        .collect::<Option<_>>()?;
    determinant(tab, rows)
}

/// 式の成分の行列式（割り算は、式の分数のまま）
pub fn determinant(tab: &Table, mut a: Vec<Vec<F>>) -> Option<F> {
    let n = a.len();
    let mut out = tab.int(1);
    for c in 0..n {
        let Some(r) = (c..n).find(|r| !tab.is_zero(&a[*r][c])) else { return Some(tab.int(0)) };
        if r != c {
            a.swap(r, c);
            out = tab.neg(&out);
        }
        out = tab.mul(&out, &a[c][c])?;
        for r in c + 1..n {
            let f = tab.div(&a[r][c], &a[c][c])?;
            if tab.is_zero(&f) {
                continue;
            }
            for k in c..n {
                a[r][k] = tab.sub(&a[r][k], &tab.mul(&f, &a[c][k])?)?;
            }
        }
    }
    Some(out)
}

fn closed(p: Product, from: i64, tab: &Table) -> (Answer, i64) {
    match p {
        Product::Is(h) => (Answer::Closed(*h), from),
        Product::ZeroFrom(k) => (Answer::Closed(H::of(tab.int(0))), k.max(from)),
    }
}

/// $\prod_{k=from}^nf(k)$（0 にならないとき）
pub(super) fn product_from(tab: &Table, f: &F, from: i64) -> Option<H> {
    if let Product::Is(h) = product(tab, f, from)? { Some(*h) } else { None }
}

fn zero(tab: &Table) -> Answer {
    Answer::Closed(H::of(tab.int(0)))
}

/// 番号 i だけの式を、番号 k の式に
pub(super) fn index(tab: &Table, f: &F) -> Option<F> {
    let k = tab.letter(K)?;
    tab.put(&tab.put(f, I, &k)?, J, &k)
}

fn triangular(tab: &Table, p: &Pieces) -> Option<Det> {
    let side = |f: &Option<F>, sign: i64| Pieces::is_zero(tab, f) && (1..=p.w).all(|c| p.band(sign * c).is_some_and(|f| tab.is_zero(f)));
    if !side(&p.low, -1) && !side(&p.up, 1) {
        return None;
    }
    let (answer, from) = closed(product(tab, &index(tab, p.diagonal()?)?, 1)?, 1, tab);
    Some(Det { answer, from, rule: Rule::Triangular })
}

/// $f(i,j)=\sum_ru_r(i)v_r(j)$（r の数は最小）
pub fn separate(tab: &Table, f: &F) -> Option<(Vec<F>, Vec<F>)> {
    let one = |p: Poly| F { p, q: Poly::constant(N, 1) };
    // 文字 k が、行の番号・列の番号のどちらを使うか
    let side = |k: usize| {
        let own = one(Poly::var(N, k));
        (tab.uses(&own, I), tab.uses(&own, J))
    };
    let (mut below_i, mut below_j) = (tab.int(1), tab.int(1));
    let (c, factors) = tab.factored(&f.q)?;
    for (g, m) in factors {
        let own = one(g);
        let slot = match (tab.uses(&own, I), tab.uses(&own, J)) {
            (true, true) => return None,
            (true, false) => &mut below_i,
            _ => &mut below_j,
        };
        *slot = tab.mul(slot, &tab.pow(&own, m)?)?;
    }
    below_j = tab.mul(&below_j, &tab.int(c))?;
    let (mut rows, mut cols): (Vec<Vec<u16>>, Vec<Vec<u16>>) = (Vec::new(), Vec::new());
    let mut cells: Vec<(usize, usize, F)> = Vec::new();
    for (e, c) in f.p.terms() {
        let (mut a, mut b, mut rest) = (vec![0; N], vec![0; N], vec![0; N]);
        for (k, d) in e.iter().enumerate().filter(|x| *x.1 > 0) {
            match side(k) {
                (true, true) => return None,
                (true, false) => a[k] = *d,
                (false, true) => b[k] = *d,
                (false, false) => rest[k] = *d,
            }
        }
        let place = |list: &mut Vec<Vec<u16>>, m: Vec<u16>| list.iter().position(|x| *x == m).unwrap_or_else(|| {
            list.push(m);
            list.len() - 1
        });
        cells.push((place(&mut rows, a), place(&mut cols, b), one(Poly::of_terms(N, [(rest, c)]).ok()?)));
    }
    let mut m = vec![vec![tab.int(0); cols.len()]; rows.len()];
    for (r, c, x) in cells {
        m[r][c] = tab.add(&m[r][c], &x)?;
    }
    // M = C·R（R は簡約した階段形の 0 でない行、C は M の軸の列）
    let first = m.clone();
    let pivots = reduce(tab, &mut m)?;
    let mono = |e: &Vec<u16>| Some(one(Poly::of_terms(N, [(e.clone(), 1)]).ok()?));
    let (mut us, mut vs) = (Vec::new(), Vec::new());
    for (r, c) in pivots.iter().enumerate() {
        let (mut u, mut v) = (tab.int(0), tab.int(0));
        for (k, e) in rows.iter().enumerate() {
            u = tab.add(&u, &tab.mul(&mono(e)?, &first[k][*c])?)?;
        }
        for (k, e) in cols.iter().enumerate() {
            v = tab.add(&v, &tab.mul(&mono(e)?, &m[r][k])?)?;
        }
        us.push(tab.div(&u, &below_i)?);
        vs.push(tab.div(&v, &below_j)?);
    }
    Some((us, vs))
}

/// 簡約した階段形にして、軸の列を返す
pub(super) fn reduce(tab: &Table, m: &mut [Vec<F>]) -> Option<Vec<usize>> {
    let mut pivots = Vec::new();
    let width = m.first().map_or(0, Vec::len);
    for c in 0..width {
        let r = pivots.len();
        let Some(k) = (r..m.len()).find(|k| !tab.is_zero(&m[*k][c])) else { continue };
        m.swap(r, k);
        let lead = m[r][c].clone();
        for x in m[r].iter_mut() {
            *x = tab.div(x, &lead)?;
        }
        let top = m[r].clone();
        for (k, row) in m.iter_mut().enumerate() {
            if k != r && !tab.is_zero(&row[c]) {
                let f = row[c].clone();
                for (x, y) in row.iter_mut().zip(&top) {
                    *x = tab.sub(x, &tab.mul(&f, y)?)?;
                }
            }
        }
        pivots.push(c);
    }
    Some(pivots)
}

/// 全部の成分が同じ式（対角も）なら、その式
pub fn uniform<'a>(tab: &Table, p: &'a Pieces) -> Option<&'a F> {
    let (low, up) = (p.low.as_ref()?, p.up.as_ref()?);
    (p.w == 0 && low == up && index(tab, low)? == index(tab, p.diagonal()?)?).then_some(low)
}

fn separable(tab: &Table, p: &Pieces) -> Option<Det> {
    let (us, _) = separate(tab, uniform(tab, p)?)?;
    let s = us.len();
    Some(Det { answer: zero(tab), from: s as i64 + 1, rule: Rule::Separable(s) })
}

/// 対角 e(k) ＋ 分けられる成分
fn lemma(tab: &Table, p: &Pieces) -> Option<Det> {
    let (low, up) = (p.low.as_ref()?, p.up.as_ref()?);
    if p.w != 0 || low != up {
        return None;
    }
    let (us, vs) = separate(tab, low)?;
    let s = us.len();
    if s == 0 || s > 3 {
        return None;
    }
    let e = tab.sub(&index(tab, p.diagonal()?)?, &index(tab, low)?)?;
    if tab.is_zero(&e) {
        return None;
    }
    let Product::Is(h) = product(tab, &e, 1)? else { return None };
    let term = |r: usize, t: usize| tab.div(&index(tab, &tab.mul(&us[t], &vs[r])?)?, &e);
    let total = |r: usize, t: usize| tab.total(&term(r, t)?, K, &tab.int(1), &tab.letter(S)?);
    let sums: Option<Vec<Vec<F>>> = (0..s).map(|r| (0..s).map(|t| tab.add(&total(r, t)?, &tab.int(i128::from(r == t)))).collect()).collect();
    let answer = match sums {
        Some(m) => Answer::Closed(h.mul(tab, &H::of(determinant(tab, m)?))?),
        None if s == 1 => Answer::Series { product: *h, term: term(0, 0)? },
        None => return None,
    };
    Some(Det { answer, from: 1, rule: Rule::Lemma(s) })
}

/// 対角の下が $p(i)q(j)$、上が $r(i)s(j)$: 終わりの行・列から 1 つ前の行・列の倍を引くと、三重対角になる
fn step(tab: &Table, p: &Pieces) -> Option<Det> {
    if p.w != 0 {
        return None;
    }
    let one = |f: &Option<F>| -> Option<[F; 2]> {
        let (u, v) = separate(tab, f.as_ref()?)?;
        let ([u], [v]) = (u.as_slice(), v.as_slice()) else { return None };
        Some([index(tab, u)?, index(tab, v)?])
    };
    let ([p1, q1], [r1, s1]) = (one(&p.low)?, one(&p.up)?);
    let d = index(tab, p.diagonal()?)?;
    if !tab.never_zero(&p1.p, K, 1)? || !tab.never_zero(&s1.p, K, 1)? {
        return None;
    }
    let back = |f: &F| tab.shift(f, K, -1);
    let (alpha, beta) = (tab.div(&p1, &back(&p1)?)?, tab.div(&s1, &back(&s1)?)?);
    // (n, n−1) と (n−1, n)
    let lower = tab.sub(&tab.mul(&p1, &back(&q1)?)?, &tab.mul(&alpha, &back(&d)?)?)?;
    let upper = tab.sub(&tab.mul(&back(&r1)?, &s1)?, &tab.mul(&beta, &back(&d)?)?)?;
    let a = tab.sub(&tab.sub(&d, &tab.mul(&alpha, &tab.mul(&back(&r1)?, &s1)?)?)?, &tab.mul(&beta, &lower)?)?;
    let b = tab.mul(&lower, &upper)?;
    let (answer, from) = recurrence(tab, &a, &b, &tab.at(&d, K, 1)?)?;
    Some(Det { answer, from, rule: Rule::Step })
}

fn tridiagonal(tab: &Table, p: &Pieces) -> Option<Det> {
    if p.w != 1 || !Pieces::is_zero(tab, &p.low) || !Pieces::is_zero(tab, &p.up) {
        return None;
    }
    let a = index(tab, p.diagonal()?)?;
    let b = tab.mul(&tab.shift(&index(tab, p.band(1)?)?, K, -1)?, &index(tab, p.band(-1)?)?)?;
    let (answer, from) = recurrence(tab, &a, &b, &tab.at(&a, K, 1)?)?;
    Some(Det { answer, from, rule: Rule::Tridiagonal })
}

/// 平方根（式の 2 乗のとき）
fn root_of(tab: &Table, f: &F) -> Option<F> {
    let half = |p: &Poly| -> Option<F> {
        let (c, factors) = tab.factored(p)?;
        let r = (0..=(c as f64).sqrt() as i128 + 1).rev().find(|r| r * r == c)?;
        factors.into_iter().try_fold(tab.int(r), |s, (g, m)| {
            (m % 2 == 0).then_some(())?;
            tab.mul(&s, &tab.pow(&F { p: g, q: Poly::constant(N, 1) }, m / 2)?)
        })
    };
    tab.div(&half(&f.p)?, &half(&f.q)?)
}

/// $D_n=a(n)D_{n-1}-b(n)D_{n-2}$、$D_0=1$、$D_1$ の閉じた形（無ければ漸化式のまま）
pub(super) fn recurrence(tab: &Table, a: &F, b: &F, first: &F) -> Option<(Answer, i64)> {
    if tab.is_zero(b) {
        let start = H::of(first.clone());
        return Some(match product(tab, a, 2)? {
            Product::Is(h) => (Answer::Closed(h.mul(tab, &start)?), 1),
            Product::ZeroFrom(k) => (zero(tab), k),
        });
    }
    if !tab.uses(a, K) && !tab.uses(b, K) {
        if let Some(f) = constant(tab, a, b, first) {
            return Some((Answer::Closed(H::of(f)), 1));
        }
    }
    // 比 D_n/D_{n−1} が n の分数式なら、漸化式に入れて確かめる
    let mut d = vec![tab.int(1), first.clone()];
    for n in 2..=9i64 {
        let next = tab.sub(&tab.mul(&tab.at(a, K, n)?, &d[n as usize - 1])?, &tab.mul(&tab.at(b, K, n)?, &d[n as usize - 2])?);
        match next {
            Some(x) => d.push(x),
            None => break,
        }
    }
    let ratio = || -> Option<Answer> {
        let values: Vec<(i64, F)> = (1..d.len()).map(|k| Some((k as i64, tab.div(&d[k], &d[k - 1])?))).collect::<Option<_>>()?;
        let r = fit(tab, &values, &bases(tab, &[a, b])?)?;
        let before = tab.shift(&r, K, -1)?;
        let same = tab.sub(a, &tab.div(b, &before)?)? == r && tab.at(&r, K, 1)? == *first;
        if !same || !tab.never_zero(&r.p, K, 1)? {
            return None;
        }
        match product(tab, &r, 1)? {
            Product::Is(h) => Some(Answer::Closed(*h)),
            Product::ZeroFrom(_) => None,
        }
    };
    Some((ratio().unwrap_or_else(|| Answer::Recurrence { a: a.clone(), b: b.clone(), first: first.clone() }), 1))
}

/// 係数が n によらない漸化式の、特性方程式の根が式で書けるとき
pub(super) fn constant(tab: &Table, a: &F, b: &F, first: &F) -> Option<F> {
    let n = Lin::var(S);
    let disc = tab.sub(&tab.mul(a, a)?, &tab.mul(b, &tab.int(4))?)?;
    let half = tab.ratio(1, 2)?;
    if tab.is_zero(&disc) {
        // D_n = (1+(D_1/r−1)n) r^n
        let r = tab.mul(a, &half)?;
        let slope = tab.sub(&tab.div(first, &r)?, &tab.int(1))?;
        return tab.mul(&tab.add(&tab.int(1), &tab.mul(&slope, &tab.letter(S)?)?)?, &tab.power(&r, &n)?);
    }
    let w = root_of(tab, &disc)?;
    let (r1, r2) = (tab.mul(&tab.add(a, &w)?, &half)?, tab.mul(&tab.sub(a, &w)?, &half)?);
    let c1 = tab.div(&tab.sub(first, &r2)?, &w)?;
    let c2 = tab.sub(&tab.int(1), &c1)?;
    tab.add(&tab.mul(&c1, &tab.power(&r1, &n)?)?, &tab.mul(&c2, &tab.power(&r2, &n)?)?)
}

/// 分子と分母に使う関数の組: 1, k, k² と、成分に出てくるべき
pub(super) fn bases(tab: &Table, fs: &[&F]) -> Option<Vec<Vec<F>>> {
    let k = tab.letter(K)?;
    let one = tab.int(1);
    let mut out = vec![vec![one.clone()], vec![one.clone(), k.clone()], vec![one.clone(), k.clone(), tab.mul(&k, &k)?]];
    let mut powers: Vec<F> = Vec::new();
    for f in fs {
        for v in f.p.vars().into_iter().chain(f.q.vars()) {
            if let Atom::Power(b, _) = tab.atom(v) {
                let x = tab.based(&b, &Lin::var(K), 1)?;
                if !powers.contains(&x) {
                    powers.push(x);
                }
            }
        }
    }
    for x in &powers {
        out.push(vec![one.clone(), x.clone()]);
        out.push(vec![one.clone(), tab.mul(x, x)?]);
    }
    for x in &powers {
        out.push(vec![one.clone(), k.clone(), x.clone()]);
        out.push(vec![one.clone(), k.clone(), x.clone(), tab.mul(&k, x)?]);
    }
    Some(out)
}

/// 番号ごとの値に合う分数式（未知数の数より 1 つ以上多い値で確かめる）
pub(super) fn fit(tab: &Table, values: &[(i64, F)], bases: &[Vec<F>]) -> Option<F> {
    bases.iter().find_map(|b| {
        let m = b.len();
        if values.len() < 2 * m + 1 {
            return None;
        }
        let mut rows: Vec<Vec<F>> = values
            .iter()
            .map(|(k, v)| {
                let at: Vec<F> = b.iter().map(|f| tab.at(f, K, *k)).collect::<Option<_>>()?;
                at.iter().cloned().map(Some).chain(at.iter().map(|x| tab.mul(&tab.neg(x), v))).collect::<Option<Vec<F>>>()
            })
            .collect::<Option<_>>()?;
        let pivots = reduce(tab, &mut rows)?;
        let free = (0..2 * m).find(|c| !pivots.contains(c))?;
        let mut c = vec![tab.int(0); 2 * m];
        c[free] = tab.int(1);
        for (r, p) in pivots.iter().enumerate() {
            c[*p] = tab.neg(&rows[r][free]);
        }
        let side = |c: &[F]| c.iter().zip(b).try_fold(tab.int(0), |s, (x, f)| tab.add(&s, &tab.mul(x, f)?));
        let out = tab.div(&side(&c[..m])?, &side(&c[m..])?)?;
        values.iter().all(|(k, v)| tab.at(&out, K, *k).as_ref() == Some(v)).then_some(out)
    })
}

/// 対角の下が $\sum p_x(i)q_x(j)$、上が $\sum r_y(i)s_y(j)$: k 段まで掃き出した残りは $p^{\mathsf T}(i)(\dots)G_k\dots$ の形で、小さな行列 $G_k$ だけで決まる。
/// $G_k$ と軸 $\delta_k$ を k の式で当て、$k-1$ から k へ進む式に入れて確かめる
fn induction(tab: &Table, p: &Pieces) -> Option<Det> {
    if p.w != 0 {
        return None;
    }
    let found = |shift: bool| -> Option<Det> {
        let x = if shift { tab.letter(X)? } else { tab.int(0) };
        let moved = |f: &Option<F>| tab.add(f.as_ref()?, &x);
        let (low, up, d) = (moved(&p.low)?, moved(&p.up)?, index(tab, &tab.add(p.diagonal()?, &x)?)?);
        let split = |f: &F| -> Option<(Vec<F>, Vec<F>)> {
            let (u, v) = separate(tab, f)?;
            Some((u.iter().map(|f| index(tab, f)).collect::<Option<_>>()?, v.iter().map(|f| index(tab, f)).collect::<Option<_>>()?))
        };
        let ((ps, qs), (rs, ss)) = (split(&low)?, split(&up)?);
        let (a, b) = (ps.len(), ss.len());
        if a == 0 || b == 0 || a > 3 || b > 3 {
            return None;
        }
        // 1 段の進み: G_{k−1} から (δ_k, G_k)
        type Grid = Vec<Vec<F>>;
        let advance = |g: &Grid, at: &dyn Fn(&F) -> Option<F>| -> Option<(F, Option<Grid>)> {
            let of = |l: &[F]| l.iter().map(at).collect::<Option<Vec<F>>>();
            let (p, q, r, s) = (of(&ps)?, of(&qs)?, of(&rs)?, of(&ss)?);
            let gs: Vec<F> = (0..a).map(|x| (0..b).try_fold(tab.int(0), |t, y| tab.add(&t, &tab.mul(&g[x][y], &s[y])?))).collect::<Option<_>>()?;
            let pg: Vec<F> = (0..b).map(|y| (0..a).try_fold(tab.int(0), |t, x| tab.add(&t, &tab.mul(&p[x], &g[x][y])?))).collect::<Option<_>>()?;
            let delta = (0..a).try_fold(at(&d)?, |t, x| tab.sub(&t, &tab.mul(&p[x], &gs[x])?))?;
            if tab.is_zero(&delta) {
                return Some((delta, None));
            }
            let mut next = g.clone();
            for x in 0..a {
                let left = tab.div(&tab.sub(&q[x], &gs[x])?, &delta)?;
                for y in 0..b {
                    next[x][y] = tab.add(&g[x][y], &tab.mul(&left, &tab.sub(&r[y], &pg[y])?)?)?;
                }
            }
            Some((delta, Some(next)))
        };
        let list = bases(tab, &[&low, &up, &d])?;
        let need = if shift { 7 } else { 9 };
        let mut g: Grid = vec![vec![tab.int(0); b]; a];
        let mut steps: Vec<(F, Grid)> = Vec::new();
        for k in 1..=need {
            let (delta, next) = advance(&g, &|f| tab.at(f, K, k))?;
            g = next?;
            steps.push((delta, g.clone()));
        }
        let along = |f: &dyn Fn(&(F, Grid)) -> F| -> Vec<(i64, F)> { steps.iter().enumerate().map(|(k, s)| (k as i64 + 1, f(s))).collect() };
        // 初めの 1 段だけ形の違うことがあるので、2 段目からでも試す
        (1..=2i64).find_map(|from| {
            let late = |v: Vec<(i64, F)>| v.into_iter().filter(|x| x.0 >= from).collect::<Vec<_>>();
            let delta = fit(tab, &late(along(&|s| s.0.clone())), &list)?;
            let mut form: Grid = Vec::new();
            for x in 0..a {
                form.push((0..b).map(|y| fit(tab, &late(along(&|s| s.1[x][y].clone())), &list)).collect::<Option<_>>()?);
            }
            // k > from で、k−1 の形から k の形が出るか
            let before: Grid = form.iter().map(|r| r.iter().map(|f| tab.shift(f, K, -1)).collect::<Option<_>>()).collect::<Option<_>>()?;
            let (d2, next) = advance(&before, &|f| Some(f.clone()))?;
            if d2 != delta || next? != form || !tab.never_zero(&delta.p, K, from)? || !tab.never_zero(&delta.q, K, from)? {
                return None;
            }
            let start = (1..from).try_fold(tab.int(1), |s, k| tab.mul(&s, &steps[k as usize - 1].0))?;
            let Product::Is(h) = product(tab, &delta, from)? else { return None };
            let mut h = h.mul(tab, &H::of(start))?;
            if shift {
                if h.prods.iter().any(|p| matches!(p, Prod::Single { f, .. } if tab.uses(f, X))) || h.tri.iter().any(|t| matches!(&t.0, super::field::Base::Poly(p) if tab.uses(&F { p: p.clone(), q: Poly::constant(N, 1) }, X))) {
                    return None;
                }
                h.f = tab.put(&h.f, X, &tab.int(0))?;
            }
            Some(Det { answer: Answer::Closed(h), from: from.max(1), rule: Rule::Induction })
        })
    };
    found(false).or_else(|| found(true))
}

/// 1 次式 αk+β の差の積 $\prod_{i<j}(x_j-x_i)$ と、そのほか
fn pairs(tab: &Table, x: &F) -> Option<H> {
    let slope = tab.sub(&tab.shift(x, K, 1)?, x)?;
    if !tab.uses(&slope, K) && !tab.is_zero(&slope) {
        // α^{n(n−1)/2} Π_{k<n}k!
        let mut h = super::closed::triangle(tab, &slope, 1)?;
        h.sup += 1;
        return Some(h);
    }
    let at = |v: &str| tab.put(x, K, &tab.letter(v)?);
    Some(H::of(tab.int(1)).with(Prod::Pairs(tab.sub(&at(J)?, &at(I)?)?)))
}

/// 列（か行）が、$x_i$ の 0, 1, 2, … 次式になっている行列
fn vandermonde(tab: &Table, t: &T) -> Option<Det> {
    let turned = || t.put(I, &T::Var("#t".into())).put(J, &T::Var(I.into())).put("#t", &T::Var(J.into()));
    nodes(tab, t).or_else(|| nodes(tab, &turned()))
}

fn nodes(tab: &Table, t: &T) -> Option<Det> {
    let parts: Vec<&T> = if let T::Mul(l) = t { l.iter().collect() } else { vec![t] };
    let plain = |t: &T| resolve(tab, t, Region::Low(0)).filter(|_| !t.any(&|t| matches!(t, T::Max(_) | T::Min(_) | T::Abs(_) | T::Sign(_) | T::Mod(..) | T::Cases(..) | T::Gcd(..) | T::Lcm(..))));
    let mut scale = tab.int(1);
    let mut main = None;
    for p in parts {
        // 行だけ・列だけの因子は、行列式の外に出る
        match plain(p).filter(|f| !(tab.uses(f, I) && tab.uses(f, J))) {
            Some(f) => scale = tab.mul(&scale, &index(tab, &f)?)?,
            None if main.is_none() => main = Some(p),
            None => return None,
        }
    }
    let only = |f: &F, v: &str, other: &str| tab.uses(f, v) && !tab.uses(f, other);
    let (x, extra, rule) = match main? {
        T::Pow(a, b) => {
            let (a, e) = (plain(a)?, plain(b)?);
            if only(&a, I, J) && !tab.uses(&e, I) {
                let l = tab.lin(&e).filter(|l| l.get(J) == 1 && l.of.len() == 1)?;
                (a.clone(), tab.pow(&a, l.c + 1)?, Rule::Vandermonde)
            } else if !tab.uses(&a, I) && !tab.uses(&a, J) {
                // a^{A(i)j+B(i)}: 節点は a^{A(i)}
                let slope = tab.sub(&tab.shift(&e, J, 1)?, &e)?;
                let rest = tab.at(&e, J, 1)?;
                if tab.uses(&slope, J) || !tab.uses(&slope, I) || tab.uses(&rest, J) {
                    return None;
                }
                (tab.power(&a, &tab.lin(&slope)?)?, tab.power(&a, &tab.lin(&rest)?)?, Rule::Vandermonde)
            } else {
                return None;
            }
        }
        T::Binom(a, b) => {
            // C(X(i)+Y(j), j−1) は X の j−1 次式で、いちばん高い係数は 1/(j−1)!
            let (a, b) = (plain(a)?, plain(b)?);
            let l = tab.lin(&b).filter(|l| l.get(J) == 1 && l.of.len() == 1 && l.c == -1);
            l?;
            let y = tab.at(&a, I, 0)?;
            let x = tab.sub(&a, &y)?;
            if !only(&x, I, J) {
                return None;
            }
            (x, tab.int(1), Rule::Polynomial)
        }
        _ => return None,
    };
    let mut h = pairs(tab, &index(tab, &x)?)?;
    if rule == Rule::Polynomial {
        h.sup -= 1;
    }
    let Product::Is(rest) = product(tab, &tab.mul(&scale, &index(tab, &extra)?)?, 1)? else { return None };
    Some(Det { answer: Answer::Closed(h.mul(tab, &rest)?), from: 1, rule })
}

/// $\frac{g(i)h(j)}{x_i+y_j}$
fn cauchy(tab: &Table, p: &Pieces) -> Option<Det> {
    let f = uniform(tab, p)?;
    let one = |p: Poly| F { p, q: Poly::constant(N, 1) };
    let mut sum = None;
    for (g, m) in tab.factored(&f.q)?.1 {
        let own = one(g);
        if tab.uses(&own, I) && tab.uses(&own, J) {
            if m != 1 || sum.is_some() {
                return None;
            }
            sum = Some(own);
        }
    }
    let sum = sum?;
    // 行の番号だけの項と、残り
    let y = tab.at(&sum, I, 0)?;
    let x = tab.sub(&sum, &y).filter(|x| tab.uses(x, I) && !tab.uses(x, J));
    let (x, y) = match x {
        Some(x) => (x, y),
        // 数列 x_i は、番号に 0 を入れても消えない: 項ごとに分ける
        None => {
            let (mut x, mut y) = (tab.int(0), tab.int(0));
            for (e, c) in sum.p.terms() {
                let t = one(Poly::of_terms(N, [(e.to_vec(), c)]).ok()?);
                match (tab.uses(&t, I), tab.uses(&t, J)) {
                    (true, true) => return None,
                    (true, false) => x = tab.add(&x, &t)?,
                    _ => y = tab.add(&y, &t)?,
                }
            }
            (x, y)
        }
    };
    let (us, vs) = separate(tab, &tab.mul(f, &sum)?)?;
    let ([u], [v]) = (us.as_slice(), vs.as_slice()) else { return None };
    let Product::Is(rest) = product(tab, &index(tab, &tab.mul(u, v)?)?, 1)? else { return None };
    let h = rest.mul(tab, &pairs(tab, &index(tab, &x)?)?)?.mul(tab, &pairs(tab, &index(tab, &y)?)?)?;
    let answer = Answer::Closed(h.with(Prod::Grid(tab.div(&tab.int(1), &sum)?)));
    Some(Det { answer, from: 1, rule: Rule::Cauchy })
}

/// 最大公約数の式 $g(i)h(j)f(\gcd(i,j))$
fn smith(tab: &Table, t: &T) -> Option<Det> {
    const G: &str = "#g";
    if !t.any(&|t| matches!(t, T::Gcd(..) | T::Lcm(..))) {
        return None;
    }
    // gcd(i,j)・lcm(i,j) = ij/gcd(i,j) を文字に替える（ほかの gcd が残れば、読めない）
    fn swap(t: &T) -> T {
        let own = |a: &T, b: &T| matches!((a, b), (T::Var(x), T::Var(y)) if x == I && y == J || x == J && y == I);
        let all = |l: &[T]| l.iter().map(swap).collect::<Vec<_>>();
        match t {
            T::Gcd(a, b) if own(a, b) => T::Var(G.into()),
            T::Lcm(a, b) if own(a, b) => T::Mul(vec![(**a).clone(), (**b).clone(), T::Pow(Box::new(T::Var(G.into())), Box::new(T::Num(-1, 1)))]),
            T::Add(l) => T::Add(all(l)),
            T::Mul(l) => T::Mul(all(l)),
            T::Pow(a, b) => T::Pow(Box::new(swap(a)), Box::new(swap(b))),
            _ => t.clone(),
        }
    }
    let t = swap(t);
    if t.any(&|t| matches!(t, T::Gcd(..) | T::Lcm(..) | T::Cases(..))) {
        return None;
    }
    let f = resolve(tab, &t, Region::Low(0))?;
    let (mut own, mut rest) = (tab.int(1), tab.int(1));
    for (p, sign) in [(&f.p, 1), (&f.q, -1)] {
        let (c, factors) = tab.factored(p)?;
        rest = tab.mul(&rest, &tab.pow(&tab.int(c), sign)?)?;
        for (g, m) in factors {
            let x = F { p: g, q: Poly::constant(N, 1) };
            let slot = match (tab.uses(&x, G), tab.uses(&x, I), tab.uses(&x, J)) {
                (true, false, false) => &mut own,
                (true, ..) | (_, true, true) => return None,
                _ => &mut rest,
            };
            *slot = tab.mul(slot, &tab.pow(&x, m * sign)?)?;
        }
    }
    let Product::Is(h) = product(tab, &index(tab, &rest)?, 1)? else { return None };
    let own = tab.put(&own, G, &tab.letter(K)?)?;
    Some(Det { answer: Answer::Closed(h.with(Prod::Divisors(own))), from: 1, rule: Rule::Smith })
}

/// 成分が $c_{(j-i)\bmod n}$ の行列
fn circulant(tab: &Table, p: &Pieces) -> Option<Det> {
    let (low, up) = (p.low.as_ref()?, p.up.as_ref()?);
    let slid = |f: &F| tab.shift(&tab.shift(f, I, 1)?, J, 1);
    if p.w != 0 || slid(up)? != *up {
        return None;
    }
    let round = tab.put(up, J, &tab.of_lin(&Lin { of: [(J.to_string(), 1), (P.to_string(), 1)].into(), c: 0 })?)?;
    if round != *low {
        return None;
    }
    let row = tab.put(&tab.at(up, I, 0)?, J, &tab.letter(K)?)?;
    (tab.at(&row, K, 0)? == *p.diagonal()?).then_some(Det { answer: Answer::Roots(row), from: 1, rule: Rule::Circulant })
}

/// 小さい n の値だけから式を当てる（証明は無い）
fn guess(tab: &Table, t: &T) -> Option<Det> {
    let mut left = Vec::new();
    t.letters(&mut left);
    if left.iter().any(|v| ![I, J, S].contains(&v.as_str())) || t.any(&|t| matches!(t, T::Seq(..))) {
        return None;
    }
    let mut d: Vec<Rat> = Vec::new();
    for n in 1..=12 {
        match entries(t, n, n, n).and_then(rational) {
            Some(x) => d.push(x),
            None => break,
        }
    }
    if (d.len() as i64) < CHECKED {
        return None;
    }
    let as_f = |r: &Rat| tab.ratio(r.n, r.d);
    let mut powers = vec![tab.power(&tab.int(-1), &Lin::var(K))?];
    for b in [2, 3] {
        powers.push(tab.power(&tab.int(b), &Lin::var(K))?);
    }
    let list = bases(tab, &powers.iter().collect::<Vec<_>>())?;
    let last = d.len() as i64;
    let done = |h: H| {
        let out = Det { answer: Answer::Closed(h), from: 1, rule: Rule::Guess(last) };
        let same = (1..=last).all(|n| {
            let at = Env::new(&[(S, n)]);
            out.residue(tab, &at) == Some(mul_mod(super::int_mod(d[n as usize - 1].n, at.modulus), inv_mod(super::int_mod(d[n as usize - 1].d, at.modulus), at.modulus).unwrap_or(0), at.modulus))
        });
        same.then_some(out)
    };
    if d.iter().all(|x| x.is_zero()) {
        return done(H::of(tab.int(0)));
    }
    // 値そのもの
    let values: Vec<(i64, F)> = d.iter().enumerate().map(|(k, x)| Some((k as i64 + 1, as_f(x)?))).collect::<Option<_>>()?;
    if let Some(f) = fit(tab, &values, &list).and_then(|f| tab.put(&f, K, &tab.letter(S)?)) {
        if let Some(d) = done(H::of(f)) {
            return Some(d);
        }
    }
    // 隣との比
    if d.iter().any(|x| x.is_zero()) {
        return None;
    }
    let ratios: Vec<(i64, F)> = values.windows(2).map(|w| Some((w[1].0, tab.div(&w[1].1, &w[0].1)?))).collect::<Option<_>>()?;
    let r = fit(tab, &ratios, &list)?;
    let Product::Is(h) = product(tab, &r, 2)? else { return None };
    done(h.mul(tab, &H::of(values[0].1.clone()))?)
}

/// 分数の行列式
pub fn rational(mut a: Vec<Vec<Rat>>) -> Option<Rat> {
    let n = a.len();
    let mut out = Rat::ONE;
    for c in 0..n {
        let Some(r) = (c..n).find(|r| !a[*r][c].is_zero()) else { return Some(Rat::ZERO) };
        if r != c {
            a.swap(r, c);
            out = out.neg();
        }
        out = out.mul(a[c][c])?;
        let inv = a[c][c].inv()?;
        for r in c + 1..n {
            let f = a[r][c].mul(inv)?;
            if f.is_zero() {
                continue;
            }
            for k in c..n {
                a[r][k] = a[r][k].add(f.mul(a[c][k])?.neg())?;
            }
        }
    }
    Some(out)
}
