//! 有限の関係の推移閉包 $R^+$ と反射推移閉包 $R^*$（定義した関係の名前に付けた `R^(+)`・`R^(∗)`）。
//!
//! 解析器は名前 1 つ（[`name`]）の集合と読み、[`crate::expand::set_def`] が [`named_set`] で組を並べた有限集合に開く。だから、行・∈・個数・⊆ の
//! どこでも、要素を並べて書いた関係と同じになる。組を並べられない関係（実数の上の $\le$ など）は開けず、使う所が「定義されていません」と言う。
//! $R^*$ に足す $(a,a)$ は、台を書いた関係（`x R y ⇔ (x, y) ∈ A × A ∧ …`）なら台の元の全部、書いていなければ関係に出てくる元の全部

use std::cmp::Ordering;

use crate::parser::{Expr, SetE};
use crate::views::{relation_points, SetNum as Num};

const REFLEXIVE: &str = " の反射推移閉包";
const TRANSITIVE: &str = " の推移閉包";

/// 閉包を運ぶ集合の名前（空白があるので、書いた名前とぶつからない）
pub(crate) fn name(relation: &str, reflexive: bool) -> String {
    format!("{relation}{}", if reflexive { REFLEXIVE } else { TRANSITIVE })
}

/// 閉包の名前（[`name`]）で、もとの関係が決めてあるか
pub(crate) fn is_name(name: &str) -> bool {
    name.strip_suffix(REFLEXIVE).or_else(|| name.strip_suffix(TRANSITIVE)).is_some_and(is_relation)
}

/// 文が、関係の名前の閉包 `R^(∗)`・`R^(+)` だけなら、関係の名前の文
pub(crate) fn base(text: &str) -> Option<&str> {
    let t = text.trim();
    let n = t.strip_suffix("^(∗)").or_else(|| t.strip_suffix("^(+)"))?.trim();
    (!n.is_empty() && n.chars().all(|c| c.is_alphanumeric() || matches!(c, '_' | '{' | '}'))).then_some(n)
}

/// 名前が、組（成分が 2 つか 4 つの点）を並べられる関係か
pub(crate) fn is_relation(name: &str) -> bool {
    crate::expand::is_set_name(name) && crate::expand::set_def(name).is_some_and(|s| matches!(crate::logic::arity(&s, &crate::expand::set_def), Ok(2 | 4)))
}

/// 閉包だけの行 `R^(+)`・`R^(∗)` の注: もとの関係に足した組
pub(crate) fn explain(source: &str) {
    const SHOWN: usize = 12;
    let Some(base) = base(source).filter(|_| source.contains("^(")) else { return };
    let base = crate::expand::set_def_name(base);
    if !is_relation(&base) {
        return;
    }
    let reflexive = source.contains('∗');
    let params = crate::expand::sliders();
    let pairs = |n: String| relation_points(&SetE::Named(n), &params);
    let (Some(old), Some(new)) = (pairs(base.clone()), pairs(name(&base, reflexive))) else { return };
    let mut added: Vec<&Vec<Num>> = new.iter().filter(|p| !old.iter().any(|q| order(p, q).is_eq())).collect();
    added.sort_by(|a, b| order(a, b));
    let shown = crate::expand::screen_name(&base);
    if added.is_empty() {
        crate::expand::add_note(&format!("足した組は無い（{shown} は、もう{}推移的）", if reflexive { "反射的で" } else { "" }));
        return;
    }
    let list: Vec<String> = added.iter().take(SHOWN).map(|p| crate::views::point_words(p)).collect();
    let text = format!("{shown} に足した組 {} 個: {}{}", added.len(), list.join("、"), if added.len() > SHOWN { "、…" } else { "" });
    crate::expand::add_note(&crate::generic::atoms::shown(&text));
}

fn order(a: &[Num], b: &[Num]) -> Ordering {
    a.iter().zip(b).map(|(x, y)| x.cmp(y)).find(|o| o.is_ne()).unwrap_or(Ordering::Equal)
}

/// [`name`] の集合の中身
pub(crate) fn named_set(name: &str) -> Option<SetE> {
    let (base, reflexive) = match name.strip_suffix(REFLEXIVE) {
        Some(b) => (b, true),
        None => (name.strip_suffix(TRANSITIVE)?, false),
    };
    let params = crate::expand::sliders();
    let pairs = relation_points(&SetE::Named(base.into()), &params)?;
    let half = match pairs.first().map(Vec::len) {
        None => return Some(SetE::Empty),
        Some(n @ (2 | 4)) => n / 2,
        _ => return None,
    };
    let mut nodes: Vec<Vec<Num>> = pairs.iter().flat_map(|p| [p[..half].to_vec(), p[half..].to_vec()]).collect();
    if reflexive {
        if let Some(carrier) = super::of(base).filter(|r| r.left.set == r.right.set).and_then(|r| relation_points(&r.left.set?, &params)) {
            nodes.extend(carrier.into_iter().filter(|p| p.len() == half));
        }
    }
    nodes.sort_by(|a, b| order(a, b));
    nodes.dedup_by(|a, b| order(a, b).is_eq());
    let n = nodes.len();
    let at = |p: &[Num]| nodes.binary_search_by(|q| order(q, p)).ok();
    let mut inside = vec![false; n * n];
    for p in &pairs {
        inside[at(&p[..half])? * n + at(&p[half..])?] = true;
    }
    for k in 0..n {
        let through: Vec<usize> = (0..n).filter(|j| inside[k * n + j]).collect();
        for i in (0..n).filter(|i| *i != k) {
            if inside[i * n + k] {
                through.iter().for_each(|j| inside[i * n + j] = true);
            }
        }
    }
    if reflexive {
        (0..n).for_each(|i| inside[i * n + i] = true);
    }
    let pair = |k: usize| Expr::Tuple(nodes[k / n].iter().chain(&nodes[k % n]).map(Num::expr).collect());
    Some(SetE::Finite((0..n * n).filter(|k| inside[*k]).map(pair).collect()))
}
