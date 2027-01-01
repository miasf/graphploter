//! 整数の番号の条件 $1\le i\le300000,\ i\equiv1\pmod 3$ を、式に直さずに整数のまま調べる。
//!
//! ふつうの道（[`super::Expander::satisfies`]）は、番号の値ごとに条件へ数を入れ、展開して計算し直すので、1 つに 40 マイクロ秒ほどかかる。
//! 条件が整数の四則・べき・余り・最大公約数の比べだけなら、値はそのまま整数で計算できる。読めない形・あふれる値は None（ふつうの道へ）

use crate::eval::Params;
use crate::functions::Func;
use crate::parser::{BinOp, Chain, Expr, Formula, Rel};

/// 番号の名前と値・スライダー
pub(crate) struct At<'a> {
    pub vars: &'a [String],
    pub values: &'a [f64],
    pub params: &'a Params,
}

fn whole(v: f64) -> Option<i128> {
    (v.fract() == 0.0 && v.abs() < 9e15).then_some(v as i128)
}

impl At<'_> {
    /// 整数の値
    pub(crate) fn value(&self, e: &Expr) -> Option<i128> {
        match e {
            Expr::Num(v) => whole(*v),
            Expr::Var(n) => match self.vars.iter().position(|v| v == n) {
                Some(k) => whole(self.values[k]),
                None => self.params.get(n).filter(|v| v.im == 0.0).and_then(|v| whole(v.re)),
            },
            Expr::Neg(a) => self.value(a)?.checked_neg(),
            Expr::Bin(BinOp::Add, a, b) => self.value(a)?.checked_add(self.value(b)?),
            Expr::Bin(BinOp::Sub, a, b) => self.value(a)?.checked_sub(self.value(b)?),
            Expr::Bin(BinOp::Mul, a, b) => self.value(a)?.checked_mul(self.value(b)?),
            Expr::Bin(BinOp::Pow, a, k) => {
                let k = u32::try_from(self.value(k)?).ok()?;
                let a = self.value(a)?;
                // 0⁰ の決まりは、ふつうの道に合わせる
                if a == 0 && k == 0 { None } else { a.checked_pow(k) }
            }
            Expr::Call(Func::Abs, v) => self.value(v.first()?)?.checked_abs(),
            Expr::Call(Func::Mod, v) => {
                let ([a, m], true) = (v.as_slice(), v.len() == 2) else { return None };
                let m = self.value(m).filter(|m| *m > 0)?;
                Some(self.value(a)?.rem_euclid(m))
            }
            Expr::Call(Func::Gcd, v) => {
                let ([a, b], true) = (v.as_slice(), v.len() == 2) else { return None };
                let (mut a, mut b) = (self.value(a)?.checked_abs()?, self.value(b)?.checked_abs()?);
                while b != 0 {
                    (a, b) = (b, a % b);
                }
                Some(a)
            }
            _ => None,
        }
    }

    /// 条件が成り立つか。整数の計算だけで決まらなければ None
    pub(crate) fn holds(&self, f: &Formula) -> Option<bool> {
        match f {
            Formula::True => Some(true),
            Formula::False => Some(false),
            Formula::Chain(Chain { exprs, rels, .. }) => {
                let v = exprs.iter().map(|e| self.value(e)).collect::<Option<Vec<_>>>()?;
                Some(rels.iter().zip(v.windows(2)).all(|(r, p)| match r {
                    Rel::Eq => p[0] == p[1],
                    Rel::Lt => p[0] < p[1],
                    Rel::Le => p[0] <= p[1],
                    Rel::Gt => p[0] > p[1],
                    Rel::Ge => p[0] >= p[1],
                }))
            }
            Formula::Ne(a, b) => Some(self.value(a)? != self.value(b)?),
            Formula::Not(a) => Some(!self.holds(a)?),
            Formula::And(v) => v.iter().try_fold(true, |t, g| Some(self.holds(g)? && t)),
            Formula::Or(v) => v.iter().try_fold(false, |t, g| Some(self.holds(g)? || t)),
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 3 で割って 1 余る番号・互いに素な組・読めない形（割り算・実数のスライダー）
    #[test]
    fn whole_conditions() {
        let params: Params = [("n".to_string(), num_complex::Complex64::new(12.0, 0.0)), ("c".to_string(), num_complex::Complex64::new(0.5, 0.0))].into();
        let vars = ["i".to_string(), "j".to_string()];
        let holds = |text: &str, values: [f64; 2]| At { vars: &vars, values: &values, params: &params }.holds(&crate::parser::parse_formula(text, &[]).unwrap());
        assert_eq!(holds("mod(i,3)=1", [-2.0, 0.0]), Some(true));
        assert_eq!(holds("1<=i<j∧gcd(i,j)=1", [4.0, 9.0]), Some(true));
        assert_eq!(holds("1<=i<j∧gcd(i,j)=1", [4.0, 10.0]), Some(false));
        assert_eq!(holds("i*j=n", [3.0, 4.0]), Some(true));
        assert_eq!(holds("i/2=j", [4.0, 2.0]), None);
        assert_eq!(holds("i>c", [4.0, 2.0]), None);
    }
}
