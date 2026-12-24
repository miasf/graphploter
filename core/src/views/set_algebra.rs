//! 集合の代数・ブール環・イデアル・商・準同型・表現（文書 32 `docs/plan-boolean-algebra.md` の BA6）。
//!
//! - イデアル・フィルター・超フィルターの全部は [`family`]、図の部品は [`figure`]
//! - 計算の芯（イデアル・商・直積・準同型・原子）は `fieldnum/src/congruence.rs`。集合を引数に取る関数の値を文の中で読む所は
//!   `set_of_sets/sentence.rs`、有限の関係の商 $D/R$ と $K/I$ の類は `textbook/cosets.rs`
//! - `shape`・`claim` は全部の行で呼ばれるので、文字の並びを見ただけで早く `No`・`None` を返すこと

use super::{set_of_sets, Claim, Known, Row, Shaped};
use crate::scene::Scene;

mod family;
mod figure;

pub(crate) use family::value as family_value;

/// 画面に出す代数の名前
fn shown_name(k: &str) -> String {
    crate::expand::pretty_name(crate::generic::shown(k))
}

/// 文の全体が `{ideals}(K)` の形か
pub(crate) fn is_family(text: &str) -> bool {
    family::head(text).is_some_and(|h| h.2.is_empty())
}

/// 頭が `{ideals}(K)` の形なら、その後ろ
pub(crate) fn family_rest(text: &str) -> Option<&str> {
    family::head(text).map(|h| h.2)
}

/// 形で見つける行
pub fn shape(row: &Row) -> Result<Shaped, String> {
    if let Some(s) = letters(row) {
        return Ok(Shaped::Scene(s));
    }
    Ok(Shaped::No)
}

/// 値を決めていない文字だけを並べた集合の定義 `A=⦃a,b,c⦄` で、ほかの行が、その部分集合 $\mathcal P(A)$ を使っているもの
fn letters(row: &Row) -> Option<Scene> {
    let (left, right) = row.source.split_once('=')?;
    let inner = set_of_sets::braced(set_of_sets::bare(right))?;
    let name = set_of_sets::name_of(left)?;
    let items: Vec<String> = set_of_sets::split(inner, |c| c == ',').into_iter().map(set_of_sets::name_of).collect::<Option<_>>()?;
    let free = |n: &String| !row.params.contains_key(n) && !crate::expand::is_defined(n);
    let defs = crate::expand::current_defs();
    let powers = |l: &&str| l.contains("{cal_P}") && crate::generic::uses(l, &name);
    if items.is_empty() || !items.iter().all(free) || !(defs.views.lines().iter().any(powers) || crate::algebra::powers(&name)) {
        return None;
    }
    crate::expand::mark_def_line(&name, None);
    let mut shown: Vec<String> = items.iter().map(|n| crate::expand::screen_name(n)).collect();
    shown.dedup();
    crate::expand::set_kind(format!("値を決めていない文字 {} 個の集合", shown.len()));
    let mut s = Scene::new("文字の集合");
    s.note(format!("{} は、数でなく、互いに違う元の名前と読みました（数にするなら、スライダーを足してください）", shown.join("・")));
    Some(s)
}

/// ほかの行から名前で使われる行
pub fn claim(_line: &str, _known: &Known) -> Option<Claim> {
    None
}

/// 代数から作る代数 $K/I$・$K\times L$（右辺の文。BA6 が中身を書く）
#[allow(dead_code)]
pub(crate) fn derived(_text: &str) -> Option<crate::algebra::Algebra> {
    None
}

/// `{ideals}(K)` の行
pub fn ideals(row: &Row) -> Result<Shaped, String> {
    family::row(row)
}

/// `{filters}(K)` の行
pub fn filters(row: &Row) -> Result<Shaped, String> {
    family::row(row)
}

/// `{ultrafilters}(K)` の行
pub fn ultrafilters(row: &Row) -> Result<Shaped, String> {
    family::row(row)
}
