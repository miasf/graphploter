//! 数直線の集合の文（開集合・密・凸など）の絵（文書 31 の LF5）: 横軸の上に集合 S、文字の値の点、近さ $\lvert x-p\rvert<r$ の範囲。

use super::shape::{centre, split};
use super::{told, Look, Sample};
use crate::limit::number_text;
use crate::parser::{Expr, Formula, SetE};
use crate::scene::{Label, Layer, Role, Scene, BREAK, P3};

/// 帯の高さの半分（表示範囲の高さに対する割合）
const TALL: f64 = 0.05;

/// 式の中の $\lvert P\rvert$ の P の全部（$\lvert P\rvert<r$ なら r も）
fn gaps(f: &Formula, out: &mut Vec<(Expr, Option<Expr>)>) {
    match f {
        Formula::Chain(c) => {
            for (k, e) in c.exprs.iter().enumerate() {
                let Expr::Call(crate::functions::Func::Abs, v) = e else { continue };
                use crate::parser::Rel::{Ge, Gt, Le, Lt};
                let wide = match (c.rels.get(k), k.checked_sub(1).map(|j| c.rels[j])) {
                    (Some(Lt | Le), _) => Some(c.exprs[k + 1].clone()),
                    (_, Some(Gt | Ge)) => Some(c.exprs[k - 1].clone()),
                    _ => None,
                };
                out.push((v[0].clone(), wide));
            }
        }
        Formula::And(v) | Formula::Or(v) => v.iter().for_each(|f| gaps(f, out)),
        Formula::Implies(a, b) | Formula::Iff(a, b) => {
            gaps(a, out);
            gaps(b, out);
        }
        Formula::Not(a) => gaps(a, out),
        _ => {}
    }
}

/// 結論に出る所属（点の式, 集合, 入るほうか）
fn member(f: &Formula) -> Option<(Expr, SetE, bool)> {
    match f {
        Formula::In(e, s) => Some((e.clone(), s.clone(), true)),
        Formula::Not(a) => member(a).map(|(e, s, yes)| (e, s, !yes)),
        _ => None,
    }
}

fn plain(s: &SetE) -> bool {
    matches!(s, SetE::Numbers('ℝ' | 'R')) || matches!(s, SetE::Interval { lo, hi, .. } if lo.infinity_sign().is_some() || hi.infinity_sign().is_some())
}

/// 絵にする集合: 結論の所属か、量化の範囲
pub(super) fn target(sample: &Sample, goal_only: bool) -> Option<SetE> {
    let (_, goal) = split(&sample.raw);
    let one = |s: &SetE| crate::logic::arity(s, &crate::expand::set_def) == Ok(1);
    let own = member(&goal).map(|m| m.1).filter(one);
    if goal_only || own.is_some() {
        return own;
    }
    sample.steps.iter().rev().filter_map(|s| s.head.range.clone()).find(|r| one(r) && !plain(r))
}

pub(super) fn draw(look: &Look, sample: &Sample, set: &SetE) -> Result<Scene, String> {
    let row = look.row;
    let v = row.view;
    let mut s = Scene::default();
    let tall = TALL * (v[3] - v[2]);
    let base = 0f64.clamp(v[2], v[3]);
    let at = |x: f64, y: f64| row.place(&[x, base + y, 0.0]);
    let seen = |x: f64| (v[0]..=v[1]).contains(&x);
    let value = |name: &str| sample.steps.iter().find(|s| s.head.var == name).and_then(|s| super::number(row, s.value.as_ref()?));
    let (_, goal) = split(&sample.raw);
    let goal = member(&goal);
    let mut wide = Vec::new();
    gaps(&sample.raw, &mut wide);
    // 位置を表す文字: 近さの式に ± で出る・所属の点そのもの・集合を動く
    let places: Vec<&super::Sampled> = sample
        .steps
        .iter()
        .filter(|s| {
            let n = s.head.var.as_str();
            let gap = wide.iter().any(|(p, _)| centre(p, n).is_some());
            gap || goal.as_ref().is_some_and(|g| g.0 == Expr::Var(n.into())) || s.head.range.as_ref() == Some(set)
        })
        .collect();
    // 近さの範囲: 中心は、先に決まる文字
    for (p, r) in &wide {
        let Some(center) = places.iter().find(|s| centre(p, &s.head.var).is_some()) else { continue };
        let radius = r.as_ref().and_then(|r| look.placed_value(r, sample));
        let (Some(c), Some(r)) = (value(&center.head.var), radius) else { continue };
        let (a, b) = ((c - r).max(v[0]), (c + r).min(v[1]));
        if a >= b {
            continue;
        }
        let q = |x: f64, y: f64| at(x, y * tall);
        let name = crate::expand::screen_name(&center.head.var);
        s.fill(Layer::new(Role::Aux, &[q(a, -1.0), q(b, -1.0), q(b, 1.0), q(a, -1.0), q(b, 1.0), q(a, 1.0)]).tone(1).named(&format!("{name} から {} より近い所", number_text(r))));
        let ends: Vec<P3> = [c - r, c + r].into_iter().filter(|x| seen(*x)).flat_map(|x| [q(x, -1.0), q(x, 1.0), BREAK]).collect();
        if !ends.is_empty() {
            s.line(Layer::new(Role::Aux, &ends).tone(1));
        }
    }
    match crate::views::lines::on_line(row, set) {
        Some(shape) => {
            let lines: Vec<P3> = shape.spans.iter().flat_map(|(a, b)| [at(*a, 0.0), at(*b, 0.0), BREAK]).collect();
            if !lines.is_empty() {
                s.line(Layer::new(Role::Main, &lines).named("S"));
            }
            if !shape.points.is_empty() {
                let dots: Vec<P3> = shape.points.iter().map(|x| at(*x, 0.0)).collect();
                s.point(Layer::new(Role::Main, &dots).named(if lines.is_empty() { "S" } else { "" }));
            }
            for (role, open) in [(Role::Closed, false), (Role::Open, true)] {
                let ends: Vec<P3> = shape.ends.iter().filter(|e| e.1 == open).map(|e| at(e.0, 0.0)).collect();
                if !ends.is_empty() {
                    s.point(Layer::new(role, &ends));
                }
            }
        }
        None => s.note("集合の形は、線や点では描けません（値だけを見せています）"),
    }
    // 文字の点。札は、上と下に交互に離す
    let mut tags = 0;
    let mut tag = |s: &mut Scene, x: f64, text: String, role: Role| {
        let k = tags;
        tags += 1;
        if !seen(x) {
            return;
        }
        let y = (if k % 2 == 0 { 2.0 } else { -2.0 } + if k % 2 == 0 { f64::from(k) } else { -f64::from(k - 1) }) * tall;
        s.line(Layer::new(Role::Faint, &[at(x, 0.0), at(x, y)]));
        s.point(Layer::new(role, &[at(x, 0.0)]));
        s.labels.push(Label { at: at(x, y), text, role: Role::Aux });
    };
    let bad = sample.truth == Some(false);
    let end = goal.as_ref().map(|g| g.0.clone());
    for p in &places {
        let Some(x) = value(&p.head.var) else { continue };
        let last = end == Some(Expr::Var(p.head.var.clone()));
        let role = if last { if bad { Role::Warn } else { Role::Result } } else { Role::Closed };
        let text = format!("{} {}", crate::expand::screen_name(&p.head.var), p.value.as_ref().map_or(String::new(), told));
        tag(&mut s, x, text, role);
    }
    if let Some((e, _, yes)) = &goal {
        if let Some(x) = look.placed_value(e, sample) {
            let single = matches!(e, Expr::Var(_));
            if !single {
                tag(&mut s, x, number_text(x), if bad { Role::Warn } else { Role::Result });
            }
            // 結論が崩れる所か、成り立つ所か
            let inside = *yes != bad;
            let name = if let Expr::Var(n) = e { format!("{} = ", crate::expand::screen_name(n)) } else { "点 ".into() };
            if sample.truth.is_some() && sample.steps.iter().all(|s| s.value.is_some()) {
                s.note(format!("{name}{} は S に{}", number_text(x), if inside { "入ります" } else { "入りません" }));
            }
        }
    }
    sample.explain(&mut s);
    // ∃s ∈ S の s が無い文（ℤ は密でない）
    if let (Some(last), true) = (sample.steps.last(), bad) {
        if last.head.exists && last.value.is_none() && sample.steps.iter().rev().skip(1).all(|s| s.value.is_some()) {
            s.note(match s.fills.iter().find(|l| !l.name.is_empty()).map(|l| l.name.clone()) {
                Some(near) => format!("{near}に、S の点はありません"),
                None => format!("条件に合う {} は、S にありません", crate::expand::screen_name(&last.head.var)),
            });
        }
    }
    Ok(s)
}
