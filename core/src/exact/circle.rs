//! べき級数 $\sum_k c_k(z-a)^{mk+j}$ の収束円と、円の周の上の点での収束（文書 33 の TS4）。
//!
//! 係数を「同じ速さで増える部分」の和 $c_k\approx\sum_i C_i\,\alpha_i^k\,(k!)^{s_i}\,k^{p_i}\,(\ln k)^{q_i}$ に分ける（[`parts`]）。
//!
//! - 半径は、いちばん大きい部分だけで決まる（コーシー・アダマールの定理）: $s>0$ なら 0、全部 $s<0$ なら ∞、
//!   $s=0$ なら $R^{m}=1/\max\lvert\alpha_i\rvert$
//! - 周の上の $z=a+Re^{i\theta}$ では、部分ごとの項は $C\,\omega^kk^p(\ln k)^q$（$\lvert\omega\rvert=1$）。どれかで $p>0$（$p=0$ なら $q\ge0$）なら
//!   項が 0 に近づかないので、周の全部で発散。そうでなければ、$\omega\ne1$ で収束し（ディリクレの判定法）、$\omega=1$ では
//!   $p<-1$（$p=-1$ なら $q<-1$）のときだけ収束する。$\omega$ は部分ごとに違うので、1 つの点で発散する部分は多くて 1 つ
//! - $\sum c_kz^{k^2}$・$\sum c_kz^{k!}$ のように番号がだんだん大きく飛ぶ級数（[`Shape::Gaps`]）は、$\theta$ が $2\pi$ の有理数倍なら
//!   $z^{e(k)}$ が周期でくり返すので、1 周期の和が 0 かで決まる。それ以外の点は、$\sum\lvert c_k\rvert$ が収束しなければ「確かめられない」
//!
//! ここまでは証明のある答え。式の形で分けられない係数は、数の並びから見積もる（[`seen`]。答えに「数値で見た」と書く）。
//! 実数の行の範囲の文は、今までどおり [`super::power_series`]

use num_complex::Complex64 as C;

use super::infinite_sum::{has, linear_in};
use super::num::{self, Int, Rat};
use super::poly::{self, Poly};
use super::term::{add, div, mul, neg, pow, Atom, Term};
use crate::functions::Func;
use dashu::base::Abs;

/// 2 つの数を同じとみなす幅（代数的な数どうしの比べ。違う数がこの幅より近いことは、ふつうの式では起きない）
const SAME: f64 = 1e-11;
/// 部分の数の限り（$(2^k+3^k)^4$ のような積を開くとき）
const MOST: usize = 24;
/// 有理数倍の角とみなす分母の限り
const DENOMINATORS: i64 = 720;

/// 同じ速さで増える部分 $\alpha^k(k!)^sk^p(\ln k)^q$
#[derive(Debug, Clone, PartialEq)]
pub struct Part {
    /// $\lvert\alpha\rvert$
    pub mag: Term,
    /// $\alpha$ の偏角 ÷ 2π（0 以上 1 未満）
    pub turn: f64,
    pub s: Rat,
    pub p: Rat,
    pub q: i64,
}

impl Part {
    fn one() -> Part {
        Part { mag: Term::one(), turn: 0.0, s: Rat::ZERO, p: Rat::ZERO, q: 0 }
    }

    pub(super) fn times(&self, o: &Part) -> Part {
        Part { mag: mul(vec![self.mag.clone(), o.mag.clone()]), turn: wrap(self.turn + o.turn), s: &self.s + &o.s, p: &self.p + &o.p, q: self.q + o.q }
    }

    /// 項の大きさの順（同じ偏角の部分の、小さいほうを捨てるため）
    fn size(&self) -> Option<(f64, f64, f64, i64)> {
        Some((self.s.to_f64().value(), real(&self.mag)?, self.p.to_f64().value(), self.q))
    }

    /// 項の大きさが 0 に近づくか・大きさの和が収束するか（$\lvert\alpha\rvert R^m=1$ の周の上で）
    fn fades(&self) -> bool {
        num::sign(&self.p) < 0 || num::sign(&self.p) == 0 && self.q < 0
    }

    fn summable(&self) -> bool {
        let e = num::sign(&(&self.p + Rat::ONE));
        e < 0 || e == 0 && self.q < -1
    }
}

/// 0 以上 1 未満に（1 のすぐ下は 0）
fn wrap(t: f64) -> f64 {
    let t = t - t.floor();
    if t > 1.0 - SAME || t < SAME { 0.0 } else { t }
}

fn rat(n: i64, d: u64) -> Rat {
    Rat::from_parts(Int::from(n), num::Nat::from(d))
}

fn of_int(n: i64) -> Rat {
    Rat::from(Int::from(n))
}

/// 複素数の値
pub fn complex(t: &Term) -> Option<C> {
    let (re, im) = super::ball::value(t, 64).ok()?.to_f64();
    (re.is_finite() && im.is_finite()).then_some(C::new(re, im))
}

/// 実数の値
pub fn real(t: &Term) -> Option<f64> {
    complex(t).filter(|v| v.im == 0.0).map(|v| v.re)
}

/// 数 $b$（0 でない）の大きさの式と、偏角 ÷ 2π
fn polar(b: &Term) -> Option<(Term, f64)> {
    let v = complex(b)?;
    if v.norm() == 0.0 {
        return None;
    }
    if v.im == 0.0 {
        return Some(if v.re > 0.0 { (b.clone(), 0.0) } else { (neg(b.clone()), 0.5) });
    }
    let turn = wrap(v.arg() / std::f64::consts::TAU);
    // e^{x+iy} の大きさは e^x
    if let Term::Pow(base, e) = b {
        if **base == Term::Atom(Atom::E) {
            return super::term::re_im(e).map(|(x, _)| (pow(Term::Atom(Atom::E), x), turn));
        }
    }
    let (re, im) = super::term::re_im(b)?;
    let two = || Term::int(2);
    let size = pow(add(vec![pow(re, two()), pow(im, two())]), Term::rat(1, 2));
    Some((size, turn))
}

fn whole(q: &Rat) -> Option<i64> {
    num::as_int(q).and_then(|n| i64::try_from(&n).ok())
}

/// 多項式の $k^i$ の係数
fn coefficient(p: &Poly, i: i64) -> Rat {
    usize::try_from(i).ok().and_then(|i| p.0.get(i).cloned()).unwrap_or(Rat::ZERO)
}

fn lead(p: &Poly) -> Option<Rat> {
    p.0.last().cloned()
}

/// 有理関数 $n/d$ の、$k\to\infty$ での形 $Lk^{\deg}(1+c_1/k+c_2/k^2+\cdots)$: ($L$, $\deg$, $\ln(1+c_1/k+\cdots)$ の係数 $g_1,\dots,g_{\text{order}}$)
fn expansion(n: &Poly, d: &Poly, order: usize) -> Option<(Rat, i64, Vec<Rat>)> {
    let l = lead(n)? / lead(d)?;
    // ln(1 + u₁/k + …) の係数: j g_j = j u_j − Σ_{i<j} i g_i u_{j−i}
    let logs = |p: &Poly| -> Option<Vec<Rat>> {
        let top = lead(p)?;
        let u: Vec<Rat> = (0..=order as i64).map(|i| coefficient(p, p.deg() - i) / &top).collect();
        let mut g = vec![Rat::ZERO; order + 1];
        for j in 1..=order {
            let mut v = of_int(j as i64) * &u[j];
            for i in 1..j {
                v = v - of_int(i as i64) * &g[i] * &u[j - i];
            }
            g[j] = v / of_int(j as i64);
        }
        Some(g)
    };
    let (a, b) = (logs(n)?, logs(d)?);
    Some((l, n.deg() - d.deg(), a.into_iter().zip(b).skip(1).map(|(a, b)| a - b).collect()))
}

/// $b(k)^{e(k)}$（$b$ は有理関数、$e$ は多項式）
fn power(b: &Term, e: &Term, k: &str) -> Option<Part> {
    let (n, d) = poly::to_rational(b, k)?;
    let (en, ed) = poly::to_rational(e, k)?;
    if ed.deg() != 0 || n.is_zero() {
        return None;
    }
    let e = en.scale(&(Rat::ONE / lead(&ed)?));
    let top = e.deg();
    if top < 1 {
        return None;
    }
    let (l, deg, g) = expansion(&n, &d, top as usize)?;
    let mut out = Part::one();
    if num::sign(&l) < 0 {
        // (−1)^{e(k)}: 1 次で係数が整数のときだけ
        let (a, b0) = (whole(&coefficient(&e, 1))?, whole(&coefficient(&e, 0))?);
        if top != 1 {
            return None;
        }
        let _ = b0;
        out.turn = wrap(a as f64 * 0.5);
    }
    let l = l.abs();
    if top >= 2 && (deg != 0 || l != Rat::ONE) {
        return None;
    }
    // e(k)(ln L + deg·ln k + g₁/k + g₂/k² + …) の k の係数と、k² 以上の係数（0 のときだけ）
    let at = |r: i64| (1..=top).filter(|i| i - r >= 1).fold(Rat::ZERO, |s, i| s + coefficient(&e, i) * &g[(i - r) as usize - 1]);
    if (2..top).any(|r| num::sign(&at(r)) != 0) {
        return None;
    }
    let mut mags = vec![pow(Term::Atom(Atom::E), Term::Num(at(1)))];
    if top == 1 {
        let (a, b0) = (coefficient(&e, 1), coefficient(&e, 0));
        mags.push(pow(Term::Num(l), Term::Num(a.clone())));
        // k^{ak} = (k!)^a e^{ak} k^{−a/2} …
        let grow = of_int(deg) * &a;
        mags.push(pow(Term::Atom(Atom::E), Term::Num(grow.clone())));
        out.p = of_int(deg) * b0 - &grow * rat(1, 2);
        out.s = grow;
    }
    out.mag = mul(mags);
    Some(out)
}

/// $k\to\infty$ で 0 に近づく有理関数の減り方 $k^{-r}$ の $-r$（0 に近づかなければ None）
fn shrink(t: &Term, k: &str) -> Option<i64> {
    let (n, d) = poly::to_rational(t, k)?;
    (!n.is_zero() && n.deg() < d.deg()).then(|| n.deg() - d.deg())
}

/// 係数を、同じ速さで増える部分に分ける（分けられなければ None）。`given` は、式で書けない項（漸化式の数列）の部分
pub fn parts(t: &Term, k: &str, given: &dyn Fn(&Term) -> Option<Vec<Part>>) -> Option<Vec<Part>> {
    // 式の形で分けられなければ、k → ∞ の展開の先頭から（検算 q11）
    by_shape(t, k, given).or_else(|| super::growth_parts::more(t, k, &|t| parts(t, k, given)))
}

/// 式の形だけで分ける
fn by_shape(t: &Term, k: &str, given: &dyn Fn(&Term) -> Option<Vec<Part>>) -> Option<Vec<Part>> {
    if t.is_zero() {
        return Some(Vec::new());
    }
    if let Some(v) = given(t) {
        return Some(v);
    }
    if !has(t, k) {
        return complex(t).filter(|v| v.norm() > 0.0).map(|_| vec![Part::one()]);
    }
    let single = |p: Part| Some(vec![p]);
    if let Some((n, d)) = poly::to_rational(t, k) {
        return if n.is_zero() { Some(Vec::new()) } else { single(Part { p: of_int(n.deg() - d.deg()), ..Part::one() }) };
    }
    if linear_in(t, k).is_some_and(|(a, _)| complex(&a).is_some_and(|v| v.norm() > 0.0)) {
        return single(Part { p: Rat::ONE, ..Part::one() });
    }
    let product = |a: &[Part], b: &[Part]| -> Option<Vec<Part>> {
        if a.len() * b.len() > MOST {
            return None;
        }
        merged(a.iter().flat_map(|x| b.iter().map(move |y| x.times(y))).collect())
    };
    match t {
        Term::Mul(v) => v.iter().try_fold(vec![Part::one()], |out, f| product(&out, &parts(f, k, given)?)),
        Term::Add(v) => {
            let mut all = Vec::new();
            for a in v {
                all.extend(parts(a, k, given)?);
            }
            merged(all)
        }
        Term::Pow(b, e) if !has(e, k) => {
            let e = e.as_rat()?;
            let inner = parts(b, k, given)?;
            match (whole(e), inner.as_slice()) {
                (n, [one]) => {
                    if n.is_none() && one.turn != 0.0 {
                        return None;
                    }
                    let q = &of_int(one.q) * e;
                    let q = whole(&q)?;
                    single(Part { mag: pow(one.mag.clone(), Term::Num(e.clone())), turn: wrap(one.turn * e.to_f64().value()), s: &one.s * e, p: &one.p * e, q })
                }
                (Some(n @ 1..=6), many) => (0..n).try_fold(vec![Part::one()], |out, _| product(&out, many)),
                _ => None,
            }
        }
        // α^{ak+b}
        Term::Pow(b, e) if !has(b, k) => {
            if let Some((a, b0)) = linear_in(e, k) {
                let base = pow((**b).clone(), a);
                complex(&pow((**b).clone(), b0)).filter(|v| v.norm() > 0.0)?;
                let (mag, turn) = polar(&base)?;
                return single(Part { mag, turn, ..Part::one() });
            }
            // e^{1/k}・2^{k/(k+1)} は、決まった数に近づく
            let (n, d) = poly::to_rational(e, k)?;
            (n.deg() <= d.deg() && real(b)? > 0.0).then(|| vec![Part::one()])
        }
        Term::Pow(b, e) => single(power(b, e, k)?),
        // C(a, b) = Γ(a+1)/(Γ(b+1)Γ(a−b+1))
        Term::Fn(Func::NCr, args) if args.len() == 2 => {
            let gamma = |t: Term| super::term::call(Func::Gamma, vec![add(vec![t, Term::one()])]);
            let less = add(vec![args[0].clone(), neg(args[1].clone())]);
            parts(&mul(vec![gamma(args[0].clone()), pow(gamma(args[1].clone()), Term::int(-1)), pow(gamma(less), Term::int(-1))]), k, given)
        }
        Term::Fn(f, args) => {
            let [arg] = args.as_slice() else { return None };
            match f {
                Func::Gamma => {
                    let (a, b) = linear_in(arg, k)?;
                    let (a, b) = (a.as_rat()?.clone(), b.as_rat()?.clone());
                    if num::sign(&a) <= 0 {
                        return None;
                    }
                    // Γ(ak + b) ≈ (k!)^a a^{ak} k^{b − ½ − a/2}（√(2π) などの定数倍を除く）
                    let p = b - rat(1, 2) - &a * rat(1, 2);
                    single(Part { mag: pow(Term::Num(a.clone()), Term::Num(a.clone())), s: a, p, ..Part::one() })
                }
                Func::Abs => match parts(arg, k, given)?.as_slice() {
                    [one] => single(Part { turn: 0.0, ..one.clone() }),
                    _ => None,
                },
                Func::Ln | Func::Digamma => {
                    let (n, d) = poly::to_rational(arg, k)?;
                    if n.is_zero() {
                        return None;
                    }
                    let l = lead(&n)? / lead(&d)?;
                    if n.deg() > d.deg() && num::sign(&l) > 0 {
                        return single(Part { q: 1, ..Part::one() });
                    }
                    // ln(1 + 1/k) ≈ 1/k
                    let less = n.scale(&lead(&d)?).add(&d.scale(&-lead(&n)?));
                    (*f == Func::Ln && n.deg() == d.deg() && l == Rat::ONE && !less.is_zero())
                        .then(|| vec![Part { p: of_int(less.deg() - d.deg()), ..Part::one() }])
                }
                Func::Sin | Func::Tan | Func::Atan | Func::Sinh | Func::Tanh | Func::Asinh if shrink(arg, k).is_some() => single(Part { p: of_int(shrink(arg, k)?), ..Part::one() }),
                Func::Cos | Func::Cosh if shrink(arg, k).is_some() => single(Part::one()),
                // sin(βk + γ) = (e^{i(βk+γ)} − e^{−i(βk+γ)})/2i
                Func::Sin | Func::Cos => {
                    let (b, c) = linear_in(arg, k)?;
                    real(&c)?;
                    let turn = match div(b.clone(), Term::Atom(Atom::Pi)).as_rat() {
                        Some(q) => (q * rat(1, 2)).to_f64().value(),
                        None => real(&b)? / std::f64::consts::TAU,
                    };
                    merged([turn, -turn].map(|t| Part { turn: wrap(t), ..Part::one() }).to_vec())
                }
                _ => None,
            }
        }
        _ => None,
    }
}

/// 同じ $\alpha$ の部分は、いちばん大きいものだけにする。同じ大きさなら打ち消し合うかもしれないので None
pub(super) fn merged(all: Vec<Part>) -> Option<Vec<Part>> {
    if all.len() > MOST {
        return None;
    }
    let mut out: Vec<(Part, (f64, f64, f64, i64))> = Vec::new();
    for part in all {
        let size = part.size()?;
        let close = |a: f64, b: f64| (a - b).abs() <= SAME * a.abs().max(b.abs()).max(1.0);
        let twin = out.iter().position(|(o, z)| close(z.0, size.0) && close(z.1, size.1) && wrap(o.turn - part.turn) == 0.0);
        match twin {
            None => out.push((part, size)),
            Some(j) => {
                let z = out[j].1;
                if (z.2, z.3) == (size.2, size.3) {
                    return None;
                }
                if (size.2, size.3) > (z.2, z.3) {
                    out[j] = (part, size);
                }
            }
        }
    }
    Some(out.into_iter().map(|o| o.0).collect())
}

/// 次の項との比が $k$ の有理関数の数列 $a_k=\rho(k)a_{k-1}$ の部分
pub fn of_ratio(ratio: &Term, k: &str) -> Option<Part> {
    let (n, d) = poly::to_rational(ratio, k)?;
    if n.is_zero() {
        return None;
    }
    let (l, deg, g) = expansion(&n, &d, 1)?;
    let turn = if num::sign(&l) < 0 { 0.5 } else { 0.0 };
    Some(Part { mag: Term::Num(l.abs()), turn, s: of_int(deg), p: g[0].clone(), q: 0 })
}

/// 項の番号と指数の関係
#[derive(Debug, Clone, PartialEq)]
pub enum Shape {
    /// $(z-a)^{mk+j}$
    Steps { m: i64, j: i64 },
    /// $(z-a)^{e(k)}$（$e$ は 2 次以上の多項式か階乗）
    Gaps(Term),
}

/// 半径
#[derive(Debug, Clone, PartialEq)]
pub enum Radius {
    Zero,
    /// 式（分かれば）と値
    At(Option<Term>, f64),
    Infinite,
}

/// 周の上
#[derive(Debug, Clone, PartialEq)]
pub enum Edge {
    /// すべての点で収束（絶対収束）
    All,
    /// すべての点で発散（項が 0 に近づかない）
    Nowhere,
    /// この向き（θ ÷ 2π）の点だけ発散して、ほかは収束
    Except(Vec<f64>),
    /// 点によって、決まる所と決まらない所がある（[`Circle::judge`]）
    Partly,
    /// 分からない
    Unknown,
}

/// 点での答え
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Verdict {
    Converges,
    Diverges,
    Unknown,
}

/// べき級数の収束円
#[derive(Debug, Clone)]
pub struct Circle {
    pub center: Term,
    pub shape: Shape,
    /// $z-a$ に掛かる数の偏角 ÷ 2π（$(iz)^k$ の i）は `parts` に入れてある。[`Shape::Gaps`] では、ここに分けておく
    slant: f64,
    pub radius: Radius,
    pub edge: Edge,
    /// 証明のある答えか（偽なら、数の並びから見た）
    pub proven: bool,
    /// 周の上で効く部分
    top: Vec<Part>,
}

/// $\frac{x-\text{点}}{}$: $x$ の 1 次式なら（係数, 中心）
fn line(b: &Term, k: &str, x: &str) -> Option<(Term, Term)> {
    let (a, c) = linear_in(b, x)?;
    if a.is_zero() || has(&a, k) || has(&c, k) {
        return None;
    }
    Some((a.clone(), div(neg(c), a)))
}

/// 項を、中心・指数の形・$x$ の無い係数に分けたもの
#[derive(Debug, Clone)]
pub struct Split {
    pub center: Term,
    pub shape: Shape,
    /// [`Shape::Gaps`] の底の係数（$(2z)^{k^2}$ の 2）
    pub scale: Term,
    pub coefficient: Term,
}

/// 項 `t` を分ける（$x$ が $(x-a)$ のべきとしてだけ出るとき）
pub fn split(t: &Term, k: &str, x: &str) -> Option<Split> {
    let factors: Vec<Term> = match t {
        Term::Mul(v) => v.clone(),
        other => vec![other.clone()],
    };
    let mut center: Option<Term> = None;
    let (mut m, mut j, mut gaps, mut scale) = (Rat::ZERO, Rat::ZERO, None, Term::one());
    let mut rest = Vec::new();
    for f in &factors {
        if !has(f, x) {
            rest.push(f.clone());
            continue;
        }
        let one = Term::one();
        let (b, e) = match f {
            Term::Pow(b, e) => (&**b, &**e),
            other => (other, &one),
        };
        if has(e, x) {
            return None;
        }
        let (a, c) = match line(b, k, x) {
            Some(v) => v,
            // (kx)^k・(x²−2x+1)^k: 底を、x の 1 次式のべきと数に分ける
            None => {
                let (inner, power) = monomial(b, k, x)?;
                let (a, c) = line(&inner, k, x)?;
                let e = mul(vec![e.clone(), Term::int(power.1)]);
                let (em, ej) = linear_in(&e, k)?;
                match &center {
                    Some(old) if !add(vec![old.clone(), neg(c.clone())]).is_zero() => return None,
                    _ => center = Some(c),
                }
                rest.push(pow(mul(vec![pow(a, Term::int(power.1)), power.0]), div(e, Term::int(power.1))));
                m += em.as_rat()?;
                j += ej.as_rat()?;
                continue;
            }
        };
        match &center {
            Some(old) if !add(vec![old.clone(), neg(c.clone())]).is_zero() => return None,
            _ => center = Some(c),
        }
        match linear_in(e, k) {
            Some((em, ej)) => {
                m += em.as_rat()?;
                j += ej.as_rat()?;
                rest.push(pow(a, e.clone()));
            }
            None if gaps.is_none() && jumps(e, k) => {
                scale = a;
                gaps = Some(e.clone());
            }
            None => return None,
        }
    }
    // (3x)^{k²} は 3^{k²} x^{k²} にまとまっている: 同じ指数の数は、底に戻す
    if let Some(e) = &gaps {
        rest.retain(|f| match f {
            Term::Pow(b, g) if **g == *e && !has(b, k) => {
                scale = mul(vec![scale.clone(), (**b).clone()]);
                false
            }
            _ => true,
        });
    }
    let shape = match gaps {
        Some(e) if num::sign(&m) == 0 => Shape::Gaps(add(vec![e, Term::Num(j)])),
        Some(_) => return None,
        None => Shape::Steps { m: whole(&m)?, j: whole(&j)? },
    };
    if matches!(shape, Shape::Steps { m: 0, .. }) {
        return None;
    }
    Some(Split { center: center?, shape, scale, coefficient: mul(rest) })
}

/// $c\cdot u^n$（$u$ は $x$ の 1 次式。$n\ge1$）の形なら ($u$, ($c$, $n$))
fn monomial(b: &Term, k: &str, x: &str) -> Option<(Term, (Term, i64))> {
    if let Term::Mul(v) = b {
        let (with, without): (Vec<Term>, Vec<Term>) = v.iter().cloned().partition(|f| has(f, x));
        let [one] = with.as_slice() else { return None };
        let (u, (c, n)) = if line(one, k, x).is_some() { (one.clone(), (Term::one(), 1)) } else { monomial(one, k, x)? };
        return Some((u, (mul([without, vec![c]].concat()), n)));
    }
    if let Term::Pow(u, e) = b {
        line(u, k, x)?;
        return Some(((**u).clone(), (Term::one(), whole(e.as_rat()?)?)));
    }
    // 展開した (x − a)^n
    let p = poly::to_poly(b, x)?;
    let n = p.deg();
    if n < 2 {
        return None;
    }
    let top = lead(&p)?;
    let a = -coefficient(&p, n - 1) / (&top * of_int(n));
    (Poly::new(vec![-a.clone(), Rat::ONE]).pow(n as u32).scale(&top).0 == p.0)
        .then(|| (add(vec![Term::Sym(x.into()), Term::Num(-a)]), (Term::Num(top), n)))
}

/// 指数 $e(k)$ が、2 次以上で増える整数の列か
fn jumps(e: &Term, k: &str) -> bool {
    match poly::to_rational(e, k) {
        Some((n, d)) => d.deg() == 0 && n.deg() >= 2 && lead(&n).zip(lead(&d)).is_some_and(|(a, b)| num::sign(&(a / b)) > 0),
        None => matches!(e, Term::Fn(Func::Gamma, a) if a.len() == 1 && linear_in(&a[0], k).is_some_and(|(m, _)| m.as_rat().is_some_and(|m| num::sign(m) > 0))),
    }
}

/// $x$ の入る絶対値 $\lvert c(x-a)^k\rvert$ を外した式と、外したか
pub fn without_abs(t: &Term, x: &str) -> (Term, bool) {
    match t {
        Term::Fn(Func::Abs, v) if v.len() == 1 && has(&v[0], x) => (v[0].clone(), true),
        Term::Pow(b, e) => {
            let (b, out) = without_abs(b, x);
            (pow(b, (**e).clone()), out)
        }
        Term::Mul(v) => {
            let all: Vec<(Term, bool)> = v.iter().map(|f| without_abs(f, x)).collect();
            let out = all.iter().any(|f| f.1);
            (mul(all.into_iter().map(|f| f.0).collect()), out)
        }
        t => (t.clone(), false),
    }
}

impl Circle {
    /// 項の大きさだけの級数 $\sum\lvert c_k\rvert\lvert z-a\rvert^k$ の答え: 打ち消し合いが無いので、周の上は全部で収束か、全部で発散
    pub fn absolute(self) -> Option<Circle> {
        let one = self.top.len() <= 1;
        let edge = match self.edge {
            Edge::Except(_) | Edge::Partly => Edge::Nowhere,
            e => e,
        };
        one.then(|| Circle { edge, ..self })
    }

    /// 分けた項と、係数の部分から
    pub fn of(split: &Split, parts: Vec<Part>) -> Option<Circle> {
        let sizes: Vec<(f64, f64, f64, i64)> = parts.iter().map(Part::size).collect::<Option<_>>()?;
        let new = |radius: Radius, edge: Edge, top: Vec<Part>, slant: f64| Circle { center: split.center.clone(), shape: split.shape.clone(), slant, radius, edge, proven: true, top };
        if parts.is_empty() {
            return Some(new(Radius::Infinite, Edge::Unknown, parts, 0.0));
        }
        if let Shape::Gaps(_) = split.shape {
            // 係数の速さは、指数の飛び方に負ける: 半径は 1 ÷ |底の係数|
            let [one] = parts.as_slice() else { return None };
            let (mag, slant) = polar(&split.scale)?;
            let radius = pow(mag, Term::int(-1));
            let value = real(&radius)?;
            let (s, size) = (num::sign(&one.s), sizes[0].1);
            let big = s > 0 || s == 0 && (size > 1.0 + SAME || (size - 1.0).abs() <= SAME && !one.fades());
            let small = s < 0 || s == 0 && (size < 1.0 - SAME || (size - 1.0).abs() <= SAME && one.summable());
            let edge = if big { Edge::Nowhere } else if small { Edge::All } else { Edge::Partly };
            return Some(new(Radius::At(Some(radius), value), edge, parts, slant));
        }
        let Shape::Steps { m, .. } = split.shape else { return None };
        // いちばん大きい部分（同じ大きさは全部）
        let s = sizes.iter().map(|z| z.0).fold(f64::NEG_INFINITY, f64::max);
        if s != 0.0 {
            return Some(new(if (s > 0.0) == (m > 0) { Radius::Zero } else { Radius::Infinite }, Edge::Unknown, Vec::new(), 0.0));
        }
        let largest = sizes.iter().filter(|z| z.0 == 0.0).map(|z| z.1).fold(0.0, f64::max);
        let top: Vec<Part> = parts.iter().zip(&sizes).filter(|(_, z)| z.0 == 0.0 && z.1 >= largest * (1.0 - SAME)).map(|(p, _)| p.clone()).collect();
        let radius = pow(top.first()?.mag.clone(), Term::rat(-1, m.unsigned_abs())).clone();
        let radius = if m > 0 { radius } else { pow(radius, Term::int(-1)) };
        let value = real(&radius)?;
        let edge = if top.iter().any(|p| !p.fades()) {
            Edge::Nowhere
        } else {
            let mut out: Vec<f64> = top.iter().filter(|p| !p.summable()).flat_map(|p| (0..m.abs()).map(move |i| wrap((i as f64 - p.turn) / m as f64))).collect();
            out.sort_by(f64::total_cmp);
            out.dedup_by(|a, b| (*a - *b).abs() < SAME);
            if out.is_empty() { Edge::All } else { Edge::Except(out) }
        };
        Some(new(Radius::At(Some(radius), value), edge, top, 0.0))
    }

    /// 数の並び `ln|c_k|`（`(k, 値)`。0 の項は除く）から見積もる。証明の無い答え
    pub fn seen(split: &Split, logs: &[(f64, f64)]) -> Option<Circle> {
        let Shape::Steps { m, .. } = split.shape else { return None };
        let (slope, p) = trend(logs)?;
        let value = (-slope / m as f64).exp();
        let edge = if p > -0.05 { Edge::Nowhere } else if p < -1.1 { Edge::All } else { Edge::Unknown };
        Some(Circle { center: split.center.clone(), shape: split.shape.clone(), slant: 0.0, radius: Radius::At(None, value), edge, proven: false, top: Vec::new() })
    }

    /// 円の内側で収束するか（$(z-a)^{-k}$ の級数は外側）
    pub fn inside(&self) -> bool {
        !matches!(self.shape, Shape::Steps { m, .. } if m < 0)
    }

    /// 半径の値（0・∞ も）
    pub fn value(&self) -> f64 {
        match self.radius {
            Radius::Zero => 0.0,
            Radius::Infinite => f64::INFINITY,
            Radius::At(_, v) => v,
        }
    }

    /// 周の上の、向き `turn`（θ ÷ 2π）の点での答えと、そのわけ
    pub fn judge(&self, turn: f64) -> (Verdict, &'static str) {
        let turn = wrap(turn);
        match &self.edge {
            Edge::All => (Verdict::Converges, if self.proven { "項の大きさの和が収束します（絶対収束）" } else { "数値で見ると、項の大きさの和が収束します（証明はしていません）" }),
            Edge::Nowhere => (Verdict::Diverges, if self.proven { "項が 0 に近づきません" } else { "数値で見ると、項が 0 に近づきません（証明はしていません）" }),
            Edge::Except(out) => {
                let near = out.iter().any(|t| {
                    let d = (t - turn).abs();
                    d.min(1.0 - d) < 1e-9
                });
                if near { (Verdict::Diverges, "項の向きがそろうので、調和級数と同じように増え続けます") } else { (Verdict::Converges, "項の向きが回って打ち消し合います（ディリクレの判定法）") }
            }
            Edge::Partly => self.periodic(turn).map_or((Verdict::Unknown, "項は 0 に近づきますが、偏角が周期的でないので、証明できませんでした"), |zero| {
                if zero { (Verdict::Converges, "項の向きが周期でくり返し、1 周期の和が 0 です") } else { (Verdict::Diverges, "項の向きが周期でくり返し、1 周期の和が 0 になりません") }
            }),
            Edge::Unknown => (Verdict::Unknown, "項の並びからは決められませんでした"),
        }
    }

    /// $\theta$ が $2\pi$ の有理数倍のとき、$\omega^{e(k)}\alpha^k$ が周期でくり返す 1 周期の和が 0 か
    fn periodic(&self, turn: f64) -> Option<bool> {
        let Shape::Gaps(e) = &self.shape else { return None };
        let [part] = self.top.as_slice() else { return None };
        let denominator = |t: f64| (1..=DENOMINATORS).find(|r| (t * *r as f64 - (t * *r as f64).round()).abs() < 1e-10 * *r as f64);
        let base = turn + self.slant;
        let (r, w) = (denominator(base)?, denominator(part.turn)?);
        let step = (base * r as f64).round() as i64;
        // e(k) を r で割った余りは、多項式なら周期 r × 分母、階乗なら k ≥ r で 0
        let (period, from) = match poly::to_rational(e, "#k") {
            Some((_, d)) => (r * whole(&lead(&d)?.abs())?.max(1), 0),
            None => (1, r + 2),
        };
        let period = num_integer_lcm(period, w)?;
        let mut sum = C::new(0.0, 0.0);
        for k in from..from + period {
            let left = residue(e, k, r)?;
            let at = (step * left).rem_euclid(r) as f64 / r as f64 + part.turn * k as f64;
            sum += C::from_polar(1.0, std::f64::consts::TAU * at);
        }
        Some(sum.norm() < 1e-9 * period as f64)
    }
}

fn num_integer_lcm(a: i64, b: i64) -> Option<i64> {
    let l = num::lcm(&Int::from(a), &Int::from(b));
    i64::try_from(&l).ok().filter(|l| *l <= 200_000)
}

/// 指数 $e(k)$（番号の文字は `#k`）を $r$ で割った余り
fn residue(e: &Term, k: i64, r: i64) -> Option<i64> {
    let modulus = Int::from(r);
    match poly::to_rational(e, "#k") {
        Some((n, d)) => {
            let at = of_int(k);
            let v = num::as_int(&(n.eval(&at) / d.eval(&at)))?;
            i64::try_from(&num::modulo(&v, &modulus)).ok()
        }
        // 階乗は、k が r 以上なら r の倍数（足した数だけが残る）
        None => {
            let parts = match e {
                Term::Add(v) => v.clone(),
                other => vec![other.clone()],
            };
            parts.iter().try_fold(0i64, |s, t| match t {
                Term::Num(q) => Some((s + whole(q)?).rem_euclid(r)),
                Term::Fn(Func::Gamma, a) => {
                    let (m, b) = linear_in(&a[0], "#k")?;
                    let top = m.as_rat()? * of_int(k) + b.as_rat()?;
                    (whole(&top)? > r).then_some(s)
                }
                _ => None,
            })
        }
    }
}

/// `ln|c_k|` の並びを $\lambda k+p\ln k+c$ に当てはめる（区切りごとの最大。4 つ目の区切りで確かめる）: ($\lambda$, $p$)
fn trend(logs: &[(f64, f64)]) -> Option<(f64, f64)> {
    let last = logs.last()?.0;
    if last < 64.0 {
        return None;
    }
    let mut tops = Vec::new();
    for i in 0..4 {
        let (lo, hi) = (last / 2f64.powi(i + 1), last / 2f64.powi(i));
        tops.push(logs.iter().filter(|p| p.0 > lo && p.0 <= hi).copied().max_by(|a, b| (a.1 - slope_guess(logs) * a.0).total_cmp(&(b.1 - slope_guess(logs) * b.0)))?);
    }
    let fit = |a: (f64, f64), b: (f64, f64), c: (f64, f64)| -> Option<(f64, f64)> {
        let (x1, y1, z1) = (a.0 - b.0, (a.0 / b.0).ln(), a.1 - b.1);
        let (x2, y2, z2) = (b.0 - c.0, (b.0 / c.0).ln(), b.1 - c.1);
        let det = x1 * y2 - x2 * y1;
        (det.abs() > 1e-9).then(|| ((z1 * y2 - z2 * y1) / det, (x1 * z2 - x2 * z1) / det))
    };
    let (a, b) = (fit(tops[0], tops[1], tops[2])?, fit(tops[1], tops[2], tops[3])?);
    let steady = (a.0 - b.0).abs() < 0.02 && (a.1 - b.1).abs() < 0.25;
    let slope = if a.0.abs() < 1e-3 { 0.0 } else { a.0 };
    steady.then_some((slope, a.1))
}

fn slope_guess(logs: &[(f64, f64)]) -> f64 {
    let (a, b) = (logs[logs.len() / 2], logs[logs.len() - 1]);
    if b.0 > a.0 { (b.1 - a.1) / (b.0 - a.0) } else { 0.0 }
}

/// 項の式から（番号の文字は `k`、変数は `x`）。`given` は、式で書けない項の部分
pub fn circle(t: &Term, k: &str, x: &str, given: &dyn Fn(&Term) -> Option<Vec<Part>>) -> Option<(Split, Option<Circle>)> {
    // 番号の文字を決まった名前にする（[`Circle::judge`] が後で使う）
    let t = super::diff::subst(t, k, &Term::Sym("#k".into()));
    let pieces: Vec<Term> = match &t {
        Term::Add(v) => v.clone(),
        other => vec![other.clone()],
    };
    let mut whole: Option<Split> = None;
    let mut all: Option<Vec<Part>> = Some(Vec::new());
    for piece in &pieces {
        let s = split(piece, "#k", x)?;
        let more = parts(&s.coefficient, "#k", given);
        all = all.zip(more).map(|(a, b)| [a, b].concat());
        whole = Some(match whole {
            None => s,
            Some(w) => {
                let same = add(vec![w.center.clone(), neg(s.center.clone())]).is_zero() && matches!((&w.shape, &s.shape), (Shape::Steps { m: a, .. }, Shape::Steps { m: b, .. }) if a == b);
                if !same {
                    return None;
                }
                w
            }
        });
    }
    let whole = whole?;
    let found = all.and_then(merged).and_then(|p| Circle::of(&whole, p));
    Some((whole, found))
}

/// 文字を使うか
pub fn uses(t: &Term, x: &str) -> bool {
    has(t, x)
}

/// $\limsup\lvert c_k\rvert^{1/k}$
pub fn root(parts: &[Part]) -> Option<f64> {
    let mut out = 0.0f64;
    for p in parts {
        out = out.max(match num::sign(&p.s) {
            0 => real(&p.mag)?,
            s => if s > 0 { f64::INFINITY } else { 0.0 },
        });
    }
    Some(out)
}

/// 変数の無い級数 $\sum_kc_k$ が収束するか。`parts` は [`parts`] の答え
pub fn settles(parts: &[Part]) -> Option<bool> {
    let mut all = true;
    for p in parts {
        let (s, size) = (num::sign(&p.s), real(&p.mag)?);
        let edge = s == 0 && (size - 1.0).abs() <= SAME;
        all &= s < 0 || s == 0 && size < 1.0 - SAME || edge && if p.turn == 0.0 { p.summable() } else { p.fades() };
    }
    Some(all)
}

/// 数の文: 分母の小さい分数・整数の平方根・e の分数倍はそのまま、ほかは小数
pub fn number(v: f64) -> String {
    let near = |x: f64| (1..=12).find(|q| x != 0.0 && (x * *q as f64 - (x * *q as f64).round()).abs() < 1e-11 * (x * *q as f64).abs() && (x * *q as f64).abs() < 100.0);
    let e = std::f64::consts::E;
    if near(v).is_none() && v.is_finite() {
        for (x, up) in [(v / e, true), (v * e, false)] {
            if let Some(q) = near(x) {
                let n = (x * q as f64).round();
                let times = |n: f64| if n.abs() == 1.0 { String::new() } else { crate::critical::num_text(n.abs()) };
                let sign = if n < 0.0 { "−" } else { "" };
                return match (up, q) {
                    (true, 1) => format!("{sign}{}e", times(n)),
                    (true, q) => format!("{sign}{}e/{q}", times(n)),
                    (false, 1) => format!("{sign}{}/e", crate::critical::num_text(n.abs())),
                    (false, q) => format!("{sign}{}/({q}e)", crate::critical::num_text(n.abs())),
                };
            }
        }
    }
    super::power_series::number(v)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn read(text: &str) -> Circle {
        let e = crate::parser::parse(text).unwrap();
        let params = crate::eval::Params::new();
        let defs = crate::expand::current_defs();
        let mut c = super::super::convert::Converter::new(&defs, &params);
        let vars = ["k", "x"].map(|v| (v.to_string(), Term::Sym(v.to_string()))).to_vec();
        let t = c.term_with(vars, &e).unwrap();
        circle(&t, "k", "x", &|_| None).unwrap_or_else(|| panic!("{text}: 分けられない {t:?}")).1.unwrap_or_else(|| panic!("{text}: 部分に分けられない {t:?}"))
    }

    /// 半径と周の上（手計算）
    #[test]
    fn radius_and_edge() {
        let e = std::f64::consts::E;
        for (text, r, edge) in [
            ("x^k", 1.0, Edge::Nowhere),
            ("x^k/k", 1.0, Edge::Except(vec![0.0])),
            ("x^k/k^2", 1.0, Edge::All),
            ("(-1)^k*x^k/k", 1.0, Edge::Except(vec![0.5])),
            ("k*x^k/2^k", 2.0, Edge::Nowhere),
            ("(x-3)^k/(2^k*sqrt(k))", 2.0, Edge::Except(vec![0.0])),
            // x² = −1 の 2 点
            ("(-1)^k*x^(2k)/k", 1.0, Edge::Except(vec![0.25, 0.75])),
            ("x^(3k+1)/(8^k*(3k+1))", 2.0, Edge::Except(vec![0.0, 1.0 / 3.0, 2.0 / 3.0])),
            // n!/nⁿ ≈ √(2πn) e⁻ⁿ
            ("k!/k^k*x^k", e, Edge::Nowhere),
            ("(1+1/k)^(k^2)*x^k", 1.0 / e, Edge::Nowhere),
            // C(2k, k) ≈ 4ᵏ/√(πk)
            ("(2k)!/(k!)^2*x^k", 0.25, Edge::Except(vec![0.0])),
            ("x^k/(k*ln(k)^2)", 1.0, Edge::All),
            ("x^k/(k*ln(k))", 1.0, Edge::Except(vec![0.0])),
            ("x^k/ln(k)", 1.0, Edge::Except(vec![0.0])),
            ("ln(k)*x^k/k^2", 1.0, Edge::All),
            // 大きいほうの 3ᵏ だけが効く
            ("(2^k+3^k)*x^k", 1.0 / 3.0, Edge::Nowhere),
            ("(1+(-1)^k)/k*x^k", 1.0, Edge::Except(vec![0.0, 0.5])),
            ("ln(1+1/k)*x^k", 1.0, Edge::Except(vec![0.0])),
            // 逆べき: 外側
            ("2^k*x^(-k)/k", 2.0, Edge::Except(vec![0.0])),
        ] {
            let c = read(text);
            assert!((c.value() - r).abs() < 1e-12, "{text}: {}", c.value());
            match (&c.edge, &edge) {
                (Edge::Except(a), Edge::Except(b)) => assert!(a.len() == b.len() && a.iter().zip(b).all(|(a, b)| (a - b).abs() < 1e-12), "{text}: {a:?}"),
                (a, b) => assert_eq!(a, b, "{text}"),
            }
            assert!(c.proven);
        }
        assert_eq!(read("x^k/k!").radius, Radius::Infinite);
        assert_eq!(read("k!*x^k").radius, Radius::Zero);
        assert_eq!(read("k^k*(x-1)^k").radius, Radius::Zero);
        assert!(!read("x^(-k)").inside());
    }

    /// sin k / k: 周の上で、z = e^{±i} だけ発散
    #[test]
    fn oscillating_coefficients() {
        let c = read("sin(k)/k*x^k");
        let one = 1.0 / std::f64::consts::TAU;
        assert_eq!(c.value(), 1.0);
        assert_eq!(c.judge(one).0, Verdict::Diverges);
        assert_eq!(c.judge(-one).0, Verdict::Diverges);
        assert_eq!(c.judge(0.0).0, Verdict::Converges);
        assert_eq!(read("sin(k)*x^k").edge, Edge::Nowhere);
    }

    /// 番号の飛ぶ級数: 有理数倍の角は 1 周期の和、ほかは確かめられない
    #[test]
    fn gaps() {
        use Verdict::*;
        let c = read("x^(k^2)/k");
        assert_eq!((c.value(), c.edge.clone()), (1.0, Edge::Partly));
        // (−1)^{k²} = (−1)^k。i^{k²} は i, 1, i, 1, …
        for (turn, want) in [(0.0, Diverges), (0.5, Converges), (0.25, Diverges), (1.0 / 3.0, Diverges), (1.0 / std::f64::consts::TAU, Unknown)] {
            assert_eq!(c.judge(turn).0, want, "{turn}");
        }
        // z^{k!} は、1 のべき根では途中から 1
        let f = read("x^(k!)/k");
        assert_eq!([0.0, 0.5, 0.2, 0.123_456_789_1].map(|t| f.judge(t).0), [Diverges, Diverges, Diverges, Unknown]);
        assert_eq!(read("x^(k^2)").edge, Edge::Nowhere);
        assert_eq!(read("x^(2^1*k^2)/k^2").edge, Edge::All);
        assert_eq!(read("(3x)^(k^2)/k").value(), 1.0 / 3.0);
        // 交代: 1 で収束
        assert_eq!(read("(-1)^k*x^(k^2)/k").judge(0.0).0, Converges);
        assert_eq!(read("(-1)^k*x^(k^2)/k").judge(0.5).0, Diverges);
    }

    /// 比が有理関数の数列と、数の並びからの見積もり
    #[test]
    fn ratios_and_trends() {
        let k = || Term::Sym("#k".into());
        // a_k = (2k−1)/(2k) a_{k−1}: C(2k,k)/4ᵏ ≈ k^{−1/2}
        let r = div(add(vec![mul(vec![Term::int(2), k()]), Term::int(-1)]), mul(vec![Term::int(2), k()]));
        assert_eq!(of_ratio(&r, "#k").unwrap().p, rat(-1, 2));
        assert_eq!(of_ratio(&div(Term::one(), k()), "#k").unwrap().s, of_int(-1));
        let logs: Vec<(f64, f64)> = (1..=2048).map(f64::from).map(|k| (k, k * 0.5 - 2.0 * k.ln())).collect();
        let (slope, p) = trend(&logs).unwrap();
        assert!((slope - 0.5).abs() < 1e-9 && (p + 2.0).abs() < 1e-6, "{slope} {p}");
    }

    #[test]
    fn numbers_in_words() {
        let e = std::f64::consts::E;
        assert_eq!([e, 1.0 / e, e / 2.0, 0.25, 2f64.sqrt(), 0.0, 3.0].map(number), ["e", "1/e", "e/2", "1/4", "√2", "0", "3"]);
    }
}
