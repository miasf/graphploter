//! 条件に行の文字（座標・関数の引数）が残る下限・上限 $\sup\{t\mid t^2\le x\}$ を、**残った文字の場合分けの式**にする（文書 33 の TI9）。
//! 等分した点で探さないので、動く範囲を書かなくてもよく、値はそのまま $\sqrt x$ になる。
//!
//! 1. 文字だけの部分（$\ln x$・$\sin x$・$\pi$）は 1 つの新しい文字に、$e^t\le h$・$t^3\le h$ は $t\le\ln h$・$t\le\sqrt[3]h$ に直して、多項式の条件にする
//! 2. 上限は $t\to-t$ で下限にする。下限は、各式の根 $e$ のうち「$e$ かそのすぐ右が条件に合い、$e$ より小さい元が無い」もの。
//!    この 2 つを文字だけの正確な条件に直す（[`super::algebra::least`]）
//! 3. 整数の範囲は、根のすぐ右の整数（$\lceil e\rceil$・$\lfloor e\rfloor+1$）が候補。条件に合う中でいちばん小さいもの

use std::cell::RefCell;
use std::collections::HashMap;

use super::algebra::{self, and, Cond, Root, Sign};
use super::build::{Builder, Kind};
use super::eval;
use super::regions::{shorter, side};
use crate::eval::Params;
use crate::exact::mpoly::MPoly;
use crate::exact::num::{self, Int, Rat};
use crate::functions::Func;
use crate::parser::{BinOp, Chain, Constant, Expr, Formula, Rel, SetE};

const WORK: i64 = 150_000;
/// 条件に残ってよい文字の数（新しく作った文字も）
const LETTERS: usize = 6;
/// 場合分けの、条件の数の上限
const ATOMS: usize = 60;
/// 整数の候補が 1 つも無い印
const NONE: f64 = 1e300;

/// 求めた上限・下限
#[derive(Clone)]
pub(crate) struct Bound {
    /// 値の式
    pub value: Expr,
    /// 「√x（0 ≤ x）」の文。長いときは None
    pub text: Option<String>,
    /// 有界でない所・集合が空の所の条件の文（どこにも無ければ None）
    pub endless: Option<String>,
    pub empty: Option<String>,
    /// 最大・最小で、端が集合に入らない所
    pub open: Option<String>,
}

/// 値の出る所が 1 つも無い
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Nowhere {
    Endless,
    Empty,
    /// 端が集合に入らない（最大・最小）
    Open,
}

type Answer = Option<Result<Bound, Nowhere>>;

thread_local! {
    /// 前に求めた答え（スライダーを動かしても、同じ条件なら計算し直さない）
    static DONE: RefCell<HashMap<String, Answer>> = RefCell::default();
}

/// `sup`（`up`）・`inf` `{point ∣ cond}`。`bound` は動く文字、`attained` なら max・min。式の計算だけで決まらなければ None
pub(crate) fn exact(point: &Expr, cond: &Formula, bound: Vec<String>, up: bool, attained: bool, params: &Params) -> Answer {
    let mut own = Vec::new();
    point.collect_vars(&mut own);
    if !own.iter().any(|v| bound.contains(v)) {
        return None;
    }
    let (cond, whole) = whole(point, cond);
    let mut seen = Letters { bound: &bound, params, made: Vec::new() };
    let cond = seen.formula(&cond)?;
    let point = seen.expr(point)?;
    let made = seen.made;
    let target = "\u{2191}".to_string();
    // 動く文字が 1 つでないときは、$s=E$ となる元があること
    let f = if let Expr::Var(v) = &point {
        cond.rewrite_exprs(&|e| Some(e.substitute(&|n| (n == v).then(|| Expr::Var(target.clone())))))
    } else {
        let same = Formula::Chain(Chain { exprs: vec![Expr::Var(target.clone()), point.clone()], rels: vec![Rel::Eq], pos: vec![0, 0] });
        bound.iter().fold(Formula::And(vec![cond, same]), |f, v| Formula::Quant { exists: true, var: v.clone(), range: None, body: Box::new(f) })
    };
    let mut free = Vec::new();
    f.collect_vars(&mut free);
    free.retain(|v| *v != target);
    free.sort();
    free.dedup();
    let (sliders, letters): (Vec<String>, Vec<String>) = free.into_iter().partition(|v| params.contains_key(v));
    let known = |v: &String| crate::equation::coord_index(v).is_some() || v.starts_with('#') || made.iter().any(|m| m.0 == *v);
    if !letters.iter().all(known) || letters.len() > LETTERS {
        return None;
    }
    let job = Job { f, target, up, attained, whole, made };
    // スライダーも文字のまま解ければ、動かしても同じ式。だめなら今の値で
    if !sliders.is_empty() && letters.len() + sliders.len() <= LETTERS {
        let all: Vec<String> = sliders.iter().chain(&letters).cloned().collect();
        if let Some(b) = job.solved(params, &all) {
            return Some(b);
        }
    }
    let out = job.solved(params, &letters)?;
    let values: Vec<Expr> = sliders.iter().map(|s| Expr::Var(s.clone())).collect();
    let _ = crate::expand::numbers(&values, params);
    Some(out)
}

/// 条件から「t ∈ ℤ」を外して、整数の範囲だったかを返す（ℕ は t ≥ 1 を残す）。
/// 「t ∈ ℚ」は、残りが連続な式の < だけなら、実数で考えて同じ（条件の合う所が開いているので、上限は同じで、最大は無い）
fn whole(point: &Expr, cond: &Formula) -> (Formula, bool) {
    let Expr::Var(t) = point else { return (cond.clone(), false) };
    let mut parts = Vec::new();
    crate::relation::conjuncts(cond, &mut parts);
    fn continuous(e: &Expr) -> bool {
        match e {
            Expr::Num(_) | Expr::Const(_) | Expr::Var(_) => true,
            Expr::Neg(a) => continuous(a),
            Expr::Bin(BinOp::Add | BinOp::Sub | BinOp::Mul, a, b) => continuous(a) && continuous(b),
            Expr::Bin(BinOp::Pow, a, n) => (continuous(a) && matches!(**n, Expr::Num(n) if n > 0.0 && n.fract() == 0.0)) || (positive(a).is_some() && continuous(n)),
            Expr::Call(Func::Abs | Func::Exp | Func::Sin | Func::Cos, v) => v.iter().all(continuous),
            _ => false,
        }
    }
    let open = parts.iter().all(|p| match p {
        Formula::Chain(c) => c.rels.iter().all(|r| matches!(r, Rel::Lt | Rel::Gt)) && c.exprs.iter().all(continuous),
        Formula::In(Expr::Var(v), SetE::Numbers('ℚ')) => v == t,
        _ => false,
    });
    let (mut found, mut integers) = (false, false);
    for p in &mut parts {
        let Formula::In(Expr::Var(v), SetE::Numbers(c)) = &*p else { continue };
        if v != t || !matches!(c, 'ℤ' | 'ℕ') {
            if v == t && *c == 'ℚ' && open {
                *p = Formula::True;
                found = true;
            }
            continue;
        }
        integers = true;
        found = true;
        let from = Formula::Chain(Chain { exprs: vec![Expr::Num(1.0), Expr::Var(t.clone())], rels: vec![Rel::Le], pos: vec![0, 0] });
        *p = if *c == 'ℕ' { from } else { Formula::True };
    }
    if found { (Formula::And(parts), integers) } else { (cond.clone(), false) }
}

/// 多項式でない部分を文字に替える
struct Letters<'a> {
    bound: &'a [String],
    params: &'a Params,
    made: Vec<(String, Expr)>,
}

impl Letters<'_> {
    fn moves(&self, e: &Expr) -> bool {
        let mut v = Vec::new();
        e.collect_vars(&mut v);
        v.iter().any(|v| self.bound.contains(v))
    }

    fn letter(&mut self, e: Expr) -> Expr {
        if let Some((n, _)) = self.made.iter().find(|m| m.1 == e) {
            return Expr::Var(n.clone());
        }
        let n = format!("\u{2191}{}", self.made.len());
        self.made.push((n.clone(), e));
        Expr::Var(n)
    }

    /// 定義を開き、動く文字の無い、多項式でない部分を文字にした式
    fn expr(&mut self, e: &Expr) -> Option<Expr> {
        // 動く文字の名前のスライダーがあっても、文字のまま
        let mut params = self.params.clone();
        self.bound.iter().for_each(|b| {
            params.remove(b);
        });
        Some(match e {
            Expr::Tuple(v) => Expr::Tuple(v.iter().map(|e| self.expr(e)).collect::<Option<_>>()?),
            e => {
                let (e, rounded) = crate::expand::expand_exactly(e, &params);
                self.swap(&e.ok().filter(|_| !rounded)?)
            }
        })
    }

    fn swap(&mut self, e: &Expr) -> Expr {
        if !self.moves(e) {
            return if rational(e) { e.clone() } else { self.fixed(e) };
        }
        match e {
            Expr::Neg(a) => Expr::Neg(Box::new(self.swap(a))),
            Expr::Bin(BinOp::Pow, a, b) if positive(a).is_some() => Expr::Bin(BinOp::Pow, a.clone(), Box::new(self.swap(b))),
            Expr::Bin(op, a, b) => Expr::Bin(*op, Box::new(self.swap(a)), Box::new(self.swap(b))),
            Expr::Call(f, v) => Expr::Call(*f, v.iter().map(|e| self.swap(e)).collect()),
            Expr::Tuple(v) => Expr::Tuple(v.iter().map(|e| self.swap(e)).collect()),
            _ => e.clone(),
        }
    }

    /// 動く文字の無い式: 和・積の中の、多項式でない所だけを文字に
    fn fixed(&mut self, e: &Expr) -> Expr {
        if rational(e) {
            return e.clone();
        }
        match e {
            Expr::Neg(a) => Expr::Neg(Box::new(self.fixed(a))),
            Expr::Bin(op @ (BinOp::Add | BinOp::Sub | BinOp::Mul), a, b) => Expr::Bin(*op, Box::new(self.fixed(a)), Box::new(self.fixed(b))),
            _ => self.letter(e.clone()),
        }
    }

    fn formula(&mut self, f: &Formula) -> Option<Formula> {
        let mut all = |v: &[Formula]| v.iter().map(|g| self.formula(g)).collect::<Option<Vec<_>>>();
        Some(match f {
            Formula::And(v) => Formula::And(all(v)?),
            Formula::Or(v) => Formula::Or(all(v)?),
            Formula::Not(a) => Formula::Not(Box::new(self.formula(a)?)),
            Formula::Chain(c) => {
                let v: Vec<Expr> = c.exprs.iter().map(|e| self.expr(e)).collect::<Option<_>>()?;
                Formula::And(c.rels.iter().enumerate().map(|(k, r)| self.freed(&v[k], *r, &v[k + 1])).collect())
            }
            Formula::Ne(a, b) => Formula::Not(Box::new(Formula::Chain(Chain { exprs: vec![self.expr(a)?, self.expr(b)?], rels: vec![Rel::Eq], pos: vec![0, 0] }))),
            Formula::In(p, SetE::Interval { lo, hi, lo_open, hi_open }) => {
                let p = self.expr(p)?;
                let mut out = Vec::new();
                for (end, open, low) in [(lo, *lo_open, true), (hi, *hi_open, false)] {
                    if end.infinity_sign().is_some() {
                        continue;
                    }
                    let e = self.expr(end)?;
                    let (a, b) = if low { (e, p.clone()) } else { (p.clone(), e) };
                    out.push(self.freed(&a, if open { Rel::Lt } else { Rel::Le }, &b));
                }
                Formula::And(out)
            }
            Formula::True | Formula::False | Formula::In(..) => f.clone(),
            Formula::Quant { exists, var, range, body } if !self.bound.contains(var) => {
                // 量化の変数も動く文字
                let bound: Vec<String> = self.bound.iter().cloned().chain([var.clone()]).collect();
                let mut inner = Letters { bound: &bound, params: self.params, made: std::mem::take(&mut self.made) };
                let body = inner.formula(body);
                self.made = inner.made;
                Formula::Quant { exists: *exists, var: var.clone(), range: range.clone(), body: Box::new(body?) }
            }
            _ => return None,
        })
    }

    /// $e^u\le h$ を $h>0\land u\le\ln h$ に、のように、動く文字の側の関数を外した条件
    fn freed(&mut self, a: &Expr, r: Rel, b: &Expr) -> Formula {
        let chain = |a: &Expr, r: Rel, b: &Expr| Formula::Chain(Chain { exprs: vec![a.clone(), b.clone()], rels: vec![r], pos: vec![0, 0] });
        let turned = |r: Rel| match r {
            Rel::Lt => Rel::Gt,
            Rel::Le => Rel::Ge,
            Rel::Gt => Rel::Lt,
            Rel::Ge => Rel::Le,
            r => r,
        };
        let (u, r, h) = match (self.moves(a), self.moves(b)) {
            (true, false) => (a, r, b),
            (false, true) => (b, turned(r), a),
            _ => return chain(a, r, b),
        };
        let less = matches!(r, Rel::Lt | Rel::Le);
        let zero = Expr::Num(0.0);
        let bin = |op, a: &Expr, b: &Expr| Expr::Bin(op, Box::new(a.clone()), Box::new(b.clone()));
        // h の中の文字は、元の式に戻してから新しい文字にする
        let made = self.made.clone();
        let whole = |h: &Expr| h.substitute(&|n| made.iter().find(|m| m.0 == n).map(|m| m.1.clone()));
        match u {
            Expr::Neg(v) => self.freed(v, turned(r), &Expr::Neg(Box::new(h.clone()))),
            Expr::Bin(BinOp::Add, v, c) if !self.moves(c) => self.freed(v, r, &bin(BinOp::Sub, h, c)),
            Expr::Bin(BinOp::Add, c, v) if !self.moves(c) => self.freed(v, r, &bin(BinOp::Sub, h, c)),
            Expr::Bin(BinOp::Sub, v, c) if !self.moves(c) => self.freed(v, r, &bin(BinOp::Add, h, c)),
            Expr::Bin(BinOp::Sub, c, v) if !self.moves(c) => self.freed(v, turned(r), &bin(BinOp::Sub, c, h)),
            Expr::Bin(BinOp::Mul, c, v) if matches!(**c, Expr::Num(k) if k != 0.0) && self.moves(v) && !polynomial(v) => {
                let Expr::Num(k) = **c else { unreachable!() };
                self.freed(v, if k > 0.0 { r } else { turned(r) }, &bin(BinOp::Div, h, c))
            }
            // e^u・2^u
            Expr::Bin(BinOp::Pow, base, v) if positive(base).is_some_and(|b| b != 1.0) && self.moves(v) => {
                let e = matches!(**base, Expr::Const(Constant::E));
                let ln = |e: Expr| Expr::Call(Func::Ln, vec![e]);
                let w = if e { ln(whole(h)) } else { bin(BinOp::Div, &ln(whole(h)), &ln((**base).clone())) };
                self.opened(v, if positive(base).is_some_and(|b| b < 1.0) { turned(r) } else { r }, h, w, less)
            }
            Expr::Call(Func::Exp, v) => {
                let w = Expr::Call(Func::Ln, vec![whole(h)]);
                self.opened(&v[0], r, h, w, less)
            }
            Expr::Call(Func::Ln, v) => {
                let w = self.letter(Expr::Bin(BinOp::Pow, Box::new(Expr::Const(Constant::E)), Box::new(whole(h))));
                Formula::And(vec![chain(&zero, Rel::Lt, &v[0]), self.freed(&v[0].clone(), r, &w)])
            }
            // 3 次以上の累乗
            Expr::Bin(BinOp::Pow, v, n) if matches!(**n, Expr::Num(k) if k >= 3.0 && k.fract() == 0.0 && k < 100.0) => {
                let Expr::Num(k) = **n else { unreachable!() };
                let w = Expr::Call(Func::Surd, vec![whole(h), Expr::Num(k)]);
                if k % 2.0 == 1.0 {
                    let w = self.letter(w);
                    return self.freed(v, r, &w);
                }
                let w = self.letter(w);
                let minus = Expr::Neg(Box::new(w.clone()));
                let (up, down) = (self.freed(v, r, &w), self.freed(v, turned(r), &minus));
                let sign = chain(&zero, Rel::Le, h);
                if less || r == Rel::Eq {
                    Formula::And(vec![sign, chain(&zero, Rel::Le, &w), if less { Formula::And(vec![up, down]) } else { Formula::Or(vec![up, down]) }])
                } else {
                    Formula::Or(vec![Formula::Not(Box::new(sign.clone())), Formula::And(vec![sign, chain(&zero, Rel::Le, &w), Formula::Or(vec![up, down])])])
                }
            }
            _ => chain(u, r, h),
        }
    }

    /// 値が正の増える関数を外す: $h>0$ なら $u\ \square\ w$、$h\le0$ なら小さい側は無く、大きい側は全部
    fn opened(&mut self, u: &Expr, r: Rel, h: &Expr, w: Expr, less: bool) -> Formula {
        let sign = Formula::Chain(Chain { exprs: vec![Expr::Num(0.0), h.clone()], rels: vec![Rel::Lt], pos: vec![0, 0] });
        let w = self.letter(w);
        let inside = Formula::And(vec![sign.clone(), self.freed(u, r, &w)]);
        if less || r == Rel::Eq { inside } else { Formula::Or(vec![Formula::Not(Box::new(sign)), inside]) }
    }
}

/// 四則と自然数乗だけの式か（文字を含んでよい）
fn polynomial(e: &Expr) -> bool {
    match e {
        Expr::Num(v) => v.is_finite(),
        Expr::Var(_) => true,
        Expr::Neg(a) => polynomial(a),
        Expr::Bin(BinOp::Add | BinOp::Sub | BinOp::Mul, a, b) => polynomial(a) && polynomial(b),
        Expr::Bin(BinOp::Pow, a, n) => matches!(**n, Expr::Num(n) if (0.0..=12.0).contains(&n) && n.fract() == 0.0) && polynomial(a),
        _ => false,
    }
}

/// 多項式か、その 0 でない数での割り算
fn rational(e: &Expr) -> bool {
    match e {
        Expr::Neg(a) => rational(a),
        Expr::Bin(BinOp::Add | BinOp::Sub | BinOp::Mul, a, b) => rational(a) && rational(b),
        Expr::Bin(BinOp::Div, a, b) => rational(a) && matches!(**b, Expr::Num(v) if v != 0.0 && v.is_finite()),
        e => polynomial(e),
    }
}

/// 正の数の底
fn positive(e: &Expr) -> Option<f64> {
    match e {
        Expr::Const(Constant::E) => Some(std::f64::consts::E),
        Expr::Num(v) if *v > 0.0 && v.is_finite() => Some(*v),
        _ => None,
    }
}

struct Job {
    f: Formula,
    target: String,
    up: bool,
    attained: bool,
    /// 整数の範囲
    whole: bool,
    made: Vec<(String, Expr)>,
}

impl Job {
    fn solved(&self, params: &Params, letters: &[String]) -> Answer {
        let n = letters.len();
        let names: Vec<String> = letters.iter().cloned().chain([self.target.clone()]).collect();
        let mut b = Builder::with_free(params, &names);
        let tree = algebra::within(WORK, || Ok(b.formula(&self.f))).ok()?.ok()?;
        let constants = b.constants();
        let key = format!("{}{}{}{names:?}{:?}{tree:?}{constants:?}", self.up, self.attained, self.whole, self.made);
        if let Some(hit) = DONE.with(|d| d.borrow().get(&key).cloned()) {
            return hit;
        }
        let side = |strong: bool| {
            algebra::within(WORK, || {
                let mut kinds = (0..names.len()).map(|k| (k, Kind::Real)).collect();
                eval::reduce(&tree, strong, &mut kinds).and_then(|c| eval::close(c, &constants, strong)).map(|c| super::simplify::tidy(&c))
            })
            .ok()
        };
        let out = (|| {
            let phi = side(true)?;
            let other = side(false)?;
            let same = phi == other || {
                let gap = and(vec![other, phi.not()]);
                algebra::within(WORK, || eval::some(&(0..names.len()).collect::<Vec<_>>(), gap)).ok()? == Cond::False
            };
            if !same {
                return None;
            }
            // 上限は、向きを逆にした下限
            let phi = if self.up { phi.flipped(n) } else { phi };
            // |x|・√x・eˣ・偶数乗根を文字にしたものは、値があれば 0 以上（eˣ は正）
            let sign = |e: &Expr| match e {
                Expr::Call(Func::Exp, _) => Some(Sign::Lt),
                Expr::Bin(BinOp::Pow, a, _) if positive(a).is_some() => Some(Sign::Lt),
                Expr::Call(Func::Abs | Func::Sqrt, _) => Some(Sign::Le),
                Expr::Call(Func::Surd, v) if matches!(v[1], Expr::Num(n) if n % 2.0 == 0.0) => Some(Sign::Le),
                _ => None,
            };
            let known = letters.iter().enumerate().filter_map(|(k, l)| Some((k, sign(&self.made.iter().find(|m| m.0 == *l)?.1)?)));
            let given = and(known.map(|(k, s)| algebra::atom(MPoly::var(super::build::N, k).neg(), s)).collect());
            if self.whole { self.integers(&phi, letters, &given) } else { self.reals(&phi, letters, &given) }
        })();
        if crate::effort::over() {
            return out;
        }
        DONE.with(|d| {
            let mut d = d.borrow_mut();
            if d.len() > 256 {
                d.clear();
            }
            d.insert(key, out.clone());
        });
        out
    }

    /// 文字の中身を戻す
    fn back(&self, e: Expr) -> Expr {
        e.substitute(&|n| self.made.iter().find(|m| m.0 == n).map(|m| m.1.clone()))
    }

    fn reals(&self, phi: &Cond, letters: &[String], given: &Cond) -> Answer {
        let n = letters.len();
        let least = algebra::within(WORK, || algebra::least(phi, n, n + 1, self.attained)).ok()?;
        let vars: Vec<usize> = (0..n).collect();
        let implies = |a: &Cond, b: &Cond| {
            a == b || algebra::within(WORK, || eval::some(&vars, and(vec![given.clone(), a.clone(), b.not()]))).is_ok_and(|c| c == Cond::False)
        };
        let mut cases: Vec<(Cond, Root)> = Vec::new();
        for (c, r) in least.cases {
            let c = shortest(c, n, given);
            // どちらも成り立つ所では、同じ下限
            if c != Cond::False && !cases.iter().any(|k| implies(&c, &k.0)) {
                cases.retain(|k| !implies(&k.0, &c));
                cases.push((c, r));
            }
        }
        let (endless, empty) = (shortest(least.endless, n, given), shortest(least.empty, n, given));
        if cases.is_empty() {
            return Some(Err(if endless == Cond::True {
                Nowhere::Endless
            } else if empty == Cond::True {
                Nowhere::Empty
            } else if self.attained {
                Nowhere::Open
            } else {
                return None;
            }));
        }
        let mut args = Vec::new();
        let mut text = Vec::new();
        for (c, r) in &cases {
            let v = value(r, letters, self.up)?;
            text.push(show(&self.back(v.clone()), 0).and_then(|v| Some(format!("{v}{}", self.condition(c, letters)?.map_or(String::new(), |c| format!("（{c}）"))))));
            pieces(c, letters, &v, &mut args)?;
        }
        let value = match &cases[..] {
            [(Cond::True, r)] => value(r, letters, self.up)?,
            _ => Expr::Call(Func::Piece, args),
        };
        let text = text.into_iter().collect::<Option<Vec<_>>>().map(|v| v.join("、")).filter(|t| t.chars().count() <= 90);
        let part = |c: &Cond| (*c != Cond::False).then(|| self.condition(c, letters).flatten().unwrap_or_else(|| "一部の所".into()));
        // 最大・最小: 端があっても、集合に入らない所
        let open = if self.attained {
            let known = algebra::or(cases.iter().map(|c| c.0.clone()).chain([endless.clone(), empty.clone()]).collect());
            shortest(known.not(), n, given)
        } else {
            Cond::False
        };
        Some(Ok(Bound { value: self.back(value), text, endless: part(&endless), empty: part(&empty), open: part(&open) }))
    }

    /// 条件の文（いつも成り立つなら Some(None)、書けなければ None）
    fn condition(&self, c: &Cond, letters: &[String]) -> Option<Option<String>> {
        let text = |e: Expr| show(&self.back(e), 0);
        fn go(c: &Cond, letters: &[String], text: &dyn Fn(Expr) -> Option<String>, inner: bool) -> Option<String> {
            let join = |v: &[Cond], with: &str| Some(v.iter().map(|g| go(g, letters, text, true)).collect::<Option<Vec<_>>>()?.join(with));
            Some(match c {
                Cond::And(v) => join(v, " かつ ")?,
                Cond::Or(v) => {
                    let s = join(v, " または ")?;
                    if inner { format!("（{s}）") } else { s }
                }
                Cond::Atom(p, s) => {
                    let zero = |e: &Expr| matches!(e, Expr::Num(v) if *v == 0.0);
                    let constant: Rat = p.t.iter().find(|(e, _)| e.iter().all(|k| *k == 0)).map_or(Rat::ZERO, |t| t.1.clone());
                    let mut rest = p.clone();
                    rest.t.retain(|e, _| e.iter().any(|k| *k > 0));
                    // 文字の項が 1 つなら、数を右辺へ（x ≥ −1）。ほかは正の項どうしを両辺に
                    let one = if rest.t.len() == 1 { rest.t.values().next().cloned() } else { None };
                    let (a, b, turned) = match one {
                        Some(k) => (side(&rest.scale(&(Rat::ONE / k.clone())), letters, false), Expr::Num((-constant / k.clone()).to_f64().value()), num::sign(&k) < 0),
                        None => match (side(p, letters, false), side(p, letters, true)) {
                            (a, b) if zero(&a) => (b, a, true),
                            (a, b) => (a, b, false),
                        },
                    };
                    let sign = match (s, turned) {
                        (Sign::Lt, false) => "<",
                        (Sign::Lt, true) => ">",
                        (Sign::Le, false) => "≤",
                        (Sign::Le, true) => "≥",
                        (Sign::Eq, _) => "=",
                        (Sign::Ne, _) => "≠",
                    };
                    format!("{} {sign} {}", text(a)?, text(b)?)
                }
                _ => return None,
            })
        }
        if *c == Cond::True {
            return Some(None);
        }
        go(c, letters, &text, false).filter(|t| t.chars().count() <= 60).map(Some)
    }

    /// 整数の範囲
    fn integers(&self, phi: &Cond, letters: &[String], given: &Cond) -> Answer {
        let n = letters.len();
        let names: Vec<String> = letters.iter().cloned().chain([self.target.clone()]).collect();
        let (phi, endless, roots) = algebra::within(WORK, || algebra::ends(phi, n)).ok()?;
        let endless = shortest(endless, n, given);
        if endless == Cond::True {
            return Some(Err(Nowhere::Endless));
        }
        if roots.is_empty() {
            return None;
        }
        let none = || Expr::Num(NONE);
        let mut best: Option<Expr> = None;
        for (_, r) in &roots {
            // 根のすぐ右の整数。根そのものが整数で、端を含まないときは 1 つ先
            let e = value(r, letters, false)?;
            let floor = Expr::Bin(BinOp::Add, Box::new(Expr::Call(Func::Floor, vec![e.clone()])), Box::new(Expr::Num(1.0)));
            for k in [Expr::Call(Func::Ceil, vec![e]), floor] {
                let mut args = Vec::new();
                pieces(&phi, &names, &k, &mut args)?;
                let mut args: Vec<Expr> = args.iter().map(|e| e.substitute(&|n| (*n == self.target).then(|| k.clone()))).collect();
                args.extend([Expr::Num(0.0), Expr::Num(0.0), none()]);
                let v = Expr::Call(Func::Piece, args);
                best = Some(match best {
                    Some(b) => Expr::Call(Func::Min, vec![b, v]),
                    None => v,
                });
            }
        }
        let best = best?;
        let value = |v: Expr| if self.up { Expr::Neg(Box::new(v)) } else { v };
        let mut out = Expr::Call(Func::Guard, vec![value(best.clone()), Expr::Bin(BinOp::Sub, Box::new(Expr::Num(NONE / 10.0)), Box::new(best))]);
        if endless != Cond::False {
            let mut args = Vec::new();
            pieces(&endless.not(), letters, &out, &mut args)?;
            out = Expr::Call(Func::Piece, args);
        }
        let part = (endless != Cond::False).then(|| self.condition(&endless, letters).flatten().unwrap_or_else(|| "一部の所".into()));
        Some(Ok(Bound { value: self.back(out), text: None, endless: part, empty: None, open: None }))
    }
}

/// [`shorter`] を、変わらなくなるまで（1 か所が短くなると、前に落とせなかった所が落とせることがある）
fn shortest(mut c: Cond, n: usize, given: &Cond) -> Cond {
    for _ in 0..5 {
        let next = shorter(c.clone(), n, given);
        if next == c {
            break;
        }
        c = next;
    }
    c
}

/// 条件つきの値を、場合分け [`Func::Piece`] の引数に書き足す
fn pieces(c: &Cond, names: &[String], value: &Expr, out: &mut Vec<Expr>) -> Option<()> {
    fn cases(c: &Cond) -> Option<Vec<Vec<(MPoly, bool)>>> {
        let v = match c {
            Cond::True => vec![Vec::new()],
            Cond::False => Vec::new(),
            Cond::Atom(p, s) => match s {
                Sign::Lt => vec![vec![(p.neg(), true)]],
                Sign::Le => vec![vec![(p.neg(), false)]],
                Sign::Eq => vec![vec![(p.neg(), false), (p.clone(), false)]],
                Sign::Ne => vec![vec![(p.neg(), true)], vec![(p.clone(), true)]],
            },
            Cond::Or(v) => v.iter().map(cases).collect::<Option<Vec<_>>>()?.concat(),
            Cond::And(v) => {
                let mut all = vec![Vec::new()];
                for c in v {
                    let b = cases(c)?;
                    all = all.iter().flat_map(|a: &Vec<(MPoly, bool)>| b.iter().map(move |b| a.iter().chain(b).cloned().collect())).collect();
                    if all.len() > ATOMS {
                        return None;
                    }
                }
                all
            }
        };
        Some(v)
    }
    for case in cases(c)? {
        if case.len() > 50 || out.len() > 12 * ATOMS {
            return None;
        }
        out.push(Expr::Num(case.len() as f64));
        out.push(Expr::Num(case.iter().enumerate().map(|(k, m)| u64::from(m.1) << k).sum::<u64>() as f64));
        out.extend(case.iter().map(|m| sum(&m.0, names)));
        out.push(value.clone());
    }
    Some(())
}

/// 多項式の式（正の項 − 負の項）
fn sum(p: &MPoly, names: &[String]) -> Expr {
    let (plus, minus) = (side(p, names, false), side(p, names, true));
    match (&plus, &minus) {
        (_, Expr::Num(v)) if *v == 0.0 => plus,
        (Expr::Num(v), _) if *v == 0.0 => Expr::Neg(Box::new(minus)),
        _ => Expr::Bin(BinOp::Sub, Box::new(plus), Box::new(minus)),
    }
}

/// 根 $\frac{p+q\sqrt r}{s}$ の式（`minus` なら符号を変えたもの）
fn value(root: &Root, names: &[String], minus: bool) -> Option<Expr> {
    let turn = |p: &MPoly| if minus { p.neg() } else { p.clone() };
    let (mut p, mut q, mut r) = (turn(&root.p), turn(&root.q), root.r.clone());
    let bin = |op, a, b| Expr::Bin(op, Box::new(a), Box::new(b));
    // √r から 2 乗の数を出す
    if !q.is_zero() {
        let content = content(&r)?;
        // 分母を 2 乗に: √(a/b) = √(ab)/b
        let (a, b) = (Int::from(content.numerator().clone()), Int::from(content.denominator().clone()));
        let (mut square, mut rest) = (Int::ONE, &a * &b);
        for d in 2i64..200 {
            let d = Int::from(d);
            let dd = &d * &d;
            while &rest % &dd == Int::ZERO {
                rest = &rest / &dd;
                square = &square * &d;
            }
        }
        q = q.scale(&(Rat::from(square) / Rat::from(b)));
        r = r.scale(&(Rat::from(rest) / content));
    }
    let mut den = Expr::Num(1.0);
    if let Some(s) = root.s.as_constant() {
        let k = Rat::ONE / s;
        (p, q) = (p.scale(&k), q.scale(&k));
        let mut d = Int::ONE;
        for c in p.t.values().chain(q.t.values()) {
            d = num::lcm(&d, &Int::from(c.denominator().clone()));
        }
        den = Expr::Num(d.to_f64().value());
        (p, q) = (p.scale(&Rat::from(d.clone())), q.scale(&Rat::from(d)));
    } else {
        den = bin(BinOp::Mul, den, sum(&root.s, names));
        if let Expr::Bin(_, _, s) = den {
            den = *s;
        }
    }
    let mut top = sum(&p, names);
    if !q.is_zero() {
        // √(u²) = |u|
        let root = match square_root(&r) {
            Some(u) if u.as_constant().is_some() => sum(&u, names),
            Some(u) => Expr::Call(Func::Abs, vec![sum(&u, names)]),
            None => Expr::Call(Func::Sqrt, vec![sum(&r, names)]),
        };
        let negative = q.as_constant().is_some_and(|c| num::sign(&c) < 0);
        let size = if negative { q.neg() } else { q };
        let term = if size == MPoly::one(size.n) { root } else { bin(BinOp::Mul, sum(&size, names), root) };
        top = match (p.is_zero(), negative) {
            (true, false) => term,
            (true, true) if den == Expr::Num(1.0) => return Some(Expr::Neg(Box::new(term))),
            (true, true) => return Some(Expr::Neg(Box::new(bin(BinOp::Div, term, den)))),
            (false, false) => bin(BinOp::Add, top, term),
            (false, true) => bin(BinOp::Sub, top, term),
        };
    }
    Some(match top {
        top if den == Expr::Num(1.0) => top,
        // −x²/4
        Expr::Neg(t) => Expr::Neg(Box::new(bin(BinOp::Div, *t, den))),
        top => bin(BinOp::Div, top, den),
    })
}

/// 係数の最大公約数（正の有理数。割ると、互いに素な整数になる）
fn content(p: &MPoly) -> Option<Rat> {
    let whole = algebra::primitive(p.clone(), false);
    let (a, b) = (p.t.values().next()?, whole.t.values().next()?);
    Some(a.clone() / b.clone())
}

/// $r=u^2$ となる 1 項の $u$
fn square_root(r: &MPoly) -> Option<MPoly> {
    let (e, c) = r.t.iter().next().filter(|(e, c)| r.t.len() == 1 && **c == Rat::ONE && e.iter().all(|k| k % 2 == 0))?;
    let mut u = MPoly::zero(r.n);
    u.t.insert(e.iter().map(|k| k / 2).collect(), c.clone());
    Some(u)
}

/// 注に書く式の文（`level`: 0 = 和、1 = 積、2 = 累乗の底）。書けない形なら None
fn show(e: &Expr, level: u8) -> Option<String> {
    let wrap = |s: String, own: u8| if own < level { format!("({s})") } else { s };
    let name = |f: Func| match f {
        Func::Ln => Some("ln"),
        Func::Sin => Some("sin"),
        Func::Cos => Some("cos"),
        Func::Tan => Some("tan"),
        _ => None,
    };
    let small = |e: &Expr| match e {
        Expr::Num(v) if (0.0..=99.0).contains(v) && v.fract() == 0.0 => Some(format!("{v}").chars().map(|c| ['⁰', '¹', '²', '³', '⁴', '⁵', '⁶', '⁷', '⁸', '⁹'][c as usize - '0' as usize]).collect::<String>()),
        _ => None,
    };
    Some(match e {
        Expr::Num(v) if *v < 0.0 => wrap(format!("−{}", -v), 0),
        Expr::Num(v) => format!("{v}"),
        Expr::Const(Constant::Pi) => "π".into(),
        Expr::Const(Constant::E) => "e".into(),
        Expr::Var(v) if v.starts_with('#') => "引数".into(),
        Expr::Var(v) => crate::expand::screen_name(v),
        Expr::Neg(a) => wrap(format!("−{}", show(a, 1)?), 0),
        Expr::Bin(BinOp::Add, a, b) => wrap(format!("{} + {}", show(a, 0)?, show(b, 1)?), 0),
        Expr::Bin(BinOp::Sub, a, b) => wrap(format!("{} − {}", show(a, 0)?, show(b, 1)?), 0),
        Expr::Bin(BinOp::Mul, a, b) => {
            // 数・文字は続けて書く（2x）、数どうしは ·
            let (a, b) = if matches!(**b, Expr::Const(_)) { (b, a) } else { (a, b) };
            let (a, b) = (show(a, 1)?, show(b, 1)?);
            wrap(if b.starts_with(|c: char| c.is_ascii_digit()) { format!("{a}·{b}") } else { format!("{a}{b}") }, 1)
        }
        Expr::Bin(BinOp::Div, a, b) => wrap(format!("{}/{}", show(a, 2)?, show(b, 2)?), 1),
        Expr::Bin(BinOp::Pow, a, b) => match small(b) {
            Some(k) => format!("{}{k}", show(a, 3)?),
            None => format!("{}^{}", show(a, 3)?, show(b, 3)?),
        },
        Expr::Call(Func::Abs, v) => format!("|{}|", show(&v[0], 0)?),
        Expr::Call(Func::Sqrt, v) => format!("√{}", show(&v[0], 3)?),
        Expr::Call(Func::Surd, v) => format!("{}^(1/{})", show(&v[0], 3)?, show(&v[1], 0)?),
        Expr::Call(f, v) if v.len() == 1 => format!("{}({})", name(*f)?, show(&v[0], 0)?),
        _ => return None,
    })
}
