//! 多値・t ノルム・随伴・α 切断・関係の合成・確率の区間（文書 32 `docs/plan-boolean-algebra.md` の BA7）。
//!
//! 計算を別に持たず、**短い書き方を定義の文に直す**のが芯（[`notation`]）。だから短い行と定義の行は、いつも同じ答え・同じ絵になる:
//!
//! | 書き方 | 中身 |
//! |---|---|
//! | `{luk}(x,y)` | $\max(0,x+y-1)$（[`luk`]） |
//! | `S=T^(∗)`・`T^(∗)(a,b)` | 双対 $1-T(1-x,1-y)$ |
//! | `a⇒_(T)b` | T の含意 $\max\{t\in[0,1]\mid T(a,t)\le b\}$（代数の読み手 `crate::algebra` に、T の含意として渡す） |
//! | `R∘_(max,min)S`・`Q_(ij)=max_k min(R_(ik),S_(kj))` | 関係の合成（[`compose`]。通る道を囲んだ表） |
//!
//! T は 2 変数の関数の定義の行なら何でもよい。α 切断 $\{x\mid\mu(x)\ge\alpha\}$ と確率の区間 $\max(0,p+q-1)\le P(A\cap B)\le\min(p,q)$ は、
//! ふつうの集合・曲面の行のまま動く。
//!
//! ⚙ の値: `tnorm`（2 変数の関数の行に、角の 4 点と t ノルムの条件を足す。[`conditions`]）・`rcX`・`rcY`（合成の、たたいたマス）

mod compose;
mod conditions;
mod notation;

use super::{Claim, Known, Row, Shaped};
use crate::diff::{add, sub};
use crate::expand::{Expander, Val};
use crate::functions::Func;
use crate::parser::Expr;

pub(crate) use compose::value as relcomp;
pub(crate) use notation::{implications, open};

/// 形で見つける行
pub fn shape(row: &Row) -> Result<Shaped, String> {
    if let Some(note) = notation::reading(row.source) {
        crate::expand::add_note(&note);
    }
    if row.source.contains("@relcomp(") {
        return compose::shape(row);
    }
    if row.settings.on("tnorm", false) {
        return conditions::attach(row);
    }
    Ok(Shaped::No)
}

/// ほかの行から名前で使われる行（どれも、ふつうの定義の行に直してある）
pub fn claim(_line: &str, _known: &Known) -> Option<Claim> {
    None
}

/// 式の中の `{luk}(a,b)`: $\max(0,a+b-1)$
pub(crate) fn luk(x: &mut Expander, args: &[Expr]) -> Result<Val, String> {
    let two = |a: Expr, b: Expr| Val::S(Expr::Call(Func::Max, vec![Expr::Num(0.0), sub(add(a, b), Expr::Num(1.0))]));
    match args {
        [a, b] => Ok(two(x.scalar(a)?, x.scalar(b)?)),
        [one] => match x.val(one)? {
            Val::S(Expr::Tuple(v)) if v.len() == 2 => Ok(two(v[0].clone(), v[1].clone())),
            _ => Err("luk(x, y) の引数は 2 つです".into()),
        },
        _ => Err("luk(x, y) の引数は 2 つです".into()),
    }
}
