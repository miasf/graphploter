//! 劣微分 $\partial f(a)$ の行の図（文書 41 の CG7）: とがった点を支える直線の束（2 変数は平面）と、つかんで回せる 1 本。
//!
//! 行の文は、もう集合に書き直してある（`derivatives/subgradient.rs`）。何の劣微分だったかと傾きの範囲は、そこが覚えておいた
//! [`Support`] から取り、ここでは描くだけ（範囲を数え直さない）。
//!
//! - 1 変数: 支えられる傾きの直線が通る所を塗る。傾き `slope` の 1 本を、直線の上の点をつかんで回す。支えられない傾きでは、$f$ が直線より下へ
//!   出る所を塗り、いちばん深い点を文に書く
//! - 2 変数の 3D: 傾き (`slope`, `slope2`) の平面の一部。支えられない所は、平面のうち $f$ が下にある所を別の色に
//! - 2 変数の 2D: 傾きの集合（今までの領域の図）の上で、点 $(s_1,s_2)$ をつかむ
//!
//! 集合の図（`lines.rs`・領域の道）が描いた後に、[`decorate`] が足す。⚙: `slope`・`slope2`（傾き）・`prop`（偽なら足さない）

use super::convexity::together;
use super::{Row, Shaped};
use crate::derivatives::subgradient::{picture_of, Support, Supports};
use crate::eval::Program;
use crate::scene::{InputPoint, Label, Layer, Role, Scene, Write, BREAK, P3};

/// 曲線の標本の数と、平面の一部のマスの数（1 辺）
const SAMPLES: usize = 480;
const GRID: usize = 40;
/// 束の中に描く直線の数
const RIBS: usize = 5;

fn short(v: f64) -> String {
    super::table::number_text((v * 1e4).round() / 1e4 + 0.0)
}

/// 行の全体が $\partial f(a)$ なら、集合の図に足す
pub(crate) fn decorate(row: &Row, feature: &'static str, shaped: Shaped) -> Result<(&'static str, Shaped), String> {
    let Some(s) = picture_of(row.source).filter(|_| row.draw && row.settings.on("prop", true)) else { return Ok((feature, shaped)) };
    if s.at.len() == 2 && !row.flat {
        // 傾きの集合は平面の図なので、3D では平面だけを描く
        let mut out = planes(row, &s)?;
        out.kind = "支える平面の傾きの集合".into();
        crate::textbook::explain(row.source);
        return Ok(("support", Shaped::Scene(out)));
    }
    let scene = if s.at.len() == 1 { lines(row, &s)? } else { dots(row, &s)? };
    Ok(match shaped {
        Shaped::No => ("support", Shaped::Over(scene)),
        Shaped::Scene(a) => (feature, Shaped::Scene(together(a, scene))),
        Shaped::Over(a) => (feature, Shaped::Over(together(a, scene))),
        other => (feature, other),
    })
}

/// 傾き `s` が、支える傾きの集合に入るか
fn holds(set: &Supports, s: &[f64]) -> bool {
    let near = |a: f64, b: f64| 1e-9 * (1.0 + a.abs().max(b.abs()));
    match set {
        Supports::Empty => false,
        Supports::Between(l, h) => s[0] >= l - near(*l, s[0]).min(1.0) && s[0] <= h + near(*h, s[0]).min(1.0),
        Supports::Hull(v) => {
            let size = v.iter().flatten().fold(1.0f64, |m, c| m.max(c.abs()));
            let turn = |a: &[f64; 2], b: &[f64; 2]| (b[0] - a[0]) * (s[1] - a[1]) - (b[1] - a[1]) * (s[0] - a[0]);
            match v.as_slice() {
                [p] => (p[0] - s[0]).hypot(p[1] - s[1]) <= 1e-9 * size,
                [a, b] => {
                    let along = (b[0] - a[0]) * (s[0] - a[0]) + (b[1] - a[1]) * (s[1] - a[1]);
                    let long = (b[0] - a[0]).powi(2) + (b[1] - a[1]).powi(2);
                    turn(a, b).abs() <= 1e-9 * size * size && along >= -1e-9 * long && along <= long * (1.0 + 1e-9)
                }
                v => (0..v.len()).all(|k| turn(&v[k], &v[(k + 1) % v.len()]) >= -1e-9 * size * size),
            }
        }
        Supports::Oval(c, [a, b, d]) => {
            let (u, v) = (s[0] - c[0], s[1] - c[1]);
            d * u * u - 2.0 * b * u * v + a * v * v <= (a * d - b * b) * (1.0 + 1e-9)
        }
    }
}

/// ⚙ に傾きが無いときの傾き: 集合の中で、真ん中から少し外した所（真ん中は軸と重なることが多い）
fn first(set: &Supports) -> [f64; 2] {
    match set {
        Supports::Empty => [0.0, 0.0],
        Supports::Between(l, h) => [match (l.is_finite(), h.is_finite()) {
            (true, true) => l + 0.75 * (h - l),
            (true, false) => l + 1.0,
            (false, true) => h - 1.0,
            _ => 0.0,
        }, 0.0],
        Supports::Hull(v) => {
            let mean = [0, 1].map(|k| v.iter().map(|p| p[k]).sum::<f64>() / v.len().max(1) as f64);
            let far = v.iter().max_by(|a, b| (a[0] + a[1]).total_cmp(&(b[0] + b[1]))).copied().unwrap_or(mean);
            [0, 1].map(|k| 0.5 * (mean[k] + far[k]))
        }
        Supports::Oval(c, [a, ..]) => [c[0] + 0.5 * a.sqrt(), c[1]],
    }
}

/// 傾きの文字と、支えるかどうかの 1 行。どちらのときも、折り返さない短さにする（つかんで動かす間、下の行を動かさない）。
/// 支えないときは、f が直線（平面）より下へ出る点を 1 つ挙げる
fn told(slope: &str, good: bool, deepest: Option<(String, f64, f64)>, what: &str) -> String {
    match (good, deepest) {
        (true, _) => format!("傾き {slope}: 支える（いつも f ≥ {what}）"),
        (false, Some((at, f, l))) => format!("傾き {slope}: 支えない。f({at}) = {} < {}", short(f), short(l)),
        (false, None) => format!("傾き {slope}: 支えない（図の外で）"),
    }
}

/// つかめることの 1 行（支えるものが 1 つも無いときは、そのこと）
fn hint(set: &Supports, what: &str) -> String {
    if *set == Supports::Empty { format!("この点を支える{what}は 1 つもありません（つかんで回して確かめられます）") } else { format!("色の付いた所が、支える{what}の通る所。点をつかんで回せます") }
}

fn values(p: &Program, xs: &[&[f64]]) -> Vec<f64> {
    let mut out = vec![f64::NAN; xs[0].len()];
    p.eval_batch_real(xs, &mut out);
    out
}

fn one(row: &Row, s: &Support, names: &[&str]) -> Result<Program, String> {
    row.program(&format!("{}({})", s.name, names.join(",")), names)?.into_iter().next().ok_or_else(|| "内部エラー: 劣微分の関数".into())
}

/// 1 変数: 直線の束
fn lines(row: &Row, s: &Support) -> Result<Scene, String> {
    let f = one(row, s, &["x"])?;
    let a = s.at[0];
    let fa = values(&f, &[&[a]])[0];
    let (left, right, low, high) = (row.view[0], row.view[1], row.view[2], row.view[3]);
    let tall = (high - low).abs();
    let at = |x: f64, y: f64| row.place(&[x, y.clamp(low - 4.0 * tall, high + 4.0 * tall), 0.0]);
    let mut out = Scene::default();
    // 縦の直線は、画面では急な直線で
    let steep = 40.0 * tall / (right - left);
    let slope = row.settings.number("slope", first(&s.slopes)[0]);
    let reach = [left.min(a), right.max(a)];
    let through = |m: f64| -> [P3; 3] {
        // 画面の上下の端で切る
        let far = |x: f64| if m == 0.0 { x } else { let limit = 4.0 * tall / m.abs(); x.clamp(a - limit, a + limit) };
        let (p, q) = (far(reach[0]), far(reach[1]));
        [at(p, fa + m * (p - a)), at(q, fa + m * (q - a)), BREAK]
    };
    if let Supports::Between(l, h) = s.slopes {
        let (l, h) = (l.max(-steep), h.min(steep));
        // 束の通る所（点の左と右のくさび）
        let mut wedge = Vec::new();
        for x in reach {
            // くさびの上下の端を、画面の外の少し先で切る
            let n = 24;
            for k in 0..n {
                let (p, q) = (a + (x - a) * k as f64 / n as f64, a + (x - a) * (k + 1) as f64 / n as f64);
                let c = [at(p, fa + l * (p - a)), at(q, fa + l * (q - a)), at(q, fa + h * (q - a)), at(p, fa + h * (p - a))];
                wedge.extend([c[0], c[1], c[2], c[0], c[2], c[3]]);
            }
        }
        out.fill(Layer::new(Role::Aux, &wedge).tone(1).named("支える直線の通る所"));
        let ribs: Vec<P3> = (0..=RIBS + 1).flat_map(|k| through(l + (h - l) * k as f64 / (RIBS + 1) as f64)).collect();
        out.line(Layer::new(Role::Faint, &ribs).tone(1));
        let ends: Vec<P3> = [l, h].into_iter().flat_map(through).collect();
        out.line(Layer::new(Role::Aux, &ends).tone(1));
    }
    // f が直線より下へ出る所
    let good = holds(&s.slopes, &[slope]);
    let mut deepest = None;
    if !good {
        let xs: Vec<f64> = (0..=SAMPLES).map(|k| left + (right - left) * k as f64 / SAMPLES as f64).collect();
        let ys = values(&f, &[&xs]);
        let line = |x: f64| fa + slope * (x - a);
        let mut under = Vec::new();
        for k in 0..SAMPLES {
            let ([x0, x1], [y0, y1]) = ([xs[k], xs[k + 1]], [ys[k], ys[k + 1]]);
            let (d0, d1) = (line(x0) - y0, line(x1) - y1);
            if d0.is_finite() && d1.is_finite() && (d0 > 0.0 || d1 > 0.0) {
                // 交わる所で切る
                let m = x0 + (x1 - x0) * (d0 / (d0 - d1)).clamp(0.0, 1.0);
                let (p, q) = if d0 <= 0.0 { (m, x1) } else if d1 <= 0.0 { (x0, m) } else { (x0, x1) };
                let g = |x: f64| y0 + (y1 - y0) * (x - x0) / (x1 - x0);
                let c = [at(p, g(p)), at(q, g(q)), at(q, line(q)), at(p, line(p))];
                under.extend([c[0], c[1], c[2], c[0], c[2], c[3]]);
            }
        }
        if !under.is_empty() {
            out.fill(Layer::new(Role::Warn, &under));
        }
        // 例に挙げる点は、読みやすい所（整数・半分）を先に
        let nice = (left.ceil() as i64 * 2..=right.floor() as i64 * 2).map(|k| k as f64 / 2.0).take(400);
        let all: Vec<f64> = nice.chain(xs).collect();
        let ys = values(&f, &[&all]);
        let deep = |k: usize| line(all[k]) - ys[k];
        let visible = |k: usize| deep(k) > 1e-9 * (1.0 + fa.abs()) && line(all[k]) >= low && line(all[k]) <= high;
        let whole = all.len() - SAMPLES - 1;
        deepest = (0..whole).filter(|k| visible(*k)).max_by(|a, b| deep(*a).total_cmp(&deep(*b))).or_else(|| (whole..all.len()).filter(|k| visible(*k)).max_by(|a, b| deep(*a).total_cmp(&deep(*b)))).map(|k| (short(all[k]), ys[k], line(all[k])));
    }
    out.line(Layer::new(if good { Role::Result } else { Role::Warn }, &through(slope)));
    out.point(Layer::new(Role::Closed, &[at(a, fa)]));
    // つかむ点は、傾きが急でも画面の中に
    let away = 0.22 * (right - left);
    let away = if slope.abs() * away > 0.4 * tall { 0.4 * tall / slope.abs() } else { away };
    let away = if a + away > right && a - away > left { -away } else { away };
    let held = [a + away, fa + slope * away];
    // 範囲は、画面が傾きを丸める刻みの元にもなる
    let most = 4.0 * tall / away.abs();
    let write = Write::Slide { key: "slope".into(), value: slope, slope: [0.0, 1.0 / away, 0.0], range: (slope - most, slope + most), around: false };
    out.handles.push(InputPoint { at: at(held[0], held[1]), write: [Write::None, write, Write::None], within: None });
    out.note(told(&short(slope), good, deepest, "直線"));
    out.note(hint(&s.slopes, "直線"));
    Ok(out)
}

/// 2 変数の、傾きの点（2D）
fn dots(row: &Row, s: &Support) -> Result<Scene, String> {
    let m = first(&s.slopes);
    let slope = [row.settings.number("slope", m[0]), row.settings.number("slope2", m[1])];
    let mut out = Scene::default();
    let good = holds(&s.slopes, &slope);
    let at = row.place(&[slope[0], slope[1], 0.0]);
    out.point(Layer::new(if good { Role::Result } else { Role::Warn }, &[at]));
    out.labels.push(Label { at, text: format!("傾き ({}, {})", short(slope[0]), short(slope[1])), role: Role::Main });
    out.handles.push(InputPoint { at, write: [Write::Setting("slope".into()), Write::Setting("slope2".into()), Write::None], within: None });
    let deepest = if good { None } else { under(row, s, slope, 0.5 * (row.view[1] - row.view[0]))?.1 };
    out.note(told(&format!("({}, {})", short(slope[0]), short(slope[1])), good, deepest, "平面"));
    out.note("横と縦は、平面の x 方向と y 方向の傾き。点をつかんで動かせます（3D にすると、平面が見えます）");
    Ok(out)
}

/// 平面より f が下にあるマス（点のまわり `size`。[`GRID`] × [`GRID`] の真偽）と、いちばん深い点
#[allow(clippy::type_complexity)]
fn under(row: &Row, s: &Support, slope: [f64; 2], size: f64) -> Result<(Vec<bool>, Option<(String, f64, f64)>), String> {
    let f = one(row, s, &["x", "y"])?;
    let (a, b) = (s.at[0], s.at[1]);
    let fa = values(&f, &[&[a], &[b]])[0];
    let plane = |x: f64, y: f64| fa + slope[0] * (x - a) + slope[1] * (y - b);
    let place = |k: f64| -size + 2.0 * size * k / GRID as f64;
    let cells: Vec<(f64, f64)> = (0..GRID * GRID).map(|k| (a + place((k % GRID) as f64 + 0.5), b + place((k / GRID) as f64 + 0.5))).collect();
    let deep = |list: &[(f64, f64)]| -> Vec<f64> {
        let (xs, ys): (Vec<f64>, Vec<f64>) = list.iter().copied().unzip();
        values(&f, &[&xs, &ys]).iter().zip(list).map(|(v, (x, y))| plane(*x, *y) - v).collect()
    };
    let slack = 1e-9 * (1.0 + fa.abs());
    let bad: Vec<bool> = deep(&cells).iter().map(|d| *d > slack).collect();
    // 例に挙げる点は、読みやすい所を先に
    let near = |c: f64| ((c - size).ceil() as i64..=(c + size).floor() as i64).take(60).map(|k| k as f64).collect::<Vec<_>>();
    let whole: Vec<(f64, f64)> = near(a).iter().flat_map(|x| near(b).iter().map(|y| (*x, *y)).collect::<Vec<_>>()).collect();
    let find = |list: &[(f64, f64)]| -> Option<(String, f64, f64)> {
        let d = deep(list);
        let k = (0..list.len()).filter(|k| d[*k] > slack).max_by(|p, q| d[*p].total_cmp(&d[*q]))?;
        let (x, y) = list[k];
        Some((format!("{}, {}", short(x), short(y)), plane(x, y) - d[k], plane(x, y)))
    };
    Ok((bad, find(&whole).or_else(|| find(&cells))))
}

/// 2 変数: 平面（3D）
fn planes(row: &Row, s: &Support) -> Result<Scene, String> {
    let m = first(&s.slopes);
    let slope = [row.settings.number("slope", m[0]), row.settings.number("slope2", m[1])];
    let f = one(row, s, &["x", "y"])?;
    let (a, b) = (s.at[0], s.at[1]);
    let fa = values(&f, &[&[a], &[b]])[0];
    let size = 0.35 * (row.view[1] - row.view[0]);
    let mut out = Scene::default();
    let good = holds(&s.slopes, &slope);
    let (bad, deepest) = under(row, s, slope, size)?;
    let at = |m: [f64; 2], u: f64, v: f64| row.place(&[a + u, b + v, fa + m[0] * u + m[1] * v]);
    let place = |k: usize| -size + 2.0 * size * k as f64 / GRID as f64;
    let mut sheets: [Vec<P3>; 2] = Default::default();
    for k in 0..GRID * GRID {
        let (i, j) = (k % GRID, k / GRID);
        let c = [at(slope, place(i), place(j)), at(slope, place(i + 1), place(j)), at(slope, place(i + 1), place(j + 1)), at(slope, place(i), place(j + 1))];
        sheets[usize::from(bad[k] && !good)].extend([c[0], c[1], c[2], c[0], c[2], c[3]]);
    }
    if !sheets[0].is_empty() {
        out.fill(Layer::new(Role::Main, &sheets[0]).tone(1).named("傾き s の平面"));
    }
    if !sheets[1].is_empty() {
        out.fill(Layer::new(Role::Warn, &sheets[1]));
    }
    let edge = |m: [f64; 2]| -> Vec<P3> { [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0), (-1.0, -1.0)].iter().map(|(u, v)| at(m, u * size, v * size)).chain([BREAK]).collect() };
    out.line(Layer::new(if good { Role::Result } else { Role::Warn }, &edge(slope)));
    // 傾きの集合の端の平面（枠だけ）
    let ends: Vec<[f64; 2]> = match &s.slopes {
        Supports::Hull(v) if v.len() > 1 => v.iter().take(8).copied().collect(),
        Supports::Oval(c, [p, _, q]) => vec![[c[0] - p.sqrt(), c[1]], [c[0] + p.sqrt(), c[1]], [c[0], c[1] - q.sqrt()], [c[0], c[1] + q.sqrt()]],
        _ => Vec::new(),
    };
    if !ends.is_empty() {
        let lines: Vec<P3> = ends.into_iter().flat_map(edge).collect();
        out.line(Layer::new(Role::Faint, &lines).tone(1).named("支える平面の端"));
    }
    out.point(Layer::new(Role::Closed, &[at(slope, 0.0, 0.0)]));
    for (k, key) in ["slope", "slope2"].into_iter().enumerate() {
        let (u, v) = if k == 0 { (size, 0.0) } else { (0.0, size) };
        let write = Write::Slide { key: key.into(), value: slope[k], slope: [0.0, 0.0, 1.0 / size], range: (slope[k] - 12.0, slope[k] + 12.0), around: false };
        out.handles.push(InputPoint { at: at(slope, u, v), write: [Write::None, Write::None, write], within: None });
    }
    out.note(told(&format!("({}, {})", short(slope[0]), short(slope[1])), good, deepest, "平面"));
    out.note(hint(&s.slopes, "平面").replace("色の付いた所が、支える平面の通る所", "うすい枠が、支える平面の端").replace("点をつかんで回せます", "平面の縁の 2 つの点をつかんで傾けられます"));
    Ok(out)
}
