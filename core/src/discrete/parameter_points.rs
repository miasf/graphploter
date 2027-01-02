//! 曲線・曲面の点の等式 $\sum_{i,j}P_{ij}B_i(u)B_j(v)=(u,v,3uv)$: 媒介変数 t・u・v だけの、点どうしの等式の反例。
//!
//! 成り立つ側は、文字のまま比べる道（`views/forms.rs`）が答える。ここは、媒介変数に数を入れて、はっきり違う成分が 1 つでもあるときだけ
//! 「偽」と反例を言う（前は「表示中の座標のどれかを使ってください」の誤り）。違いが見つからなければ、今までの道へ

use crate::eval::Program;
use crate::parser::{Expr, Rel};
use crate::scene::Scene;
use crate::views::{Row, Shaped};
use num_complex::Complex64 as C;

const LETTERS: [&str; 3] = ["t", "u", "v"];
/// 入れる数（0・1 の端では、違う曲線でも値がそろうことが多い）
const TRIED: [[f64; 3]; 4] = [[0.5, 0.25, 0.75], [0.3, 0.6, 0.4], [0.8, 0.9, 0.2], [0.1, 0.35, 0.65]];

pub(crate) fn row(row: &Row) -> Result<Shaped, String> {
    let s = row.source;
    if !s.contains('=') || !s.contains(',') || !s.contains(['t', 'u', 'v']) || s.contains(|c| "⇔⇒∧∨¬∈⦃∣≠<>≤≥;⟦'∼".contains(c)) {
        return Ok(Shaped::No);
    }
    let Ok(chains) = crate::parser::parse_system_with(s, &crate::expand::names()) else { return Ok(Shaped::No) };
    let [chain] = chains.as_slice() else { return Ok(Shaped::No) };
    let ([left, right], [Rel::Eq]) = (chain.exprs.as_slice(), chain.rels.as_slice()) else { return Ok(Shaped::No) };
    // 決める行 γ(t)=(…)・(u,v)=(…) は、主張でない
    let naming = |e: &Expr| matches!(e, Expr::Var(_) | Expr::Index { .. } | Expr::Apply { .. }) || matches!(e, Expr::Tuple(v) if v.iter().all(|x| matches!(x, Expr::Var(_))));
    if naming(left) {
        return Ok(Shaped::No);
    }
    // ∫_0^1 x^t dx = … は数の等式で、点の等式ではない（計算して確かめると、積分・極限を 1 回よけいに計算する）
    if [left, right].iter().any(|e| crate::views::matrix_rows::single(e, &mut Vec::new(), row.params)) {
        return Ok(Shaped::No);
    }
    let sides = || -> Option<[Vec<Expr>; 2]> { Some([row.expanded(left).ok()?, row.expanded(right).ok()?]) };
    let Some([a, b]) = crate::expand::isolated(sides) else { return Ok(Shaped::No) };
    let mut free = Vec::new();
    a.iter().chain(&b).for_each(|e| e.collect_vars(&mut free));
    free.retain(|n| !row.params.contains_key(n));
    if a.len() != b.len() || a.len() < 2 || free.is_empty() || free.iter().any(|n| !LETTERS.contains(&n.as_str())) {
        return Ok(Shaped::No);
    }
    let compiled = |v: &[Expr]| v.iter().map(|e| Program::compile_with(e, &LETTERS, row.params).ok()).collect::<Option<Vec<_>>>();
    let (Some(p), Some(q)) = (compiled(&a), compiled(&b)) else { return Ok(Shaped::No) };
    for at in TRIED {
        let value = |p: &Program| {
            let mut out = [C::default()];
            p.eval_batch(&[&at[..1], &at[1..2], &at[2..]], &mut out);
            out[0]
        };
        for (k, (p, q)) in p.iter().zip(&q).enumerate() {
            let (l, r) = (value(p), value(q));
            if l.is_finite() && r.is_finite() && (l - r).norm() > 1e-6 * (1.0 + l.norm().max(r.norm())) {
                let point: Vec<String> = LETTERS.iter().zip(at).filter(|(n, _)| free.iter().any(|f| f == *n)).map(|(n, v)| format!("{n} = {v}")).collect();
                let text = |c: C| crate::equation::format_number((c.re * 1e6).round() / 1e6);
                crate::views::note_sliders(s, row.params);
                return Ok(Shaped::Scene(Scene::new(format!("成り立たない（偽）。反例: {} のとき、第 {} 成分は 左辺 {}・右辺 {}", point.join(", "), k + 1, text(l), text(r)))));
            }
        }
    }
    Ok(Shaped::No)
}
