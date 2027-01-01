//! 番号の入った文 $\forall n\in\mathbb N\ P(n)$ の帰納法（文書 33 の TI16）: $P(n)$ が $\sum_{k=a}^{n}$・$\prod$・$n!$・漸化式の項 $a_n$ を含むとき、
//! 「初めの番号で成り立つ」と「$P(n)$ ならば $P(n+1)$」の 2 つの文に直す。
//!
//! - 積み上げる値は、番号 $n$ での値を 1 つの実数の文字に置く。$n+1$ での値は、その文字と次の項の式（$S+a_{n+1}$・$n!\,(n+1)$・漸化式の右辺）
//! - 文字はどの実数でもよいとして調べるので、真と出れば元の文も真。偽と出ても、元の文については何も言わない
//! - 前の $r$ 項を使う漸化式（フィボナッチ数列なら $r=2$）は、$P(n),\dots,P(n+r-1)$ から $P(n+r)$ を出す

use std::cell::{Cell, RefCell};

use crate::eval::Params;
use crate::expand::Def;
use crate::functions::Func;
use crate::parser::{BinOp, Chain, Expr, Formula, Rel, SetE};

/// 開く関数の定義の重なり
const NEST: usize = 8;
/// 前の項を使う数の上限
const ORDER: i64 = 4;
/// 初めの番号から先に、数を入れて確かめる個数（初項を別に決めた数列のため）
const FIRST: i64 = 4;
/// 途中の項を別に決めた数列で、初めから 1 つずつ確かめる番号の数の上限
const PINNED: i64 = 60;
/// ずらす番号の上限
const SHIFT: i64 = 12;

fn num(k: i64) -> Expr {
    Expr::Num(k as f64)
}

fn bin(op: BinOp, a: Expr, b: Expr) -> Expr {
    Expr::Bin(op, Box::new(a), Box::new(b))
}

fn chain(a: Expr, rel: Rel, b: Expr) -> Formula {
    Formula::Chain(Chain { exprs: vec![a, b], rels: vec![rel], pos: vec![0; 2] })
}

fn all(var: String, range: Option<Box<SetE>>, body: Formula) -> Formula {
    Formula::Quant { exists: false, var, range, body: Box::new(body) }
}

/// 右辺の引数に式を入れる。中の Σ・∫ の変数が、入れる式の文字とぶつかるなら、先に別の名前に替える。場合分けの条件のある式は None
fn put(body: &Expr, params: &[String], args: &[Expr]) -> Option<Expr> {
    let (clash, closed) = (Cell::new(false), Cell::new(false));
    body.rewrite(&|x| {
        if let Expr::Binder { var, body, .. } = x {
            clash.set(clash.get() || params.iter().zip(args).any(|(p, a)| a.uses_var(var) && body.uses_var(p)));
        }
        closed.set(closed.get() || matches!(x, Expr::Cond(_)));
        None
    });
    if closed.get() {
        return None;
    }
    let mut names = Vec::new();
    args.iter().for_each(|a| a.collect_vars(&mut names));
    let body = &if clash.get() { crate::bound::renamed(body, &names) } else { body.clone() };
    Some(body.substitute(&|v| params.iter().position(|p| p == v).map(|k| args[k].clone())))
}

/// 関数の右辺の `n` 階の導関数 $f'(x_n)$（ニュートン法の漸化式）。どこでも微分できる形（四則・べき・sin・cos・exp）だけ
fn slope(body: &Expr, var: &str, n: u8) -> Option<Expr> {
    fn smooth(e: &Expr) -> bool {
        match e {
            Expr::Num(_) | Expr::Var(_) | Expr::Const(_) => true,
            Expr::Neg(a) => smooth(a),
            Expr::Bin(_, a, b) => smooth(a) && smooth(b),
            Expr::Call(Func::Sin | Func::Cos | Func::Exp, v) => v.iter().all(smooth),
            _ => false,
        }
    }
    crate::diff::exactly(|| (0..n).try_fold(opened(body), |e, _| smooth(&e).then(|| crate::diff::diff(&e, var).ok())?))
}

/// 自作の関数の呼び出しと、番号の式で決まる数列の項を開く
pub(crate) fn opened(e: &Expr) -> Expr {
    let defs = crate::expand::current_defs();
    let mut now = e.clone();
    for _ in 0..NEST {
        let hit = Cell::new(false);
        let new = now.rewrite(&|x| {
            let out = match x {
                // 自分に戻る定義は、開いても残る
                Expr::Apply { name, .. } if defs.returns(name) => None,
                Expr::Apply { name, primes: 0, args } => match defs.get(name) {
                    Some(Def::Function { args: ps, body }) if ps.len() == args.len() && !args.iter().any(|a| matches!(a, Expr::Tuple(_))) => put(body, ps, args),
                    _ => None,
                },
                Expr::Apply { name, primes, args } if (1..=4).contains(primes) => match defs.get(name) {
                    Some(Def::Function { args: ps, body }) if ps.len() == 1 && args.len() == 1 && !matches!(args[0], Expr::Tuple(_)) => put(&slope(body, &ps[0], *primes)?, ps, args),
                    _ => None,
                },
                // 漸化式で決めた多項式の列 $T_3(x)$ は、展開した式に
                Expr::Op { op, args } if op == crate::parser::INDEXED && matches!(args.get(1), Some(Expr::Num(k)) if k.fract() == 0.0 && (0.0..=12.0).contains(k)) => {
                    let named = args.iter().skip(2).all(|a| matches!(a, Expr::Var(_)));
                    if !named {
                        return None;
                    }
                    crate::expand::isolated(|| crate::expand::expand(x, &crate::eval::Params::new())).ok().filter(|e| e != x)
                }
                Expr::Index { name, index } => {
                    let (var, body) = defs.seq(name)?.explicit()?;
                    put(body, &[var.to_string()], std::slice::from_ref(&**index))
                }
                _ => None,
            };
            hit.set(hit.get() || out.is_some());
            out
        });
        if !hit.get() {
            break;
        }
        now = new;
    }
    now
}

/// 文の中の、自作の関数の呼び出しと数列の項を開く
pub(super) fn unfolded(f: &Formula) -> Formula {
    f.rewrite_exprs(&|e| matches!(e, Expr::Apply { .. } | Expr::Index { .. }).then(|| opened(e)))
}

/// $cn+d$ の $c$ と $d$（整数）
pub(super) fn linear(e: &Expr, n: &str) -> Option<(i64, i64)> {
    Some(match e {
        Expr::Num(v) if v.fract() == 0.0 && v.abs() < 1e9 => (0, *v as i64),
        Expr::Var(v) if v == n => (1, 0),
        Expr::Neg(a) => linear(a, n).map(|(c, d)| (-c, -d))?,
        Expr::Bin(op, a, b) => {
            let ((a, b), (c, d)) = (linear(a, n)?, linear(b, n)?);
            match op {
                BinOp::Add => (a + c, b + d),
                BinOp::Sub => (a - c, b - d),
                BinOp::Mul if a == 0 => (b * c, b * d),
                BinOp::Mul if c == 0 => (a * d, b * d),
                _ => return None,
            }
        }
        _ => return None,
    })
}

/// $n+d$ の $d$
fn shift(e: &Expr, n: &str) -> Option<i64> {
    linear(e, n).filter(|(c, d)| *c == 1 && d.abs() <= SHIFT).map(|(_, d)| d)
}

/// 正の数（整数か分数）の値
fn positive(e: &Expr) -> Option<f64> {
    match e {
        Expr::Num(v) if *v > 0.0 && *v < 1e6 => Some(*v),
        Expr::Bin(BinOp::Div, a, b) => Some(positive(a)? / positive(b)?),
        _ => None,
    }
}

/// 積み上げる値
#[derive(Clone, PartialEq)]
enum Kind {
    /// Σ・Π（真が Σ）: 番号の文字・始まり・項
    Sum(bool, String, Expr, Expr),
    /// $(cn+r)!$ の c と r（0 ≤ r < c）
    Factorial(i64, i64),
    /// 正の数のべき $b^{cn}$: 底の値と c
    Power(Expr, i64),
    /// 漸化式の数列: 名前・前の項を使う数・左辺のずれ・番号の文字・右辺
    Terms(String, i64, i64, String, Expr),
}

struct Kept {
    kind: Kind,
    /// いちばん小さいずれ。文字は、この番号（漸化式なら、ここから r 個）の値
    low: i64,
}

struct Reader<'a> {
    n: &'a str,
    kept: RefCell<Vec<Kept>>,
    failed: Cell<bool>,
}

impl Reader<'_> {
    /// 節が積み上げる値なら、その種類と番号のずれ
    fn kind(&self, e: &Expr) -> Option<(Kind, i64)> {
        match e {
            Expr::Binder { op, var, args, body } if matches!(op.as_str(), "sum" | "prod") && args.len() == 2 && args[1].uses_var(self.n) => {
                let to = shift(&args[1], self.n).filter(|_| !args[0].uses_var(self.n) && !body.uses_var(self.n) && linear(&args[0], self.n).is_some());
                if to.is_none() {
                    self.failed.set(true);
                }
                Some((Kind::Sum(op == "sum", var.clone(), args[0].clone(), (**body).clone()), to?))
            }
            // 2^(n+1)。底は正の数
            Expr::Bin(BinOp::Pow, a, b) => {
                let (c, d) = linear(b, self.n).filter(|(c, d)| *c > 0 && *c <= 6 && d % c == 0 && (d / c).abs() <= SHIFT)?;
                positive(a).map(|_| (Kind::Power((**a).clone(), c), d / c))
            }
            // m! は Γ(m + 1)
            Expr::Call(Func::Gamma, a) if a.len() == 1 && a[0].uses_var(self.n) => {
                let to = linear(&a[0], self.n).filter(|(c, d)| (1..=4).contains(c) && d.abs() <= SHIFT).map(|(c, d)| (c, d - 1));
                if to.is_none() {
                    self.failed.set(true);
                }
                let (c, d) = to?;
                Some((Kind::Factorial(c, d.rem_euclid(c)), d.div_euclid(c)))
            }
            Expr::Index { name, index } if index.uses_var(self.n) => {
                let found = shift(index, self.n).and_then(|to| {
                    let defs = crate::expand::current_defs();
                    let (var, left, body) = defs.seq(name)?.single_step()?;
                    // 右辺が使う前の項の、最大のずれ
                    let (order, bad) = (Cell::new(0), Cell::new(false));
                    body.rewrite(&|x| {
                        if let Expr::Index { name: other, index } = x {
                            match shift(index, var).filter(|_| other == name) {
                                Some(k) if (1..=ORDER).contains(&(left - k)) => order.set(order.get().max(left - k)),
                                _ => bad.set(true),
                            }
                        }
                        None
                    });
                    (!bad.get() && order.get() > 0).then(|| (Kind::Terms(name.clone(), order.get(), left, var.to_string(), body.clone()), to))
                });
                if found.is_none() {
                    self.failed.set(true);
                }
                found
            }
            _ => None,
        }
    }

    /// 式の中の積み上げる値を集める
    fn collect(&self, e: &Expr) {
        e.rewrite(&|x| {
            // 中の束縛が同じ文字を使う式は、番号をずらせない
            if matches!(x, Expr::Binder { var, .. } if var == self.n) || matches!(x, Expr::Cond(_)) {
                self.failed.set(true);
            }
            if let Some((kind, to)) = self.kind(x) {
                let mut kept = self.kept.borrow_mut();
                match kept.iter_mut().find(|k| k.kind == kind) {
                    Some(k) => k.low = k.low.min(to),
                    None => kept.push(Kept { kind: kind.clone(), low: to }),
                }
                drop(kept);
                if let Kind::Terms(.., body) = &kind {
                    body.rewrite(&|x| {
                        if matches!(x, Expr::Binder { .. } | Expr::Cond(_)) {
                            self.failed.set(true);
                        }
                        None
                    });
                }
                // 項の中の数列 Σ a_k も
                if let Kind::Sum(_, k, _, body) = &kind {
                    self.collect(&body.substitute(&|v| (v == k).then(|| bin(BinOp::Add, Expr::Var(self.n.into()), num(to + 1)))));
                }
            }
            None
        });
    }

    /// 漸化式の右辺が使う積み上げる値も集める。右辺を使うのは番号 $n+\text{low}+r$ から先なので、その番号での式で見る
    fn collect_steps(&self) {
        let bodies: Vec<Expr> = self
            .kept
            .borrow()
            .iter()
            .filter_map(|k| {
                let Kind::Terms(_, order, left, var, body) = &k.kind else { return None };
                Some(body.substitute(&|v| (v == var).then(|| bin(BinOp::Add, Expr::Var(self.n.into()), num(k.low + order - left)))))
            })
            .collect();
        bodies.iter().for_each(|b| self.collect(b));
    }

    /// 文字の名前
    fn letter(k: usize, j: i64) -> String {
        format!("s′{k}′{j}")
    }

    /// 番号 $n+j$ での式を、$n$ での文字で書く
    fn at(&self, e: &Expr, j: i64, depth: usize) -> Expr {
        if depth > 40 {
            self.failed.set(true);
            return e.clone();
        }
        e.rewrite(&|x| {
            if let Expr::Var(v) = x {
                return (v == self.n && j != 0).then(|| bin(BinOp::Add, x.clone(), num(j)));
            }
            // x^(n+1) = x·x^n（底が正の数なら、下で積み上げる値に）
            if let (Expr::Bin(BinOp::Pow, a, b), None) = (x, self.kind(x)) {
                if let Some((c, d)) = linear(b, self.n).filter(|(c, _)| *c > 0 && !a.uses_var(self.n)) {
                    let d = d + c * j;
                    if d > 0 && d <= SHIFT || d < 0 && d >= -SHIFT && matches!(**a, Expr::Num(v) if v != 0.0) {
                        let count = if c == 1 { Expr::Var(self.n.into()) } else { bin(BinOp::Mul, num(c), Expr::Var(self.n.into())) };
                        return Some(bin(BinOp::Mul, bin(BinOp::Pow, (**a).clone(), count), bin(BinOp::Pow, (**a).clone(), num(d))));
                    }
                }
            }
            let (kind, to) = self.kind(x)?;
            let found = self.kept.borrow().iter().position(|k| k.kind == kind).map(|k| (k, self.kept.borrow()[k].low));
            let Some((k, low)) = found else {
                self.failed.set(true);
                return None;
            };
            Some(self.value(&kind, k, low, to + j, depth))
        })
    }

    /// 積み上げる値 `k` の、番号 $n+to$ での値
    fn value(&self, kind: &Kind, k: usize, low: i64, to: i64, depth: usize) -> Expr {
        let here = |d: i64| bin(BinOp::Add, Expr::Var(self.n.into()), num(d));
        // 文字の番号より前の値は、文字からは分からない
        if to < low {
            self.failed.set(true);
        }
        match kind {
            Kind::Sum(sum, var, _, body) => (low + 1..=to).fold(Expr::Var(Self::letter(k, 0)), |acc, d| {
                let term = self.at(&body.substitute(&|v| (v == var).then(|| here(d))), 0, depth + 1);
                bin(if *sum { BinOp::Add } else { BinOp::Mul }, acc, term)
            }),
            Kind::Power(base, c) => (low + 1..=to).fold(Expr::Var(Self::letter(k, 0)), |acc, _| bin(BinOp::Mul, acc, bin(BinOp::Pow, base.clone(), num(*c)))),
            // (c(n + d) + r)! = (c(n + d − 1) + r)! の後ろに、c 個の因子
            Kind::Factorial(1, _) => (low + 1..=to).fold(Expr::Var(Self::letter(k, 0)), |acc, d| bin(BinOp::Mul, acc, here(d))),
            Kind::Factorial(c, r) => (low + 1..=to).flat_map(|d| (1..=*c).map(move |i| c * (d - 1) + r + i)).fold(Expr::Var(Self::letter(k, 0)), |acc, m| {
                bin(BinOp::Mul, acc, bin(BinOp::Add, bin(BinOp::Mul, num(*c), Expr::Var(self.n.into())), num(m)))
            }),
            Kind::Terms(_, order, left, var, body) => {
                if to < low + order {
                    return Expr::Var(Self::letter(k, to - low));
                }
                // a_(v+left) = 右辺 の v = n + to − left
                self.at(&body.substitute(&|v| (v == var).then(|| here(to - left))), 0, depth + 1)
            }
        }
    }
}

/// 番号の初め
fn first(range: Option<&SetE>) -> Option<i64> {
    match range? {
        SetE::Numbers('ℕ') => Some(1),
        SetE::Inter(a, b) => match (&**a, &**b) {
            (SetE::Numbers('ℤ' | 'ℕ'), SetE::Interval { lo: Expr::Num(v), hi, lo_open: false, .. }) | (SetE::Interval { lo: Expr::Num(v), hi, lo_open: false, .. }, SetE::Numbers('ℤ' | 'ℕ'))
                if hi.infinity_sign() == Some(1) && v.fract() == 0.0 && v.abs() < 1e6 =>
            {
                Some(if matches!((&**a, &**b), (SetE::Numbers('ℕ'), _) | (_, SetE::Numbers('ℕ'))) { (*v as i64).max(1) } else { *v as i64 })
            }
            _ => None,
        },
        _ => None,
    }
}

/// 文の中の ∀n∈ℕ P(n) を、帰納法の 2 つの文に。真なら元の文も真。直せる所が無ければ None
pub(super) fn by_induction(f: &Formula, params: &Params) -> Option<Formula> {
    let by_induction = |f: &Formula| by_induction(f, params);
    match f {
        Formula::And(v) => {
            let new: Vec<Option<Formula>> = v.iter().map(by_induction).collect();
            new.iter().any(Option::is_some).then(|| Formula::And(new.into_iter().zip(v).map(|(n, f)| n.unwrap_or_else(|| f.clone())).collect()))
        }
        Formula::Implies(a, b) => Some(Formula::Implies(a.clone(), Box::new(by_induction(b)?))),
        Formula::Quant { exists: false, var, range, body } => {
            if let Some(from) = first(range.as_deref()) {
                // n ≥ 5 ⇒ … は、5 から始める
                let body = super::pulled::factorials(&super::pulled::pulled(body, var), var);
                let (from, body) = later(var, &body, from);
                if let Some(g) = steps(var, range, &body, from, params) {
                    return Some(g);
                }
            }
            // ∀n ∀x は ∀x ∀n と同じ
            if let Formula::Quant { exists: false, var: x, range: r, body: inner } = &**body {
                let mut used = Vec::new();
                if let Some(s) = r {
                    Formula::Set((**s).clone()).collect_vars(&mut used);
                }
                if first(range.as_deref()).is_some() && first(r.as_deref()).is_none() && x != var && !used.contains(var) {
                    return by_induction(&all(x.clone(), r.clone(), all(var.clone(), range.clone(), (**inner).clone())));
                }
            }
            Some(all(var.clone(), range.clone(), by_induction(body)?))
        }
        _ => None,
    }
}

/// 条件 $n\ge5$ を、初めの番号に
fn later(n: &str, body: &Formula, from: i64) -> (i64, Formula) {
    let Formula::Implies(a, b) = body else { return (from, body.clone()) };
    let bound = |f: &Formula| -> Option<i64> {
        let Formula::Chain(c) = f else { return None };
        let whole = |v: f64| (v.abs() < 1e6).then_some(v);
        let v = match (c.exprs.as_slice(), c.rels.as_slice()) {
            ([Expr::Var(v), Expr::Num(k)], [Rel::Ge]) | ([Expr::Num(k), Expr::Var(v)], [Rel::Le]) if v == n => whole(k.ceil())?,
            ([Expr::Var(v), Expr::Num(k)], [Rel::Gt]) | ([Expr::Num(k), Expr::Var(v)], [Rel::Lt]) if v == n => whole(k.floor() + 1.0)?,
            _ => return None,
        };
        Some(v as i64)
    };
    let all = if let Formula::And(v) = &**a { v.clone() } else { vec![(**a).clone()] };
    let start = all.iter().filter_map(bound).fold(from, i64::max);
    let mut rest: Vec<Formula> = all.into_iter().filter(|f| bound(f).is_none()).collect();
    let body = match rest.len() {
        0 => (**b).clone(),
        1 => Formula::Implies(Box::new(rest.remove(0)), b.clone()),
        _ => Formula::Implies(Box::new(Formula::And(rest)), b.clone()),
    };
    (start, body)
}

/// 値を別に決めてある項の、いちばん大きい番号
fn last_pinned(name: &str, params: &Params) -> Option<i64> {
    let one = |p: &String| p.strip_prefix(name)?.parse::<i64>().ok();
    let defs = crate::expand::current_defs();
    let starts = (0..=PINNED).rev().find(|k| defs.coordinate_start(name, *k).is_some());
    params.keys().filter_map(one).max().max(starts)
}

fn steps(n: &str, range: &Option<Box<SetE>>, body: &Formula, from: i64, params: &Params) -> Option<Formula> {
    // 中に量化のある文は、積み上げる値がその変数で変わりうるので扱わない
    if super::quantified(body) {
        return None;
    }
    let body = body.rewrite_exprs(&|e| Some(opened(e)));
    let reader = Reader { n, kept: RefCell::default(), failed: Cell::new(false) };
    body.rewrite_exprs(&|e| {
        reader.collect(e);
        Some(e.clone())
    });
    // 右辺の中の値を足すと、ほかの数列の右辺も要ることがある
    for _ in 0..4 {
        reader.collect_steps();
    }
    let count = reader.kept.borrow().len();
    if reader.failed.get() || count == 0 || count > 4 {
        return None;
    }
    let mut order = 1;
    // n で成り立てば n + r でも、と言えるのは、a_(n+low+r) が漸化式で決まる所から。それより前は 1 つずつ確かめる
    let mut late = from;
    let mut letters: Vec<String> = Vec::new();
    let mut given: Vec<Formula> = Vec::new();
    for (k, kept) in reader.kept.borrow().iter().enumerate() {
        match &kept.kind {
            // 項が 1 つも無い和は、次の番号で a_{n+1} が増えるとは限らない
            Kind::Sum(_, _, lo, _) if from + kept.low < linear(lo, n)?.1 - 1 => return None,
            Kind::Factorial(c, r) if c * (from + kept.low) + r < 0 => return None,
            Kind::Factorial(..) => given.push(chain(num(1), Rel::Le, Expr::Var(Reader::letter(k, 0)))),
            Kind::Power(base, c) => {
                // 底が 1 より大きければ、初めの番号の値より小さくならない
                let start = positive(base).map_or(0.0, |b| b.powi((c * (from + kept.low)) as i32));
                let least = if positive(base) >= Some(1.0) && (1.0..1e9).contains(&start) { start.floor() } else { 0.0 };
                given.push(chain(Expr::Num(least), if least > 0.0 { Rel::Le } else { Rel::Lt }, Expr::Var(Reader::letter(k, 0))));
            }
            Kind::Terms(name, r, ..) => {
                order = order.max(*r);
                if let Some(last) = last_pinned(name, params) {
                    late = late.max(last - kept.low - r + 1);
                }
                letters.extend((1..*r).map(|j| Reader::letter(k, j)));
            }
            Kind::Sum(..) => {}
        }
        letters.push(Reader::letter(k, 0));
    }
    if late - from > PINNED {
        return None;
    }
    let base = (0..order + FIRST.max(late - from)).map(|k| crate::logic::substitute(&body, &|v| (v == n).then(|| num(from + k))));
    let moved = |j: i64| body.rewrite_exprs(&|e| Some(reader.at(e, j, 0)));
    given.extend((0..order).map(moved));
    let step = Formula::Implies(Box::new(Formula::And(given)), Box::new(moved(order)));
    if reader.failed.get() {
        return None;
    }
    let step = letters.into_iter().rev().fold(step, |f, v| all(v, None, f));
    // 数で確かめた番号より先だけで、次の番号を言えばよい
    let after = SetE::Interval { lo: num(from + FIRST.max(late - from)), hi: Expr::Num(f64::INFINITY), lo_open: false, hi_open: true };
    let powers = reader.kept.borrow().iter().any(|k| matches!(k.kind, Kind::Power(..)));
    let range = if powers || from > first(range.as_deref()).unwrap_or(from) { Some(Box::new(SetE::Inter(Box::new(SetE::Numbers('ℤ')), Box::new(after)))) } else { range.clone() };
    Some(Formula::And(base.chain([all(n.to_string(), range, step)]).collect()))
}
