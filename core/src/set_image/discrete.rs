//! 有限集合と、有限の整数の範囲の入力（文書 26 の SN9）。
//!
//! - 入力が全部有限なら、選言標準形にせずに入力の組を数え上げ、条件の成り立つ組の点を並べる（[`Found::Plot`]）。
//!   組の数に上限は無く、[`MEMBERS_BUDGET_MS`] で区切って、どこまで調べたかを説明に書く
//! - 一部だけが有限なら、有限の側だけの条件で組を選び、組ごとに枝を分けて今までの道へ渡す（[`Found::Branches`]・[`Found::Plot`]）
//!
//! 条件と点は、分数で書ける間は分数のまま計算する（[`super::fraction`]）。同じ値の点は 1 つにする: 分数どうしは分数で比べ、√ や三角関数の値は、
//! 近い組だけを厳密値の道の高い精度の差で確かめる（√2·√3 と √6 は同じ点、10⁻¹² だけ離れた 2 つの分数は別の点）。

use std::collections::{HashMap, HashSet};

use super::fraction::{Node, Range, Value, Q};
use crate::equation::{Plot, Space};
use crate::eval::{Params, Program, ProgramSet};
use crate::functions::Func;
use crate::logic::{Lit, Op};
use crate::parser::{BinOp, Chain, Constant, Expr, Formula, Rel, SetE};
use crate::relation::finite::MEMBERS_BUDGET_MS;
use crate::timing::{count_text, now_ms};

/// まとめて計算する組の数
const BLOCK: usize = 4096;
/// 定義を開く深さ
const DEPTH: usize = 16;
/// 整数の範囲の端として調べる大きさ（2⁶¹。2 つの差が i64 に収まる）
const FAR: i64 = 1 << 61;
/// 値の計算に使う厳密値の道の仕事の量（1 つの差）
const WORK: u64 = 20_000;

pub(super) enum Found {
    /// この道では描かない
    No,
    Plot(Box<Plot>),
    /// 今までの道に渡す条件（選言標準形。有限の側の組ごとに「入力 = 値」が入る）
    Branches(Vec<Vec<Lit>>),
}

/// 有限の入力があれば、数え上げるか枝に分ける。`names` は要素と条件の名前（スライダーを除く）
pub(super) fn find(items: &[Expr], cond: &Formula, plane: bool, params: &Params, space: &Space) -> Result<Found, String> {
    if space.coord_names.is_some() || space.complex_coords || space.surface.is_some() || items.iter().any(|e| matches!(e, Expr::List(..) | Expr::Tuple(_))) {
        return Ok(Found::No);
    }
    let start = now_ms();
    let Some(plan) = Plan::new(items, cond, params, 0) else { return Ok(Found::No) };
    if plan.factors.is_empty() {
        return Ok(Found::No);
    }
    if plan.rest.is_empty() && plan.free.is_empty() {
        // 整数の範囲の番号 1 つだけの点の列は、集積点と「項の数」のある今までの道
        if matches!(plan.factors.as_slice(), [Factor { rows: Rows::Whole(..), .. }]) && plan.names.len() == 1 {
            return Ok(Found::No);
        }
        let Some(all) = plan.search(items, params, start)? else { return Ok(Found::No) };
        return Ok(Found::Plot(Box::new(points(&all, items.len(), plane, space))));
    }
    // 有限の側の組（要素は計算しない）
    let Some(all) = plan.search(&[], params, start)? else { return Ok(Found::No) };
    let small = plan.names.len() <= 3;
    if (small && all.found.len() <= crate::logic::MAX_CLAUSES) || items.len() == 1 {
        if !small {
            return Ok(Found::No);
        }
        let coords = Space::standard().shown();
        let mut out = Vec::new();
        for p in &all.found {
            let at = plan.values(p);
            let fixed = |v: usize| Lit { l: Expr::Var(plan.names[v].clone()), op: Op::Eq, r: at[v].clone().unwrap_or(Expr::Num(0.0)) };
            let rest = plan.rest_at(&at);
            for c in crate::logic::clauses(&rest, &coords, &crate::expand::set_def)? {
                out.push((0..at.len()).filter(|&v| at[v].is_some()).map(fixed).chain(c).collect());
            }
        }
        all.note();
        return Ok(Found::Branches(out));
    }
    // 組が多い・入力が 4 つ以上: 組ごとに値を入れた像集合にする
    let mut plots = Vec::new();
    for (k, p) in all.found.iter().enumerate() {
        if k > 0 && now_ms() - start > 2.0 * MEMBERS_BUDGET_MS {
            crate::expand::add_note(&format!("有限の入力の組 {} 個のうち、{} 個までを描いた", count_text(all.found.len() as f64), count_text(k as f64)));
            break;
        }
        let at = plan.values(p);
        let put = |n: &str| plan.names.iter().position(|m| m == n).and_then(|v| at[v].clone());
        let point = Expr::Tuple(items.iter().map(|e| e.substitute(&put)).collect());
        plots.push(super::compile(&point, &plan.rest_at(&at), params, space)?);
    }
    all.note();
    Ok(Found::Plot(Box::new(Plot::Multi(plots))))
}

/// 入力 `name` に `values`（違う値の並び）を順に入れた像の点（値の番号と場所）。条件の成り立つものだけで、同じ点は初めの 1 つ。
/// 調べられない条件なら `None`（[`super::rational`]）
#[allow(clippy::type_complexity)]
pub(super) fn listed(items: &[Expr], name: &str, values: Vec<Expr>, rest: &[Formula], params: &Params) -> Result<Option<Vec<(usize, Vec<f64>)>>, String> {
    let mut conds = vec![Formula::In(Expr::Var(name.into()), SetE::Finite(values))];
    conds.extend_from_slice(rest);
    let Some(plan) = Plan::new(items, &Formula::And(conds), params, 0) else { return Ok(None) };
    if !plan.rest.is_empty() || !plan.free.is_empty() || plan.names != [name] {
        return Ok(None);
    }
    let Some(all) = plan.search(items, params, now_ms())? else { return Ok(None) };
    all.note();
    Ok(Some(all.found.into_iter().map(|p| (p.rows[0] as usize, p.at)).collect()))
}

/// 数え上げた点の図。同じ点は 1 つにする
fn points(all: &Search, arity: usize, plane: bool, space: &Space) -> Plot {
    let on = if plane { "複素平面・" } else if arity == 1 { "数直線・" } else { "" };
    let label = format!("像集合（{on}入力 {} 組 → 点 {} 個）", count_text(all.inputs as f64), count_text(all.found.len() as f64));
    all.note();
    dots(all.found.iter().map(|p| p.at.as_slice()), label, space)
}

/// 点の並びの図
pub(crate) fn dots<'a>(at: impl Iterator<Item = &'a [f64]>, label: String, space: &Space) -> Plot {
    let rows = space.view_rows();
    let place = |p: &[f64]| rows.each_ref().map(|(c, k)| c + k.iter().zip(p).map(|(k, v)| if *k == 0.0 { 0.0 } else { k * v }).sum::<f64>());
    Plot::ComplexPlane { inner: Box::new(Plot::Points { points: at.map(place).collect(), line: false, sequence: None }), label }
}

/// 有限の入力の値
#[derive(Debug, Clone)]
struct Given {
    e: Expr,
    q: Option<Q>,
    f: f64,
}

impl Given {
    fn new(e: Expr, params: &Params) -> Option<Given> {
        let e = crate::expand::expand(&e, params).ok()?;
        let q = match Node::new(&e, &[], params).value(&[]) {
            Value::Exact(q) => Some(q),
            Value::Undefined => return None,
            Value::Unknown => None,
        };
        let f = match q {
            Some(q) => {
                note_params(&e, params);
                q.to_f64()
            }
            None => crate::expand::numbers(std::slice::from_ref(&e), params)?[0],
        };
        Some(Given { e, q, f })
    }

    fn whole(k: i64) -> Given {
        Given { e: Expr::Num(k as f64), q: Some(Q::int(k)), f: k as f64 }
    }

    fn same(&self, o: &Given) -> bool {
        match (self.q, o.q) {
            (Some(a), Some(b)) => a == b,
            (None, None) => self.f == o.f && self.e == o.e,
            _ => false,
        }
    }
}

/// 式の中のスライダーを「使った」に数える
fn note_params(e: &Expr, params: &Params) {
    let mut names = Vec::new();
    e.collect_vars(&mut names);
    names.retain(|n| params.contains_key(n));
    crate::expand::note_params(&names);
}

/// まとめて動く入力（1 つか、組の所属で宣言した 2 つ以上）
struct Factor {
    vars: Vec<usize>,
    rows: Rows,
}

enum Rows {
    List(Vec<Vec<Given>>),
    /// 整数の範囲
    Whole(i64, i64),
}

impl Factor {
    fn len(&self) -> u64 {
        match &self.rows {
            Rows::List(v) => v.len() as u64,
            Rows::Whole(a, b) => if b >= a { a.abs_diff(*b) + 1 } else { 0 },
        }
    }

    fn at(&self, k: u64, slot: usize) -> Given {
        match &self.rows {
            Rows::List(v) => v[k as usize][slot].clone(),
            Rows::Whole(a, _) => Given::whole(a.wrapping_add_unsigned(k)),
        }
    }
}

/// 原子の条件
struct Atom {
    test: Test,
    l: Node,
    r: Node,
    le: Expr,
    re: Expr,
    progs: ProgramSet,
}

#[derive(Clone, Copy, PartialEq)]
enum Test {
    Compare(Op),
    /// 左辺が整数か（偽なら、整数でないか）
    Integer(bool),
}

/// 否定を原子まで下ろした条件
#[derive(Debug, Clone)]
enum Tree {
    True,
    False,
    And(Vec<Tree>),
    Or(Vec<Tree>),
    Atom(usize),
}

/// 入力の分け方と条件
struct Plan {
    names: Vec<String>,
    factors: Vec<Factor>,
    atoms: Vec<Atom>,
    /// 有限の入力だけの条件（因子の何番目までが決まれば調べられるか, 条件）
    checks: Vec<(usize, Tree)>,
    /// 有限でない入力のある条件と、有限でない入力
    rest: Vec<Formula>,
    free: Vec<usize>,
    params: Params,
    depth: usize,
}

impl Plan {
    fn new(items: &[Expr], cond: &Formula, params: &Params, depth: usize) -> Option<Plan> {
        if depth > DEPTH {
            return None;
        }
        let mut conds = Vec::new();
        conjuncts(cond, &mut conds, 0);
        // 初めに、有限の宣言が 1 つも無い行（ほとんどの行）を早く返す
        if !conds.iter().any(|c| matches!(c, Formula::In(..))) {
            return None;
        }
        let mut names = Vec::new();
        items.iter().for_each(|e| e.collect_vars(&mut names));
        conds.iter().for_each(|c| c.collect_vars(&mut names));
        names.retain(|n| !params.contains_key(n) && crate::expand::expand(&Expr::Var(n.clone()), params).is_ok_and(|e| e == Expr::Var(n.clone())));
        let index = |e: &Expr| if let Expr::Var(v) = e { names.iter().position(|n| n == v) } else { None };
        let mut taken = vec![false; names.len()];
        let mut factors = Vec::new();
        // 並べた集合（組の所属も）
        conds.retain(|c| {
            let Formula::In(p, s) = c else { return true };
            let vars: Option<Vec<usize>> = match p {
                Expr::Tuple(v) => v.iter().map(index).collect(),
                e => index(e).map(|v| vec![v]),
            };
            let Some(vars) = vars.filter(|v| v.iter().enumerate().all(|(k, i)| !taken[*i] && !v[..k].contains(i))) else { return true };
            let Some(rows) = rows(s, vars.len(), params, depth) else { return true };
            vars.iter().for_each(|&v| taken[v] = true);
            factors.push(Factor { vars, rows: Rows::List(rows) });
            false
        });
        // 整数
        let mut whole = Vec::new();
        conds.retain(|c| match c {
            Formula::In(p, SetE::Numbers('ℤ')) => match index(p) {
                Some(v) if !taken[v] => {
                    if !whole.contains(&v) {
                        whole.push(v);
                    }
                    false
                }
                _ => true,
            },
            _ => true,
        });
        if factors.is_empty() && whole.is_empty() {
            return None;
        }
        let mut plan = Plan { names, factors, atoms: Vec::new(), checks: Vec::new(), rest: Vec::new(), free: Vec::new(), params: params.clone(), depth };
        let uses = |c: &Formula| {
            let mut used = Vec::new();
            c.collect_vars(&mut used);
            used.iter().filter_map(|n| plan.names.iter().position(|m| m == n)).collect::<Vec<_>>()
        };
        let vars: Vec<Vec<usize>> = conds.iter().map(uses).collect();
        // 整数だけの名前と並べた集合の名前だけの条件から、整数の範囲を決める
        let finite = |v: &usize| taken[*v] || whole.contains(v);
        let mut trees: Vec<(Vec<usize>, Tree, Formula)> = Vec::new();
        for (c, v) in conds.into_iter().zip(vars) {
            if v.iter().all(finite) {
                let tree = plan.tree(&c, false, 0)?;
                trees.push((v, tree, c));
            } else {
                plan.rest.push(c);
            }
        }
        let mut at: Vec<Range> = vec![(f64::NEG_INFINITY, f64::INFINITY); plan.names.len()];
        for f in &plan.factors {
            for (slot, &v) in f.vars.iter().enumerate() {
                if let Rows::List(rows) = &f.rows {
                    let fold = |pick: fn(f64, f64) -> f64, from: f64| rows.iter().map(|r| r[slot].f).fold(from, pick);
                    let (lo, hi) = (fold(f64::min, f64::INFINITY), fold(f64::max, f64::NEG_INFINITY));
                    at[v] = if rows.is_empty() { (0.0, 0.0) } else { (lo, hi) };
                }
            }
        }
        plan.bound(&whole, &trees, &mut at);
        for &v in &whole {
            if at[v].0.is_finite() && at[v].1.is_finite() {
                plan.factors.push(Factor { vars: vec![v], rows: Rows::Whole(at[v].0 as i64, at[v].1 as i64) });
            } else {
                // 端の無い整数は、有限でない入力
                plan.rest.push(Formula::In(Expr::Var(plan.names[v].clone()), SetE::Numbers('ℤ')));
                plan.free.push(v);
            }
        }
        // 名前の出てくる順に動かす
        plan.factors.sort_by_key(|f| f.vars.iter().min().copied());
        for (v, tree, c) in trees {
            if v.iter().any(|v| plan.free.contains(v)) {
                plan.rest.push(c);
            } else {
                let last = v.iter().filter_map(|v| plan.factors.iter().position(|f| f.vars.contains(v))).max().unwrap_or(0);
                plan.checks.push((last, tree));
            }
        }
        plan.free.extend((0..plan.names.len()).filter(|v| !taken[*v] && !whole.contains(v)));
        Some(plan)
    }

    /// 整数の名前の範囲を、条件が成り立ちえない所を外して縮める
    fn bound(&self, whole: &[usize], trees: &[(Vec<usize>, Tree, Formula)], at: &mut [Range]) {
        let impossible = |at: &[Range]| trees.iter().any(|t| self.impossible(&t.1, at));
        for _ in 0..8 {
            let before = at.to_vec();
            for &v in whole {
                let old = at[v];
                // 上の端: [r, 上の端] で成り立ちえない最小の r の手前。下の端も同じ
                let mut over = |r: i64| {
                    at[v] = (r as f64, old.1);
                    r as f64 > old.1 || impossible(at)
                };
                let hi = least(&mut over).map_or(old.1, |r| old.1.min(r as f64 - 1.0));
                let mut under = |r: i64| {
                    at[v] = (old.0, -(r as f64));
                    -(r as f64) < old.0 || impossible(at)
                };
                let lo = least(&mut under).map_or(old.0, |r| old.0.max(1.0 - r as f64));
                at[v] = (lo, hi);
                if lo > hi {
                    // 空。ほかの名前の範囲も、もう縮めなくてよい
                    at[v] = (1.0, 0.0);
                    whole.iter().filter(|&&w| w != v && !(at[w].0.is_finite() && at[w].1.is_finite())).copied().collect::<Vec<_>>().into_iter().for_each(|w| at[w] = (0.0, 0.0));
                    return;
                }
            }
            if *at == *before {
                break;
            }
        }
    }

    fn impossible(&self, t: &Tree, at: &[Range]) -> bool {
        match t {
            Tree::True => false,
            Tree::False => true,
            Tree::And(v) => v.iter().any(|t| self.impossible(t, at)),
            Tree::Or(v) => v.iter().all(|t| self.impossible(t, at)),
            Tree::Atom(k) => {
                let a = &self.atoms[*k];
                let (l, r) = (a.l.range(at), a.r.range(at));
                match a.test {
                    Test::Compare(Op::Lt) => l.0 >= r.1,
                    Test::Compare(Op::Le) => l.0 > r.1,
                    Test::Compare(Op::Eq) => l.0 > r.1 || l.1 < r.0,
                    _ => false,
                }
            }
        }
    }

    /// 条件を原子の木にする。この道で調べられない形があれば None
    fn tree(&mut self, f: &Formula, not: bool, depth: usize) -> Option<Tree> {
        if depth > 4 * DEPTH {
            return None;
        }
        let mut all = |v: &[&Formula], not: bool, or: bool| -> Option<Tree> {
            let v = v.iter().map(|g| self.tree(g, not, depth + 1)).collect::<Option<Vec<_>>>()?;
            Some(if or { Tree::Or(v) } else { Tree::And(v) })
        };
        Some(match f {
            Formula::True | Formula::False => if matches!(f, Formula::True) != not { Tree::True } else { Tree::False },
            Formula::Not(a) => self.tree(a, !not, depth + 1)?,
            Formula::And(v) => all(&v.iter().collect::<Vec<_>>(), not, not)?,
            Formula::Or(v) => all(&v.iter().collect::<Vec<_>>(), not, !not)?,
            Formula::Implies(a, b) => {
                let v = vec![self.tree(a, !not, depth + 1)?, self.tree(b, not, depth + 1)?];
                if not { Tree::And(v) } else { Tree::Or(v) }
            }
            Formula::Nand(a, b) => all(&[a, b], !not, !not)?,
            Formula::Nor(a, b) => all(&[a, b], !not, not)?,
            Formula::Xor(a, b) | Formula::Iff(a, b) => {
                let same = matches!(f, Formula::Iff(..)) != not;
                let mut both = |x: bool, y: bool| Some(Tree::And(vec![self.tree(a, x, depth + 1)?, self.tree(b, y, depth + 1)?]));
                Tree::Or(vec![both(false, !same)?, both(true, same)?])
            }
            Formula::Chain(c) => {
                let mut v = Vec::new();
                for (pair, rel) in c.exprs.windows(2).zip(&c.rels) {
                    v.push(self.compare(&pair[0], *rel, &pair[1], not)?);
                }
                if not { Tree::Or(v) } else { Tree::And(v) }
            }
            Formula::Ne(a, b) => self.compare(a, Rel::Eq, b, !not)?,
            Formula::In(p, s) => self.belongs(p, s, not, depth + 1)?,
            Formula::Set(_) | Formula::Big { .. } | Formula::Quant { .. } => return None,
        })
    }

    fn belongs(&mut self, p: &Expr, s: &SetE, not: bool, depth: usize) -> Option<Tree> {
        let of = |me: &mut Plan, s: &SetE, not: bool| me.belongs(p, s, not, depth + 1);
        if depth > 4 * DEPTH {
            return None;
        }
        Some(match s {
            SetE::Named(n) => of(self, &crate::expand::set_def(n)?, not)?,
            SetE::Empty => if not { Tree::True } else { Tree::False },
            SetE::Union(a, b) | SetE::Inter(a, b) => {
                let v = vec![of(self, a, not)?, of(self, b, not)?];
                if matches!(s, SetE::Union(..)) != not { Tree::Or(v) } else { Tree::And(v) }
            }
            SetE::Diff(a, b) => {
                let v = vec![of(self, a, not)?, of(self, b, !not)?];
                if not { Tree::Or(v) } else { Tree::And(v) }
            }
            SetE::Complement(a) => of(self, a, !not)?,
            SetE::Numbers(c @ ('ℤ' | 'ℕ')) if !matches!(p, Expr::Tuple(_)) => {
                let whole = self.atom(Test::Integer(!not), p.clone(), Expr::Num(0.0))?;
                if *c == 'ℤ' {
                    whole
                } else {
                    let from = self.compare(p, Rel::Ge, &Expr::Num(1.0), not)?;
                    if not { Tree::Or(vec![whole, from]) } else { Tree::And(vec![whole, from]) }
                }
            }
            SetE::Product(parts) => match p {
                Expr::Tuple(items) if items.len() == parts.len() => {
                    let v = items.iter().zip(parts).map(|(p, s)| self.belongs(p, s, not, depth + 1)).collect::<Option<Vec<_>>>()?;
                    if not { Tree::Or(v) } else { Tree::And(v) }
                }
                _ => return None,
            },
            _ => match crate::logic::member(p, s, &crate::expand::set_def) {
                Ok(f) => self.tree(&f, not, depth + 1)?,
                // 逆に解けない像でも、有限なら並べて比べる
                Err(_) => {
                    let k = if let Expr::Tuple(v) = p { v.len() } else { 1 };
                    let list = rows(s, k, &self.params, self.depth + 1)?;
                    let point = |r: Vec<Given>| if r.len() == 1 { r[0].e.clone() } else { Expr::Tuple(r.into_iter().map(|g| g.e).collect()) };
                    let f = crate::logic::member(p, &SetE::Finite(list.into_iter().map(point).collect()), &crate::expand::set_def).ok()?;
                    self.tree(&f, not, depth + 1)?
                }
            },
        })
    }

    /// `a rel b`（`not` ならその否定）。点どうしの = と ≠ は成分ごと
    fn compare(&mut self, a: &Expr, rel: Rel, b: &Expr, not: bool) -> Option<Tree> {
        let (a, b) = (crate::expand::expand(a, &self.params).ok()?, crate::expand::expand(b, &self.params).ok()?);
        if let (Expr::Tuple(x), Expr::Tuple(y)) = (&a, &b) {
            if rel != Rel::Eq || x.len() != y.len() {
                return None;
            }
            let v = x.iter().zip(y).map(|(a, b)| self.compare(a, rel, b, not)).collect::<Option<Vec<_>>>()?;
            return Some(if not { Tree::Or(v) } else { Tree::And(v) });
        }
        let (op, swap) = match (rel, not) {
            (Rel::Eq, false) => (Op::Eq, false),
            (Rel::Eq, true) => (Op::Ne, false),
            (Rel::Lt, false) => (Op::Lt, false),
            (Rel::Le, false) => (Op::Le, false),
            (Rel::Gt, false) => (Op::Lt, true),
            (Rel::Ge, false) => (Op::Le, true),
            (Rel::Lt, true) => (Op::Le, true),
            (Rel::Le, true) => (Op::Lt, true),
            (Rel::Gt, true) => (Op::Le, false),
            (Rel::Ge, true) => (Op::Lt, false),
        };
        let (l, r) = if swap { (b, a) } else { (a, b) };
        self.atom(Test::Compare(op), l, r)
    }

    fn atom(&mut self, test: Test, l: Expr, r: Expr) -> Option<Tree> {
        let (le, re) = (crate::expand::expand(&l, &self.params).ok()?, crate::expand::expand(&r, &self.params).ok()?);
        // x ∈ ℤ を書き直した sin(πx) = 0 は、整数かどうかで調べる
        if let (Test::Compare(op @ (Op::Eq | Op::Ne)), Some(x), Expr::Num(z)) = (test, sine_of_pi(&le), &re) {
            if *z == 0.0 {
                return self.atom(Test::Integer(op == Op::Eq), x, Expr::Num(0.0));
            }
        }
        let vars: Vec<&str> = self.names.iter().map(String::as_str).collect();
        let progs = [&le, &re].map(|e| Program::compile_with(e, &vars, &self.params).ok());
        let [Some(a), Some(b)] = progs else { return None };
        [&a, &b].iter().for_each(|p| crate::expand::note_params(p.used_params()));
        let node = |e: &Expr| Node::new(e, &self.names, &self.params);
        self.atoms.push(Atom { test, l: node(&le), r: node(&re), progs: ProgramSet::new(&[a, b]), le, re });
        Some(Tree::Atom(self.atoms.len() - 1))
    }

    /// 組 `p` の、名前ごとの値（有限でない入力は None）
    fn values(&self, p: &Point) -> Vec<Option<Expr>> {
        let mut out = vec![None; self.names.len()];
        for (f, &k) in self.factors.iter().zip(p.rows.iter()) {
            f.vars.iter().enumerate().for_each(|(slot, &v)| out[v] = Some(f.at(k, slot).e));
        }
        out
    }

    /// 有限でない入力の条件に、組の値を入れたもの
    fn rest_at(&self, at: &[Option<Expr>]) -> Formula {
        let put = |n: &str| self.names.iter().position(|m| m == n).and_then(|v| at[v].clone());
        Formula::And(self.rest.iter().map(|c| crate::logic::substitute(c, &put)).collect())
    }

    /// 組を数え上げる。要素の式が計算できない形なら None
    fn search(&self, items: &[Expr], params: &Params, start: f64) -> Result<Option<Search>, String> {
        let vars: Vec<&str> = self.names.iter().map(String::as_str).collect();
        let progs = items.iter().map(|e| Program::compile_with(e, &vars, params)).collect::<Result<Vec<_>, _>>();
        let Ok(progs) = progs else { return Ok(None) };
        progs.iter().for_each(|p| crate::expand::note_params(p.used_params()));
        let total = self.factors.iter().fold(1.0, |n, f| n * f.len() as f64);
        let mut walk = Walk {
            plan: self,
            items,
            nodes: items.iter().map(|e| Node::new(e, &self.names, params)).collect(),
            set: (!progs.is_empty()).then(|| ProgramSet::new(&progs)),
            exact: precise::Precise::new(params),
            q: vec![None; self.names.len()],
            f: vec![0.0; self.names.len()],
            rows: vec![0; self.factors.len()],
            later: Vec::new(),
            block: Vec::new(),
            out: Search { found: Vec::new(), inputs: 0, total, seen: None, near: 0 },
            seen: HashSet::new(),
            deadline: start + MEMBERS_BUDGET_MS,
            steps: 0,
        };
        // 名前の無い条件（1 < 2）も、初めの因子で見る
        let done = self.factors.iter().all(|f| f.len() > 0) && !walk.go(0);
        walk.flush();
        if done {
            walk.out.seen = Some(walk.position());
        }
        if !items.is_empty() {
            walk.merge();
        }
        Ok(Some(walk.out))
    }
}

/// `over(r)` が真になる最小の整数 r（真になれば、大きい r でも真）。2⁶¹ でも偽なら None
fn least(over: &mut dyn FnMut(i64) -> bool) -> Option<i64> {
    if !over(FAR) {
        return None;
    }
    let (mut lo, mut hi) = (-FAR, FAR);
    if over(lo) {
        return Some(lo);
    }
    while hi - lo > 1 {
        let mid = lo + (hi - lo) / 2;
        if over(mid) { hi = mid } else { lo = mid }
    }
    Some(hi)
}

fn sine_of_pi(e: &Expr) -> Option<Expr> {
    let Expr::Call(Func::Sin, args) = e else { return None };
    match args.as_slice() {
        [Expr::Bin(BinOp::Mul, a, b)] if matches!(**a, Expr::Const(Constant::Pi)) => Some((**b).clone()),
        _ => None,
    }
}

/// 「かつ」で分けた条件。隣どうしの不等式も分け、集合の演算・条件で書いた集合の所属は開く
pub(super) fn conjuncts(f: &Formula, out: &mut Vec<Formula>, depth: usize) {
    match f {
        Formula::True => {}
        Formula::And(v) => v.iter().for_each(|g| conjuncts(g, out, depth)),
        Formula::Chain(c) if c.rels.len() > 1 => {
            for (pair, rel) in c.exprs.windows(2).zip(&c.rels) {
                out.push(Formula::Chain(Chain { exprs: pair.to_vec(), rels: vec![*rel], pos: vec![0; 2] }));
            }
        }
        Formula::In(p, s) if depth < DEPTH => {
            let same = |s: &SetE| Formula::In(p.clone(), s.clone());
            match (s, p) {
                (SetE::Named(n), _) => match crate::expand::set_def(n) {
                    Some(s) => conjuncts(&same(&s), out, depth + 1),
                    None => out.push(f.clone()),
                },
                (SetE::Inter(a, b), _) => [a, b].iter().for_each(|s| conjuncts(&same(s), out, depth + 1)),
                (SetE::Diff(a, b), _) => {
                    conjuncts(&same(a), out, depth + 1);
                    out.push(Formula::Not(Box::new(same(b))));
                }
                (SetE::Product(parts), Expr::Tuple(items)) if parts.len() == items.len() => {
                    items.iter().zip(parts).for_each(|(p, s)| conjuncts(&Formula::In(p.clone(), s.clone()), out, depth + 1));
                }
                (SetE::Numbers('ℕ'), e) if !matches!(e, Expr::Tuple(_)) => {
                    out.push(same(&SetE::Numbers('ℤ')));
                    out.push(Formula::Chain(Chain { exprs: vec![Expr::Num(1.0), p.clone()], rels: vec![Rel::Le], pos: vec![0; 2] }));
                }
                (SetE::Builder { point, .. }, _) if crate::bound::distinct_names(point).is_some() => {
                    match crate::logic::member(p, s, &crate::expand::set_def) {
                        Ok(g) => conjuncts(&g, out, depth + 1),
                        Err(_) => out.push(f.clone()),
                    }
                }
                _ => out.push(f.clone()),
            }
        }
        _ => out.push(f.clone()),
    }
}

/// 要素を並べられる集合の要素（成分が `k` 個）。並べられなければ None
fn rows(s: &SetE, k: usize, params: &Params, depth: usize) -> Option<Vec<Vec<Given>>> {
    if depth > DEPTH {
        return None;
    }
    let of = |s: &SetE| rows(s, k, params, depth + 1);
    let same = |a: &[Given], b: &[Given]| a.iter().zip(b).all(|(a, b)| a.same(b));
    // 集合の演算は、分数で決まる要素だけ
    let sure = |v: &[Vec<Given>]| v.iter().flatten().all(|g| g.q.is_some());
    let list = match s {
        SetE::Empty => Vec::new(),
        SetE::Named(n) => of(&crate::expand::set_def(n)?)?,
        SetE::Finite(items) => items
            .iter()
            .map(|e| match crate::expand::expand(e, params).ok()? {
                Expr::Tuple(v) if v.len() == k => v.into_iter().map(|e| Given::new(e, params)).collect(),
                Expr::Tuple(_) => None,
                _ if k != 1 => None,
                e => Given::new(e, params).map(|g| vec![g]),
            })
            .collect::<Option<Vec<_>>>()?,
        SetE::Union(a, b) => {
            let mut v = of(a)?;
            v.extend(of(b)?);
            v
        }
        SetE::Inter(a, b) | SetE::Diff(a, b) => {
            let (x, y) = (of(a)?, of(b)?);
            if !sure(&x) || !sure(&y) {
                return None;
            }
            let keep = matches!(s, SetE::Inter(..));
            x.into_iter().filter(|p| y.iter().any(|q| same(p, q)) == keep).collect()
        }
        SetE::Builder { point, cond } => {
            let items = match crate::expand::expand(point, params).ok()? {
                Expr::Tuple(v) => v,
                e => vec![e],
            };
            if items.len() != k {
                return None;
            }
            let cond = crate::expand::expand_big(cond, params).ok()?;
            let plan = Plan::new(&items, &cond, params, depth + 1)?;
            if !plan.rest.is_empty() || !plan.free.is_empty() {
                return None;
            }
            let all = plan.search(&items, params, now_ms()).ok()??;
            if all.seen.is_some() {
                return None;
            }
            let given = |p: &Point| {
                let at = plan.values(p);
                let put = |n: &str| plan.names.iter().position(|m| m == n).and_then(|v| at[v].clone());
                items.iter().enumerate().map(|(c, e)| Given { e: e.substitute(&put), q: p.q[c], f: p.at[c] }).collect::<Vec<_>>()
            };
            return Some(all.found.iter().map(given).collect());
        }
        _ => return None,
    };
    // 同じ要素は 1 つ
    let mut seen = HashSet::new();
    let key = |r: &[Given]| r.iter().map(|g| (g.q, if g.q.is_some() { 0 } else { g.f.to_bits() })).collect::<Vec<_>>();
    Some(list.into_iter().filter(|r| seen.insert(key(r))).collect())
}

/// 条件の成り立つ組と、その点
struct Point {
    /// 因子ごとの番号
    rows: Box<[u64]>,
    at: Vec<f64>,
    q: Vec<Option<Q>>,
}

/// 数え上げの結果
struct Search {
    found: Vec<Point>,
    /// 点のある組の数（同じ点をまとめる前）
    inputs: usize,
    /// 全部の組の数と、時間で止めたときの、調べた組の数
    total: f64,
    seen: Option<f64>,
    /// = か < かを決められず、= とみなした組の数
    near: usize,
}

impl Search {
    fn note(&self) {
        if let Some(seen) = self.seen {
            let secs = MEMBERS_BUDGET_MS / 1000.0;
            crate::expand::add_note(&format!("全部の組 {} 個のうち、{secs} 秒で調べた {} 個まで。残りは描いていない", count_text(self.total), count_text(seen)));
        }
        if self.near > 0 {
            crate::expand::add_note(&format!("等しいかどうかを決められない組 {} 個は、等しいとみなした", count_text(self.near as f64)));
        }
    }
}

struct Walk<'a> {
    plan: &'a Plan,
    items: &'a [Expr],
    nodes: Vec<Node>,
    set: Option<ProgramSet>,
    exact: precise::Precise,
    q: Vec<Option<Q>>,
    f: Vec<f64>,
    rows: Vec<u64>,
    /// 分数では決まらず、組が決まってから数で調べる条件
    later: Vec<usize>,
    /// (因子の番号, 名前ごとの値, 後で調べる条件)
    block: Vec<(Box<[u64]>, Vec<f64>, Vec<usize>, Vec<Value>)>,
    out: Search,
    /// 今までに出た点
    seen: HashSet<Vec<(Option<Q>, u64)>>,
    deadline: f64,
    steps: u64,
}

impl Walk<'_> {
    /// `depth` 番目の因子から動かす。時間切れなら false
    fn go(&mut self, depth: usize) -> bool {
        let plan = self.plan;
        let Some(f) = plan.factors.get(depth) else {
            let values: Vec<Value> = self.nodes.iter().map(|n| n.value(&self.q)).collect();
            if !values.contains(&Value::Undefined) {
                self.block.push((self.rows.clone().into(), self.f.clone(), self.later.clone(), values));
                if self.block.len() >= BLOCK {
                    self.flush();
                }
            }
            return true;
        };
        for k in 0..f.len() {
            self.rows[depth] = k;
            for (slot, &v) in f.vars.iter().enumerate() {
                (self.q[v], self.f[v]) = match &f.rows {
                    Rows::List(rows) => (rows[k as usize][slot].q, rows[k as usize][slot].f),
                    Rows::Whole(a, _) => {
                        let n = a.wrapping_add_unsigned(k);
                        (Some(Q::int(n)), n as f64)
                    }
                };
            }
            self.steps += 1;
            if self.steps.is_multiple_of(BLOCK as u64) && now_ms() > self.deadline {
                return false;
            }
            let kept = self.later.len();
            let mut ok = true;
            for (n, (last, tree)) in plan.checks.iter().enumerate() {
                if *last == depth {
                    match self.truth(tree) {
                        Some(true) => {}
                        Some(false) => {
                            ok = false;
                            break;
                        }
                        None => self.later.push(n),
                    }
                }
            }
            let going = !ok || self.go(depth + 1);
            self.later.truncate(kept);
            if !going {
                return false;
            }
        }
        true
    }

    /// 調べ終えた組の数（後ろの因子ほど速く動く）
    fn position(&self) -> f64 {
        self.plan.factors.iter().zip(&self.rows).fold(0.0, |n, (f, &k)| n * f.len() as f64 + k as f64)
    }

    /// 分数だけで決まる条件の真偽。値の無い条件は成り立たない（否定は原子に入れてある）
    fn truth(&self, t: &Tree) -> Option<bool> {
        logic(t, &mut |k| {
            let a = &self.plan.atoms[k];
            let l = a.l.value(&self.q);
            let (l, r) = match (l, if matches!(a.test, Test::Integer(_)) { l } else { a.r.value(&self.q) }) {
                (Value::Undefined, _) | (_, Value::Undefined) => return Some(false),
                (Value::Exact(l), Value::Exact(r)) => (l, r),
                _ => return None,
            };
            match a.test {
                Test::Integer(yes) => Some(l.is_integer() == yes),
                Test::Compare(Op::Eq) => Some(l == r),
                Test::Compare(Op::Ne) => Some(l != r),
                Test::Compare(op) => l.cmp(r).map(|o| holds(op, o)),
            }
        })
    }

    /// たまった組の、数で調べる条件と点を計算する
    fn flush(&mut self) {
        let block = std::mem::take(&mut self.block);
        let plan = self.plan;
        let n = block.len();
        let need = block.iter().any(|b| !b.2.is_empty() || b.3.contains(&Value::Unknown));
        let cols: Vec<Vec<f64>> = if need { (0..plan.names.len()).map(|v| block.iter().map(|b| b.1[v]).collect()).collect() } else { Vec::new() };
        let cols: Vec<&[f64]> = cols.iter().map(Vec::as_slice).collect();
        let mut values = Vec::new();
        if let (true, Some(set)) = (need, &self.set) {
            set.eval_points(&cols, n, &mut values);
        }
        // 使う原子だけ、全部の組の左辺と右辺
        let mut sides: HashMap<usize, Vec<f64>> = HashMap::new();
        for (i, (rows, f, later, exact)) in block.iter().enumerate() {
            let ok = later.iter().all(|&c| {
                let mut test = |k: usize| {
                    let v = sides.entry(k).or_insert_with(|| {
                        let mut out = Vec::new();
                        plan.atoms[k].progs.eval_points(&cols, n, &mut out);
                        out
                    });
                    Some(self.exact.test(plan, &plan.atoms[k], (v[2 * i], v[2 * i + 1]), rows, f, self.deadline, &mut self.out.near))
                };
                logic(&plan.checks[c].1, &mut test) == Some(true)
            });
            if !ok {
                continue;
            }
            let d = self.items.len();
            let mut at = Vec::with_capacity(d);
            let mut q = Vec::with_capacity(d);
            for (c, v) in exact.iter().enumerate() {
                let known = if let Value::Exact(q) = v { Some(*q) } else { None };
                at.push(known.map_or_else(|| values[i * d + c], Q::to_f64));
                q.push(known);
            }
            if at.iter().all(|v| v.is_finite()) {
                self.out.inputs += 1;
                // 分数どうし・ビットまで同じ値の点は、ここで 1 つにする（初めに出てきたものを残す）
                let key = q.iter().zip(&at).map(|(q, v)| (*q, if q.is_some() { 0 } else { (v + 0.0f64).to_bits() })).collect::<Vec<_>>();
                if d == 0 || self.seen.insert(key) {
                    self.out.found.push(Point { rows: rows.clone(), at, q });
                }
            }
        }
    }

    /// 分数でない値で同じ点を 1 つにする（初めに出てきたものを残す）
    fn merge(&mut self) {
        if self.out.found.iter().all(|p| p.q.iter().all(Option::is_some)) {
            return;
        }
        // 近い点だけを、升目で探して確かめる
        let size = self.out.found.iter().flat_map(|p| &p.at).fold(0.0f64, |m, v| m.max(v.abs())).max(f64::MIN_POSITIVE);
        let cell = 1e-9 * size;
        let near = |a: f64, b: f64| (a - b).abs() <= 1e-12 * size;
        let mut cells: HashMap<Vec<i64>, Vec<usize>> = HashMap::new();
        let mut kept: Vec<Point> = Vec::new();
        for p in std::mem::take(&mut self.out.found) {
            let d = p.at.len();
            let home: Vec<i64> = p.at.iter().map(|v| (v / cell).floor() as i64).collect();
            let hit = (0..3usize.pow(d as u32)).any(|m| {
                let c: Vec<i64> = home.iter().enumerate().map(|(k, h)| h + (m / 3usize.pow(k as u32) % 3) as i64 - 1).collect();
                cells.get(&c).is_some_and(|v| {
                    v.iter().any(|&j| {
                        let o = &kept[j];
                        (0..d).all(|c| near(p.at[c], o.at[c]) && !matches!((p.q[c], o.q[c]), (Some(a), Some(b)) if a != b))
                            && (0..d).all(|c| self.exact.same(self.plan, &self.items[c], &p, o, c, self.deadline))
                    })
                })
            });
            if !hit {
                cells.entry(home).or_default().push(kept.len());
                kept.push(p);
            }
        }
        self.out.found = kept;
    }
}

fn holds(op: Op, o: std::cmp::Ordering) -> bool {
    match op {
        Op::Eq => o.is_eq(),
        Op::Ne => o.is_ne(),
        Op::Lt => o.is_lt(),
        Op::Le => o.is_le(),
    }
}

/// 木の真偽（決まらない原子があっても、ほかで決まれば答える）
fn logic(t: &Tree, atom: &mut dyn FnMut(usize) -> Option<bool>) -> Option<bool> {
    match t {
        Tree::True => Some(true),
        Tree::False => Some(false),
        Tree::Atom(k) => atom(*k),
        Tree::And(v) | Tree::Or(v) => {
            let stop = matches!(t, Tree::Or(_));
            let mut all = Some(!stop);
            for t in v {
                match logic(t, atom) {
                    Some(b) if b == stop => return Some(stop),
                    None => all = None,
                    _ => {}
                }
            }
            all
        }
    }
}

mod precise {
    //! 近い 2 つの値を、厳密値の道の高い精度の差で比べる

    use super::*;
    use crate::exact::{ball, convert::Converter, with_work_limit};

    pub(super) struct Precise {
        defs: std::rc::Rc<crate::expand::Defs>,
        params: Params,
    }

    impl Precise {
        pub fn new(params: &Params) -> Precise {
            Precise { defs: crate::expand::current_defs(), params: params.clone() }
        }

        /// a − b の符号（計算できなければ None）
        fn sign(&self, a: &Expr, b: &Expr) -> Option<std::cmp::Ordering> {
            let e = Expr::Bin(BinOp::Sub, Box::new(a.clone()), Box::new(b.clone()));
            with_work_limit(WORK, || {
                let t = Converter::new(&self.defs, &self.params).term(&e).ok()?;
                if ball::is_zero(&t, &mut Vec::new())? {
                    return Some(std::cmp::Ordering::Equal);
                }
                ball::value(&t, 64).ok()?.to_f64().0.partial_cmp(&0.0)
            })
            .0
        }

        /// 原子の条件を数で調べる。近ければ高い精度で決め、それでも決まらなければ等しいとみなして数える
        #[allow(clippy::too_many_arguments)]
        pub fn test(&self, plan: &Plan, atom: &Atom, (l, r): (f64, f64), rows: &[u64], f: &[f64], deadline: f64, near: &mut usize) -> bool {
            let r = if matches!(atom.test, Test::Integer(_)) { l.round() } else { r };
            if l.is_nan() || r.is_nan() {
                return false;
            }
            let order = |o: std::cmp::Ordering| match atom.test {
                Test::Integer(yes) => o.is_eq() == yes,
                Test::Compare(op) => holds(op, o),
            };
            // 引き算で桁の落ちた値もあるので、入力の大きさも入れて近さを見る
            let size = f.iter().fold(l.abs().max(r.abs()).max(1.0), |m, v| m.max(v.abs()));
            let exact_whole = l == r && l.fract() == 0.0 && l.abs() < 9e15 && plan_is_whole(f);
            if exact_whole || (l - r).abs() > 1e-9 * size || l.is_infinite() || r.is_infinite() {
                return order(l.partial_cmp(&r).unwrap_or(std::cmp::Ordering::Equal));
            }
            let at = plan.values(&Point { rows: rows.into(), at: Vec::new(), q: Vec::new() });
            let put = |n: &str| plan.names.iter().position(|m| m == n).and_then(|v| at[v].clone());
            let other = if matches!(atom.test, Test::Integer(_)) { Expr::Num(r) } else { atom.re.substitute(&put) };
            let sure = if now_ms() > deadline { None } else { self.sign(&atom.le.substitute(&put), &other) };
            order(sure.unwrap_or_else(|| {
                *near += usize::from(l != r);
                std::cmp::Ordering::Equal
            }))
        }

        /// 近い 2 点の `c` 番目の成分が同じ値か。決められなければ、丸めの大きさまで近いときだけ同じ
        pub fn same(&self, plan: &Plan, item: &Expr, p: &Point, o: &Point, c: usize, deadline: f64) -> bool {
            if let (Some(a), Some(b)) = (p.q[c], o.q[c]) {
                return a == b;
            }
            let value = |p: &Point| {
                let at = plan.values(p);
                item.substitute(&|n: &str| plan.names.iter().position(|m| m == n).and_then(|v| at[v].clone()))
            };
            let sure = if now_ms() > deadline { None } else { self.sign(&value(p), &value(o)) };
            let (a, b) = (p.at[c], o.at[c]);
            sure.map_or((a - b).abs() <= 1e-15 * a.abs().max(b.abs()).max(1e-3), |o| o.is_eq())
        }
    }

    /// 入力が全部整数か（数論の関数の値 1 = 1 を、厳密値の道へ回さない）
    fn plan_is_whole(f: &[f64]) -> bool {
        f.iter().all(|v| v.fract() == 0.0)
    }
}
