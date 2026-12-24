//! 積の積分の数値: $Y'=A(s)Y$ の解を、区間ごとに 4 段のガウスの点（8 次）で進める。刻みは、1 歩と半分ずつの 2 歩を比べて決める。
//!
//! 1 次の方程式なので、1 歩は行列 1 つ（その区間の積の積分そのもの）になる。後の区間を左から掛けていく。

use crate::eval::{Params, Program};
use crate::parser::Expr;
use num_complex::Complex64;

pub(super) type C = Complex64;

/// ある時刻までの、積の積分と、成分ごとの $\int A$（どちらも行の順）
pub(super) struct Reached {
    pub y: Vec<C>,
    pub sum: Vec<C>,
}

/// 1 歩の、半分ずつの 2 歩との違いの上限（1 と、その区間の行列の大きさに対して）
const GAP: f64 = 2e-14;
/// 特異点に寄るときの、区間を半分にする回数の上限
const DEEPEST: usize = 90;
/// 使ってよい歩の数（1 行 1 秒の目安の中に収まる量）
const STEPS: usize = 12_000;

/// $A(s)$（n 次の正方。成分は行の順）
pub(super) struct Field {
    pub n: usize,
    prog: Vec<Program>,
    items: Vec<Expr>,
    var: String,
}

pub(super) fn times(n: usize, a: &[C], b: &[C]) -> Vec<C> {
    let mut out = vec![C::default(); n * n];
    for i in 0..n {
        for k in 0..n {
            let x = a[i * n + k];
            if x != C::default() {
                for j in 0..n {
                    out[i * n + j] += x * b[k * n + j];
                }
            }
        }
    }
    out
}

pub(super) fn identity(n: usize) -> Vec<C> {
    (0..n * n).map(|k| C::new(f64::from(u8::from(k / n == k % n)), 0.0)).collect()
}

pub(super) fn largest(a: &[C]) -> f64 {
    a.iter().fold(0.0, |s, z| s.max(z.norm()))
}

/// $MX=B$（M は m 次、B は m × w）を、軸を選ぶ掃き出しで解く
fn linear(m: usize, a: &mut [C], w: usize, b: &mut [C]) -> Option<()> {
    for k in 0..m {
        let p = (k..m).max_by(|i, j| a[i * m + k].norm().total_cmp(&a[j * m + k].norm()))?;
        if a[p * m + k].norm() == 0.0 {
            return None;
        }
        if p != k {
            (0..m).for_each(|j| a.swap(p * m + j, k * m + j));
            (0..w).for_each(|j| b.swap(p * w + j, k * w + j));
        }
        let d = a[k * m + k].inv();
        for i in 0..m {
            let f = a[i * m + k] * d;
            if i == k || f == C::default() {
                continue;
            }
            for j in k..m {
                let v = a[k * m + j];
                a[i * m + j] -= f * v;
            }
            for j in 0..w {
                let v = b[k * w + j];
                b[i * w + j] -= f * v;
            }
        }
    }
    for k in 0..m {
        let d = a[k * m + k].inv();
        (0..w).for_each(|j| b[k * w + j] *= d);
    }
    Some(())
}

/// ガウスの 4 点（区間 [0, 1]）・重み・段の係数
struct Rule {
    c: [f64; 4],
    b: [f64; 4],
    a: [[f64; 4]; 4],
}

fn rule() -> Rule {
    let (r, s) = ((3.0f64 / 7.0 - 2.0 / 7.0 * (6.0f64 / 5.0).sqrt()).sqrt(), (3.0f64 / 7.0 + 2.0 / 7.0 * (6.0f64 / 5.0).sqrt()).sqrt());
    let c = [0.5 - s / 2.0, 0.5 - r / 2.0, 0.5 + r / 2.0, 0.5 + s / 2.0];
    // 点 c を通る基本の多項式を 0 から u まで積んだ値（1・u・u²・u³ の係数を展開して）
    let integral = |j: usize, u: f64| {
        let mut p = vec![1.0];
        let mut down = 1.0;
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
    Rule { c, b: std::array::from_fn(|j| integral(j, 1.0)), a: std::array::from_fn(|i| std::array::from_fn(|j| integral(j, c[i]))) }
}

impl Field {
    /// 展開した成分の式（文字は `var` とスライダー）から
    pub fn new(n: usize, items: Vec<Expr>, var: &str, params: &Params) -> Result<Field, String> {
        let prog = items.iter().map(|e| Program::compile_with(e, &[var], params)).collect::<Result<Vec<_>, _>>()?;
        for p in &prog {
            crate::expand::note_params(p.used_params());
        }
        Ok(Field { n, prog, items, var: var.into() })
    }

    /// 点ごとの行列。値の決まらない点があれば、その点
    pub fn at(&self, s: &[f64]) -> Result<Vec<Vec<C>>, f64> {
        let mut out = vec![vec![C::default(); self.n * self.n]; s.len()];
        let mut column = vec![C::default(); s.len()];
        for (k, p) in self.prog.iter().enumerate() {
            p.eval_batch(&[s], &mut column);
            for (j, v) in column.iter().enumerate() {
                if !(v.re.is_finite() && v.im.is_finite()) {
                    return Err(s[j]);
                }
                out[j][k] = *v;
            }
        }
        Ok(out)
    }

    /// 1 歩の行列と、その間の $\int A$（同じ 4 点の重みつきの和）
    fn step(&self, r: &Rule, s: f64, h: f64) -> Result<Reached, f64> {
        let (n, m) = (self.n, 4 * self.n);
        let a = self.at(&r.c.map(|c| s + c * h))?;
        let mut big = vec![C::default(); m * m];
        let mut right = vec![C::default(); m * n];
        for i in 0..4 {
            for p in 0..n {
                for q in 0..n {
                    right[(i * n + p) * n + q] = a[i][p * n + q];
                    for j in 0..4 {
                        big[(i * n + p) * m + j * n + q] = -a[i][p * n + q] * (h * r.a[i][j]);
                    }
                }
                big[(i * n + p) * m + i * n + p] += 1.0;
            }
        }
        linear(m, &mut big, n, &mut right).ok_or(s)?;
        let mut out = identity(n);
        let mut sum = vec![C::default(); n * n];
        for i in 0..4 {
            for k in 0..n * n {
                out[k] += right[i * n * n + k] * (h * r.b[i]);
                sum[k] += a[i][k] * (h * r.b[i]);
            }
        }
        Ok(Reached { y: out, sum })
    }

    /// 区間を分ける点（跳び・折れ・特異点）
    fn cuts(&self, a: f64, b: f64, params: &Params) -> Result<Vec<f64>, String> {
        let (lo, hi) = (a.min(b), a.max(b));
        let mut out = vec![];
        for e in &self.items {
            let found = crate::breakpoints::find(e, &self.var, params, lo, hi);
            if found.too_many_singular {
                return Err("範囲の中に、A(s) の値が決まらない点が多すぎます".into());
            }
            out.extend(found.points.into_iter().filter(|p| lo < *p && *p < hi));
        }
        Ok(out)
    }

    /// 時刻の並び `times`（同じ向き）の、初めの時刻からの積の積分。初めは単位行列
    pub fn along(&self, times_at: &[f64], params: &Params) -> Result<Vec<Reached>, String> {
        let r = rule();
        let n = self.n;
        let (Some(&a), Some(&b)) = (times_at.first(), times_at.last()) else { return Ok(Vec::new()) };
        let cuts = self.cuts(a, b, params)?;
        let whole = (b - a).abs();
        let mut left = STEPS;
        let mut now = identity(n);
        let mut total = vec![C::default(); n * n];
        let mut out = vec![Reached { y: now.clone(), sum: total.clone() }];
        for w in times_at.windows(2) {
            let (from, to) = (w[0], w[1]);
            let mut nodes = vec![from];
            let mut inside: Vec<f64> = cuts.iter().copied().filter(|c| from.min(to) < *c && *c < from.max(to)).collect();
            inside.sort_by(f64::total_cmp);
            inside.dedup();
            if to < from {
                inside.reverse();
            }
            nodes.extend(inside);
            nodes.push(to);
            for v in nodes.windows(2) {
                // 初めは、全体を 8 つより多く分ける（粗い点だけを見て、動く A(s) を定数と取り違えないように）
                let first = if times_at.len() > 8 { 1 } else { 8 };
                let node = |k: usize| if k == first { v[1] } else { v[0] + (v[1] - v[0]) * k as f64 / first as f64 };
                let mut wait: Vec<(f64, f64, usize)> = (0..first).rev().map(|k| (node(k), node(k + 1), 0)).collect();
                while let Some((s, t, depth)) = wait.pop() {
                    if left == 0 {
                        return Err("積の積分の計算が大きすぎます（範囲を短くするか、A(s) の動きをゆるやかにしてください）".into());
                    }
                    left -= 1;
                    let h = t - s;
                    let mid = s + 0.5 * h;
                    let made = (|| {
                        let one = self.step(&r, s, h)?;
                        let (late, early) = (self.step(&r, mid, t - mid)?, self.step(&r, s, mid - s)?);
                        let sum: Vec<C> = late.sum.iter().zip(&early.sum).map(|(p, q)| p + q).collect();
                        Ok::<_, f64>((one.y, times(n, &late.y, &early.y), sum))
                    })();
                    let ended = depth >= DEEPEST || mid == s || mid == t;
                    match made {
                        Ok((one, two, sum)) => {
                            let gap = one.iter().zip(&two).fold(0.0f64, |m, (x, y)| m.max((x - y).norm()));
                            let size = largest(&two).max(1.0);
                            let moved = two.iter().zip(&identity(n)).fold(0.0f64, |m, (x, y)| m.max((x - y).norm()));
                            // 終わりは、丸めの誤差より細かくはできない所まで
                            let fine = h.abs() < 1e-3 * whole && gap <= 50.0 * GAP * size && moved < 0.1;
                            if gap <= GAP * size || ended && moved < 1e-9 || fine {
                                now = times(n, &two, &now);
                                total.iter_mut().zip(&sum).for_each(|(p, q)| *p += q);
                                if !largest(&now).is_finite() {
                                    return Err("積の積分の値が大きくなりすぎます".into());
                                }
                                continue;
                            }
                        }
                        Err(at) if ended => return Err(format!("s = {} で、A(s) の値が決まりません", crate::limit::number_text(at))),
                        Err(_) => {}
                    }
                    if ended {
                        return Err(format!("{} のそばで A(s) が大きくなりすぎるので、積の積分の値がありません（A(s) の大きさの積分が発散します）", crate::limit::number_text(s)));
                    }
                    wait.push((mid, t, depth + 1));
                    wait.push((s, mid, depth + 1));
                }
            }
            out.push(Reached { y: now.clone(), sum: total.clone() });
        }
        Ok(out)
    }
}
