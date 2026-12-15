//! 2 次形式 $\mathbf x^\top A\mathbf x = c$ の種類と主軸（文書 14 `docs/plan-linear-maps.md` の LX10）。
//!
//! 描く物は今の陰関数の曲線・曲面のまま（`equation.rs` が $\vec x$ を成分の行・列ベクトルに置き換えて、
//! $\begin{pmatrix}x&y\end{pmatrix}A\begin{pmatrix}x\\y\end{pmatrix}$ と同じ式にする）。ここでは、
//! 対称部分 $S = \tfrac12(A + A^\top)$ の固有値と固有ベクトル（主軸）から、楕円・双曲線などの種類の文と、
//! 主軸の直線と半軸の端の点（部品。役は [`Role::Axis`]）を作る。
//!
//! 固有値と固有ベクトルは、対称行列のヤコビ法で求める（LX0 の `analyze` は一般の行列の特性多項式の根なので、
//! 重なった固有値の固有ベクトルが直交とは限らない。対称行列なら、ヤコビ法はいつも正規直交な固有ベクトルを返す）

use crate::equation::{format_number, nice_vector, vector_text};
use crate::linalg::Matrix;
use crate::linear_map::{Part, Role, Shape};

/// 2 次形式の行の数（種類の文と主軸の部品の元）
#[derive(Debug, Clone, PartialEq)]
pub struct QuadraticForm {
    /// 大きさ（2 か 3）
    pub n: usize,
    /// 対称部分 $S = \tfrac12(A + A^\top)$（$n \times n$）
    pub sym: Matrix,
    /// $A$ がもともと対称か（成分が $10^{-9}\max\lvert a_{ij}\rvert$ 以内で $a_{ij} = a_{ji}$）
    pub symmetric: bool,
    /// 行列の呼び名（定義の名前。直に書いた行列は A）
    pub label: String,
    /// 右辺の値 $c$
    pub c: f64,
    /// 関係が不等式か（文は境界の曲線・曲面のもの）
    pub inequality: bool,
    /// $S$ の固有値（大きい順）
    pub values: Vec<f64>,
    /// 同じ順の固有ベクトル（長さ 1、互いに直交。2D は z = 0）
    pub vectors: Vec<[f64; 3]>,
}

impl QuadraticForm {
    /// 行列 $A$（$n \times n$、$n = 2, 3$）と右辺 $c$ から
    pub fn new(a: &Matrix, c: f64, label: &str, inequality: bool) -> QuadraticForm {
        let n = a.rows;
        let scale = a.a.iter().fold(0.0f64, |m, x| m.max(x.abs()));
        let mut s = vec![0.0; n * n];
        let mut symmetric = true;
        for i in 0..n {
            for j in 0..n {
                s[i * n + j] = 0.5 * (a.a[i * n + j] + a.a[j * n + i]);
                if (a.a[i * n + j] - a.a[j * n + i]).abs() > 1e-9 * scale {
                    symmetric = false;
                }
            }
        }
        let sym = Matrix::new(n, n, s);
        let (values, vectors) = sym_eigen(&sym);
        QuadraticForm { n, sym, symmetric, label: label.to_string(), c, inequality, values, vectors }
    }

    /// 0 とみなす固有値の大きさ（LX0 と同じ $10^{-9}\max\lvert s_{ij}\rvert$）
    pub fn tol(&self) -> f64 {
        1e-9 * self.sym.a.iter().fold(0.0f64, |m, x| m.max(x.abs()))
    }

    /// 右辺が正になるように向きをそろえた (固有値, 固有ベクトル, c)。$c < 0$ なら $-S$ と $-c$（固有値は符号を変えて、大きい順に並べ直す）
    fn normalized(&self) -> (Vec<f64>, Vec<[f64; 3]>, f64) {
        if self.c < 0.0 {
            let values = self.values.iter().rev().map(|v| -v).collect();
            let vectors = self.vectors.iter().rev().copied().collect();
            (values, vectors, -self.c)
        } else {
            (self.values.clone(), self.vectors.clone(), self.c)
        }
    }

    /// 固有値の符号（$+1$・$-1$・0。0 は [`QuadraticForm::tol`] 以内）
    fn signs(values: &[f64], tol: f64) -> Vec<i8> {
        values.iter().map(|&v| if v > tol { 1 } else if v < -tol { -1 } else { 0 }).collect()
    }

    /// 固有値がほかと重ならない（主軸の向きが 1 つに決まる）番号
    pub fn distinct(&self) -> Vec<usize> {
        let tol = self.tol();
        let v = &self.values;
        (0..v.len()).filter(|&i| (0..v.len()).all(|j| j == i || (v[i] - v[j]).abs() > tol)).collect()
    }

    /// 半軸の端の点（右辺を正にそろえて $\lambda > 0$ の主軸ごとに $\pm\mathbf v/\sqrt{\lambda/c}$。向きが 1 つに決まる主軸だけ）。
    /// 楕円・楕円面では半軸の端、双曲線・双曲面では頂点・くびれの点。どれも曲線・曲面の上にある
    pub fn tips(&self) -> Vec<[f64; 3]> {
        let (values, vectors, c) = self.normalized();
        if c <= 0.0 {
            return Vec::new();
        }
        let tol = self.tol();
        let distinct = self.distinct();
        let mut out = Vec::new();
        for i in 0..self.n {
            // 並べ直した後の番号 i は、元の番号 (c < 0 なら逆順) に対応する
            let orig = if self.c < 0.0 { self.n - 1 - i } else { i };
            if values[i] > tol && distinct.contains(&orig) {
                let r = (c / values[i]).sqrt();
                let v = vectors[i];
                out.push([r * v[0], r * v[1], r * v[2]]);
                out.push([-r * v[0], -r * v[1], -r * v[2]]);
            }
        }
        out
    }

    /// 主軸の部品（役 [`Role::Axis`]）: 向きが 1 つに決まる固有ベクトルの、原点を通る直線（$\pm$reach）と、半軸の端の点（[`QuadraticForm::tips`]）
    pub fn parts(&self, reach: f64) -> Vec<Part> {
        let lines: Vec<f32> = self
            .distinct()
            .iter()
            .flat_map(|&i| {
                let v = self.vectors[i];
                [-reach * v[0], -reach * v[1], -reach * v[2], reach * v[0], reach * v[1], reach * v[2]]
            })
            .map(|x| x as f32)
            .collect();
        let tips: Vec<f32> = self.tips().iter().flat_map(|p| p.map(|x| x as f32)).collect();
        let mut out = Vec::new();
        if !lines.is_empty() {
            out.push(Part { role: Role::Axis, shape: Shape::Lines, fixed: true, points: lines });
        }
        if !tips.is_empty() {
            out.push(Part { role: Role::Axis, shape: Shape::Tips, fixed: true, points: tips });
        }
        out
    }

    /// 種類の文（「楕円（主軸 (1, 1) の向きに半軸 0.57735、(1, −1) の向きに半軸 1）」など。右辺が負なら $-A$ と $-c$ に直して同じ）
    pub fn shape_text(&self) -> String {
        let (values, vectors, c) = self.normalized();
        let tol = self.tol();
        let sg = Self::signs(&values, tol);
        let n = self.n;
        let dir = |i: usize| vector_text(&nice_vector(&vectors[i][..n]));
        let semi = |i: usize| format_number((c / values[i].abs()).sqrt());
        let same = |i: usize, j: usize| (values[i] - values[j]).abs() <= tol;
        let p = sg.iter().filter(|&&s| s > 0).count();
        let q = sg.iter().filter(|&&s| s < 0).count();
        // 固有値 0 の向き（あれば最初のもの）
        let zero = sg.iter().position(|&s| s == 0).unwrap_or(0);
        let positive = c > 0.0;
        if n == 2 {
            if positive {
                return match (sg[0], sg[1]) {
                    (1, 1) if same(0, 1) => format!("円（半径 {}）", semi(0)),
                    (1, 1) => format!("楕円（主軸 {} の向きに半軸 {}、{} の向きに半軸 {}）", dir(0), semi(0), dir(1), semi(1)),
                    (1, -1) => {
                        let (m1, m2) = asymptote_slopes(&values, &vectors);
                        format!("双曲線（主軸 {} の向きに頂点まで {}。漸近線の傾き {m1} と {m2}）", dir(0), semi(0))
                    }
                    (1, 0) => format!("平行な 2 直線（{} の向き。原点からの距離 {}）", dir(1), semi(0)),
                    _ => "点が無い（左辺はいつも 0 以下）".into(),
                };
            }
            return match (sg[0], sg[1]) {
                (1, 1) | (-1, -1) => "原点だけ".into(),
                (1, -1) => {
                    let (m1, m2) = asymptote_slopes(&values, &vectors);
                    format!("交わる 2 直線（傾き {m1} と {m2}）")
                }
                (0, 0) => "平面全体".into(),
                _ => format!("1 本の直線（{} の向き）", dir(zero)),
            };
        }
        // 3×3
        if positive {
            return match (p, q) {
                (3, _) => {
                    if same(0, 1) && same(1, 2) {
                        format!("球（半径 {}）", semi(0))
                    } else if same(0, 1) || same(1, 2) {
                        // 回転楕円面: 重ならない 1 本が回転の軸
                        let u = if same(0, 1) { 2 } else { 0 };
                        let o = if u == 0 { 1 } else { 0 };
                        format!("楕円面（回転楕円面。軸 {} の向きに半軸 {}、それに直交する向きに半軸 {}）", dir(u), semi(u), semi(o))
                    } else {
                        format!("楕円面（主軸 {}・{}・{} の向きに半軸 {}, {}, {}）", dir(0), dir(1), dir(2), semi(0), semi(1), semi(2))
                    }
                }
                (2, 1) => {
                    let waist = if same(0, 1) { format!("くびれの半径 {}", semi(0)) } else { format!("くびれの半軸 {}, {}", semi(0), semi(1)) };
                    format!("一葉双曲面（軸 {}。{waist}）", dir(2))
                }
                (1, 2) => format!("二葉双曲面（軸 {}。頂点まで {}）", dir(0), semi(0)),
                (2, 0) => {
                    let z = zero;
                    if same(0, 1) {
                        format!("円柱（軸 {}。半径 {}）", dir(z), semi(0))
                    } else {
                        format!("楕円柱（軸 {}。半軸 {}, {}）", dir(z), semi(0), semi(1))
                    }
                }
                (1, 1) => format!("双曲柱（軸 {}）", dir(zero)),
                (1, 0) => format!("平行な 2 平面（法線 {}。原点からの距離 {}）", dir(0), semi(0)),
                _ => "点が無い（左辺はいつも 0 以下）".into(),
            };
        }
        match (p, q) {
            (3, 0) | (0, 3) => "原点だけ".into(),
            (2, 1) | (1, 2) => {
                // 軸は符号が 1 つだけの向き。残りの 2 つが等しければ円錐
                let (odd, pair) = if p == 1 { (0, (1, 2)) } else { (2, (0, 1)) };
                let name = if same(pair.0, pair.1) { "円錐" } else { "楕円錐" };
                format!("{name}（軸 {}）", dir(odd))
            }
            (2, 0) | (0, 2) => format!("1 本の直線（{} の向き）", dir(zero)),
            (1, 1) => "交わる 2 平面".into(),
            (1, 0) | (0, 1) => {
                let k = sg.iter().position(|&s| s != 0).unwrap_or(0);
                format!("1 枚の平面（法線 {}）", dir(k))
            }
            _ => "空間全体".into(),
        }
    }

    /// 式の下の文: 「2 次形式 · 楕円（…） · 固有値 3, 1」。不等式は「境界: 」。対称でなければ「A は対称でないので ½(A + Aᵀ) で考える」
    pub fn text(&self) -> String {
        let shape = self.shape_text();
        let shape = if self.inequality { format!("境界: {shape}") } else { shape };
        let values = self.values.iter().map(|v| format_number(clean(*v, self.tol()))).collect::<Vec<_>>().join(", ");
        let l = &self.label;
        if self.symmetric {
            format!("2 次形式 · {shape} · 固有値 {values}")
        } else {
            format!("2 次形式 · {shape} · ½({l} + {l}ᵀ) の固有値 {values} · {l} は対称でないので ½({l} + {l}ᵀ) で考える（同じ 2 次式になる）")
        }
    }
}

/// 0 とみなす値は 0 にする（「−0」・「1×10⁻¹⁷」と書かない）
fn clean(v: f64, tol: f64) -> f64 {
    if v.abs() <= tol { 0.0 } else { v }
}

/// 双曲線・交わる 2 直線（2×2。固有値の符号が正と負）の、漸近線（$\mathbf x^\top S\mathbf x = 0$ の直線）の傾き（大きい順。縦の線は「∞（縦）」で後ろ）
fn asymptote_slopes(values: &[f64], vectors: &[[f64; 3]]) -> (String, String) {
    let (a, b) = (1.0 / values[0].abs().sqrt(), 1.0 / values[1].abs().sqrt());
    let (u, v) = (vectors[0], vectors[1]);
    let slope = |sign: f64| {
        let d = [a * u[0] + sign * b * v[0], a * u[1] + sign * b * v[1]];
        if d[0].abs() <= 1e-12 * d[1].abs() { f64::INFINITY } else { d[1] / d[0] }
    };
    // 大きい順。縦の線は後ろ
    let (mut m1, mut m2) = (slope(1.0), slope(-1.0));
    if m1.is_infinite() || (m2 > m1 && m2.is_finite()) {
        std::mem::swap(&mut m1, &mut m2);
    }
    let text = |m: f64| if m.is_infinite() { "∞（縦）".to_string() } else { format_number(if m.abs() < 1e-12 { 0.0 } else { m }) };
    (text(m1), text(m2))
}

/// 対称行列（$n \le 3$）の固有値（大きい順）と、正規直交な固有ベクトル（ヤコビ法。3 次元にそろえる）
pub fn sym_eigen(s: &Matrix) -> (Vec<f64>, Vec<[f64; 3]>) {
    let n = s.rows;
    let mut a = s.a.clone();
    let mut v = vec![0.0; n * n];
    for i in 0..n {
        v[i * n + i] = 1.0;
    }
    let total: f64 = a.iter().map(|x| x * x).sum();
    for _ in 0..64 {
        let off: f64 = (0..n).flat_map(|p| (p + 1..n).map(move |q| (p, q))).map(|(p, q)| a[p * n + q] * a[p * n + q]).sum();
        if off == 0.0 || off <= 1e-34 * total {
            break;
        }
        for p in 0..n {
            for q in p + 1..n {
                let apq = a[p * n + q];
                if apq == 0.0 {
                    continue;
                }
                let theta = (a[q * n + q] - a[p * n + p]) / (2.0 * apq);
                let t = if theta == 0.0 { 1.0 } else { theta.signum() / (theta.abs() + (theta * theta + 1.0).sqrt()) };
                let c = 1.0 / (t * t + 1.0).sqrt();
                let sn = t * c;
                for k in 0..n {
                    let (kp, kq) = (a[k * n + p], a[k * n + q]);
                    a[k * n + p] = c * kp - sn * kq;
                    a[k * n + q] = sn * kp + c * kq;
                }
                for k in 0..n {
                    let (pk, qk) = (a[p * n + k], a[q * n + k]);
                    a[p * n + k] = c * pk - sn * qk;
                    a[q * n + k] = sn * pk + c * qk;
                }
                a[p * n + q] = 0.0;
                a[q * n + p] = 0.0;
                for k in 0..n {
                    let (kp, kq) = (v[k * n + p], v[k * n + q]);
                    v[k * n + p] = c * kp - sn * kq;
                    v[k * n + q] = sn * kp + c * kq;
                }
            }
        }
    }
    let mut order: Vec<usize> = (0..n).collect();
    order.sort_by(|&i, &j| a[j * n + j].total_cmp(&a[i * n + i]));
    let values = order.iter().map(|&i| a[i * n + i]).collect();
    let vectors = order
        .iter()
        .map(|&i| {
            let mut w = [0.0; 3];
            for k in 0..n {
                w[k] = v[k * n + i];
            }
            w
        })
        .collect();
    (values, vectors)
}
