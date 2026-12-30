//! 番号の列の角が、円周の上で稠密か（$\sin n$ の上極限が 1 と言えるわけ。担当 ap1）。
//!
//! 角 $\theta(n)$ が $n\to\infty$ で円周の上に稠密で、どんなに先の番号だけでも稠密なら、$P(\sin\theta(n),\cos\theta(n);n)$ の上極限・下極限は、
//! 番号を実数にした関数の上極限・下極限（[`super::limit::swing`]）と同じ。稠密と言うのは次の 2 つのときだけ:
//!
//! - $\theta(n)$ が $n$ の多項式で、$\theta(n)/2\pi$ の定数でない係数のどれかが無理数（ワイルの一様分布定理）。係数は、$\pi$ の付かない
//!   0 でない代数的数（$\pi$ は超越数）か、$\pi$ の無理数の代数的数倍だけを見分ける
//! - $\theta(n)\to\pm\infty$ で $\theta'(n)\to0$（$\sqrt n$・$\ln n$。1 歩がいくらでも小さくなるので、どの角のそばも通る）

use super::diff::{diff, subst};
use super::limit::{limit, swing, Lim, Point};
use super::num;
use super::term::{mul, pow, Atom, Term};
use crate::functions::Func;

/// 番号の列の上極限・下極限（下、上）。稠密と言えなければ None
pub(crate) fn ends(t: &Term, n: &str) -> Option<(Lim, Lim)> {
    let mut angles = Vec::new();
    if !collect(t, n, &mut angles) || angles.is_empty() || !angles.iter().all(|a| dense(a, n)) {
        return None;
    }
    swing(t, n, &Point::PlusInf, 0)
}

/// 番号の列が、2 つの違う値のそばを何度も通るか（極限が無い）
pub(crate) fn wanders(t: &Term, n: &str) -> bool {
    match ends(t, n) {
        Some((Lim::Value(a), Lim::Value(b))) => crate::limits_state::apart(&super::term::sub(b, a)).is_some(),
        Some((Lim::MinusInf, _) | (_, Lim::PlusInf)) => true,
        _ => false,
    }
}

/// $\sin$・$\cos$ の中身（番号を含むもの）を集める。整数の番号で飛ぶ値を取る関数（$\lfloor\cdot\rfloor$・$\tan$ など）があれば偽
fn collect(t: &Term, n: &str, out: &mut Vec<Term>) -> bool {
    match t {
        Term::Fn(Func::Sin | Func::Cos, a) if a.len() == 1 && super::circle::uses(&a[0], n) => {
            if !out.contains(&a[0]) {
                out.push(a[0].clone());
            }
            true
        }
        Term::Fn(f, a) => (!super::circle::uses(t, n) || matches!(f, Func::Ln | Func::Exp | Func::Atan | Func::Tanh | Func::Sqrt)) && a.iter().all(|u| collect(u, n, out)),
        Term::Add(v) | Term::Mul(v) => v.iter().all(|u| collect(u, n, out)),
        Term::Pow(b, e) => collect(b, n, out) && collect(e, n, out),
        _ => true,
    }
}

fn dense(angle: &Term, n: &str) -> bool {
    if let Some(all) = coefficients(angle, n) {
        return all.iter().skip(1).any(irrational_turn);
    }
    let far = |t: &Term| limit(t, n, &Point::PlusInf, 0).ok();
    let Ok(speed) = diff(angle, n) else { return false };
    matches!(far(angle), Some(Lim::PlusInf | Lim::MinusInf)) && matches!(far(&speed), Some(Lim::Value(v)) if v.is_zero())
}

/// 多項式の係数（低い次数から。4 次まで）
fn coefficients(t: &Term, n: &str) -> Option<Vec<Term>> {
    let mut out = Vec::new();
    let mut d = super::commands::expand(t);
    let mut scale = 1i64;
    for k in 0..=4i64 {
        out.push(super::commands::expand(&mul(vec![Term::rat(1, scale as u64), subst(&d, n, &Term::zero())])));
        d = super::commands::expand(&diff(&d, n).ok()?);
        if d.is_zero() {
            return Some(out);
        }
        scale *= k + 1;
    }
    None
}

/// $q/2\pi$ が無理数と分かるか
fn irrational_turn(q: &Term) -> bool {
    if q.is_zero() {
        return false;
    }
    let square = |t: &Term| super::commands::expand(&pow(t.clone(), Term::int(2)));
    // 0 でない有理数・その平方根は代数的で、π の有理数倍ではない
    if q.as_rat().is_some() || square(q).as_rat().is_some_and(|r| num::sign(r) > 0) {
        return true;
    }
    // π の無理数倍（√2 π）
    let turn = mul(vec![q.clone(), pow(Term::Atom(Atom::Pi), Term::int(-1))]);
    turn.as_rat().is_none() && square(&turn).as_rat().is_some_and(|r| num::sign(r) > 0)
}
