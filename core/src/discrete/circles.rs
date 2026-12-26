//! 円の上の複素積分の等式 $\oint_{|z|=1}z^{m-n-1}\,dz=2\pi i\,\delta_{mn}$ を、決めていない文字のまま確かめる準備（文書 44）。
//! 経路 $|z-a|=r$ を $z=a+re^{it}$（$0\le t\le2\pi$）と置いた、ふつうの積分に直す

use crate::functions::Func;
use crate::parser::{BinOp, Constant, Expr};

fn bin(op: BinOp, a: Expr, b: Expr) -> Expr {
    Expr::Bin(op, Box::new(a), Box::new(b))
}

/// $e^{ipt}$
fn wave(p: Option<&Expr>) -> Expr {
    let it = bin(BinOp::Mul, Expr::Const(Constant::I), Expr::Var("t".into()));
    bin(BinOp::Pow, Expr::Const(Constant::E), p.map_or(it.clone(), |p| bin(BinOp::Mul, p.clone(), it)))
}

/// 整数の番号の文字と整数だけの、和・差・積か（$(e^{it})^p=e^{ipt}$ は $p$ が整数のとき）
fn whole(e: &Expr) -> bool {
    match e {
        Expr::Num(v) => v.fract() == 0.0,
        Expr::Var(v) => matches!(v.as_str(), "j" | "k" | "l" | "m" | "n"),
        Expr::Neg(a) => whole(a),
        Expr::Bin(BinOp::Add | BinOp::Sub | BinOp::Mul, a, b) => whole(a) && whole(b),
        _ => false,
    }
}

fn circle(args: &[Expr]) -> Option<Expr> {
    let [Expr::Var(z), Expr::Op { op: rel, args: sides }, Expr::Op { op: mark, args: none }, body] = args else { return None };
    let ([Expr::Call(Func::Abs, inside), r], "rel:=", true) = (sides.as_slice(), rel.as_str(), none.is_empty()) else { return None };
    let arc = mark.strip_prefix("mode:absd_") == Some(z.as_str());
    if !arc && mark.strip_prefix("mode:d_") != Some(z.as_str()) || body.uses_var("t") || r.uses_var(z) || r.uses_var("t") {
        return None;
    }
    let center = match inside.as_slice() {
        [Expr::Var(v)] if v == z => None,
        [Expr::Bin(BinOp::Sub, v, a)] if matches!(&**v, Expr::Var(v) if v == z) && !a.uses_var(z) && !a.uses_var("t") => Some((**a).clone()),
        _ => return None,
    };
    let scaled = |r: Expr, e: Expr| if r == Expr::Num(1.0) { e } else { bin(BinOp::Mul, r, e) };
    let step = scaled(r.clone(), wave(None));
    let body = body.rewrite(&|e| match e {
        Expr::Bin(BinOp::Pow, b, p) if center.is_none() && matches!(&**b, Expr::Var(v) if v == z) && whole(p) => {
            let size = if *r == Expr::Num(1.0) { Expr::Num(1.0) } else { bin(BinOp::Pow, r.clone(), (**p).clone()) };
            Some(scaled(size, wave(Some(p))))
        }
        _ => None,
    });
    let point = center.map_or(step.clone(), |a| bin(BinOp::Add, a, step.clone()));
    let body = body.substitute(&|v: &str| (v == z).then(|| point.clone()));
    // 弧長は |γ′(t)| = r（r > 0）
    let speed = if arc { r.clone() } else { bin(BinOp::Mul, Expr::Const(Constant::I), step) };
    let turn = bin(BinOp::Mul, Expr::Num(2.0), Expr::Const(Constant::Pi));
    Some(Expr::Binder { op: "int".into(), var: "t".into(), args: vec![Expr::Num(0.0), turn], body: Box::new(bin(BinOp::Mul, body, speed)) })
}

/// 円の上の積分を全部、ふつうの積分に。ほかの範囲の積分が残れば None
pub(super) fn turned(exprs: &[Expr]) -> Option<Vec<Expr>> {
    let left = std::cell::Cell::new(false);
    let out = exprs
        .iter()
        .map(|e| {
            e.rewrite(&|x| match x {
                Expr::Op { op, args } if op == "intset" => {
                    let new = super::arcs::closed(args).or_else(|| circle(args));
                    left.set(left.get() || new.is_none());
                    new
                }
                _ => None,
            })
        })
        .collect();
    (!left.get()).then_some(out)
}
