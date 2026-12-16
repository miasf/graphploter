//! 留数と留数定理（`docs/plan-locus-complex-integral.md` の Z3）。
//!
//! 留数 $\operatorname{Res}_{z=a} f = \frac{1}{2\pi i}\oint_{\lvert z-a\rvert=\rho} f\,dz$ を、円周の台形則
//! $\frac{\rho}{N}\sum_k f(a + \rho e^{i\theta_k})\,e^{i\theta_k}$（$\theta_k = 2\pi k/N$）で求める。被積分関数は $\theta$ の周期関数なので、
//! $f$ が $0 < \lvert z - a\rvert < R$ で正則なら、誤差は $(\rho/R)^N$ の速さで減る（真性特異点 $e^{1/z}$ でも同じ）。
//!
//! 半径 $\rho$ は、ほかの特異点までの距離の半分（呼ぶ側が一覧を渡す。Z2 の特異点探しとつなぐまでは空でよい）と 1 の小さい方から始め、
//! 半分にしていく。円の中にほかの特異点があると半径で値が変わるので、続く半径で値がそろう所のうち、いちばん小さい半径の側の
//! 並びの値を採る（$10^{-6}$ まで。一覧が無くても、近くのほかの極を囲んだ大きい円の値は採らない）。
//! 確かめ: $f$ が四則と初等関数でできていて、$a$ の近くで $P/Q$ の形（$P$・$Q$ は解析的）なら、ローラン展開の係数 $c_{-1}$ を
//! べき級数（[`crate::series::taylor`]）の割り算で求める。台形則の値と $10^{-10}$ 以内で合えばこちらを採る（`exact`）。
//!
//! 留数定理: 閉じた経路 $\gamma$ と、その近くの特異点 $a_k$ の一覧から
//! $\oint_\gamma f\,dz = 2\pi i\sum_k \operatorname{ind}_\gamma(a_k)\operatorname{Res}_{z=a_k} f$（[`theorem`]）。
//! 特異点の一覧は引数で受け取る（Z2 の特異点探しの結果を渡す所は `expand.rs` の複素積分。まだつないでいない）

use crate::contour::{winding, Contour};
use crate::eval::{Params, Program};
use crate::functions::Func;
use crate::parser::{BinOp, Constant, Expr};
use num_complex::Complex64 as C;
use std::f64::consts::PI;

/// 留数の値
#[derive(Debug, Clone, Copy)]
pub struct Residue {
    pub value: C,
    /// ローラン展開の係数（べき級数の割り算）で確かめた値なら true。false は台形則の数値の値
    pub exact: bool,
    /// 台形則に使った円の半径
    pub radius: f64,
}

/// 2 つの半径の値がそろったか
fn agree(p: Option<C>, v: Option<C>) -> bool {
    matches!((p, v), (Some(p), Some(v)) if (v - p).norm() <= 1e-9 * (1.0 + p.norm()))
}

/// 台形則の点の数の上限（$2^{16}$）
const MAX_POINTS: usize = 1 << 16;

/// 点 `a` での留数 $\operatorname{Res}_{z=a} f$。`f` は展開した後の式（`zvar` が複素数の変数）。`others` は `a` 以外の特異点
/// （半径をその距離の半分より小さくする。空でもよい）
pub fn residue(f: &Expr, zvar: &str, a: C, others: &[C], params: &Params) -> Result<Residue, String> {
    let (xv, yv) = ("#rx", "#ry");
    let z = crate::diff::add(Expr::Var(xv.into()), crate::diff::mul(Expr::Const(Constant::I), Expr::Var(yv.into())));
    let g = f.substitute(&|v: &str| (v == zvar).then(|| z.clone()));
    let prog = Program::compile_with(&g, &[xv, yv], params)?;
    let Some((radius, value)) = on_circles(&prog, a, others) else {
        // 極の近くで分母が打ち消し合う式（z/(1 − cos z)・1/(z − sin z)）は、分母が丸めで 0 になる所（|z| ≲ 10⁻⁸）を偽の特異点として拾い、
        // 円が小さくなりすぎて求まらない（#274）。ごく近い（10⁻⁶ 以内）ほかの特異点を除いて円を取り直し、ローラン展開の値と合うときだけ採る
        // （本当にごく近い極があれば、円は 2 つの極を囲んで留数の和になり、a のローラン展開の値と合わない）
        let far: Vec<C> = others.iter().copied().filter(|s| (s - a).norm() > 1e-6 * (1.0 + a.norm())).collect();
        if far.len() < others.len() {
            if let (Some((radius, value)), Some(x)) = (on_circles(&prog, a, &far), laurent_residue(f, zvar, a, params)) {
                if (x - value).norm() <= 1e-10 * (1.0 + x.norm()) {
                    return Ok(Residue { value: x, exact: true, radius });
                }
            }
        }
        return Err(format!(
            "z = {} の留数が求められません（そのまわりで 1 つの値の関数になっていない・特異点が集まっているなど）",
            show(a)
        ));
    };
    if let Some(x) = laurent_residue(f, zvar, a, params) {
        if (x - value).norm() <= 1e-10 * (1.0 + x.norm()) {
            return Ok(Residue { value: x, exact: true, radius });
        }
        // 正確な値の道と円の値が合わない: 円がほかの特異点を囲んでいる（見つけられなかったごく近い極など）。黙って円の値を返さない
        if (x - value).norm() > 1e-6 * (1.0 + x.norm()) {
            return Err(format!(
                "z = {} の留数が確かめられません（ごく近くにほかの特異点があるようです。円の値 {} とローラン展開の値 {} が合いません）",
                show(a),
                show(value),
                show(x)
            ));
        }
    }
    // 台形則の値の精度は 10⁻¹² ほどなので、それより十分小さい実部・虚部（丸めの残り 10⁻¹⁸ など）は 0 にする
    let tiny = 1e-13 * value.norm().max(1.0);
    let snap = |v: f64| if v.abs() <= tiny { 0.0 } else { v };
    Ok(Residue { value: C::new(snap(value.re), snap(value.im)), exact: false, radius })
}

/// 半径を変えた円の上の台形則で、値がそろう所の (半径, 値)。そろわなければ None
fn on_circles(prog: &Program, a: C, others: &[C]) -> Option<(f64, C)> {
    let nearest = others.iter().map(|s| (s - a).norm()).filter(|d| *d > 0.0).fold(f64::INFINITY, f64::min);
    let mut rho = (nearest / 2.0).min(1.0);
    // いちばん小さい半径。ほかの特異点がそれより近ければ、その距離の 1/8 まで下げる（下げないと、どの円も 2 つの極を囲み、
    // 留数の和（1/(z(z − 10⁻⁷)) なら 0）で値がそろって、黙って違う値を返す）
    let floor = (1e-6 * a.norm().max(1.0)).min(nearest / 8.0);
    // 半径ごとの値（求まらなければ None）。大きい半径から
    let mut vals: Vec<(f64, Option<C>)> = Vec::new();
    while rho >= floor {
        vals.push((rho, trapezoid(prog, a, rho)));
        // 値がそろった後、3 つ続けて求まらなければ（真性特異点の小さい円の桁あふれ・桁落ち）、その先も求まらない
        let found = vals.windows(2).any(|w| agree(w[0].1, w[1].1));
        if found && vals.len() >= 3 && vals[vals.len() - 3..].iter().all(|(_, v)| v.is_none()) {
            break;
        }
        rho /= 2.0;
    }
    // 続く半径で値がそろう所のうち、いちばん小さい半径の側の並び（大きい円はほかの特異点を囲んでいることがある）の、
    // いちばん大きい半径の値（小さい円は、高い位数の極で桁落ちする）
    let mut k = (1..vals.len()).rev().find(|&k| agree(vals[k - 1].1, vals[k].1))?;
    while k >= 2 && agree(vals[k - 2].1, vals[k - 1].1) {
        k -= 1;
    }
    Some((vals[k - 1].0, vals[k - 1].1?))
}

/// 円 $\lvert z - a\rvert = \rho$ の上の台形則。点を倍にしていき、続く 2 回の差が $10^{-12}(1 + \lvert 値\rvert)$ 以下で止める
fn trapezoid(prog: &Program, a: C, rho: f64) -> Option<C> {
    let mut prev: Option<C> = None;
    let mut n = 64;
    while n <= MAX_POINTS {
        let units: Vec<C> = (0..n).map(|k| C::from_polar(1.0, 2.0 * PI * k as f64 / n as f64)).collect();
        let xs: Vec<f64> = units.iter().map(|u| a.re + rho * u.re).collect();
        let ys: Vec<f64> = units.iter().map(|u| a.im + rho * u.im).collect();
        let mut out = vec![C::new(0.0, 0.0); n];
        prog.eval_batch(&[&xs, &ys], &mut out);
        if out.iter().any(|v| !v.re.is_finite() || !v.im.is_finite()) {
            return None;
        }
        let v = out.iter().zip(&units).map(|(f, u)| f * u).sum::<C>() * (rho / n as f64);
        if let Some(p) = prev {
            if (v - p).norm() <= 1e-12 * (1.0 + v.norm()) {
                return Some(v);
            }
        }
        prev = Some(v);
        n *= 2;
    }
    None
}

/// ローラン級数の切れ端: $\sum_{j} c_j (z - a)^{v + j}$（`c` は使える所まで）
struct Laurent {
    v: i32,
    c: Vec<C>,
}

/// 級数の次数（割り算で先頭の 0 を落とすと短くなる）
const ORDER: usize = 24;

/// 確かめの道: ローラン展開の $(z-a)^{-1}$ の係数。四則・整数のべき以外の節は、解析的な部分としてべき級数を使う。求まらなければ None
fn laurent_residue(f: &Expr, zvar: &str, a: C, params: &Params) -> Option<C> {
    let value = |e: &Expr| -> Option<C> {
        let p = Program::compile_with(e, &[], params).ok()?;
        let mut o = [C::new(0.0, 0.0)];
        p.eval_batch(&[], &mut o);
        Some(o[0]).filter(|v| v.re.is_finite() && v.im.is_finite())
    };
    let l = laurent(f, zvar, a, &value)?;
    let k = -1 - l.v;
    if k < 0 {
        return Some(C::new(0.0, 0.0));
    }
    l.c.get(k as usize).copied()
}

fn laurent(e: &Expr, zvar: &str, a: C, value: &dyn Fn(&Expr) -> Option<C>) -> Option<Laurent> {
    if !e.uses_var(zvar) {
        return Some(Laurent { v: 0, c: crate::series::taylor(e, zvar, a, ORDER, value)? });
    }
    match e {
        Expr::Neg(u) => {
            let l = laurent(u, zvar, a, value)?;
            Some(Laurent { v: l.v, c: l.c.into_iter().map(|c| -c).collect() })
        }
        Expr::Bin(op @ (BinOp::Add | BinOp::Sub), l, r) => {
            let (p, q) = (laurent(l, zvar, a, value)?, laurent(r, zvar, a, value)?);
            let v = p.v.min(q.v);
            let top = (p.v + p.c.len() as i32).min(q.v + q.c.len() as i32);
            let at = |s: &Laurent, k: i32| if k < s.v { C::new(0.0, 0.0) } else { s.c[(k - s.v) as usize] };
            let sign = if *op == BinOp::Add { 1.0 } else { -1.0 };
            Some(Laurent { v, c: (v..top).map(|k| at(&p, k) + at(&q, k) * sign).collect() })
        }
        Expr::Bin(BinOp::Mul, l, r) => Some(times(&laurent(l, zvar, a, value)?, &laurent(r, zvar, a, value)?)),
        Expr::Bin(BinOp::Div, l, r) => over(&laurent(l, zvar, a, value)?, &laurent(r, zvar, a, value)?),
        Expr::Bin(BinOp::Pow, l, r) if !r.uses_var(zvar) => {
            let p = value(r)?;
            if p.im != 0.0 || p.re.fract() != 0.0 || p.re.abs() > 64.0 {
                return analytic(e, zvar, a, value);
            }
            let base = laurent(l, zvar, a, value)?;
            let mut w = Laurent { v: 0, c: crate::series::taylor(&Expr::Num(1.0), zvar, a, ORDER, value)? };
            for _ in 0..p.re.abs() as usize {
                w = times(&w, &base);
            }
            if p.re < 0.0 {
                let one = Laurent { v: 0, c: w.c.iter().enumerate().map(|(k, _)| C::new(if k == 0 { 1.0 } else { 0.0 }, 0.0)).collect() };
                return over(&one, &w);
            }
            Some(w)
        }
        Expr::Call(Func::Csc | Func::Sec | Func::Cot | Func::Tan | Func::Tanh, args) if args.len() == 1 => {
            // 1/sin などは、割り算の形にして極を数える
            let u = args[0].clone();
            let (num, den) = match e {
                Expr::Call(Func::Csc, _) => (Expr::Num(1.0), Expr::Call(Func::Sin, vec![u])),
                Expr::Call(Func::Sec, _) => (Expr::Num(1.0), Expr::Call(Func::Cos, vec![u])),
                Expr::Call(Func::Cot, _) => (Expr::Call(Func::Cos, vec![u.clone()]), Expr::Call(Func::Sin, vec![u])),
                Expr::Call(Func::Tan, _) => (Expr::Call(Func::Sin, vec![u.clone()]), Expr::Call(Func::Cos, vec![u])),
                _ => (Expr::Call(Func::Sinh, vec![u.clone()]), Expr::Call(Func::Cosh, vec![u])),
            };
            over(&laurent(&num, zvar, a, value)?, &laurent(&den, zvar, a, value)?)
        }
        _ => analytic(e, zvar, a, value),
    }
}

/// 中身が a で解析的な節（初等関数の呼び出しなど）: べき級数
fn analytic(e: &Expr, zvar: &str, a: C, value: &dyn Fn(&Expr) -> Option<C>) -> Option<Laurent> {
    Some(Laurent { v: 0, c: crate::series::taylor(e, zvar, a, ORDER, value)? })
}

fn times(p: &Laurent, q: &Laurent) -> Laurent {
    let n = p.c.len().min(q.c.len());
    Laurent { v: p.v + q.v, c: (0..n).map(|k| (0..=k).map(|j| p.c[j] * q.c[k - j]).sum()).collect() }
}

/// 割り算。分母の先頭の、丸めの分だけの 0（sin z の z = π での値 1.2 × 10⁻¹⁶）を落として、極の位数を数える。
/// 0 とみなすかは、変数の目盛りをそろえた係数 $c_k/\rho^k$（$\rho = \max_{k \ge 1}\lvert c_k\rvert^{1/k}$。$e^{50z}$ のように係数が
/// 次数とともに大きく育つ級数でも、どの係数も 1 以下になる）で比べる。そろえないと、高い次数の大きな係数（$z e^{50z}$ の 24 次で
/// $4.6\times10^{16}$）の $10^{-12}$ 倍より小さい本物の先頭の係数を捨てて、極の位数を誤る（#304）
fn over(p: &Laurent, q: &Laurent) -> Option<Laurent> {
    let rho = q.c.iter().enumerate().skip(1).fold(0.0f64, |m, (k, c)| m.max(c.norm().powf(1.0 / k as f64)));
    let rho = if rho > 0.0 && rho.is_finite() { rho } else { 1.0 };
    let scaled: Vec<f64> = q.c.iter().enumerate().map(|(k, c)| if k == 0 { c.norm() } else { (c.norm().powf(1.0 / k as f64) / rho).powi(k as i32) }).collect();
    let scale = scaled.iter().fold(0.0f64, |m, &c| m.max(c));
    let lead = scaled.iter().position(|&c| c > 1e-12 * scale)?;
    let den = &q.c[lead..];
    let n = p.c.len().min(den.len());
    if n == 0 {
        return None;
    }
    let mut w = vec![C::new(0.0, 0.0); n];
    for k in 0..n {
        let s: C = (1..=k).map(|j| den[j] * w[k - j]).sum();
        w[k] = (p.c[k] - s) / den[0];
    }
    Some(Laurent { v: p.v - q.v - lead as i32, c: w })
}

/// 留数定理の表の 1 行
#[derive(Debug, Clone, Copy)]
pub struct TheoremRow {
    /// 特異点 $a_k$
    pub at: C,
    pub residue: Residue,
    /// 回転数 $\operatorname{ind}_\gamma(a_k)$
    pub index: i64,
}

/// 留数定理の値 $2\pi i\sum_k \operatorname{ind}_\gamma(a_k)\operatorname{Res}_{z=a_k} f$ と、その内訳（回転数が 0 でない特異点だけ）
#[derive(Debug, Clone)]
pub struct Theorem {
    pub rows: Vec<TheoremRow>,
    pub value: C,
}

/// 閉じた経路 `c` の上の $\oint f\,dz$ を、留数定理で求める。`singular` は $f$ の特異点の一覧（経路の外のものが混ざっていてよい。
/// 回転数 0 の点は内訳に入れない）。経路の上の特異点・閉じていない経路は誤り
pub fn theorem(c: &Contour, f: &Expr, zvar: &str, singular: &[C], params: &Params) -> Result<Theorem, String> {
    let mut rows = Vec::new();
    for (k, &s) in singular.iter().enumerate() {
        let index = winding(c, s, params).map_err(|e| format!("特異点 z = {} で: {e}", show(s)))?;
        if index == 0 {
            continue;
        }
        let others: Vec<C> = singular.iter().enumerate().filter(|(j, _)| *j != k).map(|(_, &o)| o).collect();
        rows.push(TheoremRow { at: s, residue: residue(f, zvar, s, &others, params)?, index });
    }
    let sum: C = rows.iter().map(|r| r.residue.value * r.index as f64).sum();
    Ok(Theorem { rows, value: C::new(0.0, 2.0 * PI) * sum })
}

impl Theorem {
    /// 画面へ渡す並び `[Re a, Im a, Re Res, Im Res, ind, …]`（Z4 で `MeshResult` の `residues` にする）
    pub fn flat(&self) -> Vec<f64> {
        self.rows.iter().flat_map(|r| [r.at.re, r.at.im, r.residue.value.re, r.residue.value.im, r.index as f64]).collect()
    }

    /// 説明の LaTeX: $\oint_\gamma f\,dz = 2\pi i\sum_k \operatorname{ind}_\gamma(a_k)\operatorname{Res}_{z=a_k} f = 2\pi i\,(\dots) = 値$。
    /// 数値の値の留数（ローラン展開で確かめられなかったもの）には「数値」と添える
    pub fn latex(&self) -> String {
        let head = r"2\pi i\sum_k \operatorname{ind}_\gamma(a_k)\operatorname{Res}_{z=a_k} f";
        if self.rows.is_empty() {
            return format!(r"{head} = 0\quad\text{{（経路の中に特異点がない）}}");
        }
        let terms: Vec<String> = self
            .rows
            .iter()
            .map(|r| {
                let note = if r.residue.exact { "" } else { r"\,\text{（数値）}" };
                let ind = if r.index == 1 { String::new() } else { format!(r"{}\cdot ", r.index) };
                format!(r"{ind}\operatorname{{Res}}_{{z={}}} f{note}", show(r.at))
            })
            .collect();
        // 項が 1 つで回転数 1 なら、値に括弧を付けない（2πi((−0.5)) にしない）
        let bare = self.rows.len() == 1 && self.rows[0].index == 1;
        let values: Vec<String> = self
            .rows
            .iter()
            .map(|r| if bare { show(r.residue.value) } else { format!("{}({})", if r.index == 1 { String::new() } else { format!(r"{}\cdot", r.index) }, show(r.residue.value)) })
            .collect();
        format!(r"{head} = 2\pi i\left({}\right) = 2\pi i\left({}\right) = {}", terms.join(" + "), values.join(" + "), show(self.value))
    }
}

/// 複素数の短い表示（説明・誤りの文言。12 桁で丸めて、0 の部分は書かない）
fn show(z: C) -> String {
    let r = |v: f64| {
        let s = format!("{:.12}", v);
        let s = s.trim_end_matches('0').trim_end_matches('.').to_string();
        if s == "-0" { "0".to_string() } else { s }
    };
    let tiny = 1e-12 * z.norm().max(1.0);
    let (re, im) = (if z.re.abs() <= tiny { 0.0 } else { z.re }, if z.im.abs() <= tiny { 0.0 } else { z.im });
    match (re == 0.0, im == 0.0) {
        (_, true) => r(re),
        (true, false) if im == 1.0 => "i".into(),
        (true, false) if im == -1.0 => "-i".into(),
        (true, false) => format!("{}i", r(im)),
        (false, false) => format!("{} {} {}i", r(re), if im < 0.0 { "-" } else { "+" }, r(im.abs())),
    }
}
