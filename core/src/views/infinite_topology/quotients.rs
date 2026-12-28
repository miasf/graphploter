//! 写像の値で決めた関係 $x\sim y\iff q(x)=q(y)$ の行のうち、$X$ の元か $q$ の値が足りないもの（`textbook/kernels.rs` が作る文 `@kernel(X;q;足りないもの)`）

use crate::scene::Scene;
use crate::textbook::KERNEL;
use crate::views::{Row, Shaped};

pub(super) fn row(row: &Row) -> Result<Shaped, String> {
    let Some(inner) = row.source.strip_prefix(KERNEL).and_then(|t| t.strip_suffix(')')) else { return Ok(Shaped::No) };
    let mut parts = inner.splitn(3, ';');
    let (x, q, lack) = (parts.next().unwrap_or_default(), parts.next().unwrap_or_default(), parts.next().unwrap_or_default());
    if x.is_empty() {
        let mut s = Scene::new(format!("同値関係 ∼ の定義（{q} の値が同じ 2 点を同じと見る）"));
        s.note(format!("どんな写像 {q} でも、反射・対称・推移が成り立ちます（= が成り立つので）。類は {q} のファイバー {q}⁻¹(y)"));
        s.note(format!("商は {q} の像と同じ集まりです。類を並べるには、{q}(x)=… の行と、集合の行が要ります"));
        crate::expand::mark_def_line("∼", Some(s.kind.clone()));
        return Ok(Shaped::Scene(s));
    }
    let mut s = Scene::new(format!("商 {x}/∼（{q} の像 {q}({x}) と同じ集まり）"));
    s.note(format!("[x] ↦ {q}(x) は、類から像への 1 対 1 の対応です。どんな写像でも成り立ちます"));
    s.note(format!("類の一覧と数は、まだ決まりません。足りないのは: {lack}"));
    Ok(Shaped::Scene(s))
}
