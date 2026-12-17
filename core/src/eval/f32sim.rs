//! GPU（f32）の計算をまねる評価（文書 22 `docs/plan-render-correctness.md` の RC3・D3）。
//!
//! GPU の描き方（2D の画素ごと・3D の光線）は、式を GLSL（[`super::glsl`]）にして 32 ビットの浮動小数点数で計算する。
//! $10^{10} + y = 10^{10} + x^2$ は、f32 の $10^{10}$ の刻みが 1024 なので $y$・$x^2$ が消え、どこでも 0 になる（画面いっぱいを塗る）。
//! ここでは、同じ命令列を f32 に丸めながら計算して、GPU で桁が足りるかを確かめる（足りなければ GPU を使わずメッシュで描く。`lib.rs` の `f32_unreliable`）。
//!
//! まねるのは丸めだけ: 定数・変数と各命令の結果を f32 に丸め、非正規化数は 0 にする（WebGL の GPU の多くが 0 に流す）。
//! 整数乗は GPU と同じ 2 進の繰り返し 2 乗（掛けるたびに丸める）、`mod` は $a - b \lfloor a / b \rfloor$ を 1 つずつ丸める。
//! 初等関数は f64 で計算してから丸める（GPU の関数そのものの誤差はまねない。近似でよい）。定義域の外の値は GLSL と同じく NaN

use super::*;

/// f32 に丸める（非正規化数は符号つきの 0）
#[inline]
fn r32(v: f64) -> f64 {
    let f = v as f32;
    if f.is_subnormal() {
        0.0f64.copysign(v)
    } else {
        f as f64
    }
}

/// GLSL の `gp_powi`（2 進の繰り返し 2 乗。指数は 1024 以下）を、掛けるたびに f32 に丸めてまねる
fn powi32(x: f64, n: i32) -> f64 {
    let mut m = n.unsigned_abs();
    let (mut r, mut b) = (1.0, x);
    for _ in 0..11 {
        if m & 1 == 1 {
            r = r32(r * b);
        }
        m >>= 1;
        if m == 0 {
            break;
        }
        b = r32(b * b);
    }
    if n < 0 {
        r32(1.0 / r)
    } else {
        r
    }
}

/// GLSL の `gf_powc`（0 より大きい底の実数乗。底が 0 なら指数が正のときだけ 0、ほかは NaN）
fn powc32(x: f64, e: f64) -> f64 {
    if x > 0.0 {
        r32(x.powf(e))
    } else if x == 0.0 && e > 0.0 {
        0.0
    } else {
        f64::NAN
    }
}

/// GLSL の `gf_pow`（指数も動く累乗: 整数なら繰り返し 2 乗、ほかは `gf_powc`）
fn pow32(x: f64, y: f64) -> f64 {
    if y.fract() == 0.0 && y.abs() <= 1024.0 {
        powi32(x, y as i32)
    } else {
        powc32(x, y)
    }
}

/// 1 引数の関数（GLSL の `gf_*`・組み込みと同じ定義域。値は f64 で計算して丸める）
fn call1(f: Func, x: f64) -> f64 {
    use Func::*;
    let v = match f {
        Sin => x.sin(),
        Cos => x.cos(),
        Tan => x.tan(),
        Sec => 1.0 / x.cos(),
        Csc => 1.0 / x.sin(),
        Cot => x.cos() / x.sin(),
        Asin => x.asin(),
        Acos => x.acos(),
        Atan => x.atan(),
        Sinh => x.sinh(),
        Cosh => x.cosh(),
        Tanh => x.tanh(),
        Asinh => x.asinh(),
        Acosh => x.acosh(),
        Atanh => x.atanh(),
        Exp => x.exp(),
        Ln => x.ln(),
        Log10 => x.log10(),
        Sqrt => x.sqrt(),
        Abs => x.abs(),
        Sinc => {
            if x.abs() < 1e-4 {
                1.0 - x * x / 6.0
            } else {
                x.sin() / x
            }
        }
        Floor => x.floor(),
        Ceil => x.ceil(),
        Round => x.round(),
        Sign => {
            if x > 0.0 {
                1.0
            } else if x < 0.0 {
                -1.0
            } else {
                x
            }
        }
        Re | Conj => x,
        Im => 0.0,
        _ => f64::NAN,
    };
    r32(v)
}

impl Program {
    /// GPU（f32）の計算をまねた値（文書 22 の RC3）。`inputs[k]` は k 番目の変数の値の列（長さ `n`。式に出てこない変数の列は空でもよい）。
    /// GPU の描き方（GLSL）に移せない式（複素数・特殊関数・場合分け・点ごとの極限など）は None。
    /// f32 で桁が足りないかを確かめるためだけに使う（値はモジュールの頭のとおり近似）
    pub fn eval_batch_f32(&self, inputs: &[&[f64]], n: usize) -> Option<Vec<f64>> {
        let code = &self.code;
        if !code.real {
            return None;
        }
        // GLSL の値の関数（`glsl.rs` の to_glsl）が扱う命令だけ
        let supported = code.ops.iter().all(|op| match op {
            Op::Const(_) | Op::Var(_) | Op::Neg(_) | Op::Bin(..) => true,
            Op::Call1(f, _) => real_fn1(*f),
            Op::Call2(Func::Min | Func::Max | Func::Mod, _, _) => true,
            Op::Call2(Func::Surd, _, b) => odd_root_index(&code.ops, *b).is_some(),
            _ => false,
        });
        if !supported {
            return None;
        }
        let m = code.ops.len();
        let w = CHUNK.min(n.max(1));
        let mut regs = vec![0.0f64; m * w];
        for (i, op) in code.ops.iter().enumerate() {
            if let Op::Const(c) = op {
                regs[i * w..(i + 1) * w].fill(r32(c.re));
            }
        }
        let out_at = code.outs[0];
        let mut out = Vec::with_capacity(n);
        let mut start = 0;
        while start < n {
            let len = w.min(n - start);
            for (i, op) in code.ops.iter().enumerate() {
                let (done, rest) = regs.split_at_mut(i * w);
                let dst = &mut rest[..len];
                let arg = |a: usize| &done[a * w..a * w + len];
                match op {
                    Op::Const(_) => {}
                    Op::Var(k) => {
                        for (d, &x) in dst.iter_mut().zip(&inputs[*k][start..start + len]) {
                            *d = r32(x);
                        }
                    }
                    Op::Neg(a) => {
                        for (d, &x) in dst.iter_mut().zip(arg(*a)) {
                            *d = -x;
                        }
                    }
                    Op::Bin(o, ia, ib) => {
                        let (a, b) = (arg(*ia), arg(*ib));
                        // 累乗の指数が定数なら、GLSL と同じ道に決まる（小数部が 0 で絶対値が 1024 以下なら整数乗、ほかは実数乗）
                        let pow_const = match &code.ops[*ib] {
                            Op::Const(e) if e.re.fract() == 0.0 && e.re.abs() <= 1024.0 => Some((true, e.re)),
                            Op::Const(e) => Some((false, r32(e.re))),
                            _ => None,
                        };
                        for j in 0..len {
                            let (x, y) = (a[j], b[j]);
                            dst[j] = match o {
                                BinOp::Add => r32(x + y),
                                BinOp::Sub => r32(x - y),
                                BinOp::Mul => r32(x * y),
                                BinOp::Div => r32(x / y),
                                BinOp::Pow => match pow_const {
                                    Some((true, e)) => powi32(x, e as i32),
                                    Some((false, e)) => powc32(x, e),
                                    None => pow32(x, y),
                                },
                            };
                        }
                    }
                    Op::Call1(f, a) => {
                        for (d, &x) in dst.iter_mut().zip(arg(*a)) {
                            *d = call1(*f, x);
                        }
                    }
                    Op::Call2(f, ia, ib) => {
                        let (a, b) = (arg(*ia), arg(*ib));
                        match f {
                            Func::Min => {
                                for j in 0..len {
                                    dst[j] = if b[j] < a[j] { b[j] } else { a[j] };
                                }
                            }
                            Func::Max => {
                                for j in 0..len {
                                    dst[j] = if b[j] > a[j] { b[j] } else { a[j] };
                                }
                            }
                            // 実数の n 乗根（GLSL の gf_surd: sign(x) · |x|^(1/n)。1/n も f32 の定数）
                            Func::Surd => {
                                let e = r32(1.0 / odd_root_index(&code.ops, *ib).unwrap_or(1.0));
                                for j in 0..len {
                                    let x = a[j];
                                    let s = if x > 0.0 { 1.0 } else if x < 0.0 { -1.0 } else { x };
                                    dst[j] = s * powc32(x.abs(), e);
                                }
                            }
                            // mod: a − b floor(a/b)（GLSL の値の式と同じ順に丸める）
                            _ => {
                                for j in 0..len {
                                    let q = r32(a[j] / b[j]).floor();
                                    dst[j] = r32(a[j] - r32(b[j] * q));
                                }
                            }
                        }
                    }
                    _ => unreachable!("GLSL に移せない命令は上で除いた"),
                }
            }
            out.extend_from_slice(&regs[out_at * w..out_at * w + len]);
            start += len;
        }
        Some(out)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::parser::parse;

    fn at(src: &str, x: f64, y: f64) -> Option<f64> {
        let p = Program::compile(&parse(src).unwrap(), &["x", "y"]).unwrap();
        p.eval_batch_f32(&[&[x], &[y]], 1).map(|v| v[0])
    }

    /// 10¹⁰ の f32 の刻みは 1024 なので、y・x² が消えてちょうど 0（f64 では消えない）
    #[test]
    fn large_constants_cancel_in_f32() {
        assert_eq!(at("10^10 + y - (10^10 + x^2)", 0.3, 1.7), Some(0.0));
        assert_eq!(at("10^5 + y - (10^5 + x^2)", 0.5, 1.75), Some(1.5));
        // 足し算・掛け算は 1 つずつ f32 に丸める（0.1 + 0.2 は f32 の 0.3 と同じ）
        assert_eq!(at("x + y", 0.1, 0.2), Some(0.3f32 as f64));
    }

    /// 整数乗は GPU と同じ繰り返し 2 乗で、途中であふれる（4.1⁶⁴ は f32 の上限を超えて ∞）。非正規化数は 0
    #[test]
    fn powers_overflow_and_flush_like_the_gpu() {
        assert_eq!(at("x^64", 4.1, 0.0), Some(f64::INFINITY));
        assert_eq!(at("x^64", 0.25, 0.0), Some(0.0));
        assert_eq!(at("x^3", -2.0, 0.0), Some(-8.0));
        // 負の底の実数乗・負の数の √ は GLSL と同じく NaN
        assert!(at("x^0.5", -2.0, 0.0).unwrap().is_nan());
        assert!(at("sqrt(x)", -2.0, 0.0).unwrap().is_nan());
        assert_eq!(at("mod(x, y)", 7.5, 2.0), Some(1.5));
    }

    /// GPU の描き方に移せない式（特殊関数・複素数・場合分け）はまねない
    #[test]
    fn non_glsl_programs_are_none() {
        assert_eq!(at("gamma(x) + y", 1.0, 0.0), None);
        assert_eq!(at("sqrt(x + i y)", 1.0, 0.0), None);
    }
}
