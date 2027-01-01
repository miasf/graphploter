//! 行列の形式の成分を短く保つための、文字と sin・cos の式の標準形（文書 39 の WF7）。
//!
//! 式を、文字・sin(u)・cos(u) を別々の文字とする有理式に直し、$\sin^2u$ を $1-\cos^2u$ に替える。$g^{-1}\,dg$ のような行列の積は、和が多く
//! 約分は少ないので、ふつうの簡約（[`crate::exact::vanish::simple`]）より先にこれを試す。
//! 分子が標準形で 0 なら、式は恒等的に 0（別々の文字と見ても 0 なので）。0 でないことは、ここでは言わない（sin 2x と sin x の関係などは見ない）

use fieldnum::trees::CollectTree as _;
use std::collections::BTreeMap;

use crate::exact::num::Rat;
use crate::exact::term::{add, mul, pow, Term};
use crate::functions::Func;

/// 項の数の上限
const MANY: usize = 4000;

/// 文字のべきの組 → 係数（0 の係数は無い）
type Poly = BTreeMap<Vec<(Term, u32)>, Rat>;

fn one() -> Poly {
    Poly::from([(Vec::new(), Rat::ONE)])
}

fn put(p: &mut Poly, key: Vec<(Term, u32)>, c: Rat) {
    let sum = p.remove(&key).unwrap_or(Rat::ZERO) + c;
    if !sum.is_zero() {
        p.insert(key, sum);
    }
}

fn plus(a: &Poly, b: &Poly) -> Poly {
    let (mut out, small) = if a.len() >= b.len() { (a.clone(), b) } else { (b.clone(), a) };
    small.iter().for_each(|(k, c)| put(&mut out, k.clone(), c.clone()));
    out
}

fn times(a: &Poly, b: &Poly) -> Option<Poly> {
    if a.len() * b.len() > 16 * MANY {
        return None;
    }
    let mut out = Poly::new();
    for (k, c) in a {
        for (l, d) in b {
            let mut key: BTreeMap<Term, u32> = k.iter().cloned().collect_tree();
            l.iter().for_each(|(g, n)| *key.entry(g.clone()).or_insert(0) += n);
            circle(&mut out, key, c * d);
        }
    }
    (out.len() <= MANY).then_some(out)
}

/// 項を足す。$\sin^2u$ があれば $1-\cos^2u$ に開く
fn circle(out: &mut Poly, mut key: BTreeMap<Term, u32>, c: Rat) {
    let sine = key.iter().find(|(g, n)| **n >= 2 && matches!(g, Term::Fn(Func::Sin, _))).map(|(g, _)| g.clone());
    let Some(Term::Fn(_, u)) = &sine else { return put(out, key.into_iter().collect(), c) };
    let s = Term::Fn(Func::Sin, u.clone());
    let left = key[&s] - 2;
    if left == 0 {
        key.remove(&s);
    } else {
        key.insert(s, left);
    }
    let mut other = key.clone();
    circle(out, key, c.clone());
    *other.entry(Term::Fn(Func::Cos, u.clone())).or_insert(0) += 2;
    circle(out, other, -c);
}

/// 有理式（分子・分母）。`plain` は、文字・sin・cos のほかの式（√・e^x など）を 1 つの文字と見たら偽になる
struct Reader {
    plain: bool,
}

impl Reader {
    fn power(&self, p: &Poly, n: u32) -> Option<Poly> {
        (0..n).try_fold(one(), |out, _| times(&out, p))
    }

    fn read(&mut self, t: &Term) -> Option<(Poly, Poly)> {
        let letter = |t: &Term| (Poly::from([(vec![(t.clone(), 1)], Rat::ONE)]), one());
        Some(match t {
            Term::Num(_) if t.is_zero() => (Poly::new(), one()),
            Term::Num(q) => (Poly::from([(Vec::new(), q.clone())]), one()),
            Term::Sym(_) | Term::Fn(Func::Sin | Func::Cos, _) => letter(t),
            Term::Add(v) => {
                let mut out = (Poly::new(), one());
                for x in v {
                    let (n, d) = self.read(x)?;
                    out = if out.1 == d { (plus(&out.0, &n), d) } else { (plus(&times(&out.0, &d)?, &times(&n, &out.1)?), times(&out.1, &d)?) };
                }
                out
            }
            Term::Mul(v) => {
                let mut out = (one(), one());
                for x in v {
                    let (n, d) = self.read(x)?;
                    out = (times(&out.0, &n)?, times(&out.1, &d)?);
                }
                out
            }
            Term::Pow(b, e) => {
                let whole = (-32..=32).find(|k| **e == Term::int(*k));
                let Some(n) = whole else {
                    self.plain = false;
                    return Some(letter(t));
                };
                let (p, q) = self.read(b)?;
                let k = n.unsigned_abs() as u32;
                let (p, q) = (self.power(&p, k)?, self.power(&q, k)?);
                if n >= 0 { (p, q) } else { (q, p) }
            }
            Term::Tuple(_) | Term::List(_) | Term::Matrix(..) => return None,
            _ => {
                self.plain = false;
                letter(t)
            }
        })
    }
}

fn written(p: &Poly) -> Term {
    add(p.iter().map(|(k, c)| mul(std::iter::once(Term::Num(c.clone())).chain(k.iter().map(|(g, n)| pow(g.clone(), Term::int(i64::from(*n))))).collect())).collect())
}

/// 文字と sin・cos の多項式なら、その標準形（割り算の残る式・√ などの入った式は None）
pub(crate) fn polynomial(t: &Term) -> Option<Term> {
    let mut r = Reader { plain: true };
    let (p, q) = r.read(t)?;
    let constant = q.get(&Vec::new()).filter(|_| q.len() == 1)?;
    r.plain.then(|| written(&p.iter().map(|(k, c)| (k.clone(), c / constant)).collect_tree()))
}

/// 分子が標準形で 0 になるか（なら恒等的に 0）
pub(crate) fn vanishes(t: &Term) -> bool {
    Reader { plain: true }.read(t).is_some_and(|(p, q)| p.is_empty() && !q.is_empty())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::eval::Params;

    fn term(text: &str) -> Term {
        crate::exact::vanish::term(text, &Params::new()).unwrap().0
    }

    #[test]
    fn circles_are_reduced() {
        for zero in ["sin(x)^2+cos(x)^2-1", "sin(x)^4-cos(x)^4+2cos(x)^2-1", "(x+y)/(x*y)-1/x-1/y", "x/(sin(y)^2+cos(y)^2)-x"] {
            assert!(vanishes(&term(zero)), "{zero}");
        }
        for other in ["sin(x)^2+cos(x)^2+1", "sin(x)^2-cos(x)^2", "x*y", "1/x+1/y", "sin(x)^2+cos(y)^2-1"] {
            assert!(!vanishes(&term(other)), "{other}");
        }
        assert_eq!(polynomial(&term("x*(sin(y)^2+cos(y)^2)")), Some(term("x")));
        assert_eq!(polynomial(&term("1/x")), None);
        assert_eq!(polynomial(&term("sqrt(x)")), None);
    }
}
