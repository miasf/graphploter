//! 値の無い点が混ざった CHUNK の計算（`docs/perf/eval.md`）。
//!
//! 前は、根号の中が負の点・0 で割る点が 1 つでもあると、CHUNK の 256 点を全部、複素数で計算し直していた
//! （定義域の縁が横切る陽関数では、ほとんどの CHUNK がそうなる）。今は点ごとに分ける:
//! - 実数の式の約束（D11）で命令の値が無く、それで式の値も無いと決まる点（[`fatal`]）は、そこで打ち切る（答えは NaN）
//! - 命令の値は無いが、式の値はまだ決まらない点（場合分けの使わない側など）は、NaN のまま実数の計算を続ける
//! - そのほかの有限でない値が出た点は、最後にその点だけを複素数で計算する
//!
//! 打ち切った点・後で計算する点には仮の値を入れて、残りの命令は、すべての点が有限のときと同じ速い道で計算する。
//!
//! ほかの点の値は、複素数で計算したときと**ビットまで同じ**でなければならない。それで、実数と複素数で計算の仕方が同じ命令
//! （[`same_bits`]）だけの式で使う。零の符号は 2 つの計算で違うことがあるので、途中に −0 が出た点も複素数で計算する

use super::{leaves_reals, Code, Op, Sink, C, NOT_REAL};
use crate::functions::Func;
use crate::parser::BinOp;

/// 印を付けた点に入れておく仮の値（有限なら何でもよい。結果には使わない）
const FILLER: f64 = 1.0;
/// これより少ない点の呼び出しでは分けない（印の用意のほうが高くつく）
const FEW: usize = 8;

/// 点の扱い
#[derive(Clone, Copy, PartialEq)]
enum Lane {
    /// 実数の計算の値を使う
    Real,
    /// その点だけを複素数で計算する
    Complex,
    /// 値が無い
    Dead,
}

/// CHUNK の中の、実数の計算の値を使わない点の印
#[derive(Default)]
pub(super) struct Mixed {
    /// 点ごとに分けてよい式か
    on: bool,
    /// 今の CHUNK に、値の無い点か印の付いた点があったか
    pub(super) found: bool,
    lanes: Vec<Lane>,
    /// 複素数で計算する点の数・打ち切った点の数
    complex: usize,
    dead: usize,
}

impl Mixed {
    pub(super) fn new(on: bool, n: usize) -> Mixed {
        Mixed { on: on && n >= FEW, ..Mixed::default() }
    }

    #[inline]
    pub(super) fn on(&self) -> bool {
        self.on
    }

    /// すべての点の値が無いと決まった（残りの命令は要らない）
    #[inline]
    pub(super) fn all_dead(&self) -> bool {
        self.found && self.dead == self.lanes.len()
    }

    fn start(&mut self, len: usize) {
        if !self.found {
            self.found = true;
            self.lanes.clear();
            self.lanes.resize(len, Lane::Real);
            (self.complex, self.dead) = (0, 0);
        }
    }

    fn mark(&mut self, j: usize) {
        if self.lanes[j] == Lane::Real {
            self.lanes[j] = Lane::Complex;
            self.complex += 1;
        }
    }

    /// 半分より多くの点を複素数で計算するなら、分けるのをやめる
    fn worth(&self) -> bool {
        2 * self.complex <= self.lanes.len()
    }

    /// 命令 `cut` の結果の NaN を読めない命令の前で、NaN の点を複素数の側へ移す
    #[cold]
    #[inline(never)]
    pub(super) fn drop_nan(&mut self, cut: &mut Vec<usize>, done: &mut [f64], w: usize, len: usize) -> bool {
        self.start(len);
        for i in cut.drain(..) {
            for (j, v) in done[i * w..i * w + len].iter_mut().enumerate() {
                if v.is_nan() {
                    *v = FILLER;
                    self.mark(j);
                }
            }
        }
        self.worth()
    }

    /// 命令 `op` の結果 `dst` の有限でない値を見分ける。`fatal` は、この命令の値が無ければ式の値も無いか。
    /// 分けるのをやめるなら None。そうでなければ、NaN が残ったか
    #[cold]
    #[inline(never)]
    pub(super) fn settle(&mut self, ops: &[Op], i: usize, fatal: bool, strict: bool, done: &[f64], dst: &mut [f64], w: usize) -> Option<bool> {
        self.start(dst.len());
        let op = &ops[i];
        // 実数の式の約束で値の無い引数の範囲
        let outside = if strict { outside(ops, op) } else { None };
        let mut left = false;
        for (j, d) in dst.iter_mut().enumerate() {
            if d.is_finite() {
                continue;
            }
            if self.lanes[j] == Lane::Real {
                let sure = outside.is_some_and(|(a, lo, hi)| (lo..hi).contains(&done[a * w + j]));
                if sure || d.is_nan() && no_value(op, strict, |k| done[k * w + j]) {
                    if !fatal {
                        *d = f64::NAN;
                        left = true;
                        continue;
                    }
                    self.lanes[j] = Lane::Dead;
                    self.dead += 1;
                } else {
                    self.mark(j);
                }
            }
            *d = FILLER;
        }
        self.worth().then_some(left)
    }

    /// 全部の命令を計算した後: 零の符号・計算の仕方が複素数と違うかもしれない点を、複素数の側へ移す
    #[cold]
    #[inline(never)]
    pub(super) fn finish(&mut self, ops: &[Op], regs: &[f64], w: usize) -> bool {
        let len = self.lanes.len();
        let minus_zero = |v: &f64| v.to_bits() == (-0.0f64).to_bits();
        for (i, op) in ops.iter().enumerate() {
            let col = &regs[i * w..i * w + len];
            if col.iter().fold(false, |f, v| f | minus_zero(v)) {
                col.iter().enumerate().filter(|(_, v)| minus_zero(v)).for_each(|(j, _)| self.mark(j));
            }
            // 負の整数乗は、複素数では逆数を先に作る
            if let Op::Bin(BinOp::Pow, _, b) = op {
                if !matches!(ops[*b], Op::Const(_)) {
                    let e = &regs[b * w..b * w + len];
                    (0..len).filter(|&j| e[j] < 0.0 && e[j].fract() == 0.0).for_each(|j| self.mark(j));
                }
            }
        }
        self.worth()
    }
}

/// 命令ごとに、その値が無い（NaN の）点では、どの結果にも値が無いか。結果までの間に、NaN を必ず NaN にする命令だけの道が
/// あればよい（ほかの引数が何でも NaN になる）
pub(super) fn fatal(ops: &[Op], outs: &[usize]) -> Vec<bool> {
    let mut all = vec![true; ops.len()];
    for &o in outs {
        let mut on = vec![false; ops.len()];
        on[o] = true;
        for i in (0..=o).rev().filter(|&i| i < ops.len()) {
            if !on[i] {
                continue;
            }
            match &ops[i] {
                Op::Neg(a) => on[*a] = true,
                Op::Bin(BinOp::Pow, a, b) => on[*a] |= matches!(ops[*b], Op::Const(e) if e.re != 0.0),
                Op::Bin(_, a, b) => (on[*a], on[*b]) = (true, true),
                Op::Call1(Func::Sin | Func::Cos | Func::Exp | Func::Ln | Func::Sqrt | Func::Abs, a) => on[*a] = true,
                _ => {}
            }
        }
        all.iter_mut().zip(&on).for_each(|(a, b)| *a &= b);
    }
    all
}

/// 実数の式の約束で、引数がこの範囲なら命令の値は無い（引数の命令の番号・下の端・上の端）。範囲の外は [`no_value`] で 1 点ずつ見る
fn outside(ops: &[Op], op: &Op) -> Option<(usize, f64, f64)> {
    match op {
        // 根号の中が負: 値は √−x · i（虚部が 10⁻⁹ 以下なら実数とみなす所なので、範囲に入れない）
        Op::Call1(Func::Sqrt, a) => Some((*a, f64::MIN, -1e-17)),
        // ln x = ln|x| + πi
        Op::Call1(Func::Ln, a) => Some((*a, f64::MIN, 0.0)),
        // x^e = |x|^e (cos πe + i sin πe)。|x|^e ≥ 10⁻⁶ で、虚部が実部の 100 分の 1 より大きい所
        Op::Bin(BinOp::Pow, a, b) => match ops[*b] {
            Op::Const(e) if e.re.abs() <= 2.0 && (std::f64::consts::PI * e.re).sin().abs() >= 1e-2 => Some((*a, -1e3, -1e-3)),
            _ => None,
        },
        _ => None,
    }
}

/// 有限な引数か、値の無い（NaN の）引数から、命令 `op` が NaN を作った点が、複素数で計算しても値の無い点か
fn no_value(op: &Op, strict: bool, arg: impl Fn(usize) -> f64) -> bool {
    match op {
        // どの場合も成り立たないか、選んだ値が無い
        Op::CallN(Func::Piece, _) => true,
        Op::Call2(Func::Guard, _, m) if arg(*m) < 0.0 => true,
        _ if super::any_arg(op, |k| arg(k).is_nan()) => true,
        Op::Bin(BinOp::Pow, a, b) => {
            let at = |k: usize| C::new(arg(k), 0.0);
            strict && leaves_reals(op, at, super::pow(at(*a), at(*b)))
        }
        _ => false,
    }
}

/// 有限な実数の引数（−0 を除く）で値が有限なら、実数の計算と複素数の計算の実部がビットまで同じ命令か。
/// 入らない例: 正接（複素数では正弦と余弦の別の式）・常用対数・双曲線正接・定数の負の整数乗
pub(super) fn same_bits(ops: &[Op], op: &Op) -> bool {
    match op {
        Op::Const(c) => c.im == 0.0,
        Op::Var(_) | Op::Neg(_) | Op::Bin(BinOp::Add | BinOp::Sub | BinOp::Mul | BinOp::Div, ..) => true,
        Op::Bin(BinOp::Pow, _, b) => !matches!(ops[*b], Op::Const(e) if e.re.fract() == 0.0 && e.re < 0.0),
        Op::Call1(f, _) => matches!(
            f,
            Func::Sin | Func::Cos | Func::Sinh | Func::Cosh | Func::Exp | Func::Ln | Func::Sqrt | Func::Abs | Func::Floor | Func::Ceil | Func::Round | Func::Sign | Func::Re | Func::Conj
        ),
        Op::Call2(f, ..) => matches!(f, Func::Min | Func::Max | Func::Guard | Func::Mod | Func::Surd),
        Op::CallN(f, _) => *f == Func::Piece,
        Op::Limit(..) | Op::Sweep(..) | Op::Root(..) => false,
    }
}

/// 値の無い（NaN の）引数を、複素数の計算と同じに扱う命令か（[`same_bits`] の命令のうち）
#[cold]
pub(super) fn takes_nan(ops: &[Op], op: &Op) -> bool {
    match op {
        // 指数が値の無い点の 1^NaN は、実数では 1、複素数では NaN
        Op::Bin(BinOp::Pow, _, b) => matches!(ops[*b], Op::Const(_)),
        Op::Neg(_) | Op::Bin(..) => true,
        Op::Call1(f, _) => matches!(f, Func::Sin | Func::Cos | Func::Exp | Func::Ln | Func::Sqrt | Func::Abs),
        Op::Call2(f, ..) => matches!(f, Func::Min | Func::Max | Func::Guard),
        Op::CallN(f, _) => *f == Func::Piece,
        _ => false,
    }
}

impl Code {
    /// 点ごとに分けた CHUNK の結果を渡す: 実数の計算の値・値の無い点・その点だけを複素数で計算した値
    #[cold]
    #[inline(never)]
    pub(super) fn send_mixed<S: Sink>(&self, inputs: &[&[f64]], start: usize, w: usize, re: &mut [f64], cx: &mut [C], mixed: &Mixed, sink: &mut S) {
        let len = mixed.lanes.len();
        for (j, &o) in self.outs.iter().enumerate() {
            let vals = &mut re[o * w..o * w + len];
            if mixed.dead > 0 {
                vals.iter_mut().zip(&mixed.lanes).filter(|(_, l)| **l == Lane::Dead).for_each(|(v, _)| *v = f64::NAN);
            }
            sink.real(j, start, vals);
            if S::KEEPS_IM {
                for (k, _) in vals.iter().enumerate().filter(|(_, v)| v.is_nan()) {
                    sink.complex(j, start + k, &[NOT_REAL]);
                }
            }
        }
        if mixed.complex == 0 {
            return;
        }
        let list: Vec<usize> = (0..len).filter(|&k| mixed.lanes[k] == Lane::Complex).collect();
        // 使わない変数の列は空のことがある
        let cols: Vec<Vec<f64>> = inputs.iter().map(|c| if c.is_empty() { Vec::new() } else { list.iter().map(|&k| c[start + k]).collect() }).collect();
        let cols: Vec<&[f64]> = cols.iter().map(Vec::as_slice).collect();
        self.chunk_complex(&cols, 0, list.len(), w, cx);
        for (j, &o) in self.outs.iter().enumerate() {
            for (z, &k) in cx[o * w..].iter().zip(&list) {
                sink.complex(j, start + k, &[*z]);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::{Program, CHUNK};
    use super::*;
    use crate::parser::parse;

    /// ふつうの点に、縁・零・とても小さい数・とても大きい数・数でないものを混ぜた列。
    /// 種の決まった並びなので、毎回同じ
    fn column(seed: u64, n: usize) -> Vec<f64> {
        const ODD: [f64; 16] = [
            0.0, -0.0, 1.0, -1.0, 2.0, -2.0, 0.5, -3.0, 1e-20, -1e-20, -1e-300, 1e200, -1e200, 710.0, f64::INFINITY, f64::NAN,
        ];
        let mut s = seed;
        (0..n)
            .map(|_| {
                s = s.wrapping_mul(0x5851_F42D_4C95_7F2D).wrapping_add(0x1405_7B7E_F767_814F);
                let r = s >> 33;
                if r % 9 == 0 { ODD[(r / 9 % 16) as usize] } else { (r % 100_003) as f64 / 100_003.0 * 8.0 - 3.0 }
            })
            .collect()
    }

    const ROWS: [&str; 44] = [
        "sqrt(4 - x^2 - y^2)",
        "sqrt(x)",
        "-sqrt(x)",
        "sqrt(x) sqrt(x)",
        "sqrt(x) sqrt(-x)",
        "sqrt(x) + sqrt(y) + 1/x",
        "ln(x)",
        "x ln(x) - y",
        "ln(ln(x))",
        "abs(ln(x)) + 1",
        "sin(ln(x)) cos(sqrt(y))",
        "exp(sqrt(x)) - exp(-1/x)",
        "exp(x y)",
        "sinh(sqrt(x)) + cosh(ln(y))",
        "sinh(100 x) - cosh(100 y)",
        "x^1.5",
        "(x y)^(-1.3)",
        "(x y)^0.3 - x^(2/3)",
        "x^y",
        "abs(x)^y",
        "2^x / (y - 1)",
        "1^sqrt(x)",
        "sqrt(x)^y",
        "x^3 - x^7 / y",
        "sqrt(x)^0 + x",
        "x^1500",
        "1/x",
        "1/(x y)",
        "1/(1/x + 1/y)",
        "x/abs(x) - sign(y)/y",
        "(x^2 - 1)/(x - 1)",
        "-x y / (x + y)",
        "0/x + 0/y",
        "1/(0 x + 0 y)",
        "min(sqrt(x), sqrt(y))",
        "max(ln(x), 0.5) + min(1/y, 2)",
        "floor(1/x) + ceil(sqrt(y)) - round(ln(x + 3))",
        "mod(1/x, y)",
        "mod(sqrt(x), 0.3)",
        "sqrt(floor(x)) + abs(sqrt(y))",
        "surd(x, 3) + sqrt(y)",
        "surd(sqrt(x), 4) - 1/y",
        "sqrt(sin(x)) / ln(y)",
        "sqrt(sqrt(x) - 1) + ln(1 - sqrt(y))",
    ];

    /// 点ごとに分けた計算が、全部を複素数で計算した値とビットまで同じ
    #[test]
    fn split_points_have_the_same_bits() {
        let n = 24 * CHUNK + 40;
        let (mut xs, ys) = (column(1, n), column(77, n));
        // どの CHUNK にも、数でない点が必ず 1 つはある
        xs.iter_mut().step_by(CHUNK).for_each(|x| *x = f64::NAN);
        let mut used = 0;
        for src in ROWS {
            for strict in [true, false] {
                let p = super::super::with_real_strict(strict, || Program::compile(&parse(src).unwrap(), &["x", "y"]).unwrap());
                assert!(p.code.same_bits, "{src}");
                assert_eq!(p.code.strict, strict, "{src}");
                // どの CHUNK も、分けたか、全部を複素数で計算したかのどちらか
                let mut regs = vec![0.0; p.code.ops.len() * CHUNK];
                for (i, op) in p.code.ops.iter().enumerate() {
                    if let Op::Const(c) = op {
                        regs[i * CHUNK..(i + 1) * CHUNK].fill(c.re);
                    }
                }
                let mut mixed = Mixed::new(true, n);
                for start in (0..n - CHUNK).step_by(CHUNK) {
                    let real = p.code.chunk_real(&[&xs, &ys], start, CHUNK, CHUNK, &mut regs, &mut mixed);
                    assert!(!real || mixed.found, "{src}");
                    used += usize::from(real);
                }
                let (mut got, mut want) = (vec![0.0; n], vec![0.0; n]);
                p.eval_batch_real(&[&xs, &ys], &mut got);
                p.complex_only().eval_batch_real(&[&xs, &ys], &mut want);
                for k in 0..n {
                    let (g, w) = (got[k], want[k]);
                    assert!(g.to_bits() == w.to_bits() || g.is_nan() && w.is_nan(), "{src}（約束 {strict}）({:?}, {:?}): {g:?} でなく {w:?}", xs[k], ys[k]);
                }
            }
        }
        assert!(used > 44 * 24, "分けた CHUNK が少なすぎる: {used}");
    }

    /// 場合分けは、使わない側に値が無くても、選んだ側の値になる
    #[test]
    fn pieces_read_the_chosen_side() {
        use crate::parser::Expr;
        let e = |s: &str| parse(s).unwrap();
        // x > 0 なら √x、−x ≥ 1 なら ln(−x)、ほかは値なし
        let args = vec![Expr::Num(1.0), Expr::Num(1.0), e("x"), e("sqrt(x)"), Expr::Num(1.0), Expr::Num(0.0), e("-x - 1"), e("ln(-x)")];
        let p = Program::compile(&(Expr::Call(Func::Piece, args)), &["x"]).unwrap();
        assert!(p.code.same_bits);
        let xs: Vec<f64> = (0..600).map(|k| (k as f64 - 300.0) / 100.0).collect();
        let mut got = vec![0.0; xs.len()];
        p.eval_batch_real(&[&xs], &mut got);
        for (&x, &g) in xs.iter().zip(&got) {
            let want = if x > 0.0 { x.sqrt() } else if x <= -1.0 { (-x).ln() } else { f64::NAN };
            assert!(g == want || g.is_nan() && want.is_nan(), "{x}: {g} でなく {want}");
        }
    }
}
