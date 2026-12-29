//! テンソルの行の答えと絵。答えは [`crate::tensors`] が決めたもの（[`crate::tensors::shown`]）で、ここは描くことだけをする。
//!
//! 図は、成分の数が少ない、軸 3 本までのテンソルの格子の点（番号は整数なので、線でつながない）を、値の色で。
//! 3D 表示では $(i,j,k)$ の所に、2D 表示では、行列の見え方（行は上から下、列は左から右）の断面を、最後の番号の順に左から並べる

use super::{Row, Shaped};
use crate::eval::Params;
use crate::exact::term::Term;
use crate::exact::{Outcome, Report};
use crate::scene::{Label, Layer, Palette, Role, Scene, P3};
use crate::tensors::{number, places, Tensor};

/// 点を描く成分の数・字を添える成分の数（図だけの限り。計算には限りが無い）
const DOTS: usize = 1000;
const TEXTS: usize = 64;

pub(super) fn row(row: &Row) -> Result<Shaped, String> {
    let Some(s) = crate::tensors::shown(row.source) else { return Ok(Shaped::No) };
    crate::exterior::mark(&s.uses);
    if let Some(n) = &s.name {
        // 種類の文は「T の定義。…」なので、描いたものの説明は重ねない
        crate::expand::mark_def_line(n, Some(s.kind.clone()));
    }
    crate::expand::set_kind(s.kind.clone());
    let mut out = Scene::new(s.kind.clone());
    s.notes.iter().for_each(|n| out.note(n.clone()));
    if let Some(t) = s.tensor.as_ref().filter(|_| row.draw) {
        lattice(row, t, &mut out);
    }
    Ok(Shaped::Scene(out))
}

/// 成分の格子
fn lattice(row: &Row, t: &Tensor, out: &mut Scene) {
    let shape = t.shape();
    if shape.len() != 3 || t.count() > crate::exact::num::Int::from(DOTS) {
        return;
    }
    let (rows, cols) = (shape[0] as f64, shape[1] as f64);
    let (mut at, mut values): (Vec<P3>, Vec<f32>) = (Vec::new(), Vec::new());
    let mut open: Vec<P3> = Vec::new();
    for p in places(shape) {
        let (i, j, k) = (p[0] as f64, p[1] as f64, p[2] as f64);
        let spot = if row.flat { [j + (k - 1.0) * (cols + 1.0), rows + 1.0 - i, 0.0] } else { row.place(&[i, j, k]) };
        let cell = t.at(&p);
        let value = cell.as_ref().ok().and_then(|x| now(x, row.params));
        match value {
            Some(v) => {
                at.push(spot);
                values.push(v as f32);
            }
            // 未定の成分・実数でない成分は、値の色を付けない
            None => open.push(spot),
        }
        if t.count() <= crate::exact::num::Int::from(TEXTS) {
            let text = cell.map_or("未定".into(), |x| number(&crate::exact::vanish::at_sliders(&x, row.params).unwrap_or(x)));
            out.labels.push(Label { at: spot, text, role: Role::Aux });
        }
    }
    if !at.is_empty() {
        let mut dots = Layer::new(Role::Main, &at);
        let top = values.iter().fold(0f32, |m, v| m.max(v.abs())).max(1e-6) as f64;
        dots.values = values;
        dots.range = Some((-top, top));
        dots.palette = Palette::Diverging;
        out.points.push(dots);
    }
    if !open.is_empty() {
        out.points.push(Layer::new(Role::Open, &open));
    }
    out.note(if row.flat { "図は断面を並べたもの: 左から最後の番号 1, 2, … の断面で、行は上から下、列は左から右" } else { "図の点 (i, j, k) の色が、その番号の成分" });
}

/// スライダーの今の値での、実数の値
fn now(x: &Term, params: &Params) -> Option<f64> {
    let x = crate::exact::vanish::at_sliders(x, params)?;
    if !x.is_number() {
        return None;
    }
    crate::equation::eval_constant_with(&crate::exact::latex::to_engine(&x), params).ok().map(|v| v.0).filter(|v| v.is_finite())
}

/// 右下の式
pub(crate) fn report(source: &str, params: &Params) -> Option<Report> {
    let s = crate::tensors::shown(source)?;
    let Some(latex) = crate::tensors::latex(&s, params) else { return Some(Report::new(Outcome::NotFound("答えは式の下に書きました".into()))) };
    let mut rep = Report::new(Outcome::Found(Term::Sym(latex.clone())));
    rep.input_latex = latex.clone();
    rep.latex = latex;
    rep.rules = vec!["成分の定義"];
    Some(rep)
}
