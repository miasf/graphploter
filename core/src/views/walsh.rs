//! ブール関数のスペクトル・雑音安定性・多重線形の拡張（文書 32 `docs/plan-boolean-algebra.md` の BA4）。
//!
//! 今は空の形だけ（BA0）。BA4 の担当が、下の関数の中身を差し替える（表の行は `views/mod.rs` にもうある）。
//! `shape`・`claim` は全部の行で呼ばれるので、文字の並びを見ただけで早く `No`・`None` を返すこと

use super::{Claim, Known, Row, Shaped};
use crate::expand::{Expander, Val};
use crate::parser::{BinOp, Expr};

/// 形で見つける行
pub fn shape(_row: &Row) -> Result<Shaped, String> {
    Ok(Shaped::No)
}

/// ほかの行から名前で使われる行
pub fn claim(_line: &str, _known: &Known) -> Option<Claim> {
    None
}

/// `{walsh}(…)` の行
pub fn walsh(_row: &Row) -> Result<Shaped, String> {
    Err(super::soon("walsh"))
}

/// 式の中の `{walsh}(f)`: 変数の選び方 $S \in \{0,1\}^n$ に係数を返す関数。$\operatorname{walsh}(f)(0,0,1)$ は、3 番目の変数だけの係数。
/// 0・1 でない引数では値なし
pub(crate) fn value(x: &mut Expander, args: &[Expr]) -> Result<Val, String> {
    let [f] = args else { return Err("walsh(f) の f は、0・1 の関数の名前 1 つです".into()) };
    let table = crate::value_logic::table::of(x, f)?;
    let c = fieldnum::walsh::coefficients(&table.values);
    let s = |k: usize| Expr::Var(crate::expand::arg_name(k));
    let bits = (1..table.n()).fold(s(0), |e, k| Expr::Call(crate::functions::Func::BXor, vec![e, s(k)]));
    // 1 ∨ (s₁ ⊕ s₂ ⊕ …) は、引数が 0・1 ならいつも 1、ほかは値なし
    let only_bits = Expr::Call(crate::functions::Func::BOr, vec![Expr::Num(1.0), bits]);
    Ok(Val::Fn { arity: table.n(), body: Expr::Bin(BinOp::Mul, Box::new(chosen(&c, 0)), Box::new(only_bits)) })
}

/// 0・1 の引数 `#k`, `#k+1`, … で選んだ値: a + #k (b − a) を、引数の順に入れ子にする
fn chosen(values: &[f64], k: usize) -> Expr {
    use crate::diff::{add, mul, sub};
    let (a, b) = values.split_at(values.len() / 2);
    if a.is_empty() {
        return Expr::Num(b[0]);
    }
    let low = chosen(a, k + 1);
    if a == b {
        return low;
    }
    add(low.clone(), mul(Expr::Var(crate::expand::arg_name(k)), sub(chosen(b, k + 1), low)))
}

/// 式の中の `{mle}(…)`
pub(crate) fn mle(_x: &mut Expander, _args: &[Expr]) -> Result<Val, String> {
    Err(super::soon("mle"))
}

/// 式の中の `{Stab}(…)`
pub(crate) fn stability(_x: &mut Expander, _args: &[Expr]) -> Result<Val, String> {
    Err(super::soon("Stab"))
}
