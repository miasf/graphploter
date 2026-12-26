//! 等式で書いた曲面 $\{F=0\}$ の上で、被積分関数が限りなく大きくなる面積分（文書 44）: $\iint_{x^2+y^2+z^2=1}\frac1z\,dS$ は発散、
//! $\frac1{\sqrt{|z|}}$ は $8\pi$。求積（[`crate::implicit`]）は、点が特異点に乗ると NaN、乗らないと意味の無い数を返すので、足す前にここで見分ける。
//!
//! 1. 被積分関数の分母・負のべき・ln の中身から、0 になると値の無くなる式 $b$ を集める（[`bases`]）
//! 2. $F=0,\ b=0$ の点を、求積の点から始めるニュートン法で探す（[`Surface::meet`]）。1 つも無ければ、今までの道のまま
//! 3. 見つけた点 $p$ のまわりの曲面の上で、$b=0$ が $p$ を通る**曲線**か**孤立した点**かと、$\lvert g\rvert\sim\rho^{-\alpha}$ の $\alpha$ を測る（$\rho$ は離れた距離）。
//!    曲面の面積は、曲線のまわりで $d\rho$、点のまわりで $\rho\,d\rho$ なので、収束するのは $\alpha<1$（曲線）・$\alpha<2$（点）のときだけ。
//!    符号の違う両側を打ち消させた値（$\frac1z$ の 0）は、積分の値ではない
//! 4. 収束するなら、球面・楕円面で $b=0$ が平面との交わりか、向かい合う点のときは、その向きを軸にした緯度と経度で計算する
//!    （球面の帯の面積は高さだけで決まる）。ほかの曲面では、値を確かめられないと断る
//!
//! 1 次式に解ける曲面 $z=x^2+y^2$ は、解いた式の 2 重積分で計算するので、発散だけをここで見る（[`Expander::surface_diverges`]）

use super::*;
use crate::eval::{as_real, Program};
use crate::functions::Func;
use crate::implicit::Manifold;

type P3 = [f64; 3];

/// 被積分関数を 1 つの数にするときの、法線の掛け方
#[derive(Clone, Copy)]
pub(super) enum Weight {
    /// 面積 $dS$
    Area,
    /// 場と単位法線の内積
    Flux,
    /// 法線の成分 1 つ（$dx\,dy$ など）
    Part(usize, f64),
}

fn dot(a: P3, b: P3) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

fn along(p: P3, d: P3, t: f64) -> P3 {
    [p[0] + t * d[0], p[1] + t * d[1], p[2] + t * d[2]]
}

fn cross(a: P3, b: P3) -> P3 {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}

fn unit(a: P3) -> Option<P3> {
    let n = dot(a, a).sqrt();
    (n.is_finite() && n > 1e-150).then(|| a.map(|c| c / n))
}

fn at(p: &Program, u: P3) -> f64 {
    let mut out = [num_complex::Complex64::default()];
    let cols = [[u[0]], [u[1]], [u[2]]];
    p.eval_batch(&[&cols[0], &cols[1], &cols[2]], &mut out);
    as_real(out[0])
}

/// 0 になると値の無くなる式: 分母・負のべきの底・ln の中身（積・べき・絶対値・平方根は、中の式に）
fn bases(e: &Expr, names: &[String], out: &mut Vec<Expr>) {
    fn zero_of(d: &Expr, names: &[String], out: &mut Vec<Expr>) {
        if !names.iter().any(|v| d.uses_var(v)) {
            return;
        }
        match d {
            Expr::Neg(a) => zero_of(a, names, out),
            Expr::Bin(BinOp::Mul, a, b) => {
                zero_of(a, names, out);
                zero_of(b, names, out);
            }
            Expr::Bin(BinOp::Div, a, _) => zero_of(a, names, out),
            Expr::Bin(BinOp::Pow, a, k) if !names.iter().any(|v| k.uses_var(v)) => zero_of(a, names, out),
            Expr::Call(Func::Abs | Func::Sqrt, a) if a.len() == 1 => zero_of(&a[0], names, out),
            d => {
                if !out.contains(d) {
                    out.push(d.clone());
                }
            }
        }
    }
    match e {
        Expr::Neg(a) => bases(a, names, out),
        Expr::Bin(op, a, b) => {
            bases(a, names, out);
            bases(b, names, out);
            match op {
                BinOp::Div => zero_of(b, names, out),
                BinOp::Pow if matches!(crate::discrete::literal(b), Some(k) if k < 0.0) => zero_of(a, names, out),
                _ => {}
            }
        }
        Expr::Call(f, a) => {
            a.iter().for_each(|x| bases(x, names, out));
            if let (Func::Ln, [x]) = (f, a.as_slice()) {
                zero_of(x, names, out);
            }
        }
        _ => {}
    }
}

struct Surface<'a> {
    m: &'a Manifold,
    /// 場の成分
    fields: &'a [Program],
    weight: Weight,
    /// 曲面の大きさの目安
    size: f64,
}

/// 特異点のまわりの様子
struct Local {
    curve: bool,
    alpha: f64,
    /// $g\rho^{k}$（$k$ は境目の 1・2）が一定の値に近づく
    steady: bool,
}

impl Surface<'_> {
    fn grad(&self, u: P3) -> P3 {
        [0, 1, 2].map(|k| at(&self.m.grads[0][k], u))
    }

    fn inside(&self, u: P3) -> bool {
        self.m.ineqs.iter().all(|g| at(g, u) >= -1e-9 * self.size)
    }

    /// 曲面の上へ戻す
    fn onto(&self, mut u: P3) -> Option<P3> {
        for _ in 0..12 {
            let (f, g) = (at(&self.m.eqs[0], u), self.grad(u));
            let n = dot(g, g);
            if !f.is_finite() || !(n > 0.0) {
                return None;
            }
            u = along(u, g, -f / n);
            if (f / n.sqrt()).abs() <= 1e-15 * self.size {
                break;
            }
        }
        Some(u)
    }

    /// 被積分関数（面積に掛ける数）
    fn value(&self, u: P3) -> f64 {
        let n = || unit(self.grad(u)).unwrap_or([f64::NAN; 3]);
        match self.weight {
            Weight::Area => at(&self.fields[0], u),
            Weight::Part(k, s) => at(&self.fields[0], u) * n()[k] * s,
            Weight::Flux => {
                let n = n();
                (0..3).map(|k| at(&self.fields[k], u) * n[k]).sum()
            }
        }
    }

    /// 点 `u` から始めて、$F=0,\ b=0$ の点へ（最小の長さの歩みのニュートン法。接しているときは半分ずつ近づく）
    fn meet(&self, b: &Program, db: &[Program; 3], mut u: P3) -> Option<P3> {
        for _ in 0..90 {
            let (f, v) = (at(&self.m.eqs[0], u), at(b, u));
            let (g, h) = (self.grad(u), [0, 1, 2].map(|k| at(&db[k], u)));
            let (gg, gh, hh) = (dot(g, g), dot(g, h), dot(h, h));
            let det = gg * hh - gh * gh;
            if !(f.is_finite() && v.is_finite() && det.is_finite()) {
                return None;
            }
            if v == 0.0 && (f / gg.sqrt()).abs() <= 1e-14 * self.size {
                return Some(u);
            }
            if det <= 1e-28 * gg * hh || hh == 0.0 {
                break;
            }
            let (p, q) = ((hh * f - gh * v) / det, (gg * v - gh * f) / det);
            let step = [0, 1, 2].map(|k| -(p * g[k] + q * h[k]));
            // 遠くへ飛ばない
            let len = dot(step, step).sqrt();
            u = along(u, step, if len > 0.5 * self.size { 0.5 * self.size / len } else { 1.0 });
            if len <= 1e-16 * self.size {
                break;
            }
        }
        let h = [0, 1, 2].map(|k| at(&db[k], u));
        let reach = dot(h, h).sqrt() * self.size;
        let on = (at(&self.m.eqs[0], u) / dot(self.grad(u), self.grad(u)).sqrt()).abs() <= 1e-9 * self.size;
        (on && at(b, u).abs() <= 1e-11 * reach.max(f64::MIN_POSITIVE)).then_some(u)
    }

    /// 点 `p`（$b=0$）のまわり
    fn local(&self, b: &Program, p: P3) -> Option<Local> {
        const TURN: usize = 32;
        let n = unit(self.grad(p))?;
        let e = unit(cross(n, if n[0].abs() < 0.8 { [1.0, 0.0, 0.0] } else { [0.0, 1.0, 0.0] }))?;
        let f = cross(n, e);
        let ring = |r: f64| -> Option<Vec<P3>> {
            (0..TURN)
                .map(|j| {
                    // 座標の軸の向きにぴったり重ならないように、少しずらす
                    let (s, c) = (std::f64::consts::TAU * (j as f64 + 0.31) / TURN as f64).sin_cos();
                    self.onto(along(along(p, e, r * c), f, r * s))
                })
                .collect()
        };
        let radius = |k: i32| 1e-2 * self.size * 0.5f64.powi(k);
        let values: Vec<f64> = ring(radius(5))?.iter().map(|u| at(b, *u)).collect();
        let most = values.iter().fold(0.0f64, |m, v| m.max(v.abs()));
        let least = values.iter().fold(f64::INFINITY, |m, v| m.min(v.abs()));
        let curve = values.iter().any(|v| *v > 0.0) && values.iter().any(|v| *v < 0.0) || least < 1e-3 * most;
        // |b| のいちばん大きい向きへ離れる（曲線なら、曲線に垂直な向き）
        let j = (0..TURN).filter(|j| self.inside(ring(radius(5)).map_or(p, |r| r[*j]))).max_by(|a, b| values[*a].abs().total_cmp(&values[*b].abs()))?;
        let sizes: Vec<f64> = (0..=9)
            .map(|k| {
                let r = ring(radius(k))?;
                if curve { Some(self.value(r[j]).abs()) } else { Some(r.iter().map(|u| self.value(*u).abs()).filter(|v| v.is_finite()).fold(0.0, f64::max)) }
            })
            .collect::<Option<_>>()?;
        if !sizes.iter().all(|v| v.is_finite()) {
            return None;
        }
        if sizes[9] == 0.0 {
            return Some(Local { curve, alpha: 0.0, steady: false });
        }
        let alpha = (sizes[9] / sizes[6]).log2() / 3.0;
        let edge = if curve { 1.0 } else { 2.0 };
        let scaled = |k: usize| sizes[k] * radius(k as i32).powf(edge);
        let steady = (scaled(9) / scaled(5) - 1.0).abs() < 1e-2 && (scaled(9) / scaled(7) - 1.0).abs() < 4e-3;
        Some(Local { curve, alpha, steady })
    }

    /// 2 次の等式が球面・楕円面なら、中心 $m$ と、単位球面から写す行列 $M$（$x=m+Mw$。列ごと）
    fn ellipsoid(&self) -> Option<(P3, [P3; 3])> {
        if !self.m.ineqs.is_empty() || self.m.known.iter().any(|k| k.0.is_some() || k.1.is_some()) {
            return None;
        }
        let f = |u: P3| at(&self.m.eqs[0], u);
        let axis = |k: usize, s: f64| { let mut u = [0.0; 3]; u[k] = s; u };
        let d = f([0.0; 3]);
        let (mut q, mut c) = ([[0.0; 3]; 3], [0.0; 3]);
        for k in 0..3 {
            let (a, b) = (f(axis(k, 1.0)), f(axis(k, -1.0)));
            q[k][k] = (a + b) / 2.0 - d;
            c[k] = (a - b) / 2.0;
        }
        for (i, j) in [(0, 1), (0, 2), (1, 2)] {
            let mut u = axis(i, 1.0);
            u[j] = 1.0;
            let v = (f(u) - q[i][i] - q[j][j] - c[i] - c[j] - d) / 2.0;
            (q[i][j], q[j][i]) = (v, v);
        }
        let form = |u: P3| dot(u, [0, 1, 2].map(|i| dot(q[i], u))) + dot(c, u) + d;
        let own = &self.m.eqs[0];
        let names: Vec<&str> = own.vars().iter().map(String::as_str).collect();
        // 2 次式かは式の形で（下の点は、丸めの確かめ）
        crate::solve::form::expr_of(own).and_then(|e| crate::solve::form::degree(&e, &names, &names, &Default::default())).filter(|d| *d <= 2)?;
        for u in [[0.37, -1.21, 2.3], [-2.7, 0.83, 1.9], [3.1, 2.2, -0.47]] {
            if !((form(u) - f(u)).abs() <= 1e-10 * (1.0 + f(u).abs())) {
                return None;
            }
        }
        // 符号をそろえて、コレスキー分解 Q = L Lᵀ
        let s = q[0][0].signum();
        let (q, c, d) = (q.map(|r| r.map(|v| v * s)), c.map(|v| v * s), d * s);
        let mut l = [[0.0f64; 3]; 3];
        for i in 0..3 {
            for j in 0..=i {
                let sum: f64 = (0..j).map(|k| l[i][k] * l[j][k]).sum();
                if i == j {
                    let v = q[i][i] - sum;
                    if !(v > 1e-12 * q[i][i].abs().max(1e-300)) {
                        return None;
                    }
                    l[i][i] = v.sqrt();
                } else {
                    l[i][j] = (q[i][j] - sum) / l[j][j];
                }
            }
        }
        // Lᵀ x = y を解く
        let back = |y: P3| {
            let mut x = [0.0; 3];
            for i in (0..3).rev() {
                x[i] = (y[i] - (i + 1..3).map(|k| l[k][i] * x[k]).sum::<f64>()) / l[i][i];
            }
            x
        };
        let half = { let mut y = [0.0; 3]; for i in 0..3 { y[i] = (-c[i] / 2.0 - (0..i).map(|k| l[i][k] * y[k]).sum::<f64>()) / l[i][i]; } y };
        let center = back(half);
        let r2 = dot(half, half) - d;
        (r2 > 0.0).then(|| (center, [0, 1, 2].map(|k| back(axis(k, r2.sqrt())))))
    }

    /// 1 次式 $b$ が 0 の平面を緯度の線に、孤立した特異点 `poles` を極にした、球面・楕円面の上の積分。値と誤差の見積もり
    fn by_latitude(&self, planes: &[(&Program, P3)], poles: &[P3]) -> Option<(f64, f64)> {
        let (m, cols) = self.ellipsoid()?;
        let det = dot(cols[0], cross(cols[1], cols[2])).abs();
        // 平面 b の、単位球面の上での向きと高さ
        let mut axis: Option<P3> = None;
        let mut cuts = vec![-1.0, 1.0];
        for (b, slope) in planes {
            let w = [0, 1, 2].map(|k| dot(cols[k], *slope));
            let len = dot(w, w).sqrt();
            let dir = unit(w)?;
            let a = *axis.get_or_insert(dir);
            let same = dot(a, dir);
            if same.abs() < 1.0 - 1e-12 {
                return None;
            }
            let h = -at(b, m) / len * same.signum();
            // 極の近くの丸めは、極に寄せる
            let h = if (h.abs() - 1.0).abs() < 1e-12 { h.signum() } else { h };
            if h.abs() < 1.0 {
                cuts.push(h);
            }
        }
        for p in poles {
            // 単位球面の上の点 w = M⁻¹(p − m)（M⁻¹ の行は、M の列の外積 ÷ 行列式）
            let d = along(*p, m, -1.0);
            let whole = dot(cols[0], cross(cols[1], cols[2]));
            let w = unit([dot(cross(cols[1], cols[2]), d) / whole, dot(cross(cols[2], cols[0]), d) / whole, dot(cross(cols[0], cols[1]), d) / whole])?;
            if dot(*axis.get_or_insert(w), w).abs() < 1.0 - 1e-9 {
                return None;
            }
        }
        let z = axis?;
        cuts.sort_by(f64::total_cmp);
        cuts.dedup_by(|a, b| (*a - *b).abs() < 1e-14);
        let e = unit(cross(z, if z[0].abs() < 0.8 { [1.0, 0.0, 0.0] } else { [0.0, 1.0, 0.0] }))?;
        let f = cross(z, e);
        // 高さ h の輪の上の積分。端からの距離 gap を使って、極の近くの √(1 − h²) を正確に
        let circle = |h: f64, turn: usize| -> f64 {
            let s = (1.0 - h * h).max(0.0).sqrt();
            let sum: f64 = (0..turn)
                .map(|j| {
                    let (sn, cs) = (std::f64::consts::TAU * (j as f64 + 0.5) / turn as f64).sin_cos();
                    let w = along(along(z.map(|c| c * h), e, s * cs), f, s * sn);
                    let u = [0, 1, 2].map(|k| m[k] + cols[0][k] * w[0] + cols[1][k] * w[1] + cols[2][k] * w[2]);
                    // 面積の倍率 |det M| |M^{-T} w|（M^{-T} の列は、M の列の外積）
                    let t = [0, 1, 2].map(|k| (cross(cols[1], cols[2])[k] * w[0] + cross(cols[2], cols[0])[k] * w[1] + cross(cols[0], cols[1])[k] * w[2]) / det);
                    self.value(u) * det * dot(t, t).sqrt()
                })
                .sum();
            sum * std::f64::consts::TAU / turn as f64
        };
        // 二重指数関数型の求積（端で限りなく大きくなってもよい）
        let whole = |step: f64, turn: usize| -> Option<(f64, f64)> {
            let (mut total, mut size) = (0.0, 0.0);
            for p in cuts.windows(2) {
                let r = (p[1] - p[0]) / 2.0;
                let n = (3.6 / step) as i32;
                for k in -n..=n {
                    let t = k as f64 * step;
                    let q = std::f64::consts::FRAC_PI_2 * t.sinh();
                    let w = std::f64::consts::FRAC_PI_2 * t.cosh() / q.cosh().powi(2);
                    // 近い端からの距離 r(1 − |tanh q|) を、桁落ちせずに
                    let gap = r * 2.0 / (1.0 + (2.0 * q.abs()).exp());
                    let h = if q < 0.0 { p[0] + gap } else { p[1] - gap };
                    if h <= p[0] || h >= p[1] {
                        continue;
                    }
                    let v = circle(h, turn);
                    if !v.is_finite() {
                        // 端の丸めの所だけは、飛ばしてよい
                        if (h - p[0]).min(p[1] - h) < 1e-13 { continue } else { return None }
                    }
                    total += v * w * r * step;
                    size += (v * w * r * step).abs();
                }
            }
            Some((total, size))
        };
        let (a, b) = (whole(1.0 / 8.0, 32)?, whole(1.0 / 16.0, 48)?);
        // 打ち消し合って丸めだけが残った値は 0
        Some((if b.0.abs() <= 1e-12 * b.1 { 0.0 } else { b.0 }, (a.0 - b.0).abs()))
    }
}

/// 曲面の上の特異点のわけ
enum Found {
    None,
    /// 発散する（わけの文）
    Diverges(String),
    /// 決められない・値を計算できない（わけの文）
    Unknown(String),
    /// 広義の積分の値
    Value(f64),
}

impl Expander<'_> {
    /// 曲面の上の特異点を調べる。特異点が無ければ None、収束する積分なら値、発散・決められないなら誤り。`starts` は求積の点
    pub(super) fn surface_poles(&self, m: &Manifold, fields: &[Expr], progs: &[Program], names: &[String], weight: Weight, starts: &[P3]) -> Result<Option<f64>, String> {
        match self.poles_on(m, fields, progs, names, weight, starts, true) {
            Found::None => Ok(None),
            Found::Value(v) => Ok(Some(v)),
            Found::Diverges(e) | Found::Unknown(e) => Err(e),
        }
    }

    /// 1 次式に解ける等式の曲面 $\{l=r\}$ の上の積分が、曲面の上の特異点で発散するか（発散するなら、わけの文）
    pub(super) fn surface_diverges(&mut self, eq: &(Expr, Expr), chains: &[Expr], names: &[String], vec_mode: bool, measure: &Measure, body: &Expr) -> Option<String> {
        let g = match isolated(|| self.val(body)).ok()? {
            Val::S(g) => g,
            Val::Fn { arity, body } if arity <= 3 => apply_body(&body, &names[..arity].iter().map(|n| Expr::Var(n.clone())).collect::<Vec<_>>()),
            _ => return None,
        };
        let fields = match (g, vec_mode) {
            (Expr::Tuple(f), true) if f.len() == 3 => f,
            (Expr::Tuple(_), _) | (_, true) => return None,
            (g, false) => vec![g],
        };
        let mut found = Vec::new();
        fields.iter().for_each(|f| bases(f, names, &mut found));
        if found.is_empty() {
            return None;
        }
        let letters: Vec<&str> = names.iter().map(String::as_str).collect();
        let f = crate::diff::sub(self.scalar(&eq.0).ok()?, self.scalar(&eq.1).ok()?);
        let grads = names.iter().map(|v| crate::diff::diff(&f, v).ok().and_then(|d| Program::compile_with(&d, &letters, self.params).ok())).collect::<Option<Vec<_>>>()?;
        let ineqs = self.condition_pairs(names, chains).ok()?.iter().map(|(l, _, r)| Program::compile_with(&crate::diff::sub(r.clone(), l.clone()), &letters, self.params).ok()).collect::<Option<Vec<_>>>()?;
        let open = |e: &Expr| Program::compile_with(e, &letters, self.params).ok();
        let progs = fields.iter().map(open).collect::<Option<Vec<_>>>()?;
        let m = Manifold { p: 3, eqs: vec![Program::compile_with(&f, &letters, self.params).ok()?], grads: vec![grads], ineqs, known: vec![(None, None); 3] };
        let starts: Vec<P3> = crate::implicit::nodes(&m).ok()?.iter().map(|n| n.u).collect();
        let weight = match measure {
            _ if vec_mode => Weight::Flux,
            Measure::Form(j, sign) => Weight::Part(*j, if *sign { 1.0 } else { -1.0 }),
            _ => Weight::Area,
        };
        match self.poles_on(&m, &fields, &progs, names, weight, &starts, false) {
            Found::Diverges(e) => Some(e),
            _ => None,
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn poles_on(&self, m: &Manifold, fields: &[Expr], progs: &[Program], names: &[String], weight: Weight, starts: &[P3], valued: bool) -> Found {
        let mut found = Vec::new();
        fields.iter().for_each(|f| bases(f, names, &mut found));
        if found.is_empty() || starts.is_empty() {
            return Found::None;
        }
        let letters: Vec<&str> = names.iter().map(String::as_str).collect();
        let (mut lo, mut hi) = ([f64::INFINITY; 3], [f64::NEG_INFINITY; 3]);
        for p in starts {
            for k in 0..3 {
                lo[k] = lo[k].min(p[k]);
                hi[k] = hi[k].max(p[k]);
            }
        }
        let size = (0..3).map(|k| hi[k] - lo[k]).fold(0.0, f64::max).max(1e-300);
        let s = Surface { m, fields: progs, weight, size };
        let mut planes: Vec<(Program, P3, bool)> = Vec::new();
        let mut poles: Vec<P3> = Vec::new();
        let (mut singular, mut large) = (false, false);
        for b in &found {
            let open = |e: &Expr| Program::compile_with(e, &letters, self.params).ok();
            let slopes: Option<Vec<Program>> = names.iter().map(|v| crate::diff::diff(b, v).ok().and_then(|d| open(&d))).collect();
            let (Some(prog), Some(Ok(db))) = (open(b), slopes.map(<[Program; 3]>::try_from)) else { continue };
            // |b| の小さい点と、散らばった点から
            let mut order: Vec<(f64, usize)> = starts.iter().enumerate().map(|(k, u)| (at(&prog, *u).abs(), k)).filter(|v| v.0.is_finite()).collect();
            order.sort_by(|a, b| a.0.total_cmp(&b.0));
            let tries = order.iter().take(6).chain(order.iter().step_by((order.len() / 18).max(1)));
            let mut zeros: Vec<P3> = Vec::new();
            for (_, k) in tries {
                if zeros.len() >= 8 {
                    break;
                }
                let Some(p) = s.meet(&prog, &db, starts[*k]).filter(|p| s.inside(*p)) else { continue };
                if !zeros.iter().any(|q| (0..3).all(|k| (p[k] - q[k]).abs() < 1e-6 * size)) {
                    zeros.push(p);
                }
            }
            let (mut worst, mut unknown, mut hole, mut curve): (Option<(P3, Local)>, bool, bool, bool) = (None, false, false, false);
            for p in &zeros {
                let Some(l) = s.local(&prog, *p) else {
                    unknown = true;
                    continue;
                };
                let edge = if l.curve { 1.0 } else { 2.0 };
                hole |= l.alpha > 1e-3 || !s.value(*p).is_finite();
                large |= l.alpha > 1e-3;
                curve |= l.curve;
                if l.alpha > edge + 0.02 || (l.alpha - edge).abs() <= 0.02 && l.steady {
                    worst = Some((*p, l));
                    break;
                }
                unknown |= (l.alpha - edge).abs() <= 0.02;
            }
            if let Some((p, l)) = worst {
                let shown = |v: f64| crate::critical::num_text(if v.abs() < 1e-9 * size { 0.0 } else { v });
                return Found::Diverges(format!(
                    "この面積分は発散します（曲面の上の {} {}で、被積分関数の絶対値が限りなく大きくなります。離れた距離 ρ の −{} 乗の速さで、{}収束しません{}）",
                    format_args!("({}, {}, {})", shown(p[0]), shown(p[1]), shown(p[2])),
                    if l.curve { "などを通る曲線" } else { "" },
                    crate::critical::num_text((l.alpha * 100.0).round() / 100.0),
                    if l.curve { "曲線のまわりでは 1 乗より遅くないと" } else { "点のまわりでは 2 乗より遅くないと" },
                    if l.curve { "。正の側と負の側を打ち消させた値は、積分の値ではありません" } else { "" },
                ));
            }
            if unknown {
                return Found::Unknown("曲面の上に、被積分関数が限りなく大きくなる所があります。収束するか発散するかを、数値では決められません".into());
            }
            if hole && !curve {
                singular = true;
                poles.extend(zeros);
            } else if hole {
                singular = true;
                let mid = [0.0; 3];
                let slope = [0, 1, 2].map(|k| at(&db[k], mid));
                let flat = [[1.3, -0.7, 0.4], [-2.1, 0.9, 1.7]].iter().all(|u| (0..3).all(|k| (at(&db[k], *u) - slope[k]).abs() <= 1e-12 * (1.0 + slope[k].abs())));
                planes.push((prog, slope, flat));
            }
        }
        if !singular || !valued {
            return Found::None;
        }
        let list: Vec<(&Program, P3)> = planes.iter().map(|p| (&p.0, p.1)).collect();
        let value = if planes.iter().all(|p| p.2) { s.by_latitude(&list, &poles) } else { None };
        match value {
            Some((v, gap)) if gap <= 1e-5 * (1.0 + v.abs()) => {
                add_note(if large {
                    "曲面の上に、被積分関数が限りなく大きくなる所がありますが、積分は収束します（広義の面積分）"
                } else {
                    "曲面の上に、被積分関数の値の無い所（0/0）がありますが、曲線か点なので、積分は変わりません"
                });
                // 端の丸めの分を、値として見せない
                let digits = 10f64.powi(7 - v.abs().max(1e-300).log10().floor() as i32);
                Found::Value(if gap <= 1e-7 * v.abs() { (v * digits).round() / digits } else { v })
            }
            // 値の無い所があるだけで大きくならないなら、今までの求積
            _ if !large => Found::None,
            _ => Found::Unknown("曲面の上に、被積分関数が限りなく大きくなる所があります。遅く大きくなるので積分は収束しますが、この形の曲面では値を正確に計算できません（球面・楕円面の全体で、限りなく大きくなる所が平面との交わりか、向かい合う点のときだけ計算します）".into()),
        }
    }
}
