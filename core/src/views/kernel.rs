//! 積分核 $K(x,y)$ と積分方程式 $u(x)=g(x)+\lambda\int_a^bK(x,y)u(y)\,dy$ の図。
//!
//! 解くのは `textbook/fredholm.rs`（解けた行は $u(x)=\dots$ の定義の行、解の行にできない式は印 `@inteq(番号)` で届く）。ここは見せ方だけ。
//!
//! | ⚙ の鍵 | 中身 |
//! |---|---|
//! | `ikShow` | 本体の図: 無し = 解 $u$・`row` = 選んだ $x_0$ の積 $K(x_0,y)u(y)$ の符号つき面積・`svd` = 核の特異値の展開・`steps` = くり返しの展開 |
//! | `ikX` | 選んだ $x_0$（既定は区間の真ん中） |
//! | `ikBars`・`ikN`・`ikRule` | 面積を、点 `ikN` 個の棒にするか・点の取り方（無し = 等間隔の真ん中・`gauss` = ガウスの点）。棒の幅が重み $w_j$ |
//! | `ikPart`・`ikR` | 展開の見る所（無し = 元・`term` = 選んだ 1 項・`sum` = 足した所まで・`rest` = 元との差）と、項の番号 |
//! | `ikC` | 解が 1 つに決まらないときの、足す関数の倍率 $C$ |
//!
//! 展開の 4 つの見方は、同じ軸・同じ色の範囲で入れ替わる。格子の点で見た差の最大は、格子の点だけの値と書く（連続な範囲の上限ではない）

use std::cell::RefCell;
use std::rc::Rc;

use fieldnum::fredholm::{self, Basis, Singular};

use super::{Row, Shaped};
use crate::raster::{Raster, RasterKind};
use crate::scene::{Act, Action, Cells, CellStyle, Follow, InputPoint, Label, Layer, MiniSeries, Palette, Role, Scene, Series, Write, BREAK, P3};
use crate::textbook::fredholm::{self as solver, numeric, Answer, Found, MARK};

/// 機能の名前
const FEATURE: &str = "kernel";

/// 曲線の点の数
const POINTS: usize = 401;
/// 面の格子の 1 辺の点の数
const GRID: usize = 81;

/// 見る所
#[derive(Clone, Copy, PartialEq)]
enum Part {
    Whole,
    Term,
    Sum,
    Rest,
}

fn part(row: &Row) -> Part {
    match row.settings.text("ikPart") {
        Some("term") => Part::Term,
        Some("sum") => Part::Sum,
        Some("rest") => Part::Rest,
        _ => Part::Whole,
    }
}

/// 印 `@inteq(番号)` の行
pub fn row(row: &Row) -> Result<Shaped, String> {
    if !row.source.starts_with(MARK) {
        return Ok(Shaped::No);
    }
    let f = solver::found(row.source).ok_or("この積分方程式は、式の一覧の行としてだけ使えます")?;
    f.sliders.iter().for_each(|s| crate::expand::note_params(std::slice::from_ref(s)));
    let mut s = Scene::new(head(&f));
    if !row.draw {
        return Ok(Shaped::Scene(s));
    }
    if let Err(e) = match (&f.answer, row.settings.text("ikShow")) {
        (Answer::Eigen, _) => eigen(row, &f, &mut s),
        (_, Some("svd")) => expansion(row, &f, &mut s),
        (_, Some("steps")) => steps(row, &f, &mut s),
        (a, _) => open_ended(row, &f, a, &mut s),
    } {
        s = Scene::new(head(&f));
        s.note(e);
    }
    Ok(Shaped::Scene(s))
}

/// 種類の文
fn head(f: &Found) -> String {
    let u = &f.eq.unknown;
    match &f.answer {
        Answer::Nothing { .. } => "積分方程式: 解なし".into(),
        Answer::Many { null, .. } => format!("積分方程式: {u} は 1 つに決まらない（足せる関数が {} 次元）", null.len()),
        Answer::Unsure { .. } => "積分方程式: 解があるかを数値では決められない".into(),
        Answer::Eigen => "積分核の固有値と固有関数".into(),
        _ => format!("積分方程式の解 {u}"),
    }
}

/// 解けた積分方程式の行の図（式の下のボタン「積分核の図」と ⚙ は、画面の `kernelRow.ts`・`KernelSettings.svelte`）
pub(super) fn decorate(row: &Row, feature: &'static str, shaped: Shaped) -> Result<(&'static str, Shaped), String> {
    if !matches!(shaped, Shaped::No) || !row.draw || super::DEPTH.with(|d| d.get()) > 0 {
        return Ok((feature, shaped));
    }
    let Some(f) = solver::found(row.source) else { return Ok((feature, shaped)) };
    let mut s = Scene::new(head(&f));
    let made = match row.settings.text("ikShow") {
        Some("row") => product(row, &f, &mut s).map(|()| true),
        Some("svd") => expansion(row, &f, &mut s).map(|()| true),
        Some("steps") => steps(row, &f, &mut s).map(|()| true),
        _ => Ok(false),
    };
    if made != Ok(true) {
        // 核の図が描けない（端が ∞ など）ときは、わけを書いて解の図のまま。誤りの行にすると、⚙ とボタンも消えて戻せない
        s = Scene::new(head(&f));
        if let Err(e) = made {
            s.note(e);
        }
        if let Answer::Exact { latex, .. } = &f.answer {
            s.note(format!("解: ${}\\left({}\\right)={latex}$", super::recursion::latex(&f.eq.unknown), super::recursion::latex(&f.eq.var)));
        }
        tried(&f, &mut s);
        return Ok((FEATURE, Shaped::Over(s)));
    }
    // 図は替わっても、行は u の定義のまま
    crate::expand::mark_def_line(&f.eq.unknown, Some(s.kind.clone()));
    Ok((FEATURE, Shaped::Scene(s)))
}

/// 点を増やしたときの残差の小さなグラフ（近似の解だけ）
fn tried(f: &Found, s: &mut Scene) {
    let Answer::Near(n) = &f.answer else { return };
    if n.tried.len() < 2 {
        return;
    }
    s.graphs.push(MiniSeries {
        title: "横: 解くのに使った点の数、縦: 使っていない点での残差の最大".into(),
        xs: n.tried.iter().map(|t| t.0 as f64).collect(),
        series: vec![Series { name: "残差".into(), ys: n.tried.iter().map(|t| if t.1.is_finite() && t.1 > 0.0 { t.1 } else { f64::NAN }).collect() }],
        log: [true, true],
        follow: Follow::None,
    });
}

// ---------------------------------------------------------------------------
// 道具
// ---------------------------------------------------------------------------

/// エンジンの文を、$x$ の関数に
fn curve(text: &str, row: &Row) -> Result<impl Fn(&[f64]) -> Vec<f64>, String> {
    let e = crate::parser::parse(text).map_err(|e| e.to_string())?;
    let (_, p) = solver::program(&e, &[solver::X], row.params)?;
    Ok(move |xs: &[f64]| {
        let mut out = vec![0.0; xs.len()];
        p.eval_batch_real(&[xs], &mut out);
        out
    })
}

/// 解の関数（1 つに決まっているとき）
fn solution(f: &Found, row: &Row) -> Result<impl Fn(&[f64]) -> Vec<f64>, String> {
    match &f.answer {
        Answer::Exact { text, .. } => curve(text, row),
        Answer::Near(n) => curve(&n.text, row),
        _ => Err("この積分方程式には、1 つに決まる解がありません".into()),
    }
}

fn ends(f: &Found) -> Result<(f64, f64), String> {
    if f.ends.0.is_finite() && f.ends.1.is_finite() { Ok(f.ends) } else { Err("端が ∞ の積分の核の図は、まだ描けません".into()) }
}

fn along(a: f64, b: f64, n: usize) -> Vec<f64> {
    (0..n).map(|k| a + (b - a) * k as f64 / (n - 1) as f64).collect()
}

/// 平面の点（横, 高さ）。3D では x = 横・z = 高さの面（y = 0）
fn flat_at(row: &Row, x: f64, h: f64) -> P3 {
    if row.flat { [x, h, 0.0] } else { row.place(&[x, 0.0, h]) }
}

/// 曲線の層
fn graph(row: &Row, xs: &[f64], ys: &[f64], role: Role, name: &str) -> Layer {
    let pts: Vec<P3> = xs.iter().zip(ys).map(|(x, y)| if y.is_finite() { flat_at(row, *x, *y) } else { BREAK }).collect();
    Layer::new(role, &pts).named(name)
}

fn kernel_at(f: &Found, xs: &[f64], ys: &[f64]) -> Vec<f64> {
    let mut out = vec![0.0; xs.len()];
    f.kernel.eval_batch_real(&[xs, ys], &mut out);
    out
}

/// 図が表示範囲に対して小さすぎるか、はみ出すときの「図に合わせて拡大」（`low`〜`high` は高さ）。2D の核の図は、縦も区間
fn zoom(row: &Row, f: &Found, s: &mut Scene, low: f64, high: f64, square: bool) {
    let (a, b) = f.ends;
    if !(a.is_finite() && b.is_finite()) {
        return;
    }
    let (v, mid) = (&row.view, (a + b) / 2.0);
    let (low, high) = if square && row.flat { (a, b) } else { (low.min(0.0), high.max(0.0)) };
    let up = if row.flat { 2 } else { 4 };
    let half = 0.6 * (b - a).max(high - low);
    let wide = (high - low) * 0.02;
    let inside = v[0] <= a && v[1] >= b && v[up] <= low + wide && v[up + 1] >= high - wide && (row.flat || v[2] <= a && v[3] >= b);
    if half > 0.0 && half.is_finite() && (!inside || v[1] - v[0] > 5.0 * half) {
        let h = (low + high) / 2.0;
        s.actions.push(Action { label: "図に合わせて拡大".into(), what: Act::Zoom(if row.flat { [mid, h, 0.0, half] } else { [mid, mid, h, half] }) });
    }
}

fn reach(v: &[f64]) -> (f64, f64) {
    v.iter().filter(|v| v.is_finite()).fold((0.0f64, 0.0f64), |(l, h), v| (l.min(*v), h.max(*v)))
}

fn label(s: &mut Scene, at: P3, text: String) {
    s.labels.push(Label { at, text, role: Role::Aux });
}

// ---------------------------------------------------------------------------
// 選んだ x₀ の 1 行: y ↦ K(x₀, y)u(y)
// ---------------------------------------------------------------------------

/// 1 本の棒: 真ん中でなく、点 `y` と、左右の端・重み
struct Bar {
    y: f64,
    left: f64,
    right: f64,
    w: f64,
}

fn bars(a: f64, b: f64, n: usize, gauss: bool) -> Vec<Bar> {
    if !gauss {
        let w = (b - a) / n as f64;
        return (0..n).map(|k| Bar { y: a + w * (k as f64 + 0.5), left: a + w * k as f64, right: a + w * (k + 1) as f64, w }).collect();
    }
    let mut left = a;
    fredholm::gauss(n)
        .into_iter()
        .map(|(t, w)| {
            let w = w * (b - a) / 2.0;
            let bar = Bar { y: (a + b) / 2.0 + (b - a) / 2.0 * t, left, right: left + w, w };
            left += w;
            bar
        })
        .collect()
}

fn product(row: &Row, f: &Rc<Found>, s: &mut Scene) -> Result<(), String> {
    let (a, b) = ends(f)?;
    let u = solution(f, row)?;
    let (name, x, y) = (&f.eq.unknown, &f.eq.var, &f.eq.dummy);
    let x0 = row.settings.number("ikX", (a + b) / 2.0).clamp(a, b);
    s.kind = format!("{y} ↦ K({x}₀, {y}){name}({y}) の符号つき面積（{x}₀ = {}{}）", numeric::number(x0), if row.flat { format!("、横は {y}") } else { String::new() });
    // 3D では、核の曲面の上の x = x₀ の面に立てる
    let at = |y: f64, h: f64| -> P3 { if row.flat { [y, h, 0.0] } else { row.place(&[x0, y, h]) } };
    let mut ys = along(a, b, POINTS);
    // 折れ目と、その両側（跳びは縦の線でつながない）
    let gap = 1e-9 * (b - a);
    for c in numeric::cuts(f, x0).into_iter().chain(numeric::breaks(f)) {
        ys.extend([c - gap, c + gap].into_iter().filter(|y| *y > a && *y < b));
    }
    ys.sort_by(f64::total_cmp);
    ys.dedup();
    let k = kernel_at(f, &vec![x0; ys.len()], &ys);
    let v: Vec<f64> = k.iter().zip(u(&ys)).map(|(k, u)| k * u).collect();
    let quad = |s: &mut Vec<P3>, colors: &mut Vec<f32>, (p, hp): (f64, f64), (q, hq): (f64, f64)| {
        // 符号の変わる所で分ける
        let pieces = if hp * hq < 0.0 { let m = p + (q - p) * hp / (hp - hq); vec![((p, hp), (m, 0.0)), ((m, 0.0), (q, hq))] } else { vec![((p, hp), (q, hq))] };
        for ((p, hp), (q, hq)) in pieces {
            s.extend([at(p, 0.0), at(q, 0.0), at(q, hq), at(p, 0.0), at(q, hq), at(p, hp)]);
            colors.extend([if hp + hq < 0.0 { -1.0 } else { 1.0 }; 6]);
        }
    };
    let (mut tiles, mut colors) = (Vec::new(), Vec::new());
    // 積分の値（折れ目で切ってガウスの点で）
    let fine = |x: f64| -> f64 {
        let mut cut = numeric::cuts(f, x);
        cut.extend(numeric::breaks(f));
        cut.sort_by(f64::total_cmp);
        let rule = fredholm::gauss(40);
        cut.windows(2)
            .map(|c| {
                let ys: Vec<f64> = rule.iter().map(|(t, _)| (c[0] + c[1]) / 2.0 + (c[1] - c[0]) / 2.0 * t).collect();
                let k = kernel_at(f, &vec![x; ys.len()], &ys);
                k.iter().zip(u(&ys)).zip(&rule).map(|((k, u), (_, w))| k * u * w).sum::<f64>() * (c[1] - c[0]) / 2.0
            })
            .sum()
    };
    let whole = fine(x0);
    let as_bars = row.settings.on("ikBars", false);
    let gauss = row.settings.text("ikRule") == Some("gauss");
    let mut sum = f64::NAN;
    if as_bars {
        let n = row.settings.number("ikN", 8.0).round().clamp(1.0, 4096.0) as usize;
        let list = bars(a, b, n, gauss);
        let nodes: Vec<f64> = list.iter().map(|b| b.y).collect();
        let k = kernel_at(f, &vec![x0; n], &nodes);
        let uy = u(&nodes);
        let mut frame = Vec::new();
        let mut tags = Vec::new();
        for (j, bar) in list.iter().enumerate() {
            let h = k[j] * uy[j];
            quad(&mut tiles, &mut colors, (bar.left, h), (bar.right, h));
            frame.extend([at(bar.left, 0.0), at(bar.left, h), at(bar.right, h), at(bar.right, 0.0), BREAK]);
            tags.push(format!("j = {}: K×{name}×w = {}×{}×{} = {}", j + 1, numeric::number(k[j]), numeric::number(uy[j]), numeric::number(bar.w), numeric::number(h * bar.w)));
        }
        sum = list.iter().enumerate().map(|(j, b)| k[j] * uy[j] * b.w).sum();
        s.fill(Layer { pieces: (0..n as u32).map(|j| 6 * j).collect(), tags, range: Some((-1.0, 1.0)), ..Layer::new(Role::Main, &tiles).colored(colors, Palette::Diverging) }.named(&format!("K({x}₀,{y}ⱼ){name}({y}ⱼ) を高さ、重み wⱼ を幅にした棒")));
        s.line(Layer::new(Role::Aux, &frame));
        s.point(Layer::new(Role::Main, &nodes.iter().enumerate().map(|(j, y)| at(*y, k[j] * uy[j])).collect::<Vec<_>>()));
    } else {
        for j in 0..ys.len() - 1 {
            if v[j].is_finite() && v[j + 1].is_finite() {
                quad(&mut tiles, &mut colors, (ys[j], v[j]), (ys[j + 1], v[j + 1]));
            }
        }
        s.fill(Layer { range: Some((-1.0, 1.0)), ..Layer::new(Role::Main, &tiles).colored(colors, Palette::Diverging) }.named("正の面積と負の面積"));
    }
    let line = |v: &[f64]| ys.iter().zip(v).map(|(y, h)| if h.is_finite() { at(*y, *h) } else { BREAK }).collect::<Vec<P3>>();
    s.line(Layer::new(Role::Result, &line(&v)).named(&format!("K({x}₀,{y}){name}({y})")));
    s.line(Layer::new(Role::Aux, &[at(a, 0.0), at(b, 0.0)]));
    if row.flat {
        s.line(Layer::new(Role::Faint, &line(&k)).tone(1).named(&format!("K({x}₀,{y})")));
        s.line(Layer::new(Role::Faint, &line(&u(&ys))).tone(2).named(&format!("{name}({y})")));
    } else {
        s.line(Layer::new(Role::Main, &line(&k)).named(&format!("K({x}₀,{y})")));
        surface(row, f, s, &|xs, ys| kernel_at(f, xs, ys), None);
    }
    let all: Vec<f64> = v.iter().chain(&k).copied().chain(if row.flat { u(&ys) } else { Vec::new() }).collect();
    let (low, high) = reach(&all);
    zoom(row, f, s, low, high, false);
    // 横の軸（2D）・底の辺（3D）の上の、x₀ を動かす点
    let grip = if row.flat { [x0, 0.0, 0.0] } else { row.place(&[x0, a, 0.0]) };
    s.point(Layer::new(Role::Result, &[grip]));
    label(s, grip, format!("{x}₀ = {}", numeric::number(x0)));
    let along_x = |w: Write| [w, Write::None, Write::None];
    if row.flat || row.place(&[1.0, 0.0, 0.0])[0] != row.place(&[0.0, 0.0, 0.0])[0] {
        s.handles.push(InputPoint { at: grip, write: along_x(Write::Setting("ikX".into())), within: Some([a, b]) });
    }
    let g0 = {
        let mut out = [0.0];
        f.free.eval_batch_real(&[&[x0]], &mut out);
        out[0]
    };
    s.note(format!("{name}({x}₀) = g({x}₀) + λ×面積: {} = {} + {}×{}", numeric::number(g0 + f.lambda * whole), numeric::number(g0), numeric::number(f.lambda), numeric::number(whole)));
    s.note(if as_bars {
        format!("行列の 1 行と同じ形: uᵢ = gᵢ + λΣⱼKᵢⱼuⱼwⱼ。棒の面積の和 {}（面積は {}）。{}", numeric::number(sum), numeric::number(whole), if gauss { "点が等間隔でないので、重み wⱼ（棒の幅）は点ごとに違います" } else { "点が等間隔なので、重み wⱼ（棒の幅）はどれも同じです" })
    } else {
        format!("行列の 1 行 uᵢ = gᵢ + λΣⱼKᵢⱼuⱼwⱼ の、点 j を {y}、和を積分にした形です（⚙ で棒に替えられます）")
    });
    Ok(())
}

// ---------------------------------------------------------------------------
// 2 変数の図（3D は面、2D は色）
// ---------------------------------------------------------------------------

/// 面 `z(x, y)`。色の範囲 `range` を決めておけば、どの見方でも同じ色
fn surface(row: &Row, f: &Found, s: &mut Scene, z: &dyn Fn(&[f64], &[f64]) -> Vec<f64>, range: Option<(f64, f64)>) {
    let (a, b) = f.ends;
    let n = if row.coarse { GRID / 2 + 1 } else { GRID };
    if row.flat {
        let rect = [a, b, a, b];
        let mid = |k: usize| a + (b - a) * (k as f64 + 0.5) / n as f64;
        let (xs, ys): (Vec<f64>, Vec<f64>) = (0..n * n).map(|k| (mid(k % n), mid(k / n))).unzip();
        let data = z(&xs, &ys).into_iter().map(|v| v as f32).collect();
        s.cells = Some(Cells { raster: Raster { data, ..Raster::new(RasterKind::Value, rect, n, n, 1) }, numbers: false, texts: Vec::new(), index: None });
        s.cell_style = CellStyle { range, over: true, ..Default::default() };
        return;
    }
    let line = along(a, b, n);
    let (xs, ys): (Vec<f64>, Vec<f64>) = (0..n * n).map(|k| (line[k % n], line[k / n])).unzip();
    let v = z(&xs, &ys);
    let points: Vec<P3> = (0..n * n).map(|k| row.place(&[xs[k], ys[k], v[k]])).collect();
    let values = v.iter().map(|v| *v as f32).collect();
    s.fill(Layer { grid: Some([n, n]), range, ..Layer::new(if range.is_some() { Role::Main } else { Role::Aux }, &points).colored(values, Palette::Value) });
}

// ---------------------------------------------------------------------------
// 核の特異値の展開
// ---------------------------------------------------------------------------

thread_local! {
    /// 核ごとの展開（項の番号を動かす間、計算し直さない）
    static PARTS: RefCell<Vec<(usize, Rc<Expanded>)>> = const { RefCell::new(Vec::new()) };
}

/// 特異値の展開
struct Expanded {
    /// 番地で見分けるので、もとの中身を持っておく（消えて、別のものが同じ番地に来ないように）
    _of: Rc<Found>,
    basis: Basis,
    d: Singular,
    /// 使える項の数（丸めの大きさより大きい特異値）
    count: usize,
}

fn expanded(f: &Rc<Found>) -> Result<Rc<Expanded>, String> {
    let id = Rc::as_ptr(f) as usize;
    if let Some(e) = PARTS.with(|p| p.borrow().iter().find(|x| x.0 == id).map(|x| x.1.clone())) {
        return Ok(e);
    }
    let basis = numeric::plain(f);
    let b = numeric::with_kernel(f, |k, _| fredholm::matrix(k, &basis));
    let d = fredholm::singular(&basis, &b).ok_or("核の値が計算できない所があるので、展開できません")?;
    let top = d.s.first().copied().unwrap_or(0.0);
    let mut count = d.s.iter().filter(|s| **s > 1e-12 * top && **s > 0.0).count();
    if f.parts.is_none() {
        // 後ろの項は、多項式では表しきれない細かさなので使わない
        count = count.min(basis.len() / 2);
    }
    let e = Rc::new(Expanded { _of: f.clone(), basis, d, count });
    PARTS.with(|p| {
        let mut p = p.borrow_mut();
        if p.len() >= 8 {
            p.remove(0);
        }
        p.push((id, e.clone()));
    });
    Ok(e)
}

/// 選んだ項の番号（1 から `most` まで）
fn chosen(row: &Row, most: usize) -> usize {
    (row.settings.number("ikR", 1.0).round().max(1.0) as usize).min(most.max(1))
}

fn expansion(row: &Row, f: &Rc<Found>, s: &mut Scene) -> Result<(), String> {
    ends(f)?;
    let e = expanded(f)?;
    let r = chosen(row, e.count);
    let which = part(row);
    let terms = |xs: &[f64], ys: &[f64], from: usize, to: usize| -> Vec<f64> {
        // 格子の点は同じ値がくり返すので、値ごとに 1 回だけ計算する
        let table = |c: &[Vec<f64>], at: &[f64]| -> std::collections::BTreeMap<u64, Vec<f64>> {
            let mut out = std::collections::BTreeMap::new();
            for v in at {
                out.entry(v.to_bits()).or_insert_with(|| (from..to).map(|k| e.basis.value(&c[k], *v)).collect());
            }
            out
        };
        let (u, v) = (table(&e.d.u, xs), table(&e.d.v, ys));
        xs.iter().zip(ys).map(|(x, y)| u[&x.to_bits()].iter().zip(&v[&y.to_bits()]).zip(&e.d.s[from..to]).map(|((u, v), s)| s * u * v).sum()).collect()
    };
    let r_of = r.min(e.count);
    let z = |xs: &[f64], ys: &[f64]| -> Vec<f64> {
        match which {
            Part::Whole => kernel_at(f, xs, ys),
            Part::Term => terms(xs, ys, r_of.saturating_sub(1), r_of),
            Part::Sum => terms(xs, ys, 0, r_of),
            Part::Rest => kernel_at(f, xs, ys).iter().zip(terms(xs, ys, 0, r_of)).map(|(k, t)| k - t).collect(),
        }
    };
    // 色の範囲は、どの見方でも元の核の値の範囲（0 を含める）
    let (a, b) = f.ends;
    let line = along(a, b, 41);
    let (xs, ys): (Vec<f64>, Vec<f64>) = (0..41 * 41).map(|k| (line[k % 41], line[k / 41])).unzip();
    let k = kernel_at(f, &xs, &ys);
    let range = reach(&k);
    surface(row, f, s, &z, Some(range));
    zoom(row, f, s, range.0, range.1, true);
    s.kind = match which {
        Part::Whole => format!("核 K({}, {})", f.eq.var, f.eq.dummy),
        Part::Term => format!("核の展開の {r} 番目の項 σᵣuᵣ({})vᵣ({})", f.eq.var, f.eq.dummy),
        Part::Sum => format!("核の展開を {r} 項まで足した和"),
        Part::Rest => format!("核と、{r} 項までの和との差"),
    };
    let gap = k.iter().zip(terms(&xs, &ys, 0, r_of)).map(|(k, t)| (k - t).abs()).filter(|v| v.is_finite()).fold(0.0, f64::max);
    let left: f64 = e.d.s[r_of..].iter().map(|s| s * s).sum::<f64>().sqrt();
    s.note(format!("K = Σσᵣuᵣvᵣ（特異値の展開。数値で近似）: σ{} = {}、σ{}² の並びの残り √Σσ² = {}", sub(r), numeric::number(e.d.s.get(r - 1).copied().unwrap_or(0.0)), sub(r), numeric::number(left)));
    s.note(format!("41×41 の格子の点で見た、K と {r} 項までの和の差の最大 {}（格子の点だけの値。間の点の上限ではありません）", numeric::number(gap)));
    s.note(match f.parts {
        Some(_) => format!("この核は a(x)b(y) の有限個の和なので、項は {} 個で終わり、全部足すと K と等しくなります（無限に足す収束の話ではありません）", e.count),
        None => "項は無限に続きます。ここで足すのは有限個で、K の近似です。項を増やすと差の 2 乗の積分は 0 に近づきますが、どの点でも近づくかは別のことです".into(),
    });
    let shown = e.count.min(16);
    if shown >= 2 {
        s.graphs.push(MiniSeries {
            title: "横: 番号 r、縦: 特異値 σᵣ".into(),
            xs: (1..=shown).map(|k| k as f64).collect(),
            series: vec![Series { name: "σ".into(), ys: e.d.s[..shown].to_vec() }],
            log: [false, true],
            follow: Follow::At(r as f64),
        });
    }
    Ok(())
}

fn sub(k: usize) -> String {
    k.to_string().chars().map(|c| ['₀', '₁', '₂', '₃', '₄', '₅', '₆', '₇', '₈', '₉'][c as usize - '0' as usize]).collect()
}

// ---------------------------------------------------------------------------
// くり返しの展開 u = g + λKg + λ²K²g + …
// ---------------------------------------------------------------------------

fn steps(row: &Row, f: &Rc<Found>, s: &mut Scene) -> Result<(), String> {
    let (a, b) = ends(f)?;
    let basis = numeric::plain(f);
    let m = numeric::with_kernel(f, |k, _| fredholm::matrix(k, &basis));
    let g = basis.project(&|xs: &[f64], out: &mut [f64]| f.free.eval_batch_real(&[xs], out));
    // u_n は n 回くり返したもの。1 項目は g
    let r = row.settings.number("ikR", 1.0).round().clamp(1.0, 200.0) as usize;
    let all = fredholm::iterates(basis.len(), &m, &g, f.lambda, r - 1);
    let r = all.len();
    let xs = along(a, b, POINTS);
    let at = |c: &[f64]| -> Vec<f64> { xs.iter().map(|x| basis.value(c, *x)).collect() };
    let now = at(&all[r - 1]);
    let term: Vec<f64> = if r == 1 { now.clone() } else { now.iter().zip(at(&all[r - 2])).map(|(p, q)| p - q).collect() };
    let u = match solution(f, row) {
        Ok(u) => Some(u(&xs)),
        Err(_) => None,
    };
    let name = &f.eq.unknown;
    let which = part(row);
    let shown: Option<Vec<f64>> = match which {
        Part::Whole => u.clone(),
        Part::Term => Some(term),
        Part::Sum => Some(now.clone()),
        Part::Rest => u.as_ref().map(|u| u.iter().zip(&now).map(|(u, v)| u - v).collect()),
    };
    s.kind = match which {
        Part::Whole => format!("解 {name}"),
        Part::Term => format!("くり返しの展開の {r} 番目の項 λⁿKⁿg（n = {}）", r - 1),
        Part::Sum => format!("くり返しの展開を {r} 項まで足した和 u{}", sub(r - 1)),
        Part::Rest => format!("解 {name} と、{r} 項までの和との差"),
    };
    if let (Some(u), true) = (&u, which != Part::Whole) {
        s.line(graph(row, &xs, u, Role::Faint, &format!("解 {name}")));
    }
    match &shown {
        Some(v) => {
            s.line(graph(row, &xs, v, Role::Main, ""));
        }
        None => s.note("解が無いか 1 つに決まらないので、「解」と「差」はありません。「1 項」と「和」は見られます"),
    }
    let (low, high) = reach(&shown.iter().flatten().chain(u.iter().flatten()).copied().collect::<Vec<_>>());
    zoom(row, f, s, low, high, false);
    let top = numeric::spectrum(f).and_then(|e| e.first().map(|z| z.0.hypot(z.1))).unwrap_or(f64::NAN);
    let rate = f.lambda.abs() * top;
    s.note(format!(
        "g + λKg + λ²K²g + … は、|λ|×（固有値の絶対値の最大）= {}{}",
        numeric::number(rate),
        if rate < 1.0 - 1e-9 { " < 1 なので、解に収束します" } else { " なので、ふつう収束しません（解があることとは別です）" }
    ));
    let gap = u.as_ref().map(|u| u.iter().zip(&now).map(|(u, v)| (u - v).abs()).filter(|v| v.is_finite()).fold(0.0, f64::max));
    s.note(match gap {
        Some(g) => format!("{POINTS} 個の格子の点で見た、解と {r} 項までの和の差の最大 {}（格子の点だけの値）", numeric::number(g)),
        None => format!("{r} 項までの和の、格子の点で見た大きさの最大 {}", numeric::number(now.iter().fold(0.0, |m: f64, v| m.max(v.abs())))),
    });
    Ok(())
}

// ---------------------------------------------------------------------------
// 解が無い・1 つに決まらない・固有値の式
// ---------------------------------------------------------------------------

fn open_ended(row: &Row, f: &Found, answer: &Answer, s: &mut Scene) -> Result<(), String> {
    let (a, b) = if f.ends.0.is_finite() && f.ends.1.is_finite() { f.ends } else { (row.view[0], row.view[1]) };
    let xs = along(a, b, POINTS);
    match answer {
        Answer::Many { text, latex, null } => {
            let base = curve(text, row)?(&xs);
            let moves: Vec<Vec<f64>> = null.iter().map(|n| curve(&n.0, row).map(|c| c(&xs))).collect::<Result<_, _>>()?;
            let c = row.settings.number("ikC", 0.0);
            let with = |c: f64| -> Vec<f64> { base.iter().zip(&moves[0]).map(|(p, q)| p + c * q).collect() };
            for k in [-3.0, -2.0, -1.0, 0.0, 1.0, 2.0, 3.0] {
                s.line(graph(row, &xs, &with(k), Role::Faint, ""));
            }
            s.line(graph(row, &xs, &with(c), Role::Main, &format!("C = {}", numeric::number(c))));
            let (low, high) = reach(&[with(-3.0), with(3.0)].concat());
            zoom(row, f, s, low, high, false);
            let plus: String = null
                .iter()
                .enumerate()
                .map(|(k, n)| {
                    let c = if null.len() > 1 { format!("C_{{{}}}", k + 1) } else { "C".into() };
                    if n.1 == "1" { format!("+{c}") } else { format!("+{c}\\left({}\\right)", n.1) }
                })
                .collect();
            s.note(format!("解の全部: ${}\\left({}\\right)={latex}{plus}$（C は何でもよい）", super::recursion::latex(&f.eq.unknown), super::recursion::latex(&f.eq.var)));
            s.note("λ が固有値の逆数で、右辺がたまたま合うので、解は無数にあります".to_string());
        }
        Answer::Nothing { why } => {
            let mut g = vec![0.0; xs.len()];
            f.free.eval_batch_real(&[&xs], &mut g);
            s.line(graph(row, &xs, &g, Role::Aux, "右辺の g"));
            s.note(format!("{why}。どんな関数を入れても、両辺は等しくなりません"));
            s.note("くり返しが収束しないこととは別で、この λ では解そのものがありません".to_string());
        }
        Answer::Unsure { why } => s.note(why.clone()),
        _ => {}
    }
    Ok(())
}

fn eigen(row: &Row, f: &Rc<Found>, s: &mut Scene) -> Result<(), String> {
    let (a, b) = ends(f)?;
    let basis = numeric::plain(f);
    let m = numeric::with_kernel(f, |k, _| fredholm::matrix(k, &basis));
    let finite = f.parts.is_some();
    let mut list = numeric::spectrum(f).ok_or("核の固有値が計算できません")?;
    let top = list.first().map_or(0.0, |z| z.0.hypot(z.1));
    list.retain(|z| z.0.hypot(z.1) > 1e-10 * top);
    if !finite {
        list.truncate(basis.len() / 3);
    }
    let exact = f.parts.as_ref().and_then(|p| p.exact_eigenvalues());
    let say = |z: &(f64, f64)| -> String {
        if z.1.abs() > 1e-12 * top {
            let re = if z.0.abs() <= 1e-12 * top { String::new() } else { numeric::number(z.0) };
            return format!("約 {re}{}{}i", if z.1 < 0.0 { "−" } else if re.is_empty() { "" } else { "+" }, numeric::number(z.1.abs()));
        }
        let known = exact.iter().flatten().find(|t| crate::textbook::fredholm::separable::number(t).is_some_and(|v| (v - z.0).abs() <= 1e-10 * top));
        known.and_then(crate::exact::plain::text).unwrap_or_else(|| format!("約 {}", numeric::number(z.0)))
    };
    let some: Vec<String> = list.iter().take(6).map(say).collect();
    let (name, x) = (&f.eq.unknown, &f.eq.var);
    s.note(match (list.is_empty(), finite) {
        (true, _) => "0 でない固有値はありません".to_string(),
        (_, true) => format!("0 でない固有値は {} 個: {}{}", list.len(), some.join("、"), if list.len() > 6 { "、…" } else { "" }),
        _ => format!("絶対値の大きい順に {}、…（数値の近似。0 へ近づきながら無限に続きます）", some.join("、")),
    });
    let r = chosen(row, list.len());
    if let Some(z) = list.get(r - 1) {
        if z.1.abs() <= 1e-12 * top {
            if let Some(v) = fredholm::eigenvector(basis.len(), &m, z.0) {
                let xs = along(a, b, POINTS);
                let mut ys: Vec<f64> = xs.iter().map(|x| basis.value(&v, *x)).collect();
                if ys.iter().find(|v| v.abs() > 1e-3).is_some_and(|v| *v < 0.0) {
                    ys.iter_mut().for_each(|v| *v = -*v);
                }
                s.line(graph(row, &xs, &ys, Role::Main, &format!("{r} 番目の固有関数")));
                let (low, high) = reach(&ys);
                zoom(row, f, s, low, high, false);
            }
        }
        s.note(if z.1.abs() <= 1e-12 * top {
            format!("図は {r} 番目の固有値 {} の固有関数（2 乗の積分が 1 になる大きさ。何倍しても固有関数です）", say(z))
        } else {
            format!("{r} 番目の固有値 {} は実数でないので、固有関数（値が複素数）は描きません", say(z))
        });
    }
    // μ がスライダーか数なら、その値の答え
    if let Some(mu) = f.eq.eigen.as_ref().and_then(|e| solver::value(e, row.params)) {
        let near = list.iter().find(|z| z.1.abs() <= 1e-12 * top && (z.0 - mu).abs() <= 1e-9 * top);
        let sure = f.parts.as_ref().and_then(|p| solver::separable::is_eigenvalue(p, f.eq.eigen.as_ref()?, row.params));
        s.kind = match near {
            _ if sure == Some(true) => format!("{name}({x}) は固有関数の何倍でもよい（μ = {} は固有値）", numeric::number(mu)),
            _ if sure == Some(false) && mu != 0.0 => format!("{name} = 0 だけが解（μ = {} は固有値でない）", numeric::number(mu)),
            Some(_) => format!("{name}({x}) は固有関数の何倍でもよい（μ = {} は固有値と、数値の 9 桁で重なる）", numeric::number(mu)),
            None if mu == 0.0 => "μ = 0 の固有関数があるかは、この図では決めていません".into(),
            None => format!("{name} = 0 だけが解（μ = {} は、数値で見て固有値でない）", numeric::number(mu)),
        };
    }
    if list.len() >= 2 {
        let shown = list.len().min(12);
        s.graphs.push(MiniSeries {
            title: "横: 番号、縦: 固有値の絶対値".into(),
            xs: (1..=shown).map(|k| k as f64).collect(),
            series: vec![Series { name: "|μ|".into(), ys: list[..shown].iter().map(|z| z.0.hypot(z.1)).collect() }],
            log: [false, true],
            follow: Follow::At(r as f64),
        });
    }
    Ok(())
}
