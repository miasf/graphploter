//! 1 変数の不定積分の図: 曲線の族 $y=P(x)+C$（2D）・$z=P(x)+C$（3D。$y=0$ の平面）と、⚙ の向きの場。
//!
//! - 太い線は $C$ の 1 つ（⚙ の `primC`。条件の行・$C$ のスライダーで決まっていれば、その値）。薄い線は、$C$ を等しい間隔で変えたもの
//! - 定義域が分かれていれば、区間ごとに線を切る。定数が区間ごとに決まっていれば、太い線もそれぞれの高さ
//! - 原始関数の式が無い・途中で切れる式しか無いときは、区間の中を端から端へ積み上げた値で描く（近似と書く）

use crate::exact::term::Term;
use super::Curves;
use crate::parser::Expr;
use crate::scene::{Knob, Layer, Role, Scene, BREAK, P3};
use crate::views::Row;
use num_complex::Complex64;

/// 薄い線を、太い線の上下に並べる数（窓に入る分だけ描く）
const AROUND: i64 = 60;

/// きりのよい間隔（1・2・5 の 10 のべき倍）
fn nice(v: f64) -> f64 {
    let p = 10f64.powf(v.log10().floor());
    let m = v / p;
    p * if m < 1.5 { 1.0 } else if m < 3.5 { 2.0 } else if m < 7.5 { 5.0 } else { 10.0 }
}

fn number(v: f64) -> String {
    let r = (v * 100.0).round() / 100.0;
    crate::critical::num_text(if r == 0.0 { 0.0 } else { r })
}

fn along(row: &Row, e: &Expr, var: &str, xs: &[f64]) -> Result<Vec<f64>, String> {
    Ok(values(&row.compile(e, &[var])?, xs))
}

fn values(p: &crate::eval::Program, xs: &[f64]) -> Vec<f64> {
    let mut out = vec![0.0; xs.len()];
    for (chunk, o) in xs.chunks(4096).zip(out.chunks_mut(4096)) {
        let mut values = vec![Complex64::new(0.0, 0.0); chunk.len()];
        p.eval_batch(&[chunk], &mut values);
        values.iter().zip(o).for_each(|(v, o)| *o = crate::eval::as_real(*v));
    }
    out
}

/// 区間の端のそばに足す点の数
const NEAR: usize = 17;

/// 区間の中の点（端のそばは細かく: ln|x| の縦の線）
fn samples(lo: f64, hi: f64, n: usize) -> Vec<f64> {
    let w = hi - lo;
    let mut xs: Vec<f64> = (0..=n).map(|k| lo + w * k as f64 / n as f64).collect();
    for k in 1..=NEAR as i32 {
        let d = w / n as f64 * 0.5f64.powi(k);
        xs.extend([lo + d, hi - d]);
    }
    xs.sort_by(f64::total_cmp);
    xs.dedup();
    xs
}

/// 端のそばの細かい点（[`samples`] で足した [`NEAR`] 個。画面の 1 点より狭い所）で、端へ向かう動きが逆へ戻れば、桁落ちした値なので、そこから端までを除く
/// （$\ln\left|\frac1{\cos x}+\tan x\right|$ の $\infty-\infty$）
fn astray(ys: &mut [f64]) {
    let n = ys.len();
    let mut cut = |at: &dyn Fn(usize) -> usize| {
        if let Some(k) = (0..=NEAR.min(n.saturating_sub(3))).rev().find(|k| (ys[at(*k)] - ys[at(k + 1)]) * (ys[at(k + 1)] - ys[at(k + 2)]) < 0.0) {
            (0..=k).for_each(|k| ys[at(k)] = f64::NAN);
        }
    };
    if n >= 3 {
        cut(&|k| k);
        cut(&|k| n - 1 - k);
    }
}

/// 曲線を、縦の窓 `low`〜`high` で切った線
fn traced(xs: &[f64], ys: &[f64], c: f64, low: f64, high: f64, at: &dyn Fn(f64, f64) -> P3, out: &mut Vec<P3>) {
    let mut before: Option<(f64, f64)> = None;
    let mut inside = false;
    for (x, y) in xs.iter().zip(ys) {
        let y = y + c;
        if !y.is_finite() {
            if inside {
                out.push(BREAK);
            }
            (before, inside) = (None, false);
            continue;
        }
        let now = (low..=high).contains(&y);
        let cross = |(a, b): (f64, f64), edge: f64| (a + (x - a) * (edge - b) / (y - b), edge);
        match (before, inside, now) {
            (Some(p), false, true) => out.push({
                let q = cross(p, if p.1 < low { low } else { high });
                at(q.0, q.1)
            }),
            (Some(p), true, false) => {
                let q = cross(p, if y < low { low } else { high });
                out.extend([at(q.0, q.1), BREAK]);
            }
            _ => {}
        }
        if now {
            out.push(at(*x, y));
        }
        (before, inside) = (Some((*x, y)), now);
    }
    if inside {
        out.push(BREAK);
    }
}

/// 曲線の族の絵。中身が点・行列（成分の並び）なら None
pub(super) fn scene(row: &Row, c: &Curves) -> Result<Option<Scene>, String> {
    let name = crate::expand::screen_name(&c.var);
    let up = if row.flat { "y" } else { "z" };
    let formula = c.base.term.as_ref().map(crate::forms::shown).filter(|t| t.chars().count() <= 60);
    let zero = c.base.term.as_ref().is_some_and(Term::is_zero);
    let title = match (&c.name, &formula) {
        (Some(n), Some(_)) if zero => format!("不定積分 {}({name}) = C", crate::expand::screen_name(n)),
        (None, Some(_)) if zero => "不定積分 C（定数関数の全体）".to_string(),
        (Some(n), Some(p)) => format!("不定積分 {}({name}) = {p} + C", crate::expand::screen_name(n)),
        (Some(n), None) => format!("不定積分 {}({name})", crate::expand::screen_name(n)),
        (None, Some(p)) => format!("不定積分 {p} + C"),
        (None, None) => "不定積分".into(),
    };
    let mut scene = Scene::new(format!("{title}（曲線の族）"));
    if !row.draw {
        return Ok(Some(scene));
    }
    let given = c.constants();
    let (x0, x1) = (row.view[0], row.view[1]);
    let spans = match &c.base.domain {
        Some(d) => d.shown(x0, x1),
        None => vec![(x0, x1)],
    };
    let here: Vec<Option<Term>> = spans.iter().map(|(a, b)| c.constant_at((a + b) / 2.0)).collect();
    let fixed = given.iter().chain(&here).any(Option::is_some);
    let shift = match &c.shift {
        Some(t) => row.number(t, "足す定数")?,
        None => 0.0,
    };
    // C のスライダー・足した数があれば、太い線はその値から
    let chosen = if fixed { 0.0 } else { shift + row.settings.number("primC", 0.0) };
    let value = |t: &Option<Term>| match t {
        Some(t) => row.number(&crate::forms::engine_text(t).ok_or("積分定数を計算できません")?, "積分定数"),
        None => Ok(chosen),
    };
    let constants: Vec<f64> = given.iter().map(value).collect::<Result<_, String>>()?;

    let (y0, y1) = if row.flat { (row.view[2], row.view[3]) } else { (row.view[4], row.view[5]) };
    let height = y1 - y0;
    let (low, high) = (y0 - height * 0.02, y1 + height * 0.02);
    let at = |x: f64, y: f64| row.place(&if row.flat { [x, y, 0.0] } else { [x, 0.0, y] });

    let body = row.expanded(&super::named::parsed(&c.body).ok_or("積分の中身を読めません")?)?;
    let [body] = body.as_slice() else { return Ok(None) };
    let n = if row.coarse { 160 } else { 640 };
    let primitive = match (&c.base.term, super::named::parsed(&c.base.text)) {
        (Some(_), Some(e)) => row.expanded(&e).ok().and_then(|v| v.into_iter().next()),
        _ => None,
    };
    let mut traces: Vec<(Vec<f64>, Vec<f64>, f64)> = Vec::new();
    for ((lo, hi), known) in spans.into_iter().zip(&here) {
        let n = ((n as f64 * (hi - lo) / (x1 - x0)).ceil() as usize).clamp(24, n);
        let xs = samples(lo, hi, n);
        let mut ys = match &primitive {
            Some(p) => along(row, p, &c.var, &xs)?,
            None => piled(row, c, body, &xs)?,
        };
        astray(&mut ys);
        traces.push((xs, ys, value(known)?));
    }
    let real = traces.iter().flat_map(|t| &t.1).copied().filter(|y| y.is_finite());
    let (least, most) = real.fold((f64::INFINITY, f64::NEG_INFINITY), |(a, b), y| (a.min(y), b.max(y)));
    let step = nice(height / if row.flat { 18.0 } else { 9.0 });
    let mut faint: Vec<P3> = Vec::new();
    if least.is_finite() {
        let from = (((low - most) / step).ceil() as i64).max(-AROUND);
        let to = (((high - least) / step).floor() as i64).min(AROUND);
        for k in from..=to {
            for (xs, ys, _) in &traces {
                traced(xs, ys, k as f64 * step, low, high, &at, &mut faint);
            }
        }
    }
    scene.line(Layer::new(Role::Faint, &faint).named(&format!("C を {} ずつ変えた曲線", number(step))));
    let mut thick: Vec<P3> = Vec::new();
    for (xs, ys, value) in &traces {
        traced(xs, ys, *value, low, high, &at, &mut thick);
    }
    let shown = if fixed { "条件で決まった曲線".to_string() } else { format!("C = {}", number(chosen)) };
    scene.line(Layer::new(Role::Main, &thick).named(&shown));
    if row.settings.on("primSlopes", false) {
        let field = slopes(row, body, &c.var, [x0, x1, y0, y1], &at)?;
        scene.line(Layer::new(Role::Result, &field).named("向きの場（傾き f の短い線）"));
    }

    let formula = |v: &f64| number(*v);
    let first = match (fixed, given.iter().all(Option::is_some)) {
        (true, _) if given.is_empty() => format!("条件の行で決まるのは、その点の入る区間の C だけ。ほかの区間の太い線は C = {}。薄い線は C を {} ずつ変えたもの", number(chosen), number(step)),
        (false, _) => format!("太い線は C = {}、薄い線は C を {} ずつ変えたもの", number(chosen), number(step)),
        (true, true) if constants.len() == 1 => format!("条件の行から C = {}（太い線）。薄い線は C を {} ずつ変えたもの", formula(&constants[0]), number(step)),
        (true, _) => {
            let words = c.base.domain.as_ref().map(|d| d.words(&name)).unwrap_or_default();
            let list: Vec<String> = given.iter().zip(&constants).zip(words).map(|((t, v), w)| if t.is_some() { format!("{w} では C = {}", formula(v)) } else { format!("{w} の C は決まっていない（太い線は 0）") }).collect();
            format!("条件の行から、{}。薄い線は C を {} ずつ変えたもの", list.join("、"), number(step))
        }
    };
    scene.note(first);
    if let Some(d) = c.base.domain.as_ref().and_then(|d| d.note(&name)) {
        scene.note(d);
    }
    if primitive.is_none() {
        scene.note(c.base.broken.unwrap_or("原始関数の式が見つからないので、数値で積分した曲線です（近似）"));
    }
    if let Some(x) = jump(row, body, &c.var, c.base.domain.as_ref().map_or(vec![(x0, x1)], |d| d.shown(x0, x1)))? {
        scene.note(format!("被積分関数が跳ぶ点（{name} = {} など）では微分できないので、F′ = f となる関数は、その点をまたいではありません。図は、積み上げた値（ほかの点では微分が中身と同じ）", number(x)));
    }
    if !matches!(c.var.as_str(), "x") {
        scene.note(format!("横の軸に {name}、縦の軸に関数の値をとっています"));
    }
    if traces.is_empty() {
        scene.note(format!("表示範囲の {name} では、被積分関数に実数の値がありません"));
    }
    let _ = up;
    scene.knobs.push(Knob { key: "primC", name: "C".into(), value: if fixed { constants.first().copied().unwrap_or(0.0) } else { chosen - shift }, slider: fixed.then(|| "条件の行".to_string()) });
    scene.knobs.push(Knob { key: "primSpan", name: "C".into(), value: nice(height / 2.0) * 2.0, slider: None });
    Ok(Some(scene))
}

/// 中身が、定義域の 1 つの区間の中で跳ぶ点（⌊x⌋・sign x・場合分け。導関数は中間の値を飛ばせないので、跳ぶ関数は導関数でない）
fn jump(row: &Row, body: &Expr, var: &str, spans: Vec<(f64, f64)>) -> Result<Option<f64>, String> {
    const N: usize = 400;
    // 1 点ずつ何千回も見るので、命令列は 1 回だけ作る（数値の積分を開いた式は長い）
    let body = row.compile(body, &[var])?;
    for (lo, hi) in spans {
        let xs: Vec<f64> = (0..N).map(|k| lo + (hi - lo) * (k as f64 + 0.5) / N as f64).collect();
        let ys = values(&body, &xs);
        // 0 に近い点から
        let mut order: Vec<usize> = (1..N).collect();
        order.sort_by(|a, b| xs[*a].abs().total_cmp(&xs[*b].abs()));
        for k in order {
            let first = (ys[k] - ys[k - 1]).abs();
            if !first.is_finite() || first < 1e-3 * (1.0 + ys[k].abs()) {
                continue;
            }
            // 半分ずつ狭めても差が縮まらなければ、跳び
            let (mut a, mut b, mut p, mut q) = (xs[k - 1], xs[k], ys[k - 1], ys[k]);
            for _ in 0..40 {
                let m = (a + b) / 2.0;
                let v = values(&body, &[m])[0];
                if !v.is_finite() {
                    break;
                }
                if (v - p).abs() >= (q - v).abs() { (b, q) = (m, v) } else { (a, p) = (m, v) }
            }
            // 狭めるほど大きくなるのは、跳びでなく限りなく大きくなる点（極）
            if (q - p).abs() > 0.3 * first && (q - p).abs() < 3.0 * first {
                return Ok(Some((a + b) / 2.0));
            }
        }
    }
    Ok(None)
}

/// 中身を、区間の左から右へ積み上げた値。0（区間に無ければ真ん中）で 0
fn piled(row: &Row, c: &Curves, body: &Expr, xs: &[f64]) -> Result<Vec<f64>, String> {
    const G: [(f64, f64); 4] = [(-0.861_136_311_594_052_6, 0.347_854_845_137_453_85), (-0.339_981_043_584_856_26, 0.652_145_154_862_546_1), (0.339_981_043_584_856_26, 0.652_145_154_862_546_1), (0.861_136_311_594_052_6, 0.347_854_845_137_453_85)];
    const PARTS: usize = 3;
    let mut points = Vec::with_capacity(xs.len() * 4 * PARTS);
    for w in xs.windows(2) {
        let h = (w[1] - w[0]) / PARTS as f64;
        points.extend((0..PARTS).flat_map(|k| G.map(|(x, _)| w[0] + h * (k as f64 + 0.5 + x / 2.0))));
    }
    let values = along(row, body, &c.var, &points)?;
    let steps: Vec<f64> = xs.windows(2).zip(values.chunks(4 * PARTS)).map(|(w, v)| v.iter().enumerate().map(|(i, y)| y * G[i % 4].1).sum::<f64>() * (w[1] - w[0]) / PARTS as f64 / 2.0).collect();
    let (lo, hi) = (xs[0], xs[xs.len() - 1]);
    let zero = if lo <= 0.0 && 0.0 <= hi { 0.0 } else { (lo + hi) / 2.0 };
    let start = xs.iter().position(|x| *x >= zero).unwrap_or(0);
    let mut out = vec![0.0; xs.len()];
    for k in start + 1..xs.len() {
        out[k] = out[k - 1] + steps[k - 1];
    }
    for k in (0..start).rev() {
        out[k] = out[k + 1] - steps[k];
    }
    // 始めの点が、ちょうど 0 でなければ、その間の分をずらす
    if start > 0 && xs[start] > zero {
        let part = steps[start - 1] * (xs[start] - zero) / (xs[start] - xs[start - 1]);
        out.iter_mut().for_each(|y| *y += part);
    }
    Ok(out)
}

/// 向きの場: 点 $(x,y)$ を通る、傾き $f(x)$ の短い線
fn slopes(row: &Row, body: &Expr, var: &str, [x0, x1, y0, y1]: [f64; 4], at: &dyn Fn(f64, f64) -> P3) -> Result<Vec<P3>, String> {
    const ACROSS: usize = 24;
    let gap = (x1 - x0) / ACROSS as f64;
    let xs: Vec<f64> = (0..ACROSS).map(|k| x0 + gap * (k as f64 + 0.5)).collect();
    let rows = (((y1 - y0) / gap).round() as usize).clamp(4, 60);
    let up = (y1 - y0) / rows as f64;
    let mut out = Vec::new();
    for (x, f) in xs.iter().zip(along(row, body, var, &xs)?).filter(|(_, f)| f.is_finite()) {
        let size = (f * f + 1.0).sqrt();
        let (dx, dy) = (0.36 * gap / size, 0.36 * gap * f / size);
        for j in 0..rows {
            let y = y0 + up * (j as f64 + 0.5);
            out.extend([at(x - dx, y - dy), at(x + dx, y + dy), BREAK]);
        }
    }
    Ok(out)
}
