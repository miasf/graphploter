//! 有限個の点の集合の包含・等しさは、点を並べて比べる（検算 qa6）。
//!
//! 前は、条件で選んだ組の集合 $R=\{(x,y)\in X^2\mid x\equiv y\pmod2\}$ を条件の境目の数値で調べて、$R\subseteq R^{-1}$ を
//! 「偽。(1, 1) は左にあって右に無い」と答えた。逆関係・合成・∪∩∖△ の中も、点の並びにする。
//! 1 つでも並べられない・丸めた数の成分があれば None（今までの道に任せる）

use crate::eval::Params;
use crate::parser::{Expr, SetE};

type Points = Vec<Vec<f64>>;

/// 並べて比べる点の数の目安（組の数はこの 2 乗）
const MOST: usize = 3000;

/// 集合の点の全部
pub(super) fn points(s: &SetE, params: &Params, depth: usize) -> Option<Points> {
    let go = |s: &SetE| points(s, params, depth + 1);
    let mut out: Points = match s {
        SetE::Empty => Vec::new(),
        SetE::Named(n) if depth <= super::sets::MAX_NAMES => go(&crate::expand::set_def(n)?)?,
        SetE::Finite(_) => crate::relation::enumerate(s, params)?,
        SetE::Product(parts) => {
            let parts = parts.iter().map(go).collect::<Option<Vec<_>>>()?;
            (parts.iter().map(Vec::len).product::<usize>() <= MOST).then_some(())?;
            parts.iter().fold(vec![Vec::new()], |all: Points, p| all.iter().flat_map(|a| p.iter().map(move |b| a.iter().chain(b).copied().collect())).collect())
        }
        SetE::Builder { .. } => crate::value_logic::finite::listed(s, params)?,
        SetE::Inverse(a) => go(a)?.into_iter().map(|p| (p.len() % 2 == 0).then(|| [&p[p.len() / 2..], &p[..p.len() / 2]].concat())).collect::<Option<_>>()?,
        // S∘R は、R で行ってから S で行く
        SetE::Compose(s, r) => {
            let (s, r) = (go(s)?, go(r)?);
            let half = |p: &Vec<f64>| (p.len() % 2 == 0).then_some(p.len() / 2);
            let mut all = Vec::new();
            for p in &r {
                let k = half(p)?;
                for q in &s {
                    let j = half(q)?;
                    if p[k..] == q[..j] {
                        all.push([&p[..k], &q[j..]].concat());
                    }
                }
            }
            all
        }
        SetE::Union(a, b) => [go(a)?, go(b)?].concat(),
        SetE::Inter(a, b) => {
            let b = go(b)?;
            go(a)?.into_iter().filter(|p| b.contains(p)).collect()
        }
        SetE::Diff(a, b) => {
            let b = go(b)?;
            go(a)?.into_iter().filter(|p| !b.contains(p)).collect()
        }
        SetE::SymDiff(a, b) => {
            let (a, b) = (go(a)?, go(b)?);
            let only = |x: &Points, y: &Points| x.iter().filter(|p| !y.contains(p)).cloned().collect::<Points>();
            [only(&a, &b), only(&b, &a)].concat()
        }
        _ => return None,
    };
    if out.len() > MOST || out.iter().flatten().any(|v| !v.is_finite() || crate::belongs::is_rounded(*v)) {
        return None;
    }
    // −0 と 0 は同じ数
    out.iter_mut().flatten().for_each(|v| *v += 0.0);
    out.sort_by(|a, b| a.iter().zip(b).map(|(x, y)| x.total_cmp(y)).find(|o| o.is_ne()).unwrap_or(a.len().cmp(&b.len())));
    out.dedup();
    Some(out)
}

/// 両方が有限個の点の集合なら、点を書き並べた集合の組。`every` でなければ、点の組の集合（成分が 2 つ以上）だけ
pub(super) fn both(a: &SetE, b: &SetE, every: bool, params: &Params) -> Option<(SetE, SetE)> {
    // 書き並べた集合どうしは、今までの正確な道が答える
    let written = |s: &SetE| matches!(super::sets::open(s), SetE::Finite(_) | SetE::Empty);
    if written(a) && written(b) {
        return None;
    }
    let (p, q) = (points(a, params, 0)?, points(b, params, 0)?);
    let sizes: Vec<usize> = p.iter().chain(&q).map(Vec::len).collect();
    if sizes.iter().any(|n| *n != sizes[0]) || !every && sizes.first().is_none_or(|n| *n < 2) {
        return None;
    }
    let set = |p: Points| {
        let item = |v: Vec<f64>| if let [x] = v.as_slice() { Expr::Num(*x) } else { Expr::Tuple(v.into_iter().map(Expr::Num).collect()) };
        if p.is_empty() { SetE::Empty } else { SetE::Finite(p.into_iter().map(item).collect()) }
    };
    Some((set(p), set(q)))
}
