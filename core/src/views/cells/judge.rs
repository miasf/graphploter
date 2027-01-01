//! 集合の条件を、マス 1 つの上で「全部で成り立つ・どこでも成り立たない・分からない」に分ける（`views/cells.rs`）。
//!
//! - 条件は、否定を原子（`g ≤ 0`・`g < 0`・`g = 0`・`g ≠ 0`）まで押し込んだ木 [`Node`] にする。原子の式が値を持たない点は、
//!   否定してもその点では成り立たない（描く道 `logic.rs` と同じ約束）
//! - 原子は 3 通り。[`Atom::Poly`]: 有理数の係数の 2 次以下の式。マスの角の値を整数でちょうど計算する（`0.1` は 1/10）。
//!   [`Atom::Interval`]: 区間演算（`crate::interval` の飾り付きの区間）。[`Atom::Sample`]: どちらも使えない式。標本の点で決める（見積もり）
//! - 「全部で」「どこでも」は**マスの内側**（縁の線を除く）について言う。縁の線は面積 0 なので、面積の挟みは変わらない。
//!   等式だけは、左と下の縁を含むマスで見る（点や直線が、隣り合う 2 つのマスに二度数えられないように）
//! - `|u|`・`max`・`min` は、一次の形で入っていれば「かつ・または」に開く（縁がマスの線に重なる正方形・ひし形をちょうど数えるため）

use fieldnum::trees::CollectTree as _;
use std::collections::BTreeMap;
use std::rc::Rc;

use crate::diff::diff;
use crate::eval::{Params, Program};
use crate::exact::num::{self, Int, Rat};
use crate::functions::Func;
use crate::interval::{Dec, Interval};
use crate::logic::Op;
use crate::parser::{BinOp, Constant, Expr, Formula, Rel};
use crate::views::Row;

/// マス 1 つ: 深さ `n`（1 辺 $H/2^n$）の、左下の角 $(k, l) \cdot H/2^n$ のマス
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Cell {
    pub n: u32,
    pub k: i64,
    pub l: i64,
}

/// マスの上での条件の成り立ち方
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Truth {
    All,
    Nowhere,
    Unknown,
}

/// 条件の木（枝は分け合う。マスを割るごとに、もう決まった枝を落とす）
#[derive(Debug, Clone)]
pub enum Node {
    Yes,
    No,
    Atom(usize),
    And(Rc<Vec<Node>>),
    Or(Rc<Vec<Node>>),
}

impl Node {
    fn and(items: Vec<Node>) -> Node {
        join(items, true)
    }

    fn or(items: Vec<Node>) -> Node {
        join(items, false)
    }
}

fn join(items: Vec<Node>, all: bool) -> Node {
    let mut out = Vec::with_capacity(items.len());
    for n in items {
        match (n, all) {
            (Node::No, true) => return Node::No,
            (Node::Yes, false) => return Node::Yes,
            (Node::Yes, true) | (Node::No, false) => {}
            (n, _) => out.push(n),
        }
    }
    match (out.len(), all) {
        (0, true) => Node::Yes,
        (0, false) => Node::No,
        (1, _) => out.remove(0),
        (_, true) => Node::And(Rc::new(out)),
        (_, false) => Node::Or(Rc::new(out)),
    }
}

enum Atom {
    Poly(Op, Poly),
    Interval(Op, Box<Ranged>),
    Sample(Op, Box<Program>),
}

/// 条件を判定するもの
pub struct Judge {
    atoms: Vec<Atom>,
    /// 判定が標本に頼る（証明つきと言わない）
    pub guessed: bool,
    /// 根のマスの 1 辺 H
    root: f64,
    /// 今のマスで、原子ごとに求めた答え（同じ原子が木に何度も出るため）
    seen: Vec<(u64, Truth)>,
    stamp: u64,
}

// ---------------------------------------------------------------------------
// 条件を読む
// ---------------------------------------------------------------------------

/// 読んでいる途中（根の大きさが決まる前）の原子
struct Raw {
    op: Op,
    kind: RawKind,
}

enum RawKind {
    /// $x^2, xy, y^2, x, y, 1$ の係数と、もとの式
    Poly([Rat; 6], Expr),
    Interval(Expr, Box<Ranged>),
    Sample(Box<Program>),
}

/// 集合の条件の木と原子（大きさの決まっていないマスのための）
pub struct Condition {
    atoms: Vec<Raw>,
    pub node: Node,
    pub guessed: bool,
}

/// `|u|`・max・min を開く回数の上限（超えたら区間演算のまま）
const MAX_SPLITS: usize = 6;

impl Condition {
    /// 集合の印・∈・∃ を消した論理式を読む。座標は x, y
    pub fn read(f: &Formula, row: &Row) -> Result<Condition, String> {
        let mut c = Condition { atoms: Vec::new(), node: Node::No, guessed: false };
        c.node = c.formula(f, false, row)?;
        Ok(c)
    }

    fn formula(&mut self, f: &Formula, neg: bool, row: &Row) -> Result<Node, String> {
        let mut list = |v: &[Formula], neg: bool| v.iter().map(|g| self.formula(g, neg, row)).collect::<Result<Vec<_>, _>>();
        Ok(match f {
            Formula::True => if neg { Node::No } else { Node::Yes },
            Formula::False => if neg { Node::Yes } else { Node::No },
            Formula::Not(a) => self.formula(a, !neg, row)?,
            Formula::And(v) => join(list(v, neg)?, !neg),
            Formula::Or(v) => join(list(v, neg)?, neg),
            Formula::Implies(a, b) => {
                let v = vec![self.formula(a, !neg, row)?, self.formula(b, neg, row)?];
                join(v, neg)
            }
            Formula::Nand(a, b) => {
                let v = vec![self.formula(a, !neg, row)?, self.formula(b, !neg, row)?];
                join(v, neg)
            }
            Formula::Nor(a, b) => {
                let v = vec![self.formula(a, !neg, row)?, self.formula(b, !neg, row)?];
                join(v, !neg)
            }
            Formula::Xor(a, b) | Formula::Iff(a, b) => {
                let differ = matches!(f, Formula::Xor(..)) != neg;
                let one = Node::and(vec![self.formula(a, false, row)?, self.formula(b, differ, row)?]);
                let other = Node::and(vec![self.formula(a, true, row)?, self.formula(b, !differ, row)?]);
                Node::or(vec![one, other])
            }
            Formula::Chain(c) => {
                let mut v = Vec::new();
                for (k, rel) in c.rels.iter().enumerate() {
                    let (a, b) = (&c.exprs[k], &c.exprs[k + 1]);
                    v.push(match (rel, neg) {
                        (Rel::Lt, false) | (Rel::Ge, true) => self.relation(a, Op::Lt, b, row)?,
                        (Rel::Le, false) | (Rel::Gt, true) => self.relation(a, Op::Le, b, row)?,
                        (Rel::Gt, false) | (Rel::Le, true) => self.relation(b, Op::Lt, a, row)?,
                        (Rel::Ge, false) | (Rel::Lt, true) => self.relation(b, Op::Le, a, row)?,
                        (Rel::Eq, false) => self.relation(a, Op::Eq, b, row)?,
                        (Rel::Eq, true) => self.relation(a, Op::Ne, b, row)?,
                    });
                }
                join(v, !neg)
            }
            Formula::Ne(a, b) => self.relation(a, if neg { Op::Eq } else { Op::Ne }, b, row)?,
            Formula::In(..) | Formula::Set(_) | Formula::Big { .. } | Formula::Quant { .. } => return Err("この集合は、マスで測れる形に直せません".into()),
        })
    }

    /// 原子 `a 関係 b`
    fn relation(&mut self, a: &Expr, op: Op, b: &Expr, row: &Row) -> Result<Node, String> {
        let saved = crate::expand::begin_watch();
        let sides = row.expanded(a).and_then(|a| Ok((a, row.expanded(b)?)));
        let rough = crate::expand::end_watch(saved);
        let (a, b) = sides?;
        if a.len() != b.len() || a.is_empty() {
            return Err("条件の左右の成分の数が違います".into());
        }
        let parts = a.iter().zip(&b).map(|(a, b)| self.compare(a, op, b, rough, row)).collect::<Result<Vec<_>, _>>()?;
        Ok(join(parts, op != Op::Ne))
    }

    fn compare(&mut self, a: &Expr, op: Op, b: &Expr, rough: bool, row: &Row) -> Result<Node, String> {
        let mut names = Vec::new();
        a.collect_vars(&mut names);
        b.collect_vars(&mut names);
        names.retain(|n| row.params.contains_key(n));
        crate::expand::note_params(&names);
        let g = Expr::Bin(BinOp::Sub, Box::new(a.clone()), Box::new(b.clone()));
        // スライダーの値を数にする（値は、欄に見えている 10 進の数そのもの）
        let real = crate::eval::real_expression(&g, row.params);
        let filled = g.rewrite(&|e| match e {
            Expr::Var(n) if n != "x" && n != "y" => row.params.get(n).filter(|v| v.im == 0.0 && v.re.is_finite()).map(|v| Expr::Num(v.re)),
            _ => None,
        });
        if real && !rough {
            // ±∞ との比べ
            let sign = |e: &Expr| e.infinity_sign();
            match (sign(a), sign(b)) {
                (None, None) => {}
                (s, t) if poly(if s.is_some() { b } else { a }).is_some() || (s.is_some() && t.is_some()) => {
                    let (s, t) = (s.unwrap_or(0), t.unwrap_or(0));
                    let yes = match op {
                        Op::Le | Op::Lt => s < t,
                        Op::Eq => false,
                        Op::Ne => s != t,
                    };
                    return Ok(if yes { Node::Yes } else { Node::No });
                }
                _ => return self.sample(op, &g, row),
            }
            if let Some(n) = self.certain(&filled, op, 0) {
                return Ok(n);
            }
        }
        self.sample(op, &g, row)
    }

    fn push(&mut self, op: Op, kind: RawKind) -> Node {
        self.atoms.push(Raw { op, kind });
        Node::Atom(self.atoms.len() - 1)
    }

    fn sample(&mut self, op: Op, g: &Expr, row: &Row) -> Result<Node, String> {
        self.guessed = true;
        let p = row.compile(g, &["x", "y"])?;
        Ok(self.push(op, RawKind::Sample(Box::new(p))))
    }

    /// 確かな判定のできる原子にする（できなければ None）
    fn certain(&mut self, g: &Expr, op: Op, splits: usize) -> Option<Node> {
        if let Some(p) = poly(g) {
            if let Some(c) = quadratic(&p) {
                if c[..5].iter().all(Rat::is_zero) {
                    let s = num::sign(&c[5]);
                    let yes = match op {
                        Op::Le => s <= 0,
                        Op::Lt => s < 0,
                        Op::Eq => s == 0,
                        Op::Ne => s != 0,
                    };
                    return Some(if yes { Node::Yes } else { Node::No });
                }
                return Some(self.push(op, RawKind::Poly(c, g.clone())));
            }
        }
        if matches!(op, Op::Le | Op::Lt) {
            let mut terms = Vec::new();
            if flatten(g, &Rat::from(1), &mut terms) {
                if let Some(n) = self.root_term(&terms, op) {
                    return Some(n);
                }
                if splits < MAX_SPLITS {
                    if let Some(n) = self.opened(&terms, op, splits) {
                        return Some(n);
                    }
                }
            }
        }
        let r = Ranged::new(g)?;
        Some(self.push(op, RawKind::Interval(g.clone(), Box::new(r))))
    }

    /// $\alpha \sqrt u + \beta \le 0$（$u$ がいつも 0 以上の 2 次以下の式）を、$u$ と $(\beta/\alpha)^2$ の比べに直す
    fn root_term(&mut self, terms: &[(Rat, Expr)], op: Op) -> Option<Node> {
        let mut root = None;
        let mut rest = Rat::ZERO;
        for (c, e) in terms {
            match e {
                Expr::Call(Func::Sqrt, a) if root.is_none() && nonneg(&a[0]) => root = Some((c.clone(), a[0].clone())),
                e => rest += c * constant(e)?,
            }
        }
        let (alpha, u) = root?;
        quadratic(&poly(&u)?)?;
        // √u 関係 c
        let c = -rest / alpha.clone();
        let below = num::sign(&alpha) > 0;
        let s = num::sign(&c);
        let square = expr_of(&(&c * &c))?;
        let (big, small) = if below { (square, u) } else { (u, square) };
        match (below, op) {
            (true, _) if s < 0 => Some(Node::No),
            (true, Op::Lt) if s == 0 => Some(Node::No),
            (false, _) if s < 0 => Some(Node::Yes),
            (false, Op::Le) if s == 0 => Some(Node::Yes),
            _ => self.certain(&Expr::Bin(BinOp::Sub, Box::new(small), Box::new(big)), op, MAX_SPLITS),
        }
    }

    /// 一次の形で入った |u|・max・min を 1 つ開く
    fn opened(&mut self, terms: &[(Rat, Expr)], op: Op, splits: usize) -> Option<Node> {
        let at = terms.iter().position(|(_, e)| matches!(e, Expr::Call(Func::Abs | Func::Max | Func::Min, _)))?;
        let (c, Expr::Call(f, args)) = &terms[at] else { return None };
        let up = num::sign(c) > 0;
        let choices: Vec<Expr> = match f {
            Func::Abs => vec![args[0].clone(), Expr::Neg(Box::new(args[0].clone()))],
            // 片方だけに値がある点で違う答えにならないように、値がどこでもある式だけ
            _ => args.iter().all(total).then(|| args.clone())?,
        };
        let and = up == !matches!(f, Func::Min);
        let mut out = Vec::new();
        for e in choices {
            let mut next = terms.to_vec();
            next[at].1 = e;
            out.push(self.certain(&sum_of(&next)?, op, splits + 1)?);
        }
        Some(join(out, and))
    }
}

/// 式を、有理数の係数の付いた項の和に開く（できれば true）
fn flatten(e: &Expr, c: &Rat, out: &mut Vec<(Rat, Expr)>) -> bool {
    match e {
        Expr::Neg(a) => flatten(a, &-c.clone(), out),
        Expr::Bin(BinOp::Add, a, b) => flatten(a, c, out) && flatten(b, c, out),
        Expr::Bin(BinOp::Sub, a, b) => flatten(a, c, out) && flatten(b, &-c.clone(), out),
        Expr::Bin(BinOp::Mul, a, b) => match (constant(a), constant(b)) {
            (Some(k), _) => flatten(b, &(c * k), out),
            (_, Some(k)) => flatten(a, &(c * k), out),
            _ => {
                out.push((c.clone(), e.clone()));
                true
            }
        },
        Expr::Bin(BinOp::Div, a, b) => match constant(b) {
            Some(k) if !k.is_zero() => flatten(a, &(c / k), out),
            _ => {
                out.push((c.clone(), e.clone()));
                true
            }
        },
        _ => {
            out.push((c.clone(), e.clone()));
            true
        }
    }
}

/// 有理数をちょうど表す式（分子・分母が f64 でちょうど書けるときだけ）
fn expr_of(r: &Rat) -> Option<Expr> {
    let int = |v: Int| i64::try_from(&v).ok().filter(|v| v.unsigned_abs() < 1 << 53).map(|v| Expr::Num(v as f64));
    let (p, q) = (int(r.numerator().clone())?, int(Int::from(r.denominator().clone()))?);
    Some(if q == Expr::Num(1.0) { p } else { Expr::Bin(BinOp::Div, Box::new(p), Box::new(q)) })
}

fn sum_of(terms: &[(Rat, Expr)]) -> Option<Expr> {
    let mut out: Option<Expr> = None;
    for (c, e) in terms {
        let t = if *c == Rat::from(1) { e.clone() } else { Expr::Bin(BinOp::Mul, Box::new(expr_of(c)?), Box::new(e.clone())) };
        out = Some(match out {
            None => t,
            Some(s) => Expr::Bin(BinOp::Add, Box::new(s), Box::new(t)),
        });
    }
    out
}

/// 多項式（$x$ の次数, $y$ の次数）→ 係数
type Terms = BTreeMap<(u8, u8), Rat>;

/// 有理数の係数の多項式（途中の次数は 8 まで）。そうでなければ None
fn poly(e: &Expr) -> Option<Terms> {
    let single = |k: (u8, u8), c: Rat| Terms::from([(k, c)]);
    let clean = |mut t: Terms| {
        t.retain(|_, c| !c.is_zero());
        t
    };
    let times = |a: &Terms, b: &Terms| {
        let mut out = Terms::new();
        for (&(i, j), p) in a {
            for (&(k, l), q) in b {
                if i + k + j + l > 8 {
                    return None;
                }
                *out.entry((i + k, j + l)).or_insert(Rat::ZERO) += p * q;
            }
        }
        Some(clean(out))
    };
    let value = |t: &Terms| match t.len() {
        0 => Some(Rat::ZERO),
        1 => t.get(&(0, 0)).cloned(),
        _ => None,
    };
    Some(match e {
        Expr::Num(v) => clean(single((0, 0), num::rat_of_literal(*v)?)),
        Expr::Var(n) if n == "x" => single((1, 0), Rat::from(1)),
        Expr::Var(n) if n == "y" => single((0, 1), Rat::from(1)),
        Expr::Neg(a) => poly(a)?.into_iter().map(|(k, c)| (k, -c)).collect_tree(),
        Expr::Bin(op @ (BinOp::Add | BinOp::Sub), a, b) => {
            let mut out = poly(a)?;
            for (k, c) in poly(b)? {
                *out.entry(k).or_insert(Rat::ZERO) += if *op == BinOp::Add { c } else { -c };
            }
            clean(out)
        }
        Expr::Bin(BinOp::Mul, a, b) => times(&poly(a)?, &poly(b)?)?,
        Expr::Bin(BinOp::Div, a, b) => {
            let d = value(&poly(b)?).filter(|d| !d.is_zero())?;
            poly(a)?.into_iter().map(|(k, c)| (k, c / d.clone())).collect_tree()
        }
        Expr::Bin(BinOp::Pow, a, b) => {
            let n = i64::try_from(&num::as_int(&value(&poly(b)?)?)?).ok().filter(|n| n.abs() <= 64)?;
            let base = poly(a)?;
            match value(&base) {
                Some(v) if n >= 0 || !v.is_zero() => {
                    let p = (0..n.abs()).fold(Rat::from(1), |acc, _| acc * v.clone());
                    clean(single((0, 0), if n < 0 { Rat::from(1) / p } else { p }))
                }
                _ if (0..=8).contains(&n) => {
                    let mut out = single((0, 0), Rat::from(1));
                    for _ in 0..n {
                        out = times(&out, &base)?;
                    }
                    out
                }
                _ => return None,
            }
        }
        _ => return None,
    })
}

/// 有理数の定数の式の値
fn constant(e: &Expr) -> Option<Rat> {
    let t = poly(e)?;
    if t.is_empty() { Some(Rat::ZERO) } else { (t.len() == 1).then(|| t.get(&(0, 0)).cloned())? }
}

/// 2 次以下なら $x^2, xy, y^2, x, y, 1$ の係数
fn quadratic(t: &Terms) -> Option<[Rat; 6]> {
    if t.keys().any(|(i, j)| i + j > 2) {
        return None;
    }
    Some([(2, 0), (1, 1), (0, 2), (1, 0), (0, 1), (0, 0)].map(|k| t.get(&k).cloned().unwrap_or(Rat::ZERO)))
}

/// 平面のどの点でも値があると、式の形だけで分かるか（多項式と、その |u|・max・min の一次の組み合わせ）
fn total(e: &Expr) -> bool {
    poly(e).is_some()
        || match e {
            Expr::Call(Func::Abs | Func::Max | Func::Min, v) => v.iter().all(total),
            Expr::Neg(a) => total(a),
            Expr::Bin(BinOp::Add | BinOp::Sub | BinOp::Mul, a, b) => total(a) && total(b),
            _ => false,
        }
}

/// 値のある所ではいつも 0 以上と、式の形だけで分かるか
fn nonneg(e: &Expr) -> bool {
    if let Some(c) = constant(e) {
        return num::sign(&c) >= 0;
    }
    match e {
        Expr::Const(Constant::Pi | Constant::E) => true,
        Expr::Call(Func::Abs | Func::Sqrt | Func::Exp | Func::Cosh, _) => true,
        Expr::Call(Func::Max, v) => v.iter().any(nonneg),
        Expr::Call(Func::Min, v) => v.iter().all(nonneg),
        Expr::Bin(BinOp::Add | BinOp::Div, a, b) => nonneg(a) && nonneg(b),
        Expr::Bin(BinOp::Mul, a, b) => a == b || (nonneg(a) && nonneg(b)),
        Expr::Bin(BinOp::Pow, a, b) => nonneg(a) || constant(b).and_then(|c| num::as_int(&c)).is_some_and(|n| (n % Int::from(2)) == Int::ZERO),
        _ => false,
    }
}

// ---------------------------------------------------------------------------
// 2 次以下の式（整数でちょうど）
// ---------------------------------------------------------------------------

/// $4^n g(kH/2^n, lH/2^n)$ を（正の定数倍で）整数にした係数: $k^2, kl, l^2$ と、$2^n$ の付く $k, l$、$4^n$ の付く 1
struct Poly {
    c: [i128; 6],
}

impl Poly {
    /// 整数が大きすぎれば None
    fn new(c: &[Rat; 6], root: &Rat) -> Option<Poly> {
        let square = root * root;
        let scaled = [&c[0] * &square, &c[1] * &square, &c[2] * &square, &c[3] * root, &c[4] * root, c[5].clone()];
        let den = scaled.iter().fold(Int::from(1), |m, r| num::lcm(&m, &Int::from(r.denominator().clone())));
        let mut out = [0i128; 6];
        for (o, r) in out.iter_mut().zip(&scaled) {
            *o = i128::try_from(&num::as_int(&(r * Rat::from(den.clone())))?).ok().filter(|v| v.unsigned_abs() < 1 << 100)?;
        }
        Some(Poly { c: out })
    }

    fn value(&self, n: u32, k: i128, l: i128) -> Option<i128> {
        let [a, b, c, d, e, f] = self.c;
        let m = 1i128.checked_shl(n).filter(|_| n < 60)?;
        let quad = a.checked_mul(k * k)?.checked_add(b.checked_mul(k * l)?)?.checked_add(c.checked_mul(l * l)?)?;
        let line = d.checked_mul(k)?.checked_add(e.checked_mul(l)?)?.checked_mul(m)?;
        quad.checked_add(line)?.checked_add(f.checked_mul(m.checked_mul(m)?)?)
    }

    /// $a k + b l + c 2^n$ の、マスの上での最小と最大
    fn slope(a: i128, b: i128, c: i128, cell: &Cell) -> Option<(i128, i128)> {
        let at = a.checked_mul(cell.k as i128)?.checked_add(b.checked_mul(cell.l as i128)?)?.checked_add(c.checked_mul(1i128 << cell.n)?)?;
        Some((at.checked_add(a.min(0))?.checked_add(b.min(0))?, at.checked_add(a.max(0))?.checked_add(b.max(0))?))
    }

    /// マスの上で縦・横とも単調なら、角の値でちょうど決める。単調でなければ None
    fn truth(&self, op: Op, cell: &Cell) -> Option<Truth> {
        if cell.n >= 60 {
            return None;
        }
        let [a, b, c, d, e, _] = self.c;
        let double = |v: i128| v.checked_mul(2);
        let up = |(lo, hi): (i128, i128)| if lo >= 0 { Some(true) } else if hi <= 0 { Some(false) } else { None };
        let x = up(Poly::slope(double(a)?, b, d, cell)?)?;
        let y = up(Poly::slope(b, double(c)?, e, cell)?)?;
        let (k, l) = (cell.k as i128, cell.l as i128);
        let lo = self.value(cell.n, if x { k } else { k + 1 }, if y { l } else { l + 1 })?;
        let hi = self.value(cell.n, if x { k + 1 } else { k }, if y { l + 1 } else { l })?;
        Some(match op {
            // 定数でない多項式が 0 になる所は面積 0 なので、マスの内側では端の値を取らない
            Op::Le | Op::Lt if hi <= 0 => Truth::All,
            Op::Le | Op::Lt if lo >= 0 => Truth::Nowhere,
            Op::Le | Op::Lt => Truth::Unknown,
            Op::Eq | Op::Ne => {
                let line = [a, b, c] == [0; 3];
                // 左と下の縁を含むマスが、一次式の端の値を取るか（傾き 0 の向きはどちらの端も同じ）
                let at_lo = !line || (d >= 0 && e >= 0);
                let at_hi = !line || (d <= 0 && e <= 0);
                let meets = (lo < 0 || (lo == 0 && at_lo)) && (hi > 0 || (hi == 0 && at_hi));
                match (meets, op) {
                    (true, _) => Truth::Unknown,
                    (false, Op::Eq) => Truth::Nowhere,
                    _ => Truth::All,
                }
            }
        })
    }
}

// ---------------------------------------------------------------------------
// 区間演算
// ---------------------------------------------------------------------------

/// 三角関数の引数の大きさの上限（これより大きいと、周期の数え方の丸めが、区間演算の広げ幅を超えうる）
const TRIG_LIMIT: f64 = 1e8;

/// 区間演算で範囲を求める式
struct Ranged {
    g: Program,
    /// x, y の偏微分（記号で求められたものだけ）
    slopes: [Option<Program>; 2],
    /// 0 以上と確かめる式（√ の中身。区間演算は、丸めの分だけ負になった端を 0 とみなすため）
    positive: Vec<Program>,
    /// 大きすぎないと確かめる式（三角関数の引数）
    small: Vec<Program>,
    /// 式の中の数（丸めた数でなく、その両隣の区間にして渡す。定数の畳み込みで丸めが重ならないように）
    constants: Vec<Interval>,
}

#[derive(Default)]
struct Tamer {
    constants: Vec<Interval>,
    positive: Vec<Expr>,
    small: Vec<Expr>,
}

impl Tamer {
    fn number(&mut self, v: f64, exact: bool) -> Expr {
        self.constants.push(if exact { Interval::point(v) } else { Interval::new(v.next_down(), v.next_up()) });
        Expr::Var(format!("cellc{}", self.constants.len() - 1))
    }

    /// 区間演算が外側に広い範囲を返すと分かっている形だけの式に直す（ほかの関数があれば None）
    fn tame(&mut self, e: &Expr) -> Option<Expr> {
        Some(match e {
            Expr::Num(v) if v.is_finite() => self.number(*v, v.fract() == 0.0 && v.abs() < 9e15),
            Expr::Const(Constant::Pi) => self.number(std::f64::consts::PI, false),
            Expr::Const(Constant::E) => self.number(std::f64::consts::E, false),
            Expr::Var(n) if n == "x" || n == "y" => e.clone(),
            Expr::Neg(a) => Expr::Neg(Box::new(self.tame(a)?)),
            Expr::Bin(BinOp::Pow, a, b) => {
                let base = self.tame(a)?;
                if b.uses_var("x") || b.uses_var("y") {
                    return Some(Expr::Bin(BinOp::Pow, Box::new(base), Box::new(self.tame(b)?)));
                }
                // 決まった指数は数のまま（整数乗・実数乗の場合分けのため）
                let n = constant(b)?.to_f64().value();
                let whole = n.fract() == 0.0;
                if n.abs() > if whole { 64.0 } else { 16.0 } {
                    return None;
                }
                let base = if !whole && nonneg(a) { Expr::Call(Func::Abs, vec![base]) } else { base };
                Expr::Bin(BinOp::Pow, Box::new(base), Box::new(Expr::Num(n)))
            }
            Expr::Bin(op, a, b) => Expr::Bin(*op, Box::new(self.tame(a)?), Box::new(self.tame(b)?)),
            Expr::Call(Func::Surd, v) => {
                let n = constant(v.get(1)?)?.to_f64().value();
                if !(n > 0.0 && n % 2.0 == 1.0) {
                    return None;
                }
                Expr::Call(Func::Surd, vec![self.tame(&v[0])?, Expr::Num(n)])
            }
            Expr::Call(f, v) => {
                use Func::*;
                let args = v.iter().map(|a| self.tame(a)).collect::<Option<Vec<_>>>()?;
                match f {
                    Sin | Cos | Tan | Sec | Csc | Cot => self.small.push(args.first()?.clone()),
                    Sqrt if nonneg(v.first()?) => return Some(Expr::Call(Sqrt, vec![Expr::Call(Abs, args)])),
                    Sqrt => self.positive.push(args.first()?.clone()),
                    Asin | Acos | Atan | Sinh | Cosh | Tanh | Asinh | Acosh | Atanh | Exp | Ln | Log10 | Abs | Sinc | Floor | Ceil | Round | Sign | Mod | Min | Max => {}
                    _ => return None,
                }
                Expr::Call(*f, args)
            }
            _ => return None,
        })
    }
}

impl Ranged {
    fn new(g: &Expr) -> Option<Ranged> {
        let mut t = Tamer::default();
        let e = t.tame(g)?;
        let names: Vec<String> = (0..t.constants.len()).map(|k| format!("cellc{k}")).collect();
        let vars: Vec<&str> = ["x", "y"].into_iter().chain(names.iter().map(String::as_str)).collect();
        let compile = |e: &Expr| Program::compile_with(e, &vars, &Params::default()).ok().filter(Program::supports_interval);
        let list = |v: &[Expr]| v.iter().map(&compile).collect::<Option<Vec<_>>>();
        let slopes = ["x", "y"].map(|v| diff(&e, v).ok().and_then(|d| compile(&d)));
        Some(Ranged { g: compile(&e)?, slopes, positive: list(&t.positive)?, small: list(&t.small)?, constants: t.constants })
    }

    /// 関係 op の成り立ち方。x・y の範囲は外側に丸めたもの
    fn truth(&self, op: Op, x: Interval, y: Interval) -> Truth {
        let boxes = |x: Interval, y: Interval| -> Vec<Interval> { [x, y].into_iter().chain(self.constants.iter().copied()).collect() };
        let all = boxes(x, y);
        let limited = |p: &Program| {
            let r = p.eval_interval_dec(&all);
            r.is_empty() || (r.lo >= -TRIG_LIMIT && r.hi <= TRIG_LIMIT)
        };
        if !self.small.iter().all(limited) {
            return Truth::Unknown;
        }
        let r = self.g.eval_interval_dec(&all);
        // どこにも値が無い
        if r.is_empty() {
            return Truth::Nowhere;
        }
        let defined = r.dec >= Dec::Def && self.positive.iter().all(|p| p.eval_interval_dec(&all).lo >= 0.0);
        let first = decide(op, r.lo, r.hi, defined);
        if first != Truth::Unknown || !defined || r.dec < Dec::Com {
            return first;
        }
        // 平均値の定理で狭める: 偏微分の範囲 [p, q] で、g の最小は、p ≥ 0 なら左の端。p が少し負なら、その分だけ引く
        let (mut low, mut high) = ([x, y], [x, y]);
        let (mut under, mut over) = (0.0f64, 0.0f64);
        let mut any = false;
        for (axis, slope) in self.slopes.iter().enumerate() {
            let Some(d) = slope.as_ref().map(|p| p.eval_interval_dec(&all)).filter(|d| d.dec == Dec::Com && d.bounded() && !d.is_empty()) else { continue };
            let side = [x, y][axis];
            let width = (side.hi - side.lo).next_up();
            let (down, up) = ((-d.lo).max(0.0), d.hi.max(0.0));
            any = true;
            let (from, to) = (Interval::point(side.lo), Interval::point(side.hi));
            (low[axis], high[axis]) = if down <= up { (from, to) } else { (to, from) };
            let loss = (down.min(up) * width).next_up();
            under = (under + loss).next_up();
            over = (over + loss).next_up();
        }
        if !any {
            return first;
        }
        let (a, b) = (self.g.eval_interval_dec(&boxes(low[0], low[1])), self.g.eval_interval_dec(&boxes(high[0], high[1])));
        if a.is_empty() || b.is_empty() {
            return first;
        }
        decide(op, r.lo.max((a.lo - under).next_down()), r.hi.min((b.hi + over).next_up()), defined)
    }
}

/// g の範囲 [lo, hi]（値のある点の）から決める。`defined` は、マスの全部で値があるか
fn decide(op: Op, lo: f64, hi: f64, defined: bool) -> Truth {
    let (yes, no) = match op {
        Op::Le => (hi <= 0.0, lo > 0.0),
        Op::Lt => (hi < 0.0, lo >= 0.0),
        Op::Eq => (false, lo > 0.0 || hi < 0.0),
        Op::Ne => (lo > 0.0 || hi < 0.0, false),
    };
    if no {
        Truth::Nowhere
    } else if yes && defined {
        Truth::All
    } else {
        Truth::Unknown
    }
}

// ---------------------------------------------------------------------------
// マスの判定
// ---------------------------------------------------------------------------

/// 標本で決めるときの、マスの 1 辺の点の数
const SAMPLES: usize = 5;

impl Judge {
    /// 根のマスの 1 辺を `root` にして、判定できる形にする
    pub fn new(c: Condition, root: &Rat) -> Judge {
        let mut guessed = c.guessed;
        let atoms: Vec<Atom> = c
            .atoms
            .into_iter()
            .map(|a| match a.kind {
                RawKind::Interval(_, r) => Atom::Interval(a.op, r),
                RawKind::Sample(p) => Atom::Sample(a.op, p),
                RawKind::Poly(c, g) => match (Poly::new(&c, root), Ranged::new(&g)) {
                    (Some(p), _) => Atom::Poly(a.op, p),
                    // 係数の桁が多すぎて整数にできない: 区間演算
                    (None, Some(r)) => Atom::Interval(a.op, Box::new(r)),
                    (None, None) => {
                        guessed = true;
                        Atom::Sample(a.op, Box::new(Program::compile_with(&g, &["x", "y"], &Params::default()).expect("多項式")))
                    }
                },
            })
            .collect();
        let seen = vec![(0, Truth::Unknown); atoms.len()];
        Judge { atoms, guessed, root: root.to_f64().value(), seen, stamp: 0 }
    }

    /// マスの上で決まった枝を落とした木。`fine` でない間（h より大きいマス）は、標本では決めない
    pub fn settle(&mut self, node: &Node, cell: &Cell, fine: bool) -> Node {
        self.stamp += 1;
        self.walk(node, cell, fine)
    }

    fn walk(&mut self, node: &Node, cell: &Cell, fine: bool) -> Node {
        match node {
            Node::Yes | Node::No => node.clone(),
            Node::Atom(k) => {
                let t = match self.seen[*k] {
                    (s, t) if s == self.stamp => t,
                    _ => {
                        let t = self.truth(*k, cell, fine);
                        self.seen[*k] = (self.stamp, t);
                        t
                    }
                };
                match t {
                    Truth::All => Node::Yes,
                    Truth::Nowhere => Node::No,
                    Truth::Unknown => node.clone(),
                }
            }
            Node::And(v) | Node::Or(v) => {
                let all = matches!(node, Node::And(_));
                let mut out = Vec::with_capacity(v.len());
                let mut changed = false;
                for n in v.iter() {
                    let m = self.walk(n, cell, fine);
                    match (&m, all) {
                        (Node::No, true) => return Node::No,
                        (Node::Yes, false) => return Node::Yes,
                        _ => {}
                    }
                    changed |= !same(n, &m);
                    out.push(m);
                }
                if changed { join(out, all) } else { node.clone() }
            }
        }
    }

    /// マスの範囲（外側に丸める）
    fn span(&self, k: i64, n: u32) -> Interval {
        let at = |k: i64| k as f64 * self.root * 0.5f64.powi(n as i32);
        let pad = |v: f64| v.abs() * 1e-15;
        let (a, b) = (at(k), at(k + 1));
        Interval::new(a - pad(a), b + pad(b))
    }

    fn truth(&self, k: usize, cell: &Cell, fine: bool) -> Truth {
        match &self.atoms[k] {
            Atom::Poly(op, p) => p.truth(*op, cell).unwrap_or_else(|| p.rough(*op, cell)),
            Atom::Interval(op, r) => r.truth(*op, self.span(cell.k, cell.n), self.span(cell.l, cell.n)),
            Atom::Sample(op, p) => if fine { self.sampled(*op, p, cell) } else { Truth::Unknown },
        }
    }

    fn sampled(&self, op: Op, p: &Program, cell: &Cell) -> Truth {
        let size = self.root * 0.5f64.powi(cell.n as i32);
        let at = |k: i64, i: usize| (k as f64 + (i as f64 + 0.5) / SAMPLES as f64) * size;
        let grid = || (0..SAMPLES * SAMPLES).map(|m| (m % SAMPLES, m / SAMPLES));
        let xs: Vec<f64> = grid().map(|(i, _)| at(cell.k, i)).collect();
        let ys: Vec<f64> = grid().map(|(_, j)| at(cell.l, j)).collect();
        let mut out = vec![num_complex::Complex64::new(0.0, 0.0); xs.len()];
        p.eval_batch(&[&xs, &ys], &mut out);
        let v: Vec<f64> = out.into_iter().map(crate::eval::as_real).collect();
        let holds = |g: f64| match op {
            Op::Le => g <= 0.0,
            Op::Lt => g < 0.0,
            Op::Ne => g.is_finite() && g != 0.0,
            Op::Eq => g == 0.0,
        };
        let count = v.iter().filter(|&&g| holds(g)).count();
        // 等式は、符号が変わればマスの中を通る
        let crosses = v.iter().any(|&g| g <= 0.0) && v.iter().any(|&g| g >= 0.0);
        match op {
            Op::Eq if crosses => Truth::Unknown,
            Op::Ne if crosses => Truth::Unknown,
            _ if count == 0 => Truth::Nowhere,
            _ if count == v.len() && op != Op::Eq => Truth::All,
            _ => Truth::Unknown,
        }
    }
}

fn same(a: &Node, b: &Node) -> bool {
    match (a, b) {
        (Node::And(p), Node::And(q)) | (Node::Or(p), Node::Or(q)) => Rc::ptr_eq(p, q),
        (Node::Atom(p), Node::Atom(q)) => p == q,
        (Node::Yes, Node::Yes) | (Node::No, Node::No) => true,
        _ => false,
    }
}

impl Poly {
    /// 単調でないマス（頂点・軸をまたぐ）: マスの中心のまわりに開いて、ちょうどの整数で外側から挟む。
    /// 中心 $(k + \frac12, l + \frac12)$ からのずれ $s, t \in [-\frac12, \frac12]$ で、$g = g_0 + p s + q t + a s^2 + b s t + c t^2$
    fn rough(&self, op: Op, cell: &Cell) -> Truth {
        let go = || -> Option<(i128, i128)> {
            let [a, b, c, d, e, _] = self.c;
            // 4 g(中心) は、深さ n + 1 のマスの角 (2k + 1, 2l + 1) の値
            let center = self.value(cell.n + 1, 2 * cell.k as i128 + 1, 2 * cell.l as i128 + 1)?;
            let at = Cell { n: cell.n + 1, k: 2 * cell.k + 1, l: 2 * cell.l + 1 };
            // 4 p s（|s| ≤ 1/2）の大きさは 2|p|。p = 2 a k' + b l' + d 2^n で、k' = (2k + 1)/2
            let line = |a: i128, b: i128, c: i128| {
                let v = a.checked_mul(at.k as i128)?.checked_add(b.checked_mul(at.l as i128)?)?.checked_add(c.checked_mul(1i128 << at.n)?)?;
                Some(v.abs())
            };
            let first = line(a.checked_mul(2)?, b, d)?.checked_add(line(b, c.checked_mul(2)?, e)?)?;
            // 4 a s² は a > 0 なら [0, a]、4 b s t は [−|b|, |b|]
            let lo = a.min(0).checked_add(c.min(0))?.checked_sub(b.abs())?;
            let hi = a.max(0).checked_add(c.max(0))?.checked_add(b.abs())?;
            Some((center.checked_sub(first)?.checked_add(lo)?, center.checked_add(first)?.checked_add(hi)?))
        };
        match go() {
            Some((lo, hi)) => {
                let s = |v: i128| v.signum() as f64;
                decide(op, s(lo), s(hi), true)
            }
            None => Truth::Unknown,
        }
    }
}

// ---------------------------------------------------------------------------
// 図形が有界か（無限に広い範囲の判定）
// ---------------------------------------------------------------------------

/// 範囲（端は ±∞ でもよい）
type Span = (f64, f64);
const EVERYWHERE: Span = (f64::NEG_INFINITY, f64::INFINITY);

impl Condition {
    /// 図形の全部が $[-R, R]^2$（`line` なら $[-R, R]$）に入ると確かめられた、2 の累乗の R。確かめられなければ None
    pub fn reach(&self, line: bool) -> Option<f64> {
        let ys: &[Span] = if line { &[(0.0, 0.0)] } else { &[EVERYWHERE] };
        (-4..=40).map(|e| 2f64.powi(e)).find(|&r| {
            let side = |x: Span, y: Span| self.outside(x, y, 0);
            ys.iter().all(|&y| side((r, f64::INFINITY), y) && side((f64::NEG_INFINITY, -r), y))
                && (line || (side((-r, r), (r, f64::INFINITY)) && side((-r, r), (f64::NEG_INFINITY, -r))))
        })
    }

    /// 範囲に図形の点が無いと確かめる（分からなければ、割って 14 段まで）
    fn outside(&self, x: Span, y: Span, depth: u32) -> bool {
        if self.absent(&self.node, x, y) {
            return true;
        }
        if depth >= 14 {
            return false;
        }
        let halves = |s: Span| -> Option<[Span; 2]> {
            let mid = match s {
                (a, b) if a == b => return None,
                EVERYWHERE => 0.0,
                (a, f64::INFINITY) => if a > 0.0 { 2.0 * a } else { a + 1.0 },
                (f64::NEG_INFINITY, b) => if b < 0.0 { 2.0 * b } else { b - 1.0 },
                (a, b) => 0.5 * (a + b),
            };
            Some([(s.0, mid), (mid, s.1)])
        };
        let endless = |s: Span| s == EVERYWHERE;
        let by_y = endless(y) || (!endless(x) && depth % 2 == 1);
        match (halves(x), halves(y)) {
            (_, Some(v)) if by_y => v.into_iter().all(|y| self.outside(x, y, depth + 1)),
            (Some(v), _) => v.into_iter().all(|x| self.outside(x, y, depth + 1)),
            (None, Some(v)) => v.into_iter().all(|y| self.outside(x, y, depth + 1)),
            (None, None) => false,
        }
    }

    fn absent(&self, node: &Node, x: Span, y: Span) -> bool {
        match node {
            Node::Yes => false,
            Node::No => true,
            Node::And(v) => v.iter().any(|n| self.absent(n, x, y)),
            Node::Or(v) => v.iter().all(|n| self.absent(n, x, y)),
            Node::Atom(k) => {
                let a = &self.atoms[*k];
                let (lo, hi) = match &a.kind {
                    RawKind::Sample(_) => return false,
                    RawKind::Interval(e, _) => wide(e, x, y),
                    RawKind::Poly(c, _) => {
                        let p = [0, 1, 2, 3, 4, 5].map(|i| c[i].to_f64().value());
                        (quad_floor(p, x, y), -quad_floor(p.map(|v| -v), x, y))
                    }
                };
                match a.op {
                    Op::Le | Op::Lt => lo > 0.0,
                    Op::Eq => lo > 0.0 || hi < 0.0,
                    Op::Ne => false,
                }
            }
        }
    }
}

/// 0・∞ を 0 とみなす積（端が ∞ の範囲は、有限の数の集まりなので）
fn times(a: f64, b: f64) -> f64 {
    if a == 0.0 || b == 0.0 { 0.0 } else { a * b }
}

/// $a x^2 + b xy + c y^2 + d x + e y + f$ の、範囲の上での下からの見積もり（丸めの分だけ小さく）
fn quad_floor(p: [f64; 6], x: Span, y: Span) -> f64 {
    let [mut a, b, mut c, d, e, f] = p;
    let mut size = f.abs();
    let mut cross = 0.0;
    if b != 0.0 {
        // |b x y| ≤ |b| (t x² + y²/t) / 2
        let t = (a / c).sqrt();
        let (p, q) = (a - 0.5 * b.abs() * t, c - 0.5 * b.abs() / t);
        if a > 0.0 && c > 0.0 && p > 1e-9 * a && q > 1e-9 * c {
            (a, c) = (p * (1.0 - 1e-6), q * (1.0 - 1e-6));
        } else {
            cross = [times(x.0, y.0), times(x.0, y.1), times(x.1, y.0), times(x.1, y.1)].map(|v| b * v).into_iter().fold(f64::INFINITY, f64::min);
            size += cross.abs();
        }
    }
    let mut one = |a: f64, d: f64, s: Span| {
        let at = |v: f64| {
            let (q, l) = (times(a, v * v), times(d, v));
            (q + l, q.abs() + l.abs())
        };
        let (v, m) = if a > 0.0 {
            at((-0.5 * d / a).max(s.0).min(s.1))
        } else {
            let (p, q) = (at(s.0), at(s.1));
            if p.0 < q.0 || p.0.is_nan() { p } else { q }
        };
        size += m;
        v
    };
    let v = one(a, d, x) + one(c, e, y) + cross + f;
    let v = v - 1e-9 * size;
    if v.is_nan() { f64::NEG_INFINITY } else { v }
}

/// 端が ±∞ の範囲での、式の値の範囲（値のある点の。分からなければ全体）。丸めの分だけ外側へ広げる
fn wide(e: &Expr, x: Span, y: Span) -> Span {
    // あふれて ∞ になった下の端は、f64 の最大の数までしか言えない
    let out = |lo: f64, hi: f64| -> Span {
        if lo.is_nan() || hi.is_nan() {
            return EVERYWHERE;
        }
        let pad = |v: f64| if v.is_finite() { 1e-12 * v.abs() + 1e-300 } else { 0.0 };
        ((lo - pad(lo)).min(f64::MAX), (hi + pad(hi)).max(f64::MIN))
    };
    let product = |a: Span, b: Span| {
        let v = [times(a.0, b.0), times(a.0, b.1), times(a.1, b.0), times(a.1, b.1)];
        out(v.into_iter().fold(f64::INFINITY, f64::min), v.into_iter().fold(f64::NEG_INFINITY, f64::max))
    };
    let magnitude = |a: Span| -> Span {
        if a.0 <= 0.0 && a.1 >= 0.0 { (0.0, a.1.max(-a.0)) } else { (a.0.abs().min(a.1.abs()), a.0.abs().max(a.1.abs())) }
    };
    let go = |e: &Expr| wide(e, x, y);
    match e {
        Expr::Num(v) => out(*v, *v),
        Expr::Const(Constant::Pi) => out(std::f64::consts::PI, std::f64::consts::PI),
        Expr::Const(Constant::E) => out(std::f64::consts::E, std::f64::consts::E),
        Expr::Var(n) if n == "x" => x,
        Expr::Var(n) if n == "y" => y,
        Expr::Neg(a) => {
            let a = go(a);
            (-a.1, -a.0)
        }
        Expr::Bin(BinOp::Add, a, b) => {
            let (a, b) = (go(a), go(b));
            out(a.0 + b.0, a.1 + b.1)
        }
        Expr::Bin(BinOp::Sub, a, b) => {
            let (a, b) = (go(a), go(b));
            out(a.0 - b.1, a.1 - b.0)
        }
        Expr::Bin(BinOp::Mul, a, b) if a == b => {
            let m = magnitude(go(a));
            out(m.0 * m.0, m.1 * m.1)
        }
        Expr::Bin(BinOp::Mul, a, b) => product(go(a), go(b)),
        Expr::Bin(BinOp::Div, a, b) => {
            let (a, b) = (go(a), go(b));
            if b.0 > 0.0 || b.1 < 0.0 { product(a, out(1.0 / b.1, 1.0 / b.0)) } else { EVERYWHERE }
        }
        Expr::Bin(BinOp::Pow, a, b) => match constant(b).map(|n| n.to_f64().value()) {
            Some(0.0) => (1.0, 1.0),
            Some(n) if n > 0.0 && n <= 64.0 => {
                let a = go(a);
                if n % 2.0 == 1.0 {
                    out(a.0.powf(n), a.1.powf(n))
                } else if n.fract() == 0.0 {
                    let m = magnitude(a);
                    out(m.0.powf(n), m.1.powf(n))
                } else {
                    // 値があるのは底が 0 以上の所だけ
                    out(a.0.max(0.0).powf(n), a.1.max(0.0).powf(n))
                }
            }
            Some(_) => EVERYWHERE,
            // 決まった正の底の累乗 a^b = e^(b ln a)
            None => {
                let (a, b) = (go(a), go(b));
                if a.0 > 0.0 && a.1.is_finite() {
                    let p = product(b, out(a.0.ln(), a.1.ln()));
                    out(p.0.exp(), p.1.exp())
                } else {
                    EVERYWHERE
                }
            }
        },
        Expr::Call(Func::Abs, v) => magnitude(go(&v[0])),
        Expr::Call(Func::Sqrt, v) => {
            let a = go(&v[0]);
            out(a.0.max(0.0).sqrt(), a.1.max(0.0).sqrt())
        }
        Expr::Call(Func::Exp, v) => {
            let a = go(&v[0]);
            out(a.0.exp(), a.1.exp())
        }
        Expr::Call(Func::Sin | Func::Cos | Func::Tanh | Func::Sinc, _) => (-1.0, 1.0),
        Expr::Call(Func::Max, v) => v.iter().map(go).reduce(|a, b| (a.0.max(b.0), a.1.max(b.1))).unwrap_or(EVERYWHERE),
        Expr::Call(Func::Min, v) => v.iter().map(go).reduce(|a, b| (a.0.min(b.0), a.1.min(b.1))).unwrap_or(EVERYWHERE),
        _ => EVERYWHERE,
    }
}
