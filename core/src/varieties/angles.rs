//! 偏角だけの方程式 $1+e^{i\theta}+e^{i\phi}=0$・$\lvert1+e^{i\theta}+e^{i\phi}\rvert=1$ を、範囲を決めた角の組の集合として解く。
//!
//! 1. $u_k=e^{i\theta_k}$ と置く。$\overline{u_k}=u_k^{-1}$ なので、等式とその共役は $u_k$ の多項式の連立になる
//! 2. 有限個の解（$\lvert u_k\rvert=1$ のものだけ）は、角の値 $\frac{2\pi}3$・$\arccos(-\frac14)$ に直した点の集合に
//! 3. $u^av^b=c$ の形の因子は、直線 $a\theta+b\phi=\arg c+2k\pi$ に。$\lvert1+u+v\rvert=1$ は $(u+v)(1+u)(1+v)=0$ なので、直線の和になる
//! 4. 角 3 つでは、1 つの $u_k$ について解いて、もう 1 つの式に入れる
//!
//! どれでもなければ None（今までの道が、近似の図を描く）。等式だけで範囲の無い行は、今までどおり確かめる等式のまま

use fieldnum::trees::CollectTree as _;
use super::factor::factors;
use super::field::{shared, sum, trimmed, Field, Line, Poly};
use super::pieces::{rational, Frac, Pc};
use crate::complex_rows::{Page, Told};
use crate::eval::Params;
use crate::exact::algebraic::QRad;
use crate::exact::num::{rat_of_literal, Rat};
use crate::functions::Func;
use crate::logic::conjuncts;
use crate::parser::{BinOp, Constant, Expr, Formula, Rel, SetE};
use crate::views::set_of_sets::{matching, name_of, split};
use crate::views::singular::numbers::{self, Cx};

fn real(q: Rat) -> Cx {
    Cx::rational(q)
}

fn sqrt(n: u32) -> QRad {
    QRad::sqrt_rational(&Rat::from(n)).unwrap_or_else(|| QRad::rational(Rat::ZERO))
}

/// $e^{i\pi q}$（15° の倍数だけ）
pub(crate) fn unit(q: &Rat) -> Option<Cx> {
    let k = q.clone() * Rat::from(12);
    let k: i64 = k.denominator().is_one().then(|| i64::try_from(k.numerator().clone()).ok()).flatten()?.rem_euclid(24);
    let quarter = Rat::ONE / Rat::from(4);
    let (a, b) = (sqrt(6), sqrt(2));
    let step = Cx { re: a.add(&b).scale(&quarter), im: a.sub(&b).scale(&quarter) };
    Some((0..k).fold(Cx::one(), |c, _| c.mul(&step)))
}

/// 角 1 つの正確な値
#[derive(Debug, Clone, PartialEq)]
pub(super) enum Angle {
    /// $\pi$ の有理数倍
    Turn(Rat),
    /// $\arccos c$（`low` なら $2\pi-\arccos c$）
    Arc { c: QRad, low: bool },
}

impl Angle {
    /// $\lvert u\rvert=1$ の数の偏角（$[0,2\pi)$）。大きさが 1 でなければ None
    pub(super) fn of(u: &Cx) -> Option<Angle> {
        if !u.re.mul(&u.re).add(&u.im.mul(&u.im)).sub(&QRad::rational(Rat::ONE)).is_zero() {
            return None;
        }
        let mut p = u.clone();
        for m in 1..=60i64 {
            if p == Cx::one() {
                let (a, b) = u.approx();
                let k = (b.atan2(a) / std::f64::consts::TAU * m as f64).round() as i64;
                return Some(Angle::Turn(Rat::from(2 * k.rem_euclid(m)) / Rat::from(m)));
            }
            p = p.mul(u);
        }
        Some(Angle::Arc { c: u.re.clone(), low: u.im.sign() < 0 })
    }

    pub(super) fn value(&self) -> f64 {
        match self {
            Angle::Turn(q) => q.to_f64().value() * std::f64::consts::PI,
            Angle::Arc { c, low } => { let a = c.approx().acos(); if *low { std::f64::consts::TAU - a } else { a } }
        }
    }

    /// $2k\pi$ を足した計算エンジンの文
    pub(super) fn text(&self, k: i64) -> String {
        match self {
            Angle::Turn(q) => turns(&(q.clone() + Rat::from(2 * k))),
            Angle::Arc { c, low } => {
                let c = crate::exact::latex::to_engine(&c.to_term());
                let k = if *low { k + 1 } else { k };
                let head = if k == 0 { String::new() } else { turns(&Rat::from(2 * k)) };
                format!("{head}{}arccos({c})", if *low { "-" } else if k == 0 { "" } else { "+" })
            }
        }
    }

    pub(super) fn face(&self, k: i64) -> String {
        match self {
            Angle::Turn(q) => turn_face(&(q.clone() + Rat::from(2 * k))),
            Angle::Arc { c, low } => {
                let c = numbers::number(&Cx { re: c.clone(), im: QRad::rational(Rat::ZERO) });
                let k = if *low { k + 1 } else { k };
                let head = if k == 0 { String::new() } else { turn_face(&Rat::from(2 * k)) };
                format!("{head}{}arccos({c})", if *low { " − " } else if k == 0 { "" } else { " + " })
            }
        }
    }
}

/// $q\pi$ の計算エンジンの文
fn turns(q: &Rat) -> String {
    if q.is_zero() {
        return "0".into();
    }
    let (n, d) = (q.numerator().to_string(), q.denominator().to_string());
    let top = match n.as_str() { "1" => " pi ".to_string(), "-1" => "- pi ".into(), n => format!("{n} pi ") };
    if d == "1" { top } else { format!("(({top})/({d}))") }
}

pub(crate) fn turn_face(q: &Rat) -> String {
    if q.is_zero() {
        return "0".into();
    }
    let n = q.numerator().to_string().replace('-', "−");
    let n = match n.as_str() { "1" => String::new(), "−1" => "−".into(), _ => n };
    if q.denominator().is_one() { format!("{n}π") } else { format!("{n}π/{}", q.denominator()) }
}

/// 文字・$\pi$・1 の 1 次式の係数
pub(super) fn linear(e: &Expr, names: &[String], params: &Params) -> Option<Vec<Cx>> {
    let n = names.len();
    let one = |k: usize, c: Cx| { let mut v = vec![Cx::zero(); n + 2]; v[k] = c; Some(v) };
    let sub = |e: &Expr| linear(e, names, params);
    let number = |v: &[Cx]| v[..n + 1].iter().all(Cx::is_zero).then(|| v[n + 1].clone());
    let zip = |a: Vec<Cx>, b: Vec<Cx>, minus: bool| Some(a.iter().zip(&b).map(|(x, y)| if minus { x.sub(y) } else { x.add(y) }).collect::<Vec<_>>());
    match e {
        Expr::Num(v) => one(n + 1, real(rat_of_literal(*v)?)),
        Expr::Const(Constant::Pi) => one(n, Cx::one()),
        Expr::Const(Constant::I) => one(n + 1, Cx { re: QRad::rational(Rat::ZERO), im: QRad::rational(Rat::ONE) }),
        Expr::Var(v) => match names.iter().position(|x| x == v) {
            Some(k) => one(k, Cx::one()),
            None => one(n + 1, real(rat_of_literal(params.get(v).filter(|c| c.im == 0.0)?.re)?)),
        },
        Expr::Neg(a) => Some(sub(a)?.iter().map(Cx::neg).collect()),
        Expr::Bin(BinOp::Add, a, b) => zip(sub(a)?, sub(b)?, false),
        Expr::Bin(BinOp::Sub, a, b) => zip(sub(a)?, sub(b)?, true),
        Expr::Bin(BinOp::Mul, a, b) => {
            let (a, b) = (sub(a)?, sub(b)?);
            let (c, v) = match (number(&a), number(&b)) { (Some(c), _) => (c, b), (_, Some(c)) => (c, a), _ => return None };
            Some(v.iter().map(|x| x.mul(&c)).collect())
        }
        Expr::Bin(BinOp::Div, a, b) => {
            let c = Field::inverse(&number(&sub(b)?)?)?;
            Some(sub(a)?.iter().map(|x| x.mul(&c)).collect())
        }
        _ => None,
    }
}

fn constant(n: usize, c: Cx) -> Frac {
    Frac { top: Poly::constant(n, c), under: Poly::constant(n, Cx::one()) }
}

/// $e^{i(\sum a_k\theta_k+\pi q)}$ → $c\prod u_k^{a_k}$
fn power(v: &[Cx], n: usize) -> Option<Frac> {
    let minus_i = Cx { re: QRad::rational(Rat::ZERO), im: QRad::rational(-Rat::ONE) };
    let q: Vec<Rat> = v.iter().map(|c| c.mul(&minus_i).as_rational()).collect::<Option<_>>()?;
    if !q[n + 1].is_zero() {
        return None;
    }
    let mut out = constant(n, unit(&q[n])?);
    for (k, a) in q[..n].iter().enumerate() {
        let a: i64 = a.denominator().is_one().then(|| i64::try_from(a.numerator().clone()).ok()).flatten().filter(|a| a.abs() <= 24)?;
        let x = Poly::var(n, k).pow(a.unsigned_abs() as u32);
        if a > 0 { out.top = out.top.mul(&x) } else { out.under = out.under.mul(&x) }
    }
    Some(out)
}

/// 角 `names` の式を、$u_k=e^{i\theta_k}$ の分数式に
pub(super) fn wave(e: &Expr, names: &[String], params: &Params) -> Option<Frac> {
    let n = names.len();
    let sub = |e: &Expr| wave(e, names, params);
    let pair = |k: &Expr, minus: bool| -> Option<Frac> {
        // cos t = (e^{it} + e^{−it})/2・sin t = (e^{it} − e^{−it})/2i
        let i = Cx { re: QRad::rational(Rat::ZERO), im: QRad::rational(Rat::ONE) };
        let v: Vec<Cx> = linear(k, names, params)?.iter().map(|c| c.mul(&i)).collect();
        let (a, b) = (power(&v, n)?, power(&v.iter().map(Cx::neg).collect::<Vec<_>>(), n)?);
        let half = Rat::ONE / Rat::from(2);
        let c = if minus { Cx { re: QRad::rational(Rat::ZERO), im: QRad::rational(-half) } } else { real(half) };
        Some(a.add(&if minus { b.neg() } else { b }).mul(&constant(n, c)))
    };
    match e {
        Expr::Call(Func::Exp, v) if v.len() == 1 => power(&linear(&v[0], names, params)?, n),
        Expr::Bin(BinOp::Pow, b, k) if matches!(**b, Expr::Const(Constant::E)) => power(&linear(k, names, params)?, n),
        Expr::Call(Func::Cos, v) if v.len() == 1 => pair(&v[0], false),
        Expr::Call(Func::Sin, v) if v.len() == 1 => pair(&v[0], true),
        // 角は実数なので、共役は係数の共役と u → 1/u
        Expr::Call(Func::Conj, v) if v.len() == 1 => Some(conj(&sub(&v[0])?)),
        Expr::Call(Func::Re, v) if v.len() == 1 => { let x = sub(&v[0])?; Some(x.add(&conj(&x)).mul(&constant(n, real(Rat::ONE / Rat::from(2))))) }
        Expr::Call(Func::Im, v) if v.len() == 1 => {
            let x = sub(&v[0])?;
            Some(x.add(&conj(&x).neg()).mul(&constant(n, Cx { re: QRad::rational(Rat::ZERO), im: QRad::rational(-(Rat::ONE / Rat::from(2))) })))
        }
        Expr::Bin(BinOp::Pow, a, k) => {
            let Expr::Num(k) = **k else { return None };
            if k.fract() != 0.0 || !(0.0..=12.0).contains(&k) {
                return None;
            }
            // |E|² = E Ē
            let (a, k) = match &**a {
                Expr::Call(Func::Abs, v) if v.len() == 1 && k as u32 % 2 == 0 => { let x = sub(&v[0])?; (x.mul(&conj(&x)), k as u32 / 2) }
                a => (sub(a)?, k as u32),
            };
            Some(Frac { top: a.top.pow(k), under: a.under.pow(k) })
        }
        Expr::Neg(a) => Some(sub(a)?.neg()),
        Expr::Bin(BinOp::Add, a, b) => Some(sub(a)?.add(&sub(b)?)),
        Expr::Bin(BinOp::Sub, a, b) => Some(sub(a)?.add(&sub(b)?.neg())),
        Expr::Bin(BinOp::Mul, a, b) => Some(sub(a)?.mul(&sub(b)?)),
        Expr::Bin(BinOp::Div, a, b) => {
            // 0 になるかもしれない式では割らない
            let b = sub(b)?;
            (b.top.t.len() == 1).then_some(())?;
            Some(sub(a)?.mul(&b.inverse()?))
        }
        e if !names.iter().any(|n| e.uses_var(n)) => Some(constant(n, super::pieces::fraction(e, &[], params)?.poly()?.as_constant()?)),
        _ => None,
    }
}

/// 角が実数のときの共役（係数を共役に、$u_k$ を $u_k^{-1}$ に）
pub(super) fn conj(f: &Frac) -> Frac {
    let n = f.top.n;
    let turned = |p: &Pc| {
        let most: Vec<u32> = (0..n).map(|k| p.t.keys().map(|e| e[k]).max().unwrap_or(0)).collect();
        let mut out = Poly::zero(n);
        p.t.iter().for_each(|(e, c)| out.put(e.iter().zip(&most).map(|(a, m)| m - a).collect(), Cx { re: c.re.clone(), im: c.im.neg() }));
        (out, most)
    };
    let ((a, m), (b, k)) = (turned(&f.top), turned(&f.under));
    let one = |e: Vec<u32>| Poly { n, t: [(e, Cx::one())].into() };
    Frac { top: a.mul(&one(k)), under: b.mul(&one(m)) }
}

/// 単項式の因子を除いた式（$u_k\ne0$）
fn stripped(p: &Pc) -> Pc {
    let low: Vec<u32> = (0..p.n).map(|k| p.t.keys().map(|e| e[k]).min().unwrap_or(0)).collect();
    Poly { n: p.n, t: p.t.iter().map(|(e, c)| (e.iter().zip(&low).map(|(a, b)| a - b).collect(), c.clone())).collect_tree() }
}

/// 等式を、$u$ の多項式 1 つか 2 つに（2 つ目は共役）
fn system(c: &Formula, names: &[String], params: &Params) -> Option<Vec<Pc>> {
    let Formula::Chain(c) = c else { return None };
    if c.rels.iter().any(|r| *r != Rel::Eq) {
        return None;
    }
    let sides: Vec<Expr> = c.exprs.iter().map(|e| crate::expand::expand(e, params).ok()).collect::<Option<_>>()?;
    let size = |e: &Expr| match e { Expr::Call(Func::Abs, v) if v.len() == 1 => Some(v[0].clone()), _ => None };
    let mut out = Vec::new();
    for w in sides.windows(2) {
        let gap = match (size(&w[0]), size(&w[1])) {
            (None, None) => wave(&w[0], names, params)?.add(&wave(&w[1], names, params)?.neg()),
            (a, b) => {
                // 大きさの等式は、両辺の 2 乗で。片方が数なら、負でないこと
                let square = |s: &Option<Expr>, e: &Expr| -> Option<Frac> {
                    match s {
                        Some(x) => { let x = wave(x, names, params)?; Some(x.mul(&conj(&x))) }
                        None => {
                            let c = wave(e, names, params)?.poly()?.as_constant().filter(|c| c.is_real() && c.sign() >= 0)?;
                            Some(constant(names.len(), c.mul(&c)))
                        }
                    }
                };
                square(&a, &w[0])?.add(&square(&b, &w[1])?.neg())
            }
        };
        let (p, q) = (stripped(&gap.top), stripped(&conj(&gap).top));
        if gap.under.t.len() != 1 {
            return None;
        }
        if p.is_zero() {
            continue;
        }
        let same = p.monic() == q.monic();
        out.push(p);
        if !same {
            out.push(q);
        }
    }
    Some(out)
}

/// 角 1 つの範囲
#[derive(Clone)]
pub(super) struct Range {
    pub(super) lo: Expr,
    pub(super) hi: Expr,
    pub(super) lo_open: bool,
    pub(super) hi_open: bool,
}

/// 範囲の端（$\pi$ の有理数倍か、有理数）
pub(super) fn end(e: &Expr, params: &Params) -> Option<(Rat, Rat)> {
    let v = linear(&crate::expand::expand(e, params).ok()?, &[], params)?;
    Some((v[0].as_rational()?, v[1].as_rational()?))
}

impl Range {
    /// 角 a + 2kπ が範囲に入る k の全部。端との一致が決められなければ None
    pub(super) fn hits(&self, a: &Angle, params: &Params) -> Option<Vec<i64>> {
        let (lo, hi) = (end(&self.lo, params)?, end(&self.hi, params)?);
        let near = |e: &(Rat, Rat)| e.0.to_f64().value() * std::f64::consts::PI + e.1.to_f64().value();
        let (l, h) = (near(&lo), near(&hi));
        let tau = std::f64::consts::TAU;
        let v = a.value();
        let mut out = Vec::new();
        for k in ((l - v) / tau).floor() as i64 - 1..=((h - v) / tau).ceil() as i64 + 1 {
            let x = v + tau * k as f64;
            // 端とちょうど同じか
            let on = |e: &(Rat, Rat), near: f64| -> Option<bool> {
                if (x - near).abs() > 1e-9 {
                    return Some(false);
                }
                match a {
                    Angle::Turn(q) if e.1.is_zero() => Some(q.clone() + Rat::from(2 * k) == e.0),
                    _ => None,
                }
            };
            let inside = if on(&lo, l)? { !self.lo_open } else if on(&hi, h)? { !self.hi_open } else { x > l && x < h };
            if inside {
                out.push(k);
            }
        }
        Some(out)
    }
}

/// 解の集合
enum Solved {
    /// 有限個（角の組）
    Points(Vec<Vec<Angle>>),
    /// $\sum a_k\theta_k=\varphi$（$2\pi$ の整数倍の違いを除いて）の連立の並び
    Lines(Vec<Vec<(Vec<i64>, Angle)>>),
}

/// $u^av^b=c$ の形の式なら、$(a,b,\dots)$ と $c$
fn binomial(p: &Pc) -> Option<(Vec<i64>, Cx)> {
    let v: Vec<(&Vec<u32>, &Cx)> = p.t.iter().collect();
    let [(e, c), (f, d)] = v[..] else { return None };
    // c u^e + d u^f = 0 → u^{f − e} = −c/d
    Some((e.iter().zip(f).map(|(a, b)| i64::from(*b) - i64::from(*a)).collect(), c.mul(&Field::inverse(d)?).neg()))
}

/// 因子ごとの直線。直線でない因子があれば None
fn straight(p: &Pc) -> Option<Vec<(Vec<i64>, Angle)>> {
    let mut out: Vec<(Vec<i64>, Angle)> = Vec::new();
    // 文字 1 つだけの式は、係数がどんな数でも、根ごとの直線 θ_k = arg c
    let own: Vec<usize> = (0..p.n).filter(|k| p.t.keys().any(|e| e[*k] > 0)).collect();
    if let ([k], None) = (&own[..], rational(p)) {
        let mut c = vec![Cx::zero(); p.degree() as usize + 1];
        p.t.iter().for_each(|(e, v)| c[e[*k] as usize] = v.clone());
        let mut v: Vec<Angle> = numbers::all_roots(&trimmed(c))?.iter().filter_map(Angle::of).collect();
        v.sort_by(|a, b| a.value().total_cmp(&b.value()));
        return Some(v.into_iter().map(|a| ((0..p.n).map(|j| i64::from(j == *k)).collect(), a)).collect());
    }
    let q = rational(p)?;
    for r in factors(&q)? {
        // ℚ の上で 2 項なら、そのまま（u² = −1 は 2θ = π）
        let own = [super::factor::from_exact(&r.poly).map(&|q: &Rat| real(q.clone()))];
        let exact: Option<Vec<Pc>> = r.parts.iter().map(|p| p.exact.clone()).collect();
        let list: Vec<(Vec<i64>, Cx)> = own.iter().map(binomial).collect::<Option<Vec<_>>>().or_else(|| exact?.iter().map(binomial).collect())?;
        for (a, c) in list {
            // |c| ≠ 1 なら、角の解は無い
            let Some(angle) = Angle::of(&c) else { continue };
            // 係数の公約数は約せない（2θ = π は θ = π/2 か 3π/2）ので、そのまま持つ
            let flip = a.iter().find(|k| **k != 0).is_some_and(|k| *k < 0);
            let (a, angle) = if flip { (a.iter().map(|k| -k).collect(), Angle::of(&Field::inverse(&c)?)?) } else { (a, angle) };
            if !out.contains(&(a.clone(), angle.clone())) {
                out.push((a, angle));
            }
        }
    }
    Some(out)
}

fn solve(sys: &[Pc], n: usize) -> Option<Solved> {
    if sys.iter().any(|p| p.t.len() == 1) {
        return Some(Solved::Points(Vec::new()));
    }
    match (sys, n) {
        ([p], 2) => {
            let v = straight(p)?;
            Some(if v.is_empty() { Solved::Points(Vec::new()) } else { Solved::Lines(v.into_iter().map(|l| vec![l]).collect()) })
        }
        (_, 2) => {
            let polys: Option<Vec<_>> = sys.iter().map(rational).collect();
            let Some(polys) = polys else { return linear_in(sys) };
            let g = polys.iter().skip(1).try_fold(polys[0].clone(), |g, p| numbers::common(&g, p))?;
            let rest: Vec<_> = polys.iter().map(|p| numbers::divided(p, &g)).collect::<Option<_>>()?;
            let points = if rest.iter().any(|p| p.as_constant().is_some()) { Vec::new() } else { numbers::finite_points(&rest, 2)? };
            let points: Vec<Vec<Angle>> = points.iter().filter_map(|p| p.iter().map(Angle::of).collect()).collect();
            if g.as_constant().is_some() {
                return Some(Solved::Points(points));
            }
            let mut v: Vec<Vec<(Vec<i64>, Angle)>> = straight(&super::factor::from_exact(&g).map(&|q: &Rat| real(q.clone())))?.into_iter().map(|l| vec![l]).collect();
            v.extend(points.into_iter().map(|p| p.into_iter().enumerate().map(|(k, a)| ((0..2).map(|j| i64::from(j == k)).collect(), a)).collect()));
            Some(if v.is_empty() { Solved::Points(Vec::new()) } else { Solved::Lines(v) })
        }
        ([p, _], 3) if straightened(p).is_some() => Some(Solved::Points(straightened(p)?)),
        ([p, q], 3) => (0..3).find_map(|k| three(p, q, k)),
        _ => None,
    }
}

/// $\sum c_ku_k+c=0$（どの文字も 1 次で、積が無い）で、大きさの一番大きい項が、残りの和より大きいか等しいとき:
/// 大きければ解は無く、等しければ残りの項が全部、反対の向きにそろう 1 点だけ
fn straightened(p: &Pc) -> Option<Vec<Vec<Angle>>> {
    if p.t.keys().any(|e| e.iter().sum::<u32>() > 1) || p.t.len() < 2 || (0..p.n).any(|k| !p.t.keys().any(|e| e[k] == 1)) {
        return None;
    }
    let sizes: Vec<QRad> = p.t.values().map(|c| QRad::sqrt_rational(&c.re.mul(&c.re).add(&c.im.mul(&c.im)).as_rational()?)).collect::<Option<_>>()?;
    let sum = sizes.iter().fold(QRad::rational(Rat::ZERO), |s, x| s.add(x));
    for (k, big) in sizes.iter().enumerate() {
        let gap = big.add(big).sub(&sum);
        if gap.sign() > 0 {
            return Some(Vec::new());
        }
        if gap.sign() < 0 {
            continue;
        }
        // 一番大きい項が定数の項のときだけ、角が 1 組に決まる（ほかは、全体の回転を定数の項が止める）
        let terms: Vec<(&Vec<u32>, &Cx)> = p.t.iter().collect();
        let zero = terms.iter().position(|(e, _)| e.iter().all(|d| *d == 0))?;
        // 定数の項の向き d に、同じ向きか反対の向きか
        let way = |j: usize| -> Option<Cx> { Some(terms[j].1.mul(&Cx { re: sizes[j].inverse()?, im: QRad::rational(Rat::ZERO) })) };
        let d = way(zero)?;
        let mut out = vec![None; p.n];
        for (j, (e, _)) in terms.iter().enumerate().filter(|(j, _)| *j != zero) {
            let v = e.iter().position(|d| *d == 1)?;
            // 大きい項と、ほかの項は反対の向き
            let same = (j == k) == (zero == k);
            let to = if same { d.clone() } else { d.neg() };
            out[v] = Some(Angle::of(&to.mul(&Field::inverse(&way(j)?)?))?);
        }
        return Some(vec![out.into_iter().collect::<Option<_>>()?]);
    }
    None
}

/// 係数が有理数でない、角 2 つの連立 p = 0, q = 0: p が 1 つの文字の 1 次式なら、消して 1 変数に
fn linear_in(sys: &[Pc]) -> Option<Solved> {
    let [p, q] = sys else { return None };
    (0..2).find_map(|k| {
        let line = |p: &Pc, d: u32| {
            let mut v: Line<Cx> = Vec::new();
            for (e, c) in p.t.iter().filter(|(e, _)| e[k] == d) {
                let mut one = vec![Cx::zero(); e[1 - k] as usize];
                one.push(c.clone());
                v = sum(&v, &one);
            }
            v
        };
        let top = |p: &Pc| p.t.keys().map(|e| e[k]).max().unwrap_or(0);
        if top(p) != 1 || top(q) != 1 {
            return None;
        }
        // p = a u + b、q = c u + d
        let (b, a, d, c) = (line(p, 0), line(p, 1), line(q, 0), line(q, 1));
        let minus = Cx::one().neg();
        let r = sum(&super::field::product(&a, &d), &super::field::multiple(&super::field::product(&b, &c), &minus));
        // a と b が同時に 0 になる所では u が決まらない
        if r.is_empty() || shared(&a, &b)?.len() > 1 {
            return None;
        }
        let at = |l: &Line<Cx>, x: &Cx| l.iter().rev().fold(Cx::zero(), |s, c| s.mul(x).add(c));
        let mut out = Vec::new();
        for v in numbers::all_roots(&r)? {
            let Some(turn) = Angle::of(&v) else { continue };
            let Some(low) = Field::inverse(&at(&a, &v)) else { continue };
            let Some(other) = Angle::of(&at(&b, &v).mul(&low).neg()) else { continue };
            out.push(if k == 0 { vec![other, turn] } else { vec![turn, other] });
        }
        Some(Solved::Points(out))
    })
}

/// 角 3 つの、等式 1 つ（p とその共役 q）。$u_k$ について解ける式だけ
fn three(p: &Pc, q: &Pc, k: usize) -> Option<Solved> {
    let parts = |p: &Pc| -> Option<[Pc; 2]> {
        let mut out = [Poly::zero(3), Poly::zero(3)];
        for (e, c) in &p.t {
            let mut f = e.clone();
            f[k] = 0;
            out.get_mut(e[k] as usize)?.put(f, c.clone());
        }
        Some(out)
    };
    // p = a u + b、q = c u + d
    let ([b, a], [d, c]) = (parts(p)?, parts(q)?);
    let r = stripped(&a.mul(&d).sub(&b.mul(&c)));
    // a = 0 も b = 0 も起こる所（u が何でもよい所）があれば、読まない
    let others: Vec<usize> = (0..3).filter(|j| *j != k).collect();
    let two = |p: &Pc| Poly { n: 2, t: p.t.iter().map(|(e, c)| (others.iter().map(|j| e[*j]).collect(), c.clone())).collect_tree() };
    if a.as_constant().is_none() && a.t.len() != 1 {
        let (x, y) = (rational(&two(&a))?, rational(&two(&b))?);
        if numbers::common(&x, &y)?.as_constant().is_none() || numbers::finite_points(&[x, y], 2)?.iter().any(|p| p.iter().all(|u| Angle::of(u).is_some())) {
            return None;
        }
    }
    let mut out = Vec::new();
    for (v, angle) in straight(&two(&r))? {
        // 直線の上で、残りの角 1 つを文字にした u の式が単項式になるか
        let j = (0..2).find(|j| v[*j].abs() == 1)?;
        let m = 1 - j;
        // u_j = c' s^t
        let (t, base) = (-v[m] * v[j], if v[j] == 1 { angle.clone() } else { flipped(&angle) });
        let base = number(&base)?;
        let put = |p: &Pc| -> Option<Line<Cx>> {
            let p = two(p);
            let mut out: std::collections::BTreeMap<i64, Cx> = Default::default();
            for (e, c) in &p.t {
                let c = (0..e[j]).fold(c.clone(), |c, _| c.mul(&base));
                let x = out.entry(i64::from(e[m]) + t * i64::from(e[j])).or_insert_with(Cx::zero);
                *x = x.add(&c);
            }
            let low = out.keys().next().copied().unwrap_or(0);
            let mut line = Vec::new();
            for (e, c) in out {
                let mut one = vec![Cx::zero(); (e - low) as usize];
                one.push(c);
                line = sum(&line, &one);
            }
            // 頭に、下げた次数を覚えるために渡さず、呼ぶ側で比べる
            Some(line).filter(|l: &Line<Cx>| !l.is_empty())
        };
        let low = |p: &Pc| two(p).t.keys().map(|e| i64::from(e[m]) + t * i64::from(e[j])).min().unwrap_or(0);
        let (x, y) = (put(&b)?, put(&a)?);
        // u = −b/a = c s^h: b の式が a の式の定数倍 × s のべき
        let lift = |l: &Line<Cx>| l.iter().position(|c| !c.is_zero()).unwrap_or(0);
        let (hx, hy) = (lift(&x), lift(&y));
        let (x, y): (Line<Cx>, Line<Cx>) = (x[hx..].to_vec(), y[hy..].to_vec());
        let ratio = x.first()?.mul(&Field::inverse(y.first()?)?);
        if x.len() != y.len() || x.iter().zip(&y).any(|(p, q)| !p.sub(&q.mul(&ratio)).is_zero()) {
            return None;
        }
        // 一番低い次数は、消えた項の分だけずれる
        let h = low(&b) + hx as i64 - low(&a) - hy as i64;
        let turn = Angle::of(&ratio.neg())?;
        let wide = |w: &[i64]| { let mut out = vec![0; 3]; out[others[0]] = w[0]; out[others[1]] = w[1]; out };
        let mut second = vec![0; 3];
        second[k] = 1;
        second[others[m]] = -h;
        out.push(vec![(wide(&v), angle), (second, turn)]);
    }
    Some(if out.is_empty() { Solved::Points(Vec::new()) } else { Solved::Lines(out) })
}

fn flipped(a: &Angle) -> Angle {
    match a {
        Angle::Turn(q) if q.is_zero() => a.clone(),
        Angle::Turn(q) => Angle::Turn(Rat::from(2) - q),
        Angle::Arc { c, low } => Angle::Arc { c: c.clone(), low: !low },
    }
}

fn number(a: &Angle) -> Option<Cx> {
    match a {
        Angle::Turn(q) => unit(q),
        Angle::Arc { .. } => None,
    }
}

/// 集合 `⦃(theta,phi)∣…⦄` を解いた文と、注
fn solved(set: &str, params: &Params) -> Option<(String, Vec<String>)> {
    let s = crate::views::complex_sets::written(|| crate::parser::parse_set(set, &crate::expand::names())).ok()?;
    let SetE::Builder { point, cond } = s else { return None };
    let names: Vec<String> = match &point {
        Expr::Tuple(v) => v.iter().map(|e| if let Expr::Var(v) = e { Some(v.clone()) } else { None }).collect::<Option<_>>()?,
        _ => return None,
    };
    // 文字 1 つの解の集合は、今までの道（textbook の solutions）が答える
    if !(2..=3).contains(&names.len()) || names.iter().any(|n| params.contains_key(n)) {
        return None;
    }
    let mut ranges: Vec<Option<Range>> = vec![None; names.len()];
    let mut eqs = Vec::new();
    for c in conjuncts(&cond) {
        match c {
            Formula::In(p, s) => {
                let list: Vec<&Expr> = if let Expr::Tuple(v) = p { v.iter().collect() } else { vec![p] };
                let sets: Vec<&SetE> = match s { SetE::Product(v) => v.iter().collect(), s => vec![s] };
                if list.len() != sets.len() {
                    return None;
                }
                for (e, s) in list.into_iter().zip(sets) {
                    let (Expr::Var(v), SetE::Interval { lo, hi, lo_open, hi_open }) = (e, s) else { return None };
                    let k = names.iter().position(|n| n == v)?;
                    if ranges[k].replace(Range { lo: lo.clone(), hi: hi.clone(), lo_open: *lo_open, hi_open: *hi_open }).is_some() {
                        return None;
                    }
                }
            }
            Formula::Chain(c) if c.exprs.len() == 3 && matches!(&c.exprs[1], Expr::Var(v) if names.contains(v)) && c.rels.iter().all(|r| matches!(r, Rel::Lt | Rel::Le)) => {
                let Expr::Var(v) = &c.exprs[1] else { return None };
                let k = names.iter().position(|n| n == v)?;
                if ranges[k].replace(Range { lo: c.exprs[0].clone(), hi: c.exprs[2].clone(), lo_open: c.rels[0] == Rel::Lt, hi_open: c.rels[1] == Rel::Lt }).is_some() {
                    return None;
                }
            }
            c => eqs.extend(system(c, &names, params)?),
        }
    }
    let ranges: Vec<Range> = ranges.into_iter().collect::<Option<_>>()?;
    if eqs.is_empty() {
        return None;
    }
    let shown: Vec<String> = names.iter().map(|n| crate::expand::screen_name(n)).collect();
    let tuple = |v: Vec<String>| format!("({})", v.join(", "));
    match solve(&eqs, names.len())? {
        Solved::Points(mut list) => {
            list.sort_by(|a, b| a.iter().map(Angle::value).partial_cmp(b.iter().map(Angle::value)).unwrap_or(std::cmp::Ordering::Equal));
            let (mut texts, mut faces, mut turns) = (Vec::new(), Vec::new(), 0);
            for p in &list {
                let ks: Vec<Vec<i64>> = p.iter().zip(&ranges).map(|(a, r)| r.hits(a, params)).collect::<Option<_>>()?;
                turns += usize::from(ks.iter().all(|k| !k.is_empty()));
                let all = ks.iter().fold(vec![Vec::new()], |out: Vec<Vec<i64>>, ks| out.iter().flat_map(|v| ks.iter().map(move |k| v.iter().copied().chain([*k]).collect())).collect());
                for ks in all {
                    texts.push(tuple(p.iter().zip(&ks).map(|(a, k)| a.text(*k)).collect()));
                    faces.push(tuple(p.iter().zip(&ks).map(|(a, k)| a.face(*k)).collect()));
                }
            }
            if texts.is_empty() {
                return Some(("∅".into(), vec!["解はありません（u = exp(iθ) の多項式の連立にして、|u| = 1 の解が無いことを厳密に確かめました）".into()]));
            }
            let mut notes = vec![format!("解は {} = {} の {} 個です（厳密）", tuple(shown), faces.join(", "), faces.len())];
            if turns < faces.len() {
                notes.push(format!("0 と 2π のように 2π だけ違う角は同じ点を表すので、角としては {turns} 個です"));
            }
            Some((format!("⦃{}⦄", texts.join(",")), notes))
        }
        Solved::Lines(list) => {
            let mut conditions: Vec<String> = Vec::new();
            let mut faces = Vec::new();
            // 計算エンジンの文の名前（{alpha}）
            let written: Vec<String> = names.iter().map(|n| crate::views::written(n)).collect();
            for l in &list {
                // 1 つずつの等式ごとに、範囲に当たる 2kπ の違いの全部
                let (mut each, mut own) = (Vec::new(), Vec::new());
                for (a, angle) in l {
                    let box_: Vec<(f64, f64)> = ranges.iter().map(|r| {
                        let near = |e: &Expr| end(e, params).map(|e| e.0.to_f64().value() * std::f64::consts::PI + e.1.to_f64().value());
                        Some((near(&r.lo)?, near(&r.hi)?))
                    }).collect::<Option<_>>()?;
                    let (lo, hi) = a.iter().zip(&box_).fold((0.0, 0.0), |(l, h), (k, (x, y))| { let (p, q) = (*k as f64 * x, *k as f64 * y); (l + p.min(q), h + p.max(q)) });
                    let v = angle.value();
                    let tau = std::f64::consts::TAU;
                    // 和の最小・最大は、使う端が全部閉じているときだけ取る
                    let closed = |low: bool| a.iter().zip(&ranges).all(|(k, r)| *k == 0 || !if (*k > 0) == low { r.lo_open } else { r.hi_open });
                    let (down, up) = (closed(true), closed(false));
                    let ks: Vec<i64> = (((lo - v) / tau - 1e-9).ceil() as i64..=((hi - v) / tau + 1e-9).floor() as i64)
                        .filter(|k| { let x = v + tau * *k as f64; (down || x > lo + 1e-7) && (up || x < hi - 1e-7) }).collect();
                    let left = |names: &[String], times: &str, minus: &str| {
                        let mut t = String::new();
                        for (k, n) in a.iter().zip(names).filter(|(k, _)| **k != 0) {
                            t.push_str(if *k < 0 { minus } else if t.is_empty() { "" } else { "+" });
                            t.push_str(&if k.abs() == 1 { format!(" {n} ") } else { format!("{}{times} {n} ", k.abs()) });
                        }
                        t
                    };
                    let text = left(&written, "*", "-");
                    each.push(format!("({})", ks.iter().map(|k| format!("({text}={})", angle.text(*k))).collect::<Vec<_>>().join("∨")));
                    if ks.is_empty() {
                        each.clear();
                        break;
                    }
                    let tight: String = left(&shown, "", " − ").replace('+', " + ").split_whitespace().collect::<Vec<_>>().join(" ");
                    own.push(format!("{tight} = {}", ks.iter().map(|k| angle.face(*k)).collect::<Vec<_>>().join(", ")));
                }
                if !each.is_empty() {
                    faces.push(if own.len() > 1 { format!("「{}」", own.join(" かつ ")) } else { own.concat() });
                }
                if !each.is_empty() {
                    conditions.push(format!("({})", each.join("∧")));
                }
            }
            if conditions.is_empty() {
                return Some(("∅".into(), vec!["解はありません（厳密）".into()]));
            }
            let own = written.iter().zip(&ranges).map(|(n, r)| {
                let t = |e: &Expr| { let (p, q) = end(e, params)?; Some(if q.is_zero() { turns(&p) } else { return None }) };
                Some(format!("({}{} {n} {}{})", t(&r.lo)?, if r.lo_open { "<" } else { "<=" }, if r.hi_open { "<" } else { "<=" }, t(&r.hi)?))
            }).collect::<Option<Vec<_>>>()?;
            let text = format!("⦃{}∣{}∧({})⦄", format!("( {} )", written.join(" , ")), own.join("∧"), conditions.join("∨"));
            Some((text, vec![format!("解は、{}（u = exp(iθ) の多項式を因数分解した厳密な式。2π の整数倍だけ違う角は同じと見ます）", if faces.len() == 1 { format!("直線 {} です", faces[0]) } else { format!("{} の {} 個の直線の和です", faces.join(" ／ "), faces.len()) })]))
        }
    }
}

/// 範囲つきの等式の行 `…=0, 0<= theta <=2 pi , …`・`…=0, ( theta , phi )∈[0,2 pi ]×[0,2 pi ]`・`…=0, theta , phi ∈[0,2 pi ]` を、集合の文に
fn gathered(line: &str, page: &Page) -> Option<String> {
    if line.contains(['⦃', '∀', '∃', ';', '⇒', '⇔', '∉']) || line.contains('@') {
        return None;
    }
    let parts = split(line, |c| c == ',');
    if parts.len() < 2 {
        return None;
    }
    let mut names: Vec<String> = Vec::new();
    let mut conditions: Vec<String> = Vec::new();
    // 後ろに ∈ が来るまでの、文字だけの項目
    let mut waiting: Vec<String> = Vec::new();
    let mut eqs = 0;
    for p in &parts {
        let p = p.trim();
        if let Some((left, set)) = p.split_once('∈') {
            let left = left.trim();
            match left.strip_prefix('(').and_then(|l| l.strip_suffix(')')) {
                Some(l) if waiting.is_empty() => {
                    names.extend(l.split(',').map(name_of).collect::<Option<Vec<_>>>()?);
                    conditions.push(format!("({left}∈{set})"));
                }
                Some(_) => return None,
                None => {
                    waiting.push(name_of(left)?);
                    for v in waiting.drain(..) {
                        conditions.push(format!("( {} ∈{set})", crate::views::written(&v)));
                        names.push(v);
                    }
                }
            }
            continue;
        }
        if let Some(v) = name_of(p) {
            waiting.push(v);
            continue;
        }
        let packed = p.replace("<=", "≤");
        let mids = split(&packed, |c| matches!(c, '<' | '≤')).into_iter().map(str::trim).collect::<Vec<_>>();
        match &mids[..] {
            [_, v, _] => names.push(name_of(v)?),
            [_] if split(p, |c| c == '=').len() == 2 => eqs += 1,
            // 不等式の条件 |e^{iθ} + e^{iφ}| ≤ 1 も
            [_, _] => eqs += 1,
            _ => return None,
        }
        conditions.push(format!("({p})"));
    }
    let coordinate = |n: &String| matches!(n.as_str(), "x" | "y" | "z" | "w" | "t" | "r" | "v" | "u" | "s") || page.taken(n);
    let twice = names.iter().enumerate().any(|(k, n)| names[..k].contains(n));
    // θ・φ の入った行だけ（α・β だけの行は、範囲を条件に確かめる等式と読まれている）
    if !names.iter().any(|n| matches!(n.as_str(), "theta" | "phi")) {
        return None;
    }
    if !waiting.is_empty() || eqs == 0 || twice || names.len() < 2 || names.len() > 3 || names.iter().any(coordinate) {
        return None;
    }
    // ほかの文字が残る式は、図の式
    let scan = crate::generic::Scan::new(line)?;
    let whole = scan.names().iter().all(|n| names.contains(n) || page.params.contains_key(n));
    whole.then(|| format!("⦃( {} )∣{}⦄", names.iter().map(|n| crate::views::written(n)).collect::<Vec<_>>().join(" , "), conditions.join("∧")))
}

thread_local! {
    /// 解いた定義の行（元の文・解いた文）
    static DEFINED: std::cell::RefCell<Vec<(String, Option<String>)>> = const { std::cell::RefCell::new(Vec::new()) };
}

/// 定義の行 `S=⦃(theta,phi)∣…⦄` の解が有限個なら、点を並べた集合の定義に（$\lvert S\rvert$・$S=\dots$ が正確に決まる）
pub(crate) fn definition(page: &Page, line: &str) -> Option<String> {
    let (head, set) = line.split_once('=')?;
    let set = set.trim();
    name_of(head)?;
    if !set.contains("e^(") || !set.starts_with('⦃') || matching(set) != Some(set.len() - '⦄'.len_utf8()) {
        return None;
    }
    // スライダーの値で解が変わるので、鍵に値も入れる
    let key = format!("{line}{:?}", page.params.iter().filter(|(n, _)| line.contains(n.as_str())).map(|(n, v)| format!("{n}={v}")).collect::<std::collections::BTreeSet<_>>());
    if let Some(t) = DEFINED.with(|d| d.borrow().iter().find(|x| x.0 == key).map(|x| x.1.clone())) {
        return t;
    }
    let found = page.with(set, |t| Ok(solved(t, page.params))).ok().flatten().map(|x| x.0).filter(|t| t == "∅" || !t.contains('∣')).map(|t| format!("{head}={t}"));
    DEFINED.with(|d| {
        let mut d = d.borrow_mut();
        if d.len() >= 32 {
            d.remove(0);
        }
        d.push((key, found.clone()));
    });
    found
}

/// 点を並べた集合の名前の個数 $\lvert S\rvert$ を、並べた集合の個数の文に
fn counted(page: &Page, line: &str) -> Option<(String, Told)> {
    let at = line.find("abs(")?;
    let end = at + 3 + matching(&line[at + 3..])?;
    let name = name_of(&line[at + 4..end])?;
    let v = page.value(&name)?;
    let points = v.starts_with('⦃') && !v.contains('∣') && matching(&v) == Some(v.len() - '⦄'.len_utf8()) && v['⦃'.len_utf8()..].trim_start().starts_with('(') && crate::views::set_of_sets::split(&v['⦃'.len_utf8()..v.len() - '⦄'.len_utf8()], |c| c == ',').iter().all(|p| p.trim().starts_with('(') && p.contains(','));
    let mut told = Told::default();
    told.uses([name]);
    points.then(|| (format!("{}{v}{}", &line[..at + 4], &line[end..]), told))
}

/// 行の中の集合を、解いた形に
pub(super) fn opened(page: &Page, line: &str) -> Option<(String, Told)> {
    let waves = |t: &str| t.contains("e^(") || t.contains("exp(") || t.contains("cos") || t.contains("sin");
    if !waves(line) {
        return counted(page, line);
    }
    let mut told = Told::default();
    let own = gathered(line, page);
    if own.is_some() {
        told.note("範囲を書いた角の組の集合として読みました");
    }
    let mut now = own.clone().unwrap_or_else(|| line.to_string());
    let mut any = own.is_some();
    let mut from = 0;
    while let Some(a) = now[from..].find('⦃').map(|k| from + k) {
        let end = a + matching(&now[a..])? + '⦄'.len_utf8();
        let set = now[a..end].to_string();
        let found = waves(&set).then(|| page.with(&set, |t| Ok(solved(t, page.params))).ok().flatten()).flatten();
        match found {
            Some((text, notes)) => {
                now.replace_range(a..end, &text);
                notes.into_iter().for_each(|n| told.note(n));
                from = a + text.len();
                any = true;
            }
            None => from = a + '⦃'.len_utf8(),
        }
    }
    told.uses(crate::generic::Scan::new(line).map_or(Vec::new(), |s| s.names()).into_iter().filter(|n| page.taken(n)));
    any.then_some((now, told))
}
