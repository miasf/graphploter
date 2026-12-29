//! 公理（演算・定数・後ろの印 $^{-1}$ の等式と、「…なら等しい」の条件つきの等式）を満たす、小さい表の全部を探す（文書 43 の OP6）。
//!
//! 演算はいくつでもよい（環・束。[`Shape`]）。$\exists$ で書いた公理は、読み手（[`super::axiom_rows`]）が定数・1 変数の関数・もう 1 つの表に直してある
//! - 表の升を 1 つずつ決め、決まった升から公理の式で決まる升を全部うめる（合わなければ戻る）
//! - 名前を付け替えただけの表は、同じものを何度も調べない: まだ出ていない元は、どれも同じなので、次の 1 つだけを試す
//! - 仕事の量（式の計算の回数）を先に決めておく。使い切ったら [`Search::Cut`] で、「全部調べた」とは言わない（時計には頼らない）

/// 使う記号の数: 定数・1 変数の関数（$^{-1}$ など）・演算
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(crate) struct Shape {
    pub consts: usize,
    pub unary: usize,
    pub ops: usize,
}

/// 項: 変数・定数・$s\star t$（演算の番号）・$s^{-1}$（関数の番号）
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub(crate) enum Tree {
    Var(usize),
    Const(usize),
    Op(usize, Box<Tree>, Box<Tree>),
    Inv(usize, Box<Tree>),
}

impl Tree {
    /// 変数に項を入れる
    pub fn put(&self, f: &dyn Fn(usize) -> Tree) -> Tree {
        match self {
            Tree::Var(v) => f(*v),
            Tree::Const(c) => Tree::Const(*c),
            Tree::Op(k, l, r) => Tree::Op(*k, Box::new(l.put(f)), Box::new(r.put(f))),
            Tree::Inv(k, t) => Tree::Inv(*k, Box::new(t.put(f))),
        }
    }

    /// 節の数
    pub fn size(&self) -> usize {
        match self {
            Tree::Var(_) | Tree::Const(_) => 1,
            Tree::Op(_, l, r) => 1 + l.size() + r.size(),
            Tree::Inv(_, t) => 1 + t.size(),
        }
    }

    /// 変数 `v` を使うか
    pub fn uses(&self, v: usize) -> bool {
        match self {
            Tree::Var(w) => *w == v,
            Tree::Const(_) => false,
            Tree::Op(_, l, r) => l.uses(v) || r.uses(v),
            Tree::Inv(_, t) => t.uses(v),
        }
    }
}

/// 等式。変数は 0, 1, …, `vars` − 1。`given` の等式が全部成り立つ所でだけ言う（簡約の法則 $a\star b=a\star c\Rightarrow b=c$ など）
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Equation {
    pub left: Tree,
    pub right: Tree,
    pub vars: usize,
    pub given: Vec<(Tree, Tree)>,
}

/// 聞かれた文: $\forall x_0,\dots$（`given` なら）（`rest` の順の $\forall$・$\exists$）`all` の等式の全部
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub(crate) struct Goal {
    /// 頭の ∀ の変数の数
    pub vars: usize,
    /// 前提。`vars` 番からの変数は、その前提の中の ∀
    pub given: Vec<Equation>,
    /// 頭の ∀ の後の量化（真なら ∀）。変数は `vars` 番から
    pub rest: Vec<bool>,
    pub all: Vec<(Tree, Tree)>,
}

impl Goal {
    /// 頭の ∀ の変数を、`consts` 番からの定数にした、前提と等式
    pub fn fixed(&self, consts: usize) -> (Vec<Equation>, Vec<(Tree, Tree)>) {
        let f = |v: usize| if v < self.vars { Tree::Const(consts + v) } else { Tree::Var(v - self.vars) };
        let given = self.given.iter().map(|e| Equation { left: e.left.put(&f), right: e.right.put(&f), vars: e.vars.saturating_sub(self.vars), given: e.given.iter().map(|(l, r)| (l.put(&f), r.put(&f))).collect() });
        (given.collect(), self.all.iter().map(|(l, r)| (l.put(&f), r.put(&f))).collect())
    }
}

/// 決めていない升
const NONE: u8 = u8::MAX;

/// 表 1 つ（元は 0, 1, …, n − 1）
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub(crate) struct Model {
    pub n: usize,
    /// 演算の番号 × n² + 行（左の元）× n + 列（右の元）
    pub op: Vec<u8>,
    pub consts: Vec<u8>,
    /// 1 変数の関数の番号 × n + 元 の値（公理に出ないなら空）
    pub inv: Vec<u8>,
}

impl Model {
    /// 式の値
    pub fn value(&self, t: &Tree, env: &[u8]) -> u8 {
        match t {
            Tree::Var(v) => env[*v],
            Tree::Const(c) => self.consts[*c],
            Tree::Op(k, l, r) => self.op[(k * self.n + self.value(l, env) as usize) * self.n + self.value(r, env) as usize],
            Tree::Inv(k, t) => self.inv[k * self.n + self.value(t, env) as usize],
        }
    }

    /// `rest` の順の量化を付けた、`all` の等式の全部が成り立つか（変数は `env` の後ろへ足していく）
    fn holds(&self, rest: &[bool], all: &[(Tree, Tree)], env: &mut Vec<u8>) -> bool {
        let Some((every, rest)) = rest.split_first() else { return all.iter().all(|(l, r)| self.value(l, env) == self.value(r, env)) };
        let mut one = |v: u8| {
            env.push(v);
            let out = self.holds(rest, all, env);
            env.pop();
            out
        };
        if *every { (0..self.n as u8).all(&mut one) } else { (0..self.n as u8).any(&mut one) }
    }

    /// 変数 `vars` 個のどの値でも、`all` の等式の全部が成り立つか
    pub fn agrees(&self, all: &[(Tree, Tree)], vars: usize) -> bool {
        self.holds(&vec![true; vars], all, &mut Vec::new())
    }

    /// 演算 `k` の表
    pub fn table(&self, k: usize) -> &[u8] {
        &self.op[k * self.n * self.n..(k + 1) * self.n * self.n]
    }

    /// 名前を付け替えた表のうち、並びがいちばん小さいもの（同じ形の表を 1 つに数えるため）
    fn canonical(&self) -> Model {
        let mut best = self.clone();
        let mut p: Vec<u8> = (0..self.n as u8).collect();
        permutations(&mut p, 0, &mut |p| {
            let mut m = self.clone();
            let n = self.n;
            for (k, v) in self.op.iter().enumerate() {
                let (t, a, b) = (k / (n * n), k / n % n, k % n);
                m.op[(t * n + p[a] as usize) * n + p[b] as usize] = p[*v as usize];
            }
            for (k, v) in self.inv.iter().enumerate() {
                m.inv[k / n * n + p[k % n] as usize] = p[*v as usize];
            }
            m.consts.iter_mut().for_each(|c| *c = p[*c as usize]);
            // 定数が先の元になる並びを先に
            if (&m.consts, &m.op, &m.inv) < (&best.consts, &best.op, &best.inv) {
                best = m;
            }
        });
        best
    }
}

fn permutations(p: &mut Vec<u8>, at: usize, f: &mut dyn FnMut(&[u8])) {
    if at == p.len() {
        return f(p);
    }
    for k in at..p.len() {
        p.swap(at, k);
        permutations(p, at + 1, f);
        p.swap(at, k);
    }
}

/// 探した結果
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Search {
    /// 全部調べた
    Done,
    /// 仕事の量を使い切った
    Cut,
}

enum Value {
    Known(u8),
    /// 引数は決まっていて、この升だけが決まっていない
    Cell(usize),
    Unknown,
}

struct Finder<'a> {
    n: usize,
    shape: Shape,
    laws: &'a [Equation],
    /// 全部が成り立ってはいけない等式（反例の元は定数にしてある。空なら、何も禁じない）と、その前の量化
    apart: &'a [(Tree, Tree)],
    rest: &'a [bool],
    /// 定数・$^{-1}$・表の順の升
    cells: Vec<u8>,
    /// 残りの仕事
    work: u64,
}

impl Finder<'_> {
    fn op_at(&self) -> usize {
        self.shape.consts + self.shape.unary * self.n
    }

    fn eval(&self, t: &Tree, env: &[u8]) -> Value {
        let cell = |k: usize| if self.cells[k] == NONE { Value::Cell(k) } else { Value::Known(self.cells[k]) };
        match t {
            Tree::Var(v) => Value::Known(env[*v]),
            Tree::Const(c) => cell(*c),
            Tree::Op(k, l, r) => match (self.eval(l, env), self.eval(r, env)) {
                (Value::Known(a), Value::Known(b)) => cell(self.op_at() + (k * self.n + a as usize) * self.n + b as usize),
                _ => Value::Unknown,
            },
            Tree::Inv(k, t) => match self.eval(t, env) {
                Value::Known(a) => cell(self.shape.consts + k * self.n + a as usize),
                _ => Value::Unknown,
            },
        }
    }

    /// 決まる升を全部うめる。うめた升を `trail` に積む。合わなければ false
    fn propagate(&mut self, trail: &mut Vec<usize>) -> bool {
        loop {
            let before = trail.len();
            for law in self.laws {
                let mut env = vec![0u8; law.vars];
                loop {
                    self.work = self.work.saturating_sub(1);
                    // 前提が決まっていて成り立つ所だけ
                    let applies = law.given.iter().all(|(l, r)| matches!((self.eval(l, &env), self.eval(r, &env)), (Value::Known(a), Value::Known(b)) if a == b));
                    match if applies { (self.eval(&law.left, &env), self.eval(&law.right, &env)) } else { (Value::Unknown, Value::Unknown) } {
                        (Value::Known(a), Value::Known(b)) if a != b => return false,
                        (Value::Known(a), Value::Cell(k)) | (Value::Cell(k), Value::Known(a)) => {
                            self.cells[k] = a;
                            trail.push(k);
                        }
                        _ => {}
                    }
                    // 次の変数の値
                    let Some(at) = env.iter().rposition(|v| (*v as usize) + 1 < self.n) else { break };
                    env[at] += 1;
                    env[at + 1..].fill(0);
                }
            }
            if self.rest.is_empty() && !self.apart.is_empty() && self.apart.iter().all(|(l, r)| matches!((self.eval(l, &[]), self.eval(r, &[])), (Value::Known(a), Value::Known(b)) if a == b)) {
                return false;
            }
            if trail.len() == before {
                return true;
            }
        }
    }

    /// 次に決める升: 定数、$^{-1}$、表の順。出てきた元（`top` まで）だけでできる升を先に
    fn next(&self, top: i32) -> Option<(usize, i32)> {
        let mut best: Option<(i32, usize)> = None;
        for (k, v) in self.cells.iter().enumerate().filter(|c| *c.1 == NONE) {
            debug_assert_eq!(*v, NONE);
            let need = if k < self.shape.consts {
                return Some((k, top));
            } else if k < self.op_at() {
                ((k - self.shape.consts) % self.n) as i32
            } else {
                let at = (k - self.op_at()) % (self.n * self.n);
                (at / self.n).max(at % self.n) as i32
            };
            if best.is_none_or(|b| need < b.0) {
                best = Some((need, k));
            }
        }
        best.map(|(need, k)| (k, top.max(need)))
    }

    /// `top`: 決めた升に出てきた、いちばん大きい元。`found` が false を返したら終わる
    fn search(&mut self, top: i32, found: &mut dyn FnMut(&Model) -> bool) -> Option<Search> {
        if self.work == 0 {
            return Some(Search::Cut);
        }
        // 公理が無くても、升を決めるたびに数える
        self.work = self.work.saturating_sub(1);
        let mut trail = Vec::new();
        let mut out = None;
        if self.propagate(&mut trail) {
            match self.next(top) {
                None => {
                    // 同じ形かを調べる仕事（名前の付け替えの全部）も数える
                    self.work = self.work.saturating_sub((self.n as u64).pow(4));
                    let (c, o) = (self.shape.consts, self.op_at());
                    let m = Model { n: self.n, op: self.cells[o..].to_vec(), consts: self.cells[..c].to_vec(), inv: self.cells[c..o].to_vec() };
                    self.work = self.work.saturating_sub((self.n as u64).pow(self.rest.len() as u32));
                    let refuses = self.rest.is_empty() || !m.holds(self.rest, self.apart, &mut Vec::new());
                    if refuses && !found(&m) {
                        out = Some(Search::Done);
                    }
                }
                Some((k, seen)) => {
                    for v in 0..=(seen + 1).min(self.n as i32 - 1) {
                        self.cells[k] = v as u8;
                        out = self.search(seen.max(v), found);
                        if out.is_some() {
                            break;
                        }
                    }
                    self.cells[k] = NONE;
                }
            }
        }
        for k in trail {
            self.cells[k] = NONE;
        }
        out
    }
}

fn run(n: usize, shape: Shape, laws: &[Equation], (rest, apart): (&[bool], &[(Tree, Tree)]), work: u64, found: &mut dyn FnMut(&Model) -> bool) -> Search {
    let size = shape.consts + shape.unary * n + shape.ops * n * n;
    let mut f = Finder { n, shape, laws, apart, rest, cells: vec![NONE; size], work };
    f.search(-1, found).unwrap_or(Search::Done)
}

/// 元が `n` 個の、公理を満たす表（同じ形は 1 つ。小さい順）
pub(crate) fn all(n: usize, shape: Shape, laws: &[Equation], work: u64) -> (Vec<Model>, Search) {
    let mut out = std::collections::BTreeSet::new();
    let done = run(n, shape, laws, (&[], &[]), work, &mut |m| {
        out.insert(m.canonical());
        true
    });
    (out.into_iter().collect(), done)
}

/// 元が `n` 個の、公理を満たして `goal` が成り立たない表と、そのときの頭の ∀ の変数の値
pub(crate) fn against(n: usize, shape: Shape, laws: &[Equation], goal: &Goal, work: u64) -> (Option<(Model, Vec<u8>)>, Search) {
    // 反例の元を、新しい定数に
    let (given, all) = goal.fixed(shape.consts);
    let laws: Vec<Equation> = laws.iter().cloned().chain(given).collect();
    let mut out = None;
    let done = run(n, Shape { consts: shape.consts + goal.vars, ..shape }, &laws, (&goal.rest, &all), work, &mut |m| {
        let mut m = m.clone();
        let at = m.consts.split_off(shape.consts);
        out = Some((m, at));
        false
    });
    (out, done)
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
    fn eq(left: Tree, right: Tree, vars: usize) -> Equation {
        Equation { left, right, vars, given: Vec::new() }
    }
    fn associative() -> Equation {
        eq(op(op(v(0), v(1)), v(2)), op(v(0), op(v(1), v(2))), 3)
    }
    fn commutative() -> Equation {
        eq(op(v(0), v(1)), op(v(1), v(0)), 2)
    }
    /// $a\star e=a$、$a\star a^{-1}=e$
    fn group() -> Vec<Equation> {
        vec![associative(), eq(op(v(0), Tree::Const(0)), v(0), 1), eq(op(v(0), Tree::Inv(0, Box::new(v(0)))), Tree::Const(0), 1)]
    }

    /// 演算 1 つ。$^{-1}$ は、公理に出るときだけ
    fn shape(consts: usize, laws: &[Equation]) -> Shape {
        Shape { consts, unary: usize::from(format!("{laws:?}").contains("Inv(")), ops: 1 }
    }
    fn asked(e: &Equation) -> Goal {
        Goal { vars: e.vars, all: vec![(e.left.clone(), e.right.clone())], ..Goal::default() }
    }

    const WORK: u64 = 30_000_000;

    /// 知られている個数（同じ形を 1 つに数える）: 半群 1, 5, 24, 188、単位元のある半群 1, 2, 7, 35、群 1, 1, 1, 2, 1, 2
    #[test]
    fn known_counts() {
        let count = |n: usize, consts: usize, laws: &[Equation]| {
            let (m, done) = all(n, shape(consts, laws), laws, WORK);
            assert_eq!(done, Search::Done);
            m.len()
        };
        assert_eq!([1, 2, 3, 4].map(|n| count(n, 0, &[associative()])), [1, 5, 24, 188]);
        let monoid = [associative(), eq(op(v(0), Tree::Const(0)), v(0), 1), eq(op(Tree::Const(0), v(0)), v(0), 1)];
        assert_eq!([1, 2, 3, 4].map(|n| count(n, 1, &monoid)), [1, 2, 7, 35]);
        assert_eq!([1, 2, 3, 4, 5].map(|n| count(n, 1, &group())), [1, 1, 1, 2, 1]);
        // 公理の無い 2 元の表は 16 個、同じ形をまとめて 10 個
        assert_eq!(count(2, 0, &[]), 10);
    }

    /// 反例: 半群の交換は大きさ 2、群の交換は大きさ 6 が最小。右の単位元と右の逆元からは、左の単位元が出る（反例が無い）
    #[test]
    fn smallest_counterexamples() {
        let first = |consts: usize, laws: &[Equation], goal: &Equation, most: usize| (1..=most).find(|n| {
            let (m, done) = against(*n, shape(consts, laws), laws, &asked(goal), WORK);
            assert!(m.is_some() || done == Search::Done, "{n}");
            if let Some((m, at)) = &m {
                assert_ne!(m.value(&goal.left, at), m.value(&goal.right, at));
                let all = |e: &Equation| (0..n.pow(e.vars as u32)).all(|k| {
                    let env: Vec<u8> = (0..e.vars).map(|j| (k / n.pow(j as u32) % n) as u8).collect();
                    m.value(&e.left, &env) == m.value(&e.right, &env)
                });
                assert!(laws.iter().all(all));
            }
            m.is_some()
        });
        assert_eq!(first(0, &[associative()], &commutative(), 4), Some(2));
        assert_eq!(first(1, &group(), &commutative(), 6), Some(6));
        let left = eq(op(Tree::Const(0), v(0)), v(0), 1);
        assert_eq!(first(1, &group(), &left, 5), None);
        assert_eq!(first(1, &group()[..2], &left, 4), Some(2));
    }

    #[test]
    fn the_work_is_limited() {
        assert_eq!(all(4, shape(0, &[]), &[], 1000).1, Search::Cut);
    }

    /// 条件つきの公理: 左右の簡約のできる半群は、有限なら群（1, 1, 1, 2 個）。$\exists$ のある文: 単位元のある半群の数だけ、反例から外れる
    #[test]
    fn conditions_and_quantifiers() {
        let cancel = |l: Tree, r: Tree| Equation { left: v(1), right: v(2), vars: 3, given: vec![(l, r)] };
        let laws = [associative(), cancel(op(v(0), v(1)), op(v(0), v(2))), cancel(op(v(1), v(0)), op(v(2), v(0)))];
        assert_eq!([1, 2, 3, 4].map(|n| all(n, shape(0, &laws), &laws, WORK).0.len()), [1, 1, 1, 2]);
        // ∃e ∀a (a⋆e = a かつ e⋆a = a): 群では反例が無く、半群では元 2 個
        let unit = Goal { rest: vec![false, true], all: vec![(op(v(1), v(0)), v(1)), (op(v(0), v(1)), v(1))], ..Goal::default() };
        assert!((1..=4).all(|n| against(n, shape(0, &laws), &laws, &unit, WORK) == (None, Search::Done)));
        assert!(against(1, shape(0, &[]), &[associative()], &unit, WORK).0.is_none());
        assert!(against(2, shape(0, &[]), &[associative()], &unit, WORK).0.is_some());
    }

    /// 2 つの演算: 束（どちらも交換・結合・吸収）は 1, 1, 1, 2 個
    #[test]
    fn two_operations() {
        let on = |k: usize, l: Tree, r: Tree| Tree::Op(k, Box::new(l), Box::new(r));
        let mut laws = Vec::new();
        for k in [0, 1] {
            laws.push(eq(on(k, v(0), v(1)), on(k, v(1), v(0)), 2));
            laws.push(eq(on(k, on(k, v(0), v(1)), v(2)), on(k, v(0), on(k, v(1), v(2))), 3));
            laws.push(eq(on(k, v(0), on(1 - k, v(0), v(1))), v(0), 2));
        }
        let two = Shape { consts: 0, unary: 0, ops: 2 };
        assert_eq!([1, 2, 3, 4].map(|n| all(n, two, &laws, WORK).0.len()), [1, 1, 1, 2]);
        // 分配はしない束がある（いちばん小さくて元 5 個）
        let spread = eq(on(0, v(0), on(1, v(1), v(2))), on(1, on(0, v(0), v(1)), on(0, v(0), v(2))), 3);
        assert_eq!((1..=5).find(|n| against(*n, two, &laws, &asked(&spread), WORK).0.is_some()), Some(5));
    }
}
