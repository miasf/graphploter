//! 教科書の定義のまま書いた影と主張: 多項式の条件の ∃・∀ を、文字を消してちょうど決める。
//!
//! - [`lift`]: 集合 $\{(x,y)\mid\exists u\,\exists v\ (x+iu)^2+(y+iv)^2=1\}$ の条件の ∃ を、消した式 $x^2+y^2\ge1$ に替える（虚数単位の入った条件だけ。
//!   ほかの条件は、今までの道のまま）。∃ の文字の範囲を表示範囲に限った近似をしないので、集合どうしの等しさも決まる
//! - [`decide`]: 複素数を動く主張 $\forall(z,w)\in\mathbb C^2,\ z^2+w^2=1\Rightarrow(\operatorname{Re}z)^2+(\operatorname{Re}w)^2\ge1$
//!
//! 消せない式・平方根で書けない係数なら何もしない（決めたことにしない）

use std::cell::{Cell, RefCell};

use super::pol::{Pol, Work};
use super::project::{merged, project, simplified, Sys, R};
use super::read::Reader;
use super::{quadric, swept, EFFORT};
use crate::eval::Params;
use crate::parser::{Chain, Expr, Formula, Rel, SetE};

/// 覚えておく答えの数
const REMEMBERED: usize = 64;

thread_local! {
    static KNOWN: RefCell<Vec<(String, Option<Formula>)>> = const { RefCell::new(Vec::new()) };
}

fn imaginary(f: &Formula) -> bool {
    let seen = Cell::new(false);
    f.rewrite_exprs(&|e| {
        seen.set(seen.get() || crate::parser::uses_i(e));
        None
    });
    seen.get()
}

/// 論理式の中の集合の条件の ∃ を消す。変わらなければ None
pub(crate) fn lift(f: &Formula) -> Option<Formula> {
    let out = match f {
        Formula::Set(s) => Formula::Set(lift_set(s)?),
        Formula::In(p, s) => Formula::In(p.clone(), lift_set(s)?),
        Formula::Not(a) => Formula::Not(Box::new(lift(a)?)),
        Formula::And(v) => Formula::And(each(v)?),
        Formula::Or(v) => Formula::Or(each(v)?),
        _ => return None,
    };
    Some(out)
}

fn each(v: &[Formula]) -> Option<Vec<Formula>> {
    let new: Vec<Option<Formula>> = v.iter().map(lift).collect();
    new.iter().any(Option::is_some).then(|| new.into_iter().zip(v).map(|(n, old)| n.unwrap_or_else(|| old.clone())).collect())
}

pub(crate) fn lift_set(s: &SetE) -> Option<SetE> {
    let two = |a: &SetE, b: &SetE| {
        let (x, y) = (lift_set(a), lift_set(b));
        (x.is_some() || y.is_some()).then(|| (Box::new(x.unwrap_or_else(|| a.clone())), Box::new(y.unwrap_or_else(|| b.clone()))))
    };
    Some(match s {
        SetE::Builder { cond, .. } => {
            let new = opened(cond)?;
            let mut out = s.clone();
            if let SetE::Builder { cond, .. } = &mut out {
                **cond = new;
            }
            out
        }
        SetE::Union(a, b) => two(a, b).map(|(a, b)| SetE::Union(a, b))?,
        SetE::Inter(a, b) => two(a, b).map(|(a, b)| SetE::Inter(a, b))?,
        SetE::Diff(a, b) => two(a, b).map(|(a, b)| SetE::Diff(a, b))?,
        _ => return None,
    })
}

/// 条件の中の ∃ を消す
fn opened(f: &Formula) -> Option<Formula> {
    match f {
        Formula::Quant { .. } => eliminated(f),
        Formula::Not(a) => Some(Formula::Not(Box::new(opened(a)?))),
        Formula::And(v) | Formula::Or(v) => {
            let new: Vec<Option<Formula>> = v.iter().map(opened).collect();
            if new.iter().all(Option::is_none) {
                return None;
            }
            let v = new.into_iter().zip(v).map(|(n, old)| n.unwrap_or_else(|| old.clone())).collect();
            Some(if matches!(f, Formula::And(_)) { Formula::And(v) } else { Formula::Or(v) })
        }
        _ => None,
    }
}

/// 頭の量化（どれも `exists` と同じ向き）の文字と、中身。`field` は範囲の台の字を受ける
fn heads<'a>(f: &'a Formula, field: &dyn Fn(char) -> bool) -> Option<(bool, Vec<(&'a str, bool)>, &'a Formula)> {
    let Formula::Quant { exists: first, .. } = f else { return None };
    let (mut names, mut at) = (Vec::new(), f);
    while let Formula::Quant { exists, var, range, body } = at {
        let c = match range.as_deref() {
            None => 'ℝ',
            Some(SetE::Numbers(c)) => *c,
            Some(_) => return None,
        };
        if exists != first || !field(c) || names.iter().any(|n: &(&str, bool)| n.0 == var) {
            return None;
        }
        names.push((var.as_str(), c == 'ℂ'));
        at = body;
    }
    Some((*first, names, at))
}

fn eliminated(f: &Formula) -> Option<Formula> {
    if !imaginary(f) {
        return None;
    }
    let (exists, gone, body) = heads(f, &|c| c == 'ℝ')?;
    if !exists {
        return None;
    }
    let params = crate::expand::sliders();
    let mut used = Vec::new();
    body.collect_vars(&mut used);
    let (sliders, free): (Vec<String>, Vec<String>) = used.into_iter().filter(|v| gone.iter().all(|g| g.0 != v)).partition(|v| params.contains_key(v));
    crate::expand::note_params(&sliders);
    let key = format!("{f:?} {:?}", sliders.iter().map(|v| params.get(v)).collect::<Vec<_>>());
    if let Some(k) = KNOWN.with(|k| k.borrow().iter().find(|x| x.0 == key).map(|x| x.1.clone())) {
        return k;
    }
    let mut keep: Vec<String> = Vec::new();
    free.into_iter().for_each(|v| if !keep.contains(&v) { keep.push(v) });
    let m = keep.len();
    let vars: Vec<String> = keep.into_iter().chain(gone.iter().map(|g| g.0.to_string())).collect();
    let out = (m > 0).then(|| without(body, &vars, m, &params)).flatten();
    KNOWN.with(|k| {
        let mut k = k.borrow_mut();
        if k.len() >= REMEMBERED {
            k.remove(0);
        }
        k.push((key, out.clone()));
    });
    out
}

/// 初めの `m` 個の文字だけの条件
fn without(body: &Formula, vars: &[String], m: usize, params: &Params) -> Option<Formula> {
    let n = vars.len();
    let reader = Reader { params, vars: vars.to_vec(), real: true, rounded: false.into(), work: Work::new(EFFORT) };
    let systems: Vec<Sys> = reader.formula(body, false, 0).ok()?.iter().filter_map(simplified).collect();
    if reader.rounded.get() {
        return None;
    }
    let mut parts = Vec::new();
    for s in &systems {
        match swept::paired(s, m, n, &reader.work) {
            Some(p) => parts.extend(p),
            None => parts.extend(project(s, &(m..n).collect::<Vec<_>>(), &reader.work).ok()?),
        }
    }
    let one = |(p, r): &(Pol, R)| {
        let (left, zero) = (swept::written(p, vars), Expr::Num(0.0));
        let rel = match r {
            R::Ne => return Formula::Ne(left, zero),
            R::Eq => Rel::Eq,
            R::Le => Rel::Le,
            R::Lt => Rel::Lt,
        };
        Formula::Chain(Chain { exprs: vec![left, zero], rels: vec![rel], pos: vec![0, 0] })
    };
    let sets: Vec<Formula> = merged(&parts).iter().map(|s| match s.len() { 0 => Formula::True, 1 => one(&s[0]), _ => Formula::And(s.iter().map(one).collect()) }).collect();
    Some(match sets.len() {
        0 => Formula::False,
        1 => sets.into_iter().next()?,
        _ => Formula::Or(sets),
    })
}

/// 複素数（と実数）の全部を動く ∀・∃ の、多項式の条件の真偽。決められなければ None
pub(crate) fn decide(f: &Formula, params: &Params) -> Option<bool> {
    let (exists, names, body) = heads(f, &|c| c == 'ℝ' || c == 'ℂ')?;
    if !names.iter().any(|n| n.1) {
        return None;
    }
    let n = names.len();
    let vars: Vec<String> = names.iter().map(|v| v.0.to_string()).collect();
    let mut used = Vec::new();
    body.collect_vars(&mut used);
    if used.iter().any(|v| !vars.contains(v) && !params.contains_key(v)) {
        return None;
    }
    let reader = Reader { params, vars, real: false, rounded: false.into(), work: Work::new(EFFORT) };
    // ∀ は、反例が無いこと
    let systems = reader.formula(body, !exists, 0).ok()?;
    if reader.rounded.get() {
        return None;
    }
    let mut sure = true;
    for s in systems {
        // 実数の文字は、虚部が 0
        let own: Sys = s.into_iter().chain((0..n).filter(|k| !names[*k].1).map(|k| (Pol::var(2 * n, n + k), R::Eq))).collect();
        let Some(own) = simplified(&own) else { continue };
        match nonempty(&own, n, &reader.work) {
            Some(true) => return Some(exists),
            Some(false) => {}
            None => sure = false,
        }
    }
    sure.then_some(!exists)
}

/// 連立（変数は実部 0..n と虚部 n..2n）に実の解があるか
fn nonempty(s: &Sys, n: usize, work: &Work) -> Option<bool> {
    // 実部だけ・虚部だけの条件を外に出せば、残りの影は 2 次式の道で求まる
    for real in [true, false] {
        let (own, other) = if real { (0..n, n..2 * n) } else { (n..2 * n, 0..n) };
        let (only, rest): (Sys, Sys) = s.iter().cloned().partition(|(p, _)| !other.clone().any(|k| p.uses(k)));
        let Ok(Some(parts)) = quadric::shadow(&rest, n, real, work) else { continue };
        let mut sure = true;
        for p in parts {
            let all: Sys = p.into_iter().chain(only.iter().cloned()).collect();
            let Some(all) = simplified(&all) else { continue };
            match project(&all, &own.clone().collect::<Vec<_>>(), work) {
                Ok(v) if v.is_empty() => {}
                Ok(_) => return Some(true),
                Err(_) => sure = false,
            }
        }
        if sure {
            return Some(false);
        }
    }
    project(s, &(0..2 * n).collect::<Vec<_>>(), work).ok().map(|v| !v.is_empty())
}
