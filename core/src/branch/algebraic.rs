//! 方程式で書くリーマン面（文書 1 `docs/plan-riemann-topology.md` の R4。D5 の書き方 `\{(z, w) \mid P(z, w) = 0\}`）。
//!
//! $P(z, w)$ を $w$ の多項式 $a_d(z) w^d + \dots + a_1(z) w + a_0(z)$ に分け（係数は $z$ の式）、格子の点ごとに $w$ の根を全部求めて
//! 値の集合にする（[`ValueSet`]）。リーマン面（R2 の [`super::riemann_mesh`]）は値の近さだけで対応を付けるので、根の並びは点ごとにばらばらでよい。
//! 分岐点は R2 と同じく「値の間隔の最小」から探し、ニュートン法の微分は陰関数の微分 $w' = -P_z / P_w$（係数の記号微分。できなければ係数の中心差分）。
//!
//! - 根はアバース法（全部の根を同時に更新する）。始めの値は、同じ呼び出しの 1 つ前の点の根（格子の点は隣どうしなので速い）、
//!   収束しなければ半径 $1 + \max_k |a_k / a_d|$ の円の上に等間隔
//! - 最高次の係数 $a_d(z)$ が 0 の点（根が無限遠へ飛ぶ）と、係数が有限でない点は、全部の値を NaN にする（R2 の「穴」。頂点を置かない）
//! - $w$ について重なった因子がある式（$(w^2 - z)^2 = 0$）は、どの点でも根が重なるので作らない（誤り）

use super::{Slopes, ValueSet};
use crate::eval::{Params, Program};
use crate::parser::{BinOp, Constant, Expr, Formula, Rel, SetE};
use num_complex::Complex64 as C;

/// $w$ の次数の上限（R2 の枝の数の上限と同じ）
const MAX_DEGREE: usize = super::MAX_BRANCHES;
/// 係数の式の中の $\operatorname{Re} z$・$\operatorname{Im} z$ の名前（式の名前と重ならないもの）
const RE: &str = "#zx";
const IM: &str = "#zy";
/// 多項式の中の $w$ の名前
const W: &str = "#w";
/// アバース法の回数の上限
const ITERATIONS: usize = 80;
/// 最高次の係数が、ほかの係数の大きさのこれ倍以下なら 0 とみなす（根が無限遠）
const LEADING_ZERO: f64 = 1e-14;
const ZERO: C = C::new(0.0, 0.0);
const NAN: C = C::new(f64::NAN, f64::NAN);

/// 行の式が `⦃(z, w) ∣ L = R⦄`（名前 2 つの点と、等式 1 つの条件）なら (z の名前, w の名前, L − R)。
/// 多項式かどうかはここでは見ない（[`Algebraic::new`]）
pub fn equation(source: &str) -> Option<(String, String, Expr)> {
    let s = source.trim();
    if !s.starts_with('⦃') || !s.ends_with('⦄') {
        return None;
    }
    let Ok(Formula::Set(SetE::Builder { point, cond })) = crate::parser::parse_formula(s, &[]) else { return None };
    let Expr::Tuple(names) = point else { return None };
    let [Expr::Var(z), Expr::Var(w)] = names.as_slice() else { return None };
    if z == w {
        return None;
    }
    let Formula::Chain(chain) = *cond else { return None };
    let ([l, r], [Rel::Eq]) = (chain.exprs.as_slice(), chain.rels.as_slice()) else { return None };
    Some((z.clone(), w.clone(), Expr::Bin(BinOp::Sub, Box::new(l.clone()), Box::new(r.clone()))))
}

/// 多項式（次数ごとの係数。None は 0）
type Poly = Vec<Option<Expr>>;

fn add(a: Option<Expr>, b: Option<Expr>) -> Option<Expr> {
    match (a, b) {
        (Some(a), Some(b)) => Some(Expr::Bin(BinOp::Add, Box::new(a), Box::new(b))),
        (a, None) => a,
        (None, b) => b,
    }
}

fn mul(a: &Expr, b: &Expr) -> Expr {
    match (a, b) {
        (Expr::Num(x), _) if *x == 1.0 => b.clone(),
        (_, Expr::Num(y)) if *y == 1.0 => a.clone(),
        _ => Expr::Bin(BinOp::Mul, Box::new(a.clone()), Box::new(b.clone())),
    }
}

fn poly_mul(a: &Poly, b: &Poly) -> Result<Poly, String> {
    let deg = (a.len() - 1) + (b.len() - 1);
    if deg > MAX_DEGREE {
        return Err(format!("次数が高すぎます（{MAX_DEGREE} まで）"));
    }
    let mut out: Poly = vec![None; deg + 1];
    for (i, x) in a.iter().enumerate() {
        let Some(x) = x else { continue };
        for (j, y) in b.iter().enumerate() {
            if let Some(y) = y {
                out[i + j] = add(out[i + j].take(), Some(mul(x, y)));
            }
        }
    }
    Ok(out)
}

/// $P$ を $w$ の多項式の係数 $a_0, \dots, a_d$ に分ける（足し算・引き算・掛け算・$w$ を含まない式での割り算・整数の累乗だけ）。
/// 次数の上の 0 の係数は除く（式の形で 0 と分かるものだけ）
pub fn coefficients(p: &Expr, w: &str) -> Result<Vec<Expr>, String> {
    let mut c = split(p, w)?;
    while c.len() > 1 && c.last().is_some_and(Option::is_none) {
        c.pop();
    }
    Ok(c.into_iter().map(|e| e.unwrap_or(Expr::Num(0.0))).collect())
}

fn split(e: &Expr, w: &str) -> Result<Poly, String> {
    if !e.uses_var(w) {
        return Ok(vec![Some(e.clone())]);
    }
    let not_poly = || Err(format!("{w} について多項式ではありません"));
    match e {
        Expr::Var(_) => Ok(vec![None, Some(Expr::Num(1.0))]),
        Expr::Neg(a) => Ok(split(a, w)?.into_iter().map(|c| c.map(|c| Expr::Neg(Box::new(c)))).collect()),
        Expr::Bin(op @ (BinOp::Add | BinOp::Sub), a, b) => {
            let (a, b) = (split(a, w)?, split(b, w)?);
            let n = a.len().max(b.len());
            Ok((0..n)
                .map(|k| {
                    let x = a.get(k).cloned().flatten();
                    let y = b.get(k).cloned().flatten();
                    let y = if *op == BinOp::Sub { y.map(|y| Expr::Neg(Box::new(y))) } else { y };
                    add(x, y)
                })
                .collect())
        }
        Expr::Bin(BinOp::Mul, a, b) => poly_mul(&split(a, w)?, &split(b, w)?),
        Expr::Bin(BinOp::Div, a, b) if !b.uses_var(w) => {
            Ok(split(a, w)?.into_iter().map(|c| c.map(|c| Expr::Bin(BinOp::Div, Box::new(c), b.clone()))).collect())
        }
        Expr::Bin(BinOp::Pow, a, b) => {
            let Expr::Num(k) = **b else { return not_poly() };
            if k < 0.0 || k.fract() != 0.0 {
                return not_poly();
            }
            if k > MAX_DEGREE as f64 {
                return Err(format!("次数が高すぎます（{MAX_DEGREE} まで）"));
            }
            let base = split(a, w)?;
            let mut out: Poly = vec![Some(Expr::Num(1.0))];
            for _ in 0..k as usize {
                out = poly_mul(&out, &base)?;
            }
            Ok(out)
        }
        _ => not_poly(),
    }
}

/// 多項式 $a_0 + a_1 w + \dots + a_d w^d$ の値と微分（ホーナー法）
fn horner(a: &[C], w: C) -> (C, C) {
    let mut p = ZERO;
    let mut dp = ZERO;
    for &c in a.iter().rev() {
        dp = dp * w + p;
        p = p * w + c;
    }
    (p, dp)
}

/// 半径 $1 + \max_k |a_k / a_d|$ の円の上に等間隔（実軸から少し回す。共役な根の組で対称にならないように）
fn circle(a: &[C], out: &mut [C]) {
    let d = out.len();
    let lead = a[d].norm();
    let r = 1.0 + a[..d].iter().map(|c| c.norm() / lead).fold(0.0, f64::max);
    for (k, z) in out.iter_mut().enumerate() {
        *z = C::from_polar(r, std::f64::consts::TAU * k as f64 / d as f64 + 0.4);
    }
}

/// アバース法で $d$ 個の根を `z` に求める（`z` の今の値が始めの値）。収束したか
fn aberth(a: &[C], z: &mut [C]) -> bool {
    let d = z.len();
    if d == 1 {
        z[0] = -a[0] / a[1];
        return finite(z[0]);
    }
    for _ in 0..ITERATIONS {
        let mut moved = 0.0f64;
        let mut size = 0.0f64;
        for i in 0..d {
            let (p, dp) = horner(a, z[i]);
            if p == ZERO {
                continue;
            }
            let ratio = p / dp;
            let mut s = ZERO;
            for j in 0..d {
                if j != i {
                    s += 1.0 / (z[i] - z[j]);
                }
            }
            let step = ratio / (1.0 - ratio * s);
            if !finite(step) {
                // 微分が 0 か、2 つの値が重なった: 少しずらして続ける
                z[i] += C::new(1e-8, 1e-8) * (1.0 + z[i].norm());
                moved = f64::INFINITY;
                continue;
            }
            z[i] -= step;
            moved = moved.max(step.norm());
            size = size.max(z[i].norm());
        }
        if moved <= 1e-15 * (1.0 + size) {
            return settled(a, z);
        }
    }
    false
}

/// 根の組がそろっているか: 有限で、2 つの近似が同じ単根に寄っていない（始めの値が対称だと、アバース法の反発が効かずに
/// 寄って 1 つの根を取りこぼすことがある）。近い 2 つの根は、そこで $P'$ も小さい（本当に重根に近い）ときだけ認める
fn settled(a: &[C], z: &[C]) -> bool {
    if !z.iter().all(|v| finite(*v)) {
        return false;
    }
    for (i, &zi) in z.iter().enumerate() {
        // 同じ根に寄った近似は、根の大きさに比べて丸めの誤差ほどしか違わない（重根に近い本当の根の組は √ε ほど離れる）
        if !z[i + 1..].iter().any(|zj| (zi - zj).norm() <= 1e-10 * zi.norm()) {
            continue;
        }
        let (_, dp) = horner(a, zi);
        let bound: f64 = a.iter().enumerate().skip(1).map(|(k, c)| k as f64 * c.norm() * zi.norm().powi(k as i32 - 1)).sum();
        if dp.norm() > 1e-4 * bound {
            return false;
        }
    }
    true
}

fn finite(z: C) -> bool {
    z.re.is_finite() && z.im.is_finite()
}

/// 根の組の、異なる根どうしの差の最小と、根の大きさの最大
fn spread(z: &[C]) -> (f64, f64) {
    let mut gap = f64::INFINITY;
    for (k, a) in z.iter().enumerate() {
        for b in &z[k + 1..] {
            gap = gap.min((a - b).norm());
        }
    }
    (gap, z.iter().map(|v| v.norm()).fold(0.0, f64::max))
}

/// 方程式 $P(z, w) = 0$ の根の集合（R4）
pub struct Algebraic {
    /// 係数 $a_0, \dots, a_d$ の式（変数は $\operatorname{Re} z$・$\operatorname{Im} z$）
    coef: Vec<Program>,
    /// 係数の $x$・$y$ での微分（記号微分。できなければ None で、係数の中心差分）
    dcoef: Option<(Vec<Program>, Vec<Program>)>,
    /// 中心差分の幅
    eps: f64,
    /// 最高次の係数が $z$ によるか（よらなければ根が無限遠へ飛ぶ点は無い）
    lead_varies: bool,
    /// $P$（$z$ を $\operatorname{Re} z + i \operatorname{Im} z$ に、$w$ を内部の名前に置き換えたもの。表示していない座標を使っているかを見る）
    pub poly: Expr,
}

impl Algebraic {
    /// `p` を `w` の多項式として読み、係数を `z` = Re z + i Im z の式にする。`dom` は Re z・Im z の範囲（重なった因子を調べる点・中心差分の幅）
    pub fn new(p: &Expr, z: &str, w: &str, params: &Params, dom: &[(f64, f64); 2]) -> Result<Algebraic, String> {
        let p = crate::expand::expand(p, params)?;
        let zc = Expr::Bin(
            BinOp::Add,
            Box::new(Expr::Var(RE.into())),
            Box::new(Expr::Bin(BinOp::Mul, Box::new(Expr::Const(Constant::I)), Box::new(Expr::Var(IM.into())))),
        );
        let p = p.substitute(&|n| {
            if n == z {
                Some(zc.clone())
            } else if n == w {
                Some(Expr::Var(W.into()))
            } else {
                None
            }
        });
        let exprs = coefficients(&p, W)?;
        if exprs.len() < 2 {
            return Err(format!("{w} を含む方程式ではありません"));
        }
        let vars = [RE, IM];
        let coef = exprs.iter().map(|e| Program::compile_with(e, &vars, params)).collect::<Result<Vec<_>, _>>()?;
        let compile = |var: &str| -> Option<Vec<Program>> {
            exprs.iter().map(|e| crate::diff::diff(e, var).ok().and_then(|d| Program::compile_with(&d, &vars, params).ok())).collect()
        };
        let dcoef = compile(RE).zip(compile(IM));
        let scale = (dom[0].1 - dom[0].0).abs().max((dom[1].1 - dom[1].0).abs()).max(1e-300);
        let lead_varies = exprs.last().is_some_and(|e| e.uses_var(RE) || e.uses_var(IM));
        let a = Algebraic { coef, dcoef, eps: 1e-7 * scale / 128.0, lead_varies, poly: p };
        a.check_squarefree(dom)?;
        Ok(a)
    }

    /// $w$ の次数（値の数）
    pub fn degree(&self) -> usize {
        self.coef.len() - 1
    }

    /// 係数を点ごとに計算する（点 p の係数 k は `[p * (d + 1) + k]`）
    fn coefficients_at(&self, progs: &[Program], xs: &[f64], ys: &[f64]) -> Vec<C> {
        super::eval_set(progs, &[xs, ys], xs.len())
    }

    /// 根を全部求める。点 p の根 k は `[p * d + k]`。最高次の係数が 0 の点・係数が有限でない点・収束しない点は NaN
    fn roots_from(&self, a: &[C], n: usize) -> Vec<C> {
        let d = self.degree();
        let mut out = vec![NAN; n * d];
        let mut prev: Option<Vec<C>> = None;
        let mut z = vec![ZERO; d];
        for p in 0..n {
            let c = &a[p * (d + 1)..(p + 1) * (d + 1)];
            let big = c.iter().map(|v| v.norm()).fold(0.0, f64::max);
            if !c.iter().all(|v| finite(*v)) || c[d].norm() <= LEADING_ZERO * big || big == 0.0 {
                prev = None;
                continue;
            }
            // 1 つ前の点の根から始める（重なっていれば円から）
            let warm = prev.as_ref().filter(|r| {
                let (gap, size) = spread(r);
                gap > 1e-9 * (1.0 + size)
            });
            let ok = match warm {
                Some(r) => {
                    z.copy_from_slice(r);
                    aberth(c, &mut z)
                }
                None => false,
            } || {
                circle(c, &mut z);
                aberth(c, &mut z)
            };
            // 決めた回数で収束しきらなくても、そろっていれば使う
            if ok || settled(c, &z) {
                out[p * d..(p + 1) * d].copy_from_slice(&z);
                prev = ok.then(|| z.clone());
            } else {
                prev = None;
            }
        }
        out
    }

    /// 最高次の係数 $a_d$ と、その $x$・$y$ での微分を点ごとに
    fn lead_at(&self, xs: &[f64], ys: &[f64]) -> (Vec<C>, Vec<C>, Vec<C>) {
        let d = self.degree();
        let lead = std::slice::from_ref(&self.coef[d]);
        let a = self.coefficients_at(lead, xs, ys);
        match &self.dcoef {
            Some((dx, dy)) => (a, self.coefficients_at(&dx[d..], xs, ys), self.coefficients_at(&dy[d..], xs, ys)),
            None => {
                let e = self.eps;
                let at = |sx: f64, sy: f64| {
                    let p: Vec<f64> = xs.iter().map(|x| x + sx).collect();
                    let q: Vec<f64> = ys.iter().map(|y| y + sy).collect();
                    self.coefficients_at(lead, &p, &q)
                };
                let diff = |p: Vec<C>, q: Vec<C>| p.iter().zip(&q).map(|(a, b)| (a - b) / (2.0 * e)).collect::<Vec<C>>();
                (a, diff(at(e, 0.0), at(-e, 0.0)), diff(at(0.0, e), at(0.0, -e)))
            }
        }
    }

    /// どの点でも根が重なる（$w$ について重なった因子がある）なら誤り
    fn check_squarefree(&self, dom: &[(f64, f64); 2]) -> Result<(), String> {
        if self.degree() < 2 {
            return Ok(());
        }
        // 範囲の中の、格子に乗りにくい 7 点
        let fr = [0.137, 0.291, 0.418, 0.553, 0.672, 0.809, 0.934];
        let xs: Vec<f64> = fr.iter().map(|t| dom[0].0 + t * (dom[0].1 - dom[0].0)).collect();
        let ys: Vec<f64> = fr.iter().rev().map(|t| dom[1].0 + t * (dom[1].1 - dom[1].0)).collect();
        let roots = self.values(&xs, &ys);
        let d = self.degree();
        let mut seen = 0;
        for r in roots.chunks_exact(d) {
            if !r.iter().all(|v| finite(*v)) {
                continue;
            }
            seen += 1;
            let (gap, size) = spread(r);
            if gap > 1e-6 * (1.0 + size) {
                return Ok(());
            }
        }
        if seen == 0 {
            return Ok(());
        }
        Err("方程式が w について重なった因子を持ちます（どの点でも根が重なります）".into())
    }
}

impl ValueSet for Algebraic {
    fn sheets(&self) -> usize {
        self.degree()
    }

    fn truncated(&self) -> bool {
        false
    }

    fn values(&self, xs: &[f64], ys: &[f64]) -> Vec<C> {
        let a = self.coefficients_at(&self.coef, xs, ys);
        self.roots_from(&a, xs.len())
    }

    /// 最高次の係数 $a_d(z)$ の零点（根が無限遠へ飛ぶ所）。格子で $|a_d|$ が周り 8 点より小さい点から、ニュートン法で詰める。
    /// 詰めた点で [`ValueSet::values`] が NaN になる（$|a_d|$ がほかの係数の $10^{-14}$ 倍以下）ものだけ
    fn poles(&self, dom: [(f64, f64); 2], n: usize) -> Vec<C> {
        if !self.lead_varies {
            return Vec::new();
        }
        let n = n.clamp(2, 1000);
        let m = n + 1;
        let [(x0, x1), (y0, y1)] = dom;
        let (hx, hy) = ((x1 - x0) / n as f64, (y1 - y0) / n as f64);
        let h = hx.min(hy);
        let xs: Vec<f64> = (0..m * m).map(|p| x0 + (p % m) as f64 * hx).collect();
        let ys: Vec<f64> = (0..m * m).map(|p| y0 + (p / m) as f64 * hy).collect();
        let d = self.degree();
        let lead = self.coefficients_at(std::slice::from_ref(&self.coef[d]), &xs, &ys);
        let size: Vec<f64> = lead.iter().map(|v| if finite(*v) { v.norm() } else { f64::NAN }).collect();
        let mut starts: Vec<C> = Vec::new();
        for j in 0..m {
            for i in 0..m {
                let g = size[j * m + i];
                if !g.is_finite() {
                    continue;
                }
                let mut lowest = true;
                let mut higher = false;
                for (di, dj) in [(-1i64, -1i64), (0, -1), (1, -1), (-1, 0), (1, 0), (-1, 1), (0, 1), (1, 1)] {
                    let (ii, jj) = (i as i64 + di, j as i64 + dj);
                    if ii < 0 || jj < 0 || ii >= m as i64 || jj >= m as i64 {
                        continue;
                    }
                    let q = size[jj as usize * m + ii as usize];
                    if q < g {
                        lowest = false;
                    }
                    if q > g {
                        higher = true;
                    }
                }
                if lowest && (higher || g == 0.0) {
                    starts.push(C::new(xs[j * m + i], ys[j * m + i]));
                }
            }
        }
        starts.truncate(4096);
        let mut found: Vec<C> = Vec::new();
        for start in starts {
            let mut z = start;
            let mut done = false;
            for _ in 0..80 {
                let (a, ax, ay) = self.lead_at(&[z.re], &[z.im]);
                let (a, ax, ay) = (a[0], ax[0], ay[0]);
                if a == ZERO {
                    done = true;
                    break;
                }
                // 正則なら複素数のニュートン法、そうでなければ 2 つの実数の未知数（Re a = Im a = 0）
                let step = if (ay - C::i() * ax).norm() <= 1e-6 * ax.norm() {
                    -a / ax
                } else {
                    let det = ax.re * ay.im - ay.re * ax.im;
                    C::new((-a.re * ay.im + ay.re * a.im) / det, (-ax.re * a.im + a.re * ax.im) / det)
                };
                if !finite(step) || (z + step - start).norm() > 2.5 * h {
                    break;
                }
                z += step;
                if step.norm() <= 1e-14 * (h + z.norm()) {
                    done = true;
                    break;
                }
            }
            let inside = z.re >= x0 - 1e-3 * h && z.re <= x1 + 1e-3 * h && z.im >= y0 - 1e-3 * h && z.im <= y1 + 1e-3 * h;
            if !done || !inside || found.iter().any(|f| (f - z).norm() <= 1e-7 * h) {
                continue;
            }
            // 値が本当に NaN になる所（根が無限遠）だけ
            if self.values(&[z.re], &[z.im]).iter().all(|w| !finite(*w)) {
                found.push(z);
            }
        }
        found
    }

    /// 陰関数の微分: $\partial w/\partial x = -P_x / P_w$、$\partial w/\partial y = -P_y / P_w$（根ごとに。並びは値と同じ）
    fn slopes(&self) -> Option<Slopes<'_>> {
        Some(Box::new(move |xs: &[f64], ys: &[f64]| {
            let n = xs.len();
            let d = self.degree();
            let a = self.coefficients_at(&self.coef, xs, ys);
            let roots = self.roots_from(&a, n);
            let (ax, ay) = match &self.dcoef {
                Some((dx, dy)) => (self.coefficients_at(dx, xs, ys), self.coefficients_at(dy, xs, ys)),
                None => {
                    let e = self.eps;
                    let at = |sx: f64, sy: f64| {
                        let a: Vec<f64> = xs.iter().map(|x| x + sx).collect();
                        let b: Vec<f64> = ys.iter().map(|y| y + sy).collect();
                        self.coefficients_at(&self.coef, &a, &b)
                    };
                    let diff = |p: Vec<C>, q: Vec<C>| p.iter().zip(&q).map(|(a, b)| (a - b) / (2.0 * e)).collect::<Vec<C>>();
                    (diff(at(e, 0.0), at(-e, 0.0)), diff(at(0.0, e), at(0.0, -e)))
                }
            };
            let mut wx = vec![NAN; n * d];
            let mut wy = vec![NAN; n * d];
            for p in 0..n {
                let k0 = p * (d + 1);
                for k in 0..d {
                    let w = roots[p * d + k];
                    let (_, pw) = horner(&a[k0..k0 + d + 1], w);
                    let (px, _) = horner(&ax[k0..k0 + d + 1], w);
                    let (py, _) = horner(&ay[k0..k0 + d + 1], w);
                    wx[p * d + k] = -px / pw;
                    wy[p * d + k] = -py / pw;
                }
            }
            (roots, wx, wy)
        }))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::parser::parse;

    fn poly(src: &str) -> Vec<f64> {
        // 係数を z = 0 で計算する（定数の係数だけの式で使う）
        let p = parse(src).unwrap();
        coefficients(&p, "w")
            .unwrap()
            .iter()
            .map(|e| {
                let mut out = [ZERO];
                Program::compile_with(e, &[], &Params::new()).unwrap().eval_batch(&[], &mut out);
                out[0].re
            })
            .collect()
    }

    #[test]
    fn splits_into_coefficients() {
        assert_eq!(poly("w^3 + w - 2"), vec![-2.0, 1.0, 0.0, 1.0]);
        assert_eq!(poly("(w - 1)(w + 2)"), vec![-2.0, 1.0, 1.0]);
        assert_eq!(poly("(2w + 1)^2 / 4 - 3"), vec![0.25 - 3.0, 1.0, 1.0]);
        assert_eq!(poly("-(w^2) + 5"), vec![5.0, 0.0, -1.0]);
        assert!(coefficients(&parse("sqrt(w) - 1").unwrap(), "w").is_err());
        assert!(coefficients(&parse("1/w - 1").unwrap(), "w").is_err());
        assert!(coefficients(&parse("w^0.5").unwrap(), "w").is_err());
    }

    #[test]
    fn reads_the_set_builder_line() {
        let (z, w, _) = equation(" ⦃(z,w)∣w^2=z^3-1⦄ ").unwrap();
        assert_eq!((z.as_str(), w.as_str()), ("z", "w"));
        assert!(equation("⦃(z,w)∣w^2<z⦄").is_none());
        assert!(equation("⦃(x,y,z)∣x=y⦄").is_none());
        assert!(equation("w^2 = z").is_none());
    }

    #[test]
    fn aberth_finds_all_roots() {
        // (w − 1)(w − 2)(w + 3i)(w − 0.5 + 0.5i)
        let r = [C::new(1.0, 0.0), C::new(2.0, 0.0), C::new(0.0, -3.0), C::new(0.5, -0.5)];
        let mut a = vec![C::new(1.0, 0.0)];
        for root in r {
            let mut next = vec![ZERO; a.len() + 1];
            for (k, c) in a.iter().enumerate() {
                next[k + 1] += c;
                next[k] -= c * root;
            }
            a = next;
        }
        let mut z = vec![ZERO; 4];
        circle(&a, &mut z);
        assert!(aberth(&a, &mut z));
        for root in r {
            assert!(z.iter().any(|v| (v - root).norm() < 1e-12), "{root} が無い {z:?}");
        }
    }

    #[test]
    fn roots_of_w_cubed_plus_w() {
        let dom = [(-3.0, 3.0), (-3.0, 3.0)];
        let p = parse("w^3 + w - z").unwrap();
        let a = Algebraic::new(&p, "z", "w", &Params::new(), &dom).unwrap();
        assert_eq!(a.sheets(), 3);
        let xs = [0.5, -1.25, 2.0];
        let ys = [0.25, 0.0, -2.5];
        let v = a.values(&xs, &ys);
        for (p, r) in v.chunks_exact(3).enumerate() {
            let z = C::new(xs[p], ys[p]);
            for w in r {
                assert!((w * w * w + w - z).norm() < 1e-12, "{z}: {w}");
            }
        }
        // 微分は 1/(3w² + 1)（正則なので ∂/∂y = i ∂/∂x）
        let (vals, wx, wy) = (a.slopes().unwrap())(&xs, &ys);
        for k in 0..vals.len() {
            let want = 1.0 / (3.0 * vals[k] * vals[k] + 1.0);
            assert!((wx[k] - want).norm() < 1e-10 && (wy[k] - C::i() * want).norm() < 1e-10);
        }
    }

    #[test]
    fn repeated_factor_is_an_error() {
        let dom = [(-3.0, 3.0), (-3.0, 3.0)];
        let p = parse("(w^2 - z)^2").unwrap();
        assert!(Algebraic::new(&p, "z", "w", &Params::new(), &dom).is_err());
    }

    #[test]
    fn leading_zero_is_a_hole() {
        let dom = [(-3.0, 3.0), (-3.0, 3.0)];
        let p = parse("(z - 2) w^2 + w - 1").unwrap();
        let a = Algebraic::new(&p, "z", "w", &Params::new(), &dom).unwrap();
        let v = a.values(&[2.0, 1.0], &[0.0, 0.0]);
        assert!(v[..2].iter().all(|w| w.re.is_nan()));
        assert!(v[2..].iter().all(|w| finite(*w)));
    }
}
