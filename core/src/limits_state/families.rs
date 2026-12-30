//! 文字の入った定積分のうち、文字の式で書けるもの（[`super::each_letter`] の部品）。
//!
//! - **ガンマ**: $\int_0^\infty Cx^{p}e^{-cx^r}dx=\frac Crc^{-\frac{p+1}r}\Gamma\left(\frac{p+1}r\right)$（$c>0$、$p+1>0$）
//! - **ベータ**: $\int_0^1Cx^p(1-x)^qdx=C\frac{\Gamma(p+1)\Gamma(q+1)}{\Gamma(p+q+2)}$（$p+1>0$、$q+1>0$）
//! - **累乗**: $\int_\alpha^\beta Cx^pdx=C\frac{\beta^{p+1}-\alpha^{p+1}}{p+1}$（$p+1\ne0$。端が 0・∞ なら $p+1$ の符号も見る）
//! - **三角関数の累乗**: $\int_0^{\pi/2}C\sin^px\cos^qx\,dx=\frac C2\cdot\frac{\Gamma(\frac{p+1}2)\Gamma(\frac{q+1}2)}{\Gamma(\frac{p+q}2+1)}$（$p+1>0$、$q+1>0$）
//! - **有理関数と振動**: $\int_{-\infty}^\infty\frac{C\cos kx}{x^2+c}dx=\frac{C\pi}{\sqrt c}e^{-\lvert k\rvert\sqrt c}$（$c>0$、$k$ はどの実数でも。$(0,\infty)$ は半分）
//! - **相似変換**: $x=a^ku$ と置くと $a$ が $a^m$ だけになるもの。$\int_{-\infty}^\infty\frac{dx}{x^2+a^2}=a^{-1}\int_{-\infty}^\infty\frac{du}{u^2+1}$
//!
//! 条件（$p+1>0$ など）は、文字の範囲の**どこでも**成り立つと分かるときだけ使う。

use super::each_letter::Letter;
use crate::eval::Params;
use crate::exact::assume::{sign, Assumptions, Props, Sign};
use crate::exact::convert::Converter;
use crate::exact::diff::subst_checked;
use crate::exact::num::{self, Rat};
use crate::exact::term::{add, call, mul, neg, pow, Atom, Term};
use crate::exact::{ball, circle::uses, vanish};
use crate::functions::Func;
use crate::parser::{BinOp, Expr};

/// 計算の中での、$a=s^2$ の s
const ROOT: &str = "#s";

/// 1 次式 `t` の、文字の範囲での符号（どこでも正なら 1、どこでも負なら −1）
pub(super) fn sign_everywhere(t: &Term, letters: &[Letter]) -> Option<i32> {
    let t = crate::exact::commands::expand(t);
    let parts = if let Term::Add(v) = t { v } else { vec![t] };
    // 下限と上限（None は無限大）と、その値をとるか
    let (mut lo, mut hi) = (Some((Rat::ZERO, true)), Some((Rat::ZERO, true)));
    let plus = |a: &mut Option<(Rat, bool)>, b: Option<(Rat, bool)>| {
        *a = match (a.take(), b) {
            (Some((p, c)), Some((q, d))) => Some((p + q, c && d)),
            _ => None,
        };
    };
    for p in parts {
        let (c, rest) = crate::exact::term::split_coeff(&p);
        if rest.is_one() {
            plus(&mut lo, Some((c.clone(), true)));
            plus(&mut hi, Some((c, true)));
            continue;
        }
        let Term::Sym(n) = &rest else { return None };
        let l = letters.iter().find(|l| l.name == *n)?;
        let end = |e: &super::pointwise::End| -> Option<Option<(Rat, bool)>> {
            match e {
                None => Some(None),
                Some((t, shut)) => Some(Some((t.as_rat()?.clone() * &c, *shut))),
            }
        };
        let (mut a, mut b) = (end(&l.lo)?, end(&l.hi)?);
        if num::sign(&c) < 0 {
            std::mem::swap(&mut a, &mut b);
        }
        plus(&mut lo, a);
        plus(&mut hi, b);
    }
    let zero = |q: &Rat| num::sign(q) == 0;
    if lo.is_some_and(|(q, shut)| num::sign(&q) > 0 || zero(&q) && !shut) {
        return Some(1);
    }
    hi.is_some_and(|(q, shut)| num::sign(&q) < 0 || zero(&q) && !shut).then_some(-1)
}

/// 積の因子を、$C\,x^p\,(1-x)^q\,e^{-cx^r}$ に分ける
struct Parts {
    front: Term,
    power: Term,
    other: Term,
    rate: Option<(Term, Rat)>,
}

fn parts(t: &Term, x: &str) -> Option<Parts> {
    let factors = if let Term::Mul(v) = t { v.clone() } else { vec![t.clone()] };
    let own = Term::Sym(x.into());
    let rest = add(vec![Term::one(), neg(own.clone())]);
    let (mut front, mut power, mut other, mut rate) = (Vec::new(), Vec::new(), Vec::new(), None);
    for f in factors {
        let (base, index) = if let Term::Pow(b, e) = &f { ((**b).clone(), (**e).clone()) } else { (f.clone(), Term::one()) };
        if !uses(&f, x) {
            front.push(f);
        } else if base == own && !uses(&index, x) {
            power.push(index);
        } else if base == rest && !uses(&index, x) {
            other.push(index);
        } else if base == Term::Atom(Atom::E) && rate.is_none() {
            let inner = if let Term::Mul(v) = &index { v.clone() } else { vec![index.clone()] };
            let (with, without): (Vec<Term>, Vec<Term>) = inner.into_iter().partition(|t| uses(t, x));
            let r = match with.as_slice() {
                [t] if *t == own => Rat::ONE,
                [Term::Pow(b, e)] if **b == own => e.as_rat()?.clone(),
                _ => return None,
            };
            if num::sign(&r) <= 0 {
                return None;
            }
            rate = Some((neg(mul(without)), r));
        } else {
            return None;
        }
    }
    Some(Parts { front: mul(front), power: add(power), other: add(other), rate })
}

fn assumed(letters: &[Letter], props: &[Props]) -> Assumptions {
    let mut a = Assumptions::new();
    for (l, p) in letters.iter().zip(props) {
        a.set(&l.name, *p);
    }
    a
}

/// 定積分の値を、文字の式で（ガンマ・ベータ・累乗）
pub(super) fn closed(e: &Expr, letters: &[Letter], props: &[Props], params: &Params) -> Option<Term> {
    let Expr::Binder { op, var, args, body } = e else { return None };
    let [lo, hi] = args.as_slice() else { return None };
    if op != "int" || letters.iter().any(|l| l.name == *var) {
        return None;
    }
    let defs = crate::expand::current_defs();
    let whole_line = lo.infinity_sign() == Some(-1) && hi.infinity_sign() == Some(1);
    let read = |e: &Expr, inner: bool| {
        let mut c = Converter::new(&defs, params);
        for (l, p) in letters.iter().zip(props) {
            c.hold(&l.name, Term::Sym(l.name.clone()), *p);
        }
        if inner && whole_line {
            c.hold(var, Term::Sym(var.clone()), Props::REAL);
        } else if inner {
            c.hold(var, Term::Sym(var.clone()), Props::POSITIVE);
        }
        c.term(e).ok()
    };
    if whole_line {
        let t = read(body, true)?;
        if let Some(v) = bell(&t, var, letters, props) {
            return Some(v);
        }
    }
    if let Some(v) = waved(&read(body, true)?, var, (lo.infinity_sign(), read(lo, false), hi.infinity_sign()), letters, props) {
        return Some(v);
    }
    if read(lo, false).is_some_and(|t| t.is_zero()) && read(hi, false) == Some(mul(vec![Term::rat(1, 2), Term::Atom(Atom::Pi)])) {
        return turned(&read(body, true)?, var, letters);
    }
    // 下の端は 0 以上の数、上の端はそれより大きい数か ∞
    let a = read(lo, false)?.as_rat()?.clone();
    let b = if hi.infinity_sign() == Some(1) { None } else { Some(read(hi, false)?.as_rat()?.clone()) };
    if num::sign(&a) < 0 || b.as_ref().is_some_and(|b| num::sign(&(b.clone() - &a)) <= 0) {
        return None;
    }
    let whole = crate::exact::commands::expand(&read(body, true)?);
    let one = |t: &Term| one_part(t, var, &a, b.as_ref(), letters, props);
    one(&read(body, true)?).or_else(|| if let Term::Add(v) = &whole { v.iter().map(one).collect::<Option<Vec<_>>>().map(add) } else { one(&whole) })
}

fn one_part(t: &Term, x: &str, a: &Rat, b: Option<&Rat>, letters: &[Letter], props: &[Props]) -> Option<Term> {
    let p = parts(t, x)?;
    let up = add(vec![p.power.clone(), Term::one()]);
    let positive = |t: &Term| sign_everywhere(t, letters) == Some(1);
    let gamma = |t: Term| call(Func::Gamma, vec![t]);
    let from_zero = num::sign(a) == 0;
    if let Some((c, r)) = &p.rate {
        if !from_zero || b.is_some() || !p.other.is_zero() || !positive(&up) || sign(c, &assumed(letters, props)) != Sign::Pos {
            return None;
        }
        let k = mul(vec![up, Term::Num(Rat::ONE / r)]);
        return Some(mul(vec![p.front, Term::Num(Rat::ONE / r), pow(c.clone(), neg(k.clone())), gamma(k)]));
    }
    if !p.other.is_zero() {
        let second = add(vec![p.other.clone(), Term::one()]);
        if !from_zero || b != Some(&Rat::ONE) || !positive(&up) || !positive(&second) {
            return None;
        }
        let all = add(vec![up.clone(), second.clone()]);
        return Some(mul(vec![p.front, gamma(up), gamma(second), pow(gamma(all), Term::int(-1))]));
    }
    let way = sign_everywhere(&up, letters)?;
    // 端の 0 では p+1 > 0、端の ∞ では p+1 < 0
    if from_zero && way < 0 || b.is_none() && way > 0 {
        return None;
    }
    let at = |q: &Rat| if *q == Rat::ONE { Term::one() } else { pow(Term::Num(q.clone()), up.clone()) };
    let top = b.map_or(Term::zero(), at);
    let bottom = if from_zero { Term::zero() } else { at(a) };
    Some(mul(vec![p.front, add(vec![top, neg(bottom)]), pow(up, Term::int(-1))]))
}

/// $\int_0^{\pi/2}C\sin^px\cos^qx\,dx$
fn turned(t: &Term, x: &str, letters: &[Letter]) -> Option<Term> {
    let own = Term::Sym(x.into());
    let (mut front, mut p, mut q) = (Vec::new(), Vec::new(), Vec::new());
    for f in if let Term::Mul(v) = t { v.clone() } else { vec![t.clone()] } {
        let (base, index) = if let Term::Pow(b, e) = &f { ((**b).clone(), (**e).clone()) } else { (f.clone(), Term::one()) };
        if !uses(&f, x) {
            front.push(f);
        } else if !uses(&index, x) && base == call(Func::Sin, vec![own.clone()]) {
            p.push(index);
        } else if !uses(&index, x) && base == call(Func::Cos, vec![own.clone()]) {
            q.push(index);
        } else {
            return None;
        }
    }
    let half = |v: Vec<Term>| mul(vec![Term::rat(1, 2), add(v.into_iter().chain([Term::one()]).collect())]);
    let (a, b) = (half(p), half(q));
    if [&a, &b].iter().any(|t| sign_everywhere(t, letters) != Some(1)) {
        return None;
    }
    let gamma = |t: Term| call(Func::Gamma, vec![crate::exact::commands::expand(&t)]);
    front.extend([Term::rat(1, 2), gamma(a.clone()), gamma(b.clone()), pow(gamma(add(vec![a, b])), Term::int(-1))]);
    Some(mul(front))
}

/// $\int_{-\infty}^\infty P(x)\,e^{-\alpha x^2+\beta x+\gamma}dx$（P は多項式、$\alpha>0$）。P が定数なら $\cos(kx+\varphi)$・$\sin(kx+\varphi)$ を掛けた形も。
/// $x=u+\frac\beta{2\alpha}$ と平方完成して、$\int u^{2j}e^{-\alpha u^2}du=\Gamma(j+\frac12)\,\alpha^{-j-\frac12}$ の和にする
fn bell(t: &Term, x: &str, letters: &[Letter], props: &[Props]) -> Option<Term> {
    let expand = crate::exact::commands::expand;
    let own = Term::Sym(x.into());
    // x の多項式の、次数ごとの係数（4 次まで）
    let graded = |t: &Term| -> Option<Vec<Term>> {
        let mut out = vec![Vec::new(); 5];
        let t = expand(t);
        for piece in if let Term::Add(v) = t { v } else { vec![t] } {
            let (with, without): (Vec<Term>, Vec<Term>) = if let Term::Mul(v) = piece { v } else { vec![piece] }.into_iter().partition(|f| uses(f, x));
            let k = match with.as_slice() {
                [] => 0,
                [f] if *f == own => 1,
                [Term::Pow(b, e)] if **b == own => (1..=4usize).find(|k| **e == Term::int(*k as i64))?,
                _ => return None,
            };
            out[k].push(mul(without));
        }
        Some(out.into_iter().map(add).collect())
    };
    let known = assumed(letters, props);
    let one = |t: &Term| -> Option<Term> {
        let (mut front, mut index, mut wave) = (Vec::new(), Vec::new(), None);
        for f in if let Term::Mul(v) = t { v.clone() } else { vec![t.clone()] } {
            match &f {
                Term::Pow(b, e) if **b == Term::Atom(Atom::E) => index.push((**e).clone()),
                Term::Fn(g @ (Func::Cos | Func::Sin), u) if wave.is_none() && uses(&f, x) => wave = Some((*g, graded(u.first()?)?)),
                _ => front.push(f),
            }
        }
        let q = graded(&add(index))?;
        let a = neg(q[2].clone());
        if !q[3].is_zero() || !q[4].is_zero() || sign(&a, &known) != Sign::Pos {
            return None;
        }
        let quarter = mul(vec![Term::rat(1, 4), pow(a.clone(), Term::int(-1))]);
        let middle = mul(vec![Term::int(2), q[1].clone(), quarter.clone()]);
        let raise = |t: Term| pow(Term::Atom(Atom::E), expand(&t));
        let p = graded(&mul(front))?;
        let square = |t: &Term| pow(t.clone(), Term::int(2));
        let area = |j: i64| mul(vec![call(Func::Gamma, vec![Term::rat(j + 1, 2)]), pow(a.clone(), Term::rat(-(j + 1), 2))]);
        if let Some((g, u)) = wave {
            if p[1..].iter().chain(&u[2..]).any(|c| !c.is_zero()) || !crate::exact::assume::is_real(&u[1], &known) || !crate::exact::assume::is_real(&q[1], &known) {
                return None;
            }
            let size = raise(add(vec![q[0].clone(), mul(vec![add(vec![square(&q[1]), neg(square(&u[1]))]), quarter])]));
            let turn = call(g, vec![add(vec![mul(vec![u[1].clone(), middle]), u[0].clone()])]);
            return Some(mul(vec![p[0].clone(), area(0), size, turn]));
        }
        let mut sum = Vec::new();
        for (k, c) in p.iter().enumerate().filter(|(_, c)| !c.is_zero()) {
            let mut choose = 1i64;
            for j in 0..=k {
                if j % 2 == 0 {
                    let rest = if j == k { Term::one() } else { pow(middle.clone(), Term::int((k - j) as i64)) };
                    sum.push(mul(vec![c.clone(), Term::int(choose), rest, area(j as i64)]));
                }
                choose = choose * (k - j) as i64 / (j as i64 + 1);
            }
        }
        Some(mul(vec![raise(add(vec![q[0].clone(), mul(vec![square(&q[1]), quarter])])), add(sum)]))
    };
    one(t).or_else(|| if let Term::Add(v) = expand(t) { v.iter().map(one).collect::<Option<Vec<_>>>().map(add) } else { None })
}

/// 実数全体の積分の平行移動: $f(x-a)$ の形なら、文字 `a` を 0 にしてよい
pub(super) fn shifted(e: &Expr, a: &str, letters: &[Letter], props: &[Props], params: &Params) -> Option<Expr> {
    let Expr::Binder { op, var, args, body } = e else { return None };
    let [lo, hi] = args.as_slice() else { return None };
    if op != "int" || lo.infinity_sign() != Some(-1) || hi.infinity_sign() != Some(1) || !body.uses_var(a) || letters.iter().any(|l| l.name == *var) {
        return None;
    }
    let defs = crate::expand::current_defs();
    let mut known = assumed(letters, props);
    known.set(var, Props::REAL);
    let read = |e: &Expr| {
        let mut c = Converter::new(&defs, params);
        for (l, p) in letters.iter().zip(props) {
            c.hold(&l.name, Term::Sym(l.name.clone()), *p);
        }
        c.hold(var, Term::Sym(var.clone()), Props::REAL);
        c.term(e).ok().filter(|t| !t.has_division_by_zero())
    };
    let still = body.substitute(&|v| (v == a).then_some(Expr::Num(0.0)));
    let g = read(&still)?;
    let fits = [BinOp::Add, BinOp::Sub].into_iter().any(|way| {
        let moved = body.substitute(&|v| (v == var).then(|| Expr::Bin(way, Box::new(Expr::Var(var.clone())), Box::new(Expr::Var(a.into())))));
        read(&moved).is_some_and(|h| h == g || matches!(vanish::decide(&crate::exact::commands::expand(&add(vec![h, neg(g.clone())])), &known, &[], &Params::new()), vanish::Zero::Always(false)))
    });
    fits.then(|| Expr::Binder { op: op.clone(), var: var.clone(), args: args.clone(), body: Box::new(still) })
}

/// $\int\frac{C\cos kx}{x^2+c}dx$（実数全体か、$x\ge0$）
fn waved(t: &Term, x: &str, (down, lo, up): (Option<i32>, Option<Term>, Option<i32>), letters: &[Letter], props: &[Props]) -> Option<Term> {
    let half = lo.is_some_and(|t| t.is_zero());
    if up != Some(1) || !half && down != Some(-1) {
        return None;
    }
    let own = Term::Sym(x.into());
    let (mut front, mut rate, mut below) = (Vec::new(), None, None);
    for f in if let Term::Mul(v) = t { v.clone() } else { vec![t.clone()] } {
        match &f {
            f if !uses(f, x) => front.push(f.clone()),
            Term::Fn(Func::Cos, u) if rate.is_none() => {
                let k = mul(vec![u.first()?.clone(), pow(own.clone(), Term::int(-1))]);
                rate = Some(Some(k).filter(|k| !uses(k, x))?);
            }
            Term::Pow(b, e) if **e == Term::int(-1) && below.is_none() => {
                let c = add(vec![(**b).clone(), neg(pow(own.clone(), Term::int(2)))]);
                below = Some(Some(c).filter(|c| !uses(c, x))?);
            }
            _ => return None,
        }
    }
    let known = assumed(letters, props);
    let (k, c) = (rate?, below?);
    if sign(&c, &known) != Sign::Pos || !crate::exact::assume::is_real(&k, &known) {
        return None;
    }
    let root = crate::exact::assume::refine(&pow(c, Term::rat(1, 2)), &known);
    let size = crate::exact::assume::refine(&call(Func::Abs, vec![k]), &known);
    front.extend([Term::Atom(Atom::Pi), pow(root.clone(), Term::int(-1)), pow(Term::Atom(Atom::E), neg(mul(vec![size, root])))]);
    if half {
        front.push(Term::rat(1, 2));
    }
    Some(mul(front))
}

/// 相似変換 $x=a^ku$ で、正の文字 `a` を積分の外へ
pub(super) fn scaled(e: &Expr, a: &str, letters: &[Letter], props: &[Props], params: &Params) -> Option<Expr> {
    let Expr::Binder { op, var, args, body } = e else { return None };
    let [lo, hi] = args.as_slice() else { return None };
    if op != "int" || !e.uses_var(a) || letters.iter().any(|l| l.name == *var) {
        return None;
    }
    let defs = crate::expand::current_defs();
    let at_one = |e: &Expr| e.substitute(&|v| (v == a).then_some(Expr::Num(1.0)));
    let raised = |e: &Expr| e.substitute(&|v| (v == a).then(|| power(Expr::Var(ROOT.into()), 2.0)));
    let read = |e: &Expr| {
        let mut c = Converter::new(&defs, params);
        for (l, p) in letters.iter().zip(props).filter(|(l, _)| l.name != a) {
            c.hold(&l.name, Term::Sym(l.name.clone()), *p);
        }
        c.hold(ROOT, Term::Sym(ROOT.into()), Props::POSITIVE);
        c.hold(var, Term::Sym(var.clone()), Props::REAL);
        c.term(e).ok().filter(|t| !t.has_division_by_zero())
    };
    let mut known = assumed(letters, props);
    known.set(ROOT, Props::POSITIVE);
    known.set(var, Props::REAL);
    let same = |p: Term, q: Term| p == q || matches!(vanish::decide(&crate::exact::commands::expand(&add(vec![p, neg(q)])), &known, &[], &Params::new()), vanish::Zero::Always(false));
    let g = read(&at_one(body))?;
    let root = Term::Sym(ROOT.into());
    for j in [2i64, -2, 1, -1, 4] {
        let size = pow(root.clone(), Term::int(j));
        let end = |e: &Expr| e.infinity_sign().is_some() || matches!((read(&raised(e)), read(&at_one(e))), (Some(p), Some(q)) if same(p.clone(), mul(vec![q.clone(), size.clone()])));
        if !end(lo) || !end(hi) {
            continue;
        }
        let moved = body.substitute(&|v| (v == var).then(|| Expr::Bin(BinOp::Mul, Box::new(power(Expr::Var(ROOT.into()), j as f64)), Box::new(Expr::Var(var.clone())))));
        let Some(h) = read(&raised(&moved)) else { continue };
        let h = mul(vec![pulled(&h), size.clone()]);
        // s の指数を、数を入れて見当を付ける
        let ratio = |s: i64, u: Rat| -> Option<f64> {
            let put = |t: &Term| -> Option<f64> {
                let mut t = subst_checked(t, ROOT, &Term::int(s)).ok()?;
                t = subst_checked(&t, var, &Term::Num(u.clone())).ok()?;
                for (l, k) in letters.iter().filter(|l| l.name != a).zip(1i64..) {
                    t = subst_checked(&t, &l.name, &Term::int(k)).ok()?;
                }
                Some(ball::value(&t, 64).ok()?.to_f64().0)
            };
            Some((put(&h)? / put(&g)?).abs().ln() / (s as f64).ln())
        };
        let Some(m) = [Rat::ONE / Rat::from(3), Rat::from(2)].into_iter().find_map(|u| ratio(3, u).filter(|m| m.is_finite())) else { continue };
        let k = m.round();
        if (m - k).abs() > 1e-9 || k.abs() > 40.0 || !same(h.clone(), mul(vec![g.clone(), pow(root.clone(), Term::int(k as i64))])) {
            continue;
        }
        let rest = Expr::Binder { op: op.clone(), var: var.clone(), args: vec![at_one(lo), at_one(hi)], body: Box::new(at_one(body)) };
        let half = Expr::Bin(BinOp::Div, Box::new(Expr::Num(k)), Box::new(Expr::Num(2.0)));
        return Some(Expr::Bin(BinOp::Mul, Box::new(Expr::Bin(BinOp::Pow, Box::new(Expr::Var(a.into())), Box::new(half))), Box::new(rest)));
    }
    None
}

/// 累乗の底から、$s>0$ の累乗をくくり出す: $\sqrt{s^4-s^4u^2}=s^2\sqrt{1-u^2}$
fn pulled(t: &Term) -> Term {
    match t {
        Term::Add(v) => add(v.iter().map(pulled).collect()),
        Term::Mul(v) => mul(v.iter().map(pulled).collect()),
        Term::Pow(b, e) if uses(b, ROOT) && !matches!(&**b, Term::Sym(_)) => {
            let open = crate::exact::commands::expand(b);
            let parts = if let Term::Add(v) = &open { v.clone() } else { vec![open.clone()] };
            let root = Term::Sym(ROOT.into());
            // 項ごとの s の指数（どれも同じ整数のときだけ）
            let index = |t: &Term| -> Option<Rat> {
                let factors = if let Term::Mul(v) = t { v.clone() } else { vec![t.clone()] };
                let own: Vec<Rat> = factors.iter().filter(|f| uses(f, ROOT)).map(|f| match f {
                    f if *f == root => Some(Rat::ONE),
                    Term::Pow(b, k) if **b == root => k.as_rat().cloned(),
                    _ => None,
                }).collect::<Option<_>>()?;
                match own.as_slice() {
                    [] => Some(Rat::ZERO),
                    [k] => Some(k.clone()),
                    _ => None,
                }
            };
            let Some(d) = index(&parts[0]).filter(|d| num::sign(d) != 0 && parts.iter().all(|p| index(p).as_ref() == Some(d))) else { return t.clone() };
            let less = pow(root.clone(), Term::Num(-d.clone()));
            let rest = add(parts.iter().map(|p| mul(vec![p.clone(), less.clone()])).collect());
            mul(vec![pow(root, mul(vec![Term::Num(d), (**e).clone()])), pow(rest, (**e).clone())])
        }
        t => t.clone(),
    }
}

/// 引数の差が整数のガンマ関数を、いちばん小さい引数のものにそろえる: $\Gamma(a+1)=a\,\Gamma(a)$。
/// 数の累乗は底を素数に（$4^n=2^{2n}$）。引数が 2 倍の仲間は、先に $\Gamma(2z)=\frac{2^{2z-1}}{\sqrt\pi}\Gamma(z)\Gamma(z+\frac12)$ で開く
pub(super) fn level(t: &Term) -> Term {
    /// 引数を、数でない部分と数に
    fn split(u: &Term) -> (Term, Rat) {
        let u = crate::exact::commands::expand(u);
        let parts = if let Term::Add(v) = u { v } else { vec![u] };
        let (numbers, rest): (Vec<Term>, Vec<Term>) = parts.into_iter().partition(|p| p.as_rat().is_some());
        (add(rest), numbers.iter().filter_map(Term::as_rat).fold(Rat::ZERO, |a, b| a + b))
    }
    fn walk(t: &Term, f: &mut dyn FnMut(&Term) -> Option<Term>) -> Term {
        if let Some(n) = f(t) {
            return n;
        }
        match t {
            Term::Add(v) => add(v.iter().map(|t| walk(t, f)).collect()),
            Term::Mul(v) => mul(v.iter().map(|t| walk(t, f)).collect()),
            Term::Pow(b, e) => pow(walk(b, f), walk(e, f)),
            t => t.clone(),
        }
    }
    // 正の定数の積の累乗は、因子ごとに: √(2π) = √2 √π
    let t = &walk(t, &mut |t| {
        let Term::Pow(b, e) = t else { return None };
        let Term::Mul(v) = &**b else { return None };
        let positive = |t: &Term| matches!(t, Term::Atom(Atom::Pi | Atom::E)) || t.as_rat().is_some_and(|q| num::sign(q) > 0);
        v.iter().all(positive).then(|| mul(v.iter().map(|t| pow(t.clone(), (**e).clone())).collect()))
    });
    let t = &walk(t, &mut |t| {
        let Term::Pow(b, e) = t else { return None };
        let q = b.as_rat().filter(|q| num::sign(q) > 0 && !q.is_int() || **q > Rat::ONE)?;
        if e.is_number() {
            return None;
        }
        let mut out = Vec::new();
        for (part, up) in [(q.numerator().to_string(), 1), (q.denominator().to_string(), -1)] {
            let mut rest: u64 = part.parse().ok().filter(|k| *k < 1 << 30)?;
            let mut d = 2;
            while rest > 1 {
                if d * d > rest {
                    d = rest;
                }
                let mut k = 0;
                while rest % d == 0 {
                    rest /= d;
                    k += up;
                }
                if k != 0 {
                    out.push(pow(Term::int(d as i64), crate::exact::commands::expand(&mul(vec![Term::int(k), (**e).clone()]))));
                }
                d += 1;
            }
        }
        Some(mul(out))
    });
    let gammas = |t: &Term| {
        let mut seen: Vec<(Term, Rat)> = Vec::new();
        walk(t, &mut |t| {
            if let Term::Fn(Func::Gamma, a) = t {
                seen.push(split(a.first()?));
            }
            None
        });
        seen
    };
    let seen = gammas(t);
    let t = &walk(t, &mut |t| {
        let Term::Fn(Func::Gamma, a) = t else { return None };
        let (rest, c) = split(a.first()?);
        let half = crate::exact::commands::expand(&mul(vec![Term::rat(1, 2), rest.clone()]));
        if rest.is_zero() || !seen.iter().any(|(r, _)| *r == half) {
            return None;
        }
        let z = add(vec![half, Term::Num(c / Rat::from(2))]);
        let two = pow(Term::int(2), add(vec![mul(vec![Term::int(2), z.clone()]), Term::int(-1)]));
        let next = add(vec![z.clone(), Term::rat(1, 2)]);
        Some(mul(vec![two, pow(Term::Atom(Atom::Pi), Term::rat(-1, 2)), call(Func::Gamma, vec![z]), call(Func::Gamma, vec![next])]))
    });
    let seen = gammas(t);
    walk(t, &mut |t| {
        let Term::Fn(Func::Gamma, a) = t else { return None };
        let (rest, c) = split(a.first()?);
        if rest.is_zero() {
            return None;
        }
        // 差が整数の仲間の中の、いちばん小さいもの
        let steps = seen.iter().filter(|(r, _)| *r == rest).filter_map(|(_, d)| num::as_int(&(c.clone() - d)).and_then(|k| i64::try_from(k).ok())).max()?;
        if !(1..=20).contains(&steps) {
            return None;
        }
        let low = c - Rat::from(steps);
        let at = |k: i64| add(vec![rest.clone(), Term::Num(low.clone() + Rat::from(k))]);
        Some(mul((0..steps).map(at).chain([call(Func::Gamma, vec![at(0)])]).collect()))
    })
}

/// 領域の積分の相似変換: 座標ごとに $x=a^ju$ と伸ばして、正の文字 `a` を積分の外へ
/// （$\iint_{x^2/a^2+y^2/b^2\le1}dxdy=a\iint_{u^2+y^2/b^2\le1}du\,dy$）
pub(super) fn stretched(e: &Expr, a: &str, letters: &[Letter], props: &[Props], params: &Params) -> Option<Expr> {
    let Expr::Op { op, args } = e else { return None };
    let (Expr::Tuple(point), Some(body)) = (args.first()?, args.last()) else { return None };
    let names: Vec<String> = point.iter().map(|p| if let Expr::Var(v) = p { Some(v.clone()) } else { None }).collect::<Option<_>>()?;
    if op != "intset" || args.len() < 3 || names.len() > 3 || !e.uses_var(a) || letters.iter().any(|l| names.contains(&l.name)) {
        return None;
    }
    // 条件を、0 と比べる式に
    let mut gaps: Vec<Expr> = Vec::new();
    for c in &args[1..args.len() - 1] {
        let rows = match c {
            Expr::Op { op, .. } if op.starts_with("mode:d_") => continue,
            Expr::Op { op, .. } if op.starts_with("rel:") => vec![c.clone()],
            Expr::Cond(f) => crate::exact::multiple::conditions(f, 0)?,
            _ => return None,
        };
        for row in rows {
            let Expr::Op { op, args } = row else { return None };
            if !op.strip_prefix("rel:")?.chars().all(|r| matches!(r, '<' | '≤' | '>' | '≥')) {
                return None;
            }
            gaps.extend(args.windows(2).map(|w| Expr::Bin(BinOp::Sub, Box::new(w[0].clone()), Box::new(w[1].clone()))));
        }
    }
    let defs = crate::expand::current_defs();
    let at_one = |e: &Expr| e.substitute(&|v| (v == a).then_some(Expr::Num(1.0)));
    let read = |e: &Expr| {
        let mut c = Converter::new(&defs, params);
        for (l, p) in letters.iter().zip(props).filter(|(l, _)| l.name != a) {
            c.hold(&l.name, Term::Sym(l.name.clone()), *p);
        }
        c.hold(ROOT, Term::Sym(ROOT.into()), Props::POSITIVE);
        for n in &names {
            c.hold(n, Term::Sym(n.clone()), Props::REAL);
        }
        c.term(e).ok().filter(|t| !t.has_division_by_zero())
    };
    let root = Term::Sym(ROOT.into());
    // h = sᵐ g の m
    let index = |h: &Term, g: &Term| -> Option<i64> {
        if g.is_zero() {
            return h.is_zero().then_some(0);
        }
        let put = |t: &Term, turn: i64| -> Option<f64> {
            let mut t = subst_checked(t, ROOT, &Term::int(3)).ok()?;
            for (n, k) in names.iter().zip(1i64..) {
                t = subst_checked(&t, n, &Term::rat(k + turn, 2 * k.unsigned_abs() + 5)).ok()?;
            }
            for (l, k) in letters.iter().filter(|l| l.name != a).zip(1i64..) {
                t = subst_checked(&t, &l.name, &Term::int(k)).ok()?;
            }
            Some(ball::value(&t, 64).ok()?.to_f64().0)
        };
        let m = (0..3).find_map(|turn| Some((put(h, turn)? / put(g, turn)?).abs().ln() / 3f64.ln()).filter(|m| m.is_finite()))?;
        let k = m.round();
        if (m - k).abs() > 1e-9 || k.abs() > 40.0 {
            return None;
        }
        let gap = add(vec![h.clone(), neg(mul(vec![g.clone(), pow(root.clone(), Term::int(k as i64))]))]);
        vanish::vanishes(&crate::exact::commands::expand(&gap)).then_some(k as i64)
    };
    let steps = [0i64, 2, 1, -2, -1];
    let ones: Vec<Term> = gaps.iter().chain([body]).map(|e| read(&at_one(e))).collect::<Option<_>>()?;
    for code in 0..steps.len().pow(names.len() as u32) {
        let by: Vec<i64> = (0..names.len()).map(|k| steps[code / steps.len().pow(k as u32) % steps.len()]).collect();
        let moved = |e: &Expr| {
            let e = e.substitute(&|v| (v == a).then(|| power(Expr::Var(ROOT.into()), 2.0)));
            let e = e.substitute(&|v| names.iter().position(|n| n == v).map(|k| Expr::Bin(BinOp::Mul, Box::new(power(Expr::Var(ROOT.into()), by[k] as f64)), Box::new(Expr::Var(v.into())))));
            read(&e).map(|t| pulled(&t))
        };
        let Some(all) = gaps.iter().chain([body]).zip(&ones).map(|(e, g)| index(&moved(e)?, g)).collect::<Option<Vec<i64>>>() else { continue };
        let m = all.last()? + by.iter().sum::<i64>();
        let rest = Expr::Op { op: op.clone(), args: args.iter().map(|e| if let Expr::Cond(f) = e { Expr::Cond(Box::new(f.rewrite_exprs(&|e| matches!(e, Expr::Var(v) if v == a).then_some(Expr::Num(1.0))))) } else { at_one(e) }).collect() };
        let half = Expr::Bin(BinOp::Div, Box::new(Expr::Num(m as f64)), Box::new(Expr::Num(2.0)));
        return Some(Expr::Bin(BinOp::Mul, Box::new(Expr::Bin(BinOp::Pow, Box::new(Expr::Var(a.into())), Box::new(half))), Box::new(rest)));
    }
    None
}

fn power(b: Expr, k: f64) -> Expr {
    Expr::Bin(BinOp::Pow, Box::new(b), Box::new(Expr::Num(k)))
}
