//! 有理数の行列のスペクトル半径 $\rho(A)=\max\lvert\lambda\rvert$ を、固有多項式の因数から求める。
//!
//! 重なった固有値（ジョルダン細胞）は、小数の固有値の計算では $\varepsilon^{1/k}$ ほどずれる（$2$ が $1.9999999$ になり、$\rho(A)=2$ を
//! 偽と答えていた）。固有多項式を分数のまま因数に分ければ、どの因数の根も重ならないので、ずれない。

use crate::exact::num::Rat as Big;
use crate::exact::poly::Poly;
use crate::exact::Budget;
use crate::groebner::Rat;
use crate::parser::{BinOp, Expr};
use crate::set_image::complex::{bin, call};

/// 値と、根号で書いた式（いちばん大きい固有値が、2 次までの因数の根のときだけ）。8 × 8 まで
pub(super) fn of(rows: usize, q: &[Rat]) -> Option<(f64, Option<Expr>)> {
    if rows > crate::exact::eigen::MAX_EIG {
        return None;
    }
    let a: Vec<Vec<Big>> = q.chunks(rows).map(|r| r.iter().map(|v| v.0.clone()).collect()).collect();
    let parts = crate::exact::poly::factor(&crate::exact::eigen::char_poly(&a), &Budget::new(crate::exact::DEFAULT_WORK));
    if !parts.complete {
        return None;
    }
    let mut best: (f64, Option<Expr>) = (0.0, Some(Expr::Num(0.0)));
    for (f, _) in &parts.factors {
        let size = crate::exact::matfun::roots(f)?.iter().map(|z| z.0.hypot(z.1)).fold(0.0, f64::max);
        if size > best.0 {
            // 差が小さすぎて、どちらが大きいか小数で決まらないときは、式は出さない（同じ数なら、どちらの式でも同じ）
            let near = best.0 > 0.0 && size - best.0 < 1e-9 * size;
            let own = written(f);
            best = (size, own.filter(|e| !near || best.1.as_ref() == Some(e)));
        }
    }
    Some(best)
}

/// 1 次・2 次の既約因数の、いちばん大きい $\lvert\lambda\rvert$
fn written(f: &Poly) -> Option<Expr> {
    let f = f.monic();
    let number = |v: &Big| super::values::fraction(&Rat(v.clone()));
    let size = |v: &Big| if *v < Big::ZERO { -v.clone() } else { v.clone() };
    match f.deg() {
        1 => number(&size(&f.coefficient(0))),
        2 => {
            let (c, b) = (f.coefficient(0), f.coefficient(1));
            let four = Big::from(4);
            let delta = b.clone() * &b - four * &c;
            // 共役な組は |λ|² = 定数項、実数なら (|b| + √Δ)/2
            if delta < Big::ZERO {
                return Some(call(crate::functions::Func::Sqrt, number(&c)?));
            }
            let top = bin(BinOp::Add, number(&size(&b))?, call(crate::functions::Func::Sqrt, number(&delta)?));
            Some(bin(BinOp::Div, top, Expr::Num(2.0)))
        }
        _ => None,
    }
}
