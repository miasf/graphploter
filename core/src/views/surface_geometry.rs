//! 曲面の法線・主方向・平行移動（文書 30 の DF6）。曲面の行の ⚙ で、今までの面の上に重ねる絵。
//!
//! 行の読み方は変えない: `lib.rs` の `plot` が、面を描いた後に [`draw`] を呼ぶ（測地線・曲率の色分けと同じ面で使える。媒介変数の面・陽関数・陰関数）。
//! ⚙ の値が 1 つも入っていなければ何もしない。
//!
//! - ⚙ の値: `normals`（法線の写す先）・`principal`（主方向の線）・`carry`（矢印を運ぶ）・`spot0`〜`spot2`（選んだ点: 媒介変数か、陰関数なら座標）・
//!   `patch`（範囲の大きさ。面の広がりの割合）・`gap`（線の間。同じ）・`flip`（法線を反対側に）・`path`（`curve` か `polygon`）・`curve`（運ぶ曲線の式）・
//!   `from`・`to`（t の範囲の式）・`corners`（測地線の多角形の角）・`dir`（初めの向き。度）
//! - 点での曲がり方は [`shape`]、面の全体の線は [`lines`]、運ぶ計算は [`transport`]
//! - 小窓の単位球に描くものは [`crate::scene::Scene::surface`]（読むのは `web/src/lib/views/SpherePane.svelte`）
//! - テストは `core/tests/view_surface_geometry.rs`

mod lines;
mod shape;
mod transport;

use std::cell::RefCell;
use std::f64::consts::TAU;

use super::{split_args, Row, Settings};
use crate::scene::{Arrow, Follow, Frames, InputPoint, Layer, MiniSeries, Part, Role, Scene, Series, SurfaceView, Target, Track as FrameTrack, Write, BREAK};
use lines::{Path, Sheet, Umbilics};
pub(crate) use shape::{Kind, Shape};
use shape::{cross, dot, finite, length, plus, scaled, Local, State, V3};
use transport::{Carried, Closed, Inside, Track};

/// 数値の答え（テストと、文を作るのに使う）
#[derive(Clone, Debug, Default)]
pub struct Report {
    pub point: V3,
    pub normal: V3,
    pub gauss: f64,
    pub mean: f64,
    /// 主曲率と主方向（臍点なら `None`）
    pub principal: Option<([f64; 2], [V3; 2])>,
    /// 選んだ範囲の面積と、法線の像の向きつきの面積
    pub patch: Option<(f64, f64)>,
    /// 臍点（面の全部なら `everywhere`）
    pub umbilics: Vec<V3>,
    pub everywhere: bool,
    /// 主方向の線の点（組, 点の並び）
    pub lines: Vec<(usize, Vec<V3>)>,
    /// ガウス曲率の符号が変わる境目の点
    pub turning: Vec<V3>,
    /// 一周の角度のずれ・囲んだ所の曲率の積分と面積・多角形の内角
    pub angle: Option<f64>,
    pub integral: Option<(f64, f64)>,
    pub angles: Vec<f64>,
    /// 運んだ矢印の、進む向きからの角度（度）
    pub bearing: Vec<f64>,
}

thread_local! {
    static LAST: RefCell<Option<(Report, Scene)>> = const { RefCell::new(None) };
}

/// 最後に描いた絵と数（テスト用）
#[doc(hidden)]
pub fn take_last() -> Option<(Report, Scene)> {
    LAST.with(|l| l.borrow_mut().take())
}

/// ⚙ のどれかが入っているか
pub(crate) fn wanted(s: &Settings) -> bool {
    ["normals", "principal", "carry"].iter().any(|k| s.on(k, false))
}

/// [`draw`] に渡すもの
pub(crate) struct Input<'a> {
    pub shape: Shape<'a>,
    /// 選んだ点の数の名前（媒介変数の 2 つか、座標の 3 つ）
    pub names: Vec<String>,
    pub ranges: Vec<(f64, f64)>,
    /// 描いたメッシュの点と三角形（陰関数だけ）
    pub mesh: (Vec<V3>, Vec<[usize; 3]>),
    /// 元の座標から画面の座標へ
    pub place: &'a dyn Fn(V3) -> V3,
    /// 面を決めるものの全部の鍵（選んだ点・初めの向きは入れない）
    pub key: String,
    /// 選んだ点を図の上でつかめるか（画面の座標が元の座標のままのとき）
    pub plain: bool,
}

struct Pen<'a> {
    input: &'a Input<'a>,
    scene: Scene,
    /// 線を面から浮かせる長さ
    lift: f64,
}

impl Pen<'_> {
    /// 面の上の線: 面に埋もれないように、両側に少し浮かせた 2 本
    fn line<'p>(&mut self, runs: impl Iterator<Item = &'p [(V3, V3)]> + Clone, role: Role, tone: u8, name: &str) {
        let mut out = Vec::new();
        for side in [1.0, -1.0] {
            for run in runs.clone().filter(|r| r.len() > 1) {
                out.extend(run.iter().map(|(p, n)| self.at(*p, scaled(*n, side))));
                out.push(BREAK);
            }
        }
        if !out.is_empty() {
            self.scene.line(Layer::new(role, &out).tone(tone).named(name));
        }
    }

    fn at(&self, p: V3, n: V3) -> V3 {
        (self.input.place)(plus(p, self.lift, n))
    }

    fn arrow(&mut self, role: Role, tone: u8, tag: &str, p: V3, along: V3) {
        let (from, to) = ((self.input.place)(p), (self.input.place)(plus(p, 1.0, along)));
        if finite(from) && finite(to) {
            self.scene.arrows.push(Arrow { role, tone, from, to, tag: tag.into() });
        }
    }
}

/// 面の上に重ねる絵。描けないわけは `Err`（説明に出して、面はふつうに描く）
pub(crate) fn draw(row: &Row, input: &Input) -> Result<Scene, String> {
    let s = row.settings;
    let shape = &input.shape;
    let (normals, principal) = (s.on("normals", false), s.on("principal", false));
    let sheet = sheet_of(row, input);
    if sheet.verts.iter().all(Option::is_none) {
        return Err("曲面の法線が、どの点でも決まりません".into());
    }
    let mut pen = Pen { input, scene: Scene::default(), lift: 2e-3 * sheet.extent };
    let mut report = Report::default();
    let mut view = SurfaceView { names: input.names.clone(), ranges: input.ranges.clone(), ..Default::default() };
    let spot = spot_state(row, input, &sheet)?;
    view.at = spot[..input.names.len()].to_vec();
    if normals || principal {
        let flip = s.on("flip", false);
        let found = shape.local(spot).map(|l| if flip { l.flipped() } else { l });
        match found {
            Some(l) => {
                report.point = l.p;
                report.normal = l.n;
                report.gauss = l.gauss();
                report.mean = l.mean();
                if normals {
                    gauss_map(row, &mut pen, &sheet, &l, flip, &mut view, &mut report);
                }
                if principal {
                    principal_lines(row, &mut pen, &sheet, &l, &mut report)?;
                }
                pen.scene.point(Layer::new(Role::Result, &[(input.place)(l.p)]));
                pen.scene.handles.extend(handle(input, &l));
            }
            None => {
                if principal {
                    // 点が選べなくても、面の全体の線は引ける
                    whole_lines(row, &mut pen, &sheet, &mut report);
                }
                pen.scene.note(format!("{}: ここでは法線の向きが決まりません（選んだ点を動かしてください）", spot_text(input, spot)));
            }
        }
    }
    if s.on("carry", false) {
        // 運ぶ曲線の誤りは、ほかの絵を消さずに文だけで知らせる
        if let Err(e) = carried(row, &mut pen, &sheet, spot, &mut report) {
            pen.scene.note(format!("矢印を運ぶ: {e}"));
        }
    }
    let mut scene = pen.scene;
    scene.surface = Some(view);
    scene.check()?;
    LAST.with(|l| *l.borrow_mut() = Some((report, scene.clone())));
    Ok(scene)
}

fn sheet_of(row: &Row, input: &Input) -> Sheet {
    use crate::timing::{resume, save, Resumed};
    let key = format!("{} 面 {}", input.key, row.coarse);
    let made = match resume::<std::rc::Rc<Sheet>>(&key) {
        Resumed::Done(s) => s,
        _ => std::rc::Rc::new(match &input.shape.kind {
            Kind::Param { range, .. } => Sheet::grid(&input.shape, *range, if row.coarse { 32 } else { 64 }),
            Kind::Implicit { .. } => Sheet::mesh(&input.shape, &input.mesh.0, input.mesh.1.clone()),
        }),
    };
    save(&key, made.clone(), true);
    (*made).clone()
}

/// 選んだ点の位置。欄が空なら範囲の真ん中（陰関数なら、面の上でその近く）
fn spot_state(row: &Row, input: &Input, sheet: &Sheet) -> Result<State, String> {
    let mut at = [0.0; 3];
    let mut given = false;
    for (k, (lo, hi)) in input.ranges.iter().enumerate() {
        let own = row.settings.text(&format!("spot{k}")).and_then(|v| v.trim().parse::<f64>().ok()).filter(|v| v.is_finite());
        given |= own.is_some();
        at[k] = own.unwrap_or(0.5 * (lo + hi));
    }
    if input.shape.is_param() {
        return Ok(at);
    }
    if given {
        if let Some(p) = input.shape.settle(at) {
            return Ok(p);
        }
    }
    let near = sheet.verts.iter().flatten().min_by(|a, b| length(plus(a.p, -1.0, at)).total_cmp(&length(plus(b.p, -1.0, at))));
    near.map(|l| l.at).ok_or_else(|| "表示範囲の中に面がありません".into())
}

/// 選んだ点をつまんで動かす: 点の動き → 位置の動き（接平面での 1 次の近似）
fn handle(input: &Input, l: &Local) -> Option<InputPoint> {
    if !input.plain {
        return None;
    }
    let write = match &input.shape.kind {
        // 陰関数: 座標をそのまま書き、面の上へ寄せる
        Kind::Implicit { .. } => [0, 1, 2].map(|k| Write::Setting(format!("spot{k}"))),
        Kind::Param { range, periodic, .. } => {
            let (e, f, g) = (dot(l.ru, l.ru), dot(l.ru, l.rv), dot(l.rv, l.rv));
            let det = e * g - f * f;
            let slope = [plus(scaled(l.ru, g / det), -f / det, l.rv), plus(scaled(l.rv, e / det), -f / det, l.ru)];
            let one = |k: usize| Write::Slide { key: format!("spot{k}"), value: l.at[k], slope: slope[k], range: range[k], around: periodic[k] };
            [one(0), one(1), Write::None]
        }
    };
    Some(InputPoint { at: (input.place)(l.p), write, within: None })
}

// ---------------------------------------------------------------------------
// 法線の写す先
// ---------------------------------------------------------------------------

/// 法線の先の三角形の、向きつきの面積（球面三角形）
fn solid(a: V3, b: V3, c: V3) -> f64 {
    2.0 * dot(a, cross(b, c)).atan2(1.0 + dot(a, b) + dot(b, c) + dot(c, a))
}

fn gauss_map(row: &Row, pen: &mut Pen, sheet: &Sheet, l: &Local, flip: bool, view: &mut SurfaceView, report: &mut Report) {
    let shape = &pen.input.shape;
    let out = |n: V3| if flip { scaled(n, -1.0) } else { n };
    whole_image(shape, sheet, &out, view);
    let border = lines::turning(shape, sheet);
    if !border.is_empty() {
        pen.line(border.iter().map(|s| &s[..]), Role::Warn, 0, "向きが変わる境目（K = 0）");
        let image: Vec<V3> = border.iter().flat_map(|[a, b]| [out(a.1), out(b.1), BREAK]).collect();
        view.lines.push(Layer::new(Role::Warn, &image).named("境目の像（折り目）"));
        report.turning = border.iter().map(|s| s[0].0).collect();
    }

    // 選んだ範囲: 点のまわりの丸
    // 欄が空なら、面の広がりの 0.12 倍。強く曲がる所では、法線が 0.6 ラジアンほど動く大きさまで
    let auto = (0.6 / sheet.bent(l) / sheet.extent).clamp(1e-3, 0.12);
    let share = row.settings.number("patch", auto).clamp(1e-4, 1.0);
    view.patch = share;
    let radius = share * sheet.extent;
    let (rings, around) = if row.coarse { (6, 36) } else { (16, 72) };
    let dirs = |j: usize| (TAU * j as f64 / around as f64).sin_cos();
    let states: Vec<Option<State>> = (0..=rings)
        .flat_map(|r| (0..around).map(move |j| (r, j)))
        .map(|(r, j)| {
            let (s, c) = dirs(j);
            shape.moved(l, scaled(plus(scaled(l.e, c), s, l.g), radius * r as f64 / rings as f64))
        })
        .collect();
    let good: Vec<State> = states.iter().flatten().copied().collect();
    let mut found = shape.locals(&good).into_iter();
    let disc: Vec<Option<(V3, V3)>> = states.iter().map(|s| s.and_then(|_| found.next().flatten()).map(|q| (q.p, out(q.n)))).collect();
    let (mut area, mut image) = (0.0, 0.0);
    // 向きを保つ所（K > 0）と、裏返る所（K < 0）を分けて塗る
    let mut fills: [(Vec<V3>, Vec<V3>); 2] = Default::default();
    let mut missing = false;
    for r in 0..rings {
        for j in 0..around {
            let id = |r: usize, j: usize| r * around + j % around;
            for t in [[id(r, j), id(r + 1, j), id(r + 1, j + 1)], [id(r, j), id(r + 1, j + 1), id(r, j + 1)]] {
                if r == 0 && t[2] == id(0, j + 1) {
                    continue;
                }
                let [Some(a), Some(b), Some(c)] = t.map(|k| disc[k]) else {
                    missing = true;
                    continue;
                };
                area += 0.5 * length(cross(plus(b.0, -1.0, a.0), plus(c.0, -1.0, a.0)));
                let part = solid(a.1, b.1, c.1);
                image += part;
                let side = &mut fills[usize::from(part < 0.0)];
                side.0.extend([a, b, c].map(|q| pen.at(q.0, out(q.1))));
                side.1.extend([a, b, c].map(|q| scaled(q.1, 1.004)));
            }
        }
    }
    let names = ["像の向きがそのまま（K > 0）", "像が裏返る（K < 0）"];
    for (k, (on_surface, on_sphere)) in fills.iter().enumerate().filter(|(_, f)| !f.0.is_empty()) {
        let tone = k as u8 + 1;
        pen.scene.fill(Layer::new(Role::Result, on_surface).tone(tone).named(names[k]));
        view.fills.push(Layer::new(Role::Result, on_sphere).tone(tone).named(names[k]));
    }
    let rim: Vec<(V3, V3)> = (0..=around).filter_map(|j| disc[rings * around + j % around]).collect();
    pen.line(std::iter::once(&rim[..]), Role::Main, 4, "");
    view.lines.push(Layer::new(Role::Main, &rim.iter().map(|q| scaled(q.1, 1.008)).collect::<Vec<_>>()).tone(4));
    // ふちの 3 つの点 1 → 2 → 3: 像で回る向きが逆なら、裏返っている
    for (k, j) in [0, around / 6, around / 3].into_iter().enumerate() {
        if let Some((p, n)) = disc[rings * around + j] {
            let tone = [5, 6, 7][k];
            pen.scene.point(Layer::new(Role::Main, &[pen.at(p, n)]).tone(tone));
            view.points.push(Layer::new(Role::Main, &[scaled(n, 1.01)]).tone(tone).named(["1", "2", "3"][k]));
        }
    }
    view.points.push(Layer::new(Role::Result, &[scaled(l.n, 1.01)]));
    let reach = arrow_length(sheet);
    pen.arrow(Role::Main, 1, "n", l.p, scaled(l.n, reach));
    report.patch = Some((area, image));
    let turned = match image {
        _ if l.gauss().abs() <= curvature_noise(l, sheet) => "・像の面積は 0",
        v if v < 0.0 => "・裏返る",
        _ => "",
    };
    let zero = l.gauss().abs() <= curvature_noise(l, sheet);
    let k = if zero { "0".into() } else { num(l.gauss()) };
    pen.scene.note(format!("{}: ガウス曲率 K = {k}{turned}", spot_text(pen.input, l.at)));
    let ratio = if image.abs() <= 1e-9 * (1.0 + area * l.size().powi(2)) { "0".into() } else { num(image / area) };
    let cut = if missing { "（曲面の値がある所だけ）" } else { "" };
    pen.scene.note(format!("範囲の面積 {}・法線の像の面積 {}・その比 {ratio}{cut}（範囲を小さくすると K に近づく）", num(area), if ratio == "0" { "0".into() } else { num(image) }));
}

/// 面の全体の法線の先（薄い網か点）
fn whole_image(shape: &Shape, sheet: &Sheet, out: &dyn Fn(V3) -> V3, view: &mut SurfaceView) {
    if shape.is_param() {
        let m = (sheet.verts.len() as f64).sqrt().round() as usize;
        let mut net = Vec::new();
        let step = (m - 1) / 16;
        for flip in [false, true] {
            for a in (0..m).step_by(step.max(1)) {
                let mut before: Option<V3> = None;
                for b in 0..m {
                    let k = if flip { b * m + a } else { a * m + b };
                    let n = sheet.verts[k].filter(|l| shape.inside(l.at, l.p)).map(|l| out(l.n));
                    // 隣の点から大きく離れた所をまっすぐ結ぶと、球の中を通ってしまう
                    if let (Some(p), Some(q)) = (before, n) {
                        if dot(p, q) < 0.93 {
                            net.push(BREAK);
                        }
                    }
                    net.push(n.unwrap_or(BREAK));
                    before = n;
                }
                net.push(BREAK);
            }
        }
        view.lines.push(Layer::new(Role::Aux, &net).named("面の全体の像"));
    } else {
        let all: Vec<&Local> = sheet.verts.iter().flatten().collect();
        let dots: Vec<V3> = all.iter().step_by((all.len() / 1500).max(1)).map(|l| out(l.n)).collect();
        view.points.push(Layer::new(Role::Faint, &dots).named("面の全体の像"));
    }
}

// ---------------------------------------------------------------------------
// 主方向の線
// ---------------------------------------------------------------------------

/// 臍点（面が同じなら覚えたもの。選んだ点を動かしても探し直さない）
fn marks_of(row: &Row, input: &Input, sheet: &Sheet) -> Umbilics {
    use crate::timing::{resume, save, Resumed};
    let key = format!("{} 臍点 {}", input.key, row.coarse);
    let found = match resume::<Umbilics>(&key) {
        Resumed::Done(u) => u,
        _ => lines::umbilics(&input.shape, sheet),
    };
    save(&key, found.clone(), true);
    found
}

fn whole_lines(row: &Row, pen: &mut Pen, sheet: &Sheet, report: &mut Report) {
    let input = pen.input;
    let shape = &input.shape;
    match marks_of(row, input, sheet) {
        Umbilics::Everywhere => {
            report.everywhere = true;
            // すべての点が臍点: 印を散らす
            let step = if shape.is_param() { 1 } else { (sheet.verts.len() / 160).max(1) };
            let m = (sheet.verts.len() as f64).sqrt().round() as usize;
            let every = ((m - 1) / 8).max(1);
            let marks: Vec<V3> = sheet
                .verts
                .iter()
                .enumerate()
                .filter(|(k, _)| if shape.is_param() { k % m % every == 0 && k / m % every == 0 } else { k % step == 0 })
                .filter_map(|(_, l)| l.filter(|l| shape.inside(l.at, l.p)))
                .map(|l| pen.at(l.p, l.n))
                .collect();
            pen.scene.point(Layer::new(Role::Aux, &marks).tone(4).named("臍点（面のすべての点）"));
            let flat = sheet.verts.iter().flatten().all(|l| l.size() <= 1e-5 * sheet.floor() + 10.0 * l.noise);
            let why = if flat { "どこも平ら（主曲率は 2 つとも 0）" } else { "どの点でも、どの向きにも同じ曲がり方" };
            pen.scene.note(format!("{why}なので、すべての点が臍点です。主方向は決まらないので、線は引きません"));
        }
        Umbilics::Points(found) => {
            let share = row.settings.number("gap", 0.06).clamp(5e-3, 1.0) * if row.coarse { 2.0 } else { 1.0 };
            let key = format!("{} 線 {share} {}", input.key, row.coarse);
            let mut paths = lines::curvature_lines(shape, sheet, share * sheet.extent, &key);
            // 法線を反対側に見ると、曲率の符号が変わって大小が入れ替わる
            if row.settings.on("flip", false) {
                paths.iter_mut().for_each(|p| p.family = 1 - p.family);
            }
            for family in 0..2 {
                let runs = paths.iter().filter(|p| p.family == family).map(|p| &p.points[..]);
                pen.line(runs, Role::Aux, family as u8 + 1, ["k₁ の向き（大きいほう）", "k₂ の向き"][family]);
            }
            report.lines = paths.into_iter().map(|p| (p.family, p.points.into_iter().map(|q| q.0).collect())).collect();
            if !found.is_empty() {
                pen.scene.point(Layer::new(Role::Warn, &found.iter().map(|p| (input.place)(*p)).collect::<Vec<_>>()).named("臍点"));
                let first = point_text(found[0]);
                let count = found.len();
                pen.scene.note(if count == 1 { format!("臍点（2 つの主曲率が等しく、主方向が決まらない点）: {first}") } else { format!("臍点（2 つの主曲率が等しく、主方向が決まらない点）の印 {count} 個: {first} など") });
            }
            report.umbilics = found;
        }
    }
}

fn principal_lines(row: &Row, pen: &mut Pen, sheet: &Sheet, l: &Local, report: &mut Report) -> Result<(), String> {
    whole_lines(row, pen, sheet, report);
    let shape = &pen.input.shape;
    let place = spot_text(pen.input, l.at);
    let floor = sheet.floor();
    if report.everywhere || l.umbilic(floor) {
        let k = if l.mean().abs() <= 1e-6 * floor + 10.0 * l.noise { "0".into() } else { num(l.mean()) };
        pen.scene.note(format!("{place}: 臍点。どの向きの曲がり方も {k} で、主方向は決まりません"));
        return Ok(());
    }
    let main = l.principal();
    report.principal = Some((main.k, main.dir));
    let reach = 0.3 * sheet.extent;
    let flip = row.settings.on("flip", false);
    let mut graph: Vec<Vec<[f64; 2]>> = Vec::new();
    for family in 0..2 {
        let tone = family as u8 + 1;
        // 線の計算はいつも元の法線の向きなので、反対側に見ているときは組が入れ替わる
        let path: Path = if flip { lines::through(shape, l.flipped(), 1 - family, sheet) } else { lines::through(shape, *l, family, sheet) };
        pen.line(std::iter::once(&path.points[..]), Role::Main, tone, "");
        let (points, flat) = lines::section(shape, l, main.dir[family], reach);
        pen.line(std::iter::once(&points[..]), Role::Result, tone, ["e₁ の法断面", "e₂ の法断面"][family]);
        graph.push(flat);
        pen.arrow(Role::Main, tone, ["e₁", "e₂"][family], l.p, scaled(main.dir[family], 0.6 * arrow_length(sheet)));
    }
    if report.patch.is_none() {
        pen.arrow(Role::Main, 3, "n", l.p, scaled(l.n, 0.6 * arrow_length(sheet)));
    }
    // 丸めの誤差ほどの主曲率は 0 と書く
    let small = 1e-6 * l.size() + 10.0 * l.noise;
    let show = |k: f64| if k.abs() <= small { "0".into() } else { num(k) };
    let [k1, k2] = main.k;
    let product = if k1.abs() <= small || k2.abs() <= small { "0".into() } else { num(k1 * k2) };
    pen.scene.note(format!("{place}: 主曲率 k₁ = {}・k₂ = {}（ガウス曲率 {product}・平均曲率 {}）", show(k1), show(k2), show(l.mean())));
    pen.scene.graphs.push(sections(&graph, reach));
    Ok(())
}

/// 2 つの法断面を、横（主方向に沿った長さ）・縦（法線の向きの高さ）で並べたグラフ
fn sections(curves: &[Vec<[f64; 2]>], reach: f64) -> MiniSeries {
    const N: usize = 120;
    let xs: Vec<f64> = (0..=N).map(|k| reach * (2.0 * k as f64 / N as f64 - 1.0)).collect();
    let names = ["e₁ の向き", "e₂ の向き"];
    let mut series = vec![Series { name: "".into(), ys: vec![0.0; xs.len()] }];
    series.extend(curves.iter().zip(names).map(|(c, name)| {
        let ys = xs.iter().map(|x| c.windows(2).find(|w| w[0][0] <= *x && *x <= w[1][0]).map_or(f64::NAN, |w| w[0][1] + (x - w[0][0]) / (w[1][0] - w[0][0]).max(1e-300) * (w[1][1] - w[0][1]))).collect();
        Series { name: name.into(), ys }
    }));
    series[0].name = "接平面".into();
    MiniSeries { title: "法断面（横: 主方向に沿った長さ、縦: 法線の側の高さ）".into(), xs, series, ..Default::default() }
}

// ---------------------------------------------------------------------------
// 矢印を運ぶ
// ---------------------------------------------------------------------------

/// 運ぶ曲線（欄の式か、測地線の多角形）
fn track_of(row: &Row, input: &Input, sheet: &Sheet, spot: State, samples: usize) -> Result<Track, String> {
    let shape = &input.shape;
    let dims = input.names.len();
    let joined = input.names.join(", ");
    if row.settings.text("path") == Some("polygon") {
        let corners = match row.settings.text("corners").filter(|t| !t.trim().is_empty()) {
            Some(text) => {
                let parts = split_args(text).ok_or("角の欄の括弧が合いません")?;
                parts
                    .iter()
                    .map(|a| {
                        let v = row.numbers(&a.text, "角")?;
                        (v.len() == dims).then(|| [v[0], v[1], v.get(2).copied().unwrap_or(0.0)]).ok_or(format!("角は ({joined}) の組をカンマで並べてください"))
                    })
                    .collect::<Result<Vec<_>, String>>()?
            }
            None => around_spot(input, sheet, spot, 3, 0.25)?,
        };
        if corners.len() < 3 {
            return Err(format!("角は 3 つ以上、({joined}) の組をカンマで並べてください"));
        }
        return transport::polygon(shape, &corners, samples);
    }
    let end = |key: &str, default: f64| -> Result<f64, String> {
        row.settings.text(key).filter(|t| !t.trim().is_empty()).map_or(Ok(default), |t| row.number(t, "t の範囲"))
    };
    let (from, to) = (end("from", 0.0)?, end("to", TAU)?);
    if from == to {
        return Err("t の範囲の始まりと終わりが同じです".into());
    }
    let Some(text) = row.settings.text("curve").filter(|t| !t.trim().is_empty()) else {
        return Ok(Track { states: default_curve(input, sheet, spot, samples)?, corners: Vec::new() });
    };
    let progs = row.program(text, &["t"]).map_err(|e| match e.split_once("（使える変数:") {
        Some((head, _)) => format!("{head}（曲線の文字は t。ほかの文字はスライダーの行を足してください）"),
        None => e,
    })?;
    if progs.len() != dims {
        return Err(format!("曲線は ({joined}) の {dims} つの成分を t の式で書いてください（今は {} 成分）", progs.len()));
    }
    let ts: Vec<f64> = (0..=samples).map(|k| from + (to - from) * k as f64 / samples as f64).collect();
    let mut cols = vec![vec![0.0; ts.len()]; 3];
    progs.iter().zip(&mut cols).for_each(|(p, c)| p.eval_batch_real(&[&ts], c));
    let states = (0..ts.len()).map(|k| [cols[0][k], cols[1][k], cols[2][k]]);
    let states = states.map(|s| shape.settle(s)).collect::<Option<Vec<_>>>();
    states.map(|states| Track { states, corners: Vec::new() }).ok_or_else(|| {
        if shape.is_param() { "曲線の値が決まらない所があります（t の範囲を直してください）".into() } else { "曲線が面から離れすぎています（面の近くを通る (x, y, z) の式にしてください。近くの面の上へ寄せて運びます）".to_string() }
    })
}

/// 選んだ点のまわりの点（正多角形の角・円）
fn around_spot(input: &Input, sheet: &Sheet, spot: State, n: usize, share: f64) -> Result<Vec<State>, String> {
    let l = input.shape.local(spot).ok_or("選んだ点で法線が決まりません（曲線を式で書いてください）")?;
    // 強く曲がる所では、法線が回りすぎない大きさに
    let r = (share * sheet.extent).min(1.2 / sheet.bent(&l));
    (0..n)
        .map(|k| {
            let (s, c) = (TAU * k as f64 / n as f64).sin_cos();
            input.shape.moved(&l, scaled(plus(scaled(l.e, c), s, l.g), r)).ok_or_else(|| "選んだ点のまわりに曲線を作れません（曲線を式で書いてください）".into())
        })
        .collect()
}

/// 欄が空のときの曲線: 範囲の端が 1 点に集まる面（球など）はそのまわりの一周、ほかは選んだ点のまわりの円
fn default_curve(input: &Input, sheet: &Sheet, spot: State, samples: usize) -> Result<Vec<State>, String> {
    if let Kind::Param { range, periodic, .. } = &input.shape.kind {
        if let Some((k, _)) = lines::poles(&input.shape).into_iter().find(|(k, _)| periodic[1 - k]) {
            let o = range[1 - k];
            return Ok((0..=samples)
                .map(|j| {
                    let mut s = [0.0; 3];
                    s[k] = spot[k];
                    s[1 - k] = o.0 + (o.1 - o.0) * j as f64 / samples as f64;
                    s
                })
                .collect());
        }
    }
    let mut ring = around_spot(input, sheet, spot, samples, 0.2)?;
    ring.push(ring[0]);
    Ok(ring)
}

fn carried(row: &Row, pen: &mut Pen, sheet: &Sheet, spot: State, report: &mut Report) -> Result<(), String> {
    let input = pen.input;
    let shape = &input.shape;
    let samples = if row.coarse { transport::SAMPLES / 4 } else { transport::SAMPLES };
    let track = track_of(row, input, sheet, spot, samples)?;
    let start = row.settings.number("dir", 0.0).to_radians();
    let c = transport::carry(shape, &track, start)?;
    let last = c.path.len() - 1;
    let reach = 0.55 * arrow_length(sheet).min(0.6 * c.gone[last]);
    let line: Vec<(V3, V3)> = c.path.iter().map(|l| (l.p, l.n)).collect();
    pen.line(std::iter::once(&line[..]), Role::Main, 4, "運ぶ曲線");
    if !track.corners.is_empty() {
        pen.scene.point(Layer::new(Role::Main, &track.corners.iter().map(|k| pen.at(c.path[*k].p, c.path[*k].n)).collect::<Vec<_>>()).tone(4));
    }
    // 途中の矢印（薄い）・初めの矢印・動く矢印
    let up = 2.0 * pen.lift;
    let place = |k: usize| (plus(c.path[k].p, up, c.path[k].n), scaled(c.vectors[k], reach));
    let ghosts: Vec<(V3, V3)> = (1..16).map(|j| place(j * last / 16)).collect();
    let (first, end) = (place(0), place(last));
    for (p, v) in ghosts {
        pen.arrow(Role::Faint, 3, "", p, v);
    }
    pen.arrow(Role::Aux, 3, "はじめ", first.0, first.1);
    pen.arrow(Role::Result, 0, "", end.0, end.1);
    let moving = pen.scene.arrows.len() - 1;

    // ▶: 等しい長さずつ進むコマ
    const COUNT: usize = 96;
    let count = if row.coarse { COUNT / 4 } else { COUNT };
    let stops: Vec<usize> = (0..=count).map(|j| if j == count { last } else { c.gone.partition_point(|g| *g < c.gone[last] * j as f64 / count as f64).min(last) }).collect();
    report.bearing = bearings(&c);
    let still: Vec<f64> = pen.scene.arrows.iter().flat_map(|a| [a.from, a.to]).flatten().collect();
    let mut data = Vec::with_capacity(still.len() * stops.len());
    for &k in &stops {
        let at = data.len();
        data.extend_from_slice(&still);
        let (p, v) = place(k);
        let ends = [(input.place)(p), (input.place)(plus(p, 1.0, v))];
        ends.into_iter().flatten().enumerate().for_each(|(j, x)| data[at + 6 * moving + j] = x);
    }
    let times: Vec<f64> = stops.iter().map(|k| c.gone[*k]).collect();
    let texts = stops.iter().map(|&k| format!("進んだ長さ {}・矢印は進む向きから {}", num(c.gone[k]), degrees(report.bearing[k]))).collect();
    pen.scene.frames = Some(Frames { name: "進んだ長さ".into(), times, at: count, tracks: vec![FrameTrack { target: Target::Arrows, part: Part::All, data }], texts });
    let every = (last / 240).max(1);
    let shown: Vec<usize> = (0..=last).step_by(every).collect();
    pen.scene.graphs.push(MiniSeries {
        title: "矢印の、進む向きから測った角度（度）".into(),
        xs: shown.iter().map(|k| c.gone[*k]).collect(),
        series: vec![Series { name: String::new(), ys: shown.iter().map(|k| report.bearing[*k]).collect() }],
        follow: Follow::Frames,
        ..Default::default()
    });

    match (c.closed, c.angle) {
        (Closed::Yes, Some(angle)) => {
            report.angle = Some(angle);
            arc(pen, &c, angle, 0.45 * reach);
            compared(pen, &track, &c, angle, row.coarse, report);
        }
        (Closed::Reversed, _) => pen.scene.note("一周すると面の裏側に出ます（表と裏の区別が無い面）。角度の向きが決まらないので、ずれは比べられません"),
        _ => pen.scene.note("曲線が始点に戻らないので、一周のずれは出ません（閉じた曲線にすると、囲んだ所の曲率の積分と比べられます）"),
    }
    Ok(())
}

/// 初めの矢印から終わりの矢印への角度の弧
fn arc(pen: &mut Pen, c: &Carried, angle: f64, r: f64) {
    let l = &c.path[0];
    let side = cross(l.n, c.vectors[0]);
    let points: Vec<V3> = (0..=48)
        .map(|k| {
            let (s, x) = (angle * k as f64 / 48.0).sin_cos();
            (pen.input.place)(plus(plus(plus(l.p, 2.0 * pen.lift, l.n), r * x, c.vectors[0]), r * s, side))
        })
        .collect();
    pen.scene.line(Layer::new(Role::Result, &points).named("角度のずれ"));
}

/// 囲んだ所の積分。曲線が同じなら（初めの向きだけを動かしている間など）、覚えたものを使う
fn enclosed(input: &Input, track: &Track, coarse: bool) -> Inside {
    use crate::timing::{digest, resume, save, Resumed};
    let key = digest(&[&"囲んだ所", &input.key, &track.states, &coarse]);
    let found = match resume::<Inside>(&key) {
        Resumed::Done(i) => i,
        _ => transport::inside(&input.shape, track, coarse),
    };
    save(&key, found, true);
    found
}

/// 一周のずれと、囲んだ所の曲率の積分を並べた文
fn compared(pen: &mut Pen, track: &Track, c: &Carried, angle: f64, coarse: bool, report: &mut Report) {
    // 丸めの誤差ほどのずれは 0 と書く
    let tidy = |v: f64| if v.abs() < 5e-7 { 0.0 } else { v };
    let shown = tidy(angle);
    pen.scene.note(format!("一周の角度のずれ: {} ラジアン（{}）", num(shown), degrees(shown.to_degrees())));
    match enclosed(pen.input, track, coarse) {
        Inside::Sum { curvature, area, tip } => {
            report.integral = Some((curvature, area));
            let turns = ((curvature - angle) / TAU).round();
            let gap = (curvature - angle - TAU * turns).abs();
            let same = match turns {
                _ if tip => format!("。囲んだ所のとがった点に、残りの {} が集まっています", num(tidy(transport::wrapped(angle - curvature)))),
                _ if gap > 1e-3 * (1.0 + curvature.abs()) => format!("・ずれとの差は {}（数値の誤差が大きい所です）", num(gap)),
                0.0 => "・ずれと等しい".into(),
                t => format!("・ずれとの差は 2π の {} 倍（矢印の向きは同じ）", num(-t)),
            };
            pen.scene.note(format!("囲んだ所（面積 {}）の曲率の積分 ∬K dA = {}{same}", num(area.abs()), num(tidy(curvature))));
            if area < 0.0 {
                pen.scene.note("囲んだ所を右に見て回るので、積分は符号を反対に数えています");
            }
            if !track.corners.is_empty() {
                report.angles = transport::interior(c, &track.corners, area > 0.0);
                let sum: f64 = report.angles.iter().sum();
                let flat = (track.corners.len() as f64 - 2.0) * 180.0;
                pen.scene.note(format!("角の和 {}（平らな面なら {}。差 {}）", degrees(sum.to_degrees()), degrees(flat), degrees(sum.to_degrees() - flat)));
            }
        }
        Inside::Around => pen.scene.note("この曲線は面の一部を囲んでいません（筒・ドーナツを一回りする曲線）。囲んだ所の積分とは比べられません"),
        Inside::Unknown => pen.scene.note("囲んだ所の曲率の積分は、数値では決められません"),
    }
}

/// 進む向きから測った矢印の角度（度。続けてつないだもの）
fn bearings(c: &Carried) -> Vec<f64> {
    let mut out: Vec<f64> = Vec::with_capacity(c.path.len());
    for ((l, v), t) in c.path.iter().zip(&c.vectors).zip(&c.ahead) {
        let a = transport::angle_between(*t, *v, l.n);
        let a = out.last().map_or(a, |b| b + transport::wrapped(a - b));
        out.push(a);
    }
    out.iter().map(|a| if a.abs() < 5e-7 { 0.0 } else { a.to_degrees() }).collect()
}

// ---------------------------------------------------------------------------
// 文
// ---------------------------------------------------------------------------

fn arrow_length(sheet: &Sheet) -> f64 {
    0.16 * sheet.extent
}

/// ガウス曲率の、0 とみなす大きさ
fn curvature_noise(l: &Local, sheet: &Sheet) -> f64 {
    (1e-6 * l.size().max(1e-3 * sheet.floor()) + 20.0 * l.noise) * l.size().max(1e-3 * sheet.floor())
}

/// 有効数字 5 桁の数
fn num(v: f64) -> String {
    let a = v.abs();
    if !v.is_finite() {
        return "値なし".into();
    }
    if a < 1e-12 {
        return "0".into();
    }
    let trim = |t: String| if t.contains('.') { t.trim_end_matches('0').trim_end_matches('.').to_string() } else { t };
    let text = if (1e-3..1e6).contains(&a) { trim(format!("{v:.*}", (4.0 - a.log10().floor()).clamp(0.0, 7.0) as usize)) } else { crate::sci2(v) };
    let text = if v < 0.0 && !text.starts_with(['-', '−']) { format!("-{text}") } else { text };
    text.replace('-', "−")
}

fn degrees(v: f64) -> String {
    let r = (v * 100.0).round() / 100.0;
    format!("{}°", num(if r == 0.0 { 0.0 } else { r }))
}

fn point_text(p: V3) -> String {
    let r = p.map(|v| (v * 1e4).round() / 1e4);
    format!("({}, {}, {})", num(r[0]), num(r[1]), num(r[2]))
}

/// 「(u, v) = (1.2, 0)」
fn spot_text(input: &Input, at: State) -> String {
    let names: Vec<String> = input.names.iter().map(|n| pretty(n)).collect();
    let values: Vec<String> = at[..names.len()].iter().map(|v| num((v * 1e4).round() / 1e4)).collect();
    format!("({}) = ({})", names.join(", "), values.join(", "))
}

fn pretty(name: &str) -> String {
    match name {
        "theta" => "θ".into(),
        "phi" => "φ".into(),
        n => n.into(),
    }
}
