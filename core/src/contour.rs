//! 複素平面の経路（`docs/plan-locus-complex-integral.md` の Z1）。
//!
//! 複素積分 $\int_C f(z)\,dz$ を、経路 $C$ を媒介変数 $t$ で書いた片 $\gamma_k(t)$（$a_k \le t \le b_k$）に分けて、
//! 1 変数の積分の和 $\sum_k \int_{a_k}^{b_k} f(\gamma_k(t))\,\gamma_k'(t)\,dt$ に落とす（`|dz|` なら $\lvert\gamma_k'(t)\rvert$）。
//! $\gamma'$ は記号微分（[`crate::diff::diff`]）。経路の読み取り（どの書き方が複素数の経路か）は、定義・パラメータの値が要るので
//! 展開の段（`expand.rs` の `complex_path`）で行い、ここでは経路の形から片を作るだけ。
//!
//! 経路の書き方（計算エンジンの文字列。`latex.ts` が写す）:
//! - 円 `@intset(z, abs(z − a) = r; {d_z})(f)`: $\gamma(t) = a + r e^{it}$、$0 \le t \le 2\pi$（反時計回り）
//! - 媒介変数 `@intset(e^(it), 0 ≤ t ≤ 2π; {d_z})(f)`
//! - 線分 `@int(z, a, b)(f)`（端が複素数）・`@intset(z, a ≤ z ≤ b; {d_z})(f)`（端が複素数）
//! - 折れ線 `@intset([z₀, z₁, …]; {d_z})(f)`
//! - 名前で定義した経路 `@intset({gamma}; {d_z})(f)`（`γ(t) = …` の定義。範囲は $0 \le t \le 2\pi$）
//! - 弧長 `|dz|` は印 `{absd_z}`

use crate::diff::{add, diff, div, mul, sub};
use crate::functions::Func;
use crate::parser::{Constant, Expr};

/// 経路の媒介変数の名前（利用者が書けない名前。被積分関数の中の `t` とぶつからない）
pub const PATH_VAR: &str = "#t";

/// 複素積分の変数（`dz` の z）。範囲の積分（`@intset`）では、経路が複素数の書き方のときだけ、z を座標ではなく束縛変数にする
pub const COMPLEX_VAR: &str = "z";

/// 経路の 1 片: $\gamma(t)$（`var` の式）と $\gamma'(t)$、範囲 $a \le t \le b$（端はパラメータを使ってよい式）
#[derive(Debug, Clone)]
pub struct Piece {
    pub gamma: Expr,
    pub dgamma: Expr,
    pub var: String,
    pub a: Expr,
    pub b: Expr,
}

/// 経路の形（説明と、後の段階（Z2〜Z4）の描き方のため）
#[derive(Debug, Clone, PartialEq)]
pub enum Shape {
    /// 円 $\lvert z - a\rvert = r$（反時計回り）
    Circle,
    /// 媒介変数で書いた曲線
    Param,
    /// 線分
    Segment,
    /// 折れ線（点の数）
    Polyline(usize),
    /// 名前で定義した経路
    Named(String),
}

#[derive(Debug, Clone)]
pub struct Contour {
    pub pieces: Vec<Piece>,
    pub shape: Shape,
}

/// 経路の名前の表示（`gamma` → γ。文言に出すため）
pub fn name_label(name: &str) -> String {
    const GREEK: &[(&str, &str)] = &[
        ("gamma", "γ"), ("Gamma", "Γ"), ("alpha", "α"), ("beta", "β"), ("delta", "δ"), ("sigma", "σ"), ("omega", "ω"),
        ("Omega", "Ω"), ("Delta", "Δ"), ("Sigma", "Σ"), ("Phi", "Φ"), ("Psi", "Ψ"), ("Lambda", "Λ"), ("Theta", "Θ"),
    ];
    GREEK.iter().find(|(k, _)| *k == name).map(|(_, v)| v.to_string()).unwrap_or_else(|| name.to_string())
}

fn n(v: f64) -> Expr {
    Expr::Num(v)
}

fn i() -> Expr {
    Expr::Const(Constant::I)
}

fn var() -> Expr {
    Expr::Var(PATH_VAR.into())
}

/// $\gamma$（`PATH_VAR` の式）から片を作る（$\gamma'$ は記号微分）
pub fn piece(gamma: Expr, a: Expr, b: Expr) -> Result<Piece, String> {
    let dgamma = diff(&gamma, PATH_VAR)?;
    Ok(Piece { gamma, dgamma, var: PATH_VAR.into(), a, b })
}

/// 円 $\lvert c z + d\rvert = r$（`arg` は $c z + d$、`zvar` の 1 次式）。$c z + d = r e^{it}$ を解いて
/// $\gamma(t) = (r e^{it} - d) / c$、$0 \le t \le 2\pi$（$c$ で割っても向きは変わらないので反時計回り）。
/// `arg` が `zvar` の 1 次式でなければ None
pub fn circle(arg: &Expr, r: &Expr, zvar: &str) -> Result<Option<Contour>, String> {
    if !arg.uses_var(zvar) || r.uses_var(zvar) {
        return Ok(None);
    }
    let Ok(c) = diff(arg, zvar) else { return Ok(None) };
    if c.uses_var(zvar) || matches!(c, Expr::Num(v) if v == 0.0) {
        return Ok(None);
    }
    let d = arg.substitute(&|v: &str| (v == zvar).then(|| n(0.0)));
    let unit = Expr::Call(Func::Exp, vec![mul(i(), var())]);
    let gamma = div(sub(mul(r.clone(), unit), d), c);
    Ok(Some(Contour { pieces: vec![piece(gamma, n(0.0), mul(n(2.0), Expr::Const(Constant::Pi)))?], shape: Shape::Circle }))
}

/// 線分 $\gamma(t) = p + t(q - p)$、$0 \le t \le 1$
fn segment_piece(p: &Expr, q: &Expr) -> Result<Piece, String> {
    piece(add(p.clone(), mul(var(), sub(q.clone(), p.clone()))), n(0.0), n(1.0))
}

/// 折れ線（点が 2 つなら線分）
pub fn polyline(points: &[Expr]) -> Result<Contour, String> {
    if points.len() < 2 {
        return Err("折れ線の経路には、点を 2 つ以上並べてください（例: 0 → 1 → 1 + i）".into());
    }
    let pieces = points.windows(2).map(|w| segment_piece(&w[0], &w[1])).collect::<Result<_, _>>()?;
    let shape = if points.len() == 2 { Shape::Segment } else { Shape::Polyline(points.len()) };
    Ok(Contour { pieces, shape })
}

/// 媒介変数で書いた経路 $\gamma(t)$（`t` は利用者の名前。`PATH_VAR` に付け替える）
pub fn param(gamma: &Expr, t: &str, a: Expr, b: Expr, shape: Shape) -> Result<Contour, String> {
    let g = gamma.substitute(&|v: &str| (v == t).then(var));
    Ok(Contour { pieces: vec![piece(g, a, b)?], shape })
}

/// 片ごとの中身 $f(\gamma(t))\,\gamma'(t)$（`arc` なら $f(\gamma(t))\,\lvert\gamma'(t)\rvert$）。`body` は展開した後の式で、
/// `zvar` を $\gamma(t)$ に置き換える（`conj(z)`・`re(z)`・`abs(z)` もそのまま置き換えれば意味が合う）
pub fn integrand(c: &Contour, body: &Expr, zvar: &str, arc: bool) -> Vec<(Expr, Expr, Expr)> {
    c.pieces
        .iter()
        .map(|p| {
            let f = body.substitute(&|v: &str| (v == zvar).then(|| p.gamma.clone()));
            let d = if arc { Expr::Call(Func::Abs, vec![p.dgamma.clone()]) } else { p.dgamma.clone() };
            (mul(f, d), p.a.clone(), p.b.clone())
        })
        .collect()
}

// ---- 回転数（文書 6 の Z3）----

/// 回転数 $\operatorname{ind}_\gamma(a) = \frac{1}{2\pi i}\oint_\gamma \frac{dz}{z - a}$（経路が点 `a` のまわりを反時計回りに回る回数）。
/// 経路を片ごとに 256 等分した点 $\gamma_k$ の $\arg(\gamma_{k+1} - a) - \arg(\gamma_k - a)$ を $(-\pi, \pi]$ に直して足し、$2\pi$ で割る。
/// 弦で測った角が曲線の角と違うのは、点 a が弦と曲線の間にあるときだけなので、a から弦までの距離が、弦の中点と曲線の中点のずれの
/// 3 倍より小さい区間は 2 つに分けてやり直す（a が経路に近い所だけ細かくなる）。閉じていない経路・`a` が経路の上なら誤り
pub fn winding(c: &Contour, a: num_complex::Complex64, params: &crate::eval::Params) -> Result<i64, String> {
    use crate::eval::Program;
    use num_complex::Complex64 as C;
    use std::f64::consts::PI;
    const START: usize = 256;
    let value = |e: &Expr| -> Result<f64, String> {
        let p = Program::compile_with(e, &[], params)?;
        let mut o = [C::new(0.0, 0.0)];
        p.eval_batch(&[], &mut o);
        if o[0].im != 0.0 || !o[0].re.is_finite() {
            return Err("経路の媒介変数の範囲の端は、実数にしてください".into());
        }
        Ok(o[0].re)
    };
    let mut pieces = Vec::new();
    for p in &c.pieces {
        let prog = Program::compile_with(&p.gamma, &[p.var.as_str()], params)?;
        pieces.push((prog, value(&p.a)?, value(&p.b)?));
    }
    let at = |prog: &Program, ts: &[f64]| -> Result<Vec<C>, String> {
        let mut zs = vec![C::new(0.0, 0.0); ts.len()];
        prog.eval_batch(&[ts], &mut zs);
        if zs.iter().any(|z| !z.re.is_finite() || !z.im.is_finite()) {
            return Err("経路の点が数になりません".into());
        }
        Ok(zs)
    };
    // 片ごとの等分点
    let mut first_pts = Vec::new();
    for (prog, t0, t1) in &pieces {
        let ts: Vec<f64> = (0..=START).map(|k| t0 + (t1 - t0) * k as f64 / START as f64).collect();
        first_pts.push((ts.clone(), at(prog, &ts)?));
    }
    let all: Vec<C> = first_pts.iter().flat_map(|(_, z)| z.iter().copied()).collect();
    let (Some(&start), Some(&end)) = (all.first(), all.last()) else { return Err("内部エラー: 経路の片が無い".into()) };
    let scale = all.iter().fold(0.0f64, |m, z| m.max((z - start).norm())).max(1e-300);
    if (end - start).norm() > 1e-9 * scale {
        return Err("回転数は閉じた経路で決まります（経路の始めと終わりが違います）".into());
    }
    let on_path = 1e-10 * scale;
    let turn = |z0: C, z1: C| {
        let mut d = (z1 - a).arg() - (z0 - a).arg();
        if d > PI {
            d -= 2.0 * PI;
        } else if d <= -PI {
            d += 2.0 * PI;
        }
        d
    };
    // a から線分 z0–z1 までの距離
    let seg_dist = |z0: C, z1: C| {
        let d = z1 - z0;
        let s = if d.norm_sqr() == 0.0 { 0.0 } else { (((a - z0) * d.conj()).re / d.norm_sqr()).clamp(0.0, 1.0) };
        (z0 + d * s - a).norm()
    };
    let mut total = 0.0;
    for ((prog, _, _), (ts, zs)) in pieces.iter().zip(&first_pts) {
        let mut todo: Vec<(f64, C, f64, C)> = (0..ts.len() - 1).map(|k| (ts[k], zs[k], ts[k + 1], zs[k + 1])).collect();
        for _ in 0..64 {
            if todo.is_empty() {
                break;
            }
            let mids: Vec<f64> = todo.iter().map(|(t0, _, t1, _)| 0.5 * (t0 + t1)).collect();
            let zm = at(prog, &mids)?;
            let mut next = Vec::new();
            for (k, &(t0, z0, t1, z1)) in todo.iter().enumerate() {
                if (z0 - a).norm().min((z1 - a).norm()).min((zm[k] - a).norm()) <= on_path {
                    return Err("点が経路の上にあります（回転数は決まりません）".into());
                }
                let dev = (zm[k] - 0.5 * (z0 + z1)).norm();
                if seg_dist(z0, z1) > 3.0 * dev {
                    total += turn(z0, z1);
                } else {
                    next.push((t0, z0, mids[k], zm[k]));
                    next.push((mids[k], zm[k], t1, z1));
                }
            }
            todo = next;
        }
        if !todo.is_empty() {
            return Err("点が経路にとても近いので、回転数が決まりません".into());
        }
    }
    let k = total / (2.0 * PI);
    if (k - k.round()).abs() > 1e-6 {
        return Err("回転数が整数になりません（経路が閉じていない可能性があります）".into());
    }
    Ok(k.round() as i64)
}
