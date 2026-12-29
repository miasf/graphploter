//! 平面の点の図形（文書 25 の FV12）: 凸包 `hull(P)`・三角形分割 `delaunay(P)`・最も近い点の領分 `voronoi(P)`。
//!
//! - P は、点の並びの名前・その場に書いた並び・有限集合・乱数の組 (X, Y)。計算の芯は `core/fieldnum/src/plane.rs`
//! - `hull(P)` は集合としても使える（`area(hull(P))`・`(1,1)∈hull(P)`・`A=hull(P)`）。集合の位置では、解析器が
//!   `SetE::Named("hull(P)")` にし（[`named`]）、使う所で点から多角形の条件にする（[`hull_set`]）。点が動けば条件も変わる
//! - ⚙ の鍵: `points`（使った点）・`circles`（外接円の全部）・`tree`（最小全域木）・`colors`（領分の色）・`n`（乱数の標本の数）、
//!   `triangle`（たたいた三角形の番号。その外接円を描く）

use std::rc::Rc;

use fieldnum::plane::{area, cell, circumcircle, distance, hull as hull_of, nearly_flat, perimeter, spanning_tree, Corner, Delaunay, P2};

use super::{data, handles, shown, EXAMPLE};
use crate::eval::Params;
use crate::expand::{current_defs, set_def, Expander, Val};
use crate::functions::Func;
use crate::parser::{BinOp, Chain, Expr, Formula, Rel, SetE};
use crate::scene::{Layer, Palette, Role, Scene, BREAK, P3};
use crate::timing;
use crate::views::{unwritten, written, Arg, Row, Shaped};

/// 集合の位置の `hull(P)` を運ぶ名前 `hull(引数の文)` の頭（括弧があるので、書いた名前とぶつからない。誤りの文にもこのまま出る）
const HULL: &str = "hull(";
/// 三角形・領分の 1 つずつに、たたいたときの札を付ける点の数（これより多いと、1 つずつはたたけない大きさ）
const TAGGED: usize = 5_000;
/// 番号ごとの色の数（`web/src/lib/rasterColor.ts` の CLASS_COLORS のうち、互いに見分けやすい初めの 7 色）
const COLORS: u32 = 7;
/// 時間を見る間に足す点の数
const CHUNK: usize = 2_000;

// ---------------------------------------------------------------------------
// 点
// ---------------------------------------------------------------------------

/// 使う点
struct Sites {
    points: Vec<P2>,
    /// 乱数の標本か
    sampled: bool,
}

/// 引数の文の点
fn sites(params: &Params, text: &str, name: &str) -> Result<Sites, String> {
    let defs = current_defs();
    let mut x = Expander::new(&defs, params);
    let listed = |points: Vec<Vec<f64>>, what: &str, sampled: bool| match points.iter().find(|p| p.len() != 2) {
        Some(p) => Err(format!("{name} の点は (x, y) の 2 成分にしてください（{what}は {} 成分です）", p.len())),
        None => Ok(Sites { points: points.iter().map(|p| [p[0], p[1]]).collect(), sampled }),
    };
    // その場に書いた有限の集合 {(k, k²) | k ∈ {1, …, 5}}
    if text.starts_with('⦃') {
        let s = crate::parser::parse_set(text, &crate::expand::names()).map_err(|e| e.to_string())?;
        crate::expand::note_params(&params.keys().cloned().collect::<Vec<_>>());
        let found = super::set_points(&mut x, &s, 0).ok_or_else(|| format!("{name} の集合の点を並べられません（点が有限個の集合にしてください）"))?;
        return listed(found, "集合の点", false);
    }
    let e = crate::parser::parse_with(text, &crate::expand::names()).map_err(|e| e.to_string())?;
    if let Some(points) = crate::views::random::cloud_of(&e, params)? {
        return listed(points, "乱数の組", true);
    }
    // 点の無い並びも、点が 0 個の図形（行 `P=[]` は定義の表に入らないので、行の文から見る）
    let bare = |l: &str| l.split_once('=').is_some_and(|(n, r)| Expr::Var(unwritten(n)) == e && r.split_whitespace().collect::<String>() == "[]");
    if defs.views.lines().into_iter().any(bare) {
        if let Expr::Var(v) = &e {
            crate::expand::note_used(v);
        }
        return Ok(Sites { points: Vec::new(), sampled: false });
    }
    if let Ok(Val::S(Expr::List(items, ..))) = x.val(&e) {
        if items.is_empty() {
            return Ok(Sites { points: Vec::new(), sampled: false });
        }
        if !items.iter().any(|i| matches!(i, Expr::Tuple(_))) {
            return Err(format!("{name} には、数でなく点を並べてください（{EXAMPLE}）"));
        }
    }
    let d = data(&mut x, &e)?;
    listed(d.points, &format!("{} ", d.name), false)
}

/// 行の引数の文（点を並べて書いた `hull((0,0),(1,0),(0,1))` は、並び `[…]` にする）
fn argument(row: &Row, name: &str) -> Result<Arg, String> {
    let args = row.args();
    match args.as_slice() {
        [a] => Ok(a.clone()),
        // 括弧を省いた乱数の組 hull(X, Y)
        [a, b] if [a, b].iter().all(|a| row.claim(&unwritten(&a.text)).is_some()) => Ok(Arg { text: format!("({},{})", a.text, b.text), at: a.at }),
        [first, .., last] if args.iter().all(|a| a.text.starts_with('(')) => {
            let chars: Vec<char> = row.source.chars().collect();
            let inner: String = chars[first.at..last.at + last.text.chars().count()].iter().collect();
            // 足した [ の 1 文字だけ、始まりを前にずらす
            Ok(Arg { text: format!("[{inner}]"), at: first.at - 1 })
        }
        _ => Err(format!("{name} は {name}(P) の形で書いてください（P は点の並び。例: {EXAMPLE}）")),
    }
}

/// 行の点と、絵の初め（使った点・つかめる点）
fn start(row: &Row, arg: &Arg, name: &str) -> Result<(Sites, Scene), String> {
    let s = sites(row.params, &arg.text, name)?;
    let mut scene = Scene::default();
    if row.settings.on("points", true) {
        scene.point(Layer::new(Role::Aux, &s.points.iter().map(|p| row.place(p)).collect::<Vec<_>>()).named("点"));
    }
    if arg.text.starts_with('[') {
        scene.handles = handles(row, arg);
    }
    Ok((s, scene))
}

fn count(n: usize) -> String {
    timing::count_text(n as f64)
}

/// 点の数の文（重なった点・乱数の標本）
fn counted(s: &Sites, distinct: usize) -> String {
    let what = if s.sampled { "標本の点" } else { "点" };
    match s.points.len() - distinct {
        0 => format!("{what} {} 個", count(distinct)),
        k => format!("{what} {} 個（重なった {} 個は除く）", count(distinct), count(k)),
    }
}

/// 三角形分割（同じ点なら、前に計算したもの。時間が来たら途中まで）
fn triangulated(points: &[P2]) -> Rc<Delaunay> {
    let key = format!("delaunay{}", timing::digest(&[&points]));
    let told = |d: &Delaunay| timing::note_unfinished(&format!("点 {} 個まで", count(d.sites().len())));
    let mut d = match timing::resume::<Rc<Delaunay>>(&key) {
        timing::Resumed::Done(d) => {
            timing::save(&key, d.clone(), true);
            return d;
        }
        timing::Resumed::Paused(d) => {
            timing::save(&key, d.clone(), false);
            told(&d);
            return d;
        }
        timing::Resumed::Continue(d) => d.unwrap_or_else(|| Rc::new(Delaunay::new(points))),
    };
    let job = timing::job();
    let own = Rc::make_mut(&mut d);
    let mut done = own.step(CHUNK);
    while !done && !job.out_of_time() {
        done = own.step(CHUNK);
    }
    timing::save(&key, d.clone(), done);
    if !done {
        told(&d);
    }
    d
}

/// 閉じた折れ線
fn ring(row: &Row, p: &[P2]) -> Vec<P3> {
    p.iter().chain(p.first()).map(|p| row.place(p)).collect()
}

/// 凸な多角形の三角形（1 つ目の頂点からの扇）
fn fan(row: &Row, p: &[P2], out: &mut Vec<P3>) {
    for w in p.windows(2).skip(1) {
        out.extend([p[0], w[0], w[1]].map(|q| row.place(&q)));
    }
}

/// 線分を並べた線
fn segments(row: &Row, points: &[P2], edges: &[[u32; 2]]) -> Vec<P3> {
    edges.iter().flat_map(|[a, b]| [row.place(&points[*a as usize]), row.place(&points[*b as usize]), BREAK]).collect()
}

/// 点の文
fn at_text(p: P2) -> String {
    format!("({}, {})", shown(p[0], 4), shown(p[1], 4))
}

// ---------------------------------------------------------------------------
// 凸包
// ---------------------------------------------------------------------------

/// `hull(P)`: 点を囲むいちばん小さい凸な図形
pub(super) fn hull(row: &Row) -> Result<Shaped, String> {
    hull_scene(row, &argument(row, "hull")?).map(Shaped::Scene)
}

fn hull_scene(row: &Row, arg: &Arg) -> Result<Scene, String> {
    if !row.draw {
        return Ok(Scene::new("凸包"));
    }
    let (s, mut scene) = start(row, arg, "hull")?;
    let h = hull_of(&s.points);
    let p: Vec<P2> = h.iter().map(|&k| s.points[k]).collect();
    let n = counted(&s, s.points.len());
    match p.as_slice() {
        [] => {
            scene.kind = "凸包（点が無い）".into();
            scene.note("点が 1 つも無いので、何も描きません");
        }
        [a] => {
            scene.kind = "凸包（1 点）".into();
            scene.point(Layer::new(Role::Main, &[row.place(a)]));
            scene.note(format!("{n}。{}凸包もその点だけです", if s.points.len() > 1 { "どれも同じ点なので、" } else { "" }));
        }
        [a, b] => {
            scene.kind = "凸包（線分）".into();
            scene.line(Layer::new(Role::Main, &[row.place(a), row.place(b)]).named("凸包"));
            scene.note(format!("{n}。すべての点が一直線に並ぶので、凸包は線分（長さ {}、面積 0）です", shown(distance(*a, *b), 6)));
        }
        _ => {
            scene.kind = format!("凸包（頂点 {} 個）", count(p.len()));
            let mut inside = Vec::new();
            fan(row, &p, &mut inside);
            scene.fill(Layer::new(Role::Main, &inside));
            scene.line(Layer::new(Role::Main, &ring(row, &p)).named("凸包"));
            scene.point(Layer::new(Role::Main, &p.iter().map(|p| row.place(p)).collect::<Vec<_>>()));
            scene.note(format!("{n}のうち {} 個が頂点。面積 {}、周の長さ {}", count(p.len()), shown(area(&p), 6), shown(perimeter(&p), 6)));
            let flat = nearly_flat(&s.points, &h);
            if flat > 0 {
                scene.note(format!("頂点のうち {} 個は、両隣とほとんど一直線です（計算した座標の丸めの分だけ出ているのかもしれません）", count(flat)));
            }
        }
    }
    Ok(scene)
}

/// 凸包に名前を付けた行 `A={hull}(P)`（種類の文は「A の定義（凸包（頂点 5 個））」になる。A は集合。`views/measure.rs` が引き受ける）
pub(super) fn named_row(row: &Row) -> Option<Result<Shaped, String>> {
    let (left, right) = row.source.split_once('=')?;
    let body = right.trim_start();
    let name = crate::expand::set_def_name(left);
    if !body.starts_with("{hull}") || !crate::expand::is_set_name(&name) {
        return None;
    }
    let args = crate::views::head(body)?.args?;
    let [arg] = args.as_slice() else { return None };
    let shift = row.source.chars().count() - body.chars().count();
    let arg = Arg { text: arg.text.clone(), at: arg.at + shift };
    Some(hull_scene(row, &arg).map(Shaped::Scene))
}

// ---------------------------------------------------------------------------
// 三角形分割
// ---------------------------------------------------------------------------

/// 円の、見えている範囲に掛かる弧（大きな円でも、見えている所は滑らかに）
fn circle(row: &Row, (c, r): (P2, f64), out: &mut Vec<P3>) {
    let v = &row.view;
    let (mid, far) = ([(v[0] + v[1]) / 2.0, (v[2] + v[3]) / 2.0], (v[1] - v[0]).hypot(v[3] - v[2]));
    let d = distance(c, mid);
    if !r.is_finite() || r <= 0.0 || d > r + far || d < r - far {
        return;
    }
    let towards = (mid[1] - c[1]).atan2(mid[0] - c[0]);
    let half = if d > 0.0 && r > far { ((d * d + r * r - far * far) / (2.0 * d * r)).clamp(-1.0, 1.0).acos() } else { std::f64::consts::PI };
    // 弦と弧のすき間が、範囲の 1 万分の 1（画面の 0.1 画素ほど）より小さい刻み
    let step = 2.0 * (2e-4 * far / r).sqrt();
    let n = (2.0 * half / step).ceil().clamp(24.0, 2_000.0) as usize;
    out.extend((0..=n).map(|k| {
        let (sin, cos) = (towards - half + 2.0 * half * k as f64 / n as f64).sin_cos();
        row.place(&[c[0] + r * cos, c[1] + r * sin])
    }));
    out.push(BREAK);
}

/// `delaunay(P)`: どの三角形の外接円の中にも、ほかの点が無い三角形分割
pub(super) fn delaunay(row: &Row) -> Result<Shaped, String> {
    let arg = argument(row, "delaunay")?;
    if !row.draw {
        return Ok(Shaped::Scene(Scene::new("三角形分割（ドロネー）")));
    }
    let (s, mut scene) = start(row, &arg, "delaunay")?;
    let p = &s.points;
    let d = triangulated(p);
    let edges = d.edges();
    let n = counted(&s, d.distinct());
    if d.is_flat() {
        scene.kind = "三角形分割（三角形が無い）".into();
        scene.note(match d.distinct() {
            0 => "点が 1 つも無いので、何も描きません".into(),
            1 => format!("{n}。三角形を作るには、一直線に並ばない 3 点が要ります"),
            2 => format!("{n}。2 点を結ぶ辺だけです"),
            _ => format!("{n}。すべての点が一直線に並ぶので三角形は無く、隣どうしを結びます"),
        });
    } else {
        // 点をつかんで動かしても、たたいた三角形の番号がなるべく変わらない並び
        let mut t = d.triangles();
        for v in &mut t {
            let k = (0..3).min_by_key(|&k| v[k]).unwrap_or(0);
            v.rotate_left(k);
        }
        t.sort_unstable();
        let corners = |v: &[u32; 3]| v.map(|k| p[k as usize]);
        let round = |v: &[u32; 3]| {
            let [a, b, c] = corners(v);
            circumcircle(a, b, c)
        };
        scene.kind = format!("三角形分割（ドロネー。三角形 {} 個）", count(t.len()));
        scene.note(format!("{n}、辺 {} 本、三角形 {} 個（外の縁の上の点は {} 個）", count(edges.len()), count(t.len()), count(d.rim())));
        if d.tied() {
            scene.note("同じ円の上に 4 点以上が並ぶ所は、ほかの切り方もあります（その 1 つを描いています）");
        }
        let mut faces = Layer::new(Role::Faint, &t.iter().flat_map(|v| corners(v).map(|q| row.place(&q))).collect::<Vec<_>>());
        if t.len() <= 2 * TAGGED {
            faces.pieces = (0..t.len() as u32).map(|k| 3 * k).collect();
            faces.tags = t.iter().map(|v| format!("面積 {}、外接円の半径 {}", shown(area(&corners(v)), 4), shown(round(v).1, 4))).collect();
            faces.pick = "triangle".into();
        }
        scene.fill(faces);
        if row.settings.on("circles", false) {
            let mut arcs = Vec::new();
            t.iter().for_each(|v| circle(row, round(v), &mut arcs));
            scene.line(Layer::new(Role::Aux, &arcs).tone(2).named("外接円"));
        }
        let picked = row.settings.text("triangle").and_then(|v| v.trim().parse::<usize>().ok()).and_then(|k| t.get(k));
        if let Some(v) = picked {
            let mut arc = Vec::new();
            circle(row, round(v), &mut arc);
            scene.line(Layer::new(Role::Result, &arc).named("選んだ三角形の外接円"));
            scene.fill(Layer::new(Role::Result, &corners(v).map(|q| row.place(&q))));
            scene.note(format!("選んだ三角形の外接円: 中心 {}、半径 {}（中にほかの点はありません）", at_text(round(v).0), shown(round(v).1, 4)));
        } else {
            scene.note("三角形を押すと、その外接円を描きます");
        }
    }
    // 最小全域木を重ねるときは、三角形の辺を細くうすく
    let tree = row.settings.on("tree", false) && !edges.is_empty();
    scene.line(Layer::new(if tree { Role::Aux } else { Role::Main }, &segments(row, p, &edges)).named("辺"));
    if tree {
        let tree = spanning_tree(p, &edges);
        let long: f64 = tree.iter().map(|[a, b]| distance(p[*a as usize], p[*b as usize])).sum();
        scene.line(Layer::new(Role::Result, &segments(row, p, &tree)).named("最小全域木"));
        scene.note(format!("最小全域木（すべての点をつなぐ、長さの合計が最小の木）の長さ {}", shown(long, 6)));
    }
    Ok(Shaped::Scene(scene))
}

// ---------------------------------------------------------------------------
// 最も近い点の領分
// ---------------------------------------------------------------------------

/// 囲まれた領分の面積（枠に触れていれば、枠を広げて切り直す）。いつまでも触れれば `None`
fn whole_area(p: &[P2], k: u32, near: &[u32], own: &[Corner], frame: [f64; 4]) -> Option<f64> {
    let closed = |c: &[Corner]| !c.is_empty() && c.iter().all(|c| c.beyond.is_some());
    let size = |c: &[Corner]| area(&c.iter().map(|c| c.at).collect::<Vec<_>>());
    if closed(own) {
        return Some(size(own));
    }
    let wide = (frame[1] - frame[0]).max(frame[3] - frame[2]);
    (1..12).find_map(|e| {
        let r = wide * 10f64.powi(e);
        let c = cell(p, k, near, [frame[0] - r, frame[1] + r, frame[2] - r, frame[3] + r]);
        closed(&c).then(|| size(&c))
    })
}

/// 領分の色の番号: 点の番号の色（画面の色は [`COLORS`] 通り）から始めて、もう決めた隣と違う色まで進める。
/// 点を動かしても、隣が変わらなければ色は変わらない
fn colors(order: &[u32], near: &[Vec<u32>]) -> Vec<u32> {
    let mut out = vec![u32::MAX; near.len()];
    for &k in order {
        let used: Vec<u32> = near[k as usize].iter().map(|&o| out[o as usize]).collect();
        let free = (0..COLORS).map(|c| (k + c) % COLORS).find(|c| !used.contains(c));
        out[k as usize] = free.unwrap_or(k % COLORS);
    }
    out
}

/// `voronoi(P)`: 平面を、最も近い点ごとに分ける
pub(super) fn voronoi(row: &Row) -> Result<Shaped, String> {
    let arg = argument(row, "voronoi")?;
    if !row.draw {
        return Ok(Shaped::Scene(Scene::new("最も近い点による平面の分割（ボロノイ図）")));
    }
    let (s, mut scene) = start(row, &arg, "voronoi")?;
    let p = &s.points;
    let d = triangulated(p);
    let (near, outer) = (d.neighbors(), d.outer());
    let n = counted(&s, d.distinct());
    // 画面を動かしている間に縁が見えないよう、表示範囲より広く
    let v = &row.view;
    let (w, h) = (v[1] - v[0], v[3] - v[2]);
    let frame = [v[0] - w / 2.0, v[1] + w / 2.0, v[2] - h / 2.0, v[3] + h / 2.0];
    let mut borders: Vec<P3> = Vec::new();
    let mut faces: Vec<P3> = Vec::new();
    let mut layer = Layer { palette: Palette::Class, ..Default::default() };
    let mut order: Vec<u32> = d.sites().to_vec();
    order.sort_unstable();
    let colors = colors(&order, &near);
    for &k in &order {
        let near = &near[k as usize];
        let c = cell(p, k, near, frame);
        if c.is_empty() {
            continue;
        }
        for i in 0..c.len() {
            // 境目は 1 回だけ描く
            if c[i].beyond.is_some_and(|o| k < o) {
                borders.extend([row.place(&c[i].at), row.place(&c[(i + 1) % c.len()].at), BREAK]);
            }
        }
        layer.pieces.push(faces.len() as u32);
        fan(row, &c.iter().map(|c| c.at).collect::<Vec<_>>(), &mut faces);
        layer.values.resize(faces.len(), colors[k as usize] as f32);
        if order.len() <= TAGGED {
            let size = if outer[k as usize] { None } else { whole_area(p, k, near, &c, frame) };
            let size = size.map_or("限りなく広がる".into(), |a| format!("面積 {}", shown(a, 4)));
            layer.tags.push(format!("{} の領分: {size}", at_text(p[k as usize])));
        }
    }
    if !faces.is_empty() {
        layer.points = faces.iter().flatten().copied().collect();
        if !row.settings.on("colors", true) {
            // 色なしでも、たたいて面積が見え、「面の濃さ」の欄も残る（⚙ の項目の位置が動かない）
            (layer.role, layer.values, layer.palette) = (Role::Faint, Vec::new(), Palette::default());
        }
        scene.fill(layer);
    }
    scene.line(Layer::new(Role::Main, &borders).named("境目"));
    scene.kind = format!("最も近い点による平面の分割（ボロノイ図。{} 個）", count(order.len()));
    let open = outer.iter().filter(|o| **o).count();
    scene.note(match d.distinct() {
        0 => "点が 1 つも無いので、何も描きません".into(),
        1 => format!("{n}。平面の全体が、この点に最も近い範囲です"),
        _ if d.is_flat() => format!("{n}。一直線に並ぶので、境目は平行な直線です（領分はどれも限りなく広がる）"),
        _ => format!("{n}。囲まれた領分 {} 個、限りなく広がる領分 {} 個", count(order.len() - open), count(open)),
    });
    Ok(Shaped::Scene(scene))
}

// ---------------------------------------------------------------------------
// 集合としての凸包
// ---------------------------------------------------------------------------

/// 利用者の行が hull を自分の関数にしているか（`hull(x) = …`）
pub(crate) fn taken(lines: &[&str]) -> bool {
    lines.iter().any(|l| {
        let rest = l.trim_start().strip_prefix("{hull}").unwrap_or("").trim_start();
        rest.starts_with('(') && rest.split_once(')').is_some_and(|(_, r)| r.trim_start().starts_with('='))
    })
}

/// 集合の位置の `hull(引数)` を運ぶ名前。文に直せない引数（名前・数・数の式で書いた点のほか）なら `None`
pub(crate) fn named(args: &[Expr]) -> Option<String> {
    fn text(e: &Expr) -> Option<String> {
        let list = |v: &[Expr]| v.iter().map(text).collect::<Option<Vec<_>>>().map(|v| v.join(","));
        Some(match e {
            Expr::List(v, ..) => format!("[{}]", list(v)?),
            Expr::Tuple(v) => format!("({})", list(v)?),
            Expr::Num(v) if v.is_finite() => format!("({v})"),
            Expr::Var(v) => written(v),
            Expr::Neg(a) => format!("(-{})", text(a)?),
            Expr::Bin(op, a, b) => {
                let sign = match op {
                    BinOp::Add => '+',
                    BinOp::Sub => '-',
                    BinOp::Mul => '*',
                    BinOp::Div => '/',
                    BinOp::Pow => '^',
                };
                format!("({}{sign}{})", text(a)?, text(b)?)
            }
            _ => return None,
        })
    }
    Some(match args {
        [one] => format!("{HULL}{})", text(one)?),
        many => format!("{HULL}[{}])", many.iter().map(text).collect::<Option<Vec<_>>>()?.join(",")),
    })
}

/// 運んだ名前（[`named`]）の凸包の頂点。凸包の名前でなければ `None`
fn polygon(name: &str) -> Option<Result<Vec<P2>, String>> {
    let text = name.strip_prefix(HULL)?.strip_suffix(')')?;
    let defs = current_defs();
    crate::views::note_sliders(text, &defs.sliders);
    Some(sites(&defs.sliders, text, "hull").map(|s| hull_of(&s.points).into_iter().map(|k| s.points[k]).collect()))
}

/// 運んだ名前（[`named`]）を、行の文に書いた形 `{hull}(P)` に戻したもの
pub(crate) fn rewritten_name(name: &str) -> Option<String> {
    name.strip_prefix(HULL).map(|rest| format!("{{hull}}({rest}"))
}

/// 運んだ名前（[`named`]）か
pub(crate) fn is_hull(name: &str) -> bool {
    name.starts_with(HULL)
}

/// 運んだ名前の凸包が作れない理由（作れるか、凸包の名前でなければ `None`）
pub(crate) fn why_not(name: &str) -> Option<String> {
    polygon(name)?.err()
}

/// 運んだ名前で、凸包が作れるもの
pub(crate) fn known(name: &str) -> bool {
    polygon(name).is_some_and(|p| p.is_ok())
}

/// 凸包 x が凸包 y に含まれるか: 含まれなければ、y の外にある x の頂点。どちらかが凸包でなければ `None`
pub(crate) fn outside(x: &SetE, y: &SetE) -> Option<Option<P2>> {
    let (inner, outer) = (corners_of(x)?, corners_of(y)?);
    // 足しても凸包の頂点にならない（重なった点は前の番号だけ）点は、中か縁の上
    Some(inner.into_iter().find(|p| {
        let all: Vec<P2> = outer.iter().chain([p]).copied().collect();
        hull_of(&all).contains(&outer.len())
    }))
}

/// 集合が凸包そのもの（凸包に付けた名前も）なら、その頂点
pub(crate) fn corners_of(s: &SetE) -> Option<Vec<P2>> {
    let mut s = s.clone();
    // A = hull(P), B = A, … とたどる（自分に戻る定義では止まる）
    for _ in 0..16 {
        let SetE::Named(n) = &s else { return None };
        if let Some(p) = polygon(n) {
            return p.ok();
        }
        s = set_def(n)?;
    }
    None
}

/// 頂点が、書いたとおりの数（15 桁まで）か。計算した座標なら、面積は厳密でない
fn plain(p: &[P2]) -> bool {
    p.iter().flatten().all(|v| format!("{v:e}").split('e').next().is_some_and(|m| m.chars().filter(char::is_ascii_digit).count() <= 15))
}

/// 凸包の面積（式, 厳密か）
pub(crate) fn hull_area(s: &SetE) -> Option<(Expr, bool)> {
    let p = corners_of(s)?;
    if p.len() < 3 {
        return Some((num(0.0), true));
    }
    if p.len() > 64 || !plain(&p) {
        return Some((num(area(&p)), false));
    }
    let cross = |a: P2, b: P2| sub(mul(num(a[0]), num(b[1])), mul(num(b[0]), num(a[1])));
    let sum = (0..p.len()).map(|k| cross(p[k], p[(k + 1) % p.len()])).reduce(|a, b| bin(BinOp::Add, a, b))?;
    Some((bin(BinOp::Div, sum, num(2.0)), true))
}

/// 凸包の周の長さ（潰れた凸包の境界は、線分そのもの）
pub(crate) fn hull_length(s: &SetE) -> Option<f64> {
    corners_of(s).map(|p| match p.as_slice() {
        [a, b] => distance(*a, *b),
        p => perimeter(p),
    })
}

fn num(v: f64) -> Expr {
    if v < 0.0 { Expr::Neg(Box::new(Expr::Num(-v))) } else { Expr::Num(v) }
}

fn bin(op: BinOp, a: Expr, b: Expr) -> Expr {
    Expr::Bin(op, Box::new(a), Box::new(b))
}

fn sub(a: Expr, b: Expr) -> Expr {
    bin(BinOp::Sub, a, b)
}

fn mul(a: Expr, b: Expr) -> Expr {
    bin(BinOp::Mul, a, b)
}

/// 運んだ名前（[`named`]）の集合: 辺ごとの半平面の交わり。点の座標を数のまま式に入れるので、
/// 辺の上の点も厳密値の道で決まる。点が読めなければ `None`（使う所が「決められません」と言う）
pub(crate) fn hull_set(name: &str) -> Option<SetE> {
    let p = polygon(name)?.ok()?;
    let var = |n: &str| Expr::Var(n.into());
    match p.as_slice() {
        [] => return Some(SetE::Empty),
        [a] => return Some(SetE::Finite(vec![Expr::Tuple(a.iter().map(|v| num(*v)).collect())])),
        _ => {}
    }
    let chain = |exprs: Vec<Expr>, rel: Rel| Formula::Chain(Chain { rels: vec![rel; exprs.len() - 1], pos: vec![0; exprs.len()], exprs });
    let ends = |c: usize| p.iter().fold((f64::INFINITY, f64::NEG_INFINITY), |m, p| (m.0.min(p[c]), m.1.max(p[c])));
    let within = |c: usize, n: &str| chain(vec![num(ends(c).0), var(n), num(ends(c).1)], Rel::Le);
    // 辺 a → b の左側: (b − a) × ((x, y) − a) ≥ 0
    let side = |a: P2, b: P2| sub(mul(sub(num(b[0]), num(a[0])), sub(var("y"), num(a[1]))), mul(sub(num(b[1]), num(a[1])), sub(var("x"), num(a[0]))));
    let cond = if let [a, b] = p.as_slice() {
        Formula::And(vec![within(0, "x"), within(1, "y"), chain(vec![side(*a, *b), num(0.0)], Rel::Eq)])
    } else {
        // 縦の辺は x の範囲と同じ。ほかは 1 本の不等式 min(…) ≥ 0 にまとめる（領域を描く道は、不等式を 8 本までしか受けない）
        let sides: Vec<Expr> = (0..p.len()).map(|k| (p[k], p[(k + 1) % p.len()])).filter(|(a, b)| a[0] != b[0]).map(|(a, b)| side(a, b)).collect();
        Formula::And(vec![within(0, "x"), chain(vec![least(&sides), num(0.0)], Rel::Ge)])
    };
    Some(SetE::Builder { point: Expr::Tuple(vec![var("x"), var("y")]), cond: Box::new(cond) })
}

/// 最小値（半分ずつに分けて、式を深くしない）
fn least(v: &[Expr]) -> Expr {
    match v {
        [] => num(0.0),
        [one] => one.clone(),
        _ => {
            let (a, b) = v.split_at(v.len() / 2);
            Expr::Call(Func::Min, vec![least(a), least(b)])
        }
    }
}
