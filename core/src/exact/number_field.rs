//! 代数的数を添加した体 $\mathbb Q(\alpha_1,\dots,\alpha_k)$ の、分数のままの計算（3 次以上の数体。入れ子の根号・1 の冪根も）。
//!
//! 文に出てくる数の全部を入れた体 $M=\mathbb Q(\theta)=\mathbb Q[t]/(g)$ を 1 つ持ち、数は $\theta$ の多項式で表す。数を 1 つ添えるときは:
//!
//! 1. $M[x]/(p)$（$p$ は新しい数 $x$ の満たす方程式）の中で $y=x+c\theta$ の冪 $1,y,\dots,y^{N-1}$ を並べ、$y^N$・$\theta$・$x$ をその 1 次結合に書く
//! 2. $y$ の満たす $N$ 次の方程式を ℚ の上で因数分解し、数値の $y$ が根になる因数を、新しい $g$ にする
//!
//! 数値は、因数のどれが選んだ根（$\sqrt[3]2$ の実数のもの・$\zeta_5=e^{2\pi i/5}$）のものかを決めるときだけ使う。部分体は ℚ の上の基底で持つので、次数・
//! 入るか・トレース・ノルムは、どれも分数の連立 1 次方程式で決まる

use super::num::{self, Int, Nat, Rat};
use super::{zassenhaus, Budget};
use dashu::base::BitTest;
use num_complex::Complex64 as C;

/// $M$ の元（$\theta$ の冪の係数。長さは $M$ の次数）
pub(crate) type El = Vec<Rat>;

/// 読めない・時間切れの理由
#[derive(Debug, Clone, PartialEq)]
pub(crate) enum Stuck {
    Time,
    /// 0 で割った
    Zero,
}

type Res<T> = Result<T, Stuck>;

impl From<super::TimeUp> for Stuck {
    fn from(_: super::TimeUp) -> Stuck {
        Stuck::Time
    }
}

/// すべての数を入れた体 $M=\mathbb Q[t]/(g)$
#[derive(Clone)]
pub(crate) struct Tower<'b> {
    /// $\theta$ の最小多項式（低い次数から。最高次は 1）
    g: Vec<Rat>,
    theta: C,
    /// 覚えた数（体を広げると、全部書き直す）
    all: Vec<El>,
    budget: &'b Budget,
}

/// 覚えた数の番号
pub(crate) type Id = usize;

fn f64_of(q: &Rat) -> f64 {
    q.to_f64_fast()
}

fn dot(row: &mut [Rat], by: &Rat, other: &[Rat]) {
    for (a, b) in row.iter_mut().zip(other) {
        if !b.is_zero() {
            *a -= by * b;
        }
    }
}

/// 分数の多項式の値
fn at(p: &[Rat], z: C) -> C {
    p.iter().rev().fold(C::new(0.0, 0.0), |s, c| s * z + f64_of(c))
}

/// 丸めの大きさに比べた値の大きさ
fn relative(p: &[Rat], z: C) -> f64 {
    let size = p.iter().rev().fold(0.0, |s, c| s * z.norm() + f64_of(c).abs());
    at(p, z).norm() / size.max(f64::MIN_POSITIVE)
}

/// 分母を払った整数の多項式
pub(crate) fn whole(p: &[Rat]) -> Vec<Int> {
    let d = p.iter().fold(Int::ONE, |d, c| num::lcm(&d, &Int::from(c.denominator().clone())));
    p.iter().map(|c| c.numerator() * (&d / Int::from(c.denominator().clone()))).collect()
}

fn monic(p: &[Int]) -> Vec<Rat> {
    let lead = Rat::from(p[p.len() - 1].clone());
    p.iter().map(|c| Rat::from(c.clone()) / &lead).collect()
}

/// $\Phi_n$（低い次数から）
pub(crate) fn cyclotomic(n: usize) -> Vec<Int> {
    let mut out: Vec<Int> = vec![-Int::ONE];
    out.resize(n, Int::ZERO);
    out.push(Int::ONE);
    for d in (1..n).filter(|d| n % d == 0) {
        let by = cyclotomic(d);
        let mut q = vec![Int::ZERO; out.len() - by.len() + 1];
        for k in (0..q.len()).rev() {
            let c = out[k + by.len() - 1].clone();
            for (i, b) in by.iter().enumerate() {
                out[k + i] -= &c * b;
            }
            q[k] = c;
        }
        out = q;
    }
    out
}

/// 有理数の上の部分空間（掃き出した行と、もとの並びの係数）
#[derive(Clone, Default)]
struct Span {
    rows: Vec<(usize, Vec<Rat>, Vec<Rat>)>,
    count: usize,
}

impl Span {
    /// 残りと、もとの並びの係数
    fn reduce(&self, x: &[Rat]) -> (Vec<Rat>, Vec<Rat>) {
        let (mut v, mut c) = (x.to_vec(), vec![Rat::ZERO; self.count]);
        for (at, row, from) in &self.rows {
            if v[*at].is_zero() {
                continue;
            }
            let by = v[*at].clone();
            dot(&mut v, &by, row);
            for (a, b) in c.iter_mut().zip(from) {
                *a += &by * b;
            }
        }
        (v, c)
    }

    /// 足して次元が増えたか
    fn insert(&mut self, x: &[Rat]) -> bool {
        let (v, c) = self.reduce(x);
        let Some(at) = v.iter().position(|q| !q.is_zero()) else { return false };
        let lead = Rat::ONE / &v[at];
        let mut from: Vec<Rat> = c.iter().map(|q| -(q * &lead)).collect();
        from.push(lead.clone());
        self.count += 1;
        self.rows.push((at, v.iter().map(|q| q * &lead).collect(), from));
        true
    }

    /// もとの並びの 1 次結合なら、その係数
    fn of(&self, x: &[Rat]) -> Option<Vec<Rat>> {
        let (v, c) = self.reduce(x);
        v.iter().all(Rat::is_zero).then_some(c)
    }
}

/// $M$ の部分体（ℚ の上の基底）
#[derive(Clone)]
pub(crate) struct Sub {
    pub basis: Vec<El>,
    span: Span,
}

impl Sub {
    pub fn degree(&self) -> usize {
        self.basis.len()
    }

    pub fn has(&self, x: &El) -> bool {
        self.span.of(x).is_some()
    }

    /// 共通部分の次元 $\dim A+\dim B-\dim(A+B)$
    pub fn meet(&self, o: &Sub) -> usize {
        let mut sum = self.span.clone();
        let more = o.basis.iter().filter(|b| sum.insert(b)).count();
        o.degree() - more
    }

    /// 基底の係数（入らなければ None）
    pub fn coordinates(&self, x: &El) -> Option<Vec<Rat>> {
        self.span.of(x)
    }
}

impl<'b> Tower<'b> {
    /// $\mathbb Q$ から始める
    pub fn new(budget: &'b Budget) -> Tower<'b> {
        Tower { g: vec![Rat::ZERO, Rat::ONE], theta: C::new(0.0, 0.0), all: Vec::new(), budget }
    }

    pub fn degree(&self) -> usize {
        self.g.len() - 1
    }

    pub fn budget(&self) -> &'b Budget {
        self.budget
    }

    /// $\theta$ の最小多項式
    pub fn polynomial(&self) -> &[Rat] {
        &self.g
    }

    /// `gens` の作る部分体だけを作り直したもの（と、そこでの `gens`）
    pub fn restricted(&self, gens: &[El]) -> Res<(Tower<'b>, Vec<El>)> {
        let n = self.sub_field(gens)?.degree();
        for k in 1i64..40 {
            // 生成元の、係数を変えた和
            let mut x = self.number(Rat::ZERO);
            let mut c = Rat::ONE;
            for g in gens {
                x = self.add(&x, &self.scale(g, &c));
                c = c * Rat::from(k);
            }
            let g = self.minimal(&x)?;
            if g.len() != n + 1 {
                continue;
            }
            let (mut span, mut e) = (Span::default(), self.one());
            for _ in 0..n {
                span.insert(&e);
                e = self.mul(&e, &x)?;
            }
            let own = gens.iter().map(|g| span.of(g)).collect::<Option<Vec<El>>>().ok_or(Stuck::Time)?;
            return Ok((Tower { g, theta: self.value(&x), all: Vec::new(), budget: self.budget }, own));
        }
        Err(Stuck::Time)
    }

    pub fn get(&self, k: Id) -> &El {
        &self.all[k]
    }

    pub fn keep(&mut self, x: El) -> Id {
        self.all.push(x);
        self.all.len() - 1
    }

    pub fn number(&self, q: Rat) -> El {
        let mut v = vec![Rat::ZERO; self.degree()];
        v[0] = q;
        v
    }

    pub fn one(&self) -> El {
        self.number(Rat::ONE)
    }

    pub fn rational(x: &El) -> Option<Rat> {
        x[1..].iter().all(Rat::is_zero).then(|| x[0].clone())
    }

    /// 数値
    pub fn value(&self, x: &El) -> C {
        at(x, self.theta)
    }

    pub fn add(&self, a: &El, b: &El) -> El {
        a.iter().zip(b).map(|(a, b)| a + b).collect()
    }

    pub fn sub(&self, a: &El, b: &El) -> El {
        a.iter().zip(b).map(|(a, b)| a - b).collect()
    }

    pub fn scale(&self, a: &El, q: &Rat) -> El {
        a.iter().map(|a| a * q).collect()
    }

    pub fn mul(&self, a: &El, b: &El) -> Res<El> {
        let n = self.degree();
        self.budget.charge((n * n) as u64)?;
        let mut out = vec![Rat::ZERO; 2 * n - 1];
        for (i, x) in a.iter().enumerate().filter(|x| !x.1.is_zero()) {
            for (j, y) in b.iter().enumerate().filter(|y| !y.1.is_zero()) {
                out[i + j] += x * y;
            }
        }
        for k in (n..out.len()).rev() {
            let c = std::mem::replace(&mut out[k], Rat::ZERO);
            if !c.is_zero() {
                dot(&mut out[k - n..k], &c, &self.g[..n]);
            }
        }
        out.truncate(n);
        Ok(out)
    }

    /// 逆数: $a$ を掛ける写像の連立方程式
    pub fn inverse(&self, a: &El) -> Res<El> {
        if let Some(q) = Self::rational(a) {
            return if q.is_zero() { Err(Stuck::Zero) } else { Ok(self.number(Rat::ONE / q)) };
        }
        let n = self.degree();
        let mut span = Span::default();
        let mut e = a.clone();
        for k in 0..n {
            span.insert(&e);
            if k + 1 < n {
                e = self.shifted(&e);
            }
            self.budget.charge((n * n) as u64)?;
        }
        span.of(&self.one()).ok_or(Stuck::Zero)
    }

    /// $\theta a$
    fn shifted(&self, a: &El) -> El {
        let n = self.degree();
        let mut out = vec![Rat::ZERO];
        out.extend_from_slice(&a[..n - 1]);
        dot(&mut out, &a[n - 1], &self.g[..n]);
        out
    }

    pub fn power(&self, a: &El, k: i64) -> Res<El> {
        let mut base = if k < 0 { self.inverse(a)? } else { a.clone() };
        let (mut out, mut k) = (self.one(), k.unsigned_abs());
        while k > 0 {
            if k & 1 == 1 {
                out = self.mul(&out, &base)?;
            }
            k >>= 1;
            if k > 0 {
                base = self.mul(&base, &base)?;
            }
        }
        Ok(out)
    }

    /// 多項式 $p$（係数は $M$ の元。最高次は 1）の、`near` にいちばん近い根を添える
    pub fn adjoin(&mut self, p: &[El], near: C) -> Res<Id> {
        let split = self.split(p)?;
        let y = near + split.by * self.theta;
        // 選んだ根の因数は、ほかの因数よりずっと 0 に近い
        let mut by: Vec<(f64, &Vec<Rat>)> = split.factors.iter().map(|f| (relative(f, y), f)).collect();
        by.sort_by(|a, b| a.0.total_cmp(&b.0));
        if by[0].0 > 1e-7 || by.get(1).is_some_and(|b| b.0 < 1e3 * by[0].0.max(1e-13)) {
            return Err(Stuck::Time);
        }
        let h = by[0].1.clone();
        let mut next = Tower { g: h, theta: y, all: Vec::new(), budget: self.budget };
        // ニュートン法で y を丸めの限りまで
        let slope: Vec<Rat> = next.g.iter().enumerate().skip(1).map(|(k, c)| c * Rat::from(k as i64)).collect();
        for _ in 0..3 {
            let step = at(&next.g, next.theta) / at(&slope, next.theta);
            if step.norm() < 1e-6 {
                next.theta -= step;
            }
        }
        let (t, x) = (next.reduced(&split.t), next.reduced(&split.x));
        for e in &self.all {
            let e = next.put(e, &t)?;
            next.all.push(e);
        }
        next.all.push(x);
        *self = next;
        Ok(self.all.len() - 1)
    }

    /// 多項式を $g$ で割った余り
    fn reduced(&self, p: &[Rat]) -> El {
        let n = self.degree();
        let mut out = p.to_vec();
        out.resize(out.len().max(n), Rat::ZERO);
        for k in (n..out.len()).rev() {
            let c = std::mem::replace(&mut out[k], Rat::ZERO);
            if !c.is_zero() {
                dot(&mut out[k - n..k], &c, &self.g[..n]);
            }
        }
        out.truncate(n);
        out
    }

    /// 分数の多項式 $p$ の、$x$ での値
    pub fn put(&self, p: &[Rat], x: &El) -> Res<El> {
        let mut out = self.number(Rat::ZERO);
        for c in p.iter().rev() {
            out = self.mul(&out, x)?;
            out[0] += c;
        }
        Ok(out)
    }

    /// $M[x]/(p)$ を、$y=x+c\theta$ の多項式で書いて分ける
    fn split(&self, p: &[El]) -> Res<Split> {
        let (n, d) = (self.degree(), p.len() - 1);
        let size = n * d;
        for by in [0i64, 1, -1, 2, -2, 3, 5, -7, 11, 13] {
            if by == 0 && n > 1 && d == 1 {
                continue;
            }
            let mut span = Span::default();
            // x^j の係数（M の元）の並び
            let mut v: Vec<El> = (0..d).map(|j| self.number(if j == 0 { Rat::ONE } else { Rat::ZERO })).collect();
            let mut full = true;
            for _ in 0..size {
                self.budget.charge((size * size * 2) as u64)?;
                if !span.insert(&v.concat()) {
                    full = false;
                    break;
                }
                let top = v[d - 1].clone();
                let mut next: Vec<El> = Vec::with_capacity(d);
                for j in 0..d {
                    let mut c = if j == 0 { self.number(Rat::ZERO) } else { v[j - 1].clone() };
                    if top.iter().any(|q| !q.is_zero()) {
                        c = self.sub(&c, &self.mul(&top, &p[j])?);
                    }
                    if by != 0 {
                        c = self.add(&c, &self.scale(&self.shifted(&v[j]), &Rat::from(by)));
                    }
                    next.push(c);
                }
                v = next;
            }
            if !full {
                continue;
            }
            let Some(last) = span.of(&v.concat()) else { continue };
            let mut f: Vec<Rat> = last.into_iter().map(|q| -q).collect();
            f.push(Rat::ONE);
            let f = whole(&f);
            if size > 1 && !zassenhaus::squarefree(&f) {
                continue;
            }
            let zero = || self.number(Rat::ZERO);
            let mut t: Vec<El> = (0..d).map(|_| zero()).collect();
            t[0] = if n == 1 { self.number(-self.g[0].clone()) } else { let mut e = zero(); e[1] = Rat::ONE; e };
            let mut x: Vec<El> = (0..d).map(|_| zero()).collect();
            if d == 1 { x[0] = self.scale(&p[0], &-Rat::ONE) } else { x[1] = self.one() }
            let (Some(t), Some(x)) = (span.of(&t.concat()), span.of(&x.concat())) else { continue };
            let factors = zassenhaus::factor(&f, self.budget)?.iter().map(|f| monic(f)).collect();
            return Ok(Split { by: by as f64, factors, t, x });
        }
        Err(Stuck::Time)
    }

    /// 生成元の作る部分体
    pub fn sub_field(&self, gens: &[El]) -> Res<Sub> {
        let one = self.one();
        let mut s = Sub { basis: vec![one.clone()], span: Span::default() };
        s.span.insert(&one);
        let mut k = 0;
        while k < s.basis.len() {
            for g in gens {
                let x = self.mul(&s.basis[k], g)?;
                if s.span.insert(&x) {
                    s.basis.push(x);
                }
            }
            k += 1;
        }
        Ok(s)
    }

    /// ℚ の上の最小多項式（最高次は 1）
    pub fn minimal(&self, x: &El) -> Res<Vec<Rat>> {
        let mut span = Span::default();
        let mut p = self.one();
        loop {
            if let Some(c) = span.of(&p) {
                let mut out: Vec<Rat> = c.into_iter().map(|q| -q).collect();
                out.push(Rat::ONE);
                return Ok(out);
            }
            span.insert(&p);
            p = self.mul(&p, x)?;
        }
    }

    /// $x\in K$ を掛ける写像の、$L$ の上のトレースと行列式（ノルム）。$L\subseteq K$
    pub fn trace_norm(&self, x: &El, k: &Sub, l: &Sub) -> Res<(El, El)> {
        // K の L の上の基底
        let mut all = Span::default();
        let mut over: Vec<&El> = Vec::new();
        for b in &k.basis {
            if all.of(b).is_some() {
                continue;
            }
            for c in &l.basis {
                all.insert(&self.mul(b, c)?);
            }
            over.push(b);
        }
        let (n, m) = (over.len(), l.degree());
        let mut a: Vec<Vec<El>> = Vec::new();
        for b in &over {
            let c = all.of(&self.mul(x, b)?).ok_or(Stuck::Zero)?;
            a.push((0..n).map(|j| (0..m).fold(self.number(Rat::ZERO), |s, i| self.add(&s, &self.scale(&l.basis[i], &c[j * m + i])))).collect());
        }
        let trace = (0..n).fold(self.number(Rat::ZERO), |s, j| self.add(&s, &a[j][j]));
        let mut det = self.one();
        for j in 0..n {
            let Some(p) = (j..n).find(|i| a[*i][j].iter().any(|q| !q.is_zero())) else { return Ok((trace, self.number(Rat::ZERO))) };
            if p != j {
                a.swap(p, j);
                det = self.scale(&det, &-Rat::ONE);
            }
            det = self.mul(&det, &a[j][j])?;
            let inverse = self.inverse(&a[j][j])?;
            for i in j + 1..n {
                let by = self.mul(&a[i][j], &inverse)?;
                if by.iter().all(Rat::is_zero) {
                    continue;
                }
                for c in j..n {
                    a[i][c] = self.sub(&a[i][c], &self.mul(&by, &a[j][c])?);
                }
            }
        }
        Ok((trace, det))
    }

    /// 分数の多項式 $p$ の根のうち、$M$ に入るものの全部。`guess` は、先に試す元
    pub fn roots(&self, p: &[Rat], guess: &[El]) -> Res<Vec<El>> {
        let mut out: Vec<El> = Vec::new();
        let mut rest: Vec<El> = p.iter().map(|c| self.number(c.clone())).collect();
        for g in guess {
            if rest.len() <= 2 {
                break;
            }
            if out.contains(g) || relative(p, self.value(g)) > 1e-8 || self.put(p, g)?.iter().any(|q| !q.is_zero()) {
                continue;
            }
            rest = self.divided(&rest, g)?;
            out.push(g.clone());
        }
        if rest.len() == 2 {
            out.push(self.scale(&rest[0], &-Rat::ONE));
        }
        if rest.len() <= 2 {
            return Ok(out);
        }
        let n = self.degree();
        let split = self.split(&rest)?;
        for h in split.factors.iter().filter(|h| h.len() == n + 1) {
            // ℚ[y]/(h) は M そのもの: x を θ の冪で書く
            let own = Tower { g: h.clone(), theta: C::new(0.0, 0.0), all: Vec::new(), budget: self.budget };
            let (t, x) = (own.reduced(&split.t), own.reduced(&split.x));
            let (mut span, mut e) = (Span::default(), own.one());
            for _ in 0..n {
                span.insert(&e);
                e = own.mul(&e, &t)?;
            }
            out.push(span.of(&x).ok_or(Stuck::Time)?);
        }
        Ok(out)
    }

    /// $x-r$ で割った商（割り切れるとき）
    fn divided(&self, p: &[El], r: &El) -> Res<Vec<El>> {
        let mut q = vec![p[p.len() - 1].clone()];
        for c in p[1..p.len() - 1].iter().rev() {
            let next = self.add(c, &self.mul(&q[q.len() - 1], r)?);
            q.push(next);
        }
        q.reverse();
        Ok(q)
    }

    /// $M=\mathbb Q(\text{gens})$ の自己同型の全部を、$\theta$ の行き先で。初めは恒等写像
    pub fn automorphisms(&self, gens: &[El]) -> Res<Vec<El>> {
        let n = self.degree();
        let theta = if n == 1 { self.number(-self.g[0].clone()) } else { let mut e = self.number(Rat::ZERO); e[1] = Rat::ONE; e };
        let gens: Vec<&El> = gens.iter().filter(|g| Self::rational(g).is_none()).collect();
        let polys = gens.iter().map(|g| self.minimal(g)).collect::<Res<Vec<_>>>()?;
        // 候補: 生成元の冪の積と、その −1 倍
        let mut guess = vec![self.one()];
        for (g, p) in gens.iter().zip(&polys) {
            let mut all = Vec::new();
            let mut e = self.one();
            for _ in 0..p.len().max(7) - 1 {
                for a in &guess {
                    let v = self.mul(a, &e)?;
                    if !all.contains(&v) {
                        all.push(v);
                    }
                }
                e = self.mul(&e, g)?;
            }
            guess = all;
            guess.truncate(2_000);
        }
        let other: Vec<El> = guess.iter().map(|g| self.scale(g, &-Rat::ONE)).collect();
        guess.extend(other);
        let roots = polys.iter().map(|p| self.roots(p, &guess)).collect::<Res<Vec<_>>>()?;
        // θ を、生成元の多項式に: 基底は生成元の積
        let (mut span, mut words, mut basis) = (Span::default(), vec![vec![0u32; gens.len()]], vec![self.one()]);
        span.insert(&basis[0]);
        let mut k = 0;
        while k < basis.len() {
            for (j, g) in gens.iter().enumerate() {
                let x = self.mul(&basis[k], g)?;
                if span.insert(&x) {
                    let mut w = words[k].clone();
                    w[j] += 1;
                    words.push(w);
                    basis.push(x);
                }
            }
            k += 1;
        }
        let c = span.of(&theta).ok_or(Stuck::Time)?;
        let mut out = Vec::new();
        let mut pick = vec![0; gens.len()];
        'tuples: loop {
            let image = |w: &[u32]| -> Res<El> {
                w.iter().enumerate().try_fold(self.one(), |s, (j, e)| self.mul(&s, &self.power(&roots[j][pick[j]], i64::from(*e))?))
            };
            let mut to = self.number(Rat::ZERO);
            for (c, w) in c.iter().zip(&words).filter(|x| !x.0.is_zero()) {
                to = self.add(&to, &self.scale(&image(w)?, c));
            }
            // θ の行き先が g の根で、生成元が選んだ所へ移れば、自己同型
            if self.put(&self.g, &to)?.iter().all(Rat::is_zero) {
                let mut same = true;
                for (j, g) in gens.iter().enumerate() {
                    same = same && self.put(g, &to)? == roots[j][pick[j]];
                }
                if same && !out.contains(&to) {
                    out.push(to);
                }
            }
            for j in 0..pick.len() {
                pick[j] += 1;
                if pick[j] < roots[j].len() {
                    continue 'tuples;
                }
                pick[j] = 0;
            }
            break;
        }
        if let Some(k) = out.iter().position(|x| *x == theta) {
            out.swap(0, k);
        }
        Ok(out)
    }

    /// 生成元（整数の元でなければ、分母を払ったもの）の作る環の、ℤ の上の基底
    fn lattice(&self, k: &Sub, gens: &[El]) -> Res<Vec<El>> {
        // 分母を払った生成元の積の張る格子は、整数の環の部分環
        let mut lattice = vec![self.one()];
        for g in gens {
            let p = whole(&self.minimal(g)?);
            let g = self.scale(g, &Rat::from(p[p.len() - 1].clone()));
            let mut next = Vec::new();
            let mut e = self.one();
            for _ in 0..p.len() - 1 {
                for a in &lattice {
                    next.push(self.mul(a, &e)?);
                }
                e = self.mul(&e, &g)?;
            }
            lattice = self.echelon(k, next);
        }
        Ok(lattice)
    }

    /// 代数的整数の作る環 $\mathbb Z[\text{gens}]$ の判別式
    pub fn ring_discriminant(&self, gens: &[El]) -> Res<Int> {
        let k = self.sub_field(gens)?;
        Ok(Order::new(self, self.lattice(&k, gens)?)?.disc)
    }

    /// 体 $K$ の判別式 $d_K$ と、整数の環の ℤ の上の基底。`gens` は $K$ の生成元
    pub fn integers(&self, gens: &[El]) -> Res<(Int, Vec<El>)> {
        let k = self.sub_field(gens)?;
        let n = k.degree();
        let lattice = self.lattice(&k, gens)?;
        let mut order = Order::new(self, lattice)?;
        let (factors, rest) = num::factor_int(&order.disc.clone(), self.budget)?;
        if rest.is_some() {
            return Err(Stuck::Time);
        }
        for (p, e) in factors {
            if e < 2 {
                continue;
            }
            while let Some(more) = order.grown(self, &p)? {
                let mut all = order.basis.clone();
                all.extend(more);
                order = Order::new(self, self.echelon(&k, all))?;
            }
        }
        debug_assert_eq!(order.basis.len(), n);
        Ok((order.disc, order.basis))
    }

    /// 元の張る格子の基底（階段の形）
    fn echelon(&self, k: &Sub, all: Vec<El>) -> Vec<El> {
        let mut rows: Vec<Vec<Rat>> = all.iter().filter_map(|x| k.span.of(x)).collect();
        let mut out = Vec::new();
        for c in (0..k.degree()).rev() {
            // 互除法
            loop {
                rows.retain(|r| r.iter().any(|q| !q.is_zero()));
                let Some(p) = (0..rows.len()).filter(|i| !rows[*i][c].is_zero()).min_by(|a, b| size(&rows[*a][c]).cmp(&size(&rows[*b][c]))) else { break };
                let pivot = rows[p].clone();
                let mut left = false;
                for (i, r) in rows.iter_mut().enumerate() {
                    if i != p && !r[c].is_zero() {
                        let q = Rat::from((&r[c] / &pivot[c]).floor());
                        dot(r, &q, &pivot);
                        left |= !r[c].is_zero();
                    }
                }
                if !left {
                    rows.remove(p);
                    out.push(pivot);
                    break;
                }
            }
        }
        out.reverse();
        out.iter().map(|r| r.iter().zip(&k.basis).fold(self.number(Rat::ZERO), |s, (c, b)| self.add(&s, &self.scale(b, c)))).collect()
    }
}

fn size(q: &Rat) -> Rat {
    if *q < Rat::ZERO { -q.clone() } else { q.clone() }
}

struct Split {
    by: f64,
    factors: Vec<Vec<Rat>>,
    /// $\theta$ と $x$ を、$y$ の多項式で
    t: Vec<Rat>,
    x: Vec<Rat>,
}

/// 整数の環の部分環（ℤ の上の基底と、積の係数）
struct Order {
    basis: Vec<El>,
    table: Vec<Vec<Vec<Int>>>,
    disc: Int,
}

impl Order {
    fn new(m: &Tower, basis: Vec<El>) -> Res<Order> {
        let mut span = Span::default();
        basis.iter().for_each(|b| {
            span.insert(b);
        });
        let n = basis.len();
        let mut table = vec![Vec::new(); n];
        for i in 0..n {
            for j in 0..n {
                let c = span.of(&m.mul(&basis[i], &basis[j])?).ok_or(Stuck::Time)?;
                table[i].push(c.iter().map(num::as_int).collect::<Option<Vec<Int>>>().ok_or(Stuck::Time)?);
            }
        }
        // トレースの形の行列式
        let trace: Vec<Int> = (0..n).map(|i| (0..n).fold(Int::ZERO, |s, j| s + &table[i][j][j])).collect();
        let mut a: Vec<Vec<Rat>> = (0..n).map(|i| (0..n).map(|j| Rat::from((0..n).fold(Int::ZERO, |s, l| s + &table[i][j][l] * &trace[l]))).collect()).collect();
        let mut det = Rat::ONE;
        for c in 0..n {
            let p = (c..n).find(|i| !a[*i][c].is_zero()).ok_or(Stuck::Time)?;
            if p != c {
                a.swap(p, c);
                det = -det;
            }
            det *= &a[c][c];
            let row = a[c].clone();
            for r in a.iter_mut().skip(c + 1) {
                let by = &r[c] / &row[c];
                dot(r, &by, &row);
            }
        }
        Ok(Order { basis, table, disc: num::as_int(&det).ok_or(Stuck::Time)? })
    }

    /// $p$ で割れる所で大きくできるなら、足す元（Pohst–Zassenhaus の 2 段の方法）
    fn grown(&self, m: &Tower, p: &Int) -> Res<Option<Vec<El>>> {
        let n = self.basis.len();
        if !(&self.disc % (p * p)).is_zero() {
            return Ok(None);
        }
        m.budget.charge((n * n * n * n) as u64)?;
        let times = |a: &[Int], b: &[Int]| -> Vec<Int> {
            let mut out = vec![Int::ZERO; n];
            for (i, x) in a.iter().enumerate().filter(|x| !x.1.is_zero()) {
                for (j, y) in b.iter().enumerate().filter(|y| !y.1.is_zero()) {
                    let c = x * y;
                    for (o, t) in out.iter_mut().zip(&self.table[i][j]) {
                        *o += &c * t;
                    }
                }
            }
            out.iter().map(|v| num::modulo(v, p)).collect()
        };
        let unit = |i: usize| -> Vec<Int> { (0..n).map(|j| if i == j { Int::ONE } else { Int::ZERO }).collect() };
        // x ↦ x^q（q = p^k ≥ n）の核が、p を含む素イデアルの全部の共通部分
        let mut images: Vec<Vec<Int>> = (0..n).map(unit).collect();
        let mut q = Int::ONE;
        while q < Int::from(n) {
            q *= p;
            for v in &mut images {
                let base = v.clone();
                let bits = p.bit_len();
                let mut out = base.clone();
                for b in (0..bits - 1).rev() {
                    out = times(&out, &out);
                    if p.bit(b) {
                        out = times(&out, &base);
                    }
                }
                *v = out;
            }
        }
        let radical = kernel(&images, p);
        // I = (核) + pO の基底
        let mut ideal = radical;
        let free: Vec<usize> = {
            let lead: Vec<usize> = ideal.iter().filter_map(|r| r.iter().position(|c| !c.is_zero())).collect();
            (0..n).filter(|c| !lead.contains(c)).collect()
        };
        for c in free {
            ideal.push(unit(c).into_iter().map(|v| v * p).collect());
        }
        let mut span = Span::default();
        for r in &ideal {
            span.insert(&r.iter().map(|v| Rat::from(v.clone())).collect::<Vec<_>>());
        }
        // y I ⊆ p I となる y ∈ O / pO
        let mut maps: Vec<Vec<Int>> = Vec::new();
        for i in 0..n {
            let mut row = Vec::new();
            for w in &ideal {
                let mut v = vec![Int::ZERO; n];
                for (j, y) in w.iter().enumerate().filter(|y| !y.1.is_zero()) {
                    for (o, t) in v.iter_mut().zip(&self.table[i][j]) {
                        *o += y * t;
                    }
                }
                let c = span.of(&v.into_iter().map(Rat::from).collect::<Vec<_>>()).ok_or(Stuck::Time)?;
                for q in c {
                    row.push(num::modulo(&num::as_int(&q).ok_or(Stuck::Time)?, p));
                }
            }
            maps.push(row);
        }
        let more = kernel(&maps, p);
        let over = Rat::ONE / Rat::from(p.clone());
        let lift = |r: &Vec<Int>| r.iter().zip(&self.basis).fold(m.number(Rat::ZERO), |s, (c, b)| m.add(&s, &m.scale(b, &(Rat::from(c.clone()) * &over))));
        Ok((!more.is_empty()).then(|| more.iter().map(lift).collect()))
    }
}

/// $\sum_ic_ir_i\equiv0\pmod p$ の解 $c$ の基底（階段の形）
fn kernel(rows: &[Vec<Int>], p: &Int) -> Vec<Vec<Int>> {
    let n = rows.len();
    let mut a: Vec<(Vec<Int>, Vec<Int>)> = rows.iter().enumerate().map(|(i, r)| (r.clone(), (0..n).map(|j| if i == j { Int::ONE } else { Int::ZERO }).collect())).collect();
    let clear = |r: &mut Vec<Int>, by: &Int, o: &[Int]| r.iter_mut().zip(o).for_each(|(x, y)| *x = num::modulo(&(&*x - by * y), p));
    let mut done = 0;
    for c in 0..rows.first().map_or(0, Vec::len) {
        let Some(k) = (done..n).find(|k| !a[*k].0[c].is_zero()) else { continue };
        a.swap(k, done);
        let Some(inverse) = num::mod_inverse(&a[done].0[c], p) else { continue };
        let pivot = a[done].clone();
        for r in a.iter_mut().skip(done + 1) {
            let by = num::modulo(&(&r.0[c] * &inverse), p);
            clear(&mut r.0, &by, &pivot.0);
            clear(&mut r.1, &by, &pivot.1);
        }
        done += 1;
    }
    let mut out: Vec<Vec<Int>> = a.split_off(done).into_iter().map(|r| r.1).collect();
    // 階段の形に
    let mut at = 0;
    for c in 0..n {
        let Some(k) = (at..out.len()).find(|k| !out[*k][c].is_zero()) else { continue };
        out.swap(k, at);
        let Some(inverse) = num::mod_inverse(&out[at][c], p) else { continue };
        out[at].iter_mut().for_each(|v| *v = num::modulo(&(&*v * &inverse), p));
        let pivot = out[at].clone();
        for (k, r) in out.iter_mut().enumerate() {
            if k != at && !r[c].is_zero() {
                let by = r[c].clone();
                clear(r, &by, &pivot);
            }
        }
        at += 1;
    }
    out
}

/// 正の分数の $n$ 乗根が分数なら、その値
pub(crate) fn rational_root(q: &Rat, n: usize) -> Option<Rat> {
    let top = num::exact_root(q.numerator(), n)?;
    let low = num::exact_root(&Int::from(q.denominator().clone()), n)?;
    Some(Rat::from_parts(top, Nat::try_from(low).ok()?))
}
