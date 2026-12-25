//! 続いた値の独立な乱数 2 つの量の平均・確率を、2 重積分で（文書 36 の RG9）: $P(X+Y\le1)$・$E[Z^2\mid Z^2+W^2<1]$・$E[\max(X,Y)]$。
//!
//! $\iint g(x,y)\,\mathbf 1_B(x,y)f_X(x)f_Y(y)\,dy\,dx$ を、内側は縦の線ごとに
//!
//! 1. 条件の境目・量の折れ目（$\max$・$\lvert\ \rvert$ など）の y を全部求める（[`Pair::roots`]。2 次までなら式で、ほかは点を並べて挟む）
//! 2. 条件を満たす区間だけを足す。量が y によらなければ累積の差（端まで正確）、よればガウスの公式
//!
//! 外側は、境目の並び方が変わる x（円の左右の端・2 つの曲線の交わる所）で区切る（[`Pair::splits`]）。区間の端を $\varphi(t)=t^3(10-15t+6t^2)$ で
//! なめらかにして（円の端の √ の形も）ガウスの公式を点の数を変えて 2 回当て、差が消えるまで分ける。差が残れば答えない（標本に任せる）。

use fieldnum::dist::Dist;

use super::expect::nodes;
use super::{cdf, events_of, law_of_node, num, rand_node, sub, table_of, tail, walk, when, Table, FROM_TABLE};
use crate::eval::{Params, Program};
use crate::functions::Func;
use crate::parser::{BinOp, Expr};

/// 答えに許す、相対の誤差の見積もり
const TOLERANCE: f64 = 1e-9;
/// 外側の区間を半分ずつに分ける深さ・分ける回数の目安（収束しない積分で、分け続けない）
const DEPTH: usize = 7;
const PARTS: usize = 150;

/// ガウス・ルジャンドルの点と重み（[0, 1]）
fn gauss(n: usize) -> Vec<(f64, f64)> {
    (0..n)
        .map(|k| {
            let mut x = (std::f64::consts::PI * (k as f64 + 0.75) / (n as f64 + 0.5)).cos();
            let mut slope = 1.0;
            for _ in 0..60 {
                let (mut p, mut q) = (1.0, 0.0);
                for j in 0..n {
                    let j = j as f64;
                    (p, q) = (((2.0 * j + 1.0) * x * p - j * q) / (j + 1.0), p);
                }
                slope = n as f64 * (x * p - q) / (x * x - 1.0);
                let step = p / slope;
                x -= step;
                if step.abs() < 1e-16 {
                    break;
                }
            }
            (0.5 * (1.0 - x), 1.0 / ((1.0 - x * x) * slope * slope))
        })
        .collect()
}

/// 標準正規分布の上の裾 $Q(u)$ を、丸めの桁まで: u ≥ 1 は連分数 $\varphi(u)/(u+\frac1{u+\frac2{u+\cdots}})$（`terms` 段）、下は erfc。
/// [`crate::special::erfc`] は u = 3.6 のあたりで相対 10⁻¹¹ ほどずれるので、そこには使わない
fn exact_tail(u: f64, terms: u32) -> f64 {
    if u >= 1.0 {
        fieldnum::dist::normal_density(u) / (1..=terms).rev().fold(u, |s, k| u + f64::from(k) / s)
    } else {
        0.5 * crate::special::erfc(num_complex::Complex64::new(u / std::f64::consts::SQRT_2, 0.0)).re
    }
}

/// 標準正規分布の上の裾 $Q(u)$（$0\le u\le38$）。$\frac18$ ごとの値の表から、テイラー展開（$Q'=-\varphi$、$\varphi$ の微分はエルミート多項式）で。
/// 積分の中で何十万回も使うので、[`crate::special::erfc`] を毎回は呼ばない
fn far(u: f64) -> f64 {
    thread_local! {
        static TABLE: Vec<f64> = (0..=304).map(|k| exact_tail(f64::from(k) / 8.0, 400)).collect();
    }
    let k = (u * 8.0).round().clamp(0.0, 304.0);
    let (at, h) = (k / 8.0, u - k / 8.0);
    let (mut sum, mut power) = (0.0, h);
    // (−1)ⁿHeₙ(at)·hⁿ⁺¹/(n + 1)!
    let (mut old, mut now, mut last) = (0.0, 1.0, f64::INFINITY);
    for n in 0..40 {
        let t = now * power;
        sum += t;
        // 0 になる項（at = 0 の奇数番目）だけでは止めない
        if t.abs().max(last) < 1e-18 * sum.abs() {
            break;
        }
        last = t.abs();
        let n = f64::from(n);
        (old, now) = (now, -(at * now + n * old));
        power *= h / (n + 2.0);
    }
    TABLE.with(|t| t[k as usize]) - fieldnum::dist::normal_density(at) * sum
}

/// 値のある範囲（外の確率は、足しても見えない大きさ）と、分ける点
fn reach(d: &Dist) -> Option<(f64, f64, Vec<f64>)> {
    let (mean, sd) = d.middle();
    if !(sd > 0.0 && sd.is_finite() && mean.is_finite()) {
        return None;
    }
    let (a, b) = d.support();
    let (lo, hi) = match *d {
        Dist::LogNormal { mean: m, var } => ((m - 38.0 * var.sqrt()).exp(), (m + 38.0 * var.sqrt()).exp()),
        Dist::Weibull { k, lambda } => (0.0, lambda * 740f64.powf(1.0 / k)),
        _ if d.heavy_tail() => (mean - 1e15 * sd, mean + 1e15 * sd),
        Dist::Normal { .. } => (mean - 38.0 * sd, mean + 38.0 * sd),
        _ => (mean - 800.0 * sd, mean + 800.0 * sd),
    };
    let (lo, hi) = (lo.max(a), hi.min(b));
    let mut cuts: Vec<f64> = [-24.0, -12.0, -8.0, -5.0, -3.0, -1.5, 0.0, 1.5, 3.0, 5.0, 8.0, 12.0, 24.0, 60.0, 200.0].iter().map(|k| mean + k * sd).collect();
    if d.heavy_tail() || matches!(d, Dist::LogNormal { .. }) {
        cuts.extend((1..=15).flat_map(|k| [-1.0, 1.0].map(|way| mean + way * sd * 10f64.powi(k))));
        cuts.extend((1..=8).map(|k| lo.max(0.0) + sd * 10f64.powi(-k)));
    }
    // 端で限りなく大きくなる密度（カイ二乗の自由度 1 など）は、端へ桁ごとに細かく
    let steep = [(lo, 1.0), (hi, -1.0)].map(|(end, way)| end.is_finite() && d.pdf(end + way * 1e-9 * sd) > 10.0 * d.pdf(end + way * 1e-3 * sd));
    for (on, end, way) in [(steep[0], lo, 1.0), (steep[1], hi, -1.0)] {
        if on {
            cuts.extend((1..=20).map(|k| end + way * sd * 10f64.powi(-k)));
        }
    }
    cuts.extend([lo, hi]);
    cuts.retain(|c| (lo..=hi).contains(c));
    cuts.sort_by(f64::total_cmp);
    cuts.dedup();
    Some((lo, hi, cuts))
}

struct Side {
    law: Dist,
    lo: f64,
    hi: f64,
    cuts: Vec<f64>,
}

/// 境目の 1 つ: 式（変数は x, y）と、条件（≥ 0 で成り立つ）か、量の折れ目だけか
struct Edge {
    prog: Program,
    condition: bool,
    /// 根を区切りに使うか（条件の式で、境目を [`borders`] の式に替えたものは使わない）
    cuts: bool,
    /// y の 2 次までの式と、もう分かっているか
    quadratic: bool,
}

pub(super) struct Pair {
    x: Side,
    y: Side,
    edges: Vec<Edge>,
    /// 量の因子（y によらないもの・よるもの）
    outer: Vec<Program>,
    inner: Vec<Program>,
    /// 境目を探す点の並べ方（少しずらした 2 通りの答えを比べる）
    shift: std::cell::Cell<f64>,
    below: Program,
    above: Program,
}

fn at(p: &Program, x: f64, y: f64) -> f64 {
    let mut out = [0.0];
    p.eval_batch_real(&[&[x], &[y]], &mut out);
    out[0]
}

/// 分数の式を 1 つの分数に（割る所の無い式なら、分母は無し）
fn ratio(e: &Expr) -> (Expr, Option<Expr>) {
    use super::{add, mul};
    let both = |a: Option<Expr>, b: Option<Expr>| match (a, b) {
        (Some(a), Some(b)) => Some(mul(a, b)),
        (a, b) => a.or(b),
    };
    let times = |e: Expr, d: &Option<Expr>| d.as_ref().map_or(e.clone(), |d| mul(e, d.clone()));
    match e {
        Expr::Neg(a) => {
            let (n, d) = ratio(a);
            (Expr::Neg(Box::new(n)), d)
        }
        Expr::Bin(op @ (BinOp::Add | BinOp::Sub), a, b) => {
            let ((n, d), (m, c)) = (ratio(a), ratio(b));
            let (l, r) = (times(n, &c), times(m, &d));
            (if *op == BinOp::Add { add(l, r) } else { sub(l, r) }, both(d, c))
        }
        Expr::Bin(BinOp::Mul, a, b) => {
            let ((n, d), (m, c)) = (ratio(a), ratio(b));
            (mul(n, m), both(d, c))
        }
        Expr::Bin(BinOp::Div, a, b) => {
            let ((n, d), (m, c)) = (ratio(a), ratio(b));
            (times(n, &c), Some(times(m, &d)))
        }
        e => (e.clone(), None),
    }
}

/// 条件の境目になりうる式: $\max(a,b)$・$\min(a,b)$ は a と b、$\lvert a\rvert$ は $\pm a$ に替えたものを全部、分数は分子と分母に分ける。
/// 区切りが増えるだけなら答えは変わらない（条件は、区切った間の点で調べ直す）ので、式で解ける形を多くする
fn borders(m: &Expr, params: &Params) -> Vec<Expr> {
    // $c+d\sqrt q=0$ の境目は $c^2=d^2q$（符号の合わない側は、間の点の条件で外れる）
    let root = |e: &Expr| -> Option<Expr> {
        let l = super::linear(e, params, &|n| matches!(n, Expr::Call(Func::Sqrt, _)))?;
        let [(Expr::Call(_, q), d)] = l.terms.as_slice() else { return None };
        let c = super::constant(&l.rest, params)?;
        Some(sub(num(c * c), super::mul(num(d * d), q[0].clone())))
    };
    fn branch(e: &Expr) -> Option<[Expr; 2]> {
        let mut found: Option<Expr> = None;
        walk(e, &mut |n| {
            if found.is_none() && matches!(n, Expr::Call(Func::Max | Func::Min | Func::Abs, _)) {
                found = Some(n.clone());
            }
            found.is_some()
        });
        let node = found?;
        let Expr::Call(f, a) = &node else { return None };
        let two = match (f, a.as_slice()) {
            (Func::Abs, [a]) => [a.clone(), Expr::Neg(Box::new(a.clone()))],
            (_, [a, b]) => [a.clone(), b.clone()],
            _ => return None,
        };
        Some(two.map(|r| e.rewrite(&|n: &Expr| (*n == node).then(|| r.clone()))))
    }
    let mut todo = vec![m.clone()];
    let mut out = Vec::new();
    while let Some(e) = todo.pop() {
        match branch(&e) {
            Some(two) if todo.len() + out.len() < 12 => todo.extend(two),
            _ => {
                let (n, d) = ratio(&root(&e).unwrap_or(e));
                out.push(n);
                out.extend(d);
            }
        }
    }
    out
}

/// 積を因子に
fn flat(e: &Expr, out: &mut Vec<Expr>) {
    match e {
        Expr::Bin(BinOp::Mul, a, b) => {
            flat(a, out);
            flat(b, out);
        }
        e => out.push(e.clone()),
    }
}

/// 量の折れ目・値の無くなる所の式（≧ 0 の側が変わる所）。段のある関数があれば None
fn folds(e: &Expr) -> Option<Vec<Expr>> {
    let mut out = Vec::new();
    let mut steps = false;
    walk(e, &mut |n| {
        match n {
            Expr::Call(Func::Piece, args) => {
                if let Some(Expr::Num(k)) = args.first() {
                    out.extend(args.iter().skip(2).take(*k as usize).cloned());
                }
                // 入れ子の場合分けの式も見る
            }
            Expr::Call(Func::Abs | Func::Sign | Func::Heaviside | Func::Sqrt | Func::Ln, a) => out.extend(a.first().cloned()),
            Expr::Call(Func::Max | Func::Min, a) => out.extend((0..a.len()).flat_map(|j| (0..j).map(move |k| (j, k))).map(|(j, k)| sub(a[j].clone(), a[k].clone()))),
            Expr::Call(Func::Floor | Func::Ceil | Func::Round | Func::Mod | Func::RandAt, _) => steps = true,
            Expr::Bin(BinOp::Div, _, b) => out.push((**b).clone()),
            _ => {}
        }
        steps
    });
    out.retain(|e| !matches!(e, Expr::Num(_)));
    (!steps).then_some(out)
}

impl Pair {
    /// 節 2 つと、因子の並び（節はまだ式の中）。受けられない形なら None
    pub(super) fn new(names: [&Expr; 2], parts: &[Expr], params: &Params) -> Option<Pair> {
        let side = |n: &Expr| -> Option<Side> {
            let (law, _) = law_of_node(n)?;
            let (lo, hi, cuts) = reach(&law)?;
            Some(Side { law, lo, hi, cuts })
        };
        let (x, y) = (side(names[0])?, side(names[1])?);
        let mut all = Vec::new();
        parts.iter().for_each(|p| flat(p, &mut all));
        let vars = ["#px", "#py"];
        let open = |e: &Expr| e.rewrite(&|n: &Expr| names.iter().position(|m| *m == n).map(|k| Expr::Var(vars[k].into())));
        let compile = |e: &Expr| -> Option<Program> {
            let p = Program::compile_with(&open(e), &vars, params).ok()?;
            crate::expand::note_params(p.used_params());
            Some(p)
        };
        let (mut edges, mut outer, mut inner) = (Vec::new(), Vec::new(), Vec::new());
        let mut add = |e: &Expr, condition: bool, cuts: bool| -> Option<()> {
            let e = open(e);
            if condition || e.uses_var(vars[1]) || e.uses_var(vars[0]) {
                let prog = compile(&e)?;
                edges.push(Edge { prog, condition, cuts, quadratic: false });
            }
            Some(())
        };
        for p in &all {
            match events_of(p) {
                Some(margins) => {
                    for (m, _) in &margins {
                        folds(&open(m))?.iter().try_for_each(|f| add(f, false, true))?;
                        borders(m, params).iter().try_for_each(|b| add(b, false, true))?;
                        add(m, true, false)?;
                    }
                }
                None => {
                    folds(&open(p))?.iter().try_for_each(|f| add(f, false, true))?;
                    let used = nodes(p)?;
                    if used.contains(names[1]) { inner.push(compile(p)?) } else { outer.push(compile(p)?) }
                }
            }
        }
        // 裾の重い分布の、量の平均（有限でないことがある）は、この道では求めない
        if (x.law.heavy_tail() || y.law.heavy_tail()) && !(inner.is_empty() && outer.is_empty()) {
            return None;
        }
        let v = "#v";
        let one = |e: Expr| Program::compile_with(&e, &[v], params).ok();
        let below = one(cdf(names[1], Expr::Var(v.into()), false)?)?;
        let above = one(tail(names[1], Expr::Var(v.into()), true)?)?;
        let mut out = Pair { x, y, edges, outer, inner, shift: std::cell::Cell::new(0.0), below, above };
        for k in 0..out.edges.len() {
            out.edges[k].quadratic = out.is_quadratic(k);
        }
        Some(out)
    }

    /// 境目 `k` が、どの x でも y の 2 次までの式か（いくつかの x と y で、3 点から決めた 2 次式と比べる）
    fn is_quadratic(&self, k: usize) -> bool {
        let (m, s) = self.y.law.middle();
        let (p, r) = self.x.law.middle();
        [-1.3, 0.21, 1.7].iter().all(|u| {
            let x = (p + u * r).clamp(self.x.lo, self.x.hi);
            let f = |t: f64| at(&self.edges[k].prog, x, m + t * s);
            let (c, a, b) = (f(0.0), 0.5 * (f(1.0) + f(-1.0)) - f(0.0), 0.5 * (f(1.0) - f(-1.0)));
            [2.3f64, -3.7, 0.41, 11.0].iter().all(|t| {
                let (want, size) = (f(*t), c.abs() + (b * t).abs() + (a * t * t).abs());
                want.is_finite() && (a * t * t + b * t + c - want).abs() <= 1e-10 * size.max(1e-300)
            })
        })
    }

    /// 縦の線 x の上の、境目 `k` の y
    fn roots(&self, k: usize, x: f64, out: &mut Vec<(f64, usize)>) {
        let p = &self.edges[k].prog;
        let (m, s) = self.y.law.middle();
        let mut push = |y: f64| {
            if y > self.y.lo && y < self.y.hi {
                out.push((y, k));
            }
        };
        if self.edges[k].quadratic {
            let mut v = [0.0; 3];
            p.eval_batch_real(&[&[x; 3], &[m - s, m, m + s]], &mut v);
            let (a, b, c) = (0.5 * (v[2] + v[0]) - v[1], 0.5 * (v[2] - v[0]), v[1]);
            let size = v[0].abs().max(v[1].abs()).max(v[2].abs());
            if a.abs() <= 1e-13 * size {
                if b.abs() > 1e-13 * size {
                    push(m - s * c / b);
                }
                return;
            }
            let d = b * b - 4.0 * a * c;
            if d > 0.0 {
                // 桁の落ちない根の公式
                let q = -0.5 * (b + d.sqrt().copysign(b));
                push(m + s * q / a);
                if q != 0.0 {
                    push(m + s * c / q);
                }
            }
            return;
        }
        // 点を並べて、符号の変わる所を挟む
        let ys: Vec<f64> = (0..=96).map(|j| m + s * (0.13 * (f64::from(j - 48) + self.shift.get())).sinh() * 1.5).filter(|y| *y > self.y.lo && *y < self.y.hi).collect();
        let ys: Vec<f64> = [self.y.lo].into_iter().chain(ys).chain([self.y.hi]).collect();
        let mut v = vec![0.0; ys.len()];
        p.eval_batch_real(&[&vec![x; ys.len()], &ys], &mut v);
        let side = |v: f64| v >= 0.0;
        for j in 1..ys.len() {
            if side(v[j]) == side(v[j - 1]) {
                continue;
            }
            // 割線と二分を混ぜて挟む（値の無い端では二分だけ）
            let (mut a, mut b, mut fa, mut fb) = (ys[j - 1], ys[j], v[j - 1], v[j]);
            for round in 0..120 {
                if b - a <= 4.0 * f64::EPSILON * (a.abs() + b.abs()).max(1e-6 * s) {
                    break;
                }
                let line = a - fa * (b - a) / (fb - fa);
                let c = if round % 4 != 3 && line.is_finite() && line > a && line < b { line } else { 0.5 * (a + b) };
                let f = at(p, x, c);
                if side(f) == side(v[j - 1]) {
                    (a, fa, fb) = (c, f, 0.5 * fb);
                } else {
                    (b, fb, fa) = (c, f, 0.5 * fa);
                }
            }
            push(0.5 * (a + b));
        }
    }

    fn lines(&self, x: f64) -> Vec<(f64, usize)> {
        let mut r = Vec::new();
        (0..self.edges.len()).filter(|&k| self.edges[k].cuts).for_each(|k| self.roots(k, x, &mut r));
        r.sort_by(|a, b| a.0.total_cmp(&b.0));
        r
    }

    /// y が a と b の間の確率
    fn mass(&self, a: f64, b: f64) -> f64 {
        if let Dist::Normal { mean, var } = self.y.law {
            let (a, b) = ((a - mean) / var.sqrt(), (b - mean) / var.sqrt());
            let q = |u: f64| if u >= 38.0 { 0.0 } else { far(u) };
            return if a >= 0.0 {
                q(a) - q(b)
            } else if b <= 0.0 {
                q(-b) - q(-a)
            } else {
                1.0 - q(-a) - q(b)
            };
        }
        let one = |p: &Program, v: f64| {
            let mut out = [0.0];
            p.eval_batch_real(&[&[v]], &mut out);
            out[0]
        };
        let (a, b) = (if a <= self.y.lo { f64::NEG_INFINITY } else { a }, if b >= self.y.hi { f64::INFINITY } else { b });
        let low = |v: f64| if v == f64::NEG_INFINITY { 0.0 } else if v == f64::INFINITY { 1.0 } else { one(&self.below, v) };
        let high = |v: f64| if v == f64::NEG_INFINITY { 1.0 } else if v == f64::INFINITY { 0.0 } else { one(&self.above, v) };
        if a > self.y.law.middle().0 { high(a) - high(b) } else { low(b) - low(a) }
    }

    /// 縦の線の上の積分
    fn slice(&self, x: f64, rule: &[(f64, f64)]) -> f64 {
        let factor: f64 = self.outer.iter().map(|p| at(p, x, self.y.law.middle().0)).product();
        if factor == 0.0 {
            return 0.0;
        }
        let r = self.lines(x);
        let ends: Vec<f64> = [self.y.lo].into_iter().chain(r.iter().map(|r| r.0)).chain([self.y.hi]).collect();
        let mut sum = 0.0;
        for w in ends.windows(2) {
            let (a, b) = (w[0], w[1]);
            if b <= a {
                continue;
            }
            let mid = if b - a > 1e3 * self.y.law.middle().1 { self.y.law.middle().0.clamp(a + 1e-3 * (b - a).min(1.0), b) } else { 0.5 * (a + b) };
            let mid = if mid > a && mid < b { mid } else { 0.5 * (a + b) };
            if self.edges.iter().any(|e| e.condition && !(at(&e.prog, x, mid) >= 0.0)) {
                continue;
            }
            if self.inner.is_empty() {
                sum += self.mass(a, b);
                continue;
            }
            let cuts: Vec<f64> = [a].into_iter().chain(self.y.cuts.iter().copied().filter(|c| *c > a && *c < b)).chain([b]).collect();
            for c in cuts.windows(2) {
                let ys: Vec<f64> = rule.iter().map(|(t, _)| c[0] + (c[1] - c[0]) * soft(*t).0).collect();
                let density: Vec<f64> = ys.iter().map(|y| self.y.law.pdf(*y)).collect();
                if density.iter().all(|d| *d == 0.0) {
                    continue;
                }
                let mut value = vec![1.0; ys.len()];
                let mut v = vec![0.0; ys.len()];
                for p in &self.inner {
                    p.eval_batch_real(&[&vec![x; ys.len()], &ys], &mut v);
                    value.iter_mut().zip(&v).for_each(|(o, v)| *o *= v);
                }
                sum += rule.iter().zip(&density).zip(&value).filter(|t| *t.0 .1 > 0.0).map(|(((t, w), d), v)| w * soft(*t).1 * d * v).sum::<f64>() * (c[1] - c[0]);
            }
        }
        sum * factor
    }

    /// 境目の並び方（どの式の根が、下から何番目か）
    fn signature(&self, x: f64) -> Vec<usize> {
        self.lines(x).into_iter().map(|r| r.1).collect()
    }

    /// 外側を分ける x
    fn splits(&self, fine: usize, halves: usize) -> Vec<f64> {
        let mut xs = Vec::new();
        for w in self.x.cuts.windows(2) {
            xs.extend((0..fine).map(|k| w[0] + (w[1] - w[0]) * (k as f64 + 0.5) / fine as f64));
        }
        let kinds: Vec<Vec<usize>> = xs.iter().map(|x| self.signature(*x)).collect();
        let mut out = self.x.cuts.clone();
        for j in 1..xs.len() {
            // 間に 2 つ以上の変わり目があれば、分けて探す
            let mut todo = vec![(xs[j - 1], kinds[j - 1].clone(), xs[j], kinds[j].clone())];
            while let Some((mut a, ka, mut b, kb)) = todo.pop() {
                if ka == kb || out.len() > 400 {
                    continue;
                }
                for _ in 0..halves {
                    let c = 0.5 * (a + b);
                    let k = self.signature(c);
                    if k == ka {
                        a = c;
                    } else {
                        if k != kb && b - a > 1e-9 * (xs[j] - xs[j - 1]) {
                            todo.push((c, k, b, kb.clone()));
                            todo.push((a, ka.clone(), c, self.signature(c)));
                            a = f64::NAN;
                            break;
                        }
                        b = c;
                    }
                }
                if a.is_finite() {
                    out.push(0.5 * (a + b));
                }
            }
        }
        out.sort_by(f64::total_cmp);
        let sd = self.x.law.middle().1;
        out.dedup_by(|b, a| *b - *a <= 1e-13 * (a.abs() + sd));
        out
    }

    /// 積分の値。式で解けない境目があれば、探す点をずらしても同じ値になるときだけ（狭い所の見落としを答えにしない）
    pub(super) fn checked(&self) -> Option<f64> {
        let v = self.total(false)?;
        if self.edges.iter().all(|e| !e.cuts || e.quadratic) {
            return Some(v);
        }
        self.shift.set(0.37);
        let w = self.total(false);
        self.shift.set(0.0);
        w.filter(|w| (v - w).abs() <= 1e-7 * v.abs().max(1e-3)).map(|_| v)
    }

    /// 積分の値。`rough` なら、絵に使う粗い値（誤差は $10^{-6}$ ほど）
    pub(super) fn total(&self, rough: bool) -> Option<f64> {
        let (small, large) = if rough { (gauss(8), gauss(12)) } else { (gauss(16), gauss(28)) };
        let ends = if rough { self.splits(4, 24) } else { self.splits(16, 55) };
        let panel = |a: f64, b: f64, outer: &[(f64, f64)]| -> f64 {
            outer
                .iter()
                .map(|(t, w)| {
                    let (u, du) = soft(*t);
                    let x = a + (b - a) * u;
                    let d = self.x.law.pdf(x);
                    if d > 0.0 { w * du * d * self.slice(x, &large) } else { 0.0 }
                })
                .sum::<f64>()
                * (b - a)
        };
        if rough {
            let sum: f64 = ends.windows(2).map(|w| panel(w[0], w[1], &large)).sum();
            return sum.is_finite().then_some(sum);
        }
        let mut todo: Vec<(f64, f64, f64, f64, usize)> = Vec::new();
        for w in ends.windows(2) {
            let (p, q) = (panel(w[0], w[1], &small), panel(w[0], w[1], &large));
            if !(p.is_finite() && q.is_finite()) {
                return None;
            }
            todo.push((w[0], w[1], q, (p - q).abs(), 0));
        }
        let size: f64 = todo.iter().map(|t| t.2.abs()).sum();
        // 初めから大きく食い違う積分は、有限でないか、この公式に合わない
        if todo.iter().map(|t| t.3).sum::<f64>() > 0.02 * size {
            return None;
        }
        let goal = TOLERANCE * size / todo.len() as f64;
        let (mut sum, mut error, mut parts) = (0.0, 0.0, 0);
        while let Some((a, b, v, e, depth)) = todo.pop() {
            if e <= goal || depth >= DEPTH {
                sum += v;
                error += e;
                continue;
            }
            parts += 1;
            if parts > PARTS {
                return None;
            }
            let c = 0.5 * (a + b);
            for (a, b) in [(a, c), (c, b)] {
                let (p, q) = (panel(a, b, &small), panel(a, b, &large));
                if !(p.is_finite() && q.is_finite()) {
                    return None;
                }
                todo.push((a, b, q, (p - q).abs(), depth + 1));
            }
        }
        if size == 0.0 {
            return Some(0.0);
        }
        (error <= 30.0 * TOLERANCE * size).then(|| if sum.abs() <= 1e-12 * size { 0.0 } else { sum })
    }
}

/// 端で傾きが 0 の置き換えと、その傾き
fn soft(t: f64) -> (f64, f64) {
    (t * t * t * (10.0 - 15.0 * t + 6.0 * t * t), 30.0 * t * t * (1.0 - t) * (1.0 - t))
}

// ---------------------------------------------------------------------------
// 2 つの乱数の量 S = g(X, Y) の分布
// ---------------------------------------------------------------------------

/// 量 $S=g(X,Y)$ の累積と密度を、点の表にしたもの（間はなめらかにつなぐ）。累積は 2 重積分 $P(g(X,Y)\le s)$、密度はその差
pub(in crate::views) struct Curve {
    xs: Vec<f64>,
    below: Vec<f64>,
    slopes: Vec<f64>,
    density: Vec<f64>,
    pub(super) mean: f64,
    pub(super) var: f64,
}

/// 表の点の数（標本の順位で取る分・外側へ延ばす分）
const RANKS: usize = 72;
const BEYOND: usize = 10;

impl Curve {
    fn at(&self, x: f64, of: &[f64], slopes: Option<&[f64]>) -> f64 {
        let n = self.xs.len();
        let k = self.xs.partition_point(|v| *v <= x).clamp(1, n - 1);
        let (a, b) = (self.xs[k - 1], self.xs[k]);
        let (h, t) = (b - a, ((x - a) / (b - a)).clamp(0.0, 1.0));
        match slopes {
            None => of[k - 1] + (of[k] - of[k - 1]) * t,
            Some(m) => {
                let (u, w) = (t * t * (3.0 - 2.0 * t), t * (1.0 - t));
                of[k - 1] * (1.0 - u) + of[k] * u + h * w * (m[k - 1] * (1.0 - t) - m[k] * t)
            }
        }
    }

    /// $P(S\le s)$
    pub(in crate::views) fn cdf(&self, s: f64) -> f64 {
        if s < self.xs[0] {
            0.0
        } else if s >= self.xs[self.xs.len() - 1] {
            1.0
        } else {
            self.at(s, &self.below, Some(&self.slopes)).clamp(0.0, 1.0)
        }
    }

    pub(in crate::views) fn pdf(&self, s: f64) -> f64 {
        if s < self.xs[0] || s > self.xs[self.xs.len() - 1] { 0.0 } else { self.at(s, &self.density, None) }
    }
}

/// 続いた値の乱数がちょうど 2 つの量 `e` の分布の節（累積・密度の式が、名前のある分布と同じに読む）。`sorted` は標本（表の点を取る所）
pub(super) fn law(e: &Expr, sorted: &[f64], params: &Params) -> Option<Expr> {
    let own = nodes(e)?;
    let [a, b] = own.as_slice() else { return None };
    if [a, b].iter().any(|n| law_of_node(n).is_none_or(|(d, _)| d.discrete())) || sorted.len() < 50 {
        return None;
    }
    let (lo, hi) = (sorted[0], sorted[sorted.len() - 1]);
    let spread = sorted[sorted.len() * 9 / 10] - sorted[sorted.len() / 10];
    if !(spread > 0.0 && spread.is_finite()) {
        return None;
    }
    let below = |s: f64| -> Option<f64> { Pair::new([a, b], &[when(sub(num(s), e.clone()), num(1.0), num(0.0))], params)?.total(true) };
    // 値が決まった点に重さのある量（max(X, 0) など）は、密度が無いので受けない。初めに 1 点で受けられる形かも見る
    let middle = sorted[sorted.len() / 2];
    if !(below(middle)? - 0.5).abs().lt(&0.2) {
        return None;
    }
    let key = crate::timing::digest(&[&"pair law", &super::print_of(&[e], params), &sorted.len(), &lo.to_bits(), &hi.to_bits()]);
    let id = table_of(&key, || {
        let mut xs: Vec<f64> = (0..=RANKS).map(|k| sorted[(k * (sorted.len() - 1)) / RANKS]).collect();
        xs.extend((-3..=33).map(|k| lo + (hi - lo) * f64::from(k) / 30.0));
        for (end, way) in [(lo, -1.0), (hi, 1.0)] {
            xs.extend((1..=BEYOND).map(|k| end + way * spread * 0.05 * 1.8f64.powi(k as i32)));
        }
        // 端が決まっている量（一様分布の和など）は、端そのものも
        xs.sort_by(f64::total_cmp);
        xs.dedup_by(|b, a| *b - *a <= 1e-3 * spread);
        let h = 5e-4 * spread;
        // 値の範囲の端（一様分布の和の 0 と 2 など）があれば、そこも点に
        for (from, out, way) in [(lo, xs[0], 0.0), (hi, xs[xs.len() - 1], 1.0)] {
            let gone = |x: f64| below(x).map(|p: f64| (p - way).abs() <= 1e-12);
            let (mut a, mut b) = (from, out);
            if gone(b) != Some(true) || gone(a) != Some(false) {
                continue;
            }
            for _ in 0..18 {
                let c = 0.5 * (a + b);
                if gone(c) == Some(true) { b = c } else { a = c }
            }
            xs.push(b);
        }
        xs.sort_by(f64::total_cmp);
        let mut rows = Vec::new();
        for x in xs {
            let (p, q) = (below(x - h), below(x + h));
            let (Some(p), Some(q)) = (p, q) else { return Err("積分できません".into()) };
            rows.push((x, 0.5 * (p + q), ((q - p) / (2.0 * h)).max(0.0)));
        }
        // 標本と食い違う表は使わない
        let far = rows.iter().map(|r| (r.1 - super::share_below(sorted, r.0, false)).abs()).fold(0.0, f64::max);
        if far > 3.0 / (sorted.len() as f64).sqrt() {
            return Err("標本と合いません".into());
        }
        // 確率がもう動かない外側の点は、1 つだけ残す
        let first = rows.iter().rposition(|r| r.1 <= 1e-9).unwrap_or(0);
        let last = rows.iter().position(|r| r.1 >= 1.0 - 1e-9).unwrap_or(rows.len() - 1);
        let rows = &rows[first.min(last)..=last.max(first)];
        if rows.len() < 8 {
            return Err("点が足りません".into());
        }
        let below: Vec<f64> = rows.iter().map(|r| r.1).collect();
        let xs: Vec<f64> = rows.iter().map(|r| r.0).collect();
        // 増える列をはみ出さない傾き（フリッチュ・カールソン）
        let step: Vec<f64> = (1..xs.len()).map(|k| (below[k] - below[k - 1]) / (xs[k] - xs[k - 1])).collect();
        let slopes = (0..xs.len())
            .map(|k| {
                let (l, r) = (step[k.saturating_sub(1)], step[k.min(step.len() - 1)]);
                rows[k].2.min(3.0 * l.min(r)).max(0.0)
            })
            .collect();
        let moment = |square: bool| super::moments::fixed(e, square, params).unwrap_or(f64::NAN);
        Ok(Table::Curve(Curve { density: rows.iter().map(|r| r.2).collect(), xs, below, slopes, mean: moment(false), var: moment(true) }))
    })
    .ok()?;
    Some(rand_node(vec![num(FROM_TABLE as f64), num(id as f64), num(0.0), num(0.0), num(0.0), num(0.0), Expr::Var(super::SAMPLE.into())]))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 表とテイラー展開の裾が、点ごとの連分数（段を増やしたもの）・erfc と合う
    #[test]
    fn the_fast_tail_matches() {
        for k in 0..=3700 {
            let u = f64::from(k) * 0.01003;
            let want = exact_tail(u, 3000);
            assert!((far(u) - want).abs() <= 1e-12 * want, "{u}: {} ≠ {want}", far(u));
        }
        // 表の外の値: Q(1) = 0.15865525393145705…、Q(3) = 0.0013498980316300945…
        assert!((far(1.0) / 0.158_655_253_931_457_05 - 1.0).abs() < 1e-14 && (far(3.0) / 0.001_349_898_031_630_094_5 - 1.0).abs() < 1e-14);
    }

    #[test]
    fn the_rule_is_exact_for_polynomials() {
        for n in [8, 12, 16, 28] {
            let r = gauss(n);
            for k in 0..2 * n {
                let v: f64 = r.iter().map(|(t, w)| w * t.powi(k as i32)).sum();
                assert!((v - 1.0 / (k as f64 + 1.0)).abs() < 1e-14, "{n} 点・{k} 次: {v}");
            }
        }
    }
}
