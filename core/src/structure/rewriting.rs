//! 公理の等式から、聞かれた等式が出ることを、書きかえで示す（文書 43 の OP6）。
//!
//! 公理を「大きい方から小さい方へ」の書きかえの規則にし、規則どうしの重なりから出る等式を足していく（Knuth–Bendix の完備化。向きの付かない
//! $a\star b=b\star a$ は、入れた後で小さくなるときだけ使う）。聞かれた等式の両辺（変数は動かない定数にする）が同じ項になれば、公理から出る。
//! 足す等式はどれも公理から出たものなので、「出る」は正しい。仕事を使い切ったときは何も言わない（「出ない」は、反例の表だけが言う）

use std::cmp::Ordering;
use std::collections::BTreeMap;

use super::models::{Equation, Tree};

/// 処理する等式の数・重なりの大きさ・書きかえの回数の上限
const MOST_RULES: usize = 160;
const MOST_SIZE: usize = 26;
const MOST_STEPS: usize = 1_000_000;

type Put = BTreeMap<usize, Tree>;

fn put(t: &Tree, s: &Put) -> Tree {
    match t {
        Tree::Var(v) => s.get(v).map_or(Tree::Var(*v), |t| put(t, s)),
        Tree::Const(c) => Tree::Const(*c),
        Tree::Op(l, r) => Tree::Op(Box::new(put(l, s)), Box::new(put(r, s))),
        Tree::Inv(t) => Tree::Inv(Box::new(put(t, s))),
    }
}

fn occurs(v: usize, t: &Tree, s: &Put) -> bool {
    match t {
        Tree::Var(w) => *w == v || s.get(w).is_some_and(|t| occurs(v, t, s)),
        Tree::Const(_) => false,
        Tree::Op(l, r) => occurs(v, l, s) || occurs(v, r, s),
        Tree::Inv(t) => occurs(v, t, s),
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
        (Tree::Op(a, b), Tree::Op(c, d)) => unify(a, c, s) && unify(b, d, s),
        (Tree::Inv(a), Tree::Inv(b)) => unify(a, b, s),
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
        (Tree::Op(a, b), Tree::Op(c, d)) => fit(a, c, s) && fit(b, d, s),
        (Tree::Inv(a), Tree::Inv(b)) => fit(a, b, s),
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
        Tree::Op(l, r) => {
            counts(l, out, by);
            counts(r, out, by);
        }
        Tree::Inv(t) => counts(t, out, by),
    }
}

/// 重さ: $^{-1}$ は 0（いちばん強い記号）、ほかは 1
fn weight(t: &Tree) -> i64 {
    match t {
        Tree::Var(_) | Tree::Const(_) => 1,
        Tree::Op(l, r) => 1 + weight(l) + weight(r),
        Tree::Inv(t) => weight(t),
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
        Tree::Op(..) => usize::MAX - 1,
        Tree::Inv(_) => usize::MAX,
    };
    match (a, b) {
        // (…(x^{-1})…)^{-1} は x より大きい
        (Tree::Inv(_), Tree::Var(_)) => true,
        (_, Tree::Var(_)) | (Tree::Var(_), _) => false,
        (Tree::Inv(a), Tree::Inv(b)) => larger(a, b),
        (Tree::Op(a, b), Tree::Op(c, d)) => larger(a, c) || a == c && larger(b, d),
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
            Tree::Op(l, r) => Tree::Op(Box::new(self.normal(l)), Box::new(self.normal(r))),
            Tree::Inv(x) => Tree::Inv(Box::new(self.normal(x))),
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
            Tree::Op(l, r) => {
                walk(l, out);
                walk(r, out);
            }
            Tree::Inv(t) => walk(t, out),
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
        Tree::Op(l, r) => {
            parts(l, &|x| whole(Tree::Op(Box::new(x), r.clone())), f);
            parts(r, &|x| whole(Tree::Op(l.clone(), Box::new(x))), f);
        }
        Tree::Inv(x) => parts(x, &|x| whole(Tree::Inv(Box::new(x))), f),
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

/// `laws` から `goal` が出るか。出ると示せたら、途中で使った等式（公理そのものを除く）。`consts`: 公理の定数の数
pub(crate) fn proved(consts: usize, laws: &[Equation], goal: &Equation) -> Option<Vec<Equation>> {
    let ground = |t: &Tree| t.put(&|v| Tree::Const(consts + v));
    let (gl, gr) = (ground(&goal.left), ground(&goal.right));
    let mut p = Prover { rules: Vec::new(), steps: 0, used: None };
    let mut waiting: Vec<(Tree, Tree)> = laws.iter().map(|e| renamed(&e.left, &e.right, 0)).collect();
    for _ in 0..MOST_RULES {
        p.used = Some(Vec::new());
        let done = p.normal(&gl) == p.normal(&gr);
        let used = p.used.take().unwrap_or_default();
        if done {
            let mut out: Vec<Equation> = Vec::new();
            for r in used {
                let (left, right) = renamed(&r.left, &r.right, 0);
                let vars = 1 + top(&left).max(top(&right));
                let e = Equation { left, right, vars: vars as usize };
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
        Tree::Op(l, r) => top(l).max(top(r)),
        Tree::Inv(t) => top(t),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn v(k: usize) -> Tree {
        Tree::Var(k)
    }
    fn op(l: Tree, r: Tree) -> Tree {
        Tree::Op(Box::new(l), Box::new(r))
    }
    fn inv(t: Tree) -> Tree {
        Tree::Inv(Box::new(t))
    }
    fn eq(left: Tree, right: Tree, vars: usize) -> Equation {
        Equation { left, right, vars }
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
            assert!(proved(1, &g, &goal).is_some(), "{goal:?}");
        }
    }

    /// 出ない等式は、示せない
    #[test]
    fn false_statements_are_not_proved() {
        let g = group();
        for goal in [eq(op(v(0), v(1)), op(v(1), v(0)), 2), eq(op(v(0), v(0)), v(0), 1), eq(v(0), v(1), 2), eq(inv(v(0)), v(0), 1)] {
            assert!(proved(1, &g, &goal).is_none(), "{goal:?}");
        }
        assert!(proved(1, &g[..2], &eq(op(E, v(0)), v(0), 1)).is_none());
    }

    /// どの元も自分が逆元の群は、交換できる。交換と結合からは、並べ替えた 3 つの積も等しい
    #[test]
    fn commutativity_from_squares() {
        let mut g = group();
        g.push(eq(op(v(0), v(0)), E, 1));
        assert!(proved(1, &g, &eq(op(v(0), v(1)), op(v(1), v(0)), 2)).is_some());
        let c = [group()[0].clone(), eq(op(v(0), v(1)), op(v(1), v(0)), 2)];
        assert!(proved(0, &c, &eq(op(op(v(0), v(1)), v(2)), op(op(v(2), v(1)), v(0)), 3)).is_some());
        assert!(proved(0, &c, &eq(op(op(v(0), v(1)), v(2)), op(op(v(2), v(1)), v(1)), 3)).is_none());
    }
}
