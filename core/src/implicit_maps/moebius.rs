//! 複素数の変数の一次分数変換 $f(z)=\frac{az+b}{cz+d}$ の逆 $f^{-1}(w)=\frac{dw-b}{-cw+a}$（検算 q11）。
//!
//! 条件 $f(z)=w$ を実数で解く道（[`super::real`]）は、値が複素数の行 $f^{-1}(2i)$ に答えられない。変数が $z$・$w$・$\zeta$ か、係数に $i$ が
//! あり、$ad-bc\ne0$ なら、逆の式をそのまま定義の行にする。$1$ 次式 $az+b$ も同じ（$c=0$）

use super::text;
use crate::eval::Params;
use crate::parser::{BinOp, Constant, Expr};

/// 1 次式の（定数の項, 係数）
type Line = (Expr, Expr);

fn num(v: f64) -> Expr {
    Expr::Num(v)
}

fn linear(e: &Expr, x: &str) -> Option<Line> {
    use crate::diff::{add, div, mul, neg, sub};
    if !e.uses_var(x) {
        return Some((e.clone(), num(0.0)));
    }
    match e {
        Expr::Var(v) if v == x => Some((num(0.0), num(1.0))),
        Expr::Neg(a) => linear(a, x).map(|(p, q)| (neg(p), neg(q))),
        Expr::Bin(op @ (BinOp::Add | BinOp::Sub), a, b) => {
            let ((p, q), (r, s)) = (linear(a, x)?, linear(b, x)?);
            Some(if *op == BinOp::Add { (add(p, r), add(q, s)) } else { (sub(p, r), sub(q, s)) })
        }
        Expr::Bin(BinOp::Mul, a, b) => {
            let (free, own) = if a.uses_var(x) { (b, a) } else { (a, b) };
            let (p, q) = linear(own, x).filter(|_| !free.uses_var(x))?;
            Some((mul((**free).clone(), p), mul((**free).clone(), q)))
        }
        Expr::Bin(BinOp::Div, a, b) if !b.uses_var(x) => linear(a, x).map(|(p, q)| (div(p, (**b).clone()), div(q, (**b).clone()))),
        _ => None,
    }
}

/// 分子と分母
fn fraction(e: &Expr, x: &str) -> Option<(Line, Line)> {
    match e {
        Expr::Neg(a) if a.uses_var(x) => {
            let ((p, q), d) = fraction(a, x)?;
            Some(((crate::diff::neg(p), crate::diff::neg(q)), d))
        }
        Expr::Bin(BinOp::Div, a, b) if b.uses_var(x) => Some((linear(a, x)?, linear(b, x)?)),
        _ => Some((linear(e, x)?, (num(1.0), num(0.0)))),
    }
}

/// 計算エンジンの文（虚数単位も）
fn plain(e: &Expr) -> Option<String> {
    const UNIT: &str = "ⅈ";
    let e = e.rewrite(&|x| matches!(x, Expr::Const(Constant::I)).then(|| Expr::Var(UNIT.into())));
    text::plain(&e).map(|t| t.replace(&crate::views::written(UNIT), "(i)"))
}

/// 関数の右辺 `body`（引数 `x`）の逆の、文字 `t` の式の文。一次分数変換でないか、実数の行なら None
pub(super) fn inverse(body: &str, x: &str, t: &str, params: &Params) -> Option<String> {
    let e = crate::parser::parse(body).ok()?;
    if !matches!(x, "z" | "w" | "zeta") && !crate::parser::uses_i(&e) || !e.uses_var(x) {
        return None;
    }
    let ((b, a), (d, c)) = fraction(&e, x)?;
    let [a, b, c, d] = [plain(&a)?, plain(&b)?, plain(&c)?, plain(&d)?];
    // ad − bc = 0 なら定数の関数で、逆は無い
    let det = crate::expand::isolated(|| crate::equation::eval_constant_complex(&format!("({a})*({d})-({b})*({c})"), params)).ok()?;
    (det.norm() > 1e-12).then(|| format!("((({d})*{t}-({b}))/(({a})-({c})*{t}))"))
}
