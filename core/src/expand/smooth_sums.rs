//! 滑らかな項の、項の多い和 $\sum_{k=1}^{10^{12}}\frac1{k^2}$・$\frac1n\sum_{k=1}^n\sin\frac kn$（$n=10^9$）の値。1 項ずつ足さずに、
//! 番号の範囲を区間に分け、区間ごとにオイラー・マクローリンの公式（積分はガウス・ルジャンドルの 16 点）で出す。
//!
//! 区間の幅は当て推量で決めない。区間の中央を中心とする、幅の 2.5 倍の**複素数の円板**の上で、項が正則で、中央の値からのずれが `off` を
//! 超えないことを式の形から確かめ（[`Jet`]。極・分岐点が円板に入れば失敗）、求積と公式の打ち切りの誤差をコーシーの評価で押さえる。
//! 確かめられない区間（$k=0$ の近く・極の近く）は、そこだけ 1 項ずつ足す。振動の速い項 $\sin k$・誤差の大きい和は受けず、今までどおり足す。

use crate::accurate::Sum;
use crate::eval::Params;
use crate::functions::Func;
use crate::parser::{BinOp, Constant, Expr};

/// 円板の半径 ÷ 区間の半分の幅
const WIDE: f64 = 2.5;
/// 1 回の四則の丸め（初等関数の分も見込む）
const ROUND: f64 = 2.3e-16;
/// いちばん短い区間の半分の幅
const NARROW: i64 = 1000;
/// 1 項ずつ足してよい項の数
const BY_HAND: i64 = 1 << 18;

/// 区間の中央での項の値とテイラー係数（3 次まで）・円板の上での値のずれの上限・中央の値の丸めの上限
#[derive(Clone, Copy)]
struct Jet {
    t: [f64; 4],
    off: f64,
    err: f64,
}

impl Jet {
    fn number(v: f64) -> Jet {
        // 倍精度で書ける整数は、丸めていない
        let whole = v.fract() == 0.0 && v.abs() <= 9_007_199_254_740_992.0;
        Jet { t: [v, 0.0, 0.0, 0.0], off: 0.0, err: if whole { 0.0 } else { v.abs() * ROUND * 0.5 } }
    }

    fn add(self, o: Jet) -> Jet {
        let t = std::array::from_fn(|i| self.t[i] + o.t[i]);
        Jet { t, off: self.off + o.off, err: self.err + o.err + ROUND * t[0].abs() }
    }

    fn times(self, c: f64) -> Jet {
        Jet { t: self.t.map(|v| v * c), off: self.off * c.abs(), err: self.err * c.abs() }
    }

    fn mul(self, o: Jet) -> Jet {
        let t: [f64; 4] = std::array::from_fn(|i| (0..=i).map(|j| self.t[j] * o.t[i - j]).sum());
        let (a, b) = (self.t[0].abs(), o.t[0].abs());
        Jet { t, off: a * o.off + b * self.off + self.off * o.off, err: a * o.err + b * self.err + ROUND * t[0].abs() }
    }

    /// 1 変数の関数 `f` を重ねる: `d` は中央での $f,f',\frac{f''}2,\frac{f'''}6$、`off` は円板の上でのずれ
    fn through(self, d: [f64; 4], off: f64) -> Jet {
        let [_, a, b, c] = self.t;
        let t = [d[0], d[1] * a, d[1] * b + d[2] * a * a, d[1] * c + 2.0 * d[2] * a * b + d[3] * a * a * a];
        Jet { t, off, err: d[1].abs() * self.err + ROUND * d[0].abs() }
    }

    /// 円板の上で 0 にならないか
    fn away(self) -> Option<f64> {
        let v = self.t[0];
        (v.abs() > self.off * 1.000_001 && v != 0.0).then_some(v)
    }

    fn recip(self) -> Option<Jet> {
        let v = self.away()?;
        let r = 1.0 / v;
        Some(self.through([r, -r * r, r * r * r, -r * r * r * r], self.off / (v.abs() * (v.abs() - self.off))))
    }

    /// 正の値の対数（円板の像が 0 を含まないので、主値が正則）
    fn ln(self) -> Option<Jet> {
        let v = self.away().filter(|v| *v > 0.0)?;
        let r = 1.0 / v;
        Some(self.through([v.ln(), r, -r * r / 2.0, r * r * r / 3.0], -(-self.off / v).ln_1p()))
    }

    fn exp(self) -> Option<Jet> {
        (self.off <= 4.0).then(|| {
            let v = self.t[0].exp();
            self.through([v, v, v / 2.0, v / 6.0], v * self.off.exp_m1())
        })
    }

    fn wave(self, sine: bool) -> Option<Jet> {
        (self.off <= 4.0).then(|| {
            let (s, c) = self.t[0].sin_cos();
            let (v, d) = if sine { (s, c) } else { (c, -s) };
            self.through([v, d, -v / 2.0, -d / 6.0], self.off.exp_m1())
        })
    }

    fn power(self, s: f64) -> Option<Jet> {
        if s.fract() == 0.0 && (0.0..=64.0).contains(&s) {
            return Some((0..s as u32).fold(Jet::number(1.0), |p, _| p.mul(self)));
        }
        if s.fract() == 0.0 && (-64.0..0.0).contains(&s) {
            return self.power(-s)?.recip();
        }
        let v = self.away().filter(|v| *v > 0.0)?;
        let p = v.powf(s);
        let spread = s.abs() * -(-self.off / v).ln_1p();
        let d = [p, s * p / v, s * (s - 1.0) / 2.0 * p / (v * v), s * (s - 1.0) * (s - 2.0) / 6.0 * p / (v * v * v)];
        (spread <= 40.0).then(|| self.through(d, p * spread.exp_m1()))
    }
}

/// 番号 `var` が `at`、円板の半径が `reach` のときの項
fn jet(e: &Expr, var: &str, params: &Params, at: f64, reach: f64) -> Option<Jet> {
    let go = |e: &Expr| jet(e, var, params, at, reach);
    Some(match e {
        Expr::Num(v) if v.is_finite() => Jet::number(*v),
        Expr::Const(Constant::Pi) => Jet::number(std::f64::consts::PI),
        Expr::Const(Constant::E) => Jet::number(std::f64::consts::E),
        Expr::Var(n) if n == var => Jet { t: [at, 1.0, 0.0, 0.0], off: reach, err: 0.0 },
        Expr::Var(n) => Jet::number(params.get(n).filter(|v| v.im == 0.0 && v.re.is_finite())?.re),
        Expr::Neg(a) => go(a)?.times(-1.0),
        Expr::Bin(op, a, b) => match op {
            BinOp::Add => go(a)?.add(go(b)?),
            BinOp::Sub => go(a)?.add(go(b)?.times(-1.0)),
            BinOp::Mul => go(a)?.mul(go(b)?),
            BinOp::Div => go(a)?.mul(go(b)?.recip()?),
            BinOp::Pow if !b.uses_var(var) => go(a)?.power(go(b)?.t[0])?,
            BinOp::Pow if matches!(**a, Expr::Const(Constant::E)) => go(b)?.exp()?,
            BinOp::Pow => go(a)?.ln()?.mul(go(b)?).exp()?,
        },
        Expr::Call(f, args) => {
            let [a] = args.as_slice() else { return None };
            let a = go(a)?;
            match f {
                Func::Sqrt => a.power(0.5)?,
                Func::Ln => a.ln()?,
                Func::Exp => a.exp()?,
                Func::Sin => a.wave(true)?,
                Func::Cos => a.wave(false)?,
                _ => return None,
            }
        }
        _ => return None,
    })
}

/// $\sum_{k=a}^b$ `body` の値。誤差を $10^{-13}$（相対）より小さくできると確かめられなければ None
pub(super) fn total(body: &Expr, var: &str, params: &Params, (a, b): (i64, i64)) -> Option<f64> {
    if [a, b].iter().any(|v| v.unsigned_abs() > 1 << 53) {
        return None;
    }
    let at = |k: f64, reach: f64| jet(body, var, params, k, reach).filter(|j| j.t.iter().all(|v| v.is_finite()) && j.err.is_finite());
    let (nodes, weights) = super::gauss_legendre(16);
    // 円板に入る、焦点が区間の端の楕円の、半軸の和
    let ellipse = WIDE + (WIDE * WIDE - 1.0).sqrt();
    let (mut sum, mut size, mut err) = (Sum::default(), 0.0f64, 0.0f64);
    let (mut k, mut half, mut by_hand) = (a, NARROW, 0);
    while k <= b {
        // [lo, hi) の和: ∫ + (f(lo) − f(hi))/2 + (f'(hi) − f'(lo))/12 − (f'''(hi) − f'''(lo))/720
        let panel = |half: i64| -> Option<(f64, f64, f64)> {
            let (lo, h) = (k as f64, half as f64);
            let whole = at(lo + h, WIDE * h)?;
            let most = whole.t[0].abs() + whole.off;
            let mut rounding = 0.0f64;
            let mut inside = Sum::default();
            for (x, w) in nodes.iter().zip(&weights) {
                let j = at(lo + h + h * x, 0.0)?;
                rounding = rounding.max(j.err);
                inside.add(w * h * j.t[0]);
            }
            let (p, q) = (at(lo, 0.0)?, at(lo + 2.0 * h, 0.0)?);
            let edge = (p.t[0] - q.t[0]) / 2.0 + (q.t[1] - p.t[1]) / 12.0 - (q.t[3] - p.t[3]) / 120.0;
            let quadrature = 64.0 / 15.0 * h * most * ellipse.powi(-32) / (1.0 - ellipse.powi(-2));
            // 剰余 ≤ 2ζ(5)/(2π)⁵ ∫|f⁽⁵⁾|、|f⁽⁵⁾| ≤ 5!·most/((WIDE − 1)h)⁵
            let rest = 2.1 / std::f64::consts::TAU.powi(5) * 2.0 * h * 120.0 * most / ((WIDE - 1.0) * h).powi(5);
            Some((inside.value() + edge, quadrature + rest, rounding * 2.0 * h))
        };
        let mut done = false;
        half = (half * 2).min((b - k + 1) / 2);
        while half >= NARROW {
            if let Some((v, cut, rounding)) = panel(half).filter(|(v, cut, _)| *cut <= 1e-16 * (size + v.abs())) {
                sum.add(v);
                size += v.abs();
                err += cut + rounding;
                k += 2 * half;
                done = true;
                break;
            }
            half /= 2;
        }
        if !done {
            half = NARROW;
            let to = b.min(k + 2 * NARROW - 1);
            by_hand += to - k + 1;
            if by_hand > BY_HAND {
                return None;
            }
            for i in k..=to {
                let j = at(i as f64, 0.0)?;
                sum.add(j.t[0]);
                size += j.t[0].abs();
                err += j.err;
            }
            k = to + 1;
        }
    }
    let v = sum.value();
    (v.is_finite() && err + ROUND * size <= 1e-13 * v.abs()).then_some(v)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn read(s: &str, n: i64) -> Option<f64> {
        total(&crate::parser::parse(s).unwrap(), "k", &Params::new(), (1, n))
    }

    fn close(s: &str, n: i64, want: f64) {
        let got = read(s, n).unwrap_or_else(|| panic!("{s}"));
        assert!((got - want).abs() <= 2e-13 * want.abs(), "{s}: {got} ≠ {want}");
    }

    /// 答えは漸近展開と閉じた形から
    #[test]
    fn long_sums_have_their_known_values() {
        let n = 1e12;
        close("1/k^2", 1_000_000_000_000, std::f64::consts::PI.powi(2) / 6.0 - 1.0 / n + 0.5 / (n * n));
        close("1/k", 1_000_000_000_000, n.ln() + 0.577_215_664_901_532_9 + 0.5 / n);
        let n = 1e9f64;
        // ln n! = n ln n − n + ln(2πn)/2 + 1/(12n)
        close("ln(k)", 1_000_000_000, n * n.ln() - n + (std::f64::consts::TAU * n).ln() / 2.0);
        // ζ(−1/2) = −0.2078862249773545…
        close("sqrt(k)", 1_000_000_000, 2.0 / 3.0 * n.powf(1.5) + n.sqrt() / 2.0 - 0.207_886_224_977_354_6);
        // Σ sin(k/n)/n = (cos(1/(2n)) − cos(1 + 1/(2n)))/(2n sin(1/(2n)))
        close("sin(k/10^9)/10^9", 1_000_000_000, 1.0 - 1f64.cos() + 1f64.sin() / (2.0 * n));
        close("1/(1+(k/10^9)^2)/10^9", 1_000_000_000, std::f64::consts::FRAC_PI_4 - 0.25 / n);
        close("2^(k/10^9)/10^9", 1_000_000_000, 1.0 / 2f64.ln() + 0.5 / n);
    }

    /// 1 項ずつ足した値と同じ。極の近く（実数の軸の上・そば）・途中の峰も見落とさない
    #[test]
    fn the_same_as_adding_one_by_one() {
        for s in ["1/(k^2+k+1)", "1/((k-400000)^2+1)", "1/(k+0.5)^2", "exp(-k/1000)", "ln(1+k)/k", "k^1.5/(k^2+10^10)", "cos(k/10^4)+2"] {
            let e = crate::parser::parse(s).unwrap();
            let mut sum = Sum::default();
            (1..=1_000_000).for_each(|k| sum.add(jet(&e, "k", &Params::new(), k as f64, 0.0).unwrap().t[0]));
            close(s, 1_000_000, sum.value());
        }
    }

    /// 速く振動する項・滑らかでない項・打ち消しで桁の落ちる項は受けない
    #[test]
    fn rough_terms_are_left_alone() {
        for s in ["sin(k)", "abs(k-5)", "floor(k/2)", "(-1)^k/k", "sin(k^2/10)/k", "1/(k-500)", "1/(k-400000.5)^2"] {
            assert_eq!(read(s, 1_000_000_000), None, "{s}");
        }
    }
}
