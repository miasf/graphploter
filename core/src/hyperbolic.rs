//! 双曲幾何の道具（`docs/plan-fractal-hyperbolic.md` の Y0）。
//!
//! ポアンカレ円板 $\lvert z\rvert < 1$ を双曲平面の模型にする。円板の中が無限に広い平面で、縁は無限に遠い。
//! 「まっすぐな線」（測地線）は縁に直角に交わる円の弧（中心を通るなら直径）。
//!
//! - 描く行（1 行にそれだけ）: `@hline(p, q)`（測地線全体）・`@hseg(p, q)`（線分）・`@hpolygon(p₁, …, p_k)`（多角形の辺）・
//!   `@hcircle(c, r)`（中心 $c$・双曲的な半径 $r$ の円）。点は複素数（`0.3 + 0.2i`・複素数のスライダー）か組 `(x, y)`
//! - 値（式の中で使える）: `@hdist(p, q)`（距離）・`@hangle(a, b, c)`（$b$ での角）。展開の段で式に書き換えるので、
//!   スライダー・座標を含む式（`hdist(0, x + iy)` の塗り分けなど）にも使える（[`expand_value`]）
//! - 模型（D10）: ⚙ の「双曲平面の模型」で上半平面も選べる（[`set_model`]）。上半平面では点の入力を上半平面の点 $w$ として読み、
//!   ケイリー変換の逆 $z = \dfrac{w - i}{w + i}$ で円板に移して計算し、描く直前に $w = i\dfrac{1 + z}{1 - z}$ で写す
//!
//! 計算の芯は円板の自己同型 $T_a(z) = \dfrac{z - a}{1 - \bar a z}$（$a \mapsto 0$）。$T_a'(a) = \dfrac{1}{1 - \lvert a\rvert^2}$ は正の実数なので、
//! $a$ での向きを変えない。$a$ を通る測地線は $T_a$ で原点を通る直径に写り、原点から $u$ までの双曲的な距離は $2\operatorname{artanh}\lvert u\rvert$。

use crate::diff::{add, div, mul, sub};
use crate::eval::{Params, Program};
use crate::functions::Func;
use crate::parser::{parse_with, Constant, Expr};
use num_complex::Complex64 as C;
use std::cell::Cell;
use std::f64::consts::PI;

/// 双曲平面の模型（D10）
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Model {
    /// ポアンカレ円板（既定）
    Disc,
    /// 上半平面（ケイリー変換 $w = i\frac{1+z}{1-z}$ で円板から写す）
    Upper,
}

thread_local! {
    /// 今の `plot` の模型（`lib.rs` の `hyperbolic_style` → `plot` の頭で [`set_model`]）
    static MODEL: Cell<Model> = const { Cell::new(Model::Disc) };
}

/// 模型を決める（0: 円板、1: 上半平面）。`lib.rs` の `plot` が頭で呼ぶ（その 1 回だけ効く）
pub fn set_model(m: u32) {
    MODEL.with(|c| c.set(if m == 1 { Model::Upper } else { Model::Disc }));
}

/// 今の模型
pub fn model() -> Model {
    MODEL.with(|c| c.get())
}

/// 弧の点の間隔（双曲的な長さ。$1^\circ$）。円板でも上半平面でも、測地線の弧の角度は双曲的な長さ以下しか進まないので、
/// どこでも弧の $1^\circ$ 以下になり、縁の近くは自然に細かくなる
pub const STEP: f64 = PI / 180.0;
/// 測地線全体を描く長さ: 原点にいちばん近い点から両側へこの双曲的な距離まで（端の点の、縁までの隙間が弧の大きさの約 $10^{-6}$）
pub const LINE_REACH: f64 = 14.5;

/// 測地線（円板の中）。直径か、単位円に直角に交わる円（$\lvert\text{中心}\rvert^2 = 1 + \text{半径}^2$）
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Geodesic {
    /// 原点を通る直径（向きの単位ベクトル）
    Diameter { dir: C },
    /// 中心 `center`・半径 `radius` の円の弧
    Arc { center: C, radius: f64 },
}

/// 円板の自己同型 $T_a(z) = \dfrac{z - a}{1 - \bar a z}$（$a \mapsto 0$）
pub fn to_origin(a: C, z: C) -> C {
    (z - a) / (C::new(1.0, 0.0) - a.conj() * z)
}

/// [`to_origin`] の逆 $T_a^{-1}(u) = \dfrac{u + a}{1 + \bar a u}$（$0 \mapsto a$）
pub fn from_origin(a: C, u: C) -> C {
    (u + a) / (C::new(1.0, 0.0) + a.conj() * u)
}

/// 円板の自己同型 $\varphi(z) = e^{i\theta}\dfrac{z - a}{1 - \bar a z}$
pub fn automorphism(a: C, theta: f64, z: C) -> C {
    C::from_polar(1.0, theta) * to_origin(a, z)
}

/// ケイリー変換 $w = i\dfrac{1 + z}{1 - z}$（円板 → 上半平面。$0 \mapsto i$、$1 \mapsto \infty$、$-1 \mapsto 0$）
pub fn to_upper_half(z: C) -> C {
    C::new(0.0, 1.0) * (C::new(1.0, 0.0) + z) / (C::new(1.0, 0.0) - z)
}

/// ケイリー変換の逆 $z = \dfrac{w - i}{w + i}$（上半平面 → 円板）
pub fn from_upper_half(w: C) -> C {
    (w - C::new(0.0, 1.0)) / (w + C::new(0.0, 1.0))
}

/// 2 点の双曲的な距離 $2\operatorname{artanh}\left\lvert\dfrac{p - q}{1 - \bar p q}\right\rvert$。
/// $1 - t^2 = \dfrac{(1 - \lvert p\rvert^2)(1 - \lvert q\rvert^2)}{\lvert 1 - \bar p q\rvert^2}$ を使って、縁の近くでも桁の落ちない
/// $2\ln\dfrac{\lvert 1 - \bar p q\rvert + \lvert p - q\rvert}{\sqrt{(1 - \lvert p\rvert^2)(1 - \lvert q\rvert^2)}}$ で計算する
pub fn dist(p: C, q: C) -> f64 {
    let a = (C::new(1.0, 0.0) - p.conj() * q).norm();
    let b = (p - q).norm();
    let m = (1.0 - p.norm()) * (1.0 + p.norm()) * (1.0 - q.norm()) * (1.0 + q.norm());
    2.0 * ((a + b) / m.sqrt()).ln()
}

/// $b$ での角（$b$ から $a$ への測地線と、$b$ から $c$ への測地線の接線のなす角。$0$〜$\pi$）。
/// $T_b$ は $b$ での向きを変えないので、$\left\lvert\arg\dfrac{T_b(c)}{T_b(a)}\right\rvert$
pub fn angle(a: C, b: C, c: C) -> f64 {
    (to_origin(b, c) / to_origin(b, a)).arg().abs()
}

/// $p$・$q$ を通る測地線（$p \ne q$）。円は $p$・$q$・$1/\bar p$ を通る（$p$ の単位円についての反転）。
/// 中心 $c$ は $\lvert c\rvert^2 = 1 + r^2$ と $\lvert c - p\rvert = r$ から $\operatorname{Re}(\bar c p) = \frac{1 + \lvert p\rvert^2}{2}$ の 1 次の式になり、
/// $q$ の式と合わせた 2 元の連立方程式（行列式 $\operatorname{Im}(\bar p q)$）。$p$・$q$・$0$ がほぼ一直線
/// （$\lvert\operatorname{Im}(\bar p q)\rvert < 10^{-12}\lvert p\rvert\lvert q\rvert$）なら直径
pub fn geodesic(p: C, q: C) -> Geodesic {
    let det = p.re * q.im - p.im * q.re;
    if det.abs() <= 1e-12 * p.norm() * q.norm() {
        let d = if p.norm() >= q.norm() { p } else { q };
        let d = if d.norm() == 0.0 { C::new(1.0, 0.0) } else { d / d.norm() };
        return Geodesic::Diameter { dir: d };
    }
    let (bp, bq) = ((1.0 + p.norm_sqr()) / 2.0, (1.0 + q.norm_sqr()) / 2.0);
    let center = C::new((bp * q.im - bq * p.im) / det, (p.re * bq - q.re * bp) / det);
    let radius = (center.norm_sqr() - 1.0).max(0.0).sqrt();
    Geodesic::Arc { center, radius }
}

/// 測地線の、原点にいちばん近い点（直径なら原点、弧なら $\frac{c}{\lvert c\rvert}(\lvert c\rvert - r)$。$\lvert c\rvert - r = \frac{1}{\lvert c\rvert + r}$ で桁を落とさない）
pub fn nearest_to_origin(g: Geodesic) -> C {
    match g {
        Geodesic::Diameter { .. } => C::new(0.0, 0.0),
        Geodesic::Arc { center, radius } => {
            let n = center.norm();
            center / n / (n + radius)
        }
    }
}

/// $a$ から $b$ の向きへ進む測地線の上の、双曲的な長さ $s_0$〜$s_1$ の点（間隔は `step` 以下）。
/// 点は $T_a^{-1}\!\left(e^{i\alpha}\tanh\frac{s}{2}\right)$（$\alpha = \arg T_a(b)$）
fn along(a: C, b: C, s0: f64, s1: f64, step: f64) -> Vec<C> {
    let dir = to_origin(a, b);
    let dir = dir / dir.norm();
    let n = (((s1 - s0) / step).ceil() as usize).max(1);
    (0..=n)
        .map(|k| {
            let s = s0 + (s1 - s0) * k as f64 / n as f64;
            from_origin(a, dir * (s / 2.0).tanh())
        })
        .collect()
}

/// 線分 $pq$ の点の列（双曲的な長さで等分。間隔は `max_hyp_step` 以下。両端を含む）
pub fn segment_points(p: C, q: C, max_hyp_step: f64) -> Vec<C> {
    if p == q {
        return vec![p];
    }
    along(p, q, 0.0, dist(p, q), max_hyp_step)
}

/// $p$・$q$ を通る測地線全体の点の列（原点にいちばん近い点から両側へ [`LINE_REACH`] まで）
pub fn line_points(p: C, q: C, max_hyp_step: f64) -> Vec<C> {
    let m = nearest_to_origin(geodesic(p, q));
    // m から進む向き: m から遠い方の点へ（m と同じ点を向きに使わない）
    let toward = if dist(m, p) >= dist(m, q) { p } else { q };
    let mut pts = along(m, toward, -LINE_REACH, LINE_REACH, max_hyp_step);
    // p から q へ進む向きにそろえる（T_m で写すと直径の上。向きの点の側を正とした位置で比べる）
    let dir = to_origin(m, toward);
    let pos = |z: C| {
        let u = to_origin(m, z);
        u.re * dir.re + u.im * dir.im
    };
    if pos(q) < pos(p) {
        pts.reverse();
    }
    pts
}

/// 中心 $c$・双曲的な半径 $r$ の円の、円板の中でのふつうの中心と半径（$\rho = \tanh\frac r2$）:
/// 中心 $\dfrac{c(1 - \rho^2)}{1 - \rho^2\lvert c\rvert^2}$、半径 $\dfrac{\rho(1 - \lvert c\rvert^2)}{1 - \rho^2\lvert c\rvert^2}$
pub fn circle(c: C, r: f64) -> (C, f64) {
    let rho = (r / 2.0).tanh();
    let den = 1.0 - rho * rho * c.norm_sqr();
    (c * (1.0 - rho * rho) / den, rho * (1.0 - c.norm_sqr()) / den)
}

/// 中心 $w_0$（上半平面の点）・双曲的な半径 $r$ の円の、上半平面でのふつうの中心と半径
/// （中心 $\operatorname{Re} w_0 + i\operatorname{Im} w_0 \cosh r$、半径 $\operatorname{Im} w_0 \sinh r$）
pub fn circle_upper(w0: C, r: f64) -> (C, f64) {
    (C::new(w0.re, w0.im * r.cosh()), w0.im * r.sinh())
}

/// 多角形の角と面積（[`polygon_info`]）
#[derive(Debug, Clone, PartialEq)]
pub struct PolygonInfo {
    /// 頂点ごとの内角（辺が交わらない多角形のとき。交わるなら向きの付いた角を $\pi$ から引いた値）
    pub angles: Vec<f64>,
    /// 辺の双曲的な長さの和
    pub perimeter: f64,
    /// 辺が交わらないか（クラインの模型では測地線がまっすぐなので、そこで線分の交わりを調べる）
    pub simple: bool,
    /// 面積 $(k - 2)\pi - (\text{内角の和})$（ガウス・ボンネ。辺が交わらないときだけ）
    pub area: Option<f64>,
}

/// クラインの模型 $\dfrac{2z}{1 + \lvert z\rvert^2}$（測地線がまっすぐな線分になる）
fn klein(z: C) -> C {
    z * (2.0 / (1.0 + z.norm_sqr()))
}

/// 2 つの線分 $ab$・$cd$ が（端以外で）交わるか
fn crosses(a: C, b: C, c: C, d: C) -> bool {
    let o = |p: C, q: C, r: C| (q - p).re * (r - p).im - (q - p).im * (r - p).re;
    let (d1, d2, d3, d4) = (o(a, b, c), o(a, b, d), o(c, d, a), o(c, d, b));
    d1 * d2 < 0.0 && d3 * d4 < 0.0
}

/// 多角形 $p_1 \ldots p_k$（閉じる）の角・周・面積。頂点 $v$ での向きの付いた外角は、入ってくる向き $-T_v(\text{前})$ から
/// 出ていく向き $T_v(\text{次})$ への角。辺が交わらない多角形では外角の和が $\pm(2\pi + \text{面積})$
pub fn polygon_info(pts: &[C]) -> PolygonInfo {
    let k = pts.len();
    let ext: Vec<f64> = (0..k)
        .map(|i| {
            let (prev, v, next) = (pts[(i + k - 1) % k], pts[i], pts[(i + 1) % k]);
            (to_origin(v, next) / -to_origin(v, prev)).arg()
        })
        .collect();
    let sum: f64 = ext.iter().sum();
    let sign = if sum < 0.0 { -1.0 } else { 1.0 };
    let angles: Vec<f64> = ext.iter().map(|e| PI - sign * e).collect();
    let perimeter = (0..k).map(|i| dist(pts[i], pts[(i + 1) % k])).sum();
    let kl: Vec<C> = pts.iter().map(|&z| klein(z)).collect();
    let mut simple = k >= 3 && ext.iter().all(|e| e.is_finite());
    for i in 0..k {
        for j in i + 2..k {
            if i == 0 && j == k - 1 {
                continue;
            }
            if crosses(kl[i], kl[(i + 1) % k], kl[j], kl[(j + 1) % k]) {
                simple = false;
            }
        }
    }
    let area = (k as f64 - 2.0) * PI - angles.iter().sum::<f64>();
    let area = (simple && area > -1e-9).then_some(area.max(0.0));
    PolygonInfo { angles, perimeter, simple, area }
}

/// 説明の数（4 桁の小数。後ろの 0 を外す）
fn text(v: f64) -> String {
    let s = format!("{v:.4}");
    let s = s.trim_end_matches('0').trim_end_matches('.');
    if s == "-0" { "0".into() } else { s.into() }
}

/// 点の入力（複素数か組 (x, y)）を円板の点にする（上半平面の模型なら $\operatorname{Im} w > 0$ を確かめてから移す）
fn read_point(e: &Expr, params: &Params, usage: &str, model: Model) -> Result<C, String> {
    let value = |e: &Expr| -> Result<C, String> {
        let p = Program::compile_with(&crate::expand::expand(e, params)?, &[], params).map_err(|_| usage.to_string())?;
        crate::expand::note_params(p.used_params());
        let mut o = [C::new(0.0, 0.0)];
        p.eval_batch(&[], &mut o);
        if !(o[0].re.is_finite() && o[0].im.is_finite()) {
            return Err(usage.into());
        }
        Ok(o[0])
    };
    let w = match e {
        Expr::Tuple(items) if items.len() == 2 => {
            let (x, y) = (value(&items[0])?, value(&items[1])?);
            if x.im != 0.0 || y.im != 0.0 {
                return Err(usage.into());
            }
            C::new(x.re, y.re)
        }
        _ => value(e)?,
    };
    match model {
        Model::Disc => {
            if w.norm() < 1.0 {
                Ok(w)
            } else {
                Err(format!("双曲平面の点は |p| < 1 にしてください（|{}| = {}）", point_text(w), text(w.norm())))
            }
        }
        Model::Upper => {
            if w.im > 0.0 {
                Ok(from_upper_half(w))
            } else {
                Err(format!("上半平面の模型の点は Im w > 0 にしてください（w = {}）", point_text(w)))
            }
        }
    }
}

fn point_text(w: C) -> String {
    match (w.re, w.im) {
        (re, im) if im == 0.0 => text(re),
        (re, im) if re == 0.0 => format!("{}i", text(im)),
        (re, im) if im < 0.0 => format!("{} − {}i", text(re), text(-im)),
        (re, im) => format!("{} + {}i", text(re), text(im)),
    }
}

/// 描く行 `@hline(p, q)`・`@hseg(p, q)`・`@hpolygon(p₁, …, p_k)`・`@hcircle(c, r)`（1 行にそれだけ）。線は `Plot::Points`（`line: true`）
pub fn hyperbolic_line(source: &str, params: &Params) -> Result<crate::equation::Plot, String> {
    let expr = parse_with(source, &crate::expand::names()).map_err(|e| e.to_string())?;
    let Expr::Op { op, args } = expr else {
        return Err("hline・hseg・hpolygon・hcircle は、1 行にそれだけを書いてください".into());
    };
    let model = model();
    let place = |z: C| -> [f64; 3] {
        let w = match model {
            Model::Disc => z,
            Model::Upper => to_upper_half(z),
        };
        [w.re, w.im, 0.0]
    };
    let where_ = match model {
        Model::Disc => "ポアンカレ円板",
        Model::Upper => "上半平面",
    };
    let pts = |what: &str, n: usize| format!("{what} の点は複素数（0.3 + 0.2i など）か組 (x, y) で書いてください（{n}）");
    let points: Vec<[f64; 3]> = match (op.as_str(), args.as_slice()) {
        ("hline" | "hseg", [a, b]) => {
            let usage = pts(&format!("{op}(p, q)"), 2);
            let (p, q) = (read_point(a, params, &usage, model)?, read_point(b, params, &usage, model)?);
            if p == q {
                return Err(format!("{op}(p, q) の 2 点が同じです（違う 2 点を書いてください）"));
            }
            if op == "hline" {
                crate::expand::set_kind(format!("測地線（{where_}）"));
                line_points(p, q, STEP).into_iter().map(place).filter(|v| v[0].is_finite() && v[1].is_finite()).collect()
            } else {
                crate::expand::set_kind(format!("双曲線分（長さ {}）", text(dist(p, q))));
                segment_points(p, q, STEP).into_iter().map(place).collect()
            }
        }
        ("hline" | "hseg", _) => return Err(format!("{op} には点を 2 個書いてください（{op}(p, q)）")),
        ("hpolygon", _) => {
            let args: Vec<Expr> = match args.as_slice() {
                [Expr::List(items)] => items.clone(),
                _ => args.clone(),
            };
            if args.len() < 3 {
                return Err(format!("hpolygon には点を 3 個以上書いてください（{} 個あります）", args.len()));
            }
            let usage = pts("hpolygon(p₁, …, p_k)", args.len());
            let vs = args.iter().map(|a| read_point(a, params, &usage, model)).collect::<Result<Vec<_>, _>>()?;
            let k = vs.len();
            if (0..k).any(|i| vs[i] == vs[(i + 1) % k]) {
                return Err("hpolygon の隣り合う 2 点が同じです".into());
            }
            let info = polygon_info(&vs);
            let sum: f64 = info.angles.iter().sum();
            crate::expand::set_kind(match info.area {
                Some(area) => format!(
                    "双曲多角形（{k} 角形・角の和 {} = {}°・面積 {}）",
                    text(sum),
                    (sum.to_degrees() * 100.0).round() / 100.0,
                    text(area)
                ),
                None => format!("双曲多角形（{k} 角形・辺が交わる）"),
            });
            let mut out = Vec::new();
            for i in 0..k {
                let seg = segment_points(vs[i], vs[(i + 1) % k], STEP);
                let skip = usize::from(i > 0);
                out.extend(seg.into_iter().skip(skip).map(place));
            }
            out
        }
        ("hcircle", [a, b]) => {
            let usage = "hcircle(c, r) は、中心 c（複素数か組 (x, y)）と双曲的な半径 r（正の数）で書いてください";
            let c = read_point(a, params, usage, model)?;
            let p = Program::compile_with(&crate::expand::expand(b, params)?, &[], params).map_err(|_| usage.to_string())?;
            crate::expand::note_params(p.used_params());
            let mut o = [C::new(0.0, 0.0)];
            p.eval_batch(&[], &mut o);
            let r = o[0].re;
            if o[0].im != 0.0 || !(r.is_finite() && r > 0.0) {
                return Err("hcircle(c, r) の半径 r は正の数にしてください（双曲的な長さ）".into());
            }
            if r > 40.0 {
                return Err("hcircle(c, r) の半径 r は 40 以下にしてください（それより大きい円は縁と見分けられません）".into());
            }
            let (center, radius) = match model {
                Model::Disc => circle(c, r),
                Model::Upper => circle_upper(to_upper_half(c), r),
            };
            crate::expand::set_kind(format!(
                "双曲円（半径 {}・周 {}・面積 {}）",
                text(r),
                text(2.0 * PI * r.sinh()),
                text(2.0 * PI * (r.cosh() - 1.0))
            ));
            let n = 360;
            (0..=n)
                .map(|j| {
                    let t = std::f64::consts::TAU * j as f64 / n as f64;
                    [center.re + radius * t.cos(), center.im + radius * t.sin(), 0.0]
                })
                .collect()
        }
        ("hcircle", _) => return Err("hcircle には中心と半径を書いてください（hcircle(c, r)）".into()),
        _ => return Err("hline・hseg・hpolygon・hcircle は、1 行にそれだけを書いてください".into()),
    };
    Ok(crate::equation::Plot::Points { points, line: true, sequence: None })
}

/// 描く行の名前（式の中では使えない）
pub const LINE_NAMES: &[&str] = &["hline", "hseg", "hpolygon", "hcircle"];

/// 値の関数の名前（式の中で使える。[`expand_value`]）
pub const VALUE_NAMES: &[&str] = &["hdist", "hangle"];

fn e_num(v: f64) -> Expr {
    Expr::Num(v)
}

fn e1(f: Func, a: Expr) -> Expr {
    Expr::Call(f, vec![a])
}

fn e_i() -> Expr {
    Expr::Const(Constant::I)
}

/// 値の関数を、点の式（展開した複素数の式。組 (x, y) は x + iy にしてある）の式に書き換える。
/// 点が数（スライダーを含む）で円板の外なら誤り。座標を含む点の、円板の外の所は NaN（[`Func::Guard`]。描かない）。
///
/// - 円板: $\operatorname{hdist}(p, q) = 2\ln\dfrac{\lvert 1 - \bar p q\rvert + \lvert p - q\rvert}{\sqrt{(1 - \lvert p\rvert^2)(1 - \lvert q\rvert^2)}}$、
///   $\operatorname{hangle}(a, b, c) = \left\lvert\arg\dfrac{(c - b)(1 - \bar b a)}{(a - b)(1 - \bar b c)}\right\rvert$
/// - 上半平面: $\operatorname{hdist}(p, q) = 2\ln\dfrac{\lvert p - \bar q\rvert + \lvert p - q\rvert}{2\sqrt{\operatorname{Im} p\,\operatorname{Im} q}}$、
///   $\operatorname{hangle}(a, b, c) = \left\lvert\arg\dfrac{(c - b)(a - \bar b)}{(a - b)(c - \bar b)}\right\rvert$（$z \mapsto \frac{z - b}{z - \bar b}$ も $b$ での向きを変えない）
pub fn expand_value(op: &str, args: &[Expr], constant: impl Fn(&Expr) -> Option<C>) -> Result<Expr, String> {
    let want = if op == "hdist" { 2 } else { 3 };
    if args.len() != want {
        let usage = if op == "hdist" { "hdist(p, q)" } else { "hangle(a, b, c)（b での角）" };
        return Err(format!("{op} には点を {want} 個書いてください（{usage}）"));
    }
    let model = model();
    for a in args {
        if let Some(w) = constant(a) {
            match model {
                Model::Disc if w.norm() >= 1.0 => {
                    return Err(format!("双曲平面の点は |p| < 1 にしてください（|{}| = {}）", point_text(w), text(w.norm())));
                }
                Model::Upper if w.im <= 0.0 => return Err(format!("上半平面の模型の点は Im w > 0 にしてください（w = {}）", point_text(w))),
                _ => {}
            }
        }
    }
    let conj = |e: &Expr| e1(Func::Conj, e.clone());
    let abs = |e: Expr| e1(Func::Abs, e);
    // 点の余裕（円板: 1 − |p|²、上半平面: Im p）。全部の点の最小が負なら NaN
    let room = |e: &Expr| match model {
        Model::Disc => sub(e_num(1.0), crate::diff::pow(abs(e.clone()), e_num(2.0))),
        Model::Upper => e1(Func::Im, e.clone()),
    };
    let rooms: Vec<Expr> = args.iter().map(room).collect();
    let least = rooms[1..].iter().fold(rooms[0].clone(), |m, r| Expr::Call(Func::Min, vec![m, r.clone()]));
    let value = match (op, model) {
        ("hdist", Model::Disc) => {
            let (p, q) = (&args[0], &args[1]);
            let top = add(abs(sub(e_num(1.0), mul(conj(p), q.clone()))), abs(sub(p.clone(), q.clone())));
            let bottom = e1(Func::Sqrt, mul(rooms[0].clone(), rooms[1].clone()));
            mul(e_num(2.0), e1(Func::Ln, div(top, bottom)))
        }
        ("hdist", Model::Upper) => {
            let (p, q) = (&args[0], &args[1]);
            let top = add(abs(sub(p.clone(), conj(q))), abs(sub(p.clone(), q.clone())));
            let bottom = mul(e_num(2.0), e1(Func::Sqrt, mul(rooms[0].clone(), rooms[1].clone())));
            mul(e_num(2.0), e1(Func::Ln, div(top, bottom)))
        }
        (_, m) => {
            let (a, b, c) = (&args[0], &args[1], &args[2]);
            let near = |z: &Expr| match m {
                Model::Disc => sub(e_num(1.0), mul(conj(b), z.clone())),
                Model::Upper => sub(z.clone(), conj(b)),
            };
            let ratio = div(mul(sub(c.clone(), b.clone()), near(a)), mul(sub(a.clone(), b.clone()), near(c)));
            abs(e1(Func::Arg, ratio))
        }
    };
    // 値はいつも実数なので Re で包む（定数の式が複素平面の点にならず、値になる。equation.rs の real_by_construction）
    Ok(Expr::Call(Func::Guard, vec![e1(Func::Re, value), least]))
}

/// 組 (x, y) の点を x + iy にする（値の関数の引数）
pub fn complex_point(e: Expr) -> Expr {
    match e {
        Expr::Tuple(items) if items.len() == 2 => {
            let mut it = items.into_iter();
            let (x, y) = (it.next().unwrap(), it.next().unwrap());
            add(x, mul(y, e_i()))
        }
        e => e,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cayley_round_trip() {
        for z in [C::new(0.0, 0.0), C::new(0.3, -0.4), C::new(-0.9, 0.1)] {
            assert!((from_upper_half(to_upper_half(z)) - z).norm() < 1e-14);
        }
        assert!((to_upper_half(C::new(0.0, 0.0)) - C::new(0.0, 1.0)).norm() < 1e-15);
    }

    #[test]
    fn circle_centered_at_origin() {
        let (c, r) = circle(C::new(0.0, 0.0), 2.0 * 0.5f64.atanh());
        assert!(c.norm() < 1e-15 && (r - 0.5).abs() < 1e-15);
    }
}
