//! 実数の量化を、式の計算だけで消す（文書 31 の LF2「式の計算」）。
//!
//! 相手は、有理数の係数の多項式の「$p\ \square\ 0$」（$\square$ は $<,\le,=,\ne$）を ∧・∨ でつないだ条件 [`Cond`]。
//!
//! - [`eliminate`]: $\exists x\,\varphi$ を、$x$ の無い同じ意味の条件にする。$\varphi$ が $x$ について 2 次以下なら、
//!   調べる $x$ は有限個で足りる: $-\infty$、各式の根 $e$（$\le,=$ のとき）、根のすぐ右 $e+0$（$<,\ne$ のとき）。
//!   根 $\frac{-b\pm\sqrt{b^2-4ac}}{2a}$ は数にせず、入れた結果を $P+Q\sqrt r\ \square\ 0$ の形の条件に直す（仮想の代入）
//! - [`solve_line`]: 変数が 1 つだけになった条件は、次数によらず、実根を分けて区間ごとに 1 点と根そのものを調べる
//!
//! どちらも答えは正確。式が大きくなりすぎたら [`Stop`]（答えを出さない）。

use super::eval::{timed, trace};
use super::simplify::{assuming, tidy};
use crate::exact::mpoly::MPoly;
use crate::exact::num::{self, Int, Rat};
use crate::exact::poly::{self, Poly};
use crate::exact::roots;
use crate::exact::Budget;

/// 計算をやめた（式が大きすぎる・この方法の外）
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Stop {
    Big,
    /// 変数について 3 次以上で、ほかの文字も入っている
    Degree,
}

impl From<crate::exact::mpoly::Big> for Stop {
    fn from(_: crate::exact::mpoly::Big) -> Stop {
        Stop::Big
    }
}

impl From<crate::exact::TimeUp> for Stop {
    fn from(_: crate::exact::TimeUp) -> Stop {
        Stop::Big
    }
}

type R<T> = Result<T, Stop>;

/// 多項式と 0 の関係
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Sign {
    Lt,
    Le,
    Eq,
    Ne,
}

/// 量化の無い条件
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Cond {
    True,
    False,
    Atom(MPoly, Sign),
    And(Vec<Cond>),
    Or(Vec<Cond>),
}

/// 条件の原子の数の上限（超えたら [`Stop::Big`]）
const MAX_ATOMS: usize = 20_000;
/// 1 変数の条件を解くとき、根をまとめて見る多項式の次数の上限と、根を分ける仕事の量
const MAX_DEGREE: i64 = 40;
const ROOT_WORK: u64 = 2_000_000;

pub(crate) fn and(v: Vec<Cond>) -> Cond {
    join(v, true)
}

pub(crate) fn or(v: Vec<Cond>) -> Cond {
    join(v, false)
}

/// ∧（`all`）・∨ でつなぐ。真・偽を片付け、同じものを 1 つにし、同じ式どうしの関係をまとめる
fn join(v: Vec<Cond>, all: bool) -> Cond {
    let (unit, zero) = if all { (Cond::True, Cond::False) } else { (Cond::False, Cond::True) };
    let mut out: Vec<Cond> = Vec::new();
    let mut stack: Vec<Cond> = v.into_iter().rev().collect();
    while let Some(c) = stack.pop() {
        if c == unit {
            continue;
        }
        if c == zero {
            return zero;
        }
        match c {
            Cond::And(w) if all => stack.extend(w.into_iter().rev()),
            Cond::Or(w) if !all => stack.extend(w.into_iter().rev()),
            Cond::Atom(p, s) => {
                let (mut p, mut s) = (p, s);
                let mut keep = true;
                let mut k = 0;
                note(out.len() as i64 / 16);
                while k < out.len() {
                    let Cond::Atom(q, t) = &out[k] else {
                        k += 1;
                        continue;
                    };
                    match pair(&p, s, q, *t, all) {
                        Pair::Apart => k += 1,
                        Pair::Zero => return zero,
                        Pair::Drop => {
                            keep = false;
                            break;
                        }
                        Pair::Only(r, u) => {
                            out.remove(k);
                            (p, s) = (r, u);
                            k = 0;
                        }
                        Pair::Unit => {
                            // 2 つ合わせて何も言っていない（∨ の全体は zero で返すので、ここには来ない）
                            return zero;
                        }
                    }
                }
                if keep {
                    out.push(Cond::Atom(p, s));
                }
            }
            c => {
                if !out.contains(&c) {
                    out.push(c);
                }
            }
        }
    }
    match out.len() {
        0 => unit,
        1 => out.pop().unwrap(),
        _ if all => Cond::And(out),
        _ => Cond::Or(out),
    }
}

enum Pair {
    /// 関わりが無い
    Apart,
    /// ∧ なら偽、∨ なら真
    Zero,
    /// 新しいほうは要らない
    Drop,
    /// 2 つを 1 つに
    Only(MPoly, Sign),
    #[allow(dead_code)]
    Unit,
}

/// 同じ式（符号だけ違う式も）の関係 2 つをまとめる。符号の集合 {−, 0, +} で考える
fn pair(p: &MPoly, s: Sign, q: &MPoly, t: Sign, all: bool) -> Pair {
    let bits = |s: Sign, flip: bool| -> u8 {
        let b = match s {
            Sign::Lt => 0b001,
            Sign::Le => 0b011,
            Sign::Eq => 0b010,
            Sign::Ne => 0b101,
        };
        if flip { (b & 0b010) | ((b & 1) << 2) | (b >> 2) } else { b }
    };
    let flip = if p == q {
        false
    } else if p.t.len() == q.t.len() && p.t.iter().zip(&q.t).all(|((e, c), (f, d))| num::sign(c) != num::sign(d) && e == f && (c + d).is_zero()) {
        true
    } else {
        return Pair::Apart;
    };
    let (a, b) = (bits(s, false), bits(t, flip));
    let c = if all { a & b } else { a | b };
    if c == b {
        return Pair::Drop;
    }
    match c {
        0b000 | 0b111 => Pair::Zero,
        0b001 => Pair::Only(p.clone(), Sign::Lt),
        0b011 => Pair::Only(p.clone(), Sign::Le),
        0b010 => Pair::Only(p.clone(), Sign::Eq),
        0b101 => Pair::Only(p.clone(), Sign::Ne),
        0b100 => Pair::Only(p.neg(), Sign::Lt),
        _ => Pair::Only(p.neg(), Sign::Le),
    }
}

thread_local! {
    /// 残りの仕事の量（原子を作るたびに、項の数だけ減る）
    static LEFT: std::cell::Cell<i64> = const { std::cell::Cell::new(i64::MAX) };
    static USED: std::cell::Cell<i64> = const { std::cell::Cell::new(0) };
    /// [`within`] 1 回の上限（[`capped`]）
    static CAP: std::cell::Cell<i64> = const { std::cell::Cell::new(i64::MAX) };
    /// [`within`] のどれかが、仕事の量の上限を超えたか（[`watched`]）
    static OVER: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// 計算に使った仕事の量（この判定のものと、厳密値の道のもの）
#[derive(Debug, Clone, Copy, Default)]
pub(crate) struct Cost {
    work: i64,
    exact: u64,
}

impl Cost {
    /// 同じ計算をもう一度する代わりに、仕事の量だけを数える（調べきれるかどうかが変わらないように）
    pub(crate) fn again(self) {
        note(self.work);
        crate::exact::spend(self.exact);
    }
}

/// `f` の答えと、使った仕事の量と、途中で上限を超えたか（超えていなければ、もっと大きい上限でも同じ答えになる）
pub(crate) fn watched<T>(f: impl FnOnce() -> T) -> (T, Cost, bool) {
    let before = (used(), crate::exact::spent(), OVER.replace(false));
    let out = f();
    let over = OVER.get();
    OVER.set(before.2 || over);
    (out, Cost { work: used() - before.0, exact: crate::exact::spent().saturating_sub(before.1) }, over)
}

/// 仕事の量の上限を決めて `f` を計算する。超えたら [`Stop::Big`]
pub(crate) fn within<T>(work: i64, f: impl FnOnce() -> Result<T, Stop>) -> Result<T, Stop> {
    let work = work.min(cap());
    let before = LEFT.with(|l| l.replace(work));
    let out = f();
    let used = work - LEFT.with(|l| l.get());
    if used > work {
        OVER.set(true);
    }
    LEFT.with(|l| l.set(before.saturating_sub(used)));
    out
}

/// `f` の間、[`within`] 1 回の仕事の量を `work` までにする
pub(crate) fn capped<T>(work: i64, f: impl FnOnce() -> T) -> T {
    let before = CAP.replace(work.min(cap()));
    let out = f();
    CAP.set(before);
    out
}

/// 今の、[`within`] 1 回の上限
pub(crate) fn cap() -> i64 {
    CAP.get()
}

/// 今までに使った仕事の量
pub(crate) fn used() -> i64 {
    USED.with(|u| u.get())
}

/// 原子を作らない仕事（1 変数の根など）も数える
fn charge(n: u64) -> R<()> {
    note(i64::try_from(n).unwrap_or(i64::MAX));
    spent()
}

/// 仕事の量を数えるだけ（超えたかは、次の [`spent`] で分かる）
fn note(n: i64) {
    LEFT.with(|l| l.set(l.get().saturating_sub(n)));
    USED.with(|u| u.set(u.get().saturating_add(n)));
}

/// 片付けの仕事を数える。もう残りが無ければ false（片付けずに返して、呼んだ側で止まる）
pub(super) fn afford(n: usize) -> bool {
    note(n as i64);
    spent().is_ok()
}

/// 1 変数の根を分ける計算の上限と、使った量を数えること
fn rooted<T>(f: impl FnOnce(&Budget) -> R<T>) -> R<T> {
    let budget = Budget::new(ROOT_WORK);
    let out = f(&budget);
    charge(budget.used() / 4)?;
    out
}

fn spent() -> R<()> {
    if LEFT.with(|l| l.get()) < 0 || crate::timing::overtime_now_and_then() { Err(Stop::Big) } else { Ok(()) }
}

/// $p\ \square\ 0$。係数を整数にそろえ、見ただけで決まるものは真・偽にする
pub(crate) fn atom(p: MPoly, s: Sign) -> Cond {
    note(1 + p.t.len() as i64);
    if let Some(c) = p.as_constant() {
        return truth(num::sign(&c), s);
    }
    let p = primitive(p, matches!(s, Sign::Eq | Sign::Ne));
    // 項が全部、偶数乗で同じ符号なら、0 以上（0 以下）
    let mut signs = [false, false];
    let mut constant = false;
    for (e, c) in &p.t {
        if e.iter().any(|k| k % 2 == 1) {
            return Cond::Atom(p, s);
        }
        constant |= e.iter().all(|k| *k == 0);
        signs[usize::from(num::sign(c) > 0)] = true;
    }
    match signs {
        [false, true] if constant => truth(1, s),
        [true, false] if constant => truth(-1, s),
        [false, true] => match s {
            Sign::Lt => Cond::False,
            Sign::Le | Sign::Eq => squares(&p, Sign::Eq),
            Sign::Ne => squares(&p, Sign::Ne),
        },
        [true, false] => match s {
            Sign::Le => Cond::True,
            Sign::Eq => squares(&p, Sign::Eq),
            Sign::Lt | Sign::Ne => squares(&p, Sign::Ne),
        },
        _ => Cond::Atom(p, s),
    }
}

/// 偶数乗の項だけの和が 0（どの項も 0）か、0 でないか
fn squares(p: &MPoly, s: Sign) -> Cond {
    let terms = p.t.keys().map(|e| {
        let factors = e.iter().enumerate().filter(|(_, k)| **k > 0).map(|(i, _)| Cond::Atom(MPoly::var(p.n, i), s)).collect();
        if s == Sign::Eq { or(factors) } else { and(factors) }
    });
    let v = terms.collect();
    if s == Sign::Eq { and(v) } else { or(v) }
}

fn truth(sign: i32, s: Sign) -> Cond {
    let ok = match s {
        Sign::Lt => sign < 0,
        Sign::Le => sign <= 0,
        Sign::Eq => sign == 0,
        Sign::Ne => sign != 0,
    };
    if ok { Cond::True } else { Cond::False }
}

/// 正の数を掛けて、係数を互いに素な整数にする。`either` なら符号もそろえる（= と ≠）
pub(crate) fn primitive(p: MPoly, either: bool) -> MPoly {
    let p = coprime(p);
    if either && p.t.values().next_back().is_some_and(|c| num::sign(c) < 0) { p.neg() } else { p }
}

/// 正の数を掛けて、係数を互いに素な整数にする
fn coprime(p: MPoly) -> MPoly {
    if p.t.is_coprime() {
        return p;
    }
    let mut den = Int::ONE;
    // 係数は、ほとんどいつも整数
    for c in p.t.values().filter(|c| !c.is_int()) {
        den = num::lcm(&den, &Int::from(c.denominator().clone()));
    }
    let whole = den == Int::ONE;
    let mut g = Int::ZERO;
    for c in p.t.values() {
        g = if whole { num::gcd(&g, c.numerator()) } else { num::gcd(&g, &(c.numerator() * (&den / Int::from(c.denominator().clone())))) };
        if whole && g == Int::ONE {
            break;
        }
    }
    if g == Int::ZERO {
        return p;
    }
    let k = Rat::from(den) / Rat::from(g);
    let p = if k == Rat::ONE { p } else { p.scale(&k) };
    p.t.note_coprime();
    p
}

impl Cond {
    /// $x\to-x$ とした条件
    pub(crate) fn flipped(&self, x: usize) -> Cond {
        match self {
            Cond::Atom(p, s) => atom(p.flip(x), *s),
            Cond::And(v) => and(v.iter().map(|c| c.flipped(x)).collect()),
            Cond::Or(v) => or(v.iter().map(|c| c.flipped(x)).collect()),
            c => c.clone(),
        }
    }

    pub(crate) fn not(&self) -> Cond {
        match self {
            Cond::True => Cond::False,
            Cond::False => Cond::True,
            Cond::Atom(p, s) => match s {
                Sign::Lt => atom(p.neg(), Sign::Le),
                Sign::Le => atom(p.neg(), Sign::Lt),
                Sign::Eq => atom(p.clone(), Sign::Ne),
                Sign::Ne => atom(p.clone(), Sign::Eq),
            },
            Cond::And(v) => or(v.iter().map(Cond::not).collect()),
            Cond::Or(v) => and(v.iter().map(Cond::not).collect()),
        }
    }

    pub(crate) fn atoms(&self, f: &mut dyn FnMut(&MPoly, Sign)) {
        match self {
            Cond::True | Cond::False => {}
            Cond::Atom(p, s) => f(p, *s),
            Cond::And(v) | Cond::Or(v) => v.iter().for_each(|c| c.atoms(f)),
        }
    }

    pub(crate) fn size(&self) -> usize {
        let mut n = 0;
        self.atoms(&mut |_, _| n += 1);
        n
    }

    /// 変数 x を使うか
    pub(crate) fn uses(&self, x: usize) -> bool {
        let mut yes = false;
        self.atoms(&mut |p, _| yes |= p.deg_in(x) > 0);
        yes
    }

    pub(crate) fn degree(&self, x: usize) -> u32 {
        let mut d = 0;
        self.atoms(&mut |p, _| d = d.max(p.deg_in(x)));
        d
    }

    /// 使っている変数
    pub(crate) fn vars(&self) -> Vec<usize> {
        let mut seen: Vec<bool> = Vec::new();
        self.atoms(&mut |p, _| {
            seen.resize(p.n, false);
            for e in p.t.keys() {
                e.iter().zip(&mut seen).for_each(|(k, s)| *s |= *k > 0);
            }
        });
        seen.iter().enumerate().filter(|(_, s)| **s).map(|(i, _)| i).collect()
    }

    /// x の入った原子を、x の係数の並びと関係から作った条件に置き換える。同じ原子は何度も出てくるので、作った条件を使い回す
    /// （仕事の量は、作り直したときと同じだけ数える。調べきれるかどうかが変わらないように）
    fn placed(&self, x: usize, f: &mut dyn FnMut(&[MPoly], Sign) -> R<Cond>) -> R<Cond> {
        type Made = (Sign, Cond, i64, u64);
        let mut seen: std::collections::HashMap<MPoly, Vec<Made>> = std::collections::HashMap::new();
        self.map(&mut |p, s| {
            if p.deg_in(x) == 0 {
                return Ok(Cond::Atom(p.clone(), s));
            }
            if let Some((_, c, work, exact)) = seen.get(p).and_then(|v| v.iter().find(|m| m.0 == s)) {
                note(*work);
                crate::exact::spend(*exact);
                return Ok(c.clone());
            }
            let before = (used(), crate::exact::spent());
            let c = f(&coefficients(p, x), s)?;
            seen.entry(p.clone()).or_default().push((s, c.clone(), used() - before.0, crate::exact::spent().saturating_sub(before.1)));
            Ok(c)
        })
    }

    /// 原子を置き換える
    fn map(&self, f: &mut dyn FnMut(&MPoly, Sign) -> R<Cond>) -> R<Cond> {
        Ok(match self {
            Cond::True => Cond::True,
            Cond::False => Cond::False,
            Cond::Atom(p, s) => {
                spent()?;
                f(p, *s)?
            }
            Cond::And(v) => {
                let mut out = Vec::with_capacity(v.len());
                for c in v {
                    match c.map(f)? {
                        Cond::False => return Ok(Cond::False),
                        c => out.push(c),
                    }
                }
                and(out)
            }
            Cond::Or(v) => {
                let mut out = Vec::with_capacity(v.len());
                for c in v {
                    match c.map(f)? {
                        Cond::True => return Ok(Cond::True),
                        c => out.push(c),
                    }
                }
                or(out)
            }
        })
    }

    /// 変数 x に有理数を入れる
    pub(crate) fn put(&self, x: usize, v: &Rat) -> R<Cond> {
        self.map(&mut |p, s| {
            if p.deg_in(x) == 0 {
                return Ok(Cond::Atom(p.clone(), s));
            }
            let mut sum = MPoly::zero(p.n);
            for (k, c) in coefficients(p, x).into_iter().enumerate() {
                sum.plus(&c.scale(&power(v, k)))?;
            }
            Ok(atom(sum, s))
        })
    }
}

pub(crate) fn power(v: &Rat, k: usize) -> Rat {
    let mut out = Rat::ONE;
    for _ in 0..k {
        out = out * v;
    }
    out
}

/// x の多項式と見た係数（低い次数から）
pub(crate) fn coefficients(p: &MPoly, x: usize) -> Vec<MPoly> {
    let mut out = vec![MPoly::zero(p.n); p.deg_in(x) as usize + 1];
    for (e, c) in &p.t {
        let k = e[x] as usize;
        let mut e = e.clone();
        e[x] = 0;
        out[k].t.insert(e, c.clone());
    }
    out
}

/// 根の候補 $\frac{p+q\sqrt r}{s}$
#[derive(Debug, Clone)]
pub(crate) struct Root {
    pub p: MPoly,
    pub q: MPoly,
    pub r: MPoly,
    pub s: MPoly,
}

/// $P+Q\sqrt r\ \square\ 0$（r ≥ 0 のとき）
pub(crate) fn radical(p: MPoly, q: MPoly, r: &MPoly, s: Sign) -> R<Cond> {
    if q.is_zero() || r.is_zero() {
        return Ok(atom(p, s));
    }
    // D = P² − Q² r。項の数の 2 乗だけ掛け算をする
    charge(((p.len() * p.len() + q.len() * q.len() * r.len()) / 8) as u64)?;
    let d = p.mul(&p)?.sub(&q.mul(&q)?.mul(r)?)?;
    let a = |p: &MPoly, s| atom(p.clone(), s);
    Ok(match s {
        Sign::Eq => and(vec![atom(p.mul(&q)?, Sign::Le), atom(d, Sign::Eq)]),
        Sign::Ne => or(vec![atom(p.mul(&q)?.neg(), Sign::Lt), atom(d, Sign::Ne)]),
        Sign::Lt => or(vec![and(vec![a(&p, Sign::Lt), atom(d.neg(), Sign::Lt)]), and(vec![a(&q, Sign::Le), or(vec![a(&p, Sign::Lt), a(&d, Sign::Lt)])])]),
        Sign::Le => or(vec![and(vec![a(&p, Sign::Le), atom(d.neg(), Sign::Le)]), and(vec![a(&q, Sign::Le), atom(d, Sign::Le)])]),
    })
}

impl Root {
    /// g(e) □ 0
    fn at(&self, g: &[MPoly], sign: Sign) -> R<Cond> {
        let n = self.p.n;
        let d = g.len() - 1;
        // (p + q√r)^k = A_k + B_k √r、分母は s^d
        let (mut a, mut b) = (MPoly::one(n), MPoly::zero(n));
        let mut powers = vec![MPoly::one(n)];
        for _ in 0..d {
            powers.push(powers.last().unwrap().mul(&self.s)?);
        }
        let (mut x, mut y) = (MPoly::zero(n), MPoly::zero(n));
        for (k, c) in g.iter().enumerate() {
            if !c.is_zero() {
                let w = c.mul(&powers[d - k])?;
                x.plus(&a.mul(&w)?)?;
                y.plus(&b.mul(&w)?)?;
            }
            if k < d {
                let (na, nb) = (a.mul(&self.p)?.add(&b.mul(&self.q)?.mul(&self.r)?)?, a.mul(&self.q)?.add(&b.mul(&self.p)?)?);
                (a, b) = (na, nb);
            }
        }
        // 分母の符号をそろえる（奇数乗なら s を掛ける）
        if d % 2 == 1 && !matches!(sign, Sign::Eq | Sign::Ne) {
            x = x.mul(&self.s)?;
            y = y.mul(&self.s)?;
        }
        radical(x, y, &self.r, sign)
    }

    /// g(e + 0) □ 0（根のすぐ右）
    fn after(&self, g: &[MPoly], sign: Sign) -> R<Cond> {
        let zero = |g: &[MPoly]| and(g.iter().map(|c| atom(c.clone(), Sign::Eq)).collect());
        match sign {
            Sign::Eq => Ok(zero(g)),
            Sign::Ne => Ok(zero(g).not()),
            Sign::Lt | Sign::Le => {
                if g.len() == 1 {
                    return Ok(atom(g[0].clone(), sign));
                }
                let d: Vec<MPoly> = g.iter().enumerate().skip(1).map(|(k, c)| c.scale(&Rat::from(Int::from(k)))).collect();
                let below = self.at(g, Sign::Lt)?;
                if below == Cond::True {
                    return Ok(Cond::True);
                }
                let on = self.at(g, Sign::Eq)?;
                if on == Cond::False {
                    return Ok(below);
                }
                Ok(or(vec![below, and(vec![on, self.after(&d, sign)?])]))
            }
        }
    }
}

/// g(−∞) □ 0
fn far(g: &[MPoly], sign: Sign) -> Cond {
    let zero = || and(g.iter().map(|c| atom(c.clone(), Sign::Eq)).collect());
    match sign {
        Sign::Eq => zero(),
        Sign::Ne => zero().not(),
        Sign::Lt | Sign::Le => {
            let k = g.len() - 1;
            if k == 0 {
                return atom(g[0].clone(), sign);
            }
            let lead = if k % 2 == 0 { g[k].clone() } else { g[k].neg() };
            or(vec![atom(lead, Sign::Lt), and(vec![atom(g[k].clone(), Sign::Eq), far(&g[..k], sign)])])
        }
    }
}

/// 変数の行き先: 条件が片側に行くほど成り立ちやすいとき、∃ はそこだけを見ればよい
#[derive(Debug, Clone, PartialEq)]
pub(crate) enum End {
    Plus,
    Minus,
    /// $l+0$（すぐ右）
    Right(MPoly),
    On(MPoly),
}

/// x が `end` に行ったときの条件
pub(crate) fn at_end(phi: &Cond, x: usize, end: &End) -> R<Cond> {
    let root = |l: &MPoly| Root { p: l.clone(), q: MPoly::zero(l.n), r: MPoly::zero(l.n), s: MPoly::one(l.n) };
    let c = phi.placed(x, &mut |g, s| match end {
        End::Minus => Ok(far(g, s)),
        End::Plus => Ok(far(&g.iter().enumerate().map(|(k, c)| if k % 2 == 1 { c.neg() } else { c.clone() }).collect::<Vec<_>>(), s)),
        End::Right(l) => root(l).after(g, s),
        End::On(l) => root(l).at(g, s),
    })?;
    sized(c)
}

/// $\exists x\,\varphi$ と同じ意味の、x の無い条件
pub(crate) fn eliminate(phi: &Cond, x: usize) -> R<Cond> {
    timed("消去", || format!("原子 {}", phi.size()), || eliminated(phi, x))
}

fn eliminated(phi: &Cond, x: usize) -> R<Cond> {
    spent()?;
    if !phi.uses(x) {
        return Ok(phi.clone());
    }
    // ∃ は ∨ に分けられる
    if let Cond::Or(v) = phi {
        let mut out = Vec::new();
        for c in v {
            match eliminate(c, x)? {
                Cond::True => return Ok(Cond::True),
                c => out.push(c),
            }
        }
        return sized(or(out));
    }
    // x の無い条件は外へ
    if let Cond::And(v) = phi {
        let (with, without): (Vec<Cond>, Vec<Cond>) = v.iter().cloned().partition(|c| c.uses(x));
        if !without.is_empty() {
            let inner = assuming(&without, || eliminate(&and(with), x))?;
            return sized(and(without.into_iter().chain([inner]).collect()));
        }
    }
    let phi = tidy(phi);
    let phi = tidy(&timed("分解", || format!("原子 {} 次数 {}", phi.size(), phi.degree(x)), || split(&phi, x))?);
    if matches!(phi, Cond::Or(_)) || !phi.uses(x) {
        return eliminate(&phi, x);
    }
    // 1 次の等式が「かつ」にあれば、その根だけでよい
    if let Cond::And(v) = &phi {
        for c in v {
            if let Cond::Atom(p, Sign::Eq) = c {
                let g = coefficients(p, x);
                if g.len() <= 3 && g.last().unwrap().as_constant().is_some() {
                    let mut out = Vec::new();
                    for (guard, root) in roots_of(&g)? {
                        out.push(tidy(&and(vec![guard, phi.placed(x, &mut |g, s| root.at(g, s))?])));
                    }
                    return sized(or(out));
                }
            }
        }
    }
    let vars = phi.vars();
    if vars == [x] {
        return Ok(if solve_line(&phi, x)?.is_some() { Cond::True } else { Cond::False });
    }
    if phi.degree(x) > 2 {
        // 1 本の奇数次の等式だけなら、いつも解がある
        if let Cond::Atom(p, Sign::Eq) = &phi {
            let g = coefficients(p, x);
            if g.len() % 2 == 0 && g.last().unwrap().as_constant().is_some() {
                return Ok(Cond::True);
            }
        }
        return Err(Stop::Degree);
    }
    if let Some(c) = timed("端", || format!("原子 {}", phi.size()), || ends_meet(&phi, x))? {
        return sized(c);
    }
    let mut out = vec![tidy(&phi.placed(x, &mut |g, s| Ok(far(g, s)))?)];
    if out[0] == Cond::True {
        return Ok(Cond::True);
    }
    // 調べる根: 同じ式は 1 回。< と ≠ は根のすぐ右、≤ と = は根そのもの
    let mut seen: Vec<(MPoly, bool)> = Vec::new();
    let mut points = Vec::new();
    phi.atoms(&mut |p, s| {
        if p.deg_in(x) == 0 {
            return;
        }
        let key = (primitive(p.clone(), true), matches!(s, Sign::Lt | Sign::Ne));
        if !seen.contains(&key) {
            seen.push(key.clone());
            points.push(key);
        }
    });
    let mut total = 0;
    trace(|| format!("  候補: 原子 {} 点 {} 次数 {}", phi.size(), points.len(), phi.degree(x)));
    for (p, right) in points {
        for (guard, root) in roots_of(&coefficients(&p, x))? {
            if guard == Cond::False {
                continue;
            }
            let c = phi.placed(x, &mut |g, s| if right { root.after(g, s) } else { root.at(g, s) })?;
            let c = tidy(&and(vec![guard, c]));
            if c == Cond::True {
                return Ok(Cond::True);
            }
            total += c.size();
            if total > MAX_ATOMS {
                return Err(Stop::Big);
            }
            out.push(c);
        }
    }
    sized(or(out))
}

/// x について 1 次の不等式だけの条件: 「かつ」の組ごとに、どの下の端もどの上の端より小さいことを書く（フーリエ・モツキンの消去）。
/// 根を入れて「または」で並べるより、条件がずっと短い。組や、係数の符号の場合が多すぎるときは None
fn ends_meet(phi: &Cond, x: usize) -> R<Option<Cond>> {
    const BRANCHES: usize = 24;
    let mut linear = true;
    phi.atoms(&mut |p, _| linear &= p.deg_in(x) <= 1);
    if !linear {
        return Ok(None);
    }
    // 「かつ」の組の「または」に
    fn branches(c: &Cond, x: usize) -> Option<Vec<Vec<Cond>>> {
        Some(match c {
            Cond::True => vec![Vec::new()],
            Cond::False => Vec::new(),
            // ≠ は < か >
            Cond::Atom(p, Sign::Ne) if p.deg_in(x) > 0 => vec![vec![atom(p.clone(), Sign::Lt)], vec![atom(p.neg(), Sign::Lt)]],
            Cond::Atom(..) => vec![vec![c.clone()]],
            Cond::Or(w) => {
                let mut out = Vec::new();
                for c in w {
                    out.extend(branches(c, x)?);
                    if out.len() > BRANCHES {
                        return None;
                    }
                }
                out
            }
            Cond::And(w) => {
                let mut out = vec![Vec::new()];
                for c in w {
                    let b = branches(c, x)?;
                    if out.len() * b.len() > BRANCHES {
                        return None;
                    }
                    out = out.iter().flat_map(|a: &Vec<Cond>| b.iter().map(move |b| a.iter().chain(b).cloned().collect())).collect();
                }
                out
            }
        })
    }
    /// 端 $r/\lvert c\rvert$ を作る式と、開いた端か
    struct Ends {
        low: Vec<(MPoly, MPoly, bool)>,
        high: Vec<(MPoly, MPoly, bool)>,
    }
    // 1 次の不等式を 1 つずつ読む。係数の符号が分からなければ場合に分ける
    fn read(atoms: &[(MPoly, MPoly, Sign)], free: &[Cond], ends: &mut Ends, left: &mut usize, out: &mut Vec<Cond>) -> R<bool> {
        let Some(((r, c, s), rest)) = atoms.split_first() else {
            let mut all = free.to_vec();
            for (rl, cl, a) in &ends.low {
                for (rh, ch, b) in &ends.high {
                    // rl/|cl| < −rh/ch（cl < 0 < ch）
                    all.push(atom(rl.mul(ch)?.sub(&rh.mul(cl)?)?, if *a || *b { Sign::Lt } else { Sign::Le }));
                }
            }
            out.push(tidy(&and(all)));
            return Ok(true);
        };
        for way in [-1, 0, 1] {
            let here = match way {
                -1 => atom(c.clone(), Sign::Lt),
                0 => atom(c.clone(), Sign::Eq),
                _ => atom(c.neg(), Sign::Lt),
            };
            let mut free = free.to_vec();
            if here != Cond::True {
                free.push(here);
            }
            if way == 0 {
                free.push(atom(r.clone(), *s));
            }
            let known = tidy(&and(free));
            if known == Cond::False {
                continue;
            }
            if *left == 0 {
                return Ok(false);
            }
            *left -= 1;
            let free = match known {
                Cond::True => Vec::new(),
                Cond::And(w) => w,
                c => vec![c],
            };
            let side = if way < 0 { &mut ends.low } else { &mut ends.high };
            if way != 0 {
                side.push((r.clone(), c.clone(), *s == Sign::Lt));
            }
            let ok = read(rest, &free, ends, left, out)?;
            if way != 0 {
                if way < 0 { ends.low.pop() } else { ends.high.pop() };
            }
            if !ok {
                return Ok(false);
            }
        }
        Ok(true)
    }
    let Some(all) = branches(phi, x) else { return Ok(None) };
    let mut out = Vec::new();
    let mut left = 160;
    for b in all {
        spent()?;
        let b = match tidy(&and(b)) {
            Cond::True => return Ok(Some(Cond::True)),
            Cond::False => continue,
            Cond::And(w) => w,
            c => vec![c],
        };
        let (mut atoms, mut free) = (Vec::new(), Vec::new());
        for c in b {
            match c {
                Cond::Atom(p, s @ (Sign::Lt | Sign::Le)) if p.deg_in(x) == 1 => {
                    let mut g = coefficients(&p, x);
                    let c = g.remove(1);
                    atoms.push((g.remove(0), c, s));
                }
                // = は ≤ と ≥
                Cond::Atom(p, Sign::Eq) if p.deg_in(x) == 1 => {
                    for p in [p.neg(), p] {
                        let mut g = coefficients(&p, x);
                        let c = g.remove(1);
                        atoms.push((g.remove(0), c, Sign::Le));
                    }
                }
                c if !c.uses(x) => free.push(c),
                // 片付けたら別の形（等式など）になった
                _ => return Ok(None),
            }
        }
        // 符号の決まった係数から読む
        atoms.sort_by_key(|(_, c, _)| c.as_constant().is_none());
        if !read(&atoms, &free, &mut Ends { low: Vec::new(), high: Vec::new() }, &mut left, &mut out)? {
            return Ok(None);
        }
    }
    Ok(Some(or(out)))
}

fn sized(c: Cond) -> R<Cond> {
    if c.size() > MAX_ATOMS { Err(Stop::Big) } else { Ok(tidy(&c)) }
}

/// 2 次以下の式の根と、それがあるための条件
fn roots_of(g: &[MPoly]) -> R<Vec<(Cond, Root)>> {
    let n = g[0].n;
    let int = |k: i64| Rat::from(Int::from(k));
    let mut out = Vec::new();
    let line = |b: &MPoly, c: &MPoly| Root { p: c.neg(), q: MPoly::zero(n), r: MPoly::zero(n), s: b.clone() };
    match g {
        [c, b] => out.push((atom(b.clone(), Sign::Ne), line(b, c))),
        [c, b, a] => {
            let flat = atom(a.clone(), Sign::Eq);
            if flat != Cond::False {
                out.push((and(vec![flat, atom(b.clone(), Sign::Ne)]), line(b, c)));
            }
            let d = b.mul(b)?.sub(&a.mul(c)?.scale(&int(4)))?;
            let guard = and(vec![atom(a.clone(), Sign::Ne), atom(d.neg(), Sign::Le)]);
            for k in [1, -1] {
                // 判別式が 0 なら重根 1 つ
                if k == -1 && d.is_zero() {
                    break;
                }
                out.push((guard.clone(), Root { p: b.neg(), q: MPoly::constant(n, int(k)), r: d.clone(), s: a.scale(&int(2)) }));
            }
        }
        [_] => {}
        _ => return Err(Stop::Degree),
    }
    Ok(out)
}

/// 次数を下げた条件、下に有界でない所、端になれる根（あるための条件つき）
#[allow(clippy::type_complexity)]
pub(crate) fn ends(phi: &Cond, x: usize) -> R<(Cond, Cond, Vec<(Cond, Root)>)> {
    let phi = tidy(&split(&tidy(phi), x)?);
    let endless = tidy(&at_end(&phi, x, &End::Minus)?);
    let mut points: Vec<MPoly> = Vec::new();
    phi.atoms(&mut |p, _| {
        let p = primitive(p.clone(), true);
        if p.deg_in(x) > 0 && !points.contains(&p) {
            points.push(p);
        }
    });
    let mut roots = Vec::new();
    for p in points {
        roots.extend(roots_of(&coefficients(&p, x))?.into_iter().filter(|r| r.0 != Cond::False));
    }
    Ok((phi, endless, roots))
}

/// $\inf\{x\mid\varphi\}$（文書 33 の TI9）
pub(crate) struct Least {
    /// この条件のとき、下限はこの根
    pub cases: Vec<(Cond, Root)>,
    /// 下に有界でない所・元が無い所
    pub endless: Cond,
    pub empty: Cond,
}

/// 下限になる根 $e$: $e$ か $e+0$ が条件に合い、$e$ より小さい元が無い（`attained` なら、$e$ そのものが合う）。`y` は使っていない変数
pub(crate) fn least(phi: &Cond, x: usize, y: usize, attained: bool) -> R<Least> {
    let (phi, endless, roots) = ends(phi, x)?;
    let n = MPoly::one(super::build::N).n;
    let empty = tidy(&eliminate(&phi, x)?.not());
    let less = atom(MPoly::var(n, x).sub(&MPoly::var(n, y))?, Sign::Lt);
    let below = eliminate(&and(vec![phi.clone(), less]), x)?;
    let mut cases = Vec::new();
    for (guard, root) in roots {
        let mut near = vec![phi.placed(x, &mut |g, s| root.at(g, s))?];
        if !attained {
            near.push(phi.placed(x, &mut |g, s| root.after(g, s))?);
        }
        let before = below.placed(y, &mut |g, s| root.at(g, s))?;
        let c = sized(tidy(&and(vec![guard, or(near), before.not()])))?;
        if c != Cond::False {
            cases.push((c, root));
        }
    }
    Ok(Least { cases, endless, empty })
}

/// 次数を下げる: $x^k$ がくくり出せる式と、ほかの原子の式で割り切れる式を、積に分ける
fn split(phi: &Cond, x: usize) -> R<Cond> {
    if phi.degree(x) < 3 {
        return Ok(phi.clone());
    }
    let mut known: Vec<MPoly> = Vec::new();
    phi.atoms(&mut |p, _| {
        let d = p.deg_in(x);
        if (1..=2).contains(&d) && !known.contains(p) {
            known.push(p.clone());
        }
    });
    phi.map(&mut |p, s| {
        if p.deg_in(x) < 3 {
            return Ok(Cond::Atom(p.clone(), s));
        }
        let mut factors = Vec::new();
        let mut rest = p.clone();
        for q in std::iter::once(MPoly::var(p.n, x)).chain(known.iter().cloned()) {
            while rest.deg_in(x) >= q.deg_in(x) {
                let Some(r) = divide(&rest, &q)? else { break };
                factors.push(q.clone());
                rest = r;
            }
        }
        if factors.is_empty() {
            return Ok(Cond::Atom(p.clone(), s));
        }
        factors.push(rest);
        product(&factors, s)
    })
}

/// 積 $\prod f_i\ \square\ 0$ を、因子ごとの条件に。同じ因子は 1 つにまとめる（偶数個なら符号に関わらず、0 でないことだけが要る）。
/// まとめないと、$x^{24}$ だけで $2^{24}$ 通りの符号を並べてしまう
pub(crate) fn product(f: &[MPoly], s: Sign) -> R<Cond> {
    let mut each: Vec<(&MPoly, bool)> = Vec::new();
    for p in f {
        match each.iter_mut().find(|(q, _)| *q == p) {
            Some((_, odd)) => *odd = !*odd,
            None => each.push((p, true)),
        }
    }
    let all = |s: Sign| each.iter().map(|(p, _)| atom((*p).clone(), s)).collect::<Vec<_>>();
    Ok(match s {
        Sign::Eq => or(all(Sign::Eq)),
        Sign::Ne => and(all(Sign::Ne)),
        Sign::Le => or(vec![or(all(Sign::Eq)), product(f, Sign::Lt)?]),
        Sign::Lt => {
            // 負の因子の数が奇数
            fn odd(f: &[&MPoly], want: bool) -> Cond {
                let Some((p, rest)) = f.split_first() else { return if want { Cond::False } else { Cond::True } };
                or(vec![and(vec![atom((*p).clone(), Sign::Lt), odd(rest, !want)]), and(vec![atom(p.neg(), Sign::Lt), odd(rest, want)])])
            }
            let (single, twice): (Vec<(&MPoly, bool)>, Vec<(&MPoly, bool)>) = each.iter().copied().partition(|e| e.1);
            if single.len() > 10 {
                return Err(Stop::Big);
            }
            let single: Vec<&MPoly> = single.into_iter().map(|e| e.0).collect();
            and(twice.into_iter().map(|e| atom(e.0.clone(), Sign::Ne)).chain([odd(&single, true)]).collect())
        }
    })
}

/// 割り切れるときの商（辞書式の順の先頭の項で割っていく）
pub(crate) fn divide(p: &MPoly, q: &MPoly) -> R<Option<MPoly>> {
    // 上限を決めた試し（[`capped`]）では、割り算の 1 歩ずつも数える（項の多い式では、原子を作らずに長くかかる）
    let capped = cap() != i64::MAX;
    p.divided(q, &mut |terms| if capped { charge((terms / 8) as u64) } else { Ok(()) })
}

/// 1 変数の多項式に
fn univariate(p: &MPoly, x: usize) -> Poly {
    let mut c = vec![Rat::ZERO; p.deg_in(x) as usize + 1];
    for (e, v) in &p.t {
        c[e[x] as usize] = v.clone();
    }
    Poly::new(c)
}

/// 条件を満たす点の見本: 有理数か、無理数の根（近い値）
#[derive(Debug, Clone, PartialEq)]
pub(crate) enum Sample {
    Exact(Rat),
    /// 根を閉じ込めた区間の真ん中
    Near(f64),
}

/// 変数が x だけの条件を満たす点（無ければ None）。見つかる中で、いちばん書きやすい数を選ぶ
pub(crate) fn solve_line(phi: &Cond, x: usize) -> R<Option<Sample>> {
    // 「または」は 1 つずつ（全部の式の根をまとめると、次数が大きくなりすぎる）。書きやすい有理数を先に
    if let Cond::Or(w) = phi {
        let (mut best, mut near, mut failed): (Option<Rat>, _, _) = (None, None, None);
        for c in w {
            match solve_line(c, x) {
                Ok(Some(Sample::Exact(v))) => {
                    if best.as_ref().is_none_or(|b| cost(&v) < cost(b)) {
                        best = Some(v);
                    }
                }
                Ok(Some(s)) => near = near.or(Some(s)),
                Ok(None) => {}
                Err(e) => failed = Some(e),
            }
            // 0 と小さい整数より書きやすい数は無い
            if best.as_ref().is_some_and(|b| cost(b) <= Int::from(5)) {
                break;
            }
        }
        return match (best.map(Sample::Exact), near, failed) {
            (Some(v), ..) => Ok(Some(v)),
            // 近い値だけ見つかり、ほかに解けなかったものがあるときも、あることは確か
            (None, Some(v), None) => Ok(Some(v)),
            (None, _, Some(e)) => Err(e),
            _ => Ok(None),
        };
    }
    use dashu::base::BitTest;
    let bits = |p: &Poly| p.0.iter().map(|c| c.numerator().bit_len()).max().unwrap_or(0);
    let all = timed("積", || format!("原子 {}", phi.size()), || squarefree_product(phi, x))?;
    let cuts = timed("根", || format!("次数 {} 桁 {}", all.deg(), bits(&all)), || rooted(|b| Ok(roots::isolate(&all, b)?)))?;
    charge((cuts.len() as u64 + 1) * phi.size() as u64 * 2)?;
    let test = |v: &Rat| holds(phi, &|p: &MPoly| num::sign(&univariate(p, x).eval(v)));
    let mut found: Vec<Rat> = Vec::new();
    // 根と根の間（区間の端は根ではないので、隣り合う閉じ込めの間の 1 点で足りる）
    let n = cuts.len();
    for k in 0..=n {
        let lo = (k > 0).then(|| cuts[k - 1].hi.clone());
        let hi = (k < n).then(|| cuts[k].lo.clone());
        let v = simplest(lo.as_ref(), hi.as_ref());
        // 閉じ込めの区間どうしがくっついているとき（端は根でない）
        let v = match (&lo, &hi) {
            (Some(a), Some(b)) if a == b => a.clone(),
            _ => v,
        };
        if test(&v) {
            found.push(v);
        }
    }
    for c in &cuts {
        if c.is_exact() && test(&c.lo) {
            found.push(c.lo.clone());
        }
    }
    trace(|| format!("  1 変数: 原子 {} 次数 {} 見つけた {}", phi.size(), all.deg(), found.len()));
    if let Some(v) = found.into_iter().min_by_key(cost) {
        return Ok(Some(Sample::Exact(v)));
    }
    for c in cuts.iter().filter(|c| !c.is_exact()) {
        if holds(phi, &|p| sign_at(p, x, c, &all)) {
            let width = Rat::ONE / Rat::from(Int::ONE << 50);
            return Ok(Some(Sample::Near(rooted(|b| Ok(roots::refine(&all, c, &width, b)?))?.mid_f64())));
        }
    }
    Ok(None)
}

/// 最大公約数（互除法）の仕事を、計算の前に数える。余りの係数は、低いほうの次数に比例して桁が伸びるので、1 回の掛け算が重くなる
/// （次数 38・775 ビットで 22 秒かかった。数えないと、仕事の量の上限で止まらない）
fn division_work(a: &Poly, b: &Poly) -> R<()> {
    use dashu::base::BitTest;
    let bits = |p: &Poly| p.0.iter().map(|c| c.numerator().bit_len().max(c.denominator().bit_len())).max().unwrap_or(0) as u64;
    let (low, high) = (a.deg().min(b.deg()).max(0) as u64, a.deg().max(b.deg()).max(0) as u64);
    let words = low * bits(a).max(bits(b)) / 64;
    charge((low * high).saturating_mul(words.saturating_mul(words)) / 300)
}

/// 条件に出てくる式の、重ならない根を全部持つ多項式
fn squarefree_product(phi: &Cond, x: usize) -> R<Poly> {
    let mut all = Poly::constant(Rat::ONE);
    let mut seen: Vec<Poly> = Vec::new();
    phi.atoms(&mut |p, _| {
        let u = univariate(p, x);
        if u.deg() > 0 {
            let u = u.monic();
            if !seen.contains(&u) {
                seen.push(u);
            }
        }
    });
    for u in &seen {
        charge(((all.deg() + 1) * (u.deg() + 1) * 4) as u64)?;
        division_work(&all, u)?;
        let g = poly::gcd(&all, u);
        all = all.mul(&u.divrem(&g).0);
        if all.deg() > MAX_DEGREE {
            return Err(Stop::Big);
        }
    }
    let slope = all.deriv();
    division_work(&all, &slope)?;
    let g = poly::gcd(&all, &slope);
    Ok(if g.deg() > 0 { all.divrem(&g).0 } else { all })
}

/// 無理数の根（`all` の根を閉じ込めた区間 c の中の 1 つ）での p の符号
fn sign_at(p: &MPoly, x: usize, c: &roots::Interval, all: &Poly) -> i32 {
    let u = univariate(p, x);
    let mid = (c.lo.clone() + &c.hi) / Rat::from(Int::from(2));
    if u.deg() < 1 {
        return num::sign(&u.eval(&mid));
    }
    // この根で 0 になる式は、公約数の符号が区間の両端で変わる
    let g = poly::gcd(all, &u);
    if g.deg() > 0 && num::sign(&g.eval(&c.lo)) * num::sign(&g.eval(&c.hi)) < 0 {
        return 0;
    }
    // ほかの根は区間の中に無いので、どこで見ても同じ符号
    let s = num::sign(&u.eval(&mid));
    if s != 0 { s } else { num::sign(&u.eval(&c.lo)) }
}

/// 条件を満たす無理数の根の数
fn near_roots(phi: &Cond, x: usize) -> R<usize> {
    let all = squarefree_product(phi, x)?;
    let cuts = rooted(|b| Ok(roots::isolate(&all, b)?))?;
    Ok(cuts.iter().filter(|c| !c.is_exact() && holds(phi, &|p| sign_at(p, x, c, &all))).count())
}

/// 変数が x だけの条件の、根の近くの整数（条件を満たす整数があれば、この中にある）
fn near_integers(phi: &Cond, x: usize) -> R<Vec<Int>> {
    let quarter = Rat::ONE / Rat::from(Int::from(4));
    let mut out: Vec<Int> = (-2..=2).map(Int::from).collect();
    let mut polys: Vec<Poly> = Vec::new();
    phi.atoms(&mut |p, _| {
        let u = univariate(p, x);
        if u.deg() > 0 && !polys.contains(&u) {
            polys.push(u);
        }
    });
    for u in polys {
        let g = poly::gcd(&u, &u.deriv());
        let u = if g.deg() > 0 { u.divrem(&g).0 } else { u };
        for c in rooted(|b| Ok(roots::isolate(&u, b)?))? {
            let c = rooted(|b| Ok(roots::refine(&u, &c, &quarter, b)?))?;
            let (lo, hi) = (c.lo.floor(), c.hi.ceil());
            let mut k = lo - Int::from(2);
            while k <= hi.clone() + Int::from(2) {
                if !out.contains(&k) {
                    out.push(k.clone());
                }
                k += Int::ONE;
            }
        }
    }
    Ok(out)
}

fn integers(phi: &Cond, x: usize) -> R<Vec<Int>> {
    let mut v = near_integers(phi, x)?;
    charge(v.len() as u64 * phi.size() as u64 * 2)?;
    v.retain(|k| {
        let k = Rat::from(k.clone());
        holds(phi, &|p: &MPoly| num::sign(&univariate(p, x).eval(&k)))
    });
    Ok(v)
}

/// 変数が x だけの条件を満たす整数（書きやすいもの）
pub(crate) fn integer_in(phi: &Cond, x: usize) -> R<Option<Int>> {
    if phi.vars().iter().any(|v| *v != x) {
        return Err(Stop::Degree);
    }
    if let Cond::Or(w) = phi {
        let mut best: Option<Int> = None;
        for c in w {
            if let Some(k) = integer_in(c, x)? {
                let easy = cost(&Rat::from(k.clone()));
                if best.as_ref().is_none_or(|b| easy < cost(&Rat::from(b.clone()))) {
                    best = Some(k);
                }
                if easy <= Int::from(5) {
                    break;
                }
            }
        }
        return Ok(best);
    }
    Ok(integers(phi, x)?.into_iter().min_by_key(|k| cost(&Rat::from(k.clone()))))
}

/// 変数が x だけの条件を満たす有理数があるか
pub(crate) fn rational_in(phi: &Cond, x: usize) -> R<bool> {
    Ok(match solve_line(phi, x)? {
        None => false,
        Some(Sample::Exact(_)) => true,
        // 区間には無いので、残るのは根だけ
        Some(Sample::Near(_)) => rooted(|b| Ok(poly::rational_roots(&squarefree_product(phi, x)?, b)?))?
            .iter()
            .any(|v| holds(phi, &|p: &MPoly| num::sign(&univariate(p, x).eval(v)))),
    })
}

/// 変数が x だけの条件を満たす数の、全部の個数。区間ごと入れば None（無限個）
pub(crate) fn total(phi: &Cond, x: usize) -> R<Option<usize>> {
    let all = squarefree_product(phi, x)?;
    let cuts = rooted(|b| Ok(roots::isolate(&all, b)?))?;
    charge((cuts.len() as u64 + 1) * phi.size() as u64 * 2)?;
    let test = |v: &Rat| holds(phi, &|p: &MPoly| num::sign(&univariate(p, x).eval(v)));
    // 根と根の間は、1 点が入れば区間ごと入る
    for k in 0..=cuts.len() {
        let (lo, hi) = (k.checked_sub(1).map(|j| cuts[j].hi.clone()), cuts.get(k).map(|c| c.lo.clone()));
        let v = match (&lo, &hi) {
            (Some(a), Some(b)) if a == b => a.clone(),
            _ => simplest(lo.as_ref(), hi.as_ref()),
        };
        if test(&v) {
            return Ok(None);
        }
    }
    Ok(Some(cuts.iter().filter(|c| if c.is_exact() { test(&c.lo) } else { holds(phi, &|p| sign_at(p, x, c, &all)) }).count()))
}

/// 変数が x だけの条件を満たす数の個数（2 つ以上は 2）
pub(crate) fn count(phi: &Cond, x: usize, int: bool) -> R<usize> {
    if int {
        return Ok(integers(phi, x)?.len().min(2));
    }
    // 1 つ見つけて、それを除いてもう 1 つ探す
    match solve_line(phi, x)? {
        None => Ok(0),
        Some(Sample::Exact(v)) => {
            // 何も言っていない条件（全部の数）
            let mut width = None;
            phi.atoms(&mut |p, _| width = Some(p.n));
            let Some(n) = width else { return Ok(2) };
            let here = MPoly::var(n, x).sub(&MPoly::constant(n, v))?;
            Ok(if solve_line(&and(vec![phi.clone(), atom(here, Sign::Ne)]), x)?.is_some() { 2 } else { 1 })
        }
        // 有理数の解が無い: 無理数の根だけ。根の番号ごとに見る
        Some(Sample::Near(_)) => Ok(near_roots(phi, x)?.min(2)),
    }
}

fn holds(c: &Cond, sign: &dyn Fn(&MPoly) -> i32) -> bool {
    match c {
        Cond::True => true,
        Cond::False => false,
        Cond::Atom(p, s) => truth(sign(p), *s) == Cond::True,
        Cond::And(v) => v.iter().all(|c| holds(c, sign)),
        Cond::Or(v) => v.iter().any(|c| holds(c, sign)),
    }
}

/// 書きやすさ（小さいほど書きやすい）
fn cost(v: &Rat) -> Int {
    use dashu::base::Abs;
    let d = Int::from(v.denominator().clone());
    let n = v.numerator().clone().abs();
    &d * Int::from(3) + n + if num::sign(v) < 0 { Int::ONE } else { Int::ZERO }
}

/// 開区間 (lo, hi) の中の、いちばん書きやすい有理数
pub(crate) fn simplest(lo: Option<&Rat>, hi: Option<&Rat>) -> Rat {
    use dashu::base::Abs;
    let int = |k: i64| Rat::from(Int::from(k));
    let inside = |v: &Rat| lo.is_none_or(|l| v > l) && hi.is_none_or(|h| v < h);
    for k in [0, 1, -1, 2, -2, 3, -3] {
        if inside(&int(k)) {
            return int(k);
        }
    }
    match (lo, hi) {
        (Some(l), None) => Rat::from(l.clone().floor()) + Rat::ONE,
        (None, Some(h)) => Rat::from(h.clone().ceil()) - Rat::ONE,
        (Some(l), Some(h)) if l < h => {
            // 分母 2, 4, 5, 10, 20, 50, … で割り切れる数から
            let mut d = Int::ONE;
            loop {
                for m in [1u8, 2, 5] {
                    let q = Rat::from(&d * Int::from(m));
                    let v = Rat::from((l.clone() * &q).floor() + Int::ONE) / &q;
                    let w = Rat::from((h.clone() * &q).ceil() - Int::ONE) / &q;
                    let best = if v.clone().abs() <= w.clone().abs() { [v, w] } else { [w, v] };
                    if let Some(v) = best.into_iter().find(|v| inside(v)) {
                        return v;
                    }
                }
                d *= Int::from(10);
            }
        }
        (Some(l), _) => l.clone(),
        (None, None) => Rat::ZERO,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const N: usize = 4;
    fn v(i: usize) -> MPoly {
        MPoly::var(N, i)
    }
    fn c(k: i64) -> MPoly {
        MPoly::constant(N, Rat::from(Int::from(k)))
    }
    fn lt(a: &MPoly, b: &MPoly) -> Cond {
        atom(a.sub(b).unwrap(), Sign::Lt)
    }
    fn eq(a: &MPoly, b: &MPoly) -> Cond {
        atom(a.sub(b).unwrap(), Sign::Eq)
    }

    /// a x² + b x + c = 0 が解を持つ条件を、係数に数を入れて、判別式の答えと比べる
    #[test]
    fn a_quadratic_has_a_root_exactly_when_the_discriminant_says_so() {
        let (x, a, b, k) = (v(0), v(1), v(2), v(3));
        let p = a.mul(&x).unwrap().mul(&x).unwrap().add(&b.mul(&x).unwrap()).unwrap().add(&k).unwrap();
        for (sign, name) in [(Sign::Eq, "="), (Sign::Lt, "<"), (Sign::Le, "≤"), (Sign::Ne, "≠")] {
            let e = eliminate(&atom(p.clone(), sign), 0).unwrap();
            for (i, j, l) in (0..125).map(|m| (m / 25 - 2, m / 5 % 5 - 2, m % 5 - 2)) {
                let r = |k: i64| Rat::from(Int::from(k));
                let got = e.put(1, &r(i)).unwrap().put(2, &r(j)).unwrap().put(3, &r(l)).unwrap();
                let d = j * j - 4 * i * l;
                let want = match sign {
                    Sign::Eq => if i != 0 { d >= 0 } else { j != 0 || l == 0 },
                    Sign::Lt => i < 0 || (i == 0 && (j != 0 || l < 0)) || (i > 0 && d > 0),
                    Sign::Le => i < 0 || (i == 0 && (j != 0 || l <= 0)) || (i > 0 && d >= 0),
                    Sign::Ne => i != 0 || j != 0 || l != 0,
                };
                assert_eq!(got, if want { Cond::True } else { Cond::False }, "{i}x²+{j}x+{l} {name} 0");
            }
        }
    }

    /// 根のすぐ右を見る: a < x < b となる x があるのは a < b のとき。a ≤ x ≤ b なら a ≤ b
    #[test]
    fn open_and_closed_ends_differ() {
        let (x, a, b) = (v(0), v(1), v(2));
        let open = eliminate(&and(vec![lt(&a, &x), lt(&x, &b)]), 0).unwrap();
        let closed = eliminate(&and(vec![atom(a.sub(&x).unwrap(), Sign::Le), atom(x.sub(&b).unwrap(), Sign::Le)]), 0).unwrap();
        for (i, j) in [(0, 0), (0, 1), (1, 0)] {
            let at = |c: &Cond| c.put(1, &Rat::from(Int::from(i))).unwrap().put(2, &Rat::from(Int::from(j))).unwrap() == Cond::True;
            assert_eq!(at(&open), i < j);
            assert_eq!(at(&closed), i <= j);
        }
    }

    /// 重なった因子のある積の符号: x²⁴ y³ (x − 1) □ 0 を、数を入れた値と比べる
    #[test]
    fn a_product_reads_repeated_factors_once() {
        let (x, y) = (v(0), v(1));
        let mut f = vec![x.clone(); 24];
        f.extend([y.clone(), y.clone(), y.clone(), x.sub(&c(1)).unwrap()]);
        for (s, ok) in [(Sign::Lt, [true, false, false]), (Sign::Le, [true, true, false]), (Sign::Eq, [false, true, false]), (Sign::Ne, [true, false, true])] {
            let got = product(&f, s).unwrap();
            assert!(got.size() < 20, "{}", got.size());
            for (i, j) in (0..25).map(|k| (k / 5 - 2, k % 5 - 2)) {
                let sign = if i == 0 { 0 } else { ((j as i64).signum() * (i as i64 - 1).signum()) as i32 };
                let at = got.put(0, &Rat::from(Int::from(i))).unwrap().put(1, &Rat::from(Int::from(j))).unwrap();
                assert_eq!(at == Cond::True, ok[(sign + 1) as usize], "x = {i}, y = {j}, {s:?}");
            }
        }
    }

    /// 1 次の不等式の消去が、数を入れて 1 変数で解いた答えと同じか（係数の符号が文字によるもの）
    #[test]
    fn linear_ends_meet_exactly_when_a_number_fits() {
        let (x, a, b) = (v(0), v(1), v(2));
        let line = |p: &MPoly, q: &MPoly, s: Sign| atom(p.mul(&x).unwrap().add(q).unwrap(), s);
        // a x + b □ 0 ∧ (b x − 1 □ 0 ∨ −x + a □ 0) ∧ x − 2 □ 0
        for (s, t) in [(Sign::Lt, Sign::Lt), (Sign::Lt, Sign::Le), (Sign::Le, Sign::Lt), (Sign::Le, Sign::Le), (Sign::Le, Sign::Eq), (Sign::Ne, Sign::Le), (Sign::Eq, Sign::Ne)] {
            let phi = and(vec![line(&a, &b, s), or(vec![line(&b, &c(-1), t), line(&c(-1), &a, t)]), line(&c(1), &c(-2), s)]);
            let got = ends_meet(&phi, 0).unwrap().expect("1 次だけなので消せる");
            for (i, j) in (0..121).map(|k| (k / 11 - 5, k % 11 - 5)) {
                let put = |c: &Cond| c.put(1, &Rat::from(Int::from(i))).unwrap().put(2, &Rat::from(Int::from(j))).unwrap();
                let want = match put(&phi) {
                    Cond::True => true,
                    Cond::False => false,
                    c => solve_line(&c, 0).unwrap().is_some(),
                };
                assert_eq!(put(&got), if want { Cond::True } else { Cond::False }, "a = {i}, b = {j}, {s:?} {t:?}");
            }
        }
    }

    /// x³ = y³ ∧ x ≠ y を満たす組は無い（差で割って次数を下げる）
    #[test]
    fn a_common_factor_lowers_the_degree() {
        let (x, y) = (v(0), v(1));
        let cube = |p: &MPoly| p.pow(3).unwrap();
        let f = and(vec![eq(&cube(&x), &cube(&y)), eq(&x, &y).not()]);
        let g = eliminate(&f, 0).unwrap();
        assert_eq!(eliminate(&g, 1).unwrap(), Cond::False);
        // x² = y² なら、ある
        let f = and(vec![eq(&x.pow(2).unwrap(), &y.pow(2).unwrap()), eq(&x, &y).not()]);
        assert_eq!(eliminate(&eliminate(&f, 0).unwrap(), 1).unwrap(), Cond::True);
    }

    #[test]
    fn one_variable_conditions_of_any_degree() {
        let x = v(0);
        let p = x.pow(5).unwrap().sub(&x).unwrap().sub(&c(1)).unwrap();
        // x⁵ − x − 1 = 0 の実根は 1 つ（1.1673…）
        let Some(Sample::Near(r)) = solve_line(&atom(p.clone(), Sign::Eq), 0).unwrap() else { panic!() };
        assert!((r - 1.1673039782614187).abs() < 1e-12);
        // その根では x² > 2 でない
        assert_eq!(solve_line(&and(vec![atom(p, Sign::Eq), lt(&c(2), &x.pow(2).unwrap())]), 0).unwrap(), None);
        // x² < 2 ∧ x > 1 の見本は、書きやすい数
        let s = solve_line(&and(vec![lt(&x.pow(2).unwrap(), &c(2)), lt(&c(1), &x)]), 0).unwrap();
        assert!(matches!(s, Some(Sample::Exact(ref v)) if *v > Rat::ONE && v.clone() * v < Rat::from(Int::from(2))), "{s:?}");
        assert_eq!(solve_line(&atom(x.pow(2).unwrap().add(&x).unwrap().add(&c(1)).unwrap(), Sign::Le), 0).unwrap(), None);
    }
}
