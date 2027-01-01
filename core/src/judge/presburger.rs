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
//! # 実数の変数と床
//!
//! $\forall x\in\mathbb R\ \lfloor2x\rfloor=\lfloor x\rfloor+\lfloor x+\tfrac12\rfloor$、
//! $\forall x\in\mathbb R\ \exists!\,n\in\mathbb Z\ n\le x<n+1$ のように、実数の変数が混ざっても決まる（ワイスプフェニングの方法）。
//!
//! 1. 実数の変数は $x=n+u$（$n\in\mathbb Z$、$0\le u<1$）と書く
//! 2. $A$ を整数の側、$B$ を $u$ だけの側とすると、$A+B>0\Leftrightarrow A+\lceil B\rceil>0$。$\lceil B\rceil$ は有限個の値しか取らないので、
//!    場合に分ければ、条件は「整数だけ」（[`Cond::Pos`] など）と「$u$ だけ」（[`Cond::Real`]）に離れる
//! 3. $u$ は、下の端と上の端の組を全部比べて消す（フーリエ・モツキンの消去）。整数は上と同じ
//!
//! # 1 のべき根のべき
//!
//! $(-1)^L$・$i^L$・$e^{2\pi iL/m}$ の等式は、偏角（1 周を 1 とする）の差が整数になることなので、割り切りの条件になる（[`Reader::turn`]）。
//! $i^n=1\Leftrightarrow4\mid n$。$(-1)^L$ は、L の偶奇で分けて $\pm1$ の値としても使う（$\lfloor\tfrac n2\rfloor=\tfrac{2n-1+(-1)^n}4$）
//!
//! 整数の計算だけで、丸めは無い。桁があふれるか、場合が増えすぎれば決めない

use fieldnum::trees::CollectTree as _;
use crate::eval::Params;
use crate::functions::Func;
use crate::parser::{BinOp, Constant, Expr, Formula, Rel, SetE};
use std::collections::{BTreeMap, BTreeSet};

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
        Some(Lin { of: of.into_iter().filter(|(_, a)| *a != 0).collect_tree(), c: self.c.checked_mul(k)? })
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
    /// 実数の端数 $u$ だけの条件 L > 0（偽なら L ≥ 0）
    Real(Lin, bool),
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
        let of = l.of.iter().map(|(v, a)| (*v, a / g)).collect_tree();
        Cond::Pos(Lin { of, c: -((-l.c).div_euclid(g)) })
    }

    fn zero(l: Lin, yes: bool) -> Cond {
        let g = l.content();
        if g == 0 || l.c % g != 0 {
            return if (g == 0 && l.c == 0) == yes { Cond::True } else { Cond::False };
        }
        Cond::Zero(Lin { of: l.of.iter().map(|(v, a)| (*v, a / g)).collect_tree(), c: l.c / g }, yes)
    }

    fn div(d: i128, l: Lin, yes: bool) -> Cond {
        let truth = |t: bool| if t == yes { Cond::True } else { Cond::False };
        let mut l = Lin { of: l.of.iter().map(|(v, a)| (*v, a.rem_euclid(d))).filter(|(_, a)| *a != 0).collect_tree(), c: l.c.rem_euclid(d) };
        let g = gcd(l.content(), d);
        if l.c % g != 0 {
            return truth(false);
        }
        l = Lin { of: l.of.iter().map(|(v, a)| (*v, a / g)).collect_tree(), c: l.c / g };
        if d == g { truth(true) } else { Cond::Div(d / g, l, yes) }
    }

    fn real(l: Lin, strict: bool) -> Cond {
        let g = l.content();
        if g == 0 {
            return if l.c > 0 || !strict && l.c == 0 { Cond::True } else { Cond::False };
        }
        let g = gcd(g, l.c);
        Cond::Real(Lin { of: l.of.iter().map(|(v, a)| (*v, a / g)).collect_tree(), c: l.c / g }, strict)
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
            Cond::Real(l, strict) => Cond::real(l.times(-1)?, !strict),
            Cond::And(v) => Cond::or(v.into_iter().map(Cond::not).collect::<Option<Vec<_>>>()?),
            Cond::Or(v) => Cond::and(v.into_iter().map(Cond::not).collect::<Option<Vec<_>>>()?),
            Cond::Quant(e, v, b) => Cond::Quant(!e, v, Box::new(b.not()?)),
        })
    }

    fn uses(&self, v: usize) -> bool {
        match self {
            Cond::True | Cond::False => false,
            Cond::Pos(l) | Cond::Zero(l, _) | Cond::Div(_, l, _) | Cond::Real(l, _) => l.of.contains_key(&v),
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
            Cond::Real(l, y) => swap(l)?.map_or_else(|| self.clone(), |l| Cond::real(l, *y)),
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
        let found = if with.iter().all(|c| matches!(c, Cond::Real(..))) { self.between(v, &with)? } else { self.window(v, &with)? };
        Some(Cond::and(free.into_iter().chain([found])))
    }

    /// 「かつ」で並んだ $L>0$・$L\ge0$ を満たす実数 $v$ があるか: どの下の端も、どの上の端より下
    fn between(&mut self, v: usize, conds: &[Cond]) -> Option<Cond> {
        let (mut low, mut high) = (Vec::new(), Vec::new());
        for c in conds {
            let Cond::Real(l, strict) = c else { return None };
            let a = l.coeff(v);
            if a > 0 { &mut low } else { &mut high }.push((a.abs(), l.without(v), *strict));
        }
        self.spend(low.len() * high.len())?;
        // a v + M > 0 と −b v + N > 0 から、b M + a N > 0
        let mut all = Vec::new();
        for (a, m, s) in &low {
            for (b, n, t) in &high {
                match Cond::real(m.times(*b)?.plus(&n.times(*a)?)?, *s || *t) {
                    Cond::False => return Some(Cond::False),
                    c => all.push(c),
                }
            }
        }
        Some(Cond::and(all))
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
    /// 今の作用域（実数の文字は、整数の部分と端数の和）
    scope: Vec<(String, Lin)>,
    /// 端数の番号
    units: BTreeSet<usize>,
    /// 実数の変数の種類（'ℝ' か 'ℚ'）
    kind: Option<char>,
    /// 床・余り・整数の変数など、整数に関わるものが出たか
    whole: bool,
    depth: usize,
}

impl Reader<'_> {
    /// 整数の側と、端数だけの側に分ける
    fn parts(&self, l: &Lin) -> (Lin, Lin) {
        let (b, a): (BTreeMap<_, _>, BTreeMap<_, _>) = l.of.iter().map(|(v, k)| (*v, *k)).partition(|(v, _)| self.units.contains(v));
        (Lin { of: a, c: l.c }, Lin { of: b, c: 0 })
    }

    /// 端数だけの側 $B$ の、$m\,k\le r+B<m(k+1)$（$k=\lfloor\frac{r+B}m\rfloor$）の場合分け
    fn steps(b: &Lin, r: i128, m: i128) -> Option<Vec<(Cond, i128)>> {
        let low: i128 = b.of.values().filter(|k| **k < 0).sum();
        let high: i128 = b.of.values().filter(|k| **k > 0).sum();
        let (from, to) = ((r + low).div_euclid(m), (r + high).div_euclid(m));
        if to - from >= CASES as i128 {
            return None;
        }
        (from..=to).map(|k| Some((Cond::and([Cond::real(b.add(r - m * k)?, false), Cond::real(b.times(-1)?.add(m * (k + 1) - r)?, true)]), k))).collect()
    }

    /// $L>0$（`yes` でなければ $L\le0$）
    fn over(&self, l: &Lin, yes: bool) -> Option<Cond> {
        let (a, b) = self.parts(l);
        if b.of.is_empty() {
            let c = Cond::pos(a);
            return if yes { Some(c) } else { c.not() };
        }
        if !yes {
            // −A − B ≥ 0 ⇔ −A + ⌊−B⌋ ≥ 0
            let (a, b) = (a.times(-1)?, b.times(-1)?);
            let all = Self::steps(&b, 0, 1)?.into_iter().map(|(g, k)| Some(Cond::and([g, Cond::pos(a.add(k + 1)?)])));
            return Some(Cond::or(all.collect::<Option<Vec<_>>>()?));
        }
        // A + B > 0 ⇔ A − ⌊−B⌋ > 0
        let all = Self::steps(&b.times(-1)?, 0, 1)?.into_iter().map(|(g, k)| Some(Cond::and([g, Cond::pos(a.add(-k)?)])));
        Some(Cond::or(all.collect::<Option<Vec<_>>>()?))
    }

    /// $L$ が $d$ の倍数（$d=0$ なら $L=0$）か。`yes` でなければ、その否定
    fn multiple(&self, d: i128, l: &Lin, yes: bool) -> Option<Cond> {
        // L と −L は同じ条件。外側の文字の係数を正にそろえる（y − x ∈ ℤ も x − y ∈ ℤ と同じ道に）
        let l = &if l.of.values().next().is_some_and(|k| *k < 0) { l.times(-1)? } else { l.clone() };
        let (a, b) = self.parts(l);
        let whole = |a: Lin| if d == 0 { Cond::zero(a, yes) } else { Cond::div(d, a, yes) };
        if b.of.is_empty() {
            return Some(whole(a));
        }
        let mut all = Vec::new();
        for (g, k) in Self::steps(&b, 0, 1)? {
            let exact = Cond::real(b.times(-1)?.add(k)?, false);
            if !yes {
                all.push(Cond::and([g.clone(), exact.clone().not()?]));
            }
            all.push(Cond::and([g, exact, whole(a.add(k)?)]));
        }
        Some(Cond::or(all))
    }

    /// $\lfloor L/d\rfloor$ の場合分け
    fn floor(&self, l: &Lin, d: i128) -> Option<Vec<(Cond, Lin)>> {
        if d > CASES as i128 {
            return None;
        }
        let (a, b) = self.parts(l);
        let mut out = Vec::new();
        for r in 0..d {
            // A = d q + r。値は q + ⌊(r + B)/d⌋（分母 d のまま返す）
            let rest = Cond::div(d, a.add(-r)?, true);
            if rest == Cond::False {
                continue;
            }
            for (g, k) in Self::steps(&b, r, d)? {
                out.push((Cond::and([rest.clone(), g]), a.add(d * k - r)?));
            }
        }
        Some(out)
    }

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
                if let Some((_, l)) = self.scope.iter().rev().find(|s| s.0 == *n) {
                    return one(l.clone());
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
                if p.of.is_empty() && p.c == -1 && self.parts(q).1.of.is_empty() {
                    return Some(vec![(Cond::div(2, q.clone(), true), Lin::num(1), 1), (Cond::div(2, q.add(1)?, true), Lin::num(-1), 1)]);
                }
                (q.of.is_empty() && q.c == 1).then(|| vec![(Cond::True, p.clone(), 1)])
            }
            Expr::Call(Func::Mod, v) => {
                let [a, m] = v.as_slice() else { return None };
                let [(Cond::True, m, 1)] = &self.cases(m)?[..] else { return None };
                let m = Some(m.c).filter(|c| m.of.is_empty() && *c > 0 && *c <= CASES as i128)?;
                let mut out = Vec::new();
                for (g, l, d) in self.cases(a)? {
                    if d != 1 || !self.parts(&l).1.of.is_empty() {
                        // a − m⌊a/m⌋
                        for (h, q) in self.floor(&l, d.checked_mul(m)?)? {
                            // q は分母 d m
                            out.push((Cond::and([g.clone(), h]), l.plus(&q.times(-1)?)?, d));
                        }
                        continue;
                    }
                    for r in 0..m {
                        out.push((Cond::and([g.clone(), Cond::div(m, l.add(-r)?, true)]), Lin::num(r), 1));
                    }
                }
                trimmed(out)
            }
            Expr::Call(f @ (Func::Floor | Func::Ceil), v) => {
                let [a] = v.as_slice() else { return None };
                // ⌈a⌉ = −⌊−a⌋
                let s = if *f == Func::Floor { 1 } else { -1 };
                let mut out = Vec::new();
                for (g, l, d) in self.cases(a)? {
                    for (h, q) in self.floor(&l.times(s)?, d)? {
                        out.push((Cond::and([g.clone(), h]), q.times(s)?, d));
                    }
                }
                trimmed(out)
            }
            Expr::Call(Func::Abs, v) => {
                let [a] = v.as_slice() else { return None };
                let mut out = Vec::new();
                for (g, l, d) in self.cases(a)? {
                    let back = l.times(-1)?;
                    out.push((Cond::and([g.clone(), self.over(&back, false)?]), l.clone(), d));
                    out.push((Cond::and([g, self.over(&back, true)?]), back, d));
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
                            let gap = l.times(e)?.plus(&m.times(-d)?)?;
                            let both = Cond::and([g.clone(), h]);
                            let (a, z) = (self.over(&gap, *f == Func::Max)?, self.over(&gap, *f != Func::Max)?);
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
                out.push((Cond::and([g.clone(), h.clone()]), Lin { of: l.of.iter().map(|(v, a)| (*v, a / k)).collect_tree(), c: l.c / k }, d / k));
            }
        }
        trimmed(out)
    }

    /// 絶対値 1 の数 $e^{2\pi iL/d}$ の (L, d)。整数の 1 次式の肩の $(-1)^L$・$i^L$・$e^{i\pi\cdots}$ と、その積・商・符号
    fn turn(&self, e: &Expr) -> Option<(Lin, i128)> {
        let joined = |a: (Lin, i128), b: (Lin, i128), s: i128| Some((a.0.times(b.1)?.plus(&b.0.times(s.checked_mul(a.1)?)?)?, a.1.checked_mul(b.1)?));
        match e {
            Expr::Num(v) if *v == 1.0 => Some((Lin::num(0), 1)),
            Expr::Num(v) if *v == -1.0 => Some((Lin::num(1), 2)),
            Expr::Const(Constant::I) => Some((Lin::num(1), 4)),
            Expr::Neg(a) => joined(self.turn(a)?, (Lin::num(1), 2), 1),
            Expr::Bin(BinOp::Mul, a, b) => joined(self.turn(a)?, self.turn(b)?, 1),
            Expr::Bin(BinOp::Div, a, b) => joined(self.turn(a)?, self.turn(b)?, -1),
            Expr::Bin(BinOp::Pow, a, b) if **a == Expr::Const(Constant::E) => self.half_turns(b),
            Expr::Call(Func::Exp, v) => self.half_turns(v.first()?),
            Expr::Bin(BinOp::Pow, a, b) => {
                let (base, d) = self.turn(a)?;
                // 整数の肩だけ（$(e^{2\pi i})^{1/2}$ は主値の取り方で変わる）
                let [(Cond::True, k, 1)] = &self.cases(b)?[..] else { return None };
                (base.of.is_empty() && self.parts(k).1.of.is_empty()).then_some(())?;
                Some((k.times(base.c)?, d))
            }
            _ => None,
        }
    }

    /// 肩 $i\pi\cdot\frac Ld$ の、1 周を 1 とした偏角 $\frac L{2d}$
    fn half_turns(&self, e: &Expr) -> Option<(Lin, i128)> {
        /// 積の因子（割るほうは false）
        fn factors<'e>(e: &'e Expr, up: bool, out: &mut Vec<(&'e Expr, bool)>) {
            match e {
                Expr::Bin(op @ (BinOp::Mul | BinOp::Div), a, b) => {
                    factors(a, up, out);
                    factors(b, up == (*op == BinOp::Mul), out);
                }
                _ => out.push((e, up)),
            }
        }
        match e {
            Expr::Neg(a) => self.half_turns(a).and_then(|(l, d)| Some((l.times(-1)?, d))),
            Expr::Bin(op @ (BinOp::Add | BinOp::Sub), a, b) => {
                let ((l, d), (m, k)) = (self.half_turns(a)?, self.half_turns(b)?);
                Some((l.times(k)?.plus(&m.times(if *op == BinOp::Add { d } else { -d })?)?, d.checked_mul(k)?))
            }
            _ => {
                let mut v = Vec::new();
                factors(e, true, &mut v);
                for unit in [Constant::I, Constant::Pi] {
                    let at = v.iter().position(|(e, up)| *up && **e == Expr::Const(unit))?;
                    v.remove(at);
                }
                let rest = v.into_iter().fold(Expr::Num(1.0), |a, (b, up)| Expr::Bin(if up { BinOp::Mul } else { BinOp::Div }, Box::new(a), Box::new(b.clone())));
                let [(Cond::True, l, d)] = &self.cases(&rest)?[..] else { return None };
                self.parts(l).1.of.is_empty().then_some((l.clone(), d.checked_mul(2)?))
            }
        }
    }

    /// `yes` でなければ、否定（値の場合分けは重なりも漏れも無いので、場合ごとに否定すればよい）
    fn compare(&self, a: &Expr, r: Rel, b: &Expr, yes: bool) -> Option<Cond> {
        if let (Rel::Eq, Some((l, d)), Some((m, k))) = (r, self.turn(a), self.turn(b)) {
            return self.multiple(d.checked_mul(k)?, &l.times(k)?.plus(&m.times(-d)?)?, yes);
        }
        let gap = self.cases(&Expr::Bin(BinOp::Sub, Box::new(a.clone()), Box::new(b.clone())))?;
        let one = |(g, l, _): (Cond, Lin, i128)| {
            let c = match r {
                Rel::Eq => self.multiple(0, &l, yes)?,
                Rel::Gt => self.over(&l, yes)?,
                Rel::Le => self.over(&l, !yes)?,
                Rel::Lt => self.over(&l.times(-1)?, yes)?,
                Rel::Ge => self.over(&l.times(-1)?, !yes)?,
            };
            Some(Cond::and([g, c]))
        };
        Some(Cond::or(gap.into_iter().map(one).collect::<Option<Vec<_>>>()?))
    }

    /// 文（`yes` でなければ、その否定）を条件に
    fn formula(&mut self, f: &Formula, yes: bool) -> Option<Cond> {
        let all = |v: Vec<Cond>, and: bool| if and == yes { Cond::and(v) } else { Cond::or(v) };
        Some(match f {
            Formula::True | Formula::False => if (*f == Formula::True) == yes { Cond::True } else { Cond::False },
            Formula::Chain(c) => {
                let one = |(w, r): (&[Expr], &Rel)| self.compare(&w[0], *r, &w[1], yes);
                all(c.exprs.windows(2).zip(&c.rels).map(one).collect::<Option<Vec<_>>>()?, true)
            }
            Formula::Ne(a, b) => self.compare(a, Rel::Eq, b, !yes)?,
            Formula::Not(a) => self.formula(a, !yes)?,
            Formula::And(v) => all(v.iter().map(|g| self.formula(g, yes)).collect::<Option<Vec<_>>>()?, true),
            Formula::Or(v) => all(v.iter().map(|g| self.formula(g, yes)).collect::<Option<Vec<_>>>()?, false),
            Formula::Implies(a, b) => all(vec![self.formula(a, !yes)?, self.formula(b, yes)?], false),
            Formula::Iff(a, b) => self.same(a, b, yes)?,
            Formula::Xor(a, b) => self.same(a, b, !yes)?,
            Formula::Nand(a, b) => all(vec![self.formula(a, !yes)?, self.formula(b, !yes)?], false),
            Formula::Nor(a, b) => all(vec![self.formula(a, !yes)?, self.formula(b, !yes)?], true),
            Formula::In(p, s) => self.member(p, s, yes)?,
            Formula::Quant { exists, var, range, body } => {
                let real = SetE::Numbers('ℝ');
                let range = range.as_deref().unwrap_or(&real);
                let k = self.names.len();
                self.names.push(var.clone());
                let mut own = Lin { of: [(k, 1)].into_iter().collect_tree(), c: 0 };
                let whole = self.whole(range);
                if whole {
                    self.whole = true;
                } else {
                    let kind = dense(range, 0)?;
                    if *self.kind.get_or_insert(kind) != kind {
                        return None;
                    }
                    self.names.push(var.clone());
                    self.units.insert(k + 1);
                    own.of.insert(k + 1, 1);
                }
                // 範囲の中の名前は、この量化の外の名前
                let hidden = format!("#{k}");
                self.scope.push((hidden.clone(), own.clone()));
                let exists = *exists == yes;
                let inside = self.member(&Expr::Var(hidden), range, exists);
                self.scope.pop();
                let mut inside = vec![inside?];
                if !whole {
                    // 0 ≤ u < 1
                    let u = Lin { of: [(k + 1, 1)].into_iter().collect_tree(), c: 0 };
                    for c in [Cond::real(u.clone(), false), Cond::real(u.times(-1)?.add(1)?, true)] {
                        inside.push(if exists { c } else { c.not()? });
                    }
                }
                self.scope.push((var.clone(), own));
                let body = self.formula(body, yes);
                self.scope.pop();
                inside.push(body?);
                let mut out = if exists { Cond::and(inside) } else { Cond::or(inside) };
                for v in if whole { k..k + 1 } else { k..k + 2 }.rev() {
                    out = match out {
                        c @ (Cond::True | Cond::False) => c,
                        c => Cond::Quant(exists, v, Box::new(c)),
                    };
                }
                out
            }
            _ => return None,
        })
    }

    fn same(&mut self, a: &Formula, b: &Formula, yes: bool) -> Option<Cond> {
        Some(Cond::or([Cond::and([self.formula(a, true)?, self.formula(b, yes)?]), Cond::and([self.formula(a, false)?, self.formula(b, !yes)?])]))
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
                parts.iter().any(|c| match c {
                    Formula::In(Expr::Var(w), s) => w == v && self.whole(s),
                    // $4\mathbb Z+1$ は $\frac{v-1}4\in\mathbb Z$。ずれと間が整数なら、元は整数
                    Formula::In(Expr::Bin(BinOp::Div, top, m), s) => {
                        let integer = |e: &Expr| !e.uses_var(v) && self.cases(e).is_some_and(|c| c.iter().all(|c| c.2 == 1));
                        matches!(&**top, Expr::Bin(BinOp::Sub, w, a) if matches!(&**w, Expr::Var(w) if w == v) && integer(a)) && integer(m) && self.whole(s)
                    }
                    _ => false,
                })
            }
            SetE::Empty => true,
            _ => false,
        }
    }

    fn member(&mut self, p: &Expr, s: &SetE, yes: bool) -> Option<Cond> {
        let truth = |t: bool| if t == yes { Cond::True } else { Cond::False };
        let all = |v: Vec<Cond>, and: bool| if and == yes { Cond::and(v) } else { Cond::or(v) };
        Some(match s {
            SetE::Empty => truth(false),
            // 端数の無い数は有理数。実数の変数が有理数かは、1 次式では書けない
            SetE::Numbers(c @ ('ℝ' | 'ℚ')) => {
                let v = self.cases(p)?;
                if *c == 'ℚ' && !matches!(p, Expr::Var(n) if n.starts_with('#')) && v.iter().any(|(_, l, _)| !self.parts(l).1.of.is_empty()) {
                    return None;
                }
                truth(true)
            }
            SetE::Numbers(c @ ('ℤ' | 'ℕ')) => {
                self.whole = true;
                let least = if *c == 'ℕ' { self.compare(p, Rel::Ge, &Expr::Num(1.0), yes)? } else { truth(true) };
                let whole = self.cases(p)?.into_iter().map(|(g, l, d)| Some(Cond::and([g, self.multiple(d, &l, yes)?]))).collect::<Option<Vec<_>>>()?;
                all(vec![least, Cond::or(whole)], true)
            }
            SetE::Finite(v) => all(v.iter().map(|e| self.compare(p, Rel::Eq, e, yes)).collect::<Option<Vec<_>>>()?, false),
            SetE::Interval { lo, hi, lo_open, hi_open } => {
                let low = match lo.infinity_sign() {
                    Some(k) => truth(k < 0),
                    None => self.compare(p, if *lo_open { Rel::Gt } else { Rel::Ge }, lo, yes)?,
                };
                let high = match hi.infinity_sign() {
                    Some(k) => truth(k > 0),
                    None => self.compare(p, if *hi_open { Rel::Lt } else { Rel::Le }, hi, yes)?,
                };
                all(vec![low, high], true)
            }
            SetE::Inter(a, b) => all(vec![self.member(p, a, yes)?, self.member(p, b, yes)?], true),
            SetE::Union(a, b) => all(vec![self.member(p, a, yes)?, self.member(p, b, yes)?], false),
            SetE::Diff(a, b) => all(vec![self.member(p, a, yes)?, self.member(p, b, !yes)?], true),
            s => {
                if self.depth > 6 {
                    return None;
                }
                let cond = crate::logic::member(p, s, &crate::expand::set_def).ok()?;
                self.depth += 1;
                let out = self.formula(&cond, yes);
                self.depth -= 1;
                out?
            }
        })
    }
}

/// 区間でできた範囲なら、実数の範囲（'ℝ'）か有理数だけの範囲（'ℚ'）か。
/// 1 次式の文では、全部が有理数の文と全部が実数の文は答えが同じ。混ざると違う（$\forall x\in\mathbb R\ \exists q\in\mathbb Q\ x=q$ は偽）ので、混ぜない
fn dense(s: &SetE, depth: usize) -> Option<char> {
    let go = |s: &SetE| dense(s, depth);
    match s {
        SetE::Numbers(c @ ('ℝ' | 'ℚ')) => Some(*c),
        SetE::Interval { .. } => Some('ℝ'),
        SetE::Union(a, b) => go(a).filter(|k| go(b) == Some(*k)),
        SetE::Inter(a, b) => Some(if [go(a)?, go(b)?].contains(&'ℚ') { 'ℚ' } else { 'ℝ' }),
        SetE::Diff(a, b) => go(a).filter(|_| go(b) == Some('ℝ') || matches!(&**b, SetE::Finite(_) | SetE::Numbers('ℤ' | 'ℕ'))),
        SetE::Named(n) => dense(&crate::expand::set_def(n).filter(|_| depth < 6)?, depth + 1),
        _ => None,
    }
}

/// 床・天井・余りがあるか
fn stepped(f: &Formula) -> bool {
    let found = std::cell::Cell::new(false);
    f.rewrite_exprs(&|e| {
        found.set(found.get() || matches!(e, Expr::Call(Func::Floor | Func::Ceil | Func::Mod, _)));
        None
    });
    found.get()
}

/// 起こらない場合を除く
fn trimmed(mut v: Cases) -> Option<Cases> {
    v.retain(|c| c.0 != Cond::False);
    (v.len() <= CASES).then_some(v)
}

/// 文の真偽と、いちばん外の ∀ の反例・∃ の例
pub(super) fn decide(f: &Formula, params: &Params) -> Option<(bool, Vec<(String, String)>)> {
    let Formula::Quant { exists, .. } = f else { return None };
    let f = super::induction::unfolded(f);
    let mut r = Reader { params, names: Vec::new(), scope: Vec::new(), units: BTreeSet::new(), kind: None, whole: false, depth: 0 };
    // ∀ の文は、否定（∃ の文）で。場合分けが「または」のまま、量化の外へ出る
    let c = r.formula(&f, *exists)?;
    // 実数の変数だけの 1 次の文は、ほかの道で
    if !r.units.is_empty() && !r.whole && !stepped(&f) {
        return None;
    }
    let judged = |c: &Cond, left: usize| match (Work { left }).plain(c)? {
        Cond::True => Some(true),
        Cond::False => Some(false),
        _ => None,
    };
    let some = judged(&c, BUDGET)?;
    let mut shown = Vec::new();
    let mut at = c;
    'next: while let Cond::Quant(true, v, body) = &at {
        if !some || shown.len() == 4 {
            break;
        }
        let real = r.units.contains(&(v + 1));
        for k in (0..=60).flat_map(|k| [k, -k]).skip(1) {
            let there = body.put(*v, 1, &Lin::num(k))?;
            // 実数の値は、小さいところでは端数も選ぶ
            let parts: &[(i128, i128)] = if real && k.abs() <= 3 { &[(0, 1), (1, 2), (1, 3), (2, 3), (1, 4), (3, 4), (1, 5), (4, 5), (1, 10), (9, 10)] } else { &[(0, 1)] };
            for &(p, q) in parts {
                let there = match &there {
                    Cond::Quant(true, u, b) if *u == v + 1 => b.put(*u, q, &Lin::num(p))?,
                    c => c.clone(),
                };
                if judged(&there, BUDGET / 20) == Some(true) {
                    let top = k * q + p;
                    shown.push((r.names[*v].clone(), if q == 1 { format!("= {top}") } else { format!("= {top}/{q}") }));
                    at = there;
                    continue 'next;
                }
            }
        }
        break;
    }
    Some((some == *exists, shown))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 床のある実数の文: 真と言った文は、細かい点の全部で成り立ち、偽と言った文は、反例で本当に外れる
    #[test]
    fn floors_agree_with_points() {
        let mut seed = 20261231u64;
        let mut next = |n: i128| {
            seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
            i128::from((seed >> 33) as u32) % n
        };
        let floor = |a: i128, c: i128, d: i128| format!("floor(({a}*x+({c}))/({d}))");
        let mut told = [0, 0];
        for k in 0..120 {
            let (a, c, d) = (1 + next(3), next(5) - 2, 1 + next(3));
            // 半分は、本当に成り立つ形（ずらした床・エルミートの恒等式）から作る
            let row = match k % 4 {
                0 => format!("{} = {} + {c}", floor(a, c * d, d), floor(a, 0, d)),
                1 => format!("floor({a}*x+({c})) = floor(x+({c})) + {}", (1..a).map(|j| format!("floor(x+{j}/{a})")).chain(["0".to_string()]).collect::<Vec<_>>().join("+")),
                2 => format!("{} <= {} + {}", floor(a, c, d), floor(next(4), next(3), 1 + next(2)), next(3)),
                _ => format!("{} - {} >= {}", floor(a, 0, d), floor(next(3), c, 2), -next(3)),
            };
            let body = crate::parser::parse_formula(&row, &["x".to_string()]).unwrap();
            let whole = Formula::Quant { exists: false, var: "x".into(), range: None, body: Box::new(body.clone()) };
            let Some((truth, shown)) = decide(&whole, &Params::new()) else { panic!("決まらない: {row}") };
            let at = |x: Expr| crate::belongs::holds(&super::super::fill(&body, "x", &x), &Params::new());
            let part = |p: i128, q: i128| Expr::Bin(BinOp::Div, Box::new(if p < 0 { Expr::Neg(Box::new(Expr::Num(-p as f64))) } else { Expr::Num(p as f64) }), Box::new(Expr::Num(q as f64)));
            if truth {
                for p in -40..=40 {
                    assert_ne!(at(part(p, 12)), Some(false), "{row}: x = {p}/12");
                }
            } else if let Some((_, v)) = shown.first() {
                let (p, q) = v[2..].split_once('/').unwrap_or((&v[2..], "1"));
                assert_eq!(at(part(p.parse().unwrap(), q.parse().unwrap())), Some(false), "{row}: x {v}");
            } else {
                assert!((-1200..=1200).any(|p| at(part(p, 12)) == Some(false)), "{row}");
            }
            told[usize::from(truth)] += 1;
        }
        assert!(told[0] > 20 && told[1] > 20, "{told:?}");
    }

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
