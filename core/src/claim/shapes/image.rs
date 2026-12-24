//! 像 $\{f(a,b,\dots)\mid\text{条件}\}$ → 形（文書 34 の NS3）。変数ごとの範囲を部品（[`Piece`]）にしてから、
//!
//! - 変数を分けて足せる式（$a-b$・$6m+10n$・$\frac a2+\frac b3$）は、部品の和
//! - 積と商（$\frac ab$・$\frac{a}{2^n}$・$a\cdot2^n$・$\frac{3a+5b}{n!}$）は、$\frac1q(c\,\mathbb Z)$ を分母 $q$ の全部で合わせたもの。
//!   分母の列が、どの素数をいくらでも含められるか（$2^n$ なら 2、$3n+1$ なら 3 のほかの全部、$n$・$n!$ なら全部）で、分数の格子になる
//! - $\gcd(a,b)=1$ の付いた $\frac ab$ は、既約分数の分母が $b$ の範囲に入る数
//! - $\frac ab$ の $a$ と $b$ の同次の関係（$0\le a\le b$）は、値の範囲
//!
//! この形に合わない像は None

use super::coset::{self, gcd, Coset, Primes};
use super::read::{is_var, Reader};
use super::sums::{self, side, size, Piece};
use super::{Form, Pt, Seg};
use crate::exact::num::{self, Int, Rat};
use crate::functions::Func;
use crate::parser::{BinOp, Chain, Expr, Formula, Rel, SetE};
use dashu::base::Abs;

/// 分母の部品の組み合わせの上限
const WAYS: usize = 200;

/// 像の変数と、その範囲
struct Var {
    name: String,
    on: Vec<Piece>,
}

/// 積の因子（指数つき）
struct Factor {
    e: Expr,
    power: i64,
}

/// 分母の列 {q}: $\bigcup_q\frac1q\mathbb Z=s\,\mathbb Z[D^{-1}]$
#[derive(Clone)]
struct Below {
    scale: Rat,
    primes: Primes,
    /// q の符号（どちらもあれば None）
    sign: Option<i32>,
    /// q が 1 つの数だけのとき、1/q
    fixed: Option<Rat>,
}

fn vars_in(e: &Expr, vars: &[Var]) -> Vec<usize> {
    (0..vars.len()).filter(|&k| e.uses_var(&vars[k].name)).collect()
}

fn mentioned(f: &Formula, names: &[String]) -> Vec<usize> {
    let mut found = Vec::new();
    f.collect_vars(&mut found);
    (0..names.len()).filter(|&k| found.contains(&names[k])).collect()
}

/// ∃ を外し、「かつ」と関係の連鎖を 1 つずつに分ける。∃ の変数は `names` に足す
fn spread(f: &Formula, names: &mut Vec<String>, out: &mut Vec<Formula>) {
    match f {
        Formula::True => {}
        Formula::And(v) => v.iter().for_each(|g| spread(g, names, out)),
        Formula::Chain(c) => {
            for (k, rel) in c.rels.iter().enumerate() {
                out.push(Formula::Chain(Chain { exprs: vec![c.exprs[k].clone(), c.exprs[k + 1].clone()], rels: vec![*rel], pos: vec![0, 0] }));
            }
        }
        Formula::Quant { exists: true, var, range, body } => {
            let new = format!("#n{}", names.len());
            names.push(new.clone());
            out.push(Formula::In(Expr::Var(new.clone()), range.as_deref().cloned().unwrap_or(SetE::Numbers('ℝ'))));
            spread(&crate::logic::substitute(body, &|v: &str| (v == var).then(|| Expr::Var(new.clone()))), names, out);
        }
        f => out.push(f.clone()),
    }
}

impl Reader<'_> {
    pub(super) fn builder(&self, point: &Expr, cond: &Formula, depth: usize) -> Option<Form> {
        if matches!(point, Expr::Tuple(_) | Expr::List(..)) {
            return None;
        }
        let mut own = crate::bound::names(point, cond, &crate::expand::is_slider);
        if own.is_empty() {
            // {k ∣ k/2 ∈ ℤ}（2ℤ の書き直し）の k
            let Expr::Var(v) = point else { return None };
            let mut used = Vec::new();
            cond.collect_vars(&mut used);
            if !used.contains(v) || crate::expand::is_slider(v) {
                return None;
            }
            own.push(v.clone());
        }
        // 同じ名前のスライダー・定義に置き換わらないように、番号の名前へ
        let mut names: Vec<String> = (0..own.len()).map(|k| format!("#n{k}")).collect();
        let put = |v: &str| own.iter().position(|n| n == v).map(|k| Expr::Var(format!("#n{k}")));
        let mut point = point.substitute(&put);
        let cond = crate::logic::substitute(cond, &put);
        let mut terms = Vec::new();
        spread(&cond, &mut names, &mut terms);
        if let ([v], true) = (names.as_slice(), is_var(&point, &names[0])) {
            return self.cond(&cond, v, depth);
        }
        if let [Formula::Or(each)] = terms.as_slice() {
            let back = |f: &Formula| crate::logic::substitute(f, &|v: &str| names.iter().position(|n| n == v).and_then(|k| own.get(k)).map(|n| Expr::Var(n.clone())));
            let first = point.substitute(&|v: &str| names.iter().position(|n| n == v).and_then(|k| own.get(k)).map(|n| Expr::Var(n.clone())));
            return each.iter().map(|f| self.builder(&first, &back(f), depth + 1)).collect::<Option<_>>().map(Form::Or);
        }
        // {x ∣ x = 2k, k ∈ ℤ}: x の式を要素にする。x だけの条件は、像との共通部分に
        let mut filter = Vec::new();
        if let Expr::Var(x) = point.clone() {
            let k = names.iter().position(|n| *n == x)?;
            let solved = |f: &Formula| match f {
                Formula::Chain(c) if c.rels == [Rel::Eq] && c.exprs.iter().any(|e| e.uses_var(&x)) => self.solve(&c.exprs[0], &c.exprs[1], &x),
                _ => None,
            };
            let (at, e) = terms.iter().enumerate().find_map(|(i, f)| solved(f).filter(|e| names.iter().any(|n| *n != x && e.uses_var(n))).map(|e| (i, e)))?;
            terms.remove(at);
            let (only, rest): (Vec<Formula>, Vec<Formula>) = terms.into_iter().partition(|f| mentioned(f, &names) == [k]);
            filter = only.iter().map(|f| self.cond(f, &x, depth)).collect::<Option<_>>()?;
            terms = rest.iter().map(|f| crate::logic::substitute(f, &|v: &str| (v == x).then(|| e.clone()))).collect();
            point = e;
            names.remove(k);
        }
        let mut ranges: Vec<Vec<Form>> = names.iter().map(|_| Vec::new()).collect();
        let mut coupled = Vec::new();
        for f in terms {
            match mentioned(&f, &names).as_slice() {
                [k] => ranges[*k].push(self.cond(&f, &names[*k], depth)?),
                [] => return None,
                _ => coupled.push(f),
            }
        }
        if ranges.iter().any(Vec::is_empty) {
            return None;
        }
        let open = super::super::sets::expanded(&point, self.params).ok()?;
        if open.has_notation() {
            return None;
        }
        let out = match (names.as_slice(), coupled.is_empty()) {
            // 1 次式なら、部品で書けない範囲（無理数の全部）もそのまま写せる
            ([v], true) => self.linear(&open, v).filter(|l| l.plain()).and_then(|l| self.scaled(&Form::And(ranges[0].clone()), &l)),
            _ => None,
        };
        let out = match out {
            Some(f) => f,
            None => {
                let vars = names.iter().zip(ranges).map(|(n, r)| Some(Var { name: n.clone(), on: self.pieces(&Form::And(r))? })).collect::<Option<Vec<_>>>()?;
                // 動く所の無い変数があれば、1 つも作れない
                if vars.iter().any(|v| v.on.is_empty()) {
                    return Some(Form::empty());
                }
                self.image(&open, &vars, &coupled)?
            }
        };
        filter.insert(0, out);
        Some(Form::And(filter))
    }

    /// l = r を、係数が数の x について解く
    fn solve(&self, l: &Expr, r: &Expr, x: &str) -> Option<Expr> {
        match (l, r) {
            (Expr::Var(v), e) | (e, Expr::Var(v)) if v == x && !e.uses_var(x) => Some(e.clone()),
            _ => None,
        }
    }

    fn image(&self, e: &Expr, vars: &[Var], coupled: &[Formula]) -> Option<Form> {
        let used = vars_in(e, vars);
        if used.is_empty() {
            return coupled.is_empty().then(|| Pt::new(e, self.params).map(|p| Form::Segs(vec![Seg::point(p)])))?;
        }
        if !coupled.is_empty() {
            return self.quotient(e, vars, coupled);
        }
        // 1 つの変数の 1 次式
        if let [k] = used.as_slice() {
            if let Some(l) = self.linear(e, &vars[*k].name).filter(|l| l.plain()) {
                return self.scaled(&sums::union(&vars[*k].on), &l);
            }
        }
        let mut terms = Vec::new();
        split_sum(e, 1, &mut terms);
        if terms.len() > 1 {
            // 同じ変数を使う項は、まとめて 1 つに
            let mut groups: Vec<(Vec<usize>, Expr)> = Vec::new();
            for t in terms {
                let mut mine = (vars_in(&t, vars), t);
                let (join, rest): (Vec<_>, Vec<_>) = groups.into_iter().partition(|g| g.0.iter().any(|k| mine.0.contains(k)));
                groups = rest;
                for g in join {
                    mine.0.extend(g.0);
                    mine.1 = Expr::Bin(BinOp::Add, Box::new(g.1), Box::new(mine.1));
                }
                groups.push(mine);
            }
            if groups.len() > 1 {
                let mut total = vec![Piece::point(Rat::ZERO)];
                for (_, g) in groups {
                    total = sums::sum(&total, &self.pieces(&self.image(&g, vars, &[])?)?, self.params)?;
                }
                return Some(sums::union(&total));
            }
        }
        self.quotient(e, vars, &[])
    }

    /// 積と商
    fn quotient(&self, e: &Expr, vars: &[Var], coupled: &[Formula]) -> Option<Form> {
        let mut factors = Vec::new();
        let mut unit = Rat::ONE;
        self.factors(e, 1, vars, &mut factors, &mut unit)?;
        if unit.is_zero() {
            return None;
        }
        // 分けられない式（tan x・x²）は、ここでは読まない
        if matches!(factors.as_slice(), [f] if f.power == 1 && f.e == *e) {
            return None;
        }
        // 因子ごとに、変数が分かれているときだけ
        let mut seen: Vec<usize> = Vec::new();
        for f in &factors {
            let mine = vars_in(&f.e, vars);
            if mine.iter().any(|k| seen.contains(k)) {
                return None;
            }
            seen.extend(mine);
        }
        let is_power = |f: &Factor| matches!(&f.e, Expr::Bin(BinOp::Pow, b, _) if vars_in(b, vars).is_empty());
        let (tops, bottoms): (Vec<Factor>, Vec<Factor>) = factors.into_iter().partition(|f| f.power > 0 && !is_power(f));
        if !coupled.is_empty() {
            return self.reduced(&unit, &tops, &bottoms, vars, coupled);
        }
        let mut top: Option<Vec<Piece>> = None;
        for f in &tops {
            if f.power != 1 {
                return None;
            }
            let next = self.pieces(&self.image(&f.e, vars, &[])?)?;
            top = Some(match top {
                None => next,
                Some(t) => products(&t, &next).or_else(|| products(&next, &t))?,
            });
        }
        let top = top?;
        let mut ways = vec![Below { scale: unit.clone().abs(), primes: Primes::none(), sign: Some(num::sign(&unit)), fixed: Some(unit) }];
        for f in &bottoms {
            let each = self.below(f, vars)?;
            ways = ways.iter().flat_map(|w| each.iter().map(move |o| w.times(o))).collect();
            if ways.len() > WAYS {
                return None;
            }
        }
        let mut out = Vec::new();
        for w in &ways {
            for a in &top {
                out.push(self.divided(a, w)?);
            }
        }
        Some(Form::Or(out))
    }

    fn factors(&self, e: &Expr, power: i64, vars: &[Var], out: &mut Vec<Factor>, unit: &mut Rat) -> Option<()> {
        if vars_in(e, vars).is_empty() {
            let q = Pt::new(e, self.params)?.q?;
            if q.is_zero() && power < 0 {
                return None;
            }
            for _ in 0..power.unsigned_abs() {
                *unit = if power > 0 { &*unit * &q } else { &*unit / &q };
            }
            return Some(());
        }
        match e {
            Expr::Neg(a) => {
                if power % 2 != 0 {
                    *unit = -unit.clone();
                }
                self.factors(a, power, vars, out, unit)
            }
            Expr::Bin(BinOp::Mul, a, b) => {
                self.factors(a, power, vars, out, unit)?;
                self.factors(b, power, vars, out, unit)
            }
            Expr::Bin(BinOp::Div, a, b) => {
                self.factors(a, power, vars, out, unit)?;
                self.factors(b, -power, vars, out, unit)
            }
            Expr::Bin(BinOp::Pow, a, k) if vars_in(k, vars).is_empty() => {
                let k = i64::try_from(&num::as_int(&Pt::new(k, self.params)?.q?)?).ok().filter(|k| k.abs() <= 64 && *k != 0)?;
                self.factors(a, power * k, vars, out, unit)
            }
            e => {
                out.push(Factor { e: e.clone(), power });
                Some(())
            }
        }
    }

    /// 分母（か、累乗）の因子 1 つの動く所
    fn below(&self, f: &Factor, vars: &[Var]) -> Option<Vec<Below>> {
        if let Expr::Bin(BinOp::Pow, base, k) = &f.e {
            if vars_in(base, vars).is_empty() {
                return self.powers(base, k, f.power, vars);
            }
            return None;
        }
        let j = f.power.unsigned_abs();
        let raised = |q: &Rat| (0..j).fold(Rat::ONE, |s, _| s * q);
        let one = |q: &Rat| {
            let q = Rat::ONE / raised(q);
            Below { scale: q.clone().abs(), primes: Primes::none(), sign: Some(num::sign(&q)), fixed: Some(q) }
        };
        let odd = |s: Option<i32>| if j % 2 == 0 { Some(1) } else { s };
        // n! = Γ(n + 1)
        if let Expr::Call(Func::Gamma, a) = &f.e {
            let [a] = a.as_slice() else { return None };
            let mut out = Vec::new();
            for p in self.pieces(&self.image(a, vars, &[])?)? {
                match &p {
                    Piece::Steps { set, lo: Some(a), hi: None } if num::sign(a) > 0 && coset::whole(&set.c) && coset::whole(a) => {
                        out.push(Below { scale: Rat::ONE, primes: Primes::all(), sign: Some(1), fixed: None });
                    }
                    p => {
                        let n = i64::try_from(&num::as_int(p.as_point()?.q.as_ref()?)?).ok().filter(|n| (1..=60).contains(n))?;
                        out.push(one(&(1..n).fold(Rat::ONE, |s, k| s * Rat::from(k))));
                    }
                }
            }
            return Some(out);
        }
        let mut out = Vec::new();
        for p in self.pieces(&self.image(&f.e, vars, &[])?)? {
            match &p {
                Piece::Steps { lo: Some(_), hi: Some(_), .. } | Piece::Dense { .. } => return None,
                Piece::Steps { set, .. } => {
                    // q = g(m + dk)、gcd(m, d) = 1: d と互いに素な数なら、どれも q/g を割れる
                    let g = if set.b.is_zero() { set.c.clone() } else { gcd(&size(&set.b), &set.c) };
                    let d = num::as_int(&(&set.c / &g))?;
                    out.push(Below { scale: Rat::ONE / raised(&g), primes: Primes::prime_to(&d)?, sign: odd(side(&p).map(|s| s.0)), fixed: None });
                }
                p => {
                    let q = p.as_point()?.q.clone()?;
                    // 0 で割る所には、値が無い
                    if !q.is_zero() {
                        out.push(one(&q));
                    }
                }
            }
        }
        Some(out)
    }

    /// $b^{k}$（k は番号の 1 次式）の動く所。底は整数か整数分の 1
    fn powers(&self, base: &Expr, k: &Expr, power: i64, vars: &[Var]) -> Option<Vec<Below>> {
        let (m, ks) = self.exponents(base, k, power, vars)?;
        let at = |e: &Rat| -> Option<Rat> {
            let e = i64::try_from(&num::as_int(e)?).ok().filter(|e| e.abs() <= 10_000)?;
            let p = Rat::from(Int::from(m.clone()).pow(e.unsigned_abs() as usize));
            Some(if e < 0 { Rat::ONE / p } else { p })
        };
        let mut out = Vec::new();
        for p in &ks {
            out.push(match p {
                Piece::Steps { set, lo, .. } => {
                    if !coset::whole(&set.b) || !coset::whole(&set.c) {
                        return None;
                    }
                    match lo {
                        None => Below { scale: Rat::ONE, primes: Primes::of(&m)?, sign: Some(1), fixed: None },
                        // いちばん小さい指数の倍数に、ほかの全部が入る
                        Some(e) => Below { scale: at(e)?, primes: Primes::none(), sign: Some(1), fixed: None },
                    }
                }
                p => {
                    let q = at(p.as_point()?.q.as_ref()?)?;
                    Below { scale: q.clone(), primes: Primes::none(), sign: Some(1), fixed: Some(q) }
                }
            });
        }
        Some(out)
    }

    /// 累乗を、2 以上の整数 m と指数の範囲に
    fn exponents(&self, base: &Expr, k: &Expr, power: i64, vars: &[Var]) -> Option<(Int, Vec<Piece>)> {
        let b = Pt::new(base, self.params)?.q.filter(|b| num::sign(b) > 0 && *b != Rat::ONE)?;
        let (m, flip) = match (num::as_int(&b), num::as_int(&(Rat::ONE / &b))) {
            (Some(m), _) => (m, 1),
            (_, Some(m)) => (m, -1),
            _ => return None,
        };
        let (a, zero) = (Pt::rational(Rat::from(power * flip)), Pt::whole(0));
        let ks = self.pieces(&self.image(k, vars, &[])?)?;
        Some((m, ks.iter().map(|p| p.moved(&a, &zero, self.params)).collect::<Option<_>>()?))
    }

    /// 分子の部品 a を、分母の列 w の全部で割ったもの
    fn divided(&self, a: &Piece, w: &Below) -> Option<Form> {
        if let Some(q) = &w.fixed {
            return Some(a.moved(&Pt::rational(q.clone()), &Pt::whole(0), self.params)?.form());
        }
        if a.as_point().is_some_and(|p| p.q.as_ref().is_some_and(Rat::is_zero)) {
            return Some(Form::Segs(vec![Seg::point(Pt::whole(0))]));
        }
        let (set, half) = cone(a)?;
        let grid = Form::Grid(Coset::new(Rat::ZERO, &set.c * &w.scale, set.d.union(&w.primes))?);
        Some(match half {
            None => grid,
            Some((s, zero)) => grid.and(half_line(s * w.sign?, zero)),
        })
    }

    // ------------------------------------------------------------ gcd(a, b) = 1・a ≤ b の付いた商

    fn reduced(&self, unit: &Rat, tops: &[Factor], bottoms: &[Factor], vars: &[Var], coupled: &[Formula]) -> Option<Form> {
        let ([Factor { e: Expr::Var(a), power: 1 }], [q]) = (tops, bottoms) else { return None };
        let on = &vars.iter().find(|v| v.name == *a)?.on;
        // 分母の値の式
        let below = match (&q.e, q.power) {
            (Expr::Var(_), -1) | (Expr::Bin(BinOp::Pow, ..), -1) => &q.e,
            _ => return None,
        };
        if vars.len() != 2 {
            return None;
        }
        let same = |e: &Expr| super::super::sets::expanded(e, self.params).is_ok_and(|e| e == *below);
        let mut coprime = false;
        let mut ratios: Vec<(Pt, Pt, Rel)> = Vec::new();
        for f in coupled {
            let Formula::Chain(c) = f else { return None };
            let (l, r) = (&c.exprs[0], &c.exprs[1]);
            let pair = |e: &Expr| matches!(e, Expr::Call(Func::Gcd, v) if v.len() == 2 && (is_var(&v[0], a) && same(&v[1]) || is_var(&v[1], a) && same(&v[0])));
            if c.rels == [Rel::Eq] && (pair(l) && *r == Expr::Num(1.0) || pair(r) && *l == Expr::Num(1.0)) {
                coprime = true;
                continue;
            }
            // αa + βb 比べ 0
            let Expr::Var(b) = below else { return None };
            let d = Expr::Bin(BinOp::Sub, Box::new(l.clone()), Box::new(r.clone()));
            let put = |x: f64, y: f64| Pt::new(&d.substitute(&|v: &str| if v == a { Some(Expr::Num(x)) } else { (v == b).then_some(Expr::Num(y)) }), self.params);
            let (first, second) = (self.linear(&d.substitute(&|v: &str| (v == b).then_some(Expr::Num(0.0))), a)?, self.linear(&d.substitute(&|v: &str| (v == a).then_some(Expr::Num(0.0))), b)?);
            if !first.plain() || !second.plain() || put(0.0, 0.0)?.sign()? != 0 || !separate(&d, a, b) {
                return None;
            }
            ratios.push((first.a, second.a, c.rels[0]));
        }
        let mut out = Vec::new();
        for (dens, sign) in self.denominators(below, vars, coprime)? {
            for p in on {
                let (set, half) = match cone(p) {
                    Some(c) => c,
                    // 0/b = 0
                    None if p.as_point()?.q.as_ref()?.is_zero() => {
                        let zero = Form::Segs(vec![Seg::point(Pt::whole(0))]);
                        let mut here = vec![dens.clone(), zero];
                        for (_, beta, rel) in &ratios {
                            here.push(self.compare(&Pt::whole(0), beta, *rel, sign?)?);
                        }
                        out.push(Form::And(here));
                        continue;
                    }
                    None => return None,
                };
                if set.c != Rat::ONE || set.dense() {
                    return None;
                }
                let mut here = vec![dens.clone()];
                if let Some((s, zero)) = half {
                    here.push(half_line(s * sign?, zero));
                }
                for (alpha, beta, rel) in &ratios {
                    here.push(self.compare(alpha, beta, *rel, sign?)?);
                }
                out.push(Form::And(here));
            }
        }
        Form::Or(out).moved(&Pt::rational(unit.clone()), &Pt::whole(0), self.params)
    }

    /// $\alpha x+\beta$ 比べ 0（b の符号 s で割ったもの）
    fn compare(&self, alpha: &Pt, beta: &Pt, rel: Rel, s: i32) -> Option<Form> {
        let (zero, one) = (Expr::Num(0.0), Expr::Var("#q".into()));
        let k = if s > 0 { 1.0 } else { -1.0 };
        let times = |p: &Pt, x: Expr| Expr::Bin(BinOp::Mul, Box::new(Expr::Bin(BinOp::Mul, Box::new(Expr::Num(k)), Box::new(p.e.clone()))), Box::new(x));
        let l = Expr::Bin(BinOp::Add, Box::new(times(alpha, one)), Box::new(times(beta, Expr::Num(1.0))));
        self.cond(&Formula::Chain(Chain { exprs: vec![l, zero], rels: vec![rel], pos: vec![0, 0] }), "#q", 0)
    }

    /// $\{\frac aq\mid a\in\mathbb Z\}$ を分母の範囲ごとに（q の符号つき）。`coprime` なら $\gcd(a,q)=1$ のもの = 既約分数の分母が $\lvert q\rvert$ の数
    fn denominators(&self, q: &Expr, vars: &[Var], coprime: bool) -> Option<Vec<(Form, Option<i32>)>> {
        let mut out = Vec::new();
        if !coprime {
            for w in self.below(&Factor { e: q.clone(), power: -1 }, vars)? {
                out.push((Form::Grid(Coset::new(Rat::ZERO, w.scale.clone(), w.primes.clone())?), w.sign));
            }
            return Some(out);
        }
        let parts = |n: &Int| Coset::new(Rat::ZERO, Rat::ONE / Rat::from(n.clone()), Primes::none()).map(Form::Grid);
        if let Expr::Bin(BinOp::Pow, base, k) = q {
            let (m, ks) = self.exponents(base, k, 1, vars)?;
            if !num::is_prime(&m) {
                return None;
            }
            for p in &ks {
                let Piece::Steps { set, lo: Some(e), hi: None } = p else { return None };
                let e = num::as_int(e).and_then(|e| usize::try_from(&e).ok()).filter(|e| *e <= 10_000)?;
                if set.c != Rat::ONE {
                    return None;
                }
                let all = Form::Grid(Coset::new(Rat::ZERO, Rat::ONE, Primes::of(&m)?)?);
                out.push((if e == 0 { all } else { all.minus(parts(&m.pow(e - 1))?) }, Some(1)));
            }
            return Some(out);
        }
        for p in self.pieces(&self.image(q, vars, &[])?)? {
            let sign = side(&p).map(|s| s.0);
            match &p {
                Piece::Steps { set, lo, hi } if set.c == Rat::ONE && set.b.is_zero() && (lo.is_none() || hi.is_none()) => {
                    let first = match sign {
                        None => Int::ONE,
                        Some(_) => num::as_int(&lo.clone().or(hi.clone())?)?.abs(),
                    };
                    let first = usize::try_from(&first).ok().filter(|n| *n <= 50)?;
                    let small = (1..first).map(|n| parts(&Int::from(n))).collect::<Option<Vec<_>>>()?;
                    out.push((Form::Grid(Coset::rationals()).minus(Form::Or(small)), sign));
                }
                p => {
                    let q = p.as_point()?;
                    let n = num::as_int(q.q.as_ref()?)?.abs();
                    if n.is_zero() {
                        continue;
                    }
                    let (primes, rest) = num::factor_int(&n, &crate::exact::Budget::new(200_000)).ok()?;
                    rest.is_none().then_some(())?;
                    let less = primes.iter().map(|(p, _)| parts(&(&n / p))).collect::<Option<Vec<_>>>()?;
                    out.push((parts(&n)?.minus(Form::Or(less)), Some(q.sign()?)));
                }
            }
        }
        Some(out)
    }
}

/// 2 つの変数の積の無い式か（1 次式の和）
fn separate(e: &Expr, a: &str, b: &str) -> bool {
    if !(e.uses_var(a) && e.uses_var(b)) {
        return true;
    }
    match e {
        Expr::Neg(x) => separate(x, a, b),
        Expr::Bin(BinOp::Add | BinOp::Sub, x, y) => separate(x, a, b) && separate(y, a, b),
        Expr::Bin(BinOp::Mul, x, y) if ![a, b].iter().any(|v| x.uses_var(v)) => separate(y, a, b),
        Expr::Bin(BinOp::Mul | BinOp::Div, x, y) if ![a, b].iter().any(|v| y.uses_var(v)) => separate(x, a, b),
        _ => false,
    }
}

impl Below {
    fn times(&self, o: &Below) -> Below {
        Below {
            scale: &self.scale * &o.scale,
            primes: self.primes.union(&o.primes),
            sign: self.sign.zip(o.sign).map(|(a, b)| a * b),
            fixed: self.fixed.as_ref().zip(o.fixed.as_ref()).map(|(a, b)| a * b),
        }
    }
}

fn half_line(s: i32, zero: bool) -> Form {
    Form::Segs(vec![if s > 0 { Seg::above(Pt::whole(0), !zero) } else { Seg::below(Pt::whole(0), !zero) }])
}

/// 0 を中心に伸び縮みできる部品（$c\,\mathbb Z$ と、その片側の全部）なら、格子と（符号, 0 が入るか）
fn cone(p: &Piece) -> Option<(Coset, Option<(i32, bool)>)> {
    match p {
        Piece::Steps { set, lo, hi } if set.is_group() => {
            let near = match (lo, hi) {
                (None, None) => return Some((set.clone(), None)),
                (Some(q), None) | (None, Some(q)) => q,
                _ => return None,
            };
            let s = side(p)?;
            (near.is_zero() || size(near) == set.c).then(|| (set.clone(), Some(s)))
        }
        Piece::Dense { set, on } if set.is_group() => {
            let zero = |e: &super::End| e.as_ref().is_some_and(|(p, _)| p.q.as_ref().is_some_and(Rat::is_zero));
            match (&on.lo, &on.hi) {
                (None, None) => Some((set.clone(), None)),
                (e, None) | (None, e) if zero(e) => Some((set.clone(), Some(side(p)?))),
                _ => None,
            }
        }
        _ => None,
    }
}

/// $\{xy\mid x\in A,\ y\in B\}$: B の全部が、B の数 g の倍数で、A が $c\,\mathbb Z$ かその片側のとき $gA$
fn products(a: &[Piece], b: &[Piece]) -> Option<Vec<Piece>> {
    let [p] = a else { return None };
    let (_, half) = cone(p)?;
    let mut g: Option<Rat> = None;
    let mut add = |q: &Rat| {
        if !q.is_zero() {
            g = Some(g.as_ref().map_or(size(q), |g| gcd(g, &size(q))));
        }
    };
    for q in b {
        match q {
            Piece::Steps { set, .. } => {
                add(&set.c);
                add(&set.b);
            }
            q => add(q.as_point()?.q.as_ref()?),
        }
    }
    let g = g?;
    let has = |x: &Rat| {
        b.iter().any(|q| match q {
            Piece::Steps { set, lo, hi } => set.contains(x) && lo.as_ref().is_none_or(|l| x >= l) && hi.as_ref().is_none_or(|h| x <= h),
            q => q.as_point().is_some_and(|p| p.q.as_ref() == Some(x)),
        })
    };
    let minus = -g.clone();
    let zero = Rat::ZERO;
    let k = match half {
        // 両側へ続く A には、B の 0 の分（0）も入っている
        None if has(&g) || has(&minus) => g,
        Some((_, with_zero)) => {
            let mut signs: Vec<i32> = Vec::new();
            for q in b {
                signs.push(match q.as_point() {
                    Some(p) if p.q.as_ref().is_some_and(Rat::is_zero) => continue,
                    Some(p) => p.sign()?,
                    None => side(q)?.0,
                });
            }
            if has(&zero) && !with_zero {
                return None;
            }
            if signs.iter().all(|s| *s > 0) && has(&g) {
                g
            } else if signs.iter().all(|s| *s < 0) && has(&minus) {
                minus
            } else {
                return None;
            }
        }
        None => return None,
    };
    let Piece::Steps { set, lo, hi } = p else { return None };
    let put = |q: &Option<Rat>| q.as_ref().map(|q| q * &k);
    let (lo, hi) = if num::sign(&k) > 0 { (put(lo), put(hi)) } else { (put(hi), put(lo)) };
    Some(vec![Piece::Steps { set: set.moved(&k, &Rat::ZERO)?, lo, hi }])
}

/// 和を項に分ける（数を掛けた・割った和も開く）
fn split_sum(e: &Expr, sign: i32, out: &mut Vec<Expr>) {
    let signed = |e: Expr| if sign < 0 { Expr::Neg(Box::new(e)) } else { e };
    match e {
        Expr::Neg(a) => split_sum(a, -sign, out),
        Expr::Bin(op @ (BinOp::Add | BinOp::Sub), a, b) => {
            split_sum(a, sign, out);
            split_sum(b, if *op == BinOp::Add { sign } else { -sign }, out);
        }
        Expr::Bin(op @ (BinOp::Mul | BinOp::Div), a, b) if !has_name(b) => {
            let mut inner = Vec::new();
            split_sum(a, 1, &mut inner);
            out.extend(inner.into_iter().map(|t| signed(Expr::Bin(*op, Box::new(t), b.clone()))));
        }
        Expr::Bin(BinOp::Mul, a, b) if !has_name(a) => {
            let mut inner = Vec::new();
            split_sum(b, 1, &mut inner);
            out.extend(inner.into_iter().map(|t| signed(Expr::Bin(BinOp::Mul, a.clone(), Box::new(t)))));
        }
        e => out.push(signed(e.clone())),
    }
}

/// 番号の名前（束縛した変数）を使うか
fn has_name(e: &Expr) -> bool {
    let mut vars = Vec::new();
    e.collect_vars(&mut vars);
    vars.iter().any(|v| v.starts_with("#n"))
}
