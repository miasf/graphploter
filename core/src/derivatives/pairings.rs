//! フーリエ変換で保たれる内積: $\int\lvert f\rvert^2dx=\int\lvert\hat f\rvert^2d\xi$・$\int f\bar g\,dx=\frac1{2\pi}\int\hat f\,\overline{\hat g}\,d\omega$・
//! $\lVert f\rVert_2=\lVert\hat f\rVert_2$・$\int\lvert f'\rvert^2dx=\int(2\pi\xi)^2\lvert\hat f\rvert^2d\xi$。
//!
//! 変換の約束 $\hat f(\omega)=A\int f(x)e^{ir x\omega}dx$ のとき $\int f\bar g\,dx=\frac{|r|}{2\pi A^2}\int\hat f\,\overline{\hat g}\,d\omega$ なので、
//! 両辺を $\int c(\omega)\hat f\,\overline{\hat g}\,d\omega$ の形にそろえ、関数の組ごとの $c(\omega)$ を比べる。
//! [`super::transforms`] が、変換の約束と決めていない関数の名前を渡す

use super::transforms::{abs, add, div, factors, mul, num, pow, uses, var, Calc};
use crate::exact::vanish::Zero;
use crate::functions::Func;
use crate::parser::{parse_with, BinOp, Constant, Expr};

const W: &str = "hat_w0";

/// 変換の約束: $r$（$\kappa=ir$）と $A$
#[derive(Clone)]
struct Rule {
    rate: Expr,
    front: Expr,
}

fn usual() -> [Rule; 3] {
    let two_pi = mul(&num(2.0), &Expr::Const(Constant::Pi));
    [
        Rule { rate: mul(&num(-1.0), &two_pi), front: num(1.0) },
        Rule { rate: num(-1.0), front: num(1.0) },
        Rule { rate: num(-1.0), front: div(&num(1.0), &Expr::Call(Func::Sqrt, vec![two_pi])) },
    ]
}

/// 関数 1 つ: 名前・変換か・微分の回数・共役か
struct One {
    name: String,
    hat: bool,
    order: u32,
    conj: bool,
}

/// $\int c(\omega)\hat f\,\overline{\hat g}\,d\omega$ の組（`both` は共役を書いていない変換どうしの積 $\hat f\hat g$）
type Key = (String, String, bool);

struct Reader<'a> {
    names: &'a [String],
    rule: Rule,
    calc: &'a Calc<'a>,
}

impl Reader<'_> {
    fn one(&self, e: &Expr, x: Option<&str>) -> Option<One> {
        let plain = |n: &str, order: u32| {
            let hat = n.strip_prefix("hat_");
            let name = hat.unwrap_or(n).to_string();
            self.names.contains(&name).then_some(One { name, hat: hat.is_some(), order, conj: false })
        };
        match e {
            Expr::Var(n) if x.is_none() => plain(n, 0),
            Expr::Prime { name, order } if x.is_none() => plain(name, u32::from(*order)),
            Expr::Apply { name, primes, args } => {
                let same = matches!((args.as_slice(), x), ([Expr::Var(v)], Some(x)) if v == x);
                same.then(|| plain(name, u32::from(*primes))).flatten()
            }
            Expr::Call(Func::Conj, v) => self.one(v.first()?, x).map(|o| One { conj: !o.conj, ..o }),
            _ => None,
        }
    }

    /// 2 つの関数の積の積分の組と係数
    fn pair(&self, a: One, b: One, weight: Expr) -> Option<(Key, Expr)> {
        if a.hat != b.hat {
            return None;
        }
        let (a, b) = if a.conj && !b.conj { (b, a) } else { (a, b) };
        if a.hat {
            if a.order + b.order > 0 || a.conj {
                return None;
            }
            return Some(((a.name, b.name, !b.conj), weight));
        }
        if a.conj || uses(&weight, W) {
            return None;
        }
        // 実数値の関数の ∫fg も、共役を付けた積分と同じ
        let two_pi = mul(&num(2.0), &Expr::Const(Constant::Pi));
        let scale = div(&abs(&self.rule.rate), &mul(&two_pi, &pow(&self.rule.front, 2)));
        let i = Expr::Const(Constant::I);
        let d = mul(&mul(&mul(&num(-1.0), &i), &self.rule.rate), &var(W));
        let c = mul(&mul(&i, &self.rule.rate), &var(W));
        let whole = mul(&mul(&weight, &scale), &mul(&pow(&d, a.order), &pow(&c, b.order)));
        Some(((a.name, b.name, false), whole))
    }

    /// $\lVert p\rVert_2$ の p
    fn norm(&self, e: &Expr) -> Option<(Key, Expr)> {
        let Expr::Op { op, args } = e else { return None };
        let inner = match (op.as_str(), args.as_slice()) {
            ("lpnorm", [p, Expr::Num(k)]) if *k == 2.0 => p,
            ("norm", [p]) => p,
            _ => return None,
        };
        let (a, b) = (self.one(inner, None)?, self.one(inner, None)?);
        self.pair(a, One { conj: true, ..b }, num(1.0))
    }

    fn integral(&self, x: &str, body: &Expr) -> Option<(Key, Expr)> {
        let mut list = Vec::new();
        factors(body, &mut list);
        let mut weight = num(1.0);
        let mut found: Vec<One> = Vec::new();
        for f in list {
            if let Some(o) = self.one(f, Some(x)) {
                found.push(o);
                continue;
            }
            if let Expr::Bin(BinOp::Pow, b, p) = f {
                if matches!(**p, Expr::Num(k) if k == 2.0) {
                    let (inner, square) = match &**b {
                        Expr::Call(Func::Abs, v) => (v.first()?, true),
                        b => (b, false),
                    };
                    if let (Some(a), Some(b)) = (self.one(inner, Some(x)), self.one(inner, Some(x))) {
                        found.push(a);
                        found.push(One { conj: square, ..b });
                        continue;
                    }
                }
            }
            let mut v = Vec::new();
            f.collect_vars(&mut v);
            let free = |n: &String| !self.names.contains(n) && !n.starts_with("hat_");
            let plain = std::cell::Cell::new(true);
            f.rewrite(&|e| {
                plain.set(plain.get() && !matches!(e, Expr::Apply { .. } | Expr::Binder { .. }));
                None
            });
            if !v.iter().all(free) || !plain.get() {
                return None;
            }
            weight = mul(&weight, &super::transforms::put(f, x, &var(W)));
        }
        let [a, b] = <[One; 2]>::try_from(found).ok()?;
        self.pair(a, b, weight)
    }

    fn side(&self, e: &Expr, by: &Expr, out: &mut Vec<(Key, Expr)>) -> Option<()> {
        match e {
            Expr::Neg(a) => self.side(a, &mul(&num(-1.0), by), out),
            Expr::Bin(BinOp::Add, a, b) => self.side(a, by, out).and_then(|()| self.side(b, by, out)),
            Expr::Bin(BinOp::Sub, a, b) => self.side(a, by, out).and_then(|()| self.side(b, &mul(&num(-1.0), by), out)),
            Expr::Bin(BinOp::Div, a, b) if self.plain(b) => self.side(a, &div(by, b), out),
            Expr::Bin(BinOp::Mul, a, b) if self.plain(a) => self.side(b, &mul(by, a), out),
            Expr::Bin(BinOp::Mul, a, b) if self.plain(b) => self.side(a, &mul(by, b), out),
            Expr::Bin(BinOp::Pow, a, k) if matches!(**k, Expr::Num(k) if k == 2.0) => {
                let (key, c) = self.norm(a)?;
                out.push((key, mul(by, &c)));
                Some(())
            }
            Expr::Binder { op, var, args, body } if op == "int" => {
                let [from, to] = args.as_slice() else { return None };
                (from.infinity_sign() == Some(-1) && to.infinity_sign() == Some(1)).then_some(())?;
                let (key, c) = self.integral(var, body)?;
                out.push((key, mul(by, &c)));
                Some(())
            }
            Expr::Op { op, args } if op == "dot" => {
                let [a, b] = args.as_slice() else { return None };
                let b = self.one(b, None)?;
                let (key, c) = self.pair(self.one(a, None)?, One { conj: !b.conj, ..b }, num(1.0))?;
                out.push((key, mul(by, &c)));
                Some(())
            }
            _ => None,
        }
    }

    /// 関数・積分の無い係数か
    fn plain(&self, e: &Expr) -> bool {
        let ok = std::cell::Cell::new(true);
        e.rewrite(&|x| {
            ok.set(ok.get() && !matches!(x, Expr::Binder { .. } | Expr::Op { .. } | Expr::Apply { .. } | Expr::Prime { .. }) && !matches!(x, Expr::Var(n) if self.names.contains(n) || n.starts_with("hat_")));
            None
        });
        ok.get()
    }

    /// $c\lVert p\rVert_2$（2 乗していないノルム 1 つ）の 2 乗
    fn squared(&self, e: &Expr) -> Option<(Key, Expr)> {
        let mut list = Vec::new();
        let (top, mut by) = match e {
            Expr::Bin(BinOp::Div, a, b) if self.plain(b) => (&**a, div(&num(1.0), b)),
            _ => (e, num(1.0)),
        };
        factors(top, &mut list);
        let mut found = None;
        for f in list {
            match self.norm(f) {
                Some(p) if found.is_none() => found = Some(p),
                None if self.plain(f) => by = mul(&by, f),
                _ => return None,
            }
        }
        found.map(|(k, c)| (k, mul(&pow(&by, 2), &c)))
    }

    /// 両辺が、どの関数でも同じか
    fn same(&self, l: &Expr, r: &Expr) -> Option<bool> {
        let (mut a, mut b) = (Vec::new(), Vec::new());
        match (self.squared(l), self.squared(r)) {
            (Some(p), Some(q)) => {
                a.push(p);
                b.push(q);
            }
            _ => {
                self.side(l, &num(1.0), &mut a)?;
                self.side(r, &num(1.0), &mut b)?;
            }
        }
        let mut groups: Vec<(Key, Expr)> = Vec::new();
        for (k, c) in a.into_iter().chain(b.into_iter().map(|(k, c)| (k, mul(&num(-1.0), &c)))) {
            match groups.iter_mut().find(|g| g.0 == k) {
                Some(g) => g.1 = add(&g.1, &c),
                None => groups.push((k, c)),
            }
        }
        let mut sure = true;
        for (_, c) in &groups {
            match self.calc.zero(c) {
                Zero::Always(_) => {}
                Zero::Never(..) => return Some(false),
                Zero::Unknown => sure = false,
            }
        }
        sure.then_some(true)
    }
}

/// $\kappa=ir$ の $r$
fn rate(kappa: &Expr) -> Expr {
    mul(&mul(&num(-1.0), &Expr::Const(Constant::I)), kappa)
}

/// ポアソンの和公式 $\sum_nf(n)=\frac1A\sum_k\hat f\left(\frac{2\pi k}{|r|}\right)$
fn poisson(l: &Expr, r: &Expr, names: &[String], rule: &Rule, calc: &Calc) -> Option<bool> {
    // 整数の全体の和: 係数・関数の名前・変換か・番号に掛かる数
    let side = |e: &Expr| -> Option<(Expr, String, bool, Expr)> {
        let mut list = Vec::new();
        factors(e, &mut list);
        let (mut front, mut found) = (num(1.0), None);
        for f in list {
            match f {
                Expr::Binder { op, var: k, args, body } if op == "sum" && found.is_none() => {
                    let [from, to] = args.as_slice() else { return None };
                    (from.infinity_sign() == Some(-1) && to.infinity_sign() == Some(1)).then_some(())?;
                    let Expr::Apply { name, primes: 0, args } = &**body else { return None };
                    let (a, b) = calc.linear(args.first()?, k)?;
                    calc.same(&b, &num(0.0)).then_some(())?;
                    let hat = name.strip_prefix("hat_");
                    let n = hat.unwrap_or(name).to_string();
                    names.contains(&n).then_some(())?;
                    found = Some((n, hat.is_some(), a));
                }
                f => front = mul(&front, f),
            }
        }
        found.map(|(n, h, a)| (front, n, h, a))
    };
    let (p, q) = (side(l)?, side(r)?);
    let (plain, hat) = if p.2 { (q, p) } else { (p, q) };
    if plain.2 || !hat.2 || plain.1 != hat.1 || !calc.same(&plain.3, &num(1.0)) {
        return None;
    }
    let two_pi = mul(&num(2.0), &Expr::Const(Constant::Pi));
    let step = calc.same(&mul(&abs(&hat.3), &abs(&rule.rate)), &two_pi);
    Some(step && calc.same(&mul(&hat.0, &rule.front), &plain.0))
}

/// 両辺が内積の積分・ノルムの等式なら、答えの文
pub(super) fn read(left: &str, right: &str, names: &[String], given: Option<(&Expr, &Expr)>, calc: &Calc) -> Option<String> {
    let whole = format!("{left}={right}");
    if !whole.contains("{hat_") || !["@int(", "@lpnorm(", "@norm(", "@dot(", "@sum("].iter().any(|w| whole.contains(w)) {
        return None;
    }
    let known: Vec<String> = names.iter().cloned().chain(names.iter().map(|n| format!("hat_{n}"))).collect();
    let (l, r) = (parse_with(left, &known).ok()?, parse_with(right, &known).ok()?);
    let run = |rule: &Rule| poisson(&l, &r, names, rule, calc).or_else(|| Reader { names, rule: rule.clone(), calc }.same(&l, &r));
    const SURE: &str = "成り立つ（真）";
    if let Some((kappa, front)) = given {
        let rule = Rule { rate: rate(kappa), front: front.clone() };
        return Some(if run(&rule)? { format!("{SURE}。上の行の変換の約束で、2 乗が積分できるどの関数でも（プランシュレルの定理）") } else { "一般には成り立たない（偽）。上の行の変換の約束では、プランシュレルの定理の係数が違います".into() });
    }
    let all = usual();
    let angular = ["{omega}", "(k)"].iter().any(|w| whole.contains(w));
    let own = usize::from(angular);
    let told: Vec<bool> = all.iter().map(run).collect::<Option<_>>()?;
    const SAID: [&str; 3] = ["∫ f(x)e^(−2πixξ) dx", "∫ f(x)e^(−iωx) dx", "1/√(2π) ∫ f(x)e^(−iωx) dx"];
    Some(if told[own] {
        format!("{SURE}。2 乗が積分できるどの関数でも（プランシュレルの定理。変換は {} と読みました）", SAID[own])
    } else if let Some(k) = told.iter().position(|t| *t) {
        format!("変換の約束によります: {} なら成り立ち、{} なら成り立ちません。この行だけでは決められません（変換を定義する行を書いてください）", SAID[k], SAID[own])
    } else {
        "一般には成り立たない（偽）。プランシュレルの定理と、係数か関数が違います".into()
    })
}
