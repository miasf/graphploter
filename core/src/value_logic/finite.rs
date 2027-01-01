//! 有限の範囲の ∀・∃ の文を、全部の組で調べる（文書 32 の BA1）。
//!
//! 数は分数で計算するので、`max(0,0.6+0.6-1)=0.2` のような等式も誤差なしに比べる。分数にならない値（根号・sin）が出たら答えず、
//! 今までの判定（`judge`）に渡す。組が多いときは時間で区切り、続きは次の頼みで進める（`crate::timing`）

use std::collections::HashMap;
use std::rc::Rc;

use crate::equation::Plot;
use crate::eval::Params;
use crate::exact::num::{as_int, rat_of_literal, Rat};
use crate::parser::{BinOp, Expr, Formula, Rel, SetE};

/// 途中でやめた理由
#[derive(Debug, Clone, PartialEq)]
pub(crate) enum Stop {
    /// この方法では調べられない（分数にならない値・終わりの無い範囲など）
    Unknown,
    /// 0・1 でない数に ∧・∨ などを使った
    NotBits,
    /// 時間が来た
    Time,
}

type Point = Vec<Rat>;

/// 1 度に並べる整数の数の上限（これより多い範囲は、並べずに断る）
const MOST: usize = 2_000_000;
/// 量化の無い主張 $\lvert\{v\in\{0,1\}^{16}\mid\sum_jv_j=3\}\rvert=560$ で、直積の点を 1 つずつ並べる数の上限。これより多ければ、点を並べずに数える道
/// （`views/product_sets.rs`）が個数を出す
const FEW: usize = 4096;

/// 文の計算（名前の値の表と、展開した式の控え）
pub(crate) struct Truth<'a> {
    params: &'a Params,
    env: Vec<(String, Rat)>,
    /// 式の番地 → 展開した成分（調べる間、文は動かない）
    opened: HashMap<*const Expr, Rc<Vec<Expr>>>,
    /// 集合の番地 → 要素（名前の値によらない集合だけ）
    listed: HashMap<*const SetE, Rc<Vec<Point>>>,
    /// 名前の付いた集合の定義
    sets: HashMap<String, Rc<SetE>>,
    pub used: Vec<String>,
    /// 頭に続く同じ向きの量化の、いちばん内側で調べた組の数と、前の頼みで済ませた数
    leaves: u64,
    skip: u64,
    job: Option<crate::timing::Job>,
    /// 決め手になった組
    evidence: Vec<(String, Rat)>,
    /// 並べる直積の点の数の上限
    most: usize,
}

impl<'a> Truth<'a> {
    pub fn new(params: &'a Params) -> Truth<'a> {
        Truth { params, env: Vec::new(), opened: HashMap::new(), listed: HashMap::new(), sets: HashMap::new(), used: Vec::new(), leaves: 0, skip: 0, job: None, evidence: Vec::new(), most: MOST }
    }

    /// 名前に値を付けて調べる（座標の点など）
    pub fn at(&mut self, env: Vec<(String, Rat)>, f: &Formula) -> Result<bool, Stop> {
        self.env = env;
        self.truth(f, None)
    }

    /// 名前に値を付けたときの、数の式の値
    pub fn value_at(&mut self, env: &[(String, Rat)], e: &Expr) -> Option<Rat> {
        self.env = env.to_vec();
        self.single(e).ok()
    }

    /// `lead`: 頭に続く量化の向き（∃ なら真）
    fn truth(&mut self, f: &Formula, lead: Option<bool>) -> Result<bool, Stop> {
        Ok(match f {
            Formula::True => true,
            Formula::False => false,
            // 組どうしの等式 G(x,y)=(x,y)（成分ごと）
            Formula::Chain(c) if !c.rels.is_empty() && c.rels.iter().all(|r| *r == Rel::Eq) => {
                let mut left = self.point(&c.exprs[0])?;
                for e in &c.exprs[1..] {
                    let right = self.point(e)?;
                    if left.len() != right.len() {
                        return Err(Stop::Unknown);
                    }
                    if left != right {
                        return Ok(false);
                    }
                    left = right;
                }
                true
            }
            Formula::Chain(c) => {
                let mut left = self.single(&c.exprs[0])?;
                for (r, e) in c.rels.iter().zip(&c.exprs[1..]) {
                    let right = self.single(e)?;
                    let ok = match r {
                        Rel::Eq => left == right,
                        Rel::Lt => left < right,
                        Rel::Le => left <= right,
                        Rel::Gt => left > right,
                        Rel::Ge => left >= right,
                    };
                    if !ok {
                        return Ok(false);
                    }
                    left = right;
                }
                !c.rels.is_empty()
            }
            Formula::Ne(a, b) => {
                let (a, b) = (self.point(a)?, self.point(b)?);
                if a.len() != b.len() {
                    return Err(Stop::Unknown);
                }
                a != b
            }
            Formula::Not(a) => !self.truth(a, None)?,
            Formula::And(v) => {
                for g in v {
                    if !self.truth(g, None)? {
                        return Ok(false);
                    }
                }
                true
            }
            Formula::Or(v) => {
                for g in v {
                    if self.truth(g, None)? {
                        return Ok(true);
                    }
                }
                false
            }
            Formula::Xor(a, b) => self.truth(a, None)? != self.truth(b, None)?,
            Formula::Iff(a, b) => self.truth(a, None)? == self.truth(b, None)?,
            Formula::Implies(a, b) => !self.truth(a, None)? || self.truth(b, None)?,
            Formula::Nand(a, b) => !(self.truth(a, None)? && self.truth(b, None)?),
            Formula::Nor(a, b) => !(self.truth(a, None)? || self.truth(b, None)?),
            Formula::In(e, s) => {
                let p = self.point(e)?;
                self.member(s, &p)?
            }
            Formula::Quant { exists, var, range, body } => {
                let items = self.elements(range.as_deref().ok_or(Stop::Unknown)?)?;
                let lead = lead.filter(|l| l == exists);
                let inner = matches!(&**body, Formula::Quant { exists: e, .. } if e == exists);
                for p in items.iter() {
                    let [v] = p.as_slice() else { return Err(Stop::Unknown) };
                    if lead.is_some() && !inner {
                        self.leaves += 1;
                        if self.leaves <= self.skip {
                            continue;
                        }
                        if self.leaves % 64 == 0 && self.job.as_ref().is_some_and(|j| j.out_of_time()) {
                            self.leaves -= 1;
                            return Err(Stop::Time);
                        }
                    }
                    self.env.push((var.clone(), v.clone()));
                    let got = self.truth(body, lead);
                    if got == Ok(*exists) && lead.is_some() && self.evidence.is_empty() {
                        self.evidence = self.env.clone();
                    }
                    self.env.pop();
                    if got? == *exists {
                        return Ok(*exists);
                    }
                }
                !exists
            }
            Formula::Set(_) | Formula::Big { .. } => return Err(Stop::Unknown),
        })
    }

    fn single(&mut self, e: &Expr) -> Result<Rat, Stop> {
        match self.point(e)?.as_slice() {
            [v] => Ok(v.clone()),
            _ => Err(Stop::Unknown),
        }
    }

    /// 中に集合の個数 `{count}(⦃…⦄)` のある式の値（個数は、今の名前の値で数え直す）。無ければ None
    fn counted(&mut self, e: &Expr) -> Option<Result<Rat, Stop>> {
        let found = std::cell::Cell::new(false);
        e.rewrite(&|x| {
            if matches!(x, Expr::Op { op, args } if op == "measure" && matches!(args.as_slice(), [Expr::Var(n), Expr::Cond(_)] if n == "count")) {
                found.set(true);
            }
            None
        });
        if !found.get() {
            return None;
        }
        Some(match e {
            Expr::Op { op, args } if op == "measure" => match args.as_slice() {
                [Expr::Var(n), Expr::Cond(f)] if n == "count" => match &**f {
                    Formula::Set(s) => self.elements(s).map(|v| Rat::from(crate::exact::num::Int::from(v.len()))),
                    _ => Err(Stop::Unknown),
                },
                _ => Err(Stop::Unknown),
            },
            Expr::Neg(a) => self.single(a).map(|v| -v),
            Expr::Bin(op, a, b) => match (self.single(a), self.single(b)) {
                (Ok(a), Ok(b)) => crate::views::table::exact_bin(*op, a, b).ok_or(Stop::Unknown),
                (Err(e), _) | (_, Err(e)) => Err(e),
            },
            _ => Err(Stop::Unknown),
        })
    }

    /// 式の値（組なら成分ごと）
    fn point(&mut self, e: &Expr) -> Result<Point, Stop> {
        if !self.opened.contains_key(&(e as *const Expr)) {
            if let Some(v) = self.counted(e) {
                return Ok(vec![v?]);
            }
        }
        let key: *const Expr = e;
        let items = match self.opened.get(&key) {
            Some(v) => v.clone(),
            None => {
                let (opened, rounded) = crate::expand::expand_exactly(e, self.params);
                if rounded {
                    return Err(Stop::Unknown);
                }
                if opened.is_err() {
                    return self.placed(e);
                }
                let v = Rc::new(match opened.map_err(|_| Stop::Unknown)? {
                    Expr::Tuple(v) => v,
                    e => vec![e],
                });
                self.opened.insert(key, v.clone());
                v
            }
        };
        items.iter().map(|e| self.value(e)).collect()
    }

    /// 文字のままでは開けない式（行列の成分 $A_{i,\sigma(i)}$ の番号が ∀ の文字など）を、整数の名前に今の値を入れてから開いた値
    fn placed(&mut self, e: &Expr) -> Result<Point, Stop> {
        let env: Vec<(String, f64)> = self.env.iter().filter_map(|(n, v)| Some((n.clone(), i64::try_from(&as_int(v)?).ok()? as f64))).collect();
        let put = e.substitute(&|n: &str| env.iter().rev().find(|x| x.0 == n).map(|x| Expr::Num(x.1)));
        if put == *e {
            return Err(Stop::Unknown);
        }
        let (opened, rounded) = crate::expand::expand_exactly(&put, self.params);
        match opened.map_err(|_| Stop::Unknown)? {
            _ if rounded => Err(Stop::Unknown),
            Expr::Tuple(v) => v.iter().map(|e| self.value(e)).collect(),
            e => Ok(vec![self.value(&e)?]),
        }
    }

    /// 展開した式の値
    fn value(&mut self, e: &Expr) -> Result<Rat, Stop> {
        Ok(match e {
            Expr::Num(v) => rat_of_literal(*v).ok_or(Stop::Unknown)?,
            Expr::Var(n) => {
                if let Some((_, v)) = self.env.iter().rev().find(|x| x.0 == *n) {
                    return Ok(v.clone());
                }
                let v = self.params.get(n).filter(|v| v.im == 0.0).ok_or(Stop::Unknown)?;
                if !self.used.contains(n) {
                    self.used.push(n.clone());
                }
                rat_of_literal(v.re).ok_or(Stop::Unknown)?
            }
            Expr::Neg(a) => -self.value(a)?,
            Expr::Bin(op, a, b) => {
                let (a, b) = (self.value(a)?, self.value(b)?);
                match op {
                    BinOp::Add => a + b,
                    BinOp::Sub => a - b,
                    BinOp::Mul => a * b,
                    // 0⁰ = 1（数の計算と同じ。x^{b}(1−x)^{1−b} の形で出る）
                    BinOp::Pow if b == Rat::ZERO => Rat::ONE,
                    op => crate::views::table::exact_bin(*op, a, b).ok_or(Stop::Unknown)?,
                }
            }
            Expr::Call(f, args) => {
                let args = args.iter().map(|a| self.value(a)).collect::<Result<Vec<_>, _>>()?;
                if super::is_op(*f) {
                    let bits: Option<Vec<bool>> = args.iter().map(|v| if *v == Rat::ZERO { Some(false) } else { (*v == Rat::ONE).then_some(true) }).collect();
                    let v = bits.and_then(|b| super::apply(*f, &b)).ok_or(Stop::NotBits)?;
                    return Ok(if v { Rat::ONE } else { Rat::ZERO });
                }
                crate::views::table::exact_call(*f, args).ok_or(Stop::Unknown)?
            }
            _ => return Err(Stop::Unknown),
        })
    }

    fn named(&mut self, n: &str) -> Result<Rc<SetE>, Stop> {
        if let Some(s) = self.sets.get(n) {
            return Ok(s.clone());
        }
        let s = Rc::new(crate::expand::set_def(n).ok_or(Stop::Unknown)?);
        crate::expand::note_used(n);
        self.sets.insert(n.to_string(), s.clone());
        Ok(s)
    }

    /// 有限集合の要素（重なりは 1 つに）
    pub(crate) fn elements(&mut self, s: &SetE) -> Result<Rc<Vec<Point>>, Stop> {
        let key: *const SetE = s;
        if let Some(v) = self.listed.get(&key) {
            return Ok(v.clone());
        }
        let mut out: Vec<Point> = Vec::new();
        // 同じ要素は 1 度だけ（個数の 2 乗の時間をかけない）
        let mut seen = std::collections::BTreeSet::new();
        let mut add = |p: Point| {
            if seen.insert(p.clone()) {
                out.push(p);
            }
        };
        match s {
            SetE::Empty => {}
            SetE::Finite(items) => {
                for e in items {
                    add(self.point(e)?);
                }
            }
            SetE::Named(n) => {
                let set = self.named(n)?;
                return self.elements(&set);
            }
            SetE::Product(parts) => {
                let mut all: Vec<Point> = vec![Vec::new()];
                for p in parts {
                    let one = self.elements(p)?;
                    if all.len().saturating_mul(one.len()) > self.most {
                        return Err(Stop::Unknown);
                    }
                    all = all.iter().flat_map(|a| one.iter().map(move |b| a.iter().chain(b).cloned().collect())).collect();
                }
                out = all;
            }
            SetE::Union(a, b) => {
                let (a, b) = (self.elements(a)?, self.elements(b)?);
                a.iter().chain(b.iter()).cloned().for_each(add);
            }
            SetE::Diff(a, b) => {
                for p in self.elements(a)?.iter() {
                    if !self.member(b, p)? {
                        add(p.clone());
                    }
                }
            }
            SetE::Inter(a, b) => match self.elements(a) {
                Ok(v) => {
                    for p in v.iter() {
                        if self.member(b, p)? {
                            add(p.clone());
                        }
                    }
                }
                Err(Stop::Unknown) => match self.integers(a, b)? {
                    Some(v) => out = v,
                    None => {
                        for p in self.elements(b)?.iter() {
                            if self.member(a, p)? {
                                add(p.clone());
                            }
                        }
                    }
                },
                Err(e) => return Err(e),
            },
            SetE::Builder { point, cond } => {
                // {点 ∣ 点 ∈ S, …}: S の要素のうち、条件に合うもの
                let parts = conjuncts(cond);
                let base = parts.iter().find_map(|f| if let Formula::In(e, s) = f { (e == point).then_some(s) } else { None });
                let items = match base {
                    Some(base) => match self.elements(base) {
                        // {d ∈ ℕ ∣ d ∣ 12}: 範囲に終わりが無くても、約数だけを見ればよい
                        Err(Stop::Unknown) => {
                            // スライダーは、今の値を入れてから（{d ∣ d ∣ n}）
                            let used = std::cell::RefCell::new(Vec::new());
                            let own = |n: &str| matches!(point, Expr::Var(v) if v == n);
                            let at = crate::logic::substitute(cond, &|n: &str| {
                                let v = self.params.get(n).filter(|v| v.im == 0.0 && !own(n))?;
                                used.borrow_mut().push(n.to_string());
                                Some(Expr::Num(v.re))
                            });
                            let set = SetE::Builder { point: point.clone(), cond: Box::new(settled(&at)) };
                            let found = crate::views::set_of_sets::divided(&set, self.params).ok_or(Stop::Unknown)?;
                            self.used.extend(used.into_inner());
                            Rc::new(found.into_iter().map(|p| p.into_iter().map(rat_of_literal).collect::<Option<Point>>()).collect::<Option<_>>().ok_or(Stop::Unknown)?)
                        }
                        found => found?,
                    },
                    // 範囲の無い {(x,y) ∣ x⊕y=1}: 値があるのは 0・1 の点だけ
                    None => bit_points(point, cond, self.params).ok_or(Stop::Unknown)?,
                };
                for p in items.iter() {
                    if self.member(s, p)? {
                        add(p.clone());
                    }
                }
            }
            _ => return Err(Stop::Unknown),
        }
        let out = Rc::new(out);
        // 今の名前の値による集合は、覚えない
        let mut vars = Vec::new();
        Formula::Set(s.clone()).collect_vars(&mut vars);
        if !vars.iter().any(|v| self.env.iter().any(|e| e.0 == *v)) && !matches!(s, SetE::Named(_)) {
            self.listed.insert(key, out.clone());
        }
        Ok(out)
    }

    /// ℤ∩[a,b]・ℕ∩[a,b] の整数
    fn integers(&mut self, a: &SetE, b: &SetE) -> Result<Option<Vec<Point>>, Stop> {
        let (whole, range) = match (a, b) {
            (SetE::Numbers(c @ ('ℤ' | 'ℕ')), i @ SetE::Interval { .. }) | (i @ SetE::Interval { .. }, SetE::Numbers(c @ ('ℤ' | 'ℕ'))) => (*c, i),
            _ => return Ok(None),
        };
        let SetE::Interval { lo, hi, lo_open, hi_open } = range else { return Ok(None) };
        if lo.infinity_sign().is_some() || hi.infinity_sign().is_some() {
            return Err(Stop::Unknown);
        }
        let (lo, hi) = (self.single(lo)?, self.single(hi)?);
        const ONE: crate::exact::num::Int = crate::exact::num::Int::ONE;
        // 端の開閉と ℕ の始まりは、始めと終わりの整数に入れておく（1 個ずつ区間と比べない）
        let (mut first, mut last) = (lo.ceil(), hi.floor());
        if *lo_open && Rat::from(first.clone()) == lo {
            first += ONE;
        }
        if *hi_open && Rat::from(last.clone()) == hi {
            last -= ONE;
        }
        if whole == 'ℕ' && first < ONE {
            first = ONE;
        }
        let mut out = Vec::new();
        while first <= last {
            if out.len() >= MOST {
                return Err(Stop::Unknown);
            }
            out.push(vec![Rat::from(first.clone())]);
            first += ONE;
        }
        Ok(Some(out))
    }

    pub(crate) fn member(&mut self, s: &SetE, p: &Point) -> Result<bool, Stop> {
        Ok(match s {
            SetE::Empty => false,
            SetE::Named(n) => {
                let set = self.named(n)?;
                return self.member(&set, p);
            }
            SetE::Finite(_) => self.elements(s)?.contains(p),
            SetE::Interval { lo, hi, lo_open, hi_open } => {
                let [v] = p.as_slice() else { return Err(Stop::Unknown) };
                let low = lo.infinity_sign().is_some() || {
                    let e = self.single(lo)?;
                    *v > e || !lo_open && *v == e
                };
                low && (hi.infinity_sign().is_some() || {
                    let e = self.single(hi)?;
                    *v < e || !hi_open && *v == e
                })
            }
            SetE::Numbers(c) => {
                let [v] = p.as_slice() else { return Err(Stop::Unknown) };
                match c {
                    'ℤ' => as_int(v).is_some(),
                    'ℕ' => as_int(v).is_some() && *v > Rat::ZERO,
                    _ => true,
                }
            }
            SetE::Product(parts) => {
                let mut at = 0;
                for q in parts {
                    let n = crate::logic::arity(q, &crate::expand::set_def).map_err(|_| Stop::Unknown)?;
                    let part = p.get(at..at + n).ok_or(Stop::Unknown)?.to_vec();
                    if !self.member(q, &part)? {
                        return Ok(false);
                    }
                    at += n;
                }
                at == p.len()
            }
            SetE::Union(a, b) => self.member(a, p)? || self.member(b, p)?,
            SetE::Inter(a, b) => self.member(a, p)? && self.member(b, p)?,
            SetE::Diff(a, b) => self.member(a, p)? && !self.member(b, p)?,
            SetE::SymDiff(a, b) => self.member(a, p)? != self.member(b, p)?,
            SetE::Complement(a) => !self.member(a, p)?,
            SetE::Builder { point, cond } => {
                let names: Vec<&Expr> = if let Expr::Tuple(v) = point { v.iter().collect() } else { vec![point] };
                if names.len() != p.len() || !names.iter().all(|e| matches!(e, Expr::Var(_))) {
                    return Err(Stop::Unknown);
                }
                let before = self.env.len();
                for (e, v) in names.iter().zip(p) {
                    if let Expr::Var(n) = e {
                        self.env.push((n.clone(), v.clone()));
                    }
                }
                let got = self.truth(cond, None);
                self.env.truncate(before);
                got?
            }
            _ => return Err(Stop::Unknown),
        })
    }
}

/// 「かつ」で並んだ条件（入れ子の「かつ」も開く）
fn conjuncts(f: &Formula) -> Vec<&Formula> {
    match f {
        Formula::And(v) => v.iter().flat_map(conjuncts).collect(),
        f => vec![f],
    }
}

/// 値を入れた文の、数どうしの ≠ だけで決まる部分をまとめる（d ∣ n は「n = 0 なら d = 0」の場合も持つので、n = 30 を入れたらその場合を外す）
fn settled(f: &Formula) -> Formula {
    let both = |v: &[Formula]| v.iter().map(settled).collect::<Vec<_>>();
    match f {
        Formula::Ne(Expr::Num(a), Expr::Num(b)) => if a != b { Formula::True } else { Formula::False },
        Formula::Not(a) => match settled(a) {
            Formula::True => Formula::False,
            Formula::False => Formula::True,
            a => Formula::Not(Box::new(a)),
        },
        Formula::And(v) => {
            let v: Vec<Formula> = both(v).into_iter().filter(|g| *g != Formula::True).collect();
            if v.contains(&Formula::False) { Formula::False } else { Formula::And(v) }
        }
        Formula::Or(v) => {
            let mut v: Vec<Formula> = both(v).into_iter().filter(|g| *g != Formula::False).collect();
            match v.len() {
                0 => Formula::False,
                1 => v.remove(0),
                _ if v.contains(&Formula::True) => Formula::True,
                _ => Formula::Or(v),
            }
        }
        f => f.clone(),
    }
}

/// 集合の点の文字が全部、値の論理の演算の中にあれば、{0,1}^n の点
fn bit_points(point: &Expr, cond: &Formula, params: &Params) -> Option<Rc<Vec<Point>>> {
    let names: Vec<&Expr> = if let Expr::Tuple(v) = point { v.iter().collect() } else { vec![point] };
    let inside = std::cell::RefCell::new(Vec::new());
    cond.rewrite_exprs(&|e| {
        if let Ok(e) = crate::expand::expand(e, params) {
            e.rewrite(&|x| {
                if super::is_boolean(x) {
                    x.collect_vars(&mut inside.borrow_mut());
                    return Some(x.clone());
                }
                None
            });
        }
        Some(e.clone())
    });
    let inside = inside.into_inner();
    let n = names.len();
    if n > 16 || !names.iter().all(|e| matches!(e, Expr::Var(v) if inside.contains(v))) {
        return None;
    }
    let bit = |code: usize, k: usize| if code >> (n - 1 - k) & 1 == 1 { Rat::ONE } else { Rat::ZERO };
    Some(Rc::new((0..1usize << n).map(|c| (0..n).map(|k| bit(c, k)).collect()).collect()))
}

/// 整数だけの有限集合の要素。並べられなければ None
pub(crate) fn whole_numbers(s: &SetE, params: &Params) -> Option<Vec<i64>> {
    let mut t = Truth::new(params);
    let found = t.elements(s).ok()?;
    crate::expand::note_params(&t.used);
    found.iter().map(|p| if let [v] = p.as_slice() { i64::try_from(&as_int(v)?).ok() } else { None }).collect()
}

/// 条件で絞った有限集合 `⦃z∣z∈D∧…⦄` の要素（条件は分数で正確に調べる）。並べられなければ None
pub(crate) fn listed(s: &SetE, params: &Params) -> Option<Vec<Vec<f64>>> {
    let named = if let SetE::Named(n) = s { crate::expand::set_def(n) } else { None };
    if !matches!(named.as_ref().unwrap_or(s), SetE::Builder { .. } | SetE::Inter(..) | SetE::Diff(..) | SetE::Union(..)) {
        return None;
    }
    let mut t = Truth::new(params);
    let found = crate::expand::trial(|| t.elements(s).ok())?;
    crate::expand::note_params(&t.used);
    Some(found.iter().map(|p| p.iter().map(|v| v.to_f64().value()).collect()).collect())
}

/// 集合の文 `D`・`⦃0,1⦄^(2)` の要素（分数で。並べられなければ None）
pub(crate) fn points(text: &str, params: &Params) -> Option<Vec<Vec<Rat>>> {
    let Ok(Formula::In(_, s)) = crate::parser::parse_formula(&format!("q∈{text}"), &crate::expand::names()) else { return None };
    let mut t = Truth::new(params);
    let found = t.elements(&s).ok()?;
    crate::expand::note_params(&t.used);
    Some(found.to_vec())
}

/// 要素のある有限集合を、関数の入った条件で絞ったものか（要素を並べて調べるのが早い集合）
pub(crate) fn filtered(s: &SetE, params: &Params) -> bool {
    let SetE::Builder { point: Expr::Var(_), cond } = s else { return false };
    let called = std::cell::Cell::new(false);
    cond.rewrite_exprs(&|e| {
        if matches!(e, Expr::Call(..) | Expr::Apply { .. }) {
            called.set(true);
        }
        None
    });
    called.get() && listed(s, params).is_some_and(|v| !v.is_empty())
}

/// 分数の点が集合に入るか。正確に決められなければ None
pub(crate) fn holds_point(s: &SetE, p: &[Rat], params: &Params) -> Option<bool> {
    let mut t = Truth::new(params);
    let got = t.member(s, &p.to_vec()).ok();
    crate::expand::note_params(&t.used);
    got
}

/// 数（分母の小さい分数か、短い小数）が集合に入るか。正確に決められなければ None
pub(crate) fn contains(s: &SetE, v: f64, params: &Params) -> Option<bool> {
    let near = (1..=1000u32).find_map(|d| {
        let n = (v * f64::from(d)).round();
        (n.abs() < 1e12 && n / f64::from(d) == v).then(|| Rat::from(crate::exact::num::Int::from(n as i64)) / Rat::from(crate::exact::num::Int::from(d)))
    });
    let mut t = Truth::new(params);
    let got = t.member(s, &vec![near.or_else(|| rat_of_literal(v))?]).ok();
    crate::expand::note_params(&t.used);
    got
}

/// 文の、束縛されていない名前。$\sum_{(a,b)\in S}$ の a, b も束縛された名前（[`Formula::collect_vars`] は、これを数えてしまう）
fn free_names(f: &Formula) -> Vec<String> {
    fn masked(e: &Expr) -> Expr {
        e.rewrite(&|x| {
            let Expr::Op { op, args } = x else { return None };
            // 個数 #{(i, j) ∣ …} の i, j も
            if let ("measure", [Expr::Var(_), Expr::Cond(c)]) = (op.as_str(), args.as_slice()) {
                let Formula::Set(SetE::Builder { point, cond }) = &**c else { return None };
                let (mut bound, mut inner) = (Vec::new(), Vec::new());
                point.collect_vars(&mut bound);
                cond.rewrite_exprs(&|e| Some(masked(e))).collect_vars(&mut inner);
                return Some(Expr::Tuple(inner.into_iter().filter(|v| !bound.contains(v)).map(Expr::Var).collect()));
            }
            if !matches!(op.as_str(), "sumset" | "prodset") {
                return None;
            }
            let (mut bound, mut inner) = (Vec::new(), Vec::new());
            args.first()?.collect_vars(&mut bound);
            args[1..].iter().for_each(|a| masked(a).collect_vars(&mut inner));
            Some(Expr::Tuple(inner.into_iter().filter(|v| !bound.contains(v)).map(Expr::Var).collect()))
        })
    }
    let mut free = Vec::new();
    f.rewrite_exprs(&|e| Some(masked(e))).collect_vars(&mut free);
    free
}

/// 有限の範囲の個数・和の値を比べる文か（`2^(-3) {count}(⦃v∣(v∈⦃0,1⦄^(3))∧…⦄)=1/4`。左辺が名前だけの行は、その名前の定義）
fn counts(f: &Formula) -> bool {
    let (exprs, first): (Vec<&Expr>, &Expr) = match f {
        Formula::Chain(c) if !c.rels.is_empty() => (c.exprs.iter().collect(), &c.exprs[0]),
        Formula::Ne(a, b) => (vec![a, b], a),
        _ => return false,
    };
    let found = std::cell::Cell::new(false);
    exprs.iter().for_each(|e| {
        e.rewrite(&|x| {
            if matches!(x, Expr::Op { op, args } if op == "sumset" || op == "prodset" || op == "measure" && matches!(args.first(), Some(Expr::Var(n)) if n == "count")) {
                found.set(true);
            }
            None
        });
    });
    found.get() && !matches!(first, Expr::Var(_) | Expr::Index { .. } | Expr::Apply { .. })
}

/// 量化が論理の記号だけをたどった所にあるか
fn quantified(f: &Formula) -> bool {
    match f {
        Formula::Quant { .. } => true,
        Formula::Not(a) => quantified(a),
        Formula::And(v) | Formula::Or(v) => v.iter().any(quantified),
        Formula::Xor(a, b) | Formula::Iff(a, b) | Formula::Implies(a, b) | Formula::Nand(a, b) | Formula::Nor(a, b) => quantified(a) || quantified(b),
        _ => false,
    }
}

/// 式の中に、値の論理の演算か、今までの判定が読めない整数の関数があるか（定義した関数の中も）
pub(crate) fn uses_logic(f: &Formula, params: &Params) -> bool {
    let found = std::cell::Cell::new(false);
    f.rewrite_exprs(&|e| {
        let whole = |e: &Expr| {
            let hit = std::cell::Cell::new(super::uses(e));
            e.rewrite(&|x| {
                if matches!(x, Expr::Call(crate::functions::Func::Gcd | crate::functions::Func::Lcm | crate::functions::Func::Perm, _)) || matches!(x, Expr::Apply { name, .. } if crate::algebra::residuum(name)) {
                    hit.set(true);
                }
                None
            });
            hit.get()
        };
        if !found.get() && (whole(e) || crate::expand::expand(e, params).is_ok_and(|e| whole(&e))) {
            found.set(true);
        }
        Some(e.clone())
    });
    found.get()
}

/// ∀・∃ の行（座標を使わないもの）を、全部の組で調べた答え。範囲に終わりが無い・分数で計算できない文は None。
/// `any` が偽なら、∧・∨ などの値の演算を使う文だけを受ける（ほかの文は、先に今までの判定が答える）
pub(crate) fn statement(source: &str, params: &Params, any: bool) -> Option<Result<Plot, String>> {
    if !["@exists", "@forall", "@unique"].iter().any(|q| source.contains(q)) && !(source.contains('∈') && ["{count}", "@sumset", "@prodset"].iter().any(|q| source.contains(q))) {
        return None;
    }
    let f = crate::parser::parse_formula(source, &crate::expand::names()).ok()?;
    if !quantified(&f) && !counts(&f) {
        return None;
    }
    // 置換を動かす文（文書 35 の DT1）は、いつも全部を調べる
    let any = any || matches!(&f, Formula::Quant { var, .. } if crate::textbook::permutations::moving(var));
    // 命令の引数に書いた関数の名前 walsh(f) は、決まっている名前
    let defined = crate::expand::names();
    if free_names(&f).iter().any(|v| !params.contains_key(v) && !defined.contains(v)) || !any && !counts(&f) && !uses_logic(&f, params) {
        return None;
    }
    let key = crate::timing::digest(&[&"value_logic", &source, params, &crate::expand::current_defs()]);
    let mut t = Truth::new(params);
    match crate::timing::resume::<u64>(&key) {
        crate::timing::Resumed::Continue(from) => {
            t.skip = from.unwrap_or(0);
            t.job = Some(crate::timing::job());
        }
        crate::timing::Resumed::Paused(n) | crate::timing::Resumed::Done(n) => {
            crate::timing::save(&key, n, false);
            return Some(Ok(unfinished(n)));
        }
    }
    let lead = if let Formula::Quant { exists, .. } = &f { Some(*exists) } else { None };
    if !quantified(&f) {
        t.most = FEW;
    }
    let got = t.truth(&f, lead);
    crate::expand::note_params(&t.used);
    let when = if t.used.is_empty() {
        String::new()
    } else {
        format!("（{} のとき）", t.used.iter().filter_map(|n| params.get(n).map(|v| format!("{} = {}", crate::expand::screen_name(n), v.re))).collect::<Vec<_>>().join("、"))
    };
    let shown = t.evidence.iter().map(|(n, v)| format!("{} = {}", crate::expand::screen_name(n), crate::textbook::permutations::value_text(n, v).unwrap_or_else(|| v.to_string()))).collect::<Vec<_>>().join("、");
    let all = format!("{} 組すべて", crate::timing::count_text(t.leaves as f64));
    crate::expand::set_kind(match (got, lead) {
        (Ok(true), Some(false)) => format!("成り立つ（真）{when}。{all}で確かめた"),
        (Ok(true), Some(true)) => format!("成り立つ（真）{when}。例: {shown}"),
        (Ok(true), None) => format!("成り立つ（真）{when}"),
        (Ok(false), Some(false)) => format!("成り立たない（偽）{when}。反例: {shown}"),
        (Ok(false), Some(true)) => format!("成り立たない（偽）{when}。{all}で確かめた"),
        (Ok(false), None) => format!("成り立たない（偽）{when}"),
        (Err(Stop::NotBits), _) => return Some(Err(format!("{}（この文の範囲に、ほかの数が入っています）", super::ONLY_BITS))),
        (Err(Stop::Unknown), _) => return None,
        (Err(Stop::Time), _) => {
            crate::timing::save(&key, t.leaves, false);
            return Some(Ok(unfinished(t.leaves)));
        }
    });
    Some(Ok(Plot::Multi(Vec::new())))
}

fn unfinished(n: u64) -> Plot {
    let n = crate::timing::count_text(n as f64);
    crate::timing::note_unfinished(&format!("{n} 組まで"));
    crate::expand::set_kind(format!("調べた {n} 組では決まらない（途中まで。全部ではない）"));
    Plot::Multi(Vec::new())
}
