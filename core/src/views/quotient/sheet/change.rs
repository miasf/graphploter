//! 文字を動かしたとき（$x\mapsto x+g$・$z\mapsto az$）、式の値がどれだけ変わるかを、式のまま計算する。
//!
//! 商の生成元で動かして値が変わらなければ、値は代表の取り方によらない。三角関数・指数関数の周期、切り捨て、絶対値、定数倍のどれも同じ規則で進む:
//! 部分の変わり方（足される定数か、掛かる定数）が分かれば、全体の変わり方が分かる。分からなければ、分からないと答える（[`Change::unknown`]）

use super::super::{negative, whole, zero};
use crate::exact::diff::subst;
use crate::exact::term::{add, call, div, is_positive_number, mul, neg, pow, re_im, sub, Atom, Term};
use crate::functions::Func;

/// 射影空間の倍率 λ と、その共役の文字
pub(super) const LAMBDA: &str = "λ′";
const LAMBDA_BAR: &str = "λ″";

/// 式の値の変わり方: `shift` は足される定数、`times` は掛かる定数（どちらも、そう書けるときだけ）
#[derive(Debug, Clone)]
pub(super) struct Change {
    pub shift: Option<Term>,
    pub times: Option<Term>,
    /// 値が共役になるか（$z\mapsto\bar z$ で、係数が実数の式）
    pub mirror: bool,
}

impl Change {
    pub fn same() -> Change {
        Change { shift: Some(Term::zero()), times: Some(Term::one()), mirror: false }
    }

    pub fn unknown() -> Change {
        Change { shift: None, times: None, mirror: false }
    }

    /// 共役になる
    pub fn mirrored() -> Change {
        Change { mirror: true, ..Change::unknown() }
    }

    /// 定数 c を足す
    pub fn plus(c: Term) -> Change {
        Change { times: None, shift: Some(c), mirror: false }.settled()
    }

    /// 定数 c を掛ける
    pub fn by(c: Term) -> Change {
        Change { times: Some(c), shift: None, mirror: false }.settled()
    }

    pub fn is_same(&self) -> bool {
        self.shift.as_ref().is_some_and(|s| free(s) && vanishes(s)) || self.times.as_ref().is_some_and(one)
    }

    fn settled(self) -> Change {
        if self.is_same() { Change::same() } else { self }
    }
}

/// 文字（λ も）を含まない数か
fn free(t: &Term) -> bool {
    match t {
        Term::Sym(_) => false,
        Term::Num(_) | Term::Atom(_) => true,
        Term::Add(v) | Term::Mul(v) | Term::Fn(_, v) | Term::Tuple(v) | Term::List(v) | Term::Matrix(_, _, v) => v.iter().all(free),
        Term::Pow(b, e) => free(b) && free(e),
    }
}

fn one(t: &Term) -> bool {
    t.is_one() || free(t) && equal(t, &Term::one())
}

pub(super) fn equal(a: &Term, b: &Term) -> bool {
    a == b || free(a) && free(b) && vanishes(&sub(a.clone(), b.clone()))
}

/// 数が 0 か（複素数も）
pub(super) fn vanishes(t: &Term) -> bool {
    t.is_zero()
        || match re_im(t) {
            Some((re, im)) => zero(&re) && zero(&im),
            None => crate::exact::ball::is_zero(t, &mut Vec::new()).unwrap_or(false),
        }
}

/// 式が文字 `vars` を使うか
pub(super) fn uses(t: &Term, vars: &[String]) -> bool {
    match t {
        Term::Sym(s) => vars.contains(s),
        Term::Num(_) | Term::Atom(_) => false,
        Term::Add(v) | Term::Mul(v) | Term::Fn(_, v) | Term::Tuple(v) | Term::List(v) | Term::Matrix(_, _, v) => v.iter().any(|a| uses(a, vars)),
        Term::Pow(b, e) => uses(b, vars) || uses(e, vars),
    }
}

/// 共役（数と λ）
fn conjugate(t: &Term) -> Option<Term> {
    if free(t) {
        return re_im(t).map(|(re, im)| sub(re, mul(vec![im, Term::Atom(Atom::I)])));
    }
    Some(match t {
        Term::Sym(s) if s == LAMBDA => Term::Sym(LAMBDA_BAR.into()),
        Term::Sym(s) if s == LAMBDA_BAR => Term::Sym(LAMBDA.into()),
        Term::Mul(v) => mul(v.iter().map(conjugate).collect::<Option<Vec<_>>>()?),
        Term::Pow(b, e) if e.as_rat().is_some() => pow(conjugate(b)?, (**e).clone()),
        _ => return None,
    })
}

/// 絶対値
fn length(t: &Term) -> Option<Term> {
    Some(root(&mul(vec![t.clone(), conjugate(t)?])))
}

/// 0 以上の数と λ λ̄ の積の平方根
fn root(t: &Term) -> Term {
    let half = Term::rat(1, 2);
    match t {
        Term::Mul(v) => mul(v.iter().map(root).collect()),
        Term::Pow(b, e) if !free(t) => pow((**b).clone(), mul(vec![(**e).clone(), half])),
        t => pow(t.clone(), half),
    }
}

/// 正の実数と分かる倍率か（$\lambda\bar\lambda$ のべきも）
fn positive(t: &Term) -> bool {
    if free(t) {
        return is_positive_number(t) || re_im(t).is_some_and(|(re, im)| zero(&im) && !zero(&re) && !negative(&re));
    }
    let Term::Mul(v) = t else { return false };
    v.iter().filter(|x| free(x)).all(positive) && conjugate(t).is_some_and(|c| c == *t)
}

/// 式 `t` の変わり方。`moved` は文字ごとの変わり方
pub(super) fn of(t: &Term, vars: &[String], moved: &[Change]) -> Change {
    if !uses(t, vars) {
        // 実数の定数は、共役でも同じ
        let real = re_im(t).is_some_and(|p| zero(&p.1));
        return Change { mirror: real && moved.iter().any(|m| m.mirror), ..Change::same() };
    }
    let go = |t: &Term| of(t, vars, moved);
    let all_mirror = |v: &[Term]| moved.iter().any(|m| m.mirror) && v.iter().all(|t| go(t).mirror);
    match t {
        Term::Sym(s) => vars.iter().position(|v| v == s).map_or_else(Change::same, |k| moved[k].clone()),
        Term::Add(v) => {
            let all: Vec<Change> = v.iter().map(go).collect();
            let shift = all.iter().map(|c| c.shift.clone()).collect::<Option<Vec<_>>>().map(add);
            let times = all[0].times.clone().filter(|f| all.iter().all(|c| c.times.as_ref().is_some_and(|g| equal(f, g))));
            Change { shift, times, mirror: all_mirror(v) }.settled()
        }
        Term::Mul(v) => {
            let all: Vec<Change> = v.iter().map(go).collect();
            let times = all.iter().map(|c| c.times.clone()).collect::<Option<Vec<_>>>().map(mul);
            let moving: Vec<usize> = (0..v.len()).filter(|&k| uses(&v[k], vars)).collect();
            // 定数 × 式
            let shift = match moving.as_slice() {
                [k] => all[*k].shift.clone().map(|s| mul(v.iter().enumerate().map(|(j, x)| if j == *k { s.clone() } else { x.clone() }).collect())),
                _ => None,
            };
            Change { shift, times, mirror: all_mirror(v) }.settled()
        }
        Term::Pow(b, e) => {
            let (cb, ce) = (go(b), go(e));
            if cb.is_same() && ce.is_same() {
                return Change::same();
            }
            if !uses(e, vars) {
                let whole_power = e.as_rat().is_some_and(|q| *q.denominator() == crate::exact::num::Nat::ONE);
                return match cb.times {
                    Some(f) if whole_power || positive(&f) => Change::by(pow(f, (**e).clone())),
                    None if whole_power && cb.mirror => Change::mirrored(),
                    _ => Change::unknown(),
                };
            }
            match ce.shift {
                Some(s) if !uses(b, vars) => Change::by(pow((**b).clone(), s)),
                None if ce.mirror && is_positive_number(b) => Change::mirrored(),
                _ => Change::unknown(),
            }
        }
        Term::Fn(f, args) => {
            let all: Vec<Change> = args.iter().map(go).collect();
            if all.iter().all(Change::is_same) {
                return Change::same();
            }
            function(*f, args, &all, vars).unwrap_or_else(Change::unknown)
        }
        Term::Tuple(v) | Term::List(v) | Term::Matrix(_, _, v) => {
            if v.iter().all(|x| go(x).is_same()) { Change::same() } else { Change::unknown() }
        }
        Term::Num(_) | Term::Atom(_) => Change::same(),
    }
}

fn function(f: Func, args: &[Term], all: &[Change], vars: &[String]) -> Option<Change> {
    use Func::*;
    let minus = || neg(Term::one());
    let flipped = |c: &Change| c.times.as_ref().is_some_and(|t| equal(t, &minus()));
    let real = |t: &Term| re_im(t).filter(|p| zero(&p.1)).map(|p| p.0);
    // 周期で割った数が整数か
    let turns = |s: &Term, by: Term| real(&div(s.clone(), by)).is_some_and(|q| whole(&q));
    if f == Mod {
        let [_, m] = args else { return None };
        let s = all[0].shift.as_ref().filter(|_| !uses(m, vars) && !vanishes(m))?;
        return turns(s, m.clone()).then(Change::same);
    }
    let [c] = all else { return None };
    if c.mirror && !c.is_same() {
        return match f {
            Re | Abs => Some(Change::same()),
            Im | Arg => Some(Change::by(minus())),
            Sin | Cos | Sinh | Cosh | Exp | Conj | Tan | Tanh => Some(Change::mirrored()),
            _ => None,
        };
    }
    let full = || mul(vec![Term::int(2), Term::Atom(Atom::Pi)]);
    match f {
        Sin | Cos => {
            if let Some(s) = &c.shift {
                if turns(s, full()) {
                    return Some(Change::same());
                }
                if turns(s, Term::Atom(Atom::Pi)) {
                    return Some(Change::by(minus()));
                }
            }
            flipped(c).then(|| if f == Cos { Change::same() } else { Change::by(minus()) })
        }
        Tan | Cot => {
            if c.shift.as_ref().is_some_and(|s| turns(s, Term::Atom(Atom::Pi))) {
                return Some(Change::same());
            }
            flipped(c).then(|| Change::by(minus()))
        }
        Sec | Csc if c.shift.as_ref().is_some_and(|s| turns(s, full())) => Some(Change::same()),
        Sinh | Tanh | Asin | Atan | Asinh | Atanh if flipped(c) => Some(Change::by(minus())),
        Cosh | Sinc if flipped(c) => Some(Change::same()),
        Exp => c.shift.clone().map(|s| Change::by(pow(Term::Atom(Atom::E), s))),
        Abs => c.times.as_ref().and_then(length).map(Change::by),
        Floor | Ceil | Round => c.shift.as_ref().and_then(real).filter(whole).map(Change::plus),
        Conj => {
            let out = Change { shift: c.shift.as_ref().filter(|s| free(s)).and_then(conjugate), times: c.times.as_ref().and_then(conjugate), mirror: false };
            Some(out.settled())
        }
        Re | Im => {
            let shift = c.shift.as_ref().and_then(re_im).map(|p| if f == Re { p.0 } else { p.1 });
            let times = c.times.clone().filter(|t| positive(t) || free(t) && real(t).is_some());
            Some(Change { shift, times, mirror: false }.settled())
        }
        Sign | Arg if c.times.as_ref().is_some_and(positive) => Some(Change::same()),
        Ln | Log10 => c.times.clone().filter(|t| free(t) && positive(t)).map(|t| Change::plus(call(f, vec![t]))),
        _ => None,
    }
}

/// 文字に値を入れる（値の中に同じ文字があってもよいように、いったん別の文字にしてから、全部を同時に）
pub(super) fn put(t: &Term, vars: &[String], values: &[Term]) -> Term {
    let mixed = vars.len() > 1 && values.iter().any(|x| uses(x, vars));
    if !mixed {
        return vars.iter().zip(values).fold(t.clone(), |t, (v, x)| subst(&t, v, x));
    }
    let own: Vec<String> = (0..vars.len()).map(|k| format!("put{k}′")).collect();
    let apart = vars.iter().zip(&own).fold(t.clone(), |t, (v, o)| subst(&t, v, &Term::Sym(o.clone())));
    own.iter().zip(values).fold(apart, |t, (o, x)| subst(&t, o, x))
}

/// 文字ごとの次数（定数の係数の多項式のときだけ）
pub(super) fn degrees(t: &Term, vars: &[String]) -> Option<Vec<u32>> {
    let none = || vec![0; vars.len()];
    if !uses(t, vars) {
        return Some(none());
    }
    match t {
        Term::Sym(s) => Some(vars.iter().map(|v| u32::from(v == s)).collect()),
        Term::Add(v) => v.iter().map(|x| degrees(x, vars)).try_fold(none(), |a, d| Some(a.iter().zip(d?).map(|(x, y)| *x.max(&y)).collect())),
        Term::Mul(v) => v.iter().map(|x| degrees(x, vars)).try_fold(none(), |a, d| Some(a.iter().zip(d?).map(|(x, y)| x + y).collect())),
        Term::Pow(b, e) => {
            let k = e.as_rat().and_then(crate::exact::num::as_int).and_then(|k| u32::try_from(&k).ok()).filter(|k| *k <= 200)?;
            Some(degrees(b, vars)?.into_iter().map(|d| d * k).collect())
        }
        _ => None,
    }
}

/// 1 次式 $\sum c_jx_j+c_0$ の係数と定数
pub(super) fn linear(t: &Term, vars: &[String]) -> Option<(Vec<Term>, Term)> {
    let d = degrees(t, vars)?;
    if d.iter().any(|d| *d > 1) {
        return None;
    }
    // 番号の文字に 1、ほかに 0 を入れた値
    let at = |on: &[usize]| put(t, vars, &(0..vars.len()).map(|j| if on.contains(&j) { Term::one() } else { Term::zero() }).collect::<Vec<_>>());
    let base = at(&[]);
    let coefs: Vec<Term> = (0..vars.len()).map(|k| sub(at(&[k]), base.clone())).collect();
    // xy の項があれば、2 つに 1 を入れた値が合わない。3 つ以上の積の項は、ありうる文字の全部で確かめる
    let all: Vec<usize> = (0..vars.len()).collect();
    let mut sets: Vec<Vec<usize>> = (0..vars.len()).flat_map(|i| (0..i).map(move |j| vec![i, j])).collect();
    sets.push(all);
    let fits = sets.iter().all(|s| equal(&at(s), &add(s.iter().map(|k| coefs[*k].clone()).chain([base.clone()]).collect())));
    fits.then_some((coefs, base))
}
