//! 点ごとの極限のうち、差分の割り算 $\lim_{h\to0}\frac{f(x+3h)-3f(x+2h)+3f(x+h)-f(x)}{h^3}$ の形の値。
//!
//! 標本で近づけると、分子が桁落ちして値が決まらない。小さい h では分子が丸めでちょうど 0 になり、極限を 0 と取り違える点もあった。
//! 分子 N と分母 D を極限の変数で微分した式から $\frac{N^{(m)}(a)}{D^{(m)}(a)}$（m は D の零点の次数）を求める。点ごとに、
//! 1. N の m より低い次数の係数が、足し合わせた項の大きさに比べて 0
//! 2. 根号・対数・分母などの中が、枝の端や 0 に当たらない（そのそばで解析的）
//!
//! を確かめ、だめな点は None（今までの標本の道が調べる）。折れ目・場合分けのある式は、はじめから作らない

use crate::diff;
use crate::eval::{Params, Program};
use crate::functions::Func;
use crate::limit;
use crate::parser::{BinOp, Expr};
use num_complex::Complex64 as C;

/// 分母の零点の次数の上限
const MAX_ORDER: usize = 6;
/// 式の節の数の上限（微分をくり返して大きくなりすぎる式は、標本の道のまま）
const MAX_NODES: usize = 3000;
/// 打ち消し合って 0 とみなす、項の大きさに対する比
const ZERO: f64 = 1e-12;
/// 分母の次数を調べる座標の値
const TRIALS: [f64; 5] = [0.731, 1.387, 2.913, -0.619, -1.873];

/// 点が枝の端・極に当たらない条件
enum Need {
    /// 0 でない
    NonZero(Program),
    /// 正
    Positive(Program),
}

/// 和と、足した項の大きさ
struct Sum {
    value: Program,
    size: Program,
}

pub(crate) struct Quotient {
    /// N の 0 〜 m 階
    top: Vec<Sum>,
    /// D の m 階
    below: Sum,
    needs: Vec<Need>,
}

fn node_count(e: &Expr) -> usize {
    let n = std::cell::Cell::new(0usize);
    e.rewrite(&|_| {
        n.set(n.get() + 1);
        None
    });
    n.get()
}

fn one(p: &Program, cols: &[&[f64]], n: usize) -> Vec<f64> {
    let mut out = vec![C::default(); n];
    p.eval_batch(cols, &mut out);
    out.into_iter().map(limit::real_sample).collect()
}

/// 足し引きした項の並び
fn terms(e: &Expr, minus: bool, out: &mut Vec<Expr>) {
    match e {
        Expr::Bin(BinOp::Add, a, b) => {
            terms(a, minus, out);
            terms(b, minus, out);
        }
        Expr::Bin(BinOp::Sub, a, b) => {
            terms(a, minus, out);
            terms(b, !minus, out);
        }
        Expr::Neg(a) => terms(a, !minus, out),
        Expr::Bin(BinOp::Mul, a, b) if matches!(**a, Expr::Num(_)) || matches!(**b, Expr::Num(_)) => {
            let (k, b) = if matches!(**a, Expr::Num(_)) { (a, b) } else { (b, a) };
            let mut inner = Vec::new();
            terms(b, minus, &mut inner);
            out.extend(inner.into_iter().map(|t| diff::mul((**k).clone(), t)));
        }
        _ => out.push(if minus { diff::neg(e.clone()) } else { e.clone() }),
    }
}

struct Build<'a> {
    var: &'a str,
    target: &'a Expr,
    coords: &'a [&'a str],
    params: &'a Params,
}

impl Build<'_> {
    fn at(&self, e: &Expr) -> Expr {
        e.substitute(&|n| (n == self.var).then(|| self.target.clone()))
    }

    fn compile(&self, e: &Expr) -> Option<Program> {
        Program::compile_with(e, self.coords, self.params).ok()
    }

    /// 項の並びを、極限の点での和と大きさの命令列に
    fn sum(&self, items: &[Expr]) -> Option<Sum> {
        let at: Vec<Expr> = items.iter().map(|t| self.at(t)).collect();
        let total = |f: &dyn Fn(&Expr) -> Expr| at.iter().fold(Expr::Num(0.0), |s, t| diff::add(s, f(t)));
        Some(Sum { value: self.compile(&total(&|t| t.clone()))?, size: self.compile(&total(&|t| Expr::Call(Func::Abs, vec![t.clone()])))? })
    }

    /// 試しの座標での（値, 大きさ）
    fn trial(&self, s: &Sum) -> Vec<(f64, f64)> {
        let cols: Vec<Vec<f64>> = (0..self.coords.len()).map(|k| TRIALS.iter().map(|v| v + 0.217 * k as f64).collect()).collect();
        let refs: Vec<&[f64]> = cols.iter().map(Vec::as_slice).collect();
        one(&s.value, &refs, TRIALS.len()).into_iter().zip(one(&s.size, &refs, TRIALS.len())).collect()
    }

    /// 極限の点で、いつも 0 か
    fn vanishes(&self, e: &Expr) -> bool {
        let mut items = Vec::new();
        terms(e, false, &mut items);
        self.sum(&items).is_some_and(|s| {
            let v = self.trial(&s);
            v.iter().any(|(a, _)| a.is_finite()) && v.iter().filter(|(a, _)| a.is_finite()).all(|(a, size)| a.abs() <= ZERO * size)
        })
    }

    /// 分子と、極限の点で 0 になる分母に分ける
    fn fraction(&self, e: &Expr) -> (Expr, Expr) {
        let one = || Expr::Num(1.0);
        if !e.uses_var(self.var) {
            return (e.clone(), one());
        }
        match e {
            Expr::Neg(a) => {
                let (n, d) = self.fraction(a);
                (diff::neg(n), d)
            }
            Expr::Bin(BinOp::Mul, a, b) => {
                let ((n, d), (p, q)) = (self.fraction(a), self.fraction(b));
                (diff::mul(n, p), diff::mul(d, q))
            }
            Expr::Bin(BinOp::Div, a, b) if b.uses_var(self.var) && self.vanishes(b) => {
                let (n, d) = self.fraction(a);
                (n, diff::mul(d, (**b).clone()))
            }
            Expr::Bin(BinOp::Div, a, b) if !b.uses_var(self.var) => {
                let (n, d) = self.fraction(a);
                (diff::div(n, (**b).clone()), d)
            }
            Expr::Bin(BinOp::Pow, a, k) if matches!(&**k, Expr::Neg(m) if matches!(&**m, Expr::Num(m) if *m >= 1.0 && m.fract() == 0.0)) && self.vanishes(a) => {
                let Expr::Neg(m) = &**k else { return (e.clone(), one()) };
                (one(), diff::pow((**a).clone(), (**m).clone()))
            }
            Expr::Bin(op @ (BinOp::Add | BinOp::Sub), a, b) => {
                let ((n, d), (p, q)) = (self.fraction(a), self.fraction(b));
                let join = |x, y| if *op == BinOp::Add { diff::add(x, y) } else { diff::sub(x, y) };
                if d == q {
                    (join(n, p), d)
                } else {
                    (join(diff::mul(n, q.clone()), diff::mul(p, d.clone())), diff::mul(d, q))
                }
            }
            _ => (e.clone(), one()),
        }
    }

    /// 式がそばで解析的になる条件。知らない節があれば None
    fn needs(&self, e: &Expr, out: &mut Vec<Need>) -> Option<()> {
        let mut need = |positive: bool, e: &Expr| -> Option<()> {
            let e = self.at(e);
            let p = self.compile(&e)?;
            out.push(if positive { Need::Positive(p) } else { Need::NonZero(p) });
            Some(())
        };
        match e {
            Expr::Num(_) | Expr::Const(_) | Expr::Var(_) => {}
            Expr::Neg(a) => self.needs(a, out)?,
            Expr::Bin(op, a, b) => {
                match op {
                    BinOp::Add | BinOp::Sub | BinOp::Mul => {}
                    BinOp::Div => need(false, b)?,
                    BinOp::Pow => {
                        let whole = |e: &Expr| matches!(e, Expr::Num(v) if v.fract() == 0.0);
                        match &**b {
                            k if whole(k) => {}
                            Expr::Neg(k) if whole(k) => need(false, a)?,
                            _ => need(true, a)?,
                        }
                    }
                }
                self.needs(a, out)?;
                self.needs(b, out)?;
            }
            Expr::Call(f, args) => {
                let [u] = args.as_slice() else { return None };
                let inside = || diff::sub(Expr::Num(1.0), diff::mul(u.clone(), u.clone()));
                match f {
                    Func::Sin | Func::Cos | Func::Exp | Func::Sinh | Func::Cosh | Func::Tanh | Func::Atan | Func::Asinh => {}
                    Func::Tan | Func::Sec => need(false, &Expr::Call(Func::Cos, vec![u.clone()]))?,
                    Func::Cot | Func::Csc => need(false, &Expr::Call(Func::Sin, vec![u.clone()]))?,
                    Func::Ln | Func::Log10 | Func::Sqrt => need(true, u)?,
                    Func::Asin | Func::Acos | Func::Atanh => need(true, &inside())?,
                    Func::Acosh => need(true, &diff::sub(u.clone(), Expr::Num(1.0)))?,
                    Func::Abs => need(false, u)?,
                    _ => return None,
                }
                self.needs(u, out)?;
            }
            _ => return None,
        }
        Some(())
    }
}

impl Quotient {
    /// `body` は座標と極限の変数 `var` の式、`target` は座標の式。この形で扱えなければ None
    pub(crate) fn new(body: &Expr, var: &str, target: &Expr, coords: &[&str], params: &Params) -> Option<Quotient> {
        if target.infinity_sign().is_some() || crate::parser::uses_i(body) || params.values().any(|v| v.im != 0.0) {
            return None;
        }
        let b = Build { var, target, coords, params };
        let (n, d) = b.fraction(body);
        let mut needs = Vec::new();
        b.needs(&n, &mut needs)?;
        b.needs(&d, &mut needs)?;
        let split = |e: &Expr| {
            let mut out = Vec::new();
            terms(e, false, &mut out);
            out
        };
        let next = |items: &[Expr]| -> Option<Vec<Expr>> {
            let v: Vec<Expr> = items.iter().map(|t| diff::diff(t, var).ok()).collect::<Option<_>>()?;
            (v.iter().map(node_count).sum::<usize>() <= MAX_NODES).then_some(v)
        };
        let (mut n, mut d) = (split(&n), split(&d));
        let mut top = Vec::new();
        for k in 0..=MAX_ORDER {
            top.push(b.sum(&n)?);
            let below = b.sum(&d)?;
            if b.trial(&below).iter().any(|(v, size)| v.is_finite() && v.abs() > ZERO * size) {
                return Some(Quotient { top, below, needs });
            }
            if k < MAX_ORDER {
                (n, d) = (next(&n)?, next(&d)?);
            }
        }
        None
    }

    /// 点ごとの極限。確かめられない点は None
    pub(crate) fn values(&self, coords: &[&[f64]], m: usize) -> Vec<Option<f64>> {
        let mut good = vec![true; m];
        let mut keep = |v: Vec<f64>, ok: &dyn Fn(f64) -> bool| good.iter_mut().zip(v).for_each(|(g, v)| *g &= v.is_finite() && ok(v));
        for need in &self.needs {
            match need {
                Need::NonZero(p) => keep(one(p, coords, m), &|v| v.abs() > 1e-13),
                Need::Positive(p) => keep(one(p, coords, m), &|v| v > 1e-13),
            }
        }
        let (last, low) = self.top.split_last().expect("0 階はいつもある");
        for s in low {
            let size = one(&s.size, coords, m);
            let value = one(&s.value, coords, m);
            good.iter_mut().zip(value.iter().zip(&size)).for_each(|(g, (v, size))| *g &= v.abs() <= ZERO * size);
        }
        let (n, d, size) = (one(&last.value, coords, m), one(&self.below.value, coords, m), one(&self.below.size, coords, m));
        (0..m).map(|i| (good[i] && d[i].abs() > ZERO * size[i]).then(|| n[i] / d[i]).filter(|v| v.is_finite())).collect()
    }
}

/// 座標を使わない極限の値。分母が極限の点で 0 にならない式（続いているだけの式）は None
pub(crate) fn at_point(body: &Expr, var: &str, point: f64, params: &Params) -> Option<f64> {
    let q = point.is_finite().then(|| Quotient::new(body, var, &Expr::Num(point), &[], params))??;
    (q.top.len() > 1).then(|| q.values(&[], 1)[0])?
}
