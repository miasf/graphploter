//! 分かれない核 $e^{-\lvert x-y\rvert}$・$\min(x,y)$ の積分方程式を、求積の点を増やしながら解く（近似）。
//!
//! - 解は小区間ごとの多項式。点の数は 4 → 8 → 16 → …（途中から小区間を半分ずつに）。芯は `fieldnum::fredholm`
//! - 残差 $g+\lambda\int Ku-u$ は、**解くのに使っていない点**で、別の点の数の積分で測る。点を増やしても小さくならなければ、解を出さない
//! - 端や対角で値・傾きが限りなく大きくなる式（$\ln\lvert x-y\rvert$・$x^y$）は、小区間を端へ、積分を折れ目へ向かって細かく切った形でも解く
//! - 核の折れ目（$\lvert x-y\rvert$ の $y=x$）は、式の中の abs・min・sign・根号の中身の 0 から探し、積分をそこで切る
//! - $\lambda$ が固有値の逆数にとても近いと、わずかな丸めで答えが変わる。数値では、解が無い・決まらない・大きな解がある、を見分けられないと書く

use fieldnum::fredholm::{self, Basis, Kernel};

use super::{Answer, Found, X, Y};
use crate::eval::{Params, Program};
use crate::functions::Func;
use crate::parser::{BinOp, Constant, Expr};

/// 解の大きさに対する残差が、これより小さくなれば止める
const GOAL: f64 = 1e-12;
/// 残差がこれより大きいままなら、解を出さない
const POOR: f64 = 1e-6;
/// $g$ の変化が解で何倍になるかの、数値で信じられる限り
const STIFF: f64 = 1e8;

/// 折れ目・跳びの起こる所で 0 になる式
#[derive(Debug)]
pub(crate) struct Kink {
    zero: Program,
    x: bool,
    y: bool,
}

/// 近似の解
#[derive(Debug, Clone)]
pub(crate) struct Near {
    pub basis: Basis,
    pub c: Vec<f64>,
    /// 点の数と、残差の最大
    pub tried: Vec<(usize, f64)>,
    /// $g$ の変化が解で何倍になりうるか
    pub growth: f64,
    /// 解の大きさ（残差を測った点での最大）
    pub size: f64,
    /// 端と折れ目へ向かって細かく切ったか
    pub graded: bool,
    /// 残差を測った点の数
    pub probes: usize,
    /// エンジンの文（区間ごとの多項式）
    pub text: String,
}

/// 式の中の、折れ目・跳び・特異点の起こりうる所
pub(super) fn kinks(e: &Expr, params: &Params) -> Vec<Kink> {
    let list = std::cell::RefCell::new(Vec::<Expr>::new());
    let push = |h: Expr| {
        let mut l = list.borrow_mut();
        if (h.uses_var(X) || h.uses_var(Y)) && !l.contains(&h) {
            l.push(h);
        }
    };
    let less = |a: &Expr, b: &Expr| Expr::Bin(BinOp::Sub, Box::new(a.clone()), Box::new(b.clone()));
    let wave = |a: Expr| Expr::Call(Func::Sin, vec![Expr::Bin(BinOp::Mul, Box::new(Expr::Const(Constant::Pi)), Box::new(a))]);
    e.rewrite(&|e| {
        match e {
            Expr::Call(Func::Min | Func::Max, a) if a.len() == 2 => push(less(&a[0], &a[1])),
            Expr::Call(Func::Mod, a) if a.len() == 2 => push(wave(Expr::Bin(BinOp::Div, Box::new(a[0].clone()), Box::new(a[1].clone())))),
            Expr::Call(Func::Floor | Func::Ceil, a) => push(wave(a[0].clone())),
            Expr::Call(Func::Sin | Func::Cos | Func::Exp | Func::Sinh | Func::Cosh | Func::Tanh | Func::Atan, _) => {}
            // abs・sign・根号・ln・場合分けの条件など: 引数が 0 になる所
            Expr::Call(_, a) => a.iter().for_each(|a| push(a.clone())),
            Expr::Bin(BinOp::Div, _, b) => push((**b).clone()),
            Expr::Bin(BinOp::Pow, b, k) if !matches!(**k, Expr::Num(n) if n.fract() == 0.0 && n >= 0.0) => push((**b).clone()),
            _ => {}
        }
        None
    });
    list.into_inner()
        .into_iter()
        .filter_map(|h| {
            let (x, y) = (h.uses_var(X), h.uses_var(Y));
            Program::compile_with(&h, &[X, Y], params).ok().map(|zero| Kink { zero, x, y })
        })
        .collect()
}

/// $f$ が 0 になる所（$[a,b]$ の中。符号の変わる所と、触れるだけの所）
fn zeros(f: &dyn Fn(&[f64]) -> Vec<f64>, a: f64, b: f64, out: &mut Vec<f64>) {
    const SCAN: usize = 129;
    let at: Vec<f64> = (0..SCAN).map(|k| a + (b - a) * k as f64 / (SCAN - 1) as f64).collect();
    let v = f(&at);
    let size = v.iter().filter(|v| v.is_finite()).fold(0.0, |m: f64, v| m.max(v.abs()));
    if size == 0.0 {
        return;
    }
    for k in 0..SCAN {
        if v[k] == 0.0 {
            out.push(at[k]);
        }
        if k + 1 < SCAN && v[k] * v[k + 1] < 0.0 {
            let (mut p, mut q, low) = (at[k], at[k + 1], v[k]);
            for _ in 0..60 {
                let m = (p + q) / 2.0;
                if f(&[m])[0] * low > 0.0 { p = m } else { q = m }
            }
            // 丸めで隣の数にずれないよう、値がいちばん 0 に近いもの
            let near = [p, (p + q) / 2.0, q];
            let v = f(&near);
            out.push((0..3).min_by(|i, j| v[*i].abs().total_cmp(&v[*j].abs())).map_or(p, |i| near[i]));
        }
        // 触れるだけの 0（√((x−y)²) など）
        if k > 0 && k + 1 < SCAN && v[k - 1] * v[k + 1] > 0.0 && v[k].abs() <= v[k - 1].abs() && v[k].abs() <= v[k + 1].abs() && v[k] != 0.0 {
            let (mut p, mut q) = (at[k - 1], at[k + 1]);
            for _ in 0..80 {
                let (m, n) = (p + (q - p) / 3.0, q - (q - p) / 3.0);
                let w = f(&[m, n]);
                if w[0].abs() <= w[1].abs() { q = n } else { p = m }
            }
            let m = (p + q) / 2.0;
            if f(&[m])[0].abs() <= 1e-13 * size {
                out.push(m);
            }
        }
    }
}

/// `x` を決めたときの、核の `y` の折れ目
pub(crate) fn cuts(f: &Found, x: f64) -> Vec<f64> {
    let mut out = Vec::new();
    for k in f.kinks.iter().filter(|k| k.y) {
        zeros(&|ys| batch(&k.zero, &vec![x; ys.len()], ys), f.ends.0, f.ends.1, &mut out);
    }
    out
}

fn batch(p: &Program, xs: &[f64], ys: &[f64]) -> Vec<f64> {
    let mut out = vec![0.0; xs.len()];
    p.eval_batch_real(&[xs, ys], &mut out);
    out
}

/// 解が折れうる所で分けた区間の端
pub(crate) fn breaks(f: &Found) -> Vec<f64> {
    let (a, b) = f.ends;
    let mut out = Vec::new();
    for k in f.kinks.iter().chain(&f.free_kinks).filter(|k| k.x) {
        // y によらないものは、そのまま。y も使うものは、折れ目が区間の端から入ってくる所
        let edges = if k.y { vec![a, b] } else { vec![a] };
        for y in edges {
            zeros(&|xs| batch(&k.zero, xs, &vec![y; xs.len()]), a, b, &mut out);
        }
    }
    let size = b - a;
    out.retain(|x| *x > a + 1e-9 * size && *x < b - 1e-9 * size);
    out.push(a);
    out.push(b);
    out.sort_by(f64::total_cmp);
    out.dedup_by(|p, q| (*p - *q).abs() < 1e-9 * size);
    out
}

/// 芯の計算に渡す核
pub(crate) fn with_kernel<T>(f: &Found, go: impl FnOnce(&Kernel, &dyn Fn(&[f64], &mut [f64])) -> T) -> T {
    let value = |xs: &[f64], ys: &[f64], out: &mut [f64]| f.kernel.eval_batch_real(&[xs, ys], out);
    let free = |xs: &[f64], out: &mut [f64]| f.free.eval_batch_real(&[xs], out);
    let grade = if matches!(&f.answer, Answer::Near(n) if n.graded) { GRADE } else { 0 };
    go(&Kernel { value: &value, cuts: &|x| cuts(f, x), grade }, &free)
}

/// 折れ目へ向かって積分を細かく切る回数（$3^{-30}\approx5\times10^{-15}$）と、端へ向かって小区間を切る回数
const GRADE: usize = 30;
const LEVELS: usize = 18;

/// 近似で解く
pub(super) fn answer(f: &Found) -> Result<Answer, String> {
    let whole = breaks(f);
    // 小区間を半分に分ける回数と、小区間ごとの点の数。None は、端と折れ目へ向かって細かく切る形
    let steps = [Some((0, 4)), Some((0, 8)), Some((0, 16)), Some((1, 16)), Some((2, 16)), None, Some((3, 16)), Some((4, 16))];
    let mut best: Option<(f64, Near, f64)> = None;
    let mut tried: Vec<(usize, f64)> = Vec::new();
    with_kernel(f, |k, g| {
        for step in steps {
            // 点を 2 倍にして残差がぐんと減っているなら、細かく切る形は試さずに続ける
            if step.is_none() && tried.len() >= 2 && tried[tried.len() - 1].1 < 0.02 * tried[tried.len() - 2].1 {
                continue;
            }
            let mut at = whole.clone();
            let degree = match step {
                Some((halves, degree)) => {
                    for _ in 0..halves {
                        at = at.windows(2).flat_map(|w| [w[0], (w[0] + w[1]) / 2.0]).chain([f.ends.1]).collect();
                    }
                    degree
                }
                None => {
                    at = fredholm::graded(&at, LEVELS);
                    12
                }
            };
            let basis = Basis { breaks: at, degree };
            let k = &Kernel { value: k.value, cuts: k.cuts, grade: if step.is_none() { GRADE } else { 0 } };
            let Some(s) = fredholm::solve(k, g, f.lambda, &basis) else {
                tried.push((basis.len(), f64::INFINITY));
                continue;
            };
            let at = fredholm::probes(&basis);
            let size = at.iter().map(|x| basis.value(&s.c, *x).abs()).fold(1e-300, f64::max);
            let r = fredholm::residual(k, g, f.lambda, &basis, &s.c, &at);
            tried.push((basis.len(), r));
            let better = best.as_ref().is_none_or(|b| r / size < b.0);
            // もう減らなくなったら（丸めの底）、それまでのいちばんよいもの
            let settled = !better && best.as_ref().is_some_and(|b| b.0 < 1e-9);
            if better {
                best = Some((r / size, Near { graded: step.is_none(), growth: s.growth, size, probes: at.len(), basis, c: s.c, tried: Vec::new(), text: String::new() }, s.growth));
            }
            // 残差のグラフがいつも 2 点以上になるように（λ = 0 を通るときに、グラフの欄が消えて下が動かない）
            if tried.len() < 2 {
                continue;
            }
            if settled || best.as_ref().is_some_and(|b| b.0 <= GOAL) || step.is_none() && best.as_ref().is_some_and(|b| b.0 < 1e-7) {
                break;
            }
        }
    });
    tried.sort_by_key(|t| t.0);
    let near_singular = || Answer::Unsure { why: "λ が固有値の逆数にちょうど重なるか、とても近い。わずかな丸めで答えが変わるので、解が無い・1 つに決まらない・大きな解がある、のどれかを数値では決められません".into() };
    match best {
        Some((_, _, growth)) if growth > STIFF => Ok(near_singular()),
        Some((r, mut n, _)) if r <= POOR => {
            n.tried = tried;
            n.text = text(&n);
            Ok(Answer::Near(n))
        }
        Some((_, n, _)) => Err(format!("この積分方程式は、求積の点を {} 個まで増やしても残差が小さくならないので、解を出しません（核か右辺に、積分しにくい特異点や速い振動があります）", tried.iter().map(|t| t.0).max().unwrap_or(n.basis.len()))),
        None if tried.is_empty() => Err("この積分方程式の核か右辺の値が、計算できません".into()),
        None => Ok(near_singular()),
    }
}

/// 小区間ごとの多項式の文 `@cases(…,a<=x<c;…,c<=x<=b)`
fn text(n: &Near) -> String {
    let powers = n.basis.powers(&n.c);
    let last = powers.len() - 1;
    let pieces: Vec<String> = powers
        .iter()
        .enumerate()
        .map(|(p, c)| {
            let (a, b) = (n.basis.breaks[p], n.basis.breaks[p + 1]);
            let size = c.iter().fold(0.0, |m: f64, v| m.max(v.abs()));
            let mut c: Vec<f64> = c.iter().map(|v| if v.abs() < 1e-17 * size { 0.0 } else { *v }).collect();
            while c.len() > 1 && c.last() == Some(&0.0) {
                c.pop();
            }
            let t = format!("({}*(x-({})))", 2.0 / (b - a), (a + b) / 2.0);
            let mut out = format!("({})", c[c.len() - 1]);
            for v in c.iter().rev().skip(1) {
                out = format!("({out}*{t}+({v}))");
            }
            format!("{out},{a}<=x{}{b}", if p == last { "<=" } else { "<" })
        })
        .collect();
    format!("@cases({})", pieces.join(";"))
}

impl Near {
    /// 点の数と残差の最大（いちばんよかったもの）
    pub fn residual(&self) -> f64 {
        self.tried.iter().find(|t| t.0 == self.basis.len()).map_or(f64::NAN, |t| t.1)
    }

    /// 解の誤差のめやす（解の大きさに対する割合）
    pub fn error(&self) -> f64 {
        self.residual() * self.growth.max(1.0) / self.size
    }

    /// `parts` は、核が a(x)b(y) の和に分かれたときの項の数
    pub fn note(&self, name: &str, parts: Option<usize>) -> String {
        let why = match parts {
            None => "核が a(x)b(y) の有限個の和に分かれない".to_string(),
            Some(n) => format!("核は {n} 個の a(x)b(y) の和だが、答えの式が書けないか長すぎる"),
        };
        format!("近似: {why}ので、{} 個の点で式が成り立つ {name} を求めました。解くのに使っていない {} 点での残差は最大 {}", self.basis.len(), self.probes, small(self.residual()))
    }
}

/// 小さい数の文 `3×10⁻¹³`
pub(crate) fn small(v: f64) -> String {
    if v == 0.0 {
        return "0".into();
    }
    if !v.is_finite() || (1e-3..1e4).contains(&v.abs()) {
        return format!("{:.3}", v);
    }
    let k = v.abs().log10().floor();
    let up: String = format!("{k}").chars().map(|c| match c { '-' => '⁻', '0'..='9' => ['⁰', '¹', '²', '³', '⁴', '⁵', '⁶', '⁷', '⁸', '⁹'][c as usize - '0' as usize], c => c }).collect();
    format!("{:.1}×10{up}", v / 10f64.powf(k))
}

/// 解いた文を、求積で元の式に入れて確かめる（`free` が偽なら、$g=0$ の式の解として）
pub(super) fn fits(f: &Found, text: &str, free: bool, params: &Params) -> bool {
    if f.ends.0.is_infinite() || f.ends.1.is_infinite() {
        return true;
    }
    let Ok(e) = crate::parser::parse(text) else { return false };
    let Ok((_, u)) = super::program(&e, &[X], params) else { return false };
    let base = breaks(f);
    let at = base.windows(2).flat_map(|w| [w[0], (w[0] + w[1]) / 2.0]).chain([f.ends.1]).collect();
    let basis = Basis { breaks: at, degree: 20 };
    with_kernel(f, |k, g| {
        let value = |xs: &[f64], out: &mut [f64]| u.eval_batch_real(&[xs], out);
        let c = basis.project(&value);
        // 解を多項式で表しきれない（特異点のある）ときは、比べられない
        let probe = fredholm::probes(&Basis { breaks: base.clone(), degree: 9 });
        let mut right = vec![0.0; probe.len()];
        value(&probe, &mut right);
        let size = right.iter().fold(1e-300, |m: f64, v| m.max(v.abs()));
        if probe.iter().zip(&right).any(|(x, v)| !v.is_finite() || (basis.value(&c, *x) - v).abs() > 1e-6 * size) {
            return right.iter().all(|v| v.is_finite());
        }
        let none = |_: &[f64], out: &mut [f64]| out.fill(0.0);
        let g: &dyn Fn(&[f64], &mut [f64]) = if free { g } else { &none };
        // 核が大きければ、打ち消し合いの丸めもその分大きい
        let (xs, ys): (Vec<f64>, Vec<f64>) = probe.iter().flat_map(|x| probe.iter().map(move |y| (*x, *y))).unzip();
        let top = batch(&f.kernel, &xs, &ys).into_iter().filter(|v| v.is_finite()).fold(0.0, |m: f64, v| m.max(v.abs()));
        fredholm::residual(k, g, f.lambda, &basis, &c, &probe) <= 1e-6 * size + 1e-9 * size * f.lambda.abs() * top * (f.ends.1 - f.ends.0)
    })
}

/// 作用素の固有値（絶対値の大きい順）。分かれる核は $A$ から、ほかは行列にして数値で
pub(crate) fn spectrum(f: &Found) -> Option<Vec<(f64, f64)>> {
    if let Some(e) = f.parts.as_ref().and_then(|p| p.eigenvalues()) {
        return Some(e);
    }
    if f.ends.0.is_infinite() || f.ends.1.is_infinite() {
        return None;
    }
    let basis = plain(f);
    let b = with_kernel(f, |k, _| fredholm::matrix(k, &basis));
    fredholm::eigenvalues(basis.len(), &b)
}

/// 固有値・特異値・くり返しに使う基底
pub(crate) fn plain(f: &Found) -> Basis {
    let at = breaks(f);
    let degree = (32 / (at.len() - 1)).max(8);
    Basis { breaks: at, degree }
}

/// くり返しが収束するか。収束しないことと、解が無いことは別
pub(super) fn iteration_note(f: &Found) -> String {
    let Some(top) = spectrum(f).map(|e| e.first().map_or(0.0, |z| z.0.hypot(z.1))) else {
        return "くり返し u₀ = g, uₙ₊₁ = g + λ∫Kuₙ が収束するかは、まだ決められません（解は、くり返しを使わずに求めています）".into();
    };
    let r = f.lambda.abs() * top;
    let head = "くり返し u₀ = g, uₙ₊₁ = g + λ∫Kuₙ は、";
    if (r - 1.0).abs() < 1e-9 {
        format!("{head}|λ|×（固有値の絶対値の最大）= 1 なので、ふつう収束しません。解があることとは別です")
    } else if r < 1.0 {
        format!("{head}|λ|×（固有値の絶対値の最大）= {} < 1 なので、この解に収束します", number(r))
    } else {
        format!("{head}|λ|×（固有値の絶対値の最大）= {} > 1 なので、ふつう収束しません。それでも解はこの 1 つです", number(r))
    }
}

/// 文に書く数（4 桁）
pub(crate) fn number(v: f64) -> String {
    if v != 0.0 && !(1e-3..1e5).contains(&v.abs()) {
        return small(v);
    }
    let digits = if v == 0.0 { 0 } else { (3 - v.abs().log10().floor() as i32).max(0) as usize };
    let t = format!("{v:.digits$}");
    if t.contains('.') { t.trim_end_matches('0').trim_end_matches('.').into() } else { t }
}
