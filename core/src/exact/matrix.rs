//! 厳密な行列（計画 `docs/plan-exact-areas.md` の LA0）。
//!
//! 成分は [`Term`]（分数・根号・文字）。掃き出しは成分の式のまま行い、ピボットが 0 かは [`ball::is_zero`] で決める
//! （構造で 0 でなく、値で 0 を含まなければ 0 でない）。

use super::ball;
use super::num::{self, Int, Rat};
use super::term::{add, mul, neg, pow, Term};
use super::Stop;

/// 行列
#[derive(Debug, Clone, PartialEq)]
pub struct EMat {
    pub rows: usize,
    pub cols: usize,
    pub a: Vec<Term>,
}

impl EMat {
    pub fn at(&self, i: usize, j: usize) -> &Term {
        &self.a[i * self.cols + j]
    }

    pub fn of_term(t: &Term) -> Option<EMat> {
        match t {
            Term::Matrix(r, c, v) => Some(EMat { rows: *r, cols: *c, a: v.clone() }),
            Term::Tuple(v) => Some(EMat { rows: v.len(), cols: 1, a: v.clone() }),
            _ => None,
        }
    }

    /// Term に戻す（n × 1 は組、1 × 1 は数。今の道の `Mat::into_expr` と同じ）
    pub fn into_term(self) -> Term {
        if self.rows == 1 && self.cols == 1 {
            return self.a.into_iter().next().unwrap();
        }
        if self.cols == 1 {
            return Term::Tuple(self.a);
        }
        Term::Matrix(self.rows, self.cols, self.a)
    }

    pub fn identity(n: usize) -> EMat {
        let mut a = vec![Term::zero(); n * n];
        for i in 0..n {
            a[i * n + i] = Term::one();
        }
        EMat { rows: n, cols: n, a }
    }

    /// i 行と j 列（1 始まり）を除いた小行列
    pub fn without(&self, i: &super::num::Int, j: &super::num::Int) -> Option<EMat> {
        let inside = |k: &super::num::Int, n: usize| usize::try_from(k).ok().filter(|k| (1..=n).contains(k)).map(|k| k - 1);
        let (i, j) = (inside(i, self.rows)?, inside(j, self.cols)?);
        if self.rows < 2 || self.cols < 2 {
            return None;
        }
        let a = (0..self.rows * self.cols).filter(|k| k / self.cols != i && k % self.cols != j).map(|k| self.a[k].clone()).collect();
        Some(EMat { rows: self.rows - 1, cols: self.cols - 1, a })
    }

    /// 符号を付けない置換の和（使った列の組ごとに覚える）
    pub fn permanent(&self) -> Option<Term> {
        let n = self.rows;
        if n != self.cols || n > 12 {
            return None;
        }
        let mut now = vec![Term::one(); 1 << n];
        for set in 1usize..1 << n {
            let row = set.count_ones() as usize - 1;
            now[set] = add((0..n).filter(|c| set >> c & 1 == 1).map(|c| mul(vec![self.at(row, c).clone(), now[set & !(1 << c)].clone()])).collect());
        }
        now.pop()
    }

    pub fn transpose(&self) -> EMat {
        let mut a = Vec::with_capacity(self.a.len());
        for j in 0..self.cols {
            for i in 0..self.rows {
                a.push(self.at(i, j).clone());
            }
        }
        EMat { rows: self.cols, cols: self.rows, a }
    }
}

/// 0 か（構造か、値で）。値が計算できない（文字を含む）なら、構造で 0 でなければ 0 でないとみなす
pub(crate) fn is_zero(t: &Term) -> bool {
    if t.is_zero() {
        return true;
    }
    if !t.is_number() {
        return false;
    }
    let mut rules = Vec::new();
    ball::is_zero(t, &mut rules).unwrap_or(false)
}

pub fn add_m(x: &EMat, y: &EMat) -> Result<EMat, Stop> {
    if x.rows != y.rows || x.cols != y.cols {
        return Err(Stop::NotFound("行列の大きさが違います".into()));
    }
    Ok(EMat { rows: x.rows, cols: x.cols, a: x.a.iter().zip(&y.a).map(|(p, q)| add(vec![p.clone(), q.clone()])).collect() })
}

pub fn scale(c: &Term, x: &EMat) -> EMat {
    EMat { rows: x.rows, cols: x.cols, a: x.a.iter().map(|p| mul(vec![c.clone(), p.clone()])).collect() }
}

pub fn mul_m(x: &EMat, y: &EMat) -> Result<EMat, Stop> {
    if x.cols != y.rows {
        return Err(Stop::NotFound("行列の積の大きさが合いません".into()));
    }
    let mut a = Vec::with_capacity(x.rows * y.cols);
    for i in 0..x.rows {
        for j in 0..y.cols {
            a.push(add((0..x.cols).map(|k| mul(vec![x.at(i, k).clone(), y.at(k, j).clone()])).collect()));
        }
    }
    Ok(EMat { rows: x.rows, cols: y.cols, a })
}

/// 係数の並び（低い次数から）の多項式に行列を入れる（文書 37 の LN4）
pub fn polynomial(c: &[Term], m: &EMat) -> Result<EMat, Stop> {
    if m.rows != m.cols {
        return Err(Stop::NotFound("多項式に入れる行列は、正方行列にしてください".into()));
    }
    let n = m.rows;
    let mut out = EMat { rows: n, cols: n, a: vec![Term::zero(); n * n] };
    for c in c.iter().rev() {
        out = add_m(&mul_m(&out, m)?, &scale(c, &EMat::identity(n)))?;
    }
    Ok(out)
}

/// 整数乗（くり返し 2 乗。負は逆行列のべき）。成分が数ならどこまでも正確に、文字があれば 64 乗まで
pub fn power(m: &EMat, k: i64) -> Result<EMat, Stop> {
    if m.rows != m.cols {
        return Err(Stop::NotFound("行列のべきは正方行列に使ってください".into()));
    }
    if k.abs() > 64 && !m.a.iter().all(|t| t.as_rat().is_some()) || k.abs() > 100_000 {
        return Err(Stop::NotFound("行列のべきが大きすぎます".into()));
    }
    let mut base = if k < 0 { inverse(m)? } else { m.clone() };
    let mut out = EMat::identity(m.rows);
    let mut e = k.unsigned_abs();
    // 文字のある式は、順に掛ける（今までと同じ形の式になる）
    if !m.a.iter().all(|t| t.as_rat().is_some()) {
        for _ in 0..e {
            out = mul_m(&out, &base)?;
        }
        return Ok(out);
    }
    while e > 0 {
        if super::exhausted() {
            return Err(Stop::TimeUp);
        }
        if e & 1 == 1 {
            out = mul_m(&out, &base)?;
        }
        e >>= 1;
        if e > 0 {
            base = mul_m(&base, &base)?;
        }
    }
    Ok(out)
}

/// 行列の部分・成分（[`crate::views::matrix_language::Place`]）
pub(crate) fn taken(m: &EMat, place: &crate::views::matrix_language::Place) -> Result<EMat, Stop> {
    let (rows, cols, at) = place.pick(m.rows, m.cols).map_err(Stop::NotFound)?;
    Ok(EMat { rows, cols, a: at.into_iter().map(|k| m.a[k].clone()).collect() })
}

/// クロネッカー積
pub fn kronecker(x: &EMat, y: &EMat) -> Result<EMat, Stop> {
    let (rows, cols) = (x.rows * y.rows, x.cols * y.cols);
    crate::expand::linalg::check_numbers(rows, cols).map_err(Stop::NotFound)?;
    let at = |i: usize, j: usize| mul(vec![x.at(i / y.rows, j / y.cols).clone(), y.at(i % y.rows, j % y.cols).clone()]);
    Ok(EMat { rows, cols, a: (0..rows * cols).map(|k| at(k / cols, k % cols)).collect() })
}

/// 直和（ブロック対角）
pub fn direct_sum(x: &EMat, y: &EMat) -> Result<EMat, Stop> {
    let (rows, cols) = (x.rows + y.rows, x.cols + y.cols);
    crate::expand::linalg::check_numbers(rows, cols).map_err(Stop::NotFound)?;
    let at = |i: usize, j: usize| match (i < x.rows, j < x.cols) {
        (true, true) => x.at(i, j).clone(),
        (false, false) => y.at(i - x.rows, j - x.cols).clone(),
        _ => Term::zero(),
    };
    Ok(EMat { rows, cols, a: (0..rows * cols).map(|k| at(k / cols, k % cols)).collect() })
}

/// 成分ごとの積
pub fn entrywise(x: &EMat, y: &EMat) -> Result<EMat, Stop> {
    if (x.rows, x.cols) != (y.rows, y.cols) {
        return Err(Stop::NotFound("成分ごとの積の大きさが合いません".into()));
    }
    Ok(EMat { rows: x.rows, cols: x.cols, a: x.a.iter().zip(&y.a).map(|(p, q)| mul(vec![p.clone(), q.clone()])).collect() })
}

/// 成分が全部、文字も根号も無い分数なら、その並び
fn rationals(m: &EMat) -> Option<Vec<Rat>> {
    m.a.iter().map(|t| t.as_rat().cloned()).collect()
}

/// 分数の行列の行列式。行ごとに分母を払い、割り切れる割り算だけで掃き出す（Bareiss。途中の数が小行列式より長くならない）
fn rational_det(a: &[Rat], n: usize) -> Rat {
    let mut below = Int::ONE;
    let mut m: Vec<Vec<Int>> = Vec::with_capacity(n);
    for row in a.chunks_exact(n.max(1)) {
        let d = row.iter().fold(Int::ONE, |d, q| num::lcm(&d, &Int::from(q.denominator().clone())));
        m.push(row.iter().map(|q| q.numerator() * (&d / Int::from(q.denominator().clone()))).collect());
        below *= d;
    }
    let mut last = Int::ONE;
    let mut minus = false;
    for c in 0..n {
        let Some(p) = (c..n).find(|&i| !m[i][c].is_zero()) else { return Rat::ZERO };
        if p != c {
            m.swap(p, c);
            minus = !minus;
        }
        let (above, rest) = m.split_at_mut(c + 1);
        let top = &above[c];
        for row in rest {
            let f = std::mem::replace(&mut row[c], Int::ZERO);
            for j in c + 1..n {
                row[j] = (&row[j] * &top[c] - &f * &top[j]) / &last;
            }
        }
        last = m[c][c].clone();
        super::spend((n - c) as u64);
    }
    Rat::from(if minus { -last } else { last }) / Rat::from(below)
}

/// 分数の行列の [`rref`]
fn rational_rref(mut a: Vec<Rat>, rows: usize, cols: usize) -> (EMat, Vec<usize>) {
    let mut pivots = Vec::new();
    for c in 0..cols {
        let r = pivots.len();
        let Some(p) = (r..rows).find(|&i| !a[i * cols + c].is_zero()) else { continue };
        if p != r {
            (0..cols).for_each(|j| a.swap(p * cols + j, r * cols + j));
        }
        let top: Vec<Rat> = (0..cols).map(|j| &a[r * cols + j] / &a[r * cols + c]).collect();
        a[r * cols..(r + 1) * cols].clone_from_slice(&top);
        for i in (0..rows).filter(|i| *i != r) {
            let f = a[i * cols + c].clone();
            if f.is_zero() {
                continue;
            }
            for j in (c..cols).filter(|j| !top[*j].is_zero()) {
                a[i * cols + j] -= &f * &top[j];
            }
        }
        super::spend(rows as u64);
        pivots.push(c);
    }
    (EMat { rows, cols, a: a.into_iter().map(Term::Num).collect() }, pivots)
}

/// 成分が分数と平方根だけ（$\sqrt2+\sqrt6$ など）の行列の行列式。割り算をせずに、上の k 行と k 個の列の選び方ごとの小行列式を
/// 積み上げる（$n2^n$ 回の掛け算。掃き出しは、根号の和の逆数を何度も開くので、式が指数の指数で長くなる）
fn radical_det(m: &EMat) -> Result<Option<Term>, Stop> {
    let n = m.rows;
    if n > 20 {
        return Ok(None);
    }
    let Some(a) = m.a.iter().map(super::algebraic::of_term).collect::<Option<Vec<_>>>() else { return Ok(None) };
    let mut minors = std::collections::BTreeMap::from([(0usize, super::algebraic::QRad::rational(Rat::ONE))]);
    for i in 0..n {
        let mut next: std::collections::BTreeMap<usize, super::algebraic::QRad> = std::collections::BTreeMap::new();
        for (set, d) in &minors {
            for j in (0..n).filter(|j| set & (1 << j) == 0) {
                // 行 i は小行列の最後の行: 符号は、j より右にある列の個数
                let t = a[i * n + j].mul(d);
                super::spend(64);
                let t = if (set >> j).count_ones() % 2 == 1 { t.mul(&super::algebraic::QRad::rational(-Rat::ONE)) } else { t };
                let at = next.entry(set | 1 << j).or_insert_with(|| super::algebraic::QRad::rational(Rat::ZERO));
                *at = at.add(&t);
            }
            if super::exhausted() {
                return Err(Stop::TimeUp);
            }
        }
        minors = next;
    }
    Ok(minors.into_values().next().map(|d| d.to_term()))
}

/// 簡約された行列と主成分の列（掃き出し法。ピボットは 0 でない最初の行）
pub fn rref(m: &EMat) -> (EMat, Vec<usize>) {
    if let Some(a) = rationals(m) {
        return rational_rref(a, m.rows, m.cols);
    }
    let mut a = m.clone();
    let mut pivots = Vec::new();
    let mut r = 0;
    for c in 0..a.cols {
        if r >= a.rows {
            break;
        }
        let Some(p) = (r..a.rows).find(|&i| !is_zero(a.at(i, c))) else { continue };
        if p != r {
            for j in 0..a.cols {
                a.a.swap(p * a.cols + j, r * a.cols + j);
            }
        }
        let inv = pow(a.at(r, c).clone(), Term::int(-1));
        for j in 0..a.cols {
            let v = mul(vec![a.at(r, j).clone(), inv.clone()]);
            a.a[r * a.cols + j] = v;
        }
        for i in 0..a.rows {
            if i == r || is_zero(a.at(i, c)) {
                continue;
            }
            let f = a.at(i, c).clone();
            for j in 0..a.cols {
                let v = add(vec![a.at(i, j).clone(), neg(mul(vec![f.clone(), a.at(r, j).clone()]))]);
                a.a[i * a.cols + j] = v;
            }
        }
        pivots.push(c);
        r += 1;
    }
    (a, pivots)
}

/// 行列式（掃き出しで上三角にして対角の積。文字を含むときは余因子展開（6 × 6 まで））
pub fn det(m: &EMat) -> Result<Term, Stop> {
    if m.rows != m.cols {
        return Err(Stop::NotFound("行列式は正方行列に使ってください".into()));
    }
    let n = m.rows;
    if !m.a.iter().all(Term::is_number) {
        return Ok(cofactor_det(m));
    }
    if let Some(a) = rationals(m) {
        return Ok(Term::Num(rational_det(&a, n)));
    }
    // 根号の成分の 7×7 から（小さいものは、今までの掃き出しで足りる）
    if n > 6 {
        if let Some(d) = radical_det(m)? {
            return Ok(d);
        }
    }
    // e^A の行列式は、割り算の無い余因子展開で（e^p·e^q がまとまる）
    if n <= 3 && m.a.iter().any(powers_of_e) {
        return Ok(super::commands::expand(&cofactor_det(m)));
    }
    let mut a = m.clone();
    let mut d = Term::one();
    for c in 0..n {
        let Some(p) = (c..n).find(|&i| !is_zero(a.at(i, c))) else { return Ok(Term::zero()) };
        if p != c {
            for j in 0..n {
                a.a.swap(p * n + j, c * n + j);
            }
            d = neg(d);
        }
        let piv = a.at(c, c).clone();
        d = mul(vec![d, piv.clone()]);
        let inv = pow(piv, Term::int(-1));
        for i in c + 1..n {
            if is_zero(a.at(i, c)) {
                continue;
            }
            let f = mul(vec![a.at(i, c).clone(), inv.clone()]);
            for j in c..n {
                // cos 1, cos 2, … のように関係の無い数が並ぶと、消すたびに式の長さが掛け算で増える（5×5 でメモリを使い切った）
                if super::exhausted() || n > 4 && nodes(&f).saturating_mul(nodes(a.at(c, j))) > LONG_PRODUCT {
                    return Err(Stop::TimeUp);
                }
                let v = add(vec![a.at(i, j).clone(), neg(mul(vec![f.clone(), a.at(c, j).clone()]))]);
                a.a[i * n + j] = v;
            }
        }
    }
    Ok(d)
}

/// 行列式の掃き出しで掛けてよい 2 つの式の、節の数の積
const LONG_PRODUCT: usize = 50_000;

/// 式の節の数
fn nodes(t: &Term) -> usize {
    1 + match t {
        Term::Add(v) | Term::Mul(v) | Term::Fn(_, v) | Term::Tuple(v) | Term::List(v) | Term::Matrix(_, _, v) => v.iter().map(nodes).sum(),
        Term::Pow(b, e) => nodes(b) + nodes(e),
        _ => 0,
    }
}

/// e の、数でない（か 1 乗でない）べきが入っているか
fn powers_of_e(t: &Term) -> bool {
    match t {
        Term::Atom(super::term::Atom::E) => true,
        Term::Add(v) | Term::Mul(v) => v.iter().any(powers_of_e),
        Term::Pow(b, _) => powers_of_e(b),
        _ => false,
    }
}

fn cofactor_det(m: &EMat) -> Term {
    let n = m.rows;
    if n == 1 {
        return m.a[0].clone();
    }
    let mut parts = Vec::new();
    for j in 0..n {
        let mut minor = Vec::with_capacity((n - 1) * (n - 1));
        for i in 1..n {
            for k in 0..n {
                if k != j {
                    minor.push(m.at(i, k).clone());
                }
            }
        }
        let sub = cofactor_det(&EMat { rows: n - 1, cols: n - 1, a: minor });
        let term = mul(vec![m.at(0, j).clone(), sub]);
        parts.push(if j % 2 == 1 { neg(term) } else { term });
    }
    add(parts)
}

/// 逆行列（[A | I] を掃き出す）。無ければ「逆行列はありません」
pub fn inverse(m: &EMat) -> Result<EMat, Stop> {
    if m.rows != m.cols {
        return Err(Stop::NotFound("逆行列は正方行列に使ってください".into()));
    }
    let n = m.rows;
    let mut aug = EMat { rows: n, cols: 2 * n, a: Vec::with_capacity(2 * n * n) };
    for i in 0..n {
        for j in 0..n {
            aug.a.push(m.at(i, j).clone());
        }
        for j in 0..n {
            aug.a.push(if i == j { Term::one() } else { Term::zero() });
        }
    }
    let (r, piv) = rref(&aug);
    if piv.len() < n || piv[n - 1] >= n {
        return Err(Stop::NotExist("逆行列はありません（行列式が 0）".into()));
    }
    let mut a = Vec::with_capacity(n * n);
    for i in 0..n {
        for j in 0..n {
            a.push(r.at(i, n + j).clone());
        }
    }
    Ok(EMat { rows: n, cols: n, a })
}

/// 余因子行列の転置 adj（文書 35 の DT2。行列式が 0 でもある）
pub fn adjugate(m: &EMat) -> Result<EMat, Stop> {
    let n = m.rows;
    if n != m.cols {
        return Err(Stop::NotFound("余因子行列は正方行列に使ってください".into()));
    }
    if n == 1 {
        return Ok(EMat::identity(1));
    }
    let mut a = Vec::with_capacity(n * n);
    for i in 0..n {
        for j in 0..n {
            let part = (0..n * n).filter(|k| k / n != j && k % n != i).map(|k| m.a[k].clone()).collect();
            let c = det(&EMat { rows: n - 1, cols: n - 1, a: part })?;
            a.push(if (i + j) % 2 == 0 { c } else { neg(c) });
        }
    }
    Ok(EMat { rows: n, cols: n, a })
}

/// ブロックを並べた行列（`unit` の所は単位行列、`one` の所は 0 でも 1×1。並べ方は [`crate::views::matrix_words::assemble`]）
pub fn blocks(rows: usize, cols: usize, a: Vec<Term>, unit: &[bool], one: &dyn Fn(usize) -> bool) -> Result<EMat, Stop> {
    use crate::views::matrix_words::{assemble, Cell};
    let cells: Vec<Cell<Term>> = a
        .into_iter()
        .zip(unit)
        .enumerate()
        .map(|(k, (t, unit))| match EMat::of_term(&t) {
            Some(m) => Cell::Block(m.rows, m.cols, m.a),
            None if one(k) => Cell::One(t),
            None if *unit => Cell::Unit(Term::one()),
            None if t.is_zero() => Cell::Zero,
            None => Cell::One(t),
        })
        .collect();
    let (rows, cols, a) = assemble(rows, cols, &cells, &Term::zero()).map_err(Stop::NotFound)?;
    crate::expand::linalg::check_numbers(rows, cols).map_err(Stop::NotFound)?;
    Ok(EMat { rows, cols, a })
}

/// 対角に並べた行列
pub fn diagonal(v: &[Term]) -> Result<EMat, Stop> {
    let n = v.len();
    if n == 0 {
        return Err(Stop::NotFound("diag の中に、対角の成分を書いてください".into()));
    }
    if v.iter().any(|t| EMat::of_term(t).is_some()) {
        let a = (0..n * n).map(|k| if k / n == k % n { v[k / n].clone() } else { Term::zero() }).collect();
        return blocks(n, n, a, &vec![false; n * n], &|_| false);
    }
    let a = (0..n * n).map(|k| if k / n == k % n { v[k / n].clone() } else { Term::zero() }).collect();
    Ok(EMat { rows: n, cols: n, a })
}

/// $e^A$: 対角・べき零（三角）と、固有値が実数の 2 次の行列
pub fn exponential(m: &EMat) -> Result<EMat, Stop> {
    let n = m.rows;
    if n != m.cols {
        return Err(Stop::NotFound("e の肩には、正方行列を書いてください".into()));
    }
    let off = |f: &dyn Fn(usize, usize) -> bool| (0..n * n).all(|k| !f(k / n, k % n) || is_zero(&m.a[k]));
    let exp = |t: Term| pow(Term::Atom(super::term::Atom::E), t);
    if off(&|i, j| i != j) {
        return diagonal(&(0..n).map(|i| exp(m.at(i, i).clone())).collect::<Vec<_>>());
    }
    if off(&|i, j| i >= j) || off(&|i, j| i <= j) {
        let (mut sum, mut term) = (EMat::identity(n), EMat::identity(n));
        for k in 1..n {
            term = scale(&pow(Term::int(k as i64), Term::int(-1)), &mul_m(&term, m)?);
            sum = add_m(&sum, &term)?;
        }
        return Ok(sum);
    }
    let later = || Stop::NotFound("この行列の e^A は、まだ厳密に計算できません".into());
    if !m.a.iter().all(|t| t.as_rat().is_some()) {
        // 数 s と分数の行列の積 sA（$e^{\pi A}$）
        let Some((s, a)) = super::matfun::factor(m).filter(|_| m.a.iter().all(Term::is_number)) else { return Err(later()) };
        let budget = super::Budget::new(super::DEFAULT_WORK);
        let e = super::eigen::eigen(&a, super::eigen::MAX_EIG, &budget)?;
        let a = super::matfun::exact(&super::matfun::MatFn::Exp, &s, &e, &budget)?.items;
        return Ok(EMat { rows: n, cols: n, a });
    }
    if n != 2 {
        // 重なった固有値の細胞も、ちょうど
        let budget = super::Budget::new(super::DEFAULT_WORK);
        let e = super::eigen::eigen(m, super::eigen::MAX_EIG, &budget)?;
        let a = super::matfun::exact(&super::matfun::MatFn::Exp, &Term::int(1), &e, &budget)?.items;
        return Ok(EMat { rows: n, cols: n, a });
    }
    // (A − tr(A)/2·I)² = q·I（q = tr²/4 − det）
    let half = pow(Term::int(2), Term::int(-1));
    let mean = mul(vec![half.clone(), add(vec![m.at(0, 0).clone(), m.at(1, 1).clone()])]);
    let shift = add_m(m, &scale(&neg(mean.clone()), &EMat::identity(2)))?;
    let q = add(vec![mul(vec![shift.at(0, 0).clone(), shift.at(0, 0).clone()]), mul(vec![m.at(0, 1).clone(), m.at(1, 0).clone()])]);
    let part = if q.is_zero() {
        add_m(&EMat::identity(2), &shift)?
    } else if q.as_rat().is_some_and(|r| *r > super::num::Rat::ZERO) {
        let r = pow(q, half.clone());
        let (up, down) = (exp(r.clone()), exp(neg(r.clone())));
        let cosh = mul(vec![half.clone(), add(vec![up.clone(), down.clone()])]);
        let sinh = mul(vec![half, add(vec![up, neg(down)]), pow(r, Term::int(-1))]);
        add_m(&scale(&cosh, &EMat::identity(2)), &scale(&sinh, &shift))?
    } else {
        // 固有値が複素数: cos ω·I + (sin ω/ω)·(A − tr(A)/2·I)、ω = √(−q)
        let w = pow(neg(q), half);
        let call = |f| super::term::call(f, vec![w.clone()]);
        let (c, s) = (call(crate::functions::Func::Cos), call(crate::functions::Func::Sin));
        add_m(&scale(&c, &EMat::identity(2)), &scale(&mul(vec![s, pow(w.clone(), Term::int(-1))]), &shift))?
    };
    Ok(scale(&exp(mean), &part))
}

pub fn rank(m: &EMat) -> usize {
    rref(m).1.len()
}

/// 擬似逆行列（文書 30 の DF4）: 掃き出した 0 でない行 $F$ と、軸の列 $C$ で $A=CF$、$A^+=F^\top(C^\top AF^\top)^{-1}C^\top$。
/// 成分が実数の数のときだけ（文字があると階数が決まらない。複素数は共役が要る）
pub fn pseudo_inverse(m: &EMat) -> Result<EMat, Stop> {
    if m.a.iter().any(|t| !t.is_number() || !ball::value(t, 64).is_ok_and(|b| b.is_real())) {
        return Err(Stop::NotFound("擬似逆行列は、実数の行列だけ厳密に計算できます".into()));
    }
    let (red, piv) = rref(m);
    let r = piv.len();
    if r == 0 {
        return Ok(EMat { rows: m.cols, cols: m.rows, a: vec![Term::zero(); m.a.len()] });
    }
    let ft = EMat { rows: r, cols: m.cols, a: red.a[..r * m.cols].to_vec() }.transpose();
    let ct = EMat { rows: m.rows, cols: r, a: (0..m.rows).flat_map(|i| piv.iter().map(move |&j| m.at(i, j).clone())).collect() }.transpose();
    let mid = mul_m(&mul_m(&ct, m)?, &ft)?;
    mul_m(&mul_m(&ft, &inverse(&mid)?)?, &ct)
}
