//! 乱数の標本（文書 25 の 2.2・FV1・FV11 の道すじ）。
//!
//! - 届く文: `X∼N(0,1)`・`X_(k)∼U(0,1)`・`X,Y∼ {Exp} (1)`・`X∼(1,2,3)`（有限集合 {1,2,3} も丸括弧で届く）・`X∼f`・
//!   `M=((1)/(30)) @sum(k,1,30) X_(k)`・`y= @prob(@cases(1,Y>x;0))`（$P(Y > x)$。条件つき確率は引数 2 つ）・`@mean(X)`（$\mathbb{E}[X]$）。
//!   `E[X]`・`V[X]` は文字のまま届く（リストを掛けた式と同じ文なので、乱数の行・式の中で X が乱数のときだけ平均と読む。[`Shaped::Rewrite`] で書き直してよい）
//! - `∼` は関係・漸近の記号でもある。分布と読むのは、左が名前（番号つき・カンマの並びも）で、右の全体が分布のときだけ（[`declaration`]）
//! - [`claim`] に入れた名前は、式の中では [`super::ValueFn`] が値にする（標本 1 本の値。番号 `X_(k)` は [`super::Use::index`]）。
//!   作った量 `Y = X^2 + 1` は、[`Known::claims`] に X があるのを見て引き受ける
//! - 計算の芯（番号で引く乱数・分布の逆関数）は `core/fieldnum/src/rng.rs`・`dist.rs`
//! - 種・標本の数は ⚙（`Row::settings`）。ほかの行の種は [`Row::settings_of`]（X の行で「引き直す」と、X を使う行も変わる）
//! - テストは `core/tests/view_random.rs`

use super::{soon, split_args, Arg, Claim, Known, Row, Shaped};
use crate::expand::{Expander, Val};
use crate::parser::Expr;

/// 分布の名前と引数の数（`∼` の右のときだけ。ほかの所の N・U・Beta は今までどおり）
pub const DISTRIBUTIONS: &[(&str, usize)] = &[("N", 2), ("U", 2), ("Exp", 1), ("Bin", 2), ("Poisson", 1), ("Beta", 2), ("Gamma", 2)];

/// 乱数の宣言 `左 ∼ 分布(…)` なら、（左の名前の文, 分布の名前, 引数）
pub fn declaration(line: &str) -> Option<(Vec<Arg>, &'static str, Vec<Arg>)> {
    let (left, right) = line.split_once('∼')?;
    let right = right.trim();
    let open = right.find('(')?;
    let name = right[..open].trim().trim_start_matches('{').trim_end_matches('}');
    let &(name, arity) = DISTRIBUTIONS.iter().find(|d| d.0 == name)?;
    let args = split_args(right[open..].strip_prefix('(')?.strip_suffix(')')?)?;
    let names = split_args(left)?;
    let named = |a: &Arg| !a.text.is_empty() && !a.text.contains(['=', '⇔', '∣', ' ', '+', '-', '*', '/', '^']);
    (args.len() == arity && !names.is_empty() && names.iter().all(named)).then_some((names, name, args))
}

/// 乱数の宣言・乱数から作った量の行を引き受けるか
pub fn claim(_: &str, _: &Known) -> Option<Claim> {
    None
}

/// 乱数の宣言の行と、乱数の名前を使う行
pub fn row(row: &Row) -> Result<Shaped, String> {
    match declaration(row.source) {
        Some((_, name, _)) => Err(soon(&format!("分布 {name}(…) の乱数"))),
        None => Ok(Shaped::No),
    }
}

/// `@prob(条件)`: 確率（標本の割合）。関係は引数にできないので、`latex.ts` は条件を `@cases(1,条件;0)` に入れて渡す（= 条件の指示関数の平均）
pub(crate) fn prob(_: &mut Expander, _: &[Expr]) -> Result<Val, String> {
    Err(soon("確率 P(…)"))
}

/// `@mean(式)`: 平均
pub(crate) fn mean(_: &mut Expander, _: &[Expr]) -> Result<Val, String> {
    Err(soon("平均 E[…]"))
}

/// `@var(式)`: 分散
pub(crate) fn var(_: &mut Expander, _: &[Expr]) -> Result<Val, String> {
    Err(soon("分散 V[…]"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn declarations_are_told_from_relations() {
        let (names, d, args) = declaration("X∼N(0,1)").unwrap();
        assert_eq!((names[0].text.as_str(), d, args.len()), ("X", "N", 2));
        assert_eq!(declaration("X_(k)∼{Exp}(2)").unwrap().1, "Exp");
        assert_eq!(declaration("X,Y∼U(0,1)").unwrap().0.len(), 2);
        // 関係・漸近・引数の数の違うもの・後ろに続きのあるものは、分布でない
        for line in ["x∼y", "x∼y⇔x-y=0", "x∼N", "f(x)∼x^2", "x∼N(y)", "X∼N(0,1)+1", "x+1∼U(0,1)", "N(0,1)"] {
            assert!(declaration(line).is_none(), "{line}");
        }
    }
}
