//! 1 つの行列 A の多項式の仮定 $p(A)=O$（$A^2=O$・$A^2=A$・$A^2=E$・$A^2-5A+6E=O$）の下の、跡・行列式・階数の等式。
//!
//! A の固有値はどれも p の根なので、根 $r_i$ が有理数なら、重複度 $m_i\ge0$（和は次数 n）だけで
//!
//! $$\operatorname{tr}q(A)=\sum m_iq(r_i),\quad\det q(A)=\prod q(r_i)^{m_i}$$
//!
//! 根がどれも p の単根なら A は対角化できるので、$\operatorname{rank}q(A)=\sum_{q(r_i)\ne0}m_i$ も。結論がどの $m_i$ でも成り立つときだけ「真」

use super::{facts, Base, Calc, Claim, Factor, Proof, Scalar, Val, STEPS};
use crate::exact::num::Rat;
use crate::parser::Rel;
use crate::textbook::chance::poly::Poly;
use std::collections::BTreeMap;

/// A の多項式の係数（次数の順）と A
fn polynomial(v: &Val) -> Option<(Vec<Rat>, Option<Factor>)> {
    let mut letter: Option<Factor> = None;
    let mut out: Vec<Rat> = Vec::new();
    for ((s, f), c) in &v.words {
        if !s.is_empty() {
            return None;
        }
        for x in f {
            if x.turned || x.inverse || !matches!(x.base, Base::Letter(_)) || letter.as_ref().is_some_and(|l| l != x) {
                return None;
            }
            letter = Some(x.clone());
        }
        if out.len() <= f.len() {
            out.resize(f.len() + 1, Rat::ZERO);
        }
        out[f.len()] = c.clone();
    }
    Some((out, letter))
}

fn at(p: &[Rat], x: &Rat) -> Rat {
    p.iter().rev().fold(Rat::ZERO, |s, c| s * x.clone() + c.clone())
}

/// 有理数の根と重複度。1 次式の積に分かれなければ None
fn roots(p: &[Rat]) -> Option<Vec<(Rat, usize)>> {
    let mut p = p.to_vec();
    let mut out = Vec::new();
    let all = (0..=60i64).flat_map(|a| (1..=6i64).flat_map(move |b| [Rat::from(a) / Rat::from(b), Rat::from(-a) / Rat::from(b)]));
    for r in all {
        let mut k = 0;
        while p.len() > 1 && at(&p, &r) == Rat::ZERO {
            // (x − r) で割る
            let mut q = vec![Rat::ZERO; p.len() - 1];
            let mut carry = Rat::ZERO;
            for j in (0..p.len() - 1).rev() {
                carry = p[j + 1].clone() + carry * r.clone();
                q[j] = carry.clone();
            }
            p = q;
            k += 1;
        }
        if k > 0 {
            out.push((r, k));
        }
        if p.len() <= 1 {
            return (!out.is_empty()).then_some(out);
        }
    }
    None
}

struct Spectrum {
    letter: Factor,
    roots: Vec<(Rat, usize)>,
    size: Val,
}

impl Spectrum {
    fn m(&self, k: usize) -> Poly {
        Poly::var(&format!("m{k}"))
    }

    fn sum(&self, by: &dyn Fn(&Rat) -> Rat) -> Poly {
        self.roots.iter().enumerate().fold(Poly::num(Rat::ZERO), |s, (k, (r, _))| s.add(&self.m(k).scale(&by(r))))
    }

    fn own(&self, v: &Val) -> Option<Vec<Rat>> {
        polynomial(v).filter(|(_, l)| l.as_ref().is_none_or(|l| *l == self.letter)).map(|x| x.0)
    }

    /// 跡・階数・次数の入った数の式を、$m_i$ の多項式に
    fn linear(&self, v: &Val) -> Option<Poly> {
        let mut out = Poly::num(Rat::ZERO);
        for ((s, f), c) in &v.words {
            if !f.is_empty() {
                return None;
            }
            let mut term = Poly::num(c.clone());
            for (s, k) in s {
                let one = match s {
                    s if Val::scalar(s.clone()) == self.size => self.sum(&|_| Rat::ONE),
                    Scalar::Trace(w) => {
                        let p = self.own(&Val::word(true, Vec::new(), w.clone(), Rat::ONE))?;
                        self.sum(&|r| at(&p, r))
                    }
                    Scalar::Rank(q) if self.roots.iter().all(|r| r.1 == 1) => {
                        let p = self.own(q)?;
                        self.sum(&|r| if at(&p, r) == Rat::ZERO { Rat::ZERO } else { Rat::ONE })
                    }
                    Scalar::Det(q) => self.flat(&self.own(q)?)?,
                    _ => return None,
                };
                for _ in 0..u32::try_from(*k).ok()? {
                    term = term.mul(&one)?;
                }
            }
            out = out.add(&term);
        }
        Some(out)
    }

    /// 値が $m_i$ によらない行列式
    fn flat(&self, q: &[Rat]) -> Option<Poly> {
        if self.roots.iter().all(|(r, _)| at(q, r) == Rat::ONE) {
            return Some(Poly::num(Rat::ONE));
        }
        (self.roots.len() == 1 && at(q, &self.roots[0].0) == Rat::ZERO).then(|| Poly::num(Rat::ZERO))
    }

    /// 項 1 つの、底ごとの指数
    fn powers(&self, s: &[(Scalar, i32)]) -> Option<BTreeMap<Rat, Poly>> {
        let mut out: BTreeMap<Rat, Poly> = BTreeMap::new();
        let mut put = |b: Rat, e: Poly| {
            let now = out.remove(&b).unwrap_or_else(|| Poly::num(Rat::ZERO)).add(&e);
            if b != Rat::ONE && !now.is_zero() {
                out.insert(b, now);
            }
        };
        for (s, k) in s {
            let k = Rat::from(i64::from(*k));
            match s {
                Scalar::Det(q) => {
                    let p = self.own(q)?;
                    for (j, (r, _)) in self.roots.iter().enumerate() {
                        let b = at(&p, r);
                        if b == Rat::ZERO {
                            return None;
                        }
                        put(b, self.m(j).scale(&k));
                    }
                }
                Scalar::Raised(b, e) => put(b.constant().filter(|b| *b != Rat::ZERO)?, self.linear(e)?.scale(&k)),
                _ => return None,
            }
        }
        Some(out)
    }

    fn holds(&self, c: &Claim) -> bool {
        match c {
            Claim::Both(v) => v.iter().all(|c| self.holds(c)),
            Claim::Either(v) => v.iter().any(|c| self.holds(c)),
            Claim::Compare(v, Some(Rel::Eq | Rel::Le | Rel::Ge)) if !v.matrix => {
                if self.linear(v).is_some_and(|p| p.is_zero()) {
                    return true;
                }
                let words: Vec<_> = v.words.iter().collect();
                let [((s, f), c), ((t, g), d)] = words.as_slice() else { return false };
                let one = |c: &Rat| *c == Rat::ONE || *c == -Rat::ONE;
                f.is_empty() && g.is_empty() && one(c) && (*c).clone() + (*d).clone() == Rat::ZERO && self.powers(s).zip(self.powers(t)).is_some_and(|(a, b)| a == b)
            }
            _ => false,
        }
    }
}

/// 仮定の中に $p(A)=O$ があり、結論が重複度によらず成り立つか
pub(super) fn holds(proof: &Proof, goal: &crate::parser::Formula) -> bool {
    let plain = Calc::new(proof.size.clone());
    if !proof.letters.tall.is_empty() {
        return false;
    }
    let Some(goal) = proof.reads(&plain, goal) else { return false };
    proof.given.iter().any(|(g, not)| {
        plain.left.set(STEPS);
        let Some(c) = proof.reads(&plain, g) else { return false };
        let mut all = Vec::new();
        facts(&c, !not, &mut all);
        all.iter().filter(|(v, r)| v.matrix && *r == Some(Rel::Eq)).any(|(v, _)| {
            let Some((p, Some(letter))) = polynomial(v) else { return false };
            let Some(roots) = roots(&p) else { return false };
            Spectrum { letter, roots, size: proof.size.clone() }.holds(&goal)
        })
    })
}
