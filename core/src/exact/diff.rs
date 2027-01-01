//! 厳密値の道の微分と代入（計画 `docs/plan-exact-areas.md` の DF0）。
//!
//! 規則は `diff.rs`（今の道の記号微分）の表と同じ。表に無い関数は「見つからない」（今の道の中心差分の代わりは無い）。
//! 代入は作り直しながら行う（正規化と特別な値の表が効く: $\sin x$ に $x = \frac{\pi}{6}$ を入れると $\frac12$）

use super::term::{add, call, mul, neg, pow, Atom, Term};
use super::Stop;
use crate::functions::Func;

fn has(t: &Term, x: &str) -> bool {
    match t {
        Term::Sym(s) => s == x,
        Term::Num(_) | Term::Atom(_) => false,
        Term::Add(v) | Term::Mul(v) | Term::Fn(_, v) | Term::Tuple(v) | Term::List(v) | Term::Matrix(_, _, v) => v.iter().any(|a| has(a, x)),
        Term::Pow(b, e) => has(b, x) || has(e, x),
    }
}

/// 実数の文字で、値がいつも実数の式か（`diff.rs` の `real_valued` と同じ考え。分からなければ false）
fn real_valued(t: &Term) -> bool {
    match t {
        Term::Num(_) | Term::Sym(_) => true,
        Term::Atom(a) => !matches!(a, super::term::Atom::I),
        Term::Add(v) | Term::Mul(v) => v.iter().all(real_valued),
        Term::Pow(b, e) => {
            real_valued(b)
                && real_valued(e)
                && (e.as_rat().is_some_and(|q| *q.denominator() == super::num::Nat::from(1u8))
                    || matches!(**b, Term::Atom(super::term::Atom::E | super::term::Atom::Pi))
                    || b.as_rat().is_some_and(|q| super::num::sign(q) > 0))
        }
        Term::Fn(f, v) => match f {
            Func::Re | Func::Im | Func::Abs | Func::Arg => true,
            Func::Sin | Func::Cos | Func::Tan | Func::Sec | Func::Csc | Func::Cot | Func::Atan | Func::Sinh | Func::Cosh | Func::Tanh
            | Func::Asinh | Func::Exp | Func::Floor | Func::Ceil | Func::Round | Func::Sign | Func::Heaviside | Func::Surd | Func::Min
            | Func::Max | Func::Mod => v.iter().all(real_valued),
            _ => false,
        },
        _ => false,
    }
}

/// t の中の |u|（u が x を含み、実数の値だけと言えない式）のどれかが、x = v で実数でない（分からないも含む）か。
/// 微分の |u|′ = u u′/|u| は u が実数の所だけ正しいので、導関数をそういう点に入れるときは値を出さない（|√x|′ の x = −4。#344）
pub fn complex_abs_at(t: &Term, x: &str, v: &Term) -> bool {
    match t {
        Term::Fn(Func::Abs, a) if a.len() == 1 && has(&a[0], x) && !real_valued(&a[0]) => {
            let u = subst(&a[0], x, v);
            !super::term::re_im(&u).is_some_and(|(_, im)| im.is_zero()) || complex_abs_at(&a[0], x, v)
        }
        Term::Num(_) | Term::Atom(_) | Term::Sym(_) => false,
        Term::Add(a) | Term::Mul(a) | Term::Fn(_, a) | Term::Tuple(a) | Term::List(a) | Term::Matrix(_, _, a) => a.iter().any(|y| complex_abs_at(y, x, v)),
        Term::Pow(b, e) => complex_abs_at(b, x, v) || complex_abs_at(e, x, v),
    }
}

/// $\frac{d}{dx}t$
pub fn diff(t: &Term, x: &str) -> Result<Term, Stop> {
    if super::exhausted() {
        return Err(Stop::TimeUp);
    }
    // ベクトル・行列の微分は、動かないものでも零ベクトル（数の 0 にすると、内積 0·v がベクトルになる）
    if !has(t, x) && !matches!(t, Term::Tuple(_) | Term::List(_) | Term::Matrix(..)) {
        return Ok(Term::zero());
    }
    Ok(match t {
        Term::Sym(_) => Term::one(),
        Term::Add(v) => add(v.iter().map(|a| diff(a, x)).collect::<Result<_, _>>()?),
        Term::Mul(v) => {
            // 積の微分: Σ_i f_i' Π_{j≠i} f_j
            let mut parts = Vec::new();
            for i in 0..v.len() {
                if !has(&v[i], x) {
                    continue;
                }
                let mut fs: Vec<Term> = v.iter().enumerate().filter(|(j, _)| *j != i).map(|(_, f)| f.clone()).collect();
                fs.push(diff(&v[i], x)?);
                parts.push(mul(fs));
            }
            add(parts)
        }
        Term::Pow(b, e) => {
            let (b, e) = (&**b, &**e);
            if !has(e, x) {
                // (b^e)' = e b^{e−1} b'
                mul(vec![e.clone(), pow(b.clone(), add(vec![e.clone(), Term::int(-1)])), diff(b, x)?])
            } else if !has(b, x) {
                // (c^e)' = c^e ln c · e'
                mul(vec![t.clone(), call(Func::Ln, vec![b.clone()]), diff(e, x)?])
            } else {
                // (b^e)' = b^e (e' ln b + e b'/b)
                let a = mul(vec![diff(e, x)?, call(Func::Ln, vec![b.clone()])]);
                let c = mul(vec![e.clone(), diff(b, x)?, pow(b.clone(), Term::int(-1))]);
                mul(vec![t.clone(), add(vec![a, c])])
            }
        }
        // 実数の n 乗根（#165）: surd(u, n)′ = u′ / (n surd(u, n)^{n−1})
        Term::Fn(Func::Surd, args) if args.len() == 2 && !has(&args[1], x) => {
            let n = args[1].clone();
            let den = mul(vec![n.clone(), pow(t.clone(), add(vec![n, Term::int(-1)]))]);
            mul(vec![diff(&args[0], x)?, pow(den, Term::int(-1))])
        }
        // ベッセル関数の変数での微分（次数は x によらない）
        Term::Fn(f @ (Func::BesselJ | Func::BesselY | Func::BesselI | Func::BesselK), args) if args.len() == 2 && !has(&args[0], x) => {
            let at = |k: i64| call(*f, vec![add(vec![args[0].clone(), Term::int(k)]), args[1].clone()]);
            let (low, high) = (at(-1), at(1));
            let both = match f {
                Func::BesselI => add(vec![low, high]),
                Func::BesselK => neg(add(vec![low, high])),
                _ => add(vec![low, neg(high)]),
            };
            mul(vec![Term::rat(1, 2), both, diff(&args[1], x)?])
        }
        // ヤコビの楕円関数（m は x によらない）: sn′ = cn dn、cn′ = −sn dn、dn′ = −m sn cn
        Term::Fn(f @ (Func::JacobiSN | Func::JacobiCN | Func::JacobiDN), args) if args.len() == 2 && !has(&args[1], x) => {
            let of = |g: Func| call(g, args.clone());
            let (s, c, d) = (of(Func::JacobiSN), of(Func::JacobiCN), of(Func::JacobiDN));
            let outer = match f {
                Func::JacobiSN => mul(vec![c, d]),
                Func::JacobiCN => neg(mul(vec![s, d])),
                _ => neg(mul(vec![args[1].clone(), s, c])),
            };
            mul(vec![outer, diff(&args[0], x)?])
        }
        // 実数の u なら ln|u| の導関数は u′/u（u < 0 でも同じ）
        Term::Fn(f @ (Func::Ln | Func::Log10), args) if matches!(args.as_slice(), [Term::Fn(Func::Abs, v)] if v.len() == 1 && real_valued(&v[0])) => {
            let Term::Fn(_, v) = &args[0] else { return Err(Stop::NotFound("ln|u|".into())) };
            let low = if *f == Func::Ln { v[0].clone() } else { mul(vec![v[0].clone(), call(Func::Ln, vec![Term::int(10)])]) };
            mul(vec![diff(&v[0], x)?, pow(low, Term::int(-1))])
        }
        Term::Fn(f, args) => {
            let [u] = args.as_slice() else { return Err(Stop::NotFound(format!("{f:?} の微分はまだ厳密に計算できません"))) };
            let du = diff(u, x)?;
            let inv = |t: Term| pow(t, Term::int(-1));
            let outer = match f {
                Func::Sin => call(Func::Cos, vec![u.clone()]),
                Func::Cos => neg(call(Func::Sin, vec![u.clone()])),
                Func::Tan => inv(pow(call(Func::Cos, vec![u.clone()]), Term::int(2))),
                Func::Sec => mul(vec![call(Func::Sec, vec![u.clone()]), call(Func::Tan, vec![u.clone()])]),
                Func::Csc => neg(mul(vec![call(Func::Csc, vec![u.clone()]), call(Func::Cot, vec![u.clone()])])),
                Func::Cot => neg(inv(pow(call(Func::Sin, vec![u.clone()]), Term::int(2)))),
                Func::Exp => call(Func::Exp, vec![u.clone()]),
                Func::Ln => inv(u.clone()),
                Func::Log10 => inv(mul(vec![u.clone(), call(Func::Ln, vec![Term::int(10)])])),
                Func::Sqrt => mul(vec![Term::rat(1, 2), pow(u.clone(), Term::rat(-1, 2))]),
                Func::Asin => pow(add(vec![Term::one(), neg(pow(u.clone(), Term::int(2)))]), Term::rat(-1, 2)),
                Func::Acos => neg(pow(add(vec![Term::one(), neg(pow(u.clone(), Term::int(2)))]), Term::rat(-1, 2))),
                Func::Atan => inv(add(vec![Term::one(), pow(u.clone(), Term::int(2))])),
                Func::Sinh => call(Func::Cosh, vec![u.clone()]),
                Func::Cosh => call(Func::Sinh, vec![u.clone()]),
                Func::Tanh => inv(pow(call(Func::Cosh, vec![u.clone()]), Term::int(2))),
                Func::Asinh => pow(add(vec![pow(u.clone(), Term::int(2)), Term::one()]), Term::rat(-1, 2)),
                // |u|′ = u u′ / |u|（u = 0 では存在しない。代入で 0 で割ると「見つからない」）。u が実数の所だけ正しい
                // （一般には Re(ū u′)/|u|。Re・conj を入れると原始関数の確かめの記号の 0 判定が通らないので、実数の形のまま、
                // u が実数でない点に入れるときは [`complex_abs_at`] で止める。#344）
                Func::Abs => mul(vec![u.clone(), inv(call(Func::Abs, vec![u.clone()]))]),
                // erf(u)′ = (2/√π) e^{−u²} u′・S(u)′ = sin(πu²/2) u′・C(u)′ = cos(πu²/2) u′
                Func::Erf => mul(vec![Term::int(2), pow(Term::Atom(Atom::Pi), Term::rat(-1, 2)), pow(Term::Atom(Atom::E), neg(pow(u.clone(), Term::int(2))))]),
                Func::FresnelS => call(Func::Sin, vec![mul(vec![Term::rat(1, 2), Term::Atom(Atom::Pi), pow(u.clone(), Term::int(2))])]),
                Func::FresnelC => call(Func::Cos, vec![mul(vec![Term::rat(1, 2), Term::Atom(Atom::Pi), pow(u.clone(), Term::int(2))])]),
                // H(u)′ = δ(u) u′（超関数の微分。今の道は段差の上の値を持たず、段差の外で 0）
                Func::Heaviside => call(Func::Dirac, vec![u.clone()]),
                _ => return Err(Stop::NotFound(format!("{f:?} の微分はまだ厳密に計算できません"))),
            };
            mul(vec![outer, du])
        }
        Term::Tuple(v) => Term::Tuple(v.iter().map(|a| diff(a, x)).collect::<Result<_, _>>()?),
        Term::List(v) => Term::List(v.iter().map(|a| diff(a, x)).collect::<Result<_, _>>()?),
        Term::Matrix(r, c, v) => Term::Matrix(*r, *c, v.iter().map(|a| diff(a, x)).collect::<Result<_, _>>()?),
        Term::Num(_) | Term::Atom(_) => Term::zero(),
    })
}

/// 文字 `x` に `v` を入れて作り直す（正規化と特別な値の表が効く）
pub fn subst(t: &Term, x: &str, v: &Term) -> Term {
    match t {
        Term::Sym(s) if s == x => v.clone(),
        Term::Num(_) | Term::Atom(_) | Term::Sym(_) => t.clone(),
        Term::Add(a) => add(a.iter().map(|y| subst(y, x, v)).collect()),
        Term::Mul(a) => mul(a.iter().map(|y| subst(y, x, v)).collect()),
        Term::Pow(b, e) => pow(subst(b, x, v), subst(e, x, v)),
        Term::Fn(f, a) => call(*f, a.iter().map(|y| subst(y, x, v)).collect()),
        Term::Tuple(a) => Term::Tuple(a.iter().map(|y| subst(y, x, v)).collect()),
        Term::List(a) => Term::List(a.iter().map(|y| subst(y, x, v)).collect()),
        Term::Matrix(r, c, a) => Term::Matrix(*r, *c, a.iter().map(|y| subst(y, x, v)).collect()),
    }
}

/// [`subst`] と同じだが、0 の負のべき（0 で割る）を作ったら Err（積の 0 で消える前に見つける）
pub fn subst_checked(t: &Term, x: &str, v: &Term) -> Result<Term, ()> {
    Ok(match t {
        Term::Sym(s) if s == x => v.clone(),
        Term::Num(_) | Term::Atom(_) | Term::Sym(_) => t.clone(),
        Term::Add(a) => add(a.iter().map(|y| subst_checked(y, x, v)).collect::<Result<_, _>>()?),
        Term::Mul(a) => mul(a.iter().map(|y| subst_checked(y, x, v)).collect::<Result<_, _>>()?),
        Term::Pow(b, e) => {
            let (nb, ne) = (subst_checked(b, x, v)?, subst_checked(e, x, v)?);
            if nb.is_zero() && ne.as_rat().is_some_and(|q| super::num::sign(q) < 0) {
                return Err(());
            }
            pow(nb, ne)
        }
        Term::Fn(f, a) => call(*f, a.iter().map(|y| subst_checked(y, x, v)).collect::<Result<_, _>>()?),
        Term::Tuple(a) => Term::Tuple(a.iter().map(|y| subst_checked(y, x, v)).collect::<Result<_, _>>()?),
        Term::List(a) => Term::List(a.iter().map(|y| subst_checked(y, x, v)).collect::<Result<_, _>>()?),
        Term::Matrix(r, c, a) => Term::Matrix(*r, *c, a.iter().map(|y| subst_checked(y, x, v)).collect::<Result<_, _>>()?),
    })
}
