//! 整数を動く文の中の最大公約数・余り（文書 36 の RG9）: $\forall n\in\mathbb N\ \gcd(n,12)\mid12$・$\forall n\in\mathbb Z\ \gcd(n,n+1)=1$。
//!
//! 1. $\gcd(a,b)=\gcd(b,a-qb)$（互除法）を、整数を係数にした多項式のまま行う（[`Poly`]・[`reduced`]）。$\gcd(n,n+1)\to\gcd(n,1)=1$、
//!    $\gcd(2n+1,3n)\to\gcd(n-1,3)$。$\gcd(a,b)$ と $\gcd(a+b,b)$ は同じ形になる
//! 2. 変数 1 つで、残りがどれも $\gcd(p(n),c)$・$p(n)\bmod c$（c は数）なら、c の最小公倍数 M を周期に持つ。$n=Mk+r$ と置けば、余り r ごとに数になるので、
//!    残りの k の文を今までの判定へ渡す（[`by_classes`]）。余りの全部を調べるので、答えは証明になっている
//! 3. 変数が 2 つ以上なら、最大公約数を「0 以上の整数 g」という文字に替えた文が真なら真（偽とは言わない）

use super::{quantified, remembered, Answer};
use crate::eval::Params;
use crate::functions::Func;
use crate::logic::substitute;
use crate::parser::{BinOp, Chain, Expr, Formula, Rel, SetE};
use std::cell::Cell;
use std::collections::BTreeMap;

/// 調べる余りの数の目安（超えれば決めない）
const CLASSES: i128 = 720;
/// 互除法の段の数の目安
const STEPS: usize = 200;

/// 整数を係数にした多項式。鍵は（全体の次数, 変数ごとの次数）
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Default)]
pub(crate) struct Poly(BTreeMap<(u32, Vec<u32>), i128>);

impl Poly {
    fn constant(c: i128, n: usize) -> Poly {
        let mut p = Poly::default();
        if c != 0 {
            p.0.insert((0, vec![0; n]), c);
        }
        p
    }

    /// 式を読む。割り算・関数・知らない文字があれば None
    pub(crate) fn read(e: &Expr, names: &[String]) -> Option<Poly> {
        let n = names.len();
        Some(match e {
            Expr::Num(v) if v.fract() == 0.0 && v.abs() < 1e15 => Poly::constant(*v as i128, n),
            Expr::Var(v) => {
                let k = names.iter().position(|m| m == v)?;
                let mut m = vec![0; n];
                m[k] = 1;
                Poly(BTreeMap::from([((1, m), 1)]))
            }
            Expr::Neg(a) => Poly::read(a, names)?.scaled(-1, &vec![0; n])?,
            Expr::Bin(BinOp::Add, a, b) => Poly::read(a, names)?.plus(&Poly::read(b, names)?)?,
            Expr::Bin(BinOp::Sub, a, b) => Poly::read(a, names)?.plus(&Poly::read(b, names)?.scaled(-1, &vec![0; n])?)?,
            Expr::Bin(BinOp::Mul, a, b) => Poly::read(a, names)?.times(&Poly::read(b, names)?)?,
            Expr::Bin(BinOp::Pow, a, k) => match **k {
                Expr::Num(k) if k.fract() == 0.0 && (0.0..=12.0).contains(&k) => {
                    let a = Poly::read(a, names)?;
                    (0..k as usize).try_fold(Poly::constant(1, n), |p, _| p.times(&a))?
                }
                _ => return None,
            },
            _ => return None,
        })
    }

    fn plus(&self, o: &Poly) -> Option<Poly> {
        let mut out = self.clone();
        for (m, c) in &o.0 {
            let v = out.0.get(m).copied().unwrap_or(0).checked_add(*c)?;
            if v == 0 {
                out.0.remove(m);
            } else {
                out.0.insert(m.clone(), v);
            }
        }
        Some(out)
    }

    /// 単項式 $c\,x^m$ を掛ける
    fn scaled(&self, c: i128, m: &[u32]) -> Option<Poly> {
        let mut out = Poly::default();
        let d: u32 = m.iter().sum();
        for ((deg, e), v) in &self.0 {
            let v = v.checked_mul(c)?;
            if v != 0 {
                out.0.insert((deg + d, e.iter().zip(m).map(|(a, b)| a + b).collect()), v);
            }
        }
        Some(out)
    }

    fn times(&self, o: &Poly) -> Option<Poly> {
        o.0.iter().try_fold(Poly::default(), |out, ((_, m), c)| out.plus(&self.scaled(*c, m)?))
    }

    /// 変数 1 つの多項式の、低い次数からの（次数, 係数）
    pub(crate) fn terms_of_one(&self) -> Vec<(u32, i128)> {
        self.0.iter().map(|((d, _), c)| (*d, *c)).collect()
    }

    fn lead(&self) -> Option<(&Vec<u32>, i128)> {
        self.0.last_key_value().map(|((_, m), c)| (m, *c))
    }

    /// 数だけなら、その数
    fn number(&self) -> Option<i128> {
        match self.lead() {
            None => Some(0),
            Some((m, c)) => m.iter().all(|k| *k == 0).then_some(c),
        }
    }

    pub(crate) fn at(&self, x: i128) -> Option<i128> {
        self.0.iter().try_fold(0i128, |s, ((_, m), c)| s.checked_add(m.iter().try_fold(*c, |t, k| t.checked_mul(x.checked_pow(*k)?))?))
    }

    /// 余り $p(r)\bmod m$（0 以上）
    fn modulo(&self, r: i128, m: i128) -> i128 {
        self.0.iter().fold(0, |s, ((_, e), c)| {
            let power = e.iter().fold(1i128, |t, k| (0..*k).fold(t, |t, _| t * (r % m) % m));
            (s + (c % m) * power).rem_euclid(m)
        })
    }

    fn expr(&self, names: &[String]) -> Expr {
        let mut out: Option<Expr> = None;
        for ((_, m), c) in self.0.iter().rev() {
            let mut t = Expr::Num(*c as f64);
            for (name, k) in names.iter().zip(m).filter(|t| *t.1 > 0) {
                let v = Expr::Var(name.clone());
                let p = if *k == 1 { v } else { Expr::Bin(BinOp::Pow, Box::new(v), Box::new(Expr::Num(f64::from(*k)))) };
                t = crate::diff::mul(t, p);
            }
            out = Some(match out {
                None => t,
                Some(o) => crate::diff::add(o, t),
            });
        }
        out.unwrap_or(Expr::Num(0.0))
    }
}

fn gcd(a: i128, b: i128) -> i128 {
    let (mut a, mut b) = (a.abs(), b.abs());
    while b != 0 {
        (a, b) = (b, a % b);
    }
    a
}

/// 互除法で簡単にした多項式の並び（最大公約数は同じ）。ほかの多項式の先頭の項で割れる項は、係数を余りに下げる
pub(crate) fn reduced(mut list: Vec<Poly>, n: usize) -> Option<Vec<Poly>> {
    for _ in 0..STEPS {
        // 符号をそろえ、0 と同じものを除く。数はまとめて 1 つに
        let mut number = 0;
        let mut rest: Vec<Poly> = Vec::new();
        for p in list {
            match p.number() {
                Some(c) => number = gcd(number, c),
                None => rest.push(if p.lead()?.1 < 0 { p.scaled(-1, &vec![0; n])? } else { p }),
            }
        }
        if number != 0 {
            // 係数を数で割った余りに
            for p in &mut rest {
                p.0.values_mut().for_each(|c| *c = c.rem_euclid(number));
                p.0.retain(|_, c| *c != 0);
            }
        }
        rest.retain(|p| p.lead().is_some());
        if rest.iter().any(|p| p.number().is_some()) {
            rest.push(Poly::constant(number, n));
            list = rest;
            continue;
        }
        rest.sort();
        rest.dedup();
        // 先頭の項どうしで 1 段
        let mut step = None;
        'find: for i in 0..rest.len() {
            for j in 0..rest.len() {
                let (b, d) = rest[j].lead()?;
                // どの項の係数も、割れる先頭の項の係数より小さく（0 以上に）
                let hit = rest[i].0.iter().rev().find(|((_, a), c)| i != j && a.iter().zip(b).all(|(a, b)| a >= b) && c.div_euclid(d) != 0);
                if let Some(((_, a), c)) = hit {
                    let shift: Vec<u32> = a.iter().zip(b).map(|(a, b)| a - b).collect();
                    step = Some((i, rest[i].plus(&rest[j].scaled(-c.div_euclid(d), &shift)?)?));
                    break 'find;
                }
            }
        }
        match step {
            Some((i, p)) => {
                rest[i] = p;
                rest.push(Poly::constant(number, n));
                list = rest;
            }
            None => {
                if number != 0 {
                    rest.push(Poly::constant(number, n));
                }
                return Some(rest);
            }
        }
    }
    None
}

/// 入れ子の最大公約数を、1 つの並びに
fn flat<'a>(args: &'a [Expr], out: &mut Vec<&'a Expr>) {
    for a in args {
        match a {
            Expr::Call(Func::Gcd, inner) => flat(inner, out),
            a => out.push(a),
        }
    }
}

/// 最大公約数の節を、互除法の後の形に。`positive` なら、最小公倍数も $\frac{\lvert ab\rvert}{\gcd(a,b)}$ に
pub(crate) fn simplified(e: &Expr, names: &[String], positive: bool) -> Option<Expr> {
    let abs = |e: Expr| Expr::Call(Func::Abs, vec![e]);
    match e {
        Expr::Call(Func::Gcd, args) => {
            let mut all = Vec::new();
            flat(args, &mut all);
            let list = all.iter().map(|a| Poly::read(a, names)).collect::<Option<Vec<_>>>()?;
            let list = reduced(list, names.len())?;
            Some(match list.as_slice() {
                [] => Expr::Num(0.0),
                [p] => match p.number() {
                    Some(c) => Expr::Num(c as f64),
                    None => abs(p.expr(names)),
                },
                list if list.last().and_then(Poly::number) == Some(1) => Expr::Num(1.0),
                list => Expr::Call(Func::Gcd, list.iter().map(|p| p.expr(names)).collect()),
            })
        }
        Expr::Call(Func::Lcm, args) if positive && args.len() == 2 => {
            let product = Expr::Bin(BinOp::Mul, Box::new(args[0].clone()), Box::new(args[1].clone()));
            let g = simplified(&Expr::Call(Func::Gcd, args.clone()), names, positive)?;
            Some(crate::diff::div(abs(product), g))
        }
        _ => None,
    }
}

/// $n=r$（余り M）での、周期のある節の値。周期の数 c は `periods` に足す
fn settle(e: &Expr, names: &[String], r: i128, periods: &Cell<Option<i128>>) -> Option<Expr> {
    let note = |c: i128| {
        periods.set(periods.get().and_then(|m| (m / gcd(m, c)).checked_mul(c)).filter(|m| *m <= CLASSES));
    };
    match e {
        Expr::Call(Func::Gcd, args) => {
            let list = args.iter().map(|a| Poly::read(a, names)).collect::<Option<Vec<_>>>()?;
            let c = list.iter().filter_map(Poly::number).fold(0, gcd);
            if c == 0 {
                return None;
            }
            note(c);
            Some(Expr::Num(list.iter().fold(c, |g, p| gcd(g, p.modulo(r, c))) as f64))
        }
        Expr::Call(Func::Mod, args) => {
            let [a, m] = args.as_slice() else { return None };
            let m = Poly::read(&crate::diff::mul(m.clone(), Expr::Num(1.0)), names)?.number().filter(|m| *m > 0)?;
            let p = Poly::read(a, names)?;
            note(m);
            Some(Expr::Num(p.modulo(r, m) as f64))
        }
        _ => None,
    }
}

fn has(f: &Formula, wanted: &[Func]) -> bool {
    let found = Cell::new(false);
    let _ = f.rewrite_exprs(&|e| {
        found.set(found.get() || matches!(e, Expr::Call(g, _) if wanted.contains(g)));
        None
    });
    found.get()
}

/// 整数を動く量化の並び（外から）と、量化の無い中身
fn opened(f: &Formula) -> Option<(Vec<(bool, String, SetE)>, &Formula)> {
    let mut out = Vec::new();
    let mut g = f;
    while let Formula::Quant { exists, var, range, body } = g {
        let range = range.as_deref()?;
        if !matches!(range, SetE::Numbers('ℤ' | 'ℕ' | 'Z' | 'N')) {
            return None;
        }
        out.push((*exists, var.clone(), range.clone()));
        g = body;
    }
    (!out.is_empty() && !quantified(g)).then_some((out, g))
}

fn wrap(quants: &[(bool, String, SetE)], body: Formula) -> Formula {
    quants.iter().rev().fold(body, |b, (exists, var, range)| Formula::Quant { exists: *exists, var: var.clone(), range: Some(Box::new(range.clone())), body: Box::new(b) })
}

fn told(f: &Formula, params: &Params) -> Option<bool> {
    match remembered(f, params)?.answer {
        Answer::Known(t, _) => Some(t),
        Answer::Open { .. } => None,
    }
}

/// 今までの判定で決まらなかった文の真偽
pub(super) fn decide(f: &Formula, params: &Params) -> Option<bool> {
    if !has(f, &[Func::Gcd, Func::Lcm]) {
        return None;
    }
    let (quants, body) = opened(f)?;
    let names: Vec<String> = quants.iter().map(|q| q.1.clone()).collect();
    let positive = quants.iter().all(|q| matches!(q.2, SetE::Numbers('ℕ' | 'N')));
    let body = body.rewrite_exprs(&|e| simplified(e, &names, positive));
    if !has(&body, &[Func::Gcd, Func::Lcm]) {
        if let Some(t) = told(&wrap(&quants, body.clone()), params) {
            return Some(t);
        }
    }
    if let [(exists, n, range)] = quants.as_slice() {
        return by_classes(*exists, n, range, &body, params);
    }
    // 最大公約数を、0 以上の整数の文字に
    if quants.iter().any(|q| q.0) || has(&body, &[Func::Lcm]) {
        return None;
    }
    let found = std::cell::RefCell::new(Vec::<Expr>::new());
    let letter = |k: usize| format!("g′{k}");
    let body = body.rewrite_exprs(&|e| {
        matches!(e, Expr::Call(Func::Gcd, _)).then(|| {
            let mut v = found.borrow_mut();
            let k = v.iter().position(|g| g == e).unwrap_or_else(|| {
                v.push(e.clone());
                v.len() - 1
            });
            Expr::Var(letter(k))
        })
    });
    let count = found.borrow().len();
    if count == 0 || count > 3 {
        return None;
    }
    let mut all = quants.clone();
    // 引数が全部 1 以上なら、最大公約数も 1 以上
    let (range, floor) = (SetE::Numbers('ℤ'), if positive { 1.0 } else { 0.0 });
    all.extend((0..count).map(|k| (false, letter(k), range.clone())));
    let given = (0..count).map(|k| Formula::Chain(Chain { exprs: vec![Expr::Num(floor), Expr::Var(letter(k))], rels: vec![Rel::Le], pos: vec![0; 2] })).collect();
    let f = wrap(&all, Formula::Implies(Box::new(Formula::And(given)), Box::new(body)));
    (told(&f, params) == Some(true)).then_some(true)
}

/// 周期のある節だけが残ったときの、周期と、余り r での中身
pub(crate) fn classes(body: &Formula, n: &str) -> Option<(i128, impl Fn(i128) -> Formula)> {
    let names = vec![n.to_string()];
    let period = Cell::new(Some(1));
    let _ = body.rewrite_exprs(&|e| settle(e, &names, 0, &period));
    let period = period.get()?;
    let at = {
        let body = body.clone();
        move |r: i128| {
            let unused = Cell::new(Some(1));
            // 余りの法が最大公約数の形 $12\bmod\gcd(n,12)$ は、先に中を数にしてから
            let once = body.rewrite_exprs(&|e| settle(e, &names, r, &unused));
            once.rewrite_exprs(&|e| match e {
                Expr::Call(Func::Mod, a) => match a.as_slice() {
                    [Expr::Num(a), Expr::Num(m)] if *m > 0.0 => Some(Expr::Num(a.rem_euclid(*m))),
                    _ => None,
                },
                _ => None,
            })
        }
    };
    (!has(&at(0), &[Func::Gcd, Func::Lcm, Func::Mod])).then_some((period, at))
}

fn by_classes(exists: bool, n: &str, range: &SetE, body: &Formula, params: &Params) -> Option<bool> {
    let (period, at) = classes(body, n)?;
    let k = "k′";
    let mut all = true;
    for r in 0..period {
        let place = crate::diff::add(crate::diff::mul(Expr::Num(period as f64), Expr::Var(k.into())), Expr::Num(r as f64));
        let body = substitute(&at(r), &|v| (v == n).then(|| place.clone()));
        // n = Mk + r が範囲（ℕ は 1 から）に入る k だけ
        let inside = match range {
            SetE::Numbers('ℕ' | 'N') => Formula::Chain(Chain { exprs: vec![Expr::Num(1.0), place.clone()], rels: vec![Rel::Le], pos: vec![0; 2] }),
            _ => Formula::True,
        };
        let body = match (exists, inside) {
            (_, Formula::True) => body,
            (true, i) => Formula::And(vec![i, body]),
            (false, i) => Formula::Implies(Box::new(i), Box::new(body)),
        };
        let f = Formula::Quant { exists, var: k.into(), range: Some(Box::new(SetE::Numbers('ℤ'))), body: Box::new(body) };
        match told(&f, params) {
            Some(t) if t == exists => return Some(t),
            Some(_) => {}
            None => all = false,
        }
    }
    all.then_some(!exists)
}
