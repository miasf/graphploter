//! 漸化式で決まる数列の、どの番号でもの等式を、はじめの何項かを分数で調べて示す: フィボナッチ数列の
//! $\forall n\in\mathbb N\ a_{n+1}^2-a_{n+1}a_n-a_n^2=(-1)^n$、連立の $a_{n+2}=5a_{n+1}-2a_n$、周期 $a_{n+6}=a_n$。
//!
//! # 線形の漸化式（[`linear`]）
//!
//! 定数係数の線形の漸化式（連立・多項式や等比の項が足されたものも）で決まる数列は、まとめた状態 $z_{n+1}=Mz_n$ の 1 次式なので、
//! 階数が状態の数以下の、最高次の係数が 1 の線形の漸化式を満たす。この性質は和・積・部分和で閉じていて、階数の上限も計算できる
//! （[`System::order`]: 和は足し算、積は掛け算、$\sum$ は ＋1）。両辺の差がそういう数列で階数が $B$ 以下なら、続いた $B$ 個の番号で 0 になれば、
//! その先もずっと 0。途中の項を別に決めた数列は、決めた番号を過ぎてから $B$ 個を調べる
//!
//! # 周期（[`periodic`]）
//!
//! 番号を直に使わない漸化式 $a_{n+1}=\frac1{1-a_n}$ は、前の項だけで次が決まる。続いた $r$ 項（使う前の項の数）が $p$ 進んだ所と同じなら、
//! その先もずっと $a_{n+p}=a_n$

use fieldnum::trees::CollectTree as _;
use std::cell::RefCell;
use std::collections::{BTreeMap, HashMap};

use super::literal::exact;
use crate::eval::Params;
use crate::exact::num::Rat;
use crate::expand::{current_defs, Defs};
use crate::parser::{BinOp, Expr, Formula, Rel, SetE};

/// 調べる項の数の目安（時間の守り。超えれば決めない）
const MOST: usize = 600;
/// 番号に掛かる数の目安（$a_{cn+d}$ の c）
const STEP: i64 = 12;

/// 答えの注
pub(super) const LINEAR: &str = "定数係数の線形の漸化式を満たす数列の等式なので、続いた何項かが（分数の計算で）等しければ、その先のどの番号でも等しい";
const CYCLE: &str = "割った余りの並びは有限個なので、同じ並びに戻るまでの番号を全部調べた";
pub(super) const PERIODIC: &str = "前の項だけで次の項が決まる漸化式なので、続いた項が同じ値に戻れば（分数の計算）、その先のどの番号でもくり返す";

/// `e` = c·n + d（c, d は整数）
fn index(e: &Expr, n: &str) -> Option<(i64, i64)> {
    Some(match e {
        Expr::Num(v) if v.fract() == 0.0 && v.abs() < 1e6 => (0, *v as i64),
        Expr::Var(v) if v == n => (1, 0),
        Expr::Neg(a) => index(a, n).map(|(c, d)| (-c, -d))?,
        Expr::Bin(BinOp::Add, a, b) => {
            let (p, q) = (index(a, n)?, index(b, n)?);
            (p.0 + q.0, p.1 + q.1)
        }
        Expr::Bin(BinOp::Sub, a, b) => {
            let (p, q) = (index(a, n)?, index(b, n)?);
            (p.0 - q.0, p.1 - q.1)
        }
        Expr::Bin(BinOp::Mul, a, b) => {
            let (p, q) = (index(a, n)?, index(b, n)?);
            match (p.0, q.0) {
                (0, _) => (p.1 * q.0, p.1 * q.1),
                (_, 0) => (p.0 * q.1, p.1 * q.1),
                _ => return None,
            }
        }
        _ => return None,
    })
}

/// 漸化式 1 つ: $a_{v+left}=$ 右辺
struct Rule {
    var: String,
    left: i64,
    body: Expr,
}

pub(super) struct System<'a> {
    params: &'a Params,
    defs: std::rc::Rc<Defs>,
    rules: BTreeMap<String, Rule>,
    terms: RefCell<HashMap<(String, i64), Option<Rat>>>,
}

impl<'a> System<'a> {
    /// 式に出てくる数列と、その右辺が使う数列
    pub(super) fn new(sides: &[&Expr], params: &'a Params) -> Option<System<'a>> {
        let mut out = System { params, defs: current_defs(), rules: BTreeMap::new(), terms: RefCell::default() };
        let mut todo: Vec<Expr> = sides.iter().map(|e| (*e).clone()).collect();
        while let Some(e) = todo.pop() {
            let names = RefCell::new(Vec::new());
            e.rewrite(&|x| {
                if let Expr::Index { name, .. } = x {
                    names.borrow_mut().push(name.clone());
                }
                None
            });
            for n in names.into_inner() {
                if out.rules.contains_key(&n) {
                    continue;
                }
                let (var, left, body) = out.defs.seq(&n)?.single_step()?;
                let body = super::induction::opened(body);
                todo.push(body.clone());
                out.rules.insert(n, Rule { var: var.to_string(), left, body });
            }
        }
        (!out.rules.is_empty()).then_some(out)
    }

    /// 項を別に決めてある番号の、いちばん大きいもの
    pub(super) fn pinned(&self) -> i64 {
        self.params.keys().filter_map(|p| {
            let (head, digits) = crate::expand::split_subscript(p)?;
            self.rules.contains_key(head).then(|| digits.parse::<i64>().ok())?
        }).chain(self.rules.keys().flat_map(|n| self.defs.written_starts(n))).max().unwrap_or(0)
    }

    /// 数列の項の、分数の値
    fn term(&self, name: &str, k: i64) -> Option<Rat> {
        let key = (name.to_string(), k);
        if let Some(v) = self.terms.borrow().get(&key) {
            return v.clone();
        }
        // 自分自身に戻る定義で止まるように
        self.terms.borrow_mut().insert(key.clone(), None);
        let v = match self.params.get(&format!("{name}{k}")) {
            Some(c) => (c.im == 0.0).then(|| exact(c.re)).flatten(),
            None if self.defs.coordinate_start(name, k).is_some() => self.defs.coordinate_start(name, k).and_then(|e| self.value(&e.clone(), "", 0)),
            None => {
                let r = self.rules.get(name)?;
                // 前の項だけを使う漸化式なら、番号は小さくなる。初項が無ければここで止める（深くさかのぼると、スタックが足りなくなる）
                (k > -100).then(|| self.value(&r.body, &r.var, k - r.left)).flatten()
            }
        };
        self.terms.borrow_mut().insert(key, v.clone());
        v
    }

    /// 番号の文字 `n` に `k` を入れた、分数の値
    pub(super) fn value(&self, e: &Expr, n: &str, k: i64) -> Option<Rat> {
        Some(match e {
            Expr::Num(v) => exact(*v)?,
            Expr::Var(v) if v == n => Rat::from(k),
            Expr::Var(v) => {
                let c = self.params.get(v)?;
                if c.im != 0.0 {
                    return None;
                }
                exact(c.re)?
            }
            Expr::Neg(a) => -self.value(a, n, k)?,
            Expr::Bin(BinOp::Pow, a, b) => {
                let p = crate::exact::num::as_int(&self.value(b, n, k)?).and_then(|p| i64::try_from(p).ok()).filter(|p| p.abs() <= 100_000)?;
                let a = self.value(a, n, k)?;
                if p < 0 && a.is_zero() {
                    return None;
                }
                let mut out = Rat::ONE;
                let (mut base, mut left) = (if p < 0 { Rat::ONE / a } else { a }, p.unsigned_abs());
                while left > 0 {
                    if left & 1 == 1 {
                        out *= &base;
                    }
                    base = &base * &base;
                    left >>= 1;
                }
                out
            }
            Expr::Bin(op, a, b) => {
                let (a, b) = (self.value(a, n, k)?, self.value(b, n, k)?);
                match op {
                    BinOp::Add => a + b,
                    BinOp::Sub => a - b,
                    BinOp::Mul => a * b,
                    BinOp::Div if !b.is_zero() => a / b,
                    _ => return None,
                }
            }
            Expr::Index { name, index } => {
                let k = crate::exact::num::as_int(&self.value(index, n, k)?).and_then(|k| i64::try_from(k).ok())?;
                self.term(name, k)?
            }
            Expr::Binder { op, var, args, body } if op == "sum" && args.len() == 2 && var != n => {
                let end = |e: &Expr| crate::exact::num::as_int(&self.value(e, n, k)?).and_then(|k| i64::try_from(k).ok());
                let (lo, hi) = (end(&args[0])?, end(&args[1])?);
                if hi - lo > 5_000 {
                    return None;
                }
                let mut sum = Rat::ZERO;
                for j in lo..=hi {
                    sum += self.value(body, var, j)?;
                }
                sum
            }
            _ => return None,
        })
    }

    /// 数か（番号の文字も数列の動く項も使わない）
    fn fixed(&self, e: &Expr, n: &str) -> Option<Rat> {
        (!e.uses_var(n)).then(|| self.value(e, n, 0)).flatten()
    }

    /// 番号の文字 `n` の数列としての、線形の漸化式の階数の上限。そういう数列と分からなければ `None`。`states` は、漸化式の状態の数
    pub(super) fn order(&self, e: &Expr, n: &str, states: usize) -> Option<usize> {
        if let Some(v) = self.fixed(e, n) {
            return Some(usize::from(!v.is_zero()));
        }
        let small = |v: usize| (v <= MOST).then_some(v);
        match e {
            Expr::Var(v) if v == n => Some(2),
            Expr::Neg(a) => self.order(a, n, states),
            Expr::Bin(BinOp::Add | BinOp::Sub, a, b) => small(self.order(a, n, states)? + self.order(b, n, states)?),
            Expr::Bin(BinOp::Mul, a, b) => small(self.order(a, n, states)?.checked_mul(self.order(b, n, states)?)?),
            Expr::Bin(BinOp::Div, a, b) => self.fixed(b, n).filter(|v| !v.is_zero()).and_then(|_| self.order(a, n, states)),
            // 等比 c^{pn+q} は 1 階
            Expr::Bin(BinOp::Pow, a, b) if self.fixed(a, n).is_some_and(|v| !v.is_zero()) => index(b, n).map(|_| 1),
            Expr::Bin(BinOp::Pow, a, k) => {
                let Expr::Num(k) = **k else { return None };
                if k.fract() != 0.0 || !(1.0..=12.0).contains(&k) {
                    return None;
                }
                // 同じ数列の k 個の積: 重複組合せ
                let d = self.order(a, n, states)?;
                small((0..k as usize).try_fold(1usize, |c, j| Some(c.checked_mul(d + j)? / (j + 1)))?)
            }
            Expr::Index { index: i, .. } => index(i, n).filter(|(c, _)| (1..=STEP).contains(c)).map(|_| states),
            // 部分和は、差が項なので 1 つ増える。端が下から動く和・項の中に番号のある和は読まない
            Expr::Binder { op, var, args, body } if op == "sum" && args.len() == 2 && !body.uses_var(n) => {
                index(&args[1], n).filter(|(c, _)| *c == 1)?;
                self.fixed(&args[0], n)?;
                small(self.order(body, var, states)? + 1)
            }
            _ => None,
        }
    }

    /// 定数係数の線形の漸化式の組なら、状態の数（前の項の数の和と、足される数列の階数の和）と、いちばん長い前の項の数
    pub(super) fn states(&self) -> Option<(usize, i64)> {
        let mut depth: BTreeMap<&str, i64> = self.rules.keys().map(|k| (k.as_str(), 1)).collect_tree();
        let mut forced = 0;
        for r in self.rules.values() {
            let mut parts = Vec::new();
            addends(&r.body, &mut parts);
            for p in parts {
                // 項 1 つ: 数 × 前の項か、数列を使わない式
                let inner = RefCell::new(Vec::new());
                p.rewrite(&|x| {
                    if let Expr::Index { name, index } = x {
                        inner.borrow_mut().push((name.clone(), (**index).clone()));
                    }
                    None
                });
                match inner.into_inner().as_slice() {
                    [] => forced += self.order(&p, &r.var, 0)?,
                    [(name, i)] => {
                        let (c, d) = index(i, &r.var)?;
                        if c != 1 || d >= r.left {
                            return None;
                        }
                        let hole = p.rewrite(&|x| matches!(x, Expr::Index { .. }).then(|| Expr::Var("#term".into())));
                        self.scale(&hole, &r.var)?;
                        let back = depth.get_mut(name.as_str())?;
                        *back = (*back).max(r.left - d);
                    }
                    _ => return None,
                }
            }
        }
        let most = depth.values().copied().max()?;
        Some((depth.values().sum::<i64>() as usize + forced, most))
    }

    /// 数列 1 つの項の、定数係数の 1 次結合 `u`（番号の文字 `n`）が満たす $u_{n+m}=\sum_ip_iu_{n+m-i}$ の $p_1,\dots,p_m$（どれも 0 以上で、足される数列が無いとき）
    pub(super) fn weights(&self, u: &Expr, n: &str) -> Option<Vec<Rat>> {
        let (name, rule) = self.rules.iter().next().filter(|_| self.rules.len() == 1)?;
        let read = |e: &Expr, n: &str| -> Option<Vec<(i64, Rat)>> {
            let mut parts = Vec::new();
            addends(e, &mut parts);
            parts.iter().map(|p| {
                let at = RefCell::new(Vec::new());
                let hole = p.rewrite(&|x| {
                    let Expr::Index { name: own, index: i } = x else { return None };
                    at.borrow_mut().push(index(i, n).filter(|(c, _)| own == name && *c == 1).map(|i| i.1));
                    Some(Expr::Var("#term".into()))
                });
                let [Some(d)] = at.into_inner()[..] else { return None };
                self.scale(&hole, n)?;
                let one = hole.substitute(&|v| (v == "#term").then_some(Expr::Num(1.0)));
                Some((d, self.fixed(&one, n)?))
            }).collect()
        };
        read(u, n)?.iter().all(|(d, _)| d.abs() <= STEP).then_some(())?;
        let steps = read(&rule.body, &rule.var)?;
        let m = steps.iter().map(|(d, _)| rule.left - d).max().filter(|m| (1..=STEP).contains(m))?;
        let mut out = vec![Rat::ZERO; m as usize];
        for (d, q) in steps {
            let i = rule.left - d;
            (i >= 1).then_some(())?;
            out[i as usize - 1] += q;
        }
        out.iter().all(|q| crate::exact::num::sign(q) >= 0).then_some(out)
    }

    /// 式が `#term` の定数倍か
    fn scale(&self, e: &Expr, n: &str) -> Option<()> {
        match e {
            Expr::Var(v) if v == "#term" => Some(()),
            Expr::Neg(a) => self.scale(a, n),
            Expr::Bin(BinOp::Mul, a, b) if a.uses_var("#term") => self.fixed(b, n).and_then(|_| self.scale(a, n)),
            Expr::Bin(BinOp::Mul, a, b) => self.fixed(a, n).and_then(|_| self.scale(b, n)),
            Expr::Bin(BinOp::Div, a, b) => self.fixed(b, n).and_then(|_| self.scale(a, n)),
            _ => None,
        }
    }
}

/// 足し算の項（数の掛かった括弧も開く）
fn addends(e: &Expr, out: &mut Vec<Expr>) {
    let with = |a: &Expr, f: &dyn Fn(Expr) -> Expr, out: &mut Vec<Expr>| {
        let mut inner = Vec::new();
        addends(a, &mut inner);
        out.extend(inner.into_iter().map(f));
    };
    let sums = |e: &Expr| matches!(e, Expr::Bin(BinOp::Add | BinOp::Sub, ..) | Expr::Neg(_));
    match e {
        Expr::Bin(BinOp::Add, a, b) => {
            addends(a, out);
            addends(b, out);
        }
        Expr::Bin(BinOp::Sub, a, b) => {
            addends(a, out);
            with(b, &|t| Expr::Neg(Box::new(t)), out);
        }
        Expr::Neg(a) if sums(a) => with(a, &|t| Expr::Neg(Box::new(t)), out),
        Expr::Bin(op @ (BinOp::Mul | BinOp::Div), a, b) if sums(a) => with(a, &|t| Expr::Bin(*op, Box::new(t), b.clone()), out),
        Expr::Bin(BinOp::Mul, a, b) if sums(b) => with(b, &|t| Expr::Bin(BinOp::Mul, a.clone(), Box::new(t)), out),
        e => out.push(e.clone()),
    }
}

/// 番号の動く範囲の初め（ℕ は 1 から）
pub(super) fn first(range: Option<&SetE>) -> Option<i64> {
    match range? {
        SetE::Numbers('ℕ') => Some(1),
        SetE::Inter(a, b) => match (&**a, &**b) {
            (SetE::Numbers(c @ ('ℤ' | 'ℕ')), SetE::Interval { lo: Expr::Num(v), hi, lo_open: false, .. }) | (SetE::Interval { lo: Expr::Num(v), hi, lo_open: false, .. }, SetE::Numbers(c @ ('ℤ' | 'ℕ'))) => {
                (hi.infinity_sign() == Some(1) && v.fract() == 0.0 && v.abs() < 1e6).then(|| if *c == 'ℕ' { (*v as i64).max(1) } else { *v as i64 })
            }
            _ => None,
        },
        _ => None,
    }
}

/// 漸化式だけで決まる項 $a_{74}$ の、分数の値
pub(super) fn term(name: &str, k: i64, params: &Params) -> Option<Rat> {
    let e = Expr::Index { name: name.into(), index: Box::new(Expr::Num(k as f64)) };
    let s = System::new(&[&e], params)?;
    // 深くさかのぼらないように、小さい番号から
    let from = params.keys().filter_map(|p| crate::expand::split_subscript(p).filter(|(h, _)| *h == name)?.1.parse::<i64>().ok()).chain(s.defs.written_starts(name)).min()?;
    if k - from > 5_000 {
        return None;
    }
    (from..k).for_each(|j| {
        s.term(name, j);
    });
    s.term(name, k)
}

/// 線形の漸化式の数列なら、項 $a_{cn+d}$ の階数の上限と、漸化式だけで進み始める番号（[`super::sequences`]）
pub(super) fn shape(name: &str, params: &Params) -> Option<(usize, i64)> {
    let e = Expr::Index { name: name.into(), index: Box::new(Expr::Num(0.0)) };
    let s = System::new(&[&e], params)?;
    let (states, back) = s.states()?;
    Some((states, (s.pinned() + 1).max(0) + back + STEP))
}

/// 番号に 2 以上の数が掛かった項 $F_{2n}$ のある文か
pub(super) fn skips(f: &Formula) -> bool {
    let Formula::Quant { exists: false, var, body, .. } = f else { return false };
    let found = std::cell::Cell::new(false);
    let names = std::cell::RefCell::new(vec![var.clone()]);
    let _ = body.rewrite_exprs(&|e| {
        if let Expr::Binder { var, .. } = e {
            names.borrow_mut().push(var.clone());
        }
        None
    });
    let names = names.into_inner();
    let _ = body.rewrite_exprs(&|e| {
        if let Expr::Index { name, index: i } = e {
            found.set(found.get() || crate::expand::seq_def(name).is_some() && names.iter().any(|v| index(i, v).is_some_and(|(c, _)| c > 1)));
        }
        None
    });
    found.get()
}

/// 整数の数列の割り切る文 $5\mid x_{4n}$・$F_{3n}\equiv0\pmod2$: 法 m での状態（前の項の並び）は有限個なので、同じ状態に戻るまで調べる
fn divides(s: &System, e: &Expr, m: i64, rest: i64, n: &str, from: i64) -> Option<Option<i64>> {
    // 係数が整数の、番号を使わない線形の漸化式だけ
    let order = {
        s.states()?;
        let mut back = 0;
        for r in s.rules.values() {
            let mut parts = Vec::new();
            addends(&r.body, &mut parts);
            for p in parts {
                if p.uses_var(&r.var) && !matches!(&p, x if holds_term(x)) {
                    return None;
                }
                let one = p.rewrite(&|x| matches!(x, Expr::Index { .. }).then(|| Expr::Num(1.0)));
                if one.uses_var(&r.var) || crate::exact::num::as_int(&s.value(&one, "", 0)?).is_none() {
                    return None;
                }
            }
            back = back.max(r.left);
        }
        back.max(s.states()?.1)
    };
    let own = |k: i64, name: &str| -> Option<i64> {
        let v = crate::exact::num::as_int(&s.term(name, k)?)?;
        i64::try_from(v % crate::exact::num::Int::from(m)).ok().map(|v| v.rem_euclid(m))
    };
    let names: Vec<String> = s.rules.keys().cloned().collect();
    let start = s.pinned() + 1;
    let state = |k: i64| -> Option<Vec<i64>> { names.iter().flat_map(|n| (0..order).map(move |j| (n, j))).map(|(n, j)| own(k + j, n)).collect() };
    let mut seen: HashMap<Vec<i64>, i64> = HashMap::new();
    let (mut at, mut period) = (start, 0);
    while period == 0 {
        if at - start > MOST as i64 {
            return None;
        }
        match seen.insert(state(at)?, at) {
            Some(old) => (period, at) = (at - old, old),
            None => at += 1,
        }
    }
    // 番号の文字 n そのものも、法 m の周期で
    let whole = i64::try_from(crate::exact::num::lcm(&crate::exact::num::Int::from(period), &crate::exact::num::Int::from(m))).ok()?;
    let end = at.max(from) + STEP + whole;
    if end - from > 20_000 || !polynomial(e, n) {
        return None;
    }
    for k in from..=end {
        let v = crate::exact::num::as_int(&s.value(e, n, k)?)?;
        let v = i64::try_from(v % crate::exact::num::Int::from(m)).ok()?;
        if v.rem_euclid(m) != rest.rem_euclid(m) {
            return Some(Some(k));
        }
    }
    Some(None)
}

fn holds_term(e: &Expr) -> bool {
    let found = std::cell::Cell::new(false);
    e.rewrite(&|x| {
        found.set(found.get() || matches!(x, Expr::Index { .. }));
        None
    });
    found.get()
}

/// 整数の係数で、番号の文字と項の足し算・掛け算だけの式か
fn polynomial(e: &Expr, n: &str) -> bool {
    match e {
        Expr::Num(v) => v.fract() == 0.0,
        Expr::Var(v) => v == n,
        Expr::Neg(a) => polynomial(a, n),
        Expr::Bin(BinOp::Add | BinOp::Sub | BinOp::Mul, a, b) => polynomial(a, n) && polynomial(b, n),
        Expr::Bin(BinOp::Pow, a, k) => polynomial(a, n) && matches!(**k, Expr::Num(k) if k.fract() == 0.0 && (1.0..=12.0).contains(&k)),
        Expr::Index { index: i, .. } => index(i, n).is_some_and(|(c, d)| (0..=STEP).contains(&c) && d.abs() <= STEP),
        _ => false,
    }
}

/// $\forall n\ L(n)=R(n)$ の真偽と、偽なら違う番号・使った考え方の注
pub(super) fn decide(f: &Formula, params: &Params) -> Option<(bool, Option<(String, i64)>, &'static str)> {
    let Formula::Quant { exists: false, var, range, body } = f else { return None };
    let from = first(range.as_deref())?;
    // 割り切る m ∣ E は、E mod m = 0 ∧ 1 ≤ m で届く
    let plain = |f: &&Formula| !matches!(f, Formula::Chain(c) if c.exprs.windows(2).zip(&c.rels).all(|(w, r)| matches!((w, r), ([Expr::Num(a), Expr::Num(b)], Rel::Le) if a <= b)));
    let body = match &**body {
        Formula::And(v) => match v.iter().filter(plain).collect::<Vec<_>>().as_slice() {
            [one] => *one,
            _ => return None,
        },
        f => f,
    };
    let Formula::Chain(c) = body else { return None };
    if c.exprs.len() < 2 || c.rels.iter().any(|r| *r != Rel::Eq) || params.contains_key(var) {
        return None;
    }
    let sides: Vec<Expr> = c.exprs.iter().map(super::induction::opened).collect();
    if let [Expr::Call(crate::functions::Func::Mod, v), Expr::Num(r)] = sides.as_slice() {
        let [e, Expr::Num(m)] = v.as_slice() else { return None };
        if m.fract() != 0.0 || !(2.0..=1000.0).contains(m) || r.fract() != 0.0 {
            return None;
        }
        let s = System::new(&[e], params)?;
        return Some(match divides(&s, e, *m as i64, *r as i64, var, from)? {
            Some(k) => (false, Some((var.clone(), k)), CYCLE),
            None => (true, None, CYCLE),
        });
    }
    let mut why = LINEAR;
    for w in sides.windows(2) {
        let s = System::new(&[&w[0], &w[1]], params)?;
        if let Some(found) = linear(&s, &w[0], &w[1], var, from) {
            if let Some(k) = found {
                return Some((false, Some((var.clone(), k)), LINEAR));
            }
        } else if periodic(&s, &w[0], &w[1], var, from)? {
            why = PERIODIC;
        } else {
            return None;
        }
    }
    Some((true, None, why))
}

/// 線形の漸化式の数列どうしの等式: `Some(None)` なら真、`Some(Some(k))` なら番号 k で違う
fn linear(s: &System, a: &Expr, b: &Expr, n: &str, from: i64) -> Option<Option<i64>> {
    let (states, back) = s.states()?;
    let need = s.order(a, n, states)? + s.order(b, n, states)?;
    if need > MOST {
        return None;
    }
    // 初めの項・別に決めた項を過ぎて、漸化式だけで進む番号から、need 個
    let start = from.max(s.pinned() + 1) + back + STEP;
    for k in from..start + need as i64 {
        if s.value(a, n, k)? != s.value(b, n, k)? {
            return Some(Some(k));
        }
    }
    Some(None)
}

/// $a_{n+p}=a_n$ を、続いた項が同じ値に戻ることで
fn periodic(s: &System, a: &Expr, b: &Expr, n: &str, from: i64) -> Option<bool> {
    let term = |e: &Expr| if let Expr::Index { name, index: i } = e { index(i, n).filter(|(c, _)| *c == 1).map(|(_, d)| (name.clone(), d)) } else { None };
    let ((p, i), (q, j)) = (term(a)?, term(b)?);
    if p != q || i == j || s.rules.len() != 1 {
        return None;
    }
    let r = s.rules.get(&p)?;
    // 番号を直に使わず、前の項だけを使うか
    let far = std::cell::Cell::new(Some(0i64));
    let rest = r.body.rewrite(&|x| {
        let Expr::Index { index: i, .. } = x else { return None };
        let back = index(i, &r.var).filter(|(c, d)| *c == 1 && *d < r.left).map(|(_, d)| r.left - d);
        far.set(far.get().zip(back).map(|(a, b)| a.max(b)));
        Some(Expr::Num(0.0))
    });
    let back = far.get().filter(|b| *b > 0)?;
    if rest.uses_var(&r.var) {
        return None;
    }
    let (low, high) = (i.min(j), i.max(j));
    // 別に決めた項を過ぎてから比べる。それより前は 1 つずつ
    let start = (from + low).max(s.pinned() - back + 1);
    let same = |k: i64| Some(s.term(&p, k)? == s.term(&p, k + high - low)?);
    for k in from + low..start + back {
        if !same(k)? {
            return Some(false);
        }
    }
    Some(true)
}
