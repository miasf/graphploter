//! 記号の不定積分（積分定数を省いた形）。表で扱える形だけを積分し、扱えなければ None を返す
//! （呼び出し側 `expand.rs` は、そのとき数値の $\int_0^x f(t)\,dt$ にする）。
//!
//! 扱う形: 変数を含まない式（c → c x）、和・差・定数倍・定数での割り算、
//! 中身が 1 次式 $u = a x + b$（a, b は x を含まない）の基本の関数:
//! $u^n$（$n \ne -1$）、$\frac{1}{u}$・$u^{-1}$（→ $\ln|u|$）、$\sqrt u$、$c^u$、$e^u$、$\sin u$、$\cos u$、$\tan u$、$\sinh u$、$\cosh u$。
//! 結果を微分すると元の式に戻ることを、テストで確かめる。

use crate::diff::{add, diff, div, mul, neg, pow, sub};
use crate::functions::Func;
use crate::parser::{BinOp, Expr};

fn num(v: f64) -> Expr {
    Expr::Num(v)
}

fn c1(f: Func, a: Expr) -> Expr {
    Expr::Call(f, vec![a])
}

/// u が x の 1 次式なら、その傾き a（x を含まない式）
fn linear_slope(u: &Expr, var: &str) -> Option<Expr> {
    let a = diff(u, var).ok()?;
    (!a.uses_var(var)).then_some(a)
}

/// 原始関数 `big / den`（`den` は x を含まない式: 1 次式の傾き a・a(n + 1)・a ln c）。`den` がパラメータの式なら、0 になる所で
/// 割らないように、`den = 0` の枝を持つ場合分けで包む: そのとき中身 `e` は x を含まない定数（cos(0·x)・e^{0·x}・1^x）なので、
/// 原始関数は x·e（#301。スライダー a = 0 で ∫cos(ax) dx が sin(0)/0 になり、曲線が全部消えていた）。数の式なら値で決める
fn over(big: Expr, den: Expr, e: &Expr, var: &str) -> Expr {
    let x = Expr::Var(var.to_string());
    let mut vars = Vec::new();
    den.collect_vars(&mut vars);
    if vars.is_empty() {
        let zero = crate::eval::Program::compile(&den, &[]).is_ok_and(|p| {
            let mut out = [num_complex::Complex64::new(0.0, 0.0)];
            p.eval_batch(&[], &mut out);
            out[0] == num_complex::Complex64::new(0.0, 0.0)
        });
        return if zero { mul(e.clone(), x) } else { div(big, den) };
    }
    // [条件 1 つ, 厳密, 余裕 |den| > 0, big / den, それ以外: x·e]（[`Func::Piece`] の並び）
    Expr::Call(Func::Piece, vec![num(1.0), num(1.0), c1(Func::Abs, den.clone()), div(big, den), num(0.0), num(0.0), mul(e.clone(), x)])
}

/// x を含まない値として読める数（−1 の判定などに使う）
fn as_num(e: &Expr) -> Option<f64> {
    match e {
        Expr::Num(v) => Some(*v),
        Expr::Neg(a) => as_num(a).map(|v| -v),
        _ => None,
    }
}

/// 1 以上の奇数の整数の数なら、その値（実数の n 乗根の n）
fn odd_index(e: &Expr) -> Option<f64> {
    as_num(e).filter(|&n| n >= 1.0 && crate::functions::real_surd(1.0, n).is_some())
}

/// `e` の x での不定積分。扱えなければ None
pub fn antiderivative(e: &Expr, var: &str) -> Option<Expr> {
    let x = Expr::Var(var.to_string());
    if !e.uses_var(var) {
        return Some(mul(e.clone(), x));
    }
    match e {
        Expr::Var(_) => Some(div(pow(x, num(2.0)), num(2.0))),
        Expr::Neg(a) => antiderivative(a, var).map(neg),
        Expr::Bin(BinOp::Add, a, b) => Some(add(antiderivative(a, var)?, antiderivative(b, var)?)),
        Expr::Bin(BinOp::Sub, a, b) => Some(sub(antiderivative(a, var)?, antiderivative(b, var)?)),
        Expr::Bin(BinOp::Mul, a, b) if !a.uses_var(var) => Some(mul((**a).clone(), antiderivative(b, var)?)),
        Expr::Bin(BinOp::Mul, a, b) if !b.uses_var(var) => Some(mul(antiderivative(a, var)?, (**b).clone())),
        Expr::Bin(BinOp::Div, a, b) if !b.uses_var(var) => Some(div(antiderivative(a, var)?, (**b).clone())),
        // c / u（u は 1 次式）→ c ln|u| / a
        Expr::Bin(BinOp::Div, c, u) if !c.uses_var(var) => {
            let a = linear_slope(u, var)?;
            Some(over(mul((**c).clone(), c1(Func::Ln, c1(Func::Abs, (**u).clone()))), a, e, var))
        }
        Expr::Bin(BinOp::Pow, u, n) if !n.uses_var(var) => {
            let a = linear_slope(u, var)?;
            if as_num(n) == Some(-1.0) {
                return Some(over(c1(Func::Ln, c1(Func::Abs, (**u).clone())), a, e, var));
            }
            // 指数が −1 になりうる式（パラメータ）は扱わない（−1 のとき 0 で割る）
            as_num(n)?;
            let n1 = add((**n).clone(), num(1.0));
            Some(over(pow((**u).clone(), n1.clone()), mul(n1, a), e, var))
        }
        // c^u（c は x を含まない）→ c^u / (a ln c)
        Expr::Bin(BinOp::Pow, c, u) if !c.uses_var(var) => {
            let a = linear_slope(u, var)?;
            Some(over(e.clone(), mul(a, c1(Func::Ln, (**c).clone())), e, var))
        }
        // 実数の n 乗根（n は 1 以上の奇数。#165）: ∫ surd(u, n) = n/(n+1) · u · surd(u, n) / a
        Expr::Call(Func::Surd, args) if args.len() == 2 && odd_index(&args[1]).is_some() => {
            let n = odd_index(&args[1])?;
            let a = linear_slope(&args[0], var)?;
            Some(over(mul(num(n / (n + 1.0)), mul(args[0].clone(), e.clone())), a, e, var))
        }
        Expr::Call(f, args) if args.len() == 1 => {
            let u = args[0].clone();
            let a = linear_slope(&u, var)?;
            let base = match f {
                Func::Sin => neg(c1(Func::Cos, u)),
                Func::Cos => c1(Func::Sin, u),
                Func::Tan => neg(c1(Func::Ln, c1(Func::Abs, c1(Func::Cos, u)))),
                Func::Exp => c1(Func::Exp, u),
                Func::Sinh => c1(Func::Cosh, u),
                Func::Cosh => c1(Func::Sinh, u),
                // √u = u^(1/2) → (2/3) u^(3/2)
                Func::Sqrt => mul(num(2.0 / 3.0), pow(u, num(1.5))),
                _ => return None,
            };
            Some(over(base, a, e, var))
        }
        _ => None,
    }
}

/// 区間の途中に極や実数の定義域の端を作らない形だけ、不定積分の差で定積分を計算する。
pub(crate) fn regular_antiderivative(e: &Expr, var: &str) -> Option<Expr> {
    fn regular(e: &Expr, var: &str) -> bool {
        if !e.uses_var(var) { return true; }
        match e {
            Expr::Var(_) => true,
            Expr::Neg(a) => regular(a, var),
            Expr::Bin(BinOp::Add | BinOp::Sub | BinOp::Mul, a, b) => regular(a, var) && regular(b, var),
            Expr::Bin(BinOp::Div, a, b) => !b.uses_var(var) && regular(a, var),
            Expr::Bin(BinOp::Pow, a, b) => {
                (as_num(b).is_some_and(|p| p >= 0.0 && p.fract() == 0.0) && regular(a, var))
                    || (matches!(&**a, Expr::Const(crate::parser::Constant::E)) && regular(b, var))
            }
            Expr::Call(Func::Sin | Func::Cos | Func::Exp | Func::Sinh | Func::Cosh, args) => args.iter().all(|a| regular(a, var)),
            // 奇数乗根はどこでも定義されて連続
            Expr::Call(Func::Surd, args) if args.len() == 2 && odd_index(&args[1]).is_some() => regular(&args[0], var),
            _ => false,
        }
    }
    if regular(e, var) { antiderivative(e, var) } else { None }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::eval::Program;
    use crate::parser::parse;
    use num_complex::Complex64 as C;

    fn eval_at(e: &Expr, x: f64) -> f64 {
        let p = Program::compile(e, &["x", "y"]).unwrap();
        let mut out = [C::new(0.0, 0.0)];
        p.eval_batch(&[&[x], &[0.7]], &mut out);
        crate::eval::as_real(out[0])
    }

    /// 不定積分を微分すると元に戻る（中心差分で確かめる）
    fn check(src: &str) {
        let f = parse(src).unwrap();
        let big_f = antiderivative(&f, "x").unwrap_or_else(|| panic!("{src} が積分できない"));
        for x in [0.3, 0.9, 1.7, 2.6] {
            let h = 1e-5;
            let d = (eval_at(&big_f, x + h) - eval_at(&big_f, x - h)) / (2.0 * h);
            let want = eval_at(&f, x);
            assert!((d - want).abs() < 1e-6 * want.abs().max(1.0), "{src} の x = {x}: F' = {d}, f = {want}");
        }
    }

    #[test]
    fn table() {
        for src in [
            "3", "x", "x^2 + 2x + 1", "x^5 / 4 - 3 x^(-2)", "1/x", "2/(3x + 1)", "x^(-1)", "(2x - 1)^3", "sqrt(x)", "sqrt(2x + 1)",
            "sin(x)", "cos(2x + 1)", "surd(x, 3)", "cbrt(2x - 5)", "surd(1 - x, 5)", "tan(x/3)", "exp(3x)", "e^(2x)", "2^x", "sinh(x) + cosh(2x)", "y x^2", "sin(x) y + 1",
            "-(x^2)", "(x^3 + 1)/2",
        ] {
            check(src);
        }
    }

    #[test]
    fn not_in_table() {
        for src in ["exp(-x^2)", "sin(x)/x", "x sin(x)", "sin(x^2)", "x^y"] {
            assert!(antiderivative(&parse(src).unwrap(), "x").is_none(), "{src}");
        }
    }
}
