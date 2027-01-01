//! $\mathbb C^n$ の部分集合を、代数で計算できる部分の和にして読む。
//!
//! | 書き方 | 部分 |
//! |---|---|
//! | $\{(z,w)\in\mathbb C^2\mid F=0\}$（∨ で並べてもよい） | 既約な因子ごとの $f_i=0$ |
//! | $\{(z,w)\in\mathbb C^2\mid F=0,\ G=0\}$ | 1 次式の連立・文字 2 つの連立（共通の因子と、有限個の点） |
//! | $\{(t^2,t^3)\mid t\in\mathbb C\}$・$\{(t,\frac1t)\mid t\in\mathbb C\setminus\{0\}\}$ | 分数式の曲線 |
//! | $\{(1,0)+s(i,1)\mid s\in\mathbb C\}$・$\{(s,s+t,t)\mid s,t\in\mathbb C\}$ | 1 次式の像 |
//! | $\{(0,0),(1,i)\}$ | 点 |
//! | $A\cup B$・名前 | 部分の和 |
//!
//! 係数は平方根の数の複素数で、丸めた小数は使わない。読めない集合は None（ほかの道が答える）

use fieldnum::trees::CollectTree as _;
use super::factor::{factors, from_exact};
use super::field::{quotient, shared, sum, trimmed, Echelon, Field, Line, Poly, Sparse};
use crate::eval::Params;
use crate::exact::algebraic::QRad;
use crate::exact::mpoly::MPoly;
use crate::exact::num::{rat_of_literal, Rat};
use crate::functions::Func;
use crate::logic::conjuncts;
use crate::parser::{BinOp, Constant, Expr, Formula, Rel, SetE};
use crate::views::singular::numbers::{self, Cx};

pub(crate) type Pc = Poly<Cx>;

/// 分数式
#[derive(Debug, Clone)]
pub(crate) struct Frac {
    pub top: Pc,
    pub under: Pc,
}

impl Frac {
    fn of(p: Pc) -> Frac {
        let n = p.n;
        Frac { top: p, under: Poly::constant(n, Cx::one()) }
    }

    pub fn add(&self, o: &Frac) -> Frac {
        if self.under == o.under {
            return Frac { top: self.top.add(&o.top), under: self.under.clone() };
        }
        Frac { top: self.top.mul(&o.under).add(&o.top.mul(&self.under)), under: self.under.mul(&o.under) }
    }

    pub fn mul(&self, o: &Frac) -> Frac {
        Frac { top: self.top.mul(&o.top), under: self.under.mul(&o.under) }
    }

    pub fn neg(&self) -> Frac {
        Frac { top: self.top.neg(), under: self.under.clone() }
    }

    pub fn inverse(&self) -> Option<Frac> {
        (!self.top.is_zero()).then(|| Frac { top: self.under.clone(), under: self.top.clone() })
    }

    /// 分母が定数なら、多項式
    pub fn poly(&self) -> Option<Pc> {
        Some(self.top.scale(&self.under.as_constant()?.inverse()?))
    }
}

/// 多項式の次数の目安（$z^{1000}$ を展開しない）
const DEGREE: u32 = 60;

pub(super) fn zero() -> Cx {
    Cx::rational(Rat::ZERO)
}

/// 文字 `names` の分数式。ほかの文字は、スライダーの値（書いてある小数の分数）だけ
pub(crate) fn fraction(e: &Expr, names: &[String], params: &Params) -> Option<Frac> {
    let n = names.len();
    let sub = |e: &Expr| fraction(e, names, params);
    let number = |c: Cx| Some(Frac::of(Poly::constant(n, c)));
    match e {
        Expr::Num(v) => number(Cx::rational(rat_of_literal(*v)?)),
        Expr::Const(Constant::I) => number(Cx { re: QRad::rational(Rat::ZERO), im: QRad::rational(Rat::ONE) }),
        Expr::Var(v) => match names.iter().position(|x| x == v) {
            Some(k) => Some(Frac::of(Poly::var(n, k))),
            None => {
                let c = params.get(v)?;
                number(Cx { re: QRad::rational(rat_of_literal(c.re)?), im: QRad::rational(rat_of_literal(c.im)?) })
            }
        },
        Expr::Neg(a) => Some(sub(a)?.neg()),
        Expr::Bin(BinOp::Add, a, b) => Some(sub(a)?.add(&sub(b)?)),
        Expr::Bin(BinOp::Sub, a, b) => Some(sub(a)?.add(&sub(b)?.neg())),
        Expr::Bin(BinOp::Mul, a, b) => {
            let out = sub(a)?.mul(&sub(b)?);
            (out.top.degree() <= DEGREE && out.under.degree() <= DEGREE).then_some(out)
        }
        Expr::Bin(BinOp::Div, a, b) => Some(sub(a)?.mul(&sub(b)?.inverse()?)),
        Expr::Bin(BinOp::Pow, a, k) => {
            let k = sub(k)?.poly()?.as_constant()?.as_rational()?;
            let k: i64 = k.denominator().is_one().then(|| i64::try_from(k.numerator().clone()).ok()).flatten()?;
            let a = sub(a)?;
            let a = if k < 0 { a.inverse()? } else { a };
            let k = u32::try_from(k.unsigned_abs()).ok().filter(|k| k * a.top.degree().max(a.under.degree()).max(1) <= DEGREE)?;
            Some(Frac { top: a.top.pow(k), under: a.under.pow(k) })
        }
        Expr::Call(Func::Sqrt, v) if v.len() == 1 => {
            let q = sub(&v[0])?.poly()?.as_constant()?.as_rational()?;
            let root = QRad::sqrt_rational(&if q < Rat::ZERO { -q.clone() } else { q.clone() })?;
            let zero = QRad::rational(Rat::ZERO);
            number(if q < Rat::ZERO { Cx { re: zero, im: root } } else { Cx { re: root, im: zero } })
        }
        _ => None,
    }
}

/// 点の式 $(t,t^2)$・$s(1,i)+(0,1)$ の成分
fn vector(e: &Expr, names: &[String], params: &Params) -> Option<Vec<Frac>> {
    let sub = |e: &Expr| vector(e, names, params);
    let scaled = |c: &Expr, v: &Expr| {
        let c = fraction(c, names, params)?;
        Some(sub(v)?.iter().map(|x| x.mul(&c)).collect())
    };
    match e {
        Expr::Tuple(v) => v.iter().map(|x| fraction(x, names, params)).collect(),
        // t(−i, 1) は、t の呼び出しと読まれていることがある
        Expr::Apply { name, primes: 0, args } if names.contains(name) && args.len() > 1 => scaled(&Expr::Var(name.clone()), &Expr::Tuple(args.clone())),
        Expr::Neg(a) => Some(sub(a)?.iter().map(Frac::neg).collect()),
        Expr::Bin(BinOp::Add, a, b) => zipped(sub(a)?, sub(b)?),
        Expr::Bin(BinOp::Sub, a, b) => zipped(sub(a)?, sub(b)?.iter().map(Frac::neg).collect()),
        Expr::Bin(BinOp::Mul, a, b) => scaled(a, b).or_else(|| scaled(b, a)),
        Expr::Bin(BinOp::Div, a, b) => {
            let c = fraction(b, names, params)?.inverse()?;
            Some(sub(a)?.iter().map(|x| x.mul(&c)).collect())
        }
        _ => None,
    }
}

fn zipped(a: Vec<Frac>, b: Vec<Frac>) -> Option<Vec<Frac>> {
    (a.len() == b.len()).then(|| a.iter().zip(&b).map(|(x, y)| x.add(y)).collect())
}

/// 集合の部分 1 つ
#[derive(Debug, Clone)]
pub(crate) enum Piece {
    /// $f=0$（$\mathbb C$ の上で既約。因子が平方根の数で書けないときは、$\mathbb Q$ の上でだけ既約）
    Zero { f: Pc },
    /// 分数式の曲線（文字 1 つ）。`out` は、動かない $t$ の値。`real` なら $t$ は実数だけ
    Curve { at: Vec<(Line<Cx>, Line<Cx>)>, out: Vec<Cx>, real: bool },
    /// $p+\operatorname{span}(v_1,\dots)$（$v_k$ は 1 次独立）
    Flat { from: Vec<Cx>, along: Vec<Vec<Cx>> },
    /// 実数の文字で動く $p+\operatorname{span}_{\mathbb R}(v_1,\dots)$（[`real_form`] で、$\mathbb R^{2n}$ の中で比べる）
    Real { from: Vec<Cx>, along: Vec<Vec<Cx>> },
}

/// 点の文字・範囲の条件・残りの条件
struct Ranges {
    names: Vec<String>,
    real: Vec<String>,
    out: Vec<(String, Expr)>,
}

/// 条件が、文字の範囲（$t\in\mathbb C$・$s,t\in\mathbb C$・$t\ne0$・$t\in\mathbb C\setminus\{0\}$）だけなら
fn ranges(cond: &Formula) -> Option<Ranges> {
    let mut r = Ranges { names: Vec::new(), real: Vec::new(), out: Vec::new() };
    for c in conjuncts(cond) {
        match c {
            Formula::In(p, s) => {
                let own: Vec<String> = match p {
                    Expr::Var(v) => vec![v.clone()],
                    Expr::Tuple(v) => v.iter().map(|e| if let Expr::Var(v) = e { Some(v.clone()) } else { None }).collect::<Option<_>>()?,
                    _ => return None,
                };
                let (home, less) = match s {
                    SetE::Diff(a, b) if own.len() == 1 => match &**b {
                        SetE::Finite(v) => (&**a, v.clone()),
                        _ => return None,
                    },
                    s => (s, Vec::new()),
                };
                match home {
                    SetE::Numbers('ℂ') if own.len() == 1 => {}
                    SetE::Numbers('ℝ') if own.len() == 1 => r.real.push(own[0].clone()),
                    SetE::Product(v) if v.len() == own.len() && v.iter().all(|s| matches!(s, SetE::Numbers('ℂ'))) => {}
                    _ => return None,
                }
                r.out.extend(less.into_iter().map(|e| (own[0].clone(), e)));
                r.names.extend(own);
            }
            Formula::Ne(Expr::Var(v), e) | Formula::Ne(e, Expr::Var(v)) => r.out.push((v.clone(), e.clone())),
            Formula::True => {}
            _ => return None,
        }
    }
    (!r.names.is_empty() && r.out.iter().all(|o| r.names.contains(&o.0))).then_some(r)
}

/// 集合を部分に分ける。`n` は成分の数（決まっていれば確かめる）
pub(crate) fn pieces(s: &SetE, n: &mut Option<usize>, params: &Params, depth: usize) -> Option<Vec<Piece>> {
    if depth > 16 {
        return None;
    }
    let mut size = |m: usize| match n {
        Some(k) => *k == m,
        None => { *n = Some(m); m >= 1 }
    };
    match s {
        SetE::Empty => Some(Vec::new()),
        SetE::Named(v) => pieces(&crate::expand::set_def_written(v)?, n, params, depth + 1),
        SetE::Union(a, b) => {
            let mut out = pieces(a, n, params, depth + 1)?;
            out.extend(pieces(b, n, params, depth + 1)?);
            Some(out)
        }
        // ℂⁿ の全体
        SetE::Product(v) if v.iter().all(|s| matches!(s, SetE::Numbers('ℂ'))) => {
            let n = v.len();
            size(n).then(|| vec![Piece::Flat { from: vec![Cx::zero(); n], along: (0..n).map(|k| (0..n).map(|j| if j == k { Cx::one() } else { Cx::zero() }).collect()).collect() }])
        }
        SetE::Inter(a, b) => {
            let (a, b) = (pieces(a, n, params, depth + 1)?, pieces(b, n, params, depth + 1)?);
            let mut out = Vec::new();
            for x in &a {
                for y in &b {
                    out.extend(met(x, y)?);
                }
            }
            Some(out)
        }
        SetE::Finite(v) => v.iter().map(|e| {
            let p = opened(e, params)?;
            let p: Vec<Cx> = vector(&p, &[], params)?.iter().map(|f| f.poly()?.as_constant()).collect::<Option<_>>()?;
            size(p.len()).then_some(Piece::Flat { from: p, along: Vec::new() })
        }).collect(),
        SetE::Builder { point, cond } => {
            // {(z, w) ∈ ℂ² ∣ 等式}
            if let Expr::Tuple(v) = point {
                let names: Option<Vec<String>> = v.iter().map(|e| if let Expr::Var(v) = e { Some(v.clone()) } else { None }).collect();
                if let Some(names) = names.filter(|v| (2..=6).contains(&v.len())) {
                    if let Some(eqs) = equations(cond, &names, params) {
                        if !size(names.len()) {
                            return None;
                        }
                        let mut out = Vec::new();
                        for sys in eqs {
                            out.extend(solved(&sys, names.len())?);
                        }
                        return Some(out);
                    }
                }
            }
            let r = ranges(cond)?;
            let at = vector(&opened(point, params)?, &r.names, params)?;
            size(at.len()).then_some(())?;
            Some(vec![image(at, &r, params)?])
        }
        _ => None,
    }
}

/// 2 つの部分の共通部分（どちらも等式で決まり、欠けた点が無いとき）
fn met(x: &Piece, y: &Piece) -> Option<Vec<Piece>> {
    for (p, q) in [(x, y), (y, x)] {
        if let Piece::Flat { from, along } = p {
            if along.is_empty() {
                return Some(if q.has(from)? { vec![p.clone()] } else { Vec::new() });
            }
        }
    }
    if !x.missing()?.is_empty() || !y.missing()?.is_empty() {
        return None;
    }
    let sys: Vec<Pc> = x.equations()?.into_iter().chain(y.equations()?).filter(|p| !p.is_zero()).collect();
    if sys.is_empty() { Some(vec![x.clone()]) } else { solved(&sys, x.size()) }
}

/// 式の中の関数・値を開く
fn opened(e: &Expr, params: &Params) -> Option<Expr> {
    // 点の式は、成分ごとに
    match e {
        Expr::Tuple(v) => Some(Expr::Tuple(v.iter().map(|e| opened(e, params)).collect::<Option<_>>()?)),
        Expr::Bin(op, a, b) if has_tuple(e) => Some(Expr::Bin(*op, Box::new(opened(a, params)?), Box::new(opened(b, params)?))),
        Expr::Neg(a) if has_tuple(e) => Some(Expr::Neg(Box::new(opened(a, params)?))),
        Expr::Apply { args, .. } if args.len() > 1 && has_tuple(&Expr::Tuple(args.clone())) => Some(e.clone()),
        Expr::Apply { name, .. } if !crate::expand::is_defined(name) => Some(e.clone()),
        e => crate::expand::expand(e, params).ok().or_else(|| Some(e.clone())),
    }
}

fn has_tuple(e: &Expr) -> bool {
    match e {
        Expr::Tuple(_) => true,
        Expr::Apply { name, args, .. } => args.len() > 1 && !crate::expand::is_defined(name),
        Expr::Neg(a) => has_tuple(a),
        Expr::Bin(_, a, b) => has_tuple(a) || has_tuple(b),
        _ => false,
    }
}

/// $(z,w)\in\mathbb C^n$ と、等式だけの条件（∨ ごとの連立）
fn equations(cond: &Formula, names: &[String], params: &Params) -> Option<Vec<Vec<Pc>>> {
    let mut home = false;
    let mut each_home: Vec<String> = Vec::new();
    let mut out: Vec<Vec<Pc>> = vec![Vec::new()];
    for c in conjuncts(cond) {
        match c {
            // z ∈ ℂ, w ∈ ℂ と 1 つずつ
            Formula::In(Expr::Var(v), SetE::Numbers('ℂ')) if names.contains(v) => {
                each_home.push(v.clone());
                home = names.iter().all(|n| each_home.contains(n));
            }
            Formula::In(Expr::Tuple(v), SetE::Product(s)) if v.len() == names.len() && s.len() == v.len() && s.iter().all(|s| matches!(s, SetE::Numbers('ℂ'))) && v.iter().zip(names).all(|(e, n)| matches!(e, Expr::Var(v) if v == n)) => home = true,
            Formula::True => {}
            c => {
                let each = branches(c, names, params, 0)?;
                out = out.iter().flat_map(|a| each.iter().map(move |b| a.iter().chain(b).cloned().collect())).collect();
                if out.len() > 64 {
                    return None;
                }
            }
        }
    }
    (home && out.iter().all(|s| !s.is_empty())).then_some(out)
}

fn branches(f: &Formula, names: &[String], params: &Params, depth: usize) -> Option<Vec<Vec<Pc>>> {
    match f {
        _ if depth > 16 => None,
        Formula::Or(v) => Some(v.iter().map(|g| branches(g, names, params, depth + 1)).collect::<Option<Vec<_>>>()?.concat()),
        Formula::And(v) => {
            let mut out: Vec<Vec<Pc>> = vec![Vec::new()];
            for g in v {
                let each = branches(g, names, params, depth + 1)?;
                out = out.iter().flat_map(|a| each.iter().map(move |b| a.iter().chain(b).cloned().collect())).collect();
            }
            Some(out)
        }
        Formula::Chain(c) if c.rels.iter().all(|r| *r == Rel::Eq) => {
            let v: Vec<Frac> = c.exprs.iter().map(|e| fraction(&crate::expand::expand(e, params).ok()?, names, params)).collect::<Option<_>>()?;
            // 分母に文字があれば、分母が 0 の点を除くことになるので読まない
            let v: Vec<Pc> = v.iter().map(Frac::poly).collect::<Option<_>>()?;
            Some(vec![v.windows(2).map(|w| w[0].sub(&w[1])).filter(|p| !p.is_zero()).collect()])
        }
        _ => None,
    }
}

/// 係数が有理数なら、その式
pub(crate) fn rational(p: &Pc) -> Option<MPoly> {
    let p = p.monic();
    Some(MPoly { n: p.n, t: p.t.iter().map(|(e, c)| Some((e.clone(), c.as_rational()?))).collect::<Option<_>>()? })
}

/// 連立の解の集合の部分
fn solved(sys: &[Pc], n: usize) -> Option<Vec<Piece>> {
    if sys.iter().any(|p| p.as_constant().is_some()) {
        return Some(Vec::new());
    }
    // 1 次式だけなら、消去で
    if sys.iter().all(|p| p.degree() <= 1) {
        return Some(flat_of(sys, n).into_iter().collect());
    }
    match sys {
        [f] => components(f),
        _ if n == 2 => {
            let sys: Vec<MPoly> = sys.iter().map(rational).collect::<Option<_>>()?;
            let g = sys.iter().skip(1).try_fold(sys[0].clone(), |g, p| numbers::common(&g, p))?;
            let mut out = if g.as_constant().is_some() { Vec::new() } else { components(&from_exact(&g).map(&Cx::of))? };
            let rest: Vec<MPoly> = sys.iter().map(|p| numbers::divided(p, &g)).collect::<Option<_>>()?;
            if rest.iter().all(|p| p.as_constant().is_none()) {
                out.extend(numbers::finite_points(&rest, n)?.into_iter().map(|p| Piece::Flat { from: p, along: Vec::new() }));
            }
            Some(out)
        }
        _ => None,
    }
}

/// $f=0$ の、既約な部分
fn components(f: &Pc) -> Option<Vec<Piece>> {
    let mut out = Vec::new();
    match rational(f) {
        Some(q) => {
            for r in factors(&q)? {
                let exact: Option<Vec<Pc>> = r.parts.iter().map(|p| p.exact.clone()).collect();
                match exact.filter(|v| v.len() == r.over_c) {
                    Some(v) => out.extend(v.into_iter().map(|f| Piece::Zero { f })),
                    None => out.push(Piece::Zero { f: from_exact(&r.poly).map(&Cx::of) }),
                }
            }
        }
        // 有理数でない係数の式は、既約と示せたときだけ
        None if f.degree() == 1 || super::factor::count(f) == Some(1) => out.push(Piece::Zero { f: f.monic() }),
        None => return None,
    }
    // 1 次式は、平らな集合に
    Some(out.into_iter().map(|p| match p {
        Piece::Zero { f } if f.degree() == 1 => flat_of(std::slice::from_ref(&f), f.n).unwrap_or(Piece::Zero { f }),
        p => p,
    }).collect())
}

/// 1 次方程式の連立の解（無ければ None）
pub(super) fn flat_of(sys: &[Pc], n: usize) -> Option<Piece> {
    let mut all: Echelon<Cx> = Echelon::new();
    for p in sys {
        // 列 n は、定数の項の符号を替えたもの
        all.push(p.t.iter().map(|(e, c)| match e.iter().position(|k| *k > 0) { Some(k) => (k, c.clone()), None => (n, c.neg()) }).collect_tree());
    }
    if all.row(n).is_some() {
        return None;
    }
    let from = (0..n).map(|k| all.row(k).and_then(|r| r.get(&n).cloned()).unwrap_or_else(Cx::zero)).collect();
    let mut plain: Echelon<Cx> = Echelon::new();
    for h in all.heads() {
        if let Some(r) = all.row(h) {
            plain.push(r.iter().filter(|(k, _)| **k < n).map(|(k, c)| (*k, c.clone())).collect_tree());
        }
    }
    Some(Piece::Flat { from, along: plain.kernel(n) })
}

fn row_of(v: &[Cx]) -> Sparse<Cx> {
    v.iter().enumerate().filter(|(_, c)| !c.is_zero()).map(|(k, c)| (k, c.clone())).collect_tree()
}

/// 張る集合
pub(super) fn spanned(vs: Vec<Vec<Cx>>) -> Option<Piece> {
    let n = vs.first()?.len();
    let mut all: Echelon<Cx> = Echelon::new();
    let mut along = Vec::new();
    for v in vs {
        if v.len() != n {
            return None;
        }
        if all.push(row_of(&v)) {
            along.push(v);
        }
    }
    Some(Piece::Flat { from: vec![Cx::zero(); n], along })
}

/// 平らな集合を、$\mathbb R^{2n}$（実部と虚部の並び）の中の平らな集合に。ほかの部分は None
pub(super) fn real_form(p: &Piece) -> Option<Piece> {
    let open = |v: &[Cx]| -> Vec<Cx> { v.iter().flat_map(|c| [&c.re, &c.im].map(|q| Cx { re: q.clone(), im: QRad::rational(Rat::ZERO) })).collect() };
    let i = Cx { re: QRad::rational(Rat::ZERO), im: QRad::rational(Rat::ONE) };
    let (from, ways): (&Vec<Cx>, Vec<Vec<Cx>>) = match p {
        Piece::Flat { from, along } => (from, along.iter().flat_map(|v| [open(v), open(&v.iter().map(|c| c.mul(&i)).collect::<Vec<_>>())]).collect()),
        Piece::Real { from, along } => (from, along.iter().map(|v| open(v)).collect()),
        _ => return None,
    };
    let mut all: Echelon<Cx> = Echelon::new();
    let along = ways.into_iter().filter(|v| all.push(row_of(v))).collect();
    Some(Piece::Flat { from: open(from), along })
}

/// 点の式の像
fn image(at: Vec<Frac>, r: &Ranges, params: &Params) -> Option<Piece> {
    let m = r.names.len();
    let polys: Option<Vec<Pc>> = at.iter().map(Frac::poly).collect();
    // 1 次式の像
    let whole = r.real.len() == m;
    if let Some(v) = polys.filter(|v| v.iter().all(|p| p.degree() <= 1) && (whole || r.real.is_empty()) && r.out.is_empty()) {
        let from = v.iter().map(|p| p.t.get(&vec![0; m]).cloned().unwrap_or_else(Cx::zero)).collect();
        let mut all: Echelon<Cx> = Echelon::new();
        let mut along = Vec::new();
        for k in 0..m {
            let e: Vec<u32> = (0..m).map(|j| u32::from(j == k)).collect();
            let d: Vec<Cx> = v.iter().map(|p| p.t.get(&e).cloned().unwrap_or_else(Cx::zero)).collect();
            if whole || all.push(row_of(&d)) {
                along.push(d);
            }
        }
        return Some(if whole { Piece::Real { from, along } } else { Piece::Flat { from, along } });
    }
    if m != 1 {
        return None;
    }
    let line = |p: &Pc| {
        let mut out = vec![Cx::zero(); p.degree() as usize + 1];
        p.t.iter().for_each(|(e, c)| out[e[0] as usize] = c.clone());
        trimmed(out)
    };
    let mut out: Vec<Cx> = r.out.iter().map(|(_, e)| fraction(&crate::expand::expand(e, params).ok()?, &[], params)?.poly()?.as_constant()).collect::<Option<_>>()?;
    let mut lines: Vec<(Line<Cx>, Line<Cx>)> = Vec::new();
    for f in &at {
        let (a, b) = (line(&f.top), line(&f.under));
        let g = if a.is_empty() { shared(&b, &b)? } else { shared(&a, &b)? };
        // 約分で消える分母の零点も、書いた式には値が無い
        out.extend(numbers::all_roots(&g)?);
        lines.push((quotient(&a, &g)?.0, quotient(&b, &g)?.0));
    }
    let at = lines;
    if at.iter().all(|(a, b)| a.len() <= 1 && b.len() <= 1) {
        // t に依らない点
        return Some(Piece::Flat { from: at.iter().map(|(a, b)| Some(a.first().cloned().unwrap_or_else(Cx::zero).mul(&b.first()?.inverse()?))).collect::<Option<_>>()?, along: Vec::new() });
    }
    Some(Piece::Curve { at, out, real: !r.real.is_empty() })
}

impl Piece {
    pub fn size(&self) -> usize {
        match self {
            Piece::Zero { f } => f.n,
            Piece::Curve { at, .. } => at.len(),
            Piece::Flat { from, .. } | Piece::Real { from, .. } => from.len(),
        }
    }

    /// 閉包を決める等式（書けなければ None）
    pub fn equations(&self) -> Option<Vec<Pc>> {
        match self {
            Piece::Zero { f } => Some(vec![f.clone()]),
            Piece::Flat { from, along } => {
                let n = from.len();
                let mut all: Echelon<Cx> = Echelon::new();
                along.iter().for_each(|v| { all.push(row_of(v)); });
                Some(all.kernel(n).into_iter().map(|a| {
                    let mut p = Poly::zero(n);
                    let mut c = Cx::zero();
                    for (k, x) in a.iter().enumerate() {
                        let mut e = vec![0; n];
                        e[k] = 1;
                        p.put(e, x.clone());
                        c = c.sub(&x.mul(&from[k]));
                    }
                    p.put(vec![0; n], c);
                    p
                }).collect())
            }
            Piece::Curve { at, .. } => implicit(at).map(|f| vec![f]),
            Piece::Real { .. } => None,
        }
    }

    /// 部分の上の点の式（$f=0$ の形なら None）
    fn spread(&self) -> Option<(Vec<Frac>, usize)> {
        match self {
            Piece::Zero { .. } => None,
            // 実数の文字の恒等式は、複素数の文字の恒等式
            Piece::Real { from, along } => Piece::Flat { from: from.clone(), along: along.clone() }.spread(),
            Piece::Curve { at, .. } => {
                let wide = |c: &Line<Cx>| {
                    let mut p = Poly::zero(1);
                    c.iter().enumerate().for_each(|(k, v)| p.put(vec![k as u32], v.clone()));
                    p
                };
                Some((at.iter().map(|(a, b)| Frac { top: wide(a), under: wide(b) }).collect(), 1))
            }
            Piece::Flat { from, along } => {
                let m = along.len();
                Some(((0..from.len()).map(|k| Frac::of(along.iter().enumerate().fold(Poly::constant(m, from[k].clone()), |p, (j, v)| p.add(&Poly::var(m, j).scale(&v[k]))))).collect(), m))
            }
        }
    }

    /// 等式 g = 0 が、部分の上のどこでも成り立つか
    pub fn satisfies(&self, g: &Pc) -> bool {
        if g.is_zero() {
            return true;
        }
        match (self, self.spread()) {
            (Piece::Zero { f }, _) => g.over(f).is_some(),
            (_, Some((at, m))) => put(g, &at, m).is_zero(),
            _ => false,
        }
    }

    /// 点が入るか
    pub fn has(&self, p: &[Cx]) -> Option<bool> {
        match self {
            Piece::Zero { f } => Some(f.at(p).is_zero()),
            Piece::Real { .. } => {
                let p: Vec<Cx> = p.iter().flat_map(|c| [&c.re, &c.im].map(|q| Cx { re: q.clone(), im: QRad::rational(Rat::ZERO) })).collect();
                real_form(self)?.has(&p)
            }
            Piece::Flat { .. } => Some(self.equations()?.iter().all(|e| e.at(p).is_zero())),
            Piece::Curve { at, out, real } => {
                // 成分ごとの a(t) − p b(t) = 0 の共通の根
                let mut g: Line<Cx> = Vec::new();
                for ((a, b), x) in at.iter().zip(p) {
                    let h = sum(a, &super::field::multiple(b, &x.neg()));
                    if h.is_empty() {
                        continue;
                    }
                    g = if g.is_empty() { shared(&h, &h)? } else { shared(&g, &h)? };
                }
                if g.len() < 2 {
                    return Some(false);
                }
                let ok = |t: &Cx| !out.contains(t) && (!real || t.is_real()) && at.iter().all(|(_, b)| !value(b, t).is_zero());
                match numbers::all_roots(&g) {
                    Some(v) => Some(v.iter().any(ok)),
                    // 根が書けなくても、除く値が無ければ、どれかの根で通る（既約分数なので、共通の根は分母の零点ではない）
                    None if out.is_empty() && !real => Some(true),
                    None => None,
                }
            }
        }
    }

    /// 閉包の点で、部分に入らないものの全部（曲線だけ）。求められなければ None
    pub fn missing(&self) -> Option<Vec<Vec<Cx>>> {
        if matches!(self, Piece::Real { .. }) {
            return None;
        }
        let Piece::Curve { at, out, real: false } = self else { return if matches!(self, Piece::Curve { .. }) { None } else { Some(Vec::new()) } };
        let mut ends: Vec<Vec<Cx>> = Vec::new();
        for t in out {
            let p: Option<Vec<Cx>> = at.iter().map(|(a, b)| Some(value(a, t).mul(&value(b, t).inverse()?))).collect();
            ends.extend(p);
        }
        // t → ∞
        if at.iter().all(|(a, b)| a.len() <= b.len()) {
            ends.push(at.iter().map(|(a, b)| if a.len() < b.len() { Some(Cx::zero()) } else { Some(a.last()?.mul(&b.last()?.inverse()?)) }).collect::<Option<_>>()?);
        }
        let mut left: Vec<Vec<Cx>> = Vec::new();
        for p in ends {
            if !self.has(&p)? && !left.contains(&p) {
                left.push(p);
            }
        }
        Some(left)
    }

    /// 部分の上の点を、いくつか
    pub fn samples(&self) -> Vec<Vec<Cx>> {
        let int = |k: i64| Cx::rational(Rat::from(k));
        let i = |k: i64| Cx { re: QRad::rational(Rat::ZERO), im: QRad::rational(Rat::from(k)) };
        let tries = [int(1), int(0), int(-1), int(2), i(1), int(-2), int(3), i(2), int(5)];
        let mut out: Vec<Vec<Cx>> = Vec::new();
        match self {
            Piece::Curve { at, out: less, real } => {
                for t in tries.iter().filter(|t| !less.contains(t) && (!real || t.is_real())) {
                    out.extend(at.iter().map(|(a, b)| Some(value(a, t).mul(&value(b, t).inverse()?))).collect::<Option<Vec<_>>>());
                }
            }
            Piece::Flat { from, along } | Piece::Real { from, along } => {
                let whole = matches!(self, Piece::Real { .. });
                let tries: Vec<Cx> = tries.iter().filter(|t| !whole || t.is_real()).cloned().collect();
                for k in 0..if along.is_empty() { 1 } else { 12usize } {
                    out.push(along.iter().enumerate().fold(from.clone(), |p, (j, v)| {
                        let c = &tries[(k * (j + 1) + j * 2) % tries.len()];
                        p.iter().zip(v).map(|(x, y)| x.add(&y.mul(c))).collect()
                    }));
                }
            }
            Piece::Zero { f } => {
                // 文字 1 つを残して、ほかに簡単な値を入れる
                for last in (0..f.n).rev() {
                    for k in 0..tries.len() {
                        let fixed: Vec<Cx> = (0..f.n).map(|j| tries[(k + j * (k / 3)) % tries.len()].clone()).collect();
                        let mut c: Line<Cx> = Vec::new();
                        for (e, v) in &f.t {
                            let v = (0..f.n).filter(|j| *j != last).fold(v.clone(), |v, j| (0..e[j]).fold(v, |v, _| v.mul(&fixed[j])));
                            let mut one = vec![Cx::zero(); e[last] as usize];
                            one.push(v);
                            c = sum(&c, &one);
                        }
                        for r in numbers::all_roots(&c).unwrap_or_default() {
                            let mut p = fixed.clone();
                            p[last] = r;
                            out.push(p);
                        }
                    }
                }
            }
        }
        // 読みやすい点から
        out.sort_by_key(|p| p.iter().map(|c| numbers::number(c).chars().count()).sum::<usize>());
        out.dedup();
        out
    }
}

/// 数の文。虚部の符号を外に出す（1/2 − (√3/2)i）
pub(crate) fn number(c: &Cx) -> String {
    if c.is_real() || c.re.is_zero() || c.im.sign() > 0 {
        return numbers::number(c);
    }
    let zero = || QRad::rational(Rat::ZERO);
    format!("{} − {}", numbers::number(&Cx { re: c.re.clone(), im: zero() }), numbers::number(&Cx { re: zero(), im: c.im.neg() }))
}

/// 多項式の文。虚数の係数の符号も外に出す（z − iw）
pub(crate) fn text(p: &Pc, names: &[String]) -> String {
    let mut terms: Vec<(&Vec<u32>, &Cx)> = p.t.iter().collect();
    terms.sort_by_key(|(e, _)| std::cmp::Reverse((e.iter().sum::<u32>(), (*e).clone())));
    let mut out = String::new();
    for (e, c) in terms {
        let negative = if c.is_real() { c.re.sign() < 0 } else { c.re.is_zero() && c.im.sign() < 0 };
        let size = if negative { c.neg() } else { c.clone() };
        let letters: String = e.iter().zip(names).filter(|(k, _)| **k > 0).map(|(k, n)| if *k == 1 { n.clone() } else { format!("{n}{}", crate::rings::ring::raised(*k as usize)) }).collect();
        let number = number(&size);
        let number = if letters.is_empty() { number } else if size == Cx::one() { String::new() } else if number.contains(['/', '+', '−', ' ', '≈']) { format!("({number})") } else { number };
        out.push_str(match (out.is_empty(), negative) { (true, true) => "−", (true, false) => "", (false, true) => " − ", (false, false) => " + " });
        out.push_str(&number);
        out.push_str(&letters);
    }
    if out.is_empty() { "0".into() } else { out }
}

/// 初めの文字の一番高い次数の係数を 1 に
pub(crate) fn leading(p: &Pc) -> Pc {
    let mut keys: Vec<&Vec<u32>> = p.t.keys().collect();
    keys.sort_by_key(|e| std::cmp::Reverse((e.iter().sum::<u32>(), (*e).clone())));
    keys.first().and_then(|e| p.t[*e].inverse()).map_or_else(|| p.clone(), |c| p.scale(&c))
}

fn value(c: &[Cx], t: &Cx) -> Cx {
    c.iter().rev().fold(Cx::zero(), |s, c| s.mul(t).add(c))
}

/// g に分数式を入れた分子
fn put(g: &Pc, at: &[Frac], m: usize) -> Pc {
    let mut out = Frac::of(Poly::zero(m));
    let most: Vec<u32> = (0..g.n).map(|k| g.t.keys().map(|e| e[k]).max().unwrap_or(0)).collect();
    for (e, c) in &g.t {
        // 分母を払った形: Π a_k^{e_k} b_k^{m_k − e_k}
        let mut now = Poly::constant(m, c.clone());
        for (k, f) in at.iter().enumerate() {
            now = now.mul(&f.top.pow(e[k])).mul(&f.under.pow(most[k] - e[k]));
        }
        out.top = out.top.add(&now);
    }
    out.top
}

/// 平面の分数式の曲線の等式（既約。次数の小さいほうから、係数の連立を解いて探す）
fn implicit(at: &[(Line<Cx>, Line<Cx>)]) -> Option<Pc> {
    let [(a, b), (c, d)] = at else { return None };
    let most = a.len().max(b.len()).max(c.len()).max(d.len()) - 1;
    if most > 8 {
        return None;
    }
    for k in 1..=most * 2 {
        // z^i w^j → a^i b^{k−i} c^j d^{k−j}
        let list: Vec<(usize, usize)> = (0..=k).flat_map(|i| (0..=k - i).map(move |j| (i, j))).collect();
        let raised = |p: &Line<Cx>| { let mut v: Vec<Line<Cx>> = vec![vec![Cx::one()]]; for j in 0..k { let q = super::field::product(&v[j], p); v.push(q); } v };
        let (pa, pb, pc, pd) = (raised(a), raised(b), raised(c), raised(d));
        let columns: Vec<Line<Cx>> = list.iter().map(|(i, j)| super::field::product(&super::field::product(&pa[*i], &pb[k - i]), &super::field::product(&pc[*j], &pd[k - j]))).collect();
        let tall = columns.iter().map(Vec::len).max().unwrap_or(0);
        let mut all: Echelon<Cx> = Echelon::new();
        for r in 0..tall {
            all.push(columns.iter().enumerate().filter_map(|(m, c)| Some((m, c.get(r)?.clone()))).filter(|(_, c)| !c.is_zero()).collect_tree());
        }
        if let Some(v) = all.kernel(list.len()).into_iter().next() {
            let mut f = Poly::zero(2);
            list.iter().zip(v).for_each(|((i, j), c)| f.put(vec![*i as u32, *j as u32], c));
            return Some(f.monic());
        }
    }
    None
}
