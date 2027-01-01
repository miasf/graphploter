//! 指数・対数の等式を条件にした等式: $2^a=5^b=10$ の下の $\frac1a+\frac1b=1$、$\log_{10}2=a,\ \log_{10}3=b$ の下の $\log_{10}12=2a+b$、
//! $a^{\frac12}+a^{-\frac12}=3$ の下の $a+a^{-1}=7$、$a^x+a^{-x}=3$ の下の $a^{2x}+a^{-2x}=7$。
//!
//! - 底が数で、指数に文字のある等式（[`logs`]）: 両辺の対数を取って、素数の対数 $\ln2,\ln3,\dots$ を係数とする 1 次式に。条件を文字について解いて主張へ入れ、
//!   差が恒等的に 0 なら真。文字が残らず、差の数値が 0 からはっきり離れていれば偽
//! - 底が文字の累乗（[`powers`]）: $u=a^{\frac xd}$ と置いた多項式の等式として、[`super::coefficients::settle`] で決める。底の文字は正の数と読む

use std::cell::RefCell;
use std::collections::BTreeMap;

use super::chance::poly::{Frac, Key, Poly};
use super::coefficients::{by_degree, constant, settle, Truth};
use super::{Read, Sheet};
use crate::derivatives::{answer, Answer};
use crate::exact::num::{as_int, rat_of_literal, Int, Rat};
use crate::functions::Func;
use crate::parser::{parse, BinOp, Constant, Expr};
use crate::views::set_of_sets::split;

fn one() -> Frac {
    Frac::of(Poly::num(Rat::ONE))
}

/// 値を決めていない文字か。大文字は行列・集合のことが多いので読まない
fn free(n: &str, sheet: &Sheet) -> bool {
    let plain = n.chars().count() == 1 && n.starts_with(|c: char| c.is_ascii_lowercase()) && !matches!(n, "e" | "i") || super::given_equations::letter(n);
    // f(x)=e^x の行があれば、f は関数
    let function = sheet.lines.iter().any(|l| crate::parser::definition_head(l.trim()).is_some_and(|h| h.0 == n && !h.1.is_empty()));
    plain && !function && !sheet.params.contains_key(n) && !crate::expand::is_defined(n)
}

/// 正の分数の対数を、素数の対数の文字 `#L2`… の和に
fn log_of(r: &Rat) -> Option<Poly> {
    let mut out = Poly::num(Rat::ZERO);
    for (n, sign) in [(r.numerator().clone(), 1), (Int::from(r.denominator().clone()), -1)] {
        let mut n: u64 = n.try_into().ok().filter(|n| (1..1_000_000_000).contains(n))?;
        let mut p = 2u64;
        while n > 1 {
            if p * p > n {
                p = n;
            }
            while n % p == 0 {
                out = out.add(&Poly::var(&format!("#L{p}")).scale(&Rat::from(sign)));
                n /= p;
            }
            p += 1;
        }
    }
    Some(out)
}

/// 数だけの式
fn plain(e: &Expr) -> Option<Rat> {
    let f = super::chance::poly::read(e, &|_| None)?;
    Some(constant(&f.0)? / constant(&f.1)?)
}

struct Logs<'a> {
    sheet: &'a Sheet<'a>,
}

impl Logs<'_> {
    /// 四則と対数の式の値
    fn value(&self, e: &Expr) -> Option<Frac> {
        Some(match e {
            Expr::Num(v) => Frac::of(Poly::num(rat_of_literal(*v)?)),
            Expr::Var(n) if free(n, self.sheet) && !matches!(n.as_str(), "x" | "y" | "z") => Frac::of(Poly::var(n)),
            Expr::Neg(a) => self.value(a)?.neg(),
            Expr::Bin(BinOp::Add, a, b) => self.value(a)?.add(&self.value(b)?)?,
            Expr::Bin(BinOp::Sub, a, b) => self.value(a)?.sub(&self.value(b)?)?,
            Expr::Bin(BinOp::Mul, a, b) => self.value(a)?.mul(&self.value(b)?)?,
            Expr::Bin(BinOp::Div, a, b) => self.value(a)?.div(&self.value(b)?)?,
            Expr::Bin(BinOp::Pow, a, b) => {
                let n: i64 = as_int(&plain(b)?)?.try_into().ok().filter(|n: &i64| (1..=6).contains(n))?;
                self.value(a)?.pow(n as u32)?
            }
            Expr::Call(Func::Ln, v) => match v.as_slice() {
                [a] => self.log(a)?,
                _ => return None,
            },
            Expr::Call(Func::Log10, v) => match v.as_slice() {
                [a] => self.log(a)?.div(&Frac::of(log_of(&Rat::from(10))?))?,
                _ => return None,
            },
            Expr::Op { op, args } if op == "logbase" => match args.as_slice() {
                [b, a] => self.log(a)?.div(&self.log(b)?)?,
                _ => return None,
            },
            _ => return None,
        })
    }

    /// 正の数の積・累乗だけの式の対数
    fn log(&self, e: &Expr) -> Option<Frac> {
        if let Some(r) = plain(e) {
            return (r > Rat::ZERO).then(|| log_of(&r)).flatten().map(Frac::of);
        }
        match e {
            // 底・真数の文字 a の対数は、1 つの文字 `@a`（底にするときは 0 でない）
            Expr::Var(n) if free(n, self.sheet) && !matches!(n.as_str(), "x" | "y" | "z") => Some(Frac::of(Poly::var(&format!("@{n}")))),
            Expr::Bin(BinOp::Mul, a, b) => self.log(a)?.add(&self.log(b)?),
            Expr::Bin(BinOp::Div, a, b) => self.log(a)?.sub(&self.log(b)?),
            Expr::Bin(BinOp::Pow, a, b) => self.log(a)?.mul(&self.value(b)?),
            Expr::Call(Func::Sqrt, v) => self.log(v.first()?)?.mul(&Frac::of(Poly::num(Rat::ONE / Rat::from(2)))),
            _ => None,
        }
    }

    /// 等式の差。四則と対数の式か、両辺とも正の数の累乗の積
    fn gap(&self, l: &str, r: &str) -> Option<Frac> {
        let (l, r) = (parse(l).ok()?, parse(r).ok()?);
        match (self.value(&l), self.value(&r)) {
            (Some(a), Some(b)) => a.sub(&b),
            _ => self.log(&l)?.sub(&self.log(&r)?),
        }
    }
}

const MARKS: [char; 19] = [';', '∀', '∃', '⦃', '⟦', '[', '∈', '<', '>', '≤', '≥', '∣', '⇒', '⇔', '∧', '∨', '\'', '|', '∞'];

/// 等式の並び $2^a=5^b=10$ の、隣どうしの両辺
fn pairs(row: &str) -> Option<Vec<(String, String)>> {
    if !row.contains('=') || row.contains(MARKS) || row.contains(['≠', '_']) || super::given_equations::applied(row) || row.replace("@logbase(", "").contains('@') {
        return None;
    }
    let sides = split(row, |c| c == '=');
    Some(sides.windows(2).map(|w| (w[0].to_string(), w[1].to_string())).collect())
}

/// 上の行の等式
fn above<'a>(t: &str, sheet: &'a Sheet) -> Vec<&'a str> {
    let end = sheet.lines.iter().position(|l| l.trim() == t).unwrap_or(sheet.lines.len());
    sheet.lines[..end].iter().map(|l| l.trim()).filter(|l| *l != t).collect()
}

fn moving(p: &Poly) -> Vec<String> {
    p.letters().into_iter().filter(|n| !n.starts_with('#')).collect()
}

fn number(p: &Poly) -> Option<f64> {
    let mut sum = 0.0;
    for (k, c) in &p.0 {
        let mut t = c.to_f64().value();
        for (n, e) in k {
            t *= n.strip_prefix("#L")?.parse::<f64>().ok()?.ln().powi(*e as i32);
        }
        sum += t;
    }
    Some(sum)
}

/// 分数式へ、文字の代わりの分数式を入れる
fn put(p: &Poly, n: &str, by: &Frac) -> Option<Frac> {
    let parts = by_degree(p, n);
    let mut out = Frac::of(Poly::num(Rat::ZERO));
    for c in parts.iter().rev() {
        out = out.mul(by)?.add(&Frac::of(c.clone()))?;
    }
    Some(out)
}

fn put_all(f: &Frac, n: &str, by: &Frac) -> Option<Frac> {
    put(&f.0, n, by)?.div(&put(&f.1, n, by)?)
}

fn shown(names: &[String]) -> String {
    names.iter().map(|n| crate::expand::screen_name(n)).collect::<Vec<_>>().join("、")
}

/// 底が数の指数・対数の等式
fn logs(t: &str, sheet: &Sheet) -> Option<String> {
    let reader = Logs { sheet };
    let own = pairs(t)?;
    let [(l, r)] = own.as_slice() else { return None };
    let mut own = reader.gap(l, r)?;
    let mut letters = [moving(&own.0), moving(&own.1)].concat();
    if letters.is_empty() {
        return None;
    }
    let mut rows: Vec<(&str, Vec<Frac>)> = Vec::new();
    for l in above(t, sheet) {
        let Some(all) = pairs(l) else { continue };
        if let Some(all) = all.iter().map(|(a, b)| reader.gap(a, b)).collect::<Option<Vec<_>>>() {
            rows.push((l, all));
        }
    }
    let mut used = vec![false; rows.len()];
    while let Some(k) = (0..rows.len()).find(|&k| !used[k] && rows[k].1.iter().any(|f| moving(&f.0).iter().any(|n| letters.contains(n)))) {
        used[k] = true;
        letters.extend(rows[k].1.iter().flat_map(|f| [moving(&f.0), moving(&f.1)].concat()));
    }
    letters.sort();
    letters.dedup();
    let given: Vec<&(&str, Vec<Frac>)> = rows.iter().zip(&used).filter(|(_, u)| **u).map(|(r, _)| r).collect();
    // 対数・指数のある条件が 1 つも無ければ、四則の段で
    let special = |l: &str| l.contains("log") || l.contains("ln") || crate::generic::Scan::new(l).is_some_and(|_| parse_powers(l));
    if given.is_empty() || !given.iter().any(|g| special(g.0)) {
        return None;
    }
    // c=2 のような、値を決める行
    if matches!(parse(l), Ok(Expr::Var(_))) && parse(r).is_ok_and(|e| matches!(e, Expr::Num(_))) {
        return None;
    }
    let rows = given.len();
    let mut eqs: Vec<Frac> = given.iter().flat_map(|g| g.1.iter().cloned()).collect();
    let fixed = |p: &Poly| moving(p).is_empty() && number(p).is_some_and(|v| v.abs() > 1e-9);
    // 割ってよい係数: 数か、分母にある対数 @a だけの項に、数を掛けたもの
    let based: Vec<String> = eqs.iter().chain([&own]).flat_map(|f| f.1.letters()).filter(|n| n.starts_with('@')).collect();
    let divides = |p: &Poly| {
        let strip = |k: &Key| k.iter().filter(|(n, _)| !n.starts_with('#')).map(|(n, e)| (n.clone(), *e)).collect::<Key>();
        let keys: Vec<Key> = p.0.keys().map(strip).collect();
        let rest = Poly(p.0.iter().map(|(k, c)| (k.iter().filter(|(n, _)| n.starts_with('#')).map(|(n, e)| (n.clone(), *e)).collect(), c.clone())).collect());
        keys.first().is_some_and(|f| keys.iter().all(|k| k == f) && f.keys().all(|n| based.contains(n))) && fixed(&rest)
    };
    let clash = || Some(answer(Answer { kind: format!("上の行の等式を同時に満たす {} の値がありません", shown(&letters)), latex: String::new() }));
    loop {
        // 残った等式が、文字の無い等式なら、成り立つか
        for f in &eqs {
            if moving(&f.0).is_empty() && !f.0.is_zero() {
                return if fixed(&f.0) { clash() } else { None };
            }
        }
        eqs.retain(|f| !f.0.is_zero());
        let found = eqs.iter().enumerate().find_map(|(k, f)| {
            moving(&f.0).into_iter().rev().find_map(|n| match by_degree(&f.0, &n).as_slice() {
                [r, c] if divides(c) => Some((k, n, Frac(r.scale(&-Rat::ONE), c.clone()))),
                _ => None,
            })
        });
        let Some((k, n, by)) = found else { break };
        eqs.remove(k);
        eqs = eqs.iter().map(|f| put_all(f, &n, &by)).collect::<Option<_>>()?;
        own = put_all(&own, &n, &by)?;
    }
    if !eqs.is_empty() {
        return None;
    }
    let count = if rows == 1 { "上の行の等式".to_string() } else { format!("上の {rows} つの等式") };
    letters.iter_mut().for_each(|n| *n = n.trim_start_matches('@').to_string());
    letters.sort();
    letters.dedup();
    let list = shown(&letters);
    let kind = if own.0.is_zero() {
        format!("成り立つ（真）。{count}を満たす、どの {list} でも（両辺の対数を取って確かめました）")
    } else {
        let keys: Vec<Key> = own.0 .0.keys().map(|k| k.iter().filter(|(n, _)| !n.starts_with('#')).map(|(n, e)| (n.clone(), *e)).collect()).collect();
        // 0 でないと分かる文字（分母にある文字）の 1 つの項だけなら
        let nonzero = |n: &String| !own.1 .0.is_empty() && own.1 .0.keys().all(|k| k.contains_key(n));
        if !keys.iter().all(|k| *k == keys[0] && k.keys().all(nonzero)) {
            return None;
        }
        let rest = Poly(own.0 .0.iter().map(|(k, c)| (k.iter().filter(|(n, _)| n.starts_with('#')).map(|(n, e)| (n.clone(), *e)).collect(), c.clone())).collect());
        if !fixed(&rest) {
            return None;
        }
        format!("成り立たない（偽）。{count}を満たす {list} では、決して成り立ちません（両辺の対数を取って確かめました）")
    };
    Some(answer(Answer { kind, latex: String::new() }))
}

/// 指数に文字か分数のある累乗があるか
fn parse_powers(row: &str) -> bool {
    row.split('=').any(|s| parse(s).is_ok_and(|e| special_power(&e)))
}

fn special_power(e: &Expr) -> bool {
    let hit = std::cell::Cell::new(false);
    e.rewrite(&|x| {
        if let Expr::Bin(BinOp::Pow, _, n) = x {
            hit.set(hit.get() || plain(n).is_none_or(|r| as_int(&r).is_none()));
        }
        hit.set(hit.get() || matches!(x, Expr::Call(Func::Sqrt, v) if v.iter().all(|a| matches!(a, Expr::Var(_)))));
        None
    });
    hit.get()
}

/// 累乗を 1 つの文字に置く表: (底, 指数の単項式) → 指数の分母
struct Powers<'a> {
    sheet: &'a Sheet<'a>,
    units: RefCell<BTreeMap<(String, Key), Int>>,
}

impl Powers<'_> {
    /// 底の名前（文字か、素数）と、指数の倍数
    fn bases(&self, e: &Expr) -> Option<Vec<(String, Rat)>> {
        match e {
            Expr::Var(n) if free(n, self.sheet) => Some(vec![(n.clone(), Rat::ONE)]),
            Expr::Const(Constant::E) => Some(vec![("#e".into(), Rat::ONE)]),
            e => {
                let r = plain(e).filter(|r| *r > Rat::ZERO)?;
                Some(log_of(&r)?.0.iter().filter_map(|(k, c)| Some((k.keys().next()?.replace("#L", "#"), c.clone()))).collect())
            }
        }
    }

    fn exponent(&self, e: &Expr) -> Option<Poly> {
        let f = super::chance::poly::read(e, &|n| free(n, self.sheet).then(|| Frac::of(Poly::var(n))))?;
        Some(f.0.scale(&(Rat::ONE / constant(&f.1)?)))
    }

    /// 出てくる累乗の、指数の分母を集める
    fn collect(&self, e: &Expr) -> Option<()> {
        let bad = std::cell::Cell::new(false);
        e.rewrite(&|x| {
            let (base, n) = match x {
                Expr::Bin(BinOp::Pow, b, n) => (&**b, self.exponent(n)),
                Expr::Call(Func::Sqrt, v) if v.len() == 1 => (&v[0], Some(Poly::num(Rat::ONE / Rat::from(2)))),
                _ => return None,
            };
            let (Some(n), Some(bases)) = (n, self.bases(base)) else {
                // (a+b)^2 は、ふつうの累乗
                bad.set(bad.get() || !matches!(x, Expr::Bin(BinOp::Pow, _, n) if plain(n).is_some_and(|r| as_int(&r).is_some())));
                return None;
            };
            for (b, times) in bases {
                for (k, c) in &n.0 {
                    let d: Int = (c.clone() * times.clone()).denominator().clone().into();
                    let mut all = self.units.borrow_mut();
                    let u = all.entry((b.clone(), k.clone())).or_insert(Int::ONE);
                    let g = crate::exact::num::gcd(u, &d);
                    *u = &*u * &d / g;
                }
            }
            None
        });
        (!bad.get()).then_some(())
    }

    fn power(&self, bases: &[(String, Rat)], n: &Poly) -> Option<Frac> {
        let mut out = one();
        for (b, times) in bases {
            for (k, c) in &n.0 {
                let d = self.units.borrow().get(&(b.clone(), k.clone())).cloned().unwrap_or(Int::ONE);
                let e: i64 = as_int(&(c.clone() * times.clone() * Rat::from(d.clone())))?.try_into().ok().filter(|e: &i64| e.abs() <= 24)?;
                // 数の底の整数乗は、そのまま
                let unit = match b.strip_prefix('#').and_then(|p| p.parse::<i64>().ok()) {
                    Some(p) if k.is_empty() && d == Int::ONE => Frac::of(Poly::num(Rat::from(p))),
                    _ => Frac::of(Poly::var(&format!("#p{b}|{k:?}|{d}"))),
                };
                let whole = unit.pow(e.unsigned_abs() as u32)?;
                out = if e < 0 { out.div(&whole)? } else { out.mul(&whole)? };
            }
        }
        Some(out)
    }

    fn value(&self, e: &Expr) -> Option<Frac> {
        Some(match e {
            Expr::Num(v) => Frac::of(Poly::num(rat_of_literal(*v)?)),
            Expr::Var(n) => {
                free(n, self.sheet).then_some(())?;
                // 底にも使う文字は、その 1 乗
                let used = self.units.borrow().keys().any(|(b, _)| b == n);
                if used { self.power(&[(n.clone(), Rat::ONE)], &Poly::num(Rat::ONE))? } else { Frac::of(Poly::var(n)) }
            }
            Expr::Neg(a) => self.value(a)?.neg(),
            Expr::Bin(BinOp::Add, a, b) => self.value(a)?.add(&self.value(b)?)?,
            Expr::Bin(BinOp::Sub, a, b) => self.value(a)?.sub(&self.value(b)?)?,
            Expr::Bin(BinOp::Mul, a, b) => self.value(a)?.mul(&self.value(b)?)?,
            Expr::Bin(BinOp::Div, a, b) => self.value(a)?.div(&self.value(b)?)?,
            Expr::Bin(BinOp::Pow, a, b) => match self.bases(a) {
                Some(bases) => self.power(&bases, &self.exponent(b)?)?,
                None => {
                    let n: i64 = as_int(&plain(b)?)?.try_into().ok().filter(|n: &i64| n.abs() <= 8)?;
                    let p = self.value(a)?.pow(n.unsigned_abs() as u32)?;
                    if n < 0 { one().div(&p)? } else { p }
                }
            },
            Expr::Call(Func::Sqrt, v) if v.len() == 1 => self.power(&self.bases(&v[0])?, &Poly::num(Rat::ONE / Rat::from(2)))?,
            _ => return None,
        })
    }
}

/// 底が文字の累乗の等式
fn powers(t: &str, sheet: &Sheet) -> Option<String> {
    let own = pairs(t).filter(|p| p.len() == 1)?.remove(0);
    let read = |(l, r): &(String, String)| Some((parse(l).ok()?, parse(r).ok()?));
    let own = read(&own)?;
    let names = |p: &(Expr, Expr)| {
        let mut v = Vec::new();
        p.0.collect_vars(&mut v);
        p.1.collect_vars(&mut v);
        v
    };
    let mut letters = names(&own);
    // 座標だけの行は、図の行
    let solid = |v: &[String]| v.iter().all(|n| free(n, sheet)) && v.iter().any(|n| !matches!(n.as_str(), "x" | "y" | "z"));
    if !solid(&letters) {
        return None;
    }
    let rows: Vec<Vec<(Expr, Expr)>> = above(t, sheet).into_iter().filter_map(|l| pairs(l)?.iter().map(read).collect::<Option<Vec<_>>>()).filter(|r| r.iter().any(|p| solid(&names(p)))).collect();
    let mut used = vec![false; rows.len()];
    while let Some(k) = (0..rows.len()).find(|&k| !used[k] && rows[k].iter().any(|p| names(p).iter().any(|n| letters.contains(n)))) {
        used[k] = true;
        letters.extend(rows[k].iter().flat_map(&names));
    }
    letters.sort();
    letters.dedup();
    let given: Vec<&(Expr, Expr)> = rows.iter().zip(&used).filter(|(_, u)| **u).flat_map(|(r, _)| r).collect();
    if given.is_empty() || !given.iter().copied().chain([&own]).any(|(l, r)| special_power(l) || special_power(r)) {
        return None;
    }
    // c=a+b・c=3 のように名前を決める行だけなら、右辺に開く道で
    if given.iter().all(|(l, _)| matches!(l, Expr::Var(_))) || matches!(&own, (Expr::Var(_), Expr::Num(_))) {
        return None;
    }
    let table = Powers { sheet, units: RefCell::new(BTreeMap::new()) };
    for (l, r) in given.iter().copied().chain([&own]) {
        table.collect(l)?;
        table.collect(r)?;
    }
    // 底に使う文字が、指数にも出るなら読まない（a^a）
    let bases: Vec<String> = table.units.borrow().keys().map(|k| k.0.clone()).collect();
    if table.units.borrow().keys().any(|(_, k)| k.keys().any(|n| bases.contains(n))) {
        return None;
    }
    // 1 乗の a も同じ単位で数える
    for b in bases.iter().filter(|b| !b.starts_with('#')) {
        table.units.borrow_mut().entry((b.clone(), Key::new())).or_insert(Int::ONE);
    }
    let gap = |(l, r): &(Expr, Expr)| table.value(l)?.sub(&table.value(r)?);
    let eqs: Vec<Frac> = given.iter().map(|p| gap(p)).collect::<Option<_>>()?;
    let own = gap(&own)?;
    let mut nonzero: Vec<Poly> = eqs.iter().map(|f| f.1.clone()).collect();
    for p in eqs.iter().flat_map(|f| [&f.0, &f.1]).chain([&own.0, &own.1]) {
        for n in p.letters().into_iter().filter(|n| n.starts_with("#p")) {
            let v = Poly::var(&n);
            if !nonzero.contains(&v) {
                nonzero.push(v);
            }
        }
    }
    let eqs: Vec<Poly> = eqs.into_iter().map(|f| f.0).collect();
    // 単項式の分母は、累乗の文字が 0 でないことから分かる
    nonzero.retain(|p| p.0.len() > 1 || p.letters().len() == 1 && p.0.keys().all(|k| k.values().all(|e| *e == 1)));
    let list = shown(&letters);
    let count = if rows.len() == 1 { "上の行の等式".to_string() } else { format!("上の {} つの等式", used.iter().filter(|u| **u).count()) };
    let kind = match settle(&eqs, &nonzero, &own)? {
        Truth::True => format!("成り立つ（真）。{count}を満たす、どの {list} でも（累乗の底は正の数。同じ底の累乗を 1 つの文字に置いて確かめました）"),
        Truth::False => format!("成り立たない（偽）。{count}を満たす {list} では、決して成り立ちません（累乗の底は正の数）"),
        Truth::Depends | Truth::Clash => return None,
    };
    Some(answer(Answer { kind, latex: String::new() }))
}

pub(crate) fn read(line: &str, sheet: &Sheet, _: &mut Vec<String>) -> Read {
    let t = line.trim();
    if !t.contains('=') || !sheet.lines.iter().chain([&line.to_string()]).any(|l| l.contains('^') || l.contains("log") || l.contains("ln") || l.contains("sqrt(")) {
        return Ok(None);
    }
    Ok(logs(t, sheet).or_else(|| powers(t, sheet)))
}
