//! 区間の上の最大・最小（上限・下限）の、丸めない値。主張の判定だけで使う: 数値の道の値は f64 に丸まるので、
//! $\max_{t\in[0,1]}(t+2^{-70}t)=1$ や $\sup_{t\in[0,30]}\tanh t=1$ が真に見える。
//!
//! 読むのは、区間の上でつながっていて値の範囲が端と停留点で決まるものだけ: 有理数の係数の多項式（端と導関数の根）と、その
//! 定数倍・定数との和・単調な関数・$\sin$・$\cos$・絶対値・整数乗を重ねたもの

use super::convert::Converter;
use super::diff::subst;
use super::poly::to_poly;
use super::term::{add, call, mul, neg, pow, sub, Atom, Term};
use super::{Budget, Stop};
use crate::functions::Func;
use crate::parser::Expr;

/// 範囲の端・値。無限なら、その符号
#[derive(Clone)]
enum End {
    At(Term),
    Far(i32),
}

use End::{At, Far};

fn stop(why: &str) -> Stop {
    Stop::NotFound(why.into())
}

/// 数の符号。有理数・平方根の和はちょうど、ほかは値の幅が 0 をまたがないときだけ
pub(super) fn sign(t: &Term) -> Option<i32> {
    if t.is_zero() {
        return Some(0);
    }
    super::algebraic::of_term(t).map(|q| q.sign()).or_else(|| super::values::real_sign(t))
}

/// a − b の符号
fn order(a: &End, b: &End) -> Result<i32, Stop> {
    Ok(match (a, b) {
        (At(a), At(b)) => sign(&sub(a.clone(), b.clone())).ok_or_else(|| stop("最大・最小の候補の大小が決まりません"))?,
        (Far(a), Far(b)) => (a - b).signum(),
        (Far(a), At(_)) => *a,
        (At(_), Far(b)) => -b,
    })
}

/// 大きい方（`max` でなければ小さい方）
fn pick(max: bool, all: Vec<End>) -> Result<End, Stop> {
    let mut all = all.into_iter();
    let first = all.next().ok_or_else(|| stop("最大・最小の候補がありません"))?;
    all.try_fold(first, |best, v| Ok(if (order(&v, &best)? > 0) == max && order(&v, &best)? != 0 { v } else { best }))
}

fn flipped(v: End) -> End {
    match v {
        At(t) => At(neg(t)),
        Far(s) => Far(-s),
    }
}

fn varies(t: &Term, x: &str) -> bool {
    super::circle::uses(t, x)
}

/// 記法 `@max`・`@min`・`@sup`・`@inf`（開いた端の最大・最小が取られないときは、数値の道が先に断っている）
/// `attained` は、取られる値だけ（最大・最小）か
pub(super) fn handler(c: &mut Converter, max: bool, attained: bool, var: &str, args: &[Expr], body: &Expr) -> Result<Term, Stop> {
    if !c.as_written {
        return Err(stop("最大・最小は、まだ厳密に計算できません"));
    }
    let [lo, hi, ..] = args else { return Err(stop("最大・最小の範囲")) };
    let mut end = |e: &Expr| match e.infinity_sign() {
        Some(s) => Ok(Far(s)),
        None => c.term(e).map(At),
    };
    let span = [end(lo)?, end(hi)?];
    if order(&span[0], &span[1])? >= 0 {
        return Err(stop("範囲が空か、1 点です"));
    }
    let f = c.symbols(&[var.to_string()], |c| c.term(body))?;
    // 周期の比が無理数の波の和は、上限・下限だけ（取られるかは分からない）
    if let (false, true, Term::Add(v)) = (attained, span.iter().any(|e| matches!(e, Far(_))), &super::commands::expand(&f)) {
        if let Some(t) = super::torus::bound(v, var, max) {
            return Ok(t);
        }
    }
    // 取られなくてよい上限は、端の極限と停留点の値から（$x^{100}e^{-x}$）
    if !attained && max {
        let end = |e: &End| match e {
            At(t) => super::uniform::End::At(t.clone()),
            Far(s) => super::uniform::End::Far(*s),
        };
        if let Some(Ok(t)) = super::uniform::sup_limit(&f, var, "#none", [end(&span[0]), end(&span[1])]) {
            return Ok(t);
        }
    }
    match peak(&f, var, &span, max)? {
        At(t) => Ok(t),
        Far(_) => Err(stop("最大・最小は有限の値ではありません")),
    }
}

/// 式 `f` の、区間 `span` の上の上限（`max` でなければ下限）
fn peak(f: &Term, x: &str, span: &[End; 2], max: bool) -> Result<End, Stop> {
    if !varies(f, x) {
        return Ok(At(f.clone()));
    }
    if let Some(p) = to_poly(f, x) {
        return of_poly(f, &p, x, span, max);
    }
    let unknown = || stop("この形の最大・最小は、まだ厳密に計算できません");
    // 定数との和・定数倍は、文字のある所だけ
    let one = |v: &[Term]| -> Option<(Vec<Term>, Term)> {
        let (with, rest): (Vec<Term>, Vec<Term>) = v.iter().cloned().partition(|t| varies(t, x));
        let [inner] = with.as_slice() else { return None };
        Some((rest, inner.clone())).filter(|(rest, _)| rest.iter().all(Term::is_number))
    };
    match f {
        Term::Add(v) => {
            let (rest, inner) = one(v).ok_or_else(unknown)?;
            Ok(match peak(&inner, x, span, max)? {
                At(t) => At(super::commands::expand(&add(rest.into_iter().chain([t]).collect()))),
                far => far,
            })
        }
        Term::Mul(v) => {
            let (rest, inner) = one(v).ok_or_else(unknown)?;
            let k = mul(rest);
            let s = sign(&k).filter(|s| *s != 0).ok_or_else(unknown)?;
            Ok(match peak(&inner, x, span, max == (s > 0))? {
                At(t) => At(super::commands::expand(&mul(vec![k, t]))),
                Far(w) => Far(w * s),
            })
        }
        Term::Pow(b, u) if **b == Term::Atom(Atom::E) => Ok(match peak(u, x, span, max)? {
            At(t) => At(pow((**b).clone(), t)),
            Far(1) => Far(1),
            Far(_) => At(Term::zero()),
        }),
        Term::Pow(b, k) => {
            let k = k.as_rat().and_then(super::num::as_int).and_then(|k| u32::try_from(&k).ok()).filter(|k| *k > 0).ok_or_else(unknown)?;
            let raised = |v: End| match v {
                At(t) => At(pow(t, Term::int(k.into()))),
                Far(s) => Far(if k % 2 == 0 { 1 } else { s }),
            };
            Ok(raised(if k % 2 == 0 { size(b, x, span, max)? } else { peak(b, x, span, max)? }))
        }
        Term::Fn(Func::Abs, a) if a.len() == 1 => size(&a[0], x, span, max),
        Term::Fn(f @ (Func::Sin | Func::Cos), a) if a.len() == 1 => wave(*f, [peak(&a[0], x, span, false)?, peak(&a[0], x, span, true)?], max),
        // 増える関数と、±∞ での値
        Term::Fn(f @ (Func::Tanh | Func::Erf | Func::Atan | Func::Sinh), a) if a.len() == 1 => Ok(match (peak(&a[0], x, span, max)?, f) {
            (At(t), _) => At(call(*f, vec![t])),
            (Far(s), Func::Sinh) => Far(s),
            (Far(s), Func::Atan) => At(mul(vec![Term::rat(s.into(), 2), Term::Atom(Atom::Pi)])),
            (Far(s), _) => At(Term::int(s.into())),
        }),
        _ => Err(unknown()),
    }
}

/// |u| の上限・下限
fn size(u: &Term, x: &str, span: &[End; 2], max: bool) -> Result<End, Stop> {
    let (low, high) = (peak(u, x, span, false)?, peak(u, x, span, true)?);
    let zero = At(Term::zero());
    if max {
        return pick(true, vec![high, flipped(low)]);
    }
    if order(&low, &zero)? >= 0 {
        return Ok(low);
    }
    Ok(if order(&high, &zero)? <= 0 { flipped(high) } else { zero })
}

/// 角が `low` から `high` までを動くときの、sin・cos の上限・下限: 山（谷）の角が入れば ±1、入らなければ端の値
fn wave(f: Func, [low, high]: [End; 2], max: bool) -> Result<End, Stop> {
    let top = Term::int(if max { 1 } else { -1 });
    let (At(a), At(b)) = (&low, &high) else { return Ok(At(top)) };
    let from = super::ball::value(a, 64).ok().map(|v| v.to_f64().0).filter(|v| v.abs() < 1e12).ok_or_else(|| stop("角が大きすぎます"))?;
    // 山は sin なら π/2、cos なら 0（谷は −π/2・π）に 2π の整数倍を足した角。半回転を単位にした奇数・偶数で数える
    let first: i64 = match (f, max) {
        (Func::Sin, true) => 1,
        (Func::Sin, false) => -1,
        (_, true) => 0,
        (_, false) => 2,
    };
    let near = ((from / std::f64::consts::FRAC_PI_2 - first as f64) / 4.0).ceil() as i64;
    for k in near - 1..=near + 1 {
        let at = At(mul(vec![Term::rat(first + 4 * k, 2), Term::Atom(Atom::Pi)]));
        if order(&at, &low)? >= 0 && order(&high, &at)? >= 0 {
            return Ok(At(top));
        }
    }
    pick(max, vec![At(call(f, vec![a.clone()])), At(call(f, vec![b.clone()]))])
}

/// 多項式: 端（無限の側では極限）と、導関数の根での値
fn of_poly(f: &Term, p: &super::poly::Poly, x: &str, span: &[End; 2], max: bool) -> Result<End, Stop> {
    let mut all = Vec::new();
    let value = |t: &Term| At(super::commands::expand(&subst(f, x, t)));
    for end in span {
        all.push(match end {
            At(t) => value(t),
            Far(s) => Far(super::num::sign(&p.lc()) * if p.deg() % 2 == 0 { 1 } else { *s }),
        });
    }
    if p.deg() > 1 {
        for t in super::solve::real_poly_roots(&p.deriv(), &Budget::new(20_000))? {
            let at = At(t.clone());
            if order(&at, &span[0])? > 0 && order(&span[1], &at)? > 0 {
                all.push(value(&t));
            }
        }
    }
    pick(max, all)
}
