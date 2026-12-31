//! 端の動く積分の導関数のある文 $\forall x\ \frac d{dx}\int_a^xg(t)\,dt=g(x)$（微積分学の基本定理）を、積分の無い文に。
//!
//! $E(x)=\int_0^xe^{-t^2}dt$ と決めた行の $E'(x)$ も同じ。開くのは、中身と端がどこでも滑らかと形から分かる積分だけ
//! （$\int_0^x\frac{dt}t$ のように、値の無い積分の微分を開くと、偽の「真」になる）。開き方は [`crate::views::leibniz`]。
//! $E(-x)=-E(x)$ のような積分どうしの等式は、[`super::signs`] が、差の導関数と 1 点の値から決める。

use crate::eval::Params;
use crate::functions::Func;
use crate::parser::{BinOp, Expr, Formula, SetE};
use crate::views::leibniz;

pub(super) const WHY: &str = "端の動く積分の導関数を、微積分学の基本定理（端での中身の値）で開いて比べました";

pub(super) fn opened(f: &Formula, params: &Params) -> Option<Formula> {
    let (hit, refused) = (std::cell::Cell::new(false), std::cell::Cell::new(false));
    // ∀ の文字の範囲
    let (mut ranges, mut at) = (Vec::new(), f);
    while let Formula::Quant { exists: false, var, range, body } = at {
        ranges.push((var.as_str(), range.as_deref()));
        at = body;
    }
    let range = |v: &str| ranges.iter().rev().find(|r| r.0 == v).and_then(|r| r.1);
    let g = f.rewrite_exprs(&|e| {
        // 開く積分が、どれも滑らかか
        let _ = e.rewrite(&|n| {
            let (v, inside, order, range) = match n {
                Expr::Binder { op, var, body, .. } if op == "diff" => (var.clone(), leibniz::inlined(body, 0), 1, range(var)),
                Expr::Apply { name, primes, args } if *primes > 0 => {
                    let own = match &args[..] {
                        [Expr::Var(w)] => range(w),
                        _ => None,
                    };
                    leibniz::defined(name).map(|(v, b)| (v, leibniz::inlined(&b, 0), usize::from(*primes), own))?
                }
                _ => return None,
            };
            if leibniz::integral(&inside) && !leibniz::laid(&inside, params).is_some_and(|g| super::monotone::smooth(&g, &v, range, params)) {
                refused.set(true);
            }
            // 折れる中身の積分は、1 回だけ微分できる
            let _ = inside.rewrite(&|x| {
                refused.set(refused.get() || order > 1 && matches!(x, Expr::Call(Func::Abs, _)));
                None
            });
            None
        });
        let new = leibniz::opened(e, params).filter(|_| !refused.get())?;
        hit.set(true);
        Some(new)
    });
    (hit.get() && !refused.get()).then_some(g)
}

/// 式の値（文字は `at` のとおり）
pub(super) fn value(e: &Expr, at: &[(&str, f64)], params: &Params) -> Option<f64> {
    let put = e.substitute(&|n| at.iter().find(|a| a.0 == n).map(|a| Expr::Num(a.1)));
    let open = crate::expand::expand(&put, params).ok()?;
    let program = crate::eval::Program::compile_with(&open, &[], params).ok()?;
    let mut out = [num_complex::Complex64::new(0.0, 0.0)];
    program.eval_batch(&[], &mut out);
    (out[0].re.is_finite() && out[0].im == 0.0).then_some(out[0].re)
}

/// 積分の数倍だけの式なら、その積分
fn alone(e: &Expr) -> Option<&Expr> {
    match e {
        Expr::Binder { op, .. } if op == "int" => Some(e),
        Expr::Neg(a) => alone(a),
        Expr::Bin(BinOp::Mul, c, a) if matches!(**c, Expr::Num(c) if c != 0.0) => alone(a),
        Expr::Bin(BinOp::Div, a, c) if matches!(**c, Expr::Num(c) if c != 0.0) => alone(a),
        _ => None,
    }
}

/// 中身の跳ぶ積分 $\int_0^x\lfloor t\rfloor dt$ の導関数のある ∀ の文: 跳ぶ点では導関数が無い。
/// その点が見つかれば反例、見つからなければ `Some(None)`（真とは言わない）。当たらない文は None
pub(super) fn broken(f: &Formula, params: &Params) -> Option<Option<(String, String)>> {
    let Formula::Quant { exists: false, var, range, body } = f else { return None };
    let hits = std::cell::RefCell::new(Vec::new());
    let _ = body.rewrite_exprs(&|e| {
        let _ = e.rewrite(&|n| {
            let inside = match n {
                Expr::Binder { op, var: v, body, .. } if op == "diff" && v == var => leibniz::inlined(body, 0),
                Expr::Apply { name, primes, args } if *primes > 0 && args.len() == 1 => {
                    let (v, b) = leibniz::defined(name)?;
                    leibniz::inlined(&b, 0).substitute(&|n| (n == v).then(|| args[0].clone()))
                }
                _ => return None,
            };
            let jumps = std::cell::Cell::new(false);
            let _ = inside.rewrite(&|n| {
                if let Expr::Binder { op, args, body, .. } = n {
                    jumps.set(jumps.get() || op == "int" && args.iter().any(|a| a.uses_var(var)) && !leibniz::smooth(body, params));
                }
                None
            });
            if jumps.get() {
                hits.borrow_mut().push(inside);
            }
            None
        });
        None
    });
    let hits = hits.into_inner();
    let [whole] = hits.as_slice() else { return (!hits.is_empty()).then_some(None) };
    let point = || -> Option<(String, String)> {
        let Expr::Binder { var: t, args, body, .. } = alone(whole)? else { return None };
        // 端が両方動けば、2 つの跳びが打ち消し合うかもしれない
        let mut moving = args.iter().filter(|a| a.uses_var(var));
        let (end, None) = (moving.next()?, moving.next()) else { return None };
        if body.uses_var(var) {
            return None;
        }
        let (lo, hi) = match range.as_deref() {
            None | Some(SetE::Numbers('ℝ')) => (f64::NEG_INFINITY, f64::INFINITY),
            Some(SetE::Interval { lo, hi, .. }) => {
                let far = |e: &Expr| e.infinity_sign().map(|s| f64::from(s) * f64::INFINITY).or_else(|| value(e, &[], params));
                (far(lo)?, far(hi)?)
            }
            _ => return None,
        };
        // 0 に近い点から
        let at = (0..=16).map(|k| f64::from((k + 1) / 2) * if k % 2 == 0 { -0.5 } else { 0.5 }).filter(|x| lo < *x && *x < hi);
        for x in at {
            let Some(b) = value(end, &[(var, x)], params) else { continue };
            let moved = [-1e-4, 1e-4].iter().all(|h| value(end, &[(var, x + h)], params).is_some_and(|c| (c - b).abs() > 1e-6));
            let gap = |h: f64| Some((value(body, &[(t, b + h)], params)? - value(body, &[(t, b - h)], params)?).abs());
            // 連続で急な所とは、幅を狭めても差が縮まないことで見分ける
            if moved && matches!((gap(1e-5), gap(1e-8)), (Some(p), Some(q)) if p > 1e-2 && (p - q).abs() < 1e-3 * p) {
                return Some((var.clone(), format!("= {}", if x == 0.0 { 0.0 } else { x })));
            }
        }
        None
    };
    Some(point())
}
