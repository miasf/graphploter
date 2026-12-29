//! 複素数の曲線 $f(z,w)=0$ の、原点の特異点のまわりを見る（行の下の「特異点のまわりを見る」と ⚙）。
//!
//! | 見せ方（⚙ の `germv`） | 図 |
//! |---|---|
//! | `link` 球面で切る | 球面 $\lvert z\rvert^2+\lvert w\rvert^2=\varepsilon^2$ との交わりの立体射影（[`super::link`]） |
//! | `loops` 値をずらす | 曲面 $f=c$ と、$c\to0$ で点に縮む輪 |
//! | `blow` 方向で開く | $w=uz$（$z=vw$）を入れた、余分な直線と本来の曲線（[`super::blowup`]）。実数の曲線 $f(x,y)=0$ でも |
//! | `page` 偏角の面 | 球面の上の $\arg f=\theta$ の面。どの $\theta$ でも縁は同じ輪 |
//!
//! - 式のまま書いた行も同じ図になる: $f=0,\ \lvert z\rvert^2+\lvert w\rvert^2=\varepsilon^2$・$\arg f=\theta$ か $f/\lvert f\rvert=e^{i\theta}$ と球面・$f=c$（`loops` はこの行の c を使う）
//! - 4 次元の図では、立体射影した先を「極と直交する 3 次元の空間」に置き、軸と同じ変換（[`crate::equation::Space::view`]）で写す
//! - ミルナー数 $\mu$ は、重なりの並び（開いて数える。厳密）・$f=f_z=0$ の交わりの数・縮む輪の数・面の形の、別々の計算を突き合わせる。
//!   食い違えば、そう書く
//! - どの見せ方でも、文の数は、スライダー・⚙ の値で変わらない

use std::cell::RefCell;

use fieldnum::links::{self, flat, leaned, Loop, Point, Poly2};
use fieldnum::milnor::{self, gauss, page, Seed, Vanishing, Why};
use num_complex::Complex64;

use super::blowup::{self, Chart, Opened};
use super::germ::{Cx, Local};
use super::link::{self, Terms};
use super::words::{self, decimal, number};
use super::zeros::{self, Zeros};
use crate::exact::mpoly::MPoly;
use crate::parser::{BinOp, Expr};
use crate::functions::Func;
use crate::scene::{Act, Action, Knob, Layer, Role, Scene, BREAK, P3};
use crate::views::{Row, Shaped};

const ON: &str = "germ";
const MODE: &str = "germv";
const RADIUS: &str = "germr";
const SIZE: &str = "germc";
const TURN: &str = "germa";
const ANGLE: &str = "germt";
const CHART: &str = "germu";
const STAGE: &str = "germk";
/// 続けて開く回数の上限（孤立していれば、もっと前に終わる）
const DEEPEST: u32 = 200;

/// 見る曲線
#[derive(Debug, Clone)]
pub(super) struct Target {
    pub vars: [String; 2],
    pub terms: Terms,
    /// 係数が有理数なら、厳密な式
    pub poly: Option<MPoly>,
    /// 文字が複素数か（実数の曲線では、方向で開くだけ）
    pub complex: bool,
    /// 行に球面も書いてあるときの、その半径（正でなければ None）
    pub ball: Option<Option<f64>>,
    /// スライダーを使うか
    pub sliding: bool,
}

thread_local! {
    static TARGET: RefCell<Option<Target>> = const { RefCell::new(None) };
    /// 縮む輪の元（式と向きの文, 元）。スライダーで c の大きさだけが変わる間、作り直さない
    static SEEDS: RefCell<Vec<(String, Result<Seed, Why>)>> = const { RefCell::new(Vec::new()) };
    static OPENED: RefCell<Vec<(String, Option<Opened>)>> = const { RefCell::new(Vec::new()) };
}

/// 今の行の曲線を覚える（[`super::study`] が、行を読んだ所で呼ぶ）
pub(super) fn remember(row: &Row, vars: &[String; 2], e: &Expr, complex: bool, ball: Option<Option<f64>>) {
    let read = || {
        let terms = link::polynomial(e, vars, row.params)?;
        let poly = words::with_values(e, vars, row.params);
        let t = Target { vars: vars.clone(), terms, poly, complex, ball, sliding: super::sliding(row, e, vars) };
        offered(row, &t, e).then_some(t)
    };
    let found = read();
    TARGET.with(|t| *t.borrow_mut() = found);
}

pub(super) fn forget() {
    TARGET.with(|t| t.borrow_mut().take());
}

fn low(t: &Terms) -> bool {
    t.keys().any(|k| k.0 + k.1 < 2)
}

/// ボタンを出す行か。スライダーの値で出入りしないように、式の形で決める
fn offered(row: &Row, t: &Target, e: &Expr) -> bool {
    if t.ball.is_some() {
        // 3D・2D では、行そのものがもう立体射影の図
        return row.space.dims >= 4;
    }
    if t.complex {
        return t.terms.keys().any(|k| k.0 + k.1 > 1);
    }
    if t.terms.is_empty() || low(&t.terms) {
        return false;
    }
    let mut moved = row.params.clone();
    moved.values_mut().for_each(|v| *v += 0.37);
    !t.sliding || link::polynomial(e, &t.vars, &moved).is_some_and(|m| !low(&m))
}

fn mode(row: &Row, t: &Target) -> &'static str {
    if !t.complex {
        return "blow";
    }
    if t.ball.is_some() {
        return "link";
    }
    match row.settings.text(MODE).map(str::trim) {
        Some("loops") => "loops",
        Some("blow") => "blow",
        Some("page") => "page",
        _ => "link",
    }
}

/// 行の絵に、ボタンか、選んだ見せ方の図を足す
pub(super) fn attach(row: &Row, feature: &'static str, shaped: Shaped) -> (&'static str, Shaped) {
    let Some(t) = TARGET.with(|t| t.borrow_mut().take()) else { return (feature, shaped) };
    if matches!(shaped, Shaped::Each(_)) {
        return (feature, shaped);
    }
    let on = row.settings.on(ON, false);
    let button = Action {
        label: if on { "特異点のまわりをしまう" } else { "特異点のまわりを見る" }.into(),
        what: Act::Set(ON.into(), if on { "false" } else { "true" }.into()),
    };
    // ⚙ に、今の見せ方と、選べるか（0 なら、この行の形で決まる）
    let knob = Knob { key: ON, name: mode(row, &t).into(), value: f64::from(u8::from(t.complex && t.ball.is_none())), slider: None };
    if on {
        let made = crate::expand::isolated(|| drawn(row, &t));
        return ("singular", match made {
            (None, mut s) => {
                s.actions.push(button);
                s.knobs.push(knob);
                Shaped::Scene(s)
            }
            (Some(text), mut s) => {
                s.actions.push(button);
                s.knobs.push(knob);
                Shaped::Recast(text, s)
            }
        });
    }
    let add = |mut s: Scene| {
        s.actions.push(button.clone());
        s.knobs.push(knob.clone());
        s
    };
    match shaped {
        Shaped::No => ("singular", Shaped::Over(add(Scene::default()))),
        Shaped::Over(s) => (feature, Shaped::Over(add(s))),
        Shaped::Scene(s) => (feature, Shaped::Scene(add(s))),
        Shaped::Recast(x, s) => (feature, Shaped::Recast(x, add(s))),
        Shaped::Rewrite(x) => (feature, Shaped::Recast(x, add(Scene::default()))),
        other => (feature, other),
    }
}

/// 4 次元の座標が要らない見せ方なら、その図（次元が足りない行の誤りの代わり）
pub(super) fn alone(row: &Row) -> Option<Scene> {
    let t = TARGET.with(|t| t.borrow_mut().take())?;
    let on = row.settings.on(ON, false) && matches!(mode(row, &t), "link" | "page");
    on.then(|| attach_scene(row, t)).flatten()
}

fn attach_scene(row: &Row, t: Target) -> Option<Scene> {
    TARGET.with(|x| *x.borrow_mut() = Some(t));
    match attach(row, "", Shaped::No).1 {
        Shaped::Scene(s) => Some(s),
        _ => None,
    }
}

/// 図（書き直した行の文があれば、その行の図に重ねる絵）
fn drawn(row: &Row, t: &Target) -> (Option<String>, Scene) {
    match mode(row, t) {
        "loops" => loops(row, t),
        "blow" => blow(row, t),
        "page" => {
            let theta = row.settings.number(ANGLE, 0.0);
            (None, match refused(t) {
                Some(why) => refusal("偏角のそろった面", ["面", "面の形", "縁", "立体射影"], &why),
                None => pages(row, t, theta, chosen(row)),
            })
        }
        _ => (None, cut(row, t)),
    }
}

/// どの文も「見出し: …」の形にして、文の数をそろえる
fn refusal(kind: &str, heads: [&str; 4], why: &str) -> Scene {
    let mut s = Scene::new(kind);
    for (k, h) in heads.iter().enumerate() {
        s.note(if k == 0 { format!("{h}: {why}") } else { format!("{h}: ありません") });
    }
    s
}

fn numeric(t: &Terms) -> Poly2 {
    Poly2::new(&t.iter().map(|(k, c)| (k.0, k.1, [c.re, c.im])).collect::<Vec<_>>())
}

fn local(t: &Target) -> Option<Local> {
    if let Some(p) = &t.poly {
        return Some(blowup::local(p));
    }
    // 複素数の係数は、書いてある小数の分数で
    let part = |v: f64| crate::exact::num::rat_of_literal(v).map(crate::exact::algebraic::QRad::rational);
    t.terms.iter().map(|(k, c)| Some((vec![k.0 as u32, k.1 as u32], Cx { re: part(c.re)?, im: part(c.im)? }))).collect()
}

/// 全部開いた結果（同じ式は覚えておく）
fn opened(t: &Target) -> Option<Opened> {
    let key = format!("{:?}", t.terms);
    if let Some(o) = OPENED.with(|o| o.borrow().iter().find(|x| x.0 == key).map(|x| x.1.clone())) {
        return o;
    }
    let found = local(t).and_then(|p| blowup::opened(&p, DEEPEST));
    OPENED.with(|o| {
        let mut o = o.borrow_mut();
        if o.len() >= super::REMEMBERED {
            o.remove(0);
        }
        o.push((key, found.clone()));
    });
    found
}

/// 原点の特異点を見られないわけ
fn refused(t: &Target) -> Option<String> {
    let names = t.vars.clone().map(|v| crate::expand::screen_name(&v));
    if t.terms.is_empty() {
        return Some("いつも f = 0 なので、曲線ではありません".into());
    }
    if let Some(c) = t.terms.get(&(0, 0)) {
        let value = if c.im == 0.0 { decimal(c.re) } else { format!("{} + ({})i", decimal(c.re), decimal(c.im)) };
        let other = match t.poly.as_ref().map(|p| super::singular_zeros(p, !t.complex)) {
            Some(Zeros::Points(p)) if p.is_empty() => "この曲線に特異点はありません".into(),
            Some(Zeros::Points(p)) => format!("この曲線の特異点は {}。その点が原点に来るように、文字をずらして書いてください", super::listed(&p)),
            _ => "見る点が原点に来るように、文字をずらして書いてください".into(),
        };
        return Some(format!("f(0, 0) = {value} で 0 でないので、原点はこの曲線の上にありません。{other}"));
    }
    if let Some(p) = &t.poly {
        let g = (0..2).try_fold(p.clone(), |g, k| zeros::common(&g, &zeros::partial(p, k)))?;
        if g.as_constant().is_none() && !g.t.keys().any(|e| e.iter().all(|k| *k == 0)) {
            let g = zeros::squarefree(&g).unwrap_or(g);
            return Some(format!("原点の特異点は孤立していません（{} = 0 の点が全部特異点）。重なった成分を 1 つにした式で見てください", words::plain(&g, &names)));
        }
    } else if milnor::milnor_number(&numeric(&t.terms)) == Err(Why::Loose) {
        return Some("原点の特異点が孤立していると確かめられません（重なった成分があるようです）".into());
    }
    None
}

/// μ の文: 別々の計算の答えを並べる
struct Numbers {
    opened: Option<Opened>,
    /// f = f_z = 0 の交わりの重なりから
    crossing: Option<usize>,
}

impl Numbers {
    fn of(t: &Target) -> Numbers {
        Numbers { opened: opened(t), crossing: milnor::milnor_number(&numeric(&t.terms)).ok() }
    }

    fn milnor(&self) -> Option<u64> {
        self.opened.as_ref().map(Opened::milnor).or(self.crossing.map(|m| m as u64))
    }

    /// 今の図から数えた μ（`own`。`by` は数え方）と突き合わせた文
    fn told(&self, own: Option<i64>, by: &str) -> String {
        let mut said: Vec<(String, i64)> = own.map(|m| (by.to_string(), m)).into_iter().collect();
        if let Some(o) = &self.opened {
            said.push((format!("開いて出る重なりから 2δ − r + 1 = 2·{} − {} + 1", o.delta(), o.branches), o.milnor() as i64));
        }
        if let Some(m) = self.crossing {
            said.push(("偏微分との交わりの重なりから".into(), m as i64));
        }
        let Some(first) = said.first().map(|s| s.1) else { return "μ: 決められませんでした".into() };
        let list = said.iter().map(|(h, m)| format!("{h} = {m}")).collect::<Vec<_>>().join("、");
        if said.iter().all(|s| s.1 == first) {
            format!("μ（ミルナー数）= {first}。{}の計算で同じ: {list}", if said.len() > 1 { format!("{} 通り", said.len()) } else { "1 通りだけ".into() })
        } else {
            format!("μ（ミルナー数）: 計算が合わないので、決められません（{list}）")
        }
    }
}

/// 画面に写す道具
struct Lens<'a, 'b> {
    row: &'a Row<'b>,
    view: Option<crate::mesh::View>,
}

impl<'a, 'b> Lens<'a, 'b> {
    fn new(row: &'a Row<'b>) -> Lens<'a, 'b> {
        let view = (row.space.dims >= 4).then(|| row.space.view(0.0));
        if let Some(v) = &view {
            crate::mesh::note_placed(v);
        }
        Lens { row, view }
    }

    /// $\mathbb C^2=\mathbb R^4$ の点
    fn at(&self, p: Point) -> P3 {
        let q = [p[0][0], p[0][1], p[1][0], p[1][1]];
        let Some(v) = &self.view else { return self.row.place(&q) };
        let own: Vec<f64> = (0..self.row.space.dims).map(|k| q.get(k).copied().unwrap_or(0.0)).collect();
        let mut out = v.apply(&own);
        if self.row.flat {
            out[2] = 0.0;
        }
        out
    }

    /// 半径 r の球面の点の、極 rn からの立体射影
    fn stereo(&self, p: Point, n: Point, r: f64) -> P3 {
        match &self.view {
            Some(_) => self.at(leaned(p, n, r)),
            None => self.row.place(&flat(p, n, r)),
        }
    }
}

/// ⚙ で決めた球面の半径
fn chosen(row: &Row) -> Option<f64> {
    Some(row.settings.number(RADIUS, 0.0)).filter(|r| *r > 0.0)
}

/// 特異点のまわりの形が出る球面の半径: 重みのそろう式は 1、ほかは、輪の本数が枝の数と同じになるまで半分に
fn small(t: &Target, f: &Poly2, branches: Option<usize>, stop: &dyn Fn() -> bool) -> f64 {
    let mut r = 1.0;
    let Some(n) = branches.filter(|_| !link::weighted(&t.terms)) else { return if link::weighted(&t.terms) { 1.0 } else { 0.25 } };
    let good = |r: f64| links::link(f, r, stop).is_some_and(|l| l.len() == n);
    for _ in 0..12 {
        if stop() || good(r) && good(0.5 * r) && good(0.25 * r) {
            break;
        }
        r *= 0.5;
    }
    r
}

/// 行の図（本来の曲線・立体射影の輪）と、まつわり数の確かめ
fn cut(row: &Row, t: &Target) -> Scene {
    let heads = ["成分の数", "絡み数", "立体射影", "まつわり数の積分"];
    let kind = "絡み目（複素数の曲線と球面の交わりの立体射影）";
    if let Some(why) = refused(t) {
        return refusal(kind, heads, &why);
    }
    let f = numeric(&t.terms);
    let job = crate::timing::job();
    let stop = || job.out_of_time();
    let all = Numbers::of(t);
    let branches = all.opened.as_ref().map(|o| o.branches);
    let r = match t.ball {
        Some(None) => return refusal(kind, heads, "球面の半径が正でないので、交わりの曲線はありません"),
        Some(Some(r)) => r,
        None => chosen(row).unwrap_or_else(|| small(t, &f, branches, &stop)),
    };
    let lens = Lens::new(row);
    let (mut s, loops) = link::picture(&t.terms, r, &t.vars, &|p, n| lens.stereo(p, n, r));
    let Some((loops, flat)) = loops else {
        s.note("まつわり数の積分: 曲線をたどれなかったので、していません");
        return s;
    };
    let last = match flat.len() {
        0 | 1 => "まつわり数の積分: 成分が 2 本ないので、ありません".into(),
        n => {
            let thin = |l: &Vec<[f64; 3]>| -> Vec<[f64; 3]> { let k = l.len().div_ceil(360); l.iter().step_by(k.max(1)).copied().collect() };
            let thin: Vec<Vec<[f64; 3]>> = flat.iter().map(thin).collect();
            let mut worst: f64 = 0.0;
            let mut list = Vec::new();
            for a in 0..n {
                for b in a + 1..n {
                    let v = gauss::integral(&thin[a], &thin[b]);
                    worst = worst.max(links::linking(&flat[a], &flat[b]).map_or(f64::INFINITY, |k| (v - k as f64).abs()));
                    list.push(format!("{v:.3}").replace('-', "−"));
                }
            }
            list.dedup();
            let more = if list.len() > 6 { format!("{}, …", list[..6].join(", ")) } else { list.join(", ") };
            format!("まつわり数の積分: {more}（図の交わりを数えた絡み数と{}）", if worst < 0.02 { "同じ" } else { "合いません" })
        }
    };
    let size = match branches {
        Some(n) if n != loops.len() => format!("。球面の半径 {} は大きすぎます: 特異点のすぐそばでは {n} 本", decimal(r)),
        _ => String::new(),
    };
    s.note(format!("{last}。{}{size}", all.told(None, "")));
    s
}

/// 複素数の多項式の、実の 4 つの座標での連立の文
fn four(t: &Terms) -> String {
    let mut parts: [std::collections::BTreeMap<[u32; 4], f64>; 2] = Default::default();
    let choose = |n: usize, k: usize| (0..k).fold(1.0, |s, j| s * (n - j) as f64 / (j + 1) as f64);
    for ((i, j), c) in t {
        for a in 0..=*i {
            for b in 0..=*j {
                // (x+iy)^i (z+iw)^j の、y^a w^b の項
                let v = c * Complex64::i().powu((a + b) as u32) * choose(*i, a) * choose(*j, b);
                let key = [(i - a) as u32, a as u32, (j - b) as u32, b as u32];
                *parts[0].entry(key).or_default() += v.re;
                *parts[1].entry(key).or_default() += v.im;
            }
        }
    }
    parts
        .map(|p| {
            let mut out = String::new();
            for (e, c) in p.iter().rev().filter(|(_, c)| **c != 0.0) {
                out.push_str(if *c < 0.0 { "-" } else if out.is_empty() { "" } else { "+" });
                let mut now = vec![format!("{}", c.abs())];
                now.extend(["x", "y", "z", "w"].iter().zip(e).filter(|(_, k)| **k > 0).map(|(n, k)| if *k == 1 { n.to_string() } else { format!("{n}^({k})") }));
                out.push_str(&now.join("*"));
            }
            format!("{}=0", if out.is_empty() { "0" } else { &out })
        })
        .join(",")
}

/// 縮む輪（元は覚えておく）
fn shrinking(t: &Terms, c: Complex64, stop: &dyn Fn() -> bool) -> Result<Vanishing, Why> {
    let way = c / c.norm();
    let key = format!("{t:?} {:.12} {:.12}", way.re, way.im);
    let known = SEEDS.with(|s| s.borrow().iter().find(|x| x.0 == key).map(|x| x.1.clone()));
    let seed = match known {
        Some(s) => s,
        None => {
            let made = Seed::new(&numeric(t), [way.re, way.im], stop);
            // 時間切れで作れなかった分は、覚えない
            if !stop() {
                SEEDS.with(|s| {
                    let mut s = s.borrow_mut();
                    if s.len() >= super::REMEMBERED {
                        drop(s.remove(0));
                    }
                    s.push((key, made.clone()));
                });
            }
            made
        }
    };
    seed?.at(c.norm(), stop)
}

/// 値をずらした曲線 f = c の縮む輪
fn loops(row: &Row, t: &Target) -> (Option<String>, Scene) {
    // 行が f(z,w) = c の形なら、その c
    let own = t.terms.get(&(0, 0)).copied();
    let mut base = t.clone();
    base.terms.remove(&(0, 0));
    base.poly = t.poly.as_ref().map(|p| MPoly { n: p.n, t: p.t.iter().filter(|(e, _)| e.iter().any(|k| *k > 0)).map(|(e, c)| (e.clone(), c.clone())).collect() });
    let c = match own {
        Some(c) => -c,
        None => Complex64::from_polar(row.settings.number(SIZE, 1.0).abs(), row.settings.number(TURN, 0.0)),
    };
    let text = if own.is_some() {
        row.source.to_string()
    } else {
        let mut moved = base.terms.clone();
        if c.norm() > 0.0 {
            moved.insert((0, 0), -c);
        }
        four(&moved)
    };
    let mut s = Scene::default();
    let [head, other, how] = ["縮む輪", "μ", "数え方"];
    let whole = |s: &mut Scene, why: String| {
        s.note(format!("{head}: {why}"));
        s.note(format!("{other}: 上のわけで、ありません"));
        s.note(format!("{how}: 上のわけで、していません"));
    };
    if let Some(why) = refused(&base) {
        whole(&mut s, why);
        return (Some(text), s);
    }
    let all = Numbers::of(&base);
    let shown = complex_text(c);
    let from = if own.is_some() { "この行の値" } else { "⚙ の値" };
    let lens = Lens::new(row);
    let origin = [[0.0; 2]; 2];
    if c.norm() == 0.0 {
        s.point(Layer::new(Role::Result, &[lens.at(origin)]).named("縮みきった点"));
        s.note(format!("{head}: 今は c = 0（{from}）なので、{}特異点の 1 点に縮みきっています", all.milnor().map_or(String::new(), |m| format!("{m} 本とも"))));
        s.note(all.told(None, ""));
        s.note(format!("{how}: c を 0 から離すと、輪が出ます"));
        return (Some(text), s);
    }
    let job = crate::timing::job();
    match shrinking(&base.terms, c, &|| job.out_of_time()) {
        Ok(v) => {
            let mut size: f64 = 0.0;
            for (k, l) in v.loops.iter().enumerate() {
                let mut p: Vec<P3> = l.iter().map(|q| lens.at(*q)).collect();
                p.extend(p.first().copied());
                size = l.iter().fold(size, |m, q| m.max((q[0][0].powi(2) + q[0][1].powi(2) + q[1][0].powi(2) + q[1][1].powi(2)).sqrt()));
                s.line(Layer::new(Role::Result, &p).tone(k as u8 + 1).named(&format!("縮む輪 {}", k + 1)));
            }
            s.point(Layer::new(Role::Aux, &[lens.at(origin)]).named("特異点のあった所"));
            let count = if v.joined { format!("{} 本", v.loops.len()) } else { "決められません（葉が全部はつながりませんでした）".into() };
            s.note(format!("{head}: {count}（f = c の上の、c → 0 で 1 点に縮む輪の基。今の c = {shown} は{from}、特異点からいちばん遠い所まで ≈{}）", decimal(size)));
            s.note(all.told(v.joined.then_some(v.loops.len() as i64), "縮む輪の数"));
            s.note(format!("{how}: f = c を {} 枚の葉に分けると、葉の出会う所は {} 個。輪は {} − {} + 1 = {} 本", v.sheets, v.branches, v.branches, v.sheets, (v.branches + 1).saturating_sub(v.sheets)));
        }
        Err(why) => whole(&mut s, match why {
            Why::Large(t) => format!("c = {shown} は大きすぎて、途中の |c| ≈ {} で f がほかの特異な値に当たるので、この特異点の輪だけを運べません（|c| をそれより小さくしてください）", decimal(t)),
            Why::Loose => "原点の特異点が孤立していると確かめられません".into(),
            Why::Off => "原点が曲線の上にありません".into(),
            Why::Lost => "数値の計算がそろわなかったので、決められません".into(),
        }),
    }
    (Some(text), s)
}

fn complex_text(c: Complex64) -> String {
    let part = |v: f64| if v.abs() < 1e-12 * c.norm() { 0.0 } else { v };
    match (part(c.re), part(c.im)) {
        (a, 0.0) => decimal(a),
        (0.0, b) => format!("{}i", decimal(b)),
        (a, b) => format!("{} + ({})i", decimal(a), decimal(b)),
    }
}

/// 方向で開いた図
fn blow(row: &Row, t: &Target) -> (Option<String>, Scene) {
    let heads = ["開いた式", "交わり", "開く回数", "μ"];
    let kind = "方向で開いた図（余分な直線と本来の曲線）";
    if let Some(why) = refused(t) {
        return (None, refusal(kind, heads, &why));
    }
    let Some(o) = opened(t) else {
        return (None, refusal(kind, heads, "開く所の座標が平方根では書けないので、決められません"));
    };
    let [a, b] = t.vars.clone().map(|v| crate::expand::screen_name(&v));
    if o.steps.is_empty() {
        return (None, refusal(kind, heads, "原点で、この曲線はもうなめらかです（開く必要がありません）"));
    }
    let stage = (row.settings.number(STAGE, 1.0).round().max(1.0) as usize).min(o.steps.len());
    let step = &o.steps[stage - 1];
    let empty = |c: &blowup::Sheet| c.meets.as_ref().is_some_and(Vec::is_empty);
    let chart = match row.settings.text(CHART).map(str::trim) {
        Some("u") => Chart::Along,
        Some("v") => Chart::Across,
        _ => step.next.as_ref().map_or(if empty(&step.along) { Chart::Across } else { Chart::Along }, |n| n.0),
    };
    let sheet = if chart == Chart::Along { &step.along } else { &step.across };
    // この図の文字と、余分な直線
    let (names, line, put) = match chart {
        Chart::Along => ([a.clone(), "u".to_string()], a.clone(), format!("{b} = u{a}")),
        Chart::Across => (["v".to_string(), b.clone()], b.clone(), format!("{a} = v{b}")),
    };
    let mut s = Scene::default();
    let from = match stage {
        1 => String::new(),
        k => {
            let (c, at) = o.steps[k - 2].next.clone().unwrap_or((Chart::Along, Cx::zero()));
            let (p, q) = if c == Chart::Along { (Cx::zero(), at) } else { (at, Cx::zero()) };
            format!("{} 回目（{} 回目の図の点 {} を原点に移して）: ", k, k - 1, words::point(&[p, q]))
        }
    };
    let power = |m: u32| crate::rings::ring::raised(m as usize);
    let curve = words::shown(&sheet.strict, &names);
    s.note(format!("{from}{put} を入れると f = {line}{} · ({curve})。余分な直線 {line} = 0（原点が広がった線）と、本来の曲線 {curve} = 0", power(step.order)));
    let other = if chart == Chart::Along { &step.across } else { &step.along };
    s.note(match &sheet.meets {
        None => "交わり: 余分な直線との交わりの座標は、平方根では書けません".into(),
        Some(p) if p.is_empty() => format!("交わり: この図では、本来の曲線は余分な直線と交わりません（もう 1 枚の図 {} で交わる）", if chart == Chart::Along { format!("{a} = v{b}") } else { format!("{b} = u{a}") }),
        Some(p) => {
            let hidden = other.meets.as_ref().is_some_and(|q| q.iter().any(Cx::is_zero));
            format!("交わり: 本来の曲線は、余分な直線の {} = {} で交わる（原点を通る接線の向き）{}", if chart == Chart::Along { "u" } else { "v" }, p.iter().map(number).collect::<Vec<_>>().join(", "), if hidden { "。もう 1 枚の図にだけ写る向きもある" } else { "" })
        }
    });
    let orders = o.orders.iter().map(u32::to_string).collect::<Vec<_>>().join(", ");
    s.note(format!("開く回数: {} 回で、本来の曲線がなめらかになる（今は {stage} 回目）。開く点での重なりは {orders}、なめらかになった枝は {} 本", o.steps.len(), o.branches));
    s.note(if t.complex { Numbers::of(t).told(None, "") } else { format!("複素数まで広げて数えた {}", Numbers::of(t).told(None, "")) });
    // 前の回の余分な直線（同じ線に重なる図では、見えない）
    let before = (stage >= 2).then(|| o.steps[stage - 2].next.as_ref().map(|n| n.0)).flatten().filter(|c| *c != chart);
    let lens = Lens::new(row);
    let reach = row.view.iter().filter(|v| v.is_finite()).fold(1.0f64, |m, v| m.max(v.abs()));
    let mut exceptional = |first: bool, role: Role, name: String| {
        // first: 1 つ目の座標が 0 の線
        if !t.complex {
            let at = |v: f64| row.place(&if first { [0.0, v] } else { [v, 0.0] });
            let p: Vec<P3> = [-2.0, 2.0].map(|v| at(v * reach)).into();
            s.line(Layer::new(role, &p).named(&name));
            return;
        }
        // 複素数の直線は、4 次元の中の平面
        let at = |x: f64, y: f64| lens.at(if first { [[0.0; 2], [x * reach, y * reach]] } else { [[x * reach, y * reach], [0.0; 2]] });
        const N: usize = 8;
        let v = |k: usize| 2.0 * k as f64 / N as f64 - 1.0;
        let mut faces = Vec::new();
        let mut grid = Vec::new();
        for i in 0..=N {
            grid.extend((0..=N).map(|j| at(v(i), v(j))).chain([BREAK]).chain((0..=N).map(|j| at(v(j), v(i)))).chain([BREAK]));
            for j in 0..N {
                if i < N {
                    let c = [at(v(i), v(j)), at(v(i + 1), v(j)), at(v(i + 1), v(j + 1)), at(v(i), v(j + 1))];
                    faces.extend([c[0], c[1], c[2], c[0], c[2], c[3]]);
                }
            }
        }
        s.fill(Layer::new(role, &faces).named(&name));
        s.line(Layer::new(role, &grid));
    };
    exceptional(chart == Chart::Along, Role::Result, format!("余分な直線 {line} = 0（重なり {}）", step.order));
    if before.is_some() {
        exceptional(chart != Chart::Along, Role::Aux, format!("前の回の余分な直線 {} = 0", if chart == Chart::Along { "u" } else { "v" }));
    }
    let terms: Terms = sheet.strict.iter().map(|(e, c)| { let (x, y) = c.approx(); ((e[0] as usize, e[1] as usize), Complex64::new(x, y)) }).collect();
    let bare = terms.keys().all(|k| *k == (0, 0));
    if bare {
        s.kind = kind.into();
        return (None, s);
    }
    let text = if t.complex {
        four(&terms)
    } else {
        match blowup::rational(&sheet.strict) {
            Some(p) => format!("{}=0", words::engine(&p, &["x".to_string(), "y".to_string()])),
            None => {
                let mut out = String::new();
                for ((i, j), c) in &terms {
                    out.push_str(&format!("{}{}*x^({i})*y^({j})", if c.re < 0.0 { "-" } else { "+" }, c.re.abs()));
                }
                format!("0{out}=0")
            }
        }
    };
    (Some(text), s)
}

/// 偏角のそろった面
pub(super) fn pages(row: &Row, t: &Target, theta: f64, r: Option<f64>) -> Scene {
    let mut s = Scene::new("偏角のそろった面（球面の上の arg f = θ の立体射影）");
    let f = numeric(&t.terms);
    let job = crate::timing::job();
    let stop = || job.out_of_time();
    let all = Numbers::of(t);
    let branches = all.opened.as_ref().map(|o| o.branches);
    let r = r.unwrap_or_else(|| small(t, &f, branches, &stop));
    let lost = |s: &mut Scene, why: &str| {
        s.note(format!("面: {why}"));
        s.note("面の形: 決められません");
        s.note("縁: 決められません");
        s.note("立体射影: していません");
    };
    let Some(loops) = links::link(&f, r, &stop) else {
        lost(&mut s, "球面が曲線に接しているか、特異点を通っているので、作れません（半径を変えてください）");
        return s;
    };
    let mu = all.milnor();
    let mut made = None;
    for n in if row.coarse { vec![16] } else { vec![20, 32, 44] } {
        let Some(p) = page::page(&f, r, theta, n, &stop) else { break };
        let good = p.parts == 1 && p.rims.len() == loops.len() && mu.is_none_or(|m| p.euler == 1 - m as i64);
        made = Some((p, good));
        if good {
            break;
        }
    }
    let Some((p, good)) = made else {
        lost(&mut s, "時間切れで、作れませんでした");
        return s;
    };
    let n = links::pole(&loops, r);
    let lens = Lens::new(row);
    let at: Vec<P3> = p.points.iter().map(|q| lens.stereo(*q, n, r)).collect();
    let cut = 4.0 * row.view.iter().filter(|v| v.is_finite()).fold(r, |m, v| m.max(v.abs()));
    let near: Vec<bool> = p.points.iter().map(|q| flat(*q, n, r).iter().all(|v| v.abs() < cut)).collect();
    let faces: Vec<P3> = p.triangles.iter().filter(|t| t.iter().all(|v| near[*v as usize])).flat_map(|t| t.map(|v| at[v as usize])).collect();
    s.fill(Layer::new(Role::Main, &faces).named("偏角が θ の面"));
    rims(&mut s, &lens, &loops, n, r);
    let turn = theta / std::f64::consts::PI;
    s.note(format!("面: 半径 {} の球面の上の arg f = θ（今の θ = {} = {}π）", decimal(r), decimal(theta), decimal((turn * 1e6).round() / 1e6)));
    let holes = 2 - p.euler - p.rims.len() as i64;
    s.note(if good && holes >= 0 && holes % 2 == 0 {
        format!("面の形: 頂点 − 辺 + 面 = {}、縁 {} 本、取っ手 {} 個。{}", p.euler.to_string().replace('-', "−"), p.rims.len(), holes / 2, all.told(Some(1 - p.euler), "1 −（頂点 − 辺 + 面）"))
    } else if row.coarse {
        "面の形: 動かしている間は粗い面なので、止めてから数えます".into()
    } else {
        format!("面の形: 球面が大きいか、面が細かすぎるので、決められません（{}）", all.told(None, ""))
    });
    s.note(match branches {
        Some(b) if b != loops.len() => format!("縁: f = 0 の輪 {} 本。球面の半径 {} は大きすぎます: 特異点のすぐそばでは {b} 本", loops.len(), decimal(r)),
        _ => format!("縁: f = 0 の輪 {} 本。θ を変えても同じ輪", loops.len()),
    });
    s.note("立体射影: 面が射影の中心を通る θ のとき、面は無限の遠くまで広がります");
    s
}

fn rims(s: &mut Scene, lens: &Lens, loops: &[Loop], n: Point, r: f64) {
    for (k, l) in loops.iter().enumerate() {
        let mut p: Vec<P3> = l.iter().map(|q| lens.stereo(*q, n, r)).collect();
        p.extend(p.first().copied());
        s.line(Layer::new(Role::Result, &p).tone(k as u8 + 1).named(&if loops.len() > 1 { format!("縁 {}", k + 1) } else { "縁".into() }));
    }
}

/// 偏角をそろえた条件の行（左 − 右 = 0）: $\arg P=\theta$・$P/\lvert P\rvert=e^{i\theta}$ と球面。4 次元の図でも、この行の図そのもの
pub(super) fn page_row(row: &Row, eqs: &[Expr; 2], vars: &[String; 2]) -> Option<Scene> {
    let (p, side, ball) = [(0, 1), (1, 0)].into_iter().find_map(|(a, b)| {
        let (p, side) = direction(&eqs[a], vars)?;
        Some((p, side, link::radius(&eqs[b], vars, row.params)?))
    })?;
    let value = {
        let mut out = [Complex64::new(0.0, 0.0)];
        crate::eval::Program::compile_with(side.0, &[], row.params).ok()?.eval_batch(&[], &mut out);
        Some(out[0]).filter(|v| v.is_finite())?
    };
    let terms = link::polynomial(p, vars, row.params)?;
    let t = Target { vars: vars.clone(), poly: words::with_values(p, vars, row.params), terms, complex: true, ball: None, sliding: false };
    let kind = "偏角のそろった面（球面の上の arg f = θ の立体射影）";
    let heads = ["面", "面の形", "縁", "立体射影"];
    let no = |why: &str| Some(refusal(kind, heads, why));
    let Some(r) = ball else { return no("球面の半径が正でないので、ありません") };
    let theta = if side.1 {
        // arg の値は −π より大きく π 以下の実数
        if value.im != 0.0 || !(value.re > -std::f64::consts::PI - 1e-12 && value.re <= std::f64::consts::PI + 1e-12) {
            return no("arg の値は −π より大きく π 以下なので、この θ では点がありません（1 周させるには f/|f| = e^(iθ) と書いてください）");
        }
        value.re
    } else {
        if (value.norm() - 1.0).abs() > 1e-9 {
            return no("f/|f| の大きさはいつも 1 なので、点がありません");
        }
        value.arg()
    };
    if let Some(why) = refused(&t) {
        return no(&why);
    }
    Some(pages(row, &t, theta, Some(r)))
}

/// 条件の式から、向きを見る多項式と、相手の値（true なら偏角、false なら大きさ 1 の数）
fn direction<'a>(e: &'a Expr, vars: &[String; 2]) -> Option<(&'a Expr, (&'a Expr, bool))> {
    let Expr::Bin(BinOp::Sub, a, b) = e else { return None };
    let free = |e: &Expr| !super::letters(e).iter().any(|v| vars.contains(v));
    [(a, b), (b, a)].into_iter().filter(|(_, v)| free(v)).find_map(|(p, v)| match &**p {
        Expr::Call(Func::Arg, x) => Some((x.first()?, (&**v, true))),
        Expr::Bin(BinOp::Div, p, q) => match &**q {
            Expr::Call(Func::Abs, x) if x.first() == Some(&**p) => Some((&**p, (&**v, false))),
            _ => None,
        },
        _ => None,
    })
}
