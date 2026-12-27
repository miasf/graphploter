//! 点の並び $D$ の共分散行列の固有値の行 $\operatorname{eig}(\operatorname{Cov}(D))$（主成分）: 固有値と固有ベクトルは行列の固有値の行と同じ答えで、その上に
//! 点・平均・主成分の向き（長さは固有値の平方根）と、1σ・2σ の楕円 $(p-m)^{\mathsf T}C^{-1}(p-m)=1,4$ を重ねる。
//!
//! 共分散は点の個数 $n$ で割ったもの（[`super::principal`]）。成分が 3 つなら、平面の楕円は描かずに向きだけ。向きから見た図は ⚙「見せ方」

use fieldnum::principal::Spread;

use super::random::{short, vector_rings};
use super::{Row, Shaped};
use crate::expand::{current_defs, Expander};
use crate::scene::{Layer, Role, Scene, P3};

/// `@eig ( {Cov} (D))` の D の文
fn inside(source: &str) -> Option<&str> {
    fn open<'a>(t: &'a str, heads: &[&str]) -> Option<&'a str> {
        let t = t.trim();
        let rest = heads.iter().find_map(|h| t.strip_prefix(h))?.trim_start();
        let chars: Vec<char> = rest.chars().collect();
        // 括弧が、行の終わりまでの 1 組であること
        (chars.first() == Some(&'(') && super::matching(&chars, 0) == Some(chars.len() - 1)).then(|| &rest[1..rest.len() - 1])
    }
    open(open(source, &["@eig"])?, &["{Cov}", "{cov}", "@cov"])
}

pub fn row(row: &Row) -> Result<Shaped, String> {
    let Some(data) = row.source.starts_with("@eig").then(|| inside(row.source)).flatten() else { return Ok(Shaped::No) };
    let defs = current_defs();
    if defs.get("Cov").is_some() {
        return Ok(Shaped::No);
    }
    let text = format!("@eig( @cov({data}))");
    let Ok(e) = crate::parser::parse_with(data, &crate::expand::names()) else { return Ok(Shaped::Rewrite(text)) };
    let mut x = Expander::new(&defs, row.params);
    let Some(all) = super::principal::points_of(&mut x, &e)? else { return Ok(Shaped::Rewrite(text)) };
    let d = all.first().map_or(0, Vec::len);
    let mut s = Scene::new("主成分");
    if !row.draw || !(2..=3).contains(&d) {
        return Ok(Shaped::Rewrite(text));
    }
    let Some(own) = Spread::of(&all) else { return Ok(Shaped::Rewrite(text)) };
    let points: Vec<P3> = all.iter().map(|p| row.place(p)).collect();
    s.point(Layer::new(Role::Main, &points).named("点"));
    s.point(Layer::new(Role::Result, &[row.place(&own.mean)]).named("平均"));
    for (k, (axis, var)) in own.axes.iter().zip(&own.variances).enumerate() {
        let size = var.sqrt();
        let end: Vec<f64> = own.mean.iter().zip(axis).map(|(m, a)| m + size * a).collect();
        s.line(Layer::new(Role::Result, &[row.place(&own.mean), row.place(&end)]).named(&format!("主成分 {}", k + 1)));
        s.note(format!("主成分 {}: 分散（固有値）{}、長さ √{} = {}", k + 1, short(*var), short(*var), short(size)));
    }
    s.note(format!("平均 ({})。線は平均から主成分の向きに、固有値の平方根の長さ", own.mean.iter().map(|v| short(*v)).collect::<Vec<_>>().join(", ")));
    if d == 2 {
        let n = all.len() as f64;
        let c = |i: usize, j: usize| all.iter().map(|p| (p[i] - own.mean[i]) * (p[j] - own.mean[j])).sum::<f64>() / n;
        vector_rings(row, &mut s, [own.mean[0], own.mean[1]], [c(0, 0), c(0, 1), c(1, 1)]);
        s.note("楕円は 1σ と 2σ（平均からの差 v の vᵀC⁻¹v が 1 と 4）");
    }
    Ok(Shaped::Recast(text, s))
}
