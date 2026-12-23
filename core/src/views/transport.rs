//! 時間で変わる流れと、運ばれる領域（文書 30 の DF7）: ベクトル場の行の ⚙「流れの線」「領域を運ぶ」。
//!
//! - 相手の行（[`read`]）: 組 `(y,-x+cos t)`・場の定義 `F(x,y,t)=(…)`（引数が x, y（, z）と t だけ）・座標の微分方程式 `x'=…,y'=…`
//! - **組に座標と t が両方ある行**は、今までは誤り。矢印の場を描き、▶ で時刻を進める（⚙ を入れなくても）。
//!   ほかの行（t の無い場・`F(x,y,t)=…`（今までは立体）・微分方程式）は、⚙ を入れたときだけ。t の無い場と微分方程式は今までの絵に重ねる
//! - 線は 3 つ: 粒子の道（1 つの粒子が通った所。実線）・流線（その時刻の矢印に沿う線。破線）・出し続けた粒子の線（同じ点から出た粒子を
//!   今つないだもの。粒つき）。t の無い場では重なる
//! - ⚙ の鍵: `flow`（流れの線）・`flowx`・`flowy`・`flowz`（出す点）・`flowfrom`・`flowto`（時刻の範囲。既定 0〜10）・
//!   `flowset`（運ぶ領域の集合の名前。`@` は丸い領域）・`flowcx`・`flowcy`・`flowr`（丸い領域の中心と半径）
//! - たどる計算は [`flow`]、領域は [`region`]。時間で区切って続きから進める。止まった粒子は「いつ・どこで」を注に書く
//! - テストは `core/tests/view_transport.rs`

mod flow;
mod region;

use std::rc::Rc;

use super::{split_args, split_outside, states, Answer, Row, Shaped};
use crate::diff::{add, diff};
use crate::eval::Program;
use crate::expand::Def;
use crate::parser::{Expr, Tok};
use crate::scene::{Arrow, Follow, Frames, InputPoint, Layer, MiniSeries, Part, Role, Scene, Series, Target, Track, Write, BREAK, P3};
use crate::timing;
use flow::{Flow, Stop, Why, V};
use region::{spans, turned, Carried, Task, P};

const VARS: [&str; 4] = ["x", "y", "z", "t"];
/// ▶ のコマの数（動かしている間は粗く）
const FRAMES: usize = 120;
/// 粒子をたどるのをやめる遠さ
const FAR: f64 = 1e150;
/// 丸い領域の名前（⚙ の `flowset`）
const DISK: &str = "@";

/// 行の種類
#[derive(Clone, Copy, PartialEq)]
enum Kind {
    /// 組の行
    Plain,
    /// 場の定義
    Named,
    /// 座標の微分方程式
    Ode,
}

/// 行から読んだ場
struct Field {
    kind: Kind,
    /// 定義の名前
    name: String,
    comps: Vec<Expr>,
    /// t を使うか・引数に t があるか
    timed: bool,
}

fn uses(e: &[Expr], v: &str) -> bool {
    e.iter().any(|e| e.uses_var(v))
}

/// 行の全体が場か。`eager` は ⚙ が入っているか（入っていなければ、組に t と座標が両方ある行だけを見る）
fn read(row: &Row, eager: bool) -> Result<Option<Field>, String> {
    let text = row.source;
    // 全部の行で呼ばれるので、文字の並びだけで早く返す
    let quiet = ['=', '<', '>', '≤', '≥', '∈', '∼', '⦃', '[', '⟦', '\''];
    if !eager && (!text.contains('t') || text.contains(quiet) || !text.contains(['x', 'y', 'z'])) {
        return Ok(None);
    }
    let toks = crate::parser::tokenize(text).unwrap_or_default();
    let has = |v: &str| toks.iter().any(|t| matches!(&t.tok, Tok::Var(n) if n == v));
    if !eager && !(has("t") && ["x", "y", "z"].iter().any(|v| has(v))) {
        return Ok(None);
    }
    if eager {
        if let Some(rhs) = states::coordinate_field(row) {
            let comps = rhs.iter().map(|t| single(row, t)).collect::<Result<Vec<_>, _>>()?;
            let timed = uses(&comps, "t");
            return Ok(Some(Field { kind: Kind::Ode, name: String::new(), comps, timed }));
        }
    }
    let sides = split_outside(text, '=').unwrap_or_default();
    let (kind, name, body, timed) = match sides.as_slice() {
        [all] => (Kind::Plain, String::new(), all.text.clone(), false),
        [left, right] if eager => {
            let Some((head, args)) = left.text.strip_suffix(')').and_then(|l| l.split_once('(')) else { return Ok(None) };
            let args: Vec<String> = split_args(args).unwrap_or_default().into_iter().map(|a| a.text).collect();
            let known = args.iter().all(|a| VARS.contains(&a.as_str())) && ["x", "y"].iter().all(|v| args.iter().any(|a| a == v));
            let name = super::unwritten(head.trim());
            let defs = crate::expand::current_defs();
            if !known || !matches!(defs.get(&name), Some(Def::Function { .. })) {
                return Ok(None);
            }
            (Kind::Named, name, right.text.clone(), args.iter().any(|a| a == "t"))
        }
        _ => return Ok(None),
    };
    // 組でない行（今までの道のもの）で誤りを出さない
    let Ok(comps) = crate::expand::isolated(|| row.exprs(&body)) else { return Ok(None) };
    let mut vars = Vec::new();
    comps.iter().for_each(|e| e.collect_vars(&mut vars));
    let other = vars.iter().any(|v| matches!(v.as_str(), "u" | "v") && !row.params.contains_key(v))
        || comps.iter().any(|e| matches!(e, Expr::List(..) | Expr::Matrix { .. } | Expr::Tuple(_)));
    let coord = ["x", "y", "z"].iter().any(|v| uses(&comps, v));
    if !(2..=3).contains(&comps.len()) || other || (kind == Kind::Plain && !coord) {
        return Ok(None);
    }
    let timed = timed || uses(&comps, "t");
    Ok((eager || timed).then_some(Field { kind, name, comps, timed }))
}

fn single(row: &Row, text: &str) -> Result<Expr, String> {
    <[Expr; 1]>::try_from(row.exprs(text)?).map(|[e]| e).map_err(|_| "流れの成分は、数 1 つの式にしてください".into())
}

/// 運ぶ領域の名前
fn carried<'a>(row: &'a Row) -> Option<&'a str> {
    row.settings.text("flowset").map(str::trim).filter(|v| !v.is_empty())
}

/// 行を見る（`SHAPES` から）
pub fn row(row: &Row) -> Result<Shaped, String> {
    let on = row.settings.on("flow", false) || carried(row).is_some();
    let Some(field) = read(row, on)? else { return Ok(Shaped::No) };
    // 自分だけが描く行（矢印も自分で動かす）
    let alone = field.kind != Kind::Ode && field.timed;
    if !row.draw && !alone {
        return Ok(Shaped::No);
    }
    let picture = scene(row, &field, alone);
    if !alone {
        // 重ねる絵の誤りは、注に出す（今までの絵は残す）
        return Ok(Shaped::Over(picture.unwrap_or_else(|e| {
            let mut s = Scene::default();
            s.note(e);
            s
        })));
    }
    let s = picture?;
    if field.kind == Kind::Named {
        crate::expand::mark_def_line(&field.name, Some(s.kind.clone()));
    }
    Ok(Shaped::Scene(s))
}

/// ⚙ の数（無ければ `initial`）
fn number(row: &Row, key: &str, what: &str, initial: f64) -> Result<f64, String> {
    row.settings.text(key).filter(|t| !t.trim().is_empty()).map_or(Ok(initial), |t| row.number(t, what))
}

/// 幅 `width` の画面で、点を置きやすいきりのよい数
fn round(v: f64, width: f64) -> f64 {
    let step = 10f64.powf((width / 20.0).log10().floor());
    // 0.30000000000000004 のような尾を付けない
    format!("{:.12}", (v / step).round() * step).parse().unwrap_or(v)
}

/// 絵を作る間、ずっと使うもの
struct Board<'a> {
    row: &'a Row<'a>,
    flow: Flow,
    times: Vec<f64>,
    /// 表示範囲の対角線
    diag: f64,
    /// 画面の軸が元の座標のままか（つまんだ点を書き戻せる）
    plain: bool,
    s: Scene,
    tracks: Vec<Track>,
    /// コマごとの文の部品
    texts: Vec<Vec<String>>,
}

fn scene(row: &Row, field: &Field, alone: bool) -> Result<Scene, String> {
    let from = number(row, "flowfrom", "時刻の始まり", 0.0)?;
    let to = number(row, "flowto", "時刻の終わり", from + 10.0)?;
    if to <= from {
        return Err(format!("時刻の範囲は、始まりを終わりより小さくしてください（今は {} から {}）", num(from), num(to)));
    }
    let title = format!("時間で変わる流れ（{} ≤ t ≤ {}）", num(from), num(to));
    if !row.draw {
        return Ok(Scene::new(title));
    }
    let mut axes = row.space.axes;
    axes.sort_unstable();
    if row.space.complex_coords || axes != [0, 1, 2] {
        return Err("流れは、x, y, z を表示しているときに描けます（表示する座標を x, y, z にしてください）".into());
    }
    let dims = if row.flat { 2 } else { 3 };
    let comps: Vec<Expr> = (0..dims).map(|k| field.comps.get(k).cloned().unwrap_or(Expr::Num(0.0))).collect();
    let progs = comps.iter().map(|e| row.compile(e, &VARS)).collect::<Result<Vec<Program>, _>>()?;
    let frames = if row.coarse { FRAMES / 4 } else { FRAMES };
    let times: Vec<f64> = (0..=frames).map(|k| if k == frames { to } else { from + (to - from) * k as f64 / frames as f64 }).collect();
    let v = &row.view;
    let still = |p: V| {
        let q = row.place(&p);
        (0..dims).all(|k| (q[k] - p[k]).abs() < 1e-12)
    };
    let mut b = Board {
        row,
        flow: Flow { progs, dims, limit: FAR },
        texts: vec![Vec::new(); times.len()],
        times,
        diag: (0..dims).map(|k| (v[2 * k + 1] - v[2 * k]).powi(2)).sum::<f64>().sqrt(),
        plain: still([1.0, 0.0, 0.0]) && still([0.0, 1.0, 0.0]) && still([0.0, 0.0, 1.0]),
        s: Scene::new(if alone { title } else { String::new() }),
        tracks: Vec::new(),
    };
    let solid = field.comps.get(2).is_some_and(|z| !matches!(z, Expr::Num(v) if *v == 0.0)) || uses(&field.comps, "z");
    if row.flat && solid {
        b.s.note("2D では、平面 z = 0 の上の、横と縦の成分だけで流しています");
    }
    if alone {
        b.arrows();
    }
    match carried(row) {
        Some(_) if solid && !row.flat => b.s.note("領域を運ぶのは、平面の流れ（z の成分が無く、z を使わない場）だけです"),
        Some(name) => b.region(name, &comps)?,
        None => {}
    }
    if row.settings.on("flow", false) {
        b.lines(field.timed)?;
    }
    b.finish();
    Ok(b.s)
}

impl Board<'_> {
    fn put(&self, p: V) -> P3 {
        if p.iter().all(|c| c.is_finite()) { self.row.place(&p) } else { BREAK }
    }

    fn width(&self, k: usize) -> f64 {
        self.row.view[2 * k + 1] - self.row.view[2 * k]
    }

    /// 画面の真ん中から、幅の `share` 倍ずれた所
    fn spot(&self, k: usize, share: f64) -> f64 {
        round(0.5 * (self.row.view[2 * k] + self.row.view[2 * k + 1]) + share * self.width(k), self.width(k))
    }

    /// 今の時刻の矢印（▶ で向きと長さが変わる）。長さの物差しは、全部の時刻でいちばん速い所
    fn arrows(&mut self) {
        let dims = self.flow.dims;
        let (v, n) = (&self.row.view, if dims == 2 { 16 } else { 8 });
        let step = crate::field::nice_step((0..dims).map(|k| self.width(k)).fold(0.0, f64::max), n);
        let axis = |k: usize| if k < dims { crate::field::lattice(v[2 * k], v[2 * k + 1], step) } else { vec![0.0] };
        let (xs, ys, zs) = (axis(0), axis(1), axis(2));
        let mut spots: Vec<V> = Vec::new();
        for z in &zs {
            for y in &ys {
                spots.extend(xs.iter().map(|x| [*x, *y, *z]));
            }
        }
        let speed = |t: f64, p: &V| {
            let mut out = [0.0; 3];
            self.flow.at(t, &p[..dims], &mut out[..dims]);
            if out.iter().all(|c| c.is_finite()) { out } else { [f64::NAN; 3] }
        };
        let speeds: Vec<Vec<V>> = self.times.iter().map(|t| spots.iter().map(|p| speed(*t, p)).collect()).collect();
        let size = |v: &V| v.iter().map(|c| c * c).sum::<f64>().sqrt();
        let most = speeds.iter().flatten().map(size).filter(|v| v.is_finite()).fold(0.0, f64::max);
        let ends = |p: &V, f: &V| -> [P3; 2] {
            let n = size(f);
            // 値の無い所・止まっている所は、長さ 0（描かない）
            if !(n > 0.0) || !(most > 0.0) {
                return [self.row.place(p); 2];
            }
            let half = 0.5 * step * (0.25 + 0.65 * n / most) / n;
            [-half, half].map(|h| self.row.place(&[0, 1, 2].map(|k| p[k] + h * f[k])))
        };
        let all: Vec<Vec<[P3; 2]>> = speeds.iter().map(|row| spots.iter().zip(row).map(|(p, f)| ends(p, f)).collect()).collect();
        // ▶ を押す前の絵は、棒の位置（終わりの時刻）のもの
        self.s.arrows = all[all.len() - 1].iter().map(|[from, to]| Arrow { role: Role::Aux, from: *from, to: *to, ..Default::default() }).collect();
        let data = all.into_iter().flatten().flatten().flatten().collect();
        self.tracks.push(Track { target: Target::Arrows, part: Part::All, data });
    }

    /// 流れの線 3 つ
    fn lines(&mut self, timed: bool) -> Result<(), String> {
        const KEYS: [&str; 3] = ["flowx", "flowy", "flowz"];
        let (row, dims, frames) = (self.row, self.flow.dims, self.times.len());
        let mut p = [0.0; 3];
        for k in 0..dims {
            p[k] = number(row, KEYS[k], "粒子を出す点", self.spot(k, 0.15))?;
            self.s.keep.push((KEYS[k].into(), p[k].to_string()));
        }
        let (from, to) = (self.times[0], self.times[frames - 1]);
        let gap = self.diag / 300.0;

        // 出し続けた粒子の線（いちばん下に描く）
        let (streak, waiting) = self.streak(p, 0.25 * gap);
        if waiting {
            timing::note_unfinished(&format!("出し続けた粒子 {} 個", streak.len()));
        }
        let mut order: Vec<&Grain> = streak.iter().collect();
        order.sort_by(|a, b| a.0.total_cmp(&b.0));
        // 初めの粒は、コマの時刻に出したもの
        let dots: Vec<&Grain> = streak[..frames].iter().step_by(3).collect();
        let at = |list: &[&Grain]| -> Vec<Vec<P3>> { (0..frames).map(|k| list.iter().map(|g| self.put(g.1[k])).collect()).collect() };
        let (line, grains) = (at(&order), at(&dots));
        self.moving_line(line, 3, "出し続けた粒子の線（点つき）");
        self.moving_points(grains, Role::Aux, 3);

        // 1 つの粒子の道
        let (path, stop) = self.flow.path(from, p, to, gap);
        let points: Vec<P3> = path.iter().map(|(_, q)| self.put(*q)).collect();
        let shown = |t: f64| path.partition_point(|(s, _)| *s <= t).max(1);
        let id = self.s.line(Layer::new(Role::Main, &points).tone(1).named("1 つの粒子の道（実線）"));
        self.tracks.push(Track { target: Target::Lines(id), part: Part::Shown, data: self.times.iter().flat_map(|t| [0.0, shown(*t) as f64]).collect() });

        // 今の時刻の流線（破線: 6 つ描いて 4 つ休む）
        const COUNT: usize = 500;
        let v = row.view;
        let inside = |q: &[f64]| {
            q.iter().enumerate().all(|(k, c)| {
                let w = v[2 * k + 1] - v[2 * k];
                *c >= v[2 * k] - w && *c <= v[2 * k + 1] + w
            })
        };
        let mut rows = Vec::new();
        for t in &self.times {
            let (ahead, closed) = self.flow.frozen(*t, p, 1.0, gap, COUNT, &inside);
            let back = if closed { vec![[f64::NAN; 3]; COUNT] } else { self.flow.frozen(*t, p, -1.0, gap, COUNT, &inside).0 };
            let all = back.into_iter().rev().chain([p]).chain(ahead);
            rows.push(all.enumerate().map(|(k, q)| if (k + 4) % 10 < 7 { self.put(q) } else { BREAK }).collect());
        }
        self.moving_line(rows, 2, "今の時刻の流線（破線）");

        // 動く粒子（止まった後は、止まった所に置く）
        let spots: Vec<V> = self.flow.sampled(from, p, &self.times).0.into_iter().map(|q| Some(q).filter(|q| q[0].is_finite()).or(stop.map(|s| s.at)).unwrap_or(p)).collect();
        self.moving_points(spots.iter().map(|q| vec![self.put(*q)]).collect(), Role::Main, 1);
        for (k, q) in spots.iter().enumerate() {
            let gone = stop.is_some_and(|s| s.t <= self.times[k]);
            self.texts[k].push(if gone { "粒子は止まりました".into() } else { format!("粒子 ({})", tuple(&q[..dims])) });
        }
        if let Some(s) = stop {
            if inside(&s.at[..dims]) {
                self.s.point(Layer::new(Role::Warn, &[self.put(s.at)]).named("ここで止まった点"));
            }
            self.s.note(format!("粒子は {}", told(&s, from, dims, self.diag)));
        }
        // もっと早く止まる、後から出た粒子
        let early = streak.iter().filter_map(|g| g.2.filter(|s| s.why != Why::Far).map(|s| (g.0, s))).min_by(|a, b| a.1.t.total_cmp(&b.1.t));
        if let Some((s, x)) = early.filter(|(s, x)| *s > from && stop.is_none_or(|p| x.t < p.t - 1e-9 * (to - from))) {
            self.s.note(format!("t = {} に出た粒子は {}（線はそこで切れます）", num(s), told(&x, s, dims, self.diag)));
        }
        // 式に t があっても、今のスライダーの値では変わらないことがある（a cos t の a = 0）
        let changes = timed && {
            let here: Vec<V> = path.iter().step_by(path.len().div_ceil(40)).map(|l| l.1).collect();
            let speed = |t: f64, p: &V| {
                let mut v = [0.0; 3];
                self.flow.at(t, &p[..dims], &mut v[..dims]);
                v
            };
            here.iter().any(|p| {
                let first = speed(from, p);
                self.times.iter().step_by(5).any(|t| speed(*t, p).iter().zip(&first).any(|(a, b)| (a - b).abs() > 1e-12 * (a.abs() + b.abs())))
            })
        };
        self.s.note(if timed && !changes {
            "今の値では、粒子の通った所の場が t で変わらない（数値で確かめた範囲）ので、3 つの線は重なります"
        } else if timed {
            "場が t で変わるので、3 つの線は別のものです: 矢印に沿う線（破線）・1 つの粒子が通った所（実線）・同じ点から出た粒子を今つないだ線（点つき）"
        } else {
            "場が t によらないので、3 つの線は重なります（流線は、前と後ろの両方へ延ばしています）"
        });
        let mut speed = [0.0; 3];
        self.flow.at(from, &p[..dims], &mut speed[..dims]);
        if speed == [0.0; 3] {
            self.s.note(format!("粒子を出す点は、t = {} では流れの速さが 0 です", num(from)));
        }
        self.handle(p, &KEYS[..dims]);
        Ok(())
    }

    /// つまめる点（⚙ の値に書き戻す）
    fn handle(&mut self, p: V, keys: &[&str]) {
        if self.plain {
            let write = [0, 1, 2].map(|k| keys.get(k).map_or(Write::None, |k| Write::Setting(k.to_string())));
            self.s.handles.push(InputPoint { at: self.put(p), write, within: None });
        }
    }

    /// 出し続けた粒子。隣との間が粗ければ、間の時刻にも出す（初めの粒は、コマの時刻に出したもの）。途中なら真
    fn streak(&self, p: V, tol: f64) -> (Vec<Grain>, bool) {
        let key = timing::digest(&[&"transport streak", &p, &self.times, &tol, &self.key()]);
        let mut work = match timing::resume::<Rc<Streak>>(&key) {
            timing::Resumed::Done(w) => {
                timing::save(&key, w.clone(), true);
                return (w.grains.clone(), false);
            }
            timing::Resumed::Paused(w) => {
                timing::save(&key, w.clone(), false);
                return (w.grains.clone(), true);
            }
            timing::Resumed::Continue(w) => w.map_or_else(Streak::default, |w| Rc::try_unwrap(w).unwrap_or_else(|w| (*w).clone())),
        };
        let job = timing::job();
        // 画面のずっと外へ出た粒は、線に見えないので最後までは追わない（速く伸びる場で、粒ごとに何千歩も掛かる）
        let flow = Flow { progs: self.flow.progs.clone(), dims: self.flow.dims, limit: 1e8 * self.diag };
        let send = |s: f64| {
            let (path, stop) = flow.sampled(s, p, &self.times);
            (s, path, stop)
        };
        if work.grains.is_empty() {
            work.grains = self.times.iter().map(|t| send(*t)).collect();
            work.open = (1..self.times.len()).map(|k| (k - 1, k)).collect();
        }
        let span = self.times[self.times.len() - 1] - self.times[0];
        while let Some((a, b)) = work.open.pop() {
            let (s, e) = (work.grains[a].0, work.grains[b].0);
            let new = send(0.5 * (s + e));
            let rough = (0..self.times.len()).filter(|k| self.times[*k] >= e).any(|k| {
                let q = [&work.grains[a], &new, &work.grains[b]].map(|g| g.1[k]);
                // 片方だけ止まった所は、時刻の細かさまで詰める
                let gone = q.map(|q| !q[0].is_finite());
                if gone != [gone[0]; 3] {
                    return e - s > span / 400.0;
                }
                let gap = |i: usize| q[1][i] - 0.5 * (q[0][i] + q[2][i]);
                gap(0).hypot(gap(1)).hypot(gap(2)) > tol && self.near(q[1])
            });
            if rough && e - s > 1e-7 * span {
                work.grains.push(new);
                let m = work.grains.len() - 1;
                work.open.extend([(m, b), (a, m)]);
            }
            if job.out_of_time() {
                break;
            }
        }
        let waiting = !work.open.is_empty();
        let work = Rc::new(work);
        timing::save(&key, work.clone(), !waiting);
        (work.grains.clone(), waiting)
    }

    /// 画面の近くか（遠くは細かくしない）
    fn near(&self, q: V) -> bool {
        (0..self.flow.dims).all(|k| q[k] > self.row.view[2 * k] - self.width(k) && q[k] < self.row.view[2 * k + 1] + self.width(k))
    }

    /// 計算の途中を覚える鍵のうち、場と細かさを決めるもの
    fn key(&self) -> String {
        timing::digest(&[&self.row.source, &self.row.params, &crate::expand::current_defs(), &self.flow.dims, &self.row.view])
    }

    fn moving_line(&mut self, rows: Vec<Vec<P3>>, tone: u8, name: &str) {
        let id = self.s.line(Layer::new(Role::Main, &rows[rows.len() - 1]).tone(tone).named(name));
        self.tracks.push(Track { target: Target::Lines(id), part: Part::All, data: rows.into_iter().flatten().flatten().collect() });
    }

    fn moving_points(&mut self, rows: Vec<Vec<P3>>, role: Role, tone: u8) {
        let id = self.s.point(Layer::new(role, &rows[rows.len() - 1]).tone(tone));
        self.tracks.push(Track { target: Target::Points(id), part: Part::All, data: rows.into_iter().flatten().flatten().collect() });
    }

    /// 領域を運ぶ
    fn region(&mut self, name: &str, comps: &[Expr]) -> Result<(), String> {
        let shape = if name == DISK { self.disk()? } else { self.set(name)? };
        let loose = if self.row.coarse { 3.0 } else { 1.0 };
        let task = Task {
            flow: &self.flow,
            times: &self.times,
            tol: loose * self.diag / 2500.0,
            long: extent(&shape.0) / 12.0,
            room: Task::room(self.row.coarse),
            home: [0, 1].map(|k| 0.5 * (self.row.view[2 * k] + self.row.view[2 * k + 1])),
            wide: self.diag,
        };
        let key = timing::digest(&[&"transport region", &name, &shape, &self.times, &self.key()]);
        let work: Rc<Carried> = match timing::resume::<Rc<Carried>>(&key) {
            timing::Resumed::Done(w) | timing::Resumed::Paused(w) => w,
            timing::Resumed::Continue(w) => {
                let mut w = w.map_or_else(|| Carried::new(&shape.0, &shape.1, &task), |w| Rc::try_unwrap(w).unwrap_or_else(|w| (*w).clone()));
                w.refine(&task, &timing::job());
                Rc::new(w)
            }
        };
        timing::save(&key, work.clone(), work.done());
        if !work.done() {
            timing::note_unfinished(&format!("運ぶ領域の縁の点 {} 個", work.len()));
        }
        if work.life == 0 {
            self.s.note("領域の中に、初めの時刻で場の値が無い所があるので、運べません");
            return Ok(());
        }
        self.show(&work, comps);
        Ok(())
    }

    /// 運んだ領域の絵・面積のグラフ・注
    fn show(&mut self, w: &Carried, comps: &[Expr]) {
        let frames = self.times.len();
        // 止まった後は、最後に正しかった形のまま
        let of = |k: usize| k.min(w.life - 1);
        let loops: Vec<Vec<Vec<V>>> = (0..frames).map(|k| w.loops(of(k))).collect();
        let edge = |k: usize| -> Vec<P3> {
            let mut out = Vec::new();
            for l in &loops[k] {
                out.extend(l.iter().map(|p| self.put(*p)));
                out.push(BREAK);
            }
            out
        };
        let v = &self.row.view;
        let room = [v[0] - self.width(0), v[1] + self.width(0), v[2], v[3]];
        // 塗りの四角形の数はコマで違うので、いちばん多いコマに合わせて、つぶれた三角形で埋める
        let mut fills: Vec<Vec<P3>> = loops
            .iter()
            .map(|l| {
                let at = |p: P| self.put([p[0], p[1], 0.0]);
                spans(l, room, if self.row.coarse { 90 } else { 240 }).into_iter().flat_map(|[a, b, c, d]| [a, b, c, a, c, d]).map(at).collect()
            })
            .collect();
        let most = fills.iter().map(Vec::len).max().unwrap_or(0);
        fills.iter_mut().for_each(|f| f.resize(most, self.put([0.0; 3])));
        let start = Layer::new(Role::Aux, &edge(0)).tone(4).named("初めの領域");
        let edges: Vec<Vec<P3>> = (0..frames).map(edge).collect();
        self.s.line(start);
        let id = self.s.fill(Layer::new(Role::Main, &fills[frames - 1]).tone(4));
        self.tracks.push(Track { target: Target::Fills(id), part: Part::All, data: fills.into_iter().flatten().flatten().collect() });
        self.moving_line(edges, 4, "運ばれた領域");

        let areas = w.areas();
        let (first, last) = (areas[0], areas[w.life - 1]);
        for (text, a) in self.texts.iter_mut().zip(&areas) {
            text.push(if a.is_finite() { format!("面積 {}（初めの {} 倍）", num(*a), num(a / first)) } else { "領域は止まりました".into() });
        }
        let (start, end) = (num(self.times[0]), num(self.times[w.life - 1]));
        self.s.note(format!("面積は t = {start} の {} から、t = {end} の {} へ（{} 倍）", num(first), num(last), num(last / first)));
        self.s.graphs.push(MiniSeries {
            title: "運ばれた領域の面積".into(),
            xs: self.times.clone(),
            series: vec![Series { name: "面積".into(), ys: areas }],
            log: [false, false],
            follow: Follow::Frames,
        });
        if let Some(d) = self.divergence(w, comps) {
            self.s.note(d);
        }
        if w.len() > w.first {
            self.s.note(format!("曲がって伸びた所に点を足して、形を保っています（縁の点 {} → {} 個）", w.first, w.len()));
        }
        if let Some(k) = w.rough {
            let t = num(self.times[k.saturating_sub(1)]);
            self.s.note(format!("t = {t} より後は、細く伸びすぎて点が足りません（縁と面積は粗い近似です。時刻の範囲を短くすると細かくなります）"));
        }
        if let Some(s) = &w.stop {
            self.s.note(format!("領域の中の 1 点が {}。領域はその手前で止めています", told(s, self.times[0], 2, self.diag)));
        }
    }

    /// 発散についての注。式に x, y が残らなければ、どこでも同じと言える。残れば、運んだ点の上で見た数だけを言う
    fn divergence(&self, w: &Carried, comps: &[Expr]) -> Option<String> {
        let parts = [diff(&comps[0], "x").ok()?, diff(&comps[1], "y").ok()?];
        let sum = add(parts[0].clone(), parts[1].clone());
        // 通った点の上での値の、最小と最大
        let seen = |e: &Expr| -> Option<(f64, f64)> {
            let f = Flow { progs: vec![self.row.compile(e, &VARS).ok()?], dims: 1, limit: FAR };
            let (mut lo, mut hi) = (f64::INFINITY, f64::NEG_INFINITY);
            for k in (0..w.life).step_by(4) {
                let edge = w.loops(k).concat();
                for p in edge.iter().step_by(edge.len().div_ceil(200)).copied().chain(w.inner.iter().map(|v| v[k])) {
                    let mut o = [0.0];
                    f.at(self.times[k], &p[..2], &mut o);
                    if o[0].is_finite() {
                        (lo, hi) = (lo.min(o[0]), hi.max(o[0]));
                    }
                }
            }
            (lo <= hi).then_some((lo, hi))
        };
        let (lo, hi) = seen(&sum)?;
        let here = ["x", "y", "z"].iter().any(|v| sum.uses_var(v));
        Some(if !here && sum.uses_var("t") {
            "発散は場所によらず t だけで決まるので、どの領域の面積も同じ割合で変わります".into()
        } else if !here && lo == 0.0 {
            "発散 ∂P/∂x + ∂Q/∂y はどこでも 0 なので、形が変わっても面積は変わりません".into()
        } else if !here {
            format!("発散 ∂P/∂x + ∂Q/∂y はどこでも {0} なので、面積は e の（{0} × 時間）乗の倍になります", num(lo))
        } else if lo.abs().max(hi.abs()) <= 1e-10 * parts.iter().filter_map(seen).fold(0.0f64, |m, (a, b)| m.max(a.abs()).max(b.abs())) {
            "領域の通った所で見た発散は 0 です（数値で確かめた範囲）".into()
        } else {
            format!("発散は場所で違います（領域の通った所では {} 〜 {}）。正の所で広がり、負の所で縮みます", num(lo), num(hi))
        })
    }

    /// つまんで動かせる丸い領域。まっすぐな辺でも面積が πr² になるように、半径をほんの少し大きくした正多角形
    fn disk(&mut self) -> Result<Outline, String> {
        let row = self.row;
        let c = [number(row, "flowcx", "丸い領域の中心", self.spot(0, -0.15))?, number(row, "flowcy", "丸い領域の中心", self.spot(1, 0.15))?];
        let small = self.width(0).min(self.width(1));
        let r = number(row, "flowr", "丸い領域の半径", round(0.1 * small, small))?;
        if r <= 0.0 {
            return Err("丸い領域の半径は、正の数にしてください".into());
        }
        self.s.keep.extend([("flowcx", c[0]), ("flowcy", c[1]), ("flowr", r)].map(|(k, v)| (k.to_string(), v.to_string())));
        self.handle([c[0], c[1], 0.0], &["flowcx", "flowcy"]);
        const N: usize = 96;
        let turn = std::f64::consts::TAU / N as f64;
        let big = r * (turn / turn.sin()).sqrt();
        let ring: Vec<P> = (0..=N).map(|k| (k % N) as f64 * turn).map(|a| [c[0] + big * a.cos(), c[1] + big * a.sin()]).collect();
        let inner = (0..49).map(|k| [k % 7 - 3, k / 7 - 3].map(f64::from)).filter(|p| p[0].hypot(p[1]) < 3.2).map(|p| [c[0] + 0.3 * r * p[0], c[1] + 0.3 * r * p[1]]).collect();
        Ok((vec![ring], inner))
    }

    /// 名前の集合の縁と、中の点
    fn set(&self, name: &str) -> Result<Outline, String> {
        if !names(self.row).iter().any(|n| n == name) {
            return Err(format!("運ぶ領域 {name} がありません（{name} = … の平面の集合の行を足してください）"));
        }
        let r = self.row;
        let flat = Row { source: r.source, params: r.params, space: r.space, view: r.view, flat: true, coarse: false, draw: true, settings: r.settings };
        let shape = |a: [f64; 4]| -> Result<Vec<[[f64; 2]; 3]>, String> {
            let f = super::figure_in(name, &flat, &[a[0], a[1], a[2], a[3], -1.0, 1.0])?;
            let v: Vec<[f64; 2]> = f.fills.chunks_exact(3).map(|p| [p[0], p[1]]).collect();
            Ok(v.chunks_exact(3).map(|t| [t[0], t[1], t[2]]).collect())
        };
        // 画面の範囲によらずに描く。範囲の端に届いたら広げる
        let mut half = 2.0 * r.view[..4].iter().fold(1.0f64, |m, v| m.max(v.abs()));
        for _ in 0..8 {
            let tris = shape([-half, half, -half, half])?;
            if tris.is_empty() {
                return Err(format!("{name} は面積のある平面の集合ではないので、運べません"));
            }
            let b = bounds(&tris);
            if b.iter().any(|v| v.abs() >= 0.999 * half) {
                half *= 4.0;
                continue;
            }
            // 形をぴったり囲む範囲で、細かく描き直す
            let wide = (b[1] - b[0]).max(b[3] - b[2]);
            let pad = 0.03 * wide;
            let tris = shape([b[0] - pad, b[1] + pad, b[2] - pad, b[3] + pad])?;
            return edges(&tris, 2e-4 * wide).ok_or_else(|| format!("{name} の縁を 1 本ずつの線につなげないので、運べません"));
        }
        Err(format!("{name} は範囲の限られた集合と確かめられないので、運べません（範囲のある集合にしてください）"))
    }

    fn finish(&mut self) {
        let line = |(t, p): (&f64, &Vec<String>)| format!("t = {}{}{}", num(*t), if p.is_empty() { "" } else { ": " }, p.join("・"));
        let texts = self.times.iter().zip(&self.texts).map(line).collect();
        self.s.frames = Some(Frames { name: "t".into(), times: self.times.clone(), at: self.times.len() - 1, tracks: std::mem::take(&mut self.tracks), texts });
    }
}

/// 出した時刻・全部のコマでの所・止まった所
type Grain = (f64, Vec<V>, Option<Stop>);

#[derive(Clone, Default)]
struct Streak {
    grains: Vec<Grain>,
    /// まだ調べていない隣どうし
    open: Vec<(usize, usize)>,
}

/// 横の下端・上端・縦の下端・上端
fn bounds(tris: &[[[f64; 2]; 3]]) -> [f64; 4] {
    tris.iter().flatten().fold([f64::MAX, f64::MIN, f64::MAX, f64::MIN], |b, p| [b[0].min(p[0]), b[1].max(p[0]), b[2].min(p[1]), b[3].max(p[1])])
}

fn extent(loops: &[Vec<P>]) -> f64 {
    let b = loops.iter().flatten().fold([f64::MAX, f64::MIN, f64::MAX, f64::MIN], |b, p| [b[0].min(p[0]), b[1].max(p[0]), b[2].min(p[1]), b[3].max(p[1])]);
    (b[1] - b[0]).max(b[3] - b[2])
}

/// 閉じた縁の線（領域を左に見る向き）と、中の何点か
type Outline = (Vec<Vec<P>>, Vec<P>);

/// 三角形の集まりの縁の線と、中の点。縁をつなげない網目なら `None`
fn edges(tris: &[[P; 3]], tol: f64) -> Option<Outline> {
    use fieldnum::closure::{area, outline, thin};
    let slim = |l: &Vec<P>| thin(&l.iter().map(|p| [p[0], p[1], 0.0]).collect::<Vec<_>>(), tol).iter().map(|p| [p[0], p[1]]).collect::<Vec<P>>();
    let loops: Vec<Vec<P>> = outline(tris).iter().map(slim).filter(|l| l.len() > 3).collect();
    if loops.is_empty() || loops.iter().any(|l| l.first() != l.last()) {
        return None;
    }
    let loops = turned(loops);
    let inside: f64 = loops.iter().flat_map(|l| l.windows(2)).map(|e| 0.5 * (e[0][0] * e[1][1] - e[0][1] * e[1][0])).sum();
    let whole = area(tris);
    let middle = |t: &[P; 3]| [0, 1].map(|k| (t[0][k] + t[1][k] + t[2][k]) / 3.0);
    ((inside - whole).abs() <= 1e-2 * whole).then(|| (loops, tris.iter().step_by(tris.len().div_ceil(60)).map(middle).collect()))
}

fn tuple(p: &[f64]) -> String {
    p.iter().map(|c| num(*c)).collect::<Vec<_>>().join(", ")
}

/// 止まったことの文（「t = 1 で発散します…」）
fn told(s: &Stop, from: f64, dims: usize, diag: f64) -> String {
    // 図で見分けられない小ささは 0 と書く（0 に吸い込まれる粒子が、手前の 4×10⁻⁷ で止まる）
    let at = tuple(&[0, 1, 2].map(|k| if s.at[k].abs() < 1e-6 * diag { 0.0 } else { s.at[k] })[..dims]);
    let t = num(s.t);
    let most = s.at[..dims].iter().fold(0.0f64, |m, c| m.max(c.abs()));
    let far = s.at[..dims].iter().map(|c| if c.abs() < 1e-3 * most { num(*c) } else if *c > 0.0 { "+∞".into() } else { "−∞".into() }).collect::<Vec<_>>().join(", ");
    match s.why {
        Why::Blowup => format!("t = {t} で発散します（有限の時間で ({far}) へ行くので、そこで止めました）"),
        Why::Far => format!("t = {t} で、計算できる大きさを超えました（({far}) の向き）"),
        Why::Edge if s.t == from => format!("出る点 ({at}) で場の値が無いので、t = {t} から動けません"),
        Why::Edge => format!("t = {t} に ({at}) で止まりました（そこから先は、場の値が無いか、限りなく大きくなります）"),
        Why::Stuck => format!("t = {t} に ({at}) で止まりました（向きが細かく入れ替わって、先へ進めません）"),
    }
}

/// 有効数字 5 桁の数（丸めのごみは 0）
fn num(v: f64) -> String {
    states::num(if v.abs() < 1e-11 { 0.0 } else { v })
}

/// 運べる集合の名前（式の一覧の順）
fn names(row: &Row) -> Vec<String> {
    let fits = |n: &String| crate::expand::is_set_name(n) && crate::expand::set_def(n).is_some_and(|s| crate::logic::arity(&s, &crate::expand::set_def).is_ok_and(|k| k == 2));
    let own = super::unwritten(row.source.split(['=', '(']).next().unwrap_or(""));
    let mut out: Vec<String> = Vec::new();
    for (left, _) in crate::expand::current_defs().views.lines().iter().filter_map(|l| l.split_once('=')) {
        let n = super::unwritten(left);
        if n != own && !out.contains(&n) && fits(&n) {
            out.push(n);
        }
    }
    out
}

/// 画面の頼み `names`: 運ぶ領域に選べる集合の名前
pub fn answer(row: &Row, args: &str) -> Result<Answer, String> {
    if args != "names" {
        return Err(format!("内部エラー: 流れの頼み {args}"));
    }
    let list: Vec<String> = names(row).iter().map(|n| crate::scene::text(n)).collect();
    Ok(Answer { head: format!("{{\"names\":[{}]}}", list.join(",")), data: Vec::new() })
}
