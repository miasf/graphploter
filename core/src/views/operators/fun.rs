//! 多項式・関数の作用素: 微分・$x$ を掛ける・$p(\alpha x+\beta)$・$0$ からの積分と、その和と積。
//!
//! 決まっていない $p$ の式は $\sum c\,x^ip^{(j)}(\alpha x+\beta)$ の形で持つ（$j<0$ は $0$ からの積分を $-j$ 回）。この形は、微分・積分・代入・
//! 多項式の掛け算で閉じていて、**1 通り**（$p=e^{sx}$ を入れると、番号の違う項は $x$ と $s$ の独立な式になる）。
//! だから、差の項が全部消えたときが、どの多項式でも等しいとき。$x^k$ に掛けた最高次の係数を $k$ の式で出せるので（[`super::coef`]）、
//! 核・像・固有値も、次数を試さずに決まる

use std::collections::{BTreeMap, BTreeSet};

use crate::exact::commands;
use crate::exact::diff::{diff, subst_checked};
use crate::exact::num::{self, Rat};
use crate::exact::poly::{from_poly, to_poly, Poly};
use crate::exact::term::{add, mul, pow, sub, Term};
use crate::exact::vanish::{self, Zero};
use crate::exact::integrate;

use super::coef::{power, small, whole, Coef, Growth, Zeros};
use super::seq::eliminate;

/// 項の数・次数の限り
const PARTS: usize = 400;
const DEGREE: i64 = 80;
/// 反例にする $x^k$ の次数の限り
const LOOK: usize = 24;

const BIG: &str = "計算が大きすぎます";

/// $x^i\,p^{(j)}(\alpha x+\beta)$
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub(super) struct Key {
    pub name: String,
    pub i: i64,
    pub j: i64,
    pub a: Rat,
    pub b: Rat,
}

/// 関数 1 つ: 決まっていない関数の項と、決まった式（文字は x）
#[derive(Debug, Clone, PartialEq)]
pub(super) struct Fun {
    pub parts: BTreeMap<Key, Rat>,
    pub rest: Term,
}

/// 読めない理由
#[derive(Debug, Clone, PartialEq)]
pub(super) enum Halt {
    /// 決まっていない関数どうしの積など（線型でない）
    Curved,
    /// 書き方・計算が足りない
    Text(String),
}

impl From<String> for Halt {
    fn from(s: String) -> Halt {
        Halt::Text(s)
    }
}

type R<T> = Result<T, Halt>;

fn halt<T>(s: &str) -> R<T> {
    Err(Halt::Text(s.into()))
}

pub(super) fn x() -> Term {
    Term::Sym("x".into())
}

/// $\alpha x+\beta$ の (α, β)
fn affine(t: &Term) -> Option<(Rat, Rat)> {
    let p = to_poly(t, "x").filter(|p| p.deg() <= 1)?;
    let c = |k: usize| p.0.get(k).cloned().unwrap_or(Rat::ZERO);
    Some((c(1), c(0)))
}

/// $(\gamma x+\delta)^k$
fn binomial(g: &Rat, d: &Rat, k: i64) -> Poly {
    Poly::new(vec![d.clone(), g.clone()]).pow(k as u32)
}

impl Fun {
    pub fn of(rest: Term) -> Fun {
        Fun { parts: BTreeMap::new(), rest }
    }

    pub fn poly(p: &Poly) -> Fun {
        Fun::of(from_poly(p, "x"))
    }

    pub fn generic(name: &str) -> Fun {
        Fun { parts: BTreeMap::from([(Key { name: name.into(), i: 0, j: 0, a: Rat::ONE, b: Rat::ZERO }, Rat::ONE)]), rest: Term::zero() }
    }

    fn put(&mut self, k: Key, c: Rat) -> R<()> {
        // 0 から 0 までの積分
        if k.a.is_zero() && k.b.is_zero() && k.j < 0 || c.is_zero() {
            return Ok(());
        }
        if k.i > DEGREE || k.j.abs() > DEGREE || self.parts.len() > PARTS {
            return halt(BIG);
        }
        let v = self.parts.remove(&k).unwrap_or(Rat::ZERO) + c;
        if !v.is_zero() {
            self.parts.insert(k, v);
        }
        Ok(())
    }

    pub fn add(&self, o: &Fun) -> R<Fun> {
        let mut out = self.clone();
        for (k, c) in &o.parts {
            out.put(k.clone(), c.clone())?;
        }
        out.rest = commands::expand(&add(vec![out.rest, o.rest.clone()]));
        Ok(out)
    }

    pub fn scale(&self, c: &Rat) -> R<Fun> {
        self.times(&Fun::of(Term::Num(c.clone())))
    }

    /// 積。決まっていない関数の項は、多項式だけを掛けられる
    pub fn times(&self, o: &Fun) -> R<Fun> {
        if !self.parts.is_empty() && !o.parts.is_empty() {
            return Err(Halt::Curved);
        }
        let (many, one) = if self.parts.is_empty() { (o, self) } else { (self, o) };
        let mut out = Fun::of(commands::expand(&mul(vec![self.rest.clone(), o.rest.clone()])));
        if many.parts.is_empty() {
            return Ok(out);
        }
        let Some(p) = to_poly(&one.rest, "x") else { return halt("決まっていない関数には、多項式だけを掛けられます") };
        for (k, c) in &many.parts {
            for (n, a) in p.0.iter().enumerate() {
                out.put(Key { i: k.i + n as i64, ..k.clone() }, a * c)?;
            }
        }
        Ok(out)
    }

    pub fn slope(&self) -> R<Fun> {
        let mut out = Fun::of(diff(&self.rest, "x").map(|t| commands::expand(&t)).map_err(|_| Halt::Text("微分を式で計算できません".into()))?);
        for (k, c) in &self.parts {
            if k.i > 0 {
                out.put(Key { i: k.i - 1, ..k.clone() }, c * whole(k.i))?;
            }
            if !k.a.is_zero() {
                out.put(Key { j: k.j + 1, ..k.clone() }, c * &k.a)?;
            }
        }
        Ok(out)
    }

    /// $f(u)$。決まっていない関数の項があれば、u は x の 1 次式だけ
    pub fn compose(&self, u: &Term) -> R<Fun> {
        let rest = subst_checked(&self.rest, "x", u).map_err(|()| Halt::Text("0 で割っています".into()))?;
        let mut out = Fun::of(commands::expand(&rest));
        if self.parts.is_empty() {
            return Ok(out);
        }
        let Some((g, d)) = affine(u) else { return halt("決まっていない関数の中には、x の 1 次式だけを書けます") };
        for (k, c) in &self.parts {
            let (a, b) = (&k.a * &g, &k.a * &d + &k.b);
            for (n, e) in binomial(&g, &d, k.i).0.iter().enumerate() {
                out.put(Key { name: k.name.clone(), i: n as i64, j: k.j, a: a.clone(), b: b.clone() }, c * e)?;
            }
        }
        Ok(out)
    }

    /// $\int_0^x$ の、決まっていない関数の項
    fn primitive(&self) -> R<Fun> {
        let mut out = Fun::of(Term::zero());
        for (k, c) in &self.parts {
            if k.a.is_zero() {
                out.put(Key { i: k.i + 1, ..k.clone() }, c / whole(k.i + 1))?;
                continue;
            }
            // 部分積分を i 回
            let (mut i, mut j, mut c) = (k.i, k.j, c.clone());
            loop {
                j -= 1;
                let part = &c / &k.a;
                out.put(Key { i, j, ..k.clone() }, part.clone())?;
                if i == 0 {
                    out.put(Key { i: 0, j, a: Rat::ZERO, ..k.clone() }, -part)?;
                    break;
                }
                c = -part * whole(i);
                i -= 1;
            }
        }
        Ok(out)
    }

    /// $\int_{lo}^{hi}f$（端は x の 1 次式）
    pub fn integral(&self, lo: &Term, hi: &Term) -> R<Fun> {
        let f = self.primitive()?;
        f.compose(hi)?.add(&f.compose(lo)?.scale(&-Rat::ONE)?)?.add(&Fun::of(definite(&self.rest, lo, hi)?))
    }

    pub fn names(&self) -> BTreeSet<String> {
        self.parts.keys().map(|k| k.name.clone()).collect()
    }

    /// 決まっていない関数に、式を入れる
    pub fn given(&self, name: &str, value: &Fun) -> R<Fun> {
        let mut out = Fun::of(self.rest.clone());
        for (k, c) in &self.parts {
            if k.name != name {
                out.put(k.clone(), c.clone())?;
                continue;
            }
            let mut f = value.clone();
            for _ in 0..k.j.max(0) {
                f = f.slope()?;
            }
            for _ in k.j..0 {
                f = f.integral(&Term::zero(), &x())?;
            }
            let u = add(vec![mul(vec![Term::Num(k.a.clone()), x()]), Term::Num(k.b.clone())]);
            let f = f.compose(&u)?.times(&Fun::of(pow(x(), Term::int(k.i))))?;
            out = out.add(&f.scale(c)?)?;
        }
        Ok(out)
    }

    /// 決まった多項式なら、その係数
    pub fn as_poly(&self) -> Option<Poly> {
        if self.parts.is_empty() { to_poly(&commands::expand(&self.rest), "x") } else { None }
    }

    /// 全部の点・全部の多項式で 0 か
    pub fn vanishes(&self) -> Option<bool> {
        if !self.parts.is_empty() {
            // 1 通りの形なので、残っていれば 0 でない
            return Some(false);
        }
        match vanish::decide(&self.rest, &Default::default(), &[], &Default::default()) {
            Zero::Always(_) => Some(true),
            Zero::Never(..) => Some(false),
            Zero::Unknown => None,
        }
    }
}

/// 決まった式の定積分。端が x の式のときは、原始関数がどこでも途切れない形だけ
fn definite(f: &Term, lo: &Term, hi: &Term) -> R<Term> {
    if f.is_zero() {
        return Ok(Term::zero());
    }
    let no = || Halt::Text("積分を式で計算できません".into());
    if smooth(f) {
        let g = integrate::antiderivative(f, "x").ok().flatten().filter(|g| smooth(g)).ok_or_else(no)?;
        let at = |e: &Term| subst_checked(&g, "x", e).map_err(|()| no());
        return Ok(commands::expand(&sub(at(hi)?, at(lo)?)));
    }
    if !lo.is_number() || !hi.is_number() {
        return Err(no());
    }
    use crate::exact::limit::Point;
    crate::exact::definite::definite(f, "x", &Point::Finite(lo.clone()), &Point::Finite(hi.clone()), &Default::default()).map_err(|_| no())
}

/// どの x でも決まり、途切れない式（多項式・e^x・sin x・cos x の和と積）
fn smooth(t: &Term) -> bool {
    use crate::exact::term::Atom;
    use crate::functions::Func;
    if t.is_number() {
        return true;
    }
    match t {
        Term::Sym(_) => true,
        Term::Add(v) | Term::Mul(v) => v.iter().all(smooth),
        Term::Pow(b, e) => match &**b {
            Term::Atom(Atom::E) => smooth(e),
            b if b.as_rat().is_some_and(|r| num::sign(r) > 0) => smooth(e),
            b => smooth(b) && e.as_rat().and_then(small).is_some_and(|k| k >= 0),
        },
        Term::Fn(Func::Sin | Func::Cos | Func::Exp | Func::Sinh | Func::Cosh, v) => v.iter().all(smooth),
        _ => false,
    }
}

/// 外れる例: 決まっていない関数ごとの多項式と、そのときの左右
pub(super) struct Miss {
    pub at: Vec<(String, Poly)>,
    pub left: Term,
    pub right: Term,
}

fn monomial(k: usize) -> Poly {
    Poly::x().pow(k as u32)
}

/// 左右の差が出る多項式を、$x^k$ から探す。`sides` は、多項式を入れた左右
pub(super) fn counterexample(names: &[String], sides: &dyn Fn(&[(String, Poly)]) -> R<(Fun, Fun)>) -> Option<Miss> {
    let tries: Vec<Vec<usize>> = match names.len() {
        0 => vec![Vec::new()],
        1 => (0..LOOK).map(|k| vec![k]).collect(),
        n => (0..36).map(|s| (0..n).map(|i| [s % 6, s / 6][i.min(1)]).collect()).collect(),
    };
    for t in tries {
        let at: Vec<(String, Poly)> = names.iter().cloned().zip(t.iter().map(|k| monomial(*k))).collect();
        let Ok((l, r)) = sides(&at) else { continue };
        if !l.parts.is_empty() || !r.parts.is_empty() {
            continue;
        }
        if matches!(vanish::decide(&sub(l.rest.clone(), r.rest.clone()), &Default::default(), &[], &Default::default()), Zero::Never(..)) {
            return Some(Miss { at, left: l.rest, right: r.rest });
        }
    }
    None
}

/// 線型の作用素の、$x^k$ に掛けた形から分かること
#[derive(Debug, Clone, Default, PartialEq)]
pub(super) struct Facts {
    /// 核の基底（None なら決まらない）
    pub kernel: Option<Vec<Poly>>,
    /// 像に入らない向きの次元と、像に入らない $x^m$
    pub missing: Option<(usize, Option<usize>)>,
    pub eigen: Option<Eigen>,
    /// [0, 1] の上の sup ノルムで有界か（$x^k$ を入れた値から、偽と示せたときは (k の式)）
    pub bounded: Option<bool>,
    /// 次数の動き（$x^k\mapsto cx^{k+d}+\dots$）
    pub shift: Option<i64>,
}

#[derive(Debug, Clone, PartialEq)]
pub(super) enum Eigen {
    Nothing,
    /// 0 だけ
    Zero,
    /// $k$ 次の多項式ごとに 1 つ（k の式）
    Degrees(Coef),
}

/// $k(k-1)\cdots$（r 個）を、`from` を引いてから
fn falling(from: i64, r: i64) -> Poly {
    (0..r).fold(Poly::constant(Rat::ONE), |p, s| p.mul(&Poly::new(vec![whole(from - s), Rat::ONE])))
}

fn factorial(r: i64) -> Rat {
    (1..=r).fold(Rat::ONE, |p, k| p * whole(k))
}

/// $x^k$ を入れた $p^{(j)}$ の係数（$k(k-1)\cdots$ か、$\frac1{(k+1)(k+2)\cdots}$）
fn derived(j: i64) -> (Poly, Poly) {
    let one = Poly::constant(Rat::ONE);
    if j >= 0 { (falling(0, j), one) } else { (one, falling(-j, -j)) }
}

pub(super) fn facts(f: &Fun) -> Facts {
    let mut out = Facts::default();
    if f.parts.is_empty() || !f.rest.is_zero() {
        return out;
    }
    out.bounded = bounded(f);
    let moving: Vec<(&Key, &Rat)> = f.parts.iter().filter(|(k, _)| !k.a.is_zero()).collect();
    let fixed = f.parts.keys().filter(|k| k.a.is_zero()).map(|k| k.i).max();
    let Some(high) = moving.iter().map(|(k, _)| k.i - k.j).max() else { return out };
    // x^k の像の、x^{k+d} の係数
    let coefficient = |d: i64| -> Option<Coef> {
        let mut sum = Coef::default();
        for (k, c) in &moving {
            let r = k.i - k.j - d;
            if r < 0 {
                continue;
            }
            let (n, q) = derived(k.j);
            let scale = *c * power(&k.a, -k.j - r)? * power(&k.b, r)? / factorial(r);
            sum = sum.add(&Coef::quotient(k.a.clone(), n.mul(&falling(-k.j, r)).scale(&scale), q))?;
        }
        Some(sum)
    };
    let Some((d, lead)) = (0..40).map(|s| high - s).find_map(|d| coefficient(d).filter(|c| !c.is_zero()).map(|c| (d, c))) else { return out };
    out.shift = Some(d);
    let Zeros::Few(z) = lead.zeros(0) else { return out };
    let k0 = z.last().map_or(0, |k| k + 1).max(fixed.map_or(0, |m| m - d + 1)).max(-d);
    if k0 > 40 {
        return out;
    }
    let name = f.parts.keys().next().map(|k| k.name.clone()).unwrap_or_default();
    let rows = (k0 + d) as usize;
    let mut columns = Vec::new();
    for k in 0..k0 as usize {
        let Some(p) = f.given(&name, &Fun::poly(&monomial(k))).ok().and_then(|g| g.as_poly()) else { return out };
        columns.push((0..rows).map(|r| p.0.get(r).cloned().unwrap_or(Rat::ZERO)).collect::<Vec<_>>());
    }
    let by_rows = |cs: &[Vec<Rat>]| (0..rows).map(|r| cs.iter().map(|c| c[r].clone()).collect()).collect::<Vec<Vec<Rat>>>();
    let (rank, null) = eliminate(by_rows(&columns), columns.len());
    out.kernel = Some(null.into_iter().map(Poly::new).collect());
    let outside = (0..rows).find(|m| {
        let mut more = columns.clone();
        more.push((0..rows).map(|r| if r == *m { Rat::ONE } else { Rat::ZERO }).collect());
        eliminate(by_rows(&more), more.len()).0 > rank
    });
    out.missing = Some((rows - rank, outside));
    if fixed.is_none() {
        out.eigen = match d {
            0 => Some(Eigen::Degrees(lead)),
            d if d < 0 => Some(Eigen::Zero),
            _ if k0 == 0 => Some(Eigen::Nothing),
            _ => None,
        };
    }
    out
}

fn bounded(f: &Fun) -> Option<bool> {
    // x^k（[0, 1] で大きさ 1）の像の、x = 1 での値
    let mut at_one = Coef::default();
    for (k, c) in &f.parts {
        let e = &k.a + &k.b;
        if e.is_zero() {
            continue;
        }
        let (n, q) = derived(k.j);
        at_one = at_one.add(&Coef::quotient(e.clone(), n.scale(&(c * power(&e, -k.j)?)), q))?;
    }
    if at_one.growth()? == Growth::Unbounded {
        return Some(false);
    }
    let inside = |r: &Rat| num::sign(r) >= 0 && *r <= Rat::ONE;
    f.parts.keys().all(|k| k.j <= 0 && inside(&k.b) && inside(&(&k.a + &k.b))).then_some(true)
}

/// 基底 $1,x,x^2,\dots$ での行列の、左上の size × size と、切った外へはみ出した列があるか
pub(super) fn corner(f: &Fun, name: &str, size: usize) -> R<(Vec<Vec<Rat>>, bool)> {
    let mut m = vec![vec![Rat::ZERO; size]; size];
    let mut over = false;
    for k in 0..size {
        let Some(p) = f.given(name, &Fun::poly(&monomial(k)))?.as_poly() else { return halt("像が多項式になりません") };
        for (r, c) in p.0.iter().enumerate() {
            if r < size {
                m[r][k] = c.clone();
            } else {
                over |= !c.is_zero();
            }
        }
    }
    Ok((m, over))
}

const HIGH: &str = "⁰¹²³⁴⁵⁶⁷⁸⁹";

pub(super) fn raised(k: i64) -> String {
    k.to_string().chars().map(|c| c.to_digit(10).and_then(|d| HIGH.chars().nth(d as usize)).unwrap_or('⁻')).collect()
}

/// 分数の文 `3/2`
pub(super) fn fraction(r: &Rat) -> String {
    r.to_string().replace('-', "−")
}

/// 項の和の文。係数（分数）と、残り（空なら数だけ）
pub(super) fn joined(terms: Vec<(Rat, String)>) -> String {
    let mut out = String::new();
    for (c, body) in terms {
        let minus = num::sign(&c) < 0;
        let size = if minus { -c } else { c };
        out.push_str(match (out.is_empty(), minus) {
            (true, false) => "",
            (true, true) => "−",
            (false, false) => " + ",
            (false, true) => " − ",
        });
        if body.is_empty() {
            out.push_str(&fraction(&size));
        } else if size == Rat::ONE {
            out.push_str(&body);
        } else if num::as_int(&size).is_some() {
            out.push_str(&format!("{}{}{body}", fraction(&size), if body.starts_with(|c: char| c.is_ascii_digit()) { "·" } else { "" }));
        } else {
            out.push_str(&format!("({}){body}", fraction(&size)));
        }
    }
    if out.is_empty() { "0".into() } else { out }
}

/// 多項式の文 `3x² − 1`
pub(super) fn poly_text(p: &Poly, var: &str) -> String {
    joined(p.0.iter().enumerate().rev().filter(|(_, c)| !c.is_zero()).map(|(k, c)| (c.clone(), power_text(var, k as i64))).collect())
}

fn power_text(var: &str, k: i64) -> String {
    match k {
        0 => String::new(),
        1 => var.into(),
        k => format!("{var}{}", raised(k)),
    }
}

/// 決まっていない関数の式の文 `x p″(x) + p(x+1)`
pub(super) fn text(f: &Fun, var: &str) -> Option<String> {
    let mut terms: Vec<(Rat, String)> = Vec::new();
    let mut parts: Vec<(&Key, &Rat)> = f.parts.iter().collect();
    parts.sort_by_key(|(k, _)| (std::cmp::Reverse(k.j), std::cmp::Reverse(k.i)));
    for (k, c) in parts {
        let name = crate::expand::screen_name(&k.name);
        let inner = joined([(k.a.clone(), var.to_string()), (k.b.clone(), String::new())].into_iter().filter(|t| !t.0.is_zero()).collect()).replace(' ', "");
        let own = match k.j {
            j if j < 0 => format!("{}₀^({inner}){name}", "∫".repeat(j.unsigned_abs() as usize)),
            0 => format!("{name}({inner})"),
            1 => format!("{name}′({inner})"),
            2 => format!("{name}″({inner})"),
            j => format!("{name}⁽{}⁾({inner})", raised(j)),
        };
        let front = power_text(var, k.i);
        terms.push((c.clone(), if front.is_empty() { own } else { format!("{front} {own}") }));
    }
    let rest = commands::expand(&f.rest);
    if !rest.is_zero() {
        let p = to_poly(&rest, "x")?;
        terms.extend(p.0.iter().enumerate().rev().filter(|(_, c)| !c.is_zero()).map(|(k, c)| (c.clone(), power_text(var, k as i64))));
    }
    Some(joined(terms))
}

/// 小さい整数の値
pub(super) fn integer(t: &Term) -> Option<i64> {
    small(commands::expand(t).as_rat()?)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn p() -> Fun {
        Fun::generic("p")
    }

    fn times_x(f: &Fun) -> Fun {
        f.times(&Fun::of(x())).unwrap()
    }

    fn shifted(f: &Fun, a: i64, b: i64) -> Fun {
        f.compose(&add(vec![mul(vec![Term::int(a), x()]), Term::int(b)])).unwrap()
    }

    fn minus(a: &Fun, b: &Fun) -> Fun {
        a.add(&b.scale(&-Rat::ONE).unwrap()).unwrap()
    }

    fn volterra(f: &Fun) -> Fun {
        f.integral(&Term::zero(), &x()).unwrap()
    }

    #[test]
    fn differentiation_and_multiplication_do_not_commute() {
        let left = times_x(&p()).slope().unwrap();
        let right = times_x(&p().slope().unwrap());
        assert_eq!(minus(&left, &right), p());
        // D(V p) = p、V(D p) = p − p(0)
        assert_eq!(volterra(&p()).slope().unwrap(), p());
        let vd = volterra(&p().slope().unwrap());
        assert_eq!(text(&minus(&vd, &p()), "x").unwrap(), "−p(0)");
        // V(M p) を微分すると M p
        assert_eq!(volterra(&times_x(&p())).slope().unwrap(), times_x(&p()));
    }

    /// 決まっていない p の式に多項式を入れた値と、初めから多項式で計算した値
    #[test]
    fn the_normal_form_agrees_with_direct_calculation() {
        let q = Fun::poly(&Poly::new(vec![whole(2), whole(-3), whole(0), whole(5)]));
        type Step = fn(&Fun) -> Fun;
        let steps: [Step; 5] = [|f| f.slope().unwrap(), |f| times_x(f), |f| shifted(f, 1, 1), |f| shifted(f, -2, 3), |f| volterra(f)];
        for a in 0..5 {
            for b in 0..5 {
                for c in 0..5 {
                    let run = |f: &Fun| steps[c](&steps[b](&steps[a](f)));
                    assert_eq!(run(&p()).given("p", &q).unwrap().as_poly(), run(&q).as_poly(), "{a}{b}{c}");
                }
            }
        }
    }

    #[test]
    fn kernel_and_image_come_from_the_leading_coefficient() {
        let d = p().slope().unwrap();
        let f = facts(&d);
        assert_eq!((f.kernel.unwrap().len(), f.missing.unwrap().0, f.eigen, f.bounded), (1, 0, Some(Eigen::Zero), Some(false)));
        let f = facts(&times_x(&p()));
        assert_eq!((f.kernel.unwrap().len(), f.missing.unwrap(), f.eigen, f.bounded), (0, (1, Some(0)), Some(Eigen::Nothing), Some(true)));
        // p(x+1) − p(x)
        let f = facts(&minus(&shifted(&p(), 1, 1), &p()));
        assert_eq!((f.kernel.unwrap().len(), f.missing.unwrap().0, f.shift), (1, 0, Some(-1)));
        // p(2x) − 4p(x): x² が核、像に入らないのも 1 次元
        let f = facts(&minus(&shifted(&p(), 2, 0), &p().scale(&whole(4)).unwrap()));
        assert_eq!((f.kernel.unwrap(), f.missing.unwrap()), (vec![Poly::new(vec![Rat::ZERO, Rat::ZERO, Rat::ONE])], (1, Some(2))));
        // x²p″ − 2p: 核は x²（k(k−1) = 2 は k = 2, −1）
        let e = minus(&times_x(&times_x(&d.slope().unwrap())), &p().scale(&whole(2)).unwrap());
        let f = facts(&e);
        assert_eq!(f.kernel.unwrap(), vec![Poly::new(vec![Rat::ZERO, Rat::ZERO, Rat::ONE])]);
        // p ↦ p − p(0): 核は定数、像は p(0) = 0 の多項式
        let f = facts(&minus(&p(), &p().compose(&Term::zero()).unwrap()));
        assert_eq!((f.kernel.unwrap().len(), f.missing.unwrap()), (1, (1, Some(0))));
        let f = facts(&volterra(&p()));
        assert_eq!((f.kernel.unwrap().len(), f.missing.unwrap(), f.eigen, f.bounded), (0, (1, Some(0)), Some(Eigen::Nothing), Some(true)));
    }
}
