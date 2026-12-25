//! ほかの演算から移る法則と、小さい整数での反例（文書 43 の OP5）。
//!
//! - $x\star y=\varphi^{-1}(\varphi(x)+\varphi(y)+c)$ の形（$\sqrt[3]{x^3+y^3}$・$\ln(e^x+e^y)$・$\sqrt{x^2+y^2}$）で、$\varphi$ が台で 1 対 1 なら、
//!   $\psi=\varphi+c$ について $\psi(x\star y)=\psi(x)+\psi(y)$。両辺を $\psi$ で写して比べると、結合と交換は足し算（積の形なら掛け算）から移る。
//!   外側の関数から $\varphi$ の候補を 1 つ作り、中身が本当に $\varphi(x)+\varphi(y)+c$ かは、式の計算で確かめる
//! - 反例は、台に入る小さい整数の組を順に入れて、左右の値が違うと決まったものだけ。見つからないことは、何の理由にもしない

use super::laws::asked;
use super::solved::{denominators, engine, minus, told, vanishes, work, Body};
use crate::eval::Params;
use crate::exact::commands::expand;
use crate::exact::diff::subst_checked;
use crate::exact::num::{sign, Rat};
use crate::exact::term::{call, mul, odd_index, pow, Atom, Term};
use crate::functions::Func;
use crate::limits_state::say;

/// $\varphi$（文字 `a` の式）と、移る先が掛け算か
pub(super) struct Carried {
    pub(super) phi: Term,
    pub(super) product: bool,
    /// 演算の式の、$e^{\cdots}$ の形（書いた式が $x^{\ln y}$ のとき）
    pub(super) written: Option<Term>,
    /// 外側の関数 $\varphi^{-1}$（文字 `a` の式）と、$c$
    back: Option<(Term, Term)>,
}

/// 外側の関数の逆 φ が、台で 1 対 1 になる条件
enum Where {
    /// 実数の全部
    Anywhere,
    /// 0 以上
    Nonnegative,
    /// 正
    Positive,
}

/// 外側の関数 g を外した中身・g の逆 φ・φ が 1 対 1 になる所・g（文字 `x` の式）
fn peeled(f: &Term, x: &Term) -> Option<(Term, Term, Where, Term)> {
    let root = |n: Term, u: &Term| Some((u.clone(), pow(x.clone(), n.clone()), Where::Anywhere, call(Func::Surd, vec![x.clone(), n])));
    match f {
        Term::Fn(Func::Surd, v) if v.len() == 2 && odd_index(&v[1]).is_some_and(|n| n > 1) => root(v[1].clone(), &v[0]),
        Term::Fn(Func::Cbrt, v) => root(Term::int(3), &v[0]),
        Term::Fn(Func::Ln, v) => Some((v[0].clone(), pow(Term::Atom(Atom::E), x.clone()), Where::Anywhere, call(Func::Ln, vec![x.clone()]))),
        Term::Pow(b, u) if matches!(**b, Term::Atom(Atom::E)) => Some(((**u).clone(), call(Func::Ln, vec![x.clone()]), Where::Positive, pow(Term::Atom(Atom::E), x.clone()))),
        Term::Pow(u, q) => {
            let q = q.as_rat()?;
            let place = if sign(q) > 0 { Where::Nonnegative } else { Where::Positive };
            Some(((**u).clone(), pow(x.clone(), Term::Num(Rat::ONE / q)), place, pow(x.clone(), Term::Num(q.clone()))))
        }
        _ => None,
    }
}

/// 演算が、足し算か掛け算から移ったものか（成分 1 つの台だけ）
pub(super) fn carried(b: &Body, params: &Params) -> Option<Carried> {
    let [f] = b.formula() else { return None };
    let (a, p) = (b.letters(0).remove(0), b.letters(1).remove(0));
    // x^{ln y} = e^{ln x ln y}（x > 0）
    let written = match f {
        Term::Pow(u, q) if !matches!(**u, Term::Atom(Atom::E)) && q.as_rat().is_none() => Some(pow(Term::Atom(Atom::E), mul(vec![(**q).clone(), call(Func::Ln, vec![(**u).clone()])]))),
        _ => None,
    };
    let (inner, phi, place, outer) = peeled(written.as_ref().unwrap_or(f), &a)?;
    let at = |v: &Term| subst_checked(&phi, "a", v).ok();
    let other = at(&p)?;
    let extra = expand(&minus(&minus(&inner, &phi), &other));
    let sum = extra.as_rat().filter(|c| sign(c) >= 0 || matches!(place, Where::Anywhere) && !matches!(f, Term::Fn(Func::Ln, _)));
    let product = sum.is_none() && vanishes(&minus(&inner, &mul(vec![phi.clone(), other])), 1);
    if sum.is_none() && !product {
        return None;
    }
    let low = match place {
        Where::Anywhere => true,
        Where::Nonnegative => asked(&format!("{}a>=0", b.all(1)), params).holds(),
        Where::Positive => asked(&format!("{}a>0", b.all(1)), params).holds(),
    };
    let shift = sum.map_or(Term::zero(), |c| Term::Num(c.clone()));
    let phi = sum.map_or(phi.clone(), |c| crate::exact::term::add(vec![phi.clone(), Term::Num(c.clone())]));
    low.then_some(Carried { phi, product, written, back: Some((outer, shift)) })
}

/// 奇数乗根の中の n 乗を外す: $\sqrt[3]{-a^3}=-a$
fn rooted(t: &Term) -> Term {
    let Term::Fn(Func::Surd, v) = t else { return t.clone() };
    let (c, rest) = crate::exact::term::split_coeff(&v[0]);
    match &rest {
        Term::Pow(b, n) if **n == v[1] && (c == Rat::ONE || c == -Rat::ONE) => mul(vec![Term::Num(c), (**b).clone()]),
        _ => t.clone(),
    }
}

impl Carried {
    /// 傾きから作った φ（外側の関数は分からない）
    pub(super) fn plain(phi: Term, product: bool) -> Carried {
        Carried { phi, product, written: None, back: None }
    }

    /// $\varphi^{-1}(w)$（`w` は、$c$ を足す前の φ の値）
    fn back(&self, w: impl FnOnce(&Term) -> Term) -> Option<Term> {
        let (outer, shift) = self.back.as_ref()?;
        subst_checked(outer, "a", &w(shift)).ok().map(|t| rooted(&expand(&t)))
    }

    /// 足し算の 0・掛け算の 1 に移る元。台にあれば、φ が 1 対 1 なので単位元
    pub(super) fn unit(&self) -> Option<Term> {
        self.back(|c| if self.product { Term::one() } else { crate::exact::term::neg(c.clone()) })
    }

    /// $-\varphi(a)$・$1/\varphi(a)$ に移る元。全部の $a$ で台に入れば、逆元の式
    pub(super) fn inverse(&self) -> Option<Term> {
        self.back(|c| if self.product { pow(self.phi.clone(), Term::int(-1)) } else { expand(&minus(&crate::exact::term::neg(self.phi.clone()), c)) })
    }

    /// φ の文（注）
    pub(super) fn note(&self) -> String {
        let phi = subst_checked(&self.phi, "a", &Term::Sym("x".into())).map(|t| say::term(&t)).unwrap_or_default();
        let (sign, name) = if self.product { ("·", "かけ算") } else { (" + ", "足し算") };
        format!("φ(x) = {phi} とおくと φ(x ⋆ y) = φ(x){sign}φ(y)。φ で写せば、ふつうの{name}")
    }
}

/// 反例を先に探す演算か: 指数や関数の中に文字があり、恒等の計算で決めにくい
pub(super) fn unusual(b: &Body) -> bool {
    fn hard(t: &Term) -> bool {
        match t {
            Term::Fn(..) => true,
            Term::Pow(b, e) => e.as_rat().is_none() || hard(b),
            Term::Add(v) | Term::Mul(v) => v.iter().any(hard),
            _ => false,
        }
    }
    b.formula().iter().any(hard)
}

/// 試す整数（小さい順。同じ大きさなら正から）
const TRIED: [i64; 7] = [1, 2, 3, 0, -1, -2, 4];

/// 結合（`many` = 3）・交換（2）の反例の文。`sign`: 演算の記号
pub(super) fn counterexample(b: &Body, many: usize, sign: &str, params: &Params) -> Option<String> {
    counterexample_at(b, many, params).map(|(v, l, r)| {
        let n: Vec<String> = v.iter().map(|t| told(std::slice::from_ref(t))).collect();
        let put = v.iter().zip(["a", "b", "c"]).map(|(t, n)| format!("{n} = {}", told(std::slice::from_ref(t)))).collect::<Vec<_>>().join(", ");
        let shown = |t: &str| if t.starts_with('−') { format!("({t})") } else { t.to_string() };
        let n: Vec<String> = n.iter().map(|t| shown(t)).collect();
        let (l, r) = (told(&l), told(&r));
        if many == 2 {
            format!("{put}: {} {sign} {} = {l}、{} {sign} {} = {r}", n[0], n[1], n[1], n[0])
        } else {
            format!("{put}: ({} {sign} {}) {sign} {} = {l}、{} {sign} ({} {sign} {}) = {r}", n[0], n[1], n[2], n[0], n[1], n[2])
        }
    })
}

/// 反例の元と、左右の値
pub(super) fn counterexample_at(b: &Body, many: usize, params: &Params) -> Option<(Vec<Term>, Vec<Term>, Vec<Term>)> {
    if b.size() != 1 {
        return None;
    }
    let all: Vec<Term> = TRIED.iter().map(|v| Term::int(*v)).filter(|t| b.has(std::slice::from_ref(t), params)).collect();
    let n = all.len();
    // 値: 台に入ることも確かめる（入らない組は、法則の反例にしない）
    let at = |x: &[Term], y: &[Term]| -> Option<Vec<Term>> {
        let v: Vec<Term> = work(|| b.at(x, y))?.iter().map(expand).collect();
        (v.iter().all(|t| !crate::exact::term::has_i(t) && denominators(t).iter().all(|d| !d.is_zero())) && engine(&v).len() < 200).then_some(v)
    };
    for k in 0..n.pow(many as u32) {
        let v: Vec<Term> = (0..many).rev().map(|j| all[k / n.pow(j as u32) % n].clone()).collect();
        let one = |j: usize| std::slice::from_ref(&v[j]);
        let sides = if many == 2 {
            at(one(0), one(1)).zip(at(one(1), one(0)))
        } else {
            at(one(0), one(1)).and_then(|w| at(&w, one(2))).zip(at(one(1), one(2)).and_then(|w| at(one(0), &w)))
        };
        let Some((l, r)) = sides else { continue };
        if l == r || !b.has(&l, params) || !b.has(&r, params) {
            continue;
        }
        let apart = match (l[0].as_rat(), r[0].as_rat()) {
            (Some(l), Some(r)) => l != r,
            _ => crate::algebra::settled_truth(&format!("({})=({})", engine(&l), engine(&r)), params) == Some(false),
        };
        if apart {
            return Some((v, l, r));
        }
    }
    None
}
