//! ベクトルの等式を、成分ごとに確かめる（$\nabla f=(2xy,\,x^2,\,0)$・$\operatorname{rot}(\operatorname{grad}f)=0$）。
//!
//! 成分の等式がどれも恒等式なら「成り立つ（真）」、どの点でも等しくない成分があれば「成り立たない（偽）」。
//! どちらでもなければ、成り立つ点の図（$\nabla f=(1,1)$ は連立方程式）で、いつも等しい数だけの成分（$0=0$）は除いて渡す。
//! 真・偽は、式のまま決められたときだけ言う（[`crate::exact::vanish`]）。

use super::{identity, uses_coordinates};
use crate::equation::Space;
use crate::eval::Params;
use crate::exact::vanish::{self, Zero};
use crate::parser::{Chain, Expr, Rel};

/// 成分 1 つの等式の答え
enum Part {
    /// 恒等式。`true` なら、スライダーの今の値のときだけ示した
    Same(bool),
    /// 数値では等しいが、式のままでは示せない
    Close,
    /// どの点でも、左 − 右 がこの 0 でない数
    Apart(f64),
    /// 点によって変わる（座標を使う）
    Varies,
    /// 決められない（決めていない名前など）
    Unknown,
}

/// 1 行がベクトルの等式 1 つか（成分に分ける前）。`field` は ∇・∇·・∇×・Δ のある行で、その行はスカラーの等式も確かめる
pub(crate) fn is_equation(chains: &[Chain], field: bool) -> bool {
    matches!(chains, [c] if !c.rels.is_empty() && c.rels.iter().all(|r| *r == Rel::Eq) && (field || c.exprs.iter().any(|e| matches!(e, Expr::Tuple(_)))))
}

fn part(l: &Expr, r: &Expr, params: &Params, space: &Space) -> Part {
    let moving = uses_coordinates(l, params, space) || uses_coordinates(r, params, space);
    let close = match identity(l, r, params, space) {
        Some(same) => same,
        None => return if moving { Part::Varies } else { Part::Unknown },
    };
    let exact = vanish::expr_with(&crate::diff::sub(l.clone(), r.clone()), params, &[]);
    let Ok((t, a)) = exact else { return if close { Part::Close } else { Part::Varies } };
    let t = vanish::simple(&t, &a);
    if close {
        return match vanish::decide(&t, &a, &[], params) {
            Zero::Always(now) => Part::Same(now),
            _ => Part::Close,
        };
    }
    if t.is_number() {
        return match vanish::decide(&t, &a, &[], params) {
            Zero::Never(_, d) => Part::Apart(d),
            _ => Part::Unknown,
        };
    }
    if moving { Part::Varies } else { Part::Unknown }
}

/// 成分ごとの等式（分けた後）を確かめる。真偽が決まれば Err(その文)、図にするなら Ok(残りの成分)
pub(crate) fn settle(chains: Vec<Chain>, params: &Params, space: &Space) -> Result<Vec<Chain>, String> {
    // 座標を使わない等式は、主張の行の道
    if !chains.iter().any(|c| c.exprs.iter().any(|e| uses_coordinates(e, params, space))) {
        return Ok(chains);
    }
    // 真偽はスライダーで変わるので、使った名前を数える
    chains.iter().for_each(|c| crate::expand::note_names(&c.exprs));
    let answers: Vec<Vec<Part>> = chains.iter().map(|c| c.exprs.windows(2).map(|w| part(&w[0], &w[1], params, space)).collect()).collect();
    // 1/r のように、値の無い点がありうる式
    let everywhere = chains.iter().flat_map(|c| &c.exprs).all(super::defined_everywhere);
    let point = if everywhere { "どの点でも" } else { "両辺の値がある、どの点でも" };
    let all = || answers.iter().flatten();
    for (k, a) in answers.iter().enumerate() {
        if let Some(d) = a.iter().find_map(|p| if let Part::Apart(d) = p { Some(*d) } else { None }) {
            let of = if chains.len() > 1 { format!("第 {} 成分の差", k + 1) } else { "差".into() };
            return Err(format!("成り立たない（偽）。{point}、{of}（左 − 右）が {}", crate::critical::num_text(d)));
        }
    }
    if all().all(|p| matches!(p, Part::Same(_))) {
        let now = all().any(|p| matches!(p, Part::Same(true)));
        return Err(format!("成り立つ（真）。{}{point}、{}", if now { "スライダーの今の値で、" } else { "" }, if chains.len() > 1 { "成分が全部等しい" } else { "両辺が等しい" }));
    }
    if all().all(|p| matches!(p, Part::Same(_) | Part::Close)) {
        return Err("真か偽か、数値では決められません（左右の差は 10⁻⁹ より小さい。等しいかは確かめていません）".into());
    }
    let rest = |c: &Chain, a: &[Part]| !a.iter().all(|p| matches!(p, Part::Same(_))) || c.exprs.iter().any(|e| uses_coordinates(e, params, space));
    Ok(chains.into_iter().zip(&answers).filter(|(c, a)| rest(c, a)).map(|(c, _)| c).collect())
}
