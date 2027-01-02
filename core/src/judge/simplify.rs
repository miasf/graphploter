//! 条件の簡約（文書 31 の LF2）: 外側の「かつ」で分かっていることを使って、内側の条件を真・偽・より短い形にする。
//!
//! 同じ式 $q$（定数の項を除いて、先頭の係数を 1 にしたもの）についての条件を、$q$ の範囲 [`Range`] 1 つにまとめる。
//! $q<1$ の内側の $q<2$ は真、$q\ge1$ は偽。「または」は、否定した「かつ」として同じ道を通す。
//! 変数ごとの区間 [`Iv`] も持ち、$n\ge N,\ N\ge1$ から $n>0$・$nN>0$ を出す。符号の分かった変数は、条件から割って落とす。
//! 量化を 1 つ消すごとに条件は何倍かに増えるので、そのたびに片付けないと、すぐに大きくなりすぎる。

use super::algebra::{afford, and, atom, Cond, Sign};
use crate::exact::mpoly::MPoly;
use crate::exact::num::{self, Rat};
use std::rc::Rc;

/// $q\ \square\ b$ の □
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Rel {
    Lt,
    Le,
    Gt,
    Ge,
    Eq,
    Ne,
}

/// $q$ の値の範囲。端の `true` は開いた端
#[derive(Debug, Clone, Default, PartialEq)]
struct Range {
    lo: Option<(Rat, bool)>,
    hi: Option<(Rat, bool)>,
    ne: Vec<Rat>,
}

impl Range {
    /// 範囲の中で $q\ \square\ b$ がいつも真・いつも偽か
    fn test(&self, b: &Rat, r: Rel) -> Option<bool> {
        // 下の端・上の端と b の関係: q ≥ b・q > b・q ≤ b・q < b が分かっているか
        let hole = self.ne.contains(b);
        let (mut ge, mut gt, mut le, mut lt) = (false, false, false, false);
        if let Some((l, open)) = &self.lo {
            ge = l >= b;
            gt = l > b || (l == b && *open);
        }
        if let Some((h, open)) = &self.hi {
            le = h <= b;
            lt = h < b || (h == b && *open);
        }
        gt |= ge && hole;
        lt |= le && hole;
        let known = |yes: bool, no: bool| if yes { Some(true) } else if no { Some(false) } else { None };
        match r {
            Rel::Lt => known(lt, ge),
            Rel::Le => known(le, gt),
            Rel::Gt => known(gt, le),
            Rel::Ge => known(ge, lt),
            Rel::Eq => known(le && ge, lt || gt || hole),
            Rel::Ne => known(lt || gt || hole, le && ge),
        }
    }

    fn below(&mut self, b: &Rat, open: bool) {
        if self.hi.as_ref().is_none_or(|(h, o)| b < h || (b == h && open && !o)) {
            self.hi = Some((b.clone(), open));
        }
    }

    fn above(&mut self, b: &Rat, open: bool) {
        if self.lo.as_ref().is_none_or(|(l, o)| b > l || (b == l && open && !o)) {
            self.lo = Some((b.clone(), open));
        }
    }

    /// 条件を足す。空になれば false
    fn add(&mut self, b: &Rat, r: Rel) -> bool {
        match r {
            Rel::Lt => self.below(b, true),
            Rel::Le => self.below(b, false),
            Rel::Gt => self.above(b, true),
            Rel::Ge => self.above(b, false),
            Rel::Eq => {
                self.below(b, false);
                self.above(b, false);
            }
            Rel::Ne => {
                if !self.ne.contains(b) {
                    self.ne.push(b.clone());
                }
            }
        }
        for (end, _) in [(&mut self.lo, 0), (&mut self.hi, 1)] {
            if let Some((v, open)) = end {
                *open |= self.ne.contains(v);
            }
        }
        match (&self.lo, &self.hi) {
            (Some((l, a)), Some((h, b))) => l < h || (l == h && !a && !b),
            _ => true,
        }
    }
}

/// 区間の端。`v` が None なら無限（下の端なら −∞、上の端なら +∞）
#[derive(Debug, Clone, PartialEq)]
struct End {
    v: Option<Rat>,
    open: bool,
}

const FAR: End = End { v: None, open: true };

/// 値の区間（変数・式）
#[derive(Debug, Clone, PartialEq)]
struct Iv {
    lo: End,
    hi: End,
}

impl Iv {
    fn all() -> Iv {
        Iv { lo: FAR, hi: FAR }
    }

    fn point(v: Rat) -> Iv {
        Iv { lo: End { v: Some(v.clone()), open: false }, hi: End { v: Some(v), open: false } }
    }

    fn is_all(&self) -> bool {
        self.lo.v.is_none() && self.hi.v.is_none()
    }

    fn add(&self, o: &Iv) -> Iv {
        let end = |a: &End, b: &End| match (&a.v, &b.v) {
            (Some(x), Some(y)) => End { v: Some(x + y), open: a.open || b.open },
            _ => FAR,
        };
        Iv { lo: end(&self.lo, &o.lo), hi: end(&self.hi, &o.hi) }
    }

    fn scale(&self, k: &Rat) -> Iv {
        let end = |a: &End| End { v: a.v.as_ref().map(|v| v * k), open: a.open };
        let (a, b) = (end(&self.lo), end(&self.hi));
        if num::sign(k) >= 0 { Iv { lo: a, hi: b } } else { Iv { lo: b, hi: a } }
    }

    /// 符号（+1・−1。端が 0 でも、開いていれば 0 にならない）。決まらなければ 0
    fn sign(&self) -> i32 {
        let side = |e: &End, s: i32| e.v.as_ref().is_some_and(|v| num::sign(v) == s || (v.is_zero() && e.open));
        if side(&self.lo, 1) { 1 } else if side(&self.hi, -1) { -1 } else { 0 }
    }

    /// 0 以上の区間どうしの積
    fn times(&self, o: &Iv) -> Iv {
        let lo = match (&self.lo.v, &o.lo.v) {
            // 片方だけが 0 のとき、0 になるのは 0 のほうの端が閉じているとき
            (Some(x), Some(y)) => {
                let open = match (x.is_zero(), y.is_zero()) {
                    (true, true) => self.lo.open && o.lo.open,
                    (true, false) => self.lo.open,
                    (false, true) => o.lo.open,
                    _ => self.lo.open || o.lo.open,
                };
                End { v: Some(x * y), open }
            }
            _ => FAR,
        };
        let hi = match (&self.hi.v, &o.hi.v) {
            (Some(x), Some(y)) => End { v: Some(x * y), open: (self.hi.open || o.hi.open) && !(x.is_zero() && !self.hi.open) && !(y.is_zero() && !o.hi.open) },
            (Some(x), None) if x.is_zero() && !self.hi.open => Iv::point(Rat::ZERO).hi,
            (None, Some(y)) if y.is_zero() && !o.hi.open => Iv::point(Rat::ZERO).hi,
            _ => FAR,
        };
        Iv { lo, hi }
    }

    /// 0 以上の部分と、0 以下の部分を裏返したもの
    fn halves(&self) -> [Option<Iv>; 2] {
        let zero = End { v: Some(Rat::ZERO), open: false };
        let up = |i: &Iv| -> Option<Iv> {
            if i.hi.v.as_ref().is_some_and(|h| num::sign(h) < 0 || (h.is_zero() && i.hi.open)) {
                return None;
            }
            let lo = if i.lo.v.as_ref().is_some_and(|l| num::sign(l) >= 0) { i.lo.clone() } else { zero.clone() };
            Some(Iv { lo, hi: i.hi.clone() })
        };
        [up(self), up(&self.scale(&-Rat::ONE))]
    }

    fn hull(&self, o: &Iv) -> Iv {
        let pick = |a: &End, b: &End, low: bool| match (&a.v, &b.v) {
            (Some(x), Some(y)) if x == y => End { v: a.v.clone(), open: a.open && b.open },
            (Some(x), Some(y)) => if (x < y) == low { a.clone() } else { b.clone() },
            _ => FAR,
        };
        Iv { lo: pick(&self.lo, &o.lo, true), hi: pick(&self.hi, &o.hi, false) }
    }

    fn mul(&self, o: &Iv) -> Iv {
        let mut out: Option<Iv> = None;
        for (i, a) in self.halves().iter().enumerate() {
            for (j, b) in o.halves().iter().enumerate() {
                if let (Some(a), Some(b)) = (a, b) {
                    let p = a.times(b);
                    let p = if i == j { p } else { p.scale(&-Rat::ONE) };
                    out = Some(out.map_or(p.clone(), |q| q.hull(&p)));
                }
            }
        }
        out.unwrap_or_else(Iv::all)
    }

    fn pow(&self, k: u32) -> Iv {
        let up = |i: &Iv| (1..k).fold(i.clone(), |p, _| p.times(i));
        let sign = if k % 2 == 1 { -Rat::ONE } else { Rat::ONE };
        let [a, b] = self.halves();
        match (a.map(|i| up(&i)), b.map(|i| up(&i).scale(&sign))) {
            (Some(a), Some(b)) => a.hull(&b),
            (Some(a), None) | (None, Some(a)) => a,
            _ => Iv::all(),
        }
    }

    /// 共通部分。空なら None。せまくなったかも返す
    fn meet(&self, o: &Iv) -> Option<(Iv, bool)> {
        let pick = |a: &End, b: &End, low: bool| match (&a.v, &b.v) {
            (_, None) => a.clone(),
            (None, _) => b.clone(),
            (Some(x), Some(y)) if x == y => End { v: a.v.clone(), open: a.open || b.open },
            (Some(x), Some(y)) => if (x > y) == low { a.clone() } else { b.clone() },
        };
        let m = Iv { lo: pick(&self.lo, &o.lo, true), hi: pick(&self.hi, &o.hi, false) };
        if let (Some(l), Some(h)) = (&m.lo.v, &m.hi.v) {
            if l > h || (l == h && (m.lo.open || m.hi.open)) {
                return None;
            }
        }
        let smaller = m != *self;
        Some((m, smaller))
    }

    fn range(&self) -> Range {
        let end = |e: &End| e.v.clone().map(|v| (v, e.open));
        Range { lo: end(&self.lo), hi: end(&self.hi), ne: Vec::new() }
    }

    fn of(r: &Range) -> Iv {
        let end = |e: &Option<(Rat, bool)>| e.as_ref().map_or(FAR, |(v, open)| End { v: Some(v.clone()), open: *open });
        Iv { lo: end(&r.lo), hi: end(&r.hi) }
    }
}

/// 分かっていること: 式ごとの範囲と、変数ごとの区間
#[derive(Debug, Clone, Default)]
struct Known {
    list: Vec<(Rc<MPoly>, Range)>,
    vars: Vec<Iv>,
}

thread_local! {
    /// 外側の量化の範囲などから、いつも使ってよいこと
    static GIVEN: std::cell::RefCell<Rc<Known>> = std::cell::RefCell::new(Rc::new(Known::default()));
}

/// `c` が成り立つとして `f` を計算する（`f` の中の [`tidy`] が使う）
pub(crate) fn assuming<T>(c: &[Cond], f: impl FnOnce() -> T) -> T {
    let before = GIVEN.with(|g| g.borrow().clone());
    let mut known = (*before).clone();
    for c in c {
        let parts: Vec<&Cond> = if let Cond::And(v) = c { v.iter().collect() } else { vec![c] };
        for c in parts {
            if let Cond::Atom(p, s) = c {
                let (q, b, r) = view(p, *s);
                known.learn(q, &b, r);
            }
        }
    }
    known.spread();
    GIVEN.with(|g| g.replace(Rc::new(known)));
    let out = f();
    GIVEN.with(|g| g.replace(before));
    out
}

impl Known {
    /// 式 q についての条件を足す。矛盾すれば None、足した（せまくなった）項目の番号
    fn learn(&mut self, q: MPoly, b: &Rat, r: Rel) -> Option<usize> {
        let at = self.list.iter().position(|(k, _)| **k == q).unwrap_or_else(|| {
            self.list.push((Rc::new(q), Range::default()));
            self.list.len() - 1
        });
        self.list[at].1.add(b, r).then_some(at)
    }

    /// 式の値の区間
    fn value(&self, q: &MPoly) -> Iv {
        self.value_without(q, None)
    }

    /// [`Known::value`] の、項 `but` を除いた値
    fn value_without(&self, q: &MPoly, but: Option<&crate::exact::terms::Exps>) -> Iv {
        let mut sum = Iv::point(Rat::ZERO);
        for (e, c) in q.t.iter().filter(|(e, _)| but != Some(*e)) {
            let mut m = Iv::point(Rat::ONE);
            for (i, k) in e.iter().enumerate().filter(|(_, k)| **k > 0) {
                let v = self.vars.get(i).cloned().unwrap_or_else(Iv::all);
                m = m.mul(&v.pow(*k));
            }
            sum = sum.add(&m.scale(c));
            if sum.is_all() {
                break;
            }
        }
        sum
    }

    /// 式ごとの範囲から、変数ごとの区間をせばめる。矛盾すれば false
    fn spread(&mut self) -> bool {
        for _ in 0..3 {
            let mut news = false;
            for k in 0..self.list.len() {
                let (q, r) = self.list[k].clone();
                self.vars.resize(q.n.max(self.vars.len()), Iv::all());
                for i in 0..q.n {
                    // q = c x + (x の無い式)
                    let mut with = q.t.iter().filter(|(e, _)| e[i] > 0);
                    let (Some((e, c)), None) = (with.next(), with.next()) else { continue };
                    if e.iter().sum::<u32>() != 1 {
                        continue;
                    }
                    let v = Iv::of(&r).add(&self.value_without(&q, Some(e)).scale(&-Rat::ONE)).scale(&(Rat::ONE / c));
                    match self.vars[i].meet(&v) {
                        None => return false,
                        Some((m, smaller)) => {
                            if smaller {
                                self.vars[i] = m;
                                news = true;
                            }
                        }
                    }
                }
            }
            if !news {
                break;
            }
        }
        true
    }

    /// 符号の分かっている変数で割る（p の符号も合わせて）
    fn cancel(&self, p: &MPoly) -> MPoly {
        let mut p = p.clone();
        for i in 0..self.vars.len() {
            let s = self.vars[i].sign();
            while s != 0 && p.deg_in(i) > 0 {
                let Some(q) = p.div_var(i) else { break };
                p = if s > 0 { q } else { q.neg() };
            }
        }
        p
    }

    fn test(&self, q: &MPoly, b: &Rat, r: Rel) -> Option<bool> {
        if let Some(t) = self.list.iter().find(|(k, _)| **k == *q).and_then(|(_, range)| range.test(b, r)) {
            return Some(t);
        }
        if self.vars.iter().all(Iv::is_all) && q.t.keys().any(|e| e.iter().any(|k| k % 2 == 1)) {
            return None;
        }
        self.value(q).range().test(b, r)
    }
}

/// $p\ \square\ 0$ を $q\ \square\ b$ に
fn view(p: &MPoly, s: Sign) -> (MPoly, Rat, Rel) {
    let mut q = p.clone();
    let c = q.t.remove(&vec![0; p.n]).unwrap_or(Rat::ZERO);
    let k = q.t.values().next_back().cloned().unwrap_or(Rat::ONE);
    let up = num::sign(&k) > 0;
    if k != Rat::ONE {
        q = q.scale(&(Rat::ONE / &k));
    }
    let r = match (s, up) {
        (Sign::Lt, true) => Rel::Lt,
        (Sign::Lt, false) => Rel::Gt,
        (Sign::Le, true) => Rel::Le,
        (Sign::Le, false) => Rel::Ge,
        (Sign::Eq, _) => Rel::Eq,
        (Sign::Ne, _) => Rel::Ne,
    };
    (q, -c / k, r)
}

/// $q\ \square\ b$ を条件に戻す
fn back(q: &MPoly, b: &Rat, r: Rel) -> Cond {
    let mut p = q.clone();
    if !b.is_zero() {
        p.t.insert(vec![0; q.n], -b.clone());
    }
    match r {
        Rel::Lt => atom(p, Sign::Lt),
        Rel::Le => atom(p, Sign::Le),
        Rel::Gt => atom(p.neg(), Sign::Lt),
        Rel::Ge => atom(p.neg(), Sign::Le),
        Rel::Eq => atom(p, Sign::Eq),
        Rel::Ne => atom(p, Sign::Ne),
    }
}

/// 同じ意味の、短い条件（[`assuming`] のことが成り立つ所で）
pub(crate) fn tidy(c: &Cond) -> Cond {
    super::eval::timed("片付け", || format!("原子 {}", c.size()), || tidied(c))
}

fn tidied(c: &Cond) -> Cond {
    let given = GIVEN.with(|g| g.borrow().clone());
    go(c, &given)
}

fn go(c: &Cond, known: &Known) -> Cond {
    match c {
        Cond::True | Cond::False => c.clone(),
        Cond::Atom(p, s) => {
            if !afford(p.t.len() / 2 + known.list.len() / 16) {
                return c.clone();
            }
            let short = known.cancel(p);
            if short.as_constant().is_some() {
                return atom(short, *s);
            }
            let (q, b, r) = view(&short, *s);
            match known.test(&q, &b, r) {
                Some(true) => Cond::True,
                Some(false) => Cond::False,
                None if short.t.len() == p.t.len() && short == *p => c.clone(),
                None => atom(short, *s),
            }
        }
        Cond::And(v) => all(v.clone(), known),
        Cond::Or(v) => all(v.iter().map(Cond::not).collect(), known).not(),
    }
}

fn all(v: Vec<Cond>, outer: &Known) -> Cond {
    if !afford(v.len() + outer.list.len()) {
        return and(v);
    }
    let mut known = outer.clone();
    let mut touched: Vec<usize> = Vec::new();
    let mut rest = v;
    // 内側が条件 1 つに縮んだら、それも使ってもう一度
    for _ in 0..4 {
        let mut news = false;
        let mut complex: Vec<Cond> = Vec::new();
        let mut stack: Vec<Cond> = std::mem::take(&mut rest);
        while let Some(c) = stack.pop() {
            match c {
                Cond::True => {}
                Cond::False => return Cond::False,
                Cond::And(w) => stack.extend(w),
                Cond::Atom(..) => match go(&c, &known) {
                    Cond::True => {}
                    Cond::False => return Cond::False,
                    Cond::Atom(p, s) => {
                        let (q, b, r) = view(&p, s);
                        let Some(at) = known.learn(q, &b, r) else { return Cond::False };
                        news = true;
                        if !touched.contains(&at) {
                            touched.push(at);
                        }
                    }
                    c => stack.push(c),
                },
                c => complex.push(c),
            }
        }
        if !news {
            rest = complex;
            break;
        }
        if !known.spread() {
            return Cond::False;
        }
        for c in complex {
            match go(&c, &known) {
                Cond::True => {}
                Cond::False => return Cond::False,
                c => rest.push(c),
            }
        }
        if rest.iter().all(|c| matches!(c, Cond::Or(_))) {
            break;
        }
    }
    let mut out = Vec::new();
    let none = Range::default();
    touched.sort_unstable();
    for k in touched {
        let (q, now) = &known.list[k];
        let before = outer.list.get(k).map_or(&none, |(_, r)| r);
        if let (Some((l, _)), Some((h, _))) = (&now.lo, &now.hi) {
            if l == h {
                out.push(back(q, l, Rel::Eq));
                continue;
            }
        }
        if now.lo != before.lo {
            if let Some((l, open)) = &now.lo {
                out.push(back(q, l, if *open { Rel::Gt } else { Rel::Ge }));
            }
        }
        if now.hi != before.hi {
            if let Some((h, open)) = &now.hi {
                out.push(back(q, h, if *open { Rel::Lt } else { Rel::Le }));
            }
        }
        for b in now.ne.iter().filter(|b| !before.ne.contains(b)) {
            let ends = Range { ne: Vec::new(), ..now.clone() };
            if ends.test(b, Rel::Ne).is_none() {
                out.push(back(q, b, Rel::Ne));
            }
        }
    }
    rest.reverse();
    out.extend(rest);
    and(out)
}

#[cfg(test)]
mod tests {
    use super::super::algebra::or;
    use super::*;
    use crate::exact::num::Int;

    const N: usize = 3;

    /// でたらめに作った条件を、簡約の前と後で、格子の点の全部で比べる
    #[test]
    fn a_tidied_condition_means_the_same() {
        let mut seed = 7u64;
        let mut next = |n: u64| {
            seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
            (seed >> 33) % n
        };
        fn make(depth: usize, next: &mut dyn FnMut(u64) -> u64) -> Cond {
            if depth == 0 || next(4) == 0 {
                let int = |k: i64| Rat::from(Int::from(k));
                let (x, y) = (MPoly::var(N, 0), MPoly::var(N, 1));
                let base = match next(4) {
                    0 => x,
                    1 => y,
                    2 => x.add(&y).unwrap(),
                    _ => x.mul(&y).unwrap(),
                };
                let p = base.scale(&int([1, -1, 2, -3][next(4) as usize])).add(&MPoly::constant(N, int(next(7) as i64 - 3))).unwrap();
                return atom(p, [Sign::Lt, Sign::Le, Sign::Eq, Sign::Ne][next(4) as usize]);
            }
            let v = (0..2 + next(3)).map(|_| make(depth - 1, next)).collect();
            if next(2) == 0 { and(v) } else { or(v) }
        }
        let mut shorter = 0;
        for _ in 0..600 {
            let c = make(3, &mut next);
            let d = tidy(&c);
            shorter += usize::from(d.size() < c.size());
            for (i, j) in (0..169).map(|k| (k / 13 - 6, k % 13 - 6)) {
                let half = |k: i64| Rat::from(Int::from(k)) / Rat::from(Int::from(2));
                let at = |c: &Cond| c.put(0, &half(i)).unwrap().put(1, &half(j)).unwrap();
                assert_eq!(at(&c), at(&d), "{c:?}\n{d:?}\nx = {i}/2, y = {j}/2");
            }
        }
        assert!(shorter > 300, "{shorter}");
        // 分かっていることの下でも（それが成り立つ点だけで比べる）
        for _ in 0..400 {
            let (c, g) = (make(3, &mut next), and(vec![make(0, &mut next), make(0, &mut next)]));
            let d = assuming(std::slice::from_ref(&g), || tidy(&c));
            for (i, j) in (0..169).map(|k| (k / 13 - 6, k % 13 - 6)) {
                let half = |k: i64| Rat::from(Int::from(k)) / Rat::from(Int::from(2));
                let at = |c: &Cond| c.put(0, &half(i)).unwrap().put(1, &half(j)).unwrap();
                if at(&g) == Cond::True {
                    assert_eq!(at(&c), at(&d), "{g:?}\n{c:?}\n{d:?}\nx = {i}/2, y = {j}/2");
                }
            }
        }
    }
}
