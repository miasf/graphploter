//! 変数を分けられる中身 $\sum_j a_j(x)\,b_j(y)$ の累次積分を、1 変数の積分の積の和にする。
//!
//! 2 変数のフーリエ係数 $\frac1{4\pi^2}\iint f(x,y)\,e^{-i(kx+ly)}\,dx\,dy$ のように、跳びのある中身と複素数の波の積は、そのまま積むと
//! 跳びの所で点を使い切るか、決まった点の粗い和になる。肩の和・加法定理で変数を分ければ、どちらも 1 変数の積分で正確に出る。
//!
//! ここは式を分けるだけ（[`terms`]）。値は `expand.rs` が、**どの 1 変数の積分も有限で、誤差が目標に届いたときだけ**使う
//! （有限な範囲で両方が有限なら、フビニの定理で積の積分は積分の積）。分けられない中身（$|x-y|$）は None で、今までの道のまま。

use crate::functions::Func;
use crate::parser::{BinOp, Constant, Expr};

/// 項の数の限り（分けた後の項がこれより多ければ、今までの道で積む）
const MOST: usize = 64;

/// 覚えておく 1 変数の積分の数（あふれたら、初めから）
const KEPT: usize = 4096;

thread_local! {
    static KNOWN: std::cell::RefCell<std::collections::HashMap<String, num_complex::Complex64>> = std::cell::RefCell::new(std::collections::HashMap::new());
}

/// 前に求めた 1 変数の積分の値（鍵は、範囲・中身・使ったスライダーの値）
pub(crate) fn known(key: &str) -> Option<num_complex::Complex64> {
    KNOWN.with(|k| k.borrow().get(key).copied())
}

pub(crate) fn remember(key: String, v: num_complex::Complex64) {
    KNOWN.with(|k| {
        let mut k = k.borrow_mut();
        if k.len() >= KEPT {
            k.clear();
        }
        k.insert(key, v);
    });
}

/// 因子の並び（積）
type Product = Vec<Expr>;

fn owner(e: &Expr, vars: &[&str]) -> Vec<usize> {
    (0..vars.len()).filter(|&k| e.uses_var(vars[k])).collect()
}

/// 1 つの変数だけの式か（数だけも）
fn single(e: &Expr, vars: &[&str]) -> bool {
    owner(e, vars).len() < 2
}

fn times(a: &[Product], b: &[Product]) -> Option<Vec<Product>> {
    (a.len() * b.len() <= MOST).then(|| a.iter().flat_map(|p| b.iter().map(move |q| p.iter().chain(q).cloned().collect())).collect())
}

fn product(p: &[Expr]) -> Expr {
    p.iter().cloned().reduce(|a, b| Expr::Bin(BinOp::Mul, Box::new(a), Box::new(b))).unwrap_or(Expr::Num(1.0))
}

fn sum(v: Vec<Expr>) -> Expr {
    v.into_iter().reduce(|a, b| Expr::Bin(BinOp::Add, Box::new(a), Box::new(b))).unwrap_or(Expr::Num(0.0))
}

/// 1 次の結びつき: 式を、変数ごとの和 $u_1(x)+u_2(y)$ に（数だけの項は 1 つ目に入れる）
fn addends(e: &Expr, vars: &[&str]) -> Option<Vec<Expr>> {
    let mut parts: Vec<Vec<Expr>> = vec![Vec::new(); vars.len()];
    for p in terms(e, vars)? {
        let p = product(&p);
        match owner(&p, vars).as_slice() {
            [] => parts[0].push(p),
            [k] => parts[*k].push(p),
            _ => return None,
        }
    }
    Some(parts.into_iter().filter(|p| !p.is_empty()).map(sum).collect())
}

/// $\cos(u_1+u_2+\cdots)$・$\sin$ を、加法定理で
fn turned(parts: &[Expr], cos: bool) -> Vec<Product> {
    let call = |f: Func, u: &Expr| Expr::Call(f, vec![u.clone()]);
    let [first, rest @ ..] = parts else { return vec![vec![Expr::Num(f64::from(u8::from(cos)))]] };
    let of = |f: Func| call(f, first);
    if rest.is_empty() {
        return vec![vec![of(if cos { Func::Cos } else { Func::Sin })]];
    }
    let with = |head: Vec<Expr>, tail: Vec<Product>| tail.into_iter().map(move |t| head.iter().cloned().chain(t).collect::<Product>());
    if cos {
        with(vec![of(Func::Cos)], turned(rest, true)).chain(with(vec![Expr::Num(-1.0), of(Func::Sin)], turned(rest, false))).collect()
    } else {
        with(vec![of(Func::Sin)], turned(rest, true)).chain(with(vec![of(Func::Cos)], turned(rest, false))).collect()
    }
}

/// 式を、どの因子も変数が 1 つまでの、積の和に（分けられなければ None）
pub(crate) fn terms(e: &Expr, vars: &[&str]) -> Option<Vec<Product>> {
    if single(e, vars) {
        return Some(vec![vec![e.clone()]]);
    }
    let out = match e {
        Expr::Neg(a) => terms(a, vars)?.into_iter().map(|p| std::iter::once(Expr::Num(-1.0)).chain(p).collect()).collect(),
        Expr::Bin(BinOp::Add, a, b) => terms(a, vars)?.into_iter().chain(terms(b, vars)?).collect(),
        Expr::Bin(BinOp::Sub, a, b) => terms(a, vars)?.into_iter().chain(terms(&Expr::Neg(b.clone()), vars)?).collect(),
        Expr::Bin(BinOp::Mul, a, b) => times(&terms(a, vars)?, &terms(b, vars)?)?,
        Expr::Bin(BinOp::Div, a, b) => {
            // 分母は、積に分けられるとき（和なら分けられない）
            let [under] = <[Product; 1]>::try_from(terms(b, vars)?).ok()?;
            let over: Product = under.into_iter().map(|u| Expr::Bin(BinOp::Div, Box::new(Expr::Num(1.0)), Box::new(u))).collect();
            times(&terms(a, vars)?, &[over])?
        }
        // e^{u(x)+v(y)}・a^{…}（底は変数なし）
        Expr::Bin(BinOp::Pow, a, b) if owner(a, vars).is_empty() && matches!(**a, Expr::Const(Constant::E)) => {
            vec![addends(b, vars)?.into_iter().map(|u| Expr::Bin(BinOp::Pow, a.clone(), Box::new(u))).collect()]
        }
        // 自然数のべき
        Expr::Bin(BinOp::Pow, a, b) => {
            let Expr::Num(n) = **b else { return None };
            if n.fract() != 0.0 || !(1.0..=4.0).contains(&n) {
                return None;
            }
            let one = terms(a, vars)?;
            (1..n as usize).try_fold(one.clone(), |out, _| times(&out, &one))?
        }
        Expr::Call(Func::Exp, a) => vec![addends(a.first()?, vars)?.into_iter().map(|u| Expr::Call(Func::Exp, vec![u])).collect()],
        Expr::Call(f @ (Func::Cos | Func::Sin), a) => turned(&addends(a.first()?, vars)?, *f == Func::Cos),
        // Y_ℓ^m(θ,φ) = Y_ℓ^m(θ,0) e^{imφ}
        Expr::Call(Func::SphericalHarmonicY, a) => {
            let [l, m, theta, phi] = a.as_slice() else { return None };
            if !owner(l, vars).is_empty() || !owner(m, vars).is_empty() || !single(theta, vars) || !single(phi, vars) {
                return None;
            }
            let turn = [Expr::Const(Constant::I), m.clone(), phi.clone()];
            vec![vec![Expr::Call(Func::SphericalHarmonicY, vec![l.clone(), m.clone(), theta.clone(), Expr::Num(0.0)]), Expr::Call(Func::Exp, vec![product(&turn)])]]
        }
        // 共役は、項ごと・因子ごと
        Expr::Call(Func::Conj, a) => terms(a.first()?, vars)?.into_iter().map(|p| p.into_iter().map(|u| Expr::Call(Func::Conj, vec![u])).collect()).collect(),
        // 積の絶対値・符号は、積（1 つの項だけなら）
        Expr::Call(f @ (Func::Abs | Func::Sign), a) => {
            let [p] = <[Product; 1]>::try_from(terms(a.first()?, vars)?).ok()?;
            vec![p.into_iter().map(|u| Expr::Call(*f, vec![u])).collect()]
        }
        _ => return None,
    };
    (out.len() <= MOST).then_some(out)
}

/// 積の因子を、変数ごとにまとめる（`vars` の順。使わない変数は 1。数だけの因子は 1 つ目に）
pub(crate) fn by_variable(p: &[Expr], vars: &[&str]) -> Vec<Expr> {
    let mut out: Vec<Vec<Expr>> = vec![Vec::new(); vars.len()];
    for f in p {
        out[owner(f, vars).first().copied().unwrap_or(0)].push(f.clone());
    }
    out.iter().map(|v| product(v)).collect()
}

/// 跳び・折れ目のある関数か、球面の波を使うか（そのまま 2 重に積むと、点を使い切るか、とても遅い）
pub(crate) fn jumps(e: &Expr) -> bool {
    let found = std::cell::Cell::new(false);
    e.rewrite(&|e| {
        found.set(found.get() || matches!(e, Expr::Call(Func::Sign | Func::Floor | Func::Ceil | Func::Round | Func::Piece | Func::Abs | Func::SphericalHarmonicY, _)));
        None
    });
    found.get()
}
