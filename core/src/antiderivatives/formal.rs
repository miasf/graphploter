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
    /// 関数の値を、何回分の導関数として数えるか。1 なら $f=\Phi'$ の $\Phi$ から数えて、定積分 $\int_a^bf\,dx=\Phi(b)-\Phi(a)$ も計算する
    lift: u8,
    /// 残った定積分 $\int_a^b$（文字・中身・下の端・上の端・中身の積分の文字）
    bounds: RefCell<Vec<(String, Expr, Expr, Expr, String)>>,
    /// いま読んでいる定積分の入れ子の深さ
    nest: std::cell::Cell<usize>,
    /// 残った不定積分（中身・文字）
    integrals: RefCell<Vec<(Expr, String)>>,
    /// 式の中の d/dx（文字・計算した微分）
    slopes: RefCell<Vec<(String, Term)>>,
    /// 計算できない微分があったか
    stuck: std::cell::Cell<bool>,
}

/// 定積分の中身を比べるときの、積分の文字。入れ子の内側と外側では別の文字（$\iint f(x)g(y)\,dxdy$ の x と y を混ぜない）
fn mark(nest: usize) -> String {
    label("sǀ", nest)
}

fn label(head: &str, k: usize) -> String {
    format!("{head}ǀ{}", k.to_string().chars().map(|c| (b'a' + (c as u8 - b'0')) as char).collect::<String>())
}

impl Jets<'_> {
    fn call(&self, name: &str, order: u8, arg: &Expr) -> String {
        // f(x−t) と f(−t+x) は同じ値
        let same = |a: &Expr| a == arg || {
            let gap = crate::diff::sub(a.clone(), arg.clone());
            let mut free = Vec::new();
            gap.collect_vars(&mut free);
            vanish::expr_with(&gap, self.params, &free).is_ok_and(|(t, asm)| matches!(vanish::decide(&t, &asm, &[], self.params), Zero::Always(_)))
        };
        if let Some(j) = self.calls.borrow().iter().find(|j| j.name == name && j.order == order && same(&j.arg)) {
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
                [a] => Some(Expr::Var(self.call(name, *primes + self.lift, a))),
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
            Expr::Binder { op, var, args, body } if op == "int" && args.len() == 2 && self.lift > 0 => {
                self.nest.set(self.nest.get() + 1);
                let value = self.definite(var, &args[0], &args[1], body, &mark(self.nest.get()));
                self.nest.set(self.nest.get() - 1);
                let Some(t) = value else {
                    self.stuck.set(true);
                    return None;
                };
                let symbol = label("fǀd", self.slopes.borrow().len());
                self.slopes.borrow_mut().push((symbol.clone(), t));
                Some(Expr::Var(symbol))
            }
            Expr::Binder { op, var, args, body } if op == "diff" && (var == self.var || self.var.is_empty()) => {
                let times = match args.as_slice() {
                    [] => Some(1),
                    [Expr::Num(k)] if *k >= 1.0 && *k <= 6.0 && k.fract() == 0.0 => Some(*k as usize),
                    _ => None,
                };
                let slope = times.and_then(|n| (0..n).try_fold(self.term(body)?, |t, _| self.slope(&t, var, 0)));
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

    /// 定積分 $\int_a^b$: 中身が関数の値について 1 次で、係数が $c\,g'(t)$ の形なら、$\int_a^bc\,g'(t)f(g(t))\,dt=c(\Phi(g(b))-\Phi(g(a)))$。
    /// そうでない項（$f(t)g'(t)$ など）は、中身と端ごとの 1 つの文字のまま
    fn definite(&self, var: &str, lo: &Expr, hi: &Expr, body: &Expr, mark: &str) -> Option<Term> {
        if lo.infinity_sign().is_some() || hi.infinity_sign().is_some() || lo.uses_var(var) || hi.uses_var(var) {
            return None;
        }
        // ∫_0^1 f(x) と ∫_0^1 f(t) を、同じ文字で
        let body = crate::bound::put(body, var, &Expr::Var(mark.into()));
        let t = crate::exact::commands::expand(&self.term(&body)?);
        let mut names = Vec::new();
        crate::exact::solve::collect_syms(&t, &mut names);
        let still = |t: &Term| self.slope(t, mark, 0).map(|d| crate::exact::commands::expand(&d).is_zero());
        // 積分の文字で動く関数の値
        let mut moving = Vec::new();
        for s in &names {
            let jet = self.calls.borrow().iter().find(|j| j.symbol == *s).map(|j| (j.name.clone(), j.order, j.arg.clone()));
            let Some((name, order, arg)) = jet else { continue };
            let inner = self.slope(&self.term(&arg)?, mark, 0)?;
            if !crate::exact::commands::expand(&inner).is_zero() {
                moving.push((s.clone(), name, order, arg, inner));
            }
        }
        let at = |arg: &Expr, end: &Expr| arg.rewrite(&|e| matches!(e, Expr::Var(v) if v == mark).then(|| end.clone()));
        let (mut out, mut rest) = (Vec::new(), t.clone());
        for (s, name, order, arg, inner) in &moving {
            let c = diff(&t, s).ok()?;
            let ratio = mul(vec![c.clone(), crate::exact::term::pow(inner.clone(), Term::int(-1))]);
            let ratio = crate::exact::commands::expand(&ratio);
            let linear = moving.iter().all(|m| diff(&c, &m.0).is_ok_and(|d| d.is_zero()));
            if *order == 0 || !linear || still(&ratio) != Some(true) {
                continue;
            }
            let value = |end: &Expr| Term::Sym(self.call(name, order - 1, &at(arg, end)));
            out.push(mul(vec![ratio, sub(value(hi), value(lo))]));
            rest = crate::exact::diff::subst(&rest, s, &Term::int(0));
        }
        let rest = crate::exact::commands::expand(&rest);
        if rest.is_zero() {
            return Some(add(out));
        }
        let mut left = Vec::new();
        crate::exact::solve::collect_syms(&rest, &mut left);
        if !moving.iter().any(|m| left.contains(&m.0)) {
            // 関数の値の無い残り ∫_a^b c dt・∫_a^b t² dt
            if still(&rest) == Some(true) {
                out.push(mul(vec![rest, sub(self.term(hi)?, self.term(lo)?)]));
                return Some(add(out));
            }
            let whole = crate::exact::integrate::antiderivative(&rest, mark).ok()??;
            let end = |e: &Expr| self.term(e).map(|v| crate::exact::diff::subst(&whole, mark, &v));
            out.push(sub(end(hi)?, end(lo)?));
            return Some(add(out));
        }
        // 1 次にならない残りは、中身の全体を 1 つの文字に（部分積分は、端の文字で微分して確かめる）
        let found = self.bounds.borrow().iter().find(|b| b.1 == body && b.2 == *lo && b.3 == *hi).map(|b| b.0.clone());
        let symbol = found.unwrap_or_else(|| {
            let symbol = label("fǀb", self.bounds.borrow().len());
            self.bounds.borrow_mut().push((symbol.clone(), body.clone(), lo.clone(), hi.clone(), mark.to_string()));
            symbol
        });
        Some(Term::Sym(symbol))
    }

    /// 残った定積分の、文字 `by` での微分 $f(b)\,b'-f(a)\,a'$（中身も `by` で動くときは None）
    fn bound_slope(&self, symbol: &str, by: &str, depth: usize) -> Option<Option<Term>> {
        let Some((_, body, lo, hi, mark)) = self.bounds.borrow().iter().find(|b| b.0 == symbol).cloned() else { return Some(None) };
        if body.uses_var(by) {
            return None;
        }
        let end = |e: &Expr| -> Option<Term> {
            let speed = self.slope(&self.term(e)?, by, depth + 1)?;
            if speed.is_zero() {
                return Some(speed);
            }
            let value = body.rewrite(&|x| matches!(x, Expr::Var(v) if *v == mark).then(|| e.clone()));
            Some(mul(vec![self.term(&value)?, speed]))
        };
        Some(Some(sub(end(&hi)?, end(&lo)?)))
    }

    fn term(&self, e: &Expr) -> Option<Term> {
        let flat = self.flat(e);
        let mut free: Vec<String> = if self.var.is_empty() { Vec::new() } else { vec![self.var.to_string()] };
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

    /// 文字 `by` での微分
    fn slope(&self, t: &Term, by: &str, depth: usize) -> Option<Term> {
        if depth > 6 {
            return None;
        }
        let mut names = Vec::new();
        crate::exact::solve::collect_syms(t, &mut names);
        let mut out = vec![diff(t, by).ok()?];
        for s in names {
            let jet = self.calls.borrow().iter().find(|j| j.symbol == s).map(|j| (j.name.clone(), j.order, j.arg.clone()));
            let step = if let Some((name, order, arg)) = jet {
                let inner = self.slope(&self.term(&arg)?, by, depth + 1)?;
                if inner.is_zero() {
                    continue;
                }
                mul(vec![Term::Sym(self.call(&name, order + 1, &arg)), inner])
            } else if let Some(step) = self.bound_slope(&s, by, depth)? {
                step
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

/// 1 文字の名前を、関数の名前として使っているか: 括弧の無い所に 1 度も現れず（$a(b+c)=ab+ac$ の a は数）、$p(x)$・$p(0)$・$p(-x)$ のように
/// 文字か数 1 つを受ける所がある
fn like_function(s: &crate::generic::Scan, name: &str) -> bool {
    use crate::parser::Tok;
    let letter = name.chars().count() == 1 && name.chars().all(|c| c.is_ascii_alphabetic()) && !matches!(name, "x" | "y" | "z" | "t" | "d" | "e" | "i");
    if !letter {
        return false;
    }
    let mut single = false;
    for k in (0..s.len_tokens()).filter(|k| matches!(s.tok(*k), Some(Tok::Var(n)) if n == name)) {
        let open = s.after_primes(k);
        let Some(end) = (s.tok(open) == Some(&Tok::LParen)).then(|| s.close(open)).flatten() else { return false };
        let from = open + 1 + usize::from(s.tok(open + 1) == Some(&Tok::Minus));
        single |= from + 1 == end && matches!(s.tok(from), Some(Tok::Var(_) | Tok::Num(_)));
    }
    single
}

/// 呼び出しの形 `f(…)`・`f'(…)` で使っている、関数の名前の文字
pub(super) fn called(text: &str) -> Vec<String> {
    use crate::parser::Tok;
    let Some(s) = crate::generic::Scan::new(text) else { return Vec::new() };
    let mut out: Vec<String> = Vec::new();
    for k in 0..s.len_tokens() {
        let Some(Tok::Var(n)) = s.tok(k) else { continue };
        if s.tok(s.after_primes(k)) == Some(&Tok::LParen) && !out.contains(n) && (LETTERS.contains(&n.as_str()) || like_function(&s, n)) {
            out.push(n.clone());
        }
    }
    out
}

/// 微分の入った両辺が、どの関数でも同じか。微分する文字は、いくつあってもよい
pub(super) fn equal(l: &Expr, r: &Expr, names: &[String], params: &Params) -> Option<bool> {
    let j = Jets { names, var: "", params, lift: 1, bounds: RefCell::default(), nest: Default::default(), calls: RefCell::default(), integrals: RefCell::default(), slopes: RefCell::default(), stuck: Default::default() };
    let gap = sub(j.term(l)?, j.term(r)?);
    let zero = |t: &Term| match vanish::decide(t, &Default::default(), &[], params) {
        Zero::Always(_) => Some(true),
        Zero::Never(..) => Some(false),
        Zero::Unknown => None,
    };
    let bounds = j.bounds.borrow().clone();
    let mut syms = Vec::new();
    crate::exact::solve::collect_syms(&gap, &mut syms);
    let Some((_, _, lo, hi, _)) = bounds.iter().find(|b| syms.contains(&b.0)) else { return zero(&gap) };
    if zero(&gap) == Some(true) {
        return Some(true);
    }
    // 残った定積分 ∫_a^b fg' dx: 端の文字 b で微分して 0、b を a にして 0 なら、どの b でも 0
    let Expr::Var(b) = hi else { return None };
    if lo.uses_var(b) || bounds.iter().any(|x| x.2 != *lo || x.3 != *hi) || zero(&j.slope(&gap, b, 0)?) != Some(true) {
        return None;
    }
    let joined = |e: &Expr| e.rewrite(&|x| match x {
        Expr::Binder { op, args, .. } if op == "int" && args.len() == 2 && args[0] == *lo && args[1] == *hi => Some(Expr::Num(0.0)),
        Expr::Var(v) if v == b => Some(lo.clone()),
        _ => None,
    });
    zero(&sub(j.term(&joined(l))?, j.term(&joined(r))?)).filter(|v| *v)
}

/// 具体的な関数を入れた両辺の式。`primitive` は、名前ごとの関数の原始関数（文字 `s′` の式）。値の決まらない定積分が残れば None
pub(super) fn filled(l: &Expr, r: &Expr, names: &[String], params: &Params, primitive: &dyn Fn(&str) -> Option<Expr>) -> Option<(Expr, Expr)> {
    let j = Jets { names, var: "", params, lift: 1, bounds: RefCell::default(), nest: Default::default(), calls: RefCell::default(), integrals: RefCell::default(), slopes: RefCell::default(), stuck: Default::default() };
    fn concrete(j: &Jets, t: &Term, primitive: &dyn Fn(&str) -> Option<Expr>, depth: usize) -> Option<Expr> {
        let mut names = Vec::new();
        crate::exact::solve::collect_syms(t, &mut names);
        let mut values = Vec::new();
        for s in names {
            if depth > 6 {
                return None;
            }
            let bound = j.bounds.borrow().iter().find(|b| b.0 == s).cloned();
            if let Some((_, body, lo, hi, mark)) = bound {
                let put = |e: &Expr| concrete(j, &j.term(e)?, primitive, depth + 1);
                values.push((s, Expr::Binder { op: "int".into(), var: mark, args: vec![put(&lo)?, put(&hi)?], body: Box::new(put(&body)?) }));
                continue;
            }
            let jet = j.calls.borrow().iter().find(|c| c.symbol == s).map(|c| (c.name.clone(), c.order, c.arg.clone()));
            let Some((name, order, arg)) = jet else { continue };
            let body = (0..order).try_fold(primitive(&name)?, |e, _| crate::diff::diff(&e, "s′").ok())?;
            values.push((s, crate::bound::put(&body, "s′", &concrete(j, &j.term(&arg)?, primitive, depth + 1)?)));
        }
        Some(crate::judge::closed::expr(t)?.substitute(&|v| values.iter().find(|x| x.0 == v).map(|x| x.1.clone())))
    }
    Some((concrete(&j, &j.term(l)?, primitive, 0)?, concrete(&j, &j.term(r)?, primitive, 0)?))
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
    let j = Jets { names, var, params, lift: 0, bounds: RefCell::default(), nest: Default::default(), calls: RefCell::default(), integrals: RefCell::default(), slopes: RefCell::default(), stuck: Default::default() };
    let (f, g) = (j.term(&read(body)?)?, j.term(&read(right)?)?);
    let gap = sub(j.slope(&g, var, 0)?, f);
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
    let j = Jets { names, var, params, lift: 0, bounds: RefCell::default(), nest: Default::default(), calls: RefCell::default(), integrals: RefCell::default(), slopes: RefCell::default(), stuck: Default::default() };
    let gap = sub(j.term(&read(a)?)?, j.term(&read(b)?)?);
    match vanish::decide(&gap, &Default::default(), &[], params) {
        Zero::Always(_) => Some(true),
        Zero::Never(..) => Some(false),
        Zero::Unknown => None,
    }
}
