//! 標本の格子に当たらない、細い帯・小さな円板の上の重積分。
//!
//! $0\le x,y\le1$ の中の $\lvert x-y\rvert\le\frac1{1000}$ や $(x-\frac13)^2+(y-\frac17)^2\le10^{-6}$ は、条件の外を 0 にした中身を求積すると、
//! 標本の間に落ちて 0 や 1/3 の値になる。境目が 2 次までの平面の領域は、境目の交わる所で帯に分けて積分する（[`Expander::banded`]）。

use super::*;

/// 絶対値の条件 $\lvert u\rvert\le c$ を $-c\le u\le c$ の 2 つに開いた組
fn opened(pairs: &[(Expr, bool, Expr)]) -> Vec<(Expr, bool, Expr)> {
    pairs
        .iter()
        .flat_map(|(l, strict, r)| match l {
            Expr::Call(Func::Abs, u) if u.len() == 1 => vec![(u[0].clone(), *strict, r.clone()), (Expr::Neg(Box::new(r.clone())), *strict, u[0].clone())],
            _ => vec![(l.clone(), *strict, r.clone())],
        })
        .collect()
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
        let f = crate::eval::Program::compile_with(&g?, &names, self.params).ok()?;
        let pairs = opened(pairs);
        if self.is_empty_region(vars, &pairs) {
            return None;
        }
        let v = self.banded(vars, &pairs, &f).filter(|v| v.is_finite())?;
        mark_numeric();
        Some(Expr::Num(v))
    }
}
