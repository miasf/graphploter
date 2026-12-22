//! 式の値と、その丸め誤差の見積もり（走りながら誤差を足していく計算）。桁落ちで意味の無くなった標本
//! （$\frac{1 - \cos s}{s^2}$ の $s = 10^{-9}$ は 0 になる）を、広がりに混ぜないために使う。

use crate::eval::Params;
use crate::functions::Func;
use crate::parser::{BinOp, Constant, Expr};
use num_complex::Complex64 as C;

const UNIT: f64 = 1.2e-16;

/// 式と、変数の並び
#[derive(Clone)]
pub struct Careful {
    expr: Expr,
    vars: Vec<String>,
    params: Params,
}

impl Careful {
    pub fn new(expr: &Expr, vars: &[String], params: &Params) -> Careful {
        Careful { expr: expr.clone(), vars: vars.to_vec(), params: params.clone() }
    }

    /// 点 `x` での丸め誤差の見積もり。`off` は `x` の成分がもう持っている誤差（足りない分は 0）。
    /// 分からない関数・場合分けを含めば `None`、値が決まらない（0 で割る）なら ∞
    pub fn noise(&self, x: &[f64], off: &[f64]) -> Option<f64> {
        self.walk(&self.expr, &(x, off)).map(|(v, e)| if v.is_nan() || e.is_nan() { f64::INFINITY } else { e })
    }

    fn walk(&self, e: &Expr, x: &(&[f64], &[f64])) -> Option<(f64, f64)> {
        Some(match e {
            Expr::Num(v) => (*v, 0.0),
            Expr::Const(Constant::Pi) => (std::f64::consts::PI, UNIT),
            Expr::Const(Constant::E) => (std::f64::consts::E, UNIT),
            Expr::Var(name) => match self.vars.iter().position(|v| v == name) {
                Some(k) => (x.0[k], x.1.get(k).copied().unwrap_or(0.0)),
                None => {
                    let v = self.params.get(name)?;
                    if v.im != 0.0 {
                        return None;
                    }
                    (v.re, 0.0)
                }
            },
            Expr::Neg(a) => {
                let (v, e) = self.walk(a, x)?;
                (-v, e)
            }
            Expr::Bin(op, a, b) => {
                let ((a, ea), (b, eb)) = (self.walk(a, x)?, self.walk(b, x)?);
                bin(*op, (a, ea), (b, eb))
            }
            Expr::Call(f, args) => {
                let args = args.iter().map(|a| self.walk(a, x)).collect::<Option<Vec<_>>>()?;
                call(*f, &args)
            }
            _ => return None,
        })
    }
}

fn bin(op: BinOp, (a, ea): (f64, f64), (b, eb): (f64, f64)) -> (f64, f64) {
    // 0 × ∞ の誤差は数えない（あふれた値は、そのまま正しい）
    let times = |v: f64, e: f64| if e == 0.0 || v == 0.0 { 0.0 } else { v.abs() * e };
    let round = |v: f64, e: f64| if v.is_infinite() { (v, 0.0) } else { (v, e + UNIT * v.abs()) };
    match op {
        BinOp::Add => round(a + b, ea + eb),
        BinOp::Sub => round(a - b, ea + eb),
        BinOp::Mul => round(a * b, times(a, eb) + times(b, ea) + ea * eb),
        BinOp::Div => {
            if b.abs() <= eb || b == 0.0 {
                return (a / b, f64::INFINITY);
            }
            let v = a / b;
            if b.is_infinite() {
                return (v, 0.0);
            }
            round(v, (ea + times(v, eb)) / (b.abs() - eb))
        }
        BinOp::Pow => {
            let v = crate::eval::as_real(C::new(a, 0.0).powc(C::new(b, 0.0)));
            let v = if b.fract() == 0.0 || a > 0.0 { a.powf(b) } else { v };
            if b == 0.0 && eb == 0.0 {
                return (1.0, 0.0);
            }
            if v.is_nan() || v.is_infinite() {
                return (v, if v.is_nan() || a == 0.0 { f64::INFINITY } else { 0.0 });
            }
            if a.abs() <= ea || a == 0.0 {
                // 0 の近く: 0^b の大きさまで
                return (v, if b > 0.0 { (a.abs() + ea).powf(b) } else { f64::INFINITY });
            }
            let ln = if eb == 0.0 { 0.0 } else { a.abs().ln().abs() * eb };
            round(v, v.abs() * (b.abs() * ea / a.abs() + ln))
        }
    }
}

fn call(f: Func, args: &[(f64, f64)]) -> (f64, f64) {
    let at = |x: &[f64]| -> f64 {
        let z: Vec<C> = x.iter().map(|v| C::new(*v, 0.0)).collect();
        crate::eval::as_real(f.call(&z))
    };
    let mid: Vec<f64> = args.iter().map(|a| a.0).collect();
    if f == Func::Abs {
        return (mid[0].abs(), args[0].1);
    }
    if f == Func::Exp && mid[0] > 709.0 {
        return (f64::INFINITY, 0.0);
    }
    let v = at(&mid);
    // 引数を誤差の分だけ動かしたときの、値の動き
    let mut e = 0.0f64;
    for (k, (a, ea)) in args.iter().enumerate().filter(|(_, a)| a.1 > 0.0) {
        for s in [-1.0, 1.0] {
            let mut x = mid.clone();
            x[k] = a + s * ea;
            let w = at(&x);
            e = e.max(if w == v { 0.0 } else if w.is_nan() && *a <= *ea { ea.sqrt() } else { (w - v).abs() });
        }
    }
    (v, if v.is_infinite() { 0.0 } else { e + 2.0 * UNIT * v.abs() })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn noise(text: &str, x: f64) -> f64 {
        let e = crate::parser::parse_with(text, &[]).unwrap();
        let e = crate::expand::expand(&e, &Params::new()).unwrap();
        Careful::new(&e, &["x".into()], &Params::new()).noise(&[x], &[]).unwrap()
    }

    #[test]
    fn cancellation_is_seen() {
        assert!(noise("(1-cos x)/x^2", 1e-2) < 1e-10);
        assert!(noise("(1-cos x)/x^2", 1e-9) > 1.0);
        assert!(noise("(1+x)^(1/x)", 1e-4) < 1e-10);
        assert!(noise("(1+x)^(1/x)", 1e-12) > 1e-5);
        assert_eq!(noise("1/x", 0.0), f64::INFINITY);
        assert!(noise("sin(x)", 1e-3) < 1e-18);
    }
}
