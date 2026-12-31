//! 第 2 種スターリング数 $S(n,k)$（$n$ 個の区別するものを、$k$ 個の空でない組に分ける数）の入った、番号の文字の等式。
//!
//! 1. 全射の数の和 $\sum_{j=0}^k(-1)^{k-j}\binom kjj^n$・$\sum_{j=0}^k(-1)^j\binom kj(k-j)^n$ は $k!\,S(n,k)$
//! 2. $S(n+1,k)=kS(n,k)+S(n,k-1)$ で、上の番号のずれを、いちばん小さいものにそろえる（上の番号が 0 以上のとき）
//! 3. $S(n,n)=1$
//!
//! 第 1 種（符号なし）$c(n,k)$ も、$c(n+1,k)=n\,c(n,k)+c(n,k-1)$ で同じように
//!
//! 残った $S(\cdot,\cdot)$ を 1 つずつの文字と見て、両辺が同じ式になれば等しい（逆は言わない）

use std::cell::RefCell;

use crate::eval::Params;
use crate::functions::Func;
use crate::parser::{BinOp, Chain, Expr, Formula, Rel};

/// ずれをそろえる段の数の目安
const STEPS: i64 = 8;

fn num(v: f64) -> Expr {
    Expr::Num(v)
}

fn bin(op: BinOp, a: Expr, b: Expr) -> Expr {
    Expr::Bin(op, Box::new(a), Box::new(b))
}

fn call(f: Func, v: Vec<Expr>) -> Expr {
    Expr::Call(f, v)
}

struct Work<'a> {
    whole: &'a [String],
    sure: &'a dyn Fn(Formula) -> bool,
    params: &'a Params,
}

impl Work<'_> {
    fn same(&self, a: &Expr, b: &Expr, more: &[String]) -> bool {
        let free: Vec<String> = self.whole.iter().chain(more).cloned().collect();
        a == b || crate::discrete::letters::proved(a, b, &free, &free, self.params)
    }

    fn at_least(&self, a: &Expr, b: Expr) -> bool {
        (self.sure)(Formula::Chain(Chain { exprs: vec![a.clone(), b], rels: vec![Rel::Ge], pos: vec![0; 2] }))
    }

    /// 番号の差 a − b が整数の数なら、その数
    fn gap(&self, a: &Expr, b: &Expr) -> Option<i64> {
        (-STEPS..=STEPS).find(|d| self.same(a, &bin(BinOp::Add, b.clone(), num(*d as f64)), &[]))
    }

    /// $\sum_{k=0}^nc(n,k)=n!$（どの置換も、巡回の個数は 0 から n のどれか）
    fn cycles(&self, e: &Expr) -> Option<Expr> {
        let Expr::Binder { op, var: k, args, body } = e else { return None };
        let ([lo, n], "sum") = (args.as_slice(), op.as_str()) else { return None };
        let Expr::Call(Func::Stirling1, v) = &**body else { return None };
        // c(n,0) = 0（n ≥ 1）なので、下の端は 0 でも 1 でもよい
        let from = *lo == num(0.0) && self.at_least(n, num(0.0)) || *lo == num(1.0) && self.at_least(n, num(1.0));
        let own = v[1] == Expr::Var(k.clone()) && !v[0].uses_var(k) && self.same(&v[0], n, &[]);
        (from && own).then(|| call(Func::Gamma, vec![bin(BinOp::Add, n.clone(), num(1.0))]))
    }

    /// 1. の和
    fn onto(&self, e: &Expr) -> Option<Expr> {
        let Expr::Binder { op, var: j, args, body } = e else { return None };
        let ([lo, k], "sum") = (args.as_slice(), op.as_str()) else { return None };
        if *lo != num(0.0) || k.infinity_sign().is_some() || k.uses_var(j) || self.whole.contains(j) {
            return None;
        }
        // 底が j か k − j のべき
        let found = RefCell::new(None);
        let back = bin(BinOp::Sub, k.clone(), Expr::Var(j.clone()));
        body.rewrite(&|x| {
            if let Expr::Bin(BinOp::Pow, a, n) = x {
                if a.uses_var(j) && !n.uses_var(j) && !matches!(**n, Expr::Num(_)) && found.borrow().is_none() {
                    let own = std::slice::from_ref(j);
                    if self.same(a, &Expr::Var(j.clone()), own) {
                        *found.borrow_mut() = Some((false, (**n).clone()));
                    } else if self.same(a, &back, own) {
                        *found.borrow_mut() = Some((true, (**n).clone()));
                    }
                }
            }
            None
        });
        let (turned, n) = found.into_inner()?;
        let (base, sign) = if turned { (back.clone(), Expr::Var(j.clone())) } else { (Expr::Var(j.clone()), back) };
        let want = bin(BinOp::Mul, bin(BinOp::Mul, bin(BinOp::Pow, num(-1.0), sign), call(Func::NCr, vec![k.clone(), Expr::Var(j.clone())])), bin(BinOp::Pow, base, n.clone()));
        // 指数・上の端は 0 以上
        if !self.same(body, &want, std::slice::from_ref(j)) || !self.at_least(&n, num(0.0)) || !self.at_least(k, num(0.0)) {
            return None;
        }
        Some(bin(BinOp::Mul, call(Func::Gamma, vec![bin(BinOp::Add, k.clone(), num(1.0))]), call(Func::Stirling2, vec![n, k.clone()])))
    }

    /// 2. と 3.。`all` は、出てくる S の番号の組
    fn lowered(&self, e: &Expr, bases: &[Expr]) -> Option<Expr> {
        let failed = std::cell::Cell::new(false);
        let out = e.rewrite(&|x| {
            let Expr::Call(f @ (Func::Stirling2 | Func::Stirling1), v) = x else { return None };
            let [n, k] = v.as_slice() else { return None };
            if self.same(n, k, &[]) && self.at_least(n, num(0.0)) {
                return Some(num(1.0));
            }
            for b in bases {
                let Some(d) = self.gap(n, b) else { continue };
                if d < 0 || !self.at_least(b, num(0.0)) {
                    continue;
                }
                return Some(step(*f, b, k, d));
            }
            failed.set(true);
            None
        });
        (!failed.get()).then_some(out)
    }
}

/// $S(b+d,k)$ を、$S(b,\cdot)$ の式に
fn step(f: Func, b: &Expr, k: &Expr, d: i64) -> Expr {
    if d == 0 {
        return call(f, vec![b.clone(), k.clone()]);
    }
    let less = match k {
        Expr::Bin(BinOp::Sub, a, c) if matches!(**c, Expr::Num(_)) => {
            let Expr::Num(c) = **c else { unreachable!() };
            bin(BinOp::Sub, (**a).clone(), num(c + 1.0))
        }
        k => bin(BinOp::Sub, k.clone(), num(1.0)),
    };
    let times = if f == Func::Stirling2 { k.clone() } else { bin(BinOp::Add, b.clone(), num((d - 1) as f64)) };
    bin(BinOp::Add, bin(BinOp::Mul, times, step(f, b, k, d - 1)), step(f, b, &less, d - 1))
}

/// $a=b$ が、番号 `whole` のどの値でも成り立つと示せるか
pub(super) fn same(a: &Expr, b: &Expr, whole: &[String], sure: &dyn Fn(Formula) -> bool, params: &Params) -> bool {
    let w = Work { whole, sure, params };
    let hit = std::cell::Cell::new(false);
    let sums = |e: &Expr| {
        e.rewrite(&|x| {
            let out = w.onto(x).or_else(|| w.cycles(x));
            hit.set(hit.get() || out.is_some() || matches!(x, Expr::Call(Func::Stirling2 | Func::Stirling1, _)));
            out
        })
    };
    let (a, b) = (sums(a), sums(b));
    if !hit.get() {
        return false;
    }
    // いちばん小さい上の番号
    let uppers = RefCell::new(Vec::<Expr>::new());
    for e in [&a, &b] {
        e.rewrite(&|x| {
            if let Expr::Call(Func::Stirling2 | Func::Stirling1, v) = x {
                let mut u = uppers.borrow_mut();
                match u.iter().position(|m| w.gap(&v[0], m).is_some()) {
                    Some(i) => {
                        if w.gap(&v[0], &u[i]).is_some_and(|d| d < 0) {
                            u[i] = v[0].clone();
                        }
                    }
                    None => u.push(v[0].clone()),
                }
            }
            None
        });
    }
    let bases = uppers.into_inner();
    let (Some(a), Some(b)) = (w.lowered(&a, &bases), w.lowered(&b, &bases)) else { return false };
    // S(·, ·) を 1 つずつの文字に
    let atoms = RefCell::new(Vec::<(Func, Expr, Expr)>::new());
    let named = |e: &Expr| {
        e.rewrite(&|x| {
            let Expr::Call(f @ (Func::Stirling2 | Func::Stirling1), v) = x else { return None };
            let mut all = atoms.borrow_mut();
            let at = all.iter().position(|(g, n, k)| g == f && w.same(n, &v[0], &[]) && w.same(k, &v[1], &[])).unwrap_or_else(|| {
                all.push((*f, v[0].clone(), v[1].clone()));
                all.len() - 1
            });
            Some(Expr::Var(format!("ς{at}")))
        })
    };
    let (a, b) = (named(&a), named(&b));
    let letters: Vec<String> = whole.iter().cloned().chain((0..atoms.borrow().len()).map(|k| format!("ς{k}"))).collect();
    crate::discrete::letters::proved(&a, &b, &letters, whole, params) || super::creative::same(&a, &b, &letters, whole, sure, params)
}
