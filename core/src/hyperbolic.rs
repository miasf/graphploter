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
/// 測地線全体を描く長さ: 原点に最も近い点から両側へこの双曲的な距離まで（端の点の、縁までの隙間が弧の大きさの約 $10^{-6}$）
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

/// 測地線の、原点に最も近い点（直径なら原点、弧なら $\frac{c}{\lvert c\rvert}(\lvert c\rvert - r)$。$\lvert c\rvert - r = \frac{1}{\lvert c\rvert + r}$ で桁を落とさない）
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

/// $p$・$q$ を通る測地線全体の点の列（原点に最も近い点から両側へ [`LINE_REACH`] まで）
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

/// 数の入力（スライダーを含む定数の式）の値。有限でなければ `usage` の誤り
fn read_value(e: &Expr, params: &Params, usage: &str) -> Result<C, String> {
    let p = Program::compile_with(&crate::expand::expand(e, params)?, &[], params).map_err(|_| usage.to_string())?;
    crate::expand::note_params(p.used_params());
    let mut o = [C::new(0.0, 0.0)];
    p.eval_batch(&[], &mut o);
    if !(o[0].re.is_finite() && o[0].im.is_finite()) {
        return Err(usage.into());
    }
    Ok(o[0])
}

/// 点の入力（複素数か組 (x, y)）の値（模型では写さない）。名前の点（点の定義の行 `A = (a_1, a_2)`。図の上でドラッグできる点）も、
/// 先に展開して組として読む（文書 3 の Y3。展開する前は名前のままで、組に見えなかった）
fn read_complex(e: &Expr, params: &Params, usage: &str) -> Result<C, String> {
    let e = &crate::expand::expand(e, params)?;
    match e {
        Expr::Tuple(items) if items.len() == 2 => {
            let (x, y) = (read_value(&items[0], params, usage)?, read_value(&items[1], params, usage)?);
            if x.im != 0.0 || y.im != 0.0 {
                return Err(usage.into());
            }
            Ok(C::new(x.re, y.re))
        }
        _ => read_value(e, params, usage),
    }
}

/// 円板の外の点の誤り。上半平面の点（Im w > 0）なら、模型の選び方も言う（文書 33 の TI12: 式だけを貼ると、模型は円板のまま）
fn outside_disc(w: C) -> String {
    let hint = if w.im > 0.0 { "。上半平面の点なら、⚙ の「双曲平面の模型」を「上半平面」にしてください" } else { "" };
    format!("双曲平面の点は |p| < 1 にしてください（|{}| = {}）{hint}", point_text(w), text(w.norm()))
}

/// 点の入力（複素数か組 (x, y)）を円板の点にする（上半平面の模型なら $\operatorname{Im} w > 0$ を確かめてから移す）
fn read_point(e: &Expr, params: &Params, usage: &str, model: Model) -> Result<C, String> {
    let w = read_complex(e, params, usage)?;
    match model {
        Model::Disc => {
            if w.norm() < 1.0 {
                Ok(w)
            } else {
                Err(outside_disc(w))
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
                [Expr::List(items, ..)] => items.clone(),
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
pub const LINE_NAMES: &[&str] = &["hline", "hseg", "hpolygon", "hcircle", "tiling"];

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
                    return Err(outside_disc(w));
                }
                Model::Upper if w.im <= 0.0 => return Err(format!("上半平面の模型の点は Im w > 0 にしてください（w = {}）", point_text(w))),
                _ => {}
            }
        }
    }
    let conj = |e: &Expr| e1(Func::Conj, e.clone());
    let abs = |e: Expr| e1(Func::Abs, e);
    // 点の余裕（円板: 1 − |p|²、上半平面: Im p）。すべての点の最小が負なら NaN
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

/// [`expand_value`] の双曲距離の式なら、2 点の余裕の小さいほう。距離に値があるのは、これが正の所の全部（根と対数と割り算の条件も、ここで成り立つ）
pub(crate) fn distance_room(e: &Expr) -> Option<&Expr> {
    let Expr::Call(Func::Guard, args) = e else { return None };
    let [Expr::Call(Func::Re, value), least @ Expr::Call(Func::Min, _)] = args.as_slice() else { return None };
    let [Expr::Bin(crate::parser::BinOp::Mul, two, log)] = value.as_slice() else { return None };
    (matches!(**two, Expr::Num(v) if v == 2.0) && matches!(**log, Expr::Call(Func::Ln, _))).then_some(least)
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

// ---- 敷き詰め {p, q}（文書 3 の Y1） ----
//
// 正 p 角形を、どの頂点にも q 枚が集まるように敷き詰める。基本の三角形（角 π/p が原点・π/q が多角形の頂点 v・π/2 が辺の中点 m）の
// 3 本の鏡: 実軸・偏角 π/p の直線 L・3 本目の鏡 M（多角形の辺。中心 (c, 0)・半径 r の円、平面では直線 Re z = c）。
// 1/p + 1/q < 1/2 なら双曲平面（ポアンカレ円板）、= 1/2 なら平面、> 1/2 なら球（立体射影で平面に写す）。
//
// 3 つの幾何を 1 つの式で扱う: 計量 λ(z) = 2/(1 + g|z|²)（g = −1 双曲・0 平面・1 球）、点 a を原点へ運ぶ等長変換
// T_a(z) = (z − a)/(1 + g ā z)（双曲では Y0 の to_origin と同じ）。T_a′(a) は正の実数なので a での向きを変えない。
//
// 画素ごとの折り返し（[`Tiling::fold`]。材質 web/src/lib/tilingMaterial.ts の GLSL と同じ手順）:
// 1. 原点の 2 枚の鏡（実軸と L）: 偏角を π/p ごとの扇に分け、何番目の扇か k で一度に扇 [0, π/p] へ折る（k 回の鏡映。偶奇は k の偶奇）
// 2. M の内側（基本の三角形の側）なら終わり
// 3. 頂点 v の周りの 2 枚の鏡（L と M）: T_v で v を原点に移すと 2 枚とも原点を通る直線になるので、同じく π/q ごとの扇で一度に折って戻す
// どちらの折り返しも、点と基本の三角形を隔てる鏡でだけ映すのと同じなので、回数は頂点の数 q によらず、多角形の層の数ほど。
// 平面の敷き詰めは、先に平行移動の格子で原点の近くへ寄せる（平行移動は鏡映 2 回なので偶奇は変わらない）。

/// 敷き詰めの幾何（$\frac1p + \frac1q$ と $\frac12$ の大小）
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Curvature {
    /// $\frac1p + \frac1q < \frac12$（ポアンカレ円板）
    Hyperbolic,
    /// $= \frac12$（$\{4, 4\}$・$\{3, 6\}$・$\{6, 3\}$）
    Flat,
    /// $> \frac12$（正多面体などを立体射影で平面に）
    Spherical,
}

impl Curvature {
    /// 計量 $\lambda(z) = \dfrac{2}{1 + g\lvert z\rvert^2}$ の $g$
    pub fn g(self) -> f64 {
        match self {
            Curvature::Hyperbolic => -1.0,
            Curvature::Flat => 0.0,
            Curvature::Spherical => 1.0,
        }
    }
}

/// 折り返しの回数の上限（原点の折り返しと頂点の折り返しの組の数）。止まった画素は灰色で描く（文書 3 の 6 章「Y1 の縁の近く」）
pub const FOLD_LIMIT: u32 = 200;

/// 平面の敷き詰めの辺の長さ（ふつうの長さ。計量 λ = 2 では 1）
pub const FLAT_EDGE: f64 = 0.5;

/// 敷き詰め $\{p, q\}$ の基本の三角形と鏡（[`Tiling::new`]）
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Tiling {
    pub p: u64,
    pub q: u64,
    pub curvature: Curvature,
    /// 3 本目の鏡 M の中心 $(c, 0)$ と半径 $r$（平面では直線 $\operatorname{Re} z = c$、$r = 0$）
    pub c: f64,
    pub r: f64,
    /// 多角形の頂点（偏角 $\pi/p$ の直線の上）と辺の中点（実軸の上）
    pub v: C,
    pub m: C,
    /// 頂点の折り返しの扇: $T_v$ で写した座標で、多角形の中心へ向かう向き $a_1$（偏角）と、辺の中点の側へ回る向き $s = \pm 1$
    pub va: f64,
    pub vs: f64,
    /// 平面の敷き詰めの平行移動の格子の基底（双曲・球では 0）
    pub l1: C,
    pub l2: C,
}

/// 1 点の折り返しの結果（[`Tiling::fold`]）
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Fold {
    /// 基本の三角形の中に移した点
    pub z: C,
    /// 鏡映の回数の偶奇（市松模様）
    pub parity: u32,
    /// 同じ等長変換で原点（多角形の中心）を移した点。元の点を含む多角形の中心と原点との距離は、これと原点の距離に等しい
    pub center: C,
    /// 頂点の折り返しまで進んだ組の数
    pub steps: u32,
    /// 上限の回数の中で基本の三角形に入ったか
    pub done: bool,
}

/// 原点の周りの扇での折り返し: $u$ の偏角を $a_1$ から向き $s$ で測り、幅 $w$ の扇の何番目か $k$ を出して扇 $[0, w]$ に折る。
/// 同じ等長変換を `wp` にも当てる。$2\pi / w$ は偶数（$2p$・$2q$）なので、扇の番号の偶奇がそのまま鏡映の回数の偶奇
fn wedge(u: C, a1: f64, s: f64, w: f64, wp: C) -> (C, u32, C) {
    if u.norm_sqr() == 0.0 {
        return (u, 0, wp);
    }
    let th = (s * (u.arg() - a1)).rem_euclid(std::f64::consts::TAU);
    let k = (th / w).floor();
    let odd = k.rem_euclid(2.0) >= 1.0;
    let turn = |t: f64| if odd { (k + 1.0) * w - t } else { t - k * w };
    let out = C::from_polar(u.norm(), a1 + s * turn(th));
    let wp = if wp.norm_sqr() == 0.0 { wp } else { C::from_polar(wp.norm(), a1 + s * turn(s * (wp.arg() - a1))) };
    (out, k as u32, wp)
}

/// 敷き詰めの多角形の頂点の数の上限（メモリの守り。これより多ければ、画面では円と見分けがつかない）
const MOST_CORNERS: u64 = 1_000_000;

impl Tiling {
    /// $\{p, q\}$（$p, q \ge 2$）。3 本目の鏡の中心と半径（$a = \pi/p$、$b = \pi/q$）:
    /// 双曲 $r = \dfrac{\sin a}{\sqrt{\cos^2 b - \sin^2 a}}$・$c = \dfrac{\cos b}{\sqrt{\cos^2 b - \sin^2 a}}$（$c^2 - r^2 = 1$。単位円に直交）、
    /// 球は根号の中の符号と $c$ の符号が逆（$c^2 - r^2 = -1$。大円の像。$c < 0$）、平面は直線 $\operatorname{Re} z = \frac{1}{4}\cot a$（辺の長さ [`FLAT_EDGE`]）
    pub fn new(p: u64, q: u64) -> Result<Tiling, String> {
        if p < 2 || q < 2 {
            return Err(format!("tiling(p, q) の p・q は 2 以上の整数にしてください（{{{p}, {q}}}）"));
        }
        // 1 枚の頂点を並べるだけで、メモリと時間を使い切る
        if p > MOST_CORNERS {
            return Err(format!("tiling(p, q) の p は {MOST_CORNERS} までにしてください（今は {p}。頂点が多すぎて並べられません）"));
        }
        let (a, b) = (PI / p as f64, PI / q as f64);
        let curvature = match (u128::from(p) * u128::from(q)).cmp(&(2 * (u128::from(p) + u128::from(q)))) {
            std::cmp::Ordering::Greater => Curvature::Hyperbolic,
            std::cmp::Ordering::Equal => Curvature::Flat,
            std::cmp::Ordering::Less => Curvature::Spherical,
        };
        // cos²b − sin²a = cos(a + b) cos(b − a)
        let (c, r, m, v) = match curvature {
            Curvature::Hyperbolic => {
                let den = ((a + b).cos() * (b - a).cos()).sqrt();
                let (r, c) = (a.sin() / den, b.cos() / den);
                // 頂点: 偏角 a の直線と円の交点 t² − 2tc cos a + 1 = 0 の小さい根（根の積が 1）
                let ca = c * a.cos();
                let t = 1.0 / (ca + (ca * ca - 1.0).max(0.0).sqrt());
                (c, r, 1.0 / (c + r), C::from_polar(t, a))
            }
            Curvature::Spherical => {
                // 大円の像は |c|² = r² − 1。角の条件は c の符号によらないので、原点の面の辺になる側（c < 0。辺の中点 m = c + r が小さい）を選ぶ
                // （c > 0 は反対側の面の辺の大円で、扇の中の領域が大きな三角形になる）
                let den = (-(a + b).cos() * (b - a).cos()).sqrt();
                let (r, c) = (a.sin() / den, -b.cos() / den);
                let ca = c * a.cos();
                let t = ca + (ca * ca + 1.0).sqrt();
                (c, r, c + r, C::from_polar(t, a))
            }
            Curvature::Flat => {
                let h = FLAT_EDGE / 2.0 / a.tan();
                (h, 0.0, h, C::from_polar(h / a.cos(), a))
            }
        };
        let mut t = Tiling { p, q, curvature, c, r, v, m: C::new(m, 0.0), va: 0.0, vs: 1.0, l1: C::new(0.0, 0.0), l2: C::new(0.0, 0.0) };
        let (u0, um) = (t.move_to(v, C::new(0.0, 0.0)), t.move_to(v, t.m));
        t.va = u0.arg();
        t.vs = if (um / u0).arg() < 0.0 { -1.0 } else { 1.0 };
        if curvature == Curvature::Flat {
            // 平行移動の格子: 正方形・正三角形は辺のベクトル、正六角形は隣の中心へのベクトル
            let vk = |k: u64| v * C::from_polar(1.0, 2.0 * PI * k as f64 / p as f64);
            (t.l1, t.l2) = if p == 6 { (t.m * 2.0, t.m * 2.0 * C::from_polar(1.0, PI / 3.0)) } else { (vk(1) - vk(0), vk(2) - vk(1)) };
        }
        Ok(t)
    }

    /// 点 $a$ を原点へ運ぶ等長変換 $T_a(z) = \dfrac{z - a}{1 + g\bar a z}$
    pub fn move_to(&self, a: C, z: C) -> C {
        (z - a) / (C::new(1.0, 0.0) + self.curvature.g() * a.conj() * z)
    }

    /// その逆 $T_a^{-1}(u) = \dfrac{u + a}{1 - g\bar a u}$
    pub fn move_from(&self, a: C, u: C) -> C {
        (u + a) / (C::new(1.0, 0.0) - self.curvature.g() * a.conj() * u)
    }

    /// 計量の大きさ $\lambda(z) = \dfrac{2}{1 + g\lvert z\rvert^2}$
    pub fn lambda(&self, z: C) -> f64 {
        2.0 / (1.0 + self.curvature.g() * z.norm_sqr())
    }

    /// 原点からの距離（双曲 $2\operatorname{artanh}\lvert z\rvert$・球 $2\arctan\lvert z\rvert$・平面 $2\lvert z\rvert$）
    pub fn dist0(&self, z: C) -> f64 {
        match self.curvature {
            Curvature::Hyperbolic => 2.0 * z.norm().atanh(),
            Curvature::Spherical => 2.0 * z.norm().atan(),
            Curvature::Flat => 2.0 * z.norm(),
        }
    }

    /// 3 本目の鏡 M の、基本の三角形の側にあるか
    pub fn inside(&self, z: C) -> bool {
        match self.curvature {
            Curvature::Hyperbolic => (z - self.c).norm() >= self.r,
            Curvature::Spherical => (z - self.c).norm() <= self.r,
            Curvature::Flat => z.re <= self.c,
        }
    }

    /// M までのふつうの距離（基本の三角形の中の点で。辺の線の太さに使う）
    pub fn edge_gap(&self, z: C) -> f64 {
        match self.curvature {
            Curvature::Flat => (z.re - self.c).abs(),
            _ => ((z - self.c).norm() - self.r).abs(),
        }
    }

    /// 平面の敷き詰めで、$z$ に近い格子の点（双曲・球では 0）
    pub fn lattice(&self, z: C) -> C {
        if self.curvature != Curvature::Flat {
            return C::new(0.0, 0.0);
        }
        let det = self.l1.re * self.l2.im - self.l1.im * self.l2.re;
        let s = ((z.re * self.l2.im - z.im * self.l2.re) / det).round();
        let t = ((self.l1.re * z.im - self.l1.im * z.re) / det).round();
        self.l1 * s + self.l2 * t
    }

    /// 多角形の内接円の半径（原点と辺の中点の距離）
    pub fn inradius(&self) -> f64 {
        self.dist0(self.m)
    }

    /// 辺の長さ（双曲 $\cosh\frac{\ell}{2} = \frac{\cos(\pi/p)}{\sin(\pi/q)}$、球は $\cos\frac{\ell}{2}$、平面は計量 λ = 2 で測った [`FLAT_EDGE`]）
    pub fn edge_length(&self) -> f64 {
        let ratio = (PI / self.p as f64).cos() / (PI / self.q as f64).sin();
        match self.curvature {
            Curvature::Hyperbolic => 2.0 * ratio.acosh(),
            Curvature::Spherical => 2.0 * ratio.clamp(-1.0, 1.0).acos(),
            Curvature::Flat => 2.0 * FLAT_EDGE,
        }
    }

    /// 点 $z$ を基本の三角形に折り返す（上限 `max` 組。材質の GLSL と同じ手順）
    pub fn fold(&self, z: C, max: u32) -> Fold {
        let shift = self.lattice(z);
        let (mut z, mut wp, mut parity) = (z - shift, -shift, 0u32);
        let (wa, wb) = (PI / self.p as f64, PI / self.q as f64);
        for steps in 0..=max {
            let (z1, k1, w1) = wedge(z, 0.0, 1.0, wa, wp);
            (z, wp) = (z1, w1);
            parity += k1;
            if self.inside(z) {
                return Fold { z, parity: parity % 2, center: wp, steps, done: true };
            }
            if steps == max || !(z.norm_sqr() < 1e300) {
                break;
            }
            let (u, k2, uw) = wedge(self.move_to(self.v, z), self.va, self.vs, wb, self.move_to(self.v, wp));
            (z, wp) = (self.move_from(self.v, u), self.move_from(self.v, uw));
            parity += k2;
            // どちらの扇でも動かなかった: 丸めの分だけ M の外に見えているだけ（3 本の鏡の正しい側にいる）
            if k1 == 0 && k2 == 0 {
                return Fold { z, parity: parity % 2, center: wp, steps, done: true };
            }
        }
        Fold { z, parity: parity % 2, center: wp, steps: max, done: false }
    }
}

/// 2D の画素ごとの敷き詰めの図（[`tiling_line`] が作り、`plot` が [`take_tiling`] で受け取る）
#[derive(Debug, Clone, PartialEq)]
pub struct TilingScene {
    pub tiling: Tiling,
    /// 動かす点 $a$（円板の点。多角形の中心が $a$ に来る: 画素の点に $T_a$ を当ててから折る）
    pub a: C,
    /// 模型（双曲の敷き詰めだけ。平面・球はいつも円板の座標のまま）
    pub model: Model,
}

impl TilingScene {
    /// 画面の点（模型の座標）の折り返し。双曲で円板（上半平面）の外なら None
    pub fn pixel(&self, q: C, max: u32) -> Option<Fold> {
        let t = &self.tiling;
        let z = match (t.curvature, self.model) {
            (Curvature::Hyperbolic, Model::Upper) if q.im > 0.0 => from_upper_half(q),
            (Curvature::Hyperbolic, Model::Upper) => return None,
            (Curvature::Hyperbolic, Model::Disc) if q.norm_sqr() >= 1.0 => return None,
            _ => q,
        };
        Some(t.fold(t.move_to(self.a, z), max))
    }

    /// 材質の uniform の値（`lib.rs` の `tiling_info`。tilingMaterial.ts の `tilingInfo` が読む）:
    /// [g, π/p, π/q, c, r, v の Re, Im, a₁, s, a の Re, Im, 模型（0 円板・1 上半平面）, 折り返しの上限, 内接円の半径, 格子 l₁ の Re, Im, l₂ の Re, Im, p, q]
    pub fn info(&self) -> Vec<f64> {
        let t = &self.tiling;
        vec![
            t.curvature.g(),
            PI / t.p as f64,
            PI / t.q as f64,
            t.c,
            t.r,
            t.v.re,
            t.v.im,
            t.va,
            t.vs,
            self.a.re,
            self.a.im,
            if self.model == Model::Upper { 1.0 } else { 0.0 },
            f64::from(FOLD_LIMIT),
            t.inradius(),
            t.l1.re,
            t.l1.im,
            t.l2.re,
            t.l2.im,
            t.p as f64,
            t.q as f64,
        ]
    }
}

thread_local! {
    /// 今の `plot` の敷き詰めの図（[`tiling_line`] が 2D 表示で入れる）
    static TILING: std::cell::RefCell<Option<TilingScene>> = const { std::cell::RefCell::new(None) };
}

/// [`tiling_line`] が作った図を取り出す（`plot` が、コンパイルの前に空にし、後で受け取る）
pub fn take_tiling() -> Option<TilingScene> {
    TILING.with(|s| s.borrow_mut().take())
}

/// 3 次元の点（双曲面 $x^2 + y^2 - t^2 = -1$・単位球・平面 $t = 0$）
type V3 = [f64; 3];

fn sub3(a: V3, b: V3) -> V3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

fn cross3(a: V3, b: V3) -> V3 {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}

impl Tiling {
    /// 双曲面・球の内積（双曲は $x_1y_1 + x_2y_2 - x_3y_3$）。平面はふつうの内積
    fn form(&self, a: V3, b: V3) -> f64 {
        let s = if self.curvature == Curvature::Hyperbolic { -1.0 } else { 1.0 };
        a[0] * b[0] + a[1] * b[1] + s * a[2] * b[2]
    }

    /// 平面の点を 3 次元へ（双曲 $\frac{(2z,\, 1 + \lvert z\rvert^2)}{1 - \lvert z\rvert^2}$・球 $\frac{(2z,\, 1 - \lvert z\rvert^2)}{1 + \lvert z\rvert^2}$・平面 $(z, 0)$）
    fn lift(&self, z: C) -> V3 {
        let n = z.norm_sqr();
        match self.curvature {
            Curvature::Hyperbolic => [2.0 * z.re / (1.0 - n), 2.0 * z.im / (1.0 - n), (1.0 + n) / (1.0 - n)],
            Curvature::Spherical => [2.0 * z.re / (1.0 + n), 2.0 * z.im / (1.0 + n), (1.0 - n) / (1.0 + n)],
            Curvature::Flat => [z.re, z.im, 0.0],
        }
    }

    /// 3 次元の点を平面へ（双曲・球 $\frac{x_1 + i x_2}{1 + x_3}$）。球の $x_3 = -1$（無限遠）は無限大
    fn drop3(&self, x: V3) -> C {
        match self.curvature {
            Curvature::Flat => C::new(x[0], x[1]),
            // 球の無限遠（南極）は、丸めで 1 + x₃ が 0 にならないので、ここで無限大にする
            Curvature::Spherical if 1.0 + x[2] < 1e-12 => C::new(f64::INFINITY, f64::INFINITY),
            _ => C::new(x[0], x[1]) / (1.0 + x[2]),
        }
    }

    /// 点 $a$ と $b$ を通る測地線についての鏡映
    fn reflect3(&self, a: V3, b: V3, x: V3) -> V3 {
        if self.curvature == Curvature::Flat {
            let d = sub3(b, a);
            let w = sub3(x, a);
            let k = 2.0 * (w[0] * d[0] + w[1] * d[1]) / (d[0] * d[0] + d[1] * d[1]);
            return [a[0] + k * d[0] - w[0], a[1] + k * d[1] - w[1], 0.0];
        }
        let mut n = cross3(a, b);
        if self.curvature == Curvature::Hyperbolic {
            // 双曲面の内積で a・b に直交する向き（J(a × b)。J = diag(1, 1, −1)）
            n[2] = -n[2];
        }
        let k = 2.0 * self.form(x, n) / self.form(n, n);
        [x[0] - k * n[0], x[1] - k * n[1], x[2] - k * n[2]]
    }

    /// 2 点の距離（双曲 $\operatorname{arcosh}(-\langle a, b\rangle)$・球 $\arccos\langle a, b\rangle$・平面は計量 λ = 2 の長さ）
    fn dist3(&self, a: V3, b: V3) -> f64 {
        match self.curvature {
            Curvature::Hyperbolic => (-self.form(a, b)).max(1.0).acosh(),
            Curvature::Spherical => self.form(a, b).clamp(-1.0, 1.0).acos(),
            Curvature::Flat => 2.0 * (a[0] - b[0]).hypot(a[1] - b[1]),
        }
    }

    /// $a$ から $b$ への測地線の点（両端を含む。間隔は `step` 以下）
    fn geodesic3(&self, a: V3, b: V3, step: f64) -> Vec<V3> {
        let l = self.dist3(a, b);
        let n = if self.curvature == Curvature::Flat { 1 } else { ((l / step).ceil() as usize).max(1) };
        let s = |x: f64| match self.curvature {
            Curvature::Hyperbolic => x.sinh(),
            Curvature::Spherical => x.sin(),
            Curvature::Flat => x,
        };
        (0..=n)
            .map(|k| {
                let t = k as f64 / n as f64;
                if l == 0.0 || self.curvature == Curvature::Flat {
                    return [a[0] + t * (b[0] - a[0]), a[1] + t * (b[1] - a[1]), 0.0];
                }
                let (u, w) = (s((1.0 - t) * l) / s(l), s(t * l) / s(l));
                [u * a[0] + w * b[0], u * a[1] + w * b[1], u * a[2] + w * b[2]]
            })
            .collect()
    }
}

/// 幅優先で広げた多角形（[`tiling_polygons`]）
#[derive(Debug, Clone, PartialEq)]
pub struct TilePolygon {
    /// 中心・頂点（円板・平面の座標。球の無限遠は無限大）
    pub center: C,
    pub vertices: Vec<C>,
    /// 同じ頂点と辺の中点の 3 次元の点（双曲面・単位球・平面）
    pub lifted: Vec<V3>,
    pub mids: Vec<V3>,
}

/// 原点の多角形から幅優先で隣へ広げた多角形（中心が原点から距離 `reach` 以内、または `max` 枚まで。球は全部）。
/// 隣の多角形は、辺（頂点と辺の中点を通る測地線）について頂点・中点・中心を映して作る。同じ中心の多角形は 1 枚にする
pub fn tiling_polygons(t: &Tiling, reach: f64, max: usize) -> Vec<TilePolygon> {
    let p = t.p as usize;
    // 覚える頂点の全部の数で枚数を減らす（角の多い多角形は、1 枚でも大きい）
    let max = max.min(4_000_000 / p.max(1)).max(1);
    let rot = |z: C, k: usize| z * C::from_polar(1.0, 2.0 * PI * k as f64 / t.p as f64);
    // 頂点 v_k = v e^{2πik/p}（偏角 π/p + 2πk/p）、辺の中点 m_k = m e^{2πik/p}（v_{k−1} と v_k の間）
    let verts: Vec<V3> = (0..p).map(|k| t.lift(rot(t.v, k))).collect();
    let mids: Vec<V3> = (0..p).map(|k| t.lift(rot(t.m, k))).collect();
    let origin = t.lift(C::new(0.0, 0.0));
    let mut polys: Vec<(V3, Vec<V3>, Vec<V3>)> = vec![(origin, verts, mids)];
    let near = |a: V3, b: V3| {
        let s = 1e-7 * (1.0 + a[0].abs().max(a[1].abs()).max(a[2].abs()));
        (a[0] - b[0]).abs() < s && (a[1] - b[1]).abs() < s && (a[2] - b[2]).abs() < s
    };
    let mut head = 0;
    while head < polys.len() && polys.len() < max {
        let (here, vs, ms) = polys[head].clone();
        head += 1;
        for k in 0..p {
            // 辺 k は v_{k−1}・m_k・v_k（中点を通るので、辺の長さが π の球の月形でも決まる）
            let (a, b) = (vs[k], ms[k]);
            let center = t.reflect3(a, b, here);
            let far = match t.curvature {
                Curvature::Hyperbolic => center[2].acosh() > reach,
                Curvature::Flat => t.dist3(center, origin) > reach,
                Curvature::Spherical => false,
            };
            if far || !center.iter().all(|x| x.is_finite()) || polys.iter().any(|(c, _, _)| near(*c, center)) {
                continue;
            }
            let nv: Vec<V3> = vs.iter().map(|&x| t.reflect3(a, b, x)).collect();
            let nm: Vec<V3> = ms.iter().map(|&x| t.reflect3(a, b, x)).collect();
            polys.push((center, nv, nm));
            if polys.len() >= max {
                break;
            }
        }
    }
    polys
        .into_iter()
        .map(|(c, vs, ms)| TilePolygon { center: t.drop3(c), vertices: vs.iter().map(|&x| t.drop3(x)).collect(), lifted: vs, mids: ms })
        .collect()
}

/// 幅優先で作る多角形の範囲（双曲: 中心が原点から双曲的な距離 5 以内、平面: 計量 λ = 2 で 10 以内、球: 全部）と枚数の上限
pub const TILING_REACH: [f64; 2] = [5.0, 10.0];
pub const TILING_MAX_POLYGONS: usize = 2000;

/// 辺の線の点（3D 表示・書き出し用）。どの辺も 1 回だけ、測地線の点を間隔 π/90 以下で（頂点 → 中点 → 頂点）、辺ごとに NaN で切る。
/// 点は動かしてから（$T_a^{-1}$）模型に写す
pub fn tiling_edges(scene: &TilingScene) -> Vec<[f64; 3]> {
    let t = &scene.tiling;
    let reach = if t.curvature == Curvature::Flat { TILING_REACH[1] } else { TILING_REACH[0] };
    let polys = tiling_polygons(t, reach, TILING_MAX_POLYGONS);
    let mut seen: Vec<V3> = Vec::new();
    let mut out = Vec::new();
    let place = |x: V3| -> Option<[f64; 3]> {
        let z = t.move_from(scene.a, t.drop3(x));
        let w = match (t.curvature, scene.model) {
            (Curvature::Hyperbolic, Model::Upper) => to_upper_half(z),
            _ => z,
        };
        (w.re.is_finite() && w.im.is_finite() && w.norm() < 1e8).then_some([w.re, w.im, 0.0])
    };
    for poly in &polys {
        let k = poly.lifted.len();
        for i in 0..k {
            let mid = poly.mids[i];
            let scale = 1e-7 * (1.0 + mid[2].abs());
            if seen.iter().any(|s| (s[0] - mid[0]).abs() < scale && (s[1] - mid[1]).abs() < scale && (s[2] - mid[2]).abs() < scale) {
                continue;
            }
            seen.push(mid);
            let (a, b) = (poly.lifted[(i + k - 1) % k], poly.lifted[i]);
            let mut pts = t.geodesic3(a, mid, PI / 90.0);
            pts.pop();
            pts.extend(t.geodesic3(mid, b, PI / 90.0));
            for x in pts {
                // 無限遠を通る線（球）は、そこで切る
                match place(x) {
                    Some(v) => out.push(v),
                    None => out.push([f64::NAN; 3]),
                }
            }
            out.push([f64::NAN; 3]);
        }
    }
    out
}

/// 敷き詰めの名前の一言（球は正多面体の名前など）
fn tiling_label(t: &Tiling, model: Model) -> String {
    let (p, q) = (t.p, t.q);
    let polygon = match p {
        2 => "2 角形（月形）".to_string(),
        3 => "正三角形".to_string(),
        4 => "正方形".to_string(),
        6 => "正六角形".to_string(),
        _ => format!("正 {p} 角形"),
    };
    match t.curvature {
        Curvature::Hyperbolic => {
            let area = (p as f64 - 2.0) * PI - 2.0 * PI * p as f64 / q as f64;
            let where_ = if model == Model::Upper { "上半平面" } else { "ポアンカレ円板" };
            format!("敷き詰め {{{p}, {q}}}（双曲平面・{where_}。{polygon}の辺の長さ {}・面積 {}）", text(t.edge_length()), text(area))
        }
        Curvature::Flat => format!("敷き詰め {{{p}, {q}}}（平面・{polygon}）"),
        Curvature::Spherical => {
            let solid = match (p, q) {
                (3, 3) => "正四面体".to_string(),
                (3, 4) => "正八面体".to_string(),
                (4, 3) => "立方体".to_string(),
                (3, 5) => "正二十面体".to_string(),
                (5, 3) => "正十二面体".to_string(),
                (2, q) => format!("月形 {q} 枚"),
                _ => format!("{polygon} 2 枚"),
            };
            format!("敷き詰め {{{p}, {q}}}（球を立体射影・{solid}）")
        }
    }
}

/// 行 `@tiling(p, q)`・`@tiling(p, q, a)` の図（模型は今の [`model`]。双曲の敷き詰めだけに効く）
pub fn tiling_scene(source: &str, params: &Params) -> Result<TilingScene, String> {
    let usage = "tiling(p, q) は、正 p 角形が頂点に q 枚集まる敷き詰めです（動かすなら tiling(p, q, a)）";
    let expr = parse_with(source, &crate::expand::names()).map_err(|e| e.to_string())?;
    let Expr::Op { op, args } = expr else {
        return Err("tiling は、1 行にそれだけを書いてください".into());
    };
    if op != "tiling" {
        return Err("tiling は、1 行にそれだけを書いてください".into());
    }
    if !(2..=3).contains(&args.len()) {
        return Err(format!("{usage}（引数が {} 個あります）", args.len()));
    }
    let count = |e: &Expr, name: &str| -> Result<u64, String> {
        let v = read_value(e, params, usage)?;
        let n = v.re.round();
        // 上限は置かない（f64 で整数として表せる所まで）
        if v.im != 0.0 || (v.re - n).abs() > 1e-9 || n < 2.0 || n > 9.0e15 {
            return Err(format!("tiling(p, q) の {name} は 2 以上の整数にしてください（{name} = {}）", point_text(v)));
        }
        Ok(n as u64)
    };
    let (p, q) = (count(&args[0], "p")?, count(&args[1], "q")?);
    let t = Tiling::new(p, q)?;
    let hyperbolic = t.curvature == Curvature::Hyperbolic;
    let model = if hyperbolic { model() } else { Model::Disc };
    let a = match args.get(2) {
        None => C::new(0.0, 0.0),
        Some(e) if hyperbolic => read_point(e, params, "tiling(p, q, a) の a は点（複素数か組 (x, y)）で書いてください", model)?,
        Some(e) => read_complex(e, params, "tiling(p, q, a) の a は点（複素数か組 (x, y)）で書いてください")?,
    };
    Ok(TilingScene { tiling: t, a, model })
}

/// 描く行 `@tiling(p, q)`・`@tiling(p, q, a)`（文書 3 の Y1・D11。1 行にそれだけ）。2D 表示なら画素ごとの図（[`TilingScene`]）を
/// [`take_tiling`] で `plot` に渡し、図形のメッシュは作らない。3D 表示では辺の線（`Plot::Points`）
pub fn tiling_line(source: &str, params: &Params) -> Result<crate::equation::Plot, String> {
    let scene = tiling_scene(source, params)?;
    let t = &scene.tiling;
    let hyperbolic = t.curvature == Curvature::Hyperbolic;
    crate::expand::set_kind(tiling_label(t, scene.model));
    if !hyperbolic && model() == Model::Upper {
        crate::expand::add_note("上半平面の模型は双曲平面の敷き詰めだけに効きます（平面・球の敷き詰めはそのまま描きます）");
    }
    // 頂点が縁に近すぎると、32 ビットの GPU では頂点の折り返しの桁が落ちる
    if hyperbolic && 1.0 - t.v.norm() < 1e-5 {
        crate::expand::add_note("p・q が大きく頂点が円板の縁に近いので、GPU（32 ビット）では頂点の近くが粗く・灰色になります");
    }
    if crate::equation::flat_view() {
        TILING.with(|s| *s.borrow_mut() = Some(scene));
        return Ok(crate::equation::Plot::Multi(Vec::new()));
    }
    Ok(crate::equation::Plot::Points { points: tiling_edges(&scene), line: true, sequence: None })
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
