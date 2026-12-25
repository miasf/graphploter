//! 台が数直線の演算の図（文書 43 の OP5）。
//!
//! - 2D は $z=x\star y$ の等高線、3D は曲面。どちらにも、折り返しの線 $y=x$（交換なら左右の形が同じ）・単位元の線 $x=e$・$y=e$・
//!   打ち消し合う 2 つの数の曲線 $x\star y=e$・壊れた法則の反例の点を重ねる
//! - ⚙「図」の `line`: $\varphi(x\star y)=\varphi(x)+\varphi(y)$（か積）となる φ があるとき、上の数直線の $a,b,a\star b$ を、φ で下の数直線に
//!   写した図。下では、ふつうの足し算（正の数の掛け算なら、対数の目盛りの上の足し算）に見える。上の 2 点はつかんで動かせる（⚙ の `opa`・`opb`）

use super::laws::Found;
use super::solved::{told, Body};
use super::transfer::{self, Carried};
use crate::algebra::{hidden, settled_truth, Source};
use crate::exact::latex::to_engine;
use crate::exact::term::Term;
use crate::scene::{Arrow, InputPoint, Label, Layer, Palette, Role, Scene, Write, BREAK, P3};
use crate::views::steps::contour;
use crate::views::Row;

/// 折り返しの線・単位元の線の名前
const MIRROR: &str = "y = x（ここで折り返して同じ形なら、交換できる）";

/// 台の元か（区間・ℝ∖{…} など。整数・分数の台は、間の数も下地として描く）
struct Members<'a> {
    set: String,
    row: &'a Row<'a>,
}

impl Members<'_> {
    fn has(&self, x: f64) -> bool {
        match self.set.trim() {
            "ℝ" | "ℤ" | "ℚ" => true,
            "ℕ" => x >= 0.0,
            set => settled_truth(&format!("({})∈{set}", decimal(x)), self.row.params) != Some(false),
        }
    }

    /// `a`〜`b` のうち、台の元のある範囲（端は 2 分法で詰める）
    fn span(&self, a: f64, b: f64) -> Option<[f64; 2]> {
        let n = 96;
        let at: Vec<f64> = (0..=n).map(|k| a + (b - a) * f64::from(k) / f64::from(n)).collect();
        let inside: Vec<usize> = (0..at.len()).filter(|k| self.has(at[*k])).collect();
        let (first, last) = (*inside.first()?, *inside.last()?);
        // 台の外 `out` と中 `mid` の境目
        let edge = |mut out: f64, mut mid: f64| {
            for _ in 0..24 {
                let m = (out + mid) / 2.0;
                if self.has(m) { mid = m } else { out = m }
            }
            mid
        };
        let lo = if first == 0 { at[0] } else { edge(at[first - 1], at[first]) };
        let hi = if last + 1 == at.len() { at[last] } else { edge(at[last + 1], at[last]) };
        Some([lo, hi])
    }

    /// 台から除いた数（ℝ∖{…} の書き並べ）
    fn gone(&self) -> Vec<f64> {
        let Some((_, right)) = self.set.split_once('∖') else { return Vec::new() };
        let inner = right.trim().trim_end_matches(')').trim_start_matches('⦃').trim_end_matches('⦄');
        crate::views::split_args(inner).unwrap_or_default().iter().filter_map(|a| self.row.number(&a.text, "除いた数").ok()).collect()
    }
}

/// 計算エンジンの文にする小数
fn decimal(x: f64) -> String {
    let t = format!("{x:.9}");
    let t = t.trim_end_matches('0').trim_end_matches('.');
    if t == "-0" { "0".into() } else { t.into() }
}

/// 画面の数
fn shown(x: f64) -> String {
    let t = format!("{:.*}", if x.abs() >= 100.0 { 0 } else { 2 }, x);
    let t = if t.contains('.') { t.trim_end_matches('0').trim_end_matches('.').to_string() } else { t };
    if t == "-0" { "0".into() } else { t.replace('-', "−") }
}

/// 切りのよい刻み（`span` を `count` つほどに分ける）
fn step(span: f64, count: f64) -> f64 {
    let raw = (span / count).max(1e-12);
    let p = 10f64.powf(raw.log10().floor());
    [1.0, 2.0, 5.0, 10.0].into_iter().map(|k| k * p).find(|s| *s >= raw).unwrap_or(10.0 * p)
}

/// 1 変数・2 変数の式を、まとめて計算する
fn batch(row: &Row, text: &str, vars: &[&str], at: &[&[f64]]) -> Option<Vec<f64>> {
    let p = row.program(text, vars).ok()?;
    let [p] = &p[..] else { return None };
    let mut out = vec![0.0; at.first()?.len()];
    p.eval_batch_real(at, &mut out);
    Some(out)
}

/// 演算の図。描けない演算（成分が 2 つ以上など）なら何もしない
pub(super) fn draw(row: &Row, s: &mut Scene, k: &str, source: &Source, found: &[Found]) {
    let sign = crate::operations::shown(&crate::algebra::eval::single_sign(source).to_string());
    let Some(set) = source.carrier.as_ref().map(|c| c.text.clone()) else { return };
    let f = |a: &str, b: &str| format!("{}({a},{b})", hidden(k, crate::algebra::Role::And.tail()));
    let body = Body::read(k, crate::algebra::Role::And.tail(), &set, row.params);
    if body.as_ref().is_some_and(|b| b.size() > 1) || super::solved::factors(&set).is_some_and(|f| f.len() > 1) {
        return;
    }
    let members = Members { set, row };
    let unit = found.iter().find(|f| f.name == "単位元").and_then(|f| f.exact.clone());
    if row.settings.text("draw") == Some("line") {
        let unit = body.as_ref().filter(|_| unit.is_some()).and_then(|b| if let super::solved::Unit::Found(u) = b.unit(row.params) { Some(u) } else { None });
        let carried = body.as_ref().and_then(|b| match &unit {
            Some(u) => super::solved::matching(b, u, row.params),
            None => transfer::carried(b, row.params),
        });
        match carried {
            Some(c) if rulers(row, s, &members, &c, &sign, &f("a", "b")).is_some() => return,
            _ => s.note(format!("{sign} を足し算か掛け算に移す φ が見つからないので、z = x {sign} y の図にしました")),
        }
    }
    if graph(row, s, &members, &f("x", "y"), unit.as_deref(), &sign).is_none() {
        return;
    }
    if let Some(b) = &body {
        counterexamples(row, s, b, found, &sign, &f("x", "y"));
    }
}

/// $z=x\star y$ の等高線（2D）か曲面（3D）と、線
fn graph(row: &Row, s: &mut Scene, members: &Members, f: &str, unit: Option<&str>, sign: &str) -> Option<()> {
    let [x0, x1, y0, y1, z0, z1] = row.view;
    let n = match (row.flat, row.coarse) {
        (true, false) => 160,
        (true, true) => 64,
        (false, false) => 56,
        (false, true) => 32,
    };
    let axis = |a: f64, b: f64| -> Vec<f64> { (0..=n).map(|k| a + (b - a) * k as f64 / n as f64).collect() };
    let (x, y) = (members.span(x0, x1), members.span(y0, y1));
    if let (true, Some(x), Some(y)) = (row.flat, x, y) {
        let wide = (x[1] - x[0]).max(y[1] - y[0]);
        if wide < 0.4 * (x1 - x0) && wide > 0.0 {
            s.actions.push(crate::scene::Action { label: "台に合わせて拡大".into(), what: crate::scene::Act::Zoom([(x[0] + x[1]) / 2.0, (y[0] + y[1]) / 2.0, 0.0, 0.6 * wide]) });
        }
    }
    let [[x0, x1], [y0, y1]] = [x.unwrap_or([x0, x1]), y.unwrap_or([y0, y1])];
    let (xs, ys) = (axis(x0, x1), axis(y0, y1));
    let inside = |v: &[f64]| -> Vec<bool> { v.iter().map(|x| members.has(*x)).collect() };
    let (ix, iy) = (inside(&xs), inside(&ys));
    let (mut px, mut py) = (Vec::new(), Vec::new());
    for y in &ys {
        for x in &xs {
            px.push(*x);
            py.push(*y);
        }
    }
    let mut grid = batch(row, f, &["x", "y"], &[&px, &py])?;
    let w = xs.len();
    for (k, v) in grid.iter_mut().enumerate() {
        if !ix[k % w] || !iy[k / w] {
            *v = f64::NAN;
        }
    }
    let mut sorted: Vec<f64> = grid.iter().copied().filter(|v| v.is_finite()).collect();
    if sorted.is_empty() {
        s.note("今の表示範囲には、台の元の組がありません");
        return None;
    }
    sorted.sort_unstable_by(f64::total_cmp);
    let (lo, hi) = (sorted[sorted.len() / 12], sorted[sorted.len() - 1 - sorted.len() / 12]);
    let value = |x: &[f64], y: &[f64]| batch(row, f, &["x", "y"], &[x, y]).unwrap_or_default();
    let e = unit.and_then(|u| row.number(u, "単位元").ok());
    // 極をまたぐ所の、値の飛びをつないだ線を外す
    let level_line = |c: f64, gap: f64| -> Vec<[f64; 2]> {
        let v = contour(&xs, &ys, &grid, c);
        let mid: (Vec<f64>, Vec<f64>) = v.chunks_exact(2).map(|p| ((p[0][0] + p[1][0]) / 2.0, (p[0][1] + p[1][1]) / 2.0)).unzip();
        let at = value(&mid.0, &mid.1);
        v.chunks_exact(2).zip(at).filter(|(_, v)| (v - c).abs() <= gap).flat_map(|(p, _)| [p[0], p[1]]).collect()
    };
    let gap = if hi > lo { step(hi - lo, 9.0) } else { 1.0 };
    if row.flat {
        let (mut line, mut colors, mut labels) = (Vec::new(), Vec::new(), Vec::new());
        let first = (lo / gap).ceil() as i64;
        // 値の字は y = x の上に。近すぎる字は出さない
        let near = 0.09 * (row.view[1] - row.view[0]).hypot(row.view[3] - row.view[2]) / 2f64.sqrt();
        for j in (first..).take_while(|j| *j as f64 * gap <= hi + 1e-9 * gap).take(40) {
            let c = j as f64 * gap;
            let v = level_line(c, 0.45 * gap);
            for p in v.chunks_exact(2) {
                line.extend([row.place(&[p[0][0], p[0][1], 0.0]), row.place(&[p[1][0], p[1][1], 0.0]), BREAK]);
                colors.extend([c as f32; 3]);
            }
            let on = v.iter().filter(|p| (p[0] - p[1]).abs() < 0.02 * (x1 - x0)).min_by(|a, b| (a[0] - a[1]).abs().total_cmp(&(b[0] - b[1]).abs()));
            if let Some(p) = on {
                if labels.iter().all(|(q, _): &([f64; 2], String)| (q[0] - p[0]).hypot(q[1] - p[1]) > near) {
                    labels.push((*p, shown(c)));
                }
            }
        }
        if !line.is_empty() {
            s.line(Layer { range: Some((lo, hi)), ..Layer::new(Role::Main, &line).colored(colors, Palette::Value) });
        }
        s.labels.extend(labels.into_iter().map(|(p, text)| Label { at: row.place(&[p[0], p[1], 0.0]), text, role: Role::Aux }));
        s.note(format!("絵は z = x {sign} y の等高線（字は z の値。x が左の元、y が右の元）"));
    } else {
        let mut fill: Vec<P3> = Vec::new();
        let mut colors = Vec::new();
        let ok = |v: f64| v.is_finite() && v >= z0 - 0.25 * (z1 - z0) && v <= z1 + 0.25 * (z1 - z0);
        for j in 0..n {
            for i in 0..n {
                let at = [j * w + i, j * w + i + 1, (j + 1) * w + i + 1, (j + 1) * w + i];
                for t in [[0, 1, 2], [0, 2, 3]] {
                    let v = t.map(|k| at[k]);
                    if v.iter().all(|k| ok(grid[*k])) {
                        fill.extend(v.map(|k| row.place(&[px[k], py[k], grid[k]])));
                        colors.extend(v.map(|k| grid[k] as f32));
                    }
                }
            }
        }
        s.fill(Layer { range: Some((z0, z1)), ..Layer::new(Role::Main, &fill).colored(colors, Palette::Value) });
        // 対称面 y = x
        let (a, b) = (x0.max(y0), x1.min(y1));
        let q = [[a, a, z0], [b, b, z0], [b, b, z1], [a, a, z1]].map(|p| row.place(&p));
        s.fill(Layer::new(Role::Faint, &[q[0], q[1], q[2], q[0], q[2], q[3]]));
        s.note(format!("絵は z = x {sign} y の曲面（x が左の元、y が右の元）と、対称面 y = x"));
    }
    // 曲線 (x(t), y(t)) を、3D では曲面の上に
    let curve = |points: &[[f64; 2]]| -> Vec<P3> {
        let (x, y): (Vec<f64>, Vec<f64>) = points.iter().map(|p| (p[0], p[1])).unzip();
        let z = if row.flat { vec![0.0; x.len()] } else { value(&x, &y) };
        let keep = |k: usize| members.has(x[k]) && members.has(y[k]) && z[k].is_finite() && (row.flat || z[k] >= z0 && z[k] <= z1);
        (0..x.len()).map(|k| if keep(k) { row.place(&[x[k], y[k], z[k]]) } else { BREAK }).collect()
    };
    let (a, b) = (x0.max(y0), x1.min(y1));
    if a < b {
        s.line(Layer::new(Role::Aux, &curve(&(0..=n).map(|k| a + (b - a) * k as f64 / n as f64).map(|t| [t, t]).collect::<Vec<_>>())).named(MIRROR));
    }
    if let Some(e) = e {
        let name = shown(e);
        let mut both = curve(&ys.iter().map(|y| [e, *y]).collect::<Vec<_>>());
        both.push(BREAK);
        both.extend(curve(&xs.iter().map(|x| [*x, e]).collect::<Vec<_>>()));
        s.line(Layer::new(Role::Main, &both).tone(1).named(&format!("単位元 {name} の線（{name} {sign} a = a {sign} {name} = a）")));
        let v = level_line(e, 0.45 * gap);
        let line: Vec<P3> = v.chunks_exact(2).flat_map(|p| [row.place(&[p[0][0], p[0][1], e]), row.place(&[p[1][0], p[1][1], e]), BREAK]).collect();
        if !line.is_empty() {
            s.line(Layer::new(Role::Result, &line).named(&format!("打ち消し合う 2 つの数 x {sign} y = {name}")));
        }
    }
    // 台から除いた数
    if row.flat {
        let dash = |p: [f64; 2], q: [f64; 2]| -> Vec<P3> { (0..40).flat_map(|k| [k as f64 / 40.0, (k as f64 + 0.5) / 40.0].map(|t| row.place(&[p[0] + (q[0] - p[0]) * t, p[1] + (q[1] - p[1]) * t, 0.0])).into_iter().chain([BREAK])).collect() };
        for g in members.gone() {
            let mut line = dash([g, y0], [g, y1]);
            line.extend(dash([x0, g], [x1, g]));
            s.line(Layer::new(Role::Aux, &line).named(&format!("台に入らない {}", shown(g))));
        }
    }
    Some(())
}

/// 交換・結合の反例の点
fn counterexamples(row: &Row, s: &mut Scene, b: &Body, found: &[Found], sign: &str, f: &str) {
    let fails = |name: &str| found.iter().any(|f| f.name == name && f.out.fails());
    let number = |t: &Term| row.number(&to_engine(t), "反例").ok();
    let mut mark = |points: [[&Term; 2]; 2], values: [&Term; 2], tone: u8| -> Option<()> {
        let mut at = Vec::new();
        for (p, v) in points.iter().zip(values) {
            let (x, y) = (number(p[0])?, number(p[1])?);
            let z = if row.flat { 0.0 } else { *batch(row, f, &["x", "y"], &[&[x], &[y]])?.first()? };
            at.push(row.place(&[x, y, z]));
            let small = |t: &Term| told(std::slice::from_ref(t));
            let h = 0.035 * (row.view[3] - row.view[2]);
            let mut place = [x, y - h, z];
            if !row.flat {
                place = [x, y, z + 0.05 * (row.view[5] - row.view[4])];
            }
            s.labels.push(Label { at: row.place(&place), text: format!("{} {sign} {} = {}", small(p[0]), small(p[1]), small(v)), role: Role::Warn });
        }
        s.point(Layer::new(Role::Warn, &at).tone(tone));
        Some(())
    };
    if fails("交換") {
        if let Some((v, l, r)) = transfer::counterexample_at(b, 2, row.params) {
            if mark([[&v[0], &v[1]], [&v[1], &v[0]]], [&l[0], &r[0]], 0).is_some() {
                s.note("2 つの点は「交換」の反例。y = x で折り返した 2 点なのに、値が違います");
            }
        }
        return;
    }
    if fails("結合") {
        if let Some((v, l, r)) = transfer::counterexample_at(b, 3, row.params) {
            let one = |t: &Term| vec![t.clone()];
            let inner = b.at(&one(&v[0]), &one(&v[1])).zip(b.at(&one(&v[1]), &one(&v[2])));
            if let Some((x, y)) = inner {
                let tidy = |t: &Term| crate::exact::commands::expand(t);
                let (x, y) = (tidy(&x[0]), tidy(&y[0]));
                if mark([[&x, &v[2]], [&v[0], &y]], [&l[0], &r[0]], 0).is_some() {
                    let t = |t: &Term| told(std::slice::from_ref(t));
                    s.note(format!("2 つの点は「結合」の反例。({} {sign} {}) {sign} {} と {} {sign} ({} {sign} {}) で、値が違います", t(&v[0]), t(&v[1]), t(&v[2]), t(&v[0]), t(&v[1]), t(&v[2])));
                }
            }
        }
    }
}

/// 2 本の数直線の高さ（上・下）
const TOP: f64 = 1.4;
const LOW: f64 = -1.4;

/// $\varphi$ の図: 上の数直線の $a,b,a\star b$ と、下の数直線の $\varphi(a),\varphi(b),\varphi(a\star b)$
fn rulers(row: &Row, s: &mut Scene, members: &Members, c: &Carried, sign: &str, f: &str) -> Option<()> {
    let [x0, x1, ..] = row.view;
    let phi_text = to_engine(&c.phi);
    let phi = |x: &[f64]| batch(row, &phi_text, &["a"], &[x]);
    // 初めの 2 点: 台の元で、φ の値のある別の数
    let good = |x: &f64| members.has(*x) && phi(&[*x]).is_some_and(|v| v[0].is_finite() && (!c.product || v[0] != 0.0));
    let first: Vec<f64> = [1.0, 2.0, 0.5, 0.25, 3.0, -0.5, -0.25].into_iter().filter(good).take(2).collect();
    let set = |key: &str, k: usize| row.settings.text(key).and_then(|t| t.trim().parse::<f64>().ok()).or(first.get(k).copied());
    let (a, b) = (set("opa", 0)?, set("opb", 1)?);
    let own = [a, b].iter().all(good);
    let ab = if own { batch(row, f, &["a", "b"], &[&[a], &[b]])?[0] } else { f64::NAN };
    let v = phi(&[a, b, ab])?;
    let (pa, pb, pc) = (v[0], v[1], v[2]);
    // 目もりの範囲: 台の端
    let n = 400;
    let xs: Vec<f64> = (0..=n).map(|k| x0 + (x1 - x0) * f64::from(k) / f64::from(n)).filter(|x| members.has(*x)).collect();
    let (lo, hi) = (*xs.first()?, *xs.last()?);
    // 積の形で、値が全部正なら、下は対数の目盛り（足し算と同じ「つなぐ」形に見える）
    let positive = c.product && phi(&xs)?.iter().all(|v| !v.is_finite() || *v > 0.0);
    // 下の数直線の上の位置: 図の半分の幅に収まる倍率
    let along = |v: f64| if positive { v.ln() } else { v };
    let zero = if c.product && !positive { 0.0 } else { along(if c.product { 1.0 } else { 0.0 }) };
    // 画面に見えるのは、計算の範囲の内側（端は余白）
    let half = 0.7 * (x1 - x0) / 2.0;
    let center = (x0 + x1) / 2.0;
    let most = [pa, pb, pc].into_iter().map(along).filter(|v| v.is_finite()).map(|v| (v - zero).abs()).fold(0.0, f64::max);
    // 倍率は 2 倍ずつ変える（つかんで動かす間、目盛りが細かく伸び縮みしない）
    let scale = 2f64.powf((0.95 * half / most.max(1e-9)).log2().floor()).min(1e9);
    let low = |v: f64| center + (along(v) - zero) * scale;
    let at = |x: f64, y: f64| row.place(&[x, y, 0.0]);
    let label = |s: &mut Scene, x: f64, y: f64, text: String, role: Role| s.labels.push(Label { at: at(x, y), text, role });
    s.line(Layer::new(Role::Main, &[at(lo, TOP), at(hi, TOP)]));
    s.line(Layer::new(Role::Main, &[at(x0, LOW), at(x1, LOW)]));
    // 目もりどうしをつなぐ細い線
    let gap = step(hi - lo, 24.0);
    let ticks: Vec<f64> = ((lo / gap).ceil() as i64..=(hi / gap).floor() as i64).map(|k| k as f64 * gap).filter(|x| members.has(*x)).collect();
    let images = phi(&ticks)?;
    let mut links: Vec<P3> = Vec::new();
    let mut small: Vec<P3> = Vec::new();
    for (x, v) in ticks.iter().zip(&images) {
        small.extend([at(*x, TOP - 0.07), at(*x, TOP + 0.07), BREAK]);
        let y = low(*v);
        if v.is_finite() && y >= x0 && y <= x1 {
            small.extend([at(y, LOW - 0.07), at(y, LOW + 0.07), BREAK]);
            links.extend([at(*x, TOP - 0.07), at(y, LOW + 0.07), BREAK]);
        }
    }
    s.line(Layer::new(Role::Faint, &links));
    s.line(Layer::new(Role::Aux, &small));
    label(s, center - 0.62 * half, TOP + 2.1, "上: ふつうの目盛りの x".into(), Role::Aux);
    label(s, center - 0.62 * half, LOW - 2.1, format!("下: φ(x) の目盛り{}", if positive { "（対数）" } else { "" }), Role::Aux);
    let names = ["a".to_string(), "b".to_string(), format!("a {sign} b")];
    let points = [a, b, ab];
    let roles = [Role::Main, Role::Main, Role::Result];
    // 点と、φ の矢印。字は、近い点どうしでも重ならないよう、段を変える
    for (k, (x, v)) in points.iter().zip([pa, pb, pc]).enumerate() {
        if !x.is_finite() {
            continue;
        }
        let tone = if k < 2 { k as u8 + 1 } else { 0 };
        let height = 0.5 + 0.5 * k as f64;
        s.point(Layer::new(roles[k], &[at(*x, TOP)]).tone(tone));
        label(s, *x, TOP + height, format!("{} = {}", names[k], shown(*x)), roles[k]);
        let y = low(v);
        if v.is_finite() && y.is_finite() {
            s.point(Layer::new(roles[k], &[at(y, LOW)]).tone(tone));
            s.arrows.push(Arrow { role: roles[k], tone, from: at(*x, TOP - 0.1), to: at(y, LOW + 0.1), tag: String::new() });
            label(s, y, LOW - height, format!("φ({}) = {}", names[k], shown(v)), roles[k]);
        }
    }
    // 下: 0（か 1）から φ(a)、その先に φ(b) をつぎ足す
    if (positive || !c.product) && pc.is_finite() {
        let (o, p, q) = (center, low(pa), low(pc));
        s.arrows.push(Arrow { role: Role::Main, tone: 1, from: at(o, LOW + 0.28), to: at(p, LOW + 0.28), tag: String::new() });
        s.arrows.push(Arrow { role: Role::Main, tone: 2, from: at(p, LOW + 0.4), to: at(q, LOW + 0.4), tag: String::new() });
        s.point(Layer::new(Role::Aux, &[at(o, LOW)]));
    }
    for (key, x) in [("opa", a), ("opb", b)] {
        s.handles.push(InputPoint { at: at(x, TOP), write: [Write::Setting(key.into()), Write::None, Write::None], within: Some([lo, hi]) });
    }
    if !own {
        s.note("つかんだ点が台の外にあるので、値がありません");
    } else {
        let mark = if c.product { "·" } else { "+" };
        let small = |v: f64| if v < 0.0 { format!("({})", shown(v)) } else { shown(v) };
        s.note(format!("φ({}) = {} = {} {mark} {} = φ({}) {mark} φ({})。上の 2 つの点は、つかんで動かせます", names[2], shown(pc), small(pa), small(pb), shown(a), shown(b)));
    }
    Some(())
}
