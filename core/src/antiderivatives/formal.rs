//! 決めていない関数 $f,g,F$ の入った等式 $\int F'(x)\,dx=F(x)+C$・$\int f'g\,dx=fg-\int fg'\,dx$・$\int\frac{f'(x)}{f(x)}dx=\ln\lvert f(x)\rvert+C$。
//!
//! 関数の値と導関数 $f(u),f'(u),f''(u),\dots$ を、互いに関係の無い文字とみなして微分する（$\frac d{dx}f^{(k)}(u)=f^{(k+1)}(u)\,u'$、
//! $\frac d{dx}\int h\,dx=h$）。右辺の微分と中身の差が、その文字の式として 0 なら、どの関数でも成り立つ。0 でなければ、
//! 点での値と導関数は自由に選べるので、成り立たない関数がある

use std::cell::RefCell;

use crate::eval::Params;
use crate::exact::diff::diff;
use crate::exact::term::{add, mul, sub, Term};
use crate::exact::vanish::{self, Zero};
use crate::parser::Expr;

/// 決めていない関数の名前として読む文字
pub(super) const LETTERS: [&str; 10] = ["f", "g", "h", "F", "G", "H", "phi", "varphi", "psi", "u"];

struct Jet {
    name: String,
    order: u8,
    arg: Expr,
    symbol: String,
}

struct Jets<'a> {
    names: &'a [String],
    var: &'a str,
    params: &'a Params,
    calls: RefCell<Vec<Jet>>,
    /// 残った不定積分（中身・文字）
    integrals: RefCell<Vec<(Expr, String)>>,
    /// 式の中の d/dx（文字・計算した微分）
    slopes: RefCell<Vec<(String, Term)>>,
    /// 計算できない微分があったか
    stuck: std::cell::Cell<bool>,
}

fn label(head: &str, k: usize) -> String {
    format!("{head}ǀ{}", k.to_string().chars().map(|c| (b'a' + (c as u8 - b'0')) as char).collect::<String>())
}

impl Jets<'_> {
    fn call(&self, name: &str, order: u8, arg: &Expr) -> String {
        if let Some(j) = self.calls.borrow().iter().find(|j| j.name == name && j.order == order && j.arg == *arg) {
            return j.symbol.clone();
        }
        let symbol = label("fǀj", self.calls.borrow().len());
        self.calls.borrow_mut().push(Jet { name: name.into(), order, arg: arg.clone(), symbol: symbol.clone() });
        symbol
    }

    /// 関数の値を文字にした式
    fn flat(&self, e: &Expr) -> Expr {
        e.rewrite(&|x| match x {
            Expr::Apply { name, primes, args } if self.names.contains(name) => match args.as_slice() {
                [a] => Some(Expr::Var(self.call(name, *primes, a))),
                _ => None,
            },
            Expr::Binder { op, var, args, body } if op == "int" && args.is_empty() && var == self.var => {
                if let Some(i) = self.integrals.borrow().iter().find(|i| i.0 == **body) {
                    return Some(Expr::Var(i.1.clone()));
                }
                let symbol = label("fǀi", self.integrals.borrow().len());
                self.integrals.borrow_mut().push(((**body).clone(), symbol.clone()));
                Some(Expr::Var(symbol))
            }
            Expr::Binder { op, var, args, body } if op == "diff" && var == self.var => {
                let times = match args.as_slice() {
                    [] => Some(1),
                    [Expr::Num(k)] if *k >= 1.0 && *k <= 6.0 && k.fract() == 0.0 => Some(*k as usize),
                    _ => None,
                };
                let slope = times.and_then(|n| (0..n).try_fold(self.term(body)?, |t, _| self.slope(&t, 0)));
                let Some(t) = slope else {
                    self.stuck.set(true);
                    return None;
                };
                let symbol = label("fǀd", self.slopes.borrow().len());
                self.slopes.borrow_mut().push((symbol.clone(), t));
                Some(Expr::Var(symbol))
            }
            _ => None,
        })
    }

    fn term(&self, e: &Expr) -> Option<Term> {
        let flat = self.flat(e);
        let mut free = vec![self.var.to_string()];
        flat.collect_vars(&mut free);
        free.retain(|n| !self.params.contains_key(n));
        let t = vanish::expr_with(&flat, self.params, &free).ok()?.0;
        if self.stuck.get() {
            return None;
        }
        let slopes = self.slopes.borrow().clone();
        let t = slopes.iter().fold(t, |t, (s, v)| crate::exact::diff::subst(&t, s, v));
        (!t.has_division_by_zero()).then_some(t)
    }

    fn slope(&self, t: &Term, depth: usize) -> Option<Term> {
        if depth > 6 {
            return None;
        }
        let mut names = Vec::new();
        crate::exact::solve::collect_syms(t, &mut names);
        let mut out = vec![diff(t, self.var).ok()?];
        for s in names {
            let jet = self.calls.borrow().iter().find(|j| j.symbol == s).map(|j| (j.name.clone(), j.order, j.arg.clone()));
            let step = if let Some((name, order, arg)) = jet {
                let inner = self.slope(&self.term(&arg)?, depth + 1)?;
                if inner.is_zero() {
                    continue;
                }
                mul(vec![Term::Sym(self.call(&name, order + 1, &arg)), inner])
            } else {
                let body = self.integrals.borrow().iter().find(|i| i.1 == s).map(|i| i.0.clone());
                let Some(b) = body else { continue };
                self.term(&b)?
            };
            out.push(mul(vec![diff(t, &s).ok()?, step]));
        }
        Some(add(out))
    }
}

/// 式の中で呼んでいる、決めていない関数の名前
pub(super) fn unknown(text: &str, params: &Params) -> Vec<String> {
    use crate::parser::Tok;
    let Some(s) = crate::generic::Scan::new(text) else { return Vec::new() };
    let mut out: Vec<String> = Vec::new();
    for k in 0..s.len_tokens() {
        let Some(Tok::Var(n)) = s.tok(k) else { continue };
        let after = s.after_primes(k);
        // v(x) は、かっこの中が 1 文字のときだけ関数
        let like = LETTERS.contains(&n.as_str()) || matches!(n.as_str(), "v" | "w") && matches!((s.tok(after + 1), s.tok(after + 2)), (Some(Tok::Var(_)), Some(Tok::RParen)));
        if s.tok(after) == Some(&Tok::LParen) && like && !params.contains_key(n) && !crate::expand::is_defined(n) && !out.contains(n) {
            out.push(n.clone());
        }
    }
    out
}

/// $\frac d{dx}$(右辺) = 中身 が、どの関数でも成り立つか。決められなければ None
pub(super) fn holds(body: &str, right: &str, var: &str, names: &[String], params: &Params) -> Option<bool> {
    let known: Vec<String> = crate::expand::names().into_iter().chain(names.iter().cloned()).collect();
    let read = |t: &str| crate::parser::parse_with(t, &known).ok();
    let j = Jets { names, var, params, calls: RefCell::default(), integrals: RefCell::default(), slopes: RefCell::default(), stuck: Default::default() };
    let (f, g) = (j.term(&read(body)?)?, j.term(&read(right)?)?);
    let gap = sub(j.slope(&g, 0)?, f);
    match vanish::decide(&gap, &Default::default(), &[], params) {
        Zero::Always(_) => Some(true),
        Zero::Never(..) => Some(false),
        Zero::Unknown => None,
    }
}

/// 中身どうしが、どの関数でも同じか
pub(super) fn same(a: &str, b: &str, var: &str, names: &[String], params: &Params) -> Option<bool> {
    let known: Vec<String> = crate::expand::names().into_iter().chain(names.iter().cloned()).collect();
    let read = |t: &str| crate::parser::parse_with(t, &known).ok();
    let j = Jets { names, var, params, calls: RefCell::default(), integrals: RefCell::default(), slopes: RefCell::default(), stuck: Default::default() };
    let gap = sub(j.term(&read(a)?)?, j.term(&read(b)?)?);
    match vanish::decide(&gap, &Default::default(), &[], params) {
        Zero::Always(_) => Some(true),
        Zero::Never(..) => Some(false),
        Zero::Unknown => None,
    }
}
