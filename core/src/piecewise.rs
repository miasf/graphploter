//! 区分ごとに多項式の関数の、正確な定積分: $\int_0^1(-1)^{\lfloor 2t\rfloor}(-1)^{\lfloor 8t\rfloor}\,dt$・$\int_0^3\lfloor x\rfloor x\,dx$・
//! $\int_0^1\max(t,1-t)\,dt$。
//!
//! 折れ目・跳びの場所が有理数で、その間が有理数の係数の多項式なら、区間に割って、有理数のまま足す（丸めが無い）。
//!
//! - 式から関数を下から作る（[`Maker`]）: ⌊・⌋・sign・|・|・max・場合分けは、中身の多項式の値が変わる所で区間を割る。和・積は、割り方を重ねる
//! - 分数は i128。桁があふれる・区切りが有理数でない（$|x^2-2|$）・区間が [`MOST`] を超える・知らない関数があるときは None（今までの積分の道）
//! - 部分の式ごとに作った関数を覚えるので、$\int r_ir_j$ を番号ごとに求めても、$r_i$ は 1 回しか作らない
//! - ±1 の波 $(-1)^{\lfloor ct\rfloor}$ だけの積は、区間に割らずに決める（[`Maker::waves`]。$2^{32}$ 個の区間でも）
//! - 端の 1 点の値は積分に関わらないので、区切りの上の値は見ない

use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

use crate::eval::Params;
use crate::functions::Func;
use crate::parser::{BinOp, Expr};

/// 区間の数の上限（$\lfloor2^{17}t\rfloor$ まで）
const MOST: usize = 1 << 18;
/// 多項式の次数の上限
const DEGREE: usize = 256;
/// 覚えておく区間の数（超えたら忘れる）
const KEPT: usize = 1 << 21;

/// 分数（分母は正・約分済み）
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) struct Q {
    pub n: i128,
    pub d: i128,
}

fn gcd(mut a: u128, mut b: u128) -> u128 {
    while b != 0 {
        (a, b) = (b, a % b);
    }
    a
}

impl Q {
    const ZERO: Q = Q { n: 0, d: 1 };
    const ONE: Q = Q { n: 1, d: 1 };

    fn new(n: i128, d: i128) -> Option<Q> {
        if d == 0 || n == i128::MIN || d == i128::MIN {
            return None;
        }
        let g = gcd(n.unsigned_abs(), d.unsigned_abs()) as i128;
        let s = if d < 0 { -1 } else { 1 };
        Some(Q { n: s * n / g, d: s * d / g })
    }

    fn whole(n: i128) -> Q {
        Q { n, d: 1 }
    }

    fn of(v: f64) -> Option<Q> {
        if v.fract() == 0.0 && v.abs() < 9e15 {
            return Some(Q::whole(v as i128));
        }
        let r = crate::exact::num::rat_of_literal(v)?;
        let d = i128::try_from(crate::exact::num::Int::from(r.denominator().clone())).ok()?;
        Q::new(i128::try_from(r.numerator().clone()).ok()?, d)
    }

    fn add(self, o: Q) -> Option<Q> {
        if self.d == o.d {
            let n = self.n.checked_add(o.n)?;
            return if self.d == 1 { Some(Q::whole(n)) } else { Q::new(n, self.d) };
        }
        Q::new(self.n.checked_mul(o.d)?.checked_add(o.n.checked_mul(self.d)?)?, self.d.checked_mul(o.d)?)
    }

    fn neg(self) -> Q {
        Q { n: -self.n, d: self.d }
    }

    pub fn sub(self, o: Q) -> Option<Q> {
        self.add(o.neg())
    }

    fn mul(self, o: Q) -> Option<Q> {
        if self.d == 1 && o.d == 1 {
            return self.n.checked_mul(o.n).filter(|n| *n != i128::MIN).map(Q::whole);
        }
        // 先に約分して、桁あふれを減らす
        let (a, b) = (Q::new(self.n, o.d)?, Q::new(o.n, self.d)?);
        Q::new(a.n.checked_mul(b.n)?, a.d.checked_mul(b.d)?)
    }

    fn div(self, o: Q) -> Option<Q> {
        if o.n == 0 { None } else { self.mul(Q::new(o.d, o.n)?) }
    }

    fn powi(self, k: i128) -> Option<Q> {
        if self.n.abs() == 1 && self.d == 1 {
            return Some(if self.n > 0 || k % 2 == 0 { Q::ONE } else { Q::whole(-1) });
        }
        let base = if k < 0 { Q::ONE.div(self)? } else { self };
        let mut out = Q::ONE;
        for _ in 0..k.unsigned_abs().min(1 << 10) {
            out = out.mul(base)?;
        }
        (k.unsigned_abs() <= 1 << 10).then_some(out)
    }

    fn cmp(self, o: Q) -> Option<std::cmp::Ordering> {
        if self.d == o.d {
            return Some(self.n.cmp(&o.n));
        }
        Some(self.n.checked_mul(o.d)?.cmp(&o.n.checked_mul(self.d)?))
    }

    fn floor(self) -> i128 {
        self.n.div_euclid(self.d)
    }

    fn root(self) -> Option<Q> {
        let whole = |v: i128| {
            let r = (v as f64).sqrt().round() as i128;
            (r.checked_mul(r)? == v).then_some(r)
        };
        Q::new(whole(self.n)?, whole(self.d)?)
    }

    pub fn value(self) -> f64 {
        self.n as f64 / self.d as f64
    }

    pub fn term(self) -> crate::exact::term::Term {
        crate::exact::term::Term::Num(self.rational())
    }

    pub fn rational(self) -> crate::exact::num::Rat {
        crate::exact::num::Rat::from_parts(self.n.into(), self.d.unsigned_abs().into())
    }

    /// 値の式。分子・分母が小数で正確に書けなければ None
    pub fn expr(self) -> Option<Expr> {
        let fits = |v: i128| v.unsigned_abs() <= 1 << 53;
        if !fits(self.n) || !fits(self.d) {
            return None;
        }
        let top = Expr::Num(self.n as f64);
        Some(if self.d == 1 { top } else { Expr::Bin(BinOp::Div, Box::new(top), Box::new(Expr::Num(self.d as f64))) })
    }
}

/// 多項式（低い次数から。末尾の 0 は無い）
type Poly = Vec<Q>;

fn trim(mut p: Poly) -> Poly {
    while p.last() == Some(&Q::ZERO) {
        p.pop();
    }
    p
}

fn flat(c: Q) -> Poly {
    trim(vec![c])
}

fn at(p: &Poly, x: Q) -> Option<Q> {
    p.iter().rev().try_fold(Q::ZERO, |v, c| v.mul(x)?.add(*c))
}

fn plus(a: &Poly, b: &Poly) -> Option<Poly> {
    let zero = Q::ZERO;
    (0..a.len().max(b.len())).map(|k| a.get(k).unwrap_or(&zero).add(*b.get(k).unwrap_or(&zero))).collect::<Option<Vec<_>>>().map(trim)
}

fn times(a: &Poly, b: &Poly) -> Option<Poly> {
    if a.is_empty() || b.is_empty() {
        return Some(Vec::new());
    }
    if a.len() + b.len() > DEGREE + 2 {
        return None;
    }
    let mut out = vec![Q::ZERO; a.len() + b.len() - 1];
    for (i, x) in a.iter().enumerate() {
        for (j, y) in b.iter().enumerate() {
            out[i + j] = out[i + j].add(x.mul(*y)?)?;
        }
    }
    Some(trim(out))
}

/// 区間ごとの多項式: `cuts[k]`〜`cuts[k+1]` で `polys[k]`
#[derive(Debug)]
struct Fun {
    cuts: Vec<Q>,
    polys: Vec<Poly>,
}

impl Fun {
    /// 区間ごとに、割り直した多項式の並び（左から。端の位置と、その左の多項式）
    fn split(&self, mut f: impl FnMut(&Poly, Q, Q, &mut Vec<(Q, Poly)>) -> Option<()>) -> Option<Fun> {
        let mut out = Fun { cuts: vec![self.cuts[0]], polys: Vec::with_capacity(self.polys.len()) };
        let mut parts = Vec::new();
        for (k, p) in self.polys.iter().enumerate() {
            parts.clear();
            f(p, self.cuts[k], self.cuts[k + 1], &mut parts)?;
            for (to, p) in parts.drain(..) {
                out.push(to, p);
            }
            if out.polys.len() > MOST {
                return None;
            }
        }
        Some(out)
    }

    /// 右へ 1 区間足す（同じ多項式なら、つなぐ）
    fn push(&mut self, to: Q, p: Poly) {
        if self.polys.last() == Some(&p) {
            *self.cuts.last_mut().expect("端がある") = to;
        } else {
            self.cuts.push(to);
            self.polys.push(p);
        }
    }

    fn map(&self, mut f: impl FnMut(&Poly) -> Option<Poly>) -> Option<Fun> {
        self.split(|p, _, to, out| {
            out.push((to, f(p)?));
            Some(())
        })
    }

    /// 割り方を重ねて、区間ごとに見る
    fn walk(&self, o: &Fun, mut f: impl FnMut(Q, Q, &Poly, &Poly) -> Option<()>) -> Option<()> {
        let (mut i, mut j) = (0, 0);
        let mut from = self.cuts[0];
        while i < self.polys.len() && j < o.polys.len() {
            let (a, b) = (self.cuts[i + 1], o.cuts[j + 1]);
            let order = a.cmp(b)?;
            let to = if order.is_le() { a } else { b };
            f(from, to, &self.polys[i], &o.polys[j])?;
            from = to;
            i += usize::from(order.is_le());
            j += usize::from(order.is_ge());
        }
        Some(())
    }

    fn with(&self, o: &Fun, mut f: impl FnMut(&Poly, &Poly) -> Option<Poly>) -> Option<Fun> {
        let mut out = Fun { cuts: vec![self.cuts[0]], polys: Vec::new() };
        self.walk(o, |_, to, a, b| {
            out.push(to, f(a, b)?);
            (out.polys.len() <= MOST).then_some(())
        })?;
        Some(out)
    }
}

/// 開区間 (a, b) で多項式の符号が変わりうる所（有理数の根）。有理数で全部は書けなければ None
fn roots(p: &Poly, a: Q, b: Q) -> Option<Vec<Q>> {
    use std::cmp::Ordering::{Greater, Less};
    // x^k で割る
    let low = p.iter().take_while(|c| **c == Q::ZERO).count();
    let mut found = if low > 0 && low < p.len() { vec![Q::ZERO] } else { Vec::new() };
    match p.get(low..).unwrap_or_default() {
        [] | [_] => {}
        [c, m] => found.push(c.neg().div(*m)?),
        [c, m, l] => {
            let disc = m.mul(*m)?.sub(Q::whole(4).mul(*l)?.mul(*c)?)?;
            if disc.n >= 0 {
                let (r, two) = (disc.root()?, Q::whole(2).mul(*l)?);
                found.push(m.neg().sub(r)?.div(two)?);
                found.push(m.neg().add(r)?.div(two)?);
            }
        }
        _ => return None,
    }
    // 左から並べる（0 と 2 次式の根で 3 つまで）
    let mut out: Vec<Q> = Vec::new();
    for r in found {
        if r.cmp(a)? == Greater && r.cmp(b)? == Less && !out.contains(&r) {
            let mut k = out.len();
            while k > 0 && out[k - 1].cmp(r)? == Greater {
                k -= 1;
            }
            out.insert(k, r);
        }
    }
    Some(out)
}

/// 区間ごとの符号と、その右の端
fn signs(p: &Poly, a: Q, b: Q) -> Option<Vec<(Q, i32)>> {
    let mut ends = if p.len() < 2 { Vec::new() } else { roots(p, a, b)? };
    ends.push(b);
    let mut from = a;
    ends.into_iter()
        .map(|to| {
            let mid = from.add(to)?.div(Q::whole(2))?;
            from = to;
            Some((to, at(p, mid)?.n.signum() as i32))
        })
        .collect()
}

/// 式から関数を作る（スライダーは、先に数にしておく。[`settled`]）
struct Maker<'a> {
    var: &'a str,
    ends: (Q, Q),
}

/// 段（または区間）で変わる関数を使う式か（名前で呼ぶ関数の中は、開いた後で見る）
pub(crate) fn jumps(e: &Expr) -> bool {
    match e {
        Expr::Call(f, a) => matches!(f, Func::Floor | Func::Ceil | Func::Round | Func::Sign | Func::Heaviside | Func::Abs | Func::Max | Func::Min | Func::Mod | Func::Piece) || a.iter().any(jumps),
        Expr::Neg(a) => jumps(a),
        Expr::Bin(_, a, b) => jumps(a) || jumps(b),
        _ => false,
    }
}

thread_local! {
    /// 作った関数: 式の文・変数・端 → 関数
    static MADE: RefCell<(usize, HashMap<String, Option<Rc<Fun>>>)> = RefCell::new((0, HashMap::new()));
    /// 積分した値
    static DONE: RefCell<HashMap<String, Option<(Q, Q)>>> = RefCell::new(HashMap::new());
}

/// 積の因子の並び（順は問わない）
fn factors<'e>(e: &'e Expr, out: &mut Vec<&'e Expr>) {
    match e {
        Expr::Bin(BinOp::Mul, a, b) => {
            factors(a, out);
            factors(b, out);
        }
        e => out.push(e),
    }
}

impl Maker<'_> {
    fn key(&self, e: &Expr) -> String {
        format!("{} {:?} {e:?}", self.var, self.ends)
    }

    fn constant(&self, c: Q) -> Fun {
        Fun { cuts: vec![self.ends.0, self.ends.1], polys: vec![flat(c)] }
    }

    fn make(&self, e: &Expr) -> Option<Rc<Fun>> {
        // 割るのに手間のかかる式だけ覚える
        if !jumps(e) {
            return self.build(e).map(Rc::new);
        }
        let key = self.key(e);
        if let Some(f) = MADE.with(|m| m.borrow().1.get(&key).cloned()) {
            return f;
        }
        let f = self.build(e).map(Rc::new);
        // 仕事の量を超えた後の「作れない」は、覚えない（下の DONE も）
        if crate::effort::over() {
            return f;
        }
        MADE.with(|m| {
            let mut m = m.borrow_mut();
            m.0 += f.as_ref().map_or(1, |f| f.polys.len());
            if m.0 > KEPT {
                *m = (0, HashMap::new());
            }
            m.1.insert(key, f.clone());
        });
        f
    }

    fn number(&self, e: &Expr) -> Option<Q> {
        match e {
            Expr::Num(v) => Q::of(*v),
            Expr::Neg(a) => self.number(a).map(Q::neg),
            _ => None,
        }
    }

    /// 区間の全部で同じ数の式（1/2・2^(-3)）の値
    fn fixed(&self, e: &Expr) -> Option<Q> {
        let f = self.make(e)?;
        let first = f.polys.first()?;
        (first.len() < 2 && f.polys.iter().all(|p| p == first)).then(|| first.first().copied().unwrap_or(Q::ZERO))
    }

    fn build(&self, e: &Expr) -> Option<Fun> {
        if let Some(c) = self.number(e) {
            return Some(self.constant(c));
        }
        match e {
            Expr::Var(v) if v == self.var => Some(Fun { cuts: vec![self.ends.0, self.ends.1], polys: vec![vec![Q::ZERO, Q::ONE]] }),
            Expr::Neg(a) => self.make(a)?.map(|p| Some(p.iter().map(|c| c.neg()).collect())),
            Expr::Bin(op, a, b) => {
                let (a, b) = (self.make(a)?, self.make(b)?);
                match op {
                    BinOp::Add => a.with(&b, plus),
                    BinOp::Sub => a.with(&b, |p, q| plus(p, &q.iter().map(|c| c.neg()).collect())),
                    BinOp::Mul => a.with(&b, times),
                    BinOp::Div => a.with(&b, |p, q| match q[..] {
                        [c] => p.iter().map(|x| x.div(c)).collect(),
                        _ => None,
                    }),
                    BinOp::Pow => a.with(&b, |p, q| {
                        let k = match q[..] {
                            [] => 0,
                            [k] if k.d == 1 => k.n,
                            _ => return None,
                        };
                        match p[..] {
                            // 0^0 は、書き方で決めない
                            [] => (k > 0).then(Vec::new),
                            [c] => c.powi(k).map(flat),
                            _ if (0..=DEGREE as i128).contains(&k) => (0..k).try_fold(vec![Q::ONE], |acc, _| times(&acc, p)),
                            _ => None,
                        }
                    }),
                }
            }
            Expr::Call(f, a) => self.call(*f, a),
            _ => None,
        }
    }

    fn call(&self, f: Func, a: &[Expr]) -> Option<Fun> {
        let two = Q::whole(2);
        match (f, a) {
            (Func::Floor, [x]) => floor(&*self.make(x)?),
            // 区切りの上の値は見ないので、⌈x⌉ = −⌊−x⌋・round x = ⌊x + 1/2⌋
            (Func::Ceil, [x]) => floor(&self.make(x)?.map(|p| Some(p.iter().map(|c| c.neg()).collect()))?)?.map(|p| Some(p.iter().map(|c| c.neg()).collect())),
            (Func::Round, [x]) => floor(&self.make(x)?.map(|p| plus(p, &flat(Q::ONE.div(two)?)))?),
            (Func::Sign | Func::Heaviside | Func::Abs, [x]) => self.make(x)?.split(|p, a, b, out| {
                for (to, s) in signs(p, a, b)? {
                    let s = i128::from(s);
                    out.push((to, match f {
                        Func::Abs => if s < 0 { p.iter().map(|c| c.neg()).collect() } else { p.clone() },
                        Func::Sign => flat(Q::whole(s)),
                        _ => flat(Q::whole(1 + s).div(two)?),
                    }));
                }
                Some(())
            }),
            (Func::Max | Func::Min, [x, y]) => {
                let (x, y) = (self.make(x)?, self.make(y)?);
                // max(x, y) = y + max(x − y, 0)
                let apart = x.with(&y, |p, q| plus(p, &q.iter().map(|c| c.neg()).collect()))?;
                let kept = apart.split(|p, a, b, out| {
                    for (to, s) in signs(p, a, b)? {
                        out.push((to, if (s > 0) == (f == Func::Max) { p.clone() } else { Vec::new() }));
                    }
                    Some(())
                })?;
                y.with(&kept, plus)
            }
            (Func::Mod, [x, m]) => {
                let (x, m) = (self.make(x)?, self.fixed(m).filter(|m| m.n != 0)?);
                let steps = floor(&x.map(|p| p.iter().map(|c| c.div(m)).collect())?)?;
                x.with(&steps, |p, q| plus(p, &q.iter().map(|c| c.mul(m.neg())).collect::<Option<Vec<_>>>()?))
            }
            (Func::Piece, a) => self.cases(a),
            _ => None,
        }
    }

    /// 積 $a\,(-1)^{\lfloor c_1t\rfloor}(-1)^{\lfloor c_2t\rfloor}\cdots$（$c_k>0$）の、a と $c_k$ の並び
    fn waves(&self, e: &Expr, a: &mut Q, list: &mut Vec<Q>) -> Option<()> {
        match e {
            Expr::Bin(BinOp::Mul, x, y) => {
                self.waves(x, a, list)?;
                self.waves(y, a, list)
            }
            Expr::Neg(x) => {
                *a = a.neg();
                self.waves(x, a, list)
            }
            Expr::Bin(BinOp::Pow, base, k) if self.number(base) == Some(Q::whole(-1)) => {
                let Expr::Call(Func::Floor, x) = &**k else { return None };
                let [x] = x.as_slice() else { return None };
                if jumps(x) {
                    return None;
                }
                match self.build(x)?.polys.as_slice() {
                    [p] => match p[..] {
                        [Q { n: 0, .. }, c] if c.n > 0 => list.push(c),
                        _ => return None,
                    },
                    _ => return None,
                }
                Some(())
            }
            // 初めの場合が区間の全部で成り立つ場合分け
            Expr::Call(Func::Piece, v) => {
                let (Expr::Num(k), Expr::Num(_)) = (v.first()?, v.get(1)?) else { return None };
                let value = 2 + *k as usize;
                for m in v.get(2..value)? {
                    // 端の 1 点を除いて正
                    if jumps(m) || !self.make(m)?.polys.iter().all(|p| signs(p, self.ends.0, self.ends.1).is_some_and(|s| s.iter().all(|x| x.1 > 0))) {
                        return None;
                    }
                }
                self.waves(v.get(value)?, a, list)
            }
            e if !jumps(e) => {
                *a = a.mul(self.fixed(e)?)?;
                Some(())
            }
            _ => None,
        }
    }

    /// 波の積の積分の、正の部分と負の部分。同じ波 2 つの積は 1。いちばん細かい波の 1 周期（$2/c$）の中でほかの波が変わらず、
    /// 両端が周期の倍数なら、周期ごとに打ち消し合って 0
    fn flat_waves(&self, e: &Expr) -> Option<(Q, Q)> {
        let (mut a, mut list) = (Q::ONE, Vec::new());
        self.waves(e, &mut a, &mut list)?;
        let mut left: Vec<Q> = Vec::new();
        for c in list {
            match left.iter().position(|o| *o == c) {
                Some(k) => drop(left.swap_remove(k)),
                None => left.push(c),
            }
        }
        let whole = a.mul(self.ends.1.sub(self.ends.0)?)?;
        let size = if whole.n < 0 { whole.neg() } else { whole };
        if left.is_empty() {
            return Some(if whole.n < 0 { (Q::ZERO, size) } else { (size, Q::ZERO) });
        }
        let mut fast = left[0];
        for c in &left[1..] {
            if c.cmp(fast)?.is_gt() {
                fast = *c;
            }
        }
        let half = fast.div(Q::whole(2))?;
        let even = |v: Q| Some(half.mul(v)?.d == 1);
        if !even(self.ends.0)? || !even(self.ends.1)? {
            return None;
        }
        for c in left.iter().filter(|c| **c != fast) {
            if half.div(*c)?.d != 1 {
                return None;
            }
        }
        let part = size.div(Q::whole(2))?;
        Some((part, part))
    }

    /// 場合分け（引数の並びは [`crate::functions::piece_index`]）。値の無い区間があれば None
    fn cases(&self, a: &[Expr]) -> Option<Fun> {
        // まだ値の決まっていない所が 1
        let mut open = self.constant(Q::ONE);
        let mut out = self.constant(Q::ZERO);
        let mut pos = 0;
        while pos + 2 < a.len() {
            let (Expr::Num(k), Expr::Num(strict)) = (&a[pos], &a[pos + 1]) else { return None };
            let value = pos + 2 + *k as usize;
            let mut here = Fun { cuts: open.cuts.clone(), polys: open.polys.clone() };
            for (j, m) in a.get(pos + 2..value)?.iter().enumerate() {
                let holds = self.make(m)?.split(|p, a, b, out| {
                    for (to, s) in signs(p, a, b)? {
                        // 区間でずっと 0 なら、等号の入る条件だけが成り立つ
                        let holds = s > 0 || s == 0 && *strict as u64 >> j & 1 == 0;
                        out.push((to, flat(Q::whole(i128::from(holds)))));
                    }
                    Some(())
                })?;
                here = here.with(&holds, times)?;
            }
            if here.polys.iter().any(|p| !p.is_empty()) {
                // 使う区間だけの値（ほかの区間に、読めない式の値は無い）
                out = out.with(&self.make(a.get(value)?)?.with(&here, times)?, plus)?;
                open = open.with(&here, |p, q| plus(p, &q.iter().map(|c| c.neg()).collect()))?;
            }
            if open.polys.iter().all(|p| p.is_empty()) {
                return Some(out);
            }
            pos = value + 1;
        }
        None
    }
}

fn floor(x: &Fun) -> Option<Fun> {
    x.split(|p, a, b, out| {
        match p[..] {
            [] => out.push((b, Vec::new())),
            [c] => out.push((b, flat(Q::whole(c.floor())))),
            [c, m] => {
                let (from, to) = (at(p, a)?, at(p, b)?);
                let up = m.n > 0;
                // 上るときは次の整数で、下るときは今の整数で割る
                let mut k = if up { from.floor() } else { -from.neg().floor() - 1 };
                loop {
                    let edge = Q::whole(if up { k + 1 } else { k });
                    if edge.cmp(to)?.is_ge() == up || edge == to {
                        out.push((b, flat(Q::whole(k))));
                        break;
                    }
                    out.push((edge.sub(c)?.div(m)?, flat(Q::whole(k))));
                    if out.len() > MOST {
                        return None;
                    }
                    k += if up { 1 } else { -1 };
                }
            }
            _ => return None,
        }
        Some(())
    })
}

/// 文字が `var` だけの式 `f` の $\int_a^b f\,d(var)$ の、正の部分と負の部分の大きさ（$a<b$）。区分ごとの多項式でなければ None
fn sides(f: &Expr, var: &str, (a, b): (Q, Q)) -> Option<(Q, Q)> {
    let mut used = Vec::new();
    f.collect_vars(&mut used);
    if a.cmp(b)?.is_ge() || used.iter().any(|n| n != var) {
        return None;
    }
    let m = Maker { var, ends: (a, b) };
    let mut parts = Vec::new();
    factors(f, &mut parts);
    let mut names: Vec<String> = parts.iter().map(|p| format!("{p:?}")).collect();
    names.sort();
    let key = format!("{var} {:?} {}", (a, b), names.join(" * "));
    if let Some(v) = DONE.with(|d| d.borrow().get(&key).copied()) {
        return v;
    }
    let v = (|| {
        let made = parts.iter().map(|p| m.make(p)).collect::<Option<Vec<_>>>()?;
        let (last, rest) = made.split_last()?;
        // 最後の 1 つは、掛けた関数を作らずに足す
        let mut head: Option<Fun> = None;
        for g in rest {
            head = Some(match &head {
                None => g.map(|p| Some(p.clone()))?,
                Some(h) => h.with(g, times)?,
            });
        }
        let one = m.constant(Q::ONE);
        let (mut up, mut down) = (Tally::default(), Tally::default());
        head.as_ref().unwrap_or(&one).walk(last, |from, to, p, q| {
            let h = times(p, q)?;
            let mut from = from;
            for (to, s) in signs(&h, from, to)? {
                if s != 0 {
                    let mut area = Q::ZERO;
                    for (k, c) in h.iter().enumerate() {
                        let k = k as i128 + 1;
                        area = area.add(c.div(Q::whole(k))?.mul(to.powi(k)?.sub(from.powi(k)?)?)?)?;
                    }
                    if s > 0 { up.add(area)? } else { down.add(area.neg())? }
                }
                from = to;
            }
            Some(())
        })?;
        Some((up.total()?, down.total()?))
    })();
    if crate::effort::over() {
        return v;
    }
    DONE.with(|d| {
        let mut d = d.borrow_mut();
        if d.len() > 1 << 14 {
            d.clear();
        }
        d.insert(key, v);
    });
    v
}

/// 分母ごとに足す（足すたびの約分を減らす）
#[derive(Default)]
struct Tally(Vec<Q>);

impl Tally {
    fn add(&mut self, v: Q) -> Option<()> {
        let room = self.0.len() < 64;
        match self.0.iter_mut().find(|q| q.d == v.d) {
            Some(q) => q.n = q.n.checked_add(v.n)?,
            None if room => self.0.push(v),
            None => {
                let t = self.total()?.add(v)?;
                self.0 = vec![t];
            }
        }
        Some(())
    }

    fn total(&self) -> Option<Q> {
        self.0.iter().try_fold(Q::ZERO, |s, q| s.add(Q::new(q.n, q.d)?))
    }
}

/// スライダーを、その値の数に
fn settled(e: &Expr, var: &str, params: &Params) -> Expr {
    e.substitute(&|n: &str| (n != var).then(|| params.get(n)).flatten().filter(|c| c.im == 0.0).map(|c| Expr::Num(c.re)))
}

/// 端が有理数の $\int_{lo}^{hi}f\,d(var)$ の正の部分と負の部分（`f`・端は開いた式。$lo<hi$）
pub(crate) fn between(f: &Expr, var: &str, lo: &Expr, hi: &Expr, params: &Params) -> Option<(Q, Q)> {
    if !jumps(f) {
        return None;
    }
    let m = Maker { var, ends: (Q::ZERO, Q::ONE) };
    let end = |e: &Expr| match &m.build(&settled(e, "", params))?.polys[..] {
        [p] if p.len() < 2 => Some(p.first().copied().unwrap_or(Q::ZERO)),
        _ => None,
    };
    let (f, ends) = (settled(f, var, params), (end(lo)?, end(hi)?));
    if ends.0.cmp(ends.1)?.is_lt() {
        if let Some(v) = (Maker { var, ends }).flat_waves(&f) {
            return Some(v);
        }
    }
    sides(&f, var, ends)
}

/// 定積分の値（端の向きも見る）
pub(crate) fn integral(f: &Expr, var: &str, lo: &Expr, hi: &Expr, params: &Params) -> Option<Q> {
    if let Some((up, down)) = between(f, var, lo, hi, params) {
        return up.sub(down);
    }
    between(f, var, hi, lo, params).and_then(|(up, down)| down.sub(up))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn value(f: &str, a: f64, b: f64) -> Option<(i128, i128)> {
        let e = crate::parser::parse(f).unwrap();
        integral(&e, "x", &Expr::Num(a), &Expr::Num(b), &Params::new()).map(|q| (q.n, q.d))
    }

    #[test]
    fn steps_and_bends_are_added_exactly() {
        assert_eq!(value("floor(x)", 0.0, 3.0), Some((3, 1)));
        assert_eq!(value("floor(-2x)", 0.0, 1.0), Some((-3, 2)));
        assert_eq!(value("ceil(x)*x", 0.0, 2.0), Some((7, 2)));
        assert_eq!(value("round(x)", 0.0, 2.0), Some((2, 1)));
        assert_eq!(value("abs(x-1)", 0.0, 3.0), Some((5, 2)));
        assert_eq!(value("abs(x^2-1/4)", 0.0, 1.0), Some((1, 4)));
        // 根が 3 つ（−1・0・1、−1・0・1/2、0・1・2）
        assert_eq!(value("abs(x^3-x)", -2.0, 2.0), Some((5, 1)));
        assert_eq!(value("abs(x^3+x^2/2-x/2)", -2.0, 1.0), Some((71, 32)));
        assert_eq!(value("max(x^3-3x^2+2x,0)", -1.0, 3.0), Some((5, 2)));
        assert_eq!(value("max(x,1-x)", 0.0, 1.0), Some((3, 4)));
        assert_eq!(value("min(x,1-x)", 1.0, 0.0), Some((-1, 4)));
        assert_eq!(value("mod(x,1/2)", 0.0, 1.0), Some((1, 4)));
        assert_eq!(value("sign(x)*x^3", -1.0, 1.0), Some((1, 2)));
        // 直交する波
        for (i, j, want) in [(1, 1, (1, 1)), (1, 2, (0, 1)), (9, 10, (0, 1)), (12, 12, (1, 1)), (3, 12, (0, 1))] {
            assert_eq!(value(&format!("(-1)^(floor(2^({i})*x))*(-1)^(floor(2^({j})*x))"), 0.0, 1.0), Some(want), "{i} {j}");
        }
    }

    /// 割り切れないほど細かい波。1 周期ごとに打ち消し合うときだけ、割らずに決める
    #[test]
    fn waves_finer_than_the_pieces() {
        let wave = |c: &str| format!("(-1)^(floor({c}*x))");
        let two = |a: &str, b: &str| format!("{}*{}", wave(a), wave(b));
        assert_eq!(value(&two("2^31", "2^32"), 0.0, 1.0), Some((0, 1)));
        assert_eq!(value(&two("2^32", "2^32"), 0.0, 3.0), Some((3, 1)));
        assert_eq!(value(&format!("-5*{}", two("2^40", "2^40")), 0.0, 1.0), Some((-5, 1)));
        assert_eq!(value(&wave("2^32"), 0.0, 1.0), Some((0, 1)));
        // 周期がそろわない波は、割って足す: ∫₀¹(−1)^{⌊2x⌋+⌊3x⌋} = 1/3 − 1/6 + 1/6 − 1/3 = 0、∫₀¹(−1)^{⌊3x⌋} = 1/3
        assert_eq!(value(&two("2", "3"), 0.0, 1.0), Some((0, 1)));
        assert_eq!(value(&wave("3"), 0.0, 1.0), Some((1, 3)));
        assert_eq!(value(&two("3", "5"), 0.0, 1.0), Some((1, 15)));
        // 細かくて割れない、そろわない波は決めない
        assert_eq!(value(&two("2^31+1", "2^32"), 0.0, 1.0), None);
    }

    #[test]
    fn what_is_not_a_polynomial_between_rational_cuts_is_left_alone() {
        for f in ["x^2", "abs(x^2-2)", "floor(x^2)", "floor(1/(x+1))", "abs(sin(x))", "floor(x)^x", "floor(2^30*x)", "floor(a*x)"] {
            assert_eq!(value(f, 0.0, 3.0), None, "{f}");
        }
    }
}
