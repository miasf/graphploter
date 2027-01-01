//! 平均・分散・共分散・確率の不等式を、文字のままで示す。
//!
//! | 示し方 | 例 |
//! |---|---|
//! | [`Prover::at_most`]: $E[X]=m$・$E[X^2]=s^2+m^2$・$E[XY]=rst+mn$（$\lvert r\rvert\le1$）を入れて、差が 0 以上の多項式か | $\operatorname{Cov}(X,Y)^2\le V[X]V[Y]$・$\sigma(X+Y)\le\sigma(X)+\sigma(Y)$ |
//! | [`Prover::convex`]: 凸関数 φ で $\varphi(E[U])\le E[\varphi(U)]$（イェンセン） | $e^{E[X]}\le E[e^X]$・$\lvert E[X]\rvert\le E[\lvert X\rvert]$ |
//! | [`Prover::tail`]: $u\ge t$ のとき $\varphi(u)\ge\varphi(t)$ なので $P(u\ge t)\le\frac{E[\varphi(u)]}{\varphi(t)}$ | マルコフ・チェビシェフ |

use fieldnum::trees::CollectTree as _;
use std::cell::Cell;
use std::collections::BTreeMap;

use super::expected::{content, Atom, Page};
use super::poly::{Frac, Key, Poly};
use super::tree::{index, number, point, Head, Node, Tree};
use crate::exact::num::Rat;
use crate::functions::Func;
use crate::parser::{BinOp, Expr, Rel};

/// 文字の動く範囲
#[derive(Clone, Copy, PartialEq)]
enum Span {
    Real,
    /// 0 以上
    Up,
    /// −1 から 1
    Ratio,
    /// 0 から 1
    Share,
}

/// [`Prover::tail`] が、確率が 1 以下であることも使って、累乗の平均の式の平方根で抑えたときの印
pub(super) const ROOTED: u32 = 100;

pub(super) struct Prover<'a> {
    pub page: &'a Page<'a>,
    /// 条件の等式で決まる文字 $E[X]=2$・$V[X]=1$（$E[X^2]=1+E[X]^2$）
    pub facts: Vec<(String, Poly)>,
    steps: Cell<usize>,
}

fn one() -> Poly {
    Poly::num(Rat::ONE)
}

/// 文字 `n` の累乗ごとの係数
fn by_power(p: &Poly, n: &str) -> Vec<Poly> {
    let mut out: Vec<Poly> = Vec::new();
    for (k, c) in &p.0 {
        let mut k = k.clone();
        let e = k.remove(n).unwrap_or(0) as usize;
        while out.len() <= e {
            out.push(Poly(BTreeMap::new()));
        }
        out[e] = out[e].add(&Poly(BTreeMap::from([(k, c.clone())])));
    }
    out
}

impl<'a> Prover<'a> {
    pub fn new(page: &'a Page<'a>) -> Prover<'a> {
        Prover { page, facts: Vec::new(), steps: Cell::new(0) }
    }

    fn mean_name(&self, key: &Key) -> Option<String> {
        let f = self.page.mean(&Frac::of(self.page.tidy(&Poly(BTreeMap::from([(key.clone(), Rat::ONE)])))?), &Default::default())?;
        let (k, c) = f.0 .0.iter().next()?;
        (f.0 .0.len() == 1 && *c == Rat::ONE && k.len() == 1 && k.values().all(|e| *e == 1) && f.1 == one()).then(|| k.keys().next().cloned())?
    }

    /// 平均の文字を、平均・標準偏差・相関の文字に
    fn split(&self, p: &Poly) -> Option<(Poly, BTreeMap<String, Span>)> {
        let mut spans: BTreeMap<String, Span> = BTreeMap::new();
        let mut by: BTreeMap<String, Poly> = BTreeMap::new();
        let means: Vec<(String, Key)> = p
            .letters()
            .into_iter()
            .filter_map(|n| match self.page.atom(&n) {
                Some(Atom::Mean { key, by }) if by.is_empty() => Some((n, key)),
                _ => None,
            })
            .collect();
        // 条件つき平均 C=E[U∣Y] の 2 乗の平均は、E[U]² と E[U²] の間
        for (n, key) in &means {
            let [(c, 2)] = key.iter().map(|(n, e)| (n, *e)).collect::<Vec<_>>()[..] else { continue };
            let Some(Atom::Mean { key: inner, .. }) = self.page.atom(c) else { continue };
            let (Some(mean), Some(square)) = (self.mean_name(&inner), self.mean_name(&inner.iter().map(|(n, e)| (n.clone(), 2 * e)).collect_tree())) else { continue };
            if by.contains_key(&square) {
                continue;
            }
            let (low, high) = (format!("between:{n}"), format!("within:{n}"));
            spans.insert(low.clone(), Span::Up);
            spans.insert(high.clone(), Span::Up);
            let m = Poly::var(&mean);
            let middle = Poly::var(&low).add(&m.mul(&m)?);
            by.insert(square, middle.add(&Poly::var(&high)));
            by.insert(n.clone(), middle);
        }
        // $E[\lvert U\rvert]$ は $\lvert E[U]\rvert$ 以上
        for (n, key) in means.iter().filter(|m| m.1.len() == 1) {
            let Some((u, 1)) = key.iter().next().map(|(n, e)| (n, *e)) else { continue };
            let Some(Atom::Abs(inner)) = self.page.atom(u) else { continue };
            // 引く側にあれば、上から: $E[\lvert U+V\rvert]\le E[\lvert U\rvert]+E[\lvert V\rvert]$
            let taken = p.0.iter().filter(|(k, _)| k.contains_key(n)).all(|(k, c)| k.len() == 1 && *c < Rat::ZERO);
            if taken && inner.0.len() > 1 {
                let parts: Option<Frac> = inner.0.iter().try_fold(Frac::of(Poly(BTreeMap::new())), |s, (k, c)| s.add(&self.page.mean(&self.page.abs(&Frac::of(Poly(BTreeMap::from([(k.clone(), c.clone())]))))?, &Default::default())?));
                if let Some(parts) = parts.filter(|f| f.1 == one()) {
                    let less = format!("under:{n}");
                    spans.insert(less.clone(), Span::Up);
                    by.insert(n.clone(), parts.0.sub(&Poly::var(&less)));
                    continue;
                }
            }
            let Some(size) = self.page.mean(&Frac::of(inner), &Default::default()).and_then(|m| self.page.abs(&m)).filter(|m| m.1 == one()) else { continue };
            if p.letters().iter().any(|l| size.0.letters().contains(l)) {
                let more = format!("over:{n}");
                spans.insert(more.clone(), Span::Up);
                by.insert(n.clone(), size.0.add(&Poly::var(&more)));
            }
        }
        // 1 次・2 次の積率。掛けた組に出てくる文字を先に
        let mut units: Vec<String> = Vec::new();
        for (_, key) in means.iter().filter(|m| m.1.len() == 2 && m.1.values().all(|e| *e == 1)) {
            units.extend(key.keys().cloned());
        }
        for (_, key) in means.iter().filter(|m| m.1.len() == 1) {
            units.extend(key.iter().filter(|(_, e)| **e <= 2).map(|(n, _)| n.clone()));
        }
        let mut done: Vec<String> = Vec::new();
        for u in units {
            if done.contains(&u) || self.page.atom(&u).is_some_and(|a| matches!(a, Atom::Above(_) | Atom::At(_))) {
                continue;
            }
            let Some(square) = self.mean_name(&Key::from([(u.clone(), 2)])) else { continue };
            if by.contains_key(&square) {
                continue;
            }
            let (m, s) = (Poly::var(&format!("mean:{u}")), Poly::var(&format!("dev:{u}")));
            // 平均の値が条件で決まっていれば、その値
            let m = self.mean_name(&Key::from([(u.clone(), 1)])).and_then(|n| self.facts.iter().find(|f| f.0 == n)).map_or(m, |f| f.1.clone());
            by.insert(square, s.mul(&s)?.add(&m.mul(&m)?));
            spans.insert(format!("dev:{u}"), Span::Up);
            spans.insert(format!("mean:{u}"), if self.page.never_negative(&u) { Span::Up } else { Span::Real });
            if let Some(n) = self.mean_name(&Key::from([(u.clone(), 1)])) {
                by.entry(n).or_insert(m);
            }
            // 標準偏差の根号
            let x = Frac::of(Poly::var(&u));
            if let Some(r) = self.page.cov(&x, &x, &Default::default()).and_then(|v| self.page.root(&v)) {
                if let (1, Some((k, c))) = (r.0 .0.len(), r.0 .0.iter().next()) {
                    if k.len() == 1 && *c == Rat::ONE && r.1 == one() {
                        by.insert(k.keys().next()?.clone(), s);
                    }
                }
            }
            done.push(u);
        }
        for (n, key) in means.iter().filter(|m| m.1.len() == 2 && m.1.values().all(|e| *e == 1)) {
            let [a, b] = key.keys().collect::<Vec<_>>()[..] else { continue };
            if !done.contains(a) || !done.contains(b) {
                continue;
            }
            let r = format!("ratio:{n}");
            spans.insert(r.clone(), Span::Ratio);
            let part = |w: &str, n: &String| Poly::var(&format!("{w}:{n}"));
            let mean = |u: &String| self.mean_name(&Key::from([(u.clone(), 1)])).and_then(|n| self.facts.iter().find(|f| f.0 == n)).map_or_else(|| part("mean", u), |f| f.1.clone());
            by.insert(n.clone(), Poly::var(&r).mul(&part("dev", a))?.mul(&part("dev", b))?.add(&mean(a).mul(&mean(b))?));
        }
        // 置いた式の中の平均も、もう 1 度
        let out = p.put(&|n| by.get(n).cloned())?.put(&|n| by.get(n).cloned())?;
        for n in out.letters() {
            if !spans.contains_key(&n) {
                let share = matches!(self.page.atom(&n), Some(Atom::Mean { key, .. }) if key.keys().all(|k| matches!(self.page.atom(k), Some(Atom::Above(_) | Atom::At(_)))));
                let span = if share { Span::Share } else if self.page.never_negative(&n) { Span::Up } else { Span::Real };
                spans.insert(n, span);
            }
        }
        Some((out, spans))
    }

    /// 多項式が、文字の範囲のどこでも 0 以上か（示せなければ false）
    fn positive(&self, p: &Poly, spans: &BTreeMap<String, Span>, deep: usize) -> bool {
        self.steps.set(self.steps.get() + 1);
        if p.is_zero() {
            return true;
        }
        if deep == 0 || self.steps.get() > 400 || p.0.len() > 400 {
            return false;
        }
        let span = |n: &String| spans.get(n).copied().unwrap_or(Span::Real);
        let up = |n: &String| matches!(span(n), Span::Up | Span::Share);
        // いつも 0 以上の共通因子を除く
        let Some((scale, common, rest)) = content(p) else { return false };
        let _ = scale;
        let odd: Key = common.iter().filter(|(n, e)| *e % 2 == 1 && !up(n)).map(|(n, _)| (n.clone(), 1)).collect_tree();
        let Some(p) = Poly(BTreeMap::from([(odd, Rat::ONE)])).mul(&rest) else { return false };
        if p.0.iter().all(|(k, c)| *c > Rat::ZERO && k.iter().all(|(n, e)| e % 2 == 0 || up(n))) {
            return true;
        }
        if p.letters().is_empty() {
            return false;
        }
        let names = p.letters();
        // 範囲が両端で決まる文字: 上に凸か 1 次なら、両端で
        for n in names.iter().filter(|n| matches!(span(n), Span::Ratio | Span::Share)) {
            let parts = by_power(&p, n);
            let bent = parts.len() == 3 && self.positive(&parts[2].scale(&-Rat::ONE), spans, deep - 1);
            if parts.len() > 2 && !bent {
                continue;
            }
            let low = if span(n) == Span::Ratio { -Rat::ONE } else { Rat::ZERO };
            return [low, Rat::ONE].iter().all(|v| {
                let at = p.put(&|m| (m == n).then(|| Poly::num(v.clone())));
                at.is_some_and(|q| self.positive(&q, spans, deep - 1))
            });
        }
        // 0 以上の文字: 係数がどれも 0 以上
        for n in names.iter().filter(|n| up(n)) {
            let parts = by_power(&p, n);
            if parts.len() > 1 && parts.iter().all(|q| !q.letters().contains(n)) && parts.iter().all(|q| self.positive(q, spans, deep - 1)) {
                return true;
            }
        }
        // 2 次式 an²+bn+c: a ≥ 0・c ≥ 0・4ac ≥ b²
        for n in &names {
            let parts = by_power(&p, n);
            let [c, b, a] = parts.as_slice() else { continue };
            let Some(four) = a.mul(c).map(|q| q.scale(&Rat::from(4))).and_then(|q| Some(q.sub(&b.mul(b)?))) else { continue };
            if self.positive(a, spans, deep - 1) && self.positive(c, spans, deep - 1) && self.positive(&four, spans, deep - 1) {
                return true;
            }
        }
        false
    }

    /// 条件の等式 `p = 0` を、平均の文字 1 つについて解いて覚える
    pub fn given(&mut self, p: &Poly) {
        let p = self.settled(p).unwrap_or_else(|| p.clone());
        let size = |n: &String| if let Some(Atom::Mean { key, .. }) = self.page.atom(n) { key.values().sum::<u32>() } else { 0 };
        let mut names: Vec<String> = p.letters().into_iter().filter(|n| size(n) > 0).collect();
        names.sort_by_key(|n| std::cmp::Reverse(size(n)));
        for n in names {
            let parts = by_power(&p, &n);
            let [rest, c] = parts.as_slice() else { continue };
            if let Some(c) = c.letters().is_empty().then(|| c.eval(&|_| None)).flatten() {
                let by = rest.scale(&(-Rat::ONE / c));
                for f in &mut self.facts {
                    if let Some(q) = f.1.put(&|m| (*m == n).then(|| by.clone())) {
                        f.1 = q;
                    }
                }
                self.facts.push((n, by));
                return;
            }
        }
    }

    fn settled(&self, p: &Poly) -> Option<Poly> {
        p.put(&|n| self.facts.iter().find(|f| f.0 == n).map(|f| f.1.clone()))
    }

    /// 起こったことの印が 1 つだけの平均の 1 次式が、平均をとる前から 0 以上か: $E[X]-aP(X\ge a)=E[X-a1_{X\ge a}]$
    pub fn pointwise(&self, f: &Frac) -> bool {
        if !self.nonnegative_value(&Frac::of(f.1.clone())) {
            return false;
        }
        // ⟨k⟩ を k に戻す
        let mut whole = Poly(BTreeMap::new());
        for (k, c) in &f.0 .0 {
            let means: Vec<(&String, Key)> = k.iter().filter_map(|(n, _)| if let Some(Atom::Mean { key, .. }) = self.page.atom(n) { Some((n, key)) } else { None }).collect();
            let mut key = k.clone();
            match means.as_slice() {
                [] => {}
                [(n, inner)] if k[*n] == 1 => {
                    key.remove(*n);
                    inner.iter().for_each(|(m, e)| *key.entry(m.clone()).or_insert(0) += e);
                }
                _ => return false,
            }
            whole = whole.add(&Poly(BTreeMap::from([(key, c.clone())])));
        }
        let marks: Vec<(String, Poly, bool)> = whole
            .letters()
            .into_iter()
            .filter_map(|n| match self.page.atom(&n) {
                Some(Atom::Above(u)) => Some((n, u, true)),
                Some(Atom::At(u)) => Some((n, u, false)),
                _ => None,
            })
            .collect();
        let Some(u) = marks.first().map(|m| m.1.clone()) else { return false };
        if marks.iter().any(|m| m.1 != u) {
            return false;
        }
        // u = (確率変数の文字) + 定数 として、u > 0・u = 0・u < 0 の場合ごとに
        let Some((x, c)) = u.0.iter().find_map(|(k, c)| match k.iter().collect::<Vec<_>>().as_slice() {
            [(n, 1)] if !self.page.uses(n).is_empty() => Some(((*n).clone(), c.clone())),
            _ => None,
        }) else {
            return false;
        };
        let rest = u.sub(&Poly::var(&x).scale(&c));
        if rest.letters().iter().any(|n| !self.page.uses(n).is_empty()) {
            return false;
        }
        [1, 0, -1].into_iter().all(|side| {
            // x = (±w − 定数)/c、w ≥ 0
            let w = Poly::var("#w").scale(&Rat::from(side));
            let at = w.sub(&rest).scale(&(Rat::ONE / c.clone()));
            let value = whole.put(&|n| {
                if let Some(m) = marks.iter().find(|m| m.0 == n) {
                    return Some(Poly::num(Rat::from(i32::from(if m.2 { side == 1 } else { side == 0 }))));
                }
                None
            });
            let Some(value) = value else { return false };
            // 印が 0 の側は、もとの文字の符号だけでも
            let plain = |p: &Poly| self.page.plainly(p);
            if plain(&value) {
                return true;
            }
            let Some(moved) = value.put(&|n| (n == x).then(|| at.clone())) else { return false };
            moved.0.iter().all(|(k, v)| *v >= Rat::ZERO && k.iter().all(|(n, e)| e % 2 == 0 || n == "#w" || self.page.never_negative(n)))
        })
    }

    fn poly(&self, p: &Poly) -> bool {
        self.steps.set(0);
        let Some(p) = &self.settled(p) else { return false };
        self.split(p).is_some_and(|(q, spans)| self.positive(&q, &spans, 9))
    }

    /// 比が、分母が 0 でないところで 0 以上か
    pub fn nonnegative(&self, f: &Frac) -> bool {
        let less = -Rat::ONE;
        self.poly(&f.0) && self.poly(&f.1) || self.poly(&f.0.scale(&less)) && self.poly(&f.1.scale(&less))
    }

    /// $l\le r$ か
    pub fn at_most(&self, l: &Frac, r: &Frac) -> Option<bool> {
        let tidy = |f: Frac| Some(Frac(self.page.tidy(&f.0)?, self.page.tidy(&f.1)?));
        if self.nonnegative(&tidy(r.sub(l)?)?) {
            return Some(true);
        }
        // $-1\le r$ は $-r\le1$ でも
        Some(self.by_squares(l, r)? || self.by_squares(&r.neg(), &l.neg())?)
    }

    /// 右辺が 0 以上なら、2 乗で比べる（2 回まで）
    fn by_squares(&self, l: &Frac, r: &Frac) -> Option<bool> {
        let tidy = |f: Frac| Some(Frac(self.page.tidy(&f.0)?, self.page.tidy(&f.1)?));
        let (mut l, mut r) = (l.clone(), r.clone());
        for _ in 0..2 {
            if !self.nonnegative(&r) {
                return Some(false);
            }
            (l, r) = (tidy(l.mul(&l)?)?, tidy(r.mul(&r)?)?);
            if self.nonnegative(&tidy(r.sub(&l)?)?) {
                return Some(true);
            }
            // 両辺に同じものがあれば除いてから
            let same: Poly = Poly(l.0 .0.iter().filter(|(k, c)| r.0 .0.get(*k) == Some(*c)).map(|(k, c)| (k.clone(), c.clone())).collect_tree());
            if l.1 == r.1 {
                l.0 = l.0.sub(&same);
                r.0 = r.0.sub(&same);
            }
        }
        Some(false)
    }

    /// 式 φ の中の節 `n` についての凹凸: 1 が下に凸、−1 が上に凸、0 が 1 次
    fn bend(&self, e: &Expr, n: &str) -> Option<i32> {
        let mut v = Vec::new();
        e.collect_vars(&mut v);
        if !v.iter().any(|m| m == n) {
            return Some(0);
        }
        // 中身の節はほかに無い
        let constant = |e: &Expr| {
            let mut v = Vec::new();
            e.collect_vars(&mut v);
            !v.iter().any(|m| m == n)
        };
        let positive = |e: &Expr| self.page.positive_form(e);
        match e {
            Expr::Var(_) => Some(0),
            Expr::Neg(a) => self.bend(a, n).map(|b| -b),
            Expr::Bin(BinOp::Add, a, b) => match (self.bend(a, n)?, self.bend(b, n)?) {
                (p, q) if p * q >= 0 => Some(if p == 0 { q } else { p }),
                _ => None,
            },
            Expr::Bin(BinOp::Sub, a, b) => match (self.bend(a, n)?, -self.bend(b, n)?) {
                (p, q) if p * q >= 0 => Some(if p == 0 { q } else { p }),
                _ => None,
            },
            // u ln u は下に凸
            Expr::Bin(BinOp::Mul, a, b) if matches!((&**a, &**b), (u, Expr::Call(Func::Ln, v)) | (Expr::Call(Func::Ln, v), u) if *u == v[0] && self.bend(u, n) == Some(0)) => Some(1),
            Expr::Bin(BinOp::Mul, a, b) if constant(a) => self.bend(b, n).filter(|k| *k == 0 || self.page.positive_form(a)),
            Expr::Bin(BinOp::Mul | BinOp::Div, a, b) if constant(b) => self.bend(a, n).filter(|k| *k == 0 || self.page.positive_form(b)),
            // 正の数だけを取るとき 1/x
            Expr::Bin(BinOp::Div, a, b) if constant(a) && self.bend(b, n)? == 0 => (self.page.positive_form(a) && positive(b)).then_some(1),
            Expr::Bin(BinOp::Pow, a, k) => {
                if matches!(**a, Expr::Const(_)) {
                    return (self.bend(k, n)? >= 0).then_some(1);
                }
                let k = number(k)?;
                let inner = self.bend(a, n)?;
                if k % 2.0 == 0.0 && k > 0.0 {
                    (inner == 0 || inner == 1 && positive(a)).then_some(1)
                } else if k >= 1.0 {
                    (inner >= 0 && positive(a)).then_some(1)
                } else if k > 0.0 {
                    // 1 より小さいべきは上に凸（中身が 0 以上のところだけで決まる）
                    (inner <= 0).then_some(-1)
                } else {
                    (inner == 0 && positive(a)).then_some(1)
                }
            }
            Expr::Call(Func::Exp, v) => (self.bend(&v[0], n)? >= 0).then_some(1),
            Expr::Call(Func::Abs, v) => (self.bend(&v[0], n)? == 0).then_some(1),
            Expr::Call(Func::Ln | Func::Sqrt, v) => (self.bend(&v[0], n)? <= 0).then_some(-1),
            _ => None,
        }
    }

    /// イェンセンの不等式 `small ≤ large`: 片側が $\varphi(E[U])$、もう片側が $E[\varphi(U)]$
    pub fn convex(&self, small: &Expr, large: &Expr) -> bool {
        // 同じ平均が 2 回出てくれば、1 つの節に
        let one = |e: &Expr| {
            e.substitute(&|m| {
                let nodes = &self.page.tree.nodes;
                let own = nodes.get(index(m)?)?;
                let first = nodes.iter().position(|n| n.head == own.head && n.parts == own.parts && n.event.is_empty() && own.event.is_empty() && n.given.by == own.given.by && n.given.event.is_empty() && own.given.event.is_empty())?;
                Some(point(first))
            })
        };
        let (first, second) = (one(small), one(large));
        let (small, large) = (&first, &second);
        let found = [(small, large, 1), (large, small, -1)].into_iter().any(|(own, other, way)| {
            let mut v = Vec::new();
            own.collect_vars(&mut v);
            let nodes: Vec<&String> = v.iter().filter(|n| index(n).and_then(|k| self.page.tree.nodes.get(k)).is_some_and(|n| n.head == Head::Mean)).collect();
            nodes.iter().any(|n| {
                let Some(node) = index(n).and_then(|k| self.page.tree.nodes.get(k)) else { return false };
                if matches!(own, Expr::Var(_)) || self.bend(own, n) != Some(way) {
                    return false;
                }
                // E[φ(U)]（条件があればそのまま）
                let inside = own.substitute(&|m| (m == n.as_str()).then(|| node.parts[0].clone()));
                let mut tree: Tree = self.page.tree.clone();
                tree.nodes.push(Node { head: Head::Mean, parts: vec![inside], event: Vec::new(), given: node.given.clone() });
                let e = point(tree.nodes.len() - 1);
                let page = self.page.with(&tree);
                let (Some(made), Some(given)) = (page.value(&e), page.value(other)) else { return false };
                if page.same(&made, &given) == Some(true) {
                    return true;
                }
                // 中身が 0 以上なら E[|U|]=E[U] など、そろえた差で
                let prover = Prover::new(&page);
                (if way == 1 { prover.at_most(&made, &given) } else { prover.at_most(&given, &made) }) == Some(true)
            })
        });
        found
    }

    /// マルコフ型: $P(u\ge t)\le r$。使った関数 φ の次数（指数関数なら 0。根号をとったら [`ROOTED`]）
    pub fn tail(&self, event: &[super::tree::Link], r: &Frac) -> Option<u32> {
        let [(a, rel, b)] = event else { return None };
        let (big, small) = match rel {
            Rel::Ge | Rel::Gt => (a, b),
            Rel::Le | Rel::Lt => (b, a),
            Rel::Eq => return None,
        };
        let (u, t) = (self.page.value(big)?, self.page.value(small)?);
        let none = Default::default();
        // u ≥ 0・t ≥ 0 のとき、累乗
        if self.nonnegative_value(&u) && self.nonnegative_value(&t) {
            let (mut up, mut down) = (Frac::of(one()), Frac::of(one()));
            for k in 1..=6 {
                up = up.mul(&u)?;
                up = Frac(self.page.tidy(&up.0)?, self.page.tidy(&up.1)?);
                down = down.mul(&t)?;
                let bound = self.page.mean(&up, &none)?.div(&down)?;
                if self.at_most(&bound, r) == Some(true) {
                    return Some(k);
                }
                // p ≤ B と p ≤ 1 から p ≤ √B: 右辺の 2 乗と比べる（P(|X−μ| ≥ ε) ≤ σ/ε）
                if k % 2 == 0 && self.nonnegative_value(r) && self.at_most(&bound, &r.mul(r)?) == Some(true) {
                    return Some(ROOTED);
                }
            }
        }
        None
    }

    /// 平均をとる前の量が、形から 0 以上か
    fn nonnegative_value(&self, f: &Frac) -> bool {
        self.page.plainly(&f.0) && self.page.plainly(&f.1)
    }
}
