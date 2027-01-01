//! 決めていない関数のフーリエ変換・ラプラス変換・畳み込みの公式（どの関数でも成り立つか）。
//!
//! | 書いた行 | 決め方 |
//! |---|---|
//! | $f*g=g*f$・$(f*g)'=f'*g$・$f*\delta=f$ | 両辺のフーリエ変換を比べる（変換は 1 対 1） |
//! | $\mathcal F[f*g]=\mathcal F[f]\mathcal F[g]$・$\widehat{f'}(\xi)=2\pi i\xi\hat f(\xi)$ | 変換の中の微分・平行移動・$x$ を掛ける・畳み込みを、$\hat f$ の式に |
//! | $\mathcal L[tf(t)](s)=-F'(s)$・$\mathcal L[f*g]=\mathcal L[f]\mathcal L[g]$ | 同じことを、片側の積分で（$f(0)$ の項が付く） |
//! | $\int\lvert f\rvert^2dx=\int\lvert\hat f\rvert^2d\xi$・$\lVert f\rVert_2=\lVert\hat f\rVert_2$ | 両辺を $\int c(\omega)\,\hat f\,\overline{\hat g}\,d\omega$ の形に |
//!
//! 変換の約束 $\hat f(\omega)=A\int f(x)e^{\kappa x\omega}dx$ の $A$・$\kappa$ は、定義の行から読む。行が無ければ、$\xi$ なら $\kappa=-2\pi i$、$\omega$・$k$ なら $\kappa=-i$
//! とし、約束を変えると真偽が変わる式は、そのことを答える。
//!
//! 変換した式は、（$\omega$ の係数）×（決めていない関数の変換とその導関数の積）の和になる（[`Sum`]）。速く減る関数の変換はどんな速く減る関数にもなれるので、
//! 積の種類ごとの係数が全部 0 なら真、どれかが 0 でなければ、等しくならない関数がある。

use crate::exact::term::Term;
use crate::exact::vanish::{self, Zero};
use crate::generic::Scan;
use crate::parser::{parse_with, BinOp, Constant, Expr, Tok};
use crate::textbook::{Read, Sheet};
use crate::views::set_of_sets::{matching, split};

/// 変換の後の文字（ほかの名前とぶつからない）
const W: &str = "hat_w0";
/// 決めていない関数の文字
const LETTERS: [&str; 9] = ["f", "g", "h", "u", "v", "phi", "varphi", "psi", "y"];

// ---- 式の小さな道具 ----

pub(super) fn num(v: f64) -> Expr {
    Expr::Num(v)
}

pub(super) fn var(n: &str) -> Expr {
    Expr::Var(n.into())
}

pub(super) fn mul(a: &Expr, b: &Expr) -> Expr {
    match (a, b) {
        (Expr::Num(x), _) if *x == 1.0 => b.clone(),
        (_, Expr::Num(x)) if *x == 1.0 => a.clone(),
        _ => Expr::Bin(BinOp::Mul, Box::new(a.clone()), Box::new(b.clone())),
    }
}

pub(super) fn add(a: &Expr, b: &Expr) -> Expr {
    match (a, b) {
        (Expr::Num(x), _) if *x == 0.0 => b.clone(),
        (_, Expr::Num(x)) if *x == 0.0 => a.clone(),
        _ => Expr::Bin(BinOp::Add, Box::new(a.clone()), Box::new(b.clone())),
    }
}

pub(super) fn neg(a: &Expr) -> Expr {
    Expr::Neg(Box::new(a.clone()))
}

pub(super) fn sub(a: &Expr, b: &Expr) -> Expr {
    add(a, &neg(b))
}

pub(super) fn div(a: &Expr, b: &Expr) -> Expr {
    if matches!(b, Expr::Num(x) if *x == 1.0) { a.clone() } else { Expr::Bin(BinOp::Div, Box::new(a.clone()), Box::new(b.clone())) }
}

pub(super) fn pow(a: &Expr, n: u32) -> Expr {
    match n {
        0 => num(1.0),
        1 => a.clone(),
        n => Expr::Bin(BinOp::Pow, Box::new(a.clone()), Box::new(num(f64::from(n)))),
    }
}

pub(super) fn exp(a: &Expr) -> Expr {
    Expr::Bin(BinOp::Pow, Box::new(Expr::Const(Constant::E)), Box::new(a.clone()))
}

pub(super) fn abs(a: &Expr) -> Expr {
    Expr::Call(crate::functions::Func::Abs, vec![a.clone()])
}

pub(super) fn put(e: &Expr, x: &str, by: &Expr) -> Expr {
    crate::bound::put(e, x, by)
}

pub(super) fn uses(e: &Expr, x: &str) -> bool {
    let mut v = Vec::new();
    e.collect_vars(&mut v);
    v.iter().any(|n| n == x)
}

fn letters(e: &Expr) -> Vec<String> {
    let mut v = Vec::new();
    e.collect_vars(&mut v);
    v
}

/// 積を因数に
pub(super) fn factors<'a>(e: &'a Expr, out: &mut Vec<&'a Expr>) {
    match e {
        Expr::Bin(BinOp::Mul, a, b) => {
            factors(a, out);
            factors(b, out);
        }
        _ => out.push(e),
    }
}

/// 文字の入った数の計算
pub(super) struct Calc<'a> {
    pub sheet: &'a Sheet<'a>,
}

impl Calc<'_> {
    fn term(&self, e: &Expr) -> Option<Term> {
        let (t, a) = vanish::expr_with(e, self.sheet.params, &letters(e)).ok()?;
        (!t.has_division_by_zero()).then(|| vanish::simple(&t, &a))
    }

    /// 恒等的に 0 か。0 でなければ、その点と値
    pub(super) fn zero(&self, e: &Expr) -> Zero {
        let Ok((t, a)) = vanish::expr_with(e, self.sheet.params, &letters(e)) else { return Zero::Unknown };
        let found = vanish::decide(&t, &a, &[], self.sheet.params);
        if found != Zero::Unknown {
            return found;
        }
        // 複素数の式・負の文字: 点の値がはっきり 0 でなければ、0 でない
        let names = letters(e);
        const AT: [f64; 6] = [1.3, -0.7, 2.1, -1.6, 0.45, 3.2];
        for k in 0..4 {
            let point: Vec<(String, f64)> = names.iter().enumerate().map(|(j, n)| (n.clone(), AT[(j + k) % 6])).collect();
            let size = |e: &Expr| {
                let e = e.substitute(&|n| point.iter().find(|p| p.0 == n && !self.sheet.params.contains_key(n)).map(|p| num(p.1)));
                let p = crate::eval::Program::compile_with(&e, &[], self.sheet.params).ok()?;
                let mut out = [num_complex::Complex64::new(0.0, 0.0)];
                p.eval_batch(&[], &mut out);
                Some(out[0].norm()).filter(|v| v.is_finite())
            };
            if size(e).is_some_and(|v| v > 1e-7) {
                return Zero::Never(Vec::new(), f64::NAN);
            }
        }
        Zero::Unknown
    }

    /// 式を整理する
    pub(super) fn tidy(&self, e: &Expr) -> Expr {
        let Some(t) = self.term(e) else { return e.clone() };
        parse_with(&crate::exact::latex::to_engine(&t), &[]).unwrap_or_else(|_| e.clone())
    }

    pub(super) fn same(&self, a: &Expr, b: &Expr) -> bool {
        a == b || matches!(self.zero(&sub(a, b)), Zero::Always(_))
    }

    /// $\alpha x+\beta$ の $\alpha$・$\beta$
    pub(super) fn linear(&self, e: &Expr, x: &str) -> Option<(Expr, Expr)> {
        if matches!(e, Expr::Var(v) if v == x) {
            return Some((num(1.0), num(0.0)));
        }
        if !uses(e, x) {
            return Some((num(0.0), e.clone()));
        }
        let at = |v: f64| put(e, x, &num(v));
        let (b, a) = (self.tidy(&at(0.0)), self.tidy(&sub(&at(1.0), &at(0.0))));
        let gap = sub(e, &add(&mul(&a, &var(x)), &b));
        if !matches!(self.zero(&gap), Zero::Always(_)) {
            return None;
        }
        let tidy = |e: Expr| if matches!(self.zero(&e), Zero::Always(_)) { num(0.0) } else if self.same(&e, &num(1.0)) { num(1.0) } else { e };
        Some((tidy(a), tidy(b)))
    }
}

// ---- 係数 × 決めていない関数の値の積の和 ----

/// 決めていない関数の、k 回の導関数の `at` での値
#[derive(Clone, Debug)]
pub(super) struct Atom {
    pub name: String,
    pub order: u32,
    pub at: Expr,
}

#[derive(Clone, Debug)]
pub(super) struct Piece {
    pub coef: Expr,
    pub atoms: Vec<Atom>,
}

#[derive(Clone, Debug, Default)]
pub(super) struct Sum(pub Vec<Piece>);

impl Sum {
    pub(super) fn of(e: Expr) -> Sum {
        if matches!(&e, Expr::Num(x) if *x == 0.0) { Sum::default() } else { Sum(vec![Piece { coef: e, atoms: Vec::new() }]) }
    }

    pub(super) fn atom(name: &str, order: u32, at: Expr) -> Sum {
        Sum(vec![Piece { coef: num(1.0), atoms: vec![Atom { name: name.into(), order, at }] }])
    }

    pub(super) fn plus(mut self, o: Sum) -> Sum {
        self.0.extend(o.0);
        self
    }

    pub(super) fn times(&self, by: &Expr) -> Sum {
        Sum(self.0.iter().map(|p| Piece { coef: mul(by, &p.coef), atoms: p.atoms.clone() }).collect())
    }

    pub(super) fn product(&self, o: &Sum) -> Sum {
        Sum(self.0.iter().flat_map(|p| o.0.iter().map(|q| Piece { coef: mul(&p.coef, &q.coef), atoms: p.atoms.iter().chain(&q.atoms).cloned().collect() })).collect())
    }

    /// 文字 `x` で微分
    pub(super) fn slope(&self, x: &str) -> Sum {
        // 式のまま微分する（後で x に値を入れるので、微分の節は残さない）
        let d = |e: &Expr| crate::diff::diff(e, x).unwrap_or_else(|_| Expr::Binder { op: "diff".into(), var: x.into(), args: Vec::new(), body: Box::new(e.clone()) });
        let mut out = Vec::new();
        for p in &self.0 {
            if uses(&p.coef, x) {
                out.push(Piece { coef: d(&p.coef), atoms: p.atoms.clone() });
            }
            for (k, a) in p.atoms.iter().enumerate().filter(|(_, a)| uses(&a.at, x)) {
                let by = if matches!(&a.at, Expr::Var(_)) { num(1.0) } else { d(&a.at) };
                let mut atoms = p.atoms.clone();
                atoms[k].order += 1;
                out.push(Piece { coef: mul(&by, &p.coef), atoms });
            }
        }
        Sum(out)
    }

    pub(super) fn put(&self, x: &str, by: &Expr) -> Sum {
        Sum(self.0.iter().map(|p| Piece { coef: put(&p.coef, x, by), atoms: p.atoms.iter().map(|a| Atom { at: put(&a.at, x, by), ..a.clone() }).collect() }).collect())
    }

    /// 関数の値の積の種類ごとに集めた係数のうち、0 と言えないもの。`None` は決められないとき
    fn rest(&self, c: &Calc) -> Option<Option<(Vec<Atom>, Vec<(String, Term)>)>> {
        type Key = Vec<(String, u32, Term)>;
        let mut groups: Vec<(Key, Vec<Atom>, Expr)> = Vec::new();
        for p in &self.0 {
            let mut key: Key = p.atoms.iter().map(|a| Some((a.name.clone(), a.order, c.term(&a.at)?))).collect::<Option<_>>()?;
            key.sort_by_cached_key(|k| format!("{k:?}"));
            match groups.iter_mut().find(|g| g.0 == key) {
                Some(g) => g.2 = add(&g.2, &p.coef),
                None => groups.push((key, p.atoms.clone(), p.coef.clone())),
            }
        }
        let mut unsure = false;
        for (_, atoms, coef) in groups {
            match c.zero(&coef) {
                Zero::Always(_) => {}
                Zero::Never(p, _) => return Some(Some((atoms, p))),
                Zero::Unknown => unsure = true,
            }
        }
        (!unsure).then_some(None)
    }
}

/// 比べた答え
#[derive(Clone, Debug, PartialEq)]
pub(super) enum Told {
    Same,
    /// 係数の合わない、関数の値の積
    Differs(String),
}

pub(super) fn compare(l: &Sum, r: &Sum, c: &Calc) -> Option<Told> {
    let gap = l.clone().plus(r.times(&num(-1.0)));
    Some(match gap.rest(c)? {
        None => Told::Same,
        Some((atoms, _)) => Told::Differs(shown(&atoms)),
    })
}

/// 関数の値の積の、文の中での書き方
fn shown(atoms: &[Atom]) -> String {
    let names: Vec<String> = atoms.iter().map(|a| {
        let (hat, n) = a.name.strip_prefix('^').map_or((false, a.name.as_str()), |n| (true, n));
        let plain = n.split('·').map(crate::expand::screen_name).collect::<Vec<_>>().join("");
        let marks = match a.order { 0 => String::new(), k @ 1..=3 => "′".repeat(k as usize), k => format!("^({k})") };
        if hat { format!("{plain} の変換{}", if a.order == 0 { String::new() } else { format!("の {} 回の導関数", a.order) }) } else { format!("{plain}{marks} の値") }
    }).collect();
    if names.is_empty() { "関数を含まない項".into() } else { names.join("・") }
}

// ---- 変換 ----

/// 変換の約束 $\hat f(\omega)=A\int f(x)e^{\kappa x\omega}dx$
#[derive(Clone, Debug)]
struct Rule {
    laplace: bool,
    kappa: Expr,
    front: Expr,
}

impl Rule {
    /// $\kappa=-2\pi i$ か $-i$
    fn usual(angular: bool) -> Rule {
        let i = Expr::Const(Constant::I);
        let kappa = if angular { neg(&i) } else { neg(&mul(&mul(&num(2.0), &Expr::Const(Constant::Pi)), &i)) };
        Rule { laplace: false, kappa, front: num(1.0) }
    }

    fn laplace() -> Rule {
        Rule { laplace: true, kappa: num(-1.0), front: num(1.0) }
    }
}

struct Turn<'a> {
    rule: Rule,
    calc: &'a Calc<'a>,
    /// 積分の文字
    x: String,
    names: &'a [String],
    /// 決めていない関数どうしの積の変換があるか（その導関数との関係は見ないので、「偽」は言わない）
    products: std::cell::Cell<bool>,
}

impl Turn<'_> {
    fn w(&self) -> Expr {
        var(W)
    }

    /// 微分 1 回の倍率 $-\kappa\omega$
    fn rate(&self) -> Expr {
        mul(&neg(&self.rule.kappa), &self.w())
    }

    /// 関数 $\varphi(x)$ の変換 `base` から、$\varphi(\alpha x+\beta)$ の変換
    fn moved(&self, base: Sum, e: &Expr) -> Option<Sum> {
        let (a, b) = self.calc.linear(e, &self.x)?;
        if matches!(&a, Expr::Num(v) if *v == 0.0) {
            return None;
        }
        let plain = |e: &Expr, v: f64| matches!(e, Expr::Num(x) if *x == v);
        if plain(&a, 1.0) && plain(&b, 0.0) {
            return Some(base);
        }
        // 片側の積分で平行移動した関数は、0 の前の値にもよる（δ(t−a) は a ≥ 0 と読む）
        if self.rule.laplace && !plain(&b, 0.0) && base.0.iter().any(|p| !p.atoms.is_empty()) {
            return None;
        }
        let out = if plain(&a, 1.0) { base } else { base.put(W, &div(&self.w(), &a)).times(&div(&num(1.0), &if self.rule.laplace { a.clone() } else { abs(&a) })) };
        Some(if plain(&b, 0.0) { out } else { out.times(&exp(&neg(&mul(&mul(&self.rule.kappa, &self.w()), &div(&b, &a))))) })
    }

    /// $f^{(k)}$ の変換
    fn plain(&self, name: &str, order: u32) -> Sum {
        let mut out = Sum::atom(&format!("^{name}"), 0, self.w()).times(&pow(&self.rate(), order));
        if self.rule.laplace {
            for j in 0..order {
                out = out.plus(Sum::atom(name, j, num(0.0)).times(&neg(&pow(&self.rate(), order - 1 - j))));
            }
        }
        out
    }

    /// $\delta^{(k)}$ の変換
    fn spike(&self, order: u32) -> Sum {
        Sum::of(mul(&self.rule.front, &pow(&self.rate(), order)))
    }

    fn known(&self, n: &str) -> bool {
        self.names.iter().any(|m| m == n)
    }

    /// 指数の 1 次式 $e^{cx+d}$ の $c$・$d$
    fn wave(&self, e: &Expr) -> Option<(Expr, Expr)> {
        let power = match e {
            Expr::Bin(BinOp::Pow, b, p) if matches!(**b, Expr::Const(Constant::E)) => p,
            Expr::Call(crate::functions::Func::Exp, v) => v.first()?,
            _ => return None,
        };
        let (c, d) = self.calc.linear(power, &self.x)?;
        // フーリエ変換では、絶対値 1 の波だけ
        if !self.rule.laplace {
            let shift = div(&c, &self.rule.kappa);
            let t = self.calc.term(&shift)?;
            if format!("{t:?}").contains("Const(I)") || format!("{t:?}").contains("Im") {
                return None;
            }
        }
        Some((c, d))
    }

    /// 関数の式 `e`（$x$ の関数）の変換
    fn of(&self, e: &Expr) -> Option<Sum> {
        match e {
            Expr::Neg(a) => return Some(self.of(a)?.times(&num(-1.0))),
            Expr::Bin(BinOp::Add, a, b) => return Some(self.of(a)?.plus(self.of(b)?)),
            Expr::Bin(BinOp::Sub, a, b) => return Some(self.of(a)?.plus(self.of(b)?.times(&num(-1.0)))),
            Expr::Bin(BinOp::Div, a, b) if !uses(b, &self.x) && !self.functional(b) => return Some(self.of(a)?.times(&div(&num(1.0), b))),
            Expr::Binder { op, var, args, body } if op == "diff" && *var == self.x => {
                let k = match args.as_slice() {
                    [] => 1,
                    [Expr::Num(k)] if (1.0..=6.0).contains(k) && k.fract() == 0.0 => *k as u32,
                    _ => return None,
                };
                let inner = self.of(body)?;
                // 片側の積分では f(0) の項。畳み込みは 0 で 0 になる
                if self.rule.laplace {
                    return match &**body {
                        Expr::Apply { name, primes, args } if self.known(name) && matches!(args.as_slice(), [Expr::Var(v)] if *v == self.x) => Some(self.plain(name, u32::from(*primes) + k)),
                        Expr::Var(n) if self.known(n) => Some(self.plain(n, k)),
                        Expr::Op { op, .. } if op == crate::parser::KRONECKER && k == 1 => Some(inner.times(&self.rate())),
                        _ => None,
                    };
                }
                return Some(inner.times(&pow(&self.rate(), k)));
            }
            // 畳み込みの定義 $\int_{-\infty}^\infty f(x-y)g(y)dy$・$\int_0^tf(\tau)g(t-\tau)d\tau$
            Expr::Binder { op, var: v, args, body } if op == "int" && self.convolution(v, args, body).is_some() => return self.convolution(v, args, body),
            Expr::Binder { op, var: v, args, body } if op == "int" && self.inverted(v, args, body).is_some() => return self.inverted(v, args, body),
            // $\int_0^tf(\tau)d\tau$
            Expr::Binder { op, var: v, args, body } if op == "int" && self.rule.laplace => {
                let [from, to] = args.as_slice() else { return None };
                if !self.calc.same(from, &num(0.0)) || !matches!(to, Expr::Var(t) if *t == self.x) || uses(body, &self.x) {
                    return None;
                }
                return Some(self.of(&put(body, v, &var(&self.x)))?.times(&div(&num(1.0), &self.w())));
            }
            _ => {}
        }
        let mut list = Vec::new();
        factors(e, &mut list);
        if self.rule.laplace {
            if let Some(s) = self.delayed(&list) {
                return Some(s);
            }
        }
        // (f * g)(x-a) は、積の形で届く
        if let Some(k) = list.iter().position(|e| matches!(e, Expr::Op { op, .. } if op == crate::parser::KRONECKER)) {
            if let Some(at) = list.get(k + 1).copied().filter(|a| uses(a, &self.x)) {
                let base = self.of(list[k])?;
                let rest: Vec<&Expr> = list.iter().enumerate().filter(|(j, _)| *j != k && *j != k + 1).map(|p| *p.1).collect();
                return self.weighted(self.moved(base, at)?, &rest);
            }
        }
        let (mut inner, mut rest): (Vec<Sum>, Vec<&Expr>) = (Vec::new(), Vec::new());
        let mut plain: Vec<String> = Vec::new();
        for f in &list {
            let (base, at, name) = match f {
                Expr::Var(n) if self.known(n) => (self.plain(n, 0), None, Some(n.clone())),
                Expr::Prime { name, order } if self.known(name) => (self.plain(name, u32::from(*order)), None, None),
                Expr::Apply { name, primes, args } if self.known(name) => {
                    let [at] = args.as_slice() else { return None };
                    let whole = matches!(at, Expr::Var(v) if *v == self.x) && *primes == 0;
                    (self.plain(name, u32::from(*primes)), Some(at), whole.then(|| name.clone()))
                }
                Expr::Var(n) if n == "delta" => (self.spike(0), None, None),
                Expr::Prime { name, order } if name == "delta" => (self.spike(u32::from(*order)), None, None),
                Expr::Apply { name, primes, args } if name == "delta" && args.len() == 1 => (self.spike(u32::from(*primes)), Some(&args[0]), None),
                Expr::Call(crate::functions::Func::Dirac, v) => (self.spike(0), Some(&v[0]), None),
                Expr::Op { op, args } if op == crate::parser::KRONECKER => {
                    let [a, b] = args.as_slice() else { return None };
                    (self.of(a)?.product(&self.of(b)?).times(&div(&num(1.0), &self.rule.front)), None, None)
                }
                _ if !self.functional(f) => {
                    rest.push(f);
                    continue;
                }
                Expr::Bin(BinOp::Add | BinOp::Sub, ..) | Expr::Neg(_) | Expr::Binder { .. } | Expr::Bin(BinOp::Div, ..) if list.len() > 1 => (self.of(f)?, None, None),
                _ => return None,
            };
            plain.extend(name);
            inner.push(match at {
                Some(at) => self.moved(base, at)?,
                None => base,
            });
        }
        let base = match inner.len() {
            1 => inner.remove(0),
            // 決めていない関数どうしの、点ごとの積
            k if k > 1 && plain.len() == k && !self.rule.laplace | (k == 2) => {
                self.products.set(true);
                plain.sort();
                Sum::atom(&format!("^{}", plain.join("·")), 0, self.w())
            }
            _ => return None,
        };
        self.weighted(base, &rest)
    }

    fn convolution(&self, v: &str, args: &[Expr], body: &Expr) -> Option<Sum> {
        let [from, to] = args else { return None };
        let whole = if self.rule.laplace { self.calc.same(from, &num(0.0)) && matches!(to, Expr::Var(t) if *t == self.x) } else { from.infinity_sign() == Some(-1) && to.infinity_sign() == Some(1) };
        let mut list = Vec::new();
        factors(body, &mut list);
        let (mut alone, mut moved, mut front) = (None, None, num(1.0));
        for f in list {
            match f {
                Expr::Apply { name, primes, args } if self.known(name) && args.len() == 1 => {
                    let one = self.plain(name, u32::from(*primes));
                    if matches!(&args[0], Expr::Var(a) if a == v) {
                        alone.is_none().then(|| alone = Some(one))?;
                    } else if self.calc.same(&args[0], &sub(&var(&self.x), &var(v))) {
                        moved.is_none().then(|| moved = Some(one))?;
                    } else {
                        return None;
                    }
                }
                _ if !self.functional(f) && !uses(f, v) && !uses(f, &self.x) => front = mul(&front, f),
                _ => return None,
            }
        }
        whole.then_some(())?;
        Some(alone?.product(&moved?).times(&div(&front, &self.rule.front)))
    }

    /// 逆変換の積分 $\int_{-\infty}^\infty\hat f(\omega)e^{-\kappa x\omega}d\omega$ の変換 $\frac{2\pi A}{|r|}\hat f$（$\kappa=ir$）
    fn inverted(&self, v: &str, args: &[Expr], body: &Expr) -> Option<Sum> {
        let [from, to] = args else { return None };
        if self.rule.laplace || from.infinity_sign() != Some(-1) || to.infinity_sign() != Some(1) {
            return None;
        }
        let mut list = Vec::new();
        factors(body, &mut list);
        let (mut name, mut power, mut front) = (None, None, num(1.0));
        for f in list {
            match f {
                Expr::Apply { name: n, primes: 0, args } if name.is_none() && matches!(args.as_slice(), [Expr::Var(a)] if a == v) && n.strip_prefix("hat_").is_some_and(|n| self.known(n)) => name = n.strip_prefix("hat_").map(String::from),
                Expr::Bin(BinOp::Pow, b, p) if power.is_none() && matches!(**b, Expr::Const(Constant::E)) => power = Some((**p).clone()),
                _ if !uses(f, v) && !uses(f, &self.x) && !self.functional(f) => front = mul(&front, f),
                _ => return None,
            }
        }
        let (name, power) = (name?, power?);
        let rate = put(&put(&power, v, &num(1.0)), &self.x, &num(1.0));
        if !self.calc.same(&power, &mul(&rate, &mul(&var(&self.x), &var(v)))) {
            return None;
        }
        let i = Expr::Const(Constant::I);
        let size = abs(&mul(&mul(&num(-1.0), &i), &rate));
        let scale = mul(&front, &div(&mul(&mul(&num(2.0), &Expr::Const(Constant::Pi)), &self.rule.front), &size));
        // e^{κ'xω}e^{κxw} の x の積分は、ω = −κw/κ' の所
        let at = mul(&div(&neg(&self.rule.kappa), &rate), &self.w());
        Some(Sum::atom(&format!("^{name}"), 0, self.calc.tidy(&at)).times(&scale))
    }

    /// 片側の変換の、段 $H(t-a)$・$H(t-a)f(t-a)$（$a\ge0$）
    fn delayed(&self, list: &[&Expr]) -> Option<Sum> {
        let k = list.iter().position(|e| matches!(e, Expr::Call(crate::functions::Func::Heaviside, _)) || matches!(e, Expr::Apply { name, .. } if name == "H"))?;
        let u = match list[k] {
            Expr::Call(_, v) => v.first()?,
            Expr::Apply { args, .. } => args.first()?,
            _ => return None,
        };
        let (a, b) = self.calc.linear(u, &self.x)?;
        if !self.calc.same(&a, &num(1.0)) {
            return None;
        }
        let late = exp(&mul(&b, &self.w()));
        let rest: Vec<&Expr> = list.iter().enumerate().filter(|(j, _)| *j != k).map(|p| *p.1).collect();
        let mut base = None;
        let mut others = Vec::new();
        for f in rest {
            match f {
                Expr::Apply { name, primes, args } if base.is_none() && self.known(name) && args.len() == 1 && self.calc.same(&args[0], u) => base = Some(self.plain(name, u32::from(*primes))),
                _ if !self.functional(f) && !uses(f, &self.x) => others.push(f),
                _ => return None,
            }
        }
        let base = base.unwrap_or_else(|| Sum::of(div(&num(1.0), &self.w())));
        Some(others.into_iter().fold(base, |s, f| s.times(f)).times(&late))
    }

    /// 関数に、$x$ の多項式・波・数を掛けた式の変換
    fn weighted(&self, mut base: Sum, rest: &[&Expr]) -> Option<Sum> {
        for f in rest {
            if !uses(f, &self.x) {
                base = base.times(f);
                continue;
            }
            let power = match f {
                Expr::Var(_) => Some(1),
                Expr::Bin(BinOp::Pow, b, p) => match (&**b, &**p) {
                    (Expr::Var(v), Expr::Num(k)) if *v == self.x && (1.0..=6.0).contains(k) && k.fract() == 0.0 => Some(*k as u32),
                    _ => None,
                },
                _ => None,
            };
            if let Some(k) = power {
                for _ in 0..k {
                    base = base.slope(W).times(&div(&num(1.0), &self.rule.kappa));
                }
                continue;
            }
            if let Some((c, d)) = self.wave(f) {
                base = base.put(W, &add(&self.w(), &div(&c, &self.rule.kappa))).times(&exp(&d));
                continue;
            }
            // cos ax・sin ax は波の和
            if let Expr::Call(g @ (crate::functions::Func::Cos | crate::functions::Func::Sin), v) = f {
                let (a, b) = self.calc.linear(v.first()?, &self.x)?;
                let i = Expr::Const(Constant::I);
                let shift = |s: f64| {
                    let by = mul(&num(s), &i);
                    base.put(W, &add(&self.w(), &div(&mul(&by, &a), &self.rule.kappa))).times(&exp(&mul(&by, &b)))
                };
                base = if *g == crate::functions::Func::Cos {
                    shift(1.0).plus(shift(-1.0)).times(&num(0.5))
                } else {
                    shift(1.0).plus(shift(-1.0).times(&num(-1.0))).times(&div(&num(0.5), &i))
                };
                continue;
            }
            // (x-a) f など、x の 1 次式
            let (a, b) = self.calc.linear(f, &self.x)?;
            base = base.slope(W).times(&div(&a, &self.rule.kappa)).plus(base.times(&b));
        }
        Some(base)
    }

    /// 決めていない関数か、デルタ関数・畳み込みがあるか
    fn functional(&self, e: &Expr) -> bool {
        functional(e, self.names)
    }
}

fn functional(e: &Expr, names: &[String]) -> bool {
    let hit = std::cell::Cell::new(false);
    e.rewrite(&|x| {
        hit.set(hit.get() || match x {
            Expr::Var(n) => names.contains(n) || n == "delta",
            Expr::Prime { name, .. } | Expr::Apply { name, .. } => names.contains(name) || name == "delta" || name == "H",
            Expr::Call(crate::functions::Func::Dirac | crate::functions::Func::Heaviside, _) => true,
            Expr::Op { op, .. } => op == crate::parser::KRONECKER,
            _ => false,
        });
        None
    });
    hit.get()
}

// ---- 行を読む ----

/// 変換の記号: 中身の文と、後ろの引数（あれば）
struct Leaf {
    inner: String,
    at: Option<String>,
    laplace: bool,
    /// 変換した後の微分の回数 $\hat f'(\xi)$・$F'(s)$
    order: u32,
}

fn hole(k: usize) -> String {
    format!("hat_q{}", 7000 + k)
}

/// 名前の終わりの後ろが `(…)` なら、その中身と、終わりの次の位置
fn applied(text: &str) -> Option<(String, usize)> {
    let gap = text.len() - text.trim_start().len();
    let t = &text[gap..];
    let end = t.starts_with('(').then(|| matching(t)).flatten()?;
    Some((t[1..end].trim().to_string(), gap + end + 1))
}

/// `@laplace(t)(…)` の中身と、終わりの次の位置
fn laplace_at(text: &str) -> Option<(String, String, usize)> {
    let rest = text.strip_prefix("@laplace")?;
    let (t, a) = applied(rest)?;
    let (inner, b) = applied(&rest[a..])?;
    Some((t, inner, "@laplace".len() + a + b))
}

struct Lifted {
    text: String,
    leaves: Vec<Leaf>,
    /// ラプラス変換の、積分の文字
    time: Option<String>,
}

/// 変換の記号を名前に替えて覚え、読んだ長さを返す
fn take(out: &mut String, leaves: &mut Vec<Leaf>, leaf: Leaf, len: usize) -> usize {
    out.push_str(&format!(" {{{}}} ", hole(leaves.len())));
    leaves.push(leaf);
    len
}

/// 変換の記号を、名前に置き換える。`names` は決めていない関数、`capital` は大文字 $F$ を $\mathcal L[f]$ と読むもの
fn lifted(text: &str, names: &[String], capitals: &[String]) -> Option<Lifted> {
    let (mut out, mut leaves, mut time) = (String::new(), Vec::new(), None);
    let mut at = 0;
    'next: while at < text.len() {
        let rest = &text[at..];
        if rest.starts_with("@at(") {
            let end = matching(&rest[3..])? + 3;
            let inside = &rest[4..end];
            let parts = split(inside, |c| c == ',');
            if let [l, _, s] = parts.as_slice() {
                if let Some((t, inner, _)) = laplace_at(l.trim()) {
                    if time.as_ref().is_some_and(|x| *x != t) {
                        return None;
                    }
                    time = Some(t);
                    at += take(&mut out, &mut leaves, Leaf { inner, at: Some(s.trim().into()), laplace: true, order: 0 }, end + 1);
                    continue 'next;
                }
            }
        }
        if let Some((t, inner, len)) = laplace_at(rest) {
            if time.as_ref().is_some_and(|x| *x != t) {
                return None;
            }
            time = Some(t);
            at += take(&mut out, &mut leaves, Leaf { inner, at: None, laplace: true, order: 0 }, len);
            continue 'next;
        }
        if let Some(r) = rest.strip_prefix("{cal_F}") {
            let gap = r.len() - r.trim_start().len();
            let body = &r[gap..];
            let (inner, used) = if body.starts_with(['(', '[']) {
                let end = matching(body)?;
                (body[1..end].trim().to_string(), end + 1)
            } else {
                // ℱ f(ξ)
                let name = names.iter().map(|n| crate::views::written(n)).find(|n| body.starts_with(n.as_str()))?;
                (name.clone(), name.len())
            };
            let base = "{cal_F}".len() + gap + used;
            let (value, more) = applied(&rest[base..]).map_or((None, 0), |(a, n)| (Some(a), n));
            at += take(&mut out, &mut leaves, Leaf { inner, at: value, laplace: false, order: 0 }, base + more);
            continue 'next;
        }
        if let Some(r) = rest.strip_prefix("{hat_") {
            if let Some((n, _)) = r.split_once('}').filter(|(n, _)| names.iter().any(|m| m == n)) {
                let base = "{hat_".len() + n.len() + 1;
                let tail = &rest[base..];
                let marks = tail.trim_start().chars().take_while(|c| matches!(c, '\'' | '′')).count();
                let skip = if marks > 0 { tail.len() - tail.trim_start().len() + tail.trim_start().chars().take(marks).map(char::len_utf8).sum::<usize>() } else { 0 };
                let (value, more) = applied(&tail[skip..]).map_or((None, 0), |(a, n)| (Some(a), n));
                at += take(&mut out, &mut leaves, Leaf { inner: crate::views::written(n), at: value, laplace: false, order: marks as u32 }, base + skip + more);
                continue 'next;
            }
        }
        let c = rest.chars().next()?;
        let before = text[..at].chars().next_back();
        if capitals.iter().any(|n| n.starts_with(c)) && !before.is_some_and(|b| b == '_' || b == '{' || b == '@') {
            let tail = &rest[1..];
            let marks = tail.chars().take_while(|c| matches!(c, '\'' | '′')).count();
            let skip: usize = tail.chars().take(marks).map(char::len_utf8).sum();
            if let Some((value, more)) = applied(&tail[skip..]) {
                at += take(&mut out, &mut leaves, Leaf { inner: c.to_ascii_lowercase().to_string(), at: Some(value), laplace: true, order: marks as u32 }, 1 + skip + more);
                continue 'next;
            }
        }
        out.push(c);
        at += c.len_utf8();
    }
    Some(Lifted { text: out, leaves, time })
}

/// 括弧の後ろのプライム `(…)'` を `(@diff(x) (…))` に、畳み込みの印を、どんな式にも使える演算の節に
fn prepared(text: &str, x: &str) -> Option<String> {
    let t = text.replace('⊛', "⊗");
    let s = Scan::new(&t)?;
    let (mut out, mut from) = (String::new(), 0);
    let mut closes: Vec<(usize, usize)> = Vec::new();
    for k in 0..s.len_tokens() {
        if s.tok(k) == Some(&Tok::LParen) && !matches!(k.checked_sub(1).and_then(|j| s.tok(j)), Some(Tok::Var(_) | Tok::Func(_) | Tok::Op(_) | Tok::Caret)) {
            let end = s.close(k)?;
            let count = s.after_primes(end) - end - 1;
            if count > 0 {
                out += &s.chars(from, s.start(k));
                out += &format!("(@diff({},{count}) ", crate::views::written(x));
                from = s.start(k);
                closes.push((end, count));
            }
        }
        if let Some((end, count)) = closes.last().copied().filter(|c| c.0 == k) {
            out += &s.chars(from, s.end(end));
            out += ") ";
            from = s.end(end + count);
            closes.pop();
        }
    }
    Some(out + &s.chars(from, s.len()))
}

/// 定義の行 $\hat f(\omega)=A\int_{-\infty}^\infty f(x)e^{\kappa x\omega}dx$・$F(s)=\int_0^\infty f(t)e^{-st}dt$ の約束と、関数の名前
fn defined(line: &str, c: &Calc) -> Option<(Rule, String)> {
    let (head, body) = line.split_once('=')?;
    let s = Scan::new(head)?;
    let open = (0..s.len_tokens()).rev().find(|k| s.tok(*k) == Some(&Tok::LParen))?;
    if s.close(open)? + 1 != s.len_tokens() || s.len_tokens() != open + 3 {
        return None;
    }
    let Some(Tok::Var(w)) = s.tok(open + 1) else { return None };
    let front_name = s.chars(0, s.start(open)).replace(' ', "");
    let laplace = front_name.len() == 1 && front_name.starts_with(|c: char| c.is_ascii_uppercase()) || front_name.starts_with("@laplace");
    if !laplace && !front_name.starts_with("{hat_") && !front_name.starts_with("{cal_F}") {
        return None;
    }
    let letters: Vec<String> = LETTERS.iter().map(|n| n.to_string()).collect();
    let e = parse_with(body, &letters).ok()?;
    let mut list = Vec::new();
    let (top, mut front) = match &e {
        Expr::Bin(BinOp::Div, a, b) => (&**a, div(&num(1.0), b)),
        _ => (&e, num(1.0)),
    };
    factors(top, &mut list);
    let mut found = None;
    for f in list {
        match f {
            Expr::Binder { op, var, args, body } if op == "int" && found.is_none() => found = Some((var, args, body)),
            _ => front = mul(&front, f),
        }
    }
    let (x, args, body) = found?;
    let [from, to] = args.as_slice() else { return None };
    if to.infinity_sign() != Some(1) || if laplace { !c.same(from, &num(0.0)) } else { from.infinity_sign() != Some(-1) } || uses(&front, w) {
        return None;
    }
    let mut inside = Vec::new();
    factors(body, &mut inside);
    let (mut name, mut power) = (None, None);
    for f in inside {
        match f {
            Expr::Apply { name: n, primes: 0, args } if name.is_none() && matches!(args.as_slice(), [Expr::Var(v)] if v == x) => name = Some(n.clone()),
            Expr::Bin(BinOp::Pow, b, p) if power.is_none() && matches!(**b, Expr::Const(Constant::E)) => power = Some((**p).clone()),
            Expr::Call(crate::functions::Func::Exp, v) if power.is_none() => power = v.first().cloned(),
            _ => return None,
        }
    }
    let (name, power) = (name?, power?);
    let kappa = put(&put(&power, x, &num(1.0)), w, &num(1.0));
    if !c.same(&power, &mul(&kappa, &mul(&var(x), &var(w)))) {
        return None;
    }
    Some((Rule { laplace, kappa, front }, name))
}

/// 1 つの約束で、行の両辺を比べる
struct Case<'a> {
    left: &'a str,
    right: &'a str,
    names: &'a [String],
    capitals: &'a [String],
    rule: Rule,
    calc: &'a Calc<'a>,
}

impl Case<'_> {
    /// 変換の後の文字の式（変換どうしの積・和）
    fn value(&self, e: &Expr, leaves: &[Sum]) -> Option<Sum> {
        let hole_of = |n: &str| n.strip_prefix("hat_q").and_then(|k| k.parse::<usize>().ok()).and_then(|k| k.checked_sub(7000)).and_then(|k| leaves.get(k));
        let holes = |e: &Expr| letters(e).iter().any(|n| hole_of(n).is_some());
        // $\int_{-\infty}^\infty f(x)dx=\frac1A\hat f(0)$。中身の変換の後の文字は、別の名前で
        if let Expr::Binder { op, var: x, args, body } = e {
            let whole = matches!(args.as_slice(), [a, b] if a.infinity_sign() == Some(-1) && b.infinity_sign() == Some(1));
            if op == "int" && whole && !self.rule.laplace && !holes(e) {
                let turn = Turn { rule: self.rule.clone(), calc: self.calc, x: x.clone(), names: self.names, products: false.into() };
                let held = put(body, W, &var("hat_w1"));
                return Some(turn.of(&held)?.put(W, &num(0.0)).put("hat_w1", &var(W)).times(&div(&num(1.0), &self.rule.front)));
            }
        }
        if !holes(e) {
            return (!functional(e, self.names) || self.rule.laplace).then(|| self.initial(e)).flatten();
        }
        Some(match e {
            Expr::Var(n) => hole_of(n)?.clone(),
            Expr::Neg(a) => self.value(a, leaves)?.times(&num(-1.0)),
            Expr::Bin(BinOp::Add, a, b) => self.value(a, leaves)?.plus(self.value(b, leaves)?),
            Expr::Bin(BinOp::Sub, a, b) => self.value(a, leaves)?.plus(self.value(b, leaves)?.times(&num(-1.0))),
            Expr::Bin(BinOp::Mul, a, b) => self.value(a, leaves)?.product(&self.value(b, leaves)?),
            // $\hat f*\hat g=\frac{2\pi A}{|r|}\widehat{fg}$
            Expr::Op { op, args } if op == crate::parser::KRONECKER && !self.rule.laplace => {
                let [a, b] = args.as_slice() else { return None };
                let one = |e: &Expr| -> Option<(Expr, String)> {
                    let s = self.value(e, leaves)?;
                    let [p] = s.0.as_slice() else { return None };
                    let [atom] = p.atoms.as_slice() else { return None };
                    (atom.order == 0 && matches!(&atom.at, Expr::Var(w) if w == W) && !uses(&p.coef, W)).then(|| (p.coef.clone(), atom.name.trim_start_matches('^').to_string()))
                };
                let ((c, f), (d, g)) = (one(a)?, one(b)?);
                let mut names = [f, g];
                names.sort();
                let i = Expr::Const(Constant::I);
                let size = abs(&mul(&mul(&num(-1.0), &i), &self.rule.kappa));
                let scale = div(&mul(&mul(&num(2.0), &Expr::Const(Constant::Pi)), &self.rule.front), &size);
                Sum::atom(&format!("^{}", names.join("·")), 0, self.w0()).times(&mul(&mul(&c, &d), &scale))
            }
            Expr::Bin(BinOp::Div, a, b) if !holes(b) && !functional(b, self.names) => self.value(a, leaves)?.times(&div(&num(1.0), b)),
            Expr::Bin(BinOp::Pow, a, b) => match &**b {
                Expr::Num(k) if (1.0..=4.0).contains(k) && k.fract() == 0.0 => {
                    let one = self.value(a, leaves)?;
                    (1..*k as usize).fold(one.clone(), |s, _| s.product(&one))
                }
                _ => return None,
            },
            Expr::Binder { op, var, args, body } if op == "diff" && var == W => {
                let k = match args.as_slice() {
                    [] => 1,
                    [Expr::Num(k)] if (1.0..=6.0).contains(k) => *k as usize,
                    _ => return None,
                };
                (0..k).fold(self.value(body, leaves)?, |s, _| s.slope(W))
            }
            _ => return None,
        })
    }

    fn w0(&self) -> Expr {
        var(W)
    }

    /// 変換の無い項: 係数と、初めの値 $f(0)$・$f'(0)$
    fn initial(&self, e: &Expr) -> Option<Sum> {
        if !functional(e, self.names) {
            return Some(Sum::of(e.clone()));
        }
        Some(match e {
            Expr::Apply { name, primes, args } if args.len() == 1 && self.names.contains(name) && letters(&args[0]).iter().all(|v| v != W) => Sum::atom(name, u32::from(*primes), args[0].clone()),
            Expr::Neg(a) => self.initial(a)?.times(&num(-1.0)),
            Expr::Bin(BinOp::Add, a, b) => self.initial(a)?.plus(self.initial(b)?),
            Expr::Bin(BinOp::Sub, a, b) => self.initial(a)?.plus(self.initial(b)?.times(&num(-1.0))),
            Expr::Bin(BinOp::Mul, a, b) => self.initial(a)?.product(&self.initial(b)?),
            Expr::Bin(BinOp::Div, a, b) if !functional(b, self.names) => self.initial(a)?.times(&div(&num(1.0), b)),
            _ => return None,
        })
    }

    /// 初めの値の行 $f(0)=0$・$f'(0)=1$ があれば、その値を入れる
    fn settled(&self, s: Sum) -> Option<Sum> {
        let rows = &self.calc.sheet.lines;
        let value = |a: &Atom| -> Option<Expr> {
            if a.name.starts_with('^') || !matches!(&a.at, Expr::Num(_)) {
                return None;
            }
            let Expr::Num(v) = &a.at else { return None };
            let head = format!("{}{}({v})", crate::views::written(&a.name), "'".repeat(a.order as usize));
            rows.iter().filter_map(|l| l.split_once('=')).find(|(h, _)| h.chars().filter(|c| !c.is_whitespace()).collect::<String>() == head).and_then(|(_, r)| parse_with(r, &[]).ok()).filter(|e| !functional(e, self.names))
        };
        Some(Sum(s.0.into_iter().map(|p| {
            let (mut coef, mut atoms) = (p.coef, Vec::new());
            for a in p.atoms {
                match value(&a) {
                    Some(v) => coef = mul(&coef, &v),
                    None => atoms.push(a),
                }
            }
            Piece { coef, atoms }
        }).collect()))
    }

    /// 関数への条件の行（初めの値のほか）があるか
    fn conditioned(&self) -> bool {
        self.calc.sheet.lines.iter().any(|l| {
            let tight: String = l.chars().filter(|c| !c.is_whitespace()).collect();
            let about = self.names.iter().any(|n| tight.contains(&format!("{}(", crate::views::written(n))) || tight.contains(&format!("{}'", crate::views::written(n))));
            // g(x)=f(x-a) の行は、g の定義
            let defines = crate::parser::definition_head(l).is_some_and(|h| !self.names.contains(&h.0));
            about && !defines && !tight.contains("{hat_") && !tight.contains("{cal_F}") && !tight.contains("@laplace") && !tight.contains("⊛") && !tight.contains("@int")
        })
    }

    fn decide(&self, place: Option<&str>) -> Option<(Told, bool)> {
        let side = |t: &str| -> Option<(Sum, bool)> {
            let l = lifted(t, self.names, self.capitals)?;
            let known: Vec<String> = self.names.iter().cloned().chain(["delta".to_string(), "H".to_string()]).collect();
            let mut unsure = false;
            let mut sums = Vec::new();
            for leaf in &l.leaves {
                // 中身の文字: f(x) の引数
                let x = l.time.clone().unwrap_or_else(|| moving(&leaf.inner, place));
                let turn = Turn { rule: self.rule.clone(), calc: self.calc, x: x.clone(), names: self.names, products: false.into() };
                if leaf.laplace != self.rule.laplace {
                    return None;
                }
                let e = parse_with(&prepared(&leaf.inner, &x)?, &known).ok()?;
                let mut s = turn.of(&e)?;
                unsure |= turn.products.get();
                for _ in 0..leaf.order {
                    s = s.slope(W);
                }
                if let Some(at) = &leaf.at {
                    let at = parse_with(at, &[]).ok()?;
                    if functional(&at, self.names) {
                        return None;
                    }
                    s = s.put(W, &at);
                    if let Some(p) = place {
                        s = s.put(p, &var(W));
                    }
                }
                sums.push(s);
            }
            let e = parse_with(&prepared(&l.text, place.unwrap_or("x"))?, &known).ok()?;
            let e = match place {
                Some(p) => renamed(&e, p),
                None => e,
            };
            Some((self.value(&e, &sums)?, unsure))
        };
        let ((l, a), (r, b)) = (side(self.left)?, side(self.right)?);
        let (l, r) = (self.settled(l)?, self.settled(r)?);
        let told = compare(&l, &r, self.calc);
        let told = told?;
        // 積の変換は、その導関数との関係を見ていない
        let primed = self.left.contains(['\'', '′']) || self.right.contains(['\'', '′']) || self.left.contains("@diff") || self.right.contains("@diff");
        // 条件の行の下では、係数の違いだけでは偽と言えない
        if told != Told::Same && self.conditioned() {
            return None;
        }
        (told == Told::Same || !(a || b) || !primed).then_some((told, a || b))
    }
}

/// 変換の後の文字 `p` を [`W`] に（微分の文字も）
fn renamed(e: &Expr, p: &str) -> Expr {
    e.rewrite(&|x| match x {
        Expr::Var(v) if v == p => Some(var(W)),
        Expr::Binder { op, var: v, args, body } if v == p => Some(Expr::Binder { op: op.clone(), var: W.into(), args: args.clone(), body: Box::new(renamed(body, p)) }),
        _ => None,
    })
}

/// 中身の式の、動く文字（$x$ か $t$）
fn moving(inner: &str, place: Option<&str>) -> String {
    let names = Scan::new(inner).map(|s| s.names()).unwrap_or_default();
    ["x", "t", "y", "s"].into_iter().find(|v| names.iter().any(|n| n == v) && place != Some(*v)).unwrap_or(if place == Some("x") { "t" } else { "x" }).to_string()
}

/// 行の中で使う、決めていない関数
fn unknown(line: &str, sheet: &Sheet) -> Vec<String> {
    let names = Scan::new(&line.replace("{hat_", "{")).map(|s| s.names()).unwrap_or_default();
    LETTERS.iter().filter(|n| names.iter().any(|m| m == *n) && !super::taken(sheet, n)).filter(|n| {
        // $y$・$v$ などは、関数として使っているときだけ
        !matches!(**n, "y" | "u" | "v") || {
            let w = crate::views::written(n);
            [format!("{w}("), format!("{w}'"), format!("{w} ⊛"), format!("⊛ {w}"), format!("[{w}]"), format!("({w})"), format!("{{hat_{n}}}")].iter().any(|p| line.contains(p.as_str()))
        }
    }).map(|n| n.to_string()).collect()
}

/// 変換の後ろに書いた文字 `(ξ)`（どれも同じなら）
fn places(line: &str, names: &[String], capitals: &[String]) -> Option<Option<String>> {
    let mut found: Option<String> = None;
    for l in lifted(line, names, capitals)?.leaves.iter().filter_map(|l| l.at.as_ref()) {
        for n in Scan::new(l)?.names() {
            let free = ["xi", "omega", "s", "k", "p", "nu", "x", "y", "t", "eta", "lambda"].contains(&n.as_str());
            if !free {
                continue;
            }
            if found.as_ref().is_some_and(|f| *f != n) {
                return None;
            }
            found = Some(n);
        }
    }
    Some(found)
}

const SURE: &str = "成り立つ（真）";
const NOT: &str = "一般には成り立たない（偽）";

/// 画面が文字を決めずに渡す $\int\dots d\xi$ の `@int({auto},a,b)(… d {xi})` を、`@int({xi},a,b)(…)` に
fn moved_letter(t: &str) -> Option<String> {
    let mut out = t.to_string();
    while let Some(at) = out.find("@int({auto}") {
        let open = at + "@int".len();
        let end = matching(&out[open..])? + open;
        let body = end + 1 + out[end + 1..].find('(')?;
        let close = matching(&out[body..])? + body;
        let inner = out[body + 1..close].trim();
        let d = inner.rfind("d {").or_else(|| inner.rfind("d{"))?;
        let letter = inner[d + 1..].trim();
        if !letter.ends_with('}') || letter[1..letter.len() - 1].contains(['{', '}']) {
            return None;
        }
        let new = format!("@int({letter}{}({})", &out[open + 1 + "{auto}".len()..=end], inner[..d].trim());
        out.replace_range(at..=close, &new);
    }
    Some(out)
}

/// 読む行
/// 実数全体の積分 $\int_{\mathbb R}f(x)\,dx$ を $\int_{-\infty}^\infty$ の形に
fn whole_line(t: &str) -> String {
    let mut out = t.to_string();
    while let Some((at, head)) = ["@lebint(ℝ; {dx}; ", "@intset(ℝ; {dx}; "].into_iter().find_map(|h| out.find(h).map(|k| (k, h))) {
        let Some(end) = out[at + head.len()..].find(')') else { break };
        let x = out[at + head.len()..at + head.len() + end].to_string();
        out.replace_range(at..at + head.len() + end + 1, &format!("@int({x},-∞,∞)"));
    }
    out
}

pub(super) fn read(line: &str, sheet: &Sheet, notes: &mut Vec<String>) -> Read {
    let moved = whole_line(line.trim());
    let lines: Vec<String> = sheet.lines.iter().map(|l| whole_line(l)).collect();
    let t = moved.as_str();
    let sheet = &Sheet::new(sheet.params, &lines, &[]);
    // この行そのものは、定義に入れない（反転公式 f(x)=∫… の f は、決めた名前ではない）。g(x)=(f*h)(x) の形は、g の定義
    if let Some((name, _)) = crate::parser::definition_head(t) {
        if LETTERS.contains(&name.as_str()) && !t.contains(&format!("{{hat_{name}}}")) {
            return Ok(None);
        }
    }
    let others: Vec<String> = sheet.lines.iter().filter(|l| l.trim() != t).cloned().collect();
    let sheet = &Sheet::new(sheet.params, &others, &[]);
    if let Some(t) = placed(t, sheet) {
        // 変換の後の文字を書いていない $\mathcal L[t^n]=\frac{n!}{s^{n+1}}$
        return Ok(super::with_definitions(sheet, || decided(&t, sheet, notes)).or(super::function_slots::laplace(&t, sheet, notes)?).or(Some(t)));
    }
    if let Some(t) = unfolded(t, sheet) {
        notes.push("上の行の変換の定義に、関数の式を入れました".into());
        return Ok(Some(t));
    }
    let marked = ["⊛", "{cal_F}", "{hat_", "@laplace("].iter().any(|w| t.contains(w));
    if !marked || t.contains(['∈', '⇒', '⇔', '⦃', '∣', '⟦', '<', '>', '≤', '≥', '≠', '∧', ';']) || t.contains("@forall") {
        return Ok(None);
    }
    Ok(super::with_definitions(sheet, || decided(t, sheet, notes)))
}

/// 変換の後の文字を省いたラプラス変換の等式に、$s$（逆変換なら $t$）を補う
fn placed(t: &str, sheet: &Sheet) -> Option<String> {
    let sides = split(t, |c| c == '=');
    if sides.len() != 2 || t.contains("@at(") || t.contains(['∈', '⇒', '⇔', '<', '>', '≠', ';']) {
        return None;
    }
    let (head, place) = if t.contains("@ilaplace(") { ("@ilaplace", "t") } else if t.contains("@laplace(") { ("@laplace", "s") } else { return None };
    if sheet.params.contains_key(place) {
        return None;
    }
    // 片側に変換の無い等式で、s があるか、数だけ
    let bare = sides.iter().find(|s| !s.contains(head));
    let uses = |s: &str| Scan::new(s).is_some_and(|s| s.names().iter().any(|n| n == place));
    if bare.is_some_and(|s| !uses(s) && Scan::new(s).is_none_or(|s| !s.names().is_empty())) {
        return None;
    }
    // $\mathcal L^{-1}[G]=g(t)$ は $\mathcal L[g]=G$
    if let ([a, b], "t") = (sides.as_slice(), place) {
        let (i, g) = if a.contains(head) { (a.trim(), b.trim()) } else { (b.trim(), a.trim()) };
        let rest = i.strip_prefix(head)?;
        let (v, n) = applied(rest)?;
        let (inner, m) = applied(&rest[n..])?;
        let letters = Scan::new(t).map(|s| s.names()).unwrap_or_default().iter().any(|n| !matches!(n.as_str(), "s" | "t" | "pi" | "e"));
        if v == "s" && rest[n + m..].trim().is_empty() && letters && !g.contains(head) {
            return Some(format!("@at(@laplace(t)({g}),x,s)=({inner})"));
        }
    }
    let (mut out, mut at) = (String::new(), 0);
    while let Some(k) = t[at..].find(head).map(|k| k + at) {
        let rest = &t[k + head.len()..];
        let (_, a) = applied(rest)?;
        let (_, b) = applied(&rest[a..])?;
        let end = k + head.len() + a + b;
        out += &format!("{}@at({},x,{place})", &t[at..k], &t[k..end]);
        at = end;
    }
    Some(out + &t[at..])
}

/// 変換の定義の行 $\hat f(\xi)=\int f(x)e^{-2\pi ix\xi}dx$ と関数の式 $f(x)=e^{-\pi x^2}$ があるとき、値の等式 $\hat f(\xi)=e^{-\pi\xi^2}$ の左辺を、その積分に
fn unfolded(t: &str, sheet: &Sheet) -> Option<String> {
    let (head, right) = t.split_once('=')?;
    let head = head.trim();
    let n = head.strip_prefix("{hat_")?.split_once('}')?;
    let (place, len) = applied(n.1)?;
    if !n.1[len..].trim().is_empty() || right.contains(['=', '∈', '<', '>']) || right.contains("@int") || n.0.len() != 1 {
        return None;
    }
    let own = |l: &&String| l.trim() != t;
    let rule = sheet.lines.iter().filter(own).find_map(|l| {
        let (h, r) = l.split_once('=')?;
        let m = h.trim().strip_prefix("{hat_")?.split_once('}')?;
        let (w, len) = applied(m.1)?;
        (m.0 == n.0 && m.1[len..].trim().is_empty() && r.contains("@int(")).then(|| (w, r.trim().to_string()))
    })?;
    let body = sheet.lines.iter().filter(own).find_map(|l| {
        let (name, args) = crate::parser::definition_head(l)?;
        (name == n.0 && args.len() == 1).then(|| Some((args[0].clone(), l.split_once('=')?.1.trim().to_string()))).flatten()
    })?;
    // \hat f(x) の x が積分の文字と同じなら、混ざるので読まない
    let bound = rule.1.split_once("@int(")?.1.split_once(',')?.0.trim();
    if Scan::new(&place).is_none_or(|s| s.names().iter().any(|n| n == bound.trim_matches(['{', '}']))) {
        return None;
    }
    // f(x) を式に
    let s = Scan::new(&rule.1)?;
    let k = s.uses(n.0).next()?;
    let open = k + 1;
    if s.tok(open) != Some(&Tok::LParen) || s.uses(n.0).count() != 1 {
        return None;
    }
    let close = s.close(open)?;
    let x = s.chars(s.end(open), s.start(close));
    let f = crate::basis::replaced(&body.1, &body.0, &format!("({})", x.trim()))?;
    let whole = format!("{}({f}){}", s.chars(0, s.start(k)), s.chars(s.end(close), s.len()));
    let whole = if place == rule.0 { whole } else { crate::basis::replaced(&whole, rule.0.trim_matches(['{', '}']), &format!("({place})"))? };
    super::remember(vec![format!("hat_{}", n.0), n.0.to_string()]);
    Some(format!("{whole}={}", right.trim()))
}

fn decided(t: &str, sheet: &Sheet, notes: &mut Vec<String>) -> Option<String> {
    let sides = split(t, |c| c == '=');
    let [left, right] = sides.as_slice() else { return None };
    let calc = Calc { sheet };
    let others: Vec<&String> = sheet.lines.iter().filter(|l| l.trim() != t).collect();
    let given: Option<(Rule, String)> = others.iter().find_map(|l| defined(l, &calc));
    // 約束を決める行そのもの
    if defined(t, &calc).is_some() {
        return None;
    }
    // 関数 g(x)=f(x-a) の行は、右辺を入れてから
    let (left, right) = (opened(&moved_letter(&cancelled(left))?, t, sheet)?, opened(&moved_letter(&cancelled(right))?, t, sheet)?);
    let whole = format!("{left}={right}");
    if whole.contains("{cal_F} ^(-1)") || whole.contains("{cal_F}^(-1)") {
        return None;
    }
    let names = unknown(&whole, sheet);
    let spikes = ["dirac", "{delta}", "heaviside", "H("].iter().any(|w| whole.contains(w)) && !super::taken(sheet, "delta");
    if names.is_empty() && !(spikes && ["@laplace(", "{cal_F}", "⊛"].iter().any(|w| whole.contains(w))) {
        return None;
    }
    let answer = |kind: String| Some(super::answer(super::Answer { kind, latex: String::new() }));
    if let Some(told) = super::pairings::read(&left, &right, &names, given.as_ref().map(|g| (&g.0.kappa, &g.0.front)).filter(|_| given.as_ref().is_some_and(|g| !g.0.laplace)), &calc) {
        return answer(told);
    }
    // 逆変換 $f(x)=\frac1{2\pi}\int\hat f(\omega)e^{i\omega x}d\omega$: 両辺を変換して比べる
    let plain = |t: &str| !t.contains("{hat_") && !t.contains("{cal_F}");
    if whole.contains("@int(") && whole.contains("{hat_") && (plain(&left) || plain(&right)) && !whole.contains("@laplace") {
        let (l, r) = (parse_hats(&left, &names)?, parse_hats(&right, &names)?);
        let side = |e: &Expr, rule: &Rule| {
            let turn = Turn { rule: rule.clone(), calc: &calc, x: "x".into(), names: &names, products: false.into() };
            turn.of(e)
        };
        let run = |rule: Rule| compare(&side(&l, &rule)?, &side(&r, &rule)?, &calc);
        if let Some(rule) = given.as_ref().map(|g| g.0.clone()).filter(|r| !r.laplace) {
            if let Some(told) = run(rule) {
                return answer(if told == Told::Same { format!("{SURE}。フーリエの反転公式（上の行の変換の約束で、どの速く減る関数でも）") } else { format!("{NOT}。上の行の変換の約束では、反転公式の係数か符号が違います") });
            }
        } else if let (Some(a), Some(b)) = (run(Rule::usual(false)), run(Rule::usual(true))) {
            return answer(match (a == Told::Same, b == Told::Same) {
                (true, _) => format!("{SURE}。フーリエの反転公式（変換は ∫ f(x)e^(−2πixξ) dx と読みました）"),
                (_, true) => format!("{SURE}。フーリエの反転公式（変換は ∫ f(x)e^(−iωx) dx と読みました）"),
                _ => "変換の約束によります。この行だけでは決められません（変換を定義する行を書いてください）".into(),
            });
        }
    }
    let transformed = ["{cal_F}", "{hat_", "@laplace("].iter().any(|w| whole.contains(w));
    // 畳み込みだけの行: 両辺を変換して比べる
    if !transformed {
        let case = |t: &str| format!("{{cal_F}} ({t})");
        let (l, r) = (case(&left), case(&right));
        let c = Case { left: &l, right: &r, names: &names, capitals: &[], rule: Rule::usual(true), calc: &calc };
        // 0 から t までの畳み込みは、片側の変換で
        let Some((told, _)) = c.decide(None) else {
            let case = |t: &str| format!("@laplace(t)({t})");
            let (l, r) = (case(&left), case(&right));
            let c = Case { left: &l, right: &r, names: &names, capitals: &[], rule: Rule::laplace(), calc: &calc };
            let (told, _) = whole.contains(",0,t)").then(|| c.decide(None)).flatten()?;
            return answer(match told {
                Told::Same => format!("{SURE}。両辺のラプラス変換が同じ（f ∗ g は 0 から t までの積分）"),
                Told::Differs(_) => format!("{NOT}。両辺をラプラス変換すると、違う式になります"),
            });
        };
        return answer(match told {
            Told::Same => format!("{SURE}。両辺のフーリエ変換が同じ（畳み込みの積分が収束するどの関数でも）"),
            Told::Differs(_) => format!("{NOT}。両辺をフーリエ変換すると、違う式になります"),
        });
    }
    let laplace = whole.contains("@laplace(");
    // F(s) は f の変換。$F$ を決める行があれば、それが約束の行のときだけ
    let capitals: Vec<String> = if laplace { names.iter().filter(|n| n.len() == 1).map(|n| n.to_uppercase()).filter(|n| !super::taken(sheet, n)).collect() } else { Vec::new() };
    let place = places(&whole, &names, &capitals)?.or_else(|| laplace.then(|| "s".to_string()).or_else(|| ["xi", "omega"].into_iter().find(|w| whole.contains(&format!("{{{w}}}"))).map(String::from)));
    let run = |rule: Rule| Case { left: &left, right: &right, names: &names, capitals: &capitals, rule, calc: &calc }.decide(place.as_deref());
    if laplace {
        return answer(match run(Rule::laplace())?.0 {
            Told::Same => format!("{SURE}。𝓛[f](s) = ∫₀^∞ f(t)e^(−st) dt の積分が収束するどの関数・どの s でも（f ∗ g は 0 から t までの積分）"),
            Told::Differs(at) => format!("{NOT}。両辺を {} の変換で書くと、{at}の係数が違います", names.iter().map(|n| crate::expand::screen_name(n)).collect::<Vec<_>>().join("・")),
        });
    }
    if let Some((rule, _)) = given.filter(|g| !g.0.laplace) {
        return answer(match run(rule)?.0 {
            Told::Same => format!("{SURE}。上の行の変換の約束で、どの（速く減る）関数でも"),
            Told::Differs(at) => format!("{NOT}。上の行の変換の約束で両辺を計算すると、{at}の係数が違います"),
        });
    }
    // 約束の行が無い: ξ なら e^{-2πixξ}、ω・k なら e^{-iωx}
    let angular = matches!(place.as_deref(), Some("omega" | "k" | "p"));
    // もう 1 つの約束 $\frac1{\sqrt{2\pi}}\int f(x)e^{-i\omega x}dx$ でも
    let root = Rule { front: div(&num(1.0), &Expr::Call(crate::functions::Func::Sqrt, vec![mul(&num(2.0), &Expr::Const(Constant::Pi))])), ..Rule::usual(true) };
    let own = run(Rule::usual(angular))?.0;
    let (other, even) = (run(Rule::usual(!angular))?.0, run(root)?.0);
    if own != Told::Same && other != Told::Same && even == Told::Same {
        return answer(format!("変換の約束によります: 1/√(2π) ∫ f(x)e^(−iωx) dx なら成り立ち、∫ f(x){} dx なら成り立ちません。この行だけでは決められません（変換を定義する行を書いてください）", if angular { "e^(−iωx)" } else { "e^(−2πixξ)" }));
    }
    let said = |angular: bool| if angular { "e^(−iωx)" } else { "e^(−2πixξ)" };
    answer(match (own, other) {
        (Told::Same, Told::Same) => format!("{SURE}。どの（速く減る）関数でも"),
        (Told::Same, _) => {
            notes.push(format!("変換は ∫ f(x){} dx と読みました（約束が違うと、係数が変わります）", said(angular)));
            format!("{SURE}。{} を掛けて積分する約束で、どの（速く減る）関数でも", said(angular))
        }
        (_, Told::Same) => format!("変換の約束によります: {} を掛けて積分する変換なら成り立ち、{} なら成り立ちません。この行だけでは決められません（変換を定義する行を書いてください）", said(!angular), said(angular)),
        (Told::Differs(at), _) => format!("{NOT}。両辺を計算すると、{at}の係数が違います"),
    })
}

/// 決めた関数 $g(x)=f(x-a)$（右辺に決めていない関数がある）を使う式に、右辺を入れる。変換の記号 `{hat_g}(…)` は `{cal_F} [g](…)` に
fn parse_hats(t: &str, names: &[String]) -> Option<Expr> {
    let known: Vec<String> = names.iter().cloned().chain(names.iter().map(|n| format!("hat_{n}"))).chain(["delta".to_string()]).collect();
    parse_with(&prepared(t, "x")?, &known).ok()
}

/// $\mathcal F^{-1}[\mathcal F[f]]$・$\mathcal F[\mathcal F^{-1}[f]]$ は f
fn cancelled(t: &str) -> String {
    let squeezed = |s: &str| s.trim_start().to_string();
    let mut out = t.to_string();
    for (a, b) in [("{cal_F} ^(-1)", "{cal_F}"), ("{cal_F}^(-1)", "{cal_F}"), ("{cal_F}", "{cal_F} ^(-1)"), ("{cal_F}", "{cal_F}^(-1)")] {
        while let Some(at) = out.find(a) {
            let rest = squeezed(&out[at + a.len()..]);
            if !rest.starts_with(['[', '(']) {
                break;
            }
            let Some(end) = matching(&rest) else { break };
            let inner = rest[1..end].trim().to_string();
            let Some(body) = inner.strip_prefix(b).map(squeezed).filter(|i| i.starts_with(['[', '(']) && matching(i) == Some(i.len() - 1)) else { break };
            out = format!("{}({}){}", &out[..at], &body[1..body.len() - 1], &rest[end + 1..]);
        }
    }
    out
}

/// 決めた関数 $g(x)=f(x-a)$ を開く
fn opened(text: &str, own: &str, sheet: &Sheet) -> Option<String> {
    let mut now = text.to_string();
    for l in sheet.lines.iter().filter(|l| l.trim() != own) {
        let Some((name, args)) = crate::parser::definition_head(l) else { continue };
        let ([x], Some((_, body))) = (args.as_slice(), l.split_once('=')) else { continue };
        if name.chars().count() != 1 || !name.starts_with(|c: char| c.is_ascii_lowercase()) || body.contains("@int") {
            continue;
        }
        let free = !unknown(body, sheet).is_empty();
        let hat = format!("{{hat_{name}}}");
        if !free || !(now.contains(&hat) || now.contains("{cal_F}") || now.contains("@laplace") || now.contains('⊛')) {
            continue;
        }
        now = now.replace(&hat, &format!("{{cal_F}} [{name}]"));
        let s = Scan::new(&now)?;
        let (mut out, mut from) = (String::new(), 0);
        for k in s.uses(&name).collect::<Vec<_>>() {
            if s.after_primes(k) != k + 1 {
                return None;
            }
            out += &s.chars(from, s.start(k));
            let call = s.tok(k + 1) == Some(&Tok::LParen);
            let arg = if call { s.chars(s.end(k + 1), s.start(s.close(k + 1)?)) } else { x.clone() };
            let b = Scan::new(body)?;
            let (mut inner, mut last) = (String::new(), 0);
            for j in b.uses(x).collect::<Vec<_>>() {
                inner += &b.chars(last, b.start(j));
                inner += &format!("({arg})");
                last = b.end(j);
            }
            inner += &b.chars(last, b.len());
            out += &format!("({})", inner.trim());
            from = if call { s.end(s.close(k + 1)?) } else { s.end(k) };
        }
        now = out + &s.chars(from, s.len());
        super::remember(vec![name]);
    }
    Some(now)
}
