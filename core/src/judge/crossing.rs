//! 解を式で書けない方程式の解がある文 $\exists c\in(0,1)\ \cos c=c$ を、中間値の定理で。
//!
//! 両辺の差 $F$ について、範囲の中の 2 点 $p<q$ で $F(p)$ と $F(q)$ の符号が逆、$[p,q]$ の上で $F$ が定義されて連続、の 2 つを
//! 飾り付きの区間演算（[`crate::interval::DecInterval`]）で示せたら真。どちらも丸めの幅を入れて囲った値で見るので、近い値の一致では答えない。
//! 解が 1 つだけという文 $\exists!x\ \cos x=x$ は、離れた 2 か所で見つかれば偽。1 か所なら、$F$ が範囲の全部で解析的（[`super::monotone::smooth`]）で
//! $F'\ge0$（か $\le0$）と示せれば真（定数でない解析関数の導関数の零点は離れているので、$F$ は狭い意味で単調）。
//! $\frac1{x-3/2}=0$ のように極をまたいで符号の変わる式は、連続と示せないので答えない。一緒に書いた不等式は、解を囲った狭い区間の全部で成り立つときだけ認める

use crate::eval::{Params, Program};
use crate::interval::{Dec, Interval};
use crate::parser::{BinOp, Chain, Expr, Formula, Rel, SetE};

/// 有限の範囲を分ける数
const CUTS: usize = 64;
/// 囲った区間を半分にする回数
const HALVES: usize = 60;

/// 文の答えと、その理由・解の近い値
pub(super) struct Found {
    pub truth: bool,
    pub why: String,
    pub shown: Vec<(String, super::Given)>,
}

/// 文 `f` が「範囲のどこかで等式が成り立つ」か「…ただ 1 つの値で成り立つ」で、決められれば、その答え
pub(super) fn decide(f: &Formula, params: &Params) -> Option<Found> {
    let sure = "符号と連続は、丸めを入れた区間の計算で確かめました";
    if let Formula::Quant { exists: true, var, range, body } = f {
        let Some(at) = roots(var, range.as_deref(), body, params, 1).and_then(|v| v.first().copied()) else {
            // 漏れなく数えて、1 つも無ければ偽
            let all = super::real_zeros::solutions(var, range.as_deref(), body, params)?;
            let shown = all.first().map(|r| (var.clone(), r.given())).into_iter().collect();
            let why = if all.is_empty() { format!("範囲を細かく分けて、解が無いことを確かめました。{sure}") } else { format!("範囲を細かく分けて、解を全部求めました。{sure}") };
            return Some(Found { truth: !all.is_empty(), why, shown });
        };
        let why = format!("両端で符号が逆の連続な関数なので、間に解があります（中間値の定理。{sure}）");
        return Some(Found { truth: true, why, shown: vec![(var.clone(), super::Given::Near(at))] });
    }
    single(f, params)
}

/// $\exists!$ の文だけ
pub(super) fn single(f: &Formula, params: &Params) -> Option<Found> {
    let sure = "符号と連続は、丸めを入れた区間の計算で確かめました";
    let (var, range, body) = unique(f)?;
    let found = roots(var, range, body, params, 2)?;
    let near = |v: f64| super::told(&super::Given::Near(v));
    match found.as_slice() {
        [a, b] => Some(Found { truth: false, why: format!("解が 2 つ以上あります（{0} {1} と {0} {2}。中間値の定理。{sure}）", crate::expand::screen_name(var), near(*a), near(*b)), shown: Vec::new() }),
        [a] if strict(var, range, body, params) => {
            Some(Found { truth: true, why: format!("解は、中間値の定理で 1 つあり、両辺の差が単調なので（導関数の符号が変わらない）、ほかにありません。{sure}"), shown: vec![(var.clone(), super::Given::Near(*a))] })
        }
        // 漏れなく数えられれば、その個数で
        _ => {
            let all = super::real_zeros::solutions(var, range, body, params)?;
            let name = crate::expand::screen_name(var);
            Some(match all.as_slice() {
                [one] => Found { truth: true, why: format!("範囲を細かく分けて、ほかに解が無いことを確かめました。{sure}"), shown: vec![(var.clone(), one.given())] },
                [] => Found { truth: false, why: format!("解がありません。{sure}"), shown: Vec::new() },
                v => Found { truth: false, why: format!("解は {} 個あります（{name} {}）。{sure}", v.len(), v.iter().take(4).map(|r| near(r.at)).collect::<Vec<_>>().join("、")), shown: Vec::new() },
            })
        }
    }
}

/// $\exists!$ の文（解析器の `unique_formula` の形）の、変数・範囲・中身
fn unique(f: &Formula) -> Option<(&String, Option<&SetE>, &Formula)> {
    let Formula::And(v) = f else { return None };
    let [Formula::Quant { exists: true, var, range, body }, Formula::Quant { exists: false, var: a, range: ra, body: rest }] = v.as_slice() else { return None };
    let Formula::Quant { exists: false, var: b, range: rb, body: rest } = &**rest else { return None };
    let Formula::Implies(both, same) = &**rest else { return None };
    let (Formula::And(both), Formula::Chain(same)) = (&**both, &**same) else { return None };
    let second = crate::logic::substitute(body, &|v| (v == var).then(|| Expr::Var(b.clone())));
    let equal = same.rels == [Rel::Eq] && same.exprs == [Expr::Var(a.clone()), Expr::Var(b.clone())];
    (a == var && ra == range && rb == range && equal && both.len() == 2 && both[0] == **body && both[1] == second).then_some((var, range.as_deref(), &**body))
}

/// 等式 1 つだけの中身で、両辺の差が範囲の全部で狭い意味で単調か
fn strict(var: &str, range: Option<&SetE>, body: &Formula, params: &Params) -> bool {
    use super::monotone::{chain, exponentials, quant, smooth, told};
    let mut rows = Vec::new();
    if margins(body, &mut rows).is_none() || rows.len() != 1 {
        return false;
    }
    let Some(gap) = opened(&rows[0].0, var, params).map(|e| exponentials(&e)) else { return false };
    if !smooth(&gap, var, range, params) {
        return false;
    }
    let Ok(slope) = crate::diff::diff(&gap, var) else { return false };
    [Rel::Ge, Rel::Le].into_iter().any(|r| told(&quant(var, range, chain(slope.clone(), r, Expr::Num(0.0))), params) == Some(true))
}

/// 中身の等式の解（離れたものを、小さい順に `most` 個まで）
fn roots(var: &str, range: Option<&SetE>, body: &Formula, params: &Params, most: usize) -> Option<Vec<f64>> {
    let (lo, hi, closed) = ends(range, params)?;
    let mut rows = Vec::new();
    margins(body, &mut rows)?;
    let at = rows.iter().position(|r| r.1)?;
    let equation = compiled(&rows.swap_remove(at).0, var, params)?;
    if rows.iter().any(|r| r.1) {
        return None;
    }
    let others: Vec<Program> = rows.iter().map(|r| compiled(&r.0, var, params)).collect::<Option<_>>()?;
    let sign = |x: f64| {
        let v = equation.eval_interval_dec(&[Interval { lo: x, hi: x }]);
        if v.dec < Dec::Dac || v.is_empty() {
            0
        } else {
            i32::from(v.lo > 0.0) - i32::from(v.hi < 0.0)
        }
    };
    let mut before: Option<(f64, i32)> = None;
    let mut out = Vec::new();
    for x in places(lo, hi, closed) {
        let s = sign(x);
        if s == 0 {
            continue;
        }
        if let Some((p, was)) = before.filter(|b| b.1 != s) {
            out.extend(enclosed(p, was, x, &sign, &equation, &others));
            if out.len() >= most {
                break;
            }
        }
        before = Some((x, s));
    }
    Some(out)
}

/// 解を囲った区間を狭めていき、連続で、ほかの条件も全部で成り立つ所に着いたら、その真ん中
fn enclosed(mut p: f64, was: i32, mut q: f64, sign: &dyn Fn(f64) -> i32, equation: &Program, others: &[Program]) -> Option<f64> {
    let mut shown = false;
    for _ in 0..HALVES {
        let all = [Interval { lo: p, hi: q }];
        shown = shown || equation.eval_interval_dec(&all).dec >= Dec::Dac;
        let holds = others.iter().all(|g| {
            let v = g.eval_interval_dec(&all);
            v.dec >= Dec::Def && v.lo > 0.0
        });
        if shown && holds && q - p <= 1e-9 * p.abs().max(1.0) {
            return Some(0.5 * (p + q));
        }
        let middle = 0.5 * (p + q);
        // 真ん中がちょうど解に近くて符号の決まらないときは、少しずらす
        let (at, s) = [middle, p + 0.4375 * (q - p), p + 0.5625 * (q - p)].into_iter().filter(|m| *m > p && *m < q).map(|m| (m, sign(m))).find(|m| m.1 != 0)?;
        if s == was {
            p = at;
        } else {
            q = at;
        }
    }
    None
}

/// 範囲の端と、端が入るか
pub(super) fn ends(range: Option<&SetE>, params: &Params) -> Option<(f64, f64, [bool; 2])> {
    match range {
        None | Some(SetE::Numbers('ℝ')) => Some((f64::NEG_INFINITY, f64::INFINITY, [false; 2])),
        Some(SetE::Interval { lo, hi, lo_open, hi_open }) => {
            let (a, b) = (crate::logic::end_value(lo, params)?, crate::logic::end_value(hi, params)?);
            // 端そのものは、丸めの無い数のときだけ使う
            let exact = |e: &Expr| matches!(e, Expr::Num(_)) || matches!(e, Expr::Neg(a) if matches!(**a, Expr::Num(_)));
            (a < b).then_some((a, b, [!lo_open && exact(lo), !hi_open && exact(hi)]))
        }
        Some(SetE::Named(n)) => ends(Some(&crate::expand::set_def(n)?), params),
        _ => None,
    }
}

/// 符号を見る点（小さい順。端の丸めの分だけ内側）
fn places(lo: f64, hi: f64, closed: [bool; 2]) -> Vec<f64> {
    let mut out = Vec::new();
    if lo.is_finite() && hi.is_finite() {
        let w = hi - lo;
        out.extend((1..CUTS).map(|k| lo + w * k as f64 / CUTS as f64));
        // 端のごく近く（ln の 0 の近くなど）
        out.extend((7..=24).flat_map(|k| [lo + w * 0.5f64.powi(k), hi - w * 0.5f64.powi(k)]));
        out.extend([(lo, closed[0]), (hi, closed[1])].into_iter().filter(|e| e.1).map(|e| e.0));
        out.retain(|x| (*x > lo || *x == lo && closed[0]) && (*x < hi || *x == hi && closed[1]));
    } else {
        let steps = || (-40..=40).map(|k| 2f64.powf(f64::from(k) / 4.0));
        match (lo.is_finite(), hi.is_finite()) {
            (true, false) => out.extend(steps().map(|d| lo + d).chain(closed[0].then_some(lo))),
            (false, true) => out.extend(steps().map(|d| hi - d).chain(closed[1].then_some(hi))),
            _ => out.extend(steps().flat_map(|d| [d, -d]).chain([0.0])),
        }
    }
    out.sort_by(f64::total_cmp);
    out.dedup();
    out
}

/// 「かつ」で並べた等式・不等式を、両辺の差（不等式は正のとき成り立つ向き。印は等式か）に
pub(super) fn margins(f: &Formula, out: &mut Vec<(Expr, bool)>) -> Option<()> {
    match f {
        Formula::And(v) => v.iter().try_for_each(|g| margins(g, out)),
        Formula::Chain(Chain { exprs, rels, .. }) => {
            for (k, r) in rels.iter().enumerate() {
                let gap = |a: &Expr, b: &Expr| Expr::Bin(BinOp::Sub, Box::new(a.clone()), Box::new(b.clone()));
                let (a, b) = (&exprs[k], &exprs[k + 1]);
                out.push(match r {
                    Rel::Eq => (gap(a, b), true),
                    Rel::Lt | Rel::Le => (gap(b, a), false),
                    Rel::Gt | Rel::Ge => (gap(a, b), false),
                });
            }
            Some(())
        }
        _ => None,
    }
}

/// 決めた関数を開いた、変数 `var` だけの式
pub(super) fn opened(e: &Expr, var: &str, params: &Params) -> Option<Expr> {
    let mut near = params.clone();
    near.remove(var);
    // ∞ までの和を、項が小さくならないうちに打ち切った式は、元の式ではない: $\sum\frac{\sin kt}k$ は $(0,2\pi)$ で $\frac\pi2$ より小さいが、
    // 400 項までの和は 0 の近くで $\frac\pi2$ を超える（零点や極値も 400 個あり、全部を求めると何分もかかった）
    let e = crate::expand::isolated(|| crate::expand::expand(e, &near).ok().filter(|_| !crate::expand::noted(&|n| n.contains(crate::expand::CUT_SHORT))))?;
    let mut used = Vec::new();
    e.collect_vars(&mut used);
    (used.iter().all(|v| v == var || near.contains_key(v)) && super::literal::faithful(&e)).then_some(e)
}

fn compiled(e: &Expr, var: &str, params: &Params) -> Option<Program> {
    let mut near = params.clone();
    near.remove(var);
    Program::compile_with(&opened(e, var, params)?, &[var], &near).ok().filter(Program::supports_interval)
}
