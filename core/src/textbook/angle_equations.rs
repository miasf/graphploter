//! 角の条件の下の三角関数の等式: $A+B+C=\pi$ の下の $\tan A+\tan B+\tan C=\tan A\tan B\tan C$、
//! $\sin\theta+\cos\theta=\frac12$ の下の $\sin\theta\cos\theta=-\frac38$。$A+B+C=\pi\Rightarrow\sin(A+B)=\sin C$ の形も読む。
//!
//! 1. 三角関数の中だけに出る文字を角とし、角だけの 1 次の等式（$A+B+C=\pi$）で文字を減らす
//! 2. 加法定理で開き、残った角ごとに $s=\sin,\ c=\cos$（半角があれば半角の）と $s^2+c^2=1$ を置く。$\sqrt3$ などは $w^2=3$
//! 3. あとは [`super::given_equations`] と同じ（等式から文字を消して、いつも成り立つか・決して成り立たないかを見る）
//!
//! 座標 $x$ は、決めていない文字のある行でだけ角と読む（$\cos\alpha=\frac35,\ \sin\alpha=\frac45$ の下の $3\sin x+4\cos x=5\sin(x+\alpha)$）。
//! 主張に無い $x$ のある条件の行 $a\sin x+b\cos x=r\sin(x+\alpha)$ は、どの $x$ でもの等式として、$\sin x,\cos x$ の係数を比べる。
//! 範囲の条件 $0<\theta<\pi$ のある行は [`super::angle_ranges`]
//!
//! 条件が角の 1 次の等式だけのときは、$\tan$ の半角が有理数の点で反例を厳密に探す。条件を満たす値によって変わるときは、そう答える

use fieldnum::trees::CollectTree as _;
use std::cell::RefCell;
use std::collections::BTreeMap;

use super::given_equations::{apart, applied, letter};
use super::{Read, Sheet};
use crate::derivatives::{answer, Answer};
use crate::exact::num::{rat_of_literal, Rat};
use crate::functions::Func;
use crate::parser::{parse, BinOp, Constant, Expr};
use crate::textbook::chance::poly::{read as fraction, Frac, Poly};
use crate::views::set_of_sets::{bare, matching, split};

const TRIG: [Func; 6] = [Func::Sin, Func::Cos, Func::Tan, Func::Cot, Func::Sec, Func::Csc];

fn rat(n: i64) -> Rat {
    Rat::from(n)
}

/// 角の 1 次式 $\sum c_i\theta_i+q\pi+r$
#[derive(Clone, Default)]
pub(super) struct Turn {
    pub letters: BTreeMap<String, Rat>,
    pub pi: Rat,
    pub plain: Rat,
}

impl Turn {
    pub(super) fn plus(&self, o: &Turn, by: &Rat) -> Turn {
        let mut out = self.clone();
        for (n, c) in &o.letters {
            let sum = out.letters.remove(n).unwrap_or(Rat::ZERO) + c.clone() * by.clone();
            if sum != Rat::ZERO {
                out.letters.insert(n.clone(), sum);
            }
        }
        out.pi = out.pi + o.pi.clone() * by.clone();
        out.plain = out.plain + o.plain.clone() * by.clone();
        out
    }

    pub(super) fn of(e: &Expr) -> Option<Turn> {
        let number = |t: &Turn| (t.letters.is_empty() && t.pi == Rat::ZERO).then(|| t.plain.clone());
        let none = Turn::default();
        Some(match e {
            Expr::Num(v) => Turn { plain: rat_of_literal(*v)?, ..none },
            Expr::Const(Constant::Pi) => Turn { pi: Rat::ONE, ..none },
            Expr::Var(n) => Turn { letters: BTreeMap::from([(n.clone(), Rat::ONE)]), ..none },
            Expr::Neg(a) => none.plus(&Turn::of(a)?, &rat(-1)),
            Expr::Bin(BinOp::Add, a, b) => Turn::of(a)?.plus(&Turn::of(b)?, &Rat::ONE),
            Expr::Bin(BinOp::Sub, a, b) => Turn::of(a)?.plus(&Turn::of(b)?, &rat(-1)),
            Expr::Bin(BinOp::Mul, a, b) => {
                let (a, b) = (Turn::of(a)?, Turn::of(b)?);
                match (number(&a), number(&b)) {
                    (Some(k), _) => none.plus(&b, &k),
                    (_, Some(k)) => none.plus(&a, &k),
                    _ => return None,
                }
            }
            Expr::Bin(BinOp::Div, a, b) => none.plus(&Turn::of(a)?, &(Rat::ONE / number(&Turn::of(b)?).filter(|k| *k != Rat::ZERO)?)),
            _ => return None,
        })
    }

    /// 角の等式で文字を消す
    fn put(&self, with: &[(String, Turn)]) -> Turn {
        with.iter().fold(self.clone(), |t, (n, by)| match t.letters.get(n).cloned() {
            Some(c) => {
                let mut rest = t.clone();
                rest.letters.remove(n);
                rest.plus(by, &c)
            }
            None => t,
        })
    }
}

/// 両辺の式
type Sides = (Expr, Expr);

/// `a=b`（`a=b=c` は 2 つの等式）
fn equations(row: &str, sheet: &Sheet) -> Option<Vec<Sides>> {
    if row.contains(['@', ';', ',', '∀', '∃', '⦃', '⟦', '[', '∈', '<', '>', '≤', '≥', '≠', '∣', '⇒', '⇔', '∧', '∨', '\'', '|']) || !row.contains('=') || applied(row) {
        return None;
    }
    let sides: Vec<Expr> = split(row, |c| c == '=').iter().map(|s| parse(s).ok()).collect::<Option<_>>()?;
    let mut names = Vec::new();
    sides.iter().for_each(|e| e.collect_vars(&mut names));
    let fine = |n: &String| (letter(n) || coordinate(n) || n.len() == 1 && n.starts_with(|c: char| c.is_ascii_uppercase() && !matches!(c, 'E' | 'I' | 'J'))) && !sheet.params.contains_key(n) && !crate::expand::is_defined(n);
    (sides.len() > 1 && !names.is_empty() && names.iter().all(fine)).then(|| sides.windows(2).map(|w| (w[0].clone(), w[1].clone())).collect())
}

fn coordinate(n: &str) -> bool {
    matches!(n, "x" | "y" | "z")
}

fn names(e: &[Sides]) -> Vec<String> {
    let mut out = Vec::new();
    e.iter().for_each(|(l, r)| {
        l.collect_vars(&mut out);
        r.collect_vars(&mut out);
    });
    out.sort();
    out.dedup();
    out
}

/// 三角関数の中の文字と、外の文字
fn places(e: &Expr) -> (Vec<String>, Vec<String>) {
    let within = RefCell::new(Vec::new());
    let rest = e.rewrite(&|x| match x {
        Expr::Call(g, v) if TRIG.contains(g) && v.len() == 1 => {
            v[0].collect_vars(&mut within.borrow_mut());
            Some(Expr::Num(0.0))
        }
        _ => None,
    });
    let mut out = Vec::new();
    rest.collect_vars(&mut out);
    (within.into_inner(), out)
}

/// 角の式を多項式に直す表
struct Table {
    solved: Vec<(String, Turn)>,
    /// 文字ごとの、単位にする角の分母（$\frac A2$ があれば 2）
    unit: BTreeMap<String, i64>,
    /// 平方根を置いた文字 `#r3`
    roots: RefCell<Vec<i64>>,
    /// 文字の式の平方根 `#q0` の中身
    squares: RefCell<Vec<Poly>>,
    values: RefCell<Vec<Frac>>,
}

impl Table {
    fn root(&self, n: i64) -> Poly {
        let mut all = self.roots.borrow_mut();
        if !all.contains(&n) {
            all.push(n);
        }
        Poly::var(&format!("#r{n}"))
    }

    /// $(\cos t,\sin t)$
    fn circle(&self, t: &Turn) -> Option<(Poly, Poly)> {
        let times = |(a, b): &(Poly, Poly), (c, d): &(Poly, Poly)| Some((a.mul(c)?.sub(&b.mul(d)?), b.mul(c)?.add(&a.mul(d)?)));
        if t.plain != Rat::ZERO {
            return None;
        }
        // π の部分は 15° の倍数のうち、根号 1 つで書ける所
        let twelfth = t.pi.clone() * rat(12);
        let k: i64 = crate::exact::num::as_int(&twelfth)?.try_into().ok()?;
        let k = k.rem_euclid(24);
        let num = |n: i64| Poly::num(rat(n));
        let half = |p: Poly| p.scale(&(Rat::ONE / rat(2)));
        let first = match k % 6 {
            0 => (num(1), num(0)),
            2 => (half(self.root(3)), half(num(1))),
            3 => (half(self.root(2)), half(self.root(2))),
            4 => (half(num(1)), half(self.root(3))),
            _ => return None,
        };
        let mut at = (0..k / 6).try_fold(first, |p, _| times(&p, &(num(0), num(1))))?;
        for (n, c) in &t.letters {
            let turns: i64 = crate::exact::num::as_int(&(c.clone() * rat(*self.unit.get(n)?)))?.try_into().ok()?;
            let sine = Poly::var(&format!("#s{n}"));
            let one = (Poly::var(&format!("#c{n}")), if turns < 0 { num(0).sub(&sine) } else { sine });
            if turns.abs() > 8 {
                return None;
            }
            at = (0..turns.abs()).try_fold(at, |p, _| times(&p, &one))?;
        }
        Some(at)
    }

    fn frac(&self, e: &Expr) -> Option<Frac> {
        let keep = |f: Frac| {
            let mut all = self.values.borrow_mut();
            all.push(f);
            Some(Expr::Var(format!("#v{}", all.len() - 1)))
        };
        let plain = e.rewrite(&|x| match x {
            Expr::Call(g, v) if TRIG.contains(g) && v.len() == 1 => {
                let (c, s) = self.circle(&Turn::of(&v[0])?.put(&self.solved))?;
                let (c, s, one) = (Frac::of(c), Frac::of(s), Frac::of(Poly::num(Rat::ONE)));
                keep(match g {
                    Func::Sin => s,
                    Func::Cos => c,
                    Func::Tan => s.div(&c)?,
                    Func::Cot => c.div(&s)?,
                    Func::Sec => one.div(&c)?,
                    _ => one.div(&s)?,
                })
            }
            Expr::Call(Func::Sqrt, v) => match v.as_slice() {
                [Expr::Num(n)] if *n > 1.0 && n.fract() == 0.0 && *n < 1e6 && n.sqrt().fract() != 0.0 => keep(Frac::of(self.root(*n as i64))),
                // √(a²+b²)
                [inner] => {
                    let f = fraction(inner, &|n| (!n.starts_with('#')).then(|| Frac::of(Poly::var(n)))).filter(|f| !f.0.letters().is_empty())?;
                    let by = f.1.eval(&|_| None).filter(|_| f.1.letters().is_empty())?;
                    let p = f.0.scale(&(Rat::ONE / by));
                    let mut all = self.squares.borrow_mut();
                    let k = all.iter().position(|q| *q == p).unwrap_or_else(|| {
                        all.push(p);
                        all.len() - 1
                    });
                    drop(all);
                    keep(Frac::of(Poly::var(&format!("#q{k}"))))
                }
                _ => None,
            },
            _ => None,
        });
        let values = self.values.borrow();
        fraction(&plain, &|n| match n.strip_prefix("#v") {
            Some(k) => values.get(k.parse::<usize>().ok()?).cloned(),
            None => Some(Frac::of(Poly::var(n))),
        })
    }
}

pub(crate) fn read(line: &str, sheet: &Sheet, _: &mut Vec<String>) -> Read {
    Ok(told(line.trim(), sheet))
}

fn told(t: &str, sheet: &Sheet) -> Option<String> {
    let trig = |s: &str| ["sin", "cos", "tan", "cot", "sec", "csc"].iter().any(|w| s.contains(w));
    let end = sheet.lines.iter().position(|l| l.trim() == t).unwrap_or(sheet.lines.len());
    if !trig(t) && !sheet.lines[..end].iter().any(|l| trig(l)) {
        return None;
    }
    // ∀ の頭（範囲が実数の全体でなければ、偽は言わない）
    let (mut body, mut ranged) = (t, false);
    while let Some(rest) = body.strip_prefix("@forall").filter(|r| r.starts_with('(')) {
        let close = matching(rest)?;
        ranged |= rest[..close].contains('∈') && !rest[..close].ends_with("∈ℝ");
        // 対応しない括弧 (…⦄ では、次の文字の境目とは限らない
        body = rest.get(close + 1..)?.trim_start();
    }
    let body = bare(body);
    let arrow = split(body, |c| c == '⇒');
    let (written, own) = match arrow.as_slice() {
        [p, q] => (split(bare(p), |c| c == '∧' || c == ',').into_iter().map(|s| bare(s).to_string()).collect::<Vec<_>>(), bare(q)),
        [q] if body.len() == t.len() => (Vec::new(), *q),
        _ => return None,
    };
    let implied = !written.is_empty();
    let own = equations(own, sheet)?;
    let [(left, right)] = own.as_slice() else { return None };
    // 正弦定理の行を並べた $c=2R\sin C$ の c は、この行で初めて出る文字（決める行）
    if let (false, Expr::Var(n)) = (implied, left) {
        if !coordinate(n) && !right.uses_var(n) && !sheet.lines[..end].iter().any(|l| crate::generic::uses(l, n)) {
            return None;
        }
    }
    // 座標だけの行は、図の行
    let own_names = names(&own);
    if own_names.iter().all(|n| coordinate(n)) || [left, right].iter().any(|e| places(e).1.iter().any(|n| coordinate(n))) {
        return None;
    }
    let bounds = |s: &str| s.contains(['<', '>', '≤', '≥', '∈']) && !s.contains('@');
    let conditions: Vec<String> = if implied { written.clone() } else { sheet.lines[..end].iter().map(|l| l.trim().to_string()).collect() };
    let conditions: Vec<&String> = conditions.iter().filter(|s| bounds(s)).collect();
    let written: Vec<&String> = written.iter().filter(|s| !bounds(s)).collect();
    let usable = |s: &Vec<Sides>| names(s).iter().any(|n| !coordinate(n)) && !s.iter().any(|(l, r)| [l, r].iter().any(|e| places(e).1.iter().any(|n| coordinate(n))));
    let source: Vec<Vec<Sides>> = if implied { written.iter().map(|w| equations(w, sheet)).collect::<Option<_>>()? } else { sheet.lines[..end].iter().filter_map(|l| equations(l.trim(), sheet)).filter(usable).collect() };
    // 文字でつながる行
    let mut letters = names(&own);
    let mut used = vec![implied; source.len()];
    while let Some(k) = (0..source.len()).find(|&k| !used[k] && names(&source[k]).iter().any(|n| letters.contains(n))) {
        used[k] = true;
        letters.extend(names(&source[k]));
    }
    source.iter().for_each(|s| letters.extend(if implied { names(s) } else { Vec::new() }));
    letters.sort();
    letters.dedup();
    let rows = used.iter().filter(|u| **u).count();
    let given: Vec<&Sides> = source.iter().zip(&used).filter(|(_, u)| **u).flat_map(|(s, _)| s).collect();
    // 名前を決めただけの行 a=… は、右辺に開く道で読む
    if given.is_empty() || !implied && given.iter().all(|(l, r)| matches!(l, Expr::Var(_)) && places(l).0.is_empty() && places(r).0.is_empty()) {
        return None;
    }
    // 三角関数の中の文字が角。外にも出るなら読まない（角だけの 1 次の等式を除く）
    let all: Vec<&Expr> = given.iter().flat_map(|(l, r)| [l, r]).chain([left, right]).collect();
    let angles: Vec<String> = all.iter().flat_map(|e| places(e).0).collect();
    if angles.is_empty() {
        return None;
    }
    let (mut solved, mut rest): (Vec<(String, Turn)>, Vec<&Sides>) = (Vec::new(), Vec::new());
    for s in &given {
        let (l, r) = s;
        let outside = [places(l).1, places(r).1].concat();
        if !outside.iter().any(|n| angles.contains(n)) {
            rest.push(s);
            continue;
        }
        let d = Turn::of(l)?.plus(&Turn::of(r)?, &rat(-1)).put(&solved);
        if d.plain != Rat::ZERO || !d.letters.keys().all(|n| angles.contains(n)) {
            return None;
        }
        // 係数 ±1 の、後ろの文字から
        let (n, c) = d.letters.iter().rev().find(|(_, c)| **c == Rat::ONE || **c == rat(-1)).or_else(|| d.letters.iter().next_back())?;
        let mut others = d.clone();
        others.letters.remove(n);
        let one = (n.clone(), Turn::default().plus(&others, &(rat(-1) / c.clone())));
        solved.iter_mut().for_each(|(_, t)| *t = t.put(std::slice::from_ref(&one)));
        solved.push(one);
    }
    if [places(left).1, places(right).1].concat().iter().any(|n| angles.contains(n)) {
        return None;
    }
    // 単位の角
    let unit = RefCell::new(BTreeMap::<String, i64>::new());
    for e in &all {
        let bad = std::cell::Cell::new(false);
        let _ = e.rewrite(&|x| match x {
            Expr::Call(g, v) if TRIG.contains(g) && v.len() == 1 => {
                let Some(t) = Turn::of(&v[0]) else {
                    bad.set(true);
                    return None;
                };
                for (n, c) in t.put(&solved).letters {
                    let d: i64 = crate::exact::num::as_int(&Rat::from(crate::exact::num::Int::from(c.denominator().clone()))).and_then(|d| d.try_into().ok()).unwrap_or(99);
                    let mut all = unit.borrow_mut();
                    let u = all.entry(n).or_insert(1);
                    let (mut a, mut b) = (*u, d);
                    while b != 0 {
                        (a, b) = (b, a % b);
                    }
                    *u = *u / a * d;
                }
                None
            }
            _ => None,
        });
        if bad.get() {
            return None;
        }
    }
    let table = Table { solved, unit: unit.into_inner(), roots: RefCell::new(Vec::new()), squares: RefCell::new(Vec::new()), values: RefCell::new(Vec::new()) };
    let difference = |(l, r): &Sides| {
        let d = table.frac(l)?.sub(&table.frac(r)?)?;
        Some(Frac(folded(&d.0)?, d.1))
    };
    let mut own = difference(&own[0])?;
    // 主張に無い座標のある条件は、どの x でもの等式
    let each = |s: &&Sides| -> Option<Vec<Frac>> {
        let d = difference(s)?;
        let free: Vec<String> = names(std::slice::from_ref(*s)).into_iter().filter(|n| coordinate(n) && !own_names.contains(n)).collect();
        if free.is_empty() {
            return Some(vec![d]);
        }
        let inside = |n: &str| free.iter().any(|x| n == format!("#s{x}") || n == format!("#c{x}"));
        if d.1.letters().iter().any(|n| inside(n)) {
            return None;
        }
        let mut parts: BTreeMap<Vec<(String, u32)>, Poly> = BTreeMap::new();
        for (k, c) in &d.0 .0 {
            let (turning, still): (Vec<_>, Vec<_>) = k.iter().map(|(n, e)| (n.clone(), *e)).partition(|(n, _)| inside(n));
            let one = Poly(BTreeMap::from([(still.into_iter().collect(), c.clone())]));
            let p = parts.entry(turning).or_insert_with(|| Poly::num(Rat::ZERO));
            *p = p.add(&one);
        }
        // $\cos x+\cos y=c$ の cos x の係数は 1: どの x でもは成り立たない、図の式（恒等式と読むと 1=0 で、何でも真になる）
        if parts.values().any(|p| !p.is_zero() && p.letters().iter().all(|n| n.starts_with("#r"))) {
            return None;
        }
        Some(parts.into_values().map(Frac::of).collect())
    };
    let mut given: Vec<Frac> = rest.iter().map(each).collect::<Option<Vec<_>>>()?.into_iter().flatten().filter(|f| !f.0.is_zero()).collect();
    let one = Poly::num(Rat::ONE);
    let circles: Vec<Poly> = table.unit.keys().map(|n| {
        let (s, c) = (Poly::var(&format!("#s{n}")), Poly::var(&format!("#c{n}")));
        Some(s.mul(&s)?.add(&c.mul(&c)?).sub(&one))
    }).collect::<Option<_>>()?;
    let mut roots: Vec<Poly> = table.roots.borrow().iter().map(|n| Some(Poly::var(&format!("#r{n}")).mul(&Poly::var(&format!("#r{n}")))?.sub(&Poly::num(rat(*n))))).collect::<Option<_>>()?;
    for (k, p) in table.squares.borrow().iter().enumerate() {
        let q = Poly::var(&format!("#q{k}"));
        roots.push(q.mul(&q)?.sub(p));
    }
    // 辺の文字 a（1 次で入る）は、正弦定理 $\frac a{\sin A}=\frac b{\sin B}$ などで先に消す。割る数は、分母が 0 でないことから 0 でないと分かるものだけ
    let mut gone: Vec<(String, Frac)> = Vec::new();
    while let Some((k, n, by)) = [true, false].iter().find_map(|plain| given.iter().enumerate().find_map(|(k, f)| {
        let nonzero = |c: &Poly| {
            let mut ps: Vec<Poly> = circles.iter().chain(&roots).cloned().collect();
            ps.push(f.1.mul(&Poly::var("#u"))?.sub(&one));
            ps.push(c.clone());
            let mut names: Vec<String> = ps.iter().flat_map(|p| p.letters()).collect();
            names.sort();
            names.dedup();
            if names.len() <= 8 { apart::<8>(&ps, &names) } else { None }
        };
        f.0.letters().into_iter().filter(|n| !n.starts_with('#')).find_map(|n| {
            let (c, rest) = linear(&f.0, &n)?;
            (if *plain { c.letters().is_empty() } else { nonzero(&c) == Some(true) }).then_some(())?;
            Some((k, n, Frac(Poly::num(Rat::ZERO).sub(&rest), c)))
        })
    })) {
        // 消した後に、分母が 0 でない条件だけの行は残らない
        let put = |f: &Frac| {
            let f = instead(&f.0, &n, &by)?.div(&instead(&f.1, &n, &by)?)?;
            Some(Frac(folded(&f.0)?, f.1))
        };
        own = put(&own)?;
        given.remove(k);
        given = given.iter().map(put).collect::<Option<Vec<_>>>()?.into_iter().filter(|f| !f.0.is_zero()).collect();
        gone.push((n, by));
    }
    let decide = |given: &[Frac]| -> Option<(bool, Option<bool>)> {
        let mut ps: Vec<Poly> = circles.iter().chain(&roots).cloned().chain(given.iter().map(|f| f.0.clone())).collect();
        let mut dens: BTreeMap<String, Poly> = BTreeMap::new();
        for f in given.iter().chain([&own]) {
            if !f.1.letters().is_empty() {
                dens.insert(format!("{:?}", f.1), f.1.clone());
            }
        }
        for (k, d) in dens.values().enumerate() {
            ps.push(d.mul(&Poly::var(&format!("#u{k}")))?.sub(&one));
        }
        let t = own.0.mul(&Poly::var("#t"))?.sub(&one);
        let mut names: Vec<String> = ps.iter().chain([&t, &own.0]).flat_map(|p| p.letters()).collect();
        names.sort();
        names.dedup();
        let with = |p: Poly| ps.iter().cloned().chain([p]).collect::<Vec<_>>();
        let empty = |ps: Vec<Poly>| if names.len() <= 8 { apart::<8>(&ps, &names) } else if names.len() <= 12 { apart::<12>(&ps, &names) } else { None };
        // 恒等式なら、差はもう 0
        let forced = own.0.is_zero() || empty(with(t.clone()))?;
        Some((forced, if own.0.is_zero() { Some(false) } else if !forced && given.is_empty() { None } else { empty(with(own.0.clone())) }))
    };
    // 条件が無くても正しい等式は、今までの道で
    if table.solved.is_empty() && gone.is_empty() && decide(&[]).is_some_and(|d| d.0) {
        return None;
    }
    // 条件の文字を全部消せたら、先に反例を探す
    let both = !names(&[(left.clone(), Expr::Num(0.0))]).is_empty() && !names(&[(right.clone(), Expr::Num(0.0))]).is_empty();
    let unread = conditions.iter().any(|c| crate::generic::Scan::new(c).is_some_and(|s| s.names().iter().any(|n| letters.contains(n))));
    let false_at = if !ranged && !unread && both && given.is_empty() { wrong(&own, &table, &letters, &gone) } else { None };
    if let Some(at) = false_at {
        return Some(answer(Answer { kind: format!("成り立たない（偽）。反例: {at}"), latex: String::new() }));
    }
    let (forced, mut never) = decide(&given)?;
    // 主張の中の x は、どの値でも: sin x・cos x の係数が同時に 0 になることが無ければ、偽
    let turning: Vec<&String> = own_names.iter().filter(|n| coordinate(n)).collect();
    if !forced && !turning.is_empty() {
        let inside = |n: &str| turning.iter().any(|x| n == format!("#s{x}") || n == format!("#c{x}"));
        if own.1.letters().iter().any(|n| inside(n)) {
            return None;
        }
        let mut parts: BTreeMap<Vec<(String, u32)>, Poly> = BTreeMap::new();
        for (k, c) in &own.0 .0 {
            let (moving, still): (Vec<_>, Vec<_>) = k.iter().map(|(n, e)| (n.clone(), *e)).partition(|(n, _)| inside(n));
            let p = parts.entry(moving).or_insert_with(|| Poly::num(Rat::ZERO));
            *p = p.add(&Poly(BTreeMap::from([(still.into_iter().collect(), c.clone())])));
        }
        let mut ps: Vec<Poly> = parts.into_values().chain(given.iter().map(|f| f.0.clone())).chain(roots.iter().cloned()).collect();
        ps.extend(circles.iter().filter(|p| !p.letters().iter().any(|n| inside(n))).cloned());
        for (k, d) in given.iter().chain([&own]).map(|f| &f.1).filter(|d| !d.letters().is_empty()).enumerate() {
            ps.push(d.mul(&Poly::var(&format!("#u{k}")))?.sub(&one));
        }
        let mut names: Vec<String> = ps.iter().flat_map(|p| p.letters()).collect();
        names.sort();
        names.dedup();
        never = Some(if names.len() <= 8 { apart::<8>(&ps, &names)? } else if names.len() <= 12 { apart::<12>(&ps, &names)? } else { return None });
    }
    let count_all = conditions.len() + rows;
    let within = || {
        if forced || !table.solved.is_empty() || !gone.is_empty() {
            return None;
        }
        let limits: Vec<(String, super::angle_ranges::Limit)> = conditions.iter().filter_map(|row| table.unit.keys().find_map(|n| {
            use super::angle_ranges::{between, Limit};
            let found = between(row, n, sheet).or_else(|| {
                let text = row.replace("<=", "≤").replace(">=", "≥");
                let sides = split(&text, |c| "<>≤≥".contains(c));
                let [a, b] = sides.as_slice() else { return None };
                let (a, b) = (parse(a).ok()?, parse(b).ok()?);
                let mut v = names(&[(a.clone(), b.clone())]);
                (v.len() == 1 && v.remove(0) == *n).then_some(())?;
                Some(Limit::Sign(table.frac(&a)?.sub(&table.frac(&b)?)?, text.contains(['>', '≥']), text.contains(['≤', '≥'])))
            })?;
            Some((n.clone(), found))
        })).collect();
        super::angle_ranges::settle(&own, &given, &circles, &roots, &table.unit, &limits)
    };
    if let Some(t) = within().filter(|_| !never.unwrap_or(false)) {
        use super::coefficients::Truth;
        let list = letters.iter().map(|n| crate::expand::screen_name(n)).collect::<Vec<_>>().join("、");
        let all = if implied { "条件".to_string() } else { format!("上の {count_all} つの条件") };
        let kind = match t {
            Truth::True => format!("成り立つ（真）。{all}を満たす、どの {list} でも（sin と cos の連立方程式を解き、範囲に入る値だけを調べました）"),
            Truth::False => format!("成り立たない（偽）。{all}を満たす {list} では、決して成り立ちません（sin と cos の連立方程式を解き、範囲に入る値だけを調べました）"),
            Truth::Depends => format!("{all}だけからは決まりません（満たす値によって変わります）"),
            Truth::Clash => format!("{all}を同時に満たす {list} の値がありません"),
        };
        return Some(answer(Answer { kind, latex: String::new() }));
    }
    let count = if implied { "条件の等式".to_string() } else if rows == 1 { "上の行の等式".to_string() } else { format!("上の {rows} つの等式") };
    let list = letters.iter().map(|n| crate::expand::screen_name(n)).collect::<Vec<_>>().join("、");
    // 片側が数なら、条件を満たす値では決して成り立たないか
    let never = match never {
        Some(v) => v,
        None => constant(&own, &circles, &roots)?,
    };
    let kind = match (forced, never) {
        (true, true) => format!("{count}を同時に満たす {list} の値がありません"),
        (true, false) => format!("成り立つ（真）。{count}を満たし、両辺が決まるどの {list} でも（加法定理で開き、等式から文字を消して確かめました）"),
        _ if ranged => return None,
        (false, true) => format!("成り立たない（偽）。{count}を満たす {list} では、決して成り立ちません"),
        (false, false) if implied || letters.iter().any(|n| coordinate(n)) => return None,
        // 範囲の条件まで使うと決まるかもしれない
        (false, false) if conditions.iter().any(|row| table.unit.keys().any(|n| super::angle_ranges::between(row, n, sheet).is_some())) => "真か偽か、この方法では決められません（上の等式と範囲の条件を満たす角を、全部は求められませんでした）".to_string(),
        (false, false) => format!("{count}だけからは決まりません（満たす値によって変わります）"),
    };
    Some(answer(Answer { kind, latex: String::new() }))
}

/// 分母が 0 でなければ、差が 0 になることは無いか
fn constant(own: &Frac, circles: &[Poly], roots: &[Poly]) -> Option<bool> {
    let mut ps: Vec<Poly> = circles.iter().chain(roots).cloned().collect();
    if !own.1.letters().is_empty() {
        ps.push(own.1.mul(&Poly::var("#u"))?.sub(&Poly::num(Rat::ONE)));
    }
    ps.push(own.0.clone());
    let mut names: Vec<String> = ps.iter().flat_map(|p| p.letters()).collect();
    names.sort();
    names.dedup();
    if names.len() <= 8 { apart::<8>(&ps, &names) } else if names.len() <= 12 { apart::<12>(&ps, &names) } else { None }
}

/// $p=c\,n+r$（c・r は n を含まない）の (c, r)
fn linear(p: &Poly, n: &str) -> Option<(Poly, Poly)> {
    let (mut c, mut r) = (Poly::num(Rat::ZERO), Poly::num(Rat::ZERO));
    for (key, v) in &p.0 {
        let one = Poly(BTreeMap::from([(key.iter().filter(|(m, _)| *m != n).map(|(m, e)| (m.clone(), *e)).collect_tree(), v.clone())]));
        match key.iter().find(|(m, _)| *m == n).map_or(0, |(_, e)| *e) {
            0 => r = r.add(&one),
            1 => c = c.add(&one),
            _ => return None,
        }
    }
    (!c.is_zero()).then_some((c, r))
}

/// $s^2$ を $1-c^2$ に置き換えた形（同じ角の式なら、正しい等式の差は 0 になる）
fn folded(p: &Poly) -> Option<Poly> {
    let mut out = Poly::num(Rat::ZERO);
    for (key, v) in &p.0 {
        let mut one = Poly(BTreeMap::from([(key.iter().map(|(n, e)| (n.clone(), if n.starts_with("#s") { e % 2 } else { *e })).filter(|(_, e)| *e > 0).collect_tree(), v.clone())]));
        for (n, e) in key.iter().filter(|(n, e)| n.starts_with("#s") && **e > 1) {
            let c = Poly::var(&format!("#c{}", &n[2..]));
            let less = Poly::num(Rat::ONE).sub(&c.mul(&c)?);
            one = (0..e / 2).try_fold(one, |p, _| p.mul(&less))?;
        }
        out = out.add(&one);
    }
    Some(out)
}

/// 多項式の文字 n に、分数の式を入れる
fn instead(p: &Poly, n: &str, by: &Frac) -> Option<Frac> {
    let mut out = Frac::of(Poly::num(Rat::ZERO));
    for (key, v) in &p.0 {
        let one = Frac::of(Poly(BTreeMap::from([(key.iter().filter(|(m, _)| *m != n).map(|(m, e)| (m.clone(), *e)).collect_tree(), v.clone())])));
        let e = key.iter().find(|(m, _)| *m == n).map_or(0, |(_, e)| *e);
        let e = u32::try_from(e).ok()?;
        out = out.add(&if e == 0 { one } else { one.mul(&by.pow(e)?)? })?;
    }
    Some(out)
}

/// 角の等式だけを条件にした反例。$\tan$ の半角が有理数の点なら、$\sin,\cos$ も有理数なので、差が 0 でないことは厳密
fn wrong(own: &Frac, table: &Table, letters: &[String], gone: &[(String, Frac)]) -> Option<String> {
    if !table.roots.borrow().is_empty() {
        return None;
    }
    let halves = [(1, 3), (2, 5), (3, 4), (1, 5), (4, 5)];
    let free: Vec<&String> = table.unit.keys().collect();
    let mut others: Vec<String> = gone.iter().flat_map(|g| g.1.letters()).chain(own.letters()).filter(|n| !n.starts_with('#') && gone.iter().all(|g| g.0 != *n)).collect();
    others.sort();
    others.dedup();
    let total = halves.len().checked_pow(free.len() as u32).filter(|n| *n <= 625)?;
    for positive in [true, false] {
        for k in 0..total {
            let half = |n: &str| {
                let at = free.iter().position(|m| *m == n)?;
                let (p, q) = halves[(k / halves.len().pow(at as u32) + at) % halves.len()];
                Some((rat(p) / rat(q), p as f64 / q as f64))
            };
            let value = |n: &str| match n.strip_prefix("#s").or_else(|| n.strip_prefix("#c")) {
                Some(m) => {
                    let h = half(m)?.0;
                    let d = Rat::ONE + h.clone() * h.clone();
                    Some(if n.starts_with("#s") { rat(2) * h / d } else { (Rat::ONE - h.clone() * h) / d })
                }
                None => others.iter().position(|m| m == n).map(|k| rat(k as i64 + 2)),
            };
            if own.1.eval(&value)? == Rat::ZERO || own.0.eval(&value)? == Rat::ZERO {
                continue;
            }
            // 消した文字の値（後で消した文字から）
            let mut found: BTreeMap<&str, Rat> = BTreeMap::new();
            for (n, by) in gone.iter().rev() {
                let v = {
                    let all = |m: &str| found.get(m).cloned().or_else(|| value(m));
                    let (p, q) = (by.0.eval(&all)?, by.1.eval(&all)?);
                    if q == Rat::ZERO {
                        break;
                    }
                    p / q
                };
                found.insert(n, v);
            }
            if found.len() < gone.len() {
                continue;
            }
            // 角の値
            let angle = |n: &str| Some(2.0 * half(n)?.1.atan() * *table.unit.get(n)? as f64);
            let f = |r: &Rat| r.to_f64().value();
            let mut at = Vec::new();
            for n in letters {
                let v = match table.solved.iter().find(|(m, _)| m == n) {
                    Some((_, t)) => t.letters.iter().try_fold(f(&t.pi) * std::f64::consts::PI, |s, (m, c)| Some(s + f(c) * angle(m)?)),
                    None if found.contains_key(n.as_str()) => found.get(n.as_str()).map(&f),
                    None => angle(n).or_else(|| others.iter().position(|m| m == n).map(|k| k as f64 + 2.0)),
                };
                at.push((crate::expand::screen_name(n), v?));
            }
            if positive && at.iter().any(|(_, v)| *v <= 0.0) {
                continue;
            }
            return Some(at.iter().map(|(n, v)| format!("{n} = {}", crate::critical::num_text((v * 1e6).round() / 1e6))).collect::<Vec<_>>().join("、"));
        }
    }
    None
}
