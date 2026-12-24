//! 曲線の集合 $C=\{(t,t^{3/2})\mid 0\le t\le4\}$・$\{(x,y)\mid y=x^2,\ 0\le x\le1\}$ の長さ（文書 33 の TI10）。
//!
//! 点が 1 つの文字 $t$ の式で、$t$ の条件が区間（の和）なら、$\sum\int\lVert\gamma'(t)\rVert\,dt$。式のまま返すので、厳密値の道も同じ積分を計算する。
//! 集合の長さ $\mathcal H^1(C)$ なので、同じ所を何回も通る書き方（$0\le t\le4\pi$ の円周）は、道の長さ $\int\lVert\gamma'\rVert dt$ と違う。
//! 点を通る回数 $N(t)$ を数えて、$\int\frac{\lVert\gamma'(t)\rVert}{N(t)}dt$ にする（文書 41 の CG1。[`visits`]）。

use super::exprs::value as number;
use super::mass::Mass;
use crate::diff::{add, diff, mul};
use crate::eval::Program;
use crate::expand::{Expander, Val};
use crate::functions::Func;
use crate::logic::conjuncts;
use crate::parser::{Expr, Formula, Rel, SetE};
use crate::views::setmath::shape::segments;

/// 積分の変数の名前（利用者の書けない名前）
const LETTER: &str = "t″";

/// 曲線の点の式と、その文字・文字の条件
struct Curve {
    letter: String,
    point: Vec<Expr>,
    range: Formula,
}

/// $\{(x,y)\mid y=f(x),\dots\}$ の、式で解いた形の条件を点に入れる。文字が 1 つに減らなければ None
fn read(point: &Expr, cond: &Formula, x: &Expander) -> Option<Curve> {
    let Expr::Tuple(items) = point else { return None };
    let mut point = items.clone();
    let mut rest: Vec<Formula> = conjuncts(cond).into_iter().cloned().collect();
    let letters = |v: &[Expr]| {
        let mut names = Vec::new();
        v.iter().for_each(|e| e.collect_vars(&mut names));
        names.retain(|n| !x.params.contains_key(n) && !crate::expand::is_defined(n));
        names.sort();
        names.dedup();
        names
    };
    for _ in 0..3 {
        let names = letters(&point);
        if let [letter] = names.as_slice() {
            // ほかの文字の残る条件は、読めない
            let mut used = Vec::new();
            rest.iter().for_each(|f| f.collect_vars(&mut used));
            let own = used.iter().all(|n| n == letter || x.params.contains_key(n) || crate::expand::is_defined(n));
            return own.then(|| Curve { letter: letter.clone(), point, range: Formula::And(rest) });
        }
        // y = f(x) を点に入れて、条件から外す
        let (at, name, value) = rest.iter().enumerate().find_map(|(k, f)| {
            let Formula::Chain(c) = f else { return None };
            let ([a, b], [Rel::Eq]) = (c.exprs.as_slice(), c.rels.as_slice()) else { return None };
            [(a, b), (b, a)].into_iter().find_map(|(l, r)| match l {
                Expr::Var(v) if names.contains(v) && !r.uses_var(v) => Some((k, v.clone(), r.clone())),
                _ => None,
            })
        })?;
        rest.remove(at);
        let put = |e: &Expr| e.substitute(&|n: &str| (n == name).then(|| value.clone()));
        point = point.iter().map(put).collect();
        rest = rest.iter().map(|f| f.rewrite_exprs(&|e| Some(put(e)))).collect();
    }
    None
}

/// 曲線の集合の長さ。その形の集合でなければ None
pub(super) fn length(x: &mut Expander, set: &SetE) -> Option<Result<Mass, String>> {
    let mut set = set.clone();
    for _ in 0..8 {
        let SetE::Named(n) = &set else { break };
        set = crate::expand::set_def(n)?;
    }
    // 道の像 γ([0, 4π])（文書 41 の CG1）
    if let SetE::Image(name, on) = &set {
        let body = match x.def_value(name).ok()?? {
            Val::Fn { arity: 1, body } => crate::expand::apply_body(&body, &[Expr::Var("t".into())]),
            _ => return None,
        };
        set = SetE::Builder { point: body, cond: Box::new(Formula::In(Expr::Var("t".into()), (**on).clone())) };
    }
    let SetE::Builder { point, cond } = &set else { return None };
    let c = read(point, cond, x)?;
    let on = SetE::Builder { point: Expr::Var(c.letter.clone()), cond: Box::new(c.range.clone()) };
    let segs = segments(&on)?;
    Some(total(x, &c, segs.iter().map(|s| (s.lo.as_ref().map(|e| e.0.expr()), s.hi.as_ref().map(|e| e.0.expr()))).collect()))
}

fn total(x: &mut Expander, c: &Curve, segs: Vec<(Option<Expr>, Option<Expr>)>) -> Result<Mass, String> {
    let own = |e: &Expr| e.substitute(&|n: &str| (n == c.letter).then(|| Expr::Var(LETTER.into())));
    let point = c.point.iter().map(|e| x.scalar(&own(e))).collect::<Result<Vec<_>, _>>()?;
    let mut square = Expr::Num(0.0);
    for p in &point {
        let d = diff(p, LETTER)?;
        square = add(square, mul(d.clone(), d));
    }
    point.iter().for_each(|p| super::note_sliders(p, x.params));
    let speed = Expr::Call(Func::Sqrt, vec![square]);
    let mut sum = Expr::Num(0.0);
    let mut ranges = Vec::new();
    for (lo, hi) in segs {
        let (lo, hi) = (lo.unwrap_or(Expr::Num(f64::NEG_INFINITY)), hi.unwrap_or(Expr::Num(f64::INFINITY)));
        if let (Some(a), Some(b)) = (number(&lo, x.params), number(&hi, x.params)) {
            ranges.push((a, b));
        }
        sum = add(sum, Expr::Binder { op: "int".into(), var: LETTER.into(), args: vec![lo, hi], body: Box::new(speed.clone()) });
    }
    if retraced(&point, &ranges, x) {
        return folded(x, c, &point, &speed, sum, &ranges);
    }
    let value = x.scalar(&sum)?;
    let value = number(&value, x.params).ok_or("曲線の長さを計算できません")?;
    Ok(Mass { expr: sum, value, exact: true, notes: vec!["曲線の長さ（∫‖γ′‖）".into()] })
}

/// 点 `t` と同じ所を通る文字の値（自分も入る）。`on` は、標本 `ts` での点
struct Visits<'a> {
    programs: Vec<Program>,
    ranges: &'a [(f64, f64)],
    ts: Vec<f64>,
    on: Vec<Vec<f64>>,
    size: f64,
}

impl Visits<'_> {
    fn at(&self, ts: &[f64]) -> Vec<Vec<f64>> {
        places(&self.programs, ts)
    }

    /// 通る回数（決められなければ `None`）
    fn count(&self, t: f64) -> Option<usize> {
        self.all(t).map(|v| v.len().max(1))
    }

    fn all(&self, t: f64) -> Option<Vec<f64>> {
        let here: Vec<f64> = self.at(&[t]).iter().map(|v| v[0]).collect();
        let far = |v: &[Vec<f64>], j: usize| here.iter().zip(v).map(|(p, q)| (p - q[j]).powi(2)).sum::<f64>();
        let d: Vec<f64> = (0..self.ts.len()).map(|j| far(&self.on, j)).collect();
        if d.iter().any(|d| d.is_nan()) {
            return None;
        }
        let mut found: Vec<f64> = Vec::new();
        for j in 0..d.len() {
            let left = j == 0 || self.ts[j - 1] >= self.ts[j] || d[j] <= d[j - 1];
            let right = j + 1 == d.len() || self.ts[j + 1] <= self.ts[j] || d[j] <= d[j + 1];
            if !left || !right {
                continue;
            }
            let (from, to) = *self.ranges.iter().find(|r| r.0 <= self.ts[j] && self.ts[j] <= r.1)?;
            let step = (to - from) / GRID as f64;
            let (mut lo, mut hi) = ((self.ts[j] - step).max(from), (self.ts[j] + step).min(to));
            for _ in 0..80 {
                let (p, q) = (lo + (hi - lo) / 3.0, hi - (hi - lo) / 3.0);
                let v = self.at(&[p, q]);
                if far(&v, 0) < far(&v, 1) { hi = q } else { lo = p }
            }
            let s = 0.5 * (lo + hi);
            if far(&self.at(&[s]), 0).sqrt() <= 1e-9 * (1.0 + self.size) && !found.iter().any(|f| (f - s).abs() < step) {
                found.push(s);
            }
        }
        Some(found)
    }
}

/// 同じ所を何回も通る曲線の、像の長さ $\int\frac{\lVert\gamma'\rVert}{N}dt$。`path` は道の長さの式
fn folded(x: &mut Expander, c: &Curve, point: &[Expr], speed: &Expr, path: Expr, ranges: &[(f64, f64)]) -> Result<Mass, String> {
    let lost = || format!("{} の動く範囲で同じ所を 2 回以上通り、通る回数を数えきれないので、集合の長さを決められません（1 回だけ通る範囲にしてください）", c.letter);
    if ranges.iter().any(|r| !(r.0.is_finite() && r.1.is_finite())) {
        return Err(lost());
    }
    let programs = point.iter().map(|e| Program::compile_with(e, &[LETTER], x.params)).collect::<Result<Vec<_>, _>>()?;
    let mut ts: Vec<f64> = Vec::new();
    for (a, b) in ranges {
        ts.extend((0..=GRID).map(|k| a + (b - a) * k as f64 / GRID as f64));
    }
    let on = places(&programs, &ts);
    let size = on.iter().flatten().filter(|v| v.is_finite()).fold(0.0f64, |m, v| m.max(v.abs()));
    let seen = Visits { programs, ranges, ts, on, size };
    let total = number(&x.scalar(&path)?, x.params).ok_or("曲線の長さを計算できません")?;
    // 通る回数の変わらない区間に分ける（変わり目は 2 分法で。範囲の端と同じ点に来る所で変わるので、そこへそろえる）
    let turns: Vec<f64> = ranges.iter().flat_map(|r| [r.0, r.1]).filter_map(|e| seen.all(e)).flatten().collect();
    let mut parts: Vec<(f64, f64, usize)> = Vec::new();
    for (a, b) in ranges {
        let at = |k: usize| a + (b - a) * (k as f64 + 0.381_966) / PROBES as f64;
        let mut last = (*a, at(0), seen.count(at(0)).ok_or_else(lost)?);
        for k in 1..PROBES {
            let n = seen.count(at(k)).ok_or_else(lost)?;
            if n == last.2 {
                last.1 = at(k);
                continue;
            }
            // 1 点だけの交わりは、前後が同じ回数
            if k + 1 < PROBES && seen.count(at(k + 1)) == Some(last.2) {
                continue;
            }
            let (mut p, mut q) = (last.1, at(k));
            for _ in 0..50 {
                let m = 0.5 * (p + q);
                if seen.count(m) == Some(last.2) { p = m } else { q = m }
            }
            let p = turns.iter().copied().find(|t| (t - p).abs() < 1e-6 * (1.0 + p.abs())).unwrap_or(p);
            parts.push((last.0, p, last.2));
            last = (p, at(k), n);
        }
        parts.push((last.0, *b, last.2));
    }
    let note = format!("道の長さ ∫‖γ′‖ は {}。同じ所を重ねて通るので、像の長さ（1 回だけ数える）とは違う", super::short(total));
    // どこも同じ回数なら、道の長さ ÷ 回数
    if let Some(n) = parts.first().map(|p| p.2).filter(|n| parts.iter().all(|p| p.2 == *n)) {
        let expr = crate::diff::div(path, Expr::Num(n as f64));
        return Ok(Mass { expr, value: total / n as f64, exact: true, notes: vec![format!("曲線の像の長さ（どの点も {n} 回ずつ通る）"), note] });
    }
    let mut value = 0.0;
    for (a, b, n) in &parts {
        let e = Expr::Binder { op: "int".into(), var: LETTER.into(), args: vec![Expr::Num(*a), Expr::Num(*b)], body: Box::new(speed.clone()) };
        value += number(&x.scalar(&e)?, x.params).ok_or("曲線の長さを計算できません")? / *n as f64;
    }
    Ok(Mass { expr: Expr::Num(value), value, exact: false, notes: vec!["曲線の像の長さ（通る回数の変わり目は、数値で求めた）".into(), note] })
}

/// 標本の細かさと、通る回数を見る点の数
const GRID: usize = 2000;
const PROBES: usize = 61;

fn places(programs: &[Program], ts: &[f64]) -> Vec<Vec<f64>> {
    programs
        .iter()
        .map(|p| {
            let mut out = vec![num_complex::Complex64::new(0.0, 0.0); ts.len()];
            p.eval_batch(&[ts], &mut out);
            out.into_iter().map(crate::eval::as_real).collect()
        })
        .collect()
}

/// 同じ所を 2 回以上通るか: 決まった何点かについて、離れた文字の値で同じ点に来るかを見る（交わるだけの点には、まず当たらない）
fn retraced(point: &[Expr], ranges: &[(f64, f64)], x: &Expander) -> bool {
    const TRIES: usize = 16;
    let Ok(programs) = point.iter().map(|e| Program::compile_with(e, &[LETTER], x.params)).collect::<Result<Vec<_>, _>>() else { return false };
    let at = |ts: &[f64]| places(&programs, ts);
    let ranges: Vec<(f64, f64)> = ranges.iter().map(|r| (r.0.max(-1e3), r.1.min(1e3))).filter(|r| r.0 < r.1).collect();
    let mut ts: Vec<f64> = Vec::new();
    for (a, b) in &ranges {
        ts.extend((0..=GRID).map(|k| a + (b - a) * k as f64 / GRID as f64));
    }
    let on = at(&ts);
    let far = |p: &[Vec<f64>], k: usize, q: &[Vec<f64>], j: usize| p.iter().zip(q).map(|(p, q)| (p[k] - q[j]).powi(2)).sum::<f64>();
    let size = on.iter().flatten().filter(|v| v.is_finite()).fold(0.0f64, |m, v| m.max(v.abs()));
    ranges.iter().any(|(a, b)| {
        let step = (b - a) / GRID as f64;
        let tries: Vec<f64> = (0..TRIES).map(|k| a + (b - a) * ((k as f64 + 0.5) * 0.618_033_988_749_895).fract()).collect();
        let here = at(&tries);
        (0..TRIES).any(|k| {
            let d: Vec<f64> = (0..ts.len()).map(|j| far(&here, k, &on, j)).collect();
            (1..ts.len() - 1).any(|j| {
                if (ts[j] - tries[k]).abs() < 4.0 * step || !(d[j] <= d[j - 1] && d[j] <= d[j + 1]) || d[j + 1].is_nan() {
                    return false;
                }
                // いちばん近い所を詰める
                let (mut lo, mut hi) = (ts[j - 1], ts[j + 1]);
                for _ in 0..80 {
                    let (p, q) = (lo + (hi - lo) / 3.0, hi - (hi - lo) / 3.0);
                    let v = at(&[p, q]);
                    if far(&here, k, &v, 0) < far(&here, k, &v, 1) { hi = q } else { lo = p }
                }
                far(&here, k, &at(&[(lo + hi) / 2.0]), 0).sqrt() <= 1e-7 * (1.0 + size)
            })
        })
    })
}

