//! 積分の中身の根号 $\sqrt{c(1\pm\cos\theta)}$・$\sqrt{c(1\pm\sin\theta)}$ を、半角の公式で外す。
//!
//! 曲線の長さ $\int\sqrt{x'^2+y'^2}\,dt$ を定義のまま書くと、転がる円・ハート形の曲線では中身が $\sqrt{2-2\cos t}$ の形になる。
//! 原始関数は $\lvert\sin\frac t2\rvert$ にすると求まる（折れ目で区間を分けるのは [`super::definite`]）:
//!
//! - $1+\cos\theta=2\cos^2\frac\theta2$、$1-\cos\theta=2\sin^2\frac\theta2$
//! - $1+\sin\theta=2\cos^2(\frac\theta2-\frac\pi4)$、$1-\sin\theta=2\sin^2(\frac\theta2-\frac\pi4)$
//!
//! どれも、どの実数 $\theta$ でも等しい式。根号の中が 0 以上なのは $c>0$ のときなので、$c$ は正の数だけ。

use super::num::{Nat, Rat};
use super::term::{add, call, mul, pow, Atom, Term};
use super::vanish::simple_kept;
use crate::functions::Func;

fn has(t: &Term, x: &str) -> bool {
    match t {
        Term::Sym(s) => s == x,
        Term::Num(_) | Term::Atom(_) => false,
        Term::Add(v) | Term::Mul(v) | Term::Fn(_, v) | Term::Tuple(v) | Term::List(v) | Term::Matrix(_, _, v) => v.iter().any(|a| has(a, x)),
        Term::Pow(b, e) => has(b, x) || has(e, x),
    }
}

/// `d·cos θ`・`d·sin θ` の d・関数・θ
fn wave(t: &Term) -> Option<(Rat, Func, Term)> {
    let one = |t: &Term| match t {
        Term::Fn(f @ (Func::Cos | Func::Sin), a) if a.len() == 1 => Some((*f, a[0].clone())),
        _ => None,
    };
    if let Some((f, a)) = one(t) {
        return Some((Rat::ONE, f, a));
    }
    let Term::Mul(v) = t else { return None };
    let [Term::Num(d), w] = v.as_slice() else { return None };
    one(w).map(|(f, a)| (d.clone(), f, a))
}

/// $c(1\pm\cos\theta)$・$c(1\pm\sin\theta)$ なら、$2c$ と、2 乗すると残りになる関数
fn square(t: &Term) -> Option<(Rat, Term)> {
    let Term::Add(v) = t else { return None };
    let [p, q] = v.as_slice() else { return None };
    let (c, (d, f, angle)) = match (p, q) {
        (Term::Num(c), w) | (w, Term::Num(c)) => (c.clone(), wave(w)?),
        _ => return None,
    };
    if c <= Rat::ZERO || (d != c && d != -c.clone()) {
        return None;
    }
    let half = mul(vec![Term::rat(1, 2), angle]);
    let turned = if f == Func::Sin { add(vec![half, mul(vec![Term::rat(-1, 4), Term::Atom(Atom::Pi)])]) } else { half };
    let root = call(if d == c { Func::Cos } else { Func::Sin }, vec![turned]);
    Some((c * Rat::from(2), root))
}

/// 根号（$q$ の分母が 2 のべき）を外した式。外せるものが無ければ None
pub(crate) fn opened(f: &Term, x: &str) -> Option<Term> {
    fn walk(t: &Term, x: &str, hit: &mut bool) -> Term {
        if !has(t, x) {
            return t.clone();
        }
        match t {
            Term::Pow(b, e) => {
                if let Term::Num(q) = &**e {
                    if *q.denominator() == Nat::from(2u8) {
                        if let Some((c, root)) = square(b).or_else(|| square(&simple_kept(b))) {
                            *hit = true;
                            return mul(vec![pow(Term::Num(c), (**e).clone()), pow(call(Func::Abs, vec![root]), Term::Num(q * Rat::from(2)))]);
                        }
                    }
                }
                pow(walk(b, x, hit), walk(e, x, hit))
            }
            Term::Add(v) => add(v.iter().map(|t| walk(t, x, hit)).collect()),
            Term::Mul(v) => mul(v.iter().map(|t| walk(t, x, hit)).collect()),
            Term::Fn(g, v) => call(*g, v.iter().map(|t| walk(t, x, hit)).collect()),
            _ => t.clone(),
        }
    }
    let mut hit = false;
    let out = walk(f, x, &mut hit);
    hit.then_some(out)
}
