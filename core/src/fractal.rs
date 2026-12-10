//! 式から描くフラクタル（文書 3 `docs/plan-fractal-hyperbolic.md`）。
//!
//! F0: 脱出時間の基準の実装（CPU）。平面の点ごとに、同じ規則 $z_{n+1} = R(z_n, x, y)$ を何度もくり返し、
//! $\lvert z_n\rvert$ が脱出半径 $R$ を超えた回数で色を付ける（超えない点は内側）。
//! くり返しは**くり返しのまま**計算する（項を式に展開しない。2.3）。規則と初項は、$z_n$ を $u + iv$ に置き換えた
//! 変数 $(u, v, x, y)$ の命令列（[`Program`]）にし、まだ脱出していない画素だけを詰めて [`Program::eval_batch`] で 1 回ずつ進める。
//!
//! 回数の数え方: 初項を $z_0$ として、$\lvert z_n\rvert > R$ になった最初の $n$（$0 \le n \le N$。$z_N$ まで調べる）。
//! $c = 1$・$R = 2$ なら $z_1 = 1$、$z_2 = 2$、$z_3 = 5$ で $n = 3$。値が NaN・$\infty$ になった画素も、その回で脱出したとみなす。
//! GPU の材質（F2）は同じ数え方にする。

use crate::eval::{Params, Program};
use num_complex::Complex64 as C;
use crate::expand::ESCAPE_VARS;
use crate::parser::Expr;

/// 脱出時間の規則（[`escape_rule`]）。命令列の変数はどちらも $(u, v, x, y)$（[`ESCAPE_VARS`]）で、スライダーは定数に畳んである
#[derive(Debug, Clone)]
pub struct EscapeRule {
    /// 数列の名前（`z`）
    pub name: String,
    /// 規則 $z_{n+1} = R(z_n, x, y)$（$z_n = u + iv$）
    pub step: Program,
    /// 初項 $z_0$（$u$・$v$ は使わない）
    pub start: Program,
    /// 式に書いた最大の回数 N
    pub max_iter: u32,
}

/// 脱出時間の画像（[`escape_raster`]）。画素 $(i, j)$ の値は `nu[j * w + i]`、$j = 0$ が下端（$y_0$ の側）の行
#[derive(Debug, Clone)]
pub struct EscapeRaster {
    pub w: usize,
    pub h: usize,
    /// 表示範囲 $[x_0, x_1, y_0, y_1]$
    pub rect: [f64; 4],
    /// なめらかにした回数 $\nu$（2.2）。脱出しない画素は $-1$
    pub nu: Vec<f32>,
}

/// `@escape(z_0, N)` の初項と回数から、規則と初項の命令列を作る（定義は [`crate::expand::install`] したもの）
pub fn escape_rule(start: &Expr, steps: &Expr, params: &Params) -> Result<EscapeRule, String> {
    let parts = crate::expand::escape_parts(start, steps, params)?;
    let step = Program::compile_with(&parts.step, &ESCAPE_VARS, params)?;
    let start = Program::compile_with(&parts.start, &ESCAPE_VARS, params)?;
    crate::expand::note_params(step.used_params());
    crate::expand::note_params(start.used_params());
    Ok(EscapeRule { name: parts.name, step, start, max_iter: parts.max_iter })
}

/// 行 `@escape(z_0, N)` から [`escape_rule`]
pub fn escape_rule_of_line(source: &str, params: &Params) -> Result<EscapeRule, String> {
    let usage = "脱出時間は escape(z_0, 100) のように、初項と最大の回数を書いてください";
    let expr = crate::parser::parse_with(source, &crate::expand::names()).map_err(|e| e.to_string())?;
    let Expr::Op { op, args } = expr else { return Err(usage.into()) };
    let [start, steps] = args.as_slice() else { return Err(usage.into()) };
    if op != "escape" {
        return Err(usage.into());
    }
    escape_rule(start, steps, params)
}

/// 行 `@escape(z_0, N)`（文書 3 の F0）。F0 では規則を確かめて説明を出すだけで、図は描かない（画素ごとの材質は F2）
pub(crate) fn escape_line(source: &str, params: &Params) -> Result<crate::equation::Plot, String> {
    let rule = escape_rule_of_line(source, params)?;
    let d = degree(&rule.step);
    let order = if d >= 2 { format!("次数 {d}") } else { "次数なし".into() };
    crate::expand::set_kind(format!("脱出時間（{} の漸化式・{} 回まで・{order}）", rule.name, rule.max_iter));
    crate::expand::add_note("図の表示はまだできません");
    Ok(crate::equation::Plot::Multi(Vec::new()))
}

/// 写像の次数 $d$（2.2）。$\lvert Z\rvert = 10^6$ と $10^7$ の同じ偏角の 2 点で $f(Z)$ を求め、
/// 傾き $\dfrac{\ln\lvert f(Z_2)\rvert - \ln\lvert f(Z_1)\rvert}{\ln 10}$ を偏角 8 つで調べる（$x = y = 0.1$）。
/// 8 つが $10^{-3}$ 以内でそろい、整数に $10^{-2}$ 以内なら、その整数。そろわなければ（$e^z + c$ など）0
/// （画面は整数の回数で塗る）。
///
/// 計画の $\dfrac{\ln\lvert f(Z)\rvert}{\ln\lvert Z\rvert}$（1 点）では、係数の分だけずれる（$0.5 z^5$ で $5 - \dfrac{\ln 2}{6 \ln 10} \approx 4.95$）ので、
/// 2 つの半径の差にした
pub fn degree(step: &Program) -> u32 {
    let (r1, r2) = (1e6_f64, 1e7_f64);
    let angles: Vec<f64> = (0..8).map(|j| std::f64::consts::TAU * (j as f64 + 0.25) / 8.0).collect();
    let mut us = Vec::with_capacity(16);
    let mut vs = Vec::with_capacity(16);
    for &r in &[r1, r2] {
        for &a in &angles {
            us.push(r * a.cos());
            vs.push(r * a.sin());
        }
    }
    let xs = vec![0.1; us.len()];
    let mut out = vec![C::new(0.0, 0.0); us.len()];
    step.eval_batch(&[&us, &vs, &xs, &xs], &mut out);
    let slopes: Vec<f64> = (0..8).map(|j| (out[8 + j].norm().ln() - out[j].norm().ln()) / (r2 / r1).ln()).collect();
    if slopes.iter().any(|s| !s.is_finite()) {
        return 0;
    }
    let lo = slopes.iter().copied().fold(f64::INFINITY, f64::min);
    let hi = slopes.iter().copied().fold(f64::NEG_INFINITY, f64::max);
    let mean = slopes.iter().sum::<f64>() / 8.0;
    if hi - lo > 1e-3 || (mean - mean.round()).abs() > 1e-2 || mean.round() < 0.0 || mean.round() > 1e6 {
        return 0;
    }
    mean.round() as u32
}

/// 脱出した回数 $n$ と $\lvert z_n\rvert^2$ から、なめらかにした回数 $\nu = n + 1 - \log_d\!\left(\dfrac{\ln\lvert z_n\rvert}{\ln R}\right)$（2.2）。
/// $d < 2$・$R \le 1$・値が有限でないときは整数の $n$
fn smooth(n: u32, r2: f64, radius: f64, degree: u32) -> f32 {
    if degree < 2 || radius <= 1.0 || !r2.is_finite() {
        return n as f32;
    }
    let ratio = 0.5 * r2.ln() / radius.ln();
    (f64::from(n) + 1.0 - ratio.ln() / f64::from(degree).ln()) as f32
}

/// 点 $(x_k, y_k)$ ごとの $\nu$（[`EscapeRaster::nu`] と同じ値。脱出しなければ $-1$）。
/// まだ脱出していない点だけを詰めた配列で、規則を 1 回ずつ進める
pub fn escape_values(rule: &EscapeRule, xs: &[f64], ys: &[f64], max_iter: u32, radius: f64, degree: u32) -> Vec<f32> {
    assert_eq!(xs.len(), ys.len());
    let n = xs.len();
    let mut nu = vec![-1.0_f32; n];
    let zeros = vec![0.0; n];
    let mut out = vec![C::new(0.0, 0.0); n];
    rule.start.eval_batch(&[&zeros, &zeros, xs, ys], &mut out);
    // まだ脱出していない点（番号と、z の実部・虚部、座標）
    let mut idx: Vec<usize> = (0..n).collect();
    let mut u: Vec<f64> = out.iter().map(|z| z.re).collect();
    let mut v: Vec<f64> = out.iter().map(|z| z.im).collect();
    let mut x = xs.to_vec();
    let mut y = ys.to_vec();
    let r2max = radius * radius;
    for k in 0..=max_iter {
        // z_k を調べ、脱出した点を外す（NaN も外す: !(r2 <= R²)）
        let mut m = 0;
        for i in 0..idx.len() {
            let r2 = u[i] * u[i] + v[i] * v[i];
            if !(r2 <= r2max) {
                nu[idx[i]] = smooth(k, r2, radius, degree);
            } else {
                idx[m] = idx[i];
                u[m] = u[i];
                v[m] = v[i];
                x[m] = x[i];
                y[m] = y[i];
                m += 1;
            }
        }
        for a in [&mut u, &mut v, &mut x, &mut y] {
            a.truncate(m);
        }
        idx.truncate(m);
        if m == 0 || k == max_iter {
            break;
        }
        rule.step.eval_batch(&[&u, &v, &x, &y], &mut out[..m]);
        for (i, z) in out[..m].iter().enumerate() {
            u[i] = z.re;
            v[i] = z.im;
        }
    }
    nu
}

/// 表示範囲 `rect` $= [x_0, x_1, y_0, y_1]$ を $w \times h$ 画素に分け、画素の中心で $\nu$ を計算する（2.2）
pub fn escape_raster(rule: &EscapeRule, rect: [f64; 4], w: usize, h: usize, max_iter: u32, radius: f64, degree: u32) -> EscapeRaster {
    let [x0, x1, y0, y1] = rect;
    let (dx, dy) = ((x1 - x0) / w as f64, (y1 - y0) / h as f64);
    let mut xs = Vec::with_capacity(w * h);
    let mut ys = Vec::with_capacity(w * h);
    for j in 0..h {
        let y = y0 + (j as f64 + 0.5) * dy;
        for i in 0..w {
            xs.push(x0 + (i as f64 + 0.5) * dx);
            ys.push(y);
        }
    }
    let nu = escape_values(rule, &xs, &ys, max_iter, radius, degree);
    EscapeRaster { w, h, rect, nu }
}

/// 1 点 $(x, y)$ の $\nu$（カーソルの下の点の値。脱出しなければ $-1$）
pub fn escape_at(rule: &EscapeRule, x: f64, y: f64, max_iter: u32, radius: f64, degree: u32) -> f64 {
    f64::from(escape_values(rule, &[x], &[y], max_iter, radius, degree)[0])
}
