//! 線形の系の平衡点の種類（文書 18 `docs/plan-param-plane.md` の PP6）。
//!
//! 状態が 2 つで、右辺が状態の 1 次式（原点で 0、ヤコビ行列がどこでも同じ）の系 $\mathbf x' = A\mathbf x$ について、
//! $\tau = \operatorname{tr} A$・$\Delta = \det A$・固有値から原点の種類を決め、行の説明に足す文を作る。
//! 境目（$\Delta = 0$・$\tau = 0$・$\tau^2 = 4\Delta$）は、成分の大きさに対する相対の許し幅で 0 とみなし、境目と分かる名前にする。
//! 1 次式でない系の平衡点を探すこと・厳密値は扱わない

use crate::equation::{Ode, Plot};
use crate::eval::Program;

/// 境目を 0 とみなす相対の許し幅（成分の大きさの最大 $s$ に対し、$\lvert\tau\rvert \le 10^{-9}s$、$\lvert\Delta\rvert, \lvert\tau^2 - 4\Delta\rvert \le 10^{-9}s^2$）
pub const TOL: f64 = 1e-9;

/// 2 次の線形の系の原点の種類
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LinearKind {
    /// 鞍点（$\Delta < 0$）
    Saddle,
    /// 結節点（固有値が異なる 2 つの実数で同じ符号）
    Node { stable: bool },
    /// 渦状点（固有値が複素数で、実部が 0 でない）
    Spiral { stable: bool },
    /// 渦心点（中心。$\tau = 0$・$\Delta > 0$ の境目）
    Center,
    /// 退化した結節点（固有値が重解。$\tau^2 = 4\Delta$ の境目）。`star` は $A$ が単位行列の定数倍（星状の結節点）
    Degenerate { stable: bool, star: bool },
    /// 平衡点が原点を通る直線に並ぶ（$\Delta = 0$ の境目。行列は 0 でない）
    Line,
    /// 行列が 0（すべての点が平衡点）
    Zero,
}

/// 種類と、$\tau$・$\Delta$・固有値（(実部, 虚部)。実数の 2 つは大きいほうから、複素数は虚部が + のほうから）
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LinearClass {
    pub kind: LinearKind,
    pub trace: f64,
    pub det: f64,
    pub eig: [(f64, f64); 2],
}

/// 2 次の行列 $A$ の原点の種類。`tol` は成分の大きさに対する相対の許し幅（[`TOL`]）。
/// 判定の順: $\lvert\Delta\rvert \approx 0$ → 直線（行列が 0 なら全部）、$\Delta < 0$ → 鞍点、$\tau \approx 0$ → 渦心点、
/// $\tau^2 - 4\Delta \approx 0$ → 退化した結節点、$\tau^2 - 4\Delta > 0$ → 結節点、それ以外は渦状点。安定は $\tau < 0$
pub fn classify_linear(a: [[f64; 2]; 2], tol: f64) -> LinearClass {
    let s = a.iter().flatten().fold(0.0f64, |m, v| m.max(v.abs()));
    let trace = a[0][0] + a[1][1];
    let det = a[0][0] * a[1][1] - a[0][1] * a[1][0];
    let disc = trace * trace - 4.0 * det;
    let zero1 = |v: f64| v.abs() <= tol * s;
    let zero2 = |v: f64| v.abs() <= tol * s * s;
    let stable = trace < 0.0;
    // 固有値（重解とみなすときは τ/2 の重解。実数の 2 つは打ち消しの少ない形で）
    let eig = if zero2(disc) {
        [(trace / 2.0, 0.0), (trace / 2.0, 0.0)]
    } else if disc > 0.0 {
        let r = disc.sqrt();
        let big = if trace >= 0.0 { (trace + r) / 2.0 } else { (trace - r) / 2.0 };
        let other = if big != 0.0 { det / big } else { 0.0 };
        if big >= other { [(big, 0.0), (other, 0.0)] } else { [(other, 0.0), (big, 0.0)] }
    } else {
        let im = (-disc).sqrt() / 2.0;
        [(trace / 2.0, im), (trace / 2.0, -im)]
    };
    let kind = if s == 0.0 {
        LinearKind::Zero
    } else if zero2(det) {
        LinearKind::Line
    } else if det < 0.0 {
        LinearKind::Saddle
    } else if zero1(trace) {
        LinearKind::Center
    } else if zero2(disc) {
        let star = zero1(a[0][1]) && zero1(a[1][0]) && zero1(a[0][0] - a[1][1]);
        LinearKind::Degenerate { stable, star }
    } else if disc > 0.0 {
        LinearKind::Node { stable }
    } else {
        LinearKind::Spiral { stable }
    };
    // 境目の上の値は 0 として見せる（τ = 1e-17 を「τ = 0」と書く）
    let trace = if matches!(kind, LinearKind::Center) || zero1(trace) { 0.0 } else { trace };
    let det = if matches!(kind, LinearKind::Line | LinearKind::Zero) { 0.0 } else { det };
    let mut eig = eig;
    if matches!(kind, LinearKind::Center) {
        eig[0].0 = 0.0;
        eig[1].0 = 0.0;
    }
    if matches!(kind, LinearKind::Line) {
        // 固有値は 0 と τ
        eig = if trace >= 0.0 { [(trace, 0.0), (0.0, 0.0)] } else { [(0.0, 0.0), (trace, 0.0)] };
    }
    LinearClass { kind, trace, det, eig }
}

impl LinearKind {
    /// 種類の名前（「安定な渦状点」など）
    pub fn name(&self) -> &'static str {
        match self {
            LinearKind::Saddle => "鞍点",
            LinearKind::Node { stable: true } => "安定な結節点",
            LinearKind::Node { stable: false } => "不安定な結節点",
            LinearKind::Spiral { stable: true } => "安定な渦状点",
            LinearKind::Spiral { stable: false } => "不安定な渦状点",
            LinearKind::Center => "渦心点",
            LinearKind::Degenerate { stable: true, star: false } => "安定な退化した結節点",
            LinearKind::Degenerate { stable: false, star: false } => "不安定な退化した結節点",
            LinearKind::Degenerate { stable: true, star: true } => "安定な星状の結節点",
            LinearKind::Degenerate { stable: false, star: true } => "不安定な星状の結節点",
            LinearKind::Line => "平衡点が原点を通る直線に並ぶ",
            LinearKind::Zero => "すべての点が平衡点",
        }
    }

    /// 境目の上なら、どの境目か（渦心点は「中心」とも呼ぶことを添える）
    pub fn boundary(&self) -> Option<&'static str> {
        match self {
            LinearKind::Center => Some("中心。τ = 0 の境目"),
            LinearKind::Degenerate { .. } => Some("τ² = 4Δ の境目"),
            LinearKind::Line => Some("Δ = 0 の境目"),
            LinearKind::Zero => Some("行列が 0"),
            _ => None,
        }
    }
}

impl LinearClass {
    /// 説明に足す文。例: 「原点: 安定な渦状点（τ = −2、Δ = 5、固有値 −1 ± 2i）」
    pub fn text(&self) -> String {
        let num = crate::critical::num_text;
        let [(r0, i0), (r1, _)] = self.eig;
        let eig = if i0 != 0.0 {
            let im = if (i0 - 1.0).abs() <= 1e-9 { "i".to_string() } else { format!("{}i", num(i0)) };
            if r0 == 0.0 { format!("±{im}") } else { format!("{} ± {im}", num(r0)) }
        } else if r0 == r1 {
            format!("{}（重解）", num(r0))
        } else {
            format!("{}, {}", num(r0), num(r1))
        };
        if matches!(self.kind, LinearKind::Zero) {
            return "平衡点: すべての点（行列が 0）".to_string();
        }
        let head = match self.kind.boundary() {
            Some(b) => format!("{b}。"),
            None => String::new(),
        };
        format!("原点: {}（{head}τ = {}、Δ = {}、固有値 {eig}）", self.kind.name(), num(self.trace), num(self.det))
    }
}

/// 右辺 `f`（状態 2 つ → 右辺 2 つ。点をまとめて渡す）が状態の 1 次式なら、行列 $A$（$\mathbf f(\mathbf x) = A\mathbf x$）を返す。
/// $A$ は原点の刻み 1 の中心差分（1 次式なら丸めなしで成分そのもの）。原点と、原点から離れた 3 点で、刻み $2^{-10}$ の中心差分の
/// ヤコビ行列と $\mathbf f$ の値が $A$ と $10^{-9}s$（$s$ は成分の大きさ）以内で合い、原点で $\mathbf f = \mathbf 0$ のときだけ。値が有限でなければ None
pub fn linear_matrix(f: &mut dyn FnMut(&[f64], &[f64], &mut [f64], &mut [f64])) -> Option<[[f64; 2]; 2]> {
    const H: f64 = 1.0 / 1024.0;
    // 2 進で丸めなく書ける点（刻みを足しても丸めない）
    const AT: [[f64; 2]; 4] = [[0.0, 0.0], [0.75, -0.375], [-1.375, 0.875], [2.125, 1.5]];
    let mut xs = Vec::with_capacity(24);
    let mut ys = Vec::with_capacity(24);
    // 0..4: 原点の刻み 1 の ±x・±y
    for (dx, dy) in [(1.0, 0.0), (-1.0, 0.0), (0.0, 1.0), (0.0, -1.0)] {
        xs.push(dx);
        ys.push(dy);
    }
    // 4 + 5k..: 点 k と、刻み H の ±x・±y
    for p in AT {
        for (dx, dy) in [(0.0, 0.0), (H, 0.0), (-H, 0.0), (0.0, H), (0.0, -H)] {
            xs.push(p[0] + dx);
            ys.push(p[1] + dy);
        }
    }
    let mut u = vec![0.0; xs.len()];
    let mut v = vec![0.0; xs.len()];
    f(&xs, &ys, &mut u, &mut v);
    if u.iter().chain(&v).any(|w| !w.is_finite()) {
        return None;
    }
    let a = [[(u[0] - u[1]) / 2.0, (u[2] - u[3]) / 2.0], [(v[0] - v[1]) / 2.0, (v[2] - v[3]) / 2.0]];
    let mut s = a.iter().flatten().fold(0.0f64, |m, w| m.max(w.abs()));
    let mut jac = Vec::with_capacity(AT.len());
    for k in 0..AT.len() {
        let b = 4 + 5 * k;
        let j = [[(u[b + 1] - u[b + 2]) / (2.0 * H), (u[b + 3] - u[b + 4]) / (2.0 * H)], [(v[b + 1] - v[b + 2]) / (2.0 * H), (v[b + 3] - v[b + 4]) / (2.0 * H)]];
        s = j.iter().flatten().fold(s, |m, w| m.max(w.abs()));
        jac.push(j);
    }
    let tol = TOL * s;
    for (k, p) in AT.iter().enumerate() {
        let b = 4 + 5 * k;
        let same = (0..2).all(|i| (0..2).all(|c| (jac[k][i][c] - a[i][c]).abs() <= tol));
        // 値も A p（原点では 0）
        let fx = [u[b], v[b]];
        let ap = [a[0][0] * p[0] + a[0][1] * p[1], a[1][0] * p[0] + a[1][1] * p[1]];
        let reach = p[0].abs().max(p[1].abs()).max(1.0);
        if !same || (0..2).any(|i| (fx[i] - ap[i]).abs() > tol * reach) {
            return None;
        }
    }
    Some(a)
}

/// 式（変数は `vars` の順。足りない変数は 0）を、点の列 (xs, ys) で実数として計算する
fn eval_at(p: &Program, xs: &[f64], ys: &[f64], out: &mut [f64]) {
    let zeros = vec![0.0; xs.len()];
    let cols: [&[f64]; 3] = [xs, ys, &zeros];
    let n = p.vars().len();
    if n > 3 {
        out.iter_mut().for_each(|o| *o = f64::NAN);
        return;
    }
    p.eval_batch_real(&cols[..n], out);
}

/// 行列は点の値から読み、1 次式であることは式の形で確かめる（$1-\cos16\pi x$ は、[`linear_matrix`] のどの点でも値も傾きも 0）
fn matrix_of(px: &Program, py: &Program) -> Option<[[f64; 2]; 2]> {
    let a = linear_matrix(&mut |xs, ys, u, v| {
        eval_at(px, xs, ys, u);
        eval_at(py, xs, ys, v);
    })?;
    let straight = |p: &Program| {
        let names: Vec<&str> = p.vars().iter().map(String::as_str).collect();
        crate::solve::form::expr_of(p).and_then(|e| crate::solve::form::degree(&e, &names, &names, &Default::default())).is_some_and(|d| d <= 1)
    };
    (straight(px) && straight(py)).then_some(a)
}

/// 常微分方程式の行の行列: 状態が 2 つで、連立の形（独立変数は t）で、右辺が時間を使わない 1 次式のとき。
/// 1 本の形（`y'' = −y` を横 x・縦 y で描く）は、描く平面が状態の平面ではないので出さない
pub fn ode_matrix(o: &Ode) -> Option<[[f64; 2]; 2]> {
    if o.rhs.len() != 2 || o.one.is_some() || o.rhs.iter().any(|p| p.vars().len() > 2 && p.uses_var_index(2)) {
        return None;
    }
    matrix_of(&o.rhs[0], &o.rhs[1])
}

/// 2D 表示のベクトル場の行の行列: 成分が 2 つで縦の座標を使わず、回していない場（横・縦の座標の式）が 1 次式のとき
pub fn field_matrix(plot: &Plot, flat: bool) -> Option<[[f64; 2]; 2]> {
    match plot {
        Plot::Field { flat: progs, vertical: false, rot: None, .. } if flat && progs.len() == 2 => matrix_of(&progs[0], &progs[1]),
        _ => None,
    }
}

/// 行の説明に足す文（常微分方程式・2D のベクトル場の行で、線形の系のとき）。無ければ None
pub fn note(plot: &Plot, flat: bool) -> Option<String> {
    let a = match plot {
        Plot::Ode(o) => ode_matrix(o)?,
        _ => field_matrix(plot, flat)?,
    };
    Some(classify_linear(a, TOL).text())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn kind(a: [[f64; 2]; 2]) -> LinearKind {
        classify_linear(a, TOL).kind
    }

    #[test]
    fn kinds_and_boundaries() {
        assert_eq!(kind([[0.0, 1.0], [1.0, 0.0]]), LinearKind::Saddle);
        assert_eq!(kind([[-1.0, 0.0], [0.0, -2.0]]), LinearKind::Node { stable: true });
        assert_eq!(kind([[0.0, 1.0], [-4.0, 0.0]]), LinearKind::Center);
        assert_eq!(kind([[-2.0, 0.0], [0.0, -2.0]]), LinearKind::Degenerate { stable: true, star: true });
        assert_eq!(kind([[0.0, 1.0], [-1.0, -2.0]]), LinearKind::Degenerate { stable: true, star: false });
        assert_eq!(kind([[0.0, 1.0], [0.0, 0.0]]), LinearKind::Line);
        assert_eq!(kind([[0.0; 2]; 2]), LinearKind::Zero);
        // 許し幅の内側は境目、外側は境目でない
        assert_eq!(kind([[1e-12, 1.0], [-4.0, 0.0]]), LinearKind::Center);
        assert_eq!(kind([[1e-6, 1.0], [-4.0, 0.0]]), LinearKind::Spiral { stable: false });
        // 大きい成分でも相対で決まる
        assert_eq!(kind([[0.0, 1e6], [-1e6, 1e-4]]), LinearKind::Center);
    }

    #[test]
    fn text() {
        let c = classify_linear([[0.0, 1.0], [-5.0, -2.0]], TOL);
        assert_eq!(c.text(), "原点: 安定な渦状点（τ = −2、Δ = 5、固有値 −1 ± 2i）");
        let c = classify_linear([[0.0, 1.0], [1.0, 0.0]], TOL);
        assert_eq!(c.text(), "原点: 鞍点（τ = 0、Δ = −1、固有値 1, −1）");
    }
}
