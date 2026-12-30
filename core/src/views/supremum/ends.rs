//! 文の判定で決まらなかった集合の上限・下限を、集合の形から決める（[`crate::relation::order`] が、点を並べて探す前に聞く）。
//!
//! - 番号で並べた $\{f(n)\mid n\in\mathbb N\}$: $n\to\infty$ の極限が ±∞ なら、有界でない。有限の極限なら、初めの項と極限の大きいほう
//!   （途中の項を全部は調べていないので、近似の注を付ける）
//! - $\sup S=\sup\overline S$ なので、$\mathbb Q\cap[0,\sqrt2)$・$\mathbb Z$ のように、線や面として描けない集合は、数直線の位相（`topology.rs`）が読んだ形の端

use super::search::Terms;
use crate::eval::Params;
use crate::parser::{Expr, SetE};
use crate::relation::judge::Tri;
use crate::relation::order::snap;

/// 決めた端
pub(crate) struct End {
    /// 有界でなければ ±∞
    pub at: f64,
    pub attained: Tri,
    /// 近似なら、その注
    pub note: Option<String>,
}

/// 先の番号の値の範囲も覆ったときの注の言葉（無ければ、上限は見つけた値以上としか言えない）
pub(crate) const SURE: &str = "その先の値の範囲";

/// 極限と比べる項の数
const FIRST: usize = 1 << 12;

/// 数直線の集合の、上の端（`up` でなければ下の端）。決められなければ None
pub(crate) fn end(set: &SetE, params: &Params, up: bool) -> Option<End> {
    crate::expand::isolated(|| numbered(set, params, up).or_else(|| shaped(set, up)))
}

/// 点を並べて探した端 `at` を、番号で並べた要素のどれかが超えているか（探す数の上限で止まった値を、答えにしないため）
pub(crate) fn beaten(set: &SetE, params: &Params, at: f64, up: bool) -> bool {
    crate::expand::isolated(|| Terms::of(set, params).is_some_and(|t| t.exceeds(at, if up { 1.0 } else { -1.0 }, params)))
}

fn numbered(set: &SetE, params: &Params, up: bool) -> Option<End> {
    let t = Terms::of(set, params)?;
    if t.filtered() {
        return None;
    }
    let side = if up { 1.0 } else { -1.0 };
    let mut top = f64::NEG_INFINITY;
    for e in t.tails() {
        let to = match crate::views::measure::limit_at_infinity(&e, t.name(), params)? {
            Err(s) => f64::from(s) * f64::INFINITY,
            Ok(e) => crate::views::setmath::number(&e)?.v,
        };
        top = top.max(side * to);
    }
    if top == f64::INFINITY {
        return Some(End { at: side * top, attained: Tri::Out, note: None });
    }
    let values = t.leading(FIRST);
    if values.iter().any(|v| !v.is_finite()) {
        return None;
    }
    let best = values.iter().map(|v| side * v).fold(f64::NEG_INFINITY, f64::max);
    let near = 1e-11 * (1.0 + top.abs().min(best.abs()));
    // 先の番号を実数の全部に広げた値の範囲が、見つけた端を越えなければ、確か
    let covered = t.tails().iter().all(|e| {
        let far = crate::line_set::LineSet { spans: vec![crate::line_set::Span::new(FIRST as f64, f64::INFINITY, false, true)], complete: true }.map(e, t.name(), params);
        far.complete && far.spans.iter().all(|s| side * if up { s.hi } else { s.lo } <= top.max(best) + near)
    });
    let rest = if covered { SURE } else { "番号 → ∞ の極限" };
    let note = |what: &str| Some(format!("{} ≤ {FIRST} の項と、{rest}から{}{what}", crate::expand::screen_name(t.name()), if covered { "決めた" } else { "見積もった近似の" }));
    if best > top + near {
        return Some(End { at: snap(side * best), attained: Tri::In, note: note("値") });
    }
    // 極限のすぐ近くの項が、極限と同じ値か、近づくだけかは、丸めた数では決めない
    let rounded = best >= top - near;
    Some(End { at: snap(side * top), attained: if rounded { Tri::Edge } else { Tri::Out }, note: note("値") })
}

fn shaped(set: &SetE, up: bool) -> Option<End> {
    let (at, inside) = crate::views::topology::end(set, up)?;
    Some(End { at, attained: if inside { Tri::In } else { Tri::Out }, note: None })
}

/// 番号の極限を取る式（ℕ なら 1 つ、ℤ なら n と −n）
pub(super) fn tails(e: &Expr, name: &str, both: bool) -> Vec<Expr> {
    let mut out = vec![e.clone()];
    if both {
        out.push(e.substitute(&|v| (v == name).then(|| Expr::Neg(Box::new(Expr::Var(name.into()))))));
    }
    out
}
