//! 経路の積分の中の、主値と書いた対数 $\operatorname{Log}$。
//!
//! $\ln$・$\log$・$\sqrt{\ }$ は経路に沿って値を続ける（[`super::continued`]）が、大文字の $\operatorname{Log}$ は主値
//! $\ln\lvert z\rvert+i\operatorname{Arg}z$ と書いてあるので、枝の切れ目で $2\pi i$ だけ跳んだまま積分する:
//! $\oint_{\lvert z\rvert=1}\operatorname{Log}z\,dz=-2\pi i$（続けた $\ln z$ なら $2\pi i$）

use crate::eval::Params;
use crate::functions::Func;
use crate::parser::{BinOp, Constant, Expr};

/// 中身の中の $\operatorname{Log}$ の混ざり方
pub enum Mix {
    /// 使っていない
    Absent,
    /// ほかに多価の関数が無い: どこも続けずに積分する
    Alone,
    /// $\operatorname{Log}$ のある項の和と、続ける関数のある項の和に分かれる
    Parts(Expr, Expr),
    /// 1 つの項の中に、続ける関数と両方ある
    Tangled,
}

/// 構文解析が $\operatorname{Log}u$ に付ける形 $\ln(u+0i)$ の $u$
pub(crate) fn argument(e: &Expr) -> Option<&Expr> {
    let Expr::Call(Func::Ln, args) = e else { return None };
    let [Expr::Bin(BinOp::Add, u, zero)] = args.as_slice() else { return None };
    match &**zero {
        Expr::Bin(BinOp::Mul, a, b) if matches!((&**a, &**b), (Expr::Num(z), Expr::Const(Constant::I)) if *z == 0.0) => Some(u),
        _ => None,
    }
}

fn uses(e: &Expr, var: &str) -> bool {
    let found = std::cell::Cell::new(false);
    e.rewrite(&|x| {
        found.set(found.get() || argument(x).is_some_and(|u| u.uses_var(var)));
        None
    });
    found.get()
}

/// $\operatorname{Log}u$ を $u$ に替えても、多価の関数が残るか
fn others(e: &Expr, var: &str, params: &Params) -> bool {
    fn bare(e: &Expr) -> Expr {
        e.rewrite(&|x| argument(x).map(bare))
    }
    !super::continued::multivalued_names(&bare(e), var, params).is_empty()
}

/// $\operatorname{Log}u$ を $\ln\lvert u\rvert+i\operatorname{Arg}u$ と書いた式
pub fn opened(e: &Expr) -> Expr {
    e.rewrite(&|x| {
        let u = opened(argument(x)?);
        let size = Expr::Call(Func::Ln, vec![Expr::Call(Func::Abs, vec![u.clone()])]);
        let angle = Expr::Bin(BinOp::Mul, Box::new(Expr::Const(Constant::I)), Box::new(Expr::Call(Func::Arg, vec![u])));
        Some(Expr::Bin(BinOp::Add, Box::new(size), Box::new(angle)))
    })
}

/// [`opened`]。$f(z)=\operatorname{Log}z$ のように定義の中で使っているものも、引数を入れて開く
pub fn opened_within(e: &Expr, defs: &crate::expand::Defs) -> Expr {
    opened(&inlined(e, defs))
}

/// $\operatorname{Log}$ と、続ける関数の両方がある（$\operatorname{Log}z-\ln z$ は、同じ $\ln$ として約してはいけない）
pub fn beside_continued(e: &Expr, var: &str, defs: &crate::expand::Defs, params: &Params) -> bool {
    matches!(mix(&inlined(e, defs), var, params), Mix::Parts(..) | Mix::Tangled)
}

/// 定義の中で $\operatorname{Log}$ を使っている関数に、引数を入れて開いた式
fn inlined(e: &Expr, defs: &crate::expand::Defs) -> Expr {
    use crate::expand::Def;
    fn marked(name: &str, defs: &crate::expand::Defs, seen: &mut Vec<String>) -> bool {
        if seen.iter().any(|s| s == name) {
            return false;
        }
        seen.push(name.to_string());
        let Some(Def::Function { body, .. }) = defs.get(name) else { return false };
        let (own, calls) = (std::cell::Cell::new(false), std::cell::RefCell::new(Vec::new()));
        body.rewrite(&|x| {
            own.set(own.get() || argument(x).is_some());
            if let Expr::Apply { name, .. } = x {
                calls.borrow_mut().push(name.clone());
            }
            None
        });
        own.get() || calls.into_inner().iter().any(|n| marked(n, defs, seen))
    }
    fn go(e: &Expr, defs: &crate::expand::Defs, depth: usize) -> Expr {
        e.rewrite(&|x| match x {
            Expr::Apply { name, primes: 0, args } if depth < 32 && !defs.returns(name) && marked(name, defs, &mut Vec::new()) => match defs.get(name) {
                Some(Def::Function { args: letters, body }) if letters.len() == args.len() => {
                    let args: Vec<Expr> = args.iter().map(|a| go(a, defs, depth)).collect();
                    Some(go(&body.substitute(&|v: &str| letters.iter().position(|l| l == v).map(|k| args[k].clone())), defs, depth + 1))
                }
                _ => None,
            },
            _ => None,
        })
    }
    go(e, defs, 0)
}

/// 和の項（符号つき）
fn terms(e: &Expr, minus: bool, out: &mut Vec<Expr>) {
    match e {
        Expr::Bin(BinOp::Add, a, b) => {
            terms(a, minus, out);
            terms(b, minus, out);
        }
        Expr::Bin(BinOp::Sub, a, b) => {
            terms(a, minus, out);
            terms(b, !minus, out);
        }
        Expr::Neg(a) => terms(a, !minus, out),
        _ if minus => out.push(Expr::Neg(Box::new(e.clone()))),
        _ => out.push(e.clone()),
    }
}

/// 中身 `e`（変数 `var`）の中の $\operatorname{Log}$
pub fn mix(e: &Expr, var: &str, params: &Params) -> Mix {
    if !uses(e, var) {
        return Mix::Absent;
    }
    if !others(e, var, params) {
        return Mix::Alone;
    }
    let mut all = Vec::new();
    terms(e, false, &mut all);
    let (kept, rest): (Vec<Expr>, Vec<Expr>) = all.into_iter().partition(|t| uses(t, var));
    if rest.is_empty() || kept.iter().any(|t| others(t, var, params)) {
        return Mix::Tangled;
    }
    Mix::Parts(crate::expand::balanced(kept, BinOp::Add), crate::expand::balanced(rest, BinOp::Add))
}
