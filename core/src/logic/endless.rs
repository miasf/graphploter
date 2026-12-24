//! 終わりの無い番号の ⋃・⋂ で作った数の集合から、番号を消す（文書 34 の NS2）。
//!
//! $x\in\bigcup_{m\ge1}(\mathbb Z\cap[1,m])$ は $\exists m\ge1\,(x\in\mathbb Z\land1\le x\le m)$、⋂ は ∀。番号を消すのは、数学で言えるときだけ:
//!
//! - **番号について単調**（[`trend`]）: $u(x)\le c(m)$ の $c$ が増えていく・減っていくだけと、式の計算で分かるとき（分数式は、微分の分子の係数の符号）。
//!   広がる列の ⋃・縮む列の ⋂ は端の極限（取らない極限なら開いた端・閉じた端）、逆の向きなら初めの番号の集合。初めのうちだけ向きが違うものは、
//!   その番号を 1 つずつ書く。続いた区間がつながる $\bigcup[m,m+1]$ も
//! - **番号が分母・指数に入る式の値**（[`Image`]）: $\{\frac pq\mid p\in\mathbb Z\}$ の ⋃ は、$q$ も動かした $\{\frac pq\mid p\in\mathbb Z,q\ge1\}$。
//!   $p$ について 1 次で、分母がどの整数の倍数にもなれば $\mathbb Q$、$b^n$ なら格子 $c\,\mathbb Z[\frac1b]$（[`Lattice`]）
//!
//! 図は今までの道のまま（像の点）で、判定（∈・⊆・∀・∃）だけが、ここの集合を使う（[`judged`]）。番号を消せないと今まで描けなかった行には [`drawn`]

use super::lattice::{Lattice, NAMES};
use crate::belongs;
use crate::diff::{add, div, mul, sub};
use crate::eval::Params;
use crate::exact::num::{self, Int, Rat};
use crate::exact::poly::{rational_roots, Poly};
use crate::exact::Budget;
use crate::functions::Func;
use crate::parser::{BinOp, Chain, Constant, Expr, Formula, Rel, SetE};
use crate::views::nets::{Net, To};

/// 1 つずつ書く、初めの番号の数の限り
const FEW: i64 = 64;
/// 番号の式を分数式として読むときの、いちばん大きい次数
const DEGREE: i64 = 24;
/// 集合・条件の入れ子の深さ
const DEEP: usize = 24;

fn num(v: f64) -> Expr {
    Expr::Num(v)
}

fn var(n: &str) -> Expr {
    Expr::Var(n.into())
}

fn chain(l: Expr, r: Rel, m: Expr) -> Formula {
    Formula::Chain(Chain { exprs: vec![l, m], rels: vec![r], pos: vec![0, 0] })
}

/// 格子のほかの条件（[`lattice`] の 2 つ目）の、要素の文字
pub(crate) fn element() -> Expr {
    Expr::Var(crate::bound::fresh(NAMES, "x"))
}

/// 有理数の式（倍精度でちょうど表せる分子と分母だけ）
pub(crate) fn fraction(q: &Rat) -> Option<Expr> {
    let whole = |n: Int| {
        let v = n.to_f64().value();
        (v.abs() < 9e15).then_some(v)
    };
    let (n, d) = (whole(q.numerator().clone())?, whole(Int::from(q.denominator().clone()))?);
    Some(if d == 1.0 { num(n) } else { Expr::Bin(BinOp::Div, Box::new(num(n)), Box::new(num(d))) })
}

/// 式・集合の中の式のどこかに、その名前があるか（内包の要素の式の中も）
fn mentions(f: &Formula, n: &str) -> bool {
    let found = std::cell::Cell::new(false);
    f.rewrite_exprs(&|e| {
        found.set(found.get() || matches!(e, Expr::Var(v) if v == n));
        None
    });
    found.get()
}

/// 「または」（`or`）・「かつ」。決まった真偽と重なりは外す
fn join(or: bool, v: Vec<Formula>) -> Formula {
    let (stop, pass) = if or { (Formula::True, Formula::False) } else { (Formula::False, Formula::True) };
    let mut out: Vec<Formula> = Vec::new();
    for f in v {
        let parts = match f {
            Formula::And(w) if !or => w,
            Formula::Or(w) if or => w,
            f => vec![f],
        };
        for f in parts {
            if f == stop {
                return stop;
            }
            if f != pass && !out.contains(&f) {
                out.push(f);
            }
        }
    }
    match out.len() {
        0 => pass,
        1 => out.remove(0),
        _ if or => Formula::Or(out),
        _ => Formula::And(out),
    }
}

// ---------------------------------------------------------------------------
// 番号の式の動き
// ---------------------------------------------------------------------------

/// 番号を大きくしたときの行き先
#[derive(Debug, Clone)]
enum Goal {
    /// この値に近づく（動く式なら、ちょうどは取らない）
    Value(Expr),
    /// +∞（真）・−∞ へ
    Far(bool),
}

/// 番号 `from` から先で、増えるだけ（1）・減るだけ（−1）・変わらない（0）
#[derive(Debug, Clone)]
struct Trend {
    from: i64,
    way: i32,
    goal: Goal,
}

impl Trend {
    fn flipped(self) -> Trend {
        Trend {
            way: -self.way,
            goal: match self.goal {
                Goal::Value(e) => Goal::Value(sub(num(0.0), e)),
                Goal::Far(up) => Goal::Far(!up),
            },
            ..self
        }
    }
}

/// 番号と有理数だけの分数式の、分子と分母
pub(crate) fn ratio(e: &Expr, n: &str, params: &Params) -> Option<(Poly, Poly)> {
    if !e.uses_var(n) {
        return Some((Poly::constant(belongs::exact_rational(e, params)?), Poly::constant(Rat::ONE)));
    }
    let go = |e: &Expr| ratio(e, n, params);
    let out = match e {
        Expr::Var(_) => (Poly::x(), Poly::constant(Rat::ONE)),
        Expr::Neg(a) => {
            let (p, q) = go(a)?;
            (p.scale(&-Rat::ONE), q)
        }
        Expr::Bin(op @ (BinOp::Add | BinOp::Sub), a, b) => {
            let ((p, q), (r, s)) = (go(a)?, go(b)?);
            let (x, y) = (p.mul(&s), r.mul(&q));
            (if *op == BinOp::Add { x.add(&y) } else { x.sub(&y) }, q.mul(&s))
        }
        Expr::Bin(BinOp::Mul, a, b) => {
            let ((p, q), (r, s)) = (go(a)?, go(b)?);
            (p.mul(&r), q.mul(&s))
        }
        Expr::Bin(BinOp::Div, a, b) => {
            let ((p, q), (r, s)) = (go(a)?, go(b)?);
            (p.mul(&s), q.mul(&r))
        }
        Expr::Bin(BinOp::Pow, a, k) if !k.uses_var(n) => {
            let k = num::as_int(&belongs::exact_rational(k, params)?)?;
            let k = i64::try_from(k).ok().filter(|k| k.abs() <= DEGREE)?;
            let (p, q) = go(a)?;
            let (p, q) = (p.pow(k.unsigned_abs() as u32), q.pow(k.unsigned_abs() as u32));
            if k < 0 { (q, p) } else { (p, q) }
        }
        _ => return None,
    };
    (!out.1.is_zero() && out.0.deg() <= DEGREE && out.1.deg() <= DEGREE).then_some(out)
}

/// 定数の多項式の値
fn number(p: &Poly) -> Option<Rat> {
    (p.deg() <= 0).then(|| p.lc())
}

/// 有理数の係数の等式 l = m の、v についての有理数の解の全部（v のどの値でも成り立つか、読めなければ None）
pub(crate) fn rational_solutions(l: &Expr, m: &Expr, v: &str, params: &Params) -> Option<Vec<Expr>> {
    let (p, q) = ratio(&crate::expand::expand(&sub(l.clone(), m.clone()), params).ok()?, v, params)?;
    if p.is_zero() {
        return None;
    }
    let roots = rational_roots(&p, &Budget::new(100_000)).ok()?;
    roots.iter().filter(|r| !q.eval(r).is_zero()).map(fraction).collect()
}

/// p(t + a)
fn shifted(p: &Poly, a: i64) -> Poly {
    let step = Poly::new(vec![Rat::from(Int::from(a)), Rat::ONE]);
    p.0.iter().rev().fold(Poly::zero(), |acc, c| acc.mul(&step).add(&Poly::constant(c.clone())))
}

/// k ≥ a の全部で、多項式の符号が変わらないとはっきり分かるなら、その符号（`zero` なら途中の 0 を許す）
fn sign_from(p: &Poly, a: i64, zero: bool) -> Option<i32> {
    let q = shifted(p, a);
    let sign = num::sign(&q.lc());
    let one = q.0.iter().all(|c| c.is_zero() || num::sign(c) == sign);
    (one && (zero || q.0.first().is_some_and(|c| !c.is_zero()))).then_some(sign)
}

/// 番号 `from` 以上の、符号の決まる初めの番号と、その符号
pub(crate) fn settled(p: &Poly, from: i64, zero: bool) -> Option<(i64, i32)> {
    (0..=8).chain([16, 32, FEW]).find_map(|d| sign_from(p, from + d, zero).map(|s| (from + d, s)))
}

/// 番号の無い式の符号（決まらなければ None）
fn sign(e: &Expr, params: &Params) -> Option<i32> {
    belongs::order(e, &num(0.0), params)
}

fn trend(e: &Expr, n: &str, from: i64, params: &Params) -> Option<Trend> {
    // 増える部分と減る部分が混ざった式（(1 + 1/n)ⁿ・ⁿ√n・n!/nⁿ）は、傾きの符号を調べて
    parts_trend(e, n, from, params).or_else(|| {
        let c = crate::textbook::growth::course(e, n, from, params)?;
        Some(Trend { from: c.from, way: c.way, goal: c.goal.map_or_else(|s| Goal::Far(s > 0), Goal::Value) })
    })
}

/// `from` から先の番号の式の動き（ある番号から先で、増えるだけ・減るだけと分かるとき）
pub(crate) fn course(e: &Expr, n: &str, from: i64, params: &Params) -> Option<crate::textbook::growth::Course> {
    let t = trend(e, n, from, params)?;
    let goal = match t.goal {
        Goal::Value(e) => Ok(e),
        Goal::Far(up) => Err(if up { 1 } else { -1 }),
    };
    Some(crate::textbook::growth::Course { from: t.from, way: t.way, goal })
}

/// 1 つの向きの部品からできた式
fn parts_trend(e: &Expr, n: &str, from: i64, params: &Params) -> Option<Trend> {
    if !e.uses_var(n) {
        return Some(Trend { from, way: 0, goal: Goal::Value(e.clone()) });
    }
    let go = |e: &Expr| trend(e, n, from, params);
    if let Some((p, q)) = ratio(e, n, params) {
        let (a, _) = settled(&q, from, false)?;
        let slope = p.deriv().mul(&q).sub(&p.mul(&q.deriv()));
        let at = |c: Rat| fraction(&c).map(Goal::Value);
        if slope.is_zero() {
            return Some(Trend { from: a, way: 0, goal: at(p.lc() / q.lc())? });
        }
        let (from, way) = settled(&slope, a, true)?;
        let goal = match p.deg().cmp(&q.deg()) {
            std::cmp::Ordering::Less => Goal::Value(num(0.0)),
            std::cmp::Ordering::Equal => at(p.lc() / q.lc())?,
            std::cmp::Ordering::Greater => Goal::Far(num::sign(&(p.lc() / q.lc())) > 0),
        };
        return Some(Trend { from, way, goal });
    }
    let value = |e: &Expr, k: i64| e.substitute(&|v: &str| (v == n).then_some(num(k as f64)));
    // 動く式が、`from` から先でいつも 0 以上（`strict` なら正）か
    let positive = |e: &Expr, t: &Trend, strict: bool| -> bool {
        let at_least = |e: &Expr| sign(e, params).is_some_and(|s| s > 0 || s == 0 && !strict);
        match (t.way, &t.goal) {
            (1, _) => at_least(&value(e, t.from)),
            // 近づく先は取らないので、0 に減っていくなら正
            (-1, Goal::Value(g)) => sign(g, params).is_some_and(|s| s >= 0),
            (0, _) => at_least(&value(e, t.from)),
            _ => false,
        }
    };
    // 番号の無い数の倍
    let scaled = |t: Trend, c: &Expr| -> Option<Trend> {
        Some(match sign(c, params)? {
            0 => Trend { way: 0, goal: Goal::Value(num(0.0)), ..t },
            s => {
                let goal = match t.goal {
                    Goal::Value(v) => Goal::Value(mul(c.clone(), v)),
                    Goal::Far(up) => Goal::Far(up == (s > 0)),
                };
                Trend { from: t.from, way: t.way * s, goal }
            }
        })
    };
    let inverse = |b: &Expr| -> Option<Trend> {
        let t = go(b)?;
        if !positive(b, &t, true) {
            return None;
        }
        let goal = match &t.goal {
            Goal::Far(_) => Goal::Value(num(0.0)),
            Goal::Value(g) if sign(g, params)? == 0 => Goal::Far(true),
            Goal::Value(g) => Goal::Value(div(num(1.0), g.clone())),
        };
        Some(Trend { from: t.from, way: -t.way, goal })
    };
    // 0 以上の 2 つの、同じ向きの積
    let product = |a: Trend, b: Trend| -> Option<Trend> {
        let way = if a.way == 0 { b.way } else { a.way };
        if a.way * b.way < 0 {
            return None;
        }
        let goal = match (a.goal, b.goal) {
            (Goal::Value(p), Goal::Value(q)) => Goal::Value(mul(p, q)),
            (Goal::Far(true), _) | (_, Goal::Far(true)) if way > 0 => Goal::Far(true),
            _ => return None,
        };
        Some(Trend { from: a.from.max(b.from), way, goal })
    };
    match e {
        Expr::Neg(a) => go(a).map(Trend::flipped),
        Expr::Bin(op @ (BinOp::Add | BinOp::Sub), a, b) => {
            let (a, b) = (go(a)?, go(b)?);
            let b = if *op == BinOp::Sub { b.flipped() } else { b };
            if a.way * b.way < 0 {
                return None;
            }
            let goal = match (a.goal, b.goal) {
                (Goal::Value(p), Goal::Value(q)) => Goal::Value(add(p, q)),
                (Goal::Far(p), Goal::Far(q)) if p != q => return None,
                (Goal::Far(up), _) | (_, Goal::Far(up)) => Goal::Far(up),
            };
            Some(Trend { from: a.from.max(b.from), way: if a.way == 0 { b.way } else { a.way }, goal })
        }
        Expr::Bin(BinOp::Mul, a, b) if !a.uses_var(n) => scaled(go(b)?, a),
        Expr::Bin(BinOp::Mul, a, b) if !b.uses_var(n) => scaled(go(a)?, b),
        Expr::Bin(BinOp::Mul, a, b) => {
            let (s, t) = (go(a)?, go(b)?);
            if positive(a, &s, false) && positive(b, &t, false) { product(s, t) } else { None }
        }
        Expr::Bin(BinOp::Div, a, b) if !b.uses_var(n) => scaled(go(a)?, &div(num(1.0), (**b).clone())),
        Expr::Bin(BinOp::Div, a, b) if !a.uses_var(n) => scaled(inverse(b)?, a),
        Expr::Bin(BinOp::Div, a, b) => {
            let (s, t) = (go(a)?, inverse(b)?);
            if positive(a, &s, false) { product(s, t) } else { None }
        }
        Expr::Bin(BinOp::Pow, a, k) if !a.uses_var(n) => {
            if sign(a, params)? <= 0 {
                return None;
            }
            let t = go(k)?;
            let up = belongs::order(a, &num(1.0), params)?;
            let goal = match t.goal {
                _ if up == 0 => Goal::Value(num(1.0)),
                Goal::Far(far) if far == (up > 0) => Goal::Far(true),
                Goal::Far(_) => Goal::Value(num(0.0)),
                Goal::Value(g) => Goal::Value(Expr::Bin(BinOp::Pow, a.clone(), Box::new(g))),
            };
            Some(Trend { from: t.from, way: t.way * up, goal })
        }
        Expr::Bin(BinOp::Pow, a, k) if !k.uses_var(n) => {
            if sign(k, params)? <= 0 {
                let up = sub(num(0.0), (**k).clone());
                return inverse(&Expr::Bin(BinOp::Pow, a.clone(), Box::new(up)));
            }
            let t = go(a)?;
            if !positive(a, &t, false) {
                return None;
            }
            let goal = match t.goal {
                Goal::Far(_) => Goal::Far(true),
                Goal::Value(g) => Goal::Value(Expr::Bin(BinOp::Pow, Box::new(g), k.clone())),
            };
            Some(Trend { goal, ..t })
        }
        // 増える関数
        Expr::Call(f, a) if a.len() == 1 => {
            let t = go(&a[0])?;
            let ok = match f {
                Func::Exp | Func::Atan | Func::Tanh | Func::Sinh => true,
                Func::Sqrt => positive(&a[0], &t, false),
                Func::Ln => positive(&a[0], &t, true),
                // 階乗 Γ(n + 1) は 2 から先で増える
                Func::Gamma => t.way == 1 && belongs::order(&value(&a[0], t.from), &num(2.0), params).is_some_and(|s| s >= 0),
                _ => false,
            };
            if !ok {
                return None;
            }
            let half = || div(Expr::Const(Constant::Pi), num(2.0));
            let goal = match (t.goal, f) {
                (Goal::Value(g), Func::Ln) if sign(&g, params)? == 0 => Goal::Far(false),
                (Goal::Value(g), _) => Goal::Value(Expr::Call(*f, vec![g])),
                (Goal::Far(up), Func::Atan) => Goal::Value(if up { half() } else { sub(num(0.0), half()) }),
                (Goal::Far(up), Func::Tanh) => Goal::Value(num(if up { 1.0 } else { -1.0 })),
                (Goal::Far(false), Func::Exp) => Goal::Value(num(0.0)),
                (Goal::Far(up), _) => Goal::Far(up),
            };
            Some(Trend { goal, ..t })
        }
        _ => None,
    }
}

// ---------------------------------------------------------------------------
// 条件の木
// ---------------------------------------------------------------------------

/// 番号の範囲: `from` 以上の整数の全部（None なら整数の全部）
#[derive(Debug, Clone, Copy, PartialEq)]
struct Index {
    from: Option<i64>,
}

/// 式の値の集まり: ある整数 `names` で `x = value` かつ `conds`
#[derive(Debug, Clone)]
struct Image {
    names: Vec<(String, Index)>,
    conds: Vec<Formula>,
    value: Expr,
}

#[derive(Debug, Clone)]
enum Tree {
    /// 番号の無い条件
    Fixed(Formula),
    /// `u ≥ c`（`above`）・`u ≤ c`。`strict` なら等号なし。u は点の式、c は番号の式
    Leaf { u: Expr, c: Expr, above: bool, strict: bool },
    Image(Image),
    And(Vec<Tree>),
    Or(Vec<Tree>),
}

/// 番号を消す道具
struct Eraser<'a> {
    params: &'a Params,
    /// 要素の文字
    x: String,
    /// 式の値の集まりを、格子にして返すか（判定に使うとき）
    judging: bool,
    names: usize,
    /// 今の番号と、その初め（負の番号もあれば None）
    starts: Vec<(String, Option<i64>)>,
}

impl<'a> Eraser<'a> {
    fn new(params: &'a Params, judging: bool) -> Eraser<'a> {
        Eraser { params, x: String::new(), judging, names: 0, starts: Vec::new() }
    }
}

/// 番号の条件から範囲を読む。等差の列 `a + k s` なら、番号に入れる式も
fn index_of(n: &str, cond: &Formula, params: &Params) -> Option<(Index, Option<(i64, i64)>)> {
    if matches!(cond, Formula::In(Expr::Var(v), SetE::Numbers('ℤ')) if v == n) {
        return Some((Index { from: None }, None));
    }
    let (from, step) = crate::views::measure::endless_count(n, cond, params)?;
    Some(if step == 1 { (Index { from: Some(from) }, None) } else { (Index { from: Some(0) }, Some((from, step))) })
}

/// 番号 `from` から先の全部で正の、0 に減っていく式か
pub(crate) fn falls_to_zero(e: &Expr, n: &str, from: i64, params: &Params) -> bool {
    trend(e, n, from, params).is_some_and(|t| t.from == from && t.way == -1 && matches!(&t.goal, Goal::Value(g) if sign(g, params) == Some(0)))
}

/// いくらでも大きくなる番号の式か
pub(crate) fn rises_without_end(e: &Expr, n: &str, from: i64, params: &Params) -> bool {
    trend(e, n, from, params).is_some_and(|t| matches!(t.goal, Goal::Far(true)))
}

/// 番号の範囲に終わりが無いか
pub(crate) fn is_endless(n: &str, cond: &Formula, params: &Params) -> bool {
    index_of(n, cond, params).is_some()
}

impl Eraser<'_> {
    fn fresh(&mut self, name: &str) -> String {
        self.names += 1;
        crate::bound::fresh(NAMES + self.names, name)
    }

    /// 番号の名前を、どこともぶつからない名前に
    fn opened(&mut self, n: &str, cond: &Formula, body: &Formula) -> Option<(String, Index, Formula)> {
        let (index, step) = index_of(n, cond, self.params)?;
        let new = self.fresh(n);
        let to = match step {
            None => var(&new),
            Some((from, step)) => add(num(from as f64), mul(num(step as f64), var(&new))),
        };
        Some((new, index, super::substitute(body, &|v: &str| (v == n).then(|| to.clone()))))
    }

    /// ⋃・⋂ の行の条件（点は `self.x`）から、番号を消した条件
    fn big(&mut self, or: bool, vars: &Expr, cond: &Formula, body: &Formula, depth: usize) -> Option<Formula> {
        if depth > DEEP {
            return None;
        }
        let Expr::Var(n) = vars else { return None };
        let (n, index, body) = self.opened(n, cond, body)?;
        self.starts.push((n.clone(), index.from));
        let tree = self.tree(&body, &n, true, depth + 1);
        self.starts.pop();
        self.erase(or, &tree?, &n, index)
    }

    /// 集合の極限（⋂_n ⋃_{k≥n}・⋂_{r>0} ⋃_{0<t<r} など）の条件
    fn net(&mut self, net: &Net, depth: usize) -> Option<Formula> {
        if let Some(s) = crate::views::measure::net_set(net, &self.x, self.params) {
            return Some(Formula::In(var(&self.x), s));
        }
        let To::Index = net.to else { return None };
        let n = self.fresh(&net.letter);
        let body = super::substitute(&net.body, &|v: &str| (v == net.letter).then(|| var(&n)));
        self.starts.push((n.clone(), Some(FEW)));
        let tree = self.tree(&body, &n, true, depth + 1);
        self.starts.pop();
        self.tail(net.upper, &tree?, &n)
    }

    /// 番号 n が大きい所での木の条件: 限り無く多くの番号で（`upper`）・ある番号から先ずっと。
    /// 端の比べは、点ごとにある番号から先で変わらない。式の値の集まり（格子）だけが、入ったり出たりし続ける
    fn tail(&self, upper: bool, t: &Tree, n: &str) -> Option<Formula> {
        fn wobbles(t: &Tree) -> bool {
            match t {
                Tree::Image(_) => true,
                Tree::And(v) | Tree::Or(v) => v.iter().any(wobbles),
                _ => false,
            }
        }
        match t {
            Tree::Fixed(f) => Some(f.clone()),
            Tree::Leaf { u, c, above, strict } => {
                let t = trend(c, n, 1, self.params)?;
                match t.goal {
                    // 広がっていく端は、近づく先を取らない
                    Goal::Value(c) => {
                        let wider = t.way * if *above { -1 } else { 1 } > 0;
                        plain(&Tree::Leaf { u: u.clone(), c, above: *above, strict: if t.way == 0 { *strict } else { wider } })
                    }
                    Goal::Far(up) if up != *above => super::domain(u),
                    Goal::Far(_) => Some(Formula::False),
                }
            }
            Tree::And(v) | Tree::Or(v) => {
                let or = matches!(t, Tree::Or(_));
                // limsup(A ∪ B) = limsup A ∪ limsup B、liminf(A ∩ B) = liminf A ∩ liminf B。逆の組は、続けて変わるものが 1 つまで
                if or != upper && v.iter().filter(|t| wobbles(t)).count() > 1 {
                    return None;
                }
                Some(join(or, v.iter().map(|t| self.tail(upper, t, n)).collect::<Option<_>>()?))
            }
            Tree::Image(i) => {
                let all = |from: i64| self.shared(i, n, Index { from: Some(from) });
                // 初めの番号を変えて同じなら、番号の初めによらない式から来ている（格子の倍・符号だけが初めの番号を使う）
                // 2ⁿ の値がちょうど書けるように、遠い番号から順に試す
                let both = [(FEW, FEW + 7), (8, 11), (2, 3)].into_iter().find_map(|(a, b)| Some((all(a)?, all(b)?)))?;
                if !upper && both.0 == both.1 {
                    return Some(both.0);
                }
                // 係数がいくらでも大きくなる u(n)ℤ は、0 のほかの数を何度も取らない
                if upper && both.0 == both.1 && self.spreads(i, n) {
                    return Some(both.0);
                }
                // 広がっていく格子 ℤ/2ⁿ は、上極限と下極限が同じ
                self.met(i, n)
            }
        }
    }

    /// 式の値の集まりの、限り無く多くの番号で入る数の条件
    fn met(&self, i: &Image, n: &str) -> Option<Formula> {
        let settled = i.names.iter().all(|(p, _)| {
            // 係数の符号が、もう変わらない
            let Some(u) = crate::diff::diff(&i.value, p).ok().filter(|u| !u.uses_var(p)) else { return true };
            ratio(&u, n, self.params).is_none_or(|(a, b)| sign_from(&a, FEW, false).is_some() && sign_from(&b, FEW, false).is_some())
        });
        let from = |from: i64| {
            let mut i = i.clone();
            i.names.push((n.into(), Index { from: Some(from) }));
            reduced(&i, &var(&self.x), self.params)
        };
        let ((l, f), (m, g)) = (from(FEW)?, from(FEW + 7)?);
        if !settled || l != m || f != g {
            return None;
        }
        // 判定では格子に、図では番号も動かした内包に
        if self.judging || !l.dense() || l == Lattice::rationals() {
            return Some(join(false, vec![Formula::In(var(&self.x), l.set()?), f]));
        }
        let mut i = i.clone();
        i.names.push((n.into(), Index { from: Some(1) }));
        self.collected(&i)
    }

    /// 整数 1 つの係数の大きさが、番号とともにいくらでも大きくなるか
    fn spreads(&self, i: &Image, n: &str) -> bool {
        let [(p, _)] = i.names.as_slice() else { return false };
        let u = crate::diff::diff(&i.value, p).ok().filter(|u| !u.uses_var(p));
        u.and_then(|u| trend(&u, n, 1, self.params)).is_some_and(|t| matches!(t.goal, Goal::Far(_)))
    }

    /// 条件（`yes` が偽なら、その否定）を、番号 n のある所で分けた木に
    fn tree(&mut self, f: &Formula, n: &str, yes: bool, depth: usize) -> Option<Tree> {
        if depth > DEEP {
            return None;
        }
        if !mentions(f, n) {
            return Some(Tree::Fixed(if yes { self.formula(f, depth + 1).unwrap_or_else(|| f.clone()) } else { Formula::Not(Box::new(f.clone())) }));
        }
        let both = |v: Vec<Tree>, and: bool| if and { Tree::And(v) } else { Tree::Or(v) };
        let mut all = |v: &[Formula], yes: bool| v.iter().map(|g| self.tree(g, n, yes, depth + 1)).collect::<Option<Vec<_>>>();
        Some(match f {
            Formula::And(v) => both(all(v, yes)?, yes),
            Formula::Or(v) => both(all(v, yes)?, !yes),
            Formula::Not(a) => self.tree(a, n, !yes, depth + 1)?,
            Formula::Implies(a, b) => {
                let v = vec![self.tree(a, n, !yes, depth + 1)?, self.tree(b, n, yes, depth + 1)?];
                both(v, !yes)
            }
            Formula::Chain(c) => {
                let v = c.rels.iter().enumerate().map(|(k, r)| self.compare(&c.exprs[k], *r, &c.exprs[k + 1], n, yes)).collect::<Option<Vec<_>>>()?;
                both(v, yes)
            }
            Formula::In(p, s) => self.member(p, s, n, yes, depth + 1)?,
            // 中の ⋃・⋂: 先に中の番号を消す。消せない ⋃ は、番号をもう 1 つ持つ式の値の集まりに
            Formula::Big { or, vars, cond, body } if !mentions(cond, n) => {
                if let Some(g) = self.big(*or, vars, cond, body, depth + 1).filter(|g| !inner_lattice(g)) {
                    return self.tree(&g, n, yes, depth + 1);
                }
                let (true, true, Expr::Var(m)) = (*or, yes, vars) else { return None };
                let (m, index, body) = self.opened(m, cond, body)?;
                self.starts.push((m.clone(), index.from));
                let tree = self.tree(&body, &m, true, depth + 1);
                self.starts.pop();
                self.with_index(tree?, &m, index)?
            }
            _ => return None,
        })
    }

    /// 番号 m も動かした木（どの枝も、式の値の集まりのとき）
    fn with_index(&self, t: Tree, m: &str, index: Index) -> Option<Tree> {
        Some(match t {
            Tree::Image(mut i) => {
                i.names.push((m.into(), index));
                Tree::Image(i)
            }
            Tree::Or(v) => Tree::Or(v.into_iter().map(|t| self.with_index(t, m, index)).collect::<Option<_>>()?),
            Tree::And(v) => self.with_index(Tree::Image(self.gathered(v)?), m, index)?,
            _ => return None,
        })
    }

    /// 式の値の集まり 1 つと、ほかの条件の「かつ」を、条件を足した集まり 1 つに
    fn gathered(&self, v: Vec<Tree>) -> Option<Image> {
        let (images, rest): (Vec<Tree>, Vec<Tree>) = v.into_iter().partition(|t| matches!(t, Tree::Image(_)));
        let [Tree::Image(image)] = <[Tree; 1]>::try_from(images).ok()? else { return None };
        let mut image = image;
        for t in rest {
            let f = plain(&t)?;
            image.conds.push(super::substitute(&f, &|v: &str| (v == self.x).then(|| image.value.clone())));
        }
        Some(image)
    }

    fn compare(&mut self, l: &Expr, r: Rel, m: &Expr, n: &str, yes: bool) -> Option<Tree> {
        let open = |e: &Expr| crate::expand::expand(e, self.params).ok();
        if r == Rel::Eq {
            if !yes {
                return None;
            }
            let value = self.solved(&open(l)?, &open(m)?, n)?;
            return Some(Tree::Image(Image { names: Vec::new(), conds: Vec::new(), value }));
        }
        // 「でない」は、値のある式どうしなら逆の比べ
        let r = if yes {
            r
        } else {
            if super::domain(l) != Some(Formula::True) || super::domain(m) != Some(Formula::True) {
                return None;
            }
            match r {
                Rel::Lt => Rel::Ge,
                Rel::Le => Rel::Gt,
                Rel::Gt => Rel::Le,
                _ => Rel::Lt,
            }
        };
        if l.infinity_sign().is_some() || m.infinity_sign().is_some() {
            return None;
        }
        let strict = matches!(r, Rel::Lt | Rel::Gt);
        let up = matches!(r, Rel::Gt | Rel::Ge);
        let (l, m) = (open(l)?, open(m)?);
        let x = self.x.as_str();
        let leaf = |u: Expr, c: Expr, above: bool| Some(Tree::Leaf { u, c, above, strict });
        if !l.uses_var(n) && !m.uses_var(x) {
            return leaf(l, m, up);
        }
        if !m.uses_var(n) && !l.uses_var(x) {
            return leaf(m, l, !up);
        }
        // l − m を、点の式と番号の式の和に
        let mut parts = Vec::new();
        summands(&l, false, &mut parts);
        summands(&m, true, &mut parts);
        if parts.iter().all(|(e, _)| !(e.uses_var(n) && e.uses_var(x))) {
            let sum = |v: Vec<&(Expr, bool)>, turn: bool| v.into_iter().fold(num(0.0), |a, (e, minus)| if *minus != turn { sub(a, e.clone()) } else { add(a, e.clone()) });
            let (point, count): (Vec<_>, Vec<_>) = parts.iter().partition(|(e, _)| e.uses_var(x));
            return leaf(sum(point, false), sum(count, true), up);
        }
        // 点について 1 次: s(n) x + t(n)
        let e = sub(l, m);
        let s = crate::diff::diff(&e, x).ok().filter(|s| !s.uses_var(x))?;
        let t = e.substitute(&|v: &str| (v == x).then_some(num(0.0)));
        let way = self.one_sign(&s, n)?;
        leaf(var(x), sub(num(0.0), div(t, s)), up == (way > 0))
    }

    /// 初めの番号から先で、いつも正（1）・負（−1）と分かる式か
    fn one_sign(&self, s: &Expr, n: &str) -> Option<i32> {
        if !s.uses_var(n) {
            return sign(s, self.params).filter(|s| *s != 0);
        }
        let from = self.starts.iter().rev().find(|(m, _)| m == n)?.1?;
        let (p, q) = ratio(s, n, self.params)?;
        Some(sign_from(&p, from, false)? * sign_from(&q, from, false)?)
    }

    /// 等式 l = m を点について解いた値（1 次のときだけ）
    fn solved(&self, l: &Expr, m: &Expr, n: &str) -> Option<Expr> {
        let x = self.x.as_str();
        for (a, b) in [(l, m), (m, l)] {
            if matches!(a, Expr::Var(v) if v == x) && !b.uses_var(x) {
                return Some(b.clone());
            }
        }
        let e = sub(l.clone(), m.clone());
        let s = crate::diff::diff(&e, x).ok().filter(|s| !s.uses_var(x) && !s.uses_var(n))?;
        sign(&s, self.params).filter(|s| *s != 0)?;
        Some(sub(num(0.0), div(e.substitute(&|v: &str| (v == x).then_some(num(0.0))), s)))
    }

    /// 番号のある所属 p ∈ s
    fn member(&mut self, p: &Expr, s: &SetE, n: &str, yes: bool, depth: usize) -> Option<Tree> {
        let mut two = |a: &SetE, b: &SetE, and: bool, other: bool| -> Option<Tree> {
            let mut one = |s: &SetE, yes: bool| self.tree(&Formula::In(p.clone(), s.clone()), n, yes, depth + 1);
            let v = vec![one(a, yes)?, one(b, yes == other)?];
            Some(if and == yes { Tree::And(v) } else { Tree::Or(v) })
        };
        match s {
            SetE::Empty => Some(Tree::Fixed(if yes { Formula::False } else { Formula::True })),
            SetE::Union(a, b) => two(a, b, false, true),
            SetE::Inter(a, b) => two(a, b, true, true),
            SetE::Diff(a, b) => two(a, b, true, false),
            SetE::Complement(a) => self.tree(&Formula::In(p.clone(), (**a).clone()), n, !yes, depth + 1),
            SetE::Named(name) => {
                let d = crate::expand::set_def(name)?;
                self.tree(&Formula::In(p.clone(), d), n, yes, depth + 1)
            }
            SetE::Interval { lo, hi, lo_open, hi_open } => {
                let mut v = Vec::new();
                for (e, open, low) in [(lo, *lo_open, true), (hi, *hi_open, false)] {
                    if let Some(s) = e.infinity_sign() {
                        if (s < 0) != low {
                            return Some(Tree::Fixed(if yes { Formula::False } else { Formula::True }));
                        }
                        continue;
                    }
                    let r = if open { Rel::Lt } else { Rel::Le };
                    let f = if low { chain(e.clone(), r, p.clone()) } else { chain(p.clone(), r, e.clone()) };
                    v.push(self.tree(&f, n, yes, depth + 1)?);
                }
                Some(if yes { Tree::And(v) } else { Tree::Or(v) })
            }
            SetE::Builder { point: Expr::Var(v), cond } => {
                let f = super::substitute(cond, &|w: &str| (w == v).then(|| p.clone()));
                self.tree(&f, n, yes, depth + 1)
            }
            _ if !yes => None,
            SetE::Finite(items) => {
                let mut v = Vec::new();
                for e in items {
                    v.push(self.tree(&chain(p.clone(), Rel::Eq, e.clone()), n, true, depth + 1)?);
                }
                Some(Tree::Or(v))
            }
            // 番号のある式が整数: x·q ∈ ℤ は、整数 k で x = k/q
            SetE::Numbers(c @ ('ℤ' | 'ℕ')) => {
                let k = self.fresh("k");
                let open = crate::expand::expand(p, self.params).ok()?;
                let x = self.x.as_str();
                let s = crate::diff::diff(&open, x).ok().filter(|s| !s.uses_var(x))?;
                self.one_sign(&s, n)?;
                let t = open.substitute(&|v: &str| (v == x).then_some(num(0.0)));
                let value = div(if t == num(0.0) { var(&k) } else { sub(var(&k), t) }, s);
                Some(Tree::Image(Image { names: vec![(k, Index { from: (*c == 'ℕ').then_some(1) })], conds: Vec::new(), value }))
            }
            SetE::Builder { point, cond } if !matches!(point, Expr::Tuple(_)) => {
                let image = self.image(point, cond)?;
                let value = self.solved(p, &image.value, n)?;
                Some(Tree::Image(Image { value, ..image }))
            }
            _ => None,
        }
    }

    /// 内包 {式 ∣ 条件} の、整数の全部か片側を動く名前を持つ集まり（ほかの名前があれば None）
    fn image(&mut self, point: &Expr, cond: &Formula) -> Option<Image> {
        let names = crate::bound::names(point, cond, &crate::expand::is_slider);
        if names.is_empty() {
            return None;
        }
        let mut conds = Vec::new();
        parts(cond, &mut conds);
        let mut out = Image { names: Vec::new(), conds: Vec::new(), value: point.clone() };
        for v in names {
            let only = |f: &Formula| {
                let mut vars = Vec::new();
                f.collect_vars(&mut vars);
                !vars.is_empty() && vars.iter().all(|w| *w == v)
            };
            let (own, rest): (Vec<Formula>, Vec<Formula>) = conds.into_iter().partition(only);
            let whole = |f: &Formula| matches!(f, Formula::In(Expr::Var(w), SetE::Numbers('ℤ' | 'ℕ')) if *w == v);
            // 全部の条件で 1 つの範囲になるか、整数の宣言だけを範囲にして残りを条件に
            let read = |f: Vec<Formula>| index_of(&v, &if f.len() == 1 { f[0].clone() } else { Formula::And(f) }, self.params);
            let ranges = |f: &Formula| whole(f) || matches!(f, Formula::Chain(_)) || matches!(f, Formula::In(Expr::Var(_), _));
            let declared = own.iter().any(|f| matches!(f, Formula::In(Expr::Var(w), _) if *w == v));
            let (range, more) = match read(own.clone()).filter(|_| declared) {
                Some(r) => (r, Vec::new()),
                None => {
                    let k = own.iter().position(|f| whole(f)).or_else(|| own.iter().position(|f| ranges(f) && matches!(f, Formula::In(..))))?;
                    let mut own = own;
                    let one = own.remove(k);
                    (read(vec![one])?, own)
                }
            };
            conds = rest;
            conds.extend(more);
            let new = self.fresh(&v);
            let to = match range.1 {
                None => var(&new),
                Some((from, step)) => add(num(from as f64), mul(num(step as f64), var(&new))),
            };
            let put = |w: &str| (*w == *v).then(|| to.clone());
            out.value = out.value.substitute(&put);
            conds = conds.iter().map(|f| super::substitute(f, &put)).collect();
            out.names.push((new, range.0));
        }
        out.conds = conds;
        Some(out)
    }

    // -----------------------------------------------------------------------
    // 消す
    // -----------------------------------------------------------------------

    /// 番号 n を消した条件（`or` なら「ある番号で」、そうでなければ「全部の番号で」）
    fn erase(&self, or: bool, t: &Tree, n: &str, index: Index) -> Option<Formula> {
        match t {
            Tree::Fixed(f) => return Some(f.clone()),
            Tree::Or(v) if or => return Some(join(true, v.iter().map(|t| self.erase(or, t, n, index)).collect::<Option<_>>()?)),
            Tree::And(v) if !or => return Some(join(false, v.iter().map(|t| self.erase(or, t, n, index)).collect::<Option<_>>()?)),
            Tree::Image(i) if or => {
                let mut i = i.clone();
                i.names.push((n.into(), index));
                return self.collected(&i);
            }
            Tree::Image(i) => return self.shared(i, n, index),
            // ある番号で（番号の無い条件 かつ …）・全部の番号で（番号の無い条件 または …）
            Tree::And(v) | Tree::Or(v) => {
                let (fixed, rest): (Vec<&Tree>, Vec<&Tree>) = v.iter().partition(|t| matches!(t, Tree::Fixed(_)));
                let rest: Vec<Tree> = rest.into_iter().cloned().collect();
                let make = |v: Vec<Tree>| if or { Tree::And(v) } else { Tree::Or(v) };
                if !fixed.is_empty() {
                    let mut out: Vec<Formula> = fixed.into_iter().filter_map(plain).collect();
                    let rest = if rest.len() == 1 { rest.into_iter().next()? } else { make(rest) };
                    out.push(self.erase(or, &rest, n, index)?);
                    return Some(join(!or, out));
                }
                if or && rest.iter().any(|t| matches!(t, Tree::Image(_))) {
                    if let Some(i) = self.gathered(rest.clone()) {
                        return self.erase(or, &Tree::Image(i), n, index);
                    }
                }
                if let Some(f) = self.by_order(or, t, n, index) {
                    return Some(f);
                }
                // 「または」と「かつ」を入れ替えて、枝ごとに
                let k = rest.iter().position(|t| if or { matches!(t, Tree::Or(_)) } else { matches!(t, Tree::And(_)) })?;
                let (Tree::Or(w) | Tree::And(w)) = &rest[k] else { return None };
                let others = |g: &Tree| {
                    let mut v = rest.clone();
                    v[k] = g.clone();
                    let v = v.into_iter().flat_map(|t| match t {
                        Tree::And(w) if or => w,
                        Tree::Or(w) if !or => w,
                        t => vec![t],
                    });
                    make(v.collect())
                };
                return Some(join(or, w.iter().map(|g| self.erase(or, &others(g), n, index)).collect::<Option<_>>()?));
            }
            Tree::Leaf { .. } => {}
        }
        self.by_order(or, t, n, index)
    }

    /// 番号 n の全部で、式の値の集まり $u(n)\,\mathbb Z$（とほかの条件）に入る数の条件。整数 1 つだけを動かす集まりのとき
    fn shared(&self, i: &Image, n: &str, index: Index) -> Option<Formula> {
        let [(p, range)] = i.names.as_slice() else { return None };
        let params = self.params;
        let value = crate::expand::expand(&i.value, params).ok()?;
        let (mut c, mut factors) = (Rat::ONE, Vec::new());
        divisors(&value, false, &mut c, &mut factors, params)?;
        let k = factors.iter().position(|f| *f == (var(p), false))?;
        factors.remove(k);
        if factors.iter().any(|(e, _)| e.uses_var(p)) {
            return None;
        }
        let mut u = fraction(&c)?;
        for (e, under) in &factors {
            u = if *under { div(u, e.clone()) } else { mul(u, e.clone()) };
        }
        // 全部の u(n)ℤ の共通部分: cℤ か、0 だけ（None）
        let (step, sign): (Option<Rat>, Option<i32>) = match factors.as_slice() {
            [] => (Some(c.clone()), Some(num::sign(&c))),
            [(Expr::Bin(BinOp::Pow, b, e), under)] if !b.uses_var(n) => {
                let (first, r) = powers(b, e, *under, n, params)?;
                c *= first;
                // 分子が 1 なら広がっていくので、初めの番号の集合
                let grows = r.numerator().clone() == Int::ONE || r.numerator().clone() == -Int::ONE;
                let step = match index.from {
                    Some(from) if grows => Some(c.clone() * whole_power(&r, from)),
                    None if r == Rat::ONE || r == -Rat::ONE => Some(c.clone()),
                    _ => None,
                };
                (step, (r > Rat::ZERO).then(|| num::sign(&c)))
            }
            _ => {
                let (a, b) = ratio(&u, n, params)?;
                let from = index.from;
                // 分母が 0 になる番号では、集まりが空
                let zero = |p: &Poly| Some(rational_roots(p, &Budget::new(100_000)).ok()?.iter().any(|r| num::as_int(r).is_some_and(|k| from.is_none_or(|f| k >= Int::from(f)))));
                if zero(&b)? {
                    return Some(Formula::False);
                }
                let sign = from.and_then(|f| Some(sign_from(&a, f, false)? * sign_from(&b, f, false)?));
                if a.deg() == 0 {
                    // c/d(n): d の値の全部の最大公約数は、続いた（次数 + 1）個の値の最大公約数
                    let (scale, d) = b.primitive();
                    let start = from.unwrap_or(0);
                    let g = (0..=d.deg()).try_fold(Int::ZERO, |g, k| Some(num::gcd(&g, &num::as_int(&d.eval(&Rat::from(Int::from(start + k))))?)))?;
                    (Some(a.lc() / (scale * Rat::from(g))), sign)
                } else if a.deg() > b.deg() {
                    (None, sign)
                } else {
                    return None;
                }
            }
        };
        let mut conds = Vec::new();
        i.conds.iter().for_each(|f| parts(f, &mut conds));
        if let Some(from) = range.from {
            conds.push(chain(num(from as f64), Rel::Le, var(p)));
        }
        let x = var(&self.x);
        let scale = Scale { lattice: Lattice::integers(), sign, growing: true, u };
        let more = bounded(&scale, p, &[(n.to_string(), index)], &conds, &x, params, true)?;
        let inside = match step {
            Some(s) => Formula::In(x, Lattice::integers().times(&s)?.set()?),
            None => chain(x, Rel::Eq, num(0.0)),
        };
        Some(join(false, vec![inside, more]))
    }

    /// 端の動きの向きから
    fn by_order(&self, or: bool, t: &Tree, n: &str, index: Index) -> Option<Formula> {
        let Some(from) = index.from else {
            // 整数の全部: 0 以上と、負の番号に分ける
            let half = |e: Expr| {
                let mut leaves = |u: &Expr, c: &Expr, above: bool, strict: bool| Some(Tree::Leaf { u: u.clone(), c: c.substitute(&|v: &str| (v == n).then(|| e.clone())), above, strict });
                let t = mapped(t, &mut leaves)?;
                self.by_order(or, &t, n, Index { from: Some(0) })
            };
            let below = sub(num(-1.0), var(n));
            return Some(join(or, vec![half(var(n))?, half(below)?]));
        };
        let mut start = from;
        let (mut wider, mut narrower) = (false, false);
        let mut trends = Vec::new();
        mapped(t, &mut |u, c, above, strict| {
            let t = trend(c, n, from, self.params)?;
            start = start.max(t.from);
            match t.way * if above { -1 } else { 1 } {
                1 => wider = true,
                -1 => narrower = true,
                _ => {}
            }
            trends.push((u.clone(), c.clone(), above, strict, t));
            Some(Tree::Fixed(Formula::True))
        })?;
        if start - from > FEW {
            return None;
        }
        let at = |k: i64| {
            let put = |c: &Expr| c.substitute(&|v: &str| (v == n).then_some(num(k as f64)));
            plain(&mapped(t, &mut |u, c, above, strict| Some(Tree::Leaf { u: u.clone(), c: put(c), above, strict }))?)
        };
        if wider && narrower {
            return if or { self.connected(&trends, n, from) } else { None };
        }
        let mut out = (from..start).map(at).collect::<Option<Vec<_>>>()?;
        out.push(if wider == or && (wider || narrower) {
            plain(&mapped(t, &mut |u, c, above, strict| {
                let t = trend(c, n, from, self.params)?;
                let everywhere = || super::domain(u).map(Tree::Fixed);
                match t.goal {
                    Goal::Value(c) => Some(Tree::Leaf { u: u.clone(), c, above, strict: if t.way == 0 { strict } else { or } }),
                    Goal::Far(up) if up != above => everywhere(),
                    Goal::Far(_) => Some(Tree::Fixed(Formula::False)),
                }
            })?)?
        } else {
            at(start)?
        });
        Some(join(or, out))
    }

    /// 同じ式の区間 $[a_n,b_n]$ が、同じ向きに動きながらつながっている ⋃
    fn connected(&self, ends: &[(Expr, Expr, bool, bool, Trend)], n: &str, from: i64) -> Option<Formula> {
        let [p, q] = ends else { return None };
        let (lo, hi) = if p.2 { (p, q) } else { (q, p) };
        if !lo.2 || hi.2 || lo.0 != hi.0 || lo.4.way != hi.4.way || lo.4.from != from || hi.4.from != from {
            return None;
        }
        let next = |e: &Expr| e.substitute(&|v: &str| (v == n).then(|| add(var(n), num(1.0))));
        // 隣とのすき間が無い: 進む側で、次の初めが今の終わりを超えない
        let gap = if hi.4.way > 0 { sub(hi.1.clone(), next(&lo.1)) } else { sub(next(&hi.1), lo.1.clone()) };
        let (a, b) = ratio(&gap, n, self.params)?;
        let bottom = sign_from(&b, from, false)?;
        let touching = a.is_zero() || sign_from(&a, from, true)? * bottom > 0;
        if !touching || lo.3 && hi.3 && (a.is_zero() || sign_from(&a, from, false).is_none()) {
            return None;
        }
        // 空の区間が混ざると、つながらない
        let (a, b) = ratio(&sub(hi.1.clone(), lo.1.clone()), n, self.params)?;
        if sign_from(&a, from, false)? * sign_from(&b, from, false)? <= 0 {
            return None;
        }
        let end = |e: &(Expr, Expr, bool, bool, Trend), moving: bool| -> Option<Formula> {
            let (u, c, above, strict, t) = e;
            let (c, strict) = if moving {
                match &t.goal {
                    Goal::Value(c) => (c.clone(), true),
                    Goal::Far(_) => return super::domain(u),
                }
            } else {
                (c.substitute(&|v: &str| (v == n).then_some(num(from as f64))), *strict)
            };
            plain(&Tree::Leaf { u: u.clone(), c, above: *above, strict })
        };
        let up = hi.4.way > 0;
        Some(join(false, vec![end(lo, !up)?, end(hi, up)?]))
    }

    /// 式の値の集まりの条件
    fn collected(&self, i: &Image) -> Option<Formula> {
        if self.judging {
            if let Some((l, f)) = reduced(i, &var(&self.x), self.params) {
                return Some(join(false, vec![Formula::In(var(&self.x), l.set()?), f]));
            }
        }
        // 1 次式 v そのもの
        let domain = |v: &str, index: Index| {
            let v = var(v);
            match index.from {
                None => Formula::In(v, SetE::Numbers('ℤ')),
                Some(1) => Formula::In(v, SetE::Numbers('ℕ')),
                Some(k) => Formula::And(vec![Formula::In(v.clone(), SetE::Numbers('ℤ')), chain(num(k as f64), Rel::Le, v)]),
            }
        };
        let conds = || i.names.iter().map(|(v, index)| domain(v, *index)).chain(i.conds.iter().cloned()).collect::<Vec<_>>();
        if let (Expr::Var(v), [(w, _)]) = (&i.value, i.names.as_slice()) {
            if v == w {
                return Some(super::substitute(&join(false, conds()), &|n: &str| (n == v).then(|| var(&self.x))));
            }
        }
        // 使わない番号（値に出てこず、条件も無い）は外す
        let used = |v: &str| i.value.uses_var(v) || i.conds.iter().any(|f| mentions(f, v));
        let conds = i.names.iter().filter(|(v, _)| used(v)).map(|(v, index)| domain(v, *index)).chain(i.conds.iter().cloned()).collect();
        Some(Formula::In(var(&self.x), SetE::Builder { point: i.value.clone(), cond: Box::new(join(false, conds)) }))
    }

    /// 条件の中の、番号の消せる ⋃・⋂ を消したもの（1 つも無ければ None）
    fn formula(&mut self, f: &Formula, depth: usize) -> Option<Formula> {
        if depth > DEEP {
            return None;
        }
        let mut list = |v: &[Formula]| {
            let mut any = false;
            let out: Vec<Formula> = v
                .iter()
                .map(|g| match self.formula(g, depth + 1) {
                    Some(h) => {
                        any = true;
                        h
                    }
                    None => g.clone(),
                })
                .collect();
            any.then_some(out)
        };
        match f {
            Formula::And(v) => list(v).map(|v| join(false, v)),
            Formula::Or(v) => list(v).map(|v| join(true, v)),
            Formula::Not(a) => self.formula(a, depth + 1).map(|a| Formula::Not(Box::new(a))),
            Formula::Big { .. } | Formula::Quant { .. } => match (crate::views::nets::read(f, self.params), f) {
                (Some(net), _) => self.net(&net, depth + 1),
                (None, Formula::Big { or, vars, cond, body }) => self.big(*or, vars, cond, body, depth + 1),
                _ => None,
            },
            Formula::In(p, s) if matches!(p, Expr::Var(v) if *v == self.x) => self.set(s, depth + 1).map(|s| Formula::In(p.clone(), s)),
            _ => None,
        }
    }

    /// 条件の中の所属 $p\in S$ の、番号の消せる集合 S を消したもの（1 つも無ければ None）
    fn within(&mut self, f: &Formula, depth: usize) -> Option<Formula> {
        if depth > DEEP {
            return None;
        }
        let mut list = |v: &[Formula]| -> Option<Vec<Formula>> {
            let new: Vec<Option<Formula>> = v.iter().map(|g| self.within(g, depth + 1)).collect();
            new.iter().any(Option::is_some).then(|| new.into_iter().zip(v).map(|(n, g)| n.unwrap_or_else(|| g.clone())).collect())
        };
        match f {
            Formula::And(v) => list(v).map(Formula::And),
            Formula::Or(v) => list(v).map(Formula::Or),
            Formula::Not(a) => self.within(a, depth + 1).map(|a| Formula::Not(Box::new(a))),
            Formula::In(p, s) => {
                let own = if let SetE::Named(n) = s { crate::expand::set_def(n)? } else { s.clone() };
                self.set(&own, depth + 1).map(|s| Formula::In(p.clone(), s))
            }
            _ => None,
        }
    }

    fn set(&mut self, s: &SetE, depth: usize) -> Option<SetE> {
        if depth > DEEP {
            return None;
        }
        let mut two = |a: &SetE, b: &SetE| {
            let (p, q) = (self.set(a, depth + 1), self.set(b, depth + 1));
            (p.is_some() || q.is_some()).then(|| (Box::new(p.unwrap_or_else(|| a.clone())), Box::new(q.unwrap_or_else(|| b.clone()))))
        };
        match s {
            SetE::Union(a, b) => two(a, b).map(|(a, b)| SetE::Union(a, b)),
            SetE::Inter(a, b) => two(a, b).map(|(a, b)| SetE::Inter(a, b)),
            SetE::Diff(a, b) => two(a, b).map(|(a, b)| SetE::Diff(a, b)),
            SetE::SymDiff(a, b) => two(a, b).map(|(a, b)| SetE::SymDiff(a, b)),
            SetE::Complement(a) => self.set(a, depth + 1).map(|a| SetE::Complement(Box::new(a))),
            SetE::Builder { point: Expr::Var(v), cond } if s.has_big() || crate::views::nets::nested(s) => {
                let x = self.fresh("x");
                let cond = super::substitute(cond, &|w: &str| (w == v).then(|| var(&x)));
                let before = std::mem::replace(&mut self.x, x);
                let found = self.formula(&cond, depth + 1);
                let x = std::mem::replace(&mut self.x, before);
                let f = found?;
                Some(as_sets(&f, &x).unwrap_or_else(|| SetE::Builder { point: Expr::Var(v.clone()), cond: Box::new(super::substitute(&f, &|w: &str| (*w == *x).then(|| var(v)))) }))
            }
            // 平面の点の集合 {(x, 0.6) ∣ x ∈ limsup Aₙ} は、条件の中の集合ごとに（文書 33 の残りの組 2）
            SetE::Builder { point: point @ Expr::Tuple(_), cond } if s.has_big() || crate::views::nets::nested(s) => {
                Some(SetE::Builder { point: point.clone(), cond: Box::new(self.within(cond, depth + 1)?) })
            }
            // {p/q ∣ p ∈ ℤ, q ∈ ℕ} も、格子になれば格子に
            SetE::Builder { point, cond } if self.judging && !matches!(point, Expr::Tuple(_) | Expr::Var(_)) && !s.has_big() => {
                let (l, f) = lattice_of(point, cond, self.params).filter(|(l, _)| l.dense())?;
                let set = l.set()?;
                if set == *s {
                    return None;
                }
                let Expr::Var(x) = element() else { return None };
                Some(match f {
                    Formula::True => set,
                    f => SetE::Inter(Box::new(set), Box::new(as_sets(&f, &x)?)),
                })
            }
            _ => None,
        }
    }
}

/// 中の番号を消した条件に、格子の式が入ったか（外の番号の式として、もう一度読めない形）
fn inner_lattice(f: &Formula) -> bool {
    match f {
        Formula::And(v) | Formula::Or(v) => v.iter().any(inner_lattice),
        Formula::Not(a) => inner_lattice(a),
        Formula::In(_, SetE::Numbers('ℚ')) => false,
        Formula::In(_, SetE::Builder { .. }) => true,
        _ => false,
    }
}

/// 「かつ」を平らに並べる（関係の連鎖は 1 つずつ）
fn parts(f: &Formula, out: &mut Vec<Formula>) {
    match f {
        Formula::True => {}
        Formula::And(v) => v.iter().for_each(|g| parts(g, out)),
        Formula::Chain(c) if c.rels.len() > 1 => out.extend(c.rels.iter().enumerate().map(|(k, r)| chain(c.exprs[k].clone(), *r, c.exprs[k + 1].clone()))),
        f => out.push(f.clone()),
    }
}

/// 和の項（2 つ目は引くか）
fn summands(e: &Expr, minus: bool, out: &mut Vec<(Expr, bool)>) {
    match e {
        Expr::Neg(a) => summands(a, !minus, out),
        Expr::Bin(op @ (BinOp::Add | BinOp::Sub), a, b) => {
            summands(a, minus, out);
            summands(b, minus != (*op == BinOp::Sub), out);
        }
        e => out.push((e.clone(), minus)),
    }
}

/// 木の葉を書き換える（式の値の集まりがあれば None）
fn mapped(t: &Tree, leaf: &mut dyn FnMut(&Expr, &Expr, bool, bool) -> Option<Tree>) -> Option<Tree> {
    Some(match t {
        Tree::Fixed(f) => Tree::Fixed(f.clone()),
        Tree::Leaf { u, c, above, strict } => leaf(u, c, *above, *strict)?,
        Tree::Image(_) => return None,
        Tree::And(v) => Tree::And(v.iter().map(|t| mapped(t, leaf)).collect::<Option<_>>()?),
        Tree::Or(v) => Tree::Or(v.iter().map(|t| mapped(t, leaf)).collect::<Option<_>>()?),
    })
}

/// 木を条件に戻す（式の値の集まりがあれば None）
fn plain(t: &Tree) -> Option<Formula> {
    Some(match t {
        Tree::Fixed(f) => f.clone(),
        Tree::Leaf { u, c, above, strict } => {
            let r = if *strict { Rel::Lt } else { Rel::Le };
            if *above { chain(c.clone(), r, u.clone()) } else { chain(u.clone(), r, c.clone()) }
        }
        Tree::Image(_) => return None,
        Tree::And(v) => join(false, v.iter().map(plain).collect::<Option<_>>()?),
        Tree::Or(v) => join(true, v.iter().map(plain).collect::<Option<_>>()?),
    })
}

/// 要素の文字 x の条件を、集合の演算に（どの比べも片側が x そのもの）。直せない条件があれば None
fn as_sets(f: &Formula, x: &str) -> Option<SetE> {
    let is_x = |e: &Expr| matches!(e, Expr::Var(v) if v == x);
    let list = |v: &[Formula], or: bool| {
        // 区間は 1 つにまとめる（下の端と上の端）
        let items = v.iter().map(|g| as_sets(g, x)).collect::<Option<Vec<_>>>()?;
        items.into_iter().reduce(|a, b| match (a, b) {
            (a, b) if or => SetE::Union(Box::new(a), Box::new(b)),
            (SetE::Interval { lo, hi, lo_open, hi_open }, SetE::Interval { lo: l2, hi: h2, lo_open: lo2, hi_open: ho2 }) if hi.infinity_sign() == Some(1) && l2.infinity_sign() == Some(-1) => {
                let _ = (hi_open, lo2);
                SetE::Interval { lo, hi: h2, lo_open, hi_open: ho2 }
            }
            (SetE::Interval { lo, hi, lo_open, hi_open }, SetE::Interval { lo: l2, hi: h2, lo_open: lo2, hi_open: ho2 }) if lo.infinity_sign() == Some(-1) && h2.infinity_sign() == Some(1) => {
                let _ = (lo_open, ho2);
                SetE::Interval { lo: l2, hi, lo_open: lo2, hi_open }
            }
            (a, b) => SetE::Inter(Box::new(a), Box::new(b)),
        })
    };
    let ray = |e: &Expr, up: bool, open: bool| {
        if up {
            SetE::Interval { lo: e.clone(), hi: num(f64::INFINITY), lo_open: open, hi_open: true }
        } else {
            SetE::Interval { lo: num(f64::NEG_INFINITY), hi: e.clone(), lo_open: true, hi_open: open }
        }
    };
    Some(match f {
        Formula::True => SetE::Numbers('ℝ'),
        Formula::False => SetE::Empty,
        // 集合の条件を先に（ℤ ∩ [1, ∞)）
        Formula::And(v) => {
            let (sets, rest): (Vec<Formula>, Vec<Formula>) = v.iter().cloned().partition(|g| matches!(g, Formula::In(..)));
            match (sets.is_empty(), rest.is_empty()) {
                (false, false) => SetE::Inter(Box::new(list(&sets, false)?), Box::new(list(&rest, false)?)),
                _ => list(v, false)?,
            }
        }
        Formula::Or(v) => list(v, true)?,
        Formula::Not(a) => SetE::Complement(Box::new(as_sets(a, x)?)),
        Formula::In(p, s) if is_x(p) => s.clone(),
        Formula::Ne(a, b) if is_x(a) && !b.uses_var(x) => SetE::Complement(Box::new(SetE::Finite(vec![b.clone()]))),
        Formula::Chain(c) if c.rels.len() == 1 => {
            let (a, b) = (&c.exprs[0], &c.exprs[1]);
            let (e, left) = if is_x(a) && !b.uses_var(x) {
                (b, true)
            } else if is_x(b) && !a.uses_var(x) {
                (a, false)
            } else {
                return None;
            };
            match c.rels[0] {
                Rel::Eq => SetE::Finite(vec![e.clone()]),
                r => ray(e, matches!(r, Rel::Gt | Rel::Ge) == left, matches!(r, Rel::Lt | Rel::Gt)),
            }
        }
        _ => return None,
    })
}

// ---------------------------------------------------------------------------
// 格子になる式の値
// ---------------------------------------------------------------------------

/// 積の因子（2 つ目は分母か）。符号・有理数の倍は `c` に
fn divisors(e: &Expr, under: bool, c: &mut Rat, out: &mut Vec<(Expr, bool)>, params: &Params) -> Option<()> {
    let mut vars = Vec::new();
    e.collect_vars(&mut vars);
    if vars.iter().all(|v| params.contains_key(v)) {
        let q = belongs::exact_rational(e, params).filter(|q| !q.is_zero())?;
        *c = if under { c.clone() / q } else { c.clone() * q };
        return Some(());
    }
    match e {
        Expr::Neg(a) => {
            *c = -c.clone();
            divisors(a, under, c, out, params)
        }
        Expr::Bin(BinOp::Add | BinOp::Sub, a, b) if **b == num(0.0) => divisors(a, under, c, out, params),
        Expr::Bin(BinOp::Add, a, b) if **a == num(0.0) => divisors(b, under, c, out, params),
        Expr::Bin(BinOp::Sub, a, b) if **a == num(0.0) => {
            *c = -c.clone();
            divisors(b, under, c, out, params)
        }
        Expr::Bin(BinOp::Mul, a, b) => divisors(a, under, c, out, params).and_then(|()| divisors(b, under, c, out, params)),
        Expr::Bin(BinOp::Div, a, b) => divisors(a, under, c, out, params).and_then(|()| divisors(b, !under, c, out, params)),
        e => {
            out.push((e.clone(), under));
            Some(())
        }
    }
}

fn whole_power(b: &Rat, k: i64) -> Rat {
    let v = b.pow(k.unsigned_abs() as isize);
    if k < 0 { Rat::ONE / v } else { v }
}

/// $b^{\alpha n+\beta}$（`under` なら分母）の、番号によらない倍と、番号が 1 つ進むごとの倍
fn powers(b: &Expr, k: &Expr, under: bool, n: &str, params: &Params) -> Option<(Rat, Rat)> {
    let b = belongs::exact_rational(b, params).filter(|b| !b.is_zero())?;
    let (k, one) = ratio(k, n, params)?;
    let k = k.scale(&(Rat::ONE / number(&one)?));
    if k.deg() != 1 {
        return None;
    }
    let turn = if under { -1 } else { 1 };
    let part = |j: usize| i64::try_from(num::as_int(&k.0.get(j).cloned().unwrap_or(Rat::ZERO))?).ok().filter(|v| v.abs() < 1_000).map(|v| v * turn);
    Some((whole_power(&b, part(0)?), whole_power(&b, part(1)?)))
}

/// 分母・指数の番号の動き方
struct Scale {
    lattice: Lattice,
    /// $u$（要素の式の、分子の整数の係数）の符号。番号によって両方あれば None
    sign: Option<i32>,
    /// 同じ数を、いくらでも大きい分子で書けるか
    growing: bool,
    /// 番号の動く式（条件に `u` を掛けて番号を消すときに使う）
    u: Expr,
}

/// 整数の全部を動く $p$ の係数 $u(n,\dots)$ の動き。$\bigcup_n u(n)\,\mathbb Z$ が格子になるときだけ
fn scale(c: Rat, factors: &[(Expr, bool)], names: &[(String, Index)], params: &Params) -> Option<Scale> {
    let mut c = c;
    let mut lattice: Option<Lattice> = Some(Lattice::integers());
    let mut signs = Some(1);
    let mut growing = false;
    let mut left: Vec<&(Expr, bool)> = factors.iter().collect();
    let mut u = num(1.0);
    for (e, under) in factors {
        u = if *under { div(u, e.clone()) } else { mul(u, e.clone()) };
    }
    u = mul(fraction(&c)?, u);
    for (n, index) in names {
        let (mine, rest): (Vec<_>, Vec<_>) = left.into_iter().partition(|(e, _)| e.uses_var(n));
        left = rest;
        if mine.is_empty() {
            continue;
        }
        // 1 つの番号だけの式
        if names.iter().any(|(m, _)| m != n && mine.iter().any(|(e, _)| e.uses_var(m))) {
            return None;
        }
        if let [(Expr::Bin(BinOp::Pow, b, k), under)] = mine.as_slice() {
            if !b.uses_var(n) {
                let (first, r) = powers(b, k, *under, n, params)?;
                c *= first;
                if r < Rat::ZERO {
                    signs = None;
                }
                let (top, bottom) = (num::as_int(&r), num::as_int(&(Rat::ONE / r.clone())));
                match (top, bottom, index.from) {
                    // r = ±1
                    (Some(_), Some(_), _) => {}
                    (_, Some(t), _) | (Some(t), _, None) => {
                        growing = true;
                        lattice = match lattice {
                            Some(l) => Some(l.product(&Lattice::new(&Rat::ONE, &t)?)?),
                            None => None,
                        };
                    }
                    // 初めの番号がいちばん細かい
                    (Some(_), None, Some(from)) => c *= whole_power(&r, from),
                    _ => return None,
                }
                continue;
            }
        }
        // 分母だけにある: どの整数 m も、ある番号の分母を割り切るか
        if mine.iter().any(|(_, under)| !under) {
            return None;
        }
        let factorial = |e: &Expr| matches!(e, Expr::Call(Func::Gamma, a) if a.len() == 1 && ratio(&a[0], n, params).is_some_and(|(p, q)| q.deg() == 0 && p.deg() == 1 && num::sign(&(p.lc() / q.lc())) > 0));
        if let [(e, _)] = mine.as_slice() {
            if factorial(e) && index.from.is_some_and(|k| k >= 0) {
                (lattice, growing) = (None, true);
                continue;
            }
        }
        let mut d = Poly::constant(Rat::ONE);
        for (e, _) in &mine {
            let (p, q) = ratio(e, n, params)?;
            d = d.mul(&p.scale(&(Rat::ONE / number(&q)?)));
        }
        // 整数の根 r があれば、d(r + m j) は（係数の分母を払って）m の倍数
        let roots = rational_roots(&d, &Budget::new(100_000)).ok()?;
        if d.deg() < 1 || !roots.iter().any(|r| num::as_int(r).is_some()) {
            return None;
        }
        (lattice, growing) = (None, true);
        signs = match index.from.and_then(|from| sign_from(&d, from, false).or_else(|| sign_from(&d, from + 1, false).filter(|_| d.eval(&Rat::from(Int::from(from))).is_zero()))) {
            Some(s) => signs.map(|t| t * s),
            None => None,
        };
    }
    if !left.is_empty() {
        return None;
    }
    let sign = signs.map(|s| s * num::sign(&c));
    let lattice = match lattice {
        None => Lattice::rationals(),
        Some(l) => l.times(&c)?,
    };
    Some(Scale { lattice, sign, growing, u })
}

/// 集まりが「格子の数で、x の条件を満たすもの」なら、その格子と条件
fn reduced(i: &Image, x: &Expr, params: &Params) -> Option<(Lattice, Formula)> {
    let value = crate::expand::expand(&i.value, params).ok()?;
    let mut c = Rat::ONE;
    let mut factors = Vec::new();
    divisors(&value, false, &mut c, &mut factors, params)?;
    // 1 次で、ほかの所に出てこない整数 p。範囲が整数の全部のものを先に
    let mut order: Vec<usize> = (0..i.names.len()).collect();
    order.sort_by_key(|&k| i.names[k].1.from.is_some());
    order.into_iter().find_map(|k| {
        let (p, range) = &i.names[k];
        let at: Vec<usize> = (0..factors.len()).filter(|&j| factors[j].0.uses_var(p)).collect();
        let [j] = at.as_slice() else { return None };
        if factors[*j] != (var(p), false) {
            return None;
        }
        let mut rest = factors.clone();
        rest.remove(*j);
        let names: Vec<(String, Index)> = i.names.iter().filter(|(v, _)| v != p).cloned().collect();
        let s = scale(c.clone(), &rest, &names, params)?;
        let mut conds = Vec::new();
        i.conds.iter().for_each(|f| parts(f, &mut conds));
        if let Some(from) = range.from {
            conds.push(chain(num(from as f64), Rel::Le, var(p)));
        }
        bounded(&s, p, &names, &conds, x, params, false).map(|f| (s.lattice.clone(), f))
    })
}

/// 番号と p の条件を、値 x = u p の条件に。`every` なら、どの番号の u でも同じ条件になるときだけ
fn bounded(s: &Scale, p: &str, names: &[(String, Index)], conds: &[Formula], x: &Expr, params: &Params, every: bool) -> Option<Formula> {
    let mut out = Vec::new();
    let mut loose = 0;
    // 既約の書き方に限る条件 gcd(p, q) = 1
    let prime = |f: &Formula| {
        let Formula::Chain(c) = f else { return false };
        let ([Expr::Call(Func::Gcd, a), Expr::Num(1.0)] | [Expr::Num(1.0), Expr::Call(Func::Gcd, a)], [Rel::Eq]) = (&c.exprs[..], &c.rels[..]) else { return false };
        let [(q, index)] = names else { return false };
        let pair = |a: &Expr, b: &Expr| *a == var(p) && *b == var(q);
        a.len() == 2 && (pair(&a[0], &a[1]) || pair(&a[1], &a[0])) && index.from.is_none_or(|k| k <= 1) && !s.u.uses_var(p) && ratio(&s.u, q, params).is_some_and(|(n, d)| n.deg() == 0 && d.deg() == 1 && d.0[0].is_zero())
    };
    let lowest = conds.iter().any(&prime);
    for f in conds {
        if prime(f) {
            continue;
        }
        let (l, r, m) = match f {
            Formula::Chain(c) if c.rels.len() == 1 => (&c.exprs[0], Some(c.rels[0]), &c.exprs[1]),
            Formula::Ne(a, b) => (a, None, b),
            _ => return None,
        };
        let e = crate::expand::expand(&sub(l.clone(), m.clone()), params).ok()?;
        if !e.uses_var(p) {
            // 番号だけの条件: 大きい番号ではいつも成り立つものだけ（格子は、どこから始めても同じ）
            let [(n, index)] = names else { return None };
            if index.from.is_none() && r.is_some() || lowest || every {
                return None;
            }
            let (a, b) = ratio(&e, n, params)?;
            if a.is_zero() || !s.growing {
                return None;
            }
            let far = num::sign(&(a.lc() / b.lc()));
            let holds = match r {
                None => true,
                Some(Rel::Lt | Rel::Le) => far < 0,
                Some(Rel::Gt | Rel::Ge) => far > 0,
                Some(Rel::Eq) => false,
            };
            if !holds {
                return None;
            }
            // 値の無い所（分母が 0）だけを除く条件か、ずっと成り立つ所からの条件
            continue;
        }
        // a p + b と 0 の比べ
        let a = crate::diff::diff(&e, p).ok().filter(|a| !a.uses_var(p))?;
        let a = belongs::exact_rational(&a, params).filter(|a| !a.is_zero())?;
        let b = e.substitute(&|v: &str| (v == p).then_some(num(0.0)));
        let rational = belongs::exact_rational(&b, params);
        let compare = |a: &Rat, b: &Rat, r: Option<Rel>| -> Option<Formula> {
            // a x + b と 0 → x と −b/a
            let end = fraction(&(-(b.clone() / a.clone())))?;
            Some(match r {
                None => Formula::Ne(x.clone(), end),
                Some(r) => {
                    let turned = *a < Rat::ZERO;
                    let r = match (r, turned) {
                        (Rel::Lt, true) => Rel::Gt,
                        (Rel::Le, true) => Rel::Ge,
                        (Rel::Gt, true) => Rel::Lt,
                        (Rel::Ge, true) => Rel::Le,
                        (r, _) => r,
                    };
                    chain(x.clone(), r, end)
                }
            })
        };
        if !s.growing {
            // u は 1 つの数: p = x/u
            let u = belongs::exact_rational(&s.u, params).or_else(|| {
                let [(n, _)] = names else { return None };
                let (a, b) = ratio(&s.u, n, params)?;
                Some(number(&a)? / number(&b)?)
            })?;
            out.push(compare(&(a / u), &rational?, r)?);
            continue;
        }
        match rational {
            Some(b) if !b.is_zero() || s.sign.is_none() => {
                // p と数の比べ: 分子をいくらでも大きく書けるので、残るのは x の符号だけ
                let k = -(b / a.clone());
                let up = match r {
                    None => {
                        // p ≠ 0 は x ≠ 0。ほかの数は、別の書き方で避けられる
                        if k.is_zero() {
                            out.push(Formula::Ne(x.clone(), num(0.0)));
                        } else if lowest || every {
                            return None;
                        }
                        continue;
                    }
                    Some(Rel::Eq) => return None,
                    Some(r) => matches!(r, Rel::Gt | Rel::Ge) == (a > Rat::ZERO),
                };
                let open = matches!(r, Some(Rel::Lt | Rel::Gt));
                // 整数の比べ p ≥ least（up）・p ≤ least に
                let least = if up {
                    let c = k.ceil();
                    if open && Rat::from(c.clone()) == k { c + Int::ONE } else { c }
                } else {
                    let c = -k.floor();
                    if open && Rat::from(-c.clone()) == k { c + Int::ONE } else { c }
                };
                loose += 1;
                if least < Int::ZERO || (lowest || every) && least > Int::ONE {
                    return None;
                }
                let some = least > Int::ZERO;
                match s.sign {
                    Some(t) => {
                        let above = up == (t > 0);
                        let r = match (above, some) {
                            (true, true) => Rel::Gt,
                            (true, false) => Rel::Ge,
                            (false, true) => Rel::Lt,
                            (false, false) => Rel::Le,
                        };
                        out.push(chain(x.clone(), r, num(0.0)));
                    }
                    None if loose > 1 => return None,
                    None if some => out.push(Formula::Ne(x.clone(), num(0.0))),
                    None => {}
                }
            }
            // 番号と比べる条件 p ≤ a q: u を掛けて番号が消えるとき
            _ => {
                let b = belongs::exact_rational(&b, params).or_else(|| constant(&mul(b.clone(), s.u.clone()), params)).or_else(|| {
                    let [(n, _)] = names else { return None };
                    let (p, q) = ratio(&mul(b.clone(), s.u.clone()), n, params)?;
                    let (g, h) = (p.divrem(&q), q.lc());
                    (g.1.is_zero() && g.0.deg() <= 0 && !h.is_zero()).then(|| g.0.lc())
                })?;
                let r = match (r, s.sign) {
                    (Some(Rel::Eq), _) => return None,
                    (None, _) => None,
                    (r, Some(1)) => r,
                    (Some(r), Some(_)) => Some(match r {
                        Rel::Lt => Rel::Gt,
                        Rel::Le => Rel::Ge,
                        Rel::Gt => Rel::Lt,
                        _ => Rel::Le,
                    }),
                    _ => return None,
                };
                out.push(compare(&a, &b, r)?);
            }
        }
    }
    Some(join(false, out))
}

/// 分子と分母で同じ因子が消えて、数だけが残る式の値（$2^n\cdot\frac1{2^n}$）
fn constant(e: &Expr, params: &Params) -> Option<Rat> {
    let (mut c, mut out) = (Rat::ONE, Vec::new());
    divisors(e, false, &mut c, &mut out, params)?;
    while let Some((e, under)) = out.pop() {
        let k = out.iter().position(|(f, u)| *f == e && *u != under)?;
        out.remove(k);
    }
    Some(c)
}

fn lattice_of(point: &Expr, cond: &Formula, params: &Params) -> Option<(Lattice, Formula)> {
    let mut e = Eraser::new(params, true);
    let image = e.image(point, cond)?;
    reduced(&image, &element(), params)
}

// ---------------------------------------------------------------------------
// 入口
// ---------------------------------------------------------------------------

/// 内包 {式 ∣ 条件} が格子なら、格子とほかの条件（要素の文字は [`element`]）
pub(crate) fn lattice(s: &SetE, params: &Params) -> Option<(Lattice, Formula)> {
    let SetE::Builder { point, cond } = s else { return None };
    if matches!(point, Expr::Tuple(_) | Expr::Var(_)) || s.has_big() {
        return None;
    }
    lattice_of(point, cond, params)
}

/// 判定に使う集合: 番号の消せる ⋃・⋂ を消し、分数の内包を ℚ・格子に直したもの（無ければそのまま）
pub(crate) fn judged(s: &SetE, params: &Params) -> SetE {
    if !matches!(s, SetE::Builder { .. } | SetE::Union(..) | SetE::Inter(..) | SetE::Diff(..) | SetE::SymDiff(..) | SetE::Complement(_)) {
        return s.clone();
    }
    Eraser::new(params, true).set(s, 0).unwrap_or_else(|| s.clone())
}

/// 番号の消せる ⋃・⋂ を消した集合（図のため。式の値の集まりは、番号も動かした内包のまま）。消せる所が無ければ None
pub(crate) fn drawn(s: &SetE, params: &Params) -> Option<SetE> {
    if !s.has_big() && !crate::views::nets::nested(s) {
        return None;
    }
    Eraser::new(params, false).set(s, 0).filter(|t| !t.has_big())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn way(src: &str) -> Option<(i64, i32, String)> {
        let e = crate::parser::parse(src).ok()?;
        let t = trend(&e, "n", 1, &Params::new())?;
        let goal = match t.goal {
            Goal::Value(v) => belongs::exact_rational(&v, &Params::new()).map_or("?".into(), |q| q.to_string()),
            Goal::Far(up) => if up { "+" } else { "-" }.into(),
        };
        Some((t.from, t.way, goal))
    }

    #[test]
    fn trends_are_read_from_the_formula() {
        let is = |src: &str, from: i64, w: i32, goal: &str| assert_eq!(way(src), Some((from, w, goal.to_string())), "{src}");
        is("n", 1, 1, "+");
        is("3+1/n", 1, -1, "3");
        is("n/(n+1)", 1, 1, "1");
        is("(2n+5)/(n+7)", 1, 1, "2");
        is("2^n", 1, 1, "+");
        is("1/2^n", 1, -1, "0");
        is("5-1/3^n", 1, 1, "5");
        is("-n^2", 1, -1, "-");
        // (n − 4)² は 4 から先で増える
        is("(n-4)^2", 4, 1, "+");
        is("sqrt(n)", 1, 1, "+");
        // 向きの分からないものは答えない
        assert!(way("sin(n)").is_none() && way("(-1)^n/n").is_none() && way("n-2^n").is_none());
    }
}
