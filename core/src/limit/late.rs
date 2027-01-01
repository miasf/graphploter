//! 番号 4,096 より先で様子の変わる数列の極限。
//!
//! $\lim_{n\to\infty}\frac{\max(n,10^9)}n$ や $\lim_{n\to\infty}\arctan(n-10^7)$ の項は、番号 4,096 まででは 0・$-\frac\pi2$ に近づいて見える。
//! f64 の遠くの項が違う値を言うときだけ、高い精度で遠くの項を計算し、4 つの番号の値がそろえば、それを極限にする
//! （f64 の遠くの項だけでは決めない: $(n^2+1)-n^2$ は、$n\ge2^{27}$ で丸めのために 0 になる）。

use crate::eval::Params;
use crate::exact::{ball, convert::Converter};
use crate::parser::{BinOp, Expr};

/// f64 で様子を見る遠くの番号
const ROUGH: [f64; 3] = [1e12, 1e14, 2e15];
/// 高い精度で計算する遠くの番号 $10^k+c$（奇数も入れて、$(-1)^n$ の片方だけを見ない）。$\frac{n^2}{n^2+10^6n}$ のように遅く近づく列もそろう遠さまで
const FAR: [(f64, f64); 4] = [(15.0, 1.0), (18.0, 0.0), (22.0, 0.0), (24.0, 0.0)];

/// 番号 4,096 までの項から決めた極限 `near` が、遠くの項と合わないときの、遠くの項の値。合っている・決まらないなら None
pub(crate) fn value(near: f64, sample: &mut dyn FnMut(&[f64]) -> Result<Vec<f64>, String>, body: &Expr, var: &str, params: &Params) -> Option<f64> {
    // 手前の値が 0 なら、遠くの小さな値 $\frac{\lfloor n/10^7\rfloor}n\to10^{-7}$ も違うとみる
    let apart = |v: f64, w: f64| w.is_infinite() || (v - w).abs() > 1e-4 * (1.0 + w.abs()) || w == 0.0 && v.abs() > 1e-11;
    let rough = sample(&ROUGH).ok()?;
    if rough.iter().any(|v| !v.is_finite()) || !rough.iter().all(|v| apart(*v, near)) {
        return None;
    }
    let defs = crate::expand::current_defs();
    let (found, _) = crate::exact::with_work_limit(200_000, || {
        let mut out = Vec::new();
        for (k, c) in FAR {
            // 長い整数の字句は厳密に読めないので、べきの式で
            let bin = |op, a: Expr, b: Expr| Expr::Bin(op, Box::new(a), Box::new(b));
            let n = bin(BinOp::Add, bin(BinOp::Pow, Expr::Num(10.0), Expr::Num(k)), Expr::Num(c));
            let at = body.substitute(&|v: &str| (v == var).then(|| n.clone()));
            let t = Converter::new(&defs, params).term(&at).ok()?;
            if !t.is_number() || t.has_division_by_zero() {
                return None;
            }
            let b = ball::value(&t, 200).ok()?;
            if !b.is_real() {
                return None;
            }
            out.push(b.to_f64().0);
        }
        Some(out)
    });
    let found = found?;
    let last = *found.last()?;
    // ゆっくり近づく列（1/ln n など）は、遠くの 3 つの値がまだそろわない。奇数の番号は、手前なので緩く
    let within = |v: f64, tol: f64| (v - last).abs() <= tol * (1.0 + last.abs());
    let small = last.abs() < 1e-3 && !found.iter().all(|v| (v - last).abs() <= 1e-3 * last.abs());
    let settled = !small && within(found[0], 1e-4) && found.iter().skip(1).all(|v| within(*v, 1e-9));
    (settled && apart(last, near)).then_some(if last.abs() < 1e-12 { 0.0 } else { last })
}
