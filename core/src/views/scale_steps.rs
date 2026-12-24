//! 時間尺度の積分 $\int_a^bf\,\Delta t$・$\int_{\mathbb T}f\,\Delta t$ の行の図（文書 41 の CG7）。
//!
//! 離れた点 $t$ には、幅がそこから次の点までの間 $\mu(t)=\sigma(t)-t$・高さ $f(t)$ の柱。区間の所は、ふつうの積分と同じ曲線の下の塗り。
//! 塗った面積が、行の値になる。▶ は、間を半分ずつに分けて点を足していき、ふつうの積分に近づく様子。
//!
//! 𝕋 の読み方と点の並びは [`crate::discrete::scale::walk`]（値の計算と同じ部品）。𝕋 の点は、𝕋 の行の数かスライダーで決まっていれば、横につかめる
//! （[`super::grips`]。積分の端は 𝕋 の点でなければならないので、動かすと端でなくなる点はつかめない）

use super::grips::{grips, Mark};
use super::{Row, Shaped};
use crate::discrete::scale::{walk, Walk};
use crate::expand::Expander;
use crate::parser::Expr;
use crate::scene::{Follow, Frames, InputPoint, Label, Layer, MiniSeries, Part, Role, Scene, Series, Target, Track, BREAK, P3};

/// 間を分ける段の数（$2^k$ 個まで）と、全部の柱の数の目安
const LEVELS: u32 = 7;
const DRAWN: usize = 4096;
/// 曲線の標本の数
const SAMPLES: usize = 480;
/// 間の札を付ける柱の数・つかめる点の数
const TAGS: usize = 6;
const HELD: usize = 16;

fn short(v: f64) -> String {
    super::table::number_text((v * 1e6).round() / 1e6 + 0.0)
}

/// 行の全体が $\int f\,\Delta t$ なら、[`walk`] の引数
fn asked(source: &str) -> Option<Vec<Expr>> {
    match crate::parser::parse_with(source, &crate::expand::names()).ok()? {
        Expr::Op { op, args } if op == "tsint" => Some(args),
        Expr::Binder { op, var, args, body } if op == "tsint" => Some(std::iter::once(Expr::Var(var)).chain(args).chain([*body]).collect()),
        _ => None,
    }
}

fn read(row: &Row) -> Option<Walk> {
    let args = asked(row.source)?;
    let defs = crate::expand::current_defs();
    let mut x = Expander::new(&defs, row.params);
    walk(&mut x, &args, (row.view[0], row.view[1])).ok()
}

pub(crate) fn row(row: &Row) -> Result<Shaped, String> {
    if !row.source.starts_with("@tsint(") {
        return Ok(Shaped::No);
    }
    let Some(w) = crate::expand::isolated(|| read(row)) else { return Ok(Shaped::No) };
    let defs = crate::expand::current_defs();
    let mut x = Expander::new(&defs, row.params);
    let Ok(f) = x.scalar(&w.body).and_then(|e| row.compile(&e, &[&w.letter])) else { return Ok(Shaped::No) };
    crate::expand::set_kind("時間尺度の積分の値".into());
    if !row.draw || w.parts.is_empty() {
        return Ok(Shaped::Over(Scene::default()));
    }
    // ふつうの積分（端から端まで）
    let (a, b) = (w.parts[0].0, w.parts[w.parts.len() - 1].1);
    let whole = Expr::Binder { op: "int".into(), var: w.letter.clone(), args: vec![Expr::Num(a), Expr::Num(b)], body: Box::new(w.body.clone()) };
    let usual = crate::expand::isolated(|| x.number(&whole, "積分")).ok().filter(|v| v.is_finite());
    let values = |xs: &[f64]| {
        let mut out = vec![f64::NAN; xs.len()];
        f.eval_batch_real(&[xs], &mut out);
        out
    };
    Ok(Shaped::Over(scene(row, &w, &values, usual)))
}

fn scene(row: &Row, w: &Walk, f: &dyn Fn(&[f64]) -> Vec<f64>, usual: Option<f64>) -> Scene {
    let mut s = Scene { value_only: true, ..Default::default() };
    let tall = (row.view[3] - row.view[2]).abs();
    let wide = (row.view[1] - row.view[0]).abs();
    let at = |x: f64, y: f64| row.place(&[x, y.clamp(-50.0 * tall, 50.0 * tall), 0.0]);
    let finite = |v: f64| if v.is_finite() { v } else { 0.0 };
    let (a, b) = (w.parts[0].0, w.parts[w.parts.len() - 1].1);
    // 曲線
    let fine: Vec<f64> = (0..=SAMPLES).map(|k| a + (b - a) * k as f64 / SAMPLES as f64).collect();
    let curve: Vec<P3> = fine.iter().zip(f(&fine)).map(|(x, y)| if y.is_finite() { at(*x, y) } else { BREAK }).collect();
    if a < b {
        s.line(Layer::new(Role::Faint, &curve).named("f の曲線"));
    }
    // 区間の所: ふつうの積分と同じ塗り（どのコマでも同じ）
    let mut spans: [Vec<P3>; 2] = Default::default();
    let mut smooth = 0.0;
    for (l, h) in w.parts.iter().filter(|p| p.0 < p.1) {
        let n = ((SAMPLES as f64 * (h - l) / wide).ceil() as usize).clamp(16, 4 * SAMPLES);
        let xs: Vec<f64> = (0..=2 * n).map(|k| l + (h - l) * k as f64 / (2 * n) as f64).collect();
        let ys: Vec<f64> = f(&xs).into_iter().map(finite).collect();
        for k in 0..n {
            let ([p, q], [u, m, v]) = ([xs[2 * k], xs[2 * k + 2]], [ys[2 * k], ys[2 * k + 1], ys[2 * k + 2]]);
            smooth += (q - p) * (u + 4.0 * m + v) / 6.0;
            spans[usize::from(u + v < 0.0)].extend([at(p, 0.0), at(q, 0.0), at(q, v), at(p, 0.0), at(q, v), at(p, u)]);
        }
    }
    // 間ごとの柱（段ごとに、間を 2^k 個に分ける）
    let gaps: Vec<(f64, f64)> = w.parts.windows(2).map(|p| (p[0].1, p[1].0)).collect();
    let levels = (0..=LEVELS).take_while(|k| *k == 0 || gaps.len() << k <= DRAWN).count();
    let levels = if gaps.is_empty() { 1 } else { levels };
    let (mut fills, mut tops): ([Vec<P3>; 2], Vec<P3>) = Default::default();
    let mut dots: Vec<P3> = Vec::new();
    let mut shown: [Vec<f64>; 4] = Default::default();
    let mut sums = Vec::new();
    for level in 0..levels {
        let from = [fills[0].len(), fills[1].len(), tops.len(), dots.len()];
        let n = 1usize << level;
        let lefts: Vec<f64> = gaps.iter().flat_map(|(p, q)| (0..n).map(move |k| p + (q - p) * k as f64 / n as f64)).collect();
        let ys = f(&lefts);
        let mut sum = smooth;
        for (k, (t, y)) in lefts.iter().zip(&ys).enumerate() {
            let (p, q) = gaps[k / n];
            let (width, y) = ((q - p) / n as f64, finite(*y));
            sum += width * y;
            let c = [at(*t, 0.0), at(t + width, 0.0), at(t + width, y), at(*t, y)];
            fills[usize::from(y < 0.0)].extend([c[0], c[1], c[2], c[0], c[2], c[3]]);
            tops.extend(if level < 5 { vec![c[0], c[3], c[2], c[1], BREAK] } else { vec![c[3], c[2], BREAK] });
            if level < 4 {
                dots.push(c[3]);
            }
        }
        for (list, (from, to)) in shown.iter_mut().zip(from.into_iter().zip([fills[0].len(), fills[1].len(), tops.len(), dots.len()])) {
            list.extend([from as f64, (to - from) as f64]);
        }
        sums.push(if w.back { -sum } else { sum });
    }
    let mut tracks = Vec::new();
    for (k, name) in ["区間の所（ふつうの積分と同じ）", "区間の所（引く分）"].into_iter().enumerate() {
        if !spans[k].is_empty() {
            s.fill(Layer::new(Role::Main, &spans[k]).tone(if k == 0 { 2 } else { 1 }).named(name));
        }
    }
    let [plus, minus, top, dot] = shown;
    for ((k, name), data) in ["柱（幅は次の点までの間 μ(t)、高さ f(t)）", "柱（引く分）"].into_iter().enumerate().zip([plus, minus]) {
        if !fills[k].is_empty() {
            let n = s.fill(Layer::new(Role::Main, &fills[k]).tone(k as u8).named(name));
            tracks.push(Track { target: Target::Fills(n), part: Part::Shown, data });
        }
    }
    if !tops.is_empty() {
        let n = s.line(Layer::new(Role::Main, &tops));
        tracks.push(Track { target: Target::Lines(n), part: Part::Shown, data: top });
        let n = s.point(Layer::new(Role::Main, &dots));
        tracks.push(Track { target: Target::Points(n), part: Part::Shown, data: dot });
    }
    // 𝕋 の点と、間の札（軸の上）
    let ticks: Vec<P3> = w.parts.iter().flat_map(|(l, h)| if l == h { vec![at(*l, 0.0)] } else { vec![at(*l, 0.0), at(*h, 0.0)] }).collect();
    s.point(Layer::new(Role::Closed, &ticks).named("𝕋 の点"));
    if gaps.len() <= TAGS {
        for (p, q) in &gaps {
            s.labels.push(Label { at: at(0.5 * (p + q), 0.0), text: format!("μ={}", short(q - p)), role: Role::Aux });
        }
    }
    // つかめる点
    let marks = |w: &Walk| -> Vec<Mark> { w.parts.iter().flat_map(|(l, h)| if l == h { vec![*l] } else { vec![*l, *h] }).take(HELD).map(|t| Mark { at: [t, 0.0], own: [t, 0.0] }).collect() };
    let now = marks(w);
    let mut held = false;
    for (m, write) in now.iter().zip(grips(row, &now, &|r| read(r).map(|w| marks(&w)))) {
        if let Some(write) = write {
            held = true;
            s.handles.push(InputPoint { at: at(m.at[0], 0.0), write, within: None });
        }
    }
    let part = if w.partial { "およそ " } else { "" };
    s.note(match (gaps.is_empty(), w.parts.iter().any(|p| p.0 < p.1)) {
        (true, _) => "離れた点が無いので、ふつうの積分と同じです".to_string(),
        (_, false) => format!("柱の面積（間 μ(t) × f(t)）の合計が {part}{}", short(sums[0])),
        _ => format!("区間の所の面積と、柱の面積（間 μ(t) × f(t)）の合計が {part}{}", short(sums[0])),
    });
    if w.back {
        s.note("上の端のほうが小さいので、面積に − を付けます");
    }
    if held {
        s.note("𝕋 の点を横につかんで動かすと、柱の幅が変わります");
    }
    if levels > 1 {
        if let Some(v) = usual {
            let v = if w.back { -v } else { v };
            s.note(format!("▶ で間を半分ずつ分けると、ふつうの積分 {} に近づきます", short(v)));
        }
        let xs: Vec<f64> = (0..levels).map(|k| (1u32 << k) as f64).collect();
        let mut series = vec![Series { name: "柱と区間の合計".into(), ys: sums.clone() }];
        if let Some(v) = usual {
            series.push(Series { name: "ふつうの積分".into(), ys: vec![if w.back { -v } else { v }; levels] });
        }
        let texts = xs.iter().zip(&sums).map(|(n, v)| if *n == 1.0 { format!("𝕋 のまま: {}", short(*v)) } else { format!("間を {n} 個ずつに: {}", short(*v)) }).collect();
        s.graphs.push(MiniSeries { title: "間を分けたときの合計".into(), xs: xs.clone(), series, log: [true, false], follow: Follow::Frames });
        s.frames = Some(Frames { name: "分ける数".into(), times: xs, at: 0, tracks, texts });
    }
    s
}
