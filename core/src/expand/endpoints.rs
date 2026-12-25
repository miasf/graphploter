//! 端の点だけを書いた線積分 $\int_{(0,0)}^{(1,1)}2xy\,dx+x^2\,dy$ と、外向きの法線を掛ける線積分 $\oint_CF\cdot n\,ds$（文書 44）。
//! 端の点だけで決まるのは、場が保存場（$\partial Q/\partial x=\partial P/\partial y$）のときなので、文字のまま確かめてから、2 点を結ぶ線分に沿って積む

use super::*;
use crate::diff::{diff, neg, sub};
use crate::parser::Constant;

const XYZ: [&str; 3] = ["x", "y", "z"];

/// どこでも値のある式（多項式と、指数・三角・双曲線の関数）か
fn everywhere(e: &Expr) -> bool {
    use crate::functions::Func;
    let bad = std::cell::Cell::new(false);
    let fixed = |e: &Expr| !XYZ.iter().any(|v| e.uses_var(v));
    let _ = e.rewrite(&|x| {
        let hole = match x {
            Expr::Bin(BinOp::Div, _, d) => !fixed(d),
            Expr::Bin(BinOp::Pow, b, p) => !(fixed(b) || matches!(&**p, Expr::Num(n) if *n >= 0.0 && n.fract() == 0.0)),
            Expr::Call(f, a) => !(matches!(f, Func::Sin | Func::Cos | Func::Exp | Func::Sinh | Func::Cosh) || a.iter().all(&fixed)),
            Expr::Op { .. } | Expr::Binder { .. } => !fixed(x),
            _ => false,
        };
        bad.set(bad.get() || hole);
        None
    });
    !bad.get()
}

/// 絶対値・共役・実部・虚部・偏角の中にだけある $z$ を、$x+iy$ に。ほかの所にもあれば（空間の座標の $z$）None
pub(super) fn plane_letter(body: &Expr) -> Option<Expr> {
    use crate::functions::Func;
    let point = Expr::Bin(BinOp::Add, Box::new(Expr::Var("x".into())), Box::new(Expr::Bin(BinOp::Mul, Box::new(Expr::Const(Constant::I)), Box::new(Expr::Var("y".into())))));
    let put = |e: &Expr| e.substitute(&|v: &str| (v == "z").then(|| point.clone()));
    let new = body.rewrite(&|e| match e {
        Expr::Call(f @ (Func::Abs | Func::Conj | Func::Re | Func::Im | Func::Arg), a) if a.iter().any(|a| a.uses_var("z")) => Some(Expr::Call(*f, a.iter().map(&put).collect())),
        _ => None,
    });
    (body.uses_var("z") && !new.uses_var("z")).then_some(new)
}

impl Expander<'_> {
    /// 場の成分（座標 x, y, z の式）
    fn field(&mut self, body: &Expr, dim: usize) -> Result<Vec<Expr>, String> {
        let value = match self.val(body)? {
            Val::S(s) => s,
            Val::Fn { arity, body } if arity <= XYZ.len() => apply_body(&body, &XYZ.map(|v| Expr::Var(v.into()))[..arity]),
            Val::Fn { .. } => return Err(fn_as_value_error(body)),
        };
        match value {
            Expr::Tuple(f) if f.len() == dim => Ok(f),
            Expr::Tuple(f) => Err(format!("ベクトル場の成分の数（{}）を、点の成分の数（{dim}）にそろえてください", f.len())),
            _ => Err("F · dr の F はベクトル場 (P, Q, R) にしてください".into()),
        }
    }

    /// 端の点だけを書いた線積分の印 `{free}`: 値が経路によらないことを確かめる
    pub(super) fn path_free(&mut self, dim: usize, body: &Expr) -> Result<Expr, String> {
        let f = self.field(body, dim)?;
        let letters: Vec<String> = XYZ[..dim].iter().map(|v| v.to_string()).collect();
        let mut sure = true;
        for i in 0..dim {
            for j in i + 1..dim {
                let turn = sub(diff(&f[j], XYZ[i])?, diff(&f[i], XYZ[j])?);
                let defs = current_defs();
                let exact = crate::exact::convert::Converter::new(&defs, self.params).with_letters(&letters, &[], &turn).ok();
                if exact.is_some_and(|t| crate::discrete::letters::vanishes(&t, &letters)) {
                    continue;
                }
                sure = false;
                let program = crate::eval::Program::compile_with(&turn, &XYZ[..dim], self.params)?;
                let names = ["P", "Q", "R"];
                for at in [[0.7, 0.4, 0.3], [1.3, -0.6, 0.9], [-0.8, 1.7, 0.5], [0.35, 2.2, -1.4]] {
                    let ins: Vec<&[f64]> = at[..dim].iter().map(std::slice::from_ref).collect();
                    let mut out = [f64::NAN];
                    program.eval_batch_real(&ins, &mut out);
                    let v = out[0];
                    if v.is_finite() && v.abs() > 1e-7 {
                        return Err(format!(
                            "この線積分は、2 点を結ぶ経路で値が変わります（∂{}/∂{} と ∂{}/∂{} が違うので、保存場ではありません）。経路を ∫ の下に書いてください（例: y = x², 0 ≤ x ≤ 1 か (0, 0) → (1, 1)）",
                            names[j], XYZ[i], names[i], XYZ[j]
                        ));
                    }
                }
            }
        }
        add_note(match (sure, f.iter().all(everywhere)) {
            (true, true) => "保存場なので、2 点を結ぶどの経路でも同じ値です",
            (true, false) => "保存場です。2 点を結ぶ線分に沿って積みました（値の無い点をまわり込む経路では、違うことがあります）",
            (false, _) => "2 点を結ぶ線分に沿って積みました（調べた点では保存場ですが、式では確かめられません）",
        });
        Ok(Expr::Tuple(f))
    }

    /// $F\cdot n\,ds=P\,dy-Q\,dx$（$n$ は進む向きの右。反時計回りの閉じた曲線なら外向き）の場 $(-Q,P)$
    pub(super) fn across(&mut self, body: &Expr) -> Result<Expr, String> {
        let mut f = self.field(body, 2)?;
        add_note("法線 n は、進む向きの右側（反時計回りの閉じた曲線では外向き）");
        let q = f.remove(1);
        Ok(Expr::Tuple(vec![neg(q), f.remove(0)]))
    }
}
