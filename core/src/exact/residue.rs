//! 留数と、留数による積分（計画 `docs/plan-exact-areas.md` の CF0）。
//!
//! - [`residue`]: $\operatorname{Res}_{z=a} f$ は、$z = a + h$ のローラン展開（LM0 の [`super::series`]）の $h^{-1}$ の係数。
//!   極の位数は展開の先頭の指数で決まる（分母の因数分解と同じ）。展開できない真性特異点は、$f$ が $a$ の外で正則な形
//!   （多項式 × $e^{c/(z-a)}$・$\sin\frac{1}{z}$ など）なら $z = a + \frac1w$ と置いた $w$ の展開の $w^1$ の係数
//! - 記法 `@res(z, a) f`（文書 6 の Z3 の書き方）と、円の経路の複素積分 `@intset((z), abs(z − c) = r; {d_z}) f`
//!   （$2\pi i\sum \operatorname{Res}$。極は分母の多項式の根と $\sin$・$\cos$ の零点）
//! - [`real_integral`]（定積分 IG2 の 1 つの方法）: $\int_{-\infty}^\infty R(x)e^{iax}dx$（ジョルダンの補題。実軸の上の 1 位の極は、
//!   中身がそこで正則なら主値の半分）と、その $\cos$・$\sin$・偶関数の $\int_0^\infty$、$\int_0^{2\pi} R(\cos\theta, \sin\theta)\,d\theta$（$z = e^{i\theta}$）

use super::complex;
use super::convert::Converter;
use super::limit::Point;
use super::num::{self, Int, Rat};
use super::poly::{self, Poly};
use super::series::{self, Map, LOG_H};
use super::term::{self, add, call, mul, neg, pow, Atom, Term};
use super::{ball, Budget, Stop};
use crate::functions::Func;
use crate::parser::Expr;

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

fn i() -> Term {
    Term::Atom(Atom::I)
}

fn two_pi_i() -> Term {
    mul(vec![Term::int(2), Term::Atom(Atom::Pi), i()])
}

/// 正則な関数の組み合わせか（留数を展開で読んでよい形。絶対値・偏角・分岐のある関数を含まない）
pub(super) fn meromorphic(t: &Term, z: &str) -> bool {
    if !has(t, z) {
        return true;
    }
    match t {
        Term::Sym(_) => true,
        Term::Add(v) | Term::Mul(v) => v.iter().all(|a| meromorphic(a, z)),
        Term::Pow(b, e) => {
            if has(e, z) {
                // a^{g(z)}（a は正の数か e）
                !has(b, z) && (term::is_positive_number(b) || **b == Term::Atom(Atom::E)) && meromorphic(e, z)
            } else {
                e.as_rat().and_then(num::as_int).is_some() && meromorphic(b, z)
            }
        }
        Term::Fn(f, a) => {
            matches!(f, Func::Sin | Func::Cos | Func::Tan | Func::Sec | Func::Csc | Func::Cot | Func::Sinh | Func::Cosh | Func::Tanh | Func::Exp | Func::Gamma | Func::Zeta)
                && a.len() == 1
                && meromorphic(&a[0], z)
        }
        _ => false,
    }
}

/// 点 `at` のまわりで 1 つの値の、正則か極の式か。$\ln u$・$u^{p/q}$ は、$u(at)$ が 0・∞・負の実数（主値の切れ目）でないときだけ
pub(super) fn single(t: &Term, z: &str, at: &Term) -> bool {
    if !has(t, z) {
        return true;
    }
    let apart = |u: &Term| {
        let Ok(v) = super::diff::subst_checked(u, z, at) else { return false };
        let Ok(b) = ball::value(&v, 64) else { return false };
        let (re, im) = b.to_f64();
        !b.contains_zero() && re.is_finite() && im.is_finite() && (re > 0.0 || im.abs() > 1e-12 * re.abs())
    };
    match t {
        Term::Add(v) | Term::Mul(v) => v.iter().all(|a| single(a, z, at)),
        Term::Pow(b, e) if e.as_rat().is_some_and(|q| num::as_int(q).is_none()) => single(b, z, at) && apart(b),
        Term::Pow(b, e) if !has(e, z) && e.as_rat().is_some() => single(b, z, at),
        Term::Pow(b, e) if has(e, z) && !has(b, z) && (term::is_positive_number(b) || **b == Term::Atom(Atom::E)) => single(e, z, at),
        Term::Fn(Func::Ln, a) if a.len() == 1 => single(&a[0], z, at) && apart(&a[0]),
        Term::Fn(Func::Sin | Func::Cos | Func::Sinh | Func::Cosh | Func::Exp, a) => a.iter().all(|u| single(u, z, at)),
        t => meromorphic(t, z),
    }
}

/// 展開の $h^{-1}$ の係数（指数が整数でない・$\ln h$ がある・打ち切りが足りないなら None）
fn coefficient(s: &series::Ser, k: i64) -> Option<Term> {
    let target = Rat::from(Int::from(k));
    if s.order <= target {
        return None;
    }
    if s.terms.iter().any(|(e, c)| num::as_int(e).is_none() || has(c, LOG_H)) {
        return None;
    }
    Some(add(s.terms.iter().filter(|(e, _)| *e == target).map(|(_, c)| c.clone()).collect()))
}

/// $\operatorname{Res}_{z=a} f$。極（と、$a$ の外で正則な形の真性特異点）だけ。求められなければ None
pub fn residue(f: &Term, z: &str, at: &Term, budget: &Budget) -> Result<Option<Term>, Stop> {
    if !at.is_number() || !meromorphic(f, z) && !single(f, z, at) {
        return Ok(None);
    }
    let map = Map::Finite(at.clone(), 1);
    for cap in [1i64, 4, 12] {
        budget.charge(1000).map_err(|_| Stop::TimeUp)?;
        match series::expand(f, z, &map, &Rat::from(Int::from(cap))) {
            Ok(s) => {
                if let Some(c) = coefficient(&s, -1) {
                    return Ok(Some(clean_zero(c)));
                }
                if s.terms.iter().any(|(e, c)| num::as_int(e).is_none() || has(c, LOG_H)) {
                    return Ok(None);
                }
            }
            Err(Stop::TimeUp) => return Err(Stop::TimeUp),
            // 打ち切りが短くて先頭が消えた（cot の sin の逆数）なら、長くしてやり直す
            Err(_) => continue,
        }
    }
    // 真性特異点: f が a の外で正則な形なら、z = a + 1/w の展開（w → 0）が a のまわりのローラン展開と同じ
    if outside_regular(f, z, at) {
        let w = "#w";
        let g = super::diff::subst(f, z, &add(vec![at.clone(), pow(Term::Sym(w.into()), Term::int(-1))]));
        for cap in [3i64, 8] {
            match series::expand(&g, w, &Map::Finite(Term::zero(), 1), &Rat::from(Int::from(cap))) {
                Ok(s) => {
                    if let Some(c) = coefficient(&s, 1) {
                        return Ok(Some(clean_zero(c)));
                    }
                }
                Err(Stop::TimeUp) => return Err(Stop::TimeUp),
                Err(_) => break,
            }
        }
    }
    Ok(None)
}

/// 値が 0 の数は 0 にする（打ち消し合いが正規化で消えきらないとき）
fn clean_zero(c: Term) -> Term {
    if c.is_number() && !c.is_zero() && ball::is_zero(&c, &mut Vec::new()) == Some(true) {
        return Term::zero();
    }
    c
}

/// f の特異点が a だけか（z の多項式と、$\frac{1}{(z-a)^k}$ の多項式を中身にした整関数の組み合わせ）
pub(super) fn outside_regular(t: &Term, z: &str, a: &Term) -> bool {
    if !has(t, z) {
        return true;
    }
    match t {
        Term::Sym(_) => true,
        Term::Add(v) | Term::Mul(v) => v.iter().all(|u| outside_regular(u, z, a)),
        Term::Pow(b, e) if !has(e, z) => {
            let Some(k) = e.as_rat().and_then(num::as_int) else { return false };
            if k >= Int::ZERO {
                return outside_regular(b, z, a);
            }
            // (p z + q)^{−k} で、根が a
            match super::solve::poly_in(b, z) {
                Some(c) if c.len() == 2 && c.iter().all(Term::is_number) => add(vec![mul(vec![c[1].clone(), a.clone()]), c[0].clone()]).is_zero(),
                _ => false,
            }
        }
        Term::Pow(b, e) => **b == Term::Atom(Atom::E) && outside_regular(e, z, a),
        Term::Fn(Func::Exp | Func::Sin | Func::Cos | Func::Sinh | Func::Cosh, v) => v.len() == 1 && outside_regular(&v[0], z, a),
        _ => false,
    }
}

// ---------------------------------------------------------------- 記法

/// 留数の記法 `@res(z, a) f`（文書 6 の Z3。`\operatorname{Res}_{z=a} f`）
pub(crate) fn res_handler(c: &mut Converter, var: &str, args: &[Expr], body: &Expr) -> Result<Term, Stop> {
    let [a] = args else { return Err(nf("留数は Res_{z=a} f の形で書いてください")) };
    let at = c.term(a)?;
    if !at.is_number() {
        return Err(nf("留数の点が数になりません"));
    }
    let f = match c.integrand(var, body) {
        Ok(f) => f,
        // 定義した関数の名前だけ（Res_{z=0} f）なら f(z)
        Err(e) => match body {
            Expr::Var(name) => c.integrand(var, &Expr::Apply { name: name.clone(), primes: 0, args: vec![Expr::Var(var.into())] }).map_err(|_| e)?,
            _ => return Err(e),
        },
    };
    c.analytic = true;
    residue(&f, var, &at, &Budget::new(super::DEFAULT_WORK))?.ok_or_else(|| nf("留数が求められません（極でない特異点か、展開できない形です）"))
}

/// 等式で書いた閉じた経路（楕円・$\lvert z^2-1\rvert=2$ など）の $\oint f\,dz=2\pi i\sum\operatorname{ind}(a)\operatorname{Res}_{z=a}f$。
/// 極と留数は厳密に求め、回転数だけは数でたどった経路から読む（整数なので、極が経路から十分離れていれば丸めで変わらない。近ければ答えない）
fn traced_contour(c: &mut Converter, conds: &[Expr], body: &Expr) -> Result<Term, Stop> {
    let path = c.traced_path(conds).ok_or_else(|| nf("この経路の複素積分はまだ厳密に計算できません（閉じた経路だけ）"))?;
    let f = c.integrand(crate::contour::COMPLEX_VAR, body)?;
    traced(c, &path, &f)
}

/// $z$ の条件で書いた閉じた曲線の上の積分（円なら円として）
pub(super) fn curve(c: &mut Converter, conds: &[Expr], body: &Expr) -> Result<Term, Stop> {
    traced_contour(c, conds, body)
}

/// 数でたどった閉じた経路 `path` の上の、有理型の f（文字 z の式）の積分
pub(super) fn traced(c: &mut Converter, path: &crate::contour::Contour, f: &Term) -> Result<Term, Stop> {
    let traced = crate::contour::Traced::new(path, c.params).ok_or_else(|| nf("経路を数にできません"))?;
    let ends: Vec<_> = traced.pieces.iter().map(|p| (p.points[0].1, p.points[p.points.len() - 1].1)).collect();
    if !crate::contour::all_closed(&ends, 1e-9 * traced.length) {
        return Err(nf("端のある経路は、留数では計算できません"));
    }
    // 経路を囲む円（極を探す範囲。0 を中心に）
    let far = traced.pieces.iter().flat_map(|p| &p.points).fold(0.0f64, |m, p| m.max(p.1.norm()));
    if !(far < 1e6) {
        return Err(nf("経路が大きすぎます"));
    }
    let z = crate::contour::COMPLEX_VAR;
    c.analytic = true;
    let budget = Budget::new(super::DEFAULT_WORK);
    if !meromorphic(f, z) {
        return Err(nf("中身が正則な関数の組み合わせではありません"));
    }
    let Some(cands) = pole_candidates(f, z, &Term::zero(), &Term::int(far.ceil() as i64 + 1), &budget)? else { return Err(nf("中身の極が求められません")) };
    let mut sum = Vec::new();
    for p in cands {
        let (re, im) = ball::value(&p, 64).map(|b| b.to_f64()).map_err(|_| nf("中身の極を数にできません"))?;
        let at = num_complex::Complex64::new(re, im);
        if !(traced.closest(at).2 > 1e-6 * traced.length) {
            return Err(nf("極が経路に近すぎて、中か外かを決められません"));
        }
        let turns = crate::contour::winding(path, at, c.params).map_err(|_| nf("回転数が決まりません"))?;
        if turns != 0 {
            let r = residue(f, z, &p, &budget)?.ok_or_else(|| nf("経路の中の特異点の留数が求められません"))?;
            sum.push(mul(vec![Term::int(turns), r]));
        }
    }
    Ok(mul(vec![two_pi_i(), add(sum)]))
}

/// 円の経路の複素積分 `@intset((z), abs(p z + q) = r; {d_z}) f` = $2\pi i\sum\operatorname{Res}$（経路の中の極）。円でない等式の経路は [`traced_contour`]
pub(crate) fn contour_handler(c: &mut Converter, args: &[Expr]) -> Result<Term, Stop> {
    match circle_contour(c, args) {
        Err(Stop::NotFound(m)) if m == NOT_CIRCLE => {
            let conds: Vec<Expr> = args[1..args.len() - 1].iter().filter(|a| !matches!(a, Expr::Op { op, .. } if op.starts_with("mode:"))).cloned().collect();
            traced_contour(c, &conds, &args[args.len() - 1])
        }
        r => r,
    }
}

/// 円の上に極があるときの理由
pub(crate) const ON_CIRCLE: &str = "経路の上に特異点があります";

const NOT_CIRCLE: &str = "円の経路ではありません";

/// 円の経路。中身の積分の文字は z か、別の z があれば印 `inner_w` の `#w`
pub(crate) fn circle_contour(c: &mut Converter, args: &[Expr]) -> Result<Term, Stop> {
    let unsupported = || nf(NOT_CIRCLE);
    let [Expr::Var(zv), Expr::Op { op: rel, args: sides }, Expr::Op { op: mode, args: m }, body] = args else { return Err(unsupported()) };
    let letter = match mode.strip_prefix(crate::contour::INNER) {
        Some(v) => format!("#{v}"),
        None if mode == "mode:d_z" => crate::contour::COMPLEX_VAR.to_string(),
        None => return Err(unsupported()),
    };
    if *zv != letter || rel != "rel:=" || !m.is_empty() {
        return Err(unsupported());
    }
    let (center, rad) = circle(c, sides, zv)?.ok_or_else(unsupported)?;
    let f = c.integrand(zv, body)?;
    c.analytic = true;
    around(&f, zv, &center, &rad)
}

/// 等式の両辺 $\lvert pz+q\rvert=r$ の円の中心と半径。円でなければ None
pub(super) fn circle(c: &mut Converter, sides: &[Expr], z: &str) -> Result<Option<(Term, Term)>, Stop> {
    let [left, right] = sides else { return Ok(None) };
    let (inner, radius) = match (left, right) {
        (Expr::Call(Func::Abs, a), r) | (r, Expr::Call(Func::Abs, a)) if a.len() == 1 => (&a[0], r),
        _ => return Ok(None),
    };
    let lin = c.integrand(z, inner)?;
    let r = c.term(radius)?;
    let Some(pq) = super::solve::poly_in(&lin, z).filter(|v| v.len() == 2 && v.iter().all(Term::is_number) && !v[1].is_zero()) else { return Ok(None) };
    if super::values::real_sign(&r) != Some(1) || term::has_i(&r) {
        return Err(nf("円の半径が正の数になりません"));
    }
    // 中心 −q/p、半径 r/|p|
    let center = neg(mul(vec![pq[0].clone(), pow(pq[1].clone(), Term::int(-1))]));
    let rad = mul(vec![r, pow(call(Func::Abs, vec![pq[1].clone()]), Term::int(-1))]);
    Ok(Some((center, rad)))
}

/// 円 $\lvert z-c\rvert=r$（反時計回りに 1 周）の上の、有理型の f の積分
pub(super) fn around(f: &Term, z: &str, center: &Term, rad: &Term) -> Result<Term, Stop> {
    let budget = Budget::new(super::DEFAULT_WORK);
    if !meromorphic(f, z) && !cut_outside(f, z, center, rad) {
        return Err(nf("中身が正則な関数の組み合わせではありません"));
    }
    // g'/g の形は、零点を式で書かずに個数だけで決まる（5 次以上の g や、根号の重なる g）
    if let Some(m) = super::winding::logarithmic(f, z, center, rad) {
        return Ok(mul(vec![two_pi_i(), m]));
    }
    let Some(cands) = pole_candidates(f, z, center, rad, &budget)? else {
        // D'/D の形なら、極が式で書けなくても、円の中の零点の個数で（偏角の原理。検算 q11）
        let place = |t: &Term| ball::value(t, 64).ok().map(|b| b.to_f64());
        let count = || {
            let ((n, d), (x, y), (r, _)) = (gfrac(f, z)?, place(center)?, place(rad)?);
            super::gaussian_roots::logarithmic(&n.list(), &d.list(), num_complex::Complex64::new(x, y), r)
        };
        return match count() {
            Some(m) => Ok(mul(vec![two_pi_i(), m])),
            None if super::winding::on_circle(&super::winding::denominator(f), z, center, rad).is_some() => Err(nf(ON_CIRCLE)),
            None => Err(nf("中身の極が求められません")),
        };
    };
    let mut sum = Vec::new();
    for p in cands {
        let d = add(vec![p.clone(), neg(center.clone())]);
        let d2 = add(vec![mul(vec![call(Func::Re, vec![d.clone()]), call(Func::Re, vec![d.clone()])]), mul(vec![call(Func::Im, vec![d.clone()]), call(Func::Im, vec![d])]), neg(mul(vec![rad.clone(), rad.clone()]))]);
        match inside(&d2) {
            Some(true) => {
                let r = residue(f, z, &p, &budget)?.ok_or_else(|| nf("経路の中の特異点の留数が求められません"))?;
                sum.push(r);
            }
            Some(false) => {}
            None => {
                // 経路の上: 極なら積分は発散する（文書 6 の 2.4）。正則なら数えない
                let s = series::leading(f, z, &Map::Finite(p.clone(), 1));
                if !matches!(&s, Ok((e, _)) if num::sign(e) >= 0) {
                    return Err(nf(ON_CIRCLE));
                }
            }
        }
    }
    Ok(mul(vec![two_pi_i(), add(sum)]))
}

/// 有理型の式で、$\ln u$・$u^{p/q}$（$u=\alpha z+\beta$）の主値の切れ目が閉じた円板に掛からないか。
/// $u$ の像は中心 $\alpha c+\beta$・半径 $\lvert\alpha\rvert r$ の円板なので、負の実軸（0 も）との距離を比べる
fn cut_outside(t: &Term, z: &str, center: &Term, rad: &Term) -> bool {
    if !has(t, z) {
        return true;
    }
    let clear = |u: &Term| {
        let Some(v) = super::solve::poly_in(u, z).filter(|v| v.len() == 2 && v.iter().all(Term::is_number)) else { return false };
        let value = |t: &Term| ball::value(t, 64).ok().map(|b| b.to_f64()).filter(|v| v.0.is_finite() && v.1.is_finite());
        let (Some(at), Some(a), Some(r)) = (value(&add(vec![mul(vec![v[1].clone(), center.clone()]), v[0].clone()])), value(&v[1]), value(rad)) else { return false };
        let away = if at.0 > 0.0 { at.0.hypot(at.1) } else { at.1.abs() };
        away > a.0.hypot(a.1) * r.0 * (1.0 + 1e-9)
    };
    match t {
        Term::Add(v) | Term::Mul(v) => v.iter().all(|a| cut_outside(a, z, center, rad)),
        Term::Pow(b, e) if !has(e, z) => match e.as_rat() {
            Some(q) if num::as_int(q).is_some() => cut_outside(b, z, center, rad),
            Some(_) => clear(b),
            None => false,
        },
        Term::Pow(b, e) => !has(b, z) && (term::is_positive_number(b) || **b == Term::Atom(Atom::E)) && cut_outside(e, z, center, rad),
        Term::Fn(Func::Ln, a) => a.len() == 1 && clear(&a[0]),
        t => meromorphic(t, z),
    }
}

/// 数 d（実数）が負なら Some(true)、正なら Some(false)、0 なら None
fn inside(d: &Term) -> Option<bool> {
    if d.is_zero() {
        return None;
    }
    for bits in [64usize, 256] {
        if let Ok(b) = ball::value(d, bits) {
            if !b.contains_zero() {
                return Some(b.re.sign() == dashu::base::Sign::Negative);
            }
        }
    }
    if ball::is_zero(d, &mut Vec::new()) == Some(true) {
        return None;
    }
    // 決まらない（とても近い）: 経路の上として扱う
    None
}

/// 中身 f の、中心 c・半径 r の円の中か近くにある、特異点の候補（分母の多項式の根と、sin・cos の 1 次式の零点）
fn pole_candidates(f: &Term, z: &str, center: &Term, rad: &Term, budget: &Budget) -> Result<Option<Vec<Term>>, Stop> {
    let mut out = Vec::new();
    if !collect_poles(f, z, center, rad, budget, &mut out)? {
        return Ok(None);
    }
    let mut uniq: Vec<Term> = Vec::new();
    for p in out {
        let a = ball::value(&p, 64).map(|b| b.to_f64()).unwrap_or((f64::NAN, f64::NAN));
        if !uniq.iter().any(|q| {
            let b = ball::value(q, 64).map(|b| b.to_f64()).unwrap_or((f64::NAN, f64::NAN));
            (a.0 - b.0).hypot(a.1 - b.1) <= 1e-12 * (1.0 + a.0.hypot(a.1))
        }) {
            uniq.push(p);
        }
    }
    Ok(Some(uniq))
}

fn collect_poles(t: &Term, z: &str, center: &Term, rad: &Term, budget: &Budget, out: &mut Vec<Term>) -> Result<bool, Stop> {
    if !has(t, z) {
        return Ok(true);
    }
    match t {
        Term::Sym(_) => Ok(true),
        Term::Add(v) | Term::Mul(v) => {
            for a in v {
                if !collect_poles(a, z, center, rad, budget, out)? {
                    return Ok(false);
                }
            }
            Ok(true)
        }
        Term::Pow(b, e) if !has(e, z) => {
            if num::sign(e.as_rat().unwrap_or(&Rat::ZERO)) < 0 {
                if !zeros(b, z, center, rad, budget, out)? {
                    return Ok(false);
                }
            }
            collect_poles(b, z, center, rad, budget, out)
        }
        Term::Pow(_, e) => collect_poles(e, z, center, rad, budget, out),
        Term::Fn(f, a) => {
            let g = &a[0];
            let ok = match f {
                Func::Tan | Func::Sec => zeros(&call(Func::Cos, vec![g.clone()]), z, center, rad, budget, out)?,
                Func::Cot | Func::Csc => zeros(&call(Func::Sin, vec![g.clone()]), z, center, rad, budget, out)?,
                Func::Tanh => false,
                Func::Gamma | Func::Zeta => match super::known_poles::poles(*f, g, z, center, rad) {
                    Some(p) => {
                        out.extend(p);
                        true
                    }
                    None => false,
                },
                _ => true,
            };
            Ok(ok && collect_poles(g, z, center, rad, budget, out)?)
        }
        _ => Ok(false),
    }
}

/// b の零点（多項式の根・sin(αz + β)・cos(αz + β) の零点のうち円の近く）を out に足す。求められなければ false
fn zeros(b: &Term, z: &str, center: &Term, rad: &Term, budget: &Budget, out: &mut Vec<Term>) -> Result<bool, Stop> {
    if !has(b, z) {
        return Ok(true);
    }
    if let Some(p) = poly::to_poly(b, z) {
        return Ok(match complex::poly_roots(&p, budget)? {
            Some(rs) => {
                out.extend(rs);
                true
            }
            None => false,
        });
    }
    match b {
        Term::Mul(v) => {
            for a in v {
                if !zeros(a, z, center, rad, budget, out)? {
                    return Ok(false);
                }
            }
            Ok(true)
        }
        Term::Pow(base, e) if e.as_rat().is_some_and(|q| num::sign(q) > 0) => zeros(base, z, center, rad, budget, out),
        Term::Fn(f @ (Func::Sin | Func::Cos), a) => {
            // α z + β の零点: z_k = ((k + s)π − β)/α（s は sin なら 0、cos なら 1/2）。α は実数
            let Some(c) = super::solve::poly_in(&a[0], z).filter(|c| c.len() == 2 && c.iter().all(Term::is_number)) else { return Ok(false) };
            let (beta, alpha) = (c[0].clone(), c[1].clone());
            if term::has_i(&alpha) {
                return Ok(false);
            }
            let shift = if *f == Func::Cos { Rat::from_parts(Int::ONE, num::Nat::from(2u8)) } else { Rat::ZERO };
            let fv = |t: &Term| ball::value(t, 64).map(|b| b.to_f64()).unwrap_or((f64::NAN, f64::NAN));
            let (al, be, ce, r) = (fv(&alpha).0, fv(&beta), fv(center), fv(rad).0);
            if !(al.is_finite() && al != 0.0 && r.is_finite()) {
                return Ok(false);
            }
            // α(c ± r) + β の実部の範囲の k
            let lo = ((al * ce.0 + be.0 - al.abs() * r) / std::f64::consts::PI).floor() as i64 - 1;
            let hi = ((al * ce.0 + be.0 + al.abs() * r) / std::f64::consts::PI).ceil() as i64 + 1;
            if hi - lo > 400 {
                return Ok(false);
            }
            for k in lo..=hi {
                let kk = Rat::from(Int::from(k)) - &shift;
                let zk = mul(vec![add(vec![mul(vec![Term::Num(kk), Term::Atom(Atom::Pi)]), neg(beta.clone())]), pow(alpha.clone(), Term::int(-1))]);
                out.push(zk);
            }
            Ok(true)
        }
        // Ae^{αz+β}+B（1/(e^z−1) の分母など。検算 q11）
        Term::Add(_) if super::laurent_value::exponential_zeros(b, z, center, rad, out) => Ok(true),
        _ => {
            // 係数が複素数の 2 次までの多項式
            match complex::solve_z(b, &Term::zero(), z, budget)? {
                Some(rs) if super::solve::poly_in(b, z).is_some() => {
                    out.extend(rs);
                    Ok(true)
                }
                // 係数がガウス有理数の多項式（展開して書いた (z−1−i)²(z+2) など。検算 q11）
                _ => {
                    let found = gfrac(b, z).filter(|(_, d)| d.deg() == 0).and_then(|(n, _)| super::gaussian_roots::roots(&n.list()));
                    // 展開しても多項式にならない整関数（1 − cos z・e^z − 1 − z）は、厳密な零点と、偏角の原理の個数が合うとき
                    let found = found.or_else(|| super::winding::complete(b, z, center, rad));
                    Ok(found.map(|rs| out.extend(rs)).is_some())
                }
            }
        }
    }
}

/// 有理型の f の、円の中か近くの特異点の候補（求められなければ None）
pub(crate) fn singular_points(f: &Term, z: &str, center: &Term, rad: &Term) -> Option<Vec<Term>> {
    if !meromorphic(f, z) {
        return None;
    }
    let mut out = pole_candidates(f, z, center, rad, &Budget::new(super::DEFAULT_WORK)).ok()??;
    // 分子で消える点は、特異点でない
    out.retain(|p| !matches!(series::leading(f, z, &Map::Finite(p.clone(), 1)), Ok((e, _)) if num::sign(&e) >= 0));
    Some(out)
}

/// 円 $\lvert z-c\rvert=r$ の上の、有理型の f の積分
pub(crate) fn around_circle(f: &Term, z: &str, center: &Term, rad: &Term) -> Result<Term, Stop> {
    around(f, z, center, rad)
}

// ---------------------------------------------------------------- 留数による実積分

/// 留数で求める定積分（IG2 の 1 つの方法）。型に合わなければ None
pub fn real_integral(f: &Term, x: &str, a: &Point, b: &Point) -> Result<Option<Term>, Stop> {
    let budget = Budget::new(super::DEFAULT_WORK);
    match (a, b) {
        (Point::MinusInf, Point::PlusInf) => match fourier(f, x, &budget)? {
            None if term::has_i(f) => line(f, x, &budget).map(|v| v.filter(Term::is_number)),
            v => Ok(v),
        },
        (Point::Finite(p), Point::PlusInf) if p.is_zero() && even(f, x) => Ok(fourier(f, x, &budget)?.map(|v| mul(vec![Term::rat(1, 2), v]))),
        (Point::Finite(p), Point::Finite(q)) if rational_trig(f, x) => {
            let len = add(vec![q.clone(), neg(p.clone())]);
            let two_pi = mul(vec![Term::int(2), Term::Atom(Atom::Pi)]);
            if add(vec![len.clone(), neg(two_pi)]).is_zero() {
                return trig_period(f, x, &budget);
            }
            // [0, π] で偶関数なら、1 周期の半分
            if p.is_zero() && *q == Term::Atom(Atom::Pi) && even(f, x) {
                return Ok(trig_period(f, x, &budget)?.map(|v| mul(vec![Term::rat(1, 2), v])));
            }
            Ok(None)
        }
        _ => Ok(None),
    }
}

/// 偶関数か（$f(-x)$ が正規化で同じ形になる）
fn even(f: &Term, x: &str) -> bool {
    super::diff::subst(f, x, &neg(Term::Sym(x.into()))) == *f
}

/// 振動の因子: (種類, 振動数 c)。cos(cx)・sin(cx)・e^{icx}（c は 0 でない実数）
#[derive(Clone, Copy, PartialEq)]
enum Osc {
    Cos,
    Sin,
    Exp,
}

fn frequency(arg: &Term, x: &str) -> Option<Term> {
    let c = super::solve::poly_in(arg, x)?;
    (c.len() == 2 && c[0].is_zero() && c[1].is_number()).then(|| c[1].clone())
}

/// $\int_{-\infty}^\infty f$（f は「有理関数 × 振動の因子 1 つ」の和）
fn fourier(f: &Term, x: &str, budget: &Budget) -> Result<Option<Term>, Stop> {
    let items: Vec<Term> = match f {
        Term::Add(v) => v.clone(),
        o => vec![o.clone()],
    };
    let mut total = Vec::new();
    let mut oscillating = false;
    for item in &items {
        let factors: Vec<Term> = match item {
            Term::Mul(v) => v.clone(),
            o => vec![o.clone()],
        };
        let mut osc: Option<(Osc, Term)> = None;
        let mut rest = Vec::new();
        for g in factors {
            let found = match &g {
                Term::Fn(Func::Cos, a) => frequency(&a[0], x).filter(|c| !term::has_i(c)).map(|c| (Osc::Cos, c)),
                Term::Fn(Func::Sin, a) => frequency(&a[0], x).filter(|c| !term::has_i(c)).map(|c| (Osc::Sin, c)),
                Term::Pow(base, e) if **base == Term::Atom(Atom::E) && has(e, x) => {
                    // e^{icx}: 係数 k = ic の c = −ik が実数
                    frequency(e, x).map(|k| mul(vec![Term::int(-1), i(), k])).filter(|c| !term::has_i(c)).map(|c| (Osc::Exp, c))
                }
                _ => None,
            };
            match found {
                Some(o) if osc.is_none() => osc = Some(o),
                Some(_) => return Ok(None),
                None => rest.push(g),
            }
        }
        let r = mul(rest);
        let Some((p, q)) = poly::to_rational(&r, x) else { return Ok(None) };
        let (kind, c) = match osc {
            Some((k, c)) => {
                oscillating = true;
                (Some(k), c)
            }
            None => (None, Term::zero()),
        };
        let cs = super::values::real_sign(&c).unwrap_or(0);
        // 収束の条件: 振動があれば次数の差 1 以上（ジョルダンの補題）、無ければ 2 以上
        let need = if kind.is_some() && cs != 0 { 1 } else { 2 };
        if q.deg() - p.deg() < need {
            return Ok(None);
        }
        let a = if cs < 0 { neg(c.clone()) } else { c.clone() };
        let Some(j) = upper_sum(&p, &q, item, x, &a, budget)? else { return Ok(None) };
        let part = match kind {
            None => j,
            Some(Osc::Cos) => call(Func::Re, vec![j]),
            Some(Osc::Sin) => mul(vec![Term::int(cs as i64), call(Func::Im, vec![j])]),
            Some(Osc::Exp) if cs > 0 => j,
            Some(Osc::Exp) => call(Func::Conj, vec![j]),
        };
        if [Func::Re, Func::Im, Func::Conj].iter().any(|g| has_fn(&part, *g)) {
            return Ok(None);
        }
        total.push(part);
    }
    // 有理関数だけの積分は、原始関数（IG1）の形に任せる
    if !oscillating {
        return Ok(None);
    }
    Ok(Some(add(total)))
}

/// 係数に $i$ のある有理関数を $\frac{A+iB}D$ に（A・B・D は有理数の係数の多項式）。なれなければ None
fn gaussian(t: &Term, x: &str) -> Option<(Poly, Poly, Poly)> {
    let one = || Poly::constant(Rat::ONE);
    let times = |(a, b, d): &(Poly, Poly, Poly), (p, q, e): &(Poly, Poly, Poly)| {
        let minus = Poly::constant(-Rat::ONE);
        (a.mul(p).add(&b.mul(q).mul(&minus)), a.mul(q).add(&b.mul(p)), d.mul(e))
    };
    Some(match t {
        Term::Atom(Atom::I) => (Poly::zero(), one(), one()),
        Term::Add(v) => {
            let mut sum = (Poly::zero(), Poly::zero(), one());
            for t in v {
                let (a, b, d) = gaussian(t, x)?;
                sum = (sum.0.mul(&d).add(&a.mul(&sum.2)), sum.1.mul(&d).add(&b.mul(&sum.2)), sum.2.mul(&d));
            }
            sum
        }
        Term::Mul(v) => {
            let mut all = (one(), Poly::zero(), one());
            for t in v {
                all = times(&all, &gaussian(t, x)?);
            }
            all
        }
        Term::Pow(b, e) => {
            let k = e.as_rat().and_then(num::as_int).and_then(|k| i64::try_from(&k).ok()).filter(|k| k.abs() <= 24)?;
            let (a, b, d) = gaussian(b, x)?;
            let base = if k >= 0 {
                (a, b, d)
            } else {
                // 1/((A+iB)/D) = D(A−iB)/(A²+B²)
                let size = a.mul(&a).add(&b.mul(&b));
                if size.is_zero() {
                    return None;
                }
                (d.mul(&a), d.mul(&b).mul(&Poly::constant(-Rat::ONE)), size)
            };
            (0..k.unsigned_abs()).fold((one(), Poly::zero(), one()), |all, _| times(&all, &base))
        }
        t => {
            let (p, q) = poly::to_rational(t, x)?;
            (p, Poly::zero(), q)
        }
    })
}

/// $\int_{-\infty}^\infty f$（f は「係数に $i$ のある有理関数 × $e^{icx+d}$」の和。$c$ は実数）。
/// ラプラス逆変換の縦の直線 $\int_{a-i\infty}^{a+i\infty}F(s)e^{ts}ds$ もこの形。$c\ge0$ なら上、$c<0$ なら下の半平面の留数。
/// $c$ に実数の文字があれば、2 つを $\operatorname{sgn}c$ で切り替えた式
pub(crate) fn line(f: &Term, x: &str, budget: &Budget) -> Result<Option<Term>, Stop> {
    let f = super::commands::expand(&super::fourier::opened(f, &|t| has(t, x)));
    let items: Vec<Term> = match &f {
        Term::Add(v) => v.clone(),
        o => vec![o.clone()],
    };
    let mut total = Vec::new();
    for item in &items {
        let factors: Vec<Term> = match item {
            Term::Mul(v) => v.clone(),
            o => vec![o.clone()],
        };
        let (mut speed, mut rest) = (Vec::new(), Vec::new());
        for g in factors {
            match &g {
                Term::Pow(base, e) if **base == Term::Atom(Atom::E) && has(e, x) => {
                    let Some(k) = super::solve::poly_in(e, x).filter(|k| k.len() == 2) else { return Ok(None) };
                    speed.push(mul(vec![Term::int(-1), i(), k[1].clone()]));
                }
                // 数の因子（√2・π・e²）は、極にも次数にも関わらない
                g if !has(g, x) && g.is_number() => {}
                _ => rest.push(g),
            }
        }
        let c = add(speed);
        if term::has_i(&c) {
            return Ok(None);
        }
        let lettered = !c.is_number();
        let side = if c.is_zero() { 0 } else if lettered { 1 } else { super::values::real_sign(&c).unwrap_or(0) };
        if side == 0 && !c.is_zero() {
            return Ok(None);
        }
        let Some((a, b, d)) = gaussian(&mul(rest), x) else { return Ok(None) };
        if d.deg() - a.deg().max(b.deg()) < if side == 0 { 2 } else { 1 } {
            return Ok(None);
        }
        let Some(poles) = complex::poly_roots(&d, budget)? else { return Ok(None) };
        let up = if side < 0 { -1 } else { 1 };
        for pole in poles {
            let Some((_, im)) = term::re_im(&pole) else { return Ok(None) };
            let height = if im.is_zero() { 0 } else { super::values::real_sign(&im).unwrap_or(0) };
            if height == 0 {
                // 実軸の上: 正則（分母を実数にしたときの見かけの極）なら数えない
                let lead = series::leading(item, x, &Map::Finite(pole.clone(), 1));
                if !matches!(&lead, Ok((e, _)) if num::sign(e) >= 0) {
                    return Ok(None);
                }
            } else if height == up || lettered {
                let Some(r) = residue(item, x, &pole, budget)? else { return Ok(None) };
                // 文字の向きなら、(1 ± sgn c)/2 倍
                let weight = if lettered { mul(vec![Term::rat(1, 2), add(vec![Term::int(1), mul(vec![Term::int(i64::from(height)), call(Func::Sign, vec![c.clone()])])])]) } else { Term::int(1) };
                total.push(mul(vec![Term::int(i64::from(height)), two_pi_i(), weight, r]));
            }
        }
    }
    // e^{2i} の残る和は cos 2 + i sin 2 で（$\frac{e^{2i}-e^{-2i}}{2i}$ は $\sin2$）
    Ok(Some(super::commands::expand(&unturned(&super::commands::expand(&add(total))))))
}

/// 数 $e^{a+ib}$ を $e^a(\cos b+i\sin b)$ に
fn unturned(t: &Term) -> Term {
    match t {
        Term::Pow(b, e) if **b == Term::Atom(Atom::E) => match term::re_im(e) {
            Some((p, q)) if !q.is_zero() => {
                let wave = add(vec![call(Func::Cos, vec![q.clone()]), mul(vec![i(), call(Func::Sin, vec![q])])]);
                mul(vec![pow(Term::Atom(Atom::E), p), wave])
            }
            _ => t.clone(),
        },
        Term::Add(v) => add(v.iter().map(unturned).collect()),
        Term::Mul(v) => mul(v.iter().map(unturned).collect()),
        t => t.clone(),
    }
}

pub(super) fn has_fn(t: &Term, f: Func) -> bool {
    match t {
        Term::Fn(g, v) => *g == f || v.iter().any(|a| has_fn(a, f)),
        Term::Add(v) | Term::Mul(v) => v.iter().any(|a| has_fn(a, f)),
        Term::Pow(a, b) => has_fn(a, f) || has_fn(b, f),
        _ => false,
    }
}

/// $J = 2\pi i\sum_{\operatorname{Im} p > 0}\operatorname{Res}_p\frac{P}{Q}e^{iaz} + \pi i\sum_{\operatorname{Im} p = 0}\operatorname{Res}_p\frac{P}{Q}e^{iaz}$（a ≥ 0）。
/// 実軸の上の極は 1 位で、元の項 `item` がそこで正則なときだけ（主値と元の積分が同じ）
fn upper_sum(p: &Poly, q: &Poly, item: &Term, x: &str, a: &Term, budget: &Budget) -> Result<Option<Term>, Stop> {
    let Some(poles) = complex::poly_roots(q, budget)? else { return Ok(None) };
    let xs = Term::Sym(x.into());
    let g = mul(vec![poly::from_poly(p, x), pow(poly::from_poly(q, x), Term::int(-1)), pow(Term::Atom(Atom::E), mul(vec![i(), a.clone(), xs]))]);
    let mut sum = Vec::new();
    for pole in poles {
        let Some((_, im)) = term::re_im(&pole) else { return Ok(None) };
        let side = if im.is_zero() { 0 } else { super::values::real_sign(&im).unwrap_or(0) };
        if side < 0 {
            continue;
        }
        if side == 0 {
            if a.is_zero() {
                return Ok(None);
            }
            // 元の項がそこで正則か（sin x / x の 0）。1 位の極か
            let lead = series::leading(item, x, &Map::Finite(pole.clone(), 1));
            if !matches!(&lead, Ok((e, _)) if num::sign(e) >= 0) {
                return Ok(None);
            }
            let lg = series::leading(&g, x, &Map::Finite(pole.clone(), 1));
            if !matches!(&lg, Ok((e, _)) if *e >= Rat::from(Int::from(-1))) {
                return Ok(None);
            }
        }
        let Some(r) = residue(&g, x, &pole, budget)? else { return Ok(None) };
        let w = if side == 0 { mul(vec![Term::Atom(Atom::Pi), i()]) } else { two_pi_i() };
        sum.push(mul(vec![w, r]));
    }
    Ok(Some(add(sum)))
}

/// 中身が $\cos kx$・$\sin kx$（k は整数）の有理式で、x を含む分母がある
fn rational_trig(f: &Term, x: &str) -> bool {
    fn denominator(t: &Term, x: &str) -> bool {
        match t {
            Term::Pow(b, e) => (has(b, x) && e.as_rat().is_some_and(|q| num::sign(q) < 0)) || denominator(b, x),
            Term::Fn(Func::Tan | Func::Sec | Func::Csc | Func::Cot, a) => has(&a[0], x),
            Term::Add(v) | Term::Mul(v) => v.iter().any(|a| denominator(a, x)),
            _ => false,
        }
    }
    has(f, x) && denominator(f, x) && to_z(f, x, "#z").is_some()
}

/// $\cos kx = \frac{z^k + z^{-k}}{2}$・$\sin kx = \frac{z^k - z^{-k}}{2i}$ に置き換えた式（x がほかの形で出れば None）
fn to_z(t: &Term, x: &str, z: &str) -> Option<Term> {
    if !has(t, x) {
        return Some(t.clone());
    }
    let zk = |k: &Int, sgn: i64| pow(Term::Sym(z.into()), Term::Num(Rat::from(k.clone() * Int::from(sgn))));
    let cs = |a: &Term| -> Option<(Term, Term)> {
        let c = super::solve::poly_in(a, x)?;
        if c.len() != 2 || !c[0].is_zero() {
            return None;
        }
        let k = num::as_int(c[1].as_rat()?)?;
        let (p, m) = (zk(&k, 1), zk(&k, -1));
        let cos = mul(vec![Term::rat(1, 2), add(vec![p.clone(), m.clone()])]);
        let sin = mul(vec![Term::rat(1, 2), neg(i()), add(vec![p, neg(m)])]);
        Some((cos, sin))
    };
    Some(match t {
        Term::Add(v) => add(v.iter().map(|a| to_z(a, x, z)).collect::<Option<_>>()?),
        Term::Mul(v) => mul(v.iter().map(|a| to_z(a, x, z)).collect::<Option<_>>()?),
        Term::Pow(b, e) if !has(e, x) && e.as_rat().and_then(num::as_int).is_some() => pow(to_z(b, x, z)?, (**e).clone()),
        Term::Fn(f, a) if a.len() == 1 => {
            let (c, s) = cs(&a[0])?;
            let inv = |t: Term| pow(t, Term::int(-1));
            match f {
                Func::Cos => c,
                Func::Sin => s,
                Func::Tan => mul(vec![s, inv(c)]),
                Func::Sec => inv(c),
                Func::Csc => inv(s),
                Func::Cot => mul(vec![c, inv(s)]),
                _ => return None,
            }
        }
        _ => return None,
    })
}

/// $\int_0^{2\pi} R(\cos\theta, \sin\theta)\,d\theta = 2\pi i\sum_{\lvert p\rvert < 1}\operatorname{Res}_p\frac{R}{iz}$
fn trig_period(f: &Term, x: &str, budget: &Budget) -> Result<Option<Term>, Stop> {
    let z = "#z";
    let Some(g0) = to_z(f, x, z) else { return Ok(None) };
    let g = mul(vec![g0, pow(mul(vec![i(), Term::Sym(z.into())]), Term::int(-1))]);
    // 分母 D(z) = A + iB（A, B は有理数の多項式）の根は、D·D̄ = A² + B² の根の中にある（ほかの根では留数が 0）
    let Some((_, den)) = gfrac(&g, z) else { return Ok(None) };
    let norm = den.0.mul(&den.0).add(&den.1.mul(&den.1));
    let Some(cands) = complex::poly_roots(&norm, budget)? else { return Ok(None) };
    let mut sum = Vec::new();
    for p in cands {
        let m2 = add(vec![mul(vec![call(Func::Re, vec![p.clone()]), call(Func::Re, vec![p.clone()])]), mul(vec![call(Func::Im, vec![p.clone()]), call(Func::Im, vec![p.clone()])]), Term::int(-1)]);
        if has_fn(&m2, Func::Re) || has_fn(&m2, Func::Im) {
            return Ok(None);
        }
        match inside(&m2) {
            Some(true) => match residue(&g, z, &p, budget)? {
                Some(r) => sum.push(r),
                None => return Ok(None),
            },
            Some(false) => {}
            None => {
                // 単位円の上: 中身がそこで発散するなら（実軸の上の特異点）扱わない
                let s = series::leading(&g, z, &Map::Finite(p.clone(), 1));
                if !matches!(&s, Ok((e, _)) if num::sign(e) >= 0) {
                    return Ok(None);
                }
            }
        }
    }
    let j = mul(vec![two_pi_i(), add(sum)]);
    // 実数の中身の積分は実数: 虚部は 0 のはず（0 と示せなければ使わない）
    let (re, im) = (call(Func::Re, vec![j.clone()]), call(Func::Im, vec![j]));
    if has_fn(&re, Func::Re) || has_fn(&im, Func::Im) {
        return Ok(None);
    }
    if !im.is_zero() && ball::is_zero(&im, &mut Vec::new()) != Some(true) {
        return Ok(None);
    }
    Ok(Some(re))
}

/// ガウスの有理数の係数の多項式 A + iB
#[derive(Clone, Debug)]
struct G(Poly, Poly);

impl G {
    fn constant(re: Rat, im: Rat) -> G {
        G(Poly::constant(re), Poly::constant(im))
    }
    fn add(&self, o: &G) -> G {
        G(self.0.add(&o.0), self.1.add(&o.1))
    }
    fn mul(&self, o: &G) -> G {
        G(self.0.mul(&o.0).sub(&self.1.mul(&o.1)), self.0.mul(&o.1).add(&self.1.mul(&o.0)))
    }
    fn deg(&self) -> i64 {
        self.0.deg().max(self.1.deg())
    }
    /// 低い次数からの係数（実部と虚部の組）
    fn list(&self) -> super::gaussian_roots::Coeffs {
        let at = |p: &Poly, k: usize| p.0.get(k).cloned().unwrap_or(Rat::ZERO);
        super::gaussian_roots::trimmed((0..self.0 .0.len().max(self.1 .0.len())).map(|k| (at(&self.0, k), at(&self.1, k))).collect())
    }
}

/// ガウスの有理数の係数の有理式（文字 x は実数）の、実部と虚部
pub(super) fn rational_parts(t: &Term, x: &str) -> Option<(Term, Term)> {
    let (n, d) = gfrac(t, x)?;
    let top = n.mul(&G(d.0.clone(), Poly::zero().sub(&d.1)));
    let below = pow(poly::from_poly(&d.0.mul(&d.0).add(&d.1.mul(&d.1)), x), Term::int(-1));
    let part = |p: &Poly| mul(vec![poly::from_poly(p, x), below.clone()]);
    Some((part(&top.0), part(&top.1)))
}

/// 式を (分子, 分母) のガウスの有理数の係数の多項式に（係数に i 以外の無理数があれば None）
fn gfrac(t: &Term, z: &str) -> Option<(G, G)> {
    let one = || G::constant(Rat::ONE, Rat::ZERO);
    let r = match t {
        Term::Num(q) => (G::constant(q.clone(), Rat::ZERO), one()),
        Term::Atom(Atom::I) => (G::constant(Rat::ZERO, Rat::ONE), one()),
        Term::Sym(s) if s == z => (G(Poly::x(), Poly::zero()), one()),
        Term::Add(v) => {
            let mut acc = (G::constant(Rat::ZERO, Rat::ZERO), one());
            for a in v {
                let (n, d) = gfrac(a, z)?;
                acc = (acc.0.mul(&d).add(&n.mul(&acc.1)), acc.1.mul(&d));
            }
            acc
        }
        Term::Mul(v) => {
            let mut acc = (one(), one());
            for a in v {
                let (n, d) = gfrac(a, z)?;
                acc = (acc.0.mul(&n), acc.1.mul(&d));
            }
            acc
        }
        Term::Pow(b, e) => {
            let k = i64::try_from(&num::as_int(e.as_rat()?)?).ok()?;
            if k.abs() > 32 {
                return None;
            }
            let (n, d) = gfrac(b, z)?;
            let (mut pn, mut pd) = (one(), one());
            for _ in 0..k.abs() {
                pn = pn.mul(&n);
                pd = pd.mul(&d);
            }
            if k < 0 {
                (pd, pn)
            } else {
                (pn, pd)
            }
        }
        _ => return None,
    };
    (r.0.deg() <= 64 && r.1.deg() <= 64).then_some(r)
}
