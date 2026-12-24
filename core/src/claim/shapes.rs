//! 数の集合の形（文書 34 の NS3）: 数直線の集合を、区間・点、等間隔の点 $\{a+dk\}$、分数の格子 $\{\frac pq\}$（分母の素数を決めたもの）の
//! ∪・∩・補集合にして、包含をちょうど決める。書き方の違う同じ集合（$\{3k\}\cup\{3k+1\}\cup\{3k+2\}$ と $\mathbb Z$）が、ここで等しくなる。
//!
//! - [`Form`]: 部品の組み合わせ。端は式のまま（[`Pt`]）、格子は有理数の [`Coset`]
//! - [`Map`]: 出てくる端で数直線を切り、切った間ごとに、点を「どの格子に入るか」で組に分ける（[`Kind`]）。集合はどの組の上でも
//!   一定なので、$A\setminus B$ が空かは、真になる組に本当に点があるかで決まる
//! - 組に点があるか（[`Map::point_in`]）: 格子を有限個の格子で覆えるかは、剰余類の数が有限なものだけを見ればよい（分母の素数が足りない格子は、
//!   どれだけ集めても、どの区間の中も覆えない）。だから共通の周期の剰余を 1 回りすれば、見えている範囲に頼らずに決まる
//! - 集合を読むのは [`read`]。形に直せない集合・大小の分からない端は None で、今までの道に任せる（ここで真・偽を言わない）

mod coset;
mod image;
mod read;
mod sums;

use crate::eval::Params;
use crate::exact::num::{self, Int, Rat};
use crate::functions::Func;
use crate::parser::{BinOp, Expr, SetE};
use coset::{Coset, Primes};
use dashu::base::Abs;
use std::cell::Cell;
use std::cmp::Ordering;

/// 1 つの主張で調べる組の数の上限（超えたら答えない。時計に頼らない）
const WORK: usize = 2_000_000;

// ---------------------------------------------------------------------------
// 数直線の点
// ---------------------------------------------------------------------------

/// 端の数。`q` は有理数と分かったときの値
#[derive(Debug, Clone)]
struct Pt {
    e: Expr,
    v: f64,
    q: Option<Rat>,
}

fn fraction_expr(q: &Rat) -> Expr {
    let f = |n: &Int| n.to_f64().value();
    let (n, d) = (f(q.numerator()), f(&coset::den(q)));
    if d == 1.0 { Expr::Num(n) } else { Expr::Bin(BinOp::Div, Box::new(Expr::Num(n)), Box::new(Expr::Num(d))) }
}

impl Pt {
    fn rational(q: Rat) -> Pt {
        Pt { e: fraction_expr(&q), v: q.to_f64().value(), q: Some(q) }
    }

    fn whole(k: i32) -> Pt {
        Pt::rational(Rat::from(k))
    }

    /// 数とスライダーだけの式の値。丸めた小数は、元の数が分からないので使わない
    fn new(e: &Expr, params: &Params) -> Option<Pt> {
        let open = super::sets::expanded(e, params).ok()?;
        if let Some(q) = crate::belongs::exact_rational(e, params) {
            return Some(Pt::rational(q));
        }
        let v = super::sets::numbers(std::slice::from_ref(&open), params)?[0];
        let rounded = Cell::new(!v.is_finite());
        let given = |n: &str| params.get(n).map(|c| c.re);
        open.rewrite(&|x| {
            let v = match x {
                Expr::Num(v) => Some(*v),
                Expr::Var(n) => given(n),
                _ => None,
            };
            rounded.set(rounded.get() || v.is_some_and(crate::belongs::is_rounded));
            None
        });
        (!rounded.get()).then_some(Pt { e: open, v, q: None })
    }

    /// 無理数か（分からなければ None）
    fn irrational(&self) -> Option<bool> {
        if self.q.is_some() {
            return Some(false);
        }
        crate::belongs::rational(&self.e)?.ok().filter(|r| !r).map(|r| !r)
    }

    fn cmp(&self, o: &Pt, params: &Params) -> Option<Ordering> {
        if let (Some(a), Some(b)) = (&self.q, &o.q) {
            return Some(a.cmp(b));
        }
        if self.e == o.e {
            return Some(Ordering::Equal);
        }
        if (self.v - o.v).abs() > 1e-9 * (1.0 + self.v.abs().max(o.v.abs())) {
            return self.v.partial_cmp(&o.v);
        }
        crate::belongs::order(&self.e, &o.e, params).map(|s| s.cmp(&0))
    }

    /// 式で作り直す（有理数どうしなら分数のまま）
    fn both(&self, o: &Pt, op: BinOp, params: &Params) -> Option<Pt> {
        if let (Some(a), Some(b)) = (&self.q, &o.q) {
            return Some(Pt::rational(match op {
                BinOp::Add => a + b,
                BinOp::Sub => a - b,
                BinOp::Mul => a * b,
                BinOp::Div if !b.is_zero() => a / b,
                _ => return None,
            }));
        }
        Pt::new(&Expr::Bin(op, Box::new(self.e.clone()), Box::new(o.e.clone())), params)
    }

    /// 分母の小さい有理数か（画面に出せて、倍精度の式にしても値が変わらない）
    fn simple(&self) -> bool {
        self.q.as_ref().is_some_and(|q| coset::den(q) <= Int::from(1_000_000) && q.numerator().clone().abs() < Int::from(1i64 << 53))
    }

    fn sign(&self) -> Option<i32> {
        match &self.q {
            Some(q) => Some(num::sign(q)),
            None => (self.v.abs() > 1e-9).then(|| if self.v > 0.0 { 1 } else { -1 }),
        }
    }

    /// 画面に出す文
    fn text(&self) -> String {
        match &self.q {
            Some(q) if self.simple() => plain_text(q),
            Some(_) => crate::limit::number_text(self.v),
            None => root_two(&self.e).unwrap_or_else(|| crate::limit::number_text(self.v)),
        }
    }
}

/// 反例の数の文: 小数第 6 位までで終わるものは小数（ほかの主張の行と同じ）、ほかは分数
fn plain_text(q: &Rat) -> String {
    let ends = coset::whole(&(q * Rat::from(1_000_000)));
    let v = q.to_f64().value();
    if ends && v.abs() < 1e6 && !coset::whole(q) { crate::limit::number_text(v) } else { rational_text(q) }
}

fn rational_text(q: &Rat) -> String {
    let (n, d) = (q.numerator().clone(), coset::den(q));
    let minus = if n < Int::ZERO { "−" } else { "" };
    let n = n.abs();
    if d == Int::ONE { format!("{minus}{n}") } else { format!("{minus}{n}/{d}") }
}

/// 反例に選んだ無理数 $q\sqrt2$ の文
fn root_two(e: &Expr) -> Option<String> {
    let Expr::Bin(BinOp::Mul, q, r) = e else { return None };
    if **r != Expr::Call(Func::Sqrt, vec![Expr::Num(2.0)]) {
        return None;
    }
    let (n, d) = match &**q {
        Expr::Num(n) => (*n, 1.0),
        Expr::Bin(BinOp::Div, n, d) => match (&**n, &**d) {
            (Expr::Num(n), Expr::Num(d)) => (*n, *d),
            _ => return None,
        },
        _ => return None,
    };
    let minus = if n < 0.0 { "−" } else { "" };
    let times = if n.abs() == 1.0 { String::new() } else { format!("{}", n.abs()) };
    Some(if d == 1.0 { format!("{minus}{times}√2") } else { format!("{minus}{times}√2/{d}") })
}

/// 区間の端: 数と、開いているか。None は ±∞
type End = Option<(Pt, bool)>;

#[derive(Debug, Clone)]
struct Seg {
    lo: End,
    hi: End,
}

impl Seg {
    fn all() -> Seg {
        Seg { lo: None, hi: None }
    }

    fn point(p: Pt) -> Seg {
        Seg { lo: Some((p.clone(), false)), hi: Some((p, false)) }
    }

    fn above(p: Pt, open: bool) -> Seg {
        Seg { lo: Some((p, open)), hi: None }
    }

    fn below(p: Pt, open: bool) -> Seg {
        Seg { lo: None, hi: Some((p, open)) }
    }

    fn endless(&self) -> bool {
        self.lo.is_none() && self.hi.is_none()
    }
}

// ---------------------------------------------------------------------------
// 形
// ---------------------------------------------------------------------------

#[derive(Debug, Clone)]
enum Form {
    /// 点と区間の和
    Segs(Vec<Seg>),
    Grid(Coset),
    Not(Box<Form>),
    And(Vec<Form>),
    Or(Vec<Form>),
}

impl Form {
    fn empty() -> Form {
        Form::Segs(Vec::new())
    }

    fn all() -> Form {
        Form::Segs(vec![Seg::all()])
    }

    fn not(self) -> Form {
        match self {
            Form::Not(f) => *f,
            f => Form::Not(Box::new(f)),
        }
    }

    fn and(self, o: Form) -> Form {
        Form::And(vec![self, o])
    }

    fn minus(self, o: Form) -> Form {
        Form::And(vec![self, o.not()])
    }

    fn grids<'a>(&'a self, out: &mut Vec<&'a Coset>) {
        match self {
            Form::Segs(_) => {}
            Form::Grid(c) => {
                if !out.contains(&c) {
                    out.push(c);
                }
            }
            Form::Not(f) => f.grids(out),
            Form::And(v) | Form::Or(v) => v.iter().for_each(|f| f.grids(out)),
        }
    }

    fn ends<'a>(&'a self, out: &mut Vec<&'a Pt>) {
        match self {
            Form::Segs(v) => out.extend(v.iter().flat_map(|s| [&s.lo, &s.hi]).flatten().map(|e| &e.0)),
            Form::Grid(_) => {}
            Form::Not(f) => f.ends(out),
            Form::And(v) | Form::Or(v) => v.iter().for_each(|f| f.ends(out)),
        }
    }

    /// $\{ax+b\}$（格子があるときは、a・b は有理数だけ）
    fn moved(&self, a: &Pt, b: &Pt, params: &Params) -> Option<Form> {
        let go = |v: &[Form]| v.iter().map(|f| f.moved(a, b, params)).collect::<Option<Vec<_>>>();
        Some(match self {
            Form::Segs(v) => Form::Segs(v.iter().map(|s| s.moved(a, b, params)).collect::<Option<_>>()?),
            Form::Grid(c) => Form::Grid(c.moved(a.q.as_ref()?, b.q.as_ref()?)?),
            Form::Not(f) => f.moved(a, b, params)?.not(),
            Form::And(v) => Form::And(go(v)?),
            Form::Or(v) => Form::Or(go(v)?),
        })
    }
}

impl Seg {
    fn moved(&self, a: &Pt, b: &Pt, params: &Params) -> Option<Seg> {
        let end = |e: &End| -> Option<End> {
            Some(match e {
                None => None,
                Some((p, open)) => Some((p.both(a, BinOp::Mul, params)?.both(b, BinOp::Add, params)?, *open)),
            })
        };
        let (lo, hi) = (end(&self.lo)?, end(&self.hi)?);
        Some(if a.sign()? > 0 { Seg { lo, hi } } else { Seg { lo: hi, hi: lo } })
    }
}

// ---------------------------------------------------------------------------
// 切った数直線と、点の組
// ---------------------------------------------------------------------------

/// 番号にした形。`Span(a, b)` は場所 a..=b（切り目 i は 2i + 1、その前の間は 2i）
enum Node {
    Spans(Vec<(usize, usize)>),
    Atom(usize),
    Not(Box<Node>),
    And(Vec<Node>),
    Or(Vec<Node>),
}

/// どの格子に入るかで分けた点の組（ほかの格子にも入る点は除く）。`set` が None なら、どの格子にも入らない数（無理数など）
struct Kind {
    set: Option<Coset>,
    inside: Vec<bool>,
}

/// 組の点の探しの結果
enum Found {
    Nothing,
    At(Pt),
    /// あることは分かったが、例を作れなかった
    Somewhere,
}

struct Map<'a> {
    params: &'a Params,
    cuts: Vec<Pt>,
    atoms: Vec<Coset>,
    kinds: Vec<Kind>,
    work: Cell<usize>,
}

impl<'a> Map<'a> {
    fn new(forms: &[&Form], params: &'a Params) -> Option<Map<'a>> {
        let (mut grids, mut ends) = (Vec::new(), Vec::new());
        for f in forms {
            f.grids(&mut grids);
            f.ends(&mut ends);
        }
        let mut cuts: Vec<Pt> = Vec::new();
        for p in ends {
            let (mut lo, mut hi) = (0, cuts.len());
            let mut same = false;
            while lo < hi {
                let m = (lo + hi) / 2;
                match p.cmp(&cuts[m], params)? {
                    Ordering::Less => hi = m,
                    Ordering::Greater => lo = m + 1,
                    Ordering::Equal => {
                        same = true;
                        break;
                    }
                }
            }
            if !same {
                cuts.insert(lo, p.clone());
            }
        }
        let mut map = Map { params, cuts, atoms: grids.into_iter().cloned().collect(), kinds: Vec::new(), work: Cell::new(0) };
        // 有理数の全部も格子の 1 つに入れておく（どの格子にも入らない有理数の例を出すため）
        let mut sets: Vec<Coset> = vec![Coset::rationals()];
        for a in &map.atoms {
            for k in 0..sets.len() {
                map.charge(4)?;
                if let Some(m) = sets[k].meet(a) {
                    if !sets.contains(&m) {
                        sets.push(m);
                    }
                }
            }
        }
        let none = Kind { set: None, inside: vec![false; map.atoms.len()] };
        let mut kinds = vec![none];
        for s in sets {
            map.charge(4 * map.atoms.len())?;
            let inside = map.atoms.iter().map(|a| s.within(a)).collect();
            kinds.push(Kind { set: Some(s), inside });
        }
        map.kinds = kinds;
        Some(map)
    }

    /// 仕事を数える。上限を超えたら None
    fn charge(&self, n: usize) -> Option<()> {
        self.work.set(self.work.get() + n);
        (self.work.get() <= WORK).then_some(())
    }

    fn node(&self, f: &Form) -> Option<Node> {
        let all = |v: &[Form]| v.iter().map(|f| self.node(f)).collect::<Option<Vec<_>>>();
        let place = |p: &Pt| self.find_cut(p).map(|(k, _)| k);
        Some(match f {
            Form::Segs(v) => {
                let mut out = Vec::new();
                for s in v {
                    let a = match &s.lo {
                        None => 0,
                        Some((p, open)) => 2 * place(p)? + 1 + usize::from(*open),
                    };
                    let b = match &s.hi {
                        None => 2 * self.cuts.len(),
                        Some((p, open)) => 2 * place(p)? + 1 - usize::from(*open),
                    };
                    if a <= b {
                        out.push((a, b));
                    }
                }
                Node::Spans(out)
            }
            Form::Grid(c) => Node::Atom(self.atoms.iter().position(|a| a == c)?),
            Form::Not(f) => Node::Not(Box::new(self.node(f)?)),
            Form::And(v) => Node::And(all(v)?),
            Form::Or(v) => Node::Or(all(v)?),
        })
    }

    /// p の切り目の番号（ちょうど切り目なら真）。切り目でなければ、すぐ右の切り目
    fn find_cut(&self, p: &Pt) -> Option<(usize, bool)> {
        let (mut lo, mut hi) = (0, self.cuts.len());
        while lo < hi {
            let m = (lo + hi) / 2;
            match p.cmp(&self.cuts[m], self.params)? {
                Ordering::Less => hi = m,
                Ordering::Greater => lo = m + 1,
                Ordering::Equal => return Some((m, true)),
            }
        }
        Some((lo, false))
    }

    /// 場所と「どの格子に入るか」での真偽（分からない格子の入り方で変わるなら None）
    fn eval(n: &Node, place: usize, inside: &dyn Fn(usize) -> Option<bool>) -> Option<bool> {
        let any = |v: &[Node], want: bool| {
            let mut unknown = false;
            for n in v {
                match Self::eval(n, place, inside) {
                    Some(b) if b == want => return Some(want),
                    Some(_) => {}
                    None => unknown = true,
                }
            }
            if unknown { None } else { Some(!want) }
        };
        match n {
            Node::Spans(v) => Some(v.iter().any(|(a, b)| (*a..=*b).contains(&place))),
            Node::Atom(k) => inside(*k),
            Node::Not(n) => Self::eval(n, place, inside).map(|b| !b),
            Node::And(v) => any(v, false),
            Node::Or(v) => any(v, true),
        }
    }

    fn at_cut(&self, n: &Node, k: usize) -> Option<bool> {
        let p = &self.cuts[k];
        let irrational = Cell::new(None);
        Self::eval(n, 2 * k + 1, &|a| match &p.q {
            Some(q) => Some(self.atoms[a].contains(q)),
            None => {
                if irrational.get().is_none() {
                    irrational.set(Some(p.irrational()));
                }
                irrational.get().flatten().filter(|i| *i).map(|_| false)
            }
        })
    }

    fn in_gap(&self, n: &Node, gap: usize, kind: &Kind) -> bool {
        Self::eval(n, 2 * gap, &|a| Some(kind.inside[a])).unwrap_or(false)
    }

    /// 有理数 q が入るか
    fn has(&self, n: &Node, q: &Rat) -> Option<bool> {
        let (k, on) = self.find_cut(&Pt::rational(q.clone()))?;
        Self::eval(n, 2 * k + usize::from(on), &|a| Some(self.atoms[a].contains(q)))
    }

    fn gap_ends(&self, gap: usize) -> (Option<&Pt>, Option<&Pt>) {
        (gap.checked_sub(1).map(|k| &self.cuts[k]), self.cuts.get(gap))
    }

    /// 間の中の数か（端は入らない）
    fn inside_gap(&self, gap: usize, x: &Rat) -> Option<bool> {
        let (lo, hi) = self.gap_ends(gap);
        let x = Pt::rational(x.clone());
        if let Some(l) = lo {
            if x.cmp(l, self.params)? != Ordering::Greater {
                return Some(false);
            }
        }
        match hi {
            Some(h) => Some(x.cmp(h, self.params)? == Ordering::Less),
            None => Some(true),
        }
    }

    /// 間の中の、なるべく 0 に近い有理数
    fn rational_in(&self, gap: usize) -> Option<Rat> {
        if self.inside_gap(gap, &Rat::ZERO)? {
            return Some(Rat::ZERO);
        }
        let near = |p: &Pt| p.q.clone().or_else(|| Rat::try_from(p.v).ok());
        let (lo, hi) = self.gap_ends(gap);
        // 桁の少ない小数（分子・分母を倍精度の式にしても変わらない。√3 と 1.7320508075688 の間も）
        if let (Some(l), Some(h)) = (lo, hi) {
            for k in 0..=15 {
                let ten = Rat::from(10i64.pow(k));
                let q = (Rat::from(coset::floor(&(near(l)? * &ten))) + Rat::ONE) / &ten;
                let v = q.to_f64().value();
                if v > l.v && v < h.v && self.inside_gap(gap, &q) == Some(true) {
                    return Some(q);
                }
            }
        }
        let guess = match (lo, hi) {
            (Some(l), Some(h)) => (near(l)? + near(h)?) / Rat::from(2),
            (Some(l), None) => near(l)? + Rat::ONE,
            (None, Some(h)) => near(h)? - Rat::ONE,
            (None, None) => Rat::ZERO,
        };
        self.inside_gap(gap, &guess)?.then_some(guess)
    }

    /// 組 `kind` の点が、間 `gap` の中にあるか
    fn point_in(&self, kind: &Kind, gap: usize) -> Option<Found> {
        let Some(x) = &kind.set else {
            // 無理数は、どの間にもある
            let r = self.rational_in(gap)?;
            let (lo, hi) = self.gap_ends(gap);
            let root = std::f64::consts::SQRT_2;
            for d in [1i64, 2, 3, 4, 5, 8, 10, 100, 1000, 1_000_000] {
                let mid = (r.to_f64().value() * d as f64 / root).round();
                for n in [0.0, 1.0, -1.0, 2.0, -2.0].map(|k| mid + k) {
                    let v = n / d as f64 * root;
                    let room = 1e-9 * (1.0 + v.abs());
                    if n != 0.0 && lo.is_none_or(|l| v > l.v + room) && hi.is_none_or(|h| v < h.v - room) {
                        let q = Rat::from(n as i64) / Rat::from(d);
                        let e = Expr::Bin(BinOp::Mul, Box::new(fraction_expr(&q)), Box::new(Expr::Call(Func::Sqrt, vec![Expr::Num(2.0)])));
                        return Some(Found::At(Pt { e, v, q: None }));
                    }
                }
            }
            return Some(Found::Somewhere);
        };
        // 除く格子のうち、剰余類の数が有限のものの共通の周期
        let others: Vec<usize> = (0..self.atoms.len()).filter(|&k| !kind.inside[k]).collect();
        let mut turns = Int::ONE;
        let mut near = Vec::new();
        for &k in &others {
            self.charge(4)?;
            if let Some(i) = x.meet(&self.atoms[k]).and_then(|m| x.index_of(&m)) {
                turns = num::lcm(&turns, &i);
                near.push(k);
            }
        }
        let turns = i64::try_from(&turns).ok().filter(|t| *t <= WORK as i64)?;
        if x.dense() { self.dense_point(x, gap, turns, &near, &others) } else { self.spaced_point(x, gap, turns, &others) }
    }

    /// 等間隔の点 x の、間の中で、`others` のどれにも入らないもの（0 に近い順に、共通の周期の 1 回りまで）
    fn spaced_point(&self, x: &Coset, gap: usize, turns: i64, others: &[usize]) -> Option<Found> {
        let start = coset::floor(&((self.near_zero(gap)? - &x.b) / &x.c));
        let far = Int::from(turns) + Int::from(4);
        let mut open = [true, true];
        let mut k = Int::ZERO;
        while (open[0] || open[1]) && k <= far {
            for (side, sign) in [(0, 1), (1, -1)] {
                if !open[side] {
                    continue;
                }
                let step = if sign > 0 { k.clone() } else { -(&k + Int::ONE) };
                let q = x.at(&(&start + step));
                self.charge(1 + others.len())?;
                if !self.inside_gap(gap, &q)? {
                    // 初めの数個は、出発の点のずれで外れていることがある
                    if k > Int::from(3) {
                        open[side] = false;
                    }
                } else if !others.iter().any(|&a| self.atoms[a].contains(&q)) {
                    return Some(Found::At(Pt::rational(q)));
                }
            }
            k += Int::ONE;
        }
        Some(Found::Nothing)
    }

    /// 間の閉包の中で 0 にいちばん近い数の近く
    fn near_zero(&self, gap: usize) -> Option<Rat> {
        let (lo, hi) = self.gap_ends(gap);
        let near = |p: &Pt| p.q.clone().or_else(|| (p.v.abs() < 1e12).then(|| Rat::try_from(p.v).ok()).flatten());
        Some(match (lo, hi) {
            (Some(l), _) if l.v >= 0.0 => near(l)?,
            (_, Some(h)) if h.v <= 0.0 => near(h)?,
            _ => Rat::ZERO,
        })
    }

    /// 詰まった格子 x の、間の中で、`others` のどれにも入らないもの
    fn dense_point(&self, x: &Coset, gap: usize, turns: i64, near: &[usize], others: &[usize]) -> Option<Found> {
        let mut free = None;
        for k in 0..turns {
            self.charge(1 + near.len())?;
            let q = x.at(&Int::from(k));
            if !near.iter().any(|&a| self.atoms[a].contains(&q)) {
                free = Some(q);
                break;
            }
        }
        // 剰余類 q + c·turns·ℤ[1/D] が残る。残りの格子は、分母を大きくすれば避けられる
        let Some(q) = free else { return Some(Found::Nothing) };
        let to = self.rational_in(gap)?;
        let small = Rat::from(x.d.small());
        let mut step = &x.c * Rat::from(turns);
        for _ in 0..40 {
            let k = coset::floor(&((&to - &q) / &step));
            for j in 0..12i32 {
                let p = &q + &step * Rat::from(&k + Int::from(if j % 2 == 0 { j / 2 } else { -(j + 1) / 2 }));
                self.charge(1 + others.len())?;
                if self.inside_gap(gap, &p)? && !others.iter().any(|&a| self.atoms[a].contains(&p)) {
                    return Some(Found::At(Pt::rational(p)));
                }
            }
            step /= &small;
        }
        Some(Found::Somewhere)
    }

    /// 集合が空か。空でなければ、点の例（分かりやすいもの。例を作れなければ中が None）
    fn witness(&self, n: &Node) -> Option<Option<Option<Pt>>> {
        let mut found: Option<Option<Pt>> = None;
        let mut take = |p: Option<Pt>| {
            let size = |p: &Option<Pt>| p.as_ref().map_or((3, 0.0), |p| (if p.q.is_none() { 1 } else if p.simple() { 0 } else { 2 }, p.v.abs()));
            if found.as_ref().is_none_or(|f| size(&p) < size(f)) {
                found = Some(p);
            }
        };
        let mut unknown = false;
        for k in 0..self.cuts.len() {
            self.charge(1)?;
            match self.at_cut(n, k) {
                Some(true) => take(Some(self.cuts[k].clone())),
                Some(false) => {}
                None => unknown = true,
            }
        }
        for gap in 0..=self.cuts.len() {
            for kind in &self.kinds {
                self.charge(1 + self.atoms.len())?;
                if self.in_gap(n, gap, kind) {
                    match self.point_in(kind, gap)? {
                        Found::Nothing => {}
                        Found::At(p) => take(Some(p)),
                        Found::Somewhere => take(None),
                    }
                }
            }
        }
        let Some(found) = found else { return if unknown { None } else { Some(None) } };
        // もっと読みやすい数（分母の小さい数）があれば、そちらを
        for d in 1..=12i64 {
            for n0 in 0..=12 * d {
                for s in [1, -1] {
                    let q = Rat::from(s * n0) / Rat::from(d);
                    if self.has(n, &q) == Some(true) {
                        return Some(Some(Some(Pt::rational(q))));
                    }
                }
            }
        }
        // 桁の少ない小数・符号の無いほう
        if let Some(q) = found.as_ref().and_then(|p| p.q.as_ref()) {
            for k in 1..=6 {
                let ten = Rat::from(10i64.pow(k));
                let down = coset::floor(&(q * &ten));
                for top in [down.clone(), &down + Int::ONE] {
                    let x = Rat::from(top) / &ten;
                    if self.has(n, &x) == Some(true) {
                        return Some(Some(Some(Pt::rational(x))));
                    }
                }
            }
            let back = -q.clone();
            if num::sign(q) < 0 && self.has(n, &back) == Some(true) {
                return Some(Some(Some(Pt::rational(back))));
            }
        }
        Some(Some(found))
    }

    /// 間の中で、集合の真の組のうち点のあるもの
    fn live(&self, n: &Node, gap: usize) -> Option<Vec<&Kind>> {
        let mut out = Vec::new();
        for kind in &self.kinds {
            self.charge(1 + self.atoms.len())?;
            if self.in_gap(n, gap, kind) && !matches!(self.point_in(kind, gap)?, Found::Nothing) {
                out.push(kind);
            }
        }
        Some(out)
    }
}

impl Form {
    /// 閉包: 詰まった格子・無理数のある間を、端ごと足す（等間隔の点は、もともと閉じている）
    fn closure(&self, params: &Params) -> Option<Form> {
        let map = Map::new(&[self], params)?;
        let n = map.node(self)?;
        let mut segs = Vec::new();
        for gap in 0..=map.cuts.len() {
            if map.live(&n, gap)?.iter().any(|k| k.set.as_ref().is_none_or(Coset::dense)) {
                let (lo, hi) = map.gap_ends(gap);
                let end = |p: Option<&Pt>| p.map(|p| (p.clone(), false));
                segs.push(Seg { lo: end(lo), hi: end(hi) });
            }
        }
        Some(Form::Or(vec![self.clone(), Form::Segs(segs)]))
    }

    fn interior(&self, params: &Params) -> Option<Form> {
        Some(self.clone().not().closure(params)?.not())
    }
}

// ---------------------------------------------------------------------------
// 主張の道から
// ---------------------------------------------------------------------------

/// 含まれるかの答え
pub(super) enum Inclusion {
    Holds,
    /// 左にあって右に無い点（文・値）。例を作れなければ None
    Fails(Option<(String, f64)>),
}

/// 数直線の集合の包含 a ⊆ b。どちらかを形に直せなければ None
pub(super) fn subset(a: &SetE, b: &SetE, params: &Params) -> Option<Inclusion> {
    let (x, y) = (read::form(a, params)?, read::form(b, params)?);
    let rest = x.minus(y);
    let map = Map::new(&[&rest], params)?;
    let Some(point) = map.witness(&map.node(&rest)?)? else { return Some(Inclusion::Holds) };
    // 反例は、もとの条件に入れ直して確かめる（食い違えば、何も言わない）
    if let Some(p) = point.as_ref().filter(|p| p.q.is_none() || p.simple()) {
        use crate::belongs::Answer;
        // 変数の 2 つ以上ある像は、整数の組を順に試す所属の判定が終わらないことがあるので、形の計算（ちょうど）だけで答える
        let at = |s: &SetE| if variables(s, 0) > 1 { None } else { super::line::belongs(&p.e, s, params).map(|a| a.0) };
        if matches!(at(a), Some(Answer::No)) || matches!(at(b), Some(Answer::Yes)) {
            return None;
        }
    }
    Some(Inclusion::Fails(point.map(|p| (p.text(), p.v))))
}

/// 中の像の、変数の数（いちばん多いもの）
fn variables(s: &SetE, depth: usize) -> usize {
    let go = |s: &SetE| variables(s, depth + 1);
    match s {
        _ if depth > crate::expand::cycles::MAX_NESTING => 0,
        SetE::Named(n) => crate::expand::set_def(n).map_or(0, |d| go(&d)),
        SetE::Union(a, b) | SetE::Inter(a, b) | SetE::Diff(a, b) | SetE::SymDiff(a, b) => go(a).max(go(b)),
        SetE::Complement(a) | SetE::Closure(a) | SetE::Interior(a) | SetE::Boundary(a) | SetE::Exterior(a) => go(a),
        SetE::Builder { point, cond } => crate::bound::names(point, cond, &crate::expand::is_slider).len(),
        _ => 0,
    }
}

/// 等しい 2 つの集合の、共通の形の短い説明（点と区間だけの集合には付けない）
pub(super) fn shape_text(a: &SetE, params: &Params) -> Option<String> {
    let f = read::form(a, params)?;
    let Some(v) = sums::pieces(&f, params) else { return Some(sums::PARTS.into()) };
    sums::described(&v)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 決まった順に数を作る（時計や乱数の種によらない）
    struct Dice(u64);

    impl Dice {
        fn roll(&mut self, n: u64) -> i64 {
            self.0 = self.0.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
            ((self.0 >> 33) % n) as i64
        }

        fn number(&mut self) -> Rat {
            Rat::from(self.roll(13) - 6) / Rat::from([1, 1, 2, 3][self.roll(4) as usize])
        }

        fn form(&mut self, depth: usize) -> Form {
            let k = self.roll(if depth == 0 { 4 } else { 9 });
            match k {
                0 | 1 => {
                    let d = [&[][..], &[], &[], &[2], &[2, 5], &[3]][self.roll(6) as usize].iter().map(|p| Int::from(*p)).collect();
                    let d = if self.roll(6) == 0 { Primes::AllBut(d) } else { Primes::Only(d) };
                    let c = Rat::from(self.roll(6) + 1) / Rat::from([1, 1, 1, 2][self.roll(4) as usize]);
                    Form::Grid(Coset::new(self.number(), c, d).unwrap())
                }
                2 | 3 => {
                    let (a, b) = (self.number(), self.number());
                    let end = |d: &mut Dice, q: Rat| (d.roll(5) > 0).then(|| (Pt::rational(q), d.roll(2) == 0));
                    let (lo, hi) = (end(self, a.clone().min(b.clone())), end(self, a.max(b)));
                    Form::Segs(vec![Seg { lo, hi }])
                }
                4 | 5 => Form::And(vec![self.form(depth - 1), self.form(depth - 1)]),
                6 | 7 => Form::Or(vec![self.form(depth - 1), self.form(depth - 1)]),
                _ => self.form(depth - 1).not(),
            }
        }
    }

    /// 定義どおりの所属（`irrational` なら、x のすぐ近くの無理数。格子には入らない）
    fn has(f: &Form, x: &Rat, irrational: bool) -> bool {
        match f {
            Form::Segs(v) => v.iter().any(|s| {
                let lo = s.lo.as_ref().is_none_or(|(p, open)| x > p.q.as_ref().unwrap() || !irrational && !open && x == p.q.as_ref().unwrap());
                lo && s.hi.as_ref().is_none_or(|(p, open)| x < p.q.as_ref().unwrap() || !irrational && !open && x == p.q.as_ref().unwrap())
            }),
            Form::Grid(c) => !irrational && c.contains(x),
            Form::Not(f) => !has(f, x, irrational),
            Form::And(v) => v.iter().all(|f| has(f, x, irrational)),
            Form::Or(v) => v.iter().any(|f| has(f, x, irrational)),
        }
    }

    /// 包含・部品・閉包を、たくさんの作った集合で、分数の点の所属と比べる
    #[test]
    fn made_up_sets_agree_with_points() {
        let params = Params::default();
        let points: Vec<Rat> = [1i64, 2, 3, 4, 5, 6, 7, 9, 10, 12, 16, 35].iter().flat_map(|d| (-9 * d..=9 * d).map(move |n| Rat::from(n) / Rat::from(*d))).collect();
        // 切り目の間の、無理数の代わりの点（13 分の 1 は端に出ない）
        let gaps: Vec<Rat> = (-120..120).map(|n| Rat::from(n * 13 + 1) / Rat::from(13 * 13)).collect();
        let mut dice = Dice(20261224);
        let (mut holds, mut fails, mut parts) = (0, 0, 0);
        for turn in 0..1500 {
            let (a, b) = (dice.form(2), if turn % 3 == 0 { dice.form(1) } else { dice.form(2) });
            let b = if turn % 2 == 0 { Form::Or(vec![b, a.clone().and(dice.form(1))]) } else { b };
            let rest = a.clone().minus(b.clone());
            let map = Map::new(&[&rest], &params).unwrap();
            match map.witness(&map.node(&rest).unwrap()) {
                Some(None) => {
                    holds += 1;
                    let bad = points.iter().find(|x| has(&rest, x, false)).or_else(|| gaps.iter().find(|x| has(&rest, x, true)));
                    assert!(bad.is_none(), "{turn}: 含まれると答えたが {bad:?} がある: {a:?} ⊆ {b:?}");
                }
                Some(Some(p)) => {
                    fails += 1;
                    let p = p.unwrap_or_else(|| panic!("{turn}: 反例を作れない: {a:?} ⊆ {b:?}"));
                    let ok = match &p.q {
                        Some(q) => has(&rest, q, false),
                        None => has(&rest, &Rat::try_from(p.v).unwrap(), true),
                    };
                    assert!(ok, "{turn}: 反例 {p:?} は入らない: {a:?} ⊆ {b:?}");
                }
                None => panic!("{turn}: 決まらない: {a:?} ⊆ {b:?}"),
            }
            if let Some(v) = sums::pieces(&a, &params) {
                parts += 1;
                let u = sums::union(&v);
                for x in &points {
                    assert_eq!(has(&a, x, false), has(&u, x, false), "{turn}: {a:?} の部品 {v:?} が {x} で違う");
                }
                for x in &gaps {
                    assert_eq!(has(&a, x, true), has(&u, x, true), "{turn}: {a:?} の部品 {v:?} が無理数で違う");
                }
            }
            // A ⊆ cl A で、もう 1 度取っても変わらない
            let c = a.closure(&params).unwrap();
            assert!(points.iter().all(|x| !has(&a, x, false) || has(&c, x, false)));
            let again = c.closure(&params).unwrap().minus(c);
            let map = Map::new(&[&again], &params).unwrap();
            assert!(matches!(map.witness(&map.node(&again).unwrap()), Some(None)), "{turn}: {a:?}");
        }
        assert!(holds > 300 && fails > 300 && parts > 300, "{holds}・{fails}・{parts}");
    }

    /// 部品の和を、分数の点の足し算と比べる
    #[test]
    fn sums_agree_with_points() {
        let params = Params::default();
        let mut dice = Dice(7);
        let mut known = 0;
        for _ in 0..800 {
            let (a, b) = (dice.form(1), dice.form(1));
            let (Some(p), Some(q)) = (sums::pieces(&a, &params), sums::pieces(&b, &params)) else { continue };
            let Some(s) = sums::sum(&p, &q, &params) else { continue };
            known += 1;
            let s = sums::union(&s);
            let points: Vec<Rat> = [1i64, 2, 3, 5, 12].iter().flat_map(|d| (-14 * d..=14 * d).map(move |n| Rat::from(n) / Rat::from(*d))).collect();
            let of = |f: &Form| points.iter().filter(|x| has(f, x, false)).cloned().collect::<Vec<_>>();
            let (left, right) = (of(&a), of(&b));
            for x in left.iter().step_by(3) {
                for y in right.iter().step_by(3) {
                    assert!(has(&s, &(x + y), false), "{x} + {y}: {a:?} + {b:?} = {s:?}");
                }
            }
            // 和の小さい点は、2 つに分けられる（分け方は、近い点で見つかる）
            for x in [-3i64, -1, 0, 1, 2, 4].map(Rat::from) {
                if has(&s, &x, false) {
                    let far: Vec<Rat> = (-1080..=1080).map(|n| Rat::from(n) / Rat::from(12)).chain((-4320..=4320).map(|n| Rat::from(n) / Rat::from(240)).chain((-3240..=3240).map(|n| Rat::from(n) / Rat::from(162)))).collect();
                    assert!(far.iter().any(|y| has(&a, y, false) && has(&b, &(&x - y), false)), "{x} を分けられない: {a:?} + {b:?} = {s:?}");
                }
            }
        }
        assert!(known > 200, "{known}");
    }

    /// 像の形を、変数に小さい整数を入れた値と比べる: 出てくる値は全部入り、入る小さい数はどれかの組から出てくる
    #[test]
    fn images_agree_with_listed_values() {
        type Value = fn(i64, i64) -> Option<Rat>;
        fn q(n: i64, d: i64) -> Option<Rat> {
            (d != 0).then(|| Rat::from(n) / Rat::from(d))
        }
        fn two(n: i64) -> i64 {
            1 << n
        }
        let rows: Vec<(&str, Value)> = vec![
            ("⦃a/b∣a∈ℤ, b∈ℕ⦄", |a, b| (b >= 1).then(|| q(a, b))?),
            ("⦃a/b∣a∈ℕ, b∈ℤ, b≠0⦄", |a, b| (a >= 1).then(|| q(a, b))?),
            ("⦃a/b∣a,b∈ℕ, a<=2b⦄", |a, b| (a >= 1 && b >= 1 && a <= 2 * b).then(|| q(a, b))?),
            ("⦃-3a/b∣a,b∈ℕ, a<b⦄", |a, b| (a >= 1 && b >= 1 && a < b).then(|| q(-3 * a, b))?),
            ("⦃a/b∣a∈ℤ, b∈ℤ, b<0, 2a>=b⦄", |a, b| (b < 0 && 2 * a >= b).then(|| q(a, b))?),
            ("⦃a/b∣a,b∈ℤ, b≠0, gcd(a,b)=1⦄", |a, b| (b != 0 && num::gcd(&Int::from(a), &Int::from(b)) == Int::ONE).then(|| q(a, b))?),
            ("⦃a/b∣a∈ℤ, b∈ℕ, b>=3, gcd(a,b)=1⦄", |a, b| (b >= 3 && num::gcd(&Int::from(a), &Int::from(b)) == Int::ONE).then(|| q(a, b))?),
            ("⦃a/b∣a∈ℤ, b∈⦃4,6⦄, gcd(a,b)=1⦄", |a, b| ((b == 4 || b == 6) && num::gcd(&Int::from(a), &Int::from(b)) == Int::ONE).then(|| q(a, b))?),
            ("⦃a/2^n∣a∈ℤ, n∈ℕ, n>=2⦄", |a, n| (2..=20).contains(&n).then(|| q(a, two(n)))?),
            ("⦃a/2^n∣a∈ℤ, n∈ℕ, n>=2, gcd(a,2^n)=1⦄", |a, n| ((2..=20).contains(&n) && a % 2 != 0).then(|| q(a, two(n)))?),
            ("⦃a/2^n∣a∈ℕ, n∈ℕ, n<=3⦄", |a, n| ((1..=3).contains(&n) && a >= 1).then(|| q(a, two(n)))?),
            ("⦃a*2^n∣a∈ℤ, n∈ℕ⦄", |a, n| (1..=20).contains(&n).then(|| q(a * two(n), 1))?),
            ("⦃a/(3n+1)∣a∈ℤ, n∈ℤ⦄", |a, n| q(a, 3 * n + 1)),
            ("⦃a/(4n+6)∣a∈ℤ, n∈ℕ⦄", |a, n| (n >= 1).then(|| q(a, 4 * n + 6))?),
            ("⦃a/(6n)∣a∈ℤ, n∈ℕ⦄", |a, n| (n >= 1).then(|| q(a, 6 * n))?),
            ("⦃a/(n^2)∣a∈ℤ, n∈ℕ⦄", |a, n| (n >= 1).then(|| q(a, n * n))?),
            ("⦃a b∣a∈ℤ, b∈ℕ, b>=2, b<=2⦄", |a, b| (b == 2).then(|| q(a * b, 1))?),
            ("⦃a b∣a,b∈ℕ⦄", |a, b| (a >= 1 && b >= 1).then(|| q(a * b, 1))?),
            ("⦃3a+5b∣a,b∈ℕ⦄", |a, b| (a >= 1 && b >= 1).then(|| q(3 * a + 5 * b, 1))?),
            ("⦃4a-6b∣a,b∈ℕ⦄", |a, b| (a >= 1 && b >= 1).then(|| q(4 * a - 6 * b, 1))?),
            ("⦃-4a-6b+1∣a,b∈ℕ⦄", |a, b| (a >= 1 && b >= 1).then(|| q(-4 * a - 6 * b + 1, 1))?),
            ("⦃a/4+b/6∣a∈ℤ, b∈ℕ⦄", |a, b| (b >= 1).then(|| q(3 * a + 2 * b, 12))?),
        ];
        let params = Params::default();
        for (text, value) in rows {
            let set = crate::parser::parse_set(text, &[]).unwrap_or_else(|e| panic!("{text}: {e}"));
            let f = read::form(&set, &params).unwrap_or_else(|| panic!("{text}: 形に直せない"));
            let mut made = std::collections::BTreeSet::new();
            for a in -200..=200 {
                for b in -90..=90 {
                    made.extend(value(a, b));
                }
            }
            for x in &made {
                assert!(has(&f, x, false), "{text}: {x} が入らない: {f:?}");
            }
            for d in 1..=8i64 {
                for n in -3 * d..=3 * d {
                    let x = Rat::from(n) / Rat::from(d);
                    assert_eq!(has(&f, &x, false), made.contains(&x), "{text}: {x}: {f:?}");
                }
            }
            assert!(!has(&f, &(Rat::from(1) / Rat::from(7)), true), "{text}");
        }
    }
}
