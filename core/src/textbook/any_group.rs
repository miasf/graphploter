//! 決めていない群 $G$ の元の文: $a,b\in G$ の行の下の $(ab)^{-1}=b^{-1}a^{-1}$、$ab=ba$ の下の $(ab)^n=a^nb^n$、
//! $\forall a\in G\ (a^2=e)\Rightarrow\forall a,b\in G\ (ab=ba)$。
//!
//! | 答え | わけ |
//! |---|---|
//! | 真 | 上の行と「ならば」の左の等式から出る規則（[`words`]）で、両辺が同じ語になる。「どの元でも」の等式は、短い語を入れて使う |
//! | 偽 | 小さい群（[`search`]）の元で、条件を全部満たし、この行だけが成り立たないもの。その群と元を反例に書く |
//! | 決められない | どちらも見つからない。読めない条件の行があるときも、偽とは言わない |
//!
//! 番号の文字 $n$ の累乗 $w^n$ は、底の語 $w$ ごとの新しい文字にする（[`Powers`]）。同じ底の累乗どうし・底と交換する文字とは交換し、
//! $xwx^{-1}=w^j$ なら $xw^nx^{-1}=(w^n)^j$。$G$ を決めた行（$G=S_3$）があるときは [`crate::groups`] が読む

mod search;
pub(crate) mod words;

use std::collections::BTreeMap;

use super::{Read, Sheet};
use crate::derivatives::{answer, Answer};
use crate::parser::{parse, parse_formula, BinOp, Constant, Expr, Formula, Rel, SetE};
use words::{free, inverse, Rules, Word};

/// 群の字と読む名前（ほかの名前は、「G は群」の行があるとき）
const NAMES: [&str; 2] = ["G", "Gamma"];
/// 長い語は読まない
const LONG: usize = 60;

/// 番号の文字の多項式（係数は整数）。キーは、番号の文字の並び（$mn$ は `[m, n]`）
pub(crate) type Exponent = BTreeMap<Vec<usize>, i64>;

/// 元の式
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum W {
    Unit,
    /// 元の文字（番号）
    Letter(usize),
    Mul(Vec<W>),
    Pow(Box<W>, Exponent),
}

/// 文
#[derive(Clone, Debug)]
pub(crate) enum S {
    Eq(W, W),
    All(usize, Box<S>),
    Some(usize, Box<S>),
    And(Vec<S>),
    Or(Vec<S>),
    Not(Box<S>),
    Implies(Box<S>, Box<S>),
    Iff(Box<S>, Box<S>),
}

/// 読んだ文字の表
pub(crate) struct Letters {
    group: String,
    /// 元の文字の名前（量化した文字は、量化ごとに別の番号）
    pub names: Vec<String>,
    /// 今の名前の番号
    seen: Vec<(String, usize)>,
    /// 番号の文字と、0 以上だけか
    pub counts: Vec<(String, bool)>,
}

impl Letters {
    fn letter(&mut self, n: &str) -> usize {
        self.names.push(n.to_string());
        self.seen.push((n.to_string(), self.names.len() - 1));
        self.names.len() - 1
    }

    fn of(&self, n: &str) -> Option<usize> {
        self.seen.iter().rev().find(|(m, _)| m == n).map(|(_, k)| *k)
    }

    fn count(&mut self, n: &str) -> Option<usize> {
        if let Some(k) = self.counts.iter().position(|(m, _)| m == n) {
            return Some(k);
        }
        // 番号と読む字
        matches!(n, "k" | "l" | "m" | "n" | "p" | "q" | "r" | "s" | "j").then(|| {
            self.counts.push((n.to_string(), false));
            self.counts.len() - 1
        })
    }

    fn exponent(&mut self, e: &Expr) -> Option<Exponent> {
        let scaled = |a: &Exponent, k: i64| a.iter().map(|(m, c)| (m.clone(), c * k)).collect::<Exponent>();
        let sum = |mut a: Exponent, b: Exponent| {
            for (m, c) in b {
                *a.entry(m).or_insert(0) += c;
            }
            a.retain(|_, c| *c != 0);
            a
        };
        Some(match e {
            Expr::Num(v) if v.fract() == 0.0 && v.abs() < 1000.0 => if *v == 0.0 { Exponent::new() } else { Exponent::from([(vec![], *v as i64)]) },
            Expr::Var(n) if self.of(n).is_none() => Exponent::from([(vec![self.count(n)?], 1)]),
            Expr::Neg(a) => scaled(&self.exponent(a)?, -1),
            Expr::Bin(BinOp::Add, a, b) => sum(self.exponent(a)?, self.exponent(b)?),
            Expr::Bin(BinOp::Sub, a, b) => sum(self.exponent(a)?, scaled(&self.exponent(b)?, -1)),
            Expr::Bin(BinOp::Mul, a, b) => times(&self.exponent(a)?, &self.exponent(b)?),
            _ => return None,
        })
    }

    fn element(&mut self, e: &Expr) -> Option<W> {
        Some(match e {
            Expr::Num(v) if *v == 1.0 => W::Unit,
            Expr::Const(Constant::E) => W::Unit,
            Expr::Var(n) if n.strip_prefix("e_").is_some_and(|g| g == self.group) => W::Unit,
            // 所属を書いていない文字も、ほかの元と掛けていれば元
            Expr::Var(n) => W::Letter(match self.of(n) {
                Some(k) => k,
                None => {
                    let fresh = n.len() == 1 && n.starts_with(|c: char| c.is_ascii_lowercase()) && n != "i" && self.counts.iter().all(|(m, _)| m != n) && !self.names.is_empty();
                    fresh.then_some(())?;
                    // 外側の名前として覚える（内側の量化を抜けても残る）
                    self.names.push(n.clone());
                    self.seen.insert(0, (n.clone(), self.names.len() - 1));
                    self.names.len() - 1
                }
            }),
            Expr::Bin(BinOp::Mul, a, b) => {
                let (a, b) = (self.element(a)?, self.element(b)?);
                W::Mul(vec![a, b])
            }
            Expr::Bin(BinOp::Pow, a, n) => {
                let a = self.element(a)?;
                W::Pow(Box::new(a), self.exponent(n)?)
            }
            // 交換子 [a,b] = aba⁻¹b⁻¹
            Expr::List(v, _) if v.len() == 2 => {
                let (a, b) = (self.element(&v[0])?, self.element(&v[1])?);
                let back = |w: &W| W::Pow(Box::new(w.clone()), Exponent::from([(vec![], -1)]));
                let (x, y) = (back(&a), back(&b));
                W::Mul(vec![a, b, x, y])
            }
            _ => return None,
        })
    }

    fn ours(&self, s: &SetE) -> bool {
        matches!(s, SetE::Named(n) if *n == self.group)
    }

    fn statement(&mut self, f: &Formula) -> Option<S> {
        Some(match f {
            Formula::Chain(c) if c.rels.iter().all(|r| *r == Rel::Eq) => {
                let all: Vec<W> = c.exprs.iter().map(|e| self.element(e)).collect::<Option<_>>()?;
                let mut each: Vec<S> = all.windows(2).map(|w| S::Eq(w[0].clone(), w[1].clone())).collect();
                if each.len() == 1 { each.pop()? } else { S::And(each) }
            }
            Formula::Ne(a, b) => S::Not(Box::new(S::Eq(self.element(a)?, self.element(b)?))),
            Formula::Not(a) => S::Not(Box::new(self.statement(a)?)),
            Formula::And(v) => S::And(v.iter().map(|g| self.statement(g)).collect::<Option<_>>()?),
            Formula::Or(v) => S::Or(v.iter().map(|g| self.statement(g)).collect::<Option<_>>()?),
            Formula::Implies(a, b) => S::Implies(Box::new(self.statement(a)?), Box::new(self.statement(b)?)),
            Formula::Iff(a, b) => S::Iff(Box::new(self.statement(a)?), Box::new(self.statement(b)?)),
            // ∀n∈ℤ は、文字 n のまま
            Formula::Quant { exists: false, var, range: Some(r), body } if matches!(&**r, SetE::Numbers('Z' | 'N' | 'ℤ' | 'ℕ')) && self.of(var).is_none() && self.counts.iter().all(|(n, _)| n != var) => {
                self.counts.push((var.clone(), matches!(&**r, SetE::Numbers('N' | 'ℕ'))));
                self.statement(body)?
            }
            Formula::Quant { exists, var, range: Some(r), body } if self.ours(r) => {
                let k = self.letter(var);
                let body = self.statement(body);
                self.seen.pop();
                let body = Box::new(body?);
                match *body {
                    // ∀a∈G (a² = e) ⇒ ∀a,b∈G … の ∀ は、ならばの左だけに掛かる（右は、その a を使っていない）
                    S::Implies(a, b) if !uses(&b, k) && uses(&a, k) => S::Implies(Box::new(if *exists { S::Some(k, a) } else { S::All(k, a) }), b),
                    body if *exists => S::Some(k, Box::new(body)),
                    body => S::All(k, Box::new(body)),
                }
            }
            _ => return None,
        })
    }
}

fn times(a: &Exponent, b: &Exponent) -> Exponent {
    let mut out = Exponent::new();
    for (m, c) in a {
        for (n, d) in b {
            let mut k: Vec<usize> = m.iter().chain(n).copied().collect();
            k.sort_unstable();
            *out.entry(k).or_insert(0) += c * d;
        }
    }
    out.retain(|_, c| *c != 0);
    out
}

/// 番号の文字の累乗 $w^{mn}$ に付けた新しい文字
struct Powers<'a> {
    /// 元の文字の数
    letters: usize,
    /// 番号の無い等式だけの規則
    plain: &'a Rules,
    made: Vec<(Word, Vec<usize>)>,
}

impl Powers<'_> {
    fn base(&self, k: i32) -> (Word, Exponent) {
        let at = k.unsigned_abs() as usize;
        let sign = i64::from(k.signum());
        match at.checked_sub(self.letters + 1) {
            None => (vec![at as i32], Exponent::from([(vec![], sign)])),
            Some(j) => (self.made[j].0.clone(), Exponent::from([(self.made[j].1.clone(), sign)])),
        }
    }

    /// $w^P$（$w$ は元の文字だけの語）
    fn emit(&mut self, w: &[i32], p: &Exponent) -> Option<Word> {
        let mut out = Word::new();
        for (m, c) in p {
            let one: Word = if m.is_empty() {
                w.to_vec()
            } else {
                let k = self.made.iter().position(|(b, n)| b == w && n == m).unwrap_or_else(|| {
                    self.made.push((w.to_vec(), m.clone()));
                    self.made.len() - 1
                });
                vec![(self.letters + 1 + k) as i32]
            };
            let one = if *c < 0 { inverse(&one) } else { one };
            if one.len() * c.unsigned_abs() as usize + out.len() > LONG {
                return None;
            }
            (0..c.unsigned_abs()).for_each(|_| out.extend(&one));
        }
        Some(out)
    }

    fn power(&mut self, w: &[i32], p: &Exponent) -> Option<Word> {
        let whole = p.keys().all(|m| m.is_empty());
        let w = free(w);
        if whole {
            return self.emit(&w, p).map(|w| free(&w));
        }
        let w = if w.iter().all(|k| k.unsigned_abs() as usize <= self.letters) { self.plain.normal(&w) } else { w };
        if w.is_empty() {
            return Some(w);
        }
        // w = u c u⁻¹
        let cut = (0..w.len() / 2).take_while(|k| w[*k] == -w[w.len() - 1 - k] && 2 * k + 2 < w.len()).count();
        let (u, c) = (w[..cut].to_vec(), w[cut..w.len() - cut].to_vec());
        let bases: Vec<(Word, Exponent)> = c.iter().map(|k| self.base(*k)).collect();
        let commute = |a: &Word, b: &Word| a == b || self.plain.same(&[a.clone(), b.clone()].concat(), &[b.clone(), a.clone()].concat());
        let core = if bases.iter().enumerate().all(|(j, a)| bases[j + 1..].iter().all(|b| commute(&a.0, &b.0))) {
            // 交換するものの積の累乗は、それぞれの累乗の積
            let mut sums: Vec<(Word, Exponent)> = Vec::new();
            for (b, e) in bases {
                let at = sums.iter().position(|(a, _)| *a == b).unwrap_or_else(|| {
                    sums.push((b, Exponent::new()));
                    sums.len() - 1
                });
                for (m, c) in e {
                    *sums[at].1.entry(m).or_insert(0) += c;
                }
                sums[at].1.retain(|_, c| *c != 0);
            }
            let mut out = Word::new();
            for (b, e) in sums {
                out.extend(self.emit(&b, &times(&e, p))?);
            }
            out
        } else if c.iter().all(|k| k.unsigned_abs() as usize <= self.letters) {
            // 底は、逆元と小さいほうにそろえる
            let back = inverse(&c);
            if back < c { self.emit(&back, &times(p, &Exponent::from([(vec![], -1)])))? } else { self.emit(&c, p)? }
        } else {
            return None;
        };
        Some(free(&[u.clone(), core, inverse(&u)].concat()))
    }

    fn word(&mut self, w: &W, put: &[Word]) -> Option<Word> {
        let out = match w {
            W::Unit => Word::new(),
            W::Letter(k) => put.get(*k)?.clone(),
            W::Mul(v) => {
                let mut out = Word::new();
                for x in v {
                    out.extend(self.word(x, put)?);
                }
                free(&out)
            }
            W::Pow(a, p) => {
                let a = self.word(a, put)?;
                self.power(&a, p)?
            }
        };
        (out.len() <= LONG).then_some(out)
    }

    /// 新しい文字の間の等式
    fn relations(&self, given: &[(Word, Word)]) -> Vec<(Word, Word)> {
        let mut out = Vec::new();
        let join = |v: &[&[i32]]| v.concat();
        let of = |k: usize| vec![(self.letters + 1 + k) as i32];
        let same = |a: &[i32], b: &[i32]| self.plain.same(a, b);
        for (k, (b, m)) in self.made.iter().enumerate() {
            let p = of(k);
            for x in (1..=self.letters as i32).flat_map(|x| [x, -x]) {
                if x > 0 && same(&join(&[&[x], b]), &join(&[b, &[x]])) {
                    out.push((join(&[&[x], &p]), join(&[&p, &[x]])));
                    continue;
                }
                // x w x⁻¹ = w^j
                let turned = join(&[&[x], b, &[-x]]);
                for j in (1..=3usize).flat_map(|j| [(j, false), (j, true)]) {
                    let times = |w: &[i32]| if j.1 { inverse(&w.repeat(j.0)) } else { w.repeat(j.0) };
                    if same(&turned, &times(b)) {
                        out.push((join(&[&[x], &p, &[-x]]), times(&p)));
                        break;
                    }
                }
            }
            // w^j = e
            for j in (2..=8).filter(|j| self.plain.normal(&b.repeat(*j)).is_empty()).take(1) {
                out.push((p.repeat(j), Word::new()));
            }
            // 底と、ほかの累乗
            for (l, (c, n)) in self.made.iter().enumerate().skip(k + 1) {
                if same(&join(&[b, c]), &join(&[c, b])) {
                    out.push((join(&[&p, &of(l)]), join(&[&of(l), &p])));
                }
                // u w u⁻¹ の形で移り合う底
                if m == n {
                    for x in (1..=self.letters as i32).flat_map(|x| [x, -x]).filter(|x| same(&join(&[&[*x], b, &[-*x]]), c)) {
                        out.push((join(&[&[x], &p, &[-x]]), of(l)));
                    }
                }
            }
            if b.len() > 1 {
                out.push((join(&[b, &p]), join(&[&p, b])));
            }
        }
        // w^m = e なら w^{mn} = e
        for (a, b) in given {
            let w = free(&join(&[a, &inverse(b)]));
            let [g] = w.as_slice() else { continue };
            let Some((base, m)) = (g.unsigned_abs() as usize).checked_sub(self.letters + 1).map(|j| &self.made[j]) else { continue };
            for (l, (c, n)) in self.made.iter().enumerate() {
                let mut left = n.clone();
                if c == base && m.iter().all(|x| left.iter().position(|y| y == x).map(|at| left.remove(at)).is_some()) {
                    out.push((of(l), Word::new()));
                }
            }
        }
        out
    }
}

/// 使える等式
#[derive(Clone, Default)]
struct Facts {
    /// 元の文字の等式
    plain: Vec<(W, W)>,
    /// どの元でも成り立つ等式（動く文字の番号と、両辺）
    laws: Vec<(Vec<usize>, W, W)>,
}

impl Facts {
    fn assume(&mut self, s: &S) {
        match s {
            S::Eq(a, b) => self.plain.push((a.clone(), b.clone())),
            S::And(v) => v.iter().for_each(|s| self.assume(s)),
            S::Some(_, b) => self.assume(b),
            S::All(..) => {
                let (mut s, mut moved) = (s, Vec::new());
                while let S::All(k, b) = s {
                    moved.push(*k);
                    s = b;
                }
                let each: Vec<&S> = if let S::And(v) = s { v.iter().collect() } else { vec![s] };
                for s in each {
                    if let S::Eq(a, b) = s {
                        self.laws.push((moved.clone(), a.clone(), b.clone()));
                    }
                }
            }
            // ほかの条件は使わない（弱い条件から示す）
            _ => {}
        }
    }

    fn equal(&self, l: &W, r: &W, put: &[Word], letters: usize) -> bool {
        let none = Rules::default();
        let mut first = Powers { letters, plain: &none, made: Vec::new() };
        let mut given: Vec<(Word, Word)> = Vec::new();
        // 番号の無い等式を先に
        for (a, b) in &self.plain {
            if let (Some(a), Some(b)) = (first.word(a, put), first.word(b, put)) {
                if first.made.is_empty() {
                    given.push((a, b));
                }
            }
            first.made.clear();
        }
        let used = |w: &W, out: &mut Vec<i32>| {
            let mut all = Vec::new();
            collect(w, &mut all);
            for k in all {
                put.get(k).into_iter().flatten().map(|k| k.abs()).for_each(|k| if !out.contains(&k) { out.push(k) });
            }
        };
        let mut own: Vec<i32> = Vec::new();
        [l, r].into_iter().chain(self.plain.iter().flat_map(|(a, b)| [a, b])).for_each(|w| used(w, &mut own));
        let short: Vec<Word> = {
            let ends: Vec<i32> = own.iter().flat_map(|k| [*k, -*k]).collect();
            let mut all: Vec<Word> = ends.iter().map(|k| vec![*k]).collect();
            all.extend(ends.iter().flat_map(|a| ends.iter().filter(move |b| **b != -*a).map(move |b| vec![*a, *b])));
            if own.len() <= 2 {
                let two: Vec<Word> = all.iter().filter(|w| w.len() == 2).cloned().collect();
                all.extend(two.iter().flat_map(|w| ends.iter().filter(move |b| **b != -w[1]).map(move |b| [w.clone(), vec![*b]].concat())));
            }
            all
        };
        let instances = |p: &mut Powers, out: &mut Vec<(Word, Word)>, symbols: bool| {
            for (moved, a, b) in &self.laws {
                let pool: &[Word] = match moved.len() {
                    1 => &short,
                    2 => &short[..short.len().min(12)],
                    _ => &short[..short.len().min(4)],
                };
                let mut at = vec![0usize; moved.len()];
                'all: while !pool.is_empty() {
                    let mut put = put.to_vec();
                    for (k, j) in moved.iter().zip(&at) {
                        put[*k] = pool[*j].clone();
                    }
                    let before = p.made.len();
                    if let (Some(x), Some(y)) = (p.word(a, &put), p.word(b, &put)) {
                        if symbols || p.made.len() == before {
                            out.push((x, y));
                        } else {
                            p.made.truncate(before);
                        }
                    }
                    for j in at.iter_mut() {
                        *j += 1;
                        if *j < pool.len() {
                            continue 'all;
                        }
                        *j = 0;
                    }
                    break;
                }
            }
        };
        instances(&mut first, &mut given, false);
        let plain = Rules::new(letters as i32, &given);
        let mut p = Powers { letters, plain: &plain, made: Vec::new() };
        let (Some(a), Some(b)) = (p.word(l, put), p.word(r, put)) else { return false };
        if plain.same(&a, &b) {
            return true;
        }
        if p.made.is_empty() {
            // 番号の文字が無ければ、番号のある条件は a^n = e だけが効くので、使わない
            return false;
        }
        for (a, b) in &self.plain {
            if let (Some(a), Some(b)) = (p.word(a, put), p.word(b, put)) {
                given.push((a, b));
            }
        }
        if self.laws.iter().any(|(_, a, b)| [a, b].into_iter().any(symbolic)) && own.len() <= 2 {
            instances(&mut p, &mut given, true);
        }
        if p.made.len() > 24 {
            return false;
        }
        given.extend(p.relations(&given));
        Rules::new((letters + p.made.len()) as i32, &given).same(&a, &b)
    }

    /// 文が条件から出るか（出るときだけ真）
    fn prove(&self, s: &S, put: &[Word], letters: usize) -> bool {
        match s {
            S::Eq(a, b) => self.equal(a, b, put, letters),
            S::All(_, b) => self.prove(b, put, letters),
            S::And(v) => v.iter().all(|s| self.prove(s, put, letters)),
            S::Or(v) => v.iter().any(|s| self.prove(s, put, letters)),
            S::Implies(a, b) => {
                let cases: Vec<S> = if let S::Or(v) = &**a { v.clone() } else { vec![(**a).clone()] };
                cases.iter().all(|a| {
                    let mut more = self.clone();
                    more.assume(a);
                    more.prove(b, put, letters)
                })
            }
            S::Iff(a, b) => self.prove(&S::Implies(a.clone(), b.clone()), put, letters) && self.prove(&S::Implies(b.clone(), a.clone()), put, letters),
            S::Some(k, b) => {
                // 短い語を例に
                let mut all = Vec::new();
                inside(b, &mut all);
                let mut own: Vec<i32> = all.iter().filter(|j| *j != k).filter_map(|j| put.get(*j)).flatten().map(|k| k.abs()).collect();
                own.sort_unstable();
                own.dedup();
                let ends: Vec<i32> = own.iter().flat_map(|k| [*k, -*k]).collect();
                let mut pool: Vec<Word> = vec![Word::new()];
                let mut from = 0;
                for _ in 0..3 {
                    let now = pool.len();
                    for j in from..now {
                        let w = pool[j].clone();
                        for e in ends.iter().filter(|e| w.last() != Some(&-**e)) {
                            pool.push([w.clone(), vec![*e]].concat());
                        }
                    }
                    from = now;
                    if pool.len() > 60 {
                        break;
                    }
                }
                pool.iter().take(300).any(|w| {
                    let mut put = put.to_vec();
                    put[*k] = w.clone();
                    self.prove(b, &put, letters)
                })
            }
            S::Not(_) => false,
        }
    }
}

fn collect(w: &W, out: &mut Vec<usize>) {
    match w {
        W::Unit => {}
        W::Letter(k) => out.push(*k),
        W::Mul(v) => v.iter().for_each(|w| collect(w, out)),
        W::Pow(a, _) => collect(a, out),
    }
}

fn symbolic(w: &W) -> bool {
    match w {
        W::Mul(v) => v.iter().any(symbolic),
        W::Pow(a, p) => symbolic(a) || p.keys().any(|m| !m.is_empty()),
        _ => false,
    }
}

fn uses(s: &S, k: usize) -> bool {
    let mut all = Vec::new();
    inside(s, &mut all);
    all.contains(&k)
}

fn inside(s: &S, out: &mut Vec<usize>) {
    match s {
        S::Eq(a, b) => [a, b].into_iter().for_each(|w| collect(w, out)),
        S::All(_, b) | S::Some(_, b) | S::Not(b) => inside(b, out),
        S::And(v) | S::Or(v) => v.iter().for_each(|s| inside(s, out)),
        S::Implies(a, b) | S::Iff(a, b) => [a, b].into_iter().for_each(|s| inside(s, out)),
    }
}

/// 片側が単位元だけの等式か（$a^2=e$ は、次の行の条件のつもりかもしれない）
fn condition(s: &S) -> bool {
    match s {
        S::Eq(a, b) => *a == W::Unit || *b == W::Unit,
        S::And(v) => v.iter().any(condition),
        _ => false,
    }
}

/// 所属の行 $a,b\in G$ の、文字と集合の名前
fn members(line: &str) -> Option<(Vec<String>, String)> {
    let (l, r) = line.split_once('∈')?;
    let names = l.split(',').map(|n| if let Ok(Expr::Var(n)) = parse(n.trim()) { Some(n) } else { None }).collect::<Option<Vec<_>>>()?;
    Some((names, r.trim().trim_matches(['{', '}']).to_string()))
}

/// 「G は群」の行の、名前と言葉
fn said(line: &str) -> Option<(String, &str)> {
    let (n, word) = line.split_once(" は ").or_else(|| line.split_once("は"))?;
    let word = word.trim();
    ["群", "有限群", "アーベル群", "可換群", "有限アーベル群", "巡回群"].contains(&word).then(|| (n.trim().trim_matches(['{', '}', '$']).to_string(), word))
}

/// 反例を探す小さい群
pub(super) fn small_groups() -> Vec<std::rc::Rc<crate::groups::table::Group>> {
    search::groups(false)
}

pub(crate) fn read(line: &str, sheet: &Sheet, notes: &mut Vec<String>) -> Read {
    Ok(told(line.trim(), sheet, notes))
}

fn told(t: &str, sheet: &Sheet, notes: &mut Vec<String>) -> Option<String> {
    if t.contains(['@', ';', '⟦', '<', '>', '≤', '≥', '∣', '\'']) && !t.contains("@forall(") && !t.contains("@exists(") && !t.contains("@unique(") {
        return None;
    }
    let end = sheet.lines.iter().position(|l| l.trim() == t).unwrap_or(sheet.lines.len());
    let above: Vec<&str> = sheet.lines[..end].iter().map(|l| l.trim()).filter(|l| *l != t && !l.is_empty()).collect();
    // 群の名前: 「G は群」の行か、元の所属
    let kinds: Vec<(String, &str)> = above.iter().filter_map(|l| said(l)).collect();
    let group = kinds.first().map(|k| k.0.clone()).or_else(|| {
        let named = |l: &str, g: &&str| l.contains(&format!("∈{g}")) || l.contains(&format!("∈ {g}")) || l.contains(&format!("∈ {{{g}}}")) || l.contains(&format!("∈{{{g}}}"));
        NAMES.iter().find(|g| std::iter::once(&t).chain(&above).any(|l| named(l, g))).map(|g| g.to_string())
    });
    // ab = ba の下の (ab)^n = a^n b^n の a・b は、交換する元（数なら、わざわざ書かない条件）
    let swap = |l: &str| -> Option<[String; 2]> {
        let Formula::Chain(c) = parse_formula(l, &[]).ok()? else { return None };
        let [Expr::Bin(BinOp::Mul, a, b), Expr::Bin(BinOp::Mul, p, q)] = c.exprs.as_slice() else { return None };
        let (Expr::Var(x), Expr::Var(y)) = (&**a, &**b) else { return None };
        (c.rels == [Rel::Eq] && a == q && b == p && a != b && [x, y].iter().all(|n| n.len() == 1 && n.starts_with(|c: char| c.is_ascii_lowercase()))).then(|| [x.clone(), y.clone()])
    };
    let implied: Vec<String> = if group.is_none() { above.iter().filter_map(|l| swap(l)).flatten().collect() } else { Vec::new() };
    // 演算の記号 ⋆ の法則の行は、演算表の道（algebra.rs）
    let other = |l: &str| l.contains(['⋆', '∗', '•', '⊕', '⊙']);
    if other(t) || group.is_none() && above.iter().any(|l| other(l)) {
        return None;
    }
    let group = group.or_else(|| (!implied.is_empty()).then(|| "G".to_string()))?;
    let decided = |n: &str| sheet.params.contains_key(n) || crate::expand::is_defined(n) || sheet.lines.iter().filter(|l| l.trim() != t).any(|l| l.trim().strip_prefix(n).is_some_and(|r| r.trim_start().starts_with(['=', '(', '≤', '⊆'])));
    if decided(&group) {
        return None;
    }
    let mut letters = Letters { group: group.clone(), names: Vec::new(), seen: Vec::new(), counts: Vec::new() };
    implied.iter().for_each(|n| if letters.of(n).is_none() { letters.letter(n); });
    // 所属の行
    let mut rows: Vec<&str> = Vec::new();
    for l in &above {
        match members(l) {
            Some((names, set)) if set == group => names.iter().for_each(|n| {
                if letters.of(n).is_none() {
                    letters.letter(n);
                }
            }),
            Some((names, set)) if set == "ℤ" || set == "ℕ" => names.iter().for_each(|n| letters.counts.push((n.clone(), set == "ℕ"))),
            _ if said(l).is_some() => {}
            _ => rows.push(l),
        }
    }
    if let Some((names, set)) = members(t) {
        return (set == group).then(|| answer(Answer { kind: format!("{} は、群 {group} の元です（{group} は、どの群でもと読みます）", names.iter().map(|n| crate::expand::screen_name(n)).collect::<Vec<_>>().join("、")), latex: String::new() }));
    }
    // f(ab) の f は、所属も量化も無ければ、写像の名前
    let c: Vec<char> = t.chars().collect();
    let mapped = (1..c.len()).any(|k| {
        let n = c[k - 1];
        c[k] == '(' && n.is_ascii_lowercase() && n != 'e' && !(k > 1 && c[k - 2].is_alphabetic()) && letters.of(&n.to_string()).is_none() && !t.contains(&format!("({n}∈"))
    });
    if mapped {
        return None;
    }
    let own = letters.statement(&parse_formula(t, &[]).ok()?)?;
    if letters.names.is_empty() || letters.names.iter().any(|n| decided(n)) || letters.counts.iter().any(|(n, _)| sheet.params.contains_key(n)) {
        return None;
    }
    // 条件の行。文字・群の名前を使うのに読めない行があれば、偽とは言わない
    let mut given: Vec<S> = Vec::new();
    let mut unread = false;
    for l in rows {
        let before = letters.names.len();
        match parse_formula(l, &[]).ok().and_then(|f| letters.statement(&f)) {
            Some(s) => given.push(s),
            None => {
                letters.names.truncate(before);
                letters.seen.retain(|(_, k)| *k < before);
                unread |= crate::generic::uses(l, &group) || letters.seen.iter().any(|(n, _)| crate::generic::uses(l, n)) || letters.counts.iter().any(|(n, _)| crate::generic::uses(l, n));
            }
        }
    }
    // |G| = n なら、どの元も n 乗すると単位元
    if let S::Eq(W::Pow(_, p), W::Unit) = &own {
        let size = above.iter().filter_map(|l| l.replace(' ', "").strip_prefix(&format!("abs({group})=")).map(String::from)).find_map(|n| letters.exponent(&parse(&n).ok()?));
        if size.is_some_and(|n| n == *p) {
            notes.push(format!("{group} は、どの有限群でもと読みました"));
            return Some(answer(Answer { kind: "成り立つ（真）。有限群の元は、群の位数だけ掛けると単位元になります（ラグランジュの定理）".into(), latex: String::new() }));
        }
    }
    let abelian = kinds.iter().any(|k| k.0 == group && matches!(k.1, "アーベル群" | "可換群" | "有限アーベル群" | "巡回群"));
    if abelian {
        let (a, b) = (letters.names.len(), letters.names.len() + 1);
        letters.names.extend(["a".to_string(), "b".to_string()]);
        let swap = S::Eq(W::Mul(vec![W::Letter(a), W::Letter(b)]), W::Mul(vec![W::Letter(b), W::Letter(a)]));
        given.push(S::All(a, Box::new(S::All(b, Box::new(swap)))));
    }
    // 番号の文字の動く範囲の無い累乗は、整数
    let many = letters.names.len();
    let put: Vec<Word> = (1..=many as i32).map(|k| vec![k]).collect();
    let mut facts = Facts::default();
    given.iter().for_each(|s| facts.assume(s));
    let counted = !given.is_empty() && !(given.len() == 1 && abelian);
    notes.push(format!("{group} は、どの{}群でもと読みました{}", if abelian { "可換な" } else { "" }, if counted { "（上の行を条件にしました）" } else { "" }));
    let say = |kind: String| Some(answer(Answer { kind, latex: String::new() }));
    if facts.prove(&own, &put, many) {
        return say("成り立つ（真）。群の決まり（結合法則・単位元・逆元）と条件から出ます".into());
    }
    if !unread {
        let cyclic = kinds.iter().any(|k| k.1 == "巡回群");
        if let Some(shown) = search::against(&given, &own, &letters, cyclic) {
            // a² = e だけの行は、下の行の条件のつもりかもしれない
            if condition(&own) {
                return say(format!("{group} の元についての条件です（どの元でも成り立つわけではありません。満たさない例: {shown}）"));
            }
            return say(format!("成り立たない（偽）。反例: {shown}"));
        }
    }
    say("真か偽か、この方法では決められません".into())
}
