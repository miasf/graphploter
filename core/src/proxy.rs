//! 特殊関数の代理（`docs/plan-performance.md` の Q1）。
//!
//! `hypU(1, 2.5, x)` のような特殊関数は 1 回の計算が数 µs〜十数 µs かかる。描く範囲で引数が動く範囲 $[a, b]$ が分かれば、
//! その範囲だけで十分正確な「多項式の継ぎ合わせ」（区間ごとのチェビシェフ補間。次数 16）を最初に 1 回作り、点ごとにはそれを使う。
//!
//! - **作り方**（[`build`]）: 区間のチェビシェフ点 17 個の値から係数を出し、末尾 4 つの係数の最大が「その区間の値の最大 × `tol`」以下なら採る。
//!   超えたら半分に割る。割る深さは 12 まで・評価の回数は `budget` まで。深さが尽きた区間（極・端の特異点の近く）と、評価の回数が尽きて
//!   残った区間は `exact`（その区間は元の関数で計算する）。区間は幅の広い順（浅い順）に調べるので、回数が尽きたときに `exact` で残るのは、
//!   極・特異点の近くの細い区間になる
//! - **値が複素数の関数**: 実部と虚部を別々に補間する（`im: Some`）。区間の標本が全部実数なら `im: None`（実数の道で計算できる）
//! - **保証は無い**: 末尾の係数が小さいことは見積もりで、区間の中の細い山を見落とすことがある（計画 6 章の 4）。
//!   だから使うのは形を作る点の計算だけ（D7）。区間演算・定数の値・近似値の表示には使わない
//!
//! 評価はクレンショーの漸化式: $p(t) = \sum_{k=0}^{16} c_k T_k(t)$ を、$b_{17} = b_{18} = 0$、$b_k = c_k + 2t\,b_{k+1} - b_{k+2}$、
//! $p(t) = c_0 + t\,b_1 - b_2$ で求める。

use crate::functions::Func;
use num_complex::Complex64 as C;
use std::collections::VecDeque;

/// 補間の次数
pub const DEGREE: usize = 16;
/// 1 つの区間の標本の数（= 係数の数）
pub const NODES: usize = DEGREE + 1;
/// 区間を割る深さの上限
pub const MAX_DEPTH: u32 = 12;
/// 誤差の見積もりに使う末尾の係数の数
const TAIL: usize = 4;
/// 既定の許容（区間の値の最大に対する、末尾の係数の大きさ）。完了の条件（値の最大の 1e-12）より 1 桁小さくする
pub const TOL: f64 = 1e-13;
/// 作る価値の見積もり: 点の数 ≥ 作るのに使う評価の回数 × これ のときだけ作る
pub const WORTH: usize = 20;
/// 元の関数の計算の揺れの上限（区間の値の最大に対する、末尾の係数の大きさ）。末尾の係数が `TOL` まで下がらなくても、
/// これ以下で平らになっていれば（1 つ手前の 4 つの係数が末尾の `PLATEAU` 倍以下）、揺れとみなして採る
pub const NOISE: f64 = 1e-9;
const PLATEAU: f64 = 8.0;

/// 1 つの区間の補間（`lo`〜`hi`）。`exact` なら係数は使わず、元の関数で計算する
#[derive(Debug, Clone)]
pub struct ChebPiece {
    pub lo: f64,
    pub hi: f64,
    /// 実部の係数（$c_0$ は半分にしたもの。そのまま $\sum c_k T_k$）
    pub re: [f64; NODES],
    /// 虚部の係数（区間の標本が全部実数なら None）
    pub im: Option<[f64; NODES]>,
    pub exact: bool,
}

/// 代理（区間ごとのチェビシェフ補間の継ぎ合わせ）。区間は `lo`〜`hi` を隙間なく覆い、左から並ぶ
#[derive(Debug, Clone)]
pub struct Proxy {
    pub pieces: Vec<ChebPiece>,
    pub lo: f64,
    pub hi: f64,
    /// 採った区間の標本の |f| の最大
    pub max_abs: f64,
    /// 採った区間の、末尾 4 つの係数の和の、その区間の値の最大に対する比の最大（誤差の見積もり）
    pub est_err: f64,
    /// 作るのに使った評価の回数
    pub evals: usize,
    /// 区間ごとの右端（二分探索用。`pieces[k].hi`）
    his: Vec<f64>,
}

/// 1 点の値の引き方の結果
pub enum Lookup {
    /// 実数の区間の値
    Real(f64),
    /// 複素数の区間の値
    Complex(C),
    /// 範囲の外・`exact` の区間: 元の関数で計算する
    Exact,
}

/// チェビシェフ点（第 1 種）の cos: `COS[j][k]` = cos(j (k + 1/2) π / 17)
fn cos_table() -> &'static [[f64; NODES]; NODES] {
    static TABLE: std::sync::OnceLock<[[f64; NODES]; NODES]> = std::sync::OnceLock::new();
    TABLE.get_or_init(|| {
        let mut t = [[0.0; NODES]; NODES];
        for (j, row) in t.iter_mut().enumerate() {
            for (k, v) in row.iter_mut().enumerate() {
                *v = (j as f64 * (k as f64 + 0.5) * std::f64::consts::PI / NODES as f64).cos();
            }
        }
        t
    })
}

/// 区間 [a, b] のチェビシェフ点 x_k = (a + b)/2 + (b − a)/2 · cos((k + 1/2)π/17)
fn nodes(a: f64, b: f64) -> [f64; NODES] {
    let cos = cos_table();
    let (mid, half) = (0.5 * (a + b), 0.5 * (b - a));
    std::array::from_fn(|k| mid + half * cos[1][k])
}

/// 標本の値から係数（DCT の式。17 点なので直接）。$c_0$ は半分にしておく
fn coeffs(v: &[f64; NODES]) -> [f64; NODES] {
    let cos = cos_table();
    let mut c = [0.0; NODES];
    for (j, cj) in c.iter_mut().enumerate() {
        let s: f64 = v.iter().zip(&cos[j]).map(|(f, c)| f * c).sum();
        *cj = 2.0 * s / NODES as f64;
    }
    c[0] *= 0.5;
    c
}

/// クレンショーの漸化式で $\sum c_k T_k(t)$
#[inline]
fn clenshaw(c: &[f64; NODES], t: f64) -> f64 {
    let t2 = t + t;
    let (mut b1, mut b2) = (0.0f64, 0.0f64);
    for &ck in c[1..].iter().rev() {
        let b0 = ck + t2 * b1 - b2;
        b2 = b1;
        b1 = b0;
    }
    c[0] + t * b1 - b2
}

fn tail(c: &[f64; NODES]) -> (f64, f64) {
    let t = &c[NODES - TAIL..];
    (t.iter().fold(0.0f64, |m, v| m.max(v.abs())), t.iter().map(|v| v.abs()).sum())
}

/// 末尾の 1 つ手前の 4 つの係数の最大（揺れの見分け: なめらかな関数なら末尾よりずっと大きい）
fn middle(c: &[f64; NODES]) -> f64 {
    c[NODES - 2 * TAIL..NODES - TAIL].iter().fold(0.0f64, |m, v| m.max(v.abs()))
}

impl ChebPiece {
    fn exact(lo: f64, hi: f64) -> ChebPiece {
        ChebPiece { lo, hi, re: [0.0; NODES], im: None, exact: true }
    }

    /// 区間の中の x を [-1, 1] に写した t
    #[inline]
    fn t(&self, x: f64) -> f64 {
        ((x - self.lo) - (self.hi - x)) / (self.hi - self.lo)
    }
}

impl Proxy {
    /// x の入る区間（範囲の外・NaN なら None）
    #[inline]
    pub fn piece_at(&self, x: f64) -> Option<&ChebPiece> {
        if !(x >= self.lo && x <= self.hi) {
            return None;
        }
        let k = self.his.partition_point(|&h| h < x);
        self.pieces.get(k)
    }

    /// x での値の引き方
    #[inline]
    pub fn lookup(&self, x: f64) -> Lookup {
        match self.piece_at(x) {
            Some(p) if !p.exact => {
                let t = p.t(x);
                match &p.im {
                    None => Lookup::Real(clenshaw(&p.re, t)),
                    Some(im) => Lookup::Complex(C::new(clenshaw(&p.re, t), clenshaw(im, t))),
                }
            }
            _ => Lookup::Exact,
        }
    }

    /// x での代理の値。範囲の外・`exact` の区間は None（元の関数で計算する）
    #[inline]
    pub fn eval(&self, x: f64) -> Option<C> {
        match self.lookup(x) {
            Lookup::Real(v) => Some(C::new(v, 0.0)),
            Lookup::Complex(z) => Some(z),
            Lookup::Exact => None,
        }
    }

    /// 実数の値の区間が 1 つでもあるか（実数の道で計算してみる価値があるか）
    pub fn has_real(&self) -> bool {
        self.pieces.iter().any(|p| !p.exact && p.im.is_none())
    }

    /// `exact` の区間の数
    pub fn exact_pieces(&self) -> usize {
        self.pieces.iter().filter(|p| p.exact).count()
    }

    /// `exact` の区間の幅の合計
    pub fn exact_width(&self) -> f64 {
        self.pieces.iter().filter(|p| p.exact).map(|p| p.hi - p.lo).sum()
    }
}

/// 代理を作る（評価の回数も返す。作れなかったときも、使った回数は返す）。
/// `f` は元の関数、`lo`〜`hi` は引数の範囲、`tol` は許容（区間の値の最大に対する、末尾の係数の大きさ）、`budget` は評価の回数の上限。
/// 採った区間の幅が範囲の半分に満たなければ None（作っても、ほとんどの点で元の関数を呼ぶので）
pub fn build_counted(f: &dyn Fn(f64) -> C, lo: f64, hi: f64, tol: f64, budget: usize) -> (Option<Proxy>, usize) {
    build_noise(f, lo, hi, tol, NOISE, budget)
}

/// [`build_counted`] で、揺れの上限（[`NOISE`]）を指定するもの（調べる用。0 なら揺れの区間を採らない）
pub fn build_noise(f: &dyn Fn(f64) -> C, lo: f64, hi: f64, tol: f64, noise: f64, budget: usize) -> (Option<Proxy>, usize) {
    if !(lo.is_finite() && hi.is_finite() && lo < hi) || budget < NODES {
        return (None, 0);
    }
    // 幅の広い順（= 浅い順）に調べる。評価の回数が尽きたら、残りは exact
    let mut queue: VecDeque<(f64, f64, u32)> = VecDeque::from([(lo, hi, 0)]);
    let mut done: Vec<ChebPiece> = Vec::new();
    let mut evals = 0usize;
    let (mut max_abs, mut est_err) = (0.0f64, 0.0f64);
    while let Some((a, b, depth)) = queue.pop_front() {
        if evals + NODES > budget {
            done.push(ChebPiece::exact(a, b));
            continue;
        }
        evals += NODES;
        let xs = nodes(a, b);
        let vals: [C; NODES] = std::array::from_fn(|k| f(xs[k]));
        let finite = vals.iter().all(|v| v.re.is_finite() && v.im.is_finite());
        // 区間がもう割れない（浮動小数点の幅の限界）ときも exact
        let mid = 0.5 * (a + b);
        let can_split = depth < MAX_DEPTH && mid > a && mid < b;
        if finite {
            let re: [f64; NODES] = std::array::from_fn(|k| vals[k].re);
            let cre = coeffs(&re);
            let complex = vals.iter().any(|v| v.im != 0.0);
            let cim = complex.then(|| coeffs(&std::array::from_fn(|k| vals[k].im)));
            let scale = vals.iter().fold(0.0f64, |m, v| m.max(v.norm()));
            let (mut tmax, mut tsum) = tail(&cre);
            let mut mid = middle(&cre);
            if let Some(ci) = &cim {
                let (m, s) = tail(ci);
                tmax = tmax.max(m);
                tsum = tsum.max(s);
                mid = mid.max(middle(ci));
            }
            // 揺れの区間: 係数が小さいまま平らになった（それより後ろの係数は、元の関数の計算の揺れ）
            let plateau = tmax <= noise * scale && mid <= PLATEAU * tmax;
            if tmax <= tol * scale || plateau {
                max_abs = max_abs.max(scale);
                if scale > 0.0 {
                    est_err = est_err.max(tsum / scale);
                }
                done.push(ChebPiece { lo: a, hi: b, re: cre, im: cim, exact: false });
                continue;
            }
        }
        if can_split {
            queue.push_back((a, mid, depth + 1));
            queue.push_back((mid, b, depth + 1));
        } else {
            done.push(ChebPiece::exact(a, b));
        }
    }
    done.sort_by(|p, q| p.lo.total_cmp(&q.lo));
    // 隣り合う exact の区間はまとめる（探す区間を減らす）
    let mut pieces: Vec<ChebPiece> = Vec::with_capacity(done.len());
    for p in done {
        match pieces.last_mut() {
            Some(last) if last.exact && p.exact => last.hi = p.hi,
            _ => pieces.push(p),
        }
    }
    let accepted: f64 = pieces.iter().filter(|p| !p.exact).map(|p| p.hi - p.lo).sum();
    if accepted < 0.5 * (hi - lo) {
        return (None, evals);
    }
    let his = pieces.iter().map(|p| p.hi).collect();
    (Some(Proxy { pieces, lo, hi, max_abs, est_err, evals, his }), evals)
}

/// 代理を作る（[`build_counted`] の、使った回数を返さない形）
pub fn build(f: &dyn Fn(f64) -> C, lo: f64, hi: f64, tol: f64, budget: usize) -> Option<Proxy> {
    build_counted(f, lo, hi, tol, budget).0
}

/// 代理にする関数か（特殊関数。初等関数・丸め・整数の関数・場合分けは入れない）。
/// 組合せの関数（`nCr`・`nPr`）と整数の関数は、整数の点でちょうどの値になることを使う所があるので入れない
pub fn proxyable(f: Func) -> bool {
    use Func::*;
    matches!(
        f,
        Gamma
            | LogGamma
            | GammaRegP
            | GammaRegQ
            | Beta
            | BetaReg
            | Digamma
            | Polygamma
            | Zeta
            | Polylog
            | Eta
            | Erf
            | Erfc
            | Erfi
            | Dawson
            | FresnelS
            | FresnelC
            | Ei
            | ExpIntE
            | LogInt
            | SinInt
            | CosInt
            | SinhInt
            | CoshInt
            | BesselJ
            | BesselY
            | BesselI
            | BesselK
            | HankelH1
            | HankelH2
            | SphericalJ
            | SphericalY
            | AiryAi
            | AiryBi
            | AiryAiPrime
            | AiryBiPrime
            | LegendreP
            | HermiteH
            | LaguerreL
            | GegenbauerC
            | JacobiP
            | SphericalHarmonicY
            | Hyp0F1
            | Hyp1F1
            | Hyp2F1
            | HypU
            | EllipticK
            | EllipticE
            | EllipticF
            | EllipticPi
            | JacobiSN
            | JacobiCN
            | JacobiDN
            | WeierstrassP
            | WeierstrassPPrime
            | LambertW
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn polynomial_is_exact_and_smooth_functions_converge() {
        // 次数 16 以下の多項式は 1 つの区間でちょうど
        let p = build(&|x| C::new(3.0 * x.powi(5) - x + 2.0, 0.0), -2.0, 3.0, TOL, 1000).unwrap();
        assert_eq!(p.pieces.len(), 1);
        for k in 0..=100 {
            let x = -2.0 + 5.0 * k as f64 / 100.0;
            let v = p.eval(x).unwrap().re;
            assert!((v - (3.0 * x.powi(5) - x + 2.0)).abs() < 1e-11, "{x}: {v}");
        }
        // 範囲の外・NaN は None
        assert!(p.eval(3.1).is_none() && p.eval(f64::NAN).is_none());
        // exp(10 x) は割って採る
        let e = build(&|x| C::new((10.0 * x).exp(), 0.0), 0.0, 1.0, TOL, 10_000).unwrap();
        assert!(e.pieces.len() > 1 && e.exact_pieces() == 0);
        for k in 0..=1000 {
            let x = k as f64 / 1000.0;
            let v = e.eval(x).unwrap().re;
            assert!((v / (10.0 * x).exp() - 1.0).abs() < 1e-12, "{x}");
        }
    }

    #[test]
    fn budget_and_poles() {
        // 1/x の極を含む範囲: 極の近くは exact、評価の回数は budget まで
        let f = |x: f64| C::new(1.0 / x, 0.0);
        let p = build(&f, -1.0, 2.0, TOL, 100_000).unwrap();
        assert!(p.exact_pieces() >= 1 && p.exact_width() < 0.01, "{}", p.exact_width());
        assert!(p.piece_at(0.0).unwrap().exact);
        let (q, used) = build_counted(&f, -1.0, 2.0, TOL, 200);
        assert!(used <= 200);
        // 回数が足りなければ、作れないか、極の周りが広く exact
        if let Some(q) = q {
            assert!(q.exact_width() > p.exact_width());
        }
        // 回数が 1 区間分も無ければ作らない
        assert_eq!(build_counted(&f, 1.0, 2.0, TOL, NODES - 1).1, 0);
    }
}
