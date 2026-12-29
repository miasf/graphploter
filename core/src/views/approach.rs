//! 自分で決めた経路に沿った極限（issue 127）。2・3 変数の極限の行 $\lim_{(x,y)\to(a,b)}f$ の ⚙「自分の経路」に書いた経路ごとに、
//! 1 変数の極限を求めて並べ、図に線と動く点を重ねる。行の判定（決まった 72 本と円の上の差。`multilimit.rs`）は変えない。
//!
//! 経路の書き方: $(p(t),q(t))$（$t\to0$ で点に近づくもの）か、$y=x^2$・$x=y^3$（右辺は左辺でない変数の式）。
//!
//! 値は 2 つの道で求める: 式のまま代入した 1 変数の極限（厳密値）と、高い精度で計算した標本の判定（決まった経路と同じ
//! [`judge_path`]）。両方出て食い違えば「決められません」。倍精度の点 $(1+t,2+t^2)$ は $t$ が小さいと丸められて別の経路の上に乗るので、
//! 点が原点でないときは倍精度の標本を使わない。
//!
//! 違う値の経路が 2 本あれば「極限なし」、全部同じでも「ある」とは言わない。⚙ の鍵は `paths`（経路の文を `;;` で区切る）

mod contours;

use super::{convexity::together, Row, Shaped};
use crate::eval::Program;
use crate::exact::{ball, latex, num::Rat, term::Term, with_work_limit};
use crate::expand::{MultiLine, MultiPanel};
use crate::limit::{number_text, STEPS};
use crate::multilimit::{judge_path, num, radius, same, PathState};
use crate::parser::{parse_system_with, BinOp, Expr, Rel, MLIM};
use crate::scene::{Follow, Frames, Label, Layer, MiniSeries, Part, Role, Scene, Series, Target, Track, BREAK, P3};

/// 経路の媒介変数（入力の名前とぶつからない）
const T: &str = "#path";
/// 片側の厳密値・標本に使う仕事の量
const WORK: u64 = 400_000;
/// ▶ のコマの数と、線の片側の標本の数
const FRAMES: usize = 48;
const SIDE: usize = 160;

pub(super) fn wanted(row: &Row) -> bool {
    row.draw && row.settings.text("paths").is_some_and(|t| !t.replace(";;", "").trim().is_empty())
}

/// 今読んでいる行に、自分の経路を描いたか（描いた行では、決まった経路の線を描かない）
pub(crate) fn drawn() -> bool {
    super::CONTEXT.with(|c| c.borrow().as_ref().and_then(|c| c.over.as_ref()).is_some_and(|s| s.lines.iter().any(|l| l.name.starts_with("経路 "))))
}

/// 行の形 `shaped` に経路を重ねる。使えない行・読めない経路は、わけを注に書く
pub(super) fn attach(row: &Row, shaped: Shaped) -> Shaped {
    let Some((var, args, body)) = asked(row) else { return shaped };
    let scene = scene(row, &var, &args, &body).unwrap_or_else(|e| {
        let mut s = Scene::default();
        s.note(format!("自分の経路: {e}"));
        s
    });
    match shaped {
        Shaped::No => Shaped::Over(scene),
        Shaped::Over(s) => Shaped::Over(together(s, scene)),
        other => other,
    }
}

/// 行の全体が多変数の極限なら、その中身
fn asked(row: &Row) -> Option<(String, Vec<Expr>, Expr)> {
    let chains = parse_system_with(row.source, &crate::expand::names()).ok()?;
    let [chain] = chains.as_slice() else { return None };
    match (chain.exprs.as_slice(), chain.rels.as_slice()) {
        ([Expr::Binder { op, var, args, body }], []) if op == MLIM => Some((var.clone(), args.clone(), (**body).clone())),
        _ => None,
    }
}

/// 経路の片側（`side` = ±1。$t\to0^\pm$）の結果
#[derive(Debug, Clone)]
struct Along {
    side: f64,
    state: PathState,
    /// 厳密値（LaTeX）
    exact: Option<String>,
}

/// 読める長さの厳密値か（スライダーの半端な値を入れると、分子・分母が何十桁にもなる。その間は近似値で書く）
fn short(tex: &str) -> bool {
    tex.split(|c: char| !c.is_ascii_digit()).all(|digits| digits.len() <= 8)
}

impl Along {
    /// 値の文（注の中。数式は `$…$`）
    fn told(&self) -> String {
        match (&self.exact, self.state) {
            (Some(t), _) if short(t) => format!("${t}$"),
            (_, PathState::Value(v)) if v.is_finite() => format!("≈ {}", num(v)),
            (_, PathState::Value(v)) => if v > 0.0 { "+∞ に発散" } else { "−∞ に発散" }.into(),
            (_, PathState::Oscillates) => "振動（値なし）".into(),
            (_, PathState::Undefined) => "定義されません".into(),
            (_, PathState::Unknown) => "決められません".into(),
        }
    }

    fn known(&self) -> bool {
        matches!(self.state, PathState::Value(_) | PathState::Oscillates)
    }
}

/// 読んだ経路 1 本
struct Path {
    /// 画面に出す名前（「経路 1」）と、色の番号
    name: String,
    tone: u8,
    /// 点の成分（変数は [`T`]）
    programs: Vec<Program>,
    along: Vec<Along>,
}

impl Path {
    fn point(&self, t: f64) -> Vec<f64> {
        self.programs.iter().map(|p| run(p, &[t])).collect()
    }

    /// 絵と動く点に使う側（値の出た側。無ければ初めの側）
    fn side(&self) -> f64 {
        self.along.iter().find(|a| a.known()).or(self.along.first()).map_or(1.0, |a| a.side)
    }

    /// 注の文: 両側が同じなら 1 つにまとめる
    fn told(&self) -> String {
        match self.along.as_slice() {
            [a, b] if a.told() != b.told() => format!("t → 0⁺ で {}、t → 0⁻ で {}", a.told(), b.told()),
            [a, ..] => a.told(),
            [] => String::new(),
        }
    }
}

fn run(p: &Program, x: &[f64]) -> f64 {
    let cols: Vec<[f64; 1]> = x.iter().map(|v| [*v]).collect();
    let refs: Vec<&[f64]> = cols.iter().map(|c| c.as_slice()).collect();
    let mut out = [num_complex::Complex64::default()];
    p.eval_batch(&refs, &mut out);
    crate::limit::real_sample(out[0])
}

/// 経路の文を読む（成分の式。変数は [`T`]）
fn read(row: &Row, text: &str, vars: &[String], point: &[f64]) -> Result<Vec<Expr>, String> {
    let how = || match vars {
        [x, y] => format!("(t, t²) のような t の式の組か、{y} = {x}² の形で書いてください"),
        _ => "(t, t², 0) のような、成分が 3 つの t の式の組で書いてください".into(),
    };
    let chains = parse_system_with(text, &crate::expand::names()).map_err(|e| format!("式を読めません（{e}）"))?;
    let [chain] = chains.as_slice() else { return Err(how()) };
    let comps = match (chain.exprs.as_slice(), chain.rels.as_slice()) {
        ([e], []) => {
            let e = e.substitute(&|n| (n == "t").then(|| Expr::Var(T.into())));
            crate::expand::isolated(|| row.expanded(&e))?
        }
        ([Expr::Var(v), e], [Rel::Eq]) if vars.len() == 2 && vars.contains(v) => {
            let k = usize::from(vars[1] == *v);
            let other = 1 - k;
            if e.uses_var(v) {
                return Err(format!("{v} = … の右辺には、{} だけを使ってください", vars[other]));
            }
            // もう 1 つの変数は、点からのずれを t にする
            let shift = || Box::new(Expr::Var(T.into()));
            let moved = if point[other] == 0.0 { *shift() } else { Expr::Bin(BinOp::Add, Box::new(Expr::Num(point[other])), shift()) };
            let right = e.substitute(&|n| (n == vars[other]).then(|| moved.clone()));
            let right = crate::expand::isolated(|| row.expanded(&right))?;
            let [right] = right.as_slice() else { return Err(how()) };
            let mut both = vec![moved.clone(), moved];
            both[k] = right.clone();
            both
        }
        _ => return Err(how()),
    };
    if comps.len() != vars.len() {
        return Err(how());
    }
    let mut free = Vec::new();
    comps.iter().for_each(|c| c.collect_vars(&mut free));
    if let Some(v) = free.iter().find(|v| *v != T && !row.params.contains_key(*v)) {
        return Err(format!("経路に文字 {v} は使えません。{}", how()));
    }
    Ok(comps)
}

/// 片側の標本の位置（深さの順に 2 列。`multilimit.rs` の経路と同じ）
fn depths(at: &[f64], side: f64) -> [Vec<f64>; 2] {
    [1.0, 1.5].map(|scale| (0..STEPS).map(|k| side * radius(at) * scale * 0.5f64.powi(k as i32)).collect())
}

/// 式の項（[`T`] は文字のまま）
fn term(e: &Expr, row: &Row) -> Option<Term> {
    let defs = crate::expand::current_defs();
    with_work_limit(WORK, || crate::exact::convert::Converter::new(&defs, row.params).term_with(vec![(T.into(), Term::Sym(T.into()))], e).ok()).0
}

/// 高い精度の標本（決まらない・実数でない所は NaN）
fn sample(t: &Term, s: f64) -> f64 {
    let Ok(at) = Rat::try_from(s) else { return f64::NAN };
    for prec in [96usize, 256, 1024] {
        let Ok(b) = ball::with_values(vec![(T.into(), ball::Ball::rat(&at, prec))], || ball::eval(t, prec)) else { continue };
        if b.rad.is_zero() || b.rel_log2() <= -44.0 {
            let (re, im) = b.to_f64();
            return if im == 0.0 || im.abs() <= 1e-14 * re.abs() { re } else { f64::NAN };
        }
        // 0 と区別できないほど小さい
        if b.abs_upper().to_f64() < 1e-250 {
            return 0.0;
        }
    }
    f64::NAN
}

/// 経路 `at` の片側の極限
fn along(row: &Row, panel: &MultiPanel, at: &[Expr], side: f64) -> Along {
    let point = &panel.report.point;
    let inner = panel.expr.substitute(&|n| panel.locals.iter().position(|l| l == n).map(|k| at[k].clone()));
    let line = Expr::Binder { op: "lim".into(), var: T.into(), args: vec![Expr::Num(0.0), Expr::Num(side)], body: Box::new(inner.clone()) };
    let exact = with_work_limit(WORK, || {
        let defs = crate::expand::current_defs();
        crate::exact::convert::Converter::new(&defs, row.params).term(&line).ok()
    })
    .0;
    let ts = depths(point, side);
    let list: [Vec<f64>; 2] = match term(&inner, row) {
        Some(t) => [0, 1].map(|c| with_work_limit(WORK, || ts[c].iter().map(|s| sample(&t, *s)).collect()).0),
        // 厳密値の道に無い関数: 点が原点なら、倍精度のまま近づける
        None if point.iter().all(|p| *p == 0.0) => match row.compile(&inner, &[T]) {
            Ok(p) => [0, 1].map(|c| ts[c].iter().map(|s| run(&p, &[*s])).collect()),
            Err(_) => return Along { side, state: PathState::Unknown, exact: None },
        },
        None => return Along { side, state: PathState::Unknown, exact: None },
    };
    let state = judge_path(&list[0], &list[1]).state;
    let found = exact.and_then(|t| {
        let (re, im) = ball::value(&t, 64).ok()?.to_f64();
        (im == 0.0 && re.is_finite()).then_some((t, re))
    });
    match (found, state) {
        (None, _) | (_, PathState::Undefined) => Along { side, state, exact: None },
        // 食い違えば、どちらも出さない
        (Some((_, v)), PathState::Value(w)) if !same(v, w) => Along { side, state: PathState::Unknown, exact: None },
        (Some((t, v)), _) => Along { side, state: PathState::Value(v), exact: Some(latex::to_latex(&t, &latex::Style::default())) },
    }
}

/// 片側の成分が点に近づくか（近づかなければ、わけ）
fn arrives(programs: &[Program], point: &[f64], side: f64) -> Result<(), String> {
    let ts = depths(point, side);
    let ends: Vec<PathState> = programs
        .iter()
        .map(|p| {
            let list = [0, 1].map(|c| ts[c].iter().map(|s| run(p, &[*s])).collect::<Vec<_>>());
            judge_path(&list[0], &list[1]).state
        })
        .collect();
    let near = |s: &PathState, a: f64| matches!(s, PathState::Value(v) if (v - a).abs() <= 1e-9 * (1.0 + a.abs()));
    if ends.iter().zip(point).all(|(s, a)| near(s, *a)) {
        return Ok(());
    }
    let told: Option<Vec<String>> = ends.iter().map(|s| if let PathState::Value(v) = s { Some(num(*v)) } else { None }).collect();
    let at = point.iter().map(|v| num(*v)).collect::<Vec<_>>().join(", ");
    Err(match told {
        Some(t) => format!("t → 0 で ({}) に近づき、({at}) へ行きません", t.join(", ")),
        None => format!("t → 0 で ({at}) に近づきません"),
    })
}

fn path(row: &Row, text: &str, k: usize, panel: &MultiPanel) -> Result<Path, String> {
    let point = &panel.report.point;
    let at = read(row, text, &panel.report.vars, point)?;
    let programs = at.iter().map(|c| row.compile(c, &[T])).collect::<Result<Vec<_>, _>>()?;
    let sides: Vec<f64> = match [1.0, -1.0].map(|s| arrives(&programs, point, s)) {
        [Err(why), Err(_)] => return Err(why),
        [a, b] => [(1.0, a), (-1.0, b)].into_iter().filter(|(_, r)| r.is_ok()).map(|(s, _)| s).collect(),
    };
    let still = |t: f64| programs.iter().zip(point.iter()).all(|(p, a)| run(p, &[t]) == *a);
    if [0.25, 0.125, 0.1, -0.25, -0.125, -0.1].into_iter().all(still) {
        return Err("点から動きません".into());
    }
    let along = sides.into_iter().map(|s| along(row, panel, &at, s)).collect();
    Ok(Path { name: format!("経路 {}", k + 1), tone: 0, programs, along })
}

/// 2 つの値が、違うと言えるか
fn differ(a: &Along, b: &Along) -> bool {
    matches!((a.state, b.state), (PathState::Value(v), PathState::Value(w)) if !same(v, w))
}

/// 全部の経路から言えること
fn verdict(paths: &[Path]) -> String {
    let all: Vec<(&Path, &Along)> = paths.iter().flat_map(|p| p.along.iter().map(move |a| (p, a))).filter(|(_, a)| a.known()).collect();
    let place = |p: &Path, a: &Along| {
        let side = if a.side > 0.0 { "（t → 0⁺）" } else { "（t → 0⁻）" };
        format!("{}{}", p.name, if p.along.iter().any(|b| differ(a, b)) { side } else { "" })
    };
    if let Some((p, _)) = all.iter().find(|(_, a)| a.state == PathState::Oscillates) {
        return format!("極限なし: {} に沿うと、値が 1 つに決まらず振動します（数値で見た答え）", p.name);
    }
    for (k, (p, a)) in all.iter().enumerate() {
        if let Some((q, b)) = all[k + 1..].iter().find(|(_, b)| differ(a, b)) {
            let how = if a.exact.is_some() && b.exact.is_some() { "式の計算で確かめました" } else { "数値で見た答え" };
            return format!("極限なし: 近づき方で値が違います。{} では {}、{} では {}（{how}）", place(p, a), a.told(), place(q, b), b.told());
        }
    }
    match all.first() {
        None => "どの経路でも値が決まらないので、比べられません".into(),
        Some((_, a)) => format!("置いた経路 {} 本では、値の出た所はどれも {}。ほかの近づき方で違うかもしれないので、「極限がある」とはまだ言えません", paths.len(), a.told()),
    }
}

fn scene(row: &Row, var: &str, args: &[Expr], body: &Expr) -> Result<Scene, String> {
    let line = crate::expand::isolated(|| crate::expand::multi_limit_line(var, args, body, row.params))?;
    let MultiLine::Panel(panel) = line else { return Err("近づく先と中身が、数とスライダーだけの極限で使えます".into()) };
    let mut s = Scene::default();
    let mut paths = Vec::new();
    for (k, text) in row.settings.text("paths").unwrap_or("").split(";;").map(str::trim).enumerate() {
        if text.is_empty() {
            continue;
        }
        match crate::expand::without_param(T, || path(row, text, k, &panel)) {
            Ok(mut p) => {
                // 0 番は行の色（面の縁と同じ）なので、1 番から
                p.tone = paths.len() as u8 + 1;
                s.note(format!("{}: {}", p.name, p.told()));
                paths.push(p);
            }
            Err(e) => s.note(format!("経路 {}: {e}", k + 1)),
        }
    }
    if !paths.is_empty() {
        s.notes.insert(0, verdict(&paths));
        picture(row, &mut s, &paths, &panel.body, &panel.report.point);
    }
    Ok(s)
}

/// 線・点・▶・経路に沿った値のグラフ
fn picture(row: &Row, s: &mut Scene, paths: &[Path], f: &Program, point: &[f64]) {
    let v = row.view;
    let lift = point.len() == 2 && !row.flat;
    let axes = if row.flat { 2 } else { 3 };
    // 媒介変数の幅は、表示範囲の半分まで（画面の横を出たら、そこで切る）
    let wide = 0.5 * (v[1] - v[0]).min(v[3] - v[2]);
    let spot = |p: &Path, t: f64| -> (P3, f64) {
        let mut q = p.point(t);
        let value = run(f, &q);
        if lift {
            q.push(value);
        }
        (row.place(&q), value)
    };
    let within = |p: &P3, n: usize| (0..n).all(|i| p[i].is_finite() && (v[2 * i]..=v[2 * i + 1]).contains(&p[i]));
    if row.flat {
        if let [a, b] = point {
            contours::draw(row, s, f, [*a, *b]);
        }
    }
    let mut far = 0.0f64;
    for p in paths {
        let mut line = Vec::new();
        let mut seen_at: Vec<P3> = Vec::new();
        for a in &p.along {
            for j in 0..=SIDE {
                // 点の近くを細かく
                let t = wide * ((j as f64 + 0.02) / SIDE as f64).powi(2);
                let (q, _) = spot(p, a.side * t);
                if q[0].is_finite() && q[1].is_finite() && !within(&q, 2) {
                    break;
                }
                far = far.max(t);
                let seen = within(&q, axes);
                line.push(if seen { q } else { BREAK });
                if seen && a.side == p.side() {
                    seen_at.push(q);
                }
            }
            line.push(BREAK);
        }
        s.line(Layer::new(Role::Result, &line).tone(p.tone).named(&p.name));
        // 札は、道ごとに少しずつ違う所に（同じ角へ出ていく道でも重ならないように）
        let share = [0.92, 0.74, 0.83, 0.65][(p.tone as usize - 1) % 4];
        if let Some(at) = seen_at.get((seen_at.len() as f64 * share) as usize).copied() {
            s.labels.push(Label { at, text: p.name.clone(), role: Role::Result });
        }
    }
    // 経路の行き先（3D は値の高さ）
    let mut ends: Vec<P3> = Vec::new();
    for a in paths.iter().flat_map(|p| &p.along) {
        if let PathState::Value(w) = a.state {
            let q = if lift { row.place(&[point[0], point[1], w]) } else { row.place(point) };
            if within(&q, axes) && !ends.iter().any(|e| (0..3).all(|i| (e[i] - q[i]).abs() < 1e-9)) {
                ends.push(q);
            }
        }
    }
    if !ends.is_empty() {
        s.point(Layer::new(Role::Open, &ends).named(if lift { "経路に沿った極限値" } else { "近づく先" }));
    }
    if far == 0.0 {
        return;
    }
    // ▶: どの経路の点も、同じ t で近づく
    let times: Vec<f64> = (0..FRAMES).map(|k| far * (1.0 - k as f64 / FRAMES as f64).powi(2)).collect();
    let mut tracks = Vec::new();
    let mut texts = vec![Vec::new(); FRAMES];
    for p in paths {
        let spots: Vec<(P3, f64)> = times.iter().map(|t| spot(p, p.side() * t)).map(|(q, w)| (if within(&q, axes) { q } else { BREAK }, w)).collect();
        let layer = s.point(Layer::new(Role::Result, &[spots[0].0]).tone(p.tone));
        tracks.push(Track { target: Target::Points(layer), part: Part::All, data: spots.iter().flat_map(|(q, _)| *q).collect() });
        for (t, (_, w)) in texts.iter_mut().zip(&spots) {
            t.push(if w.is_finite() { number_text((w * 1e4).round() / 1e4 + 0.0) } else { "—".into() });
        }
    }
    let texts = texts.into_iter().map(|t| format!("経路の上の値 {}", t.join(" ／ "))).collect();
    s.frames = Some(Frames { name: "|t|".into(), times, at: 0, tracks, texts });
    let xs: Vec<f64> = (0..200).map(|k| far * (k as f64 + 0.5) / 200.0).collect();
    // グラフの線の色は番号の順で、0 番が行の色。道の色と合わせるために、名前も線も無い 1 本を先に置く
    let series = std::iter::once(Series { name: String::new(), ys: vec![f64::NAN; xs.len()] })
        .chain(paths.iter().map(|p| Series { name: p.name.clone(), ys: xs.iter().map(|t| spot(p, p.side() * t).1).map(|w| if w.is_finite() { w } else { f64::NAN }).collect() }))
        .collect();
    s.graphs.push(MiniSeries { title: "経路に沿った f の値（左の端が近づく先）".into(), xs, series, log: [false; 2], follow: Follow::Frames });
}
