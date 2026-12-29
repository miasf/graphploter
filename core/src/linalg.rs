//! 数の行列の掃き出し（計画 `docs/plan-math-notation.md` の M7）。連立一次方程式の階数・零空間（ker）・列空間（Im）を求める。
//!
//! 成分が式の行列の計算（積・行列式など）は、展開の段の `expand/linalg.rs`。ここは、成分を数にした後の数値の計算

use crate::eval::Params;
use crate::groebner::Rat;
use crate::parser::{BinOp, Expr};

/// 数の行列（行の順）
#[derive(Debug, Clone)]
pub struct Matrix {
    pub rows: usize,
    pub cols: usize,
    pub a: Vec<f64>,
    /// 成分が有理数かどうか（式から分かったもの。#350・#351）
    exact: Exactness,
}

impl PartialEq for Matrix {
    fn eq(&self, o: &Matrix) -> bool {
        self.rows == o.rows && self.cols == o.cols && self.a == o.a
    }
}

/// 成分が有理数かどうか（[`Matrix::rationals`]）
#[derive(Debug, Clone)]
enum Exactness {
    /// 式が分からない（数から作った行列・積・数倍）。成分の値が整数か短い小数なら、その有理数とみなす（[`literal_rat`]）
    Unknown,
    /// 成分を書いた式から求めた有理数（`1/3` は $\frac13$）
    Rational(Vec<Rat>),
    /// 成分の式に有理数にできないもの（√5・π・関数など）がある。値が短い小数に見えても有理数とみなさない
    NotRational,
}

/// 数の値を有理数とみなせるなら、その有理数（打った数・刻みのスライダーの値）。整数（2⁵³ まで）と、一番短い 10 進の表記が
/// 有効 14 桁までの小数だけ。f64 の 1/3（0.3333333333333333）・√5（2.23606797749979。15 桁）・黄金比は None（#350・#351）。
/// `Rat::from_f64` は最短の表記が有限小数なら分数にするので、計算した値の丸めを有限小数と取り違える
pub(crate) fn literal_rat(v: f64) -> Option<Rat> {
    if !v.is_finite() {
        return None;
    }
    if v == v.trunc() {
        return (v.abs() <= 9_007_199_254_740_992.0).then(|| Rat::new(v as i128, 1)).flatten();
    }
    let text = format!("{}", v.abs());
    let significant = text.bytes().filter(u8::is_ascii_digit).skip_while(|&b| b == b'0').count();
    if text.contains('e') || significant > 14 {
        return None;
    }
    Rat::from_f64(v)
}

/// 成分の式の有理数の値（数・スライダーの値（[`literal_rat`]）の和・差・積・商と整数乗だけ。ほかは None）
pub(crate) fn rational_value(e: &Expr, params: &Params) -> Option<Rat> {
    match e {
        Expr::Num(v) => literal_rat(*v),
        Expr::Var(name) => {
            let c = params.get(name)?;
            if c.im == 0.0 { literal_rat(c.re) } else { None }
        }
        Expr::Neg(x) => Some(rational_value(x, params)?.neg()),
        Expr::Bin(op, a, b) => {
            let (a, b) = (rational_value(a, params)?, rational_value(b, params)?);
            match op {
                BinOp::Add => a.add(&b),
                BinOp::Sub => a.add(&b.neg()),
                BinOp::Mul => a.mul(&b),
                BinOp::Div => a.div(&b),
                BinOp::Pow => {
                    let k = b.f();
                    if k != k.trunc() || k.abs() > 64.0 || Rat::new(k as i128, 1)? != b {
                        return None;
                    }
                    let mut p = Rat::one();
                    for _ in 0..k.abs() as u32 {
                        p = p.mul(&a)?;
                    }
                    if k < 0.0 { Rat::one().div(&p) } else { Some(p) }
                }
            }
        }
        _ => None,
    }
}

/// 有理数の正方行列の行列式（掃き出し。n × n の成分は行の順）
fn rat_det(mut m: Vec<Rat>, n: usize) -> Option<Rat> {
    let mut det = Rat::one();
    for k in 0..n {
        let Some(p) = (k..n).find(|&i| !m[i * n + k].is_zero()) else { return Some(Rat::zero()) };
        if p != k {
            for j in 0..n {
                m.swap(k * n + j, p * n + j);
            }
            det = det.neg();
        }
        let pivot = m[k * n + k].clone();
        det = det.mul(&pivot)?;
        for i in k + 1..n {
            let f = m[i * n + k].div(&pivot)?;
            if f.is_zero() {
                continue;
            }
            for j in k..n {
                m[i * n + j] = m[i * n + j].add(&f.mul(&m[k * n + j])?.neg())?;
            }
        }
    }
    Some(det)
}

/// 成分が整数・短い小数（[`literal_rat`]）の正方行列の行列式を、正確に求める（#123）。有理数で掃き出し、最後に 1 回だけ f64 に丸める。
/// 有理数とみなせない成分（√2・1/3 を f64 にした値など）・桁あふれは None。
/// 浮動小数点で計算すると、`(10⁸ + 1)(10⁸ − 1) − 10⁸·10⁸` の 10¹⁶ − 1 が丸まって 0 になる。
/// 成分を書いた式が分かる行列は [`Matrix::exact_det`]（`1/3` も有理数）
pub fn exact_det(a: &[f64], n: usize) -> Option<f64> {
    if n == 0 || a.len() != n * n {
        return None;
    }
    Matrix::new(n, n, a.to_vec()).exact_det()
}

/// 行列式を浮動小数点で計算したときの丸め誤差の上限の見積もり 4nε Σ|a₁σ(1) ⋯ aₙσ(n)|（展開の全部の項の絶対値の和。6 × 6 まで）
pub fn det_rounding(a: &[f64], n: usize) -> f64 {
    fn perm(a: &[f64], n: usize, row: usize, used: u32) -> f64 {
        if row == n {
            return 1.0;
        }
        (0..n).filter(|c| used & (1 << c) == 0).map(|c| a[row * n + c].abs() * perm(a, n, row + 1, used | (1 << c))).sum()
    }
    if n > 6 {
        return f64::NAN;
    }
    4.0 * n as f64 * f64::EPSILON * perm(a, n, 0, 0)
}

/// ker・Im・rank の階数をどう決めたか（#124。計画 `docs/plan-stage3b-kernel.md`）
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum RankHow {
    /// 成分が有理数（成分の式が有理数の計算か、整数・短い小数。[`Matrix::rationals`]）なので、有理数で正確に掃き出した
    Exact,
    /// 特異値で決めた。0 とみなした特異値は丸め誤差の程度（√2 を含むちょうど特異な行列など）
    Rounding,
    /// 特異値で決め、丸め誤差より大きい特異値も 0 とみなした（0 とみなした中で最大の特異値, 最大の特異値）
    Approx(f64, f64),
}

/// 特異値分解 A = U Σ Vᵀ（[`Matrix::svd`]。文書 14 の LX0）
#[derive(Debug, Clone, PartialEq)]
pub struct Svd {
    /// 行 × 行の直交行列（列が uᵢ）
    pub u: Matrix,
    /// 特異値（大きい順。min(行, 列) 個。0 以上）
    pub s: Vec<f64>,
    /// 列 × 列の直交行列（列が vᵢ）
    pub v: Matrix,
}

/// 数値の階数で 0 とみなす特異値の比（最大の特異値に対して）
pub const RANK_TOL: f64 = 1e-9;

/// 対称・三角でない行列の固有値を求める大きさと、固有空間を書き並べる大きさの上限
pub const ROOTS: usize = 20;

/// 掃き出しの結果
#[derive(Debug, Clone)]
pub struct Reduced {
    /// 行の簡約形（上から階数の本数だけが 0 でない行）
    pub rref: Matrix,
    /// ピボットのある列（階数の本数）
    pub pivots: Vec<usize>,
}

impl Matrix {
    pub fn new(rows: usize, cols: usize, a: Vec<f64>) -> Matrix {
        debug_assert_eq!(a.len(), rows * cols);
        Matrix { rows, cols, a, exact: Exactness::Unknown }
    }

    /// 成分の式（展開した後。行の順）から作る。成分が数とパラメータだけでなければ None。
    /// 成分の式が有理数の計算（[`rational_value`]）なら、その有理数も持つ（`⟦1/3,1;1,3⟧` の階数を正確に 1 と決める。#350）
    pub fn from_items(rows: usize, cols: usize, items: &[Expr], params: &Params) -> Option<Matrix> {
        let a = crate::expand::numbers(items, params)?;
        let exact = match items.iter().map(|e| rational_value(e, params)).collect::<Option<Vec<_>>>() {
            Some(q) => Exactness::Rational(q),
            None => Exactness::NotRational,
        };
        Some(Matrix { rows, cols, a, exact })
    }

    /// 有理数の成分の行列（`a` は成分の f64）
    pub(crate) fn from_rationals(rows: usize, cols: usize, q: Vec<Rat>) -> Matrix {
        Matrix { rows, cols, a: q.iter().map(Rat::f).collect(), exact: Exactness::Rational(q) }
    }

    /// 成分の有理数（成分の式から分かったもの。式が分からない行列は、成分の値が整数か短い小数のとき [`literal_rat`]）。有理数とみなせなければ None
    pub(crate) fn rationals(&self) -> Option<Vec<Rat>> {
        match &self.exact {
            Exactness::Rational(q) => Some(q.clone()),
            Exactness::NotRational => None,
            Exactness::Unknown => self.a.iter().map(|&v| literal_rat(v)).collect(),
        }
    }

    /// 有理数の成分の積 self · o（どちらかの成分が有理数とみなせなければ None）
    pub(crate) fn rational_product(&self, o: &Matrix) -> Option<Matrix> {
        if self.cols != o.rows {
            return None;
        }
        let (p, q) = (self.rationals()?, o.rationals()?);
        let mut out = Vec::with_capacity(self.rows * o.cols);
        for i in 0..self.rows {
            for j in 0..o.cols {
                let mut s = Rat::zero();
                for k in 0..self.cols {
                    s = s.add(&p[i * self.cols + k].mul(&q[k * o.cols + j])?)?;
                }
                out.push(s);
            }
        }
        Some(Matrix::from_rationals(self.rows, o.cols, out))
    }

    /// 成分が有理数とみなせる正方行列（[`Self::rationals`]）の行列式を正確に求める（#123・#351）。そうでなければ None
    pub fn exact_det(&self) -> Option<f64> {
        if self.rows != self.cols || self.rows == 0 {
            return None;
        }
        Some(rat_det(self.rationals()?, self.rows)?.f())
    }

    /// 行列式。成分が有理数とみなせるなら正確に、そうでなければ部分ピボット付きの消去で。正方でないか、大きすぎれば None
    pub fn det(&self) -> Option<f64> {
        if let Some(v) = self.exact_det() {
            return Some(v);
        }
        let n = self.rows;
        if n != self.cols {
            return None;
        }
        let mut a = self.a.clone();
        let mut det = 1.0;
        for k in 0..n {
            let p = (k..n).max_by(|&i, &j| a[i * n + k].abs().total_cmp(&a[j * n + k].abs()))?;
            if a[p * n + k] == 0.0 {
                return Some(0.0);
            }
            if p != k {
                (0..n).for_each(|j| a.swap(k * n + j, p * n + j));
                det = -det;
            }
            det *= a[k * n + k];
            for i in k + 1..n {
                let f = a[i * n + k] / a[k * n + k];
                (k..n).for_each(|j| a[i * n + j] -= f * a[k * n + j]);
            }
        }
        det.is_finite().then_some(det)
    }

    /// 大きい行列の行列式。小数の消去で値が決まらない（枢軸が丸めの誤差に埋もれる）・小数で表せない大きさのときは、0 や ∞ と言わずに理由を返す
    pub fn sure_det(&self) -> Result<f64, String> {
        let n = self.rows;
        let out = |sign: f64, log10: f64| {
            let e = log10.floor();
            let m = 10f64.powf(log10 - e) * sign;
            format!("行列式は 0 ではなく、約 {}×10^{{{e}}} です。小数で表せない大きさなので、この先の計算には使えません", format!("{m:.2}").replace('-', "−")).replace("{-", "{−")
        };
        if let Some(d) = self.rationals().and_then(|r| rat_det(r, n)) {
            let v = d.f();
            // 0 でない分数が、小数では 0 になる
            return if v == 0.0 && !d.is_zero() { Err("行列式は 0 ではありませんが、小さすぎて小数で表せません".into()) } else { Ok(v) };
        }
        let mut a = self.a.clone();
        // 成分ごとの、消去の途中に出た大きさ（丸めの誤差の目安）
        let mut size: Vec<f64> = a.iter().map(|v| v.abs()).collect();
        let (mut sign, mut log10, mut det) = (1.0f64, 0.0f64, 1.0f64);
        for k in 0..n {
            let p = (k..n).max_by(|&i, &j| a[i * n + k].abs().total_cmp(&a[j * n + k].abs())).unwrap_or(k);
            if (k..n).all(|i| a[i * n + k] == 0.0 && size[i * n + k] == 0.0) {
                return Ok(0.0);
            }
            if a[p * n + k].abs() <= 4.0 * n as f64 * f64::EPSILON * size[p * n + k] {
                return Err("行列式が 0 に近すぎて、0 かどうかを数値では決められません".into());
            }
            if p != k {
                (0..n).for_each(|j| {
                    a.swap(k * n + j, p * n + j);
                    size.swap(k * n + j, p * n + j);
                });
                (sign, det) = (-sign, -det);
            }
            let pivot = a[k * n + k];
            det *= pivot;
            sign *= pivot.signum();
            log10 += pivot.abs().log10();
            for i in k + 1..n {
                let f = a[i * n + k] / pivot;
                if f == 0.0 {
                    continue;
                }
                for j in k..n {
                    a[i * n + j] -= f * a[k * n + j];
                    size[i * n + j] = size[i * n + j].max(f.abs() * size[k * n + j]);
                }
            }
        }
        if det.is_finite() && det.abs() >= f64::MIN_POSITIVE { Ok(det) } else { Err(out(sign, log10)) }
    }

    pub fn at(&self, i: usize, j: usize) -> f64 {
        self.a[i * self.cols + j]
    }

    fn row(&self, i: usize) -> &[f64] {
        &self.a[i * self.cols..(i + 1) * self.cols]
    }

    pub fn transpose(&self) -> Matrix {
        let mut a = Vec::with_capacity(self.a.len());
        for j in 0..self.cols {
            for i in 0..self.rows {
                a.push(self.at(i, j));
            }
        }
        let exact = match &self.exact {
            Exactness::Rational(q) => Exactness::Rational((0..self.cols).flat_map(|j| (0..self.rows).map(move |i| q[i * self.cols + j].clone())).collect()),
            e => e.clone(),
        };
        Matrix { rows: self.cols, cols: self.rows, a, exact }
    }

    /// 部分ピボット付きの掃き出し。最初の `lead` 列だけをピボットに使う（残りの列は、拡大係数行列の右辺）。
    /// 0 とみなすしきい値は、成分の最大の絶対値 × 10⁻⁹
    pub fn reduce(&self, lead: usize) -> Reduced {
        self.reduce_tol(lead, 1e-9)
    }

    /// [`Self::reduce`] の、0 とみなすしきい値（成分の最大の絶対値 × rel）を決められるもの。
    /// 固有値に丸め誤差がある A − λI の零空間は、少し緩いしきい値で求める
    pub fn reduce_tol(&self, lead: usize, rel: f64) -> Reduced {
        let (m, n) = (self.rows, self.cols);
        let mut a = self.a.clone();
        let scale = a.iter().fold(0.0f64, |s, v| s.max(v.abs()));
        let tol = scale * rel;
        let mut pivots = Vec::new();
        let mut r = 0;
        for c in 0..lead.min(n) {
            if r >= m {
                break;
            }
            let p = (r..m).max_by(|&i, &j| a[i * n + c].abs().total_cmp(&a[j * n + c].abs())).unwrap_or(r);
            if a[p * n + c].abs() <= tol {
                continue;
            }
            for k in 0..n {
                a.swap(r * n + k, p * n + k);
            }
            let d = a[r * n + c].clone();
            for k in 0..n {
                a[r * n + k] /= d;
            }
            for i in 0..m {
                if i == r {
                    continue;
                }
                let f = a[i * n + c];
                if f != 0.0 {
                    for k in 0..n {
                        a[i * n + k] -= f * a[r * n + k];
                    }
                }
            }
            pivots.push(c);
            r += 1;
        }
        // 丸めの残りを 0 にする
        for v in &mut a {
            if v.abs() <= tol {
                *v = 0.0;
            }
        }
        Reduced { rref: Matrix::new(m, n, a), pivots }
    }

    /// 階数（rank・dim の値。[`Self::reduce_judged`] で決める）
    pub fn rank(&self) -> usize {
        self.reduce_judged().0.pivots.len()
    }

    /// 掃き出した形 `red` から、零空間の基底（自由変数の 1 つを 1、ほかを 0 にした解）
    pub fn null_basis_of(&self, red: &Reduced) -> Vec<Vec<f64>> {
        (0..self.cols)
            .filter(|c| !red.pivots.contains(c))
            .map(|free| {
                let mut v = vec![0.0; self.cols];
                v[free] = 1.0;
                for (r, &p) in red.pivots.iter().enumerate() {
                    v[p] = -red.rref.at(r, free);
                }
                v
            })
            .collect()
    }

    /// 掃き出した形 `red` の 0 でない行
    pub fn rows_of(red: &Reduced) -> Vec<Vec<f64>> {
        (0..red.pivots.len()).map(|r| red.rref.row(r).to_vec()).collect()
    }

    /// 掃き出した形 `red` のピボットの列（元の行列の列そのもの）
    pub fn pivot_columns_of(&self, red: &Reduced) -> Vec<Vec<f64>> {
        red.pivots.iter().map(|&c| (0..self.rows).map(|i| self.at(i, c)).collect()).collect()
    }

    /// 零空間（A x = 0 の解）の正規直交基底
    pub fn null_space(&self) -> Vec<Vec<f64>> {
        orthonormalize(self.null_basis_of(&self.reduce(self.cols)))
    }

    /// 零空間の基底（掃き出した形のまま。自由変数の 1 つを 1、ほかを 0 にした解。式で見せるとき用）
    pub fn null_space_basis(&self) -> Vec<Vec<f64>> {
        self.null_space_basis_tol(1e-9)
    }

    /// [`Self::null_space_basis`] の、しきい値を決められるもの（[`Self::reduce_tol`]）
    pub fn null_space_basis_tol(&self, rel: f64) -> Vec<Vec<f64>> {
        self.null_basis_of(&self.reduce_tol(self.cols, rel))
    }

    /// 掃き出した形の 0 でない行（A x = 0 と同じ連立方程式の、独立な式の係数）
    pub fn reduced_rows(&self) -> Vec<Vec<f64>> {
        self.reduced_rows_tol(1e-9)
    }

    /// [`Self::reduced_rows`] の、しきい値を決められるもの（[`Self::reduce_tol`]）
    pub fn reduced_rows_tol(&self, rel: f64) -> Vec<Vec<f64>> {
        Self::rows_of(&self.reduce_tol(self.cols, rel))
    }

    /// 列空間の基底（ピボットの列そのもの。式で見せるとき用）
    pub fn pivot_columns(&self) -> Vec<Vec<f64>> {
        self.pivot_columns_of(&self.reduce(self.cols))
    }

    /// 列空間（像）の正規直交基底
    pub fn column_space(&self) -> Vec<Vec<f64>> {
        orthonormalize(self.pivot_columns())
    }

    /// 有理数で掃き出す（成分が有理数とみなせるときだけ。[`Self::rationals`]。係数が大きすぎたら None）。
    /// `1 + 10⁻¹²` も 0 でないピボットになる（#124）
    pub fn reduce_exact(&self) -> Option<Reduced> {
        let (m, n) = (self.rows, self.cols);
        let mut a: Vec<Rat> = self.rationals()?;
        let mut pivots = Vec::new();
        let mut r = 0;
        for c in 0..n {
            if r >= m {
                break;
            }
            let Some(p) = (r..m).find(|&i| !a[i * n + c].is_zero()) else { continue };
            for k in 0..n {
                a.swap(r * n + k, p * n + k);
            }
            let d = a[r * n + c].clone();
            for k in 0..n {
                a[r * n + k] = a[r * n + k].div(&d)?;
            }
            for i in 0..m {
                let f = a[i * n + c].clone();
                if i == r || f.is_zero() {
                    continue;
                }
                for k in 0..n {
                    a[i * n + k] = a[i * n + k].add(&f.mul(&a[r * n + k])?.neg())?;
                }
            }
            pivots.push(c);
            r += 1;
        }
        Some(Reduced { rref: Matrix::new(m, n, a.iter().map(|x| x.f()).collect()), pivots })
    }

    /// 特異値（大きい順に min(行, 列) 個。[`Self::svd`] の σ）
    pub fn singular_values(&self) -> Vec<f64> {
        self.svd().s
    }

    /// 特異値分解 A = U Σ Vᵀ（文書 14 の LX0）。片側ヤコビ法: A の列を右から回して直交させ、回した回転を V にためる。
    /// σᵢ = 回した後の列の長さ。σᵢ > 0 の列は uᵢ = A vᵢ / σᵢ、残りの u は直交する向きを足して埋める。
    /// 列が行より多い行列は、転置を分解して U と V を入れ替える。
    /// 向きは、vᵢ の絶対値の最大の成分が正になるようにそろえる（uᵢ も一緒に反転）
    pub fn svd(&self) -> Svd {
        let (m, n) = (self.rows, self.cols);
        if m < n {
            let t = self.transpose().svd();
            return Svd { u: t.v, s: t.s, v: t.u };
        }
        let mut w: Vec<Vec<f64>> = (0..n).map(|j| (0..m).map(|i| self.at(i, j)).collect()).collect();
        let mut v: Vec<Vec<f64>> = (0..n).map(|j| (0..n).map(|i| (i == j) as u8 as f64).collect()).collect();
        let dot = |a: &[f64], b: &[f64]| a.iter().zip(b).map(|(x, y)| x * y).sum::<f64>();
        for _ in 0..60 {
            let mut rotated = false;
            for p in 0..n {
                for q in p + 1..n {
                    let (alpha, beta, gamma) = (dot(&w[p], &w[p]), dot(&w[q], &w[q]), dot(&w[p], &w[q]));
                    if gamma == 0.0 || gamma.abs() <= 1e-15 * (alpha * beta).sqrt() {
                        continue;
                    }
                    rotated = true;
                    let zeta = (beta - alpha) / (2.0 * gamma);
                    let t = zeta.signum() / (zeta.abs() + (1.0 + zeta * zeta).sqrt());
                    let c = 1.0 / (1.0 + t * t).sqrt();
                    let s = c * t;
                    for col in [&mut w, &mut v] {
                        for i in 0..col[p].len() {
                            let (x, y) = (col[p][i], col[q][i]);
                            col[p][i] = c * x - s * y;
                            col[q][i] = s * x + c * y;
                        }
                    }
                }
            }
            if !rotated {
                break;
            }
        }
        let norms: Vec<f64> = w.iter().map(|c| dot(c, c).sqrt()).collect();
        let mut order: Vec<usize> = (0..n).collect();
        order.sort_by(|&a, &b| norms[b].total_cmp(&norms[a]));
        let s: Vec<f64> = order.iter().map(|&k| norms[k]).collect();
        let top = s.first().copied().unwrap_or(0.0);
        let mut vs: Vec<Vec<f64>> = order.iter().map(|&k| v[k].clone()).collect();
        // σ が丸め誤差の程度の列は、A v / σ の向きが当てにならないので、直交する向きで埋める（置き換えの誤差は 2σ 以下）
        let mut us: Vec<Vec<f64>> = Vec::new();
        for (i, &k) in order.iter().enumerate() {
            if !(s[i] > f64::EPSILON * top && s[i].is_finite()) {
                break;
            }
            us.push(w[k].iter().map(|x| x / s[i]).collect());
        }
        let r = us.len();
        // 向きをそろえる
        for i in 0..n {
            let big = vs[i].iter().copied().fold(0.0f64, |b, x| if x.abs() > b.abs() { x } else { b });
            if big < 0.0 {
                vs[i].iter_mut().for_each(|x| *x = -*x);
                if i < r {
                    us[i].iter_mut().for_each(|x| *x = -*x);
                }
            }
        }
        let mut cand = us;
        cand.extend((0..m).map(|j| (0..m).map(|i| (i == j) as u8 as f64).collect::<Vec<f64>>()));
        let mut us = orthonormalize(cand);
        us.truncate(m);
        let cols_to = |cs: &[Vec<f64>], k: usize| -> Matrix {
            let mut a = vec![0.0; k * k];
            for (j, c) in cs.iter().enumerate().take(k) {
                for i in 0..k {
                    a[i * k + j] = c[i];
                }
            }
            Matrix::new(k, k, a)
        };
        Svd { u: cols_to(&us, m), s, v: cols_to(&vs, n) }
    }

    /// ker・Im・rank の掃き出しと、階数の決め方（#124）。成分が有理数とみなせるなら（[`Self::rationals`]）有理数で正確に。そうでなければ特異値
    /// σ₁ ≥ σ₂ ≥ … で、σₖ ≤ 10⁻⁹ σ₁ を 0 とみなした階数 r にし、ちょうど r 本のピボットになる掃き出しを使う。
    /// 0 とみなした特異値が丸め誤差（16 max(m, n) ε σ₁）より大きければ [`RankHow::Approx`]
    pub fn reduce_judged(&self) -> (Reduced, RankHow) {
        if let Some(red) = self.reduce_exact() {
            return (red, RankHow::Exact);
        }
        let sv = self.singular_values();
        let top = sv.first().copied().unwrap_or(0.0);
        let k = self.rows.min(self.cols);
        if !(top > 0.0 && top.is_finite()) {
            return (self.reduce(self.cols), RankHow::Rounding);
        }
        let r = sv.iter().take(k).filter(|&&v| v > RANK_TOL * top).count();
        // ちょうど r 本のピボットになるしきい値（σ_r と σ_{r+1} の間の、対数で真ん中に近いもの）
        let hi = if r > 0 { sv[r - 1] / top } else { 1.0 };
        let lo = if r < k { (sv[r] / top).max(f64::EPSILON) } else { f64::EPSILON };
        let mid = (hi * lo).sqrt();
        let mut tries: Vec<f64> = (1..=16).map(|e| 10f64.powi(-e)).collect();
        tries.push(mid);
        tries.sort_by(|a, b| (a.ln() - mid.ln()).abs().total_cmp(&(b.ln() - mid.ln()).abs()));
        let red = tries.iter().map(|&rel| self.reduce_tol(self.cols, rel)).find(|red| red.pivots.len() == r).unwrap_or_else(|| self.reduce(self.cols));
        let r = red.pivots.len();
        let rounding = 16.0 * self.rows.max(self.cols) as f64 * f64::EPSILON * top;
        let how = if r < k && sv[r] > rounding { RankHow::Approx(sv[r], top) } else { RankHow::Rounding };
        (red, how)
    }

    /// 行列 × ベクトル
    pub fn apply(&self, x: &[f64]) -> Vec<f64> {
        (0..self.rows).map(|i| self.row(i).iter().zip(x).map(|(a, b)| a * b).sum()).collect()
    }
}

/// グラム・シュミットで正規直交にする（前のベクトルの 1 次結合になったものは捨てる）。
/// 捨てるのは、前のベクトルの成分を引いた残りの長さが丸めの目安（元の長さ × 次元 × 16ε）以下のものだけ（#354。
/// 前は元の長さの 10⁻⁹ 倍で、(1, 0) と (1, 10⁻¹⁰) の 2 本目を捨てていた）。2 回引くので、残りが小さくても直交は崩れない
pub fn orthonormalize(vs: Vec<Vec<f64>>) -> Vec<Vec<f64>> {
    orthonormalize_judged(vs, None)
}

/// [`orthonormalize`] の、捨てるかどうかを決めておけるもの。`keep` があれば、k 本目は `keep[k]` のときだけ残す
/// （成分が有理数なら [`independent_rows`] で正確に決める。#354）
pub(crate) fn orthonormalize_judged(vs: Vec<Vec<f64>>, keep: Option<&[bool]>) -> Vec<Vec<f64>> {
    let mut out: Vec<Vec<f64>> = Vec::new();
    for (k, mut v) in vs.into_iter().enumerate() {
        let len0 = v.iter().map(|x| x * x).sum::<f64>().sqrt();
        // 2 回引く（1 回だと、ほとんど平行なベクトルで直交が崩れる）
        for _ in 0..2 {
            for b in &out {
                let d: f64 = v.iter().zip(b).map(|(x, y)| x * y).sum();
                for (x, y) in v.iter_mut().zip(b) {
                    *x -= d * y;
                }
            }
        }
        let len = v.iter().map(|x| x * x).sum::<f64>().sqrt();
        let dropped = match keep.and_then(|k_| k_.get(k)) {
            Some(&kept) => !kept || !(len > 0.0 && len.is_finite()),
            None => !(len > 16.0 * v.len().max(1) as f64 * f64::EPSILON * len0.max(1e-300)),
        };
        if dropped {
            continue;
        }
        v.iter_mut().for_each(|x| *x /= len);
        out.push(v);
    }
    out
}

/// 有理数のベクトルの並びで、k 本目が前のベクトルの 1 次結合でないか（有理数で掃き出して正確に決める。#354）。係数が大きすぎたら None
pub(crate) fn independent_rows(vs: &[Vec<Rat>]) -> Option<Vec<bool>> {
    // 残したベクトルの階段形（行ごとにピボットの列）
    let mut basis: Vec<(usize, Vec<Rat>)> = Vec::new();
    let mut out = Vec::with_capacity(vs.len());
    for v in vs {
        let mut r = v.clone();
        for (p, b) in &basis {
            let f = r[*p].div(&b[*p])?;
            if f.is_zero() {
                continue;
            }
            for (x, y) in r.iter_mut().zip(b) {
                *x = x.add(&f.mul(y)?.neg())?;
            }
        }
        match r.iter().position(|x| !x.is_zero()) {
            Some(p) => {
                basis.push((p, r));
                out.push(true);
            }
            None => out.push(false),
        }
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rng(seed: &mut u64) -> f64 {
        *seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        ((*seed >> 33) as f64 / (1u64 << 31) as f64) * 2.0 - 1.0
    }

    #[test]
    fn rank_plus_nullity_is_columns() {
        let mut seed = 7u64;
        for (m, n, r) in [(3, 3, 3), (3, 3, 2), (2, 5, 2), (5, 3, 1), (4, 6, 3), (6, 6, 4)] {
            // 階数 r の行列: r 本の乱数の行の 1 次結合
            let base: Vec<Vec<f64>> = (0..r).map(|_| (0..n).map(|_| rng(&mut seed)).collect()).collect();
            let mut a = Vec::new();
            for i in 0..m {
                let coef: Vec<f64> = (0..r).map(|k| if i < r { (i == k) as u8 as f64 } else { rng(&mut seed) }).collect();
                for j in 0..n {
                    a.push((0..r).map(|k| coef[k] * base[k][j]).sum());
                }
            }
            let mat = Matrix::new(m, n, a);
            assert_eq!(mat.rank(), r.min(m), "{m}×{n}");
            let ns = mat.null_space();
            assert_eq!(mat.rank() + ns.len(), n);
            for b in &ns {
                let ab = mat.apply(b);
                assert!(ab.iter().map(|x| x * x).sum::<f64>().sqrt() < 1e-9);
                assert!((b.iter().map(|x| x * x).sum::<f64>() - 1.0).abs() < 1e-12);
            }
            // 列空間の基底は、零空間（転置の）と直交する
            let cs = mat.column_space();
            assert_eq!(cs.len(), mat.rank());
            for left in mat.transpose().null_space() {
                for c in &cs {
                    assert!(left.iter().zip(c).map(|(x, y)| x * y).sum::<f64>().abs() < 1e-9);
                }
            }
        }
    }

    #[test]
    fn reduce_augmented() {
        // x + y + z = 1, 2x + 2y + 2z = 2 → 1 本
        let m = Matrix::new(2, 4, vec![1.0, 1.0, 1.0, 1.0, 2.0, 2.0, 2.0, 2.0]);
        let red = m.reduce(3);
        assert_eq!(red.pivots, vec![0]);
        assert_eq!(&red.rref.a[4..], &[0.0; 4]);
        // x + y = 1, x + y = 2 → 矛盾（係数が 0 で右辺が 0 でない行）
        let m = Matrix::new(2, 4, vec![1.0, 1.0, 0.0, 1.0, 1.0, 1.0, 0.0, 2.0]);
        let red = m.reduce(3);
        assert_eq!(red.pivots.len(), 1);
        assert!(red.rref.at(1, 3).abs() > 0.5);
    }
}

/// 近い根をまとめる（前から順に、まとまりの平均との距離が tol 未満なら同じまとまり）
fn group_roots(z: &[num_complex::Complex64], tol: f64) -> Vec<Vec<num_complex::Complex64>> {
    let mut groups: Vec<Vec<num_complex::Complex64>> = Vec::new();
    for &r in z {
        match groups.iter_mut().find(|g| (g.iter().sum::<num_complex::Complex64>() / g.len() as f64 - r).norm() < tol) {
            Some(g) => g.push(r),
            None => groups.push(vec![r]),
        }
    }
    groups
}

/// 固有値 1 つ（重なりをまとめたもの）。im が 0 なら実数
#[derive(Debug, Clone, PartialEq)]
pub struct Eigenvalue {
    pub re: f64,
    pub im: f64,
    /// 重複度（固有多項式の根として何重か）
    pub mult: usize,
}

/// 固有空間が重複度より小さいときの文が言ってよいこと
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Defect {
    /// 対角化できない（有理数の計算で確かめた）
    Sure,
    /// 数値だけでは決められない
    Unsure,
}

impl Matrix {
    /// 対称行列か（向かい合う成分がちょうど等しい）
    pub fn symmetric(&self) -> bool {
        self.rows == self.cols && (0..self.rows).all(|i| (0..i).all(|j| self.at(i, j) == self.at(j, i)))
    }

    /// 対称行列の固有値（小さい順）。ヤコビ法: 固有多項式の根で求めると、近い固有値（$1 \pm 10^{-6}$）が丸めの平方根ほどずれる
    fn jacobi(&self) -> Vec<f64> {
        let n = self.rows;
        let mut a = self.a.clone();
        for _ in 0..64 {
            let off: f64 = (0..n).flat_map(|i| (0..n).filter(move |&j| j != i).map(move |j| (i, j))).map(|(i, j)| a[i * n + j].powi(2)).sum();
            if off == 0.0 {
                break;
            }
            for p in 0..n {
                for q in p + 1..n {
                    let apq = a[p * n + q];
                    if apq.abs() <= f64::EPSILON * 1e-3 * (a[p * n + p].abs().min(a[q * n + q].abs())) || apq == 0.0 {
                        (a[p * n + q], a[q * n + p]) = (0.0, 0.0);
                        continue;
                    }
                    let theta = (a[q * n + q] - a[p * n + p]) / (2.0 * apq);
                    let t = if theta.is_infinite() { 0.0 } else { (if theta < 0.0 { -1.0 } else { 1.0 }) / (theta.abs() + theta.hypot(1.0)) };
                    let c = 1.0 / t.hypot(1.0);
                    let s = t * c;
                    a[p * n + p] -= t * apq;
                    a[q * n + q] += t * apq;
                    (a[p * n + q], a[q * n + p]) = (0.0, 0.0);
                    for k in (0..n).filter(|&k| k != p && k != q) {
                        let (akp, akq) = (a[k * n + p], a[k * n + q]);
                        let (x, y) = (c * akp - s * akq, s * akp + c * akq);
                        (a[k * n + p], a[p * n + k]) = (x, x);
                        (a[k * n + q], a[q * n + k]) = (y, y);
                    }
                }
            }
        }
        let mut out: Vec<f64> = (0..n).map(|i| a[i * n + i]).collect();
        out.sort_by(f64::total_cmp);
        out
    }

    /// 固有値が丸めの程度まで正しく分かる行列（対称・三角）なら、その固有値（小さい順）
    fn sharp_eigenvalues(&self) -> Option<Vec<f64>> {
        let n = self.rows;
        let zero = |low: bool| (0..n).all(|i| (0..n).all(|j| if low { j >= i } else { j <= i } || self.at(i, j) == 0.0));
        if zero(true) || zero(false) {
            let mut d: Vec<f64> = (0..n).map(|i| self.at(i, i)).collect();
            d.sort_by(f64::total_cmp);
            return Some(d);
        }
        self.symmetric().then(|| self.jacobi())
    }

    /// 固有値 `ev` の固有空間（次元 `geo`）が重複度より小さいとき、「対角化できない」と言ってよいか:
    /// 成分と固有値が有理数で、有理数の計算の階数と重複度でも小さいときだけ
    pub fn defect(&self, ev: &Eigenvalue, geo: usize) -> Defect {
        let sure = || -> Option<bool> {
            let n = self.rows;
            let entries = self.rationals()?;
            let l = literal_rat(ev.re).or_else(|| (1..=12).find_map(|d| {
                let k = (ev.re * d as f64).round();
                ((k / d as f64 - ev.re).abs() <= 4.0 * f64::EPSILON * ev.re.abs()).then(|| Rat::new(k as i128, d)).flatten()
            }))?;
            let mut rows: Vec<Vec<Rat>> = entries.chunks(n).map(<[Rat]>::to_vec).collect();
            for (i, r) in rows.iter_mut().enumerate() {
                r[i] = r[i].add(&l.neg())?;
            }
            // 広い固有空間の次元 dim ker (A − λI)ⁿ は重複度。1 乗の核より広ければ、対角化できない
            let kernel = |m: &[Vec<Rat>]| Some(n - independent_rows(m)?.iter().filter(|x| **x).count());
            let mut square = Vec::with_capacity(n);
            for r in &rows {
                let mut row = Vec::with_capacity(n);
                for j in 0..n {
                    row.push(r.iter().zip(&rows).try_fold(Rat::zero(), |s, (x, y)| s.add(&x.mul(&y[j])?))?);
                }
                square.push(row);
            }
            let one = kernel(&rows)?;
            Some(one == geo && kernel(&square)? > one)
        };
        if ev.im == 0.0 && !self.symmetric() && sure() == Some(true) { Defect::Sure } else { Defect::Unsure }
    }

    /// 固有多項式 det(λI − A) の係数（λ⁰ から λⁿ の順。λⁿ の係数は 1）。ファデーエフ・ルヴェリエの方法
    pub fn char_poly(&self) -> Vec<f64> {
        let n = self.rows;
        let mut c = vec![0.0; n + 1];
        c[n] = 1.0;
        let mut m = vec![0.0; n * n]; // M₀ = 0
        for k in 1..=n {
            // M_k = A M_{k−1} + c_{n−k+1} I
            let mut next = vec![0.0; n * n];
            for i in 0..n {
                for j in 0..n {
                    let mut s = 0.0;
                    for l in 0..n {
                        s += self.at(i, l) * m[l * n + j];
                    }
                    next[i * n + j] = s + if i == j { c[n - k + 1] } else { 0.0 };
                }
            }
            m = next;
            // c_{n−k} = −tr(A M_k) / k
            let mut tr = 0.0;
            for i in 0..n {
                for l in 0..n {
                    tr += self.at(i, l) * m[l * n + i];
                }
            }
            c[n - k] = -tr / k as f64;
        }
        c
    }

    /// 固有値（正方行列だけ。対称・三角でない [`ROOTS`] 次より大きい行列は、空）。固有多項式の根をデュラン・ケルナー法で求め、近い根をまとめて重複度にする。
    /// 実数の固有値は小さい順、実数でないものは後ろ（実部の順）
    pub fn eigenvalues(&self) -> Vec<Eigenvalue> {
        use num_complex::Complex64 as C;
        let n = self.rows;
        if n == 0 || self.cols != n {
            return Vec::new();
        }
        let scale = self.a.iter().fold(0.0f64, |s, v| s.max(v.abs()));
        if scale == 0.0 {
            return vec![Eigenvalue { re: 0.0, im: 0.0, mult: n }];
        }
        if let Some(sharp) = self.sharp_eigenvalues() {
            // 丸めの程度（64nε × 成分の最大）しかずれないので、まとめるのも、分数に寄せるのもその幅だけ
            let tol = 64.0 * n as f64 * f64::EPSILON * scale;
            let neat = |v: f64| (1..=12).map(|d| (v * d as f64).round() / d as f64).find(|q| (v - q).abs() <= tol.min(1e-7 * v.abs().max(tol))).unwrap_or(v);
            let mut out: Vec<(Vec<f64>, f64)> = Vec::new();
            for v in sharp {
                match out.last_mut() {
                    Some((g, last)) if v - *last <= tol => {
                        g.push(v);
                        *last = v;
                    }
                    _ => out.push((vec![v], v)),
                }
            }
            // 丸めの幅の中の値は、0 と区別できない。階数の足りない分（正確に分かるとき）は、ちょうど 0
            // （成分が 10¹⁷ の 20×20 で、0 の 18 重根が −2.857143 と出ていた）
            let empty = std::cell::OnceCell::new();
            let nullity = || *empty.get_or_init(|| self.reduce_exact().map_or(n, |r| n - r.pivots.len()));
            let settled = |v: f64, mult: usize| if v != 0.0 && v.abs() <= tol && nullity() >= mult { 0.0 } else { neat(v) };
            return out.into_iter().map(|(g, _)| Eigenvalue { re: settled(g.iter().sum::<f64>() / g.len() as f64, g.len()), im: 0.0, mult: g.len() }).collect();
        }
        // 固有多項式の係数から根を求める道は、大きい行列では丸めで決まらない
        if n > ROOTS {
            return Vec::new();
        }
        let c = self.char_poly();
        let eval = |z: C| c.iter().rev().fold(C::new(0.0, 0.0), |acc, &k| acc * z + k);
        // 根の大きさの上限（コーシー）
        let bound = 1.0 + c[..n].iter().fold(0.0f64, |m, v| m.max(v.abs()));
        let mut z: Vec<C> = (0..n).map(|k| C::from_polar(bound * 0.9, 0.4 + 2.0 * std::f64::consts::PI * k as f64 / n as f64)).collect();
        for _ in 0..2000 {
            let mut change = 0.0f64;
            for i in 0..n {
                let mut den = C::new(1.0, 0.0);
                for j in 0..n {
                    if i != j {
                        den *= z[i] - z[j];
                    }
                }
                if den.norm() == 0.0 {
                    den = C::new(1e-300, 0.0);
                }
                let d = eval(z[i]) / den;
                z[i] -= d;
                change = change.max(d.norm());
            }
            if change <= 1e-15 * bound {
                break;
            }
            // 全部の根で、多項式の値が丸め誤差の程度（8nε Σ|cₖ||z|ᵏ 以下）になったら止める。重根のまわりでは
            // 一歩が丸め誤差の雑音で決まり、上の条件を満たさないまま 2000 回回っていた（文書 14 の LX0。3 × 3 の重根で 0.14 ms）
            let noise = |zi: C| 8.0 * n as f64 * f64::EPSILON * c.iter().rev().fold(0.0, |acc, &k| acc * zi.norm() + k.abs());
            if z.iter().all(|&zi| eval(zi).norm() <= noise(zi)) {
                break;
            }
        }
        // 分母 12 までの分数に近ければ、その分数にする。許し幅は値そのものの大きさの相対 10⁻⁷ と、丸めの雑音（64nε × 成分の最大）
        // （#353。前は 10⁻⁷·max(成分, 1) で、⟦100,0;0,0.000001⟧ の 10⁻⁶ を 0 に、0.500004 を 0.5 に寄せていた）
        let snap = |v: f64| -> f64 {
            let near = 1e-7 * v.abs() + 64.0 * n as f64 * f64::EPSILON * scale;
            for d in 1..=12 {
                let q = (v * d as f64).round() / d as f64;
                if (v - q).abs() < near {
                    return q;
                }
            }
            v
        };
        // 近い根をまとめる（重根は 1e−5 くらいまでしか合わないので、平均をとる）。許し幅は成分の大きさの相対（#352。
        // 前は 10⁻⁴·max(成分, 1) で、⟦0.00001,0;0,0.00002⟧ の 2 つの固有値をまとめていた）
        let tol = 1e-4 * scale;
        let mut out: Vec<Eigenvalue> = Vec::new();
        let mut todo: Vec<(Vec<C>, f64)> = group_roots(&z, tol).into_iter().map(|g| (g, tol)).collect();
        while let Some((members, tol)) = todo.pop() {
            let k = members.len();
            let mut g: C = members.iter().sum();
            // k 重の根のまとまりは、平均を (k − 1) 回微分した多項式のニュートン法で磨く（k 重の根は、そこでは単根）。
            // 平均は丸め誤差の雑音で 10⁻⁶ くらいずれる（上の止め方では虚部が残り、1 の 3 重根が実数でなくなる）
            if k > 1 {
                let mut d = c.clone();
                for _ in 1..k {
                    d = (1..d.len()).map(|i| i as f64 * d[i]).collect();
                }
                let dd: Vec<f64> = (1..d.len()).map(|i| i as f64 * d[i]).collect();
                let at = |p: &[f64], z: C| p.iter().rev().fold(C::new(0.0, 0.0), |acc, &x| acc * z + x);
                let start = g / k as f64;
                let mut m = start;
                for _ in 0..30 {
                    let den = at(&dd, m);
                    if den.norm() == 0.0 {
                        break;
                    }
                    let step = at(&d, m) / den;
                    m -= step;
                    if step.norm() <= 4.0 * f64::EPSILON * m.norm().max(1e-300) {
                        break;
                    }
                }
                if m.re.is_finite() && m.im.is_finite() && (m - start).norm() < tol {
                    g = m * k as f64;
                }
            }
            let m = g / k as f64;
            let im = if m.im.abs() < 1e-7 * scale { 0.0 } else { snap(m.im) };
            let ev = Eigenvalue { re: snap(m.re), im, mult: k };
            // まとめた実数の重根で A − λI の核が空なら、まとめすぎ（1 と 1.00005・1 ± 10⁻⁵i を 1 つにした。#352）。
            // 許し幅を 1/10 にしてまとめ直す（`@eig` の行・線形写像の行の固有空間と同じしきい値 10⁻⁷ で見る）
            if k > 1 && ev.im == 0.0 && tol > 1e-12 * scale && self.shifted(ev.re).null_space_basis_tol(1e-7).is_empty() {
                todo.extend(group_roots(&members, tol / 10.0).into_iter().map(|g| (g, tol / 10.0)));
                continue;
            }
            out.push(ev);
        }
        out.sort_by(|a, b| (a.im != 0.0).cmp(&(b.im != 0.0)).then(a.re.total_cmp(&b.re)).then(a.im.total_cmp(&b.im)));
        out
    }

    /// A − λI（正方行列だけ）
    pub fn shifted(&self, lambda: f64) -> Matrix {
        let mut a = self.a.clone();
        for i in 0..self.rows.min(self.cols) {
            a[i * self.cols + i] -= lambda;
        }
        Matrix::new(self.rows, self.cols, a)
    }
}
