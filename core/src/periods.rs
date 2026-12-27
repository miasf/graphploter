//! 三角関数だけで書いた周期のある関係が、空間のどの点でも成り立たないことを、1 周期の中の区間の計算で示す。
//!
//! $\sin3x\cos3y+\sin3y\cos3z+\sin3z\cos3x=1.7$（左辺は $\pm1.5$ の間）は、表示範囲を箱に分けて調べると、周期の数だけ同じ仕事を
//! 繰り返して決まらない。どの座標も $\sin$・$\cos$ の中の 1 次式にだけ現れるなら、値は 1 周期の箱で全部出るので、そこだけを調べる。
//!
//! 箱ごとに、ふつうの区間の値と、中心の値 + 導関数の区間 × 幅（平均値の定理。極値の近くで、箱を半分にすると誤差が 1/4 になる）の
//! どちらかで 0 が除ければよい。半分に分け続けて全部の箱で除ければ空。途中で成り立つ点・符号の変わる点が見つかれば、すぐやめる。

use crate::diff::diff;
use crate::eval::{Params, Program};
use crate::functions::Func;
use crate::interval::{Interval, Range};
use crate::parser::{BinOp, Constant, Expr, Rel};
use std::f64::consts::TAU;

/// 調べる箱の数の上限（なめらかな 3 変数の式で 0.1 秒ほど）
const BOXES: usize = 60_000;

/// 1 次式の、座標ごとの係数。1 次式でなければ None
fn slopes(e: &Expr, coords: &[String], params: &Params) -> Option<Vec<f64>> {
    let constant = |e: &Expr| Program::compile_with(e, &[], params).ok().and_then(|p| match p.eval_interval(&[]) {
        Range::Known(i) if i.lo.is_finite() && i.hi.is_finite() => Some(0.5 * (i.lo + i.hi)),
        _ => None,
    });
    let uses = |e: &Expr| {
        let mut v = Vec::new();
        e.collect_vars(&mut v);
        v.iter().any(|v| coords.contains(v))
    };
    if !uses(e) {
        return constant(e).map(|_| vec![0.0; coords.len()]);
    }
    Some(match e {
        Expr::Var(v) => coords.iter().map(|c| f64::from(c == v)).collect(),
        Expr::Neg(a) => slopes(a, coords, params)?.into_iter().map(|v| -v).collect(),
        Expr::Bin(op @ (BinOp::Add | BinOp::Sub), a, b) => {
            let sign = if *op == BinOp::Add { 1.0 } else { -1.0 };
            slopes(a, coords, params)?.into_iter().zip(slopes(b, coords, params)?).map(|(a, b)| a + sign * b).collect()
        }
        Expr::Bin(BinOp::Mul, a, b) if !uses(a) => {
            let k = constant(a)?;
            slopes(b, coords, params)?.into_iter().map(|v| k * v).collect()
        }
        Expr::Bin(BinOp::Mul, a, b) if !uses(b) => {
            let k = constant(b)?;
            slopes(a, coords, params)?.into_iter().map(|v| k * v).collect()
        }
        Expr::Bin(BinOp::Div, a, b) if !uses(b) => {
            let k = constant(b)?;
            slopes(a, coords, params)?.into_iter().map(|v| v / k).collect()
        }
        _ => return None,
    })
}

/// 座標が sin・cos の中の 1 次式にだけ現れる、どこでもなめらかな式か。係数の組を `out` へ
fn waves(e: &Expr, coords: &[String], params: &Params, out: &mut Vec<Vec<f64>>) -> bool {
    match e {
        Expr::Num(v) => v.is_finite(),
        Expr::Const(c) => matches!(c, Constant::Pi | Constant::E),
        Expr::Var(v) => !coords.contains(v) && params.get(v).is_some_and(|c| c.im == 0.0 && c.re.is_finite()),
        Expr::Neg(a) => waves(a, coords, params, out),
        Expr::Bin(BinOp::Pow, a, k) => matches!(**k, Expr::Num(k) if k.fract() == 0.0 && (1.0..=16.0).contains(&k)) && waves(a, coords, params, out),
        // 割る式は、座標を含まないものだけ（0 で割る所をまたがない）
        Expr::Bin(BinOp::Div, a, b) => {
            let mut none = Vec::new();
            waves(a, coords, params, out) && waves(b, coords, params, &mut none) && none.is_empty()
        }
        Expr::Bin(BinOp::Add | BinOp::Sub | BinOp::Mul, a, b) => waves(a, coords, params, out) && waves(b, coords, params, out),
        Expr::Call(Func::Sin | Func::Cos, args) if args.len() == 1 => slopes(&args[0], coords, params).map(|s| out.push(s)).is_some(),
        Expr::Call(Func::Exp, args) if args.len() == 1 => waves(&args[0], coords, params, out),
        _ => false,
    }
}

/// 係数の列に共通の、1 周期の長さ。係数の比が小さい整数でなければ None
fn period(slopes: impl Iterator<Item = f64> + Clone) -> Option<f64> {
    let least = slopes.clone().map(f64::abs).filter(|v| *v > 0.0).fold(f64::INFINITY, f64::min);
    if !least.is_finite() {
        // 使っていない座標
        return Some(0.0);
    }
    (1..=12).map(|m| least / f64::from(m)).find(|g| {
        slopes.clone().all(|v| {
            let k = (v / g).round();
            k.abs() <= 64.0 && (v - k * g).abs() <= 1e-14 * v.abs()
        })
    }).map(|g| TAU / g)
}

/// 関係 `l rel r` が、どの点でも成り立たないと示せたか（示せなければ false）
pub(crate) fn nowhere(l: &Expr, rel: Rel, r: &Expr, coords: &[String], params: &Params) -> bool {
    let f = match rel {
        Rel::Eq | Rel::Le | Rel::Lt => Expr::Bin(BinOp::Sub, Box::new(l.clone()), Box::new(r.clone())),
        Rel::Ge | Rel::Gt => Expr::Bin(BinOp::Sub, Box::new(r.clone()), Box::new(l.clone())),
    };
    let mut forms = Vec::new();
    if !waves(&f, coords, params, &mut forms) || forms.iter().flatten().all(|v| *v == 0.0) {
        return false;
    }
    let Some(lengths) = (0..coords.len()).map(|k| period(forms.iter().map(|s| s[k]))).collect::<Option<Vec<f64>>>() else { return false };
    let vars: Vec<&str> = coords.iter().map(String::as_str).collect();
    let used: Vec<usize> = (0..coords.len()).filter(|&k| lengths[k] > 0.0).collect();
    let slope = |k: usize| diff(&f, vars[k]).ok().and_then(|d| Program::compile_with(&d, &vars, params).ok());
    let (Ok(value), Some(grad)) = (Program::compile_with(&f, &vars, params), used.iter().map(|&k| slope(k)).collect::<Option<Vec<_>>>()) else { return false };
    let known = |p: &Program, c: &[Interval]| match p.eval_interval(c) {
        Range::Known(i) => Some(i),
        Range::Unknown => None,
    };
    // 等式は 0 を含まなければ、不等式 f ≤ 0 は正なら、成り立たない
    let equal = rel == Rel::Eq;
    let clear = |lo: f64, hi: f64| lo > 1e-12 || equal && hi < -1e-12;
    let mut sign = 0.0;
    let mut left = vec![lengths.iter().map(|w| Interval::new(0.0, *w)).collect::<Vec<_>>()];
    let mut seen = 0;
    while let Some(c) = left.pop() {
        seen += 1;
        if seen > BOXES {
            return false;
        }
        let Some(plain) = known(&value, &c) else { return false };
        if clear(plain.lo, plain.hi) {
            continue;
        }
        let mid: Vec<Interval> = c.iter().map(|i| Interval::point(0.5 * (i.lo + i.hi))).collect();
        let Some(at) = known(&value, &mid) else { return false };
        // 成り立つ点・符号の変わる所がある
        if at.lo <= 0.0 && (!equal || at.hi >= 0.0) || equal && sign * at.lo < 0.0 {
            return false;
        }
        sign = at.lo;
        let mut spread = 0.0;
        for (g, &k) in grad.iter().zip(&used) {
            let Some(d) = known(g, &c) else { return false };
            spread += d.lo.abs().max(d.hi.abs()) * 0.5 * (c[k].hi - c[k].lo);
        }
        let spread = spread * (1.0 + 1e-12);
        if clear(at.lo - spread, at.hi + spread) {
            continue;
        }
        // 周期に比べて長い辺を半分に
        let Some(&k) = used.iter().max_by(|a, b| ((c[**a].hi - c[**a].lo) / lengths[**a]).total_cmp(&((c[**b].hi - c[**b].lo) / lengths[**b]))) else { return false };
        let half = mid[k].lo;
        let (mut a, mut b) = (c.clone(), c);
        a[k] = Interval::new(a[k].lo, half);
        b[k] = Interval::new(half, b[k].hi);
        left.push(a);
        left.push(b);
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    fn none(src: &str, names: &[&str]) -> bool {
        let params = Params::from([("a".to_string(), num_complex::Complex64::new(2.0, 0.0))]);
        let (at, rel, len) = [("<=", Rel::Le), (">=", Rel::Ge), ("=", Rel::Eq)].iter().find_map(|(s, r)| src.find(s).map(|k| (k, *r, s.len()))).unwrap();
        let read = |s: &str| crate::equation::constant_expression(s, &params).unwrap();
        nowhere(&read(&src[..at]), rel, &read(&src[at + len..]), &names.iter().map(|s| s.to_string()).collect::<Vec<_>>(), &params)
    }

    /// 真と偽を対で: 最大の少し上は空、少し下は空でない
    #[test]
    fn just_above_and_below_the_largest_value() {
        let g = "sin(3x)*cos(3y)+sin(3y)*cos(3z)+sin(3z)*cos(3x)";
        let xyz = ["x", "y", "z"];
        for (c, empty) in [("1.7", true), ("1.51", true), ("1.5", false), ("1.49", false), ("-1.7", true), ("-1.4", false)] {
            assert_eq!(none(&format!("{g}={c}"), &xyz), empty, "{c}");
        }
        assert!(none(&format!("{g}>=1.6"), &xyz) && !none(&format!("{g}<=1.6"), &xyz) && !none(&format!("{g}>=1.4"), &xyz));
        // 周期の違う座標・斜めの波・パラメータ
        assert!(none("sin(x)+cos(2x+y)+sin(a*y)=3.1", &xyz) && !none("sin(x)+cos(2x+y)+sin(a*y)=2", &xyz));
        assert!(none("sin(x+y+z+w)^2+cos(x-w)^2=2.01", &["x", "y", "z", "w"]));
        assert!(none("sin(0.1x)+sin(0.3y)*sin(0.2x)=2.5", &xyz));
    }

    /// 周期の無い式・比が整数でない周期・無い座標の外の文字は、何も言わない
    #[test]
    fn nothing_is_said_without_a_period() {
        for src in ["sin(x)+x^2=-3", "sin(x)+sin(sqrt(2)*x)=5", "sin(x*y)=2", "1/sin(x)=0", "sin(x)+b=9", "x=1"] {
            assert!(!none(src, &["x", "y", "z"]), "{src}");
        }
    }
}
