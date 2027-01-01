//! 方程式の厳密な解（計画 `docs/plan-exact-areas.md` の SC1）。
//!
//! 1 変数の方程式 $f(x) = g(x)$ の実数の解を、$h = f - g = 0$ にして求める:
//! 1. 積は因子ごとに解く（分母の因子の 0 は除く）
//! 2. 有理関数は分子の多項式を因数分解し、1 次・2 次は公式、既約な 3 次は三角関数の形（実根が 3 つ）かカルダノの形、
//!    既約な 4 次は複 2 次式か、分解方程式（3 次）に正の有理数の根があるときのフェラーリの方法。5 次以上の既約因数は見つからない
//! 3. それ以外は、$x$ を含む「核」（根号・$a^{e(x)}$・$\ln$・三角関数）が 1 種類だけになるように置き換え（$4^x = (2^x)^2$、
//!    $\cos^2 = 1 - \sin^2$、$\ln a + \ln b = \ln ab$）、核 $= u$ の有理方程式を解いてから核を逆に解く。
//!    三角関数は一般解（中身が $x$ の 1 次式のときだけ）
//! 4. 候補はどれも、元の式に入れて 0 になることを確かめる（2 乗したときの余分な解・定義域の外を捨てる）
//!
//! 解は実数だけ（複素数の解は出さない。0 章）

use super::num::{self, Int, Nat, Rat};
use super::poly::{self, Poly};
use super::term::{self, add, call, mul, neg, pow, Atom, Term};
use super::{algebraic, ball, values, Budget, Stop};
use crate::functions::Func;

/// 1 変数の方程式の解
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Solutions {
    /// 有限個の解（小さい順）
    pub points: Vec<Term>,
    /// 一般解の族: $x = b + p n$（$n$ は整数で、範囲に入るもの。$0 \le b < p$）
    pub families: Vec<(Term, Term, NRange)>,
    /// どの $x$ でも成り立つ（恒等式）。[`solve_zero`] の答えでは「場合分けした先のどれかが恒等式」で、範囲は [`solve_on`] が決める
    pub all: bool,
    /// 成り立つ区間（小さい順。どの x でも成り立つなら空で `all`）。$\lvert x\rvert = x$ の $x \ge 0$ など（[`super::spans`]）
    pub spans: Vec<super::spans::Span>,
}

/// 一般解の族の $n$ の範囲（整数）: lo ≤ n ≤ hi（None は限りなし）で、except を除く。
/// 元の式の定義域（√x の x ≥ 0・分母 ≠ 0）で決まる（#340）
#[derive(Debug, Clone, Default, PartialEq)]
pub struct NRange {
    pub lo: Option<i64>,
    pub hi: Option<i64>,
    pub except: Vec<i64>,
}

impl NRange {
    /// すべての整数
    pub fn is_all(&self) -> bool {
        self.lo.is_none() && self.hi.is_none() && self.except.is_empty()
    }
    pub fn contains(&self, n: i64) -> bool {
        self.lo.map_or(true, |l| n >= l) && self.hi.map_or(true, |h| n <= h) && !self.except.contains(&n)
    }
    /// x の値 v が、族 b + p n（n はこの範囲）に入るか（f64。tol は x のずれの許し）
    fn holds(&self, b: f64, p: f64, v: f64, tol: f64) -> bool {
        let t = (v - b) / p;
        (t - t.round()).abs() * p.abs() <= tol && self.contains(t.round() as i64)
    }
}

impl Solutions {
    fn none() -> Solutions {
        Solutions::default()
    }
    fn points(v: Vec<Term>) -> Solutions {
        Solutions { points: v, ..Solutions::default() }
    }
    pub fn is_empty(&self) -> bool {
        self.points.is_empty() && self.families.is_empty() && self.spans.is_empty() && !self.all
    }
    fn merge(&mut self, o: Solutions) {
        self.points.extend(o.points);
        self.families.extend(o.families);
        self.all |= o.all;
    }
}

fn nf(s: &str) -> Stop {
    Stop::NotFound(s.into())
}

/// 文字 x を含むか
pub fn contains(t: &Term, x: &str) -> bool {
    match t {
        Term::Sym(s) => s == x,
        Term::Num(_) | Term::Atom(_) => false,
        Term::Add(v) | Term::Mul(v) | Term::Fn(_, v) | Term::Tuple(v) | Term::List(v) | Term::Matrix(_, _, v) => v.iter().any(|a| contains(a, x)),
        Term::Pow(b, e) => contains(b, x) || contains(e, x),
    }
}

/// 部分式 `pat` を `with` に置き換えて作り直す
fn replace(t: &Term, pat: &Term, with: &Term) -> Term {
    if t == pat {
        return with.clone();
    }
    match t {
        Term::Add(v) => add(v.iter().map(|a| replace(a, pat, with)).collect()),
        Term::Mul(v) => mul(v.iter().map(|a| replace(a, pat, with)).collect()),
        Term::Pow(b, e) => pow(replace(b, pat, with), replace(e, pat, with)),
        Term::Fn(f, v) => call(*f, v.iter().map(|a| replace(a, pat, with)).collect()),
        _ => t.clone(),
    }
}

fn half() -> Rat {
    Rat::from_parts(Int::ONE, Nat::from(2u8))
}

/// 平方根（入れ子の根号は外す）。`denest_sqrt` は中身を受け取って √ を返すので、`pow` が外した後の値に重ねて使わない
/// （前は √(7 − 4√3) = 2 − √3 にもう一度 √ を掛けて √(2 − √3) にしていた。文書 8 の CF0 で見つけた）
fn sqrt(t: Term) -> Term {
    algebraic::denest_sqrt(&t).unwrap_or_else(|| pow(t, Term::rat(1, 2)))
}

/// 実数の値（f64。並べる・比べるため）
pub(crate) fn approx(t: &Term) -> Option<f64> {
    let b = ball::value(t, 64).ok()?;
    let (re, im) = b.to_f64();
    (im.abs() <= 1e-12 * (1.0 + re.abs())).then_some(re)
}

/// 符号（決まらなければ None）
fn sign(t: &Term) -> Option<i32> {
    if t.is_zero() {
        return Some(0);
    }
    values::real_sign(t)
}

/// 実数の 3 乗根（負の数は −∛|w|）
fn real_cbrt(w: Term) -> Option<Term> {
    Some(match sign(&w)? {
        0 => Term::zero(),
        s if s > 0 => pow(w, Term::rat(1, 3)),
        _ => neg(pow(neg(w), Term::rat(1, 3))),
    })
}

// ---------------------------------------------------------------- 多項式の実根

/// 2 次式 $a x^2 + b x + c$（係数は数の式）の実根
fn quadratic_roots(a: &Term, b: &Term, c: &Term) -> Option<Vec<Term>> {
    let d = add(vec![mul(vec![b.clone(), b.clone()]), mul(vec![Term::int(-4), a.clone(), c.clone()])]);
    let two_a = mul(vec![Term::int(2), a.clone()]);
    Some(match sign(&d)? {
        s if s < 0 => Vec::new(),
        0 => vec![term::div(neg(b.clone()), two_a)],
        _ => {
            let r = sqrt(d);
            vec![term::div(add(vec![neg(b.clone()), neg(r.clone())]), two_a.clone()), term::div(add(vec![neg(b.clone()), r]), two_a)]
        }
    })
}

/// cos(aπ) を、a を [0, 1/2] に寄せて（cos(−θ) = cos θ、cos(π − θ) = −cos θ）
fn cos_folded(ang: Term) -> Term {
    let Some(a) = values::as_pi_multiple(&ang) else { return call(Func::Cos, vec![ang]) };
    let two = Rat::from(Int::from(2));
    let mut a = a.clone() - Rat::from((a.clone() / &two).floor()) * &two;
    if a > Rat::ONE {
        a = two - a;
    }
    let (a, s) = if a > half() { (Rat::ONE - a, -1) } else { (a, 1) };
    let c = call(Func::Cos, vec![mul(vec![Term::Num(a), Term::Atom(Atom::Pi)])]);
    if s < 0 { neg(c) } else { c }
}

/// 既約な 3 次式（モニック。係数は低い次数から $c, b, a$）の実根
fn cubic_roots(c: &[Rat]) -> Option<Vec<Term>> {
    let (c0, c1, c2) = (&c[0], &c[1], &c[2]);
    let three = Rat::from(Int::from(3));
    // x = t − a/3: t³ + p t + q
    let shift = c2.clone() / &three;
    let p = c1.clone() - c2.clone() * c2 / &three;
    let q = Rat::from(Int::from(2)) * c2 * c2 * c2 / Rat::from(Int::from(27)) - c2.clone() * c1 / &three + c0;
    let disc = -(Rat::from(Int::from(4)) * &p * &p * &p + Rat::from(Int::from(27)) * &q * &q);
    let shift_t = Term::Num(-shift);
    let ts: Vec<Term> = if num::sign(&disc) > 0 {
        // 実根が 3 つ: t_k = 2√(−p/3) cos(θ/3 − 2πk/3)、cos θ = (3q / 2p) √(−3/p)
        let m = mul(vec![Term::int(2), sqrt(Term::Num(-p.clone() / &three))]);
        let w = mul(vec![Term::Num(three.clone() * &q / (Rat::from(Int::from(2)) * &p)), sqrt(Term::Num(-three.clone() / &p))]);
        let theta = mul(vec![Term::rat(1, 3), call(Func::Acos, vec![w])]);
        (0..3)
            .map(|k| {
                let ang = add(vec![theta.clone(), mul(vec![Term::rat(-2 * k, 3), Term::Atom(Atom::Pi)])]);
                mul(vec![m.clone(), cos_folded(ang)])
            })
            .collect()
    } else {
        // 実根が 1 つ: カルダノ。D = q²/4 + p³/27 > 0
        let d = q.clone() * &q / Rat::from(Int::from(4)) + p.clone() * &p * &p / Rat::from(Int::from(27));
        let s = sqrt(Term::Num(d));
        let hq = Term::Num(-q.clone() * half());
        let u = real_cbrt(add(vec![hq.clone(), s.clone()]))?;
        let v = real_cbrt(add(vec![hq, neg(s)]))?;
        vec![add(vec![u, v])]
    };
    Some(ts.into_iter().map(|t| add(vec![t, shift_t.clone()])).collect())
}

/// 既約な 4 次式（モニック。係数は低い次数から）の実根。複 2 次式か、分解方程式に正の有理数の根があるときだけ
fn quartic_roots(c: &[Rat], budget: &Budget) -> Result<Vec<Term>, Stop> {
    let a = &c[3];
    let four = Rat::from(Int::from(4));
    // x = y − a/4: y⁴ + p y² + q y + r
    let s = a.clone() / &four;
    let sh = Poly::new(vec![-s.clone(), Rat::ONE]);
    // c は最高次の 1 を含む（長さ 5。#342）
    let f = Poly::new(c.to_vec());
    let mut g = Poly::zero();
    for ck in f.0.iter().rev() {
        g = g.mul(&sh).add(&Poly::constant(ck.clone()));
    }
    let get = |k: usize| g.0.get(k).cloned().unwrap_or(Rat::ZERO);
    let (r, q, p) = (get(0), get(1), get(2));
    let shift = Term::Num(-s);
    let mut ys: Vec<Term> = Vec::new();
    if q.is_zero() {
        // 複 2 次式: z² + p z + r、y = ±√z
        for z in quadratic_roots(&Term::one(), &Term::Num(p), &Term::Num(r)).ok_or_else(|| nf("符号が決まりません"))? {
            if sign(&z) == Some(1) {
                let w = sqrt(z);
                ys.push(neg(w.clone()));
                ys.push(w);
            }
        }
    } else {
        // 分解方程式 8m³ + 8p m² + (2p² − 8r) m − q² = 0 の正の有理数の根
        let res = Poly::new(vec![-q.clone() * &q, Rat::from(Int::from(2)) * &p * &p - Rat::from(Int::from(8)) * &r, Rat::from(Int::from(8)) * &p, Rat::from(Int::from(8))]);
        let roots = poly::rational_roots(&res, budget).map_err(|_| Stop::TimeUp)?;
        let m = roots.into_iter().find(|m| num::sign(m) > 0).ok_or_else(|| nf("4 次の因数を根号で表せません（分解方程式に有理数の根がありません）"))?;
        let sq = sqrt(Term::Num(Rat::from(Int::from(2)) * &m));
        let base = Term::Num(p * half() + &m);
        let qq = term::div(Term::Num(q), mul(vec![Term::int(2), sq.clone()]));
        // (y² − s y + base + q/(2s)) (y² + s y + base − q/(2s))
        for (b, cc) in [(neg(sq.clone()), add(vec![base.clone(), qq.clone()])), (sq.clone(), add(vec![base, neg(qq)]))] {
            ys.extend(quadratic_roots(&Term::one(), &b, &cc).ok_or_else(|| nf("符号が決まりません"))?);
        }
    }
    Ok(ys.into_iter().map(|y| add(vec![y, shift.clone()])).collect())
}

/// 有理数係数の多項式の相異なる実根（小さい順）
pub fn real_poly_roots(p: &Poly, budget: &Budget) -> Result<Vec<Term>, Stop> {
    if p.is_zero() {
        return Err(nf("0 の多項式"));
    }
    let fac = poly::factor(p, budget);
    if !fac.complete {
        return Err(Stop::TimeUp);
    }
    let mut out = Vec::new();
    for (f, _) in &fac.factors {
        let f = f.monic();
        let c = &f.0;
        // 3 次より上は、実根が無ければ公式を使わない（x⁴ + x + 1 など）
        if f.deg() >= 4 && super::roots::isolate(&f, budget).map_err(|_| Stop::TimeUp)?.is_empty() {
            continue;
        }
        match f.deg() {
            1 => out.push(Term::Num(-c[0].clone())),
            2 => out.extend(quadratic_roots(&Term::one(), &Term::Num(c[1].clone()), &Term::Num(c[0].clone())).ok_or_else(|| nf("符号が決まりません"))?),
            3 => out.extend(cubic_roots(c).ok_or_else(|| nf("符号が決まりません"))?),
            4 => out.extend(quartic_roots(c, budget)?),
            _ => return Err(nf("5 次以上の既約な因数の根は、まだ根号などで表しません")),
        }
    }
    sort_points(&mut out);
    Ok(out)
}

// ---------------------------------------------------------------- 複素数の根（固有値。文書 8 の LA1）

/// 2 次式 $y^2 + b y + c$（係数は実数の数の式）の 2 つの根。判別式が負なら共役な複素数の組（虚部が負の方が先）
fn quadratic_all(b: &Term, c: &Term) -> Option<[Term; 2]> {
    let d = add(vec![mul(vec![b.clone(), b.clone()]), mul(vec![Term::int(-4), c.clone()])]);
    let hb = mul(vec![Term::rat(-1, 2), b.clone()]);
    let r = match sign(&d)? {
        s if s < 0 => mul(vec![Term::Atom(Atom::I), sqrt(neg(d))]),
        _ => sqrt(d),
    };
    let hr = mul(vec![Term::rat(1, 2), r]);
    Some([add(vec![hb.clone(), neg(hr.clone())]), add(vec![hb, hr])])
}

/// 既約な 3 次式（モニック）の 3 つの根。実根が 1 つなら、カルダノの形の実根と共役な複素数の組
fn cubic_all(c: &[Rat]) -> Option<Vec<Term>> {
    let (c0, c1, c2) = (&c[0], &c[1], &c[2]);
    let three = Rat::from(Int::from(3));
    let p = c1.clone() - c2.clone() * c2 / &three;
    let q = Rat::from(Int::from(2)) * c2 * c2 * c2 / Rat::from(Int::from(27)) - c2.clone() * c1 / &three + c0;
    let disc = -(Rat::from(Int::from(4)) * &p * &p * &p + Rat::from(Int::from(27)) * &q * &q);
    if num::sign(&disc) > 0 {
        return cubic_roots(c);
    }
    // t³ + p t + q の実根 u + v と、ω u + ω² v = −(u + v)/2 ± (√3/2)(u − v) i
    let d = q.clone() * &q / Rat::from(Int::from(4)) + p.clone() * &p * &p / Rat::from(Int::from(27));
    let s = sqrt(Term::Num(d));
    let hq = Term::Num(-q.clone() * half());
    let u = real_cbrt(add(vec![hq.clone(), s.clone()]))?;
    let v = real_cbrt(add(vec![hq, neg(s)]))?;
    let shift = Term::Num(-c2.clone() / &three);
    let re = add(vec![mul(vec![Term::rat(-1, 2), add(vec![u.clone(), v.clone()])]), shift.clone()]);
    let im = mul(vec![Term::rat(1, 2), sqrt(Term::int(3)), add(vec![u.clone(), neg(v.clone())]), Term::Atom(Atom::I)]);
    let real = add(vec![u, v, shift]);
    let (lo, hi) = (add(vec![re.clone(), neg(im.clone())]), add(vec![re, im]));
    // 虚部が負の方を先に
    let lo_first = ball::value(&lo, 64).map(|b| b.to_f64().1 < 0.0).unwrap_or(true);
    Some(if lo_first { vec![real, lo, hi] } else { vec![real, hi, lo] })
}

/// 既約な 4 次式（モニック）の 4 つの根。複 2 次式で $z$ が実数のときと、分解方程式に正の有理数の根があるとき（フェラーリ）だけ
fn quartic_all(c: &[Rat], budget: &Budget) -> Result<Option<Vec<Term>>, Stop> {
    let four = Rat::from(Int::from(4));
    let s = c[3].clone() / &four;
    let sh = Poly::new(vec![-s.clone(), Rat::ONE]);
    // c は最高次の 1 を含む（長さ 5。#342）
    let f = Poly::new(c.to_vec());
    let mut g = Poly::zero();
    for ck in f.0.iter().rev() {
        g = g.mul(&sh).add(&Poly::constant(ck.clone()));
    }
    let get = |k: usize| g.0.get(k).cloned().unwrap_or(Rat::ZERO);
    let (r, q, p) = (get(0), get(1), get(2));
    let shift = Term::Num(-s);
    let mut ys: Vec<Term> = Vec::new();
    if q.is_zero() {
        // y⁴ + p y² + r: z = y² の 2 次式。z が実数のときだけ（z < 0 なら y = ±√(−z) i）
        let dz = p.clone() * &p - four.clone() * &r;
        if num::sign(&dz) < 0 {
            return Ok(None);
        }
        let Some(zs) = quadratic_all(&Term::Num(p), &Term::Num(r)) else { return Ok(None) };
        for z in zs {
            let w = match sign(&z) {
                Some(s) if s < 0 => mul(vec![Term::Atom(Atom::I), sqrt(neg(z))]),
                Some(_) => sqrt(z),
                None => return Ok(None),
            };
            ys.push(neg(w.clone()));
            ys.push(w);
        }
    } else {
        let res = Poly::new(vec![-q.clone() * &q, Rat::from(Int::from(2)) * &p * &p - Rat::from(Int::from(8)) * &r, Rat::from(Int::from(8)) * &p, Rat::from(Int::from(8))]);
        let roots = poly::rational_roots(&res, budget).map_err(|_| Stop::TimeUp)?;
        let Some(m) = roots.into_iter().find(|m| num::sign(m) > 0) else { return Ok(None) };
        let sq = sqrt(Term::Num(Rat::from(Int::from(2)) * &m));
        let base = Term::Num(p * half() + &m);
        let qq = term::div(Term::Num(q), mul(vec![Term::int(2), sq.clone()]));
        for (b, cc) in [(neg(sq.clone()), add(vec![base.clone(), qq.clone()])), (sq.clone(), add(vec![base, neg(qq)]))] {
            let Some(two) = quadratic_all(&b, &cc) else { return Ok(None) };
            ys.extend(two);
        }
    }
    Ok(Some(ys.into_iter().map(|y| add(vec![y, shift.clone()])).collect()))
}

/// 既約な多項式の複素数の根の全部（4 次まで。根号で表せなければ None）。並びは、実数（小さい順）→ 実数でないもの（実部、虚部の順）
pub fn irreducible_roots(f: &Poly, budget: &Budget) -> Result<Option<Vec<Term>>, Stop> {
    let f = f.monic();
    let c = &f.0;
    let mut out = match f.deg() {
        1 => vec![Term::Num(-c[0].clone())],
        2 => match quadratic_all(&Term::Num(c[1].clone()), &Term::Num(c[0].clone())) {
            Some(v) => v.to_vec(),
            None => return Ok(None),
        },
        3 => match cubic_all(c) {
            Some(v) => v,
            None => return Ok(None),
        },
        4 => match quartic_all(c, budget)? {
            Some(v) => v,
            None => return Ok(None),
        },
        _ => return Ok(None),
    };
    let key = |t: &Term| ball::value(t, 64).map(|b| b.to_f64()).unwrap_or((f64::NAN, f64::NAN));
    out.sort_by(|a, b| {
        let (ka, kb) = (key(a), key(b));
        let real = |k: (f64, f64)| k.1.abs() <= 1e-12 * (1.0 + k.0.abs());
        real(kb).cmp(&real(ka)).then(ka.0.total_cmp(&kb.0)).then(ka.1.total_cmp(&kb.1))
    });
    Ok(Some(out))
}

fn sort_points(v: &mut Vec<Term>) {
    v.sort_by(|a, b| approx(a).unwrap_or(f64::NAN).total_cmp(&approx(b).unwrap_or(f64::NAN)));
    v.dedup_by(|a, b| match (approx(a), approx(b)) {
        (Some(x), Some(y)) => (x - y).abs() <= 1e-12 * (1.0 + x.abs()),
        _ => a == b,
    });
}

// ---------------------------------------------------------------- 核の置き換え

/// x を含む、多項式でない部分（核）を集める
fn kernels(t: &Term, x: &str, out: &mut Vec<Term>) {
    if !contains(t, x) {
        return;
    }
    match t {
        Term::Add(v) | Term::Mul(v) => v.iter().for_each(|a| kernels(a, x, out)),
        Term::Pow(b, e) if !contains(e, x) && e.as_rat().is_some_and(|q| *q.denominator() == Nat::ONE) => kernels(b, x, out),
        Term::Sym(_) => {}
        _ => {
            if !out.contains(t) {
                out.push(t.clone());
            }
        }
    }
}

/// 中身が x の 1 次式 a x + b（a は 0 でない有理数）なら (a, b)
fn linear(t: &Term, x: &str) -> Option<(Rat, Term)> {
    let (a, b) = linear_term(t, x)?;
    Some((a.as_rat()?.clone(), b))
}

/// 中身が x の 1 次式 a x + b（a・b は x を含まない数の式。a は符号が決まって 0 でない）なら (a, b)。
/// 係数が数の式（π・√2 を含む）でもよいように、x に 0 と 1 を入れて調べる（#343）
fn linear_term(t: &Term, x: &str) -> Option<(Term, Term)> {
    let b = super::diff::subst(t, x, &Term::zero());
    let a1 = super::diff::subst(t, x, &Term::one());
    let a = add(vec![a1, neg(b.clone())]);
    if contains(&a, x) || contains(&b, x) || !matches!(sign(&a), Some(s) if s != 0) {
        return None;
    }
    // 本当に 1 次か: a x + b に戻る
    let back = add(vec![mul(vec![a.clone(), Term::Sym(x.into())]), b.clone()]);
    (add(vec![t.clone(), neg(back)]).is_zero()).then_some((a, b))
}

/// $a^{e}$（a は正の数か e）の (底, 指数)
fn exponential(t: &Term, x: &str) -> Option<(Term, Term)> {
    match t {
        Term::Pow(b, e) if contains(e, x) && !contains(b, x) && (b.as_rat().is_some_and(|q| num::sign(q) > 0) || **b == Term::Atom(Atom::E)) => Some(((**b).clone(), (**e).clone())),
        _ => None,
    }
}

/// 正の有理数 a を、いちばん小さい底 r の整数乗 r^m にする
fn smallest_base(a: &Rat) -> (Rat, i64) {
    for m in (2..=40).rev() {
        if let (Some(n), Some(d)) = (num::exact_root(a.numerator(), m), num::exact_root(&Int::from(a.denominator().clone()), m)) {
            return (Rat::from_parts_signed(n, d), m as i64);
        }
    }
    (a.clone(), 1)
}

const U: &str = "\u{1}u";

/// 方程式 h = 0 の実数の解（h は x の式）。深さ `depth` は置き換えの入れ子の数
pub fn solve_zero(h: &Term, x: &str, budget: &Budget, depth: u32) -> Result<Solutions, Stop> {
    if depth > 6 {
        return Err(nf("置き換えが深すぎます"));
    }
    budget.charge(h.size() as u64 + 1).map_err(|_| Stop::TimeUp)?;
    if h.is_zero() {
        return Ok(Solutions { all: true, ..Solutions::default() });
    }
    if !contains(h, x) {
        return Ok(Solutions::none());
    }
    // 有理関数: 分子の根で、分母の 0 でないもの
    if let Some((n, d)) = poly::to_rational(h, x) {
        let (n, d) = {
            let g = poly::gcd(&n, &d);
            (n.divrem(&g).0, d.divrem(&g).0)
        };
        if n.is_zero() {
            return Ok(Solutions { all: true, ..Solutions::default() });
        }
        let roots = real_poly_roots(&n, budget)?;
        return Ok(Solutions::points(roots.into_iter().filter(|r| d.deg() < 1 || !super::diff::subst(&poly::from_poly(&d, x), x, r).is_zero()).collect()));
    }
    // 積: 因子ごとに（分母の因子は除く所）
    if let Term::Mul(v) = h {
        let mut out = Solutions::none();
        let mut any = false;
        for f in v {
            if !contains(f, x) {
                continue;
            }
            if let Term::Pow(_, e) = f {
                if e.as_rat().is_some_and(|q| num::sign(q) < 0) {
                    continue;
                }
            }
            any = true;
            out.merge(solve_zero(f, x, budget, depth + 1)?);
        }
        if any {
            return Ok(out);
        }
    }
    let mut ks = Vec::new();
    kernels(h, x, &mut ks);
    if ks.is_empty() {
        // x の多項式で、係数に定数（ln 5 など）を含む: 1 次と 2 次だけ
        let Some(mut cs) = poly_in(h, x) else {
            // 分母に x があって係数に定数を含む（1/(1 + πx) = 2。微分方程式の初期値の 1/(1 + C₁e) = 2）: 分母を払う
            let cleared = clear_denominators(h, x).ok_or_else(|| nf("多項式にできません"))?;
            let mut out = solve_zero(&cleared, x, budget, depth + 1)?;
            // 分母が 0 になる所は解でない
            out.points.retain(|p| super::diff::subst_checked(h, x, p).is_ok_and(|t| !t.has_division_by_zero()));
            return Ok(out);
        };
        while cs.last().is_some_and(Term::is_zero) {
            cs.pop();
        }
        return Ok(Solutions::points(match cs.len() {
            0 => return Ok(Solutions { all: true, ..Solutions::default() }),
            1 => Vec::new(),
            2 => vec![term::div(neg(cs[0].clone()), cs[1].clone())],
            3 => quadratic_roots(&cs[2], &cs[1], &cs[0]).ok_or_else(|| nf("符号が決まりません"))?,
            _ => return Err(nf("係数に定数を含む 3 次以上の式は、まだ解けません")),
        }));
    }
    if ks.len() == 1 {
        match solve_kernel(h, &ks[0], x, budget, depth) {
            Err(Stop::NotFound(_)) if radical(&ks[0], x).is_some() || matches!(&ks[0], Term::Fn(Func::Abs, _)) => {}
            r => return r,
        }
    }
    // 絶対値を 1 つ孤立させる: A + B|g| = 0 → B g = −A か B g = A（余分な解は最後に元の式で捨てる）
    if let Some(k) = ks.iter().find(|k| matches!(k, Term::Fn(Func::Abs, a) if a.len() == 1)) {
        let Term::Fn(_, a) = k else { unreachable!() };
        let hu = replace(h, k, &Term::Sym(U.into()));
        if let Some(cs) = poly_in(&hu, U).filter(|c| c.len() == 2) {
            let bg = mul(vec![cs[1].clone(), a[0].clone()]);
            let mut out = solve_zero(&add(vec![bg.clone(), cs[0].clone()]), x, budget, depth + 1)?;
            out.merge(solve_zero(&add(vec![bg, neg(cs[0].clone())]), x, budget, depth + 1)?);
            return Ok(out);
        }
    }
    // 根号を 1 つ孤立させて n 乗する（√(x + 2) = x → x + 2 = x²。余分な解は最後に元の式で捨てる）
    if let Some(k) = ks.iter().find(|k| radical(k, x).is_some()) {
        if let Some(eq) = isolate_radical(h, k, x) {
            return solve_zero(&eq, x, budget, depth + 1);
        }
    }
    // 指数: 底をそろえ、u = r^{g x} にする（4^x − 3·2^x + 2 = 0 → u² − 3u + 2 = 0）
    if let Some(s) = solve_exponentials(h, &ks, x, budget, depth)? {
        return Ok(s);
    }
    // sin と cos: 片方が偶数乗だけなら、cos² = 1 − sin² で片方にする
    if let Some(s) = solve_trig_pair(h, &ks, x, budget, depth)? {
        return Ok(s);
    }
    // 三角関数の合成・倍角
    if let Some(s) = solve_trig_sum(h, &ks, x, budget, depth)? {
        return Ok(s);
    }
    // 対数の和: Σ c ln g = k → ∏ g^c = e^k（c は整数）
    if let Some(s) = solve_logs(h, &ks, x, budget, depth)? {
        return Ok(s);
    }
    Err(nf("この形の方程式は、まだ解けません"))
}

/// 和 h の項の分母のうち x を含むものを、全体に掛けて払った式。払うものが無ければ None
fn clear_denominators(h: &Term, x: &str) -> Option<Term> {
    let Term::Add(terms) = h else { return None };
    let mut dens: Vec<(Term, Rat)> = Vec::new();
    for t in terms {
        let factors = if let Term::Mul(v) = t { v.clone() } else { vec![t.clone()] };
        for f in factors {
            let Term::Pow(b, e) = &f else { continue };
            let Some(q) = e.as_rat().filter(|q| num::sign(q) < 0 && num::as_int(q).is_some()) else { continue };
            if contains(b, x) {
                let k = -q.clone();
                match dens.iter_mut().find(|d| d.0 == **b) {
                    Some(d) => d.1 = d.1.clone().max(k),
                    None => dens.push(((**b).clone(), k)),
                }
            }
        }
    }
    if dens.is_empty() {
        return None;
    }
    let by: Vec<Term> = dens.into_iter().map(|(b, k)| pow(b, Term::Num(k))).collect();
    Some(add(terms.iter().map(|t| mul(std::iter::once(t.clone()).chain(by.iter().cloned()).collect())).collect()))
}

/// 根号 g^{1/n}（g は x を含む）の (g, n)
fn radical(k: &Term, x: &str) -> Option<(Term, i64)> {
    let Term::Pow(g, e) = k else { return None };
    let q = e.as_rat()?;
    if !contains(g, x) || contains(e, x) || *q.numerator() != Int::ONE {
        return None;
    }
    let n = i64::try_from(&Int::from(q.denominator().clone())).ok()?;
    (n >= 2).then(|| ((**g).clone(), n))
}

/// h を根号 k = g^{1/n} の多項式 A + B k + … と見て（k^n = g で次数を下げる）、1 次なら (−A)^n − B^n g
fn isolate_radical(h: &Term, k: &Term, x: &str) -> Option<Term> {
    let (g, n) = radical(k, x)?;
    let hu = replace(h, k, &Term::Sym(U.into()));
    let cs = poly_in(&hu, U)?;
    let mut red = vec![Vec::new(); n as usize];
    for (j, c) in cs.into_iter().enumerate() {
        red[j % n as usize].push(mul(vec![c, pow(g.clone(), Term::int(j as i64 / n))]));
    }
    let red: Vec<Term> = red.into_iter().map(add).collect();
    if red[2..].iter().any(|c| !c.is_zero()) || red[1].is_zero() {
        return None;
    }
    let (a, b) = (&red[0], &red[1]);
    let eq = add(vec![pow(neg(a.clone()), Term::int(n)), neg(mul(vec![pow(b.clone(), Term::int(n)), g]))]);
    Some(eq)
}

/// 核が 1 つ: 核 = u の有理方程式を解き、核を逆に解く
fn solve_kernel(h: &Term, k: &Term, x: &str, budget: &Budget, depth: u32) -> Result<Solutions, Stop> {
    let hu = replace(h, k, &Term::Sym(U.into()));
    if contains(&hu, x) {
        return Err(nf("置き換えきれません"));
    }
    let us = match solve_zero(&hu, U, budget, depth + 1)? {
        s if s.all => return Err(nf("核の値によらず成り立ちます")),
        s if !s.families.is_empty() => return Err(nf("置き換えた式に一般解があります")),
        s => s.points,
    };
    let mut out = Solutions::none();
    for u in us {
        out.merge(invert(k, &u, x, budget, depth)?);
    }
    Ok(out)
}

/// 負の数・$\pm i$ の底 b の、1 周する肩の数と 1 ごとに進む向き（$-3$ は 2、$i$ は 4）。ほかの底は None
fn turning(b: &Term) -> Option<(i64, i64)> {
    if sign(b) == Some(-1) {
        return Some((2, 1));
    }
    let i = Term::Atom(Atom::I);
    if *b == i { Some((4, 1)) } else if *b == neg(i) { Some((4, -1)) } else { None }
}

/// u の大きさと、偏角（1 周を 4 とする）。実数か $\pm i$ だけ。0 なら None
fn quarter_turns(u: &Term) -> Result<Option<(Term, i64)>, Stop> {
    let i = Term::Atom(Atom::I);
    Ok(match sign(u) {
        Some(1) => Some((u.clone(), 0)),
        Some(-1) => Some((neg(u.clone()), 2)),
        Some(_) => None,
        None if *u == i => Some((Term::one(), 1)),
        None if *u == neg(i) => Some((Term::one(), 3)),
        None => return Err(nf("符号が決まりません")),
    })
}

/// 大きさ size が 1 か（どちらとも決まらなければ Err）
fn on_unit_circle(size: &Term) -> Result<bool, Stop> {
    if add(vec![size.clone(), Term::int(-1)]).is_zero() {
        return Ok(true);
    }
    if approx(size).is_some_and(|v| (v - 1.0).abs() > 1e-9) { Ok(false) } else { Err(nf("大きさが決まりません")) }
}

/// $e^{i(ax+c)}=u$ の実数の解 $ax+c=\arg u+2\pi n$（$i^n=1$ は $e^{i\pi n/2}=1$ と同じ）。大きさが 1 でない u には無い
fn around_circle(e: &Term, u: &Term, x: &str) -> Result<Solutions, Stop> {
    let turned = mul(vec![neg(Term::Atom(Atom::I)), e.clone()]);
    let (a, c) = linear_term(&turned, x).ok_or_else(|| nf("肩が x の 1 次式の i 倍でありません"))?;
    let Some((size, quarter)) = quarter_turns(u)? else { return Ok(Solutions::none()) };
    if !on_unit_circle(&size)? {
        return Ok(Solutions::none());
    }
    let pi = Term::Atom(Atom::Pi);
    let size = if sign(&a) == Some(-1) { neg(a.clone()) } else { a.clone() };
    let angle = mul(vec![Term::rat(quarter, 2), pi.clone()]);
    let family = (term::div(add(vec![angle, neg(c)]), a), term::div(mul(vec![Term::int(2), pi]), size), NRange::default());
    Ok(Solutions { families: vec![family], ..Solutions::default() })
}

/// $(-1)^{e(x)}=u$・$(-2)^{e(x)}=u$・$i^{e(x)}=u$ の実数の解。底の偏角が $\frac{2\pi}m$ なので、肩 t の値 $\lvert b\rvert^te^{2\pi it/m}$ は、
/// $\lvert b\rvert^t=\lvert u\rvert$ で、偏角が合うときだけ u になる（$(-1)^n=1$ は n が偶数、$(-2)^n=4$ は $n=2$）
fn turned_powers(b: &Term, e: &Term, u: &Term, x: &str, budget: &Budget, depth: u32) -> Result<Solutions, Stop> {
    let (around, way) = turning(b).ok_or_else(|| nf("底の偏角が決まりません"))?;
    let Some((size, quarter)) = quarter_turns(u)? else { return Ok(Solutions::none()) };
    let steps = 4 / around;
    if quarter % steps != 0 {
        return Ok(Solutions::none());
    }
    let first = (way * quarter / steps).rem_euclid(around);
    let radius = if around == 2 { neg(b.clone()) } else { Term::one() };
    if (add(vec![radius.clone(), Term::int(-1)])).is_zero() {
        if !on_unit_circle(&size)? {
            return Ok(Solutions::none());
        }
        // a x + c = first + around·n
        let (a, c) = linear_term(e, x).ok_or_else(|| nf("肩が x の 1 次式でありません"))?;
        let size = if sign(&a) == Some(-1) { neg(a.clone()) } else { a.clone() };
        let family = (term::div(add(vec![Term::int(first), neg(c)]), a), term::div(Term::int(around), size), NRange::default());
        return Ok(Solutions { families: vec![family], ..Solutions::default() });
    }
    // |b|^t = |u| の t はただ 1 つ。整数でなければ、値は実数でない
    let (r, s) = (approx(&radius).ok_or_else(|| nf("値が決まりません"))?, approx(&size).ok_or_else(|| nf("値が決まりません"))?);
    let t = s.ln() / r.ln();
    let k = t.round();
    if !(t.is_finite() && k.abs() < 4096.0) {
        return Err(nf("大きさが決まりません"));
    }
    if (t - k).abs() > 1e-9 * (1.0 + k.abs()) || (k as i64).rem_euclid(around) != first {
        return Ok(Solutions::none());
    }
    if !add(vec![pow(radius, Term::int(k as i64)), neg(size)]).is_zero() {
        return Err(nf("大きさが決まりません"));
    }
    solve_zero(&add(vec![e.clone(), Term::int(-(k as i64))]), x, budget, depth + 1)
}

/// 核 k = u（u は数の式）を x について解く
fn invert(k: &Term, u: &Term, x: &str, budget: &Budget, depth: u32) -> Result<Solutions, Stop> {
    match k {
        // 根号 g^{p/q}: g = u^{q/p}（偶数乗根なら u ≥ 0。候補は最後に元の式で確かめる）
        Term::Pow(g, e) if !contains(e, x) => {
            let q = e.as_rat().ok_or_else(|| nf("べきが数でありません"))?;
            if *q.denominator() != Nat::ONE && q.denominator() % Nat::from(2u8) == Nat::ZERO && sign(u) == Some(-1) {
                return Ok(Solutions::none());
            }
            let inv = Term::Num(Rat::ONE / q.clone());
            let target = pow(u.clone(), inv);
            solve_zero(&add(vec![(**g).clone(), neg(target)]), x, budget, depth + 1)
        }
        Term::Pow(b, e) if !contains(b, x) && turning(b).is_some() => turned_powers(b, e, u, x, budget, depth),
        Term::Pow(b, e) if **b == Term::Atom(Atom::E) && term::has_i(e) => around_circle(e, u, x),
        // a^{e(x)} = u → e(x) = ln u / ln a（u > 0）
        Term::Pow(b, e) if !contains(b, x) => {
            if sign(u) != Some(1) {
                return Ok(Solutions::none());
            }
            let l = if **b == Term::Atom(Atom::E) { call(Func::Ln, vec![u.clone()]) } else { term::div(call(Func::Ln, vec![u.clone()]), call(Func::Ln, vec![(**b).clone()])) };
            solve_zero(&add(vec![(**e).clone(), neg(l)]), x, budget, depth + 1)
        }
        // |g| = u → g = ±u（u ≥ 0）
        Term::Fn(Func::Abs, a) if a.len() == 1 => {
            let mut out = Solutions::none();
            match sign(u) {
                Some(-1) => {}
                Some(0) => out.merge(solve_zero(&a[0], x, budget, depth + 1)?),
                Some(_) => {
                    out.merge(solve_zero(&add(vec![a[0].clone(), neg(u.clone())]), x, budget, depth + 1)?);
                    out.merge(solve_zero(&add(vec![a[0].clone(), u.clone()]), x, budget, depth + 1)?);
                }
                None => return Err(nf("符号が決まりません")),
            }
            Ok(out)
        }
        Term::Fn(Func::Ln, a) if a.len() == 1 => solve_zero(&add(vec![a[0].clone(), neg(pow(Term::Atom(Atom::E), u.clone()))]), x, budget, depth + 1),
        Term::Fn(Func::Log10, a) if a.len() == 1 => solve_zero(&add(vec![a[0].clone(), neg(pow(Term::int(10), u.clone()))]), x, budget, depth + 1),
        Term::Fn(f @ (Func::Sin | Func::Cos | Func::Tan), a) if a.len() == 1 => {
            if *f != Func::Tan {
                let v = approx(u).ok_or_else(|| nf("値が決まりません"))?;
                if v.abs() > 1.0 + 1e-12 {
                    return Ok(Solutions::none());
                }
            }
            let (ca, cb) = linear_term(&a[0], x).ok_or_else(|| nf("三角関数の中身が x の 1 次式でありません"))?;
            let ca_abs = if sign(&ca) == Some(-1) { neg(ca.clone()) } else { ca.clone() };
            let pi = Term::Atom(Atom::Pi);
            // 中身 L の一般解: (角, 周期)
            let angles: Vec<(Term, Term)> = match f {
                Func::Sin => {
                    let t = call(Func::Asin, vec![u.clone()]);
                    vec![(t.clone(), mul(vec![Term::int(2), pi.clone()])), (add(vec![pi.clone(), neg(t)]), mul(vec![Term::int(2), pi.clone()]))]
                }
                Func::Cos => {
                    let t = call(Func::Acos, vec![u.clone()]);
                    vec![(t.clone(), mul(vec![Term::int(2), pi.clone()])), (neg(t), mul(vec![Term::int(2), pi.clone()]))]
                }
                _ => vec![(call(Func::Atan, vec![u.clone()]), pi.clone())],
            };
            let mut out = Solutions::none();
            for (ang, per) in angles {
                // a x + b = ang + per n → x = (ang − b)/a + (per/|a|) n
                let base = term::div(add(vec![ang, neg(cb.clone())]), ca.clone());
                let period = term::div(per, ca_abs.clone());
                out.families.push((base, period, NRange::default()));
            }
            Ok(out)
        }
        _ => Err(nf("この関数の方程式は、まだ解けません")),
    }
}

trait AbsRat {
    fn abs_rat(self) -> Rat;
}
impl AbsRat for Rat {
    fn abs_rat(self) -> Rat {
        if num::sign(&self) < 0 { -self } else { self }
    }
}

fn solve_exponentials(h: &Term, ks: &[Term], x: &str, budget: &Budget, depth: u32) -> Result<Option<Solutions>, Stop> {
    // どの核も a^{c x + d}（a は正の有理数か e）で、底が同じ r の整数乗
    let mut parts = Vec::new();
    for k in ks {
        let Some((b, e)) = exponential(k, x) else { return Ok(None) };
        let Some((c, d)) = linear(&e, x) else { return Ok(None) };
        let (r, m) = match b.as_rat() {
            Some(a) if *a == Rat::ONE => return Ok(None),
            Some(a) => {
                let (r, m) = smallest_base(a);
                (Term::Num(r), m)
            }
            None => (b.clone(), 1),
        };
        parts.push((k.clone(), r, Rat::from(Int::from(m)) * c, d, b));
    }
    let r0 = parts[0].1.clone();
    if parts.iter().any(|p| p.1 != r0) {
        return Ok(None);
    }
    // u = r^{g x}、g は指数の係数の最大公約数（有理数）
    let mut g = parts[0].2.clone().abs_rat();
    for p in &parts[1..] {
        g = rat_gcd(&g, &p.2.clone().abs_rat());
    }
    let mut hu = h.clone();
    for (k, _, c, d, b) in &parts {
        let n = c.clone() / &g;
        let Some(n) = num::as_int(&n) else { return Ok(None) };
        let n = i64::try_from(&n).map_err(|_| nf("指数が大きすぎます"))?;
        // a^{c x / m ... }: k = b^{d} · u^{n}
        let with = mul(vec![pow(b.clone(), d.clone()), pow(Term::Sym(U.into()), Term::int(n))]);
        hu = replace(&hu, k, &with);
    }
    if contains(&hu, x) {
        return Ok(None);
    }
    let us = solve_zero(&hu, U, budget, depth + 1)?;
    if us.all || !us.families.is_empty() {
        return Ok(None);
    }
    let mut out = Solutions::none();
    for u in us.points {
        if sign(&u) != Some(1) {
            continue;
        }
        // r^{g x} = u → x = ln u / (g ln r)
        let l = if r0 == Term::Atom(Atom::E) { call(Func::Ln, vec![u]) } else { term::div(call(Func::Ln, vec![u]), call(Func::Ln, vec![r0.clone()])) };
        out.points.push(term::div(l, Term::Num(g.clone())));
    }
    Ok(Some(out))
}

fn rat_gcd(a: &Rat, b: &Rat) -> Rat {
    // gcd(p/q, r/s) = gcd(ps, rq) / (qs)
    let (p, q) = (a.numerator().clone(), Int::from(a.denominator().clone()));
    let (r, s) = (b.numerator().clone(), Int::from(b.denominator().clone()));
    Rat::from_parts_signed(num::gcd(&(p * &s), &(r * &q)), q * s)
}

/// sin・cos の方程式のうち、合成と倍角で 1 つの三角関数にできるもの
/// - $A\sin L+B\cos L+C=0$ → $\sin(L+\varphi)=-\frac C{\sqrt{A^2+B^2}}$（$\tan\varphi=\frac BA$。$C=0$ なら $\tan L=-\frac BA$）
/// - $\sin2L$・$\cos2L$ と $\sin L$・$\cos L$ → 倍角の公式で $L$ にそろえ、共通の因子 $\sin L$・$\cos L$ をくくり出す
///
/// 解は [`verify`] が元の式に入れて確かめる
fn solve_trig_sum(h: &Term, ks: &[Term], x: &str, budget: &Budget, depth: u32) -> Result<Option<Solutions>, Stop> {
    let arg = |t: &Term| match t {
        Term::Fn(f @ (Func::Sin | Func::Cos), v) if v.len() == 1 => Some((*f, v[0].clone())),
        _ => None,
    };
    let Some(args) = ks.iter().map(arg).collect::<Option<Vec<_>>>() else { return Ok(None) };
    // いちばん小さい角 L と、その倍の角だけか
    let twice = |l: &Term| mul(vec![Term::int(2), l.clone()]);
    let Some(l) = args.iter().map(|a| &a.1).find(|l| args.iter().all(|a| a.1 == **l || a.1 == twice(l))).cloned() else { return Ok(None) };
    let (su, cu) = (Term::Sym("\u{1}s".into()), Term::Sym("\u{1}c".into()));
    let doubled = args.iter().any(|a| a.1 != l);
    let mut hp = h.clone();
    for (k, (f, a)) in ks.iter().zip(&args) {
        let with = match (f, *a == l) {
            (Func::Sin, true) => su.clone(),
            (_, true) => cu.clone(),
            (Func::Sin, false) => mul(vec![Term::int(2), su.clone(), cu.clone()]),
            // cos 2L は、もう片方が sin だけなら sin で
            _ if args.iter().any(|b| b.1 == l && b.0 == Func::Sin) => add(vec![Term::one(), mul(vec![Term::int(-2), pow(su.clone(), Term::int(2))])]),
            _ => add(vec![mul(vec![Term::int(2), pow(cu.clone(), Term::int(2))]), Term::int(-1)]),
        };
        hp = replace(&hp, k, &with);
    }
    let (s, c) = (Term::Fn(Func::Sin, vec![l.clone()]), Term::Fn(Func::Cos, vec![l.clone()]));
    let back = |t: &Term| replace(&replace(t, &su, &s), &cu, &c);
    let Some(pc) = poly_in(&hp, "\u{1}c") else { return Ok(None) };
    // 共通の因子
    for (name, kernel) in [("\u{1}c", &c), ("\u{1}s", &s)] {
        let Some(p) = poly_in(&hp, name) else { return Ok(None) };
        if p.len() > 1 && p[0].is_zero() {
            let var = Term::Sym(name.into());
            let rest = add(p.iter().enumerate().skip(1).map(|(k, t)| mul(vec![t.clone(), pow(var.clone(), Term::int(k as i64 - 1))])).collect());
            let mut out = solve_zero(kernel, x, budget, depth + 1)?;
            out.merge(solve_zero(&back(&rest), x, budget, depth + 1)?);
            return Ok(Some(out));
        }
    }
    if doubled {
        let same = back(&hp);
        return if same == *h { Ok(None) } else { solve_zero(&same, x, budget, depth + 1).map(Some) };
    }
    // A sin L + B cos L + C
    let [rest, b] = pc.as_slice() else { return Ok(None) };
    let Some(ps) = poly_in(rest, "\u{1}s") else { return Ok(None) };
    let [k, a] = ps.as_slice() else { return Ok(None) };
    if [a, b, k].iter().any(|t| contains(t, x) || contains(t, "\u{1}s")) {
        return Ok(None);
    }
    let (Some(sa), Some(sb), Some(sk)) = (sign(a), sign(b), sign(k)) else { return Ok(None) };
    if sa == 0 || sb == 0 {
        return Ok(None);
    }
    let ratio = term::div(b.clone(), a.clone());
    if sk == 0 {
        return invert(&Term::Fn(Func::Tan, vec![l]), &neg(ratio), x, budget, depth).map(Some);
    }
    let size = mul(vec![Term::int(i64::from(sa)), sqrt(add(vec![pow(a.clone(), Term::int(2)), pow(b.clone(), Term::int(2))]))]);
    let turned = Term::Fn(Func::Sin, vec![add(vec![l, call(Func::Atan, vec![ratio])])]);
    invert(&turned, &neg(term::div(k.clone(), size)), x, budget, depth).map(Some)
}

fn solve_trig_pair(h: &Term, ks: &[Term], x: &str, budget: &Budget, depth: u32) -> Result<Option<Solutions>, Stop> {
    let [a, b] = ks else { return Ok(None) };
    let arg = |t: &Term| match t {
        Term::Fn(f @ (Func::Sin | Func::Cos), v) if v.len() == 1 => Some((*f, v[0].clone())),
        _ => None,
    };
    let (Some((fa, la)), Some((fb, lb))) = (arg(a), arg(b)) else { return Ok(None) };
    if la != lb || fa == fb {
        return Ok(None);
    }
    let (s, c) = if fa == Func::Sin { (a, b) } else { (b, a) };
    // 片方を文字にして、もう片方が偶数乗だけか
    let (su, cu) = (Term::Sym("\u{1}s".into()), Term::Sym("\u{1}c".into()));
    let hp = replace(&replace(h, s, &su), c, &cu);
    let Some(pc) = poly_in(&hp, "\u{1}c") else { return Ok(None) };
    let even = |p: &[Term]| p.iter().enumerate().all(|(k, t)| k % 2 == 0 || t.is_zero());
    let rewritten = if even(&pc) {
        // cos² = 1 − sin²
        let one_minus = add(vec![Term::one(), neg(pow(s.clone(), Term::int(2)))]);
        add(pc.iter().enumerate().map(|(k, t)| mul(vec![replace(t, &su, s), pow(one_minus.clone(), Term::int(k as i64 / 2))])).collect())
    } else {
        let Some(ps) = poly_in(&hp, "\u{1}s") else { return Ok(None) };
        if !even(&ps) {
            return Ok(None);
        }
        let one_minus = add(vec![Term::one(), neg(pow(c.clone(), Term::int(2)))]);
        add(ps.iter().enumerate().map(|(k, t)| mul(vec![replace(t, &cu, c), pow(one_minus.clone(), Term::int(k as i64 / 2))])).collect())
    };
    let mut ks2 = Vec::new();
    kernels(&rewritten, x, &mut ks2);
    if ks2.len() != 1 {
        return Ok(None);
    }
    solve_kernel(&rewritten, &ks2[0], x, budget, depth).map(Some)
}

/// t を文字 v の多項式と見た係数（低い次数から。係数は v を含まない式）。積・整数乗は展開する。多項式でなければ None
pub(crate) fn poly_in(t: &Term, v: &str) -> Option<Vec<Term>> {
    fn conv(a: &[Term], b: &[Term]) -> Vec<Term> {
        let mut out = vec![Vec::new(); a.len() + b.len() - 1];
        for (i, x) in a.iter().enumerate() {
            for (j, y) in b.iter().enumerate() {
                out[i + j].push(mul(vec![x.clone(), y.clone()]));
            }
        }
        out.into_iter().map(add).collect()
    }
    if !contains(t, v) {
        return Some(vec![t.clone()]);
    }
    Some(match t {
        Term::Sym(s) if s == v => vec![Term::zero(), Term::one()],
        Term::Add(xs) => {
            let mut out: Vec<Vec<Term>> = Vec::new();
            for x in xs {
                for (k, c) in poly_in(x, v)?.into_iter().enumerate() {
                    if out.len() <= k {
                        out.resize(k + 1, Vec::new());
                    }
                    out[k].push(c);
                }
            }
            out.into_iter().map(add).collect()
        }
        Term::Mul(xs) => {
            let mut acc = vec![Term::one()];
            for x in xs {
                acc = conv(&acc, &poly_in(x, v)?);
                if acc.len() > 64 {
                    return None;
                }
            }
            acc
        }
        Term::Pow(b, e) => {
            let k = usize::try_from(i64::try_from(&num::as_int(e.as_rat()?)?).ok()?).ok()?;
            if k > 32 {
                return None;
            }
            let pb = poly_in(b, v)?;
            let mut acc = vec![Term::one()];
            for _ in 0..k {
                acc = conv(&acc, &pb);
            }
            acc
        }
        _ => return None,
    })
}

fn solve_logs(h: &Term, ks: &[Term], x: &str, budget: &Budget, depth: u32) -> Result<Option<Solutions>, Stop> {
    // h = Σ cᵢ ln gᵢ + k（cᵢ = c × 整数、k は x を含まない）→ ∏ gᵢ^{cᵢ/c} = e^{−k/c}
    if !ks.iter().all(|k| matches!(k, Term::Fn(Func::Ln, a) if a.len() == 1)) {
        return Ok(None);
    }
    let terms: Vec<Term> = match h {
        Term::Add(a) => a.clone(),
        _ => vec![h.clone()],
    };
    let mut logs: Vec<(Term, Term)> = Vec::new();
    let mut konst = Vec::new();
    for t in terms {
        if !contains(&t, x) {
            konst.push(t);
            continue;
        }
        // t = (x を含まない係数) · ln g
        let factors: Vec<Term> = match &t {
            Term::Mul(v) => v.clone(),
            _ => vec![t.clone()],
        };
        let (with_x, coef): (Vec<Term>, Vec<Term>) = factors.into_iter().partition(|f| contains(f, x));
        let [Term::Fn(Func::Ln, g)] = with_x.as_slice() else { return Ok(None) };
        logs.push((mul(coef), g[0].clone()));
    }
    let c = logs[0].0.clone();
    let mut num_side = Vec::new();
    let mut den_side = Vec::new();
    for (ci, g) in &logs {
        let r = term::div(ci.clone(), c.clone());
        let Some(r) = r.as_rat().and_then(num::as_int) else { return Ok(None) };
        let r = i64::try_from(&r).map_err(|_| nf("係数が大きすぎます"))?;
        let gp = pow(g.clone(), Term::int(r.abs()));
        if r > 0 { num_side.push(gp) } else { den_side.push(gp) }
    }
    let rhs = mul(std::iter::once(pow(Term::Atom(Atom::E), neg(term::div(add(konst), c)))).chain(den_side).collect());
    let eq = add(vec![mul(num_side), neg(rhs)]);
    solve_zero(&eq, x, budget, depth + 1).map(Some)
}

// ---------------------------------------------------------------- 確かめ

/// 候補を元の式 h に入れて 0 になるものだけ残す（2 乗したときの余分な解・定義域の外・分母が 0 を捨てる）。
/// 一般解の族は、成り立つ n の範囲を標本で調べる（[`n_runs`]。#340）。確かめられない候補があれば Err
pub fn verify(h: &Term, x: &str, s: Solutions) -> Result<Solutions, Stop> {
    let ok = |v: &Term| -> Result<bool, Stop> {
        let Ok(t) = super::diff::subst_checked(h, x, v) else { return Ok(false) };
        // 値が実数でない（定義域の外）なら捨てる
        if let Ok(b) = ball::value(v, 64) {
            if !b.is_real() {
                return Ok(false);
            }
        }
        // 偶数乗根の中が負・対数の中が 0 以下（積の 0 で消える前に見る。√x sin x の x = −π。#340）
        if !in_real_domain(h, x, v) {
            return Ok(false);
        }
        let mut rules = Vec::new();
        match ball::is_zero(&t, &mut rules) {
            Some(z) => Ok(z),
            None => Err(nf("解を元の式に入れて確かめられません")),
        }
    };
    let mut out = Solutions { all: s.all, ..Solutions::default() };
    for p in s.points {
        if ok(&p)? {
            out.points.push(p);
        }
    }
    let mut seen: Vec<(f64, Term)> = Vec::new();
    for (b, per, _) in s.families {
        // 0 ≤ b < 周期 に寄せる
        let (bv, pv) = (approx(&b).ok_or_else(|| nf("値が決まりません"))?, approx(&per).ok_or_else(|| nf("値が決まりません"))?);
        let k = (bv / pv).floor();
        let b = if k != 0.0 { add(vec![b, mul(vec![Term::int(-(k as i64)), per.clone()])]) } else { b };
        // 同じ族（周期が同じで、b が同じ）を 1 つに
        let bv = approx(&b).unwrap_or(f64::NAN);
        if seen.iter().any(|(cv, q)| q == &per && (cv - bv).abs() <= 1e-12 * (1.0 + bv.abs())) {
            continue;
        }
        seen.push((bv, per.clone()));
        let (ranges, ns) = pieces(&n_runs(&ok, &b, &per)?);
        for n in ns {
            out.points.push(add(vec![b.clone(), mul(vec![Term::int(n), per.clone()])]));
        }
        for r in ranges {
            out.families.push((b.clone(), per.clone(), r));
        }
    }
    sort_points(&mut out.points);
    merge_families(&mut out.families, &ok)?;
    out.families.sort_by(|a, b| approx(&a.0).unwrap_or(0.0).total_cmp(&approx(&b.0).unwrap_or(0.0)));
    // 族に含まれる点は除く（x sin x = 0 の 0 は πn に入る）
    let fams: Vec<(f64, f64, &NRange)> = out.families.iter().filter_map(|(b, p, r)| Some((approx(b)?, approx(p)?, r))).collect();
    let pts: Vec<Term> = out.points.drain(..).collect();
    out.points = pts
        .into_iter()
        .filter(|p| {
            let Some(v) = approx(p) else { return true };
            !fams.iter().any(|&(b, q, r)| r.holds(b, q, v, 1e-9 * q.abs()))
        })
        .collect();
    Ok(out)
}

/// x = v で、元の式 t の偶数乗根（分数のべき）の中が負でなく、対数の中が正か。はっきり外のときだけ false
fn in_real_domain(t: &Term, x: &str, v: &Term) -> bool {
    if !contains(t, x) {
        return true;
    }
    // g(v) < 0（strict なら ≤ 0）と決まるか
    let outside = |g: &Term, strict: bool| match sign(&super::diff::subst(g, x, v)) {
        Some(-1) => true,
        Some(0) => strict,
        _ => false,
    };
    match t {
        Term::Pow(b, e) => {
            let frac = !contains(e, x) && e.as_rat().is_some_and(|q| *q.denominator() != Nat::ONE);
            !(frac && outside(b, false)) && in_real_domain(b, x, v) && in_real_domain(e, x, v)
        }
        Term::Fn(Func::Ln | Func::Log10, a) if a.len() == 1 && outside(&a[0], true) => false,
        Term::Add(a) | Term::Mul(a) | Term::Fn(_, a) | Term::Tuple(a) | Term::List(a) | Term::Matrix(_, _, a) => a.iter().all(|y| in_real_domain(y, x, v)),
        _ => true,
    }
}

/// 族 b + p n のうち元の式が成り立つ n の、続いた範囲の並び（小さい順。None は限りなし）。
/// n = −16〜16 と ±2⁵〜±2³⁰ を調べ、成り立つかが変わる標本の間は二分で変わり目を探す
/// （標本の間では 1 回しか変わらないとみなす。定義域の境目は多項式などで、x の大きい所では決まった側にある）
fn n_runs(ok: &dyn Fn(&Term) -> Result<bool, Stop>, b: &Term, per: &Term) -> Result<Vec<(Option<i64>, Option<i64>)>, Stop> {
    let at = |n: i64| ok(&add(vec![b.clone(), mul(vec![Term::int(n), per.clone()])]));
    let mut ns: Vec<i64> = (-16..=16).collect();
    for k in 5..=30 {
        ns.push(1 << k);
        ns.push(-(1 << k));
    }
    ns.sort_unstable();
    let mut smp: Vec<(i64, bool)> = ns.into_iter().map(|n| Ok((n, at(n)?))).collect::<Result<_, Stop>>()?;
    let mut i = 0;
    while i + 1 < smp.len() {
        let ((n1, s1), (n2, s2)) = (smp[i], smp[i + 1]);
        if s1 != s2 && n2 - n1 > 1 {
            let (mut lo, mut hi) = (n1, n2);
            while hi - lo > 1 {
                let m = lo + (hi - lo) / 2;
                if at(m)? == s1 {
                    lo = m
                } else {
                    hi = m
                }
            }
            let mut add_pts = Vec::new();
            if lo != n1 {
                add_pts.push((lo, s1));
            }
            if hi != n2 {
                add_pts.push((hi, s2));
            }
            smp.splice(i + 1..i + 1, add_pts);
        }
        i += 1;
    }
    let mut runs = Vec::new();
    let mut start: Option<Option<i64>> = None;
    for (j, &(n, pass)) in smp.iter().enumerate() {
        if pass && start.is_none() {
            start = Some(if j == 0 { None } else { Some(n) });
        }
        if !pass {
            if let Some(st) = start.take() {
                runs.push((st, Some(smp[j - 1].0)));
            }
        }
    }
    if let Some(st) = start {
        runs.push((st, None));
    }
    Ok(runs)
}

/// [`n_runs`] の範囲を、族の範囲と点（n の値）に分ける。両側に限りが無く、抜けが 3 つまでなら 1 つの族（n ≠ …）。
/// 3 つ以下の n の範囲は点
fn pieces(runs: &[(Option<i64>, Option<i64>)]) -> (Vec<NRange>, Vec<i64>) {
    let (Some(first), Some(last)) = (runs.first(), runs.last()) else { return (Vec::new(), Vec::new()) };
    if first.0.is_none() && last.1.is_none() {
        let gaps: i64 = runs.windows(2).map(|w| w[1].0.unwrap_or(0) - w[0].1.unwrap_or(0) - 1).sum();
        if gaps <= 3 {
            let except = runs.windows(2).flat_map(|w| w[0].1.unwrap_or(0) + 1..w[1].0.unwrap_or(0)).collect();
            return (vec![NRange { lo: None, hi: None, except }], Vec::new());
        }
    }
    let (mut fams, mut pts) = (Vec::new(), Vec::new());
    for &(lo, hi) in runs {
        match (lo, hi) {
            (Some(l), Some(h)) if h - l < 3 => pts.extend(l..=h),
            _ => fams.push(NRange { lo, hi, except: Vec::new() }),
        }
    }
    (fams, pts)
}

/// 同じ周期 P の族の底が、P/k おきに k 個並ぶなら 1 つの族（周期 P/k）にまとめる（2πn と π + 2πn → πn）。
/// n の範囲のある族を含むときは、まとめた族の範囲を調べ直し、1 つの範囲になるときだけまとめる
fn merge_families(fs: &mut Vec<(Term, Term, NRange)>, ok: &dyn Fn(&Term) -> Result<bool, Stop>) -> Result<(), Stop> {
    let mut tried: Vec<(Term, Term)> = Vec::new();
    loop {
        let mut changed = false;
        let periods: Vec<Term> = fs.iter().map(|f| f.1.clone()).collect();
        for p in periods {
            let mut group: Vec<(f64, Term)> = fs.iter().filter(|f| f.1 == p).filter_map(|f| Some((approx(&f.0)?, f.0.clone()))).collect();
            let k = group.len();
            if k < 2 {
                continue;
            }
            let Some(pv) = approx(&p) else { continue };
            group.sort_by(fieldnum::sorts::by_first);
            // 全部で等間隔、か、P/2 だけ離れた 2 つ
            let step = pv / k as f64;
            let even = group.windows(2).all(|w| ((w[1].0 - w[0].0) - step).abs() <= 1e-9 * pv);
            let pair = if even {
                Some((group[0].1.clone(), k as i64, None))
            } else {
                let mut found = None;
                'outer: for i in 0..k {
                    for j in i + 1..k {
                        if ((group[j].0 - group[i].0) - pv / 2.0).abs() <= 1e-9 * pv {
                            found = Some((group[i].1.clone(), 2, Some(group[j].1.clone())));
                            break 'outer;
                        }
                    }
                }
                found
            };
            let Some((b0, kk, other)) = pair else { continue };
            let np = term::div(p.clone(), Term::int(kk));
            let member = |f: &(Term, Term, NRange)| f.1 == p && (other.is_none() || f.0 == b0 || Some(&f.0) == other.as_ref());
            let range = if fs.iter().filter(|f| member(f)).all(|f| f.2.is_all()) {
                NRange::default()
            } else {
                if tried.contains(&(b0.clone(), np.clone())) {
                    continue;
                }
                tried.push((b0.clone(), np.clone()));
                match pieces(&n_runs(ok, &b0, &np)?) {
                    (r, pts) if r.len() == 1 && pts.is_empty() => r.into_iter().next().unwrap(),
                    _ => continue,
                }
            };
            fs.retain(|f| !member(f));
            fs.push((b0, np, range));
            changed = true;
            break;
        }
        if !changed {
            break;
        }
    }
    Ok(())
}

/// x を含む常用対数 log g を ln g / ln 10 にする（対数の和をまとめるため）
fn log10_to_ln(t: &Term, x: &str) -> Term {
    match t {
        Term::Fn(Func::Log10, a) if a.len() == 1 && contains(&a[0], x) => term::div(call(Func::Ln, vec![log10_to_ln(&a[0], x)]), call(Func::Ln, vec![Term::int(10)])),
        Term::Add(v) => add(v.iter().map(|a| log10_to_ln(a, x)).collect()),
        Term::Mul(v) => mul(v.iter().map(|a| log10_to_ln(a, x)).collect()),
        Term::Pow(b, e) => pow(log10_to_ln(b, x), log10_to_ln(e, x)),
        Term::Fn(f, v) => call(*f, v.iter().map(|a| log10_to_ln(a, x)).collect()),
        _ => t.clone(),
    }
}

/// 式が文字 x を含むか
pub(crate) fn mentions(t: &Term, x: &str) -> bool {
    contains(t, x)
}

/// 方程式 lhs = rhs を x について解く（確かめ済み）
pub fn solve(lhs: &Term, rhs: &Term, x: &str, budget: &Budget) -> Result<Solutions, Stop> {
    solve_on(lhs, rhs, x, &[], budget)
}

/// [`solve`] と同じ。`domain` は、書いた式から読んだ定義域の条件（正規化で消えたものも入る。[`super::spans::needs_of_expr`]）
pub fn solve_on(lhs: &Term, rhs: &Term, x: &str, domain: &[super::spans::Need], budget: &Budget) -> Result<Solutions, Stop> {
    let mut h = log10_to_ln(&add(vec![lhs.clone(), neg(rhs.clone())]), x);
    let mut first = solve_zero(&h, x, budget, 0);
    // 左辺と右辺を入れ替えた形でも試す（1 = log x + log(x − 3) は、係数の符号のために解けないことがある）
    if matches!(first, Err(Stop::NotFound(_))) {
        let turned = log10_to_ln(&add(vec![rhs.clone(), neg(lhs.clone())]), x);
        first = solve_zero(&turned, x, budget, 0).or(first);
    }
    let found = match first {
        // どこでも滑らかな式は、まとめても定義域が変わらない。$e^x(1-(x+1)e^{-x})-e^x+x+1$ は 0 で、恒等式
        Err(Stop::NotFound(why)) if super::ode::entire(&h) => {
            let short = super::vanish::simple(&h, &Default::default());
            if short.size() >= h.size() {
                return Err(Stop::NotFound(why));
            }
            h = short;
            solve_zero(&h, x, budget, 0)?
        }
        found => found?,
    };
    let mut s = verify(&h, x, found)?;
    // 恒等式になったのが、絶対値・根号の場合分けの先だけのことがある（|x| = x は x ≥ 0 だけ）。元の式で範囲を決める
    if s.all && (!domain.is_empty() || !h.is_zero()) {
        let (spans, points) = super::spans::find(&h, x, domain, budget)?;
        if spans.iter().any(|s| s.lo.is_none() && s.hi.is_none()) {
            return Ok(s);
        }
        if !s.families.is_empty() {
            return Err(nf("区間と一般解が混ざる方程式は、まだ書けません"));
        }
        s.all = false;
        s.points.extend(points);
        s.points.retain(|p| approx(p).map_or(true, |v| !spans.iter().any(|s| s.covers(v, 1e-12 * (1.0 + v.abs())))));
        sort_points(&mut s.points);
        s.spans = spans;
    }
    Ok(s)
}

// ---------------------------------------------------------------- 方程式の行

/// 文字の名前を集める
pub(crate) fn collect_syms(t: &Term, out: &mut Vec<String>) {
    syms(t, out)
}

/// 文字の名前を集める
fn syms(t: &Term, out: &mut Vec<String>) {
    match t {
        Term::Sym(s) => {
            if !out.contains(s) {
                out.push(s.clone());
            }
        }
        Term::Num(_) | Term::Atom(_) => {}
        Term::Add(v) | Term::Mul(v) | Term::Fn(_, v) | Term::Tuple(v) | Term::List(v) | Term::Matrix(_, _, v) => v.iter().for_each(|a| syms(a, out)),
        Term::Pow(b, e) => {
            syms(b, out);
            syms(e, out);
        }
    }
}

/// 組 m ± d（m は有理数、d > 0）の LaTeX。d が「有理数 × 根号など 1 つ」なら 1 本の分数線にまとめる（$\frac{-1\pm\sqrt5}{2}$）
fn plus_minus_latex(m: &Rat, d: &Term, st: &super::latex::Style) -> String {
    let (c, rest) = term::split_coeff(d);
    let single = !matches!(rest, Term::Add(_)) && !rest.is_one();
    if single {
        let den = num::lcm(&Int::from(m.denominator().clone()), &Int::from(c.denominator().clone()));
        let mi = num::as_int(&(m.clone() * Rat::from(den.clone()))).unwrap();
        let ci = num::as_int(&(c.clone() * Rat::from(den.clone()))).unwrap();
        let r = super::latex::to_latex(&rest, st);
        let cpart = if ci == Int::ONE { r } else { format!("{ci}{r}") };
        let top = if mi == Int::ZERO { format!("\\pm {cpart}") } else { format!("{mi}\\pm {cpart}") };
        return if den == Int::ONE { top } else { format!("\\frac{{{top}}}{{{den}}}") };
    }
    let body = super::latex::to_latex(d, st);
    let body = if matches!(d, Term::Add(_)) && !body.starts_with("\\frac") { format!("\\left({body}\\right)") } else { body };
    if m.is_zero() {
        format!("\\pm {body}")
    } else {
        format!("{}\\pm {body}", super::latex::to_latex(&Term::Num(m.clone()), st))
    }
}

/// 解の並びの LaTeX。中点が有理数の組は ±（$\pm\sqrt2$・$1 \pm \sqrt2$）にまとめる
pub(crate) fn points_latex(points: &[Term], st: &super::latex::Style) -> String {
    let mut used = vec![false; points.len()];
    // (並べる大きさ, LaTeX)。± の組は中点と幅で、ほかは値で並べる
    let mut parts: Vec<(f64, String)> = Vec::new();
    for i in 0..points.len() {
        if used[i] {
            continue;
        }
        used[i] = true;
        let p = &points[i];
        // 中点 (p + q)/2 が有理数で、p ≠ q
        let partner = (i + 1..points.len()).find_map(|j| {
            if used[j] {
                return None;
            }
            let mid = term::div(add(vec![points[j].clone(), p.clone()]), Term::int(2));
            let m = mid.as_rat()?.clone();
            let d = add(vec![points[j].clone(), neg(Term::Num(m.clone()))]);
            (sign(&d) == Some(1) && (m.is_zero() || !matches!(d, Term::Num(_)))).then_some((j, m, d))
        });
        match partner {
            Some((j, m, d)) => {
                used[j] = true;
                let key = m.to_f64().value().abs() + approx(&d).unwrap_or(0.0) * 1e-9;
                parts.push((if m.is_zero() { approx(&d).unwrap_or(0.0) } else { key.max(m.to_f64().value()) }, plus_minus_latex(&m, &d, st)));
            }
            None => parts.push((approx(p).unwrap_or(0.0), super::latex::to_latex(p, st))),
        }
    }
    parts.sort_by(fieldnum::sorts::by_first);
    parts.into_iter().map(|p| p.1).collect::<Vec<_>>().join(",\\ ")
}

/// 実数の解の無い、有理数の係数の多項式の方程式 $x^2+4x+13=0$ の、複素数の解を添えた LaTeX
fn complex_latex(l: &Term, r: &Term, x: &str, budget: &Budget, st: &super::latex::Style) -> Option<String> {
    super::poly::to_poly(&add(vec![l.clone(), neg(r.clone())]), x).filter(|p| p.deg() >= 1)?;
    let roots = super::complex::solve_z(l, r, x, budget).ok().flatten()?;
    // 実数の解（定義域から外れたもの）が混ざるときは言わない
    let unreal = |t: &Term| term::re_im(t).is_some_and(|(_, im)| sign(&im).is_some_and(|s| s != 0));
    (!roots.is_empty() && roots.iter().all(unreal)).then(|| format!("\\text{{実数の解はありません。複素数の解は }}{}", super::complex::roots_latex(x, &roots, st)))
}

/// 1 変数の方程式の解の LaTeX（`x = …`）
pub fn solutions_latex(x: &str, s: &Solutions, st: &super::latex::Style) -> String {
    // θ などの文字は \theta と書く
    let shown = crate::discrete::tex(&crate::parser::Expr::Var(x.into()));
    let x = shown.as_str();
    if s.all {
        return format!("{x}\\in\\mathbb{{R}}");
    }
    if s.is_empty() {
        return "\\text{実数の解はありません}".into();
    }
    if !s.spans.is_empty() {
        let mut parts = super::spans::latex(x, &s.spans, st);
        if !s.points.is_empty() {
            parts.insert(0, format!("{x}={}", points_latex(&s.points, st)));
        }
        return parts.join(",\\ ");
    }
    let mut items = Vec::new();
    if !s.points.is_empty() {
        items.push(points_latex(&s.points, st));
    }
    // 一般解の番号の文字（n の方程式の答えは n = 2k）
    let name = if x == "n" { "k" } else { "n" };
    let n = Term::Sym(name.into());
    // n の範囲のある族があれば、族ごとに範囲を書く（#340）
    let each = s.families.iter().any(|f| !f.2.is_all());
    let sep = if s.points.is_empty() && s.families.len() == 1 { "\\quad" } else { "\\ " };
    for (b, p, r) in &s.families {
        // 底を先に（2n + 1/6 でなく 1/6 + 2n）
        let pn = super::latex::to_latex(&mul(vec![p.clone(), n.clone()]), st);
        let t = if b.is_zero() { pn } else { format!("{}+{pn}", super::latex::to_latex(b, st)) };
        items.push(if each { format!("{t}{sep}{}", range_latex(r, name)) } else { t });
    }
    let tail = if s.families.is_empty() || each { String::new() } else { format!("\\quad\\left({name}\\in\\mathbb{{Z}}\\right)") };
    format!("{x}={}{tail}", items.join(",\\ "))
}

/// 族の n の範囲の LaTeX（$\left(n\in\mathbb{Z},\ n\ge 0\right)$）
fn range_latex(r: &NRange, n: &str) -> String {
    let mut parts = vec![format!("{n}\\in\\mathbb{{Z}}")];
    match (r.lo, r.hi) {
        (Some(l), Some(h)) => parts.push(format!("{l}\\le {n}\\le {h}")),
        (Some(l), None) => parts.push(format!("{n}\\ge {l}")),
        (None, Some(h)) => parts.push(format!("{n}\\le {h}")),
        (None, None) => {}
    }
    match r.except.as_slice() {
        [] => {}
        [e] => parts.push(format!("{n}\\ne {e}")),
        es => parts.push(format!("{n}\\notin\\left\\{{{}\\right\\}}", es.iter().map(|e| e.to_string()).collect::<Vec<_>>().join(",\\ "))),
    }
    format!("\\left({}\\right)", parts.join(",\\ "))
}

/// 今の f64 の道で、h の符号が変わる所（[−20, 20]）を探し、厳密値の道の解に無いものを返す（取りこぼしの確かめ。計画の 8）
fn missing_root(lhs: &str, rhs: &str, x: &str, s: &Solutions, excluded: &[f64], params: &crate::eval::Params) -> Option<f64> {
    let src = format!("({lhs})-({rhs})");
    let n = 4001;
    let xs: Vec<f64> = (0..n).map(|k| -20.0 + 40.0 * k as f64 / (n - 1) as f64 + 1.2345e-7).collect();
    let prog = crate::equation::compile_1var(&src, x, params).ok()?;
    let mut vals = vec![num_complex::Complex64::new(0.0, 0.0); xs.len()];
    prog.eval_batch(&[&xs], &mut vals);
    let f = |v: f64| -> Option<f64> {
        let mut c = [num_complex::Complex64::new(0.0, 0.0)];
        prog.eval_batch(&[&[v]], &mut c);
        (c[0].im == 0.0 && c[0].re.is_finite()).then_some(c[0].re)
    };
    let pts: Vec<f64> = s.points.iter().filter_map(approx).collect();
    let fams: Vec<(f64, f64, &NRange)> = s.families.iter().filter_map(|(b, p, r)| Some((approx(b)?, approx(p)?, r))).collect();
    for k in 0..n - 1 {
        let (a, b) = (vals[k], vals[k + 1]);
        if a.im != 0.0 || b.im != 0.0 || !a.re.is_finite() || !b.re.is_finite() || a.re.signum() == b.re.signum() {
            continue;
        }
        let (mut lo, mut hi, flo) = (xs[k], xs[k + 1], a.re);
        for _ in 0..60 {
            let m = 0.5 * (lo + hi);
            let Some(fm) = f(m) else { break };
            if fm.signum() == flo.signum() { lo = m } else { hi = m }
        }
        let r = 0.5 * (lo + hi);
        // 極（分母の 0）でなく、本当に 0 に近づいた所
        let Some(fr) = f(r) else { continue };
        if fr.abs() > 1e-6 * (1.0 + a.re.abs().max(b.re.abs())) {
            continue;
        }
        if s.all {
            return None;
        }
        let near = |v: f64| (v - r).abs() <= 1e-6 * (1.0 + r.abs());
        let in_family = |&(b, p, nr): &(f64, f64, &NRange)| nr.holds(b, p, r, 1e-6 * (1.0 + r.abs()));
        // 定義域の外として除いた点（(x − 1)²/(x − 1) の x = 1。近くでは値が 0 に近づく）は数えない。
        // 近くの分母の小さい分数で値が有限でなければ、その穴とみなす
        let hole = (1..=12).any(|d| {
            let q = (r * d as f64).round() / d as f64;
            (q - r).abs() <= 1e-6 * (1.0 + r.abs()) && f(q).is_none()
        });
        let in_span = s.spans.iter().any(|q| q.covers(r, 1e-6 * (1.0 + r.abs())));
        if !hole && !in_span && !pts.iter().any(|&v| near(v)) && !fams.iter().any(in_family) && !excluded.iter().any(|&v| near(v)) {
            return Some(r);
        }
    }
    None
}

/// 方程式の後ろに書いた範囲 $0\le x<2\pi$
struct Range {
    name: String,
    lo: Option<(f64, bool)>,
    hi: Option<(f64, bool)>,
}

impl Range {
    /// 範囲の中に並べる解の上限（超えれば、番号 n の範囲で書く）
    const LISTED: i64 = 60;

    /// `式=式,範囲,…` の、式と範囲。範囲は、文字 1 つと数の端だけ
    fn after<'a>(source: &'a str, params: &crate::eval::Params) -> Option<(&'a str, Range)> {
        let parts = crate::views::set_of_sets::split(source, |c| c == ',');
        let (equation, rest) = parts.split_first()?;
        if rest.is_empty() || equation.contains(['<', '>', '≤', '≥', '≠']) || !equation.contains('=') {
            return None;
        }
        let mut out = Range { name: String::new(), lo: None, hi: None };
        for r in rest {
            use crate::parser::{Expr, Rel};
            let chains = crate::parser::parse_system_with(r, &[]).ok()?;
            let [c] = chains.as_slice() else { return None };
            let at = c.exprs.iter().position(|e| matches!(e, Expr::Var(v) if !params.contains_key(v)))?;
            let Expr::Var(name) = &c.exprs[at] else { return None };
            if !out.name.is_empty() && out.name != *name || c.exprs.len() > 3 || c.exprs.iter().filter(|e| matches!(e, Expr::Var(_))).count() != 1 {
                return None;
            }
            out.name = name.clone();
            let value = |e: &Expr| {
                let mut out = [num_complex::Complex64::new(0.0, 0.0)];
                crate::eval::Program::compile_with(e, &[], params).ok()?.eval_batch(&[], &mut out);
                (out[0].re.is_finite() && out[0].im == 0.0).then_some(out[0].re)
            };
            for (k, rel) in c.rels.iter().enumerate() {
                // 文字の左の端と右の端
                let (end, below) = if k + 1 == at { (value(&c.exprs[k])?, true) } else if k == at { (value(&c.exprs[k + 1])?, false) } else { return None };
                let (small, open) = match rel {
                    Rel::Lt => (true, true),
                    Rel::Le => (true, false),
                    Rel::Gt => (false, true),
                    Rel::Ge => (false, false),
                    _ => return None,
                };
                // a<x なら下の端、x<a なら上の端
                let side = if below == small { &mut out.lo } else { &mut out.hi };
                if side.is_some() {
                    return None;
                }
                *side = Some((end, open));
            }
        }
        (!out.name.is_empty()).then_some((*equation, out))
    }

    fn holds(&self, v: f64) -> bool {
        let near = |e: f64| (v - e).abs() <= 1e-10 * (1.0 + e.abs());
        self.lo.map_or(true, |(e, open)| if near(e) { !open } else { v > e }) && self.hi.map_or(true, |(e, open)| if near(e) { !open } else { v < e })
    }

    /// 範囲に入る解だけにする。値の分からない解があれば false
    fn clip(&self, s: &mut Solutions) -> bool {
        let mut points = Vec::new();
        for p in std::mem::take(&mut s.points) {
            let Some(v) = approx(&p) else { return false };
            if self.holds(v) {
                points.push(p);
            }
        }
        let mut families = Vec::new();
        for (b, p, mut r) in std::mem::take(&mut s.families) {
            let (Some(b0), Some(p0)) = (approx(&b), approx(&p)) else { return false };
            if p0 <= 0.0 {
                return false;
            }
            let first = self.lo.map(|(e, _)| ((e - b0) / p0).floor() as i64 - 1);
            let last = self.hi.map(|(e, _)| ((e - b0) / p0).ceil() as i64 + 1);
            if let Some(f) = first {
                let from = (f..f + 5).find(|n| self.holds(b0 + p0 * *n as f64) || self.hi.is_some_and(|(e, _)| b0 + p0 * *n as f64 > e)).unwrap_or(f);
                r.lo = Some(r.lo.map_or(from, |l| l.max(from)));
            }
            if let Some(l) = last {
                let to = (l - 5..=l).rev().find(|n| self.holds(b0 + p0 * *n as f64) || self.lo.is_some_and(|(e, _)| b0 + p0 * (*n as f64) < e)).unwrap_or(l);
                r.hi = Some(r.hi.map_or(to, |h| h.min(to)));
            }
            match (r.lo, r.hi) {
                (Some(l), Some(h)) if h - l < Self::LISTED => {
                    for n in (l..=h).filter(|n| r.contains(*n) && self.holds(b0 + p0 * *n as f64)) {
                        points.push(add(vec![b.clone(), mul(vec![Term::int(n), p.clone()])]));
                    }
                }
                _ => families.push((b, p, r)),
            }
        }
        // 2 つの族に入る解は 1 つに
        let mut kept: Vec<Term> = Vec::new();
        for p in points {
            let v = approx(&p);
            if !kept.iter().any(|q| matches!((approx(q), v), (Some(a), Some(b)) if (a - b).abs() <= 1e-10 * (1.0 + b.abs()))) {
                kept.push(p);
            }
        }
        sort_points(&mut kept);
        s.points = kept;
        s.families = families;
        true
    }
}

/// $\nabla f=\mathbf 0$（$f$ は決めた関数）を、成分ごとの方程式に
fn gradient_zero(source: &str, chains: &[crate::parser::Chain], params: &crate::eval::Params) -> Option<Vec<crate::parser::Chain>> {
    use crate::parser::{Chain, Expr, Rel};
    if !source.trim_start().starts_with("@grad") || !source.contains('(') && !source.contains('0') {
        return None;
    }
    let [c] = chains else { return None };
    let ([l, r], [Rel::Eq]) = (c.exprs.as_slice(), c.rels.as_slice()) else { return None };
    let zero = |e: &Expr| matches!(e, Expr::Num(v) if *v == 0.0);
    if !zero(r) && !matches!(r, Expr::Tuple(v) if v.iter().all(zero)) {
        return None;
    }
    let Expr::Tuple(parts) = crate::expand::isolated(|| crate::expand::expand(l, params)).ok()? else { return None };
    Some(parts.into_iter().filter(|p| !zero(p)).map(|p| Chain { exprs: vec![p, Expr::Num(0.0)], rels: vec![Rel::Eq], pos: vec![0; 2] }).collect())
}

/// 方程式の行（`x^2 = 2`・連立 `x^2 + y^2 = 1, y = x`）なら、その解の答え。方程式の行でなければ None
pub fn equation_report(source: &str, params: &crate::eval::Params, work: u64) -> Option<super::Report> {
    use super::{latex, Outcome, Report};
    use crate::parser::Rel;
    if !source.contains('=') {
        return None;
    }
    let defs = crate::expand::current_defs();
    let names = defs.names();
    let whole = source;
    let (source, range) = match Range::after(whole, params) {
        Some((equation, range)) => (equation, Some(range)),
        None => (whole, None),
    };
    let mut chains = crate::parser::parse_system_with(source, &names).ok()?;
    // 決めた多項式の停留点 ∇f=0 は、偏導関数の連立方程式
    if let Some(each) = gradient_zero(source, &chains, params) {
        chains = each;
    }
    // 導関数のある式（dx/dt・x″）は、微分方程式
    if chains.iter().flat_map(|c| &c.exprs).any(|e| !super::ode::to_prime(e).primes().is_empty()) {
        return None;
    }
    if chains.is_empty() || !chains.iter().all(|c| c.exprs.len() == 2 && c.rels == [Rel::Eq]) {
        return None;
    }
    let (r, used) = super::with_work_limit(work, || -> Result<Option<Report>, Stop> {
        let mut c = super::convert::Converter::new(&defs, params);
        let mut sides = Vec::new();
        // 座標でもスライダーでもない文字 1 つの方程式 s² − 5s + 6 = 0（[`crate::discrete::unknown`]）
        let letter = crate::discrete::unknown::letter(source, &chains, params);
        for ch in &chains {
            let mut side = |e: &crate::parser::Expr| match &letter {
                Some(n) => c.with_letters(std::slice::from_ref(n), &[], e),
                None => c.term(e),
            };
            sides.push((side(&ch.exprs[0])?, side(&ch.exprs[1])?));
        }
        let mut vars = Vec::new();
        for (l, r) in &sides {
            syms(l, &mut vars);
            syms(r, &mut vars);
        }
        vars.sort_by_key(|v| crate::equation::coord_index(v).unwrap_or(99));
        let st = latex::Style { decimal: c.decimal, input: false };
        let budget = Budget::new(work);
        let mut rep = Report { decimal: c.decimal, uses_ln: c.uses_ln, equation: true, ..Report::new(Outcome::NotFound(String::new())) };
        if sides.len() == 1 {
            let [x] = vars.as_slice() else { return Ok(None) };
            let (l, r) = &sides[0];
            // x = 3 のような行は、描いた縦の直線そのもの（解を出しても同じ）
            if (*l == Term::Sym(x.clone()) && !contains(r, x)) || (*r == Term::Sym(x.clone()) && !contains(l, x)) {
                return Ok(None);
            }
            // 文字 z の方程式は、複素数の解を全部出す（1 の累乗根など。文書 8 の CF0）
            if x == "z" {
                // |z+1|=2|z−2| は曲線。実数の解だけを並べない
                let [a, b] = chains[0].exprs.as_slice() else { return Ok(None) };
                if crate::equation::flat_view() && (crate::first_sight::plane_loci::planar(a) || crate::first_sight::plane_loci::planar(b)) {
                    let Some(latex) = crate::first_sight::plane_loci::locus(a, b) else { return Ok(None) };
                    rep.latex = latex;
                    rep.rules.push("z = x + yi と置いて、x と y の 2 次式に開いた");
                    rep.outcome = Outcome::Found(Term::List(Vec::new()));
                    return Ok(Some(rep));
                }
                if let Some(roots) = super::complex::solve_z(l, r, x, &budget)? {
                    rep.latex = super::complex::roots_latex(x, &roots, &st);
                    rep.rules.push("z の方程式の複素数の解を求め、元の式に入れて確かめた");
                    rep.outcome = Outcome::Found(Term::List(roots));
                    return Ok(Some(rep));
                }
            }
            // 書いた式の定義域（√x·√x・sin(arcsin x) は正規化で消える）。読めない所があれば、範囲を言う答えは出さない
            let mut domain = Vec::new();
            let read = chains[0].exprs.iter().try_for_each(|e| super::spans::needs_of_expr(e, x, &mut |e| if let Some(n) = &letter { c.with_letters(std::slice::from_ref(n), &[], e) } else { c.term(e) }, &mut domain));
            let mut s = solve_on(l, r, x, &domain, &budget)?;
            if s.all || !s.spans.is_empty() {
                read?;
            }
            let mut excluded: Vec<f64> = Vec::new();
            let (ls, rs) = source.split_once('=').unwrap_or((source, "0"));
            if source.matches('=').count() == 1 {
                // 元の式（正規化の前。(x − 1)²/(x − 1) は x = 1 で 0 で割る）を今の f64 の道で計算し、値が有限でない解は除く。
                // 値が 0 から離れていれば、厳密値の道の間違いなので捨てる
                if let (Ok(pl), Ok(pr)) = (crate::equation::compile_1var(ls, x, params), crate::equation::compile_1var(rs, x, params)) {
                    let at = |p: &crate::eval::Program, v: f64| {
                        let mut c = [num_complex::Complex64::new(0.0, 0.0)];
                        p.eval_batch(&[&[v]], &mut c);
                        c[0]
                    };
                    let mut keep = Vec::new();
                    let mut dropped: Vec<f64> = Vec::new();
                    for p in std::mem::take(&mut s.points) {
                        let Some(v) = approx(&p) else { keep.push(p); continue };
                        let (a, b) = (at(&pl, v), at(&pr, v));
                        if !(a.re.is_finite() && a.im.is_finite() && b.re.is_finite() && b.im.is_finite()) {
                            rep.rules.push("今の道で値が有限でない解を除いた");
                            dropped.push(v);
                            continue;
                        }
                        if (a - b).norm() > 1e-6 * (1.0 + a.norm().max(b.norm())) {
                            rep.outcome = Outcome::Rejected(format!("解 {v} を今の道で元の式に入れても 0 になりません"));
                            return Ok(Some(rep));
                        }
                        keep.push(p);
                    }
                    s.points = keep;
                    excluded = dropped;
                }
                if let Some(m) = missing_root(ls, rs, x, &s, &excluded, params) {
                    rep.outcome = Outcome::Rejected(format!("今の道で見つかった解 {m} が、厳密値の道の答えにありません"));
                    return Ok(Some(rep));
                }
            }
            if let Some(r) = &range {
                if r.name != *x || s.all || !s.spans.is_empty() || !r.clip(&mut s) {
                    return Ok(None);
                }
                if s.is_empty() {
                    rep.latex = "\\text{この範囲に実数の解はありません}".into();
                    rep.outcome = Outcome::Found(Term::List(Vec::new()));
                    return Ok(Some(rep));
                }
                rep.rules.push("範囲に入る解だけを残した");
            }
            rep.latex = solutions_latex(x, &s, &st);
            if s.is_empty() && matches!(x.as_str(), "x" | "t") {
                if let Some(t) = complex_latex(l, r, x, &budget, &st) {
                    rep.latex = t;
                    rep.rules.push("実数の解が無いので、複素数の解も求めた");
                }
            }
            rep.rules.push("方程式を解き、解を元の式に入れて確かめた");
            rep.outcome = Outcome::Found(Term::List(s.points.clone()));
            return Ok(Some(rep));
        }
        if range.is_some() {
            return Ok(None);
        }
        // 連立方程式の点（多項式。変数は 2 つか 3 つで、式と同じ数）
        if !(2..=3).contains(&vars.len()) || vars.len() != sides.len() {
            return Ok(None);
        }
        let exprs: Vec<crate::parser::Expr> = chains
            .iter()
            .map(|ch| crate::parser::Expr::Bin(crate::parser::BinOp::Sub, Box::new(ch.exprs[0].clone()), Box::new(ch.exprs[1].clone())))
            .collect();
        let refs: Vec<&str> = vars.iter().map(|s| s.as_str()).collect();
        let Some(points) = crate::groebner::solve_exact(&exprs, &refs, params, &budget) else {
            return Err(nf("連立方程式の点を厳密に求められません"));
        };
        // 照らし合わせ: 元の式に入れて 0、f64 の道の点の数と同じ
        for p in &points {
            for (l, r) in &sides {
                let mut h = add(vec![l.clone(), neg(r.clone())]);
                for (v, val) in vars.iter().zip(p) {
                    h = super::diff::subst(&h, v, val);
                }
                if ball::is_zero(&h, &mut Vec::new()) != Some(true) {
                    rep.outcome = Outcome::Rejected("連立方程式の点を元の式に入れても 0 になりません".into());
                    return Ok(Some(rep));
                }
            }
        }
        if let Some(f) = crate::groebner::solve(&exprs, &refs, params) {
            if f.len() != points.len() {
                rep.outcome = Outcome::Rejected(format!("点の数が今の道（{}）と違います（{}）", f.len(), points.len()));
                return Ok(Some(rep));
            }
        }
        let head = format!("\\left({}\\right)", vars.join(","));
        rep.latex = if points.is_empty() {
            "\\text{実数の解はありません}".into()
        } else {
            format!("{head}={}", points.iter().map(|p| latex::to_latex(&Term::Tuple(p.clone()), &st)).collect::<Vec<_>>().join(",\\ "))
        };
        rep.rules.push("連立方程式をグレブナー基底で解き、点を元の式に入れて確かめた");
        rep.outcome = Outcome::Found(Term::List(points.into_iter().map(Term::Tuple).collect()));
        Ok(Some(rep))
    });
    match r {
        Ok(Some(mut rep)) => {
            rep.work = used;
            Some(rep)
        }
        Ok(None) => None,
        Err(Stop::NotFound(s)) => Some(super::Report { work: used, equation: true, ..super::Report::new(Outcome::NotFound(s)) }),
        Err(Stop::NotExist(s)) => Some(super::Report { work: used, equation: true, ..super::Report::new(Outcome::NotExist(s)) }),
        Err(Stop::TimeUp) => Some(super::Report { work: used, equation: true, ..super::Report::new(Outcome::NotFound("時間切れ".into())) }),
    }
}
