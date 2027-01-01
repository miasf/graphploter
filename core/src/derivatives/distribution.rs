//! 超関数の微分（文書 41 の CG2）: $\langle Du,\varphi\rangle=-\langle u,\varphi'\rangle$・$H'=\delta$・$\delta'$・跳びのある関数。
//!
//! 超関数は、**区間ごとの式**（局所可積分な関数）と、**点の重み** $c\,\delta^{(k)}(x-a)$ の和で持つ（[`Dist`]）。この形は 1 通りなので、
//! 等式は、左右を別々にこの形に直して、部分ごとに比べる。
//!
//! | 計算 | 規則 |
//! |---|---|
//! | 微分 | 区間ごとの式を微分し、跳びの大きさの $\delta$ を足す: $Du=\{u'\}+\sum(u(a+)-u(a-))\,\delta_a$ |
//! | なめらかな関数との積 | $g\,\delta^{(k)}_a=\sum_j(-1)^j\binom kjg^{(j)}(a)\,\delta^{(k-j)}_a$ |
//! | 試験関数との対 | $\langle\delta^{(k)}_a,\varphi\rangle=(-1)^k\varphi^{(k)}(a)$、関数の部分は積分 |
//!
//! $\ln|x-a|$ だけは、0 のそばで値に限りが無くても局所可積分なので、その微分も持つ: $(\ln|x-a|)'=\mathrm{p.v.}\frac1{x-a}$。
//! 等式に書いた $\frac1{x-a}$ は主値と読む
//!
//! 関数は、切れ目が 1 次式・分数の根で決まり、区間の中と端で値が有限のものだけ（$\frac1x$ のように局所可積分でないものは断る）

use std::collections::BTreeSet;

use super::calc::Calc;
use super::{answer, function, taken, Answer};
use crate::exact::term::{add, mul, sub, Term};
use crate::exact::values::real_sign;
use crate::exact::{ball, circle, num, poly, vanish};
use crate::functions::Func;
use crate::generic::Scan;
use crate::parser::{BinOp, Expr, Formula, Rel, Tok};
use crate::textbook::{Read, Sheet};

type R<T> = Result<T, String>;

/// 点の重み: 点・階数・係数
type Point = (Term, usize, Term);

#[derive(Clone, Debug)]
struct Dist {
    /// 切れ目（小さい順）と、その間の式（1 つ多い）
    cuts: Vec<Term>,
    pieces: Vec<Term>,
    points: Vec<Point>,
    /// $c\,(\ln|x-a|)^{(k)}$: 点・階数・係数（$k=1$ は主値 $\mathrm{p.v.}\frac1{x-a}$）
    logs: Vec<Point>,
}

/// 同じ点・同じ階数の項をまとめる
fn merged(points: Vec<Point>) -> Vec<Point> {
    let mut out: Vec<Point> = Vec::new();
    for (a, k, c) in points {
        match out.iter_mut().find(|p| p.1 == k && zero(&sub(p.0.clone(), a.clone()))) {
            Some(p) => p.2 = add(vec![p.2.clone(), c]),
            None => out.push((a, k, c)),
        }
    }
    out.retain(|p| !zero(&p.2));
    out.sort_by_key(|p| p.1);
    out
}

fn zero(t: &Term) -> bool {
    t.is_zero() || t.is_number() && ball::is_zero(t, &mut Vec::new()) == Some(true) || vanish::simple(t, &Default::default()).is_zero()
}

fn less(a: &Term, b: &Term) -> R<bool> {
    let d = sub(a.clone(), b.clone());
    if zero(&d) {
        return Ok(false);
    }
    real_sign(&d).map(|s| s < 0).ok_or_else(|| "切れ目の順が決まりません".into())
}

impl Dist {
    fn of(t: Term) -> Dist {
        Dist { cuts: Vec::new(), pieces: vec![t], points: Vec::new(), logs: Vec::new() }
    }

    fn delta(a: Term) -> Dist {
        Dist { points: vec![(a, 0, Term::one())], ..Dist::of(Term::zero()) }
    }

    /// 切れ目をそろえて、区間ごとに計算する
    fn zip(&self, o: &Dist, f: &dyn Fn(&Term, &Term) -> Term) -> R<Dist> {
        let mut cuts: Vec<Term> = Vec::new();
        for c in self.cuts.iter().chain(&o.cuts) {
            if !cuts.iter().any(|d| zero(&sub(c.clone(), d.clone()))) {
                let at = cuts.iter().map(|d| less(d, c)).collect::<R<Vec<_>>>()?.into_iter().filter(|b| *b).count();
                cuts.insert(at, c.clone());
            }
        }
        let piece = |d: &Dist, k: usize| -> R<Term> {
            // k 番目の区間の左端より小さいか等しい切れ目の数
            let Some(left) = k.checked_sub(1).map(|j| &cuts[j]) else { return Ok(d.pieces[0].clone()) };
            let mut n = 0;
            for c in &d.cuts {
                n += usize::from(!less(left, c)?);
            }
            Ok(d.pieces[n].clone())
        };
        let pieces = (0..=cuts.len()).map(|k| Ok(f(&piece(self, k)?, &piece(o, k)?))).collect::<R<Vec<_>>>()?;
        Ok(Dist { cuts, pieces, points: Vec::new(), logs: Vec::new() })
    }

    fn add(&self, o: &Dist) -> R<Dist> {
        let mut out = self.zip(o, &|a, b| add(vec![a.clone(), b.clone()]))?;
        out.points = self.points.iter().chain(&o.points).cloned().collect();
        out.logs = self.logs.iter().chain(&o.logs).cloned().collect();
        Ok(out.tidied())
    }

    fn scaled(&self, c: &Term) -> Dist {
        let by = |t: &Term| mul(vec![c.clone(), t.clone()]);
        let all = |v: &[Point]| v.iter().map(|(a, k, d)| (a.clone(), *k, by(d))).collect();
        Dist { cuts: self.cuts.clone(), pieces: self.pieces.iter().map(by).collect(), points: all(&self.points), logs: all(&self.logs) }
    }

    /// 同じ式の区間をつなぎ、同じ点の重みをまとめる
    fn tidied(mut self) -> Dist {
        let mut k = 0;
        while k < self.cuts.len() {
            if zero(&sub(self.pieces[k].clone(), self.pieces[k + 1].clone())) {
                self.cuts.remove(k);
                self.pieces.remove(k + 1);
            } else {
                k += 1;
            }
        }
        self.points = merged(self.points);
        self.logs = merged(self.logs);
        self.pieces = self.pieces.iter().map(|p| vanish::simple(p, &Default::default())).collect();
        self
    }

    /// 切れ目での値の跳び（右 − 左）
    fn jumps(&self, calc: &Calc) -> R<Vec<(Term, Term)>> {
        self.cuts.iter().enumerate().map(|(k, a)| {
            let at = |t: &Term| finite(calc, t, a);
            Ok((a.clone(), sub(at(&self.pieces[k + 1])?, at(&self.pieces[k])?)))
        }).collect()
    }

    fn derivative(&self, calc: &Calc) -> R<Dist> {
        let pieces = self.pieces.iter().map(|p| calc.diff(p, "x")).collect::<R<Vec<_>>>()?;
        let mut points: Vec<Point> = self.jumps(calc)?.into_iter().map(|(a, j)| (a, 0, j)).collect();
        points.extend(self.points.iter().map(|(a, k, c)| (a.clone(), k + 1, c.clone())));
        let logs = self.logs.iter().map(|(a, k, c)| (a.clone(), k + 1, c.clone())).collect();
        Ok(Dist { cuts: self.cuts.clone(), pieces, points, logs }.tidied())
    }

    /// なめらかな関数 `g` との積
    fn times(&self, g: &Dist, calc: &Calc) -> R<Dist> {
        let mut out = self.zip(g, &|a, b| mul(vec![a.clone(), b.clone()]))?;
        if !self.points.is_empty() && !g.points.is_empty() {
            return Err("超関数どうしの積（δ·δ など）は決まりません".into());
        }
        for (dist, g) in [(self, g), (g, self)] {
            for (a, k, c) in &dist.logs {
                if !g.points.is_empty() || !g.logs.is_empty() || !g.cuts.is_empty() {
                    return Err("ln|x|・1/x の主値と、切れ目のある関数や δ との積は、まだ計算できません".into());
                }
                let g = &g.pieces[0];
                if !crate::exact::solve::contains(g, "x") {
                    out.logs.push((a.clone(), *k, mul(vec![c.clone(), g.clone()])));
                    continue;
                }
                // g(x) p.v. 1/(x−a) = g(a) p.v. 1/(x−a) + (g(x)−g(a))/(x−a)
                let v = finite(calc, g, a)?;
                let gap = sub(Term::Sym("x".into()), a.clone());
                let rest = vanish::simple(&crate::exact::term::div(sub(g.clone(), v.clone()), gap), &Default::default());
                if *k != 1 || !entire(&rest) {
                    return Err("ln|x| と 1/x の主値に掛けられるのは、数と（主値には）多項式だけです".into());
                }
                out.logs.push((a.clone(), 1, mul(vec![c.clone(), v])));
                out.pieces.iter_mut().for_each(|p| *p = add(vec![p.clone(), mul(vec![c.clone(), rest.clone()])]));
            }
        }
        for (dist, g) in [(self, g), (g, self)] {
            for (a, k, c) in &dist.points {
                if g.cuts.iter().any(|b| zero(&sub(b.clone(), a.clone()))) {
                    return Err("切れ目・折れ目のある点での δ との積（H·δ など）は決まりません".into());
                }
                let mut at = 0;
                for b in &g.cuts {
                    at += usize::from(less(b, a)?);
                }
                let mut d = g.pieces[at].clone();
                let mut binom = 1i64;
                for j in 0..=*k {
                    let v = finite(calc, &d, a)?;
                    let s = if j % 2 == 0 { binom } else { -binom };
                    out.points.push((a.clone(), k - j, mul(vec![Term::int(s), c.clone(), v])));
                    d = calc.diff(&d, "x")?;
                    binom = binom * (*k as i64 - j as i64) / (j as i64 + 1);
                }
            }
        }
        Ok(out.tidied())
    }
}

/// 端での値（片側の極限）。有限でなければ Err
fn finite(calc: &Calc, t: &Term, a: &Term) -> R<Term> {
    let v = calc.put(t, "x", a).map_err(|_| "切れ目で値が有限でない関数（1/x など、局所可積分か分からないもの）は、超関数としてはまだ計算できません".to_string())?;
    if v.is_number() && ball::eval(&v, 80).is_err() {
        return Err("切れ目での値が決まりません".into());
    }
    Ok(v)
}

/// 式を超関数に読む所
struct Reader<'a> {
    sheet: &'a Sheet<'a>,
    calc: &'a Calc<'a>,
    /// 決めた関数の $f'$ を、跳びの δ の無いふつうの導関数と読む（$\langle Df,\varphi\rangle=\int f'\varphi$ の右辺）
    classical: std::cell::Cell<bool>,
    /// $\frac1x$ を主値と読んだ
    principal: std::cell::Cell<bool>,
    /// 決めた関数の中を読んでいる（$\frac1x$ を主値と読まない）
    named: std::cell::Cell<bool>,
}

/// x の 1 次式の、傾きと根
fn line_root(t: &Term) -> Option<(Term, Term)> {
    let k = vanish::simple(&crate::exact::diff::diff(t, "x").ok()?, &Default::default());
    if !k.is_number() || zero(&k) {
        return None;
    }
    let at = crate::exact::diff::subst(t, "x", &Term::zero());
    let a = vanish::simple(&crate::exact::term::neg(crate::exact::term::div(at, k.clone())), &Default::default());
    a.is_number().then_some((k, a))
}

/// x の 1 次式・分数の根の多項式の、根
fn roots(t: &Term) -> R<Vec<Term>> {
    let p = poly::to_poly(&crate::exact::commands::expand(t), "x").ok_or("切れ目を求められない式です（|x − 1| のような、多項式の中身で書いてください）")?;
    if p.deg() < 1 {
        return Ok(Vec::new());
    }
    let found = poly::rational_roots(&p, &crate::exact::Budget::new(200_000)).map_err(|_| "計算が大きすぎます")?;
    let all = crate::exact::roots::real_roots_f64(&p, &crate::exact::Budget::new(200_000)).map_err(|_| "計算が大きすぎます")?;
    if all.len() != found.len() {
        return Err("切れ目が分数でない関数は、まだ計算できません".into());
    }
    Ok(found.into_iter().map(Term::Num).collect())
}

impl Reader<'_> {
    fn heaviside(&self, name: &str) -> bool {
        name == "H" && !taken(self.sheet, "H") && !self.sheet.params.contains_key("H")
    }

    fn dirac(&self, name: &str) -> bool {
        name == "delta" && !taken(self.sheet, "delta") && !self.sheet.params.contains_key("delta")
    }

    /// 切れ目の候補になる式を集める
    fn switches(&self, e: &Expr, out: &mut Vec<Expr>) {
        let list = std::cell::RefCell::new(Vec::new());
        e.rewrite(&|e| {
            let mut out = list.borrow_mut();
            match e {
                Expr::Call(Func::Abs | Func::Sign | Func::Heaviside, a) => out.push(a[0].clone()),
                Expr::Call(Func::Max | Func::Min, a) => {
                    for (i, p) in a.iter().enumerate() {
                        out.extend(a[i + 1..].iter().map(|q| Expr::Bin(BinOp::Sub, Box::new(p.clone()), Box::new(q.clone()))));
                    }
                }
                Expr::Op { op, args } if op.starts_with("rel:") => out.extend(args.windows(2).map(|w| Expr::Bin(BinOp::Sub, Box::new(w[0].clone()), Box::new(w[1].clone())))),
                Expr::Cond(f) => {
                    f.rewrite_exprs(&|_| None);
                    pairs(f, &mut out);
                }
                _ => {}
            }
            None
        });
        out.extend(list.into_inner());
    }

    /// 決めた関数を開き、H(x) を段の関数にした式
    fn opened(&self, e: &Expr, depth: usize) -> R<Expr> {
        if depth > 12 {
            return Err("関数の呼び出しの入れ子が深すぎます".into());
        }
        let failed = std::cell::RefCell::new(None);
        let out = e.rewrite(&|e| match e {
            Expr::Apply { name, primes: 0, args } if self.heaviside(name) && args.len() == 1 => Some(Expr::Call(Func::Heaviside, args.clone())),
            Expr::Var(n) if self.heaviside(n) => Some(Expr::Call(Func::Heaviside, vec![Expr::Var("x".into())])),
            Expr::Apply { name, primes: 0, args } => {
                let (letters, body) = function(self.sheet, name)?;
                if self.sheet.returns(name) {
                    *failed.borrow_mut() = Some(format!("{name} の定義が {name} 自身を使っています"));
                    return None;
                }
                let body = crate::parser::parse_with(&body, &crate::expand::names()).ok()?;
                let body = body.substitute(&|v| letters.iter().position(|l| l == v).and_then(|k| args.get(k).cloned()));
                match self.opened(&body, depth + 1) {
                    Ok(e) => Some(e),
                    Err(w) => {
                        *failed.borrow_mut() = Some(w);
                        None
                    }
                }
            }
            _ => None,
        });
        failed.into_inner().map_or(Ok(out), Err)
    }

    /// 関数の式を、区間ごとの式に
    fn regular(&self, e: &Expr) -> R<Dist> {
        let e = self.opened(e, 0)?;
        let mut switches = Vec::new();
        self.switches(&e, &mut switches);
        let mut cuts: Vec<Term> = Vec::new();
        for s in &switches {
            for r in roots(&self.calc.term(s, &[])?)? {
                if !cuts.contains(&r) {
                    let at = cuts.iter().map(|d| less(d, &r)).collect::<R<Vec<_>>>()?.into_iter().filter(|b| *b).count();
                    cuts.insert(at, r);
                }
            }
        }
        let half = Term::rat(1, 2);
        let middle = |k: usize| match (k.checked_sub(1).and_then(|j| cuts.get(j)), cuts.get(k)) {
            (None, None) => Term::zero(),
            (None, Some(b)) => sub(b.clone(), Term::one()),
            (Some(a), None) => add(vec![a.clone(), Term::one()]),
            (Some(a), Some(b)) => mul(vec![half.clone(), add(vec![a.clone(), b.clone()])]),
        };
        let pieces = (0..=cuts.len()).map(|k| self.calc.term(&self.chosen(&e, &middle(k))?, &[])).collect::<R<Vec<_>>>()?;
        // 局所可積分か: 式の中の分母が 0 になる点・根号の外れる点が無い
        for p in &pieces {
            if !entire(p) {
                return Err("値が限りなく大きくなるかもしれない関数は、超関数としてはまだ計算できません（多項式・三角関数・指数関数・|x|・段で書いてください）".into());
            }
        }
        Ok(Dist { cuts, pieces, points: Vec::new(), logs: Vec::new() }.tidied())
    }

    /// 点 `at` のある区間で、絶対値・段・場合分けを選んだ式
    fn chosen(&self, e: &Expr, at: &Term) -> R<Expr> {
        let failed = std::cell::RefCell::new(None);
        let sign = |e: &Expr| -> Option<i32> {
            let v = self.calc.term(e, &[("x".into(), at.clone())]).ok()?;
            if zero(&v) { Some(0) } else { real_sign(&v) }
        };
        let fail = || {
            *failed.borrow_mut() = Some("場合が決まりません".to_string());
            Some(Expr::Num(0.0))
        };
        let out = e.rewrite(&|e| {
            let go = |e: &Expr| self.chosen(e, at).ok();
            match e {
                Expr::Call(f @ (Func::Abs | Func::Sign | Func::Heaviside), a) => {
                    let Some(s) = sign(&a[0]) else { return fail() };
                    let inner = go(&a[0])?;
                    Some(match f {
                        Func::Abs if s < 0 => Expr::Neg(Box::new(inner)),
                        Func::Abs => inner,
                        Func::Sign => Expr::Num(f64::from(s)),
                        _ => Expr::Num(if s > 0 { 1.0 } else { 0.0 }),
                    })
                }
                Expr::Call(f @ (Func::Max | Func::Min), a) => {
                    let mut best = a.first()?.clone();
                    for q in &a[1..] {
                        let Some(s) = sign(&Expr::Bin(BinOp::Sub, Box::new(best.clone()), Box::new(q.clone()))) else { return fail() };
                        if (s < 0) == (*f == Func::Max) && s != 0 {
                            best = q.clone();
                        }
                    }
                    go(&best)
                }
                Expr::Op { op, args } if op == "cases" => {
                    for case in args {
                        let Expr::Op { args, .. } = case else { return fail() };
                        let holds = args[1..].iter().map(|c| condition(c, &sign)).collect::<Option<Vec<bool>>>();
                        let Some(holds) = holds else { return fail() };
                        if holds.iter().all(|h| *h) {
                            return go(&args[0]);
                        }
                    }
                    fail()
                }
                _ => None,
            }
        });
        failed.into_inner().map_or(Ok(out), Err)
    }

    /// 超関数の式
    fn dist(&self, e: &Expr) -> R<Dist> {
        let shifted = |a: &Expr| -> R<Term> {
            // δ(x − a)
            let t = self.calc.term(a, &[])?;
            let c = sub(Term::Sym("x".into()), t);
            let c = vanish::simple(&c, &Default::default());
            // 中心は文字でもよい（切れ目との順が要る所は、less が決まらないと断る）
            if !circle::uses(&c, "x") { Ok(c) } else { Err("δ の中は x − a の形で書いてください".into()) }
        };
        let raise = |d: Dist, k: u8| (0..k).try_fold(d, |d, _| d.derivative(self.calc));
        match e {
            Expr::Var(n) if self.dirac(n) => Ok(Dist::delta(Term::zero())),
            Expr::Prime { name, order } if self.dirac(name) => raise(Dist::delta(Term::zero()), *order),
            Expr::Index { name, index } if self.dirac(name) => Ok(Dist::delta(self.calc.term(index, &[])?)),
            Expr::Apply { name, primes, args } if self.dirac(name) && args.len() == 1 => raise(Dist::delta(shifted(&args[0])?), *primes),
            Expr::Apply { name, primes, args } if *primes > 0 && args.len() == 1 => {
                let e = Expr::Apply { name: name.clone(), primes: 0, args: args.clone() };
                let inner = self.regular(&e).or_else(|w| self.logarithmic(&e).unwrap_or(Err(w)))?;
                let mut d = raise(inner, *primes)?;
                if self.classical.get() && !self.heaviside(name) {
                    d.points.clear();
                }
                Ok(d)
            }
            Expr::Prime { name, order } => raise(self.function(name)?, *order),
            Expr::Op { op, args } if op == DERIVATIVE => self.dist(&args[0])?.derivative(self.calc),
            Expr::Var(n) if self.heaviside(n) || function(self.sheet, n).is_some() => self.function(n),
            Expr::Neg(a) => Ok(self.dist(a)?.scaled(&Term::int(-1))),
            Expr::Bin(BinOp::Add, a, b) => self.dist(a)?.add(&self.dist(b)?),
            Expr::Bin(BinOp::Sub, a, b) => self.dist(a)?.add(&self.dist(b)?.scaled(&Term::int(-1))),
            Expr::Bin(BinOp::Mul, a, b) => self.dist(a)?.times(&self.dist(b)?, self.calc),
            Expr::Bin(BinOp::Div, top, b) => {
                let t = self.calc.term(b, &[])?;
                if let Some((k, a)) = line_root(&t).filter(|_| !self.named.get()) {
                    self.principal.set(true);
                    let pole = Dist { logs: vec![(a, 1, crate::exact::term::pow(k, Term::int(-1)))], ..Dist::of(Term::zero()) };
                    return self.dist(top)?.times(&pole, self.calc);
                }
                if !t.is_number() || zero(&t) {
                    return Err("超関数は、0 でない数で割れます".into());
                }
                Ok(self.dist(top)?.scaled(&crate::exact::term::pow(t, Term::int(-1))))
            }
            // ln|kx + c|
            Expr::Call(Func::Ln, v) => {
                if let [Expr::Call(Func::Abs, u)] = v.as_slice() {
                    if let Some((k, a)) = line_root(&self.calc.term(&u[0], &[])?) {
                        let size = crate::exact::term::call(Func::Ln, vec![crate::exact::term::call(Func::Abs, vec![k])]);
                        return Ok(Dist { logs: vec![(a, 0, Term::one())], ..Dist::of(size) });
                    }
                }
                self.regular(e)
            }
            _ => self.regular(e),
        }
    }

    /// $\ln|x|$ を含む決めた関数を開いて読む（ほかの形なら None）
    fn logarithmic(&self, e: &Expr) -> Option<R<Dist>> {
        let body = self.opened(e, 0).ok()?;
        let found = std::cell::Cell::new(false);
        body.rewrite(&|e| {
            found.set(found.get() || matches!(e, Expr::Call(Func::Ln, _)));
            None
        });
        if !found.get() {
            return None;
        }
        self.named.set(true);
        let d = self.dist(&body);
        self.named.set(false);
        Some(d)
    }

    fn function(&self, name: &str) -> R<Dist> {
        if self.heaviside(name) {
            return Ok(Dist { cuts: vec![Term::zero()], pieces: vec![Term::zero(), Term::one()], points: Vec::new(), logs: Vec::new() });
        }
        let e = Expr::Apply { name: name.into(), primes: 0, args: vec![Expr::Var("x".into())] };
        self.regular(&e).or_else(|w| self.logarithmic(&e).unwrap_or(Err(w)))
    }

    /// 試験関数との対 $\langle T,\varphi\rangle$
    /// （$n$ 階の導関数とは $\langle T,\varphi^{(n)}\rangle$）
    fn paired_with(&self, d: &Dist, phi: &str, n: usize) -> R<Term> {
        let mut out = Vec::new();
        for (a, k, c) in &d.points {
            let e = Expr::Apply { name: phi.into(), primes: (*k + n) as u8, args: vec![Expr::Var("#a".into())] };
            let v = self.calc.term(&e, &[("#a".into(), a.clone())])?;
            out.push(mul(vec![Term::int(if k % 2 == 0 { 1 } else { -1 }), c.clone(), v]));
        }
        let test = self.calc.term(&Expr::Apply { name: phi.into(), primes: n as u8, args: vec![Expr::Var("x".into())] }, &[])?;
        for (k, p) in d.pieces.iter().enumerate() {
            if p.is_zero() {
                continue;
            }
            let ends = (k.checked_sub(1).map(|j| d.cuts[j].clone()), d.cuts.get(k).cloned());
            let f = mul(vec![p.clone(), test.clone()]);
            out.push(self.calc.over(&f, "x", ends.0, ends.1)?);
        }
        Ok(add(out))
    }

    /// 対の値を、積分を書いた計算エンジンの文に
    fn paired_text(&self, d: &Dist, phi: &str, n: usize) -> R<String> {
        let write = |t: &Term| self.calc.engine(&self.calc.neat(t)).ok_or_else(|| "値を式で書けません".to_string());
        let mut out = Vec::new();
        for (a, k, c) in &d.points {
            let e = Expr::Apply { name: phi.into(), primes: (*k + n) as u8, args: vec![Expr::Var("#a".into())] };
            let v = self.calc.term(&e, &[("#a".into(), a.clone())])?;
            out.push(format!("({})", write(&mul(vec![Term::int(if k % 2 == 0 { 1 } else { -1 }), c.clone(), v]))?));
        }
        let test = self.calc.term(&Expr::Apply { name: phi.into(), primes: n as u8, args: vec![Expr::Var("x".into())] }, &[])?;
        for (k, p) in d.pieces.iter().enumerate().filter(|p| !p.1.is_zero()) {
            let (lo, hi) = (k.checked_sub(1).map(|j| write(&d.cuts[j])), d.cuts.get(k).map(write));
            let body = write(&mul(vec![p.clone(), test.clone()]))?;
            out.push(format!("(@int(x,{},{})({body}))", lo.transpose()?.unwrap_or_else(|| "-∞".into()), hi.transpose()?.unwrap_or_else(|| "∞".into())));
        }
        Ok(if out.is_empty() { "0".into() } else { out.join("+") })
    }

    /// 主値の入った対の値の文: `v` は残りの部分の値。$\langle(\ln|x-a|)^{(k)},\varphi\rangle=(-1)^{k-1}\,\mathrm{p.v.}\!\int\frac{\varphi^{(k-1)}}{x-a}dx$
    fn principal_text(&self, v: &Term, logs: &[Point], phi: &str) -> Option<String> {
        let mut out = format!("({}", self.calc.engine(v)?);
        for (a, k, c) in logs {
            let (a, c) = (self.calc.engine(a)?, self.calc.engine(c)?);
            out.push_str(&match k {
                0 => format!("+({c})*@int(x,-∞,∞)(ln abs(x-({a}))*{phi}(x))"),
                k => format!("{}({c})*@pvint(x,-∞,∞)((({phi}{}(x))/(x-({a}))))", if k % 2 == 1 { "+" } else { "-" }, "'".repeat(k - 1)),
            });
        }
        Some(out + ")")
    }

    /// 地の文「{式} + 2δ(x)」と LaTeX
    fn shown(&self, d: &Dist) -> (String, String) {
        let mut parts: Vec<(String, String)> = Vec::new();
        if d.cuts.is_empty() {
            if !d.pieces[0].is_zero() {
                let l = self.calc.latex(&d.pieces[0]);
                parts.push((super::show::words(&l).unwrap_or_else(|| "…".into()), l));
            }
        } else if d.pieces.iter().any(|p| !p.is_zero()) {
            let mut words = Vec::new();
            let mut tex = Vec::new();
            for (k, p) in d.pieces.iter().enumerate() {
                let l = self.calc.latex(p);
                let end = |t: &Term| (super::show::term_text(t).unwrap_or_default(), self.calc.latex(t));
                let (w, t) = match (k.checked_sub(1).map(|j| end(&d.cuts[j])), d.cuts.get(k).map(end)) {
                    (None, Some(b)) => (format!("x < {}", b.0), format!("x<{}", b.1)),
                    (Some(a), None) => (format!("x > {}", a.0), format!("x>{}", a.1)),
                    (Some(a), Some(b)) => (format!("{} < x < {}", a.0, b.0), format!("{}<x<{}", a.1, b.1)),
                    (None, None) => (String::new(), String::new()),
                };
                words.push(format!("{}（{w}）", super::show::words(&l).unwrap_or_else(|| "…".into())));
                tex.push(format!("{l}&({t})"));
            }
            parts.push((words.join("・"), format!("\\begin{{cases}}{}\\end{{cases}}", tex.join("\\\\"))));
        }
        for (a, k, c) in &d.points {
            let by = |s: String| if s == "1" { String::new() } else if s == "-1" || s == "−1" { s.replace('1', "") } else if s.contains(['+', '−']) && !s.starts_with(['-', '−']) { format!("({s})") } else { s };
            let (cw, cl) = (by(super::show::term_text(c).unwrap_or_else(|| "…".into())), by(self.calc.latex(c)));
            let mark = "′".repeat(*k);
            let (pw, pl) = if zero(a) { ("(x)".to_string(), r"\left(x\right)".to_string()) } else {
                let m = sub(Term::Sym("x".into()), a.clone());
                (format!("({})", super::show::term_text(&m).unwrap_or_else(|| "x − a".into())), format!("\\left({}\\right)", self.calc.latex(&m)))
            };
            parts.push((format!("{cw}δ{mark}{pw}"), format!("{cl}\\delta{}{pl}", "'".repeat(*k))));
        }
        for (a, k, c) in &d.logs {
            let m = sub(Term::Sym("x".into()), a.clone());
            let (mw, ml) = (super::show::term_text(&m).unwrap_or_else(|| "x − a".into()), self.calc.latex(&m));
            let bw = if zero(a) { mw.clone() } else { format!("({mw})") };
            // k = 2 は −f.p. 1/(x−a)²（有限部分）
            let c = if *k == 2 { crate::exact::term::neg(c.clone()) } else { c.clone() };
            let by = |s: String, times: &str| if s == "1" { String::new() } else if s == "-1" || s == "−1" { s.replace('1', "") } else { format!("({s}){times}") };
            let (cw, cl) = (by(super::show::term_text(&c).unwrap_or_else(|| "…".into()), " "), by(self.calc.latex(&c), ""));
            parts.push(match k {
                0 => (format!("{cw}ln|{mw}|"), format!("{cl}\\ln\\left|{ml}\\right|")),
                1 => (format!("{cw}p.v. 1/{bw}"), format!("{cl}\\mathrm{{p.v.}}\\frac{{1}}{{{ml}}}")),
                2 => (format!("{cw}f.p. 1/{bw}²"), format!("{cl}\\mathrm{{f.p.}}\\frac{{1}}{{\\left({ml}\\right)^{{2}}}}")),
                _ => (format!("{cw}(ln|{mw}|){}", "′".repeat(*k)), format!("{cl}\\left(\\ln\\left|{ml}\\right|\\right)^{{({k})}}")),
            });
        }
        if parts.is_empty() {
            return ("0".into(), "0".into());
        }
        let join = |v: Vec<String>, plus: &str| v.into_iter().reduce(|a, b| if b.starts_with(['-', '−']) { format!("{a}{b}") } else { format!("{a}{plus}{b}") }).unwrap_or_default();
        (join(parts.iter().map(|p| p.0.clone()).collect(), " + "), join(parts.iter().map(|p| p.1.clone()).collect(), "+"))
    }
}

/// 条件の両辺の差
fn pairs(f: &Formula, out: &mut Vec<Expr>) {
    let gap = |a: &Expr, b: &Expr| Expr::Bin(BinOp::Sub, Box::new(a.clone()), Box::new(b.clone()));
    match f {
        Formula::Chain(c) => out.extend(c.exprs.windows(2).map(|w| gap(&w[0], &w[1]))),
        Formula::Ne(a, b) => out.push(gap(a, b)),
        Formula::Not(a) => pairs(a, out),
        Formula::And(v) | Formula::Or(v) => v.iter().for_each(|g| pairs(g, out)),
        _ => {}
    }
}

/// 場合分けの条件が、点で成り立つか（`sign` は、その点での符号）
fn condition(c: &Expr, sign: &dyn Fn(&Expr) -> Option<i32>) -> Option<bool> {
    let gap = |a: &Expr, b: &Expr| Expr::Bin(BinOp::Sub, Box::new(a.clone()), Box::new(b.clone()));
    let chain = |v: &[Expr], rels: &[char]| -> Option<bool> {
        let mut all = true;
        for (w, r) in v.windows(2).zip(rels) {
            let s = sign(&gap(&w[0], &w[1]))?;
            all &= match r {
                '<' => s < 0,
                '≤' => s <= 0,
                '>' => s > 0,
                '≥' => s >= 0,
                '=' => s == 0,
                _ => return None,
            };
        }
        Some(all)
    };
    match c {
        Expr::Op { op, args } => chain(args, &op.strip_prefix("rel:")?.chars().collect::<Vec<_>>()),
        Expr::Cond(f) => match &**f {
            Formula::True => Some(true),
            Formula::Chain(c) => chain(&c.exprs, &c.rels.iter().map(|r| match r {
                Rel::Eq => '=',
                Rel::Lt => '<',
                Rel::Le => '≤',
                Rel::Gt => '>',
                Rel::Ge => '≥',
            }).collect::<Vec<_>>()),
            Formula::Ne(a, b) => sign(&gap(a, b)).map(|s| s != 0),
            Formula::Not(a) => condition(&Expr::Cond(a.clone()), sign).map(|b| !b),
            Formula::And(v) => v.iter().map(|g| condition(&Expr::Cond(Box::new(g.clone())), sign)).collect::<Option<Vec<_>>>().map(|v| v.iter().all(|b| *b)),
            Formula::Or(v) => v.iter().map(|g| condition(&Expr::Cond(Box::new(g.clone())), sign)).collect::<Option<Vec<_>>>().map(|v| v.iter().any(|b| *b)),
            _ => None,
        },
        _ => None,
    }
}

/// どこでも有限で、何回でも微分できる式（多項式・sin・cos・指数関数とその和・積・合成）
pub(super) fn entire(t: &Term) -> bool {
    use crate::exact::term::Atom;
    match t {
        Term::Num(_) | Term::Atom(_) | Term::Sym(_) => true,
        Term::Add(v) | Term::Mul(v) => v.iter().all(entire),
        Term::Pow(b, e) => {
            t.is_number() && !t.has_division_by_zero()
                || entire(b) && e.as_rat().and_then(num::as_int).is_some_and(|k| k >= num::Int::ZERO)
                || matches!(**b, Term::Atom(Atom::E)) && entire(e)
                // 文字の無い底（スライダーの 1/a など）
                || !crate::exact::solve::contains(t, "x")
        }
        Term::Fn(f, v) => t.is_number() || matches!(f, Func::Sin | Func::Cos | Func::Exp | Func::Sinh | Func::Cosh | Func::Tanh | Func::Atan) && v.iter().all(entire),
        _ => false,
    }
}

/// 括弧の式の微分 `D(x|x|)` の節（文の上では、超関数の行に出てこない `@norm(…)` で書いて読ませる）
const DERIVATIVE: &str = "norm";

/// 文の上の `D` を ′ に直す: `D{delta}` → `{delta}'`・`DH` → `H'(x)`・`D^(2)f` → `f''(x)`・`D(x|x|)` → `@norm(x|x|)`
fn primed(line: &str, known: &dyn Fn(&str) -> bool) -> Option<String> {
    let s = Scan::new(line)?;
    let (mut out, mut from, mut k) = (String::new(), 0, 0);
    while k < s.len_tokens() {
        if !matches!(s.tok(k), Some(Tok::Var(d)) if d == "D") {
            k += 1;
            continue;
        }
        let (n, j) = match (s.tok(k + 1), s.tok(k + 2), s.tok(k + 3), s.tok(k + 4)) {
            (Some(Tok::Caret), Some(Tok::LParen), Some(Tok::Num(n)), Some(Tok::RParen)) if n.fract() == 0.0 => (*n as usize, k + 5),
            // D^{1.4}f は分数階の微分（文書 41 の CG4）
            (Some(Tok::Caret), ..) => return None,
            _ => (1, k + 1),
        };
        // D(x|x|)・D|x| のような式は、括弧ごと印に
        let called = matches!(s.tok(j), Some(Tok::Func(_))) && s.tok(j + 1) == Some(&Tok::LParen);
        if (called || s.tok(j) == Some(&Tok::LParen)) && n <= 6 {
            let end = s.close(if called { j + 1 } else { j })?;
            out.push_str(&s.chars(from, s.start(k)));
            let mut inner = s.chars(s.start(j), s.end(end));
            for _ in 0..n {
                inner = format!("@norm({inner})");
            }
            out.push_str(&inner);
            from = s.end(end);
            k = end + 1;
            continue;
        }
        let Some(Tok::Var(f)) = s.tok(j) else { return None };
        if !known(f) || !(1..=6).contains(&n) || s.tok(j + 1) == Some(&Tok::Sub) && f != "delta" {
            return None;
        }
        let name = crate::views::written(f);
        out.push_str(&s.chars(from, s.start(k)));
        let next = s.after_primes(j);
        let had = next - j - 1;
        // δ_a の微分
        if s.tok(j + 1) == Some(&Tok::Sub) {
            let end = s.close(j + 2)?;
            let a = s.chars(s.end(j + 2), s.start(end));
            out.push_str(&format!("{name}{}(x-({a}))", "'".repeat(n)));
            from = s.end(end);
            k = end + 1;
            continue;
        }
        out.push_str(&format!("{name}{}", "'".repeat(n + had)));
        if s.tok(next) != Some(&Tok::LParen) {
            out.push_str("(x)");
        }
        from = s.end(next - 1);
        k = next;
    }
    out.push_str(&s.chars(from, s.len()));
    Some(out)
}

/// 括弧の無い f・f'・{delta}' を、f(x) の形に
fn applied(line: &str, names: &BTreeSet<String>) -> Option<String> {
    let s = Scan::new(line)?;
    let (mut out, mut from) = (String::new(), 0);
    for k in 0..s.len_tokens() {
        let Some(Tok::Var(f)) = s.tok(k) else { continue };
        if !names.contains(f) {
            continue;
        }
        let next = s.after_primes(k);
        if matches!(s.tok(next), Some(Tok::LParen)) || s.tok(k + 1) == Some(&Tok::Sub) {
            continue;
        }
        out.push_str(&s.chars(from, s.end(next - 1)));
        out.push_str("(x)");
        from = s.end(next - 1);
    }
    out.push_str(&s.chars(from, s.len()));
    Some(out)
}

/// $\delta_1$（字句では 1 つの名前 `delta1`）を `{delta}(x-1)` に
///
/// `sloped` は、$\frac d{dx}$ のある行でも直すか（[`slopes`] が読む形か見るとき。$u_t=u_{xx}+\delta(x)$ は、直さずに時間発展の行として渡す）。
/// 段の関数 `heaviside` と δ(x) の `dirac`（$\operatorname H'(x)=\delta(x)$ はこの名前で届く）も、H と {delta} に
fn numbered(line: &str, sloped: bool) -> String {
    let steps = (line.contains("heaviside") || line.contains("dirac")) && (line.contains('D') || line.contains('\'') || sloped || line.contains("@dot("));
    let Some(s) = Scan::new(line).filter(|_| line.contains("{delta}_") || steps) else { return line.into() };
    let (mut out, mut from) = (String::new(), 0);
    for k in 0..s.len_tokens() {
        if s.start(k) < from {
            continue;
        }
        // sgn'(x) は D(sgn(x))
        if let Some(Tok::Func(Func::Sign)) = s.tok(k).filter(|_| steps) {
            let next = s.after_primes(k);
            if let Some(e) = s.close(next).filter(|_| next > k + 1 && s.tok(next) == Some(&Tok::LParen)) {
                out.push_str(&s.chars(from, s.start(k)));
                out.push_str(&format!(" D^({})(sign{})", next - k - 1, s.chars(s.start(next), s.end(e))));
                from = s.end(e);
            }
            continue;
        }
        if let Some(Tok::Func(f @ (Func::Heaviside | Func::Dirac))) = s.tok(k).filter(|_| steps) {
            out.push_str(&s.chars(from, s.start(k)));
            out.push_str(if *f == Func::Heaviside { " H" } else { " {delta}" });
            from = s.end(k);
            continue;
        }
        let Some(Tok::Var(v)) = s.tok(k) else { continue };
        // 点の重み δ_a は δ(x-a)
        if v == "delta" && s.tok(k + 1) == Some(&Tok::Sub) {
            let Some(e) = s.close(k + 2) else { continue };
            let next = s.after_primes(e);
            out.push_str(&s.chars(from, s.start(k)));
            out.push_str(&format!("{{delta}}{}(x-({}))", "'".repeat(next - e - 1), s.chars(s.start(k + 3), s.start(e))));
            from = s.end(next - 1);
            continue;
        }
        let Some(n) = v.strip_prefix("delta").filter(|n| !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit())) else { continue };
        let next = s.after_primes(k);
        out.push_str(&s.chars(from, s.start(k)));
        out.push_str(&format!("{{delta}}{}(x-({n}))", "'".repeat(next - k - 1)));
        from = s.end(next - 1);
    }
    out.push_str(&s.chars(from, s.len()));
    out
}

/// 括弧でくくった式の導関数 $(|x|)''$・$(\cos x\,H)'$ を `D^(2)(…)`・`D(…)` に。δ の無い行は、段の関数 H と x のある括弧だけ
/// （跳びの無い式の導関数は、ふつうの微分のまま）。1 つも無ければ None
fn grouped(line: &str, delta: bool) -> Option<String> {
    let s = Scan::new(line)?;
    let (mut out, mut from) = (String::new(), 0);
    for k in 0..s.len_tokens() {
        if s.tok(k) != Some(&Tok::LParen) || s.start(k) < from {
            continue;
        }
        // f(x)'・sin(x)' は括弧の式ではない
        if k > 0 && !matches!(s.tok(k - 1), Some(Tok::Plus | Tok::Minus | Tok::Star | Tok::Num(_) | Tok::LParen | Tok::Rel(_))) {
            continue;
        }
        let Some(end) = s.close(k) else { continue };
        let next = s.after_primes(end);
        let n = next - end - 1;
        let has = |v: &str| (k + 1..end).any(|j| matches!(s.tok(j), Some(Tok::Var(w)) if w == v));
        if !(1..=6).contains(&n) || !(delta || has("H") && has("x")) {
            continue;
        }
        out.push_str(&s.chars(from, s.start(k)));
        out.push_str(&if n == 1 { " D".to_string() } else { format!(" D^({n})") });
        out.push_str(&s.chars(s.start(k), s.end(end)));
        from = s.end(next - 1);
    }
    (from > 0).then(|| {
        out.push_str(&s.chars(from, s.len()));
        out
    })
}

/// δ のある等式の中の $\frac d{dx}H(x-2)$・$\frac{d^2}{dx^2}|x|$ を `D(…)` に。文字が $t$ だけの行は、$x$ に替えて。
/// 決めていない関数 $u$ の入った行（$u_t=u_{xx}+\delta$ などの方程式）は、そのまま
fn slopes(line: &str, sheet: &Sheet) -> Option<String> {
    if !line.contains("@diff(") || !line.contains('=') || !line.contains("{delta}") || line.contains("@int") {
        return None;
    }
    let s = Scan::new(line)?;
    let known = |n: &String| n == "H" || n == "delta" || n == "D" || taken(sheet, n);
    let free: Vec<String> = s.names().into_iter().filter(|n| !known(n)).collect();
    let [v] = free.as_slice() else { return None };
    let (mut out, mut from) = (String::new(), 0);
    let mut ends: Vec<usize> = Vec::new();
    let x = |k: usize| matches!(s.tok(k), Some(Tok::Var(n)) if n == v);
    for k in 0..s.len_tokens() {
        while let Some(at) = ends.iter().position(|e| *e == k) {
            ends.remove(at);
            out.push_str(&s.chars(from, s.end(k - 1)));
            from = s.end(k - 1);
            out.push(')');
        }
        if s.start(k) < from {
            continue;
        }
        if matches!(s.tok(k), Some(Tok::Op(o)) if o == "diff") {
            let e = s.close(k + 1).filter(|_| x(k + 2))?;
            let n = match s.arguments(k + 1, e).as_slice() {
                [_] => 1,
                [_, n] => n.trim().parse::<usize>().ok().filter(|n| (1..=6).contains(n))?,
                _ => return None,
            };
            out.push_str(&s.chars(from, s.start(k)));
            out.push_str(&if n == 1 { " D(".to_string() } else { format!(" D^({n})(") });
            from = s.end(e);
            ends.push(super::ratio::body_end(&s, e + 1));
        } else if x(k) && v != "x" {
            out.push_str(&s.chars(from, s.start(k)));
            out.push('x');
            from = s.end(k);
        }
    }
    out.push_str(&s.chars(from, s.len()));
    out.push_str(&")".repeat(ends.len()));
    Some(out)
}

/// 対の中の δ の書き方をそろえる: $\langle\delta_a,\varphi\rangle$ の `@pointmass(a)` は `{delta}_(a)` に、中身が 1 次式でない
/// $\langle\delta(x^2-1),\varphi\rangle$ は、決めた関数 φ なら積分 $\int\delta(x^2-1)\varphi(x)\,dx$ に
fn paired(line: &str, sheet: &Sheet) -> Option<String> {
    if !line.contains("@dot(") || !line.contains("dirac") && !line.contains("@pointmass(") {
        return None;
    }
    let s = Scan::new(line)?;
    let is = |k: usize, name: &str| matches!(s.tok(k), Some(Tok::Op(o)) if o == name);
    let (mut out, mut from) = (String::new(), 0);
    for k in 0..s.len_tokens() {
        if s.start(k) < from {
            continue;
        }
        if is(k, "dot") && s.tok(k + 2) == Some(&Tok::Func(Func::Dirac)) {
            let (Some(end), Some(close)) = (s.close(k + 1), s.close(k + 3)) else { continue };
            let args = s.arguments(k + 1, end);
            let inner = s.chars(s.start(k + 4), s.start(close));
            let linear = crate::parser::parse(&inner).ok().and_then(|e| crate::expand::isolated(|| crate::diff::diff(&e, "x").ok())).is_some_and(|d| !d.uses_var("x"));
            let whole = s.tok(close + 1) == Some(&Tok::Comma);
            if let ([_, phi], true, false) = (args.as_slice(), whole, linear) {
                let phi = phi.trim();
                if Scan::new(phi).is_some_and(|p| p.len_tokens() == 1 && matches!(p.tok(0), Some(Tok::Var(f)) if function(sheet, f).is_some_and(|f| f.0.len() == 1))) {
                    out.push_str(&s.chars(from, s.start(k)));
                    out.push_str(&format!("@int(x,-∞,∞)(dirac({inner}){phi}(x))"));
                    from = s.end(end);
                }
            }
        } else if is(k, "pointmass") && s.around(k).iter().any(|&o| o > 0 && is(o - 1, "dot")) {
            let Some(end) = s.close(k + 1) else { continue };
            out.push_str(&s.chars(from, s.start(k)));
            out.push_str(&format!("{{delta}}_({})", s.chars(s.start(k + 2), s.start(end))));
            from = s.end(end);
        }
    }
    (from > 0).then(|| out + &s.chars(from, s.len()))
}

pub(super) fn read(line: &str, sheet: &Sheet, notes: &mut Vec<String>) -> Read {
    if let Some(t) = paired(line, sheet) {
        return Ok(Some(read(&t, sheet, notes)?.unwrap_or(t)));
    }
    // H・δ を自分で決めていれば、書き直さない
    let own = |n: &str| taken(sheet, n) || sheet.params.contains_key(n);
    let free = !own("H") && !own("delta");
    let sloped = if free && !own("D") && line.contains("@diff(") { slopes(&numbered(line, true), sheet) } else { None };
    let line = &sloped.unwrap_or_else(|| if free { numbered(line, false) } else { line.to_string() });
    // 主値の印は、1/x のすぐ左に書く
    let principal = line.contains("p.v.") && !taken(sheet, "D");
    let line = &if principal { line.replace("p.v.", " ") } else { line.clone() };
    let delta = line.contains("{delta}") && !taken(sheet, "delta") && !sheet.params.contains_key("delta");
    let pairing = line.contains("@dot(");
    // H' は、常微分方程式の行 H′ = −H の未知の名前かもしれないので、δ か積分のある行だけ
    let step = line.contains("H'") && line.contains("@int") && !taken(sheet, "H") && !sheet.params.contains_key("H");
    let primed_group = line.contains(")'") && line.contains('H');
    // xD(ln|x|) のように、D の左に式のある等式
    let logarithm = line.contains("D( ln") && line.contains('=');
    if !delta && !principal && !logarithm && !pairing && !step && !primed_group && !line.trim_start().starts_with('D') || taken(sheet, "D") {
        return Ok(None);
    }
    let h = !taken(sheet, "H") && !sheet.params.contains_key("H");
    // (|x|)''・(e^x H)' は D^2(|x|)・D(e^x H) と同じ
    let grouped = if delta || principal || h && line.contains(")'") { grouped(line, delta || principal) } else { None };
    let line = grouped.as_deref().unwrap_or(line);
    let Some(s) = Scan::new(line) else { return Ok(None) };
    let single = |f: &str| function(sheet, f).is_some_and(|(a, r)| a.len() == 1 && !r.contains(['⦃', '⟦', '∧', '∨']));
    let known = |f: &str| f == "delta" && delta || f == "H" && h || single(f);
    // 微分があるか（δ だけの積分・等式は、ほかの道の受け持ち）
    let derives = (0..s.len_tokens()).any(|k| match s.tok(k) {
        Some(Tok::Var(f)) if f == "D" => matches!(s.tok(k + 1), Some(Tok::Var(g)) if known(g)) || matches!(s.tok(k + 1), Some(Tok::Caret | Tok::Func(_)))
            // D(…) は、x か、決めた関数の式を 1 つ入れたものだけ（D(3,2)・D(0) は、知らない関数の値）
            || s.tok(k + 1) == Some(&Tok::LParen) && s.close(k + 1).is_some_and(|e| {
                s.arguments(k + 1, e).len() == 1 && (k + 2..e).any(|j| matches!(s.tok(j), Some(Tok::Var(g)) if g == "x" || known(g)) || matches!(s.tok(j), Some(Tok::Func(_))))
            }),
        Some(Tok::Var(f)) => known(f) && s.tok(k + 1) == Some(&Tok::Prime) && (f == "delta" || f == "H" || delta || pairing),
        _ => false,
    });
    let whole_dot = pairing && s.tok(0) == Some(&Tok::Op("dot".into())) && delta;
    if !derives && !whole_dot && !((delta || principal) && line.contains('=') && !line.contains("@int")) {
        return Ok(None);
    }
    // 導関数の値だけの行 D f(…)[…]・定義の行は、ほかの段
    if line.contains("@gauss") || line.contains(['[', '∈', '<', '>', '≤', '≥', ':', '⦃']) || s.names().iter().any(|n| matches!(n.as_str(), "y" | "z")) {
        return Ok(None);
    }
    // 微分形式の名前に付いた δA と、形式の等式 div X = −δX^♭・Δf = −δ df の δ は、余微分（文書 39）
    let lines: Vec<&str> = sheet.lines.iter().map(String::as_str).collect();
    let book = crate::forms::Book::new(lines, sheet.params);
    if delta && (s.names().iter().any(|n| n != "delta" && book.is_form(&crate::views::written(n))) || line.contains('=') && book.equation(line).is_some()) {
        return Ok(None);
    }
    let Some(text) = primed(line, &known) else { return Ok(None) };
    // 決めた関数の 1 点の値 D^2f(3) は、ふつうの f''(3)（ほかの式の中でも値になる）
    // 等式 Df(3) = 6 は、どの微分も後ろに点が書いてあるときだけ（Df = 0 は超関数の等式）
    let at_points = |t: &Scan| (0..t.len_tokens()).all(|k| t.tok(k) != Some(&Tok::Prime) || matches!(t.tok(k + 1), Some(Tok::Prime | Tok::LParen)));
    if !delta && !pairing && !step && Scan::new(&text).is_some_and(|t| !t.names().iter().any(|n| n == "x" || n == "H" || n == "D") && (!line.contains('=') || at_points(&t))) && !text.contains("@norm") {
        return Ok(Some(text));
    }
    // 分数の δJ/δu・δ を数として使った行
    if text.contains("/({delta}") {
        return Ok(None);
    }
    super::remember(super::slope::names(line, sheet));
    super::with_definitions(sheet, || {
        let mut opaque = BTreeSet::new();
        // 対の右の試験関数
        let mut phis = Vec::new();
        let sides: Vec<String> = text.split('=').map(|t| t.trim().to_string()).collect();
        for t in &sides {
            let s = Scan::new(t).ok_or("式を読めません")?;
            for k in 0..s.len_tokens() {
                if s.tok(k) == Some(&Tok::Op("dot".into())) {
                    let Some(end) = s.close(k + 1) else { continue };
                    let args = s.arguments(k + 1, end);
                    let Some(Tok::Var(p)) = args.get(1).and_then(|a| Scan::new(a)).filter(|s| s.len_tokens() == s.after_primes(0)).and_then(|s| s.tok(0).cloned()) else {
                        return Err("⟨T, φ⟩ の φ には、関数の名前を 1 つ書いてください".to_string());
                    };
                    if function(sheet, &p).is_none() {
                        opaque.insert(p.clone());
                    }
                    phis.push(p);
                }
            }
        }
        // 積分の中の、式を決めていない関数 φ(x)
        if line.contains("@int") {
            let s = Scan::new(&text).ok_or("式を読めません")?;
            for k in 0..s.len_tokens() {
                let Some(Tok::Var(p)) = s.tok(k) else { continue };
                let coordinate = crate::equation::coord_index(p).is_some();
                if s.tok(s.after_primes(k)) == Some(&Tok::LParen) && !known(p) && !coordinate && !taken(sheet, p) && !sheet.params.contains_key(p) {
                    opaque.insert(p.clone());
                }
            }
            for p in &opaque {
                notes.push(format!("{} は試験関数（何回でも微分できて、遠くで 0）として計算しました", crate::expand::screen_name(p)));
            }
        }
        let calc = Calc::new(sheet.params, opaque.clone());
        let reader = Reader { sheet, calc: &calc, classical: Default::default(), principal: Default::default(), named: Default::default() };
        let mut all: BTreeSet<String> = ["delta", "H"].into_iter().filter(|n| known(n)).map(String::from).collect();
        all.extend(Scan::new(&text).map(|s| s.names()).unwrap_or_default().into_iter().filter(|n| single(n) && !phis.contains(n)));
        let mut names = crate::expand::names();
        names.extend(all.iter().cloned().chain(opaque.iter().cloned()));
        let parse = |t: &str| -> R<Expr> {
            let t = applied(t, &all).ok_or("式を読めません")?;
            crate::parser::parse_with(&t, &names).map_err(|e| e.to_string())
        };
        if !phis.is_empty() {
            // 数の行: 対の値を入れて、式のまま計算する
            for p in &opaque {
                notes.push(format!("{} は試験関数（何回でも微分できて、遠くで 0）として計算しました", crate::expand::screen_name(p)));
            }
            // 原始関数の書けない試験関数（e^(−(x−1)²) と |x| など）
            let known: BTreeSet<String> = phis.iter().filter(|p| !opaque.contains(*p)).cloned().collect();
            if !known.is_empty() {
                if let Some(t) = unwritten_integrals(sheet, &sides, &known, &opaque, &parse)? {
                    return Ok(Some(t));
                }
            }
            let mut values = Vec::new();
            // 右辺の積分の中の f′ は、ふつうの導関数
            reader.classical.set(true);
            let mut singular: Vec<(usize, String)> = Vec::new();
            for (at, t) in sides.iter().enumerate() {
                let s = Scan::new(t).ok_or("式を読めません")?;
                let (mut out, mut from) = (String::new(), 0);
                let mut env = Vec::new();
                for k in 0..s.len_tokens() {
                    if s.tok(k) == Some(&Tok::Op("dot".into())) {
                        let end = s.close(k + 1).ok_or("括弧")?;
                        let args = s.arguments(k + 1, end);
                        reader.classical.set(false);
                        let mut d = reader.dist(&parse(&args[0])?)?;
                        reader.classical.set(true);
                        let logs = std::mem::take(&mut d.logs);
                        // ⟨T, φ′⟩ は、φ の導関数との対
                        let phi = args[1].trim();
                        let primes = phi.chars().rev().take_while(|c| matches!(c, '\'' | ' ')).filter(|c| *c == '\'').count();
                        let v = reader.paired_with(&d, &crate::views::unwritten(phi.trim_end_matches(['\'', ' '])), primes)?;
                        if !logs.is_empty() {
                            // 主値の積分は、数値の積分の道が持つ
                            if !opaque.is_empty() {
                                return Err("式の決まっていない試験関数との、主値の積分は計算できません（φ(x) = … の行を足してください）".into());
                            }
                            let text = reader.principal_text(&v, &logs, phi).ok_or("主値の積分の式を作れません")?;
                            singular.push((at, format!("{}{text}{}", s.chars(0, s.start(k)), s.chars(s.end(end), s.len()))));
                        }
                        out.push_str(&s.chars(from, s.start(k)));
                        out.push_str(&format!(" {{pair{k}}} "));
                        env.push((format!("pair{k}"), v));
                        from = s.end(end);
                    }
                }
                out.push_str(&s.chars(from, s.len()));
                if singular.iter().any(|p| p.0 == at) {
                    continue;
                }
                let e = if out.contains("@int(") { parse(&out)? } else { crate::parser::parse_with(&out, &names).map_err(|e| e.to_string())? };
                let (e, bound) = lifted(&reader, &e)?;
                env.extend(bound);
                values.push(calc.simple(&calc.term(&e, &env)?));
            }
            if !singular.is_empty() {
                if s_count(&sides) > singular.len() {
                    return Err("主値の入った対が 1 つの辺に 2 つある式は、まだ計算できません".into());
                }
                let text: Vec<String> = sides.iter().enumerate().map(|(k, t)| singular.iter().find(|p| p.0 == k).map_or_else(|| t.clone(), |p| p.1.clone())).collect();
                return Ok(Some(text.join("=")));
            }
            if let [t] = values.as_slice() {
                if let Some(text) = calc.engine(t) {
                    return Ok(Some(text));
                }
                let latex = calc.latex(t);
                let kind = format!("超関数の値: {}", super::show::words(&latex).unwrap_or_else(|| "右下の式".into()));
                return Ok(Some(answer(Answer { kind, latex })));
            }
            // 反例の式は、δ の点の近くでの形（遠くで 0 になるようにつなげば、試験関数）
            let kind = super::formula::verdict(&calc, &values, &[]).replace(" のとき、", "（この点の近くで）のとき、");
            return Ok(Some(answer(Answer { kind, latex: String::new() })));
        }
        if line.contains("@int") {
            return integral(&reader, &sides, &parse).map(Some);
        }
        if let Some(t) = varying(sheet, &sides) {
            return Ok(Some(t));
        }
        let dists = sides.iter().map(|t| reader.dist(&parse(t)?)).collect::<R<Vec<_>>>()?;
        let (words, latex) = reader.shown(&dists[0]);
        if reader.principal.get() {
            notes.push("1/x の形の式は、主値 p.v. と読みました".into());
        }
        if dists.len() == 1 {
            let usual = if !dists[0].points.is_empty() && !delta {
                format!("（{} の点で跳ぶので、普通の導関数は無く、跳びの大きさが δ に付きます）", dists[0].points.iter().map(|p| format!("x = {}", super::show::term_text(&p.0).unwrap_or_default())).collect::<BTreeSet<_>>().into_iter().collect::<Vec<_>>().join("・"))
            } else {
                String::new()
            };
            return Ok(Some(answer(Answer { kind: format!("超関数としての微分: {words}{usual}"), latex })));
        }
        for p in dists.windows(2) {
            let d = p[0].add(&p[1].scaled(&Term::int(-1)))?;
            if let Some((a, k, c)) = d.points.first() {
                let at = super::show::term_text(a).unwrap_or_default();
                let c = super::show::term_text(c).unwrap_or_default();
                let why = format!("成り立たない（偽）。x = {at} の δ{} の係数が {c} だけ違います（左辺は {words}）", "′".repeat(*k));
                return Ok(Some(answer(Answer { kind: why, latex: String::new() })));
            }
            if let Some((a, k, c)) = d.logs.first() {
                let at = super::show::term_text(a).unwrap_or_default();
                let c = super::show::term_text(c).unwrap_or_default();
                let part = match k { 0 => "ln|x − a| の".to_string(), 1 => "主値 p.v. 1/(x − a) の".to_string(), k => format!("ln|x − a| の {k} 階の微分の") };
                let why = format!("成り立たない（偽）。{}係数が {c} だけ違います（a = {at}。左辺は {words}）", part);
                return Ok(Some(answer(Answer { kind: why, latex: String::new() })));
            }
            if d.pieces.iter().any(|p| !p.is_zero()) {
                let known = d.pieces.iter().find_map(|p| if let vanish::Zero::Never(at, _) = vanish::decide(p, &Default::default(), &[], sheet.params) { Some(at) } else { None });
                let kind = if known.is_some() { format!("成り立たない（偽）。関数の部分が違います（左辺は {words}）") } else { "真か偽か、この方法では決められません".into() };
                return Ok(Some(answer(Answer { kind, latex: String::new() })));
            }
        }
        Ok(Some(answer(Answer { kind: format!("成り立つ（真）。超関数として等しい（左辺は {words}）"), latex: String::new() })))
    })
}

/// `Df=0`・`f'(x)=0`: 超関数の微分が 0 なのは、$f$ が（ほとんど至る所で）定数のときだけ。カントール関数の入った連続な $f$ は、2 つの点の値が違えば偽
fn varying(sheet: &Sheet, sides: &[String]) -> Option<String> {
    let [l, r] = sides else { return None };
    let d = if r.trim() == "0" { l } else if l.trim() == "0" { r } else { return None };
    let s = Scan::new(d)?;
    let Tok::Var(f) = s.tok(0)? else { return None };
    (s.tok(1) == Some(&Tok::Prime) && matches!(s.len_tokens(), 2 | 5)).then_some(())?;
    let (args, right) = function(sheet, f).filter(|(a, r)| a.len() == 1 && r.contains("cantor"))?;
    // 連続な部品だけ
    let b = Scan::new(&right)?;
    let smooth = (0..b.len_tokens()).all(|k| match b.tok(k) {
        Some(Tok::Func(f)) => matches!(f, Func::Cantor | Func::Abs | Func::Sin | Func::Cos | Func::Exp),
        Some(Tok::Op(_) | Tok::Slash | Tok::Sym(_)) => false,
        Some(Tok::Var(v)) => *v == args[0] || sheet.params.contains_key(v),
        _ => true,
    });
    let at = |x: &str| crate::equation::eval_constant_with(&format!("{}({x})", crate::views::written(f)), sheet.params).ok().map(|v| v.0).filter(|v| v.is_finite());
    let v: Vec<f64> = ["0", "1/2", "1"].iter().map(|x| at(x)).collect::<Option<_>>().filter(|_| smooth)?;
    let k = (1..3).find(|k| (v[*k] - v[0]).abs() > 1e-9)?;
    let name = crate::expand::screen_name(f);
    let kind = format!("成り立たない（偽）。超関数の微分が 0 になるのは定数の関数だけですが、{name}(0) = {}、{name}({}) = {}（ほとんど至る所の傾きは 0 でも、増える分が超関数の微分に残ります）", crate::critical::num_text(v[0]), ["0", "1/2", "1"][k], crate::critical::num_text(v[k]));
    Some(answer(Answer { kind, latex: String::new() }))
}

/// 決めた試験関数 `known` との対で、積分の値を式で書けないもの。どの試験関数でも成り立つ等式（部分積分）なら真、ほかは積分のまま
/// 計算エンジンの文に。値を式で書けるなら None
fn unwritten_integrals(sheet: &Sheet, sides: &[String], known: &BTreeSet<String>, opaque: &BTreeSet<String>, parse: &dyn Fn(&str) -> R<Expr>) -> R<Option<String>> {
    let pairs = |t: &str, f: &mut dyn FnMut(&str, &str, usize) -> R<String>| -> R<String> {
        let s = Scan::new(t).ok_or("式を読めません")?;
        let (mut out, mut from) = (String::new(), 0);
        for k in 0..s.len_tokens() {
            if s.tok(k) != Some(&Tok::Op("dot".into())) {
                continue;
            }
            let end = s.close(k + 1).ok_or("括弧")?;
            let args = s.arguments(k + 1, end);
            let phi = args[1].trim();
            let name = phi.trim_end_matches(['\'', ' ']);
            let new = f(&args[0], &crate::views::unwritten(name), phi[name.len()..].matches('\'').count())?;
            out.push_str(&s.chars(from, s.start(k)));
            out.push_str(&format!("({new})"));
            from = s.end(end);
        }
        Ok(out + &s.chars(from, s.len()))
    };
    let plain = Calc::new(sheet.params, opaque.clone());
    let reader = Reader { sheet, calc: &plain, classical: Default::default(), principal: Default::default(), named: Default::default() };
    let (mut hard, mut singular) = (false, false);
    let mut texts = Vec::new();
    for t in sides {
        texts.push(pairs(t, &mut |d, phi, n| {
            let d = reader.dist(&parse(d)?)?;
            // 主値の入った対は、呼んだ側が主値の積分に
            singular |= !d.logs.is_empty();
            if known.contains(phi) {
                match reader.paired_with(&d, phi, n) {
                    Err(w) if w.contains("原始関数") => hard = true,
                    Err(w) => return Err(w),
                    Ok(_) => {}
                }
            }
            if known.contains(phi) { reader.paired_text(&d, phi, n) } else { Ok("0".into()) }
        })?);
    }
    if singular || !hard || !opaque.is_empty() {
        return Ok(None);
    }
    if sides.len() > 1 {
        // 試験関数を文字のまま
        let calc = Calc::new(sheet.params, known.clone());
        let reader = Reader { sheet, calc: &calc, classical: Default::default(), principal: Default::default(), named: Default::default() };
        let mut names = crate::expand::names();
        names.extend(known.iter().cloned());
        let mut values = Vec::new();
        for t in sides {
            let mut env = Vec::new();
            let text = pairs(t, &mut |d, phi, n| {
                let v = reader.paired_with(&reader.dist(&parse(d)?)?, phi, n)?;
                env.push((format!("pair{}", env.len()), v));
                Ok(format!(" {{pair{}}} ", env.len() - 1))
            })?;
            let e = crate::parser::parse_with(&text, &names).map_err(|e| e.to_string())?;
            values.push(calc.simple(&calc.term(&e, &env)?));
        }
        let same = values.windows(2).all(|p| matches!(calc.decide(&sub(p[0].clone(), p[1].clone())), super::calc::Verdict::True));
        let finite = texts.iter().all(|t| crate::equation::eval_constant_with(t, sheet.params).is_ok_and(|v| v.0.is_finite()));
        if !finite {
            return Err("対の積分が有限になることを確かめられません（試験関数は、遠くで 0 になる関数にしてください）".into());
        }
        if same {
            let shown = known.iter().map(|p| crate::expand::screen_name(p)).collect::<Vec<_>>().join(", ");
            return Ok(Some(answer(Answer { kind: format!("成り立つ（真）。部分積分で、どの試験関数 {shown} でも等しい（{shown} は遠くで 0 に近づき、両辺の積分は有限）"), latex: String::new() })));
        }
    }
    Ok(Some(texts.join("=")))
}

/// 対 $\langle T,\varphi\rangle$ の数
fn s_count(sides: &[String]) -> usize {
    sides.iter().map(|t| t.matches("@dot(").count()).sum()
}

/// 式の中の定積分を、区間ごとの式と点の重みで計算して、名前に替えた式
fn lifted(reader: &Reader, e: &Expr) -> R<(Expr, Vec<(String, Term)>)> {
        let bound = std::cell::RefCell::new(Vec::new());
        let failed = std::cell::RefCell::new(None);
        let e = e.rewrite(&|e| {
            let Expr::Binder { op, var, args, body } = e else { return None };
            if op != "int" || args.len() != 2 {
                return None;
            }
            let value = || -> R<Term> {
                let body = body.substitute(&|v| (v == var).then(|| Expr::Var("x".into())));
                let d = reader.dist(&body)?;
                if !d.logs.is_empty() {
                    return Err("ln|x|・1/x の主値の入った積分は、式のままでは計算できません".into());
                }
                let end = |a: &Expr| if a.infinity_sign().is_some() { Ok(None) } else { reader.calc.term(a, &[]).map(Some) };
                let (lo, hi) = (end(&args[0])?, end(&args[1])?);
                let mut out = Vec::new();
                for (a, k, c) in &d.points {
                    let mut inside = true;
                    for (e, low) in [(&lo, true), (&hi, false)] {
                        let Some(e) = e else { continue };
                        if zero(&sub(e.clone(), a.clone())) {
                            return Err("積分の端がちょうど δ の点なので、含むかどうかで値が変わります（端を少しずらしてください）".into());
                        }
                        inside &= if low { less(e, a)? } else { less(a, e)? };
                    }
                    // δ′ の積分は 0（定数 1 の微分に掛かる）
                    if inside && *k == 0 {
                        out.push(c.clone());
                    }
                }
                for (k, p) in d.pieces.iter().enumerate().filter(|p| !p.1.is_zero()) {
                    let (mut a, mut b) = (k.checked_sub(1).map(|j| d.cuts[j].clone()), d.cuts.get(k).cloned());
                    if let Some(l) = &lo {
                        if a.as_ref().map_or(Ok(true), |a| less(a, l))? {
                            a = Some(l.clone());
                        }
                    }
                    if let Some(h) = &hi {
                        if b.as_ref().map_or(Ok(true), |b| less(h, b))? {
                            b = Some(h.clone());
                        }
                    }
                    if let (Some(a), Some(b)) = (&a, &b) {
                        if !less(a, b)? {
                            continue;
                        }
                    }
                    out.push(reader.calc.over(p, "x", a, b)?);
                }
                Ok(add(out))
            };
            match value() {
                Ok(t) => {
                    let n = format!("#int{}", bound.borrow().len());
                    bound.borrow_mut().push((n.clone(), t));
                    Some(Expr::Var(n))
                }
                Err(w) => {
                    *failed.borrow_mut() = Some(w);
                    Some(Expr::Num(0.0))
                }
            }
        });
        if let Some(w) = failed.into_inner() {
            return Err(w);
        }
        Ok((e, bound.into_inner()))
}

/// 超関数の微分の入った積分 $\int_a^b\delta'(x)f(x)\,dx$・$\int H'(x)\varphi(x)\,dx$
fn integral(reader: &Reader, sides: &[String], parse: &dyn Fn(&str) -> R<Expr>) -> R<String> {
    let one = |t: &str| -> R<Term> {
        let (e, bound) = lifted(reader, &parse(t)?)?;
        Ok(reader.calc.simple(&reader.calc.term(&e, &bound)?))
    };
    let values = sides.iter().map(|t| one(t)).collect::<R<Vec<_>>>()?;
    if let [t] = values.as_slice() {
        if let Some(text) = reader.calc.engine(t) {
            return Ok(text);
        }
        let latex = reader.calc.latex(t);
        return Ok(answer(Answer { kind: format!("超関数の値: {}", super::show::words(&latex).unwrap_or_else(|| "右下の式".into())), latex }));
    }
    Ok(answer(Answer { kind: super::formula::verdict(reader.calc, &values, &[]), latex: String::new() }))
}
