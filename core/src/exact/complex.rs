//! 複素数の厳密な値（計画 `docs/plan-exact-areas.md` の CF0）。
//!
//! 正規化の関数（[`super::term::call`]・[`super::term::pow`]）が、表（SC0 の [`super::values`]）で決まらなかった複素数の数を
//! ここに回す。答えはいつも「実部 + 虚部 i」の形にする（計画の 2.6・`tools/exact/cases.py` の `fmt`）:
//! - 主値の対数 $\log z = \ln\lvert z\rvert + i\operatorname{Arg} z$、偏角 $\operatorname{Arg}(a + bi)$ は $\arctan\frac{b}{a}$（$\pm\pi$）
//! - 三角関数・双曲線関数 $\sin(a + bi) = \sin a\cosh b + i\cos a\sinh b$ など、$e^{a + bi} = e^a(\cos b + i\sin b)$
//! - 主値のべき $z^q = \lvert z\rvert^q e^{iq\operatorname{Arg} z}$（偏角が π の有理数倍のとき）、$\sqrt{a + bi}$ は半角の公式（$\lvert z\rvert$ が有理数のとき）、
//!   $\frac{1}{a + bi} = \frac{a - bi}{a^2 + b^2}$
//!
//! ほかに、極形式 [`polar`]（画面の「極形式」）と、文字 $z$ の方程式の複素数の解 [`solve_z`]（1 の累乗根など）

use super::num::{self, Int, Nat, Rat};
use super::poly::{self, Poly};
use super::term::{self, add, call, mul, neg, pow, Atom, Term};
use super::{ball, Budget, Stop};
use crate::functions::Func;

fn i() -> Term {
    Term::Atom(Atom::I)
}

/// 実部と虚部（虚部が 0 でない数だけ）
fn nonreal(t: &Term) -> Option<(Term, Term)> {
    if !t.is_number() || !term::has_i(t) {
        return None;
    }
    let (re, im) = term::re_im(t)?;
    (!im.is_zero()).then_some((re, im))
}

/// 実数の数の符号（0 は 0）
fn sign(t: &Term) -> Option<i32> {
    if t.is_zero() {
        return Some(0);
    }
    super::values::real_sign(t)
}

/// $\cosh b$・$\sinh b$（$b$ の符号を外に出す: $\cosh(-1) = \cosh 1$、$\sinh(-1) = -\sinh 1$）
fn cosh_sinh(b: &Term) -> Option<(Term, Term)> {
    let s = sign(b)?;
    let m = if s < 0 { neg(b.clone()) } else { b.clone() };
    let (c, sh) = (call(Func::Cosh, vec![m.clone()]), call(Func::Sinh, vec![m]));
    Some((c, if s < 0 { neg(sh) } else { sh }))
}

/// 関数の値（正規化の [`super::term::call`] が、表で決まらなかったときに呼ぶ）。複素数の数の引数だけ
pub(crate) fn call_value(f: Func, args: &[Term]) -> Option<Term> {
    let [z] = args else { return None };
    match f {
        Func::Arg => {
            // 表に無い角: Arg(a + bi) = arctan(b/a)（a > 0）、± π（a < 0）、±π/2（a = 0）
            let (re, im) = term::re_im(z)?;
            if !z.is_number() {
                return None;
            }
            let (sr, si) = (sign(&re)?, sign(&im)?);
            let at = || call(Func::Atan, vec![mul(vec![im.clone(), pow(re.clone(), Term::int(-1))])]);
            Some(match (sr, si) {
                (0, 0) => return None,
                (0, s) => mul(vec![Term::rat(s as i64, 2), Term::Atom(Atom::Pi)]),
                (1, _) => at(),
                (_, -1) => add(vec![at(), neg(Term::Atom(Atom::Pi))]),
                _ => add(vec![at(), Term::Atom(Atom::Pi)]),
            })
        }
        Func::Ln => {
            // 負の実数: ln(−x) = ln x + πi（有理数は表がする。−e など）
            if z.is_number() && !term::has_i(z) && super::values::real_sign(z) == Some(-1) {
                return Some(add(vec![call(Func::Ln, vec![neg(z.clone())]), mul(vec![Term::Atom(Atom::Pi), i()])]));
            }
            // 主値の対数 ln|z| + i Arg z
            nonreal(z)?;
            let m = call(Func::Abs, vec![z.clone()]);
            let a = call(Func::Arg, vec![z.clone()]);
            if has_fn(&m, Func::Abs) || has_fn(&a, Func::Arg) {
                return None;
            }
            Some(add(vec![call(Func::Ln, vec![m]), mul(vec![a, i()])]))
        }
        Func::Exp => {
            nonreal(z)?;
            Some(pow(Term::Atom(Atom::E), z.clone()))
        }
        // e^{a+bi} を含む数の実部・虚部・共役（表の re_im が e^{1+i} を実数と分からないとき）
        Func::Re | Func::Im | Func::Conj => {
            if !z.is_number() {
                return None;
            }
            let w = expand_exp(z);
            if w == *z {
                return None;
            }
            let (re, im) = term::re_im(&w)?;
            Some(match f {
                Func::Re => re,
                Func::Im => im,
                _ => add(vec![re, neg(mul(vec![im, i()]))]),
            })
        }
        Func::Sin | Func::Cos | Func::Sinh | Func::Cosh => {
            let (a, b) = nonreal(z)?;
            if f == Func::Sin || f == Func::Cos {
                // sin(a + bi) = sin a cosh b + i cos a sinh b、cos(a + bi) = cos a cosh b − i sin a sinh b
                let (ch, sh) = cosh_sinh(&b)?;
                let (s, c) = (call(Func::Sin, vec![a.clone()]), call(Func::Cos, vec![a]));
                Some(if f == Func::Sin {
                    add(vec![mul(vec![s, ch]), mul(vec![i(), c, sh])])
                } else {
                    add(vec![mul(vec![c, ch]), neg(mul(vec![i(), s, sh]))])
                })
            } else {
                // sinh(a + bi) = sinh a cos b + i cosh a sin b、cosh(a + bi) = cosh a cos b + i sinh a sin b
                let (ch, sh) = cosh_sinh(&a)?;
                let (s, c) = (call(Func::Sin, vec![b.clone()]), call(Func::Cos, vec![b]));
                Some(if f == Func::Sinh {
                    add(vec![mul(vec![sh, c]), mul(vec![i(), ch, s])])
                } else {
                    add(vec![mul(vec![ch, c]), mul(vec![i(), sh, s])])
                })
            }
        }
        // 純虚数だけ: tan(bi) = i tanh b、tanh(bi) = i tan b（実部があると分数の形が長くなるので、そのまま）
        Func::Tan | Func::Tanh => {
            let (a, b) = nonreal(z)?;
            if !a.is_zero() {
                return None;
            }
            Some(mul(vec![i(), call(if f == Func::Tan { Func::Tanh } else { Func::Tan }, vec![b])]))
        }
        _ => None,
    }
}

/// 数の中の $e^{a + bi}$（b が 0 でない実数）を $e^a(\cos b + i\sin b)$ に開く
pub(crate) fn expand_exp(t: &Term) -> Term {
    match t {
        Term::Pow(b, e) if **b == Term::Atom(Atom::E) => {
            let e2 = expand_exp(e);
            if let Some((re, im)) = nonreal(&e2) {
                let (c, s) = (call(Func::Cos, vec![im.clone()]), call(Func::Sin, vec![im]));
                return mul(vec![pow(Term::Atom(Atom::E), re), add(vec![c, mul(vec![i(), s])])]);
            }
            pow(Term::Atom(Atom::E), e2)
        }
        Term::Pow(b, e) => pow(expand_exp(b), expand_exp(e)),
        Term::Add(v) => add(v.iter().map(expand_exp).collect()),
        Term::Mul(v) => mul(v.iter().map(expand_exp).collect()),
        other => other.clone(),
    }
}

fn has_fn(t: &Term, f: Func) -> bool {
    match t {
        Term::Fn(g, v) => *g == f || v.iter().any(|a| has_fn(a, f)),
        Term::Add(v) | Term::Mul(v) | Term::Tuple(v) | Term::List(v) | Term::Matrix(_, _, v) => v.iter().any(|a| has_fn(a, f)),
        Term::Pow(a, b) => has_fn(a, f) || has_fn(b, f),
        _ => false,
    }
}

/// べき（正規化の [`super::term::pow`] が最初に呼ぶ）。複素数の数だけ: 実数でない底の整数の負のべき・有理数のべき。
/// $e^{a + bi}$ はそのまま（短い形。$\ln e^{4i} = 4 - 2\pi i$ の規則が使えるように）。実部・虚部を取るときだけ [`expand_exp`] で開く
pub(crate) fn power(b: &Term, e: &Term) -> Option<Term> {
    if *b == Term::Atom(Atom::I) {
        return None;
    }
    let q = e.as_rat()?;
    let (re, im) = nonreal(b)?;
    if let Some(k) = num::as_int(q) {
        // 負の整数のべき: 1/(a + bi) = (a − bi)/(a² + b²)。a² + b² は実数なので、実数の根号の有理化に任せる
        if num::sign(q) >= 0 {
            return None;
        }
        let k = i64::try_from(&k).ok().filter(|k| *k >= -64)?;
        let norm = add(vec![mul(vec![re.clone(), re.clone()]), mul(vec![im.clone(), im.clone()])]);
        let inv_norm = pow(norm, Term::int(-1));
        if matches!(&inv_norm, Term::Pow(..)) && !term::is_positive_number(&inv_norm) {
            return None;
        }
        let inv = mul(vec![add(vec![re, neg(mul(vec![im, i()]))]), inv_norm]);
        return Some(pow(inv, Term::int(-k)));
    }
    // 主値の有理数のべき
    let m = call(Func::Abs, vec![b.clone()]);
    let arg = call(Func::Arg, vec![b.clone()]);
    if let Some(s) = super::values::as_pi_multiple(&arg) {
        if has_fn(&m, Func::Abs) {
            return None;
        }
        return Some(mul(vec![pow(m, Term::Num(q.clone())), pow(Term::Atom(Atom::E), mul(vec![Term::Num(s * q), Term::Atom(Atom::Pi), i()]))]));
    }
    // √(a + bi) = √((|z| + a)/2) + i sgn(b) √((|z| − a)/2)（|z| が有理数のとき。3 + 4i → 2 + i）
    let half = Rat::from_parts(Int::ONE, Nat::from(2u8));
    if (*q == half || *q == -half.clone()) && m.as_rat().is_some() {
        let si = sign(&im)?;
        let h = Term::Num(half.clone());
        let x = pow(mul(vec![h.clone(), add(vec![m.clone(), re.clone()])]), Term::Num(half.clone()));
        let y = pow(mul(vec![h, add(vec![m, neg(re)])]), Term::Num(half));
        let root = add(vec![x, mul(vec![Term::int(si as i64), y, i()])]);
        return Some(if num::sign(q) < 0 { pow(root, Term::int(-1)) } else { root });
    }
    None
}

// ---------------------------------------------------------------- 極形式

/// 極形式 $r e^{i\theta}$ の (r, θ)（実数でない数で、偏角が π の有理数倍・r が根号までのとき）
pub fn polar(t: &Term) -> Option<(Term, Term)> {
    nonreal(t)?;
    let r = call(Func::Abs, vec![t.clone()]);
    let th = call(Func::Arg, vec![t.clone()]);
    if has_fn(&r, Func::Abs) || super::values::as_pi_multiple(&th).is_none() {
        return None;
    }
    Some((r, th))
}

/// 極形式の LaTeX（$\sqrt{2}e^{\frac{\pi}{4}i}$。偏角が負なら $e^{-\frac{\pi}{4}i}$）
pub fn polar_latex(t: &Term, st: &super::latex::Style) -> Option<String> {
    let (r, th) = polar(t)?;
    let s = super::values::as_pi_multiple(&th)?;
    let (neg_angle, s) = if num::sign(&s) < 0 { (true, -s) } else { (false, s) };
    let angle = super::latex::to_latex(&mul(vec![Term::Num(s), Term::Atom(Atom::Pi)]), st);
    let r_latex = if r.is_one() { String::new() } else { super::latex::to_latex(&r, st) };
    // 大きさが和（1 + √2）なら括弧
    let r_latex = if matches!(r, Term::Add(_)) { format!("\\left({r_latex}\\right)") } else { r_latex };
    // \pi の後にすぐ e を続けると、\pie という別の命令になる
    let gap = if r_latex.ends_with(|c: char| c.is_ascii_alphabetic()) { " " } else { "" };
    Some(format!("{r_latex}{gap}e^{{{}{angle}i}}", if neg_angle { "-" } else { "" }))
}

// ---------------------------------------------------------------- 多項式の複素数の根

/// 有理数の係数の多項式の、相異なる複素数の根の全部（因数ごとに: 1 次、$x^n - c$ を割る因数は累乗根の表、4 次までは根号）。
/// 表せない因数があれば None
pub fn poly_roots(p: &Poly, budget: &Budget) -> Result<Option<Vec<Term>>, Stop> {
    if p.deg() < 1 {
        return Ok(Some(Vec::new()));
    }
    let fac = poly::factor(p, budget);
    if !fac.complete {
        return Ok(None);
    }
    let mut out = Vec::new();
    for (f, _) in &fac.factors {
        if f.deg() == 1 {
            out.push(Term::Num(-f.0[0].clone() / f.0[1].clone()));
            continue;
        }
        if let Some(rs) = binomial_factor_roots(f) {
            out.extend(rs);
            continue;
        }
        match super::solve::irreducible_roots(f, budget)? {
            Some(rs) => out.extend(rs),
            None => return Ok(None),
        }
    }
    Ok(Some(out))
}

/// 既約な因数 f が $x^n - c$（n ≤ 60）を割るなら、その累乗根のうち f の根（$x^4 - x^2 + 1$ → $e^{\pm i\pi/6}$ など）
fn binomial_factor_roots(f: &Poly) -> Option<Vec<Term>> {
    let d = f.deg() as usize;
    let fm = f.monic();
    // x^n mod f を順に作り、定数になる最初の n
    let mut r = Poly::x().divrem(&fm).1;
    for n in 1..=60usize {
        if n > 1 {
            r = r.mul(&Poly::x()).divrem(&fm).1;
        }
        if r.deg() > 0 || n < d {
            continue;
        }
        let c = if r.is_zero() { return None } else { r.0[0].clone() };
        let roots = nth_roots(&Term::Num(c), n)?;
        let picked: Vec<Term> = roots
            .into_iter()
            .filter(|z| {
                let v = eval_poly(f, z);
                ball::value(&v, 128).map(|b| b.contains_zero()).unwrap_or(false)
            })
            .collect();
        return (picked.len() == d).then_some(picked);
    }
    None
}

fn eval_poly(f: &Poly, z: &Term) -> Term {
    add(f.0.iter().enumerate().map(|(k, c)| mul(vec![Term::Num(c.clone()), pow(z.clone(), Term::int(k as i64))])).collect())
}

/// $w$ の n 乗根の全部 $\lvert w\rvert^{1/n} e^{i(\operatorname{Arg} w + 2\pi k)/n}$（偏角が π の有理数倍のとき。n = 2 なら半角の公式も）
fn nth_roots(w: &Term, n: usize) -> Option<Vec<Term>> {
    if w.is_zero() || n == 0 {
        return None;
    }
    let m = call(Func::Abs, vec![w.clone()]);
    if has_fn(&m, Func::Abs) {
        return None;
    }
    let rm = pow(m, Term::rat(1, n as u64));
    let arg = call(Func::Arg, vec![w.clone()]);
    if let Some(s) = super::values::as_pi_multiple(&arg) {
        return Some(
            (0..n)
                .map(|k| {
                    let ang = (s.clone() + Rat::from(Int::from(2 * k as i64))) / Rat::from(Int::from(n as i64));
                    mul(vec![rm.clone(), pow(Term::Atom(Atom::E), mul(vec![Term::Num(ang), Term::Atom(Atom::Pi), i()]))])
                })
                .collect(),
        );
    }
    if n == 2 {
        let r = pow(w.clone(), Term::rat(1, 2));
        if !matches!(&r, Term::Pow(..)) {
            return Some(vec![r.clone(), neg(r)]);
        }
    }
    None
}

/// 文字 z の 1 変数の方程式 `lhs = rhs` の、複素数の解の全部（多項式・有理式。係数は複素数でもよい）。
/// 解は元の式に入れて差が 0 になることを確かめてある。解けなければ None
pub fn solve_z(lhs: &Term, rhs: &Term, z: &str, budget: &Budget) -> Result<Option<Vec<Term>>, Stop> {
    let h = add(vec![lhs.clone(), neg(rhs.clone())]);
    let roots = if let Some((n, d)) = poly::to_rational(&h, z) {
        if n.deg() < 1 {
            return Ok(None);
        }
        let Some(rs) = poly_roots(&n, budget)? else { return Ok(None) };
        // 分母の根（0 で割る点）は除く
        rs.into_iter()
            .filter(|r| ball::value(&eval_poly(&d, r), 128).map(|b| !b.contains_zero()).unwrap_or(false))
            .collect()
    } else {
        let Some(c) = super::solve::poly_in(&h, z) else { return Ok(None) };
        if !c.iter().all(Term::is_number) {
            return Ok(None);
        }
        let deg = c.iter().rposition(|t| !t.is_zero()).unwrap_or(0);
        if deg == 0 {
            return Ok(None);
        }
        let nonzero: Vec<usize> = (0..=deg).filter(|k| !c[*k].is_zero()).collect();
        if nonzero == [0, deg] || deg == 1 {
            // a zⁿ + b = 0: zⁿ = −b/a
            let w = mul(vec![neg(c[0].clone()), pow(c[deg].clone(), Term::int(-1))]);
            if w.is_zero() {
                vec![Term::zero()]
            } else {
                match nth_roots(&w, deg) {
                    Some(rs) => rs,
                    // 1 次なら、偏角が半端な −1 − 2i もそのまま根
                    None if deg == 1 => vec![super::commands::expand(&w)],
                    None => return Ok(None),
                }
            }
        } else if deg == 2 {
            // 2 次式の解の公式（判別式の主値の平方根）
            let disc = add(vec![mul(vec![c[1].clone(), c[1].clone()]), mul(vec![Term::int(-4), c[0].clone(), c[2].clone()])]);
            let sq = pow(disc, Term::rat(1, 2));
            if matches!(&sq, Term::Pow(_, e) if e.as_rat().is_some_and(|q| !q.is_zero())) && term::has_i(&sq) {
                return Ok(None);
            }
            let den = pow(mul(vec![Term::int(2), c[2].clone()]), Term::int(-1));
            [sq.clone(), neg(sq)].into_iter().map(|s| mul(vec![add(vec![neg(c[1].clone()), s]), den.clone()])).collect()
        } else {
            return Ok(None);
        }
    };
    let mut out: Vec<Term> = Vec::new();
    for r in roots_dedup(roots) {
        // 確かめ: 元の式に入れて 0
        let v = super::diff::subst_checked(&h, z, &r).map_err(|()| Stop::NotFound("解で 0 で割ります".into()))?;
        if ball::is_zero(&v, &mut Vec::new()) != Some(true) {
            return Ok(None);
        }
        out.push(r);
    }
    Ok(Some(out))
}

fn approx(t: &Term) -> (f64, f64) {
    ball::value(t, 64).map(|b| b.to_f64()).unwrap_or((f64::NAN, f64::NAN))
}

fn roots_dedup(v: Vec<Term>) -> Vec<Term> {
    let mut out: Vec<Term> = Vec::new();
    for t in v {
        let a = approx(&t);
        if !out.iter().any(|u| {
            let b = approx(u);
            (a.0 - b.0).hypot(a.1 - b.1) <= 1e-12 * (1.0 + a.0.hypot(a.1))
        }) {
            out.push(t);
        }
    }
    out
}

/// 複素数の解の並びの LaTeX: 実数の解（小さい順。±の組はまとめる）→ 共役の組 $a \pm bi$（偏角の小さい順）→ 残り（$\pm(\ldots)$ の組はまとめる）
pub fn roots_latex(z: &str, roots: &[Term], st: &super::latex::Style) -> String {
    let to = |t: &Term| super::latex::to_latex(t, st);
    let mut real: Vec<Term> = Vec::new();
    let mut other: Vec<(Term, Term, Term)> = Vec::new();
    for r in roots {
        match term::re_im(r) {
            Some((re, im)) if im.is_zero() => real.push(re),
            Some((re, im)) => other.push((r.clone(), re, im)),
            None => other.push((r.clone(), Term::zero(), Term::zero())),
        }
    }
    let mut parts: Vec<String> = Vec::new();
    if !real.is_empty() {
        real.sort_by(|a, b| approx(a).0.total_cmp(&approx(b).0));
        parts.push(super::solve::points_latex(&real, st));
    }
    // 共役の組
    let mut used = vec![false; other.len()];
    let mut pairs: Vec<(f64, String)> = Vec::new();
    for k in 0..other.len() {
        if used[k] {
            continue;
        }
        let (_, re, im) = &other[k];
        if im.is_zero() {
            continue;
        }
        let partner = (k + 1..other.len()).find(|&j| !used[j] && other[j].1 == *re && add(vec![other[j].2.clone(), im.clone()]).is_zero());
        if let Some(j) = partner {
            used[k] = true;
            used[j] = true;
            let pos = if sign(im) == Some(-1) { neg(im.clone()) } else { im.clone() };
            let b = to(&mul(vec![pos, i()]));
            let text = if re.is_zero() { format!("\\pm {b}") } else { format!("{}\\pm {b}", to(re)) };
            let (x, y) = approx(&other[k].0);
            pairs.push((y.abs().atan2(x), text));
        }
    }
    pairs.sort_by(|a, b| a.0.total_cmp(&b.0));
    parts.extend(pairs.into_iter().map(|p| p.1));
    // 残り: w と −w の組は ±(w)
    let rest: Vec<usize> = (0..other.len()).filter(|k| !used[*k]).collect();
    let mut done = vec![false; other.len()];
    for &k in &rest {
        if done[k] {
            continue;
        }
        done[k] = true;
        let w = &other[k].0;
        let partner = rest.iter().copied().find(|&j| !done[j] && add(vec![other[j].0.clone(), w.clone()]).is_zero());
        match partner {
            Some(j) => {
                done[j] = true;
                // 実部が正の方を中に書く
                let inner = if approx(w).0 >= 0.0 { w } else { &other[j].0 };
                parts.push(format!("\\pm\\left({}\\right)", to(inner)));
            }
            None => parts.push(to(w)),
        }
    }
    format!("{z}={}", parts.join(",\\ "))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn polar_of(t: Term) -> Option<String> {
        polar_latex(&t, &super::super::latex::Style::default())
    }

    #[test]
    fn polar_forms() {
        let i = Term::Atom(Atom::I);
        // 1 + i = √2 e^{πi/4}
        assert_eq!(polar_of(add(vec![Term::int(1), i.clone()])).as_deref(), Some(r"\sqrt{2}e^{\frac{\pi}{4}i}"));
        // 1 − √3 i = 2 e^{−πi/3}
        let s3 = pow(Term::int(3), Term::rat(1, 2));
        assert_eq!(polar_of(add(vec![Term::int(1), neg(mul(vec![s3, i.clone()]))])).as_deref(), Some(r"2e^{-\frac{\pi}{3}i}"));
        // −1 は実数なので出さない。3 + 4i は偏角が π の有理数倍でないので出さない
        assert_eq!(polar_of(Term::int(-1)), None);
        assert_eq!(polar_of(add(vec![Term::int(3), mul(vec![Term::int(4), i])])), None);
    }
}
