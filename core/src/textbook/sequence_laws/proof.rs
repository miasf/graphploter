//! 条件の文から、結論を示す側。極限の四則・はさみうち・順序の保存・チェザロ平均・級数の判定（比較・比・根・交代）・上極限の劣加法性だけを使う。
//! 示せないものは false（偽とは言わない）。

use super::trial::{endless, holds_ends, linear, Given};
use super::{Atom, Word};
use crate::functions::Func;
use crate::parser::{BinOp, Expr, Rel};
use crate::textbook::chance::poly::{read as fraction, Frac, Poly};
use std::cell::RefCell;

/// たどる深さ
const DEEP: usize = 7;

/// 近づく先（文字の入った式か、±∞）
#[derive(Debug, Clone)]
enum To {
    Fin(Frac),
    Up,
    Down,
}

fn bin(op: BinOp, a: &Expr, b: &Expr) -> Expr {
    Expr::Bin(op, Box::new(a.clone()), Box::new(b.clone()))
}

fn num(v: i64) -> Frac {
    Frac::of(Poly::num(crate::exact::num::Rat::from(v)))
}

fn put(e: &Expr, n: &str, to: &Expr) -> Expr {
    e.substitute(&|v: &str| (v == n).then(|| to.clone()))
}

/// 番号をずらした式
fn shifted(e: &Expr, n: &str, c: i64) -> Expr {
    put(e, n, &bin(BinOp::Add, &Expr::Var(n.into()), &Expr::Num(c as f64)))
}

fn sequences_in(e: &Expr) -> bool {
    let hit = std::cell::Cell::new(false);
    e.rewrite(&|x| {
        hit.set(hit.get() || matches!(x, Expr::Index { .. }));
        None
    });
    hit.get()
}

/// 掛け算の因子（指数つき）に分ける。絶対値は中へ
fn factors(e: &Expr, power: i64, out: &mut Vec<(Expr, i64)>) {
    match e {
        Expr::Bin(BinOp::Mul, a, b) => {
            factors(a, power, out);
            factors(b, power, out);
        }
        Expr::Bin(BinOp::Div, a, b) => {
            factors(a, power, out);
            factors(b, -power, out);
        }
        Expr::Bin(BinOp::Pow, a, b) if matches!(**b, Expr::Num(v) if v.fract() == 0.0 && v.abs() < 20.0) => {
            if let Expr::Num(v) = **b {
                factors(a, power * v as i64, out);
            }
        }
        Expr::Neg(a) => {
            out.push((Expr::Num(-1.0), 1));
            factors(a, power, out);
        }
        Expr::Call(Func::Abs, v) => {
            let mut inner = Vec::new();
            factors(&v[0], power, &mut inner);
            out.extend(inner.into_iter().map(|(e, k)| (Expr::Call(Func::Abs, vec![e]), k)));
        }
        _ => out.push((e.clone(), power)),
    }
}

fn size_only(e: &Expr) -> Expr {
    if let Expr::Call(Func::Abs, v) = e { size_only(&v[0]) } else { e.clone() }
}

/// 和の部分（符号つき）
fn parts(e: &Expr, minus: bool, out: &mut Vec<(Expr, bool)>) {
    match e {
        Expr::Bin(BinOp::Add, a, b) => {
            parts(a, minus, out);
            parts(b, minus, out);
        }
        Expr::Bin(BinOp::Sub, a, b) => {
            parts(a, minus, out);
            parts(b, !minus, out);
        }
        Expr::Neg(a) => parts(a, !minus, out),
        _ => out.push((e.clone(), minus)),
    }
}

/// 式を、数列の項・絶対値などを 1 つの文字とみなした分数式に
pub(in crate::textbook) fn form(e: &Expr) -> Option<Frac> {
    let turned = opaque(e)?;
    fraction(&turned, &|n| Some(Frac::of(Poly::var(n))))
}

fn opaque(e: &Expr) -> Option<Expr> {
    Some(match e {
        Expr::Num(_) | Expr::Var(_) => e.clone(),
        Expr::Const(c) => Expr::Var(format!("{c:?}")),
        Expr::Neg(a) => Expr::Neg(Box::new(opaque(a)?)),
        Expr::Bin(BinOp::Pow, a, b) if !matches!(**b, Expr::Num(v) if v.fract() == 0.0 && v.abs() <= 12.0) => Expr::Var(format!("({})^({})", key(a)?, key(b)?)),
        Expr::Bin(op, a, b) => bin(*op, &opaque(a)?, &opaque(b)?),
        Expr::Call(Func::Abs, v) => {
            let mut all = Vec::new();
            factors(e, 1, &mut all);
            if all.len() == 1 && all[0].1 == 1 {
                let f = form(&v[0])?;
                let (a, b) = (format!("{f:?}"), format!("{:?}", f.neg()));
                Expr::Var(format!("|{}|", a.min(b)))
            } else {
                let mut out = Expr::Num(1.0);
                for (f, k) in all {
                    let f = match &f {
                        Expr::Call(Func::Abs, v) => match &v[0] {
                            Expr::Num(c) => Expr::Num(c.abs()),
                            x if matches!(x, Expr::Bin(..)) || !matches!(x, Expr::Call(Func::Abs, _)) => {
                                let f = form(x)?;
                                let (a, b) = (format!("{f:?}"), format!("{:?}", f.neg()));
                                Expr::Var(format!("|{}|", a.min(b)))
                            }
                            x => opaque(x)?,
                        },
                        x => opaque(x)?,
                    };
                    out = bin(BinOp::Mul, &out, &bin(BinOp::Pow, &f, &Expr::Num(k as f64)));
                }
                out
            }
        }
        Expr::Call(f, v) => Expr::Var(format!("{f:?}({})", v.iter().map(key).collect::<Option<Vec<_>>>()?.join(","))),
        Expr::Index { name, index } => Expr::Var(format!("{name}[{}]", key(index)?)),
        Expr::Apply { name, primes, args } => Expr::Var(format!("{name}{}({})", "'".repeat(usize::from(*primes)), args.iter().map(key).collect::<Option<Vec<_>>>()?.join(","))),
        // 中の番号の名前によらない
        Expr::Binder { op, var, args, body } => Expr::Var(format!("{op}({})({})", args.iter().map(key).collect::<Option<Vec<_>>>()?.join(","), key(&put(body, var, &Expr::Var("ǀk".into())))?)),
        Expr::Op { op, args } => Expr::Var(format!("{op}({})", args.iter().map(key).collect::<Option<Vec<_>>>()?.join(","))),
        _ => return None,
    })
}

/// 同じ式なら同じ文になる書き方
fn key(e: &Expr) -> Option<String> {
    if matches!(e, Expr::Num(v) if v.is_infinite()) {
        return Some("∞".into());
    }
    if matches!(e, Expr::Text(_) | Expr::Cond(_)) {
        return Some(String::new());
    }
    form(e).map(|f| format!("{f:?}"))
}

fn same(a: &Expr, b: &Expr) -> bool {
    form(a).zip(form(b)).is_some_and(|(a, b)| a.same(&b) == Some(true))
}

fn zero(f: &Frac) -> bool {
    f.0.is_zero()
}

/// $b_n\to v$ から分かる、中の式の極限: $a_n^2\to0$・$\sqrt{a_n}\to0$ なら $a_n\to0$、
/// 項の 1 次分数式 $\frac{pa_n+q}{ra_n+s}\to v$ は $a_n$ について解く（$ps-qr\ne0$・$p-rv\ne0$ のとき）
fn unwound(b: &Expr, v: &Expr) -> Option<(Expr, Expr)> {
    if matches!(v, Expr::Num(z) if *z == 0.0) {
        match b {
            Expr::Bin(BinOp::Pow, a, k) if matches!(**k, Expr::Num(k) if k > 0.0) => return Some(((**a).clone(), Expr::Num(0.0))),
            Expr::Call(Func::Sqrt, a) => return Some((a[0].clone(), Expr::Num(0.0))),
            _ => {}
        }
    }
    let found = RefCell::new(Vec::new());
    b.rewrite(&|x| {
        if matches!(x, Expr::Index { .. }) && !found.borrow().contains(x) {
            found.borrow_mut().push(x.clone());
        }
        None
    });
    let found = found.into_inner();
    let [a] = found.as_slice() else { return None };
    if b == a {
        return None;
    }
    let f = form(&b.rewrite(&|x| (x == a).then(|| Expr::Var("ǀa".into()))))?;
    let value = form(v)?;
    let line = |p: &Poly| -> Option<[crate::exact::num::Rat; 2]> {
        let at = |x: i64| p.eval(&|v| (v == "ǀa").then(|| crate::exact::num::Rat::from(x)));
        let (zero, one, two) = (at(0)?, at(1)?, at(2)?);
        let slope = one.clone() - zero.clone();
        (two - one == slope && p.0.keys().all(|k| k.values().sum::<u32>() <= 1)).then_some([zero, slope])
    };
    let ([q, p], [s, r]) = (line(&f.0)?, line(&f.1)?);
    let l = value.eval(&|_| None)?;
    let none = crate::exact::num::Rat::ZERO;
    let under = p.clone() - r.clone() * l.clone();
    if r == none || p * s.clone() == q.clone() * r || under == none {
        return None;
    }
    let to = (s * l - q) / under;
    Some((a.clone(), crate::judge::closed::expr(&crate::exact::term::Term::Num(to))?))
}

/// 条件から分かっていること
pub(super) struct Known<'a> {
    hyps: &'a [Atom],
    /// 使った仮定の注
    pub notes: RefCell<Vec<String>>,
    /// 書いた極限は存在するとして計算してよいか
    assume: std::cell::Cell<bool>,
}

impl<'a> Known<'a> {
    pub fn new(hyps: &'a [Atom]) -> Known<'a> {
        Known { hyps, notes: RefCell::new(Vec::new()), assume: std::cell::Cell::new(false) }
    }

    fn note(&self, t: &str) {
        let mut n = self.notes.borrow_mut();
        if !n.iter().any(|x| x == t) {
            n.push(t.into());
        }
    }

    /// 番号の全部で成り立つ不等式 (小さい方, 大きい方, 等しくないか, 番号)
    fn orders(&self) -> Vec<(&Expr, &Expr, bool, &Option<String>)> {
        let mut out = Vec::new();
        for h in self.hyps {
            let Atom::Chain(es, rels, n) = h else { continue };
            for (k, r) in rels.iter().enumerate() {
                match r {
                    Rel::Lt | Rel::Le => out.push((&es[k], &es[k + 1], *r == Rel::Lt, n)),
                    Rel::Gt | Rel::Ge => out.push((&es[k + 1], &es[k], *r == Rel::Gt, n)),
                    Rel::Eq => {
                        out.push((&es[k], &es[k + 1], false, n));
                        out.push((&es[k + 1], &es[k], false, n));
                    }
                }
            }
        }
        out
    }

    /// 条件の `lim 式 = 値`（番号をそろえた中身）
    fn limits(&self, n: &str) -> Vec<(Expr, Expr)> {
        let mut out = Vec::new();
        for h in self.hyps {
            let Atom::Chain(es, rels, None) = h else { continue };
            for (k, r) in rels.iter().enumerate() {
                for (a, b) in [(&es[k], &es[k + 1]), (&es[k + 1], &es[k])] {
                    if let Expr::Binder { op, var, args, body } = a {
                        if *r == Rel::Eq && op == "lim" && args.len() == 1 && !matches!(b, Expr::Binder { op, .. } if op == "lim") {
                            out.push((put(body, var, &Expr::Var(n.into())), b.clone()));
                        }
                    }
                }
            }
        }
        let more: Vec<_> = out.iter().filter_map(|(b, v)| unwound(b, v)).collect();
        out.extend(more);
        out
    }

    /// 条件の `式 は …`。部分和の極限があれば、級数は収束
    fn said(&self, n: &str) -> Vec<(Expr, Word)> {
        let mut out: Vec<(Expr, Word)> = self.hyps.iter().filter_map(|h| if let Atom::Said(e, v, w) = h { Some((put(e, v, &Expr::Var(n.into())), *w)) } else { None }).collect();
        // 級数の値が書いてあれば、その級数は収束
        for h in self.hyps {
            let Atom::Chain(es, rels, None) = h else { continue };
            for (k, _) in rels.iter().enumerate().filter(|r| *r.1 == Rel::Eq) {
                for (a, b) in [(&es[k], &es[k + 1]), (&es[k + 1], &es[k])] {
                    if let Expr::Binder { op, var, body, .. } = a {
                        if op == "sum" && endless(a) && !holds_ends(b) && b.infinity_sign().is_none() {
                            out.push((put(body, var, &Expr::Var(n.into())), Word::Sum));
                        }
                    }
                }
            }
        }
        out
    }

    /// 文字の値の範囲 `|r| < 1` が条件にあるか
    fn inside_unit(&self, r: &Expr) -> bool {
        if let Expr::Num(v) = r {
            return v.abs() < 1.0;
        }
        self.orders().iter().any(|(a, b, strict, n)| n.is_none() && *strict && matches!(b, Expr::Num(v) if *v <= 1.0) && matches!(a, Expr::Call(Func::Abs, v) if same(&v[0], r)))
    }

    fn constant(&self, e: &Expr) -> Option<To> {
        match e {
            Expr::Num(v) if v.is_infinite() => Some(if *v > 0.0 { To::Up } else { To::Down }),
            _ => form(e).map(To::Fin),
        }
    }

    /// 番号 `n` の式の極限
    fn lim(&self, e: &Expr, n: &str, deep: usize) -> Option<To> {
        if !e.uses_var(n) {
            return self.value(e, deep);
        }
        if deep == 0 {
            return None;
        }
        let facts = self.limits(n);
        for (b, v) in &facts {
            // 番号のずれ・部分列
            for (l, c) in [(1, 0), (1, 1), (1, -1), (1, 2), (1, -2), (2, 0), (2, 1), (2, -1), (3, 0)] {
                let at = bin(BinOp::Add, &bin(BinOp::Mul, &Expr::Num(f64::from(l)), &Expr::Var(n.into())), &Expr::Num(f64::from(c)));
                let moved = put(b, n, &at);
                if same(&moved, e) {
                    return self.constant(v);
                }
                // e = ±b + 定数
                let (x, y) = (form(e), form(&moved));
                if let (Some(x), Some(y), Some(To::Fin(v))) = (x, y, self.constant(v)) {
                    for minus in [false, true] {
                        let y = if minus { y.neg() } else { y.clone() };
                        if let Some(d) = x.sub(&y).and_then(|d| still(&d, e)) {
                            let v = if minus { v.neg() } else { v.clone() };
                            return v.add(&d).map(To::Fin);
                        }
                    }
                }
            }
            // a + b → v と、b の極限から a
            let mut all = Vec::new();
            parts(b, false, &mut all);
            if all.len() > 1 {
                if let Some(at) = all.iter().position(|p| same(&p.0, e)) {
                    let (_, minus) = all.remove(at);
                    let rest = all.iter().fold(Expr::Num(0.0), |s, (p, m)| bin(if *m { BinOp::Sub } else { BinOp::Add }, &s, p));
                    if !rest.uses_var(n) || !same(&rest, e) {
                        if let (Some(To::Fin(v)), Some(To::Fin(r))) = (self.constant(v), self.lim(&rest, n, deep.min(3) - 1)) {
                            let d = v.sub(&r)?;
                            return Some(To::Fin(if minus { d.neg() } else { d }));
                        }
                    }
                }
            }
            // |e| → 0
            if matches!(v, Expr::Num(z) if *z == 0.0) {
                if let Expr::Call(Func::Abs, w) = b {
                    if same(&w[0], e) {
                        return Some(To::Fin(num(0)));
                    }
                }
            }
        }
        if !sequences_in(e) {
            let mut letters = Vec::new();
            e.collect_vars(&mut letters);
            if letters.iter().all(|v| v == n || bound_in(e, v)) {
                let at = Given { sequences: vec![], letters: vec![] };
                match at.goes(e, n) {
                    Some(Some(v)) if v.is_infinite() => return Some(if v > 0.0 { To::Up } else { To::Down }),
                    Some(Some(v)) if v == v.round() && v.abs() < 1e9 => return Some(To::Fin(num(v as i64))),
                    _ => {}
                }
            }
        }
        // 偶数番と奇数番が同じ値に
        let turn = |c: f64| {
            let at = put(e, n, &bin(BinOp::Add, &bin(BinOp::Mul, &Expr::Num(2.0), &Expr::Var(n.into())), &Expr::Num(c)));
            facts.iter().find(|f| same(&f.0, &at)).and_then(|f| self.constant(&f.1))
        };
        if let (Some(To::Fin(a)), Some(To::Fin(b))) = (turn(0.0), turn(1.0).or_else(|| turn(-1.0))) {
            if a.same(&b) == Some(true) {
                return Some(To::Fin(a));
            }
        }
        // 上極限と下極限が等しい
        let side = |up: bool| self.hyps.iter().find_map(|h| {
            let Atom::Chain(es, rels, None) = h else { return None };
            let ([Expr::Binder { op, var, args, body }, v], [Rel::Eq]) = (es.as_slice(), rels.as_slice()) else { return None };
            let fits = op == "lim" && args.get(1).is_some_and(|s| matches!(s, Expr::Num(_)) == up) && same(&put(body, var, &Expr::Var(n.into())), e);
            fits.then(|| self.constant(v)).flatten()
        });
        if let (Some(To::Fin(a)), Some(To::Fin(b))) = (side(true), side(false)) {
            if a.same(&b) == Some(true) {
                return Some(To::Fin(a));
            }
        }
        if let Some(v) = self.combined(e, &facts) {
            return Some(To::Fin(v));
        }
        // 収束する級数の項
        if self.summable(e, n, false, deep - 1) {
            return Some(To::Fin(num(0)));
        }
        let go = |e: &Expr| self.lim(e, n, deep - 1);
        let found = match e {
            Expr::Neg(a) => match go(a)? {
                To::Fin(a) => Some(To::Fin(a.neg())),
                To::Up => Some(To::Down),
                To::Down => Some(To::Up),
            },
            Expr::Bin(BinOp::Add | BinOp::Sub, a, b) => {
                let minus = matches!(e, Expr::Bin(BinOp::Sub, ..));
                match (go(a), go(b)) {
                    (Some(To::Fin(a)), Some(To::Fin(b))) => if minus { a.sub(&b) } else { a.add(&b) }.map(To::Fin),
                    (Some(x @ (To::Up | To::Down)), Some(To::Fin(_))) => Some(x),
                    (Some(To::Fin(_)), Some(x)) => Some(if matches!(x, To::Up) != minus { To::Up } else { To::Down }),
                    (Some(To::Up), Some(To::Up)) if !minus => Some(To::Up),
                    (Some(To::Down), Some(To::Down)) if !minus => Some(To::Down),
                    (Some(To::Up), Some(To::Down)) if minus => Some(To::Up),
                    (Some(To::Down), Some(To::Up)) if minus => Some(To::Down),
                    _ => None,
                }
            }
            Expr::Bin(BinOp::Mul, a, b) => self.mean(e, n, deep - 1).or_else(|| match (go(a), go(b)) {
                (Some(To::Fin(x)), Some(To::Fin(y))) => x.mul(&y).map(To::Fin),
                (Some(To::Fin(x)), _) if zero(&x) && self.bounded(b, n, deep - 1) => Some(To::Fin(num(0))),
                (_, Some(To::Fin(y))) if zero(&y) && self.bounded(a, n, deep - 1) => Some(To::Fin(num(0))),
                (Some(To::Fin(x)), Some(y)) | (Some(y), Some(To::Fin(x))) => {
                    let s = sign_of(&x)?;
                    Some(if matches!(y, To::Up) == (s > 0) { To::Up } else { To::Down })
                }
                (Some(x), Some(y)) => Some(if matches!(x, To::Up) == matches!(y, To::Up) { To::Up } else { To::Down }),
                _ => None,
            }),
            Expr::Bin(BinOp::Div, a, b) => self.mean(e, n, deep - 1).or_else(|| match go(b)? {
                To::Fin(y) => {
                    let To::Fin(x) = go(a)? else { return None };
                    if zero(&y) {
                        return None;
                    }
                    if sign_of(&y).is_none() && !self.nonzero(&y) {
                        self.note("分母の極限が 0 でないとき");
                    }
                    x.div(&y).map(To::Fin)
                }
                _ => self.bounded(a, n, deep - 1).then(|| To::Fin(num(0))),
            }),
            Expr::Bin(BinOp::Pow, a, b) => match &**b {
                Expr::Num(k) if k.fract() == 0.0 && (1.0..=12.0).contains(k) => match go(a)? {
                    To::Fin(x) => x.pow(*k as u32).map(To::Fin),
                    To::Up => Some(To::Up),
                    To::Down => Some(if k % 2.0 == 0.0 { To::Up } else { To::Down }),
                },
                Expr::Num(k) if *k < 0.0 && matches!(go(a), Some(To::Up)) => Some(To::Fin(num(0))),
                // r^n（|r| < 1）
                _ if !a.uses_var(n) && linear(b, n).is_some_and(|l| l.0 > 0) && self.inside_unit(a) => Some(To::Fin(num(0))),
                // e^{a_n}・2^{a_n}
                _ if !a.uses_var(n) && matches!(&**a, Expr::Const(crate::parser::Constant::E) | Expr::Num(_)) && !matches!(&**a, Expr::Num(v) if *v <= 0.0) => match go(b)? {
                    To::Fin(x) => Some(To::Fin(if x.0.is_zero() { num(1) } else { Frac::of(Poly::var(&format!("({})^({x:?})", key(a)?))) })),
                    To::Up if matches!(&**a, Expr::Const(_)) || matches!(&**a, Expr::Num(v) if *v > 1.0) => Some(To::Up),
                    _ => None,
                },
                _ => None,
            },
            Expr::Call(f @ (Func::Max | Func::Min), v) => {
                let to: Vec<String> = v.iter().map(|a| if let Some(To::Fin(x)) = go(a) { Some(format!("{x:?}")) } else { None }).collect::<Option<_>>()?;
                Some(To::Fin(Frac::of(Poly::var(&format!("{f:?}({})", to.join(","))))))
            }
            // 連続な関数
            Expr::Call(f, v) if v.len() == 1 => match (f, go(&v[0])?) {
                (Func::Abs, To::Up | To::Down) => Some(To::Up),
                (Func::Sqrt | Func::Exp | Func::Ln, To::Up) => Some(To::Up),
                (Func::Abs | Func::Exp | Func::Sin | Func::Cos | Func::Sqrt | Func::Ln | Func::Atan, To::Fin(x)) => {
                    if let Some(c) = x.letters().is_empty().then(|| x.eval(&|_| None)).flatten() {
                        let c: f64 = c.to_f64().value();
                        let plain = match f {
                            Func::Abs => Some(c.abs()),
                            Func::Exp if c == 0.0 => Some(1.0),
                            Func::Sin | Func::Atan if c == 0.0 => Some(0.0),
                            Func::Cos if c == 0.0 => Some(1.0),
                            Func::Sqrt if c == 0.0 || c == 1.0 => Some(c),
                            Func::Ln if c == 1.0 => Some(0.0),
                            _ => None,
                        };
                        if let Some(v) = plain.filter(|v| v.fract() == 0.0) {
                            return Some(To::Fin(num(v as i64)));
                        }
                    }
                    if *f == Func::Ln {
                        self.note("対数の中身の極限が正のとき");
                    }
                    Some(To::Fin(Frac::of(Poly::var(&outer(f, &x)))))
                }
                _ => None,
            },
            _ => None,
        };
        found.or_else(|| self.squeezed(e, n, deep - 1)).or_else(|| match e {
            Expr::Index { name, index } if self.assume.get() && linear(index, n).is_some_and(|l| l.0 > 0) => {
                self.note("どの極限も存在するとき");
                Some(To::Fin(Frac::of(Poly::var(&format!("lim {name}")))))
            }
            _ => None,
        })
    }

    /// 条件の極限の 1 次結合になる式 $a_n=\frac12((a_n+b_n)+(a_n-b_n))$
    fn combined(&self, e: &Expr, facts: &[(Expr, Expr)]) -> Option<Frac> {
        use crate::exact::num::Rat;
        if facts.len() < 2 || facts.len() > 5 {
            return None;
        }
        let whole = |e: &Expr| form(e).filter(|f| f.1.letters().is_empty());
        let polys: Vec<Frac> = facts.iter().map(|f| whole(&f.0)).collect::<Option<_>>()?;
        let own = whole(e)?;
        let scale = |f: &Frac| f.1.eval(&|_| None);
        let mut keys: Vec<_> = polys.iter().chain([&own]).flat_map(|f| f.0 .0.keys().cloned()).collect();
        keys.sort();
        keys.dedup();
        // 各行: 単項式の係数（条件ごと）と、e の係数
        let mut rows: Vec<Vec<Rat>> = Vec::new();
        for k in &keys {
            let at = |f: &Frac| Some(f.0 .0.get(k).cloned().unwrap_or(Rat::ZERO) / scale(f)?);
            rows.push(polys.iter().chain([&own]).map(at).collect::<Option<_>>()?);
        }
        let n = polys.len();
        let (mut top, mut lead) = (0, Vec::new());
        for c in 0..n {
            let Some(p) = (top..rows.len()).find(|r| rows[*r][c] != Rat::ZERO) else { continue };
            rows.swap(top, p);
            let by = rows[top][c].clone();
            rows[top].iter_mut().for_each(|v| *v = v.clone() / by.clone());
            for r in 0..rows.len() {
                if r != top && rows[r][c] != Rat::ZERO {
                    let by = rows[r][c].clone();
                    for k in 0..=n {
                        let d = rows[top][k].clone() * by.clone();
                        rows[r][k] = rows[r][k].clone() - d;
                    }
                }
            }
            lead.push((top, c));
            top += 1;
        }
        if rows[top..].iter().any(|r| r[n] != Rat::ZERO) {
            return None;
        }
        let mut out = num(0);
        for (r, c) in lead {
            let Some(To::Fin(v)) = self.constant(&facts[c].1) else { return None };
            out = out.add(&v.mul(&Frac::of(Poly::num(rows[r][n].clone())))?)?;
        }
        Some(out)
    }

    /// はさみうち
    fn squeezed(&self, e: &Expr, n: &str, deep: usize) -> Option<To> {
        let orders: Vec<(Expr, Expr)> = self.orders().into_iter().filter_map(|(a, b, _, v)| v.as_ref().map(|v| (put(a, v, &Expr::Var(n.into())), put(b, v, &Expr::Var(n.into()))))).collect();
        let (mut low, mut high) = (None, None);
        for (a, b) in &orders {
            // |e − c| ≤ u → 0
            if let Expr::Call(Func::Abs, w) = a {
                if let Some(c) = form(e).zip(form(&w[0])).and_then(|(x, y)| x.sub(&y)).and_then(|d| still(&d, e)) {
                    if matches!(self.lim(b, n, deep), Some(To::Fin(z)) if zero(&z)) {
                        return Some(To::Fin(c));
                    }
                }
            }
            if same(b, e) && low.is_none() && !same(a, e) {
                low = self.lim(a, n, deep.min(3));
            }
            if same(a, e) && high.is_none() && !same(b, e) {
                high = self.lim(b, n, deep.min(3));
            }
        }
        match (low, high) {
            (Some(To::Up), _) => Some(To::Up),
            (_, Some(To::Down)) => Some(To::Down),
            (Some(To::Fin(a)), Some(To::Fin(b))) if a.same(&b) == Some(true) => Some(To::Fin(a)),
            _ => None,
        }
    }

    /// 平均 $\frac1n\sum_{k=1}^na_k$ は $a_n$ と同じ極限（チェザロ）
    fn mean(&self, e: &Expr, n: &str, deep: usize) -> Option<To> {
        let mut all = Vec::new();
        factors(e, 1, &mut all);
        let at = all.iter().position(|f| matches!(&f.0, Expr::Binder { op, .. } if op == "sum"))?;
        let (Expr::Binder { var, args, body, .. }, 1) = all.remove(at) else { return None };
        let [lo, hi] = args.as_slice() else { return None };
        linear(lo, n).filter(|l| l.0 == 0)?;
        let (slope, _) = linear(hi, n).filter(|l| l.0 > 0)?;
        if body.uses_var(n) && var != n {
            return None;
        }
        let mut times = Expr::Num(1.0);
        let mut under = None;
        for (f, k) in all {
            match linear(&f, n) {
                Some((l, _)) if k == -1 && l > 0 && under.is_none() => under = Some(l),
                _ if !f.uses_var(n) => times = bin(BinOp::Mul, &times, &bin(BinOp::Pow, &f, &Expr::Num(k as f64))),
                _ => return None,
            }
        }
        let inner = put(&body, &var, &Expr::Var(n.into()));
        match self.lim(&inner, n, deep)? {
            To::Fin(v) => v.mul(&form(&bin(BinOp::Mul, &times, &bin(BinOp::Div, &Expr::Num(slope as f64), &Expr::Num(under? as f64))))?).map(To::Fin),
            x => matches!(times, Expr::Num(v) if v == 1.0).then_some(x).filter(|_| under.is_some()),
        }
    }

    fn nonzero(&self, f: &Frac) -> bool {
        self.hyps.iter().any(|h| match h {
            Atom::Differ(a, b, None) => matches!(b, Expr::Num(z) if *z == 0.0) && form(a).is_some_and(|a| a.same(f) == Some(true)),
            _ => false,
        })
    }

    fn bounded(&self, e: &Expr, n: &str, deep: usize) -> bool {
        if !e.uses_var(n) {
            return true;
        }
        if deep == 0 {
            return false;
        }
        let said = self.said(n);
        let has = |w: Word| said.iter().any(|(b, k)| *k == w && same(b, e));
        if has(Word::Bounded) || has(Word::Converges) || has(Word::Above) && (has(Word::Below) || has(Word::Up)) || has(Word::Below) && has(Word::Down) {
            return true;
        }
        let fixed = |x: &Expr| !x.uses_var(n) && !matches!(x, Expr::Num(v) if v.is_infinite());
        let orders: Vec<(Expr, Expr)> = self.orders().into_iter().filter_map(|(a, b, _, v)| v.as_ref().map(|v| (put(a, v, &Expr::Var(n.into())), put(b, v, &Expr::Var(n.into()))))).collect();
        if orders.iter().any(|(a, b)| matches!(a, Expr::Call(Func::Abs, w) if same(&w[0], e)) && fixed(b)) || orders.iter().any(|(a, b)| same(a, e) && fixed(b)) && orders.iter().any(|(a, b)| same(b, e) && fixed(a)) {
            return true;
        }
        let whole = match e {
            Expr::Call(Func::Sin | Func::Cos | Func::Atan | Func::Tanh, _) => true,
            Expr::Call(Func::Abs, v) => self.bounded(&v[0], n, deep - 1),
            Expr::Neg(a) => self.bounded(a, n, deep - 1),
            Expr::Bin(BinOp::Add | BinOp::Sub | BinOp::Mul, a, b) => self.bounded(a, n, deep - 1) && self.bounded(b, n, deep - 1),
            Expr::Bin(BinOp::Pow, a, b) => match &**b {
                Expr::Num(k) if *k >= 0.0 && k.fract() == 0.0 => self.bounded(a, n, deep - 1),
                // (−1)^n
                _ => a.is_minus_one(),
            },
            _ => false,
        };
        whole || matches!(self.lim(e, n, deep - 1), Some(To::Fin(_)))
    }

    /// どの番号でも 0 以上か
    fn positive(&self, e: &Expr, n: &str) -> bool {
        if !sequences_in(e) {
            let at = Given { sequences: vec![], letters: vec![] };
            return at.holds(&Atom::Chain(vec![Expr::Num(0.0), e.clone()], vec![Rel::Le], Some(n.into()))) == Some(true);
        }
        let plain = self.orders().into_iter().any(|(a, b, _, v)| v.as_ref().is_some_and(|v| same(&put(b, v, &Expr::Var(n.into())), e)) && matches!(a, Expr::Num(z) if *z >= 0.0));
        // 0 ≤ a_n ≤ b_n の b_n
        let over = || self.orders().into_iter().any(|(a, b, _, v)| v.as_ref().is_some_and(|v| {
            let a = put(a, v, &Expr::Var(n.into()));
            same(&put(b, v, &Expr::Var(n.into())), e) && !same(&a, e) && self.orders().into_iter().any(|(z, c, _, w)| matches!(z, Expr::Num(z) if *z >= 0.0) && w.as_ref().is_some_and(|w| same(&put(c, w, &Expr::Var(n.into())), &a)))
        }));
        plain
            || over()
            || match e {
                Expr::Call(Func::Abs | Func::Sqrt | Func::Exp, _) => true,
                Expr::Bin(BinOp::Pow, _, b) if matches!(**b, Expr::Num(k) if k % 2.0 == 0.0) => true,
                Expr::Bin(BinOp::Pow, a, _) => self.positive(a, n),
                Expr::Bin(BinOp::Add | BinOp::Mul | BinOp::Div, a, b) => self.positive(a, n) && self.positive(b, n),
                _ => false,
            }
    }

    /// 級数 $\sum e$ の収束（`size` なら絶対収束）
    fn summable(&self, e: &Expr, n: &str, size: bool, deep: usize) -> bool {
        if deep == 0 {
            return false;
        }
        if let Expr::Call(Func::Abs, v) = e {
            return self.summable(&v[0], n, true, deep);
        }
        if !sequences_in(e) {
            let at = Given { sequences: vec![], letters: vec![] };
            return at.holds(&Atom::Said(e.clone(), n.into(), if size { Word::Absolute } else { Word::Sum })) == Some(true);
        }
        let said: Vec<(Expr, bool)> = self
            .said(n)
            .into_iter()
            .filter_map(|(b, w)| match w {
                Word::Absolute => Some((size_only(&b), true)),
                Word::Sum => Some((size_only(&b), matches!(b, Expr::Call(Func::Abs, _)) || self.positive(&b, n))),
                _ => None,
            })
            .collect();
        for c in [0, 1, -1, 2] {
            let moved = if c == 0 { e.clone() } else { shifted(e, n, c) };
            if said.iter().any(|(b, whole)| (*whole || !size) && scaled(b, &moved, n)) {
                return true;
            }
        }
        let mut sum = Vec::new();
        parts(e, false, &mut sum);
        if sum.len() > 1 && sum.iter().all(|p| self.summable(&p.0, n, size, deep - 1)) {
            return true;
        }
        let mut own = Vec::new();
        factors(e, 1, &mut own);
        let own: Vec<(Expr, i64)> = own.into_iter().map(|(f, k)| (size_only(&f), k)).collect();
        // 絶対収束する級数の項 × 有界
        for (b, _) in said.iter().filter(|s| s.1) {
            let mut theirs = Vec::new();
            factors(b, 1, &mut theirs);
            let mut left = own.clone();
            let all = theirs.iter().filter(|f| f.0.uses_var(n)).all(|(f, k)| match left.iter().position(|(g, _)| same(g, &size_only(f))) {
                Some(at) => {
                    left[at].1 -= k;
                    true
                }
                None => false,
            });
            if all && left.iter().filter(|f| f.1 != 0).all(|(f, k)| *k > 0 && self.bounded(f, n, deep - 1)) {
                return true;
            }
        }
        // Σu², Σv² が収束すれば Σuv
        let moving: Vec<&(Expr, i64)> = own.iter().filter(|f| f.0.uses_var(n)).collect();
        if let [(u, p), (v, q)] = moving.as_slice() {
            let square = |x: &Expr, k: i64| deep > 1 && self.summable(&if k > 0 { bin(BinOp::Pow, x, &Expr::Num(2.0 * k as f64)) } else { bin(BinOp::Div, &Expr::Num(1.0), &bin(BinOp::Pow, x, &Expr::Num(-2.0 * k as f64))) }, n, true, deep.min(3) - 1);
            if square(u, *p) && square(v, *q) {
                return true;
            }
        }
        let orders: Vec<(Expr, Expr)> = self.orders().into_iter().filter_map(|(a, b, _, v)| v.as_ref().map(|v| (put(a, v, &Expr::Var(n.into())), put(b, v, &Expr::Var(n.into()))))).collect();
        // 比較
        for (a, b) in &orders {
            let fits = match a {
                Expr::Call(Func::Abs, w) => same(&w[0], e),
                a => same(a, e) && self.positive(e, n),
            };
            if fits && !same(b, e) && self.summable(b, n, true, deep - 1) {
                return true;
            }
        }
        // 比の判定・根の判定・極限の比較
        for h in self.hyps {
            let Atom::Chain(es, rels, None) = h else { continue };
            for k in 0..rels.len() {
                let Expr::Binder { op, var, args, body } = &es[k] else { continue };
                if op != "lim" || matches!(args.get(1), Some(Expr::Neg(_))) {
                    continue;
                }
                let body = put(body, var, &Expr::Var(n.into()));
                let under = match (&rels[k], &es[k + 1]) {
                    (Rel::Lt, Expr::Num(v)) => *v <= 1.0,
                    (Rel::Eq, Expr::Num(v)) => *v < 1.0,
                    (Rel::Eq, l) => self.orders().iter().any(|(a, b, strict, _)| *strict && same(a, l) && matches!(b, Expr::Num(v) if *v <= 1.0)),
                    _ => false,
                };
                if under {
                    let ratio = Expr::Call(Func::Abs, vec![bin(BinOp::Div, &shifted(e, n, 1), e)]);
                    let plain = bin(BinOp::Div, &shifted(e, n, 1), e);
                    if same(&body, &ratio) || same(&body, &plain) && self.positive(e, n) || root(&body, e, n, self) {
                        return true;
                    }
                }
                // lim e/g が有限で Σg が絶対収束
                if rels[k] == Rel::Eq && !matches!(es[k + 1], Expr::Num(v) if v.is_infinite()) {
                    let mut all = Vec::new();
                    factors(&body, 1, &mut all);
                    let below: Vec<&(Expr, i64)> = all.iter().filter(|f| f.1 < 0).collect();
                    if let [(g, -1)] = below.as_slice() {
                        let g = size_only(g);
                        let quotient = bin(BinOp::Div, e, &g);
                        if (same(&body, &quotient) || same(&body, &Expr::Call(Func::Abs, vec![quotient]))) && !same(&g, e) && self.summable(&g, n, true, deep - 1) {
                            return true;
                        }
                    }
                }
            }
        }
        // 交代級数
        if !size {
            if let Some(at) = own.iter().position(|(f, _)| matches!(f, Expr::Bin(BinOp::Pow, a, b) if a.is_minus_one() && linear(b, n).is_some_and(|l| l.0.rem_euclid(2) == 1))) {
                let rest = own.iter().enumerate().filter(|(k, _)| *k != at).fold(Expr::Num(1.0), |a, (_, (f, k))| if *k == 1 { if matches!(a, Expr::Num(v) if v == 1.0) { f.clone() } else { bin(BinOp::Mul, &a, f) } } else { bin(BinOp::Mul, &a, &bin(BinOp::Pow, f, &Expr::Num(*k as f64))) });
                let falls = self.said(n).iter().any(|(b, w)| *w == Word::Down && same(b, &rest)) || orders.iter().any(|(a, b)| same(a, &shifted(&rest, n, 1)) && same(b, &rest));
                if falls && matches!(self.lim(&rest, n, deep - 1), Some(To::Fin(z)) if zero(&z)) {
                    return true;
                }
            }
        }
        false
    }

    /// 級数が収束しないと言えるか
    fn diverges(&self, e: &Expr, n: &str, deep: usize) -> bool {
        match self.lim(e, n, deep) {
            Some(To::Up | To::Down) => return true,
            Some(To::Fin(v)) if sign_of(&v).is_some() || self.nonzero(&v) => return true,
            _ => {}
        }
        let not = |x: &Expr| self.hyps.iter().any(|h| matches!(h, Atom::Not(a) if matches!(&**a, Atom::Said(b, v, Word::Sum) if same(&put(b, v, &Expr::Var(n.into())), x))));
        let off = |x: &Expr, v: &Expr| matches!(v, Expr::Num(z) if *z == 0.0) && matches!(x, Expr::Binder { op, var, args, body } if op == "lim" && args.len() == 1 && same(&put(body, var, &Expr::Var(n.into())), e));
        let away = self.hyps.iter().any(|h| match h {
            Atom::Differ(x, v, None) => off(x, v),
            Atom::Not(a) => matches!(&**a, Atom::Chain(es, rels, None) if rels.len() == 1 && rels[0] == Rel::Eq && off(&es[0], &es[1])),
            _ => false,
        });
        if away || not(e) {
            return true;
        }
        let mut sum = Vec::new();
        parts(e, false, &mut sum);
        if let [(a, _), (b, _)] = sum.as_slice() {
            if not(a) && self.summable(b, n, false, deep) || not(b) && self.summable(a, n, false, deep) {
                return true;
            }
        }
        for (a, b, _, v) in self.orders() {
            let Some(v) = v else { continue };
            let (a, b) = (put(a, v, &Expr::Var(n.into())), put(b, v, &Expr::Var(n.into())));
            if same(&b, e) && self.positive(&a, n) && (not(&a) || !sequences_in(&a) && Given { sequences: vec![], letters: vec![] }.holds(&Atom::Said(a.clone(), n.into(), Word::Sum)) == Some(false)) {
                return true;
            }
        }
        // 比・根の極限が 1 より大きい
        self.hyps.iter().any(|h| {
            let Atom::Chain(es, rels, None) = h else { return false };
            (0..rels.len()).any(|k| {
                let Expr::Binder { op, var, args, body } = &es[k] else { return false };
                let over = match (&rels[k], &es[k + 1]) {
                    (Rel::Gt, Expr::Num(v)) => *v >= 1.0,
                    (Rel::Eq, Expr::Num(v)) => *v > 1.0,
                    _ => false,
                };
                let body = put(body, var, &Expr::Var(n.into()));
                let plain = bin(BinOp::Div, &shifted(e, n, 1), e);
                op == "lim" && over && (root(&body, e, n, self) || args.len() == 1 && (same(&body, &Expr::Call(Func::Abs, vec![plain.clone()])) || same(&body, &plain)))
            })
        })
    }

    /// 番号の残らない辺の値
    fn value(&self, e: &Expr, deep: usize) -> Option<To> {
        if !holds_ends(e) {
            return form(e).map(To::Fin);
        }
        match e {
            Expr::Num(v) => Some(if *v > 0.0 { To::Up } else { To::Down }),
            Expr::Binder { op, var, body, args } if op == "lim" => {
                let before = self.assume.get();
                // 上極限・下極限は、極限があると分かるときだけ
                self.assume.set(before && args.len() == 1);
                let out = self.lim(body, var, deep);
                self.assume.set(before);
                out
            }
            Expr::Binder { op, var, args, body } if op == "sum" && endless(e) => self.total(body, var, args.first()?, deep).map(To::Fin),
            Expr::Neg(a) => match self.value(a, deep)? {
                To::Fin(a) => Some(To::Fin(a.neg())),
                To::Up => Some(To::Down),
                To::Down => Some(To::Up),
            },
            Expr::Bin(op, a, b) => {
                let (To::Fin(a), To::Fin(b)) = (self.value(a, deep)?, self.value(b, deep)?) else { return None };
                match op {
                    BinOp::Add => a.add(&b),
                    BinOp::Sub => a.sub(&b),
                    BinOp::Mul => a.mul(&b),
                    BinOp::Div => {
                        if zero(&b) {
                            return None;
                        }
                        if sign_of(&b).is_none() && !self.nonzero(&b) {
                            self.note("分母が 0 でないとき");
                        }
                        a.div(&b)
                    }
                    BinOp::Pow => {
                        let k = b.letters().is_empty().then(|| b.eval(&|_| None)).flatten()?;
                        let k: i64 = crate::exact::num::as_int(&k)?.try_into().ok()?;
                        a.pow(u32::try_from(k).ok()?)
                    }
                }
                .map(To::Fin)
            }
            Expr::Call(f, v) if v.len() == 1 => {
                let To::Fin(x) = self.value(&v[0], deep)? else { return None };
                Some(To::Fin(Frac::of(Poly::var(&outer(f, &x)))))
            }
            _ => None,
        }
    }

    /// 級数の和を、項ごとの和の 1 次式に
    fn total(&self, body: &Expr, n: &str, from: &Expr, deep: usize) -> Option<Frac> {
        let Expr::Num(from) = from else { return None };
        // 展開した項（番号の入る部分 → 係数）
        let f = form(body)?;
        let moves = |v: &String| v == n || v.contains(&format!("\"{n}\""));
        if f.1.letters().iter().any(moves) {
            return None;
        }
        let under = Frac::of(Poly::num(crate::exact::num::Rat::ONE)).div(&Frac::of(f.1.clone()))?;
        let mut out = num(0);
        let many = f.0 .0.len() > 1;
        for (k, c) in &f.0 .0 {
            let (mut inside, mut outside) = (Poly::num(crate::exact::num::Rat::ONE), Poly::num(c.clone()));
            for (v, p) in k {
                for _ in 0..*p {
                    if moves(v) { inside = inside.mul(&Poly::var(v))? } else { outside = outside.mul(&Poly::var(v))? }
                }
            }
            if many {
                self.note("項ごとの級数が収束するとき");
            }
            let name = format!("Σ{from}{}", format!("{inside:?}").replace(&format!("\"{n}\""), "k"));
            // 条件の Σ = 値
            let known = self.hyps.iter().find_map(|h| {
                let Atom::Chain(es, rels, None) = h else { return None };
                let ([a, b], [Rel::Eq]) = (es.as_slice(), rels.as_slice()) else { return None };
                let Expr::Binder { op, var, args, body } = a else { return None };
                let fits = op == "sum" && endless(a) && matches!(args.first(), Some(Expr::Num(v)) if v == from) && form(&put(body, var, &Expr::Var(n.into()))).is_some_and(|f| f.same(&Frac::of(inside.clone())) == Some(true));
                fits.then(|| form(b)).flatten()
            });
            let sum = known.unwrap_or_else(|| Frac::of(Poly::var(&name)));
            out = out.add(&sum.mul(&Frac::of(outside))?)?;
        }
        let _ = deep;
        out.mul(&under)
    }

    /// 上極限・下極限の 1 次式の大小（劣加法性 $\limsup(x+y)\le\limsup x+\limsup y$ と $\liminf x=-\limsup(-x)$）
    fn upper(&self, l: &Expr, r: &Expr) -> bool {
        // Σ c_i·limsup(e_i) ≤ 0（右辺を移項した形）
        let mut all = Vec::new();
        parts(&bin(BinOp::Sub, l, r), false, &mut all);
        let (mut left, mut right): (Vec<Expr>, Vec<Expr>) = (Vec::new(), Vec::new());
        let mut number: Option<String> = None;
        for (e, minus) in all {
            let mut own = Vec::new();
            factors(&e, 1, &mut own);
            let Some(at) = own.iter().position(|f| matches!(&f.0, Expr::Binder { op, .. } if op == "lim") && f.1 == 1) else {
                if matches!(e, Expr::Num(v) if v == 0.0) {
                    continue;
                }
                return false;
            };
            let (Expr::Binder { var, args, body, .. }, _) = own.remove(at) else { return false };
            let mut c = if minus { -1.0 } else { 1.0 };
            for (f, k) in own {
                let Expr::Num(v) = f else { return false };
                c *= v.powi(k as i32);
            }
            let n = number.get_or_insert(var.clone()).clone();
            let body = put(&body, &var, &Expr::Var(n));
            let (c, body) = match args.get(1) {
                Some(Expr::Num(_)) => (c, *body_of(body)),
                // 下極限
                Some(_) => (-c, Expr::Neg(Box::new(body))),
                // ふつうの極限は、どちらとも同じ
                None => return false,
            };
            let scaled = bin(BinOp::Mul, &Expr::Num(f64::abs(c)), &body);
            if c > 0.0 { left.push(scaled) } else { right.push(scaled) }
        }
        let sum = |v: &[Expr]| v.iter().fold(Expr::Num(0.0), |a, b| bin(BinOp::Add, &a, b));
        left.len() <= 1 && !right.is_empty() && same(&sum(&left), &sum(&right))
    }

    /// 番号の残らない 2 つの辺
    fn related(&self, l: &Expr, r: Rel, e: &Expr) -> bool {
        let (l, e, r) = match r {
            Rel::Gt => (e, l, Rel::Lt),
            Rel::Ge => (e, l, Rel::Le),
            r => (l, e, r),
        };
        self.assume.set(true);
        let pair = (self.value(l, DEEP), self.value(e, DEEP));
        self.assume.set(false);
        let equal = match &pair {
            (Some(To::Fin(a)), Some(To::Fin(b))) => a.same(b) == Some(true) || self.unique(a, b),
            (Some(To::Up), Some(To::Up)) | (Some(To::Down), Some(To::Down)) => true,
            _ => false,
        };
        let close = |a: &Expr, b: &Expr| self.upper(a, b);
        match r {
            Rel::Eq => equal || close(l, e) && close(e, l),
            Rel::Lt => match &pair {
                (Some(To::Fin(a)), Some(To::Fin(b))) => b.sub(a).is_some_and(|d| sign_of(&d) == Some(1)),
                _ => false,
            },
            _ => {
                if equal || close(l, e) {
                    return true;
                }
                let (Some(To::Fin(a)), Some(To::Fin(b))) = &pair else { return false };
                if b.sub(a).is_some_and(|d| sign_of(&d) == Some(1)) {
                    return true;
                }
                // x_n ≤ y_n で、x_n → a、y_n → b
                self.assume.set(true);
                let kept = self.orders().into_iter().any(|(x, y, _, n)| {
                    let Some(n) = n else { return form(x).zip(form(y)).is_some_and(|(x, y)| x.same(a) == Some(true) && y.same(b) == Some(true)) };
                    let is = |e: &Expr, v: &Frac| matches!(self.lim(e, n, DEEP), Some(To::Fin(x)) if x.same(v) == Some(true));
                    is(x, a) && is(y, b)
                });
                self.assume.set(false);
                // どの項も 0 以上
                kept || zero(a) && self.hyps.iter().any(|h| matches!(h, Atom::Chain(es, rels, None) if matches!((&es[0], &rels[0], &es[1]), (Expr::Binder { op, var, body, .. }, Rel::Eq, v) if op == "lim" && form(v).is_some_and(|v| v.same(b) == Some(true)) && self.positive(body, var))))
            }
        }
    }

    /// 同じ数列の 2 つの極限は等しい
    fn unique(&self, a: &Frac, b: &Frac) -> bool {
        let all = self.limits("ǀn");
        let to = |e: &Expr, v: &Frac| all.iter().any(|(x, y)| same(x, e) && form(y).is_some_and(|y| y.same(v) == Some(true)));
        all.iter().any(|(x, _)| to(x, a) && to(x, b))
    }

    /// 条件 1 つから決まる極限と違う値を書いた結論 $\lim a_n=c$。条件に合う数列はあるもの（1 次分数式・級数の値）だけを受け、その数列を返す
    pub fn refutes(&self, goal: &Atom) -> Option<String> {
        let ([Atom::Chain(given, rels, None)], Atom::Chain(es, signs, None)) = (self.hyps, goal) else { return None };
        let ([Expr::Binder { op, var, args, body }, c], [Rel::Eq], [a, v], [Rel::Eq]) = (es.as_slice(), signs.as_slice(), given.as_slice(), rels.as_slice()) else { return None };
        let Expr::Index { name, index } = &**body else { return None };
        if op != "lim" || args.len() != 1 || !matches!(&**index, Expr::Var(n) if n == var) {
            return None;
        }
        let name = crate::expand::screen_name(name);
        let shown = |e: &Expr| form(e)?.eval(&|_| None).map(|r| crate::extrema::number(&r));
        let (to, at) = match a {
            Expr::Binder { op, body: u, args, .. } if op == "sum" && endless(a) && matches!(&**u, Expr::Index { .. }) && matches!(args[0], Expr::Num(z) if z == 1.0) => (Expr::Num(0.0), format!("{name}_1 = {}、n ≥ 2 で {name}_n = 0", shown(v)?)),
            Expr::Binder { op, body: u, var: n, .. } if op == "lim" => {
                let (e, to) = unwound(u, v)?;
                let at = shown(&to)?;
                (e == put(body, var, &Expr::Var(n.clone()))).then_some((to, format!("{name}_n = {at}（どの n でも）")))?
            }
            _ => return None,
        };
        let gap = form(&to)?.sub(&form(c)?)?.eval(&|_| None)?;
        (gap != crate::exact::num::Rat::ZERO).then_some(at)
    }

    pub fn proves(&self, goal: &Atom) -> bool {
        if self.hyps.contains(goal) {
            return true;
        }
        match goal {
            Atom::Chain(es, rels, None) => rels.iter().enumerate().all(|(k, r)| self.related(&es[k], *r, &es[k + 1])),
            Atom::Chain(es, rels, Some(n)) => rels.iter().enumerate().all(|(k, r)| {
                let (l, e, r) = match r {
                    Rel::Gt => (&es[k + 1], &es[k], Rel::Lt),
                    Rel::Ge => (&es[k + 1], &es[k], Rel::Le),
                    r => (&es[k], &es[k + 1], *r),
                };
                same(l, e) && r != Rel::Lt || r == Rel::Le && matches!(l, Expr::Num(z) if *z == 0.0) && self.positive(e, n)
            }),
            Atom::Differ(..) | Atom::Frequent(..) | Atom::Finally(..) => false,
            Atom::Not(a) => match &**a {
                Atom::Said(e, n, Word::Sum) => self.diverges(e, n, DEEP),
                _ => false,
            },
            Atom::Said(e, n, w) => {
                let said = self.said(n);
                let has = |w: Word| said.iter().any(|(b, k)| *k == w && same(b, e));
                match w {
                    Word::Sum => self.summable(e, n, false, DEEP),
                    Word::Absolute => self.summable(e, n, true, DEEP),
                    Word::Conditional => false,
                    Word::Converges => {
                        let steady = |w: Word| has(w) || self.orders().into_iter().any(|(a, b, _, v)| v.as_ref().is_some_and(|v| {
                            let (a, b) = (put(a, v, &Expr::Var(n.clone())), put(b, v, &Expr::Var(n.clone())));
                            let next = shifted(e, n, 1);
                            if w == Word::Up { same(&a, e) && same(&b, &next) } else { same(&b, e) && same(&a, &next) }
                        }));
                        let held = |w: Word| has(w) || self.orders().into_iter().any(|(a, b, _, v)| v.as_ref().is_some_and(|v| {
                            let (a, b) = (put(a, v, &Expr::Var(n.clone())), put(b, v, &Expr::Var(n.clone())));
                            let fixed = |x: &Expr| !x.uses_var(n) && !matches!(x, Expr::Num(v) if v.is_infinite());
                            let next = shifted(e, n, 1);
                            if w == Word::Above { (same(&a, e) || same(&a, &next)) && fixed(&b) } else { (same(&b, e) || same(&b, &next)) && fixed(&a) }
                        }));
                        let whole = self.bounded(e, n, 2);
                        matches!(self.lim(e, n, DEEP), Some(To::Fin(_))) || steady(Word::Up) && (whole || held(Word::Above)) || steady(Word::Down) && (whole || held(Word::Below))
                    }
                    Word::Bounded => self.bounded(e, n, DEEP),
                    Word::Above | Word::Below => self.bounded(e, n, DEEP),
                    Word::Up | Word::Down => false,
                }
            }
        }
    }
}

fn body_of(e: Expr) -> Box<Expr> {
    Box::new(e)
}

/// `sin(α)` などの値の文字の名前（同じ中身なら同じ名前）
fn outer(f: &Func, x: &Frac) -> String {
    if *f == Func::Abs {
        let (a, b) = (format!("{x:?}"), format!("{:?}", x.neg()));
        return format!("|{}|", a.min(b));
    }
    format!("{f:?}({x:?})")
}

/// 数だけの式の符号（0 と、文字のあるものは None）
fn sign_of(f: &Frac) -> Option<i8> {
    let v = f.letters().is_empty().then(|| f.eval(&|_| None)).flatten()?;
    let v = v.to_f64().value();
    (v != 0.0).then_some(if v > 0.0 { 1 } else { -1 })
}

/// 番号も数列も残らない差なら、それ（`e` の数列の名前が残るものは None）
fn still(d: &Frac, _: &Expr) -> Option<Frac> {
    let (Some(top), true) = (Some(&d.0), true) else { return None };
    if top.is_zero() {
        return Some(num(0));
    }
    let fixed = d.letters().iter().all(|v| !v.contains(['[', '|', '(']) && !matches!(v.as_str(), "n" | "k" | "m" | "i" | "j" | "ǀn"));
    fixed.then(|| d.clone())
}

/// `a` が `b` の、0 でない定数倍か
fn scaled(a: &Expr, b: &Expr, n: &str) -> bool {
    let side = |e: &Expr| {
        let mut f = Vec::new();
        factors(e, 1, &mut f);
        f.into_iter().filter(|f| f.0.uses_var(n)).fold(Expr::Num(1.0), |a, (f, k)| bin(BinOp::Mul, &a, &bin(BinOp::Pow, &f, &Expr::Num(k as f64))))
    };
    same(a, b) || same(&side(a), &side(b))
}

/// `body` が $\sqrt[n]{|e|}$・$|e|^{1/n}$（正の項なら絶対値なしでも）か
fn root(body: &Expr, e: &Expr, n: &str, known: &Known) -> bool {
    let inner = match body {
        Expr::Call(Func::Surd, v) if matches!(&v[1], Expr::Var(k) if k == n) => &v[0],
        Expr::Bin(BinOp::Pow, a, b) if same(b, &bin(BinOp::Div, &Expr::Num(1.0), &Expr::Var(n.into()))) => a,
        _ => return false,
    };
    same(inner, &Expr::Call(Func::Abs, vec![e.clone()])) || same(inner, e) && known.positive(e, n)
}

/// 束縛された文字か
fn bound_in(e: &Expr, v: &str) -> bool {
    !e.uses_var(v)
}
