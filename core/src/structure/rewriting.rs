//! 公理の等式から、聞かれた等式が出ることを、書きかえで示す（文書 43 の OP6）。
//!
//! 公理を「大きい方から小さい方へ」の書きかえの規則にし、規則どうしの重なりから出る等式を足していく（Knuth–Bendix の完備化。向きの付かない
//! $a\star b=b\star a$ は、入れた後で小さくなるときだけ使う）。聞かれた等式の両辺（変数は動かない定数にする）が同じ項になれば、公理から出る。
//! 足す等式はどれも公理から出たものなので、「出る」は正しい。仕事を使い切ったときは何も言わない（「出ない」は、反例の表だけが言う）

use std::cmp::Ordering;
use std::collections::BTreeMap;

use super::models::{Equation, Goal, Model, Shape, Tree};

/// 処理する等式の数・重なりの大きさ・書きかえの回数の上限
const MOST_RULES: usize = 160;
const MOST_SIZE: usize = 26;
const MOST_STEPS: usize = 1_000_000;
/// ∃ に入れる項のうち、書きかえで確かめてみる数
const MOST_TRIES: usize = 4;

type Put = BTreeMap<usize, Tree>;

fn put(t: &Tree, s: &Put) -> Tree {
    match t {
        Tree::Var(v) => s.get(v).map_or(Tree::Var(*v), |t| put(t, s)),
        Tree::Const(c) => Tree::Const(*c),
        Tree::Op(k, l, r) => Tree::Op(*k, Box::new(put(l, s)), Box::new(put(r, s))),
        Tree::Inv(k, t) => Tree::Inv(*k, Box::new(put(t, s))),
    }
}

fn occurs(v: usize, t: &Tree, s: &Put) -> bool {
    match t {
        Tree::Var(w) => *w == v || s.get(w).is_some_and(|t| occurs(v, t, s)),
        Tree::Const(_) => false,
        Tree::Op(_, l, r) => occurs(v, l, s) || occurs(v, r, s),
        Tree::Inv(_, t) => occurs(v, t, s),
    }
}

fn unify(a: &Tree, b: &Tree, s: &mut Put) -> bool {
    match (a, b) {
        (Tree::Var(v), t) | (t, Tree::Var(v)) => {
            if let Some(known) = s.get(v).cloned() {
                return unify(&known, t, s);
            }
            // 同じ変数
            if let Tree::Var(w) = t {
                if w == v {
                    return true;
                }
                if let Some(known) = s.get(w).cloned() {
                    return unify(&Tree::Var(*v), &known, s);
                }
            }
            if occurs(*v, t, s) {
                return false;
            }
            s.insert(*v, t.clone());
            true
        }
        (Tree::Const(a), Tree::Const(b)) => a == b,
        (Tree::Op(j, a, b), Tree::Op(k, c, d)) => j == k && unify(a, c, s) && unify(b, d, s),
        (Tree::Inv(j, a), Tree::Inv(k, b)) => j == k && unify(a, b, s),
        _ => false,
    }
}

/// 片側の当てはめ: `p` の変数に入れて `t` にする
fn fit(p: &Tree, t: &Tree, s: &mut Put) -> bool {
    match (p, t) {
        (Tree::Var(v), t) => match s.get(v) {
            Some(known) => known == t,
            None => {
                s.insert(*v, t.clone());
                true
            }
        },
        (Tree::Const(a), Tree::Const(b)) => a == b,
        (Tree::Op(j, a, b), Tree::Op(k, c, d)) => j == k && fit(a, c, s) && fit(b, d, s),
        (Tree::Inv(j, a), Tree::Inv(k, b)) => j == k && fit(a, b, s),
        _ => false,
    }
}

/// 入れるだけ（入れた項の変数は、もう置き替えない）
fn filled(t: &Tree, s: &Put) -> Tree {
    t.put(&|v| s.get(&v).cloned().unwrap_or(Tree::Var(v)))
}

fn counts(t: &Tree, out: &mut BTreeMap<usize, i32>, by: i32) {
    match t {
        Tree::Var(v) => *out.entry(*v).or_insert(0) += by,
        Tree::Const(_) => {}
        Tree::Op(_, l, r) => {
            counts(l, out, by);
            counts(r, out, by);
        }
        Tree::Inv(_, t) => counts(t, out, by),
    }
}

/// 重さ: 0 番の関数（$^{-1}$）は 0（いちばん強い記号）、ほかは 1
fn weight(t: &Tree) -> i64 {
    match t {
        Tree::Var(_) | Tree::Const(_) => 1,
        Tree::Op(_, l, r) => 1 + weight(l) + weight(r),
        Tree::Inv(k, t) => weight(t) + i64::from(*k > 0),
    }
}

/// `a` が `b` より大きいか（変数に何を入れても。Knuth–Bendix の順序）
fn larger(a: &Tree, b: &Tree) -> bool {
    let mut c = BTreeMap::new();
    counts(a, &mut c, 1);
    counts(b, &mut c, -1);
    if c.values().any(|n| *n < 0) {
        return false;
    }
    match weight(a).cmp(&weight(b)) {
        Ordering::Greater => return true,
        Ordering::Less => return false,
        Ordering::Equal => {}
    }
    let rank = |t: &Tree| match t {
        Tree::Var(_) => 0,
        Tree::Const(c) => 1 + *c,
        Tree::Op(k, ..) => usize::MAX / 4 + *k,
        // 0 番がいちばん強い
        Tree::Inv(k, _) => usize::MAX - *k,
    };
    match (a, b) {
        // (…(x^{-1})…)^{-1} は x より大きい
        (Tree::Inv(..), Tree::Var(_)) => true,
        (_, Tree::Var(_)) | (Tree::Var(_), _) => false,
        (Tree::Inv(j, a), Tree::Inv(k, b)) if j == k => larger(a, b),
        (Tree::Op(j, a, b), Tree::Op(k, c, d)) if j == k => larger(a, c) || a == c && larger(b, d),
        _ => rank(a) > rank(b),
    }
}

#[derive(Debug, Clone)]
struct Rule {
    left: Tree,
    right: Tree,
    /// 向きが付いたか
    directed: bool,
}

struct Prover {
    rules: Vec<Rule>,
    steps: usize,
    /// 使った規則（聞かれた等式の書きかえのとき）
    used: Option<Vec<Rule>>,
}

impl Prover {
    fn root(&mut self, t: &Tree) -> Option<Tree> {
        for k in 0..self.rules.len() {
            let r = &self.rules[k];
            self.steps += 1;
            let ways: &[(&Tree, &Tree)] = if r.directed { &[(&r.left, &r.right)] } else { &[(&r.left, &r.right), (&r.right, &r.left)] };
            for (from, to) in ways {
                let mut s = Put::new();
                if !fit(from, t, &mut s) {
                    continue;
                }
                let new = filled(to, &s);
                if r.directed || larger(t, &new) {
                    if let Some(u) = &mut self.used {
                        u.push(self.rules[k].clone());
                    }
                    return Some(new);
                }
            }
        }
        None
    }

    /// これ以上書きかえられない形
    fn normal(&mut self, t: &Tree) -> Tree {
        let mut t = match t {
            Tree::Op(k, l, r) => Tree::Op(*k, Box::new(self.normal(l)), Box::new(self.normal(r))),
            Tree::Inv(k, x) => Tree::Inv(*k, Box::new(self.normal(x))),
            t => t.clone(),
        };
        if self.steps < MOST_STEPS {
            if let Some(new) = self.root(&t) {
                t = self.normal(&new);
            }
        }
        t
    }
}

/// 変数の番号を、出てくる順に
fn renamed(a: &Tree, b: &Tree, from: usize) -> (Tree, Tree) {
    let mut names = Vec::new();
    fn walk(t: &Tree, out: &mut Vec<usize>) {
        match t {
            Tree::Var(v) => {
                if !out.contains(v) {
                    out.push(*v);
                }
            }
            Tree::Const(_) => {}
            Tree::Op(_, l, r) => {
                walk(l, out);
                walk(r, out);
            }
            Tree::Inv(_, t) => walk(t, out),
        }
    }
    walk(a, &mut names);
    walk(b, &mut names);
    let f = |v: usize| Tree::Var(from + names.iter().position(|n| *n == v).unwrap_or(0));
    (a.put(&f), b.put(&f))
}

/// `t` の変数でない部分項の全部に、`f(部分項, 置き替えた全体を作る関数)`
fn parts(t: &Tree, whole: &dyn Fn(Tree) -> Tree, f: &mut dyn FnMut(&Tree, &dyn Fn(Tree) -> Tree)) {
    if matches!(t, Tree::Var(_)) {
        return;
    }
    f(t, whole);
    match t {
        Tree::Op(k, l, r) => {
            parts(l, &|x| whole(Tree::Op(*k, Box::new(x), r.clone())), f);
            parts(r, &|x| whole(Tree::Op(*k, l.clone(), Box::new(x))), f);
        }
        Tree::Inv(k, x) => parts(x, &|x| whole(Tree::Inv(*k, Box::new(x))), f),
        _ => {}
    }
}

/// `a` の規則の左辺の中に、`b` の規則の左辺が重なる所の等式
fn overlaps(a: &Rule, b: &Rule, out: &mut Vec<(Tree, Tree)>) {
    let ways = |r: &Rule| if r.directed { vec![(r.left.clone(), r.right.clone())] } else { vec![(r.left.clone(), r.right.clone()), (r.right.clone(), r.left.clone())] };
    for (al, ar) in ways(a) {
        let (al, ar) = renamed(&al, &ar, 0);
        for (bl, br) in ways(b) {
            let (bl, br) = renamed(&bl, &br, 1000);
            parts(&al, &|x| x, &mut |t, whole| {
                let mut s = Put::new();
                if unify(t, &bl, &mut s) {
                    let (l, r) = (put(&whole(br.clone()), &s), put(&ar, &s));
                    // 向きの付かない規則は、入れた後に小さくなり得る向きだけ
                    if l != r && l.size() + r.size() <= MOST_SIZE && !larger(&put(&br, &s), &put(&bl, &s)) && !larger(&put(&ar, &s), &put(&al, &s)) {
                        out.push(renamed(&l, &r, 0));
                    }
                }
            });
        }
    }
}

/// `laws` から `goal` が出るか。出ると示せたら、途中で使った等式（公理そのものを除く）と、∃ に入れた項（`shape` の後ろに、頭の ∀ の変数を定数として並べた番号）。
///
/// 前提は、頭の ∀ の変数を動かない定数にして、公理に足す。条件つきの公理は使わない（使わなくても、出た等式は正しい）
pub(crate) fn proved(shape: Shape, laws: &[Equation], goal: &Goal) -> Option<(Vec<Equation>, Vec<Tree>)> {
    let (given, all) = goal.fixed(shape.consts);
    if given.iter().any(|e| !e.given.is_empty()) {
        return None;
    }
    let laws: Vec<Equation> = laws.iter().filter(|e| e.given.is_empty()).cloned().chain(given).collect();
    let consts = shape.consts + goal.vars;
    let ground = |all: &[(Tree, Tree)], put: &dyn Fn(usize) -> Tree| all.iter().map(|(l, r)| (l.put(put), r.put(put))).collect::<Vec<_>>();
    if goal.rest.is_empty() {
        return equal(&laws, &all).map(|v| (v, Vec::new()));
    }
    // ∃x… ∀y…: x に入れる項を、小さい表で確かめてから
    let chosen = goal.rest.iter().take_while(|every| !**every).count();
    if chosen == 0 || goal.rest[chosen..].iter().any(|every| !every) {
        return None;
    }
    let shape = Shape { consts, ..shape };
    let models: Vec<Model> = (1..=3).flat_map(|n| super::models::all(n, shape, &laws, 200_000).0.into_iter().take(40)).collect();
    let terms = small_terms(shape);
    let mut tried = 0;
    let mut at = vec![0; chosen];
    loop {
        let pick: Vec<Tree> = at.iter().map(|k| terms.get(*k).cloned()).collect::<Option<_>>()?;
        let put = |v: usize| pick.get(v).cloned().unwrap_or_else(|| Tree::Var(v - chosen));
        let filled = ground(&all, &put);
        let every = goal.rest.len() - chosen;
        if models.iter().all(|m| m.agrees(&filled, every)) {
            // y は、新しい定数
            let fixed = ground(&filled, &|v| Tree::Const(consts + v));
            if let Some(v) = equal(&laws, &fixed) {
                return Some((v, pick));
            }
            tried += 1;
            if tried >= MOST_TRIES {
                return None;
            }
        }
        let k = at.iter().rposition(|k| k + 1 < terms.len())?;
        at[k] += 1;
        at[k + 1..].fill(0);
        if chosen > 1 && at[0] > 40 {
            return None;
        }
    }
}

/// ∃ に入れてみる項: 定数と、記号を 2 つまで重ねたもの（小さい順）
fn small_terms(shape: Shape) -> Vec<Tree> {
    let first: Vec<Tree> = (0..shape.consts).map(Tree::Const).collect();
    let grown = |a: &[Tree], b: &[Tree]| -> Vec<Tree> {
        let one = a.iter().flat_map(|t| (0..shape.unary).map(move |k| Tree::Inv(k, Box::new(t.clone()))));
        let two = a.iter().flat_map(|l| b.iter().map(move |r| (l, r))).flat_map(|(l, r)| (0..shape.ops).flat_map(move |k| [Tree::Op(k, Box::new(l.clone()), Box::new(r.clone())), Tree::Op(k, Box::new(r.clone()), Box::new(l.clone()))]));
        one.chain(two).collect()
    };
    let second = grown(&first, &first);
    let third = grown(&second, &first);
    let mut out: Vec<Tree> = Vec::new();
    for t in first.into_iter().chain(second).chain(third) {
        if !out.contains(&t) {
            out.push(t);
        }
        if out.len() >= 400 {
            break;
        }
    }
    out
}

/// 変数の無い等式 `goals` の全部が、`laws` から出るか。向きの付かない公理（交換）は重なりをとても増やすので、まず使わずに試す
fn equal(laws: &[Equation], goals: &[(Tree, Tree)]) -> Option<Vec<Equation>> {
    let directed: Vec<Equation> = laws.iter().filter(|e| larger(&e.left, &e.right) || larger(&e.right, &e.left)).cloned().collect();
    let first = if directed.len() < laws.len() { completed(&directed, goals) } else { None };
    first.or_else(|| completed(laws, goals))
}

/// [`equal`] の、`laws` の全部を使う完備化
fn completed(laws: &[Equation], goals: &[(Tree, Tree)]) -> Option<Vec<Equation>> {
    let mut p = Prover { rules: Vec::new(), steps: 0, used: None };
    let mut waiting: Vec<(Tree, Tree)> = laws.iter().map(|e| renamed(&e.left, &e.right, 0)).collect();
    for _ in 0..MOST_RULES {
        p.used = Some(Vec::new());
        let done = goals.iter().all(|(l, r)| p.normal(l) == p.normal(r));
        let used = p.used.take().unwrap_or_default();
        if done {
            let mut out: Vec<Equation> = Vec::new();
            for r in used {
                let (left, right) = renamed(&r.left, &r.right, 0);
                let vars = 1 + top(&left).max(top(&right));
                let e = Equation { left, right, vars: vars as usize, given: Vec::new() };
                let same = |l: &Equation| {
                    let (a, b) = renamed(&l.left, &l.right, 0);
                    let (c, d) = renamed(&l.right, &l.left, 0);
                    (a == e.left && b == e.right) || (c == e.left && d == e.right)
                };
                if !laws.iter().any(same) && !out.contains(&e) {
                    out.push(e);
                }
            }
            return Some(out);
        }
        if p.steps >= MOST_STEPS {
            return None;
        }
        // 小さい等式から
        let at = (0..waiting.len()).min_by_key(|k| waiting[*k].0.size() + waiting[*k].1.size())?;
        let (l, r) = waiting.swap_remove(at);
        let (l, r) = (p.normal(&l), p.normal(&r));
        if l == r {
            continue;
        }
        let (left, right, directed) = if larger(&l, &r) { (l, r, true) } else if larger(&r, &l) { (r, l, true) } else { (l, r, false) };
        let (left, right) = renamed(&left, &right, 0);
        if p.rules.iter().any(|x| x.left == left && x.right == right) {
            continue;
        }
        let new = Rule { left, right, directed };
        // 新しい規則で左辺が書きかわる規則は、待ちに戻す
        let mut one = Prover { rules: vec![new.clone()], steps: 0, used: None };
        let (back, keep): (Vec<Rule>, Vec<Rule>) = p.rules.drain(..).partition(|r| r.directed && one.normal(&r.left) != r.left);
        p.rules = keep;
        waiting.extend(back.into_iter().map(|r| (r.left, r.right)));
        let mut pairs = Vec::new();
        overlaps(&new, &new, &mut pairs);
        for r in &p.rules {
            overlaps(&new, r, &mut pairs);
            overlaps(r, &new, &mut pairs);
        }
        p.rules.push(new);
        p.rules.sort_by_key(|r| (!r.directed, r.left.size()));
        for (l, r) in pairs {
            let (l, r) = (p.normal(&l), p.normal(&r));
            if l != r && l.size() + r.size() <= MOST_SIZE {
                waiting.push(renamed(&l, &r, 0));
            }
            if p.steps >= MOST_STEPS {
                return None;
            }
        }
        waiting.sort();
        waiting.dedup();
    }
    None
}

/// いちばん大きい変数の番号（無ければ −1）
fn top(t: &Tree) -> i64 {
    match t {
        Tree::Var(v) => *v as i64,
        Tree::Const(_) => -1,
        Tree::Op(_, l, r) => top(l).max(top(r)),
        Tree::Inv(_, t) => top(t),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn v(k: usize) -> Tree {
        Tree::Var(k)
    }
    fn op(l: Tree, r: Tree) -> Tree {
        Tree::Op(0, Box::new(l), Box::new(r))
    }
    fn inv(t: Tree) -> Tree {
        Tree::Inv(0, Box::new(t))
    }
    fn eq(left: Tree, right: Tree, vars: usize) -> Equation {
        Equation { left, right, vars, given: Vec::new() }
    }
    fn shown(consts: usize, laws: &[Equation], e: &Equation) -> Option<Vec<Equation>> {
        let goal = Goal { vars: e.vars, all: vec![(e.left.clone(), e.right.clone())], ..Goal::default() };
        proved(Shape { consts, unary: 1, ops: 1 }, laws, &goal).map(|p| p.0)
    }
    const E: Tree = Tree::Const(0);
    fn group() -> Vec<Equation> {
        vec![eq(op(op(v(0), v(1)), v(2)), op(v(0), op(v(1), v(2))), 3), eq(op(v(0), E), v(0), 1), eq(op(v(0), inv(v(0))), E, 1)]
    }

    /// 右の単位元と右の逆元から、左も出る
    #[test]
    fn right_axioms_give_the_left_ones() {
        let g = group();
        for goal in [eq(op(E, v(0)), v(0), 1), eq(op(inv(v(0)), v(0)), E, 1), eq(inv(inv(v(0))), v(0), 1), eq(inv(E), E, 0), eq(inv(op(v(0), v(1))), op(inv(v(1)), inv(v(0))), 2)] {
            assert!(shown(1, &g, &goal).is_some(), "{goal:?}");
        }
    }

    /// 出ない等式は、示せない
    #[test]
    fn false_statements_are_not_shown() {
        let g = group();
        for goal in [eq(op(v(0), v(1)), op(v(1), v(0)), 2), eq(op(v(0), v(0)), v(0), 1), eq(v(0), v(1), 2), eq(inv(v(0)), v(0), 1)] {
            assert!(shown(1, &g, &goal).is_none(), "{goal:?}");
        }
        assert!(shown(1, &g[..2], &eq(op(E, v(0)), v(0), 1)).is_none());
    }

    /// どの元も自分が逆元の群は、交換できる。交換と結合からは、並べ替えた 3 つの積も等しい
    #[test]
    fn commutativity_from_squares() {
        let mut g = group();
        g.push(eq(op(v(0), v(0)), E, 1));
        assert!(shown(1, &g, &eq(op(v(0), v(1)), op(v(1), v(0)), 2)).is_some());
        let c = [group()[0].clone(), eq(op(v(0), v(1)), op(v(1), v(0)), 2)];
        assert!(shown(0, &c, &eq(op(op(v(0), v(1)), v(2)), op(op(v(2), v(1)), v(0)), 3)).is_some());
        assert!(shown(0, &c, &eq(op(op(v(0), v(1)), v(2)), op(op(v(2), v(1)), v(1)), 3)).is_none());
    }

    /// 前提のある文（a⋆b = a⋆c なら b = c）と、∃ のある文（a⋆x = b の解がある）
    #[test]
    fn conditions_and_solutions() {
        let one = Shape { consts: 1, unary: 1, ops: 1 };
        let g = group();
        let cancel = Goal { vars: 3, given: vec![eq(op(v(0), v(1)), op(v(0), v(2)), 3)], all: vec![(v(1), v(2))], ..Goal::default() };
        assert!(proved(one, &g, &cancel).is_some());
        assert!(proved(one, &g[..2], &cancel).is_none());
        let solve = Goal { vars: 2, rest: vec![false], all: vec![(op(v(0), v(2)), v(1))], ..Goal::default() };
        let (_, put) = proved(one, &g, &solve).unwrap();
        // x = a⁻¹ ⋆ b（a・b は 1・2 番の定数）
        assert_eq!(put, [op(inv(Tree::Const(1)), Tree::Const(2))]);
        assert!(proved(one, &g[..2], &solve).is_none());
    }

    /// 環: 分配と、和の群から、0 を掛けると 0
    #[test]
    fn zero_times_anything() {
        let on = |k: usize, l: Tree, r: Tree| Tree::Op(k, Box::new(l), Box::new(r));
        let mut laws = group();
        laws.push(eq(op(v(0), v(1)), op(v(1), v(0)), 2));
        laws.push(eq(on(1, v(0), op(v(1), v(2))), op(on(1, v(0), v(1)), on(1, v(0), v(2))), 3));
        let two = Shape { consts: 1, unary: 1, ops: 2 };
        let goal = |l: Tree, r: Tree| Goal { vars: 2, all: vec![(l, r)], ..Goal::default() };
        assert!(proved(two, &laws, &goal(on(1, v(0), E), E)).is_some());
        assert!(proved(two, &laws, &goal(on(1, v(0), inv(v(1))), inv(on(1, v(0), v(1))))).is_some());
        assert!(proved(two, &laws, &goal(on(1, E, v(0)), E)).is_none());
        // 和の交換が要るもの
        assert!(proved(two, &laws, &goal(on(1, v(0), op(v(1), E)), op(E, on(1, v(0), v(1))))).is_some());
        assert!(proved(two, &laws, &goal(op(v(0), v(1)), op(v(1), v(0)))).is_some());
    }
}
