//! 決めていない関数 $f,g$ の、点の存在・積分の不等式・極限の等式。
//!
//! | 行 | 決め方 |
//! |---|---|
//! | $\exists c\in(a,b)\ f'(c)=\frac{f(b)-f(a)}{b-a}$・$f(a)=f(b)\Rightarrow\exists c\in(a,b)\ f'(c)=0$・コーシーの平均値の定理・$\int_a^bf(x)dx=f(c)(b-a)$・$\theta$ の形 $f(a+h)=f(a)+hf'(a+\theta h)$ | 差 $E(c)$ の $f^{(j)}(c)$ を $f^{(j-1)}(t)$ に、定数 $K$ を $Kt$ に替えた $H(t)$ が $H(a)=H(b)$ なら、ロルの定理で真 |
//! | $f(a)<k<f(b)\Rightarrow\exists c\in(a,b)\ f(c)=k$ | 中間値の定理 |
//! | $\left\lvert\int_a^bf\right\rvert\le\int_a^b\lvert f\rvert$・$\left(\int fg\right)^2\le\int f^2\int g^2$・$f(x)\le g(x)\Rightarrow\int_a^bf\le\int_a^bg$ | 三角不等式・コーシー・シュワルツ（$PQ=u^2$ の形）・積分の単調性 |
//! | 上のどれかに合わない行（条件の無い等式は、f への条件かもしれないので除く） | $f(x)=x^2$ などを入れ、値がはっきり違えば偽（反例を書く） |
//!
//! $a<b$ と、式に出てくる導関数・積分があることは、断って仮定する。どれでもなければ何も言わない

use super::sequence_laws::form;
use super::{Read, Sheet};
use crate::derivatives::{answer, Answer};
use crate::functions::Func;
use crate::parser::{BinOp, Constant, Expr, Rel};
use crate::textbook::chance::poly::{read as fraction, Frac, Poly};
use crate::views::set_of_sets::{bare, matching, outside, split};

const NAMES: [&str; 5] = ["f", "g", "h", "F", "G"];

fn bin(op: BinOp, a: &Expr, b: &Expr) -> Expr {
    Expr::Bin(op, Box::new(a.clone()), Box::new(b.clone()))
}

/// 反例に使う関数: 見せ方と、j 階の導関数（−1 は原始関数）
struct Sample {
    text: &'static str,
    at: fn(i32, f64) -> f64,
}

fn polynomial(c: &[f64], j: i32, x: f64) -> f64 {
    c.iter().enumerate().map(|(k, c)| {
        let k = k as i32;
        if j < 0 {
            return c * x.powi(k + 1) / f64::from(k + 1);
        }
        if j > k { 0.0 } else { (k - j + 1..=k).map(f64::from).product::<f64>() * c * x.powi(k - j) }
    }).sum()
}

const SAMPLES: [Sample; 9] = [
    Sample { text: "x²", at: |j, x| polynomial(&[0.0, 0.0, 1.0], j, x) },
    Sample { text: "x³", at: |j, x| polynomial(&[0.0, 0.0, 0.0, 1.0], j, x) },
    Sample { text: "1", at: |j, x| polynomial(&[1.0], j, x) },
    Sample { text: "x", at: |j, x| polynomial(&[0.0, 1.0], j, x) },
    Sample { text: "−1", at: |j, x| polynomial(&[-1.0], j, x) },
    Sample { text: "eˣ", at: |_, x| x.exp() },
    Sample { text: "(x − 1)(x − 2)", at: |j, x| polynomial(&[2.0, -3.0, 1.0], j, x) },
    Sample { text: "x − 1/2", at: |j, x| polynomial(&[-0.5, 1.0], j, x) },
    Sample { text: "−x − 1", at: |j, x| polynomial(&[-1.0, -1.0], j, x) },
];

struct Given<'a> {
    functions: Vec<(&'a str, &'a Sample)>,
    letters: Vec<(String, f64)>,
}

impl Given<'_> {
    fn value(&self, e: &Expr, at: &[(&str, f64)]) -> Option<f64> {
        let go = |e: &Expr| self.value(e, at);
        let v = match e {
            Expr::Num(v) => *v,
            Expr::Const(Constant::Pi) => std::f64::consts::PI,
            Expr::Const(Constant::E) => std::f64::consts::E,
            Expr::Var(v) => at.iter().rev().find(|a| a.0 == v).map(|a| a.1).or_else(|| self.letters.iter().find(|l| l.0 == *v).map(|l| l.1))?,
            Expr::Neg(a) => -go(a)?,
            Expr::Bin(op, a, b) => {
                let (a, b) = (go(a)?, go(b)?);
                match op {
                    BinOp::Add => a + b,
                    BinOp::Sub => a - b,
                    BinOp::Mul => a * b,
                    BinOp::Div if b == 0.0 => return None,
                    BinOp::Div => a / b,
                    BinOp::Pow => a.powf(b),
                }
            }
            Expr::Call(f, v) => {
                let v: Vec<f64> = v.iter().map(go).collect::<Option<_>>()?;
                match (f, v.as_slice()) {
                    (Func::Abs, [a]) => a.abs(),
                    (Func::Sqrt, [a]) => a.sqrt(),
                    (Func::Ln, [a]) => a.ln(),
                    (Func::Exp, [a]) => a.exp(),
                    (Func::Sin, [a]) => a.sin(),
                    (Func::Cos, [a]) => a.cos(),
                    (Func::Gamma, [a]) if a.fract() == 0.0 && (1.0..30.0).contains(a) => (1..*a as i64).map(|k| k as f64).product(),
                    _ => return None,
                }
            }
            Expr::Apply { name, primes, args } => {
                let [x] = args.as_slice() else { return None };
                (self.functions.iter().find(|f| f.0 == name)?.1.at)(i32::from(*primes), go(x)?)
            }
            Expr::Binder { op, var, args, body } if op == "int" => {
                let [lo, hi] = args.as_slice() else { return None };
                let (lo, hi) = (go(lo)?, go(hi)?);
                (lo.is_finite() && hi.is_finite()).then_some(())?;
                // シンプソンの公式
                const N: usize = 200;
                let h = (hi - lo) / N as f64;
                let mut s = 0.0;
                for k in 0..=N {
                    let mut at = at.to_vec();
                    at.push((var, lo + h * k as f64));
                    s += self.value(body, &at)? * if k == 0 || k == N { 1.0 } else if k % 2 == 1 { 4.0 } else { 2.0 };
                }
                s * h / 3.0
            }
            Expr::Binder { op, var, args, body } if op == "sum" => {
                let [lo, hi] = args.as_slice() else { return None };
                let (lo, hi) = (go(lo)?, go(hi)?);
                (hi - lo < 5000.0).then_some(())?;
                let (mut s, mut k) = (0.0, lo);
                while k <= hi + 1e-9 {
                    let mut at = at.to_vec();
                    at.push((var, k));
                    s += self.value(body, &at)?;
                    k += 1.0;
                }
                s
            }
            Expr::Binder { op, var, args, body } if op == "lim" && args.len() == 1 => self.limit(body, var, &args[0], at)?,
            _ => return None,
        };
        v.is_finite().then_some(v)
    }

    /// 極限のおよそ（誤差の大きいとき・近づかないときは None。限りなく大きくなるときも None）
    fn limit(&self, body: &Expr, n: &str, to: &Expr, at: &[(&str, f64)]) -> Option<f64> {
        let near = |t: f64| {
            let mut at = at.to_vec();
            at.push((n, t));
            self.value(body, &at)
        };
        let [a, b, c] = if let Some(s) = to.infinity_sign() {
            [near(f64::from(s) * 256.0)?, near(f64::from(s) * 512.0)?, near(f64::from(s) * 1024.0)?]
        } else {
            let to = self.value(to, at)?;
            [near(to + 4e-3)?, near(to + 2e-3)?, near(to + 1e-3)?]
        };
        // 誤差が 1/n・h に比例するとみて外挿する
        let (p, q) = (2.0 * b - a, 2.0 * c - b);
        ((p - q).abs() < 1e-3 * (1.0 + q.abs())).then_some(q)
    }
}

/// 文の部品: 比べの鎖（書いた順）
struct Claim {
    sides: Vec<Expr>,
    rels: Vec<Rel>,
}

fn claim(text: &str) -> Option<Claim> {
    let t = bare(text.trim());
    if t.contains(['@', '∈']) && !t.contains("@int(") && !t.contains("@lim(") || t.contains(['∀', '∃', '≠', '⦃', '∣', '[']) {
        return None;
    }
    let names: Vec<String> = NAMES.iter().map(|n| n.to_string()).collect();
    let (mut sides, mut rels, mut from, mut skip) = (Vec::new(), Vec::new(), 0, usize::MAX);
    let side = |t: &str| crate::parser::parse_with(t.trim(), &names).ok().map(|e| super::sequence_laws::unnested(&e));
    for (at, c) in outside(t, |c| "=<>≤≥".contains(c)) {
        if at == skip {
            continue;
        }
        sides.push(side(&t[from..at])?);
        from = at + c.len_utf8();
        let wide = t[from..].starts_with('=') && matches!(c, '<' | '>');
        if wide {
            skip = from;
            from += 1;
        }
        rels.push(match (c, wide) {
            ('=', _) => Rel::Eq,
            ('<', false) => Rel::Lt,
            ('<', true) | ('≤', _) => Rel::Le,
            ('>', false) => Rel::Gt,
            _ => Rel::Ge,
        });
    }
    sides.push(side(&t[from..])?);
    (!rels.is_empty()).then_some(Claim { sides, rels })
}

fn called(e: &Expr, out: &mut Vec<String>) {
    let found = std::cell::RefCell::new(Vec::new());
    e.rewrite(&|x| {
        if let Expr::Apply { name, .. } = x {
            found.borrow_mut().push(name.clone());
        }
        None
    });
    out.extend(found.into_inner());
}

fn holds(a: f64, r: Rel, b: f64) -> Option<bool> {
    let gap = (a - b) / (1.0 + a.abs() + b.abs());
    let same = gap.abs() < 1e-9;
    (same || gap.abs() > 1e-4).then_some(match r {
        Rel::Eq => same,
        Rel::Lt => !same && gap < 0.0,
        Rel::Le => same || gap < 0.0,
        Rel::Gt => !same && gap > 0.0,
        Rel::Ge => same || gap > 0.0,
    })
}

/// 全体: 条件・∃ の文字と範囲・主張
struct Sentence {
    given: Vec<Claim>,
    point: Option<(String, Expr, Expr)>,
    goal: Claim,
}

fn sentence(t: &str) -> Option<Sentence> {
    let parts = split(t, |c| c == '⇒');
    let (given, then) = match parts.as_slice() {
        [b] => (Vec::new(), *b),
        [a, b] => (split(bare(a), |c| c == ',' || c == '∧').into_iter().map(claim).collect::<Option<Vec<_>>>()?, *b),
        _ => return None,
    };
    let then = bare(then.trim());
    let Some(r) = then.strip_prefix("@exists") else { return Some(Sentence { given, point: None, goal: claim(then)? }) };
    let end = matching(r).filter(|_| r.starts_with('('))?;
    let head: String = r[1..end].chars().filter(|c| !c.is_whitespace()).collect();
    let names: Vec<String> = NAMES.iter().map(|n| n.to_string()).collect();
    let (v, lo, hi) = if let Some((v, set)) = head.split_once('∈') {
        let inner = set.strip_prefix(['(', '['])?.strip_suffix([')', ']'])?;
        let [a, b] = <[&str; 2]>::try_from(split(inner, |c| c == ',')).ok()?;
        (v.to_string(), a.to_string(), b.to_string())
    } else {
        let [v, a, b] = <[&str; 3]>::try_from(split(&head, |c| c == ',')).ok()?;
        (v.to_string(), a.to_string(), b.to_string())
    };
    let read = |t: &str| crate::parser::parse_with(t, &names).ok();
    Some(Sentence { given, point: Some((crate::views::unwritten(&v).to_string(), read(&lo)?, read(&hi)?)), goal: claim(&r[end + 1..])? })
}

/// $f(a+\theta h)$ の形の点を、$c$ と端に
fn placed(s: &Sentence) -> Option<(Claim, String, Expr, Expr)> {
    let (v, lo, hi) = s.point.as_ref()?;
    let all = std::cell::RefCell::new(Vec::<Expr>::new());
    for e in &s.goal.sides {
        e.rewrite(&|x| {
            if let Expr::Apply { args, .. } = x {
                if args[0].uses_var(v) && !all.borrow().contains(&args[0]) {
                    all.borrow_mut().push(args[0].clone());
                }
            }
            None
        });
    }
    let all = all.into_inner();
    let [p] = all.as_slice() else { return None };
    if *p == Expr::Var(v.clone()) {
        return Some((Claim { sides: s.goal.sides.clone(), rels: s.goal.rels.clone() }, v.clone(), lo.clone(), hi.clone()));
    }
    let at = |w: &Expr| p.substitute(&|n: &str| (n == v).then(|| w.clone()));
    let c = Expr::Var("ǀc".into());
    let sides = s.goal.sides.iter().map(|e| e.rewrite(&|x| if x == p { Some(c.clone()) } else { None })).collect();
    Some((Claim { sides, rels: s.goal.rels.clone() }, "ǀc".into(), at(lo), at(hi)))
}

/// 存在の文を、ロルの定理に直して示す
fn rolle(s: &Sentence, notes: &mut Vec<String>) -> bool {
    let Some((goal, c, lo, hi)) = placed(s) else { return false };
    let ([l, r], [Rel::Eq]) = (goal.sides.as_slice(), goal.rels.as_slice()) else { return false };
    let name = |e: &Expr| form(e).map(|f| format!("{f:?}"));
    let (Some(lo), Some(hi)) = (name(&lo), name(&hi)) else { return false };
    let value = |f: &str, j: i32, x: &str| format!("{f}:{j}:{x}");
    // 関数の値・積分を文字に
    let bad = std::cell::Cell::new(false);
    let order = std::cell::Cell::new(-1);
    let turn = |e: &Expr| -> Expr {
        e.rewrite(&|x| match x {
            Expr::Apply { name: f, primes, args } => {
                let j = i32::from(*primes);
                if args[0] == Expr::Var(c.clone()) {
                    order.set(order.get().max(j));
                    return Some(Expr::Var(format!("at:{f}:{j}")));
                }
                bad.set(bad.get() || args[0].uses_var(&c));
                Some(Expr::Var(value(f, j, &name(&args[0])?)))
            }
            Expr::Binder { op, var, args, body } if op == "int" && args.len() == 2 => {
                let Expr::Apply { name: f, primes: 0, args: inner } = &**body else {
                    bad.set(true);
                    return None;
                };
                bad.set(bad.get() || inner[0] != Expr::Var(var.clone()));
                Some(bin(BinOp::Sub, &Expr::Var(value(f, -1, &name(&args[1])?)), &Expr::Var(value(f, -1, &name(&args[0])?))))
            }
            _ => None,
        })
    };
    let letters = |n: &str| Some(Frac::of(Poly::var(n)));
    let read = |e: &Expr| fraction(&turn(e), &letters);
    let Some(gap) = read(l).zip(read(r)).and_then(|(l, r)| l.sub(&r)) else { return false };
    if bad.get() || gap.letters().contains(&c) || gap.1.letters().iter().any(|v| v.starts_with("at:") && v.ends_with(":0")) {
        return false;
    }
    // H(t): f^(j)(c) → f^(j−1)(t)、定数 K → K t
    let side = |x: &str, t: &Expr| -> Option<Poly> {
        let t = fraction(t, &letters)?;
        (t.1 .0.len() == 1 && t.1.letters().is_empty()).then_some(())?;
        let mut out = Poly::num(crate::exact::num::Rat::ZERO);
        for (k, v) in &gap.0 .0 {
            let mut term = Poly::num(v.clone());
            let mut moving = 0;
            for (n, e) in k {
                let n = match n.strip_prefix("at:").and_then(|r| r.split_once(':')) {
                    Some((f, j)) => {
                        moving += e;
                        value(f, j.parse::<i32>().ok()? - 1, x)
                    }
                    None => n.clone(),
                };
                for _ in 0..*e {
                    term = term.mul(&Poly::var(&n))?;
                }
            }
            match moving {
                0 => term = term.mul(&t.0)?,
                1 => {}
                _ => return None,
            }
            out = out.add(&term);
        }
        Some(out)
    };
    let (_, _, a, b) = placed(s).map(|p| (p.0, p.1, p.2, p.3)).unwrap();
    let (Some(x), Some(y)) = (side(&lo, &a), side(&hi, &b)) else { return false };
    let mut d = x.sub(&y);
    // 条件 f(a) = f(b)・f(a) = 0
    for g in &s.given {
        for (k, r) in g.rels.iter().enumerate() {
            let (Some(p), Some(q)) = (read(&g.sides[k]), read(&g.sides[k + 1])) else { continue };
            let single = |f: &Frac| (f.0 .0.len() == 1 && f.1.letters().is_empty()).then(|| f.0.letters()).filter(|l| l.len() == 1).map(|l| l[0].clone());
            if *r == Rel::Eq {
                if let Some(v) = single(&p) {
                    if let Some(e) = d.put(&|n| (n == v).then(|| q.0.clone())) {
                        d = e;
                    }
                }
            }
        }
    }
    if !d.is_zero() {
        return false;
    }
    notes.push(match order.get() {
        0 => "f は [a, b] で連続とします".into(),
        _ => "関数は、端を含めて連続で、中で必要な回数だけ微分できるとします".into(),
    });
    if !gap.1.letters().is_empty() {
        notes.push("分母が 0 でないとき".into());
    }
    true
}

/// 中間値の定理: $f(a)<k<f(b)$・$f(a)f(b)<0$ の下の $f(c)=k$
fn between(s: &Sentence) -> bool {
    let Some((v, lo, hi)) = &s.point else { return false };
    let ([l, r], [Rel::Eq]) = (s.goal.sides.as_slice(), s.goal.rels.as_slice()) else { return false };
    let at = |e: &Expr| if let Expr::Apply { name, primes: 0, args } = e { Some((name.clone(), args[0].clone())) } else { None };
    let (Some((f, p)), k) = (at(l), r) else { return false };
    if p != Expr::Var(v.clone()) || k.uses_var(v) {
        return false;
    }
    let end = |e: &Expr, x: &Expr| at(e) == Some((f.clone(), x.clone()));
    s.given.iter().any(|g| match (g.sides.as_slice(), g.rels.as_slice()) {
        ([x, m, y], rels) => {
            let one = rels.iter().all(|r| matches!(r, Rel::Lt | Rel::Le)) || rels.iter().all(|r| matches!(r, Rel::Gt | Rel::Ge));
            let strict = rels.iter().all(|r| matches!(r, Rel::Lt | Rel::Gt));
            one && strict && m == k && (end(x, lo) && end(y, hi) || end(x, hi) && end(y, lo))
        }
        ([Expr::Bin(BinOp::Mul, x, y), Expr::Num(z)], [Rel::Lt]) => *z == 0.0 && matches!(k, Expr::Num(k) if *k == 0.0) && (end(x, lo) && end(y, hi) || end(x, hi) && end(y, lo)),
        _ => false,
    })
}

fn integral(e: &Expr) -> Option<(&Expr, &Expr, Expr)> {
    let Expr::Binder { op, var, args, body } = e else { return None };
    let ([lo, hi], "int") = (args.as_slice(), op.as_str()) else { return None };
    Some((lo, hi, body.substitute(&|v: &str| (v == var).then(|| Expr::Var("ǀx".into())))))
}

fn same(a: &Expr, b: &Expr) -> bool {
    form(a).zip(form(b)).is_some_and(|(a, b)| a.same(&b) == Some(true))
}

/// 積分の大小 `l ≤ r`（$a<b$）
fn smaller(l: &Expr, r: &Expr, given: &[Claim]) -> bool {
    let point = |e: &Expr| e.substitute(&|v: &str| (v == "x" || v == "t").then(|| Expr::Var("ǀx".into())));
    let orders: Vec<(Expr, Expr)> = given.iter().flat_map(|g| {
        g.rels.iter().enumerate().filter_map(|(k, r)| match r {
            Rel::Lt | Rel::Le => Some((point(&g.sides[k]), point(&g.sides[k + 1]))),
            Rel::Gt | Rel::Ge => Some((point(&g.sides[k + 1]), point(&g.sides[k]))),
            Rel::Eq => None,
        }).collect::<Vec<_>>()
    }).collect();
    fn positive(e: &Expr, orders: &[(Expr, Expr)]) -> bool {
        match e {
            Expr::Num(v) => *v >= 0.0,
            Expr::Call(Func::Abs | Func::Exp | Func::Sqrt, _) => true,
            Expr::Bin(BinOp::Pow, _, k) if matches!(**k, Expr::Num(k) if k % 2.0 == 0.0) => true,
            Expr::Bin(BinOp::Mul, a, b) if same(a, b) => true,
            Expr::Bin(BinOp::Add | BinOp::Mul, a, b) => positive(a, orders) && positive(b, orders),
            _ => orders.iter().any(|(a, b)| matches!(a, Expr::Num(z) if *z >= 0.0) && same(b, e)),
        }
    }
    let squared = |u: &Expr, p: &Expr, q: &Expr| positive(p, &orders) && positive(q, &orders) && same(&bin(BinOp::Mul, p, q), &bin(BinOp::Mul, u, u));
    let two = |e: &Expr| -> Option<(Expr, Expr, Expr, Expr)> {
        let Expr::Bin(BinOp::Mul, p, q) = e else { return None };
        let ((a, b, p), (c, d, q)) = (integral(p)?, integral(q)?);
        (same(a, c) && same(b, d)).then(|| (a.clone(), b.clone(), p, q))
    };
    // |∫e| ≤ ∫|e|
    if let (Expr::Call(Func::Abs, v), Some((c, d, y))) = (l, integral(r)) {
        if let Some((a, b, x)) = integral(&v[0]) {
            if same(a, c) && same(b, d) && same(&Expr::Call(Func::Abs, vec![x]), &y) {
                return true;
            }
        }
    }
    // (∫u)² ≤ ∫P ∫Q、PQ = u²
    if let (Expr::Bin(BinOp::Pow, u, k), Some((c, d, p, q))) = (l, two(r)) {
        if let (Some((a, b, u)), Expr::Num(k)) = (integral(u), &**k) {
            if *k == 2.0 && same(a, &c) && same(b, &d) && squared(&u, &p, &q) {
                return true;
            }
        }
    }
    // |∫u| ≤ √∫P √∫Q
    if let Expr::Bin(BinOp::Mul, p, q) = r {
        if let (Expr::Call(Func::Sqrt, p), Expr::Call(Func::Sqrt, q)) = (&**p, &**q) {
            let inner = if let Expr::Call(Func::Abs, v) = l { &v[0] } else { l };
            if let (Some((a, b, u)), Some((c, d, p, q))) = (integral(inner), two(&bin(BinOp::Mul, &p[0], &q[0]))) {
                if same(a, &c) && same(b, &d) && (squared(&u, &p, &q) || squared(&Expr::Call(Func::Abs, vec![u]), &p, &q)) {
                    return true;
                }
            }
        }
    }
    // 中身の大小
    let less = |x: &Expr, y: &Expr| same(x, y) || same(&Expr::Call(Func::Abs, vec![x.clone()]), y) || orders.iter().any(|(a, b)| same(a, x) && same(b, y)) || form(y).zip(form(x)).is_some() && positive(y, &orders) && matches!(x, Expr::Num(z) if *z == 0.0);
    match (integral(l), integral(r)) {
        (Some((a, b, x)), Some((c, d, y))) => same(a, c) && same(b, d) && less(&x, &y),
        // m(b−a) ≤ ∫f
        (None, Some((a, b, y))) => orders.iter().any(|(m, e)| same(e, &y) && !m.uses_var("ǀx") && same(l, &bin(BinOp::Mul, m, &bin(BinOp::Sub, b, a)))) || matches!(l, Expr::Num(z) if *z == 0.0) && positive(&y, &orders),
        (Some((a, b, x)), None) => orders.iter().any(|(e, m)| same(e, &x) && !m.uses_var("ǀx") && same(r, &bin(BinOp::Mul, m, &bin(BinOp::Sub, b, a)))),
        _ => false,
    }
}

/// 決まった関数を入れて、主張が成り立たないもの
fn counterexample(s: &Sentence) -> Option<String> {
    let mut names = Vec::new();
    let mut letters = Vec::new();
    for c in s.given.iter().chain([&s.goal]) {
        for e in &c.sides {
            called(e, &mut names);
            e.collect_vars(&mut letters);
        }
    }
    if let Some((v, lo, hi)) = &s.point {
        lo.collect_vars(&mut letters);
        hi.collect_vars(&mut letters);
        letters.retain(|l| l != v);
    }
    names.sort();
    names.dedup();
    letters.sort();
    letters.dedup();
    // 条件の中の x は、範囲の全部を動く
    let moving = s.given.iter().any(|g| g.sides.iter().any(|e| e.uses_var("x"))) && !s.goal.sides.iter().any(|e| e.uses_var("x"));
    letters.retain(|l| !(moving && l == "x") && s.given.iter().chain([&s.goal]).any(|c| c.sides.iter().any(|e| e.uses_var(l))) || s.point.as_ref().is_some_and(|p| p.1.uses_var(l) || p.2.uses_var(l)));
    if names.is_empty() || names.len() > 2 || letters.len() > 4 {
        return None;
    }
    // a < b になるように、文字の順に
    const AT: [[f64; 4]; 2] = [[1.0, 2.0, 0.5, 3.0], [-1.0, 1.0, 0.25, 2.0]];
    for values in AT {
        for k in 0..SAMPLES.len().pow(names.len() as u32) {
            let mut code = k;
            let functions: Vec<(&str, &Sample)> = names.iter().map(|n| {
                let f = &SAMPLES[code % SAMPLES.len()];
                code /= SAMPLES.len();
                (n.as_str(), f)
            }).collect();
            let at = Given { functions, letters: letters.iter().cloned().zip(values).collect() };
            let pair = |c: &Claim, k: usize, more: &[(&str, f64)]| holds(at.value(&c.sides[k], more)?, c.rels[k], at.value(&c.sides[k + 1], more)?);
            let all = |c: &Claim, more: &[(&str, f64)]| (0..c.rels.len()).all(|k| pair(c, k, more) == Some(true));
            let (lo, hi) = (at.letters.iter().find(|l| l.0 == "a").map_or(0.0, |l| l.1), at.letters.iter().find(|l| l.0 == "b").map_or(1.0, |l| l.1));
            let fits = s.given.iter().all(|g| if moving && g.sides.iter().any(|e| e.uses_var("x")) { (0..=20).all(|k| all(g, &[("x", lo + (hi - lo) * f64::from(k) / 20.0)])) } else { all(g, &[]) });
            if !fits {
                continue;
            }
            let fails = match &s.point {
                None => (0..s.goal.rels.len()).any(|k| pair(&s.goal, k, &[]) == Some(false)),
                Some((v, a, b)) => {
                    let (Some(a), Some(b)) = (at.value(a, &[]), at.value(b, &[])) else { continue };
                    let ([l, r], [Rel::Eq]) = (s.goal.sides.as_slice(), s.goal.rels.as_slice()) else { return None };
                    // 範囲の全部で、差の符号が同じで、0 から離れている
                    let gaps: Option<Vec<f64>> = (0..=200).map(|k| {
                        let at_c = [(v.as_str(), a + (b - a) * f64::from(k) / 200.0)];
                        Some(at.value(l, &at_c)? - at.value(r, &at_c)?)
                    }).collect();
                    gaps.is_some_and(|g| g.iter().all(|x| *x > 1e-2) || g.iter().all(|x| *x < -1e-2))
                }
            };
            if fails {
                let mut text: Vec<String> = at.functions.iter().map(|(n, f)| format!("{n}(x) = {}", f.text)).collect();
                text.extend(at.letters.iter().map(|(n, v)| format!("{} = {}", crate::expand::screen_name(n), crate::critical::num_text(*v))));
                return Some(text.join("、"));
            }
        }
    }
    None
}

/// 多項式・指数関数・正弦・余弦だけの式か
fn everywhere_smooth(e: &Expr) -> bool {
    match e {
        Expr::Num(_) | Expr::Const(_) | Expr::Var(_) => true,
        Expr::Neg(a) => everywhere_smooth(a),
        Expr::Bin(BinOp::Add | BinOp::Sub | BinOp::Mul, a, b) => everywhere_smooth(a) && everywhere_smooth(b),
        Expr::Bin(BinOp::Div, a, b) => everywhere_smooth(a) && matches!(**b, Expr::Num(v) if v != 0.0),
        Expr::Bin(BinOp::Pow, a, b) => everywhere_smooth(a) && matches!(**b, Expr::Num(k) if k >= 0.0 && k.fract() == 0.0) || matches!(**a, Expr::Const(Constant::E)) && everywhere_smooth(b),
        Expr::Call(Func::Sin | Func::Cos | Func::Exp | Func::Sinh | Func::Cosh, v) => everywhere_smooth(&v[0]),
        _ => false,
    }
}

pub(crate) fn read(line: &str, sheet: &Sheet, notes: &mut Vec<String>) -> Read {
    Ok(told(line.trim(), sheet, notes))
}

fn told(t: &str, sheet: &Sheet, notes: &mut Vec<String>) -> Option<String> {
    if !NAMES.iter().any(|n| t.contains(&format!("{n}(")) || t.contains(&format!("{n}'"))) || t.contains([';', '⇔', '∨', '¬', '…', '_']) || t.contains("@forall") || t.contains("@diff(") || t.contains("@sumset") {
        return None;
    }
    if !["@exists(", "@int(", "@lim("].iter().any(|w| t.contains(w)) {
        return None;
    }
    let s = sentence(t)?;
    let mut names = Vec::new();
    s.given.iter().chain([&s.goal]).flat_map(|c| &c.sides).for_each(|e| called(e, &mut names));
    let others: Vec<String> = sheet.lines.iter().filter(|l| l.trim() != t).cloned().collect();
    let functions = crate::derivatives::functions(&others);
    // どこでも何回でも微分できる式で決めた f は、決めていない f と同じ（平均値の定理は成り立つ。反例は探さない）
    let entire = |n: &String| functions.get(n).is_some_and(|(args, body)| args.len() == 1 && crate::parser::parse(body).is_ok_and(|e| everywhere_smooth(&e)));
    let settled = |n: &String| sheet.params.contains_key(n) || crate::expand::is_defined(n) || functions.contains_key(n);
    let known = names.iter().any(settled);
    if names.is_empty() || known && !(s.point.is_some() && names.iter().all(|n| !sheet.params.contains_key(n) && entire(n))) {
        return None;
    }
    let mut letters = Vec::new();
    s.given.iter().chain([&s.goal]).flat_map(|c| &c.sides).for_each(|e| e.collect_vars(&mut letters));
    // 決めた文字・上の行の条件（$f'=g$ など）があれば、値や条件で決まる道へ
    if letters.iter().any(|l| sheet.params.contains_key(l) || crate::expand::is_defined(l)) || !known && sheet.lines.iter().any(|l| l.trim() != t && names.iter().any(|n| crate::generic::uses(l, n))) {
        return None;
    }
    let proved = if s.point.is_some() {
        rolle(&s, notes) || between(&s) && {
            notes.push("f は [a, b] で連続とします（中間値の定理）".into());
            true
        }
    } else {
        s.goal.rels.iter().all(|r| *r != Rel::Eq) && s.goal.rels.iter().enumerate().all(|(k, r)| match r {
            Rel::Le => smaller(&s.goal.sides[k], &s.goal.sides[k + 1], &s.given),
            Rel::Ge => smaller(&s.goal.sides[k + 1], &s.goal.sides[k], &s.given),
            _ => false,
        }) && {
            notes.push("a < b で、どの積分も決まるとします".into());
            true
        }
    };
    if proved {
        return Some(answer(Answer { kind: "成り立つ（真）。どの関数でも".into(), latex: String::new() }));
    }
    notes.clear();
    if known {
        return None;
    }
    // 片側が数だけの $\int_0^1f(x)dx=1$ は、関数への条件。1 つの関数を決める式かもしれない等式も
    let whole = |e: &Expr| {
        let mut v = Vec::new();
        called(e, &mut v);
        v.sort();
        v.dedup();
        v
    };
    let ends: Vec<Vec<String>> = s.goal.sides.iter().map(whole).collect();
    if s.point.is_none() && (ends.windows(2).any(|w| w[0] != w[1]) || ends[0].is_empty()) {
        return None;
    }
    // $\lim\frac1n\sum f(\frac kn)=f(1)$ のような等式も、f への条件かもしれない（`derivatives/any_function.rs`）
    if s.point.is_none() && s.goal.rels.contains(&Rel::Eq) && s.given.is_empty() && !t.contains('\'') {
        return None;
    }
    // $\int_{-1}^2(f'(x)+\frac1x)dx$ のように、途中で値の無い点のある積分は、値があるとは限らない
    if s.given.iter().chain([&s.goal]).flat_map(|c| &c.sides).any(|e| crate::antiderivatives::crossing(e, sheet.params, &Default::default())) {
        return None;
    }
    let at = counterexample(&s)?;
    Some(answer(Answer { kind: format!("成り立たない（偽）。反例: {at}"), latex: String::new() }))
}
