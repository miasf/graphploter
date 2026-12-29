//! 等式・不等式の連立で、いくつかの座標を範囲の中で動かした影 $\{p\mid\exists h\in I\ (p,h)\in X\}$ を、条件の式で。
//!
//! 係数が厳密な多項式の連立だけ。宣言 $(x,y,z)\in\mathbb C^3$ の行（実の等式 2 本に書き直したもの）で、
//! どの座標を画面に出し、どれを動かしてもよい（［座標を複素数にする］の影は、実部を出して虚部を全部動かすもの）。
//! 有限の範囲 $h_0\le h\le h_1$ は、不等式として足す

use super::pol::*;
use super::project::{merged, project, simplified, Sys, R};
use super::quadric;
use super::read::Reader;
use super::EFFORT;
use crate::equation::coord_index;
use crate::eval::Params;
use crate::exact::num::rat_of_literal;
use crate::parser::{BinOp, Chain, Expr, Formula, Rel};

/// 影の条件の組の和集合
pub(crate) struct Swept {
    pub parts: Vec<Vec<(Expr, Rel, Expr)>>,
    /// $\ne$ の条件（境目の点・線だけの違い）を外した
    pub loose: bool,
    /// 平方根で書けない数を丸めた
    pub rounded: bool,
}

fn chain(l: &Expr, rel: Rel, r: &Expr) -> Formula {
    Formula::Chain(Chain { exprs: vec![l.clone(), r.clone()], rels: vec![rel], pos: vec![0, 0] })
}

/// 影。多項式でないか、消せなければ None
pub(crate) fn of(rels: &[(Expr, Rel, Expr)], swept: &[(String, f64, f64)], consts: &Params) -> Option<Swept> {
    let mut used = Vec::new();
    rels.iter().for_each(|(l, _, r)| [l, r].iter().for_each(|e| e.collect_vars(&mut used)));
    let gone: Vec<&(String, f64, f64)> = swept.iter().filter(|s| used.contains(&s.0)).collect();
    let mut keep: Vec<String> = Vec::new();
    for v in used.iter().filter(|v| gone.iter().all(|s| s.0 != **v) && !consts.contains_key(*v)) {
        if !keep.contains(v) {
            keep.push(v.clone());
        }
    }
    if keep.iter().any(|v| coord_index(v).is_none()) {
        return None;
    }
    keep.sort_by_key(|v| coord_index(v));
    let m = keep.len();
    let vars: Vec<String> = keep.iter().cloned().chain(gone.iter().map(|s| s.0.clone())).collect();
    let n = vars.len();
    let reader = Reader { params: consts, vars, real: true, rounded: false.into(), work: Work::new(EFFORT) };
    let mut each: Vec<Formula> = rels.iter().map(|(l, rel, r)| chain(l, *rel, r)).collect();
    // 範囲の端
    for (v, lo, hi) in &gone {
        let v = Expr::Var(v.clone());
        for (end, rel) in [(lo, Rel::Ge), (hi, Rel::Le)] {
            if end.is_finite() {
                rat_of_literal(*end)?;
                each.push(chain(&v, rel, &Expr::Num(*end)));
            }
        }
    }
    let systems: Vec<Sys> = reader.formula(&Formula::And(each), false, 0).ok()?.iter().filter_map(simplified).collect();
    let elim: Vec<usize> = (m..n).collect();
    let mut parts = Vec::new();
    for s in &systems {
        match paired(s, m, n, &reader.work) {
            Some(p) => parts.extend(p),
            None => parts.extend(project(s, &elim, &reader.work).ok()?),
        }
    }
    let mut loose = false;
    let parts = merged(&parts)
        .iter()
        .map(|s| {
            s.iter()
                .filter(|r| {
                    loose |= r.1 == R::Ne;
                    r.1 != R::Ne
                })
                .map(|(p, r)| (written(p, &reader.vars), match r { R::Eq => Rel::Eq, R::Lt => Rel::Lt, _ => Rel::Le }, Expr::Num(0.0)))
                .collect()
        })
        .collect();
    Some(Swept { parts, loose, rounded: reader.rounded.get() })
}

/// 行 `source`（座標の関係。多項式だけ）を満たす実数の点が、どこかにあるか。断面が空のときに、ほかの断面に点があるかを言う。決められなければ None
pub(crate) fn anywhere(source: &str, params: &Params) -> Option<bool> {
    let (f, vars) = super::read::relation(source, &[], params).ok()?;
    if vars.iter().any(|v| coord_index(v).is_none()) {
        return None;
    }
    let n = vars.len();
    // 断面を動かすたびに調べるので、少しだけ
    let reader = Reader { params, vars, real: true, rounded: false.into(), work: Work::new(EFFORT / 20) };
    let systems = reader.formula(&f, false, 0).ok()?;
    if reader.rounded.get() {
        return None;
    }
    let all: Vec<usize> = (0..n).collect();
    let mut sure = true;
    for s in systems.iter().filter_map(simplified) {
        match project(&s, &all, &reader.work) {
            Ok(p) if p.is_empty() => {}
            Ok(_) => return Some(true),
            Err(_) => sure = false,
        }
    }
    sure.then_some(false)
}

/// 残す座標と消す座標が $p_j+iq_j$ の組になっている 2 次の式（[`quadric`]）。組の作り方は、書いた順番によらず探す
pub(super) fn paired(s: &Sys, m: usize, n: usize, w: &Work) -> Option<Vec<Sys>> {
    if n != 2 * m || m > 3 {
        return None;
    }
    let orders: Vec<Vec<usize>> = match m {
        1 => vec![vec![0]],
        2 => vec![vec![0, 1], vec![1, 0]],
        _ => vec![vec![0, 1, 2], vec![0, 2, 1], vec![1, 0, 2], vec![1, 2, 0], vec![2, 0, 1], vec![2, 1, 0]],
    };
    orders.iter().find_map(|o| {
        let turned: Sys = s.iter().map(|(p, r)| (p.renumber(n, &|i| if i < m { i } else { m + o[i - m] }), *r)).collect();
        quadric::shadow(&turned, m, true, w).ok().flatten()
    })
}

/// 多項式の式
pub(super) fn written(p: &Pol, vars: &[String]) -> Expr {
    let two = |op: BinOp, a: Expr, b: Expr| Expr::Bin(op, Box::new(a), Box::new(b));
    let term = |(e, k): (&Vec<u16>, &K)| {
        let letters = e.iter().zip(vars).filter(|(d, _)| **d > 0).map(|(d, v)| {
            let v = Expr::Var(v.clone());
            if *d == 1 { v } else { two(BinOp::Pow, v, Expr::Num(f64::from(*d))) }
        });
        letters.fold(None, |a, b| Some(a.map_or(b.clone(), |a| two(BinOp::Mul, a, b)))).map_or(Expr::Num(k.approx()), |t| if *k == int(1) { t } else { two(BinOp::Mul, Expr::Num(k.approx()), t) })
    };
    p.t.iter().map(term).reduce(|a, b| two(BinOp::Add, a, b)).unwrap_or(Expr::Num(0.0))
}
