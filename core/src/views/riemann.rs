//! リーマン和・上の和・下の和・スティルチェスの和と、上積分・下積分・振れ幅・全変動（文書 28 の 2.5・2.7a・RL4）。
//!
//! 命令の引数（解析器 `parser/notation.rs` が作る。省いた引数は `Expr::Text("")`）:
//!
//! | 届く文 | 命令 | 引数 |
//! |---|---|---|
//! | `R(f,{Delta},{zeta})`・`S(f,{Delta},{zeta})`・`R(f,{Delta},{zeta};g)` | `rsum` | 名前, f, Δ, ζ, g（g は書いたときだけ） |
//! | `U(f,{Delta})`・`S(f,{Delta})`・`conj(S)(f,{Delta})` | `upsum` | 名前（`U`・`S`・`bar_S`）, f, Δ |
//! | `L(f,{Delta})`・`s(f,{Delta})`・`{under_S}(f,{Delta})` | `downsum` | 名前, f, Δ |
//! | `@upint(x,a,b)(f)`・`@lowint(x,a,b)(f,g(x))` | `upint`・`lowint` | x, a, b, f か組 (f, g) |
//! | `@infpart U(f,{Delta})`・`@suppart L(f,{Delta})` | `infpart`・`suppart` | 和の式 |
//! | `@stieltjes(x,a,b)(f,g(x))`・`@int(g,a,b)(f)`（g は関数の定義） | `stieltjes` | x, a, b, 組 (f, g) |
//! | `V_(a)^(b)(f)`・`@variation(f,a,b)` | `variation` | f, a, b |
//! | `{omega}_(f)([a,b])`・`{omega}_(f)(x)` | `oscillation` | f, 集合（`Expr::Cond`）か点の式 |
//!
//! - f は、定義した関数の名前（`Expr::Var`。`x.val` で `Val::Fn` になる）か、x の式（`x^(2)`・`sin` は `sin(x)`）
//! - 名前 `R`・`U` などのスライダーがあれば、いつもそちら（[`taken`]）。同じ名前の関数の定義は、解析器が先に呼び出しにする
//! - 分割の点は [`super::partition::nodes_of`]（区間の数に上限が無いので、点は番号から取る）
//! - テストは `core/tests/view_riemann.rs`

use super::{soon, Row, Shaped};
use crate::expand::{Expander, Val};
use crate::parser::{BinOp, Expr};

/// リーマン和の行の絵（短冊・代表点の ●・上の和と下の和の帯）。中身は RL4
pub fn row(_: &Row) -> Result<Shaped, String> {
    Ok(Shaped::No)
}

/// 和の名前（1 つ目の引数）と同じ名前のスライダーがあれば、今までどおり名前と組 (f, Δ, …) の積
fn taken(x: &mut Expander, args: &[Expr]) -> Option<Result<Val, String>> {
    let Expr::Var(name) = args.first()? else { return None };
    let plain = name.trim_start_matches("bar_");
    if !x.params.contains_key(plain) {
        return None;
    }
    let items: Vec<Expr> = args[1..].iter().filter(|a| !matches!(a, Expr::Text(_))).cloned().collect();
    Some(x.val(&Expr::Bin(BinOp::Mul, Box::new(Expr::Var(plain.into())), Box::new(Expr::Tuple(items)))))
}

/// 中身がまだの和。分割の誤り（増えていない並びなど）は先に出す
fn sum(x: &mut Expander, args: &[Expr], what: &str) -> Result<Val, String> {
    if let Some(v) = taken(x, args) {
        return v;
    }
    if let Some(d) = args.get(2) {
        super::partition::nodes_of(x, d)?;
    }
    Err(soon(what))
}

/// $R(f, \Delta, \zeta)$・$R(f, \Delta, \zeta; g)$
pub(crate) fn rsum(x: &mut Expander, args: &[Expr]) -> Result<Val, String> {
    sum(x, args, "リーマン和 R(f, Δ, ζ)")
}

/// 上の和
pub(crate) fn upsum(x: &mut Expander, args: &[Expr]) -> Result<Val, String> {
    sum(x, args, "上の和")
}

/// 下の和
pub(crate) fn downsum(x: &mut Expander, args: &[Expr]) -> Result<Val, String> {
    sum(x, args, "下の和")
}

/// 上積分
pub(crate) fn upint(_: &mut Expander, _: &[Expr]) -> Result<Val, String> {
    Err(soon("上積分"))
}

/// 下積分
pub(crate) fn lowint(_: &mut Expander, _: &[Expr]) -> Result<Val, String> {
    Err(soon("下積分"))
}

/// $\inf_\Delta U(f, \Delta)$
pub(crate) fn infpart(_: &mut Expander, _: &[Expr]) -> Result<Val, String> {
    Err(soon("分割を動かした下限 inf_Δ"))
}

/// $\sup_\Delta L(f, \Delta)$
pub(crate) fn suppart(_: &mut Expander, _: &[Expr]) -> Result<Val, String> {
    Err(soon("分割を動かした上限 sup_Δ"))
}

/// $\int_a^b f\,dg$
pub(crate) fn stieltjes(_: &mut Expander, _: &[Expr]) -> Result<Val, String> {
    Err(soon("スティルチェス積分 ∫ f dg"))
}

/// $V_a^b(f)$・$\int_a^b |df|$
pub(crate) fn variation(_: &mut Expander, _: &[Expr]) -> Result<Val, String> {
    Err(soon("全変動"))
}

/// $\omega_f([a, b])$・$\omega_f(x)$
pub(crate) fn oscillation(_: &mut Expander, _: &[Expr]) -> Result<Val, String> {
    Err(soon("振れ幅 ω_f"))
}
