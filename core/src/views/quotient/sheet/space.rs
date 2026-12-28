//! 商と、写像の始まり・行き先になる空間の書き方を読む。
//!
//! | 書き方 | [`Kind`] |
//! |---|---|
//! | $\mathbb R/\mathbb Z$・$\mathbb R^2/\mathbb Z^2$・$\mathbb C/(\mathbb Z+i\mathbb Z)$・$\mathbb Z/7\mathbb Z$・$\mathbb Q/\mathbb Z$ | `Group`（計算は [`Quot`]） |
//! | $\mathbb Z[\frac12]/\mathbb Z$ | `Local`（$\mathbb Q/\mathbb Z$ の中の、分母が決まった素数だけの元） |
//! | $\mathbb C^\times/(z\sim3z)$・$\mathbb C/(z\sim-z)$ | `Plane`（[`super::plane`]） |
//! | $\mathbb{CP}^n$・$(\mathbb C^2\setminus\{0\})/\mathbb C^\times$ | `Proj` |
//! | $S^1$、$\mathbb R$・$\mathbb R^2$・$\mathbb C$・$\mathbb Z$・$\mathbb Q$ | `Circle`・`Plain` |

use super::super::{rational, unwrapped, values, whole, written, zero, Axis, Quot, Written};
use super::plane;
use crate::exact::num::{Int, Rat};
use crate::exact::term::{mul, re_im, Atom, Term};
use crate::views::numbers::letters;
use crate::views::{split_outside, Row};

#[derive(Debug, Clone)]
pub(super) enum Kind {
    Group(Written),
    /// $\mathbb Z[\frac1m]/\mathbb Z$ の m の文
    Local(String),
    Plane(plane::Text),
    Proj(usize),
    Circle,
    Plain(Vec<char>),
    /// $\mathbb C^\times$（行き先だけ）
    Units,
}

#[derive(Debug, Clone)]
pub(super) struct Space {
    pub text: String,
    pub kind: Kind,
}

/// 角括弧をそろえ、空きを除いた文
pub(super) fn tidy(text: &str) -> String {
    let mut t: String = text.split_whitespace().collect();
    while let Some(k) = t.find("@gauss(") {
        let open = k + "@gauss".len();
        let Some(end) = crate::views::set_of_sets::matching(&t[open..]).map(|e| open + e) else { break };
        t = format!("{}[{}]{}", &t[..k], &t[open + 1..end], &t[end + 1..]);
    }
    t
}

pub(super) fn peel(mut text: &str) -> &str {
    while let Some(inner) = unwrapped(text) {
        text = inner;
    }
    text.trim()
}

/// `X^(n)` の n
fn power(text: &str, base: &str) -> Option<usize> {
    let t = text.strip_prefix(base)?;
    if t.is_empty() {
        return Some(1);
    }
    let t = t.strip_prefix('^')?;
    t.strip_prefix('(').and_then(|t| t.strip_suffix(')')).unwrap_or(t).parse().ok().filter(|n| *n >= 1)
}

/// 射影空間 $\mathbb{CP}^n$ の n
fn projective(t: &str) -> Option<usize> {
    if let Some(n) = power(t, "ℂP").filter(|_| t.contains('^')) {
        return Some(n);
    }
    let sides = split_outside(t, '/')?;
    let [l, r] = sides.as_slice() else { return None };
    if !matches!(peel(&r.text), "ℂ^(×)" | "ℂ^(∗)" | "ℂ∖⦃0⦄") {
        return None;
    }
    let left = peel(&l.text).strip_suffix("∖⦃0⦄").or_else(|| peel(&l.text).strip_suffix("∖⦃(0,0)⦄"))?;
    power(peel(left), "ℂ").filter(|n| *n >= 2).map(|n| n - 1)
}

/// $\mathbb Z[\frac1m]/\mathbb Z$ の、角括弧の中
fn local(t: &str) -> Option<String> {
    let sides = split_outside(t, '/')?;
    let [l, r] = sides.as_slice() else { return None };
    if peel(&r.text) != "ℤ" {
        return None;
    }
    let inner = peel(&l.text).strip_prefix("ℤ[")?.strip_suffix(']')?;
    (!inner.contains(['[', ']', 'i'])).then(|| inner.to_string())
}

impl Space {
    pub fn read(text: &str) -> Option<Space> {
        let made = |kind| Some(Space { text: peel(text).into(), kind });
        let tidied = tidy(text);
        let t = peel(&tidied);
        if t.is_empty() || t.contains(['=', '∈', '∣', '<', '>', '⇔', '→', ';']) {
            return None;
        }
        if t == "S^(1)" {
            return made(Kind::Circle);
        }
        if matches!(t, "ℂ^(×)" | "ℂ^(∗)" | "ℂ∖⦃0⦄") {
            return made(Kind::Units);
        }
        if let Some(n) = projective(t) {
            return made(Kind::Proj(n));
        }
        if let Some(m) = local(t) {
            return made(Kind::Local(m));
        }
        if let Some(p) = plane::Text::read(t) {
            return made(Kind::Plane(p));
        }
        if t.contains('∼') {
            return None;
        }
        if t.contains('/') {
            return written(text).and_then(|w| made(Kind::Group(w)));
        }
        letters(t).filter(|l| l.len() <= 4).and_then(|l| made(Kind::Plain(l)))
    }

    /// 商か（割っていない $\mathbb R$・$S^1$ でない）
    pub fn divided(&self) -> bool {
        !matches!(self.kind, Kind::Circle | Kind::Plain(_) | Kind::Units)
    }

    /// 有限の $\mathbb Z/n\mathbb Z$（とその積）の形か
    pub fn residues(&self) -> bool {
        matches!(&self.kind, Kind::Group(w) if w.factors.iter().all(|f| f.left.iter().all(|c| *c == 'ℤ') && f.right.is_some()))
    }

    pub fn label(&self) -> String {
        match &self.kind {
            Kind::Proj(n) => format!("ℂP{}", raised(*n)),
            _ => label(&tidy(&self.text)),
        }
    }
}

/// 商の見せ方（$\mathbb C^\times$ の括弧を外す）
pub(super) fn label(text: &str) -> String {
    super::super::pretty(text).replace("^(×)", "^×").replace("^(∗)", "^×")
}

/// 点の文（全体をくくる括弧を外す）
pub(super) fn shown(text: &str) -> String {
    let inner = peel(text);
    let pair = split_outside(inner, ',').is_some_and(|p| p.len() > 1);
    super::super::pretty(if pair { text } else { inner })
}

/// 数の文（√ は根号で）
pub(super) fn number(t: &Term) -> String {
    let root = |t: &Term| match t {
        Term::Pow(b, e) if **e == Term::rat(1, 2) => b.as_rat().filter(|q| *q.denominator() == crate::exact::num::Nat::ONE).map(|q| format!("√{}", q.numerator())),
        _ => None,
    };
    let (c, rest) = crate::exact::term::split_coeff(t);
    match root(&rest) {
        Some(r) if c == Rat::ONE => r,
        Some(r) if c == Rat::from(Int::from(-1)) => format!("−{r}"),
        Some(r) => {
            let c = super::super::term_text(&Term::Num(c), false);
            match c.split_once('/') {
                Some(("1", d)) => format!("{r}/{d}"),
                Some(("−1", d)) => format!("−{r}/{d}"),
                Some((n, d)) => format!("{n}{r}/{d}"),
                None => format!("{c}{r}"),
            }
        }
        None => {
            let t = super::super::term_text(t, false);
            unwrapped(&t).map_or(t.as_str(), |x| x).replace("·π", "π")
        }
    }
}

pub(super) fn raised(n: usize) -> String {
    n.to_string().chars().filter_map(|c| "⁰¹²³⁴⁵⁶⁷⁸⁹".chars().nth(c.to_digit(10)? as usize)).collect()
}

/// 軸の並び（ℝ・ℤ・ℚ）を格子で割った空間。割っていなければ格子は空
pub(super) struct Flat {
    pub label: String,
    pub axes: Vec<Axis>,
    pub complex: bool,
    pub quot: Option<Quot>,
    /// 分母に許す素因数の積（$\mathbb Z[\frac1m]$）
    pub local: Option<Int>,
}

/// $\mathbb Z[\frac1m]$ の m（`1/2,1/3` なら 6、`2/3` も 3）
fn base(row: &Row, text: &str) -> Result<Int, String> {
    let bad = || format!("ℤ[{0}] の {0} は、1/2 のような分数にしてください", super::super::pretty(text));
    let (v, _) = values(row, &if text.contains(',') { format!("({text})") } else { text.to_string() }, "ℤ[ ] の中の数")?;
    let mut m = Int::ONE;
    for (re, im) in &v {
        let q = rational(re).ok().flatten().filter(|_| zero(im)).ok_or_else(bad)?;
        m *= Int::from(q.denominator().clone());
    }
    Ok(m)
}

impl Flat {
    /// 格子で割った空間でなければ None
    pub fn new(row: &Row, s: &Space) -> Result<Option<Flat>, String> {
        let label = s.label();
        Ok(Some(match &s.kind {
            Kind::Group(w) => {
                let q = Quot::new(row, w)?;
                Flat { label, axes: q.axes.clone(), complex: q.complex, quot: Some(q), local: None }
            }
            Kind::Local(m) => {
                let q = Quot::new(row, &written("ℚ/ℤ").ok_or("ℚ/ℤ を読めません")?)?;
                Flat { label, axes: vec![Axis::Rational], complex: false, quot: Some(q), local: Some(base(row, m)?) }
            }
            Kind::Plain(l) => {
                let axes = l
                    .iter()
                    .flat_map(|c| match c {
                        'ℤ' | 'ℕ' => vec![Axis::Whole],
                        'ℚ' => vec![Axis::Rational],
                        'ℂ' => vec![Axis::Real; 2],
                        _ => vec![Axis::Real],
                    })
                    .collect();
                Flat { label, axes, complex: l == &['ℂ'], quot: None, local: None }
            }
            Kind::Circle => {
                let q = Quot::new(row, &written("ℝ/(2 pi )ℤ").ok_or("S^1 を読めません")?)?;
                Flat { label, axes: vec![Axis::Real], complex: false, quot: Some(q), local: None }
            }
            Kind::Units => Flat { label, axes: vec![Axis::Real; 2], complex: true, quot: None, local: None },
            Kind::Plane(_) | Kind::Proj(_) => return Ok(None),
        }))
    }

    /// 割る側の生成元（文字の並びに合わせて。複素数の文字 1 つなら、複素数 1 つ）
    pub fn generators(&self, letters: usize) -> Vec<Vec<Term>> {
        let Some(q) = &self.quot else { return Vec::new() };
        q.basis
            .iter()
            .map(|g| match g.as_slice() {
                [x, y] if self.complex && letters == 1 => vec![crate::exact::term::add(vec![x.clone(), mul(vec![y.clone(), Term::Atom(Atom::I)])])],
                g => g.to_vec(),
            })
            .collect()
    }

    /// 値の成分を、軸ごとの実数に（実数にならなければ None）
    pub fn split(&self, v: &[Term]) -> Option<Vec<Term>> {
        match v {
            [z] if self.complex => re_im(z).map(|(re, im)| vec![re, im]),
            v => (v.len() == self.axes.len()).then_some(())
                .and_then(|()| v.iter().map(|x| re_im(x).filter(|p| zero(&p.1)).map(|p| p.0)).collect()),
        }
    }

    /// 差が格子に入るか（同じ類か）
    pub fn trivial(&self, d: &[Term]) -> Option<bool> {
        let d = self.split(d)?;
        Some(match &self.quot {
            Some(q) => q.same(&d, &vec![Term::zero(); d.len()]),
            None => d.iter().all(zero),
        })
    }

    /// 軸の集合（ℤ・ℚ・$\mathbb Z[\frac1m]$）の点か。決められなければ None
    pub fn holds(&self, v: &[Term]) -> Option<bool> {
        let v = self.split(v)?;
        let mut all = true;
        for (x, a) in v.iter().zip(&self.axes) {
            all &= match a {
                Axis::Real => true,
                Axis::Whole => whole(x),
                Axis::Rational => match (rational(x).ok()?, &self.local) {
                    (None, _) => false,
                    (Some(q), Some(m)) => within(&q, m),
                    (Some(_), None) => true,
                },
            };
        }
        Some(all)
    }

    /// 類の文 `[3/8]`（決まった代表で）
    pub fn class_text(&self, v: &[Term]) -> String {
        let Some(p) = self.split(v) else { return "[?]".into() };
        match &self.quot {
            Some(q) => format!("[{}]", q.text(&q.representative(&p), false)),
            None => point_text(&p, self.complex),
        }
    }
}

/// 点の文（格子で割っていない空間）
fn point_text(p: &[Term], complex: bool) -> String {
    let one = number;
    match p {
        [x] => one(x),
        [x, y] if complex => super::plane::complex_text(x, y),
        p => format!("({})", p.iter().map(one).collect::<Vec<_>>().join(", ")),
    }
}

/// 分母の素因数が、全部 m の素因数か
pub(super) fn within(q: &Rat, m: &Int) -> bool {
    let mut d = Int::from(q.denominator().clone());
    loop {
        let g = crate::exact::num::gcd(&d, m);
        if g == Int::ONE {
            return d == Int::ONE;
        }
        d /= g;
    }
}
