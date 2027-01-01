//! フーリエ級数の閉じた形 $\forall x\in(0,2\pi)\ \sum_{n=1}^\infty\frac{\sin nx}n=\frac{\pi-x}2$・
//! $\forall x\in[0,2\pi]\ \sum_{n=1}^\infty\frac{\cos nx}{n^2}=\frac{x^2}4-\frac{\pi x}2+\frac{\pi^2}6$。
//!
//! $0<u<2\pi$ で $\sum\frac{\cos nu}{n^{2m}}=\frac{(-1)^{m-1}(2\pi)^{2m}}{2(2m)!}B_{2m}\left(\frac u{2\pi}\right)$、
//! $\sum\frac{\sin nu}{n^{2m+1}}=\frac{(-1)^{m-1}(2\pi)^{2m+1}}{2(2m+1)!}B_{2m+1}\left(\frac u{2\pi}\right)$（$B$ はベルヌーイ多項式）。
//! $\sum\frac{\cos nu}n=-\ln\left(2\sin\frac u2\right)$（$0<u<2\pi$。$2\pi$ の倍数では発散する）。
//! $(-1)^n$ は $u$ を $\pi$ だけずらし、奇数の番号だけの和は $\frac12(S(u)-S(u+\pi))$ にする。
//! x の範囲で $u$ が $2\pi$ の倍数をまたぐ文は、またぐ点で分ける

use crate::diff::{add, div, mul, sub};
use crate::eval::Params;
use crate::functions::Func;
use crate::parser::{BinOp, Expr, Formula, SetE};

pub(super) const WHY: &str = "フーリエ級数の和を、1 周期の中の多項式（ベルヌーイ多項式）に直して比べました";

fn num(v: f64) -> Expr {
    Expr::Num(v)
}

fn pi() -> Expr {
    Expr::Const(crate::parser::Constant::Pi)
}

fn value(e: &Expr) -> Option<f64> {
    let mut out = [0.0];
    crate::eval::Program::compile(e, &[]).ok()?.eval_batch_real(&[], &mut out);
    out[0].is_finite().then_some(out[0])
}

/// $\sum_{n=1}^\infty\frac{\operatorname{trig}(nu)}{n^p}$ の 1 項: 係数・角・p・cos か・奇数の番号だけか・$(-1)^{n}$ か
struct Wave {
    scale: Expr,
    angle: Expr,
    power: u32,
    cosine: bool,
    odd: bool,
    turning: bool,
}

/// 式 `e` を $a+bn$ と見た a と b（b は n によらない）
fn linear(e: &Expr, n: &str) -> Option<(Expr, Expr)> {
    let at = |v: f64| crate::judge::induction::opened(&e.substitute(&|x| (x == n).then_some(num(v))));
    let (a, b) = (at(0.0), at(1.0));
    let slope = sub(b, a.clone());
    let mut free = Vec::new();
    e.collect_vars(&mut free);
    crate::discrete::letters::proved(e, &add(a.clone(), mul(slope.clone(), Expr::Var(n.into()))), &free, &[], &Params::new()).then_some((a, slope))
}

fn factors(e: &Expr, up: &mut Vec<Expr>, down: &mut Vec<Expr>) {
    match e {
        Expr::Bin(BinOp::Mul, a, b) => {
            factors(a, up, down);
            factors(b, up, down);
        }
        Expr::Bin(BinOp::Div, a, b) => {
            factors(a, up, down);
            factors(b, down, up);
        }
        Expr::Neg(a) => {
            up.push(num(-1.0));
            factors(a, up, down);
        }
        e => up.push(e.clone()),
    }
}

/// 番号 `n`、初めの番号 `first` の項
fn wave(body: &Expr, n: &str, first: f64) -> Option<Wave> {
    let (mut up, mut down) = (Vec::new(), Vec::new());
    factors(body, &mut up, &mut down);
    let (mut scale, mut trig, mut turning, mut sign) = (num(1.0), None, false, 1.0);
    for f in up {
        match &f {
            f if !f.uses_var(n) => scale = mul(scale, f.clone()),
            Expr::Call(g @ (Func::Sin | Func::Cos), a) if a.len() == 1 && trig.is_none() => trig = Some((*g == Func::Cos, a[0].clone())),
            // (-1)^n・(-1)^(n+1)
            Expr::Bin(BinOp::Pow, b, k) if value(b) == Some(-1.0) && !turning => {
                let at = |v: f64| value(&k.substitute(&|x| (x == n).then_some(num(v))));
                let (a, b) = (at(0.0)?, at(1.0)?);
                if a.fract() != 0.0 || (b - a).abs() != 1.0 {
                    return None;
                }
                turning = true;
                sign = if a.rem_euclid(2.0) == 0.0 { 1.0 } else { -1.0 };
            }
            _ => return None,
        }
    }
    let (cosine, angle) = trig?;
    let (rest, slope) = linear(&angle, n)?;
    // 分母 c(n)^p・c(2n+1)^p
    let (mut power, mut step) = (0u32, None::<(f64, f64)>);
    for f in down {
        if !f.uses_var(n) {
            scale = div(scale, f);
            continue;
        }
        let (base, p) = match &f {
            Expr::Bin(BinOp::Pow, b, k) => (&**b, value(k).filter(|k| k.fract() == 0.0 && (1.0..=8.0).contains(k))? as u32),
            b => (b, 1),
        };
        let at = |v: f64| value(&base.substitute(&|x| (x == n).then_some(num(v))));
        let (a, b) = (at(0.0)?, at(1.0)?);
        if at(4.0)? != a + 4.0 * (b - a) || step.is_some_and(|s| s != (a, b - a)) {
            return None;
        }
        step = Some((a, b - a));
        power += p;
    }
    let (a, d) = step?;
    let odd = match (a + d * first, d) {
        (1.0, 1.0) => false,
        (1.0, 2.0) => true,
        _ => return None,
    };
    // 角は (a+dn)u: 定数の部分は a·u、n の係数は d·u
    let u = div(slope, num(d));
    let mut free = Vec::new();
    angle.collect_vars(&mut free);
    free.retain(|v| v != n);
    if !crate::discrete::letters::proved(&rest, &mul(num(a), u.clone()), &free, &[], &Params::new()) {
        return None;
    }
    // (-1)^n は、奇数だけの和では番号 n の偶奇（(2n+1) の偶奇ではない）
    if odd && turning {
        return None;
    }
    // 番号を a+n にずらしたときの (-1)^n = (-1)^a(-1)^(a+n)
    let sign = if turning && a.rem_euclid(2.0) == 1.0 { -sign } else { sign };
    (power > 0 && (cosine == (power % 2 == 0) || power == 1)).then(|| Wave { scale: mul(num(sign), scale), angle: u, power, cosine, odd, turning })
}

/// ベルヌーイ多項式 $B_p(t)$ の係数（低い次数から）
fn bernoulli(p: u32) -> Vec<(i64, i64)> {
    const NUMBERS: [(i64, i64); 9] = [(1, 1), (-1, 2), (1, 6), (0, 1), (-1, 30), (0, 1), (1, 42), (0, 1), (-1, 30)];
    let choose = |n: i64, k: i64| (0..k).fold(1i64, |c, j| c * (n - j) / (j + 1));
    // t^k の係数は C(p,k) B_{p−k}
    (0..=p as i64).map(|k| (choose(p as i64, k) * NUMBERS[(p as i64 - k) as usize].0, NUMBERS[(p as i64 - k) as usize].1)).collect()
}

/// $2\pi k<u<2\pi(k+1)$ での $\sum\frac{\operatorname{trig}(nu)}{n^p}$
fn closed(u: &Expr, turns: f64, p: u32) -> Expr {
    let t = sub(div(u.clone(), mul(num(2.0), pi())), num(turns));
    let sum = bernoulli(p).into_iter().enumerate().fold(num(0.0), |s, (k, (a, b))| {
        let power = if k == 0 { num(1.0) } else { crate::diff::pow(t.clone(), num(k as f64)) };
        add(s, mul(div(num(a as f64), num(b as f64)), power))
    });
    let factorial: f64 = (1..=p).map(f64::from).product();
    // cos は m = p/2、sin は m = (p−1)/2 の (−1)^{m−1}（B_1 は負の符号: π−x の半分）
    let sign = if (p / 2) % 2 == 0 { -1.0 } else { 1.0 };
    mul(div(mul(num(sign), crate::diff::pow(mul(num(2.0), pi()), num(f64::from(p)))), num(2.0 * factorial)), sum)
}

/// $2\pi k<u<2\pi(k+1)$ での $\sum\frac{\cos nu}n=-\ln\left(2\sin\left(\frac u2-\pi k\right)\right)$
fn logarithm(u: &Expr, turns: f64) -> Expr {
    let half = div(u.clone(), num(2.0));
    let half = if turns == 0.0 { half } else { sub(half, mul(num(turns), pi())) };
    mul(num(-1.0), Expr::Call(Func::Ln, vec![mul(num(2.0), Expr::Call(Func::Sin, vec![half]))]))
}

/// 角 u が x の範囲で通る 2π の倍数（x の値）と、範囲の中での周期の番号
fn turns(u: &Expr, var: &str, lo: f64, hi: f64) -> Option<(f64, f64)> {
    // 端の値だけで範囲が決まるのは、x の 1 次式のときだけ
    linear(u, var)?;
    let at = |x: f64| value(&u.substitute(&|v| (v == var).then_some(num(x)))).map(|v| v / std::f64::consts::TAU);
    let (a, b) = (at(lo)?, at(hi)?);
    let (a, b) = (a.min(b), a.max(b));
    let near = |v: f64| if (v - v.round()).abs() < 1e-9 { v.round() } else { v };
    Some((near(a), near(b)))
}

pub(super) fn read(f: &Formula, _: &Params) -> Option<Formula> {
    // 係数の 1/6 を小数にしない
    crate::diff::exactly(|| {
        let Formula::Quant { exists: false, var, range, body } = f else { return None };
        let SetE::Interval { lo, hi, lo_open, hi_open } = range.as_deref()? else { return None };
        let part = |lo: &Expr, hi: &Expr, lo_open: bool, hi_open: bool| Formula::Quant {
            exists: false,
            var: var.clone(),
            range: Some(Box::new(SetE::Interval { lo: lo.clone(), hi: hi.clone(), lo_open, hi_open })),
            body: body.clone(),
        };
        // 周期の境目（x の値）で分ける。境目の点は、両側が閉じた範囲で見る（sin nu/n の和の跳ぶ点は、閉じた範囲では答えない）
        let (from, to) = (value(lo)?, value(hi)?);
        let cuts = borders(body, var, from, to);
        if let Some(new) = summed(f).filter(|_| cuts.is_empty()) {
            return Some(new);
        }
        if cuts.len() > 6 {
            return None;
        }
        let ends: Vec<Expr> = [lo.clone()].into_iter().chain(cuts).chain([hi.clone()]).collect();
        let last = ends.len() - 2;
        let all = ends.windows(2).enumerate().map(|(k, p)| summed(&part(&p[0], &p[1], k == 0 && *lo_open, k == last && *hi_open))).collect::<Option<Vec<_>>>();
        if let Some(all) = all {
            return Some(Formula::And(all));
        }
        // 跳びのある和は、境目を除いた範囲と、境目の点に
        let mut all = ends.windows(2).map(|p| summed(&part(&p[0], &p[1], true, true))).collect::<Option<Vec<_>>>()?;
        for (k, c) in ends.iter().enumerate() {
            if k == 0 && *lo_open || k == last + 1 && *hi_open {
                continue;
            }
            let Formula::Quant { body, .. } = summed(&part(c, c, false, false))? else { return None };
            all.push(super::fill(&body, var, c));
        }
        Some(Formula::And(all))
    })
}

/// 和の角 u（$(-1)^n$・奇数だけの和なら $u+\pi$ も）が $2\pi$ の倍数になる x（範囲の内側だけ、小さい順）
fn borders(body: &Formula, var: &str, from: f64, to: f64) -> Vec<Expr> {
    let found = std::cell::RefCell::new(Vec::<(f64, Expr)>::new());
    let _ = body.rewrite_exprs(&|e| {
        let _ = crate::judge::induction::opened(e).rewrite(&|x| {
            let Expr::Binder { op, var: n, args, body } = x else { return None };
            let first = args.first().and_then(value)?;
            let w = if op == "sum" { wave(body, n, first)? } else { return None };
            let mut angles = vec![];
            if !w.turning {
                angles.push(w.angle.clone());
            }
            if w.turning || w.odd {
                angles.push(add(w.angle.clone(), pi()));
            }
            for u in angles {
                let (a, b) = turns(&u, var, from, to)?;
                let (rest, slope) = linear(&u, var)?;
                for k in (a.ceil() as i64..=b.floor() as i64).take(8) {
                    let at = div(sub(mul(num(2.0 * k as f64), pi()), rest.clone()), slope.clone());
                    let v = value(&at)?;
                    let mut found = found.borrow_mut();
                    if v > from + 1e-9 && v < to - 1e-9 && !found.iter().any(|(o, _)| (o - v).abs() < 1e-9) {
                        found.push((v, at));
                    }
                }
            }
            None
        });
        None
    });
    let mut found = found.into_inner();
    found.sort_by(|a, b| a.0.total_cmp(&b.0));
    found.into_iter().map(|p| p.1).collect()
}

fn summed(f: &Formula) -> Option<Formula> {
    let Formula::Quant { exists: false, var, range, body } = f else { return None };
    let SetE::Interval { lo, hi, lo_open, hi_open } = range.as_deref()? else { return None };
    let (from, to) = (value(lo)?, value(hi)?);
    let hit = std::cell::Cell::new(false);
    let failed = std::cell::Cell::new(false);
    let out = body.rewrite_exprs(&|e| {
        Some(crate::judge::induction::opened(e).rewrite(&|x| {
            let Expr::Binder { op, var: n, args, body } = x else { return None };
            let [first, last] = args.as_slice() else { return None };
            if op != "sum" || last.infinity_sign() != Some(1) || !body.uses_var(var) {
                return None;
            }
            let new = value(first).and_then(|a| wave(body, n, a)).and_then(|w| {
                // 範囲の中で u/2π が k と k+1 の間にあるとき
                let piece = |u: &Expr| {
                    let (a, b) = turns(u, var, from, to)?;
                    let k = a.floor();
                    if w.power == 1 && a == b && a == k {
                        return (!w.cosine).then(|| num(0.0));
                    }
                    let edges = (a == k && !(*lo_open && *hi_open)) || (b == k + 1.0 && !(*lo_open && *hi_open));
                    // sin nu/n の和は、2π の倍数で 0 に跳ぶ
                    (b <= k + 1.0 && !(w.power == 1 && edges)).then(|| if w.power == 1 && w.cosine { logarithm(u, k) } else { closed(u, k, w.power) })
                };
                let half = add(w.angle.clone(), pi());
                let sum = match (w.odd, w.turning) {
                    (true, _) => div(sub(piece(&w.angle)?, piece(&half)?), num(2.0)),
                    (false, true) => piece(&half)?,
                    (false, false) => piece(&w.angle)?,
                };
                debug_assert!(w.cosine == (w.power % 2 == 0) || w.power == 1);
                Some(mul(w.scale, sum))
            });
            match new {
                Some(new) => {
                    hit.set(true);
                    Some(new)
                }
                None => {
                    failed.set(true);
                    None
                }
            }
        }))
    });
    (hit.get() && !failed.get()).then(|| Formula::Quant { exists: false, var: var.clone(), range: range.clone(), body: Box::new(out) })
}
