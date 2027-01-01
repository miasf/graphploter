//! 床・天井の等式 $\lceil x\rceil=-\lfloor-x\rfloor$・$\lfloor x\rfloor+\lfloor x+\frac12\rfloor=\lfloor2x\rfloor$ が、どの $x$ でも成り立つなら、そう注に書く。
//! 描くのは今までの道（平面の全部の塗り）。成り立たない $x$ があれば、何も書かない（図が、成り立つ所を表す）

use super::{Row, Shaped};

pub fn row(row: &Row) -> Result<Shaped, String> {
    let s = row.source;
    if !s.contains("floor(") && !s.contains("ceil(") || s.matches('=').count() != 1 || s.contains(['<', '>', '@', '{', '⦃', '⟦', ',', ';', '∈', '_', '∣', '!', '\'']) {
        return Ok(Shaped::No);
    }
    let Some(scan) = crate::generic::Scan::new(s) else { return Ok(Shaped::No) };
    let names = scan.names();
    // 変数は座標の x だけ。ほかはスライダー
    if !names.iter().any(|v| v == "x") || !names.iter().all(|v| v == "x" || row.params.contains_key(v)) || row.params.contains_key("x") {
        return Ok(Shaped::No);
    }
    if crate::expand::isolated(|| crate::judge::floors_everywhere(&format!("@forall(x∈ℝ) ({s})"), row.params)) {
        crate::expand::add_note("どの x でも成り立つ（真。恒等式）");
    }
    Ok(Shaped::No)
}
