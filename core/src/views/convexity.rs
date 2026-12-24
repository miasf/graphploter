//! 凸な集合の見方（文書 30 の DF10）: 支持関数 $h_A$・幅・極集合 $\operatorname{polar}(A)$ と、集合の行の ⚙「支持線」「極集合を並べる」「分ける直線」。
//!
//! - 値: $h_A(\theta)$（向きの角）・$h_A((a,b))$（向きのベクトル。$\max_{p\in A}(a,b)\cdot p$ なので、線形計画の答えの値）・
//!   $\operatorname{width}(A,\theta)=h_A(\theta)+h_A(\theta+\pi)$・$\operatorname{width}(A)$（いちばん狭い幅）。文の $h_A(\dots)$ は
//!   `setmath/mark.rs` が `@supportof(向き,⟬A⟭)` に書き直す。`h`・`h_A` を利用者が決めていれば書き直さない
//! - 集合: $\operatorname{polar}(A)$ は、和・凸包と同じく名前 1 つ `⟪polar(A)⟫` で運ぶ（[`dual`]）
//! - ⚙ の鍵: `support`（支持線を ▶ で回す）・`fan`（角の法線の扇。既定は入）・`polar`（`over` 重ねる・`pane` 式の下の小窓）・
//!   `px`・`py`（つかんだ点）・`with`（分ける相手の集合の名前）。行の絵は変えず、[`decorate`] が上に重ねる
//! - 集合の形は [`body`]、向きごとの触れる所は [`touch`]、閉じた形に読めない集合の縁は [`outline`]
//! - テストは `core/tests/view_convexity.rs`

pub(crate) mod body;
pub(crate) mod dual;
mod outline;
mod touch;

use super::setmath::convex::Num;
use super::table::number_text;
use super::{split_outside, unwritten, Answer, Row, Shaped};
use crate::expand::{Expander, Val};
use crate::parser::{Expr, SetE};
use crate::scene::{Arrow, Follow, Frames, InputPoint, Label, Layer, MiniSeries, Part, Role, Scene, Series, Target, Track, Write, BREAK, P3};
use body::{Found, Shape, Toward};
use touch::{around, between, dot, touch as touch_at, unit, whole, Around, Between, P};

const TURN: f64 = std::f64::consts::TAU;

// ---------------------------------------------------------------------------
// 値
// ---------------------------------------------------------------------------

/// 近似・凸でないことの知らせ。`what` は、凸でないときに何になるか
fn tell(f: &Found, what: &str) {
    if f.rough {
        crate::expand::add_note("縁の点を数値で求めた近似");
    }
    match f.convex {
        Some(false) => crate::expand::add_note(&format!("凸でないので、{what}")),
        None => crate::expand::add_note(&format!("いくつかの部分の合併や条件なので、{what}")),
        Some(true) => {}
    }
}

/// 凸かを決めていない集合を、凸包の中の点で試す（入らない点があれば凸でない。無くても、凸とは言わない）
fn settled(f: Found, set: &SetE) -> Found {
    if f.convex.is_some() {
        return f;
    }
    let Some(tests) = outline::Tests::of(set) else { return f };
    let turns = |n: usize| (0..n).filter_map(|k| touch_at(&f.shape, unit(TURN * k as f64 / n as f64))).flat_map(|t| t.ends).collect::<Vec<P>>();
    let v = turns(24);
    if v.is_empty() {
        return f;
    }
    let mid = [0, 1].map(|k| v.iter().map(|p| p[k]).sum::<f64>() / v.len() as f64);
    let size = touch::size(&f.shape).max(1e-300);
    let edges = around(&f.shape).edges;
    let mut tries: Vec<P> = vec![mid];
    for t in edges.iter().filter_map(|t| whole(&f.shape, *t, true)) {
        tries.extend([0.25, 0.5, 0.75].map(|s| [0, 1].map(|k| t.ends[0][k] + s * (t.ends[1][k] - t.ends[0][k]))));
    }
    for (i, p) in v.iter().enumerate() {
        tries.extend(v[..i].iter().step_by(5).map(|q| [0, 1].map(|k| 0.5 * (p[k] + q[k]))));
    }
    // 縁の上の点は、少し中へ寄せて見る
    let out = tries.iter().any(|p| tests.beyond([0, 1].map(|k| p[k] + 1e-4 * (mid[k] - p[k]))) > 1e-6 * size.min(1.0));
    Found { convex: if out { Some(false) } else { None }, ..f }
}

const NO_POINTS: &str = "空集合には支持関数がありません";

/// 引数の名前の集合を読む
fn argument(e: &Expr) -> Result<(Found, SetE), String> {
    let Expr::Var(name) = e else { return Err("支持関数は h_A(向き) の形で、A は集合の名前にしてください".into()) };
    let set = crate::expand::set_def(name);
    // 閉じた形にならない和 A+B でも、支持関数は足せばよい
    if set.is_none() {
        if let Some(parts) = super::setmath::added(name) {
            let mut shapes = Vec::new();
            let mut all = Found { shape: Shape::Sum(Vec::new()), convex: Some(true), rough: false, open: false };
            for s in &parts {
                let f = body::read(s)?.map(|f| settled(f, s)).ok_or(NO_POINTS)?;
                all.rough |= f.rough;
                all.open |= f.open;
                if f.convex != Some(true) {
                    all.convex = f.convex;
                }
                shapes.push(f.shape);
            }
            all.shape = Shape::Sum(shapes);
            return Ok((all, SetE::Empty));
        }
    }
    let set = set.ok_or_else(|| super::setmath::reason(name).unwrap_or_else(|| format!("集合 {name} は定義されていません")))?;
    match crate::logic::arity(&set, &crate::expand::set_def)? {
        0 => return Err(NO_POINTS.into()),
        2 => {}
        k => return Err(format!("支持関数・幅・極集合は、平面の集合だけを計算できます（この集合の点の成分は {k} 個）")),
    }
    let f = body::read(&set)?.ok_or(NO_POINTS)?;
    Ok((settled(f, &set), set))
}

/// 向き: 角か、成分 2 つのベクトル
fn toward(x: &mut Expander, e: &Expr) -> Result<Toward, String> {
    match x.val(e)? {
        Val::S(Expr::Tuple(v)) => <[Expr; 2]>::try_from(v).map(Toward::vector).map_err(|v| format!("向きのベクトルは 2 成分にしてください（{} 成分です）", v.len())),
        Val::S(e) => Ok(Toward::angle(e)),
        Val::Fn { .. } => Err("支持関数の向きは、角かベクトル (a, b) にしてください".into()),
    }
}

const NOT_YET: &str = "この集合の支持関数は、まだ計算できません";

/// `@supportof(向き,⟬A⟭)`
pub(crate) fn support(x: &mut Expander, args: &[Expr]) -> Result<Val, String> {
    let [to, set] = args else { return Err("支持関数は h_A(向き) の形で書いてください".into()) };
    let (f, _) = argument(set)?;
    let to = toward(x, to)?;
    tell(&f, "凸包の支持関数");
    body::support(&f.shape, &to).map(Val::S).ok_or_else(|| NOT_YET.into())
}

/// `@widthof(向き,⟬A⟭)` と、向きの無い `@widthof(⟬A⟭)`（いちばん狭い幅）
pub(crate) fn width(x: &mut Expander, args: &[Expr]) -> Result<Val, String> {
    let (to, set) = match args {
        [set] => (None, set),
        [to, set] => (Some(to), set),
        _ => return Err("幅は width(A, 向き) か width(A) の形で書いてください".into()),
    };
    let (f, _) = argument(set)?;
    tell(&f, "凸包の幅");
    let Some(to) = to else {
        let (w, t, same) = narrowest(&f.shape);
        if same {
            crate::expand::add_note("どの向きの幅も同じ");
        } else if w.is_finite() {
            crate::expand::add_note(&format!("いちばん狭いのは {}° の向き", number_text((t.to_degrees() * 1e6).round() / 1e6)));
        }
        return Ok(Val::S(Num::of(clean(w)).expr()));
    };
    let to = toward(x, to)?;
    let sides = [body::support(&f.shape, &to), body::support(&f.shape, &to.back())];
    let [Some(a), Some(b)] = sides else { return Err(NOT_YET.into()) };
    let sum = crate::diff::add(a, b);
    // 幅は、向きの長さによらない
    Ok(Val::S(to.length.map_or(sum.clone(), |l| crate::diff::div(sum, l))))
}

/// 丸めだけの違いの整数・1/2 刻みを、その数に
fn clean(v: f64) -> f64 {
    let r = (v * 2.0).round() / 2.0;
    if (v - r).abs() < 1e-12 * v.abs().max(1.0) { r } else { v }
}

/// いちばん狭い幅と、その向き・どの向きでも同じ幅か。どの向きにも伸びるなら ∞
fn narrowest(s: &Shape) -> (f64, f64, bool) {
    let at = |t: f64| {
        let u = unit(t);
        match (touch_at(s, u), touch_at(s, [-u[0], -u[1]])) {
            (Some(a), Some(b)) => a.h + b.h,
            _ => f64::INFINITY,
        }
    };
    // 多角形なら、いちばん狭いのは辺の法線の向き。丸い形は細かく見る
    const STEPS: usize = 720;
    let step = 0.5 * TURN / STEPS as f64;
    let mut best = (f64::INFINITY, 0.0);
    let mut put = |t: f64| {
        let w = at(t);
        if w < best.0 - 1e-13 * w.abs() {
            best = (w, t);
        }
    };
    around(s).edges.iter().map(|t| if *t >= 0.5 * TURN { t - 0.5 * TURN } else { *t }).for_each(&mut put);
    let all: Vec<f64> = (0..STEPS).map(|k| step * k as f64).collect();
    all.iter().copied().for_each(&mut put);
    if best.0.is_finite() && all.iter().all(|t| at(*t) - best.0 <= 1e-9 * best.0.abs()) {
        return (best.0, 0.0, true);
    }
    let (mut a, mut b) = (best.1 - step, best.1 + step);
    if best.0.is_finite() {
        for _ in 0..80 {
            let (p, q) = (a + (b - a) / 3.0, b - (b - a) / 3.0);
            if at(p) <= at(q) { b = q } else { a = p }
        }
        let (w, t) = (at(0.5 * (a + b)), 0.5 * (a + b));
        if w < best.0 - 1e-12 * w.abs() {
            best = (w, t);
        }
    }
    (best.0, best.1, false)
}

/// いちばん広い幅と、その両側の支持線に触れる点（凸包の幅の最大は、直径に等しい）。限りなく伸びるなら `None`
pub(super) fn widest(s: &Shape) -> Option<(f64, [P; 2])> {
    let at = |t: f64| Some((touch_at(s, unit(t))?, touch_at(s, unit(t + 0.5 * TURN))?));
    let wide = |t: f64| at(t).map(|(a, b)| a.h + b.h);
    const STEPS: usize = 720;
    let step = 0.5 * TURN / STEPS as f64;
    let all: Vec<f64> = (0..STEPS).map(|k| wide(step * k as f64)).collect::<Option<_>>()?;
    let top = all.iter().copied().fold(0.0, f64::max);
    // 山が 2 つ以上あるかもしれないので、まわりより広い向きのうち、いちばん広いものに近い向きを全部詰める
    let peaks = (0..STEPS).filter(|&k| all[k] >= all[(k + STEPS - 1) % STEPS] && all[k] >= all[(k + 1) % STEPS] && all[k] >= top * (1.0 - 1e-3));
    let mut best: Option<(f64, f64)> = None;
    for k in peaks.take(16) {
        let (mut a, mut b) = (step * (k as f64 - 1.0), step * (k as f64 + 1.0));
        for _ in 0..80 {
            let (p, q) = (a + (b - a) / 3.0, b - (b - a) / 3.0);
            if wide(p)? >= wide(q)? { b = q } else { a = p }
        }
        for t in [step * k as f64, 0.5 * (a + b)] {
            let w = wide(t)?;
            if best.is_none_or(|b| w > b.0 + 1e-13 * w) {
                best = Some((w, t));
            }
        }
    }
    let (w, t) = best?;
    let (a, b) = at(t)?;
    // 辺で触れるときは、いちばん離れた端どうし
    let far = |p: P, q: P| (p[0] - q[0]).hypot(p[1] - q[1]);
    let ends = b.ends.iter().flat_map(|p| a.ends.iter().map(|q| [*p, *q])).max_by(|x, y| far(x[0], x[1]).total_cmp(&far(y[0], y[1])))?;
    Some((w.max(far(ends[0], ends[1])), ends))
}

/// 集合 `polar(A)`（`setmath` の計算から）
pub(super) fn polar(set: &SetE) -> Result<SetE, String> {
    match crate::logic::arity(set, &crate::expand::set_def)? {
        0 | 2 => {}
        k => return Err(format!("支持関数・幅・極集合は、平面の集合だけを計算できます（この集合の点の成分は {k} 個）")),
    }
    dual::polar(set)
}

// ---------------------------------------------------------------------------
// 行の ⚙
// ---------------------------------------------------------------------------

/// 行が表す平面の集合: 定義 `A=…` なら右辺、集合の式、不等式の領域 `x^2+y^2<=1`
fn set_of(source: &str) -> Result<SetE, String> {
    const ONLY: &str = "この行は平面の集合ではありません";
    let text = source.trim();
    let text = match text.split_once('=') {
        Some((left, right)) if !left.ends_with(['<', '>']) && crate::expand::is_set_name(&unwritten(left)) => right.trim(),
        _ => text,
    };
    let plane = |s: &SetE| crate::logic::arity(s, &crate::expand::set_def).is_ok_and(|k| k == 2 || k == 0);
    if let Ok(s) = super::setmath::read(text) {
        if plane(&s) {
            return Ok(s);
        }
    }
    if text.contains(['<', '>', '≤', '≥']) && !text.contains(['⦃', '∈', '∣']) {
        let parts = split_outside(text, ',').ok_or(ONLY)?;
        let all: Vec<String> = parts.iter().map(|p| format!("({})", p.text)).collect();
        // 新しい変数の無い不等式だけ
        if let Ok(s) = super::setmath::read(&format!("⦃(x,y)∣{}⦄", all.join("∧"))) {
            return Ok(s);
        }
    }
    Err(ONLY.into())
}

/// 集合の行の絵に、⚙ で選んだ見方を重ねる（`views/mod.rs` の `row` から）
pub(super) fn decorate(row: &Row, feature: &'static str, shaped: Shaped) -> Result<(&'static str, Shaped), String> {
    let set = row.settings;
    let polar = set.text("polar").filter(|v| matches!(*v, "over" | "pane"));
    let with = set.text("with").map(str::trim).filter(|v| !v.is_empty());
    if !row.draw || !(set.on("support", false) || polar.is_some() || with.is_some()) {
        return Ok((feature, shaped));
    }
    let mut scene = Scene::default();
    match overlay(row, polar, with) {
        Ok(s) => scene = s,
        Err(e) => scene.note(e),
    }
    let own = if feature.is_empty() || matches!(shaped, Shaped::No) { "convexity" } else { feature };
    let merged = match shaped {
        Shaped::No => Shaped::Over(scene),
        Shaped::Rewrite(t) => Shaped::Recast(t, scene),
        Shaped::Over(s) => Shaped::Over(together(s, scene)),
        Shaped::Recast(t, s) => Shaped::Recast(t, together(s, scene)),
        Shaped::Scene(s) => Shaped::Scene(together(s, scene)),
        each => return Ok((feature, each)),
    };
    Ok((own, merged))
}

/// 絵 a の上に b を重ねる（コマは b のもの。層の番号をずらす）
pub(super) fn together(mut a: Scene, mut b: Scene) -> Scene {
    if let Some(f) = &mut b.frames {
        for t in &mut f.tracks {
            t.target = match t.target {
                Target::Lines(k) => Target::Lines(k + a.lines.len()),
                Target::Points(k) => Target::Points(k + a.points.len()),
                Target::Fills(k) => Target::Fills(k + a.fills.len()),
                other => other,
            };
        }
    }
    // もとの絵にコマがあれば、そちらを動かす
    if a.frames.is_some() {
        b.frames = None;
        b.graphs.iter_mut().filter(|g| g.follow == Follow::Frames).for_each(|g| g.follow = Follow::None);
    }
    a.lines.append(&mut b.lines);
    a.points.append(&mut b.points);
    a.fills.append(&mut b.fills);
    a.arrows.append(&mut b.arrows);
    a.labels.append(&mut b.labels);
    a.graphs.append(&mut b.graphs);
    a.handles.append(&mut b.handles);
    a.notes.append(&mut b.notes);
    a.frames = a.frames.or(b.frames);
    a
}

/// 絵を描く道具: 行の軸と、画面の大きさ
struct Board<'a> {
    row: &'a Row<'a>,
    /// 画面の対角線
    wide: f64,
    /// 画面の真ん中
    mid: P,
}

impl Board<'_> {
    fn at(&self, p: P) -> P3 {
        self.row.place(&p)
    }

    /// 点 p を通って d の向きの、画面を横切る線分
    fn across(&self, p: P, d: P) -> [P3; 2] {
        let s = dot([self.mid[0] - p[0], self.mid[1] - p[1]], d);
        [-2.0, 2.0].map(|k| self.at([p[0] + (s + k * self.wide) * d[0], p[1] + (s + k * self.wide) * d[1]]))
    }
}

fn read_row(row: &Row) -> Result<Found, String> {
    let set = set_of(row.source)?;
    let f = body::read(&set)?.ok_or("空集合なので、支持線も極集合の図もありません")?;
    Ok(settled(f, &set))
}

fn board<'a>(row: &'a Row<'a>) -> Board<'a> {
    let v = &row.view;
    Board { row, wide: (v[1] - v[0]).hypot(v[3] - v[2]), mid: [0.5 * (v[0] + v[1]), 0.5 * (v[2] + v[3])] }
}

fn overlay(row: &Row, polar: Option<&str>, with: Option<&str>) -> Result<Scene, String> {
    let f = read_row(row)?;
    let b = board(row);
    let mut out = Scene::default();
    if f.convex == Some(false) {
        // 凸包の輪郭
        let v = rim(&f.shape, &around(&f.shape), &b);
        out.line(Layer::new(Role::Aux, &v).named("凸包"));
        out.note("凸でないので、凸包（うすい輪郭）で見ています。触れる所は、もとの集合と同じです");
    }
    if f.rough {
        out.note("縁の点を数値で求めた近似");
    }
    if f.open {
        out.note("入らない縁があるので、触れる所が集合に入らないことがあります（h は上限）");
    }
    if row.settings.on("support", false) {
        turning(&f, &b, &mut out);
    }
    if let Some(how) = polar {
        paired(&f.shape, &b, how == "over", &mut out);
    }
    if let Some(name) = with {
        divided(&f.shape, name, &b, &mut out)?;
    }
    Ok(out)
}

/// 形の縁（限りなく伸びる所は、画面の外まで）
fn rim(s: &Shape, a: &Around, b: &Board) -> Vec<P3> {
    let mut out: Vec<P3> = Vec::new();
    let mut broken = false;
    let first = angles(a, 720);
    for (t, edge) in first.iter().chain(first.first()) {
        let Some(x) = whole(s, *t, *edge) else {
            broken = true;
            continue;
        };
        if broken && !out.is_empty() {
            out.push(BREAK);
        }
        broken = false;
        let side = [-unit(*t)[1], unit(*t)[0]];
        for k in 0..2 {
            let reach = if x.endless[k] { 2.0 * b.wide * if k == 0 { -1.0 } else { 1.0 } } else { 0.0 };
            out.push(b.at([x.ends[k][0] + reach * side[0], x.ends[k][1] + reach * side[1]]));
        }
    }
    out
}

/// 1 周の角（等分と、辺の法線ちょうどの角。2 つ目は辺の法線か）
fn angles(a: &Around, n: usize) -> Vec<(f64, bool)> {
    let step = TURN / n as f64;
    let mut v: Vec<(f64, bool)> = a.edges.iter().map(|t| (*t, true)).collect();
    // 辺の法線に重なる等分の角は、辺のほうを使う
    v.extend((0..n).map(|k| (step * k as f64, false)).filter(|(t, _)| !a.edges.iter().any(|e| (e - t).abs() < 1e-7)));
    v.sort_by(|a, b| a.0.total_cmp(&b.0));
    v
}

fn pair(p: P) -> String {
    format!("({}, {})", number_text(clean(p[0])), number_text(clean(p[1])))
}

/// 支持線を 1 周回す
fn turning(f: &Found, b: &Board, out: &mut Scene) {
    let s = &f.shape;
    let a = if f.rough { around(s).plain() } else { around(s) };
    let row = b.row;
    if row.settings.on("fan", true) {
        fans(&a, b, out);
    }
    let mut turns = angles(&a, if row.coarse { 72 } else { 360 });
    turns.push((TURN, turns.first().is_some_and(|t| t.1)));
    let (mut line, mut seg, mut foot, mut ends, mut arrows) = (Vec::new(), Vec::new(), Vec::new(), Vec::new(), Vec::new());
    let (mut times, mut texts, mut hs, mut widths) = (Vec::new(), Vec::new(), Vec::new(), Vec::new());
    let push = |to: &mut Vec<f64>, p: &[P3]| to.extend(p.iter().flatten());
    for (t, edge) in &turns {
        let u = unit(*t);
        let side = [-u[1], u[0]];
        let x = whole(s, *t, *edge).map(|x| {
            // 数値で求めた縁: 辺と決まらなかった向きで、刻みの 1 つが触れているだけなら、その真ん中の点
            let m = x.middle();
            let step = x.endless == [false, false] && (x.ends[0][0] - x.ends[1][0]).hypot(x.ends[0][1] - x.ends[1][1]) < 0.05 * touch::size(s);
            if f.rough && !*edge && step { touch::Touch { ends: [m, m], ..x } } else { x }
        });
        let turn = number_text((t.to_degrees() * 1e6).round() / 1e6);
        times.push(t.to_degrees());
        hs.push(x.map_or(f64::NAN, |x| clean(x.h)));
        widths.push(match (x, touch_at(s, [-u[0], -u[1]])) {
            (Some(x), Some(y)) => clean(x.h + y.h),
            _ => f64::NAN,
        });
        let Some(x) = x else {
            // 支持線の無い向き: 全部を見えない所へ
            push(&mut line, &[BREAK; 2]);
            push(&mut seg, &[BREAK; 2]);
            push(&mut foot, &[BREAK; 2]);
            push(&mut ends, &[BREAK; 2]);
            push(&mut arrows, &[BREAK; 2]);
            texts.push(format!("向き {turn}°: 限りなく伸びているので、支持線が無い（h = ∞）"));
            continue;
        };
        let reach = [0, 1].map(|k| if x.endless[k] { 2.0 * b.wide * [-1.0, 1.0][k] } else { 0.0 });
        let far = [0, 1].map(|k| [x.ends[k][0] + reach[k] * side[0], x.ends[k][1] + reach[k] * side[1]]);
        let mid = x.middle();
        push(&mut line, &b.across(mid, side));
        push(&mut seg, &far.map(|p| b.at(p)));
        push(&mut foot, &[b.at([0.0, 0.0]), b.at([x.h * u[0], x.h * u[1]])]);
        push(&mut ends, &x.ends.map(|p| b.at(p)));
        push(&mut arrows, &[b.at(mid), b.at([mid[0] + 0.12 * b.wide * u[0], mid[1] + 0.12 * b.wide * u[1]])]);
        let on = if x.is_point() {
            format!("触れる点 {}", pair(x.ends[0]))
        } else if x.endless == [false, false] {
            format!("辺の全体 {} – {} に触れる", pair(x.ends[0]), pair(x.ends[1]))
        } else {
            "限りなく続く縁の全体に触れる".into()
        };
        texts.push(format!("向き {turn}°: h = {}、{on}", number_text(clean(x.h))));
    }
    // 初めの絵は 45°（支持線の無い向きなら、ある向き）
    let near = |t: f64| (0..times.len()).filter(|k| hs[*k].is_finite()).min_by(|a, b| (times[*a] - t).abs().total_cmp(&(times[*b] - t).abs())).unwrap_or(0);
    let at = near(45.0);
    let layer = |data: &[f64], role: Role| Layer { role, points: data[6 * at..6 * at + 6].to_vec(), ..Default::default() };
    let line_at = out.line(layer(&line, Role::Result).named("支持線"));
    let seg_at = out.line(layer(&seg, Role::Result));
    let foot_at = out.line(layer(&foot, Role::Aux).named("原点からの長さ h"));
    let ends_at = out.point(layer(&ends, Role::Result));
    let first = |k: usize| [arrows[6 * at + 3 * k], arrows[6 * at + 3 * k + 1], arrows[6 * at + 3 * k + 2]];
    out.arrows.push(Arrow { role: Role::Result, tone: 0, from: first(0), to: first(1), tag: String::new() });
    let track = |target, data| Track { target, part: Part::All, data };
    out.frames = Some(Frames {
        name: "向き（度）".into(),
        times: times.clone(),
        at,
        tracks: vec![
            track(Target::Lines(line_at), line),
            track(Target::Lines(seg_at), seg),
            track(Target::Lines(foot_at), foot),
            track(Target::Points(ends_at), ends),
            track(Target::Arrows, arrows),
        ],
        texts,
    });
    out.graphs.push(MiniSeries {
        title: "向きごとの支持関数 h と幅".into(),
        xs: times,
        series: vec![Series { name: "h".into(), ys: hs }, Series { name: "幅".into(), ys: widths }],
        follow: Follow::Frames,
        ..Default::default()
    });
}

/// 角の法線の扇（法錐）
fn fans(a: &Around, b: &Board, out: &mut Scene) {
    let r = 0.05 * b.wide;
    let (mut fill, mut rim) = (Vec::new(), Vec::new());
    for c in &a.corners {
        let n = ((c.to - c.from) / 0.05).ceil().max(1.0) as usize;
        let to = |k: usize| {
            let t = c.from + (c.to - c.from) * k as f64 / n as f64;
            b.at([c.at[0] + r * t.cos(), c.at[1] + r * t.sin()])
        };
        for k in 0..n {
            fill.extend([b.at(c.at), to(k), to(k + 1)]);
        }
        if c.to - c.from < TURN - 1e-9 {
            rim.extend([to(0), b.at(c.at), to(n), BREAK]);
        }
    }
    if !fill.is_empty() {
        out.fill(Layer::new(Role::Aux, &fill).tone(2).named("角の法線の扇"));
        out.line(Layer::new(Role::Aux, &rim).tone(2));
    }
}

/// 極集合の縁を、原点から向きごとの長さ $1/h$ で（伸びる所は `most` まで）
fn dual_rim(s: &Shape, most: f64) -> Vec<P> {
    let h = |t: f64| touch_at(s, unit(t)).map_or(f64::INFINITY, |x| x.h);
    let over = |t: f64| h(t) * most <= 1.0;
    let v = angles(&around(s), 720);
    let mut all: Vec<f64> = Vec::new();
    for k in 0..v.len() {
        let (a, b) = (v[k].0, if k + 1 < v.len() { v[k + 1].0 } else { v[0].0 + TURN });
        all.push(a);
        // 画面の外へ出る所・長さが 0 に落ちる所は、変わり目をはさむ
        let ends = |t: f64| h(t).is_infinite();
        for test in [&over as &dyn Fn(f64) -> bool, &ends] {
            if test(a) != test(b) {
                let (mut lo, mut hi) = (a, b);
                for _ in 0..50 {
                    let mid = 0.5 * (lo + hi);
                    if test(mid) == test(a) { lo = mid } else { hi = mid }
                }
                all.extend([lo, hi]);
            }
        }
    }
    all.sort_by(f64::total_cmp);
    all.iter()
        .map(|t| {
            let (u, h) = (unit(*t), h(*t));
            let r = if h * most <= 1.0 { most } else { 1.0 / h };
            [r * u[0], r * u[1]]
        })
        .collect()
}

/// 点 a がつかめる所（⚙ の `px`・`py`。初めは縁の上の点）
fn grabbed(s: &Shape, row: &Row) -> P {
    let first = [30.0f64, 120.0, 210.0, 300.0].iter().find_map(|t| touch_at(s, unit(t.to_radians()))).map_or([1.0, 0.0], |x| x.middle());
    [row.settings.number("px", first[0]), row.settings.number("py", first[1])]
}

/// 直線 $a\cdot y=1$ と極集合の関わり
fn relation(a: P, rim: &[P]) -> &'static str {
    let top = rim.iter().map(|p| dot(a, *p)).fold(0.0, f64::max);
    if a == [0.0, 0.0] {
        "点 a が原点なので、直線はありません"
    } else if top < 1.0 - 1e-4 {
        "点 a が集合（と原点の凸包）の中にあるので、直線は極集合に届きません"
    } else if top <= 1.0 + 1e-4 {
        "点 a が縁の上にあるので、直線は極集合に触れます"
    } else {
        "点 a が外にあるので、直線は極集合を切ります"
    }
}

/// 原点との位置で変わる、極集合の形の説明
fn dual_note(s: &Shape) -> String {
    let steps = (0..720).map(|k| touch_at(s, unit(TURN * f64::from(k) / 720.0)).map_or(f64::INFINITY, |x| x.h));
    let least = steps.fold(f64::INFINITY, f64::min).min(around(s).edges.iter().filter_map(|t| touch_at(s, unit(*t))).map(|x| x.h).fold(f64::INFINITY, f64::min));
    let near = 1e-9 * touch::size(s).max(1e-300);
    if least > near {
        "原点が中にあるので、極集合は有界です。もう一度極集合を取ると、もとの凸包（閉じたもの）に戻ります".into()
    } else if least >= -near {
        "原点が縁の上にあるので、極集合は限りなく伸びます".into()
    } else {
        "原点が外にあるので、極集合は限りなく伸びます。もう一度極集合を取ると、もとの集合と原点の凸包になります".into()
    }
}

fn dual_layers(s: &Shape, most: f64, place: &dyn Fn(P) -> P3, out: &mut Scene) -> Vec<P> {
    let v = dual_rim(s, most);
    let fill: Vec<P3> = (0..v.len()).flat_map(|k| [[0.0, 0.0], v[k], v[(k + 1) % v.len()]]).map(place).collect();
    out.fill(Layer::new(Role::Aux, &fill).tone(3).named("極集合"));
    let mut line: Vec<P3> = Vec::new();
    for k in 0..v.len() {
        let (p, q) = (v[k], v[(k + 1) % v.len()]);
        // 画面の外の円弧は、縁ではない
        let outside = |p: P| p[0].hypot(p[1]) >= most * (1.0 - 1e-9);
        if outside(p) && outside(q) {
            line.push(BREAK);
        } else {
            line.extend([place(p), place(q), BREAK]);
        }
    }
    out.line(Layer::new(Role::Main, &line).tone(3));
    out.point(Layer::new(Role::Aux, &[place([0.0, 0.0])]));
    v
}

/// 極集合と、つかんだ点に対応する直線
fn paired(s: &Shape, b: &Board, over: bool, out: &mut Scene) {
    let a = grabbed(s, b.row);
    let most = 4.0 * (b.wide + b.mid[0].hypot(b.mid[1]));
    let place = |p: P| b.at(p);
    let rim = if over { dual_layers(s, most, &place, out) } else { dual_rim(s, 1e9) };
    if over {
        out.line(Layer::new(Role::Result, &dual_line(a, b)).named("a に対応する直線"));
    }
    out.handles.push(InputPoint { at: b.at(a), write: [Write::Setting("px".into()), Write::Setting("py".into()), Write::None], within: None });
    out.point(Layer::new(Role::Result, &[b.at(a)]));
    out.labels.push(Label { at: b.at(a), text: "a".into(), role: Role::Result });
    out.note(format!("{}（点 a = {} をつかんで動かせます）", relation(a, &rim), pair(a)));
    out.note(dual_note(s));
}

fn dual_line(a: P, b: &Board) -> Vec<P3> {
    let r = dot(a, a);
    if r == 0.0 {
        return vec![BREAK; 2];
    }
    let len = r.sqrt();
    b.across([a[0] / r, a[1] / r], [-a[1] / len, a[0] / len]).to_vec()
}

/// 直線 $u\cdot p=c$ の文（いちばん大きい係数を 1 に）
fn line_text(u: P, c: f64) -> String {
    let k = if u[0].abs() >= u[1].abs() { u[0] } else { u[1] };
    let mut text = String::new();
    for (v, name) in [(clean(u[0] / k), "x"), (clean(u[1] / k), "y")] {
        if v.abs() < 1e-12 {
            continue;
        }
        let size = if (v.abs() - 1.0).abs() < 1e-12 { String::new() } else { number_text(v.abs()) };
        text += &match (text.is_empty(), v < 0.0) {
            (true, false) => format!("{size}{name}"),
            (true, true) => format!("−{size}{name}"),
            (false, neg) => format!(" {} {size}{name}", if neg { "−" } else { "+" }),
        };
    }
    format!("{text} = {}", number_text(clean(c / k)))
}

/// もう 1 つの集合との、いちばん近い 2 点と分ける直線
fn divided(s: &Shape, name: &str, b: &Board, out: &mut Scene) -> Result<(), String> {
    let name = unwritten(name);
    let set = crate::expand::set_def(&name).ok_or_else(|| super::setmath::reason(&name).unwrap_or_else(|| format!("分ける相手の集合 {name} がありません")))?;
    if !crate::logic::arity(&set, &crate::expand::set_def).is_ok_and(|k| k == 2) {
        return Err(format!("分ける相手の {name} は、空でない平面の集合にしてください"));
    }
    let other = settled(body::read(&set)?.ok_or_else(|| format!("{name} は空集合なので、分ける直線は決まりません"))?, &set);
    if other.convex == Some(false) {
        out.line(Layer::new(Role::Aux, &rim(&other.shape, &around(&other.shape), b)));
        out.note(format!("{name} は凸でないので、凸包で見ています"));
    }
    if other.rough {
        out.note(format!("{name} は、縁の点を数値で求めた近似"));
    }
    match between(s, &other.shape) {
        Between::Overlap => out.note(format!("{name} と（凸包どうしが）重なるので、1 本の直線では分けられません")),
        Between::Touching { at, u } => {
            out.line(Layer::new(Role::Result, &b.across(at, [-u[1], u[0]])).named("分ける直線"));
            out.point(Layer::new(Role::Result, &[b.at(at)]));
            out.note(format!("{name} と {} で触れています（距離 0）。分ける直線 {} は、どちらの支持線でもあります", pair(at), line_text(u, dot(u, at))));
        }
        Between::Apart { a: p, b: q, u, d, single } => {
            let side = [-u[1], u[0]];
            let mid = [0.5 * (p[0] + q[0]), 0.5 * (p[1] + q[1])];
            out.line(Layer::new(Role::Result, &b.across(mid, side)).named("分ける直線"));
            let edges: Vec<P3> = [p, q].iter().flat_map(|p| b.across(*p, side).into_iter().chain([BREAK])).collect();
            out.line(Layer::new(Role::Aux, &edges).named("両側の支持線"));
            out.line(Layer::new(Role::Main, &[b.at(p), b.at(q)]).tone(1).named("いちばん近い 2 点"));
            out.point(Layer::new(Role::Main, &[b.at(p), b.at(q)]).tone(1));
            out.note(format!("{name} とのいちばん近い 2 点は {} と {}、距離 {}{}", pair(p), pair(q), number_text(clean(d)), if single { "" } else { "（平行な縁どうしなので、同じ距離の組がほかにもあります）" }));
            out.note(format!("真ん中で分ける直線は {}。両側のすき間がいちばん広くなる分け方です", line_text(u, dot(u, mid))));
        }
    }
    Ok(())
}

// ---------------------------------------------------------------------------
// 数だけの頼み（画面の `askView('convexity', …)`）
// ---------------------------------------------------------------------------

/// `names`: 分ける相手に選べる集合の名前。`dual`: 小窓に描く極集合・点 a の直線（[`Scene`]。範囲は `at` の札でなく `keep` の `half`）
pub fn answer(row: &Row, args: &str) -> Result<Answer, String> {
    let _origin = crate::origin::Scope::enter([0.0; 3]);
    match args {
        "names" => {
            let own = row.source.split_once('=').map(|(l, _)| unwritten(l)).unwrap_or_else(|| unwritten(row.source));
            let fits = |n: &String| {
                *n != own && crate::expand::is_set_name(n) && crate::expand::set_def(n).is_some_and(|s| crate::logic::arity(&s, &crate::expand::set_def).is_ok_and(|k| k == 2))
            };
            let mut names: Vec<String> = Vec::new();
            for l in crate::expand::current_defs().views.lines().iter().filter_map(|l| l.split_once('=')) {
                let n = unwritten(l.0);
                if !names.contains(&n) && fits(&n) {
                    names.push(n);
                }
            }
            let list: Vec<String> = names.iter().map(|n| crate::scene::text(n)).collect();
            Ok(Answer { head: format!("{{\"names\":[{}]}}", list.join(",")), data: Vec::new() })
        }
        "dual" => {
            let f = read_row(row)?;
            let a = grabbed(&f.shape, row);
            // 有界なら全体が、伸びるなら原点のまわりが入る正方形
            let v = dual_rim(&f.shape, 1e9);
            let reach = |p: &P| p[0].abs().max(p[1].abs());
            let mut sizes: Vec<f64> = v.iter().map(reach).filter(|r| *r < 1e8 && *r > 0.0).collect();
            sizes.sort_by(f64::total_cmp);
            let bounded = v.iter().all(|p| reach(p) < 1e8);
            let half = 1.2 * if bounded { sizes.last().copied().unwrap_or(1.0) } else { 2.0 * sizes.first().copied().unwrap_or(1.0) };
            let board = Board { row: &Row { source: row.source, params: row.params, space: row.space, view: row.view, flat: true, coarse: false, draw: true, settings: row.settings }, wide: 2.0 * std::f64::consts::SQRT_2 * half, mid: [0.0, 0.0] };
            let plain = |p: P| [p[0], p[1], 0.0];
            let mut out = Scene::default();
            dual_layers(&f.shape, 4.0 * half, &plain, &mut out);
            out.line(Layer::new(Role::Result, &dual_line(a, &board)));
            out.keep.push(("half".into(), format!("{half}")));
            out.check()?;
            let p = out.pack(false);
            Ok(Answer { head: p.head, data: p.data })
        }
        _ => Err("内部エラー: 凸な集合の頼みの形が合っていません".into()),
    }
}
