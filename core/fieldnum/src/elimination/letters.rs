//! 文字の入った行列の掃き出し（文書 37 の LN3）: ピボットが「0・0 でない・決まっていない」の 3 つに分かれ、決まっていなければ場合を分ける。
//!
//! - 成分は整数の係数の多項式 [`Poly`]（分数の成分は、使う側が行ごとに分母を払う。分母は初めから「0 でない」に入れる）
//! - 割り算をしない: 行 $i$ を $p\cdot$行$_i-e\cdot$行$_r$ に替える（$p$ は 0 でないと分かっているものだけ）。だから割った文字の場合を落とさない
//! - 0 でない数・分かっている多項式を先にピボットに選び、いらない場合分けをしない
//! - 文字は実数。$a^2+1=0$ のような起こらない場合は出さない
//! - 場合（[`Leaf`]）は、重ならず、全部を合わせると漏れが無い。分けきれない・大きすぎるときは [`Trouble`]（一部だけの答えは出さない）

use std::collections::BTreeMap;

/// 答えが出せない理由
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Trouble {
    /// 係数が大きすぎる
    Big,
    /// 条件が絡み合って、場合に分けきれない
    Tangled,
    /// 場合が多すぎる
    Many,
}

type Got<T> = Result<T, Trouble>;

/// 場合の数の上限（画面に出しきれない）
const LEAVES: usize = 200;

/// 整数の係数の多項式（文字は番号）
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct Poly {
    n: usize,
    t: BTreeMap<Vec<u16>, i128>,
}

fn gcd_int(a: i128, b: i128) -> i128 {
    let (mut a, mut b) = (a.unsigned_abs(), b.unsigned_abs());
    while b != 0 {
        (a, b) = (b, a % b);
    }
    a as i128
}

fn sqrt_int(v: i128) -> Option<i128> {
    if v < 0 {
        return None;
    }
    let mut r = (v as f64).sqrt() as i128;
    while r > 0 && r.checked_mul(r).is_none_or(|s| s > v) {
        r -= 1;
    }
    while (r + 1).checked_mul(r + 1).is_some_and(|s| s <= v) {
        r += 1;
    }
    (r * r == v).then_some(r)
}

impl Poly {
    pub fn zero(n: usize) -> Poly {
        Poly { n, t: BTreeMap::new() }
    }

    pub fn constant(n: usize, c: i128) -> Poly {
        let mut p = Poly::zero(n);
        if c != 0 {
            p.t.insert(vec![0; n], c);
        }
        p
    }

    pub fn var(n: usize, v: usize) -> Poly {
        let mut e = vec![0; n];
        e[v] = 1;
        Poly { n, t: BTreeMap::from([(e, 1)]) }
    }

    /// 項の並びから作る（同じ次数の項は足す）
    pub fn of_terms(n: usize, terms: impl IntoIterator<Item = (Vec<u16>, i128)>) -> Got<Poly> {
        let mut p = Poly::zero(n);
        for (e, c) in terms {
            p.put(e, c)?;
        }
        Ok(p)
    }

    /// 項（文字ごとの次数, 係数）。次数の高い順
    pub fn terms(&self) -> Vec<(&[u16], i128)> {
        let mut v: Vec<_> = self.t.iter().map(|(e, c)| (e.as_slice(), *c)).collect();
        v.sort_by(|a, b| b.0.iter().sum::<u16>().cmp(&a.0.iter().sum()).then(b.0.cmp(a.0)));
        v
    }

    pub fn is_zero(&self) -> bool {
        self.t.is_empty()
    }

    pub fn as_constant(&self) -> Option<i128> {
        match self.t.iter().next() {
            None => Some(0),
            Some((e, c)) if self.t.len() == 1 && e.iter().all(|k| *k == 0) => Some(*c),
            _ => None,
        }
    }

    pub fn degree(&self, v: usize) -> u16 {
        self.t.keys().map(|e| e[v]).max().unwrap_or(0)
    }

    fn total(&self) -> u16 {
        self.t.keys().map(|e| e.iter().sum()).max().unwrap_or(0)
    }

    /// 使っている文字
    pub fn vars(&self) -> Vec<usize> {
        (0..self.n).filter(|&v| self.degree(v) > 0).collect()
    }

    fn put(&mut self, e: Vec<u16>, c: i128) -> Got<()> {
        let s = self.t.entry(e.clone()).or_insert(0);
        *s = s.checked_add(c).ok_or(Trouble::Big)?;
        if *s == 0 {
            self.t.remove(&e);
        }
        Ok(())
    }

    pub fn add(&self, o: &Poly) -> Got<Poly> {
        let mut p = self.clone();
        for (e, c) in &o.t {
            p.put(e.clone(), *c)?;
        }
        Ok(p)
    }

    pub fn neg(&self) -> Poly {
        Poly { n: self.n, t: self.t.iter().map(|(e, c)| (e.clone(), -c)).collect() }
    }

    pub fn sub(&self, o: &Poly) -> Got<Poly> {
        self.add(&o.neg())
    }

    pub fn mul(&self, o: &Poly) -> Got<Poly> {
        let mut p = Poly::zero(self.n);
        for (a, x) in &self.t {
            for (b, y) in &o.t {
                p.put(a.iter().zip(b).map(|(i, j)| i + j).collect(), x.checked_mul(*y).ok_or(Trouble::Big)?)?;
            }
        }
        if p.t.len() > 4000 { Err(Trouble::Big) } else { Ok(p) }
    }

    pub fn pow(&self, k: u16) -> Got<Poly> {
        let mut p = Poly::constant(self.n, 1);
        for _ in 0..k {
            p = p.mul(self)?;
        }
        Ok(p)
    }

    /// 文字 v の多項式と見た係数（低い次数から）
    fn coefficients(&self, v: usize) -> Vec<Poly> {
        let mut out = vec![Poly::zero(self.n); self.degree(v) as usize + 1];
        for (e, c) in &self.t {
            let mut low = e.clone();
            low[v] = 0;
            out[e[v] as usize].t.insert(low, *c);
        }
        out
    }

    fn times_var(&self, v: usize, k: u16) -> Poly {
        Poly { n: self.n, t: self.t.iter().map(|(e, c)| { let mut e = e.clone(); e[v] += k; (e, *c) }).collect() }
    }

    pub fn content(&self) -> i128 {
        self.t.values().fold(0, |g, c| gcd_int(g, *c))
    }

    /// 係数の公約数で割り、いちばん高い項の係数を正にしたもの（0 とみなす・0 でないとみなす条件としては同じ）
    pub fn primitive(&self) -> Poly {
        let g = self.content();
        if g == 0 {
            return self.clone();
        }
        let s = if self.terms()[0].1 < 0 { -g } else { g };
        Poly { n: self.n, t: self.t.iter().map(|(e, c)| (e.clone(), c / s)).collect() }
    }

    /// 割り切れるときの商（係数が整数にならなければ None）
    pub fn quotient(&self, o: &Poly) -> Got<Option<Poly>> {
        let Some((lead, k)) = o.t.iter().next_back() else { return Ok(None) };
        let (mut rest, mut out) = (self.clone(), Poly::zero(self.n));
        while let Some((e, c)) = rest.t.iter().next_back() {
            if e.iter().zip(lead).any(|(a, b)| a < b) || c % k != 0 {
                return Ok(None);
            }
            let term = Poly { n: self.n, t: BTreeMap::from([(e.iter().zip(lead).map(|(a, b)| a - b).collect(), c / k)]) };
            rest = rest.sub(&term.mul(o)?)?;
            out = out.add(&term)?;
        }
        Ok(Some(out))
    }

    fn divided(&self, o: &Poly) -> Got<Poly> {
        // 割り切れると分かっているとき（係数の公約数だけは残ることがある）
        match self.quotient(o)? {
            Some(q) => Ok(q),
            None => self.primitive().quotient(&o.primitive())?.ok_or(Trouble::Big),
        }
    }

    fn derivative(&self, v: usize) -> Got<Poly> {
        let mut p = Poly::zero(self.n);
        for (e, c) in &self.t {
            if e[v] > 0 {
                let mut low = e.clone();
                low[v] -= 1;
                p.put(low, c.checked_mul(e[v] as i128).ok_or(Trouble::Big)?)?;
            }
        }
        Ok(p)
    }

    /// 文字 v について f で割った余り（f のいちばん高い係数を、`times` 回掛けてから）
    fn remainder(&self, v: usize, f: &Poly) -> Got<Poly> {
        let d = f.degree(v);
        let lead = f.coefficients(v).pop().unwrap_or(Poly::zero(self.n));
        let mut r = self.clone();
        while !r.is_zero() && r.degree(v) >= d {
            let k = r.degree(v);
            let top = r.coefficients(v).pop().unwrap_or(Poly::zero(self.n));
            r = r.mul(&lead)?.sub(&top.times_var(v, k - d).mul(f)?)?;
            if d == 0 {
                return Ok(Poly::zero(self.n));
            }
        }
        Ok(r)
    }

    /// 係数（v の多項式と見た）の公約式
    fn content_in(&self, v: usize) -> Got<Poly> {
        self.coefficients(v).iter().try_fold(Poly::zero(self.n), |g, c| gcd(&g, c))
    }

    /// 全部の項の次数が偶数で係数が正か（実数で 0 以上。0 になるのは全部の項が 0 のとき）
    fn sum_of_squares(&self) -> bool {
        !self.is_zero() && self.t.iter().all(|(e, c)| *c > 0 && e.iter().all(|k| k % 2 == 0))
    }

    fn has_constant(&self) -> bool {
        self.t.contains_key(&vec![0; self.n])
    }

    /// 実数の文字で 0 にならないと分かるか
    fn never_zero(&self) -> bool {
        if self.as_constant().is_some_and(|c| c != 0) {
            return true;
        }
        if (self.sum_of_squares() || self.neg().sum_of_squares()) && self.has_constant() {
            return true;
        }
        if let [v] = self.vars()[..] {
            return real_roots(self, v) == Some(0);
        }
        // 2 次式で、判別式がいつも負
        self.vars().iter().any(|&v| self.disc(v).ok().flatten().is_some_and(|(_, d)| d.neg().sum_of_squares() && d.has_constant()))
    }

    /// v の 2 次式で、2 次の係数が 0 にならないとき: ($2Av+B$, 判別式)
    fn disc(&self, v: usize) -> Got<Option<(Poly, Poly)>> {
        if self.degree(v) != 2 {
            return Ok(None);
        }
        let c = self.coefficients(v);
        if c[2].as_constant().is_none() {
            return Ok(None);
        }
        let two = Poly::constant(self.n, 2);
        let slope = c[2].mul(&two)?.times_var(v, 1).add(&c[1])?;
        Ok(Some((slope, c[1].mul(&c[1])?.sub(&c[2].mul(&c[0])?.mul(&Poly::constant(self.n, 4))?)?)))
    }

    /// v に num/den を入れて、$den^d$ を払ったもの
    fn put_in(&self, v: usize, num: &Poly, den: &Poly, d: u16) -> Got<Poly> {
        let mut out = Poly::zero(self.n);
        for (k, c) in self.coefficients(v).iter().enumerate() {
            out = out.add(&c.mul(&num.pow(k as u16)?)?.mul(&den.pow(d - k as u16)?)?)?;
        }
        Ok(out)
    }

    pub fn eval(&self, at: &[f64]) -> f64 {
        self.t.iter().map(|(e, c)| *c as f64 * e.iter().zip(at).map(|(k, x)| x.powi(*k as i32)).product::<f64>()).sum()
    }

    /// 文字で書く
    pub fn text(&self, names: &[&str]) -> String {
        if self.is_zero() {
            return "0".into();
        }
        let digit = |k: u16| k.to_string().chars().filter_map(|c| "⁰¹²³⁴⁵⁶⁷⁸⁹".chars().nth(c.to_digit(10)? as usize)).collect::<String>();
        let mut out = String::new();
        for (e, c) in self.terms() {
            let letters: String = e.iter().zip(names).filter(|(k, _)| **k > 0).map(|(k, n)| if *k == 1 { n.to_string() } else { format!("{n}{}", digit(*k)) }).collect();
            out += match (out.is_empty(), c < 0) {
                (true, true) => "−",
                (true, false) => "",
                (false, true) => " − ",
                (false, false) => " + ",
            };
            if c.abs() != 1 || letters.is_empty() {
                out += &c.unsigned_abs().to_string();
            }
            out += &letters;
        }
        out
    }
}

/// 公約式（係数の公約数は 1 にそろえる）
pub fn gcd(a: &Poly, b: &Poly) -> Got<Poly> {
    if a.is_zero() {
        return Ok(b.primitive());
    }
    if b.is_zero() {
        return Ok(a.primitive());
    }
    let Some(v) = (0..a.n).rev().find(|&v| a.degree(v) > 0 || b.degree(v) > 0) else { return Ok(Poly::constant(a.n, 1)) };
    if a.degree(v) == 0 {
        return gcd(a, &b.content_in(v)?);
    }
    if b.degree(v) == 0 {
        return gcd(&a.content_in(v)?, b);
    }
    let (ca, cb) = (a.content_in(v)?, b.content_in(v)?);
    let (mut p, mut q) = (a.primitive().divided(&ca)?, b.primitive().divided(&cb)?);
    if p.degree(v) < q.degree(v) {
        std::mem::swap(&mut p, &mut q);
    }
    let shared = gcd(&ca, &cb)?;
    loop {
        let r = p.remainder(v, &q)?;
        if r.is_zero() {
            return Ok(shared.mul(&q)?.primitive());
        }
        if r.degree(v) == 0 {
            return Ok(shared);
        }
        p = q;
        q = r.primitive().divided(&r.content_in(v)?)?;
    }
}

/// 1 変数の多項式の、違う実根の数（スツルムの列）。桁があふれたら None
fn real_roots(p: &Poly, v: usize) -> Option<usize> {
    let p = p.divided(&gcd(p, &p.derivative(v).ok()?).ok()?).ok()?;
    let mut chain = vec![p.primitive(), p.primitive().derivative(v).ok()?];
    while chain[chain.len() - 1].degree(v) > 0 {
        let (a, b) = (&chain[chain.len() - 2], &chain[chain.len() - 1]);
        // 余りの符号を変えないように、割る式の高い係数を、偶数回になるまで掛ける
        let lead = b.coefficients(v).pop()?.as_constant()?;
        let mut r = a.clone();
        let (d, start) = (b.degree(v), a.degree(v));
        for k in (d..=start).rev() {
            let top = r.coefficients(v).get(k as usize).cloned().unwrap_or(Poly::zero(p.n));
            r = r.mul(&Poly::constant(p.n, lead)).ok()?.sub(&top.times_var(v, k - d).mul(b).ok()?).ok()?;
        }
        if (start - d + 1) % 2 == 1 && lead < 0 {
            r = r.neg();
        }
        if r.is_zero() {
            break;
        }
        let g = r.content();
        chain.push(Poly { n: r.n, t: r.t.iter().map(|(e, c)| (e.clone(), -c / g)).collect() });
    }
    let changes = |minus: bool| {
        let signs: Vec<bool> = chain.iter().filter_map(|q| {
            let k = q.degree(v);
            let c = q.coefficients(v).pop()?.as_constant()?;
            Some((c > 0) != (minus && k % 2 == 1))
        }).collect();
        signs.windows(2).filter(|w| w[0] != w[1]).count()
    };
    Some(changes(true) - changes(false))
}

/// 多項式の平方根（平方でなければ None）
fn sqrt_poly(p: &Poly) -> Got<Option<Poly>> {
    let Some((e, c)) = p.t.iter().next_back() else { return Ok(Some(p.clone())) };
    let Some(root) = sqrt_int(*c).filter(|_| e.iter().all(|k| k % 2 == 0)) else { return Ok(None) };
    let lead: Vec<u16> = e.iter().map(|k| k / 2).collect();
    let mut s = Poly { n: p.n, t: BTreeMap::from([(lead.clone(), root)]) };
    loop {
        let r = p.sub(&s.mul(&s)?)?;
        let Some((e, c)) = r.t.iter().next_back() else { return Ok(Some(s)) };
        if e.iter().zip(&lead).any(|(a, b)| a < b) || c % (2 * root) != 0 {
            return Ok(None);
        }
        let next: Vec<u16> = e.iter().zip(&lead).map(|(a, b)| a - b).collect();
        if s.t.keys().next().is_none_or(|low| next >= *low) {
            return Ok(None);
        }
        s.put(next, c / (2 * root))?;
    }
}

/// 違う因子（定数でないもの。係数の公約数と重なりは落とす）。3 次以上は、1 次の因子だけを探すので、分けきれないことがある
pub fn factors(p: &Poly) -> Got<Vec<Poly>> {
    let mut out = Vec::new();
    collect(&p.primitive(), &mut out)?;
    out.sort_by(|a, b| a.total().cmp(&b.total()).then(a.t.len().cmp(&b.t.len())).then(b.cmp(a)));
    out.dedup();
    Ok(out)
}

fn collect(p: &Poly, out: &mut Vec<Poly>) -> Got<()> {
    let p = p.primitive();
    // 次数のいちばん低い文字について見る
    let Some(v) = p.vars().into_iter().min_by_key(|&v| p.degree(v)) else { return Ok(()) };
    let c = p.content_in(v)?;
    if c.as_constant().is_none() {
        collect(&c, out)?;
        return collect(&p.divided(&c)?, out);
    }
    if p.degree(v) == 1 {
        out.push(p);
        return Ok(());
    }
    // 重なった因子を 1 つに
    let g = gcd(&p, &p.derivative(v)?)?;
    if g.as_constant().is_none() {
        return collect(&p.divided(&g)?, out);
    }
    if p.degree(v) == 2 {
        let c = p.coefficients(v);
        let d = c[1].mul(&c[1])?.sub(&c[2].mul(&c[0])?.mul(&Poly::constant(p.n, 4))?)?;
        let Some(s) = sqrt_poly(&d)? else {
            out.push(p);
            return Ok(());
        };
        let slope = c[2].mul(&Poly::constant(p.n, 2))?.times_var(v, 1).add(&c[1])?;
        for r in [slope.sub(&s)?, slope.add(&s)?] {
            // 2A の因子が付いてくるので、もとの式との公約式を取る
            out.push(gcd(&r, &p)?);
        }
        return Ok(());
    }
    match linear_factor(&p, v)? {
        Some(l) => {
            out.push(l.clone());
            collect(&p.divided(&l)?, out)
        }
        None => {
            out.push(p);
            Ok(())
        }
    }
}

/// v について 1 次の因子 $qv-(c_0+\sum c_iw_i)$ を探す: ほかの文字を 0 にしたときの根と、1 つだけ 1 にしたときの根から
fn linear_factor(p: &Poly, v: usize) -> Got<Option<Poly>> {
    let others: Vec<usize> = p.vars().into_iter().filter(|&w| w != v).collect();
    let at = |one: Option<usize>| -> Got<Poly> {
        others.iter().try_fold(p.clone(), |q, &w| q.put_in(w, &Poly::constant(p.n, (one == Some(w)) as i128), &Poly::constant(p.n, 1), q.degree(w)))
    };
    let base = rational_roots(&at(None)?, v);
    let mut lists = Vec::new();
    for &w in &others {
        lists.push(rational_roots(&at(Some(w))?, v));
    }
    let count = lists.iter().map(Vec::len).product::<usize>();
    if count > 256 {
        return Ok(None);
    }
    for &(n0, d0) in &base {
        for mut k in 0..count {
            // v = n0/d0 + Σ (r_w − n0/d0) w
            let mut den = d0;
            let mut parts = Vec::new();
            for l in &lists {
                let (n, d) = l[k % l.len()];
                k /= l.len();
                parts.push((n * d0 - n0 * d, d * d0));
                den = den / gcd_int(den, d * d0) * (d * d0);
            }
            let mut f = Poly::var(p.n, v).mul(&Poly::constant(p.n, den))?.sub(&Poly::constant(p.n, n0 * (den / d0)))?;
            for (&w, (n, d)) in others.iter().zip(parts) {
                f = f.sub(&Poly::var(p.n, w).mul(&Poly::constant(p.n, n * (den / d)))?)?;
            }
            let f = f.primitive();
            if p.quotient(&f)?.is_some() {
                return Ok(Some(f));
            }
        }
    }
    Ok(None)
}

/// 1 変数の多項式の有理数の根（係数が大きくて探しきれなければ、見つかった分だけ）
fn rational_roots(p: &Poly, v: usize) -> Vec<(i128, i128)> {
    let c: Vec<i128> = p.coefficients(v).iter().map(|c| c.as_constant().unwrap_or(0)).collect();
    let Some(low) = c.iter().position(|c| *c != 0) else { return Vec::new() };
    let mut out = if low > 0 { vec![(0, 1)] } else { Vec::new() };
    let (last, lead) = (c[low].abs(), c[c.len() - 1].abs());
    let divisors = |m: i128| (1..=m.min(2000)).filter(move |d| m % d == 0);
    for d in divisors(lead) {
        for n in divisors(last) {
            for n in [n, -n] {
                // Σ c_k n^k d^(m−k)
                let zero = || {
                    let mut s = 0i128;
                    for k in &c[low..].iter().rev().collect::<Vec<_>>() {
                        s = s.checked_mul(n)?.checked_add(**k)?;
                        s = s.checked_mul(1)?;
                    }
                    Some(s)
                };
                let whole = d == 1 && zero() == Some(0);
                let part = d != 1 && gcd_int(n, d) == 1 && {
                    let m = c.len() - 1 - low;
                    (0..=m).try_fold(0i128, |s, k| s.checked_add(c[low + k].checked_mul(n.checked_pow(k as u32)?)?.checked_mul(d.checked_pow((m - k) as u32)?)?)) == Some(0)
                };
                if whole || part {
                    out.push((n, d));
                }
            }
        }
    }
    out
}

// ---------------------------------------------------------------------------
// 場合
// ---------------------------------------------------------------------------

/// 文字についての条件と、その下での行列
#[derive(Debug, Clone)]
struct State {
    /// 決まった文字: 文字 = 分子/分母
    solved: Vec<(usize, Poly, Poly)>,
    /// 0 でないと分かっている、分けられない式
    nonzero: Vec<Poly>,
    /// 1 つの文字だけの条件 f(v) = 0
    relations: Vec<(usize, Poly)>,
    /// 文字について解けない条件（1 つまで）
    hard: Vec<Poly>,
    rows: Vec<Vec<Poly>>,
    /// ここまでに調べた式と、0 でないとしたか
    asked: Vec<(Poly, bool)>,
}

#[derive(Clone, Copy, PartialEq)]
enum Kind {
    Zero,
    Nonzero,
    Unknown,
}

impl State {
    /// 列の並び（行・式の組）を、f(v) = 0 で割った余りに替える。並び全体を同じ 0 でない数だけ倍する
    fn reduce(&self, row: &mut [Poly]) -> Got<()> {
        for (v, f) in &self.relations {
            let d = f.degree(*v);
            let lead = f.coefficients(*v).pop().ok_or(Trouble::Big)?;
            while let Some(k) = row.iter().map(|e| e.degree(*v)).max().filter(|k| *k >= d) {
                for e in row.iter_mut() {
                    let top = e.coefficients(*v).get(k as usize).cloned().unwrap_or(Poly::zero(e.n));
                    *e = e.mul(&lead)?.sub(&top.times_var(*v, k - d).mul(f)?)?;
                }
            }
        }
        Ok(())
    }

    /// 決まった文字を入れ、条件で割った余りにした式（0 か・0 でないかは変わらない）
    fn reduced(&self, p: &Poly) -> Got<Poly> {
        let mut p = p.clone();
        for (v, num, den) in &self.solved {
            p = p.put_in(*v, num, den, p.degree(*v))?;
        }
        let mut one = [p];
        self.reduce(&mut one)?;
        let [p] = one;
        Ok(p.primitive())
    }

    /// 0 でないと分かっているか（分けられない式）
    fn known(&self, f: &Poly) -> Got<bool> {
        if self.nonzero.contains(f) || f.never_zero() {
            return Ok(true);
        }
        // f(v) = 0 の v だけの式は、公約式が無ければ 0 にならない
        for (v, r) in &self.relations {
            if f.vars() == [*v] && gcd(f, r)?.as_constant().is_some() {
                return Ok(true);
            }
        }
        Ok(false)
    }

    fn kind(&self, p: &Poly) -> Got<Kind> {
        if p.is_zero() {
            return Ok(Kind::Zero);
        }
        if p.as_constant().is_some() {
            return Ok(Kind::Nonzero);
        }
        let p = self.reduced(p)?;
        if p.is_zero() {
            return Ok(Kind::Zero);
        }
        for h in &self.hard {
            if p.quotient(h)?.is_some() {
                return Ok(Kind::Zero);
            }
        }
        for f in factors(&p)? {
            if !self.known(&f)? {
                return Ok(Kind::Unknown);
            }
        }
        Ok(Kind::Nonzero)
    }

    /// 行の成分の、0 でないと分かっている公約式を払う
    fn tidy(&self, row: &mut [Poly]) -> Got<()> {
        self.reduce(row)?;
        let g = row.iter().try_fold(Poly::zero(row[0].n), |g, e| gcd(&g, e))?;
        if g.is_zero() {
            return Ok(());
        }
        let mut out = Poly::constant(g.n, 1);
        for f in factors(&g)? {
            if self.known(&f)? {
                let mut h = g.clone();
                while let Some(q) = h.quotient(&f)? {
                    (h, out) = (q, out.mul(&f)?);
                }
            }
        }
        let c = row.iter().fold(0, |g, e| gcd_int(g, e.content()));
        let out = out.mul(&Poly::constant(g.n, c))?;
        for e in row.iter_mut() {
            *e = e.quotient(&out)?.ok_or(Trouble::Big)?;
        }
        Ok(())
    }

    fn tidy_all(&mut self) -> Got<()> {
        let mut rows = std::mem::take(&mut self.rows);
        for r in &mut rows {
            self.tidy(r)?;
        }
        self.rows = rows;
        Ok(())
    }

    /// f ≠ 0 とする。起こらなければ None
    fn with_nonzero(mut self, f: &Poly) -> Got<Option<State>> {
        let f = self.reduced(f)?;
        if f.is_zero() {
            return Ok(None);
        }
        for h in &self.hard {
            if f.quotient(h)?.is_some() {
                return Ok(None);
            }
        }
        for g in factors(&f)? {
            if self.known(&g)? {
                continue;
            }
            if let Some(k) = self.relations.iter().position(|(v, _)| g.vars() == [*v]) {
                let (v, r) = self.relations[k].clone();
                let left = r.divided(&gcd(&g, &r)?)?;
                if left.never_zero() {
                    return Ok(None);
                }
                if left.degree(v) == 1 {
                    self.relations.remove(k);
                    let c = left.coefficients(v);
                    return match self.with_value(v, c[0].neg(), c[1].clone())? {
                        Some(s) => s.with_nonzero(&f),
                        None => Ok(None),
                    };
                }
                self.relations[k].1 = left;
                continue;
            }
            self.nonzero.push(g);
        }
        self.tidy_all()?;
        Ok(Some(self))
    }

    /// 文字 v を num/den（den ≠ 0 は分かっている）にする
    fn with_value(mut self, v: usize, num: Poly, den: Poly) -> Got<Option<State>> {
        let (num, den) = ratio(&num, &den)?;
        let put = |row: &mut [Poly]| -> Got<()> {
            let d = row.iter().map(|e| e.degree(v)).max().unwrap_or(0);
            for e in row.iter_mut() {
                *e = e.put_in(v, &num, &den, d)?;
            }
            Ok(())
        };
        for r in &mut self.rows {
            put(r)?;
        }
        for (_, a, b) in &mut self.solved {
            let mut pair = [a.clone(), b.clone()];
            put(&mut pair)?;
            let g = gcd(&pair[0], &pair[1])?;
            let c = gcd_int(pair[0].quotient(&g)?.ok_or(Trouble::Big)?.content(), pair[1].quotient(&g)?.ok_or(Trouble::Big)?.content());
            let g = g.mul(&Poly::constant(g.n, c))?;
            (*a, *b) = (pair[0].quotient(&g)?.ok_or(Trouble::Big)?, pair[1].quotient(&g)?.ok_or(Trouble::Big)?);
        }
        self.solved.push((v, num.clone(), den.clone()));
        let old = std::mem::take(&mut self.nonzero);
        let mut s = self;
        for mut f in old {
            put(std::slice::from_mut(&mut f))?;
            match s.with_nonzero(&f)? {
                Some(t) => s = t,
                None => return Ok(None),
            }
        }
        s.tidy_all()?;
        Ok(Some(s))
    }

    /// f = 0 とする。重ならない場合の並び（起こらなければ空）
    fn with_zero(self, f: &Poly) -> Got<Vec<State>> {
        let f = self.reduced(f)?;
        if f.is_zero() {
            return Ok(vec![self]);
        }
        let mut out = Vec::new();
        let mut rest = Some(self);
        for g in factors(&f)? {
            let Some(s) = rest else { break };
            if s.known(&g)? {
                rest = Some(s);
                continue;
            }
            out.extend(s.clone().with_zero_factor(&g)?);
            rest = s.with_nonzero(&g)?;
        }
        Ok(out)
    }

    fn with_zero_factor(mut self, f: &Poly) -> Got<Vec<State>> {
        if f.never_zero() {
            return Ok(Vec::new());
        }
        let both = |s: State, all: &[Poly]| -> Got<Vec<State>> {
            let mut list = vec![s];
            for g in all {
                let mut next = Vec::new();
                for s in list {
                    next.extend(s.with_zero(g)?);
                }
                list = next;
            }
            Ok(list)
        };
        // 2 乗の和が 0 なら、どれも 0
        let squares = |p: &Poly| p.t.iter().map(|(e, _)| Poly { n: p.n, t: BTreeMap::from([(e.clone(), 1)]) }).collect::<Vec<_>>();
        for p in [f.clone(), f.neg()] {
            if p.sum_of_squares() && p.t.len() > 1 {
                return both(self, &squares(&p));
            }
        }
        let vars = f.vars();
        // 判別式が 0 以下の 2 次式: a² + ab + b² = 0 は a = b = 0 だけ
        if vars.len() > 1 {
            for &v in &vars {
                if let Some((slope, d)) = f.disc(v)? {
                    let d = d.neg();
                    if d.sum_of_squares() {
                        let mut all = squares(&d);
                        all.push(slope);
                        return both(self, &all);
                    }
                }
            }
        }
        // 1 次の文字について解く
        let free = |v: usize| !self.relations.iter().any(|r| r.0 == v);
        let mut best: Option<(u8, u16, usize)> = None;
        for &v in vars.iter().filter(|&&v| f.degree(v) == 1 && free(v)) {
            let lead = &f.coefficients(v)[1];
            let ease = if lead.as_constant().is_some() { 0 } else if self.kind(lead)? == Kind::Nonzero { 1 } else { 2 };
            let key = (ease, lead.total(), usize::MAX - v);
            if best.is_none_or(|b| key < b) {
                best = Some(key);
            }
        }
        if let Some((ease, _, v)) = best {
            let v = usize::MAX - v;
            let c = f.coefficients(v);
            if ease < 2 {
                return Ok(self.settled(v, c[0].neg(), c[1].clone())?.into_iter().collect());
            }
            let mut out = Vec::new();
            if let Some(s) = self.clone().with_nonzero(&c[1])? {
                out.extend(s.settled(v, c[0].neg(), c[1].clone())?);
            }
            out.extend(both(self, &[c[1].clone(), c[0].clone()])?);
            return Ok(out);
        }
        if let [v] = vars[..] {
            if let Some(k) = self.relations.iter().position(|r| r.0 == v) {
                let g = gcd(&self.relations[k].1, f)?;
                if g.never_zero() {
                    return Ok(Vec::new());
                }
                if g.degree(v) == 1 {
                    self.relations.remove(k);
                    let c = g.coefficients(v);
                    return Ok(self.settled(v, c[0].neg(), c[1].clone())?.into_iter().collect());
                }
                self.relations[k].1 = g;
            } else {
                let mut left = f.clone();
                for g in self.nonzero.iter().filter(|g| g.vars() == [v]) {
                    left = left.divided(&gcd(&left, g)?)?;
                }
                if left.never_zero() {
                    return Ok(Vec::new());
                }
                self.relations.push((v, left));
                // 0 でないと分かっていた式を、余りにして見直す
                for g in std::mem::take(&mut self.nonzero) {
                    match self.with_nonzero(&g)? {
                        Some(s) => self = s,
                        None => return Ok(Vec::new()),
                    }
                }
            }
            self.tidy_all()?;
            return Ok(vec![self]);
        }
        if !self.hard.is_empty() {
            return Err(Trouble::Tangled);
        }
        self.hard.push(f.clone());
        Ok(vec![self])
    }

    /// 文字を決め、解けないままだった条件を見直す
    fn settled(mut self, v: usize, num: Poly, den: Poly) -> Got<Vec<State>> {
        let hard = std::mem::take(&mut self.hard);
        let again: Vec<Poly> = hard.iter().map(|h| h.put_in(v, &num, &den, h.degree(v))).collect::<Got<_>>()?;
        let Some(s) = self.with_value(v, num, den)? else { return Ok(Vec::new()) };
        again.iter().try_fold(vec![s], |list, h| {
            let mut next = Vec::new();
            for s in list {
                next.extend(s.with_zero(h)?);
            }
            Ok(next)
        })
    }
}

/// 場合 1 つの答え
#[derive(Debug, Clone)]
pub struct Leaf {
    /// 決まった文字: 文字 = 分子/分母
    pub solved: Vec<(usize, Poly, Poly)>,
    /// 0 になる式（文字について解いていないもの）
    pub zero: Vec<Poly>,
    /// 0 でない式
    pub nonzero: Vec<Poly>,
    /// たどった枝: 調べた式と、0 でないとしたか
    pub asked: Vec<(Poly, bool)>,
    /// ピボットの列
    pub pivots: Vec<usize>,
    /// 簡約した階段形（分子, 分母）。右に並べた列が矛盾する行は、払わずに残す
    pub entries: Vec<Vec<(Poly, Poly)>>,
    /// 左の列がすべて 0 なのに、右が 0 でない行があるか
    pub contradiction: bool,
}

impl Leaf {
    /// 文字の値が、この場合に当たるか（小数。境目は `tol` で）
    pub fn holds(&self, at: &[f64], tol: f64) -> bool {
        let near = |v: f64| v.abs() <= tol;
        self.solved.iter().all(|(v, n, d)| { let d = d.eval(at); d != 0.0 && near(at[*v] - n.eval(at) / d) })
            && self.zero.iter().all(|p| near(p.eval(at)))
            && self.nonzero.iter().all(|p| !near(p.eval(at)))
    }
}

/// 初めの `lead` 列を掃き出して、場合に分ける。`apart` は初めから 0 でない式（成分の分母）
pub fn cases(rows: Vec<Vec<Poly>>, lead: usize, apart: &[Poly]) -> Got<Vec<Leaf>> {
    let mut start = State { solved: Vec::new(), nonzero: Vec::new(), relations: Vec::new(), hard: Vec::new(), rows, asked: Vec::new() };
    for p in apart {
        match start.with_nonzero(p)? {
            Some(s) => start = s,
            None => return Ok(Vec::new()),
        }
    }
    start.tidy_all()?;
    let mut out = Vec::new();
    run(start, Vec::new(), 0, lead, &mut out)?;
    Ok(out)
}

fn run(mut s: State, mut pivots: Vec<usize>, mut c: usize, lead: usize, out: &mut Vec<Leaf>) -> Got<()> {
    let (m, n) = (s.rows.len(), s.rows[0].len());
    let ask = |s: State, p: &Poly, pivots: &[usize], c: usize, out: &mut Vec<Leaf>| -> Got<()> {
        // 決まっていない因子だけを見せる
        let mut shown = Poly::constant(p.n, 1);
        for f in factors(&s.reduced(p)?)? {
            if !s.known(&f)? {
                shown = shown.mul(&f)?;
            }
        }
        if let Some(mut t) = s.clone().with_nonzero(&shown)? {
            t.asked.push((shown.clone(), true));
            run(t, pivots.to_vec(), c, lead, out)?;
        }
        for mut t in s.with_zero(&shown)? {
            t.asked.push((shown.clone(), false));
            run(t, pivots.to_vec(), c, lead, out)?;
        }
        Ok(())
    };
    let ease = |p: &Poly| (p.total(), p.t.len());
    while c < lead && pivots.len() < m {
        let r = pivots.len();
        let kinds = (r..m).map(|i| s.kind(&s.rows[i][c])).collect::<Got<Vec<_>>>()?;
        let pick = |k: Kind, s: &State| (r..m).filter(|i| kinds[i - r] == k).min_by_key(|&i| (ease(&s.rows[i][c]), s.rows[i][c].as_constant().is_some_and(|v| v.abs() != 1)));
        if let Some(p) = pick(Kind::Nonzero, &s) {
            s.rows.swap(r, p);
            for i in (0..m).filter(|&i| i != r) {
                let e = s.rows[i][c].clone();
                if e.is_zero() {
                    continue;
                }
                let p = s.rows[r][c].clone();
                let mut row = Vec::with_capacity(n);
                for j in 0..n {
                    row.push(p.mul(&s.rows[i][j])?.sub(&e.mul(&s.rows[r][j])?)?);
                }
                s.tidy(&mut row)?;
                s.rows[i] = row;
            }
            pivots.push(c);
            c += 1;
        } else if let Some(p) = pick(Kind::Unknown, &s) {
            let p = s.rows[p][c].clone();
            return ask(s, &p, &pivots, c, out);
        } else {
            (r..m).for_each(|i| s.rows[i][c] = Poly::zero(s.rows[i][c].n));
            c += 1;
        }
    }
    // 残った行の右側が 0 か
    let mut contradiction = false;
    let mut unknown: Option<Poly> = None;
    for i in pivots.len()..m {
        for j in lead..n {
            match s.kind(&s.rows[i][j])? {
                Kind::Zero => s.rows[i][j] = Poly::zero(s.rows[i][j].n),
                Kind::Nonzero => contradiction = true,
                Kind::Unknown if unknown.as_ref().is_none_or(|u| ease(&s.rows[i][j]) < ease(u)) => unknown = Some(s.rows[i][j].clone()),
                Kind::Unknown => {}
            }
        }
    }
    if let Some(p) = unknown.filter(|_| !contradiction) {
        return ask(s, &p, &pivots, lead, out);
    }
    if out.len() >= LEAVES {
        return Err(Trouble::Many);
    }
    let mut entries = Vec::with_capacity(m);
    for (i, row) in s.rows.iter().enumerate() {
        let one = Poly::constant(row[0].n, 1);
        let den = pivots.get(i).map_or(one.clone(), |&c| row[c].clone());
        let mut line = Vec::with_capacity(n);
        for e in row {
            line.push(ratio(e, &den)?);
        }
        entries.push(line);
    }
    let zero = s.relations.iter().map(|r| r.1.primitive()).chain(s.hard.iter().cloned()).collect();
    out.push(Leaf { solved: s.solved, zero, nonzero: s.nonzero, asked: s.asked, pivots, entries, contradiction });
    Ok(())
}

/// 約した分数（分母のいちばん高い項の係数は正）
pub fn ratio(a: &Poly, b: &Poly) -> Got<(Poly, Poly)> {
    if a.is_zero() {
        return Ok((a.clone(), Poly::constant(a.n, 1)));
    }
    let g = gcd(a, b)?;
    let (p, q) = (a.quotient(&g)?.ok_or(Trouble::Big)?, b.quotient(&g)?.ok_or(Trouble::Big)?);
    let mut c = gcd_int(p.content(), q.content());
    if q.terms()[0].1 < 0 {
        c = -c;
    }
    let c = Poly::constant(a.n, c);
    Ok((p.quotient(&c)?.ok_or(Trouble::Big)?, q.quotient(&c)?.ok_or(Trouble::Big)?))
}

#[cfg(test)]
mod tests {
    use super::super::tests::{q, Pick, Q};
    use super::super::{reduce, Arith, Goal, Grid};
    use super::*;

    const N: usize = 3;

    fn v(k: usize) -> Poly {
        Poly::var(N, k)
    }
    fn k(c: i128) -> Poly {
        Poly::constant(N, c)
    }
    fn plus(a: &Poly, b: &Poly) -> Poly {
        a.add(b).unwrap()
    }
    fn less(a: &Poly, b: &Poly) -> Poly {
        a.sub(b).unwrap()
    }
    fn mul(a: &Poly, b: &Poly) -> Poly {
        a.mul(b).unwrap()
    }
    const NAMES: [&str; 3] = ["a", "b", "c"];

    fn texts(l: &[Poly]) -> Vec<String> {
        l.iter().map(|p| p.text(&NAMES)).collect()
    }

    #[test]
    fn factors_of_polynomials() {
        let (a, b, c) = (v(0), v(1), v(2));
        let f = |p: &Poly| {
            let mut t = texts(&factors(p).unwrap());
            t.sort();
            t
        };
        assert_eq!(f(&less(&mul(&a, &a), &mul(&b, &b))), ["a + b", "a − b"]);
        assert_eq!(f(&less(&mul(&a, &a), &k(1))), ["a + 1", "a − 1"]);
        assert_eq!(f(&less(&mul(&a, &a), &k(2))), ["a² − 2"]);
        assert_eq!(f(&less(&mul(&a, &b), &k(1))), ["ab − 1"]);
        // 重なり・係数・1 文字の因子
        let p = mul(&mul(&mul(&k(6), &a), &a), &mul(&less(&b, &c), &less(&b, &c)));
        assert_eq!(f(&p), ["a", "b − c"]);
        // a³ + 2 − 3a = (a − 1)²(a + 2)
        let cube = mul(&mul(&a, &a), &a);
        assert_eq!(f(&less(&plus(&cube, &k(2)), &mul(&k(3), &a))), ["a + 2", "a − 1"]);
        // 巡回: a³ + b³ + c³ − 3abc
        let p = [&a, &b, &c].iter().fold(mul(&k(-3), &mul(&a, &mul(&b, &c))), |s, x| plus(&s, &mul(x, &mul(x, x))));
        assert_eq!(f(&p).len(), 2, "{:?}", f(&p));
        assert!(f(&p).contains(&"a + b + c".to_string()));
        // 4a² − 9
        assert_eq!(f(&less(&mul(&k(4), &mul(&a, &a)), &k(9))), ["2a + 3", "2a − 3"]);
    }

    #[test]
    fn roots_are_counted() {
        let a = v(0);
        let sq = mul(&a, &a);
        assert_eq!(real_roots(&plus(&sq, &k(1)), 0), Some(0));
        assert_eq!(real_roots(&less(&sq, &k(2)), 0), Some(2));
        assert_eq!(real_roots(&less(&mul(&sq, &a), &k(2)), 0), Some(1));
        assert_eq!(real_roots(&less(&mul(&sq, &sq), &mul(&k(5), &sq)), 0), Some(3));
        // −a³ + 3a + 1 は 3 つ
        assert_eq!(real_roots(&plus(&less(&mul(&k(3), &a), &mul(&sq, &a)), &k(1)), 0), Some(3));
        // 正の 4 次式 a⁴ + a + 1
        assert_eq!(real_roots(&plus(&plus(&mul(&sq, &sq), &a), &k(1)), 0), Some(0));
    }

    fn whole(p: &Poly, at: &[i128]) -> i128 {
        p.t.iter().map(|(e, c)| c * e.iter().zip(at).map(|(k, x)| x.pow(*k as u32)).product::<i128>()).sum()
    }

    fn matches(l: &Leaf, at: &[i128]) -> bool {
        l.solved.iter().all(|(v, n, d)| whole(d, at) != 0 && whole(n, at) == at[*v] * whole(d, at)) && l.zero.iter().all(|p| whole(p, at) == 0) && l.nonzero.iter().all(|p| whole(p, at) != 0)
    }

    /// 文字に整数を入れた行列を、分数でじかに掃き出したものと比べる。場合は、いつもちょうど 1 つに当たる
    fn check(rows: &[Vec<Poly>], lead: usize, reach: i128) -> Vec<Leaf> {
        let leaves = cases(rows.to_vec(), lead, &[]).unwrap();
        let n = rows[0].len();
        for a in -reach..=reach {
            for b in -reach..=reach {
                for c in -reach..=reach {
                    let at = [a, b, c];
                    let hit: Vec<&Leaf> = leaves.iter().filter(|l| matches(l, &at)).collect();
                    assert_eq!(hit.len(), 1, "{at:?} が {} 個の場合に当たる: {rows:?}", hit.len());
                    let l = hit[0];
                    let m = Grid::new(rows.len(), n, rows.iter().flatten().map(|p| (whole(p, &at), 1)).collect());
                    let r = reduce(&Q, &m, lead, Goal::Reduced).unwrap();
                    assert_eq!(r.pivots, l.pivots, "{at:?} {rows:?}");
                    let broken = (r.pivots.len()..m.rows).any(|i| (lead..n).any(|j| r.grid.at(i, j).0 != 0));
                    assert_eq!(broken, l.contradiction, "{at:?} {rows:?}");
                    if !broken {
                        for (i, j) in (0..m.rows).flat_map(|i| (0..n).map(move |j| (i, j))) {
                            let (p, d) = &l.entries[i][j];
                            assert!(whole(d, &at) != 0);
                            assert_eq!(q(whole(p, &at), whole(d, &at)), *r.grid.at(i, j), "{at:?} ({i}, {j}) {rows:?}");
                        }
                    }
                }
            }
        }
        leaves
    }

    #[test]
    fn a_letter_on_the_diagonal() {
        // (a 1; 1 a): a² ≠ 1・a = 1・a = −1
        let leaves = check(&[vec![v(0), k(1)], vec![k(1), v(0)]], 2, 4);
        assert_eq!(leaves.len(), 3);
        assert_eq!(leaves.iter().map(|l| l.pivots.len()).collect::<Vec<_>>(), [2, 1, 1]);
        // 1 を先にピボットに選ぶので、a = 0 の場合分けは要らない
        assert!(leaves.iter().all(|l| l.asked.len() == 1 && l.asked[0].0.text(&NAMES) == "a² − 1"));
    }

    #[test]
    fn right_hand_sides_can_contradict() {
        // x + y = 1, ax + ay = b: b = a なら無数、b ≠ a なら無し
        let leaves = check(&[vec![k(1), k(1), k(1)], vec![v(0), v(0), v(1)]], 2, 3);
        assert_eq!(leaves.iter().map(|l| l.contradiction).collect::<Vec<_>>(), [true, false]);
        // x + ay = 1, ax + y = 1: a = 1 は無数、a = −1 は矛盾
        let leaves = check(&[vec![k(1), v(0), k(1)], vec![v(0), k(1), k(1)]], 2, 3);
        let of = |a: i128| leaves.iter().find(|l| matches(l, &[a, 0, 0])).unwrap();
        assert!(!of(1).contradiction && of(-1).contradiction && of(1).pivots.len() == 1 && of(5).pivots.len() == 2);
    }

    #[test]
    fn cases_that_cannot_happen_are_left_out() {
        let a2 = mul(&v(0), &v(0));
        // (a −1; 1 a) の行列式は a² + 1
        assert_eq!(check(&[vec![v(0), k(-1)], vec![k(1), v(0)]], 2, 3).len(), 1);
        // a² = 2 は起こる（無理数の a）。(a 2; 1 a)
        let leaves = check(&[vec![v(0), k(2)], vec![k(1), v(0)]], 2, 3);
        assert_eq!(leaves.len(), 2);
        assert_eq!(texts(&leaves[1].zero), ["a² − 2"]);
        assert!(leaves[1].holds(&[2f64.sqrt(), 0.0, 0.0], 1e-9) && !leaves[1].holds(&[1.4, 0.0, 0.0], 1e-9));
        // a² = 2 のもとで、a² − 2 の付いた成分は 0・a + 1 は 0 でない
        let leaves = check(&[vec![less(&a2, &k(2)), k(0)], vec![k(0), plus(&v(0), &k(1))]], 2, 3);
        assert_eq!(leaves.iter().filter(|l| !l.zero.is_empty()).map(|l| l.pivots.clone()).collect::<Vec<_>>(), [[1]]);
        // a² + ab + b² = 0 は a = b = 0 だけ
        let p = plus(&plus(&a2, &mul(&v(0), &v(1))), &mul(&v(1), &v(1)));
        let leaves = check(&[vec![p]], 1, 3);
        assert_eq!(leaves.len(), 2);
        assert_eq!(leaves[1].solved.len(), 2);
    }

    #[test]
    fn denominators_stay_apart_from_zero() {
        let leaves = cases(vec![vec![v(0), k(1)], vec![k(1), v(0)]], 2, &[less(&v(0), &k(1))]).unwrap();
        assert_eq!(leaves.len(), 2);
        assert!(leaves.iter().all(|l| !matches(l, &[1, 0, 0])));
    }

    #[test]
    fn random_matrices_agree_with_numbers() {
        let mut r = Pick(5);
        let mut tangled = 0;
        for t in 0..160 {
            let (m, n) = (1 + t % 3, 1 + t / 3 % 3 + 1);
            let entry = |r: &mut Pick| -> Poly {
                let mut p = k(r.below(5) as i128 - 2);
                if r.below(3) > 0 {
                    p = plus(&p, &v(r.below(3)));
                }
                if r.below(5) == 0 {
                    p = mul(&p, &v(r.below(3)));
                }
                if r.below(3) == 0 { k(r.below(3) as i128) } else { p }
            };
            let rows: Vec<Vec<Poly>> = (0..m).map(|_| (0..n).map(|_| entry(&mut r)).collect()).collect();
            let lead = if t % 2 == 0 { n } else { n - 1 };
            match cases(rows.clone(), lead, &[]) {
                Ok(_) => {
                    check(&rows, lead, 2);
                }
                Err(_) => tangled += 1,
            }
        }
        assert!(tangled <= 16, "分けきれない行列が {tangled} 個");
    }

    #[test]
    fn three_letters_and_vandermonde() {
        // (1 a a²; 1 b b²; 1 c c²)
        let rows: Vec<Vec<Poly>> = (0..3).map(|i| vec![k(1), v(i), mul(&v(i), &v(i))]).collect();
        let leaves = check(&rows, 3, 3);
        assert_eq!(leaves.iter().filter(|l| l.pivots.len() == 3).count(), 1);
        assert_eq!(leaves.iter().filter(|l| l.pivots.len() == 1).count(), 1);
        // 巡回 (a b c; c a b; b c a)
        let rows = vec![vec![v(0), v(1), v(2)], vec![v(2), v(0), v(1)], vec![v(1), v(2), v(0)]];
        check(&rows, 3, 2);
        assert!(Q.is_zero(&(0, 1)));
    }
}
