//! 値がベクトル・行列の積分 $\int_0^1e^{sA}\,ds$・$\int_0^\pi\gamma(t)\,dt$ を、成分ごとの積分にする（文書 41 の CG6）。
//!
//! 今までの積分の道が**断った行だけ**を受ける（中身が数の積分の答えは変えない）。1 つの成分だけ値が無いときは、その成分を言う。

use super::linalg::Mat;
use super::*;
use crate::limits_state::{eval, State};

/// 成分の場所の言い方（ベクトルは番号、行列は行と列。1 始まり）
pub(crate) fn place(k: usize, cols: usize) -> String {
    if cols == 1 { format!("第 {} 成分", k + 1) } else { format!("({}, {}) 成分", k / cols + 1, k % cols + 1) }
}

/// 値の無い成分を言う文の頭（ほかの誤りと見分ける）
pub(crate) const NO_VALUE: &str = "成分ごとに積分すると、";

/// 中身に、組・行列になりうるものがあるか（無ければ、展開し直さずに帰る）
fn mentions_parts(e: &Expr, depth: usize) -> bool {
    let found = std::cell::Cell::new(false);
    e.rewrite(&|x| {
        let hit = match x {
            Expr::Matrix { .. } | Expr::Tuple(_) => true,
            Expr::Var(n) | Expr::Apply { name: n, .. } | Expr::Index { name: n, .. } => match current_defs().get(n) {
                Some(Def::Value(v) | Def::Function { body: v, .. }) => depth < 8 && !current_defs().returns(n) && mentions_parts(v, depth + 1),
                _ => matches!(x, Expr::Index { .. }) && depth == 0,
            },
            _ => false,
        };
        found.set(found.get() || hit);
        None
    });
    found.get()
}

#[derive(Clone, Copy, PartialEq)]
enum Shape {
    Number,
    Vector,
    Matrix,
}

/// 書いた形だけから分かる、値の種類。`body_of` は、名前の定義の中身
fn shape(e: &Expr, body_of: &dyn Fn(&str) -> Option<Expr>, depth: usize) -> Shape {
    use Shape::*;
    let of = |e: &Expr| shape(e, body_of, depth);
    let either = |a: Shape, b: Shape| if a == Number { b } else { a };
    match e {
        Expr::Matrix { cols: 1, .. } | Expr::Tuple(_) => Vector,
        Expr::Matrix { .. } => Matrix,
        Expr::Var(n) | Expr::Apply { name: n, .. } if depth < 8 => body_of(n).map_or(Number, |b| shape(&b, body_of, depth + 1)),
        Expr::Neg(a) => of(a),
        Expr::Bin(BinOp::Add | BinOp::Sub, a, b) => either(of(a), of(b)),
        Expr::Bin(BinOp::Mul, a, b) => match (of(a), of(b)) {
            (Vector, Vector) => Number,
            (Matrix, x) | (x, Matrix) if x != Number => x,
            (a, b) => either(a, b),
        },
        Expr::Bin(BinOp::Div, a, _) => of(a),
        Expr::Bin(BinOp::Pow, a, b) => if of(a) == Matrix || of(b) == Matrix { Matrix } else { Number },
        Expr::Call(Func::Exp, a) => a.first().map_or(Number, of),
        Expr::Op { op, args } if op == "inv" || op == "transpose" => args.first().map_or(Number, of),
        Expr::Op { op, args } if op == "intset" => args.last().map_or(Number, of),
        Expr::Binder { op, body, .. } if matches!(op.as_str(), "int" | "diff" | "sum") => of(body),
        Expr::Binder { op, body, .. } if crate::views::product_integral::is_name(op) => if of(body) == Matrix { Matrix } else { Number },
        _ => Number,
    }
}

/// 値がベクトル・行列の積分か、行列の積の積分が書いてあるか（`P = …` の行を、名前の付いた値にする）
pub(super) fn integral_value(e: &Expr, body_of: &dyn Fn(&str) -> Option<Expr>) -> bool {
    let found = std::cell::Cell::new(false);
    e.rewrite(&|x| {
        let hit = match x {
            Expr::Binder { op, .. } => op == "int" || crate::views::product_integral::is_name(op),
            Expr::Op { op, .. } => op == "intset",
            _ => false,
        };
        found.set(found.get() || hit);
        None
    });
    found.get() && shape(e, body_of, 0) != Shape::Number
}

/// 値がベクトル・行列になりうる積分が書いてあるか
pub(crate) fn has_integral(e: &Expr) -> bool {
    let found = std::cell::Cell::new(false);
    e.rewrite(&|x| {
        found.set(found.get() || matches!(x, Expr::Binder { op, body, .. } if op == "int" && mentions_parts(body, 0)));
        None
    });
    found.get()
}

/// 組・行列のまま、数の積分に入ってしまったか（$w_1(s_1,s_1^2)+\dots$ の形。式としては読めない）
pub(super) fn left_over(body: &Expr, value: &Expr) -> bool {
    if !mentions_parts(body, 0) {
        return false;
    }
    let found = std::cell::Cell::new(false);
    value.rewrite(&|x| {
        found.set(found.get() || matches!(x, Expr::Matrix { .. } | Expr::Tuple(_)));
        None
    });
    found.get()
}

/// 中身の成分（行の数・列の数・成分の式）。文字 `from` は `to` に替えて展開する
fn parts(x: &mut Expander, from: &str, to: &str, body: &Expr) -> Option<Mat> {
    let renamed = body.substitute(&|n| (n == from).then(|| Expr::Var(to.into())));
    let depth = x.stack.len();
    let value = x.scalar(&renamed);
    x.stack.truncate(depth);
    let value = units::settled(value.ok()?).ok()?;
    matches!(value, Expr::Tuple(_) | Expr::Matrix { .. }).then(|| Mat::of(&value)).flatten()
}

/// $e^{sA}$ の中身なら、A の固有値の実部の最大（値の無い理由に添える）
fn growth(x: &mut Expander, var: &str, body: &Expr) -> Option<f64> {
    let power = match body {
        Expr::Bin(BinOp::Pow, e, p) if matches!(**e, Expr::Const(crate::parser::Constant::E)) => (**p).clone(),
        Expr::Call(Func::Exp, a) => a.first()?.clone(),
        _ => return None,
    };
    let params = x.params;
    let mut at = |v: f64| {
        let e = power.substitute(&|n| (n == var).then_some(Expr::Num(v)));
        let m = Mat::of(&x.scalar(&e).ok()?).filter(|m| m.rows == m.cols && m.rows > 1)?;
        Some((m.rows, numbers(&m.items, params)?))
    };
    let ((_, zero), (n, one), (_, two)) = (at(0.0)?, at(1.0)?, at(2.0)?);
    if zero.iter().any(|v| *v != 0.0) || one.iter().zip(&two).any(|(a, b)| (2.0 * a - b).abs() > 1e-12 * b.abs().max(1.0)) {
        return None;
    }
    let z: Vec<(f64, f64)> = one.iter().map(|v| (*v, 0.0)).collect();
    fieldnum::matrices::eigenvalues(n, &z)?.into_iter().map(|e| e.0).reduce(f64::max)
}

impl Expander<'_> {
    /// 値がベクトル・行列の積分。中身がそうでなければ None
    pub(super) fn integral_by_parts(&mut self, var: &str, args: &[Expr], body: &Expr) -> Option<Result<Expr, String>> {
        if !mentions_parts(body, 0) {
            return None;
        }
        // 内側の名前が、展開した先の同じ名前とぶつからないように
        let mut local = "intpart".to_string();
        while body.uses_var(&local) || args.iter().any(|a| a.uses_var(&local)) {
            local.push('a');
        }
        let m = parts(self, var, &local, body)?;
        let mut items = Vec::with_capacity(m.items.len());
        for (k, f) in m.items.iter().enumerate() {
            let made = match self.integral(&local, args, f) {
                // 原始関数は、書いた文字で
                Ok(v) if args.is_empty() => Ok(v.substitute(&|n| (n == local).then(|| Expr::Var(var.into())))),
                r => r,
            };
            match made {
                Ok(v) => items.push(v),
                Err(why) => {
                    let node = Expr::Binder { op: "int".into(), var: local.clone(), args: args.to_vec(), body: Box::new(f.clone()) };
                    let why = match eval::of_expr(&node, self.params, eval::LIGHT_WORK).0 {
                        Ok(s @ (State::Infinite(_) | State::Oscillates | State::Cancels)) => s.reason(),
                        _ => why.replace(&local, var),
                    };
                    let endless = args.iter().any(|a| a.infinity_sign().is_some());
                    let because = match growth(self, var, body) {
                        Some(g) if endless && g > -1e-12 => format!("。e^{{sA}} の ∞ までの積分に値があるのは、A の固有値の実部がすべて負のときだけです（最大の実部は {}）", crate::limit::number_text(if g.abs() < 1e-12 { 0.0 } else { g })),
                        _ => String::new(),
                    };
                    return Some(Err(format!("{NO_VALUE}{}が決まりません: {why}{because}", place(k, m.cols))));
                }
            }
        }
        Some(Ok(match m.cols {
            1 => Expr::Tuple(items),
            cols => Expr::Matrix { rows: m.rows, cols, items },
        }))
    }

    /// 平面・空間の範囲や、曲線の上の積分で、中身がベクトル・行列のもの $\iint_D(x,y)\,dA$（`@intset` の引数の全部）
    pub(super) fn region_by_parts(&mut self, args: &[Expr]) -> Option<Result<Expr, String>> {
        let (body, rest) = args.split_last()?;
        // F·dr・F·dS の組は、ベクトル場
        if rest.iter().any(|a| matches!(a, Expr::Op { op, .. } if op == "mode:vec")) || !mentions_parts(body, 0) {
            return None;
        }
        let m = parts(self, "", "", body)?;
        let mut items = Vec::with_capacity(m.items.len());
        for (k, f) in m.items.iter().enumerate() {
            let one: Vec<Expr> = rest.iter().cloned().chain([f.clone()]).collect();
            match self.region_integral(&one) {
                Ok(v) => items.push(v),
                Err(why) => return Some(Err(format!("{NO_VALUE}{}が決まりません: {why}", place(k, m.cols)))),
            }
        }
        Some(Ok(match m.cols {
            1 => Expr::Tuple(items),
            cols => Expr::Matrix { rows: m.rows, cols, items },
        }))
    }
}
