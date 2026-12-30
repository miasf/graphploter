//! 行の式を、`fieldnum::complex_zeros` の関数に

use fieldnum::complex_zeros::poly::Poly;
use fieldnum::complex_zeros::sheets::{hunted, Solve};
use fieldnum::complex_zeros::{z, Field, Z};
use num_complex::Complex64;

use crate::eval::{Params, Program};
use crate::functions::Func;
use crate::parser::{BinOp, Constant, Expr};

/// 文字を使わない式の値
fn constant(e: &Expr, params: &Params) -> Option<Z> {
    let mut out = [Complex64::new(0.0, 0.0)];
    Program::compile_with(e, &[], params).ok()?.eval_batch(&[], &mut out);
    out[0].is_finite().then(|| z(out[0].re, out[0].im))
}

/// 係数が複素数の多項式として（分母に文字があれば None）
pub(super) fn polynomial(e: &Expr, vars: &[String], params: &Params) -> Option<Poly> {
    let n = vars.len();
    if !vars.iter().any(|v| e.uses_var(v)) {
        return Some(Poly::new(n, [(vec![0; n], constant(e, params)?)]));
    }
    let sub = |e: &Expr| polynomial(e, vars, params);
    let sum = |a: Poly, b: Poly, k: f64| Poly::new(n, a.terms.into_iter().chain(b.terms.into_iter().map(|(e, c)| (e, c.scale(k)))));
    let product = |a: &Poly, b: &Poly| {
        crate::exact::spend((a.terms.len() * b.terms.len()) as u64);
        (a.terms.len() * b.terms.len() < 40_000).then(|| Poly::new(n, a.terms.iter().flat_map(|(e, c)| b.terms.iter().map(move |(f, d)| (e.iter().zip(f).map(|(x, y)| x + y).collect(), *c * *d)))))
    };
    let number = |p: &Poly| if p.degree() == 0 { Some(p.terms.first().map_or(Z::ZERO, |t| t.1)) } else { None };
    match e {
        Expr::Var(v) => {
            let k = vars.iter().position(|n| n == v)?;
            Some(Poly::new(n, [((0..n).map(|j| u32::from(j == k)).collect(), Z::ONE)]))
        }
        Expr::Neg(a) => Some(sum(Poly::new(n, []), sub(a)?, -1.0)),
        Expr::Bin(BinOp::Add, a, b) => Some(sum(sub(a)?, sub(b)?, 1.0)),
        Expr::Bin(BinOp::Sub, a, b) => Some(sum(sub(a)?, sub(b)?, -1.0)),
        Expr::Bin(BinOp::Mul, a, b) => product(&sub(a)?, &sub(b)?),
        Expr::Bin(BinOp::Div, a, b) => {
            let d = number(&sub(b)?).filter(|d| *d != Z::ZERO)?;
            product(&sub(a)?, &Poly::new(n, [(vec![0; n], Z::ONE / d)]))
        }
        Expr::Bin(BinOp::Pow, a, b) => {
            let k = number(&sub(b)?).filter(|k| k.im == 0.0 && (0.0..=200.0).contains(&k.re) && k.re.fract() == 0.0)?.re as u32;
            let a = sub(a)?;
            (0..k).try_fold(Poly::new(n, [(vec![0; n], Z::ONE)]), |p, _| product(&p, &a))
        }
        _ => None,
    }
}

/// 書いたままの式を計算する関数
pub(super) struct Written {
    n: usize,
    prog: Program,
    real: bool,
    holomorphic: bool,
}

/// 文字のある所が、四則・整数乗・$e^z$ などの正則な関数だけか
fn holomorphic(e: &Expr, vars: &[String]) -> bool {
    let on = |e: &Expr| holomorphic(e, vars);
    match e {
        _ if !vars.iter().any(|v| e.uses_var(v)) => true,
        Expr::Var(_) => true,
        Expr::Neg(a) => on(a),
        Expr::Bin(BinOp::Pow, a, k) => match &**k {
            Expr::Num(k) if k.fract() == 0.0 => on(a),
            k => matches!(**a, Expr::Const(Constant::E)) && on(k),
        },
        Expr::Bin(_, a, b) => on(a) && on(b),
        Expr::Call(Func::Exp | Func::Sin | Func::Cos | Func::Tan | Func::Sinh | Func::Cosh | Func::Tanh, v) => v.iter().all(on),
        _ => false,
    }
}

impl Written {
    pub fn new(e: &Expr, vars: &[String], params: &Params) -> Option<Written> {
        let names: Vec<String> = (0..2 * vars.len()).map(|k| format!("czpart{k}")).collect();
        let part = |k: usize| Expr::Var(names[k].clone());
        let put = |k: usize| Expr::Bin(BinOp::Add, Box::new(part(2 * k)), Box::new(Expr::Bin(BinOp::Mul, Box::new(Expr::Const(Constant::I)), Box::new(part(2 * k + 1)))));
        let open = e.substitute(&|v: &str| vars.iter().position(|n| n == v).map(put));
        let prog = Program::compile_with(&open, &names.iter().map(String::as_str).collect::<Vec<_>>(), params).ok()?;
        let holo = holomorphic(e, vars);
        let mut out = Written { n: vars.len(), prog, real: false, holomorphic: holo };
        // 値がいつも実数か: 正則なら定数でない限りありえない。ほかは、ばらばらの点の値で
        out.real = !holo && {
            let spots: Vec<Z> = (0..40).map(|k| { let mut a = vec![Z::ZERO; out.n]; a.iter_mut().enumerate().for_each(|(j, c)| { let t = (k * 7 + j * 3 + 1) as f64; *c = z(2.0 * (1.7 * t).sin(), 2.0 * (2.3 * t).cos()) }); out.value(&a) }).filter(|v| v.is_finite()).collect();
            !spots.is_empty() && spots.iter().all(|v| v.im.abs() <= 1e-12 * v.re.abs().max(1.0))
        };
        Some(out)
    }
}

impl Field for Written {
    fn n(&self) -> usize {
        self.n
    }
    fn value(&self, at: &[Z]) -> Z {
        let own: Vec<[f64; 1]> = at.iter().flat_map(|c| [[c.re], [c.im]]).collect();
        let cols: Vec<&[f64]> = own.iter().map(|c| &c[..]).collect();
        let mut out = [Complex64::new(0.0, 0.0)];
        self.prog.eval_batch(&cols, &mut out);
        z(out[0].re, out[0].im)
    }
    fn real(&self) -> bool {
        self.real
    }
    fn holomorphic(&self) -> bool {
        self.holomorphic
    }
}

impl Solve for Written {
    fn solve(&self, k: usize, at: Z, reach: f64) -> Vec<Z> {
        solved(self, k, at, reach)
    }
}

/// 多項式でない式の、1 つの文字の解
pub(super) fn solved(f: &dyn Field, k: usize, at: Z, reach: f64) -> Vec<Z> {
    // 文字 k の 1 次式（w = e^z など）なら、そのまま解ける
    let put = |x: Z| if k == 0 { [x, at] } else { [at, x] };
    let v = [0.0, 1.0, 2.0, -1.5].map(|x| f.value(&put(z(x, 0.0))));
    let slope = v[1] - v[0];
    let size = v.iter().map(|c| c.abs()).fold(0.0, f64::max);
    let line = |x: f64| v[0] + slope.scale(x);
    if slope.abs() > 1e-9 * size && (line(2.0) - v[2]).abs() < 1e-11 * size && (line(-1.5) - v[3]).abs() < 1e-11 * size {
        return vec![-(v[0] / slope)];
    }
    hunted(f, k, at, reach)
}
