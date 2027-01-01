//! 有限個の点に決まる集合の、点の並び（$|S|$・冪集合・$=$ が使う）。式の形のまま調べるので、丸めた値の近さで数を間違えない。
//!
//! - 並べた集合の ∪・∩・∖・△・直積・像。∩ と ∖ は、片方が並べられれば、その要素がもう片方に入るかを 1 つずつ決める
//! - 内包 {式 ∣ 条件}: 並べた集合の中を動く文字（$a\in\{1,2,3\}$・$(a,b)\in D^2$）の組を全部作り、残りの条件が成り立つ組の式の値を並べる。
//!   ほかの文字は、整数で範囲が限られていれば、組ごとに整数の点を調べる（$\{(a,k)\mid a\in A,\ k\in\mathbb Z,\ 0\le k<a\}$）
//! - 所属と条件の真偽は [`crate::belongs`]（正確に決まったものだけ）。1 つでも決まらなければ、全体を None（個数を言わない）

use super::super::setmath::Num;
use crate::belongs::Answer;
use crate::eval::Params;
use crate::parser::{Expr, Formula, SetE};

/// 定義・入れ子の深さ
const DEEP: usize = 24;
/// 組を調べる時間 [ms]（時間を固定したテストでは組の数）
const TIME: f64 = 1500.0;
const STEPS: usize = 20_000;

type Points = Vec<Vec<Num>>;

/// 集合の点の全部（重なりは残る）。有限個と分からない・決まらない所があれば None
pub(super) fn points(s: &SetE, params: &Params) -> Option<Points> {
    // 1 行を読む間に、同じ集合を何度も聞かれる（2^20 組を調べる集合で、聞かれるたびに 1.5 秒）
    let key = crate::timing::digest(&[&s, params, &crate::mesh::fixed_timing(), &crate::expand::current_defs()]);
    if let Some(old) = LISTED.with(|l| l.borrow().iter().find(|x| x.0 == key).map(|x| x.1.clone())) {
        // 使った定義・スライダー（変わったら、行を計算し直す）
        old.1.iter().for_each(|n| crate::expand::note_used(n));
        crate::expand::note_params(&old.2);
        return old.0;
    }
    let (out, used, sliders) = crate::expand::recorded(|| Lister { params, until: crate::timing::now_ms() + TIME, steps: 0 }.set(s, 0));
    LISTED.with(|l| {
        let mut l = l.borrow_mut();
        if l.len() >= KEPT {
            l.remove(0);
        }
        l.push((key, (out.clone(), used, sliders)));
    });
    out
}

type Listed = (Option<Points>, Vec<String>, Vec<String>);

/// 覚えておく集合の数
const KEPT: usize = 8;

thread_local! {
    /// 集合（と定義・スライダーの値）の鍵 → 並べた点と、使った定義・スライダー
    static LISTED: std::cell::RefCell<Vec<(String, Listed)>> = const { std::cell::RefCell::new(Vec::new()) };
}

/// 数直線の区間と交わる整数 ℤ ∩ [2, 9] など、∩ の片方が整数の集合のときの、整数の条件の集合
fn whole_inside(a: &SetE, b: &SetE) -> Option<SetE> {
    let (numbers, other) = match (a, b) {
        (SetE::Numbers('ℤ' | 'ℕ'), s) => (a, s),
        (s, SetE::Numbers('ℤ' | 'ℕ')) => (b, s),
        _ => return None,
    };
    let v = Expr::Var("#whole".into());
    Some(SetE::Builder { point: v.clone(), cond: Box::new(Formula::And(vec![Formula::In(v.clone(), numbers.clone()), Formula::In(v, other.clone())])) })
}

fn expr_of(p: &[Num]) -> Expr {
    if let [v] = p { v.expr() } else { Expr::Tuple(p.iter().map(Num::expr).collect()) }
}

struct Lister<'a> {
    params: &'a Params,
    until: f64,
    steps: usize,
}

/// 組を 1 つずつ調べる数の限り（1 組に 20 マイクロ秒より長くかかるので、[`TIME`] の間に終わらない）
const MANY: f64 = 100_000.0;

/// 並べて書いた集合の直積の点の数（書いてある数だけ。分からないものは 1）
fn written_size(s: &SetE, depth: usize) -> f64 {
    match s {
        SetE::Finite(v) => v.len() as f64,
        SetE::Product(p) => p.iter().map(|s| written_size(s, depth)).product(),
        SetE::Named(n) if depth < DEEP => crate::expand::set_def(n).map_or(1.0, |s| written_size(&s, depth + 1)),
        _ => 1.0,
    }
}

impl Lister<'_> {
    /// 時間切れなら None
    fn step(&mut self) -> Option<()> {
        self.steps += 1;
        let late = if crate::mesh::fixed_timing() { self.steps > STEPS } else { self.steps % 64 == 0 && crate::timing::now_ms() > self.until };
        if late {
            crate::timing::note_cut();
        }
        (!late).then_some(())
    }

    fn inside(&mut self, p: &Expr, s: &SetE) -> Option<bool> {
        self.step()?;
        match crate::claim::line::belongs(p, s, self.params)? {
            (Answer::Yes, false) => Some(true),
            (Answer::No, false) => Some(false),
            _ => None,
        }
    }

    /// 文字の残っていない条件の真偽
    fn holds(&mut self, f: &Formula) -> Option<bool> {
        let k = Expr::Var("#one".into());
        self.inside(&Expr::Num(0.0), &SetE::Builder { point: k, cond: Box::new(f.clone()) })
    }

    fn kept(&mut self, list: Points, s: &SetE, want: bool) -> Option<Points> {
        let mut out = Vec::new();
        for p in list {
            if self.inside(&expr_of(&p), s)? == want {
                out.push(p);
            }
        }
        Some(out)
    }

    fn set(&mut self, s: &SetE, depth: usize) -> Option<Points> {
        if depth > DEEP {
            return None;
        }
        let s = &super::super::measure::opened(&super::super::terms::open(s.clone()), self.params);
        match s {
            SetE::Empty => Some(Vec::new()),
            SetE::Named(n) => self.set(&crate::expand::set_def(n)?, depth + 1),
            SetE::Finite(_) => super::super::setmath::points(s),
            SetE::Union(a, b) => {
                let mut v = self.set(a, depth + 1)?;
                v.extend(self.set(b, depth + 1)?);
                Some(v)
            }
            SetE::Inter(a, b) => {
                if let Some(v) = self.set(a, depth + 1) {
                    return self.kept(v, b, true);
                }
                if let Some(v) = self.set(b, depth + 1) {
                    return self.kept(v, a, true);
                }
                self.set(&whole_inside(a, b)?, depth + 1)
            }
            SetE::Diff(a, b) => {
                let v = self.set(a, depth + 1)?;
                self.kept(v, b, false)
            }
            SetE::SymDiff(a, b) => {
                let (x, y) = (self.set(a, depth + 1)?, self.set(b, depth + 1)?);
                let mut v = self.kept(x, b, false)?;
                v.extend(self.kept(y, a, false)?);
                Some(v)
            }
            SetE::Product(parts) => {
                let mut out: Points = vec![Vec::new()];
                for p in parts {
                    let v = self.set(p, depth + 1)?;
                    let mut next = Vec::with_capacity(out.len() * v.len());
                    for a in &out {
                        for b in &v {
                            self.step()?;
                            next.push(a.iter().chain(b).cloned().collect());
                        }
                    }
                    out = next;
                }
                Some(out)
            }
            SetE::Image(f, a) => {
                let v = self.set(a, depth + 1)?;
                v.iter().map(|p| self.value(&Expr::Apply { name: f.clone(), primes: 0, args: p.iter().map(Num::expr).collect() })).collect()
            }
            SetE::Interval { .. } => super::super::setmath::segments(s)?.iter().map(|g| g.as_point().map(|v| vec![v.clone()])).collect(),
            SetE::Builder { point, cond } => self.builder(point, cond, depth),
            _ => None,
        }
    }

    /// 文字の残っていない式の、点の成分
    fn value(&mut self, e: &Expr) -> Option<Vec<Num>> {
        self.step()?;
        let e = crate::expand::expand(e, self.params).ok()?;
        crate::logic::components(&e).iter().map(super::super::setmath::number).collect()
    }

    fn builder(&mut self, point: &Expr, cond: &Formula, depth: usize) -> Option<Points> {
        let mut parts = Vec::new();
        crate::relation::conjuncts(cond, &mut parts);
        let names = crate::bound::names(point, cond, &|n| crate::expand::is_slider(n) || crate::expand::is_defined(n));
        // 並べた集合の中を動く文字と、その値の組
        let mut taken: Vec<String> = Vec::new();
        let mut rows: Vec<Vec<Expr>> = vec![Vec::new()];
        let mut rest = Vec::new();
        // 1 組ずつ条件を調べても時間の中に終わらない数なら、始めから並べない（{0,1}^20 の 100 万組。ほかの道が並べずに数える）
        let many = |f: &Formula| matches!(f, Formula::In(_, s) if written_size(s, 0) > MANY);
        if parts.len() > 1 && parts.iter().any(many) {
            return None;
        }
        for f in parts {
            let found = match &f {
                Formula::In(p, s) => match crate::bound::distinct_names(p) {
                    Some(vars) if vars.iter().all(|v| names.iter().any(|n| n == v) && !taken.iter().any(|t| t == v)) => {
                        let vars: Vec<String> = vars.into_iter().map(String::from).collect();
                        self.set(s, depth + 1).filter(|l| l.iter().all(|p| p.len() == vars.len())).map(|l| (vars, l))
                    }
                    _ => None,
                },
                _ => None,
            };
            let Some((vars, list)) = found else {
                rest.push(f);
                continue;
            };
            let mut next = Vec::with_capacity(rows.len() * list.len());
            for r in &rows {
                for p in &list {
                    self.step()?;
                    next.push(r.iter().cloned().chain(p.iter().map(Num::expr)).collect());
                }
            }
            rows = next;
            taken.extend(vars);
        }
        let open: Vec<String> = names.iter().filter(|n| !taken.contains(n)).cloned().collect();
        if taken.is_empty() && open.is_empty() {
            return None;
        }
        let rest = Formula::And(rest);
        let mut out = Vec::new();
        for r in &rows {
            let put = |n: &str| taken.iter().position(|t| t == n).map(|k| r[k].clone());
            let (at, left) = (point.substitute(&put), crate::logic::substitute(&rest, &put));
            if open.is_empty() {
                if self.holds(&left)? {
                    out.push(self.value(&at)?);
                }
                continue;
            }
            for v in super::integers(&left, &open)? {
                let put = |n: &str| open.iter().position(|t| t == n).map(|k| Expr::Num(v[k]));
                out.push(self.value(&at.substitute(&put))?);
            }
        }
        Some(out)
    }
}
