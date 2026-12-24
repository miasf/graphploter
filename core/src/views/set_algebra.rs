//! 集合の代数・ブール環・イデアル・商・準同型・表現（文書 32 `docs/plan-boolean-algebra.md` の BA6）。
//!
//! - イデアル・フィルター・超フィルターの全部は [`family`]、商・直積・自由な代数は [`derived`]、図の部品は [`figure`]
//! - 計算の芯（イデアル・商・直積・準同型・原子）は `fieldnum/src/congruence.rs`。集合を引数に取る関数の値を文の中で読む所は
//!   `set_of_sets/sentence.rs`、有限の関係の商 $D/R$ と $K/I$ の類は `textbook/cosets.rs`
//! - `shape`・`claim` は全部の行で呼ばれるので、文字の並びを見ただけで早く `No`・`None` を返すこと

use super::{set_of_sets, Claim, Known, Row, Shaped};
use crate::scene::Scene;

pub(crate) mod derived;
mod family;
mod figure;
pub(crate) mod maps;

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
    use crate::algebra::Query;
    match crate::algebra::query(row.source) {
        Some(Query::Map(asked)) => {
            let s = maps::row(row, &asked)?;
            crate::expand::set_kind(s.kind.clone());
            return Ok(Shaped::Scene(s));
        }
        Some(Query::Algebra(k)) => return super::algebra::definition(row, &k).map(Shaped::Scene),
        _ => {}
    }
    // 代数でない名前の写像の宣言
    if let Some((h, rest)) = row.source.split_once(':').filter(|(h, r)| r.contains('→') && set_of_sets::name_of(h).is_some()) {
        let sides = rest.replace('→', " と ");
        return Err(format!("写像の宣言の後に「, x ↦ 式」を続けて書いてください（h: A → B, x ↦ x^2）。{sides} が代数の行の名前なら、{}(x) = … の行を足すと、準同型かどうかを調べます", h.trim()));
    }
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

/// この機能が描く代数の行か（`views/algebra.rs` が先に見て、譲る）
pub(crate) fn owns(q: &crate::algebra::Query) -> bool {
    use crate::algebra::Query;
    matches!(q, Query::Map(_)) || matches!(q, Query::Algebra(k) if crate::algebra::derived(k).is_some())
}

/// 代数から作った代数の行（$L=K/I$・$K\times L$・$\operatorname{free}(x,y)$）の、絵。None なら演算表
pub(crate) fn picture(row: &Row, a: &crate::algebra::Algebra) -> Result<Option<Scene>, String> {
    derived::picture(row, a)
}

/// 演算の表を作らない大きさの、自由な代数の行
pub(crate) fn large(row: &Row, d: &derived::Derived) -> Result<Option<Scene>, String> {
    match d {
        derived::Derived::Free(l) if l.len() > 3 => derived::large_free(row, l),
        _ => Ok(None),
    }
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
