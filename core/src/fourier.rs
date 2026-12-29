//! フーリエ級数（文書 4 `docs/plan-visual-extras.md` の E0）。
//!
//! 周期 $P$ の実関数 $f$ を、$[-P/2, P/2)$ を $M$ 等分した升の中点で標本にし（升の境目の跳びを踏まない）、
//! 自前の基数 2 の FFT で係数 $a_k, b_k$ を求める。部分和
//! $S_N(x) = \frac{a_0}{2} + \sum_{k=1}^{N}(a_k\cos k\omega x + b_k\sin k\omega x)$（$\omega = 2\pi/P$）を、係数を数にした式に組み立てて、
//! ふつうの陽関数と同じ道で描く。
use crate::functions::Func;
use crate::parser::{BinOp, Expr};
use num_complex::Complex64 as C;
use std::f64::consts::PI;

/// 実関数の係数を求めるときの標本の数。8192 では矩形波の $b_{50}$ の中点の和の誤差が $1.6 \times 10^{-6}$ になり、
/// 完了の条件（$10^{-6}$）に届かないので 16384 にした（誤差は $M^{-2}$ で減る。$4 \times 10^{-7}$）
pub const SAMPLES: usize = 16384;

/// 部分和の項の数 $N$ の上限
pub const MAX_TERMS: usize = 500;

/// その場の FFT（長さは 2 の累乗）。`inverse` なら $e^{+2\pi i jk/n}$ で、$1/n$ を掛けて元に戻す。
pub fn fft(re: &mut [f64], im: &mut [f64], inverse: bool) {
    let n = re.len();
    assert_eq!(n, im.len());
    assert!(n.is_power_of_two(), "FFT の長さは 2 の累乗");
    if n <= 1 {
        return;
    }
    // ビットを逆にした並べ替え
    let mut j = 0usize;
    for i in 1..n {
        let mut bit = n >> 1;
        while j & bit != 0 {
            j ^= bit;
            bit >>= 1;
        }
        j |= bit;
        if i < j {
            re.swap(i, j);
            im.swap(i, j);
        }
    }
    let sign = if inverse { 1.0 } else { -1.0 };
    let mut len = 2;
    while len <= n {
        let half = len / 2;
        // 回転因子は 1 つずつ掛けて作らず、毎回 sin・cos で求める（長い列で丸めの誤差がたまらない）
        let step = sign * 2.0 * PI / len as f64;
        for k in 0..half {
            let (s, c) = (step * k as f64).sin_cos();
            let mut start = 0;
            while start < n {
                let (a, b) = (start + k, start + k + half);
                let tr = re[b] * c - im[b] * s;
                let ti = re[b] * s + im[b] * c;
                re[b] = re[a] - tr;
                im[b] = im[a] - ti;
                re[a] += tr;
                im[a] += ti;
                start += len;
            }
        }
        len *= 2;
    }
    if inverse {
        let inv = 1.0 / n as f64;
        re.iter_mut().for_each(|v| *v *= inv);
        im.iter_mut().for_each(|v| *v *= inv);
    }
}

/// 実関数のフーリエ係数。`a[k]`（$k = 0..=n$）・`b[k]`（`b[0]` は 0）
#[derive(Debug, Clone)]
pub struct Series {
    pub a: Vec<f64>,
    pub b: Vec<f64>,
    pub period: f64,
}

/// 標本にする点 $x_j = -P/2 + (j + \tfrac12)P/M$（$j = 0, \dots, M - 1$）
pub fn sample_points(period: f64, m: usize) -> Vec<f64> {
    let h = period / m as f64;
    (0..m).map(|j| -0.5 * period + (j as f64 + 0.5) * h).collect()
}

/// [`sample_points`] での値から、$k \le n$ の係数を求める。値に NaN・∞ があればエラー
pub fn real_series(values: &[f64], period: f64, n: usize) -> Result<Series, String> {
    let m = values.len();
    if !m.is_power_of_two() || n >= m / 2 {
        return Err("内部エラー: フーリエ級数の標本の数".into());
    }
    if values.iter().any(|v| !v.is_finite()) {
        return Err("fourier の関数に、値の無い点（周期の 1 つ分の中）があります".into());
    }
    let mut re = values.to_vec();
    let mut im = vec![0.0; m];
    fft(&mut re, &mut im, false);
    // c_k = (1/M) Σ f_j e^{−ikωx_j} = (1/M) e^{ikπ(1 − 1/M)} X_k
    let mut a = vec![0.0; n + 1];
    let mut b = vec![0.0; n + 1];
    for k in 0..=n {
        let phase = PI * k as f64 * (1.0 - 1.0 / m as f64);
        let c = C::new(re[k], im[k]) * C::from_polar(1.0, phase) / m as f64;
        a[k] = 2.0 * c.re;
        if k > 0 {
            b[k] = -2.0 * c.im;
        }
    }
    // 丸めの分だけの係数は 0 にする（偶関数の b_k、奇関数の a_k）
    let scale = a.iter().chain(&b).fold(0.0f64, |s, v| s.max(v.abs()));
    for v in a.iter_mut().chain(b.iter_mut()) {
        if v.abs() <= 1e-13 * scale {
            *v = 0.0;
        }
    }
    Ok(Series { a, b, period })
}

impl Series {
    fn omega(&self) -> f64 {
        2.0 * PI / self.period
    }

    /// 部分和の値（テスト・説明用）
    pub fn value(&self, x: f64) -> f64 {
        let w = self.omega();
        let mut s = 0.5 * self.a[0];
        for k in 1..self.a.len() {
            let (sn, cs) = (k as f64 * w * x).sin_cos();
            s += self.a[k] * cs + self.b[k] * sn;
        }
        s
    }
}

/// 部分和 $\frac{a_0}{2} + \sum (a_k \cos k\omega x + b_k \sin k\omega x)$ の式（0 の項は入れない）
pub fn partial_sum_expr(s: &Series, var: &str) -> Expr {
    let w = s.omega();
    let x = || Expr::Var(var.to_string());
    let wave = |f: Func, k: usize| {
        let arg = Expr::Bin(BinOp::Mul, Box::new(Expr::Num(k as f64 * w)), Box::new(x()));
        Expr::Call(f, vec![arg])
    };
    let mut terms = Vec::new();
    if s.a[0] != 0.0 {
        terms.push(Expr::Num(0.5 * s.a[0]));
    }
    for k in 1..s.a.len() {
        for (c, f) in [(s.a[k], Func::Cos), (s.b[k], Func::Sin)] {
            if c != 0.0 {
                terms.push(Expr::Bin(BinOp::Mul, Box::new(Expr::Num(c)), Box::new(wave(f, k))));
            }
        }
    }
    sum_tree(terms)
}

/// 平衡のとれた和の木（項が多くても再帰が深くならない）
fn sum_tree(mut terms: Vec<Expr>) -> Expr {
    if terms.is_empty() {
        return Expr::Num(0.0);
    }
    while terms.len() > 1 {
        let mut next = Vec::with_capacity(terms.len().div_ceil(2));
        let mut it = terms.into_iter();
        while let Some(a) = it.next() {
            next.push(match it.next() {
                Some(b) => Expr::Bin(BinOp::Add, Box::new(a), Box::new(b)),
                None => a,
            });
        }
        terms = next;
    }
    terms.pop().unwrap()
}

/// 数を 4 桁で（負は −）
fn short(v: f64) -> String {
    let t = if v == 0.0 {
        "0".to_string()
    } else if (1e-3..1e5).contains(&v.abs()) {
        let digits = (3 - v.abs().log10().floor() as i32).clamp(0, 6) as usize;
        let s = format!("{:.*}", digits, v);
        if s.contains('.') { s.trim_end_matches('0').trim_end_matches('.').to_string() } else { s }
    } else {
        format!("{v:.3e}")
    };
    t.replace('-', "−")
}

fn subscript(n: usize) -> String {
    n.to_string().chars().map(|c| "₀₁₂₃₄₅₆₇₈₉".chars().nth(c.to_digit(10).unwrap() as usize).unwrap()).collect()
}

/// 3 桁ごとのカンマ（16,384）
pub(crate) fn grouped(n: usize) -> String {
    let s = n.to_string();
    let mut out = String::new();
    for (i, c) in s.chars().enumerate() {
        if i > 0 && (s.len() - i) % 3 == 0 {
            out.push(',');
        }
        out.push(c);
    }
    out
}

/// 説明の文: 「フーリエ級数の部分和 S₁₀（係数は 16,384 点の FFT）: b₁ = 1.273, b₃ = 0.4244, …」（大きい係数の上位 6 個。k の順に並べる）
pub fn note(s: &Series, m: usize) -> String {
    let n = s.a.len() - 1;
    let mut list: Vec<(usize, bool, f64)> = Vec::new();
    for k in 0..=n {
        if s.a[k] != 0.0 {
            list.push((k, false, if k == 0 { 0.5 * s.a[0] } else { s.a[k] }));
        }
        if k > 0 && s.b[k] != 0.0 {
            list.push((k, true, s.b[k]));
        }
    }
    let mut top = list.clone();
    top.sort_by(|p, q| q.2.abs().total_cmp(&p.2.abs()));
    top.truncate(6);
    top.sort_by_key(|&(k, sin, _)| (k, sin));
    let mut parts: Vec<String> = top
        .iter()
        .map(|&(k, sin, v)| {
            let name = if k == 0 { "a₀/2".to_string() } else { format!("{}{}", if sin { 'b' } else { 'a' }, subscript(k)) };
            format!("{name} = {}", short(v))
        })
        .collect();
    if list.len() > top.len() {
        parts.push("…".into());
    }
    let period = if (s.period - 2.0 * PI).abs() < 1e-12 { String::new() } else { format!("・周期 {}", short(s.period)) };
    let body = if parts.is_empty() { "すべての係数が 0".to_string() } else { parts.join(", ") };
    format!("フーリエ級数の部分和 S{}（係数は {} 点の FFT{period}）: {body}", subscript(n), grouped(m))
}

// ---- 周転円（文書 4 の E1） ----

/// 周転円の係数を求めるときの標本の数
pub const EPICYCLE_SAMPLES: usize = 1024;

/// 円 1 つの円周の点の数
const CIRCLE_POINTS: usize = 64;

/// 周転円。`coeffs` は $(k, c_k)$ を並べた順（$c_0$ が先頭）。曲線は $\sum c_k e^{ikt}$
#[derive(Debug, Clone)]
pub struct Epicycles {
    pub coeffs: Vec<(i32, C)>,
}

/// 閉じた曲線の $t_j = 2\pi j/M$ での値から、周転円を作る。`n` は回る円の数（$c_0$ は数えない）。
/// `by_size` なら $\lvert c_k\rvert$ の大きい順、そうでなければ $k = 1, -1, 2, -2, \dots$ の順で `n` 個。
/// 大きさが最大の $10^{-12}$ 倍以下の係数は円にしない（$e^{it}$ の 50 個の円のうち 49 個は半径 0）
pub fn epicycles(samples: &[C], n: usize, by_size: bool) -> Epicycles {
    let m = samples.len();
    assert!(m.is_power_of_two());
    let mut re: Vec<f64> = samples.iter().map(|c| c.re).collect();
    let mut im: Vec<f64> = samples.iter().map(|c| c.im).collect();
    fft(&mut re, &mut im, false);
    let coef = |k: i32| {
        let j = k.rem_euclid(m as i32) as usize;
        C::new(re[j], im[j]) / m as f64
    };
    let half = (m / 2) as i32;
    // k = 1, −1, 2, −2, …（M/2 − 1 まで。−M/2 と M/2 は同じ升なので使わない）
    let ks: Vec<i32> = (1..half).flat_map(|k| [k, -k]).collect();
    let largest = ks.iter().map(|&k| coef(k).norm()).fold(coef(0).norm(), f64::max);
    let tiny = 1e-12 * largest;
    let mut chosen: Vec<(i32, C)> = if by_size {
        let mut all: Vec<(i32, C)> = ks.iter().map(|&k| (k, coef(k))).collect();
        // 大きさが同じなら k の順（並べ方を決まったものにする）
        all.sort_by(|a, b| b.1.norm().total_cmp(&a.1.norm()).then(a.0.abs().cmp(&b.0.abs())).then(b.0.cmp(&a.0)));
        all.truncate(n);
        all
    } else {
        ks.iter().take(n).map(|&k| (k, coef(k))).collect()
    };
    chosen.retain(|(_, c)| c.norm() > tiny);
    let mut coeffs = vec![(0, coef(0))];
    coeffs.extend(chosen);
    Epicycles { coeffs }
}

impl Epicycles {
    /// 回る円の数
    pub fn circles(&self) -> usize {
        self.coeffs.len() - 1
    }

    /// 時刻 $t$ の点（ペン先）
    pub fn at(&self, t: f64) -> C {
        self.coeffs.iter().map(|&(k, c)| c * C::from_polar(1.0, k as f64 * t)).sum()
    }

    /// 曲線を細かく描くときの、$[0, 2\pi]$ の点の数（いちばん速い円が 1 周する間に 16 点以上）
    pub fn resolution(&self) -> usize {
        let kmax = self.coeffs.iter().map(|&(k, _)| k.unsigned_abs() as usize).max().unwrap_or(0);
        (16 * kmax).clamp(512, 8192)
    }
}

/// $t \in [t_0, t_1]$ の曲線（`points` 等分。$x, y, 0$ の並び。NaN 無し）
pub fn trace(e: &Epicycles, t0: f64, t1: f64, points: usize) -> Vec<f32> {
    let points = points.max(1);
    let dt = (t1 - t0) / points as f64;
    // 項ごとに 1 歩の回転 e^{ik·dt} を掛けていく（点ごとに sin・cos を計算しない）。64 点ごとに正確な値に戻す
    let step: Vec<C> = e.coeffs.iter().map(|&(k, _)| C::from_polar(1.0, k as f64 * dt)).collect();
    let mut term: Vec<C> = Vec::new();
    let mut out = Vec::with_capacity(3 * (points + 1));
    for i in 0..=points {
        if i % 64 == 0 {
            let t = t0 + dt * i as f64;
            term = e.coeffs.iter().map(|&(k, c)| c * C::from_polar(1.0, k as f64 * t)).collect();
        }
        let z: C = term.iter().sum();
        out.extend(crate::origin::xy32(z.re, z.im));
        term.iter_mut().zip(&step).for_each(|(a, w)| *a *= w);
    }
    out
}

/// 時刻 $\tau$ の円と腕。円は 1 つ 64 点の閉じた線、腕は中心どうしをつなぐ折れ線（どちらも NaN で区切る）。2 つ目はペン先
pub fn arms(e: &Epicycles, tau: f64) -> (Vec<f32>, [f64; 2]) {
    let nan = [f32::NAN; 3];
    let mut out = Vec::new();
    let mut center = C::new(0.0, 0.0);
    let mut chain = vec![center];
    for (i, &(k, c)) in e.coeffs.iter().enumerate() {
        if i > 0 {
            let r = c.norm();
            for j in 0..=CIRCLE_POINTS {
                let p = center + C::from_polar(r, 2.0 * PI * j as f64 / CIRCLE_POINTS as f64);
                out.extend(crate::origin::xy32(p.re, p.im));
            }
            out.extend(nan);
        }
        center += c * C::from_polar(1.0, k as f64 * tau);
        chain.push(center);
    }
    // c₀ が 0 なら原点からの腕は長さ 0 なので入れない（ペン先と同じく点に見えるのを避ける）
    let start = if chain[1] == chain[0] { 1 } else { 0 };
    for p in &chain[start..] {
        out.extend(crate::origin::xy32(p.re, p.im));
    }
    out.extend(nan);
    (out, [center.re, center.im])
}

/// 閉じた折れ線を、長さで等分した `m` 点にする（最後の点から最初の点へ戻る辺も含む）
pub fn resample_polygon(pts: &[[f64; 2]], m: usize) -> Result<Vec<C>, String> {
    let n = pts.len();
    if n < 2 {
        return Err("周転円の点のリストは 2 点以上にしてください".into());
    }
    let edge = |i: usize| {
        let (a, b) = (pts[i], pts[(i + 1) % n]);
        ((b[0] - a[0]).powi(2) + (b[1] - a[1]).powi(2)).sqrt()
    };
    let total: f64 = (0..n).map(edge).sum();
    if !(total > 0.0 && total.is_finite()) {
        return Err("周転円の点のリストの長さが 0 です（違う点を並べてください）".into());
    }
    let mut out = Vec::with_capacity(m);
    let (mut i, mut walked) = (0usize, 0.0);
    for j in 0..m {
        let s = total * j as f64 / m as f64;
        while i < n - 1 && walked + edge(i) < s {
            walked += edge(i);
            i += 1;
        }
        let len = edge(i);
        let u = if len > 0.0 { ((s - walked) / len).clamp(0.0, 1.0) } else { 0.0 };
        let (a, b) = (pts[i], pts[(i + 1) % n]);
        out.push(C::new(a[0] + u * (b[0] - a[0]), a[1] + u * (b[1] - a[1])));
    }
    Ok(out)
}

/// 標本の時刻 $t_j$ での、作った曲線と元の点のずれの最大
pub fn max_error(e: &Epicycles, samples: &[C]) -> f64 {
    let m = samples.len();
    samples.iter().enumerate().map(|(j, &z)| (e.at(2.0 * PI * j as f64 / m as f64) - z).norm()).fold(0.0, f64::max)
}

/// 説明の文: 「周転円 50 個（係数は 1,024 点の FFT。元の曲線とのずれの最大 0.012）」
pub fn epicycles_note(e: &Epicycles, m: usize, error: f64) -> String {
    format!("周転円 {} 個（係数は {} 点の FFT。元の曲線とのずれの最大 {}）", e.circles(), grouped(m), short(error))
}
