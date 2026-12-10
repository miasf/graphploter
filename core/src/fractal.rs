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
//!
//! F2: 2D 表示の画素ごとの図。規則と初項を F1 の複素数の GLSL（[`crate::eval::glsl_complex_bundle`]）にし、
//! 決まった名前の関数 `vec2 fStart(vec2 q)`・`vec2 fStep(vec2 z, vec2 q)`（文書 3 の 2.5）を作る（[`escape_gpu`]）。
//! スライダーは定数に畳まずに uniform の `uParam` にする（$c$ を動かしても GLSL を作り直さない）。複素数のスライダーは実部・虚部の 2 つ。
//! 回数の上限・脱出半径・次数も uniform（画面の材質 `web/src/lib/fractalMaterial.ts`）。GLSL に移せない式は、
//! `plot` が CPU の基準の実装で予備の画像を作る（[`fallback_size`]）。

use crate::eval::{Params, Program};
use num_complex::Complex64 as C;
use crate::expand::ESCAPE_VARS;
use crate::parser::{BinOp, Constant, Expr};
use std::cell::RefCell;
use std::fmt::Write;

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
    escape_rule_parts(start, steps, params).map(|(r, _)| r)
}

/// [`escape_rule`] と、取り出した規則・初項の式（スライダーは名前のまま。[`escape_gpu`] が uniform にする）
fn escape_rule_parts(start: &Expr, steps: &Expr, params: &Params) -> Result<(EscapeRule, crate::expand::EscapeParts), String> {
    let parts = crate::expand::escape_parts(start, steps, params)?;
    let step = Program::compile_with(&parts.step, &ESCAPE_VARS, params)?;
    let start = Program::compile_with(&parts.start, &ESCAPE_VARS, params)?;
    crate::expand::note_params(step.used_params());
    crate::expand::note_params(start.used_params());
    Ok((EscapeRule { name: parts.name.clone(), step, start, max_iter: parts.max_iter }, parts))
}

/// 行 `@escape(z_0, N)` の初項と回数の引数
fn escape_args(source: &str) -> Result<(Expr, Expr), String> {
    let usage = "脱出時間は escape(z_0, 100) のように、初項と最大の回数を書いてください";
    let expr = crate::parser::parse_with(source, &crate::expand::names()).map_err(|e| e.to_string())?;
    let Expr::Op { op, args } = expr else { return Err(usage.into()) };
    let [start, steps] = args.as_slice() else { return Err(usage.into()) };
    if op != "escape" {
        return Err(usage.into());
    }
    Ok((start.clone(), steps.clone()))
}

/// 行 `@escape(z_0, N)` から [`escape_rule`]
pub fn escape_rule_of_line(source: &str, params: &Params) -> Result<EscapeRule, String> {
    let (start, steps) = escape_args(source)?;
    escape_rule(&start, &steps, params)
}

/// 行 `@escape(z_0, N)`（文書 3 の F0・F2）。図形のメッシュは作らない。2D 表示なら、画素ごとの図（[`EscapeScene`]）を
/// [`take_scene`] で `plot` に渡す。3D 表示では描かずに説明だけ
pub(crate) fn escape_line(source: &str, params: &Params, space: &crate::equation::Space) -> Result<crate::equation::Plot, String> {
    let (start, steps) = escape_args(source)?;
    let (rule, parts) = escape_rule_parts(&start, &steps, params)?;
    let d = degree(&rule.step);
    let order = if d >= 2 { format!("次数 {d}") } else { "次数なし".into() };
    crate::expand::set_kind(format!("脱出時間（{} の漸化式・{} 回まで・{order}）", rule.name, rule.max_iter));
    if !crate::equation::flat_view() {
        crate::expand::add_note("脱出時間の図は 2D 表示で描きます");
        return Ok(crate::equation::Plot::Multi(Vec::new()));
    }
    let gpu = escape_gpu(&parts.step, &parts.start, params, &space.complex_params);
    if gpu.is_err() {
        crate::expand::add_note("GPU に移せない関数を使うので、粗い画像で描きます");
    }
    SCENE.with(|s| *s.borrow_mut() = Some(EscapeScene { rule, degree: d, gpu }));
    Ok(crate::equation::Plot::Multi(Vec::new()))
}

/// 2D 表示の脱出時間の図（F2。[`escape_line`] が作り、`plot` が [`take_scene`] で受け取る）
#[derive(Debug, Clone)]
pub struct EscapeScene {
    /// CPU の基準の実装（スライダーは定数に畳んである。予備の画像・カーソルの下の点の値）
    pub rule: EscapeRule,
    /// 写像の次数（[`degree`]。0 なら整数の回数で塗る）
    pub degree: u32,
    /// GPU の GLSL。移せない式なら理由（`plot` が予備の画像を作る）
    pub gpu: Result<EscapeGpu, String>,
}

/// 脱出時間の GPU の GLSL（[`escape_gpu`]）
#[derive(Debug, Clone, PartialEq)]
pub struct EscapeGpu {
    /// `fStart`・`fStep` と、その下請け・uniform の宣言（`#version`・`precision` は付けない）
    pub glsl: String,
    /// uniform `uParam` の並び（複素数のスライダー `c` は `c`・`c.im` の 2 つ）
    pub params: Vec<String>,
    /// その今の値
    pub values: Vec<f64>,
}

thread_local! {
    /// 今の `plot` の脱出時間の図（[`escape_line`] が入れる）
    static SCENE: RefCell<Option<EscapeScene>> = const { RefCell::new(None) };
}

/// [`escape_line`] が作った図を取り出す（`plot` が、コンパイルの前に空にし、後で受け取る）
pub fn take_scene() -> Option<EscapeScene> {
    SCENE.with(|s| s.borrow_mut().take())
}

/// 脱出半径の既定（文書 3 の D3）
pub const DEFAULT_RADIUS: f64 = 256.0;

/// 予備の画像の画素の数（表示範囲の縦横の比に合わせ、約 400 × 300 = 12 万画素）
pub fn fallback_size(rect: [f64; 4]) -> (usize, usize) {
    let [x0, x1, y0, y1] = rect;
    let aspect = ((y1 - y0) / (x1 - x0)).abs();
    let aspect = if aspect.is_finite() && aspect > 0.0 { aspect.clamp(0.05, 20.0) } else { 0.75 };
    let w = (120_000.0 / aspect).sqrt().round().clamp(16.0, 1600.0);
    let h = (w * aspect).round().clamp(16.0, 1600.0);
    (w as usize, h as usize)
}

/// 規則と初項の式（[`crate::expand::EscapeParts`] の `step`・`start`。スライダーは名前のまま）を、GPU の GLSL にする（文書 3 の 2.5）。
/// 使っているスライダーは uniform の `uParam` にする（複素数のスライダー・値が複素数の名前は $p = p_{re} + i\,p_{im}$ の 2 つ）。
/// GLSL に移せない関数を使う式は `Err`
pub fn escape_gpu(step: &Expr, start: &Expr, params: &Params, complex: &[String]) -> Result<EscapeGpu, String> {
    let mut used = Vec::new();
    step.collect_vars(&mut used);
    start.collect_vars(&mut used);
    used.retain(|n| params.contains_key(n) && !ESCAPE_VARS.contains(&n.as_str()));
    used.sort();
    // uniform の名前・値と、命令列の変数の名前（複素数は 2 つの実数の変数に置き換える）
    let mut names = Vec::new();
    let mut values = Vec::new();
    let mut vars: Vec<String> = ESCAPE_VARS.iter().map(|s| s.to_string()).collect();
    let mut swap: Vec<(String, Expr)> = Vec::new();
    for n in &used {
        let v = params[n];
        if complex.contains(n) || v.im != 0.0 {
            let (re, im) = (format!("#re {n}"), format!("#im {n}"));
            let z = Expr::Bin(
                BinOp::Add,
                Box::new(Expr::Var(re.clone())),
                Box::new(Expr::Bin(BinOp::Mul, Box::new(Expr::Var(im.clone())), Box::new(Expr::Const(Constant::I)))),
            );
            swap.push((n.clone(), z));
            names.extend([n.clone(), format!("{n}.im")]);
            values.extend([v.re, v.im]);
            vars.extend([re, im]);
        } else {
            names.push(n.clone());
            values.push(v.re);
            vars.push(n.clone());
        }
    }
    let put = |e: &Expr| {
        e.rewrite(&|x| match x {
            Expr::Var(v) => swap.iter().find(|(n, _)| n == v).map(|(_, z)| z.clone()),
            _ => None,
        })
    };
    let mut consts = params.clone();
    for n in &used {
        consts.remove(n);
    }
    let var_refs: Vec<&str> = vars.iter().map(String::as_str).collect();
    let step = Program::compile_with(&put(step), &var_refs, &consts)?;
    let start = Program::compile_with(&put(start), &var_refs, &consts)?;
    let idx: Vec<usize> = (ESCAPE_VARS.len()..vars.len()).collect();
    let (body, lens) = crate::eval::glsl_complex_bundle(&[(&step, "fpStep"), (&start, "fpStart")], &idx)?;
    if lens.iter().any(|&n| n != ESCAPE_VARS.len()) {
        return Err("内部エラー: 脱出時間の GLSL の引数の数が合いません".into());
    }
    let mut glsl = String::from("// 脱出時間の規則 fStep と初項 fStart（計算エンジンが作った。文書 3 の F2）\n");
    if !names.is_empty() {
        let _ = writeln!(glsl, "uniform float uParam[{}];", names.len());
    }
    glsl.push_str(&body);
    glsl.push_str("vec2 fStart(vec2 q) {\n  float p[4];\n  p[0] = 0.0;\n  p[1] = 0.0;\n  p[2] = q.x;\n  p[3] = q.y;\n  return fpStart(p);\n}\n");
    glsl.push_str("vec2 fStep(vec2 z, vec2 q) {\n  float p[4];\n  p[0] = z.x;\n  p[1] = z.y;\n  p[2] = q.x;\n  p[3] = q.y;\n  return fpStep(p);\n}\n");
    Ok(EscapeGpu { glsl, params: names, values })
}

/// 行 `@escape(z_0, N)` の GPU の GLSL（テスト・道具用。定義は [`crate::expand::install`] したもの）。
/// `complex` は複素数のスライダーの名前
pub fn escape_gpu_of_line(source: &str, params: &Params, complex: &[String]) -> Result<EscapeGpu, String> {
    let (start, steps) = escape_args(source)?;
    let parts = crate::expand::escape_parts(&start, &steps, params)?;
    escape_gpu(&parts.step, &parts.start, params, complex)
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

/// 1 点 $(x, y)$ の、脱出した回数 $n$ と $\nu$（カーソルの下の点の値。F2）。脱出しなければ `None`
pub fn escape_count_at(rule: &EscapeRule, x: f64, y: f64, max_iter: u32, radius: f64, degree: u32) -> Option<(u32, f64)> {
    let n = escape_at(rule, x, y, max_iter, radius, 0);
    (n >= 0.0).then(|| (n as u32, escape_at(rule, x, y, max_iter, radius, degree)))
}
