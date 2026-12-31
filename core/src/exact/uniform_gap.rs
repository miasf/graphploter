//! 差の上限 $\sup_{x\in I}\lvert g(x,n)\rvert$ が、$n\to\infty$ で 0 に近づくか（上限を閉じた形で書けないとき。[`super::uniform`] の続き）。
//!
//! 近づくことは、上からの評価で示す:
//! - 三角不等式: $g=\sum g_i$ のどの $\sup\lvert g_i\rvert$ も 0 に近づく
//! - $\lvert h(u)-h(v)\rvert\le\lvert u-v\rvert$（$h=\sin,\cos,\arctan,\tanh,\lvert\ \rvert$）・$\lvert\sqrt u-\sqrt v\rvert\le\sqrt{\lvert u-v\rvert}$
//!   （$\lvert x\rvert=\sqrt{x^2}$。$\sqrt{x^2+\frac1{n^2}}-\lvert x\rvert$）
//! - $\lvert u-v\rvert=v\left\lvert\frac uv-1\right\rvert$: $v$ が有界で $\frac uv\to1$ が一様（$\left(1+\frac xn\right)^n-e^x$）
//! - 符号の変わらない $u$ の $\arctan u=\pm\frac\pi2-\arctan\frac1u$・$\tanh u=\pm\left(1-\frac2{e^{2|u|}+1}\right)$ は、
//!   $\cos u=1+(\cos u-1)$ も、定数と、大きさが $\frac1{|u|}$・$2e^{-2|u|}$ ・$|u|$ 以下の残りに分ける
//! - 絶対値の中が 0 になる点で、区間を分ける
//!
//! 終わりの無い区間の、角の速さの違う波の和 $\sum_ic_i\sin(\omega_ix+\varphi_i)$ は、2 乗の平均が $\frac12\sum_ic_i^2$ なので、上限はその平方根以上
//! （$\sin(x+\frac xn)-\sin x$。[`energy`]）。
//!
//! 近づかないことは、番号ごとに区間の点 $x_n$（$n$・$\sqrt n$・端 $+\frac1n$ など）を選び、$g(x_n,n)$ が 0 でない値に近づくことで示す

use super::commands::expand;
use super::diff::subst_checked;
use super::gruntz::{limit_inf, sign_at_infinity};
use super::infinite_sum::has;
use super::limit::Lim;
use super::num;
use super::term::{add, mul, neg, pow, sub, Atom, Term};
use super::uniform::{ratio_settles, sup_limit_plain, End};
use crate::functions::Func;

/// 差の上限の行き先
#[derive(Debug, Clone)]
pub(crate) enum Fate {
    /// 0 に近づく
    Zero,
    /// 点 $x_n$ での差が、0 でない値に近づく
    Away { at: Term, limit: Lim },
    /// 差の 2 乗の平均が、この正の数に近づく（上限は、その平方根より小さくならない）
    Spread { mean: Term },
}

/// 上からの評価を重ねる深さの目安
const DEPTH: usize = 5;

/// $\sup_{x\in I}\lvert g\rvert$ の行き先。どちらとも示せなければ None
pub(crate) fn fate(g: &Term, x: &str, n: &str, span: &[End; 2]) -> Option<Fate> {
    let inside = match g {
        Term::Fn(Func::Abs, v) if v.len() == 1 => &v[0],
        // 絶対値の無い上限は、負のほうへ離れていても 0 かもしれない
        _ => return None,
    };
    if !has(inside, n) {
        return None;
    }
    if let Some(mean) = energy(inside, x, n, span) {
        return Some(Fate::Spread { mean });
    }
    if vanishes(inside, x, n, span, DEPTH) {
        return Some(Fate::Zero);
    }
    witness(inside, x, n, span)
}

/// 項 $c\sin u\cos v\cdots$ を、波 1 つずつの和（種類・角・係数）に。$x$ が波の角のほかにあれば None
fn summed_waves(t: &Term, x: &str) -> Option<Vec<(Func, Term, Term)>> {
    let factors = if let Term::Mul(v) = t { v.clone() } else { vec![t.clone()] };
    let (moving, still): (Vec<Term>, Vec<Term>) = factors.into_iter().partition(|f| has(f, x));
    (moving.len() <= 4).then_some(())?;
    // 定数は cos 0
    let mut out = vec![(Func::Cos, Term::zero(), mul(still))];
    for f in moving {
        let Term::Fn(g @ (Func::Sin | Func::Cos), v) = &f else { return None };
        let [v] = v.as_slice() else { return None };
        let mut next = Vec::new();
        for (f, u, c) in out {
            let half = mul(vec![Term::rat(1, 2), c]);
            let (plus, minus) = (expand(&add(vec![u.clone(), v.clone()])), expand(&sub(u, v.clone())));
            next.extend(match (f, g) {
                (Func::Cos, Func::Cos) => [(Func::Cos, plus, half.clone()), (Func::Cos, minus, half)],
                (Func::Sin, Func::Sin) => [(Func::Cos, minus, half.clone()), (Func::Cos, plus, neg(half))],
                (Func::Sin, _) => [(Func::Sin, plus, half.clone()), (Func::Sin, minus, half)],
                _ => [(Func::Sin, plus, half.clone()), (Func::Sin, minus, neg(half))],
            });
        }
        out = next;
    }
    // 角の向きをそろえる（cos(−u) = cos u、sin(−u) = −sin u）
    Some(out.into_iter().map(|(f, u, c)| {
        let first = if let Term::Add(v) = &u { v.first().cloned() } else { Some(u.clone()) };
        let turned = first.is_some_and(|t| num::sign(&super::term::split_coeff(&t).0) < 0);
        match (turned, f) {
            (false, _) => (f, u, c),
            (true, Func::Sin) => (f, expand(&neg(u)), neg(c)),
            (true, _) => (f, expand(&neg(u)), c),
        }
    }).collect())
}

/// 終わりの無い区間の、角の速さの違う波の和の、2 乗の平均の極限（正のときだけ）。波の和でなければ None
fn energy(g: &Term, x: &str, n: &str, span: &[End; 2]) -> Option<Term> {
    if !span.iter().any(|e| matches!(e, End::Far(_))) {
        return None;
    }
    let g = expand(g);
    let parts = if let Term::Add(v) = &g { v.clone() } else { vec![g.clone()] };
    // 波の積は和に直し（加法定理で開いた形も戻る）、同じ波をまとめる
    let mut waves: Vec<(Func, Term, Term)> = Vec::new();
    for p in parts {
        for (f, u, c) in summed_waves(&p, x)? {
            match waves.iter_mut().find(|w| w.0 == f && expand(&sub(w.1.clone(), u.clone())).is_zero()) {
                Some(w) => w.2 = expand(&add(vec![w.2.clone(), c])),
                None => waves.push((f, u, c)),
            }
        }
    }
    waves.retain(|w| !w.2.is_zero());
    let (mut level, mut mean, mut speeds) = (Vec::new(), Vec::new(), Vec::<Term>::new());
    for (f, u, c) in waves {
        if !has(&u, x) {
            level.push(mul(vec![c, super::term::call(f, vec![u])]));
            continue;
        }
        let line = super::solve::poly_in(&expand(&u), x)?;
        let [_, speed] = line.as_slice() else { return None };
        // 速さの大きさが、番号の十分先でどれも違い、0 でない
        let square = expand(&mul(vec![speed.clone(), speed.clone()]));
        if positive(&square, n) != Some(true) || speeds.iter().any(|s| { let d = expand(&sub(s.clone(), square.clone())); d.is_zero() || positive(&d, n).is_none() }) {
            return None;
        }
        speeds.push(square);
        mean.push(mul(vec![Term::rat(1, 2), c.clone(), c]));
    }
    let level = add(level);
    mean.push(mul(vec![level.clone(), level]));
    let mean = expand(&add(mean));
    let limit = if has(&mean, n) { limit_inf(&mean, n).ok()? } else { Lim::Value(mean) };
    match limit {
        Lim::Value(v) if super::values::real_sign(&v) == Some(1) => Some(v),
        _ => None,
    }
}

fn positive(t: &Term, n: &str) -> Option<bool> {
    let t = expand(t);
    if t.is_zero() {
        return Some(false);
    }
    if has(&t, n) { sign_at_infinity(&t, n).ok().map(|s| s > 0) } else { super::values::real_sign(&t).map(|s| s > 0) }
}

/// 点 `at` が、$n$ が十分大きいとき区間の内側にあるか
fn inside(at: &Term, n: &str, span: &[End; 2]) -> bool {
    span.iter().enumerate().all(|(k, e)| match e {
        End::Far(_) => true,
        End::At(a) => {
            let gap = sub(at.clone(), a.clone());
            positive(&if k == 0 { gap } else { neg(gap) }, n) == Some(true)
        }
    })
}

/// 軽い見分けだけで決まる行き先: 波の和の 2 乗の平均と、番号だけの係数でのくくり（端と停留点を調べる長い計算の前に）
pub(super) fn quick(g: &Term, x: &str, n: &str, span: &[End; 2]) -> Option<Fate> {
    let Term::Fn(Func::Abs, v) = g else { return None };
    let [inside] = v.as_slice() else { return None };
    if !has(inside, n) {
        return None;
    }
    if let Some(mean) = energy(inside, x, n, span) {
        return Some(Fate::Spread { mean });
    }
    matches!(expand(inside), Term::Add(v) if grouped(&v, x, n)).then_some(Fate::Zero)
}

/// 0 に近づくと示せるか
fn vanishes(g: &Term, x: &str, n: &str, span: &[End; 2], depth: usize) -> bool {
    if super::exhausted() {
        return false;
    }
    let g = expand(g);
    if g.is_zero() {
        return true;
    }
    if !has(&g, x) {
        return matches!(if has(&g, n) { limit_inf(&g, n) } else { Ok(Lim::Value(g.clone())) }, Ok(Lim::Value(v)) if v.is_zero());
    }
    // 番号だけの係数 × 有界な x の式 にくくって（$\sin(x+\frac1n)-\sin x=\sin x(\cos\frac1n-1)+\cos x\sin\frac1n$）
    if matches!(&g, Term::Add(v) if grouped(v, x, n)) {
        return true;
    }
    if let Some(Ok(v)) = sup_limit_plain(&g, x, n, span) {
        return v.is_zero();
    }
    if depth == 0 {
        return false;
    }
    if let Some((main, rest)) = saturated(&g, x, n, span) {
        if rest.iter().all(|t| vanishes(t, x, n, span, depth - 1)) && vanishes(&main, x, n, span, depth - 1) {
            return true;
        }
    }
    // $\lvert h(u)\rvert\le\lvert u\rvert$
    if let (_, Term::Fn(Func::Sin | Func::Atan | Func::Tanh | Func::Abs, u)) = coefficient(&g) {
        return u.len() == 1 && vanishes(&u[0], x, n, span, depth - 1);
    }
    let Term::Add(v) = &g else { return false };
    // 2 つずつ組にして、残りは残りで
    for i in 0..v.len() {
        for j in 0..v.len() {
            if i == j {
                continue;
            }
            let rest = add(v.iter().enumerate().filter(|(k, _)| *k != i && *k != j).map(|(_, t)| t.clone()).collect());
            if pair(&v[i], &neg(v[j].clone()), x, n, span, depth - 1) && vanishes(&rest, x, n, span, depth - 1) {
                return true;
            }
        }
    }
    // 項ごとに
    if v.iter().all(|t| matches!(sup_limit_plain(t, x, n, span), Some(Ok(s)) if s.is_zero())) {
        return true;
    }
    // 絶対値の中が 0 になる点が、区間の端か外にある
    if let Some((h, span)) = one_sided(&g, x, span) {
        return vanishes(&h, x, n, &span, depth - 1);
    }
    // 絶対値の中が 0 になる点で分ける
    let Some((at, left, right)) = folded(&g, x, n, span) else { return false };
    let [a, b] = span.clone();
    if vanishes(&left, x, n, &[a.clone(), End::At(at.clone())], depth - 1) && vanishes(&right, x, n, &[End::At(at.clone()), b.clone()], depth - 1) {
        return true;
    }
    // 絶対値の中の大きさ y を文字にして（$\lvert x\rvert^{1+\frac1n}$ の左側は $(-x)^{1+\frac1n}$ のままでは、底が文字でない）
    [(1, b), (-1, a)].into_iter().all(|(side, end)| {
        let Some(h) = unfolded(&g, x, side) else { return false };
        let far = match end {
            End::Far(_) => End::Far(1),
            End::At(e) => {
                let Some(far) = unfolded_end(&g, x, &e) else { return false };
                End::At(far)
            }
        };
        vanishes(&h, x, n, &[End::At(Term::zero()), far], depth - 1)
    })
}

/// 絶対値 $\lvert u\rvert$（$u=c_0+c_1x$）を持つ式の、$u$ と係数
fn bend(g: &Term, x: &str) -> Option<(Term, Term, Term)> {
    let u = find_abs(g, x)?;
    let v = super::solve::poly_in(&u, x)?;
    let [c0, c1] = v.as_slice() else { return None };
    Some((u.clone(), c0.clone(), c1.clone()))
}

/// 折れ目の右（`side` = 1）か左（−1）を、折れ目からの $\lvert u\rvert=y$ の式に（文字は `x` のまま）
fn unfolded(g: &Term, x: &str, side: i64) -> Option<Term> {
    let (u, c0, c1) = bend(g, x)?;
    let y = Term::Sym(x.into());
    let up = i64::from(super::values::real_sign(&c1).filter(|s| *s != 0)?);
    // u = ±y となる x = (±y − c₀)/c₁
    let at = expand(&mul(vec![add(vec![mul(vec![Term::int(side * up), y.clone()]), neg(c0)]), pow(c1, Term::int(-1))]));
    let hidden = "#y";
    let h = put_abs(g, &u, &Term::Sym(hidden.into()));
    let h = subst_checked(&h, x, &at).ok()?;
    Some(expand(&subst_checked(&h, hidden, &y).ok()?))
}

/// 区間の端での $\lvert u\rvert$
fn unfolded_end(g: &Term, x: &str, end: &Term) -> Option<Term> {
    let (u, ..) = bend(g, x)?;
    let v = expand(&subst_checked(&u, x, end).ok()?);
    Some(if super::values::real_sign(&v)? < 0 { expand(&neg(v)) } else { v })
}

/// 絶対値の中の符号が区間の全体で変わらないとき、絶対値の中の大きさを文字にした式と、その区間
fn one_sided(g: &Term, x: &str, span: &[End; 2]) -> Option<(Term, [End; 2])> {
    let (u, _, c1) = bend(g, x)?;
    let up = i64::from(super::values::real_sign(&c1).filter(|s| *s != 0)?);
    // 折れ目から見た端の向き（1 は右、−1 は左、0 は折れ目）
    let at = |e: &End| match e {
        End::Far(s) => Some(i64::from(*s)),
        End::At(t) => Some(up * i64::from(super::values::real_sign(&expand(&subst_checked(&u, x, t).ok()?))?)),
    };
    let far = |e: &End| match e {
        End::Far(_) => Some(End::Far(1)),
        End::At(t) => unfolded_end(g, x, t).map(End::At),
    };
    let [a, b] = span;
    if at(a)? >= 0 {
        Some((unfolded(g, x, 1)?, [far(a)?, far(b)?]))
    } else if at(b)? <= 0 {
        Some((unfolded(g, x, -1)?, [far(b)?, far(a)?]))
    } else {
        None
    }
}

/// 和を、有界な $x$ だけの式 $h_j(x)$ の、番号だけの係数の和 $\sum_jc_j(n)h_j(x)$ と見て、どの $c_j$ も 0 に近づくか
fn grouped(v: &[Term], x: &str, n: &str) -> bool {
    let bounded = |f: &Term| match f {
        Term::Fn(Func::Sin | Func::Cos | Func::Atan | Func::Tanh, _) => !has(f, n),
        Term::Pow(b, e) => matches!(&**b, Term::Fn(Func::Sin | Func::Cos | Func::Atan | Func::Tanh, _)) && !has(b, n) && e.as_rat().is_some_and(|q| q.is_int() && num::sign(q) > 0),
        _ => false,
    };
    let mut groups: Vec<(Term, Vec<Term>)> = Vec::new();
    for t in v {
        let factors = if let Term::Mul(v) = t { v.clone() } else { vec![t.clone()] };
        let (moving, still): (Vec<Term>, Vec<Term>) = factors.into_iter().partition(|f| has(f, x));
        if !moving.iter().all(bounded) {
            return false;
        }
        let (h, c) = (mul(moving), mul(still));
        match groups.iter_mut().find(|g| g.0 == h) {
            Some(g) => g.1.push(c),
            None => groups.push((h, vec![c])),
        }
    }
    groups.into_iter().all(|(_, c)| {
        let c = expand(&add(c));
        c.is_zero() || has(&c, n) && matches!(limit_inf(&c, n), Ok(Lim::Value(v)) if v.is_zero())
    })
}

/// $n\to\infty$ で行き先の決まる $\arctan u$・$\tanh u$ を、行き先と残りの大きさに分ける
fn saturated(g: &Term, x: &str, n: &str, span: &[End; 2]) -> Option<(Term, Vec<Term>)> {
    let parts = if let Term::Add(v) = g { v.clone() } else { vec![g.clone()] };
    let (mut main, mut rest) = (Vec::new(), Vec::new());
    for p in parts {
        let (c, h) = coefficient(&p);
        match &h {
            Term::Fn(f @ (Func::Atan | Func::Tanh), u) if u.len() == 1 && has(&u[0], n) => {
                let Some(s) = super::uniform::keeps_sign(&u[0], x, n, span).map(i64::from) else {
                    main.push(p);
                    continue;
                };
                if *f == Func::Atan {
                    main.push(mul(vec![c.clone(), Term::rat(s, 2), Term::Atom(Atom::Pi)]));
                    rest.push(mul(vec![c, pow(u[0].clone(), Term::int(-1))]));
                } else {
                    main.push(mul(vec![c.clone(), Term::int(s)]));
                    rest.push(mul(vec![c, Term::int(2), pow(Term::Atom(Atom::E), expand(&mul(vec![Term::int(-2 * s), u[0].clone()])))]));
                }
            }
            // $\lvert\cos u-1\rvert\le\lvert u\rvert$
            Term::Fn(Func::Cos, u) if u.len() == 1 && has(&u[0], n) => {
                main.push(c.clone());
                rest.push(mul(vec![c, u[0].clone()]));
            }
            _ => main.push(p),
        }
    }
    (!rest.is_empty()).then(|| (add(main), rest))
}

/// $\lvert u-v\rvert$ の上限が 0 に近づくと示せるか
fn pair(u: &Term, v: &Term, x: &str, n: &str, span: &[End; 2], depth: usize) -> bool {
    let (c, p) = coefficient(u);
    let (d, q) = coefficient(v);
    if expand(&sub(c, d)).is_zero() {
        let root = |t: &Term| match t {
            // 中が負になる所のある根号は、もとの式に値が無い
            Term::Pow(b, e) if *e.as_ref() == Term::rat(1, 2) && super::uniform::keeps_sign(b, x, n, span) == Some(1) => Some((**b).clone()),
            Term::Fn(Func::Abs, a) if a.len() == 1 => Some(pow(a[0].clone(), Term::int(2))),
            _ => None,
        };
        if let (Some(a), Some(b)) = (root(&p), root(&q)) {
            if vanishes(&sub(a, b), x, n, span, depth) {
                return true;
            }
        }
        if let (Term::Fn(f, a), Term::Fn(g, b)) = (&p, &q) {
            let steady = matches!(f, Func::Sin | Func::Cos | Func::Atan | Func::Tanh | Func::Abs);
            if f == g && steady && a.len() == 1 && b.len() == 1 && vanishes(&sub(a[0].clone(), b[0].clone()), x, n, span, depth) {
                return true;
            }
        }
    }
    [(u, v), (v, u)].iter().any(|(u, v)| ratio_settles(u, v, x, n, span) == Some(true))
}

/// 数の係数と残り
fn coefficient(t: &Term) -> (Term, Term) {
    let (q, rest) = super::term::split_coeff(t);
    (Term::Num(q), rest)
}

/// 式の中の絶対値の、中身
fn find_abs(t: &Term, x: &str) -> Option<Term> {
    match t {
        Term::Fn(Func::Abs, v) if v.len() == 1 && has(&v[0], x) => Some(v[0].clone()),
        Term::Add(v) | Term::Mul(v) | Term::Fn(_, v) => v.iter().find_map(|t| find_abs(t, x)),
        Term::Pow(b, e) => find_abs(b, x).or_else(|| find_abs(e, x)),
        _ => None,
    }
}

/// $\lvert u\rvert$ を `by` に
fn put_abs(t: &Term, u: &Term, by: &Term) -> Term {
    let put = |t: &Term| put_abs(t, u, by);
    match t {
        Term::Fn(Func::Abs, v) if v.len() == 1 && v[0] == *u => by.clone(),
        Term::Add(v) => add(v.iter().map(put).collect()),
        Term::Mul(v) => mul(v.iter().map(put).collect()),
        Term::Fn(f, v) => super::term::call(*f, v.iter().map(put).collect()),
        Term::Pow(b, e) => pow(put(b), put(e)),
        t => t.clone(),
    }
}

/// 絶対値の中が 1 次式なら、0 になる点と、その左右での式
fn folded(g: &Term, x: &str, n: &str, span: &[End; 2]) -> Option<(Term, Term, Term)> {
    let put = put_abs;
    let u = find_abs(g, x)?;
    let v = super::solve::poly_in(&u, x)?;
    let [c0, c1] = v.as_slice() else { return None };
    if has(&u, n) {
        return None;
    }
    let up = super::values::real_sign(c1).filter(|s| *s != 0)? > 0;
    let at = expand(&neg(mul(vec![c0.clone(), pow(c1.clone(), Term::int(-1))])));
    let (left, right) = if up { (neg(u.clone()), u.clone()) } else { (u.clone(), neg(u.clone())) };
    if inside(&at, n, span) {
        return Some((at, put(g, &u, &left), put(g, &u, &right)));
    }
    None
}

/// 差が 0 に近づかない点の列
fn witness(g: &Term, x: &str, n: &str, span: &[End; 2]) -> Option<Fate> {
    let me = Term::Sym(n.into());
    let half = Term::rat(1, 2);
    let steps = [pow(me.clone(), Term::int(-1)), pow(me.clone(), Term::int(-2)), pow(me.clone(), neg(half.clone()))];
    let mut points = Vec::new();
    for (k, e) in span.iter().enumerate() {
        match e {
            End::At(a) => points.extend(steps.iter().map(|s| add(vec![a.clone(), if k == 0 { s.clone() } else { neg(s.clone()) }]))),
            End::Far(s) => points.extend([me.clone(), pow(me.clone(), half.clone()), pow(me.clone(), Term::int(2)), pow(Term::Atom(Atom::E), me.clone())].map(|t| if *s > 0 { t } else { neg(t) })),
        }
    }
    // 0 のそばを、両側から
    points.extend(steps.iter().flat_map(|s| [s.clone(), neg(s.clone())]));
    for at in points {
        if super::exhausted() {
            return None;
        }
        if !inside(&at, n, span) {
            continue;
        }
        let Ok(v) = subst_checked(g, x, &at) else { continue };
        let v = settled(&v, n);
        let limit = if has(&v, n) { limit_inf(&expand(&v), n) } else { Ok(Lim::Value(v)) };
        let away = match &limit {
            Ok(Lim::Value(v)) => v.is_number() && !v.has_division_by_zero() && super::ball::value(v, 64).is_ok_and(|b| b.is_real()) && super::values::real_sign(v).is_some_and(|s| s != 0),
            Ok(_) => true,
            Err(_) => false,
        };
        if away {
            return Some(Fate::Away { at, limit: limit.ok()? });
        }
    }
    None
}

/// $n$ が十分大きいときの符号で、絶対値を外す
fn settled(t: &Term, n: &str) -> Term {
    match t {
        Term::Fn(Func::Abs, v) if v.len() == 1 && has(&v[0], n) => {
            let u = settled(&v[0], n);
            match sign_at_infinity(&expand(&u), n) {
                Ok(s) if s < 0 => neg(u),
                Ok(_) => u,
                Err(_) => Term::Fn(Func::Abs, vec![u]),
            }
        }
        Term::Add(v) => add(v.iter().map(|t| settled(t, n)).collect()),
        Term::Mul(v) => mul(v.iter().map(|t| settled(t, n)).collect()),
        Term::Fn(f, v) => super::term::call(*f, v.iter().map(|t| settled(t, n)).collect()),
        Term::Pow(b, e) => {
            let b = settled(b, n);
            // √(n²) = n
            match (&b, e.as_rat()) {
                (Term::Pow(c, k), Some(_)) if **c == Term::Sym(n.into()) && k.as_rat().is_some_and(|k| num::sign(k) != 0) => pow(Term::Sym(n.into()), mul(vec![(**k).clone(), (**e).clone()])),
                _ => pow(b, settled(e, n)),
            }
        }
        t => t.clone(),
    }
}
