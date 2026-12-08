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
