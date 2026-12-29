//! 行列と流れの展開の計算の芯（使う側は `core/src/views/expansion.rs`）。
//!
//! - **行列係数のべき級数の対数** [`log_series`]: $X=I+\varepsilon X_1+\varepsilon^2X_2+\cdots$ の $\ln X$ を次数ごとに。$e^{tA}e^{tB}$ の指数の中身
//!   （[`product_series`] の対数）も、$U'=A(t)U$ の指数の中身（[`dyson`] の対数）も、同じ計算
//! - **対称行列** [`symmetric_eigen`]・[`characteristic`]・[`remainder`]（ケーリー・ハミルトンで次数を下げる）・[`through_points`]（固有値での値から係数を）
//! - **根のある木** [`trees`]: 木の対称の数 $\sigma$・密度 $\gamma$、ルンゲ・クッタの表の重み [`weight`]
//! - **両端のつながった箱の上の流れの分解** [`split_field`]、**三角形の網** [`Complex`]
//!
//! 数の型は [`Num`]（小数・分数・式のどれでも）。行列は行の順の並び

/// 足し算と掛け算のできる数
pub trait Num: Clone {
    fn zero() -> Self;
    fn one() -> Self;
    fn add(&self, o: &Self) -> Self;
    fn mul(&self, o: &Self) -> Self;
    /// 1/k 倍（k は 0 でない整数）
    fn over(&self, k: i64) -> Self;
}

impl Num for f64 {
    fn zero() -> f64 {
        0.0
    }
    fn one() -> f64 {
        1.0
    }
    fn add(&self, o: &f64) -> f64 {
        self + o
    }
    fn mul(&self, o: &f64) -> f64 {
        self * o
    }
    fn over(&self, k: i64) -> f64 {
        self / k as f64
    }
}

// ---------------------------------------------------------------------------
// 行列とべき級数
// ---------------------------------------------------------------------------

pub fn identity<T: Num>(n: usize) -> Vec<T> {
    (0..n * n).map(|k| if k / n == k % n { T::one() } else { T::zero() }).collect()
}

pub fn times<T: Num>(n: usize, a: &[T], b: &[T]) -> Vec<T> {
    (0..n * n).map(|k| (0..n).fold(T::zero(), |s, m| s.add(&a[k / n * n + m].mul(&b[m * n + k % n])))).collect()
}

fn plus<T: Num>(a: &[T], b: &[T]) -> Vec<T> {
    a.iter().zip(b).map(|(x, y)| x.add(y)).collect()
}

/// 成分の 2 乗の和の平方根
pub fn size(a: &[f64]) -> f64 {
    a.iter().fold(0.0f64, |s, x| s.hypot(*x))
}

/// $e^A$（縮めてからべき級数、2 乗をくり返す）
pub fn exponential(n: usize, a: &[f64]) -> Vec<f64> {
    let big = size(a);
    let halves = if big > 0.25 { (big / 0.25).log2().ceil() as i32 } else { 0 };
    let small: Vec<f64> = a.iter().map(|x| x / 2f64.powi(halves)).collect();
    let mut term = identity(n);
    let mut sum: Vec<f64> = identity(n);
    for k in 1..=16 {
        term = times(n, &term, &small).iter().map(|x| x / f64::from(k)).collect();
        sum = plus(&sum, &term);
    }
    (0..halves).fold(sum, |s, _| times(n, &s, &s))
}

/// $e^{tA}e^{tB}$ の $t^k$ の係数 $\sum_{i+j=k}\frac{A^iB^j}{i!\,j!}$（k = 0, …, top）
pub fn product_series<T: Num>(n: usize, a: &[T], b: &[T], top: usize) -> Vec<Vec<T>> {
    let powers = |m: &[T]| {
        let mut out = vec![identity::<T>(n)];
        for k in 1..=top {
            let next = times(n, &out[k - 1], m).iter().map(|x| x.over(k as i64)).collect();
            out.push(next);
        }
        out
    };
    let (p, q) = (powers(a), powers(b));
    (0..=top).map(|k| (0..=k).fold(vec![T::zero(); n * n], |s, i| plus(&s, &times(n, &p[i], &q[k - i])))).collect()
}

/// 次数ごとの係数 `x`（`x[0]` は単位行列）の対数の、次数ごとの係数（0 次は 0）: $\ln(I+N)=N-\frac{N^2}2+\cdots$ を次数 `x.len()-1` まで
pub fn log_series<T: Num>(n: usize, x: &[Vec<T>]) -> Vec<Vec<T>> {
    let top = x.len().saturating_sub(1);
    let zero = vec![T::zero(); n * n];
    let mut out = vec![zero.clone(); top + 1];
    // N^j の次数ごとの係数（j 次より低い所は 0）
    let mut power: Vec<Vec<T>> = x.to_vec();
    if let Some(p) = power.first_mut() {
        *p = zero.clone();
    }
    for j in 1..=top {
        for k in j..=top {
            let part: Vec<T> = power[k].iter().map(|v| v.over(if j % 2 == 1 { j as i64 } else { -(j as i64) })).collect();
            out[k] = plus(&out[k], &part);
        }
        if j < top {
            power = (0..=top).map(|k| (1..=k).filter(|i| k - i >= j).fold(zero.clone(), |s, i| plus(&s, &times(n, &x[i], &power[k - i])))).collect();
        }
    }
    out
}

/// $U'=A(t)U$、$U=I$ の解を、A を ε 倍したときの ε のべきで展開した係数 $D_k=\int A\,D_{k-1}$（`times_at` の時刻ごとに、k = 0, …, top）。
/// 4 点のガウスの積分で 1 歩ずつ進める（`times_at` の間は滑らかなこと）。`a` は時刻の行列（成分が有限でなければ `None`）
pub fn dyson(n: usize, a: &dyn Fn(f64) -> Option<Vec<f64>>, times_at: &[f64], top: usize) -> Option<Vec<Vec<Vec<f64>>>> {
    let (nodes, weights, inner) = gauss4();
    let mut now: Vec<Vec<f64>> = (0..=top).map(|k| if k == 0 { identity(n) } else { vec![0.0; n * n] }).collect();
    let mut out = vec![now.clone()];
    for w in times_at.windows(2) {
        let h = w[1] - w[0];
        let at: Vec<Vec<f64>> = nodes.iter().map(|c| a(w[0] + c * h).filter(|m| m.iter().all(|x| x.is_finite()))).collect::<Option<_>>()?;
        // 4 点での D_{k-1} から、A D_{k-1} の 4 点の値、そこから D_k の 4 点と終わりの値
        let mut before: Vec<Vec<f64>> = vec![now[0].clone(); 4];
        for k in 1..=top {
            let slope: Vec<Vec<f64>> = (0..4).map(|i| times(n, &at[i], &before[i])).collect();
            let from = now[k].clone();
            let along = |c: &[f64; 4]| -> Vec<f64> { (0..n * n).map(|e| from[e] + h * (0..4).map(|j| c[j] * slope[j][e]).sum::<f64>()).collect() };
            before = (0..4).map(|i| along(&inner[i])).collect();
            now[k] = along(&weights);
        }
        out.push(now.clone());
    }
    Some(out)
}

/// 区間 [0, 1] の 4 点のガウスの点・重み・点までの積分の係数
fn gauss4() -> ([f64; 4], [f64; 4], [[f64; 4]; 4]) {
    let (r, s) = ((3.0f64 / 7.0 - 2.0 / 7.0 * 1.2f64.sqrt()).sqrt(), (3.0f64 / 7.0 + 2.0 / 7.0 * 1.2f64.sqrt()).sqrt());
    let c = [0.5 - s / 2.0, 0.5 - r / 2.0, 0.5 + r / 2.0, 0.5 + s / 2.0];
    let integral = |j: usize, u: f64| {
        let (mut p, mut down) = (vec![1.0], 1.0);
        for (k, x) in c.iter().enumerate().filter(|(k, _)| *k != j) {
            let mut q = vec![0.0; p.len() + 1];
            for (i, v) in p.iter().enumerate() {
                q[i + 1] += v;
                q[i] -= v * x;
            }
            p = q;
            down *= c[j] - c[k];
        }
        p.iter().enumerate().map(|(i, v)| v * u.powi(i as i32 + 1) / (i + 1) as f64).sum::<f64>() / down
    };
    (c, std::array::from_fn(|j| integral(j, 1.0)), std::array::from_fn(|i| std::array::from_fn(|j| integral(j, c[i]))))
}

// ---------------------------------------------------------------------------
// 対称行列の関数
// ---------------------------------------------------------------------------

/// 実対称行列の固有値（大きい順）と、長さ 1 の直交する固有ベクトル（ヤコビ法）
pub fn symmetric_eigen(n: usize, a: &[f64]) -> (Vec<f64>, Vec<Vec<f64>>) {
    let mut m = a.to_vec();
    let mut v: Vec<f64> = identity(n);
    for _ in 0..80 {
        let off: f64 = (0..n * n).filter(|k| k / n != k % n).map(|k| m[k] * m[k]).sum();
        if off <= 1e-32 * size(a).powi(2) {
            break;
        }
        for p in 0..n {
            for q in p + 1..n {
                if m[p * n + q] == 0.0 {
                    continue;
                }
                let zeta = (m[q * n + q] - m[p * n + p]) / (2.0 * m[p * n + q]);
                let t = if zeta >= 0.0 { 1.0 } else { -1.0 } / (zeta.abs() + zeta.hypot(1.0));
                let c = 1.0 / t.hypot(1.0);
                let s = c * t;
                for k in 0..n {
                    let (x, y) = (m[k * n + p], m[k * n + q]);
                    (m[k * n + p], m[k * n + q]) = (c * x - s * y, s * x + c * y);
                }
                for k in 0..n {
                    let (x, y) = (m[p * n + k], m[q * n + k]);
                    (m[p * n + k], m[q * n + k]) = (c * x - s * y, s * x + c * y);
                }
                for k in 0..n {
                    let (x, y) = (v[k * n + p], v[k * n + q]);
                    (v[k * n + p], v[k * n + q]) = (c * x - s * y, s * x + c * y);
                }
            }
        }
    }
    let mut order: Vec<usize> = (0..n).collect();
    order.sort_by(|&i, &j| m[j * n + j].total_cmp(&m[i * n + i]));
    let vectors = order
        .iter()
        .map(|&j| {
            let mut e: Vec<f64> = (0..n).map(|i| v[i * n + j]).collect();
            // 向きは、初めの 0 でない成分が正の側
            if e.iter().find(|x| x.abs() > 1e-9).is_some_and(|x| *x < 0.0) {
                e.iter_mut().for_each(|x| *x = -*x);
            }
            e
        })
        .collect();
    (order.iter().map(|&j| m[j * n + j]).collect(), vectors)
}

/// 固有多項式 $\det(xI-A)$ の係数（低い次数から。最後は 1）。割り算は整数だけ
pub fn characteristic<T: Num>(n: usize, a: &[T]) -> Vec<T> {
    let mut c = vec![T::zero(); n + 1];
    c[n] = T::one();
    let mut m = vec![T::zero(); n * n];
    for k in 1..=n {
        let mut next = times(n, a, &m);
        for i in 0..n {
            next[i * n + i] = next[i * n + i].add(&c[n - k + 1]);
        }
        m = next;
        let am = times(n, a, &m);
        let trace = (0..n).fold(T::zero(), |s, i| s.add(&am[i * n + i]));
        c[n - k] = trace.over(-(k as i64));
    }
    c
}

/// 多項式 `p` を、最高次の係数が 1 の `m` で割った余り（低い次数から、`m` の次数の個数だけ）
pub fn remainder<T: Num>(p: &[T], m: &[T]) -> Vec<T> {
    let n = m.len() - 1;
    let mut r = p.to_vec();
    r.resize(r.len().max(n), T::zero());
    while r.len() > n {
        let lead = r.pop().unwrap_or_else(T::zero).over(-1);
        let at = r.len() - n;
        for (k, c) in m[..n].iter().enumerate() {
            r[at + k] = r[at + k].add(&lead.mul(c));
        }
    }
    r
}

/// 違う点 `xs` で値 `ys` を取る、次数が最も低い多項式の係数（低い次数から、`xs` の個数だけ）
pub fn through_points(xs: &[f64], ys: &[f64]) -> Vec<f64> {
    confluent(xs, &|j, x| if j == 0 { xs.iter().position(|v| *v == x).map(|k| ys[k]) } else { None }).unwrap_or_else(|| vec![f64::NAN; xs.len()])
}

/// [`through_points`] と同じで、同じ点が続けて並べば、その数だけ微分も合わせる。`f(j, x)` は j 階の微分の値（無ければ全体が `None`）
pub fn confluent(xs: &[f64], f: &dyn Fn(usize, f64) -> Option<f64>) -> Option<Vec<f64>> {
    let n = xs.len();
    let mut d: Vec<f64> = xs.iter().map(|x| f(0, *x)).collect::<Option<_>>()?;
    let mut factorial = 1.0;
    for k in 1..n {
        factorial *= k as f64;
        for i in (k..n).rev() {
            d[i] = if xs[i] == xs[i - k] { f(k, xs[i])? / factorial } else { (d[i] - d[i - 1]) / (xs[i] - xs[i - k]) };
        }
    }
    let mut out = vec![0.0; n];
    for k in (0..n).rev() {
        // out = out·(x − x_k) + d_k
        for i in (0..n).rev() {
            out[i] = (if i > 0 { out[i - 1] } else { 0.0 }) - xs[k] * out[i];
        }
        out[0] += d[k];
    }
    Some(out)
}

// ---------------------------------------------------------------------------
// 根のある木
// ---------------------------------------------------------------------------

/// 根のある木 1 本
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Tree {
    /// 点の数（次数）
    pub order: usize,
    /// 根の子の木（[`trees`] の並びの番号。小さい順。同じ木は続けて並ぶ）
    pub children: Vec<usize>,
    /// 同じ形の枝を入れ替える仕方の数 σ
    pub symmetry: u64,
    /// 密度 γ（点ごとの、その上の部分の点の数の積）
    pub density: u64,
}

/// 点が `top` 個までの根のある木の全部（点の数の順）
pub fn trees(top: usize) -> Vec<Tree> {
    let mut all: Vec<Tree> = Vec::new();
    for order in 1..=top {
        let mut found = Vec::new();
        // 子の点の数の和が order − 1 の、番号の広義の増加列
        fn grow(all: &[Tree], left: usize, from: usize, now: &mut Vec<usize>, found: &mut Vec<Vec<usize>>) {
            if left == 0 {
                found.push(now.clone());
                return;
            }
            for (k, t) in all.iter().enumerate().skip(from) {
                if t.order > left {
                    break;
                }
                now.push(k);
                grow(all, left - t.order, k, now, found);
                now.pop();
            }
        }
        grow(&all, order - 1, 0, &mut Vec::new(), &mut found);
        // 枝の多い木から（f''(f,f) を f'f'f の前に）
        found.sort_by(|a, b| b.len().cmp(&a.len()).then(a.cmp(b)));
        for children in found {
            let mut symmetry = 1;
            let mut run = 0;
            for (i, c) in children.iter().enumerate() {
                run = if i > 0 && children[i - 1] == *c { run + 1 } else { 1 };
                symmetry *= all[*c].symmetry * run;
            }
            let density = order as u64 * children.iter().map(|c| all[*c].density).product::<u64>();
            all.push(Tree { order, children, symmetry, density });
        }
    }
    all
}

/// 木の文 $f''(f,f'f)$
pub fn tree_text(all: &[Tree], k: usize) -> String {
    let t = &all[k];
    let primes = match t.children.len() {
        m @ 0..=3 => "'".repeat(m),
        m => format!("⁽{}⁾", m.to_string().chars().map(|c| ['⁰', '¹', '²', '³', '⁴', '⁵', '⁶', '⁷', '⁸', '⁹'][c as usize - 48]).collect::<String>()),
    };
    match t.children.as_slice() {
        [] => "f".into(),
        [c] => format!("f{primes}{}", tree_text(all, *c)),
        many => format!("f{primes}({})", many.iter().map(|c| tree_text(all, *c)).collect::<Vec<_>>().join(", ")),
    }
}

/// 木ごとの $f^{(m)}(F_1,\dots,F_m)$ の値（成分は d 個）。`partial(i, js)` は $\frac{\partial^mf_i}{\partial y_{j_1}\cdots\partial y_{j_m}}$（js は小さい順）
pub fn elementary<T: Num>(all: &[Tree], d: usize, partial: &mut dyn FnMut(usize, &[usize]) -> Option<T>) -> Option<Vec<Vec<T>>> {
    let mut out: Vec<Vec<T>> = Vec::new();
    for t in all {
        let m = t.children.len();
        let mut value = vec![T::zero(); d];
        let mut js = vec![0usize; m];
        loop {
            let mut sorted = js.clone();
            sorted.sort_unstable();
            let factor = js.iter().zip(&t.children).fold(T::one(), |s, (j, c)| s.mul(&out[*c][*j]));
            for (i, v) in value.iter_mut().enumerate() {
                *v = v.add(&partial(i, &sorted)?.mul(&factor));
            }
            // 次の番号の組
            let Some(k) = (0..m).rev().find(|k| js[*k] + 1 < d) else { break };
            js[k] += 1;
            js[k + 1..].iter_mut().for_each(|j| *j = 0);
        }
        out.push(value);
    }
    Some(out)
}

/// ルンゲ・クッタの表（s 段。a は行の順）の、木の重み $\sum_ib_i\prod\cdots$。次数の条件は、この値が $1/\gamma$ であること
pub fn weight<T: Num>(all: &[Tree], a: &[T], b: &[T]) -> Vec<T> {
    let s = b.len();
    let mut stages: Vec<Vec<T>> = Vec::new();
    let mut out = Vec::new();
    for t in all {
        let g: Vec<T> = (0..s)
            .map(|i| t.children.iter().fold(T::one(), |p, c| p.mul(&(0..s).fold(T::zero(), |q, j| q.add(&a[i * s + j].mul(&stages[*c][j]))))))
            .collect();
        out.push((0..s).fold(T::zero(), |q, i| q.add(&b[i].mul(&g[i]))));
        stages.push(g);
    }
    out
}

// ---------------------------------------------------------------------------
// 両端のつながった箱の上の場
// ---------------------------------------------------------------------------

/// 波 1 つ: 番号 k（軸ごと）と、場の成分ごとの係数（実部, 虚部）。$e^{i(k_1\omega_1x_1+\cdots)}$ の係数
#[derive(Debug, Clone, PartialEq)]
pub struct Wave {
    pub k: Vec<i64>,
    pub c: Vec<(f64, f64)>,
}

/// 流れの 3 つの分け方（どれも波の和）
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Parts {
    /// 渦の無い部分 ∇p
    pub gradient: Vec<Wave>,
    /// 湧き出しの無い部分
    pub turning: Vec<Wave>,
    /// 一定の流れ
    pub constant: Vec<f64>,
    /// 標本の粗さの目安: 番号が上の方の波の大きさの、全体に対する割合
    pub tail: f64,
}

/// 標本の並び（軸ごとに m 点、`x_1` がいちばん速く回る。成分ごと）を波に分ける
fn waves(d: usize, m: usize, samples: &[Vec<f64>]) -> Vec<Wave> {
    let total = m.pow(d as u32);
    let turn: Vec<(f64, f64)> = (0..m).map(|j| (std::f64::consts::TAU * j as f64 / m as f64).sin_cos()).map(|(s, c)| (c, -s)).collect();
    let spectra: Vec<Vec<(f64, f64)>> = samples
        .iter()
        .map(|f| {
            let mut now: Vec<(f64, f64)> = f.iter().map(|x| (*x, 0.0)).collect();
            for axis in 0..d {
                let step = m.pow(axis as u32);
                let mut next = vec![(0.0, 0.0); total];
                for (at, out) in next.iter_mut().enumerate() {
                    let k = at / step % m;
                    let base = at - k * step;
                    for j in 0..m {
                        let (x, w) = (now[base + j * step], turn[j * k % m]);
                        out.0 += x.0 * w.0 - x.1 * w.1;
                        out.1 += x.0 * w.1 + x.1 * w.0;
                    }
                }
                now = next.into_iter().map(|z| (z.0 / m as f64, z.1 / m as f64)).collect();
            }
            now
        })
        .collect();
    let signed = |k: usize| if 2 * k > m { k as i64 - m as i64 } else { k as i64 };
    (0..total).map(|at| Wave { k: (0..d).map(|a| signed(at / m.pow(a as u32) % m)).collect(), c: spectra.iter().map(|s| s[at]).collect() }).collect()
}

/// 周期 `periods` の箱の上の場の標本（[`waves`] の並び）を、3 つに分ける
pub fn split_field(periods: &[f64], m: usize, samples: &[Vec<f64>]) -> Parts {
    let d = periods.len();
    let all = waves(d, m, samples);
    let big = |w: &Wave| w.c.iter().fold(0.0f64, |s, z| s.max(z.0.hypot(z.1)));
    let top = all.iter().map(big).fold(0.0, f64::max);
    let mut out = Parts { constant: vec![0.0; d], ..Default::default() };
    for w in all {
        let high = w.k.iter().any(|k| 3 * k.unsigned_abs() as usize > m);
        if high && top > 0.0 {
            out.tail = out.tail.max(big(&w) / top);
        }
        if w.k.iter().all(|k| *k == 0) {
            out.constant = w.c.iter().map(|z| z.0).collect();
            continue;
        }
        // 丸めの誤差だけの波は捨てる
        if big(&w) <= 1e-14 * top {
            continue;
        }
        let xi: Vec<f64> = w.k.iter().zip(periods).map(|(k, p)| *k as f64 * std::f64::consts::TAU / p).collect();
        let long: f64 = xi.iter().map(|x| x * x).sum();
        let dot = xi.iter().zip(&w.c).fold((0.0, 0.0), |s, (x, z)| (s.0 + x * z.0, s.1 + x * z.1));
        let along: Vec<(f64, f64)> = xi.iter().map(|x| (x * dot.0 / long, x * dot.1 / long)).collect();
        let across: Vec<(f64, f64)> = w.c.iter().zip(&along).map(|(z, g)| (z.0 - g.0, z.1 - g.1)).collect();
        for (list, c) in [(&mut out.gradient, along), (&mut out.turning, across)] {
            if c.iter().any(|z| z.0.hypot(z.1) > 1e-14 * top) {
                list.push(Wave { k: w.k.clone(), c });
            }
        }
    }
    out
}

/// 波の和の、点 `x` での値
pub fn value(waves: &[Wave], periods: &[f64], x: &[f64]) -> Vec<f64> {
    let mut out = vec![0.0; periods.len()];
    for w in waves {
        let phase: f64 = w.k.iter().zip(periods).zip(x).map(|((k, p), x)| *k as f64 * std::f64::consts::TAU / p * x).sum();
        let (s, c) = phase.sin_cos();
        out.iter_mut().zip(&w.c).for_each(|(o, z)| *o += z.0 * c - z.1 * s);
    }
    out
}

/// 長さの 2 乗の平均（箱の体積を掛けると積分）
pub fn mean_square(waves: &[Wave]) -> f64 {
    waves.iter().flat_map(|w| &w.c).map(|z| z.0 * z.0 + z.1 * z.1).sum()
}

// ---------------------------------------------------------------------------
// 三角形の網
// ---------------------------------------------------------------------------

/// 向きの付いた辺と三角形
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Complex {
    pub vertices: usize,
    /// 始点と終点（始点の番号の方が小さい）
    pub edges: Vec<[usize; 2]>,
    /// 三角形ごとの、辺の番号と符号（回る向きに沿えば +1）
    pub faces: Vec<[(usize, i64); 3]>,
}

impl Complex {
    /// 頂点の番号（0 から）の三つ組から。同じ頂点を 2 度使う三角形・同じ三角形が 2 つあれば `None`
    pub fn new(vertices: usize, triangles: &[[usize; 3]]) -> Option<Complex> {
        let mut seen: Vec<[usize; 3]> = triangles
            .iter()
            .map(|t| {
                let mut t = *t;
                t.sort_unstable();
                t
            })
            .collect();
        seen.sort_unstable();
        if seen.windows(2).any(|w| w[0] == w[1]) || seen.iter().any(|t| t[0] == t[1] || t[1] == t[2] || t[2] >= vertices) {
            return None;
        }
        let mut edges: Vec<[usize; 2]> = seen.iter().flat_map(|t| [[t[0], t[1]], [t[0], t[2]], [t[1], t[2]]]).collect();
        edges.sort_unstable();
        edges.dedup();
        let faces = triangles
            .iter()
            .map(|t| {
                let side = |a: usize, b: usize| {
                    let e = edges.binary_search(&[a.min(b), a.max(b)]).unwrap_or(0);
                    (e, if a < b { 1 } else { -1 })
                };
                [side(t[0], t[1]), side(t[1], t[2]), side(t[2], t[0])]
            })
            .collect();
        Some(Complex { vertices, edges, faces })
    }

    /// 辺 → 頂点の接続行列 $D_1$（行は頂点、列は辺。始点が −1、終点が +1）
    pub fn first(&self) -> Vec<Vec<i64>> {
        (0..self.vertices).map(|v| self.edges.iter().map(|e| i64::from(e[1] == v) - i64::from(e[0] == v)).collect()).collect()
    }

    /// 三角形 → 辺の接続行列 $D_2$（行は辺、列は三角形）
    pub fn second(&self) -> Vec<Vec<i64>> {
        (0..self.edges.len()).map(|e| self.faces.iter().map(|f| f.iter().filter(|s| s.0 == e).map(|s| s.1).sum()).collect()).collect()
    }

    /// 頂点の関数の差でも、三角形のまわりを回る流れでもない、残りの次元 $E-\operatorname{rank}D_1-\operatorname{rank}D_2$
    pub fn left_over(&self) -> Option<usize> {
        Some(self.edges.len() - rank(self.first())? - rank(self.second())?)
    }

    /// 辺の上の流れ `w` を、頂点の関数の差・三角形のまわりを回る流れ・残りに分ける（辺の数の内積で互いに直交する）
    pub fn split(&self, w: &[f64]) -> [Vec<f64>; 3] {
        let e = self.edges.len();
        let across = |rows: Vec<Vec<i64>>| -> Vec<Vec<f64>> { rows.into_iter().map(|r| r.into_iter().map(|x| x as f64).collect()).collect() };
        let second = self.second();
        let turned: Vec<Vec<i64>> = (0..self.faces.len()).map(|f| (0..e).map(|k| second[k][f]).collect()).collect();
        let one = projected(&across(self.first()), w);
        let two = projected(&across(turned), w);
        let rest = (0..e).map(|k| w[k] - one[k] - two[k]).collect();
        [one, two, rest]
    }
}

/// `rows` の張る空間への射影（2 回ずつ引く直交化）
fn projected(rows: &[Vec<f64>], w: &[f64]) -> Vec<f64> {
    let dot = |a: &[f64], b: &[f64]| a.iter().zip(b).map(|(x, y)| x * y).sum::<f64>();
    let mut basis: Vec<Vec<f64>> = Vec::new();
    for r in rows {
        let start = dot(r, r).sqrt();
        let mut v = r.clone();
        for _ in 0..2 {
            for b in &basis {
                let c = dot(&v, b);
                v.iter_mut().zip(b).for_each(|(x, y)| *x -= c * y);
            }
        }
        let long = dot(&v, &v).sqrt();
        if long > 1e-9 * start.max(1e-300) {
            v.iter_mut().for_each(|x| *x /= long);
            basis.push(v);
        }
    }
    let mut out = vec![0.0; w.len()];
    for b in &basis {
        let c = dot(w, b);
        out.iter_mut().zip(b).for_each(|(o, y)| *o += c * y);
    }
    out
}

/// 整数の行列の階数（割り算をしない掃き出し。桁があふれたら `None`）
pub fn rank(rows: Vec<Vec<i64>>) -> Option<usize> {
    fn gcd(a: i128, b: i128) -> i128 {
        if b == 0 { a.abs() } else { gcd(b, a % b) }
    }
    let mut m: Vec<Vec<i128>> = rows.into_iter().map(|r| r.into_iter().map(i128::from).collect()).collect();
    let cols = m.first().map_or(0, Vec::len);
    let mut done = 0;
    for c in 0..cols {
        let Some(p) = (done..m.len()).filter(|i| m[*i][c] != 0).min_by_key(|i| m[*i][c].abs()) else { continue };
        m.swap(done, p);
        let pivot = m[done].clone();
        for r in m.iter_mut().skip(done + 1).filter(|r| r[c] != 0) {
            let f = r[c];
            for (x, y) in r.iter_mut().zip(&pivot) {
                *x = x.checked_mul(pivot[c])?.checked_sub(y.checked_mul(f)?)?;
            }
            let g = r.iter().fold(0, |g, x| gcd(g, *x));
            if g > 1 {
                r.iter_mut().for_each(|x| *x /= g);
            }
        }
        done += 1;
    }
    Some(done)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn close(a: &[f64], b: &[f64], tol: f64) {
        assert!(a.len() == b.len() && a.iter().zip(b).all(|(x, y)| (x - y).abs() <= tol), "{a:?}\n{b:?}");
    }

    fn commutator(n: usize, a: &[f64], b: &[f64]) -> Vec<f64> {
        times(n, a, b).iter().zip(times(n, b, a)).map(|(x, y)| x - y).collect()
    }

    /// 上三角の 3 次で [A,B] が両方と交換すれば、2 次で終わる
    #[test]
    fn the_product_of_exponentials_stops_after_the_commutator() {
        let a = [0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0];
        let b = [0.0, 0.0, 0.0, 0.0, 0.0, 2.0, 0.0, 0.0, 0.0];
        let z = log_series(3, &product_series(3, &a, &b, 7));
        close(&z[1], &[0.0, 1.0, 0.0, 0.0, 0.0, 2.0, 0.0, 0.0, 0.0], 1e-15);
        close(&z[2], &commutator(3, &a, &b).iter().map(|x| x / 2.0).collect::<Vec<_>>(), 1e-15);
        assert!(z[3..].iter().all(|m| size(m) < 1e-15), "{z:?}");
    }

    /// 一般の例: 3 次は ([A,[A,B]] + [B,[B,A]])/12、4 次は −[B,[A,[A,B]]]/24
    #[test]
    fn the_third_and_fourth_terms_are_the_known_brackets() {
        let (a, b) = ([0.3, 1.0, -0.4, 0.7], [0.2, -0.5, 1.1, 0.1]);
        let z = log_series(2, &product_series(2, &a, &b, 4));
        let ab = commutator(2, &a, &b);
        let third: Vec<f64> = commutator(2, &a, &ab).iter().zip(commutator(2, &b, &ab)).map(|(x, y)| (x - y) / 12.0).collect();
        close(&z[3], &third, 1e-14);
        let fourth: Vec<f64> = commutator(2, &b, &commutator(2, &a, &ab)).iter().map(|x| -x / 24.0).collect();
        close(&z[4], &fourth, 1e-14);
    }

    /// 次数 k までで止めた差は t^{k+1} で縮む
    #[test]
    fn the_rest_shrinks_with_the_next_power() {
        let (a, b) = ([0.0, 1.0, 0.0, 0.0], [0.0, 0.0, 1.0, 0.0]);
        let z = log_series(2, &product_series(2, &a, &b, 6));
        let rest = |k: usize, t: f64| {
            let at = |m: &[f64], p: i32| m.iter().map(|x| x * t.powi(p)).collect::<Vec<_>>();
            let whole = times(2, &exponential(2, &at(&a, 1)), &exponential(2, &at(&b, 1)));
            let sum = (1..=k).fold(vec![0.0; 4], |s, p| plus(&s, &at(&z[p], p as i32)));
            size(&whole.iter().zip(exponential(2, &sum)).map(|(x, y)| x - y).collect::<Vec<_>>())
        };
        for k in 1..=4 {
            let slope = (rest(k, 0.02) / rest(k, 0.01)).log2();
            assert!((slope - (k + 1) as f64).abs() < 0.05, "k = {k}: {slope}");
        }
    }

    /// A(t) = [[0,1],[t,0]]: Ω₁(1) = [[0,1],[1/2,0]]、[A(s),A(r)] = (r − s) diag(1,−1) なので Ω₂(1) = −diag(1,−1)/12
    #[test]
    fn the_ordered_exponent_starts_with_the_integral_and_the_brackets() {
        let grid: Vec<f64> = (0..=16).map(|k| k as f64 / 16.0).collect();
        let d = dyson(2, &|t| Some(vec![0.0, 1.0, t, 0.0]), &grid, 6).unwrap();
        let z = log_series(2, d.last().unwrap());
        close(&z[1], &[0.0, 1.0, 0.5, 0.0], 1e-14);
        close(&z[2], &[-1.0 / 12.0, 0.0, 0.0, 1.0 / 12.0], 1e-14);
        // ∫∫_{r<s} A(s)A(r): (1,1) は ∫ s... = r の積分 1/6、(2,2) は ∫ s·s ds = 1/3
        close(&d.last().unwrap()[2], &[1.0 / 6.0, 0.0, 0.0, 1.0 / 3.0], 1e-14);
    }

    #[test]
    fn a_power_is_reduced_to_three_terms() {
        // S = diag(1,1,4): S³ = 6S² − 9S + 4I、S⁴ = 27S² − 50S + 24I
        let s = [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 4.0];
        let chi = characteristic(3, &s);
        close(&chi, &[-4.0, 9.0, -6.0, 1.0], 1e-14);
        close(&remainder(&[0.0, 0.0, 0.0, 1.0], &chi), &[4.0, -9.0, 6.0], 1e-14);
        close(&remainder(&[0.0, 0.0, 0.0, 0.0, 1.0], &chi), &[24.0, -50.0, 27.0], 1e-14);
        // 違う固有値だけを通る 1 次式でも、同じ S³: 21S − 20I
        close(&through_points(&[1.0, 4.0], &[1.0, 64.0]), &[-20.0, 21.0], 1e-13);
        // 重なる固有値で微分も合わせると、余りと同じ係数
        close(&confluent(&[4.0, 1.0, 1.0], &|j, x: f64| Some(if j == 0 { x.powi(3) } else { 3.0 * x * x })).unwrap(), &[4.0, -9.0, 6.0], 1e-12);
        let (l, v) = symmetric_eigen(3, &[2.0, 1.0, 0.0, 1.0, 2.0, 0.0, 0.0, 0.0, 5.0]);
        close(&l, &[5.0, 3.0, 1.0], 1e-14);
        close(&v[1], &[0.5f64.sqrt(), 0.5f64.sqrt(), 0.0], 1e-14);
    }

    #[test]
    fn rooted_trees_and_their_numbers() {
        let all = trees(6);
        let count = |k: usize| all.iter().filter(|t| t.order == k).count();
        assert_eq!((1..=6).map(count).collect::<Vec<_>>(), [1, 1, 2, 4, 9, 20]);
        let four: Vec<(String, u64, u64)> = (0..all.len()).filter(|k| all[*k].order == 4).map(|k| (tree_text(&all, k), all[k].symmetry, all[k].density)).collect();
        let want = [("f'''(f, f, f)", 6, 4), ("f''(f, f'f)", 1, 8), ("f'f''(f, f)", 2, 12), ("f'f'f'f", 1, 24)];
        assert_eq!(four, want.map(|(t, s, g)| (t.to_string(), s, g)));
        // 番号の付け方の数 n!/(σγ) の和は (n−1)!
        for n in 1..=6u64 {
            let f: u64 = (1..=n).product();
            assert_eq!(all.iter().filter(|t| t.order as u64 == n).map(|t| f / (t.symmetry * t.density)).sum::<u64>(), f / n);
        }
    }

    /// y' = y²、y(0) = 1: y = 1/(1−t) の係数は全部 1
    #[test]
    fn the_trees_add_up_to_the_taylor_coefficients() {
        let all = trees(5);
        let f = elementary::<f64>(&all, 1, &mut |_, js| Some([1.0, 2.0, 2.0].get(js.len()).copied().unwrap_or(0.0))).unwrap();
        for n in 1..=5 {
            let c: f64 = all.iter().zip(&f).filter(|(t, _)| t.order == n).map(|(t, v)| v[0] / (t.symmetry * t.density) as f64).sum();
            assert!((c - 1.0).abs() < 1e-14, "{n}: {c}");
        }
    }

    #[test]
    fn the_order_of_a_table() {
        let all = trees(5);
        let fits = |a: &[f64], b: &[f64], n: usize| all.iter().zip(weight(&all, a, b)).filter(|(t, _)| t.order == n).all(|(t, w)| (w - 1.0 / t.density as f64).abs() < 1e-12);
        let classic = [0.0, 0.0, 0.0, 0.0, 0.5, 0.0, 0.0, 0.0, 0.0, 0.5, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0];
        let b = [1.0 / 6.0, 1.0 / 3.0, 1.0 / 3.0, 1.0 / 6.0];
        assert_eq!((1..=5).map(|n| fits(&classic, &b, n)).collect::<Vec<_>>(), [true, true, true, true, false]);
        assert_eq!((1..=3).map(|n| fits(&[0.0, 0.0, 0.5, 0.0], &[0.0, 1.0], n)).collect::<Vec<_>>(), [true, true, false]);
    }

    /// F = (2 + cos x + sin y, cos x − 1): ∇(sin x)・(sin y, cos x)・(2, −1)
    #[test]
    fn a_flow_on_the_square_splits_in_three() {
        let m = 12;
        let tau = std::f64::consts::TAU;
        let at = |k: usize| [tau * (k % m) as f64 / m as f64, tau * (k / m) as f64 / m as f64];
        let samples: Vec<Vec<f64>> = vec![(0..m * m).map(|k| 2.0 + at(k)[0].cos() + at(k)[1].sin()).collect(), (0..m * m).map(|k| at(k)[0].cos() - 1.0).collect()];
        let p = split_field(&[tau, tau], m, &samples);
        close(&p.constant, &[2.0, -1.0], 1e-14);
        let x = [0.7, 2.1];
        close(&value(&p.gradient, &[tau, tau], &x), &[0.7f64.cos(), 0.0], 1e-14);
        close(&value(&p.turning, &[tau, tau], &x), &[2.1f64.sin(), 0.7f64.cos()], 1e-14);
        assert!((mean_square(&p.gradient) - 0.5).abs() < 1e-14 && (mean_square(&p.turning) - 1.0).abs() < 1e-14 && p.tail < 1e-14);
    }

    fn grid(n: usize) -> Complex {
        let at = |i: usize, j: usize| i % n + n * (j % n);
        let all: Vec<[usize; 3]> = (0..n * n).flat_map(|k| { let (i, j) = (k % n, k / n); [[at(i, j), at(i + 1, j), at(i + 1, j + 1)], [at(i, j), at(i + 1, j + 1), at(i, j + 1)]] }).collect();
        Complex::new(n * n, &all).unwrap()
    }

    #[test]
    fn the_left_over_flows_count_the_holes() {
        let ball = Complex::new(4, &[[0, 1, 2], [0, 2, 3], [0, 3, 1], [1, 3, 2]]).unwrap();
        assert_eq!(ball.left_over(), Some(0));
        let torus = grid(3);
        assert_eq!((torus.vertices, torus.edges.len(), torus.faces.len(), torus.left_over()), (9, 27, 18, Some(2)));
        // 輪（円環）は 1
        let ring = Complex::new(6, &[[0, 1, 3], [1, 4, 3], [1, 2, 4], [2, 5, 4], [2, 0, 5], [0, 3, 5]]).unwrap();
        assert_eq!(ring.left_over(), Some(1));
        // D₁D₂ = 0
        let (p, q) = (torus.first(), torus.second());
        assert!(p.iter().all(|r| (0..torus.faces.len()).all(|f| r.iter().zip(&q).map(|(x, s)| x * s[f]).sum::<i64>() == 0)));
        let w: Vec<f64> = (0..27).map(|k| ((k * k * 7 + 3) % 11) as f64 - 5.0).collect();
        let parts = torus.split(&w);
        let dot = |a: &[f64], b: &[f64]| a.iter().zip(b).map(|(x, y)| x * y).sum::<f64>();
        assert!((parts.iter().map(|p| dot(p, p)).sum::<f64>() - dot(&w, &w)).abs() < 1e-10);
        assert!(p.iter().all(|r| r.iter().zip(&parts[2]).map(|(x, y)| *x as f64 * y).sum::<f64>().abs() < 1e-10), "残りは湧き出しが無い");
    }
}
