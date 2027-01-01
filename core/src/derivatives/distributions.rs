//! 超関数の等式 $\delta(ax)=\frac1{|a|}\delta(x)$・$x\delta'(x)=-\delta(x)$・$H'(x)=\delta(x)$・$\frac{d^2}{dx^2}|x|=2\delta(x)$・
//! $\int\delta'(x)f(x)dx=-f'(0)$・$\delta(x)=\frac1{2\pi}\int e^{ikx}dk$。
//!
//! 両辺を、つぎの形にそろえて比べる（[`Shape`]）。どれも互いに独立なので、係数が全部同じときだけ等しい。
//!
//! | 項 | 中身 |
//! |---|---|
//! | $g(x)$ | ふつうの関数（決めていない関数 $f(x)$ を含んでもよい） |
//! | $g(x)H(x-a)$ | 段のある関数。$|x-a|=(x-a)(2H(x-a)-1)$・$\operatorname{sgn}$ も |
//! | $c\,\delta^{(k)}(x-a)$ | $g(x)\delta^{(k)}(x-a)=\sum_j(-1)^j\binom kjg^{(j)}(a)\delta^{(k-j)}(x-a)$ で、係数を $x$ の無い式に |
//!
//! 微分は超関数の微分 $(gH_a)'=g'H_a+g(a)\delta_a$。$\delta(g(x))$ は、$g$ が 1 次式か、根の分かる 2 次式のとき

use super::transforms::{abs, add, compare, div, factors, mul, neg, num, pow, put, sub, uses, var, Calc, Sum, Told};
use crate::exact::vanish::Zero;
use crate::functions::Func;
use crate::parser::{parse_with, BinOp, Constant, Expr};
use crate::textbook::{Read, Sheet};
use crate::views::set_of_sets::split;

#[derive(Clone, Default)]
struct Shape {
    smooth: Sum,
    /// 段 $H(x-a)$ の場所と、掛かる関数
    steps: Vec<(Expr, Sum)>,
    /// $\delta^{(k)}(x-a)$ の場所・k・係数
    bumps: Vec<(Expr, u32, Sum)>,
}

struct Reader<'a> {
    calc: &'a Calc<'a>,
    x: String,
    names: &'a [String],
}

fn choose(n: u32, k: u32) -> f64 {
    (0..k).fold(1.0, |c, j| c * f64::from(n - j) / f64::from(j + 1))
}

impl Shape {
    fn plus(mut self, o: Shape) -> Shape {
        self.smooth = self.smooth.plus(o.smooth);
        self.steps.extend(o.steps);
        self.bumps.extend(o.bumps);
        self
    }

    fn times(&self, by: &Expr) -> Shape {
        Shape {
            smooth: self.smooth.times(by),
            steps: self.steps.iter().map(|(a, s)| (a.clone(), s.times(by))).collect(),
            bumps: self.bumps.iter().map(|(a, k, s)| (a.clone(), *k, s.times(by))).collect(),
        }
    }
}

impl Reader<'_> {
    fn special(&self, e: &Expr) -> bool {
        let hit = std::cell::Cell::new(false);
        e.rewrite(&|x| {
            hit.set(hit.get() || match x {
                Expr::Call(Func::Dirac | Func::Heaviside | Func::Sign | Func::Abs, v) => v.first().is_some_and(|a| uses(a, &self.x)),
                Expr::Apply { name, .. } | Expr::Prime { name, .. } => name == "delta" || name == "H" || self.names.contains(name),
                Expr::Var(n) => n == "delta" || self.names.contains(n),
                Expr::Binder { .. } => true,
                _ => false,
            });
            None
        });
        hit.get()
    }

    fn zero(&self, e: &Expr) -> Option<bool> {
        match self.calc.zero(e) {
            Zero::Always(_) => Some(true),
            Zero::Never(..) => Some(false),
            Zero::Unknown => None,
        }
    }

    /// 1 次式 $\alpha x+\beta$ の傾きと零点
    fn root(&self, u: &Expr) -> Option<(Expr, Expr)> {
        let (a, b) = self.calc.linear(u, &self.x)?;
        (self.zero(&a) == Some(false)).then_some(())?;
        let at = if matches!(&b, Expr::Num(v) if *v == 0.0) { b } else if matches!(&a, Expr::Num(v) if *v == 1.0) { neg(&b) } else { neg(&div(&b, &a)) };
        Some((a, at))
    }

    /// 傾きの符号（文字のときは決まらない）
    fn sign(&self, a: &Expr) -> Option<f64> {
        let t = crate::exact::vanish::expr_with(a, self.calc.sheet.params, &[]).ok()?.0;
        let v = t.is_number().then(|| crate::exact::ball::eval(&t, 80).ok()).flatten()?.to_f64().0;
        (v != 0.0).then_some(v.signum())
    }

    fn spike(&self, u: &Expr, order: u32) -> Option<Shape> {
        if let Some((a, at)) = self.root(u) {
            let c = if matches!(&a, Expr::Num(v) if *v == 1.0) { num(1.0) } else { div(&num(1.0), &mul(&abs(&a), &pow(&a, order))) };
            return Some(Shape { bumps: vec![(at, order, Sum::of(c))], ..Shape::default() });
        }
        // 2 次式: 係数を、0, 1, −1 での値から
        if order > 0 {
            return None;
        }
        let at = |v: f64| put(u, &self.x, &num(v));
        let (c, p, m) = (at(0.0), at(1.0), at(-1.0));
        let a = sub(&div(&add(&p, &m), &num(2.0)), &c);
        let b = div(&sub(&p, &m), &num(2.0));
        let x = var(&self.x);
        let gap = sub(u, &add(&add(&mul(&a, &pow(&x, 2)), &mul(&b, &x)), &c));
        if self.zero(&gap) != Some(true) || self.zero(&a) != Some(false) {
            return None;
        }
        // x^2 − a^2 の根は ±a と書く（a の符号によらず同じ 2 点）
        let clean = self.zero(&b) == Some(true);
        let one = self.calc.same(&a, &num(1.0));
        let (roots, width) = match &c {
            Expr::Neg(q) | Expr::Bin(BinOp::Sub, _, q) if clean && one && matches!(&**q, Expr::Bin(BinOp::Pow, _, k) if matches!(**k, Expr::Num(k) if k == 2.0)) => {
                let Expr::Bin(BinOp::Pow, r, _) = &**q else { return None };
                let r = (**r).clone();
                let gap = add(&c, &pow(&r, 2));
                (self.zero(&gap) == Some(true)).then_some(())?;
                ([r.clone(), neg(&r)], mul(&num(2.0), &abs(&r)))
            }
            _ => {
                let d = sub(&pow(&b, 2), &mul(&num(4.0), &mul(&a, &c)));
                (self.sign(&d)? > 0.0).then_some(())?;
                let s = Expr::Call(Func::Sqrt, vec![d]);
                let side = |k: f64| div(&add(&neg(&b), &mul(&num(k), &s)), &mul(&num(2.0), &a));
                ([side(1.0), side(-1.0)], s)
            }
        };
        let w = Sum::of(div(&num(1.0), &width));
        Some(Shape { bumps: roots.into_iter().map(|r| (r, 0, w.clone())).collect(), ..Shape::default() })
    }

    fn step(&self, u: &Expr) -> Option<Shape> {
        let (a, at) = self.root(u)?;
        let up = self.sign(&a)? > 0.0;
        let s = |v: f64| Sum::of(num(v));
        Some(if up { Shape { steps: vec![(at, s(1.0))], ..Shape::default() } } else { Shape { smooth: s(1.0), steps: vec![(at, s(-1.0))], ..Shape::default() } })
    }

    fn slope(&self, s: &Shape) -> Shape {
        let x = self.x.as_str();
        let mut out = Shape { smooth: s.smooth.slope(x), ..Shape::default() };
        for (a, g) in &s.steps {
            out.steps.push((a.clone(), g.slope(x)));
            out.bumps.push((a.clone(), 0, g.put(x, a)));
        }
        out.bumps.extend(s.bumps.iter().map(|(a, k, c)| (a.clone(), k + 1, c.clone())));
        out
    }

    /// 段とデルタ関数の無い $g$ を掛ける
    fn weighted(&self, g: &Sum, s: &Shape) -> Shape {
        let mut out = Shape { smooth: s.smooth.product(g), steps: s.steps.iter().map(|(a, h)| (a.clone(), h.product(g))).collect(), bumps: Vec::new() };
        for (a, k, c) in &s.bumps {
            let mut d = g.clone();
            for j in 0..=*k {
                let sign = if j % 2 == 0 { 1.0 } else { -1.0 };
                out.bumps.push((a.clone(), k - j, c.product(&d.put(&self.x, a)).times(&num(sign * choose(*k, j)))));
                d = d.slope(&self.x);
            }
        }
        out
    }

    fn product(&self, a: &Shape, b: &Shape) -> Option<Shape> {
        if a.steps.is_empty() && a.bumps.is_empty() {
            return Some(self.weighted(&a.smooth, b));
        }
        if b.steps.is_empty() && b.bumps.is_empty() {
            return Some(self.weighted(&b.smooth, a));
        }
        // 同じ場所の段どうし H² = H
        if !a.bumps.is_empty() || !b.bumps.is_empty() {
            return None;
        }
        let mut out = self.weighted(&a.smooth, b).plus(Shape { smooth: Sum::default(), steps: a.steps.iter().map(|(p, h)| (p.clone(), h.product(&b.smooth))).collect(), bumps: Vec::new() });
        for (p, g) in &a.steps {
            for (q, h) in &b.steps {
                let later = if self.calc.same(p, q) { p } else if self.sign(&sub(p, q))? > 0.0 { p } else { q };
                out.steps.push((later.clone(), g.product(h)));
            }
        }
        Some(out)
    }

    /// $\int_{-\infty}^\infty$ の値（デルタ関数の項だけのとき）
    fn total(&self, s: &Shape) -> Option<Sum> {
        let none = |v: &Sum| matches!(compare(v, &Sum::default(), self.calc), Some(Told::Same));
        if !none(&s.smooth) || !s.steps.iter().all(|t| none(&t.1)) {
            return None;
        }
        Some(s.bumps.iter().filter(|b| b.1 == 0).fold(Sum::default(), |t, b| t.plus(b.2.clone())))
    }

    fn of(&self, e: &Expr) -> Option<Shape> {
        let smooth = |s: Sum| Shape { smooth: s, ..Shape::default() };
        if !self.special(e) {
            return Some(smooth(Sum::of(e.clone())));
        }
        Some(match e {
            Expr::Neg(a) => self.of(a)?.times(&num(-1.0)),
            Expr::Bin(BinOp::Add, a, b) => self.of(a)?.plus(self.of(b)?),
            Expr::Bin(BinOp::Sub, a, b) => self.of(a)?.plus(self.of(b)?.times(&num(-1.0))),
            Expr::Bin(BinOp::Mul, ..) => {
                let mut list = Vec::new();
                factors(e, &mut list);
                let mut out = smooth(Sum::of(num(1.0)));
                for f in list {
                    out = self.product(&out, &self.of(f)?)?;
                }
                out
            }
            Expr::Bin(BinOp::Div, a, b) if !self.special(b) => self.product(&self.of(a)?, &smooth(Sum::of(div(&num(1.0), b))))?,
            Expr::Bin(BinOp::Pow, a, k) => match &**k {
                Expr::Num(k) if (1.0..=6.0).contains(k) && k.fract() == 0.0 => {
                    let one = self.of(a)?;
                    let mut out = one.clone();
                    for _ in 1..*k as usize {
                        out = self.product(&out, &one)?;
                    }
                    out
                }
                _ => return None,
            },
            Expr::Call(Func::Dirac, v) => self.spike(v.first()?, 0)?,
            Expr::Call(Func::Heaviside, v) => self.step(v.first()?)?,
            Expr::Call(Func::Sign, v) => self.step(v.first()?)?.times(&num(2.0)).plus(smooth(Sum::of(num(-1.0)))),
            Expr::Call(Func::Abs, v) => {
                let u = v.first()?;
                let sign = self.step(u)?.times(&num(2.0)).plus(smooth(Sum::of(num(-1.0))));
                self.weighted(&Sum::of(u.clone()), &sign)
            }
            Expr::Var(n) if n == "delta" => self.spike(&var(&self.x), 0)?,
            Expr::Prime { name, order } if name == "delta" => self.spike(&var(&self.x), u32::from(*order))?,
            Expr::Apply { name, primes, args } if name == "delta" && args.len() == 1 => self.spike(&args[0], u32::from(*primes))?,
            Expr::Apply { name, primes, args } if name == "H" && args.len() == 1 => {
                let mut s = self.step(&args[0])?;
                let (a, _) = self.root(&args[0])?;
                for _ in 0..*primes {
                    s = self.slope(&s).times(&div(&num(1.0), &a));
                }
                s
            }
            Expr::Prime { name, order } if name == "H" => (0..*order).fold(self.step(&var(&self.x))?, |s, _| self.slope(&s)),
            Expr::Apply { name, primes, args } if args.len() == 1 && self.names.contains(name) => smooth(Sum::atom(name, u32::from(*primes), args[0].clone())),
            Expr::Var(n) if self.names.contains(n) => smooth(Sum::atom(n, 0, var(&self.x))),
            Expr::Prime { name, order } if self.names.contains(name) => smooth(Sum::atom(name, u32::from(*order), var(&self.x))),
            Expr::Binder { op, var: v, args, body } if op == "diff" && *v == self.x => {
                let k = match args.as_slice() {
                    [] => 1,
                    [Expr::Num(k)] if (1.0..=6.0).contains(k) && k.fract() == 0.0 => *k as usize,
                    _ => return None,
                };
                (0..k).fold(self.of(body)?, |s, _| self.slope(&s))
            }
            Expr::Binder { op, var: v, args, body } if op == "int" => {
                let [from, to] = args.as_slice() else { return None };
                let whole = from.infinity_sign() == Some(-1) && to.infinity_sign() == Some(1);
                let inner = Reader { calc: self.calc, x: v.clone(), names: self.names };
                // $\int_{-\infty}^\infty e^{ikx}dk=2\pi\delta(x)$
                if whole && !inner.special(body) {
                    return self.wave(v, body);
                }
                let s = inner.of(body)?;
                if whole {
                    return Some(smooth(inner.total(&s)?));
                }
                // $\int_{-\infty}^x\delta(t-a)dt=H(x-a)$
                if from.infinity_sign() == Some(-1) && matches!(to, Expr::Var(t) if *t == self.x) {
                    let rest = Shape { bumps: Vec::new(), ..s.clone() };
                    let none = matches!(self.compare(&rest, &Shape::default()), Some(Told::Same));
                    return none.then(|| Shape {
                        steps: s.bumps.iter().filter(|b| b.1 == 0).map(|b| (b.0.clone(), b.2.clone())).collect(),
                        bumps: s.bumps.iter().filter(|b| b.1 > 0).map(|b| (b.0.clone(), b.1 - 1, b.2.clone())).collect(),
                        ..Shape::default()
                    });
                }
                // 有限の範囲: 中に入る山だけ
                let mut kept = Shape { bumps: Vec::new(), ..s.clone() };
                for b in s.bumps {
                    let (l, h) = (self.sign(&sub(&b.0, from)), self.sign(&sub(to, &b.0)));
                    match (l.or_else(|| (from.infinity_sign() == Some(-1)).then_some(1.0))?, h.or_else(|| (to.infinity_sign() == Some(1)).then_some(1.0))?) {
                        (l, h) if l > 0.0 && h > 0.0 => kept.bumps.push(b),
                        _ => {}
                    }
                }
                smooth(inner.total(&kept)?)
            }
            _ => return None,
        })
    }

    /// $\int_{-\infty}^\infty c\,e^{ik(ax+b)}dk=\frac{2\pi c}{|a|}\delta(x+\frac ba)$
    fn wave(&self, k: &str, body: &Expr) -> Option<Shape> {
        let mut list = Vec::new();
        factors(body, &mut list);
        let (mut c, mut power) = (num(1.0), None);
        for f in list {
            match f {
                _ if !uses(f, k) && !uses(f, &self.x) => c = mul(&c, f),
                Expr::Bin(BinOp::Pow, b, p) if power.is_none() && matches!(**b, Expr::Const(Constant::E)) => power = Some((**p).clone()),
                _ => return None,
            }
        }
        let (rate, rest) = self.calc.linear(&power?, k)?;
        (self.zero(&rest) == Some(true)).then_some(())?;
        // 指数を i で割ったものが、x の実数の 1 次式
        let phase = mul(&mul(&num(-1.0), &Expr::Const(Constant::I)), &rate);
        let (a, at) = self.root(&phase)?;
        let real = |e: &Expr| crate::exact::vanish::expr_with(e, self.calc.sheet.params, &{
            let mut v = Vec::new();
            e.collect_vars(&mut v);
            v
        }).is_ok_and(|(t, _)| {
            let shown = crate::exact::latex::to_engine(&t);
            !shown.chars().enumerate().any(|(j, ch)| ch == 'i' && !shown[j + 1..].starts_with(|c: char| c.is_alphabetic()) && !shown[..j].ends_with(|c: char| c.is_alphabetic()))
        });
        if !real(&a) || !real(&at) {
            return None;
        }
        let two_pi = mul(&num(2.0), &Expr::Const(Constant::Pi));
        Some(Shape { bumps: vec![(at, 0, Sum::of(div(&mul(&two_pi, &c), &abs(&a))))], ..Shape::default() })
    }

    /// 両辺を比べる
    fn compare(&self, l: &Shape, r: &Shape) -> Option<Told> {
        let gap = l.clone().plus(r.times(&num(-1.0)));
        let nothing = Sum::default();
        let same_place = |a: &Expr, b: &Expr| -> Option<bool> { if a == b { Some(true) } else { self.zero(&sub(a, b)) } };
        let mut unsure = false;
        // 段の場所ごと
        let mut steps: Vec<(Expr, Sum)> = Vec::new();
        for (a, g) in gap.steps {
            let k = steps.iter().position(|s| same_place(&s.0, &a) == Some(true));
            match k {
                Some(k) => steps[k].1 = std::mem::take(&mut steps[k].1).plus(g),
                None => steps.push((a, g)),
            }
        }
        let mut bumps: Vec<(Expr, u32, Sum)> = Vec::new();
        for (a, n, c) in gap.bumps {
            let k = bumps.iter().position(|s| s.1 == n && same_place(&s.0, &a) == Some(true));
            match k {
                Some(k) => bumps[k].2 = std::mem::take(&mut bumps[k].2).plus(c),
                None => bumps.push((a, n, c)),
            }
        }
        let mut said = |s: &Sum, what: &str| match compare(s, &nothing, self.calc) {
            Some(Told::Same) => None,
            Some(Told::Differs(_)) => Some(Told::Differs(what.to_string())),
            None => {
                unsure = true;
                None
            }
        };
        let place = |a: &Expr| {
            let text = crate::exact::vanish::expr_with(a, self.calc.sheet.params, &{
                let mut v = Vec::new();
                a.collect_vars(&mut v);
                v
            }).ok().and_then(|(t, a)| crate::exact::plain::text(&crate::exact::vanish::simple(&t, &a)));
            text.map_or(String::new(), |t| format!("{} = {t} の ", self.x))
        };
        for (a, k, c) in &bumps {
            let marks = "′".repeat(*k as usize);
            if let Some(t) = said(c, &format!("{}δ{marks} の係数", place(a))) {
                return Some(t);
            }
        }
        for (a, g) in &steps {
            if let Some(t) = said(g, &format!("{}段に掛かる関数", place(a))) {
                return Some(t);
            }
        }
        if let Some(t) = said(&gap.smooth, "段もデルタ関数も無い項") {
            return Some(t);
        }
        (!unsure).then_some(Told::Same)
    }
}

/// 読む行
pub(super) fn read(line: &str, sheet: &Sheet, _: &mut Vec<String>) -> Read {
    // sgn'(x) は 2H'(x)。点ごとの微分 0 ではない
    let line = line.replace("heaviside '", "H'").replace("heaviside'", "H'").replace("sign '", "(2)H'").replace("sign'", "(2)H'");
    let t = line.trim();
    // y'=δ(x) は微分方程式、δω は余微分
    if crate::textbook::special_rules::differential(t) || sheet.lines.iter().any(|l| crate::textbook::special_rules::differential(l)) {
        return Ok(None);
    }
    let spikes = t.contains("dirac") || t.contains("{delta}") || t.contains("heaviside") || ["H'", "H(", "H ("].iter().any(|w| t.contains(w));
    let bent = t.contains("@diff(") && (t.contains("abs(") || t.contains("sign"));
    // $\lvert\vec v\rvert$ は、ベクトルの大きさ
    if t.contains("{vec_") || !(spikes || bent) || !t.contains('=') || t.contains(['∈', '⇒', '⇔', '⦃', '∣', '⟦', '<', '>', '≤', '≥', '≠', '∧', ';', '⊛', '∇', '[']) {
        return Ok(None);
    }
    // δ_1 は、1 の所の点の重み（測度）
    if ["{delta}_", "@forall", "@exists", "@laplace", "{cal_F}", "{hat_", "@sum", "@lim", "@prod", "@lebint"].iter().any(|w| t.contains(w)) {
        return Ok(None);
    }
    // この行そのもの（δ(x)=… が名前の定義に見える）は、定義に入れない
    let others: Vec<String> = sheet.lines.iter().filter(|l| l.trim() != t).cloned().collect();
    let sheet = &Sheet::new(sheet.params, &others, &[]);
    Ok(super::with_definitions(sheet, || decided(t, sheet)))
}

fn decided(t: &str, sheet: &Sheet) -> Option<String> {
    let sides = split(t, |c| c == '=');
    let [left, right] = sides.as_slice() else { return None };
    let scan = crate::generic::Scan::new(t)?;
    let used = scan.names();
    if used.iter().any(|n| matches!(n.as_str(), "y" | "u")) {
        return None;
    }
    let has = |n: &str| used.iter().any(|u| u == n);
    // δ が数・変分・クロネッカーの文字の行は読まない
    let delta = has("delta");
    let steps = has("H");
    if delta && (super::taken(sheet, "delta") || !(t.contains("{delta} '") || t.contains("{delta}'") || t.contains("{delta} (") || t.contains("{delta}(") || steps && t.contains("H'"))) || steps && super::taken(sheet, "H") {
        return None;
    }
    let names: Vec<String> = ["f", "g", "h", "phi", "varphi", "psi"].into_iter().filter(|n| has(n) && !super::taken(sheet, n)).map(String::from).collect();
    // 決めた関数を使う行は、今までの道で
    if used.iter().any(|n| !names.contains(n) && crate::expand::is_defined(n) && !sheet.params.contains_key(n)) {
        return None;
    }
    let x = ["x", "t"].into_iter().find(|v| has(v) && !sheet.params.contains_key(*v)).unwrap_or("x").to_string();
    let known: Vec<String> = names.iter().cloned().chain(["delta".to_string(), "H".to_string()]).collect();
    let calc = Calc { sheet };
    let r = Reader { calc: &calc, x, names: &names };
    let parsed = |s: &str| parse_with(s, &known).ok();
    let (l, q) = (r.of(&parsed(left)?)?, r.of(&parsed(right)?)?);
    // デルタ関数・段の微分が 1 つも出てこない行（y=H(x) など）は、今までの道で
    if l.bumps.is_empty() && q.bumps.is_empty() && !t.contains("dirac") && !t.contains("{delta}") && !bent(t) {
        return None;
    }
    let free: Vec<&String> = used.iter().filter(|n| n.len() == 1 && !matches!(n.as_str(), "x" | "t" | "k" | "H" | "e" | "i") && !names.contains(n) && !sheet.params.contains_key(*n)).collect();
    let whose = if free.is_empty() { String::new() } else { format!("。0 でないどの {} でも", free.iter().map(|n| n.as_str()).collect::<Vec<_>>().join("・")) };
    let functions = if names.is_empty() { String::new() } else { format!("（{} は、どのなめらかな関数でも）", names.iter().map(|n| crate::expand::screen_name(n)).collect::<Vec<_>>().join("・")) };
    let kind = match r.compare(&l, &q)? {
        Told::Same => format!("成り立つ（真）{whose}。両辺は超関数として同じ{functions}"),
        Told::Differs(what) => format!("成り立たない（偽）。超関数として比べると、{what}が違います"),
    };
    Some(super::answer(super::Answer { kind, latex: String::new() }))
}

fn bent(t: &str) -> bool {
    t.contains("@diff(") && (t.contains("abs(") || t.contains("sign") || t.contains("heaviside"))
}
