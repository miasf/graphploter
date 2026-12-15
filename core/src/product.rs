//! ∞ までの積 $\prod_{k=a}^{\infty} f(k)$ の数値（文書 8 の LM5 で `expand.rs` に作り、文書 19 の EL10 でここに移した）。
//!
//! 積は項の対数の和 $\sum \ln\lvert a_k\rvert$ と負の項の数で求める。項の対数は、項を計算してから $\ln$ を取ると、項が 1 に近い所で
//! 下の桁を失う（$e^{1/k^2}$ の対数 $\frac{1}{k^2}$ は $k = 10^4$ で相対 $10^{-8}$ の誤り。#285）。そこで、作れるときは式で作る（[`Log`]）:
//! 「項 − 1」の式 $h$ から $\ln(1 + h)$、積は対数の和、$e^{g}$ は $g$、$c^{g}$ は $g \ln c$（[`log_parts`]）。
//! 部分積の累積（`\lim_{n\to\infty}\prod_{k=a}^{n}`。`convergence.rs` の [`crate::convergence::PartialSums`]）も同じ [`Term`] を使う。

use crate::eval::Program;
use crate::functions::Func;
use crate::parser::{BinOp, Constant, Expr};
use num_complex::Complex64 as C64;

/// 項の対数 $\ln\lvert a_k\rvert$ の計算のしかた
pub(crate) enum Log {
    /// 「項 − 1」の式 $h$: $\ln\lvert 1 + h\rvert$（文書 8 の LM5）
    MinusOne(Program),
    /// 項の対数の式の部品の和（[`log_parts`]。EL10）
    Parts(Vec<Part>),
    /// 項を計算してから $\ln\lvert a_k\rvert$（式が作れないとき）
    Direct,
}

/// 項の対数の部品: 係数 × $\ln\lvert\text{底}\rvert$（係数が無ければ 1）
pub(crate) struct Part {
    pub coef: Option<Program>,
    pub base: Base,
}

/// 部品の底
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
}

/// 命令列の値（実数にならなければ NaN）
fn raw(p: &Program, xs: &[f64]) -> Vec<f64> {
    let mut out = vec![C64::new(0.0, 0.0); xs.len()];
    p.eval_batch(&[xs], &mut out);
    out.iter().map(|v| crate::eval::as_real(*v)).collect()
}

/// 命令列の複素数の値
fn complex(p: &Program, xs: &[f64]) -> Vec<C64> {
    let mut out = vec![C64::new(0.0, 0.0); xs.len()];
    p.eval_batch(&[xs], &mut out);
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
    /// 項の値
    pub(crate) fn values(&self, xs: &[f64]) -> Vec<f64> {
        raw(self.value, xs)
    }

    /// 項の対数 $\ln\lvert a_k\rvert$
    pub(crate) fn logs(&self, xs: &[f64]) -> Vec<f64> {
        match &self.log {
            Log::MinusOne(h) => raw(h, xs).into_iter().map(ln_one_plus).collect(),
            Log::Direct => raw(self.value, xs).into_iter().map(|v| v.abs().ln()).collect(),
            Log::Parts(parts) => {
                let mut sum = vec![0.0; xs.len()];
                for p in parts {
                    let ln: Vec<f64> = match &p.base {
                        Base::E => vec![1.0; xs.len()],
                        Base::OnePlus(h) => raw(h, xs).into_iter().map(ln_one_plus).collect(),
                        Base::Ln(c) => raw(c, xs).into_iter().map(|v| v.abs().ln()).collect(),
                    };
                    let coef = p.coef.as_ref().map(|c| raw(c, xs));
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
            Log::MinusOne(h) => raw(h, xs).iter().map(|v| v.abs()).collect(),
            Log::Parts(_) => self.logs(xs).iter().map(|v| v.abs()).collect(),
            Log::Direct => raw(self.value, xs).iter().map(|v| (v - 1.0).abs()).collect(),
        }
    }

    /// 項 − 1（符号つき。積のパネルの目安 $\lvert a_k - 1\rvert \approx C k^{-p}$ と条件収束の注に使う。文書 19 の EL15）:
    /// $h$・$e^{\ln a_k} - 1$・$a_k - 1$
    pub(crate) fn minus_one(&self, xs: &[f64]) -> Vec<f64> {
        match &self.log {
            Log::MinusOne(h) => raw(h, xs),
            Log::Parts(_) => self.logs(xs).into_iter().map(f64::exp_m1).collect(),
            Log::Direct => raw(self.value, xs).into_iter().map(|v| v - 1.0).collect(),
        }
    }

    /// 項の複素数の値（複素数の項。文書 19 の EL15）
    pub(crate) fn complex_values(&self, xs: &[f64]) -> Vec<C64> {
        complex(self.value, xs)
    }

    /// 項の対数の主値 $\operatorname{Ln} a_k = \ln\lvert a_k\rvert + i\operatorname{Arg} a_k$（複素数の項。文書 19 の EL15）。
    /// 「項 − 1」の式 $h$ があれば $\operatorname{Ln}(1 + h)$。部品の和なら、実部は部品を複素数で足したものの実部
    /// （$-x$ の符号は部品に入らないが、$\lvert -1\rvert = 1$ なので実部は変わらない）、偏角は項の値から
    pub(crate) fn complex_logs(&self, xs: &[f64]) -> Vec<C64> {
        match &self.log {
            Log::MinusOne(h) => complex(h, xs).into_iter().map(ln_one_plus_complex).collect(),
            Log::Direct => complex(self.value, xs).into_iter().map(|v| v.ln()).collect(),
            Log::Parts(parts) => {
                let mut sum = vec![C64::new(0.0, 0.0); xs.len()];
                for p in parts {
                    let ln: Vec<C64> = match &p.base {
                        Base::E => vec![C64::new(1.0, 0.0); xs.len()],
                        Base::OnePlus(h) => complex(h, xs).into_iter().map(ln_one_plus_complex).collect(),
                        Base::Ln(c) => complex(c, xs).into_iter().map(|v| v.ln()).collect(),
                    };
                    let coef = p.coef.as_ref().map(|c| complex(c, xs));
                    for (i, (s, l)) in sum.iter_mut().zip(ln).enumerate() {
                        *s += coef.as_ref().map_or(l, |c| c[i] * l);
                    }
                }
                sum.into_iter().zip(complex(self.value, xs)).map(|(s, v)| C64::new(s.re, v.arg())).collect()
            }
        }
    }
}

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
            ProdOutcome::ToZero => Ok((zero, Some("Π は 0 に発散します（項の対数の和が −∞ に発散します）".into()))),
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
/// 1. 初めの 4096 項に 0 になる項があれば 0。実数にならない項があれば誤り。負の項の数を数える（項は最後には 1 に近いので、負の項は初めの方だけ）
/// 2. 項が 1 に近づかなければ誤り（遠くの 2 点 k = a + 2¹⁴・a + 2²⁰ の項と 1 の離れが 10⁻³ より大きく、ほとんど減っていない）。
///    遠くの点は偶数と奇数の両方を見る（#283）。遠くの項が計算できない・項が f64 で 1 そのものになった・項の対数の式が無いときは、
///    項の極限を厳密値の道で求め（`limit_is_one`）、1 でなければ誤り（$(1+2^{-k})^{2^k} \to e$。#284）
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
    'scan: for from in (a..a + 4096).step_by(256) {
        for (j, t) in term.values(&(0..256).map(|j| (from + j) as f64).collect::<Vec<_>>()).into_iter().enumerate() {
            if !t.is_finite() {
                return ProdOutcome::NotReal;
            }
            if t == 0.0 && zero.is_none() {
                zero = Some(from + j as i64);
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
            None => limit_unknown = true,
        }
    }
    // 3. 項の対数の和
    let ln_terms = |xs: &[f64]| term.logs(xs);
    const HEAD: i64 = 64;
    let b = a + HEAD;
    let head: f64 = crate::accurate::sum(&ln_terms(&(0..HEAD).map(|j| (a + j) as f64).collect::<Vec<_>>()));
    let mut tail = match term.log {
        Log::MinusOne(_) => crate::expand::sum_to_infinity_with(&ln_terms, b).ok(),
        Log::Parts(_) => crate::expand::sum_to_infinity_with(&ln_terms, b).ok().or_else(|| log_sum_extrapolated(&ln_terms, b)),
        Log::Direct => log_sum_extrapolated(&ln_terms, b).or_else(|| crate::expand::sum_to_infinity_with(&ln_terms, b).ok()),
    };
    // 符号が周期 p でくり返す対数は、p 項ずつまとめて足す（交代の積。#283）
    let period = sign_period(&ln_terms(&(0..HEAD).map(|j| (b + j) as f64).collect::<Vec<_>>()));
    let grouped = |p: usize| {
        move |js: &[f64]| -> Vec<f64> {
            let ks: Vec<f64> = js.iter().flat_map(|&j| (0..p).map(move |i| b as f64 + p as f64 * j + i as f64)).collect();
            ln_terms(&ks).chunks(p).map(|c| c.iter().sum()).collect()
        }
    };
    // まとめた対数が整数でないべきで減る（(1 + (−1)^k k^{−3/4}) は j^{−3/2}）なら、外挿も和公式も決まらない（和公式は整数でない k で
    // 項が実数にならない）。最後に部分和の ε 算法（[`log_sum_shanks`]。#292）。その値は誤差が大きめなので注を付ける
    let mut shanks = false;
    if tail.is_none() {
        if let Some(p) = period {
            let g = grouped(p);
            tail = log_sum_extrapolated(&g, 0).or_else(|| crate::expand::sum_to_infinity_with(&g, 0).ok());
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
    // 4. 発散: 遠くの項の対数 l(k) の k·|l(k)| が減らない（1/k より遅く 0 に近づく。比較判定法）で、符号が一定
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
        ProdOutcome::ToZero
    } else if slow && all(|l| l > 0.0) {
        ProdOutcome::ToInfinity
    } else {
        ProdOutcome::Unknown
    }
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
