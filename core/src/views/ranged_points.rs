//! 範囲を後ろに書いた曲線・曲面 $\sum_iP_iB_i^3(t)\ (0\le t\le1)$・$\gamma(t)\ (0\le t\le\pi)$。
//!
//! 組 $(\cos t,\sin t)\ (0\le t\le1)$ は、画面が集合の形に直して渡す。値が点になる和・関数は、式を開くまで点と分からないので、ここで見る。
//! 前は「表示中の座標のどれかを使ってください」の誤りだった行だけ（後ろの条件が、媒介変数の両端の数だけのとき）

use super::{Row, Shaped};
use crate::generic::body::Scan;
use crate::parser::{Expr, Rel, Tok};

pub(super) fn row(row: &Row) -> Result<Shaped, String> {
    let s = row.source;
    if !s.contains(',') || !["<=t<", "<=u<", "<=v<", "<t<", "<u<", "<v<"].iter().any(|w| s.contains(w)) || s.contains(|c| "=∈⦃∣⇒⇔∧∨¬".contains(c)) && has_equal(s) {
        return Ok(Shaped::No);
    }
    let Some(scan) = Scan::new(s) else { return Ok(Shaped::No) };
    let Some(comma) = scan.find_outside(|t| *t == Tok::Comma) else { return Ok(Shaped::No) };
    let main = scan.until(comma).trim().to_string();
    let Ok(chains) = crate::parser::parse_system_with(scan.from(comma + 1).trim(), &crate::expand::names()) else { return Ok(Shaped::No) };
    let mut ranges: Vec<(String, f64, f64)> = Vec::new();
    for c in &chains {
        let ([a, Expr::Var(v), b], [Rel::Le | Rel::Lt, Rel::Le | Rel::Lt]) = (c.exprs.as_slice(), c.rels.as_slice()) else { return Ok(Shaped::No) };
        let end = |e: &Expr| -> Option<f64> {
            let [e] = <[Expr; 1]>::try_from(row.expanded(e).ok()?).ok()?;
            let mut out = [num_complex::Complex64::default()];
            row.compile(&e, &[]).ok()?.eval_batch(&[], &mut out);
            Some(crate::eval::as_real(out[0])).filter(|v| v.is_finite())
        };
        let (Some(a), Some(b)) = (end(a), end(b)) else { return Ok(Shaped::No) };
        if !matches!(v.as_str(), "t" | "u" | "v") || a >= b || ranges.iter().any(|r| r.0 == *v) {
            return Ok(Shaped::No);
        }
        ranges.push((v.clone(), a, b));
    }
    // 値が平面か空間の点で、使う媒介変数の範囲が全部書いてあるときだけ
    let Ok(point) = crate::expand::isolated(|| row.exprs(&main)) else { return Ok(Shaped::No) };
    let mut used = Vec::new();
    point.iter().for_each(|e| e.collect_vars(&mut used));
    let moving: Vec<&String> = used.iter().filter(|n| !row.params.contains_key(*n)).collect();
    if !(2..=3).contains(&point.len()) || moving.is_empty() || !moving.iter().all(|n| ranges.iter().any(|r| r.0 == **n)) {
        return Ok(Shaped::No);
    }
    ranges.iter().for_each(|(n, a, b)| crate::expand::set_param_range(n, *a, *b));
    Ok(Shaped::Rewrite(main))
}

/// 不等号の一部でない `=` か、集合・論理の記号があるか
fn has_equal(s: &str) -> bool {
    s.contains(|c| "∈⦃∣⇒⇔∧∨¬".contains(c)) || s.replace("<=", "").replace(">=", "").contains('=')
}
