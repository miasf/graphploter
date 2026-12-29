//! ∞ までの積 $\prod_{k=a}^{\infty} f(k)$ の数値（文書 8 の LM5 で `expand.rs` に作り、文書 19 の EL10 でここに移した）。
//!
//! 積は項の対数の和 $\sum \ln\lvert a_k\rvert$ と負の項の数で求める。項の対数は、項を計算してから $\ln$ を取ると、項が 1 に近い所で
//! 下の桁を失う（$e^{1/k^2}$ の対数 $\frac{1}{k^2}$ は $k = 10^4$ で相対 $10^{-8}$ の誤り。#285）。そこで、作れるときは式で作る（[`Log`]）:
//! 「項 − 1」の式 $h$ から $\ln(1 + h)$、積は対数の和、$e^{g}$ は $g$、$c^{g}$ は $g \ln c$（[`log_parts`]）。
//! 部分積の累積（`\lim_{n\to\infty}\prod_{k=a}^{n}`。`convergence.rs` の [`crate::convergence::PartialSums`]）も同じ [`Term`] を使う。
//!
//! 座標を含む項の積（$x\prod_{k\ge1}(1 - \frac{x^2}{k^2\pi^2}) = \sin x$。文書 19 の EL11・D19）は、点ごとの極限の命令
//! （`pointwise.rs` の `PointwiseLimit`）の 1 つにして、点ごとに座標の値を入れた項（[`Term::at`]）で同じ [`product_to_infinity`] を呼ぶ（[`PointProduct`]）。
//! 展開した式の中では `pointwise::OP` の節の中身を [`OP`] の節にし、項と項の対数の式（[`LogExpr`]）を引数に並べる（[`node`]）。

use crate::eval::{Params, Program};
use crate::functions::Func;
use crate::parser::{BinOp, Constant, Expr};
use num_complex::Complex64 as C64;

/// 展開した式の中の、座標を含む ∞ の積の節の名前（文書 19 の EL11。`pointwise::OP` の節の中身。[`node`]）。`#` で始まるので、入力からは書けない
pub const OP: &str = "#prodinf";
/// [`OP`] の節の、項の対数の部品の節の名前（[`node`]）
const PART: &str = "#logpart";

/// 項の対数 $\ln\lvert a_k\rvert$ の計算のしかた
#[derive(Clone)]
pub(crate) enum Log {
    /// 「項 − 1」の式 $h$: $\ln\lvert 1 + h\rvert$（文書 8 の LM5）
    MinusOne(Program),
    /// 項の対数の式の部品の和（[`log_parts`]。EL10）
    Parts(Vec<Part>),
    /// 項を計算してから $\ln\lvert a_k\rvert$（式が作れないとき）
    Direct,
}

/// 項の対数の部品: 係数 × $\ln\lvert\text{底}\rvert$（係数が無ければ 1）
#[derive(Clone)]
pub(crate) struct Part {
    pub coef: Option<Program>,
    pub base: Base,
}

/// 部品の底
#[derive(Clone)]
pub(crate) enum Base {
    /// $e$（$\ln e = 1$。$e^{g}$ の対数は係数の $g$）
    E,
    /// $1 + h$（$\ln(1 + h)$ を `ln_1p` で）
    OnePlus(Program),
    /// 式 $c$（$\ln\lvert c\rvert$）
    Ln(Program),
}

/// [`Part`] の、命令列にする前の式
pub(crate) struct PartExpr {
    pub coef: Option<Expr>,
    pub base: BaseExpr,
}

/// [`Base`] の、命令列にする前の式
pub(crate) enum BaseExpr {
    E,
    OnePlus(Expr),
    Ln(Expr),
}

/// [`Log`] の、命令列にする前の式（`expand.rs` の `product_log_expr` が作る）
pub(crate) enum LogExpr {
    /// 「項 − 1」の式 $h$
    MinusOne(Expr),
    /// 部品の和（[`log_parts`]）
    Parts(Vec<PartExpr>),
}

/// 項の対数の式を、変数 `vars` の命令列にする。作れなければ（命令列にできない式がある・部品が「項から ln」1 つだけ）[`Log::Direct`]
pub(crate) fn compile_log(log: &LogExpr, vars: &[&str], params: &Params) -> Log {
    compile_log_with(log, &|e| Program::compile_with(e, vars, params).ok())
}

/// [`compile_log`] の、式を命令列にする関数を渡す形
pub(crate) fn compile_log_with(log: &LogExpr, compile: &dyn Fn(&Expr) -> Option<Program>) -> Log {
    let parts = match log {
        LogExpr::MinusOne(h) => return compile(h).map_or(Log::Direct, Log::MinusOne),
        LogExpr::Parts(parts) => parts,
    };
    if let [p] = parts.as_slice() {
        if p.coef.is_none() && matches!(p.base, BaseExpr::Ln(_)) {
            return Log::Direct;
        }
    }
    let parts = parts.iter().map(|p| {
        let coef = match &p.coef {
            Some(c) => Some(compile(c)?),
            None => None,
        };
        let base = match &p.base {
            BaseExpr::E => Base::E,
            BaseExpr::OnePlus(h) => Base::OnePlus(compile(h)?),
            BaseExpr::Ln(c) => Base::Ln(compile(c)?),
        };
        Some(Part { coef, base })
    });
    parts.collect::<Option<Vec<_>>>().map_or(Log::Direct, Log::Parts)
}

/// 座標を含む ∞ の積の節の中身（文書 19 の EL11）: `#prodinf(a, 項, 種類, …)`。種類 1 は「項 − 1」の式 $h$ が 1 つ続き、
/// 2 は部品の節 `#logpart(底の種類, 底, 係数?)`（底の種類 0 は $e$、1 は $1 + h$ の $h$、2 は $\ln\lvert c\rvert$ の $c$）が並ぶ。
/// 式のまま持つのは、関数の定義の本体（`f(x) = x Π …`）に引数を入れる置き換えが、ほかの式と同じく中まで届くように
pub(crate) fn node(a: i64, term: Expr, log: &LogExpr) -> Expr {
    let mut args = vec![Expr::Num(a as f64), term];
    match log {
        LogExpr::MinusOne(h) => args.extend([Expr::Num(1.0), h.clone()]),
        LogExpr::Parts(parts) => {
            args.push(Expr::Num(2.0));
            for p in parts {
                let (kind, base) = match &p.base {
                    BaseExpr::E => (0.0, Expr::Num(1.0)),
                    BaseExpr::OnePlus(h) => (1.0, h.clone()),
                    BaseExpr::Ln(c) => (2.0, c.clone()),
                };
                let mut part = vec![Expr::Num(kind), base];
                part.extend(p.coef.clone());
                args.push(Expr::Op { op: PART.into(), args: part });
            }
        }
    }
    Expr::Op { op: OP.into(), args }
}

/// [`node`] の引数を読む: (a, 項, 項の対数の式)
pub(crate) fn read_node(args: &[Expr]) -> Option<(i64, &Expr, LogExpr)> {
    let [Expr::Num(a), term, Expr::Num(kind), rest @ ..] = args else { return None };
    let log = match (*kind as u8, rest) {
        (1, [h]) => LogExpr::MinusOne(h.clone()),
        (2, parts) => LogExpr::Parts(
            parts
                .iter()
                .map(|p| {
                    let Expr::Op { op, args } = p else { return None };
                    let (Expr::Num(kind), base, coef) = (args.first()?, args.get(1)?, args.get(2)) else { return None };
                    (op == PART && args.len() <= 3).then_some(())?;
                    let base = match *kind as u8 {
                        0 => BaseExpr::E,
                        1 => BaseExpr::OnePlus(base.clone()),
                        _ => BaseExpr::Ln(base.clone()),
                    };
                    Some(PartExpr { coef: coef.cloned(), base })
                })
                .collect::<Option<Vec<_>>>()?,
        ),
        _ => return None,
    };
    Some((*a as i64, term, log))
}

/// 項の対数 $\ln\lvert a_k\rvert$ を、式の形で部品に分ける（2.8 の決まり「項の対数は式で作る」）:
/// 積・商は対数の和・差、$-x$ は $x$（符号は項の値で数える）、$e^{g}$ は $g$、$c^{g}$ は $g \ln c$（$c$ が添字を含めば $c$ をさらに分ける）、
/// $\sqrt{c}$ は $\frac12 \ln c$。残った因数は、`minus_one` で「因数 − 1」の式 $h$ が作れれば $\ln(1 + h)$、作れなければ $\ln\lvert c\rvert$。
/// $c^{g}$ を $g \ln\lvert c\rvert$ にするのは、項が実数のとき（$c > 0$ か $g$ が整数）だけ正しいが、ほかの点では項の値が実数にならず、先に誤りになる
pub(crate) fn log_parts(e: &Expr, var: &str, minus_one: &mut dyn FnMut(&Expr) -> Option<Expr>) -> Vec<PartExpr> {
    let mut out = Vec::new();
    collect(e, var, None, minus_one, &mut out);
    out
}

fn times(coef: &Option<Expr>, g: Expr) -> Option<Expr> {
    Some(match coef {
        Some(c) => crate::diff::mul(c.clone(), g),
        None => g,
    })
}

fn collect(e: &Expr, var: &str, coef: Option<Expr>, minus_one: &mut dyn FnMut(&Expr) -> Option<Expr>, out: &mut Vec<PartExpr>) {
    match e {
        Expr::Bin(BinOp::Mul, a, b) => {
            collect(a, var, coef.clone(), minus_one, out);
            collect(b, var, coef, minus_one, out);
        }
        Expr::Bin(BinOp::Div, a, b) => {
            collect(a, var, coef.clone(), minus_one, out);
            collect(b, var, times(&coef, Expr::Num(-1.0)), minus_one, out);
        }
        Expr::Neg(a) => collect(a, var, coef, minus_one, out),
        Expr::Call(Func::Exp, g) if g.len() == 1 => out.push(PartExpr { coef: times(&coef, g[0].clone()), base: BaseExpr::E }),
        Expr::Bin(BinOp::Pow, c, g) if matches!(**c, Expr::Const(Constant::E)) => {
            out.push(PartExpr { coef: times(&coef, (**g).clone()), base: BaseExpr::E })
        }
        Expr::Bin(BinOp::Pow, c, g) if c.uses_var(var) => collect(c, var, times(&coef, (**g).clone()), minus_one, out),
        Expr::Bin(BinOp::Pow, c, g) if g.uses_var(var) => {
            out.push(PartExpr { coef: times(&coef, (**g).clone()), base: BaseExpr::Ln((**c).clone()) })
        }
        Expr::Call(Func::Sqrt, c) if c.len() == 1 && c[0].uses_var(var) => collect(&c[0], var, times(&coef, Expr::Num(0.5)), minus_one, out),
        _ if !e.uses_var(var) => out.push(PartExpr { coef, base: BaseExpr::Ln(e.clone()) }),
        _ => {
            let base = match minus_one(e) {
                Some(h) => BaseExpr::OnePlus(h),
                None => BaseExpr::Ln(e.clone()),
            };
            out.push(PartExpr { coef, base });
        }
    }
}

/// 積の項: 項の値（0 と符号と、項が 1 に近づくかの判定）と、項の対数の計算のしかた
pub(crate) struct Term<'a> {
    pub value: &'a Program,
    pub log: Log,
    /// 座標を含む項の積（文書 19 の EL11）の、その点の座標の値（命令列の変数は [座標…, 添字]）。定数の項では空（命令列の変数は [添字]）
    pub at: &'a [f64],
}

/// 命令列の複素数の値（`at` は座標の値。空なら変数は添字だけ）
fn complex_at(p: &Program, at: &[f64], xs: &[f64]) -> Vec<C64> {
    let mut out = vec![C64::new(0.0, 0.0); xs.len()];
    if at.is_empty() {
        p.eval_batch(&[xs], &mut out);
    } else {
        let cols: Vec<Vec<f64>> = at.iter().map(|&c| vec![c; xs.len()]).collect();
        let mut inputs: Vec<&[f64]> = cols.iter().map(Vec::as_slice).collect();
        inputs.push(xs);
        p.eval_batch(&inputs, &mut out);
    }
    out
}

/// $\ln\lvert 1 + h\rvert$（$h > -\frac12$ なら `ln_1p`）
fn ln_one_plus(h: f64) -> f64 {
    if h > -0.5 {
        h.ln_1p()
    } else {
        (1.0 + h).abs().ln()
    }
}

/// 複素数の $\operatorname{Ln}(1 + h)$（主値）。実部は $\frac12\ln\lvert 1 + h\rvert^2 = \frac12\ln(1 + 2\operatorname{Re}h + \lvert h\rvert^2)$ を `ln_1p` で
/// （$h = \frac{i}{k^2}$ の実部 $\frac12\ln(1 + k^{-4})$ が下の桁を失わないように。文書 19 の EL15）
fn ln_one_plus_complex(h: C64) -> C64 {
    let w = 2.0 * h.re + h.norm_sqr();
    let re = if w > -0.5 { 0.5 * w.ln_1p() } else { (C64::new(1.0, 0.0) + h).norm().ln() };
    C64::new(re, h.im.atan2(1.0 + h.re))
}

impl Term<'_> {
    /// 命令列の値（実数にならなければ NaN）。実数の掛け算があふれた値（命令列は複素数で掛けるので、$0.5 \cdot \infty$ は虚部が
    /// $0 \cdot \infty$ の NaN になる）は ±∞ にする（$\prod(1 - 0.5x^k)$ の $\lvert x\rvert > 1$ を「値が実数にならない」と数えていた。#294）
    fn raw(&self, p: &Program, xs: &[f64]) -> Vec<f64> {
        complex_at(p, self.at, xs).into_iter().map(|z| if z.re.is_infinite() && z.im.is_nan() { z.re } else { crate::eval::as_real(z) }).collect()
    }

    /// 命令列の複素数の値
    fn complex(&self, p: &Program, xs: &[f64]) -> Vec<C64> {
        complex_at(p, self.at, xs)
    }

    /// 項の値
    pub(crate) fn values(&self, xs: &[f64]) -> Vec<f64> {
        self.raw(self.value, xs)
    }

    /// 項の対数 $\ln\lvert a_k\rvert$
    pub(crate) fn logs(&self, xs: &[f64]) -> Vec<f64> {
        match &self.log {
            Log::MinusOne(h) => self.raw(h, xs).into_iter().map(ln_one_plus).collect(),
            Log::Direct => self.raw(self.value, xs).into_iter().map(|v| v.abs().ln()).collect(),
            Log::Parts(parts) => {
                let mut sum = vec![0.0; xs.len()];
                for p in parts {
                    let ln: Vec<f64> = match &p.base {
                        Base::E => vec![1.0; xs.len()],
                        Base::OnePlus(h) => self.raw(h, xs).into_iter().map(ln_one_plus).collect(),
                        Base::Ln(c) => self.raw(c, xs).into_iter().map(|v| v.abs().ln()).collect(),
                    };
                    let coef = p.coef.as_ref().map(|c| self.raw(c, xs));
                    for (i, (s, l)) in sum.iter_mut().zip(ln).enumerate() {
                        *s += coef.as_ref().map_or(l, |c| c[i] * l);
                    }
                }
                sum
            }
        }
    }

    /// 項が 1 からどれだけ離れているか（項が 1 に近づくかの判定に使う）: $\lvert h\rvert$・$\lvert\ln a_k\rvert$・$\lvert a_k - 1\rvert$
    fn distance(&self, xs: &[f64]) -> Vec<f64> {
        match &self.log {
            Log::MinusOne(h) => self.raw(h, xs).iter().map(|v| v.abs()).collect(),
            Log::Parts(_) => self.logs(xs).iter().map(|v| v.abs()).collect(),
            Log::Direct => self.raw(self.value, xs).iter().map(|v| (v - 1.0).abs()).collect(),
        }
    }

    /// 項 − 1（符号つき。積のパネルの目安 $\lvert a_k - 1\rvert \approx C k^{-p}$ と条件収束の注に使う。文書 19 の EL15）:
    /// $h$・$e^{\ln a_k} - 1$・$a_k - 1$
    pub(crate) fn minus_one(&self, xs: &[f64]) -> Vec<f64> {
        match &self.log {
            Log::MinusOne(h) => self.raw(h, xs),
            Log::Parts(_) => self.logs(xs).into_iter().map(f64::exp_m1).collect(),
            Log::Direct => self.raw(self.value, xs).into_iter().map(|v| v - 1.0).collect(),
        }
    }

    /// 項の複素数の値（複素数の項。文書 19 の EL15）
    pub(crate) fn complex_values(&self, xs: &[f64]) -> Vec<C64> {
        self.complex(self.value, xs)
    }

    /// 項の対数の主値 $\operatorname{Ln} a_k = \ln\lvert a_k\rvert + i\operatorname{Arg} a_k$（複素数の項。文書 19 の EL15）。
    /// 「項 − 1」の式 $h$ があれば $\operatorname{Ln}(1 + h)$。部品の和なら、実部は部品を複素数で足したものの実部
    /// （$-x$ の符号は部品に入らないが、$\lvert -1\rvert = 1$ なので実部は変わらない）、偏角は項の値から
    pub(crate) fn complex_logs(&self, xs: &[f64]) -> Vec<C64> {
        match &self.log {
            Log::MinusOne(h) => self.complex(h, xs).into_iter().map(ln_one_plus_complex).collect(),
            Log::Direct => self.complex(self.value, xs).into_iter().map(|v| v.ln()).collect(),
            Log::Parts(parts) => {
                let mut sum = vec![C64::new(0.0, 0.0); xs.len()];
                for p in parts {
                    let ln: Vec<C64> = match &p.base {
                        Base::E => vec![C64::new(1.0, 0.0); xs.len()],
                        Base::OnePlus(h) => self.complex(h, xs).into_iter().map(ln_one_plus_complex).collect(),
                        Base::Ln(c) => self.complex(c, xs).into_iter().map(|v| v.ln()).collect(),
                    };
                    let coef = p.coef.as_ref().map(|c| self.complex(c, xs));
                    for (i, (s, l)) in sum.iter_mut().zip(ln).enumerate() {
                        *s += coef.as_ref().map_or(l, |c| c[i] * l);
                    }
                }
                sum.into_iter().zip(self.complex(self.value, xs)).map(|(s, v)| C64::new(s.re, v.arg())).collect()
            }
        }
    }
}

/// 0 に発散する積の理由の一言（利用者が決めた文。文書 22 の RC1）
pub(crate) const PROD_ZERO_WHY: &str = "積の収束は 0 でない値に近づくことなので、0 に近づく積は発散と言います";

/// ∞ までの積の結果（値の型は、EL15 の複素数の項のために、初めから複素数にしておく）
#[derive(Debug, Clone, PartialEq)]
pub(crate) enum ProdOutcome {
    /// 値と、説明に出す言葉
    Value { value: C64, note: Option<String> },
    /// 添字 `at` の項が 0 なので、積は 0
    Zero { at: i64 },
    /// 0 に発散する（項の対数の和が −∞ に発散する）
    ToZero,
    /// ∞ に発散する（項の対数の和が +∞ に発散する）
    ToInfinity,
    /// 項が 1 に近づかない
    NotToOne,
    /// 実数にならない項がある
    NotReal,
    /// 値が f64 であふれる
    TooLarge,
    /// 決まらない（発散する・収束がとても遅い）
    Unknown,
    /// 複素数の項で、大きさは `modulus` に近づくが、偏角の和が収束しない（振動。文書 19 の EL15・D26）
    Oscillates { modulus: f64 },
}

impl ProdOutcome {
    /// 定数の行の値と注・誤りの文（文書 8 の LM5 と同じ言い方）。値は複素数（実数の項なら虚部 0。文書 19 の EL15）
    pub(crate) fn into_complex_result(self, var: &str) -> Result<(C64, Option<String>), String> {
        let zero = C64::new(0.0, 0.0);
        match self {
            ProdOutcome::Value { value, note } => Ok((value, note)),
            ProdOutcome::Oscillates { modulus } => Err(format!(
                "Π が振動します（大きさは {} に近づき、偏角が回り続けます）",
                crate::equation::format_number(modulus)
            )),
            ProdOutcome::Zero { at } => Ok((zero, Some(format!("Π の項が {var} = {at} で 0 なので、積は 0")))),
            ProdOutcome::ToZero => Ok((zero, Some(format!("Π は 0 に発散します（項の対数の和が −∞ に発散します。{PROD_ZERO_WHY}）")))),
            ProdOutcome::ToInfinity => Err("Π が ∞ に発散します（項の対数の和が発散します）".into()),
            ProdOutcome::NotToOne => Err("Π の項が 1 に近づかないので、∞ までの積は収束しません".into()),
            ProdOutcome::NotReal => Err("Π の項が実数の値になりません".into()),
            ProdOutcome::TooLarge => Err("Π の値が大きすぎます".into()),
            ProdOutcome::Unknown => Err("Π が収束しないようです（発散する・収束がとても遅い）".into()),
        }
    }
}

/// 項の対数の符号の周期（2〜6）。初めの `ls` の符号が周期 p でくり返し、周期の中で符号が変わるもの（交代の積。#283）
fn sign_period(ls: &[f64]) -> Option<usize> {
    if ls.iter().any(|l| !l.is_finite() || *l == 0.0) {
        return None;
    }
    let s: Vec<bool> = ls.iter().map(|l| *l > 0.0).collect();
    (2..=6).find(|&p| s.windows(p + 1).all(|w| w[0] == w[p]) && s[..p].iter().any(|&x| x != s[0]))
}

/// `Π_{k=a}^{∞} f(k)`（文書 8 の LM5。文書 19 の EL10 で直した）:
/// 1. 初めの 4096 項に 0 になる項があれば 0。実数にならない項があれば誤り（遠くの項が全部 1 から離れていれば、項が 1 に近づかない。#296）。
///    負の項の数を数える（項は最後には 1 に近いので、負の項は初めの方だけ）
/// 2. 項が 1 に近づかなければ誤り（遠くの 2 点 k = a + 2¹⁴・a + 2²⁰ の項と 1 の離れが 10⁻³ より大きく、ほとんど減っていない）。
///    遠くの点は偶数と奇数の両方を見る（#283）。遠くの項が計算できない・項が f64 で 1 そのものになった・項の対数の式が無いときは、
///    項の極限を厳密値の道で求め（`limit_is_one`）、1 でなければ誤り（$(1+2^{-k})^{2^k} \to e$。#284）。求まらず、遠くの項が計算できず、
///    遠くの項の値が全部 1 から離れていれば誤り（#296）
/// 3. Σ ln|項| を求め、積は ±e^和（符号は負の項の数）。ln|項| は [`Term::logs`]。
///    初めの 64 項はそのまま足し、残りは、式で作った対数なら [`crate::expand::sum_to_infinity_with`]（部品の和は、決まらなければ部分和の外挿も）、
///    項から作った対数なら先に部分和の外挿（[`log_sum_extrapolated`]）。項から作ると、和公式の ∫_N^∞ ln(項) は大きな x で項が 1 に丸まって定まらない（cos(1/k)）。
///    残りを k = a + 64 からにするのは、和公式が整数でない点 a + ½ の値も使い、小さな k の近くの項の式の 0（(k − ½)(k + 3/2)/(k + ½)² の ½）で止まらないように。
///    決まらず、対数の符号が周期 p（2〜6）でくり返すなら、p 項ずつまとめた対数の和を足す（項が 1 に近づくので、p 項ずつの部分積は部分積の部分列で、
///    極限は同じ。#283）
/// 4. 和が求まらなければ、遠くの項の対数（周期があれば p 項ずつまとめたもの）が 1/k より速く減らず、符号が一定なら、0 に発散する（値は 0 と説明）・
///    ∞ に発散する（誤り）。遠くの点は偶数と奇数の両方を見る（#283）
pub(crate) fn product_to_infinity(term: &Term, a: i64, var: &str, limit_is_one: &mut dyn FnMut() -> Option<bool>) -> ProdOutcome {
    // 1. 初めの 4096 項（実数にならない項があれば、0 の項より先に誤り。厳密値の道と同じ）。項が f64 で 1 そのものになったら、その先は見ない
    // （1 + 1/2^k は k ≥ 1024 で 2^k があふれて NaN になるが、積はその前に決まっている）
    let mut negatives = 0usize;
    let mut zero = None;
    let mut ones = 0;
    // 項が 1 そのものになった所（続けて 64 個）と、その手前の項
    let mut snapped = None;
    let mut previous = f64::NAN;
    // 項が f64 で 0 に丸まった（1 つ前の項が 10⁻²⁰⁰ より小さく 0 でない。1/(1 − 1.2^k) は k = 3893 で 1.2^k があふれて −0）なら、
    // それより先の 0 は 0 の項としない（本当の項は 0 でなく 0 に近づくだけなので、項が 1 に近づかない。2 で見る。文書 19 の EL11）
    let mut underflow = false;
    'scan: for from in (a..a + 4096).step_by(256) {
        for (j, t) in term.values(&(0..256).map(|j| (from + j) as f64).collect::<Vec<_>>()).into_iter().enumerate() {
            if !t.is_finite() {
                // 遠くの項が全部 1 から離れていれば、項が 1 に近づかない（$\prod(1 + 2^k)$ は k = 1024 で項があふれる。#296）
                return if far_from_one(term, a) { ProdOutcome::NotToOne } else { ProdOutcome::NotReal };
            }
            if t == 0.0 && zero.is_none() && !underflow {
                if previous != 0.0 && previous.abs() < 1e-200 {
                    underflow = true;
                } else {
                    zero = Some(from + j as i64);
                }
            }
            if t < 0.0 {
                negatives += 1;
            }
            if t == 1.0 {
                if ones == 0 {
                    snapped = Some((from + j as i64, previous));
                }
                ones += 1;
            } else {
                ones = 0;
            }
            previous = t;
            if ones >= 64 {
                break 'scan;
            }
        }
    }
    if ones < 64 {
        snapped = None;
    }
    if let Some(at) = zero {
        return ProdOutcome::Zero { at };
    }
    // 2. 項が 1 に近づくか（偶数と奇数の番号の両方）
    let far = [(a + (1 << 14)) as f64, (a + (1 << 17)) as f64, (a + (1 << 20)) as f64];
    let far_next = far.map(|k| k + 1.0);
    let mut computable = true;
    for xs in [&far, &far_next] {
        let dist = term.distance(xs);
        // 遠くの項が計算できない（あふれる）ときは、この判定をしないで和に任せる
        if !dist.iter().all(|d| d.is_finite()) {
            computable = false;
            continue;
        }
        if dist[2] > 1e-3 && dist[2] > 0.8 * dist[0] {
            return ProdOutcome::NotToOne;
        }
    }
    // 数値で確かめられないときは、項の極限（厳密値の道）
    let mut limit_unknown = false;
    if !computable || snapped.is_some() || matches!(term.log, Log::Direct) {
        match limit_is_one() {
            Some(false) => return ProdOutcome::NotToOne,
            Some(true) => {}
            // 項の極限が求まらず、遠くの項がすべて 0・±∞（あふれも含む）か 1 から離れていれば、項が 1 に近づかない
            // （$\prod\frac{1}{1 - (-1.2)^k}$ は遠くの項の対数が ∞ で計算できず、項は 0 に近づく。#296）
            None if !computable && far_from_one(term, a) => return ProdOutcome::NotToOne,
            None => limit_unknown = true,
        }
    }
    // 3. 項の対数の和
    let ln_terms = |xs: &[f64]| term.logs(xs);
    const HEAD: i64 = 64;
    let b = a + HEAD;
    let head: f64 = crate::accurate::sum(&ln_terms(&(0..HEAD).map(|j| (a + j) as f64).collect::<Vec<_>>()));
    // 座標を含む項の点（文書 19 の EL11）は、そのまま足す道が 13 万項で終わらないと見込めればそこで止める（点ごとには重い。値の道は同じ）
    let series = |f: &dyn Fn(&[f64]) -> Vec<f64>, from: i64| {
        if term.at.is_empty() {
            crate::expand::sum_to_infinity_with(f, from).ok()
        } else {
            crate::expand::sum_to_infinity_quick(f, from).ok()
        }
    };
    // 符号が周期 p でくり返す対数は、p 項ずつまとめて足す（交代の積。#283）
    let period = sign_period(&ln_terms(&(0..HEAD).map(|j| (b + j) as f64).collect::<Vec<_>>()));
    let grouped = |p: usize| {
        move |js: &[f64]| -> Vec<f64> {
            let ks: Vec<f64> = js.iter().flat_map(|&j| (0..p).map(move |i| b as f64 + p as f64 * j + i as f64)).collect();
            ln_terms(&ks).chunks(p).map(|c| c.iter().sum()).collect()
        }
    };
    // 4. 発散: 遠くの項の対数 l(k) の k·|l(k)| が減らない（1/k より遅く 0 に近づく。比較判定法）で、符号が一定
    let divergence = || {
        let series: Vec<([f64; 3], Vec<f64>)> = match period {
            Some(p) => {
                let js = far.map(|k| ((k - b as f64) / p as f64).floor());
                vec![(js, grouped(p)(&js))]
            }
            None => vec![(far, ln_terms(&far)), (far_next, ln_terms(&far_next))],
        };
        let slow = series.iter().all(|(xs, ls)| ls.iter().all(|l| l.is_finite()) && xs[2] * ls[2].abs() >= 0.8 * xs[0] * ls[0].abs());
        let all = |pred: fn(f64) -> bool| series.iter().all(|(_, ls)| ls.iter().all(|&l| pred(l)));
        if slow && all(|l| l < 0.0) {
            Some(ProdOutcome::ToZero)
        } else if slow && all(|l| l > 0.0) {
            Some(ProdOutcome::ToInfinity)
        } else {
            None
        }
    };
    // 座標を含む項の点（文書 19 の EL11）は、発散の判定を和より先にする。発散する点では和の道が重い（和公式の ∫ が発散して、
    // 計算の回数（30 万回）を使い切る。∏ (1 + x/k) の曲線が 1 本 40 秒かかった）。和が求まらない点の判定は同じ
    if !term.at.is_empty() {
        if let Some(o) = divergence() {
            return o;
        }
    }
    let mut tail = match term.log {
        Log::MinusOne(_) => series(&ln_terms, b),
        Log::Parts(_) => series(&ln_terms, b).or_else(|| log_sum_extrapolated(&ln_terms, b)),
        // 座標を含む項の点は、先にそのまま足す道を 4096 項まで（cos(x/2^k) の対数は数十項で 0 になる。部分和の外挿の 8192 項は点ごとには重い）
        Log::Direct => (if term.at.is_empty() { None } else { quick_direct(&ln_terms, b) })
            .or_else(|| log_sum_extrapolated(&ln_terms, b))
            .or_else(|| series(&ln_terms, b)),
    };
    // まとめた対数が整数でないべきで減る（(1 + (−1)^k k^{−3/4}) は j^{−3/2}）なら、外挿も和公式も決まらない（和公式は整数でない k で
    // 項が実数にならない）。最後に部分和の ε 算法（[`log_sum_shanks`]。#292）。その値は誤差が大きめなので注を付ける
    let mut shanks = false;
    if tail.is_none() {
        if let Some(p) = period {
            let g = grouped(p);
            tail = log_sum_extrapolated(&g, 0).or_else(|| series(&g, 0));
            if tail.is_none() {
                tail = log_sum_shanks(&g, (1 << 20) / p);
                shanks = tail.is_some();
            }
        }
    }
    if let Some(t) = tail {
        let v = (head + t).exp();
        if !v.is_finite() {
            return ProdOutcome::TooLarge;
        }
        // 項を計算してから対数を取る道で、項が f64 で急に 1 そのものになった（その手前の項はまだ 1 から離れていた）なら、
        // その先を 1 として掛けたことを知らせる（項の極限が求まらないときだけ。#284）
        let mut note = match snapped {
            Some((at, before)) if limit_unknown && matches!(term.log, Log::Direct) && before.ln().abs() > 1e-12 => {
                Some(format!("{var} ≥ {at} の項は f64 で 1 になりました（その先は 1 として掛けました）"))
            }
            _ => None,
        };
        if shanks {
            let s = "収束が遅いので、部分積を外挿した値です（誤差は 10⁻⁸ ほどまで）";
            note = Some(note.map_or_else(|| s.to_string(), |n| format!("{n}。{s}")));
        }
        return ProdOutcome::Value { value: C64::new(if negatives % 2 == 1 { -v } else { v }, 0.0), note };
    }
    divergence().unwrap_or(ProdOutcome::Unknown)
}

/// $\sum_{k \ge a} l(k)$ をそのまま足す（補償つき。座標を含む項の積の点で、項から ln を取る道。文書 19 の EL11）。
/// 続く 8 項が和の $10^{-17}$ 倍以下になれば和（[`crate::expand::sum_to_infinity_with`] の 1. と同じ決まり）。4096 項で終わらなければ None
fn quick_direct(l: &dyn Fn(&[f64]) -> Vec<f64>, a: i64) -> Option<f64> {
    let (mut s, mut comp) = (0.0f64, 0.0f64);
    let mut small = 0;
    for block in 0..4i64 {
        for t in l(&(0..1024).map(|j| (a + 1024 * block + j) as f64).collect::<Vec<_>>()) {
            if !t.is_finite() {
                return None;
            }
            let n = s + t;
            comp += if s.abs() >= t.abs() { (s - n) + t } else { (t - n) + s };
            s = n;
            small = if t.abs() <= 1e-17 * (s + comp).abs() { small + 1 } else { 0 };
            if small >= 8 {
                return Some(s + comp);
            }
        }
    }
    None
}

/// $\sum_{k \ge a} l(k)$ を、部分和 $S_N$（$N = 64 \cdot 2^j$、$j = 0, …, 7$）の外挿（Richardson。$S_N = S + \frac{c_1}{N} + \frac{c_2}{N^2} + \cdots$ のとき）で。
/// 最後の 2 段（8 点と、最後の 7 点）の値の差が 10⁻¹¹ より大きければ None（指数が整数でない減り方・発散）
pub(crate) fn log_sum_extrapolated(l: &dyn Fn(&[f64]) -> Vec<f64>, a: i64) -> Option<f64> {
    const LEVELS: usize = 8;
    let n_max = 64usize << (LEVELS - 1);
    let ts = l(&(0..n_max).map(|j| (a + j as i64) as f64).collect::<Vec<_>>());
    if ts.iter().any(|t| !t.is_finite()) {
        return None;
    }
    let partial: Vec<f64> = (0..LEVELS).map(|j| crate::accurate::sum(&ts[..64usize << j])).collect();
    // table[j][m]: S_{N_j} から m 段消したもの
    let mut table = vec![partial.clone()];
    for m in 1..LEVELS {
        let prev = &table[m - 1];
        let p = (1u64 << m) as f64;
        let row: Vec<f64> = (0..LEVELS).map(|j| if j < m { f64::NAN } else { (p * prev[j] - prev[j - 1]) / (p - 1.0) }).collect();
        table.push(row);
    }
    let best = table[LEVELS - 1][LEVELS - 1];
    let other = table[LEVELS - 2][LEVELS - 1];
    (best.is_finite() && (best - other).abs() <= 1e-11).then_some(best)
}

/// $\sum_{j \ge 0} l(j)$ を、部分和 $S_N$（$N = 64 \cdot 2^m$、`count` 項まで）の Wynn の ε 算法で（#292）。
/// 残り $S - S_N$ が $N$ の整数でないべきの和 $\sum c_i N^{-\alpha_i}$ でも、2 倍ずつの $S_N$ では $(2^{-\alpha_i})^m$ の等比の和になるので、
/// ε 算法（シャンクス変換）が知らない $\alpha_i$ のまま消す。発散する和の「反極限」を返さないように、最後の 3 つの差 $S_{2N} - S_N$ が
/// 0.9 倍より速く縮むことを求め、いちばん深い 2 段（偶数の列の最後）の値の差が $10^{-8}$ より大きければ None
fn log_sum_shanks(l: &dyn Fn(&[f64]) -> Vec<f64>, count: usize) -> Option<f64> {
    let levels = (0..).take_while(|m| 64usize << m <= count).count();
    if levels < 7 {
        return None;
    }
    let ts = l(&(0..64usize << (levels - 1)).map(|j| j as f64).collect::<Vec<_>>());
    if ts.iter().any(|t| !t.is_finite()) {
        return None;
    }
    // 部分和（補償つきで続けて足す）
    let mut partial = Vec::with_capacity(levels);
    let (mut s, mut comp) = (0.0f64, 0.0f64);
    for (j, &t) in ts.iter().enumerate() {
        let n = s + t;
        comp += if s.abs() >= t.abs() { (s - n) + t } else { (t - n) + s };
        s = n;
        if (j + 1).is_power_of_two() && j + 1 >= 64 {
            partial.push(s + comp);
        }
    }
    let d: Vec<f64> = partial.windows(2).map(|w| w[1] - w[0]).collect();
    let shrinking = d[d.len() - 3..].windows(2).all(|w| w[1].abs() < 0.9 * w[0].abs());
    if !shrinking {
        return None;
    }
    // ε 算法: 列 ε_{−1} = 0, ε_0 = S, ε_{r+1}[i] = ε_{r−1}[i+1] + 1/(ε_r[i+1] − ε_r[i])。偶数の列の最後の値が推定
    let (mut before, mut col) = (vec![0.0; partial.len() + 1], partial);
    let mut estimates = Vec::new();
    for r in 1..col.len() {
        let next: Vec<f64> = (0..col.len() - 1).map(|i| before[i + 1] + 1.0 / (col[i + 1] - col[i])).collect();
        (before, col) = (col, next);
        if r % 2 == 0 {
            estimates.push(*col.last()?);
        }
    }
    let [.., other, best] = estimates[..] else { return None };
    (best.is_finite() && other.is_finite() && (best - other).abs() <= 1e-8 * best.abs().max(1.0)).then_some(best)
}

/// 座標を含む ∞ の積 $\prod_{k=a}^{\infty} t(x, k)$ の、点ごとの値（文書 19 の EL11・D19）。命令列の変数は [座標…, 添字]。
/// 点ごとに座標の値を入れた項（[`Term::at`]）で、定数の行と同じ [`product_to_infinity`] を呼ぶ（0 の項・負の項の数・項が 1 に近づくか・
/// 対数の和の加速・交代の積も同じ道）。座標が全部数になった節（定義 `f(x) = x Π …` の `f(2)`）は座標が無いので、定数の行と同じ計算になる
pub(crate) struct PointProduct {
    a: i64,
    value: Program,
    log: Log,
    /// 項の式（項の極限の厳密値の道に使う）と、添字・座標の名前
    term: Expr,
    index: String,
    coords: Vec<String>,
    params: Params,
    /// 座標を記号のまま求めた項の極限が 1 か（[`PointProduct::limit_is_one`]。初めて要るときに 1 回だけ）
    symbolic: std::sync::OnceLock<Option<bool>>,
    /// 項が $(1 + c\,r^k)^n$ の形（$1 - x^k$・$\frac{1}{1 - ax^k}$）なら、n と $h = c\,r^k$ の命令列（[`PointProduct::geometric`]）
    geometric: Option<(f64, Program)>,
}

/// 項が $(1 + h)^n$ で、$h = c\,r^k$（c・r は添字 `k` によらない）なら、n と h の式
fn geometric_term(e: &Expr, k: &str) -> Option<(f64, Expr)> {
    use crate::parser::BinOp::{Add, Div, Mul, Pow, Sub};
    fn linear(e: &Expr, k: &str) -> bool {
        match e {
            Expr::Var(v) => v == k,
            Expr::Bin(Add | Sub, a, b) => (linear(a, k) && !b.uses_var(k)) || (!a.uses_var(k) && linear(b, k)),
            Expr::Bin(Mul, a, b) => (linear(a, k) && !b.uses_var(k)) || (!a.uses_var(k) && linear(b, k)),
            _ => false,
        }
    }
    fn power(e: &Expr, k: &str) -> bool {
        match e {
            Expr::Neg(a) => power(a, k),
            Expr::Bin(Mul, a, b) => (power(a, k) && !b.uses_var(k)) || (!a.uses_var(k) && power(b, k)),
            Expr::Bin(Div, a, b) => power(a, k) && !b.uses_var(k),
            Expr::Bin(Pow, r, n) => !r.uses_var(k) && linear(n, k),
            _ => false,
        }
    }
    let one = |e: &Expr| matches!(e, Expr::Num(v) if *v == 1.0);
    match e {
        Expr::Bin(Div, a, b) if one(a) => geometric_term(b, k).map(|(n, h)| (-n, h)),
        Expr::Bin(Pow, a, n) => match **n {
            Expr::Num(m) if m != 0.0 && m.fract() == 0.0 => geometric_term(a, k).map(|(n, h)| (n * m, h)),
            _ => None,
        },
        Expr::Bin(Sub, a, h) if one(a) && power(h, k) => Some((1.0, Expr::Neg(h.clone()))),
        Expr::Bin(Add, a, h) if one(a) && power(h, k) => Some((1.0, (**h).clone())),
        Expr::Bin(Add, h, a) if one(a) && power(h, k) => Some((1.0, (**h).clone())),
        _ => None,
    }
}

impl PointProduct {
    /// `value`・`log` は [座標…, 添字] の命令列、`term` は項の式
    pub(crate) fn new(a: i64, value: Program, log: Log, term: Expr, index: &str, coords: &[&str], params: &Params) -> PointProduct {
        let names: Vec<&str> = coords.iter().copied().chain([index]).collect();
        let geometric = geometric_term(&term, index).and_then(|(n, h)| Some((n, Program::compile_with(&h, &names, params).ok()?)));
        PointProduct {
            geometric,
            a,
            value,
            log,
            term,
            index: index.to_string(),
            coords: coords.iter().map(|c| c.to_string()).collect(),
            params: params.clone(),
            symbolic: std::sync::OnceLock::new(),
        }
    }

    /// 座標の値 `at` の点の積。初めの項に値にならない項があっても、遠くの項が全部 1 から離れていれば（[`far_from_one`]。[`product_to_infinity`] の 1）、
    /// 項が 1 に近づかない点になる（$\prod(1 + x^k)$ の $\lvert x\rvert > 1$ は $x^k$ があふれて ∞ になるが、本当の理由は項が ∞ に向かうこと）
    pub(crate) fn outcome(&self, at: &[f64]) -> ProdOutcome {
        if let Some(o) = self.geometric(at) {
            return o;
        }
        let term = Term { value: &self.value, log: self.log.clone(), at };
        let mut limit_is_one = || self.limit_is_one(&term);
        product_to_infinity(&term, self.a, &self.index, &mut limit_is_one)
    }

    /// $\prod(1 + h_k)^n$、$h_k = c\,r^k$、$\lvert r\rvert < 1$ の点の値: $\lvert h\rvert > 0.1$ の項はそのまま、残りは
    /// $\sum_{j\ge0}\ln(1 + hr^j) = \sum_{m\ge1}\frac{(-1)^{m+1}h^m}{m(1 - r^m)}$ で足す。$r \to \pm1$ では何万項も要り、
    /// $\frac{1}{(x;x)_\infty}$ の曲線が 1 本 68 秒かかった（極のそばに点が集まる）。値があふれる・0 に丸まると決まった所で止める。
    /// 0 の項・収束しない点・1 から離れた項が多すぎる点は None（[`product_to_infinity`] の道で、理由も決める）
    fn geometric(&self, at: &[f64]) -> Option<ProdOutcome> {
        const CHUNK: i64 = 128;
        const MOST: i64 = 1 << 17;
        let (n, h) = self.geometric.as_ref()?;
        let value = |value: f64| Some(ProdOutcome::Value { value: C64::new(value, 0.0), note: None });
        let mut ratio = f64::NAN;
        let (mut sum, mut negatives) = (crate::accurate::Sum::default(), 0usize);
        for from in (self.a..self.a + MOST).step_by(CHUNK as usize) {
            let hs = complex_at(h, at, &(0..CHUNK).map(|j| (from + j) as f64).collect::<Vec<_>>());
            if from == self.a {
                ratio = hs[1].re / hs[0].re;
            }
            if hs.iter().any(|h| h.im != 0.0 || !h.re.is_finite()) || !(ratio.abs() < 1.0) || ratio == 0.0 {
                return None;
            }
            for h in hs.iter().map(|h| h.re) {
                if h.abs() <= 0.1 {
                    let (mut hm, mut rm) = (1.0, 1.0);
                    for m in 1..=18 {
                        (hm, rm) = (-hm * h, rm * ratio);
                        sum.add(-hm / (f64::from(m) * (1.0 - rm)));
                    }
                    let v = (n * sum.value()).exp();
                    if !v.is_finite() {
                        return Some(ProdOutcome::TooLarge);
                    }
                    return value(if negatives % 2 == 1 && n % 2.0 != 0.0 { -v } else { v });
                }
                if h == -1.0 {
                    return None;
                }
                negatives += usize::from(h < -1.0);
                sum.add(ln_one_plus(h));
            }
            // 残りの項は |h| < 1。r > 0 なら対数の符号はずっと h と同じ。r < 0 なら、負の h から 2 つずつの和はどれも負なので、
            // 残りの和は ln 2 より小さい
            let last = hs[hs.len() - 1].re;
            let (so_far, falls) = (sum.value(), ratio < 0.0 || last < 0.0);
            if last.abs() < 1.0 && so_far.abs() > 800.0 && (so_far < 0.0) == falls {
                return if n * so_far > 0.0 { Some(ProdOutcome::TooLarge) } else { value(0.0) };
            }
        }
        None
    }

    /// 遠くの 6 点の添字
    fn far(&self) -> Vec<f64> {
        far_indices(self.a)
    }

    /// その点の項の $k \to \infty$ の極限が 1 か（[`product_to_infinity`] が、遠くの項が計算できない・項が f64 で 1 そのものになった・
    /// 項から ln を取る道のときだけ呼ぶ。#284）: (1) 座標を記号（実数）のまま厳密値の道で 1 と言えれば、どの点でも 1（$\cos\frac{x}{2^k}$）。
    /// (2) 項の対数を式で作った（項から ln を取らない）なら、遠くの 6 点の項の対数が全部有限で $10^{-3}$ より小さければ 1
    /// （$\frac{1}{1 - x^k}$ の $\lvert x\rvert < 1$ は項が f64 で 1 になるが、対数 $-\ln(1 - x^k)$ は正しく小さい。厳密値の道は 1 点 6 ms ほどかかる）。
    /// (3) 遠くの項が全部 1 から離れていれば 1 でない（$\frac{1}{1 - x^k}$ の $\lvert x\rvert > 1$。項があふれて和の道でも決まらない）。
    /// (4) その点の座標の値を入れて厳密値の道で（$(1 + \frac{x}{2^k})^{2^k}$ は遠くの項の対数が ∞ × 0 で値にならず、項は f64 で 1 になるが、極限は $e^x$）
    fn limit_is_one(&self, term: &Term) -> Option<bool> {
        let symbolic = *self.symbolic.get_or_init(|| crate::exact::infinite_prod::term_limit_is_one(&self.term, &self.index, &self.params));
        if symbolic == Some(true) {
            return Some(true);
        }
        let far = self.far();
        if !matches!(term.log, Log::Direct) && term.logs(&far).iter().all(|l| l.is_finite() && l.abs() < 1e-3) {
            return Some(true);
        }
        if far_from_one(term, self.a) {
            return Some(false);
        }
        let at = term.at;
        let e = self.term.substitute(&|v: &str| self.coords.iter().position(|c| c == v).map(|i| Expr::Num(at[i])));
        crate::exact::infinite_prod::term_limit_is_one(&e, &self.index, &self.params)
    }
}

/// 遠くの 6 点の添字（$k = a + 2^{14}, a + 2^{17}, a + 2^{20}$ とその次）
fn far_indices(a: i64) -> Vec<f64> {
    let a = a as f64;
    [14, 17, 20].iter().flat_map(|&p| [a + f64::from(1 << p), a + f64::from(1 << p) + 1.0]).collect()
}

/// 遠くの 6 点（[`far_indices`]）の項が全部 1 から離れている（0・±∞・$\lvert\ln\lvert t\rvert\rvert > 1$）か。
/// 項の値は符号が交互でも大きさで見る（$\frac{1}{1 - (-1.2)^k}$。#296）。実数にならない項（NaN）があれば false
fn far_from_one(term: &Term, a: i64) -> bool {
    term.values(&far_indices(a)).iter().all(|&t| t == 0.0 || t.is_infinite() || t.abs().ln().abs() > 1.0)
}

/// 遠くの項が 1 に近づかないか（[`product_to_infinity`] の 2 の数値の判定だけ。積のパネルの理由に使う。文書 19 の EL15。
/// 値を出す道をもう一度通らないため: 発散する積の対数の和の加速は 100 ms ほどかかる）
pub(crate) fn far_terms_not_to_one(term: &Term, a: i64) -> bool {
    let far = [(a + (1 << 14)) as f64, (a + (1 << 17)) as f64, (a + (1 << 20)) as f64];
    [far, far.map(|k| k + 1.0)].iter().any(|xs| {
        let dist = term.distance(xs);
        dist.iter().all(|d| d.is_finite()) && dist[2] > 1e-3 && dist[2] > 0.8 * dist[0]
    })
}

/// 値が出た積が条件収束か（文書 19 の EL15・D21）: 項 − 1 の符号が変わり、$\lvert a_k - 1\rvert \approx C k^{-p}$ の $p$
/// （$k - a = 2^{15}$〜$2^{20}$ の両対数の傾き）が 1 以下（$\sum\lvert a_k - 1\rvert$ が発散する）。べきの形でなければ false。
/// 目安なので、$\frac{(-1)^k}{k \ln k}$ のように傾きが 1 より少し大きく見えるものは見逃す
pub(crate) fn conditional(term: &Term, a: i64) -> bool {
    let base = (a - 1).max(0) as f64;
    let ks: Vec<f64> = crate::convergence::power_points(15, 20).into_iter().map(|k| base + k).collect();
    let hs = term.minus_one(&ks);
    let Some(p) = crate::convergence::power(&ks.iter().copied().zip(hs).collect::<Vec<_>>()) else { return false };
    // 符号の変わり方は、続く項で見る（べきの点は全部偶数の添字）
    let window = term.minus_one(&(0..64).map(|i| base + 32768.0 + f64::from(i)).collect::<Vec<_>>());
    let changes = window.windows(2).any(|w| w[0].signum() != w[1].signum());
    // 1 との比べは 10⁻³ の幅で（$\frac{1}{2k-1}$ の両対数の傾きは $1 + \frac{1}{2k}$ ほどで、1 より少し大きく見える）
    changes && p <= 1.0 + 1e-3
}

/// 複素数の項の $\prod_{k=a}^{\infty} a_k$（文書 19 の EL15・D26）: 項の対数の主値 $\operatorname{Ln} a_k$ の和の実部と虚部を、
/// それぞれ実数の項と同じ加速で求める。実部の和が求まり、虚部の和（偏角の和）が $\frac1k$ より遅く減る項で収束しなければ
/// [`ProdOutcome::Oscillates`]（$\prod(1 + \frac{i}{k})$: 大きさは $\sqrt{\frac{\sinh\pi}{\pi}}$ に近づき、偏角は $\ln n$ ほどで増え続ける）
pub(crate) fn complex_product_to_infinity(term: &Term, a: i64) -> ProdOutcome {
    let ks = |from: i64, n: i64| (from..from + n).map(|k| k as f64).collect::<Vec<_>>();
    // 1. 初めの 4096 項: 値にならない項は誤り、0 の項があれば 0
    for from in (a..a + 4096).step_by(256) {
        let vs = term.complex_values(&ks(from, 256));
        if vs.iter().any(|v| !v.re.is_finite() || !v.im.is_finite()) {
            return ProdOutcome::NotReal;
        }
        if let Some(j) = vs.iter().position(|v| v.norm() == 0.0) {
            return ProdOutcome::Zero { at: from + j as i64 };
        }
    }
    // 2. 項が 1 に近づくか（偶数と奇数の番号の両方）
    let far = [(a + (1 << 14)) as f64, (a + (1 << 17)) as f64, (a + (1 << 20)) as f64];
    for xs in [far, far.map(|k| k + 1.0)] {
        let dist: Vec<f64> = term.complex_values(&xs).iter().map(|v| (v - 1.0).norm()).collect();
        if dist.iter().all(|d| d.is_finite()) && dist[2] > 1e-3 && dist[2] > 0.8 * dist[0] {
            return ProdOutcome::NotToOne;
        }
    }
    // 3. 対数の和の実部と虚部
    const HEAD: i64 = 64;
    let b = a + HEAD;
    let head = term.complex_logs(&ks(a, HEAD));
    let head_re = crate::accurate::sum(&head.iter().map(|l| l.re).collect::<Vec<_>>());
    let head_im = crate::accurate::sum(&head.iter().map(|l| l.im).collect::<Vec<_>>());
    let re = |xs: &[f64]| term.complex_logs(xs).into_iter().map(|l| l.re).collect::<Vec<_>>();
    let im = |xs: &[f64]| term.complex_logs(xs).into_iter().map(|l| l.im).collect::<Vec<_>>();
    let tail = |f: &dyn Fn(&[f64]) -> Vec<f64>| crate::expand::sum_to_infinity_with(f, b).ok().or_else(|| log_sum_extrapolated(f, b));
    // 遠くの項の対数が 1/k より遅く減り、符号が一定か（発散。実数の項の 4 と同じ）
    let slow = |f: &dyn Fn(&[f64]) -> Vec<f64>| -> Option<bool> {
        let ls = f(&far);
        let slow = ls.iter().all(|l| l.is_finite()) && far[2] * ls[2].abs() >= 0.8 * far[0] * ls[0].abs();
        let sign = ls.iter().all(|&l| l > 0.0) || ls.iter().all(|&l| l < 0.0);
        (slow && sign).then_some(ls[2] > 0.0)
    };
    match (tail(&re), tail(&im)) {
        (Some(r), Some(i)) => {
            let modulus = (head_re + r).exp();
            if !modulus.is_finite() {
                return ProdOutcome::TooLarge;
            }
            ProdOutcome::Value { value: C64::from_polar(modulus, head_im + i), note: None }
        }
        (Some(r), None) if slow(&im).is_some() => ProdOutcome::Oscillates { modulus: (head_re + r).exp() },
        (None, _) => match slow(&re) {
            Some(true) => ProdOutcome::ToInfinity,
            Some(false) => ProdOutcome::ToZero,
            None => ProdOutcome::Unknown,
        },
        _ => ProdOutcome::Unknown,
    }
}
