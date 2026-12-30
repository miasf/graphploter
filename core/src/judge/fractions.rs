//! 分母の 0 で切れる方程式 $\frac1x=0$・$\frac{x^2+1}x=1$ を、分子と分母に分けて解く。
//!
//! 分母が 0 の点のまわりでは値が限りなく大きくなり、区間の計算では「解が無い」と言えない。
//! $\frac ND=0$ の解は、$N=0$ の解のうち、途中のどの分母も 0 でないものの全部

use crate::diff::{add, mul, neg, sub};
use crate::parser::{BinOp, Expr};

/// 分子・分母・0 になってはいけない式
pub(super) struct Fraction {
    pub up: Expr,
    down: Expr,
    pub holes: Vec<Expr>,
}

/// `var` を含む分母があれば、1 つの分数に
pub(super) fn split(e: &Expr, var: &str) -> Option<Fraction> {
    let f = read(e, var);
    (!f.holes.is_empty()).then_some(f)
}

fn read(e: &Expr, var: &str) -> Fraction {
    let one = Expr::Num(1.0);
    let whole = |e: Expr| Fraction { up: e, down: Expr::Num(1.0), holes: Vec::new() };
    match e {
        Expr::Neg(a) => {
            let a = read(a, var);
            Fraction { up: neg(a.up), ..a }
        }
        Expr::Bin(op @ (BinOp::Add | BinOp::Sub), a, b) => {
            let (a, b) = (read(a, var), read(b, var));
            let join = if *op == BinOp::Add { add } else { sub };
            let holes = [a.holes, b.holes].concat();
            if a.down == b.down {
                return Fraction { up: join(a.up, b.up), down: a.down, holes };
            }
            Fraction { up: join(mul(a.up, b.down.clone()), mul(b.up, a.down.clone())), down: mul(a.down, b.down), holes }
        }
        Expr::Bin(BinOp::Mul, a, b) => {
            let (a, b) = (read(a, var), read(b, var));
            Fraction { up: mul(a.up, b.up), down: mul(a.down, b.down), holes: [a.holes, b.holes].concat() }
        }
        Expr::Bin(BinOp::Div, a, b) if b.uses_var(var) => {
            let (a, b) = (read(a, var), read(b, var));
            let mut holes = [a.holes, b.holes].concat();
            holes.push(b.up.clone());
            Fraction { up: mul(a.up, b.down), down: mul(a.down, b.up), holes }
        }
        Expr::Bin(BinOp::Div, a, b) => {
            let a = read(a, var);
            Fraction { up: a.up, down: mul(a.down, (**b).clone()), holes: a.holes }
        }
        Expr::Bin(BinOp::Pow, a, k) => match **k {
            Expr::Num(n) if n.fract() == 0.0 && n != 0.0 && n.abs() <= 64.0 => {
                let a = read(a, var);
                let to = |e: Expr| if e == one { e } else { crate::diff::pow(e, Expr::Num(n.abs())) };
                let (up, down) = (to(a.up.clone()), to(a.down));
                let mut holes = a.holes;
                if n > 0.0 {
                    return Fraction { up, down, holes };
                }
                if a.up.uses_var(var) {
                    holes.push(a.up);
                }
                Fraction { up: down, down: up, holes }
            }
            _ => whole(e.clone()),
        },
        e => whole(e.clone()),
    }
}
