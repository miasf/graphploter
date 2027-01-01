//! 折れる関数・段のある関数の定積分を、区間に分けた正確な式に書き直す。数値だけで「決められません」と答えていた行のため。
//!
//! | 書いた式 | 直した式 |
//! |---|---|
//! | $\int_0^1\int_0^1\lvert x-y\rvert\,dx\,dy$・$\max(x,y)$・$\min(x,y)$ | 内側を $x=y$ で分けた $\int_0^1\left(\int_0^y(y-x)dx+\int_y^1(x-y)dx\right)dy$ |
//! | $\int_0^1\int_0^1\frac{dx\,dy}{1-xy}$ | 内側を対数にした $\int_0^1\frac{-\ln(1-y)}ydy$ |
//! | $\int_0^2\lfloor x^2\rfloor dx$ | $\lfloor\cdot\rfloor$ の変わる点で分けた有限和 |
//! | $\int_1^\infty\frac{\lfloor x\rfloor}{x^3}dx$・$\int_0^\infty\lfloor x\rfloor e^{-x}dx$ | $\lfloor x\rfloor=\sum_{k\ge1}[x\ge k]$ なので $\sum_{k\ge1}\int_k^\infty$ |
//! | $\int_1^\infty\frac{\{x\}}{x^{s+1}}dx$ | $\frac1{s-1}-\frac{\zeta(s)}s$（$s=1$ なら $1-\gamma$） |
//! | $\int_0^1\left\{\frac1x\right\}dx$ | $x=\frac1t$ と置いた $\int_1^\infty\frac{\{t\}}{t^2}dt$ |
//! | $\int_0^n\lfloor x\rfloor dx$（$n$ は自然数） | $\sum_{k=0}^{n-1}\int_k^{k+1}k\,dx$ |
//!
//! 積分と和の順を入れ替えるのは、中身が 0 以上のときだけ。$\gamma$ は、積分・級数のある行で決めていなければ、オイラーの定数と読む

use super::special_rules::{add, call, div, mul, neg, num, pow, sub};
use super::{Read, Sheet};
use crate::exact::vanish::{self, Zero};
use crate::functions::Func;
use crate::parser::{parse_with, BinOp, Constant, Expr};
use crate::views::set_of_sets::matching;

struct Cut<'a> {
    sheet: &'a Sheet<'a>,
    notes: Vec<String>,
}

fn letters(e: &Expr) -> Vec<String> {
    let mut v = Vec::new();
    e.collect_vars(&mut v);
    v
}

fn binder(op: &str, var: &str, lo: &Expr, hi: &Expr, body: &Expr) -> Expr {
    Expr::Binder { op: op.into(), var: var.into(), args: vec![lo.clone(), hi.clone()], body: Box::new(body.clone()) }
}

fn infinity() -> Expr {
    num(f64::INFINITY)
}

/// 計算エンジンの文（積分と和も）
pub(super) fn text(e: &Expr) -> Option<String> {
    let list = |v: &[Expr]| Some(v.iter().map(text).collect::<Option<Vec<_>>>()?.join(","));
    Some(match e {
        Expr::Num(v) if v.is_infinite() => if *v > 0.0 { "∞".into() } else { "-∞".into() },
        Expr::Neg(a) => match a.infinity_sign() {
            Some(_) => "-∞".into(),
            None => format!("(-{})", text(a)?),
        },
        Expr::Bin(op, a, b) => {
            let sign = match op { BinOp::Add => '+', BinOp::Sub => '-', BinOp::Mul => '*', BinOp::Div => '/', BinOp::Pow => '^' };
            format!("({}{sign}{})", text(a)?, text(b)?)
        }
        Expr::Call(f, v) => format!("{}({})", f.names().first()?, list(v)?),
        Expr::Binder { op, var, args, body } if matches!(op.as_str(), "int" | "sum") => format!("(@{op}({},{})({}))", crate::views::written(var), list(args)?, text(body)?),
        Expr::Num(v) => format!("({v})"),
        Expr::Const(Constant::Pi) => "(pi)".into(),
        Expr::Const(Constant::E) => "(e)".into(),
        Expr::Const(Constant::I) => "(i)".into(),
        Expr::Const(Constant::EulerGamma) => "(eulergamma)".into(),
        Expr::Const(Constant::Catalan) => "(catalan)".into(),
        Expr::Var(v) => crate::views::written(v),
        _ => return None,
    })
}

impl Cut<'_> {
    fn number(&self, e: &Expr) -> Option<f64> {
        if let Some(s) = e.infinity_sign() {
            return Some(f64::from(s) * f64::INFINITY);
        }
        letters(e).iter().all(|n| self.sheet.params.contains_key(n)).then_some(())?;
        let p = crate::eval::Program::compile_with(e, &[], self.sheet.params).ok()?;
        let mut out = [num_complex::Complex64::new(0.0, 0.0)];
        p.eval_batch(&[], &mut out);
        (out[0].im == 0.0 && out[0].re.is_finite()).then_some(out[0].re)
    }

    fn at(&self, e: &Expr, x: &str, v: f64) -> Option<f64> {
        self.number(&crate::bound::put(e, x, &num(v)))
    }

    fn same(&self, a: &Expr, b: &Expr) -> bool {
        let gap = sub(a, b);
        vanish::expr_with(&gap, self.sheet.params, &letters(&gap)).is_ok_and(|(t, c)| matches!(vanish::decide(&t, &c, &[], self.sheet.params), Zero::Always(_)))
    }

    /// $\alpha x+\beta$（$\alpha$ は数）
    fn linear(&self, e: &Expr, x: &str) -> Option<(f64, Expr)> {
        let c = crate::expand::polynomial_coefficients(e, x)?;
        let [b, a] = c.as_slice() else { return None };
        Some((self.number(a).filter(|a| *a != 0.0)?, b.clone()))
    }

    /// 内側の積分の $|u|$・$\max$・$\min$ を、$u=0$ の点で分ける。`outer` は外側の積分の文字と範囲
    fn bent(&self, x: &str, lo: &Expr, hi: &Expr, body: &Expr, outer: &[(String, f64, f64)]) -> Option<Expr> {
        let plain = body.rewrite(&|e| match e {
            Expr::Call(f @ (Func::Max | Func::Min), v) if v.len() == 2 => {
                let gap = call(Func::Abs, vec![sub(&v[0], &v[1])]);
                let sum = add(&v[0], &v[1]);
                Some(div(&if *f == Func::Max { add(&sum, &gap) } else { sub(&sum, &gap) }, &num(2.0)))
            }
            _ => None,
        });
        let found = std::cell::RefCell::new(None);
        plain.rewrite(&|e| {
            if let Expr::Call(Func::Abs, v) = e {
                if v[0].uses_var(x) && found.borrow().is_none() {
                    *found.borrow_mut() = Some(v[0].clone());
                }
            }
            None
        });
        let u = found.into_inner()?;
        let (a, b) = self.linear(&u, x)?;
        let root = div(&neg(&b), &num(a));
        let free: Vec<String> = letters(&root).into_iter().filter(|n| !self.sheet.params.contains_key(n)).collect();
        // 折れる点が、外側の文字のどの値でも範囲の中にあるか（1 次式なので、端で確かめる）
        let [(y, from, to)] = outer else { return None };
        if free.as_slice() != [y.clone()] || self.linear(&root, y).is_none() {
            return None;
        }
        let (l, h) = (self.number(lo)?, self.number(hi)?);
        let ends = [self.at(&root, y, *from)?, self.at(&root, y, *to)?];
        if !ends.iter().all(|r| *r >= l - 1e-12 && *r <= h + 1e-12) {
            return None;
        }
        let side = |plus: bool| plain.rewrite(&|e| (*e == call(Func::Abs, vec![u.clone()])).then(|| if plus { u.clone() } else { neg(&u) }));
        let one = |lo: &Expr, hi: &Expr, plus: bool| {
            let b = side(plus);
            self.bent(x, lo, hi, &b, outer).unwrap_or_else(|| binder("int", x, lo, hi, &b))
        };
        // 分けた範囲の端にも文字が入るので、2 つ目の折れ目は今までの道に任せる
        Some(add(&one(lo, &root, a < 0.0), &one(&root, hi, a > 0.0)))
    }

    /// 内側の積分 $\int_a^b\frac{N(y)}{p(y)x+q(y)}dx=\frac Np\ln\frac{pb+q}{pa+q}$（分母が、内側の範囲と外側の範囲の中で正のとき）
    fn logarithmic(&self, x: &str, lo: &Expr, hi: &Expr, body: &Expr, outer: &[(String, f64, f64)]) -> Option<Expr> {
        let [(y, from, to)] = outer else { return None };
        let Expr::Bin(BinOp::Div, top, low) = body else { return None };
        if top.uses_var(x) || !low.uses_var(y) {
            return None;
        }
        let c = crate::expand::polynomial_coefficients(low, x)?;
        let [q, p] = c.as_slice() else { return None };
        let (l, h) = (self.number(lo)?, self.number(hi)?);
        if !l.is_finite() || !h.is_finite() || !from.is_finite() || !to.is_finite() || !p.uses_var(y) {
            return None;
        }
        // p・q が y の 1 次式なので、分母の最小は 4 つの角にある。角で 0 でも、内側では正
        if crate::expand::polynomial_coefficients(p, y)?.len() > 2 || crate::expand::polynomial_coefficients(q, y)?.len() > 2 {
            return None;
        }
        let corners: Vec<f64> = [l, h].iter().flat_map(|a| [*from, *to].map(|b| self.number(&crate::bound::put(&crate::bound::put(low, x, &num(*a)), y, &num(b))))).collect::<Option<_>>()?;
        if corners.iter().any(|v| *v < 0.0) || corners.iter().filter(|v| **v == 0.0).count() > 1 {
            return None;
        }
        let ln = |v: &Expr| {
            let at = self.tidy(&crate::bound::put(low, x, v));
            if matches!(at, Expr::Num(v) if v == 1.0) { num(0.0) } else { call(Func::Ln, vec![at]) }
        };
        let gap = match (ln(hi), ln(lo)) {
            (a, Expr::Num(v)) if v == 0.0 => a,
            (Expr::Num(v), b) if v == 0.0 => neg(&b),
            (a, b) => sub(&a, &b),
        };
        Some(div(&mul(top, &gap), p))
    }

    /// 段のある関数の積分
    fn stepped(&mut self, x: &str, lo: &Expr, hi: &Expr, body: &Expr) -> Option<Expr> {
        let floor = |u: &Expr| call(Func::Floor, vec![u.clone()]);
        // {u}=u−⌊u⌋・⌈u⌉=−⌊−u⌋
        let body = &body.rewrite(&|e| match e {
            Expr::Op { op, args } if op == "fracpart" && args.len() == 1 => Some(sub(&args[0], &floor(&args[0]))),
            _ => None,
        });
        let found = std::cell::RefCell::new(Vec::<Expr>::new());
        body.rewrite(&|e| {
            if let Expr::Call(Func::Floor, v) = e {
                if v[0].uses_var(x) && !found.borrow().contains(&v[0]) {
                    found.borrow_mut().push(v[0].clone());
                }
            }
            None
        });
        let found = found.into_inner();
        let [u] = found.as_slice() else { return None };
        let var = Expr::Var(x.into());
        let with = |k: &Expr| body.rewrite(&|e| matches!(e, Expr::Call(Func::Floor, v) if v[0] == *u).then(|| k.clone()));
        let (l, h) = (self.number(lo), self.number(hi));
        // ⌊1/x⌋ は、x = 1/t と置く
        if let (Some(l), Some(h)) = (l, h) {
            if self.same(u, &div(&num(1.0), &var)) && l >= 0.0 && h > l {
                let inside = crate::bound::put(body, x, &div(&num(1.0), &var));
                let whole = div(&inside, &pow(&var, &num(2.0)));
                // ⌊1/(1/t)⌋ = ⌊t⌋
                let whole = whole.rewrite(&|e| matches!(e, Expr::Call(Func::Floor, _)).then(|| floor(&var)));
                let far = if l == 0.0 { infinity() } else { div(&num(1.0), lo) };
                return self.stepped(x, &self.tidy(&div(&num(1.0), hi)), &far, &whole);
            }
        }
        let k = "k".to_string();
        if x == "k" || body.uses_var("k") {
            return None;
        }
        let kv = Expr::Var(k.clone());
        if *u == var {
            // 端が文字の n: 0 以上の整数から n まで
            if let (Some(l), None, Expr::Var(n)) = (l, h, hi) {
                if l.fract() == 0.0 && matches!(n.as_str(), "n" | "m" | "N") {
                    let piece = binder("int", x, &kv, &add(&kv, &num(1.0)), &with(&kv));
                    return Some(binder("sum", &k, lo, &sub(hi, &num(1.0)), &piece));
                }
                return None;
            }
            if let (Some(l), Some(f64::INFINITY)) = (l, h) {
                return (l == 0.0 || l == 1.0).then(|| self.endless(x, l, body, &var)).flatten();
            }
        }
        // 数の範囲: 変わる点で分ける
        let (l, h) = (l?, h?);
        if !l.is_finite() || !h.is_finite() || h <= l {
            return None;
        }
        let back = self.inverse(u, x, l)?;
        let (p, q) = (self.at(u, x, l)?, self.at(u, x, h)?);
        let up = q > p;
        let (small, large) = (p.min(q), p.max(q));
        let range: Vec<f64> = ((small + 1e-9).ceil() as i64..=(large - 1e-9).floor() as i64).map(|v| v as f64).collect();
        if range.len() > 400 {
            return None;
        }
        let mut points: Vec<Expr> = range.iter().map(|v| back(&num(*v))).collect();
        if !up {
            points.reverse();
        }
        let ends: Vec<Expr> = std::iter::once(lo.clone()).chain(points).chain([hi.clone()]).collect();
        let mut out = num(0.0);
        for w in ends.windows(2) {
            let mid = (self.number(&w[0])? + self.number(&w[1])?) / 2.0;
            let level = self.at(u, x, mid)?.floor();
            out = add(&out, &binder("int", x, &w[0], &w[1], &with(&num(level))));
        }
        Some(out)
    }

    /// 単調な $u(x)=cx^m+d$ の逆
    fn inverse(&self, u: &Expr, x: &str, lo: f64) -> Option<Box<dyn Fn(&Expr) -> Expr>> {
        if matches!(u, Expr::Call(Func::Sqrt, v) if matches!(&v[0], Expr::Var(n) if n == x)) && lo >= 0.0 {
            return Some(Box::new(|v| pow(v, &num(2.0))));
        }
        let c = crate::expand::polynomial_coefficients(u, x)?;
        let m = c.len() - 1;
        if m == 0 || m > 4 || c[1..m].iter().any(|e| self.number(e) != Some(0.0)) || m % 2 == 0 && lo < 0.0 {
            return None;
        }
        let (a, d) = (c[m].clone(), c[0].clone());
        self.number(&a).filter(|a| *a != 0.0)?;
        self.number(&d)?;
        Some(Box::new(move |v| {
            let inside = div(&sub(v, &d), &a);
            match m { 1 => inside, 2 => call(Func::Sqrt, vec![inside]), m => pow(&inside, &div(&num(1.0), &num(m as f64))) }
        }))
    }

    /// $\int_0^\infty$・$\int_1^\infty$ の、$\lfloor x\rfloor$ の 1 次式
    fn endless(&mut self, x: &str, lo: f64, body: &Expr, var: &Expr) -> Option<Expr> {
        let step = call(Func::Floor, vec![var.clone()]);
        let with = |v: &Expr| body.rewrite(&|e| (*e == step).then(|| v.clone()));
        // 中身 = A(x)⌊x⌋ + B(x)
        let b = self.tidy(&with(&num(0.0)));
        let a = self.tidy(&sub(&with(&num(1.0)), &with(&num(0.0))));
        if !self.same(&sub(&with(&num(5.0)), &b), &mul(&num(5.0), &a)) {
            return None;
        }
        let k = Expr::Var("k".into());
        // A ≥ 0 か（大きい x の標本と、形で: べき・指数）
        let sign = (1..40).map(|j| self.at(&a, x, 0.5 + f64::from(j) * 0.7)).collect::<Option<Vec<f64>>>()?;
        let (up, down) = (sign.iter().all(|v| *v >= 0.0), sign.iter().all(|v| *v <= 0.0));
        let pure = |e: &Expr| {
            // c x^{-s} の s と c
            let c = self.at(e, x, 1.0)?;
            let s = -(self.at(e, x, 2.0)?.abs() / c.abs()).log2();
            let s = (s * 2.0).round() / 2.0;
            let front = self.tidy(&crate::bound::put(e, x, &num(1.0)));
            self.same(e, &mul(&front, &pow(var, &num(-s)))).then_some((front, s))
        };
        // {x}/x^a
        if let (Some((ca, sa)), Some((cb, sb))) = (pure(&a), pure(&b)) {
            if lo == 1.0 && sb == sa - 1.0 && self.same(&cb, &neg(&ca)) && sa > 1.0 {
                self.notes.push("小数部分の積分は、区間 [k, k+1] ごとの和から".into());
                let s = sa - 1.0;
                let value = if s == 1.0 { sub(&num(1.0), &Expr::Const(Constant::EulerGamma)) } else { sub(&div(&num(1.0), &num(s - 1.0)), &div(&call(Func::Zeta, vec![num(s)]), &num(s))) };
                return Some(mul(&cb, &value));
            }
        }
        let known = pure(&a).is_some_and(|(_, s)| s > 2.0) || {
            // c·p(x)e^{-rx}
            let t = text(&a)?;
            t.contains("(e)^") || t.contains("exp(")
        };
        if !(up || down) || !known {
            return None;
        }
        self.notes.push("⌊x⌋ は、k ≤ x となる自然数 k の個数なので、∫⌊x⌋g(x)dx = Σₖ ∫_k^∞ g(x)dx".into());
        let tail = self.worked(&binder("int", x, &k, &infinity(), &a))?;
        let sum = binder("sum", "k", &num(1.0), &infinity(), &tail);
        let rest = if self.same(&b, &num(0.0)) { num(0.0) } else { binder("int", x, &num(lo), &infinity(), &b) };
        Some(add(&sum, &rest))
    }

    fn tidy(&self, e: &Expr) -> Expr {
        let Ok((t, a)) = vanish::expr_with(e, self.sheet.params, &letters(e)) else { return e.clone() };
        parse_with(&crate::exact::latex::to_engine(&vanish::simple(&t, &a)), &[]).unwrap_or_else(|_| e.clone())
    }

    /// 文字 k（正）の入った積分を、閉じた形に
    fn worked(&self, e: &Expr) -> Option<Expr> {
        let ask = crate::judge::families::Ask {
            positive: &|e| (1..5).all(|k| self.at(e, "k", f64::from(k)).is_some_and(|v| v > 0.0)),
            nonzero: &|e| (1..5).all(|k| self.at(e, "k", f64::from(k)).is_some_and(|v| v != 0.0)),
            real: &|_| true,
            same: &|a, b| self.same(a, b),
            counts: &|e| matches!(e, Expr::Var(n) if n == "k") || matches!(e, Expr::Num(v) if *v >= 0.0 && v.fract() == 0.0),
            nonnegative: &|e| (1..5).all(|k| self.at(e, "k", f64::from(k)).is_some_and(|v| v >= 0.0)),
        };
        if let Some(v) = crate::judge::families::closed(e, &ask) {
            return Some(v);
        }
        // c x^{-s} の ∫_k^∞ = c k^{1−s}/(s−1)
        let Expr::Binder { var, body, args, .. } = e else { return None };
        let x = Expr::Var(var.clone());
        let c = self.at(body, var, 1.0)?;
        let s = ((self.at(body, var, 2.0)? / c).abs().log2() * -2.0).round() / 2.0;
        let front = self.tidy(&crate::bound::put(body, var, &num(1.0)));
        (s > 1.0 && self.same(body, &mul(&front, &pow(&x, &num(-s))))).then(|| div(&mul(&front, &pow(&args[0], &num(1.0 - s))), &num(s - 1.0)))
    }

    /// 式の中の積分を、外側から順に
    fn go(&mut self, e: &Expr, outer: &[(String, f64, f64)], hit: &mut bool) -> Expr {
        match e {
            Expr::Binder { op, var, args, body } if op == "int" && args.len() == 2 => {
                let (lo, hi) = (&args[0], &args[1]);
                if let Some(new) = self.bent(var, lo, hi, body, outer).or_else(|| self.logarithmic(var, lo, hi, body, outer)).or_else(|| self.stepped(var, lo, hi, body)) {
                    *hit = true;
                    return new;
                }
                let mut next = outer.to_vec();
                if let (Some(l), Some(h)) = (self.number(lo), self.number(hi)) {
                    next.push((var.clone(), l, h));
                }
                let inner = self.go(body, &next, hit);
                binder("int", var, lo, hi, &inner)
            }
            Expr::Neg(a) => neg(&self.go(a, outer, hit)),
            Expr::Bin(op, a, b) => Expr::Bin(*op, Box::new(self.go(a, outer, hit)), Box::new(self.go(b, outer, hit))),
            _ => e.clone(),
        }
    }
}

pub(crate) fn read(line: &str, sheet: &Sheet, notes: &mut Vec<String>) -> Read {
    let t = line.trim();
    // 行の頭の ∀ は、そのまま前に残す
    let mut heads = 0;
    while let Some(rest) = t[heads..].trim_start().strip_prefix("@forall").filter(|r| r.starts_with('(')) {
        let Some(end) = matching(rest) else { return Ok(None) };
        heads = t.len() - rest.len() + end + 1;
        // 閉じる括弧の種類が違う、書きかけの行
        if !t.is_char_boundary(heads) {
            return Ok(None);
        }
    }
    if heads > 0 {
        let (head, body) = t.split_at(heads);
        let bent = ["floor", "ceil", "@fracpart"].iter().any(|w| body.contains(w)) && body.contains("@int(") && !body.contains(['∈', '⇒', '⇔', '⦃', '⟦', '∧', ';', '\'']);
        return Ok(if bent { crate::derivatives::with_definitions(sheet, || split(body.trim(), sheet, notes)).map(|b| format!("{head} ({b})")) } else { None });
    }
    if !t.contains('=') || t.contains(['∈', '⇒', '⇔', '⦃', '⟦', '∧', ';']) {
        return Ok(None);
    }
    // オイラーの定数 γ
    let euler = gamma(t, sheet);
    let base = euler.as_deref().unwrap_or(t);
    let bent = base.contains("@int(") && (["abs(", "max", "min", "floor", "ceil", "@fracpart"].iter().any(|w| base.contains(w)) || base.matches("@int(").count() > 1);
    let new = if bent { crate::derivatives::with_definitions(sheet, || split(base, sheet, notes)) } else { None };
    if euler.is_some() && (new.is_some() || base.contains("@int(") || base.contains("@sum(") || base.contains("psi") || base.contains("digamma")) {
        notes.push("γ はオイラーの定数と読みました".into());
    }
    Ok(new.or_else(|| euler.filter(|e| ["@int(", "@sum(", "psi", "digamma", "@lim(", "gamma '(", "gamma'("].iter().any(|w| e.contains(w)))))
}

fn split(t: &str, sheet: &Sheet, notes: &mut Vec<String>) -> Option<String> {
    let sides = crate::views::set_of_sets::split(t, |c| c == '=');
    if sides.len() < 2 || t.contains(['<', '>', '≤', '≥', '≠']) {
        return None;
    }
    let mut c = Cut { sheet, notes: Vec::new() };
    let mut hit = false;
    let out: Vec<String> = sides.iter().map(|s| {
        if !s.contains("@int(") {
            return Some(s.trim().to_string());
        }
        // 決めた関数を使う行は、今までの道で
        let e = parse_with(s, &crate::expand::names()).ok()?;
        let known = std::cell::Cell::new(true);
        e.rewrite(&|x| {
            known.set(known.get() && !matches!(x, Expr::Apply { .. } | Expr::Prime { .. } | Expr::Index { .. }));
            None
        });
        if !known.get() {
            return None;
        }
        let before = hit;
        let new = c.go(&e, &[], &mut hit);
        if hit == before { Some(s.trim().to_string()) } else { text(&new) }
    }).collect::<Option<_>>()?;
    if !hit {
        return None;
    }
    notes.extend(c.notes);
    Some(out.join("="))
}

/// 決めていない $\gamma$ を、オイラーの定数の名前に。$\gamma(t)$・$\gamma_n$ は読まない
fn gamma(t: &str, sheet: &Sheet) -> Option<String> {
    if !t.contains("gamma") || sheet.lines.iter().filter(|l| l.trim() != t).any(|l| l.trim_start().trim_start_matches('{').starts_with("gamma") && l.contains('=')) || sheet.params.contains_key("gamma") {
        return None;
    }
    let s = crate::generic::Scan::new(t)?;
    let uses: Vec<usize> = s.uses("gamma").collect();
    // ガンマ関数 Γ(…)・Γ'(…) は、そのまま
    let uses: Vec<usize> = uses.into_iter().filter(|k| !matches!(s.tok(k + 1), Some(crate::parser::Tok::LParen | crate::parser::Tok::Sub | crate::parser::Tok::Prime))).collect();
    if uses.is_empty() {
        return None;
    }
    // ほかのギリシャ文字と並ぶ γ（α+β+γ）は、ふつうの文字
    if s.names().iter().any(|n| matches!(n.as_str(), "alpha" | "beta" | "delta")) {
        return None;
    }
    let (mut out, mut from) = (String::new(), 0);
    for k in uses {
        out += &s.chars(from, s.start(k));
        out += " eulergamma ";
        from = s.end(k);
    }
    Some(out + &s.chars(from, s.len()))
}

// ---- 文字の入った集合の長さ ----

/// 番号で並べた区間の和 $\mu(\bigcup_n[a_n,b_n])$ と、文字の入った条件の集合 $\mu(\{x\mid x^2<a\})$ を、式に
pub(crate) fn lengths(line: &str, sheet: &Sheet, notes: &mut Vec<String>) -> Read {
    let t = line.trim();
    if !(t.contains("{length}") || super::any_sets::MEASURES.iter().any(|m| t.contains(m))) || !(t.contains("@bigcup(") || t.contains('⦃')) {
        return Ok(None);
    }
    // 長さ {length}(…) は、μ を先に読んだ段（letter_measures.rs）の書き方
    Ok(super::any_sets::MEASURES.iter().chain([&"{length}"]).find_map(|m| {
        let plain = m.trim_matches(['{', '}']);
        if sheet.params.contains_key(plain) || crate::derivatives::taken(sheet, plain) || sheet.lines.iter().any(|l| l.trim() != t && l.trim_start().starts_with(m) && l.contains('=')) {
            return None;
        }
        let (text, inside) = super::any_sets::lifted(t, m, 0)?;
        if inside.is_empty() {
            return None;
        }
        let values: Vec<String> = inside.iter().map(|i| union(i, sheet).or_else(|| level(i, t, sheet))).collect::<Option<_>>()?;
        if *m != "{length}" {
            notes.push("μ は長さ（決めた行が無いので）".into());
        }
        // ∀a>0 μ({|x|>a})=∞
        if values.iter().any(|v| v == "∞") {
            let plain = text.chars().filter(|c| !c.is_whitespace()).collect::<String>();
            let end = plain.rfind(')').filter(|_| plain.starts_with("@forall")).map_or(0, |k| k + 1);
            return match &plain[end..] {
                "{hat_q9000}=∞" => super::inner_products::told("成り立つ（真）。集合は限りなく長い区間を含みます".into()),
                "{hat_q9000}<∞" => super::inner_products::told("成り立たない（偽）。集合は限りなく長い区間を含みます".into()),
                _ => None,
            };
        }
        Some(values.iter().enumerate().fold(text, |s, (k, v)| s.replace(&format!("{{hat_q{}}}", 9000 + k), &format!("({v})"))))
    }))
}

fn union(s: &str, sheet: &Sheet) -> Option<String> {
    let rest = s.trim().strip_prefix("@bigcup")?;
    let end = matching(rest)?;
    let (n, range) = rest[1..end].split_once(';')?;
    let n = n.trim();
    let range = range.trim();
    let from = if range == "⊤" { "1" } else { range.strip_suffix(&format!("<={n}<=∞"))? };
    let own = rest[end + 1..].trim();
    // A_n を決めた行 A_(n)=[…]
    let row = own.strip_suffix(&format!("_({n})")).and_then(|a| sheet.lines.iter().filter_map(|l| l.split_once('=')).find(|(h, _)| h.trim() == own && a.len() == 1)).map(|p| p.1.trim().to_string());
    if row.is_some() {
        crate::derivatives::remember(vec![own[..1].to_string()]);
    }
    let inner = row.as_deref().unwrap_or(own);
    if !inner.starts_with(['[', '(']) || !inner.ends_with([']', ')']) {
        return None;
    }
    let inner = inner.get(1..inner.len() - 1)?;
    let parts = crate::views::set_of_sets::split(inner, |c| c == ',');
    let parts = if parts.len() == 2 { parts } else { return None };
    let (a, b) = (parts[0].trim(), parts[1].trim());
    let scan = crate::generic::Scan::new(a)?;
    if scan.uses(n).next().is_none() {
        return None;
    }
    let next = crate::basis::replaced(a, n, &format!("({n}+1)"))?;
    let first: f64 = from.trim().parse().ok()?;
    // 隣り合う区間が重ならず、右へ進む
    let holds = |claim: &str| super::inner_products::judged(&format!("@forall({n}∈ℕ) {claim}"), sheet) == Some(true);
    (first >= 0.0 && holds(&format!("(({a})<=({b}))")) && holds(&format!("(({b})<=({next}))"))).then(|| format!("@sum({n},{from},∞) (({b})-({a}))"))
}

/// $\{x\mid px^2+qx+r<0\}$・$\{|u|<c\}$ の長さ
fn level(s: &str, line: &str, sheet: &Sheet) -> Option<String> {
    let inner = s.trim().strip_prefix('⦃')?.strip_suffix('⦄')?;
    let parts = crate::views::set_of_sets::split(inner, |c| c == '∣');
    let cond = match parts.as_slice() {
        [c] => c.trim().to_string(),
        [v, c] if v.trim() == "x" || v.trim() == "x∈ℝ" => {
            let all: Vec<&str> = crate::views::set_of_sets::split(c, |c| c == '∧').into_iter().map(crate::views::set_of_sets::bare).collect();
            let rest: Vec<&&str> = all.iter().filter(|p| p.replace(' ', "") != "x∈ℝ").collect();
            let [one] = rest.as_slice() else { return None };
            one.to_string()
        }
        _ => return None,
    };
    let (l, sign, r) = super::inner_products::relation(&cond)?;
    if sign == '=' {
        return None;
    }
    let (l, r) = (parse_with(&l, &[]).ok()?, parse_with(&r, &[]).ok()?);
    // 文字が無ければ、今までの道で
    if letters(&l).iter().chain(&letters(&r)).all(|n| n == "x" || sheet.params.contains_key(n)) {
        return None;
    }
    // 大きい側・小さい側の絶対値は 2 乗に
    let c = Cut { sheet, notes: Vec::new() };
    let square = |e: &Expr| matches!(e, Expr::Call(Func::Abs, _));
    let heads = || {
        // 行の頭の ∀
        let mut out = String::new();
        let mut rest = line;
        while let Some(t) = rest.trim_start().strip_prefix("@forall").filter(|r| r.starts_with('(')) {
            let end = matching(t)?;
            out += &format!("@forall{} ", t.get(..=end)?);
            rest = &t[end + 1..];
        }
        Some(out)
    };
    let heads = heads()?;
    let holds = |claim: &str| super::inner_products::judged(&format!("{heads}({claim})"), sheet) == Some(true);
    let (p, q) = match (square(&l), square(&r)) {
        // |u| < c（c ≥ 0）・c < |u|
        (true, false) | (false, true) => {
            let (u, other) = if square(&l) { (&l, &r) } else { (&r, &l) };
            if other.uses_var("x") || !holds(&format!("0<=({})", text(other)?)) {
                return None;
            }
            let Expr::Call(_, v) = u else { return None };
            let (a, b) = (pow(&v[0], &num(2.0)), pow(other, &num(2.0)));
            if square(&l) { (a, b) } else { (b, a) }
        }
        (false, false) => (l, r),
        _ => return None,
    };
    let gap = sub(&p, &q);
    let k = crate::expand::polynomial_coefficients(&gap, "x")?;
    let [r, q, p] = k.as_slice() else { return None };
    let lead = c.number(p)?;
    if lead < 0.0 {
        // 外側は、長さ ∞
        return Some("∞".into());
    }
    let d = c.tidy(&sub(&pow(q, &num(2.0)), &mul(&num(4.0), &mul(p, r))));
    let d = text(&d)?;
    let d = if holds(&format!("0<=({d})")) { d } else { format!("max({d},0)") };
    Some(format!("sqrt({d})/({})", text(p)?))
}

// ---- 番号の違いの条件 ----

/// 上の行 $m\ne n$ の下の $\int_{-\pi}^\pi\cos mx\cos nx\,dx=0$: 違う自然数 $m,n$ のどれでも
pub(crate) fn unequal(line: &str, sheet: &Sheet, notes: &mut Vec<String>) -> Read {
    let t = line.trim();
    if !t.contains('=') || !(t.contains("@int(") || t.contains("@sum(")) || t.contains(['⇒', '⇔', '∈', '≠', ';', '⟦', '⦃']) || t.contains("@forall") {
        return Ok(None);
    }
    let Some(names) = crate::generic::Scan::new(t).map(|s| s.names()) else { return Ok(None) };
    let letter = |n: &str| matches!(n, "m" | "n" | "k" | "l" | "j") && names.iter().any(|m| m == n) && !sheet.params.contains_key(n);
    for l in sheet.lines.iter().filter(|l| l.trim() != t) {
        let Some((a, b)) = l.split_once('≠').map(|(a, b)| (a.trim(), b.trim())) else { continue };
        if !letter(a) || !letter(b) || a == b {
            continue;
        }
        // 番号の付いた特殊関数の積分は、special_rules が読む（文字の番号のままの数値の計算は遅い）
        if t.contains("_(") {
            return Ok(None);
        }
        // $m,n\in\mathbb Z$ の行があれば整数（$m=-n$ が残る）
        let range = |n: &str| sheet.lines.iter().filter_map(|l| super::whole_claims::ranged(l.trim())).find(|r| r.0.iter().any(|m| m == n)).map_or("ℕ", |r| r.1);
        let (of_a, of_b) = (range(a), range(b));
        if !matches!((of_a, of_b), ("ℕ" | "ℤ", "ℕ" | "ℤ")) {
            return Ok(None);
        }
        let whole = format!("@forall({a}∈{of_a}) @forall({b}∈{of_b}) ({a}≠{b}⇒{t})");
        if let Some(v) = super::inner_products::judged(&whole, sheet) {
            notes.push("上の行を条件にしました".into());
            let said = if v { "成り立つ（真）。違う" } else { "成り立たない（偽）。違う" };
            let kind = if of_a == "ℕ" && of_b == "ℕ" { "自然数" } else { "整数" };
            return Ok(super::inner_products::told(format!("{said}{kind} {a}・{b} の{}", if v { "どの組でも" } else { "組で、成り立たないものがあります" })));
        }
    }
    Ok(None)
}

/// 上の行 $-\pi<x<\pi$ の下の、級数・積分の等式 $x=2\sum\frac{(-1)^{n+1}}n\sin nx$: その範囲のどの x でも
pub(crate) fn ranged(line: &str, sheet: &Sheet, notes: &mut Vec<String>) -> Read {
    let t = line.trim();
    if !t.contains('=') || !(t.contains("@sum(") || t.contains("@int(")) || t.contains(['⇒', '⇔', '∈', '≠', ';', '⟦', '⦃', '<', '>']) || t.contains("@forall") {
        return Ok(None);
    }
    let end = sheet.lines.iter().position(|l| l.trim() == t).unwrap_or(sheet.lines.len());
    for l in sheet.lines[..end].iter().rev() {
        let s = l.replace("<=", "≤");
        let parts: Vec<&str> = s.split(['<', '≤']).collect();
        let [a, x, b] = parts.as_slice() else { continue };
        let x = x.trim();
        let plain = |t: &str| crate::generic::Scan::new(t).is_some_and(|s| s.names().iter().all(|n| n == "pi"));
        if !matches!(x, "x" | "t" | "theta") || !plain(a) || !plain(b) || crate::generic::Scan::new(t).is_none_or(|s| s.uses(x).next().is_none()) {
            continue;
        }
        let signs: Vec<char> = s.chars().filter(|c| matches!(c, '<' | '≤')).collect();
        let range = format!("{}{},{}{}", if signs[0] == '<' { '(' } else { '[' }, a.trim(), b.trim(), if signs[1] == '<' { ')' } else { ']' });
        if let Some(v) = super::inner_products::judged(&format!("@forall({x}∈{range}) {t}"), sheet) {
            notes.push("上の行を条件にしました".into());
            return Ok(super::inner_products::told(if v { format!("成り立つ（真）。{} のどの {x} でも", l.trim()) } else { format!("成り立たない（偽）。{} の範囲に、等しくない {x} があります", l.trim()) }));
        }
    }
    Ok(None)
}

// ---- L^p に入るか ----

/// 式のまま書いた $\frac1{\sqrt x}\in L^2(0,1)$ を、定義の積分 $\int_0^1|f|^2dx<\infty$ に。文字の指数の包含 $L^q([0,1])\subset L^p([0,1])$ は、条件 $p<q$ から
pub(crate) fn members(line: &str, sheet: &Sheet, notes: &mut Vec<String>) -> Read {
    let t = line.trim();
    if !t.contains("L^(") || t.contains(['∧', '∨', '⇔', '∀']) || crate::derivatives::taken(sheet, "L") {
        return Ok(None);
    }
    Ok(inclusion(t, sheet, notes).or_else(|| member(t, sheet, notes)))
}

/// `L^(p)(D)` の指数と範囲
fn space(t: &str) -> Option<(String, String)> {
    let r = t.trim().strip_prefix("L^")?;
    let end = matching(r)?;
    let p = r[1..end].trim().to_string();
    let d = r[end + 1..].trim();
    let d = match d {
        "" | "(ℝ)" => "(-∞,∞)".to_string(),
        _ => {
            let bare = d.strip_prefix('(').and_then(|x| x.strip_suffix(')')).map(str::trim).filter(|x| x.starts_with(['[', '(']));
            bare.unwrap_or(d).to_string()
        }
    };
    Some((p, d))
}

/// 項を式で書いた数列のノルム $\left\lVert\left(\frac1n\right)_{n\ge1}\right\rVert_{\ell^2}$ を、定義の級数に
pub(crate) fn sequence_norm(line: &str, _: &Sheet, notes: &mut Vec<String>) -> Read {
    let t = line.trim();
    let Some(at) = t.find("@lpnorm(").filter(|_| t.contains("{ell}")) else { return Ok(None) };
    let found = (|| {
        let open = at + "@lpnorm".len();
        let end = matching(&t[open..])? + open;
        let parts = crate::views::set_of_sets::split(&t[open + 1..end], |c| c == ',');
        let [a, space] = parts.as_slice() else { return None };
        let p = space.trim().strip_prefix("{ell}")?.trim().strip_prefix("^(")?.strip_suffix(')')?.trim().to_string();
        let a = crate::views::set_of_sets::bare(a).trim();
        let s = crate::generic::Scan::new(a)?;
        if s.len_tokens() == 1 || s.names() != ["n".to_string()] || p.parse::<u32>().is_err() {
            return None;
        }
        Some(format!("{}((@sum(n,1,∞) (abs({a})^({p})))^(1/({p}))){}", &t[..at], &t[end + 1..]))
    })();
    if found.is_some() {
        notes.push("数列の番号 n は 1 から".into());
    }
    Ok(found)
}

fn member(t: &str, sheet: &Sheet, notes: &mut Vec<String>) -> Option<String> {
    let (f, rest, denied) = t.split_once('∈').map(|(a, b)| (a, b, false)).or_else(|| t.split_once('∉').map(|(a, b)| (a, b, true)))?;
    let (p, d) = space(rest)?;
    let f = f.trim();
    // 名前 1 つなら、今までの道
    let scan = crate::generic::Scan::new(f)?;
    if scan.len_tokens() == 1 || !scan.names().iter().all(|n| n == "x" || sheet.params.contains_key(n)) || !scan.names().iter().any(|n| n == "x") || f.contains([',', '⦃', '⟦']) {
        return None;
    }
    let inner = d.get(1..d.len().checked_sub(1)?)?;
    let parts = crate::views::set_of_sets::split(inner, |c| c == ',');
    let [lo, hi] = parts.as_slice() else { return None };
    let goal = if denied { "=∞" } else { "<∞" };
    if p == "∞" {
        notes.push("L^∞ の定義: |f| の上限が有限か".into());
        return Some(format!("@sup(x∈{d}) abs({f}){goal}"));
    }
    notes.push(format!("L^p の定義（p = {p}）: |f|^p の積分が有限か"));
    Some(format!("@int(x,{},{})(abs({f})^({p})){goal}", lo.trim(), hi.trim()))
}

fn inclusion(t: &str, sheet: &Sheet, notes: &mut Vec<String>) -> Option<String> {
    let parts = crate::views::set_of_sets::split(t, |c| c == '⇒');
    let (given, last) = match parts.as_slice() {
        [c] => (Vec::new(), *c),
        [g, c] => (vec![g.to_string()], *c),
        _ => return None,
    };
    let (a, b) = last.split_once(['⊂', '⊆'])?;
    let ((p, d), (q, e)) = (space(a)?, space(b)?);
    let letter = |s: &str| matches!(s, "p" | "q" | "r" | "s") && !sheet.params.contains_key(s);
    if d != e || !(letter(&p) || letter(&q)) {
        return None;
    }
    // 条件の行 1≤p<q
    let mut facts = given;
    for l in sheet.lines.iter().filter(|l| l.trim() != t) {
        if crate::generic::Scan::new(l).is_some_and(|s| !s.names().is_empty() && s.names().iter().all(|n| letter(n))) && l.contains(['<', '>', '≤', '≥']) {
            facts.push(l.trim().to_string());
            notes.push("上の行を条件にしました".into());
        }
    }
    let heads: String = ["p", "q", "r", "s"].iter().filter(|n| facts.iter().chain([&p, &q]).any(|f| f.contains(**n))).map(|n| format!("@forall({n}∈[1,∞)) ")).collect();
    let under = |claim: &str| {
        let whole = if facts.is_empty() { format!("{heads}({claim})") } else { format!("{heads}({}⇒{claim})", facts.join("∧")) };
        super::inner_products::judged(&whole, sheet) == Some(true)
    };
    let inner = d.get(1..d.len().checked_sub(1)?)?;
    let finite = !inner.contains('∞');
    let larger = under(&format!("{p}>={q}"));
    let smaller = under(&format!("{p}<={q}"));
    super::inner_products::told(match (larger, smaller, finite) {
        (true, true, _) => "成り立つ（真）。同じ空間".into(),
        (true, _, true) => "成り立つ（真）。長さが有限の範囲では、指数の大きい L^p が小さい方に含まれます（ヘルダーの不等式）".into(),
        (_, true, _) => "成り立たない（偽）。反例: 範囲の端の近くで |x − c|^(−1/s)（s は 2 つの指数の間）のように大きくなる関数".into(),
        (true, _, false) => "成り立たない（偽）。長さが ∞ の範囲では、遠くでゆっくり減る関数が反例です".into(),
        _ => return None,
    })
}

/// ノルムを定義した行 $\lVert f\rVert_p=\left(\int_0^1|f(x)|^pdx\right)^{1/p}$ があれば、ほかの行の $\lVert\cdot\rVert_2$ もその範囲で
pub(crate) fn defined_norm(line: &str, sheet: &Sheet, notes: &mut Vec<String>) -> Read {
    let t = line.trim();
    if !t.contains("@lpnorm(") {
        return Ok(None);
    }
    let range = sheet.lines.iter().filter(|l| l.trim() != t).find_map(|l| {
        let (h, r) = l.split_once('=')?;
        let inside = h.trim().strip_prefix("@lpnorm(")?.strip_suffix(')')?;
        let (f, _) = inside.split_once(',')?;
        let at = r.find("@int(")?;
        let end = matching(&r[at + 4..])? + at + 4;
        let parts = crate::views::set_of_sets::split(&r[at + 5..end], |c| c == ',');
        let [x, a, b] = parts.as_slice() else { return None };
        (f.trim().len() == 1 && r[end..].contains(&format!("{}({})", f.trim(), x.trim()))).then(|| format!("[{},{}]", a.trim(), b.trim()))
    });
    let Some(range) = range.filter(|r| !r.contains('∞')) else { return Ok(None) };
    let mut out = String::new();
    let mut at = 0;
    while let Some(k) = t[at..].find("@lpnorm(").map(|k| k + at) {
        let open = k + "@lpnorm".len();
        let Some(end) = matching(&t[open..]).map(|e| e + open) else { return Ok(None) };
        out += &format!("{}@lpnormon({},{range})", &t[at..k], &t[open + 1..end]);
        at = end + 1;
    }
    notes.push(format!("ノルムは、決めた行のとおり {range} の上の積分で"));
    Ok(Some(out + &t[at..]))
}
