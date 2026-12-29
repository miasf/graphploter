//! 無限級数の項が 0 に近づくか（検算 q11）。近づかない級数 $\sum(-i)^n$・$\sum\cos\frac{n\pi}2$ に、加速や外挿の作る「自然な値」を返さないため。
//! 数値の道で値の決まらなかった級数は、閉じた形（[`crate::exact::infinite_sum`]）の値で答える（$\sum\frac{\sin4n}n$ のように、とても遅く収束するもの）

use crate::eval::Params;
use crate::parser::Expr;
use num_complex::Complex64 as C;

/// 比べる 2 つの所の、初めの番号と項の数。0 に近づく項（$\frac1{\sqrt k}$・$\frac{\sin k}{\ln k}$）は、遠い側が必ず小さくなる
const NEAR: f64 = 1024.0;
const FAR: f64 = 1_048_576.0;
const WIDTH: usize = 4096;

/// 項の大きさ `size`（番号の並び → 絶対値）が、遠くでも小さくならなければ誤り
pub(super) fn check(size: &dyn Fn(&[f64]) -> Vec<f64>, a: i64) -> Result<(), String> {
    let window = |from: f64| size(&(0..WIDTH).map(|k| a as f64 + from + k as f64).collect::<Vec<_>>());
    let most = |v: &[f64]| v.iter().copied().fold(0.0, f64::max);
    let near = window(NEAR);
    if let Some(k) = near.iter().position(|v| !v.is_finite()) {
        // 大きくなり続けて f64 であふれた
        let before = if k > 0 { near[k - 1] } else { size(&(0..NEAR as usize).map(|k| (a + k as i64) as f64).collect::<Vec<_>>()).into_iter().take_while(|v| v.is_finite()).last().unwrap_or(0.0) };
        return if before > 1e290 { Err("Σ の項が限りなく大きくなるので発散します".into()) } else { Ok(()) };
    }
    let far = window(FAR);
    if far.iter().any(|v| !v.is_finite()) {
        return if most(&near) > 1e100 { Err("Σ の項が限りなく大きくなるので発散します".into()) } else { Ok(()) };
    }
    if most(&far) > 0.0 && most(&far) >= 0.98 * most(&near) {
        return Err("Σ の項が 0 に近づかないので発散します".into());
    }
    Ok(())
}

/// $\sum_{k\ge a}\frac{r^k}{k^s}$・$\sum\frac{\cos(ck+d)}{k^s}$（$\lvert r\rvert=1$、$s>0$）の値。多重対数 $\operatorname{Li}_s(r)$ で（$\sum\frac{\cos n}{\sqrt n}$ は、部分和がとても遅い）
fn on_the_circle(t: &crate::exact::term::Term, k: &str, a: i64) -> Option<C> {
    use crate::exact::infinite_sum::{linear_in, split_geometric};
    use crate::exact::{ball, term::Term};
    use crate::functions::Func;
    if !(1..=64).contains(&a) {
        return None;
    }
    let number = |t: &Term| ball::value(t, 64).ok().map(|b| b.to_f64()).map(|(x, y)| C::new(x, y)).filter(|v| v.re.is_finite() && v.im.is_finite());
    let (c, r, rest) = split_geometric(t, k);
    let (c, r) = (number(&c)?, number(&r)?);
    let mut power = None;
    let mut wave = None;
    for f in if let Term::Mul(v) = &rest { v.clone() } else { vec![rest.clone()] } {
        match &f {
            Term::Pow(b, e) if **b == Term::Sym(k.into()) && power.is_none() => power = Some(-number(e).filter(|e| e.im == 0.0)?.re),
            Term::Fn(g @ (Func::Sin | Func::Cos), v) if v.len() == 1 && wave.is_none() => {
                let (p, q) = linear_in(&v[0], k)?;
                wave = Some((*g == Func::Sin, number(&p).filter(|p| p.im == 0.0)?.re, number(&q).filter(|q| q.im == 0.0)?.re));
            }
            _ => return None,
        }
    }
    // とても小さい指数（k^{0.01}）は、項が 0 に近づくのを数で確かめられない。今までどおり、部分和のパネルと目安を出す（tests/convergence.rs）
    let s = power.filter(|s| *s > 0.05)?;
    let part = |r: C| -> Option<C> {
        if (r.norm() - 1.0).abs() > 1e-12 || (r - 1.0).norm() < 1e-6 {
            return None;
        }
        let head: C = (1..a).map(|m| r.powi(m as i32) / (m as f64).powf(s)).sum();
        Some(Func::Polylog.call(&[C::new(s, 0.0), r]) - head).filter(|v| v.re.is_finite() && v.im.is_finite())
    };
    let flat = c.im == 0.0 && r.im == 0.0;
    let v = c * match wave {
        None => part(r)?,
        // cos u = (e^{iu} + e^{−iu})/2、sin u = (e^{iu} − e^{−iu})/2i
        Some((sine, p, q)) => {
            let (up, down) = (part(r * C::from_polar(1.0, p))? * C::from_polar(1.0, q), part(r * C::from_polar(1.0, -p))? * C::from_polar(1.0, -q));
            if sine { (up - down) / C::new(0.0, 2.0) } else { (up + down) / 2.0 }
        }
    };
    // 項が実数なら、虚部は計算の誤差
    Some(if flat { C::new(v.re, 0.0) } else { v })
}

/// 展開した項の式 `g`（番号 `var`、始まり `a`）の級数の、閉じた形の値
pub(super) fn closed(g: &Expr, var: &str, a: i64, params: &Params) -> Option<Expr> {
    use crate::exact::{ball, convert::Converter, infinite_sum::infinite_sum, term::Term, with_work_limit};
    let defs = super::current_defs();
    let (value, _) = with_work_limit(400_000, || {
        let t = Converter::new(&defs, params).term_with(vec![(var.to_string(), Term::Sym(var.to_string()))], g).ok()?;
        let whole = |s: Term| {
            let (re, im) = ball::value(&s, 80).ok()?.to_f64();
            (re.is_finite() && im.is_finite()).then(|| C::new(re, im))
        };
        infinite_sum(&t, var, &a.into()).ok().filter(Term::is_number).and_then(whole).or_else(|| on_the_circle(&t, var, a))
    });
    let v = value?;
    Some(if v.im == 0.0 { Expr::Num(v.re) } else { super::complex_constant(v) })
}
