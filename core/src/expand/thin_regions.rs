//! 標本の格子に当たらない、細い帯・小さな円板の上の重積分。
//!
//! $0\le x,y\le1$ の中の $\lvert x-y\rvert\le\frac1{1000}$ や $(x-\frac13)^2+(y-\frac17)^2\le10^{-6}$ は、条件の外を 0 にした中身を求積すると、
//! 標本の間に落ちて 0 や 1/3 の値になる。境目が 2 次までの平面の領域は、境目の交わる所で帯に分けて積分する（[`Expander::banded`]）。

use super::*;

/// 絶対値の条件 $\lvert u\rvert+\lvert v\rvert\le c$ を、$\pm u\pm v\le c$ の組に開いたもの（小さい側に足してある絶対値だけ。4 つまで）
fn opened(pairs: &[(Expr, bool, Expr)]) -> Vec<(Expr, bool, Expr)> {
    let mut out = Vec::new();
    for (l, strict, r) in pairs {
        let mut sides = vec![l.clone()];
        for _ in 0..4 {
            sides = sides.into_iter().flat_map(|l| signed(&l).unwrap_or_else(|| vec![l])).collect();
        }
        out.extend(sides.into_iter().map(|l| (l, *strict, r.clone())));
    }
    out
}

/// 足してある絶対値の 1 つ目を、$\pm$ の 2 つに置き換えた式。無ければ None
fn signed(l: &Expr) -> Option<Vec<Expr>> {
    match l {
        Expr::Call(Func::Abs, u) if u.len() == 1 => Some(vec![u[0].clone(), Expr::Neg(Box::new(u[0].clone()))]),
        Expr::Bin(BinOp::Add, a, b) => match signed(a) {
            Some(v) => Some(v.into_iter().map(|a| Expr::Bin(BinOp::Add, Box::new(a), b.clone())).collect()),
            None => signed(b).map(|v| v.into_iter().map(|b| Expr::Bin(BinOp::Add, a.clone(), Box::new(b))).collect()),
        },
        _ => None,
    }
}

/// 絶対値を足した条件があるか
pub(super) fn has_sides(pairs: &[(Expr, bool, Expr)]) -> bool {
    pairs.iter().any(|(l, _, _)| signed(l).is_some())
}

impl Expander<'_> {
    /// 平面の領域の積分の値。境目が 2 次までで、帯に分けて計算できるときだけ（空の領域は None）
    pub(super) fn thin_region(&mut self, vars: &[String], pairs: &[(Expr, bool, Expr)], body: &Expr) -> Option<Expr> {
        if vars.len() != 2 {
            return None;
        }
        self.int_depth += vars.len();
        let g = self.scalar(body).ok();
        self.int_depth -= vars.len();
        let names: Vec<&str> = vars.iter().map(String::as_str).collect();
        let g = g?;
        let f = crate::eval::Program::compile_with(&g, &names, self.params).ok()?;
        // 限りなく大きくなりうる中身（1/(x² + y²)）は、発散するかを確かめる今までの道で
        let unbounded = names.iter().any(|v| {
            let mut parts = Vec::new();
            crate::breakpoints::collect(&g, v, &mut parts);
            parts.iter().any(|(_, kind)| *kind == crate::breakpoints::Kind::Singular)
        });
        if unbounded {
            return None;
        }
        let pairs = opened(pairs);
        if self.is_empty_region(vars, &pairs) {
            return None;
        }
        let v = self.banded(vars, &pairs, &f).filter(|v| v.is_finite())?;
        mark_numeric();
        Some(Expr::Num(v))
    }
}
