//! 代数的数を添えた体 $\mathbb Q(\sqrt[3]2)$・$\mathbb Q(\zeta_5)$・$\mathbb Q(\sqrt{2+\sqrt2})$ の行（計算は [`crate::exact::number_field`]）。
//!
//! | 書き方 | 読み |
//! |---|---|
//! | $[L:K]$・$\lvert\operatorname{Gal}(L/K)\rvert$・$d_K$・$N_{L/K}(a)$・$\operatorname{Tr}_{L/K}(a)$ | 数にして、等式を比べる。$a$ は文字の入った式 $a+b\sqrt[3]2$ でもよい |
//! | $\zeta_5+\zeta_5^{-1}=\frac{\sqrt5-1}2$・$\alpha=\sqrt[3]2$ の行の下の $\frac1{1+\alpha}=\frac{1-\alpha+\alpha^2}3$ | 代数的数の等式 |
//! | $\sqrt5\in\mathbb Q(\zeta_5)$・$K\subset L$・$K=L$・$K\cong L$・$K\cong\mathbb Q[x]/(f)$ | 体の中で |
//! | $\operatorname{Gal}(L/K)\cong S_3$ | 自己同型の合成の表を作り、右辺の群（[`crate::groups`]）と比べる |
//! | $a$ の最小多項式は $f$・$\operatorname{Irr}(a,\mathbb Q)=f$・$\mathcal O_K=\mathbb Z[a]$・$L/K$ はガロア拡大 | |
//!
//! $\zeta_n=e^{2\pi i/n}$、体の中の $\omega$ は $\zeta_3$。根号だけの数で済む行（$[\mathbb Q(\sqrt2,\sqrt3):\mathbb Q]$ など）は、今までの道（`views/numbers/extensions.rs`）が答える。
//! 文字 $L,K,\zeta_n$ のままの公式は [`super::field_letters`]

use std::collections::BTreeMap;

use super::chance::poly::{self, Frac, Key, Poly};
use super::{Read, Sheet};
use crate::derivatives::{answer, Answer};
use crate::exact::num::{rat_of_literal, Int, Rat};
use crate::exact::number_field::{cyclotomic, rational_root, whole, El, Id, Stuck, Sub, Tower};
use crate::exact::Budget;
use crate::functions::Func;
use crate::parser::{BinOp, Constant, Expr};
use crate::views::set_of_sets::{matching, split};
use num_complex::Complex64 as C;

/// 仕事の量の上限（1 秒ほど）
const WORK: u64 = 1_500_000;

/// 読まないか、断る理由
pub(super) enum No {
    Other,
    Say(String),
}

type Res<T> = Result<T, No>;

impl From<Stuck> for No {
    fn from(s: Stuck) -> No {
        match s {
            Stuck::Time => No::Say("計算が大きすぎます（添えた数の次数を小さくしてください）".into()),
            Stuck::Zero => No::Say("0 で割る所があります".into()),
        }
    }
}

pub(super) fn tight(t: &str) -> String {
    t.chars().filter(|c| !c.is_whitespace()).collect()
}

/// 文字を残した数: 文字の単項式ごとの係数（$M$ の元）
type Val = BTreeMap<Key, El>;

/// 行の中の数・体を読む
pub(super) struct Page<'a, 'b> {
    /// 決めた名前と右辺
    names: BTreeMap<String, String>,
    sheet: &'a Sheet<'a>,
    m: Tower<'b>,
    /// 添えた数（式の書き方ごと）
    held: BTreeMap<String, Id>,
    pub used: Vec<String>,
    /// 体の中の文字 ω を 1 の 3 乗根と読んだか
    pub omega: bool,
    pub notes: Vec<String>,
}

/// 名前の鍵（波括弧を外す）
fn key(t: &str) -> String {
    tight(t).trim_matches(['{', '}']).to_string()
}

/// 名前を決めた行: 体・代数的数・ガロア群
pub(super) fn names(sheet: &Sheet, own: &str) -> BTreeMap<String, String> {
    let mut out = BTreeMap::new();
    // 画面では、α=1+√2 の行は小数の値（スライダー）と、書いた式で届く
    let written = sheet.params.keys().filter_map(|n| Some(format!("{n}={}", crate::exact::convert::written_text(n, sheet.params)?)));
    let lines: Vec<String> = written.chain(sheet.lines.iter().filter(|l| l.trim() != own).cloned()).collect();
    for l in &lines {
        let Some((h, r)) = l.split_once('=') else { continue };
        let (h, r) = (key(h), r.trim());
        let letter = h.len() == 1 && h.starts_with(|c: char| c.is_ascii_alphabetic()) || matches!(h.as_str(), "alpha" | "beta" | "gamma" | "delta" | "theta" | "eta" | "xi" | "zeta" | "omega" | "rho" | "epsilon" | "varepsilon" | "lambda" | "mu" | "tau");
        let root = ["surd", "sqrt", "{zeta}", "ℚ", "{Gal}", "^(((1)/(", "pi i"].iter().any(|w| r.contains(w));
        if letter && (root || ["cos", "sin"].iter().any(|w| r.contains(w)) && r.contains("pi")) && !r.contains(['=', '∈', '<', '>', '⇒', '⇔', '∧', '∨', '@', '⦃']) && !["x", "y", "z", "t"].contains(&h.as_str()) {
            out.entry(h).or_insert_with(|| r.to_string());
        }
    }
    out
}

/// 番号の範囲が数の和と積 $\sum_{k=0}^4\zeta_5^k$ を、項に開く
fn listed(e: &Expr) -> Option<Expr> {
    let failed = std::cell::Cell::new(false);
    let out = e.rewrite(&|e| {
        let Expr::Binder { op, var, args, body } = e else { return None };
        let (plus, [Expr::Num(a), Expr::Num(b)]) = (op == "sum", args.as_slice()) else { return None };
        if !plus && op != "prod" || a.fract() != 0.0 || b.fract() != 0.0 || b - a > 200.0 {
            return None;
        }
        let Some(body) = listed(body) else {
            failed.set(true);
            return None;
        };
        let (from, to) = (*a as i64, *b as i64);
        let one = |k: i64| body.substitute(&|n| (n == var).then_some(if k < 0 { Expr::Neg(Box::new(Expr::Num(-k as f64))) } else { Expr::Num(k as f64) }));
        Some((from..=to).map(one).reduce(|s, t| Expr::Bin(if plus { BinOp::Add } else { BinOp::Mul }, Box::new(s), Box::new(t))).unwrap_or(Expr::Num(if plus { 0.0 } else { 1.0 })))
    });
    (!failed.get()).then_some(out)
}

fn rat(n: i64) -> Rat {
    Rat::from(n)
}

/// `{zeta}_5`・`{zeta}_(12)` を、読める名前 `{nz5}` に
fn zetas(t: &str) -> String {
    let (mut out, mut rest) = (String::new(), t);
    while let Some(k) = rest.find("{zeta}_") {
        out += &rest[..k];
        let r = &rest[k + "{zeta}_".len()..];
        let (digits, left) = match r.strip_prefix('(').and_then(|r| r.split_once(')')) {
            Some((d, left)) => (d.trim(), left),
            None => r.split_at(r.find(|c: char| !c.is_ascii_digit()).unwrap_or(r.len())),
        };
        if digits.is_empty() || !digits.bytes().all(|b| b.is_ascii_digit()) {
            out += "{zeta}_";
            rest = r;
            continue;
        }
        out += &format!("({{nz{digits}}})");
        rest = left;
    }
    out + rest
}

/// $x$ が $q\pi$ なら $q$、$qi\pi$ なら（$q$, 真）
fn turn(e: &Expr) -> Option<(Rat, bool)> {
    let f = poly::read(&e.rewrite(&|e| match e {
        Expr::Const(Constant::Pi) => Some(Expr::Var("#pi".into())),
        Expr::Const(Constant::I) => Some(Expr::Var("#i".into())),
        _ => None,
    }), &|n| n.starts_with('#').then(|| Frac::of(Poly::var(n))))?;
    let d = f.1.eval(&|_| None)?;
    let (k, c) = f.0 .0.iter().next().filter(|_| f.0 .0.len() == 1)?;
    (k.get("#pi") == Some(&1) && k.values().all(|e| *e == 1)).then(|| (c.clone() / d, k.contains_key("#i")))
}

/// $e^{2\pi iq}$ の $(n,k)$: $\zeta_n^k$
fn order(q: &Rat) -> Option<(usize, i64)> {
    let n = usize::try_from(Int::from(q.denominator().clone())).ok()?;
    let k = i64::try_from(q.numerator().clone()).ok()?;
    Some((n, k.rem_euclid(n as i64)))
}

impl<'a, 'b> Page<'a, 'b> {
    pub fn new(sheet: &'a Sheet<'a>, own: &str, budget: &'b Budget) -> Page<'a, 'b> {
        Page { names: names(sheet, own), sheet, m: Tower::new(budget), held: BTreeMap::new(), used: Vec::new(), omega: false, notes: Vec::new() }
    }

    fn uses(&mut self, n: &str) {
        if !self.used.iter().any(|u| u == n) {
            self.used.push(n.into());
        }
    }

    /// 数の式を読み、決めた名前を開く
    fn expression(&mut self, t: &str, depth: usize) -> Res<Expr> {
        if depth > 12 {
            return Err(No::Other);
        }
        let e = crate::parser::parse(&zetas(t)).map_err(|_| No::Other)?;
        let mut free = Vec::new();
        e.collect_vars(&mut free);
        let mut by: BTreeMap<String, Expr> = BTreeMap::new();
        for n in free {
            let key = n.clone();
            if let Some(r) = self.names.get(&key).cloned() {
                if r.contains('ℚ') || r.contains("{Gal}") {
                    return Err(No::Other);
                }
                self.uses(&key);
                by.insert(n, self.expression(&r, depth + 1)?);
            } else if let Some(v) = self.sheet.params.get(&n) {
                // 丸めた小数を、正確な値と読まない
                if v.im != 0.0 || crate::belongs::is_rounded(v.re) {
                    return Err(No::Other);
                }
                self.uses(&key);
                by.insert(n, Expr::Num(v.re));
            }
        }
        listed(&e.substitute(&|n| by.get(n).cloned())).ok_or(No::Other)
    }

    fn cyclic(&mut self, n: usize) -> Res<Id> {
        let key = format!("nz{n}");
        if let Some(k) = self.held.get(&key) {
            return Ok(*k);
        }
        let p: Vec<El> = cyclotomic(n).into_iter().map(|c| self.m.number(Rat::from(c))).collect();
        let k = self.m.adjoin(&p, C::from_polar(1.0, std::f64::consts::TAU / n as f64))?;
        self.held.insert(key, k);
        Ok(k)
    }

    /// 式の中の、添える数の全部を添える
    fn prepare(&mut self, e: &Expr) -> Res<()> {
        let key = format!("{e:?}");
        match e {
            Expr::Num(_) => {}
            Expr::Const(Constant::I) => {
                self.cyclic(4)?;
            }
            Expr::Const(_) => return Err(No::Other),
            Expr::Var(n) => {
                if let Some(k) = n.strip_prefix("nz") {
                    let k = k.parse().ok().filter(|k| *k >= 1).ok_or(No::Other)?;
                    self.cyclic(k)?;
                }
            }
            Expr::Neg(a) => self.prepare(a)?,
            Expr::Bin(BinOp::Pow, a, b) => {
                if matches!(&**a, Expr::Const(Constant::E)) {
                    let (q, true) = turn(b).ok_or(No::Other)? else { return Err(No::Other) };
                    let (n, _) = order(&(q / rat(2))).ok_or(No::Other)?;
                    self.cyclic(n)?;
                    return Ok(());
                }
                self.prepare(a)?;
                let p = self.power(b)?;
                let d = usize::try_from(Int::from(p.denominator().clone())).map_err(|_| No::Other)?;
                if d > 1 {
                    self.rooted(a, d, false, key)?;
                }
            }
            Expr::Bin(_, a, b) => {
                self.prepare(a)?;
                self.prepare(b)?;
            }
            Expr::Call(Func::Sqrt, a) => {
                self.prepare(&a[0])?;
                self.rooted(&a[0], 2, false, key)?;
            }
            Expr::Call(Func::Surd, a) => {
                self.prepare(&a[0])?;
                let Expr::Num(n) = a[1] else { return Err(No::Other) };
                (n >= 2.0 && n.fract() == 0.0 && n <= 64.0).then_some(()).ok_or(No::Other)?;
                self.rooted(&a[0], n as usize, true, key)?;
            }
            Expr::Call(Func::Cos | Func::Sin, a) => {
                let (q, false) = turn(&a[0]).ok_or(No::Other)? else { return Err(No::Other) };
                let (n, _) = order(&(q / rat(2))).ok_or(No::Other)?;
                self.cyclic(n)?;
                if matches!(e, Expr::Call(Func::Sin, _)) {
                    self.cyclic(4)?;
                }
            }
            _ => return Err(No::Other),
        }
        Ok(())
    }

    /// 指数の有理数
    fn power(&mut self, e: &Expr) -> Res<Rat> {
        let f = poly::read(e, &|_| None).ok_or(No::Other)?;
        f.eval(&|_| None).ok_or(No::Other)
    }

    /// $\sqrt[n]a$ を添える。`real` なら、負の数の奇数乗根は実数のもの
    fn rooted(&mut self, a: &Expr, n: usize, real: bool, key: String) -> Res<()> {
        if self.held.contains_key(&key) {
            return Ok(());
        }
        let a = self.constant(a)?;
        if let Some(r) = Tower::rational(&a) {
            let odd = real && n % 2 == 1 && r < Rat::ZERO;
            let size = if odd { -r.clone() } else { r.clone() };
            if size == Rat::ZERO {
                let k = self.m.keep(self.m.number(Rat::ZERO));
                self.held.insert(key, k);
                return Ok(());
            }
            if let Some(v) = (size > Rat::ZERO).then(|| rational_root(&size, n)).flatten() {
                let k = self.m.keep(self.m.number(if odd { -v } else { v }));
                self.held.insert(key, k);
                return Ok(());
            }
        }
        let z = self.m.value(&a);
        let near = if real && n % 2 == 1 && z.im.abs() < 1e-9 * z.norm() && z.re < 0.0 { C::new(-(-z.re).powf(1.0 / n as f64), 0.0) } else if z.im.abs() < 1e-9 * z.norm() { C::new(z.re, 0.0).powf(1.0 / n as f64) } else { z.powf(1.0 / n as f64) };
        let mut p = vec![self.m.number(Rat::ZERO); n + 1];
        p[0] = self.m.scale(&a, &rat(-1));
        p[n] = self.m.one();
        let k = self.m.adjoin(&p, near)?;
        self.held.insert(key, k);
        Ok(())
    }

    fn constant(&self, e: &Expr) -> Res<El> {
        let v = self.val(e)?;
        match v.iter().next() {
            None => Ok(self.m.number(Rat::ZERO)),
            Some((k, x)) if v.len() == 1 && k.is_empty() => Ok(x.clone()),
            _ => Err(No::Other),
        }
    }

    fn times(&self, a: &Val, b: &Val) -> Res<Val> {
        let mut out = Val::new();
        for (k, x) in a {
            for (l, y) in b {
                let mut k = k.clone();
                l.iter().for_each(|(n, e)| *k.entry(n.clone()).or_insert(0) += e);
                let v = self.m.mul(x, y)?;
                let now = match out.get(&k) {
                    Some(w) => self.m.add(w, &v),
                    None => v,
                };
                out.insert(k, now);
            }
        }
        out.retain(|_, x| x.iter().any(|q| !q.is_zero()));
        Ok(out)
    }

    fn plus(&self, a: &Val, b: &Val, minus: bool) -> Val {
        let mut out = a.clone();
        for (k, y) in b {
            let y = if minus { self.m.scale(y, &rat(-1)) } else { y.clone() };
            let v = out.get(k).map_or(y.clone(), |x| self.m.add(x, &y));
            out.insert(k.clone(), v);
        }
        out.retain(|_, x| x.iter().any(|q| !q.is_zero()));
        out
    }

    fn just(&self, x: El) -> Val {
        if x.iter().all(Rat::is_zero) { Val::new() } else { Val::from([(Key::new(), x)]) }
    }

    /// 添え終えた数での、式の値
    fn val(&self, e: &Expr) -> Res<Val> {
        let held = |k: &str| self.held.get(k).map(|k| self.m.get(*k).clone()).ok_or(No::Other);
        let root = |q: &Rat| -> Res<El> {
            let (n, k) = order(q).ok_or(No::Other)?;
            Ok(self.m.power(&held(&format!("nz{n}"))?, k)?)
        };
        Ok(match e {
            Expr::Num(v) => self.just(self.m.number(rat_of_literal(*v).ok_or(No::Other)?)),
            Expr::Const(Constant::I) => self.just(held("nz4")?),
            Expr::Var(n) if n.starts_with("nz") => self.just(held(n)?),
            Expr::Var(n) => Val::from([(Key::from([(n.clone(), 1)]), self.m.one())]),
            Expr::Neg(a) => self.plus(&Val::new(), &self.val(a)?, true),
            Expr::Call(Func::Cos | Func::Sin, a) => {
                let (q, _) = turn(&a[0]).ok_or(No::Other)?;
                let z = root(&(q / rat(2)))?;
                let w = self.m.inverse(&z)?;
                let half = Rat::ONE / rat(2);
                if matches!(e, Expr::Call(Func::Cos, _)) {
                    self.just(self.m.scale(&self.m.add(&z, &w), &half))
                } else {
                    let low = self.m.inverse(&held("nz4")?)?;
                    self.just(self.m.scale(&self.m.mul(&self.m.sub(&z, &w), &low)?, &half))
                }
            }
            Expr::Call(Func::Sqrt | Func::Surd, _) => self.just(held(&format!("{e:?}"))?),
            Expr::Bin(op, a, b) => match op {
                BinOp::Add => self.plus(&self.val(a)?, &self.val(b)?, false),
                BinOp::Sub => self.plus(&self.val(a)?, &self.val(b)?, true),
                BinOp::Mul => self.times(&self.val(a)?, &self.val(b)?)?,
                BinOp::Div => {
                    let low = self.constant(b)?;
                    self.times(&self.val(a)?, &self.just(self.m.inverse(&low)?))?
                }
                BinOp::Pow => {
                    if matches!(&**a, Expr::Const(Constant::E)) {
                        let (q, _) = turn(b).ok_or(No::Other)?;
                        return Ok(self.just(root(&(q / rat(2)))?));
                    }
                    let f = poly::read(b, &|_| None).and_then(|f| f.eval(&|_| None)).ok_or(No::Other)?;
                    let d = i64::try_from(Int::from(f.denominator().clone())).map_err(|_| No::Other)?;
                    let n = i64::try_from(f.numerator().clone()).ok().filter(|n| n.abs() <= 400).ok_or(No::Other)?;
                    if d > 1 {
                        return Ok(self.just(self.m.power(&held(&format!("{e:?}"))?, n)?));
                    }
                    let v = self.val(a)?;
                    if n < 0 || v.keys().all(Key::is_empty) {
                        return Ok(self.just(self.m.power(&self.constant(a)?, n)?));
                    }
                    (0..n).try_fold(self.just(self.m.one()), |s, _| self.times(&s, &v))?
                }
            },
            _ => return Err(No::Other),
        })
    }

    /// 体の文 $\mathbb Q(a,b)$・名前・$\mathbb Q$ の、生成元の式。体でなければ None
    pub fn field(&mut self, t: &str) -> Res<Option<Vec<Expr>>> {
        let mut t = tight(t);
        while t.starts_with('(') && matching(&t) == Some(t.len() - 1) {
            t = t[1..t.len() - 1].to_string();
        }
        if let Some(r) = self.names.get(&key(&t)).filter(|r| r.contains('ℚ') && !r.contains("{Gal}")).cloned() {
            self.uses(&key(&t));
            return self.field(&r);
        }
        let Some(rest) = t.strip_prefix('ℚ') else { return Ok(None) };
        if rest.is_empty() {
            return Ok(Some(Vec::new()));
        }
        if matching(rest) != Some(rest.len() - 1) || !rest.starts_with('(') {
            return Ok(None);
        }
        let mut out = Vec::new();
        for g in split(&rest[1..rest.len() - 1], |c| c == ',') {
            // 体の中の ω は、決めていなければ 1 の 3 乗根
            let g = if g.contains("{omega}") && !self.names.contains_key("omega") && !self.sheet.params.contains_key("omega") {
                self.omega = true;
                g.replace("{omega}", "{zeta}_3")
            } else {
                g.to_string()
            };
            let e = self.expression(&g, 0)?;
            let mut free = Vec::new();
            e.collect_vars(&mut free);
            if free.iter().any(|n| !n.starts_with("nz")) {
                return Err(No::Other);
            }
            self.prepare(&e)?;
            out.push(e);
        }
        Ok(Some(out))
    }

    fn sub(&self, gens: &[Expr]) -> Res<Sub> {
        let gens = gens.iter().map(|g| self.constant(g)).collect::<Res<Vec<El>>>()?;
        Ok(self.m.sub_field(&gens)?)
    }

    /// 文字の入った $x$ の、$K$ の ℚ の上のトレースとノルム
    fn trace_norm(&self, x: &Val, k: &Sub, l: &Sub) -> Res<(Val, Val)> {
        if x.keys().all(Key::is_empty) {
            let x = x.values().next().cloned().unwrap_or_else(|| self.m.number(Rat::ZERO));
            let (t, n) = self.m.trace_norm(&x, k, l)?;
            return Ok((self.just(t), self.just(n)));
        }
        if l.degree() != 1 || k.degree() > 8 {
            return Err(No::Other);
        }
        // 文字ごとの係数を掛ける写像の行列を足す
        let n = k.degree();
        let mut a = vec![vec![Poly::num(Rat::ZERO); n]; n];
        for (key, c) in x {
            for (i, b) in k.basis.iter().enumerate() {
                let c = k.coordinates(&self.m.mul(c, b)?).ok_or(No::Other)?;
                for (j, q) in c.into_iter().enumerate().filter(|q| !q.1.is_zero()) {
                    a[i][j] = a[i][j].add(&Poly(BTreeMap::from([(key.clone(), q)])));
                }
            }
        }
        let trace = (0..n).fold(Poly::num(Rat::ZERO), |s, i| s.add(&a[i][i]));
        // 余因子展開（上の行から、使った列の組ごとに）
        let mut minors: BTreeMap<u32, Poly> = BTreeMap::from([(0, Poly::num(Rat::ONE))]);
        for row in &a {
            let mut next: BTreeMap<u32, Poly> = BTreeMap::new();
            for (set, v) in &minors {
                for (j, q) in row.iter().enumerate().filter(|(j, q)| set >> j & 1 == 0 && !q.is_zero()) {
                    let sign = if (set >> (j + 1)).count_ones() % 2 == 0 { Rat::ONE } else { -Rat::ONE };
                    let p = v.mul(q).ok_or(No::Other)?.scale(&sign);
                    let e = next.entry(set | 1 << j).or_insert_with(|| Poly::num(Rat::ZERO));
                    *e = e.add(&p);
                }
            }
            minors = next;
        }
        let det = minors.into_values().next().unwrap_or_else(|| Poly::num(Rat::ZERO));
        let lift = |p: Poly| p.0.into_iter().map(|(k, c)| (k, self.m.number(c))).collect();
        Ok((lift(trace), lift(det)))
    }

    /// 体 `k` だけを作り直したもの（自己同型・根を調べるため）
    fn alone(&self, gens: &[Expr]) -> Res<(Page<'a, 'b>, Vec<El>)> {
        let mut p = Page { names: BTreeMap::new(), sheet: self.sheet, m: Tower::new(self.m.budget()), held: BTreeMap::new(), used: Vec::new(), omega: false, notes: Vec::new() };
        for g in gens {
            p.prepare(g)?;
        }
        let els = gens.iter().map(|g| p.constant(g)).collect::<Res<Vec<El>>>()?;
        // 根号の中の数まで入れた体が、生成元の体より大きいことがある
        if p.m.sub_field(&els)?.degree() != p.m.degree() {
            let m = p.m.restricted(&els)?;
            p.m = m.0;
            return Ok((p, m.1));
        }
        Ok((p, els))
    }

    /// $\operatorname{Aut}(L/K)$ の元（$\theta$ の行き先）と、$L$
    fn galois(&self, l: &[Expr], k: &[Expr]) -> Res<(Page<'a, 'b>, Vec<El>)> {
        let (p, els) = self.alone(l)?;
        let mut all = p.m.automorphisms(&els)?;
        if !k.is_empty() {
            // K の生成元を、L の中に
            let mut q = Page { names: BTreeMap::new(), sheet: self.sheet, m: p.m.clone(), held: p.held.clone(), used: Vec::new(), omega: false, notes: Vec::new() };
            let n = q.m.degree();
            for g in k {
                q.prepare(g)?;
            }
            if q.m.degree() != n {
                return Err(No::Other);
            }
            let own = k.iter().map(|g| q.constant(g)).collect::<Res<Vec<El>>>()?;
            // 広げ直して θ が替わっていれば、自己同型も作り直す
            all = q.m.automorphisms(&els.iter().enumerate().map(|(i, _)| q.constant(&l[i])).collect::<Res<Vec<_>>>()?)?;
            let mut kept = Vec::new();
            for a in all {
                let mut fixed = true;
                for g in &own {
                    fixed = fixed && q.m.put(g, &a)? == *g;
                }
                if fixed {
                    kept.push(a);
                }
            }
            return Ok((q, kept));
        }
        Ok((p, all))
    }

    /// 拡大の文 `L/K` の 2 つの体
    fn extension(&mut self, t: &str) -> Res<Option<(Vec<Expr>, Vec<Expr>)>> {
        let t = tight(t);
        let mut depth = 0i32;
        let Some(at) = t.char_indices().filter_map(|(k, c)| { depth += i32::from(c == '(') - i32::from(c == ')'); (c == '/' && depth == 0).then_some(k) }).next_back() else { return Ok(None) };
        let (Some(l), Some(k)) = (self.field(&t[..at])?, self.field(&t[at + 1..])?) else { return Ok(None) };
        Ok(Some((l, k)))
    }

    fn inside(&self, l: &[Expr], k: &[Expr], words: &str) -> Res<(Sub, Sub)> {
        let (a, b) = (self.sub(l)?, self.sub(k)?);
        for g in k {
            if !a.has(&self.constant(g)?) {
                return Err(No::Say(format!("{words} の下の体が、上の体に入っていません")));
            }
        }
        Ok((a, b))
    }

    /// 文の中の、体で決まる数 $[L:K]$・$N_{L/K}(a)$・$\lvert\operatorname{Gal}(L/K)\rvert$・$d_K$ を、置いた名前 `{nf0}` に
    fn atoms(&mut self, t: &str, values: &mut Vec<Atom>) -> Res<String> {
        let t = tight(t);
        let (mut out, mut at) = (String::new(), 0);
        'next: while at < t.len() {
            let rest = &t[at..];
            // 2N_(…)・aN_(…) は積
            let glued = t[..at].ends_with(['_', '{', '@']);
            // [L:K]
            if rest.starts_with('[') {
                if let Some(end) = matching(rest) {
                    if let [l, k] = split(&rest[1..end], |c| c == ':')[..] {
                        // ℝ・ℂ の上の次数
                        if let Some(v) = infinite(l, k) {
                            out += v;
                            at += end + 1;
                            continue;
                        }
                        let (Some(a), Some(b)) = (self.field(l)?, self.field(k)?) else { return Err(No::Other) };
                        out += &format!("({{nf{}}})", values.len());
                        values.push(Atom::Degree(a, b));
                        at += end + 1;
                        continue;
                    }
                }
            }
            for (head, close) in [("abs({Gal}(", "))"), ("abs({Aut}(", "))"), ("abs(Gal(", "))"), ("abs(Aut(", "))"), ("{count}{Gal}(", ")"), ("{count}{Aut}(", ")")] {
                if let Some(r) = rest.strip_prefix(head) {
                    let end = matching(&rest[head.len() - 1..]).ok_or(No::Other)?;
                    let inner = &r[..end - 1];
                    if rest[head.len() - 1 + end..].starts_with(close) {
                        let Some((l, k)) = self.extension(inner)? else { return Err(No::Other) };
                        out += &format!("({{nf{}}})", values.len());
                        values.push(Atom::Group(l, k, head.contains("Gal")));
                        at += head.len() - 1 + end + close.len();
                        continue 'next;
                    }
                }
            }
            // |G|（G=Gal(L/K) の行）
            if let Some(r) = rest.strip_prefix("abs(") {
                let name = r.split(')').next().unwrap_or_default();
                if let Some(g) = self.names.get(name).filter(|g| g.contains("{Gal}")).cloned() {
                    let inner = tight(&g);
                    let inner = inner.strip_prefix("{Gal}(").and_then(|i| i.strip_suffix(')')).ok_or(No::Other)?.to_string();
                    let Some((l, k)) = self.extension(&inner)? else { return Err(No::Other) };
                    self.uses(name);
                    out += &format!("({{nf{}}})", values.len());
                    values.push(Atom::Group(l, k, true));
                    at += "abs(".len() + name.len() + 1;
                    continue;
                }
            }
            if !glued {
                // N_{L/K}(a)
                for (head, norm) in [("N_(", true), ("{N}_(", true), ("{Nm}_(", true), ("{Norm}_(", true), ("{Tr}_(", false), ("T_(", false), ("@tr_(", false)] {
                    if let Some(r) = rest.strip_prefix(head) {
                        let end = matching(&rest[head.len() - 1..]).ok_or(No::Other)?;
                        let place = r[..end - 1].to_string();
                        let after = &rest[head.len() + end..];
                        let close = if after.starts_with('(') { matching(after) } else { None };
                        if let (true, Some(close)) = (place.contains('/'), close) {
                            let Some((l, k)) = self.extension(&place)? else { return Err(No::Other) };
                            let e = self.expression(&self.threes(&after[1..close]), 0)?;
                            self.prepare(&e)?;
                            out += &format!("({{nf{}}})", values.len());
                            values.push(Atom::Value(l, k, e, norm));
                            at += head.len() + end + close + 1;
                            continue 'next;
                        }
                    }
                }
                // d_K・Δ_K・disc(K)
                for head in ["d_(", "D_(", "{Delta}_(", "{disc}(", "disc(", "@lap(", "{disc}_("] {
                    if let Some(r) = rest.strip_prefix(head) {
                        let end = matching(&rest[head.len() - 1..]).ok_or(No::Other)?;
                        let inner = r[..end - 1].trim_end_matches("/ℚ").to_string();
                        if let Ok(Some(k)) = self.field(&inner) {
                            out += &format!("({{nf{}}})", values.len());
                            values.push(Atom::Discriminant(k));
                            at += head.len() + end;
                            continue 'next;
                        }
                    }
                }
                let single = ["{d_", "{D_", "{Delta_", "{disc_"].iter().find_map(|h| rest.strip_prefix(h).and_then(|r| r.split_once('}')).map(|(n, _)| (h.len() + n.len() + 1, n.to_string())));
                if let Some((len, n)) = single {
                    if let Some(k) = self.field(&n)? {
                        out += &format!("({{nf{}}})", values.len());
                        values.push(Atom::Discriminant(k));
                        at += len;
                        continue;
                    }
                }
            }
            let c = rest.chars().next().ok_or(No::Other)?;
            out.push(c);
            at += c.len_utf8();
        }
        Ok(out)
    }

    /// 体に ω を添えた行の、引数の ω
    fn threes(&self, t: &str) -> String {
        if self.omega { t.replace("{omega}", "{zeta}_3") } else { t.to_string() }
    }

    fn atom(&mut self, a: &Atom) -> Res<Val> {
        let whole = |p: &Self, n: usize| p.just(p.m.number(rat(n as i64)));
        Ok(match a {
            Atom::Degree(l, k) => {
                let (a, b) = self.inside(l, k, "[L:K]")?;
                whole(self, a.degree() / b.degree())
            }
            Atom::Group(l, k, gal) => {
                let (a, b) = self.inside(l, k, "L/K")?;
                let n = self.galois(l, k)?.1.len();
                if *gal && n != a.degree() / b.degree() {
                    self.notes.push(format!("この拡大は、次数が {}、自己同型が {n} 個なので、ガロア拡大ではありません。自己同型の数で答えます", a.degree() / b.degree()));
                }
                whole(self, n)
            }
            Atom::Value(l, k, e, norm) => {
                let (a, b) = self.inside(l, k, "L/K")?;
                let x = self.val(e)?;
                if x.values().any(|c| !a.has(c)) {
                    return Err(No::Say("ノルム・トレースの中の数が、体に入っていません".into()));
                }
                let (t, n) = self.trace_norm(&x, &a, &b)?;
                if *norm { n } else { t }
            }
            Atom::Discriminant(k) => {
                let gens = k.iter().map(|g| self.constant(g)).collect::<Res<Vec<El>>>()?;
                let d = self.m.integers(&gens)?.0;
                self.just(self.m.number(Rat::from(d)))
            }
        })
    }

    /// 数の式の両辺と、ノルム・次数などがあったか。読めなければ [`No::Other`]
    fn sides(&mut self, parts: &[&str]) -> Res<(Vec<Val>, bool)> {
        let mut atoms = Vec::new();
        let mut all = Vec::new();
        for p in parts {
            let t = self.atoms(p, &mut atoms)?;
            let e = self.expression(&self.threes(&t), 0)?;
            self.prepare(&e)?;
            all.push(e);
        }
        let values = atoms.iter().map(|a| self.atom(a)).collect::<Res<Vec<Val>>>()?;
        // 置いた名前に値を入れる（値は、次数・ノルムなので有理数か、文字の多項式）
        Ok((all.iter().map(|e| self.filled(e, &values)).collect::<Res<Vec<Val>>>()?, !atoms.is_empty()))
    }

    fn filled(&self, e: &Expr, values: &[Val]) -> Res<Val> {
        let v = self.val(e)?;
        let mut out = Val::new();
        for (k, c) in v {
            let mut t = Val::from([(Key::new(), c)]);
            for (n, p) in k {
                let by = match n.strip_prefix("nf").and_then(|n| n.parse::<usize>().ok()) {
                    Some(k) => values.get(k).cloned().ok_or(No::Other)?,
                    None => Val::from([(Key::from([(n, 1)]), self.m.one())]),
                };
                for _ in 0..p {
                    t = self.times(&t, &by)?;
                }
            }
            out = self.plus(&out, &t, false);
        }
        Ok(out)
    }
}

/// 体で決まる数
enum Atom {
    Degree(Vec<Expr>, Vec<Expr>),
    Group(Vec<Expr>, Vec<Expr>, bool),
    /// ノルム（真）・トレース
    Value(Vec<Expr>, Vec<Expr>, Expr, bool),
    Discriminant(Vec<Expr>),
}

/// $[\mathbb C:\mathbb R]=2$・$[\mathbb R:\mathbb Q]=\infty$
fn infinite(l: &str, k: &str) -> Option<&'static str> {
    Some(match (l.trim(), k.trim()) {
        ("ℂ", "ℝ") => "(2)",
        ("ℝ", "ℝ") | ("ℂ", "ℂ") => "(1)",
        ("ℝ" | "ℂ" | "@cl(ℚ)", k) if k.starts_with('ℚ') => "∞",
        ("ℚ(pi)" | "ℚ(e)", "ℚ") => "∞",
        _ => return None,
    })
}

fn truth(v: bool, why: &str) -> String {
    let kind = if v { "成り立つ（真）" } else { "成り立たない（偽）" };
    answer(Answer { kind: if why.is_empty() { kind.into() } else { format!("{kind}。{why}") }, latex: String::new() })
}

/// $x^3-2$ の文（高い次数から）
fn shown(p: &[Rat]) -> String {
    let mut out = String::new();
    for (k, c) in p.iter().enumerate().rev().filter(|c| !c.1.is_zero()) {
        let minus = *c < Rat::ZERO;
        let size = if minus { -c.clone() } else { c.clone() };
        let x = match k { 0 => String::new(), 1 => "x".into(), k => format!("x{}", crate::groups::table::raised(k)) };
        out += match (out.is_empty(), minus) { (true, true) => "−", (true, false) => "", (false, true) => " − ", (false, false) => " + " };
        out += &if k > 0 && size == Rat::ONE { x } else if size.is_int() { format!("{size}{x}") } else { format!("({size}){x}") };
    }
    if out.is_empty() { "0".into() } else { out }
}

/// 1 変数の多項式の文の係数（低い次数から）
fn polynomial(t: &str, letter: &str) -> Option<Vec<Rat>> {
    let f = poly::read(&crate::parser::parse(t).ok()?, &|n| (n == letter).then(|| Frac::of(Poly::var(n))))?;
    let d = f.1.letters().is_empty().then(|| f.1.eval(&|_| None)).flatten()?;
    let n = f.0 .0.keys().map(|k| k.get(letter).copied().unwrap_or(0)).max()?;
    let mut out = vec![Rat::ZERO; n as usize + 1];
    for (k, c) in &f.0 .0 {
        out[k.get(letter).copied().unwrap_or(0) as usize] = c.clone() / d.clone();
    }
    Some(out)
}

/// $\mathbb Q[x]/(f)$ の $f$
fn quotient(t: &str) -> Option<Vec<Rat>> {
    let t = tight(t);
    let r = t.strip_prefix("ℚ@gauss(")?;
    let (x, f) = r.split_once(")/(")?;
    polynomial(f.strip_suffix(')')?, x)
}

/// 「… は代数的整数」「… の ℚ 上の次数は 3」
fn kinds(t: &str, page: &mut Page) -> Res<Option<String>> {
    if let Some((a, n)) = t.split_once("次数は") {
        let a = tight(a);
        let Some(a) = a.strip_suffix("のℚ上の").or_else(|| a.strip_suffix("のℚの上の")) else { return Ok(None) };
        let (e, n) = (page.expression(a, 0)?, page.expression(n.trim(), 0)?);
        page.prepare(&e)?;
        page.prepare(&n)?;
        let d = page.m.minimal(&page.constant(&e)?)?.len() - 1;
        let same = page.constant(&n)? == page.m.number(rat(d as i64));
        return Ok(Some(truth(same, &format!("ℚ の上の最小多項式は {d} 次です"))));
    }
    let Some((a, w)) = t.split_once('は') else { return Ok(None) };
    let (w, not) = match w.trim().strip_suffix("でない").or_else(|| w.trim().strip_suffix("ではない")) { Some(w) => (w.trim(), true), None => (w.trim(), false) };
    if !matches!(w, "代数的数" | "代数的整数" | "超越数") {
        return Ok(None);
    }
    if matches!(tight(a).as_str(), "pi" | "e") {
        return Ok(Some(truth((w == "超越数") != not, "リンデマンの定理・エルミートの定理から、π・e は超越数です")));
    }
    let e = page.expression(a.trim(), 0)?;
    page.prepare(&e)?;
    let p = page.m.minimal(&page.constant(&e)?)?;
    let holds = match w {
        "代数的数" => true,
        "超越数" => false,
        _ => p.iter().all(Rat::is_int),
    };
    Ok(Some(truth(holds != not, &format!("ℚ の上の最小多項式は {}{}", shown(&p), if w == "代数的整数" { "（係数がどれも整数のとき、代数的整数です）" } else { "" }))))
}

/// 体の共通部分 $K\cap L=M$
fn common(t: &str, page: &mut Page) -> Res<Option<String>> {
    let Some((l, r)) = t.split_once('=').filter(|(l, r)| l.contains('∩') != r.contains('∩')) else { return Ok(None) };
    let (l, r) = if l.contains('∩') { (l, r) } else { (r, l) };
    let [a, b] = split(l, |c| c == '∩')[..] else { return Ok(None) };
    let (Some(a), Some(b), Some(c)) = (page.field(a)?, page.field(b)?, page.field(r)?) else { return Ok(None) };
    let (a, b, c) = (page.sub(&a)?, page.sub(&b)?, page.sub(&c)?);
    let n = a.meet(&b);
    let inside = c.basis.iter().all(|x| a.has(x) && b.has(x));
    Ok(Some(truth(inside && c.degree() == n, &format!("共通部分は {n} 次、もう一方の体は {} 次", c.degree()))))
}

/// 主張の文（言葉の行）
fn worded(t: &str, page: &mut Page) -> Res<Option<String>> {
    // … の最小多項式は f
    let (number, place, f) = if let Some((a, f)) = t.split_once("の最小多項式は") {
        let (a, place) = match a.trim().split_once("の ℚ 上").or_else(|| a.trim().split_once("のℚ上")) { Some((a, _)) => (a, "ℚ"), None => (a, "ℚ") };
        (a.trim().to_string(), place.to_string(), f.trim().to_string())
    } else if let Some(r) = ["{Irr}", "{irr}", "{min}", "{minpoly}", "minpoly"].iter().find_map(|h| t.trim().strip_prefix(h)).map(str::trim_start).filter(|r| r.starts_with('(')) {
        let end = matching(r).ok_or(No::Other)?;
        // 変数を書いた Irr(a,ℚ,x)・Irr(a,ℚ)(x)
        let [a, k, ..] = split(&r[1..end], |c| c == ',')[..] else { return Ok(None) };
        let Some((_, f)) = r[end + 1..].split_once('=') else { return Ok(None) };
        (a.trim().to_string(), k.trim().to_string(), f.trim().to_string())
    } else if let Some(r) = t.trim().strip_prefix("m_(") {
        let end = matching(&t.trim()[2..]).ok_or(No::Other)?;
        let (a, after) = (&r[..end - 1], r[end..].trim_start());
        let Some(f) = after.strip_prefix("(x)").or_else(|| after.strip_prefix("(t)").or_else(|| after.strip_prefix("(X)"))).and_then(|r| r.trim_start().strip_prefix('=')) else { return Ok(None) };
        (a.trim().to_string(), "ℚ".to_string(), f.trim().to_string())
    } else {
        return Ok(None);
    };
    if f.contains('=') {
        return Ok(None);
    }
    let Some(gens) = page.field(&place)? else { return Ok(None) };
    let letter = ["x", "X", "t", "T"].into_iter().find(|l| crate::generic::uses(&f, l)).ok_or(No::Other)?;
    let e = page.expression(&number, 0)?;
    page.prepare(&e)?;
    if !gens.is_empty() {
        return Ok(None);
    }
    let x = page.constant(&e)?;
    let own = page.m.minimal(&x)?;
    let Some(f) = polynomial(&f, letter) else { return Ok(None) };
    Ok(Some(truth(f == own, &format!("ℚ の上の最小多項式は {}（{} 次。最高次の係数は 1）", shown(&own), own.len() - 1))))
}

/// $L/K$ はガロア拡大・正規拡大・分離拡大
fn normal(t: &str, page: &mut Page) -> Res<Option<String>> {
    let Some((place, word)) = t.split_once('は') else { return Ok(None) };
    let word = word.trim();
    let (word, not) = match word.strip_suffix("でない").or_else(|| word.strip_suffix("ではない")) { Some(w) => (w.trim(), true), None => (word, false) };
    if !matches!(word, "ガロア拡大" | "正規拡大" | "ガロア" | "正規" | "アーベル拡大" | "巡回拡大") {
        return Ok(None);
    }
    let Some((l, k)) = page.extension(place)? else { return Ok(None) };
    let (a, b) = page.inside(&l, &k, "L/K")?;
    let (p, all) = page.galois(&l, &k)?;
    let (n, m) = (a.degree() / b.degree(), all.len());
    let mut holds = n == m;
    if holds && matches!(word, "アーベル拡大" | "巡回拡大") {
        let g = group(&p, &all)?;
        holds = (0..m).all(|x| (0..m).all(|y| g.op(x, y) == g.op(y, x))) && (word == "アーベル拡大" || (0..m).any(|x| g.order(x) == m));
    }
    Ok(Some(truth(holds != not, &format!("次数は {n}、下の体を動かさない自己同型は {m} 個"))))
}

/// 自己同型の合成の表
fn group(p: &Page, all: &[El]) -> Res<std::rc::Rc<crate::groups::table::Group>> {
    let mut table = Vec::new();
    for a in all {
        for b in all {
            // (σ∘τ)(θ) = σ(b(θ)) = b(a(θ))
            let c = p.m.put(b, a)?;
            table.push(all.iter().position(|x| *x == c).ok_or(No::Other)?);
        }
    }
    let n = all.len();
    Ok(crate::groups::table::Group::made("Gal".into(), (0..n).map(|k| format!("σ{k}")).collect(), |a, b| table[a * n + b]))
}

/// $\operatorname{Gal}(L/K)$ の中の文（名前でも）
fn galois_text(t: &str, page: &mut Page) -> Option<String> {
    let t = tight(t);
    let t = match page.names.get(&t).filter(|g| g.contains("{Gal}")).cloned() {
        Some(g) => {
            page.uses(&t);
            tight(&g)
        }
        None => t,
    };
    ["{Gal}(", "{Aut}(", "Gal(", "Aut("].iter().find_map(|h| t.strip_prefix(h)).and_then(|r| r.strip_suffix(')')).filter(|r| r.contains('/')).map(String::from)
}

/// $\cong$ の行
fn isomorphic(t: &str, page: &mut Page) -> Res<Option<String>> {
    let (l, r, not) = match (t.split_once('≅'), t.split_once('≇')) {
        (Some((l, r)), None) => (l.trim(), r.trim(), false),
        (None, Some((l, r))) => (l.trim(), r.trim(), true),
        _ => return Ok(None),
    };
    if let (Some(inner), true) = (galois_text(l, page), !r.contains("{Gal}")) {
        let Some((a, b)) = page.extension(&inner)? else { return Ok(None) };
        let (x, y) = page.inside(&a, &b, "L/K")?;
        let other = {
            let e = crate::groups::read::expression(r).ok_or(No::Other)?;
            let w = crate::groups::eval::World::new(page.sheet.params, &[crate::groups::read::Line::Row(e.clone())]);
            let v = w.eval(&e, &Default::default()).map_err(|_| No::Other)?;
            w.as_group(&v).map_err(|_| No::Other)?
        };
        let (p, all) = page.galois(&a, &b)?;
        let g = group(&p, &all)?;
        let same = g.isomorphism(&other).map_err(No::Say)?.is_some();
        let n = x.degree() / y.degree();
        let orders: Vec<String> = { let mut v: Vec<usize> = (0..g.len()).map(|k| g.order(k)).collect(); v.sort_unstable(); v.iter().map(ToString::to_string).collect() };
        let extra = if n == g.len() { String::new() } else { format!("（次数 {n} より少ないので、ガロア拡大ではありません）") };
        return Ok(Some(truth(same != not, &format!("左の自己同型は {} 個{extra}で、位数は {}。右の群の元は {} 個", g.len(), orders.join(", "), other.len()))));
    }
    // 体どうし
    let (l, r) = if quotient(l).is_some() { (r, l) } else { (l, r) };
    let Some(a) = page.field(l)? else { return Ok(None) };
    let (p, els) = page.alone(&a)?;
    let cyclic = t.contains("{zeta}") || t.contains("{omega}");
    let (f, name) = match quotient(r) {
        // 2 次までは、環の同型の道（rings/isomorphism.rs）が分け方つきで答える
        Some(f) if f.len() <= 3 && p.m.degree() <= 2 && !cyclic => return Ok(None),
        Some(f) => (f, "ℚ[x]/(f)".to_string()),
        None => {
            let Some(b) = page.field(r)? else { return Ok(None) };
            if a.is_empty() && b.is_empty() {
                return Ok(None);
            }
            let (q, _) = page.alone(&b)?;
            if q.m.degree() <= 2 && p.m.degree() <= 2 && !cyclic {
                return Ok(None);
            }
            (q.m.polynomial().to_vec(), "右".to_string())
        }
    };
    let _ = els;
    let n = p.m.degree();
    let same = if f.len() - 1 != n {
        false
    } else {
        let ints = whole(&f);
        let one = f.len() == 2 || crate::exact::zassenhaus::squarefree(&ints) && crate::exact::zassenhaus::factor(&ints, page.m.budget()).map_err(|_| No::from(Stuck::Time))?.len() == 1;
        let lead = f[f.len() - 1].clone();
        one && !p.m.roots(&f.iter().map(|c| c / &lead).collect::<Vec<_>>(), &[])?.is_empty()
    };
    Ok(Some(truth(same != not, &format!("左は {n} 次、{name} は {} 次。同型なのは、右の方程式 {} = 0 の根が左の体にあるときです", f.len() - 1, shown(&f)))))
}

/// $\mathcal O_K=\mathbb Z[a]$
fn integers(t: &str, page: &mut Page) -> Res<Option<String>> {
    let Some((h, r)) = t.split_once('=') else { return Ok(None) };
    let (h, r) = (tight(h), tight(r));
    let Some(k) = h.strip_prefix("{cal_O}_").or_else(|| h.strip_prefix("O_")) else { return Ok(None) };
    let Some(inner) = r.strip_prefix("ℤ@gauss(").and_then(|r| r.strip_suffix(')')).map(String::from).or_else(|| r.strip_prefix("ℤ[").and_then(|r| r.strip_suffix(']')).map(String::from)) else { return Ok(None) };
    let Some(gens) = page.field(k)? else { return Ok(None) };
    let field = page.sub(&gens)?;
    let mut own = Vec::new();
    for a in split(&inner, |c| c == ',') {
        let e = page.expression(&page.threes(a), 0)?;
        page.prepare(&e)?;
        own.push(e);
    }
    let els = own.iter().map(|e| page.constant(e)).collect::<Res<Vec<El>>>()?;
    let field = if field.degree() == page.m.degree() { page.sub(&gens)? } else { field };
    for x in &els {
        if !page.sub(&gens)?.has(x) {
            return Ok(Some(truth(false, "右の数が、体に入っていません")));
        }
        if page.m.minimal(x)?.iter().any(|c| !c.is_int()) {
            return Ok(Some(truth(false, "右の数は代数的整数ではありません（最小多項式の係数に分数があります）")));
        }
    }
    let n = page.m.sub_field(&els)?.degree();
    if n != field.degree() {
        return Ok(Some(truth(false, &format!("体の次数は {}、右の環の階数は {n}", field.degree()))));
    }
    let gens = gens.iter().map(|g| page.constant(g)).collect::<Res<Vec<El>>>()?;
    let d = page.m.integers(&gens)?.0;
    let c = page.m.ring_discriminant(&els)?;
    Ok(Some(truth(d == c, &format!("整数の環の判別式は {d}、右の環の判別式は {c}（同じ環のときだけ等しくなります）"))))
}

/// 行に、この段で読む書き方があるか
fn ours(t: &str, known: &BTreeMap<String, String>) -> bool {
    let named = |f: &dyn Fn(&str) -> bool| known.iter().any(|(n, r)| f(r) && mentions(t, n));
    let hard = |t: &str| {
        let s = tight(t);
        zetas(&s).contains("{nz") || s.contains("ℚ(") && (s.contains("{omega}") || s.contains("cos(") || s.contains("sin(") || s.contains(['≅', '≇']) || s.contains("sqrt(") && nested(&s)) || ["{Gal}(", "{Aut}(", "Gal(", "ℚ@gauss("].iter().any(|w| s.contains(w) && (s.contains("/ℚ") || s.contains("ℚ(")))
    };
    let number = |t: &str| !t.contains(['ℚ', 'ℝ', 'ℤ']) && ["surd", "sqrt", "{zeta}_", "pi i"].iter().any(|w| t.contains(w));
    let s = tight(t);
    let field = t.contains('ℚ') || named(&|r| r.contains('ℚ'));
    // K=ℚ(θ) の θ を、別の行 θ=∛2 で決めた体
    let chained = known.iter().any(|(n, r)| r.contains('ℚ') && mentions(t, n) && known.keys().any(|m| mentions(r, m)));
    hard(t)
        || chained
        || named(&|r| hard(r) || r.contains("{Gal}"))
        || named(&|r| number(r)) && (field || !t.contains('∈'))
        || s.contains("最小多項式は") || s.starts_with("{Irr}(") || s.starts_with("m_(") && number(&s)
        || field && (["{d_", "{D_", "d_(", "{Delta", "{disc", "disc(", "@lap(", "{cal_O}"].iter().any(|w| s.contains(w)) || ["はガロア", "は正規", "はアーベル拡大", "は巡回拡大"].iter().any(|w| s.contains(w)))
        || field && (s.contains("N_(") || s.contains("{Tr}_(")) && (lettered(&s) || s.contains("/ℚ("))
        || ["は代数的数", "は代数的整数", "は超越数", "上の次数は", "の次数は"].iter().any(|w| s.contains(w)) && !s.contains('=')
        || s.contains('∩') && s.contains("ℚ(")
        || ["[ℝ:", "[ℂ:", "[@cl(ℚ):", "[ℚ(pi):", "[ℚ(e):"].iter().any(|w| s.contains(w))
}

/// 文が名前 `n`（`K`・`{alpha}`）を使うか
fn mentions(t: &str, n: &str) -> bool {
    let bare = n.trim_matches(['{', '}']);
    // [K:ℚ] の : は、字句に無い
    crate::generic::uses(&t.replace(':', ","), bare) || bare.len() == 1 && [format!("_{bare}}}"), format!("_({bare})"), format!("_({bare}/")].iter().any(|w| tight(t).contains(w.as_str()))
}

/// 根号の中に、和のある根号があるか
fn nested(s: &str) -> bool {
    s.match_indices("sqrt(").chain(s.match_indices("surd(")).any(|(k, w)| matching(&s[k + w.len() - 1..]).is_some_and(|e| { let inner = &s[k + w.len()..k + w.len() - 1 + e]; inner.contains("sqrt(") || inner.contains("surd(") || inner.contains('i') }))
}

/// 2 次体の中の、1 つのノルム・トレースの行で、文字がどれもスライダーか
fn settled(t: &str, sheet: &Sheet) -> bool {
    let scan = crate::generic::Scan::new(&t.replace('/', ",").replace(':', ","));
    let Some(scan) = scan else { return false };
    let mut own = (0..scan.len_tokens()).filter_map(|k| match scan.tok(k) {
        Some(crate::parser::Tok::Var(n)) => Some(n.as_str()),
        _ => None,
    });
    let roots = ["surd", "{zeta}", "^((", "{omega}", "{alpha}", "{theta}"];
    let lines = || sheet.lines.iter().map(String::as_str).chain([t]);
    !lines().any(|l| roots.iter().any(|w| l.contains(w)) || nested(&tight(l))) && own.all(|n| sheet.params.contains_key(n) || ["N", "K", "L", "i", "Tr", "ℚ"].contains(&n))
}

/// ノルム・トレースの引数に、決めていない文字があるか
fn lettered(s: &str) -> bool {
    ["N_(", "{Tr}_("].iter().flat_map(|w| s.match_indices(w)).any(|(k, w)| {
        let Some(e) = matching(&s[k + w.len() - 1..]) else { return false };
        let after = &s[k + w.len() + e..];
        let Some(end) = matching(after) else { return false };
        let inner = after[1..end].replace("sqrt", "").replace("surd", "");
        inner.contains(|c: char| c.is_ascii_lowercase() && c != 'i')
    })
}

pub(crate) fn read(line: &str, sheet: &Sheet, notes: &mut Vec<String>) -> Read {
    let t = line.trim();
    if t.contains(['⇒', '⇔', '∧', '∨', '⦃', '∀', '∃', '→']) || t.contains("@forall") || t.contains("@exists") {
        return Ok(None);
    }
    let known = names(sheet, t);
    if !ours(t, &known) {
        return Ok(None);
    }
    // 値の決まった数のノルム・トレースだけの行 N(a+b√2)（a・b はスライダー）は、2 次体の今までの道が先
    let s = tight(t);
    if (s.starts_with("N_(") || s.starts_with("{Tr}_(")) && !s.contains(['=', '≠', '<', '>', '≤', '≥', '∈']) && settled(t, sheet) {
        return Ok(None);
    }
    let budget = Budget::new(WORK);
    let mut page = Page::new(sheet, t, &budget);
    match told(t, &mut page) {
        Ok(out) => {
            if out.is_some() {
                if page.omega {
                    notes.push("ω は 1 の原始 3 乗根 e^(2πi/3) と読みました".into());
                }
                if t.contains("{zeta}_") || known.values().any(|r| r.contains("{zeta}_")) {
                    notes.push("ζₙ は 1 の原始 n 乗根 e^(2πi/n) と読みました".into());
                }
                notes.append(&mut page.notes);
                page.used.iter().for_each(|n| crate::derivatives::use_name(n.trim_matches(['{', '}'])));
            }
            Ok(out)
        }
        Err(No::Other) => Ok(None),
        Err(No::Say(e)) => Err(e),
    }
}

/// 体だけの行・体を決める行の答え
fn described(t: &str, page: &mut Page) -> Res<Option<String>> {
    let right = match t.split_once('=') {
        Some((h, r)) if h.trim().len() == 1 && h.trim().starts_with(|c: char| c.is_ascii_uppercase()) => r,
        None => t,
        _ => return Ok(None),
    };
    if !right.trim_start().starts_with('ℚ') {
        return Ok(None);
    }
    let Some(gens) = page.field(right)? else { return Ok(None) };
    if gens.is_empty() {
        return Ok(None);
    }
    let gens = gens.iter().map(|g| page.constant(g)).collect::<Res<Vec<El>>>()?;
    let n = page.m.sub_field(&gens)?.degree();
    let d = page.m.integers(&gens).ok().map_or(String::new(), |d| format!("・判別式 {}", d.0));
    if let Some((h, _)) = t.split_once('=') {
        crate::expand::mark_def_line(h.trim(), None);
    }
    Ok(Some(answer(Answer { kind: format!("数体（ℚ の上の次数 {n}{d}）"), latex: String::new() })))
}

fn told(t: &str, page: &mut Page) -> Res<Option<String>> {
    if let Some(a) = described(t, page)? {
        return Ok(Some(a));
    }
    for step in [worded, kinds, normal, common, isomorphic, integers] {
        if let Some(a) = step(t, page)? {
            return Ok(Some(a));
        }
    }
    let signs = crate::views::set_of_sets::outside(t, |c| "∈∉=≠⊆⊂⊊⊄⊈⊇⊃<>≤≥".contains(c));
    if signs.is_empty() {
        // 数だけの行
        let mut atoms = Vec::new();
        let text = page.atoms(t, &mut atoms)?;
        if atoms.is_empty() {
            return Ok(None);
        }
        let mut out = text;
        for (k, a) in atoms.iter().enumerate() {
            let v = page.atom(a)?;
            let q = match v.iter().next() {
                None => Rat::ZERO,
                Some((key, x)) if v.len() == 1 && key.is_empty() => Tower::rational(x).ok_or(No::Other)?,
                _ => return Err(No::Other),
            };
            let q = if q.is_int() { format!("{}", q.numerator()) } else { format!("(({})/({}))", q.numerator(), q.denominator()) };
            out = out.replace(&format!("{{nf{k}}}"), &q);
        }
        return Ok((!out.contains("ℚ") && !out.contains("{zeta}")).then_some(out));
    }
    let [(at, sign)] = signs[..] else {
        // a=b=c
        return if signs.iter().all(|s| s.1 == '=') { equal(&split(t, |c| c == '='), false, page) } else { Ok(None) };
    };
    let (l, r) = (t[..at].trim(), t[at + sign.len_utf8()..].trim());
    match sign {
        '∈' | '∉' => {
            let Some(k) = page.field(r)? else { return Ok(None) };
            let e = page.expression(&page.threes(l), 0)?;
            page.prepare(&e)?;
            let x = page.constant(&e)?;
            let k = page.sub(&k)?;
            let has = k.has(&x);
            let n = page.m.sub_field(&[k.basis.clone(), vec![x]].concat())?.degree();
            Ok(Some(truth(has == (sign == '∈'), &if has { format!("右の体（{} 次）の基底の、有理数倍の和で書けます", k.degree()) } else { format!("右の体は {} 次、左の数を添えると {n} 次", k.degree()) })))
        }
        '⊆' | '⊂' | '⊊' | '⊄' | '⊈' | '⊇' | '⊃' | '=' | '≠' if l.contains('ℚ') && !l.contains(['[', '_', '{']) || l.trim_start().starts_with('ℚ') || r.trim_start().starts_with('ℚ') || page.names.get(&key(l)).is_some_and(|r| r.contains('ℚ')) => {
            let (l, r) = if matches!(sign, '⊇' | '⊃') { (r, l) } else { (l, r) };
            // ℝ に入るか: 生成元が、どれも実数か（複素共役と同じ数か）
            if matches!(tight(r).as_str(), "ℝ" | "ℂ") && !matches!(sign, '=' | '≠') {
                let Some(a) = page.field(l)? else { return Ok(None) };
                let gens = a.iter().map(|g| page.constant(g)).collect::<Res<Vec<El>>>()?;
                let real = tight(r) == "ℂ" || gens.iter().all(|g| { let v = page.m.value(g); v.im.abs() < 1e-9 * v.norm().max(1.0) });
                return Ok(Some(truth(real != matches!(sign, '⊄' | '⊈'), if real { "生成元は、どれも右の集合の数です" } else { "実数でない生成元があります" })));
            }
            let (Some(a), Some(b)) = (page.field(l)?, page.field(r)?) else { return Ok(None) };
            let (f, g) = (page.sub(&a)?, page.sub(&b)?);
            let one = f.basis.iter().all(|x| g.has(x));
            let both = one && f.degree() == g.degree();
            let v = match sign {
                '=' => both,
                '≠' => !both,
                '⊊' => one && !both,
                '⊄' | '⊈' => !one,
                _ => one,
            };
            Ok(Some(truth(v, &format!("次数は左が {}、右が {}{}", f.degree(), g.degree(), if one { "。左の体は右の体に入ります" } else { "。左の体に、右の体に入らない数があります" }))))
        }
        '=' | '≠' => equal(&[l, r], sign == '≠', page),
        _ => Ok(None),
    }
}

/// 数の等式
fn equal(sides: &[&str], not: bool, page: &mut Page) -> Res<Option<String>> {
    // 次数が無限
    if sides.iter().any(|s| infinite_side(s)) {
        let all = sides.iter().map(|s| page.atoms(s, &mut Vec::new())).collect::<Res<Vec<_>>>()?;
        let same = all.iter().all(|s| s.trim_matches(['(', ')']) == "∞");
        return Ok(Some(truth(same != not, if sides.iter().any(|s| tight(s).contains("ℚ(")) { "π・e は超越数なので、ℚ の上で無限次です" } else { "ℚ の上で無限次（どんな次数の代数的数も入っています）" })));
    }
    // 名前を決める行 α=∛2 は読まない
    let field = ["{d_", "{D_", "{Delta_", "{disc"].iter().any(|h| tight(sides[0]).starts_with(h));
    if sides.len() == 2 && !field && page.names.get(&key(sides[0])).is_none() && crate::generic::left_name(&format!("{}={}", sides[0], sides[1])).is_some_and(|n| !page.sheet.lines.iter().any(|l| l.trim_start().starts_with(&crate::generic::written(&n)) && l.trim() != format!("{}={}", sides[0], sides[1]).trim())) {
        return Ok(None);
    }
    let (v, atoms) = page.sides(sides)?;
    let open = |v: &Val| v.keys().any(|k| !k.is_empty());
    let letters = v.iter().any(open);
    let same = v.windows(2).all(|w| page.plus(&w[0], &w[1], true).is_empty());
    // N(a+b√2)=1 は a・b の方程式。文字が残る ab=2 も、条件の行
    if letters && (!atoms || !same && !v.iter().all(open)) {
        return Ok(None);
    }
    let value = |v: &Val| match v.iter().next() {
        None => Some("0".to_string()),
        Some((k, x)) if v.len() == 1 && k.is_empty() => Tower::rational(x).map(|q| q.to_string().replace('-', "−")),
        _ => None,
    };
    if letters {
        let why = if same { "文字のどの値でも、両辺は同じ式です" } else { "両辺を文字の式に直すと、係数が違います" };
        return Ok(Some(answer(Answer { kind: if same != not { format!("成り立つ（真）。{why}") } else { format!("一般には成り立たない（偽）。{why}") }, latex: String::new() })));
    }
    let numbers: Vec<Option<String>> = v.iter().map(value).collect();
    let why = match (same, numbers.iter().cloned().collect::<Option<Vec<_>>>()) {
        (true, Some(n)) => format!("どちらも {}", n[0]),
        (false, Some(n)) => n.iter().enumerate().map(|(k, n)| format!("{} {n}", ["左辺", "右辺"].get(k).unwrap_or(&"次の辺"))).collect::<Vec<_>>().join("・"),
        (true, None) => "代数的数のまま（有理数の係数で）計算して同じ数です".into(),
        (false, None) => "代数的数のまま（有理数の係数で）計算すると違う数です".into(),
    };
    Ok(Some(truth(same != not, &why)))
}

fn infinite_side(s: &str) -> bool {
    let s = tight(s);
    ["[ℝ:ℚ", "[ℂ:ℚ", "[@cl(ℚ):ℚ", "[ℚ(pi):ℚ", "[ℚ(e):ℚ"].iter().any(|w| s.contains(w)) || s == "∞"
}
