//! リーマン和の行の絵（文書 28 の 2.5）: 短冊（符号で色分け）・代表点の ●（つかむと、代表点の行の割合が変わる）・上の和と下の和の帯・
//! 分割を細かくしたときの小さなグラフと、本来の形（[`super::form`]）。値は今までの道が出し、ここは重ねるだけ（任意の代表点の行だけは、範囲を自分で出す）
//!
//! ⚙: `bars`（短冊。既定は入）・`band`（上の和と下の和の帯）・`graph`（小さなグラフ。既定は入）・`read`（関数を書いていない和を、短冊で描く）

use super::super::choice::{greek, reach, Reach};
use super::super::partition::{nodes_of, short, Nodes};
use super::super::{Row, Shaped};
use super::form::{self, stages, Stages};
use super::pieces;
use super::read::{self, Found};
use super::{num, number, Kind, Sum, Tags, KEPT, MISSING};
use crate::expand::Expander;
use crate::parser::{BinOp, Expr};
use crate::scene::{Act, Action, InputPoint, Layer, MiniSeries, Role, Scene, Series, Write, BREAK, P3};
use crate::timing::{note_unfinished, resume, save, Resumed};

/// 短冊の輪郭と代表点の丸を付ける数の目安
const FINE: usize = 400;
/// 小さなグラフの段の数（1 段ごとに、区間を半分に）
const LEVELS: usize = 8;
/// 小さなグラフの 1 段の区間の数の目安（これより細かい段は描かない。初めの段はいつも描く）
const SMALL: usize = 1024;

/// 短冊 1 本: 横の端と、縦の下端・上端
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Bar {
    pub x: [f64; 2],
    pub y: [f64; 2],
}

/// 短冊を、塗り（三角形）と輪郭にする。限りの無い短冊は、表示範囲の先まで。値の無い短冊は飛ばす
pub(crate) fn layers(row: &Row, bars: &[Bar]) -> (Vec<P3>, Vec<P3>) {
    let (low, high) = (row.view[2], row.view[3]);
    let far = high - low;
    let (mut fill, mut line) = (Vec::new(), Vec::new());
    for b in bars {
        if b.x.iter().chain(&b.y).any(|v| v.is_nan()) {
            continue;
        }
        let y = b.y.map(|v| if v.is_infinite() { if v > 0.0 { high + far } else { low - far } } else { v });
        let c = [[b.x[0], y[0]], [b.x[1], y[0]], [b.x[1], y[1]], [b.x[0], y[1]]].map(|p| row.place(&[p[0], p[1], 0.0]));
        fill.extend([c[0], c[1], c[2], c[0], c[2], c[3]]);
        line.extend([c[0], c[1], c[2], c[3], c[0], BREAK]);
    }
    (fill, line)
}

/// 行の頭が、和の名前か Σ・上限・極限か（全部の行で呼ばれるので、文字だけで早く返す）
fn likely(text: &str) -> bool {
    let sum = ["R(", "S(", "U(", "L(", "s(", "conj(S)", "{under_S}", "@choicesup", "@choiceinf"].iter().any(|h| text.starts_with(h)) && text.contains(',');
    let series = text.contains("@sum(");
    (sum || series) && !text.contains(['=', '<', '>', '≤', '≥', '⦃', '∧', '∨', '⇒', '⇔', '∼', ';', '['].as_slice()) || sum && !text.contains(['=', '<', '>', '≤', '≥', '⦃', '∼'].as_slice())
}

pub(super) fn row(row: &Row) -> Result<Shaped, String> {
    let text = row.source;
    if !likely(text) {
        return Ok(Shaped::No);
    }
    let Ok(e) = crate::parser::parse_with(text, &crate::expand::names()) else { return Ok(Shaped::No) };
    let defs = crate::expand::current_defs();
    let x = &mut Expander::new(&defs, row.params);
    match &e {
        // 分割が 2 つ以上・図形の上の和（n 重・線・面・流束）
        Expr::Op { op, args } if matches!(op.as_str(), "rsum" | "upsum" | "downsum") && !super::is_taken(x, args) && pieces::applies(x, op, args) => pieces::draw::sum_row(row, x, &e, op, args),
        Expr::Op { op, args } if matches!(op.as_str(), "rsum" | "upsum" | "downsum") && !super::is_taken(x, args) => {
            let s = match Sum::of(x, op, args) {
                Ok(s) => s,
                Err(e) => return missing(args, e),
            };
            of_sum(row, x, &e, &s)
        }
        // sup_ζ R・inf_ζ R は、上の和・下の和と同じ絵（代表点の行の選ぶ集合が小区間そのもののとき）
        Expr::Op { op, args } if op == "choicesup" || op == "choiceinf" => {
            let [Expr::Var(name), Expr::Text(_), Expr::Op { op: inner, args: sum }] = args.as_slice() else { return Ok(Shaped::No) };
            if inner != "rsum" || !matches!(sum.get(3), Some(Expr::Var(z)) if z == name) || super::is_taken(x, sum) {
                return Ok(Shaped::No);
            }
            let Ok(s) = Sum::of(x, inner, sum) else { return Ok(Shaped::No) };
            if !matches!(&s.tags, Tags::Chosen(c) if c.nodes().is_some()) {
                return Ok(Shaped::No);
            }
            let kind = if op == "choicesup" { Kind::Upper } else { Kind::Lower };
            let mut out = Scene::default();
            picture(row, x, &Sum { kind, ..s }, &mut out)?;
            Ok(Shaped::Over(out))
        }
        Expr::Binder { op, .. } if op == "lim" || op == "seqlim" => Ok(limit(x, &e).map_or(Shaped::No, Shaped::Over)),
        _ => {
            // 点を省いた f(S)‖S_u×S_v‖ は、代表点を補った文で計算する
            if let Some((text, note)) = pieces::read::spelled(x, text) {
                let Shaped::Over(mut s) = self::row(&Row { source: &text, ..*row })? else { return Ok(Shaped::Rewrite(text)) };
                s.note(note);
                return Ok(Shaped::Recast(text, s));
            }
            if let Some(s) = pieces::draw::series_row(row, x, &e)? {
                return Ok(s);
            }
            one_sum(row, x, &e)
        }
    }
}

/// 1 変数の和を Σ で書いた行
fn one_sum(row: &Row, x: &mut Expander, e: &Expr) -> Result<Shaped, String> {
    match read::read(x, e) {
        Found::No => Ok(Shaped::No),
        Found::Sum(s) => of_sum(row, x, e, &s),
        Found::Outside(why) => {
            let mut out = Scene::default();
            out.note(why);
            Ok(Shaped::Over(out))
        }
        Found::Maybe(s) => {
            let on = row.settings.on("read", false);
            let mut out = Scene::default();
            let end = s.share().map_or("", |t| if t == 0.0 { "左端" } else if t == 1.0 { "右端" } else { "真ん中" });
            let f = form::integrand_tex(&s);
            out.note(format!("$\\left[0,1\\right]$ の ${f}$ のリーマン和とも読めます（{} 等分の{end}）", s.nodes.count()));
            let v = number(x, e).ok();
            measured(x, &s, v, &mut out);
            if on {
                picture(row, x, &s, &mut out)?;
                // 押したボタンの場所が動かないように、注より前に入る凡例は出さない（小さなグラフも、⚙ で入れたときだけ）
                out.fills.iter_mut().chain(&mut out.points).for_each(|l| l.name.clear());
                if row.settings.text("graph") != Some("true") {
                    out.graphs.clear();
                }
            }
            let (label, to) = if on { ("短冊を消す", "false") } else { ("短冊を描く", "true") };
            out.actions.push(Action { label: label.into(), what: Act::Set("read".into(), to.into()) });
            Ok(Shaped::Over(out))
        }
    }
}

/// 決める行の無い代表点: 足すボタンを付けた誤り
pub(super) fn missing(args: &[Expr], e: String) -> Result<Shaped, String> {
    let (Some(Expr::Var(z)), true) = (args.get(3), e.starts_with(MISSING) && e.contains("決める行")) else { return Err(e) };
    let mut s = Scene { problem: Some(e), ..Default::default() };
    let t = form::name_tex(z);
    s.actions.push(Action { label: format!("{}ₖ を選ぶ行を足す", greek(z)), what: Act::AddRows(vec![format!("{t}_k\\in\\left[x_{{k-1}},x_k\\right]")]) });
    Ok(Shaped::Scene(s))
}

/// リーマン和と読めた行
fn of_sum(row: &Row, x: &mut Expander, e: &Expr, s: &Sum) -> Result<Shaped, String> {
    if s.arbitrary() {
        return any(row, x, e, s);
    }
    // 関数の中にほかの任意の元があれば、その範囲の行（choice）に任せる
    if !row.draw || has_arbitrary(x, &s.f) {
        return Ok(Shaped::No);
    }
    // 値の誤りは、今までの道が出す
    let Ok(v) = crate::expand::isolated(|| number(x, e)) else { return Ok(Shaped::No) };
    let mut out = Scene::default();
    let cells = if s.kind == Kind::Tagged { Vec::new() } else { crate::expand::isolated(|| s.extremes(x))?.cells };
    let st = crate::expand::isolated(|| stages(x, s, Some(v), &cells));
    manner(x, s, &mut out);
    told(&st, &mut out);
    measured(x, s, Some(v), &mut out);
    if let Some((k, t)) = s.outside(x) {
        out.note(format!("代表点 {} は [{}, {}] の外です（{k} 番目の小区間）", short(t), short(s.nodes.at(k - 1)), short(s.nodes.at(k))));
    }
    // 3D では、高さが和の値の平面 z = 定数 は、短冊や立体を隠すので描かない
    out.value_only = !row.flat && !s.written.is_empty();
    picture(row, x, s, &mut out)?;
    // R・U・L の行は、種類の文も自分で（「z = 定数」では何の行か分からない）。Σ で書いた行は今までの文のまま
    if !s.written.is_empty() {
        let kind = match s.kind {
            Kind::Tagged if s.weight.is_some() => "スティルチェスの和",
            Kind::Tagged => "リーマン和",
            Kind::Upper => "上の和",
            Kind::Lower => "下の和",
        };
        let shape = if s.weight.is_none() { super::solid::read(row) } else { None };
        crate::expand::set_kind(shape.map_or(kind.to_string(), |s| format!("{kind}（{}）", s.name())));
    }
    Ok(Shaped::Over(out))
}

/// 関数の式に、任意の元（番号の無い `c∈A`）があるか
fn has_arbitrary(x: &mut Expander, f: &super::Integrand) -> bool {
    let super::Integrand::Body(_, e) = f else { return false };
    let mut vars = Vec::new();
    e.collect_vars(&mut vars);
    vars.into_iter().any(|v| matches!(super::choices_of(x, &Expr::Var(v)), Ok(Some(c)) if c.arbitrary()))
}

/// 本来の形の行と、写す・足すボタン
pub(super) fn told(st: &Stages, out: &mut Scene) {
    for l in &st.lines {
        out.note(format!("${l}$"));
    }
    let mut add = |label: &str, what: Act| out.actions.push(Action { label: label.into(), what });
    if let Some(r) = &st.row {
        add("この形を行にする", Act::AddRows(vec![r.clone()]));
    }
    if let Some(r) = &st.general {
        add("一般項の形を行にする", Act::AddRows(vec![r.clone()]));
    }
    if !st.whole.is_empty() {
        add("式をコピー", Act::Copy(st.whole.clone()));
    }
}

/// 代表点の今の取り方と、どこで決めているかの 1 行
fn manner(x: &mut Expander, s: &Sum, out: &mut Scene) {
    if let Some(m) = crate::expand::isolated(|| s.manner(x)) {
        out.note(format!("代表点の取り方: {m}"));
    }
}

/// n・|Δ|・∫ との差の 1 行
fn measured(x: &mut Expander, s: &Sum, v: Option<f64>, out: &mut Scene) {
    let mut t = format!("小区間 {} 個、一番広い幅 {}", s.nodes.count(), short(s.nodes.mesh()));
    match (s.integral(x), v) {
        (Some(i), Some(v)) if v.is_finite() => {
            let d = super::tidy(v - i);
            let d = if d.abs() < 1e-12 * i.abs().max(1.0) { 0.0 } else { d };
            t.push_str(&format!("、∫ = {} との差 {}{}", short(i), if d > 0.0 { "+" } else { "" }, short(d).replace('-', "−")));
        }
        _ if s.weight.is_some() => t.push_str("。短冊は、横を g の値にして描いています（面積が 1 項）"),
        _ => {}
    }
    out.note(t);
}

/// 任意の代表点: 値の範囲と、上の和と下の和の帯・今つかんでいる 1 つの選び方
fn any(row: &Row, x: &mut Expander, e: &Expr, s: &Sum) -> Result<Shaped, String> {
    let mut out = Scene::new("任意の代表点のリーマン和");
    if !row.draw {
        return Ok(Shaped::Scene(out));
    }
    let r = range(x, s)?;
    manner(x, s, &mut out);
    // Σ で書いた行は、書いた形のまま（書けない形・長い式は、読み取った形）
    let own = Some(crate::ellipsis::tex_of(e)).filter(|t| !t.contains("\\ldots") && t.len() <= 80);
    let left = if s.written.is_empty() { own.or_else(|| form::written(s).map(|t| t.tex())).unwrap_or_else(|| "\\text{（値）}".into()) } else { form::head(s) };
    out.note(format!("${}$", r.tex(&left)));
    r.notes().into_iter().for_each(|n| out.note(n));
    // 分割を細かくすると 1 つの値に決まるか
    if let Some(t) = verdict(x, s) {
        out.note(t);
    }
    let st = crate::expand::isolated(|| stages(x, s, None, &[]));
    told(&st, &mut out);
    let v = crate::expand::isolated(|| number(x, e)).ok();
    measured(x, s, v, &mut out);
    picture(row, x, s, &mut out)?;
    // 取る値の帯（縦の軸の上）
    let far = row.view[3] - row.view[2];
    let ends = [r.lo.max(row.view[2] - far), r.hi.min(row.view[3] + far)].map(|v| row.place(&[0.0, v, 0.0]));
    out.line(Layer::new(Role::Result, &ends).named("取る値"));
    Ok(Shaped::Scene(out))
}

/// 「リーマン積分できる（値 …）」「できない（… 差 …）」の 1 行（スティルチェスの和には出さない）
fn verdict(x: &mut Expander, s: &Sum) -> Option<String> {
    if s.weight.is_some() {
        return None;
    }
    let f = s.f.at(&Expr::Var("x".into()));
    let (a, b) = (s.nodes.expr(0), s.nodes.expr(s.nodes.count()));
    Some(match crate::expand::isolated(|| super::super::darboux::integrable(x, &f, "x", &a, &b)) {
        Ok(v) => v.verdict(),
        Err(e) => format!("リーマン積分できるかは、まだ決められません（{e}）"),
    })
}

/// 任意の代表点で動く値の範囲
pub(crate) fn range(x: &mut Expander, s: &Sum) -> Result<Reach, String> {
    // 書いた形の項の和（項ごとに別の代表点なので、少なければそのまま、多ければ 1 項ずつ足す）
    if let Some(terms) = s.named_terms(x) {
        if terms.len() <= 64 {
            if let Some(r) = reach(x, &super::balanced(&terms), &[])? {
                return Ok(r);
            }
        }
    }
    let e = s.extremes(x)?;
    Ok(Reach { lo: e.lower, hi: e.upper, lo_in: e.lower_in, hi_in: e.upper_in, proven: e.proven, spans: Vec::new() })
}

/// 短冊・帯・●・小さなグラフ
fn picture(row: &Row, x: &mut Expander, s: &Sum, out: &mut Scene) -> Result<(), String> {
    if !row.draw {
        return Ok(());
    }
    crate::expand::isolated(|| {
        let n = s.nodes.count();
        let any = s.arbitrary();
        let band = row.settings.on("band", any) && s.weight.is_none();
        let show = row.settings.on("bars", true);
        // 短冊でない形（円板・筒・扇形など）。代表点の印は短冊だけ
        let shape = if s.weight.is_none() { super::solid::read(row) } else { None };
        let marks = n <= FINE && shape.is_none() && row.settings.on("points", true);
        // 図に出す小区間（多すぎるときは、隣をまとめて 1 本にする）
        let step = n.div_ceil(KEPT);
        let ks: Vec<usize> = (1..=n).step_by(step).collect();
        let edge = |k: usize| [s.nodes.at(k - 1), s.nodes.at((k + step - 1).min(n))];
        let level = |c: &[[f64; 2]], j: usize| c.get(j).copied().unwrap_or([f64::NAN; 2]);
        let cells = if s.kind != Kind::Tagged || band {
            if step == 1 { s.extremes(x)?.cells } else { merged(x, s, step)? }
        } else {
            Vec::new()
        };
        if band {
            let bars: Vec<Bar> = ks.iter().enumerate().map(|(j, &k)| Bar { x: edge(k), y: level(&cells, j) }).collect();
            out.fill(Layer::new(Role::Faint, &layers(row, &bars).0).named("下の和から上の和まで"));
        }
        let mut bars = Vec::new();
        let mut tags = Vec::new();
        let mut dots = Vec::new();
        if s.kind == Kind::Tagged {
            let g = s.weight.clone();
            for (&k, (at, h)) in ks.iter().zip(s.heights(x, &ks)) {
                let mut e = edge(k);
                let mut p = at;
                if let Some(g) = &g {
                    e = [number(x, &g.at(&num(e[0]))).unwrap_or(f64::NAN), number(x, &g.at(&num(e[1]))).unwrap_or(f64::NAN)];
                    p = number(x, &g.at(&num(at))).unwrap_or(f64::NAN);
                }
                bars.push(Bar { x: e, y: [0.0, h] });
                tags.push(p);
                if marks && p.is_finite() && h.is_finite() {
                    let point = row.place(&[p, h, 0.0]);
                    dots.push(point);
                    // つかむと、代表点の行の割合が変わる（横にだけ動く）
                    if let (Tags::Chosen(c), None) = (&s.tags, &g) {
                        let own = c.nodes().is_some() && c.index.is_some() && s.named_terms(x).is_some();
                        if let Some((key, a, b)) = own.then(|| c.share_key(x, k as i64)).flatten() {
                            out.handles.push(InputPoint { at: point, write: [Write::ShareOf(c.name().into(), key, a, b), Write::None, Write::None], within: None });
                        }
                    }
                }
            }
        } else {
            let side = usize::from(s.kind == Kind::Upper);
            bars = ks.iter().enumerate().map(|(j, &k)| Bar { x: edge(k), y: [0.0, level(&cells, j)[side]] }).collect();
            tags = bars.iter().map(|b| 0.5 * (b.x[0] + b.x[1])).collect();
        }
        if let (true, Some(shape)) = (show, &shape) {
            super::solid::draw(row, x, shape, &bars, &tags, n <= FINE, out);
        } else if show {
            // 面積の符号: 横の向き（減る g）と高さの符号の積
            let sign = |b: &Bar| (b.y[1] < 0.0) != (b.x[1] < b.x[0]);
            for (tone, minus) in [(0, false), (1, true)] {
                let part: Vec<Bar> = bars.iter().filter(|b| sign(b) == minus).copied().collect();
                if part.is_empty() {
                    continue;
                }
                let (fill, line) = layers(row, &part);
                out.fill(Layer::new(Role::Main, &fill).tone(tone).named(if minus { "負の短冊" } else { "短冊" }));
                if n <= FINE {
                    out.line(Layer::new(Role::Main, &line).tone(tone));
                }
            }
        }
        if !dots.is_empty() {
            out.point(Layer::new(Role::Main, &dots).named("代表点"));
        }
        if row.settings.on("graph", true) && s.weight.is_none() {
            out.graphs.extend(refined(row, x, s));
        }
        Ok(())
    })
}

/// 隣の小区間を `step` 個ずつまとめた、下限と上限
fn merged(x: &mut Expander, s: &Sum, step: usize) -> Result<Vec<[f64; 2]>, String> {
    let n = s.nodes.count();
    let mut points: Vec<Expr> = (0..n).step_by(step).map(|k| num(s.nodes.at(k))).collect();
    points.push(num(s.nodes.at(n)));
    let wide = nodes_of(x, &Expr::list(points))?;
    Ok(Sum { nodes: wide, ..s.clone() }.extremes(x)?.cells)
}

/// 小区間を 2 つずつに割った分割
pub(crate) fn halved(x: &mut Expander, d: &Nodes) -> Option<Nodes> {
    if let Some((a, b, n)) = d.even() {
        return nodes_of(x, &Expr::Op { op: "partition".into(), args: vec![Expr::list(vec![a, b]), num(2.0 * n as f64)] }).ok();
    }
    let n = d.count();
    let points = (0..=2 * n).map(|j| num(if j % 2 == 0 { d.at(j / 2) } else { 0.5 * (d.at(j / 2) + d.at(j / 2 + 1)) })).collect();
    nodes_of(x, &Expr::list(points)).ok()
}

/// 分割を細かくしたときの小さなグラフ: 横が |Δ|、縦が和。選び方ごとに 1 本と、∫ の値
fn refined(row: &Row, x: &mut Expander, s: &Sum) -> Option<MiniSeries> {
    // (名前, 選び方の割合。None は、この行の選び方・上の和・下の和)
    let mut names: Vec<(String, Option<f64>)> = Vec::new();
    if s.kind == Kind::Tagged && s.share().is_none() && s.on(&s.nodes).is_some() && !s.arbitrary() {
        names.push(("この選び方".into(), None));
    }
    let now = if s.kind == Kind::Tagged { s.share().or_else(|| crate::expand::isolated(|| s.even_share(x))) } else { None };
    names.extend([("左端", 0.0), ("右端", 1.0), ("真ん中", 0.5)].map(|(n, t)| (if now == Some(t) { format!("{n}（今）") } else { n.to_string() }, Some(t))));
    let own = names.len() - 3;
    let integral = s.integral(x);
    // もう十分に細かい分割では、粗い等分から（等分でなければ出さない）
    let start = match s.nodes.even() {
        _ if s.nodes.count() <= SMALL => s.nodes.clone(),
        Some((a, b, _)) => nodes_of(x, &Expr::Op { op: "partition".into(), args: vec![Expr::list(vec![a, b]), num(8.0)] }).ok()?,
        None => return None,
    };
    type Levels = (Vec<f64>, Vec<Vec<f64>>, Nodes);
    let key = row.key("riemann.levels");
    let (mut xs, mut ys, mut nodes, mut done) = match resume::<Levels>(&key) {
        Resumed::Done((a, b, d)) => (a, b, d, true),
        Resumed::Paused((a, b, d)) | Resumed::Continue(Some((a, b, d))) => (a, b, d, false),
        Resumed::Continue(None) => (Vec::new(), vec![Vec::new(); names.len() + 2], start, false),
    };
    let levels = if row.coarse { LEVELS / 2 } else { LEVELS };
    let job = crate::timing::job();
    let mut first = true;
    while !done && xs.len() < levels {
        if !xs.is_empty() {
            if 2 * nodes.count() > SMALL {
                break;
            }
            if !first && job.out_of_time() {
                note_unfinished(&format!("小さなグラフ {} 段目まで", xs.len()));
                save(&key, (xs.clone(), ys.clone(), nodes.clone()), false);
                break;
            }
            nodes = halved(x, &nodes)?;
        }
        first = false;
        for (j, (_, t)) in names.iter().enumerate() {
            let sum = match t {
                Some(t) => Some(Sum { nodes: nodes.clone(), count: None, ..s.with_share(*t) }),
                None => s.on(&nodes),
            };
            ys[j].push(sum.and_then(|s| s.value(x).and_then(|v| number(x, &v)).ok()).unwrap_or(f64::NAN));
        }
        let e = s.on(&nodes).unwrap_or_else(|| Sum { nodes: nodes.clone(), ..s.with_share(0.0) }).extremes(x).ok().filter(|e| e.done == nodes.count());
        ys[own + 3].push(e.as_ref().map_or(f64::NAN, |e| e.upper));
        ys[own + 4].push(e.as_ref().map_or(f64::NAN, |e| e.lower));
        xs.push(nodes.mesh());
        done = xs.len() == levels || 2 * nodes.count() > SMALL;
    }
    if done {
        save(&key, (xs.clone(), ys.clone(), nodes), true);
    }
    if xs.len() < 2 {
        return None;
    }
    let finite = |v: Vec<f64>| -> Vec<f64> { v.into_iter().map(|v| if v.is_finite() { v } else { f64::NAN }).collect() };
    let labels = names.into_iter().map(|n| n.0).chain(["上の和".to_string(), "下の和".into()]);
    let mut series: Vec<Series> = labels.zip(ys).map(|(name, ys)| Series { name, ys: finite(ys) }).collect();
    if let Some(i) = integral {
        series.push(Series { name: "∫".into(), ys: vec![i; xs.len()] });
    }
    series.retain(|s| s.ys.iter().any(|v| v.is_finite()));
    Some(MiniSeries { title: "幅 |Δ| を半分ずつにしたときの和".into(), xs, series, log: [true, false], ..Default::default() })
}

/// $\lim_{n\to\infty}\sum$ の行: 積分の形（極限の値と ∫ の値が合うときだけ）
fn limit(x: &mut Expander, e: &Expr) -> Option<Scene> {
    let s = read::limit(x, e)?;
    let i = s.integral(x)?;
    let v = crate::expand::isolated(|| number(x, e)).ok()?;
    if (v - i).abs() > 1e-6 * i.abs().max(1.0) {
        return None;
    }
    let (a, b, _) = s.nodes.even()?;
    let at = Expr::Var("x".into());
    let body = s.f.opened(x, &at)?;
    let int = Expr::Binder { op: "int".into(), var: "x".into(), args: vec![a.clone(), b.clone()], body: Box::new(body.clone()) };
    let tex = crate::ellipsis::tex_of(&body);
    if tex.contains("\\ldots") {
        return None;
    }
    let tex = if matches!(body, Expr::Bin(BinOp::Add | BinOp::Sub, ..)) { format!("\\left({tex}\\right)") } else { tex };
    let mut line = format!("=\\int_{{{}}}^{{{}}}{tex}\\,dx", crate::ellipsis::tex_of(&a), crate::ellipsis::tex_of(&b));
    let (n, sure) = form::number_tex(i);
    if let Some(t) = form::exact_value(x, &int, i).filter(|t| *t != n) {
        line.push_str(&format!("={t}"));
    } else {
        line.push_str(&format!("{}{n}", if sure { "=" } else { "\\approx " }));
    }
    let mut out = Scene::default();
    out.note(format!("${line}$"));
    Some(out)
}
