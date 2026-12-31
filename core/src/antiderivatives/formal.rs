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

use super::held::Held;

/// 決めていない関数の名前として読む文字
pub(super) const LETTERS: [&str; 10] = ["f", "g", "h", "F", "G", "H", "phi", "varphi", "psi", "u"];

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
    held: &'a Held,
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
    /// 引数の式。中の関数の値 f(−s) は、条件を使って代表の点の値に直す（読めない演算は、1 つの文字とみなす）
    fn plain(&self, e: &Expr) -> Option<Term> {
        let values = RefCell::new(Vec::<(String, Term)>::new());
        let e = e.rewrite(&|x| {
            let known = match x {
                Expr::Apply { name, primes, args } if self.lift > 0 && args.len() == 1 && self.names.contains(name) => self.value(name, &[*primes + self.lift], args),
                Expr::Apply { .. } | Expr::Op { .. } => None,
                _ => return None,
            };
            use std::hash::{Hash, Hasher};
            let mut h = std::collections::hash_map::DefaultHasher::new();
            format!("{x:?}").hash(&mut h);
            let symbol = format!("oǀ{:x}", h.finish());
            if let Some(t) = known {
                values.borrow_mut().push((symbol.clone(), t));
            }
            Some(Expr::Var(symbol))
        });
        let mut free = Vec::new();
        e.collect_vars(&mut free);
        let t = vanish::expr_with(&e, self.params, &free).ok()?.0;
        let t = values.into_inner().iter().fold(t, |t, (s, v)| crate::exact::diff::subst(&t, s, v));
        Some(crate::exact::commands::expand(&t))
    }

    fn nothing(&self, t: &Term) -> bool {
        t.is_zero() || matches!(vanish::decide(t, &Default::default(), &[], self.params), Zero::Always(_))
    }

    fn call(&self, name: &str, order: &[u8], args: &[Expr]) -> String {
        // f(x−t) と f(−t+x) は同じ値
        let equal = |a: &Expr, b: &Expr| a == b || self.plain(&crate::diff::sub(a.clone(), b.clone())).is_some_and(|t| self.nothing(&t));
        // 引数の中の関数の値も、ここへ来る（借りたまま比べない）
        let known: Vec<(Vec<Expr>, String)> = self.calls.borrow().iter().filter(|j| j.name == name && j.order == order && j.args.len() == args.len() && j.args.iter().zip(args).all(|(a, b)| nested(a) == nested(b))).map(|j| (j.args.clone(), j.symbol.clone())).collect();
        if let Some(j) = known.iter().find(|j| j.0.iter().zip(args).all(|(a, b)| equal(a, b))) {
            return j.1.clone();
        }
        let symbol = label("fǀj", self.calls.borrow().len());
        self.calls.borrow_mut().push(Jet { name: name.into(), order: order.into(), args: args.into(), symbol: symbol.clone() });
        symbol
    }

    /// 条件 $f(c-x)=\pm f(x)$・$f(x+p)=\pm f(x)$ の下で、`order` 回の値を、前に出た点での値で書く。
    ///
    /// 0 回の値 $\Phi$（$\Phi'=f$）は、定数を足してもよいので、$f(c-x)=f(x)$ なら $\Phi(c-x)=-\Phi(x)$、$f(c-x)=-f(x)$ なら $\Phi(c-x)=\Phi(x)$ となるものを選ぶ。
    /// $f(x+p)=f(x)$ なら $\Phi(x+p)=\Phi(x)+P$（$P$ は 1 周期の積分）
    fn turned(&self, name: &str, order: u8, arg: &Expr) -> Term {
        use crate::diff::{add as plus, sub as minus_of};
        let own = || Term::Sym(self.call(name, &[order], std::slice::from_ref(arg)));
        let (mirror, shift) = (self.held.mirror(name), self.held.shift(name));
        if self.lift == 0 || mirror.is_none() && shift.is_none() {
            return own();
        }
        let signed = |minus: bool, t: Term| if minus { crate::exact::term::neg(t) } else { t };
        // 奇関数の 1 周期の積分は 0
        let whole = || if mirror.is_some_and(|m| m.1) { Term::int(0) } else { Term::Sym(self.call(&format!("{name}ǀp"), &[], &[])) };
        let grows = order == 0 && shift.is_some_and(|s| !s.1);
        // 差が周期の何倍か
        let steps = |gap: Expr| -> Option<i64> {
            let t = self.plain(&gap)?;
            if self.nothing(&t) {
                return Some(0);
            }
            let p = self.plain(shift?.0)?;
            let ratio = crate::exact::commands::expand(&crate::exact::term::div(t, p));
            ratio.as_rat().filter(|q| q.is_int()).and_then(|q| q.to_string().parse().ok())
        };
        let moved = |n: i64, t: Term| {
            if grows { add(vec![t, mul(vec![Term::int(n), whole()])]) } else { signed(n % 2 != 0 && shift.is_some_and(|s| s.1), t) }
        };
        let flip = mirror.is_some_and(|m| m.1) ^ (order % 2 == 0);
        // 折り返しても（周期を除いて）同じ点
        if let Some(n) = mirror.and_then(|(c, _)| steps(minus_of(plus(arg.clone(), arg.clone()), c.clone()))) {
            if flip ^ (n % 2 != 0 && shift.is_some_and(|s| s.1)) {
                return if grows { mul(vec![Term::rat(n, 2), whole()]) } else { Term::int(0) };
            }
        }
        let known: Vec<(Expr, String)> = self.calls.borrow().iter().filter(|j| j.name == name && j.order == [order] && nested(&j.args[0]) == nested(arg)).map(|j| (j.args[0].clone(), j.symbol.clone())).collect();
        for (v, s) in known {
            if let Some(n) = steps(minus_of(arg.clone(), v.clone())) {
                return moved(n, Term::Sym(s));
            }
            if let Some(n) = mirror.and_then(|(c, _)| steps(minus_of(plus(arg.clone(), v), c.clone()))) {
                return moved(n, signed(flip, Term::Sym(s)));
            }
        }
        own()
    }

    /// 条件 $f'(x)=2x+g'(x)$ の右辺（どこでも滑らかな式と、導関数の定数倍の和）の原始関数。文字は `own`
    fn summed_rule(&self, rule: &super::held::Rule, own: &str) -> Option<Term> {
        use crate::functions::Func;
        use crate::parser::BinOp;
        let smooth = std::cell::Cell::new(rule.order == 1 && self.lift > 0);
        rule.body.rewrite(&|x| {
            smooth.set(smooth.get() && match x {
                Expr::Num(_) | Expr::Const(_) | Expr::Var(_) | Expr::Neg(_) => true,
                Expr::Bin(BinOp::Pow, b, k) => matches!(&**k, Expr::Num(k) if *k >= 0.0 && k.fract() == 0.0) || matches!(&**b, Expr::Const(_)),
                Expr::Bin(BinOp::Div, _, b) => !b.uses_var(&rule.var),
                Expr::Bin(..) => true,
                Expr::Call(f, _) => matches!(f, Func::Sin | Func::Cos | Func::Exp),
                Expr::Apply { primes, args, .. } => *primes > 0 && matches!(args.as_slice(), [Expr::Var(v)] if *v == rule.var),
                _ => false,
            });
            None
        });
        if !smooth.get() {
            return None;
        }
        let mut rest = self.term(&crate::bound::put(&rule.body, &rule.var, &Expr::Var(own.into())))?;
        let mut syms = Vec::new();
        crate::exact::solve::collect_syms(&rest, &mut syms);
        let mut out = Vec::new();
        for s in syms {
            let Some((name, order, args)) = self.jet(&s) else { continue };
            let c = diff(&rest, &s).ok().filter(Term::is_number)?;
            out.push(mul(vec![c, self.value(&name, &[order.first()?.checked_sub(1)?], &args)?]));
            rest = crate::exact::diff::subst(&rest, &s, &Term::int(0));
        }
        out.push(crate::exact::integrate::antiderivative(&rest, own).ok()??);
        Some(add(out))
    }

    /// 条件 $f(1)=2$ の下の $f^{-1}(2)=1$
    fn reached(&self, inverse: &str, at: &Expr) -> Option<Expr> {
        let (_, of) = self.held.inverses.iter().find(|x| x.0 == inverse)?;
        self.held.points.iter().flat_map(|(a, b)| [(a, b), (b, a)]).find_map(|(p, v)| match p {
            Expr::Apply { name, primes: 0, args } if name == of && args.len() == 1 && self.plain(&crate::diff::sub(v.clone(), at.clone())).is_some_and(|t| self.nothing(&t)) => Some(args[0].clone()),
            _ => None,
        })
    }

    /// 引数の中の $f^{-1}(f(u))$・$f(f^{-1}(u))$ を u に
    fn undone(&self, e: &Expr) -> Expr {
        if self.held.inverses.is_empty() {
            return e.clone();
        }
        e.rewrite(&|x| {
            let Expr::Apply { name: f, primes: 0, args } = x else { return None };
            if let Some(c) = self.reached(f, args.first()?) {
                return Some(c);
            }
            let [Expr::Apply { name: g, primes: 0, args: inner }] = args.as_slice() else { return None };
            let pair = self.held.inverses.iter().any(|(a, b)| f == a && g == b || f == b && g == a);
            pair.then(|| self.undone(&inner[0]))
        })
    }

    /// 関数の値の式。条件の行のある導関数は、低い階に直す
    fn value(&self, name: &str, order: &[u8], args: &[Expr]) -> Option<Term> {
        const OWN: &str = "rǀl";
        let ([times], [arg]) = (order, args) else { return Some(Term::Sym(self.call(name, order, args))) };
        let undone = self.undone(arg);
        let arg = &undone;
        // g(x)=xf(x) の行の下の g'(1)
        if let Some((_, v, body)) = self.held.defined.iter().find(|d| d.0 == name && *times >= self.lift) {
            let first = self.term(&crate::bound::put(body, v, &Expr::Var(OWN.into())))?;
            let whole = (self.lift..*times).try_fold(first, |t, _| self.slope(&t, OWN, 0))?;
            return self.moved(&whole, OWN, arg);
        }
        if let Some(c) = (*times == self.lift && self.lift > 0).then(|| self.reached(name, arg)).flatten() {
            return self.term(&c);
        }
        for (inverse, of) in self.held.inverses.iter().filter(|_| self.lift > 0) {
            // f(f⁻¹(u)) = f⁻¹(f(u)) = u
            let other = if name == inverse { of } else { inverse };
            if let (true, Expr::Apply { name: n, primes: 0, args: at }) = (*times == self.lift && (name == inverse || name == of), arg) {
                if let (true, [u]) = (n == other, at.as_slice()) {
                    return self.term(u);
                }
            }
            // (f⁻¹)'(u) = 1/f'(f⁻¹(u))
            if name == inverse && *times > self.lift {
                let at = Expr::Apply { name: inverse.clone(), primes: 0, args: vec![Expr::Var(OWN.into())] };
                let first = crate::exact::term::pow(self.value(of, &[self.lift + 1], &[at])?, Term::int(-1));
                let whole = (self.lift + 1..*times).try_fold(first, |t, _| self.slope(&t, OWN, 0))?;
                return self.moved(&whole, OWN, arg);
            }
        }
        let Some(rule) = self.held.rules.iter().find(|r| r.name == name) else { return Some(self.turned(name, *times, arg)) };
        let top = rule.order + self.lift;
        if *times < top {
            if let Some(whole) = (*times == self.lift).then(|| self.summed_rule(rule, OWN)).flatten() {
                return Some(add(vec![self.moved(&whole, OWN, arg)?, Term::Sym(self.call(&format!("{name}ǀc"), &[], &[]))]));
            }
            return Some(self.turned(name, *times, arg));
        }
        let first = self.term(&crate::bound::put(&rule.body, &rule.var, &Expr::Var(OWN.into())))?;
        let whole = (top..*times).try_fold(first, |t, _| self.slope(&t, OWN, 0))?;
        self.moved(&whole, OWN, arg)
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
                now = crate::exact::diff::subst(&now, &s, &self.value(&name, &order, &args)?);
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
        let sign = |x: &Expr| if let Expr::Apply { name, primes: 0, .. } = x { self.held.signs.iter().find(|s| s.0 == *name).map(|s| s.1) } else { None };
        e.rewrite(&|x| match x {
            // 条件 f(x)>0 の下の |f(x)|
            Expr::Call(crate::functions::Func::Abs, v) if v.len() == 1 && sign(&v[0]).is_some() => {
                let inside = self.flat(&v[0]);
                Some(if sign(&v[0]) == Some(true) { Expr::Neg(Box::new(inside)) } else { inside })
            }
            Expr::Call(crate::functions::Func::Sqrt, v) if matches!(v.as_slice(), [Expr::Bin(crate::parser::BinOp::Pow, a, k)] if sign(a).is_some() && matches!(&**k, Expr::Num(k) if *k == 2.0)) => {
                let Expr::Bin(_, a, _) = &v[0] else { return None };
                Some(self.flat(&Expr::Call(crate::functions::Func::Abs, vec![(**a).clone()])))
            }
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

    /// 区分求積の和 $c_n\sum_{k=l(n)}^{h(n)}g(k,n)$ で、$k=ns$ と置いた $n\,c_n\,g(ns,n)$ が n によらない、滑らかな式 $G(s)$ なら、
    /// $\lim\frac ln$・$\lim\frac hn$・$G$（文字は `sǀr`）
    fn divided(&self, body: &Expr, n: &str) -> Option<(Expr, Expr, Expr)> {
        use crate::parser::BinOp;
        // 和に掛かっている式
        fn split(e: &Expr) -> Option<(Expr, &Expr)> {
            match e {
                Expr::Binder { op, .. } if op == "sum" => Some((Expr::Num(1.0), e)),
                Expr::Neg(a) => split(a).map(|(c, s)| (crate::diff::neg(c), s)),
                Expr::Bin(BinOp::Mul, a, b) => split(a).map(|(c, s)| (crate::diff::mul(c, (**b).clone()), s)).or_else(|| split(b).map(|(c, s)| (crate::diff::mul((**a).clone(), c), s))),
                Expr::Bin(BinOp::Div, a, b) => split(a).map(|(c, s)| (crate::diff::div(c, (**b).clone()), s)),
                _ => None,
            }
        }
        const S: &str = "sǀr";
        let (c, sum) = split(body)?;
        let Expr::Binder { var: k, args, body: inside, .. } = sum else { return None };
        let [lo, hi] = args.as_slice() else { return None };
        let one = |e: &Expr| e.substitute(&|v| (v == n).then_some(Expr::Num(1.0)));
        // n によらない式なら、n = 1 を入れた式
        let steady = |e: &Expr| -> Option<Expr> {
            if !e.uses_var(n) {
                return Some(e.clone());
            }
            let put = one(e);
            self.plain(&crate::diff::sub(e.clone(), put.clone())).filter(|t| self.nothing(t)).map(|_| put)
        };
        // (端)/n の極限: 端が n の 1 次式
        let end = |e: &Expr| -> Option<Expr> {
            let zero = e.substitute(&|v| (v == n).then_some(Expr::Num(0.0)));
            let rate = crate::diff::sub(one(e), zero.clone());
            let line = crate::diff::add(crate::diff::mul(rate.clone(), Expr::Var(n.into())), zero);
            self.plain(&crate::diff::sub(e.clone(), line)).filter(|t| self.nothing(t))?;
            let t = self.plain(&rate)?;
            crate::judge::closed::expr(&t)
        };
        let whole = crate::diff::mul(crate::diff::mul(c, Expr::Var(n.into())), crate::bound::put(inside, k, &crate::diff::mul(Expr::Var(S.into()), Expr::Var(n.into()))));
        let failed = std::cell::Cell::new(false);
        let whole = whole.rewrite(&|x| match x {
            Expr::Apply { name, primes, args } => {
                let args: Option<Vec<Expr>> = args.iter().map(steady).collect();
                failed.set(failed.get() || args.is_none());
                Some(Expr::Apply { name: name.clone(), primes: *primes, args: args? })
            }
            _ => None,
        });
        if failed.get() {
            return None;
        }
        let whole = steady(&whole)?;
        // 端でも値の決まる、滑らかな式だけ（$\frac1n\sum\sqrt{n/k}$ は、広義積分になる）
        (!cuts(&whole, S)).then_some((end(lo)?, end(hi)?, whole))
    }

    /// 極限 $\lim_{h\to c}\frac{N(h)}{D(h)}$（関数はどれも、必要な回数だけ微分できる）: 分母が 0 でなければ代入した値。
    /// 分母も分子も 0 なら、両方を微分して同じことをくり返す（ロピタルの定理）
    fn limit(&self, var: &str, to: &Expr, body: &Expr) -> Option<Term> {
        const TIMES: usize = 5;
        // 区分求積 lim (1/n) Σ f(k/n) = ∫_0^1 f
        if let Some((lo, hi, inside)) = (to.infinity_sign() == Some(1)).then(|| self.divided(body, var)).flatten() {
            self.nest.set(self.nest.get() + 1);
            let value = self.definite("sǀr", &lo, &hi, &inside, &mark(self.nest.get()));
            self.nest.set(self.nest.get() - 1);
            return value;
        }
        // n → ∞ は、h = 1/n → 0
        if let Some(sign) = to.infinity_sign() {
            let own = format!("{var}ǀh");
            return self.limit(&own, &Expr::Num(0.0), &from_far(body, var, &own, sign));
        }
        if to.uses_var(var) {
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
        let at = |t: &Term| {
            let t = crate::exact::commands::expand(&self.moved(t, &own, to)?);
            Some(if self.held.points.is_empty() { t } else { self.pinned(&t)?.0 })
        };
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
        if self.broken(var, lo, hi, body) {
            return None;
        }
        // ∫_0^1 f(x) と ∫_0^1 f(t) を、同じ文字で
        let body = crate::bound::put(body, var, &Expr::Var(mark.into()));
        self.integrate(&self.term(&body)?, lo, hi, mark)
    }

    /// 条件の行で書き直せる導関数・式で決めた関数を、その式に
    fn written(&self, e: &Expr, depth: usize) -> Expr {
        if depth > 6 || self.held.rules.is_empty() && self.held.defined.is_empty() {
            return e.clone();
        }
        e.rewrite(&|x| {
            let Expr::Apply { name, primes, args } = x else { return None };
            let [arg] = args.as_slice() else { return None };
            if let Some((_, v, body)) = self.held.defined.iter().find(|d| d.0 == *name) {
                return Some(self.written(&crate::bound::put(body, v, arg), depth + 1));
            }
            let rule = self.held.rules.iter().find(|r| r.name == *name && *primes >= r.order)?;
            Some(self.written(&crate::bound::put(&rule.body, &rule.var, arg), depth + 1))
        })
    }

    /// 中身の式が、端の間の途中で値を持たないか（$\int_{-1}^1\frac{dx}{x^2}$ は、原始関数の端の差では求められない）。
    /// 端に文字があれば、いくつかの値で見て、どの値でも途中で切れるときだけ
    fn broken(&self, var: &str, lo: &Expr, hi: &Expr, body: &Expr) -> bool {
        use crate::functions::Func;
        // 条件 f'(x)=1/x² の下の f'(x)・式で決めた関数は、その式で。ほかの関数の値 f(u) は、u に値があれば値がある
        let bare = self.written(body, 0).rewrite(&|x| match x {
            Expr::Apply { args, .. } => Some(args.iter().map(|a| Expr::Call(Func::Exp, vec![a.clone()])).reduce(crate::diff::mul).unwrap_or(Expr::Num(1.0))),
            Expr::Binder { .. } | Expr::Op { .. } => Some(Expr::Num(1.0)),
            _ => None,
        });
        if !cuts(&bare, var) {
            return false;
        }
        let mut names = Vec::new();
        [&bare, lo, hi].iter().for_each(|e| e.collect_vars(&mut names));
        names.retain(|n| n != var && !self.params.contains_key(n));
        names.sort();
        names.dedup();
        (0..3).all(|k| {
            let at = |e: &Expr| e.substitute(&|n| names.iter().position(|m| m == n).map(|i| Expr::Num(0.75 + 0.5 * ((i + k) % 3) as f64 + 0.125 * i as f64)));
            let value = |e: &Expr| {
                let mut out = [num_complex::Complex64::new(0.0, 0.0)];
                crate::eval::Program::compile_with(&at(e), &[], self.params).ok()?.eval_batch(&[], &mut out);
                (out[0].re.is_finite() && out[0].im == 0.0).then_some(out[0].re)
            };
            let (Some(p), Some(q)) = (value(lo), value(hi)) else { return false };
            let (p, q) = (p.min(q), p.max(q));
            let Some(d) = super::domain::of(&at(&bare), var, self.params) else { return false };
            let spans = d.shown(p, q);
            p < q && !matches!(spans.as_slice(), [(a, b)] if (a - p).abs() < 1e-9 && (b - q).abs() < 1e-9)
        })
    }

    /// 文字 `mark` の式 `t` の、`lo` から `hi` までの積分
    fn integrate(&self, t: &Term, lo: &Expr, hi: &Expr, mark: &str) -> Option<Term> {
        let t = crate::exact::commands::expand(t);
        if t.is_zero() || lo == hi {
            return Some(Term::int(0));
        }
        let mut names = Vec::new();
        crate::exact::solve::collect_syms(&t, &mut names);
        let still = |t: &Term| self.slope(t, mark, 0).map(|d| self.nothing(&crate::exact::commands::expand(&d)));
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
            let mut inside = Vec::new();
            crate::exact::solve::collect_syms(&ratio, &mut inside);
            let ratio = if inside.iter().any(|s| s == mark) { Some(self.moved(&ratio, mark, lo)?).filter(|t| !t.has_division_by_zero())? } else { ratio };
            let value = |end: &Expr| self.value(name, &[order - 1], &[crate::bound::put(arg, mark, end)]);
            out.push(mul(vec![ratio, sub(value(hi)?, value(lo)?)]));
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

/// 文の中で、`name` を関数の名前としてだけ使っているか
pub(super) fn like_function_of(text: &str, name: &str) -> bool {
    crate::generic::Scan::new(text).is_some_and(|s| like_function(&s, name))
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
    // 長い入れ子 M(M(M(…))) でも、字句を 1 度ずつ見るだけにする
    let mut k = 0;
    while k < s.len_tokens() {
        // 偏微分の添字 f_(x) の x は、呼び出しではない
        if s.tok(k) == Some(&Tok::Sub) {
            k = s.close(k + 1).unwrap_or(k) + 1;
            continue;
        }
        if matches!(s.tok(k), Some(Tok::Var(n)) if n == name) {
            let open = s.after_primes(k);
            if s.tok(open) != Some(&Tok::LParen) {
                return false;
            }
            let from = open + 1 + usize::from(s.tok(open + 1) == Some(&Tok::Minus));
            single |= matches!(s.tok(from), Some(Tok::Var(_) | Tok::Num(_))) && s.tok(from + 1) == Some(&Tok::RParen);
        }
        k += 1;
    }
    single
}

/// 呼び出しの形 `f(…)`・`f'(…)` で使っている、関数の名前の文字
pub(super) fn called(text: &str) -> Vec<String> {
    use crate::parser::Tok;
    let Some(s) = crate::generic::Scan::new(text) else { return Vec::new() };
    let (mut out, mut seen): (Vec<String>, Vec<&str>) = (Vec::new(), Vec::new());
    for k in 0..s.len_tokens() {
        let Some(Tok::Var(n)) = s.tok(k) else { continue };
        if seen.contains(&n.as_str()) || s.tok(s.after_primes(k)) != Some(&Tok::LParen) {
            continue;
        }
        seen.push(n);
        if LETTERS.contains(&n.as_str()) || like_function(&s, n) {
            out.push(n.clone());
        }
    }
    out
}

/// 微分の入った両辺が、どの（条件を満たす）関数でも同じか。微分する文字は、いくつあってもよい
pub(super) fn equal(l: &Expr, r: &Expr, names: &[String], params: &Params, held: &Held) -> Option<bool> {
    let j = Jets::new(names, "", params, held, 1);
    let first = sub(j.term(l)?, j.term(r)?);
    let zero = |t: &Term| match vanish::decide(t, &Default::default(), &[], params) {
        Zero::Always(_) => Some(true),
        Zero::Never(..) => Some(false),
        Zero::Unknown => None,
    };
    let (gap, solved) = j.pinned(&first)?;
    if gap.is_zero() || zero(&gap) == Some(true) {
        return Some(true);
    }
    let bounds = j.bounds.borrow().clone();
    let mut syms = Vec::new();
    crate::exact::solve::collect_syms(&gap, &mut syms);
    if let Some((_, _, lo, hi, _)) = bounds.iter().find(|b| syms.contains(&b.0)) {
        match j.folded(&gap) {
            Some(true) => return Some(true),
            Some(false) if solved && held.rules.is_empty() && held.simple() => return Some(false),
            _ => {}
        }
        // 残った定積分 ∫_a^b fg' dx: 端の文字 b で微分して 0、b を a にして 0 なら、どの b でも 0
        let Expr::Var(b) = hi else { return None };
        if !held.points.is_empty() || lo.uses_var(b) || bounds.iter().any(|x| x.2 != *lo || x.3 != *hi) || zero(&j.slope(&gap, b, 0)?) != Some(true) {
            return None;
        }
        let joined = |e: &Expr| e.rewrite(&|x| match x {
            Expr::Binder { op, args, .. } if op == "int" && args.len() == 2 && args[0] == *lo && args[1] == *hi => Some(Expr::Num(0.0)),
            Expr::Var(v) if v == b => Some(lo.clone()),
            _ => None,
        });
        return zero(&sub(j.term(&joined(l))?, j.term(&joined(r))?)).filter(|v| *v);
    }
    if let Some(truth) = j.at_points(&first) {
        return Some(truth);
    }
    let jets: Vec<_> = syms.iter().filter_map(|s| j.jet(s)).collect();
    // 条件の行 f''=-f の下では、同じ点での低い階の値だけが自由に選べる
    let free = held.rules.is_empty() || held.points.is_empty() && jets.iter().all(|a| !a.1.is_empty() && a.1.iter().all(|k| *k > 0) && a.2 == jets[0].2);
    zero(&gap).filter(|t| *t || free && solved && held.simple())
}

/// 定積分の中に、区間の途中で中身が値を持たないものがあるか
pub(super) fn crossing(e: &Expr, params: &Params, held: &Held) -> bool {
    let j = Jets::new(&[], "", params, held, 1);
    let hit = std::cell::Cell::new(false);
    e.rewrite(&|x| {
        if let Expr::Binder { op, var, args, body } = x {
            hit.set(hit.get() || op == "int" && matches!(args.as_slice(), [lo, hi] if lo.infinity_sign().is_none() && hi.infinity_sign().is_none() && j.broken(var, lo, hi, body)));
        }
        None
    });
    hit.get()
}

/// 条件の行と両立しない等式か（条件を使うと、関数の値の無い、0 でない式になる）
pub(super) fn excluded(l: &Expr, r: &Expr, names: &[String], params: &Params, held: &Held) -> bool {
    let j = Jets::new(names, "", params, held, 1);
    let gap = || j.pinned(&sub(j.term(l)?, j.term(r)?)).map(|g| g.0);
    gap().is_some_and(|t| t.is_number() && !t.has_division_by_zero() && matches!(vanish::decide(&t, &Default::default(), &[], params), Zero::Never(..)))
}

impl<'a> Jets<'a> {
    fn new(names: &'a [String], var: &'a str, params: &'a Params, held: &'a Held, lift: u8) -> Jets<'a> {
        Jets { names, var, params, held, lift, bounds: RefCell::default(), nest: Default::default(), calls: RefCell::default(), integrals: RefCell::default(), slopes: RefCell::default(), stuck: Default::default() }
    }

    /// 点での値の条件 $f(0)=1$・$f(a)=f(b)$ を解いて、式から消す。2 つ目は、条件を全部使えたか。条件どうしが合わなければ None
    fn pinned(&self, t: &Term) -> Option<(Term, bool)> {
        let mut known: Vec<(String, Term)> = Vec::new();
        let mut all = true;
        let put = |t: &Term, known: &[(String, Term)]| crate::exact::commands::expand(&known.iter().fold(t.clone(), |t, (s, v)| crate::exact::diff::subst(&t, s, v)));
        for (a, b) in &self.held.points {
            let (Some(p), Some(q)) = (self.term(a), self.term(b)) else {
                all = false;
                continue;
            };
            let gap = put(&sub(p, q), &known);
            if self.nothing(&gap) {
                continue;
            }
            if gap.is_number() {
                return None;
            }
            let mut syms = Vec::new();
            crate::exact::solve::collect_syms(&gap, &mut syms);
            // 1 次で、係数が 0 でない数の文字
            let found = syms.iter().filter(|s| self.jet(s).is_some()).find_map(|s| diff(&gap, s).ok().filter(|c| c.is_number() && !c.is_zero()).map(|c| (s.clone(), c)));
            let Some((s, c)) = found else {
                all = false;
                continue;
            };
            let rest = crate::exact::diff::subst(&gap, &s, &Term::int(0));
            let value = crate::exact::commands::expand(&crate::exact::term::neg(crate::exact::term::div(rest, c)));
            known.iter_mut().for_each(|k| k.1 = crate::exact::diff::subst(&k.1, &s, &value));
            known.push((s, value));
        }
        Some((put(t, &known), all))
    }

    /// 条件 $f''=-f$・$f(0)=0$・$f'(0)=1$ の下の $f^2+f'^2=1$: x で微分して 0 で、点 0 で両辺が等しければ、どの x でも等しい。
    /// 点 0 で違えば、違う
    fn at_points(&self, gap: &Term) -> Option<bool> {
        if self.held.rules.is_empty() || self.held.points.is_empty() {
            return None;
        }
        let mut syms = Vec::new();
        crate::exact::solve::collect_syms(gap, &mut syms);
        let mut vars = Vec::new();
        syms.iter().filter_map(|s| self.jet(s)).for_each(|j| j.2.iter().for_each(|a| a.collect_vars(&mut vars)));
        vars.sort();
        vars.dedup();
        let [v] = vars.as_slice() else { return None };
        let at = std::cell::RefCell::new(Vec::<Expr>::new());
        for (a, b) in &self.held.points {
            for e in [a, b] {
                e.rewrite(&|x| {
                    if let Expr::Apply { args, .. } = x {
                        if let [p] = args.as_slice() {
                            at.borrow_mut().push(p.clone());
                        }
                    }
                    None
                });
            }
        }
        let still = self.slope(gap, v, 0).is_some_and(|d| self.nothing(&d));
        let mut at = at.into_inner();
        at.dedup();
        for p in at {
            let Some((t, _)) = self.moved(gap, v, &p).and_then(|t| self.pinned(&t)) else { continue };
            if self.nothing(&t) {
                if still {
                    return Some(true);
                }
            } else if t.is_number() && !t.has_division_by_zero() && matches!(vanish::decide(&t, &Default::default(), &[], self.params), Zero::Never(..)) {
                return Some(false);
            }
        }
        None
    }

    /// 残った定積分の和が 0 か: 区間をまん中で折り返す（$\int_a^bh=\int_a^{(a+b)/2}(h(s)+h(a+b-s))\,ds$）・向きを変える・区間をつなぐ・部分積分
    fn folded(&self, gap: &Term) -> Option<bool> {
        type Piece = (Expr, Expr, Term);
        const S: &str = "sǀz";
        let mut syms = Vec::new();
        crate::exact::solve::collect_syms(gap, &mut syms);
        let mine: Vec<_> = self.bounds.borrow().iter().filter(|b| syms.contains(&b.0)).cloned().collect();
        let (mut rest, mut pieces) = (gap.clone(), Vec::<Piece>::new());
        for (s, body, lo, hi, mark) in &mine {
            let c = diff(gap, s).ok()?;
            let mut inside = Vec::new();
            crate::exact::solve::collect_syms(&c, &mut inside);
            if mine.iter().any(|b| inside.contains(&b.0)) {
                return None;
            }
            rest = crate::exact::diff::subst(&rest, s, &Term::int(0));
            pieces.push((lo.clone(), hi.clone(), mul(vec![c, self.moved(body, mark, &Expr::Var(S.into()))?])));
        }
        let zero = |t: &Term| self.nothing(&crate::exact::commands::expand(t));
        let same = |a: &Expr, b: &Expr| a == b || self.plain(&crate::diff::sub(a.clone(), b.clone())).is_some_and(|t| self.nothing(&t));
        // 端ごとに、中身の和（上の端は +、下の端は −）
        let joins = |list: &[Piece]| {
            let mut ends: Vec<(Expr, Vec<Term>)> = Vec::new();
            for (lo, hi, t) in list {
                for (e, t) in [(hi, t.clone()), (lo, crate::exact::term::neg(t.clone()))] {
                    match ends.iter_mut().find(|x| same(&x.0, e)) {
                        Some(x) => x.1.push(t),
                        None => ends.push((e.clone(), vec![t])),
                    }
                }
            }
            ends.into_iter().all(|x| zero(&add(x.1)))
        };
        let whole = |list: &[Piece], by: &dyn Fn(&Term, &Expr, &Expr) -> Option<Term>| -> Option<Term> {
            let mut groups: Vec<Piece> = Vec::new();
            for (lo, hi, t) in list {
                match groups.iter_mut().find(|g| same(&g.0, lo) && same(&g.1, hi)) {
                    Some(g) => g.2 = add(vec![g.2.clone(), t.clone()]),
                    None => groups.push((lo.clone(), hi.clone(), t.clone())),
                }
            }
            let mut sum = vec![rest.clone()];
            for (lo, hi, t) in &groups {
                sum.push(by(t, lo, hi)?);
            }
            Some(add(sum))
        };
        let plain = |t: &Term, lo: &Expr, hi: &Expr| self.integrate(t, lo, hi, S);
        let zero = |t: &Term| zero(t) || !self.held.points.is_empty() && self.pinned(t).is_some_and(|p| zero(&p.0));
        let clear = zero(&rest);
        if clear && joins(&pieces) {
            return Some(true);
        }
        if let Some(t) = whole(&pieces, &|t, lo, hi| self.by_parts(t, lo, hi, S)).and_then(|t| self.pinned(&t)).map(|t| crate::exact::commands::expand(&in_logs(&t.0))) {
            if zero(&t) {
                return Some(true);
            }
            let mut left = Vec::new();
            crate::exact::solve::collect_syms(&t, &mut left);
            let settled = !self.bounds.borrow().iter().any(|b| left.contains(&b.0));
            if settled && !t.has_division_by_zero() && matches!(vanish::decide(&t, &Default::default(), &[], self.params), Zero::Never(..)) {
                return Some(false);
            }
        }
        if pieces.len() > 3 {
            return None;
        }
        // 1 つの積分の、書き直し
        let ways = |(lo, hi, t): &Piece| -> Vec<Piece> {
            use crate::diff::{add as plus, div, neg, sub as minus};
            let var = Expr::Var(S.into());
            let ends = plus(lo.clone(), hi.clone());
            let middle = if same(&ends, &Expr::Num(0.0)) { Expr::Num(0.0) } else { div(ends.clone(), Expr::Num(2.0)) };
            let mut out = vec![(lo.clone(), hi.clone(), t.clone())];
            if let Some(back) = self.moved(t, S, &minus(ends, var.clone())) {
                let both = crate::exact::commands::expand(&add(vec![t.clone(), back.clone()]));
                out.push((lo.clone(), middle.clone(), both.clone()));
                out.push((middle, hi.clone(), both));
                out.push((lo.clone(), hi.clone(), back));
            }
            if let Some(turned) = self.moved(t, S, &neg(var)) {
                out.push((neg(hi.clone()), neg(lo.clone()), turned));
            }
            out
        };
        let choices: Vec<Vec<Piece>> = pieces.iter().map(ways).collect();
        let total: usize = choices.iter().map(Vec::len).product();
        for k in 1..total {
            let mut k = k;
            let list: Vec<Piece> = choices.iter().map(|c| {
                let p = c[k % c.len()].clone();
                k /= c.len();
                p
            }).collect();
            if clear && joins(&list) || pieces.len() < 3 && whole(&list, &plain).is_some_and(|t| zero(&t)) {
                return Some(true);
            }
        }
        None
    }

    /// 部分積分で、関数の階を下げてそろえた定積分: $\int s\,f'(s)\,ds=[sf(s)]-\int f(s)\,ds$・$\int f(s)g'(s)\,ds=[fg]-\int f'(s)g(s)\,ds$・
    /// $\int h(f(s))f'(s)\,ds=[H(f(s))]$
    fn by_parts(&self, t: &Term, lo: &Expr, hi: &Expr, mark: &str) -> Option<Term> {
        let list = |t: Term| if let Term::Add(v) = t { v } else { vec![t] };
        let mut todo = list(crate::exact::commands::expand(t));
        let (mut out, mut left) = (Vec::new(), Vec::new());
        for _ in 0..200 {
            let Some(m) = todo.pop() else { break };
            let mut syms = Vec::new();
            crate::exact::solve::collect_syms(&m, &mut syms);
            // 積分の文字で動く関数の値
            let moving: Vec<(String, String, u8, Expr)> = syms.iter().filter_map(|s| {
                let (name, order, args) = self.jet(s)?;
                let ([k], [a]) = (order.as_slice(), args.as_slice()) else { return None };
                a.uses_var(mark).then(|| (s.clone(), name, *k, a.clone()))
            }).collect();
            let boundary = |b: &Term| Some(sub(self.moved(b, mark, hi)?, self.moved(b, mark, lo)?));
            // 係数 c と、下げた値 J（m = c·J′）
            let lowered = |(s, name, k, a): &(String, String, u8, Expr)| -> Option<(Term, Term)> {
                let c = diff(&m, s).ok()?;
                if *k == 0 || diff(&c, s).ok().is_none_or(|d| !d.is_zero()) {
                    return None;
                }
                let inner = self.slope(&self.term(a)?, mark, 0)?;
                if inner.is_zero() || !self.nothing(&self.slope(&inner, mark, 0)?) {
                    return None;
                }
                Some((crate::exact::commands::expand(&crate::exact::term::div(c, inner)), self.value(name, &[k - 1], std::slice::from_ref(a))?))
            };
            let smooth = |c: &Term| entire(c, mark) || matches!(self.moved(c, mark, lo).zip(self.moved(c, mark, hi)), Some((a, b)) if !a.has_division_by_zero() && !b.has_division_by_zero());
            let step = match moving.as_slice() {
                // h(f(s)) f'(s)
                [a, b] if a.1 == b.1 && a.3 == b.3 && a.2.abs_diff(b.2) == 1 => {
                    let (high, low) = if a.2 > b.2 { (a, b) } else { (b, a) };
                    lowered(high).filter(|(c, _)| self.nothing(&diff(c, mark).unwrap_or(Term::int(1)))).and_then(|(c, _)| {
                        let whole = crate::exact::integrate::antiderivative(&c, &low.0).ok()??;
                        Some((boundary(&whole)?, None))
                    })
                }
                // f f'' は、f' の 2 乗に
                [a, b] if a.1 == b.1 && a.3 == b.3 && a.2.min(b.2) >= self.lift && a.2.abs_diff(b.2) > 1 => {
                    let high = if a.2 > b.2 { a } else { b };
                    lowered(high).filter(|(c, _)| entire(c, mark)).and_then(|(c, j)| Some((boundary(&mul(vec![c.clone(), j.clone()]))?, Some(mul(vec![self.slope(&c, mark, 0)?, j])))))
                }
                [a] => lowered(a).filter(|(c, _)| smooth(c)).and_then(|(c, j)| Some((boundary(&mul(vec![c.clone(), j.clone()]))?, Some(mul(vec![self.slope(&c, mark, 0)?, j]))))),
                // 名前の後の関数の階を、値まで下げる
                [a, b] if a.1 != b.1 => {
                    let last = if a.1 > b.1 { a } else { b };
                    let explicit = |c: &Term| entire(c, mark);
                    lowered(last).filter(|(c, _)| last.2 > self.lift && explicit(c)).and_then(|(c, j)| Some((boundary(&mul(vec![c.clone(), j.clone()]))?, Some(mul(vec![self.slope(&c, mark, 0)?, j])))))
                }
                _ => None,
            };
            match step {
                Some((b, more)) => {
                    out.push(b);
                    if let Some(more) = more.map(|t| crate::exact::commands::expand(&t)).filter(|t| !t.is_zero()) {
                        todo.extend(list(crate::exact::commands::expand(&crate::exact::term::neg(more))));
                    }
                }
                None => left.push(m),
            }
        }
        if !todo.is_empty() {
            return None;
        }
        out.push(self.integrate(&add(left), lo, hi, mark)?);
        Some(add(out))
    }
}

/// $\ln f(1)$ のある式では $f(1)>0$ なので、$\lvert f(1)\rvert$ は $f(1)$
fn in_logs(t: &Term) -> Term {
    use crate::functions::Func;
    fn find(t: &Term, out: &mut Vec<Term>) {
        match t {
            Term::Fn(f, v) => {
                if let (Func::Ln, [Term::Sym(_)]) = (f, v.as_slice()) {
                    out.push(v[0].clone());
                }
                v.iter().for_each(|t| find(t, out));
            }
            Term::Add(v) | Term::Mul(v) => v.iter().for_each(|t| find(t, out)),
            Term::Pow(a, b) => {
                find(a, out);
                find(b, out);
            }
            _ => {}
        }
    }
    fn put(t: &Term, positive: &[Term]) -> Term {
        match t {
            Term::Fn(Func::Abs, v) if v.len() == 1 && positive.contains(&v[0]) => v[0].clone(),
            Term::Fn(f, v) => crate::exact::term::call(*f, v.iter().map(|t| put(t, positive)).collect()),
            Term::Add(v) => add(v.iter().map(|t| put(t, positive)).collect()),
            Term::Mul(v) => mul(v.iter().map(|t| put(t, positive)).collect()),
            Term::Pow(a, b) => crate::exact::term::pow(put(a, positive), put(b, positive)),
            t => t.clone(),
        }
    }
    let mut positive = Vec::new();
    find(t, &mut positive);
    if positive.is_empty() { t.clone() } else { put(t, &positive) }
}

/// `var` の値によって、値を持たなくなるかもしれない式（分母・根号・対数などの中に `var` がある）か
fn cuts(e: &Expr, var: &str) -> bool {
    use crate::functions::Func;
    use crate::parser::BinOp;
    let cut = std::cell::Cell::new(false);
    e.rewrite(&|x| {
        cut.set(cut.get() || match x {
            Expr::Bin(BinOp::Div, _, b) => b.uses_var(var),
            Expr::Bin(BinOp::Pow, b, k) => b.uses_var(var) && !matches!(&**k, Expr::Num(k) if *k >= 0.0 && k.fract() == 0.0),
            Expr::Call(f, v) => !matches!(f, Func::Sin | Func::Cos | Func::Exp | Func::Sinh | Func::Cosh | Func::Atan | Func::Abs) && v.iter().any(|a| a.uses_var(var)),
            _ => false,
        });
        None
    });
    cut.get()
}

/// `x` について、どこでも滑らかな式か（分母・根号の中に `x` が無い）
fn entire(t: &Term, x: &str) -> bool {
    use crate::functions::Func;
    let mut syms = Vec::new();
    crate::exact::solve::collect_syms(t, &mut syms);
    if !syms.iter().any(|s| s == x) {
        return true;
    }
    match t {
        Term::Add(v) | Term::Mul(v) => v.iter().all(|t| entire(t, x)),
        Term::Pow(b, k) => entire(b, x) && entire(k, x) && (k.as_rat().is_some_and(|k| k.is_int() && !k.to_string().starts_with('-')) || matches!(&**b, Term::Atom(_)) || b.is_number()),
        Term::Fn(f, v) => matches!(f, Func::Sin | Func::Cos | Func::Exp | Func::Sinh | Func::Cosh) && v.iter().all(|t| entire(t, x)),
        Term::Sym(_) => true,
        _ => false,
    }
}

/// 関数の値の重なり（$f(f(x))$ は 2）。$f(x)$ と $f(f(x))$ の引数を比べると、比べる途中で同じ比べ方に戻って終わらないので、重なりの同じ値どうしだけを比べる
fn nested(e: &Expr) -> usize {
    let deep = std::cell::Cell::new(0);
    e.rewrite(&|x| match x {
        Expr::Apply { args, .. } => {
            deep.set(deep.get().max(1 + args.iter().map(nested).max().unwrap_or(0)));
            Some(x.clone())
        }
        _ => None,
    });
    deep.get()
}

/// 極限 $n\to\pm\infty$ の中身を、$h=\pm\frac1n$ の式に（$\frac an=\pm ah$ は、分数を重ねずに）
fn from_far(e: &Expr, n: &str, h: &str, sign: i32) -> Expr {
    use crate::diff::{div, mul, neg, pow};
    use crate::parser::BinOp;
    let small = || if sign < 0 { neg(Expr::Var(h.into())) } else { Expr::Var(h.into()) };
    // 1/b
    fn turned(b: &Expr, n: &str, small: &dyn Fn() -> Expr) -> Option<Expr> {
        match b {
            Expr::Var(v) if v == n => Some(small()),
            Expr::Bin(BinOp::Pow, v, k) if matches!(&**v, Expr::Var(v) if v == n) && !k.uses_var(n) => Some(pow(small(), (**k).clone())),
            Expr::Bin(BinOp::Mul, a, b) => match (a.uses_var(n), b.uses_var(n)) {
                (false, true) => Some(div(turned(b, n, small)?, (**a).clone())),
                (true, false) => Some(div(turned(a, n, small)?, (**b).clone())),
                _ => Some(mul(turned(a, n, small)?, turned(b, n, small)?)),
            },
            _ => None,
        }
    }
    e.rewrite(&|x| match x {
        Expr::Bin(BinOp::Div, a, b) => turned(b, n, &small).map(|t| mul(from_far(a, n, h, sign), t)),
        Expr::Var(v) if v == n => Some(div(Expr::Num(1.0), small())),
        _ => None,
    })
}

/// 具体的な関数を入れた両辺の式。`primitive` は、名前ごとの関数の原始関数（文字 `s′` の式）。値の決まらない定積分が残れば None
pub(super) fn filled(l: &Expr, r: &Expr, names: &[String], params: &Params, held: &Held, primitive: &dyn Fn(&str, usize) -> Option<Expr>) -> Option<(Expr, Expr)> {
    // 決めた関数だけは、その式で
    let given = Held { defined: held.defined.clone(), ..Held::default() };
    let j = Jets::new(names, "", params, &given, 1);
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
    let none = Held::default();
    let j = Jets::new(names, var, params, &none, 0);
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
    let none = Held::default();
    let j = Jets::new(names, var, params, &none, 0);
    let gap = sub(j.term(&read(a)?)?, j.term(&read(b)?)?);
    match vanish::decide(&gap, &Default::default(), &[], params) {
        Zero::Always(_) => Some(true),
        Zero::Never(..) => Some(false),
        Zero::Unknown => None,
    }
}
