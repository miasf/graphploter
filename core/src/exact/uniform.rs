//! 一様なノルムの極限 $\lim_{n\to\infty}\sup_{x\in I}|g(x,n)|$ の、丸めない値（一様収束の定義の式）。
//!
//! 中身が $\prod_jb_j(x,n)^{p_j(n)}\cdot e^{u(x,n)}$ の形なら、上限は区間の端での極限と、$g\ne0$ の停留点（対数微分 $\sum_jp_j\frac{b_j'}{b_j}+u'=0$ の解）での
//! 値の最大になる。停留点は $n$ の式のまま求め、$n$ が十分大きいときに区間の中にあるかを符号で決めてから、それぞれの値の極限を比べる。
//! 解き切れない形・符号の決まらない形は答えない（候補が欠けたままの最大は出さない）

use super::commands::expand;
use super::convert::Converter;
use super::diff::{diff, subst, subst_checked};
use super::gruntz::{limit_inf, sign_at_infinity};
use super::limit::Lim;
use super::term::{add, mul, neg, pow, sub, Atom, Term};
use super::uniform_gap::Fate;
use super::Stop;
use crate::functions::Func;
use crate::parser::Expr;

fn stop() -> Stop {
    Stop::NotFound("この形の、上限の極限は、まだ厳密に計算できません".into())
}

fn has(t: &Term, x: &str) -> bool {
    super::circle::uses(t, x)
}

/// 区間の端
#[derive(Clone, Debug)]
pub(crate) enum End {
    At(Term),
    Far(i32),
}

/// 掛かっているもの: $b^p$（$b$ は $e$ でない）と、$e$ の肩の和
struct Product {
    parts: Vec<(Term, Term)>,
    lift: Term,
}

/// 項の、$x$ の単項式（係数、肩）
type Monomials = Vec<(Term, Term)>;

struct Work<'a> {
    x: &'a str,
    n: &'a str,
    span: [End; 2],
}

/// 極限の中身 `body` が sup・max なら、その極限。当てはまらなければ None
pub(super) fn limit_of(c: &mut Converter, n: &str, body: &Expr) -> Option<Result<Term, Stop>> {
    let Expr::Binder { op, var: x, args, body: inside } = body else { return None };
    let ([lo, hi, ..], true) = (args.as_slice(), matches!(op.as_str(), "sup" | "max") && x != n) else { return None };
    let own = |v: &str| (v.to_string(), Term::Sym(v.into()));
    let mut end = |e: &Expr| match e.infinity_sign() {
        Some(s) => Some(End::Far(s)),
        None => c.term_with(vec![own(n)], e).ok().map(End::At),
    };
    let span = [end(lo)?, end(hi)?];
    let g = c.term_with(vec![own(x), own(n)], inside).ok()?;
    match super::uniform_gap::quick(&g, x, n, &span) {
        Some(Fate::Zero) => return Some(Ok(Term::zero())),
        Some(_) => return None,
        None => {}
    }
    let work = Work { x, n, span };
    match work.run(&g) {
        Err(Stop::NotFound(_)) => match super::uniform_gap::fate(&g, x, n, &work.span) {
            Some(Fate::Zero) => Some(Ok(Term::zero())),
            Some(Fate::Away { limit: Lim::PlusInf | Lim::MinusInf, .. }) => Some(Err(Stop::NotExist("+∞ に発散します".into()))),
            _ => None,
        },
        r => Some(r),
    }
}

/// `u` が、$n$ が十分大きいとき区間の内側で 0 にならなければ、その符号
pub(super) fn keeps_sign(u: &Term, x: &str, n: &str, span: &[End; 2]) -> Option<i32> {
    let work = Work { x, n, span: span.clone() };
    work.smooth(u).ok()?;
    work.kept(u).ok().filter(|s| *s != 0)
}

/// $\sup_{x\in I}\lvert g\rvert$ の極限。端と停留点の値で決まるときだけ
pub(super) fn sup_limit_plain(g: &Term, x: &str, n: &str, span: &[End; 2]) -> Option<Result<Term, String>> {
    let whole = Term::Fn(Func::Abs, vec![g.clone()]);
    match (Work { x, n, span: span.clone() }).run(&whole) {
        Ok(t) => Some(Ok(t)),
        Err(Stop::NotExist(why)) => Some(Err(why)),
        Err(_) => None,
    }
}

/// 展開の済んだ中身 `g`（文字 `x`・`n`）の、区間 `span` での大きさの上限の、$n\to\infty$ の極限。決まらなければ None、限りなく大きくなれば Err
pub(crate) fn sup_limit(g: &Term, x: &str, n: &str, span: [End; 2]) -> Option<Result<Term, String>> {
    match super::uniform_gap::quick(g, x, n, &span) {
        Some(Fate::Zero) => return Some(Ok(Term::zero())),
        Some(_) => return None,
        None => {}
    }
    let work = Work { x, n, span };
    match work.run(g) {
        Ok(t) => Some(Ok(t)),
        Err(Stop::NotExist(why)) => Some(Err(why)),
        Err(_) => match super::uniform_gap::fate(g, x, n, &work.span)? {
            Fate::Zero => Some(Ok(Term::zero())),
            Fate::Away { limit: Lim::PlusInf | Lim::MinusInf, .. } => Some(Err("+∞ に発散します".into())),
            Fate::Away { .. } | Fate::Spread { .. } => None,
        },
    }
}

/// $u/v$（$u$・$v$ は積の形で、区間で正）の、区間の全部での極限が 1 で、$v$ が番号によらず有界か。
/// $\lvert u-v\rvert=v\left\lvert\frac uv-1\right\rvert$ なので、差の上限は 0 に近づく
pub(super) fn ratio_settles(u: &Term, v: &Term, x: &str, n: &str, span: &[End; 2]) -> Option<bool> {
    let work = Work { x, n, span: span.clone() };
    let mut p = Product { parts: Vec::new(), lift: Term::zero() };
    work.split(u, &Term::one(), &mut p).ok()?;
    work.split(v, &Term::int(-1), &mut p).ok()?;
    p.lift = expand(&p.lift);
    for (b, _) in &p.parts {
        if work.kept(b).ok()? <= 0 {
            return None;
        }
    }
    let one = |l: &Lim| matches!(l, Lim::Value(v) if v.is_one() || sub(v.clone(), Term::one()).is_zero());
    if !work.candidates(&p).ok()?.iter().all(one) {
        return Some(false);
    }
    let mut q = Product { parts: Vec::new(), lift: Term::zero() };
    work.split(v, &Term::one(), &mut q).ok()?;
    work.largest(&q).ok().map(|_| true)
}

impl Work<'_> {
    /// $n$ が十分大きいときの符号
    fn sign(&self, t: &Term) -> Result<i32, Stop> {
        let t = expand(t);
        if t.is_zero() {
            return Ok(0);
        }
        if !has(&t, self.n) {
            return super::extremum::sign(&t).ok_or_else(stop);
        }
        sign_at_infinity(&t, self.n)
    }

    fn run(&self, g: &Term) -> Result<Term, Stop> {
        if let [End::At(a), End::At(b)] = &self.span {
            if self.sign(&sub(b.clone(), a.clone()))? <= 0 {
                return Err(stop());
            }
        }
        let mut p = Product { parts: Vec::new(), lift: Term::zero() };
        let whole = matches!(g, Term::Fn(Func::Abs, _));
        self.split(g, &Term::one(), &mut p)?;
        // 絶対値の付いていない上限は、中身が負にならないときだけ同じ
        if !whole {
            for (b, e) in &p.parts {
                let even = e.as_rat().and_then(super::num::as_int).is_some_and(|k| (k % super::num::Int::from(2)).is_zero());
                if !even && self.kept(b)? <= 0 {
                    return Err(stop());
                }
            }
        }
        // 値の幅の決まった因子を、その上限に替えたもの（大きい方）が 0 に行けば、0
        let (free, wavy): (Vec<_>, Vec<_>) = p.parts.iter().cloned().partition(|(b, _)| !matches!(b, Term::Fn(Func::Sin | Func::Cos | Func::Tanh | Func::Atan, _)) || !has(b, self.x));
        if !wavy.is_empty() {
            let mut parts = free;
            for (b, e) in &wavy {
                if self.sign(e)? <= 0 {
                    return Err(stop());
                }
                if matches!(b, Term::Fn(Func::Atan, _)) {
                    parts.push((mul(vec![Term::rat(1, 2), Term::Atom(Atom::Pi)]), e.clone()));
                }
            }
            let above = self.largest(&Product { parts, lift: p.lift.clone() })?;
            return if above.is_zero() { Ok(above) } else { Err(stop()) };
        }
        self.largest(&p)
    }

    /// 端の極限と停留点の値の、極限の最大
    fn largest(&self, p: &Product) -> Result<Term, Stop> {
        let mut best = Term::zero();
        for v in self.candidates(p)? {
            match v {
                Lim::Value(v) => {
                    if self.sign(&sub(v.clone(), best.clone()))? > 0 {
                        best = v;
                    }
                }
                _ => return Err(Stop::NotExist("+∞ に発散します".into())),
            }
        }
        Ok(best)
    }

    /// 端と停留点での大きさの、番号についての極限
    fn candidates(&self, p: &Product) -> Result<Vec<Lim>, Stop> {
        for (b, e) in &p.parts {
            self.smooth(b)?;
            // 分母の零点が区間の中にあれば、上限は有限でない（ここでは言い切らない）
            if has(b, self.x) && self.sign(e)? <= 0 && !self.zeros(b)?.is_empty() {
                return Err(stop());
            }
        }
        self.smooth(&p.lift)?;
        let mut all = vec![self.ending(p, 0)?, self.ending(p, 1)?];
        let bases: Vec<&(Term, Term)> = p.parts.iter().filter(|(b, _)| has(b, self.x)).collect();
        let others = |k: usize| bases.iter().enumerate().filter(|(j, _)| *j != k).map(|(_, (b, _))| b.clone()).collect::<Vec<_>>();
        let slope = |t: &Term| diff(t, self.x).map_err(|_| stop());
        let mut sum = Vec::new();
        for (k, (b, e)) in bases.iter().enumerate() {
            sum.push(mul([vec![e.clone(), slope(b)?], others(k)].concat()));
        }
        sum.push(mul([vec![slope(&p.lift)?], others(usize::MAX)].concat()));
        let top = expand(&add(sum));
        // 恒等的に 0 なら、値は x によらない（端の値と同じ）
        if !top.is_zero() {
            for r in self.zeros(&top)? {
                all.push(self.value(p, &r)?);
            }
        }
        Ok(all)
    }

    /// 積に分ける。`power` は外の肩
    fn split(&self, t: &Term, power: &Term, out: &mut Product) -> Result<(), Stop> {
        match t {
            Term::Mul(v) => v.iter().try_for_each(|t| self.split(t, power, out)),
            Term::Fn(Func::Abs, a) if a.len() == 1 => self.split(&a[0], power, out),
            Term::Fn(Func::Exp, a) if a.len() == 1 => {
                out.lift = add(vec![out.lift.clone(), mul(vec![a[0].clone(), power.clone()])]);
                Ok(())
            }
            Term::Pow(b, e) if **b == Term::Atom(Atom::E) => {
                out.lift = add(vec![out.lift.clone(), mul(vec![(**e).clone(), power.clone()])]);
                Ok(())
            }
            Term::Pow(b, e) if !has(e, self.x) => self.split(b, &mul(vec![(**e).clone(), power.clone()]), out),
            Term::Pow(..) => Err(stop()),
            t if t.is_zero() => Err(stop()),
            t => {
                out.parts.push((t.clone(), power.clone()));
                Ok(())
            }
        }
    }

    /// 区間の内側で滑らかか（分からなければ断る）
    fn smooth(&self, t: &Term) -> Result<(), Stop> {
        if !has(t, self.x) {
            return Ok(());
        }
        match t {
            Term::Sym(_) => Ok(()),
            Term::Add(v) | Term::Mul(v) => v.iter().try_for_each(|t| self.smooth(t)),
            Term::Pow(b, e) if **b == Term::Atom(Atom::E) => self.smooth(e),
            Term::Pow(b, e) if !has(e, self.x) => {
                self.smooth(b)?;
                let whole = e.as_rat().and_then(super::num::as_int);
                match whole {
                    Some(k) if super::num::sign(&k.clone().into()) >= 0 => Ok(()),
                    Some(_) if self.zeros(b)?.is_empty() => Ok(()),
                    // 整数と決まらない肩は、底が正の所だけ
                    None if self.kept(b)? > 0 => Ok(()),
                    _ => Err(stop()),
                }
            }
            Term::Fn(Func::Sin | Func::Cos | Func::Atan | Func::Tanh | Func::Sinh | Func::Cosh | Func::Exp, a) if a.len() == 1 => self.smooth(&a[0]),
            _ => Err(stop()),
        }
    }

    /// 区間の内側で 0 にならない式の符号（1 点の値で決まる）。0 になる所があれば 0
    fn kept(&self, b: &Term) -> Result<i32, Stop> {
        if !self.zeros(b)?.is_empty() {
            return Ok(0);
        }
        let one = Term::one();
        let middle = match &self.span {
            [End::At(a), End::At(b)] => mul(vec![Term::rat(1, 2), add(vec![a.clone(), b.clone()])]),
            [End::At(a), End::Far(_)] => add(vec![a.clone(), one]),
            [End::Far(_), End::At(b)] => sub(b.clone(), one),
            _ => one,
        };
        self.sign(&subst(b, self.x, &middle))
    }

    /// `t` を $x$ の単項式の和に。$x$ が別の形で入っていれば None
    fn monomials(&self, t: &Term) -> Option<Monomials> {
        let t = expand(t);
        let list = match &t {
            Term::Add(v) => v.clone(),
            t => vec![t.clone()],
        };
        let mut out: Monomials = Vec::new();
        for t in list {
            let factors = match t {
                Term::Mul(v) => v,
                t => vec![t],
            };
            let (mut k, mut e) = (Vec::new(), Vec::new());
            for f in factors {
                match f {
                    f if !has(&f, self.x) => k.push(f),
                    Term::Sym(_) => e.push(Term::one()),
                    Term::Pow(b, p) if matches!(&*b, Term::Sym(_)) && !has(&p, self.x) => e.push((*p).clone()),
                    _ => return None,
                }
            }
            let (k, e) = (mul(k), expand(&add(e)));
            match out.iter_mut().find(|(_, q)| expand(&sub(q.clone(), e.clone())).is_zero()) {
                Some((c, _)) => *c = expand(&add(vec![c.clone(), k])),
                None => out.push((k, e)),
            }
        }
        out.retain(|(k, _)| !k.is_zero());
        Some(out)
    }

    /// 区間の内側にある、`t = 0` の解の全部（$n$ が十分大きいとき）
    fn zeros(&self, t: &Term) -> Result<Vec<Term>, Stop> {
        let t = expand(t);
        if !has(&t, self.x) {
            return if self.sign(&t)? != 0 { Ok(Vec::new()) } else { Err(stop()) };
        }
        if matches!(&t, Term::Pow(b, _) if **b == Term::Atom(Atom::E)) || matches!(&t, Term::Fn(Func::Exp | Func::Cosh, _)) {
            return Ok(Vec::new());
        }
        let Some(all) = self.monomials(&t) else { return self.squared(&t) };
        // いちばん低い肩でくくる（x = 0 は別に見る）
        let mut low = all.first().ok_or_else(stop)?.1.clone();
        for (_, e) in &all {
            if self.sign(&sub(low.clone(), e.clone()))? > 0 {
                low = e.clone();
            }
        }
        let mut roots = Vec::new();
        if self.sign(&low)? > 0 {
            roots.push(Term::zero());
        }
        let shifted: Monomials = all.into_iter().map(|(k, e)| (k, expand(&sub(e, low.clone())))).collect();
        roots.extend(self.away(&shifted)?);
        let mut out: Vec<Term> = Vec::new();
        for r in roots {
            let mut inside = true;
            for (k, end) in self.span.iter().enumerate() {
                if let End::At(a) = end {
                    let gap = sub(r.clone(), a.clone());
                    inside &= self.sign(&if k == 0 { gap } else { neg(gap) })? > 0;
                }
            }
            if inside && !out.contains(&r) {
                out.push(r);
            }
        }
        Ok(out)
    }

    /// $A+Br^{h}=0$（$r^h$ は根号）の解の候補: $A^2=B^2r^{2h}$ の解の全部
    fn squared(&self, t: &Term) -> Result<Vec<Term>, Stop> {
        let half = |e: &Term| e.as_rat().is_some_and(|q| !q.is_int() && (q.clone() + q.clone()).is_int());
        let parts = if let Term::Add(v) = t { v.clone() } else { vec![t.clone()] };
        let mut radical: Option<Term> = None;
        let (mut plain, mut under) = (Vec::new(), Vec::new());
        for p in parts {
            let factors = if let Term::Mul(v) = &p { v.clone() } else { vec![p.clone()] };
            let roots: Vec<&Term> = factors.iter().filter(|f| matches!(f, Term::Pow(b, e) if half(e) && has(b, self.x) && !matches!(&**b, Term::Sym(_)))).collect();
            match roots.as_slice() {
                [] => plain.push(p),
                [r] if radical.as_ref().is_none_or(|q| q == *r) => {
                    radical = Some((*r).clone());
                    under.push(mul(factors.iter().filter(|f| f != r).cloned().collect()));
                }
                _ => return Err(stop()),
            }
        }
        let Some(Term::Pow(b, e)) = radical else { return Err(stop()) };
        let (a, c) = (add(plain), add(under));
        let twice = mul(vec![Term::int(2), (*e).clone()]);
        let power = twice.as_rat().and_then(super::num::as_int).ok_or_else(stop)?;
        // 分母にある根号は、払ってから
        let up = super::num::sign(&power.into()) > 0;
        let other = pow((*b).clone(), if up { twice } else { neg(twice) });
        let square = |t: Term| pow(t, Term::int(2));
        let h = if up { sub(square(a), mul(vec![square(c), other])) } else { sub(mul(vec![square(a), other]), square(c)) };
        let h = expand(&h);
        if h.is_zero() || self.monomials(&h).is_none() {
            return Err(stop());
        }
        self.zeros(&h)
    }

    /// 0 でない解。`all` には肩 0 の項がある
    fn away(&self, all: &Monomials) -> Result<Vec<Term>, Stop> {
        let at = |e: i64| all.iter().find(|(_, q)| *q == Term::int(e)).map_or_else(Term::zero, |(k, _)| k.clone());
        let fixed = all.iter().find(|(_, e)| e.is_zero()).ok_or_else(stop)?.0.clone();
        let rest: Vec<&(Term, Term)> = all.iter().filter(|(_, e)| !e.is_zero()).collect();
        if rest.is_empty() {
            return Ok(Vec::new());
        }
        // 負の側まである区間では、肩が整数の数のときだけ
        let positive = match &self.span[0] {
            End::At(a) => self.sign(a)? >= 0,
            End::Far(_) => false,
        };
        let whole = |e: &Term| e.as_rat().and_then(super::num::as_int).and_then(|k| i64::try_from(&k).ok());
        let powers: Option<Vec<i64>> = rest.iter().map(|(_, e)| whole(e)).collect();
        if !positive && powers.is_none() {
            return Err(stop());
        }
        // どの項も同じ符号で、x > 0 か偶数の肩だけなら、解は無い
        let s = self.sign(&fixed)?;
        let even = powers.as_ref().is_some_and(|v| v.iter().all(|k| k % 2 == 0));
        if positive || even {
            let mut same = true;
            for (k, _) in &rest {
                same &= self.sign(k)? == s;
            }
            if same {
                return Ok(Vec::new());
            }
        }
        // 2 つの項: x^e = −c₀/c
        if let [(k, e)] = rest.as_slice() {
            let q = expand(&neg(mul(vec![fixed, pow(k.clone(), Term::int(-1))])));
            let root = |q: Term| pow(q, pow(e.clone(), Term::int(-1)));
            if self.sign(&q)? > 0 {
                let r = root(q);
                return Ok(if positive { vec![r] } else if even { vec![neg(r.clone()), r] } else { vec![r] });
            }
            return Ok(if positive || even { Vec::new() } else { vec![neg(root(neg(q)))] });
        }
        // 2 次方程式
        if powers.is_some_and(|v| v.iter().all(|k| (1..=2).contains(k))) {
            let (a, b) = (at(2), at(1));
            let d = expand(&sub(mul(vec![b.clone(), b.clone()]), mul(vec![Term::int(4), a.clone(), fixed])));
            let half = pow(mul(vec![Term::int(2), a]), Term::int(-1));
            return Ok(match self.sign(&d)? {
                -1 => Vec::new(),
                0 => vec![mul(vec![neg(b), half])],
                _ => {
                    let r = pow(d, Term::rat(1, 2));
                    vec![mul(vec![sub(r.clone(), b.clone()), half.clone()]), mul(vec![sub(neg(r), b), half])]
                }
            });
        }
        Err(stop())
    }

    /// $0^{p(n)}$（$p>0$）を 0 に
    fn settled(&self, t: &Term) -> Result<Term, Stop> {
        let each = |v: &[Term]| v.iter().map(|t| self.settled(t)).collect::<Result<Vec<_>, _>>();
        Ok(match t {
            Term::Pow(b, e) if b.is_zero() => {
                if self.sign(e)? <= 0 {
                    return Err(stop());
                }
                Term::zero()
            }
            Term::Pow(b, e) => pow(self.settled(b)?, self.settled(e)?),
            Term::Add(v) => add(each(v)?),
            Term::Mul(v) => mul(each(v)?),
            t => t.clone(),
        })
    }

    /// 点 $x=r$ での大きさの極限
    fn value(&self, p: &Product, r: &Term) -> Result<Lim, Stop> {
        let put = |t: &Term| subst_checked(t, self.x, r).map_err(|_| stop()).and_then(|t| self.settled(&t)).map(|t| expand(&t));
        let mut all = vec![pow(Term::Atom(Atom::E), put(&p.lift)?)];
        for (b, e) in &p.parts {
            let b = put(b)?;
            match self.sign(&b)? {
                0 if self.sign(e)? > 0 => return Ok(Lim::Value(Term::zero())),
                0 => return Err(stop()),
                s => all.push(pow(if s < 0 { neg(b) } else { b }, e.clone())),
            }
        }
        let t = mul(all);
        if !has(&t, self.n) { Ok(Lim::Value(t)) } else { limit_inf(&t, self.n) }
    }

    /// 区間の端 `k` での大きさ（$x$ の極限）の、$n$ についての極限
    fn ending(&self, p: &Product, k: usize) -> Result<Lim, Stop> {
        let side = match &self.span[k] {
            End::At(a) => return self.value(p, a),
            End::Far(s) => *s,
        };
        // x の多項式のいちばん高い項（係数、次数）
        let top = |t: &Term| -> Result<(Term, Term), Stop> {
            let all = self.monomials(t).ok_or_else(stop)?;
            let mut best = all.first().ok_or_else(stop)?.clone();
            for (c, e) in all {
                if self.sign(&sub(e.clone(), best.1.clone()))? > 0 {
                    best = (c, e);
                }
            }
            Ok(best)
        };
        let mut degree = Vec::new();
        let mut size = Vec::new();
        for (b, e) in &p.parts {
            let (c, d) = top(b)?;
            degree.push(mul(vec![d, e.clone()]));
            size.push(pow(if self.sign(&c)? < 0 { neg(c) } else { c }, e.clone()));
        }
        if has(&p.lift, self.x) {
            let (c, d) = top(&p.lift)?;
            let d = d.as_rat().and_then(super::num::as_int).and_then(|k| i64::try_from(&k).ok()).ok_or_else(stop)?;
            if d > 0 {
                let s = self.sign(&c)? * if d % 2 == 0 { 1 } else { side };
                return Ok(if s < 0 { Lim::Value(Term::zero()) } else { Lim::PlusInf });
            }
            return Err(stop());
        }
        match self.sign(&add(degree))? {
            -1 => Ok(Lim::Value(Term::zero())),
            0 => {
                size.push(pow(Term::Atom(Atom::E), p.lift.clone()));
                let t = mul(size);
                if !has(&t, self.n) { Ok(Lim::Value(t)) } else { limit_inf(&t, self.n) }
            }
            _ => Ok(Lim::PlusInf),
        }
    }
}
