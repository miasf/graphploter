//! べき級数の収束円と部分和（文書 33 の TS4）。
//!
//! 自分の行は持たない。∞ までの和のある行（`y=\sum…`・`\sum z^n/n`・`f(z)=\sum…`・`w=f(z)`、教科書の定義の
//! $\{z\in\mathbb C\mid\sum a_nz^n\text{ が収束}\}$）の ⚙「収束円と部分和」（`pscircle`）を入れると、`views/mod.rs` の `row` が [`attach`] を呼ぶ。
//!
//! - 読むのは [`read`]、半径と周の上の点の判定は [`crate::exact::circle`]（式で証明できた答えと、数の並びから見た答えを分ける）
//! - 複素平面の見方: 円（周が全部発散・分からないなら破線）、周の上の発散する点 ○、色は $\lvert S_N(z)\rvert$、$S_N(z)=0$ の点、
//!   調べる点 $z_0$ の部分和 $S_1,S_2,\dots$ の歩み。$N$（項の数）を ▶ で動かす
//! - 数直線の見方: 収束する区間と端の ●・○、$y=S_N(x)$ の曲線。同じ級数を複素平面でも見られる（`psplane`）
//! - 条件「〜が収束」は [`condition`] が、行を読むときに $\lvert z-a\rvert<R$ などの条件に直す。だから集合の行・上限・∈ は、今までの道のまま
//!
//! - 式の下のボタン「収束する範囲」は `pscircle` と `psband`（範囲の帯・円の中の塗り）を入れる。このときは部分和を出さず、
//!   ボタン「部分和を重ねる」（`psdraw=both`）を押したときだけ重ねる
//!
//! ⚙ の鍵（画面は `DiscSettings.svelte`）: `pscircle`・`psband`・`psplane`（`complex`・`real`。無ければ、文字が z・w・ζ か、式に i があれば複素平面）・
//! `psdraw`（数直線で描く曲線。`sum` 和だけ・`partial` 部分和だけ・無ければ両方）・`psn`（項の数）・`psx`・`psy`（調べる点）・`psarc`（調べる点を周の上に置く）・`psdeg`（その角。度）
//!
//! テストは `core/tests/view_disc.rs`

pub(crate) mod condition;
mod ends;
pub(crate) mod read;

use num_complex::Complex64 as C;

use super::{Row, Shaped, DEPTH};
use crate::eval::Program;
use crate::exact::circle::{number, Circle, Edge, Radius, Verdict};
use crate::expand::Expander;
use crate::parser::{Expr, Rel};
use crate::raster::{Raster, RasterKind};
use crate::scene::{Act, Action, Cells, Follow, Frames, InputPoint, Layer, MiniSeries, Part, Role, Scene, Series as Line, Target, Track, Write, BREAK, P3};
use crate::timing::{self, Resumed};
use read::{Series, TOTAL};

/// 数直線の見方の、部分和の曲線の名前（画面の disc.ts も見る）
const SUMS: &str = "部分和 S_N";
/// 項の数の既定
const TERMS: f64 = 8.0;
/// ▶ のコマの、項の数の終わり（⚙ の項の数がこれより大きければ、そこまで）
const LAST: usize = 30;
/// 塗りの横・縦のマスの数（動かしている間は半分）
const CELLS: usize = 128;
/// $S_N(z)=0$ の点を求める次数の限り（それより大きい N では出さない）
const ROOTS: i64 = 80;
/// 円の折れ線の点の数
const ROUND: usize = 240;

/// ⚙ で入れた行か（絵の要らない頼み・写す元を作る間は出さない）
pub(super) fn wanted(row: &Row) -> bool {
    row.draw && DEPTH.with(|d| d.get()) == 0 && row.settings.on("pscircle", false)
}

/// 行の形 `shaped` に、収束円と部分和を重ねる。読めないわけは注に書く（行そのものは、前のとおり描く）
pub(super) fn attach(row: &Row, shaped: Shaped) -> Shaped {
    if matches!(shaped, Shaped::Each(_) | Shaped::Rewrite(_) | Shaped::Recast(..)) {
        return shaped;
    }
    let (found, scene) = match picture(row) {
        // 級数だけの行 Σ aₙxⁿ は、和の曲線 y = Σ aₙxⁿ と一緒に
        Ok(Picture { scene, graph: true, .. }) if matches!(shaped, Shaped::No) => return Shaped::Recast(format!("y={}", row.source), scene),
        Ok(Picture { scene, alone: true, defines, .. }) => {
            if let Some(name) = defines {
                crate::expand::mark_def_line(&name, Some(scene.kind.clone()));
            }
            return Shaped::Scene(scene);
        }
        Ok(p) => (true, p.scene),
        Err(why) => {
            let mut s = Scene::default();
            s.note(format!("収束円を描けません: {why}"));
            (false, s)
        }
    };
    match shaped {
        Shaped::Scene(s) => Shaped::Scene(joined(s, scene, found)),
        Shaped::Over(s) => Shaped::Over(joined(s, scene, found)),
        _ => Shaped::Over(scene),
    }
}

/// ほかの機能の絵に足す（▶ は 1 つなので、もうあれば足さない）
fn joined(mut s: Scene, more: Scene, found: bool) -> Scene {
    if found && s.frames.is_none() {
        let shift = |t: Target, s: &Scene| match t {
            Target::Lines(k) => Target::Lines(k + s.lines.len()),
            Target::Points(k) => Target::Points(k + s.points.len()),
            Target::Fills(k) => Target::Fills(k + s.fills.len()),
            t => t,
        };
        s.frames = more.frames.map(|f| Frames { tracks: f.tracks.into_iter().map(|t| Track { target: shift(t.target, &s), ..t }).collect(), ..f });
        s.lines.extend(more.lines);
        s.points.extend(more.points);
        s.graphs.extend(more.graphs);
    }
    s.notes.extend(more.notes);
    s
}

/// できた絵
struct Picture {
    scene: Scene,
    /// 行の図の代わりに、これだけを描くか
    alone: bool,
    /// 値だけの行を、和の曲線の行 `y=…` にして重ねるか
    graph: bool,
    /// 定義の行なら、その名前（`alone` のときだけ使う）
    defines: Option<String>,
}

/// 読んだ行
struct Reading {
    series: Series,
    /// 級数の所を [`TOTAL`] にした、行の値の式（集合の行は級数だけ）
    outer: Expr,
    complex: bool,
    /// `y=…`・`f(x)=…`・数直線の集合で、今までの図があるか
    drawn: bool,
    defines: Option<String>,
}

fn reading(row: &Row, x: &mut Expander) -> Result<Reading, String> {
    // 集合 ⦃z ∣ Σ… が収束⦄・A = ⦃…⦄
    if let Some((name, set)) = condition::written(row.source) {
        let (series, complex) = condition::series(x, &set)?;
        return Ok(Reading { outer: Expr::Var(TOTAL.into()), complex, drawn: !complex, defines: name, series });
    }
    let usable = || "べき級数の行（y = Σ …・f(z) = Σ …・Σ … だけの行・Σ … が収束する点の集合）で使えます".to_string();
    let chains = crate::parser::parse_system_with(row.source, &crate::expand::names()).map_err(|_| usable())?;
    let [chain] = chains.as_slice() else { return Err(usable()) };
    let (left, right) = match (chain.exprs.as_slice(), chain.rels.as_slice()) {
        ([e], []) => (None, e),
        ([l, r], [Rel::Eq]) => (Some(l), r),
        _ => return Err(usable()),
    };
    let (series, outer) = read::find(x, right, true)?;
    let defines = crate::parser::definition_head(row.source).map(|h| h.0);
    // z・w・ζ と書いた式は複素数の式。x などは、数直線の上の式
    let named = matches!(series.letter.as_str(), "z" | "w" | "zeta");
    Ok(Reading { complex: series.complex || named, drawn: left.is_some() && !named && !series.complex, defines, outer, series })
}

fn picture(row: &Row) -> Result<Picture, String> {
    let defs = crate::expand::current_defs();
    let mut x = Expander::new(&defs, row.params);
    let r = crate::expand::isolated(|| reading(row, &mut x))?;
    let complex = match row.settings.text("psplane") {
        Some("complex") => true,
        Some("real") if !r.series.complex => false,
        _ => r.complex,
    };
    let terms = row.settings.number("psn", TERMS).round().max(1.0) as usize;
    let mut scene = if complex { plane(row, &mut x, &r, terms) } else { line(row, &mut x, &r, terms) };
    scene.notes.retain(|n| !n.is_empty());
    let band = row.settings.on("psband", false);
    let overlaid = !matches!(row.settings.text("psdraw"), None | Some("sum"));
    if band {
        shade(row, &mut scene, &r.series, complex);
        let (label, to) = if overlaid { ("部分和を外す", "sum") } else { ("部分和を重ねる", "both") };
        if r.series.circle.is_some() {
            scene.actions.insert(0, Action { label: label.into(), what: Act::Set("psdraw".into(), to.into()) });
        }
    }
    // 値だけの行（数直線）
    let bare = band && !complex && !r.drawn && condition::written(row.source).is_none();
    if complex && band && !overlaid {
        without_sums(&mut scene);
    }
    // 数直線の見方で、行の和の曲線（収束する範囲だけ）と、部分和の曲線（どこでも）のどちらを描くか
    let mut alone = complex || !r.drawn;
    match row.settings.text("psdraw").or(band.then_some("sum")).filter(|_| !alone || bare) {
        // 和だけ: 部分和の曲線と ▶ を外す
        Some("sum") => {
            scene.lines.retain(|l| l.name != SUMS);
            scene.frames = None;
        }
        // 部分和だけ: 行の図を描かない。残る曲線を行の色に
        Some("partial") => {
            alone = true;
            scene.lines.iter_mut().filter(|l| l.name == SUMS).for_each(|l| (l.role, l.tone) = (Role::Main, 0));
        }
        _ => {}
    }
    let graph = bare && row.settings.text("psdraw") != Some("partial");
    if !alone || graph {
        scene.kind.clear();
    }
    Ok(Picture { scene, alone, graph, defines: r.defines })
}

/// 収束する範囲の塗り: 数直線では縦の帯、複素平面では円の中
fn shade(row: &Row, s: &mut Scene, series: &Series, complex: bool) {
    let Some(c) = &series.circle else { return };
    let (a, r, v) = (series.center(), c.value(), row.view);
    let mut tiles: Vec<P3> = Vec::new();
    if complex {
        // 画面より大きい円・外側で収束する級数は、枠と文だけ
        if c.inside() && r > 0.0 && r.is_finite() {
            let at = |k: usize| {
                let z = a + C::from_polar(r, std::f64::consts::TAU * k as f64 / ROUND as f64);
                row.place(&[z.re, z.im, 0.0])
            };
            let mid = row.place(&[a.re, a.im, 0.0]);
            tiles.extend((0..ROUND).flat_map(|k| [mid, at(k), at(k + 1)]));
        }
    } else if row.flat {
        let mut strip = |lo: f64, hi: f64| {
            let (lo, hi) = (lo.max(v[0]), hi.min(v[1]));
            if lo < hi {
                let p = |x: f64, y: f64| row.place(&[x, y, 0.0]);
                tiles.extend([p(lo, v[2]), p(hi, v[2]), p(hi, v[3]), p(lo, v[2]), p(hi, v[3]), p(lo, v[3])]);
            }
        };
        if c.inside() {
            strip(a.re - r, a.re + r);
        } else {
            strip(f64::NEG_INFINITY, a.re - r);
            strip(a.re + r, f64::INFINITY);
        }
    }
    if !tiles.is_empty() {
        s.fill(Layer::new(Role::Aux, &tiles).named("収束する範囲"));
    }
}

/// 複素平面の絵から、部分和で描いたもの（色・零点・歩み・▶）を外す
fn without_sums(s: &mut Scene) {
    s.cells = None;
    s.frames = None;
    s.graphs.clear();
    s.lines.retain(|l| l.name.starts_with("収束円"));
    s.points.retain(|l| !l.name.is_empty() && !l.name.starts_with("S_N"));
    s.notes.retain(|n| !n.starts_with("色は部分和"));
}

// ---------------------------------------------------------------------------
// 文
// ---------------------------------------------------------------------------

/// 複素数の文: `0.5 + 0.5i`・`−i`・`1`
fn point(z: C) -> String {
    let tidy = |v: f64| if v.abs() < 1e-12 { 0.0 } else { v };
    let (re, im) = (tidy(z.re), tidy(z.im));
    let i = |v: f64| match number(v) {
        t if t == "1" => "i".to_string(),
        t if t.contains('/') => format!("({t})i"),
        t => format!("{t}i"),
    };
    match (re, im) {
        (re, 0.0) => number(re),
        (0.0, im) if im < 0.0 => format!("−{}", i(-im)),
        (0.0, im) => i(im),
        (re, im) => format!("{} {} {}", number(re), if im < 0.0 { "−" } else { "+" }, i(im.abs())),
    }
}

/// 差の絶対値の文 `|z|`・`|z − 1|`
fn distance(letter: &str, a: C) -> String {
    let a = point(a);
    match a.as_str() {
        "0" => format!("|{letter}|"),
        t if t.contains(' ') => format!("|{letter} − ({t})|"),
        t => match t.strip_prefix('−') {
            Some(t) => format!("|{letter} + {t}|"),
            None => format!("|{letter} − {t}|"),
        },
    }
}

fn shown(letter: &str) -> &str {
    if letter == "zeta" { "ζ" } else { letter }
}

/// 周の上の点 $a+Re^{2\pi it}$
fn on_circle(a: C, r: f64, turn: f64) -> C {
    // 4 分の 1 回転ごとの向きは、丸めずに
    let quarter = turn * 4.0;
    let unit = if (quarter - quarter.round()).abs() < 1e-12 {
        [C::new(1.0, 0.0), C::new(0.0, 1.0), C::new(-1.0, 0.0), C::new(0.0, -1.0)][(quarter.round() as i64).rem_euclid(4) as usize]
    } else {
        C::from_polar(1.0, std::f64::consts::TAU * turn)
    };
    a + unit * r
}

/// 半径の文と、周の上の文
fn describe(series: &Series, circle: &Circle) -> Vec<String> {
    let (letter, a) = (shown(&series.letter), series.center());
    let gap = distance(letter, a);
    let (near, far) = if circle.inside() { ("<", ">") } else { (">", "<") };
    let seen = if circle.proven { "" } else { "（半径は、係数の並びから数値で見たもので、証明はしていません）" };
    let mut out = match circle.radius {
        Radius::Zero if circle.inside() => vec![format!("収束半径 0: {letter} = {} だけで収束します", point(a))],
        Radius::Infinite if circle.inside() => vec![format!("収束半径 ∞: すべての {letter} で収束します")],
        Radius::Zero => vec![format!("{letter} ≠ {} のすべてで収束します", point(a))],
        Radius::Infinite => vec![format!("どの {letter} でも収束しません")],
        Radius::At(_, r) => vec![format!("収束半径 {}: {gap} {near} {} で収束、{gap} {far} {} で発散{seen}", number(r), number(r), number(r))],
    };
    let Radius::At(_, r) = circle.radius else { return out };
    let how = if circle.proven { "" } else { "数値で見ると、" };
    let rest = if circle.proven { "" } else { "（証明はしていません）" };
    out.push(match &circle.edge {
        Edge::All => format!("周の上: {how}全部の点で収束します（項の大きさの和が収束する）{rest}"),
        Edge::Nowhere => format!("周の上: {how}全部の点で発散します（項が 0 に近づかない）{rest}"),
        Edge::Except(turns) => {
            let list = turns.iter().take(4).map(|t| point(on_circle(a, r, *t))).collect::<Vec<_>>().join("、");
            let more = if turns.len() > 4 { format!(" など {} 点", turns.len()) } else { String::new() };
            format!("周の上: {letter} = {list}{more} だけ発散、ほかの点では収束します（ディリクレの判定法）")
        }
        Edge::Partly => "周の上: 向きが 360° の有理数倍の点は、項のくり返しから決まります。それ以外の点は確かめられません".into(),
        Edge::Unknown => "周の上: 確かめられません（係数の並びからは決められませんでした）".into(),
    });
    out
}

fn verdict(v: Verdict) -> &'static str {
    match v {
        Verdict::Converges => "収束します",
        Verdict::Diverges => "発散します",
        Verdict::Unknown => "確かめられません",
    }
}

// ---------------------------------------------------------------------------
// 部分和
// ---------------------------------------------------------------------------

/// ▶ のコマの項の数
fn stages(terms: usize) -> Vec<usize> {
    let last = LAST.max(terms);
    let mut out = Vec::new();
    let mut n = 1usize;
    while n < last {
        out.push(n);
        n = (n + 1).max(if n < 20 { 0 } else { n + n / 6 });
    }
    out.push(last);
    out.push(terms);
    out.sort_unstable();
    out.dedup();
    out
}

/// 途中まで足した部分和（時間で区切って、続きは次の頼みで）
#[derive(Clone)]
struct Walk {
    next: usize,
    sums: Vec<C>,
    powers: Vec<C>,
    /// コマごとの、点の部分和
    out: Vec<Vec<C>>,
}

/// 点 $w$ ごとの部分和 $S_N$（`stages` の N ごと）。とても大きくなった点は、そこで止める
fn partial_sums(row: &Row, units: &[(i64, C)], points: &[C], stages: &[usize], what: &str) -> Vec<Vec<C>> {
    const HUGE: f64 = 1e150;
    let key = timing::digest(&[&"disc", &what, &units, &points, &stages, &row.source]);
    let start = || Walk { next: 0, sums: vec![C::default(); points.len()], powers: vec![C::new(1.0, 0.0); points.len()], out: Vec::new() };
    let mut w: Walk = match timing::resume(&key) {
        Resumed::Done(v) => {
            timing::save(&key, Walk::clone(&v), true);
            return v.out.clone();
        }
        Resumed::Paused(v) => v,
        Resumed::Continue(v) => v.unwrap_or_else(start),
    };
    let job = timing::job();
    let last = stages.last().copied().unwrap_or(0).min(units.len());
    while w.next < last {
        let (e, u) = units[w.next];
        let before = if w.next == 0 { 0 } else { units[w.next - 1].0 };
        let step = (e - before).clamp(-i64::from(i32::MAX), i64::from(i32::MAX)) as i32;
        for ((s, p), z) in w.sums.iter_mut().zip(&mut w.powers).zip(points) {
            if step != 0 {
                *p *= z.powi(step);
            }
            if s.norm() < HUGE && u != C::default() {
                let t = u * *p;
                // 足す前にあふれたら、向きの分からない大きな数
                *s = if t.re.is_finite() && t.im.is_finite() { *s + t } else { C::new(f64::INFINITY, 0.0) };
            }
        }
        w.next += 1;
        if stages.contains(&w.next) {
            w.out.push(w.sums.clone());
        }
        if w.next < last && job.out_of_time() {
            timing::note_unfinished(&format!("部分和 {} 項まで", w.next));
            timing::save(&key, w.clone(), false);
            break;
        }
    }
    if w.next == last {
        timing::save(&key, w.clone(), true);
    }
    // 途中なら、残りのコマは今の和
    while w.out.len() < stages.len() {
        w.out.push(w.sums.clone());
    }
    w.out
}

/// 行の値 $E(z,S)$（級数の前後に式のある行 $1+2\sum\dots$）
struct Outer(Option<Program>);

impl Outer {
    fn of(row: &Row, x: &mut Expander, r: &Reading) -> Outer {
        if r.outer == Expr::Var(TOTAL.into()) {
            return Outer(None);
        }
        let i = |a: &str, b: &str| Expr::Bin(crate::parser::BinOp::Add, Box::new(Expr::Var(a.into())), Box::new(Expr::Bin(crate::parser::BinOp::Mul, Box::new(Expr::Const(crate::parser::Constant::I)), Box::new(Expr::Var(b.into())))));
        let e = r.outer.substitute(&|v| match v {
            TOTAL => Some(i("#a", "#b")),
            v if v == r.series.letter => Some(i("#c", "#d")),
            _ => None,
        });
        Outer(x.scalar(&e).ok().and_then(|e| Program::compile_with(&e, &["#a", "#b", "#c", "#d"], row.params).ok()))
    }

    fn values(&self, zs: &[C], sums: Vec<C>) -> Vec<C> {
        let Some(p) = &self.0 else { return sums };
        let part = |f: &dyn Fn(&C) -> f64, v: &[C]| v.iter().map(f).collect::<Vec<f64>>();
        let (a, b, c, d) = (part(&|v| v.re, &sums), part(&|v| v.im, &sums), part(&|v| v.re, zs), part(&|v| v.im, zs));
        let mut out = vec![C::default(); sums.len()];
        p.eval_batch(&[&a, &b, &c, &d], &mut out);
        out
    }
}

/// 多項式 $\sum u_jw^{e_j}$ の零点（アバースの方法。$w=0$ の重なりは 1 つ）。係数が有限でないか、次数が大きければ空
fn roots(units: &[(i64, C)]) -> Vec<C> {
    let used: Vec<(i64, C)> = units.iter().filter(|u| u.1 != C::default()).copied().collect();
    let (Some(lo), Some(hi)) = (used.iter().map(|u| u.0).min(), used.iter().map(|u| u.0).max()) else { return Vec::new() };
    let n = hi - lo;
    if used.iter().any(|u| !u.1.norm().is_finite()) || n > ROOTS {
        return Vec::new();
    }
    let mut out = if lo > 0 { vec![C::default()] } else { Vec::new() };
    if n == 0 {
        return out;
    }
    let mut c = vec![C::default(); n as usize + 1];
    used.iter().for_each(|(e, u)| c[(e - lo) as usize] += u);
    let top = c[n as usize];
    if top == C::default() {
        return out;
    }
    // 根の大きさの見積もり（両端の係数の比）
    let r = (c[0].norm() / top.norm()).powf(1.0 / n as f64);
    let mut zs: Vec<C> = (0..n).map(|k| C::from_polar(r * (1.0 + 0.05 * (k % 3) as f64), std::f64::consts::TAU * (k as f64 + 0.31) / n as f64)).collect();
    for _ in 0..80 {
        let mut most = 0.0f64;
        for k in 0..zs.len() {
            let z = zs[k];
            let (mut p, mut d) = (C::default(), C::default());
            for a in c.iter().rev() {
                d = d * z + p;
                p = p * z + a;
            }
            if p == C::default() {
                continue;
            }
            let newton = p / d;
            let push: C = zs.iter().enumerate().filter(|(j, _)| *j != k).map(|(_, o)| 1.0 / (z - o)).sum();
            let step = newton / (1.0 - newton * push);
            if step.re.is_finite() && step.im.is_finite() {
                zs[k] -= step;
                most = most.max(step.norm() / zs[k].norm().max(1e-300));
            }
        }
        if most < 1e-13 {
            break;
        }
    }
    out.extend(zs);
    out
}

// ---------------------------------------------------------------------------
// 絵
// ---------------------------------------------------------------------------

/// 円（`dashed` なら破線）
fn ring(row: &Row, a: C, r: f64, dashed: bool) -> Vec<P3> {
    let at = |k: usize| {
        let z = a + C::from_polar(r, std::f64::consts::TAU * k as f64 / ROUND as f64);
        row.place(&[z.re, z.im, 0.0])
    };
    if !dashed {
        return (0..=ROUND).map(at).collect();
    }
    (0..ROUND / 5).flat_map(|k| [at(5 * k), at(5 * k + 1), at(5 * k + 2), at(5 * k + 3), BREAK]).collect()
}

/// 調べる点（周の上に置けば、向き ÷ 2π も）
fn probe(row: &Row, a: C, r: Option<f64>) -> (C, Option<f64>) {
    let finite = r.filter(|r| r.is_finite() && *r > 0.0);
    if let (Some(r), true) = (finite, row.settings.on("psarc", false)) {
        let turn = row.settings.number("psdeg", 0.0) / 360.0;
        return (on_circle(a, r, turn), Some(turn - turn.floor()));
    }
    let size = finite.unwrap_or(1.0);
    (C::new(row.settings.number("psx", a.re + 0.6 * size), row.settings.number("psy", a.im + 0.5 * size)), None)
}

/// 点の収束・発散の文
fn told(series: &Series, circle: &Circle, z: C, turn: Option<f64>) -> String {
    let (a, r) = (series.center(), circle.value());
    let gap = (z - a).norm();
    // つかんで動かした点が、ちょうど周の上にあるとき
    let turn = turn.or_else(|| (r.is_finite() && r > 0.0 && (gap - r).abs() <= 1e-12 * r).then(|| (z - a).arg() / std::f64::consts::TAU));
    let name = format!("調べる点 {}₀ = {}", shown(&series.letter), if turn.is_some() { point(z) } else { value_text(z) });
    if let Some(t) = turn {
        let (v, why) = circle.judge(t);
        return format!("{name} は周の上（{}°）: {}（{why}）", crate::critical::num_text((t * 360.0).rem_euclid(360.0)), verdict(v));
    }
    let seen = if circle.proven || !r.is_finite() { "" } else { "（数値で見た半径から）" };
    if gap == 0.0 && circle.inside() {
        return format!("{name} は中心: 収束します");
    }
    let good = (gap < r) == circle.inside();
    let side = if r == 0.0 || r.is_infinite() { "では" } else if gap < r { "は円の中: " } else { "は円の外: " };
    format!("{name} {side}{}{seen}", if good { "収束します" } else { "発散します" })
}

fn zoom(row: &Row, a: C, r: f64) -> Option<Action> {
    let v = row.view;
    let fits = a.re - r >= v[0] && a.re + r <= v[1] && a.im - r >= v[2] && a.im + r <= v[3] && r > 0.05 * (v[1] - v[0]);
    let c = row.place(&[a.re, a.im, 0.0]);
    (!fits && r > 0.0 && r.is_finite()).then(|| Action { label: "円に合わせて拡大".into(), what: Act::Zoom([c[0], c[1], c[2], 1.6 * r]) })
}

/// 複素平面の絵
fn plane(row: &Row, x: &mut Expander, r: &Reading, terms: usize) -> Scene {
    let series = &r.series;
    let a = series.center();
    let radius = series.radius();
    let title = match &series.circle {
        Some(c) => match c.radius {
            Radius::At(_, v) => format!("べき級数の収束円（中心 {}・半径 {}）", point(a), number(v)),
            Radius::Zero => format!("べき級数（中心 {}・収束半径 0）", point(a)),
            Radius::Infinite => format!("べき級数（中心 {}・収束半径 ∞）", point(a)),
        },
        None => format!("べき級数（中心 {}・収束半径は決められません）", point(a)),
    };
    let mut s = Scene::new(title);
    let finite = radius.filter(|r| r.is_finite() && *r > 0.0);
    let scale = finite.unwrap_or(1.0);
    let place = |z: C| row.place(&[z.re, z.im, 0.0]);
    let (z0, turn) = probe(row, a, radius);
    let stages = stages(terms);
    let now = stages.iter().position(|n| *n == terms).unwrap_or(0);
    let units = series.units(x, stages.last().copied().unwrap_or(1), scale);
    let outer = Outer::of(row, x, r);
    // 色のマス（2D で、画面の軸が横 = 実部・縦 = 虚部のとき）
    let straight = row.flat && row.place(&[1.0, 0.0, 0.0]) == [1.0, 0.0, 0.0] && row.place(&[0.0, 1.0, 0.0]) == [0.0, 1.0, 0.0];
    let side = if !straight { 0 } else if row.coarse { CELLS / 2 } else { CELLS };
    let v = row.view;
    let mut zs = vec![z0];
    zs.extend((0..side * side).map(|c| {
        let (i, j) = (c % side, c / side);
        C::new(v[0] + (i as f64 + 0.5) * (v[1] - v[0]) / side as f64, v[2] + (j as f64 + 0.5) * (v[3] - v[2]) / side as f64)
    }));
    let ws: Vec<C> = zs.iter().map(|z| (z - a) / scale).collect();
    let sums: Vec<Vec<C>> = partial_sums(row, &units, &ws, &stages, "plane").into_iter().map(|v| outer.values(&zs, v)).collect();
    let mut tracks = Vec::new();
    if side > 0 {
        // 色は log₁₀|S_N|。円の半分の所の大きさを真ん中にする
        let middle = {
            let ring: Vec<C> = (0..16).map(|k| C::from_polar(0.5, std::f64::consts::TAU * (k as f64 + 0.5) / 16.0)).collect();
            let at: Vec<C> = ring.iter().map(|w| a + w * scale).collect();
            let v = partial_sums(row, &units, &ring, &stages, "middle").pop().map(|v| outer.values(&at, v)).unwrap_or_default();
            let mut v: Vec<f64> = v.iter().map(|v| v.norm().log10()).filter(|v| v.is_finite()).collect();
            v.sort_by(f64::total_cmp);
            v.get(v.len() / 2).copied().unwrap_or(0.0)
        };
        let (lo, hi) = (middle - 1.0, middle + 1.5);
        // 2 つ目の数は濃さ: とても大きくなった所は、目盛り・歩みの線が見えるように薄く
        let shade = |v: &C| {
            let l = v.norm().log10();
            let l = if l.is_nan() { hi } else { l.clamp(lo, hi) };
            [l, ((hi - l) / 0.6).clamp(0.15, 1.0)]
        };
        let frames: Vec<Vec<f64>> = sums.iter().map(|v| v[1..].iter().flat_map(shade).collect()).collect();
        let raster = Raster { data: frames[now].iter().map(|v| *v as f32).collect(), ..Raster::new(RasterKind::Value, [v[0], v[1], v[2], v[3]], side, side, 2) };
        s.cells = Some(Cells { raster, numbers: false, texts: Vec::new(), index: None });
        s.cell_style.range = Some((lo, hi));
        tracks.push(Track { target: Target::Cells, part: Part::Values, data: frames.concat() });
    }
    // 円と中心
    if let (Some(c), Some(v)) = (&series.circle, finite) {
        let dashed = matches!(c.edge, Edge::Nowhere | Edge::Partly | Edge::Unknown);
        let role = if matches!(c.edge, Edge::Partly | Edge::Unknown) { Role::Warn } else { Role::Result };
        let name = match c.edge {
            Edge::Partly | Edge::Unknown => "収束円（周は、確かめられない点がある）",
            Edge::Nowhere => "収束円（周の上は発散）",
            _ => "収束円",
        };
        s.line(Layer::new(role, &ring(row, a, v, dashed)).named(name));
        if let Edge::Except(turns) = &c.edge {
            let holes: Vec<P3> = turns.iter().map(|t| place(on_circle(a, v, *t))).collect();
            s.point(Layer::new(Role::Open, &holes).named("周の上で発散する点"));
        }
        s.actions.extend(zoom(row, a, v));
    }
    let only = matches!(series.circle.as_ref().map(|c| &c.radius), Some(Radius::Zero));
    s.point(Layer::new(if only { Role::Closed } else { Role::Aux }, &[place(a)]).named("中心"));
    // S_N(z) = 0 の点（級数の前後に式があるときは出さない）
    if r.outer == Expr::Var(TOTAL.into()) {
        let all: Vec<Vec<C>> = stages.iter().map(|n| roots(&units[..(*n).min(units.len())])).collect();
        let most = all.iter().map(Vec::len).max().unwrap_or(0);
        if most > 0 {
            let row_of = |v: &Vec<C>| -> Vec<P3> { (0..most).map(|k| v.get(k).map_or(BREAK, |w| place(a + w * scale))).collect() };
            let k = s.point(Layer::new(Role::Main, &row_of(&all[now])).named("S_N = 0 の点"));
            tracks.push(Track { target: Target::Points(k), part: Part::All, data: all.iter().flat_map(row_of).flatten().collect() });
        }
    }
    // 調べる点と、そこでの部分和の歩み
    let trail: Vec<C> = sums.iter().map(|v| v[0]).collect();
    let bounded = |z: &C| z.norm().is_finite() && z.norm() < 1e6 * (1.0 + v.iter().fold(0.0f64, |m, v| m.max(v.abs())));
    let path: Vec<P3> = trail.iter().map(|z| if bounded(z) { place(*z) } else { BREAK }).collect();
    let l = s.line(Layer::new(Role::Aux, &path).tone(1).named("部分和 S_1, S_2, … の歩み"));
    let p = s.point(Layer::new(Role::Aux, &path).tone(1));
    let shown_to: Vec<f64> = (1..=stages.len()).flat_map(|n| [0.0, n as f64]).collect();
    tracks.push(Track { target: Target::Lines(l), part: Part::Shown, data: shown_to.clone() });
    tracks.push(Track { target: Target::Points(p), part: Part::Shown, data: shown_to });
    s.point(Layer::new(Role::Result, &[place(z0)]).tone(2).named(&format!("調べる点 {}₀", shown(&series.letter))));
    if turn.is_none() && straight {
        s.handles.push(InputPoint { at: place(z0), write: [Write::Setting("psx".into()), Write::Setting("psy".into()), Write::None], within: None });
    }
    s.graphs.push(MiniSeries {
        title: "調べる点での |S_N|（横は項の数 N）".into(),
        xs: stages.iter().map(|n| *n as f64).collect(),
        series: vec![Line { name: "|S_N|".into(), ys: trail.iter().map(|z| if z.norm() < 1e12 { z.norm() } else { f64::NAN }).collect() }],
        log: [false, false],
        follow: Follow::Frames,
    });
    s.frames = Some(Frames {
        name: "N".into(),
        times: stages.iter().map(|n| *n as f64).collect(),
        at: now,
        tracks,
        texts: stages.iter().zip(&trail).map(|(n, z)| format!("はじめの {n} 項の和: 調べる点で {}", value_text(*z))).collect(),
    });
    match &series.circle {
        Some(c) => {
            describe(series, c).into_iter().for_each(|t| s.note(t));
            s.note(told(series, c, z0, turn));
        }
        None => s.note("収束半径を決められません（係数の並びが、決まった速さで増えも減りもしません）"),
    }
    if side > 0 {
        let more = if finite.is_some() { "（円の中では N を増やすと落ち着き、外では大きくなり続けます）" } else { "" };
        s.note(format!("色は部分和の大きさ |S_N({})|{more}", shown(&series.letter)));
    }
    s
}

fn value_text(z: C) -> String {
    if !(z.norm() < 1e12) {
        return "とても大きい".into();
    }
    let round = |v: f64| {
        let t = format!("{v:.4}");
        let t = t.trim_end_matches('0').trim_end_matches('.').to_string();
        if t == "-0" { "0".into() } else { t.replace('-', "−") }
    };
    if z.im.abs() < 5e-5 { round(z.re) } else { format!("{} {} {}i", round(z.re), if z.im < 0.0 { "−" } else { "+" }, round(z.im.abs())) }
}

/// 数直線の上の、収束する範囲の文（端の答えも）
fn interval(letter: &str, a: f64, c: &Circle) -> String {
    let r = c.value();
    if r.is_infinite() || r == 0.0 {
        let all = r.is_infinite();
        return match (all, c.inside()) {
            (true, true) => format!("すべての {letter}"),
            (false, true) => format!("{letter} = {} だけ", number(a)),
            (false, false) => format!("{letter} ≠ {}", number(a)),
            (true, false) => "無し".into(),
        };
    }
    let mark = |turn: f64| match c.judge(turn).0 {
        Verdict::Converges => "≤",
        _ => "<",
    };
    let (lo, hi) = (number(a - r), number(a + r));
    if c.inside() { format!("{lo} {} {letter} {} {hi}", mark(0.5), mark(0.0)) } else { format!("{letter} {} {lo}, {hi} {} {letter}", mark(0.5), mark(0.0)) }
}

/// 数直線の絵: 区間と端の丸、$y=S_N(x)$ の曲線
fn line(row: &Row, x: &mut Expander, r: &Reading, terms: usize) -> Scene {
    let series = &r.series;
    let letter = shown(&series.letter);
    let a = series.center().re;
    let v = row.view;
    let radius = series.radius();
    let finite = radius.filter(|r| r.is_finite() && *r > 0.0);
    let scale = finite.unwrap_or(1.0);
    let mut s = Scene::new(match &series.circle {
        Some(c) => format!("べき級数の収束する区間 {}", interval(letter, a, c)),
        None => "べき級数（収束する区間は決められません）".into(),
    });
    let at = |t: f64, y: f64| row.place(&[t, y, 0.0]);
    if let Some(c) = &series.circle {
        let mut path = Vec::new();
        let mut run = |lo: f64, hi: f64| {
            let (lo, hi) = (lo.max(v[0]), hi.min(v[1]));
            if lo < hi {
                path.extend([at(lo, 0.0), at(hi, 0.0), BREAK]);
            }
        };
        let r = c.value();
        if c.inside() {
            run(a - r, a + r);
        } else {
            run(f64::NEG_INFINITY, a - r);
            run(a + r, f64::INFINITY);
        }
        if !path.is_empty() {
            s.line(Layer::new(Role::Result, &path).named("収束する区間"));
        }
        if let Some(r) = finite {
            let dots_at = [(0.5, a - r), (0.0, a + r)].map(|(turn, x)| (c.judge(turn), x));
            for (want, role, name) in [(Verdict::Converges, Role::Closed, "端で収束"), (Verdict::Diverges, Role::Open, "端で発散"), (Verdict::Unknown, Role::Warn, "端は確かめられない")] {
                let dots: Vec<P3> = dots_at.iter().filter(|e| e.0 .0 == want).map(|e| at(e.1, 0.0)).collect();
                if !dots.is_empty() {
                    s.point(Layer::new(role, &dots).named(name));
                }
            }
            let gap = distance(letter, C::new(a, 0.0));
            let seen = if c.proven { "" } else { "（半径は、係数の並びから数値で見たもので、証明はしていません）" };
            let (near, far) = if c.inside() { ("<", ">") } else { (">", "<") };
            s.note(format!("収束半径 {}: {gap} {near} {} で収束、{gap} {far} {} で発散{seen}", number(r), number(r), number(r)));
            for (turn, at) in [(0.5, a - r), (0.0, a + r)] {
                s.note(format!("端 {}", ends::told(x, series, c, turn, at)));
            }
        } else {
            if r == 0.0 && c.inside() {
                s.point(Layer::new(Role::Closed, &[at(a, 0.0)]).named("収束する点"));
            }
            describe(series, c).into_iter().for_each(|t| s.note(t));
        }
    } else {
        s.note("収束半径を決められません（係数の並びが、決まった速さで増えも減りもしません）");
    }
    // 部分和の曲線（表示範囲の外へ出た所は、その少し外で止める）
    let stages = stages(terms);
    let now = stages.iter().position(|n| *n == terms).unwrap_or(0);
    let units = series.units(x, stages.last().copied().unwrap_or(1), scale);
    let outer = Outer::of(row, x, r);
    let count = if row.coarse { 300 } else { 1200 };
    let zs: Vec<C> = (0..=count).map(|k| C::new(v[0] + (v[1] - v[0]) * k as f64 / count as f64, 0.0)).collect();
    let ws: Vec<C> = zs.iter().map(|z| (z - a) / scale).collect();
    let tall = v[3] - v[2];
    let cut = |z: &C| if z.re.is_nan() { f64::NAN } else { z.re.clamp(v[2] - 2.0 * tall, v[3] + 2.0 * tall) };
    let ys: Vec<Vec<f64>> = partial_sums(row, &units, &ws, &stages, "line").into_iter().map(|w| outer.values(&zs, w).iter().map(cut).collect()).collect();
    let curve = |k: usize| -> Vec<P3> { zs.iter().zip(&ys[k]).map(|(z, y)| if y.is_nan() { BREAK } else { at(z.re, *y) }).collect() };
    let l = s.line(Layer::new(Role::Aux, &curve(now)).tone(1).named(SUMS));
    s.frames = Some(Frames {
        name: "N".into(),
        times: stages.iter().map(|n| *n as f64).collect(),
        at: now,
        tracks: vec![Track { target: Target::Lines(l), part: Part::All, data: (0..stages.len()).flat_map(curve).flatten().collect() }],
        texts: stages.iter().map(|n| format!("y = はじめの {n} 項の和")).collect(),
    });
    s
}

/// 行の全体が、z のべき級数 $\sum a_n(z-a)^n$ だけ（⚙ を入れていないとき）: 収束する点の集合に、半径と中を言う注を付ける。
/// ⚙「収束円と部分和」・「z を複素数として読む」を入れた行は、その図のまま
fn alone(row: &Row) -> Option<Shaped> {
    let t = row.source.trim();
    if !t.starts_with("@sum(") || !t.contains("∞)") || !t.contains('z') || row.settings.on("pscircle", false) || row.params.contains_key("z") {
        return None;
    }
    let defs = crate::expand::current_defs();
    let mut x = Expander::new(&defs, row.params);
    let e = crate::parser::parse_with(t, &crate::expand::names()).ok()?;
    // 和の外に何も無いときだけ
    let (series, outer) = read::find(&mut x, &e, true).ok()?;
    if series.letter != "z" || outer != Expr::Var(TOTAL.into()) {
        return None;
    }
    let c = series.circle.as_ref()?;
    let radius = match &c.radius {
        Radius::Infinite => return None,
        Radius::Zero => "0".to_string(),
        Radius::At(_, v) => number(*v),
    };
    // 周の上に確かめられない点があれば、集合は決まらない（今までの誤りのまま）
    let rest = crate::parser::parse_formula(&format!("{t} converges"), &crate::expand::names()).ok()?;
    if matches!(&rest, crate::parser::Formula::In(Expr::Op { op, .. }, _) if op == condition::CONVERGES) {
        return None;
    }
    crate::expand::clear_notes();
    super::note_sliders(row.source, row.params);
    crate::expand::add_note(&format!("z のべき級数の、収束する点の集合です。収束半径は{} {radius}（中心 {}）", if c.proven { "" } else { "約" }, complex_text(series.center())));
    Some(Shaped::Rewrite(format!("⦃z∣(z∈ℂ)∧({t} converges)⦄")))
}

fn complex_text(v: C) -> String {
    let i = |y: f64| if y == 1.0 { "i".to_string() } else { format!("{}i", number(y)) };
    match (v.re, v.im) {
        (x, 0.0) => number(x),
        (0.0, y) if y > 0.0 => i(y),
        (0.0, y) => format!("−{}", i(-y)),
        (x, y) => format!("{}{}{}", number(x), if y > 0.0 { "+" } else { "−" }, i(y.abs())),
    }
}

/// 行の全体が「Σ … が収束」「Σ … が発散」: 変数が無ければ真偽、あれば、収束する点の集合（SHAPES から呼ばれる）
pub fn statement(row: &Row) -> Result<Shaped, String> {
    if let Some(shaped) = alone(row) {
        return Ok(shaped);
    }
    if !condition::ends_with_word(row.source) || row.source.contains(['⦃', '∧', '∨', '⇒', '⇔', '¬', '@']) && !row.source.trim_start().starts_with("@sum(") && !row.source.trim_start().starts_with("@lim(") {
        return Ok(Shaped::No);
    }
    let Some((e, apart)) = condition::whole(row.source) else { return Ok(Shaped::No) };
    let defs = crate::expand::current_defs();
    let mut x = Expander::new(&defs, row.params);
    if let Some(v) = read::settles(&mut x, &e) {
        super::note_sliders(row.source, row.params);
        let mut s = Scene::new(if v != apart { "成り立つ（真）" } else { "成り立たない（偽）" });
        s.note(if v { "この級数は収束します（項の増え方から証明できます）" } else { "この級数は発散します（項の増え方から証明できます）" });
        return Ok(Shaped::Scene(s));
    }
    match read::find(&mut x, &e, false) {
        Ok((series, _)) => {
            let (letter, place) = (super::written(&series.letter), if series.complex || matches!(series.letter.as_str(), "z" | "zeta") { 'ℂ' } else { 'ℝ' });
            Ok(Shaped::Rewrite(format!("⦃{letter}∣({letter}∈{place})∧({})⦄", row.source.trim())))
        }
        Err(_) => Ok(Shaped::Scene(Scene::new("真か偽か、この方法では決められません"))),
    }
}

/// 「〜が収束」を条件に直せなかったとき（[`condition`] が残した印の値を頼まれた所）の、わけの誤り
pub(crate) fn undecided(x: &mut Expander, args: &[Expr]) -> Result<crate::expand::Val, String> {
    Err(match args {
        [Expr::Text(why)] => why.clone(),
        [e] => condition::why_not(x, e),
        _ => "内部エラー: 収束の条件の形".into(),
    })
}
