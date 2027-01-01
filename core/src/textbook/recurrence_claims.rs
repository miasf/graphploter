//! 漸化式で決めた $T(n)$・$y_n$ についての主張。
//!
//! | 書き方 | 決め方 |
//! |---|---|
//! | $T(n)=2T(\frac n2)+n,\ T(1)=0$ の下の $T(8)=24$ | 漸化式を分数で計算する |
//! | $T(n)=n\log_2n$・$T(2^k)=k2^k$・$y_{n+1}=(1+h\lambda)y_n$ の下の $y_n=(1+h\lambda)^ny_0$ | 書いた式が漸化式と初めの項を満たすか（帰納法）。$r^n$ を文字と見て、式のまま比べる |
//! | $T(n)=\Theta(n\log n)$・$T(n)=O(n)$ | マスター定理（割る漸化式）・引く漸化式の増え方を、いつもの漸近の主張（`views/landau.rs`）に |
//! | $x_{n+1}=\frac12(x_n+\frac a{x_n})$ の下の $x_{n+1}-\sqrt a=\frac{(x_n-\sqrt a)^2}{2x_n}$ | 漸化式を 1 回入れて、残った $x_n$ を文字と見る |
//!
//! 番号の付いた数列は、漸化式か主張に決めていない文字があるときだけ読む（数だけの数列は、今までの道 `judge/recurring.rs` などが答える）。
//! 偽は、数を入れて違いを見つけたときだけ。初めの項が足りなければ答えない

use std::cell::RefCell;
use std::collections::BTreeMap;

use super::open_letters::{compared, guarded, inlined, Verdict};
use super::samples::apart;
use super::{Read, Sheet};
use crate::derivatives::{answer, Answer};
use crate::exact::num::{as_int, rat_of_literal, Rat};
use crate::functions::Func;
use crate::parser::{BinOp, Expr};
use crate::textbook::chance::poly::{Frac, Poly};
use crate::views::set_of_sets::outside;

/// 分数で進める番号の目安（時間の守り）
const FAR: i64 = 4_000;

/// $T(n)=\dots T(\cdot)\dots$
struct Rule {
    name: String,
    /// $T(n)$ の書き方か（$y_n$ でなく）
    called: bool,
    var: String,
    body: Expr,
    row: String,
}

fn num(v: i64) -> Expr {
    Expr::Num(v as f64)
}

fn bin(op: BinOp, a: Expr, b: Expr) -> Expr {
    Expr::Bin(op, Box::new(a), Box::new(b))
}

/// `T(a)`・`y_(a)` の名前・引数・書き方
fn call(e: &Expr) -> Option<(&str, &Expr, bool)> {
    match e {
        Expr::Apply { name, primes: 0, args } => if let [a] = args.as_slice() { Some((name, a, true)) } else { None },
        Expr::Index { name, index } => Some((name, index, false)),
        _ => None,
    }
}

/// 名前 `name` の呼び出しの引数の全部
fn calls(e: &Expr, name: &str) -> Vec<Expr> {
    let out = RefCell::new(Vec::new());
    let _ = e.rewrite(&|x| {
        if let Some((n, a, _)) = call(x) {
            if n == name && !out.borrow().contains(a) {
                out.borrow_mut().push(a.clone());
            }
        }
        None
    });
    out.into_inner()
}

/// 呼び出しを置き換える。1 つでも置き換えられなければ None
fn replaced(e: &Expr, name: &str, by: &dyn Fn(&Expr) -> Option<Expr>) -> Option<Expr> {
    let bad = std::cell::Cell::new(false);
    let out = e.rewrite(&|x| {
        let (n, a, _) = call(x)?;
        if n != name {
            return None;
        }
        by(a).or_else(|| {
            bad.set(true);
            None
        })
    });
    (!bad.get()).then_some(out)
}

fn put(e: &Expr, v: &str, by: &Expr) -> Expr {
    e.substitute(&|n| (n == v).then(|| by.clone()))
}

/// $cn+d$ の (c, d)（分数）
fn line_in(e: &Expr, n: &str) -> Option<(Rat, Rat)> {
    Some(match e {
        Expr::Num(v) => (Rat::ZERO, rat_of_literal(*v)?),
        Expr::Var(v) if v == n => (Rat::ONE, Rat::ZERO),
        Expr::Neg(a) => line_in(a, n).map(|(c, d)| (-c, -d))?,
        Expr::Bin(op, a, b) => {
            let (p, q) = (line_in(a, n)?, line_in(b, n)?);
            match op {
                BinOp::Add => (p.0 + q.0, p.1 + q.1),
                BinOp::Sub => (p.0 - q.0, p.1 - q.1),
                BinOp::Mul if p.0 == Rat::ZERO => (p.1.clone() * q.0, p.1 * q.1),
                BinOp::Mul if q.0 == Rat::ZERO => (p.0 * q.1.clone(), p.1 * q.1),
                BinOp::Div if q.0 == Rat::ZERO && q.1 != Rat::ZERO => (p.0 / q.1.clone(), p.1 / q.1),
                _ => return None,
            }
        }
        _ => return None,
    })
}

fn small(r: &Rat) -> Option<i64> {
    as_int(r)?.try_into().ok()
}

/// 前の項の番号
#[derive(Clone, PartialEq, Debug)]
enum Step {
    /// $n-j$
    Back(i64),
    /// $cn$（$0<c<1$）と、端数の扱い（切り捨て・切り上げなら真）
    Part(Rat, bool),
}

fn step(a: &Expr, n: &str) -> Option<Step> {
    let (inner, rounded) = match a {
        Expr::Call(Func::Floor | Func::Ceil, v) => (v.first()?, true),
        a => (a, false),
    };
    let (c, d) = line_in(inner, n)?;
    if c == Rat::ONE && !rounded {
        return small(&-d).filter(|j| *j >= 1).map(Step::Back);
    }
    (c > Rat::ZERO && c < Rat::ONE && d == Rat::ZERO).then_some(Step::Part(c, rounded))
}

/// 等式 1 つの行の両辺
fn sides(l: &str) -> Option<(&str, &str)> {
    let cuts = outside(l, |c| "=<>≤≥≠≈∼∈,;⇒⇔∧∨:".contains(c));
    let [(at, '=')] = cuts.as_slice() else { return None };
    Some((l[..*at].trim(), l[at + 1..].trim()))
}

/// 一覧の関数の名前と、`T(` の形で使う大文字・小文字
fn names(sheet: &Sheet) -> Vec<String> {
    sheet.functions().keys().cloned().collect()
}

/// 文字の式の字: つなげて書いた係数を分け、ギリシャ文字の直後の括弧を積に（$\eta(ax_n-b)$ はディリクレのイータ関数でない）
fn lettered(t: &str, names: &[String]) -> String {
    let mut out = apart(t);
    for g in ["alpha", "beta", "gamma", "delta", "epsilon", "varepsilon", "zeta", "eta", "theta", "lambda", "mu", "rho", "sigma", "tau", "omega", "phi", "kappa"].iter().filter(|g| !names.iter().any(|n| n == *g)) {
        out = out.replace(&format!("{{{g}}} ("), &format!("{{{g}}} *(")).replace(&format!("{{{g}}}("), &format!("{{{g}}}*("));
    }
    out
}

fn rules(sheet: &Sheet, names: &[String]) -> Vec<Rule> {
    sheet
        .lines
        .iter()
        .filter_map(|l| {
            let (left, right) = sides(l)?;
            let left = crate::parser::parse_with(&lettered(left, names), names).ok()?;
            let (name, a, called) = call(&left)?;
            let mut vars = Vec::new();
            a.collect_vars(&mut vars);
            let [var] = vars.as_slice() else { return None };
            if sheet.params.contains_key(name) || sheet.params.contains_key(var) || called && !matches!(var.as_str(), "n" | "k" | "m" | "N" | "M" | "j") {
                return None;
            }
            let (c, d) = line_in(a, var)?;
            let d = small(&d).filter(|_| c == Rat::ONE)?;
            let right = crate::parser::parse_with(&lettered(right, names), names).ok()?;
            // 場合分けの決まりは、始めの値も右辺にある（own_rules.rs）
            if matches!(&right, Expr::Op { op, .. } if op == "cases") {
                return None;
            }
            let back = put(&right, var, &bin(BinOp::Sub, Expr::Var(var.clone()), num(d)));
            let used = calls(&back, name);
            (!used.is_empty() && used.iter().all(|a| step(a, var).is_some())).then(|| Rule { name: name.into(), called, var: var.clone(), body: back, row: l.trim().into() })
        })
        .collect()
}

/// 分数の値。`leaf` は文字と呼び出し
fn exact(e: &Expr, leaf: &dyn Fn(&Expr) -> Option<Rat>) -> Option<Rat> {
    if let Some(v) = leaf(e) {
        return Some(v);
    }
    let go = |e: &Expr| exact(e, leaf);
    Some(match e {
        Expr::Num(v) => rat_of_literal(*v)?,
        Expr::Neg(a) => -go(a)?,
        Expr::Bin(BinOp::Add, a, b) => go(a)? + go(b)?,
        Expr::Bin(BinOp::Sub, a, b) => go(a)? - go(b)?,
        Expr::Bin(BinOp::Mul, a, b) => go(a)? * go(b)?,
        // $\log_bx=\frac{\ln x}{\ln b}$ が整数のとき
        Expr::Bin(BinOp::Div, a, b) => match (&**a, &**b) {
            (Expr::Call(Func::Ln, x), Expr::Call(Func::Ln, b)) => {
                let (x, b) = (go(x.first()?)?, go(b.first()?)?);
                (x > Rat::ZERO && b > Rat::ONE).then_some(())?;
                let (mut up, mut down) = (Rat::ONE, Rat::ONE);
                let k = (0..200i64).find_map(|k| {
                    let hit = if up == x { Some(k) } else if down == x { Some(-k) } else { None };
                    up = up.clone() * b.clone();
                    down = down.clone() / b.clone();
                    hit
                })?;
                Rat::from(k)
            }
            _ => {
                let d = go(b)?;
                (d != Rat::ZERO).then_some(())?;
                go(a)? / d
            }
        },
        Expr::Bin(BinOp::Pow, a, b) => {
            let (a, k) = (go(a)?, small(&go(b)?).filter(|k| k.abs() <= FAR)?);
            (k >= 0 || a != Rat::ZERO).then_some(())?;
            let mut out = Rat::ONE;
            for _ in 0..k.abs() {
                out = out * a.clone();
            }
            if k < 0 { Rat::ONE / out } else { out }
        }
        Expr::Call(Func::Floor, v) => Rat::from(go(v.first()?)?.floor()),
        Expr::Call(Func::Ceil, v) => Rat::from(go(v.first()?)?.ceil()),
        _ => return None,
    })
}

/// 漸化式と、初めの項
struct Page<'a> {
    rule: &'a Rule,
    /// 番号ごとの、書いてある項
    given: BTreeMap<i64, Expr>,
    /// その行の文
    rows: Vec<String>,
    sheet: &'a Sheet<'a>,
    memo: RefCell<BTreeMap<i64, Option<Rat>>>,
    /// 決めていない文字に入れる数
    put: BTreeMap<String, Rat>,
}

impl Page<'_> {
    fn param(&self, n: &str) -> Option<Rat> {
        let v = self.sheet.params.get(n)?;
        if v.im == 0.0 { rat_of_literal(v.re) } else { None }
    }

    fn leaf(&self, e: &Expr) -> Option<Rat> {
        match e {
            Expr::Var(n) => self.param(n).or_else(|| self.put.get(n).cloned()),
            _ => None,
        }
    }

    /// k 番の項。初めの項に着かなければ None
    fn term(&self, k: i64) -> Option<Rat> {
        if let Some(v) = self.memo.borrow().get(&k) {
            return v.clone();
        }
        let low = *self.given.keys().next()?;
        if k < low || k - low > FAR {
            return None;
        }
        // 引く漸化式は、小さい番号から順に（深い入れ子にしない）
        if calls(&self.rule.body, &self.rule.name).iter().all(|a| matches!(step(a, &self.rule.var), Some(Step::Back(_)))) {
            for j in low..k {
                if !self.memo.borrow().contains_key(&j) {
                    let v = self.fresh(j);
                    self.memo.borrow_mut().insert(j, v);
                }
            }
        }
        let v = self.fresh(k);
        self.memo.borrow_mut().insert(k, v.clone());
        v
    }

    fn fresh(&self, k: i64) -> Option<Rat> {
        if let Some(e) = self.given.get(&k) {
            return exact(e, &|e| self.leaf(e));
        }
        let body = put(&self.rule.body, &self.rule.var, &num(k));
        exact(&body, &|e| match call(e) {
            Some((n, a, _)) if n == self.rule.name => {
                let at = small(&exact(a, &|e| self.leaf(e))?)?;
                if at < k { self.term(at) } else { None }
            }
            _ => self.leaf(e),
        })
    }

    /// 漸化式と主張の、値の無い文字
    fn open(&self, es: &[&Expr]) -> Vec<String> {
        let mut out = Vec::new();
        es.iter().for_each(|e| e.collect_vars(&mut out));
        self.rule.body.collect_vars(&mut out);
        self.given.values().for_each(|e| e.collect_vars(&mut out));
        out.retain(|n| *n != self.rule.var && !self.sheet.params.contains_key(n));
        out
    }
}

/// 番号の入った累乗 $B^{cm+d}$ を、底ごとの文字 $X_B=B^m$ の式にした、文字の有理式
struct Symbols<'a> {
    /// 番号
    var: &'a str,
    /// 番号が $n=b^m$ のときの b（var は m でなく n の名前）
    base: Option<i64>,
    sheet: &'a Sheet<'a>,
}

impl Symbols<'_> {
    fn power(&self, base: &Frac, c: i64, d: i64) -> Option<Frac> {
        let whole = |f: &Frac, k: i64| -> Option<Frac> {
            let p = f.pow(u32::try_from(k.unsigned_abs()).ok().filter(|k| *k <= 64)?)?;
            if k < 0 { Frac::of(Poly::num(Rat::ONE)).div(&p) } else { Some(p) }
        };
        let mut out = whole(base, d)?;
        let constant = if base.letters().is_empty() { base.eval(&|_| None) } else { None };
        match constant {
            Some(r) => {
                // 整数・分数の底は、素因数ごとに
                let (top, bottom) = (r.numerator().clone(), crate::exact::num::Int::from(r.denominator().clone()));
                for (n, sign) in [(top, 1), (bottom, -1)] {
                    let n: i64 = n.try_into().ok()?;
                    (n != 0).then_some(())?;
                    if n < 0 {
                        out = out.mul(&whole(&Frac::of(Poly::var("X-1")), c)?)?;
                    }
                    let mut n = n.unsigned_abs();
                    let mut p = 2;
                    while n > 1 {
                        while n % p == 0 {
                            out = out.mul(&whole(&Frac::of(Poly::var(&format!("X{p}"))), c * sign)?)?;
                            n /= p;
                        }
                        p += 1;
                        if p * p > n && n > 1 {
                            p = n;
                        }
                        (p < 100_000).then_some(())?;
                    }
                }
            }
            None => out = out.mul(&whole(&Frac::of(Poly::var(&format!("X[{base:?}]"))), c)?)?,
        }
        Some(out)
    }

    fn read(&self, e: &Expr) -> Option<Frac> {
        let index = |k: &Expr| -> Option<(i64, i64)> {
            if self.base.is_some() {
                return None;
            }
            let (c, d) = line_in(k, self.var)?;
            Some((small(&c)?, small(&d)?))
        };
        Some(match e {
            Expr::Num(v) => Frac::of(Poly::num(rat_of_literal(*v)?)),
            Expr::Var(n) if n == self.var => match self.base {
                Some(b) => self.power(&Frac::of(Poly::num(Rat::from(b))), 1, 0)?,
                None => Frac::of(Poly::var("m")),
            },
            Expr::Var(n) => match self.sheet.params.get(n) {
                Some(v) if v.im == 0.0 => Frac::of(Poly::num(rat_of_literal(v.re)?)),
                Some(_) => return None,
                None => Frac::of(Poly::var(&format!("'{n}"))),
            },
            Expr::Neg(a) => self.read(a)?.neg(),
            Expr::Bin(BinOp::Div, a, b) if matches!((&**a, &**b), (Expr::Call(Func::Ln, _), Expr::Call(Func::Ln, _))) => {
                let (Expr::Call(_, x), Expr::Call(_, b)) = (&**a, &**b) else { return None };
                self.logarithm(x.first()?, b.first()?)?
            }
            Expr::Bin(BinOp::Pow, a, k) => match index(k) {
                Some((0, d)) => self.power(&self.read(a)?, 0, d)?,
                Some((c, d)) if !a.uses_var(self.var) => self.power(&self.read(a)?, c, d)?,
                _ => {
                    let k = self.read(k)?;
                    let k = if k.letters().is_empty() { small(&k.eval(&|_| None)?)? } else { return None };
                    self.power(&self.read(a)?, 0, k)?
                }
            },
            Expr::Bin(op, a, b) => {
                let (a, b) = (self.read(a)?, self.read(b)?);
                match op {
                    BinOp::Add => a.add(&b)?,
                    BinOp::Sub => a.sub(&b)?,
                    BinOp::Mul => a.mul(&b)?,
                    _ => a.div(&b)?,
                }
            }
            _ => return None,
        })
    }

    /// $\log_bx$（$x$ は $p^{cm+d}$、$b$ は同じ素数 p の累乗）
    fn logarithm(&self, x: &Expr, b: &Expr) -> Option<Frac> {
        let b = self.read(b)?;
        let b = if b.letters().is_empty() { small(&b.eval(&|_| None)?)? } else { return None };
        let p = (2..=b).find(|p| b % p == 0)?;
        let exponent = |mut r: Rat| -> Option<i64> {
            let (mut k, p) = (0, Rat::from(p));
            (r > Rat::ZERO).then_some(())?;
            while r > Rat::ONE {
                r = r / p.clone();
                k += 1;
            }
            while r < Rat::ONE {
                r = r * p.clone();
                k -= 1;
            }
            (r == Rat::ONE).then_some(k)
        };
        let j = exponent(Rat::from(b))?;
        let x = self.read(x)?;
        let one = |f: &Poly| -> Option<(i64, i64)> {
            let (key, c) = f.0.iter().next().filter(|_| f.0.len() == 1)?;
            let of = match key.len() {
                0 => 0,
                1 => i64::from(*key.get(&format!("X{p}"))?),
                _ => return None,
            };
            Some((of, exponent(c.clone())?))
        };
        let (t, u) = (one(&x.0)?, one(&x.1)?);
        let m = Poly::var("m").scale(&Rat::from(t.0 - u.0)).add(&Poly::num(Rat::from(t.1 - u.1)));
        Some(Frac::of(m.scale(&(Rat::ONE / Rat::from(j)))))
    }
}

/// 数の書き方
fn shown(r: &Rat) -> String {
    r.to_string()
}

/// 増え方 $n^p(\log n)^q$・$c^n$
enum Growth {
    Power(Expo, i32),
    Exponential(String),
}

/// 肩の数: 分数か、$\log_ba$
enum Expo {
    Rational(Rat),
    Log(i64, String),
}

/// 単項式 $cn^p(\log n)^q$ の (c, p, q)
fn monomial(e: &Expr, n: &str) -> Option<(f64, Rat, i32)> {
    if !e.uses_var(n) {
        return crate::discrete::complex_letters::value(e, &crate::eval::Params::new()).filter(|c| c.0.im == 0.0).map(|c| (c.0.re, Rat::ZERO, 0));
    }
    Some(match e {
        Expr::Var(_) => (1.0, Rat::ONE, 0),
        Expr::Neg(a) => monomial(a, n).map(|(c, p, q)| (-c, p, q))?,
        Expr::Call(Func::Ln | Func::Log10, v) => {
            // $\log(cn)$ は、頭の項だけ
            let (c, p, q) = monomial(v.first()?, n)?;
            (c > 0.0 && q == 0 && p > Rat::ZERO).then_some((p.to_f64().value(), Rat::ZERO, 1))?
        }
        Expr::Call(Func::Sqrt, v) => {
            let (c, p, q) = monomial(v.first()?, n)?;
            (c > 0.0 && q == 0).then(|| (c.sqrt(), p / Rat::from(2), 0))?
        }
        Expr::Bin(BinOp::Add | BinOp::Sub, ..) => leading(e, n)?,
        Expr::Bin(BinOp::Mul, a, b) => {
            let (a, b) = (monomial(a, n)?, monomial(b, n)?);
            (a.0 * b.0, a.1 + b.1, a.2 + b.2)
        }
        Expr::Bin(BinOp::Div, a, b) => {
            let (a, b) = (monomial(a, n)?, monomial(b, n)?);
            (b.0 != 0.0).then(|| (a.0 / b.0, a.1 - b.1, a.2 - b.2))?
        }
        Expr::Bin(BinOp::Pow, a, k) => {
            let k = exact(k, &|_| None)?;
            let (c, p, q) = monomial(a, n)?;
            let whole = small(&k);
            (c > 0.0 && (q == 0 || whole.is_some())).then(|| (c.powf(k.to_f64().value()), p * k, q * whole.unwrap_or(0) as i32))?
        }
        _ => return None,
    })
}

/// 和の頭の項（いちばん速く増える項）
pub(super) fn leading(e: &Expr, n: &str) -> Option<(f64, Rat, i32)> {
    fn parts(e: &Expr, minus: bool, out: &mut Vec<Expr>) {
        match e {
            Expr::Bin(op @ (BinOp::Add | BinOp::Sub), a, b) => {
                parts(a, minus, out);
                parts(b, minus != (*op == BinOp::Sub), out);
            }
            e => out.push(if minus { Expr::Neg(Box::new(e.clone())) } else { e.clone() }),
        }
    }
    let mut all = Vec::new();
    parts(e, false, &mut all);
    let all: Vec<(f64, Rat, i32)> = all.iter().map(|t| monomial(t, n)).collect::<Option<Vec<_>>>()?.into_iter().filter(|t| t.0 != 0.0).collect();
    let top = all.iter().max_by(|a, b| a.1.cmp(&b.1).then(a.2.cmp(&b.2)))?.clone();
    let c: f64 = all.iter().filter(|t| t.1 == top.1 && t.2 == top.2).map(|t| t.0).sum();
    (c.abs() > 1e-9).then_some((c, top.1, top.2))
}

/// 漸化式の、初めの項によらない増え方と、その理由
fn growth(page: &Page) -> Option<(Growth, &'static str)> {
    let (rule, n) = (page.rule, page.rule.var.as_str());
    let used = calls(&rule.body, &rule.name);
    // 係数: 呼び出しについて 1 次
    let zero = replaced(&rule.body, &rule.name, &|_| Some(num(0)))?;
    let mut weights: Vec<(Rat, Step)> = Vec::new();
    for a in &used {
        let only = replaced(&rule.body, &rule.name, &|x| Some(num(i64::from(x == a))))?;
        let twice = replaced(&rule.body, &rule.name, &|x| Some(num(2 * i64::from(x == a))))?;
        // 加える式を引いた残り（$\log$ のある式も、引けば消える）
        let free = crate::eval::Params::new();
        let at = |e: &Expr, k: i64| crate::discrete::complex_letters::value(&put(&bin(BinOp::Sub, e.clone(), zero.clone()), n, &num(k)).substitute(&|v| page.sheet.params.get(v).map(|c| Expr::Num(c.re))), &free).map(|v| v.0.re);
        // 2 つの番号で、係数が同じ数で、1 次
        let w = (at(&only, 64)? * 5040.0).round();
        let near = |v: f64, by: f64| (v * 5040.0 - by * w).abs() < 1e-3;
        let plain = [64, 4096].iter().all(|k| (|| Some(near(at(&only, *k)?, 1.0) && near(at(&twice, *k)?, 2.0)))() == Some(true));
        let w = Rat::from(w as i64) / Rat::from(5040);
        (plain && w > Rat::ZERO).then_some(())?;
        weights.push((w, step(a, n)?));
    }
    let free = page.sheet.params;
    let rest = zero.substitute(&|v| free.get(v).map(|c| Expr::Num(c.re)));
    let nothing = exact(&put(&rest, n, &num(7)), &|_| None) == Some(Rat::ZERO) && exact(&put(&rest, n, &num(12)), &|_| None) == Some(Rat::ZERO);
    let drive = if nothing { None } else { Some(leading(&rest, n).filter(|d| d.0 > 0.0)?) };
    // 加える式が無ければ、初めの項が正のときだけ
    let low = page.given.keys().next().copied();
    let positive = low.and_then(|k| page.term(k)).is_some_and(|v| v > Rat::ZERO);
    let nonnegative = low.is_none() || low.and_then(|k| page.term(k)).is_some_and(|v| v >= Rat::ZERO);
    if nothing && !positive || !nonnegative {
        return None;
    }
    if weights.iter().all(|w| matches!(w.1, Step::Back(_))) {
        let [(a, Step::Back(j))] = weights.as_slice() else { return None };
        if *a == Rat::ONE {
            let (_, p, q) = drive?;
            return (p > Rat::from(-1) && q >= 0).then(|| (Growth::Power(Expo::Rational(p + Rat::ONE), q), "和の増え方"));
        }
        (*a > Rat::ONE).then_some(())?;
        return Some((Growth::Exponential(if *j == 1 { format!("({})^({n})", shown(a)) } else { format!("({})^({n}/{j})", shown(a)) }), "等比数列の増え方"));
    }
    let parts: Vec<(Rat, Rat)> = weights.iter().map(|(w, s)| if let Step::Part(c, _) = s { Some((w.clone(), c.clone())) } else { None }).collect::<Option<_>>()?;
    let sum = |p: f64| -> f64 { parts.iter().map(|(a, c)| a.to_f64().value() * c.to_f64().value().powf(p)).sum() };
    // $\sum a_ic_i^p=1$ の p: 分数なら、分数のまま確かめる
    let (mut lo, mut hi) = (-40.0, 40.0);
    (sum(lo) > 1.0 && sum(hi) < 1.0).then_some(())?;
    for _ in 0..200 {
        let mid = (lo + hi) / 2.0;
        if sum(mid) > 1.0 { lo = mid } else { hi = mid }
    }
    let p = f64::midpoint(lo, hi);
    let same = |k: i64| -> bool {
        // p = k（整数）
        let power = |c: &Rat| (0..k.abs()).fold(Rat::ONE, |s, _| s * c.clone());
        k.abs() <= 40 && parts.iter().fold(Rat::ZERO, |s, (a, c)| s + if k < 0 { a.clone() / power(c) } else { a.clone() * power(c) }) == Rat::ONE
    };
    let rational = if same(p.round() as i64) && (p - p.round()).abs() < 1e-9 {
        Some(Rat::from(p.round() as i64))
    } else if let [(a, c)] = parts.as_slice() {
        // $a=b^{s/t}$
        (2..=6i64).find_map(|t| {
            let s = (p * t as f64).round() as i64;
            let power = |x: &Rat, k: i64| (0..k).fold(Rat::ONE, |s, _| s * x.clone());
            (s.abs() <= 60 && power(a, t) * (if s >= 0 { power(c, s) } else { Rat::ONE / power(c, -s) }) == Rat::ONE).then(|| Rat::from(s) / Rat::from(t))
        })
    } else {
        None
    };
    let own = || -> Option<Expo> {
        match (&rational, parts.as_slice()) {
            (Some(r), _) => Some(Expo::Rational(r.clone())),
            (None, [(a, c)]) => Some(Expo::Log(small(&(Rat::ONE / c.clone()))?, shown(a))),
            _ => None,
        }
    };
    const WHY: &str = "マスター定理";
    let Some((_, q, logs)) = drive else { return Some((Growth::Power(own()?, 0), WHY)) };
    let gap = q.to_f64().value() - p;
    if rational.as_ref() == Some(&q) {
        return match logs {
            k if k >= 0 => Some((Growth::Power(Expo::Rational(q), k + 1), WHY)),
            -1 => None,
            _ => Some((Growth::Power(Expo::Rational(q), 0), WHY)),
        };
    }
    if gap.abs() < 1e-6 {
        return None;
    }
    Some((if gap > 0.0 { Growth::Power(Expo::Rational(q), logs) } else { Growth::Power(own()?, 0) }, WHY))
}

impl Growth {
    /// $n^p(\log n)^q$ どうしなら、次数で直に比べる（$n^{\log_23}$ と $n\log n$）
    fn against(&self, mark: &str, of: &str, n: &str) -> Option<String> {
        let (c, p2, q2) = leading(&crate::parser::parse(of).ok()?, n)?;
        (c > 0.0).then_some(())?;
        let Growth::Power(p, q) = self else { return None };
        let order = match p {
            Expo::Rational(p) => p.cmp(&p2).then(q.cmp(&q2)),
            Expo::Log(b, a) => {
                let (top, bottom) = a.split_once('/').unwrap_or((a, "1"));
                let p = (top.parse::<f64>().ok()? / bottom.parse::<f64>().ok()?).ln() / (*b as f64).ln();
                let gap = p - p2.to_f64().value();
                (gap.abs() > 1e-9).then(|| gap.total_cmp(&0.0))?
            }
        };
        let truth = match mark {
            "O" => order.is_le(),
            "o" => order.is_lt(),
            "{Omega}" => order.is_ge(),
            _ => order.is_eq(),
        };
        let word = match order {
            std::cmp::Ordering::Less => "右辺の中の式より遅く増えます",
            std::cmp::Ordering::Equal => "右辺の中の式と同じ速さで増えます",
            std::cmp::Ordering::Greater => "右辺の中の式より速く増えます",
        };
        Some(format!("{}。左辺は Θ({}) で、{word}", if truth { "成り立つ（真）" } else { "成り立たない（偽）" }, self.shown(n)))
    }

    /// 計算エンジンの文
    fn text(&self, n: &str) -> String {
        match self {
            Growth::Exponential(t) => t.clone(),
            Growth::Power(p, q) => {
                let head = match p {
                    Expo::Rational(p) if *p == Rat::ZERO => "1".to_string(),
                    Expo::Rational(p) => format!("{n}^({p})"),
                    Expo::Log(b, a) => format!("{n}^(@logbase({b}) ({a}))"),
                };
                if *q == 0 { head } else { format!("{head}*(ln {n})^({q})") }
            }
        }
    }

    /// 画面の文
    fn shown(&self, n: &str) -> String {
        match self {
            Growth::Exponential(t) => t.replace(&format!("^({n})"), &format!("^{n}")),
            Growth::Power(p, q) => {
                let head = match p {
                    Expo::Rational(p) if *p == Rat::ZERO => String::new(),
                    Expo::Rational(p) if *p == Rat::ONE => n.to_string(),
                    Expo::Rational(p) if p.is_int() => format!("{n}^{p}"),
                    Expo::Rational(p) => format!("{n}^({p})"),
                    Expo::Log(b, a) => format!("{n}^(log_{b} {a})"),
                };
                let logs = match q {
                    0 => String::new(),
                    1 => format!("log {n}"),
                    q => format!("(log {n})^{q}"),
                };
                match (head.is_empty(), logs.is_empty()) {
                    (true, true) => "1".into(),
                    (false, false) => format!("{head} {logs}"),
                    _ => head + &logs,
                }
            }
        }
    }
}

pub(crate) fn read(line: &str, sheet: &Sheet, notes: &mut Vec<String>) -> Read {
    // 漸化式の行と、初めの項の行
    let known = |l: &str| {
        let Some((a, b)) = l.split_once('=') else { return false };
        let name: String = a.trim().chars().take_while(|c| !matches!(c, '(' | '_' | ' ')).collect();
        !name.is_empty() && a.contains('(') && (b.contains(&format!("{name}(")) || b.contains(&format!("{name}_(")) || crate::generic::Scan::new(a).is_some_and(|s| s.names() == [name.clone()]))
    };
    Ok(guarded(told(line.trim(), sheet, notes), line.trim(), sheet, &known))
}

fn told(t: &str, sheet: &Sheet, notes: &mut Vec<String>) -> Option<String> {
    // 字の並びだけで、漸化式らしい行が一覧にあるかを見る
    let quick = |l: &String| l.split_once('=').is_some_and(|(h, r)| {
        let h = h.trim();
        let name: String = h.chars().take_while(|c| !matches!(c, '(' | '_' | ' ')).collect();
        !name.is_empty() && name.len() <= 8 && h.contains('(') && (r.contains(&format!("{name}(")) || r.contains(&format!("{name}_(")) || r.contains(&format!("{name} (")))
    });
    if t.starts_with('@') && !t.starts_with("@toward") || !sheet.lines.iter().any(quick) {
        return None;
    }
    let names = names(sheet);
    let rules = rules(sheet, &names);
    let rule = rules.iter().find(|r| {
        let own = crate::generic::Scan::new(t).is_some_and(|s| s.names().contains(&r.name));
        // 同じ名前の漸化式の形の行が 2 つあれば、上の行が決める行で、下の行は主張
        let first = rules.iter().find(|o| o.name == r.name).is_some_and(|o| o.row == r.row);
        own && first && rules.iter().filter(|o| o.name == r.name && o.row != t).count() <= 1
    })?;
    let done = |kind: String| Some(answer(Answer { kind, latex: String::new() }));
    // $g,a\in G$, $a_{n+1}=ga_n$ は、積の順を替えられない
    let used = crate::generic::Scan::new(&rule.row).map(|s| s.names()).unwrap_or_default();
    if super::sequence_letters::elements(&sheet.lines.iter().map(|l| l.trim()).collect::<Vec<_>>(), &|m| used.contains(m)) {
        return None;
    }
    let settled: Vec<(String, Expr)> = sheet
        .others
        .iter()
        .map(|l| l.trim())
        .filter(|l| *l != t)
        .filter_map(|l| {
            let (a, b) = sides(l)?;
            let n = crate::views::set_of_sets::name_of(a).filter(|n| !sheet.params.contains_key(n))?;
            Some((n, crate::parser::parse_with(&lettered(b, &names), &names).ok()?))
        })
        .collect();
    let hidden = std::cell::Cell::new(false);
    let filled = |e: Expr| -> Expr {
        let mut e = e;
        for _ in 0..4 {
            e = e.substitute(&|n| {
                let by = settled.iter().find(|s| s.0 == n)?.1.clone();
                hidden.set(hidden.get() || by.uses_var(&rule.var));
                Some(by)
            });
        }
        e
    };
    let parse = |x: &str| crate::parser::parse_with(&lettered(x, &names), &names).ok().map(&filled).and_then(|e| inlined(&e, sheet, Some(&rule.name)));
    let body = inlined(&filled(rule.body.clone()), sheet, Some(&rule.name))?;
    if hidden.get() {
        return None;
    }
    let rule = &Rule { name: rule.name.clone(), called: rule.called, var: rule.var.clone(), body, row: rule.row.clone() };
    let mut page = Page { rule, given: BTreeMap::new(), rows: Vec::new(), sheet, memo: RefCell::default(), put: BTreeMap::new() };
    // 初めの項: スライダー y_0=1 と、行 T(1)=0。同じ番号は上の行
    for (n, v) in sheet.params {
        if let Some(k) = n.strip_prefix(rule.name.as_str()).and_then(|k| k.parse::<i64>().ok()).filter(|_| v.im == 0.0) {
            page.given.insert(k, Expr::Num(v.re));
        }
    }
    for l in sheet.lines.iter().map(|l| l.trim()) {
        let Some((a, b)) = sides(l) else { continue };
        let (Some(a), Some(b)) = (parse(a), parse(b)) else { continue };
        let Some(k) = call(&a).filter(|c| c.0 == rule.name).and_then(|c| small(&exact(c.1, &|_| None)?)) else { continue };
        if !calls(&b, &rule.name).is_empty() || page.term(k).is_some() {
            page.memo.borrow_mut().clear();
            continue;
        }
        page.memo.borrow_mut().clear();
        page.given.insert(k, b);
        page.rows.push(l.to_string());
    }
    let n = rule.var.as_str();
    let called = |k: &dyn std::fmt::Display| if rule.called { format!("{}({k})", rule.name) } else { format!("{}_{k}", crate::expand::screen_name(&rule.name)) };

    // $P(n)=\prod_{k=1}^nk$ の下の $P(n+1)=(n+1)P(n)$ は、決める行でなく、確かめる等式
    if t == rule.row && sheet.others.iter().map(|l| l.trim()).any(|l| l != t && crate::derivatives::decides(l, &rule.name) && !rules.iter().any(|r| r.row == l)) && sheet.functions().get(&rule.name).is_some_and(|f| f.0 == [rule.var.clone()]) {
        return None;
    }
    if t == rule.row {
        if !rule.called {
            return None;
        }
        let order = growth(&page).map_or(String::new(), |(g, why)| format!("。{why}から {}({n}) = Θ({})", rule.name, g.shown(n)));
        return done(format!("{} の漸化式{order}", rule.name));
    }
    if rule.called && page.rows.iter().any(|l| l == t) {
        return done(format!("漸化式の初めの項 {t}"));
    }

    // 漸近の主張
    let (toward, text) = match t.strip_prefix("@toward(") {
        Some(rest) => {
            let end = crate::views::set_of_sets::matching(&t["@toward".len()..])?;
            let to: String = rest[..end - 1].chars().filter(|c| !c.is_whitespace()).collect();
            (to == format!("{n},∞")).then_some(())?;
            (true, rest[end..].trim())
        }
        None => (false, t),
    };
    let (left, right) = match sides(text) {
        Some(s) => s,
        None => {
            // $T(n)\in O(n\log n)$・値だけの行 $T(8)$・大小
            if let Some((l, r)) = text.split_once('∈').filter(|(_, r)| marked(r).is_some()) {
                (l.trim(), r.trim())
            } else {
                return valued(text, &page, &parse).or_else(|| larger(text, &page, &parse, notes)).or_else(|| bounded(text, &mut page, &parse));
            }
        }
    };
    if let Some((mark, of)) = marked(right) {
        let l = parse(left)?;
        let (_, a, _) = call(&l).filter(|c| c.0 == rule.name)?;
        (*a == Expr::Var(n.into())).then_some(())?;
        let (g, why) = growth(&page).or_else(|| constants(&page, notes))?;
        notes.push(format!("{why}から {}({n}) = Θ({})", rule.name, g.shown(n)));
        if let Some(kind) = g.against(mark, of, n) {
            return done(kind);
        }
        let (own, of) = (g.text(n), of.to_string());
        let head = format!("@toward({n},∞)");
        return Some(if mark == "{Omega}" { format!("{head}({of})=O({own})") } else { format!("{head}({own})={mark}({of})") });
    }
    if toward {
        return None;
    }
    let (l, r) = (parse(left)?, parse(right)?);
    let all: Vec<Expr> = calls(&l, &rule.name).into_iter().chain(calls(&r, &rule.name)).collect();
    if all.is_empty() {
        return None;
    }
    let open = page.open(&[&l, &r]);
    // 数だけの数列は、番号の入った文の道が読む。$x_{n+1}$ と $x_n$ の入った等式だけ、ここで
    if !rule.called && open.is_empty() && !page.given.is_empty() {
        return None;
    }

    // 番号がどれも数
    if all.iter().all(|a| exact(a, &|_| None).is_some()) {
        let value = |e: &Expr| {
            exact(e, &|e| match call(e) {
                Some((m, a, _)) if m == rule.name => page.term(small(&exact(a, &|_| None)?)?),
                _ => page.leaf(e),
            })
        };
        let (p, q) = (value(&l)?, value(&r)?);
        return done(if p == q { format!("成り立つ（真）（漸化式から計算しました。値は {}）", shown(&p)) } else { format!("成り立たない（偽）（漸化式から計算すると、左辺 {}・右辺 {}）", shown(&p), shown(&q)) });
    }

    // 一般項
    if let Some((_, at, _)) = call(&l).filter(|c| c.0 == rule.name) {
        if calls(&r, &rule.name).iter().all(|a| exact(a, &|_| None).is_some()) {
            if let Some(v) = closed(&mut page, at, &r, &open) {
                return match v {
                    Verdict::True => {
                        let low = page.given.keys().next().map_or(String::new(), |k| format!("。初めの項 {} も合います", called(k)));
                        // 割る漸化式で項が決まるのは、割り切れる番号だけ
                        let powers = calls(&rule.body, &rule.name).iter().find_map(|a| if let Some(Step::Part(c, _)) = step(a, n) { small(&(Rat::ONE / c)) } else { None });
                        let over = powers.map_or(String::new(), |b| format!("{n} = {b}^k（k = 0, 1, 2, …）のどれでも、"));
                        done(format!("成り立つ（真）。{over}書いた式は漸化式を満たします{low}（{} についての帰納法）", if powers.is_some() { "k" } else { n }))
                    }
                    Verdict::False(why) => done(format!("成り立たない（偽）。反例: {why}")),
                };
            }
            return None;
        }
    }
    once(&page, &l, &r, &all)
}

/// 値を決めていない正の定数のある漸化式 $T(n)=2T(n/2)+cn$ の増え方: 定数を $\frac12,1,3$ にして、どれでも同じ増え方のときだけ
/// （呼び出しの係数や引数にある文字は、増え方を変えるので読まない）
fn constants(page: &Page, notes: &mut Vec<String>) -> Option<(Growth, &'static str)> {
    let (rule, n) = (page.rule, page.rule.var.as_str());
    let mut letters = Vec::new();
    rule.body.collect_vars(&mut letters);
    page.given.values().for_each(|e| e.collect_vars(&mut letters));
    letters.sort();
    letters.dedup();
    letters.retain(|v| v != n && !page.sheet.params.contains_key(v));
    if letters.is_empty() || calls(&rule.body, &rule.name).iter().any(|a| letters.iter().any(|v| a.uses_var(v))) {
        return None;
    }
    let with = |e: &Expr, c: f64| e.substitute(&|v| letters.iter().any(|l| l == v).then_some(Expr::Num(c)));
    // 係数の和
    let weight = |body: &Expr| -> Option<f64> {
        let all = |k: i64| replaced(body, &rule.name, &|_| Some(num(k))).and_then(|e| crate::discrete::complex_letters::value(&put(&e, n, &num(64)), page.sheet.params)).map(|v| v.0.re);
        Some(all(1)? - all(0)?)
    };
    let mut out: Option<((Growth, &'static str), String, f64)> = None;
    for c in [0.5, 1.0, 3.0] {
        let body = with(&rule.body, c);
        let w = weight(&body)?;
        let one = Rule { name: rule.name.clone(), called: rule.called, var: rule.var.clone(), body, row: rule.row.clone() };
        let given = page.given.iter().map(|(k, e)| (*k, with(e, c))).collect();
        let now = growth(&Page { rule: &one, given, rows: Vec::new(), sheet: page.sheet, memo: RefCell::default(), put: BTreeMap::new() })?;
        let text = now.0.text(n);
        if let Some((_, t, v)) = &out {
            (*t == text && (v - w).abs() < 1e-9).then_some(())?;
        }
        out = Some((now, text, w));
    }
    notes.push(format!("{} は正の定数と読みました", letters.iter().map(|v| crate::expand::screen_name(v)).collect::<Vec<_>>().join("・")));
    out.map(|o| o.0)
}

/// 右辺が `O(…)`・`{Theta}(…)`・`{Omega}(…)`・`o(…)` だけなら、印と中身
fn marked(r: &str) -> Option<(&'static str, &str)> {
    ["O", "o", "{Theta}", "{Omega}"].into_iter().find_map(|m| {
        let rest = r.trim().strip_prefix(m)?.trim_start();
        (rest.starts_with('(') && crate::views::set_of_sets::matching(rest)? == rest.len() - 1).then(|| (m, rest[1..rest.len() - 1].trim()))
    })
}

/// 値だけの行 $T(8)$
fn valued(t: &str, page: &Page, parse: &dyn Fn(&str) -> Option<Expr>) -> Option<String> {
    if !page.rule.called || !outside(t, |c| "=<>≤≥≠∈".contains(c)).is_empty() {
        return None;
    }
    let e = parse(t)?;
    let v = exact(&e, &|e| match call(e) {
        Some((m, a, _)) if m == page.rule.name => page.term(small(&exact(a, &|_| None)?)?),
        _ => page.leaf(e),
    })?;
    Some(shown(&v))
}

/// 漸化式を 1 回入れた不等式 $x_{n+1}\ge\sqrt a$: 前の項と、決めていない文字がどの正の数でも成り立つとき、真と答える
fn larger(t: &str, page: &Page, parse: &dyn Fn(&str) -> Option<Expr>, notes: &mut Vec<String>) -> Option<String> {
    let rule = page.rule;
    let cuts = outside(t, |c| "=<>≤≥≠∈,⇒⇔∧∨".contains(c));
    let (at, end) = match cuts.as_slice() {
        [(k, c @ ('<' | '>' | '≤' | '≥'))] => (*k, k + c.len_utf8()),
        [(k, '<' | '>'), (j, '=')] if *j == k + 1 => (*k, k + 2),
        _ => return None,
    };
    let (l, r) = (parse(t[..at].trim())?, parse(t[end..].trim())?);
    let all: Vec<Expr> = calls(&l, &rule.name).into_iter().chain(calls(&r, &rule.name)).collect();
    let mut vars = Vec::new();
    all.iter().for_each(|a| a.collect_vars(&mut vars));
    let [v] = vars.as_slice() else { return None };
    (!page.sheet.params.contains_key(v)).then_some(())?;
    let places: Vec<i64> = all.iter().map(|a| line_in(a, v).filter(|(c, _)| *c == Rat::ONE).and_then(|(_, d)| small(&d))).collect::<Option<_>>()?;
    let top = *places.iter().max()?;
    // 規則の中の前の項は 1 つだけ
    let back = calls(&rule.body, &rule.name);
    let ([Step::Back(1)], true) = (back.iter().map(|a| step(a, &rule.var)).collect::<Option<Vec<_>>>()?.as_slice(), places.iter().all(|p| *p == top || *p == top - 1)) else { return None };
    // 文のまま入れる
    let (_, body) = sides(&rule.row)?;
    let (head, _) = sides(&rule.row)?;
    let shift = { let h = crate::parser::parse_with(head, std::slice::from_ref(&rule.name)).ok()?; let (_, a, _) = call(&h)?; small(&line_in(a, &rule.var)?.1)? };
    let word = crate::generic::written(&rule.name);
    let put_all = |t: &str, by: &dyn Fn(i64) -> Option<String>, n: &str| -> Option<String> {
        let open = if rule.called { format!("{word}(") } else { format!("{word}_(") };
        let (mut out, mut rest) = (String::new(), t);
        while let Some(k) = rest.find(&open) {
            let from = k + open.len() - 1;
            let end = from + crate::views::set_of_sets::matching(&rest[from..])?;
            let (c, d) = line_in(&crate::parser::parse(&rest[from + 1..end]).ok()?, n)?;
            (c == Rat::ONE).then_some(())?;
            out += &rest[..k];
            out += &format!(" ({}) ", by(small(&d)?)?);
            rest = &rest[end + 1..];
        }
        Some(out + rest)
    };
    let next = put_all(body, &|d| (d == shift - 1).then(|| "u".to_string()), &rule.var)?;
    let free_of = |e: &str| crate::generic::Scan::new(e).map(|s| s.names());
    (!free_of(&next)?.contains(&rule.var)).then_some(())?;
    let text = put_all(t, &|d| if d == top { Some(next.clone()) } else { Some("u".into()) }, v)?;
    let mut names: Vec<String> = free_of(&text)?.into_iter().filter(|n| !page.sheet.params.contains_key(n)).collect();
    names.sort();
    names.dedup();
    (names.len() <= 4 && !names.contains(v) && names.iter().all(|n| crate::equation::coord_index(n).is_none() && !page.sheet.functions().contains_key(n))).then_some(())?;
    let heads: String = names.iter().map(|n| format!("@forall({}∈(0,∞)) ", crate::generic::written(n))).collect();
    let kind = crate::expand::isolated(|| crate::judge::statement_row(&format!("{heads}({text})"), page.sheet.params)?.ok().map(|p| crate::expand::kind_label().unwrap_or_else(|| p.kind_label())))?;
    kind.starts_with("成り立つ（真）").then_some(())?;
    let name = format!("{}_{}", crate::expand::screen_name(&rule.name), crate::expand::screen_name(v));
    notes.push(format!("漸化式を 1 回入れました。前の項 {name} などの文字は、どの正の数でもと読みました"));
    Some(answer(Answer { kind, latex: String::new() }))
}

/// 一般項との大小 $T(n)\le n\log_2n+n$: 右辺がちょうど一般項なら真、計算した項が越えれば偽
fn bounded(t: &str, page: &mut Page, parse: &dyn Fn(&str) -> Option<Expr>) -> Option<String> {
    let cuts = outside(t, |c| "=<>≤≥≠∈,⇒⇔∧∨".contains(c));
    let (at, end, less) = match cuts.as_slice() {
        [(k, c @ ('≤' | '≥'))] => (*k, k + c.len_utf8(), *c == '≤'),
        [(k, c @ ('<' | '>')), (j, '=')] if *j == k + 1 => (*k, k + 2, *c == '<'),
        _ => return None,
    };
    let (l, r) = (parse(t[..at].trim())?, parse(t[end..].trim())?);
    let (_, index, _) = call(&l).filter(|c| c.0 == page.rule.name)?;
    (calls(&r, &page.rule.name).is_empty() && *index == Expr::Var(page.rule.var.clone()) && page.open(&[&r]).is_empty()).then_some(())?;
    let n = page.rule.var.clone();
    let done = |kind: String| Some(answer(Answer { kind, latex: String::new() }));
    let low = *page.given.keys().next()?;
    for k in low..low + 130 {
        let (Some(p), Some(q)) = (page.term(k), crate::discrete::complex_letters::value(&put(&r, &n, &num(k)), page.sheet.params)) else { continue };
        let p = p.to_f64().value();
        if q.0.im == 0.0 && if less { p - q.0.re } else { q.0.re - p } > 1e-6 * (1.0 + p.abs()) {
            return done(format!("成り立たない（偽）。反例: {n} = {k} のとき、漸化式から {p}・右辺 {:.4}", q.0.re));
        }
    }
    matches!(closed(page, index, &r, &[]), Some(Verdict::True)).then(|| done("成り立つ（真）。右辺は漸化式の一般項なので、等号で成り立ちます（番号についての帰納法）".into()))?
}

/// 主張 $T(at)=r$ が、漸化式と初めの項から出るか
fn closed(page: &mut Page, at: &Expr, r: &Expr, open: &[String]) -> Option<Verdict> {
    let (rule, n) = (page.rule, page.rule.var.clone());
    let steps: Vec<Step> = calls(&rule.body, &rule.name).iter().map(|a| step(a, &n)).collect::<Option<_>>()?;
    // 右辺の、数の番号の項 $T(0)$ は、初めの項か文字
    let letter = |k: i64| Expr::Var(format!("{}{k}", rule.name));
    let fill = |e: &Expr| replaced(e, &rule.name, &|a| {
        let k = small(&exact(a, &|_| None)?)?;
        Some(page.given.get(&k).cloned().unwrap_or_else(|| letter(k)))
    });
    let r = fill(r)?;
    let mut vars = Vec::new();
    at.collect_vars(&mut vars);
    let [v] = vars.as_slice() else { return None };
    if page.sheet.params.contains_key(v) {
        return None;
    }
    let back: Option<Vec<i64>> = steps.iter().map(|s| if let Step::Back(j) = s { Some(*j) } else { None }).collect();
    let samples: Vec<Rat> = [(1, 2), (2, 3), (3, 1), (5, 2), (4, 3), (7, 5), (6, 1), (5, 4)].iter().map(|(a, b)| Rat::from(*a) / Rat::from(*b)).collect();
    let told = |put: &BTreeMap<String, Rat>| put.iter().filter(|(k, _)| open.contains(k)).map(|(k, v)| format!("{} = {v}、", crate::expand::screen_name(k))).collect::<String>();

    if let Some(back) = back {
        // $T(n+c)=r(n)$ → $T(n)=r(n-c)$
        let (c, d) = line_in(at, v)?;
        let d = small(&d).filter(|_| c == Rat::ONE)?;
        let g = put(&r, v, &bin(BinOp::Sub, Expr::Var(n.clone()), num(d)));
        let depth = back.iter().copied().max()?;
        // 書いていない初めの項は、主張に出る文字 y_0 から
        let mut given = page.given.clone();
        if given.is_empty() {
            let mut seen = Vec::new();
            g.collect_vars(&mut seen);
            let low = seen.iter().filter_map(|s| s.strip_prefix(rule.name.as_str())?.parse::<i64>().ok()).min()?;
            (low..low + depth).for_each(|k| drop(given.insert(k, letter(k))));
        }
        let low = *given.keys().next()?;
        (low..low + depth).all(|k| given.contains_key(&k)).then_some(())?;
        let page_of = Symbols { var: &n, base: None, sheet: page.sheet };
        let held = (|| {
            let next = replaced(&rule.body, &rule.name, &|a| Some(put(&g, &n, a)))?;
            let same = page_of.read(&g)?.same(&page_of.read(&next)?)?;
            let first = given.iter().all(|(k, e)| (|| page_of.read(&put(&g, &n, &num(*k)))?.same(&page_of.read(e)?))() == Some(true));
            Some(same && first)
        })();
        if held == Some(true) {
            page.given = given;
            return Some(Verdict::True);
        }
        // 反例: 文字に数を入れて、初めの何項か
        page.given = given;
        let mut all = page.open(&[&r]);
        all.retain(|x| x != v);
        for (k, x) in all.iter().enumerate() {
            page.put.insert(x.clone(), samples[k % samples.len()].clone() + Rat::from((k / samples.len()) as i64));
        }
        page.memo.borrow_mut().clear();
        for k in low..low + 9 {
            let (Some(p), Some(q)) = (page.term(k), exact(&put(&g, &n, &num(k)), &|e| page.leaf(e))) else { continue };
            if p != q {
                return Some(Verdict::False(format!("{}{n} = {k} のとき、漸化式から {}・書いた式 {}", told(&page.put), shown(&p), shown(&q))));
            }
        }
        return None;
    }

    // 割る漸化式: どれも同じ 1/b
    let parts: Vec<(i64, bool)> = steps.iter().map(|s| if let Step::Part(c, r) = s { small(&(Rat::ONE / c.clone())).map(|b| (b, *r)) } else { None }).collect::<Option<_>>()?;
    let b = parts.first()?.0;
    (parts.iter().all(|p| p.0 == b) && page.given.keys().next() == Some(&1)).then_some(())?;
    let rounded = parts.iter().any(|p| p.1);
    // 番号 k での $T(n)$ の、書いた式の値
    let direct = *at == Expr::Var(v.clone());
    let index = if direct {
        None
    } else {
        // $T(b^k)=r(k)$
        let Expr::Bin(BinOp::Pow, c, k) = at else { return None };
        let whole = exact(c, &|_| None)? == Rat::from(b) && **k == Expr::Var(v.clone());
        whole.then_some(())?;
        Some(())
    };
    let first = page.given.get(&1)?.clone();
    let same = |a: &Frac, b: &Frac| a.same(b);
    let held = (|| {
        if index.is_some() {
            let s = Symbols { var: v, base: None, sheet: page.sheet };
            let n_of = bin(BinOp::Pow, num(b), Expr::Var(v.clone()));
            let before = put(&r, v, &bin(BinOp::Sub, Expr::Var(v.clone()), num(1)));
            let next = put(&replaced(&rule.body, &rule.name, &|_| Some(before.clone()))?, &n, &n_of);
            return Some(same(&s.read(&r)?, &s.read(&next)?)? && same(&s.read(&put(&r, v, &num(0)))?, &s.read(&first)?)?);
        }
        let s = Symbols { var: &n, base: Some(b), sheet: page.sheet };
        let g = put(&r, v, &Expr::Var(n.clone()));
        let before = put(&g, &n, &bin(BinOp::Div, Expr::Var(n.clone()), num(b)));
        let next = replaced(&rule.body, &rule.name, &|_| Some(before.clone()))?;
        Some(same(&s.read(&g)?, &s.read(&next)?)? && same(&s.read(&put(&g, &n, &num(1)))?, &s.read(&first)?)?)
    })();
    let mut all = page.open(&[&r]);
    all.retain(|x| x != v);
    for (k, x) in all.iter().enumerate() {
        page.put.insert(x.clone(), samples[k % samples.len()].clone());
    }
    page.memo.borrow_mut().clear();
    let mut places: Vec<(i64, i64)> = (0..9u32).map(|k| (i64::from(k), b.pow(k))).collect();
    if rounded && direct {
        places.extend((1..60).map(|k| (k, k)));
    }
    for (k, at_n) in places {
        let (Some(p), Some(q)) = (page.term(at_n), exact(&put(&r, v, &num(if direct { at_n } else { k })), &|e| page.leaf(e))) else { continue };
        if p != q {
            return Some(Verdict::False(format!("{}{v} = {} のとき、漸化式から {}・書いた式 {}", told(&page.put), if direct { at_n } else { k }, shown(&p), shown(&q))));
        }
    }
    // 端数を丸める漸化式の、割り切れない番号は確かめていない
    (held == Some(true) && !(rounded && direct)).then_some(Verdict::True)
}

/// いちばん小さい番号 $n+$`low` から `order` 個の項だけが残るまで、漸化式を入れる。残った項は文字
fn lowered(e: &Expr, rule: &Rule, v: &str, low: i64, order: i64) -> Option<Expr> {
    replaced(e, &rule.name, &|a| {
        let (_, d) = line_in(a, v).filter(|(c, _)| *c == Rat::ONE)?;
        let at = small(&d)?;
        if at < low + order {
            return Some(Expr::Var(HELD.get(usize::try_from(at - low).ok()?)?.to_string()));
        }
        let next = put(&rule.body, &rule.var, &bin(BinOp::Add, Expr::Var(v.into()), num(at)));
        lowered(&next, rule, v, low, order)
    })
}

/// 残った項の文字
const HELD: [&str; 4] = ["u", "v", "s", "q"];

/// 漸化式を入れた等式: 先の項を右辺で、残った項を文字で
fn once(page: &Page, l: &Expr, r: &Expr, all: &[Expr]) -> Option<String> {
    let rule = page.rule;
    let mut vars = Vec::new();
    all.iter().for_each(|a| a.collect_vars(&mut vars));
    let [v] = vars.as_slice() else { return None };
    let places: Vec<i64> = all.iter().map(|a| line_in(a, v).filter(|(c, _)| *c == Rat::ONE).and_then(|(_, d)| small(&d))).collect::<Option<_>>()?;
    let (top, low) = (*places.iter().max()?, *places.iter().min()?);
    let order = calls(&rule.body, &rule.name).iter().map(|a| if let Some(Step::Back(j)) = step(a, &rule.var) { Some(j) } else { None }).collect::<Option<Vec<_>>>()?.into_iter().max()?;
    (top >= low + order && top - low <= 8).then_some(())?;
    let free: Vec<String> = { let mut f = Vec::new(); l.collect_vars(&mut f); r.collect_vars(&mut f); rule.body.collect_vars(&mut f); f };
    if free.iter().any(|f| HELD.contains(&f.as_str()) && f != v) {
        return None;
    }
    let side = |e: &Expr| lowered(e, rule, v, low, order);
    let (p, q) = (side(l)?, side(r)?);
    let name = crate::expand::screen_name(&rule.name);
    let kind = match compared(&p, &q, page.sheet)? {
        Verdict::True => format!("成り立つ（真）。漸化式を入れると、両辺が決まるどの {name}_{} でも同じ式です", crate::expand::screen_name(v)),
        Verdict::False(why) => format!("成り立たない（偽）。漸化式を入れた反例: {}", HELD.iter().enumerate().fold(why, |w, (k, h)| {
            let at = low + k as i64;
            let index = match at {
                0 => crate::expand::screen_name(v),
                at if at > 0 => format!("({} + {at})", crate::expand::screen_name(v)),
                at => format!("({} − {})", crate::expand::screen_name(v), -at),
            };
            w.split('、').map(|p| p.strip_prefix(&format!("{h} = ")).map_or_else(|| p.to_string(), |r| format!("{name}_{index} = {r}"))).collect::<Vec<_>>().join("、")
        })),
    };
    Some(answer(Answer { kind, latex: String::new() }))
}
