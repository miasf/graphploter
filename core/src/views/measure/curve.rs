//! 曲線の集合 $C=\{(t,t^{3/2})\mid 0\le t\le4\}$・$\{(x,y)\mid y=x^2,\ 0\le x\le1\}$ の長さ（文書 33 の TI10）。
//!
//! 点が 1 つの文字 $t$ の式で、$t$ の条件が区間（の和）なら、$\sum\int\lVert\gamma'(t)\rVert\,dt$。式のまま返すので、厳密値の道も同じ積分を計算する。
//! 集合の長さなので、同じ所を 2 回通る書き方（$0\le t\le4\pi$ の円周）は、積分と違う値になる。通っていれば、そう言って止める。

use super::exprs::value as number;
use super::mass::Mass;
use crate::diff::{add, diff, mul};
use crate::eval::Program;
use crate::expand::Expander;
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
        return Err(format!("{} の動く範囲で、同じ所を 2 回以上通るので、集合の長さは積分では求められません（1 回だけ通る範囲にしてください）", c.letter));
    }
    let value = x.scalar(&sum)?;
    let value = number(&value, x.params).ok_or("曲線の長さを計算できません")?;
    Ok(Mass { expr: sum, value, exact: true, notes: vec!["曲線の長さ（∫‖γ′‖）".into()] })
}

/// 同じ所を 2 回以上通るか: 決まった何点かについて、離れた文字の値で同じ点に来るかを見る（交わるだけの点には、まず当たらない）
fn retraced(point: &[Expr], ranges: &[(f64, f64)], x: &Expander) -> bool {
    const GRID: usize = 2000;
    const TRIES: usize = 16;
    let Ok(programs) = point.iter().map(|e| Program::compile_with(e, &[LETTER], x.params)).collect::<Result<Vec<_>, _>>() else { return false };
    let at = |ts: &[f64]| -> Vec<Vec<f64>> {
        programs
            .iter()
            .map(|p| {
                let mut out = vec![num_complex::Complex64::new(0.0, 0.0); ts.len()];
                p.eval_batch(&[ts], &mut out);
                out.into_iter().map(crate::eval::as_real).collect()
            })
            .collect()
    };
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

