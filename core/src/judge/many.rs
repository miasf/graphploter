//! 文字の多い多項式の条件を調べる（文書 35 の DT2）。行列を成分の文字に直した文は、3 次の行列 2 つで文字が 18 個になり、
//! 1 文字ずつ量化を消す [`super::eval`] では式が大きくなりすぎる。ここは、量化の無い条件 1 つについて
//!
//! - [`never`]: どの実数を入れても成り立たない、と式の計算で言えるか。等式は展開して同じ式か・1 次の等式は代入して消す・平方の和は負でない・
//!   残りはグレブナー基底（$1$ が出れば、等式は同時に成り立たない）
//! - [`holds`]: 数を入れたときの真偽（正確。定義されない所は「分からない」）
//! - [`somewhere`]: 成り立つ点を 1 つ、消した残りの文字に小さい数を入れて探す
//!
//! どれも正確。言えないときは「言えない」で、数を入れただけの答えを「全部で」とは言わない。行列のことは知らない（直すのは [`super::matrices`]）。

use fieldnum::trees::CollectTree as _;
use crate::exact::mpoly::{Big, MPoly};
use crate::exact::num::{Int, Rat};
use crate::exact::Budget;

type R<T> = Result<T, Big>;

/// 分ける枝の数の上限
const BRANCHES: usize = 4000;
/// 代入・割り算で式が大きくなるのを止める項の数
const TERMS: usize = 3000;
/// グレブナー基底の手間の上限
const BASIS_WORK: u64 = 3_000_000;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Sign {
    Eq,
    Ne,
    Lt,
    Le,
}

/// 条件。`Lit` は $p\ \square\ 0$ で、`den` が 0 の所では定義されない
#[derive(Debug, Clone, PartialEq)]
pub(crate) enum C {
    True,
    False,
    Lit { p: MPoly, s: Sign, den: Option<MPoly> },
    /// 式の値が整数
    Whole(MPoly),
    And(Vec<C>),
    Or(Vec<C>),
    /// 多項式の条件に直せない
    Unknown,
}

pub(crate) fn and(v: Vec<C>) -> C {
    let mut out = Vec::with_capacity(v.len());
    for c in v {
        match c {
            C::True => {}
            C::False => return C::False,
            C::And(w) => out.extend(w),
            c => out.push(c),
        }
    }
    match out.len() {
        0 => C::True,
        1 => out.remove(0),
        _ => C::And(out),
    }
}

pub(crate) fn or(v: Vec<C>) -> C {
    let mut out = Vec::with_capacity(v.len());
    for c in v {
        match c {
            C::False => {}
            C::True => return C::True,
            C::Or(w) => out.extend(w),
            c => out.push(c),
        }
    }
    match out.len() {
        0 => C::False,
        1 => out.remove(0),
        _ => C::Or(out),
    }
}

/// 分数 $\frac{\text{num}}{\text{den}}\ \square\ 0$
pub(crate) fn literal(num: MPoly, den: MPoly, s: Sign) -> R<C> {
    let constant = den.as_constant();
    if constant.as_ref().is_some_and(Rat::is_zero) {
        return Ok(C::Unknown);
    }
    let p = match (&constant, s) {
        (_, Sign::Eq | Sign::Ne) => num,
        (Some(c), _) => if *c < Rat::ZERO { num.neg() } else { num },
        (None, _) => num.mul(&den)?,
    };
    if constant.is_some() {
        if let Some(v) = p.as_constant() {
            return Ok(if compare(&v, s) { C::True } else { C::False });
        }
        return Ok(C::Lit { p, s, den: None });
    }
    Ok(C::Lit { p, s, den: Some(den) })
}

fn compare(v: &Rat, s: Sign) -> bool {
    match s {
        Sign::Eq => v.is_zero(),
        Sign::Ne => !v.is_zero(),
        Sign::Lt => *v < Rat::ZERO,
        Sign::Le => *v <= Rat::ZERO,
    }
}

// ---------------------------------------------------------------------------
// 数を入れる
// ---------------------------------------------------------------------------

/// 点での値。決めていない文字を使えば None
pub(crate) fn value(p: &MPoly, at: &[Option<Rat>]) -> Option<Rat> {
    let mut sum = Rat::ZERO;
    'terms: for (e, c) in &p.t {
        let mut v = c.clone();
        // 0 の因子があれば、ほかは見ない（決めていない文字があっても 0）
        if e.iter().zip(at).any(|(k, x)| *k > 0 && x.as_ref().is_some_and(Rat::is_zero)) {
            continue 'terms;
        }
        for (i, k) in e.iter().enumerate() {
            if *k > 0 {
                let x = at.get(i)?.as_ref()?;
                for _ in 0..*k {
                    v *= x;
                }
            }
        }
        sum += v;
    }
    Some(sum)
}

/// 点での真偽（分からなければ None）
pub(crate) fn holds(c: &C, at: &[Option<Rat>]) -> Option<bool> {
    match c {
        C::True => Some(true),
        C::False => Some(false),
        C::Unknown => None,
        C::Whole(p) => value(p, at).map(|v| *v.denominator() == crate::exact::num::Nat::ONE),
        C::Lit { p, s, den } => {
            if let Some(q) = den {
                if value(q, at)?.is_zero() {
                    return None;
                }
            }
            Some(compare(&value(p, at)?, *s))
        }
        C::And(v) => {
            let mut all = Some(true);
            for c in v {
                match holds(c, at) {
                    Some(false) => return Some(false),
                    None => all = None,
                    _ => {}
                }
            }
            all
        }
        C::Or(v) => {
            let mut any = Some(false);
            for c in v {
                match holds(c, at) {
                    Some(true) => return Some(true),
                    None => any = None,
                    _ => {}
                }
            }
            any
        }
    }
}

// ---------------------------------------------------------------------------
// 多項式の道具
// ---------------------------------------------------------------------------

/// 辞書式で先頭の項
fn lead(p: &MPoly) -> Option<(&crate::exact::terms::Exps, &Rat)> {
    p.t.iter().next_back()
}

fn monomial(n: usize, e: Vec<u32>, c: Rat) -> MPoly {
    let mut m = MPoly::zero(n);
    m.t.insert(e, c);
    m
}

fn minus(a: &[u32], b: &[u32]) -> Option<Vec<u32>> {
    a.iter().zip(b).map(|(x, y)| x.checked_sub(*y)).collect()
}

/// 文字 x に r を入れる
fn put(p: &MPoly, x: usize, r: &MPoly) -> R<MPoly> {
    let top = p.deg_in(x) as usize;
    if top == 0 {
        return Ok(p.clone());
    }
    let mut by: Vec<MPoly> = vec![MPoly::zero(p.n); top + 1];
    for (e, c) in &p.t {
        let mut f = e.clone();
        f[x] = 0;
        by[e[x] as usize].t.insert(f, c.clone());
    }
    let mut out = by[top].clone();
    for c in by[..top].iter().rev() {
        out = out.mul(r)?.add(c)?;
        if out.len() > TERMS {
            return Err(Big);
        }
    }
    Ok(out)
}

/// 割り切れるときの商
fn divided(p: &MPoly, q: &MPoly) -> Option<MPoly> {
    let (qe, qc) = lead(q)?;
    let (mut rest, mut out) = (p.clone(), MPoly::zero(p.n));
    for _ in 0..TERMS {
        let Some((e, c)) = lead(&rest) else { return Some(out) };
        let m = monomial(p.n, minus(e, qe)?, c.clone() / qc);
        rest = rest.sub(&m.mul(q).ok()?).ok()?;
        out = out.add(&m).ok()?;
    }
    None
}

/// p が q の定数倍か
fn proportional(p: &MPoly, q: &MPoly) -> bool {
    match (lead(p), lead(q)) {
        (Some((a, x)), Some((b, y))) => a == b && p.len() == q.len() && *p == q.scale(&(x.clone() / y)),
        (None, None) => true,
        _ => false,
    }
}

/// p を q で割った余り（q の先頭の項で割れる項だけを消す）。大きくなりすぎれば None
fn modulo(p: &MPoly, q: &MPoly) -> Option<MPoly> {
    let (qe, qc) = lead(q)?;
    let (mut rest, mut out) = (p.clone(), MPoly::zero(p.n));
    for _ in 0..TERMS {
        let Some((e, c)) = lead(&rest).map(|(e, c)| (e.clone(), c.clone())) else { return Some(out) };
        match minus(&e, qe) {
            Some(m) => rest = rest.sub(&monomial(p.n, m, c / qc).mul(q).ok()?).ok()?,
            None => {
                rest.t.remove(&e);
                out.t.insert(e, c);
            }
        }
        if rest.len() > TERMS {
            return None;
        }
    }
    None
}

/// 有理数の平方根（ちょうどのときだけ）
fn root(c: &Rat) -> Option<Rat> {
    if *c < Rat::ZERO {
        return None;
    }
    let one = |v: Int| -> Option<Int> {
        let (mut lo, mut hi) = (Int::ZERO, v.clone() + Int::ONE);
        while &hi - &lo > Int::ONE {
            let mid = (&lo + &hi) / Int::from(2);
            if &mid * &mid <= v { lo = mid } else { hi = mid }
        }
        (&lo * &lo == v).then_some(lo)
    };
    Some(Rat::from(one(c.numerator().clone())?) / Rat::from(one(Int::from(c.denominator().clone()))?))
}

/// ちょうど 2 乗か
fn is_square(p: &MPoly) -> bool {
    let go = || -> Option<bool> {
        let Some((e, c)) = lead(p) else { return Some(true) };
        if e.iter().any(|k| k % 2 == 1) {
            return None;
        }
        let first = monomial(p.n, e.iter().map(|k| k / 2).collect(), root(c)?);
        let (fe, fc) = (e.iter().map(|k| k / 2).collect::<Vec<_>>(), root(c)?);
        let mut s = first;
        for _ in 0..200 {
            let rest = p.sub(&s.mul(&s).ok()?).ok()?;
            let Some((e, c)) = lead(&rest) else { return Some(true) };
            let m = monomial(p.n, minus(e, &fe)?, c.clone() / (fc.clone() * Rat::from(2)));
            // 新しい項は、今までの項より後ろにだけ来る
            if s.t.contains_key(m.t.keys().next()?) {
                return None;
            }
            s = s.add(&m).ok()?;
        }
        None
    };
    go() == Some(true)
}

/// どの実数でも $p\ge0$ と言えるか。2 次の文字を選んで $ax^2+bx+c\ge0\Leftarrow a\ge0,\ 4ac-b^2\ge0$（$a$ が恒等的に 0 でなければ、
/// $a>0$ の所は全体で稠密なので、$a=0$ の所も連続性で成り立つ）
pub(crate) fn nonneg(p: &MPoly) -> bool {
    fn go(p: &MPoly, depth: usize) -> bool {
        if let Some(c) = p.as_constant() {
            return c >= Rat::ZERO;
        }
        if p.t.iter().all(|(e, c)| *c > Rat::ZERO && e.iter().all(|k| k % 2 == 0)) || is_square(p) {
            return true;
        }
        if depth == 0 || p.len() > TERMS {
            return false;
        }
        let used: Vec<usize> = (0..p.n).filter(|&i| p.deg_in(i) > 0).collect();
        if used.iter().any(|&i| p.deg_in(i) == 1) {
            return false;
        }
        // 全部の項にある平方の因子
        for &i in &used {
            if p.t.keys().all(|e| e[i] >= 2) {
                return p.div_var(i).and_then(|q| q.div_var(i)).is_some_and(|q| go(&q, depth - 1));
            }
        }
        let twice = |i: usize| -> Option<bool> {
            let part = |k: u32| MPoly {
                n: p.n,
                t: p.t.iter().filter(|(e, _)| e[i] == k).map(|(e, c)| (e.iter().enumerate().map(|(j, v)| if j == i { 0 } else { *v }).collect::<crate::exact::terms::Exps>(), c.clone())).collect_tree().into(),
            };
            let (a, b, c) = (part(2), part(1), part(0));
            if !go(&a, depth - 1) {
                return Some(false);
            }
            let mut d = a.mul(&c).ok()?.scale(&Rat::from(4)).sub(&b.mul(&b).ok()?).ok()?;
            // a ≥ 0 の因子は外せる
            while a.as_constant().is_none() && !d.is_zero() {
                let Some(q) = divided(&d, &a) else { break };
                d = q;
            }
            Some(go(&d, depth - 1))
        };
        used.into_iter().filter(|&i| p.deg_in(i) == 2).take(3).any(|i| twice(i) == Some(true))
    }
    go(p, 12)
}

/// どの実数でも $p>0$ と言えるか（正の定数と、負でない式の和）
fn positive(p: &MPoly) -> bool {
    let zero = vec![0; p.n];
    let Some(c) = p.t.get(&zero).filter(|c| **c > Rat::ZERO) else { return false };
    p.sub(&MPoly::constant(p.n, c.clone())).is_ok_and(|q| nonneg(&q))
}

// ---------------------------------------------------------------------------
// 1 つの枝: $p\ \square\ 0$ の並び
// ---------------------------------------------------------------------------

#[derive(Clone, Default)]
struct Facts {
    eq: Vec<MPoly>,
    ne: Vec<MPoly>,
    lt: Vec<MPoly>,
    le: Vec<MPoly>,
    /// 代入して消した文字と、その式（後の文字で書いてある）
    gone: Vec<(usize, MPoly)>,
}

impl Facts {
    fn push(&mut self, p: MPoly, s: Sign) {
        match s {
            Sign::Eq => self.eq.push(p),
            Sign::Ne => self.ne.push(p),
            Sign::Lt => self.lt.push(p),
            Sign::Le => self.le.push(p),
        }
    }

    fn replace(&mut self, x: usize, r: &MPoly) -> R<()> {
        for v in [&mut self.eq, &mut self.ne, &mut self.lt, &mut self.le] {
            for p in v.iter_mut() {
                *p = put(p, x, r)?;
            }
        }
        for g in &mut self.gone {
            g.1 = put(&g.1, x, r)?;
        }
        self.gone.push((x, r.clone()));
        Ok(())
    }

    /// もう消した文字を、足したばかりの式からも消す
    fn follow(&mut self) -> R<()> {
        for (x, r) in self.gone.clone() {
            for v in [&mut self.eq, &mut self.ne, &mut self.lt, &mut self.le] {
                for p in v.iter_mut() {
                    *p = put(p, x, &r)?;
                }
            }
        }
        Ok(())
    }

    /// 形を整える。矛盾が見つかれば true
    fn tidy(&mut self) -> R<bool> {
        self.follow()?;
        loop {
            self.eq.retain(|p| !p.is_zero());
            if self.eq.iter().any(|p| p.as_constant().is_some()) || self.ne.iter().any(MPoly::is_zero) {
                return Ok(true);
            }
            self.ne.retain(|p| p.as_constant().is_none());
            for (v, s) in [(&mut self.lt, Sign::Lt), (&mut self.le, Sign::Le)] {
                if v.iter().filter_map(MPoly::as_constant).any(|c| !compare(&c, s)) {
                    return Ok(true);
                }
                v.retain(|p| p.as_constant().is_none());
            }
            if let Some((k, x, r)) = self.linear() {
                self.eq.swap_remove(k);
                self.replace(x, &r)?;
                continue;
            }
            // 平方の和 = 0 は、1 つずつ 0
            let split = self.eq.iter().position(|p| {
                let up = p.t.values().next().is_some_and(|c| *c > Rat::ZERO);
                p.t.iter().all(|(e, c)| (*c > Rat::ZERO) == up && e.iter().all(|k| k % 2 == 0)) && !(p.len() == 1 && p.t.keys().all(|e| e.iter().all(|k| *k <= 2) && e.iter().filter(|k| **k > 0).count() > 1))
            });
            if let Some(k) = split {
                let p = self.eq.swap_remove(k);
                for e in p.t.keys() {
                    if e.iter().all(|k| *k == 0) {
                        return Ok(true);
                    }
                    self.eq.push(monomial(p.n, e.iter().map(|k| u32::from(*k > 0) * if e.iter().filter(|k| **k > 0).count() > 1 { 2 } else { 1 }).collect(), Rat::ONE));
                }
                continue;
            }
            return Ok(false);
        }
    }

    /// 1 回だけ、定数倍で出てくる文字のある等式: (等式の番号, 文字, その文字の式)
    fn linear(&self) -> Option<(usize, usize, MPoly)> {
        let mut best: Option<(usize, usize, MPoly)> = None;
        for (k, p) in self.eq.iter().enumerate() {
            if p.len() > 40 || best.as_ref().is_some_and(|b| b.2.len() < p.len()) {
                continue;
            }
            // 後ろの文字を消す（行列の対称・交代の条件で、上の成分が残る）
            let x = (0..p.n).rev().find(|&x| {
                let mut with = p.t.keys().filter(|e| e[x] > 0);
                with.next().is_some_and(|e| e.iter().sum::<u32>() == 1) && with.next().is_none()
            });
            let Some(x) = x else { continue };
            let mut e = vec![0; p.n];
            e[x] = 1;
            let c = p.t[&e].clone();
            let mut r = p.clone();
            r.t.remove(&e);
            best = Some((k, x, r.scale(&(Rat::from(-1) / c))));
        }
        best
    }

    /// 等式で割った余りにそろえる
    fn reduce(&mut self) -> R<()> {
        let rest = |p: &MPoly, by: &[MPoly]| -> R<MPoly> {
            let (mut p, mut out) = (p.clone(), MPoly::zero(p.n));
            let mut steps = 0;
            while let Some((e, c)) = lead(&p).map(|(e, c)| (e.clone(), c.clone())) {
                steps += 1;
                if steps > 2 * TERMS || p.len() > TERMS {
                    return Err(Big);
                }
                let hit = by.iter().find_map(|q| {
                    let (qe, qc) = lead(q)?;
                    Some(monomial(p.n, minus(&e, qe)?, c.clone() / qc).mul(q))
                });
                match hit {
                    Some(m) => p = p.sub(&m?)?,
                    None => {
                        p.t.remove(&e);
                        out.t.insert(e, c);
                    }
                }
            }
            Ok(out)
        };
        self.eq.sort_by_key(MPoly::len);
        for k in 0..self.eq.len() {
            let by: Vec<MPoly> = self.eq.iter().enumerate().filter(|(j, q)| *j != k && !q.is_zero()).map(|(_, q)| q.clone()).collect();
            self.eq[k] = rest(&self.eq[k], &by)?;
        }
        self.eq.retain(|p| !p.is_zero());
        for v in [&mut self.ne, &mut self.lt, &mut self.le] {
            for p in v.iter_mut() {
                *p = rest(p, &self.eq)?;
            }
        }
        Ok(())
    }

    /// $p<0$ と、その負の定数倍の $-cp\le0$ が両方あるか（$\det A\ge0$ と $\det A<0$）
    fn opposite(&self) -> bool {
        self.lt.iter().any(|p| self.lt.iter().chain(&self.le).any(|q| matches!((lead(p), lead(q)), (Some((_, x)), Some((_, y))) if (*x < Rat::ZERO) != (*y < Rat::ZERO)) && proportional(p, q)))
    }

    /// この枝がどの実数でも成り立たないと言えるか
    fn clash(&mut self) -> R<bool> {
        if self.tidy()? {
            return Ok(true);
        }
        let signs = |f: &Facts| f.lt.iter().any(nonneg) || f.le.iter().any(positive) || f.eq.iter().any(|p| positive(p) || positive(&p.neg())) || f.opposite();
        if signs(self) {
            return Ok(true);
        }
        if self.eq.is_empty() {
            return Ok(false);
        }
        // 等式 1 つで割るだけで分かる矛盾（det A = 0 と det A·det B = 1）
        let pairs = self.eq.iter().enumerate().filter(|(_, q)| q.len() <= 40);
        for (k, q) in pairs {
            let zero = |p: &MPoly| p.len() >= q.len() && modulo(p, q).is_some_and(|r| r.is_zero());
            let one = |p: &MPoly| p.len() >= q.len() && modulo(p, q).and_then(|r| r.as_constant()).is_some_and(|c| !c.is_zero());
            if self.ne.iter().any(zero) || self.eq.iter().enumerate().any(|(j, p)| j != k && one(p)) {
                return Ok(true);
            }
        }
        // p ≤ 0 と p ≥ 0 から p = 0
        let flat: Vec<MPoly> = self.le.iter().filter(|p| nonneg(p)).cloned().collect();
        self.eq.extend(flat);
        let before = self.clone();
        for _ in 0..3 {
            // 割り算で大きくなりすぎたら、割る前の式で続ける
            let mut next = self.clone();
            if next.reduce().is_err() {
                break;
            }
            *self = next;
            if self.tidy()? || signs(self) {
                return Ok(true);
            }
        }
        Ok(self.empty_basis() || before.empty_basis())
    }

    /// 等式（と、$\ne$ の積の逆数 $t$）のグレブナー基底が 1 か
    fn empty_basis(&self) -> bool {
        if self.eq.is_empty() {
            return false;
        }
        let used: Vec<usize> = (0..self.eq[0].n).filter(|&i| self.eq.iter().chain(&self.ne).any(|p| p.deg_in(i) > 0)).collect();
        match used.len() + 1 {
            0..=6 => self.basis::<6>(&used),
            7..=12 => self.basis::<12>(&used),
            13..=20 => self.basis::<20>(&used),
            _ => false,
        }
    }

    fn basis<const N: usize>(&self, used: &[usize]) -> bool {
        let terms = |p: &MPoly, t: u16| -> crate::groebner::Terms<N> {
            let scale = p.t.values().fold(Int::ONE, |s, c| crate::exact::num::lcm(&s, &Int::from(c.denominator().clone())));
            p.t.iter()
                .map(|(e, c)| {
                    let mut m = [0u16; N];
                    m[0] = t;
                    for (k, &i) in used.iter().enumerate() {
                        m[k + 1] = u16::try_from(e[i]).unwrap_or(u16::MAX);
                    }
                    (m, c.numerator() * (&scale / Int::from(c.denominator().clone())))
                })
                .collect()
        };
        let mut ideal: Vec<_> = self.eq.iter().map(|p| terms(p, 0)).collect();
        // どの p_i も 0 でない ⇔ t·Πp_i = 1 となる t がある
        let product = self.ne.iter().try_fold(MPoly::one(self.eq[0].n), |a, p| a.mul(p));
        if let (Ok(p), false) = (product, self.ne.is_empty()) {
            let mut last = terms(&p, 1);
            let scale = p.t.values().fold(Int::ONE, |s, c| crate::exact::num::lcm(&s, &Int::from(c.denominator().clone())));
            last.push(([0u16; N], -scale));
            ideal.push(last);
        }
        let basis = crate::groebner::reduced_basis(ideal, &Budget::new(BASIS_WORK), f64::INFINITY, 60);
        basis.is_some_and(|b| b.iter().any(|p| p.len() == 1 && p[0].0 == [0u16; N]))
    }
}

/// 場合分けをたどる
struct Walk {
    left: usize,
}

impl Walk {
    /// 条件の並びを、1 つの枝と残りの「または」に分ける。矛盾があれば None
    fn lay(facts: &mut Facts, ors: &mut Vec<Vec<C>>, c: &C, strict: bool) -> Option<()> {
        match c {
            C::True | C::Unknown | C::Whole(_) => {}
            C::False => return None,
            C::Lit { p, s, den } => match den {
                None => facts.push(p.clone(), *s),
                Some(q) if strict => {
                    facts.push(p.clone(), *s);
                    facts.push(q.clone(), Sign::Ne);
                }
                Some(q) => ors.push(vec![C::Lit { p: p.clone(), s: *s, den: None }, C::Lit { p: q.clone(), s: Sign::Eq, den: None }]),
            },
            C::And(v) => {
                for c in v {
                    Walk::lay(facts, ors, c, strict)?;
                }
            }
            C::Or(v) => ors.push(v.clone()),
        }
        Some(())
    }

    /// 「または」の並びから、もう成り立たないものを除く。1 つだけ残れば、いつも成り立つ条件として置く。矛盾があれば None
    fn thin(facts: &mut Facts, ors: &mut Vec<Vec<C>>) -> Option<()> {
        loop {
            let mut again = false;
            for v in std::mem::take(ors) {
                let mut kept: Vec<C> = Vec::new();
                for c in v {
                    // 分母の付いたものは「分子の条件」か「分母が 0」
                    let parts = match c {
                        C::Lit { p, s, den: Some(q) } => vec![C::Lit { p, s, den: None }, C::Lit { p: q, s: Sign::Eq, den: None }],
                        c => vec![c],
                    };
                    for c in parts {
                        let dead = match &c {
                            C::False => true,
                            C::Lit { p, s, .. } => {
                                let same = |v: &[MPoly]| v.iter().any(|q| proportional(p, q));
                                p.as_constant().is_some_and(|v| !compare(&v, *s)) || match s {
                                    Sign::Eq => same(&facts.ne),
                                    Sign::Ne => same(&facts.eq),
                                    _ => false,
                                }
                            }
                            _ => false,
                        };
                        if !dead && !kept.contains(&c) {
                            kept.push(c);
                        }
                    }
                }
                let sure = |c: &C| match c {
                    C::True => true,
                    C::Lit { p, s, .. } => p.as_constant().is_some_and(|v| compare(&v, *s)),
                    _ => false,
                };
                if kept.iter().any(sure) {
                    continue;
                }
                match kept.len() {
                    0 => return None,
                    1 => {
                        Walk::lay(facts, ors, &kept[0], false)?;
                        again = true;
                    }
                    _ => ors.push(kept),
                }
            }
            if !again {
                return Some(());
            }
        }
    }

    fn closed(&mut self, mut facts: Facts, mut ors: Vec<Vec<C>>) -> bool {
        if self.left == 0 {
            return false;
        }
        self.left -= 1;
        // 大きくなりすぎたら、整えずに続ける
        let mut tidy = facts.clone();
        match tidy.tidy() {
            Ok(true) => return true,
            Ok(false) => facts = tidy,
            Err(_) => {}
        }
        // 1 つに決まる「または」から
        if Walk::thin(&mut facts, &mut ors).is_none() {
            return true;
        }
        ors.sort_by_key(|v| std::cmp::Reverse(v.len()));
        let Some(next) = ors.pop() else { return facts.clash().unwrap_or(false) };
        // 分ける前に、もう矛盾していないか（枝の数を減らす。式の計算が軽いときだけ）
        if next.len() > 3 && facts.clone().clash().unwrap_or(false) {
            return true;
        }
        next.iter().all(|c| {
            let (mut f, mut o) = (facts.clone(), ors.clone());
            Walk::lay(&mut f, &mut o, c, false).is_none() || self.closed(f, o)
        })
    }

    /// 矛盾の見つからない枝の、文字の値
    fn open(&mut self, whole: &C, mut facts: Facts, mut ors: Vec<Vec<C>>, n: usize, fixed: &[usize]) -> Option<Vec<Option<Rat>>> {
        if self.left == 0 {
            return None;
        }
        self.left -= 1;
        if facts.tidy().unwrap_or(true) {
            return None;
        }
        let Some(next) = ors.pop() else { return facts.point(whole, n, fixed) };
        next.iter().find_map(|c| {
            let (mut f, mut o) = (facts.clone(), ors.clone());
            Walk::lay(&mut f, &mut o, c, true)?;
            self.open(whole, f, o, n, fixed)
        })
    }
}

impl Facts {
    /// 残った文字に小さい数を入れて、条件の全体が成り立つ点を探す。`fixed` は値を決められない文字（$\cos\theta$ など）
    fn point(&self, whole: &C, n: usize, fixed: &[usize]) -> Option<Vec<Option<Rat>>> {
        let mut seed = Seed::new();
        for round in 0..60 {
            let mut at: Vec<Option<Rat>> = (0..n).map(|k| (!fixed.contains(&k)).then(|| if round == 0 { Rat::ZERO } else { Rat::from(seed.small(1 + round / 15)) })).collect();
            for (x, r) in self.gone.iter().rev() {
                // cos θ・π のような文字に、式から出た数を入れない
                at[*x] = if fixed.contains(x) { None } else { value(r, &at) };
            }
            if holds(whole, &at) == Some(true) {
                return Some(at);
            }
        }
        None
    }
}

/// いつも同じ順に出る、小さい整数
pub(crate) struct Seed(u64);

impl Seed {
    pub fn new() -> Seed {
        Seed(0x9e37_79b9_7f4a_7c15)
    }

    /// −k から k まで
    pub fn small(&mut self, k: i64) -> i64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 20) as i64 % (2 * k + 1) - k
    }
}

/// どの実数を入れても成り立たないと、式の計算で言えるか。直せない条件・定義されない所は、成り立つかもしれないものとして残す
pub(crate) fn never(c: &C) -> bool {
    let (mut facts, mut ors) = (Facts::default(), Vec::new());
    Walk::lay(&mut facts, &mut ors, c, false).is_none() || Walk { left: BRANCHES }.closed(facts, ors)
}

/// 成り立つ点を 1 つ（文字は n 個。見つからなければ None）
pub(crate) fn somewhere(c: &C, n: usize, fixed: &[usize]) -> Option<Vec<Option<Rat>>> {
    let (mut facts, mut ors) = (Facts::default(), Vec::new());
    Walk::lay(&mut facts, &mut ors, c, true)?;
    Walk { left: 200 }.open(c, facts, ors, n, fixed)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn v(i: usize) -> MPoly {
        MPoly::var(4, i)
    }
    fn k(c: i64) -> MPoly {
        MPoly::constant(4, Rat::from(c))
    }
    fn sum(v: &[MPoly]) -> MPoly {
        v.iter().fold(MPoly::zero(4), |a, b| a.add(b).unwrap())
    }
    fn times(v: &[MPoly]) -> MPoly {
        v.iter().fold(MPoly::one(4), |a, b| a.mul(b).unwrap())
    }
    fn lit(p: MPoly, s: Sign) -> C {
        literal(p, MPoly::one(4), s).unwrap()
    }

    #[test]
    fn sums_of_squares_are_not_negative() {
        // (x − y)²・x² + xy + y²・(x² + y²)(z² + w²) − (xz + yw)²
        let square = sum(&[times(&[v(0), v(0)]), times(&[k(-2), v(0), v(1)]), times(&[v(1), v(1)])]);
        assert!(nonneg(&square) && !nonneg(&square.neg()));
        let form = |b: i64| sum(&[times(&[v(0), v(0)]), times(&[k(b), v(0), v(1)]), times(&[v(1), v(1)])]);
        assert!(nonneg(&form(1)) && nonneg(&form(2)) && !nonneg(&form(3)) && !nonneg(&form(-3)));
        let (a, b) = (sum(&[times(&[v(0), v(0)]), times(&[v(1), v(1)])]), sum(&[times(&[v(2), v(2)]), times(&[v(3), v(3)])]));
        let dot = sum(&[times(&[v(0), v(2)]), times(&[v(1), v(3)])]);
        let gram = a.mul(&b).unwrap().sub(&dot.mul(&dot).unwrap()).unwrap();
        assert!(nonneg(&gram));
        assert!(!nonneg(&gram.sub(&k(1)).unwrap()));
        assert!(!nonneg(&v(0)) && !nonneg(&times(&[v(0), v(1)])));
        assert!(positive(&gram.add(&k(1)).unwrap()) && !positive(&gram));
    }

    #[test]
    fn contradictions_are_found_only_when_they_are_there() {
        // x = y ∧ x² ≠ y²
        let same = lit(v(0).sub(&v(1)).unwrap(), Sign::Eq);
        let squares = |s| lit(times(&[v(0), v(0)]).sub(&times(&[v(1), v(1)])).unwrap(), s);
        assert!(never(&and(vec![same.clone(), squares(Sign::Ne)])));
        assert!(!never(&and(vec![same.clone(), squares(Sign::Eq)])));
        // x² = y² ∧ x ≠ y は成り立つ（x = −y）が、x² = y² ∧ x ≠ y ∧ x ≠ −y は無い
        let ne = |p| lit(p, Sign::Ne);
        let two = and(vec![squares(Sign::Eq), ne(v(0).sub(&v(1)).unwrap())]);
        assert!(!never(&two));
        assert!(never(&and(vec![two, ne(v(0).add(&v(1)).unwrap())])));
        // x² + 1 = 0・x² + y² = 0 ∧ x ≠ 0
        assert!(never(&lit(times(&[v(0), v(0)]).add(&k(1)).unwrap(), Sign::Eq)));
        assert!(never(&and(vec![lit(sum(&[times(&[v(0), v(0)]), times(&[v(1), v(1)])]), Sign::Eq), ne(v(0))])));
        assert!(!never(&and(vec![lit(sum(&[times(&[v(0), v(0)]), times(&[k(-1), v(1), v(1)])]), Sign::Eq), ne(v(0))])));
        // 直せない条件は、矛盾の証拠にしない
        assert!(!never(&C::Unknown));
        // x·(1/x) ≠ 1 は、x = 0 で定義されないので「決して」とは言わない。x ≠ 0 を付ければ言える
        let part = C::Lit { p: MPoly::zero(4), s: Sign::Ne, den: Some(v(0)) };
        assert!(!never(&part));
        assert!(never(&and(vec![part, ne(v(0))])));
    }

    #[test]
    fn points_satisfy_the_condition() {
        // x + y = 1 ∧ xy ≠ 0
        let c = and(vec![lit(sum(&[v(0), v(1), k(-1)]), Sign::Eq), lit(times(&[v(0), v(1)]), Sign::Ne)]);
        let at = somewhere(&c, 4, &[]).unwrap();
        assert_eq!(holds(&c, &at), Some(true));
        // 決められない文字を使う条件に、点は言わない
        assert!(somewhere(&lit(v(2), Sign::Eq), 4, &[2]).is_none());
        assert!(somewhere(&and(vec![lit(v(0), Sign::Eq), lit(v(0), Sign::Ne)]), 4, &[]).is_none());
    }
}
