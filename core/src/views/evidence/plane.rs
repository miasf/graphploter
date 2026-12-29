//! 平面の点の文 $\forall v\in\mathbb R^2\,(P\Rightarrow Q)$・$\forall x\,\forall y\,(\cdots)$ の絵（文書 31 の LF5）: 前提の領域・結論の領域と、反例・証拠の点。
//!
//! 領域は、表示範囲を細かい三角形に分け、不等式の境目を三角形の中の 1 次の補間で切って塗る

use super::curves::{pairs, Pair, Sign};
use super::shape::split;
use super::{Look, Sample};
use crate::eval::Program;
use crate::limit::number_text;
use crate::parser::{Expr, Formula, Rel, SetE};
use crate::scene::{InputPoint, Knob, Label, Layer, Role, Scene, Write, BREAK, P3};

/// 1 辺を分ける数（動かしている間は半分）
const CELLS: usize = 96;

/// 所属を、不等式の並びに開く（内包・名前の集合・区間・直積・共通部分）
fn opened(f: &Formula, depth: u8) -> Option<Vec<Formula>> {
    if depth > 8 {
        return None;
    }
    let Formula::In(p, s) = f else {
        return match f {
            Formula::And(v) => v.iter().map(|f| opened(f, depth + 1)).collect::<Option<Vec<_>>>().map(|v| v.concat()),
            f => Some(vec![f.clone()]),
        };
    };
    match s {
        SetE::Named(n) => opened(&Formula::In(p.clone(), crate::expand::set_def(n)?), depth + 1),
        SetE::Numbers('ℝ' | 'R') => Some(Vec::new()),
        SetE::Inter(a, b) => Some([opened(&Formula::In(p.clone(), (**a).clone()), depth + 1)?, opened(&Formula::In(p.clone(), (**b).clone()), depth + 1)?].concat()),
        SetE::Product(parts) => {
            let Expr::Tuple(v) = p else { return None };
            (v.len() == parts.len()).then_some(())?;
            v.iter().zip(parts).map(|(e, s)| opened(&Formula::In(e.clone(), s.clone()), depth + 1)).collect::<Option<Vec<_>>>().map(|v| v.concat())
        }
        SetE::Interval { lo, hi, lo_open, hi_open } => {
            let mut out = Vec::new();
            let mut push = |a: &Expr, b: &Expr, open: bool| out.push(Formula::Chain(crate::parser::Chain { exprs: vec![a.clone(), b.clone()], rels: vec![if open { Rel::Lt } else { Rel::Le }], pos: vec![0; 2] }));
            if lo.infinity_sign().is_none() {
                push(lo, p, *lo_open);
            }
            if hi.infinity_sign().is_none() {
                push(p, hi, *hi_open);
            }
            Some(out)
        }
        SetE::Builder { point, cond } => {
            let (Expr::Tuple(names), Expr::Tuple(v)) = (point, p) else { return None };
            let at = |n: &str| names.iter().position(|e| *e == Expr::Var(n.into())).and_then(|k| v.get(k).cloned());
            (names.len() == v.len() && names.iter().all(|e| matches!(e, Expr::Var(_)))).then_some(())?;
            opened(&crate::logic::substitute(cond, &at), depth + 1)
        }
        _ => None,
    }
}

/// 不等式 $g\ge0$ の形にした関係（等式なら `None` の側で、境目の線だけ）
struct Side {
    g: Program,
    area: bool,
}

pub(super) fn draw(look: &Look, sample: &Sample, names: [String; 2]) -> Result<Scene, String> {
    let row = look.row;
    let v = row.view;
    let vars = [names[0].as_str(), names[1].as_str()];
    let (given, goal) = split(&sample.core);
    let wrong = || "不等式と等式だけの、平面の点の文で使えます".to_string();
    let single = |e: &Expr| -> Result<Expr, String> {
        match row.expanded(e)?.as_slice() {
            [e] => Ok(e.clone()),
            _ => Err(wrong()),
        }
    };
    let read = |f: &Formula| -> Result<Vec<Pair>, String> {
        let mut out = Vec::new();
        for f in opened(f, 0).ok_or_else(wrong)? {
            for p in pairs(&f).ok_or_else(wrong)? {
                out.push(Pair { l: single(&p.l)?, r: single(&p.r)?, sign: p.sign });
            }
        }
        Ok(out)
    };
    let mut before = Vec::new();
    for f in &given {
        before.extend(read(f)?);
    }
    let ranges: Vec<Formula> = sample.within.clone();
    for f in &ranges {
        before.extend(read(f)?);
    }
    let goal = read(&goal)?;
    let side = |p: &Pair| -> Result<Side, String> {
        let less = matches!(p.sign, Sign::Rel(Rel::Lt | Rel::Le));
        let (a, b) = if less { (&p.r, &p.l) } else { (&p.l, &p.r) };
        let g = Expr::Bin(crate::parser::BinOp::Sub, Box::new(a.clone()), Box::new(b.clone()));
        Ok(Side { g: row.compile(&g, &vars).map_err(|_| wrong())?, area: matches!(p.sign, Sign::Rel(r) if r != Rel::Eq) })
    };
    let mut s = Scene::default();
    let exists = sample.steps.last().is_some_and(|s| s.head.exists);
    for (list, tone, name) in [(&before, 3u8, "前提の成り立つ所"), (&goal, 1, if exists { "条件の成り立つ所" } else { "結論の成り立つ所" })] {
        let sides = list.iter().map(side).collect::<Result<Vec<_>, _>>()?;
        if !sides.is_empty() {
            region(look, &mut s, &sides, tone, name);
        }
    }
    // 点: 答えの側の値か、つかんで動かした所
    let found = sample.point(look, &names);
    let set = |k: &str| row.settings.text(k).and_then(|t| t.trim().parse::<f64>().ok()).filter(|v| v.is_finite());
    let moved = set("evat").zip(set("evaty")).map(|(a, b)| [a, b]);
    let holds = |p: &Pair, at: [f64; 2]| -> Option<bool> {
        let of = |e: &Expr| {
            let mut o = [0.0];
            row.compile(e, &vars).ok()?.eval_batch_real(&[&[at[0]], &[at[1]]], &mut o);
            o[0].is_finite().then_some(o[0])
        };
        Some(p.sign.holds(of(&p.l)?, of(&p.r)?))
    };
    // 値が無ければ、前提の成り立つ点から（図の真ん中に近い順）
    let first = || {
        let fits = |p: &[f64; 2]| (v[0]..=v[1]).contains(&p[0]) && (v[2]..=v[3]).contains(&p[1]) && before.iter().all(|c| holds(c, *p) == Some(true));
        if let Some(p) = [[0.5, 0.5], [0.0, 0.0], [1.0, 1.0], [1.0, 0.0], [0.0, 1.0], [2.0, 1.0]].into_iter().find(fits) {
            return p;
        }
        let middle = [0.5 * (v[0] + v[1]), 0.5 * (v[2] + v[3])];
        let mut grid: Vec<[f64; 2]> = (0..=20).flat_map(|i| (0..=20).map(move |j| (i, j))).map(|(i, j)| [v[0] + (v[1] - v[0]) * f64::from(i) / 20.0, v[2] + (v[3] - v[2]) * f64::from(j) / 20.0]).collect();
        let far = |p: &[f64; 2]| (p[0] - middle[0]).hypot(p[1] - middle[1]);
        grid.sort_by(|a, b| far(a).total_cmp(&far(b)));
        grid.into_iter().find(|p| before.iter().all(|c| holds(c, *p) == Some(true))).unwrap_or(middle)
    };
    let at = moved.or(found).unwrap_or_else(first);
    let inside = before.iter().all(|p| holds(p, at) == Some(true));
    let ok = goal.iter().all(|p| holds(p, at) == Some(true));
    let role = if inside && !ok && !exists { Role::Warn } else if inside && ok && exists { Role::Result } else { Role::Aux };
    let label = match role {
        Role::Warn => "反例",
        Role::Result => "例",
        _ => "試す点",
    };
    let p = row.place(&[at[0], at[1], 0.0]);
    s.point(Layer::new(role, &[p]).named(label));
    let text = format!("({}, {})", number_text(at[0]), number_text(at[1]));
    s.labels.push(Label { at: p, text: text.clone(), role: Role::Aux });
    s.note(match (inside, ok) {
        (false, _) => format!("点 {text} は前提を満たさないので、反例にも例にもなりません"),
        (true, true) => format!("点 {text} では成り立つ"),
        (true, false) => format!("点 {text} は{}結論が成り立たない", if before.is_empty() { "" } else { "前提を満たすのに、" }),
    });
    for g in &goal {
        let of = |e: &Expr| {
            let mut o = [f64::NAN];
            if let Ok(p) = row.compile(e, &vars) {
                p.eval_batch_real(&[&[at[0]], &[at[1]]], &mut o);
            }
            number_text(o[0])
        };
        s.note(format!("結論の両辺: {} と {}（{} なら成り立つ）", of(&g.l), of(&g.r), g.sign.text()));
    }
    if found.is_none() {
        match (sample.truth, exists) {
            (Some(true), false) => s.note("すべてで成り立つので、反例はありません"),
            (Some(false), true) => s.note("どこでも成り立たないので、例はありません"),
            (Some(_), _) => s.note("反例・例の値は、式の計算では出ていません（点をつかんで探せます）"),
            _ => {}
        }
    }
    // 点の変数 v の成分は v_1・v_2 と書く
    let shown = |k: usize| match names[k].strip_prefix("p′") {
        Some(j) => format!("{}_{j}", sample.steps.last().map_or(String::new(), |s| crate::expand::screen_name(&s.head.var))),
        None => crate::expand::screen_name(&names[k]),
    };
    for (k, key) in ["evat", "evaty"].into_iter().enumerate() {
        s.knobs.push(Knob { key, name: shown(k), value: at[k], slider: None });
    }
    s.handles.push(InputPoint { at: p, write: [Write::Setting("evat".into()), Write::Setting("evaty".into()), Write::None], within: None });
    Ok(s)
}

/// 頂点の座標と、条件ごとの値
type Corner = ([f64; 2], Vec<f64>);

fn region(look: &Look, s: &mut Scene, sides: &[Side], tone: u8, name: &str) {
    let row = look.row;
    let v = row.view;
    let n = if row.coarse { CELLS / 2 } else { CELLS };
    let (dx, dy) = ((v[1] - v[0]) / n as f64, (v[3] - v[2]) / n as f64);
    let (mut xs, mut ys) = (Vec::with_capacity((n + 1) * (n + 1)), Vec::with_capacity((n + 1) * (n + 1)));
    for j in 0..=n {
        for i in 0..=n {
            xs.push(v[0] + dx * i as f64);
            ys.push(v[2] + dy * j as f64);
        }
    }
    let values: Vec<Vec<f64>> = sides
        .iter()
        .map(|p| {
            let mut out = vec![0.0; xs.len()];
            p.g.eval_batch_real(&[&xs, &ys], &mut out);
            out
        })
        .collect();
    let place = |p: [f64; 2]| row.place(&[p[0], p[1], 0.0]);
    let filled = sides.iter().all(|p| p.area);
    let mut fill: Vec<P3> = Vec::new();
    let mut edges: Vec<P3> = Vec::new();
    for j in 0..n {
        for i in 0..n {
            let k = j * (n + 1) + i;
            for tri in [[k, k + 1, k + n + 2], [k, k + n + 2, k + n + 1]] {
                if values.iter().any(|g| tri.iter().any(|t| !g[*t].is_finite())) {
                    continue;
                }
                let corners: Vec<Corner> = tri.iter().map(|t| ([xs[*t], ys[*t]], values.iter().map(|g| g[*t]).collect())).collect();
                // 境目の線: ほかの条件が成り立つ所だけ
                for c in 0..sides.len() {
                    let mut ends: Vec<Corner> = Vec::new();
                    for (a, b) in [(0, 1), (1, 2), (2, 0)] {
                        let (p, q) = (&corners[a], &corners[b]);
                        if (p.1[c] >= 0.0) != (q.1[c] >= 0.0) {
                            ends.push(cut(p, q, c));
                        }
                    }
                    if let [p, q] = ends.as_slice() {
                        if (0..sides.len()).all(|o| o == c || !sides[o].area || p.1[o] >= 0.0 && q.1[o] >= 0.0) {
                            edges.extend([place(p.0), place(q.0), BREAK]);
                        }
                    }
                }
                if !filled {
                    continue;
                }
                let mut poly = corners;
                for c in 0..sides.len() {
                    poly = clip(&poly, c);
                }
                for w in 1..poly.len().saturating_sub(1) {
                    fill.extend([place(poly[0].0), place(poly[w].0), place(poly[w + 1].0)]);
                }
            }
        }
    }
    if !fill.is_empty() {
        s.fill(Layer::new(Role::Aux, &fill).tone(tone).named(name));
    }
    if !edges.is_empty() {
        s.line(Layer::new(Role::Aux, &edges).tone(tone).named(if filled { "" } else { name }));
    }
}

/// 条件 c が 0 になる所
fn cut(p: &Corner, q: &Corner, c: usize) -> Corner {
    let t = (p.1[c] / (p.1[c] - q.1[c])).clamp(0.0, 1.0);
    let mix = |a: f64, b: f64| a + t * (b - a);
    ([mix(p.0[0], q.0[0]), mix(p.0[1], q.0[1])], p.1.iter().zip(&q.1).map(|(a, b)| mix(*a, *b)).collect())
}

/// 条件 c が 0 以上の部分
fn clip(poly: &[Corner], c: usize) -> Vec<Corner> {
    let mut out = Vec::new();
    for (k, p) in poly.iter().enumerate() {
        let q = &poly[(k + 1) % poly.len()];
        if p.1[c] >= 0.0 {
            out.push(p.clone());
        }
        if (p.1[c] >= 0.0) != (q.1[c] >= 0.0) {
            out.push(cut(p, q, c));
        }
    }
    out
}
