//! 積の積分の行の文と図。
//!
//! 図は、始めの矢印（書いたベクトル。無ければ座標軸の向きの単位ベクトル）を、小さな変化 $I+A(s)\,ds$ で順に動かしていった道すじ。▶ で時刻 s が進む。
//! 交換しない $A(s)$ のときは、順を忘れた $\exp\int_a^sA$ の道すじを薄く重ねる（着く所が違う）。

use super::solve::{self, Field, C};
use super::{closed, is_name, mentioned};
use crate::equation::format_number;
use crate::exact::convert::Converter;
use crate::expand::linalg::Mat;
use crate::expand::Expander;
use crate::parser::{BinOp, Expr};
use crate::scene::{Arrow, Frames, Layer, Part, Role, Scene, Target, Track, P3};
use crate::views::{Row, Shaped};

/// ▶ のコマの数
const FRAMES: usize = 60;
/// 道すじの、1 コマの間の点の数
const FINE: usize = 3;

/// 小数点の形で書く大きさの上限（これより大きい数は、桁を省いた形で）
const PLAIN: f64 = 1e6;

fn short(v: f64) -> String {
    if v.abs() >= PLAIN {
        let k = v.abs().log10().floor();
        return format!("{}×10^{k}", format_number((v / 10f64.powf(k) * 1e4).round() / 1e4));
    }
    format_number((v * 1e5).round() / 1e5 + 0.0)
}

fn entry(z: C) -> String {
    match z.im {
        y if y.abs() < 5e-6 => short(z.re),
        y if z.re.abs() < 5e-6 => format!("{}i", short(y)),
        y => format!("{} {} {}i", short(z.re), if y < 0.0 { "−" } else { "+" }, short(y.abs())),
    }
}

/// 桁の数と符号の幅をそろえた数（スライダーで値が変わっても、文の長さが変わらない）
fn padded(z: C) -> String {
    if z.norm() >= PLAIN {
        return entry(z);
    }
    let real = |v: f64| { let v = (v * 1e4).round() / 1e4 + 0.0; format!("{}{:.4}", if v < 0.0 { '−' } else { '\u{2007}' }, v.abs()) };
    if z.im.abs() < 5e-5 { real(z.re) } else { format!("{} {} {:.4}i", real(z.re), if z.im < 0.0 { '−' } else { '+' }, z.im.abs()) }
}

fn even(n: usize, a: &[C]) -> String {
    let rows: Vec<String> = a.chunks(n).map(|r| r.iter().map(|z| padded(*z)).collect::<Vec<_>>().join(", ")).collect();
    format!("[{}]", rows.join("; "))
}

fn shown(n: usize, a: &[C]) -> String {
    let rows: Vec<String> = a.chunks(n).map(|r| r.iter().map(|z| entry(*z)).collect::<Vec<_>>().join(", ")).collect();
    format!("[{}]", rows.join("; "))
}

/// $e^M$（縮めてからべき級数、2 乗をくり返す）
fn exponential(n: usize, m: &[C]) -> Vec<C> {
    let size: f64 = (0..n).map(|i| (0..n).map(|j| m[i * n + j].norm()).sum::<f64>()).fold(0.0, f64::max);
    let halves = if size > 0.25 { (size / 0.25).log2().ceil() as i32 } else { 0 };
    let small: Vec<C> = m.iter().map(|z| z / 2f64.powi(halves)).collect();
    let (mut sum, mut term) = (solve::identity(n), solve::identity(n));
    for k in 1..=14 {
        term = solve::times(n, &term, &small).iter().map(|z| z / k as f64).collect();
        sum.iter_mut().zip(&term).for_each(|(s, t)| *s += t);
    }
    (0..halves).fold(sum, |s, _| solve::times(n, &s, &s))
}

/// 積の積分そのもの。右から掛かるベクトルがあれば、それも
pub(super) fn shape(e: &Expr) -> Option<(&Expr, Option<&Expr>)> {
    match e {
        Expr::Binder { op, .. } if is_name(op) => Some((e, None)),
        Expr::Bin(BinOp::Mul, a, v) => match shape(a)? {
            (p, None) => Some((p, Some(v))),
            _ => None,
        },
        _ => None,
    }
}

pub(crate) fn row(row: &Row) -> Result<Shaped, String> {
    if !mentioned(row.source) {
        return refined_row(row);
    }
    // P ≠ Q は、P = Q と読んでから答えを逆に
    let differ = row.source.matches('≠').count() == 1 && !row.source.contains('=');
    let source = if differ { row.source.replace('≠', "=") } else { row.source.to_string() };
    let Ok(chains) = crate::parser::parse_system_with(&source, &crate::expand::names()) else { return Ok(Shaped::No) };
    let [chain] = chains.as_slice() else { return Ok(Shaped::No) };
    if !chain.rels.is_empty() {
        if !differ && crate::expand::definition_line(&chain.exprs[0]).is_some() {
            return Ok(Shaped::No);
        }
        // y = ∏_0^x (1 + s ds) は、グラフ
        if crate::views::matrix_claims::has_coordinates(chain, row.params) {
            return Ok(Shaped::No);
        }
        let Some(kind) = crate::views::matrix_claims::decide(chain, differ, row.params) else { return Ok(Shaped::No) };
        crate::expand::clear_notes();
        crate::views::note_sliders(row.source, row.params);
        return Ok(Shaped::Scene(Scene::new(kind)));
    }
    let Some((Expr::Binder { op, var, args, body }, start)) = shape(&chain.exprs[0]) else { return Ok(Shaped::No) };
    let defs = crate::expand::current_defs();
    let mut x = Expander::new(&defs, row.params);
    let (_, _, Some((a, b))) = super::ends(&mut x, args)? else { return Ok(Shaped::No) };
    let (m, local) = super::field_of(&mut x, op, var, body)?;
    let n = m.rows;
    let name = crate::expand::screen_name(var).to_string();
    let (from, to) = (short(a), short(b));
    if n == 1 {
        crate::expand::add_note("数だけの積の積分 ∏(1 + f ds) は、e^∫f と同じ値です");
        return Ok(Shaped::No);
    }
    crate::views::note_sliders(row.source, row.params);
    let start = match start {
        None => None,
        Some(v) => {
            let v = crate::expand::matrix_value(v, row.params)?.filter(|v| v.0 == n && v.1 == 1);
            let Some(v) = v.and_then(|v| crate::expand::numbers(&v.2, row.params)) else { return Ok(Shaped::No) };
            Some(v)
        }
    };
    if !row.draw {
        return Ok(Shaped::Scene(Scene::new("積の積分")));
    }
    let field = Field::new(n, m.items, &local, row.params)?;
    let steps = FRAMES * FINE;
    let drawn = n <= 3 && a != b;
    let times: Vec<f64> = if drawn { (0..=steps).map(|k| if k == steps { b } else { a + (b - a) * k as f64 / steps as f64 }).collect() } else { vec![a, b] };
    let (y, sums): (Vec<Vec<C>>, Vec<Vec<C>>) = field.along(&times, row.params)?.into_iter().map(|r| (r.y, r.sum)).unzip();
    let last = y.last().ok_or("内部エラー: 積の積分")?;
    let plain = exponential(n, sums.last().ok_or("内部エラー: 積の積分")?);
    let size = solve::largest(last).max(1.0);
    let gap = last.iter().zip(&plain).fold(0.0f64, |s, (p, q)| s.max((p - q).norm()));

    let whole = apply(n, last, start.as_deref());
    let mut out = Scene::new(match &start {
        // 桁をそろえて短く（幅 390 でも、値や計算の時間の桁で 1 行 ⇄ 2 行に変わらない）
        None => format!("積の積分（{n}×{n} の行列）≈ {}", even(n, last)),
        Some(_) => format!("行き先 ≈ ({})", whole[0].iter().map(|z| padded(*z)).collect::<Vec<_>>().join(", ")),
    });
    out.note(format!("後の時刻を左から掛けます。Y′ = A({name})Y、Y({from}) = I の解の Y({to}) です"));
    let same = crate::exact::with_work_limit(400_000, || {
        let mut c = Converter::new(&defs, row.params);
        let r = closed::read(&mut c, op, var, args, body).ok()?;
        closed::commutes(&r.f, var, r.numbers())
    })
    .0;
    // 交換してもしなくても、同じ形の文にする（スライダーで切り替わっても、下の行が動かない）
    let other = match &start {
        None => format!("exp∫A ≈ {}", even(n, &plain)),
        Some(_) => format!("exp∫A では ({})", apply(n, &plain, start.as_deref())[0].iter().map(|z| padded(*z)).collect::<Vec<_>>().join(", ")),
    };
    out.note(format!("順を忘れた {other}"));
    out.note(match same {
        Some(true) => format!("A({name}) どうしが交換する（A({name})A(r) = A(r)A({name})）ので、積の積分と exp∫A は同じ値です"),
        Some(false) if gap > 1e-9 * size => format!("A({name}) どうしが交換しない（A({name})A(r) ≠ A(r)A({name})）ので、積の積分と exp∫A は違う値です"),
        None if gap > 1e-9 * size => format!("A({name}) どうしが交換するかは式で決められませんが、積の積分と exp∫A は違う値です"),
        Some(false) => format!("A({name}) どうしは交換しませんが、この範囲では exp∫A との差が見えません（10⁻⁹ ほどより小さい）"),
        None => "A どうしが交換するかも、exp∫A と同じ値かも、式では決められません（数値では差が見えません）".into(),
    });
    let trace: C = (0..n).map(|i| sums.last().map_or(C::default(), |s| s[i * n + i])).sum();
    out.note(format!("行列式は e^∫tr A ≈ {}", entry(trace.exp())));
    let real = y.iter().flatten().all(|z| z.im.abs() <= 1e-12 * size);
    if drawn && real {
        picture(&mut out, n, &times, &y, &sums, start.as_deref(), &name);
    } else if n > 3 {
        out.note("図は 2 次・3 次の行列で描きます");
    } else if !real {
        out.note("成分が実数でないので、図は描きません");
    }
    Ok(Shaped::Scene(out))
}

/// 動かした矢印の先（始めのベクトルごと。無ければ単位ベクトルを 1 本ずつ）
fn apply(n: usize, y: &[C], start: Option<&[f64]>) -> Vec<Vec<C>> {
    match start {
        Some(v) => vec![(0..n).map(|i| (0..n).map(|j| y[i * n + j] * v[j]).sum()).collect()],
        None => (0..n).map(|j| (0..n).map(|i| y[i * n + j]).collect()).collect(),
    }
}

fn picture(out: &mut Scene, n: usize, times: &[f64], y: &[Vec<C>], sums: &[Vec<C>], start: Option<&[f64]>, name: &str) {
    let spot = |v: &[C]| -> P3 { [v[0].re, v[1].re, v.get(2).map_or(0.0, |z| z.re)] };
    let ways: Vec<Vec<P3>> = y.iter().map(|y| apply(n, y, start).iter().map(|v| spot(v)).collect()).collect();
    let count = ways[0].len();
    // 交換するときは、動いた道すじの下に重なる（凡例の行の数を変えないように、いつも描く）
    let plain: Vec<Vec<P3>> = sums.iter().map(|s| apply(n, &exponential(n, s), start).iter().map(|v| spot(v)).collect()).collect();
    for j in 0..count {
        let path: Vec<P3> = plain.iter().map(|w| w[j]).collect();
        out.line(Layer::new(Role::Aux, &path).named("順を忘れた exp∫A の道すじ"));
    }
    let ends: Vec<P3> = plain.last().cloned().unwrap_or_default();
    out.point(Layer::new(Role::Aux, &ends).named("順を忘れた exp∫A の着く所"));
    let mut tracks = Vec::new();
    let shots: Vec<usize> = (0..=FRAMES).map(|k| k * FINE).collect();
    for j in 0..count {
        let path: Vec<P3> = ways.iter().map(|w| w[j]).collect();
        let line = out.line(Layer { tone: j as u8, ..Layer::new(Role::Main, &path) }.named(if start.is_some() { "動いた道すじ" } else { ["e₁ の道すじ", "e₂ の道すじ", "e₃ の道すじ"][j] }));
        tracks.push(Track { target: Target::Lines(line), part: Part::Shown, data: shots.iter().flat_map(|k| [0.0, (*k + 1) as f64]).collect() });
    }
    // 始めの向き
    for p in &ways[0] {
        out.arrows.push(Arrow { role: Role::Faint, tone: 0, from: [0.0; 3], to: *p, tag: String::new() });
    }
    for (j, p) in ways.last().into_iter().flatten().enumerate() {
        out.arrows.push(Arrow { role: Role::Main, tone: j as u8, from: [0.0; 3], to: *p, tag: String::new() });
    }
    let arrows = |k: usize| -> Vec<f64> { ways[0].iter().chain(&ways[k]).flat_map(|p| [0.0, 0.0, 0.0, p[0], p[1], p[2]]).collect() };
    tracks.push(Track { target: Target::Arrows, part: Part::All, data: shots.iter().flat_map(|k| arrows(*k)).collect() });
    let text = |k: &usize| {
        let at = ways[*k].iter().map(|p| format!("({})", p[..n].iter().map(|v| short((v * 1e3).round() / 1e3)).collect::<Vec<_>>().join(", "))).collect::<Vec<_>>().join("・");
        format!("{name} = {}: {at}", short((times[*k] * 1e3).round() / 1e3))
    };
    out.frames = Some(Frames { name: name.into(), times: shots.iter().map(|k| times[*k]).collect(), at: FRAMES, tracks, texts: shots.iter().map(text).collect() });
}

/// 有限個の行列の積の極限 $\lim_{n\to\infty}\prod_{k=1}^n(I+A(s_k)\Delta s)$ だけの行
fn refined_row(row: &Row) -> Result<Shaped, String> {
    if !row.source.starts_with("@lim(") || !row.source.contains("@prod(") || row.source.contains('=') {
        return Ok(Shaped::No);
    }
    let Ok(Expr::Binder { op, var, args, body }) = crate::parser::parse_with(row.source, &crate::expand::names()) else { return Ok(Shaped::No) };
    if op != "lim" {
        return Ok(Shaped::No);
    }
    let defs = crate::expand::current_defs();
    let mut x = Expander::new(&defs, row.params);
    let Some(found) = super::refined(&mut x, &var, &args, &body) else { return Ok(Shaped::No) };
    let Some(m) = Mat::of(&found?) else { return Ok(Shaped::No) };
    let values = m.items.iter().map(|e| x.constant_value(e)).collect::<Option<Vec<C>>>().ok_or("極限の値を計算できません")?;
    crate::views::note_sliders(row.source, row.params);
    Ok(Shaped::Scene(Scene::new(format!("有限個の行列の積の極限（{0}×{0} の行列）≈ {1}", m.rows, shown(m.rows, &values)))))
}
