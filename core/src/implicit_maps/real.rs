//! 数から数への写像（文書 36 の RG5）: 条件 φ(x, y) を y について解き、値が 1 つか・どこにあるかを、式と文の判定で決める。
//!
//! 1. 条件を「または」で分け、かたまりごとに等式を 1 つ選んで y について解く（[`crate::solve::isolate`]・2 次式）。解けた枝は、残りの条件の
//!    y に入れて、成り立たない枝・重なる枝を落とす（[`always`]。文の判定 `judge` で確かなものだけ）
//! 2. 式で解けない等式 $F(x,y)=0$ は、$F_y$ の符号が変わらないこと（1 次式・$y^3+y$・$y+e^y$・$\ln y+y$）と、$y$ の端での $F$ の極限から、
//!    ちょうど 1 つか・値のある $x$ を決める（[`monotone`]）。値は根の節で、点ごとに数で求める
//! 3. どちらでも決まらなければ、$\forall x\exists y\,\varphi$ と $\forall x\forall y\forall z(\varphi(x,y)\land\varphi(x,z)\Rightarrow y=z)$ を文の判定へ
//!
//! 標本の点は、2 つ以上ある例・無い例を見せるのにだけ使う。標本だけで「1 つ」とは言わない

use super::text::{bin, chain, num, var};
use super::Map;
use crate::eval::{as_real, Params, Program};
use crate::exact::limit::{self, Lim};
use crate::functions::Func;
use crate::judge::{self, Given};
use crate::logic::{Lit, Op};
use crate::parser::{BinOp, Expr, Formula, Rel};
use crate::relation::implicit;
use crate::solve::{Coef, RootCond};

/// 値の枝 1 つ
#[derive(Debug, Clone)]
pub(super) struct Branch {
    pub value: Expr,
    /// この枝が答えになる条件（引数だけの式）
    pub guards: Vec<Formula>,
    /// 式で解けず、数で求める枝か
    pub numeric: bool,
}

/// 調べた答え
#[derive(Debug, Clone, Default)]
pub(super) struct Found {
    /// 値が 2 つ以上にはならないか（決められなければ None）
    pub single: Option<bool>,
    /// どの引数にも値があるか
    pub everywhere: Option<bool>,
    /// 値のある所（分かっていて、全部でないとき）
    pub domain: Option<Formula>,
    /// 値が 2 つ以上ある例・無い例
    pub many: Option<(Vec<Expr>, Vec<Given>)>,
    pub none: Option<Vec<Expr>>,
    /// 値の枝の全部（解き切れなければ None）
    pub branches: Option<Vec<Branch>>,
}

/// かたまり 1 つの答え
struct Part {
    branches: Vec<Branch>,
    single: Option<bool>,
    everywhere: Option<bool>,
}

/// `light`: 式と傾きだけで決め、重い文の判定は使わない（足す条件のボタンを探すとき）
pub(super) fn decide(map: &Map, f: &Formula, params: &Params, light: bool) -> Found {
    let ask = Ask { args: &map.args, value: &map.value, params };
    let letters: Vec<String> = map.args.iter().chain([&map.value]).cloned().collect();
    let lookup = |n: &str| crate::expand::set_def(n);
    let open = if judge::quantified(f) { judge::regions::exact(f, params, &lookup, &letters) } else { Some(f.clone()) };
    let clauses = open.and_then(|g| crate::logic::clauses(&g, &letters, &lookup).ok());
    let parts: Option<Vec<Part>> = clauses.and_then(|v| v.iter().map(|c| ask.part(c)).collect());
    let mut out = match parts {
        Some(p) => ask.joined(p),
        None => Found::default(),
    };
    if light {
        return out;
    }
    let quant = |exists: bool, v: &str, body: Formula| Formula::Quant { exists, var: v.into(), range: None, body: Box::new(body) };
    if out.single.is_none() {
        let (a, b) = (format!("{}′", map.value), format!("{}″", map.value));
        let at = |n: &str| crate::logic::substitute(f, &|v| (v == map.value).then(|| var(n)));
        let same = Formula::Implies(Box::new(Formula::And(vec![at(&a), at(&b)])), Box::new(chain(var(&a), Rel::Eq, var(&b))));
        out.many = ask.several(f, out.branches.as_deref());
        out.single = if out.many.is_some() { Some(false) } else { judge::truth(&ask.all(quant(false, &a, quant(false, &b, same))), params) };
    }
    if out.everywhere.is_none() && out.single != Some(false) {
        let some = quant(true, &map.value, f.clone());
        out.everywhere = judge::truth(&ask.all(some.clone()), params);
        if out.everywhere == Some(false) && out.domain.is_none() {
            out.domain = judge::regions::exact(&some, params, &lookup, &map.args);
        }
    }
    if out.everywhere == Some(false) {
        out.none = ask.empty(f, out.domain.as_ref());
    }
    out
}

/// 調べる相手
struct Ask<'a> {
    args: &'a [String],
    value: &'a str,
    params: &'a Params,
}

/// y を探す範囲の端（値・含むか）と、書いてある端の式（π など）
#[derive(Debug, Clone)]
struct Range {
    lo: (f64, bool),
    hi: (f64, bool),
    ends: [Expr; 2],
}

impl Ask<'_> {
    /// 引数の全部についての ∀
    fn all(&self, body: Formula) -> Formula {
        self.args.iter().rev().fold(body, |b, a| Formula::Quant { exists: false, var: a.clone(), range: None, body: Box::new(b) })
    }

    /// `given` が成り立てば、いつも `then` か（確かなときだけ真）
    fn always(&self, given: &[Formula], then: Formula) -> bool {
        let f = if given.is_empty() { then } else { Formula::Implies(Box::new(Formula::And(given.to_vec())), Box::new(then)) };
        judge::holds(&self.all(f), self.params) == Some(true)
    }

    fn never(&self, given: &[Formula]) -> bool {
        !given.is_empty() && judge::holds(&self.all(Formula::Not(Box::new(Formula::And(given.to_vec())))), self.params) == Some(true)
    }

    /// かたまり 1 つを解く
    fn part(&self, clause: &[Lit]) -> Option<Part> {
        let lits: Vec<Lit> = clause.iter().map(|l| Some(Lit { l: self.opened(&l.l)?, op: l.op, r: self.opened(&l.r)? })).collect::<Option<_>>()?;
        let uses = |l: &Lit| l.l.uses_var(self.value) || l.r.uses_var(self.value);
        let guards: Vec<Formula> = lits.iter().filter(|l| !uses(l)).map(formula).collect();
        if self.never(&guards) {
            return Some(Part { branches: Vec::new(), single: Some(true), everywhere: Some(false) });
        }
        let equations: Vec<usize> = (0..lits.len()).filter(|&k| lits[k].op == Op::Eq && uses(&lits[k])).collect();
        for &k in &equations {
            let Some(roots) = self.solved(&lits[k]) else { continue };
            let mut out = Vec::new();
            for (value, mut natural) in roots {
                // 値の式そのものに値のある所（分からない関数があれば、この道では決めない）
                for g in self.defined(&value)? {
                    if !natural.contains(&g) {
                        natural.push(g);
                    }
                }
                let at = |e: &Expr| e.substitute(&|n| (n == self.value).then(|| value.clone()));
                let mut all = natural;
                all.extend(guards.iter().cloned());
                all.extend((0..lits.len()).filter(|&j| j != k && uses(&lits[j])).map(|j| formula(&Lit { l: at(&lits[j].l), op: lits[j].op, r: at(&lits[j].r) })));
                out.push(Branch { value, guards: all, numeric: false });
            }
            return Some(Part { branches: out, single: None, everywhere: None });
        }
        // 式で解けない: 等式が 1 つで、残りの y の条件が数の端だけなら、数で求める
        let [k] = equations[..] else { return None };
        let mut range = Range { lo: (f64::NEG_INFINITY, false), hi: (f64::INFINITY, false), ends: [num(f64::NEG_INFINITY), num(f64::INFINITY)] };
        for l in lits.iter().enumerate().filter(|(j, l)| *j != k && uses(l)).map(|x| x.1) {
            self.narrow(l, &mut range)?;
        }
        let g = bin(BinOp::Sub, lits[k].l.clone(), lits[k].r.clone());
        let found = self.monotone(&g, &guards, range.clone());
        let (defined, conds) = match &found {
            Some(m) => (m.range.clone(), m.conds.clone()),
            None => (range, None),
        };
        let mut all = guards.clone();
        all.extend(conds.iter().flatten().cloned());
        let hidden = |n: &str| (n == self.value).then(|| var(implicit::VAR));
        let value = Expr::Binder { op: implicit::OP.into(), var: implicit::VAR.into(), args: vec![num(defined.lo.0), num(defined.hi.0)], body: Box::new(g.substitute(&hidden)) };
        let single = found.is_some().then_some(true);
        let everywhere = conds.map(|c| guards.is_empty() && (c.is_empty() || self.always(&[], Formula::And(c)))).filter(|t| *t || single.is_some());
        Some(Part { branches: vec![Branch { value, guards: all, numeric: true }], single, everywhere })
    }

    /// 積分・和などの残る式は、厳密値の道で計算できれば、その式（$\int_0^y(1+t^2)dt=y+\frac{y^3}3$）
    fn opened(&self, e: &Expr) -> Option<Expr> {
        let e = &super::text::integrated(e, self.params);
        if super::text::plain(e).is_none() {
            let names: Vec<String> = self.args.iter().cloned().chain([self.value.to_string()]).collect();
            let made = super::text::engine(e, &names, self.params).and_then(|t| crate::parser::parse(&t).ok()).and_then(|e| super::text::open(&e, self.params).ok());
            if let Some(e) = made.filter(|e| super::text::plain(e).is_some()) {
                return Some(e);
            }
        }
        super::text::open(e, self.params).ok()
    }

    /// 式に実数の値がある条件（引数だけの式）。値のない所の分からない関数があれば None
    fn defined(&self, e: &Expr) -> Option<Vec<Formula>> {
        let mut out = Vec::new();
        domain(e, self.params, &mut out)?;
        Some(out)
    }

    /// $y\ge c$ の形の条件で、範囲を狭める（ほかの形なら None）
    fn narrow(&self, l: &Lit, range: &mut Range) -> Option<()> {
        let is = |e: &Expr| matches!(e, Expr::Var(v) if v == self.value);
        let (at, below) = if is(&l.l) { (&l.r, false) } else if is(&l.r) { (&l.l, true) } else { return None };
        let c = self.number(at)?;
        let closed = l.op == Op::Le;
        if !matches!(l.op, Op::Lt | Op::Le) {
            return None;
        }
        if below {
            if c > range.lo.0 || c == range.lo.0 && !closed {
                range.lo = (c, closed);
                range.ends[0] = at.clone();
            }
        } else if c < range.hi.0 || c == range.hi.0 && !closed {
            range.hi = (c, closed);
            range.ends[1] = at.clone();
        }
        Some(())
    }

    /// 引数を使わない式の値
    fn number(&self, e: &Expr) -> Option<f64> {
        let p = Program::compile_with(e, &[], self.params).ok()?;
        let mut out = [num_complex::Complex64::new(0.0, 0.0)];
        p.eval_batch(&[], &mut out);
        Some(as_real(out[0])).filter(|v| v.is_finite())
    }

    /// 等式を y について式で解いた枝（値と、本物になる条件）。どの y でもよい枝・解けない形なら None
    fn solved(&self, l: &Lit) -> Option<Vec<(Expr, Vec<Formula>)>> {
        let (a, b) = (l.l.uses_var(self.value), l.r.uses_var(self.value));
        let zero = || num(0.0);
        let g = bin(BinOp::Sub, l.l.clone(), l.r.clone());
        let found = match (a, b) {
            (true, false) => crate::solve::isolate(&l.l, l.r.clone(), self.value, self.params),
            (false, true) => crate::solve::isolate(&l.r, l.l.clone(), self.value, self.params),
            _ => None,
        };
        let cond = |(e, c): &(Expr, RootCond)| match c {
            RootCond::Ge0 => chain(e.clone(), Rel::Ge, zero()),
            RootCond::Gt0 => chain(e.clone(), Rel::Gt, zero()),
            RootCond::Eq0 => chain(e.clone(), Rel::Eq, zero()),
            RootCond::Ne0 => Formula::Ne(e.clone(), zero()),
        };
        if let Some(roots) = found {
            let mut out = Vec::new();
            for r in roots {
                let conds: Vec<Formula> = r.conds.iter().map(cond).collect();
                match r.value {
                    Some(v) => out.push((v, conds)),
                    None if self.never(&conds) => {}
                    None => return None,
                }
            }
            return Some(out);
        }
        self.quadratic(&g)
    }

    /// 2 次までの式 $ay^2+by+c$
    fn quadratic(&self, g: &Expr) -> Option<Vec<(Expr, Vec<Formula>)>> {
        let names: Vec<&str> = self.args.iter().map(String::as_str).chain([self.value]).collect();
        let (a, b, c, _, _) = crate::solve::quadratic(g, self.value, &names, self.params)?;
        let y = || var(self.value);
        // 係数を数で見つけたので、式として等しいことを確かめる
        let square = bin(BinOp::Mul, a.clone(), bin(BinOp::Pow, y(), num(2.0)));
        let whole = bin(BinOp::Add, bin(BinOp::Add, square, bin(BinOp::Mul, b.clone(), y())), c.clone());
        let same = Formula::Quant { exists: false, var: self.value.into(), range: None, body: Box::new(chain(g.clone(), Rel::Eq, whole)) };
        if !self.always(&[], same) {
            return None;
        }
        let zero = |e: &Expr| chain(e.clone(), Rel::Eq, num(0.0));
        let nonzero = |e: &Expr| Formula::Ne(e.clone(), num(0.0));
        let kind = |e: &Expr| crate::solve::coefficient(e, self.params);
        let mut out = Vec::new();
        if kind(&a) != Coef::NonZero {
            // 1 次の所
            let on: Vec<Formula> = if kind(&a) == Coef::Zero { Vec::new() } else { vec![zero(&a)] };
            if kind(&b) != Coef::Zero {
                let mut conds = on.clone();
                if kind(&b) != Coef::NonZero {
                    conds.push(nonzero(&b));
                }
                out.push((bin(BinOp::Div, Expr::Neg(Box::new(c.clone())), b.clone()), conds));
            }
            if kind(&b) != Coef::NonZero {
                let mut free = on;
                free.extend([zero(&b), zero(&c)]);
                if !self.never(&free) {
                    return None;
                }
            }
        }
        if kind(&a) != Coef::Zero {
            let disc = bin(BinOp::Sub, bin(BinOp::Pow, b.clone(), num(2.0)), bin(BinOp::Mul, bin(BinOp::Mul, num(4.0), a.clone()), c));
            let mut conds = vec![chain(disc.clone(), Rel::Ge, num(0.0))];
            if kind(&a) != Coef::NonZero {
                conds.push(nonzero(&a));
            }
            let root = Expr::Call(Func::Sqrt, vec![disc]);
            for op in [BinOp::Add, BinOp::Sub] {
                let top = bin(op, Expr::Neg(Box::new(b.clone())), root.clone());
                out.push((bin(BinOp::Div, top, bin(BinOp::Mul, num(2.0), a.clone())), conds.clone()));
            }
        }
        Some(out)
    }

    /// かたまりの答えを合わせる
    fn joined(&self, parts: Vec<Part>) -> Found {
        let one = parts.len() == 1;
        let known = one.then(|| (parts[0].single, parts[0].everywhere));
        let numeric = parts.iter().any(|p| p.branches.iter().any(|b| b.numeric));
        // かたまりの中で 1 つと分からない数の枝が、ほかの枝と並ぶと、数えられない
        let loose = !one && parts.iter().any(|p| p.single.is_none() && p.branches.iter().any(|b| b.numeric));
        let mut all: Vec<Branch> = Vec::new();
        for mut b in parts.into_iter().flat_map(|p| p.branches) {
            if self.never(&b.guards) {
                continue;
            }
            // ほかの条件から出る条件は、書かない
            if !b.numeric {
                let mut k = b.guards.len();
                while k > 0 {
                    k -= 1;
                    let mut rest = b.guards.clone();
                    let g = rest.remove(k);
                    if self.always(&rest, g) {
                        b.guards = rest;
                    }
                }
            }
            all.push(b);
        }
        let equal = |a: &Branch, b: &Branch| chain(a.value.clone(), Rel::Eq, b.value.clone());
        // 前の枝に含まれる枝を落とす
        let mut k = 0;
        while k < all.len() {
            let covered = (0..all.len()).any(|j| {
                j != k && !all[j].numeric && !all[k].numeric && {
                    let mut then = all[j].guards.clone();
                    then.push(equal(&all[j], &all[k]));
                    self.always(&all[k].guards, Formula::And(then))
                }
            });
            if covered { drop(all.remove(k)) } else { k += 1 }
        }
        let mut out = Found::default();
        let apart = |a: &Branch, b: &Branch| {
            let both: Vec<Formula> = a.guards.iter().chain(&b.guards).cloned().collect();
            self.never(&both) || !a.numeric && !b.numeric && self.always(&both, equal(a, b))
        };
        out.single = if numeric && one { known.and_then(|k| k.0) } else if loose { None } else { (0..all.len()).all(|j| (0..j).all(|i| apart(&all[i], &all[j]))).then_some(true) };
        let sure = !numeric || known.is_some_and(|k| k.1.is_some());
        if sure {
            let whole = Formula::Or(all.iter().map(|b| if b.guards.is_empty() { Formula::True } else { Formula::And(b.guards.clone()) }).collect());
            let everywhere = all.iter().any(|b| b.guards.is_empty()) || !all.is_empty() && self.always(&[], whole.clone());
            if everywhere {
                out.everywhere = Some(true);
            } else {
                out.domain = Some(whole);
            }
        }
        out.branches = Some(all);
        out
    }

    /// 見せる例に使う引数
    fn samples(&self) -> Vec<Vec<Expr>> {
        let half = bin(BinOp::Div, num(1.0), num(2.0));
        let one: Vec<Expr> = match self.args.len() {
            1 => [4.0, 1.0, 2.0, 0.0, -1.0, 3.0, -4.0, 9.0, -2.0, 10.0].into_iter().map(num).chain([half]).collect(),
            2 => [1.0, 2.0, 0.0, -1.0, 4.0, 3.0].into_iter().map(num).collect(),
            _ => [1.0, 2.0, 0.0, -1.0].into_iter().map(num).collect(),
        };
        self.args.iter().fold(vec![Vec::new()], |rows, _| rows.into_iter().flat_map(|r| one.iter().map(move |v| [r.clone(), vec![v.clone()]].concat())).collect())
    }

    fn at(&self, f: &Formula, x: &[Expr]) -> Formula {
        crate::logic::substitute(f, &|n| self.args.iter().position(|a| a == n).map(|k| x[k].clone()))
    }

    /// 値が 2 つ以上ある引数の例
    fn several(&self, f: &Formula, branches: Option<&[Branch]>) -> Option<(Vec<Expr>, Vec<Given>)> {
        let samples = self.samples();
        if let Some(bs) = branches.filter(|b| b.iter().all(|b| !b.numeric)) {
            if bs.len() < 2 {
                return None;
            }
            return samples.into_iter().find_map(|x| {
                let mut found: Vec<(f64, Expr)> = Vec::new();
                for b in bs {
                    if b.guards.iter().all(|g| judge::holds(&self.at(g, &x), self.params) == Some(true)) {
                        let v = b.value.substitute(&|n| self.args.iter().position(|a| a == n).map(|k| x[k].clone()));
                        let near = self.number(&v)?;
                        if found.iter().all(|(w, _)| (w - near).abs() > 1e-9 * (1.0 + near.abs())) {
                            found.push((near, v));
                        }
                    }
                }
                found.sort_by(|a, b| a.0.total_cmp(&b.0));
                (found.len() > 1).then(|| (x, found.into_iter().map(|v| Given::Exact(v.1)).collect()))
            });
        }
        samples.into_iter().take(12).find_map(|x| self.roots(f, &x).filter(|v| v.len() > 1).map(|v| (x, v)))
    }

    /// 引数を決めたときの、数で見つけた値（等式の符号の変わる所）。大小の条件も数で見る
    fn roots(&self, f: &Formula, x: &[Expr]) -> Option<Vec<Given>> {
        let g = self.at(f, x);
        let near = Cutter::new(&g, &[], self.value, self.params, [-10.0, 10.0])?.at(&[]);
        // 分数で書ける値は、条件に入れて確かめる
        let exact = |v: f64| {
            let simple = (1..=12).map(f64::from).find_map(|q| {
                let p = (v * q).round();
                ((p / q - v).abs() <= 4.0 * f64::EPSILON * (1.0 + v.abs())).then(|| if q == 1.0 { num(p) } else { bin(BinOp::Div, num(p), num(q)) })
            })?;
            let at = crate::logic::substitute(&g, &|n| (n == self.value).then(|| simple.clone()));
            (judge::holds(&at, self.params) == Some(true)).then_some(simple)
        };
        // どの y でもよい
        let near = if near.len() > 100 { vec![0.0, 1.0, 2.0] } else { near };
        // 周期のある条件は、限りなくある根のうち 0 に近いものだけ
        let few = near.iter().filter(|v| v.abs() <= 10.0).count();
        let near: Vec<f64> = if near.len() > 6 && few > 1 { near.into_iter().filter(|v| v.abs() <= 10.0).collect() } else { near };
        Some(near.into_iter().map(|v| exact(v).map_or(Given::Near(v), Given::Exact)).collect())
    }

    /// 値の無い引数の例
    fn empty(&self, f: &Formula, domain: Option<&Formula>) -> Option<Vec<Expr>> {
        self.samples().into_iter().take(40).find(|x| match domain {
            Some(d) => judge::holds(&self.at(d, x), self.params) == Some(false),
            None => {
                let some = Formula::Quant { exists: true, var: self.value.into(), range: None, body: Box::new(self.at(f, x)) };
                judge::holds(&some, self.params) == Some(false)
            }
        })
    }
}

/// 引数を決めたときの値の候補。枝が式で解ければその式の値、解けなければ数で探す
pub(super) fn values(map: &Map, f: &Formula, x: &[Expr], params: &Params) -> Option<Vec<Given>> {
    let ask = Ask { args: &[], value: &map.value, params };
    let g = crate::logic::substitute(f, &|n| map.args.iter().position(|a| a == n).map(|k| x[k].clone()));
    let lookup = |n: &str| crate::expand::set_def(n);
    let clauses = crate::logic::clauses(&g, std::slice::from_ref(&map.value), &lookup).ok();
    let solved = clauses.and_then(|v| v.iter().map(|c| ask.part(c)).collect::<Option<Vec<Part>>>()).map(|p| ask.joined(p)).and_then(|f| f.branches);
    if let Some(b) = solved.filter(|b| b.iter().all(|b| !b.numeric)) {
        let mut out: Vec<(f64, Expr)> = Vec::new();
        for b in b {
            if b.guards.iter().any(|g| judge::truth(g, params) != Some(true)) {
                continue;
            }
            let near = ask.number(&b.value)?;
            if out.iter().all(|(w, _)| (w - near).abs() > 1e-9 * (1.0 + near.abs())) {
                out.push((near, b.value));
            }
        }
        out.sort_by(|a, b| a.0.total_cmp(&b.0));
        return Some(out.into_iter().map(|v| Given::Exact(v.1)).collect());
    }
    roots(map, f, x, params)
}

/// 条件 `a` が成り立てば、いつも `b` か
pub(super) fn follows(map: &Map, a: &Formula, b: &Formula, params: &Params) -> bool {
    Ask { args: &map.args, value: &map.value, params }.always(std::slice::from_ref(a), b.clone())
}

/// 引数を決めたときの値（[`Ask::roots`]）
pub(super) fn roots(map: &Map, f: &Formula, x: &[Expr], params: &Params) -> Option<Vec<Given>> {
    Ask { args: &map.args, value: &map.value, params }.roots(f, x)
}

/// 条件 φ(x, y) の、x を決めたときの y を数で探すもの（等式の符号の変わる所と、残りの条件）
pub(super) struct Cutter {
    /// かたまりごとの、等式と残りの条件
    parts: Vec<(Program, Vec<(Op, Program)>)>,
    grid: Vec<f64>,
}

impl Cutter {
    /// `args`: 決める文字、`y`: 探す文字、`near`: 細かく探す範囲
    pub(super) fn new(f: &Formula, args: &[&str], y: &str, params: &Params, near: [f64; 2]) -> Option<Cutter> {
        let letters: Vec<String> = args.iter().chain([&y]).map(|n| n.to_string()).collect();
        let vars: Vec<&str> = args.iter().copied().chain([y]).collect();
        let clauses = crate::logic::clauses(f, &letters, &|n| crate::expand::set_def(n)).ok()?;
        let program = |l: &Lit| {
            let open = |e: &Expr| super::text::open(e, params).ok();
            Program::compile_with(&bin(BinOp::Sub, open(&l.l)?, open(&l.r)?), &vars, params).ok()
        };
        let parts = clauses
            .iter()
            .map(|c| {
                let k = c.iter().position(|l| l.op == Op::Eq && (l.l.uses_var(y) || l.r.uses_var(y)))?;
                let rest = c.iter().enumerate().filter(|(j, _)| *j != k).map(|(_, l)| Some((l.op, program(l)?))).collect::<Option<_>>()?;
                Some((program(&c[k])?, rest))
            })
            .collect::<Option<_>>()?;
        let mut grid = implicit::scan_points(f64::NEG_INFINITY, f64::INFINITY);
        grid.extend((0..=400).map(|k| near[0] + (near[1] - near[0]) * f64::from(k) / 400.0));
        grid.sort_by(f64::total_cmp);
        grid.dedup();
        Some(Cutter { parts, grid })
    }

    /// 決めた文字が `x` のときの値（小さい順）
    pub(super) fn at(&self, x: &[f64]) -> Vec<f64> {
        let value = |p: &Program, ys: &[f64]| {
            let cols: Vec<Vec<f64>> = x.iter().map(|v| vec![*v; ys.len()]).chain([ys.to_vec()]).collect();
            let refs: Vec<&[f64]> = cols.iter().map(Vec::as_slice).collect();
            let mut out = vec![0.0; ys.len()];
            p.eval_batch_real(&refs, &mut out);
            out
        };
        let one = |p: &Program, y: f64| value(p, &[y])[0];
        let mut out: Vec<f64> = Vec::new();
        for (g, rest) in &self.parts {
            let vs = value(g, &self.grid);
            for k in 0..self.grid.len() {
                let root = if vs[k] == 0.0 {
                    self.grid[k]
                } else if k + 1 < self.grid.len() && vs[k] * vs[k + 1] < 0.0 {
                    let (mut a, mut b) = (self.grid[k], self.grid[k + 1]);
                    let low = vs[k] < 0.0;
                    for _ in 0..200 {
                        let m = 0.5 * (a + b);
                        if m <= a || m >= b {
                            break;
                        }
                        if (one(g, m) < 0.0) == low { a = m } else { b = m }
                    }
                    // 極で符号の変わる所は、根でない
                    // （ちょうど極に着いて値の無いときも）
                    if !(one(g, a).abs() <= 1e-6 * vs[k].abs().max(vs[k + 1].abs())) {
                        continue;
                    }
                    a
                } else {
                    continue;
                };
                let tiny = 1e-9 * (1.0 + root.abs());
                let fits = |op: Op, v: f64| match op {
                    Op::Lt => v < 0.0,
                    Op::Le => v <= tiny,
                    Op::Eq => v.abs() <= tiny,
                    Op::Ne => v.abs() > tiny,
                };
                if rest.iter().all(|(op, p)| fits(*op, one(p, root))) && out.iter().all(|w| (w - root).abs() > tiny) {
                    out.push(root);
                }
            }
        }
        out.sort_by(f64::total_cmp);
        out
    }
}

/// 式 `e` に実数の値がある条件を集める。値のない所の分からない関数があれば None
pub(super) fn domain(e: &Expr, params: &Params, out: &mut Vec<Formula>) -> Option<()> {
    let mut put = |f: Formula| if !out.contains(&f) { out.push(f) };
    let zero = || num(0.0);
    let constant = |e: &Expr| {
        let mut v = Vec::new();
        e.collect_vars(&mut v);
        v.is_empty().then(|| crate::expand::numbers(std::slice::from_ref(e), params)).flatten().map(|v| v[0])
    };
    match e {
        Expr::Num(v) => return v.is_finite().then_some(()),
        Expr::Var(_) | Expr::Const(_) => return Some(()),
        Expr::Neg(a) => return domain(a, params, out),
        Expr::Bin(op, a, b) => {
            match op {
                BinOp::Div if constant(b).is_none_or(|v| v == 0.0) => put(Formula::Ne((**b).clone(), zero())),
                BinOp::Pow => match (constant(b), constant(a)) {
                    (Some(k), _) if k.fract() == 0.0 && k >= 0.0 => {}
                    (Some(k), _) if k.fract() == 0.0 => put(Formula::Ne((**a).clone(), zero())),
                    (Some(k), _) => put(chain((**a).clone(), if k > 0.0 { Rel::Ge } else { Rel::Gt }, zero())),
                    (None, Some(c)) if c > 0.0 => {}
                    (None, _) if matches!(**a, Expr::Const(crate::parser::Constant::E | crate::parser::Constant::Pi)) => {}
                    _ => return None,
                },
                _ => {}
            }
            domain(a, params, out)?;
            return domain(b, params, out);
        }
        Expr::Call(f, args) => {
            let a = args.first()?.clone();
            match f {
                Func::Ln | Func::Log10 => put(chain(a, Rel::Gt, zero())),
                Func::Sqrt => put(chain(a, Rel::Ge, zero())),
                Func::Asin | Func::Acos => {
                    put(chain(a.clone(), Rel::Ge, num(-1.0)));
                    put(chain(a, Rel::Le, num(1.0)));
                }
                Func::Surd => {
                    let n = constant(args.get(1)?)?;
                    if n.fract() != 0.0 || n == 0.0 {
                        return None;
                    }
                    if n.rem_euclid(2.0) == 0.0 {
                        put(chain(a, Rel::Ge, zero()));
                    }
                }
                Func::Sin | Func::Cos | Func::Exp | Func::Atan | Func::Sinh | Func::Cosh | Func::Tanh | Func::Asinh | Func::Abs | Func::Sign | Func::Floor | Func::Ceil | Func::Round | Func::Min | Func::Max | Func::Cbrt => {}
                _ => return None,
            }
            args.iter().try_for_each(|a| domain(a, params, out))
        }
        _ => None,
    }
}

/// 原子を論理式に
fn formula(l: &Lit) -> Formula {
    match l.op {
        Op::Lt => chain(l.l.clone(), Rel::Lt, l.r.clone()),
        Op::Le => chain(l.l.clone(), Rel::Le, l.r.clone()),
        Op::Eq => chain(l.l.clone(), Rel::Eq, l.r.clone()),
        Op::Ne => Formula::Ne(l.l.clone(), l.r.clone()),
    }
}

/// $F$ が $y$ について増えるだけ・減るだけの範囲と、根がある条件
struct Mono {
    range: Range,
    /// 根がある条件（引数だけの式。空ならいつもある）。端での値が分からなければ None
    conds: Option<Vec<Formula>>,
}

impl Ask<'_> {
    /// $F(x,y)=0$ の $y$ が 1 つより多くないことを、$F_y$ の符号から言う。$F$ は、値のある所（1 つの区間）で連続で微分できる形だけ
    fn monotone(&self, g: &Expr, guards: &[Formula], given: Range) -> Option<Mono> {
        let mut range = given.clone();
        let mut nonzero = Vec::new();
        self.regular(g, &mut range, &mut nonzero)?;
        if range.lo.0 >= range.hi.0 {
            return None;
        }
        let y = || var(self.value);
        let mut inside: Vec<Formula> = guards.to_vec();
        if range.lo.0.is_finite() {
            inside.push(chain(y(), Rel::Gt, num(range.lo.0)));
        }
        if range.hi.0.is_finite() {
            inside.push(chain(y(), Rel::Lt, num(range.hi.0)));
        }
        let sure = |then: Formula| {
            let body = if inside.is_empty() { then } else { Formula::Implies(Box::new(Formula::And(inside.clone())), Box::new(then)) };
            let f = self.all(Formula::Quant { exists: false, var: self.value.into(), range: None, body: Box::new(body) });
            judge::holds(&f, self.params) == Some(true)
        };
        // 範囲の端だけで 0 になる $\cos y$ も、中では 0 でない
        let apart = |d: &Expr| matches!(d, Expr::Call(Func::Cos, a) if matches!(&a[0], Expr::Var(_))) && (self.one_sign(d, &range, true) || self.one_sign(d, &range, false));
        if nonzero.iter().any(|d| !apart(d) && !sure(Formula::Ne(d.clone(), num(0.0)))) {
            return None;
        }
        let d = crate::diff::diff(g, self.value).ok()?;
        // 引数によらない傾きは、0 になる点がとびとびなら（0 でない解析関数）、0 を許しても増えるだけ
        let fixed = !self.args.iter().any(|a| d.uses_var(a));
        let moving = fixed && {
            let inner = |t: f64| match (range.lo.0.is_finite(), range.hi.0.is_finite()) {
                (true, true) => range.lo.0 + (range.hi.0 - range.lo.0) * t,
                (true, false) => range.lo.0 + 3.0 * t,
                (false, true) => range.hi.0 - 3.0 * t,
                _ => 3.0 * t,
            };
            [0.31, 0.57, 0.83].iter().any(|t| self.number(&d.substitute(&|n| (n == self.value).then(|| num(inner(*t))))).is_some_and(|v| v.abs() > 1e-6))
        };
        // 傾きの大きさが c 以上なら、±∞ の端で F も ±∞
        // $e^u>0$ で割った傾き（$(1+y)e^y$）・0 にならない分母の 2 乗を掛けた傾き（$\frac1{\cos^2y}$）の符号も同じ
        let mut lighter = vec![d.clone()];
        let mut powers = Vec::new();
        exponents(&d, &mut powers);
        let names: Vec<String> = self.args.iter().cloned().chain([self.value.to_string()]).collect();
        for u in powers.iter().take(2) {
            let less = bin(BinOp::Mul, d.clone(), Expr::Call(Func::Exp, vec![Expr::Neg(Box::new(u.clone()))]));
            lighter.extend(super::text::engine(&less, &names, self.params).and_then(|t| crate::parser::parse(&t).ok()));
        }
        if !nonzero.is_empty() {
            let fractions = d.rewrite(&|e| match e {
                Expr::Call(Func::Tan, a) => Some(bin(BinOp::Div, Expr::Call(Func::Sin, a.clone()), Expr::Call(Func::Cos, a.clone()))),
                Expr::Call(Func::Sec, a) => Some(bin(BinOp::Div, num(1.0), Expr::Call(Func::Cos, a.clone()))),
                _ => None,
            });
            let times = nonzero.iter().fold(fractions, |d, q| bin(BinOp::Mul, d, bin(BinOp::Pow, q.clone(), num(2.0))));
            lighter.extend(super::text::engine(&times, &names, self.params).and_then(|t| crate::parser::parse(&t).ok()));
        }
        let sign = |up: bool, c: f64, strict: bool| {
            let list = if c == 0.0 { &lighter[..] } else { &lighter[..1] };
            list.iter().any(|d| {
                let s = if up { d.clone() } else { Expr::Neg(Box::new(d.clone())) };
                sure(chain(s, if strict { Rel::Gt } else { Rel::Ge }, num(c)))
            })
        };
        let up = [true, false].into_iter().find(|&up| moving && self.one_sign(&d, &range, up) || sign(up, 0.0, true) || moving && sign(up, 0.0, false))?;
        let endless = range.lo.0.is_infinite() || range.hi.0.is_infinite();
        let steep = endless && [1.0, 0.5, 0.1, 0.01].into_iter().any(|c| sign(up, c, false));
        // 下の端では負（増えるとき）、上の端では正になること
        let mut conds = Some(Vec::new());
        for (end, low) in [(range.lo, true), (range.hi, false)] {
            let negative = low == up;
            let one = self.end(g, end, &range.ends[usize::from(!low)], low, negative, steep, !(if low { given.lo.0 == range.lo.0 } else { given.hi.0 == range.hi.0 }));
            match (one, &mut conds) {
                (Some(c), Some(v)) => v.extend(c),
                _ => conds = None,
            }
        }
        Some(Mono { range, conds })
    }

    /// 引数によらない傾き `d` が、限りのある範囲で 0 以上（`up`）・0 以下か。範囲を刻んで、区間演算で値の全部を囲む
    fn one_sign(&self, d: &Expr, range: &Range, up: bool) -> bool {
        const PIECES: usize = 64;
        let (a, b) = (range.lo.0, range.hi.0);
        let Some(p) = Program::compile_with(d, &[self.value], self.params).ok().filter(Program::supports_interval) else { return false };
        if !(a.is_finite() && b.is_finite()) {
            return false;
        }
        (0..PIECES).all(|k| {
            let at = |k: usize| if k == PIECES { b } else { a + (b - a) * k as f64 / PIECES as f64 };
            let v = p.eval_interval_dec(&[crate::interval::Interval::new(at(k), at(k + 1))]);
            // 範囲の端で 0 になるときは、囲みの外向きの丸めの分だけ越えてよい
            let slack = if k == 0 || k == PIECES - 1 { 1e-11 } else { 0.0 };
            !v.is_empty() && v.dec >= crate::interval::Dec::Dac && if up { v.interval().lo >= -slack } else { v.interval().hi <= slack }
        })
    }

    /// 端 `end` で F が負（`negative`）・正になる条件。いつもなるなら空
    #[allow(clippy::too_many_arguments)]
    fn end(&self, g: &Expr, end: (f64, bool), at: &Expr, low: bool, negative: bool, steep: bool, natural: bool) -> Option<Option<Formula>> {
        if end.0.is_infinite() && steep {
            return Some(None);
        }
        let rel = |e: Expr, closed: bool| {
            let r = match (negative, closed) {
                (true, true) => Rel::Le,
                (true, false) => Rel::Lt,
                (false, true) => Rel::Ge,
                (false, false) => Rel::Gt,
            };
            chain(e, r, num(0.0))
        };
        // 書いてある端では F は連続なので、そこでの値（$\tan$ の極の端は、下の極限で）
        let near = |e: &Expr| self.number(&e.substitute(&|n| (n == self.value).then(|| num(end.0))));
        let mut own = Vec::new();
        split(g, 1.0, &mut own);
        let regular = own.iter().filter(|t| t.1.uses_var(self.value)).all(|t| self.args.iter().any(|a| t.1.uses_var(a)) || near(&t.1).is_some_and(|v| v.abs() < 1e12));
        if end.0.is_finite() && !natural && regular {
            return Some(Some(rel(g.substitute(&|n| (n == self.value).then(|| at.clone())), end.1)));
        }
        // F = A(y) + B(x) に分かれれば、A の極限
        let mut terms = Vec::new();
        split(g, 1.0, &mut terms);
        let (with, rest): (Vec<_>, Vec<_>) = terms.into_iter().partition(|t| t.1.uses_var(self.value));
        if with.iter().any(|t| self.args.iter().any(|a| t.1.uses_var(a))) {
            return None;
        }
        let sum = |v: Vec<(f64, Expr)>| v.into_iter().fold(num(0.0), |s, (k, e)| bin(if k > 0.0 { BinOp::Add } else { BinOp::Sub }, s, e));
        match self.limit(&sum(with), end.0, at, low)? {
            Err(s) => ((s < 0) == negative).then_some(None),
            Ok(l) => Some(Some(rel(bin(BinOp::Add, sum(rest), l), false))),
        }
    }

    /// $y$ が端へ近づくときの極限（±∞ なら符号）。厳密値の道で出たものだけ
    fn limit(&self, e: &Expr, to: f64, at: &Expr, low: bool) -> Option<Result<Expr, i32>> {
        let defs = crate::expand::current_defs();
        let name = self.value.to_string();
        let point = |c: &mut crate::exact::convert::Converter| {
            Some(match to {
                v if v == f64::INFINITY => limit::Point::PlusInf,
                v if v == f64::NEG_INFINITY => limit::Point::MinusInf,
                _ => limit::Point::Finite(c.term(at).ok()?),
            })
        };
        let found = crate::exact::with_work_limit(200_000, || {
            let mut c = crate::exact::convert::Converter::new(&defs, self.params);
            let to = point(&mut c)?;
            let t = c.term_with(vec![(name.clone(), crate::exact::term::Term::Sym(name.clone()))], e).ok()?;
            limit::limit(&t, &name, &to, if low { 1 } else { -1 }).ok()
        })
        .0?;
        match found {
            Lim::PlusInf => Some(Err(1)),
            Lim::MinusInf => Some(Err(-1)),
            Lim::Value(t) => crate::parser::parse(&crate::exact::latex::to_engine(&t)).ok().map(Ok),
        }
    }

    /// $y$ の式が、`range` を狭めた 1 つの区間で、値があって何回でも微分できる形か。0 で割る式は `nonzero` に集める
    fn regular(&self, e: &Expr, range: &mut Range, nonzero: &mut Vec<Expr>) -> Option<()> {
        if !e.uses_var(self.value) {
            return Some(());
        }
        // 対数・根号の中が 0 より大きい所: 中身は y の 1 次式で、係数が数
        let positive = |a: &Expr, range: &mut Range| -> Option<()> {
            let d = crate::diff::diff(a, self.value).ok()?;
            let at = |v: f64| self.number(&a.substitute(&|n| (n == self.value).then(|| num(v))));
            let k = self.number(&d)?;
            let c = at(0.0)?;
            // 1 次式か（傾きの式が数だけ）
            if k == 0.0 || at(1.0)? != c + k {
                return None;
            }
            let end = 0.0 - c / k;
            if end * k + c != 0.0 {
                return None;
            }
            if k > 0.0 && end >= range.lo.0 {
                range.lo = (end, false);
                range.ends[0] = num(end);
            } else if k < 0.0 && end <= range.hi.0 {
                range.hi = (end, false);
                range.ends[1] = num(end);
            }
            Some(())
        };
        match e {
            Expr::Var(_) => Some(()),
            Expr::Neg(a) => self.regular(a, range, nonzero),
            Expr::Bin(BinOp::Pow, a, k) => {
                if !k.uses_var(self.value) {
                    let k = self.number(k)?;
                    if k.fract() != 0.0 {
                        positive(a, range)?;
                    } else if k < 0.0 {
                        nonzero.push((**a).clone());
                    }
                    self.regular(a, range, nonzero)
                } else {
                    (!a.uses_var(self.value) && self.number(a)? > 0.0).then_some(())?;
                    self.regular(k, range, nonzero)
                }
            }
            Expr::Bin(op, a, b) => {
                if *op == BinOp::Div && b.uses_var(self.value) {
                    nonzero.push((**b).clone());
                }
                self.regular(a, range, nonzero)?;
                self.regular(b, range, nonzero)
            }
            Expr::Call(Func::Ln | Func::Sqrt, args) if args.len() == 1 => {
                positive(&args[0], range)?;
                self.regular(&args[0], range, nonzero)
            }
            Expr::Call(Func::Tan, args) if matches!(&args[0], Expr::Var(_)) => {
                nonzero.push(Expr::Call(Func::Cos, args.clone()));
                Some(())
            }
            Expr::Call(Func::Sin | Func::Cos | Func::Exp | Func::Atan | Func::Sinh | Func::Cosh | Func::Tanh | Func::Asinh, args) if args.len() == 1 => self.regular(&args[0], range, nonzero),
            _ => None,
        }
    }
}

/// 式の中の $e^u$ の u
fn exponents(e: &Expr, out: &mut Vec<Expr>) {
    match e {
        Expr::Call(Func::Exp, a) if !out.contains(&a[0]) => out.push(a[0].clone()),
        Expr::Bin(BinOp::Pow, b, u) if matches!(**b, Expr::Const(crate::parser::Constant::E)) && !out.contains(u) => out.push((**u).clone()),
        Expr::Neg(a) => exponents(a, out),
        Expr::Bin(_, a, b) => {
            exponents(a, out);
            exponents(b, out);
        }
        Expr::Call(_, args) => args.iter().for_each(|a| exponents(a, out)),
        _ => {}
    }
}

/// 和・差を、符号と項に
fn split(e: &Expr, sign: f64, out: &mut Vec<(f64, Expr)>) {
    match e {
        Expr::Bin(BinOp::Add, a, b) => {
            split(a, sign, out);
            split(b, sign, out);
        }
        Expr::Bin(BinOp::Sub, a, b) => {
            split(a, sign, out);
            split(b, -sign, out);
        }
        Expr::Neg(a) => split(a, -sign, out),
        _ => out.push((sign, e.clone())),
    }
}
