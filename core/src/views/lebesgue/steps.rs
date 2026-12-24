//! 分布関数で決めた測度 $\mu((a,b])=F(b)-F(a)$ を、なめらかな所の密度 $F'$ と、跳びの点の重みに直す（文書 28 の 2.7）

use super::super::exprs::{self, num};
use super::super::mass::{Kind, Meter, Part};
use super::super::sets::{Sets, UNKNOWN};
use super::exactly;
use crate::parser::{Expr, SetE};
use crate::views::darboux::shape::{shape, tiny};

/// 端がこれより遠ければ ∞ とみなす（`line_set::image::FAR`）
const FAR: f64 = crate::line_set::image::FAR;

/// 集合 `s` を含む区間の上の、測度の部分
pub(in crate::views::measure) fn of_cdf(meter: &mut Meter, ends: &[String; 2], size: &Expr, s: &SetE) -> Result<Vec<Part>, String> {
    let params = meter.x.params;
    let sets = Sets::new(params);
    let Some(hull) = sets.line(s).ok_or_else(|| sets.unknown(s))?.reach() else { return Ok(Vec::new()) };
    super::super::mass::check_cdf(&exprs::of_ends(size, ends, params))?;
    // F(x) − F(a) の形: 左の端を 1 点に止める
    let base = if hull.0.is_finite() { hull.0 - 1.0 } else if hull.1.is_finite() { hull.1 - 1.0 } else { 0.0 };
    let f = size.substitute(&|v: &str| if v == ends[0] { Some(num(base)) } else if v == ends[1] { Some(Expr::Var("x".into())) } else { None });
    let f = meter.x.scalar(&f)?;
    // 端の点の跳びも見えるように、少し外まで
    let (lo, hi) = ((hull.0 - 0.5).max(-FAR), (hull.1 + 0.5).min(FAR));
    let form = shape(&f, "x", params, lo, hi)?;
    if !form.complete() {
        return Err(format!("{UNKNOWN}（分布関数の跳びが、限りなくあります）"));
    }
    let mut out = Vec::new();
    for g in &form.gaps {
        let d = crate::diff::diff(&g.e, "x")?;
        if matches!(d, Expr::Num(v) if v == 0.0) {
            continue;
        }
        let end = |v: f64| if v.abs() >= FAR { num(v.signum() * f64::INFINITY) } else { exactly(v) };
        let on = SetE::Interval { lo: end(g.a), hi: end(g.b), lo_open: true, hi_open: true };
        out.push(Part { scale: num(1.0), kind: Kind::Density(d), dim: 1, on: Some(on) });
    }
    for n in &form.nodes {
        let (Some(a), Some(b)) = (n.before, n.after) else { continue };
        let jump = tiny(b - a, a.abs().max(b.abs()));
        if jump != 0.0 {
            out.push(Part { scale: exactly(jump), kind: Kind::Point(vec![exactly(n.x)]), dim: 1, on: None });
        }
    }
    Ok(out)
}
