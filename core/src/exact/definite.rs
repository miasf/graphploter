//! 定積分・広義積分（計画 `docs/plan-exact-areas.md` の IG2）。
//!
//! 1. よく出る型の表（原始関数が無いか、∞ の端の極限が LM2 の要るもの）: ガンマの型 $\int_0^\infty P(x)e^{-cx}dx$、ガウス積分、
//!    ディリクレ積分 $\int_0^\infty \frac{\sin x}{x}dx$、$\int_0^\infty e^{-x}\ln x\,dx = -\gamma$、ベータの型 $\int_0^\infty \frac{x^m}{1 + x^n}dx$、
//!    $\int_0^1 \frac{\arctan x}{x}dx = G$、$\int_0^{2\pi}\frac{dx}{a + b\cos x} = \frac{2\pi}{\sqrt{a^2 - b^2}}$
//! 2. 区間の中の特異点（分母の 0・対数の真数の 0・$\tan$ の極）と、$\lvert g\rvert$ の折れ目で区間を分ける。
//!    0 は厳密な値で求める: 多項式は実根の全部（重根・偶数位の 0 も。根号で表せない根が区間の中にあれば「見つからない」）、
//!    それ以外は方程式の道（`solve.rs`。$1 - \cos x = 0$ の $x = 2\pi n$ のような一般解の族は、区間の中の $n$ を数える）。
//!    方程式の道で解けない式は、標本で符号の変わり目と、符号の変わらない 0（$\lvert g\rvert$ の極小が 0 に近い所）を探し、あれば「見つからない」（#298）
//! 3. 各区間で原始関数（IG0）を求め、端の値を片側の極限（LM1）で取る（微積分の基本定理）。極限が ±∞ なら「発散します」。
//!    特異点での片側の極限は、端のすぐ近くの原始関数の値が近づいていくかを数値でも確かめる（極限の取り違えで発散する積分に有限の値を作らない）
//!
//! 原始関数は、中身が区間の中で連続でも、置換 $t = \tan\frac{x}{2}$・$t = \tan x$ で作ったものは $\tan$ の極で跳ぶ
//! （$\int\frac{dx}{2 + \cos x} = \frac{2}{\sqrt3}\arctan\frac{\tan\frac{x}{2}}{\sqrt3}$ は $x = \pi$ で跳ぶ）。
//! 原始関数の中の特異点（$\tan$ の極・分母の 0 など）でも区間を分け、そこでは片側の極限を取る（#297）。
//! 端・特異点の大小は f64 でなく厳密な値で比べる（$1$ と $1 + 10^{-20}$ を同じとみなさない。#303）

use std::cmp::Ordering;

use super::assume::Assumptions;
use super::limit::{limit, Lim, Point};
use super::num::{self, Int, Nat, Rat};
use super::poly;
use super::term::{add, call, mul, neg, pow, Atom, Term};
use super::{ball, Stop};
use crate::functions::Func;

fn nf(m: &str) -> Stop {
    Stop::NotFound(m.to_string())
}

fn has(t: &Term, x: &str) -> bool {
    match t {
        Term::Sym(s) => s == x,
        Term::Num(_) | Term::Atom(_) => false,
        Term::Add(v) | Term::Mul(v) | Term::Fn(_, v) | Term::Tuple(v) | Term::List(v) | Term::Matrix(_, _, v) => v.iter().any(|a| has(a, x)),
        Term::Pow(b, e) => has(b, x) || has(e, x),
    }
}

/// 虚数単位を含むか（複素数の値の式）
fn has_i(t: &Term) -> bool {
    match t {
        Term::Atom(Atom::I) => true,
        Term::Num(_) | Term::Atom(_) | Term::Sym(_) => false,
        Term::Add(v) | Term::Mul(v) | Term::Fn(_, v) | Term::Tuple(v) | Term::List(v) | Term::Matrix(_, _, v) => v.iter().any(has_i),
        Term::Pow(b, e) => has_i(b) || has_i(e),
    }
}

fn is_zero_pt(p: &Point) -> bool {
    matches!(p, Point::Finite(t) if t.is_zero())
}

fn to_f64(p: &Point) -> f64 {
    match p {
        Point::PlusInf => f64::INFINITY,
        Point::MinusInf => f64::NEG_INFINITY,
        Point::Finite(t) => term_f64(t),
    }
}

fn term_f64(t: &Term) -> f64 {
    ball::value(t, 64).map(|b| b.to_f64().0).unwrap_or(f64::NAN)
}

/// 端が実数か（∞ を含む）。値が決まらなければ実数とみなす（後の比べで決まらないと言う）
fn is_real_end(p: &Point) -> bool {
    match p {
        Point::Finite(t) => ball::value(t, 64).map(|b| b.is_real()).unwrap_or(true),
        _ => true,
    }
}

/// 端の実部（複素数の端の並べ・区間の中の点の探しに使う。f64 の精度）
fn real_part(p: &Point) -> Result<Point, Stop> {
    match p {
        Point::Finite(t) => {
            let v = ball::value(t, 64).map_err(|_| nf("積分の端の値が決まりません"))?.to_f64().0;
            Ok(Point::Finite(Term::Num(num::rat_of_literal(v).ok_or_else(|| nf("積分の端の値が決まりません"))?)))
        }
        o => Ok(o.clone()),
    }
}

/// 2 つの数の式の大小を厳密に（式の形で同じか、高い精度の値で）。決まらなければ None
fn cmp_terms(p: &Term, q: &Term) -> Option<Ordering> {
    if p == q {
        return Some(Ordering::Equal);
    }
    let d = add(vec![q.clone(), neg(p.clone())]);
    if ball::is_zero(&d, &mut Vec::new())? {
        return Some(Ordering::Equal);
    }
    let v = ball::value(&d, 64).ok()?;
    if !v.is_real() || v.contains_zero() {
        return None;
    }
    // q − p > 0 なら p < q
    Some(if v.re.sign() == dashu::base::Sign::Positive { Ordering::Less } else { Ordering::Greater })
}

/// 端（∞ を含む）の大小を厳密に。決まらなければ None
pub(crate) fn cmp_points(p: &Point, q: &Point) -> Option<Ordering> {
    match (p, q) {
        (Point::MinusInf, Point::MinusInf) | (Point::PlusInf, Point::PlusInf) => Some(Ordering::Equal),
        (Point::MinusInf, _) | (_, Point::PlusInf) => Some(Ordering::Less),
        (Point::PlusInf, _) | (_, Point::MinusInf) => Some(Ordering::Greater),
        (Point::Finite(s), Point::Finite(t)) => cmp_terms(s, t),
    }
}

/// t が開区間 (a, b) の中か（厳密に）。決まらなければ Err
fn inside(t: &Term, a: &Point, b: &Point) -> Result<bool, Stop> {
    let p = Point::Finite(t.clone());
    match (cmp_points(a, &p), cmp_points(&p, b)) {
        (Some(l), Some(r)) => Ok(l == Ordering::Less && r == Ordering::Less),
        _ => Err(nf("特異点が積分の区間の中か決まりません")),
    }
}

/// 点を小さい順に並べ、同じ点を 1 つにする（厳密に比べる。f64 の値で並べてから、隣どうしを厳密に比べて直す）
pub(crate) fn sort_exact(v: &mut Vec<Term>) -> Result<(), Stop> {
    let mut keyed: Vec<(f64, Term)> = v.drain(..).map(|t| (term_f64(&t), t)).collect();
    keyed.sort_by(|p, q| p.0.total_cmp(&q.0));
    let mut out: Vec<Term> = Vec::with_capacity(keyed.len());
    for (_, t) in keyed {
        // 挿入: 後ろから、t より大きい点の前へ（f64 で並べてあるので、ほとんど動かない）
        let mut i = out.len();
        let mut same = false;
        while i > 0 {
            match cmp_terms(&out[i - 1], &t).ok_or_else(|| nf("区間の中の点の大小が決まりません"))? {
                Ordering::Greater => i -= 1,
                Ordering::Equal => {
                    same = true;
                    break;
                }
                Ordering::Less => break,
            }
        }
        if !same {
            out.insert(i, t);
        }
    }
    *v = out;
    Ok(())
}

/// 端の値（片側の極限）。side は 1（右から: 下端）か −1（左から: 上端）。`other` は区間のもう一方の端（数値の確かめの幅に使う）
pub(crate) fn end_value(g: &Term, x: &str, p: &Point, side: i32, singular: bool, other: &Point) -> Result<Term, Stop> {
    if let (Point::Finite(v), false) = (p, singular) {
        if let Ok(t) = super::diff::subst_checked(g, x, v) {
            if t.is_number() && ball::value(&t, 64).is_ok() {
                return Ok(t);
            }
        }
    }
    match limit(g, x, p, side) {
        Ok(Lim::Value(t)) => {
            if let Point::Finite(c) = p {
                if !approaches(g, x, c, side, &t, other) {
                    return Err(nf("原始関数の端の片側の極限を、数値で確かめられません"));
                }
            }
            Ok(t)
        }
        Ok(Lim::PlusInf) | Ok(Lim::MinusInf) => Err(Stop::NotExist("発散します（原始関数の端の極限が ±∞）".into())),
        Err(Stop::NotExist(r)) => Err(Stop::NotExist(format!("発散します（{r}）"))),
        Err(e) => Err(e),
    }
}

/// 片側の極限 L の数値の確かめ: c から区間の内側へ ε = 2^{−k}（区間の幅に合わせて 3 段。最後は 2^{−243} ほど）ずらした所の g の値が、
/// L に近づいていくか（$x^{0.01}$ のような遅い近づき方でも、最後の段で差が半分より小さくなる）。
/// 離れていく（log の発散を極限が見落とした）・同じだけ離れたまま（別の値に近づく）なら false。
/// 値が計算できない（高い精度の値の無い関数）ときは確かめずに true
fn approaches(g: &Term, x: &str, c: &Term, side: i32, l: &Term, other: &Point) -> bool {
    let Ok(lb) = ball::value(l, 64) else { return true };
    let (lr, li) = lb.to_f64();
    if !lr.is_finite() || !li.is_finite() {
        return true;
    }
    // 区間の幅の 1/4 より小さい 2^{−m}（区間の外へ出ない）
    let width = (to_f64(other) - term_f64(c)).abs();
    let mut m: usize = 27;
    if width.is_finite() && width > 0.0 {
        m = m.max((4.0 / width).log2().ceil().max(0.0) as usize + 1);
    }
    let mut ds = Vec::new();
    for k in [m, m + 60, m + 243] {
        let eps = Rat::from_parts(Int::from(side), Nat::ONE << k);
        let at = add(vec![c.clone(), Term::Num(eps)]);
        let Ok(v) = super::diff::subst_checked(g, x, &at) else { return true };
        let Ok(b) = ball::value(&v, 64) else { return true };
        let (vr, vi) = b.to_f64();
        if !vr.is_finite() || !vi.is_finite() {
            return false;
        }
        ds.push((vr - lr).hypot(vi - li));
    }
    let scale = 1.0 + lr.hypot(li);
    ds[2] <= 1e-9 * scale || ds[2] < 0.5 * ds[0]
}

/// 区間 (a, b) の中（端を除く）の特異点と折れ目（厳密な値。小さい順）。求めきれない特異点があれば Err
pub(crate) fn split_points(f: &Term, x: &str, a: &Point, b: &Point) -> Result<(Vec<Term>, Vec<Term>), Stop> {
    let mut sing = Vec::new();
    let mut kinks = Vec::new();
    for (g, kink) in guard_cores(f, x) {
        let roots = zeros_inside(&g, x, a, b)?;
        if kink { kinks.extend(roots) } else { sing.extend(roots) }
    }
    sort_exact(&mut sing)?;
    sort_exact(&mut kinks)?;
    Ok((sing, kinks))
}

/// x を含む困る部分式の芯（[`guard_core`]）と、折れ目だけか。同じ芯は 1 つにする（折れ目と特異点の両方なら特異点）
fn guard_cores(f: &Term, x: &str) -> Vec<(Term, bool /* 折れ目 */)> {
    let mut guards: Vec<(Term, bool)> = Vec::new();
    collect_guards(f, &mut guards);
    let mut out: Vec<(Term, bool)> = Vec::new();
    for (g, kink) in guards {
        if !has(&g, x) {
            continue;
        }
        let g = guard_core(&g).clone();
        match out.iter_mut().find(|(h, _)| *h == g) {
            Some(e) => e.1 &= kink,
            None => out.push((g, kink)),
        }
    }
    out
}

/// 0 になると困る部分式（分母・対数の真数・分数べきの底・tan の cos）と、折れ目（|g| の g）
fn collect_guards(t: &Term, out: &mut Vec<(Term, bool)>) {
    match t {
        Term::Pow(b, e) => {
            if let Some(q) = e.as_rat() {
                if num::sign(q) < 0 || *q.denominator() != Nat::ONE {
                    out.push(((**b).clone(), false));
                }
            }
            collect_guards(b, out);
            collect_guards(e, out);
        }
        Term::Fn(f, a) => {
            for y in a {
                collect_guards(y, out);
            }
            if let [g] = a.as_slice() {
                match f {
                    Func::Ln | Func::Log10 => out.push((g.clone(), false)),
                    Func::Tan | Func::Sec => out.push((call(Func::Cos, vec![g.clone()]), false)),
                    Func::Cot | Func::Csc => out.push((call(Func::Sin, vec![g.clone()]), false)),
                    Func::Abs | Func::Heaviside => out.push((g.clone(), true)),
                    _ => {}
                }
            }
        }
        Term::Add(v) | Term::Mul(v) => {
            for y in v {
                collect_guards(y, out);
            }
        }
        _ => {}
    }
}

/// 0 を求める式の芯: $\lvert u\rvert$ と $u^k$（$k > 0$）の 0 は $u$ の 0
fn guard_core(g: &Term) -> &Term {
    match g {
        Term::Fn(Func::Abs, a) if a.len() == 1 => guard_core(&a[0]),
        Term::Pow(b, e) if e.as_rat().is_some_and(|q| num::sign(q) > 0) => guard_core(b),
        _ => g,
    }
}

/// 区間の中の点の数の上限（一般解の族が長い区間に多くの点を持つとき）
const MAX_POINTS: i64 = 2000;

/// g の 0 で、開区間 (a, b) の中にあるもの（厳密な値）。求めきれない 0 がありそうなら Err
fn zeros_inside(g: &Term, x: &str, a: &Point, b: &Point) -> Result<Vec<Term>, Stop> {
    let budget = super::Budget::new(2_000_000);
    if let Some(p) = poly::to_poly(g, x) {
        return poly_zeros_inside(&p, a, b, &budget);
    }
    if has_i(g) {
        // 複素数の値の式: 実部の符号の変わり目があれば諦める（今までどおり）
        scan(g, x, a, b, &[], Scan::RealPart)?;
        return Ok(Vec::new());
    }
    match super::solve::solve(g, &Term::zero(), x, &budget) {
        Ok(s) if s.all => Err(nf("特異点が区間全体にあります")),
        Ok(s) => {
            let zs = solutions_inside(&s, a, b)?;
            // 取りこぼしの確かめ: 符号の変わり目の間に、求めた 0 があるか
            let known: Vec<f64> = zs.iter().map(term_f64).collect();
            scan(g, x, a, b, &known, Scan::SignChange)?;
            Ok(zs)
        }
        // 方程式の道で解けない: 符号の変わり目と、符号の変わらない 0 を標本で探す
        Err(_) => {
            scan(g, x, a, b, &[], Scan::Strict)?;
            Ok(Vec::new())
        }
    }
}

/// 多項式の実根のうち (a, b) の中のもの（重根も 1 つ。#300）。根号で表せない根（5 次以上の既約因数）が中にあれば Err
fn poly_zeros_inside(p: &poly::Poly, a: &Point, b: &Point, budget: &super::Budget) -> Result<Vec<Term>, Stop> {
    if p.is_zero() {
        return Err(nf("特異点が区間全体にあります"));
    }
    if p.deg() < 1 {
        return Ok(Vec::new());
    }
    let mut out = Vec::new();
    match super::solve::real_poly_roots(p, budget) {
        Ok(rs) => {
            for r in rs {
                if inside(&r, a, b)? {
                    out.push(r);
                }
            }
        }
        Err(Stop::TimeUp) => return Err(nf("特異点を求められません")),
        Err(_) => {
            // 根を区間で閉じ込め、(a, b) に掛かるものが有理数でなければ諦める
            let ivs = super::roots::isolate(p, budget).map_err(|_| nf("特異点を求められません"))?;
            for iv in ivs {
                if iv.is_exact() {
                    let r = Term::Num(iv.lo.clone());
                    if inside(&r, a, b)? {
                        out.push(r);
                    }
                    continue;
                }
                let width = (iv.hi.clone() - &iv.lo) / Rat::from(Int::from(1i64 << 40));
                let iv = super::roots::refine(p, &iv, &width, budget).map_err(|_| nf("特異点を求められません"))?;
                let (l, h) = (Point::Finite(Term::Num(iv.lo.clone())), Point::Finite(Term::Num(iv.hi.clone())));
                let below = matches!(cmp_points(&h, a), Some(Ordering::Less | Ordering::Equal));
                let above = matches!(cmp_points(&l, b), Some(Ordering::Greater | Ordering::Equal));
                if iv.is_exact() {
                    let r = Term::Num(iv.lo.clone());
                    if inside(&r, a, b)? {
                        out.push(r);
                    }
                } else if !below && !above {
                    return Err(nf("区間の中に、根号で表せない特異点があります"));
                }
            }
        }
    }
    Ok(out)
}

/// 方程式の解（点と一般解の族）のうち (a, b) の中のもの。族の点が限りなく・多すぎるときは Err
pub(crate) fn solutions_inside(s: &super::solve::Solutions, a: &Point, b: &Point) -> Result<Vec<Term>, Stop> {
    let mut out = Vec::new();
    for p in &s.points {
        if inside(p, a, b)? {
            out.push(p.clone());
        }
    }
    let (lo, hi) = (to_f64(a), to_f64(b));
    for (b0, per, range) in &s.families {
        let (bv, pv) = (term_f64(b0), term_f64(per));
        if !bv.is_finite() || !pv.is_finite() || pv == 0.0 {
            return Err(nf("特異点の族の値が決まりません"));
        }
        // 区間に入りうる n の範囲（端は 1 つ広く。厳密には後で確かめる）
        let (s1, s2) = ((lo - bv) / pv, (hi - bv) / pv);
        let (t1, t2) = if s1 <= s2 { (s1, s2) } else { (s2, s1) };
        let n_lo = if t1.is_finite() { Some(t1.floor() as i64 - 1) } else { None };
        let n_hi = if t2.is_finite() { Some(t2.ceil() as i64 + 1) } else { None };
        let n_lo = match (n_lo, range.lo) {
            (Some(p), Some(q)) => Some(p.max(q)),
            (p, q) => p.or(q),
        };
        let n_hi = match (n_hi, range.hi) {
            (Some(p), Some(q)) => Some(p.min(q)),
            (p, q) => p.or(q),
        };
        let (Some(n_lo), Some(n_hi)) = (n_lo, n_hi) else {
            return Err(nf("区間の中に特異点が限りなくあります"));
        };
        if n_hi.saturating_sub(n_lo) > MAX_POINTS {
            return Err(nf("区間の中の特異点が多すぎます"));
        }
        for n in n_lo..=n_hi {
            if !range.contains(n) {
                continue;
            }
            let t = add(vec![b0.clone(), mul(vec![Term::int(n), per.clone()])]);
            if inside(&t, a, b)? {
                out.push(t);
            }
        }
    }
    Ok(out)
}

/// 標本での探し方
#[derive(Clone, Copy, PartialEq)]
enum Scan {
    /// 実部の符号の変わり目（複素数の値の式）
    RealPart,
    /// 符号の変わり目の間に、求めた 0 があるか
    SignChange,
    /// 符号の変わり目に加えて、|g| の極小が 0 に近い所（偶数位の 0）も
    Strict,
}

/// g の x = t（f64）での値（複素数なら実部）。式に数を入れて正規化せず、文字に値を入れてボールで計算する
/// （√ の中の分母の大きい有理数を正規化すると遅い）。0 を含めば精度を上げ、1024 ビットでも 0 を含めば 0
fn sample_at(g: &Term, x: &str, t: f64) -> Option<f64> {
    let q = num::rat_of_literal(t)?;
    for p in [96, 256, 1024] {
        let b = ball::with_values(vec![(x.to_string(), ball::Ball::rat(&q, p))], || ball::eval(g, p)).ok()?;
        if !b.contains_zero() {
            return Some(b.to_f64().0);
        }
    }
    Some(0.0)
}

/// g を区間の 400 点で調べる。求めた 0（`known`）で説明できない符号の変わり目・0 に近い極小があれば Err
fn scan(g: &Term, x: &str, a: &Point, b: &Point, known: &[f64], how: Scan) -> Result<(), Stop> {
    let (lo, hi) = (to_f64(a), to_f64(b));
    let sample = |t: f64| sample_at(g, x, t);
    let map = |s: f64| -> f64 {
        // 無限の区間は s ∈ (0, 1) を写す
        match (lo.is_finite(), hi.is_finite()) {
            (true, true) => lo + (hi - lo) * s,
            (true, false) => lo + s / (1.0 - s),
            (false, true) => hi - (1.0 - s) / s,
            (false, false) => (s - 0.5) / (s * (1.0 - s)),
        }
    };
    let explained = |t0: f64, t1: f64| {
        let (l, h) = if t0 <= t1 { (t0, t1) } else { (t1, t0) };
        known.iter().any(|&z| z >= l - 1e-9 * (1.0 + l.abs()) && z <= h + 1e-9 * (1.0 + h.abs()))
    };
    let n = 400;
    let mut pts: Vec<(f64, f64)> = Vec::new();
    for i in 1..n {
        let t = map(i as f64 / n as f64);
        if !t.is_finite() {
            continue;
        }
        let Some(v) = sample(t) else { continue };
        if let Some(&(tp, vp)) = pts.last() {
            let change = match how {
                Scan::RealPart => (vp > 0.0) != (v > 0.0),
                _ => vp == 0.0 || v == 0.0 || (vp > 0.0) != (v > 0.0),
            };
            if change && !explained(tp, t) {
                return Err(nf("区間の中に、求められない特異点がありそうです"));
            }
        }
        pts.push((t, v));
    }
    if how != Scan::Strict {
        return Ok(());
    }
    // 符号の変わらない 0: |g| の標本の極小を、黄金分割で詰めて 0 に近いか見る
    let big = pts.iter().map(|p| p.1.abs()).fold(0.0, f64::max);
    if big == 0.0 || !big.is_finite() {
        return Ok(());
    }
    let mut tried = 0;
    for w in pts.windows(3) {
        let (l, m, r) = (w[0], w[1], w[2]);
        if !(m.1.abs() < l.1.abs() && m.1.abs() <= r.1.abs() && m.1.abs() < 0.1 * big) {
            continue;
        }
        tried += 1;
        if tried > 64 {
            return Err(nf("区間の中の特異点を調べきれません"));
        }
        let f = |t: f64| sample(t).map(f64::abs).unwrap_or(f64::INFINITY);
        let phi = (5f64.sqrt() - 1.0) / 2.0;
        let (mut p, mut q) = (l.0, r.0);
        let mut best = m.1.abs();
        for _ in 0..90 {
            let (c, d) = (q - phi * (q - p), p + phi * (q - p));
            let (fc, fd) = (f(c), f(d));
            best = best.min(fc).min(fd);
            if fc < fd { q = d } else { p = c }
            if q - p <= 1e-15 * (1.0 + p.abs()) {
                break;
            }
        }
        if best <= 1e-9 * big {
            return Err(nf("区間の中に、符号の変わらない特異点（偶数位の 0）がありそうです"));
        }
    }
    Ok(())
}

fn pi() -> Term {
    Term::Atom(Atom::Pi)
}

/// $\int_{-\infty}^\infty P(x)\,e^{-cx^2 + bx + d}dx$（c > 0。係数は有理数。x を含まない因子は外に出す）: 頂点 $\mu = \frac{b}{2c}$ へずらすと
/// $e^{d + b^2/4c}\sum_j p_{2j}\,\Gamma(j + \frac12)\,c^{-j-\frac12}$（$p$ は $P(x + \mu)$ の係数。奇数次は打ち消す）。山が 0 から遠い
/// $e^{-(x-100)^2}$ は、数値の道も標本が山に当たらないので、式で求める
fn shifted_gaussian(f: &Term, x: &str) -> Option<Term> {
    let fs: Vec<Term> = match f {
        Term::Mul(v) => v.clone(),
        other => vec![other.clone()],
    };
    let (dep, mut out): (Vec<Term>, Vec<Term>) = fs.into_iter().partition(|t| has(t, x));
    let (mut exponent, mut rest) = (Vec::new(), Vec::new());
    for t in dep {
        match t {
            Term::Pow(b, e) if *b == Term::Atom(Atom::E) => exponent.push(*e),
            t => rest.push(t),
        }
    }
    let q = poly::to_poly(&super::commands::expand(&add(exponent)), x)?;
    if q.deg() != 2 || num::sign(&q.0[2]) >= 0 {
        return None;
    }
    let p = poly::to_poly(&mul(rest), x)?;
    let c = -q.0[2].clone();
    let mu = q.0[1].clone() / (c.clone() * Rat::from(Int::from(2)));
    let top = q.0[0].clone() + c.clone() * mu.clone() * mu.clone();
    // P(x + μ) の係数（ホーナーの組み立て除法を繰り返す）
    let mut a = p.0.clone();
    for k in 0..a.len() {
        for i in (k..a.len().saturating_sub(1)).rev() {
            let up = a[i + 1].clone() * &mu;
            a[i] += up;
        }
    }
    let sum = a.iter().enumerate().filter(|(k, v)| k % 2 == 0 && !v.is_zero()).map(|(k, v)| {
        let s = Rat::from(Int::from(k as i64 + 1)) / Rat::from(Int::from(2));
        mul(vec![Term::Num(v.clone()), call(Func::Gamma, vec![Term::Num(s.clone())]), pow(Term::Num(c.clone()), Term::Num(-s))])
    });
    out.push(add(sum.collect()));
    out.push(pow(Term::Atom(Atom::E), Term::Num(top)));
    // 正規分布の密度の √2 √π (2π)^{−1/2} は 1: 2 乗が有理数の 2 乗なら、その有理数にまとめる
    let whole = mul(out.clone());
    let square = super::commands::expand(&mul(out.iter().map(|t| pow(t.clone(), Term::int(2))).collect()));
    if let (Some(q), Ok(v)) = (square.as_rat(), ball::value(&whole, 64)) {
        let root = pow(Term::Num(q.clone()), Term::rat(1, 2));
        if root.as_rat().is_some() && v.is_real() {
            return Some(if v.to_f64().0 < 0.0 { neg(root) } else { root });
        }
    }
    Some(whole)
}

/// 表の型（当てはまらなければ None）
fn table(f: &Term, x: &str, a: &Point, b: &Point) -> Result<Option<Term>, Stop> {
    let xs = Term::Sym(x.into());
    if matches!((a, b), (Point::MinusInf, Point::PlusInf)) {
        if let Some(v) = shifted_gaussian(f, x) {
            return Ok(Some(v));
        }
    }
    let zero_to_inf = is_zero_pt(a) && matches!(b, Point::PlusInf);
    if zero_to_inf {
        // P(x) e^{−c x}（c > 0）: Σ p_n n!/c^{n+1}
        let fs: Vec<Term> = match f {
            Term::Mul(v) => v.clone(),
            other => vec![other.clone()],
        };
        let mut c: Option<Term> = None;
        let mut rest = Vec::new();
        for t in &fs {
            if let Term::Pow(bb, e) = t {
                if **bb == Term::Atom(Atom::E) {
                    if let Some(p) = poly::to_poly(e, x) {
                        if p.deg() == 1 && p.0[0].is_zero() && num::sign(&p.0[1]) < 0 && c.is_none() {
                            c = Some(Term::Num(-p.0[1].clone()));
                            continue;
                        }
                        if p.deg() == 2 && p.0[0].is_zero() && p.0[1].is_zero() && num::sign(&p.0[2]) < 0 {
                            // ガウス: ∫_0^∞ x^{2j} e^{−c x²} = Γ(j + ½) / (2 c^{j+½})（偶数次の多項式 × e^{−c x²}。原始関数に erf が要るので表で。
                            // 奇数次は原始関数が初等的なので、端の極限（LM2 の Gruntz）で求める）
                            let cc = Term::Num(-p.0[2].clone());
                            let others: Vec<Term> = fs.iter().filter(|g| *g != t).cloned().collect();
                            if let Some(q) = poly::to_poly(&mul(others), x) {
                                if q.0.iter().enumerate().all(|(k, a)| k % 2 == 0 || a.is_zero()) {
                                    let mut out = Vec::new();
                                    for (k, a) in q.0.iter().enumerate().filter(|(_, a)| !a.is_zero()) {
                                        let s = Rat::from(Int::from(k as i64 + 1)) / Rat::from(Int::from(2));
                                        out.push(mul(vec![Term::Num(a.clone() / Rat::from(Int::from(2))), call(Func::Gamma, vec![Term::Num(s.clone())]), pow(cc.clone(), Term::Num(-s))]));
                                    }
                                    return Ok(Some(add(out)));
                                }
                            }
                        }
                    }
                }
            }
            rest.push(t.clone());
        }
        if let Some(c) = c {
            let r = mul(rest.clone());
            if let Some(p) = poly::to_poly(&r, x) {
                let mut out = Vec::new();
                let mut fact = Int::ONE;
                for (k, coef) in p.0.iter().enumerate() {
                    if k > 0 {
                        fact *= Int::from(k);
                    }
                    if !coef.is_zero() {
                        out.push(mul(vec![Term::Num(coef.clone() * Rat::from(fact.clone())), pow(c.clone(), Term::int(-(k as i64) - 1))]));
                    }
                }
                return Ok(Some(add(out)));
            }
            // e^{−x} ln x
            if c.is_one() {
                if let [Term::Fn(Func::Ln, arg)] = rest.as_slice() {
                    if arg.len() == 1 && arg[0] == xs {
                        return Ok(Some(neg(Term::Atom(Atom::EulerGamma))));
                    }
                }
            }
        }
        // sin(a x)/x = π/2 · sign(a)
        if let Term::Mul(v) = f {
            if v.len() == 2 && v.contains(&pow(xs.clone(), Term::int(-1))) {
                if let Some(Term::Fn(Func::Sin, arg)) = v.iter().find(|t| matches!(t, Term::Fn(Func::Sin, _))) {
                    if let Some(p) = poly::to_poly(&arg[0], x) {
                        if p.deg() == 1 && p.0[0].is_zero() {
                            let s = num::sign(&p.0[1]);
                            return Ok(Some(mul(vec![Term::rat(s as i64, 2), pi()])));
                        }
                    }
                }
            }
        }
        // x^m / (1 + x^n)（n > m + 1）= π / (n sin(π(m+1)/n))
        if let Some((nn, dd)) = poly::to_rational(f, x) {
            let mono = |p: &poly::Poly| p.0.iter().filter(|c| !c.is_zero()).count() == 1;
            if mono(&nn) && dd.0.iter().filter(|c| !c.is_zero()).count() == 2 && dd.0[0] == Rat::ONE && dd.lc() == Rat::ONE {
                let m = nn.deg();
                let n = dd.deg();
                if n > m + 1 {
                    let c = nn.lc();
                    let s = call(Func::Sin, vec![mul(vec![Term::Num(Rat::from_parts(Int::from(m + 1), Nat::from(n as u64))), pi()])]);
                    return Ok(Some(mul(vec![Term::Num(c / Rat::from(Int::from(n))), pi(), pow(s, Term::int(-1))])));
                }
            }
        }
    }
    // ∫_0^1 arctan(x)/x = G
    if is_zero_pt(a) && matches!(b, Point::Finite(t) if t.is_one()) {
        if *f == mul(vec![call(Func::Atan, vec![xs.clone()]), pow(xs.clone(), Term::int(-1))]) {
            return Ok(Some(Term::Atom(Atom::Catalan)));
        }
    }
    // ∫_0^{2π} 1/(a + b cos x) = 2π/√(a² − b²)（a > |b|）
    if is_zero_pt(a) && matches!(b, Point::Finite(t) if *t == mul(vec![Term::int(2), pi()])) {
        if let Term::Pow(bb, e) = f {
            if **e == Term::int(-1) {
                if let Term::Add(v) = &**bb {
                    let constant = v.iter().find_map(|t| t.as_rat().cloned());
                    let cosc = v.iter().find_map(|t| {
                        let (c, r) = super::term::split_coeff(t);
                        (r == call(Func::Cos, vec![xs.clone()])).then_some(c)
                    });
                    if let (Some(aa), Some(bc), 2) = (constant, cosc, v.len()) {
                        let d = aa.clone() * &aa - bc.clone() * &bc;
                        if num::sign(&aa) > 0 && num::sign(&d) > 0 {
                            return Ok(Some(mul(vec![Term::int(2), pi(), pow(Term::Num(d), Term::rat(-1, 2))])));
                        }
                    }
                }
            }
        }
    }
    Ok(None)
}

/// $|g|$ を区間の中の符号で ±g に置き換える
fn resolve_abs(f: &Term, x: &str, mid: &Term) -> Term {
    match f {
        Term::Fn(Func::Abs, a) if a.len() == 1 && has(&a[0], x) => {
            let v = super::diff::subst(&a[0], x, mid);
            match super::values::real_sign(&v) {
                Some(s) if s < 0 => neg(a[0].clone()),
                Some(_) => a[0].clone(),
                None => f.clone(),
            }
        }
        // ヘヴィサイド関数は区間の中で 0 か 1（段差の点で区間を分けてある）
        Term::Fn(Func::Heaviside, a) if a.len() == 1 && has(&a[0], x) => {
            let v = super::diff::subst(&a[0], x, mid);
            match super::values::real_sign(&v) {
                Some(s) if s != 0 => Term::int((s > 0) as i64),
                _ => f.clone(),
            }
        }
        Term::Add(v) => add(v.iter().map(|t| resolve_abs(t, x, mid)).collect()),
        Term::Mul(v) => mul(v.iter().map(|t| resolve_abs(t, x, mid)).collect()),
        Term::Pow(b, e) => pow(resolve_abs(b, x, mid), resolve_abs(e, x, mid)),
        Term::Fn(g, a) => call(*g, a.iter().map(|t| resolve_abs(t, x, mid)).collect()),
        _ => f.clone(),
    }
}

/// 奇関数か（f(−x) = −f(x) が式の形で成り立つ）
fn is_odd(f: &Term, x: &str) -> bool {
    let m = super::diff::subst(f, x, &neg(Term::Sym(x.into())));
    add(vec![m, f.clone()]).is_zero()
}

/// $\int_a^b f\,dx$（`asm` は文字の性質。原始関数の場合分けに使う。文書 7 の EX8）
pub fn definite(f: &Term, x: &str, a: &Point, b: &Point, asm: &Assumptions) -> Result<Term, Stop> {
    let (lo, hi) = (to_f64(a), to_f64(b));
    if lo.is_nan() || hi.is_nan() {
        return Err(nf("積分の端の値が決まりません"));
    }
    // 端の大小は厳密に（f64 で同じでも違う端がある。#303）。
    // 複素数の端（複素平面の線分の積分）は今までどおり実部で並べ、特異点・不連続な点も実部の間で探す
    let complex = !is_real_end(a) || !is_real_end(b);
    let (ra, rb) = if complex { (real_part(a)?, real_part(b)?) } else { (a.clone(), b.clone()) };
    if complex {
        if let (Point::Finite(ta), Point::Finite(tb)) = (a, b) {
            if ball::is_zero(&add(vec![tb.clone(), neg(ta.clone())]), &mut Vec::new()) == Some(true) {
                return Ok(Term::zero());
            }
        }
    }
    match cmp_points(&ra, &rb) {
        Some(Ordering::Equal) if !complex => return Ok(Term::zero()),
        Some(Ordering::Greater) => return definite(f, x, b, a, asm).map(neg),
        Some(_) => {}
        None => return Err(nf("積分の端の大小が決まりません")),
    }
    if has_dirac(f) {
        return sift(f, x, a, b, asm);
    }
    // 根号の中が 1 ± cos θ・1 ± sin θ の定数倍（曲線の長さ）は、半角の公式で絶対値に
    if !complex {
        if let Some(g) = super::half_angle::opened(f, x) {
            if let Ok(v) = definite(&g, x, a, b, asm) {
                return Ok(v);
            }
        }
    }
    if let Some(v) = table(f, x, a, b)? {
        return Ok(v);
    }
    // ベキ級数の項別積分・三角関数のメリン変換
    if let Some(v) = if complex { None } else { super::mellin::closed(f, x, a, b, asm) } {
        return Ok(v);
    }
    // 肩が複素数の e^{−x²−3ix}・e^{−|x|−2ix}（文書 44 の CN5）と、係数が有理数でない e^{−πx²}
    if !complex && (super::term::has_i(f) || super::fourier::irrational_rate(f, x)) {
        if let Some(c) = super::fourier::closed(f, x, a, b, asm).filter(|c| c.positive.is_empty() && c.nonzero.is_empty()) {
            return Ok(c.value);
        }
    }
    // 留数による実積分（文書 8 の CF0）: 有理関数 × 振動の (−∞, ∞)、cos・sin の有理式の 1 周期
    if let Some(v) = super::residue::real_integral(f, x, a, b)? {
        return Ok(v);
    }
    let (sing, kinks) = split_points(f, x, &ra, &rb)?;
    // 対称な有限の区間で奇関数（特異点が無ければ）は 0
    if sing.is_empty() && lo.is_finite() && (lo + hi).abs() < 1e-300 && is_odd(f, x) {
        if let (Point::Finite(ta), Point::Finite(tb)) = (a, b) {
            if add(vec![ta.clone(), tb.clone()]).is_zero() {
                return Ok(Term::zero());
            }
        }
    }
    let cuts = cuts_at(f, x, (a, &ra), (b, &rb), &sing, &kinks)?;
    let mut total = Vec::new();
    for w in cuts.points.windows(2) {
        let piece = integrand_between(f, x, &w[0], &w[1], &cuts);
        // 段や折れ目で分けて式が 1 つになった区間は、原始関数の無い公式（∫₀^∞ e^{−x²}dx など）も使う
        if cuts.folded && !complex && !has_abs(&piece) {
            if piece.is_zero() {
                continue;
            }
            if let Some(v) = table(&piece, x, &w[0].at, &w[1].at)? {
                total.push(v);
                continue;
            }
        }
        for p in pieces(&piece, x, &w[0], &w[1], &cuts, asm)? {
            let vb = end_value(&p.anti, x, &p.b.0, -1, p.b.1, &p.a.0)?;
            let va = end_value(&p.anti, x, &p.a.0, 1, p.a.1, &p.b.0)?;
            total.push(add(vec![vb, neg(va)]));
        }
    }
    Ok(add(total))
}

/// 区間を分ける点 1 つ
pub(crate) struct Cut {
    pub at: Point,
    /// 大小を比べる点（複素数の端は実部。ほかは `at`）
    real: Point,
    /// 特異点か（片側の極限で値を取る）
    pub singular: bool,
}

/// 積分の区間を、特異点と折れ目で分けたもの（端も含む）
pub(crate) struct Cuts {
    pub points: Vec<Cut>,
    /// 折れ目（$\lvert g\rvert$・段差）があるか
    folded: bool,
    /// 中身の困る部分式の芯
    guards: Vec<Term>,
}

/// 分けた区間の 1 つと、その上の原始関数。端は（点, 特異点か）
pub(crate) struct Piece {
    pub f: Term,
    pub anti: Term,
    pub a: (Point, bool),
    pub b: (Point, bool),
}

/// 実数の区間 $a<b$ を分ける
pub(crate) fn cuts(f: &Term, x: &str, a: &Point, b: &Point) -> Result<Cuts, Stop> {
    if !is_real_end(a) || !is_real_end(b) {
        return Err(nf("端が実数でない積分です"));
    }
    let (sing, kinks) = split_points(f, x, a, b)?;
    cuts_at(f, x, (a, a), (b, b), &sing, &kinks)
}

/// 区間を、分ける点で分ける（同じ点は 1 つにし、特異点の印を残す）。端は（端, 大小を比べる点）
fn cuts_at(f: &Term, x: &str, a: (&Point, &Point), b: (&Point, &Point), sing: &[Term], kinks: &[Term]) -> Result<Cuts, Stop> {
    let mut cuts: Vec<(Term, bool)> = sing.iter().map(|r| (r.clone(), true)).collect();
    for k in kinks {
        if !sing.iter().any(|s| cmp_terms(s, k) == Some(Ordering::Equal)) {
            cuts.push((k.clone(), false));
        }
    }
    let mut order: Vec<Term> = cuts.iter().map(|c| c.0.clone()).collect();
    sort_exact(&mut order)?;
    let mut points = vec![Cut { at: a.0.clone(), real: a.1.clone(), singular: is_endpoint_singular(f, x, a.0) }];
    for t in order {
        let s = cuts.iter().any(|(c, s)| *s && cmp_terms(c, &t) == Some(Ordering::Equal));
        points.push(Cut { at: Point::Finite(t.clone()), real: Point::Finite(t), singular: s });
    }
    points.push(Cut { at: b.0.clone(), real: b.1.clone(), singular: is_endpoint_singular(f, x, b.0) });
    Ok(Cuts { points, folded: !kinks.is_empty() || has_abs(f), guards: guard_cores(f, x).into_iter().map(|g| g.0).collect() })
}

/// 隣り合う 2 点の間の中身（$\lvert g\rvert$ は、間での符号で開く）
pub(crate) fn integrand_between(f: &Term, x: &str, a: &Cut, b: &Cut, cuts: &Cuts) -> Term {
    if cuts.folded { resolve_abs(f, x, &midpoint(&a.at, &b.at)) } else { f.clone() }
}

/// 隣り合う 2 点の間の原始関数。原始関数の不連続な点（置換 t = tan(x/2)・tan x の極など）でも分け、そこでは片側の極限を取る（#297）
pub(crate) fn pieces(piece: &Term, x: &str, a: &Cut, b: &Cut, cuts: &Cuts, asm: &Assumptions) -> Result<Vec<Piece>, Stop> {
    let g = super::integrate::antiderivative_with(piece, x, asm)?.ok_or_else(|| nf("原始関数が見つかりません"))?;
    let mut sub = vec![(a.at.clone(), a.singular)];
    sub.extend(jumps_inside(&g, x, &a.real, &b.real, &cuts.guards)?.into_iter().map(|t| (Point::Finite(t), true)));
    sub.push((b.at.clone(), b.singular));
    Ok(sub.windows(2).map(|s| Piece { f: piece.clone(), anti: g.clone(), a: s[0].clone(), b: s[1].clone() }).collect())
}

/// 原始関数 g の、開区間 (a, b) の中の不連続になりうる点（g の困る部分式の 0。中身 f の困る部分式と同じものは除く。小さい順）
fn jumps_inside(g: &Term, x: &str, a: &Point, b: &Point, f_guards: &[Term]) -> Result<Vec<Term>, Stop> {
    let mut out = Vec::new();
    for (h, kink) in guard_cores(g, x) {
        // 折れ目（|u|）では原始関数は連続。中身の困る部分式の 0 は、もう区間の端にしてある
        if kink || f_guards.contains(&h) {
            continue;
        }
        out.extend(zeros_inside(&h, x, a, b)?);
    }
    sort_exact(&mut out)?;
    Ok(out)
}

fn has_dirac(t: &Term) -> bool {
    match t {
        Term::Fn(Func::Dirac, _) => true,
        Term::Add(v) | Term::Mul(v) | Term::Fn(_, v) => v.iter().any(has_dirac),
        Term::Pow(b, e) => has_dirac(b) || has_dirac(e),
        _ => false,
    }
}

/// デルタ関数の項 $\int_a^b g(x)\,\delta(cx + d)\,dx = \frac{g(x_0)}{\lvert c\rvert}$（$x_0 = -d/c$ が区間の中）・0（外）。
/// 残りの項はふつうの定積分。$x_0$ が端にある・中身が 1 次式でないときは計算しない
fn sift(f: &Term, x: &str, a: &Point, b: &Point, asm: &Assumptions) -> Result<Term, Stop> {
    let e = super::commands::expand(f);
    let terms = match &e {
        Term::Add(v) => v.clone(),
        o => vec![o.clone()],
    };
    let mut out = Vec::new();
    let mut rest = Vec::new();
    for term in terms {
        if !has_dirac(&term) {
            rest.push(term);
            continue;
        }
        let fs = match &term {
            Term::Mul(v) => v.clone(),
            o => vec![o.clone()],
        };
        let (ds, gs): (Vec<Term>, Vec<Term>) = fs.into_iter().partition(|g| matches!(g, Term::Fn(Func::Dirac, _)));
        let [Term::Fn(_, arg)] = ds.as_slice() else { return Err(nf("デルタ関数の積は積分できません")) };
        let g = mul(gs);
        if has_dirac(&g) {
            return Err(nf("デルタ関数の中のデルタ関数は積分できません"));
        }
        let (n, d) = super::poly::to_rational(&arg[0], x).ok_or_else(|| nf("デルタ関数の中身が 1 次式でありません"))?;
        if d.deg() != 0 || n.deg() != 1 {
            return Err(nf("デルタ関数の中身が 1 次式でありません"));
        }
        let c = n.0[1].clone() / d.0[0].clone();
        let x0 = -(n.0[0].clone() / d.0[0].clone()) / c.clone();
        // 位置と端の比べは厳密に（#303）
        let p0 = Point::Finite(Term::Num(x0.clone()));
        let (l, r) = match (cmp_points(a, &p0), cmp_points(&p0, b)) {
            (Some(l), Some(r)) => (l, r),
            _ => return Err(nf("デルタ関数の位置が区間の中か決まりません")),
        };
        if l == Ordering::Equal || r == Ordering::Equal {
            return Err(nf("デルタ関数の位置が積分の端にあります（値が決まりません）"));
        }
        if l == Ordering::Less && r == Ordering::Less {
            let w = if num::sign(&c) < 0 { -c } else { c };
            out.push(mul(vec![super::diff::subst(&g, x, &Term::Num(x0)), Term::Num(Rat::ONE / w)]));
        }
    }
    let rest = add(rest);
    if !rest.is_zero() {
        out.push(definite(&rest, x, a, b, asm)?);
    }
    Ok(add(out))
}

fn has_abs(t: &Term) -> bool {
    match t {
        Term::Fn(Func::Abs | Func::Heaviside, _) => true,
        Term::Add(v) | Term::Mul(v) | Term::Fn(_, v) => v.iter().any(has_abs),
        Term::Pow(b, e) => has_abs(b) || has_abs(e),
        _ => false,
    }
}

fn midpoint(a: &Point, b: &Point) -> Term {
    match (a, b) {
        (Point::Finite(p), Point::Finite(q)) => mul(vec![Term::rat(1, 2), add(vec![p.clone(), q.clone()])]),
        (Point::Finite(p), Point::PlusInf) => add(vec![p.clone(), Term::one()]),
        (Point::MinusInf, Point::Finite(q)) => add(vec![q.clone(), Term::int(-1)]),
        _ => Term::zero(),
    }
}

/// 端が特異点か（中身に入れると値が決まらない）
fn is_endpoint_singular(f: &Term, x: &str, p: &Point) -> bool {
    match p {
        Point::Finite(v) => match super::diff::subst_checked(f, x, v) {
            Ok(t) => !t.is_number() || ball::value(&t, 64).is_err(),
            Err(()) => true,
        },
        _ => true,
    }
}
