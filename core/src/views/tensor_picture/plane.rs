//! スライダー 2 つの平面で、数の等式・不等式の行が成り立つ所を描く（⚙ `plane=true`）。
//!
//! $\det(uA+vB)=0$ に限らず、スライダーを 2 つ以上使う数の等式・不等式なら同じ道（$b^2-4c=0$・$\operatorname{tr}M>1$）。
//! 今の値の点はつかめて、スライダーに書き戻す。同次の多項式は、原点を通る直線に誤差なしで分けて描く。ほかは、2 つの文字を
//! 横と縦の座標に置き換えた式を、今までの陰関数・不等式の道に渡す。

use super::mixing::sliders;
use super::zeros::{self, Zeros};
use crate::equation::{coord_index, format_number};
use crate::exact::num::{rat_of_literal, Rat};
use crate::parser::{BinOp, Expr, Rel};
use crate::scene::{InputPoint, Knob, Label, Layer, Role, Scene, Write, BREAK, P3};
use crate::views::{Row, Shaped};

/// ⚙ の鍵: 平面を描くか、横・縦にするスライダー
pub(super) const SHOWN: &str = "plane";
pub(super) const KEYS: [&str; 2] = ["planeX", "planeY"];

/// 描けない理由を添えて、今までの道（真偽の行）へ
fn declined(why: &str) -> Result<Shaped, String> {
    crate::expand::add_note(&format!("スライダーの平面は描けません: {why}"));
    Ok(Shaped::No)
}

fn sign(r: &Rel) -> &'static str {
    match r {
        Rel::Eq => "=",
        Rel::Lt => "<",
        Rel::Le => "≤",
        Rel::Gt => ">",
        Rel::Ge => "≥",
    }
}

fn holds(r: &Rel, gap: std::cmp::Ordering) -> bool {
    match r {
        Rel::Eq => gap.is_eq(),
        Rel::Lt => gap.is_lt(),
        Rel::Le => gap.is_le(),
        Rel::Gt => gap.is_gt(),
        Rel::Ge => gap.is_ge(),
    }
}

pub(super) fn row(row: &Row) -> Result<Shaped, String> {
    let Ok(chains) = crate::parser::parse_system_with(row.source, &crate::expand::names()) else { return Ok(Shaped::No) };
    let ([chain], true) = (chains.as_slice(), chains.first().is_some_and(|c| c.rels.len() == 1)) else {
        return declined("等号か不等号が 1 つだけの行にしてください");
    };
    let rel = &chain.rels[0];
    let (mut sides, mut values) = (Vec::new(), Vec::new());
    for e in &chain.exprs {
        // 行列式の無い行列など、式そのものの誤りは、今までの道が理由を言う
        let Ok(v) = row.expanded(e) else { return Ok(Shaped::No) };
        let [v] = v.as_slice() else { return declined("両辺が数の式ではありません") };
        if matches!(v, Expr::Matrix { .. } | Expr::List(..)) {
            return declined("両辺が数の式ではありません");
        }
        sides.push(v.clone());
    }
    let gap = Expr::Bin(BinOp::Sub, Box::new(sides[0].clone()), Box::new(sides[1].clone()));
    let mut vars = Vec::new();
    gap.collect_vars(&mut vars);
    if vars.iter().any(|v| coord_index(v).is_some() && !row.params.contains_key(v)) {
        return declined("座標 x, y, z の入った式です");
    }
    if vars.iter().any(|v| !row.params.contains_key(v)) {
        return Ok(Shaped::No);
    }
    let names = sliders(row.source, std::slice::from_ref(&gap), row.params, KEYS.map(|k| row.settings.text(k)));
    if names.len() < 2 {
        return declined("スライダーを 2 つ以上使う式にしてください");
    }
    crate::expand::note_params(&names);
    let pair: Vec<String> = names[..2].to_vec();
    let shown: Vec<String> = pair.iter().map(|n| crate::expand::screen_name(n)).collect();
    let now = [row.params[&pair[0]].re, row.params[&pair[1]].re];
    for e in &sides {
        let v = row.compile(e, &[])?;
        let mut o = [num_complex::Complex64::new(0.0, 0.0)];
        v.eval_batch(&[], &mut o);
        values.push(crate::eval::as_real(o[0]));
    }

    let mut out = Scene::new(format!("スライダーの平面 ({}, {})", shown[0], shown[1]));
    let p = zeros::polynomial(&gap, &pair, row.params);
    let found = p.as_ref().and_then(|p| zeros::zeros(p, &pair));
    let gap_name = if sides[1] == Expr::Num(0.0) { "左辺" } else { "左辺 − 右辺" };
    out.note(match (&p, &found) {
        (Some(p), Some(z)) => format!("{gap_name} {}。{}", zeros::equated(p, &pair), zeros::told(z, gap_name, &pair)),
        (Some(p), None) => format!("{gap_name} {}", zeros::equated(p, &pair)),
        _ => format!("{gap_name}は {}, {} の多項式ではないので、図は数値で探した所です", shown[0], shown[1]),
    });
    // 今の点の真偽: 有理数で決まるときだけ言い切る
    let exact = p.as_ref().and_then(|p| Some(zeros::at(p, &[rat_of_literal(now[0])?, rat_of_literal(now[1])?])));
    let (left, right) = (format_number(values[0]), format_number(values[1]));
    let point = format!("今の点 ({}, {}) では、左辺 {left}、右辺 {right}", format_number(now[0]), format_number(now[1]));
    out.note(match &exact {
        Some(g) => format!("{point} で、{}", if holds(rel, g.cmp(&Rat::ZERO)) { "成り立ちます" } else { "成り立ちません" }),
        None => format!("{point}（近似）"),
    });
    out.knobs = pair.iter().zip(KEYS).zip(now).map(|((n, key), value)| Knob { key, name: crate::expand::screen_name(n), value, slider: Some(n.clone()) }).collect();
    let at: P3 = row.place(&now);
    out.point(Layer::new(Role::Result, &[at]).named(&format!("今の ({}, {})", shown[0], shown[1])));
    out.labels.push(Label { at, text: format!("({}, {})", shown[0], shown[1]), role: Role::Main });
    out.handles.push(InputPoint { at, write: [Write::Param(pair[0].clone()), Write::Param(pair[1].clone()), Write::None], within: None });

    // 同次の等式は、直線そのものを描く
    if let (Rel::Eq, Some(z)) = (rel, &found) {
        let [x0, x1, y0, y1, ..] = row.view;
        let far = 40.0 * [x0, x1, y0, y1].iter().fold(1.0f64, |m, v| m.max(v.abs()));
        match z {
            Zeros::Lines(lines) => {
                let points: Vec<P3> = lines.iter().flat_map(|l| [row.place(&[-far * l.dir[0], -far * l.dir[1]]), row.place(&[far * l.dir[0], far * l.dir[1]]), BREAK]).collect();
                out.line(Layer::new(Role::Main, &points).named("成り立つ所"));
                return Ok(Shaped::Scene(out));
            }
            Zeros::Origin => {
                out.point(Layer::new(Role::Main, &[row.place(&[0.0; 3])]).named("成り立つ所"));
                return Ok(Shaped::Scene(out));
            }
            Zeros::All => {
                let c = [[-far, -far], [far, -far], [far, far], [-far, far]].map(|p| row.place(&p));
                out.fill(Layer::new(Role::Aux, &[c[0], c[1], c[2], c[0], c[2], c[3]]).named("成り立つ所"));
                return Ok(Shaped::Scene(out));
            }
            Zeros::Never => return Ok(Shaped::Scene(out)),
            Zeros::Curve => {}
        }
    }
    let moved = |e: &Expr| {
        e.substitute(&|v: &str| match pair.iter().position(|n| n == v) {
            Some(k) => Some(Expr::Var(["x", "y"][k].into())),
            None => None,
        })
    };
    // 行に x・y というスライダーがあると、座標と紛れる
    if names[2..].iter().any(|n| coord_index(n).is_some()) {
        return declined("横・縦にしない方に、座標と同じ名前のスライダーがあります");
    }
    let text = |e: &Expr| crate::views::measure::engine_text(&moved(e));
    match (text(&sides[0]), text(&sides[1])) {
        (Some(l), Some(r)) => Ok(Shaped::Recast(format!("{l}{}{r}", sign(rel)), out)),
        _ => declined("式を座標の式に直せませんでした"),
    }
}
