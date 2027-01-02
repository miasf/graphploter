//! 端が番号の和の等式 $\sum_{k=0}^n\binom nkx^k=(1+x)^n$・$\sum_{i=r}^n\binom ir=\binom{n+1}{r+1}$・$\sum_{k=0}^r\binom mk\binom n{r-k}=\binom{m+n}r$ を、
//! 番号を 1 つ増やす漸化式で示す（ザイルバーガーの方法）。
//!
//! 和 $S(n)=\sum_{k=l}^hf(n,k)$ の項が、階乗・べき・多項式の積の和のとき:
//!
//! 1. $D\,f(n+1,k)-C\,f(n,k)=T(k+1)-T(k)$ となる $D,C$（$k$ の無い多項式）と $T$ を、未定係数の連立 1 次方程式で探す
//! 2. **見つけた式は、多項式の恒等式として確かめ直す**（探し方に誤りがあっても、ここで落ちる）
//! 3. $k$ で足すと $D\,S(n+1)-C\,S(n)=T(h+1)-T(l)+(\text{増えた項})$。右辺の式 $g$ が、同じ漸化式を満たすことと、初めの番号（$h=l$）で和と同じことを確かめる
//!
//! 階乗は $\Gamma$ で書き、分母の $1/\Gamma$ はどこでも値を持つので、$\binom nk$（$k>n$）の 0 も同じ式で扱える。分子の $\Gamma$ の中が正であること・$D\ne0$ は、
//! 番号の条件から確かめる。確かめられない条件は [`Proof::needs`] で返す

use fieldnum::trees::CollectTree as _;
use std::cell::RefCell;
use std::collections::BTreeMap;

use super::algebra::{divide, primitive};
use crate::eval::Params;
use crate::exact::mpoly::{Frac, MPoly};
use crate::exact::num::{self, Int, Rat};
use crate::exact::infinite_sum::linear_in;
use crate::exact::term::{sub as minus, Term};
use crate::functions::Func;
use crate::parser::{BinOp, Chain, Expr, Formula, Rel, SetE};

/// 文字の数の上限（番号・実数の文字・ほかの値の合計）
const DIM: usize = 10;
/// 和の項の数の上限
const PIECES: usize = 40;
/// 階乗のずれの上限
const SHIFT: i64 = 24;
/// 未定係数の多項式の次数の上限
const DEGREE: usize = 6;
/// 大きすぎる番号のべき・係数は扱わない
const LARGE: i64 = 60;

/// $c_1x_1+\cdots+c$（係数は整数）
#[derive(Clone, PartialEq, Eq, PartialOrd, Ord, Debug)]
struct Lin {
    v: Vec<i64>,
    c: i64,
}

impl Lin {
    fn number(c: i64) -> Lin {
        Lin { v: vec![0; DIM], c }
    }

    fn plus(&self, o: &Lin, times: i64) -> Lin {
        Lin { v: self.v.iter().zip(&o.v).map(|(a, b)| a + times * b).collect(), c: self.c + times * o.c }
    }

    fn plus_number(&self, c: i64) -> Lin {
        Lin { v: self.v.clone(), c: self.c + c }
    }

    fn is_number(&self) -> bool {
        self.v.iter().all(|c| *c == 0)
    }

    /// 文字 `x` に `l` を入れる
    fn put(&self, x: usize, l: &Lin) -> Lin {
        let mut a = self.clone();
        let k = std::mem::take(&mut a.v[x]);
        a.plus(l, k)
    }

    fn poly(&self) -> MPoly {
        let mut p = MPoly::constant(DIM, Rat::from(Int::from(self.c)));
        for (i, c) in self.v.iter().enumerate().filter(|(_, c)| **c != 0) {
            let mut e = vec![0; DIM];
            e[i] = 1;
            p.t.insert(e, Rat::from(Int::from(*c)));
        }
        p
    }

    fn of(p: &MPoly) -> Option<Lin> {
        let mut out = Lin::number(0);
        for (e, c) in &p.t {
            let c = num::as_int(c).and_then(|c| i64::try_from(&c).ok()).filter(|c| c.abs() < 1000)?;
            match e.iter().sum::<u32>() {
                0 => out.c = c,
                1 => out.v[e.iter().position(|k| *k == 1)?] = c,
                _ => return None,
            }
        }
        Some(out)
    }
}

/// 階乗・べき・有理式の積
#[derive(Clone, Debug)]
struct Piece {
    /// $\Gamma(L)$ と、その重なり
    gammas: BTreeMap<Lin, i64>,
    /// 底と、指数（定数の部分は `r` に入れる）
    powers: BTreeMap<Vec<(Vec<u32>, Rat)>, Vec<i64>>,
    r: Frac,
}

fn rat(c: i64) -> Rat {
    Rat::from(Int::from(c))
}

impl Piece {
    fn of(r: Frac) -> Piece {
        Piece { gammas: BTreeMap::new(), powers: BTreeMap::new(), r }
    }

    fn times(&self, o: &Piece) -> Option<Piece> {
        let mut out = self.clone();
        for (l, m) in &o.gammas {
            *out.gammas.entry(l.clone()).or_default() += m;
        }
        out.gammas.retain(|_, m| *m != 0);
        out.r = out.r.mul(&o.r).ok()?;
        for (b, v) in &o.powers {
            out.power(b.clone(), v)?;
        }
        Some(out)
    }

    /// 底 `b` のべきを掛ける
    fn power(&mut self, b: Vec<(Vec<u32>, Rat)>, v: &[i64]) -> Option<()> {
        let sign = base_of(&b).as_constant() == Some(rat(-1));
        let old = self.powers.entry(b).or_insert_with(|| vec![0; DIM]);
        // 指数は整数なので、(−1)^(2k) = 1
        old.iter_mut().zip(v).for_each(|(a, c)| *a = if sign { (*a + c).rem_euclid(2) } else { *a + c });
        self.powers.retain(|_, v| v.iter().any(|c| *c != 0));
        Some(())
    }

    fn raised(&self, k: i64) -> Option<Piece> {
        if k.abs() > LARGE {
            return None;
        }
        let mut out = Piece::of(self.r.pow(k).ok()??);
        out.gammas = self.gammas.iter().map(|(l, m)| (l.clone(), m * k)).filter(|(_, m)| *m != 0).collect_tree();
        for (b, v) in &self.powers {
            out.power(b.clone(), &v.iter().map(|c| c * k).collect::<Vec<_>>())?;
        }
        Some(out)
    }

    /// 文字 `x` に `l` を入れる
    fn put(&self, x: usize, l: &Lin) -> Option<Piece> {
        let p = l.poly();
        let mut out = Piece::of(Frac { num: compose(&self.r.num, x, &p)?, den: compose(&self.r.den, x, &p)? });
        if out.r.den.is_zero() {
            return None;
        }
        for (g, m) in &self.gammas {
            *out.gammas.entry(g.put(x, l)).or_default() += m;
        }
        out.gammas.retain(|_, m| *m != 0);
        for (b, v) in &self.powers {
            let e = Lin { v: v.clone(), c: 0 }.put(x, l);
            let whole = Frac::of(base_of(b)).pow(e.c).ok()??;
            out.r = out.r.mul(&whole).ok()?;
            out.power(b.clone(), &e.v)?;
        }
        out.settled()
    }

    /// 数の階乗を、値に。$1/\Gamma(0)=0$。分子の $\Gamma(0)$ は値が無い
    fn settled(mut self) -> Option<Piece> {
        for (l, m) in self.gammas.clone() {
            if !l.is_number() {
                continue;
            }
            self.gammas.remove(&l);
            if l.c <= 0 {
                if m > 0 {
                    return None;
                }
                return Some(Piece::of(Frac::constant(DIM, Rat::ZERO)));
            }
            if l.c > LARGE {
                return None;
            }
            let f = (1..l.c).fold(Rat::ONE, |a, i| a * rat(i));
            self.r = self.r.mul(&Frac::constant(DIM, f).pow(m).ok()??).ok()?;
        }
        Some(self)
    }
}

fn key(p: &MPoly) -> Vec<(Vec<u32>, Rat)> {
    p.t.iter().map(|(e, c)| (e.to_vec(), c.clone())).collect()
}

fn base_of(b: &[(Vec<u32>, Rat)]) -> MPoly {
    MPoly { n: DIM, t: b.iter().cloned().collect_tree().into() }
}

/// 多項式の文字 `x` に `q` を入れる
fn compose(p: &MPoly, x: usize, q: &MPoly) -> Option<MPoly> {
    let mut out = MPoly::zero(DIM);
    for (k, c) in parts(p, x).iter().enumerate().rev() {
        out = if k + 1 == p.deg_in(x) as usize + 1 { c.clone() } else { out.mul(q).ok()?.add(c).ok()? };
    }
    Some(out)
}

/// `x` の多項式と見た係数（低い次数から）
fn parts(p: &MPoly, x: usize) -> Vec<MPoly> {
    let mut out = vec![MPoly::zero(DIM); p.deg_in(x) as usize + 1];
    for (e, c) in &p.t {
        let mut f = e.clone();
        let k = std::mem::take(&mut f[x]);
        out[k as usize].t.insert(f, c.clone());
    }
    out
}

/// 商（割り切れるとき）
pub(super) fn quotient(p: &MPoly, q: &MPoly) -> Option<MPoly> {
    super::algebra::within(super::QUICK_WORK, || divide(p, q)).ok().flatten()
}

/// 最大公約数（数の倍は決めない）。大きくなりすぎたら 1
pub(super) fn gcd(a: &MPoly, b: &MPoly) -> MPoly {
    fn content(p: &MPoly, x: usize, depth: usize) -> MPoly {
        parts(p, x).iter().filter(|c| !c.is_zero()).fold(MPoly::zero(DIM), |g, c| go(&g, c, depth + 1))
    }
    fn go(a: &MPoly, b: &MPoly, depth: usize) -> MPoly {
        if a.is_zero() {
            return primitive(b.clone(), true);
        }
        if b.is_zero() {
            return primitive(a.clone(), true);
        }
        let one = MPoly::one(DIM);
        let Some(x) = (0..DIM).find(|i| a.deg_in(*i) > 0 || b.deg_in(*i) > 0) else { return one };
        if depth > 40 {
            return one;
        }
        let (ca, cb) = (content(a, x, depth), content(b, x, depth));
        let outer = go(&ca, &cb, depth + 1);
        let (Some(mut p), Some(mut q)) = (quotient(a, &ca), quotient(b, &cb)) else { return one };
        if p.deg_in(x) < q.deg_in(x) {
            std::mem::swap(&mut p, &mut q);
        }
        while !q.is_zero() {
            if q.deg_in(x) == 0 {
                return outer;
            }
            // 擬似剰余
            let lead = parts(&q, x).pop().unwrap();
            let mut r = p.clone();
            while !r.is_zero() && r.deg_in(x) >= q.deg_in(x) {
                let up = r.deg_in(x) - q.deg_in(x);
                let top = parts(&r, x).pop().unwrap();
                let step = MPoly::var(DIM, x).pow(up).and_then(|s| s.mul(&top)).and_then(|s| s.mul(&q));
                match (r.mul(&lead), step) {
                    (Ok(l), Ok(s)) => match l.sub(&s) {
                        Ok(n) => r = n,
                        Err(_) => return outer,
                    },
                    _ => return outer,
                }
                if r.len() > 2000 {
                    return outer;
                }
            }
            p = q;
            q = if r.is_zero() { r } else { quotient(&r, &content(&r, x, depth)).map_or(MPoly::zero(DIM), |q| primitive(q, true)) };
        }
        primitive(p.mul(&outer).unwrap_or(outer), true)
    }
    go(a, b, 0)
}

/// 式を読む入れ物: 文字の並び（番号・実数・ほかの値）
struct Reader<'a> {
    whole: &'a [String],
    names: RefCell<Vec<Term>>,
}

impl Reader<'_> {
    fn index(&self, t: &Term) -> Option<usize> {
        let mut names = self.names.borrow_mut();
        if let Some(i) = names.iter().position(|n| n == t) {
            return Some(i);
        }
        (names.len() < DIM).then(|| {
            names.push(t.clone());
            names.len() - 1
        })
    }

    fn moves(&self, t: &Term) -> bool {
        let mut v = Vec::new();
        crate::exact::solve::collect_syms(t, &mut v);
        v.iter().any(|n| self.whole.contains(n))
    }

    /// 番号の 1 次式
    fn lin(&self, t: &Term) -> Option<Lin> {
        let ps = self.read(t)?;
        let mut p = MPoly::zero(DIM);
        for x in &ps {
            (x.gammas.is_empty() && x.powers.is_empty() && x.r.den.as_constant().is_some()).then_some(())?;
            p = p.add(&x.r.num.scale(&(Rat::ONE / x.r.den.as_constant()?))).ok()?;
        }
        let l = Lin::of(&p)?;
        // 番号でない文字が入った指数・階乗は扱わない
        l.v.iter().enumerate().all(|(i, c)| *c == 0 || matches!(&self.names.borrow()[i], Term::Sym(n) if self.whole.contains(n))).then_some(l)
    }

    fn read(&self, t: &Term) -> Option<Vec<Piece>> {
        // 番号の無い $\sqrt5$・$\cos\theta$ は、1 つの文字と見る
        let plain = |i: usize| vec![Piece::of(Frac::of(MPoly::var(DIM, i)))];
        let gamma = |l: Lin, m: i64| -> Option<Piece> {
            let mut p = Piece::of(Frac::constant(DIM, Rat::ONE));
            p.gammas.insert(l, m);
            p.settled()
        };
        Some(match t {
            Term::Num(q) => vec![Piece::of(Frac::constant(DIM, q.clone()))],
            Term::Sym(_) => plain(self.index(t)?),
            Term::Add(v) => {
                let mut out = Vec::new();
                for x in v {
                    out.extend(self.read(x)?);
                }
                (out.len() <= PIECES).then_some(out)?
            }
            Term::Mul(v) => {
                let mut out = vec![Piece::of(Frac::constant(DIM, Rat::ONE))];
                for x in v {
                    out = spread(&out, &gathered(self.read(x)?)?)?;
                }
                out
            }
            Term::Fn(Func::Gamma, a) if a.len() == 1 && self.moves(t) => vec![gamma(self.lin(&a[0])?, 1)?],
            Term::Fn(Func::NCr, a) if a.len() == 2 && self.moves(t) => {
                let (n, k) = (self.lin(&a[0])?, self.lin(&a[1])?);
                let parts = [gamma(n.plus_number(1), 1)?, gamma(k.plus_number(1), -1)?, gamma(n.plus(&k, -1).plus_number(1), -1)?];
                vec![parts[0].times(&parts[1])?.times(&parts[2])?]
            }
            Term::Pow(b, e) => {
                if let Some(k) = e.as_rat().and_then(num::as_int).and_then(|k| i64::try_from(&k).ok()).filter(|k| k.abs() <= LARGE) {
                    let base = gathered(self.read(b)?)?;
                    if let [one] = base.as_slice() {
                        // 番号の 1 次式の分母 1/(k+1) は Γ(k+1)/Γ(k+2)
                        if k < 0 && one.gammas.is_empty() && one.powers.is_empty() && self.moves(b) {
                            let den = one.r.den.as_constant()?;
                            // 符号は書いたとおり（和の範囲で正の側と見る。違えば、正かの確かめで落ちる）
                            let p = primitive(one.r.num.clone(), false);
                            let l = Lin::of(&p)?;
                            let scale = one.r.num.t.iter().next_back()?.1 / p.t.iter().next_back()?.1 / den;
                            let mut out = Piece::of(Frac::constant(DIM, scale).pow(k).ok()??);
                            out.gammas.insert(l.clone(), -k);
                            out.gammas.insert(l.plus_number(1), k);
                            return Some(vec![out.settled()?]);
                        }
                        return Some(vec![one.raised(k)?]);
                    }
                    if !(0..=8).contains(&k) {
                        return if self.moves(t) { None } else { Some(plain(self.index(t)?)) };
                    }
                    let mut out = vec![Piece::of(Frac::constant(DIM, Rat::ONE))];
                    for _ in 0..k {
                        out = gathered(spread(&out, &base)?)?;
                    }
                    return Some(out);
                }
                if !self.moves(t) {
                    return Some(plain(self.index(t)?));
                }
                let e = self.lin(e)?;
                (e.c.abs() <= LARGE && e.v.iter().all(|c| c.abs() <= LARGE)).then_some(())?;
                let base = gathered(self.read(b)?)?;
                let [one] = base.as_slice() else { return None };
                (one.gammas.is_empty() && one.powers.is_empty() && !self.moves(b)).then_some(())?;
                let mut out = Piece::of(one.r.pow(e.c).ok()??);
                for (p, sign) in [(&one.r.num, 1), (&one.r.den, -1)] {
                    let v: Vec<i64> = e.v.iter().map(|c| c * sign).collect();
                    for (b, m) in bases(p)? {
                        out.power(key(&b), &v.iter().map(|c| c * m).collect::<Vec<_>>())?;
                    }
                }
                vec![out]
            }
            _ if !self.moves(t) => plain(self.index(t)?),
            _ => return None,
        })
    }
}

/// べきの底を、素数・文字・残りの多項式に分ける（$4^n=2^{2n}$・$(xy)^n=x^ny^n$）
fn bases(p: &MPoly) -> Option<Vec<(MPoly, i64)>> {
    if p.is_zero() {
        return None;
    }
    let mut out = Vec::new();
    let mut rest = p.clone();
    for i in 0..DIM {
        let k = rest.t.keys().map(|e| e[i]).min()?;
        if k > 0 {
            out.push((MPoly::var(DIM, i), i64::from(k)));
            rest.t = rest.t.into_iter().map(|(mut e, c)| { e[i] -= k; (e, c) }).collect_tree().into();
        }
    }
    let body = primitive(rest.clone(), true);
    let scale = rest.t.iter().next_back()?.1 / body.t.iter().next_back()?.1;
    if num::sign(&scale) < 0 {
        out.push((MPoly::constant(DIM, rat(-1)), 1));
    }
    let size = |v: Int| i64::try_from(&v).ok().map(i64::abs).filter(|v| *v < 1_000_000);
    for (mut v, sign) in [(size(scale.numerator().clone())?, 1), (size(Int::from(scale.denominator().clone()))?, -1)] {
        let mut q = 2;
        while v > 1 {
            if q * q > v {
                q = v;
            }
            let mut m = 0;
            while v % q == 0 {
                v /= q;
                m += 1;
            }
            if m > 0 {
                out.push((MPoly::constant(DIM, rat(q)), m * sign));
            }
            q += 1;
        }
    }
    if body.as_constant().is_none() {
        out.push((body, 1));
    }
    Some(out)
}

fn spread(a: &[Piece], b: &[Piece]) -> Option<Vec<Piece>> {
    (a.len() * b.len() <= PIECES).then_some(())?;
    a.iter().flat_map(|x| b.iter().map(move |y| x.times(y))).collect()
}

/// 同じ階乗・べきの項をまとめる
fn gathered(v: Vec<Piece>) -> Option<Vec<Piece>> {
    let mut out: Vec<Piece> = Vec::new();
    for p in v {
        match out.iter_mut().find(|o| o.gammas == p.gammas && o.powers == p.powers) {
            Some(o) => o.r = o.r.add(&p.r).ok()?,
            None => out.push(p),
        }
    }
    let zero = out.first().cloned();
    out.retain(|p| !p.r.num.is_zero());
    if out.is_empty() {
        out.extend(zero.map(|_| Piece::of(Frac::constant(DIM, Rat::ZERO))));
    }
    Some(out)
}

/// どの項にも共通の階乗: 分子はいちばん小さいずれ、分母は最大のずれ。項は、その多項式倍
struct Kernel {
    up: Vec<Lin>,
    down: Vec<Lin>,
    powers: BTreeMap<Vec<(Vec<u32>, Rat)>, Vec<i64>>,
}

/// $\prod_{i<m}(L+i)$
fn rising(l: &Lin, m: i64) -> Option<MPoly> {
    (0..=SHIFT).contains(&m).then_some(())?;
    (0..m).try_fold(MPoly::one(DIM), |p, i| p.mul(&l.plus_number(i).poly()).ok())
}

/// 項の並びを (共通の階乗とべき, 項ごとの多項式の倍) に。べきが違う項があれば None
fn common(v: &[&Piece]) -> Option<(Kernel, Vec<Frac>)> {
    let live: Vec<usize> = (0..v.len()).filter(|i| !v[*i].r.num.is_zero()).collect();
    let powers = live.first().map_or_else(BTreeMap::new, |i| v[*i].powers.clone());
    live.iter().all(|i| v[*i].powers == powers).then_some(())?;
    let mut groups: Vec<Vec<i64>> = live.iter().flat_map(|i| v[*i].gammas.keys().map(|l| l.v.clone())).collect();
    groups.sort();
    groups.dedup();
    let mut out: Vec<Frac> = v.iter().map(|p| p.r.clone()).collect();
    let (mut up, mut down) = (Vec::new(), Vec::new());
    for g in groups {
        // 項ごとの、分子と分母のずれ
        let mut rows: Vec<(Vec<i64>, Vec<i64>)> = live
            .iter()
            .map(|i| {
                let (mut a, mut b) = (Vec::new(), Vec::new());
                for (l, m) in v[*i].gammas.iter().filter(|(l, _)| l.v == g) {
                    (0..m.unsigned_abs()).for_each(|_| if *m > 0 { a.push(l.c) } else { b.push(l.c) });
                }
                (a, b)
            })
            .collect();
        let most = rows.iter().map(|r| r.0.len()).max()?;
        let model = rows.iter().find(|r| r.0.len() == most)?.clone();
        for r in &mut rows {
            while r.0.len() < most {
                let c = model.0[r.0.len()];
                r.0.push(c);
                r.1.push(c);
            }
            r.0.sort_unstable();
            r.1.sort_unstable();
        }
        let below = rows[0].1.len();
        (most + below <= 12 && rows.iter().all(|r| r.1.len() == below)).then_some(())?;
        for j in 0..most {
            let low = rows.iter().map(|r| r.0[j]).min()?;
            let l = Lin { v: g.clone(), c: low };
            for (r, i) in rows.iter().zip(&live) {
                out[*i].num = out[*i].num.mul(&rising(&l, r.0[j] - low)?).ok()?;
            }
            up.push(l);
        }
        for j in 0..below {
            let high = rows.iter().map(|r| r.1[j]).max()?;
            for (r, i) in rows.iter().zip(&live) {
                out[*i].num = out[*i].num.mul(&rising(&Lin { v: g.clone(), c: r.1[j] }, high - r.1[j])?).ok()?;
            }
            down.push(Lin { v: g.clone(), c: high });
        }
    }
    Some((Kernel { up, down, powers }, out))
}

/// 項の和が 0 か
fn vanishes(v: Vec<Piece>) -> Option<bool> {
    let mut rest: Vec<Piece> = v.into_iter().filter(|p| !p.r.num.is_zero()).collect();
    while let Some(first) = rest.first().cloned() {
        let same = |p: &Piece| {
            // 階乗の文字の部分ごとの重なりとべきが同じなら、多項式倍で比べられる
            let shape = |p: &Piece| {
                let mut m: BTreeMap<Vec<i64>, i64> = BTreeMap::new();
                p.gammas.iter().for_each(|(l, k)| *m.entry(l.v.clone()).or_default() += k);
                m.retain(|_, k| *k != 0);
                m
            };
            p.powers == first.powers && shape(p) == shape(&first)
        };
        let (now, later): (Vec<Piece>, Vec<Piece>) = rest.into_iter().partition(same);
        let (_, r) = common(&now.iter().collect::<Vec<_>>())?;
        let mut total = Frac::constant(DIM, Rat::ZERO);
        for x in &r {
            total = total.add(x).ok()?;
        }
        if !total.num.is_zero() {
            return Some(false);
        }
        rest = later;
    }
    Some(true)
}

/// 同次の連立 1 次方程式の解のうち、最後の文字が 0 でないもの（分母を払った多項式）
fn kernel_vector(mut m: Vec<Vec<MPoly>>, n: usize) -> Option<Vec<MPoly>> {
    let clean = |row: &mut Vec<MPoly>| -> Option<()> {
        let g = row.iter().filter(|p| !p.is_zero()).fold(MPoly::zero(DIM), |g, p| gcd(&g, p));
        if !g.is_zero() && g.as_constant().is_none() {
            for p in row.iter_mut().filter(|p| !p.is_zero()) {
                *p = quotient(p, &g)?;
            }
        }
        (row.iter().map(MPoly::len).sum::<usize>() < 4000).then_some(())
    };
    let mut pivots: Vec<(usize, usize)> = Vec::new();
    let mut top = 0;
    for col in 0..n - 1 {
        let Some(at) = (top..m.len()).filter(|i| !m[*i][col].is_zero()).min_by_key(|i| m[*i][col].len()) else { continue };
        m.swap(top, at);
        clean(&mut m[top])?;
        let head = m[top].clone();
        for (i, row) in m.iter_mut().enumerate() {
            if i == top || row[col].is_zero() {
                continue;
            }
            let f = row[col].clone();
            for (a, b) in row.iter_mut().zip(&head) {
                *a = a.mul(&head[col]).ok()?.sub(&b.mul(&f).ok()?).ok()?;
            }
            clean(row)?;
        }
        pivots.push((top, col));
        top += 1;
    }
    // 残りの行に最後の文字だけの式があれば、0 しかない
    if m[top..].iter().any(|row| !row[n - 1].is_zero()) {
        return None;
    }
    let mut last = MPoly::one(DIM);
    for (row, col) in &pivots {
        let g = gcd(&last, &m[*row][*col]);
        last = last.mul(&quotient(&m[*row][*col], &g)?).ok()?;
    }
    let mut out = vec![MPoly::zero(DIM); n];
    for (row, col) in &pivots {
        out[*col] = m[*row][n - 1].mul(&quotient(&last, &m[*row][*col])?).ok()?.neg();
    }
    out[n - 1] = last;
    clean(&mut out)?;
    Some(out)
}

/// 確かめるのに使った条件
pub(crate) struct Proof {
    /// 番号の条件からは言えなかった、正であること
    pub needs: Vec<Formula>,
}

struct Sum {
    f: Vec<Piece>,
    k: usize,
    lo: Lin,
    hi: Lin,
    g: Vec<Piece>,
}

/// 係数 D が、番号 `n` が `start` 以上のどの段でも 0 にならないか（主張の範囲より手前の段も通る）。そのために正でなければならない式を返す
fn unbroken(d: &MPoly, n: usize, start: &Lin) -> Option<Vec<Lin>> {
    let mut later = start.clone();
    later.v[n] += 1;
    // t = n − start ≥ 0 の多項式
    let p = compose(d, n, &later.poly())?;
    if p.deg_in(n) == 0 {
        return Some(Vec::new());
    }
    // 番号 n の無い因数は、主張の値で確かめる
    let content = parts(&p, n).iter().filter(|c| !c.is_zero()).fold(MPoly::zero(DIM), |g, c| gcd(&g, c));
    let h = quotient(&p, &content)?;
    let zero = Rat::ZERO;
    let start_term = h.t.get(&vec![0u32; DIM]).filter(|c| **c != zero);
    if let Some(first) = start_term {
        if h.t.values().all(|c| (*c > zero) == (*first > zero)) {
            // ほかの文字も 0 以上なら、足すだけなので 0 にならない（整数なので v > −1）
            return Some((0..DIM).filter(|i| *i != n && h.deg_in(*i) > 0).map(|i| { let mut l = Lin::number(1); l.v[i] = 1; l }).collect());
        }
    }
    // 1 文字なら、根の大きさの限りまで 1 つずつ
    ((0..DIM).all(|i| i == n || h.deg_in(i) == 0)).then_some(())?;
    let c: Vec<Rat> = parts(&h, n).iter().map(|c| c.as_constant()).collect::<Option<_>>()?;
    let top = c.last()?.clone();
    let size = |r: &Rat| if *r < zero { &zero - r } else { r.clone() };
    let bound = c.iter().map(|x| size(&(x / &top))).max()? + rat(1);
    (bound < rat(10_000)).then_some(())?;
    let mut t = 0i64;
    while rat(t) <= bound {
        let at = c.iter().rev().fold(zero.clone(), |s, x| &(&s * &rat(t)) + x);
        (at != zero).then_some(())?;
        t += 1;
    }
    Some(Vec::new())
}

/// 初めの番号の次に、1 つずつ確かめる番号の数
const EARLY: i64 = 3;

/// 番号 `n` の漸化式で示す。使った条件（正・0 でない）を返す
fn climb(s: &Sum, n: usize) -> Option<(Vec<Lin>, Vec<MPoly>)> {
    let (rise, fall) = (s.hi.v[n], s.lo.v[n]);
    let slope = rise - fall;
    ((0..=6).contains(&rise) && (0..=6).contains(&fall) && slope > 0).then_some(())?;
    let next = {
        let mut l = Lin::number(1);
        l.v[n] = 1;
        l
    };
    let shifted: Vec<Piece> = s.f.iter().map(|p| p.put(n, &next)).collect::<Option<_>>()?;
    let all: Vec<&Piece> = shifted.iter().chain(&s.f).collect();
    let (e, r) = common(&all)?;
    let total = |v: &[Frac]| v.iter().try_fold(Frac::constant(DIM, Rat::ZERO), |a, b| a.add(b).ok());
    let (a, b) = (total(&r[..shifted.len()])?, total(&r[shifted.len()..])?);
    // 分母は、番号の無い文字だけ（番号の分母は階乗にしてある）
    let (a, b) = (a.num.mul(&b.den).ok()?, b.num.mul(&a.den).ok()?);

    // E(k+1)/E(k) = q(k)/w(k)、r(k) = w(k−1)
    let (mut q, mut w) = (MPoly::one(DIM), MPoly::one(DIM));
    for (l, top) in e.up.iter().map(|l| (l, true)).chain(e.down.iter().map(|l| (l, false))) {
        let c = l.v[s.k];
        let p = rising(&if c > 0 { l.clone() } else { l.plus_number(c) }, c.abs())?;
        if (c > 0) == top { q = q.mul(&p).ok()? } else { w = w.mul(&p).ok()? }
    }
    for (base, v) in &e.powers {
        let p = base_of(base).pow(u32::try_from(v[s.k].abs()).ok()?).ok()?;
        if v[s.k] > 0 { q = q.mul(&p).ok()? } else { w = w.mul(&p).ok()? }
    }
    let mut here = Lin::number(0);
    here.v[s.k] = 1;
    let back = compose(&w, s.k, &here.plus_number(-1).poly())?;
    let kv = MPoly::var(DIM, s.k);
    let up = here.plus_number(1).poly();

    // q X(k+1) − r X(k) − D a + C b = 0
    // T(k) = r(k) X(k) E(k) で X が多項式に無ければ、T(k) = X(k) E(k) と置き直す（q と r のずれた共通因子があるとき。Σ C(2k,k) C(2n−2k,n−k)）
    let (mut x, mut c, mut d) = (None, None, None);
    let mut head = back.clone();
    for (degree, plain) in (0..=DEGREE).map(|k| (k, false)).chain((0..=DEGREE).map(|k| (k, true))) {
        let mut columns: Vec<MPoly> = Vec::new();
        for j in 0..=degree as u32 {
            columns.push(q.mul(&up.pow(j).ok()?).ok()?.sub(&(if plain { &w } else { &back }).mul(&kv.pow(j).ok()?).ok()?).ok()?);
        }
        columns.push(if plain { b.mul(&w).ok()? } else { b.clone() });
        columns.push(if plain { a.mul(&w).ok()?.neg() } else { a.neg() });
        let high = columns.iter().map(|p| p.deg_in(s.k)).max()? as usize;
        let table: Vec<Vec<MPoly>> = columns.iter().map(|p| parts(p, s.k)).collect();
        let rows = (0..=high).map(|i| table.iter().map(|c| c.get(i).cloned().unwrap_or_else(|| MPoly::zero(DIM))).collect()).collect();
        let Some(v) = kernel_vector(rows, columns.len()) else { continue };
        // 確かめ: 多項式として 0
        let sum = v.iter().zip(&columns).try_fold(MPoly::zero(DIM), |s, (a, b)| s.add(&a.mul(b).ok()?).ok())?;
        if !sum.is_zero() || v.iter().any(|p| p.deg_in(s.k) > 0) {
            return None;
        }
        let mut poly = MPoly::zero(DIM);
        for (j, p) in v[..=degree].iter().enumerate() {
            poly = poly.add(&p.mul(&kv.pow(j as u32).ok()?).ok()?).ok()?;
        }
        if plain {
            head = MPoly::one(DIM);
        }
        (x, c, d) = (Some(poly), Some(v[degree + 1].clone()), Some(v[degree + 2].clone()));
        break;
    }
    let (x, c, d) = (x?, c?, d?);

    let mut t = Piece::of(Frac::of(head.mul(&x).ok()?));
    e.up.iter().for_each(|l| *t.gammas.entry(l.clone()).or_default() += 1);
    e.down.iter().for_each(|l| *t.gammas.entry(l.clone()).or_default() -= 1);
    t.gammas.retain(|_, m| *m != 0);
    t.powers = e.powers.clone();
    let scaled = |p: &Piece, m: &MPoly, sign: i64| -> Option<Piece> {
        let mut p = p.clone();
        p.r = p.r.mul(&Frac::of(m.scale(&rat(sign)))).ok()?;
        Some(p)
    };
    // 分子の階乗の中が正かを確かめる所
    let mut positive: Vec<Lin> = Vec::new();
    let mut at = |p: &Piece, var: usize, l: &Lin| -> Option<Piece> {
        let out = p.put(var, l)?;
        positive.extend(p.gammas.iter().filter(|(_, m)| **m > 0).map(|(g, _)| g.put(var, l)));
        Some(out)
    };
    let one = MPoly::one(DIM);
    // D g(n+1) − C g(n) − [T(h+1) − T(l) + D(増えた項) − D(減った項)] = 0。D・C には分母を払った倍が入っている
    let mut gap = Vec::new();
    for p in &s.g {
        gap.push(scaled(&at(p, n, &next)?, &d, 1)?);
        gap.push(scaled(p, &c, -1)?);
    }
    // a・b に掛けた分母のぶん、T は D f(n+1) − C f(n) の（分母の積）倍
    let den = {
        let (l, r) = r.split_at(shifted.len());
        total(l)?.den.mul(&total(r)?.den).ok()?
    };
    gap = gap.iter().map(|p| scaled(p, &den, 1)).collect::<Option<_>>()?;
    match at(&t, s.k, &s.hi.plus_number(1)) {
        Some(p) => gap.push(scaled(&p, &one, -1)?),
        // T(h+1) に値が無い（$\Gamma(2(n-k)+1)$ の $k=n+1$）。k ≤ h−1 だけをたたみ込んで T(h) とし、k = h の項はそのまま足す
        None => {
            gap.push(scaled(&at(&t, s.k, &s.hi)?, &one, -1)?);
            let (up, down) = (d.mul(&den).ok()?, c.mul(&den).ok()?);
            for p in &shifted {
                gap.push(scaled(&at(p, s.k, &s.hi)?, &up, -1)?);
            }
            for p in &s.f {
                gap.push(scaled(&at(p, s.k, &s.hi)?, &down, 1)?);
            }
        }
    }
    gap.push(at(&t, s.k, &s.lo)?);
    let whole = d.mul(&den).ok()?;
    for p in &shifted {
        for i in 1..=rise {
            gap.push(scaled(&at(p, s.k, &s.hi.plus_number(i))?, &whole, -1)?);
        }
        for i in 0..fall {
            gap.push(scaled(&at(p, s.k, &s.lo.plus_number(i))?, &whole, 1)?);
        }
        at(p, s.k, &s.lo)?;
    }
    for p in &s.f {
        at(p, s.k, &s.lo)?;
        at(p, s.k, &s.hi)?;
    }
    if !vanishes(gap)? {
        return None;
    }
    // D = 0 なら C f(n) そのものがたたみ込めて、C ≠ 0 の番号では、初めの番号なしに S(n) = g(n)（Σ(−1)^k C(n,k) = 0）
    if d.is_zero() {
        positive.extend(s.g.iter().flat_map(|p| p.gammas.iter().filter(|(_, m)| **m > 0).map(|(l, _)| l.clone())));
        positive.retain(|l| !l.is_number() || l.c <= 0);
        positive.sort();
        positive.dedup();
        return Some((positive, vec![c.mul(&den).ok()?]));
    }
    // 初めの番号: h − l が 0 以上になる、いちばん小さい n
    let width = s.hi.plus(&s.lo, -1);
    let mut start = Lin::number((-width.c).div_euclid(slope) + i64::from((-width.c).rem_euclid(slope) != 0));
    for (i, v) in width.v.iter().enumerate().filter(|(i, _)| *i != n) {
        (v % slope == 0).then_some(())?;
        start.v[i] = -v / slope;
    }
    let count = width.put(n, &start);
    (count.is_number() && count.c < slope).then_some(())?;
    // 番号 start + j で S(n) = g(n) か（項を 1 つずつ書いて）
    let mut told = |j: i64| -> Option<bool> {
        let here = start.plus_number(j);
        let (lo, mut first) = (s.lo.put(n, &here), Vec::new());
        for p in &s.f {
            let p = p.put(n, &here)?;
            for i in 0..=count.c + slope * j {
                first.push(at(&p, s.k, &lo.plus_number(i))?);
            }
        }
        for p in &s.g {
            first.push(scaled(&at(p, n, &here)?, &one, -1)?);
        }
        vanishes(first)
    };
    let mut nonzero = vec![whole.clone()];
    let based = told(0)?;
    // 初めのほうの段で D = 0 なら（Σ k C(n,k) = n 2^(n−1) の n = 0 → 1）、そこまでの番号は 1 つずつ確かめて、その次からつなぐ
    let mut linked = unbroken(&whole, n, &start);
    if based && linked.is_none() {
        for j in 1..=EARLY {
            if !told(j).unwrap_or(false) {
                break;
            }
            linked = unbroken(&whole, n, &start.plus_number(j));
            if linked.is_some() {
                break;
            }
        }
    }
    if let Some(also) = linked.filter(|_| based) {
        positive.extend(also);
    } else {
        // C = 0 なら f(n+1) だけでたたみ込める。段はつながらず、D(n−1) ≠ 0 の番号（初めの番号のほか）で S(n) = g(n)
        c.is_zero().then_some(())?;
        let mut before = Lin::number(-1);
        before.v[n] = 1;
        let mut from = start.clone();
        from.v[n] -= 1;
        nonzero = vec![compose(&whole, n, &before.poly())?, from.poly()];
    }
    // 段の階乗の中も、初めの番号から正
    let early: Vec<Lin> = positive.iter().filter(|l| l.v[n] > 0).map(|l| l.put(n, &start)).collect();
    positive.extend(early);
    positive.extend(s.g.iter().flat_map(|p| p.gammas.iter().filter(|(_, m)| **m > 0).map(|(l, _)| l.clone())));
    positive.retain(|l| !l.is_number() || l.c <= 0);
    positive.sort();
    positive.dedup();
    Some((positive, nonzero))
}

fn poly_expr(p: &MPoly, names: &[Term]) -> Option<Expr> {
    let name = |i: usize| if let Term::Sym(n) = &names[i] { Some(Expr::Var(n.clone())) } else { None };
    let bin = |op, a, b| Expr::Bin(op, Box::new(a), Box::new(b));
    let whole = |c: Int| i64::try_from(&c).ok().filter(|c| c.abs() < 1 << 50).map(|c| Expr::Num(c as f64));
    let mut out: Option<Expr> = None;
    for (e, c) in p.t.iter().rev() {
        let mut t = whole(c.numerator().clone())?;
        let below = whole(Int::from(c.denominator().clone()))?;
        if below != Expr::Num(1.0) {
            t = bin(BinOp::Div, t, below);
        }
        for (i, k) in e.iter().enumerate().filter(|(_, k)| **k > 0) {
            let f = if *k == 1 { name(i)? } else { bin(BinOp::Pow, name(i)?, Expr::Num(f64::from(*k))) };
            t = if t == Expr::Num(1.0) { f } else { bin(BinOp::Mul, t, f) };
        }
        out = Some(match out {
            Some(o) => bin(BinOp::Add, o, t),
            None => t,
        });
    }
    Some(out.unwrap_or(Expr::Num(0.0)))
}

/// 式の中の、端が番号の和を 1 つだけ探す
pub(super) fn only_sum(e: &Expr, whole: &[String]) -> Option<Expr> {
    let found = RefCell::new(Vec::new());
    e.rewrite(&|x| {
        if let Expr::Binder { op, args, .. } = x {
            if op == "sum" && args.len() == 2 && args.iter().any(|a| whole.iter().any(|n| a.uses_var(n))) {
                found.borrow_mut().push(x.clone());
                return Some(x.clone());
            }
        }
        None
    });
    let mut v = found.into_inner();
    v.dedup();
    (v.len() == 1).then(|| v.remove(0))
}

/// 和の無い等式 $\binom{n+1}k=\binom nk+\binom n{k-1}$・$(n+2)C_{n+1}=(4n+2)C_n$ が、番号（`whole`）のどの値でも成り立つと示せるか。
/// 階乗を $\Gamma$ で書き、$\frac1{\Gamma(z)}=\frac z{\Gamma(z+1)}$（どの $z$ でも正しい）と $\Gamma(z+1)=z\Gamma(z)$（$z>0$）で共通の階乗にそろえると、
/// 残りは多項式の恒等式。分子の $\Gamma$ の中が正かは `sure` に問う
pub(crate) fn same(a: &Expr, b: &Expr, free: &[String], whole: &[String], sure: &dyn Fn(Formula) -> bool, params: &Params) -> bool {
    let tried = || -> Option<bool> {
        let gap = Expr::Bin(BinOp::Sub, Box::new(a.clone()), Box::new(b.clone()));
        let hit = std::cell::Cell::new(false);
        gap.rewrite(&|x| {
            hit.set(hit.get() || matches!(x, Expr::Call(Func::NCr | Func::Gamma, v) if v.iter().any(|e| whole.iter().any(|n| e.uses_var(n)))));
            None
        });
        hit.get().then_some(())?;
        let defs = crate::expand::current_defs();
        let t = crate::exact::with_work_limit(crate::exact::DEFAULT_WORK / 5, || {
            crate::exact::convert::Converter::new(&defs, params).with_letters(free, whole, &gap).ok().filter(|t| !t.has_division_by_zero())
        })
        .0?;
        let reader = Reader { whole, names: RefCell::default() };
        for n in whole {
            reader.index(&Term::Sym(n.clone()))?;
        }
        let pieces = gathered(reader.read(&t)?)?;
        if pieces.iter().any(|p| p.r.den.as_constant().is_none()) || vanishes(pieces.clone()) != Some(true) {
            return None;
        }
        let names = reader.names.borrow();
        let above = |l: &Lin, least: f64| -> Option<bool> {
            Some(l.is_number() && l.c as f64 >= least || sure(Formula::Chain(Chain { exprs: vec![poly_expr(&l.poly(), &names)?, Expr::Num(least)], rels: vec![Rel::Ge], pos: vec![0; 2] })))
        };
        for p in &pieces {
            for (l, m) in &p.gammas {
                // 1/(k + 1) を Γ(k + 1)/Γ(k + 2) と書いたものも、k + 1 > 0 で正しい
                if *m > 0 && !above(l, 1.0)? {
                    return None;
                }
            }
            // べきの底は 0 でない数で、指数は 0 以上でなくてよい
            if p.powers.keys().any(|b| base_of(b).as_constant().is_none()) {
                return None;
            }
        }
        Some(true)
    };
    tried() == Some(true)
}

/// $a=b$ が、番号（`whole`）と実数のどの値でも成り立つと示せるか。
/// `sure` は、番号についての文が、いま見ている範囲のどこでも成り立つか。`ordered` なら、和の下の端 ≦ 上の端であることも確かめる
pub(crate) fn proved(a: &Expr, b: &Expr, free: &[String], whole: &[String], ordered: bool, sure: &dyn Fn(Formula) -> bool, params: &Params) -> Option<Proof> {
    let gap = Expr::Bin(BinOp::Sub, Box::new(a.clone()), Box::new(b.clone()));
    let sum = only_sum(&gap, whole)?;
    let Expr::Binder { var, args, body, .. } = &sum else { return None };
    if free.contains(var) || only_sum(body, &[whole, std::slice::from_ref(var)].concat()).is_some() {
        return None;
    }
    let hole = "s′".to_string();
    let rest = gap.rewrite(&|x| (*x == sum).then(|| Expr::Var(hole.clone())));
    let all: Vec<String> = free.iter().cloned().chain([var.clone(), hole.clone()]).collect();
    let ints: Vec<String> = whole.iter().cloned().chain([var.clone()]).collect();
    let defs = crate::expand::current_defs();
    let terms = crate::exact::with_work_limit(crate::exact::DEFAULT_WORK / 5, || {
        let mut c = crate::exact::convert::Converter::new(&defs, params);
        let mut term = |e: &Expr| c.with_letters(&all, &ints, e).ok().filter(|t| !t.has_division_by_zero());
        Some((term(body)?, term(&args[0])?, term(&args[1])?, term(&rest)?))
    })
    .0;
    let (f, lo, hi, rest) = terms?;
    let (m, c) = linear_in(&crate::exact::commands::expand(&rest), &hole)?;
    let reader = Reader { whole: &ints, names: RefCell::default() };
    let k = reader.index(&Term::Sym(var.clone()))?;
    for n in whole {
        reader.index(&Term::Sym(n.clone()))?;
    }
    let (f, m, c) = (gathered(reader.read(&f)?)?, gathered(reader.read(&m)?)?, gathered(reader.read(&minus(Term::zero(), c))?)?);
    // 和の倍は、1 つの積だけ（割れるように）
    let [m] = m.as_slice() else { return None };
    let g = spread(&c, &[m.raised(-1)?])?;
    let s = Sum { f, k, lo: reader.lin(&lo)?, hi: reader.lin(&hi)?, g };
    let (positive, nonzero) = (1..=whole.len()).find_map(|n| climb(&s, n))?;

    let names = reader.names.borrow();
    let chain = |a: Expr, rel, b: Expr| Formula::Chain(Chain { exprs: vec![a, b], rels: vec![rel], pos: vec![0; 2] });
    let order = chain(args[0].clone(), Rel::Le, args[1].clone());
    if ordered && !sure(order.clone()) {
        return None;
    }
    let sure = |need: Formula| sure(Formula::Implies(Box::new(order.clone()), Box::new(need)));
    // どの値でも、と言うときは、実数の文字の分母が 0 にならず、0 になりうる底の指数が 0 以上のとき（$0^0=1$）だけ
    if ordered {
        let zero = |p: &MPoly| -> Option<Formula> { Some(chain(poly_expr(p, &names)?, Rel::Eq, Expr::Num(0.0))) };
        // 実数の文字だけの分母が 0 になる所（$nx(1+x)^{n-1}$ の x = −1）は、両辺が続いていれば、まわりの値の極限で等しい
        let reals: Vec<&String> = free.iter().filter(|v| !whole.contains(v)).collect();
        let joined = std::cell::OnceCell::new();
        let continues = |den: &MPoly| {
            (1..=whole.len()).all(|i| den.deg_in(i) == 0) && *joined.get_or_init(|| [a, b].iter().all(|e| continuous(e, &reals, &mut Vec::new(), &sure)))
        };
        for p in s.f.iter().chain(&s.g) {
            if p.r.den.as_constant().is_none() && !continues(&p.r.den) && !sure(Formula::Not(Box::new(zero(&p.r.den)?))) {
                return None;
            }
            for (b, v) in p.powers.iter().filter(|(b, _)| base_of(b).as_constant().is_none()) {
                let e = Lin { v: v.clone(), c: 0 };
                let up = [&s.lo, &s.hi].iter().all(|l| poly_expr(&e.put(s.k, l).poly(), &names).is_some_and(|e| sure(chain(e, Rel::Ge, Expr::Num(0.0)))));
                if !up && !sure(Formula::Not(Box::new(zero(&base_of(b))?))) {
                    return None;
                }
            }
        }
    }
    let mut needs = Vec::new();
    // 階乗の中が正の範囲で
    let mut inside = Vec::new();
    for l in positive {
        let need = chain(poly_expr(&l.poly(), &names)?, Rel::Gt, Expr::Num(0.0));
        if !sure(need.clone()) {
            needs.push(need.clone());
        }
        inside.push(need);
    }
    // 番号の無い文字だけの因数は、0 になる所が薄い（両辺は続いているので、そこでも等しい）
    let numbers: Vec<usize> = (1..=whole.len()).collect();
    for p in nonzero {
        let free_part = (0..DIM).filter(|i| !numbers.contains(i) && p.deg_in(*i) > 0).try_fold(p.clone(), |q, x| {
            let g = parts(&q, x).iter().filter(|c| !c.is_zero()).fold(MPoly::zero(DIM), |g, c| gcd(&g, c));
            // p = g·h。h にも番号があれば、0 になる番号があるかもしれない
            let h = quotient(&q, &g)?;
            numbers.iter().all(|i| h.deg_in(*i) == 0).then_some(g)
        })?;
        // 消去で掛かった大きい数の倍は、0 になるかに関係しない
        let free_part = primitive(free_part, true);
        if free_part.as_constant().is_none() && !sure(Formula::Implies(Box::new(Formula::And(inside.clone())), Box::new(Formula::Not(Box::new(chain(poly_expr(&free_part, &names)?, Rel::Eq, Expr::Num(0.0))))))) {
            return None;
        }
    }
    Some(Proof { needs })
}

/// 実数の文字 `reals` について、どこでも続いている式か（四則・指数が 0 以上の累乗・指数関数と三角関数と、その有限の和）。`sums` は、外側の和の番号と端
fn continuous(e: &Expr, reals: &[&String], sums: &mut Vec<(String, Expr, Expr)>, sure: &dyn Fn(Formula) -> bool) -> bool {
    if !reals.iter().any(|v| e.uses_var(v)) {
        return true;
    }
    match e {
        Expr::Var(_) => true,
        Expr::Neg(a) => continuous(a, reals, sums, sure),
        Expr::Bin(BinOp::Add | BinOp::Sub | BinOp::Mul, a, b) => continuous(a, reals, sums, sure) && continuous(b, reals, sums, sure),
        Expr::Bin(BinOp::Div, a, b) => !reals.iter().any(|v| b.uses_var(v)) && continuous(a, reals, sums, sure),
        Expr::Bin(BinOp::Pow, a, k) => {
            if reals.iter().any(|v| k.uses_var(v)) || !continuous(a, reals, sums, sure) {
                return false;
            }
            let need = Formula::Chain(Chain { exprs: vec![(**k).clone(), Expr::Num(0.0)], rels: vec![Rel::Ge], pos: vec![0; 2] });
            sure(sums.iter().rev().fold(need, |f, (v, lo, hi)| {
                let ends = SetE::Interval { lo: lo.clone(), hi: hi.clone(), lo_open: false, hi_open: false };
                Formula::Quant { exists: false, var: v.clone(), range: Some(Box::new(SetE::Inter(Box::new(SetE::Numbers('ℤ')), Box::new(ends)))), body: Box::new(f) }
            }))
        }
        Expr::Call(Func::Exp | Func::Sin | Func::Cos, v) => v.iter().all(|e| continuous(e, reals, sums, sure)),
        Expr::Binder { op, var, args, body } if op == "sum" && args.len() == 2 && args[1].infinity_sign().is_none() => {
            if args.iter().any(|e| reals.iter().any(|v| e.uses_var(v))) || reals.contains(&var) {
                return false;
            }
            sums.push((var.clone(), args[0].clone(), args[1].clone()));
            let all = continuous(body, reals, sums, sure);
            sums.pop();
            all
        }
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 主張の範囲より手前で係数が 0 になる漸化式は、つながった段と見ない
    #[test]
    fn a_chain_with_a_missing_step() {
        let n = |c: i64| {
            let mut l = Lin::number(c);
            l.v[1] = 1;
            l.poly()
        };
        let from = |c: i64| unbroken(&n(-3), 1, &Lin::number(c)).is_some();
        assert!(!from(0) && !from(3) && from(4));
        assert!(unbroken(&n(2), 1, &Lin::number(0)).is_some_and(|v| v.is_empty()));
        // (n−1)(n+2) は 1 で切れる。n²+1 は切れない
        let p = n(-1).mul(&n(2)).unwrap();
        assert!(unbroken(&p, 1, &Lin::number(0)).is_none() && unbroken(&p, 1, &Lin::number(2)).is_some());
        assert!(unbroken(&n(0).mul(&n(0)).unwrap().add(&MPoly::one(DIM)).unwrap(), 1, &Lin::number(0)).is_some());
        // ほかの文字の混ざる n + m + 1 は、m ≥ 0 のときだけ
        let mut m = Lin::number(1);
        (m.v[1], m.v[2]) = (1, 1);
        assert_eq!(unbroken(&m.poly(), 1, &Lin::number(0)).map(|v| v.len()), Some(1));
        m.v[2] = -1;
        assert!(unbroken(&m.poly(), 1, &Lin::number(0)).is_none());
    }
}
