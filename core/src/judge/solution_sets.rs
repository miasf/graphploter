//! 1 変数の方程式の解を答える文 $\log_2x=3\Leftrightarrow x=8$・$\sqrt{x+2}=x\Leftrightarrow x=2$・
//! $\sin x=\frac12\Leftrightarrow\exists n\in\mathbb Z\ (x=\frac\pi6+2n\pi\lor x=\frac{5\pi}6+2n\pi)$。
//!
//! 両側の解の集合を、厳密に全部求めて比べる（方程式は [`crate::exact::solve`]。定義域の外の点は解でない）。一般解 $x=b+pn$（$n\in\mathbb Z$）は、
//! 周期の比が有理数なら、共通の周期の中の代表の点にして比べる。$\Rightarrow$ は、左の解の集合が右の集合に入るか。
//! どちらかの解を全部求められなければ答えない

use num_complex::Complex64;

use crate::eval::Params;
use crate::exact::ball;
use crate::exact::num::{as_int, Int, Rat};
use crate::exact::solve::{solve_on, Solutions};
use crate::exact::term::{add, div, mul, neg, Term};
use crate::exact::{convert::Converter, Budget};
use crate::parser::{Chain, Expr, Formula, Rel, SetE};

pub(super) const WHY: &str = "両側の解を、定義域も含めて全部求めて比べました";
/// 方程式 1 つを解く手間・共通の周期の中の代表の点の数の目安
const WORK: u64 = 400_000;
const SPREAD: i64 = 48;

/// 解の集合: 点と、一般解 $b+pn$（n は全部の整数）
#[derive(Clone, Default)]
struct Found {
    points: Vec<Term>,
    families: Vec<(Term, Term)>,
}

fn same(a: &Term, b: &Term) -> Option<bool> {
    let d = add(vec![a.clone(), neg(b.clone())]);
    let v = ball::value(&d, 64).ok().map(|v| v.to_f64());
    if v.is_some_and(|(re, im)| re.abs() > 1e-9 || im.abs() > 1e-9) {
        return Some(false);
    }
    ball::is_zero(&d, &mut Vec::new())
}

fn number(t: &Term) -> Option<f64> {
    let (re, im) = ball::value(t, 64).ok()?.to_f64();
    (im.abs() <= 1e-12 * (1.0 + re.abs())).then_some(re)
}

/// 比 a/b が分母の小さい分数なら、その分数（厳密に）
fn ratio(a: &Term, b: &Term) -> Option<Rat> {
    if let (Some(a), Some(b)) = (a.as_rat(), b.as_rat()) {
        return Some(a.clone() / b.clone());
    }
    let v = number(a)? / number(b)?;
    (1..=24).find_map(|d| {
        let n = (v * f64::from(d)).round();
        if (v * f64::from(d) - n).abs() > 1e-9 || n.abs() > 1e6 {
            return None;
        }
        let r = Rat::from(n as i64) / Rat::from(i64::from(d));
        same(a, &mul(vec![Term::Num(r.clone()), b.clone()])).filter(|s| *s).map(|_| r)
    })
}

/// 方程式 l = r の、実数の解の全部
fn equation(l: &Expr, r: &Expr, x: &str, params: &Params) -> Option<Found> {
    let defs = crate::expand::current_defs();
    let free = [x.to_string()];
    let mut c = Converter::new(&defs, params);
    let (a, b) = (c.with_letters(&free, &[], l).ok()?, c.with_letters(&free, &[], r).ok()?);
    if let Some(f) = twins(l, r, x, params) {
        return Some(f);
    }
    let mut domain = Vec::new();
    for e in [l, r] {
        crate::exact::spans::needs_of_expr(e, x, &mut |e| c.with_letters(&free, &[], e), &mut domain).ok()?;
    }
    // 小数のある式は、丸めた数かもしれない
    if c.decimal || c.rounded {
        return None;
    }
    let Solutions { points, families, all, spans } = solve_on(&a, &b, x, &domain, &Budget::new(WORK)).ok()?;
    if all || !spans.is_empty() || families.iter().any(|f| !f.2.is_all()) {
        return None;
    }
    // 定義域は、数で決まる点だけを受け入れる
    let mut kept = Vec::new();
    for p in points {
        let inside = domain.iter().map(|n| n.holds(x, &p)).collect::<Option<Vec<bool>>>()?;
        if inside.into_iter().all(|t| t) {
            kept.push(p);
        }
    }
    // 一般解のどの点でも分母が 0 でないことは、三角関数だけの分母（x について周期を持つ）なら、1 回り分の番号で確かめる
    for (b, p, _) in &families {
        for n in &domain {
            use crate::exact::spans::Need;
            if matches!(n, Need::Fold(_)) {
                continue;
            }
            if !matches!(n, Need::NonZero(t) if turning(t, x)) {
                return None;
            }
            for k in -24..24 {
                if !n.holds(x, &add(vec![b.clone(), mul(vec![Term::int(k), p.clone()])]))? {
                    return None;
                }
            }
        }
    }
    if !complete(l, r, x, &kept, &families.iter().map(|f| (f.0.clone(), f.1.clone())).collect::<Vec<_>>(), params) {
        return None;
    }
    Some(Found { points: kept, families: families.into_iter().map(|f| (f.0, f.1)).collect() })
}

/// x が、1 次式の sin・cos・tan の中だけにある式か
fn turning(t: &Term, x: &str) -> bool {
    use crate::functions::Func;
    let has = |t: &Term| crate::exact::solve::mentions(t, x);
    if !has(t) {
        return true;
    }
    match t {
        Term::Add(v) | Term::Mul(v) => v.iter().all(|t| turning(t, x)),
        Term::Pow(b, e) => !has(e) && turning(b, x),
        Term::Fn(Func::Sin | Func::Cos | Func::Tan, v) => v.iter().all(|a| {
            // 中身は x の 1 次式（傾きは分母の小さい分数）
            let at = |k: i64| crate::exact::diff::subst(a, x, &Term::int(k));
            let step = |a: i64, b: i64| add(vec![at(b), neg(at(a))]);
            same(&step(0, 1), &step(1, 2)) == Some(true) && same(&step(0, 1), &step(2, 3)) == Some(true) && ratio(&step(0, 1), &Term::int(1)).is_some_and(|r| *r.denominator() <= 12u8.into())
        }),
        _ => false,
    }
}

/// $\sin A=\sin B$・$\cos A=\cos B$・$\tan$ のない、x の 1 次式どうしの等式
fn twins(l: &Expr, r: &Expr, x: &str, params: &Params) -> Option<Found> {
    use crate::functions::Func;
    let (Expr::Call(f, a), Expr::Call(g, b)) = (l, r) else { return None };
    let ([a], [b]) = (a.as_slice(), b.as_slice()) else { return None };
    if f != g || !matches!(f, Func::Sin | Func::Cos) || !a.uses_var(x) || !b.uses_var(x) || !linear(a, x) || !linear(b, x) {
        return None;
    }
    let defs = crate::expand::current_defs();
    let mut c = Converter::new(&defs, params);
    // 傾きと切片
    let mut line = |e: &Expr| -> Option<(Term, Term)> {
        let mut at = |k: f64| c.term(&e.substitute(&|v| (v == x).then_some(Expr::Num(k)))).ok();
        let (p, q) = (at(0.0)?, at(1.0)?);
        Some((add(vec![q, neg(p.clone())]), p))
    };
    let ((m, p), (n, q)) = (line(a)?, line(b)?);
    if c.decimal {
        return None;
    }
    let pi = crate::exact::values::pi_times(Rat::ONE);
    let turn = crate::exact::values::pi_times(Rat::from(2));
    let mut out = Found::default();
    // A − B = 2nπ と、A + B = π + 2nπ（cos は 2nπ）
    for (slope, rest) in [(add(vec![m.clone(), neg(n.clone())]), add(vec![q.clone(), neg(p.clone())])), (add(vec![m, n]), add(vec![if *f == Func::Sin { pi } else { Term::int(0) }, neg(p), neg(q)]))] {
        if same(&slope, &Term::int(0))? {
            return None;
        }
        out.families.push((div(rest, slope.clone()), div(turn.clone(), slope)));
    }
    Some(out)
}

/// 数の計算で見つかる符号の変わり目が、どれも解の中にあるか（解き漏れの見張り）
fn complete(l: &Expr, r: &Expr, x: &str, points: &[Term], families: &[(Term, Term)], params: &Params) -> bool {
    let gap = Expr::Bin(crate::parser::BinOp::Sub, Box::new(l.clone()), Box::new(r.clone()));
    let Ok(p) = crate::expand::isolated(|| crate::expand::expand(&gap, params)).and_then(|e| crate::eval::Program::compile_with(&e, &[x], params)) else { return false };
    let Some(points) = points.iter().map(number).collect::<Option<Vec<f64>>>() else { return false };
    let Some(families) = families.iter().map(|(b, p)| Some((number(b)?, number(p)?))).collect::<Option<Vec<_>>>() else { return false };
    let known = |v: f64| points.iter().any(|p| (p - v).abs() < 0.021) || families.iter().any(|(b, p)| (((v - b) / p) - ((v - b) / p).round()).abs() * p.abs() < 0.021);
    const N: usize = 2001;
    let xs: Vec<f64> = (0..N).map(|k| -20.0 + 40.0 * k as f64 / (N - 1) as f64 + 1e-5).collect();
    let mut out = vec![Complex64::new(0.0, 0.0); N];
    p.eval_batch(&[&xs], &mut out);
    (1..N).all(|k| {
        let (a, b) = (out[k - 1], out[k]);
        let fine = a.im == 0.0 && b.im == 0.0 && a.re.is_finite() && b.re.is_finite() && a.re * b.re < 0.0 && a.re.abs().max(b.re.abs()) < 1.0;
        !fine || known(xs[k])
    })
}

/// 文の解の集合
fn found(f: &Formula, x: &str, params: &Params) -> Option<Found> {
    match f {
        Formula::Chain(Chain { exprs, rels, .. }) => {
            let ([l, r], [Rel::Eq]) = (exprs.as_slice(), rels.as_slice()) else { return None };
            if matches!(l, Expr::Var(v) if v == x) && !r.uses_var(x) {
                let defs = crate::expand::current_defs();
                let mut c = Converter::new(&defs, params);
                let t = c.term(r).ok()?;
                number(&t)?;
                return (!c.decimal).then(|| Found { points: vec![t], ..Found::default() });
            }
            equation(l, r, x, params)
        }
        Formula::In(Expr::Var(v), SetE::Finite(list)) if v == x => {
            let defs = crate::expand::current_defs();
            let mut c = Converter::new(&defs, params);
            let points = list.iter().map(|e| c.term(e).ok()).collect::<Option<Vec<_>>>()?;
            points.iter().map(number).collect::<Option<Vec<_>>>()?;
            Some(Found { points, ..Found::default() })
        }
        Formula::False => Some(Found::default()),
        Formula::Or(v) => v.iter().try_fold(Found::default(), |mut out, g| {
            let more = found(g, x, params)?;
            out.points.extend(more.points);
            out.families.extend(more.families);
            Some(out)
        }),
        // 1 つの解が有限個なら、残りを 1 点ずつ
        Formula::And(v) => {
            let (k, first) = v.iter().enumerate().find_map(|(k, g)| found(g, x, params).filter(|f| f.families.is_empty()).map(|f| (k, f)))?;
            let mut points = Vec::new();
            for p in first.points {
                let at = crate::parser::parse(&crate::forms::engine_text(&p)?).ok()?;
                let all = v.iter().enumerate().filter(|(j, _)| *j != k).map(|(_, g)| crate::belongs::holds(&super::fill(g, x, &at), params)).collect::<Option<Vec<bool>>>()?;
                if all.into_iter().all(|t| t) {
                    points.push(p);
                }
            }
            Some(Found { points, ..Found::default() })
        }
        Formula::Quant { exists: true, var, range, body } if matches!(range.as_deref(), Some(SetE::Numbers('ℤ'))) => general(body, x, var, params),
        _ => None,
    }
}

/// $x=b+pn$（n は整数）の「または」
fn general(f: &Formula, x: &str, n: &str, params: &Params) -> Option<Found> {
    match f {
        Formula::Or(v) => v.iter().try_fold(Found::default(), |mut out, g| {
            let more = general(g, x, n, params)?;
            out.points.extend(more.points);
            out.families.extend(more.families);
            Some(out)
        }),
        Formula::Chain(Chain { exprs, rels, .. }) => {
            let ([l, r], [Rel::Eq]) = (exprs.as_slice(), rels.as_slice()) else { return None };
            let line = match (l, r) {
                (Expr::Var(v), e) | (e, Expr::Var(v)) if v == x && !e.uses_var(x) => e,
                _ => return None,
            };
            let defs = crate::expand::current_defs();
            let mut c = Converter::new(&defs, params);
            let mut at = |k: f64| c.term(&line.substitute(&|v| (v == n).then_some(Expr::Num(k)))).ok();
            let (a, b, far) = (at(0.0)?, at(1.0)?, at(5.0)?);
            let step = add(vec![b, neg(a.clone())]);
            // n の 1 次式か（$(-1)^n\frac\pi6+n\pi$ は違う）
            let straight = [at(2.0)?, at(-1.0)?, at(-3.0)?, far].iter().zip([2, -1, -3, 5]).all(|(t, k)| same(t, &add(vec![a.clone(), mul(vec![Term::int(k), step.clone()])])) == Some(true)) && linear(line, n);
            if !straight {
                // $x=(-1)^n\frac\pi6+n\pi$: 偶数の番号と奇数の番号
                return alternating(line, n, params);
            }
            Some(if same(&step, &Term::int(0))? { Found { points: vec![a], ..Found::default() } } else { Found { points: Vec::new(), families: vec![(a, step)] } })
        }
        _ => None,
    }
}

/// 番号 n が、和と、n の無い式との積・商だけに入っているか
fn linear(e: &Expr, n: &str) -> bool {
    use crate::parser::BinOp::*;
    if !e.uses_var(n) {
        return true;
    }
    match e {
        Expr::Var(_) => true,
        Expr::Neg(a) => linear(a, n),
        Expr::Bin(Add | Sub, a, b) => linear(a, n) && linear(b, n),
        Expr::Bin(Mul, a, b) => !(a.uses_var(n) && b.uses_var(n)) && linear(a, n) && linear(b, n),
        Expr::Bin(Div, a, b) => !b.uses_var(n) && linear(a, n),
        _ => false,
    }
}

/// $(-1)^n$ のある一般解を、偶数の番号と奇数の番号に分ける
fn alternating(e: &Expr, n: &str, params: &Params) -> Option<Found> {
    let signs = |even: bool| {
        e.rewrite(&|x| match x {
            Expr::Bin(crate::parser::BinOp::Pow, b, k) if b.is_minus_one() && matches!(&**k, Expr::Var(v) if v == n) => Some(Expr::Num(if even { 1.0 } else { -1.0 })),
            _ => None,
        })
    };
    let mut out = Found::default();
    for even in [true, false] {
        let line = signs(even);
        if !linear(&line, n) {
            return None;
        }
        let defs = crate::expand::current_defs();
        let mut c = Converter::new(&defs, params);
        let mut at = |k: f64| c.term(&line.substitute(&|v| (v == n).then_some(Expr::Num(k)))).ok();
        let first = if even { 0.0 } else { 1.0 };
        let (a, b) = (at(first)?, at(first + 2.0)?);
        out.families.push((a.clone(), add(vec![b, neg(a)])));
    }
    Some(out)
}

/// 共通の周期と、その中の代表の点
fn spread(f: &Found, period: &Term) -> Option<Vec<Term>> {
    let mut out: Vec<Term> = Vec::new();
    for (b, p) in &f.families {
        let times = ratio(period, p)?;
        let times: i64 = as_int(&if times < Rat::ZERO { -times } else { times })?.try_into().ok().filter(|k| *k <= SPREAD)?;
        for k in 0..times {
            let at = add(vec![b.clone(), mul(vec![Term::int(k), p.clone()])]);
            if !out.iter().map(|o| apart(o, &at, period)).collect::<Option<Vec<_>>>()?.contains(&false) {
                out.push(at);
            }
        }
    }
    Some(out)
}

/// 周期 `p` で割った余りが違うか
fn apart(a: &Term, b: &Term, p: &Term) -> Option<bool> {
    let d = add(vec![a.clone(), neg(b.clone())]);
    let k = number(&d)? / number(p)?;
    if (k - k.round()).abs() > 1e-9 {
        return Some(true);
    }
    same(&d, &mul(vec![Term::int(k.round() as i64), p.clone()])).map(|s| !s)
}

/// 両方の一般解に共通の周期
fn common(all: &[&(Term, Term)]) -> Option<Term> {
    let first = all.first()?.1.clone();
    // どの周期 p_i = r_i p_1 の整数倍にもなる、最小の倍数
    let (mut n, mut d) = (Int::ONE, Int::ZERO);
    for (_, p) in all {
        let r = ratio(p, &first)?;
        let (a, b): (Int, Int) = (if *r.numerator() < Int::ZERO { -r.numerator().clone() } else { r.numerator().clone() }, r.denominator().clone().into());
        // lcm(a/b) = lcm(a)/gcd(b)
        let g = crate::exact::num::gcd(&n, &a);
        n = &n * &a / g;
        d = crate::exact::num::gcd(&d, &b);
    }
    Some(mul(vec![Term::Num(Rat::from(n) / Rat::from(d)), first]))
}

/// a のうち、b に無い点
fn missing(a: &Found, b: &Found) -> Option<Option<Term>> {
    let all: Vec<&(Term, Term)> = a.families.iter().chain(&b.families).collect();
    let period = if all.is_empty() { None } else { Some(common(&all)?) };
    let theirs = match &period {
        Some(p) => spread(b, p)?,
        None => Vec::new(),
    };
    for p in &a.points {
        let listed = b.points.iter().map(|q| same(p, q)).collect::<Option<Vec<_>>>()?.contains(&true);
        let inside = match &period {
            Some(t) => theirs.iter().map(|q| apart(p, q, t)).collect::<Option<Vec<_>>>()?.contains(&false),
            None => false,
        };
        if !listed && !inside {
            return Some(Some(p.clone()));
        }
    }
    if let Some(t) = &period {
        // 無限個の点は、有限個の点では尽くせない
        for p in spread(a, t)? {
            if !theirs.iter().map(|q| apart(&p, q, t)).collect::<Option<Vec<_>>>()?.contains(&false) {
                // b の点に無い番号の代表
                let free = (0..=b.points.len() as i64).find_map(|k| {
                    let at = add(vec![p.clone(), mul(vec![Term::int(k), t.clone()])]);
                    (!b.points.iter().map(|q| same(&at, q)).collect::<Option<Vec<_>>>()?.contains(&true)).then_some(at)
                })?;
                return Some(Some(free));
            }
        }
    }
    Some(None)
}

/// 文 $\forall x\ (A\Leftrightarrow B)$・$\forall x\ (A\Rightarrow B)$ の真偽と、反例の x
pub(super) fn decide(f: &Formula, params: &Params) -> Option<(bool, Vec<(String, String)>)> {
    let Formula::Quant { exists: false, var: x, range, body } = f else { return None };
    if !matches!(range.as_deref(), None | Some(SetE::Numbers('ℝ'))) || params.contains_key(x) {
        return None;
    }
    let (a, b, both) = match &**body {
        Formula::Iff(a, b) => (a, b, true),
        Formula::Implies(a, b) => (a, b, false),
        _ => return None,
    };
    let (p, q) = (found(a, x, params)?, found(b, x, params)?);
    let first = missing(&p, &q)?;
    let other = if first.is_some() || !both { first } else { missing(&q, &p)? };
    let shown = |t: &Term| {
        // 一般解の代表は、0 に近いもの
        crate::forms::shown(&div(t.clone(), Term::int(1)))
    };
    Some((other.is_none(), other.iter().map(|t| (x.clone(), shown(t))).collect()))
}
