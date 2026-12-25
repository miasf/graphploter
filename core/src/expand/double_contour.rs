//! 滑らかに閉じた経路の 2 重の複素積分 $\oint_{\lvert w\rvert=1}\oint_{\lvert z\rvert=1} f(z,w)\,dz\,dw$（文書 44）。
//!
//! どちらの経路も 1 つの滑らかな閉じた片なら、媒介変数 $t, u$ の周期関数の積分なので、等間隔の点の和が指数的に速く収束する。
//! 細かさ N・2N と、N と公約数の無い別の細かさの 3 通りで値が一致したときだけ使う（点の間隔と同じ速さで回る項を、0 でないと取り違えない）。
//! 点は経路の始めの点から取る: 極 $e^{i\theta}$ が経路の上にあると、N と 2N の和の差は $\frac1{\sin N\theta}$ の大きさなので、主値と取り違えない。
//! 一致しない（経路の上や近くの特異点・枝の切れ目・角がある）なら None で、今までの道（中を先に、外の文字の式として足す）に戻る。

use super::*;
use crate::contour::{Contour, COMPLEX_VAR, PATH_VAR};
use num_complex::Complex64 as C;

/// 内側の経路の媒介変数（外側は [`PATH_VAR`]）
const INNER_VAR: &str = "#u";

/// 点の数（各方向。2 倍でも確かめる）と、確かめに使う別の点の数。どの組も公約数が 1
const GRIDS: [(usize, usize); 4] = [(32, 45), (64, 91), (128, 181), (256, 363)];

impl Expander<'_> {
    /// 外側の経路 `c`（積分の文字 `zvar`）の中身 `body` が、もう 1 つの経路の積分と因子の積なら、2 重の和の値
    pub(super) fn double_contour(&mut self, c: &Contour, body: &Expr, zvar: &str, arc: bool) -> Option<C> {
        let (args, factor) = nested(body)?;
        let (inner, var, inner_arc) = self.nested_path(&args)?;
        let ([p], [q]) = (c.pieces.as_slice(), inner.pieces.as_slice()) else { return None };
        let factor_uses = factor.uses_var(&var);
        let f = crate::diff::mul(factor, args.last()?.clone());
        let Ok(Val::S(f)) = self.val(&f) else { return None };
        // 因子に、内側の積分の文字と同じ名前の別の文字があれば、混ぜない
        if matches!(f, Expr::Tuple(_) | Expr::List(..)) || var == zvar || factor_uses {
            return None;
        }
        // 内側の経路の式には、外側の文字が入ってもよい（|z − w| = 1/2）
        let own = |e: &Expr| e.substitute(&|v: &str| (v == PATH_VAR).then(|| Expr::Var(INNER_VAR.into())));
        let length = |d: Expr, arc: bool| if arc { Expr::Call(crate::functions::Func::Abs, vec![d]) } else { d };
        let g = f.substitute(&|v: &str| (v == var).then(|| own(&q.gamma)));
        let g = crate::diff::mul(g, length(own(&q.dgamma), inner_arc));
        let g = g.substitute(&|v: &str| (v == zvar).then(|| p.gamma.clone()));
        let g = crate::diff::mul(g, length(p.dgamma.clone(), arc));
        let ends = |s: &Self, p: &crate::contour::Piece| -> Option<(f64, f64)> {
            let (a, b) = (s.constant_value(&p.a)?, s.constant_value(&p.b)?);
            (a.im == 0.0 && b.im == 0.0 && b.re > a.re).then_some((a.re, b.re - a.re))
        };
        let (s, t) = (ends(self, p)?, ends(self, q)?);
        let prog = crate::eval::Program::compile_with(&g, &[PATH_VAR, INNER_VAR], self.params).ok()?;
        let sum = |n: usize| -> Option<(C, f64)> {
            let at = |(a, l): (f64, f64), k: usize| a + l * k as f64 / n as f64;
            let us: Vec<f64> = (0..n).map(|k| at(t, k)).collect();
            let mut out = vec![C::new(0.0, 0.0); n];
            let (mut total, mut size) = (C::new(0.0, 0.0), 0.0);
            for j in 0..n {
                let ts = vec![at(s, j); n];
                prog.eval_batch(&[&ts, &us], &mut out);
                for v in &out {
                    total += v;
                    size += v.norm();
                }
            }
            let h = s.1 * t.1 / (n * n) as f64;
            (total.is_finite() && size.is_finite()).then_some((total * h, size * h))
        };
        for (n, m) in GRIDS {
            let ((a, size), (b, _)) = (sum(n)?, sum(2 * n)?);
            if (a - b).norm() <= 1e-12 * size && (sum(m)?.0 - b).norm() <= 1e-12 * size {
                prog.used_params().iter().for_each(|p| note_param(p));
                let clean = |x: f64| if x.abs() <= 1e-13 * size { 0.0 } else { x };
                return Some(C::new(clean(b.re), clean(b.im)));
            }
        }
        None
    }

    /// `@intset` の引数が複素平面の経路の積分なら、経路・積分の文字・長さの積分か
    fn nested_path(&mut self, args: &[Expr]) -> Option<(Contour, String, bool)> {
        let (vars_e, mid) = (args.first()?, args.get(1..args.len() - 1)?);
        let mark = |a: &Expr| if let Expr::Op { op, .. } = a { op.strip_prefix("mode:").map(String::from) } else { None };
        let chains: Vec<Expr> = mid.iter().filter(|a| mark(a).is_none()).cloned().collect();
        let (mut found, mut rev) = (None, false);
        for m in mid.iter().filter_map(mark) {
            let next = match m.as_str() {
                "rev" => {
                    rev = !rev;
                    continue;
                }
                "d_z" => (COMPLEX_VAR.to_string(), false),
                "absd_z" => (COMPLEX_VAR.to_string(), true),
                m => match (m.strip_prefix("inner_"), m.strip_prefix("absinner_")) {
                    (Some(v), _) => (format!("#{v}"), false),
                    (_, Some(v)) => (format!("#{v}"), true),
                    _ => return None,
                },
            };
            if found.replace(next).is_some() {
                return None;
            }
        }
        let (var, arc) = found?;
        let c = self.lettered_path(vars_e, &chains, &var).ok()??;
        Some((if rev { c.reversed() } else { c }, var, arc))
    }
}

/// 式が「経路の積分 × ほかの因子」なら、積分の引数と、残りの因子
fn nested(e: &Expr) -> Option<(Vec<Expr>, Expr)> {
    match e {
        Expr::Op { op, args } if op == "intset" => Some((args.clone(), Expr::Num(1.0))),
        Expr::Neg(a) => nested(a).map(|(i, f)| (i, crate::diff::neg(f))),
        Expr::Bin(BinOp::Mul, a, b) => match nested(a) {
            Some((i, f)) => Some((i, crate::diff::mul(f, (**b).clone()))),
            None => nested(b).map(|(i, f)| (i, crate::diff::mul((**a).clone(), f))),
        },
        Expr::Bin(BinOp::Div, a, b) => nested(a).map(|(i, f)| (i, crate::diff::div(f, (**b).clone()))),
        _ => None,
    }
}
