//! 1 変数の不等式の文 $\forall x\,(P\Rightarrow l(x)\mathrel\square r(x))$ の絵（文書 31 の LF5）: 両辺の曲線と、反例・証拠の点。
//!
//! 点は、答えの側が選んだ値から始まる。⚙ の `evat` か、図の点をつかんで動かすと、その x で両辺がどうなるかを言う

use super::shape::split;
use super::{told, Look, Sample};
use crate::limit::number_text;
use crate::logic::{Lit, Op};
use crate::parser::{Expr, Formula, Rel};
use crate::scene::{InputPoint, Knob, Label, Layer, Role, Scene, Write, BREAK, P3};

/// 関係 1 つ
pub(super) struct Pair {
    pub l: Expr,
    pub r: Expr,
    pub sign: Sign,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) enum Sign {
    Rel(Rel),
    Ne,
}

impl Sign {
    pub fn text(self) -> &'static str {
        match self {
            Sign::Rel(Rel::Eq) => "=",
            Sign::Rel(Rel::Lt) => "<",
            Sign::Rel(Rel::Le) => "≤",
            Sign::Rel(Rel::Gt) => ">",
            Sign::Rel(Rel::Ge) => "≥",
            Sign::Ne => "≠",
        }
    }

    /// 倍精度の値で成り立つか。等しいかどうかは、丸めの分を見込む
    pub fn holds(self, l: f64, r: f64) -> bool {
        let same = (l - r).abs() <= 1e-9 * (1.0 + l.abs() + r.abs());
        match self {
            Sign::Rel(Rel::Eq) => same,
            Sign::Rel(Rel::Lt) => l < r && !same,
            Sign::Rel(Rel::Le) => l < r || same,
            Sign::Rel(Rel::Gt) => l > r && !same,
            Sign::Rel(Rel::Ge) => l > r || same,
            Sign::Ne => !same,
        }
    }

    /// 成り立つ条件（`yes`）か、成り立たない条件
    fn lits(self, l: &Expr, r: &Expr, yes: bool) -> Lit {
        let lit = |l: &Expr, op: Op, r: &Expr| Lit { l: l.clone(), op, r: r.clone() };
        match (self, yes) {
            (Sign::Rel(Rel::Eq), true) | (Sign::Ne, false) => lit(l, Op::Eq, r),
            (Sign::Rel(Rel::Eq), false) | (Sign::Ne, true) => lit(l, Op::Ne, r),
            (Sign::Rel(Rel::Lt), true) | (Sign::Rel(Rel::Ge), false) => lit(l, Op::Lt, r),
            (Sign::Rel(Rel::Le), true) | (Sign::Rel(Rel::Gt), false) => lit(l, Op::Le, r),
            (Sign::Rel(Rel::Gt), true) | (Sign::Rel(Rel::Le), false) => lit(r, Op::Lt, l),
            (Sign::Rel(Rel::Ge), true) | (Sign::Rel(Rel::Lt), false) => lit(r, Op::Le, l),
        }
    }
}

/// 関係の並び。ほかの形なら None
pub(super) fn pairs(f: &Formula) -> Option<Vec<Pair>> {
    match f {
        Formula::Chain(c) => Some(c.rels.iter().zip(c.exprs.windows(2)).map(|(r, e)| Pair { l: e[0].clone(), r: e[1].clone(), sign: Sign::Rel(*r) }).collect()),
        Formula::Ne(a, b) => Some(vec![Pair { l: a.clone(), r: b.clone(), sign: Sign::Ne }]),
        Formula::And(v) => v.iter().map(pairs).collect::<Option<Vec<_>>>().map(|v| v.into_iter().flatten().collect()),
        Formula::Not(a) => match pairs(a)?.pop() {
            Some(Pair { l, r, sign: Sign::Rel(Rel::Eq) }) => Some(vec![Pair { l, r, sign: Sign::Ne }]),
            _ => None,
        },
        _ => None,
    }
}

pub(super) fn draw(look: &Look, sample: &Sample) -> Result<Scene, String> {
    let row = look.row;
    let v = row.view;
    let axis = sample.steps.last().ok_or("変数がありません")?;
    let x = axis.head.var.as_str();
    let dom = super::domain(row, &axis.head.range.iter().cloned().collect::<Vec<_>>())?;
    let (given, goal) = split(&sample.core);
    let single = |e: &Expr| -> Result<Expr, String> {
        match row.expanded(e)?.as_slice() {
            [e] => Ok(e.clone()),
            _ => Err("ベクトルの式の比べ方は、まだ描けません".into()),
        }
    };
    let opened = |f: &Formula| -> Result<Vec<Pair>, String> {
        let v = pairs(f).ok_or("不等式と等式だけの文で使えます")?;
        v.into_iter().map(|p| Ok(Pair { l: single(&p.l)?, r: single(&p.r)?, sign: p.sign })).collect()
    };
    let goal = opened(&goal)?;
    let mut given_pairs = Vec::new();
    for g in &given {
        given_pairs.extend(opened(g)?);
    }
    // 描く曲線: 結論の両辺（3 つ以上つないだ式は、同じ式を 1 回）
    let mut sides: Vec<Expr> = Vec::new();
    for e in goal.iter().flat_map(|p| [&p.l, &p.r]) {
        if !sides.contains(e) {
            sides.push(e.clone());
        }
    }
    let programs = sides.iter().map(|e| row.compile(e, &[x])).collect::<Result<Vec<_>, _>>().map_err(|_| "両辺が 1 つの実数の変数の式の文で使えます".to_string())?;
    let mut s = Scene::default();
    let (lo, hi) = (dom.lo.max(v[0]), dom.hi.min(v[1]));
    let n = if row.coarse { 300 } else { 1200 };
    let names: Vec<String> = match sides.len() {
        2 => vec!["左辺".into(), "右辺".into()],
        n => (1..=n).map(|k| format!("{k} 番目の式")).collect(),
    };
    for (k, (p, name)) in programs.iter().zip(&names).enumerate() {
        if lo >= hi {
            break;
        }
        let xs: Vec<f64> = (0..=n).map(|k| lo + (hi - lo) * f64::from(k) / f64::from(n)).collect();
        let mut ys = vec![0.0; xs.len()];
        p.eval_batch_real(&[&xs], &mut ys);
        let tall = v[3] - v[2];
        let mut line: Vec<P3> = Vec::new();
        let mut last = f64::NAN;
        for (x, y) in xs.iter().zip(&ys) {
            let seen = y.is_finite() && *y > v[2] - tall && *y < v[3] + tall;
            if (!seen || (y - last).abs() > 0.5 * tall) && line.last().is_some_and(|p| p[0].is_finite()) {
                line.push(BREAK);
            }
            if seen {
                line.push(row.place(&[*x, *y, 0.0]));
            }
            last = *y;
        }
        if !line.is_empty() {
            s.line(Layer::new(if k == 0 { Role::Main } else { Role::Aux }, &line).tone(if k == 0 { 0 } else { k as u8 }).named(name));
        }
    }
    // 横軸の上に、前提の成り立つ所と、結論の崩れる（∃ なら成り立つ）所の全部
    let base = 0f64.clamp(v[2], v[3]);
    let strip = |s: &mut Scene, clauses: &[Vec<Lit>], role: Role, tone: u8, name: &str| {
        let Ok(set) = crate::line_set::solve(clauses, x, row.params, (lo, hi)) else { return };
        let line: Vec<P3> = set.spans.iter().filter(|p| p.hi > p.lo).flat_map(|p| [row.place(&[p.lo, base, 0.0]), row.place(&[p.hi, base, 0.0]), BREAK]).collect();
        if !line.is_empty() {
            s.line(Layer::new(role, &line).tone(tone).named(name));
        }
    };
    let before: Vec<Lit> = given_pairs.iter().map(|p| p.sign.lits(&p.l, &p.r, true)).collect();
    let good = axis.head.exists;
    if lo < hi {
        if !before.is_empty() {
            strip(&mut s, std::slice::from_ref(&before), Role::Aux, 3, "前提の成り立つ所");
        }
        if good {
            let all: Vec<Lit> = before.iter().cloned().chain(goal.iter().map(|p| p.sign.lits(&p.l, &p.r, true))).collect();
            strip(&mut s, &[all], Role::Result, 2, "成り立つ所");
        } else {
            let clauses: Vec<Vec<Lit>> = goal.iter().map(|p| before.iter().cloned().chain([p.sign.lits(&p.l, &p.r, false)]).collect()).collect();
            strip(&mut s, &clauses, Role::Warn, 0, "成り立たない所");
        }
    }
    // 点: 答えの側の値か、つかんで動かした所
    let found = axis.value.as_ref().and_then(|g| super::number(row, g));
    let moved = row.settings.text("evat").and_then(|t| t.trim().parse::<f64>().ok()).filter(|a| dom.has(*a));
    let at = moved.or(found).unwrap_or_else(|| super::usual(&dom, v));
    let proof = found.is_some() && moved.is_none_or(|m| Some(m) == found);
    let name = crate::expand::screen_name(x);
    let mut out = vec![0.0; programs.len()];
    for (p, o) in programs.iter().zip(&mut out) {
        p.eval_batch_real(&[&[at]], std::slice::from_mut(o));
    }
    let value = |e: &Expr| out[sides.iter().position(|s| s == e).unwrap_or(0)];
    let holds = |p: &Pair| -> Option<bool> {
        let of = |e: &Expr| row.compile(e, &[x]).ok().map(|p| {
            let mut o = [0.0];
            p.eval_batch_real(&[&[at]], &mut o);
            o[0]
        });
        Some(p.sign.holds(of(&p.l)?, of(&p.r)?))
    };
    let inside = given_pairs.iter().all(|p| holds(p) == Some(true));
    let ys: Vec<P3> = out.iter().filter(|y| y.is_finite()).map(|y| row.place(&[at, *y, 0.0])).collect();
    let broken = out.iter().any(|y| !y.is_finite());
    let ok = !broken && goal.iter().all(|p| p.sign.holds(value(&p.l), value(&p.r)));
    let shown = if proof { axis.value.as_ref().map_or(String::new(), told) } else { format!("= {}", number_text(at)) };
    let sentence = {
        let mut t = number_text(value(&goal[0].l));
        for p in &goal {
            t.push_str(&format!(" {} {}", p.sign.text(), number_text(value(&p.r))));
        }
        t
    };
    if !ys.is_empty() {
        let (top, low) = (out.iter().copied().fold(base, f64::max), out.iter().copied().fold(base, f64::min));
        s.line(Layer::new(Role::Faint, &[row.place(&[at, low, 0.0]), row.place(&[at, top, 0.0])]));
        // 証拠・反例の点と、試しているだけの点を、色で分ける
        let role = if !inside { Role::Aux } else if ok { if good { Role::Result } else { Role::Aux } } else if good { Role::Aux } else { Role::Warn };
        let label = if role == Role::Warn { "反例" } else if role == Role::Result { "例" } else { "試す点" };
        s.point(Layer::new(role, &ys).named(label));
        if (v[2]..=v[3]).contains(&out[0]) {
            s.labels.push(Label { at: row.place(&[at, out[0], 0.0]), text: format!("{name} {shown}"), role: Role::Aux });
        }
    }
    if broken {
        s.note(format!("{name} {shown} では、式の値が決まりません"));
    } else if !inside {
        s.note(format!("{name} {shown} は前提を満たさないので、反例にも例にもなりません"));
    } else {
        s.note(format!("{name} {shown}: {sentence} は{}", if ok { "成り立つ" } else { "成り立たない" }));
    }
    if found.is_none() {
        match (sample.truth, good) {
            (Some(true), false) => s.note("すべてで成り立つので、反例はありません"),
            (Some(false), true) => s.note("どこでも成り立たないので、例はありません"),
            _ => {}
        }
    }
    s.knobs.push(Knob { key: "evat", name, value: at, slider: None });
    let y = if out[0].is_finite() { out[0].clamp(v[2], v[3]) } else { base };
    s.handles.push(InputPoint { at: row.place(&[at, y, 0.0]), write: [Write::Setting("evat".into()), Write::None, Write::None], within: Some([dom.lo, dom.hi]) });
    Ok(s)
}
