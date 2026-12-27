//! 両辺に掛かった単調な関数を外す（$e^{40x}=e^{40y}$ → $40x=40y$、$\tanh(50x)=\tanh(50y)$ → $50x=50y$、$\tanh(9x)=1$ → 解なし）。
//!
//! 単調な関数 $g$ では $g(u)=g(v)\iff u=v$、$g(u)\le g(v)\iff u\le v$。f64 では、$\tanh$ は 19 を超えるとちょうど 1、$e^u$ は 709 を超えるとあふれるので、
//! 外さずに差を計算すると、飽和した所の全体で値が 0 になり、その縁に本当は無い線が出る（$\tanh(9x)=1$ の $x=2.118$ の縦線）。
//! 外した式は同じ集合で、飽和もあふれも無い。関数を 1 つずつ外側から外すので、$\frac{1}{1+e^{-60x}}$ のような重なった形も同じ道で通る。
//!
//! 外してよいのは、両辺が**いつも実数の式**（座標・実数の文字・実数の定数を、実数を実数に写す計算だけでつないだもの）のとき。
//! 複素数では $e^u$・$\tanh u$ は 1 対 1 でない。割り算の分母は、いつも正と分かる式だけ（$\frac1x=\frac1y$ の原点を足さないように）。

use crate::eval::Params;
use crate::functions::Func;
use crate::parser::{BinOp, Constant, Expr};

/// 両辺を外した結果
#[derive(Debug, Clone, PartialEq)]
pub(crate) enum Peeled {
    /// 新しい両辺と、向きが入れ替わったか（$-u\le-v$ → $u\ge v$）
    Sides(Expr, Expr, bool),
    /// どの点でも左辺 < 右辺
    Below,
    /// どの点でも左辺 > 右辺
    Above,
}

fn bin(op: BinOp, a: Expr, b: Expr) -> Expr {
    Expr::Bin(op, Box::new(a), Box::new(b))
}

/// 定数の式の値（実数で有限のもの）
fn constant(e: &Expr, params: &Params) -> Option<f64> {
    let v = match e {
        Expr::Num(v) => *v,
        Expr::Const(Constant::Pi) => std::f64::consts::PI,
        Expr::Const(Constant::E) => std::f64::consts::E,
        Expr::Var(n) => params.get(n).filter(|v| v.im == 0.0).map(|v| v.re)?,
        Expr::Neg(a) => -constant(a, params)?,
        Expr::Bin(op, a, b) => {
            let (a, b) = (constant(a, params)?, constant(b, params)?);
            match op {
                BinOp::Add => a + b,
                BinOp::Sub => a - b,
                BinOp::Mul => a * b,
                BinOp::Div => a / b,
                BinOp::Pow if a > 0.0 || b.fract() == 0.0 => a.powf(b),
                BinOp::Pow => return None,
            }
        }
        _ => return None,
    };
    v.is_finite().then_some(v)
}

/// 定数の式を、文字（スライダー）が無ければ数 1 つに。文字があれば式のまま（値を入れると、スライダーを動かすたびに画面の GLSL が変わる）
fn folded(e: Expr, params: &Params) -> Expr {
    let mut vars = Vec::new();
    e.collect_vars(&mut vars);
    match constant(&e, params).filter(|_| vars.is_empty()) {
        Some(v) => Expr::Num(v),
        None => e,
    }
}

/// いつも実数の式か（定義されない点はあってよい）
fn real(e: &Expr, params: &Params) -> bool {
    use Func::*;
    match e {
        Expr::Num(_) => true,
        Expr::Const(c) => *c != Constant::I,
        Expr::Var(n) => match params.get(n) {
            Some(v) => v.im == 0.0,
            None => crate::equation::coord_index(n).is_some(),
        },
        Expr::Neg(a) => real(a, params),
        Expr::Bin(BinOp::Pow, a, k) => real(a, params) && real(k, params) && (positive(a, params) || constant(k, params).is_some_and(|k| k.fract() == 0.0)),
        Expr::Bin(_, a, b) => real(a, params) && real(b, params),
        Expr::Call(Sin | Cos | Tan | Atan | Sinh | Cosh | Tanh | Asinh | Exp | Abs | Min | Max | Erf | Erfc, args) => args.iter().all(|a| real(a, params)),
        Expr::Call(Sqrt | Ln, args) => args.iter().all(|a| positive(a, params) && real(a, params)),
        _ => false,
    }
}

/// いつも正と分かる実数の式か（定義される所で）
fn positive(e: &Expr, params: &Params) -> bool {
    if let Some(v) = constant(e, params) {
        return v > 0.0;
    }
    match e {
        Expr::Call(Func::Exp, a) => a.iter().all(|a| real(a, params)),
        Expr::Call(Func::Cosh, a) => a.iter().all(|a| real(a, params)),
        Expr::Call(Func::Sqrt, a) => a.iter().all(|a| positive(a, params)),
        Expr::Bin(BinOp::Pow, a, k) => positive(a, params) && real(k, params),
        Expr::Bin(BinOp::Add, a, b) => positive(a, params) && nonnegative(b, params) || nonnegative(a, params) && positive(b, params),
        Expr::Bin(BinOp::Mul | BinOp::Div, a, b) => positive(a, params) && positive(b, params),
        _ => false,
    }
}

/// いつも 0 以上と分かる実数の式か
fn nonnegative(e: &Expr, params: &Params) -> bool {
    if let Some(v) = constant(e, params) {
        return v >= 0.0;
    }
    match e {
        Expr::Call(Func::Abs, a) => a.iter().all(|a| real(a, params)),
        Expr::Bin(BinOp::Pow, a, k) if constant(k, params).is_some_and(|k| k > 0.0 && k % 2.0 == 0.0) => real(a, params),
        Expr::Bin(BinOp::Add, a, b) => nonnegative(a, params) && nonnegative(b, params),
        Expr::Bin(BinOp::Mul, a, b) => nonnegative(a, params) && nonnegative(b, params) || a == b && real(a, params),
        _ => positive(e, params),
    }
}

/// ℝ の全体で増加する関数の、値の範囲（端は取らない）
fn range_of(f: Func) -> Option<(f64, f64)> {
    use std::f64::consts::FRAC_PI_2;
    Some(match f {
        Func::Tanh | Func::Erf => (-1.0, 1.0),
        Func::Atan => (-FRAC_PI_2, FRAC_PI_2),
        Func::Sinh | Func::Asinh => (f64::NEG_INFINITY, f64::INFINITY),
        Func::Exp => (0.0, f64::INFINITY),
        _ => return None,
    })
}

/// 奇関数の符号を引数に入れる（−tanh u → tanh(−u)）
fn absorb_sign(e: Expr) -> Expr {
    match e {
        Expr::Neg(a) => match *a {
            Expr::Call(f @ (Func::Tanh | Func::Atan | Func::Erf | Func::Sinh | Func::Asinh), mut args) if args.len() == 1 => {
                let u = args.pop().expect("引数 1 つ");
                Expr::Call(f, vec![Expr::Neg(Box::new(u))])
            }
            Expr::Neg(b) => absorb_sign(*b),
            a => Expr::Neg(Box::new(a)),
        },
        e => e,
    }
}

/// 指数関数と正の定数だけの積なら、その対数（$2e^{x}e^{-y}$ → $\ln2+x-y$）と、指数関数があったか
fn log_of(e: &Expr, params: &Params) -> Option<(Expr, bool)> {
    if let Some(v) = constant(e, params) {
        let mut vars = Vec::new();
        e.collect_vars(&mut vars);
        let ln = if vars.is_empty() { Expr::Num(v.ln()) } else { Expr::Call(Func::Ln, vec![e.clone()]) };
        return (v > 0.0).then_some((ln, false));
    }
    match e {
        Expr::Call(Func::Exp, a) if a.len() == 1 => Some((a[0].clone(), true)),
        Expr::Bin(BinOp::Pow, a, k) => {
            if let Some(b) = constant(a, params) {
                let at = if matches!(**a, Expr::Const(Constant::E)) { (**k).clone() } else { bin(BinOp::Mul, log_of(a, params)?.0, (**k).clone()) };
                return (b > 0.0).then_some((at, true));
            }
            let (l, found) = log_of(a, params)?;
            Some((bin(BinOp::Mul, (**k).clone(), l), found))
        }
        Expr::Bin(op @ (BinOp::Mul | BinOp::Div), a, b) => {
            let ((p, f), (q, g)) = (log_of(a, params)?, log_of(b, params)?);
            let zero = |e: &Expr| matches!(e, Expr::Num(v) if *v == 0.0);
            let sum = match op {
                BinOp::Mul if zero(&p) => q,
                BinOp::Mul if zero(&q) => p,
                BinOp::Mul => bin(BinOp::Add, p, q),
                _ if zero(&q) => p,
                _ => bin(BinOp::Sub, p, q),
            };
            Some((sum, f || g))
        }
        _ => None,
    }
}

/// 1 段だけ外す。`flip` は向きを入れ替えるか
fn step(l: &Expr, r: &Expr, params: &Params) -> Option<Peeled> {
    let sides = |a: Expr, b: Expr, flip: bool| Some(Peeled::Sides(a, b, flip));
    let c = |e: &Expr| constant(e, params);
    // 片側が 0 の和・差は、両辺に分ける: A − B と 0 → A と B
    if c(r) == Some(0.0) {
        match l {
            Expr::Bin(BinOp::Sub, a, b) if c(a).is_none() || c(b).is_none() => return sides((**a).clone(), (**b).clone(), false),
            // A + B と 0 → A と −B
            Expr::Bin(BinOp::Add, a, b) if c(a).is_none() && c(b).is_none() => {
                let minus = absorb_sign(Expr::Neg(b.clone()));
                if !matches!(minus, Expr::Neg(_)) {
                    return sides((**a).clone(), minus, false);
                }
            }
            _ => {}
        }
    }
    if positive(l, params) && c(r).is_some_and(|v| v <= 0.0) {
        return Some(Peeled::Above);
    }
    match (l, r) {
        // 同じ単調な関数
        (Expr::Call(f, a), Expr::Call(g, b)) if f == g && a.len() == 1 && b.len() == 1 && range_of(*f).is_some() => return sides(a[0].clone(), b[0].clone(), false),
        (Expr::Neg(a), Expr::Neg(b)) => return sides((**a).clone(), (**b).clone(), true),
        (Expr::Neg(a), _) if c(r).is_some() && c(l).is_none() => return sides((**a).clone(), folded(Expr::Neg(Box::new(r.clone())), params), true),
        // 値の範囲の外の定数
        (Expr::Call(f, a), _) if a.len() == 1 => {
            if let (Some((lo, hi)), Some(v)) = (range_of(*f), c(r)) {
                if v >= hi {
                    return Some(Peeled::Below);
                }
                if v <= lo {
                    return Some(Peeled::Above);
                }
            }
        }
        _ => {}
    }
    // 指数関数どうし（底・正の係数が違ってもよい）
    if let (Some((a, true)), Some((b, true))) = (log_of(l, params), log_of(r, params)) {
        return sides(a, b, false);
    }
    // 両辺（片方は定数でもよい）に同じ足し算・掛け算・逆数
    let other = |r: &Expr, op: BinOp, by: &Expr, left: bool| -> Option<Expr> {
        let k = c(by)?;
        if let Some(v) = c(r) {
            // v = w ∘ k（left なら v = k ∘ w）を w について解く
            let (r, by) = (r.clone(), by.clone());
            let w = match (op, left) {
                (BinOp::Add, _) => bin(BinOp::Sub, r, by),
                (BinOp::Sub, false) => bin(BinOp::Add, r, by),
                (BinOp::Sub, true) => bin(BinOp::Sub, by, r),
                (BinOp::Mul, _) => bin(BinOp::Div, r, by),
                (BinOp::Div, false) => bin(BinOp::Mul, r, by),
                (BinOp::Div, true) if v * k > 0.0 => bin(BinOp::Div, by, r),
                _ => return None,
            };
            return c(&w).map(|_| folded(w, params));
        }
        match r {
            Expr::Bin(o, a, b) if *o == op => {
                if !left && c(b) == Some(k) {
                    Some((**a).clone())
                } else if (left || matches!(op, BinOp::Add | BinOp::Mul)) && c(a) == Some(k) {
                    Some((**b).clone())
                } else {
                    None
                }
            }
            _ => None,
        }
    };
    if let Expr::Bin(op, a, b) = l {
        // w ∘ k
        if let Some(k) = c(b).filter(|k| *k != 0.0 && c(a).is_none()) {
            if matches!(op, BinOp::Add | BinOp::Sub | BinOp::Mul | BinOp::Div) {
                let flip = matches!(op, BinOp::Mul | BinOp::Div) && k < 0.0;
                return sides((**a).clone(), other(r, *op, b, false)?, flip);
            }
        }
        // k ∘ w
        if let Some(k) = c(a).filter(|k| *k != 0.0 && c(b).is_none()) {
            match op {
                BinOp::Add => return sides((**b).clone(), other(r, *op, a, true)?, false),
                BinOp::Mul => return sides((**b).clone(), other(r, *op, a, true)?, k < 0.0),
                BinOp::Sub => return sides((**b).clone(), other(r, *op, a, true)?, true),
                // k / w は、w がいつも正のときだけ（定義域・向きが変わらない）
                BinOp::Div if positive(b, params) => {
                    if let Some(v) = c(r).filter(|v| v * k <= 0.0) {
                        return Some(if k > 0.0 && v <= 0.0 { Peeled::Above } else { Peeled::Below });
                    }
                    let w = other(r, *op, a, true)?;
                    return positive(&w, params).then_some(Peeled::Sides((**b).clone(), w, k > 0.0));
                }
                _ => {}
            }
        }
    }
    None
}

/// 飽和・あふれのある関数（外す値打ちのあるもの）を外した両辺。1 つも外さなければ None（足し算・定数倍だけの整理はしない）
pub(crate) fn peel(l: &Expr, r: &Expr, params: &Params) -> Option<Peeled> {
    if !saturates(l, params) && !saturates(r, params) || !real(l, params) || !real(r, params) {
        return None;
    }
    let heavy = |a: &Expr, b: &Expr| count(a, params) + count(b, params);
    let (mut a, mut b, mut flipped) = (l.clone(), r.clone(), false);
    let mut best: Option<Peeled> = None;
    let mut least = heavy(l, r);
    // 外すたびに式が小さくなるので、必ず止まる（向きを変えた後の 1 回は数えない）
    for _ in 0..4 * (size(l) + size(r)) {
        // 定数は右に
        let swapped = constant(&a, params).is_some() && constant(&b, params).is_none();
        if swapped {
            std::mem::swap(&mut a, &mut b);
            flipped = !flipped;
        }
        match step(&a, &b, params) {
            Some(Peeled::Sides(p, q, flip)) => (a, b, flipped) = (p, q, flipped != flip),
            Some(end) => {
                let below = (end == Peeled::Below) != flipped;
                return Some(if below { Peeled::Below } else { Peeled::Above });
            }
            None => break,
        }
        if heavy(&a, &b) < least {
            least = heavy(&a, &b);
            best = Some(Peeled::Sides(a.clone(), b.clone(), flipped));
        }
    }
    best.filter(|p| !matches!(p, Peeled::Sides(a, b, _) if constant(a, params).is_some() && constant(b, params).is_some()))
}

/// 両辺の足し算の数の項を合わせるとちょうど 0 で、残りの項が 1 つだけなら、その項（$(\sqrt{x^2+y^2}-2)^2+1=1$ → $(\sqrt{x^2+y^2}-2)^2$）。
/// 残りが 2 乗・絶対値なら、重根を外して（[`crate::equation::zero_set_reduced`]）線で描ける
pub(crate) fn without_constants(l: &Expr, r: &Expr) -> Option<Expr> {
    fn terms<'a>(e: &'a Expr, sign: f64, numbers: &mut Vec<f64>, rest: &mut Vec<&'a Expr>) {
        match e {
            Expr::Bin(BinOp::Add, a, b) => {
                terms(a, sign, numbers, rest);
                terms(b, sign, numbers, rest);
            }
            Expr::Bin(BinOp::Sub, a, b) => {
                terms(a, sign, numbers, rest);
                terms(b, -sign, numbers, rest);
            }
            Expr::Neg(a) => terms(a, -sign, numbers, rest),
            Expr::Num(v) => numbers.push(sign * v),
            e => rest.push(e),
        }
    }
    let (mut numbers, mut rest) = (Vec::new(), Vec::new());
    terms(l, 1.0, &mut numbers, &mut rest);
    terms(r, -1.0, &mut numbers, &mut rest);
    let [one] = rest[..] else { return None };
    let root = matches!(one, Expr::Bin(BinOp::Pow, ..) | Expr::Call(Func::Abs, _));
    (root && numbers.iter().any(|v| *v != 0.0) && numbers.iter().sum::<f64>() == 0.0).then(|| one.clone())
}

/// 等式 l = r を、同じ集合の等式に（外せなければそのまま。解が無ければ 1 = 0）
pub(crate) fn equal(l: Expr, r: Expr, params: &Params) -> (Expr, Expr) {
    match peel(&l, &r, params) {
        Some(Peeled::Sides(a, b, _)) => (a, b),
        Some(_) => (Expr::Num(1.0), Expr::Num(0.0)),
        None => (l, r),
    }
}

/// 不等式 l ≤ r（l < r）を、同じ集合の不等式に（外せなければそのまま。いつも成り立てば −1 ≤ 0、成り立たなければ 1 ≤ 0）
pub(crate) fn at_most(l: Expr, r: Expr, params: &Params) -> (Expr, Expr) {
    match peel(&l, &r, params) {
        Some(Peeled::Sides(a, b, false)) => (a, b),
        Some(Peeled::Sides(a, b, true)) => (b, a),
        Some(Peeled::Below) => (Expr::Num(-1.0), Expr::Num(0.0)),
        Some(Peeled::Above) => (Expr::Num(1.0), Expr::Num(0.0)),
        None => (l, r),
    }
}

/// 飽和・あふれ・桁の消えのある関数を使う式か
pub(crate) fn saturates(e: &Expr, params: &Params) -> bool {
    count(e, params) > 0
}

/// 座標によって値の変わる、飽和・あふれのある関数の数（10^(-20) のような数だけの累乗は数えない）
fn count(e: &Expr, params: &Params) -> usize {
    if constant(e, params).is_some() {
        return 0;
    }
    match e {
        Expr::Neg(a) => count(a, params),
        Expr::Bin(op, a, b) => count(a, params) + count(b, params) + usize::from(*op == BinOp::Pow && constant(b, params).is_none()),
        Expr::Call(f, args) => args.iter().map(|a| count(a, params)).sum::<usize>() + usize::from(range_of(*f).is_some() || matches!(f, Func::Cosh | Func::Erfc)),
        _ => 0,
    }
}

fn size(e: &Expr) -> usize {
    match e {
        Expr::Neg(a) => 1 + size(a),
        Expr::Bin(_, a, b) => 1 + size(a) + size(b),
        Expr::Call(_, args) => 1 + args.iter().map(size).sum::<usize>(),
        _ => 1,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use num_complex::Complex64 as C;

    fn sides(src: &str) -> (Expr, Expr) {
        let (l, r) = src.split_once('=').unwrap();
        (crate::parser::parse(l).unwrap(), crate::parser::parse(r).unwrap())
    }

    fn peeled(src: &str) -> Option<Peeled> {
        let (l, r) = sides(src);
        peel(&l, &r, &Params::from([("a".to_string(), C::new(3.0, 0.0)), ("c".to_string(), C::new(0.0, 2.0))]))
    }

    /// 外した後の差が、もとの差と同じ符号（向きが入れ替わった分も）: 式の形に頼らず、点の値で見る
    fn same_order(src: &str) {
        let Some(Peeled::Sides(a, b, flip)) = peeled(src) else { panic!("{src} が外れない: {:?}", peeled(src)) };
        let (l, r) = sides(src);
        let ps = Params::from([("a".to_string(), C::new(3.0, 0.0))]);
        let f = |p: &Expr, q: &Expr, x: f64, y: f64| {
            let d = bin(BinOp::Sub, p.clone(), q.clone());
            let g = crate::eval::Program::compile_with(&d, &["x", "y"], &ps).unwrap();
            let mut v = [0.0];
            g.eval_batch_real(&[&[x], &[y]], &mut v);
            v[0]
        };
        for (x, y) in [(0.013, 0.021), (0.03, -0.01), (-0.02, 0.017), (0.011, 0.0112), (0.4, 0.1)] {
            let (p, q) = (f(&l, &r, x, y), f(&a, &b, x, y) * if flip { -1.0 } else { 1.0 });
            assert!(p * q > 0.0, "{src} の ({x}, {y}): {p} と {q}");
        }
    }

    #[test]
    fn monotone_functions_come_off() {
        for src in [
            "exp(40x)=exp(40y)",
            "e^(200x)=e^(200y)",
            "tanh(50x)=tanh(50y)",
            "tanh(50x)-tanh(50y)=0",
            "atan(10^9 x)=atan(10^9 y)",
            "1/(1+e^(-60x))=1/(1+e^(-60y))",
            "2-3tanh(x^2)=2-3tanh(y)",
            "2e^(x)=7e^(a y)",
            "e^x e^y=e^(2x)",
            "2^x=3^y",
            "tanh(x)+tanh(y+1)=0",
            "sinh(x^3)=sinh(y)",
            "erf(9x)=erf(9y)",
        ] {
            same_order(src);
        }
    }

    /// スライダーの文字は、値にせず残す（動かしても GLSL が変わらない）
    #[test]
    fn sliders_stay_as_letters() {
        for src in ["2e^x=a e^y", "1/(1+e^(-a x))=1/(1+e^(-a y))", "tanh(a x)-tanh(a y)=0", "a^x=2^y"] {
            let Some(Peeled::Sides(p, q, _)) = peeled(src) else { panic!("{src}") };
            let mut vars = Vec::new();
            p.collect_vars(&mut vars);
            q.collect_vars(&mut vars);
            assert!(vars.iter().any(|v| v == "a"), "{src}: {p:?} {q:?}");
        }
    }

    #[test]
    fn values_out_of_the_range_are_empty() {
        for src in ["tanh(9x)=1", "tanh(x y)=5/4", "1/(1+e^(-60x))=1", "erf(x)=1", "1-tanh(x)=0"] {
            assert_eq!(peeled(src).map(|p| matches!(p, Peeled::Sides(..))), Some(false), "{src}: {:?}", peeled(src));
        }
        assert_eq!(peeled("tanh(9x)=1"), Some(Peeled::Below));
        assert_eq!(peeled("1=tanh(9x)"), Some(Peeled::Above));
        assert_eq!(peeled("tanh(9x)=-1"), Some(Peeled::Above));
        assert_eq!(peeled("e^(-50x^2)=0"), Some(Peeled::Above));
        assert_eq!(peeled("e^x+e^y=0"), Some(Peeled::Above));
        assert_eq!(peeled("-e^x=0"), Some(Peeled::Below));
        assert_eq!(peeled("atan(x)=2"), Some(Peeled::Below));
    }

    #[test]
    fn cancelled_constants_go() {
        let rest = |src: &str| {
            let (l, r) = sides(src);
            without_constants(&l, &r)
        };
        assert_eq!(rest("(x-2)^2+1=1"), Some(crate::parser::parse("(x-2)^2").unwrap()));
        assert_eq!(rest("3=5+abs(x)-2"), Some(crate::parser::parse("abs(x)").unwrap()));
        for src in ["(x-2)^2=0", "(x-2)^2+1=2", "x^2+y^2+1=1", "x+1=1"] {
            assert_eq!(rest(src), None, "{src}");
        }
    }

    /// 1 対 1 でない・定義域が変わる・複素数の式は外さない
    #[test]
    fn others_stay() {
        for src in ["cosh(x)=cosh(y)", "sin(x)=sin(y)", "e^(c x)=e^(c y)", "1/x=1/y", "x^2=y^2", "x+1=y+1", "e^(sqrt(x))=e^(sqrt(y))", "tanh(x)=tanh(y)^3", "e^x=y", "10^20 (10^(-20) x^2+10^(-20) y^2)=10^20 10^(-20)"] {
            assert_eq!(peeled(src), None, "{src}");
        }
        // 範囲の中の値は、空ではない
        for src in ["tanh(9x)=0.99", "atan(x)=1.5", "e^x=5"] {
            assert!(!matches!(peeled(src), Some(Peeled::Above | Peeled::Below)), "{src}");
        }
    }
}
