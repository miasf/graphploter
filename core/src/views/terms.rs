//! 数列の項を使う集合 $\{a_n\mid n\in\mathbb N\}$・$\{b_k\mid1\le k\le5\}$・$\{n\in\mathbb N\mid a_n<10\}$（文書 30 の NX1）。
//!
//! 数列の番号は整数の値にしてから項を引くので、番号が動く集合は、今までの集合の道（変数のまま式を調べる）では読めない。集合を使う所で:
//!
//! - 番号の式で決まる数列 $b_n=1/n$ は、項を右辺の式に置き換え、番号に $k\in\mathbb Z$ を足す（あとは $\{f(k)\mid k\in\mathbb Z,\dots\}$ と同じ）
//! - 番号の範囲つきの族 $p_k=(k,k^2),\ 1\le k\le n$ も、番号を並べて値の有限集合に。範囲の外の番号があれば、抜かさずにそう言う
//! - 漸化式で決まる数列は、番号を並べて項の値の有限集合にする。番号に終わりが無ければ、はじめの [`TERMS`] 個まで（説明で知らせる）
//!
//! 行の集合は `equation.rs`、定義した集合は [`crate::expand::set_def`]、大きさ $|A|$・上限の集合は `measure.rs`・`set_of_sets.rs` から呼ぶ。

use crate::expand::{Defs, Expander};
use crate::parser::{Chain, Expr, Formula, Rel, SetE};

/// 終わりの無い番号のとき、並べる項の数
const TERMS: usize = 200;

/// 数列の項を開いた集合
pub(crate) fn open(s: SetE) -> SetE {
    let s = crate::claim::unfold(super::point_letters::open(s));
    let defs = crate::expand::current_defs();
    if !defs.has_sequences() && defs.views.is_empty() {
        return s;
    }
    set(&defs, s)
}

/// 数列の項を開いた論理式（行の集合）
pub(crate) fn open_formula(f: Formula) -> Formula {
    let f = crate::claim::unfold_formula(super::point_letters::open_formula(f));
    let defs = crate::expand::current_defs();
    if !defs.has_sequences() && defs.views.is_empty() {
        return f;
    }
    formula(&defs, f)
}

fn formula(defs: &Defs, f: Formula) -> Formula {
    let all = |v: Vec<Formula>| v.into_iter().map(|g| formula(defs, g)).collect::<Vec<_>>();
    match f {
        Formula::Set(s) => Formula::Set(set(defs, s)),
        Formula::In(p, s) => Formula::In(p, set(defs, s)),
        Formula::Not(a) => Formula::Not(Box::new(formula(defs, *a))),
        Formula::And(v) => Formula::And(all(v)),
        Formula::Or(v) => Formula::Or(all(v)),
        f => f,
    }
}

fn set(defs: &Defs, s: SetE) -> SetE {
    let go = |a: Box<SetE>| Box::new(set(defs, *a));
    match s {
        SetE::Builder { point, cond } => {
            // 漸化式の項の有界・極限は、番号を進める条件に
            let complex = super::complex_sets::moving(&cond);
            let cond = crate::recurrence_rule::settled(&cond, &complex).map_or(cond, Box::new);
            builder(defs, &point, &cond).unwrap_or(SetE::Builder { point, cond })
        }
        SetE::Union(a, b) => SetE::Union(go(a), go(b)),
        SetE::Inter(a, b) => SetE::Inter(go(a), go(b)),
        SetE::Diff(a, b) => SetE::Diff(go(a), go(b)),
        SetE::SymDiff(a, b) => SetE::SymDiff(go(a), go(b)),
        SetE::Product(v) => SetE::Product(v.into_iter().map(|a| set(defs, a)).collect()),
        SetE::Complement(a) => SetE::Complement(go(a)),
        SetE::Closure(a) => SetE::Closure(go(a)),
        SetE::Interior(a) => SetE::Interior(go(a)),
        SetE::Boundary(a) => SetE::Boundary(go(a)),
        SetE::Exterior(a) => SetE::Exterior(go(a)),
        s => s,
    }
}

/// 番号の範囲つきの、値の族の名前か
fn ranged(defs: &Defs, name: &str) -> bool {
    !super::index_rows::ranged_bodies(defs, name).is_empty()
}

/// 番号が動く項 `名前_(式)` の、動く文字を集める
fn letters(defs: &Defs, point: &Expr, cond: &Formula) -> Vec<String> {
    let params = crate::expand::sliders();
    let found = std::cell::RefCell::new(Vec::new());
    let see = |e: &Expr| {
        if let Expr::Index { name, index } = e {
            if defs.seq(name).is_some() || ranged(defs, name) {
                let mut v = Vec::new();
                index.collect_vars(&mut v);
                let mut out = found.borrow_mut();
                for n in v {
                    if !params.contains_key(&n) && !out.contains(&n) {
                        out.push(n);
                    }
                }
            }
        }
        None
    };
    point.rewrite(&see);
    cond.rewrite_exprs(&see);
    found.into_inner()
}

/// 項を使う {要素 ∣ 条件} を、項を使わない集合に（使っていない・決まらないものは None）
fn builder(defs: &Defs, point: &Expr, cond: &Formula) -> Option<SetE> {
    let moving = letters(defs, point, cond);
    if moving.is_empty() {
        return None;
    }
    let mut parts = Vec::new();
    crate::relation::conjuncts(cond, &mut parts);
    for n in &moving {
        let own = |f: &Formula| matches!(f, Formula::In(Expr::Var(v), SetE::Numbers('ℕ' | 'ℤ') | SetE::Finite(_)) if v == n);
        if !parts.iter().any(own) {
            parts.insert(0, Formula::In(Expr::Var(n.clone()), SetE::Numbers('ℤ')));
        }
    }
    let cond = if parts.len() == 1 { parts.swap_remove(0) } else { Formula::And(parts) };
    // 番号の式で決まる数列は、右辺に置き換える（右辺がほかの数列を使ってもよい）
    let (mut p, mut c) = (point.clone(), cond.clone());
    for _ in 0..8 {
        let explicit = |e: &Expr| {
            let Expr::Index { name, index } = e else { return None };
            let (var, body) = defs.seq(name)?.explicit()?;
            Some(body.substitute(&|n| (n == var).then(|| (**index).clone())))
        };
        (p, c) = (p.rewrite(&explicit), c.rewrite_exprs(&explicit));
        if letters(defs, &p, &c).is_empty() {
            return Some(SetE::Builder { point: p, cond: Box::new(c) });
        }
    }
    listed(defs, point, &cond, &moving)
}

/// 漸化式の数列: 番号を並べて、項の値の有限集合に
fn listed(defs: &Defs, point: &Expr, cond: &Formula, moving: &[String]) -> Option<SetE> {
    let [n] = moving else { return None };
    let params = crate::expand::sliders();
    // 座標が残る点 (x, a_n) は、値の並びにならない。項を x の式のまま展開すると、番号が大きいとき式が倍々に大きくなるので、先に止める
    let mut free = Vec::new();
    point.collect_vars(&mut free);
    if free.iter().any(|v| v != n && !params.contains_key(v) && defs.get(v).is_none()) {
        return None;
    }
    // 番号の範囲つきの族は、範囲の外の番号に値が無い（要素を抜かした集合を答えない）
    let limited = std::cell::Cell::new(false);
    point.rewrite(&|e: &Expr| {
        limited.set(limited.get() || matches!(e, Expr::Index { name, .. } if ranged(defs, name)));
        None
    });
    let mut x = Expander::new(defs, &params);
    let names = [n.clone()];
    let at = |k: f64| point.substitute(&|v| (v == n).then_some(Expr::Num(k)));
    let value = |k: f64| {
        let saved = crate::expand::begin_watch();
        let v = crate::expand::expand(&at(k), &params).ok().filter(|e| crate::logic::components(e).iter().all(|c| crate::eval::Program::compile_with(c, &[], &params).is_ok()));
        crate::expand::end_watch(saved);
        v
    };
    let (ks, whole) = match x.enumerate(&names, cond) {
        Ok(v) => (v, true),
        // 番号に終わりが無い: 初項から [`TERMS`] 個まで。初項は、項の値がある最も小さい番号
        Err(_) if limited.get() => return None,
        Err(_) => {
            let first = (-2..=20).map(f64::from).find(|k| value(*k).is_some())?;
            let chain = |k: f64, rel| Formula::Chain(Chain { exprs: vec![Expr::Var(n.clone()), Expr::Num(k)], rels: vec![rel], pos: vec![0, 0] });
            let some = Formula::And(vec![cond.clone(), chain(first, Rel::Ge), chain(first + TERMS as f64 - 1.0, Rel::Le)]);
            (x.enumerate(&names, &some).ok()?, false)
        }
    };
    let mut items: Vec<Expr> = Vec::new();
    for k in ks.iter().filter_map(|k| k.first()) {
        let Some(v) = value(*k) else {
            if limited.get() {
                return crate::expand::expand(&at(*k), &params).err().map(|e| crate::expand::cycles::broken(&e));
            }
            continue;
        };
        if !items.contains(&v) {
            items.push(v);
        }
    }
    if !whole {
        crate::expand::add_note(&format!("漸化式の項は、はじめの {TERMS} 個まで並べました"));
    }
    if items.is_empty() {
        // 番号はあるのに値が 1 つも無い（初めの値を決めていない）: 空集合ではないので、項を引く所の誤りに任せる
        return ks.is_empty().then_some(SetE::Empty);
    }
    // 行の全体でも点として描くように、{p ∣ p ∈ {…}} の形で渡す
    let size = if let Some(Expr::Tuple(v)) = items.first() { v.len() } else { 1 };
    let vars: Vec<Expr> = (0..size).map(|k| Expr::Var(format!("p{}", k + 1))).collect();
    let point = if let [v] = vars.as_slice() { v.clone() } else { Expr::Tuple(vars) };
    Some(SetE::Builder { point: point.clone(), cond: Box::new(Formula::In(point, SetE::Finite(items))) })
}
