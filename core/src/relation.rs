//! 二項関係（`docs/plan-relations.md`。文書 13 の RL1）。
//!
//! 関係は「2 つ組の集合」（平面の点どうしの関係は 4 つ組の集合）。定義は今の集合の定義（M11）にそのまま乗る:
//! - `R = ⦃(x, y) ∣ 条件⦄`・`R = ⦃(x, y) ∣ ((x, y) ∈ A × B) ∧ 条件⦄`（台つき）
//! - `x ∼ y ⇔ 条件`・`(x, y) ≼ (u, v) ⇔ 条件`（[`crate::parser::relation_head`]。`∼ = ⦃(x, y) ∣ 条件⦄` と同じ定義）
//!
//! 名前が 2 つ組・4 つ組の集合として定義されているときだけ、条件の中の `x R y` を `(x, y) ∈ R` と読む（解析器の `rels`）。
//! 未定義・スライダーの `R` は今までどおり掛け算。判定（RL5〜）・逆関係と合成（RL4）は、ここの [`Relation`] を読む

use crate::expand::{relation_line, set_def};
use crate::parser::{Expr, Formula, SetE};

/// 判定の核（3 値の所属・ファイバー・反例の探し方。RL5）
pub mod judge;

/// 関係の片側（左の変数と定義域、右の変数と終域）
#[derive(Debug, Clone, PartialEq)]
pub struct Side {
    /// 変数（1 つか、平面の点なら 2 つ）
    pub vars: Vec<String>,
    /// 書かれた台（`(x, y) ∈ A × B` の A・B）。書かれていなければ None（全体）
    pub set: Option<SetE>,
}

/// 関係の定義のしかた
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Declared {
    /// 集合の定義 `R = ⦃(x, y) ∣ …⦄`
    Set,
    /// ⇔ の定義 `x R y ⇔ …`
    Iff,
}

/// 関係の形
#[derive(Debug, Clone, PartialEq)]
pub struct Relation {
    pub name: String,
    pub left: Side,
    pub right: Side,
    /// 左右の変数についての条件（台の所属は入れない）
    pub cond: Formula,
    pub declared: Declared,
}

/// 名前の定義から関係の形を作る。点が変数だけの 2 つ組・4 つ組の集合の定義でなければ None
pub fn of(name: &str) -> Option<Relation> {
    if !names().iter().any(|n| n == name) {
        return None;
    }
    let SetE::Builder { point: Expr::Tuple(items), cond } = set_def(name)? else { return None };
    let vars: Vec<String> = items
        .iter()
        .map(|e| match e {
            Expr::Var(v) => Some(v.clone()),
            _ => None,
        })
        .collect::<Option<_>>()?;
    let half = vars.len() / 2;
    if !matches!(vars.len(), 2 | 4) {
        return None;
    }
    // 台 `(x, y) ∈ A × B` を条件から外す（latex.ts の `\{(x,y)\in A\times B\mid …\}` は `((x,y) ∈ A × B) ∧ (…)` で届く）
    let point = Expr::Tuple(items.clone());
    let (sets, cond) = split_carrier(&cond, &point, half);
    let (lset, rset) = match sets {
        Some((a, b)) => (Some(a), Some(b)),
        None => (None, None),
    };
    let declared = if relation_line(name).is_some() { Declared::Iff } else { Declared::Set };
    Some(Relation {
        name: name.to_string(),
        left: Side { vars: vars[..half].to_vec(), set: lset },
        right: Side { vars: vars[half..].to_vec(), set: rset },
        cond,
        declared,
    })
}

/// 条件の先頭の「点 ∈ 直積」を、左右の台に分ける。直積が無ければ (None, 条件そのまま)
fn split_carrier(cond: &Formula, point: &Expr, half: usize) -> (Option<(SetE, SetE)>, Formula) {
    let carrier = |f: &Formula| -> Option<(SetE, SetE)> {
        let Formula::In(p, SetE::Product(parts)) = f else { return None };
        if p != point {
            return None;
        }
        match parts.len() {
            2 => Some((parts[0].clone(), parts[1].clone())),
            4 if half == 2 => Some((SetE::Product(parts[..2].to_vec()), SetE::Product(parts[2..].to_vec()))),
            _ => None,
        }
    };
    match cond {
        Formula::And(v) => {
            if let Some(k) = v.iter().position(|f| carrier(f).is_some()) {
                let sets = carrier(&v[k]);
                let mut rest: Vec<Formula> = v.iter().enumerate().filter(|(i, _)| *i != k).map(|(_, f)| f.clone()).collect();
                let rest = if rest.len() == 1 { rest.remove(0) } else if rest.is_empty() { Formula::True } else { Formula::And(rest) };
                return (sets, rest);
            }
            (None, cond.clone())
        }
        f => match carrier(f) {
            Some(sets) => (Some(sets), Formula::True),
            None => (None, f.clone()),
        },
    }
}

/// 中置で読む名前（解析器に渡す）
pub fn names() -> Vec<String> {
    crate::expand::relation_names().to_vec()
}
