//! 根号の数の体 $\mathbb Q(\alpha_1,\dots,\alpha_k)$ と環 $\mathbb Z[\alpha_1,\dots,\alpha_k]$ の、厳密な計算。
//!
//! 数は $\sum q_r\,r$・$\sum q_r\,ir$（$q_r$ は有理数、$r=\prod p^{e_p}$ は素数の分数乗 $0\le e_p<1$ の積）で持つ。指数の組が違う正の実数の根号 $r$ は
//! 有理数の上で 1 次独立（ベシコヴィッチ）で、実部と虚部も別なので、係数を比べれば、等しいか・体に入るかがちょうど決まる。
//! $\sqrt{2+\sqrt2}$ のように外れない入れ子・$\pi$ などは表せない（None。呼ぶ側は「決められない」と答える）

use fieldnum::trees::CollectTree as _;
use super::num::{factor_int, Int, Rat};
use super::term::Term;
use super::Budget;
use std::collections::BTreeMap;

/// 根号 1 つ: 虚数単位を掛けるか・素数と指数（0 より大きく 1 より小さい分数 `n/d`）
pub(crate) type Key = (bool, Vec<(Int, u32, u32)>);

#[derive(Debug, Clone, PartialEq, Default)]
pub(crate) struct Rad(BTreeMap<Key, Rat>);

/// 扱う次元の上限
const DIMENSION: usize = 64;
/// 根号の次数の上限
const ROOT: u32 = 24;

fn gcd(a: u32, b: u32) -> u32 {
    if b == 0 { a } else { gcd(b, a % b) }
}

impl Rad {
    pub fn rational(q: Rat) -> Rad {
        Rad([((false, Vec::new()), q)].into_iter().filter(|x| !x.1.is_zero()).collect_tree())
    }

    pub fn i() -> Rad {
        Rad([((true, Vec::new()), Rat::ONE)].into_iter().collect_tree())
    }

    /// 根号 1 つ（係数 1）
    pub fn root_of(k: &Key) -> Rad {
        Rad([(k.clone(), Rat::ONE)].into_iter().collect_tree())
    }

    pub fn is_zero(&self) -> bool {
        self.0.is_empty()
    }

    pub fn as_rational(&self) -> Option<Rat> {
        match self.0.iter().next() {
            None => Some(Rat::ZERO),
            Some((k, q)) if self.0.len() == 1 && *k == Key::default() => Some(q.clone()),
            _ => None,
        }
    }

    pub fn real(&self) -> bool {
        self.0.keys().all(|k| !k.0)
    }

    /// 項の並び: 虚数単位を掛けるか・根号（素数と指数 n/d の並び）・係数
    pub fn parts(&self) -> impl Iterator<Item = (bool, &[(Int, u32, u32)], &Rat)> {
        self.0.iter().map(|((i, e), q)| (*i, e.as_slice(), q))
    }

    /// 複素共役
    pub fn conj(&self) -> Rad {
        Rad(self.0.iter().map(|(k, q)| (k.clone(), if k.0 { -q.clone() } else { q.clone() })).collect_tree())
    }

    /// 平方根 1 つ（$q$・$q\sqrt n$ と、$\sqrt{17+12\sqrt2}=3+2\sqrt2$ のように外れる入れ子。負の数は i を掛ける）。表せなければ None
    pub fn sqrt(&self) -> Option<Rad> {
        let Some((k, q)) = self.0.iter().next() else { return Some(Rad::default()) };
        if let (2, Some(a)) = (self.0.len(), self.0.get(&Key::default()).filter(|a| **a > Rat::ZERO && self.real())) {
            // a + b, b² が有理数で、a² − b² = d²: √((a + d)/2) ± √((a − d)/2)
            let b = self.add(&Rad::rational(-a.clone()));
            let d = Rad::rational(a * a).add(&b.mul(&b).scale(&-Rat::ONE)).as_rational().filter(|d| *d >= Rat::ZERO)?;
            let d = Rad::rational(d).sqrt()?.as_rational()?;
            let half = |x: Rat| Rad::rational(x / Rat::from(2)).sqrt();
            let (p, m) = (half(a + &d)?, half(a - &d)?);
            let minus = b.0.values().any(|q| *q < Rat::ZERO);
            return Some(p.add(&m.scale(&if minus { -Rat::ONE } else { Rat::ONE })));
        }
        if self.0.len() > 1 || k.0 {
            return None;
        }
        if *q < Rat::ZERO { Some(self.scale(&-Rat::ONE).root(1, 2)?.mul(&Rad::i())) } else { self.root(1, 2) }
    }

    fn put(&mut self, k: Key, q: Rat) {
        let e = self.0.entry(k.clone()).or_insert(Rat::ZERO);
        *e += q;
        if e.is_zero() {
            self.0.remove(&k);
        }
    }

    pub fn add(&self, o: &Rad) -> Rad {
        let mut out = self.clone();
        o.0.iter().for_each(|(k, q)| out.put(k.clone(), q.clone()));
        out
    }

    pub fn scale(&self, q: &Rat) -> Rad {
        Rad(if q.is_zero() { BTreeMap::new() } else { self.0.iter().map(|(k, v)| (k.clone(), v * q)).collect_tree() })
    }

    pub fn mul(&self, o: &Rad) -> Rad {
        let mut out = Rad::default();
        for ((ia, a), qa) in &self.0 {
            for ((ib, b), qb) in &o.0 {
                let mut q = qa * qb;
                if *ia && *ib {
                    q = -q;
                }
                let mut e: BTreeMap<Int, (u32, u32)> = a.iter().map(|(p, n, d)| (p.clone(), (*n, *d))).collect_tree();
                for (p, n, d) in b {
                    let (m, c) = e.get(p).copied().unwrap_or((0, 1));
                    let (top, under) = (m * d + n * c, c * d);
                    let g = gcd(top, under);
                    let (top, under) = (top / g, under / g);
                    if top >= under {
                        q *= Rat::from(p.clone());
                    }
                    match top % under {
                        0 => e.remove(p),
                        r => e.insert(p.clone(), (r, under)),
                    };
                }
                out.put((ia != ib, e.into_iter().map(|(p, (n, d))| (p, n, d)).collect()), q);
            }
        }
        out
    }

    /// 逆数: 冪 $1,x,x^2,\dots$ の間の 1 次の関係 $\sum c_kx^k=0$（$c_0\ne0$）から $-\frac1{c_0}\sum c_kx^{k-1}$
    pub fn inverse(&self) -> Option<Rad> {
        if self.is_zero() {
            return None;
        }
        if let (1, Some(((false, _), _))) = (self.0.len(), self.0.iter().next()) {
            if let Some(q) = self.as_rational() {
                return Some(Rad::rational(Rat::ONE / q));
            }
        }
        // (冪の組合せの、いちばん下の冪で割ったもの, その値)
        let mut rows: Vec<(Rad, Vec<Rat>)> = Vec::new();
        let mut power = Rad::rational(Rat::ONE);
        let mut powers = vec![power.clone()];
        for n in 0..=DIMENSION {
            let (mut v, mut c) = (power.clone(), vec![Rat::ZERO; n + 1]);
            c[n] = Rat::ONE;
            for (r, d) in &rows {
                let (k, top) = r.0.iter().next()?;
                if let Some(x) = v.0.get(k).cloned() {
                    let q = -(x / top);
                    v = v.add(&r.scale(&q));
                    d.iter().enumerate().for_each(|(j, e)| c[j] += e * &q);
                }
            }
            if v.is_zero() {
                let low = c.iter().position(|q| !q.is_zero())?;
                let lead = -(Rat::ONE / c[low].clone());
                return Some((low + 1..=n).fold(Rad::default(), |s, k| s.add(&powers[k - low - 1].scale(&(&c[k] * &lead)))));
            }
            rows.push((v, c));
            power = power.mul(self);
            powers.push(power.clone());
        }
        None
    }

    pub fn pow(&self, n: i64) -> Option<Rad> {
        let base = if n < 0 { self.inverse()? } else { self.clone() };
        let n = n.unsigned_abs();
        (n <= 200).then(|| (0..n).fold(Rad::rational(Rat::ONE), |a, _| a.mul(&base)))
    }

    /// 正の項 1 つ $q\prod p^{e}$ の $n/d$ 乗
    fn root(&self, n: i64, d: u32) -> Option<Rad> {
        let ((false, e), q) = self.0.iter().next().filter(|_| self.0.len() == 1)? else { return None };
        if *q <= Rat::ZERO || d > ROOT {
            return None;
        }
        let mut all: Vec<(Int, i64, i64)> = e.iter().map(|(p, a, b)| (p.clone(), i64::from(*a), i64::from(*b))).collect();
        let budget = Budget::new(200_000);
        for (v, sign) in [(q.numerator().clone(), 1), (Int::from(q.denominator().clone()), -1)] {
            let (f, None) = factor_int(&v, &budget).ok()? else { return None };
            all.extend(f.into_iter().map(|(p, k)| (p, sign * i64::from(k), 1)));
        }
        let mut out = Rad::rational(Rat::ONE);
        for (p, a, b) in all {
            let (top, under) = (a.checked_mul(n)?, b * i64::from(d));
            if under > i64::from(ROOT * ROOT) {
                return None;
            }
            let whole = top.div_euclid(under);
            let rest = top.rem_euclid(under);
            if whole.abs() > 400 {
                return None;
            }
            let mut one = Rad::rational(Rat::from(p.clone())).pow(whole)?;
            if rest > 0 {
                let g = gcd(rest as u32, under as u32);
                one = one.mul(&Rad([((false, vec![(p, rest as u32 / g, under as u32 / g)]), Rat::ONE)].into_iter().collect_tree()));
            }
            out = out.mul(&one);
        }
        Some(out)
    }

    /// 実数の厳密値から。表せなければ None
    pub fn of_term(t: &Term) -> Option<Rad> {
        Some(match t {
            Term::Num(q) => Rad::rational(q.clone()),
            Term::Add(v) => v.iter().try_fold(Rad::default(), |a, t| Some(a.add(&Rad::of_term(t)?)))?,
            Term::Mul(v) => v.iter().try_fold(Rad::rational(Rat::ONE), |a, t| Some(a.mul(&Rad::of_term(t)?)))?,
            Term::Pow(b, e) => {
                let e = e.as_rat()?;
                let (n, d) = (i64::try_from(e.numerator()).ok()?, u32::try_from(e.denominator()).ok()?);
                let own = super::algebraic::denest_sqrt(b).filter(|_| d == 2 && n == 1).and_then(|t| Rad::of_term(&t));
                match own {
                    Some(r) => r,
                    None => {
                        let b = Rad::of_term(b)?;
                        if d == 1 { b.pow(n)? } else { b.root(n, d)? }
                    }
                }
            }
            _ => return None,
        })
    }

    /// 実部と虚部の厳密値から
    pub fn of_pair(z: &(Term, Term)) -> Option<Rad> {
        Some(Rad::of_term(&z.0)?.add(&Rad::i().mul(&Rad::of_term(&z.1)?)))
    }

    /// 根号（虚数単位が付くか・素数と指数）と係数の並び
    pub fn keyed_parts(&self) -> impl Iterator<Item = (&Key, &Rat)> {
        self.0.iter()
    }

    /// 計算エンジンの式の文に
    pub fn engine(&self) -> String {
        let one = |((i, e), q): (&Key, &Rat)| {
            let mut parts: Vec<String> = Vec::new();
            if *q != Rat::ONE {
                parts.push(if *q.denominator() == super::num::Nat::ONE { format!("({})", q.numerator()) } else { format!("(({})/({}))", q.numerator(), q.denominator()) });
            }
            let whole = e.iter().filter(|p| p.2 == 2).fold(Int::ONE, |a, p| a * &p.0);
            if whole != Int::ONE {
                parts.push(format!("sqrt({whole})"));
            }
            parts.extend(e.iter().filter(|p| p.2 != 2).map(|(p, n, d)| format!("({p})^(({n})/({d}))")));
            if *i {
                parts.push("i".into());
            }
            if parts.is_empty() { "1".into() } else { parts.join("*") }
        };
        if self.0.is_empty() { "0".into() } else { self.0.iter().map(one).collect::<Vec<_>>().join("+") }
    }

    /// 式の文に（`1+2√3`。注に書く）
    pub fn shown(&self) -> String {
        let mut out = String::new();
        for ((i, e), q) in &self.0 {
            let minus = *q < Rat::ZERO;
            let q = if minus { -q.clone() } else { q.clone() };
            let mut body = String::new();
            // 指数の分母が同じものは、1 つの根号に
            let mut by: BTreeMap<u32, Int> = BTreeMap::new();
            for (p, n, d) in e {
                let r = by.entry(*d).or_insert(Int::ONE);
                (0..*n).for_each(|_| *r *= p);
            }
            for (d, r) in by {
                body += &match d {
                    2 => format!("√{r}"),
                    3 => format!("∛{r}"),
                    4 => format!("∜{r}"),
                    d => format!("{r}^(1/{d})"),
                };
            }
            if *i {
                body = format!("i{body}");
            }
            let q = if body.is_empty() || q != Rat::ONE { q.to_string() } else { String::new() };
            let q = if q.contains('/') && !body.is_empty() { format!("({q})") } else { q };
            out += match (out.is_empty(), minus) {
                (true, true) => "−",
                (true, false) => "",
                (false, true) => " − ",
                (false, false) => " + ",
            };
            out += &(q + &body);
        }
        if out.is_empty() { "0".into() } else { out }
    }
}

/// `x` を、1 次独立な `basis` の有理数の係数の和に。`basis` が独立でなければ None、入らなければ `Some(None)`
pub(crate) fn coordinates(x: &Rad, basis: &[Rad]) -> Option<Option<Vec<Rat>>> {
    let mut rows: Vec<(Rad, Vec<Rat>)> = Vec::new();
    let reduce = |rows: &[(Rad, Vec<Rat>)], x: &Rad, mut c: Vec<Rat>| {
        let mut v = x.clone();
        for (r, d) in rows {
            let Some((k, top)) = r.0.iter().next() else { continue };
            if let Some(y) = v.0.get(k).cloned() {
                let q = -(y / top);
                v = v.add(&r.scale(&q));
                d.iter().enumerate().for_each(|(j, e)| c[j] += e * &q);
            }
        }
        (v, c)
    };
    for (k, b) in basis.iter().enumerate() {
        let mut c = vec![Rat::ZERO; basis.len()];
        c[k] = Rat::ONE;
        let (v, c) = reduce(&rows, b, c);
        if v.is_zero() {
            return None;
        }
        rows.push((v, c));
    }
    let (v, c) = reduce(&rows, x, vec![Rat::ZERO; basis.len()]);
    Some(v.is_zero().then(|| c.into_iter().map(|q| -q).collect()))
}

/// 有理数の上の部分空間（掃き出した行）
#[derive(Default)]
struct Span(Vec<Rad>);

impl Span {
    fn reduce(&self, x: &Rad) -> Rad {
        self.0.iter().fold(x.clone(), |x, r| {
            let Some((k, top)) = r.0.iter().next() else { return x };
            match x.0.get(k) {
                Some(v) => {
                    let q = -(v / top);
                    x.add(&r.scale(&q))
                }
                None => x,
            }
        })
    }

    fn insert(&mut self, x: &Rad) -> bool {
        let r = self.reduce(x);
        let new = !r.is_zero();
        if new {
            self.0.push(r);
        }
        new
    }
}

/// 体 $\mathbb Q(\alpha_1,\dots,\alpha_k)$
pub(crate) struct Field {
    /// ℚ の上の基底（1 と、生成元の積）
    pub basis: Vec<Rad>,
    span: Span,
}

impl Field {
    /// 次元が大きすぎれば None
    pub fn new(gens: &[Rad]) -> Option<Field> {
        let one = Rad::rational(Rat::ONE);
        let mut f = Field { basis: vec![one.clone()], span: Span::default() };
        f.span.insert(&one);
        let mut k = 0;
        while k < f.basis.len() {
            for g in gens {
                let x = f.basis[k].mul(g);
                if f.span.insert(&x) {
                    f.basis.push(x);
                }
                if f.basis.len() > DIMENSION {
                    return None;
                }
            }
            k += 1;
        }
        Some(f)
    }

    pub fn has(&self, x: &Rad) -> bool {
        self.span.reduce(x).is_zero()
    }

    pub fn degree(&self) -> usize {
        self.basis.len()
    }
}

/// 環 $\mathbb Z[\alpha_1,\dots,\alpha_k]$: ℤ の上の基底（階段の形）と、逆数を取ってよい整数
pub(crate) struct Ring {
    rows: Vec<Rad>,
    over: Int,
}

impl Ring {
    /// 有理数でない生成元が整数の元でなく、有限個の基底で書けないときは None
    pub fn new(gens: &[Rad]) -> Option<Ring> {
        let mut r = Ring { rows: Vec::new(), over: Int::ONE };
        let mut others = Vec::new();
        for g in gens {
            match g.as_rational() {
                Some(q) => r.over *= Int::from(q.denominator().clone()),
                None => others.push(g.clone()),
            }
        }
        r.insert(Rad::rational(Rat::ONE));
        let mut todo = vec![Rad::rational(Rat::ONE)];
        for _ in 0..400 {
            let Some(x) = todo.pop() else { return Some(r) };
            for g in &others {
                let y = x.mul(g);
                if !r.within(&y) {
                    r.insert(y.clone());
                    todo.insert(0, y);
                }
            }
            if r.rows.len() > DIMENSION {
                return None;
            }
        }
        None
    }

    /// 先頭の鍵ごとに 1 行ずつの形を保って、行を 1 つ足す（先頭の係数は互除法）
    fn insert(&mut self, mut x: Rad) {
        while let Some(k) = x.0.keys().next().cloned() {
            let Some(at) = self.rows.iter().position(|r| r.0.keys().next() == Some(&k)) else {
                self.rows.push(x);
                self.rows.sort_by(|a, b| a.0.keys().next().cmp(&b.0.keys().next()));
                return;
            };
            loop {
                let q = (&x.0[&k] / &self.rows[at].0[&k]).floor();
                x = x.add(&self.rows[at].scale(&-Rat::from(q)));
                if !x.0.contains_key(&k) {
                    break;
                }
                std::mem::swap(&mut x, &mut self.rows[at]);
            }
        }
    }

    fn within(&self, x: &Rad) -> bool {
        let mut x = x.clone();
        for r in &self.rows {
            let Some((k, top)) = r.0.iter().next() else { continue };
            if let Some(v) = x.0.get(k) {
                let q = v / top;
                if *q.denominator() != super::num::Nat::ONE {
                    return false;
                }
                x = x.add(&r.scale(&-q));
            }
        }
        x.is_zero()
    }

    /// ℤ の上の基底（分数を添加した環には無い）
    pub fn module(self) -> Option<Vec<Rad>> {
        (self.over == Int::ONE).then_some(self.rows)
    }

    pub fn has(&self, x: &Rad) -> bool {
        let (mut x, over) = (x.clone(), Rat::from(self.over.clone()));
        for _ in 0..if self.over == Int::ONE { 1 } else { 200 } {
            if self.within(&x) {
                return true;
            }
            x = x.scale(&over);
        }
        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn root(p: i64, n: i64, d: u32) -> Rad {
        Rad::rational(Rat::from(Int::from(p))).root(n, d).unwrap()
    }

    fn q(n: i64, d: u64) -> Rad {
        Rad::rational(Rat::from_parts(Int::from(n), super::super::num::Nat::from(d)))
    }

    #[test]
    fn products_and_inverses() {
        assert_eq!(root(2, 1, 2).mul(&root(2, 1, 2)), q(2, 1));
        assert_eq!(root(2, 1, 3).mul(&root(4, 1, 3)), q(2, 1));
        assert_eq!(root(12, 1, 2), root(3, 1, 2).scale(&Rat::from(Int::from(2))));
        for x in [q(1, 1).add(&root(2, 1, 2)), q(1, 1).add(&root(2, 1, 3)), Rad::i().add(&root(5, 1, 2)), root(2, 1, 2).add(&root(3, 1, 2)).add(&root(5, 1, 3))] {
            assert_eq!(x.mul(&x.inverse().unwrap()), q(1, 1), "{}", x.shown());
        }
        assert_eq!(q(-1, 2).add(&root(3, 1, 2)).shown(), "−1/2 + √3");
    }

    #[test]
    fn fields_have_their_degrees() {
        let sum = root(2, 1, 2).add(&root(3, 1, 2));
        for (g, n) in [(vec![root(2, 1, 2)], 2), (vec![sum.clone()], 4), (vec![root(2, 1, 3)], 3), (vec![root(2, 1, 2), root(2, 1, 3)], 6), (vec![Rad::i(), root(2, 1, 4)], 8), (vec![q(1, 2)], 1)] {
            assert_eq!(Field::new(&g).unwrap().degree(), n);
        }
        let f = Field::new(&[sum]).unwrap();
        assert!(f.has(&root(6, 1, 2)) && f.has(&root(2, 1, 2)) && !f.has(&root(5, 1, 2)) && !f.has(&Rad::i()));
    }

    #[test]
    fn rings_keep_whole_coefficients() {
        let r = Ring::new(&[root(2, 1, 3)]).unwrap();
        assert!(r.has(&root(4, 1, 3)) && !r.has(&q(1, 2)) && !r.has(&root(2, 1, 2)));
        // (1+√5)/2 の環には √5 が入り、ℤ[√5] には (1+√5)/2 が入らない
        let golden = q(1, 2).add(&root(5, 1, 2).scale(&Rat::from_parts(Int::ONE, super::super::num::Nat::from(2u8))));
        assert!(Ring::new(&[golden.clone()]).unwrap().has(&root(5, 1, 2)));
        assert!(!Ring::new(&[root(5, 1, 2)]).unwrap().has(&golden));
        // ℤ[1/2]: 分母が 2 の冪
        let half = Ring::new(&[q(1, 2)]).unwrap();
        assert!(half.has(&q(3, 1024)) && !half.has(&q(1, 3)));
        assert!(Ring::new(&[root(2, 1, 2).scale(&Rat::from_parts(Int::ONE, super::super::num::Nat::from(2u8)))]).is_none());
    }
}
