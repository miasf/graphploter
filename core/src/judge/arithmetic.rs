//! 約数の和と乗法的関数の等式 $\sum_{d\mid n}\varphi(d)=n$・$\sum_{d\mid n}\tau(d)^3=\left(\sum_{d\mid n}\tau(d)\right)^2$・
//! $\gcd(m,n)=1\Rightarrow\varphi(mn)=\varphi(m)\varphi(n)$ を、素数べきでの値だけから示す。
//!
//! 乗法的関数 $f$ は、数列 $a\mapsto f(p^a)$ で決まる。$n^k$・$\varphi$・$\sigma_k$・$\mu$・$b^{\omega}$ では、この数列は $a\ge t$ から先で $r$ 階の線形漸化式
//! （係数は $p$ の有理式）を満たす。積は $r_1r_2$ 階、約数の和（たたみ込み）は $r_1+r_2$ 階なので、2 つの数列は、初めの $t+r_1+r_2$ 個が
//! $p$ の有理式として同じなら、どこまでも同じ。両辺が（乗法的関数の 1 次結合として）同じなら、どの $n\ge1$ でも等しい。逆は言わない（違えば None）

use crate::eval::Params;
use crate::exact::num::{Int, Rat};
use crate::exact::poly::{self, Poly};
use crate::functions::Func;
use crate::parser::{BinOp, Expr, Formula, Rel};

/// 積の和の個数・指数・比べる項の数の上限
const MANY: usize = 24;
const HIGH: i64 = 12;
const LONG: usize = 40;

fn int(k: i64) -> Rat {
    Rat::from(Int::from(k))
}

fn size(q: Rat) -> Rat {
    if crate::exact::num::sign(&q) < 0 { -q } else { q }
}

/// $p$ の有理式（約分して、分母の先頭を 1 に）
#[derive(Clone, PartialEq)]
struct Ratio {
    top: Poly,
    below: Poly,
}

impl Ratio {
    fn new(top: Poly, below: Poly) -> Ratio {
        let (mut top, mut below) = (top, below);
        if below.deg() > 0 {
            let g = poly::gcd(&top, &below);
            if g.deg() > 0 {
                (top, below) = (top.divrem(&g).0, below.divrem(&g).0);
            }
        }
        let lead = Rat::ONE / below.0.last().cloned().unwrap_or(Rat::ONE);
        Ratio { top: top.scale(&lead), below: below.scale(&lead) }
    }

    fn number(q: Rat) -> Ratio {
        Ratio { top: Poly::constant(q), below: Poly::constant(Rat::ONE) }
    }

    /// $p^k$
    fn power(k: i64) -> Ratio {
        let mut v = vec![Rat::ZERO; k.unsigned_abs() as usize + 1];
        *v.last_mut().unwrap() = Rat::ONE;
        let (a, b) = (Poly::new(v), Poly::constant(Rat::ONE));
        if k < 0 { Ratio { top: b, below: a } } else { Ratio { top: a, below: b } }
    }

    fn plus(&self, o: &Ratio) -> Ratio {
        if self.below == o.below {
            return Ratio::new(self.top.add(&o.top), self.below.clone());
        }
        Ratio::new(self.top.mul(&o.below).add(&o.top.mul(&self.below)), self.below.mul(&o.below))
    }

    fn times(&self, o: &Ratio) -> Ratio {
        Ratio::new(self.top.mul(&o.top), self.below.mul(&o.below))
    }

    fn inverse(&self) -> Option<Ratio> {
        (!self.top.is_zero()).then(|| Ratio::new(self.below.clone(), self.top.clone()))
    }
}

/// 乗法的関数の $f(p^0)=1,f(p),f(p^2),\dots$ の初めの何個かと、漸化式の階数 `order`・漸化式が成り立ち始める所 `late`
#[derive(Clone)]
struct Part {
    v: Vec<Ratio>,
    order: usize,
    late: usize,
    /// $a\ge1$ で $c\lambda^a$（0 でない）か。逆数を取れる
    geometric: bool,
}

impl Part {
    fn new(len: usize, order: usize, late: usize, geometric: bool, f: impl Fn(i64) -> Ratio) -> Part {
        Part { v: (0..len as i64).map(|a| if a == 0 { Ratio::number(Rat::ONE) } else { f(a) }).collect(), order, late, geometric }
    }

    /// $b^{\Omega(n)}n^k$
    fn power(len: usize, b: &Rat, k: i64) -> Part {
        Part::new(len, 1, 0, true, |a| Ratio::power(k * a).times(&Ratio::number(b.pow(a as isize))))
    }

    fn of(len: usize, func: Func, k: Option<i64>) -> Option<Part> {
        Some(match (func, k) {
            (Func::Totient, None) => Part::new(len, 1, 1, true, |a| Ratio::power(a).plus(&Ratio::power(a - 1).times(&Ratio::number(int(-1))))),
            (Func::Moebius, None) => Part::new(len, 0, 2, false, |a| Ratio::number(int(if a == 1 { -1 } else { 0 }))),
            (Func::DivisorSigma, Some(k)) if k.abs() <= HIGH => Part::new(len, 2, 0, false, |a| (0..=a).fold(Ratio::number(Rat::ZERO), |s, i| s.plus(&Ratio::power(k * i)))),
            _ => return None,
        })
    }

    fn times(&self, o: &Part) -> Part {
        let v = self.v.iter().zip(&o.v).map(|(a, b)| a.times(b)).collect();
        Part { v, order: self.order * o.order, late: self.late.max(o.late), geometric: self.geometric && o.geometric }
    }

    fn inverse(&self) -> Option<Part> {
        self.geometric.then_some(())?;
        Some(Part { v: self.v.iter().map(Ratio::inverse).collect::<Option<_>>()?, ..self.clone() })
    }

    /// $\lvert f\rvert$（$p$ によらない値と、正と分かる値だけ）
    fn abs(&self) -> Option<Part> {
        // μ は、0・−1 だけ
        let small = self.order == 0;
        let v = self.v.iter().map(|x| {
            let one = x.below.deg() == 0 && x.top.deg() <= 0;
            if small && one { Some(Ratio::number(size(x.top.0.first().cloned().unwrap_or(Rat::ZERO)))) } else { None }
        });
        small.then(|| v.collect::<Option<Vec<_>>>().map(|v| Part { v, ..self.clone() }))?
    }

    /// たたみ込み $\sum_{i\le a}f(p^i)g(p^{a-i})$
    fn over_divisors(&self, o: &Part) -> Part {
        let v = (0..self.v.len()).map(|a| (0..=a).fold(Ratio::number(Rat::ZERO), |s, i| s.plus(&self.v[i].times(&o.v[a - i])))).collect();
        Part { v, order: self.order + o.order, late: self.late + o.late, geometric: false }
    }

    /// 同じと言うのに比べる項の数
    fn enough(&self, o: &Part) -> usize {
        self.late.max(o.late) + self.order + o.order
    }
}

/// 文字ごとの乗法的関数の積の、数の倍
#[derive(Clone)]
struct Product {
    c: Rat,
    parts: Vec<Part>,
}

impl Product {
    fn times(&self, o: &Product) -> Product {
        Product { c: self.c.clone() * o.c.clone(), parts: self.parts.iter().zip(&o.parts).map(|(a, b)| a.times(b)).collect() }
    }
}

/// 名前 → 文字の指数。`coprime`: 文字どうしは互いに素
struct Env {
    names: Vec<(String, Vec<i64>)>,
    size: usize,
    coprime: bool,
    /// 数列の項の数
    len: usize,
}

impl Env {
    /// $c\prod x_i^{e_i}$
    fn monomial(&self, e: &Expr) -> Option<(Rat, Vec<i64>)> {
        Some(match e {
            Expr::Num(v) if v.fract() == 0.0 && v.abs() < 1e9 => (int(*v as i64), vec![0; self.size]),
            Expr::Var(n) => (Rat::ONE, self.names.iter().find(|(m, _)| m == n)?.1.clone()),
            Expr::Bin(op @ (BinOp::Mul | BinOp::Div), a, b) => {
                let ((c, u), (d, v)) = (self.monomial(a)?, self.monomial(b)?);
                if *op == BinOp::Mul {
                    (c * d, u.iter().zip(&v).map(|(a, b)| a + b).collect())
                } else {
                    (!d.is_zero()).then_some(())?;
                    (c / d, u.iter().zip(&v).map(|(a, b)| a - b).collect())
                }
            }
            Expr::Bin(BinOp::Pow, a, b) => {
                let k = whole(b)?;
                let (c, u) = self.monomial(a)?;
                (!c.is_zero()).then_some(())?;
                (c.pow(k as isize), u.iter().map(|e| e * k).collect())
            }
            _ => return None,
        })
    }

    fn number(&self, c: Rat) -> Product {
        Product { c, parts: vec![Part::power(self.len, &Rat::ONE, 0); self.size] }
    }

    /// 関数の引数になっている文字（$mn$ は、互いに素のときだけ）
    fn argument(&self, e: &Expr) -> Option<Vec<usize>> {
        let (c, v) = self.monomial(e)?;
        (c == Rat::ONE && v.iter().all(|e| matches!(e, 0 | 1))).then_some(())?;
        let used: Vec<usize> = (0..self.size).filter(|i| v[*i] == 1).collect();
        (!used.is_empty() && (used.len() == 1 || self.coprime)).then_some(used)
    }

    fn at(&self, used: &[usize], l: &Part) -> Product {
        let mut p = self.number(Rat::ONE);
        used.iter().for_each(|i| p.parts[*i] = l.clone());
        p
    }

    /// 乗法的関数の積の 1 次結合
    fn read(&self, e: &Expr) -> Option<Vec<Product>> {
        if let Some((c, v)) = self.monomial(e) {
            v.iter().all(|k| k.abs() <= HIGH).then_some(())?;
            return Some(vec![Product { c, parts: v.iter().map(|k| Part::power(self.len, &Rat::ONE, *k)).collect() }]);
        }
        let spread = |a: Vec<Product>, b: Vec<Product>| -> Option<Vec<Product>> {
            (a.len() * b.len() <= MANY).then_some(())?;
            Some(a.iter().flat_map(|x| b.iter().map(move |y| x.times(y))).collect())
        };
        let scaled = |v: Vec<Product>, c: i64| v.into_iter().map(|p| Product { c: p.c * int(c), ..p }).collect::<Vec<_>>();
        // 値が 0 にならない、1 つの積の逆数
        let inverse = |v: Vec<Product>| -> Option<Vec<Product>> {
            let [p] = v.as_slice() else { return None };
            (!p.c.is_zero()).then_some(())?;
            let parts = p.parts.iter().map(Part::inverse).collect::<Option<_>>()?;
            Some(vec![Product { c: Rat::ONE / p.c.clone(), parts }])
        };
        match e {
            Expr::Neg(a) => Some(scaled(self.read(a)?, -1)),
            Expr::Bin(BinOp::Add, a, b) => Some([self.read(a)?, self.read(b)?].concat()),
            Expr::Bin(BinOp::Sub, a, b) => Some([self.read(a)?, scaled(self.read(b)?, -1)].concat()),
            Expr::Bin(BinOp::Mul, a, b) => spread(self.read(a)?, self.read(b)?),
            Expr::Bin(BinOp::Div, a, b) => spread(self.read(a)?, inverse(self.read(b)?)?),
            Expr::Bin(BinOp::Pow, a, b) => {
                if let Some(k) = whole(b).filter(|k| k.abs() <= 6) {
                    let base = self.read(a)?;
                    let v = (0..k.abs()).try_fold(vec![self.number(Rat::ONE)], |v, _| spread(v, base.clone()))?;
                    return if k < 0 { inverse(v) } else { Some(v) };
                }
                // b^{ω(n)}・b^{Ω(n)}
                let (c, v) = self.monomial(a)?;
                let Expr::Call(f, args) = &**b else { return None };
                (v.iter().all(|k| *k == 0) && !c.is_zero() && args.len() == 1).then_some(())?;
                let used = self.argument(&args[0])?;
                let l = match f {
                    Func::PrimeOmega => Part::new(self.len, 1, 1, true, |_| Ratio::number(c.clone())),
                    Func::PrimeBigOmega => Part::power(self.len, &c, 0),
                    _ => return None,
                };
                Some(vec![self.at(&used, &l)])
            }
            Expr::Call(Func::Abs, a) if a.len() == 1 => {
                let v = self.read(&a[0])?;
                let [p] = v.as_slice() else { return None };
                // μ の側だけ。ほかの文字は 1 のまま
                let one = Part::power(self.len, &Rat::ONE, 0);
                let parts = p.parts.iter().map(|q| q.abs().or_else(|| (q.geometric && q.v == one.v && q.late == 0).then(|| q.clone())));
                Some(vec![Product { c: size(p.c.clone()), parts: parts.collect::<Option<_>>()? }])
            }
            Expr::Call(f @ (Func::Totient | Func::Moebius), a) if a.len() == 1 => Some(vec![self.at(&self.argument(&a[0])?, &Part::of(self.len, *f, None)?)]),
            Expr::Call(Func::DivisorSigma, a) if a.len() == 2 => Some(vec![self.at(&self.argument(&a[1])?, &Part::of(self.len, Func::DivisorSigma, Some(whole(&a[0])?))?)]),
            Expr::Op { op, args } if op == "sumset" => {
                let [vars, Expr::Cond(cond), body] = args.as_slice() else { return None };
                let Expr::Var(d) = vars else { return None };
                let over = divided(cond, d)?;
                let [at] = self.argument(over)?[..] else { return None };
                // n = d·m
                let Expr::Var(n) = over else { return None };
                let inner = Env { names: vec![(d.clone(), vec![1, 0]), (n.clone(), vec![1, 1])], size: 2, coprime: false, len: self.len };
                (n != d).then_some(())?;
                let v = inner.read(body)?.into_iter().map(|p| {
                    let mut out = self.number(p.c.clone());
                    out.parts[at] = p.parts[0].over_divisors(&p.parts[1]);
                    out
                });
                Some(v.collect())
            }
            _ => None,
        }
    }
}

fn whole(e: &Expr) -> Option<i64> {
    match e {
        Expr::Num(v) if v.fract() == 0.0 && v.abs() <= HIGH as f64 => Some(*v as i64),
        Expr::Neg(a) => whole(a).map(|k| -k),
        _ => None,
    }
}

/// 条件 $d\mid n$（$d\ge1$ があってもよい）の $n$
fn divided<'a>(cond: &'a Formula, d: &str) -> Option<&'a Expr> {
    let all = if let Formula::And(v) = cond { v.as_slice() } else { std::slice::from_ref(cond) };
    let mut over = None;
    for f in all {
        let Formula::Chain(c) = f else { return None };
        match (c.exprs.as_slice(), c.rels.as_slice()) {
            ([Expr::Call(Func::Mod, v), Expr::Num(z)], [Rel::Eq]) => match v.as_slice() {
                [n, Expr::Var(k)] if *z == 0.0 && k == d && !n.uses_var(d) && over.is_none() => over = Some(n),
                _ => return None,
            },
            ([Expr::Num(o), Expr::Var(k)], [Rel::Le]) | ([Expr::Var(k), Expr::Num(o)], [Rel::Ge]) if *o == 1.0 && k == d => {}
            _ => return None,
        }
    }
    over
}

/// 素数べきの関数か約数の和が入っているか（ほかの式では、何もしないで帰る）
fn concerned(e: &Expr) -> bool {
    let hit = std::cell::Cell::new(false);
    e.rewrite(&|x| {
        hit.set(hit.get() || matches!(x, Expr::Call(Func::Totient | Func::Moebius | Func::DivisorSigma | Func::PrimeOmega | Func::PrimeBigOmega, _)) || matches!(x, Expr::Op { op, .. } if op == "sumset" || op == crate::parser::SUBCALL));
        None
    });
    hit.get()
}

/// どの正の整数 `names` でも $a=b$ と示せるか。`coprime` なら、2 つの文字は互いに素
pub(crate) fn same(a: &Expr, b: &Expr, names: &[String], coprime: bool, params: &Params) -> bool {
    if names.is_empty() || names.len() > 3 || !concerned(a) && !concerned(b) {
        return false;
    }
    let (a, b) = (&crate::expand::with_arithmetic(a, params), &crate::expand::with_arithmetic(b, params));
    let unit = |i: usize| (0..names.len()).map(|j| i64::from(i == j)).collect::<Vec<_>>();
    let read = |len: usize| -> Option<Vec<Product>> {
        let env = Env { names: names.iter().enumerate().map(|(i, n)| (n.clone(), unit(i))).collect(), size: names.len(), coprime, len };
        let minus = env.read(b)?.into_iter().map(|p| Product { c: -p.c, ..p });
        Some(env.read(a)?.into_iter().chain(minus).collect())
    };
    // 先に階数だけを数えて、要る項の数を決める
    let shape = |v: &[Product]| v.iter().flat_map(|p| v.iter().flat_map(move |q| p.parts.iter().zip(&q.parts).map(|(a, b)| a.enough(b)))).max();
    let zero = || -> Option<bool> {
        let len = shape(&read(0)?)?;
        (len <= LONG).then_some(())?;
        let mut left: Vec<Product> = Vec::new();
        for p in read(len)? {
            match left.iter_mut().find(|q| q.parts.iter().zip(&p.parts).all(|(a, b)| a.v == b.v)) {
                Some(q) => q.c = q.c.clone() + p.c,
                None => left.push(p),
            }
        }
        Some(left.iter().all(|p| p.c.is_zero()))
    };
    zero() == Some(true)
}

/// $\forall n\in\mathbb N$ の等式（互いに素の条件つきも）
pub(super) fn holds(f: &Formula, sure: &dyn Fn(Formula) -> bool, params: &Params) -> bool {
    let mut names: Vec<String> = Vec::new();
    let mut coprime = false;
    let mut now = f;
    loop {
        match now {
            Formula::Quant { exists: false, var, range: Some(r), body } if super::integers_only(r) && !names.contains(var) => {
                names.push(var.clone());
                now = body;
            }
            Formula::Implies(a, b) => {
                let all = if let Formula::And(v) = &**a { v.as_slice() } else { std::slice::from_ref(&**a) };
                coprime |= all.iter().any(|c| {
                    let Formula::Chain(c) = c else { return false };
                    let ([p, q], [Rel::Eq]) = (c.exprs.as_slice(), c.rels.as_slice()) else { return false };
                    [(p, q), (q, p)].iter().any(|(g, one)| {
                        let Expr::Call(Func::Gcd, v) = g else { return false };
                        **one == Expr::Num(1.0) && names.len() == 2 && matches!(v.as_slice(), [Expr::Var(m), Expr::Var(n)] if m != n && names.contains(m) && names.contains(n))
                    })
                });
                now = b;
            }
            Formula::Chain(c) if c.exprs.len() >= 2 && c.rels.iter().all(|r| *r == Rel::Eq) => {
                let sides: Vec<Expr> = c.exprs.iter().map(super::induction::opened).collect();
                let positive = |n: &String| sure(Formula::Chain(crate::parser::Chain { exprs: vec![Expr::Var(n.clone()), Expr::Num(1.0)], rels: vec![Rel::Ge], pos: vec![0; 2] }));
                return sides.windows(2).all(|p| same(&p[0], &p[1], &names, coprime, params)) && names.iter().all(positive);
            }
            _ => return false,
        }
    }
}
