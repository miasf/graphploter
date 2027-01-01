//! 複素数の曲線 $f(z,w)=0$ の、原点の特異点のまわりを見る（行の下の「特異点のまわりを見る」と ⚙）。
//!
//! | 見せ方（⚙ の `germv`） | 図 |
//! |---|---|
//! | `link` 球面で切る | 球面 $\lvert z\rvert^2+\lvert w\rvert^2=\varepsilon^2$ との交わりの立体射影（[`super::link`]） |
//! | `loops` 値をずらす | 曲面 $f=c$ と、$c\to0$ で点に消滅サイクル |
//! | `blow` 方向で開く | $w=uz$（$z=vw$）を入れた、例外因子と固有変換（[`super::blowup`]）。実数の曲線 $f(x,y)=0$ でも |
//! | `page` ミルナーファイバー | 球面の上の $\arg f=\theta$ の面。どの $\theta$ でも縁は同じ輪 |
//!
//! - 式のまま書いた行も同じ図になる: $f=0,\ \lvert z\rvert^2+\lvert w\rvert^2=\varepsilon^2$・$\arg f=\theta$ か $f/\lvert f\rvert=e^{i\theta}$ と球面・$f=c$（`loops` はこの行の c を使う）
//! - 4 次元の図では、立体射影した先を「極と直交する 3 次元の空間」に置き、軸と同じ変換（[`crate::equation::Space::view`]）で写す
//! - ミルナー数 $\mu$ は、重なりの並び（開いて数える。厳密）・$f=f_z=0$ の交わりの数・消滅サイクルの数・面の形の、別々の計算を突き合わせる。
//!   食い違えば、そう書く
//! - どの見せ方でも、文の数は、スライダー・⚙ の値で変わらない

use fieldnum::trees::CollectTree as _;
use std::cell::RefCell;

use fieldnum::links::{self, flat, leaned, Loop, Point, Poly2};
use fieldnum::milnor::{self, gauss, page, surface, Seed, Vanishing, Why};
use num_complex::Complex64;

use super::blowup::{self, Chart, Opened};
use super::germ::{Cx, Local};
use super::link::{self, Terms};
use super::words::{self, decimal, number};
use super::zeros::{self, Zeros};
use crate::exact::mpoly::MPoly;
use crate::parser::{BinOp, Expr};
use crate::functions::Func;
use crate::scene::{Act, Action, Knob, Layer, Role, Scene, P3};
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
    /// 行が f(z,w) = c の形で、c がスライダーで決まるか。c がちょうど 0 のときは定数の項が消えるので、値を動かした式で見分ける
    pub valued: bool,
}

thread_local! {
    static TARGET: RefCell<Option<Target>> = const { RefCell::new(None) };
    /// 消滅サイクルの元（式と向きの文, 元）。スライダーで c の大きさだけが変わる間、作り直さない
    static SEEDS: RefCell<Vec<(String, Result<Seed, Why>)>> = const { RefCell::new(Vec::new()) };
    /// 式ごとの、全部開いた結果と、交わりの重なりから数えた μ
    static KNOWN: RefCell<Vec<(String, Numbers)>> = const { RefCell::new(Vec::new()) };
}

/// 今の行の曲線を覚える（[`super::study`] が、行を読んだ所で呼ぶ）
pub(super) fn remember(row: &Row, vars: &[String; 2], e: &Expr, complex: bool, ball: Option<Option<f64>>) {
    let read = || {
        let terms = link::polynomial(e, vars, row.params)?;
        let poly = words::with_values(e, vars, row.params);
        let sliding = super::sliding(row, e, vars);
        let valued = sliding && link::polynomial(e, vars, &shifted(row)).is_some_and(|m| m.contains_key(&(0, 0)));
        let t = Target { vars: vars.clone(), terms, poly, complex, ball, sliding, valued };
        offered(row, &t, e).then_some(t)
    };
    let found = read();
    TARGET.with(|t| *t.borrow_mut() = found);
}

pub(super) fn forget() {
    TARGET.with(|t| t.borrow_mut().take());
}

/// スライダーの値を全部、同じだけ動かした組（今の値でたまたま消えた項を見分ける）
fn shifted(row: &Row) -> crate::eval::Params {
    let mut moved = row.params.clone();
    moved.values_mut().for_each(|v| *v += 0.37);
    moved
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
    !t.sliding || link::polynomial(e, &t.vars, &shifted(row)).is_some_and(|m| !low(&m))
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
                placed(row);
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
        "loops" => (None, loops(row, t)),
        "blow" => blow(row, t),
        "page" => {
            let theta = row.settings.number(ANGLE, 0.0);
            (None, match refused(t) {
                Some(why) => refusal("ミルナーファイバー", ["面", "面の形", "境界", "立体射影"], &why),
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
            Some(Zeros::Points(p)) => format!("この曲線の特異点は {}。その点が原点に来るように、変数を平行移動した式を入力してください", super::listed(&p)),
            _ => "調べる点が原点に来るように、変数を平行移動した式を入力してください".into(),
        };
        return Some(format!("f(0, 0) = {value} で 0 でないので、原点はこの曲線の上にありません。{other}"));
    }
    if let Some(p) = &t.poly {
        let g = (0..2).try_fold(p.clone(), |g, k| zeros::common(&g, &zeros::partial(p, k)))?;
        if g.as_constant().is_none() && !g.t.keys().any(|e| e.iter().all(|k| *k == 0)) {
            let g = zeros::squarefree(&g).unwrap_or(g);
            return Some(format!("原点の特異点は孤立していません（{} = 0 の点がすべて特異点）。重複した成分を 1 つにまとめた式を入力してください", words::plain(&g, &names)));
        }
    } else if milnor::milnor_number(&numeric(&t.terms)) == Err(Why::Loose) {
        return Some("原点の特異点が孤立していると確かめられません（重複した成分がある可能性があります）".into());
    }
    None
}

/// μ の文: 別々の計算の答えを並べる（同じ式の分は覚えておく）
#[derive(Debug, Clone)]
struct Numbers {
    opened: Option<Opened>,
    /// f = f_z = 0 の交わりの重なりから
    crossing: Option<usize>,
}

impl Numbers {
    fn of(t: &Target) -> Numbers {
        let key = format!("{:?}", t.terms);
        if let Some(n) = KNOWN.with(|k| k.borrow().iter().find(|x| x.0 == key).map(|x| x.1.clone())) {
            return n;
        }
        let opened = local(t).and_then(|p| blowup::opened(&p, DEEPEST));
        let n = Numbers { opened, crossing: milnor::milnor_number(&numeric(&t.terms)).ok() };
        KNOWN.with(|k| {
            let mut k = k.borrow_mut();
            if k.len() >= super::REMEMBERED {
                k.remove(0);
            }
            k.push((key, n.clone()));
        });
        n
    }

    fn milnor(&self) -> Option<u64> {
        self.opened.as_ref().map(Opened::milnor).or(self.crossing.map(|m| m as u64))
    }

    /// 今の図から数えた μ（`own`。`by` は数え方）と突き合わせた文
    fn told(&self, own: Option<i64>, by: &str) -> String {
        let mut said: Vec<(String, i64)> = own.map(|m| (by.to_string(), m)).into_iter().collect();
        if let Some(o) = &self.opened {
            said.push((format!("ブローアップの重複度から 2δ − r + 1 = 2·{} − {} + 1", o.delta(), o.branches), o.milnor() as i64));
        }
        if let Some(m) = self.crossing {
            said.push(("偏導関数との交点数から".into(), m as i64));
        }
        let Some(first) = said.first().map(|s| s.1) else { return "μ: 決められませんでした".into() };
        let list = said.iter().map(|(h, m)| format!("{h} = {m}")).collect::<Vec<_>>().join("、");
        if said.iter().all(|s| s.1 == first) {
            format!("μ（ミルナー数）= {first}。{}の計算で同じ: {list}", if said.len() > 1 { format!("{} 通り", said.len()) } else { "1 通りだけ".into() })
        } else {
            format!("μ（ミルナー数）: 計算結果が一致しないので、決められません（{list}）")
        }
    }
}

/// 図そのものを 4 次元の座標で置いた行だと知らせる（画面が、断面の図として置き直さないように）
pub(super) fn placed(row: &Row) {
    if row.space.dims >= 4 {
        crate::mesh::note_placed(&row.space.view(0.0));
    }
}

/// 画面に写す道具
pub(super) struct Lens<'a, 'b> {
    row: &'a Row<'b>,
    view: Option<crate::mesh::View>,
}

impl<'a, 'b> Lens<'a, 'b> {
    pub(super) fn new(row: &'a Row<'b>) -> Lens<'a, 'b> {
        Lens { row, view: (row.space.dims >= 4).then(|| row.space.view(0.0)) }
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
    pub(super) fn stereo(&self, p: Point, n: Point, r: f64) -> P3 {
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

/// 行の図（固有変換・立体射影の輪）と、まつわり数の確かめ
fn cut(row: &Row, t: &Target) -> Scene {
    let heads = ["成分の数", "絡み数", "立体射影", "絡み数の積分"];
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
    let (mut s, loops) = link::picture(&t.terms, r, &t.vars, &|p, n| lens.stereo(p, n, r), &[]);
    let Some((loops, flat)) = loops else {
        s.note("絡み数の積分: 曲線を追跡できなかったので、計算していません");
        return s;
    };
    let last = match flat.len() {
        0 | 1 => "絡み数の積分: 成分が 1 本以下なので、計算しません".into(),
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
            format!("絡み数の積分: {more}（図の交点から求めた絡み数と{}）", if worst < 0.02 { "同じ" } else { "合いません" })
        }
    };
    let size = match branches {
        Some(n) if n != loops.len() => format!("。球面の半径 {} は大きすぎます: 特異点のすぐそばでは {n} 本", decimal(r)),
        _ => String::new(),
    };
    s.note(format!("{last}。{}{size}", all.told(None, "")));
    s
}

/// 複素数の曲線 f = c を、4 次元の中の面のまま塗る（表示範囲の大きさの球の中）
fn spread(s: &mut Scene, lens: &Lens, f: &Poly2, c: Complex64, role: Role, name: &str) {
    let row = lens.row;
    let reach = row.view.iter().filter(|v| v.is_finite()).fold(0.0f64, |m, v| m.max(v.abs()));
    let job = crate::timing::job();
    match surface::surface(f, [c.re, c.im], reach, &|| job.out_of_time()) {
        Some(t) => {
            let faces: Vec<P3> = t.iter().flatten().map(|p| lens.at(*p)).collect();
            s.fill(Layer::new(role, &faces).named(name));
        }
        None => crate::timing::note_unfinished("曲線の面を張る計算が、途中まで"),
    }
}

/// 消滅サイクル（元は覚えておく）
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

/// 値をずらした曲線 f = c の消滅サイクル
fn loops(row: &Row, t: &Target) -> Scene {
    // 行が f(z,w) = c の形なら、その c
    let own = t.terms.get(&(0, 0)).copied().or(t.valued.then_some(Complex64::new(0.0, 0.0)));
    let mut base = t.clone();
    base.terms.remove(&(0, 0));
    base.poly = t.poly.as_ref().map(|p| MPoly { n: p.n, t: p.t.iter().filter(|(e, _)| e.iter().any(|k| *k > 0)).map(|(e, c)| (e.clone(), c.clone())).collect_tree().into() });
    let c = match own {
        // −0 を作らない（「今は c = -0」と書かない）
        Some(c) => Complex64::new(0.0, 0.0) - c,
        None => Complex64::from_polar(row.settings.number(SIZE, 1.0).abs(), row.settings.number(TURN, 0.0)),
    };
    let lens = Lens::new(row);
    let mut s = Scene::new("レベル曲線 f = c と、c → 0 で縮む消滅サイクル");
    let [head, other, how] = ["消滅サイクル", "μ", "数え方"];
    spread(&mut s, &lens, &numeric(&base.terms), c, Role::Main, "f = c");
    let whole = |s: &mut Scene, why: String| {
        s.note(format!("{head}: {why}"));
        s.note(format!("{other}: 上の理由で、求められません"));
        s.note(format!("{how}: 上の理由で、求められません"));
    };
    if let Some(why) = refused(&base) {
        whole(&mut s, why);
        return s;
    }
    let all = Numbers::of(&base);
    let shown = complex_text(c);
    let from = if own.is_some() { "この行の値" } else { "⚙ の値" };
    let origin = [[0.0; 2]; 2];
    if c.norm() == 0.0 {
        s.point(Layer::new(Role::Result, &[lens.at(origin)]).named("1 点に縮んだ消滅サイクル"));
        s.note(format!("{head}: 今は c = 0（{from}）なので、{}特異点の 1 点に縮んでいます", all.milnor().map_or(String::new(), |m| format!("{m} 本とも"))));
        s.note(all.told(None, ""));
        s.note(format!("{how}: c を 0 以外にすると、消滅サイクルが現れます"));
        return s;
    }
    let job = crate::timing::job();
    match shrinking(&base.terms, c, &|| job.out_of_time()) {
        Ok(v) => {
            let mut size: f64 = 0.0;
            for (k, l) in v.loops.iter().enumerate() {
                let mut p: Vec<P3> = l.iter().map(|q| lens.at(*q)).collect();
                p.extend(p.first().copied());
                size = l.iter().fold(size, |m, q| m.max((q[0][0].powi(2) + q[0][1].powi(2) + q[1][0].powi(2) + q[1][1].powi(2)).sqrt()));
                s.line(Layer::new(Role::Result, &p).tone(k as u8 + 1).named(&format!("消滅サイクル {}", k + 1)));
            }
            s.point(Layer::new(Role::Aux, &[lens.at(origin)]).named("特異点の位置"));
            let count = if v.joined { format!("{} 本", v.loops.len()) } else { "決められません（葉のつながりを確認できませんでした）".into() };
            s.note(format!("{head}: {count}（f = c の上の、c → 0 で 1 点に縮む閉曲線の基。今の c = {shown} は{from}、特異点からの最大距離 ≈{}）", decimal(size)));
            s.note(all.told(v.joined.then_some(v.loops.len() as i64), "消滅サイクルの数"));
            s.note(format!("{how}: f = c は {} 葉の分岐被覆で、分岐点は {} 個。本数は {} − {} + 1 = {}", v.sheets, v.branches, v.branches, v.sheets, (v.branches + 1).saturating_sub(v.sheets)));
        }
        Err(why) => whole(&mut s, match why {
            Why::Large(t) => format!("c = {shown} は大きすぎて、途中の |c| ≈ {} で f がほかの臨界値を通るので、この特異点の消滅サイクルだけを追跡できません（|c| をそれより小さくしてください）", decimal(t)),
            Why::Loose => "原点の特異点が孤立していると確かめられません".into(),
            Why::Off => "原点が曲線の上にありません".into(),
            Why::Lost => "数値計算の結果が一致しなかったので、決められません".into(),
        }),
    }
    s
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
    let heads = ["変換後の式", "交点", "ブローアップの回数", "μ"];
    let kind = "ブローアップ（例外因子と固有変換）";
    if let Some(why) = refused(t) {
        return (None, refusal(kind, heads, &why));
    }
    let all = Numbers::of(t);
    let Some(o) = all.opened.clone() else {
        return (None, refusal(kind, heads, "ブローアップする点の座標が平方根では表せないので、決められません"));
    };
    let [a, b] = t.vars.clone().map(|v| crate::expand::screen_name(&v));
    if o.steps.is_empty() {
        return (None, refusal(kind, heads, "この曲線は原点ですでに非特異です（ブローアップは不要です）"));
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
    // この図の文字と、例外因子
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
    s.note(format!("{from}{put} を入れると f = {line}{} · ({curve})。例外因子 {line} = 0（原点に対応する直線）と、固有変換 {curve} = 0", power(step.order)));
    let other = if chart == Chart::Along { &step.across } else { &step.along };
    s.note(match &sheet.meets {
        None => "交点: 例外因子との交点の座標は、平方根では表せません".into(),
        Some(p) if p.is_empty() => format!("交点: この図では、固有変換は例外因子と交わりません（もう 1 つの座標近傍 {} で交わる）", if chart == Chart::Along { format!("{a} = v{b}") } else { format!("{b} = u{a}") }),
        Some(p) => {
            let hidden = other.meets.as_ref().is_some_and(|q| q.iter().any(Cx::is_zero));
            format!("交点: 固有変換は、例外因子と {} = {} で交わる（原点を通る接線の向き）{}", if chart == Chart::Along { "u" } else { "v" }, p.iter().map(number).collect::<Vec<_>>().join(", "), if hidden { "。もう 1 つの座標近傍だけに現れる向きもある" } else { "" })
        }
    });
    let orders = o.orders.iter().map(u32::to_string).collect::<Vec<_>>().join(", ");
    s.note(format!("ブローアップの回数: {} 回で、固有変換が非特異になる（表示は {stage} 回目）。中心の重複度は {orders}、枝は {} 本", o.steps.len(), o.branches));
    s.note(if t.complex { all.told(None, "") } else { format!("複素数の範囲で求めた {}", all.told(None, "")) });
    // 前回の例外因子（同じ線に重なる図では、見えない）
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
        // 複素数の直線は、4 次元の中の平面。見る向きによっては線に縮むので、実の軸も引く
        let one = [1.0, 0.0];
        let axis: Vec<P3> = (0..=24).map(|k| reach * (f64::from(k) / 12.0 - 1.0)).map(|v| lens.at(if first { [[0.0; 2], [v, 0.0]] } else { [[v, 0.0], [0.0; 2]] })).collect();
        s.line(Layer::new(role, &axis).named(&name));
        spread(&mut s, &lens, &Poly2::new(&[if first { (1, 0, one) } else { (0, 1, one) }]), Complex64::new(0.0, 0.0), role, &name);
    };
    exceptional(chart == Chart::Along, Role::Result, format!("例外因子 {line} = 0（重複度 {}）", step.order));
    if before.is_some() {
        exceptional(chart != Chart::Along, Role::Aux, format!("前回の例外因子 {} = 0", if chart == Chart::Along { "u" } else { "v" }));
    }
    // 固有変換との交わり（実数の図では、実の点だけ）
    let met: Vec<P3> = sheet
        .meets
        .iter()
        .flatten()
        .filter(|c| t.complex || c.is_real())
        .map(|c| c.approx())
        .map(|(x, y)| match (t.complex, chart) {
            (true, Chart::Along) => lens.at([[0.0; 2], [x, y]]),
            (true, Chart::Across) => lens.at([[x, y], [0.0; 2]]),
            (false, Chart::Along) => row.place(&[0.0, x]),
            (false, Chart::Across) => row.place(&[x, 0.0]),
        })
        .collect();
    s.point(Layer::new(Role::Result, &met).named("交点"));
    let terms: Terms = sheet.strict.iter().map(|(e, c)| { let (x, y) = c.approx(); ((e[0] as usize, e[1] as usize), Complex64::new(x, y)) }).collect_tree();
    let bare = terms.keys().all(|k| *k == (0, 0));
    if bare {
        s.kind = kind.into();
        return (None, s);
    }
    if t.complex {
        spread(&mut s, &lens, &numeric(&terms), Complex64::new(0.0, 0.0), Role::Main, "固有変換");
        s.kind = kind.into();
        return (None, s);
    }
    let text = {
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

/// 最後に作ったもの 1 つと、その鍵
type Last<T> = std::thread::LocalKey<std::cell::RefCell<Option<(String, std::rc::Rc<T>)>>>;

thread_local! {
    /// 球面の半径と、境界の曲線
    static EDGES: std::cell::RefCell<Option<(String, std::rc::Rc<(f64, Option<Vec<Loop>>)>)>> = const { std::cell::RefCell::new(None) };
    /// ミルナーファイバーの面と、形が決まったか
    static PAGES: std::cell::RefCell<Option<(String, std::rc::Rc<Option<(page::Page, bool)>>)>> = const { std::cell::RefCell::new(None) };
}

/// `make` の答え。前のコマと鍵が同じなら、前の答え。時間切れの答えは次へ持ち越さない
fn kept<T>(last: &'static Last<T>, key: &str, stop: &dyn Fn() -> bool, make: impl FnOnce() -> T) -> std::rc::Rc<T> {
    if let Some(known) = last.with(|l| l.borrow().as_ref().filter(|l| l.0 == key).map(|l| l.1.clone())) {
        return known;
    }
    let new = std::rc::Rc::new(make());
    let held = (!stop()).then(|| (key.to_string(), new.clone()));
    last.with(|l| *l.borrow_mut() = held);
    new
}

/// ミルナーファイバー
pub(super) fn pages(row: &Row, t: &Target, theta: f64, r: Option<f64>) -> Scene {
    let mut s = Scene::new("ミルナーファイバー（球面上の arg f = θ の立体射影）");
    let f = numeric(&t.terms);
    let job = crate::timing::job();
    let stop = || job.out_of_time();
    let all = Numbers::of(t);
    let branches = all.opened.as_ref().map(|o| o.branches);
    // 半径と境界の曲線は θ によらず、面は見る向き（回転・断面）によらない。動かしている間、変わらない方は前のコマのものを使う
    let terms: Vec<_> = t.terms.iter().map(|(k, c)| (*k, c.re.to_bits(), c.im.to_bits())).collect();
    let edge_key = crate::timing::digest(&[&"milnor edge", &terms, &r.map(f64::to_bits), &branches]);
    let edge = kept(&EDGES, &edge_key, &stop, || {
        let r = r.unwrap_or_else(|| small(t, &f, branches, &stop));
        (r, links::link(&f, r, &stop))
    });
    let r = edge.0;
    let lost = |s: &mut Scene, why: &str| {
        s.note(format!("面: {why}"));
        s.note("面の形: 決められません");
        s.note("境界: 決められません");
        s.note("立体射影: していません");
    };
    let Some(loops) = &edge.1 else {
        lost(&mut s, "球面が曲線に接しているか、特異点を通っているので、作れません（半径を変えてください）");
        return s;
    };
    let mu = all.milnor();
    let made = kept(&PAGES, &crate::timing::digest(&[&"milnor page", &edge_key, &theta.to_bits(), &row.coarse, &mu]), &stop, || {
        let mut made = None;
        for n in if row.coarse { vec![16] } else { vec![20, 32, 44] } {
            let Some(p) = page::page(&f, r, theta, n, &stop) else { break };
            let good = p.parts == 1 && p.rims.len() == loops.len() && mu.is_none_or(|m| p.euler == 1 - m as i64);
            made = Some((p, good));
            if good {
                break;
            }
        }
        made
    });
    let Some((p, good)) = made.as_ref().as_ref().map(|(p, good)| (p, *good)) else {
        lost(&mut s, "時間切れで、作れませんでした");
        return s;
    };
    let n = links::pole(loops, r);
    let lens = Lens::new(row);
    let at: Vec<P3> = p.points.iter().map(|q| lens.stereo(*q, n, r)).collect();
    let cut = 4.0 * row.view.iter().filter(|v| v.is_finite()).fold(r, |m, v| m.max(v.abs()));
    let near: Vec<bool> = p.points.iter().map(|q| flat(*q, n, r).iter().all(|v| v.abs() < cut)).collect();
    let faces: Vec<P3> = p.triangles.iter().filter(|t| t.iter().all(|v| near[*v as usize])).flat_map(|t| t.map(|v| at[v as usize])).collect();
    s.fill(Layer::new(Role::Main, &faces).named("ミルナーファイバー arg f = θ"));
    rims(&mut s, &lens, loops, n, r);
    let turn = theta / std::f64::consts::PI;
    s.note(format!("面: 半径 {} の球面上の arg f = θ（今の θ = {} = {}π）", decimal(r), decimal(theta), decimal((turn * 1e6).round() / 1e6)));
    let holes = 2 - p.euler - p.rims.len() as i64;
    s.note(if good && holes >= 0 && holes % 2 == 0 {
        format!("面の形: オイラー標数 {}、境界 {} 本、種数 {}。{}", p.euler.to_string().replace('-', "−"), p.rims.len(), holes / 2, all.told(Some(1 - p.euler), "1 − オイラー標数"))
    } else if row.coarse {
        "面の形: 動かしている間は粗い面で計算しているので、停止後に求めます".into()
    } else {
        format!("面の形: 球面が大きいか、面が細かすぎるので、決められません（{}）", all.told(None, ""))
    });
    s.note(match branches {
        Some(b) if b != loops.len() => format!("境界: f = 0 の曲線 {} 本。球面の半径 {} は大きすぎます: 特異点のすぐそばでは {b} 本", loops.len(), decimal(r)),
        _ => format!("境界: f = 0 の曲線 {} 本。θ を変えても同じ", loops.len()),
    });
    s.note("立体射影: 面が射影の中心を通る θ では、面は無限遠まで広がります");
    s
}

fn rims(s: &mut Scene, lens: &Lens, loops: &[Loop], n: Point, r: f64) {
    for (k, l) in loops.iter().enumerate() {
        let mut p: Vec<P3> = l.iter().map(|q| lens.stereo(*q, n, r)).collect();
        p.extend(p.first().copied());
        s.line(Layer::new(Role::Result, &p).tone(k as u8 + 1).named(&if loops.len() > 1 { format!("境界 {}", k + 1) } else { "境界".into() }));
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
    let t = Target { vars: vars.clone(), poly: words::with_values(p, vars, row.params), terms, complex: true, ball: None, sliding: false, valued: false };
    let kind = "ミルナーファイバー（球面上の arg f = θ の立体射影）";
    let heads = ["面", "面の形", "境界", "立体射影"];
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
