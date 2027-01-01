//! 文字どうしの整除の文を、式の計算で示す: $\forall a,b,c\in\mathbb Z\ (a\mid b\land b\mid c\Rightarrow a\mid c)$。
//!
//! 仮定 $d\mid n$ を、新しい整数 $k$ で $n=dk$ と置き、係数が $\pm1$ の文字について解いて代入する。結論 $d\mid n$ は、代入の後の $n$ が
//! 整数係数の多項式として $d$（単項式）で割り切れれば真。$d=0$ のときも $n=0$ になるので、$0\mid0$ の約束と合う。
//! 合同式 $a\equiv b\pmod n$（$n$ は自然数の文字）は $n\mid a-b$ と同じに扱う。使わない仮定は捨ててよい（弱い仮定から示せている）。偽は言わない（反例を探すのは、ほかの道の仕事）
//!
//! 公約数の等式 $\gcd(a,b)=\gcd(b,a\bmod b)$ は、新しい文字 $d$ が左の数を全部割り切れば右の数も全部割り切ること（と、その逆）で示す。
//! $a\bmod b$ は $a-bt$ と置く。互いに素 $\gcd(a,b)=1$ の仮定からは、$a\mid bc\Rightarrow a\mid c$ と $a\mid c,b\mid c\Rightarrow ab\mid c$ を使う

use fieldnum::trees::CollectTree as _;
use super::Params;
use crate::functions::Func;
use crate::parser::{BinOp, Chain, Expr, Formula, Rel, SetE};
use std::collections::BTreeMap;

/// 整数係数の多項式: 文字の指数の並びから係数へ。0 の項は持たない
#[derive(Clone, PartialEq, Default)]
struct Poly(BTreeMap<Vec<u32>, i128>);

/// 文字の数（仮定で足す分も）の上限と、項の数の上限（代入で膨らんだらあきらめる）
const LETTERS: usize = 14;
/// 余り $a\bmod b=a-bt$ の t の番号（∃ の文字は最後の番号）
const QUOTIENT: usize = LETTERS - 2;
const TERMS: usize = 400;

impl Poly {
    fn number(v: i128) -> Poly {
        let mut p = Poly::default();
        p.put(vec![0; LETTERS], v);
        p
    }

    fn letter(at: usize) -> Poly {
        let mut e = vec![0; LETTERS];
        e[at] = 1;
        Poly(BTreeMap::from([(e, 1)]))
    }

    fn put(&mut self, e: Vec<u32>, v: i128) -> Option<()> {
        let sum = self.0.get(&e).copied().unwrap_or(0).checked_add(v)?;
        if sum == 0 {
            self.0.remove(&e);
        } else {
            self.0.insert(e, sum);
        }
        (self.0.len() <= TERMS).then_some(())
    }

    fn plus(&self, q: &Poly, sign: i128) -> Option<Poly> {
        let mut out = self.clone();
        for (e, v) in &q.0 {
            out.put(e.clone(), v.checked_mul(sign)?)?;
        }
        Some(out)
    }

    fn times(&self, q: &Poly) -> Option<Poly> {
        let mut out = Poly::default();
        for (a, u) in &self.0 {
            for (b, v) in &q.0 {
                out.put(a.iter().zip(b).map(|(x, y)| x + y).collect(), u.checked_mul(*v)?)?;
            }
        }
        Some(out)
    }

    fn power(&self, n: u32) -> Option<Poly> {
        (0..n).try_fold(Poly::number(1), |p, _| p.times(self))
    }

    fn has(&self, at: usize) -> bool {
        self.0.keys().any(|e| e[at] > 0)
    }

    /// 文字 `at` に `by` を入れる
    fn with(&self, at: usize, by: &Poly) -> Option<Poly> {
        let mut out = Poly::default();
        for (e, v) in &self.0 {
            let mut rest = e.clone();
            let n = std::mem::take(&mut rest[at]);
            out = out.plus(&Poly(BTreeMap::from([(rest, *v)])).times(&by.power(n)?)?, 1)?;
        }
        Some(out)
    }

    /// 単項式 `d` で、整数係数のまま割り切れるか
    fn divided(&self, d: &Poly) -> bool {
        if self.0.is_empty() {
            return true;
        }
        let mut one = d.0.iter();
        let (Some((e, c)), None) = (one.next(), one.next()) else { return false };
        self.0.iter().all(|(f, v)| v % c == 0 && f.iter().zip(e).all(|(x, y)| x >= y))
    }
}

struct Page {
    /// t で置いた余り（1 種類だけ）
    remainder: std::cell::RefCell<Option<(Expr, Expr)>>,
    letters: Vec<String>,
    /// 0 以上の整数だけを動く文字か
    natural: Vec<bool>,
}

/// 仮定・結論に使う文
#[derive(Clone)]
enum Fact {
    Divides(Poly, Poly),
    Zero(Poly),
    /// $|p|=|q|$
    Size(Poly, Poly),
    /// 左の数の全体と右の数の全体の、最大公約数が等しい
    Common(Vec<Poly>, Vec<Poly>),
}

/// 真と示せたか
pub(super) fn decide(f: &Formula, params: &Params) -> bool {
    let (mut page, mut at) = (Page { remainder: Default::default(), letters: Vec::new(), natural: Vec::new() }, f);
    while let Formula::Quant { exists: false, var, range, body } = at {
        let natural = match range.as_deref() {
            Some(SetE::Numbers('ℕ')) => true,
            Some(SetE::Numbers('ℤ')) => false,
            _ => return false,
        };
        if page.letters.contains(var) || params.contains_key(var) {
            return false;
        }
        page.letters.push(var.clone());
        page.natural.push(natural);
        at = body;
    }
    !page.letters.is_empty() && page.letters.len() <= 6 && page.proved(&[], at)
}

impl Page {
    fn proved(&self, known: &[&Formula], goal: &Formula) -> bool {
        let given = |a: &Formula, b: &Formula| {
            let mut all: Vec<&Formula> = known.to_vec();
            all.push(a);
            self.proved(&all, b)
        };
        match goal {
            Formula::Implies(a, b) => given(a, b),
            Formula::Iff(a, b) => given(a, b) && given(b, a),
            f => match self.each(f).or_else(|| Some(vec![self.fact(f)?])) {
                Some(goals) => {
                    let mut facts = Vec::new();
                    known.iter().for_each(|f| self.gather(f, &mut facts));
                    coprime(&mut facts);
                    goals.iter().all(|goal| self.follows(&facts, goal, self.letters.len()))
                }
                None => matches!(f, Formula::And(v) if v.iter().all(|g| self.proved(known, g))),
            },
        }
    }

    /// 仮定の「かつ」を分けて、使える文だけを集める
    fn gather(&self, f: &Formula, out: &mut Vec<Fact>) {
        if let Some(all) = self.each(f) {
            out.extend(all);
            return;
        }
        match (self.fact(f), f) {
            (Some(Fact::Common(l, r)), _) => {
                // gcd(a, b) = d なら d | a、d | b
                for (one, all) in [(&l, &r), (&r, &l)] {
                    if let [d] = one.as_slice() {
                        out.extend(all.iter().map(|n| Fact::Divides(d.clone(), n.clone())));
                    }
                }
                out.push(Fact::Common(l, r));
            }
            (Some(fact), _) => out.push(fact),
            (None, Formula::And(v)) => v.iter().for_each(|f| self.gather(f, out)),
            _ => {}
        }
    }

    /// $d\mid\gcd(a,b)$ は $d\mid a$ と $d\mid b$
    fn each(&self, f: &Formula) -> Option<Vec<Fact>> {
        let (d, n) = divides(f).filter(|(_, n)| gcd(n))?;
        let d = self.poly(d, None)?;
        Some(self.common(n)?.into_iter().map(|n| Fact::Divides(d.clone(), n)).collect())
    }

    fn fact(&self, f: &Formula) -> Option<Fact> {
        // 自然数の法の合同式 $a\equiv b\pmod n$
        let congruent = || {
            let (m, z) = equal(f)?;
            let Expr::Call(Func::Mod, v) = m else { return None };
            let [n, Expr::Var(d)] = v.as_slice() else { return None };
            let at = self.letters.iter().position(|l| l == d)?;
            (self.natural[at] && *z == Expr::Num(0.0)).then_some((&v[1], n))
        };
        if let Some((d, n)) = divides(f).or_else(congruent) {
            return Some(Fact::Divides(self.poly(d, None)?, self.poly(n, None)?));
        }
        match f {
            // ∃k∈ℤ n = d k
            Formula::Quant { exists: true, var, range: Some(range), body } if **range == SetE::Numbers('ℤ') && !self.letters.contains(var) => {
                let (a, b) = equal(body)?;
                let (at, all) = (LETTERS - 1, self.poly(a, Some(var))?.plus(&self.poly(b, Some(var))?, -1)?);
                let (mut d, mut n) = (Poly::default(), Poly::default());
                for (e, v) in all.0 {
                    let mut e = e;
                    match std::mem::take(&mut e[at]) {
                        0 => n.put(e, v)?,
                        1 => d.put(e, v)?,
                        _ => return None,
                    }
                }
                Some(Fact::Divides(d, n))
            }
            Formula::Chain(_) => {
                let (a, b) = equal(f)?;
                if let (Some(l), Some(r)) = (self.common(a), self.common(b)) {
                    if gcd(a) || gcd(b) {
                        return Some(Fact::Common(l, r));
                    }
                }
                if let (Expr::Call(Func::Abs, u), Expr::Call(Func::Abs, v)) = (a, b) {
                    return Some(Fact::Size(self.poly(u.first()?, None)?, self.poly(v.first()?, None)?));
                }
                Some(Fact::Zero(self.poly(a, None)?.plus(&self.poly(b, None)?, -1)?))
            }
            // a = b ∨ a = −b
            Formula::Or(v) => {
                let [x, y] = v.as_slice() else { return None };
                let ((a, b), (c, d)) = (equal(x)?, equal(y)?);
                let p = |e: &Expr| self.poly(e, None);
                let (a, b, c, d) = (p(a)?, p(b)?, p(c)?, p(d)?);
                (a == c && b.plus(&d, 1)?.0.is_empty()).then_some(Fact::Size(a, b))
            }
            _ => None,
        }
    }

    /// 最大公約数の中身。$k\gcd(a,b)$（k は 0 以上）は $ka,kb$。gcd の無い 0 以上の数 n は n だけ
    fn common(&self, e: &Expr) -> Option<Vec<Poly>> {
        match e {
            Expr::Call(Func::Gcd, v) => Some(v.iter().map(|x| if gcd(x) { self.common(x) } else { Some(vec![self.poly(x, None)?]) }).collect::<Option<Vec<_>>>()?.concat()),
            Expr::Bin(BinOp::Mul, a, b) if gcd(a) || gcd(b) => {
                let (k, all) = (self.common(if gcd(a) { b } else { a })?, self.common(if gcd(a) { a } else { b })?);
                let [k] = k.as_slice() else { return None };
                all.iter().map(|p| k.times(p)).collect()
            }
            _ => {
                let p = self.poly(e, None)?;
                let positive = p.0.iter().all(|(e, c)| *c > 0 && e.iter().enumerate().all(|(k, n)| n % 2 == 0 || self.natural.get(k) == Some(&true)));
                positive.then(|| vec![p])
            }
        }
    }

    /// 決まった文字だけの、整数係数の多項式
    fn poly(&self, e: &Expr, extra: Option<&str>) -> Option<Poly> {
        let go = |e: &Expr| self.poly(e, extra);
        match e {
            Expr::Num(v) if v.fract() == 0.0 && v.abs() < 1e15 => Some(Poly::number(*v as i128)),
            Expr::Var(n) if extra == Some(n) => Some(Poly::letter(LETTERS - 1)),
            Expr::Var(n) => self.letters.iter().position(|l| l == n).map(Poly::letter),
            Expr::Neg(a) => Poly::default().plus(&go(a)?, -1),
            // a mod b = a − bt（b は 1 以上）
            Expr::Call(Func::Mod, v) if v.len() == 2 => {
                let fine = matches!(&v[1], Expr::Var(b) if self.letters.iter().position(|l| l == b).is_some_and(|k| self.natural[k])) || matches!(&v[1], Expr::Num(b) if *b >= 1.0);
                let mut kept = self.remainder.borrow_mut();
                let same = kept.get_or_insert_with(|| (v[0].clone(), v[1].clone()));
                if !fine || same.0 != v[0] || same.1 != v[1] {
                    return None;
                }
                drop(kept);
                go(&v[0])?.plus(&go(&v[1])?.times(&Poly::letter(QUOTIENT))?, -1)
            }
            Expr::Bin(BinOp::Add, a, b) => go(a)?.plus(&go(b)?, 1),
            Expr::Bin(BinOp::Sub, a, b) => go(a)?.plus(&go(b)?, -1),
            Expr::Bin(BinOp::Mul, a, b) => go(a)?.times(&go(b)?),
            Expr::Bin(BinOp::Pow, a, n) => match &**n {
                Expr::Num(n) if n.fract() == 0.0 && (0.0..=12.0).contains(n) => go(a)?.power(*n as u32),
                _ => None,
            },
            _ => None,
        }
    }

    /// 仮定 `facts` から結論が出るか。`next` は次に使う新しい文字の番号
    fn follows(&self, facts: &[Fact], goal: &Fact, next: usize) -> bool {
        let done = match goal {
            Fact::Divides(d, n) => n.divided(d) || spanned(n, d, &facts.iter().filter_map(|f| matches!(f, Fact::Divides(e, _) if e == d).then(|| if let Fact::Divides(_, m) = f { m } else { d })).collect::<Vec<_>>(), 2),
            Fact::Zero(p) => p.0.is_empty() || self.mutual(facts, p),
            Fact::Size(p, q) => both(facts, p, q),
            Fact::Common(l, r) => {
                let d = Poly::letter(next);
                let to = |l: &[Poly], r: &[Poly]| {
                    let mut all = facts.to_vec();
                    all.extend(l.iter().map(|n| Fact::Divides(d.clone(), n.clone())));
                    r.iter().all(|n| self.follows(&all, &Fact::Divides(d.clone(), n.clone()), next + 1))
                };
                return next + 3 < LETTERS && (apart(facts, l, r) || to(l, r) && to(r, l));
            }
        };
        if done || next + 3 >= LETTERS {
            return done;
        }
        // 仮定を 1 つ選び、係数が ±1 の文字について解いて、残りと結論に入れる
        for (k, fact) in facts.iter().enumerate() {
            let whole = match fact {
                Fact::Divides(d, n) => d.times(&Poly::letter(next)).and_then(|m| n.plus(&m, -1)),
                Fact::Zero(p) => Some(p.clone()),
                Fact::Size(..) | Fact::Common(..) => None,
            };
            let Some(whole) = whole else { continue };
            for at in 0..self.letters.len() {
                let mut alone = vec![0; LETTERS];
                alone[at] = 1;
                let Some(c) = whole.0.get(&alone).copied().filter(|c| c.abs() == 1) else { continue };
                let mut rest = whole.clone();
                rest.0.remove(&alone);
                if rest.has(at) {
                    continue;
                }
                let put = |p: &Poly| p.with(at, &Poly::default().plus(&rest, -c)?);
                let change = |f: &Fact| {
                    Some(match f {
                        Fact::Divides(d, n) => Fact::Divides(put(d)?, put(n)?),
                        Fact::Zero(p) => Fact::Zero(put(p)?),
                        Fact::Size(p, q) => Fact::Size(put(p)?, put(q)?),
                        Fact::Common(l, r) => Fact::Common(l.iter().map(put).collect::<Option<_>>()?, r.iter().map(put).collect::<Option<_>>()?),
                    })
                };
                let left: Vec<Fact> = facts.iter().enumerate().filter(|(j, _)| *j != k).filter_map(|(_, f)| change(f)).collect();
                if change(goal).is_some_and(|goal| self.follows(&left, &goal, next + 1)) {
                    return true;
                }
            }
        }
        false
    }

    /// $a\mid b$ と $b\mid a$ があり、どちらも 0 以上の文字なら $a=b$
    fn mutual(&self, facts: &[Fact], p: &Poly) -> bool {
        (0..self.letters.len()).any(|a| {
            (0..self.letters.len()).any(|b| {
                let (x, y) = (Poly::letter(a), Poly::letter(b));
                a != b && self.natural[a] && self.natural[b] && x.plus(&y, -1).as_ref() == Some(p) && both(facts, &x, &y)
            })
        })
    }
}

/// 最大公約数のある式か
fn gcd(e: &Expr) -> bool {
    match e {
        Expr::Call(Func::Gcd, _) => true,
        Expr::Bin(BinOp::Mul, a, b) => gcd(a) || gcd(b),
        _ => false,
    }
}

/// n が、d で割り切れる項と、d で割り切れると分かっている数 `known`（の倍数）の和と差か
fn spanned(n: &Poly, d: &Poly, known: &[&Poly], depth: usize) -> bool {
    let one = |e: &Vec<u32>, v: &i128| Poly(BTreeMap::from([(e.clone(), *v)]));
    let rest = Poly(n.0.iter().filter(|(e, v)| !one(e, v).divided(d)).map(|(e, v)| (e.clone(), *v)).collect_tree());
    rest.0.is_empty()
        || known.iter().any(|m| !m.0.is_empty() && rest.divided(m))
        || depth > 0 && known.iter().any(|m| [1, -1].iter().any(|s| rest.plus(m, *s).is_some_and(|p| spanned(&p, d, known, depth - 1))))
}

/// 単項式（係数 1）に出る文字
fn inside(p: &Poly) -> Option<Vec<usize>> {
    let mut all = p.0.iter();
    let (Some((e, 1)), None) = (all.next(), all.next()) else { return None };
    Some((0..LETTERS).filter(|k| e[*k] > 0).collect())
}

/// 互いに素という仮定の、文字の組
fn pairs(facts: &[Fact]) -> Vec<(usize, usize)> {
    let one = Poly::number(1);
    let mut out = Vec::new();
    for f in facts {
        let Fact::Common(l, r) = f else { continue };
        for (v, w) in [(l, r), (r, l)] {
            if let ([p, q], [u]) = (v.as_slice(), w.as_slice()) {
                if let (true, Some(a), Some(b)) = (*u == one, inside(p), inside(q)) {
                    out.extend(a.iter().flat_map(|x| b.iter().flat_map(move |y| [(*x, *y), (*y, *x)])));
                }
            }
        }
    }
    out
}

/// $\gcd(P,Q)=1$: 単項式 P・Q のどの文字の組も互いに素
fn apart(facts: &[Fact], l: &[Poly], r: &[Poly]) -> bool {
    let (one, known) = (Poly::number(1), pairs(facts));
    [(l, r), (r, l)].iter().any(|(v, w)| match (v, w) {
        ([p, q], [u]) if *u == one => inside(p).zip(inside(q)).is_some_and(|(a, b)| a.iter().all(|x| b.iter().all(|y| known.contains(&(*x, *y))))),
        _ => false,
    })
}

/// 互いに素の仮定から出る整除を足す: $a\mid bc\Rightarrow a\mid c$、$a\mid c,\ b\mid c\Rightarrow ab\mid c$
fn coprime(facts: &mut Vec<Fact>) {
    let known = pairs(facts);
    for _ in 0..3 {
        let mut more = Vec::new();
        for (a, b) in &known {
            let (x, y) = (Poly::letter(*a), Poly::letter(*b));
            for f in facts.iter() {
                let Fact::Divides(d, n) = f else { continue };
                if *d != x || n.0.is_empty() {
                    continue;
                }
                if n.0.keys().all(|e| e[*b] > 0) {
                    let less = n.0.iter().map(|(e, v)| {
                        let mut e = e.clone();
                        e[*b] -= 1;
                        (e, *v)
                    });
                    more.push((x.clone(), Poly(less.collect_tree())));
                }
                if a < b && facts.iter().any(|g| matches!(g, Fact::Divides(e, m) if *e == y && m == n)) {
                    more.extend(x.times(&y).map(|xy| (xy, n.clone())));
                }
            }
        }
        let count = facts.len();
        for (d, n) in more {
            if !facts.iter().any(|f| matches!(f, Fact::Divides(e, m) if *e == d && *m == n)) {
                facts.push(Fact::Divides(d, n));
            }
        }
        if facts.len() == count || count > 24 {
            return;
        }
    }
}

/// 互いに割り切るという仮定が両方あるか
fn both(facts: &[Fact], p: &Poly, q: &Poly) -> bool {
    let has = |a: &Poly, b: &Poly| facts.iter().any(|f| matches!(f, Fact::Divides(d, n) if d == a && n == b));
    has(p, q) && has(q, p)
}

fn equal(f: &Formula) -> Option<(&Expr, &Expr)> {
    let Formula::Chain(Chain { exprs, rels, .. }) = f else { return None };
    match (exprs.as_slice(), rels.as_slice()) {
        ([a, b], [Rel::Eq]) => Some((a, b)),
        _ => None,
    }
}

/// 構文が作った「d が n を割り切る」の形（`parser.rs` の `divides`）から、(d, n)
fn divides(f: &Formula) -> Option<(&Expr, &Expr)> {
    fn residue(f: &Formula) -> Option<(&Expr, &Expr)> {
        let (m, z) = equal(f)?;
        match m {
            Expr::Call(Func::Mod, v) if v.len() == 2 && *z == Expr::Num(0.0) => Some((&v[1], &v[0])),
            _ => None,
        }
    }
    match f {
        // 数の余りの条件（0 でない数で割る）
        Formula::Chain(_) => residue(f).filter(|(d, _)| matches!(d, Expr::Num(c) if *c != 0.0)),
        Formula::And(v) => match v.as_slice() {
            [m, Formula::Chain(c)] => residue(m).filter(|(d, _)| matches!(d, Expr::Num(_)) && c.rels == [Rel::Le] && c.exprs == [Expr::Num(1.0), (*d).clone()]),
            _ => None,
        },
        // d ≠ 0 で割り切れるか、d = n = 0
        Formula::Or(v) => match v.as_slice() {
            [Formula::And(a), Formula::And(b)] => {
                let ([m, Formula::Ne(e, z)], [x, y]) = (a.as_slice(), b.as_slice()) else { return None };
                let (d, n) = residue(m)?;
                let nothing = |f: &Formula, e: &Expr| matches!(f, Formula::Not(g) if matches!(&**g, Formula::Ne(a, z) if a == e && *z == Expr::Num(0.0)));
                (e == d && *z == Expr::Num(0.0) && nothing(x, d) && nothing(y, n)).then_some((d, n))
            }
            _ => None,
        },
        _ => None,
    }
}
