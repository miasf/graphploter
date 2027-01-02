//! 図の点検のうち、印・矢印・札・色の範囲（kc52）: 原点からのベクトル・絵の矢印・線形写像の行列・点の名前・凡例の数・
//! 注目する点（零点・極値・切片・交点・端点）。正しい形は、行の 8 つ目の欄に次の鍵で書く（ほかの鍵は kinds.rs の頭）:
//!
//! - `arrow=x;y;z`（原点から）・`arrow=x0;y0;z0;x1;y1;z1`、`arrows=本数`
//! - `label=x;y;z;文`（その点に、その文を含む札）、`scale=下;上`（色の範囲）、`map=行列の 9 個の成分`（線形写像の行き先）
//! - `paint=f(x,y)`（値の塗りの頂点の高さ）、`tint=f(x,y,z)`（頂点の色の値）
//! - `layer=名前;下;上;X(t);Y(t)`（絵の層のうち、名前を含む線）・`spots=名前;x;y`（同じく点）
//! - `run=x0;y0;x1;y1`（引いてある線分）・`total=長さの和`・`tally=名前;点の数`
//! - `poi=種類の番号;x;y[;0]`（種類は poi.rs。0 は白丸）、`nopoi=種類の番号`（出てはいけない）、`pois=数`、`partner=式`（交点の相手）

use super::kinds::{hash, number, params, real, Drawn};
use super::*;
use graph_core::equation::compile_vars;
use graph_core::views::Look;

/// 画面 V を表示範囲として、注目する点を頼む
pub fn ask(r: &Row) -> u32 {
    let nums = r.view.map(|v| v.to_string()).join(",");
    let partners: Vec<String> = r.more.partners.iter().enumerate().map(|(k, s)| [k.to_string().as_str(), "", "", s, &nums, "t", "0,6.283185307179586"].join("\u{1f}")).collect();
    graph_core::poi_spec(&partners.join("\u{1e}"), &r.view[..4], !partners.is_empty());
    16
}

/// 原点からのベクトルの矢印（軸の線と、矢じりの三角形の先）
pub fn vectors(stems: &[Vec<P3>], tris: &[[P3; 3]], flat: bool) -> Vec<[P3; 2]> {
    let per = if flat { 1 } else { 24 };
    let tip = usize::from(flat);
    stems.iter().zip(tris.chunks(per)).map(|(s, t)| [s[0], t[0][tip]]).collect()
}

/// 絵の矢印と札
pub fn scene(s: &graph_core::scene::Scene, d: &mut Drawn, frame: Frame) {
    d.arrows.extend(s.arrows.iter().map(|a| [frame.unit(a.from), frame.unit(a.to)]));
    d.labels.extend(s.labels.iter().map(|l| (frame.unit(l.at), l.text.clone())));
    let split = |l: &graph_core::scene::Layer| -> Vec<P3> { l.points.chunks_exact(3).map(|p| if p[0].is_nan() { [f64::NAN; 3] } else { frame.unit([p[0], p[1], p[2]]) }).collect() };
    d.layers.extend(s.lines.iter().chain(&s.points).map(|l| (format!("{:?} {}", l.role, l.name), split(l))));
    for l in &s.fills {
        let p: Vec<P3> = l.points.chunks_exact(3).map(|p| frame.unit([p[0], p[1], p[2]])).collect();
        d.tris.extend(p.chunks_exact(3).map(|t| [t[0], t[1], t[2]]).filter(|t| t.iter().flatten().all(|v| v.is_finite())));
    }
}

/// 数の欄
fn cells(c: &[String], ps: &Params) -> Option<Vec<f64>> {
    c.iter().map(|s| compile_vars(s, &[], ps).ok().map(|p| real(&p, &[])[0])).collect()
}

fn grade(off: f64, drawn: bool, out: &mut Found, text: impl Fn() -> String) {
    for (k, l) in LINE.into_iter().enumerate() {
        if !(off <= l) {
            (if drawn { &mut out.off } else { &mut out.lost })[k] += 1;
            out.remark(k, &text);
        }
    }
}

pub fn told(key: &str, c: &[String], ps: &Params, d: &Drawn, frame: Frame, out: &mut Found) {
    let bad = |out: &mut Found| {
        out.off[2] += 1;
        out.remark(2, || format!("読めない答え {key} {c:?}"));
    };
    match key {
        "arrow" => {
            let Some(v) = cells(c, ps) else { return bad(out) };
            let at = |k: usize| v.get(k).copied().unwrap_or(0.0);
            let (a, b) = if v.len() > 3 { ([at(0), at(1), at(2)], [at(3), at(4), at(5)]) } else { ([0.0; 3], [at(0), at(1), at(2)]) };
            out.solutions += 1;
            let far = d.arrows.iter().map(|w| dist(&w[0], &frame.unit(a)).max(dist(&w[1], &frame.unit(b)))).fold(f64::INFINITY, f64::min);
            grade(far, false, out, || format!("矢印が無い {a:?} → {b:?}"));
        }
        "label" => {
            let Some(v) = cells(&c[..3], ps) else { return bad(out) };
            out.solutions += 1;
            let q = frame.unit([v[0], v[1], v[2]]);
            let far = d.labels.iter().filter(|l| l.1.contains(&c[3])).map(|l| dist(&l.0, &q)).fold(f64::INFINITY, f64::min);
            grade(far, false, out, || format!("札 {} が無い ({}, {}, {})", c[3], v[0], v[1], v[2]));
        }
        "layer" => {
            let Some(want) = super::kinds::curve(&c[1..], ps, frame) else { return bad(out) };
            let parts: Vec<[P3; 3]> = d.layers.iter().filter(|l| l.0.contains(&c[0])).flat_map(|l| segments(&l.1)).collect();
            // 密度の線は標本の範囲だけに引くので、高さの無い所（軸のすぐそば）は落ちに数えない
            let axis = frame.unit([0.0; 3])[1];
            let high: Vec<P3> = want.iter().filter(|p| (p[1] - axis).abs() > 1e-2).copied().collect();
            covered(&Near::new(parts.clone(), LINE[2] * 2.0), &thin(high, 6000), frame, LINE, out);
            let own = Near::new(want.windows(2).map(|w| [w[0], w[1], w[1]]).collect(), LINE[2] * 2.0);
            super::kinds::off_lines(&along(&parts, frame), &own, frame, out);
        }
        "spots" => {
            let Some(v) = cells(&c[1..], ps) else { return bad(out) };
            let q = frame.unit([v[0], v[1], v.get(2).copied().unwrap_or(0.0)]);
            out.solutions += 1;
            let far = d.layers.iter().filter(|l| l.0.contains(&c[0])).flat_map(|l| &l.1).map(|p| dist(p, &q)).fold(f64::INFINITY, f64::min);
            grade(far, false, out, || format!("{} の点が無い {v:?}", c[0]));
        }
        // 線分 (x0, y0)〜(x1, y1) が全部引いてあるか（向き・部品の分け方は問わない）
        "run" => {
            let Some(v) = cells(c, ps) else { return bad(out) };
            let (a, b) = (frame.unit([v[0], v[1], 0.0]), frame.unit([v[2], v[3], 0.0]));
            let near = Near::new(d.segments(), LINE[2] * 2.0);
            let on: Vec<P3> = (0..=200).map(|k| lerp(&a, &b, k as f64 / 200.0)).collect();
            covered(&near, &on, frame, LINE, out);
        }
        // 表示範囲の中の線の長さの和（余分な線が無いか）
        "total" => {
            let Some(v) = cells(c, ps) else { return bad(out) };
            let sum: f64 = d.segments().iter().map(|s| (s[1][0].clamp(0.0, 1.0) - s[0][0].clamp(0.0, 1.0)).hypot(s[1][1] - s[0][1])).sum::<f64>() * frame.size[0];
            out.drawn += 1;
            grade((sum - v[0]).abs() / frame.size[0], true, out, || format!("線の長さの和 {sum}、正しくは {}", v[0]));
        }
        "tally" => {
            let (want, got) = (c[1].parse::<usize>().unwrap_or(0), d.layers.iter().filter(|l| l.0.contains(&c[0])).map(|l| l.1.len()).sum::<usize>());
            out.drawn += got;
            if got != want {
                out.off = out.off.map(|v| v + 1);
                out.remark(2, || format!("{} の点が {got} 個、正しくは {want} 個", c[0]));
            }
        }
        "scale" => {
            let Some(v) = cells(c, ps) else { return bad(out) };
            out.solutions += 1;
            let off = if d.range.len() == 2 { (d.range[0] - v[0]).abs().max((d.range[1] - v[1]).abs()) / (v[1] - v[0]).abs() } else { f64::INFINITY };
            grade(off, false, out, || format!("色の範囲 {:?}、正しくは {v:?}", d.range));
        }
        "map" => {
            let Some(v) = cells(c, ps) else { return bad(out) };
            out.solutions += 1;
            let last = d.keys.len().checked_sub(9).map(|k| &d.keys[k..]);
            let off = last.map_or(f64::INFINITY, |k| k.iter().zip(&v).map(|(a, b)| (a - b).abs()).fold(0.0, f64::max));
            grade(off, false, out, || format!("線形写像の行列 {last:?}、正しくは {v:?}"));
        }
        "paint" | "tint" => {
            let Ok(g) = compile_vars(&c[0], &["x", "y", "z"], ps) else { return bad(out) };
            let keep: Vec<usize> = (0..d.raw.len()).filter(|k| !d.raw[*k][0].is_nan()).collect();
            let cols: Vec<Vec<f64>> = (0..3).map(|a| keep.iter().map(|k| d.raw[*k][a]).collect()).collect();
            let want = real(&g, &cols);
            let own = |k: usize| if key == "paint" { d.grid.get(3 * k + 2).map_or(f64::NAN, |v| *v as f64) } else { d.complex.get(3 * k).map_or(f64::NAN, |v| *v as f64) };
            let size = want.iter().filter(|v| v.is_finite()).fold(0.0f64, |a, v| a.max(v.abs())).max(1e-300);
            out.drawn += keep.len();
            for (k, w) in keep.into_iter().zip(want) {
                if w.is_finite() {
                    let p = d.raw[k];
                    grade((own(k) - w).abs() / size, true, out, || format!("値 ({:.5}, {:.5}, {:.5}) {} 正しくは {w}", p[0], p[1], p[2], own(k)));
                }
            }
            if out.drawn == 0 {
                out.lost[2] += 1;
                out.remark(2, || "塗りが無い".into());
            }
        }
        "arrows" | "face" | "pois" | "poi" | "nopoi" | "field" | "slope" | "in" => {}
        _ => bad(out),
    }
}

/// 余分な矢印・注目する点の両側の比べ
pub fn finish(truth: &[(String, Vec<String>)], d: &Drawn, frame: Frame, out: &mut Found) {
    let none = Params::default();
    let of = |key: &str| -> Vec<Vec<f64>> { truth.iter().filter(|t| t.0 == key).filter_map(|t| cells(&t.1, &none)).collect() };
    let arrows = of("arrow").len().max(of("arrows").first().map_or(0, |v| v[0] as usize));
    if arrows > 0 {
        out.drawn += d.arrows.len();
        if d.arrows.len() > arrows {
            out.off = out.off.map(|v| v + d.arrows.len() - arrows);
            out.remark(2, || format!("矢印 {} 本、正しくは {arrows} 本", d.arrows.len()));
        }
    }
    let (want, never) = (of("poi"), of("nopoi"));
    if want.is_empty() && never.is_empty() && of("pois").is_empty() {
        return;
    }
    let got: Vec<&[f64]> = d.poi.chunks_exact(6).collect();
    for w in &want {
        let q = frame.unit([w[1], w[2], 0.0]);
        if !frame.inside(&q, 0.0) {
            continue;
        }
        out.solutions += 1;
        let near = got.iter().filter(|g| g[3] == w[0]).map(|g| (dist(&frame.unit([g[0], g[1], 0.0]), &q), g[4])).min_by(|a, b| a.0.total_cmp(&b.0));
        // 印の座標は文字で出るので、線より 1000 倍細かく
        let off = near.map_or(f64::INFINITY, |n| if n.1 == w.get(3).copied().unwrap_or(1.0) { n.0 * 1e3 } else { f64::INFINITY });
        grade(off, false, out, || format!("印（種類 {}）が無い・違う ({}, {}) 近いもの {near:?}", w[0], w[1], w[2]));
    }
    for g in &got {
        out.drawn += 1;
        // 正しい答えを書いた種類だけ、余分を見る
        let listed = want.iter().any(|w| w[0] == g[3]);
        let known = want.iter().any(|w| w[0] == g[3] && dist(&frame.unit([g[0], g[1], 0.0]), &frame.unit([w[1], w[2], 0.0])) < 1e-3);
        if (listed && !known) || never.iter().any(|n| n[0] == g[3]) {
            out.off = out.off.map(|v| v + 1);
            out.remark(2, || format!("余分な印 {g:?}"));
        }
    }
    if let Some(n) = of("pois").first() {
        let mut at: Vec<[i64; 2]> = got.iter().map(|g| [g[0], g[1]].map(|v| (v * 1e7 / frame.size[0]).round() as i64)).collect();
        at.sort();
        at.dedup();
        if at.len() != n[0] as usize {
            out.off = out.off.map(|v| v + 1);
            out.remark(2, || format!("印の数 {}、正しくは {}", at.len(), n[0]));
        }
    }
}

// ───────── 陽関数 y = f(x) の注目する点を、細かい標本と比べる（答えは要らない） ─────────

pub fn scan(r: &Row, look: &Look, frame: Frame, names: &[String], values: &[f64], defs: &str) -> String {
    let (axis, prog) = match &look.plot {
        Plot::Explicit { axis, prog, rotated: false, .. } if frame.flat && *axis < 2 && !prog.uses_var_index(1) && r.more.coord.is_none() && !r.more.cut => (*axis, prog.clone()),
        _ => return format!("見ない\t陽関数でない\t{}", look.kind.replace(['\t', '\n'], " ")),
    };
    let t = Instant::now();
    let Some(m) = draw(r.src, defs, names, values, &[], r) else { return "誤り\t描くとき".into() };
    let d = Drawn::new(m, frame, t.elapsed().as_millis());
    let other = 1 - axis;
    let (lo, size) = (frame.lo[other], frame.size[other]);
    let f = |xs: &[f64]| -> Vec<f64> { real(&prog, &[xs.to_vec(), vec![0.0; xs.len()]]) };
    let one = |x: f64| f(&[x])[0];
    let n = 60_000;
    let xs: Vec<f64> = (0..=n).map(|k| lo + size * (k as f64 + 0.377 * f64::from(u8::from(k > 0 && k < n))) / n as f64).collect();
    let ys = f(&xs);
    let high = frame.size[axis];
    let mut want: Vec<(u8, f64, f64)> = Vec::new();
    for k in 1..n {
        let (a, b, c) = (ys[k - 1], ys[k], ys[k + 1]);
        if !(a.is_finite() && b.is_finite() && c.is_finite()) {
            continue;
        }
        if (b < 0.0) != (c < 0.0) && b != 0.0 {
            // 二分法。跳び・極は、値が小さくならない
            let (mut p, mut q, mut fp) = (xs[k], xs[k + 1], b);
            for _ in 0..80 {
                let mid = (p + q) / 2.0;
                let v = one(mid);
                if (v < 0.0) == (fp < 0.0) { (p, fp) = (mid, v) } else { q = mid }
            }
            if one(p).abs().max(one(q).abs()) < 1e-3 * b.abs().max(c.abs()) {
                want.push((3, q, 0.0));
            }
        }
        for (kind, s) in [(0u8, 1.0), (1, -1.0)] {
            if s * b > s * a && s * b >= s * c && s * (b - a) > 1e-13 * b.abs().max(1e-9 * high) {
                // 山のてっぺんを 3 分割で詰める
                let (mut p, mut q) = (xs[k - 1], xs[k + 1]);
                for _ in 0..90 {
                    let (u, v) = (p + (q - p) * 0.4, p + (q - p) * 0.6);
                    if s * one(u) > s * one(v) { q = v } else { p = u }
                }
                let x = (p + q) / 2.0;
                let (y, l, h) = (one(x), one(x - 1e-3 * size / n as f64), one(x + 1e-3 * size / n as f64));
                // 跳びの端・値が右の端まで続く平らな所・抜けた点は除く
                let (e, r) = (1e-9 * size, (x / size * 1e6).round() / 1e6 * size);
                let broken = [x - e, x + e].into_iter().any(|t| !((one(t) - y).abs() < 1e-2 * (b - a).abs().max((b - c).abs())));
                if broken || ((r - x).abs() < 1e-7 * size && !one(r).is_finite()) {
                    continue;
                }
                if (y - l).abs() < 0.3 * (b - a).abs() + 1e-9 * high && (y - h).abs() < 0.3 * (b - a).abs() + 1e-9 * high && ys[k + 1] != b {
                    want.push((kind, x, y));
                }
            }
        }
    }
    let inside = |x: f64, y: f64, m: f64| {
        let (v, w) = ((x - lo) / size, (y - frame.lo[axis]) / high);
        v > m && v < 1.0 - m && w > m && w < 1.0 - m
    };
    want.retain(|w| inside(w.1, w.2, 1e-3));
    let got: Vec<(u8, f64, f64)> = d.poi.chunks_exact(6).map(|g| (g[3] as u8, g[other], g[axis])).collect();
    // 横向きの陽関数（x = f(y)）の種類の番号を、縦向きに直す
    let same = |k: u8| match k { 7 => 0, 8 => 1, 6 if axis == 0 => 4, 4 if axis == 0 => 3, _ => k };
    let mut out = Found { drawn: got.len(), solutions: want.len(), ..Default::default() };
    // 上限（100 個）で切った行は、描き落としを見ない
    let cut = graph_core::last_poi_info().first().copied().unwrap_or(0.0) != 0.0;
    for w in &want {
        // 極値は値が平らなので、位置は値の誤差の平方根までしか決まらない
        let tol = if w.0 == 3 { 1e-7 } else { 2e-5 };
        if !cut && !got.iter().any(|g| same(g.0) == w.0 && (g.1 - w.1).abs() < tol * size) {
            out.lost = out.lost.map(|v| v + 1);
            out.remark(2, || format!("印（種類 {}）が無い ({}, {})", w.0, w.1, w.2));
        }
    }
    for g in got.iter().filter(|g| inside(g.1, g.2, 1e-3)) {
        let (kind, h) = (same(g.0), 1e-5 * size);
        let (y, l, u) = (one(g.1), one(g.1 - h), one(g.1 + h));
        let eps = 1e-9 * high + 1e-12 * y.abs();
        let fine = match kind {
            3 => g.2.abs() < eps && (y.abs() < 1e-6 * high || (l < 0.0) != (u < 0.0)),
            0 => !(l > y + eps || u > y + eps) && (y - g.2).abs() < eps,
            1 => !(l < y - eps || u < y - eps) && (y - g.2).abs() < eps,
            4 => (g.1.abs() < 1e-12 * size && (y - g.2).abs() < eps),
            _ => true,
        };
        if !fine {
            out.off = out.off.map(|v| v + 1);
            out.remark(2, || format!("違う印（種類 {}）({}, {}) f = {y}・左 {l}・右 {u}", g.0, g.1, g.2));
        }
    }
    let _ = hash(0);
    let three = |v: [usize; 3]| v.map(|x| x.to_string()).join(",");
    format!("調べた\t注目する点\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}", d.poi.len() / 6, d.ms, out.drawn, three(out.off), out.solutions, three(out.lost), out.worst.map_or(String::new(), |w| w.1), d.kind)
}

// ───────── 図の中身を書き出す ─────────

pub fn dump(r: &Row, look: &Look, frame: Frame, names: &[String], values: &[f64], defs: &str) -> String {
    let what = format!("{}", match &look.plot {
        Plot::Explicit { axis, .. } => format!("陽関数 {axis}"),
        Plot::Implicit { .. } => "陰関数".into(),
        Plot::System { eqs, cuts, .. } => format!("連立 {}・{}", eqs.len(), cuts.len()),
        Plot::Scene(s) => format!("絵 {}", s.feature),
        Plot::Arrows { .. } => "ベクトル".into(),
        Plot::Linear { .. } => "線形写像".into(),
        Plot::Points { line, .. } => format!("点の列 {line}"),
        Plot::Param { .. } => "数".into(),
        Plot::Scalar { .. } => "3 変数の関数".into(),
        Plot::Curve { .. } => "媒介曲線".into(),
        Plot::Surface { .. } => "媒介曲面".into(),
        Plot::Multi(v) => format!("並び {}", v.len()),
        Plot::SetImage(_) => "像集合".into(),
        Plot::Field { .. } => "場".into(),
        _ => "そのほか".into(),
    });
    let (scene_notes, mut graphs) = match &look.plot {
        Plot::Scene(s) => (s.notes.join(" / "), s.graphs.iter().map(|g| format!("    小さなグラフ {} xs {} 本 {}\n", g.title, g.xs.len(), g.series.len())).collect::<String>()),
        _ => (String::new(), String::new()),
    };
    if let Plot::Scene(s) = &look.plot {
        for l in &s.lines {
            graphs += &format!("    線の層 {:?} {} 点 {}\n", l.role, l.name, l.len());
        }
        for l in &s.points {
            graphs += &format!("    点の層 {:?} {} 点 {}\n", l.role, l.name, l.len());
        }
        for l in &s.fills {
            graphs += &format!("    塗りの層 {:?} {} 点 {}\n", l.role, l.name, l.len());
        }
    }
    let vars = look.plot.param_vars();
    let t = Instant::now();
    let Some(m) = draw(r.src, defs, names, values, &vars, r) else { return format!("{}\t描けない\t{what}", r.name) };
    let holes = m.jump_marks();
    let mut d = Drawn::new(m, frame, t.elapsed().as_millis());
    if let Plot::Scene(s) = &look.plot {
        scene(s, &mut d, frame);
        let list = |l: &graph_core::scene::Layer| -> Vec<P3> { l.points.chunks_exact(3).filter(|p| p[0].is_finite()).map(|p| frame.unit([p[0], p[1], p[2]])).collect() };
        d.dots.extend(s.points.iter().flat_map(list));
        d.runs.extend(s.lines.iter().map(list));
    }
    let show = |p: &P3| { let w = frame.world(*p); format!("({:.4}, {:.4}, {:.4})", w[0], w[1], w[2]) };
    let most = 14;
    let mut out = format!("{}\t{what}\t{}\n    文 {}\n{graphs}", r.name, d.kind, scene_notes);
    out += &format!("    頂点 {}・三角形 {}・色の値 {}・範囲 {:?}・跳び {holes}・{} ms\n", d.raw.len(), d.tris.len(), d.complex.len(), d.range, d.ms);
    for run in d.runs.iter().take(8) {
        out += &format!("    線 {} 点 {} 〜 {}\n", run.len(), run.first().map_or(String::new(), show), run.last().map_or(String::new(), show));
    }
    for run in d.outline.iter().take(4) {
        out += &format!("    縁 {} 点 {} 〜 {}\n", run.len(), show(&run[0]), show(&run[run.len() - 1]));
    }
    out += &format!("    点 {}: {}\n", d.dots.len(), d.dots.iter().take(most).map(show).collect::<Vec<_>>().join(" "));
    out += &format!("    矢印 {}: {}\n", d.arrows.len(), d.arrows.iter().take(most).map(|a| format!("{} → {}", show(&a[0]), show(&a[1]))).collect::<Vec<_>>().join(" "));
    out += &format!("    札 {}\n", d.labels.iter().take(most).map(|l| format!("{} {}", show(&l.0), l.1)).collect::<Vec<_>>().join(" "));
    if !d.keys.is_empty() {
        out += &format!("    鍵 {:?}\n", d.keys);
    }
    for g in d.poi.chunks_exact(6).take(40) {
        out += &format!("    印 種類 {} ({}, {}) {}\n", g[3], g[0], g[1], if g[4] == 0.0 { "○" } else { "●" });
    }
    let _ = (params(names, values), number("0", names, values));
    out
}
