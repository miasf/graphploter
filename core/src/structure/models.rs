//! 公理（演算 1 つ・定数・後ろの印 $^{-1}$ の等式）を満たす、小さい表の全部を探す（文書 43 の OP6）。
//!
//! - 表の升を 1 つずつ決め、決まった升から公理の式で決まる升を全部うめる（合わなければ戻る）
//! - 名前を付け替えただけの表は、同じものを何度も調べない: まだ出ていない元は、どれも同じなので、次の 1 つだけを試す
//! - 仕事の量（式の計算の回数）を先に決めておく。使い切ったら [`Search::Cut`] で、「全部調べた」とは言わない（時計には頼らない）

/// 項: 変数・定数・$s\star t$・$s^{-1}$
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub(crate) enum Tree {
    Var(usize),
    Const(usize),
    Op(Box<Tree>, Box<Tree>),
    Inv(Box<Tree>),
}

impl Tree {
    /// 変数に項を入れる
    pub fn put(&self, f: &dyn Fn(usize) -> Tree) -> Tree {
        match self {
            Tree::Var(v) => f(*v),
            Tree::Const(c) => Tree::Const(*c),
            Tree::Op(l, r) => Tree::Op(Box::new(l.put(f)), Box::new(r.put(f))),
            Tree::Inv(t) => Tree::Inv(Box::new(t.put(f))),
        }
    }

    /// 節の数
    pub fn size(&self) -> usize {
        match self {
            Tree::Var(_) | Tree::Const(_) => 1,
            Tree::Op(l, r) => 1 + l.size() + r.size(),
            Tree::Inv(t) => 1 + t.size(),
        }
    }

    fn inverts(&self) -> bool {
        match self {
            Tree::Var(_) | Tree::Const(_) => false,
            Tree::Op(l, r) => l.inverts() || r.inverts(),
            Tree::Inv(_) => true,
        }
    }
}

/// 等式。変数は 0, 1, …, `vars` − 1
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Equation {
    pub left: Tree,
    pub right: Tree,
    pub vars: usize,
}

/// 決めていない升
const NONE: u8 = u8::MAX;

/// 表 1 つ（元は 0, 1, …, n − 1）
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub(crate) struct Model {
    pub n: usize,
    /// 行（左の元）× n + 列（右の元）
    pub op: Vec<u8>,
    pub consts: Vec<u8>,
    /// $^{-1}$ の値（公理に出ないなら空）
    pub inv: Vec<u8>,
}

impl Model {
    /// 式の値
    pub fn value(&self, t: &Tree, env: &[u8]) -> u8 {
        match t {
            Tree::Var(v) => env[*v],
            Tree::Const(c) => self.consts[*c],
            Tree::Op(l, r) => self.op[self.value(l, env) as usize * self.n + self.value(r, env) as usize],
            Tree::Inv(t) => self.inv[self.value(t, env) as usize],
        }
    }

    /// 名前を付け替えた表のうち、並びがいちばん小さいもの（同じ形の表を 1 つに数えるため）
    fn canonical(&self) -> Model {
        let mut best = self.clone();
        let mut p: Vec<u8> = (0..self.n as u8).collect();
        permutations(&mut p, 0, &mut |p| {
            let mut m = self.clone();
            for a in 0..self.n {
                for b in 0..self.n {
                    m.op[p[a] as usize * self.n + p[b] as usize] = p[self.op[a * self.n + b] as usize];
                }
                if !self.inv.is_empty() {
                    m.inv[p[a] as usize] = p[self.inv[a] as usize];
                }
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
    consts: usize,
    inverse: bool,
    laws: &'a [Equation],
    /// 成り立ってはいけない等式（変数の無いもの。反例の元は定数にしてある）
    apart: Option<&'a Equation>,
    /// 定数・$^{-1}$・表の順の升
    cells: Vec<u8>,
    /// 残りの仕事
    work: u64,
}

impl Finder<'_> {
    fn op_at(&self) -> usize {
        self.consts + if self.inverse { self.n } else { 0 }
    }

    fn eval(&self, t: &Tree, env: &[u8]) -> Value {
        let cell = |k: usize| if self.cells[k] == NONE { Value::Cell(k) } else { Value::Known(self.cells[k]) };
        match t {
            Tree::Var(v) => Value::Known(env[*v]),
            Tree::Const(c) => cell(*c),
            Tree::Op(l, r) => match (self.eval(l, env), self.eval(r, env)) {
                (Value::Known(a), Value::Known(b)) => cell(self.op_at() + a as usize * self.n + b as usize),
                _ => Value::Unknown,
            },
            Tree::Inv(t) => match self.eval(t, env) {
                Value::Known(a) => cell(self.consts + a as usize),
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
                    match (self.eval(&law.left, &env), self.eval(&law.right, &env)) {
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
            if let Some(e) = self.apart {
                if let (Value::Known(a), Value::Known(b)) = (self.eval(&e.left, &[]), self.eval(&e.right, &[])) {
                    if a == b {
                        return false;
                    }
                }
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
            let need = if k < self.consts {
                return Some((k, top));
            } else if k < self.op_at() {
                (k - self.consts) as i32
            } else {
                let at = k - self.op_at();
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
                    let (c, o) = (self.consts, self.op_at());
                    let m = Model { n: self.n, op: self.cells[o..].to_vec(), consts: self.cells[..c].to_vec(), inv: self.cells[c..o].to_vec() };
                    if !found(&m) {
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

fn run(n: usize, consts: usize, laws: &[Equation], apart: Option<&Equation>, work: u64, found: &mut dyn FnMut(&Model) -> bool) -> Search {
    let inverse = laws.iter().chain(apart).any(|e| e.left.inverts() || e.right.inverts());
    let size = consts + if inverse { n } else { 0 } + n * n;
    let mut f = Finder { n, consts, inverse, laws, apart, cells: vec![NONE; size], work };
    f.search(-1, found).unwrap_or(Search::Done)
}

/// 元が `n` 個の、公理を満たす表（同じ形は 1 つ。小さい順）
pub(crate) fn all(n: usize, consts: usize, laws: &[Equation], work: u64) -> (Vec<Model>, Search) {
    let mut out = std::collections::BTreeSet::new();
    let done = run(n, consts, laws, None, work, &mut |m| {
        out.insert(m.canonical());
        true
    });
    (out.into_iter().collect(), done)
}

/// 元が `n` 個の、公理を満たして `goal` が成り立たない表と、そのときの変数の値
pub(crate) fn against(n: usize, consts: usize, laws: &[Equation], goal: &Equation, work: u64) -> (Option<(Model, Vec<u8>)>, Search) {
    // 反例の元を、新しい定数に
    let fixed = |t: &Tree| t.put(&|v| Tree::Const(consts + v));
    let apart = Equation { left: fixed(&goal.left), right: fixed(&goal.right), vars: 0 };
    let mut out = None;
    let done = run(n, consts + goal.vars, laws, Some(&apart), work, &mut |m| {
        let mut m = m.clone();
        let at = m.consts.split_off(consts);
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
        Tree::Op(Box::new(l), Box::new(r))
    }
    fn eq(left: Tree, right: Tree, vars: usize) -> Equation {
        Equation { left, right, vars }
    }
    fn associative() -> Equation {
        eq(op(op(v(0), v(1)), v(2)), op(v(0), op(v(1), v(2))), 3)
    }
    fn commutative() -> Equation {
        eq(op(v(0), v(1)), op(v(1), v(0)), 2)
    }
    /// $a\star e=a$、$a\star a^{-1}=e$
    fn group() -> Vec<Equation> {
        vec![associative(), eq(op(v(0), Tree::Const(0)), v(0), 1), eq(op(v(0), Tree::Inv(Box::new(v(0)))), Tree::Const(0), 1)]
    }

    const WORK: u64 = 30_000_000;

    /// 知られている個数（同じ形を 1 つに数える）: 半群 1, 5, 24, 188、単位元のある半群 1, 2, 7, 35、群 1, 1, 1, 2, 1, 2
    #[test]
    fn known_counts() {
        let count = |n: usize, consts: usize, laws: &[Equation]| {
            let (m, done) = all(n, consts, laws, WORK);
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
            let (m, done) = against(*n, consts, laws, goal, WORK);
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
        assert_eq!(all(4, 0, &[], 1000).1, Search::Cut);
    }
}
