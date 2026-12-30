//! 整数の 1 次式・合同式だけの文を、量化が何重でも決める（プレスバーガー算術。クーパーの方法）。
//!
//! $\forall n\in\mathbb N\ \exists!\,q\in\mathbb Z\ \exists!\,r\in\{0,1,2\}\ n=3q+r$（割り算の定理）、
//! $\forall n\ge8\ \exists a,b\ge0\ n=3a+5b$ のように、変数が整数を動き、係数が数の文なら、真偽が必ず決まる。
//!
//! 1. 文を $L>0$・$L=0$・$L\ne0$・$d\mid L$・$d\nmid L$（$L$ は整数係数の 1 次式）の組み合わせに直す（[`Reader`]）。
//!    余り・床・絶対値・最大・最小は、場合に分けて 1 次式に
//! 2. 内側の量化から消す（[`Work::drop_var`]）。等式があれば代入。無ければ、係数をそろえて $y$ とし、割る数の最小公倍数を $D$ とすると、
//!    条件を満たす $y$ があることは、下の端 $b$ のどれかの $b+1,\dots,b+D$ の中にあることと同じ
//! 3. 変数が無くなれば、真か偽
//!
//! 整数の計算だけで、丸めは無い。桁があふれるか、場合が増えすぎれば決めない

use crate::eval::Params;
use crate::functions::Func;
use crate::parser::{BinOp, Expr, Formula, Rel, SetE};
use std::collections::BTreeMap;

/// 場合の数・1 回に作る条件の数の限り
const CASES: usize = 160;
const BUDGET: usize = 120_000;
/// 割る数の最小公倍数の限り
const PERIOD: i128 = 5_000;

/// 整数係数の 1 次式
#[derive(Debug, Clone, PartialEq, Default)]
struct Lin {
    of: BTreeMap<usize, i128>,
    c: i128,
}

impl Lin {
    fn num(c: i128) -> Lin {
        Lin { of: BTreeMap::new(), c }
    }

    fn times(&self, k: i128) -> Option<Lin> {
        let of = self.of.iter().map(|(v, a)| Some((*v, a.checked_mul(k)?))).collect::<Option<BTreeMap<_, _>>>()?;
        Some(Lin { of: of.into_iter().filter(|(_, a)| *a != 0).collect(), c: self.c.checked_mul(k)? })
    }

    fn plus(&self, o: &Lin) -> Option<Lin> {
        let mut out = self.clone();
        for (v, a) in &o.of {
            let e = out.of.entry(*v).or_insert(0);
            *e = e.checked_add(*a)?;
        }
        out.of.retain(|_, a| *a != 0);
        out.c = out.c.checked_add(o.c)?;
        Some(out)
    }

    fn add(&self, c: i128) -> Option<Lin> {
        self.plus(&Lin::num(c))
    }

    fn coeff(&self, v: usize) -> i128 {
        self.of.get(&v).copied().unwrap_or(0)
    }

    fn without(&self, v: usize) -> Lin {
        let mut out = self.clone();
        out.of.remove(&v);
        out
    }

    /// 文字の係数の最大公約数（文字が無ければ 0）
    fn content(&self) -> i128 {
        self.of.values().fold(0, |g, a| gcd(g, *a))
    }
}

fn gcd(a: i128, b: i128) -> i128 {
    let (mut a, mut b) = (a.abs(), b.abs());
    while b != 0 {
        (a, b) = (b, a % b);
    }
    a
}

fn lcm(a: i128, b: i128) -> Option<i128> {
    (a / gcd(a, b)).checked_mul(b).map(i128::abs)
}

#[derive(Debug, Clone, PartialEq)]
enum Cond {
    True,
    False,
    /// L > 0
    Pos(Lin),
    /// L = 0（偽なら L ≠ 0）
    Zero(Lin, bool),
    /// d ∣ L（偽なら割り切れない）
    Div(i128, Lin, bool),
    And(Vec<Cond>),
    Or(Vec<Cond>),
    /// 量化（真なら ∃）
    Quant(bool, usize, Box<Cond>),
}

impl Cond {
    fn pos(l: Lin) -> Cond {
        let g = l.content();
        if g == 0 {
            return if l.c > 0 { Cond::True } else { Cond::False };
        }
        // g·M + c > 0 ⇔ M + ⌈c/g⌉ > 0
        let of = l.of.iter().map(|(v, a)| (*v, a / g)).collect();
        Cond::Pos(Lin { of, c: -((-l.c).div_euclid(g)) })
    }

    fn zero(l: Lin, yes: bool) -> Cond {
        let g = l.content();
        if g == 0 || l.c % g != 0 {
            return if (g == 0 && l.c == 0) == yes { Cond::True } else { Cond::False };
        }
        Cond::Zero(Lin { of: l.of.iter().map(|(v, a)| (*v, a / g)).collect(), c: l.c / g }, yes)
    }

    fn div(d: i128, l: Lin, yes: bool) -> Cond {
        let truth = |t: bool| if t == yes { Cond::True } else { Cond::False };
        let mut l = Lin { of: l.of.iter().map(|(v, a)| (*v, a.rem_euclid(d))).filter(|(_, a)| *a != 0).collect(), c: l.c.rem_euclid(d) };
        let g = gcd(l.content(), d);
        if l.c % g != 0 {
            return truth(false);
        }
        l = Lin { of: l.of.iter().map(|(v, a)| (*v, a / g)).collect(), c: l.c / g };
        if d == g { truth(true) } else { Cond::Div(d / g, l, yes) }
    }

    fn and(v: impl IntoIterator<Item = Cond>) -> Cond {
        Cond::join(v, true)
    }

    fn or(v: impl IntoIterator<Item = Cond>) -> Cond {
        Cond::join(v, false)
    }

    fn join(v: impl IntoIterator<Item = Cond>, all: bool) -> Cond {
        let (none, end) = if all { (Cond::True, Cond::False) } else { (Cond::False, Cond::True) };
        let mut out: Vec<Cond> = Vec::new();
        for c in v {
            let part = match c {
                c if c == none => continue,
                c if c == end => return end,
                Cond::And(w) if all => w,
                Cond::Or(w) if !all => w,
                c => vec![c],
            };
            for p in part {
                // 同じ条件は 1 つに（長い並びでは比べない）
                if out.len() > 64 || !out.contains(&p) {
                    out.push(p);
                }
            }
        }
        match out.len() {
            0 => none,
            1 => out.remove(0),
            _ if all => Cond::And(out),
            _ => Cond::Or(out),
        }
    }

    fn not(self) -> Option<Cond> {
        Some(match self {
            Cond::True => Cond::False,
            Cond::False => Cond::True,
            // ¬(L > 0) ⇔ 1 − L > 0
            Cond::Pos(l) => Cond::pos(l.times(-1)?.add(1)?),
            Cond::Zero(l, y) => Cond::Zero(l, !y),
            Cond::Div(d, l, y) => Cond::Div(d, l, !y),
            Cond::And(v) => Cond::or(v.into_iter().map(Cond::not).collect::<Option<Vec<_>>>()?),
            Cond::Or(v) => Cond::and(v.into_iter().map(Cond::not).collect::<Option<Vec<_>>>()?),
            Cond::Quant(e, v, b) => Cond::Quant(!e, v, Box::new(b.not()?)),
        })
    }

    fn uses(&self, v: usize) -> bool {
        match self {
            Cond::True | Cond::False => false,
            Cond::Pos(l) | Cond::Zero(l, _) | Cond::Div(_, l, _) => l.of.contains_key(&v),
            Cond::And(w) | Cond::Or(w) => w.iter().any(|c| c.uses(v)),
            Cond::Quant(_, _, b) => b.uses(v),
        }
    }

    /// $k\,v=t$（$k>0$）を代入する
    fn put(&self, v: usize, k: i128, t: &Lin) -> Option<Cond> {
        // k 倍した式 $k\,(a v+M)=a\,t+k\,M$
        let swap = |l: &Lin| -> Option<Option<Lin>> {
            let a = l.coeff(v);
            if a == 0 {
                return Some(None);
            }
            Some(Some(t.times(a)?.plus(&l.without(v).times(k)?)?))
        };
        Some(match self {
            Cond::True | Cond::False => self.clone(),
            Cond::Pos(l) => swap(l)?.map_or_else(|| self.clone(), Cond::pos),
            Cond::Zero(l, y) => swap(l)?.map_or_else(|| self.clone(), |l| Cond::zero(l, *y)),
            Cond::Div(d, l, y) => match swap(l)? {
                Some(l) => Cond::div(d.checked_mul(k)?, l, *y),
                None => self.clone(),
            },
            Cond::And(w) => Cond::and(w.iter().map(|c| c.put(v, k, t)).collect::<Option<Vec<_>>>()?),
            Cond::Or(w) => Cond::or(w.iter().map(|c| c.put(v, k, t)).collect::<Option<Vec<_>>>()?),
            Cond::Quant(e, w, b) => match b.put(v, k, t)? {
                c @ (Cond::True | Cond::False) => c,
                c => Cond::Quant(*e, *w, Box::new(c)),
            },
        })
    }
}

/// 量化を消す計算（作った条件の数を数える）
struct Work {
    left: usize,
}

impl Work {
    fn spend(&mut self, n: usize) -> Option<()> {
        self.left = self.left.checked_sub(n)?;
        Some(())
    }

    /// 量化の無い条件に
    fn plain(&mut self, c: &Cond) -> Option<Cond> {
        self.spend(1)?;
        Some(match c {
            Cond::And(v) => {
                let mut out = Vec::new();
                for c in v {
                    match self.plain(c)? {
                        Cond::False => return Some(Cond::False),
                        c => out.push(c),
                    }
                }
                Cond::and(out)
            }
            Cond::Or(v) => {
                let mut out = Vec::new();
                for c in v {
                    match self.plain(c)? {
                        Cond::True => return Some(Cond::True),
                        c => out.push(c),
                    }
                }
                Cond::or(out)
            }
            Cond::Quant(true, v, b) => {
                let b = self.plain(b)?;
                self.drop_var(*v, b)?
            }
            Cond::Quant(false, v, b) => {
                let b = self.plain(b)?.not()?;
                self.drop_var(*v, b)?.not()?
            }
            c => c.clone(),
        })
    }

    /// $\exists v\in\mathbb Z\ c$ と同じ、$v$ の無い条件
    fn drop_var(&mut self, v: usize, c: Cond) -> Option<Cond> {
        self.spend(1)?;
        if !c.uses(v) {
            return Some(c);
        }
        let parts = match c {
            Cond::Or(w) => {
                let mut out = Vec::new();
                for c in w {
                    match self.drop_var(v, c)? {
                        Cond::True => return Some(Cond::True),
                        c => out.push(c),
                    }
                }
                return Some(Cond::or(out));
            }
            Cond::And(w) => w,
            c => vec![c],
        };
        let (mut with, free): (Vec<Cond>, Vec<Cond>) = parts.into_iter().partition(|c| c.uses(v));
        self.spend(with.len() + free.len())?;
        // 等式があれば、代入
        if let Some(at) = with.iter().position(|c| matches!(c, Cond::Zero(_, true))) {
            let Cond::Zero(l, _) = with.remove(at) else { return None };
            let a = l.coeff(v);
            // a v = −M
            let t = l.without(v).times(if a > 0 { -1 } else { 1 })?;
            let mut all = free;
            all.push(Cond::div(a.abs(), t.clone(), true));
            for c in &with {
                all.push(c.put(v, a.abs(), &t)?);
            }
            return Some(Cond::and(all));
        }
        // 「または」は外へ出す
        if let Some(at) = with.iter().position(|c| matches!(c, Cond::Or(_))) {
            let Cond::Or(ways) = with.remove(at) else { return None };
            let mut out = Vec::new();
            for w in ways {
                self.spend(with.len())?;
                match self.drop_var(v, Cond::and(with.iter().cloned().chain([w])))? {
                    Cond::True => {
                        out = vec![Cond::True];
                        break;
                    }
                    c => out.push(c),
                }
            }
            return Some(Cond::and(free.into_iter().chain([Cond::or(out)])));
        }
        let found = self.window(v, &with)?;
        Some(Cond::and(free.into_iter().chain([found])))
    }

    /// 「かつ」で並んだ $L>0$・$L\ne0$・$d\mid L$ を満たす整数 $v$ があるか
    fn window(&mut self, v: usize, conds: &[Cond]) -> Option<Cond> {
        let line = |c: &Cond| match c {
            Cond::Pos(l) | Cond::Zero(l, _) | Cond::Div(_, l, _) => Some(l.clone()),
            _ => None,
        };
        let lead = conds.iter().map(|c| line(c).map(|l| l.coeff(v))).collect::<Option<Vec<_>>>()?;
        let l = lead.iter().try_fold(1, |m, a| lcm(m, *a))?;
        // y = l·v とおく。条件ごとの (y の符号, 残りの式)
        let mut period = l;
        let (mut low, mut high) = (Vec::new(), Vec::new());
        let (mut bounded_below, mut bounded_above) = (false, false);
        for (c, a) in conds.iter().zip(&lead) {
            let k = l / a.abs();
            let rest = line(c)?.without(v).times(k)?;
            match c {
                Cond::Pos(_) if *a > 0 => {
                    low.push(rest.times(-1)?);
                    bounded_below = true;
                }
                Cond::Pos(_) => {
                    high.push(rest);
                    bounded_above = true;
                }
                Cond::Zero(..) => {
                    let at = rest.times(-a.signum())?;
                    low.push(at.clone());
                    high.push(at);
                }
                Cond::Div(d, ..) => period = lcm(period, d.checked_mul(k)?)?,
                _ => return None,
            }
        }
        if period > PERIOD {
            return None;
        }
        let try_at = |s: &mut Work, y: &Lin, only: bool| -> Option<Cond> {
            s.spend(conds.len() + 1)?;
            let mut all = vec![Cond::div(l, y.clone(), true)];
            for c in conds.iter().filter(|c| !only || matches!(c, Cond::Div(..))) {
                all.push(c.put(v, l, y)?);
            }
            Some(Cond::and(all))
        };
        let mut out = Vec::new();
        // 片側に限りが無ければ、そちらの遠くで、割り切れる条件だけを見る
        if !bounded_below || !bounded_above {
            for j in 1..=period {
                match try_at(self, &Lin::num(j), true)? {
                    Cond::True => return Some(Cond::True),
                    c => out.push(c),
                }
            }
            return Some(Cond::or(out));
        }
        let up = low.len() <= high.len();
        for end in if up { &low } else { &high } {
            for j in 1..=period {
                match try_at(self, &end.add(if up { j } else { -j })?, false)? {
                    Cond::True => return Some(Cond::True),
                    c => out.push(c),
                }
            }
        }
        Some(Cond::or(out))
    }
}

/// 値の場合分け: 条件と、値 $L/d$
type Cases = Vec<(Cond, Lin, i128)>;

struct Reader<'a> {
    params: &'a Params,
    /// 番号ごとの変数の名前
    names: Vec<String>,
    /// 今の作用域
    scope: Vec<(String, usize)>,
    depth: usize,
}

impl Reader<'_> {
    fn cases(&self, e: &Expr) -> Option<Cases> {
        let one = |l: Lin| Some(vec![(Cond::True, l, 1)]);
        match e {
            Expr::Num(v) => {
                // 2 進の有限小数だけ
                let d = (0..=20).map(|k| 1i64 << k).find(|d| (v * *d as f64).fract() == 0.0)?;
                let n = v * d as f64;
                (n.abs() < 9e15).then(|| vec![(Cond::True, Lin::num(n as i128), i128::from(d))])
            }
            Expr::Var(n) => {
                if let Some((_, k)) = self.scope.iter().rev().find(|s| s.0 == *n) {
                    return one(Lin { of: [(*k, 1)].into_iter().collect(), c: 0 });
                }
                let v = self.params.get(n).filter(|v| v.im == 0.0 && v.re.fract() == 0.0 && v.re.abs() < 9e15)?;
                one(Lin::num(v.re as i128))
            }
            Expr::Neg(a) => self.cases(a)?.into_iter().map(|(g, l, d)| Some((g, l.times(-1)?, d))).collect(),
            Expr::Bin(op @ (BinOp::Add | BinOp::Sub), a, b) => {
                let s = if *op == BinOp::Add { 1 } else { -1 };
                self.pairs(a, b, |p, q| Some((p.0.times(q.1)?.plus(&q.0.times(s * p.1)?)?, p.1.checked_mul(q.1)?)))
            }
            Expr::Bin(BinOp::Mul, a, b) => self.pairs(a, b, |p, q| {
                let (l, k) = if q.0.of.is_empty() { (p.0, q.0.c) } else if p.0.of.is_empty() { (q.0, p.0.c) } else { return None };
                Some((l.times(k)?, p.1.checked_mul(q.1)?))
            }),
            Expr::Bin(BinOp::Div, a, b) => self.pairs(a, b, |p, q| {
                let k = q.0.c;
                if !q.0.of.is_empty() || k == 0 {
                    return None;
                }
                Some((p.0.times(q.1 * k.signum())?, p.1.checked_mul(k.abs())?))
            }),
            Expr::Bin(BinOp::Pow, a, b) => {
                let [(Cond::True, p, 1)] = &self.cases(a)?[..] else { return None };
                let [(Cond::True, q, 1)] = &self.cases(b)?[..] else { return None };
                if p.of.is_empty() && q.of.is_empty() && q.c >= 0 {
                    return one(Lin::num(p.c.checked_pow(u32::try_from(q.c).ok()?)?));
                }
                (q.of.is_empty() && q.c == 1).then(|| vec![(Cond::True, p.clone(), 1)])
            }
            Expr::Call(Func::Mod, v) => {
                let [a, m] = v.as_slice() else { return None };
                let [(Cond::True, m, 1)] = &self.cases(m)?[..] else { return None };
                let m = Some(m.c).filter(|c| m.of.is_empty() && *c > 0 && *c <= CASES as i128)?;
                let mut out = Vec::new();
                for (g, l, d) in self.cases(a)? {
                    if d != 1 {
                        return None;
                    }
                    for r in 0..m {
                        out.push((Cond::and([g.clone(), Cond::div(m, l.add(-r)?, true)]), Lin::num(r), 1));
                    }
                }
                trimmed(out)
            }
            Expr::Call(f @ (Func::Floor | Func::Ceil), v) => {
                let [a] = v.as_slice() else { return None };
                let mut out = Vec::new();
                for (g, l, d) in self.cases(a)? {
                    if d > CASES as i128 {
                        return None;
                    }
                    for r in 0..d {
                        let r = if *f == Func::Floor { -r } else { r };
                        let whole = l.add(r)?;
                        out.push((Cond::and([g.clone(), Cond::div(d, whole.clone(), true)]), whole, d));
                    }
                }
                trimmed(out)
            }
            Expr::Call(Func::Abs, v) => {
                let [a] = v.as_slice() else { return None };
                let mut out = Vec::new();
                for (g, l, d) in self.cases(a)? {
                    let less = Cond::pos(l.times(-1)?);
                    out.push((Cond::and([g.clone(), less.clone().not()?]), l.clone(), d));
                    out.push((Cond::and([g, less]), l.times(-1)?, d));
                }
                trimmed(out)
            }
            Expr::Call(f @ (Func::Max | Func::Min), v) => {
                let mut out = self.cases(v.first()?)?;
                for b in &v[1..] {
                    let mut next = Vec::new();
                    for (g, l, d) in &out {
                        for (h, m, e) in self.cases(b)? {
                            // l/d > m/e
                            let more = Cond::pos(l.times(e)?.plus(&m.times(-d)?)?);
                            let both = Cond::and([g.clone(), h]);
                            let (a, z) = if *f == Func::Max { (more.clone(), more.not()?) } else { (more.clone().not()?, more) };
                            next.push((Cond::and([both.clone(), a]), l.clone(), *d));
                            next.push((Cond::and([both, z]), m, e));
                        }
                    }
                    out = trimmed(next)?;
                }
                Some(out)
            }
            _ => None,
        }
    }

    fn pairs(&self, a: &Expr, b: &Expr, f: impl Fn((Lin, i128), (Lin, i128)) -> Option<(Lin, i128)>) -> Option<Cases> {
        let (a, b) = (self.cases(a)?, self.cases(b)?);
        if a.len() * b.len() > CASES {
            return None;
        }
        let mut out = Vec::new();
        for (g, l, d) in &a {
            for (h, m, e) in &b {
                let (l, d) = f((l.clone(), *d), (m.clone(), *e))?;
                // 約分
                let k = gcd(gcd(l.content(), l.c), d).max(1);
                out.push((Cond::and([g.clone(), h.clone()]), Lin { of: l.of.iter().map(|(v, a)| (*v, a / k)).collect(), c: l.c / k }, d / k));
            }
        }
        trimmed(out)
    }

    fn compare(&self, a: &Expr, r: Rel, b: &Expr) -> Option<Cond> {
        let gap = self.cases(&Expr::Bin(BinOp::Sub, Box::new(a.clone()), Box::new(b.clone())))?;
        let one = |(g, l, _): (Cond, Lin, i128)| {
            let c = match r {
                Rel::Eq => Cond::zero(l, true),
                Rel::Gt => Cond::pos(l),
                Rel::Ge => Cond::pos(l.add(1)?),
                Rel::Lt => Cond::pos(l.times(-1)?),
                Rel::Le => Cond::pos(l.times(-1)?.add(1)?),
            };
            Some(Cond::and([g, c]))
        };
        Some(Cond::or(gap.into_iter().map(one).collect::<Option<Vec<_>>>()?))
    }

    fn formula(&mut self, f: &Formula) -> Option<Cond> {
        Some(match f {
            Formula::True => Cond::True,
            Formula::False => Cond::False,
            Formula::Chain(c) => {
                let one = |(w, r): (&[Expr], &Rel)| self.compare(&w[0], *r, &w[1]);
                Cond::and(c.exprs.windows(2).zip(&c.rels).map(one).collect::<Option<Vec<_>>>()?)
            }
            Formula::Ne(a, b) => self.compare(a, Rel::Eq, b)?.not()?,
            Formula::Not(a) => self.formula(a)?.not()?,
            Formula::And(v) => Cond::and(v.iter().map(|g| self.formula(g)).collect::<Option<Vec<_>>>()?),
            Formula::Or(v) => Cond::or(v.iter().map(|g| self.formula(g)).collect::<Option<Vec<_>>>()?),
            Formula::Implies(a, b) => Cond::or([self.formula(a)?.not()?, self.formula(b)?]),
            Formula::Iff(a, b) => self.same(a, b)?,
            Formula::Xor(a, b) => self.same(a, b)?.not()?,
            Formula::Nand(a, b) => Cond::and([self.formula(a)?, self.formula(b)?]).not()?,
            Formula::Nor(a, b) => Cond::or([self.formula(a)?, self.formula(b)?]).not()?,
            Formula::In(p, s) => self.member(p, s)?,
            Formula::Quant { exists, var, range, body } => {
                let range = range.as_deref()?;
                if !self.whole(range) {
                    return None;
                }
                let k = self.names.len();
                self.names.push(var.clone());
                // 範囲の中の名前は、この量化の外の名前
                let hidden = format!("#{k}");
                self.scope.push((hidden.clone(), k));
                let inside = self.member(&Expr::Var(hidden), range);
                self.scope.pop();
                let inside = inside?;
                self.scope.push((var.clone(), k));
                let body = self.formula(body);
                self.scope.pop();
                let body = body?;
                let body = if *exists { Cond::and([inside, body]) } else { Cond::or([inside.not()?, body]) };
                match body {
                    c @ (Cond::True | Cond::False) => c,
                    c => Cond::Quant(*exists, k, Box::new(c)),
                }
            }
            _ => return None,
        })
    }

    fn same(&mut self, a: &Formula, b: &Formula) -> Option<Cond> {
        let (a, b) = (self.formula(a)?, self.formula(b)?);
        Some(Cond::or([Cond::and([a.clone(), b.clone()]), Cond::and([a.not()?, b.not()?])]))
    }

    /// 集合の元が、いつも整数か
    fn whole(&self, s: &SetE) -> bool {
        match s {
            SetE::Numbers(c) => matches!(c, 'ℤ' | 'ℕ'),
            SetE::Finite(v) => v.iter().all(|e| self.cases(e).is_some_and(|c| c.iter().all(|c| c.2 == 1))),
            SetE::Inter(a, b) => self.whole(a) || self.whole(b),
            SetE::Union(a, b) => self.whole(a) && self.whole(b),
            SetE::Diff(a, _) => self.whole(a),
            SetE::Named(n) => crate::expand::set_def(n).is_some_and(|s| !matches!(s, SetE::Named(_)) && self.whole(&s)),
            SetE::Builder { point: Expr::Var(v), cond } => {
                let mut parts = Vec::new();
                crate::relation::conjuncts(cond, &mut parts);
                parts.iter().any(|c| matches!(c, Formula::In(Expr::Var(w), s) if w == v && self.whole(s)))
            }
            SetE::Empty => true,
            _ => false,
        }
    }

    fn member(&mut self, p: &Expr, s: &SetE) -> Option<Cond> {
        Some(match s {
            SetE::Empty => Cond::False,
            SetE::Numbers('ℝ' | 'ℚ') => {
                self.cases(p)?;
                Cond::True
            }
            SetE::Numbers(c @ ('ℤ' | 'ℕ')) => {
                let least = if *c == 'ℕ' { self.compare(p, Rel::Ge, &Expr::Num(1.0))? } else { Cond::True };
                let whole = self.cases(p)?.into_iter().map(|(g, l, d)| Cond::and([g, Cond::div(d, l, true)]));
                Cond::and([least, Cond::or(whole)])
            }
            SetE::Finite(v) => Cond::or(v.iter().map(|e| self.compare(p, Rel::Eq, e)).collect::<Option<Vec<_>>>()?),
            SetE::Interval { lo, hi, lo_open, hi_open } => {
                let low = match lo.infinity_sign() {
                    Some(k) => if k < 0 { Cond::True } else { Cond::False },
                    None => self.compare(p, if *lo_open { Rel::Gt } else { Rel::Ge }, lo)?,
                };
                let high = match hi.infinity_sign() {
                    Some(k) => if k > 0 { Cond::True } else { Cond::False },
                    None => self.compare(p, if *hi_open { Rel::Lt } else { Rel::Le }, hi)?,
                };
                Cond::and([low, high])
            }
            SetE::Inter(a, b) => Cond::and([self.member(p, a)?, self.member(p, b)?]),
            SetE::Union(a, b) => Cond::or([self.member(p, a)?, self.member(p, b)?]),
            SetE::Diff(a, b) => Cond::and([self.member(p, a)?, self.member(p, b)?.not()?]),
            s => {
                if self.depth > 6 {
                    return None;
                }
                let cond = crate::logic::member(p, s, &crate::expand::set_def).ok()?;
                self.depth += 1;
                let out = self.formula(&cond);
                self.depth -= 1;
                out?
            }
        })
    }
}

/// 起こらない場合を除く
fn trimmed(mut v: Cases) -> Option<Cases> {
    v.retain(|c| c.0 != Cond::False);
    (v.len() <= CASES).then_some(v)
}

/// 文の真偽と、いちばん外の ∀ の反例・∃ の例
pub(super) fn decide(f: &Formula, params: &Params) -> Option<(bool, Vec<(String, String)>)> {
    if !matches!(f, Formula::Quant { range: Some(_), .. }) {
        return None;
    }
    let mut r = Reader { params, names: Vec::new(), scope: Vec::new(), depth: 0 };
    let c = r.formula(&super::induction::unfolded(f))?;
    let judged = |c: &Cond, left: usize| match (Work { left }).plain(c)? {
        Cond::True => Some(true),
        Cond::False => Some(false),
        _ => None,
    };
    let truth = judged(&c, BUDGET)?;
    let mut shown = Vec::new();
    let mut at = c;
    'next: while let Cond::Quant(exists, v, body) = &at {
        if *exists != truth || shown.len() == 4 {
            break;
        }
        for k in (0..=60).flat_map(|k| [k, -k]).skip(1) {
            let there = body.put(*v, 1, &Lin::num(k))?;
            if judged(&there, BUDGET / 20) == Some(truth) {
                shown.push((r.names[*v].clone(), format!("= {k}")));
                at = there;
                continue 'next;
            }
        }
        break;
    }
    Some((truth, shown))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 小さい範囲の総当たりと、消去の答えを比べる（$\exists x\ \forall y$ の閉じた文を、係数を変えながら）
    #[test]
    fn elimination_agrees_with_search() {
        let mut seed = 20261230u64;
        let mut next = |n: i128| {
            seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
            i128::from((seed >> 33) as u32) % n
        };
        let (mut told, mut left) = ([0, 0], 0);
        for _ in 0..200 {
            // 0 ≤ x, y ≤ 11 に限った条件
            let mut atom = || {
                let l = Lin { of: [(0, next(7) - 3), (1, next(7) - 3)].into_iter().filter(|a| a.1 != 0).collect(), c: next(13) - 6 };
                match next(4) {
                    0 => Cond::pos(l),
                    1 => Cond::zero(l, true),
                    2 => Cond::zero(l, false),
                    _ => Cond::div(2 + next(4), l, true),
                }
            };
            let body = Cond::or([Cond::and([atom(), atom()]), Cond::and([atom(), atom()]), atom()]);
            let limit = |v: usize| {
                let x = Lin { of: [(v, 1)].into_iter().collect(), c: 0 };
                Cond::and([Cond::pos(x.add(1).unwrap()), Cond::pos(x.times(-1).unwrap().add(12).unwrap())])
            };
            let inner = Cond::Quant(false, 1, Box::new(Cond::or([limit(1).not().unwrap(), body.clone()])));
            let whole = Cond::Quant(true, 0, Box::new(Cond::and([limit(0), inner])));
            let at = |x: i128, y: i128| body.put(0, 1, &Lin::num(x)).unwrap().put(1, 1, &Lin::num(y)).unwrap() == Cond::True;
            let want = (0..12).any(|x| (0..12).all(|y| at(x, y)));
            let Some(got) = (Work { left: 20_000 }).plain(&whole) else {
                left += 1;
                continue;
            };
            assert_eq!(got, if want { Cond::True } else { Cond::False }, "{body:?}");
            told[usize::from(want)] += 1;
        }
        // 上限で答えなかったものは、多くない
        assert!(told[0] > 40 && told[1] > 20 && left < 60, "{told:?} {left}");
    }
}
