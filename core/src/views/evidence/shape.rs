//! ∀・∃ の文の形の見分け（文書 33 の TS2）。式の形と量化の向き・順番だけを見て、名前（ε・δ・x・n）には頼らない。
//!
//! - 近づく: $\cdots\forall x\,(0<\lvert x-a\rvert<\delta\Rightarrow\lvert f(x)-L\rvert<\varepsilon)$（$0<$ は無くてもよい。$x>M$・$f(x)>K$ も）
//! - 番号: $\cdots\forall n\ge N\ \lvert a_n-L\rvert<\varepsilon$
//! - 2 点: $\cdots\forall x\,\forall y\,(\lvert x-y\rvert<\delta\Rightarrow\lvert f(x)-f(y)\rvert<\varepsilon)$
//!
//! $<$ と $\le$、$\lvert L-R\rvert$ と $\lvert R-L\rvert$、$L-\varepsilon<f(x)<L+\varepsilon$、$a-\delta<x<a+\delta$ のどれで書いても同じ形になる。
//! $<\frac\varepsilon2$ のように、量化した ε が式の中に入る文は「近づく」にしない（帯の幅が ε でないので、絵の札と合わなくなる）

use crate::eval::Params;
use crate::functions::Func;
use crate::parser::{BinOp, Chain, Expr, Formula, Rel, SetE};

/// 量化 1 つ
#[derive(Debug, Clone, PartialEq)]
pub(super) struct Head {
    pub exists: bool,
    pub var: String,
    pub range: Option<SetE>,
}

/// 幅（ε・δ・N・K）の書き方
#[derive(Debug, Clone, PartialEq)]
pub(super) enum Amount {
    /// 量化した文字
    Free(String),
    /// スライダー 1 つ
    Slider(String),
    /// 数か式
    Value(Expr),
}

impl Amount {
    /// 絵の札に書く名前（数で書いたものは空）
    pub fn name(&self) -> String {
        match self {
            Amount::Free(n) | Amount::Slider(n) => crate::expand::screen_name(n),
            Amount::Value(_) => String::new(),
        }
    }

    pub fn free(&self) -> Option<&str> {
        if let Amount::Free(n) = self { Some(n) } else { None }
    }
}

/// 近づく値
#[derive(Debug, Clone, PartialEq)]
pub(super) enum Goal {
    /// $\lvert f-L\rvert<\varepsilon$
    Near(Expr),
    /// $f>K$（下なら $f<-K$）
    Beyond(f64),
}

/// 近づく先
#[derive(Debug, Clone, PartialEq)]
pub(super) enum Place {
    At(Expr),
    /// $x>M$ なら 1、$x<-M$・$x<M$ なら −1（2 つ目は $x<-M$ と書いたか）
    Far(f64, bool),
}

/// $x$ の条件に足した端（端の式, 下の端か, 含まないか）
pub(super) type Bound = (Expr, bool, bool);

#[derive(Debug, Clone, PartialEq)]
pub(super) struct Near {
    pub x: String,
    pub body: Expr,
    pub goal: Goal,
    /// $\le\varepsilon$ か
    pub closed: bool,
    pub eps: Amount,
    pub place: Place,
    pub delta: Amount,
    /// $\lvert x-a\rvert\le\delta$ か
    pub upto: bool,
    /// $x=a$ も入るか
    pub whole: bool,
    pub ranges: Vec<SetE>,
    pub bounds: Vec<Bound>,
}

#[derive(Debug, Clone, PartialEq)]
pub(super) struct Index {
    pub n: String,
    pub body: Expr,
    pub limit: Expr,
    pub closed: bool,
    pub eps: Amount,
    pub from: Amount,
    /// $n>N$ か
    pub after: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub(super) struct Pair {
    pub x: String,
    pub y: String,
    pub body: Expr,
    pub closed: bool,
    pub eps: Amount,
    pub delta: Amount,
    pub ranges: Vec<SetE>,
}

#[derive(Debug, Clone, PartialEq)]
pub(super) enum Shape {
    Near(Near),
    Index(Index),
    Pair(Pair),
    /// 形は近いが、絵にすると誤解になる文と、その理由
    Unlike(&'static str),
    Other,
}

/// 頭に続く量化と、残りの中身
pub(super) fn heads(f: &Formula) -> (Vec<Head>, &Formula) {
    let mut out = Vec::new();
    let mut g = f;
    while let Formula::Quant { exists, var, range, body } = g {
        out.push(Head { exists: *exists, var: var.clone(), range: range.as_deref().cloned() });
        g = body;
    }
    (out, g)
}

/// $P\Rightarrow(Q\Rightarrow R)$ の前提の並びと、結論
pub(super) fn split(core: &Formula) -> (Vec<Formula>, Formula) {
    let mut given = Vec::new();
    let mut goal = core;
    while let Formula::Implies(p, q) = goal {
        conjuncts(p, &mut given);
        goal = q;
    }
    (given, goal.clone())
}

fn conjuncts(f: &Formula, out: &mut Vec<Formula>) {
    match f {
        Formula::And(v) => v.iter().for_each(|g| conjuncts(g, out)),
        Formula::True => {}
        f => out.push(f.clone()),
    }
}

/// 不等式 1 つ: 小さいほう < 大きいほう（`strict` でなければ ≤）
#[derive(Debug, Clone, PartialEq)]
struct Less {
    low: Expr,
    high: Expr,
    strict: bool,
}

/// 関係の連鎖を、不等式の並びに。等号があれば None
fn less(c: &Chain) -> Option<Vec<Less>> {
    c.rels
        .iter()
        .zip(c.exprs.windows(2))
        .map(|(r, e)| {
            let (a, b) = (e[0].clone(), e[1].clone());
            Some(match r {
                Rel::Lt => Less { low: a, high: b, strict: true },
                Rel::Le => Less { low: a, high: b, strict: false },
                Rel::Gt => Less { low: b, high: a, strict: true },
                Rel::Ge => Less { low: b, high: a, strict: false },
                Rel::Eq => return None,
            })
        })
        .collect()
}

fn abs(e: &Expr) -> Option<&Expr> {
    match e {
        Expr::Call(Func::Abs, v) if v.len() == 1 => Some(&v[0]),
        _ => None,
    }
}

fn is_zero(e: &Expr) -> bool {
    matches!(e, Expr::Num(v) if *v == 0.0)
}

fn uses(e: &Expr, v: &str) -> bool {
    let mut names = Vec::new();
    e.collect_vars(&mut names);
    // a_(n) の番号・Σ の中の文字も
    names.iter().any(|n| n == v) || e.uses_var(v)
}

/// 和と差に開いた項（符号, 式）
fn terms(e: &Expr, sign: f64, out: &mut Vec<(f64, Expr)>) {
    match e {
        Expr::Bin(BinOp::Add, a, b) => {
            terms(a, sign, out);
            terms(b, sign, out);
        }
        Expr::Bin(BinOp::Sub, a, b) => {
            terms(a, sign, out);
            terms(b, -sign, out);
        }
        Expr::Neg(a) => terms(a, -sign, out),
        e => out.push((sign, e.clone())),
    }
}

/// 項を足した式
fn sum(v: &[(f64, Expr)]) -> Expr {
    v.iter().fold(None, |acc: Option<Expr>, (s, e)| {
        Some(match (acc, *s > 0.0) {
            (None, true) => e.clone(),
            (None, false) => Expr::Neg(Box::new(e.clone())),
            (Some(a), plus) => Expr::Bin(if plus { BinOp::Add } else { BinOp::Sub }, Box::new(a), Box::new(e.clone())),
        })
    })
    .unwrap_or(Expr::Num(0.0))
}

/// $\pm(x-a)$ の形なら、符号と a
pub(super) fn centre(e: &Expr, x: &str) -> Option<(f64, Expr)> {
    let mut v = Vec::new();
    terms(e, 1.0, &mut v);
    let (own, rest): (Vec<_>, Vec<_>) = v.into_iter().partition(|(_, e)| uses(e, x));
    match own.as_slice() {
        [(s, Expr::Var(n))] if n == x => {
            let s = *s;
            Some((s, sum(&rest.into_iter().filter(|(_, e)| !is_zero(e)).map(|(t, e)| (-s * t, e)).collect::<Vec<_>>())))
        }
        _ => None,
    }
}

/// $P=f(x)-L$ に分ける（どちらの順でも）。分けられなければ $f=P,\ L=0$
fn difference(p: &Expr, x: &str) -> (Expr, Expr) {
    // 書いてあるとおりの A − B。(4 + 1/n) − 4 の 4 を打ち消さない
    if let Expr::Bin(BinOp::Sub, a, b) = p {
        match (uses(a, x), uses(b, x)) {
            (true, false) => return ((**a).clone(), (**b).clone()),
            (false, true) => return ((**b).clone(), (**a).clone()),
            _ => {}
        }
    }
    let mut v = Vec::new();
    terms(p, 1.0, &mut v);
    let (mut own, mut rest): (Vec<_>, Vec<_>) = v.into_iter().partition(|(_, e)| uses(e, x));
    // L − f(x) は、絶対値の中なので f(x) − L と同じ
    if own.iter().all(|(s, _)| *s < 0.0) {
        own.iter_mut().chain(&mut rest).for_each(|(s, _)| *s = -*s);
    }
    (sum(&own), sum(&rest.into_iter().filter(|(_, e)| !is_zero(e)).map(|(s, e)| (-s, e)).collect::<Vec<_>>()))
}

/// 不等式の組が $c-r<m<c+r$ なら (c, r, m)
fn between(a: &Less, b: &Less) -> Option<(Expr, Expr, Expr)> {
    if a.high != b.low || a.strict != b.strict {
        return None;
    }
    match (&a.low, &b.high) {
        (Expr::Bin(BinOp::Sub, c, r), Expr::Bin(BinOp::Add, d, s)) if c == d && r == s => Some(((**c).clone(), (**r).clone(), a.high.clone())),
        // −δ < x < δ
        (Expr::Neg(r), s) if **r == *s => Some((Expr::Num(0.0), (**r).clone(), a.high.clone())),
        _ => None,
    }
}

/// 文の形
pub(super) fn read(f: &Formula, params: &Params) -> Shape {
    let (heads, core) = heads(f);
    let (given, goal) = split(core);
    Reader { heads: &heads, given: &given, goal: &goal, params }.shape()
}

struct Reader<'a> {
    heads: &'a [Head],
    given: &'a [Formula],
    goal: &'a Formula,
    params: &'a Params,
}

/// 結論 $\lvert P\rvert<\varepsilon$ の (P, ε, ≤ か)。$f>K$ なら `Err` に (f, K, 向き, 等号も)
struct Target {
    inner: Expr,
    eps: Expr,
    closed: bool,
    beyond: f64,
}

impl Reader<'_> {
    fn at(&self, v: &str) -> Option<usize> {
        self.heads.iter().position(|h| h.var == v)
    }

    /// 幅の式。量化した文字が、ほかの数と混ざっていれば None
    fn amount(&self, e: &Expr) -> Option<Amount> {
        if let Expr::Var(v) = e {
            if self.at(v).is_some() {
                return Some(Amount::Free(v.clone()));
            }
            if self.params.contains_key(v) {
                return Some(Amount::Slider(v.clone()));
            }
        }
        (!self.heads.iter().any(|h| uses(e, &h.var))).then(|| Amount::Value(e.clone()))
    }

    fn target(&self) -> Option<Target> {
        let v = match self.goal {
            Formula::Chain(c) => less(c)?,
            // L − ε < f ∧ f < L + ε
            Formula::And(v) => {
                let mut out = Vec::new();
                for f in v {
                    let Formula::Chain(c) = f else { return None };
                    out.extend(less(c)?);
                }
                out
            }
            _ => return None,
        };
        match v.as_slice() {
            [l] => {
                if let Some(p) = abs(&l.low) {
                    return Some(Target { inner: p.clone(), eps: l.high.clone(), closed: !l.strict, beyond: 0.0 });
                }
                let free = |e: &Expr| matches!(e, Expr::Var(n) if self.at(n).is_some_and(|k| !self.heads[k].exists));
                if free(&l.low) {
                    return Some(Target { inner: l.high.clone(), eps: l.low.clone(), closed: !l.strict, beyond: 1.0 });
                }
                match &l.high {
                    Expr::Neg(k) if free(k) => Some(Target { inner: l.low.clone(), eps: (**k).clone(), closed: !l.strict, beyond: -1.0 }),
                    _ => None,
                }
            }
            [a, b] => {
                let (c, r, m) = between(a, b).or_else(|| between(b, a))?;
                Some(Target { inner: Expr::Bin(BinOp::Sub, Box::new(m), Box::new(c)), eps: r, closed: !a.strict, beyond: 0.0 })
            }
            _ => None,
        }
    }

    fn shape(&self) -> Shape {
        let Some(t) = self.target() else { return Shape::Other };
        let eps = self.amount(&t.eps);
        for (k, h) in self.heads.iter().enumerate().rev() {
            // いちばん内側に続く ∀ の変数だけ
            if h.exists {
                break;
            }
            if !uses(&t.inner, &h.var) {
                continue;
            }
            // 番号の形を先に（n ≥ N は、x → ∞ の x > M とも読める）
            let made = self.pair(k, &t, eps.as_ref()).or_else(|| self.index(k, &t, eps.as_ref())).or_else(|| self.near(k, &t, eps.as_ref()));
            if let Some(s) = made {
                return s;
            }
        }
        Shape::Other
    }

    /// ε と δ の順番。描けるなら None
    fn order(&self, eps: &Amount, delta: &Amount, x: usize) -> Option<Shape> {
        let place = |a: &Amount| a.free().and_then(|n| self.at(n));
        let (e, d) = (place(eps), place(delta));
        // 量化もスライダーも無い |x| < 1 ⇒ |x²| < 1 は、ただの不等式
        if matches!((eps, delta), (Amount::Value(_), Amount::Value(_))) {
            return Some(Shape::Other);
        }
        if e.is_some_and(|k| self.heads[k].exists || k > x) || d.is_some_and(|k| !self.heads[k].exists || k > x) {
            return Some(Shape::Other);
        }
        if let (Some(e), Some(d)) = (e, d) {
            if d < e {
                return Some(Shape::Unlike("δ（N）を ε より先に選ぶ文なので、ε ごとに選び直す図は描けません（1 つの値が、すべての ε で使えなければなりません）"));
            }
        }
        None
    }

    /// 前提と範囲を、x の近づき方に分ける
    fn near(&self, k: usize, t: &Target, eps: Option<&Amount>) -> Option<Shape> {
        let x = self.heads[k].var.as_str();
        let mut ranges: Vec<SetE> = self.heads[k].range.iter().cloned().collect();
        let mut bounds: Vec<Bound> = Vec::new();
        let mut found: Option<(Place, Amount, bool)> = None;
        let mut holes: Vec<Expr> = Vec::new();
        for f in self.given {
            match f {
                Formula::In(Expr::Var(v), s) if v == x => ranges.push(s.clone()),
                Formula::Ne(a, b) => {
                    let gap = Expr::Bin(BinOp::Sub, Box::new(a.clone()), Box::new(b.clone()));
                    holes.push(centre(abs(a).filter(|_| is_zero(b)).unwrap_or(&gap), x)?.1);
                }
                Formula::Chain(c) => {
                    let v = less(c)?;
                    // a − δ < x < a + δ
                    if let [p, q] = v.as_slice() {
                        if let Some((c, r, m)) = between(p, q).or_else(|| between(q, p)) {
                            if m == Expr::Var(x.into()) && self.amount(&r).is_some_and(|a| !matches!(a, Amount::Value(_))) && found.is_none() {
                                found = Some((Place::At(c), self.amount(&r)?, !p.strict));
                                continue;
                            }
                        }
                    }
                    let onesided = v.len() == 2 && v.iter().any(|l| is_zero(&l.low));
                    for l in &v {
                        if let (Some(u), true) = (abs(&l.high), is_zero(&l.low)) {
                            // 0 < |x − a|
                            if !l.strict {
                                continue;
                            }
                            holes.push(centre(u, x)?.1);
                        } else if let Some(u) = abs(&l.low) {
                            let (_, a) = centre(u, x)?;
                            if found.is_some() {
                                return None;
                            }
                            found = Some((Place::At(a), self.amount(&l.high)?, !l.strict));
                        } else {
                            self.one_side(l, x, onesided, &mut found, &mut bounds)?;
                        }
                    }
                }
                _ => return None,
            }
        }
        // ∀x > M は、範囲に入っている
        if found.is_none() {
            self.beyond(&mut ranges, &mut found);
        }
        let (place, delta, upto) = found?;
        if t.beyond == 0.0 && eps.is_none() {
            return Some(Shape::Unlike("ε に式の付いた帯（ε/2 など）の絵は、まだ描けません"));
        }
        let eps = eps?.clone();
        if let Some(s) = self.order(&eps, &delta, k) {
            return Some(s);
        }
        let own = match &place {
            Place::At(a) => {
                // x ≠ a・0 < |x − a| の a が、近づく先と違う文は受けない
                if holes.iter().any(|h| h != a) || uses(a, x) {
                    return None;
                }
                holes.is_empty()
            }
            Place::Far(..) if holes.is_empty() => false,
            Place::Far(..) => return None,
        };
        let (body, goal) = if t.beyond == 0.0 {
            let (f, l) = difference(&t.inner, x);
            (f, Goal::Near(l))
        } else {
            (t.inner.clone(), Goal::Beyond(t.beyond))
        };
        // 絵の式に残ってよいのは、外側で決める文字だけ
        let inner = |e: &Expr| self.heads.iter().skip(k + 1).any(|h| uses(e, &h.var));
        if inner(&body) || bounds.iter().any(|b| inner(&b.0)) {
            return None;
        }
        Some(Shape::Near(Near { x: x.into(), body, goal, closed: t.closed, eps, place, delta, upto, whole: own, ranges, bounds }))
    }

    /// 絶対値の無い不等式: $0<x-a<\delta$・$x>M$・$x\ge c$
    fn one_side(&self, l: &Less, x: &str, pair: bool, found: &mut Option<(Place, Amount, bool)>, bounds: &mut Vec<Bound>) -> Option<()> {
        let quantified = |e: &Expr| matches!(self.amount(e), Some(Amount::Free(n)) if self.at(&n).is_some_and(|k| self.heads[k].exists));
        if let (true, false) = (uses(&l.low, x), uses(&l.high, x)) {
            let (s, a) = centre(&l.low, x)?;
            // x − a < δ（0 < x − a と組のとき）
            let wide = self.amount(&l.high).filter(|w| quantified(&l.high) || pair && matches!(w, Amount::Slider(_)));
            if let (Some(w), true, true) = (wide, found.is_none(), pair) {
                *found = Some((Place::At(a), w, !l.strict));
                return Some(());
            }
            if quantified(&l.high) && s > 0.0 && is_zero(&a) && found.is_none() {
                *found = Some((Place::Far(-1.0, false), self.amount(&l.high)?, !l.strict));
                return Some(());
            }
            if let (Expr::Neg(m), true, true) = (&l.high, s > 0.0 && is_zero(&a), found.is_none()) {
                if quantified(m) {
                    *found = Some((Place::Far(-1.0, true), self.amount(m)?, !l.strict));
                    return Some(());
                }
            }
            if self.heads.iter().any(|h| uses(&l.high, &h.var)) {
                return None;
            }
            // s(x − a) < c
            let end = Expr::Bin(if s > 0.0 { BinOp::Add } else { BinOp::Sub }, Box::new(a), Box::new(l.high.clone()));
            bounds.push((end, s < 0.0, l.strict));
            return Some(());
        }
        if uses(&l.high, x) && !uses(&l.low, x) {
            let (s, a) = centre(&l.high, x)?;
            if quantified(&l.low) && s > 0.0 && is_zero(&a) && found.is_none() {
                *found = Some((Place::Far(1.0, false), self.amount(&l.low)?, !l.strict));
                return Some(());
            }
            if quantified(&l.low) {
                return None;
            }
            // c < s(x − a)
            let end = Expr::Bin(if s > 0.0 { BinOp::Add } else { BinOp::Sub }, Box::new(a), Box::new(l.low.clone()));
            bounds.push((end, s > 0.0, l.strict));
            return Some(());
        }
        None
    }

    /// 範囲 $x\in(M,\infty)$ の M が ∃ の変数なら、$x\to\infty$ の文
    fn beyond(&self, ranges: &mut Vec<SetE>, found: &mut Option<(Place, Amount, bool)>) {
        let Some(k) = ranges.iter().position(|r| matches!(r, SetE::Interval { lo, hi, .. } if [lo, hi].iter().any(|e| matches!(self.amount(e), Some(Amount::Free(_))) || matches!(e, Expr::Neg(m) if matches!(self.amount(m), Some(Amount::Free(_))))))) else {
            return;
        };
        let SetE::Interval { lo, hi, lo_open, hi_open } = &ranges[k] else { return };
        let made = match (lo.infinity_sign(), hi.infinity_sign(), lo, hi) {
            (None, Some(1), m, _) => self.amount(m).map(|a| (Place::Far(1.0, false), a, !lo_open)),
            (Some(-1), None, _, Expr::Neg(m)) => self.amount(m).map(|a| (Place::Far(-1.0, true), a, !hi_open)),
            (Some(-1), None, _, m) => self.amount(m).map(|a| (Place::Far(-1.0, false), a, !hi_open)),
            _ => None,
        };
        if made.is_some() {
            *found = made;
            ranges.remove(k);
        }
    }

    /// $\forall n\ge N$ と $\lvert a_n-L\rvert<\varepsilon$
    fn index(&self, k: usize, t: &Target, eps: Option<&Amount>) -> Option<Shape> {
        let h = &self.heads[k];
        let n = h.var.as_str();
        // 整数の範囲と、その下の端
        let range = h.range.as_ref()?;
        let (whole, mut from) = match range {
            SetE::Numbers('Z' | 'N' | 'ℤ' | 'ℕ') => (true, None),
            SetE::Inter(a, b) => {
                let numbers = |s: &SetE| matches!(s, SetE::Numbers('Z' | 'N' | 'ℤ' | 'ℕ'));
                let end = |s: &SetE| match s {
                    SetE::Interval { lo, hi, lo_open, .. } if hi.infinity_sign() == Some(1) => Some((lo.clone(), *lo_open)),
                    _ => None,
                };
                if numbers(a) { (true, end(b)) } else { (numbers(b), end(a)) }
            }
            _ => (false, None),
        };
        if !whole || t.beyond != 0.0 {
            return None;
        }
        for f in self.given {
            let Formula::Chain(c) = f else { return None };
            for l in less(c)? {
                if l.high != Expr::Var(n.into()) || from.is_some() {
                    return None;
                }
                from = Some((l.low, l.strict));
            }
        }
        let (from, after) = from?;
        let from = self.amount(&from)?;
        let Some(eps) = eps else { return Some(Shape::Unlike("ε に式の付いた帯（ε/2 など）の絵は、まだ描けません")) };
        if let Some(s) = self.order(eps, &from, k) {
            return Some(s);
        }
        let (body, limit) = difference(&t.inner, n);
        if self.heads.iter().skip(k + 1).any(|h| uses(&body, &h.var)) {
            return None;
        }
        Some(Shape::Index(Index { n: n.into(), body, limit, closed: t.closed, eps: eps.clone(), from, after }))
    }

    /// $\lvert x-y\rvert<\delta\Rightarrow\lvert f(x)-f(y)\rvert<\varepsilon$
    fn pair(&self, k: usize, t: &Target, eps: Option<&Amount>) -> Option<Shape> {
        let before = &self.heads[k.checked_sub(1)?];
        let (x, y) = (before.var.as_str(), self.heads[k].var.as_str());
        if before.exists || t.beyond != 0.0 || k + 1 != self.heads.len() {
            return None;
        }
        // 範囲: 量化に書いたものと、前提の x ∈ A・y ∈ A。2 つで同じこと
        let mut of = [before, &self.heads[k]].map(|h| h.range.iter().cloned().collect::<Vec<_>>());
        let mut width: Option<(Amount, bool)> = None;
        for f in self.given {
            match f {
                Formula::In(Expr::Var(v), s) if v == x || v == y => of[usize::from(v == y)].push(s.clone()),
                Formula::Chain(c) => {
                    for l in less(c)? {
                        if is_zero(&l.low) && abs(&l.high).is_some() {
                            continue;
                        }
                        let (s, a) = centre(abs(&l.low)?, x)?;
                        if a != Expr::Var(y.into()) || width.is_some() || s == 0.0 {
                            return None;
                        }
                        width = Some((self.amount(&l.high)?, !l.strict));
                    }
                }
                _ => return None,
            }
        }
        let (delta, _) = width?;
        // f(x) − f(y): 片方の文字を替えると、同じ式になる
        let mut v = Vec::new();
        terms(&t.inner, 1.0, &mut v);
        let (own, rest): (Vec<_>, Vec<_>) = v.into_iter().partition(|(_, e)| uses(e, x));
        if own.iter().any(|(_, e)| uses(e, y)) {
            return None;
        }
        let turned: Vec<(f64, Expr)> = own.iter().map(|(s, e)| (-s, renamed(e, x, y))).collect();
        let same = turned.len() == rest.len() && turned.iter().all(|t| rest.contains(t));
        if !same || of[0] != of[1] {
            return None;
        }
        let Some(eps) = eps else { return Some(Shape::Unlike("ε に式の付いた帯（ε/2 など）の絵は、まだ描けません")) };
        if let Some(s) = self.order(eps, &delta, k - 1) {
            return Some(s);
        }
        let own = if own.iter().all(|(s, _)| *s < 0.0) { own.into_iter().map(|(s, e)| (-s, e)).collect() } else { own };
        let [ranges, _] = of;
        Some(Shape::Pair(Pair { x: x.into(), y: y.into(), body: sum(&own), closed: t.closed, eps: eps.clone(), delta, ranges }))
    }
}

/// 文字を替えた式
pub(super) fn renamed(e: &Expr, from: &str, to: &str) -> Expr {
    e.substitute(&|v| (v == from).then(|| Expr::Var(to.into())))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn shape(text: &str) -> Shape {
        let names = ["f".to_string()];
        let mut params = Params::new();
        for n in ["epsilon", "h"] {
            params.insert(n.into(), num_complex::Complex64::new(0.5, 0.0));
        }
        read(&crate::parser::parse_formula(text, &names).unwrap_or_else(|e| panic!("{text}: {e}")), &params)
    }

    fn near(text: &str) -> Near {
        match shape(text) {
            Shape::Near(n) => n,
            s => panic!("{text}: {s:?}"),
        }
    }

    const HEAD: &str = "@forall({varepsilon}∈(0,∞)) @exists({delta}∈(0,∞)) @forall(x)";

    #[test]
    fn every_way_to_write_a_limit_is_the_same_shape() {
        let same = |text: &str| near(&format!("{HEAD} {text}"));
        let base = same("0<abs(x-2)<{delta} ⇒ abs(x^(2)-4)<{varepsilon}");
        assert_eq!((base.whole, base.upto, base.closed), (false, false, false));
        assert_eq!((base.place.clone(), base.goal.clone()), (Place::At(Expr::Num(2.0)), Goal::Near(Expr::Num(4.0))));
        for text in [
            "0<abs(2-x)<{delta} ⇒ abs(x^(2)-4)<{varepsilon}",
            "0<abs(x-2)<{delta} ⇒ abs(4-x^(2))<{varepsilon}",
            "0<abs(x-2)∧abs(x-2)<{delta} ⇒ {varepsilon}>abs(x^(2)-4)",
            "x≠2∧abs(x-2)<{delta} ⇒ abs(x^(2)-4)<{varepsilon}",
            "x≠2 ⇒ (2-{delta}<x<2+{delta} ⇒ 4-{varepsilon}<x^(2)<4+{varepsilon})",
            "{delta}>abs(x-2)>0 ⇒ abs(x^(2)-4)<{varepsilon}",
        ] {
            assert_eq!(same(text), base, "{text}");
        }
        // 名前を替えても同じ形
        let other = near("@forall(h∈(0,∞)) @exists(r∈(0,∞)) @forall(t) 0<abs(t-2)<r ⇒ abs(t^(2)-4)<h");
        assert_eq!((other.eps, other.delta, other.place), (Amount::Free("h".into()), Amount::Free("r".into()), base.place));
        assert!(same("abs(x-2)<{delta} ⇒ abs(x^(2)-4)<{varepsilon}").whole);
        assert!(same("abs(x-2)<={delta} ⇒ abs(x^(2)-4)<={varepsilon}").upto);
        // 書いた式のまま: (4 + x) − 4 の 4 を打ち消さない
        let kept = same("0<abs(x)<{delta} ⇒ abs((4+x)-4)<{varepsilon}");
        assert_eq!((kept.goal, kept.body), (Goal::Near(Expr::Num(4.0)), crate::parser::parse("4+x").unwrap()));
        // |x| = |x − 0|・|x + 1| = |x − (−1)|・L = 0
        assert_eq!(same("abs(x)<{delta} ⇒ abs(sin x)<{varepsilon}").goal, Goal::Near(Expr::Num(0.0)));
        assert_eq!(same("abs(x)<{delta} ⇒ abs(sin x)<{varepsilon}").place, Place::At(Expr::Num(0.0)));
    }

    #[test]
    fn far_and_one_sided_places() {
        let far = near("@forall({varepsilon}∈(0,∞)) @exists(M) @forall(x) x>M ⇒ abs(1/x)<{varepsilon}");
        assert_eq!((far.place, far.delta), (Place::Far(1.0, false), Amount::Free("M".into())));
        assert_eq!(near("@forall({varepsilon}∈(0,∞)) @exists(M) @forall(x∈(M,∞)) abs(1/x)<{varepsilon}").place, Place::Far(1.0, false));
        assert_eq!(near("@forall({varepsilon}∈(0,∞)) @exists(M) @forall(x) x<-M ⇒ abs(1/x)<{varepsilon}").place, Place::Far(-1.0, true));
        let up = near("@forall(K) @exists({delta}∈(0,∞)) @forall(x) 0<abs(x)<{delta} ⇒ 1/x^(2)>K");
        assert_eq!((up.goal, up.eps), (Goal::Beyond(1.0), Amount::Free("K".into())));
        let side = near(&format!("{HEAD} 0<x-1<{{delta}} ⇒ abs(x)<{{varepsilon}}"));
        assert_eq!((side.place, side.bounds.len()), (Place::At(Expr::Num(1.0)), 1));
        // 範囲・ほかの条件は、近づき方と別に持つ
        let part = near(&format!("{HEAD} x>=0 ∧ abs(x)<{{delta}} ⇒ abs(sqrt(x))<{{varepsilon}}"));
        assert_eq!((part.bounds.len(), part.whole), (1, true));
    }

    #[test]
    fn sequences_and_pairs() {
        let Shape::Index(s) = shape("@forall({varepsilon}∈(0,∞)) @exists(N∈ℕ) @forall(n∈ℤ∩[N,∞)) abs(n/(n+1)-1)<{varepsilon}") else { panic!() };
        assert_eq!((s.limit, s.from, s.after), (Expr::Num(1.0), Amount::Free("N".into()), false));
        let Shape::Index(s) = shape("@forall(d∈(0,∞)) @exists(k∈ℕ) @forall(m∈ℕ) m>k ⇒ abs(1-m/(m+1))<=d") else { panic!() };
        assert_eq!((s.limit, s.closed, s.after), (Expr::Num(1.0), true, true));
        let text = "@forall({varepsilon}∈(0,∞)) @exists({delta}∈(0,∞)) @forall(x,0,1) @forall(y,0,1)";
        let Shape::Pair(p) = shape(&format!("{text} abs(x-y)<{{delta}} ⇒ abs(x^(2)-y^(2))<{{varepsilon}}")) else { panic!() };
        assert_eq!((p.x.as_str(), p.ranges.len()), ("x", 1));
        let Shape::Pair(q) = shape(&format!("{text} abs(y-x)<{{delta}} ⇒ abs(y^(2)-x^(2))<{{varepsilon}}")) else { panic!() };
        assert_eq!(p, q);
        // f(x) − g(y) は 2 点の形でない
        assert!(!matches!(shape(&format!("{text} abs(x-y)<{{delta}} ⇒ abs(x^(2)-y^(3))<{{varepsilon}}")), Shape::Pair(_)));
    }

    #[test]
    fn sentences_that_only_look_alike() {
        // ε/2・2ε は、帯の幅が ε でない
        for e in ["{varepsilon}/2", "2{varepsilon}"] {
            assert!(matches!(shape(&format!("{HEAD} 0<abs(x-2)<{{delta}} ⇒ abs(x^(2)-4)<{e}")), Shape::Unlike(_)), "{e}");
        }
        // δ を先に選ぶ文
        assert!(matches!(shape("@exists({delta}∈(0,∞)) @forall({varepsilon}∈(0,∞)) @forall(x) abs(x-2)<{delta} ⇒ abs(x^(2)-4)<{varepsilon}"), Shape::Unlike(_)));
        for text in [
            // 向きの違う文・ただの不等式
            "@exists({varepsilon}∈(0,∞)) @exists({delta}∈(0,∞)) @forall(x) abs(x-2)<{delta} ⇒ abs(x^(2)-4)<{varepsilon}",
            "@forall({varepsilon}∈(0,∞)) @forall({delta}∈(0,∞)) @forall(x) abs(x-2)<{delta} ⇒ abs(x^(2)-4)<{varepsilon}",
            "@forall({varepsilon}∈(0,∞)) @exists({delta}∈(0,∞)) @exists(x) abs(x-2)<{delta} ∧ abs(x^(2)-4)<{varepsilon}",
            "@forall(x) abs(x)<1 ⇒ abs(x^(2))<1",
            "@forall(x) x^(2)>=0",
        ] {
            assert_eq!(shape(text), Shape::Other, "{text}");
        }
        // 数とスライダーだけでも、スライダーがあれば近づく形
        assert_eq!(near("@forall(x) 0<abs(x-2)<h ⇒ abs(x^(2)-4)<0.5").delta, Amount::Slider("h".into()));
    }
}
