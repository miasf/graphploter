//! 量化の入った条件のうち、量化されていない文字（座標・集合の元・スライダー）の残るものを、**同じ意味の、量化の無い条件**にする
//! （文書 31 の LF4・LF5）。$\{a\mid\mathrm{Cont}(f,a)\}$・$\{(a,b)\mid\forall x\ (x^2+ax+b>0)\}$ を、等分点の近似でなく正確な領域として描くため。
//!
//! 強めた条件と弱めた条件が同じ集合になったときだけ答える（囲みの不等式で決まらない $\sin$ などは None。今までの道で）

use std::cell::RefCell;
use std::collections::HashMap;

use super::algebra::{self, and, Cond, Sign};
use super::build::{Builder, Kind, F};
use super::eval;
use crate::eval::Params;
use crate::exact::mpoly::MPoly;
use crate::logic::SetLookup;
use crate::parser::{BinOp, Chain, Expr, Formula, Rel, SetE};

/// 1 回の仕事の量
const WORK: i64 = 150_000;
/// 描く条件の数の上限（多すぎる条件は、近似より遅く、読めない図になる）
const ATOMS: usize = 48;
/// 名前の集合を開く深さ
const DEPTH: usize = 8;

thread_local! {
    /// 前に直した条件（鍵は、定義を全部開いた木。スライダーを動かしても、同じ式なら計算し直さない）
    static DONE: RefCell<HashMap<String, Option<Cond>>> = RefCell::default();
}

/// `f` の中の量化を全部消した、同じ意味の論理式。1 つでも正確に消せなければ None。`coords` は表示中の座標の名前
pub(crate) fn exact(f: &Formula, params: &Params, sets: SetLookup, coords: &[String]) -> Option<Formula> {
    walk(f, &Scope { params, sets, letters: coords.to_vec() }, 0)
}

/// 条件に残ってよい文字（座標・外側の集合の要素の文字）と、スライダー・集合の定義
struct Scope<'a> {
    params: &'a Params,
    sets: SetLookup<'a>,
    letters: Vec<String>,
}

fn walk(f: &Formula, scope: &Scope, depth: usize) -> Option<Formula> {
    let sets = scope.sets;
    if !crate::logic::has_quantifier(f, sets) {
        return Some(f.clone());
    }
    let go = |g: &Formula| walk(g, scope, depth);
    let two = |a: &Formula, b: &Formula| Some((Box::new(go(a)?), Box::new(go(b)?)));
    Some(match f {
        Formula::Quant { .. } => condition(f, scope)?,
        Formula::Not(a) => Formula::Not(Box::new(go(a)?)),
        Formula::And(v) => Formula::And(v.iter().map(go).collect::<Option<_>>()?),
        Formula::Or(v) => Formula::Or(v.iter().map(go).collect::<Option<_>>()?),
        Formula::Implies(a, b) => two(a, b).map(|(a, b)| Formula::Implies(a, b))?,
        Formula::Iff(a, b) => two(a, b).map(|(a, b)| Formula::Iff(a, b))?,
        Formula::Xor(a, b) => two(a, b).map(|(a, b)| Formula::Xor(a, b))?,
        Formula::Nand(a, b) => two(a, b).map(|(a, b)| Formula::Nand(a, b))?,
        Formula::Nor(a, b) => two(a, b).map(|(a, b)| Formula::Nor(a, b))?,
        Formula::Set(s) => Formula::Set(set(s, scope, depth)?),
        Formula::In(p, s) => Formula::In(p.clone(), set(s, scope, depth)?),
        _ => return None,
    })
}

fn set(s: &SetE, scope: &Scope, depth: usize) -> Option<SetE> {
    let sets = scope.sets;
    if depth > DEPTH {
        return None;
    }
    if !crate::logic::has_quantifier(&Formula::Set(s.clone()), sets) {
        return Some(s.clone());
    }
    let go = |t: &SetE| set(t, scope, depth + 1).map(Box::new);
    Some(match s {
        SetE::Named(n) => *go(&sets(n)?)?,
        SetE::Builder { point, cond } => {
            let mut letters = scope.letters.clone();
            point.collect_vars(&mut letters);
            letters.extend(crate::bound::names(point, cond, &|n| scope.params.contains_key(n)));
            SetE::Builder { point: point.clone(), cond: Box::new(walk(cond, &Scope { letters, ..*scope }, depth)?) }
        }
        SetE::Union(a, b) => SetE::Union(go(a)?, go(b)?),
        SetE::Inter(a, b) => SetE::Inter(go(a)?, go(b)?),
        SetE::Diff(a, b) => SetE::Diff(go(a)?, go(b)?),
        SetE::SymDiff(a, b) => SetE::SymDiff(go(a)?, go(b)?),
        SetE::Complement(a) => SetE::Complement(go(a)?),
        _ => return None,
    })
}

/// ∀・∃ で始まる条件を、残った文字だけの条件に
fn condition(f: &Formula, scope: &Scope) -> Option<Formula> {
    let params = scope.params;
    let mut free = Vec::new();
    f.collect_vars(&mut free);
    free.sort();
    free.dedup();
    free.retain(|v| scope.letters.contains(v) || params.contains_key(v) || !super::settled(v, params));
    let (sliders, letters): (Vec<String>, Vec<String>) = free.into_iter().partition(|v| params.contains_key(v));
    // 決まっていない文字のある条件は、今までの道で「定義してください」と言う
    if letters.iter().any(|v| !scope.letters.contains(v) && crate::equation::coord_index(v).is_none() && !crate::equation::is_param_var(v)) {
        return None;
    }
    // 座標が残らない文は、真偽だけ
    if letters.is_empty() || letters.len() > 3 {
        return None;
    }
    // スライダーも文字のまま消せれば、動かしても同じ式（図の作り直しが要らない）。だめなら今の値で
    if !sliders.is_empty() && sliders.len() <= 2 {
        let all: Vec<String> = letters.iter().chain(&sliders).cloned().collect();
        if let Some(g) = solved(f, params, &all) {
            return Some(g);
        }
    }
    let g = solved(f, params, &letters)?;
    // 今の値を使ったことを知らせる
    let values: Vec<Expr> = sliders.iter().map(|s| Expr::Var(s.clone())).collect();
    let _ = crate::expand::numbers(&values, params);
    Some(g)
}

/// 平面・空間の集合の点の個数（無限なら ∞。式の計算だけで決まらなければ None）。
///
/// 影 $t=x+cy+c'z$ の値の個数は、点の個数を超えない。違う 2 点が同じ影に重ならない $c$ なら、ちょうど点の個数になる。
/// 影の条件 $\exists y\,\varphi(t-cy,y)$ から $y$ を消し、残った 1 文字の条件の解を数える
pub(crate) fn points(s: &SetE, dim: usize, params: &Params) -> Option<f64> {
    const LEAN: [(f64, f64); 5] = [(0.0, 1.0), (1.0, 1.0), (-1.0, 2.0), (3.0, 7.0), (-5.0, 3.0)];
    if !(2..=3).contains(&dim) {
        return None;
    }
    let lookup = crate::expand::set_def;
    let t = "#pt0".to_string();
    let minus = |a: Expr, b: Expr| Expr::Bin(BinOp::Sub, Box::new(a), Box::new(b));
    // 影が t の、残りの成分が文字 `own` の点
    let member = |(p, q): (f64, f64), own: &[String]| {
        let c = Expr::Bin(BinOp::Div, Box::new(if p < 0.0 { Expr::Neg(Box::new(Expr::Num(-p))) } else { Expr::Num(p) }), Box::new(Expr::Num(q)));
        let mut first = Expr::Var(t.clone());
        let mut lean = c.clone();
        for v in own.iter().filter(|_| p != 0.0) {
            first = minus(first, Expr::Bin(BinOp::Mul, Box::new(lean.clone()), Box::new(Expr::Var(v.clone()))));
            lean = Expr::Bin(BinOp::Mul, Box::new(lean), Box::new(c.clone()));
        }
        crate::logic::member(&Expr::Tuple(std::iter::once(first).chain(own.iter().map(|v| Expr::Var(v.clone()))).collect()), s, &lookup).ok()
    };
    let any = |f: Formula, own: &[String]| own.iter().rev().fold(f, |f, v| Formula::Quant { exists: true, var: v.clone(), range: None, body: Box::new(f) });
    let letters = |tag: &str| (1..dim).map(|k| format!("#{tag}{k}")).collect::<Vec<_>>();
    let (a, b) = (letters("a"), letters("b"));
    let mut free = Vec::new();
    let f = member(LEAN[0], &a)?;
    f.collect_vars(&mut free);
    let (sliders, rest): (Vec<String>, Vec<String>) = free.into_iter().partition(|v| params.contains_key(v));
    if rest.iter().any(|v| *v != t && !a.contains(v)) {
        return None;
    }
    let mut out = None;
    for lean in LEAN {
        let one = member(lean, &a)?;
        let shadow = settle(&any(one.clone(), &a), params, std::slice::from_ref(&t), usize::MAX)?;
        let Some(n) = algebra::within(WORK, || algebra::total(&shadow, 0)).ok()? else {
            out = Some(f64::INFINITY);
            break;
        };
        // 違う 2 点が同じ影に重なるか
        let apart = Formula::Or(a.iter().zip(&b).map(|(u, v)| Formula::Ne(Expr::Var(u.clone()), Expr::Var(v.clone()))).collect());
        let twins = any(any(any(Formula::And(vec![one, member(lean, &b)?, apart]), &b), &a), std::slice::from_ref(&t));
        if n == 0 || super::holds(&twins, params)? == false {
            out = Some(n as f64);
            break;
        }
    }
    // 今の値を使ったことを知らせる
    let values: Vec<Expr> = sliders.iter().map(|s| Expr::Var(s.clone())).collect();
    let _ = crate::expand::numbers(&values, params);
    out
}

fn solved(f: &Formula, params: &Params, names: &[String]) -> Option<Formula> {
    settle(f, params, names, ATOMS).map(|c| formula(&c, names))
}

/// 量化を消した、文字 `names`（番号は 0 から順）だけの同じ意味の条件。原子が `most` より多く残れば None
fn settle(f: &Formula, params: &Params, names: &[String], most: usize) -> Option<Cond> {
    let mut b = Builder::with_free(params, names);
    let tree = algebra::within(WORK, || Ok(b.formula(f))).ok()?.ok()?;
    let constants = b.constants();
    let key = format!("{names:?}{most}{tree:?}{constants:?}");
    if let Some(hit) = DONE.with(|d| d.borrow().get(&key).cloned()) {
        return hit;
    }
    let side = |strong: bool, quick: bool| {
        eval::quickly(quick, || {
            algebra::within(WORK, || {
                let mut kinds = (0..names.len()).map(|k| (k, Kind::Real)).collect();
                eval::reduce(&tree, strong, &mut kinds).and_then(|c| eval::close(c, &constants, strong)).map(|c| super::simplify::tidy(&c))
            })
            .ok()
        })
    };
    // 残った文字だけで式の意味が決まらない点（1/a の a = 0）は、入れない
    let mut domain = Vec::new();
    defined(&tree, names.len(), &mut domain);
    let domain = and(domain);
    let decide = |quick: bool| {
        let low = side(true, quick)?;
        let high = and(vec![side(false, quick)?, domain.clone()]);
        let same = low == high || {
            let gap = and(vec![high, low.not()]);
            algebra::within(WORK, || eval::some(&(0..names.len()).collect::<Vec<_>>(), gap)).ok()? == Cond::False
        };
        // 長いまま残っても、短くまとまることがある（どの点でも偽、など）
        let low = if same && low.size() <= 8 * ATOMS { shorter(low, names.len(), &Cond::True) } else { low };
        (same && low.size() <= most).then_some(low)
    };
    // 軽い不等式だけで決まることが多い
    let out = if constants.is_empty() && !valued(&tree) { decide(false) } else { decide(true).or_else(|| decide(false)) };
    if crate::effort::over() {
        return out;
    }
    DONE.with(|d| {
        let mut d = d.borrow_mut();
        if d.len() > 256 {
            d.clear();
        }
        d.insert(key, out.clone());
    });
    out
}

/// 要らない部分を落とし、$p<0\lor p=0$ のように分かれた境目を $p\le0$ にまとめた、同じ意味の条件。
/// 条件には否定が無いので、一部をゆるめれば全体もゆるみ、一部を落とせば（∨ なら）せまくなる。逆向きだけを調べればよい。
/// `given` は、いつも成り立つと分かっていること
pub(super) fn shorter(c: Cond, n: usize, given: &Cond) -> Cond {
    if c.size() < 2 && *given == Cond::True {
        return c;
    }
    let vars: Vec<usize> = (0..n).collect();
    // どの点でも偽・どの点でも真なら、それだけに
    for (g, all) in [(c.clone(), Cond::False), (c.clone().not(), Cond::True)] {
        if algebra::within(WORK, || eval::some(&vars, and(vec![given.clone(), g]))).is_ok_and(|c| c == Cond::False) {
            return all;
        }
    }
    // a ⇒ b か（決められなければ偽）
    let implies = |a: &Cond, b: &Cond| a == b || eval::some(&vars, and(vec![given.clone(), a.clone(), b.not()])).is_ok_and(|c| c == Cond::False);
    let mut best = c;
    let _ = algebra::within(WORK, || {
        for step in [relaxed as fn(&Cond, &mut usize) -> Option<Cond>, dropped] {
            let mut k = 0;
            loop {
                let mut at = k;
                let Some(new) = step(&best, &mut at) else { break };
                if implies(&new, &best) && implies(&best, &new) {
                    best = new;
                } else {
                    k += 1;
                }
            }
        }
        Ok(())
    });
    best
}

/// `at` 番目の $p<0$ を $p\le0$ に替えた条件（無ければ None）
fn relaxed(c: &Cond, at: &mut usize) -> Option<Cond> {
    match c {
        Cond::Atom(p, Sign::Lt) => {
            if *at == 0 {
                return Some(Cond::Atom(p.clone(), Sign::Le));
            }
            *at -= 1;
            None
        }
        Cond::And(v) | Cond::Or(v) => v.iter().enumerate().find_map(|(k, g)| relaxed(g, at).map(|g| put(c, k, Some(g)))),
        _ => None,
    }
}

/// `at` 番目の部分（後ろから）を落とした条件
fn dropped(c: &Cond, at: &mut usize) -> Option<Cond> {
    let (Cond::And(v) | Cond::Or(v)) = c else { return None };
    for (k, g) in v.iter().enumerate().rev() {
        if *at == 0 {
            return Some(put(c, k, None));
        }
        *at -= 1;
        if let Some(g) = dropped(g, at) {
            return Some(put(c, k, Some(g)));
        }
    }
    None
}

/// `c` の `k` 番目の部分を `new` に替える（None なら落とす）
fn put(c: &Cond, k: usize, new: Option<Cond>) -> Cond {
    let change = |v: &[Cond]| {
        let mut v = v.to_vec();
        match &new {
            Some(g) => v[k] = g.clone(),
            None => drop(v.remove(k)),
        }
        v
    };
    match c {
        Cond::And(v) => and(change(v)),
        Cond::Or(v) => algebra::or(change(v)),
        c => c.clone(),
    }
}

/// 木の条件が意味を持つ所のうち、`n` 個の残った文字だけの条件
fn defined(f: &F, n: usize, out: &mut Vec<Cond>) {
    match f {
        F::Lit { dom, .. } => {
            let parts = if let Cond::And(v) = dom { v.clone() } else { vec![dom.clone()] };
            out.extend(parts.into_iter().filter(|c| *c != Cond::True && c.vars().iter().all(|v| *v < n)));
        }
        F::And(v) | F::Or(v) => v.iter().for_each(|g| defined(g, n, out)),
        F::Q { body, .. } => defined(body, n, out),
        F::Unique { all, .. } => defined(all, n, out),
        F::True | F::False | F::Unknown => {}
    }
}

/// 囲みで調べる関数の値が、木の中にあるか
fn valued(f: &F) -> bool {
    match f {
        F::And(v) | F::Or(v) => v.iter().any(valued),
        F::Q { aux, body, .. } => !aux.is_empty() || valued(body),
        F::Unique { all, .. } => valued(all),
        _ => false,
    }
}

pub(super) fn formula(c: &Cond, names: &[String]) -> Formula {
    match c {
        Cond::True => Formula::True,
        Cond::False => Formula::False,
        Cond::And(v) => Formula::And(v.iter().map(|g| formula(g, names)).collect()),
        Cond::Or(v) => Formula::Or(v.iter().map(|g| formula(g, names)).collect()),
        Cond::Atom(p, s) => {
            // 引く項は右辺へ（$x\le2$・$4b\ge a^2$ の形に）
            let (left, right) = (side(p, names, false), side(p, names, true));
            let rel = match s {
                Sign::Lt => Rel::Lt,
                Sign::Le => Rel::Le,
                Sign::Eq => Rel::Eq,
                Sign::Ne => return Formula::Ne(left, right),
            };
            Formula::Chain(Chain { exprs: vec![left, right], rels: vec![rel], pos: vec![0, 0] })
        }
    }
}

/// 多項式の、係数が正（`minus` なら負の項の符号を変えたもの）の項の和
pub(super) fn side(p: &MPoly, names: &[String], minus: bool) -> Expr {
    let bin = |op, a, b| Expr::Bin(op, Box::new(a), Box::new(b));
    let mut sum: Option<Expr> = None;
    for (e, c) in p.t.iter().rev() {
        let v = c.to_f64().value();
        if (v < 0.0) != minus {
            continue;
        }
        let mut term: Option<Expr> = (v.abs() != 1.0).then(|| Expr::Num(v.abs()));
        for (k, n) in e.iter().enumerate().filter(|(_, n)| **n > 0) {
            let x = Expr::Var(names[k].clone());
            let x = if *n == 1 { x } else { bin(BinOp::Pow, x, Expr::Num(f64::from(*n))) };
            term = Some(match term {
                Some(t) => bin(BinOp::Mul, t, x),
                None => x,
            });
        }
        let term = term.unwrap_or(Expr::Num(1.0));
        sum = Some(match sum {
            Some(s) => bin(BinOp::Add, s, term),
            None => term,
        });
    }
    sum.unwrap_or(Expr::Num(0.0))
}
