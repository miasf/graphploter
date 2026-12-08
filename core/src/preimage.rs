//! → の左が式の極限（文書 2 `docs/plan-analysis.md` の X5。D12・D15）。
//!
//! $\lim_{g(x) \to a} f(x)$ は「$g(x)$ が $a$ に近づくような $x$ の近づき方の全部」での $f$ の極限。$\lim_{2x \to 1}$ は $x \to \tfrac12$、
//! $\lim_{x^2 \to 1}$ では $x$ は 1 にも $-1$ にも近づけるので、両方で同じ値になるときだけ極限がある。
//! $g(x) = a$ の解（と、$g \to a$ になる $\pm\infty$）を**行き先**として全部求め、行き先ごとに今の極限（1 変数は [`crate::limit`]、
//! 多変数は [`crate::multilimit`]）を求める。言葉は 2.3 の表だけを使う（違う値なら「存在しません」、多変数は「近づいて見えます」）。
//!
//! 行き先の見落としに注意する（6 章）: 符号が変わらない解（$x^2 \to 0$ の $x = 0$）は $\lvert g - a\rvert$ の極小からも探し、
//! 無数の解（$\sin x \to 0$）は打ち切ったことを必ず知らせる。多変数は解が孤立した点のときだけ（線に並ぶなら誤り）。
//! 孤立した解 $\mathbf p$ の近くで $0 < \lVert G - \mathbf a\rVert < \delta$ の所は $\mathbf p$ の周りの穴あきの近所と同じなので、
//! $\mathbf x \to \mathbf p$ の極限（X0）を求めればよい

use crate::eval::Program;
use crate::limit::{self, Behavior};
use crate::multilimit::{self, num, PathState, Verdict};
use crate::vectorlimit::{Part, State};
use num_complex::Complex64 as C;

/// 1 変数の行き先の数の上限（超えたら打ち切って知らせる）
pub const MAX_DESTS: usize = 64;
/// 1 変数の行き先を探す格子の点の数（尺度 $2^k$ ごとに $[-2^k, 2^k]$ を等分）
const GRID: usize = 4096;

/// 行き先（$g(\mathbf x) = \mathbf a$ の解か、$g \to a$ になる $\pm\infty$。無限遠は 1 変数だけ）
#[derive(Clone, Debug, PartialEq)]
pub enum Dest {
    At(Vec<f64>),
    PlusInf,
    MinusInf,
}

/// 行き先と、使う側（1 変数の点: −1 左・0 両側・1 右。±∞ と多変数は 0）
#[derive(Clone, Debug, PartialEq)]
pub struct Branch {
    pub dest: Dest,
    pub side: i8,
}

/// 1 変数の行き先を探した結果
pub struct Found {
    pub branches: Vec<Branch>,
    /// 行き先が多すぎて打ち切ったときの知らせ
    pub truncated: Option<String>,
}

/// 二分法（`lo`・`hi` で符号が違う）。浮動小数点の隣どうしまで詰めて、|値| の小さいほうの点と、その値
fn bisect(f: &dyn Fn(f64) -> f64, mut lo: f64, mut hi: f64, mut flo: f64, mut fhi: f64) -> Option<(f64, f64)> {
    loop {
        let mid = 0.5 * (lo + hi);
        if mid <= lo || mid >= hi {
            break;
        }
        let fm = f(mid);
        if fm == 0.0 {
            return Some((mid, 0.0));
        }
        if !fm.is_finite() {
            return None;
        }
        if fm.signum() == flo.signum() {
            (lo, flo) = (mid, fm);
        } else {
            (hi, fhi) = (mid, fm);
        }
    }
    Some(if flo.abs() <= fhi.abs() { (lo, flo) } else { (hi, fhi) })
}

/// 黄金分割で |f| の最小の点（[`touch`] で、導関数が無いとき）
fn golden(f: &dyn Fn(f64) -> f64, mut lo: f64, mut hi: f64) -> f64 {
    let r = 0.5 * (5f64.sqrt() - 1.0);
    let (mut c, mut d) = (hi - r * (hi - lo), lo + r * (hi - lo));
    let (mut fc, mut fd) = (f(c).abs(), f(d).abs());
    for _ in 0..90 {
        if fc <= fd {
            (hi, d, fd) = (d, c, fc);
            c = hi - r * (hi - lo);
            fc = f(c).abs();
        } else {
            (lo, c, fc) = (c, d, fd);
            d = lo + r * (hi - lo);
            fd = f(d).abs();
        }
    }
    if fc <= fd { c } else { d }
}

/// 符号の変わる所の根。値が詰めた先で縮まない（極 1/x・段差）なら根ではない
fn crossing(d: &dyn Fn(f64) -> f64, lo: f64, hi: f64, dlo: f64, dhi: f64) -> Option<f64> {
    let start = dlo.abs().max(dhi.abs());
    let (x, v) = bisect(d, lo, hi, dlo, dhi)?;
    (v.abs() <= 1e-3 * start).then_some(x)
}

/// 接するだけの解（|g − a| の極小がほぼ 0）: 導関数 g′ の符号の変わる所を二分法で詰める（無ければ黄金分割）。
/// 詰めた点で |g − a| ≤ 10⁻¹² max(1, |a|) なら解
fn touch(d: &dyn Fn(f64) -> f64, dg: Option<&Program>, lo: f64, hi: f64, a: f64) -> Option<f64> {
    let slope = |x: f64| dg.map_or(f64::NAN, |p| limit::program_samples(p, &[x])[0]);
    let (u, v) = (slope(lo), slope(hi));
    let x = if u.is_finite() && v.is_finite() && u != 0.0 && v != 0.0 && u.signum() != v.signum() {
        bisect(&slope, lo, hi, u, v).map(|(x, _)| x)?
    } else {
        golden(d, lo, hi)
    };
    let value = d(x);
    (value.is_finite() && value.abs() <= 1e-12 * a.abs().max(1.0)).then_some(x)
}

/// 行き先の片側を使えるか（`ds` はその側の近くの g − a。近い所ほど後ろ）: 両側の極限（`side` 0）なら g ≠ a、g → a⁺ なら g > a、
/// g → a⁻ なら g < a の点が 3 個以上あり、近い半分にもあること。ちょうど a（桁あふれの 0 も）と、定義されない点は数えない
fn usable(ds: &[f64], side: i8) -> bool {
    let ok = |d: f64| match side {
        0 => d != 0.0,
        1 => d > 0.0,
        _ => d < 0.0,
    };
    let vals: Vec<f64> = ds.iter().copied().filter(|d| d.is_finite() && *d != 0.0).collect();
    vals.iter().filter(|d| ok(**d)).count() >= 3 && vals[vals.len() / 2..].iter().any(|d| ok(*d))
}

/// 根 `x0` の両側のうち使える側（−1 左・0 両側・1 右）。使える側が無ければ None。`near` はほかの根までの距離の半分ほど
fn sides_at(d: &dyn Fn(&[f64]) -> Vec<f64>, x0: f64, near: f64, side: i8) -> Option<i8> {
    let hs: Vec<f64> = (0..32).map(|k| near * 0.5_f64.powi(k)).collect();
    let look = |dir: f64| {
        let xs: Vec<f64> = hs.iter().map(|h| x0 + dir * h).filter(|x| *x != x0).collect();
        usable(&d(&xs), side)
    };
    match (look(-1.0), look(1.0)) {
        (true, true) => Some(0),
        (true, false) => Some(-1),
        (false, true) => Some(1),
        (false, false) => None,
    }
}

/// 1 変数の行き先（`preimages_1d`。文書 2 の X5 のやること 3）: $g(x) - a$ を $\lvert x\rvert \le 2^k$（$k = 2, 4, \dots, 20$）の
/// 4,096 等分の格子で調べ、符号の変わる所は二分法、$\lvert g - a\rvert$ の極小で値がほぼ 0 の所（接するだけの解）は $g'$ の二分法で詰める。
/// 格子でちょうど $a$ になる点は、その点（ちょうど $a$ の続く区間は、端だけ）。小さい尺度で調べた区間は、大きい尺度では調べない。
/// $x \to \pm\infty$ で $g \to a$ なら（[`limit::analyze`]）、$\pm\infty$ も行き先。行き先ごとに、近くの $g - a$ の符号で使う側を決め、
/// 使える側が無い行き先は数えない。64 個を超えたら、前の尺度までの行き先（無ければ 0 に近い 64 個）で打ち切る。
/// `dg` は $g'$（記号微分。作れなければ None）、`var` は知らせの文に使う変数の名前
pub fn preimages_1d(g: &Program, dg: Option<&Program>, a: f64, side: i8, var: &str) -> Found {
    let d = |xs: &[f64]| -> Vec<f64> { limit::program_samples(g, xs).into_iter().map(|y| y - a).collect() };
    let d1 = |x: f64| d(&[x])[0];
    let mut dests: Vec<(f64, i8)> = Vec::new();
    let mut roots: Vec<f64> = Vec::new();
    // 使う側をもう調べた根の数
    let mut checked = 0;
    let mut truncated = None;
    let mut inner = 0.0_f64;
    let half = (GRID / 2) as f64;
    // 丸めの大きさ: g − a がちょうど 0 になったのが、丸めのせい（e^x の x < −745 のアンダーフロー、1 + e^x の x < −37）か
    let tiny = 1024.0 * f64::EPSILON * a.abs() + 1e-290;
    for k in (2..=20).step_by(2) {
        let r = 2f64.powi(k);
        let step = r / half;
        // 格子の点は 2 のべきの分数なので丸めなし（½ のような解は、ちょうど格子に乗る）
        let xs: Vec<f64> = (0..=GRID).map(|i| r * (i as f64 / half - 1.0)).collect();
        let ds = d(&xs);
        let fresh = |i: usize, j: usize| xs[i].abs() >= inner || xs[j].abs() >= inner;
        let mut found: Vec<f64> = Vec::new();
        for i in 0..=GRID {
            if ds[i] != 0.0 || !fresh(i, i) {
                continue;
            }
            let left = if i > 0 { Some(ds[i - 1]) } else { None };
            let right = ds.get(i + 1).copied();
            let (zl, zr) = (left == Some(0.0), right == Some(0.0));
            if zl && zr {
                continue;
            }
            // 隣の 0 でない値（0 の続く所の端（max(x, 0) → 0 の x = 0）なら反対の隣、1 つだけの 0 なら両隣）が丸めの大きさなら、
            // 丸めでちょうど a になっただけ（行き先は ±∞ の方で調べる。WASM では x = −710 … −744 の整数で e^x がちょうど 0 になり、
            // 非正規化数の間に 0 が 1 つずつ並んだ）。格子の外の隣は数えない（0 の続く所が格子の端まで続くなら、端は解でない）
            let real = |v: Option<f64>| matches!(v, Some(v) if v.is_nan() || v.abs() > tiny);
            let ok = if zl {
                real(right)
            } else if zr {
                real(left)
            } else {
                real(left) || real(right)
            };
            if ok {
                found.push(xs[i]);
            }
        }
        for i in 0..GRID {
            let (u, v) = (ds[i], ds[i + 1]);
            if u.is_finite() && v.is_finite() && u != 0.0 && v != 0.0 && u.signum() != v.signum() && fresh(i, i + 1) {
                found.extend(crossing(&d1, xs[i], xs[i + 1], u, v));
            }
        }
        for i in 1..GRID {
            let (u, m, v) = (ds[i - 1], ds[i], ds[i + 1]);
            if ![u, m, v].iter().all(|w| w.is_finite() && *w != 0.0) || u.signum() != m.signum() || v.signum() != m.signum() || !fresh(i - 1, i + 1) {
                continue;
            }
            let (au, am, av) = (u.abs(), m.abs(), v.abs());
            // 極小で、放物線の形なら 0 まで届きうる（|sin x − 2| の極小 1 のような所は詰めない）。
            // 丸めの大きさの値（e^x の x ≈ −745 の非正規化数が同じ値に並ぶ所）は、極小に見えても解ではない
            if am > au || am > av || (am == au && am == av) || am > 4.0 * (au - am).max(av - am) || am <= tiny {
                continue;
            }
            found.extend(touch(&d1, dg, xs[i - 1], xs[i + 1], a));
        }
        found.sort_by(f64::total_cmp);
        let before = dests.len();
        for &x in &found {
            if roots.iter().any(|y| (x - y).abs() <= 1e-9 * x.abs().max(1.0)) {
                continue;
            }
            roots.push(x);
        }
        // 新しい根ごとに使う側（近くの別の根を越えない幅で調べる）
        for &x in &roots[checked..] {
            let gap = roots.iter().filter(|y| **y != x).map(|y| (y - x).abs()).fold(f64::INFINITY, f64::min);
            if let Some(s) = sides_at(&d, x, (0.5 * step).min(0.5 * gap), side) {
                dests.push((x, s));
            }
        }
        checked = roots.len();
        if dests.len() > MAX_DESTS {
            if before > 0 {
                dests.truncate(before);
                truncated = Some(format!("行き先が多すぎます（|{var}| ≤ {} の {before} 個で調べました）", num(inner)));
            } else {
                dests.sort_by(|p, q| p.0.abs().total_cmp(&q.0.abs()));
                dests.truncate(MAX_DESTS);
                truncated = Some(format!("行き先が多すぎます（|{var}| ≤ {} の行き先のうち、0 に近い {MAX_DESTS} 個で調べました）", num(r)));
            }
            break;
        }
        inner = r;
    }
    // 根の並び: 0 に近い順、同じ距離なら正の側から
    dests.sort_by(|p, q| p.0.abs().total_cmp(&q.0.abs()).then(q.0.total_cmp(&p.0)));
    let mut branches: Vec<Branch> = dests.into_iter().map(|(x, s)| Branch { dest: Dest::At(vec![x]), side: s }).collect();
    // x → ±∞ で g → a なら行き先（片側の g → a± は、遠くの g − a の符号で決める）
    for (dir, dest) in [(1.0, Dest::PlusInf), (-1.0, Dest::MinusInf)] {
        let mut sample = |xs: &[f64]| Ok(limit::program_samples(g, xs));
        let Ok(report) = limit::analyze(&mut sample, "", dir * f64::INFINITY, 0, None, false) else { continue };
        let tends = if dir > 0.0 { report.right } else { report.left };
        if !matches!(tends, Behavior::Value(v) if v.is_finite() && limit::same_value(v, a)) {
            continue;
        }
        let xs: Vec<f64> = (2..=48).map(|k| dir * 2f64.powi(k)).collect();
        if usable(&d(&xs), side) {
            branches.push(Branch { dest, side: 0 });
        }
    }
    Found { branches, truncated }
}

// ---- 多変数の行き先（文書 2 の X5 のやること 5）----

/// 多変数の行き先の数の上限（1 つごとに X0 の 72 本の経路を調べるので、1 変数より少なくする）
pub const MAX_DESTS_ND: usize = 16;

/// 小さな連立 1 次方程式 $A\mathbf x = \mathbf b$（`n` ≤ 3。部分ピボットのガウスの消去）。解けなければ None
fn solve(mut a: [[f64; 3]; 3], mut b: [f64; 3], n: usize) -> Option<[f64; 3]> {
    for c in 0..n {
        let p = (c..n).max_by(|&i, &j| a[i][c].abs().total_cmp(&a[j][c].abs()))?;
        if a[p][c] == 0.0 || !a[p][c].is_finite() {
            return None;
        }
        a.swap(c, p);
        b.swap(c, p);
        for r in c + 1..n {
            let f = a[r][c] / a[c][c];
            for k in c..n {
                a[r][k] -= f * a[c][k];
            }
            b[r] -= f * b[c];
        }
    }
    let mut x = [0.0; 3];
    for c in (0..n).rev() {
        let s: f64 = (c + 1..n).map(|k| a[c][k] * x[k]).sum();
        x[c] = (b[c] - s) / a[c][c];
    }
    x[..n].iter().all(|v| v.is_finite()).then_some(x)
}

fn norm(v: &[f64]) -> f64 {
    v.iter().map(|x| x * x).sum::<f64>().sqrt()
}

/// $G(\mathbf x) = \mathbf a$ を解く道具（$G$ の成分の命令列と、記号微分のヤコビ行列。作れなければ差分）
struct Equations<'a> {
    g: &'a [Program],
    /// ∂G_i/∂x_j（行の順。n × n 個）
    jac: Option<&'a [Program]>,
    a: &'a [f64],
    n: usize,
}

impl Equations<'_> {
    /// 点ごとの $G - \mathbf a$（実数にならない成分は NaN）
    fn residuals(&self, pts: &[[f64; 3]]) -> Vec<[f64; 3]> {
        let cols: Vec<Vec<f64>> = (0..self.n).map(|j| pts.iter().map(|p| p[j]).collect()).collect();
        let refs: Vec<&[f64]> = cols.iter().map(Vec::as_slice).collect();
        let mut out = vec![[0.0; 3]; pts.len()];
        let mut buf = vec![C::default(); pts.len()];
        for (i, g) in self.g.iter().enumerate() {
            g.eval_batch(&refs, &mut buf);
            for (o, y) in out.iter_mut().zip(&buf) {
                o[i] = limit::real_sample(*y) - self.a[i];
            }
        }
        out
    }

    /// 点ごとのヤコビ行列（記号微分が無ければ前進差分）
    fn jacobians(&self, pts: &[[f64; 3]], res: &[[f64; 3]]) -> Vec<[[f64; 3]; 3]> {
        let n = self.n;
        let mut out = vec![[[0.0; 3]; 3]; pts.len()];
        if let Some(jac) = self.jac {
            let cols: Vec<Vec<f64>> = (0..n).map(|j| pts.iter().map(|p| p[j]).collect()).collect();
            let refs: Vec<&[f64]> = cols.iter().map(Vec::as_slice).collect();
            let mut buf = vec![C::default(); pts.len()];
            for (k, p) in jac.iter().enumerate() {
                p.eval_batch(&refs, &mut buf);
                for (o, y) in out.iter_mut().zip(&buf) {
                    o[k / n][k % n] = limit::real_sample(*y);
                }
            }
            return out;
        }
        for j in 0..n {
            let hs: Vec<f64> = pts.iter().map(|p| 1e-7 * p[j].abs().max(1.0)).collect();
            let moved: Vec<[f64; 3]> = pts.iter().zip(&hs).map(|(p, h)| {
                let mut q = *p;
                q[j] += h;
                q
            }).collect();
            let r2 = self.residuals(&moved);
            for (m, o) in out.iter_mut().enumerate() {
                for i in 0..n {
                    o[i][j] = (r2[m][i] - res[m][i]) / hs[m];
                }
            }
        }
        out
    }

    /// 減衰つきのガウス・ニュートン法（レーベンバーグ・マーカート）を、全部の初めの点でまとめて進める。
    /// ヤコビ行列が退化した所（解が線に並ぶ・接するだけの解）でも止まらずに解へ寄る。解に着いた点だけを返す
    /// （残差が 10⁻⁹ max(1, ‖a‖) 以下で、最後の一歩が十分小さい。$e^x \to 0$ のように無限遠へ逃げ続ける点は、一歩が縮まないので外れる）
    fn solve_from(&self, starts: &[[f64; 3]]) -> Vec<[f64; 3]> {
        let n = self.n;
        let m = starts.len();
        let mut x = starts.to_vec();
        let mut r = self.residuals(&x);
        let mut lambda = vec![1e-3; m];
        let mut active: Vec<bool> = r.iter().map(|v| v[..n].iter().all(|c| c.is_finite())).collect();
        let mut last = vec![f64::INFINITY; m];
        for _ in 0..120 {
            let idx: Vec<usize> = (0..m).filter(|&i| active[i]).collect();
            if idx.is_empty() {
                break;
            }
            let pts: Vec<[f64; 3]> = idx.iter().map(|&i| x[i]).collect();
            let res: Vec<[f64; 3]> = idx.iter().map(|&i| r[i]).collect();
            let js = self.jacobians(&pts, &res);
            let mut trials: Vec<(usize, [f64; 3], f64)> = Vec::new();
            for (k, &i) in idx.iter().enumerate() {
                if norm(&r[i][..n]) == 0.0 {
                    active[i] = false;
                    last[i] = 0.0;
                    continue;
                }
                let j = js[k];
                let mut jtj = [[0.0; 3]; 3];
                let mut jtr = [0.0; 3];
                for p in 0..n {
                    for q in 0..n {
                        jtj[p][q] = (0..n).map(|s| j[s][p] * j[s][q]).sum();
                    }
                    jtr[p] = -(0..n).map(|s| j[s][p] * r[i][s]).sum::<f64>();
                }
                let scale = (0..n).map(|p| jtj[p][p]).sum::<f64>() / n as f64;
                let mut a = jtj;
                for (p, row) in a.iter_mut().enumerate().take(n) {
                    row[p] += lambda[i] * scale.max(1e-300);
                }
                match solve(a, jtr, n) {
                    Some(d) => {
                        let mut t = x[i];
                        for p in 0..n {
                            t[p] += d[p];
                        }
                        trials.push((i, t, norm(&d[..n])));
                    }
                    None => {
                        lambda[i] *= 10.0;
                        active[i] = lambda[i] < 1e20;
                    }
                }
            }
            let tried: Vec<[f64; 3]> = trials.iter().map(|t| t.1).collect();
            let rt = self.residuals(&tried);
            for ((i, t, step), rv) in trials.into_iter().zip(rt) {
                let (now, before) = (norm(&rv[..n]), norm(&r[i][..n]));
                if now.is_finite() && now < before {
                    (x[i], r[i], last[i]) = (t, rv, step);
                    lambda[i] *= 0.1;
                    if step <= 1e-15 * norm(&t[..n]).max(1.0) || now == 0.0 {
                        active[i] = false;
                    }
                } else {
                    lambda[i] *= 10.0;
                    active[i] = lambda[i] < 1e20;
                }
                if norm(&x[i][..n]) > 1e15 {
                    active[i] = false;
                }
            }
        }
        let tol = 1e-9 * norm(self.a).max(1.0);
        (0..m)
            .filter(|&i| {
                let res = norm(&r[i][..n]);
                res == 0.0 || (res <= tol && last[i] <= 1e-9 * norm(&x[i][..n]).max(1.0))
            })
            .map(|i| x[i])
            .collect()
    }

    /// 解をきれいな数に寄せる（成分を 2⁻¹⁰ の倍数に丸めて、残差が大きくならなければ。(1, 1) が 1 + 2⁻⁵² にならないように）
    fn snap(&self, p: [f64; 3]) -> [f64; 3] {
        let n = self.n;
        let mut q = p;
        for v in q.iter_mut().take(n) {
            let r = (*v * 1024.0).round() / 1024.0;
            if (r - *v).abs() <= 1e-9 * v.abs().max(1.0) {
                *v = r;
            }
        }
        let rs = self.residuals(&[p, q]);
        if norm(&rs[1][..n]) <= norm(&rs[0][..n]) { q } else { p }
    }

    /// 解 `p` が孤立しているか: ヤコビ行列が十分に正則なら孤立（逆関数定理）。退化していれば、すぐそばの点（`p` から ε ずらした
    /// 向きごと）から解き直して、別の解（線の上の点）に着かないかを見る
    fn isolated(&self, p: [f64; 3]) -> bool {
        let n = self.n;
        let res = self.residuals(&[p]);
        let j = self.jacobians(&[p], &res)[0];
        let det = match n {
            2 => j[0][0] * j[1][1] - j[0][1] * j[1][0],
            _ => {
                j[0][0] * (j[1][1] * j[2][2] - j[1][2] * j[2][1]) - j[0][1] * (j[1][0] * j[2][2] - j[1][2] * j[2][0])
                    + j[0][2] * (j[1][0] * j[2][1] - j[1][1] * j[2][0])
            }
        };
        let rows: f64 = (0..n).map(|i| norm(&j[i][..n])).product();
        if det.is_finite() && rows.is_finite() && det.abs() > 1e-8 * rows {
            return true;
        }
        let eps = 1e-3 * norm(&p[..n]).max(1.0);
        let dirs: Vec<[f64; 3]> = if n == 2 {
            (0..8).map(|k| {
                let t = f64::from(k) * std::f64::consts::FRAC_PI_4;
                [t.cos(), t.sin(), 0.0]
            }).collect()
        } else {
            (0..27)
                .map(|c: i32| [c % 3, c / 3 % 3, c / 9].map(|k| f64::from(k) - 1.0))
                .filter(|d| d.iter().any(|v| *v != 0.0))
                .collect()
        };
        let starts: Vec<[f64; 3]> = dirs.iter().map(|d| {
            let s = eps / norm(d);
            [p[0] + s * d[0], p[1] + s * d[1], p[2] + s * d[2]]
        }).collect();
        self.solve_from(&starts).iter().all(|q| norm(&[q[0] - p[0], q[1] - p[1], q[2] - p[2]][..n]) <= 0.1 * eps)
    }

    /// 無限遠でも $G \to \mathbf a$ か: 半径 $2^4, 2^8, \dots, 2^{20}$ の円・球の上の向きで $\lVert G - \mathbf a\rVert$ の最小を見て、
    /// 半径とともに縮み、最後が $10^{-5} \max(1, \lVert\mathbf a\rVert)$ 以下なら無限遠へも近づける
    fn at_infinity(&self) -> bool {
        let n = self.n;
        let snap = |v: f64| if v.abs() < 1e-12 { 0.0 } else { v };
        let dirs: Vec<[f64; 3]> = if n == 2 {
            (0..720).map(|k| {
                let t = f64::from(k) * std::f64::consts::PI / 360.0;
                [snap(t.cos()), snap(t.sin()), 0.0]
            }).collect()
        } else {
            // 立方体の面・辺・頂点の 26 の向きと、球の上のほぼ等間隔の 2,048 の向き（フィボナッチ格子）
            let mut d: Vec<[f64; 3]> = (0..27)
                .map(|c: i32| [c % 3, c / 3 % 3, c / 9].map(|k| f64::from(k) - 1.0))
                .filter(|d| d.iter().any(|v| *v != 0.0))
                .map(|d| {
                    let l = norm(&d);
                    d.map(|v| v / l)
                })
                .collect();
            let golden = std::f64::consts::PI * (3.0 - 5f64.sqrt());
            for k in 0..2048 {
                let z = 1.0 - 2.0 * (f64::from(k) + 0.5) / 2048.0;
                let rho = (1.0 - z * z).sqrt();
                let t = golden * f64::from(k);
                d.push([rho * t.cos(), rho * t.sin(), z]);
            }
            d
        };
        let mins: Vec<f64> = [4, 8, 12, 16, 20]
            .iter()
            .map(|&k| {
                let r = 2f64.powi(k);
                let pts: Vec<[f64; 3]> = dirs.iter().map(|d| d.map(|v| r * v)).collect();
                self.residuals(&pts).iter().map(|v| norm(&v[..n])).filter(|v| v.is_finite()).fold(f64::INFINITY, f64::min)
            })
            .collect();
        let last = mins[mins.len() - 1];
        last <= 1e-5 * norm(self.a).max(1.0) && last < 1e-3 * mins[0]
    }
}

/// 多変数の行き先（`preimages_nd`。文書 2 の X5 のやること 5）: $G(\mathbf x) = \mathbf a$ を、尺度 $2^{2k}$（1 から 1,024）の格子の点から
/// 始めた減衰つきのガウス・ニュートン法で解く。解が孤立しているかを確かめ、線（や面）に並ぶなら「点に決まりません」の誤り。
/// 無限遠でも $G \to \mathbf a$ なら「まだ使えません」の誤り。解は 0 に近い順（同じ距離なら成分の大きい順）に 16 個まで
/// （超えたら打ち切りの知らせ）。`jac` は ∂G_i/∂x_j（行の順。作れなければ None で差分）
pub fn preimages_nd(g: &[Program], jac: Option<&[Program]>, a: &[f64]) -> Result<(Vec<Vec<f64>>, Option<String>), String> {
    let n = a.len();
    let eqs = Equations { g, jac, a, n };
    let per: usize = if n == 2 { 7 } else { 5 };
    // 対称な点（原点・軸の上）からだけ始めると、退化した向きに乗ったままになるので、少しずらす
    let shift = [0.0123, 0.0321, 0.0231];
    let mut starts: Vec<[f64; 3]> = Vec::new();
    for k in 0..6 {
        let r = 4f64.powi(k);
        let axis: Vec<f64> = (0..per).map(|i| r * (2.0 * i as f64 / (per - 1) as f64 - 1.0)).collect();
        let total = per.pow(n as u32);
        for code in 0..total {
            let mut p = [0.0; 3];
            let mut c = code;
            for (j, slot) in p.iter_mut().enumerate().take(n) {
                *slot = axis[c % per] + shift[j] * r;
                c /= per;
            }
            starts.push(p);
        }
    }
    let mut roots: Vec<[f64; 3]> = Vec::new();
    for p in eqs.solve_from(&starts) {
        let p = eqs.snap(p);
        let close = |q: &[f64; 3]| norm(&[p[0] - q[0], p[1] - q[1], p[2] - q[2]][..n]) <= 1e-6 * norm(&p[..n]).max(1.0);
        if !roots.iter().any(close) {
            roots.push(p);
        }
    }
    roots.sort_by(|p, q| {
        norm(&p[..n]).total_cmp(&norm(&q[..n])).then_with(|| q[..n].iter().zip(&p[..n]).map(|(u, v)| u.total_cmp(v)).find(|o| o.is_ne()).unwrap_or(std::cmp::Ordering::Equal))
    });
    // 無限遠を先に調べる（(e^x, y) → (0, 0) は、e^x がアンダーフローで 0 になる x < −745 の所が、線に並ぶ解に見える）
    if eqs.at_infinity() {
        return Err("→ の左の式が、無限遠へ行く近づき方でも近づく先の値に近づきます。無限遠への近づき方は、まだ使えません".into());
    }
    // 0 に近い解から、孤立しているかを確かめる（線に並ぶなら、どれでも同じ誤り）
    for p in roots.iter().take(MAX_DESTS_ND) {
        if !eqs.isolated(*p) {
            return Err("近づく先が線の上に並ぶので、点に決まりません（→ の左の式が近づく先の値になる点が、孤立した点のときだけ求められます）".into());
        }
    }
    let truncated = (roots.len() > MAX_DESTS_ND).then(|| format!("行き先が多すぎます（0 に近い {MAX_DESTS_ND} 個で調べました）"));
    roots.truncate(MAX_DESTS_ND);
    Ok((roots.into_iter().map(|p| p[..n].to_vec()).collect(), truncated))
}

// ---- 結果（文書 2 の X5 のやること 4・6）----

/// 行き先ごとの極限（1 変数は [`limit::Report`]、多変数は [`crate::multilimit::MultiReport`]）
#[derive(Clone)]
pub struct BranchLimit {
    pub branch: Branch,
    pub part: Part,
}

/// → の左が式の極限の結果（極限だけの行のパネルと図、式の中の値）
pub struct PreimageLimit {
    /// 極限の変数の名前（→ の左の式の文字のうち、パラメータ・定義でないもの。D15）
    pub vars: Vec<String>,
    /// 近づく先 $\mathbf a$
    pub target: Vec<f64>,
    /// $g \to a^{+}$（1）・$a^{-}$（−1）。両側は 0
    pub side: i8,
    pub branches: Vec<BranchLimit>,
    /// 行き先が多すぎて打ち切ったときの知らせ
    pub truncated: Option<String>,
    /// 中身（変数は極限の変数の順。図の曲線に使う）
    pub body: Program,
    /// 3D 表示の 2 変数で、中身の曲面（極限の変数を横・奥の座標にした陽関数）。それ以外は None
    pub surface: Option<Box<crate::equation::Plot>>,
}

/// 近づき方 1 つ（1 変数の点の両側で左右の値が違えば、左右を別の近づき方にする）
struct Approach {
    branch: usize,
    side: i8,
    state: PathState,
}

fn path_state(b: Behavior) -> PathState {
    match b {
        Behavior::Value(v) => PathState::Value(v),
        Behavior::Oscillates => PathState::Oscillates,
        Behavior::Unknown => PathState::Unknown,
    }
}

fn infinity(v: f64) -> &'static str {
    if v > 0.0 { "+∞" } else { "−∞" }
}

impl PreimageLimit {
    fn approaches(&self) -> Vec<Approach> {
        let mut out = Vec::new();
        for (i, b) in self.branches.iter().enumerate() {
            let mut push = |side: i8, state: PathState| out.push(Approach { branch: i, side, state });
            match &b.part {
                Part::One(r) => match b.branch.dest {
                    Dest::PlusInf => push(0, path_state(r.right)),
                    Dest::MinusInf => push(0, path_state(r.left)),
                    Dest::At(_) => match (b.branch.side, r.left, r.right) {
                        (-1, l, _) => push(-1, path_state(l)),
                        (1, _, rr) => push(1, path_state(rr)),
                        (_, Behavior::Value(u), Behavior::Value(v)) if u == v || limit::same_value(u, v) => {
                            push(0, PathState::Value(if u == v { u } else { 0.5 * u + 0.5 * v }));
                        }
                        (_, l, rr) => {
                            push(-1, path_state(l));
                            push(1, path_state(rr));
                        }
                    },
                },
                Part::Multi(m) => push(
                    0,
                    match m.verdict {
                        Verdict::LooksLike(v) | Verdict::Infinite(v) => PathState::Value(v),
                        Verdict::Differ { .. } | Verdict::Oscillates { .. } => PathState::Oscillates,
                        Verdict::Unknown => PathState::Unknown,
                    },
                ),
            }
        }
        out
    }

    fn verdict(&self) -> (Verdict, Vec<Approach>) {
        let aps = self.approaches();
        let states: Vec<PathState> = aps.iter().map(|a| a.state).collect();
        (multilimit::verdict(&states), aps)
    }

    /// 近づき方の文（「x → 1⁻」「x → +∞」「(x, y) → (1, 0)」）
    fn approach_text(&self, branch: usize, side: i8) -> String {
        let mark = match side {
            -1 => "⁻",
            1 => "⁺",
            _ => "",
        };
        match &self.branches[branch].branch.dest {
            Dest::At(p) if p.len() == 1 => format!("{} → {}{mark}", self.vars[0], num(p[0])),
            Dest::At(p) => {
                let point: Vec<String> = p.iter().map(|v| num(*v)).collect();
                format!("({}) → ({})", self.vars.join(", "), point.join(", "))
            }
            Dest::PlusInf => format!("{} → +∞", self.vars[0]),
            Dest::MinusInf => format!("{} → −∞", self.vars[0]),
        }
    }

    /// 行き先 `i` の文（使う側の印つき）
    pub fn branch_text(&self, i: usize) -> String {
        self.approach_text(i, self.branches[i].branch.side)
    }

    /// 結果の値: 全部の行き先（左右）で同じ値に近づくときだけ、その値（1 変数は ±∞ も。多変数は 2.3 の言葉の「近づいて見える」とき）。
    /// そうでなければ理由の文（違う値の 2 つの近づき方と値、極限の無い行き先、判定できない行き先）
    pub fn value(&self) -> Result<f64, String> {
        let (verdict, aps) = self.verdict();
        let text = |k: usize| self.approach_text(aps[k].branch, aps[k].side);
        let state = |k: usize| match aps[k].state {
            PathState::Value(v) if v.is_finite() => num(v),
            PathState::Value(v) => format!("{} に発散", infinity(v)),
            PathState::Oscillates => "振動".into(),
            PathState::Unknown | PathState::Undefined => "判定できません".into(),
        };
        match verdict {
            Verdict::LooksLike(v) => Ok(v),
            Verdict::Infinite(v) if self.vars.len() == 1 => Ok(v),
            Verdict::Infinite(v) => Err(format!("極限は有限の値になりません（どの行き先でも、どの経路でも {} に発散して見えます）", infinity(v))),
            Verdict::Differ { a, b } => Err(format!("極限は存在しません（{} で {}、{} で {}）", text(a), state(a), text(b), state(b))),
            Verdict::Oscillates { path } => match &self.branches[aps[path].branch].part {
                Part::Multi(m) => {
                    let reason = m.value().err().unwrap_or_default();
                    let inner = reason.strip_prefix("極限は存在しません（").and_then(|r| r.strip_suffix('）')).unwrap_or(&reason);
                    Err(format!("極限は存在しません（{} の近くで、{inner}）", text(path)))
                }
                Part::One(_) => Err(format!("極限は存在しません（{} で振動します）", text(path))),
            },
            Verdict::Unknown => Err(match aps.iter().position(|a| a.state == PathState::Unknown) {
                Some(k) => format!("極限を数値計算で判定できません（{} の極限を判定できません）", text(k)),
                None => "極限を数値計算で判定できません".into(),
            }),
        }
    }

    /// 画面に渡す並び: `[変数の数 n, 近づく先 × n, 向き, 判定 (0 判定できない, 1 値, 2 違う値, 3 極限の無い行き先, 4 発散), 値,
    /// 根拠の行き先 a, b（無ければ −1）, 行き先の数 B, (種類 (0 点, 1 +∞, −1 −∞), 点 × n, 使う側 (−1, 0 両側, 1), 状態, 値,
    /// 左の状態, 左の値, 右の状態, 右の値) × B]`。状態は [`State`] の 0 判定できない, 1 有限, 2 発散, 3 振動, 4 違う値。
    /// 左右は 1 変数だけ（`Behavior::pair`）。多変数は NaN
    pub fn flatten(&self) -> Vec<f64> {
        let n = self.vars.len();
        let mut out = vec![n as f64];
        out.extend(&self.target);
        out.push(f64::from(self.side));
        let (verdict, aps) = self.verdict();
        let at = |k: usize| aps[k].branch as f64;
        let (code, value, a, b) = match verdict {
            Verdict::Unknown => (0.0, f64::NAN, -1.0, -1.0),
            Verdict::LooksLike(v) => (1.0, v, -1.0, -1.0),
            Verdict::Differ { a, b } => (2.0, f64::NAN, at(a), at(b)),
            Verdict::Oscillates { path } => (3.0, f64::NAN, at(path), -1.0),
            Verdict::Infinite(v) => (4.0, v, -1.0, -1.0),
        };
        out.extend([code, value, a, b, self.branches.len() as f64]);
        for bl in &self.branches {
            let (kind, point) = match &bl.branch.dest {
                Dest::At(p) => (0.0, p.clone()),
                Dest::PlusInf => (1.0, vec![f64::INFINITY; n]),
                Dest::MinusInf => (-1.0, vec![f64::NEG_INFINITY; n]),
            };
            out.push(kind);
            out.extend(point);
            out.push(f64::from(bl.branch.side));
            let s: State = bl.part.state();
            out.extend([s.code(), s.value()]);
            out.extend(bl.part.sides());
        }
        out
    }

    /// `[結論の文（値があれば空）, 打ち切りの知らせ（無ければ空）, (行き先の文, 理由の文) × B]` を改行で区切ったもの。
    /// 理由の文は、多変数で有限の値に近づいて見えない行き先の根拠の経路（ほかは空）
    pub fn texts(&self) -> String {
        let mut lines = vec![self.value().err().unwrap_or_default(), self.truncated.clone().unwrap_or_default()];
        for (i, b) in self.branches.iter().enumerate() {
            lines.push(self.branch_text(i));
            lines.push(b.part.detail().replace('\n', " "));
        }
        lines.join("\n")
    }

    /// 1 変数の図の曲線 $y = f(x)$（元の関数の点線。点ごとに 3 つ、行き先で切る）。`lo`・`hi` は表示範囲の横、`size` は表示範囲の大きさ
    pub fn curve_points(&self, lo: f64, hi: f64, size: f64) -> Vec<f32> {
        if self.vars.len() != 1 || !(lo < hi) {
            return Vec::new();
        }
        let mut dests: Vec<f64> = self
            .branches
            .iter()
            .filter_map(|b| match &b.branch.dest {
                Dest::At(p) if lo < p[0] && p[0] < hi => Some(p[0]),
                _ => None,
            })
            .collect();
        dests.sort_by(f64::total_cmp);
        let mut xs: Vec<f64> = (0..=1200).map(|k| lo + (hi - lo) * f64::from(k) / 1200.0).collect();
        // 行き先の近くは細かく
        let w = (hi - lo) / 40.0;
        for &x0 in &dests {
            for k in 1..=64 {
                let h = w * (f64::from(k) / 64.0).powi(2);
                xs.extend([x0 - h, x0 + h]);
            }
        }
        xs.retain(|x| (lo..=hi).contains(x) && !dests.contains(x));
        xs.sort_by(f64::total_cmp);
        xs.dedup();
        let ys = limit::program_samples(&self.body, &xs);
        let bound = 1e4 * size.max(1e-300);
        let mut out = Vec::with_capacity(3 * xs.len());
        let mut next = 0;
        for (&x, y) in xs.iter().zip(ys) {
            while next < dests.len() && dests[next] < x {
                out.extend([f32::NAN; 3]);
                next += 1;
            }
            out.extend(if y.is_finite() && y.abs() <= bound { [x as f32, y as f32, 0.0] } else { [f32::NAN; 3] });
        }
        out
    }

    /// 白丸: 1 変数は行き先ごとの (x₀, 値, 0)（左右で違えばそれぞれ）、2 変数の 3D は (p, 値)、2D・3 変数は点 p
    /// （2D は (p₁, p₂, 0)）。表示範囲 `lo`〜`hi` の外は描かない
    pub fn marks(&self, flat: bool, lo: [f64; 3], hi: [f64; 3]) -> Vec<f32> {
        let n = self.vars.len();
        let mut out: Vec<[f64; 3]> = Vec::new();
        if n == 1 {
            for ap in self.approaches() {
                if let (Dest::At(p), PathState::Value(v)) = (&self.branches[ap.branch].branch.dest, ap.state) {
                    if v.is_finite() {
                        out.push([p[0], v, 0.0]);
                    }
                }
            }
        } else {
            for b in &self.branches {
                let Dest::At(p) = &b.branch.dest else { continue };
                match (n, flat, &b.part) {
                    (2, false, Part::Multi(m)) => {
                        if let Verdict::LooksLike(v) = m.verdict {
                            out.push([p[0], p[1], v]);
                        }
                    }
                    (2, _, _) | (_, true, _) => out.push([p[0], p[1], 0.0]),
                    _ => out.push([p[0], p[1], p[2]]),
                }
            }
        }
        let axes = if flat { 2 } else { 3 };
        out.into_iter()
            .filter(|q| (0..axes).all(|i| (lo[i]..=hi[i]).contains(&q[i])))
            .flat_map(|q| q.map(|v| v as f32))
            .collect()
    }
}
