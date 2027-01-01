//! 読んだ式の値: 1 点のまわりの展開（[`Jet`]）を成分に持つテンソル。
//!
//! 座標によらない記法も添字の式も、同じ成分の表 [`Val`] になるので、$(\nabla_XY)^k=X^i\partial_iY^k+\Gamma^k_{ij}X^iY^j$ のように混ぜて比べられる。
//!
//! - 計量は $g_{ij}=\sum_aE^a_iE^a_j$（$E$ の成分は関係の無い関数）。だから $\sqrt{|g|}=\det E$ も展開のまま計算できる
//! - 引き戻し $F^*\omega$ の $\omega$ は、別の点 $F(p)$ の展開。点は、通った写像の並びで区別する

use fieldnum::trees::CollectTree as _;
use std::collections::{BTreeMap, HashMap};
use std::rc::Rc;

use super::jet::{inv, sub, whole, Jet, Space, Values, P};
use super::read::{orders, Link, Node, Op, Slot};

pub(super) type R<T> = Result<T, String>;

/// 計算の量が大きすぎる
pub(super) const LARGE: &str = "large";
/// 1 つの表の成分の数と、計算する成分の数の守り
const WIDEST: usize = 5_000;
const MOST: usize = 1_500_000;

pub(super) fn no<T>(why: &str) -> R<T> {
    Err(why.into())
}

/// 成分の表。`up` は番号ごとに上付き（ベクトルの側）か。成分は、番号を左から並べた順
#[derive(Clone, Debug)]
pub(super) struct Val {
    pub up: Vec<bool>,
    pub c: Vec<Jet>,
    /// 転置したベクトル（横に並べた組）
    pub row: bool,
}

/// 名前の役
#[derive(Clone, Debug, PartialEq)]
pub(super) enum Role {
    /// 数の関数
    Scalar,
    Tensor(Vec<bool>),
    /// 次数の決まっていない形式（何番目か）
    Form(usize),
    Map,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Mode {
    /// 直交座標: 番号の上下を区別しない
    Plain,
    /// 定数の計量 diag(−1,1,1,1)（真なら全体の符号が逆）
    Flat(bool),
    Curved,
}

/// 名前を決める行 `T_{ij}=…`・`B=…`
#[derive(Clone, Debug)]
pub(super) struct Given {
    pub slots: Vec<Slot>,
    pub by: Rc<Node>,
}

/// 番号の並べ替えと、符号が変わるか
pub(super) type Signs = Vec<(Vec<usize>, bool)>;

/// 式を読む設定（行ごとに 1 つ）
#[derive(Clone)]
pub(super) struct Setting {
    pub roles: BTreeMap<String, Role>,
    /// 番号の付いた名前の、もとの上下
    pub ups: BTreeMap<(String, usize), Vec<bool>>,
    pub given: BTreeMap<(String, usize), Given>,
    /// 番号の入れ替えの条件
    pub signs: BTreeMap<(String, usize), Signs>,
    /// $RR^\top=I$ の行列
    pub turns: Vec<String>,
    /// 引数で決めたテンソル $T(X,Y)=\nabla_XY-\dots$: 引数の名前と右辺
    pub laws: BTreeMap<String, (Vec<String>, Rc<Node>)>,
    /// 長さの 2 乗が 1（真なら −1）のベクトル
    pub units: Vec<(String, bool)>,
    pub mode: Mode,
    /// 位置によらない定数と読む名前
    pub steady: Vec<String>,
    /// 次数の文字 p と、その次数の形式
    pub letters: BTreeMap<String, usize>,
    /// 座標と計量の決まった一覧
    pub chart: Option<super::chart::Chart>,
}

type Point = Vec<String>;
pub(super) type Env = BTreeMap<String, usize>;
type Key = (String, usize, Point);

pub(super) struct Machine<'a> {
    pub(super) set: &'a Setting,
    pub s: Rc<Space>,
    pub n: usize,
    degrees: Vec<usize>,
    pub(super) values: Values,
    /// 座標の値・計量の 2 次式の dr に入れる値・角と指数
    pub(super) places: Vec<u64>,
    pub(super) ticks: Vec<u64>,
    pub(super) known: super::functions::Known,
    /// 平方根・絶対値を使ったか
    pub(super) rooted: std::cell::Cell<bool>,
    /// 決めていない名前の値
    pub names: BTreeMap<Key, Val>,
    frames: HashMap<Point, Frame>,
    raised: HashMap<(Key, Vec<bool>), Val>,
    pub(super) memo: HashMap<(usize, Point, Vec<(String, usize)>), Val>,
    spread: HashMap<(usize, Point), (Vec<String>, Val)>,
    /// 式に出る番号の文字
    slots: HashMap<usize, Vec<String>>,
    depth: usize,
    /// 計算した成分の数（時間の守り）
    work: std::cell::Cell<usize>,
    pub most: usize,
}

struct Frame {
    metric: Val,
    inverse: Val,
    /// √|g|（座標の決まった計量では、計算しない）
    root: Option<Jet>,
    gamma: Option<Val>,
    riemann: Option<Val>,
}

fn offset(n: usize, at: &[usize]) -> usize {
    at.iter().fold(0, |k, i| k * n + i)
}

/// 番号の組の全部
pub(super) fn all(n: usize, rank: usize) -> Vec<Vec<usize>> {
    (0..rank).fold(vec![Vec::new()], |v, _| v.iter().flat_map(|a| (0..n).map(move |i| [a.as_slice(), &[i]].concat())).collect())
}

/// 1 つの項の中で、1 度だけの番号（上付きか）と、2 度出る番号
pub(super) struct Counted {
    pub free: Vec<(String, bool)>,
    pub twice: Vec<String>,
}

fn counted(v: Vec<(String, bool)>, strict: bool) -> R<Counted> {
    let mut out = Counted { free: Vec::new(), twice: Vec::new() };
    for (k, (n, up)) in v.iter().enumerate() {
        let same: Vec<bool> = v.iter().filter(|x| x.0 == *n).map(|x| x.1).collect();
        match same.len() {
            1 => out.free.push((n.clone(), *up)),
            2 if strict && same[0] == same[1] => return no("同じ高さの番号の和"),
            2 if v[..k].iter().any(|x| x.0 == *n) => {}
            2 => out.twice.push(n.clone()),
            _ => return no("番号が 3 回"),
        }
    }
    Ok(out)
}

/// 式の外から見える番号と、この式の中で和を取る番号
pub(super) fn letters(n: &Node, strict: bool) -> R<Counted> {
    let mut v: Vec<(String, bool)> = Vec::new();
    // δ の番号は、上下のどちらの役もする
    let mut loose = false;
    let add = |v: &mut Vec<(String, bool)>, x: &Node| -> R<()> {
        v.extend(letters(x, strict)?.free);
        Ok(())
    };
    let put = |v: &mut Vec<(String, bool)>, s: &Slot| v.push((s.name.clone(), s.up));
    match n {
        Node::Bare(Op::Partial(s) | Op::Nabla(s)) => put(&mut v, s),
        Node::Num(..) | Node::Bare(_) | Node::Degree(_) => {}
        Node::Sym(_, s) => s.iter().for_each(|s| put(&mut v, s)),
        Node::Delta(a, b) => {
            put(&mut v, a);
            put(&mut v, b);
        }
        Node::Add(t) => {
            let mut first: Option<Vec<(String, bool)>> = None;
            for (_, x) in t {
                let mut f = letters(x, strict)?.free;
                f.sort();
                // 数だけの 0 は、どの成分でも
                if matches!(x, Node::Num(0, _)) {
                    continue;
                }
                let names = |f: &[(String, bool)]| f.iter().map(|x| x.0.clone()).filter(|x| !x.starts_with('#')).collect::<Vec<_>>();
                if first.as_ref().is_some_and(|g| names(g) != names(&f)) {
                    return no("項ごとに番号が違う");
                }
                let marks = first.get_or_insert_with(Vec::new);
                for x in f {
                    if !marks.iter().any(|m| m.0 == x.0) {
                        marks.push(x);
                    }
                }
            }
            return Ok(Counted { free: first.unwrap_or_default(), twice: Vec::new() });
        }
        Node::Term(t) => {
            loose = t.iter().any(|x| matches!(x.1, Node::Delta(..)));
            t.iter().try_for_each(|(_, x)| add(&mut v, x))?;
        }
        Node::Pow(a, _) => {
            let c = letters(a, strict)?;
            if c.free.iter().any(|x| !x.0.starts_with('#')) {
                return no("番号の付いた成分の累乗");
            }
            return Ok(Counted { free: c.free, twice: Vec::new() });
        }
        Node::Turned(a) | Node::Int(_, _, a) | Node::Func(_, a) => add(&mut v, a)?,
        Node::Pre(op, a) => {
            match op {
                Op::Partial(s) | Op::Nabla(s) => put(&mut v, s),
                Op::Along(x) | Op::Lie(x) | Op::Inside(x) | Op::Pull(x) => add(&mut v, x)?,
                _ => {}
            }
            add(&mut v, a)?;
        }
        Node::Bracket(a, b) | Node::Inner(a, b) | Node::After(a, b) => {
            add(&mut v, a)?;
            add(&mut v, b)?;
        }
        Node::Call(f, a) => {
            add(&mut v, f)?;
            a.iter().try_for_each(|x| add(&mut v, x))?;
        }
        Node::Sum(i, _, a) => {
            // Σ の下の番号は、ここで和を取る
            let free = letters(a, strict)?.free.into_iter().filter(|x| x.0 != *i).collect();
            return Ok(Counted { free, twice: Vec::new() });
        }
        Node::Table(_, t) => t.iter().try_for_each(|x| add(&mut v, x))?,
        Node::Part(a, s) => {
            add(&mut v, a)?;
            s.iter().for_each(|s| put(&mut v, s));
        }
    }
    counted(v, strict && !loose)
}

/// 指数 p/2（p は奇数）の p
pub(super) fn halves(e: &Node) -> Option<i64> {
    match e {
        Node::Num(p, 2) if p % 2 != 0 => Some(*p),
        Node::Term(v) => match &v[..] {
            [(_, Node::Num(p, 1)), (Link::Over, Node::Num(2, 1))] if p % 2 != 0 && (1..8).contains(p) => Some(*p),
            _ => None,
        },
        Node::Add(v) => match &v[..] {
            [(true, x)] => halves(x).map(|p| -p),
            _ => None,
        },
        _ => None,
    }
}

fn digit(n: &str) -> Option<usize> {
    n.strip_prefix('#')?.split_once('.')?.1.parse().ok()
}

impl<'a> Machine<'a> {
    pub(super) fn new(set: &'a Setting, n: usize, order: usize, degrees: Vec<usize>, seed: u64) -> Machine<'a> {
        Machine { set, s: Space::new(n, order), n, degrees, values: Values(seed), places: Vec::new(), ticks: Vec::new(), known: Default::default(), rooted: Default::default(), names: BTreeMap::new(), frames: HashMap::new(), raised: HashMap::new(), memo: HashMap::new(), spread: HashMap::new(), slots: HashMap::new(), depth: 0, work: Default::default(), most: MOST }
    }

    /// 決めていない名前の値だけを残して、計算の途中を忘れる（値を書き換えた後）
    pub(super) fn forget(&mut self) {
        self.raised.clear();
        self.memo.clear();
        self.spread.clear();
        self.depth = 0;
    }

    fn strict(&self) -> bool {
        self.set.mode != Mode::Plain
    }

    fn scalar(&self, j: Jet) -> Val {
        Val { up: Vec::new(), c: vec![j], row: false }
    }

    fn number(&self, v: u64) -> Val {
        self.scalar(Jet::number(&self.s, v))
    }

    fn at(&self, l: &str, env: &Env) -> R<usize> {
        if let Some(k) = env.get(l) {
            return Ok(*k);
        }
        match digit(l) {
            Some(k) if (1..=self.n).contains(&k) => Ok(k - 1),
            Some(_) => no("番号が 1 から次元までの数でない"),
            None => no("決まらない番号"),
        }
    }

    fn mul(&self, a: &Jet, b: &Jet) -> R<Jet> {
        a.times(b, &self.s)
    }

    /// 積 a·b の和
    fn total(&self, v: impl Iterator<Item = (Jet, Jet)>) -> R<Jet> {
        let mut t = Jet::zero(&self.s);
        for (a, b) in v {
            t = t.plus(&self.mul(&a, &b)?, &self.s);
        }
        Ok(t)
    }

    fn sum_jets(&self, v: impl Iterator<Item = Jet>) -> Jet {
        v.fold(Jet::zero(&self.s), |a, b| a.plus(&b, &self.s))
    }

    /// 番号の組の全部。計算の量が大きすぎれば、途中で帰る
    pub(super) fn groups(&self, rank: usize) -> R<Vec<Vec<usize>>> {
        let count = self.n.checked_pow(rank as u32).ok_or(LARGE)?;
        let work = self.work.get() + count * (1 + self.s.exps.len() / 8);
        self.work.set(work);
        if count > WIDEST || work > self.most {
            return no(LARGE);
        }
        Ok(all(self.n, rank))
    }

    /// 番号 `rank` 個の、成分ごとの計算
    fn table(&self, rank: usize, f: impl Fn(&[usize]) -> R<Jet>) -> R<Vec<Jet>> {
        self.groups(rank)?.iter().map(|at| f(at)).collect()
    }

    // ---- 決めていない名前 ----

    fn fresh(&mut self, steady: bool) -> Jet {
        let mut j = Jet::random(&self.s, &mut self.values);
        if steady {
            j.c[1..].iter_mut().for_each(|x| *x = 0);
        }
        j
    }

    /// 決めていない名前 `name`（番号 `up.len()` 個）の値
    fn unknown(&mut self, name: &str, up: &[bool], form: bool, pt: &Point) -> R<Val> {
        let key = (name.to_string(), up.len(), pt.clone());
        if let Some(v) = self.names.get(&key) {
            return Ok(v.clone());
        }
        let steady = self.set.steady.iter().any(|s| s == name);
        let turning = up.len() == 2 && self.set.turns.iter().any(|t| t == name);
        let unit = self.set.units.iter().find(|u| u.0 == name).filter(|_| up.len() == 1).map(|u| u.1);
        let v = if turning {
            self.turn()?
        } else if let Some(minus) = unit {
            self.unit(up[0], minus, steady, pt)?
        } else {
            let c = (0..self.n.pow(up.len() as u32)).map(|_| self.fresh(steady)).collect();
            Val { up: up.to_vec(), c, row: false }
        };
        let v = self.shaped(name, v, form)?;
        self.names.insert(key, v.clone());
        Ok(v)
    }

    /// 形式の反対称・対称の条件に合わせる
    pub(super) fn shaped(&self, name: &str, v: Val, form: bool) -> R<Val> {
        let v = if form { Val { c: self.alternating(v.up.len(), |at| self.turned(&v, at, &orders(v.up.len())))?, ..v } } else { v };
        let rank = v.up.len();
        let Some(rules) = self.set.signs.get(&(name.to_string(), rank)) else { return Ok(v) };
        // 条件の並べ替えが作る群の全部で足す
        let mut group: Signs = vec![((0..rank).collect(), false)];
        let mut k = 0;
        while k < group.len() {
            for (p, odd) in rules {
                let next: Vec<usize> = p.iter().map(|i| group[k].0[*i]).collect();
                let minus = group[k].1 != *odd;
                match group.iter().find(|g| g.0 == next) {
                    Some(g) if g.1 != minus => return Ok(Val { c: vec![Jet::zero(&self.s); v.c.len()], ..v }),
                    Some(_) => {}
                    None => group.push((next, minus)),
                }
            }
            k += 1;
        }
        self.over(&v, &group)
    }

    fn over(&self, v: &Val, group: &[(Vec<usize>, bool)]) -> R<Val> {
        Ok(Val { up: v.up.clone(), c: self.table(v.up.len(), |at| self.turned(v, at, group))?, row: false })
    }

    /// 並べ替えた成分の和
    fn turned(&self, v: &Val, at: &[usize], group: &[(Vec<usize>, bool)]) -> R<Jet> {
        Ok(self.sum_jets(group.iter().map(|(p, minus)| {
            let j = &v.c[offset(self.n, &p.iter().map(|i| at[*i]).collect::<Vec<_>>())];
            if *minus { j.scaled(P - 1) } else { j.clone() }
        })))
    }

    /// 反対称な表: 番号が小さい順の成分だけを計算して、並べ替えの符号で埋める
    fn alternating(&self, rank: usize, f: impl Fn(&[usize]) -> R<Jet>) -> R<Vec<Jet>> {
        let mut out = vec![Jet::zero(&self.s); self.n.pow(rank as u32)];
        let orders = orders(rank);
        for at in self.groups(rank)?.into_iter().filter(|at| at.windows(2).all(|w| w[0] < w[1])) {
            let j = f(&at)?;
            for (p, minus) in &orders {
                out[offset(self.n, &p.iter().map(|i| at[*i]).collect::<Vec<_>>())] = if *minus { j.scaled(P - 1) } else { j.clone() };
            }
        }
        // 番号の足りない表の 0 も、展開の次数をそろえる
        Ok(out)
    }

    /// 長さの 2 乗が ±1 のベクトル: 座標軸 e から、関係の無い w の向きへ進んで、もう一度同じ面に当たる点 $e-2\frac{e\cdot w}{w\cdot w}w$
    fn unit(&mut self, up: bool, minus: bool, steady: bool, pt: &Point) -> R<Val> {
        let sign = match self.set.mode {
            Mode::Plain if !minus => 1,
            // 計量 diag(∓1,±1,…) の、向きの合う軸
            Mode::Flat(other) => usize::from(minus == other),
            _ => return no("単位ベクトル"),
        };
        let axis = if self.set.mode == Mode::Plain { 0 } else { sign };
        let w = Val { up: vec![up], c: (0..self.n).map(|_| self.fresh(steady)).collect(), row: false };
        let low = self.fitted(&w, &[!up], pt)?;
        let length = self.total(w.c.iter().cloned().zip(low.c.iter().cloned()))?;
        let by = self.mul(&low.c[axis], &length.inverse(&self.s)?)?.scaled(sub(0, 2));
        let c = w.c.iter().enumerate().map(|(k, j)| Ok(self.mul(j, &by)?.plus(&Jet::number(&self.s, u64::from(k == axis)), &self.s))).collect::<R<_>>()?;
        Ok(Val { up: vec![up], c, row: false })
    }

    /// 直交行列 $(I-A)(I+A)^{-1}$（$A$ は反対称。行列式が −1 のものも出す）
    fn turn(&mut self) -> R<Val> {
        let (n, s) = (self.n, self.s.clone());
        let mut a = vec![0u64; n * n];
        for i in 0..n {
            for j in 0..i {
                a[i * n + j] = self.values.next();
                a[j * n + i] = sub(0, a[i * n + j]);
            }
        }
        let minus = self.values.next() % 2 == 1;
        let one = |k: usize| u64::from(k / n == k % n);
        let plus: Vec<Jet> = (0..n * n).map(|k| Jet::number(&s, super::jet::add(one(k), a[k]))).collect();
        let less: Vec<Jet> = (0..n * n).map(|k| Jet::number(&s, sub(one(k), a[k]))).collect();
        let (inverse, _) = self.solve(plus)?;
        let c = self.table(2, |at| {
            let t = self.total((0..n).map(|l| (less[at[0] * n + l].clone(), inverse[l * n + at[1]].clone())))?;
            Ok(if minus { t.scaled(P - 1) } else { t })
        })?;
        Ok(Val { up: vec![false, false], c, row: false })
    }

    /// 逆行列と行列式
    fn solve(&self, mut m: Vec<Jet>) -> R<(Vec<Jet>, Jet)> {
        let (n, s) = (self.n, &self.s);
        let mut out: Vec<Jet> = (0..n * n).map(|k| Jet::number(s, u64::from(k / n == k % n))).collect();
        let mut det = Jet::number(s, 1);
        for c in 0..n {
            let p = (c..n).find(|r| m[r * n + c].value() != 0).ok_or("逆行列が無い")?;
            if p != c {
                for j in 0..n {
                    m.swap(p * n + j, c * n + j);
                    out.swap(p * n + j, c * n + j);
                }
                det = det.scaled(P - 1);
            }
            det = det.times(&m[c * n + c], s)?;
            let by = m[c * n + c].inverse(s)?;
            for j in 0..n {
                m[c * n + j] = m[c * n + j].times(&by, s)?;
                out[c * n + j] = out[c * n + j].times(&by, s)?;
            }
            for r in (0..n).filter(|r| *r != c) {
                let f = m[r * n + c].scaled(P - 1);
                if f.c.iter().all(|x| *x == 0) {
                    continue;
                }
                for j in 0..n {
                    m[r * n + j] = m[r * n + j].plus(&f.times(&m[c * n + j], s)?, s);
                    out[r * n + j] = out[r * n + j].plus(&f.times(&out[c * n + j], s)?, s);
                }
            }
        }
        Ok((out, det))
    }

    // ---- 計量 ----

    fn frame(&mut self, pt: &Point) -> R<()> {
        if self.frames.contains_key(pt) {
            return Ok(());
        }
        let (n, s) = (self.n, self.s.clone());
        let diagonal = |f: &dyn Fn(usize) -> u64| -> Vec<Jet> { (0..n * n).map(|k| Jet::number(&s, if k / n == k % n { f(k % n) } else { 0 })).collect() };
        let given = self.measured()?;
        let (metric, root) = match self.set.mode {
            _ if given.is_some() => {
                let g = given.unwrap_or_default();
                // √|g|（使う式だけが、平方数でない値をやり直す）
                let root = self.solve(g.clone()).ok().and_then(|(_, d)| {
                    let before = self.rooted.get();
                    let r = self.square_root(&self.size(&d)).ok();
                    self.rooted.set(before);
                    r
                });
                (g, root)
            }
            Mode::Plain => (diagonal(&|_| 1), Some(Jet::number(&s, 1))),
            Mode::Flat(minus) => (diagonal(&|k| if (k == 0) != minus { P - 1 } else { 1 }), Some(Jet::number(&s, 1))),
            Mode::Curved => {
                let e: Vec<Jet> = (0..n * n).map(|_| self.fresh(false)).collect();
                let g = self.table(2, |at| self.total((0..n).map(|a| (e[a * n + at[0]].clone(), e[a * n + at[1]].clone()))))?;
                (g, Some(self.solve(e)?.1))
            }
        };
        let inverse = self.solve(metric.clone())?.0;
        self.frames.insert(pt.clone(), Frame { metric: Val { up: vec![false, false], c: metric, row: false }, inverse: Val { up: vec![true, true], c: inverse, row: false }, root, gamma: None, riemann: None });
        Ok(())
    }

    fn metric(&mut self, pt: &Point) -> R<Val> {
        self.frame(pt)?;
        Ok(self.frames[pt].metric.clone())
    }

    fn inverse(&mut self, pt: &Point) -> R<Val> {
        self.frame(pt)?;
        Ok(self.frames[pt].inverse.clone())
    }

    fn root(&mut self, pt: &Point) -> R<Jet> {
        self.frame(pt)?;
        if self.set.chart.is_some() {
            self.rooted.set(true);
        }
        self.frames[pt].root.clone().ok_or_else(|| "計量の平方根".into())
    }

    /// $\Gamma^k_{ij}$（`[k][i][j]`）
    fn gamma(&mut self, pt: &Point) -> R<Val> {
        self.frame(pt)?;
        if let Some(g) = &self.frames[pt].gamma {
            return Ok(g.clone());
        }
        let (n, s) = (self.n, self.s.clone());
        let (g, h) = (self.metric(pt)?, self.inverse(pt)?);
        let d = self.table(3, |a| g.c[a[0] * n + a[1]].diff(a[2], &s))?;
        let at = |i: usize, j: usize, k: usize| &d[offset(n, &[i, j, k])];
        let half = inv(2).unwrap_or(0);
        let low = self.table(3, |a| {
            let (l, i, j) = (a[0], a[1], a[2]);
            Ok(at(j, l, i).plus(at(i, l, j), &s).plus(&at(i, j, l).scaled(P - 1), &s).scaled(half))
        })?;
        let c = self.table(3, |a| self.total((0..n).map(|l| (h.c[a[0] * n + l].clone(), low[offset(n, &[l, a[1], a[2]])].clone()))))?;
        let out = Val { up: vec![true, false, false], c, row: false };
        if let Some(f) = self.frames.get_mut(pt) {
            f.gamma = Some(out.clone());
        }
        Ok(out)
    }

    /// $R^k{}_{lij}=\partial_i\Gamma^k_{jl}-\partial_j\Gamma^k_{il}+\Gamma^k_{ia}\Gamma^a_{jl}-\Gamma^k_{ja}\Gamma^a_{il}$
    fn riemann(&mut self, pt: &Point) -> R<Val> {
        if let Some(g) = self.set.given.get(&("R".to_string(), 4)).cloned() {
            let v = self.by_row("R", 4, &g, pt)?;
            return self.fitted(&v, &[true, false, false, false], pt);
        }
        self.frame(pt)?;
        if let Some(g) = &self.frames[pt].riemann {
            return Ok(g.clone());
        }
        let (n, s) = (self.n, self.s.clone());
        let g = self.gamma(pt)?;
        let at = |k: usize, i: usize, j: usize| &g.c[offset(n, &[k, i, j])];
        let mut c = vec![Jet::zero(&s); n.pow(4)];
        for a in all(n, 4) {
            let (k, l, i, j) = (a[0], a[1], a[2], a[3]);
            if i >= j {
                continue;
            }
            let mut t = at(k, j, l).diff(i, &s)?.plus(&at(k, i, l).diff(j, &s)?.scaled(P - 1), &s);
            for m in 0..n {
                t = t.plus(&at(k, i, m).times(at(m, j, l), &s)?, &s);
                t = t.plus(&at(k, j, m).times(at(m, i, l), &s)?.scaled(P - 1), &s);
            }
            c[offset(n, &[k, l, j, i])] = t.scaled(P - 1);
            c[offset(n, &a)] = t;
        }
        let out = Val { up: vec![true, false, false, false], c, row: false };
        if let Some(f) = self.frames.get_mut(pt) {
            f.riemann = Some(out.clone());
        }
        Ok(out)
    }

    fn ricci(&mut self, pt: &Point) -> R<Val> {
        if let Some(g) = self.set.given.get(&("R".to_string(), 2)).cloned() {
            let v = self.by_row("R", 2, &g, pt)?;
            return self.fitted(&v, &[false, false], pt);
        }
        let r = self.riemann(pt)?;
        let n = self.n;
        let c = self.table(2, |a| Ok(self.sum_jets((0..n).map(|k| r.c[offset(n, &[k, a[0], k, a[1]])].clone()))))?;
        Ok(Val { up: vec![false, false], c, row: false })
    }

    pub(super) fn scalar_curvature(&mut self, pt: &Point) -> R<Jet> {
        let (r, h) = (self.ricci(pt)?, self.inverse(pt)?);
        self.total(r.c.into_iter().zip(h.c))
    }

    /// 番号 k を上げ下げする
    fn moved(&mut self, v: &Val, k: usize, pt: &Point) -> R<Val> {
        let g = if v.up[k] { self.metric(pt)? } else { self.inverse(pt)? };
        let n = self.n;
        let mut up = v.up.clone();
        up[k] = !up[k];
        let c = self.table(up.len(), |at| {
            self.total((0..n).map(|m| {
                let mut b = at.to_vec();
                b[k] = m;
                (g.c[at[k] * n + m].clone(), v.c[offset(n, &b)].clone())
            }))
        })?;
        Ok(Val { up, c, row: false })
    }

    fn fitted(&mut self, v: &Val, up: &[bool], pt: &Point) -> R<Val> {
        if v.up.len() != up.len() {
            return no("番号の数が違う");
        }
        let mut v = v.clone();
        if self.strict() {
            for k in 0..up.len() {
                if v.up[k] != up[k] {
                    v = self.moved(&v, k, pt)?;
                }
            }
        }
        Ok(v)
    }

    // ---- 名前 ----

    /// 番号の付いていない名前の値
    fn bare_name(&mut self, name: &str, pt: &Point) -> R<Val> {
        if let Some(v) = self.on_chart(name)? {
            return Ok(v);
        }
        if let Some(g) = self.set.given.get(&(name.to_string(), 0)).cloned() {
            return self.by_row(name, 0, &g, pt);
        }
        let role = self.set.roles.get(name).cloned();
        // 成分で決めた名前を、番号を付けずに使う
        if !matches!(role, Some(Role::Scalar)) && !(name == "R" && self.set.mode == Mode::Curved) {
            if let Some((r, g)) = self.set.given.iter().find(|((n, _), _)| n == name).map(|(k, g)| (k.1, g.clone())) {
                return self.by_row(name, r, &g, pt);
            }
        }
        match role {
            Some(Role::Scalar) => self.unknown(name, &[], false, pt),
            // 単位行列
            Some(Role::Tensor(up)) if name == "I" && self.set.mode == Mode::Plain && up.len() == 2 => self.metric(pt),
            Some(Role::Tensor(up)) => self.unknown(name, &up, false, pt),
            Some(Role::Form(k)) => {
                let d = *self.degrees.get(k).ok_or("次数")?;
                self.unknown(name, &vec![false; d], true, pt)
            }
            Some(Role::Map) => no("写像の値"),
            None if self.set.mode != Mode::Curved => no("役の決まらない名前"),
            None => match name {
                "g" => self.metric(pt),
                "Ric" => self.ricci(pt),
                "R" => {
                    let j = self.scalar_curvature(pt)?;
                    Ok(self.scalar(j))
                }
                _ => no("役の決まらない名前"),
            },
        }
    }

    /// 上の行で決めた名前の値（番号 `rank` 個）
    fn by_row(&mut self, name: &str, rank: usize, g: &Given, pt: &Point) -> R<Val> {
        // 名前の字と紛れない鍵
        let key = ((format!("={name}"), rank, pt.clone()), Vec::new());
        if let Some(v) = self.raised.get(&key) {
            return Ok(v.clone());
        }
        self.depth += 1;
        if self.depth > 12 {
            return no("決める行が循環している");
        }
        let out = if rank == 0 {
            self.val(&g.by, &Env::new(), pt)?
        } else {
            let mut c = Vec::new();
            for at in self.groups(rank)? {
                let env: Env = g.slots.iter().map(|s| s.name.clone()).zip(at).collect_tree();
                let v = self.val(&g.by, &env, pt)?;
                if !v.up.is_empty() {
                    return no("成分でない右辺");
                }
                c.extend(v.c);
            }
            Val { up: g.slots.iter().map(|s| s.up).collect(), c, row: false }
        };
        self.depth -= 1;
        self.raised.insert(key, out.clone());
        Ok(out)
    }

    /// 番号 `slots` の付いた名前の、成分の表
    fn indexed(&mut self, name: &str, slots: &[Slot], pt: &Point) -> R<Val> {
        let rank = slots.len();
        for r in [rank, 0] {
            if r == 0 && name == "R" && self.set.mode == Mode::Curved {
                break;
            }
            // 数 T=T^i_i と、成分 T_{ij}
            if r == 0 && self.set.ups.contains_key(&(name.to_string(), rank)) {
                break;
            }
            if let Some(g) = self.set.given.get(&(name.to_string(), r)).cloned() {
                return self.by_row(name, r, &g, pt);
            }
        }
        // 番号の無い名前と同じもの（形式 ω と ω_{ij}、場 X と X^i）
        if let Some(up) = self.set.ups.get(&(name.to_string(), rank)).cloned() {
            let form = matches!(self.set.roles.get(name), Some(Role::Form(_)));
            return self.unknown(name, &up, form, pt);
        }
        match (name, rank) {
            ("g", 2) if slots.iter().all(|s| s.up) => self.inverse(pt),
            ("g", 2) => self.metric(pt),
            ("eta", 2) if matches!(self.set.mode, Mode::Flat(_)) => self.metric(pt),
            ("Gamma", 3) => self.gamma(pt),
            ("R" | "Riem", 4) => self.riemann(pt),
            ("R" | "Ric", 2) => self.ricci(pt),
            ("G", 2) => {
                let (r, g, s) = (self.ricci(pt)?, self.metric(pt)?, self.scalar_curvature(pt)?);
                let by = s.scaled(sub(0, inv(2).unwrap_or(0)));
                let c = r.c.iter().zip(&g.c).map(|(a, b)| Ok(a.plus(&self.mul(&by, b)?, &self.s))).collect::<R<_>>()?;
                Ok(Val { c, ..r })
            }
            ("varepsilon" | "epsilon", _) if rank == self.n => {
                let root = self.root(pt)?;
                let mut c = vec![Jet::zero(&self.s); self.n.pow(rank as u32)];
                for (p, odd) in orders(rank) {
                    c[offset(self.n, &p)] = if odd { root.scaled(P - 1) } else { root.clone() };
                }
                Ok(Val { up: vec![false; rank], c, row: false })
            }
            // 座標 x^i
            ("x", 1) => {
                let key = ("x".to_string(), 1, pt.clone());
                if !self.names.contains_key(&key) {
                    let c = (0..self.n).map(|v| {
                        let at = self.values.next();
                        Jet::coordinate(&self.s, v, at)
                    }).collect();
                    self.names.insert(key.clone(), Val { up: vec![true], c, row: false });
                }
                Ok(self.names[&key].clone())
            }
            _ => no("役の決まらない名前"),
        }
    }

    // ---- 式 ----

    /// 式の値。1 つの項に 2 度出る番号は足す
    pub(super) fn val(&mut self, n: &Node, env: &Env, pt: &Point) -> R<Val> {
        if let Node::Num(a, b) = n {
            return Ok(self.number(super::jet::mul(whole(*a), inv(whole(*b)).ok_or("0 で割る形")?)));
        }
        let c = letters(n, self.strict())?;
        let keep = !matches!(n, Node::Sym(..) | Node::Delta(..));
        let near = if env.is_empty() || !keep { Vec::new() } else { self.within(n, env) };
        let key = (std::ptr::from_ref(n) as usize, pt.clone(), near);
        if keep {
            if let Some(v) = self.memo.get(&key) {
                return Ok(v.clone());
            }
        }
        let twice: Vec<String> = c.twice.into_iter().filter(|l| !env.contains_key(l)).collect();
        let out = if twice.is_empty() {
            self.raw(n, env, pt)?
        } else {
            let mut total: Option<Val> = None;
            for at in self.groups(twice.len())? {
                let mut now = env.clone();
                now.extend(twice.iter().cloned().zip(at));
                let v = self.raw(n, &now, pt)?;
                total = Some(match total {
                    None => v,
                    Some(t) => self.plus(&t, &v)?,
                });
            }
            total.ok_or("和")?
        };
        if keep {
            self.memo.insert(key, out.clone());
        }
        Ok(out)
    }

    /// 式のどこかに出る番号の、決まっている値（Σ で値を決めた番号は、中の項で 2 度出ることもある）
    fn within(&mut self, n: &Node, env: &Env) -> Vec<(String, usize)> {
        let at = std::ptr::from_ref(n) as usize;
        let names = self.slots.entry(at).or_insert_with(|| {
            let mut out = std::collections::BTreeSet::new();
            super::visit(n, &mut |x| {
                let mut put = |s: &Slot| {
                    out.insert(s.name.clone());
                };
                match x {
                    Node::Sym(_, s) | Node::Part(_, s) => s.iter().for_each(&mut put),
                    Node::Delta(a, b) => [a, b].into_iter().for_each(&mut put),
                    Node::Pre(Op::Partial(s) | Op::Nabla(s), _) => put(s),
                    _ => {}
                }
            });
            out.into_iter().collect()
        });
        names.iter().filter_map(|l| env.get(l).map(|k| (l.clone(), *k))).collect()
    }

    fn plus(&self, a: &Val, b: &Val) -> R<Val> {
        let blank = |v: &Val| v.up.is_empty() && v.c[0].c.iter().all(|x| *x == 0);
        if a.up.len() != b.up.len() || a.row != b.row {
            return if blank(a) { Ok(b.clone()) } else if blank(b) { Ok(a.clone()) } else { no("成分の数が違う和") };
        }
        if self.strict() && a.up != b.up {
            return no("番号の上下が違う和");
        }
        Ok(Val { up: a.up.clone(), c: a.c.iter().zip(&b.c).map(|(x, y)| x.plus(y, &self.s)).collect(), row: a.row })
    }

    fn scale(&self, v: &Val, by: &Jet) -> R<Val> {
        Ok(Val { up: v.up.clone(), c: v.c.iter().map(|x| self.mul(x, by)).collect::<R<_>>()?, row: v.row })
    }

    /// 番号の値が決まった後の値
    fn raw(&mut self, n: &Node, env: &Env, pt: &Point) -> R<Val> {
        match n {
            Node::Num(..) => self.val(n, env, pt),
            Node::Sym(name, s) if s.is_empty() => {
                // 次元の文字
                if name == "n" && self.strict() && !self.set.given.contains_key(&("n".into(), 0)) && !matches!(self.set.roles.get("n"), Some(Role::Tensor(_))) {
                    return Ok(self.number(self.n as u64));
                }
                self.bare_name(name, pt)
            }
            // 座標の場 ∂_φ
            Node::Sym(name, s) if name == "∂" => {
                let k = self.at(&s[0].name, env)?;
                Ok(Val { up: vec![true], c: (0..self.n).map(|m| Jet::number(&self.s, u64::from(m == k))).collect(), row: false })
            }
            // f_(rr)
            Node::Sym(name, s) if self.is_partial(name) && s.iter().all(|s| !s.up) => {
                let mut v = self.bare_name(name, pt)?;
                for x in s {
                    let k = self.at(&x.name, env)?;
                    v = Val { c: v.c.iter().map(|j| j.diff(k, &self.s)).collect::<R<_>>()?, ..v };
                }
                Ok(v)
            }
            Node::Sym(name, s) => {
                let up: Vec<bool> = s.iter().map(|x| x.up).collect();
                let key = ((name.clone(), s.len(), pt.clone()), up.clone());
                if !self.raised.contains_key(&key) {
                    let v = self.indexed(name, s, pt)?;
                    let v = self.fitted(&v, &up, pt)?;
                    self.raised.insert(key.clone(), v);
                }
                let at = s.iter().map(|x| self.at(&x.name, env)).collect::<R<Vec<_>>>()?;
                let j = self.raised[&key].c[offset(self.n, &at)].clone();
                Ok(self.scalar(j))
            }
            Node::Delta(a, b) => {
                let (a, b) = (self.at(&a.name, env)?, self.at(&b.name, env)?);
                Ok(self.number(u64::from(a == b)))
            }
            Node::Add(t) => {
                let mut total: Option<Val> = None;
                for (minus, x) in t {
                    let v = self.val(x, env, pt)?;
                    let v = if *minus { Val { c: v.c.iter().map(|j| j.scaled(P - 1)).collect(), ..v } } else { v };
                    total = Some(match total {
                        None => v,
                        Some(t) => self.plus(&t, &v)?,
                    });
                }
                total.ok_or_else(|| "空の和".into())
            }
            Node::Term(t) => self.product(t, env, pt),
            Node::Pow(a, e) => self.power(a, e, env, pt),
            Node::Turned(a) => {
                let v = self.val(a, env, pt)?;
                let n = self.n;
                match v.up.len() {
                    1 => Ok(Val { row: !v.row, ..v }),
                    2 if !self.strict() => Ok(Val { c: (0..v.c.len()).map(|k| v.c[k % n * n + k / n].clone()).collect(), ..v }),
                    _ => no("転置"),
                }
            }
            Node::Pre(op, x) => self.operated(op, x, env, pt),
            Node::Bare(_) => no("相手の無い演算"),
            Node::Bracket(a, b) => {
                let (x, y) = (self.val(a, env, pt)?, self.val(b, env, pt)?);
                if x.up != [true] || y.up != [true] {
                    return no("場でない括弧積");
                }
                self.lie(&x, &y)
            }
            Node::Call(f, a) => self.call(f, a, env, pt),
            Node::Inner(a, b) => {
                let (x, y) = (self.val(a, env, pt)?, self.val(b, env, pt)?);
                let j = self.paired(&x, &y, pt)?;
                Ok(self.scalar(j))
            }
            Node::After(f, g) => {
                let v = self.operated(&Op::Pull(g.clone()), f, env, pt)?;
                if v.up.is_empty() { Ok(v) } else { no("合成") }
            }
            Node::Sum(i, most, x) => {
                if most.is_some_and(|m| m != self.n) {
                    return no("和の範囲が次元と違う");
                }
                let mut total: Option<Val> = None;
                for k in 0..self.n {
                    let mut now = env.clone();
                    now.insert(i.clone(), k);
                    let v = self.val(x, &now, pt)?;
                    total = Some(match total {
                        None => v,
                        Some(t) => self.plus(&t, &v)?,
                    });
                }
                total.ok_or_else(|| "和".into())
            }
            Node::Part(x, s) => {
                let v = self.val(x, env, pt)?;
                let up: Vec<bool> = s.iter().map(|x| x.up).collect();
                let v = self.fitted(&v, &up, pt)?;
                let at = s.iter().map(|x| self.at(&x.name, env)).collect::<R<Vec<_>>>()?;
                Ok(self.scalar(v.c[offset(self.n, &at)].clone()))
            }
            Node::Func(f, x) => {
                let v = self.val(x, env, pt)?;
                if !v.up.is_empty() {
                    return no("成分の並びの関数");
                }
                let j = self.function(f, &v.c[0])?;
                Ok(self.scalar(j))
            }
            Node::Int(..) | Node::Table(..) => no("積分か表だけの式"),
            Node::Degree(_) => {
                let k = self.integer(n)?;
                Ok(self.number(whole(k)))
            }
        }
    }

    /// 次数・次元の整数の式
    fn integer(&self, n: &Node) -> R<i64> {
        let degree = |name: &str| match self.set.roles.get(name) {
            Some(Role::Form(k)) => self.degrees.get(*k).map(|d| *d as i64),
            _ => self.set.ups.keys().find(|k| k.0 == name).map(|k| k.1 as i64),
        };
        let nth = |k: usize| self.degrees.get(k).map(|d| *d as i64).ok_or_else(|| "次数の文字".to_string());
        Ok(match n {
            Node::Num(a, 1) => *a,
           Node::Sym(l, s) if s.is_empty() && self.set.letters.contains_key(l) => nth(self.set.letters[l])?,
            Node::Sym(l, s) if s.is_empty() => match l.as_str() {
                "n" | "m" => self.n as i64,
                "p" | "k" => nth(0)?,
                "q" | "l" => nth(1)?,
                "r" => nth(2)?,
                _ => return no("指数の文字"),
            },
            Node::Degree(x) | Node::Pre(Op::Abs, x) => match &**x {
                Node::Sym(l, s) if s.is_empty() => degree(l).ok_or("次数")?,
                _ => return no("次数"),
            },
            Node::Add(v) => v.iter().try_fold(0, |t, (minus, x)| self.integer(x).map(|k| if *minus { t - k } else { t + k }))?,
            Node::Term(v) if v.iter().all(|x| matches!(x.0, Link::Near | Link::Dot)) => v.iter().try_fold(1, |t, (_, x)| self.integer(x).map(|k| t * k))?,
            // p(n-p) は、呼び出しと同じ字
            Node::Call(f, a) if a.len() == 1 => self.integer(f)? * self.integer(&a[0])?,
            _ => return no("指数"),
        })
    }

    fn power(&mut self, a: &Node, e: &Node, env: &Env, pt: &Point) -> R<Val> {
        // (-1)^{pq}
        if let Node::Add(v) = a {
            if matches!(v[..], [(true, Node::Num(1, 1))]) {
                let k = self.integer(e)?;
                return Ok(self.number(if k.rem_euclid(2) == 1 { P - 1 } else { 1 }));
            }
        }
        // x^{3/2}・x^{-1/2}
        if let (Some(p), true) = (halves(e), self.set.chart.is_some() || self.set.mode == Mode::Plain) {
            let v = self.val(a, env, pt)?;
            if !v.up.is_empty() {
                return no("累乗");
            }
            let r = self.square_root(&v.c[0])?;
            let r = if p < 0 { r.inverse(&self.s)? } else { r };
            let j = (1..p.unsigned_abs()).try_fold(r.clone(), |t, _| self.mul(&t, &r))?;
            return Ok(self.scalar(j));
        }
        let Node::Num(k, 1) = *e else {
            if !matches!(e, Node::Add(v) if matches!(v[..], [(true, Node::Num(1, 1))])) {
                return no("累乗");
            }
            let v = self.val(a, env, pt)?;
            if v.up.is_empty() {
                return Ok(self.scalar(v.c[0].inverse(&self.s)?));
            }
            if v.up.len() != 2 || self.strict() {
                return no("逆");
            }
            return Ok(Val { c: self.solve(v.c)?.0, up: v.up, row: false });
        };
        if !(1..=8).contains(&k) {
            return no("累乗");
        }
        // |v|^2
        if let (Node::Pre(Op::Abs, x), 0) = (a, k % 2) {
            let v = self.val(x, env, pt)?;
            if v.up.len() == 1 {
                let j = self.paired(&v, &v, pt)?;
                return (1..k / 2).try_fold(j.clone(), |t, _| self.mul(&t, &j)).map(|j| self.scalar(j));
            }
        }
        let v = self.val(a, env, pt)?;
        if !matches!(v.up.len(), 0 | 2) {
            return no("ベクトルの累乗");
        }
        (1..k).try_fold(v.clone(), |out, _| self.near(&out, &v, pt))
    }

    fn product(&mut self, t: &[(Link, Node)], env: &Env, pt: &Point) -> R<Val> {
        if let [(_, x)] = t {
            return self.val(x, env, pt);
        }
        for link in [Link::Wedge, Link::Tensor, Link::Dot, Link::Cross] {
            let Some(k) = (1..t.len()).rev().find(|k| t[*k].0 == link) else { continue };
            let (a, b) = (self.product(&t[..k], env, pt)?, self.product(&t[k..], env, pt)?);
            return match link {
                Link::Wedge => self.wedge(&a, &b),
                Link::Tensor => self.outer(&a, &b),
                Link::Dot => self.dotted(&a, &b, pt),
                _ => self.cross(&a, &b),
            };
        }
        let mut values = Vec::new();
        for (k, (l, x)) in t.iter().enumerate() {
            let v = self.val(x, env, pt)?;
            values.push(if k == 0 || *l != Link::Over {
                v
            } else if v.up.is_empty() {
                self.scalar(v.c[0].inverse(&self.s)?)
            } else {
                return no("成分の並びで割る形");
            });
        }
        let strict = self.strict();
        let field = |v: &Val| strict && v.up == [true];
        // XYf = X(Yf) は右から
        if values.iter().any(field) && values.last().is_some_and(|v| v.up.is_empty()) {
            let mut out = values[values.len() - 1].clone();
            for v in values[..values.len() - 1].iter().rev() {
                out = if field(v) { self.slope(v, &out)? } else { self.near(v, &out, pt)? };
            }
            return Ok(out);
        }
        let mut out = values[0].clone();
        for v in &values[1..] {
            out = self.near(&out, v, pt)?;
        }
        Ok(out)
    }

    /// 並べて書いた積
    fn near(&mut self, a: &Val, b: &Val, pt: &Point) -> R<Val> {
        match (a.up.len(), b.up.len()) {
            (0, _) => self.scale(b, &a.c[0]),
            (_, 0) => self.scale(a, &b.c[0]),
            (2, 1) if !b.row => self.contracted(a, b, pt),
            (2, 2) => self.contracted(a, b, pt),
            (1, 2) if a.row => Ok(Val { row: true, ..self.contracted(a, b, pt)? }),
            (1, 1) if !a.row && b.row => self.outer(a, b),
            (1, 1) if a.row && !b.row => {
                let j = self.paired(a, b, pt)?;
                Ok(self.scalar(j))
            }
            _ => no("成分の並びどうしの積"),
        }
    }

    fn dotted(&mut self, a: &Val, b: &Val, pt: &Point) -> R<Val> {
        match (a.up.len(), b.up.len()) {
            (1, 0) if self.strict() && a.up == [true] => self.slope(a, b),
            (0, _) | (_, 0) => self.near(a, b, pt),
            (1, 1) => {
                let j = self.paired(a, b, pt)?;
                Ok(self.scalar(j))
            }
            (1 | 2, 1 | 2) => self.contracted(a, b, pt),
            _ => no("高い階数の内積"),
        }
    }

    /// 隣どうしの番号の縮約
    fn contracted(&mut self, a: &Val, b: &Val, pt: &Point) -> R<Val> {
        if a.up.is_empty() || b.up.is_empty() {
            return no("縮約");
        }
        let (p, n) = (a.up.len() - 1, self.n);
        let b = if self.strict() && a.up[p] == b.up[0] { self.moved(b, 0, pt)? } else { b.clone() };
        let up: Vec<bool> = a.up[..p].iter().chain(&b.up[1..]).copied().collect();
        let c = self.table(up.len(), |at| self.total((0..n).map(|m| (a.c[offset(n, &[&at[..p], &[m]].concat())].clone(), b.c[offset(n, &[&[m], &at[p..]].concat())].clone()))))?;
        Ok(Val { up, c, row: false })
    }

    /// 同じ階数の全部の番号の縮約（形式の内積なので、2 つ以上なら $1/p!$）
    fn paired(&mut self, a: &Val, b: &Val, pt: &Point) -> R<Jet> {
        if a.up.len() != b.up.len() || a.up.is_empty() {
            return no("内積");
        }
        let b = self.fitted(b, &a.up.iter().map(|u| !u).collect::<Vec<_>>(), pt)?;
        let t = self.total(a.c.iter().cloned().zip(b.c))?;
        Ok(t.scaled(inv((1..=a.up.len() as u64).product()).ok_or("階乗")?))
    }

    fn outer(&self, a: &Val, b: &Val) -> R<Val> {
        self.groups(a.up.len() + b.up.len())?;
        let c = a.c.iter().flat_map(|x| b.c.iter().map(move |y| (x, y))).map(|(x, y)| self.mul(x, y)).collect::<R<_>>()?;
        Ok(Val { up: [a.up.clone(), b.up.clone()].concat(), c, row: false })
    }

    /// $(\alpha\wedge\beta)(X_1,\dots)=\frac1{p!q!}\sum\pm\alpha\otimes\beta$
    fn wedge(&self, a: &Val, b: &Val) -> R<Val> {
        if a.up.iter().chain(&b.up).any(|u| *u) {
            return no("形式でない外積");
        }
        let rank = a.up.len() + b.up.len();
        if rank > self.n + 1 {
            // 両辺の次数が次元を超えてずれる組を、0 どうしの等式と数えない
            return no("次元を超える次数");
        }
        if rank > self.n {
            return Ok(Val { up: vec![false; rank], c: vec![Jet::zero(&self.s); self.groups(rank)?.len()], row: false });
        }
        let t = self.outer(a, b)?;
        let by = inv((1..=a.up.len() as u64).product::<u64>() * (1..=b.up.len() as u64).product::<u64>()).ok_or("階乗")?;
        let orders = orders(t.up.len());
        Ok(Val { c: self.alternating(t.up.len(), |at| Ok(self.turned(&t, at, &orders)?.scaled(by)))?, ..t })
    }

    fn cross(&mut self, a: &Val, b: &Val) -> R<Val> {
        if self.n != 3 || a.up.len() != 1 || b.up.len() != 1 || self.strict() {
            return no("3 次元でない外積");
        }
        let c = self.table(1, |k| {
            let (i, j) = ((k[0] + 1) % 3, (k[0] + 2) % 3);
            Ok(self.mul(&a.c[i], &b.c[j])?.plus(&self.mul(&a.c[j], &b.c[i])?.scaled(P - 1), &self.s))
        })?;
        Ok(Val { up: vec![false], c, row: false })
    }

    // ---- 微分 ----

    /// 場に沿った微分 $X(f)$
    fn slope(&self, x: &Val, f: &Val) -> R<Val> {
        if x.up.len() != 1 {
            return no("場");
        }
        let c = f.c.iter().map(|j| {
            let mut t = Jet::zero(&self.s);
            for v in 0..self.n {
                t = t.plus(&self.mul(&x.c[v], &j.diff(v, &self.s)?)?, &self.s);
            }
            Ok(t)
        }).collect::<R<_>>()?;
        Ok(Val { up: f.up.clone(), c, row: false })
    }

    /// 番号ごとの直し: $T$ の番号 k を m に替えた成分に `by(上付きか, 番号 k の値, m)` を掛けて足す
    fn bent(&self, t: &Val, at: &[usize], by: impl Fn(bool, usize, usize) -> Jet) -> R<Jet> {
        let mut out = Jet::zero(&self.s);
        for (k, up) in t.up.iter().enumerate() {
            for m in 0..self.n {
                let mut b = at.to_vec();
                b[k] = m;
                out = out.plus(&self.mul(&by(*up, at[k], m), &t.c[offset(self.n, &b)])?, &self.s);
            }
        }
        Ok(out)
    }

    /// リー微分: $X^k\partial_kT-\partial_kX^i\,T^{k\dots}+\partial_iX^k\,T_{k\dots}$
    fn lie(&self, x: &Val, t: &Val) -> R<Val> {
        if x.up != [true] {
            return no("場でない向きのリー微分");
        }
        let n = self.n;
        let d = self.table(2, |a| x.c[a[0]].diff(a[1], &self.s))?;
        let out = self.slope(x, t)?;
        let c = self.table(t.up.len(), |at| {
            let more = self.bent(t, at, |up, i, m| if up { d[i * n + m].scaled(P - 1) } else { d[m * n + i].clone() })?;
            Ok(out.c[offset(n, at)].plus(&more, &self.s))
        })?;
        Ok(Val { c, ..out })
    }

    /// 共変微分。微分の番号（下付き）を先頭に足す
    fn covariant(&mut self, t: &Val, pt: &Point) -> R<Val> {
        let (n, rank) = (self.n, t.up.len());
        let g = if rank == 0 || self.set.mode == Mode::Plain { None } else { Some(self.gamma(pt)?) };
        let c = self.table(rank + 1, |a| {
            let (i, at) = (a[0], &a[1..]);
            let out = t.c[offset(n, at)].diff(i, &self.s)?;
            let Some(g) = &g else { return Ok(out) };
            let more = self.bent(t, at, |up, k, m| if up { g.c[offset(n, &[k, i, m])].clone() } else { g.c[offset(n, &[m, i, k])].scaled(P - 1) })?;
            Ok(out.plus(&more, &self.s))
        })?;
        Ok(Val { up: std::iter::once(false).chain(t.up.iter().copied()).collect(), c, row: false })
    }

    /// 番号の付いた式を、その番号を軸にしたテンソルに
    fn opened(&mut self, x: &Node, pt: &Point) -> R<(Vec<String>, Val)> {
        let key = (std::ptr::from_ref(x) as usize, pt.clone());
        if let Some(v) = self.spread.get(&key) {
            return Ok(v.clone());
        }
        let free = letters(x, self.strict())?.free;
        let mut up: Vec<bool> = free.iter().map(|f| f.1).collect();
        let (mut c, mut inner) = (Vec::new(), Vec::new());
        for at in self.groups(free.len())? {
            let env: Env = free.iter().map(|f| f.0.clone()).zip(at).collect_tree();
            let v = self.val(x, &env, pt)?;
            inner = v.up;
            c.extend(v.c);
        }
        up.extend(inner);
        let out = (free.into_iter().map(|f| f.0).collect::<Vec<_>>(), Val { up, c, row: false });
        self.spread.insert(key, out.clone());
        Ok(out)
    }

    /// [`Self::opened`] の、番号を値にした残り
    fn picked(&self, names: &[String], v: &Val, env: &Env) -> R<Val> {
        let at = names.iter().map(|l| self.at(l, env)).collect::<R<Vec<_>>>()?;
        let size = self.n.pow((v.up.len() - names.len()) as u32);
        let from = offset(self.n, &at) * size;
        Ok(Val { up: v.up[names.len()..].to_vec(), c: v.c[from..from + size].to_vec(), row: false })
    }

    /// 式 `x` の共変微分（`up` なら微分の番号を上げる）
    fn derived(&mut self, x: &Node, up: bool, pt: &Point) -> R<(Vec<String>, Val)> {
        let (names, t) = self.opened(x, pt)?;
        let key = (std::ptr::from_ref(x) as usize, [pt.as_slice(), &[if up { "∇^" } else { "∇" }.to_string()]].concat());
        if let Some(d) = self.spread.get(&key) {
            return Ok((names, d.1.clone()));
        }
        let d = if up {
            let d = self.derived(x, false, pt)?.1;
            self.moved(&d, 0, pt)?
        } else {
            self.covariant(&t, pt)?
        };
        self.spread.insert(key, (Vec::new(), d.clone()));
        Ok((names, d))
    }

    fn exterior(&self, v: &Val) -> R<Val> {
        if v.up.iter().any(|u| *u) {
            return no("形式でないものの外微分");
        }
        let (n, p) = (self.n, v.up.len());
        let c = self.alternating(p + 1, |at| {
            let mut t = Jet::zero(&self.s);
            for k in 0..=p {
                let mut rest = at.to_vec();
                let i = rest.remove(k);
                let j = v.c[offset(n, &rest)].diff(i, &self.s)?;
                t = t.plus(&if k % 2 == 1 { j.scaled(P - 1) } else { j }, &self.s);
            }
            Ok(t)
        })?;
        Ok(Val { up: vec![false; p + 1], c, row: false })
    }

    /// 計量そのもの・$|g|$・$\det g$・$-g$
    fn is_metric(&self, x: &Node) -> bool {
        match x {
            Node::Sym(n, s) => n == "g" && s.is_empty() && self.set.mode == Mode::Curved && !self.set.roles.contains_key("g"),
            Node::Pre(Op::Abs | Op::Det, x) => self.is_metric(x),
            Node::Add(v) => matches!(&v[..], [(true, x)] if self.is_metric(x)),
            _ => false,
        }
    }

    fn operated(&mut self, op: &Op, x: &Node, env: &Env, pt: &Point) -> R<Val> {
        // 成分を並べた行列式
        if let (Op::Det, Node::Table(size, cells)) = (op, x) {
            let mut c = Vec::new();
            for x in cells {
                let v = self.val(x, env, pt)?;
                if !v.up.is_empty() {
                    return no("成分でない升");
                }
                c.extend(v.c);
            }
            let mut t = Jet::zero(&self.s);
            for (p, odd) in orders(*size) {
                let j = p.iter().enumerate().try_fold(Jet::number(&self.s, 1), |j, (r, k)| self.mul(&j, &c[r * size + k]))?;
                t = t.plus(&if odd { j.scaled(P - 1) } else { j }, &self.s);
            }
            return Ok(self.scalar(t));
        }
        if self.is_metric(x) && matches!(op, Op::Abs | Op::Det | Op::Sqrt | Op::Ln) {
            let r = self.root(pt)?;
            return Ok(self.scalar(match op {
                Op::Sqrt => r,
                Op::Ln => self.mul(&r, &r)?.log(&self.s)?,
                _ => self.mul(&r, &r)?,
            }));
        }
        match op {
            Op::Partial(s) => {
                if s.up && self.set.mode == Mode::Curved {
                    return no("曲がった計量の ∂^i");
                }
                let i = self.at(&s.name, env)?;
                let v = self.val(x, env, pt)?;
                let v = Val { up: v.up, c: v.c.iter().map(|j| j.diff(i, &self.s)).collect::<R<_>>()?, row: v.row };
                if !s.up || !self.strict() {
                    return Ok(v);
                }
                let h = self.inverse(pt)?;
                self.scale(&v, &h.c[i * self.n + i])
            }
            Op::Nabla(s) => {
                let (names, d) = self.derived(x, s.up && self.strict(), pt)?;
                // 同じ番号 ∇_iV^i は、両方に同じ値を入れる
                self.picked(&[vec![s.name.clone()], names].concat(), &d, env)
            }
            Op::Along(y) => {
                let y = self.val(y, env, pt)?;
                if y.up != [true] {
                    return no("場でない向きの共変微分");
                }
                let (names, d) = self.derived(x, false, pt)?;
                let out = self.contracted(&y, &d, pt)?;
                self.picked(&names, &out, env)
            }
            Op::Lie(y) => {
                let y = self.val(y, env, pt)?;
                let (names, t) = self.opened(x, pt)?;
                let out = self.lie(&y, &t)?;
                self.picked(&names, &out, env)
            }
            Op::Inside(y) => {
                let (y, v) = (self.val(y, env, pt)?, self.val(x, env, pt)?);
                if y.up != [true] || v.up.iter().any(|u| *u) {
                    return no("内部積");
                }
                // 0 次の形式の内部積は 0
                if v.up.is_empty() { Ok(self.number(0)) } else { self.contracted(&y, &v, pt) }
            }
            Op::D => {
                let v = self.val(x, env, pt)?;
                self.exterior(&v)
            }
            Op::Star => {
                let v = self.val(x, env, pt)?;
                if v.up.iter().any(|u| *u) || v.up.len() > self.n {
                    return no("形式でないものの星");
                }
                let (p, n) = (v.up.len(), self.n);
                let high = self.fitted(&v, &vec![true; p], pt)?;
                let root = self.root(pt)?;
                let by = inv((1..=p as u64).product()).ok_or("階乗")?;
                let mut c = vec![Jet::zero(&self.s); n.pow((n - p) as u32)];
                for (o, odd) in orders(n) {
                    let j = self.mul(&root, &high.c[offset(n, &o[..p])])?.scaled(if odd { sub(0, by) } else { by });
                    let k = offset(n, &o[p..]);
                    c[k] = c[k].plus(&j, &self.s);
                }
                Ok(Val { up: vec![false; n - p], c, row: false })
            }
            Op::Pull(f) => {
                let Node::After(g, f) = &**f else { return self.pulled(f, x, env, pt) };
                // (G∘F)^* = F^*G^*。一時の式の番地を、後で別の式と取り違えないように忘れる
                let inner = Node::Pre(Op::Pull(g.clone()), Box::new(x.clone()));
                let out = self.pulled(f, &inner, env, pt);
                self.memo.clear();
                self.spread.clear();
                self.slots.clear();
                out
            }
            Op::Div => {
                let v = self.val(x, env, pt)?;
                if v.up.len() != 1 {
                    return no("ベクトルでない発散");
                }
                let v = self.fitted(&v, &[true], pt)?;
                let d = self.covariant(&v, pt)?;
                Ok(self.scalar(self.sum_jets((0..self.n).map(|k| d.c[k * self.n + k].clone()))))
            }
            Op::Rot => {
                let v = self.val(x, env, pt)?;
                if self.n != 3 || v.up.len() != 1 || self.strict() {
                    return no("回転");
                }
                let c = self.table(1, |k| {
                    let (i, j) = ((k[0] + 1) % 3, (k[0] + 2) % 3);
                    Ok(v.c[j].diff(i, &self.s)?.plus(&v.c[i].diff(j, &self.s)?.scaled(P - 1), &self.s))
                })?;
                Ok(Val { up: vec![false], c, row: false })
            }
            Op::Grad => {
                let v = self.val(x, env, pt)?;
                if !v.up.is_empty() {
                    return no("数でない関数の勾配");
                }
                let d = self.covariant(&v, pt)?;
                self.fitted(&d, &[self.strict()], pt)
            }
            Op::Lap => {
                let (names, t) = self.opened(x, pt)?;
                let d = self.covariant(&t, pt)?;
                let d = self.covariant(&d, pt)?;
                let (h, n, size) = (self.inverse(pt)?, self.n, t.c.len());
                let c = (0..size).map(|k| self.total((0..n * n).map(|m| (h.c[m].clone(), d.c[m * size + k].clone())))).collect::<R<_>>()?;
                self.picked(&names, &Val { up: t.up, c, row: false }, env)
            }
            Op::Tr | Op::Det | Op::Abs => {
                let v = self.val(x, env, pt)?;
                if *op == Op::Abs && v.up.len() == 1 && self.set.mode == Mode::Plain {
                    let j = self.paired(&v, &v, pt)?;
                    let j = self.square_root(&j)?;
                    return Ok(self.scalar(j));
                }
                if *op == Op::Abs && v.up.is_empty() && (self.set.chart.is_some() || self.set.mode == Mode::Plain) {
                    let j = self.size(&v.c[0]);
                    return Ok(self.scalar(j));
                }
                if v.up.len() != 2 || *op == Op::Abs && self.strict() {
                    return no("行列でない");
                }
                let v = self.fitted(&v, &[true, false], pt)?;
                if *op != Op::Tr {
                    return Ok(self.scalar(self.determinant(&v)?));
                }
                Ok(self.scalar(self.sum_jets((0..self.n).map(|k| v.c[k * self.n + k].clone()))))
            }
            Op::Ln => {
                let v = self.val(x, env, pt)?;
                if v.up.is_empty() { Ok(self.scalar(v.c[0].log(&self.s)?)) } else { no("対数") }
            }
            Op::Sqrt => {
                let v = self.val(x, env, pt)?;
                if !v.up.is_empty() || self.set.chart.is_none() && self.set.mode != Mode::Plain {
                    return no("平方根");
                }
                let j = self.square_root(&v.c[0])?;
                Ok(self.scalar(j))
            }
        }
    }

    fn determinant(&self, v: &Val) -> R<Jet> {
        let mut t = Jet::zero(&self.s);
        for (p, odd) in orders(self.n) {
            let j = p.iter().enumerate().try_fold(Jet::number(&self.s, 1), |j, (r, c)| self.mul(&j, &v.c[r * self.n + c]))?;
            t = t.plus(&if odd { j.scaled(P - 1) } else { j }, &self.s);
        }
        Ok(t)
    }

    /// 引き戻し: 写像 `f` の行き先の点での値を、$dF$ で戻す
    fn pulled(&mut self, f: &Node, x: &Node, env: &Env, pt: &Point) -> R<Val> {
        let Node::Sym(name, s) = f else { return no("写像") };
        if !s.is_empty() || self.set.roles.get(name) != Some(&Role::Map) {
            return no("写像");
        }
        let map = self.unknown(&format!("{name}()"), &[true], false, pt)?;
        let v = self.val(x, env, &[pt.as_slice(), &[name.clone()]].concat())?;
        if v.up.iter().any(|u| *u) {
            return no("場の引き戻し");
        }
        let (n, rank) = (self.n, v.up.len());
        let mut c: Vec<Jet> = v.c.iter().map(|j| j.after(&map.c, &self.s)).collect::<R<_>>()?;
        let d = if rank == 0 { Vec::new() } else { self.table(2, |a| map.c[a[0]].diff(a[1], &self.s))? };
        for k in 0..rank {
            c = self.table(rank, |at| {
                self.total((0..n).map(|m| {
                    let mut b = at.to_vec();
                    b[k] = m;
                    (d[m * n + at[k]].clone(), c[offset(n, &b)].clone())
                }))
            })?;
        }
        Ok(Val { up: v.up, c, row: false })
    }

    fn call(&mut self, f: &Node, args: &[Node], env: &Env, pt: &Point) -> R<Val> {
        if let Node::Sym(name, s) = f {
            if let (true, Some(v)) = (s.is_empty(), self.called(name, args)?) {
                return Ok(v);
            }
        }
        if let Node::Sym(name, s) = f {
            if let Some((letters, by)) = self.set.laws.get(name).filter(|l| s.is_empty() && l.0.len() == args.len()).cloned() {
                let mut by = (*by).clone();
                super::change(&mut by, &mut |x| {
                    let at = if let Node::Sym(n, s) = x { letters.iter().position(|l| l == n).filter(|_| s.is_empty()) } else { None };
                    if let Some(k) = at {
                        *x = args[k].clone();
                    }
                });
                // 一時の式の番地を、後で別の式と取り違えない
                self.depth += 1;
                if self.depth > 12 {
                    return no("決める行が循環している");
                }
                let out = self.val(&by, env, pt);
                self.depth -= 1;
                self.memo.clear();
                self.spread.clear();
                self.slots.clear();
                return out;
            }
        }
        let mut vals = Vec::new();
        for x in args {
            vals.push(self.val(x, env, pt)?);
        }
        let fields = vals.iter().all(|v| v.up == [true]);
        if let (Node::Sym(name, s), [a, b]) = (f, &vals[..]) {
            let own = self.set.roles.contains_key(name) || self.set.given.keys().any(|k| k.0 == *name);
            if s.is_empty() && fields && !own && self.set.mode == Mode::Curved && name == "R" {
                // R(X,Y)Z = R^k_{lij} X^i Y^j Z^l
                let (r, n) = (self.riemann(pt)?, self.n);
                let c = self.table(2, |at| {
                    let mut t = Jet::zero(&self.s);
                    for ij in all(n, 2) {
                        let w = self.mul(&a.c[ij[0]], &b.c[ij[1]])?;
                        t = t.plus(&self.mul(&w, &r.c[offset(n, &[at[0], at[1], ij[0], ij[1]])])?, &self.s);
                    }
                    Ok(t)
                })?;
                return Ok(Val { up: vec![true, false], c, row: false });
            }
        }
        let v = self.val(f, env, pt)?;
        match (v.up.len(), &vals[..]) {
            (1, [a]) if self.strict() && v.up == [true] && a.up.is_empty() => self.slope(&v, a),
            // 引数が 1 つの括弧は、積 K(a+b) も同じ字
            (0, [a]) => self.near(&v, a, pt),
            (_, [a]) if a.up.is_empty() => self.near(&v, a, pt),
            (2, [a]) if a.up.len() == 1 => self.near(&v, a, pt),
            (r, _) if r == vals.len() && (fields || !self.strict()) && vals.iter().all(|a| a.up.len() == 1) => {
                // ω(X,Y)
                let mut out = v;
                for a in &vals {
                    out = self.contracted(a, &out, pt)?;
                }
                Ok(out)
            }
            _ => no("引数"),
        }
    }
}
