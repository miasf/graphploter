//! 次元・次数が文字のままの空間 $\Lambda^k(\mathbb R^n)$ と、その次元 $\binom nk$・$2^n$（文書 40 の EA1。$n,k$ は 0 以上の整数）。
//!
//! 等式は、上の番号をそろえて（$\binom{n+1}k=\binom nk+\binom n{k-1}$）整理した形が 0 なら真。残れば、小さい整数を入れて値の違う組を探し、
//! 見つかれば偽。どちらでもなければ、決められないと答える（小さい整数で合っただけでは、真と言わない）

use std::collections::BTreeSet;

use fieldnum::canonical::Ring;
use fieldnum::exterior::tensor::words;

use super::say::Style;
use super::scalar::{Letter, Scalars, C};
use super::value::{say, Field, Got, Kind, Space};
use crate::exact::num::{self, Int, Rat};

/// 種類（次数は文字の式）
#[derive(Debug, Clone, PartialEq)]
pub(super) enum Sort {
    Base,
    Power(C),
    Whole,
    /// 次数 0 から、この次数まで
    UpTo(C),
}

/// 次元か次数が文字の空間
#[derive(Debug, Clone, PartialEq)]
pub(super) struct General {
    pub field: Field,
    pub n: C,
    pub sort: Sort,
    pub dual: bool,
}

fn whole(s: &Scalars, c: &C) -> Option<i64> {
    s.rational(c).and_then(|q| num::as_int(&q)).and_then(|n| i64::try_from(n).ok())
}

/// 整数の定数の項と、残り
fn shift(s: &Scalars, c: &C) -> Option<(i64, C)> {
    let mut rest = c.clone();
    let k = rest.terms.remove(&Vec::new()).map_or(Some(0), |q| num::as_int(&q).and_then(|n| i64::try_from(n).ok()))?;
    let _ = s;
    Some((k, rest))
}

/// $\binom NK$。下の番号か、差 $N-K$ が決まっていれば多項式
pub(super) fn choose(s: &Scalars, n: &C, k: &C) -> C {
    for low in [k.clone(), s.ring.sub(n, k)] {
        match whole(s, &low) {
            Some(d) if d < 0 => return C::default(),
            Some(d) if d <= 12 => {
                return (0..d).fold(s.ring.one(), |p, i| {
                    let factor = s.ring.sub(n, &s.int(i));
                    let by = s.number(&(Rat::ONE / Rat::from(Int::from(i + 1)))).unwrap_or_default();
                    s.ring.mul(&s.ring.mul(&p, &factor), &by)
                });
            }
            _ => {}
        }
    }
    // C(n, k) = C(n, n−k): 短いほうの番号で書く
    let other = s.ring.sub(n, k);
    let size = |c: &C| (c.terms.len(), format!("{:?}", c.terms.keys().collect::<Vec<_>>()));
    let k = if size(&other) < size(k) { &other } else { k };
    s.letter(Letter::Choose(Box::new((n.clone(), k.clone()))))
}

/// $2^N$
pub(super) fn two(s: &Scalars, n: &C) -> C {
    let Some((a, rest)) = shift(s, n) else { return s.letter(Letter::Two(Box::new(n.clone()))) };
    let factor = |a: i64| {
        let p = Rat::from(super::scalar::power(2, a.unsigned_abs() as usize));
        s.number(&if a < 0 { Rat::ONE / p } else { p }).unwrap_or_default()
    };
    if a.abs() > 200 {
        return s.letter(Letter::Two(Box::new(n.clone())));
    }
    if rest.terms.is_empty() {
        return factor(a);
    }
    s.ring.mul(&factor(a), &s.letter(Letter::Two(Box::new(rest))))
}

impl General {
    pub fn of(s: &Scalars, v: &Space) -> Option<General> {
        let sort = match v.kind {
            Kind::Base => Sort::Base,
            Kind::Power(k) => Sort::Power(s.int(k as i64)),
            Kind::Whole => Sort::Whole,
            Kind::Graded(0, top) => Sort::UpTo(s.int(top as i64)),
            _ => return None,
        };
        Some(General { field: v.field, n: s.int(v.n as i64), sort, dual: v.dual })
    }

    pub fn dimension(&self, s: &Scalars) -> Got<C> {
        Ok(match &self.sort {
            Sort::Base => self.n.clone(),
            Sort::Power(k) => choose(s, &self.n, k),
            Sort::Whole => two(s, &self.n),
            Sort::UpTo(top) => match whole(s, &s.ring.sub(top, &self.n)) {
                Some(d) if d >= 0 => two(s, &self.n),
                // 上の端が少し足りない: 足りない次数の分を引く
                Some(d) if d >= -6 => (0..-d).fold(two(s, &self.n), |sum, i| s.ring.sub(&sum, &choose(s, &self.n, &s.int(i)))),
                _ => return say("途中の次数までの直和の次元は、上の端が次元に近いとき（k = 0 から n−1 まで、など）だけ式になります"),
            },
        })
    }

    /// 同じ空間か。違えば、その理由
    pub fn differs(&self, s: &Scalars, o: &General) -> Option<String> {
        if self.dual != o.dual {
            return Some("V と双対 V* は、次元が同じでも別の空間です".into());
        }
        if self.field != o.field || !s.ring.is_zero(&s.ring.sub(&self.n, &o.n)) {
            return Some(format!("もとの空間が違います（{} と {}）", self.text(s, Style::Plain), o.text(s, Style::Plain)));
        }
        // 次元が 0 の次数は、足しても同じ
        let full = |g: &General| matches!(&g.sort, Sort::Whole) || matches!(&g.sort, Sort::UpTo(t) if whole(s, &s.ring.sub(t, &g.n)).is_some_and(|d| d >= 0));
        let degree = |g: &General| match &g.sort {
            Sort::Base => Some(s.ring.one()),
            Sort::Power(k) => Some(k.clone()),
            _ => None,
        };
        match (degree(self), degree(o)) {
            (Some(a), Some(b)) => (!s.ring.is_zero(&s.ring.sub(&a, &b))).then(|| format!("次数が違います（{} と {}）", Style::Plain.coef(s, &a), Style::Plain.coef(s, &b))),
            (None, None) if full(self) && full(o) => None,
            (None, None) => match (&self.sort, &o.sort) {
                (Sort::UpTo(a), Sort::UpTo(b)) if s.ring.is_zero(&s.ring.sub(a, b)) => None,
                _ => {
                    let short = if full(self) { o } else { self };
                    let top = if let Sort::UpTo(t) = &short.sort { Style::Plain.coef(s, t) } else { String::new() };
                    Some(format!("片方は次数 {top} までなので、その上の次数（{} まで）の部分がありません", Style::Plain.coef(s, &self.n)))
                }
            },
            _ => Some("片方は 1 つの次数だけ、もう片方は次数の違う空間の直和です".into()),
        }
    }

    pub fn text(&self, s: &Scalars, style: Style) -> String {
        let latex = style == Style::Latex;
        let up = |c: &C| if latex { format!("^{{{}}}", style.coef(s, c)) } else { whole(s, c).filter(|k| *k >= 0).map_or_else(|| format!("^({})", style.coef(s, c)), |k| super::say::raised(k as usize)) };
        let base = super::say::space(&Space { field: self.field, n: 1, kind: Kind::Base, dual: false }, style);
        let base = if self.n == s.ring.one() { base } else { format!("{base}{}", up(&self.n)) };
        let base = if !self.dual { base } else if latex { format!("({base})^{{*}}") } else { format!("({base})*") };
        let lambda = if latex { "\\Lambda" } else { "Λ" };
        match &self.sort {
            Sort::Base => base,
            Sort::Power(k) => format!("{lambda}{}({base})", up(k)),
            Sort::Whole => format!("{lambda}({base})"),
            Sort::UpTo(k) if latex => format!("\\bigoplus_{{j=0}}^{{{}}}\\Lambda^{{j}}({base})", style.coef(s, k)),
            Sort::UpTo(k) => format!("Λ⁰ から Λ{} までの直和（{base}）", up(k)),
        }
    }
}

/// 二項係数か 2 のべきの文字があるか
pub(super) fn counts(s: &Scalars, c: &C) -> bool {
    c.letters().into_iter().any(|v| matches!(s.name(v), Letter::Choose(_) | Letter::Two(_)))
}

/// $\binom{n+a}{k+b}$ の a を、同じ n のいちばん小さい a にそろえた式
fn level(s: &Scalars, c: &C) -> C {
    let all: Vec<(u32, C, C)> = c.letters().into_iter().filter_map(|v| if let Letter::Choose(x) = s.name(v) { Some((v, x.0, x.1)) } else { None }).collect();
    let mut out = c.clone();
    for (v, n, k) in &all {
        let Some((a, base)) = shift(s, n) else { continue };
        let low = all.iter().filter_map(|x| shift(s, &x.1).filter(|y| y.1 == base).map(|y| y.0)).min().unwrap_or(a);
        if !(0..=12).contains(&(a - low)) || a == low {
            continue;
        }
        let d = a - low;
        let upper = s.ring.sub(n, &s.int(d));
        let sum = (0..=d).fold(C::default(), |sum, j| {
            let by = s.number(&Rat::from(super::scalar::binomial(d as u64, j as u64))).unwrap_or_default();
            s.ring.add(&sum, &s.ring.mul(&by, &choose(s, &upper, &s.ring.sub(k, &s.int(j)))))
        });
        out = s.ring.replace(&out, *v, &sum);
    }
    out
}

/// 答え
pub(super) enum Same {
    Yes,
    /// 値の違う整数の組と、差
    No(String, String),
    Unknown,
}

/// 0 以上の整数の文字の式が、いつも 0 か
pub(super) fn vanishes(s: &Scalars, c: &C) -> Same {
    if s.ring.is_zero(&level(s, c)) {
        return Same::Yes;
    }
    // 式に出てくる名前（二項係数の番号の中も）
    fn collect(s: &Scalars, c: &C, out: &mut BTreeSet<String>) {
        for v in c.letters() {
            match s.name(v) {
                Letter::Named(n) => {
                    out.insert(n);
                }
                Letter::Choose(x) => {
                    collect(s, &x.0, out);
                    collect(s, &x.1, out);
                }
                Letter::Two(x) => collect(s, &x, out),
                _ => {}
            }
        }
    }
    let mut names = BTreeSet::new();
    collect(s, c, &mut names);
    let names: Vec<String> = names.into_iter().collect();
    let Some(all) = words(7, names.len(), 20_000) else { return Same::Unknown };
    fn value(s: &Scalars, c: &C, names: &[String], at: &[usize]) -> Option<Rat> {
        let mut out = c.clone();
        for v in c.letters() {
            let whole = |c: &C| value(s, c, names, at).and_then(|q| num::as_int(&q)).and_then(|n| u64::try_from(n).ok());
            let q = match s.name(v) {
                Letter::Named(n) => Rat::from(Int::from(at[names.iter().position(|x| *x == n)?])),
                // 上の番号が負の所は比べない。下の番号が負なら 0
                Letter::Choose(x) => {
                    let n = whole(&x.0)?;
                    whole(&x.1).map_or(Rat::ZERO, |k| Rat::from(super::scalar::binomial(n, k)))
                }
                Letter::Two(x) => Rat::from(super::scalar::power(2, whole(&x)? as usize)),
                _ => return None,
            };
            out = s.ring.replace(&out, v, &s.number(&q)?);
        }
        s.rational(&out)
    }
    // 小さすぎない、読みやすい組から（n = 3, k = 1 など）
    let mut all: Vec<Vec<usize>> = all;
    all.sort_by_key(|w| w.iter().map(|x| x.abs_diff(2)).sum::<usize>());
    for w in &all {
        if let Some(q) = value(s, c, &names, w).filter(|q| !q.is_zero()) {
            let place = names.iter().zip(w).map(|(n, x)| format!("{} = {x}", crate::expand::screen_name(n))).collect::<Vec<_>>().join(", ");
            return Same::No(place, Style::Plain.rat(&q));
        }
    }
    Same::Unknown
}
