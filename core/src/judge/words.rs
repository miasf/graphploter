//! 大きさを決めない行列 $A,B\in M_n(\mathbb R)$ の文を、**積の順を保った語の計算**で決める。
//!
//! 行列の式を、行列の文字の語（順のある並び）の和で持つ（[`Val`]）。成分に直さないので、どの $n$ でも通用する。
//!
//! | 式 | 計算 |
//! |---|---|
//! | $(AB)^{-1}$・$(AB)^{\mathsf T}$ | 逆の順の積 |
//! | $\operatorname{tr}$ | 語を輪にして、巡回と転置で同じになるもののうち 1 つにそろえる |
//! | $\det$ | 語の行列式の積。$\det(cA)=c^n\det A$・$\det e^A=e^{\operatorname{tr}A}$・$\det(I+AB)=\det(I+BA)$ |
//! | $e^A$ | 交換するものどうしだけ $e^Ae^B=e^{A+B}$。$P^{-1}e^AP=e^{P^{-1}AP}$ |
//! | $\frac d{dt}$・$\lim_{t\to a}$ | 積の順を保った微分と、分子を $t$ で展開した値 |
//!
//! 仮定の等式は、語の書き直しの規則にする（[`Rules`]。重なりから出る等式も足す）。$XY=I$ なら $YX=I$（正方行列）、仮定の両辺のトレース・
//! 行列式・階数の等式も使う。数の文に残ったもの（$\lvert\det A\rvert=1$・階数の不等式）は、トレースなどを実数の文字に置いて今までの判定に渡す。
//!
//! 偽と言うのは、小さい整数の行列（2 次か、書いてある大きさ）を入れて、仮定が成り立ち、結論が崩れた組を見つけたときだけ。どちらでもなければ None

mod determinants;
mod roots;

use fieldnum::trees::CollectTree as _;
use std::cell::Cell;
use std::collections::BTreeMap;

use crate::exact::num::{self, Rat};
use crate::functions::Func;
use crate::parser::{BinOp, Chain, Constant, Expr, Formula, Rel, SetE};

/// 途中の語の数・書き直しの回数・規則の数の目安（超えたら「決められない」）
const WORDS: usize = 600;
const STEPS: usize = 4000;
const RULES: usize = 48;
/// 入れてみる組の数
const TRIES: usize = 12000;

/// 行列の因子 1 つ
#[derive(Clone, PartialEq, Eq, PartialOrd, Ord, Debug)]
struct Factor {
    base: Base,
    turned: bool,
    inverse: bool,
}

#[derive(Clone, PartialEq, Eq, PartialOrd, Ord, Debug)]
enum Base {
    Letter(String),
    /// 列ベクトル（$n\times1$）
    Vector(String),
    Exp(Val),
    /// 和の逆行列の、和（`inverse` はいつも true）
    Sum(Val),
    Adj(Val),
}

/// 数の因子
#[derive(Clone, PartialEq, Eq, PartialOrd, Ord, Debug)]
enum Scalar {
    Letter(String),
    /// 輪にした語のトレース
    Trace(Vec<Factor>),
    Det(Val),
    Rank(Val),
    /// 数の和（逆数・根号の中）
    Sum(Val),
    /// $c^n$（指数が大きさの文字など）
    Raised(Val, Val),
    Call(String, Val),
}

type Key = (Vec<(Scalar, i32)>, Vec<Factor>);

/// 項の和。`matrix` は値が行列か（0 はどちらでもよい）
#[derive(Clone, PartialEq, Eq, PartialOrd, Ord, Debug)]
struct Val {
    matrix: bool,
    words: BTreeMap<Key, Rat>,
}

/// 語の重さ（書き直しは、重い語を軽い語に）
fn weight(f: &[Factor]) -> usize {
    f.iter()
        .map(|f| {
            let base = match &f.base {
                Base::Letter(_) | Base::Vector(_) => 2,
                Base::Exp(_) | Base::Adj(_) => 5,
                Base::Sum(_) => 9,
            };
            base * if f.inverse { 4 } else { 1 } + usize::from(f.turned)
        })
        .sum()
}

fn order(a: &[Factor], b: &[Factor]) -> std::cmp::Ordering {
    weight(a).cmp(&weight(b)).then(a.len().cmp(&b.len())).then_with(|| a.cmp(b))
}

fn rat(a: i64) -> Rat {
    Rat::from(a)
}

impl Val {
    fn zero(matrix: bool) -> Val {
        Val { matrix, words: BTreeMap::new() }
    }

    fn word(matrix: bool, scalars: Vec<(Scalar, i32)>, factors: Vec<Factor>, by: Rat) -> Val {
        let mut words = BTreeMap::new();
        if by != Rat::ZERO {
            words.insert((scalars, factors), by);
        }
        Val { matrix, words }
    }

    fn number(c: Rat) -> Val {
        Val::word(false, Vec::new(), Vec::new(), c)
    }

    fn unit() -> Val {
        Val::word(true, Vec::new(), Vec::new(), Rat::ONE)
    }

    fn scalar(s: Scalar) -> Val {
        Val::word(false, vec![(s, 1)], Vec::new(), Rat::ONE)
    }

    fn factor(f: Factor) -> Val {
        Val::word(true, Vec::new(), vec![f], Rat::ONE)
    }

    fn letter(n: &str) -> Val {
        Val::factor(Factor { base: Base::Letter(n.into()), turned: false, inverse: false })
    }

    fn is_zero(&self) -> bool {
        self.words.is_empty()
    }

    fn put(&mut self, key: Key, by: Rat) {
        let now = self.words.remove(&key).unwrap_or(Rat::ZERO) + by;
        if now != Rat::ZERO {
            self.words.insert(key, now);
        }
    }

    fn plus(mut self, o: &Val) -> Option<Val> {
        if self.matrix != o.matrix && !self.is_zero() && !o.is_zero() {
            return None;
        }
        self.matrix |= o.matrix;
        for (k, c) in &o.words {
            self.put(k.clone(), c.clone());
        }
        (self.words.len() <= WORDS).then_some(self)
    }

    fn times_number(&self, c: &Rat) -> Val {
        if *c == Rat::ZERO {
            return Val::zero(self.matrix);
        }
        Val { matrix: self.matrix, words: self.words.iter().map(|(k, v)| (k.clone(), v * c)).collect_tree() }
    }

    fn minus(self, o: &Val) -> Option<Val> {
        self.plus(&o.times_number(&rat(-1)))
    }

    /// 文字の無い数なら、その数
    fn constant(&self) -> Option<Rat> {
        match self.words.len() {
            0 => Some(Rat::ZERO),
            1 => self.words.iter().next().filter(|((s, f), _)| s.is_empty() && f.is_empty()).map(|(_, c)| c.clone()),
            _ => None,
        }
    }

    fn single(&self) -> Option<(&Key, &Rat)> {
        if self.words.len() == 1 { self.words.iter().next() } else { None }
    }

    /// 中に出てくる因子・数の因子を、奥まで
    fn visit(&self, see: &mut dyn FnMut(Item)) {
        for (scalars, factors) in self.words.keys() {
            for (s, _) in scalars {
                see(Item::Scalar(s));
                match s {
                    Scalar::Letter(_) => {}
                    Scalar::Trace(w) => visit_word(w, see),
                    Scalar::Det(v) | Scalar::Rank(v) | Scalar::Sum(v) | Scalar::Call(_, v) => v.visit(see),
                    Scalar::Raised(a, b) => {
                        a.visit(see);
                        b.visit(see);
                    }
                }
            }
            visit_word(factors, see);
        }
    }

    fn mentions(&self, t: &str) -> bool {
        let mut hit = false;
        self.visit(&mut |i| hit |= matches!(i, Item::Scalar(Scalar::Letter(n)) if n == t));
        hit
    }
}

enum Item<'a> {
    Scalar(&'a Scalar),
    Factor(&'a Factor),
}

fn visit_word(w: &[Factor], see: &mut dyn FnMut(Item)) {
    for f in w {
        see(Item::Factor(f));
        match &f.base {
            Base::Letter(_) | Base::Vector(_) => {}
            Base::Exp(v) | Base::Sum(v) | Base::Adj(v) => v.visit(see),
        }
    }
}

/// 書き直しの規則: 語 → 式
#[derive(Default, Clone)]
struct Rules {
    list: Vec<(Vec<Factor>, Val)>,
    /// 正則と分かっている式
    regular: Vec<Val>,
    /// 0 でないと分かっている数
    nonzero: Vec<Scalar>,
    /// 仮定から出た、数の等式（= 0）
    scalars: Vec<Val>,
    /// 0 でないと分かっているベクトル
    apart: Vec<Factor>,
    /// 値の分かっている数
    known: Vec<(Scalar, Rat)>,
    /// 縦長かもしれない行列の文字（$(A^{\mathsf T}A)^{-1}$ を $A^{-1}A^{-\mathsf T}$ に分けない）
    tall: Vec<String>,
}

/// 計算の場: 行列の大きさ（文字か数）と規則
struct Calc {
    size: Val,
    rules: Rules,
    left: Cell<usize>,
}

impl Calc {
    fn new(size: Val) -> Calc {
        Calc { size, rules: Rules::default(), left: Cell::new(STEPS) }
    }

    /// ベクトルの規則を除いた計算の場
    fn square(&self) -> Calc {
        let mut out = Calc::new(self.size.clone());
        out.rules = self.rules.clone();
        out.rules.list.retain(|r| r.0.iter().all(|f| !matches!(f.base, Base::Vector(_))));
        out
    }

    fn step(&self) -> Option<()> {
        let n = self.left.get();
        self.left.set(n.checked_sub(1)?);
        Some(())
    }

    /// 規則の左の語を、書き直せる所が無くなるまで
    fn reduce(&self, v: &Val) -> Option<Val> {
        if self.rules.list.is_empty() || !v.matrix {
            return Some(v.clone());
        }
        let mut v = v.clone();
        'again: loop {
            for ((scalars, factors), c) in &v.words {
                for (from, to) in &self.rules.list {
                    let Some(at) = factors.windows(from.len()).position(|w| w == from.as_slice()) else { continue };
                    self.step()?;
                    let part = |f: &[Factor]| Val::word(true, Vec::new(), f.to_vec(), Rat::ONE);
                    let new = self.raw(&self.raw(&part(&factors[..at]), to)?, &part(&factors[at + from.len()..]))?;
                    let new = self.raw(&Val::word(false, scalars.clone(), Vec::new(), c.clone()), &new)?;
                    let key = (scalars.clone(), factors.clone());
                    v.words.remove(&key);
                    v = v.plus(&new)?;
                    continue 'again;
                }
            }
            return Some(v);
        }
    }

    fn mul(&self, a: &Val, b: &Val) -> Option<Val> {
        self.reduce(&self.raw(a, b)?)
    }

    /// 規則を使わない積
    fn raw(&self, a: &Val, b: &Val) -> Option<Val> {
        if a.words.len() * b.words.len() > WORDS {
            return None;
        }
        let mut out = Val::zero(a.matrix || b.matrix);
        for ((s, f), c) in &a.words {
            for ((t, g), d) in &b.words {
                self.step()?;
                let mut scalars = s.clone();
                t.iter().for_each(|(x, k)| gather(&mut scalars, x.clone(), *k));
                let mut factors = f.clone();
                for x in g {
                    self.push(&mut factors, &mut scalars, x.clone())?;
                }
                scalars.sort();
                out.put((scalars, factors), c * d);
            }
        }
        // 行ベクトルと列ベクトルの積は数
        let open = |v: &Val, turned: bool| v.words.keys().any(|(_, f)| f.iter().any(|f| matches!(f.base, Base::Vector(_)) && f.turned == turned));
        if out.matrix && out.words.keys().all(|(_, f)| f.is_empty()) && open(a, true) && open(b, false) {
            out.matrix = false;
        }
        (out.words.len() <= WORDS).then_some(out)
    }

    /// 値の分かっている数の因子に、値を入れる
    fn valued(&self, v: &Val) -> Option<Val> {
        if self.rules.known.is_empty() {
            return Some(v.clone());
        }
        let mut out = Val::zero(v.matrix);
        for ((s, f), c) in &v.words {
            let (mut c, mut rest) = (c.clone(), Vec::new());
            for (s, k) in s {
                match self.rules.known.iter().find(|x| x.0 == *s) {
                    Some((_, x)) if *k > 0 => (0..*k).for_each(|_| c *= x.clone()),
                    Some((_, x)) if *x != Rat::ZERO => (0..-*k).for_each(|_| c = c.clone() / x.clone()),
                    _ => rest.push((s.clone(), *k)),
                }
            }
            if c != Rat::ZERO {
                out.put((rest, f.clone()), c);
            }
        }
        Some(out)
    }

    /// 数の等式 $cS+d=0$ から、S の値。$\lvert u\rvert=1$ なら $u^{\mathsf T}u=1$
    fn learn(&mut self, v: &Val) {
        let flat = v.words.get(&(Vec::new(), Vec::new())).cloned().unwrap_or(Rat::ZERO);
        let rest: Vec<(&Key, &Rat)> = v.words.iter().filter(|((s, _), _)| !s.is_empty()).collect();
        let [((s, f), c)] = rest.as_slice() else { return };
        let ([(s, 1)], true) = (s.as_slice(), f.is_empty()) else { return };
        let value = rat(-1) * flat / (*c).clone();
        let mut put = |s: &Scalar, x: Rat| if !self.rules.known.iter().any(|k| k.0 == *s) { self.rules.known.push((s.clone(), x)) };
        match s {
            Scalar::Trace(_) | Scalar::Det(_) => put(s, value),
            Scalar::Call(n, x) if n == "sqrt" => {
                if let Some(((t, _), c)) = x.single() {
                    if let [(t @ Scalar::Trace(_), 1)] = t.as_slice() {
                        put(t, value.clone() * value.clone() / c.clone());
                    }
                }
            }
            _ => {}
        }
    }

    fn tall(&self, w: &[Factor]) -> bool {
        !self.rules.tall.is_empty() && w.iter().any(|f| matches!(&f.base, Base::Letter(n) if self.rules.tall.contains(n)))
    }

    /// 規則で $ax=\mu x$ となる μ
    fn eigen(&self, a: &Val, x: &Factor) -> Option<Val> {
        let v = self.mul(a, &Val::factor(x.clone()))?;
        v.words.keys().all(|(_, f)| f.len() == 1 && f[0] == *x).then(|| Val { matrix: false, words: v.words.into_iter().map(|((s, _), c)| ((s, Vec::new()), c)).collect_tree() })
    }

    /// 0 でないと分かっている数の積か
    fn nonzero(&self, s: &[(Scalar, i32)]) -> bool {
        s.iter().all(|(s, _)| self.rules.nonzero.contains(s) || matches!(s, Scalar::Call(f, _) if f == "exp"))
    }

    /// 語の終わりの $(W)^{-1}W$・$W(W)^{-1}$（W は縦長の行列の入った語）を消す
    fn closed(&self, word: &mut Vec<Factor>) {
        if self.rules.tall.is_empty() {
            return;
        }
        let own = |f: &Factor| match &f.base {
            Base::Sum(v) if f.inverse && !f.turned => v.single().filter(|((s, _), c)| s.is_empty() && **c == Rat::ONE).map(|((_, w), _)| w.clone()),
            _ => None,
        };
        let n = word.len();
        for k in 0..n {
            let Some(w) = own(&word[k]) else { continue };
            if k + 1 + w.len() == n && word[k + 1..] == w[..] {
                word.truncate(k);
                return;
            }
            if k + 1 == n && k >= w.len() && word[k - w.len()..k] == w[..] {
                word.truncate(k - w.len());
                return;
            }
        }
    }

    fn commute(&self, a: &Val, b: &Val) -> bool {
        (|| Some(self.mul(a, b)?.minus(&self.mul(b, a)?)?.is_zero()))().unwrap_or(false)
    }

    /// 語の終わりに因子を足す: $AA^{-1}$ を消し、交換する $e^A$ を後ろへまとめる
    fn push(&self, word: &mut Vec<Factor>, scalars: &mut Vec<(Scalar, i32)>, f: Factor) -> Option<()> {
        self.step()?;
        match (word.last(), &f.base) {
            (Some(g), _) if g.base == f.base && g.turned == f.turned && g.inverse != f.inverse => {
                word.pop();
            }
            (Some(Factor { base: Base::Exp(a), .. }), Base::Exp(b)) if self.commute(a, b) => {
                let sum = self.exp(&a.clone().plus(b)?)?;
                // 有限の和になる（何乗かで 0 の）ときは、まとめない
                match sum.single() {
                    Some(((s, g), c)) if *c == Rat::ONE => {
                        word.pop();
                        s.iter().for_each(|(x, k)| gather(scalars, x.clone(), *k));
                        word.extend(g.iter().cloned());
                    }
                    _ => word.push(f),
                }
            }
            (Some(Factor { base: Base::Exp(a), .. }), base) if !matches!(base, Base::Exp(_) | Base::Vector(_)) && self.commute(a, &Val::factor(f.clone())) => {
                let e = word.pop()?;
                self.push(word, scalars, f)?;
                self.push(word, scalars, e)?;
            }
            // 固有ベクトル: ax = μx なら eᵃx = e^μ x
            (Some(Factor { base: Base::Exp(a), .. }), Base::Vector(_)) if !f.turned && !self.rules.list.is_empty() && self.eigen(a, &f).is_some() => {
                let value = self.call("exp", &self.eigen(a, &f)?)?;
                word.pop();
                let ((s, _), _) = value.single()?;
                s.iter().for_each(|(x, k)| gather(scalars, x.clone(), *k));
                self.push(word, scalars, f)?;
            }
            // xᵀ…y は 1 × 1 なので、数の因子へ
            (_, Base::Vector(_)) if !f.turned && word.iter().any(|g| matches!(g.base, Base::Vector(_)) && g.turned) => {
                let at = word.iter().rposition(|g| matches!(g.base, Base::Vector(_)) && g.turned)?;
                let mut ring = word.split_off(at);
                ring.push(f);
                gather(scalars, Scalar::Trace(spun(&ring)), 1);
            }
            // A adj A = adj A A = (det A) I
            (Some(g), _) if adjoint(g, &f) || adjoint(&f, g) => {
                let g = word.pop()?;
                let of = if matches!(f.base, Base::Adj(_)) { g } else { f };
                let d = self.det(&Val::factor(Factor { turned: false, ..of }))?;
                let ((s, _), _) = d.single()?;
                s.iter().for_each(|(x, k)| gather(scalars, x.clone(), *k));
            }
            _ => {
                word.push(f);
                self.closed(word);
            }
        }
        Some(())
    }

    /// $e^v$
    fn exp(&self, v: &Val) -> Option<Val> {
        let v = self.reduce(v)?;
        if v.is_zero() {
            return Some(Val::unit());
        }
        // e^{cI + N} = e^c e^N
        let (flat, rest): (Vec<_>, Vec<_>) = v.words.clone().into_iter().partition(|((_, f), _)| f.is_empty());
        if !flat.is_empty() {
            let c = Val { matrix: false, words: flat.into_iter().collect_tree() };
            return self.mul(&self.call("exp", &c)?, &self.exp(&Val { matrix: true, words: rest.into_iter().collect_tree() })?);
        }
        // 何乗かで 0 になれば、有限の和
        let (mut sum, mut term) = (Val::unit(), Val::unit());
        if !self.rules.list.is_empty() {
            for k in 1..=6 {
                term = self.mul(&term, &v)?.times_number(&(Rat::ONE / rat(k)));
                if term.is_zero() {
                    return Some(sum);
                }
                if term.words.len() > 24 {
                    break;
                }
                sum = sum.plus(&term)?;
            }
        }
        // v² = μv なら e^v = I + (e^μ − 1)/μ · v、v² = −s²I なら cos s · I + sin s / s · v
        if !self.rules.list.is_empty() {
            let square = self.mul(&v, &v)?;
            let number = |s: Vec<(Scalar, i32)>, c: Rat| Val::word(false, s, Vec::new(), c);
            let ((s, f), c) = v.words.iter().next()?;
            let same = square.words.iter().find(|((_, g), _)| g == f);
            if let Some(((t, _), d)) = same.filter(|_| !f.is_empty()) {
                let mut by = t.clone();
                s.iter().for_each(|(x, k)| gather(&mut by, x.clone(), -k));
                let by = number(by, d.clone() / c.clone());
                if self.raw(&by, &v)? == square {
                    let over = self.mul(&self.call("exp", &by)?.minus(&Val::number(Rat::ONE))?, &self.inverse(&by)?)?;
                    return Val::unit().plus(&self.mul(&over, &v)?);
                }
            }
            if let Some(((t, g), d)) = square.single().filter(|((t, g), d)| g.is_empty() && **d == -Rat::ONE && t.iter().all(|x| x.1 % 2 == 0)) {
                let _ = (g, d);
                let angle = number(t.iter().map(|(x, k)| (x.clone(), k / 2)).collect(), Rat::ONE);
                let over = self.mul(&self.call("sin", &angle)?, &self.inverse(&angle)?)?;
                return self.mul(&self.call("cos", &angle)?, &Val::unit())?.plus(&self.mul(&over, &v)?);
            }
        }
        // e^{P⁻¹XP} = P⁻¹ e^X P
        if let Some(((_, f), _)) = v.words.iter().next() {
            if f.len() >= 3 {
                let (first, last) = (Val::factor(f[0].clone()), self.inverse(&Val::factor(f[0].clone()))?);
                let inner = self.mul(&self.mul(&last, &v)?, &first)?;
                let long = |v: &Val| v.words.keys().map(|k| k.1.len()).sum::<usize>();
                if long(&inner) < long(&v) {
                    return self.mul(&self.mul(&first, &self.exp(&inner)?)?, &last);
                }
            }
        }
        Some(Val::factor(Factor { base: Base::Exp(v), turned: false, inverse: false }))
    }

    fn call(&self, name: &str, v: &Val) -> Option<Val> {
        if v.matrix {
            return None;
        }
        if v.is_zero() {
            match name {
                "exp" | "cos" => return Some(Val::number(Rat::ONE)),
                "sin" => return Some(Val::zero(false)),
                _ => {}
            }
        }
        Some(Val::scalar(Scalar::Call(name.into(), v.clone())))
    }

    fn turned(&self, v: &Val) -> Option<Val> {
        if !v.matrix {
            return Some(v.clone());
        }
        let mut out = Val::zero(true);
        for ((s, f), c) in &v.words {
            let mut word = Val::word(true, s.clone(), Vec::new(), c.clone());
            for f in f.iter().rev() {
                let one = match &f.base {
                    Base::Exp(a) => self.exp(&self.turned(a)?)?,
                    Base::Sum(a) => self.inverse(&self.turned(a)?)?,
                    Base::Adj(a) => Val::factor(Factor { base: Base::Adj(self.turned(a)?), ..f.clone() }),
                    _ => Val::factor(Factor { turned: !f.turned, ..f.clone() }),
                };
                word = self.mul(&word, &one)?;
            }
            // xᵀAy の転置は数
            if out.is_zero() && !word.is_zero() {
                out.matrix = word.matrix;
            }
            out = out.plus(&word)?;
        }
        self.reduce(&out)
    }

    fn inverse(&self, v: &Val) -> Option<Val> {
        let v = self.reduce(v)?;
        if v.is_zero() {
            return None;
        }
        if !v.matrix {
            if let Some(((s, _), c)) = v.single() {
                return Some(Val::word(false, s.iter().map(|(s, k)| (s.clone(), -k)).collect(), Vec::new(), Rat::ONE / c.clone()));
            }
            // 先頭の係数を 1 に
            let (_, lead) = v.words.iter().next()?;
            let (lead, one) = (lead.clone(), Rat::ONE);
            let v = v.times_number(&(one.clone() / lead.clone()));
            return Some(Val::word(false, vec![(Scalar::Sum(v), -1)], Vec::new(), one / lead));
        }
        if let Some(((s, f), c)) = v.single() {
            let mut out = Val::word(true, s.iter().map(|(s, k)| (s.clone(), -k)).collect(), Vec::new(), Rat::ONE / c.clone());
            // 縦長の行列の入った $A^{\mathsf T}A$ の逆行列は、分けない
            if self.tall(f) {
                let whole = f.len() > 1 && !f.iter().any(|f| matches!(f.base, Base::Vector(_)));
                let one = Val::word(true, Vec::new(), f.clone(), Rat::ONE);
                return whole.then(|| self.raw(&out, &Val::factor(Factor { base: Base::Sum(one), turned: false, inverse: true }))).flatten();
            }
            for f in f.iter().rev() {
                let one = match &f.base {
                    Base::Vector(_) => return None,
                    Base::Exp(a) => self.exp(&a.times_number(&rat(-1)))?,
                    Base::Sum(a) => a.clone(),
                    _ => Val::factor(Factor { inverse: !f.inverse, ..f.clone() }),
                };
                out = self.mul(&out, &one)?;
            }
            return Some(out);
        }
        // 両端の共通の因子: (AB + AC)⁻¹ = (B + C)⁻¹A⁻¹
        if let Some((f, rest)) = common(&v, true) {
            return self.mul(&self.inverse(&rest)?, &self.inverse(&Val::factor(f))?);
        }
        if let Some((f, rest)) = common(&v, false) {
            return self.mul(&self.inverse(&Val::factor(f))?, &self.inverse(&rest)?);
        }
        let lead = v.words.iter().next()?.1.clone();
        let one = Rat::ONE;
        let v = v.times_number(&(one.clone() / lead.clone()));
        Some(Val::factor(Factor { base: Base::Sum(v), turned: false, inverse: true }).times_number(&(one / lead)))
    }

    fn power(&self, v: &Val, k: i32) -> Option<Val> {
        if k.abs() > 12 {
            return None;
        }
        let base = if k < 0 { self.inverse(v)? } else { v.clone() };
        let one = if v.matrix { Val::unit() } else { Val::number(Rat::ONE) };
        (0..k.abs()).try_fold(one, |a, _| self.mul(&a, &base))
    }

    /// $a^b$（b は大きさの文字など、数でないもの）。数の因子ごとに分ける
    fn raised(&self, a: &Val, b: &Val) -> Option<Val> {
        if a.matrix || b.matrix {
            return None;
        }
        if let Some(k) = b.constant() {
            let k = i32::try_from(num::as_int(&k)?).ok()?;
            return self.power(a, k);
        }
        let Some(((s, _), c)) = a.single() else {
            return Some(Val::scalar(Scalar::Raised(a.clone(), b.clone())));
        };
        let mut out = Val::number(Rat::ONE);
        for (s, k) in s {
            let one = Val::word(false, vec![(s.clone(), 1)], Vec::new(), Rat::ONE);
            out = self.mul(&out, &self.power(&Val::scalar(Scalar::Raised(one, b.clone())), *k)?)?;
        }
        if *c != Rat::ONE {
            out = self.mul(&out, &Val::scalar(Scalar::Raised(Val::number(c.clone()), b.clone())))?;
        }
        Some(out)
    }

    fn trace(&self, v: &Val) -> Option<Val> {
        let v = self.reduce(v)?;
        if !v.matrix && !v.is_zero() {
            return None;
        }
        let mut out = Val::zero(false);
        for ((s, f), c) in &v.words {
            let by = Val::word(false, s.clone(), Vec::new(), c.clone());
            out = out.plus(&self.mul(&by, &self.ring(f)?)?)?;
        }
        Some(out)
    }

    /// 語 1 つのトレース
    fn ring(&self, f: &[Factor]) -> Option<Val> {
        if self.tall(f) {
            return None;
        }
        if f.is_empty() {
            return Some(self.size.clone());
        }
        // 回すと短くなる（書き直せる）なら、そちらを
        for k in 0..f.len() {
            let turn: Vec<Factor> = f[k..].iter().chain(&f[..k]).cloned().collect();
            let v = turn.iter().try_fold(Val::unit(), |a, x| self.mul(&a, &Val::factor(x.clone())))?;
            // tr(uvᵀ) = vᵀu
            if !v.matrix {
                return Some(v);
            }
            let light = |v: &Val| v.words.keys().all(|(s, g)| s.is_empty() && order(g, f).is_lt());
            if v.is_zero() || light(&v) {
                return self.trace(&v);
            }
            // 数の因子（xᵀAx）になったとき
            if v.words.keys().any(|(s, _)| !s.is_empty()) {
                return self.trace(&v);
            }
        }
        Some(Val::scalar(Scalar::Trace(spun(f))))
    }

    fn det(&self, v: &Val) -> Option<Val> {
        let v = self.reduce(v)?;
        if !v.matrix && !v.is_zero() {
            return None;
        }
        if v.is_zero() {
            return Some(Val::zero(false));
        }
        if v.words.keys().any(|(_, f)| self.tall(f)) {
            return None;
        }
        if let Some(((s, f), c)) = v.single() {
            let mut out = self.raised(&Val::word(false, s.clone(), Vec::new(), c.clone()), &self.size)?;
            for f in f {
                let one = match &f.base {
                    Base::Vector(_) => return None,
                    Base::Letter(_) => Val::scalar(Scalar::Det(Val::factor(Factor { turned: false, inverse: false, ..f.clone() }))),
                    Base::Exp(a) => self.call("exp", &self.trace(a)?)?,
                    Base::Sum(a) => self.det(a)?,
                    Base::Adj(a) => self.raised(&self.det(a)?, &self.size.clone().plus(&Val::number(rat(-1)))?)?,
                };
                out = self.mul(&out, &if f.inverse { self.inverse(&one)? } else { one })?;
            }
            return Some(out);
        }
        // det(I + uvᵀ) = 1 + vᵀu
        if let (2, Some(_)) = (v.words.len(), v.words.get(&(Vec::new(), Vec::new())).filter(|c| **c == Rat::ONE)) {
            let mut w = v.clone();
            w.words.remove(&(Vec::new(), Vec::new()));
            if w.words.keys().all(|(_, f)| f.iter().any(|f| matches!(f.base, Base::Vector(_)) && f.turned)) {
                return Val::number(Rat::ONE).plus(&self.trace(&w)?);
            }
        }
        for left in [true, false] {
            if let Some((f, rest)) = common(&v, left) {
                return self.mul(&self.det(&Val::factor(f))?, &self.det(&rest)?);
            }
        }
        // 1 つの語 w の多項式: det p(XY) = det p(YX)
        let mut v = v;
        let shortest = v.words.keys().map(|k| &k.1).filter(|f| !f.is_empty()).min_by_key(|f| f.len())?.clone();
        let powers: Option<Vec<usize>> = v.words.keys().map(|(_, f)| (f.len() % shortest.len() == 0 && f.chunks(shortest.len()).all(|c| c == shortest.as_slice())).then_some(f.len() / shortest.len())).collect();
        if let Some(powers) = powers {
            let turn = |k: usize| -> Option<Val> {
                let w: Vec<Factor> = shortest[k..].iter().chain(&shortest[..k]).cloned().collect();
                w.iter().try_fold(Val::unit(), |a, x| self.mul(&a, &Val::factor(x.clone())))
            };
            let size = |v: &Val| v.words.keys().map(|k| weight(&k.1)).max().unwrap_or(0);
            let best = (0..shortest.len()).map(turn).collect::<Option<Vec<_>>>()?.into_iter().min_by(|a, b| size(a).cmp(&size(b)).then_with(|| a.cmp(b)))?;
            let mut out = Val::zero(true);
            for (k, ((s, _), c)) in powers.into_iter().zip(&v.words) {
                out = out.plus(&self.mul(&Val::word(false, s.clone(), Vec::new(), c.clone()), &self.power(&best, i32::try_from(k).ok()?)?)?)?;
            }
            if out.words.len() < 2 {
                return self.det(&out);
            }
            v = out;
        }
        v = v.clone().min(self.turned(&v)?);
        // 先頭の係数を正に
        let minus = v.words.values().next().is_some_and(|c| *c < Rat::ZERO);
        if minus {
            let sign = self.raised(&Val::number(rat(-1)), &self.size)?;
            return self.mul(&sign, &Val::scalar(Scalar::Det(v.times_number(&rat(-1)))));
        }
        Some(Val::scalar(Scalar::Det(v)))
    }

    fn regular(&self, f: &Factor) -> bool {
        f.inverse || matches!(f.base, Base::Exp(_)) || self.rules.regular.contains(&Val::factor(Factor { turned: false, ..f.clone() }))
    }

    /// 階数。両端の正則な因子は外す
    fn rank(&self, v: &Val) -> Option<Val> {
        let mut v = self.reduce(v)?;
        if v.is_zero() {
            return Some(Val::zero(false));
        }
        if !v.matrix || v.words.keys().any(|(_, f)| self.tall(f)) {
            return None;
        }
        for left in [true, false] {
            while let Some((f, rest)) = common(&v, left).filter(|(f, _)| self.regular(f)) {
                let _ = f;
                v = rest;
            }
        }
        if let Some(((s, f), _)) = v.single().map(|(k, c)| (k.clone(), c)) {
            if !s.is_empty() {
                return None;
            }
            if f.is_empty() {
                return Some(self.size.clone());
            }
            v = Val::word(true, s, f.clone(), Rat::ONE);
            // rank(WᵀW) = rank W（実数の行列）
            if f.len() % 2 == 0 {
                let (a, b) = f.split_at(f.len() / 2);
                let (a, b) = (Val::word(true, Vec::new(), a.to_vec(), Rat::ONE), Val::word(true, Vec::new(), b.to_vec(), Rat::ONE));
                if self.turned(&a)? == b {
                    return self.rank(&b);
                }
            }
        }
        Some(Val::scalar(Scalar::Rank(v.clone().min(self.turned(&v)?))))
    }

    /// 文字 t についての微分
    fn slope(&self, v: &Val, t: &str) -> Option<Val> {
        let mut out = Val::zero(v.matrix);
        for ((s, f), c) in &v.words {
            for k in 0..s.len() {
                let d = self.scalar_slope(&s[k].0, t)?;
                if d.is_zero() {
                    continue;
                }
                let mut rest = s.clone();
                let p = rest[k].1;
                rest[k].1 -= 1;
                rest.retain(|r| r.1 != 0);
                let rest = Val::word(v.matrix, rest, f.clone(), c * rat(i64::from(p)));
                out = out.plus(&self.mul(&d, &rest)?)?;
            }
            for k in 0..f.len() {
                let part = |f: &[Factor]| Val::word(true, Vec::new(), f.to_vec(), Rat::ONE);
                let d = match &f[k].base {
                    Base::Letter(_) | Base::Vector(_) => continue,
                    Base::Exp(a) => {
                        let d = self.slope(a, t)?;
                        if d.is_zero() {
                            continue;
                        }
                        if !self.commute(a, &d) {
                            return None;
                        }
                        self.mul(&d, &part(&f[k..=k]))?
                    }
                    Base::Sum(a) => {
                        let own = part(&f[k..=k]);
                        self.mul(&self.mul(&own, &self.slope(a, t)?)?, &own)?.times_number(&rat(-1))
                    }
                    Base::Adj(a) if a.mentions(t) => return None,
                    Base::Adj(_) => continue,
                };
                let whole = self.mul(&self.mul(&part(&f[..k]), &d)?, &part(&f[k + 1..]))?;
                out = out.plus(&self.mul(&Val::word(false, s.clone(), Vec::new(), c.clone()), &whole)?)?;
            }
        }
        Some(out)
    }

    fn scalar_slope(&self, s: &Scalar, t: &str) -> Option<Val> {
        let whole = Val::scalar(s.clone());
        if !whole.mentions(t) {
            return Some(Val::zero(false));
        }
        match s {
            Scalar::Letter(_) => Some(Val::number(Rat::ONE)),
            Scalar::Trace(w) => self.trace(&self.slope(&Val::word(true, Vec::new(), w.clone(), Rat::ONE), t)?),
            Scalar::Det(a) => self.mul(&whole, &self.trace(&self.mul(&self.inverse(a)?, &self.slope(a, t)?)?)?),
            Scalar::Rank(_) => None,
            Scalar::Sum(a) => self.slope(a, t),
            Scalar::Raised(a, b) if !b.mentions(t) => self.mul(&self.mul(b, &whole)?, &self.mul(&self.inverse(a)?, &self.slope(a, t)?)?),
            Scalar::Raised(..) => None,
            Scalar::Call(f, a) => {
                let outer = match f.as_str() {
                    "exp" => whole,
                    "sin" => self.call("cos", a)?,
                    "cos" => self.call("sin", a)?.times_number(&rat(-1)),
                    "ln" => self.inverse(a)?,
                    "sqrt" => self.inverse(&whole)?.times_number(&(Rat::ONE / rat(2))),
                    _ => return None,
                };
                self.mul(&outer, &self.slope(a, t)?)
            }
        }
    }

    /// 文字 t に値を入れて、計算し直す
    fn put(&self, v: &Val, t: &str, x: &Val) -> Option<Val> {
        if !v.mentions(t) {
            return Some(v.clone());
        }
        let mut out = Val::zero(v.matrix);
        for ((s, f), c) in &v.words {
            let mut word = Val::word(v.matrix, Vec::new(), Vec::new(), c.clone());
            for (s, k) in s {
                let one = match s {
                    Scalar::Letter(n) if n == t => x.clone(),
                    Scalar::Letter(_) => Val::scalar(s.clone()),
                    Scalar::Trace(w) => self.trace(&self.put(&Val::word(true, Vec::new(), w.clone(), Rat::ONE), t, x)?)?,
                    Scalar::Det(a) => self.det(&self.put(a, t, x)?)?,
                    Scalar::Rank(a) => self.rank(&self.put(a, t, x)?)?,
                    Scalar::Sum(a) => self.put(a, t, x)?,
                    Scalar::Raised(a, b) => self.raised(&self.put(a, t, x)?, &self.put(b, t, x)?)?,
                    Scalar::Call(n, a) => self.call(n, &self.put(a, t, x)?)?,
                };
                word = self.mul(&word, &self.power(&one, *k)?)?;
            }
            for f in f {
                let one = match &f.base {
                    Base::Letter(_) | Base::Vector(_) => Val::factor(f.clone()),
                    Base::Exp(a) => self.exp(&self.put(a, t, x)?)?,
                    Base::Sum(a) => self.inverse(&self.put(a, t, x)?)?,
                    Base::Adj(a) => Val::factor(Factor { base: Base::Adj(self.put(a, t, x)?), ..f.clone() }),
                };
                word = self.mul(&word, &one)?;
            }
            out = out.plus(&word)?;
        }
        Some(out)
    }

    /// $\lim_{t\to a}v$: 分母の $t-a$ のべきを払って、分子の微分の値で
    fn limit(&self, v: &Val, t: &str, a: &Val) -> Option<Val> {
        let shifted = if a.is_zero() { v.clone() } else { self.put(v, t, &Val::scalar(Scalar::Letter(t.into())).plus(a)?)? };
        let own = Scalar::Letter(t.into());
        // 分母が t のほかの式なら、値がある所だけ
        let low = shifted.words.keys().map(|(s, _)| s.iter().find(|(s, _)| *s == own).map_or(0, |s| s.1)).min().unwrap_or(0).min(0);
        let zero = Val::zero(false);
        if low < -4 {
            return None;
        }
        let mut top = self.mul(&shifted, &Val::word(false, if low == 0 { Vec::new() } else { vec![(own, -low)] }, Vec::new(), Rat::ONE))?;
        let mut by = Rat::ONE;
        for k in 1..=-low {
            if !self.put(&top, t, &zero)?.is_zero() {
                return None;
            }
            top = self.slope(&top, t)?;
            by = by / rat(i64::from(k));
        }
        Some(self.put(&top, t, &zero)?.times_number(&by))
    }

    // ---- 仮定 ----

    /// 列ベクトルの等式 $w=0$ の、平方 $w^{\mathsf T}w$（1 つのベクトルの数の倍のとき）
    fn measured(&self, d: &Val) -> Option<Val> {
        let word = &d.words.keys().next()?.1;
        if !d.words.keys().all(|k| k.1 == *word) || word.last().is_none_or(|f| !matches!(f.base, Base::Vector(_)) || f.turned) {
            return None;
        }
        let w = Val::word(true, Vec::new(), word.clone(), Rat::ONE);
        let square = self.raw(&self.turned(&w)?, d)?;
        square.words.keys().all(|k| k.1.is_empty()).then_some(Val { matrix: false, words: square.words })
    }

    /// 正則と分かっていれば、覚える
    fn known_regular(&mut self, v: &Val) {
        if let Some(((s, f), _)) = v.single() {
            // 積が正則なら、どの因子も正則（正方行列）
            if s.is_empty() {
                for f in f {
                    let one = Val::factor(Factor { turned: false, inverse: false, ..f.clone() });
                    if !matches!(f.base, Base::Vector(_)) && !self.rules.regular.contains(&one) {
                        self.rules.regular.push(one);
                    }
                }
                return;
            }
        }
        if !self.rules.regular.contains(v) {
            self.rules.regular.push(v.clone());
        }
    }

    /// 仮定 $d=0$（行列）を規則に
    fn assume(&mut self, d: Val) -> Option<()> {
        let mut waiting = vec![d];
        let mut seen = 0;
        while let Some(d) = waiting.pop() {
            seen += 1;
            if seen > 4 * RULES || self.rules.list.len() >= RULES {
                break;
            }
            let Some(mut d) = self.reduce(&d) else { continue };
            // 正則な因子は、端から外せる
            for left in [true, false] {
                while let Some((_, rest)) = common(&d, left).filter(|(f, _)| self.regular(f)) {
                    d = rest;
                }
            }
            if d.is_zero() {
                continue;
            }
            // 0 = 1 は矛盾なので、数の等式として残す
            if !d.matrix {
                if !self.rules.scalars.contains(&d) && self.rules.scalars.len() < RULES {
                    self.rules.scalars.push(d);
                }
                continue;
            }
            let lead = d.words.keys().max_by(|a, b| order(&a.1, &b.1))?.clone();
            let same = d.words.keys().filter(|k| k.1 == lead.1).count();
            // $\lambda w=\dots$ も、λ ≠ 0 と分かっていれば
            if same > 1 || weight(&lead.1) > 60 || !lead.0.is_empty() && !self.nonzero(&lead.0) {
                // (λ−μ)x = 0 の、x との内積
                if let Some(v) = self.measured(&d).filter(|v| !self.rules.scalars.contains(v) && self.rules.scalars.len() < RULES) {
                    self.rules.scalars.push(v);
                }
                continue;
            }
            let c = d.words.remove(&lead)?;
            let mut to = d.times_number(&(rat(-1) / c));
            if !lead.0.is_empty() {
                let by = Val::word(false, lead.0.iter().map(|(s, k)| (s.clone(), -k)).collect(), Vec::new(), Rat::ONE);
                to = self.raw(&by, &to)?;
            }
            let from = lead.1;
            // 全部の行列が 0 になる仮定は、使わない
            if from.is_empty() {
                continue;
            }
            // w = cI: 回した語も cI で、因子の逆行列は残りの語
            if let (Some(c), false) = (Val { matrix: false, ..to.clone() }.constant().filter(|c| *c != Rat::ZERO), from.iter().any(|f| matches!(f.base, Base::Vector(_)))) {
                self.known_regular(&Val::word(true, Vec::new(), from.clone(), Rat::ONE));
                for k in 0..from.len() {
                    let turn: Vec<Factor> = from[k..].iter().chain(&from[..k]).cloned().collect();
                    waiting.push(Val::word(true, Vec::new(), turn.clone(), Rat::ONE).minus(&Val::unit().times_number(&c))?);
                    if let Some(i) = self.inverse(&Val::factor(turn[0].clone())).filter(|_| turn.len() > 1 || turn[0].inverse) {
                        waiting.push(i.minus(&Val::word(true, Vec::new(), turn[1..].to_vec(), Rat::ONE / c.clone()))?);
                    } else if turn.len() == 1 && !turn[0].inverse {
                        waiting.push(self.inverse(&Val::factor(turn[0].clone()))?.minus(&Val::unit().times_number(&(Rat::ONE / c.clone())))?);
                    }
                }
            }
            // f R + cI = O なら f は正則で、f⁻¹ = −R/c（正方行列）
            let whole = Val::word(true, Vec::new(), from.clone(), Rat::ONE).minus(&to)?;
            if let Some(c) = whole.words.get(&(Vec::new(), Vec::new())).cloned() {
                let mut rest = whole.clone();
                rest.words.remove(&(Vec::new(), Vec::new()));
                for left in [true, false] {
                    if let Some((f, r)) = common(&rest, left).filter(|(f, _)| matches!(f.base, Base::Letter(_)) && !f.inverse) {
                        self.known_regular(&Val::factor(Factor { turned: false, ..f.clone() }));
                        let i = self.inverse(&Val::factor(f))?;
                        waiting.push(i.plus(&r.times_number(&(Rat::ONE / c.clone())))?);
                    }
                }
            }
            // XY + aX + bY + c = O なら (X + b)(Y + a) = (ab − c)I。右辺が 0 でなければ、X + b と Y + a は交換する
            waiting.extend(swapped(&whole));
            // 転置した等式
            let whole = Val::word(true, Vec::new(), from.clone(), Rat::ONE).minus(&to)?;
            if let Some(t) = self.turned(&whole) {
                waiting.push(t);
            }
            // 正則な文字の逆行列で挟んだ等式
            for r in self.rules.regular.clone() {
                // 列ベクトルの等式は、左からだけ
                if from.last().is_some_and(|f| matches!(f.base, Base::Vector(_)) && !f.turned) {
                    if let Some(i) = self.inverse(&r).filter(|_| r.single().is_some_and(|((_, f), _)| f.len() == 1 && from.first() == f.first())) {
                        waiting.extend(self.raw(&i, &whole));
                    }
                    continue;
                }
                let used = r.single().is_some_and(|((_, f), _)| from.iter().any(|g| f.first().is_some_and(|h| g.base == h.base)));
                // 端に r⁻¹ のある語があれば、r を掛けて払った等式も
                if let Some(((_, f), _)) = r.single().filter(|((_, f), _)| f.len() == 1) {
                    let undone = Factor { inverse: true, ..f[0].clone() };
                    if whole.words.keys().any(|(_, w)| w.last() == Some(&undone)) {
                        waiting.extend(self.raw(&whole, &r));
                    }
                    if whole.words.keys().any(|(_, w)| w.first() == Some(&undone)) {
                        waiting.extend(self.raw(&r, &whole));
                    }
                }
                if let Some(i) = used.then(|| self.inverse(&r)).flatten() {
                    if let Some(v) = self.raw(&i, &whole).and_then(|v| self.raw(&v, &i)) {
                        waiting.push(v);
                    }
                    // Aᵀ = A なら (A⁻¹)ᵀ = A⁻¹
                    let mixed = |t: bool| whole.words.keys().any(|(_, w)| w.len() == 1 && w[0].turned == t && !w[0].inverse && r.single().is_some_and(|((_, f), _)| f.len() == 1 && f[0].base == w[0].base));
                    if mixed(true) && mixed(false) {
                        waiting.extend(self.turned(&i).and_then(|t| self.raw(&t, &whole)).and_then(|v| self.raw(&v, &i)));
                    }
                }
            }
            // 前からの規則との重なり
            let add = (from, to);
            for old in self.rules.list.clone().iter().chain(std::iter::once(&add)) {
                for (a, b) in [(&add, old), (old, &add)] {
                    for k in 1..a.0.len().min(b.0.len()) {
                        if a.0[a.0.len() - k..] == b.0[..k] {
                            let part = |f: &[Factor]| Val::word(true, Vec::new(), f.to_vec(), Rat::ONE);
                            let (x, y) = (self.raw(&a.1, &part(&b.0[k..])), self.raw(&part(&a.0[..a.0.len() - k]), &b.1));
                            if let (Some(x), Some(y)) = (x, y) {
                                waiting.push(x.minus(&y)?);
                            }
                        }
                    }
                }
            }
            // 新しい規則で書き直せる前の規則は、入れ直す
            let hit = |f: &[Factor]| f.windows(add.0.len()).any(|w| w == add.0.as_slice());
            let (again, keep): (Vec<_>, Vec<_>) = std::mem::take(&mut self.rules.list).into_iter().partition(|r| hit(&r.0));
            self.rules.list = keep;
            for (f, t) in again {
                waiting.push(Val::word(true, Vec::new(), f, Rat::ONE).minus(&t)?);
            }
            self.rules.list.push(add);
            // 短い等式から
            waiting.sort_by_key(|v| std::cmp::Reverse(v.words.keys().map(|k| weight(&k.1)).max().unwrap_or(0)));
        }
        Some(())
    }
}

/// $XY+aX+bY+cI=O$（X・Y は文字、$ab\ne c$）なら $YX+aX+bY+cI=O$
fn swapped(v: &Val) -> Option<Val> {
    let (key, one) = v.words.iter().find(|((s, f), _)| s.is_empty() && f.len() == 2 && f[0] != f[1] && f.iter().all(|f| matches!(f.base, Base::Letter(_))))?;
    let (key, one) = (key.clone(), one.clone());
    let (x, y) = (key.1[0].clone(), key.1[1].clone());
    let at = |f: &[Factor]| v.words.get(&(Vec::new(), f.to_vec())).cloned().unwrap_or(Rat::ZERO) / one.clone();
    let (a, b, c) = (at(&[x.clone()]), at(&[y.clone()]), at(&[]));
    let known = 1 + [&a, &b, &c].iter().filter(|c| ***c != Rat::ZERO).count();
    if known != v.words.len() || v.words.len() < 3 || a * b == c {
        return None;
    }
    let mut out = v.clone();
    out.words.remove(&key);
    out.words.insert((Vec::new(), vec![y, x]), one);
    Some(out)
}

/// `a` が文字 1 つの行列で、`b` がその余因子行列か
fn adjoint(a: &Factor, b: &Factor) -> bool {
    !a.inverse && !b.inverse && matches!(a.base, Base::Letter(_)) && matches!(&b.base, Base::Adj(v) if !b.turned && *v == Val::factor(a.clone()))
}

fn gather(scalars: &mut Vec<(Scalar, i32)>, s: Scalar, k: i32) {
    match scalars.iter().position(|x| x.0 == s) {
        Some(i) => {
            scalars[i].1 += k;
            if scalars[i].1 == 0 {
                scalars.remove(i);
            }
        }
        None => scalars.push((s, k)),
    }
}

/// 輪にした語の、巡回と転置で同じになるもののうち、いちばん小さい並び
fn spun(f: &[Factor]) -> Vec<Factor> {
    // 転置で中の式が変わる因子（指数関数など）があれば、巡回だけ
    let plain = f.iter().all(|f| matches!(f.base, Base::Letter(_) | Base::Vector(_)));
    let back: Vec<Factor> = f.iter().rev().map(|f| Factor { turned: !f.turned, ..f.clone() }).collect();
    let turns = |f: &[Factor]| (0..f.len()).map(|k| f[k..].iter().chain(&f[..k]).cloned().collect::<Vec<_>>()).min().unwrap_or_default();
    if plain { turns(f).min(turns(&back)) } else { turns(f) }
}

/// どの語も同じ因子で始まる（終わる）なら、その因子と、外した式
fn common(v: &Val, left: bool) -> Option<(Factor, Val)> {
    let pick = |f: &[Factor]| if left { f.first().cloned() } else { f.last().cloned() };
    let one = pick(&v.words.keys().next()?.1)?;
    if !v.matrix || matches!(one.base, Base::Vector(_)) || v.words.keys().any(|k| pick(&k.1).as_ref() != Some(&one)) {
        return None;
    }
    let words = v.words.iter().map(|((s, f), c)| ((s.clone(), if left { f[1..].to_vec() } else { f[..f.len() - 1].to_vec() }), c.clone())).collect_tree();
    Some((one, Val { matrix: true, words }))
}

// ---------------------------------------------------------------------------
// 式を読む
// ---------------------------------------------------------------------------

/// 文字の種類
#[derive(Clone, Default, Debug)]
pub(crate) struct Letters {
    pub matrices: Vec<String>,
    pub vectors: Vec<String>,
    pub numbers: Vec<String>,
    /// 縦長かもしれない行列（`matrices` にも入れる）
    pub tall: Vec<String>,
}

impl Letters {
    fn knows(&self, n: &str) -> bool {
        [&self.matrices, &self.vectors, &self.numbers].iter().any(|v| v.iter().any(|x| x == n))
    }
}

struct Reader<'a> {
    calc: &'a Calc,
    letters: &'a Letters,
    /// ∫・lim・d/dt の文字（中だけ）
    bound: Vec<String>,
}

fn whole(e: &Expr) -> Option<i32> {
    match e {
        Expr::Num(n) if n.fract() == 0.0 && n.abs() < 100.0 => Some(*n as i32),
        Expr::Neg(a) => whole(a).map(|n| -n),
        _ => None,
    }
}

impl Reader<'_> {
    fn val(&mut self, e: &Expr) -> Option<Val> {
        let c = self.calc;
        match e {
            Expr::Num(n) => Some(Val::number(num::rat_of_literal(*n)?)),
            Expr::Var(n) if self.bound.contains(n) => Some(Val::scalar(Scalar::Letter(n.clone()))),
            Expr::Var(n) if self.letters.matrices.contains(n) => c.reduce(&Val::letter(n)),
            Expr::Var(n) if self.letters.vectors.contains(n) => Some(Val::factor(Factor { base: Base::Vector(n.clone()), turned: false, inverse: false })),
            Expr::Var(n) if self.letters.numbers.contains(n) => Some(Val::scalar(Scalar::Letter(n.clone()))),
            Expr::Var(n) if n == "I" || n == "E" => Some(Val::unit()),
            Expr::Var(n) if n == "O" => Some(Val::zero(true)),
            Expr::Index { name, .. } if name == "I" && !self.letters.knows("I") => Some(Val::unit()),
            Expr::Neg(a) => Some(self.val(a)?.times_number(&rat(-1))),
            Expr::Bin(BinOp::Add, a, b) => self.val(a)?.plus(&self.val(b)?),
            Expr::Bin(BinOp::Sub, a, b) => {
                let b = self.val(b)?;
                self.val(a)?.minus(&b)
            }
            Expr::Bin(BinOp::Mul, a, b) => {
                let (a, b) = (self.val(a)?, self.val(b)?);
                c.mul(&a, &b)
            }
            Expr::Bin(BinOp::Div, a, b) => {
                let (a, b) = (self.val(a)?, self.val(b)?);
                if b.matrix {
                    return None;
                }
                c.mul(&a, &c.inverse(&b)?)
            }
            Expr::Bin(BinOp::Pow, a, n) if matches!(&**n, Expr::Var(t) if (t == "T" || t == "⊤") && !self.letters.numbers.contains(t)) => {
                let a = self.val(a)?;
                c.turned(&a)
            }
            Expr::Bin(BinOp::Pow, a, n) if matches!(**a, Expr::Const(Constant::E)) => self.exponential(n),
            Expr::Bin(BinOp::Pow, a, n) => {
                let a = self.val(a)?;
                match whole(n) {
                    Some(k) => c.power(&a, k),
                    None => {
                        let n = self.val(n)?;
                        c.raised(&a, &n)
                    }
                }
            }
            Expr::Call(Func::Exp, a) if a.len() == 1 => self.exponential(&a[0]),
            Expr::Call(Func::Abs, a) if a.len() == 1 => {
                let a = self.val(&a[0])?;
                if a.matrix && !a.is_zero() {
                    // |v| は大きさ、|A| は行列式
                    let vector = a.words.keys().all(|(_, f)| f.last().is_some_and(|f| matches!(f.base, Base::Vector(_)) && !f.turned));
                    return if vector { c.call("sqrt", &c.mul(&c.turned(&a)?, &a)?) } else { c.det(&a) };
                }
                if let Some(k) = a.constant() {
                    return Some(Val::number(if k < Rat::ZERO { rat(-1) * k } else { k }));
                }
                c.call("abs", &a)
            }
            Expr::Call(f @ (Func::Ln | Func::Sin | Func::Cos | Func::Sqrt), a) if a.len() == 1 => {
                let v = self.val(&a[0])?;
                c.call(f.names()[0], &v)
            }
            Expr::Op { op, args } if args.len() == 1 => {
                if matches!(op.as_str(), "norm") {
                    let v = self.val(&args[0])?;
                    let vector = v.words.keys().all(|(_, f)| f.last().is_some_and(|f| matches!(f.base, Base::Vector(_)) && !f.turned));
                    if !vector || v.is_zero() {
                        return None;
                    }
                    return c.call("sqrt", &c.mul(&c.turned(&v)?, &v)?);
                }
                let v = self.val(&args[0])?;
                match op.as_str() {
                    "tr" => c.trace(&v),
                    "det" => c.det(&v),
                    "rank" => c.rank(&v),
                    "adj" if v.matrix => Some(Val::factor(Factor { base: Base::Adj(v), turned: false, inverse: false })),
                    "transpose" => c.turned(&v),
                    "inv" => c.inverse(&v),
                    _ => None,
                }
            }
            Expr::Op { op, args } if op == "dot" && args.len() == 2 => {
                let (a, b) = (self.val(&args[0])?, self.val(&args[1])?);
                c.mul(&c.turned(&a)?, &b)
            }
            Expr::Op { op, args } if op == "at" || op == "evaldiff" => {
                let [body, Expr::Var(t), x] = args.as_slice() else { return None };
                let x = if op == "at" { self.val(x)? } else { return None };
                self.within(t, |s| s.val(body)).and_then(|v| c.put(&v, t, &x))
            }
            Expr::Binder { op, var, args, body } if op == "diff" => {
                let times = match args.as_slice() {
                    [] => 1,
                    [k] => whole(k).filter(|k| (1..=4).contains(k))?,
                    _ => return None,
                };
                let v = self.within(var, |s| s.val(body))?;
                (0..times).try_fold(v, |v, _| c.slope(&v, var))
            }
            Expr::Binder { op, var, args, body } if op == "lim" && args.len() == 1 => {
                let a = self.val(&args[0])?;
                let v = self.within(var, |s| s.val(body))?;
                c.limit(&v, var, &a)
            }
            _ => None,
        }
    }

    fn within<T>(&mut self, name: &str, run: impl FnOnce(&mut Self) -> T) -> T {
        self.bound.push(name.into());
        let out = run(self);
        self.bound.pop();
        out
    }

    fn exponential(&mut self, a: &Expr) -> Option<Val> {
        let v = self.val(a)?;
        if v.matrix { self.calc.exp(&v) } else { self.calc.call("exp", &v) }
    }
}

/// 結論・仮定
#[derive(Clone, Debug)]
enum Claim {
    Both(Vec<Claim>),
    Either(Vec<Claim>),
    Not(Box<Claim>),
    Given(Box<Claim>, Box<Claim>),
    /// 等式・不等式。左 − 右 と、その関係（不等式は数だけ）
    Compare(Val, Option<Rel>),
}

fn claim(r: &mut Reader, f: &Formula) -> Option<Claim> {
    let gap = |r: &mut Reader, a: &Expr, b: &Expr| -> Option<Val> {
        let (a, b) = (r.val(a)?, r.val(b)?);
        r.calc.valued(&a.minus(&b)?)
    };
    Some(match f {
        Formula::Chain(Chain { exprs, rels, .. }) if !rels.is_empty() => {
            let all = rels
                .iter()
                .enumerate()
                .map(|(k, rel)| {
                    let v = gap(r, &exprs[k], &exprs[k + 1])?;
                    if v.matrix && *rel != Rel::Eq {
                        return None;
                    }
                    Some(Claim::Compare(v, Some(*rel)))
                })
                .collect::<Option<Vec<_>>>()?;
            Claim::Both(all)
        }
        Formula::Ne(a, b) => Claim::Compare(gap(r, a, b)?, None),
        Formula::Not(a) => Claim::Not(Box::new(claim(r, a)?)),
        Formula::And(v) => Claim::Both(v.iter().map(|g| claim(r, g)).collect::<Option<_>>()?),
        Formula::Or(v) => Claim::Either(v.iter().map(|g| claim(r, g)).collect::<Option<_>>()?),
        Formula::Implies(a, b) => Claim::Given(Box::new(claim(r, a)?), Box::new(claim(r, b)?)),
        Formula::Iff(a, b) => {
            let (a, b) = (claim(r, a)?, claim(r, b)?);
            Claim::Both(vec![Claim::Given(Box::new(a.clone()), Box::new(b.clone())), Claim::Given(Box::new(b), Box::new(a))])
        }
        _ => return None,
    })
}

// ---------------------------------------------------------------------------
// 示す
// ---------------------------------------------------------------------------

struct Proof<'a> {
    letters: &'a Letters,
    size: Val,
    params: &'a crate::eval::Params,
    /// 仮定と、`true` なら否定
    given: Vec<(Formula, bool)>,
}

/// 数の文に残ったトレースなどを、実数の文字に
#[derive(Default)]
struct Reals {
    names: Vec<(Scalar, String)>,
}

impl Reals {
    fn name(&mut self, s: &Scalar) -> Expr {
        if let Some((_, n)) = self.names.iter().find(|x| x.0 == *s) {
            return Expr::Var(n.clone());
        }
        let n = format!("s″{}", self.names.len());
        self.names.push((s.clone(), n.clone()));
        Expr::Var(n)
    }

    fn expr(&mut self, v: &Val) -> Option<Expr> {
        let bin = |op, a: Expr, b: Expr| Expr::Bin(op, Box::new(a), Box::new(b));
        let number = |c: &Rat| -> Option<Expr> {
            let whole = |i: num::Int| i64::try_from(i).ok().filter(|i| i.abs() < 1 << 50).map(|i| if i < 0 { Expr::Neg(Box::new(Expr::Num(-i as f64))) } else { Expr::Num(i as f64) });
            let (a, b) = (whole(c.numerator().clone())?, whole(num::Int::from(c.denominator().clone()))?);
            Some(if b == Expr::Num(1.0) { a } else { bin(BinOp::Div, a, b) })
        };
        let mut sum: Option<Expr> = None;
        for ((s, f), c) in &v.words {
            if !f.is_empty() {
                return None;
            }
            let mut term = number(c)?;
            for (s, k) in s {
                let base = match s {
                    Scalar::Sum(v) => self.expr(v)?,
                    Scalar::Call(n, v) if matches!(n.as_str(), "abs" | "sqrt" | "exp") => {
                        let f = match n.as_str() {
                            "abs" => Func::Abs,
                            "exp" => Func::Exp,
                            _ => Func::Sqrt,
                        };
                        Expr::Call(f, vec![self.expr(v)?])
                    }
                    s => self.name(s),
                };
                let one = if *k == 1 { base } else { bin(BinOp::Pow, base, if *k < 0 { Expr::Neg(Box::new(Expr::Num(f64::from(-k)))) } else { Expr::Num(f64::from(*k)) }) };
                term = if term == Expr::Num(1.0) { one } else { bin(BinOp::Mul, term, one) };
            }
            sum = Some(match sum {
                None => term,
                Some(s) => bin(BinOp::Add, s, term),
            });
        }
        Some(sum.unwrap_or(Expr::Num(0.0)))
    }

    fn formula(&mut self, c: &Claim) -> Option<Formula> {
        Some(match c {
            Claim::Both(v) => Formula::And(v.iter().map(|c| self.formula(c)).collect::<Option<_>>()?),
            Claim::Either(v) => Formula::Or(v.iter().map(|c| self.formula(c)).collect::<Option<_>>()?),
            Claim::Not(a) => Formula::Not(Box::new(self.formula(a)?)),
            Claim::Given(a, b) => Formula::Implies(Box::new(self.formula(a)?), Box::new(self.formula(b)?)),
            Claim::Compare(v, _) if v.matrix && !v.is_zero() => return None,
            Claim::Compare(v, None) => Formula::Ne(self.expr(v)?, Expr::Num(0.0)),
            Claim::Compare(v, Some(r)) => compared(self.expr(v)?, *r),
        })
    }
}

fn compared(e: Expr, r: Rel) -> Formula {
    Formula::Chain(Chain { exprs: vec![e, Expr::Num(0.0)], rels: vec![r], pos: vec![0, 0] })
}

/// 仮定の式を、成り立つ基本の等式・不等式に分ける
fn facts(c: &Claim, yes: bool, out: &mut Vec<(Val, Option<Rel>)>) {
    match (c, yes) {
        (Claim::Both(v), true) | (Claim::Either(v), false) => v.iter().for_each(|c| facts(c, yes, out)),
        (Claim::Not(a), _) => facts(a, !yes, out),
        (Claim::Given(a, b), false) => {
            facts(a, true, out);
            facts(b, false, out);
        }
        (Claim::Compare(v, r), true) => out.push((v.clone(), *r)),
        (Claim::Compare(v, None), false) => out.push((v.clone(), Some(Rel::Eq))),
        (Claim::Compare(v, Some(Rel::Eq)), false) => out.push((v.clone(), None)),
        _ => {}
    }
}

impl Proof<'_> {
    fn reads(&self, calc: &Calc, f: &Formula) -> Option<Claim> {
        claim(&mut Reader { calc, letters: self.letters, bound: Vec::new() }, f)
    }

    /// 仮定から作った規則と、数の仮定
    fn ground(&self) -> Option<(Calc, Vec<(Val, Option<Rel>)>)> {
        let mut calc = Calc::new(self.size.clone());
        calc.rules.tall = self.letters.tall.clone();
        // 正則と分かる仮定（det A ≠ 0 など）を先に、行列の等式を後に。仮定を読むたびに、前の規則で計算し直す
        for round in 0..3 {
            for (g, not) in &self.given {
                calc.left.set(STEPS);
                let Some(c) = self.reads(&calc, g) else { continue };
                let mut all = Vec::new();
                facts(&c, !not, &mut all);
                for (v, r) in all {
                    calc.left.set(STEPS);
                    if round == 0 && v.matrix {
                        continue;
                    }
                    match r {
                        Some(Rel::Eq) if v.matrix => {
                            // WᵀW = O なら W = O（実数の行列）
                            if let Some(((s, f), _)) = v.single().filter(|((_, f), _)| f.len() % 2 == 0 && !f.is_empty()) {
                                let (a, b) = f.split_at(f.len() / 2);
                                let part = |f: &[Factor]| Val::word(true, Vec::new(), f.to_vec(), Rat::ONE);
                                if s.is_empty() && calc.turned(&part(a)).as_ref() == Some(&part(b)) {
                                    calc.assume(part(b))?;
                                }
                            }
                            // 対称な X・Y の e^X = e^Y なら X = Y
                            if let Some((x, y)) = exponents(&v) {
                                let even = calc.turned(&x).as_ref() == Some(&x) && calc.turned(&y).as_ref() == Some(&y);
                                if even {
                                    calc.assume(x.minus(&y)?)?;
                                } else {
                                    // e^{kX} = e^{kY}
                                    for k in [-1, 2, -2] {
                                        let d = calc.exp(&x.times_number(&rat(k)))?.minus(&calc.exp(&y.times_number(&rat(k)))?)?;
                                        calc.assume(d)?;
                                    }
                                }
                            }
                            calc.assume(v)?
                        }
                        None if v.matrix => {
                            if let Some(((s, f), _)) = v.single().filter(|((_, f), _)| f.len() == 1 && matches!(f[0].base, Base::Vector(_))) {
                                if s.is_empty() && !calc.rules.apart.contains(&f[0]) {
                                    calc.rules.apart.push(f[0].clone());
                                }
                            }
                        }
                        // det A ≠ 0
                        None if !v.matrix => {
                            for ((s, _), _) in v.single() .map(|x| vec![x]).unwrap_or_default() {
                                s.iter().for_each(|(s, _)| if let Scalar::Det(a) = s { calc.known_regular(a) });
                                for (s, _) in s {
                                    if !calc.rules.nonzero.contains(s) {
                                        calc.rules.nonzero.push(s.clone());
                                    }
                                }
                            }
                        }
                        // det A = 1・tr(AᵀA) = 0
                        Some(Rel::Eq) => {
                            calc.learn(&v);
                            let rest: Vec<(&Key, &Rat)> = v.words.iter().filter(|((s, _), _)| !s.is_empty()).collect();
                            if let [((s, _), _)] = rest.as_slice() {
                                let flat = v.words.len() == 1;
                                match s.as_slice() {
                                    [(Scalar::Det(a), _)] if !flat => calc.known_regular(&a.clone()),
                                    [(Scalar::Trace(w), 1)] if flat => {
                                        if let Some(half) = squared(&calc, w) {
                                            calc.assume(half)?;
                                        }
                                    }
                                    [(Scalar::Rank(a), 1)] if flat => calc.assume(a.clone())?,
                                    _ => {}
                                }
                            }
                            // rank A = n
                            for ((s, _), _) in &rest {
                                if let [(Scalar::Rank(a), 1)] = s.as_slice() {
                                    if calc.rank(a).and_then(|r| r.minus(&calc.size)) == Some(v.clone()) || calc.rank(a).and_then(|r| calc.size.clone().minus(&r)) == Some(v.clone()) {
                                        calc.known_regular(&a.clone());
                                    }
                                }
                            }
                        }
                        _ => {}
                    }
                }
            }
        }
        // 数の等式: 仮定そのものと、行列の仮定の両辺のトレース・行列式・階数
        let mut numbers = Vec::new();
        let mut plain = Calc::new(self.size.clone());
        plain.rules.tall = self.letters.tall.clone();
        numbers.extend(calc.rules.scalars.iter().map(|v| (v.clone(), Some(Rel::Eq))));
        self.along(&calc, &plain, &mut numbers);
        for (g, not) in &self.given {
            for own in [&calc, &plain] {
                own.left.set(STEPS);
                let Some(c) = self.reads(own, g) else { continue };
                let mut all = Vec::new();
                facts(&c, !not, &mut all);
                numbers.extend(all.into_iter().filter(|(v, _)| !v.matrix && !v.is_zero()));
            }
            if let (Formula::Chain(Chain { exprs, rels, .. }), false) = (g, *not) {
                for (k, _) in rels.iter().enumerate().filter(|(_, r)| **r == Rel::Eq) {
                    plain.left.set(STEPS);
                    let mut r = Reader { calc: &plain, letters: self.letters, bound: Vec::new() };
                    let (Some(a), Some(b)) = (r.val(&exprs[k]), r.val(&exprs[k + 1])) else { continue };
                    if !a.matrix && !b.matrix {
                        continue;
                    }
                    let square = |v: &Val| v.is_zero() || v.words.keys().all(|(_, f)| f.iter().all(|f| !matches!(f.base, Base::Vector(_))));
                    if !square(&a) || !square(&b) {
                        continue;
                    }
                    for (x, y) in [(plain.trace(&a), plain.trace(&b)), (plain.det(&a), plain.det(&b)), (plain.rank(&a), plain.rank(&b))] {
                        if let Some(d) = x.zip(y).and_then(|(x, y)| x.minus(&y)).filter(|d| !d.is_zero()) {
                            numbers.push((d, Some(Rel::Eq)));
                        }
                    }
                }
            }
        }
        plain.left.set(STEPS);
        // 1/d = d は、d を掛けて払う
        for (v, _) in numbers.iter_mut().filter(|(_, r)| matches!(r, Some(Rel::Eq) | None)) {
            let low: Vec<(Scalar, i32)> = v.words.keys().flat_map(|k| k.0.iter().filter(|s| s.1 < 0 && !matches!(s.0, Scalar::Sum(_))).cloned()).fold(Vec::new(), |mut all, (s, k)| {
                match all.iter_mut().find(|x: &&mut (Scalar, i32)| x.0 == s) {
                    Some(x) => x.1 = x.1.max(-k),
                    None => all.push((s, -k)),
                }
                all
            });
            if !low.is_empty() {
                if let Some(w) = plain.raw(v, &Val::word(false, low, Vec::new(), Rat::ONE)) {
                    *v = w;
                }
            }
        }
        // 0 でない数 s の s·w = 0 は w = 0
        let mut nonzero = calc.rules.nonzero.clone();
        nonzero.extend(numbers.iter().filter(|(_, r)| r.is_none()).filter_map(|(v, _)| v.single().and_then(|((s, _), _)| (s.len() == 1).then(|| s[0].0.clone()))));
        for (v, _) in numbers.iter_mut().filter(|(_, r)| *r == Some(Rel::Eq)) {
            for s in &nonzero {
                while v.words.keys().all(|(t, _)| t.iter().any(|x| x.0 == *s && x.1 > 0)) && !v.is_zero() {
                    let Some(w) = plain.raw(v, &Val::word(false, vec![(s.clone(), -1)], Vec::new(), Rat::ONE)) else { break };
                    *v = w;
                }
            }
        }

        calc.left.set(STEPS);
        Some((calc, numbers))
    }

    /// 0 でないベクトル x の仮定から: $\lvert x\rvert^2\ne0$、$Mx=0$ なら $\det M=0$
    fn along(&self, calc: &Calc, plain: &Calc, numbers: &mut Vec<(Val, Option<Rel>)>) {
        let column = |f: &[Factor]| f.last().is_some_and(|f| matches!(f.base, Base::Vector(_)) && !f.turned);
        let mut vectors: Vec<(Val, Option<Rel>)> = Vec::new();
        for (g, not) in &self.given {
            plain.left.set(STEPS);
            if let Some(c) = self.reads(plain, g) {
                let mut all = Vec::new();
                facts(&c, !not, &mut all);
                vectors.extend(all.into_iter().filter(|(v, _)| !v.is_zero() && v.words.keys().all(|(_, f)| column(f))));
            }
        }
        // ベクトルの等式 w = 0 は、どのベクトル x との内積 xᵀw も 0。w = a − b なら |a|² = |b|²（行列だけの規則で計算する）
        let square = calc.square();
        for (v, _) in vectors.iter().filter(|(_, r)| *r == Some(Rel::Eq)) {
            for x in &self.letters.vectors {
                plain.left.set(STEPS);
                let x = Val::factor(Factor { base: Base::Vector(x.clone()), turned: true, inverse: false });
                numbers.extend(plain.mul(&x, v).filter(|v| !v.matrix && !v.is_zero()).map(|v| (v, Some(Rel::Eq))));
            }
            square.left.set(STEPS);
            let pair = (|| {
                let (k, c) = v.words.iter().next()?;
                let a = Val { matrix: true, words: BTreeMap::from([(k.clone(), c.clone())]) };
                let b = v.clone().minus(&a)?;
                let of = |v: &Val| square.mul(&square.turned(v)?, v);
                of(&a)?.minus(&of(&b)?)
            })();
            numbers.extend(pair.filter(|v| !v.matrix && !v.is_zero()).map(|v| (v, Some(Rel::Eq))));
        }
        for (v, _) in vectors.iter().filter(|(_, r)| r.is_none()) {
            plain.left.set(STEPS);
            if let Some(square) = plain.turned(v).and_then(|t| plain.mul(&t, v)) {
                numbers.push((Val { matrix: false, ..square }, None));
            }
            let Some(x) = v.single().and_then(|((s, f), _)| (s.is_empty() && f.len() == 1).then(|| f[0].clone())) else { continue };
            for (w, _) in vectors.iter().filter(|(_, r)| *r == Some(Rel::Eq)) {
                if w.words.keys().all(|(_, f)| f.last() == Some(&x)) {
                    let m = Val { matrix: true, words: w.words.iter().map(|((s, f), c)| ((s.clone(), f[..f.len() - 1].to_vec()), c.clone())).collect_tree() };
                    if let Some(d) = plain.det(&m).filter(|d| !d.is_zero()) {
                        numbers.push((d, Some(Rel::Eq)));
                    }
                }
            }
        }
    }

    /// 結論 f が、仮定から出るか
    fn holds(&self, f: &Formula, depth: usize) -> bool {
        if depth > 6 {
            return false;
        }
        let with = |g: &Formula, not: bool, f: &Formula| {
            let mut given = self.given.clone();
            match g {
                Formula::And(v) if !not => given.extend(v.iter().map(|g| (g.clone(), false))),
                g => given.push((g.clone(), not)),
            }
            Proof { given, size: self.size.clone(), ..*self }.holds(f, depth + 1)
        };
        match f {
            Formula::And(v) => return v.iter().all(|g| self.holds(g, depth + 1)),
            Formula::Implies(a, b) => {
                // 仮定の「または」は、場合に分けて
                if let Formula::Or(v) = &**a {
                    return v.iter().all(|a| with(a, false, b));
                }
                // 仮定 Q = (I − A)(I + A)⁻¹ の Q は、右辺に置き換える
                if let Some(g) = replaced(a, b, self.letters) {
                    return self.holds(&g, depth + 1);
                }
                return with(a, false, b);
            }
            Formula::Iff(a, b) => return with(a, false, b) && with(b, false, a),
            Formula::Or(v) if v.iter().any(|g| self.holds(g, depth + 1)) => return true,
            Formula::Quant { exists: false, var, range, body } => {
                let Some(letters) = joined(self.letters, var, range.as_deref(), &self.size) else { return false };
                return Proof { letters: &letters, size: self.size.clone(), given: self.given.clone(), params: self.params }.holds(body, depth + 1);
            }
            Formula::Quant { exists: true, var, range, body } => return self.example(var, range.as_deref(), body, depth),
            _ => {}
        }
        let Some((calc, numbers)) = self.ground() else { return false };
        let Some(goal) = self.reads(&calc, f) else { return false };
        if settled(&calc, &goal) || roots::holds(self, f) {
            return true;
        }
        // 規則で 0 = I になる仮定は、成り立たない仮定
        self.real(&calc, &goal, numbers).unwrap_or(false)
    }

    /// 残ったトレース・行列式・階数を実数の文字に置いた文で
    fn real(&self, calc: &Calc, goal: &Claim, numbers: Vec<(Val, Option<Rel>)>) -> Option<bool> {
        let mut reals = Reals::default();
        let goal = measured(calc, goal);
        let numbers = [numbers, determinants::facts(calc, &goal)].concat();
        let goal = reals.formula(&goal)?;
        let mut all: Vec<Formula> = Vec::new();
        for (v, r) in numbers {
            let Some(e) = reals.expr(&v) else { continue };
            let f = match r {
                Some(r) => compared(e, r),
                None => Formula::Ne(e, Expr::Num(0.0)),
            };
            if !all.contains(&f) {
                all.push(f);
            }
        }
        // 行列だけの規則（$Qv=\lambda v$ のようなベクトルの規則を使わない計算。$v^{\mathsf T}Q^{\mathsf T}Qv=v^{\mathsf T}v$）
        let square = calc.square();
        // それぞれの性質
        let mut k = 0;
        let le = |a: Expr, b: Expr| Formula::Chain(Chain { exprs: vec![a, b], rels: vec![Rel::Le], pos: vec![0, 0] });
        let size = |reals: &mut Reals| reals.expr(&self.size);
        while k < reals.names.len() && k < 12 {
            let (s, n) = reals.names[k].clone();
            let own = Expr::Var(n);
            k += 1;
            match &s {
                Scalar::Trace(w) => {
                    if let Some(half) = squared(calc, w) {
                        // $x^{\mathsf T}L^{\mathsf T}$ と出たら、$Lx$ に
                        let front = half.single().is_some_and(|((_, f), _)| f.first().is_some_and(|f| matches!(f.base, Base::Vector(_)) && f.turned));
                        let half = if front { calc.turned(&half).unwrap_or(half) } else { half };
                        all.push(le(Expr::Num(0.0), own.clone()));
                        // 正則な L の tr(LᵀL)・0 でない x の |Lx|² は 0 でない
                        let whole = half.single().is_some_and(|((_, f), _)| {
                            let (last, rest) = f.split_last().expect("語");
                            let plain = |f: &Factor| calc.regular(f) || calc.regular(&Factor { turned: false, ..f.clone() });
                            rest.iter().all(plain) && (plain(last) || matches!(last.base, Base::Vector(_)) && !last.turned && calc.rules.apart.contains(last))
                        });
                        if whole {
                            all.push(Formula::Ne(own.clone(), Expr::Num(0.0)));
                        }
                    }
                    // xᵀAy = yᵀAᵀx を、仮定の規則で計算し直したもの
                    if w.iter().any(|f| matches!(f.base, Base::Vector(_))) {
                        for (way, calc) in rows(w).into_iter().flat_map(|w| [(w.clone(), calc), (w, &square)]) {
                            calc.left.set(STEPS);
                            let again = way.words.keys().next().and_then(|(_, f)| f.iter().try_fold(Val::unit(), |a, x| calc.mul(&a, &Val::factor(x.clone()))));
                            for v in [again, calc.turned(&way)].into_iter().flatten().filter(|v| !v.matrix || v.is_zero()) {
                                let Some(e) = reals.expr(&v) else { continue };
                                if e != own {
                                    all.push(compared(Expr::Bin(BinOp::Sub, Box::new(own.clone()), Box::new(e)), Rel::Eq));
                                }
                            }
                        }
                    }
                }
                Scalar::Call(f, _) if f == "exp" => all.push(Formula::Chain(Chain { exprs: vec![Expr::Num(0.0), own], rels: vec![Rel::Lt], pos: vec![0, 0] })),
                Scalar::Det(v) if v.single().is_some_and(|((_, f), _)| f.iter().all(|f| calc.regular(f))) => all.push(Formula::Ne(own, Expr::Num(0.0))),
                Scalar::Raised(a, _) if a.constant() == Some(rat(-1)) => all.push(Formula::Chain(Chain { exprs: vec![Expr::Bin(BinOp::Pow, Box::new(own), Box::new(Expr::Num(2.0))), Expr::Num(1.0)], rels: vec![Rel::Eq], pos: vec![0, 0] })),
                Scalar::Raised(a, _) if a.constant().is_some_and(|c| c > Rat::ZERO) => all.push(Formula::Chain(Chain { exprs: vec![Expr::Num(0.0), own], rels: vec![Rel::Lt], pos: vec![0, 0] })),
                Scalar::Rank(v) => {
                    all.push(le(Expr::Num(0.0), own.clone()));
                    let n = size(&mut reals)?;
                    all.push(le(own.clone(), n.clone()));
                    // P² = cP（c ≠ 0）なら rank P = tr P / c。I − P・I + P も
                    if let Some(c) = calc.mul(v, v).and_then(|s| multiple(&s, v)).filter(|c| *c != Rat::ZERO) {
                        if let Some(t) = calc.trace(&v.times_number(&(Rat::ONE / c))).and_then(|t| reals.expr(&t)) {
                            all.push(compared(Expr::Bin(BinOp::Sub, Box::new(own.clone()), Box::new(t)), Rel::Eq));
                        }
                    }
                    let mut add = |v: &Val| -> Option<Expr> { calc.rank(v).and_then(|r| reals.expr(&r)) };
                    if let Some(((_, f), _)) = v.single() {
                        // rank(XY) ≤ rank X, rank Y、シルベスターの不等式
                        for at in 1..f.len() {
                            let part = |f: &[Factor]| Val::word(true, Vec::new(), f.to_vec(), Rat::ONE);
                            let (x, y) = (add(&part(&f[..at]))?, add(&part(&f[at..]))?);
                            all.push(le(own.clone(), x.clone()));
                            all.push(le(own.clone(), y.clone()));
                            let sum = Expr::Bin(BinOp::Add, Box::new(x), Box::new(y));
                            all.push(le(sum, Expr::Bin(BinOp::Add, Box::new(own.clone()), Box::new(n.clone()))));
                        }
                    } else {
                        // rank(X + Y) ≤ rank X + rank Y
                        let parts: Vec<Expr> = v.words.keys().map(|(_, f)| add(&Val::word(true, Vec::new(), f.clone(), Rat::ONE))).collect::<Option<_>>()?;
                        // rank X ≤ rank(X + Y) + rank Y
                        if let [x, y] = parts.as_slice() {
                            for (x, y) in [(x, y), (y, x)] {
                                all.push(le(x.clone(), Expr::Bin(BinOp::Add, Box::new(own.clone()), Box::new(y.clone()))));
                            }
                        }
                        let sum = parts.into_iter().reduce(|a, b| Expr::Bin(BinOp::Add, Box::new(a), Box::new(b)))?;
                        all.push(le(own, sum));
                    }
                }
                _ => {}
            }
        }
        if reals.names.is_empty() {
            return Some(false);
        }
        if forced(&all, &goal) {
            return Some(true);
        }
        let body = if all.is_empty() { goal } else { Formula::Implies(Box::new(if all.len() == 1 { all.swap_remove(0) } else { Formula::And(all) }), Box::new(goal)) };
        let whole = reals.names.iter().rev().fold(body, |f, (_, n)| Formula::Quant { exists: false, var: n.clone(), range: Some(Box::new(SetE::Numbers('ℝ'))), body: Box::new(f) });
        let found = crate::expand::isolated(|| super::decide(&whole, self.params));
        Some(matches!(found, Some((super::Answer::Known(true, _), _))))
    }

    /// ∃X の文: 前の文字の逆行列・転置などを入れてみる
    fn example(&self, var: &str, range: Option<&SetE>, body: &Formula, depth: usize) -> bool {
        let square = range.is_some_and(|r| joined(&Letters::default(), var, Some(r), &self.size).is_some_and(|l| !l.matrices.is_empty()));
        if !square {
            return false;
        }
        let v = |n: &str| Expr::Var(n.into());
        let pow = |a: Expr, b: Expr| Expr::Bin(BinOp::Pow, Box::new(a), Box::new(b));
        let mut all = vec![v("I"), v("O")];
        for m in &self.letters.matrices {
            all.extend([v(m), pow(v(m), Expr::Neg(Box::new(Expr::Num(1.0)))), pow(v(m), v("T")), Expr::Neg(Box::new(v(m)))]);
        }
        all.into_iter().any(|x| {
            // 逆行列は、正則と分かっているときだけ
            if let Expr::Bin(BinOp::Pow, a, n) = &x {
                if matches!(**n, Expr::Neg(_)) {
                    let known = self.ground().is_some_and(|(c, _)| matches!(&**a, Expr::Var(m) if c.rules.regular.contains(&Val::letter(m))));
                    if !known {
                        return false;
                    }
                }
            }
            self.holds(&crate::logic::substitute(body, &|n| (n == var).then(|| x.clone())), depth + 1)
        })
    }
}

/// 仮定 $c(e^X-e^Y)=0$ の X と Y
fn exponents(v: &Val) -> Option<(Val, Val)> {
    let mut out = Vec::new();
    for ((s, f), _) in &v.words {
        out.push(match f.as_slice() {
            [] => Val::zero(true),
            [Factor { base: Base::Exp(x), turned: false, inverse: false }] => x.clone(),
            _ => return None,
        });
        if !s.is_empty() {
            return None;
        }
    }
    let total: Rat = v.words.values().cloned().fold(Rat::ZERO, |a, b| a + b);
    let (2, y, x) = (out.len(), out.pop()?, out.pop()?) else { return None };
    (total == Rat::ZERO && x != y).then_some((x, y))
}

/// 結論の等式（「または」でつないでもよい）が、条件の等式と $\ne$ から文字を消す計算で出るか
fn forced(given: &[Formula], goal: &Formula) -> bool {
    use crate::textbook::chance::poly::{read, Frac, Poly};
    fn gap(f: &Formula) -> Option<Poly> {
        let e = match f {
            Formula::Chain(c) if c.rels == [Rel::Eq] => Expr::Bin(BinOp::Sub, Box::new(c.exprs[0].clone()), Box::new(c.exprs[1].clone())),
            Formula::Ne(a, b) => Expr::Bin(BinOp::Sub, Box::new(a.clone()), Box::new(b.clone())),
            _ => return None,
        };
        let f = read(&e, &|n| Some(Frac::of(Poly::var(n))))?;
        f.1.letters().is_empty().then_some(f.0)
    }
    let goals: Vec<&Formula> = match goal {
        Formula::Or(v) => v.iter().collect(),
        Formula::And(v) => return v.iter().all(|g| forced(given, g)),
        g @ Formula::Chain(_) => vec![g],
        _ => return false,
    };
    let goals = goals.into_iter().map(|g| match g {
        Formula::And(v) if v.len() == 1 => gap(&v[0]),
        g @ Formula::Chain(_) => gap(g),
        _ => None,
    }).collect::<Option<Vec<_>>>();
    let Some(product) = goals.and_then(|v| v.iter().try_fold(Poly::num(Rat::ONE), |a, b| a.mul(b))) else { return false };
    let one = Poly::num(Rat::ONE);
    let mut ps: Vec<Poly> = Vec::new();
    for (k, f) in given.iter().enumerate() {
        let Some(p) = gap(f) else { continue };
        match f {
            Formula::Ne(..) => ps.extend(p.mul(&Poly::var(&format!("u{k}"))).map(|p| p.sub(&one))),
            _ => ps.push(p),
        }
    }
    let Some(last) = product.mul(&Poly::var("t")).map(|p| p.sub(&one)) else { return false };
    ps.push(last);
    ps.retain(|p| !p.is_zero());
    let mut names: Vec<String> = ps.iter().flat_map(Poly::letters).collect();
    names.sort();
    names.dedup();
    names.len() <= 14 && crate::textbook::given_equations::apart::<14>(&ps, &names) == Some(true)
}

/// 仮定の中の「文字 = その文字の無い式」で、文字を消した文。無ければ None
fn replaced(a: &Formula, b: &Formula, letters: &Letters) -> Option<Formula> {
    let given: Vec<&Formula> = if let Formula::And(v) = a { v.iter().collect() } else { vec![a] };
    let (k, name, by) = given.iter().enumerate().find_map(|(k, g)| {
        let Formula::Chain(c) = g else { return None };
        let [x, y] = c.exprs.as_slice() else { return None };
        if c.rels != [Rel::Eq] {
            return None;
        }
        [(x, y), (y, x)].into_iter().find_map(|(x, y)| match x {
            // 1 文字どうし・逆行列だけの仮定は、規則のほうが強い
            Expr::Var(n) if letters.matrices.contains(n) && !y.uses_var(n) && !matches!(y, Expr::Var(_)) => Some((k, n.clone(), y.clone())),
            _ => None,
        })
    })?;
    let put = |f: &Formula| crate::logic::substitute(f, &|n| (n == name).then(|| by.clone()));
    let rest: Vec<Formula> = given.iter().enumerate().filter(|(j, _)| *j != k).map(|(_, g)| put(g)).collect();
    let b = put(b);
    Some(match rest.len() {
        0 => b,
        1 => Formula::Implies(Box::new(rest.into_iter().next()?), Box::new(b)),
        _ => Formula::Implies(Box::new(Formula::And(rest)), Box::new(b)),
    })
}

/// `a = c b` の c
fn multiple(a: &Val, b: &Val) -> Option<Rat> {
    let (k, x) = b.words.iter().next()?;
    let c = a.words.get(k)?.clone() / x.clone();
    (b.times_number(&c).words == a.words).then_some(c)
}

/// 輪 $x^{\mathsf T}Ay$ を、列ベクトルの後で切った語（切り方が 1 つのとき）
fn rows(w: &[Factor]) -> Vec<Val> {
    let first: Vec<usize> = (0..w.len()).filter(|k| matches!(w[*k].base, Base::Vector(_)) && w[*k].turned).collect();
    let [k] = first.as_slice() else { return Vec::new() };
    vec![Val::word(true, Vec::new(), w[*k..].iter().chain(&w[..*k]).cloned().collect(), Rat::ONE)]
}

/// 列ベクトルの等式 $w=0$ の結論を、数の等式 $\lvert w\rvert^2=0$ に
fn measured(calc: &Calc, c: &Claim) -> Claim {
    let all = |v: &[Claim]| v.iter().map(|c| measured(calc, c)).collect();
    match c {
        Claim::Both(v) => Claim::Both(all(v)),
        Claim::Either(v) => Claim::Either(all(v)),
        Claim::Not(a) => Claim::Not(Box::new(measured(calc, a))),
        Claim::Given(a, b) => Claim::Given(Box::new(measured(calc, a)), Box::new(measured(calc, b))),
        Claim::Compare(v, r @ (Some(Rel::Eq) | None)) if v.matrix && !v.is_zero() && v.words.keys().all(|(_, f)| f.last().is_some_and(|f| matches!(f.base, Base::Vector(_)) && !f.turned)) => {
            match calc.turned(v).and_then(|t| calc.mul(&t, v)).filter(|s| !s.matrix || s.is_zero()) {
                Some(s) => Claim::Compare(Val { matrix: false, ..s }, *r),
                None => c.clone(),
            }
        }
        c => c.clone(),
    }
}

/// $W^{\mathsf T}W$ の輪なら、W
fn squared(calc: &Calc, w: &[Factor]) -> Option<Val> {
    if w.len() % 2 != 0 {
        return None;
    }
    let part = |f: &[Factor]| Val::word(true, Vec::new(), f.to_vec(), Rat::ONE);
    (0..w.len()).find_map(|k| {
        let turn: Vec<Factor> = w[k..].iter().chain(&w[..k]).cloned().collect();
        let (a, b) = turn.split_at(w.len() / 2);
        (calc.turned(&part(a))? == part(b)).then(|| part(b))
    })
}

/// 数の判定に頼らずに、0 と分かるか
fn settled(calc: &Calc, c: &Claim) -> bool {
    match c {
        Claim::Both(v) => v.iter().all(|c| settled(calc, c)),
        Claim::Either(v) => v.iter().any(|c| settled(calc, c)),
        Claim::Given(_, b) => settled(calc, b),
        Claim::Not(_) => false,
        Claim::Compare(v, Some(Rel::Eq | Rel::Le | Rel::Ge)) => calc.reduce(v).is_some_and(|v| v.is_zero()) || cleared(calc, v),
        Claim::Compare(..) => false,
    }
}

/// 和の逆行列 $S^{-1}$ のある等式: $S^{-1}S=I$ を規則に足して
fn cleared(calc: &Calc, v: &Val) -> bool {
    let mut sums: Vec<Val> = Vec::new();
    let mut adjugates = false;
    let mut undone: Vec<Factor> = Vec::new();
    v.visit(&mut |i| {
        if let Item::Factor(f) = i {
            match &f.base {
                Base::Sum(s) if !sums.contains(s) => sums.push(s.clone()),
                Base::Adj(_) => adjugates = true,
                Base::Letter(_) if f.inverse => undone.push(Factor { turned: false, inverse: false, ..f.clone() }),
                _ => {}
            }
        }
    });
    if adjugates && calc.rules.list.is_empty() {
        // adj(X) = det(X) X⁻¹。正則な X で等しい式は、連続なのでどの X でも等しい
        return unfolded(calc, v).is_some_and(|w| w.is_zero() || cleared(calc, &w));
    }
    if sums.is_empty() || sums.len() > 3 {
        return false;
    }
    let mut own = Calc { size: calc.size.clone(), rules: calc.rules.clone(), left: Cell::new(STEPS) };
    // 逆行列を書いた文字は、正則
    undone.iter().for_each(|f| own.known_regular(&Val::factor(f.clone())));
    for s in sums {
        let sigma = Factor { base: Base::Sum(s.clone()), turned: false, inverse: true };
        for left in [true, false] {
            let i = Val::factor(sigma.clone());
            let Some(p) = (if left { own.raw(&i, &s) } else { own.raw(&s, &i) }).and_then(|p| p.minus(&Val::unit())) else { return false };
            if own.assume(p).is_none() {
                return false;
            }
        }
    }
    own.left.set(STEPS);
    own.reduce(v).is_some_and(|v| v.is_zero())
}

/// $\operatorname{adj}(X)$ を $\det(X)X^{-1}$ に
fn unfolded(calc: &Calc, v: &Val) -> Option<Val> {
    let row = |f: &[Factor]| -> Option<Val> {
        f.iter().try_fold(Val::unit(), |a, f| {
            let one = match &f.base {
                Base::Adj(x) if !f.turned && !f.inverse => calc.mul(&calc.det(x)?, &calc.inverse(x)?)?,
                _ => Val::factor(f.clone()),
            };
            calc.mul(&a, &one)
        })
    };
    let mut out = Val::zero(v.matrix);
    for ((s, f), c) in &v.words {
        let mut now = Val::number(c.clone());
        for (s, k) in s {
            let one = match s {
                Scalar::Trace(w) => calc.trace(&row(w)?)?,
                s => Val::scalar(s.clone()),
            };
            now = calc.mul(&now, &calc.power(&one, *k)?)?;
        }
        if v.matrix {
            now = calc.mul(&now, &row(f)?)?;
        }
        out = out.plus(&now)?;
    }
    let mut left = false;
    out.visit(&mut |i| left |= matches!(i, Item::Factor(f) if matches!(f.base, Base::Adj(_))));
    (!left).then_some(out)
}

/// 量化の文字を足した文字の表。行列は、この文の大きさの正方行列だけ
fn joined(l: &Letters, var: &str, range: Option<&SetE>, size: &Val) -> Option<Letters> {
    let mut l = l.clone();
    for v in [&mut l.matrices, &mut l.vectors, &mut l.numbers] {
        v.retain(|n| n != var);
    }
    let text = |v: &Val| match v.single() {
        Some(((s, _), _)) if s.len() == 1 => match &s[0].0 {
            Scalar::Letter(n) => Some(n.clone()),
            _ => None,
        },
        _ => v.constant().and_then(|c| num::as_int(&c)).map(|c| c.to_string()),
    };
    match range {
        None | Some(SetE::Numbers('ℝ')) => l.numbers.push(var.into()),
        Some(SetE::Named(n)) => {
            let (r, c) = n.strip_prefix(super::matrices::SPACE)?.strip_suffix(')')?.split_once('×')?;
            let own = text(size)?;
            if r != own || c != own {
                return None;
            }
            l.matrices.push(var.into());
        }
        _ => return None,
    }
    Some(l)
}

// ---------------------------------------------------------------------------
// 反例
// ---------------------------------------------------------------------------

type Mat = Vec<Vec<f64>>;

fn product(a: &Mat, b: &Mat) -> Mat {
    a.iter().map(|r| (0..b[0].len()).map(|j| r.iter().zip(b).map(|(x, row)| x * row[j]).sum()).collect()).collect()
}

fn unit(n: usize) -> Mat {
    (0..n).map(|i| (0..n).map(|j| f64::from(u8::from(i == j))).collect()).collect()
}

/// 行列式と、逆行列（正則なら）と、階数
fn eliminated(m: &Mat) -> (f64, Option<Mat>, usize) {
    let n = m.len();
    let (mut a, mut inv, mut det, mut rank) = (m.clone(), unit(n), 1.0, 0);
    for j in 0..n {
        let p = (rank..n).max_by(|x, y| a[*x][j].abs().total_cmp(&a[*y][j].abs()));
        let Some(p) = p.filter(|p| a[*p][j].abs() > 1e-9) else {
            det = 0.0;
            continue;
        };
        if p != rank {
            a.swap(p, rank);
            inv.swap(p, rank);
            det = -det;
        }
        let d = a[rank][j];
        det *= d;
        a[rank].iter_mut().for_each(|x| *x /= d);
        inv[rank].iter_mut().for_each(|x| *x /= d);
        for i in (0..n).filter(|i| *i != rank) {
            let c = a[i][j];
            if c != 0.0 {
                for k in 0..n {
                    a[i][k] -= c * a[rank][k];
                    inv[i][k] -= c * inv[rank][k];
                }
            }
        }
        rank += 1;
    }
    (det, (rank == n).then_some(inv), rank)
}

fn expm(a: &Mat) -> Mat {
    let n = a.len();
    let size = a.iter().map(|r| r.iter().map(|x| x.abs()).sum::<f64>()).fold(0.0, f64::max);
    let halves = (size.max(1.0).log2().ceil() as i32 + 3).min(40);
    let small: Mat = a.iter().map(|r| r.iter().map(|x| x * 2f64.powi(-halves)).collect()).collect();
    let (mut out, mut term) = (unit(n), unit(n));
    for k in 1..=16 {
        term = product(&term, &small).into_iter().map(|r| r.into_iter().map(|x| x / f64::from(k)).collect()).collect();
        for (o, t) in out.iter_mut().zip(&term) {
            o.iter_mut().zip(t).for_each(|(o, t)| *o += t);
        }
    }
    (0..halves).fold(out, |m, _| product(&m, &m))
}

struct Point<'a> {
    n: usize,
    matrices: &'a dyn Fn(&str) -> Option<Mat>,
    numbers: &'a dyn Fn(&str) -> Option<f64>,
}

impl Point<'_> {
    fn number(&self, v: &Val) -> Option<f64> {
        let mut out = 0.0;
        for ((s, f), c) in &v.words {
            if !f.is_empty() {
                return None;
            }
            out += self.scalars(s)? * c.to_f64().value();
        }
        out.is_finite().then_some(out)
    }

    fn scalars(&self, s: &[(Scalar, i32)]) -> Option<f64> {
        let mut out = 1.0;
        for (s, k) in s {
            let x = match s {
                Scalar::Letter(n) => (self.numbers)(n)?,
                Scalar::Trace(w) => {
                    let m = self.word(w)?;
                    (0..m.len()).map(|i| m[i][i]).sum()
                }
                Scalar::Det(v) => eliminated(&self.matrix(v)?).0,
                Scalar::Rank(v) => eliminated(&self.matrix(v)?).2 as f64,
                Scalar::Sum(v) => self.number(v)?,
                Scalar::Raised(a, b) => self.number(a)?.powf(self.number(b)?),
                Scalar::Call(n, v) => {
                    let x = self.number(v)?;
                    match n.as_str() {
                        "exp" => x.exp(),
                        "ln" => x.ln(),
                        "sin" => x.sin(),
                        "cos" => x.cos(),
                        "sqrt" => x.max(if x > -1e-12 { 0.0 } else { x }).sqrt(),
                        "abs" => x.abs(),
                        _ => return None,
                    }
                }
            };
            if x.abs() < 1e-12 && *k < 0 {
                return None;
            }
            out *= x.powi(*k);
        }
        out.is_finite().then_some(out)
    }

    fn word(&self, w: &[Factor]) -> Option<Mat> {
        let mut out: Option<Mat> = None;
        for f in w {
            let mut m = match &f.base {
                Base::Letter(n) | Base::Vector(n) => (self.matrices)(n)?,
                Base::Exp(v) => expm(&self.matrix(v)?),
                Base::Sum(v) => self.matrix(v)?,
                Base::Adj(v) => {
                    let m = self.matrix(v)?;
                    if m.len() != 2 {
                        let (d, i, _) = eliminated(&m);
                        i?.into_iter().map(|r| r.into_iter().map(|x| x * d).collect()).collect()
                    } else {
                        vec![vec![m[1][1], -m[0][1]], vec![-m[1][0], m[0][0]]]
                    }
                }
            };
            if f.turned {
                m = (0..m[0].len()).map(|j| m.iter().map(|r| r[j]).collect()).collect();
            }
            if f.inverse {
                m = eliminated(&m).1?;
            }
            out = Some(match out {
                None => m,
                Some(o) => product(&o, &m),
            });
        }
        Some(out.unwrap_or_else(|| unit(self.n)))
    }

    fn matrix(&self, v: &Val) -> Option<Mat> {
        let mut out: Option<Mat> = None;
        for ((s, f), c) in &v.words {
            let by = self.scalars(s)? * c.to_f64().value();
            let m = self.word(f)?;
            let o = out.get_or_insert_with(|| vec![vec![0.0; m[0].len()]; m.len()]);
            for (o, m) in o.iter_mut().zip(&m) {
                o.iter_mut().zip(m).for_each(|(o, m)| *o += by * m);
            }
        }
        let out = out.unwrap_or_else(|| vec![vec![0.0; self.n]; self.n]);
        out.iter().flatten().all(|x| x.is_finite()).then_some(out)
    }

    /// 計算の途中に出る値の大きさ（丸めの誤差は、これの 10⁻¹⁶ 倍ほど）。$e^{tA}e^{-tA}$ のように、途中だけ大きい式も
    fn spread(&self, v: &Val) -> Option<f64> {
        let mut out = 1.0;
        for ((s, f), c) in &v.words {
            let mut own = c.to_f64().value().abs().max(1.0);
            for (s, k) in s {
                let size = match s {
                    Scalar::Letter(n) => (self.numbers)(n)?.abs().max(1.0),
                    Scalar::Trace(w) => self.n as f64 * self.word_spread(w)?,
                    Scalar::Det(v) => self.spread(v)?.powi(self.n as i32),
                    Scalar::Rank(_) => self.n as f64,
                    Scalar::Sum(v) => self.spread(v)?,
                    Scalar::Raised(a, b) => self.spread(a)?.powf(self.number(b)?.abs()),
                    Scalar::Call(n, v) if n == "exp" => self.number(v)?.exp().max(1.0) * self.spread(v)?,
                    Scalar::Call(_, v) => self.spread(v)?,
                };
                own *= size.powi(k.abs());
                if *k < 0 {
                    // 小さい数で割ると、誤差が広がる
                    let x = self.scalars(&[(s.clone(), 1)])?.abs();
                    own *= (1.0 / (x * x)).max(1.0).powi(-k);
                }
            }
            out += own * self.word_spread(f)?;
        }
        Some(out)
    }

    fn word_spread(&self, w: &[Factor]) -> Option<f64> {
        let norm = |m: &Mat| m.iter().map(|r| r.iter().map(|x| x.abs()).sum::<f64>()).fold(1.0, f64::max);
        let mut out = 1.0;
        for f in w {
            let own = match &f.base {
                Base::Letter(n) | Base::Vector(n) => norm(&(self.matrices)(n)?),
                Base::Exp(v) => norm(&self.matrix(v)?).exp() * self.spread(v)?,
                Base::Sum(v) | Base::Adj(v) => self.spread(v)?.powi(if matches!(f.base, Base::Adj(_)) { self.n as i32 } else { 1 }),
            };
            out *= own;
            if f.inverse {
                let i = norm(&self.word(std::slice::from_ref(f))?);
                out *= i * i;
            }
        }
        Some(out)
    }

    /// 値を入れた真偽。丸めで見分けられなければ None
    fn truth(&self, c: &Claim) -> Option<bool> {
        match c {
            Claim::Both(v) => {
                let all: Vec<Option<bool>> = v.iter().map(|c| self.truth(c)).collect();
                if all.contains(&Some(false)) { Some(false) } else if all.contains(&None) { None } else { Some(true) }
            }
            Claim::Either(v) => {
                let all: Vec<Option<bool>> = v.iter().map(|c| self.truth(c)).collect();
                if all.contains(&Some(true)) { Some(true) } else if all.contains(&None) { None } else { Some(false) }
            }
            Claim::Not(a) => self.truth(a).map(|t| !t),
            Claim::Given(a, b) => match self.truth(a) {
                Some(false) => Some(true),
                Some(true) => self.truth(b),
                None => None,
            },
            Claim::Compare(v, r) => {
                let gap = if v.matrix { self.matrix(v)?.into_iter().flatten().fold(0.0f64, |a, x| a.max(x.abs())) } else { self.number(v)? };
                let noise = 1e-13 * self.spread(v)?;
                let zero = if gap.abs() < 1e-9 { true } else if gap.abs() > 1e-5 + 100.0 * noise { false } else { return None };
                Some(match r {
                    None => !zero,
                    Some(Rel::Eq) => zero,
                    Some(Rel::Le) => zero || gap < 0.0,
                    Some(Rel::Ge) => zero || gap > 0.0,
                    Some(Rel::Lt) => !zero && gap < 0.0,
                    Some(Rel::Gt) => !zero && gap > 0.0,
                })
            }
        }
    }
}

/// 入れてみる 2 次の行列（簡単なものから）
const POOL: [[f64; 4]; 29] = [
    [1.0, 0.0, 0.0, 1.0],
    [0.0, 1.0, 0.0, 0.0],
    [0.0, 0.0, 1.0, 0.0],
    [1.0, 0.0, 0.0, 0.0],
    [0.0, 0.0, 0.0, 0.0],
    [0.0, 1.0, 1.0, 0.0],
    [1.0, 0.0, 0.0, -1.0],
    [0.0, -1.0, 1.0, 0.0],
    [1.0, 1.0, 0.0, 1.0],
    [1.0, 0.0, 1.0, 1.0],
    [2.0, 0.0, 0.0, 1.0],
    [1.0, 2.0, 0.0, 3.0],
    [0.0, 0.0, 0.0, 1.0],
    [-1.0, 0.0, 0.0, -1.0],
    [1.0, 1.0, 1.0, 1.0],
    [2.0, 0.0, 0.0, 2.0],
    [1.0, 1.0, 0.0, 0.0],
    [1.0, 2.0, 3.0, 4.0],
    [2.0, 1.0, 1.0, 1.0],
    [0.0, 1.0, -2.0, 3.0],
    [1.0, 1.0, -1.0, 1.0],
    [1.0, -1.0, 1.0, -1.0],
    [1.0, 0.0, 1.0, 0.0],
    [1.0, 1.0, 0.0, 2.0],
    [0.0, -1.0, 0.0, 0.0],
    [2.0, 0.0, 0.0, 0.0],
    [3.0, 0.0, 0.0, 0.0],
    [3.0, 0.0, 0.0, 3.0],
    [1.0, -1.0, 0.0, 1.0],
];
/// $e^X=E$ となる $X\ne O$（$X=2\pi M$、$M^2=-E$）。指数関数のある文だけ、[`POOL`] の後に入れてみる
const TURNS: [[f64; 4]; 2] = [[0.0, -std::f64::consts::TAU, std::f64::consts::TAU, 0.0], [std::f64::consts::TAU, -2.0 * std::f64::consts::TAU, std::f64::consts::TAU, -std::f64::consts::TAU]];

fn pooled(k: usize) -> [f64; 4] {
    POOL.get(k).copied().unwrap_or_else(|| TURNS[(k - POOL.len()).min(TURNS.len() - 1)])
}

/// 入れてみる 3 次の行列（2 次のものを広げたものの後に）
const LARGER: [[f64; 9]; 5] = [
    [0.0, 1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0],
    [0.0, 1.0, 0.0, 0.0, 0.0, 1.0, 1.0, 0.0, 0.0],
    [0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0],
    [1.0, 0.0, 0.0, 0.0, 2.0, 0.0, 0.0, 0.0, 3.0],
    [0.0, 1.0, 1.0, -1.0, 0.0, 1.0, -1.0, -1.0, 0.0],
];
const NUMBERS: [f64; 7] = [2.0, 1.0, -1.0, 3.0, 0.0, 0.5, -2.0];

/// 文の中で、同じ因子の並ぶいちばん長い長さ（A⁴ なら 4）
fn longest(c: &Claim) -> usize {
    match c {
        Claim::Both(v) | Claim::Either(v) => v.iter().map(longest).max().unwrap_or(0),
        Claim::Not(a) => longest(a),
        Claim::Given(a, b) => longest(a).max(longest(b)),
        Claim::Compare(v, _) => v.words.keys().flat_map(|k| k.1.chunk_by(|a, b| a == b)).map(<[Factor]>::len).max().unwrap_or(0),
    }
}

/// 仮定が成り立ち、結論が崩れる組。`n` は行列の大きさ
fn counterexample(c: &Claim, letters: &Letters, n: usize, fixed: bool) -> Option<Vec<(String, String)>> {
    let mut names: Vec<(String, u8)> = Vec::new();
    let mut exponential = false;
    {
        let mut put = |n: &str, k: u8| if !names.iter().any(|x| x.0 == n) { names.push((n.into(), k)) };
        fn walk(c: &Claim, see: &mut dyn FnMut(Item)) {
            match c {
                Claim::Both(v) | Claim::Either(v) => v.iter().for_each(|c| walk(c, see)),
                Claim::Not(a) => walk(a, see),
                Claim::Given(a, b) => {
                    walk(a, see);
                    walk(b, see);
                }
                Claim::Compare(v, _) => v.visit(see),
            }
        }
        walk(c, &mut |i| match i {
            Item::Factor(Factor { base: Base::Letter(n), .. }) => put(n, 0),
            Item::Factor(Factor { base: Base::Vector(n), .. }) => put(n, 1),
            Item::Scalar(Scalar::Letter(n)) => put(n, 2),
            Item::Factor(Factor { base: Base::Exp(_), .. }) => exponential = true,
            _ => {}
        });
    }
    // 大きさの文字
    names.retain(|(x, _)| letters.knows(x));
    let matrices: Vec<&String> = letters.matrices.iter().chain(&letters.vectors).chain(&letters.numbers).filter(|x| names.iter().any(|y| y.0 == **x)).collect();
    let kind = |x: &str| names.iter().find(|y| y.0 == x).map_or(0, |y| y.1);
    // 4 次より大きいときは、n 乗で初めて 0 になる行列（1 つ上の対角線に 1）と、簡単なものだけ
    let own = match n { 0..=2 => 0, 3 => LARGER.len(), _ => 1 };
    let pool = if n <= 3 || fixed { POOL.len() } else { 5 };
    let turns = if exponential && pool == POOL.len() { TURNS.len() } else { 0 };
    let sizes: Vec<usize> = matrices.iter().map(|x| match kind(x) { 0 => own + pool + turns, 1 => 9, _ => NUMBERS.len() }).collect();
    let value = |x: &str, k: usize| -> Mat {
        // 縦長の行列は、終わりの列を除いたもの
        if letters.tall.iter().any(|t| t == x) {
            let p = pooled(k.saturating_sub(own));
            return (0..n).map(|i| (0..n - 1).map(|j| if i < 2 && j < 2 { p[2 * i + j] } else if i == j { 1.0 } else { 0.0 }).collect()).collect();
        }
        match kind(x) {
            0 if k < own && n == 3 => LARGER[k].chunks(3).map(<[f64]>::to_vec).collect(),
            0 if k < own => (0..n).map(|i| (0..n).map(|j| f64::from(u8::from(j == i + 1))).collect()).collect(),
            0 => {
                let p = pooled(k - own);
                (0..n).map(|i| (0..n).map(|j| if i < 2 && j < 2 { p[2 * i + j] } else if i == j { p[0] } else { 0.0 }).collect()).collect()
            }
            1 => {
                let p = [[1.0, 0.0], [0.0, 1.0], [1.0, 1.0], [1.0, -1.0], [2.0, 1.0], [0.0, 0.0], [1.0, 2.0], [-1.0, 0.0], [3.0, -1.0]][k];
                (0..n).map(|i| vec![if i < 2 { p[i] } else { 0.0 }]).collect()
            }
            _ => vec![vec![NUMBERS[k]]],
        }
    };
    let mut tried = 0;
    let most: usize = sizes.iter().map(|s| s - 1).sum();
    let mut out: Option<Vec<usize>> = None;
    for total in 0..=most {
        // 番号の和が total の組
        let mut stack: Vec<Vec<usize>> = vec![Vec::new()];
        while let Some(at) = stack.pop() {
            let used: usize = at.iter().sum();
            if at.len() == sizes.len() {
                if used != total {
                    continue;
                }
                tried += 1;
                if tried > TRIES {
                    return pruned(c, &matrices, &sizes, &kind, &value, n).map(|at| shown(&matrices, &at, &kind, &value));
                }
                let find = |x: &str| matrices.iter().position(|m| m.as_str() == x);
                let p = Point {
                    n,
                    matrices: &|x| find(x).map(|k| value(x, at[k])),
                    numbers: &|x| find(x).map(|k| NUMBERS[at[k]]).or(Some(n as f64)),
                };
                if p.truth(c) == Some(false) {
                    out = Some(at);
                    break;
                }
                continue;
            }
            let room: usize = sizes[at.len() + 1..].iter().map(|s| s - 1).sum();
            for k in (0..sizes[at.len()].min(total - used + 1)).rev() {
                if used + k + room >= total {
                    stack.push(at.iter().copied().chain([k]).collect());
                }
            }
        }
        if out.is_some() {
            break;
        }
    }
    Some(shown(&matrices, &out?, &kind, &value))
}

/// 組の数が多いとき: 仮定の等式を、その文字が全部決まった所で確かめながら、1 文字ずつ決める
fn pruned(c: &Claim, letters: &[&String], sizes: &[usize], kind: &dyn Fn(&str) -> u8, value: &dyn Fn(&str, usize) -> Mat, n: usize) -> Option<Vec<usize>> {
    fn parts<'a>(c: &'a Claim, out: &mut Vec<&'a Claim>) {
        match c {
            Claim::Both(v) => v.iter().for_each(|c| parts(c, out)),
            c => out.push(c),
        }
    }
    let Claim::Given(given, _) = c else { return None };
    let mut all = Vec::new();
    parts(given, &mut all);
    // 仮定ごとの、最後に決まる文字
    let last: Vec<usize> = all.iter().map(|g| {
        let hit = Cell::new(0);
        let mut see = |i: Item| {
            let name = match i {
                Item::Factor(Factor { base: Base::Letter(n) | Base::Vector(n), .. }) | Item::Scalar(Scalar::Letter(n)) => n,
                _ => return,
            };
            hit.set(hit.get().max(letters.iter().position(|l| *l == name).unwrap_or(0)));
        };
        fn walk(c: &Claim, see: &mut dyn FnMut(Item)) {
            match c {
                Claim::Both(v) | Claim::Either(v) => v.iter().for_each(|c| walk(c, see)),
                Claim::Not(a) => walk(a, see),
                Claim::Given(a, b) => {
                    walk(a, see);
                    walk(b, see);
                }
                Claim::Compare(v, _) => v.visit(see),
            }
        }
        walk(g, &mut see);
        hit.get()
    }).collect();
    let mut left = TRIES * 2;
    let mut stack: Vec<Vec<usize>> = vec![Vec::new()];
    while let Some(at) = stack.pop() {
        left = left.checked_sub(1)?;
        let find = |x: &str| letters.iter().position(|m| m.as_str() == x).filter(|k| *k < at.len());
        let p = Point { n, matrices: &|x| find(x).map(|k| value(x, at[k])), numbers: &|x| letters.iter().position(|m| m.as_str() == x).map_or(Some(n as f64), |k| at.get(k).map(|v| NUMBERS[*v])) };
        if !at.is_empty() && all.iter().zip(&last).any(|(g, l)| *l + 1 == at.len() && p.truth(g) != Some(true)) {
            continue;
        }
        if at.len() == letters.len() {
            if p.truth(c) == Some(false) {
                return Some(at);
            }
            continue;
        }
        let _ = kind;
        stack.extend((0..sizes[at.len()]).rev().map(|k| at.iter().copied().chain([k]).collect()));
    }
    None
}

/// 反例の値の文
fn shown(matrices: &[&String], at: &[usize], kind: &dyn Fn(&str) -> u8, value: &dyn Fn(&str, usize) -> Mat) -> Vec<(String, String)> {
    let num = |v: f64| match v / std::f64::consts::PI {
        t if v != 0.0 && t.fract() == 0.0 => format!("{}π", crate::critical::num_text(t)),
        _ => crate::critical::num_text(v),
    };
        matrices
            .iter()
            .zip(at.iter().copied())
            .map(|(x, k)| {
                let v = value(x, k);
                let text = match kind(x) {
                    0 => format!("= [{}]", v.iter().map(|r| format!("[{}]", r.iter().map(|x| num(*x)).collect::<Vec<_>>().join(", "))).collect::<Vec<_>>().join(", ")),
                    1 => format!("= ({})", v.iter().map(|r| num(r[0])).collect::<Vec<_>>().join(", ")),
                    _ => format!("= {}", num(NUMBERS[k])),
                };
                ((*x).clone(), text)
            })
            .collect()
}

// ---------------------------------------------------------------------------
// 口
// ---------------------------------------------------------------------------

/// 答え: 真か、反例つきの偽
pub(crate) struct Told {
    pub truth: bool,
    pub at: Vec<(String, String)>,
    /// 逆行列・逆数のある文（両辺が決まる行列についての答え）
    pub partial: bool,
    /// 反例の大きさ
    pub size: usize,
}

/// 大きさ: 決まっていない文字か、数
pub(crate) enum Size {
    Letter(String),
    Fixed(usize),
}

/// この段が読める文か
pub(crate) fn readable(f: &Formula, letters: &Letters, size: &Size) -> bool {
    let (own, mut letters) = match size {
        Size::Letter(n) => (Val::scalar(Scalar::Letter(n.clone())), {
            let mut l = letters.clone();
            l.numbers.push(n.clone());
            l
        }),
        Size::Fixed(n) => (Val::number(rat(*n as i64)), letters.clone()),
    };
    let mut calc = Calc::new(own.clone());
    calc.rules.tall = letters.tall.clone();
    let body = opened(f, &mut letters, &own);
    claim(&mut Reader { calc: &calc, letters: &letters, bound: Vec::new() }, &body).is_some()
}

/// 文の、行列の文字についての ∀ を外した中身 `body` の真偽
pub(crate) fn told(body: &Formula, letters: &Letters, size: &Size, params: &crate::eval::Params, prove: bool, refute: bool) -> Option<Told> {
    let (own, n) = match size {
        Size::Letter(n) => (Val::scalar(Scalar::Letter(n.clone())), 2),
        Size::Fixed(n) => (Val::number(rat(i64::try_from(*n).ok()?)), *n),
    };
    let mut letters = letters.clone();
    let mut names = Vec::new();
    body.collect_vars(&mut names);
    if let Size::Letter(n) = size {
        if !letters.knows(n) && names.contains(n) {
            letters.numbers.push(n.clone());
        }
    }
    let inverted = std::cell::Cell::new(false);
    let _ = body.rewrite_exprs(&|e| {
        inverted.set(inverted.get() || matches!(e, Expr::Bin(BinOp::Pow, _, k) if whole(k).is_some_and(|k| k < 0)) || matches!(e, Expr::Bin(BinOp::Div, _, b) if whole(b).is_none()));
        None
    });
    let partial = inverted.get();
    if refute {
        let mut calc = Calc::new(own.clone());
        calc.rules.tall = letters.tall.clone();
        let body = opened(body, &mut letters, &own);
        // 大きさの文字は、反例の大きさ
        let mut only = letters.clone();
        if let Size::Letter(n) = size {
            only.numbers.retain(|x| x != n);
        }
        if let Some(c) = claim(&mut Reader { calc: &calc, letters: &letters, bound: Vec::new() }, &body) {
            // 大きさを決めていなければ、3 次の行列と、A⁴ のある文なら 4 次の行列も（n 次では Aⁿ = O と Aⁿ⁺¹ = O が同じ）
            let fixed = matches!(size, Size::Fixed(_));
            let sizes = if fixed { n..=n } else { 2..=longest(&c).max(3) };
            if let Some((n, at)) = sizes.into_iter().find_map(|n| Some((n, counterexample(&c, &only, n, fixed)?))) {
                return Some(Told { truth: false, at, partial, size: n });
            }
        }
    }
    let proof = Proof { letters: &letters, size: own, params, given: Vec::new() };
    (prove && proof.holds(body, 0)).then(|| Told { truth: true, at: Vec::new(), partial, size: n })
}

/// 結論の頭の ∀ を外した文（文字の表に足す）
fn opened(f: &Formula, letters: &mut Letters, size: &Val) -> Formula {
    let mut f = f;
    while let Formula::Quant { exists: false, var, range, body } = f {
        let Some(l) = joined(letters, var, range.as_deref(), size) else { break };
        *letters = l;
        f = body;
    }
    f.clone()
}

/// 頭の $\forall A\in M_n(\mathbb R)$ の並びと、中身。正方行列と実数の文字だけのとき
pub(crate) fn heads(f: &Formula, params: &crate::eval::Params) -> Option<(Letters, Size, Formula)> {
    let mut letters = Letters::default();
    let mut size: Option<String> = None;
    let mut f = f;
    while let Formula::Quant { exists: false, var, range, body } = f {
        match range.as_deref() {
            None | Some(SetE::Numbers('ℝ')) => letters.numbers.push(var.clone()),
            Some(SetE::Named(n)) => {
                let (r, c) = n.strip_prefix(super::matrices::SPACE)?.strip_suffix(')')?.split_once('×')?;
                if r != c || size.as_deref().is_some_and(|s| s != r) {
                    return None;
                }
                size = Some(r.into());
                letters.matrices.push(var.clone());
            }
            _ => return None,
        }
        f = body;
    }
    let size = size?;
    let fixed = size.parse::<usize>().ok().or_else(|| params.get(&size).filter(|v| v.im == 0.0 && v.re >= 1.0 && v.re.fract() == 0.0).map(|v| v.re as usize));
    let size = match fixed {
        Some(n) if (1..=4).contains(&n) => Size::Fixed(n),
        Some(_) => return None,
        // 整数でないスライダーは、大きさにならない
        None if crate::expand::is_defined(&size) || params.contains_key(&size) => return None,
        None => Size::Letter(size),
    };
    Some((letters, size, f.clone()))
}

/// 決めていない行列の文字だけの逆行列 $A^{-1}$・$(AB)^{-1}$ があるか（零行列を入れると、値が無い）
fn inverts(f: &Formula, letters: &Letters) -> bool {
    let hit = Cell::new(false);
    fn bare(e: &Expr, letters: &Letters) -> bool {
        match e {
            Expr::Var(n) => letters.matrices.contains(n),
            Expr::Bin(BinOp::Mul, a, b) => bare(a, letters) && bare(b, letters),
            _ => false,
        }
    }
    let _ = f.rewrite_exprs(&|e| {
        hit.set(hit.get() || matches!(e, Expr::Bin(BinOp::Pow, a, k) if whole(k).is_some_and(|k| k < 0) && bare(a, letters)));
        None
    });
    hit.get()
}

/// 逆行列・指数関数・微分・極限のある文（成分に直すと式が大きくなる）
fn heavy(f: &Formula) -> bool {
    let hit = Cell::new(false);
    let _ = f.rewrite_exprs(&|e| {
        let one = match e {
            Expr::Bin(BinOp::Pow, a, k) => matches!(**a, Expr::Const(Constant::E)) || whole(k).is_some_and(|k| k < 0),
            Expr::Binder { op, .. } => op == "lim" || op == "diff",
            Expr::Op { op, .. } => op == "at",
            _ => false,
        };
        hit.set(hit.get() || one);
        None
    });
    hit.get()
}

fn differentiated(e: &Expr, n: &str) -> bool {
    let hit = Cell::new(false);
    let _ = e.rewrite(&|x| {
        hit.set(hit.get() || matches!(x, Expr::Binder { op, var, .. } if op == "diff" && var == n));
        None
    });
    hit.get()
}

/// 数の文字が、どの等式・不等式でも両辺にあるか（$\det A=k$ は k を決める式）
fn balanced(f: &Formula, n: &str) -> bool {
    let uses = |e: &Expr| {
        let hit = Cell::new(e.uses_var(n));
        let _ = e.rewrite(&|x| {
            hit.set(hit.get() || matches!(x, Expr::Binder { var, .. } if var == n));
            None
        });
        hit.get()
    };
    match f {
        // 微分する文字は、動く文字
        Formula::Chain(c) if c.exprs.iter().any(|e| differentiated(e, n)) => true,
        Formula::Chain(c) => c.exprs.iter().all(uses) || !c.exprs.iter().any(uses),
        Formula::Ne(a, b) => uses(a) == uses(b),
        Formula::Not(a) => balanced(a, n),
        Formula::And(v) | Formula::Or(v) => v.iter().all(|g| balanced(g, n)),
        Formula::Implies(a, b) | Formula::Iff(a, b) => balanced(a, n) && balanced(b, n),
        Formula::Quant { body, .. } => balanced(body, n),
        _ => false,
    }
}

/// 頭が $\forall A\in M_n(\mathbb R)$ の行の答え。`late` なら、ほかの道で決まらなかった後
pub(crate) fn row(source: &str, f: &Formula, params: &crate::eval::Params, late: bool) -> Option<Result<crate::equation::Plot, String>> {
    let (mut letters, size, body) = heads(f, params)?;
    if !late && matches!(size, Size::Fixed(_)) && !heavy(&body) {
        return None;
    }
    let mut free = Vec::new();
    body.collect_vars(&mut free);
    let mut used: Vec<String> = Vec::new();
    let mut loose: Vec<String> = Vec::new();
    for v in free {
        let own = matches!(&size, Size::Letter(n) if *n == v);
        if letters.knows(&v) || own {
            continue;
        }
        if params.contains_key(&v) {
            used.push(v);
        } else if crate::expand::is_defined(&v) {
            return None;
        } else if matches!(v.as_str(), "T" | "I" | "O" | "E") {
            continue;
        } else if v.chars().count() == 1 && v.chars().all(char::is_lowercase) || crate::parser::is_greek_letter(&v) {
            loose.push(v);
        } else {
            return None;
        }
    }
    let body = crate::logic::substitute(&body, &|n| if used.iter().any(|u| u == n) { params.get(n).filter(|v| v.im == 0.0).map(|v| Expr::Num(v.re)) } else { None });
    // t は、X(t)=e^{tA} の動く文字
    let refute = loose.iter().all(|n| n == "t" || balanced(&body, n));
    letters.numbers.extend(loose);
    let face = || letters.matrices.iter().map(|n| crate::expand::screen_name(n)).collect::<Vec<_>>().join("、");
    let answer = told(&body, &letters, &size, params, true, refute);
    // 書いてある ∀A∈M_2(ℝ) は、逆行列の無い A も入るので、値の無いことを言う今までの道へ
    if matches!((&answer, &size), (Some(t), Size::Fixed(_)) if t.truth && t.partial) && !crate::matrix_letters::headed(source) {
        // 仮定の無い等式なら、逆行列の無い A で値が無いことは、もう分かっている
        if matches!(body, Formula::Chain(_)) && inverts(&body, &letters) {
            crate::expand::set_kind("真か偽か、この方法では決められません（式の値が無い行列（逆行列の無い行列など）があるので、すべてで成り立つとは言えません）".into());
            return Some(Ok(crate::equation::Plot::Multi(Vec::new())));
        }
        return None;
    }
    let mut kind = match (&answer, &size) {
        (Some(t), _) if t.truth => {
            let both = if t.partial { "両辺が決まる" } else { "" };
            let which = match &size {
                Size::Letter(_) => "どの大きさの正方行列".to_string(),
                Size::Fixed(n) => format!("どの {n} 次の正方行列"),
            };
            format!("成り立つ（真）。{both}{which} {} でも（積の順を保った計算で確かめました）", face())
        }
        (Some(t), _) => {
            let list = t.at.iter().map(|(n, v)| format!("{} {v}", crate::expand::screen_name(n))).collect::<Vec<_>>().join("、");
            match &size {
                Size::Letter(n) => format!("成り立たない（偽）。反例（{n} = {}）: {list}", t.size),
                Size::Fixed(_) => format!("成り立たない（偽）。反例: {list}"),
            }
        }
        (None, Size::Fixed(_)) => return None,
        (None, Size::Letter(n)) if !heavy(&body) && refute => match crate::expand::isolated(|| super::matrices::sized(f, n, 2, params)) {
            Some((false, at)) => {
                let list = at.iter().map(|(n, v)| format!("{} {v}", crate::expand::screen_name(n))).collect::<Vec<_>>().join("、");
                format!("成り立たない（偽）。{n} = 2 で成り立ちません{}", if list.is_empty() { String::new() } else { format!("。反例: {list}") })
            }
            Some((true, _)) => format!("{n} = 2 では成り立ちますが、どの大きさ {n} でも成り立つかは、この方法では決められません"),
            None => "真か偽か、この方法では決められません".into(),
        },
        (None, Size::Letter(_)) => "真か偽か、この方法では決められません".into(),
    };
    crate::views::note_sliders(source, params);
    crate::expand::note_params(&used);
    if !used.is_empty() {
        kind += &format!("（{} のとき）", used.iter().filter_map(|n| params.get(n).map(|v| format!("{} = {}", crate::expand::screen_name(n), v.re))).collect::<Vec<_>>().join("、"));
    }
    if let Some(n) = crate::matrix_letters::undeclared::note(source) {
        crate::expand::add_note(&n);
    }
    crate::expand::set_kind(kind);
    Some(Ok(crate::equation::Plot::Multi(Vec::new())))
}

/// 大文字 `names` を正方行列と読むと、いつも成り立つと示せるか
pub(crate) fn always(f: &Formula, names: &[String], size: &str, params: &crate::eval::Params) -> bool {
    let letters = Letters { matrices: names.to_vec(), ..Letters::default() };
    told(f, &letters, &Size::Letter(size.into()), params, true, false).is_some()
}

/// 数と読めば成り立つ等式が、大文字を行列と読むと崩れるなら、その反例の文
pub(crate) fn broken(sides: &[Expr], capital: &[String], numbers: &[String], params: &crate::eval::Params) -> Option<String> {
    let f = Formula::Chain(Chain { exprs: sides.to_vec(), rels: vec![Rel::Eq; sides.len() - 1], pos: vec![0; sides.len()] });
    let letters = Letters { matrices: capital.to_vec(), numbers: numbers.to_vec(), ..Letters::default() };
    let t = told(&f, &letters, &Size::Letter("n".into()), params, false, true)?;
    Some(t.at.iter().map(|(n, v)| format!("{} {v}", crate::expand::screen_name(n))).collect::<Vec<_>>().join("、"))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ask(text: &str, names: &[&str]) -> Option<bool> {
        let f = crate::parser::parse_formula(text, &[]).unwrap();
        let letters = Letters { matrices: names.iter().map(|n| n.to_string()).collect(), ..Letters::default() };
        told(&f, &letters, &Size::Letter("n".into()), &crate::eval::Params::new(), true, true).map(|t| t.truth)
    }

    /// $t=3$・$A=\begin{pmatrix}1&2\\3&4\end{pmatrix}$ の $e^{tA}$ は 10⁷ ほどで、丸めの差を反例と言わない
    #[test]
    fn rounding_is_not_a_counterexample() {
        for (row, want) in [
            ("AB=BA⇒e^(t*A)e^(t*B)=e^(t*(A+B))", Some(true)),
            ("AB=BA⇒@diff(t) (e^(t*A)e^(t*B))=(A+B)e^(t*A)e^(t*B)", Some(true)),
            ("@diff(t) (e^(t*A)e^(t*B))=(A+B)e^(t*A)e^(t*B)", Some(false)),
            ("e^(2*A)=(e^(A))^(2)", Some(true)),
            ("e^(3*A)=(e^(A))^(2)", Some(false)),
        ] {
            let f = crate::parser::parse_formula(row, &[]).unwrap();
            let letters = Letters { matrices: vec!["A".into(), "B".into()], numbers: vec!["t".into()], ..Letters::default() };
            let got = told(&f, &letters, &Size::Letter("n".into()), &crate::eval::Params::new(), true, true).map(|t| t.truth);
            assert_eq!(got, want, "{row}");
        }
    }

    #[test]
    fn products_keep_their_order() {
        for (row, want) in [
            ("(A+B)^2=A^2+2AB+B^2", false),
            ("(A+B)^2=A^2+AB+BA+B^2", true),
            ("AB=BA⇒(A+B)^2=A^2+2AB+B^2", true),
            ("(AB)^(-1)=B^(-1)A^(-1)", true),
            ("(AB)^(-1)=A^(-1)B^(-1)", false),
            ("AB=I⇒BA=I", true),
            ("A^(T)A=I⇒A^(-1)=A^(T)", true),
            ("A^(3)=O⇒(I-A)^(-1)=I+A+A^(2)", true),
            ("A^(3)=O⇒(I-A)^(-1)=I+A", false),
            ("@det(A)≠0∧AB=AC⇒B=C", true),
            ("AB=AC⇒B=C", false),
        ] {
            assert_eq!(ask(row, &["A", "B", "C"]), Some(want), "{row}");
        }
    }

    #[test]
    fn traces_and_determinants_of_any_size() {
        for (row, want) in [
            ("@tr(ABC)=@tr(CAB)", true),
            ("@tr(ABC)=@tr(ACB)", false),
            ("@det(2A)=2^(n)*@det(A)", true),
            ("@det(2A)=2*@det(A)", false),
            ("@det(I+AB)=@det(I+BA)", true),
            ("B=C^(-1)AC⇒@det(B)=@det(A)", true),
            ("B=C^(-1)AC⇒@tr(B)=@tr(A)", true),
            ("A^(T)A=I⇒abs(@det(A))=1", true),
            ("A^(T)A=I⇒@det(A)=1", false),
            ("@rank(AB)<=@rank(A)", true),
            ("@rank(AB)=@rank(A)", false),
            ("@rank(A+B)<=@rank(A)+@rank(B)", true),
            ("A^2=A⇒@tr(A)=@rank(A)", true),
            ("@tr(A^(T)A)>=0", true),
        ] {
            assert_eq!(ask(row, &["A", "B", "C"]), Some(want), "{row}");
        }
    }

    #[test]
    fn exponentials_and_slopes() {
        for (row, want) in [
            ("@diff(t) e^(tA)=A e^(tA)", true),
            ("@diff(t) e^(tA)=e^(tA) A", true),
            ("@diff(t) e^(2tA)=A e^(2tA)", false),
            ("e^(A+B)=e^(A)e^(B)", false),
            ("AB=BA⇒e^(A+B)=e^(A)e^(B)", true),
            ("@det(e^(A))=e^(@tr(A))", true),
            ("e^(B^(-1)AB)=B^(-1)e^(A)B", true),
            ("@lim(t,0) (((A+tB)^2-A^2)/(t))=AB+BA", true),
            ("@lim(t,0) (((A+tB)^2-A^2)/(t))=2AB", false),
            ("@lim(t,0) (((A+tB)^(-1)-A^(-1))/(t))=-A^(-1)B A^(-1)", true),
            ("@lim(t,0) ((@det(I+tA)-1)/(t))=@tr(A)", true),
            ("@diff(t) (e^(tA)B e^(-tA))=e^(tA)(AB-BA)e^(-tA)", true),
        ] {
            let f = crate::parser::parse_formula(row, &[]).unwrap();
            let letters = Letters { matrices: vec!["A".into(), "B".into()], numbers: vec!["t".into()], ..Letters::default() };
            assert_eq!(told(&f, &letters, &Size::Letter("n".into()), &crate::eval::Params::new(), true, true).map(|t| t.truth), Some(want), "{row}");
        }
    }
}
