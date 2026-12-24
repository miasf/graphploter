//! 上積分・下積分・振れ幅・全変動・スティルチェス積分の行の絵（文書 28 の RL4b）。値は今までの道、絵は重ねる。
//!
//! ⚙ の値（`web/src/lib/views/DarbouxSettings.svelte`）:
//!
//! | 鍵 | 値 |
//! |---|---|
//! | `bands` | 上積分・下積分の帯: 空（上の和と下の和）・`upper`・`lower` |
//! | `path` | 変動: 空（上がり・下がりの色分け）・`curve`（$V_a^x(f)$ の曲線）・`both` |
//! | `plane` | スティルチェス積分: 空（横に g・縦に f）・`x`（横は x のまま） |

use super::super::{columns, Row, Shaped};
use super::*;
use crate::scene::{Follow, Frames, Label, Layer, MiniSeries, Part as Moves, Role, Scene, Series, Target, Track, BREAK, P3};

/// ▶ の段（区間の数）
const STAGES: [usize; 8] = [1, 2, 4, 8, 16, 32, 64, 128];
/// 曲線 1 本の標本の数
const SAMPLES: usize = 240;

/// この機能の命令か
fn mine(op: &str) -> bool {
    matches!(op, "upint" | "lowint" | "infpart" | "suppart" | "stieltjes" | "variation" | "posvar" | "negvar" | "oscillation")
}

/// 行の絵: 行の全体が、ここの命令 1 つのとき（`y = ω_f(x)` は不連続な点の丸）。計算が途中なら、続きを頼む絵
pub fn row(row: &Row) -> Result<Shaped, String> {
    let text = row.source;
    const HEADS: [&str; 8] = ["@upint", "@lowint", "@infpart", "@suppart", "@stieltjes", "@int", "@variation", "{omega}_("];
    let letter = ["V", "P", "N"].iter().any(|l| text.contains(&format!("{l}_"))) && text.contains("^(");
    if !letter && !HEADS.iter().any(|h| text.contains(h)) {
        return Ok(Shaped::No);
    }
    let curve = text.strip_prefix("y=").or_else(|| text.strip_prefix("y ="));
    let Ok(e) = crate::parser::parse_with(curve.unwrap_or(text).trim_start(), &crate::expand::names()) else { return Ok(Shaped::No) };
    let used = std::cell::Cell::new(false);
    let _ = e.rewrite(&|n| {
        used.set(used.get() || matches!(n, Expr::Op { op, .. } | Expr::Binder { op, .. } if mine(op)));
        None
    });
    if !used.get() {
        return Ok(Shaped::No);
    }
    let defs = crate::expand::current_defs();
    let mut x = Expander::new(&defs, row.params);
    // 時間の足りなかった計算は、誤りでなく「途中」の行にして、画面に続きを頼ませる
    let value = crate::expand::isolated(|| x.scalar(&e));
    if matches!(&value, Err(why) if why.starts_with("計算の途中です")) {
        return Ok(Shaped::Scene(Scene::new("計算の途中（続きを計算しています）")));
    }
    let (op, args) = match e {
        Expr::Op { op, args } if mine(&op) => (op, args),
        Expr::Binder { op, var, args, body } if mine(&op) => (op, std::iter::once(Expr::Var(var)).chain(args).chain([*body]).collect()),
        _ => return Ok(Shaped::No),
    };
    // 値の行の説明（端・点が動く曲線は、今までどおり y = f(x)）
    let value = value.ok().and_then(|v| v.infinity_sign().map(|_| f64::INFINITY).or_else(|| x.constant_value(&v).map(|v| v.re)));
    if curve.is_none() && value.is_some() {
        crate::expand::set_kind(
            match op.as_str() {
                "upint" => "上積分の値",
                "lowint" => "下積分の値",
                "infpart" => "分割を動かした下限",
                "suppart" => "分割を動かした上限",
                "stieltjes" => "スティルチェス積分の値",
                "oscillation" => "振れ幅の値",
                "variation" => "全変動の値",
                "posvar" => "正の変動の値",
                _ => "負の変動の値",
            }
            .into(),
        );
    }
    if !row.draw {
        return Ok(Shaped::Over(Scene::default()));
    }
    // 値の道の注記を二重に出さない。絵にできなければ、機能の名前だけ（値と誤りは今までの道が出す）
    let drawn = crate::expand::isolated(|| match op.as_str() {
        "upint" | "lowint" => ask_integral(&x, &args, op == "upint").and_then(|q| sides(row, &mut x, &q)),
        "infpart" | "suppart" => ask_partition(&mut x, &args, op == "infpart").and_then(|q| sides(row, &mut x, &q)),
        "stieltjes" => weights(row, &mut x, &args),
        "oscillation" => swings(row, &mut x, &args),
        _ => path_scene(row, &mut x, &args, match op.as_str() {
            "variation" => Side::Both,
            "posvar" => Side::Up,
            _ => Side::Down,
        }),
    });
    Ok(Shaped::Over(drawn.unwrap_or_default()))
}

/// 四角 1 つ（三角形 2 つ）
fn rect(row: &Row, out: &mut Vec<P3>, (a, b): (f64, f64), (lo, hi): (f64, f64)) {
    let at = |x: f64, y: f64| row.place(&[x, y, 0.0]);
    let (p, q, r, s) = (at(a, lo), at(b, lo), at(b, hi), at(a, hi));
    out.extend([p, q, r, p, r, s]);
}

/// 関数 1 つの、小区間の上限・下限を何度も求める道具（場合ごとの、上がるだけ・下がるだけの区間から）
struct Table {
    parts: Vec<(Shape, Vec<(Run, Program)>, Vec<(f64, f64)>, Program)>,
}

impl Table {
    fn new(x: &Expander, parts: Vec<Part>, var: &str) -> Result<Table, String> {
        let program = |e: &Expr| Program::compile_with(e, &[var], x.params);
        let parts = parts
            .into_iter()
            .map(|p| {
                let size = 10.0_f64.max(2.0 * p.shape.a.abs()).max(2.0 * p.shape.b.abs());
                let (mut runs, mut stuck) = (Vec::new(), p.shape.unknown.clone());
                for g in &p.shape.gaps {
                    let (r, more) = rises(g, var, x.params, size);
                    let e = program(&g.e)?;
                    runs.extend(r.into_iter().map(|r| (r, e.clone())));
                    stuck.extend(more);
                }
                Ok((p.shape, runs, stuck, program(&p.e)?))
            })
            .collect::<Result<Vec<_>, String>>()?;
        Ok(Table { parts })
    }

    /// $[u, v]$ の上の (下限, 上限)
    fn range(&self, u: f64, v: f64) -> (f64, f64) {
        let mut all: Vec<f64> = Vec::new();
        let at = |p: &Program, xs: &[f64]| {
            let mut out = vec![f64::NAN; xs.len()];
            p.eval_batch_real(&[xs], &mut out);
            out
        };
        for (shape, runs, stuck, whole) in &self.parts {
            for (r, e) in runs.iter().filter(|(r, _)| r.a < v && u < r.b) {
                all.push(if u <= r.a { r.from } else { at(e, &[u])[0] });
                all.push(if v >= r.b { r.to } else { at(e, &[v])[0] });
            }
            all.extend(shape.nodes.iter().filter(|n| u <= n.x && n.x <= v).filter_map(|n| n.v));
            for &(p, q) in stuck.iter().filter(|s| s.0 < v && u < s.1) {
                let (p, q) = (p.max(u), q.min(v));
                let xs: Vec<f64> = (0..=256).map(|k| p + (q - p) * k as f64 / 256.0).collect();
                all.extend(at(whole, &xs));
            }
        }
        all.iter().filter(|v| !v.is_nan()).fold((INF, -INF), |(l, h), &v| (l.min(v), h.max(v)))
    }
}

/// 上の和と下の和の帯が、分割を細かくすると閉じていく（閉じない）様子
fn sides(row: &Row, x: &mut Expander, q: &Ask) -> Result<Scene, String> {
    let (Some(a), Some(b)) = (constant(x, &q.a)?, constant(x, &q.b)?) else { return Ok(Scene::default()) };
    let (a, b) = (a.min(b), a.max(b));
    if !(a < b) || !(b - a).is_finite() {
        return Ok(Scene::default());
    }
    let f = applied(x, &q.f, &q.var);
    let list = parts(x, &f, &q.var, a, b)?;
    let table = Table::new(x, list, &q.var)?;
    // dg で測るときの、区間ごとの重み g(x_k) − g(x_{k−1})
    let g = match &q.g {
        Some(g) => {
            let g = applied(x, g, &q.var);
            Some(Program::compile_with(&x.scalar(&g)?, &[&q.var], x.params)?)
        }
        None => None,
    };
    let weigh = |xs: &[f64]| -> Vec<f64> {
        match &g {
            None => xs.windows(2).map(|w| w[1] - w[0]).collect(),
            Some(g) => {
                let mut out = vec![f64::NAN; xs.len()];
                g.eval_batch_real(&[xs], &mut out);
                out.windows(2).map(|w| w[1] - w[0]).collect()
            }
        }
    };
    let which = row.settings.text("bands").unwrap_or("").to_string();
    // ∞ まで続く帯は、見えている範囲の少し外まで
    let (low, high) = (row.view[2], row.view[3]);
    let clip = |v: f64| v.clamp(low.min(0.0) - (high - low), high.max(0.0) + (high - low));
    let stages: &[usize] = if q.whole { &STAGES[..1] } else if row.coarse { &STAGES[..6] } else { &STAGES };
    let (mut fill, mut gap, mut edge): (Vec<P3>, Vec<P3>, Vec<P3>) = Default::default();
    let (mut shown_fill, mut shown_gap, mut shown_edge) = (Vec::new(), Vec::new(), Vec::new());
    let (mut texts, mut uppers, mut lowers) = (Vec::new(), Vec::new(), Vec::new());
    for &n in stages {
        let from = (fill.len(), gap.len(), edge.len());
        let xs: Vec<f64> = (0..=n).map(|k| a + (b - a) * k as f64 / n as f64).collect();
        let (mut upper, mut lower) = (0.0, 0.0);
        for (w, d) in xs.windows(2).zip(weigh(&xs)) {
            let (lo, hi) = table.range(w[0], w[1]);
            if lo > hi {
                continue;
            }
            let part = |v: f64| if d == 0.0 || v == 0.0 { 0.0 } else { v * d };
            (upper, lower) = (upper + part(hi), lower + part(lo));
            let (lo, hi) = (clip(lo), clip(hi));
            // 下の和（0 から下限まで）と、上の和との間
            let base = if which == "upper" { hi } else { lo };
            rect(row, &mut fill, (w[0], w[1]), (base.min(0.0), base.max(0.0)));
            if which.is_empty() {
                rect(row, &mut gap, (w[0], w[1]), (lo, hi));
            }
            for v in if which == "upper" { vec![hi] } else if which == "lower" { vec![lo] } else { vec![lo, hi] } {
                edge.extend([row.place(&[w[0], v, 0.0]), row.place(&[w[1], v, 0.0]), BREAK]);
            }
        }
        for (shown, from, to) in [(&mut shown_fill, from.0, fill.len()), (&mut shown_gap, from.1, gap.len()), (&mut shown_edge, from.2, edge.len())] {
            shown.extend([from as f64, (to - from) as f64]);
        }
        texts.push(format!("{n} 等分: 下の和 {} ≤ 上の和 {}", told(lower), told(upper)));
        uppers.push(if upper.is_finite() { upper } else { f64::NAN });
        lowers.push(if lower.is_finite() { lower } else { f64::NAN });
    }
    let mut s = Scene::default();
    let first = s.fill(Layer::new(Role::Main, &fill).named(if which == "upper" { "上の和" } else { "下の和" }));
    let mut tracks = vec![Track { target: Target::Fills(first), part: Moves::Shown, data: shown_fill }];
    if !gap.is_empty() {
        let second = s.fill(Layer::new(Role::Result, &gap).named("上の和との差"));
        tracks.push(Track { target: Target::Fills(second), part: Moves::Shown, data: shown_gap });
    }
    let line = s.line(Layer::new(Role::Aux, &edge));
    tracks.push(Track { target: Target::Lines(line), part: Moves::Shown, data: shown_edge });
    if stages.len() > 1 {
        let times: Vec<f64> = stages.iter().map(|n| *n as f64).collect();
        let series = vec![Series { name: "上の和".into(), ys: uppers }, Series { name: "下の和".into(), ys: lowers }];
        s.graphs.push(MiniSeries { title: "区間の数と、上の和・下の和".into(), xs: times.clone(), series, log: [true, false], follow: Follow::Frames });
        s.frames = Some(Frames { name: "n".into(), times, at: 2, tracks, texts });
    }
    Ok(s)
}

/// 振れ幅: 区間・点の上の、上限と下限の間。曲線 $y=\omega_f(x)$ には、不連続な点の丸
fn swings(row: &Row, x: &mut Expander, args: &[Expr]) -> Result<Scene, String> {
    let [f, at] = args else { return Ok(Scene::default()) };
    let mut s = Scene::default();
    let (low, high) = (row.view[2], row.view[3]);
    let clip = |v: f64| v.clamp(low - (high - low), high + (high - low));
    let bar = |s: &mut Scene, x: f64, lo: f64, hi: f64| {
        s.line(Layer::new(Role::Result, &[row.place(&[x, clip(lo), 0.0]), row.place(&[x, clip(hi), 0.0])]).named("振れ幅"));
    };
    if let Some(set) = set_of(at) {
        let r = reach_of(x, f, set)?;
        let (a, b) = match set {
            SetE::Interval { lo, hi, .. } => (constant(x, lo)?, constant(x, hi)?),
            _ => (None, None),
        };
        let (Some(a), Some(b)) = (a, b) else { return Ok(s) };
        let (a, b) = (a.max(row.view[0]), b.min(row.view[1]));
        if !(a <= b) {
            return Ok(s);
        }
        let mut band = Vec::new();
        rect(row, &mut band, (a, b), (clip(r.lo), clip(r.hi)));
        s.fill(Layer::new(Role::Result, &band));
        let level = |v: f64| [row.place(&[a, clip(v), 0.0]), row.place(&[b, clip(v), 0.0]), BREAK];
        s.line(Layer::new(Role::Aux, &[level(r.hi), level(r.lo)].concat()));
        bar(&mut s, b, r.lo, r.hi);
        for (v, word) in [(r.hi, "上限"), (r.lo, "下限")] {
            if v.is_finite() {
                s.labels.push(Label { at: row.place(&[b, v, 0.0]), text: format!("{word} {}", told(v)), role: Role::Result });
            }
        }
        return Ok(s);
    }
    let at = x.scalar(at)?;
    if let Some(p) = constant(x, &at)? {
        let var = moving(x, f);
        let e = applied(x, f, &var);
        let h = 2.0_f64.powi(-20) * p.abs().max(1.0);
        let r = reach_over(x, &e, &var, &SetE::Interval { lo: num(p - h), hi: num(p + h), lo_open: false, hi_open: false })?;
        let (w, _) = at_point(x, f, p)?;
        if w > 0.0 {
            bar(&mut s, p, r.lo, r.hi);
        } else {
            s.point(Layer::new(Role::Result, &[row.place(&[p, r.lo, 0.0])]));
        }
        return Ok(s);
    }
    let (_, found) = oscillation_curve(x, f, &at)?;
    // 端の点の座標は、中身が座標そのもののときだけ分かる
    if matches!(&at, Expr::Var(_)) {
        let (dots, holes): (Vec<P3>, Vec<P3>) = found.iter().filter(|(_, w)| w.is_finite()).map(|(p, w)| (row.place(&[*p, *w, 0.0]), row.place(&[*p, 0.0, 0.0]))).unzip();
        if !dots.is_empty() {
            s.point(Layer::new(Role::Closed, &dots));
            s.point(Layer::new(Role::Open, &holes));
            s.note(format!("不連続な点は、見えている範囲に {} 個（そこだけ ω_f(x) > 0）", dots.len()));
        }
    }
    Ok(s)
}

/// 変動: 上がりと下がりの色分け・$V_a^x(f)$ の曲線
fn path_scene(row: &Row, x: &mut Expander, args: &[Expr], side: Side) -> Result<Scene, String> {
    let r = range_of(x, args)?;
    let (left, right) = (row.view[0], row.view[1]);
    let Some(ends) = ordered(x, &r, side.word())? else { return Ok(Scene::default()) };
    let (a, b) = near_ends(ends);
    if !(a < b) {
        return Ok(Scene::default());
    }
    let p = path(x, &r.f, &r.var, a, b)?;
    let mut s = Scene::default();
    let show = row.settings.text("path").unwrap_or("");
    let clip = |v: f64| if v.is_finite() { v } else { f64::NAN };
    // 区間の中の曲線（見えている範囲だけ）
    let trace = |(run, e): &(Run, Expr), shift: &dyn Fn(f64) -> f64| -> Vec<P3> {
        let Ok(g) = Program::compile_with(e, &[&r.var], x.params) else { return Vec::new() };
        let (u, v) = (run.a.max(left), run.b.min(right));
        if !(u < v) {
            return Vec::new();
        }
        let xs: Vec<f64> = (0..=SAMPLES).map(|k| u + (v - u) * k as f64 / SAMPLES as f64).collect();
        let mut ys = vec![f64::NAN; xs.len()];
        g.eval_batch_real(&[&xs], &mut ys);
        // 端では、値が無くても極限につなぐ
        if u == run.a {
            ys[0] = run.from;
        }
        if v == run.b {
            ys[SAMPLES] = run.to;
        }
        xs.iter().zip(&ys).map(|(x, y)| row.place(&[*x, clip(shift(*y)), 0.0])).chain([BREAK]).collect()
    };
    if show != "curve" {
        let (mut up, mut down): (Vec<P3>, Vec<P3>) = Default::default();
        for piece in &p.runs {
            let line = trace(piece, &|v| v);
            if piece.0.to > piece.0.from {
                up.extend(line);
            } else if piece.0.to < piece.0.from {
                down.extend(line);
            }
        }
        for &(at, before, v, after) in &p.jumps {
            for (from, to) in [(before, v), (v, after)] {
                let line = [row.place(&[at, from, 0.0]), row.place(&[at, to, 0.0]), BREAK];
                if to > from {
                    up.extend(line);
                } else if to < from {
                    down.extend(line);
                }
            }
        }
        // 正の変動・負の変動は、数える側だけを目立たせる
        for (line, name, tone, mine) in [(up, "上がり", 1, side != Side::Down), (down, "下がり", 2, side != Side::Up)] {
            if !line.is_empty() {
                s.line(Layer::new(if mine { Role::Result } else { Role::Faint }, &line).tone(tone).named(name));
            }
        }
    }
    if !show.is_empty() && p.endless.is_none() && p.rest.is_none() {
        let mut total = 0.0;
        let mut line = Vec::new();
        let jump = |v: f64| p.jumps.iter().find(|j| j.0 == v);
        for (k, piece) in p.runs.iter().enumerate() {
            let run = piece.0;
            if let Some(j) = jump(run.a) {
                total += if k == 0 { 0.0 } else { side.of(j.2 - j.1) } + side.of(j.3 - j.2);
            }
            let start = total;
            line.extend(trace(piece, &|v| start + side.of(v - run.from)));
            total += side.of(run.to - run.from);
        }
        if !line.is_empty() {
            s.line(Layer::new(Role::Main, &line).tone(3).named(match side {
                Side::Both => "ここまでの全変動",
                Side::Up => "ここまでの上がり",
                Side::Down => "ここまでの下がり",
            }));
        }
    }
    Ok(s)
}

/// 「面積と柱」の図（文書 41 の CG7）の材料: $\int_a^bf\,dg=\int_a^bfg'\,dx+\sum f(x_k)\cdot$ 跳び
fn jumps(row: &Row, x: &mut Expander, args: &[Expr]) -> Result<columns::Found, String> {
    let [Expr::Var(var), a, b, Expr::Tuple(pair)] = args else { return Err("内部エラー: ∫ f dg の形".into()) };
    let [f, g] = pair.as_slice() else { return Err("内部エラー: ∫ f dg の形".into()) };
    weighted(x, f, g, var, a, b)?;
    let (_, _, a, b, back) = oriented(x, a, b)?;
    let w = weight(x, g, var, a, b)?;
    // 下の端のほうが大きければ、全部の符号が逆
    let sign = if back { -1.0 } else { 1.0 };
    let f = applied(x, f, var);
    let part = parts(x, &f, var, a, b)?.swap_remove(0);
    let height = Program::compile_with(&part.e, &[var], x.params)?;
    let eval = |p: &Program, xs: &[f64]| {
        let mut out = vec![f64::NAN; xs.len()];
        p.eval_batch_real(&[xs], &mut out);
        out
    };
    let (left, right) = (row.view[0], row.view[1]);
    let mut out = columns::Found { beyond: a < left || b > right, ..Default::default() };
    // f の折れ目・跳びでも切る
    for gap in &w.shape.gaps {
        let slope = crate::diff::diff(&gap.e, var)?;
        if matches!(slope, Expr::Num(v) if v == 0.0) {
            continue;
        }
        let slope = Program::compile_with(&slope, &[var], x.params)?;
        let (a, b) = (gap.a.max(left), gap.b.min(right));
        let nodes: Vec<f64> = std::iter::once(a).chain(part.shape.nodes.iter().map(|n| n.x).filter(|n| *n > a && *n < b)).chain([b]).collect();
        for w in nodes.windows(2).filter(|w| w[1] > w[0]) {
            let n = ((2.0 * SAMPLES as f64 * (w[1] - w[0]) / (right - left)).ceil() as usize).max(8);
            let pad = 1e-9 * (w[1] - w[0]);
            let at = |k: usize| w[0] + (w[1] - w[0]) * k as f64 / n as f64;
            let xs: Vec<f64> = (0..=n).map(|k| at(k).clamp(w[0] + pad, w[1] - pad)).collect();
            let (fs, ds) = (eval(&height, &xs), eval(&slope, &xs));
            out.cells.extend((0..n).map(|k| ([at(k), at(k + 1)], [sign * fs[k] * ds[k], sign * fs[k + 1] * ds[k + 1]])));
        }
    }
    for step in &w.steps {
        let height = around(&part.shape, &part.e, var, x.params, step.x).v.unwrap_or(f64::NAN);
        out.bars.push(columns::Bar { x: step.x, height, weight: sign * (step.left + step.right) });
    }
    out.stairs = Some(put(&w.e, var, &Expr::Var("x".into())));
    Ok(out.gathered())
}

/// スティルチェス積分: 横に $g(x)$・縦に $f(x)$ を取った面積（跳びは、高さ f・幅が跳びの大きさの四角）
fn weights(row: &Row, x: &mut Expander, args: &[Expr]) -> Result<Scene, String> {
    let [Expr::Var(var), a, b, Expr::Tuple(pair)] = args else { return Ok(Scene::default()) };
    let [f, g] = pair.as_slice() else { return Ok(Scene::default()) };
    if columns::on(row, "plane") {
        let f = crate::expand::isolated(|| jumps(row, x, args))?;
        let read = |row: &Row| {
            let defs = crate::expand::current_defs();
            let mut x = Expander::new(&defs, row.params);
            let Ok(Expr::Binder { var, args, body, .. }) = crate::parser::parse_with(row.source, &crate::expand::names()) else { return None };
            let args: Vec<Expr> = std::iter::once(Expr::Var(var)).chain(args).chain([*body]).collect();
            jumps(row, &mut x, &args).ok()
        };
        return Ok(crate::expand::isolated(|| columns::scene(row, &f, &read)));
    }
    // 値が無いなら、絵も出さない（理由は値の道が言う）
    weighted(x, f, g, var, a, b)?;
    let (_, _, a, b, _) = oriented(x, a, b)?;
    let w = weight(x, g, var, a, b)?;
    let f = applied(x, f, var);
    let part = parts(x, &f, var, a, b)?.swap_remove(0);
    let height = Program::compile_with(&part.e, &[var], x.params)?;
    let along = row.settings.text("plane") == Some("x");
    let (mut fill, mut curve, mut steps, mut bars): (Vec<P3>, Vec<P3>, Vec<P3>, Vec<P3>) = Default::default();
    let eval = |p: &Program, xs: &[f64]| {
        let mut out = vec![f64::NAN; xs.len()];
        p.eval_batch_real(&[xs], &mut out);
        out
    };
    for g in &w.shape.gaps {
        let slope = Program::compile_with(&crate::diff::diff(&g.e, var)?, &[var], x.params)?;
        let place = Program::compile_with(&g.e, &[var], x.params)?;
        // 端の点そのものは避ける（値の無いことがある）
        let pad = 1e-9 * (g.b - g.a);
        let xs: Vec<f64> = (0..=SAMPLES).map(|k| g.a + pad + (g.b - g.a - 2.0 * pad) * k as f64 / SAMPLES as f64).collect();
        let (fs, gs, ds) = (eval(&height, &xs), eval(&place, &xs), eval(&slope, &xs));
        let points: Vec<(f64, f64)> = if along { xs.iter().zip(fs.iter().zip(&ds)).map(|(x, (f, d))| (*x, f * d)).collect() } else { gs.iter().copied().zip(fs.iter().copied()).collect() };
        for p in points.windows(2) {
            let ((u, p), (v, q)) = (p[0], p[1]);
            if [u, v, p, q].iter().all(|c| c.is_finite()) && u != v {
                let at = |x: f64, y: f64| row.place(&[x, y, 0.0]);
                fill.extend([at(u, 0.0), at(v, 0.0), at(v, q), at(u, 0.0), at(v, q), at(u, p)]);
            }
        }
        curve.extend(points.iter().map(|p| row.place(&[p.0, p.1, 0.0])).chain([BREAK]));
    }
    for step in &w.steps {
        let h = around(&part.shape, &part.e, var, x.params, step.x).v.unwrap_or(f64::NAN);
        let d = step.left + step.right;
        if along {
            bars.extend([row.place(&[step.x, 0.0, 0.0]), row.place(&[step.x, h * d, 0.0]), BREAK]);
            continue;
        }
        let g = solver(var, x.params, a, b).value(&w.e, step.x).v;
        let (from, to) = (g - step.left, g + step.right);
        rect(row, &mut steps, (from, to), (0.0, h));
        bars.extend([row.place(&[from, h, 0.0]), row.place(&[to, h, 0.0]), BREAK]);
    }
    let mut s = Scene::default();
    if !fill.is_empty() {
        s.fill(Layer::new(Role::Main, &fill).named("なめらかな所"));
        s.line(Layer::new(Role::Main, &curve));
    }
    if !steps.is_empty() {
        s.fill(Layer::new(Role::Result, &steps).named("g の跳び"));
    }
    if !bars.is_empty() {
        s.line(Layer::new(Role::Result, &bars).named(if along { "f × g の跳び" } else { "" }));
    }

    s.note(if along { "横は x。塗りは f g′、棒は f × g の跳びの大きさ" } else { "横に g(x)、縦に f(x) を取った絵（塗った面積が値。g が減る所と f < 0 の所は引く）" });
    Ok(s)
}
