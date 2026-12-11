//! アフィン演算（Comba・Stolfi 1993）の試作。文書 5（`docs/plan-performance.md`）の Q2。
//!
//! 値を $\hat x = c + \sum_i d_i \varepsilon_i + e\,\varepsilon_*$（$\varepsilon_i, \varepsilon_* \in [-1, 1]$）の形で持つ。
//! $\varepsilon_i$ は入力の雑音の記号（座標ごと、または光線の媒介変数 1 つ）で、同じ記号から来た幅は打ち消し合う
//! （区間演算では $x - x$ が $[-2r, 2r]$ になるが、ここでは 0）。$\varepsilon_*$ は、それ以外の誤差（1 次の近似の誤差・丸め）をまとめた幅。
//!
//! 光線の区間の二分の回数を区間演算と比べる物差し（[`crate::pixel::ray_hit_counted`]）だけが使う。ふだんの描画の道（区間演算）は変えない。
//!
//! - 四則: 和・差・定数倍は厳密。積は $c_a c_b + (c_a \delta_b + c_b \delta_a) + r_a r_b$（$r$ は雑音の部分の幅の合計）。
//!   同じ値どうしの積（$x \cdot x$・$x^2$）は $r^2 \in [0, r^2]$ を使う
//! - 整数乗・逆数・`sqrt`・`exp`・`ln`: 区間の上で凸（または凹）なら、最良の 1 次近似（弦と、弦に平行な接線の間）
//! - `sin`・`cos`: 中心での 1 次のテイラー展開と、剰余 $\max|f''| \, r^2 / 2$。区間演算の範囲の方が狭ければそちら
//! - それ以外の関数: 値の範囲（区間）を区間演算の関数に渡し、雑音の無い形に戻す
//! - 外向きの丸め: 区間演算（[`crate::interval`]）と同じく丸めの向きは制御せず、命令ごとに $10^{-12}(|c| + r + 1)$ を $e$ に足す

use crate::eval::{OpView, Program};
use crate::functions::Func;
use crate::interval::{self as iv, Interval};
use crate::parser::BinOp;

/// 雑音の記号の数（座標 3 つ。光線の媒介変数だけなら 1 つ目だけ使う）
pub const NOISE: usize = 3;

/// アフィン形 $c + \sum_i d_i \varepsilon_i + e\,\varepsilon_*$（$e \ge 0$）
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Affine {
    /// 中心
    pub c: f64,
    /// 雑音の記号ごとの係数
    pub d: [f64; NOISE],
    /// それ以外の誤差の幅（0 以上）
    pub e: f64,
}

/// 丸めの分の幅（区間演算の `widen` と同じ大きさ）
fn pad(c: f64, r: f64) -> f64 {
    1e-12 * (c.abs() + r + 1.0)
}

impl Affine {
    /// 定数
    pub fn point(c: f64) -> Affine {
        Affine { c, d: [0.0; NOISE], e: 0.0 }
    }

    /// 雑音の記号 `k` が区間 `i` 全体を動く変数
    pub fn var(k: usize, i: Interval) -> Affine {
        let mut d = [0.0; NOISE];
        d[k] = 0.5 * (i.hi - i.lo);
        Affine { c: 0.5 * (i.lo + i.hi), d, e: 0.0 }
    }

    /// 区間（雑音の記号とは関係の無い幅）
    pub fn from_interval(i: Interval) -> Affine {
        let c = 0.5 * (i.lo + i.hi);
        let r = 0.5 * (i.hi - i.lo);
        Affine { c, d: [0.0; NOISE], e: r + pad(c, r) }
    }

    /// 雑音の部分の幅の合計 $\sum |d_i| + e$
    pub fn rad(&self) -> f64 {
        self.d.iter().map(|v| v.abs()).sum::<f64>() + self.e
    }

    /// 値の範囲
    pub fn range(&self) -> Interval {
        let r = self.rad();
        Interval::new(self.c - r, self.c + r)
    }

    /// 丸めの分を足し、有限でなければ「分からない」
    fn finish(mut self) -> Option<Affine> {
        let r = self.rad();
        self.e += pad(self.c, r);
        (self.c.is_finite() && self.e.is_finite() && self.d.iter().all(|v| v.is_finite())).then_some(self)
    }

    fn neg(self) -> Affine {
        Affine { c: -self.c, d: self.d.map(|v| -v), e: self.e }
    }

    fn add(self, b: Affine) -> Option<Affine> {
        let mut d = self.d;
        for (x, y) in d.iter_mut().zip(b.d) {
            *x += y;
        }
        Affine { c: self.c + b.c, d, e: self.e + b.e }.finish()
    }

    fn sub(self, b: Affine) -> Option<Affine> {
        self.add(b.neg())
    }

    /// 1 次式 $\alpha \hat x + \zeta \pm \delta$（1 次の近似の結果）
    fn lin(self, alpha: f64, zeta: f64, delta: f64) -> Option<Affine> {
        Affine { c: alpha * self.c + zeta, d: self.d.map(|v| alpha * v), e: alpha.abs() * self.e + delta.abs() }.finish()
    }

    fn mul(self, b: Affine) -> Option<Affine> {
        let (ra, rb) = (self.rad(), b.rad());
        if ra == 0.0 {
            return b.lin(self.c, 0.0, 0.0);
        }
        if rb == 0.0 {
            return self.lin(b.c, 0.0, 0.0);
        }
        let mut d = [0.0; NOISE];
        for (k, v) in d.iter_mut().enumerate() {
            *v = self.c * b.d[k] + b.c * self.d[k];
        }
        Affine { c: self.c * b.c, d, e: self.c.abs() * b.e + b.c.abs() * self.e + ra * rb }.finish()
    }

    /// $\hat x^2 = c^2 + 2c\,\rho + \rho^2$（$\rho$ は雑音の部分。$\rho^2 \in [0, r^2]$ を中心 $r^2/2$・幅 $r^2/2$ にする）
    fn sqr(self) -> Option<Affine> {
        let r = self.rad();
        let h = 0.5 * r * r;
        Affine { c: self.c * self.c + h, d: self.d.map(|v| 2.0 * self.c * v), e: 2.0 * self.c.abs() * self.e + h }.finish()
    }

    /// 値の範囲 `range`（[`Affine::range`] か、それより狭いと分かっている範囲）の上で凸（`convex`）または凹な関数 f の最良の 1 次近似。`slope_at` は「傾きが α になる点」（f' の逆）。
    /// f(x) − αx は、弦の切片と、弦に平行な接線の切片の間に入る
    fn minrange(self, range: Interval, f: impl Fn(f64) -> f64, slope_at: impl Fn(f64) -> f64, convex: bool) -> Option<Affine> {
        let Interval { lo, hi } = range;
        if !(hi > lo) {
            return Affine::point(f(self.c)).finish();
        }
        let (flo, fhi) = (f(lo), f(hi));
        let alpha = (fhi - flo) / (hi - lo);
        let u = slope_at(alpha).clamp(lo, hi);
        // 弦の切片は両端で同じはずだが、丸めの分の差があるので両方を見る
        let chord = [flo - alpha * lo, fhi - alpha * hi];
        let tangent = f(u) - alpha * u;
        let (q0, q1) = if convex {
            (tangent, chord[0].max(chord[1]))
        } else {
            (chord[0].min(chord[1]), tangent)
        };
        if !(q0.is_finite() && q1.is_finite() && alpha.is_finite()) {
            return None;
        }
        self.lin(alpha, 0.5 * (q0 + q1), 0.5 * (q1 - q0))
    }

    /// 逆数（0 を含めば分からない）
    fn recip(self, range: Interval) -> Option<Affine> {
        let Interval { lo, hi } = range;
        if lo > 0.0 {
            // 1/x は正の側で凸。傾き α = −1/u² の点 u = √(−1/α)
            self.minrange(range, |x| 1.0 / x, |a| (-1.0 / a).sqrt(), true)
        } else if hi < 0.0 {
            self.neg().recip(Interval::new(-hi, -lo)).map(Affine::neg)
        } else {
            None
        }
    }

    /// 整数乗
    fn powi(self, range: Interval, n: i32) -> Option<Affine> {
        match n {
            0 => return Some(Affine::point(1.0)),
            1 => return Some(self),
            2 => return self.sqr(),
            _ if n < 0 => {
                let p = self.powi(range, -n)?;
                let pr = iv::powi(range, -n)?;
                let r = p.range();
                return p.recip(Interval::new(r.lo.max(pr.lo), r.hi.min(pr.hi)));
            }
            _ => {}
        }
        let Interval { lo, hi } = range;
        let nf = n as f64;
        // 傾き α = n u^{n−1} の点（偶数乗は α の符号の側、奇数乗は区間の側）
        let root = move |a: f64, sign: f64| sign * (a.abs() / nf).powf(1.0 / (nf - 1.0));
        if n % 2 == 0 {
            self.minrange(range, |x| x.powi(n), move |a| root(a, a.signum()), true)
        } else if lo >= 0.0 {
            self.minrange(range, |x| x.powi(n), move |a| root(a, 1.0), true)
        } else if hi <= 0.0 {
            self.minrange(range, |x| x.powi(n), move |a| root(a, -1.0), false)
        } else {
            // 0 をまたぐ奇数乗は凸でも凹でもない: x · x^{n−1}
            self.mul(self.powi(range, n - 1)?)
        }
    }

    /// sin・cos: 中心での 1 次のテイラー展開と剰余。区間演算の範囲の方が狭ければそちら
    fn trig(self, range: Interval, cos: bool) -> Option<Affine> {
        let r = self.rad();
        let plain = Affine::from_interval(if cos { iv::cos(range)? } else { iv::sin(range)? });
        // f'' = −f なので |f''| の最大は区間の上の |f| の最大
        let fr = if cos { iv::cos(range)? } else { iv::sin(range)? };
        let m2 = fr.lo.abs().max(fr.hi.abs());
        let (f0, f1) = if cos { (self.c.cos(), -self.c.sin()) } else { (self.c.sin(), self.c.cos()) };
        let lin = self.lin(f1, f0 - f1 * self.c, 0.5 * m2 * r * r)?;
        Some(if lin.rad() < plain.rad() { lin } else { plain })
    }
}

/// 命令列をアフィン演算で計算する形（[`Program::view`] を読んでおく）
pub struct AffineProgram {
    ops: Vec<OpView>,
    out: usize,
}

impl AffineProgram {
    pub fn new(prog: &Program) -> AffineProgram {
        let (ops, out) = prog.view();
        AffineProgram { ops, out }
    }

    /// 入力（変数ごとのアフィン形）の上での式の値。扱えない命令・あふれ・定義域の外は None（呼び出し側は区間演算を使う）
    pub fn eval(&self, inputs: &[Affine]) -> Option<Affine> {
        self.eval_range(inputs).map(|(a, _)| a)
    }

    /// [`AffineProgram::eval`] と、値の範囲（アフィン形の範囲を、式の形から 0 以上と分かっていれば 0 で切ったもの）
    pub fn eval_range(&self, inputs: &[Affine]) -> Option<(Affine, Interval)> {
        let mut regs: Vec<Affine> = Vec::with_capacity(self.ops.len());
        // 命令ごとに「値は 0 以上」と式の形から分かるか。アフィン形の x² は 1 次の部分のせいで範囲の下が負になることがあり、
        // そのままでは √(x² + y²) の定義域の判定・凸の近似の範囲が広がる。形だけで決まるので、GLSL でも実行時の手間は要らない
        let mut nonneg: Vec<bool> = Vec::with_capacity(self.ops.len());
        let range = |a: &Affine, nn: bool| {
            let r = a.range();
            if nn {
                Interval::new(r.lo.max(0.0), r.hi.max(0.0))
            } else {
                r
            }
        };
        for op in &self.ops {
            let r = |k: usize| regs[k];
            let nn = |k: usize| nonneg[k];
            let rg = |k: usize| range(&regs[k], nonneg[k]);
            let (v, n) = match op {
                OpView::Const(c) => {
                    if c.im != 0.0 || !c.re.is_finite() {
                        return None;
                    }
                    (Affine::point(c.re), c.re >= 0.0)
                }
                OpView::Var(k) => (*inputs.get(*k)?, false),
                OpView::Neg(a) => (r(*a).neg(), false),
                OpView::Bin(BinOp::Add, a, b) => (r(*a).add(r(*b))?, nn(*a) && nn(*b)),
                OpView::Bin(BinOp::Sub, a, b) => (r(*a).sub(r(*b))?, false),
                OpView::Bin(BinOp::Mul, a, b) if a == b => (r(*a).sqr()?, true),
                OpView::Bin(BinOp::Mul, a, b) => (r(*a).mul(r(*b))?, nn(*a) && nn(*b)),
                OpView::Bin(BinOp::Div, a, b) => {
                    let y = r(*b);
                    let v = if y.rad() == 0.0 {
                        if y.c == 0.0 {
                            return None;
                        }
                        r(*a).lin(1.0 / y.c, 0.0, 0.0)?
                    } else {
                        r(*a).mul(y.recip(rg(*b))?)?
                    };
                    (v, nn(*a) && nn(*b))
                }
                OpView::Bin(BinOp::Pow, a, b) => {
                    let y = r(*b);
                    if y.rad() == 0.0 && y.c.fract() == 0.0 && y.c.abs() <= 1024.0 {
                        let n = y.c as i32;
                        (r(*a).powi(rg(*a), n)?, n % 2 == 0 || nn(*a))
                    } else {
                        (Affine::from_interval(iv::pow(rg(*a), y.range())?), nn(*a))
                    }
                }
                OpView::Call(f, args) if args.len() == 1 => {
                    let x = r(args[0]);
                    let xr = rg(args[0]);
                    let v = match f {
                        Func::Sin => x.trig(xr, false)?,
                        Func::Cos => x.trig(xr, true)?,
                        // √x は凹。傾き α = 1/(2√u) の点 u = 1/(4α²)。0 にかかる（丸め）だけなら区間演算に任せる
                        Func::Sqrt if xr.lo > 0.0 => x.minrange(xr, f64::sqrt, |a| 0.25 / (a * a), false)?,
                        Func::Exp => x.minrange(xr, f64::exp, f64::ln, true)?,
                        Func::Ln if xr.lo > 0.0 => x.minrange(xr, f64::ln, |a| 1.0 / a, false)?,
                        Func::Re | Func::Conj => x,
                        Func::Im => Affine::point(0.0),
                        _ => Affine::from_interval(interval_call1(*f, xr)?),
                    };
                    let n = matches!(f, Func::Sqrt | Func::Exp | Func::Abs | Func::Cosh) || (matches!(f, Func::Re | Func::Conj) && nn(args[0]));
                    (v, n)
                }
                OpView::Call(f, args) if args.len() == 2 => {
                    let x = r(args[0]);
                    match f {
                        Func::Guard => (x, nn(args[0])),
                        Func::Min => (Affine::from_interval(iv::min(rg(args[0]), rg(args[1]))?), nn(args[0]) && nn(args[1])),
                        Func::Max => (Affine::from_interval(iv::max(rg(args[0]), rg(args[1]))?), nn(args[0]) || nn(args[1])),
                        _ => return None,
                    }
                }
                OpView::Call(..) | OpView::Other => return None,
            };
            regs.push(v);
            nonneg.push(n);
        }
        Some((regs[self.out], range(&regs[self.out], nonneg[self.out])))
    }
}

/// 1 引数の関数の区間演算（`eval.rs` の `interval_with` と同じ一覧）
fn interval_call1(f: Func, x: Interval) -> Option<Interval> {
    Some(match f {
        Func::Sin => iv::sin(x)?,
        Func::Cos => iv::cos(x)?,
        Func::Tan => iv::tan(x)?,
        Func::Sec => iv::sec(x)?,
        Func::Csc => iv::csc(x)?,
        Func::Cot => iv::cot(x)?,
        Func::Asin => iv::asin(x)?,
        Func::Acos => iv::acos(x)?,
        Func::Atan => iv::atan(x)?,
        Func::Sinh => iv::sinh(x)?,
        Func::Cosh => iv::cosh(x)?,
        Func::Tanh => iv::tanh(x)?,
        Func::Asinh => iv::asinh(x)?,
        Func::Acosh => iv::acosh(x)?,
        Func::Atanh => iv::atanh(x)?,
        Func::Exp => iv::exp(x)?,
        Func::Ln => iv::ln(x)?,
        Func::Log10 => iv::log10(x)?,
        Func::Sqrt => iv::sqrt(x)?,
        Func::Abs => iv::abs(x)?,
        Func::Sinc => iv::sinc(x)?,
        Func::Floor => iv::floor(x)?,
        Func::Ceil => iv::ceil(x)?,
        Func::Round => iv::round(x)?,
        Func::Sign => iv::sign(x)?,
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::parser::parse;

    fn prog(src: &str) -> Program {
        Program::compile(&parse(src).unwrap(), &["x", "y", "z"]).unwrap()
    }

    /// 箱の上のアフィン演算の範囲（座標ごとの雑音）
    fn range_on(src: &str, b: [Interval; 3]) -> Interval {
        let p = AffineProgram::new(&prog(src));
        let inputs: Vec<Affine> = (0..3).map(|k| Affine::var(k, b[k])).collect();
        p.eval_range(&inputs).expect(src).1
    }

    #[test]
    fn cancels_same_variable() {
        let b = [Interval::new(-1.0, 1.0), Interval::new(2.0, 3.0), Interval::new(0.0, 0.5)];
        // x − x は 0（区間演算では [−2, 2]）
        let r = range_on("x - x", b);
        assert!(r.lo.abs() < 1e-9 && r.hi.abs() < 1e-9, "{r:?}");
        // (x + y) − y は x の範囲
        let r = range_on("(x + y) - y", b);
        assert!((r.lo + 1.0).abs() < 1e-9 && (r.hi - 1.0).abs() < 1e-9, "{r:?}");
        // x² は 0 以上（区間の掛け算の [−1, 1] にならない）
        let r = range_on("x x", b);
        assert!(r.lo >= -1e-9 && (r.hi - 1.0).abs() < 1e-9, "{r:?}");
    }

    /// 箱の中の点の値が、アフィン演算の範囲に必ず入る（外向きの保証）
    #[test]
    fn encloses_sampled_values() {
        let exprs = [
            "x^2 y^2 + y^2 z^2 + z^2 x^2 - 3 x y z",
            "(x^2 + y^2 + z^2 - 1.3)^2 - 2 (1 - z - 1.4 x) (1 - z + 1.4 x) (1 + z + 1.4 y) (1 + z - 1.4 y)",
            "sin(x) cos(y) + sin(y) cos(z) + sin(z) cos(x)",
            "(sqrt(x^2 + y^2) - 3)^2 + z^2 - 1",
            "x^5 - y^3 z + 1/(z^2 + 1) - exp(x / 3) + ln(y^2 + 2)",
            "x^3 + x^7 - z^4 y",
        ];
        let boxes = [
            [Interval::new(-1.0, 1.0), Interval::new(-0.5, 2.0), Interval::new(0.1, 0.3)],
            [Interval::new(1.0, 1.2), Interval::new(-3.0, -2.5), Interval::new(-0.2, 0.9)],
            [Interval::new(-4.0, 4.0), Interval::new(-4.0, 4.0), Interval::new(-4.0, 4.0)],
            [Interval::new(0.3, 0.31), Interval::new(0.7, 0.75), Interval::new(-1.0, -0.99)],
        ];
        for src in exprs {
            let p = prog(src);
            for b in boxes {
                let r = range_on(src, b);
                let n = 9;
                for i in 0..n {
                    for j in 0..n {
                        for k in 0..n {
                            let at = |b: Interval, t: usize| b.lo + (b.hi - b.lo) * t as f64 / (n - 1) as f64;
                            let pt = [at(b[0], i), at(b[1], j), at(b[2], k)];
                            let mut out = [num_complex::Complex64::new(0.0, 0.0)];
                            p.eval_batch(&[&pt[0..1], &pt[1..2], &pt[2..3]], &mut out);
                            let v = crate::eval::as_real(out[0]);
                            assert!(v.is_nan() || (r.lo <= v && v <= r.hi), "{src} {b:?} {pt:?}: {v} が {r:?} の外");
                        }
                    }
                }
            }
        }
    }

    /// 光線の媒介変数を雑音にすると、線分の上の 1 次式は幅が線分の分だけになる（箱では広がる）
    #[test]
    fn ray_noise_is_tighter_than_box() {
        let p = AffineProgram::new(&prog("x - y"));
        // 線分 (t, t, 0)、t ∈ [0, 1]: x − y は 0
        let t = Interval::new(0.0, 1.0);
        let ray: Vec<Affine> = (0..3).map(|k| if k < 2 { Affine::var(0, t) } else { Affine::point(0.0) }).collect();
        let r = p.eval(&ray).unwrap().range();
        assert!(r.hi - r.lo < 1e-9, "{r:?}");
        let bx: Vec<Affine> = (0..3).map(|k| if k < 2 { Affine::var(k, t) } else { Affine::point(0.0) }).collect();
        let r = p.eval(&bx).unwrap().range();
        assert!((r.hi - r.lo - 2.0).abs() < 1e-9, "{r:?}");
    }
}
