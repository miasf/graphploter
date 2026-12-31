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

/// 条件の行 $f^{(n)}(v)=\text{body}$（例: $f''(x)=-f(x)$）。n 階以上の導関数を、低い階で書き直す
#[derive(Debug, Clone)]
pub(crate) struct Rule {
    pub name: String,
    pub order: u8,
    pub var: String,
    pub body: Expr,
}

/// 分数 $\frac{N}{D}$ にまとめた分子と分母（$\frac1h(f(x+h)-f(x))$・$\frac{f(x+h)}h-\frac{f(x)}h$ も）
fn fraction(e: &Expr) -> (Expr, Expr) {
    use crate::diff::{add, mul, sub};
    use crate::parser::BinOp;
    let one = || Expr::Num(1.0);
    match e {
        Expr::Bin(BinOp::Div, a, b) => {
            let ((p, q), (r, s)) = (fraction(a), fraction(b));
            (mul(p, s), mul(q, r))
        }
        Expr::Bin(BinOp::Mul, a, b) => {
            let ((p, q), (r, s)) = (fraction(a), fraction(b));
            (mul(p, r), mul(q, s))
        }
        Expr::Bin(op @ (BinOp::Add | BinOp::Sub), a, b) => {
            let ((p, q), (r, s)) = (fraction(a), fraction(b));
            let join = |x, y| if *op == BinOp::Add { add(x, y) } else { sub(x, y) };
            if q == s { (join(p, r), q) } else { (join(mul(p, s.clone()), mul(r, q.clone())), mul(q, s)) }
        }
        Expr::Neg(a) => {
            let (p, q) = fraction(a);
            (Expr::Neg(Box::new(p)), q)
        }
        Expr::Bin(BinOp::Pow, a, k) => {
            let times = match &**k {
                Expr::Num(k) => Some(*k),
                Expr::Neg(k) => if let Expr::Num(k) = &**k { Some(-k) } else { None },
                _ => None,
            };
            match times.filter(|k| k.fract() == 0.0 && *k != 0.0) {
                Some(k) => {
                    let (p, q) = fraction(a);
                    let raise = |e: Expr| if e == one() { e } else { crate::diff::pow(e, Expr::Num(k.abs())) };
                    if k > 0.0 { (raise(p), raise(q)) } else { (raise(q), raise(p)) }
                }
                None => (e.clone(), one()),
            }
        }
        e => (e.clone(), one()),
    }
}

struct Jet {
    name: String,
    /// 引数ごとの、微分した回数
    order: Vec<u8>,
    args: Vec<Expr>,
    symbol: String,
}

struct Jets<'a> {
    names: &'a [String],
    var: &'a str,
    params: &'a Params,
    rules: &'a [Rule],
    calls: RefCell<Vec<Jet>>,
    /// 関数の値を、何回分の導関数として数えるか。1 なら $f=\Phi'$ の $\Phi$ から数えて、定積分 $\int_a^bf\,dx=\Phi(b)-\Phi(a)$ も計算する
    lift: u8,
    /// 残った定積分 $\int_a^b$（文字・中身・下の端・上の端・中身の積分の文字）
    bounds: RefCell<Vec<(String, Term, Expr, Expr, String)>>,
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

/// 偏導関数 $f_x(a,b)$: 名前・引数ごとの微分の回数（組）・引数
pub(crate) const PARTIAL: &str = "partialǀof";

/// 反例に入れる関数の、引数の文字
pub(crate) const SLOTS: [&str; 4] = ["s′", "s′′", "s′′′", "s′′′′"];

fn label(head: &str, k: usize) -> String {
    format!("{head}ǀ{}", k.to_string().chars().map(|c| (b'a' + (c as u8 - b'0')) as char).collect::<String>())
}

impl Jets<'_> {
    fn call(&self, name: &str, order: &[u8], args: &[Expr]) -> String {
        // f(x−t) と f(−t+x) は同じ値
        let equal = |a: &Expr, b: &Expr| a == b || {
            let gap = crate::diff::sub(a.clone(), b.clone());
            let mut free = Vec::new();
            gap.collect_vars(&mut free);
            vanish::expr_with(&gap, self.params, &free).is_ok_and(|(t, asm)| matches!(vanish::decide(&t, &asm, &[], self.params), Zero::Always(_)))
        };
        let same = |j: &&Jet| j.name == name && j.order == order && j.args.len() == args.len() && j.args.iter().zip(args).all(|(a, b)| equal(a, b));
        if let Some(j) = self.calls.borrow().iter().find(same) {
            return j.symbol.clone();
        }
        let symbol = label("fǀj", self.calls.borrow().len());
        self.calls.borrow_mut().push(Jet { name: name.into(), order: order.into(), args: args.into(), symbol: symbol.clone() });
        symbol
    }

    /// 関数の値の式。条件の行のある導関数は、低い階に直す
    fn value(&self, name: &str, order: &[u8], args: &[Expr]) -> Option<Term> {
        let rule = self.rules.iter().find(|r| r.name == name);
        let ([times], [arg], Some(rule)) = (order, args, rule) else { return Some(Term::Sym(self.call(name, order, args))) };
        let top = rule.order + self.lift;
        if *times < top {
            return Some(Term::Sym(self.call(name, order, args)));
        }
        let own = "rǀl";
        let first = self.term(&crate::bound::put(&rule.body, &rule.var, &Expr::Var(own.into())))?;
        let whole = (top..*times).try_fold(first, |t, _| self.slope(&t, own, 0))?;
        self.moved(&whole, own, arg)
    }

    /// 式 `t` を表す文字
    fn standing(&self, t: Term) -> Expr {
        if let Term::Sym(s) = &t {
            return Expr::Var(s.clone());
        }
        let symbol = label("fǀd", self.slopes.borrow().len());
        self.slopes.borrow_mut().push((symbol.clone(), t));
        Expr::Var(symbol)
    }

    fn jet(&self, symbol: &str) -> Option<(String, Vec<u8>, Vec<Expr>)> {
        self.calls.borrow().iter().find(|j| j.symbol == symbol).map(|j| (j.name.clone(), j.order.clone(), j.args.clone()))
    }

    /// 式の文字 `v` を `to` にした値（関数の引数の中も）
    fn moved(&self, t: &Term, v: &str, to: &Expr) -> Option<Term> {
        let mut names = Vec::new();
        crate::exact::solve::collect_syms(t, &mut names);
        let mut now = t.clone();
        for s in names {
            if let Some((name, order, args)) = self.jet(&s).filter(|j| j.2.iter().any(|a| a.uses_var(v))) {
                let args: Vec<Expr> = args.iter().map(|a| crate::bound::put(a, v, to)).collect();
                now = crate::exact::diff::subst(&now, &s, &Term::Sym(self.call(&name, &order, &args)));
                continue;
            }
            // 残った定積分の中身・端も
            let bound = self.bounds.borrow().iter().find(|b| b.0 == s).cloned();
            if let Some((_, body, lo, hi, mark)) = bound {
                let inside = self.moved(&body, v, to)?;
                let end = |e: &Expr| crate::bound::put(e, v, to);
                let new = self.integrate(&inside, &end(&lo), &end(&hi), &mark)?;
                now = crate::exact::diff::subst(&now, &s, &new);
            }
        }
        Some(crate::exact::diff::subst(&now, v, &self.term(to)?))
    }

    /// 関数の値を文字にした式
    fn flat(&self, e: &Expr) -> Expr {
        e.rewrite(&|x| match x {
            Expr::Apply { name, primes, args } if self.names.contains(name) => match args.as_slice() {
                [_] => match self.value(name, &[*primes + self.lift], args) {
                    Some(t) => Some(self.standing(t)),
                    None => {
                        self.stuck.set(true);
                        None
                    }
                },
                _ if *primes == 0 && self.lift > 0 => Some(Expr::Var(self.call(name, &vec![0; args.len()], args))),
                _ => None,
            },
            // 偏導関数 f_x(a,b)（引数の番号ごとの回数）
            Expr::Op { op, args } if op == PARTIAL && self.lift > 0 => {
                let [Expr::Var(name), Expr::Tuple(order), at @ ..] = args.as_slice() else { return None };
                let order: Vec<u8> = order.iter().map(|k| if let Expr::Num(k) = k { *k as u8 } else { 0 }).collect();
                let order = if let [k] = order.as_slice() { vec![k + self.lift] } else { order };
                (order.len() == at.len()).then(|| Expr::Var(self.call(name, &order, at)))
            }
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
            Expr::Binder { op, var, args, body } if op == "lim" && self.lift > 0 => {
                // 片側の極限も、滑らかな式なら同じ値
                let Some(t) = args.first().and_then(|to| self.limit(var, to, body)) else {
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

    /// `own` を `to` にしても、式が微分できる値のままか（代入とロピタルの定理を使ってよい形）。
    /// $\lfloor x\rfloor$・$|x|$ と、その点で 0 になる分母・$\ln0$・$\sqrt0$ があれば false
    fn regular(&self, e: &Expr, own: &str, to: &Expr) -> bool {
        use crate::functions::Func;
        use crate::parser::BinOp;
        let vanishes = |e: &Expr| {
            let value = self.term(e).and_then(|t| self.moved(&t, own, to)).map(|t| crate::exact::commands::expand(&t));
            value.is_none_or(|t| t.is_zero() || t.has_division_by_zero() || matches!(vanish::decide(&t, &Default::default(), &[], self.params), Zero::Always(_)))
        };
        let whole = |e: &Expr| matches!(e, Expr::Num(k) if *k >= 0.0 && k.fract() == 0.0);
        let entire = |f: &Func| matches!(f, Func::Sin | Func::Cos | Func::Exp | Func::Sinh | Func::Cosh | Func::Atan);
        let ok = std::cell::Cell::new(true);
        e.rewrite(&|x| {
            let fine = match x {
                Expr::Bin(BinOp::Div, _, b) => !vanishes(b),
                Expr::Bin(BinOp::Pow, b, k) => whole(k) || !vanishes(b),
                Expr::Call(f, args) if entire(f) => args.len() == 1,
                Expr::Call(Func::Ln | Func::Sqrt, args) => args.len() == 1 && !vanishes(&args[0]),
                Expr::Call(Func::Tan, args) => args.len() == 1 && !vanishes(&Expr::Call(Func::Cos, args.clone())),
                // 積分の中は、どこでも滑らかな式だけ
                Expr::Binder { op, var, args, body } if op == "int" && args.len() == 2 => {
                    let smooth = std::cell::Cell::new(true);
                    body.rewrite(&|y| {
                        smooth.set(smooth.get() && match y {
                            Expr::Bin(BinOp::Div, _, b) => !b.uses_var(var),
                            Expr::Bin(BinOp::Pow, b, k) => whole(k) || !b.uses_var(var) && !k.uses_var(var) || matches!(&**b, Expr::Const(_)),
                            Expr::Call(f, _) => entire(f),
                            Expr::Op { op, .. } => op == PARTIAL,
                            Expr::Binder { .. } => false,
                            _ => true,
                        });
                        None
                    });
                    ok.set(ok.get() && smooth.get() && args.iter().all(|a| self.regular(a, own, to)));
                    return Some(Expr::Num(0.0));
                }
                Expr::Call(..) => false,
                Expr::Binder { op, .. } => op == "diff",
                Expr::Op { op, .. } => op == PARTIAL,
                Expr::Cond { .. } => false,
                _ => true,
            };
            ok.set(ok.get() && fine);
            None
        });
        ok.get()
    }

    /// 極限 $\lim_{h\to c}\frac{N(h)}{D(h)}$（関数はどれも、必要な回数だけ微分できる）: 分母が 0 でなければ代入した値。
    /// 分母も分子も 0 なら、両方を微分して同じことをくり返す（ロピタルの定理）
    fn limit(&self, var: &str, to: &Expr, body: &Expr) -> Option<Term> {
        const TIMES: usize = 5;
        if to.infinity_sign().is_some() || to.uses_var(var) {
            return None;
        }
        // 外の文字と混ざらない名前で
        let own = format!("{var}ǀl");
        let body = crate::bound::put(body, var, &Expr::Var(own.clone()));
        let (top, bottom) = fraction(&body);
        if !self.regular(&top, &own, to) || !self.regular(&bottom, &own, to) {
            return None;
        }
        let (top, bottom) = (self.term(&top)?, self.term(&bottom)?);
        let at = |t: &Term| Some(crate::exact::commands::expand(&self.moved(t, &own, to)?));
        let nothing = |t: &Term| t.is_zero() || matches!(vanish::decide(t, &Default::default(), &[], self.params), Zero::Always(_));
        let (mut top, mut bottom) = (top, bottom);
        for _ in 0..=TIMES {
            let (a, b) = (at(&top)?, at(&bottom)?);
            if a.has_division_by_zero() || b.has_division_by_zero() {
                return None;
            }
            if !nothing(&b) {
                return Some(mul(vec![a, crate::exact::term::pow(b, Term::int(-1))]));
            }
            if !nothing(&a) {
                return None;
            }
            (top, bottom) = (self.slope(&top, &own, 0)?, self.slope(&bottom, &own, 0)?);
        }
        None
    }

    /// 定積分 $\int_a^b$: 中身が関数の値について 1 次で、係数が $c\,g'(t)$ の形なら、$\int_a^bc\,g'(t)f(g(t))\,dt=c(\Phi(g(b))-\Phi(g(a)))$。
    /// そうでない項（$f(t)g'(t)$ など）は、中身と端ごとの 1 つの文字のまま
    fn definite(&self, var: &str, lo: &Expr, hi: &Expr, body: &Expr, mark: &str) -> Option<Term> {
        if lo.infinity_sign().is_some() || hi.infinity_sign().is_some() || lo.uses_var(var) || hi.uses_var(var) {
            return None;
        }
        // ∫_0^1 f(x) と ∫_0^1 f(t) を、同じ文字で
        let body = crate::bound::put(body, var, &Expr::Var(mark.into()));
        self.integrate(&self.term(&body)?, lo, hi, mark)
    }

    /// 文字 `mark` の式 `t` の、`lo` から `hi` までの積分
    fn integrate(&self, t: &Term, lo: &Expr, hi: &Expr, mark: &str) -> Option<Term> {
        let t = crate::exact::commands::expand(t);
        if t.is_zero() || lo == hi {
            return Some(Term::int(0));
        }
        let mut names = Vec::new();
        crate::exact::solve::collect_syms(&t, &mut names);
        let still = |t: &Term| self.slope(t, mark, 0).map(|d| crate::exact::commands::expand(&d).is_zero());
        // 積分の文字で動く、1 変数の関数の値
        let (mut moving, mut others) = (Vec::new(), false);
        for s in &names {
            let Some((name, order, args)) = self.jet(s) else {
                others |= self.bounds.borrow().iter().any(|b| b.0 == *s) && still(&Term::Sym(s.clone())) != Some(true);
                continue;
            };
            if let ([order], [arg]) = (order.as_slice(), args.as_slice()) {
                let inner = self.slope(&self.term(arg)?, mark, 0)?;
                if !crate::exact::commands::expand(&inner).is_zero() {
                    moving.push((s.clone(), name, *order, arg.clone(), inner));
                }
            } else {
                others |= still(&Term::Sym(s.clone())) != Some(true);
            }
        }
        let (mut out, mut rest) = (Vec::new(), t.clone());
        for (s, name, order, arg, inner) in &moving {
            let c = diff(&t, s).ok()?;
            let ratio = mul(vec![c.clone(), crate::exact::term::pow(inner.clone(), Term::int(-1))]);
            let ratio = crate::exact::commands::expand(&ratio);
            let linear = moving.iter().all(|m| diff(&c, &m.0).is_ok_and(|d| d.is_zero()));
            if *order == 0 || !linear || still(&ratio) != Some(true) {
                continue;
            }
            let value = |end: &Expr| Term::Sym(self.call(name, &[order - 1], &[crate::bound::put(arg, mark, end)]));
            out.push(mul(vec![ratio, sub(value(hi), value(lo))]));
            rest = crate::exact::diff::subst(&rest, s, &Term::int(0));
        }
        let rest = crate::exact::commands::expand(&rest);
        if rest.is_zero() {
            return Some(add(out));
        }
        let mut left = Vec::new();
        crate::exact::solve::collect_syms(&rest, &mut left);
        if !others && !moving.iter().any(|m| left.contains(&m.0)) {
            // 関数の値の無い残り ∫_a^b c dt・∫_a^b t² dt
            if still(&rest) == Some(true) {
                out.push(mul(vec![rest, sub(self.term(hi)?, self.term(lo)?)]));
                return Some(add(out));
            }
            if let Some(whole) = crate::exact::integrate::antiderivative(&rest, mark).ok()? {
                let end = |e: &Expr| self.term(e).map(|v| crate::exact::diff::subst(&whole, mark, &v));
                out.push(sub(end(hi)?, end(lo)?));
                return Some(add(out));
            }
        }
        // 1 次にならない残りは、中身の全体を 1 つの文字に（部分積分は、端の文字で微分して確かめる）
        let found = self.bounds.borrow().iter().find(|b| b.1 == t && b.2 == *lo && b.3 == *hi && b.4 == mark).map(|b| b.0.clone());
        let symbol = found.unwrap_or_else(|| {
            let symbol = label("fǀb", self.bounds.borrow().len());
            self.bounds.borrow_mut().push((symbol.clone(), t.clone(), lo.clone(), hi.clone(), mark.to_string()));
            symbol
        });
        Some(Term::Sym(symbol))
    }

    /// 残った定積分の、文字 `by` での微分 $f(b)\,b'-f(a)\,a'+\int_a^b\partial f$
    fn bound_slope(&self, symbol: &str, by: &str, depth: usize) -> Option<Option<Term>> {
        let Some((_, body, lo, hi, mark)) = self.bounds.borrow().iter().find(|b| b.0 == symbol).cloned() else { return Some(None) };
        let inner = self.integrate(&self.slope(&body, by, depth + 1)?, &lo, &hi, &mark)?;
        let end = |e: &Expr| -> Option<Term> {
            let speed = self.slope(&self.term(e)?, by, depth + 1)?;
            if speed.is_zero() {
                return Some(speed);
            }
            Some(mul(vec![self.moved(&body, &mark, e)?, speed]))
        };
        Some(Some(add(vec![sub(end(&hi)?, end(&lo)?), inner])))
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
            let step = if let Some((name, order, args)) = self.jet(&s) {
                let mut parts = Vec::new();
                for (k, arg) in args.iter().enumerate() {
                    let inner = self.slope(&self.term(arg)?, by, depth + 1)?;
                    if inner.is_zero() {
                        continue;
                    }
                    let mut order = order.clone();
                    order[k] += 1;
                    parts.push(mul(vec![self.value(&name, &order, &args)?, inner]));
                }
                if parts.is_empty() {
                    continue;
                }
                add(parts)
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
    let letter = name.chars().count() == 1 && name.chars().all(|c| c.is_ascii_alphabetic()) && !matches!(name, "t" | "d" | "e" | "i");
    if !letter {
        return false;
    }
    let mut single = false;
    // 偏微分の添字 f_(x) の x は、呼び出しではない
    let below = |k: usize| (0..k).any(|j| s.tok(j) == Some(&Tok::Sub) && s.close(j + 1).is_some_and(|end| k < end));
    for k in (0..s.len_tokens()).filter(|k| matches!(s.tok(*k), Some(Tok::Var(n)) if n == name) && !below(*k)) {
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
pub(super) fn equal(l: &Expr, r: &Expr, names: &[String], params: &Params, rules: &[Rule]) -> Option<bool> {
    let truth = compared(l, r, names, params, rules)?;
    // 条件の行の下では、同じ点での低い階の値だけが自由に選べる
    (truth.0 || rules.is_empty() || truth.1).then_some(truth.0)
}

/// どの関数でも同じか・（違うとき）左右の差が、1 つの点での、条件に縛られない値だけの式か
fn compared(l: &Expr, r: &Expr, names: &[String], params: &Params, rules: &[Rule]) -> Option<(bool, bool)> {
    let j = Jets { names, var: "", params, rules, lift: 1, bounds: RefCell::default(), nest: Default::default(), calls: RefCell::default(), integrals: RefCell::default(), slopes: RefCell::default(), stuck: Default::default() };
    let gap = sub(j.term(l)?, j.term(r)?);
    let zero = |t: &Term| match vanish::decide(t, &Default::default(), &[], params) {
        Zero::Always(_) => Some(true),
        Zero::Never(..) => Some(false),
        Zero::Unknown => None,
    };
    let bounds = j.bounds.borrow().clone();
    let mut syms = Vec::new();
    crate::exact::solve::collect_syms(&gap, &mut syms);
    let Some((_, _, lo, hi, _)) = bounds.iter().find(|b| syms.contains(&b.0)) else {
        let jets: Vec<_> = syms.iter().filter_map(|s| j.jet(s)).collect();
        let free = jets.iter().all(|a| a.1.iter().all(|k| *k > 0) && a.2 == jets[0].2);
        return zero(&gap).map(|t| (t, free));
    };
    if zero(&gap) == Some(true) {
        return Some((true, true));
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
    zero(&sub(j.term(&joined(l))?, j.term(&joined(r))?)).filter(|v| *v).map(|v| (v, true))
}

/// 具体的な関数を入れた両辺の式。`primitive` は、名前ごとの関数の原始関数（文字 `s′` の式）。値の決まらない定積分が残れば None
pub(super) fn filled(l: &Expr, r: &Expr, names: &[String], params: &Params, primitive: &dyn Fn(&str, usize) -> Option<Expr>) -> Option<(Expr, Expr)> {
    let j = Jets { names, var: "", params, rules: &[], lift: 1, bounds: RefCell::default(), nest: Default::default(), calls: RefCell::default(), integrals: RefCell::default(), slopes: RefCell::default(), stuck: Default::default() };
    fn concrete(j: &Jets, t: &Term, primitive: &dyn Fn(&str, usize) -> Option<Expr>, depth: usize) -> Option<Expr> {
        let mut names = Vec::new();
        crate::exact::solve::collect_syms(t, &mut names);
        let mut values = Vec::new();
        for s in names {
            if depth > 6 {
                return None;
            }
            let bound = j.bounds.borrow().iter().find(|b| b.0 == s).cloned();
            if let Some((_, body, lo, hi, mark)) = bound {
                let put = |t: &Term| concrete(j, t, primitive, depth + 1);
                values.push((s, Expr::Binder { op: "int".into(), var: mark, args: vec![put(&j.term(&lo)?)?, put(&j.term(&hi)?)?], body: Box::new(put(&body)?) }));
                continue;
            }
            let Some((name, order, args)) = j.jet(&s) else { continue };
            // 1 変数は原始関数から、2 変数以上は関数そのものから微分する
            let mut body = primitive(&name, args.len())?;
            for (k, n) in order.iter().enumerate() {
                body = (0..*n).try_fold(body, |e, _| crate::diff::diff(&e, SLOTS[k]).ok())?;
            }
            for (k, a) in args.iter().enumerate() {
                let value = concrete(j, &j.term(a)?, primitive, depth + 1)?;
                body = crate::bound::put(&body, SLOTS[k], &value);
            }
            values.push((s, body));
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
    let j = Jets { names, var, params, rules: &[], lift: 0, bounds: RefCell::default(), nest: Default::default(), calls: RefCell::default(), integrals: RefCell::default(), slopes: RefCell::default(), stuck: Default::default() };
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
    let j = Jets { names, var, params, rules: &[], lift: 0, bounds: RefCell::default(), nest: Default::default(), calls: RefCell::default(), integrals: RefCell::default(), slopes: RefCell::default(), stuck: Default::default() };
    let gap = sub(j.term(&read(a)?)?, j.term(&read(b)?)?);
    match vanish::decide(&gap, &Default::default(), &[], params) {
        Zero::Always(_) => Some(true),
        Zero::Never(..) => Some(false),
        Zero::Unknown => None,
    }
}
