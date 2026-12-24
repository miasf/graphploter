//! 足し算でない積分の絵（文書 41 の CG8）。
//!
//! 関数の下を横に切った層（集合 $\{f\ge t\}$ の上の横長の帯）の右に、普通の測度（$\lambda$・個数・表なら 1 点ずつの $\nu$ の和）で測った帯、
//! その右に $\nu(\{f\ge t\})$ を長さにした帯を、同じ高さ・同じ色で並べる。帯の面積の合計が、それぞれの積分の値。
//! 普通の測度の帯を先に置くのは、$\nu$ のスライダーを動かしても、ほかの帯の場所が動かないように。
//! ▶ は、いちばん高い層から 1 枚ずつ切る。左の ● をつかむと、切る高さ $t$ が動き、そこでの $\nu(\{f\ge t\})$ を言う。
//! $(S)\int$ では、普通の測度の帯は出さず、$\nu$ の帯の形に入るいちばん大きい正方形（1 辺が値）を重ねる
//!
//! ⚙: `caplayers`（層の数。数直線の関数）・`capcut`（切る高さの、下端から上端までの割合）

use super::super::exprs::{self, num};
use super::super::mass::{Kind, Mass, Measure, Part as Piece};
use super::super::{short, spans};
use super::integral::{asked, choquet, layers, listed, sugeno, title, Asked, Layers, Way, HEIGHT};
use super::{Capacity, Check, Held, Leaf, Rule};
use crate::expand::Expander;
use crate::parser::{Expr, SetE};
use crate::scene::{Follow, Frames, InputPoint, Label, Layer, MiniSeries, Palette, Part, Role, Scene, Series, Target, Track, Write, BREAK, P3};
use crate::views::Row;

/// 層の数の既定（⚙ `caplayers`。画面の MeasureSettings.svelte と同じ数に）
const LAYERS: f64 = 12.0;
/// 絵の標本の数（範囲の幅あたり）
const SAMPLES: usize = 480;
/// 層 1 枚の帯の長さの平均を取る、高さの数
const FINE: usize = 16;
/// 段がこれより多い有限集合は、数直線の関数と同じく、同じ厚さの層で切る
const FEW: usize = 48;

/// 集合関数の定義の行
pub(in crate::views::measure) fn definition(row: &Row, name: &str, held: &Held) -> Result<Scene, String> {
    let defs = crate::expand::current_defs();
    let mut x = Expander::new(&defs, row.params);
    let c = super::of_held(&mut x, name, held)?;
    let n = c.name.clone();
    let check = c.check(&mut x, None)?;
    let mut out = match &check {
        // d(A) = 2|A| + 1 のような、測度の名前でない定義は、積分に使えないことだけを言う
        Check::Broken(why) if c.only_sizes() && !name.starts_with("mu") && !name.starts_with("nu") => {
            let mut s = Scene::new("集合の大きさの式");
            s.note(format!("増えるだけの集合関数ではないので、(C)∫・(S)∫ には使えません（{why}）"));
            return Ok(s);
        }
        Check::Broken(why) => return Err(format!("{n} は増えるだけの集合関数ではありません。{why}")),
        Check::Proven => Scene::new(format!("集合関数。増えるだけで、{n}(∅) = 0")),
        Check::Unsure => {
            let mut s = Scene::new(format!("集合関数。{n}(∅) = 0"));
            s.note("増えるだけ（A ⊆ B なら値も減らない）かは、確かめきれていません");
            s
        }
    };
    match &c.rule {
        Rule::Table { points, .. } => {
            let whole = SetE::Finite(points.iter().map(|p| p.1.clone()).collect());
            if let Some(l) = c.lattice(&mut x, &whole) {
                // 値のスライダーを動かして性質が変わっても、行の数と形は変えない（下の行の位置が動かないように）
                let v = |m: u64| short(l.values[m as usize]);
                let t = |m: u64| super::subset(&l.points, m);
                let sum = |a: u64, b: u64, says: &str| format!("{n}({}) + {n}({}) = {} + {}、{n}({}) = {}（{says}）", t(a), t(b), v(a), v(b), t(a | b), v(a | b));
                match l.additive() {
                    Ok(()) if l.points.len() < 2 => out.note("足し算が成り立つので、測度です"),
                    Ok(()) => {
                        out.note(sum(1, 2, "足し算が成り立ちます"));
                        out.note(format!("測度: どの A・B でも {n}(A∪B) + {n}(A∩B) = {n}(A) + {n}(B)"));
                    }
                    Err((a, b)) => {
                        out.note(sum(a, b, "足し算は成り立ちません"));
                        let bend = l.bend();
                        out.note(match (bend.convex, bend.concave) {
                            (Ok(()), _) => format!("凸: どの A・B でも {n}(A∪B) + {n}(A∩B) ≥ {n}(A) + {n}(B)"),
                            (_, Ok(())) => format!("凹: どの A・B でも {n}(A∪B) + {n}(A∩B) ≤ {n}(A) + {n}(B)"),
                            (Err(a), Err(b)) => format!("凸でも凹でもありません（{a} では和のほうが大きく、{b} では小さい）"),
                        });
                    }
                }
            }
        }
        Rule::Formula { .. } => {
            if let Some(t) = apart(&mut x, &c) {
                out.note(t);
            }
        }
    }
    Ok(out)
}

/// 足し算の崩れる 2 つの集合（実際に測ったもの。崩れなければ、合っている 2 つ）
fn apart(x: &mut Expander, c: &Capacity) -> Option<String> {
    let span = |a: f64, b: f64| SetE::Interval { lo: num(a), hi: num(b), lo_open: a > 0.0, hi_open: false };
    let set = |v: &[f64]| SetE::Finite(v.iter().map(|v| num(*v)).collect());
    let list = [
        ([span(0.0, 1.0), span(1.0, 2.0), span(0.0, 2.0)], ["[0, 1]", "(1, 2]", "[0, 2]"]),
        ([span(0.0, 0.5), span(0.5, 1.0), span(0.0, 1.0)], ["[0, 1/2]", "(1/2, 1]", "[0, 1]"]),
        ([set(&[1.0]), set(&[2.0]), set(&[1.0, 2.0])], ["{1}", "{2}", "{1, 2}"]),
    ];
    let n = c.name.clone();
    let mut fits = None;
    for (sets, texts) in list {
        let v: Vec<Option<f64>> = sets.iter().map(|s| crate::expand::isolated(|| c.size(x, s)).ok().map(|m| m.value)).collect();
        if let [Some(a), Some(b), Some(ab)] = v[..] {
            let say = |says: &str| format!("{n}({}) + {n}({}) = {} + {}、{n}({}) = {}（{says}）", texts[0], texts[1], short(round(a)), short(round(b)), texts[2], short(round(ab)));
            if ab.is_finite() && super::order(a + b, ab) != std::cmp::Ordering::Equal {
                return Some(say("足し算は成り立ちません"));
            }
            fits = fits.or_else(|| Some(say("この 2 つでは合っています")));
        }
    }
    fits
}

/// 比べる普通の測度（層の帯の 2 つ目）と、その名前
fn usual(q: &Asked) -> Option<Capacity> {
    if q.by.measure.is_some() || q.way == Way::Sugeno {
        return None;
    }
    match &q.by.rule {
        Rule::Formula { leaves, .. } => {
            let (m, name) = match leaves.first()? {
                Leaf::Measure(m) => (m.clone(), "もとの測度"),
                Leaf::Size(_) => return Some(Capacity { name: "足し算の大きさ".into(), rule: Rule::Formula { leaves: vec![leaves[0].clone()], g: exprs::var(&super::letter(0)) }, whole: None, measure: None }),
            };
            let plain = matches!(m.parts.as_slice(), [Piece { scale: Expr::Num(1.0), kind: Kind::Density(Expr::Num(1.0)), on: None, .. }]);
            Some(Capacity::of_measure(m, if plain { "長さ".into() } else { name.into() }))
        }
        Rule::Table { points, values } => {
            let parts = points.iter().enumerate().map(|(k, p)| Piece { scale: values[1 << k].expr.clone(), kind: Kind::Point(vec![p.1.clone()]), dim: 1, on: None }).collect();
            Some(Capacity::of_measure(Measure { parts, assumed: None }, "1 点ずつの和".into()))
        }
    }
}

/// 高さ t での帯の長さ（負の高さでは、足りない分 $\nu(X)-\nu(\{f\ge t\})$）
struct Bars {
    /// 区間の下端・上端と、中での式
    steps: Vec<(f64, f64, Expr)>,
    whole: f64,
    low: f64,
    high: f64,
}

impl Bars {
    fn of(l: &Layers) -> Bars {
        Bars { steps: l.steps.iter().map(|s| (s.lo.value, s.hi.value, s.size.clone())).collect(), whole: l.whole.value, low: l.low.value, high: l.high.value }
    }

    /// $\nu(\{f\ge t\})$
    fn size(&self, t: f64, row: &Row) -> f64 {
        if t <= self.low {
            return self.whole;
        }
        if t > self.high {
            return 0.0;
        }
        self.steps.iter().find(|s| t > s.0 && t <= s.1).and_then(|s| exprs::value(&exprs::put(&s.2, HEIGHT, &num(t)), row.params)).unwrap_or(f64::NAN)
    }

    fn length(&self, t: f64, row: &Row) -> f64 {
        if t >= 0.0 { self.size(t, row) } else { self.whole - self.size(t, row) }
    }
}

/// 絵の中の、関数の側: 点の並びか、区間ごとの標本
enum Graph {
    Points(Vec<(f64, f64)>),
    Line(Vec<(f64, f64, f64)>),
}

impl Graph {
    /// 高さ `t` 以上（負の高さなら、`t` 未満）の所の横の範囲
    fn spans(&self, t: f64, half: f64) -> Vec<(f64, f64)> {
        let inside = |v: f64| if t >= 0.0 { v >= t } else { v < t };
        match self {
            Graph::Points(p) => p.iter().filter(|p| inside(p.1)).map(|p| (p.0 - half, p.0 + half)).collect(),
            Graph::Line(cells) => {
                let mut out: Vec<(f64, f64)> = Vec::new();
                for (a, b, _) in cells.iter().filter(|c| inside(c.2)) {
                    match out.last_mut() {
                        Some(l) if (l.1 - a).abs() < 1e-9 * (1.0 + a.abs()) => l.1 = *b,
                        _ => out.push((*a, *b)),
                    }
                }
                out
            }
        }
    }
}

/// $\int$ の行に重ねる絵。足し算でない積分の行でなければ None
pub(in crate::views::measure) fn over(row: &Row, x: &mut Expander, e: &Expr) -> Option<Scene> {
    let Expr::Binder { op, var, args, body } = e else { return None };
    if op != "lebint" {
        return None;
    }
    let all = vec![exprs::var(var), args.first()?.clone(), args.get(1)?.clone(), (**body).clone()];
    // 値の誤りは、値の欄が言う
    let q = crate::expand::isolated(|| asked(x, &all))?;
    let made = q.and_then(|q| {
        crate::expand::set_kind(format!("{}の値", title(q.way)));
        crate::expand::isolated(|| scene(row, x, &q))
    });
    Some(made.unwrap_or_default())
}

fn scene(row: &Row, x: &mut Expander, q: &Asked) -> Result<Scene, String> {
    let mut out = Scene::default();
    let own = layers(x, q)?;
    let value = match q.way {
        Way::Choquet => choquet(x, q, &own)?,
        Way::Sugeno => sugeno(x, q, &own)?,
    };
    let other = usual(q).and_then(|by| {
        let q = Asked { by, way: Way::Choquet, ..q.clone() };
        let l = layers(x, &q).ok()?;
        let v = choquet(x, &q, &l).ok()?;
        Some((Bars::of(&l), v.value, q.by.name.clone()))
    });
    let bars = Bars::of(&own);
    let Some((graph, left, right)) = graph(row, x, q, &own) else { return Ok(out) };
    let wide = row.view[1] - row.view[0];
    let (low, high) = (own.low.value.min(0.0).max(row.view[2]), own.high.value.max(0.0).min(row.view[3]));
    if high <= low {
        return Ok(out);
    }
    let cuts = heights(row, &own, low, high);
    let gap = 0.05 * wide;
    let half = match &graph {
        Graph::Points(p) => p.windows(2).map(|w| w[1].0 - w[0].0).fold(0.12 * wide, f64::min) * 0.3,
        Graph::Line(_) => 0.0,
    };
    let (left, right) = (left - half, right + half);
    // 帯の左端: 関数の右に普通の測度（second）、そのいちばん長い帯の右に ν（first）
    let longest = |b: &Bars| cuts.windows(2).map(|w| b.length(0.5 * (w[0] + w[1]), row)).filter(|v| v.is_finite()).fold(0.0, f64::max);
    let second = right + gap;
    let first = other.as_ref().map_or(second, |o| second + longest(&o.0) + gap);
    let at = |x: f64, y: f64| row.place(&[x, y, 0.0]);
    let name = format!("{} の帯", q.by.name);
    let other_name = other.as_ref().map(|o| format!("{}の帯", o.2)).unwrap_or_default();
    let cap = |v: f64| if v.is_finite() { v } else { 4.0 * wide };
    let tall = row.view[3] - row.view[2];
    // 高い層から
    let mut layers_: Vec<[f64; 2]> = cuts.windows(2).map(|w| [w[0], w[1]]).collect();
    layers_.reverse();
    let mut fills: [(Vec<P3>, Vec<f32>); 3] = Default::default();
    let mut counts: [Vec<usize>; 3] = Default::default();
    let mut texts = Vec::new();
    let mut sums = (0.0, 0.0);
    let mut told: (Vec<f64>, Vec<f64>) = Default::default();
    for (k, [a, b]) in layers_.iter().enumerate() {
        let mid = 0.5 * (a + b);
        let color = (layers_.len() - k) as f32;
        let mut block = |k: usize, p: f64, q: f64| {
            if q > p {
                // 層の間に、細いすき間
                let thin = (0.06 * (b - a)).min(0.0035 * tall);
                fills[k].0.extend([at(p, a + thin), at(q, a + thin), at(q, b - thin), at(p, a + thin), at(q, b - thin), at(p, b - thin)]);
                fills[k].1.extend([color; 6]);
            }
        };
        for (p, q) in graph.spans(mid, half) {
            block(0, p, q);
        }
        // 合計は、層の中を細かく見た平均で
        let mean = |bars: &Bars| (0..FINE).map(|j| bars.length(a + (b - a) * (j as f64 + 0.5) / FINE as f64, row)).sum::<f64>() / FINE as f64;
        let long = bars.length(mid, row);
        block(1, first, first + cap(long));
        let sign = if mid < 0.0 { -1.0 } else { 1.0 };
        sums.0 += sign * mean(&bars) * (b - a);
        let mut text = format!("t = {}: {} = {}", short(round(mid)), size_text(&q.by.name, mid), short(round(long)));
        if let Some((o, ..)) = &other {
            let long = o.length(mid, row);
            block(2, second, second + cap(long));
            sums.1 += sign * mean(o) * (b - a);
            text += &format!("、{} {}", o_name(&other), short(round(long)));
        }
        texts.push(text);
        told.0.push(sums.0);
        told.1.push(sums.1);
        for (c, f) in counts.iter_mut().zip(&fills) {
            c.push(f.0.len());
        }
    }
    let mut tracks = Vec::new();
    let names = ["横に切った層".to_string(), name.clone(), other_name.clone()];
    for (k, (points, values)) in fills.iter().enumerate().filter(|(_, f)| !f.0.is_empty()) {
        let layer = Layer { range: Some((0.0, layers_.len() as f64 + 1.0)), ..Layer::new(if k == 2 { Role::Aux } else { Role::Main }, points).colored(values.clone(), Palette::Value).named(&names[k]) };
        let id = out.fill(layer);
        tracks.push(Track { target: Target::Fills(id), part: Part::Shown, data: counts[k].iter().flat_map(|n| [0.0, *n as f64]).collect() });
    }
    // 帯の左端の線（0 の長さ）
    let base = |v: f64| [at(v, low), at(v, high), BREAK];
    let mut stand: Vec<P3> = base(first).to_vec();
    if other.is_some() {
        stand.extend(base(second));
    }
    out.line(Layer::new(Role::Aux, &stand));
    curve(&mut out, row, &graph);
    // 積分の値と、普通の積分の値
    // （上は、幅の狭い画面で表示の切り替えのボタンに隠れるので、軸の下に）
    let under = |v: f64| at(v, low - 0.07 * tall);
    match q.way {
        Way::Choquet => out.labels.push(Label { at: under(first), text: format!("{}: 面積 {}", q.by.name, short(value.value)), role: Role::Result }),
        Way::Sugeno => square(&mut out, row, first, &value, &under),
    }
    if let Some((_, v, n)) = &other {
        // 隣の札と重なるほど近ければ、もう 1 段下へ
        let place = if first - second > 0.25 * wide { under(second) } else { at(second, low - 0.13 * tall) };
        out.labels.push(Label { at: place, text: format!("{n}: 面積 {}", short(*v)), role: Role::Aux });
    }
    cut(&mut out, row, q, &bars, &graph, (low, high), (left, first), half);
    if layers_.len() > 1 {
        let times: Vec<f64> = (1..=layers_.len()).map(|k| k as f64).collect();
        let mut series = vec![Series { name: format!("{} の帯の合計", q.by.name), ys: told.0 }];
        if let Some((_, _, n)) = &other {
            series.push(Series { name: format!("{n}の帯の合計"), ys: told.1 });
        }
        if q.way == Way::Choquet {
            out.graphs.push(MiniSeries { title: "上から切った層の合計".into(), xs: times.clone(), series, log: [false, false], follow: Follow::Frames });
        }
        out.frames = Some(Frames { name: "上から切った層".into(), at: times.len() - 1, times, tracks, texts });
    }
    Ok(out)
}

fn o_name(o: &Option<(Bars, f64, String)>) -> String {
    o.as_ref().map_or(String::new(), |o| o.2.clone())
}

/// 図の札の数（4 桁）
fn round(v: f64) -> f64 {
    if v == 0.0 || !v.is_finite() {
        return v;
    }
    let k = 10f64.powi(3 - v.abs().log10().floor() as i32);
    (v * k).round() / k
}

fn size_text(n: &str, t: f64) -> String {
    if t >= 0.0 { format!("{n}({{f ≥ t}})") } else { format!("{n}(全体) − {n}({{f ≥ t}})") }
}

/// 層の境の高さ（下から）: 有限集合は値の所、ほかは等分。0 は必ず境に
fn heights(row: &Row, l: &Layers, low: f64, high: f64) -> Vec<f64> {
    let mut out: Vec<f64> = vec![low, high, 0.0];
    if !l.points.is_empty() && l.points.len() <= FEW {
        out.extend(l.points.iter().map(|p| p.1.value));
    } else {
        let n = row.settings.number("caplayers", LAYERS).round().clamp(1.0, 400.0);
        let step = (high - low) / n;
        // 0 から上と下へ
        let mut t = step;
        while t < high - 1e-9 * (high - low) {
            out.push(t);
            t += step;
        }
        t = -step;
        while t > low + 1e-9 * (high - low) {
            out.push(t);
            t -= step;
        }
    }
    out.retain(|t| *t >= low && *t <= high);
    out.sort_by(f64::total_cmp);
    out.dedup_by(|a, b| (*a - *b).abs() <= 1e-9 * (high - low));
    out
}

/// 関数の側の標本と、横の範囲
fn graph(row: &Row, x: &mut Expander, q: &Asked, l: &Layers) -> Option<(Graph, f64, f64)> {
    let (view_lo, view_hi) = (row.view[0], row.view[1]);
    if !l.points.is_empty() {
        let mut p: Vec<(f64, f64)> = l.points.iter().map(|p| (p.0, p.1.value)).collect();
        p.sort_by(|a, b| a.0.total_cmp(&b.0));
        let (a, b) = (p[0].0, p[p.len() - 1].0);
        return Some((Graph::Points(p), a, b));
    }
    if listed(x, &q.on).is_some() {
        return None;
    }
    let e = super::super::lebesgue::almost(x, &q.f, 1).and_then(|e| x.scalar(&e)).ok()?;
    let ends = spans(&q.on, x.params).ok()?;
    let mut cells = Vec::new();
    let (mut left, mut right) = (f64::INFINITY, f64::NEG_INFINITY);
    for [lo, hi] in &ends {
        let (a, b) = (lo.as_ref().map_or(view_lo, |e| e.value.max(view_lo)), hi.as_ref().map_or(view_hi, |e| e.value.min(view_hi)));
        if b <= a {
            continue;
        }
        (left, right) = (left.min(a), right.max(b));
        let n = ((SAMPLES as f64 * (b - a) / (view_hi - view_lo)).ceil() as usize).clamp(24, 4 * SAMPLES);
        let step = (b - a) / n as f64;
        let mids: Vec<f64> = (0..n).map(|k| a + step * (k as f64 + 0.5)).collect();
        let ys = exprs::values(&e, "x", &mids, x.params)?;
        cells.extend(ys.into_iter().enumerate().map(|(k, y)| (a + step * k as f64, a + step * (k + 1) as f64, y)));
    }
    (left < right).then_some((Graph::Line(cells), left, right))
}

/// 関数の曲線（有限集合なら棒の頭の ●）
fn curve(out: &mut Scene, row: &Row, g: &Graph) {
    let at = |x: f64, y: f64| row.place(&[x, y.clamp(row.view[2] - 1.0, row.view[3] + 1.0), 0.0]);
    match g {
        Graph::Points(p) => {
            let tops: Vec<P3> = p.iter().map(|p| at(p.0, p.1)).collect();
            out.point(Layer::new(Role::Closed, &tops).named("f の値"));
        }
        Graph::Line(cells) => {
            let mut line: Vec<P3> = Vec::new();
            let mut last: Option<(f64, f64)> = None;
            for (a, b, v) in cells.iter().filter(|c| c.2.is_finite()) {
                if last.is_some_and(|l| (l.0 - a).abs() > 1e-9 * (1.0 + a.abs()) || (l.1 - v).abs() > 0.25 * (row.view[3] - row.view[2])) {
                    line.push(BREAK);
                }
                line.push(at(0.5 * (a + b), *v));
                last = Some((*b, *v));
            }
            out.line(Layer::new(Role::Main, &line).named("f"));
        }
    }
}

/// $(S)\int$ の、帯の形に入る正方形
fn square(out: &mut Scene, row: &Row, first: f64, value: &Mass, under: &dyn Fn(f64) -> P3) {
    let s = value.value;
    let at = |x: f64, y: f64| row.place(&[x, y, 0.0]);
    if s.is_finite() && s > 0.0 {
        let edge = [at(first, 0.0), at(first + s, 0.0), at(first + s, s), at(first, s), at(first, 0.0)];
        out.line(Layer::new(Role::Result, &edge).named("入る正方形"));
        out.point(Layer::new(Role::Result, &[at(first + s, s)]));
    }
    out.labels.push(Label { at: under(first), text: format!("正方形の 1 辺 {}", short(s)), role: Role::Result });
}

/// 切る高さの線・つかめる ●・そこでの大きさ
#[allow(clippy::too_many_arguments)]
fn cut(out: &mut Scene, row: &Row, q: &Asked, bars: &Bars, g: &Graph, (low, high): (f64, f64), (left, first): (f64, f64), half: f64) {
    let share = row.settings.number("capcut", 0.5).clamp(0.0, 1.0);
    let t = low + share * (high - low);
    let long = bars.length(t, row);
    let at = |x: f64, y: f64| row.place(&[x, y, 0.0]);
    let grip = left - 0.03 * (row.view[1] - row.view[0]);
    let end = first + if long.is_finite() { long } else { 0.0 };
    out.line(Layer::new(Role::Aux, &[at(grip, t), at(end, t)]).named("切る高さ t"));
    let set: Vec<P3> = g.spans(t, half).iter().flat_map(|(a, b)| [at(*a, t), at(*b, t), BREAK]).collect();
    if !set.is_empty() {
        out.line(Layer::new(Role::Result, &set).named(if t >= 0.0 { "{f ≥ t}" } else { "{f < t}" }));
    }
    if long > 0.0 && long.is_finite() {
        out.line(Layer::new(Role::Result, &[at(first, t), at(end, t)]));
    }
    out.handles.push(InputPoint { at: at(grip, t), write: [Write::None, Write::Share("capcut".into(), low, high), Write::None], within: Some([low, high]) });
    out.note(format!("高さ t = {} で切ると、{} = {}（左の端の ● をつかんで動かせます）", short(round(t)), size_text(&q.by.name, t), short(round(long))));
}
