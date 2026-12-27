//! 次元によらない領域の積分の公式（重積分の次元を上げる mi1）。
//!
//! - **ディリクレの積分**（[`moments`]）: 条件が $\sum_i c_i\lvert x_i\rvert^{p_i}\le R$（球・楕円体・$\lvert x\rvert+\lvert y\rvert+\cdots\le1$・単体・
//!   $x^4+y^4+\cdots\le1$）の領域と、その球殻・象限。中身は単項式 $\prod x_i^{\alpha_i}$ の和と、和 $S=\sum c_i\lvert x_i\rvert^{p_i}$ の関数の積:
//!   $$\int_{x_i\ge0,\ S\le R}\prod x_i^{\alpha_i}dx=\prod_i\frac{\Gamma(a_i)}{p_i c_i^{a_i}}\cdot\frac{R^{a}}{\Gamma(1+a)},\quad a_i=\frac{\alpha_i+1}{p_i},\ a=\sum a_i$$
//!   象限に限らない変数は、偶数のべきなら 2 倍、奇数なら 0。$x^2+xy+y^2+2x$ のような 2 次式は、先に平方完成で $\sum c_iu_i^2$ に直す（ヤコビアン 1）
//! - **多面体**（[`polytope`]）: 条件が全部 1 次式なら、同次式 $f$（次数 $d$）の積分は面の積分の和
//!   $\int_Pf=\frac1{n+d}\sum_i\frac{b_i}{\lvert a_i\rvert}\int_{F_i}f$（$P=\{a_i\cdot x\le b_i\}$。ラセールの公式）。面の上で変数を 1 つ消して、点になるまでくり返す
//!
//! どちらも、当てはまらない条件・中身には None（ほかの道へ）

use super::diff::subst;
use super::num::{self, Rat};
use super::term::{add, call, mul, neg, pow, sub, Term};
use super::{ball, exhausted, spend};
use crate::functions::Func;
use std::collections::BTreeMap;

/// 条件 $g\ge0$ の並びの領域の上の、中身 `f` の積分。`names` は積分の変数
pub(crate) fn region(f: &Term, names: &[String], conds: &[Term]) -> Option<Term> {
    moments(f, names, conds).or_else(|| polytope(f, names, conds)).filter(|v| !exhausted() && !v.has_division_by_zero())
}

/// 数の式の近似値（実数でなければ None）
fn real(t: &Term) -> Option<f64> {
    if !t.is_number() {
        return None;
    }
    let (re, im) = ball::value(t, 64).ok()?.to_f64();
    (im == 0.0 && re.is_finite()).then_some(re)
}

/// 数の式の符号（0 と区別できなければ、式が 0 のときだけ 0）
fn sign(t: &Term) -> Option<i32> {
    if t.is_zero() {
        return Some(0);
    }
    if let Some(q) = t.as_rat() {
        return Some(num::sign(q));
    }
    let v = real(t)?;
    (v.abs() > 1e-15).then_some(if v > 0.0 { 1 } else { -1 })
}

fn half() -> Term {
    Term::rat(1, 2)
}

fn inverse(t: Term) -> Term {
    pow(t, Term::int(-1))
}

// ---------------------------------------------------------------- 単項式の和

/// 変数 1 つのべき: $\lvert x\rvert^{p}$（`odd` なら $\operatorname{sgn}x$ も掛ける。$x^3=\lvert x\rvert^3\operatorname{sgn}x$）
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
struct Power {
    p: Rat,
    odd: bool,
}

type Mono = Vec<Power>;

/// 単項式の和
#[derive(Debug, Clone, Default)]
struct Sum {
    terms: BTreeMap<Mono, Term>,
    /// $x_i\ge0$ でだけ正しい変数（$\sqrt{x_i}$ を使った）
    needs: Vec<bool>,
}

impl Sum {
    fn constant(n: usize, c: Term) -> Sum {
        let mut terms = BTreeMap::new();
        if !c.is_zero() {
            terms.insert(vec![Power { p: Rat::ZERO, odd: false }; n], c);
        }
        Sum { terms, needs: vec![false; n] }
    }

    fn put(&mut self, m: Mono, c: Term) {
        spend(1);
        let new = match self.terms.get(&m) {
            Some(old) => add(vec![old.clone(), c]),
            None => c,
        };
        if new.is_zero() {
            self.terms.remove(&m);
        } else {
            self.terms.insert(m, new);
        }
    }

    fn plus(mut self, o: Sum) -> Sum {
        for (m, c) in o.terms {
            self.put(m, c);
        }
        for (a, b) in self.needs.iter_mut().zip(&o.needs) {
            *a |= b;
        }
        self
    }

    fn times(&self, o: &Sum) -> Sum {
        let mut out = Sum { terms: BTreeMap::new(), needs: self.needs.iter().zip(&o.needs).map(|(a, b)| a | b).collect() };
        for (m, c) in &self.terms {
            for (k, d) in &o.terms {
                if exhausted() {
                    return out;
                }
                let both = m.iter().zip(k).map(|(a, b)| Power { p: a.p.clone() + b.p.clone(), odd: a.odd != b.odd }).collect();
                out.put(both, mul(vec![c.clone(), d.clone()]));
            }
        }
        out
    }

    fn read(t: &Term, names: &[String]) -> Option<Sum> {
        let n = names.len();
        if !names.iter().any(|v| super::integrate::has(t, v)) {
            return t.is_number().then(|| Sum::constant(n, t.clone()));
        }
        match t {
            Term::Sym(s) => {
                let i = names.iter().position(|v| v == s)?;
                let mut m = vec![Power { p: Rat::ZERO, odd: false }; n];
                m[i] = Power { p: Rat::ONE, odd: true };
                Some(Sum { terms: BTreeMap::from([(m, Term::one())]), needs: vec![false; n] })
            }
            Term::Add(v) => v.iter().try_fold(Sum::constant(n, Term::zero()), |s, u| Some(s.plus(Sum::read(u, names)?))),
            Term::Mul(v) => v.iter().try_fold(Sum::constant(n, Term::one()), |s, u| Some(s.times(&Sum::read(u, names)?))),
            Term::Pow(b, e) => {
                let q = e.as_rat()?;
                let base = Sum::read(b, names)?;
                if let Some(k) = num::as_int(q).and_then(|k| u32::try_from(&k).ok()) {
                    let mut out = Sum::constant(n, Term::one());
                    for _ in 0..k {
                        out = out.times(&base);
                        if exhausted() {
                            return None;
                        }
                    }
                    return Some(out);
                }
                // 単項式の、整数でないべき・負のべき
                let (m, c) = base.terms.iter().next().filter(|_| base.terms.len() == 1)?;
                if sign(c)? <= 0 && num::as_int(q).is_none() {
                    return None;
                }
                let mut needs = base.needs.clone();
                let whole = num::as_int(q);
                let m = m
                    .iter()
                    .enumerate()
                    .map(|(i, w)| {
                        let odd = w.odd && whole.as_ref().is_some_and(|k| num::modulo(k, &num::Int::from(2)) == num::Int::ONE);
                        needs[i] |= w.odd && whole.is_none();
                        Power { p: w.p.clone() * q.clone(), odd }
                    })
                    .collect();
                Some(Sum { terms: BTreeMap::from([(m, pow(c.clone(), e.as_ref().clone()))]), needs })
            }
            Term::Fn(Func::Abs, a) if a.len() == 1 => {
                let base = Sum::read(&a[0], names)?;
                let (m, c) = base.terms.iter().next().filter(|_| base.terms.len() == 1)?;
                let c = if sign(c)? < 0 { neg(c.clone()) } else { c.clone() };
                Some(Sum { terms: BTreeMap::from([(m.iter().map(|w| Power { p: w.p.clone(), odd: false }).collect(), c)]), needs: base.needs.clone() })
            }
            _ => None,
        }
    }

    fn at_zero(&self) -> Term {
        self.terms.iter().find(|(m, _)| m.iter().all(|w| w.p.is_zero())).map_or(Term::zero(), |(_, c)| c.clone())
    }
}

// ---------------------------------------------------------------- ディリクレの積分

/// 変数 1 つだけの 1 次の条件 $c x_i+d\ge0$ を、端 $-d/c$ に。(変数の番号, 端, 下の端か)
fn single(g: &Term, names: &[String]) -> Option<(usize, Term, bool)> {
    let used: Vec<usize> = (0..names.len()).filter(|&i| super::integrate::has(g, &names[i])).collect();
    let [i] = used.as_slice() else { return None };
    let v = &names[*i];
    let c = super::diff::diff(g, v).ok().filter(Term::is_number)?;
    let s = sign(&c).filter(|s| *s != 0)?;
    Some((*i, mul(vec![neg(subst(g, v, &Term::zero())), inverse(c)]), s > 0))
}

/// 2 次式の条件の平方完成: `g` $=R-Q(x)$ が 2 次の多項式で、2 つの変数の積か 1 次の項があれば、変数を順にずらして $R-\sum c_iu_i^2$ にする。
/// `all` の全部に同じ置き換えをする（ヤコビアンは 1）
fn completed(g: usize, all: &mut [Term], names: &[String]) -> Option<()> {
    let two = Rat::from(num::Int::from(2));
    let first = Sum::read(&all[g], names)?;
    let degree = |m: &Mono| m.iter().fold(Rat::ZERO, |s, w| s + w.p.clone());
    let plain = |m: &Mono| m.iter().all(|w| num::as_int(&w.p).is_some_and(|k| w.odd == (num::modulo(&k, &num::Int::from(2)) == num::Int::ONE)));
    if first.terms.keys().any(|m| degree(m) > two || !plain(m)) || !first.terms.keys().any(|m| degree(m) == two) {
        return None;
    }
    let square = |m: &Mono| m.iter().filter(|w| !w.p.is_zero()).count() == 1 && degree(m) == two;
    if first.terms.keys().all(|m| square(m) || degree(m).is_zero()) {
        return Some(());
    }
    for (i, v) in names.iter().enumerate() {
        // g = −a v² + b v + …
        let a = mul(vec![Term::rat(-1, 2), super::diff::diff(&super::diff::diff(&all[g], v).ok()?, v).ok()?]);
        if sign(&a)? <= 0 {
            return None;
        }
        let b = subst(&super::diff::diff(&all[g], v).ok()?, v, &Term::zero());
        if b.is_zero() {
            continue;
        }
        debug_assert!(names[..i].iter().all(|w| !super::integrate::has(&b, w)));
        let moved = add(vec![Term::Sym(v.clone()), mul(vec![half(), b, inverse(a)])]);
        for t in all.iter_mut() {
            *t = subst(t, v, &moved);
        }
        // 展開して、消えた項を落とす
        all[g] = back(&Sum::read(&all[g], names)?, names);
    }
    Some(())
}

/// 単項式の和を式に（整数のべきだけ。平方完成の途中の 2 次式）
fn back(s: &Sum, names: &[String]) -> Term {
    add(s
        .terms
        .iter()
        .map(|(m, c)| mul(std::iter::once(c.clone()).chain(m.iter().zip(names).filter(|(w, _)| !w.p.is_zero()).map(|(w, v)| pow(Term::Sym(v.clone()), Term::Num(w.p.clone())))).collect()))
        .collect())
}

/// 条件 $R-\sum c_i\lvert x_i\rvert^{p_i}\ge0$（`flip` なら逆向き。球殻の内側）
struct Shape {
    r: Term,
    c: Vec<Term>,
    p: Vec<Rat>,
}

/// 和 `g` の形。`sides[i]` は変数 i の象限（1: ≥ 0、−1: ≤ 0、0: 全部）
fn shape(g: &Sum, sides: &[i32]) -> Option<Shape> {
    let n = sides.len();
    let mut out = Shape { r: g.at_zero(), c: vec![Term::zero(); n], p: vec![Rat::ZERO; n] };
    for (m, c) in &g.terms {
        let used: Vec<usize> = (0..n).filter(|&i| !m[i].p.is_zero()).collect();
        let i = match used.as_slice() {
            [] => continue,
            [i] => *i,
            _ => return None,
        };
        if !out.c[i].is_zero() || num::sign(&m[i].p) <= 0 || (m[i].odd && sides[i] == 0) {
            return None;
        }
        out.c[i] = if m[i].odd && sides[i] < 0 { c.clone() } else { neg(c.clone()) };
        out.p[i] = m[i].p.clone();
    }
    out.p.iter().all(|p| !p.is_zero()).then_some(out)
}

/// $\int\prod x_i^{\alpha_i}$ の、$R^a/\Gamma(1+a)$ の前の係数と $a$。積分できない端（$\alpha\le-1$）は None
fn coefficient(m: &Mono, s: &Shape, sides: &[i32]) -> Option<(Term, Rat)> {
    let mut parts = Vec::new();
    let mut total = Rat::ZERO;
    for (i, w) in m.iter().enumerate() {
        let a = (w.p.clone() + Rat::ONE) / s.p[i].clone();
        if num::sign(&a) <= 0 {
            return None;
        }
        parts.push(match (sides[i], w.odd) {
            (0, true) => Term::zero(),
            (0, false) => Term::int(2),
            (-1, true) => Term::int(-1),
            _ => Term::one(),
        });
        parts.push(call(Func::Gamma, vec![Term::Num(a.clone())]));
        parts.push(Term::Num(Rat::ONE / s.p[i].clone()));
        parts.push(pow(s.c[i].clone(), Term::Num(-a.clone())));
        total += a;
    }
    Some((mul(parts), total))
}

/// 中身を、単項式の和と $S$ の関数の積に分ける。(単項式の和, $S$ の関数（文字 `s`。無ければ 1）)
fn radial(f: &Term, names: &[String], s: &Shape, sides: &[i32], letter: &str) -> Option<(Sum, Term)> {
    let factors = match f {
        Term::Mul(v) => v.clone(),
        o => vec![o.clone()],
    };
    let mut poly = Sum::constant(names.len(), Term::one());
    let mut rest = Vec::new();
    for t in factors {
        match Sum::read(&t, names) {
            Some(p) => poly = poly.times(&p),
            None => rest.push(t),
        }
    }
    if rest.is_empty() {
        return Some((poly, Term::one()));
    }
    let g = mul(rest);
    // x_0 = (S/c_0)^{1/p_0}、ほかは 0 を入れた式
    let sym = Term::Sym(letter.into());
    let first = pow(mul(vec![sym.clone(), inverse(s.c[0].clone())]), Term::Num(Rat::ONE / s.p[0].clone()));
    let mut h = subst(&g, &names[0], &if sides[0] < 0 { neg(first) } else { first });
    for v in &names[1..] {
        h = subst(&h, v, &Term::zero());
    }
    let mut asm = super::assume::Assumptions::default();
    asm.set(letter, super::assume::Props::POSITIVE);
    let h = super::assume::refine(&h, &asm);
    if h.has_division_by_zero() {
        return None;
    }
    // 4 点で、g(x) = h(S(x)) を確かめる
    for k in 1..=4i64 {
        let at: Vec<Term> = (0..names.len()).map(|i| {
            let v = Term::rat((k * 7 + i as i64 * 5) % 11 + 1, 13);
            if sides[i] < 0 || sides[i] == 0 && (k + i as i64) % 2 == 0 { neg(v) } else { v }
        }).collect();
        let size = add((0..names.len()).map(|i| {
            let a = if real(&at[i]).is_some_and(|v| v < 0.0) { neg(at[i].clone()) } else { at[i].clone() };
            mul(vec![s.c[i].clone(), pow(a, Term::Num(s.p[i].clone()))])
        }).collect());
        let left = names.iter().zip(&at).fold(g.clone(), |t, (v, x)| subst(&t, v, x));
        let right = subst(&h, letter, &size);
        let (a, b) = (real(&left)?, real(&right)?);
        if (a - b).abs() > 1e-12 * a.abs().max(b.abs()).max(1e-300) {
            return None;
        }
    }
    Some((poly, h))
}

/// 条件が $\sum c_i\lvert x_i\rvert^{p_i}\le R$ の形の領域
pub(crate) fn moments(f: &Term, names: &[String], conds: &[Term]) -> Option<Term> {
    let n = names.len();
    // 変数 1 つだけの端と、変数がいくつも出てくる条件
    let mut ends: Vec<(usize, Term, bool)> = Vec::new();
    let mut work: Vec<Term> = Vec::new();
    for g in conds {
        if n > 1 {
            if let Some(e) = single(g, names) {
                ends.push(e);
                continue;
            }
        }
        if g.is_number() {
            if sign(g)? < 0 {
                return Some(Term::zero());
            }
            continue;
        }
        work.push(g.clone());
    }
    if !(1..=2).contains(&work.len()) {
        return None;
    }
    let mains = work.len();
    work.push(f.clone());
    // 1 次の項のある変数は、書いてある端から測る（x ≥ 1 なら x = 1 + u）
    let first = Sum::read(&work[0], names)?;
    let quadratic = first.terms.keys().any(|m| m.iter().any(|w| w.p == Rat::from(num::Int::from(2)) && !w.odd));
    let mut sides = vec![0; n];
    if !quadratic {
        for (i, v) in names.iter().enumerate() {
            let slope = first.terms.iter().find(|(m, _)| m[i].odd && m[i].p == Rat::ONE).map(|(_, c)| c.clone());
            let Some(slope) = slope else { continue };
            // R − c x の c > 0 なら下の端が要る
            let low = sign(&slope)? < 0;
            let mut best: Option<Term> = None;
            for (_, e, _) in ends.iter().filter(|(k, _, l)| *k == i && *l == low) {
                let tighter = match &best {
                    None => true,
                    Some(b) => (sign(&sub(e.clone(), b.clone()))? > 0) == low,
                };
                if tighter {
                    best = Some(e.clone());
                }
            }
            let e = best?;
            sides[i] = if low { 1 } else { -1 };
            if !e.is_zero() {
                let moved = add(vec![Term::Sym(v.clone()), e.clone()]);
                for t in &mut work {
                    *t = subst(t, v, &moved);
                }
                for (_, t, _) in ends.iter_mut().filter(|(k, _, _)| *k == i) {
                    *t = sub(t.clone(), e.clone());
                }
            }
        }
    } else {
        let before = work.clone();
        completed(0, &mut work, names)?;
        // ずらした変数の端は、もとの変数の端でなくなる
        if before != work && !ends.is_empty() {
            return None;
        }
    }
    let sums: Vec<Sum> = work[..mains].iter().map(|g| Sum::read(g, names)).collect::<Option<_>>()?;
    for (i, e, low) in &ends {
        if e.is_zero() && sides[*i] == 0 {
            sides[*i] = if *low { 1 } else { -1 };
        }
    }
    for s in &sums {
        for (i, need) in s.needs.iter().enumerate() {
            match (need, sides[i]) {
                (true, 0) => sides[i] = 1,
                (true, -1) => return None,
                _ => {}
            }
        }
    }
    // 外側（c > 0）と、球殻の内側（c < 0）
    let (mut outer, mut inner) = (None, None);
    for s in &sums {
        let s = shape(s, &sides)?;
        match s.c.iter().map(sign).collect::<Option<Vec<_>>>()? {
            v if v.iter().all(|w| *w > 0) && outer.is_none() => outer = Some(s),
            v if v.iter().all(|w| *w < 0) && inner.is_none() => inner = Some(s),
            _ => return None,
        }
    }
    let outer = outer?;
    if sign(&outer.r)? <= 0 {
        return Some(Term::zero());
    }
    // 球殻の内側の半径を、外側と同じ係数の和で
    let hole = match &inner {
        None => Term::zero(),
        Some(s) => {
            let k = mul(vec![neg(outer.c[0].clone()), inverse(s.c[0].clone())]);
            let same = (0..n).all(|i| s.p[i] == outer.p[i] && add(vec![mul(vec![k.clone(), s.c[i].clone()]), outer.c[i].clone()]).is_zero());
            if !same {
                return None;
            }
            neg(mul(vec![k, s.r.clone()]))
        }
    };
    let hole = if sign(&hole)? <= 0 { Term::zero() } else { hole };
    if sign(&sub(outer.r.clone(), hole.clone()))? <= 0 {
        return Some(Term::zero());
    }
    // 残った端は、領域の外にあるときだけ落とせる
    for (i, e, low) in &ends {
        let v = real(e)?;
        if v == 0.0 && sides[*i] == if *low { 1 } else { -1 } {
            continue;
        }
        let reach = (real(&outer.r)? / real(&outer.c[*i])?).powf(1.0 / real(&Term::Num(outer.p[*i].clone()))?);
        let (a, b) = (if sides[*i] > 0 { 0.0 } else { -reach }, if sides[*i] < 0 { 0.0 } else { reach });
        if if *low { v > a - 1e-12 * reach && !(v <= a) } else { v < b + 1e-12 * reach && !(v >= b) } {
            return None;
        }
    }
    let mut letter = "s".to_string();
    while names.contains(&letter) {
        letter.push('s');
    }
    let (poly, h) = radial(&work[mains], names, &outer, &sides, &letter)?;
    if poly.needs.iter().zip(&sides).any(|(need, s)| *need && *s != 1) {
        return None;
    }
    let mut out = Vec::new();
    for (m, c) in &poly.terms {
        let (k, a) = coefficient(m, &outer, &sides)?;
        if k.is_zero() {
            continue;
        }
        let a_term = Term::Num(a.clone());
        let value = if h.is_one() {
            let v = |r: &Term| if r.is_zero() { Term::zero() } else { pow(r.clone(), a_term.clone()) };
            mul(vec![sub(v(&outer.r), v(&hole)), inverse(call(Func::Gamma, vec![Term::Num(a + Rat::ONE)]))])
        } else {
            // ∫_S x^α h(S) = k/Γ(a) ∫ s^{a−1} h(s) ds
            use super::limit::Point;
            let g = mul(vec![h.clone(), pow(Term::Sym(letter.clone()), Term::Num(a - Rat::ONE))]);
            let v = super::definite::definite(&g, &letter, &Point::Finite(hole.clone()), &Point::Finite(outer.r.clone()), &super::assume::Assumptions::default()).ok()?;
            mul(vec![v, inverse(call(Func::Gamma, vec![a_term]))])
        };
        out.push(mul(vec![c.clone(), k, value]));
    }
    Some(add(out))
}

// ---------------------------------------------------------------- 多面体

/// 条件 $a\cdot x\le b$
type Half = (Vec<Rat>, Rat);
/// 多項式（べきの組 → 係数）
type Poly = BTreeMap<Vec<u32>, Rat>;

/// 1 次の係数の式（$a\cdot x\le b$）を、最初の 0 でない係数の大きさが 1 になるようにそろえ、同じ向きのものは狭い方だけ残す。空なら None
fn tidy(hs: Vec<Half>) -> Option<Vec<Half>> {
    let mut out: BTreeMap<Vec<Rat>, Rat> = BTreeMap::new();
    for (a, b) in hs {
        let Some(k) = a.iter().find(|c| !c.is_zero()).cloned() else {
            if num::sign(&b) < 0 {
                return None;
            }
            continue;
        };
        let k = if num::sign(&k) < 0 { -k } else { k };
        let a: Vec<Rat> = a.into_iter().map(|c| c / k.clone()).collect();
        let b = b / k;
        match out.get(&a) {
            Some(old) if *old <= b => {}
            _ => {
                out.insert(a, b);
            }
        }
    }
    Some(out.into_iter().collect())
}

/// 端の書いてある変数から順に、ほかの変数の端を広めに決める。全部に両端があれば有界
fn bounded(hs: &[Half], n: usize) -> bool {
    let (mut lo, mut hi): (Vec<Option<Rat>>, Vec<Option<Rat>>) = (vec![None; n], vec![None; n]);
    for _ in 0..2 * n {
        for (a, b) in hs {
            for i in (0..n).filter(|&i| !a[i].is_zero()) {
                // a_i x_i ≤ b − Σ_{j≠i} a_j x_j の最大
                let most = (0..n).filter(|&j| j != i && !a[j].is_zero()).try_fold(b.clone(), |s, j| {
                    let e = if num::sign(&a[j]) > 0 { &lo[j] } else { &hi[j] };
                    e.as_ref().map(|e| s - a[j].clone() * e.clone())
                });
                let Some(most) = most else { continue };
                let v = most / a[i].clone();
                let (slot, tighter) = if num::sign(&a[i]) > 0 { (&mut hi[i], hi_less as fn(&Rat, &Rat) -> bool) } else { (&mut lo[i], lo_more as fn(&Rat, &Rat) -> bool) };
                if slot.as_ref().is_none_or(|old| tighter(&v, old)) {
                    *slot = Some(v);
                }
            }
        }
        if lo.iter().chain(&hi).all(Option::is_some) {
            return true;
        }
    }
    false
}

fn hi_less(a: &Rat, b: &Rat) -> bool {
    a < b
}

fn lo_more(a: &Rat, b: &Rat) -> bool {
    a > b
}

/// 多面体の上の多項式の積分（ラセールの公式）。仕事の量を超えたら None
fn lasserre(hs: &[Half], f: &Poly, n: usize) -> Option<Rat> {
    spend(1 + f.len() as u64 / 4);
    if exhausted() {
        return None;
    }
    if f.is_empty() {
        return Some(Rat::ZERO);
    }
    if n == 0 {
        return Some(f.values().fold(Rat::ZERO, |s, c| s + c.clone()));
    }
    let mut total = Rat::ZERO;
    for (k, (a, b)) in hs.iter().enumerate() {
        if b.is_zero() {
            continue;
        }
        // 面 a·x = b の上で x_j を消す: x_j = b/a_j − Σ (a_i/a_j) x_i
        let j = a.iter().position(|c| !c.is_zero())?;
        let line: Vec<Rat> = (0..n).filter(|&i| i != j).map(|i| -(a[i].clone() / a[j].clone())).collect();
        let shift = b.clone() / a[j].clone();
        let mut rest = Vec::with_capacity(hs.len());
        for (l, (c, d)) in hs.iter().enumerate() {
            if l == k {
                continue;
            }
            let keep: Vec<Rat> = (0..n).filter(|&i| i != j).zip(&line).map(|(i, s)| c[i].clone() + c[j].clone() * s.clone()).collect();
            rest.push((keep, d.clone() - c[j].clone() * shift.clone()));
        }
        let Some(rest) = tidy(rest) else { continue };
        // 次数ごとに 1/(n + d) を掛けて、面の上の多項式に
        let mut g = Poly::new();
        for (m, c) in f {
            let d: u32 = m.iter().sum();
            let c = c.clone() / Rat::from(num::Int::from(n as u64 + u64::from(d)));
            let mut part = Poly::from([((0..n).filter(|&i| i != j).map(|i| m[i]).collect::<Vec<u32>>(), c)]);
            for _ in 0..m[j] {
                part = times_line(&part, &line, &shift);
            }
            for (m, c) in part {
                plus(&mut g, m, c);
            }
        }
        let side = if num::sign(&a[j]) < 0 { -a[j].clone() } else { a[j].clone() };
        total += b.clone() / side * lasserre(&rest, &g, n - 1)?;
    }
    Some(total)
}

fn plus(p: &mut Poly, m: Vec<u32>, c: Rat) {
    let new = p.get(&m).cloned().unwrap_or(Rat::ZERO) + c;
    if new.is_zero() {
        p.remove(&m);
    } else {
        p.insert(m, new);
    }
}

/// 多項式 × (shift + Σ line_i x_i)
fn times_line(p: &Poly, line: &[Rat], shift: &Rat) -> Poly {
    let mut out = Poly::new();
    for (m, c) in p {
        if !shift.is_zero() {
            plus(&mut out, m.clone(), c.clone() * shift.clone());
        }
        for (i, l) in line.iter().enumerate().filter(|(_, l)| !l.is_zero()) {
            let mut k = m.clone();
            k[i] += 1;
            plus(&mut out, k, c.clone() * l.clone());
        }
    }
    out
}

/// 条件が全部、有理数の係数の 1 次式で、中身が多項式の領域
fn polytope(f: &Term, names: &[String], conds: &[Term]) -> Option<Term> {
    let n = names.len();
    // 係数の共通の因子 π・√2 などは外に出さない（中身は有理数の係数だけ）
    let poly = |t: &Term| -> Option<Poly> {
        let s = Sum::read(t, names)?;
        s.terms
            .iter()
            .map(|(m, c)| {
                let m = m
                    .iter()
                    .map(|w| {
                        let k = num::as_int(&w.p).and_then(|k| u32::try_from(&k).ok())?;
                        (w.odd == (k % 2 == 1)).then_some(k)
                    })
                    .collect::<Option<Vec<u32>>>()?;
                Some((m, c.as_rat()?.clone()))
            })
            .collect()
    };
    let mut hs = Vec::new();
    for g in conds {
        let p = poly(g)?;
        let mut a = vec![Rat::ZERO; n];
        let mut b = Rat::ZERO;
        for (m, c) in p {
            match m.iter().sum::<u32>() {
                0 => b = c,
                1 => a[m.iter().position(|k| *k == 1)?] = -c,
                _ => return None,
            }
        }
        hs.push((a, b));
    }
    let Some(hs) = tidy(hs) else { return Some(Term::zero()) };
    if !bounded(&hs, n) {
        return None;
    }
    let f = poly(f)?;
    // 空の領域の公式の値は、面の積分がどれも 0 なので 0
    lasserre(&hs, &f, n).map(Term::Num)
}

/// $n$ 次元の球の体積 $\frac{\pi^{n/2}}{\Gamma(n/2+1)}$（テスト用）
#[cfg(test)]
fn unit_ball(n: u64) -> Term {
    mul(vec![pow(Term::Atom(super::term::Atom::Pi), Term::rat(n as i64, 2)), inverse(call(Func::Gamma, vec![Term::rat(n as i64 + 2, 2)]))])
}

#[cfg(test)]
mod tests {
    use super::*;

    fn t(s: &str) -> Term {
        let e = crate::parser::parse(s).unwrap();
        let mut vars = Vec::new();
        e.collect_vars(&mut vars);
        let (defs, params) = (crate::expand::current_defs(), Default::default());
        super::super::convert::Converter::new(&defs, &params).with_letters(&vars, &[], &e).unwrap()
    }

    fn check(f: &str, names: &str, conds: &[&str], want: f64) {
        let names: Vec<String> = names.split(',').map(String::from).collect();
        let conds: Vec<Term> = conds.iter().map(|c| t(c)).collect();
        let got = region(&t(f), &names, &conds).and_then(|v| real(&v));
        assert!(got.is_some_and(|v| (v - want).abs() <= 1e-12 * (1.0 + want.abs())), "∫ {f} {conds:?}: {got:?} ≠ {want}");
    }

    fn none(f: &str, names: &str, conds: &[&str]) {
        let names: Vec<String> = names.split(',').map(String::from).collect();
        let conds: Vec<Term> = conds.iter().map(|c| t(c)).collect();
        assert_eq!(region(&t(f), &names, &conds), None, "{conds:?}");
    }

    #[test]
    fn balls_and_ellipsoids() {
        use std::f64::consts::PI;
        assert!(real(&unit_ball(4)).is_some_and(|v| (v - PI * PI / 2.0).abs() < 1e-14));
        check("1", "x,y,z,w", &["4-x^2-y^2-z^2-w^2"], 8.0 * PI * PI);
        // ∫ x² = V R²/(n + 2)
        check("x^2", "x,y,z,w", &["4-x^2-y^2-z^2-w^2"], 8.0 * PI * PI * 4.0 / 6.0);
        check("x^3+y", "x,y,z,w", &["4-x^2-y^2-z^2-w^2"], 0.0);
        check("1", "x,y,z,w", &["1-x^2-4*y^2-z^2-9*w^2"], PI * PI / 12.0);
        check("1", "a,b,c,d,p", &["1-a^2-b^2-c^2-d^2-p^2"], 8.0 * PI * PI / 15.0);
        check("1", "a,b,c,d,p,q", &["1-a^2-b^2-c^2-d^2-p^2-q^2"], PI.powi(3) / 6.0);
        // 中心をずらす・傾ける: Q = x² + xy + y² + z² + w²（行列式 3/4）
        check("1", "x,y,z,w", &["1-(x-1)^2-y^2-(z+2)^2-w^2"], PI * PI / 2.0);
        check("x", "x,y,z,w", &["1-(x-1)^2-y^2-(z+2)^2-w^2"], PI * PI / 2.0);
        check("1", "x,y,z,w", &["1-x^2-x*y-y^2-z^2-w^2"], PI * PI / 2.0 / 0.75f64.sqrt());
        // 球殻・半球・空
        check("1", "x,y,z,w", &["4-x^2-y^2-z^2-w^2", "x^2+y^2+z^2+w^2-1"], 7.5 * PI * PI);
        check("x", "x,y,z,w", &["1-x^2-y^2-z^2-w^2", "x"], 4.0 * PI / 15.0);
        check("x", "x,y,z,w", &["1-x^2-y^2-z^2-w^2", "-x"], -4.0 * PI / 15.0);
        check("1", "x,y,z,w", &["-1-x^2-y^2-z^2-w^2"], 0.0);
        // 効かない端は落とす、効く端は扱わない
        check("1", "x,y,z,w", &["4-x^2-y^2-z^2-w^2", "3-x"], 8.0 * PI * PI);
        none("1", "x,y,z,w", &["4-x^2-y^2-z^2-w^2", "1-x"]);
        // 半径だけの中身
        check("exp(-x^2-y^2-z^2-w^2)", "x,y,z,w", &["1-x^2-y^2-z^2-w^2"], PI * PI * (1.0 - 2.0 / std::f64::consts::E));
        none("exp(-x^2-2*y^2-z^2-w^2)", "x,y,z,w", &["1-x^2-y^2-z^2-w^2"]);
        // 双曲面は有界でない
        none("1", "x,y,z,w", &["1-x^2-y^2-z^2+w^2"]);
        none("1", "x,y,z,w", &["1-x^2-y^2"]);
    }

    #[test]
    fn simplices_and_mixed_powers() {
        let pos = ["x", "y", "z", "w"];
        let with = |g: &'static str| pos.iter().copied().chain([g]).collect::<Vec<&'static str>>();
        check("1", "x,y,z,w", &with("2-x-y-z-w"), 2.0 / 3.0);
        check("x*y", "x,y,z,w", &with("1-x-y-z-w"), 1.0 / 720.0);
        check("1", "x,y,z,w", &with("1-x-2*y-3*z-4*w"), 1.0 / 576.0);
        check("1", "x,y,z,w", &["x-1", "y", "z", "w", "2-x-y-z-w"], 1.0 / 24.0);
        check("1", "x,y,z,w", &["-x", "y", "z", "w", "1+x-y-z-w"], 1.0 / 24.0);
        check("1", "x,y,z,w", &["1-abs(x)-abs(y)-abs(z)-abs(w)"], 16.0 / 24.0);
        check("1", "x,y,z", &["1-sqrt(x)-sqrt(y)-sqrt(z)"], 1.0 / 90.0);
        // 単体と箱の重なり: 4 つの一様な乱数の和が 2 以下 = 1/2、1 以下 = 1/24
        let cube = |g: &'static str| vec!["x", "1-x", "y", "1-y", "z", "1-z", "w", "1-w", g];
        check("1", "x,y,z,w", &cube("2-x-y-z-w"), 0.5);
        check("1", "x,y,z,w", &cube("1-x-y-z-w"), 1.0 / 24.0);
        check("x", "x,y,z,w", &cube("5-x-y-z-w"), 0.5);
        check("x*y*z*w", "x,y,z,w", &cube("9-x"), 1.0 / 16.0);
        check("1", "x,y,z,w", &["x", "y", "z", "w", "-1-x-y-z-w"], 0.0);
        check("1", "x,y,z,w", &cube("-1-x-y-z-w"), 0.0);
        // 開いた領域
        none("1", "x,y,z,w", &["x", "y", "z", "w", "x+y+z+w-2"]);
        none("1", "x,y,z,w", &["x", "y", "z", "2-x-y-z-w"]);
    }
}
