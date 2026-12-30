//! セルで測る: `cells(S, h)`（文書 25 の 2.11・FV13）。図形の中に全部入るマスと、縁に掛かるマスを塗り分け、面積（数直線の集合は長さ）を下と上から挟む。
//!
//! - 届く文: `{cells} (S,h)`。S は集合・点・曲線の名前か、その場に書いた集合 `⦃(x,y)∣…⦄`・条件 `x^(2)+y^(2)<=1`・フラクタルの命令
//! - **集合の条件**は、マスごとに区間演算と整数の計算で決める（[`judge`]）。中・外と**確かめられたマスだけ**を中・外に数え、残りは境目に入れるので、
//!   面積の挟みは証明つき。区間演算に移せない式（特殊関数・∃ の付いた条件など）は標本で決め、「見積もり」と書く
//! - **曲線・フラクタル・像の形の集合**は、描いた折れ線・三角形をマスで数える（[`drawn`]。見積もり）
//! - 大きなマスから始めて、決まらないマスだけを 4 つに割る（1 辺 h のマスの全部は見ない）。h, h/2, h/4, … が ▶ のコマ。
//!   細かい段でマスが多くなりすぎたら、マスを覚えずに数だけを数える（[`Deep`]）。親のマスで決まったことは子でも変わらないので、下は減らず、上は増えない
//! - 数に上限は無い。長い計算は時間で区切って続きから進める（[`Work`]）。途中のマスは境目に数えるので、途中の挟みも正しい
//! - 図形が有界と確かめられれば全部を測り、そうでなければ表示範囲の中だけを測って、そう書く
//! - ⚙: `steps`（1 辺を半分にする回数）・`adapt`（決まったマスは大きいまま、境目だけ割って描く）・`graph`（`width` 挟みの幅・`count` 境目のマスの数）
//! - テストは `core/tests/view_cells.rs`

mod drawn;
mod judge;

use std::rc::Rc;

use super::{Figure, Row, Shaped};
use crate::exact::num::{self, Int, Nat, Rat};
use crate::parser::{Formula, SetE};
use crate::scene::{Follow, Frames, Layer, MiniSeries, Part, Role, Scene, Series, Target, Track, BREAK, P3};
use crate::timing::{self, Resumed};
use drawn::{Drawn, Found, Parts};
use judge::{Cell, Condition, Judge, Node};

/// 1 辺を半分にする回数の既定（⚙ `steps`。画面の CellsSettings.svelte と同じ数に）
const STEPS: f64 = 6.0;
/// 根のマスから 1 辺 h のマスまでの段の上限（番号を整数で正しく扱える所まで）
const MAX_LEVELS: u32 = 44;
/// マスの番号を 64 ビットの整数で書ける深さ
const DEEPEST: u32 = 60;
/// マスの線を描く、1 辺の最小の大きさ（表示範囲の幅に対する割合）
const LINE_SIZE: f64 = 1.0 / 130.0;
/// 傾きを当てはめる、マスの数の最小と段の数
const FIT_COUNT: f64 = 8.0;
const FIT_LEVELS: usize = 6;

/// `cells(S, h)` の行
pub fn row(row: &Row) -> Result<Shaped, String> {
    let args = row.args();
    let [shape, size] = args.as_slice() else {
        return Err("cells(S, h) の形で書いてください（S は図形、h はマスの 1 辺）".into());
    };
    let h = side(&size.text, row)?;
    let kind = format!("セルで測る（1 辺 {} から）", short(h.to_f64().value()));
    if !row.draw {
        return Ok(Shaped::Scene(Scene::new(kind)));
    }
    let mut m = Measure::new(&shape.text, h, row)?;
    let (work, done) = advance(&mut m, &row.key("cells"));
    // 曲線・フラクタルのマスの数は、マスの置き方で揺れるので、斜めに 1/3・2/3 マスずらした 2 通りでも数えて平均する（`boxdim.rs` と同じ）
    let mut counts = vec![edges(&m, &work)];
    for (k, mut other) in m.shifted().into_iter().enumerate().filter(|_| done) {
        let (w, done) = advance(&mut other, &row.key(&format!("cells{}", k + 1)));
        if done {
            counts.push(edges(&other, &w));
        }
    }
    let whole = counts.len() == 3;
    let counts = if whole { (0..counts[0].len()).map(|k| counts.iter().map(|c| c[k]).sum::<f64>() / 3.0).collect() } else { counts.swap_remove(0) };
    let tally = Tally { counts, averaged: whole };
    let mut scene = Scene::new(kind);
    draw(&mut scene, &m, &work, &tally, row);
    Ok(Shaped::Scene(scene))
}

/// 平面の条件（x, y の式の比べの、かつ・または・でない）が成り立つ所の全部が $[-R, R]^2$ に入ると確かめられた R（測度の計算から。文書 28 の 2.6）
pub(super) fn proven_reach(f: &Formula, params: &crate::eval::Params) -> Option<f64> {
    let (space, settings) = (crate::equation::Space::standard(), super::Settings::default());
    let row = Row { source: "", params, space: &space, view: crate::expand::view_box(), flat: true, coarse: false, draw: false, settings: &settings };
    let resolved = crate::logic::resolve(f, &["x".into(), "y".into()], &crate::expand::set_def).ok()?;
    Condition::read(&resolved, &row).ok()?.reach(false)
}

/// 続きから進めて、（途中でも正しい）結果と、終わったか
fn advance(m: &mut Measure, key: &str) -> (Work, bool) {
    let mut work = match timing::resume::<Work>(key) {
        Resumed::Done(w) | Resumed::Paused(w) => w,
        Resumed::Continue(w) => {
            let mut w = w.unwrap_or_else(|| Work::new(m));
            w.run(m);
            w
        }
    };
    let done = work.done(m);
    timing::save(key, work.clone(), done);
    if !done {
        timing::note_unfinished(&format!("マスの 1 辺 {} まで", short(m.size(work.tiers.len().saturating_sub(1)).to_f64().value())));
    }
    work.close(m);
    (work, done)
}

/// グラフと次元に使う、コマごとの境目のマスの数
struct Tally {
    counts: Vec<f64>,
    /// 置き方 3 通りの平均か
    averaged: bool,
}

fn edges(m: &Measure, w: &Work) -> Vec<f64> {
    steps(m, w).iter().map(|s| s.edge.to_f64().value()).collect()
}

/// マスの 1 辺（数とスライダーだけの式。正の数）
fn side(text: &str, row: &Row) -> Result<Rat, String> {
    let v = row.number(text, "マスの 1 辺 h")?;
    num::rat_of_literal(v).filter(|_| v > 0.0).ok_or_else(|| "マスの 1 辺 h は、正の数にしてください".into())
}

// ---------------------------------------------------------------------------
// 図形を読む
// ---------------------------------------------------------------------------

enum Shape {
    Set(Judge),
    Drawn(Drawn),
}

/// マスに残っている仕事
#[derive(Clone)]
enum Left {
    Set(Node),
    Drawn(Parts),
}

/// 測るもの
struct Measure {
    shape: Shape,
    start: Left,
    /// 数直線の集合か（長さを測る）
    line: bool,
    h: Rat,
    /// 根のマスから 1 辺 h のマスまでの段の数
    base: u32,
    /// 1 辺を半分にする回数
    steps: u32,
    /// 測る範囲（1 辺 h のマスの番号 [横の始まり, 終わり, 縦の始まり, 終わり]）。図形の全部なら None
    window: Option<[i64; 4]>,
}

impl Measure {
    fn new(text: &str, h: Rat, row: &Row) -> Result<Measure, String> {
        let steps = row.settings.number("steps", STEPS).round().clamp(0.0, f64::from(DEEPEST)) as u32;
        let hf = h.to_f64().value();
        let levels = |reach: f64| -> Result<u32, String> {
            let n = (reach / hf).log2().ceil().max(0.0);
            // log2 の丸めで足りなくならないように 1 つ増やす
            if n < f64::from(MAX_LEVELS) { Ok(n as u32 + 1) } else { Err("マスの 1 辺 h が、図形の大きさに比べて小さすぎます".into()) }
        };
        let (set, why) = match condition(text, row) {
            Ok(found) => (found, None),
            // 次元の合わない集合は、描いた形（投影）でも測らない
            Err(Unread::Refused(e)) => return Err(e),
            Err(Unread::Hard(e)) => (None, Some(e)),
        };
        if let Some((c, line)) = set {
            let reach = c.reach(line);
            let (reach, window) = match reach {
                Some(r) => (r, None),
                None => {
                    let v = row.view;
                    let w = [(v[0] / hf).floor(), (v[1] / hf).ceil(), (v[2] / hf).floor(), (v[3] / hf).ceil()];
                    let far = if line { v[0].abs().max(v[1].abs()) } else { v[..4].iter().fold(0.0f64, |m, v| m.max(v.abs())) };
                    levels(far)?;
                    (far + hf, Some(w.map(|v| v as i64)))
                }
            };
            let base = levels(reach)?;
            let steps = steps.min(DEEPEST - base);
            let start = Left::Set(c.node.clone());
            let judge = Judge::new(c, &(h.clone() * power(base)));
            return Ok(Measure { shape: Shape::Set(judge), start, line, h, base, steps, window });
        }
        let figure = figure(text, row).map_err(|e| why.unwrap_or(e))?;
        if [&figure.lines, &figure.fills].into_iter().any(|v| v.iter().skip(2).step_by(3).any(|z| z.abs() > 1e-9)) || figure.points.iter().any(|p| p[2] != 0.0) {
            return Err(format!("{FLAT_ONLY}（この図形は空間の図形です）"));
        }
        let mut drawn = Drawn::new(&figure);
        if drawn.is_empty() {
            return Err("測れる図形がありません".into());
        }
        let base = levels(drawn.reach())?;
        let steps = steps.min(DEEPEST - base);
        drawn.root = hf * 2f64.powi(base as i32);
        let start = Left::Drawn(drawn.all());
        Ok(Measure { shape: Shape::Drawn(drawn), start, line: false, h, base, steps, window: None })
    }

    /// 面の無い図形（曲線・点）を、斜めに 1/3・2/3 マスずらしたもの（ほかの図形では空）
    fn shifted(&self) -> Vec<Measure> {
        let Shape::Drawn(d) = &self.shape else { return Vec::new() };
        if d.solid() {
            return Vec::new();
        }
        let h = self.h.to_f64().value();
        [1.0, 2.0].map(|k| Measure { shape: Shape::Drawn(d.moved(k * h / 3.0)), start: self.start.clone(), h: self.h.clone(), ..*self }).into()
    }

    /// k 番目のコマのマスの 1 辺
    fn size(&self, k: usize) -> Rat {
        self.h.clone() / power(k as u32)
    }

    /// 証明つきと言えないか
    fn guessed(&self) -> bool {
        match &self.shape {
            Shape::Set(j) => j.guessed,
            Shape::Drawn(_) => true,
        }
    }

    /// マスが測る範囲に（全部入るか, 掛かるか）
    fn framed(&self, c: &Cell) -> (bool, bool) {
        let Some(w) = self.window else { return (true, true) };
        // 1 辺 h のマスより細かければ、範囲の縁にまたがらない
        let span = |k: i64| if c.n <= self.base { (k << (self.base - c.n), (k + 1) << (self.base - c.n)) } else { (k >> (c.n - self.base), (k >> (c.n - self.base)) + 1) };
        let (x, y) = (span(c.k), span(c.l));
        let both = |f: &dyn Fn((i64, i64), i64, i64) -> bool| f(x, w[0], w[1]) && (self.line || f(y, w[2], w[3]));
        (both(&|s, a, b| a <= s.0 && s.1 <= b), both(&|s, a, b| s.0 < b && a < s.1))
    }

    /// マスを見る: 中・外・残りの仕事
    fn look(&mut self, left: &Left, c: &Cell) -> Looked {
        let (whole, touches) = self.framed(c);
        if !touches {
            return Looked::Outside;
        }
        let fine = c.n >= self.base;
        let out = match (&mut self.shape, left) {
            (Shape::Set(j), Left::Set(n)) => match j.settle(n, c, fine) {
                Node::Yes => Looked::Inside,
                Node::No => Looked::Outside,
                n => Looked::Left(Left::Set(n)),
            },
            (Shape::Drawn(d), Left::Drawn(p)) => match d.look(p, c, fine) {
                Found::Inside => Looked::Inside,
                Found::Outside => Looked::Outside,
                Found::Some(p) => Looked::Left(Left::Drawn(p)),
            },
            _ => Looked::Outside,
        };
        match out {
            // 範囲の縁にまたがる大きなマスは、割って中だけを数える
            Looked::Inside if !whole => Looked::Left(match left {
                Left::Set(_) => Left::Set(Node::Yes),
                p => p.clone(),
            }),
            out => out,
        }
    }
}

enum Looked {
    Inside,
    Outside,
    Left(Left),
}

/// $2^n$
fn power(n: u32) -> Rat {
    Rat::from(Int::from(2).pow(n as usize))
}

/// 集合の条件を読めない理由
enum Unread {
    /// 描いた形でなら測れるかもしれない
    Hard(String),
    /// 測れない図形
    Refused(String),
}

impl From<String> for Unread {
    fn from(e: String) -> Unread {
        Unread::Hard(e)
    }
}

const FLAT_ONLY: &str = "cells は平面か数直線の図形を測ります";

/// 集合の条件（読めれば）と、数直線の集合か。集合でも条件でもなければ `None`
fn condition(text: &str, row: &Row) -> Result<Option<(Condition, bool)>, Unread> {
    let name = super::unwritten(text);
    let known = ['ℤ', 'ℕ', 'ℝ'];
    let plain = name.chars().all(|c| c.is_alphanumeric() || c == '_') && !name.is_empty() && !name.contains(known);
    let formula = if plain {
        if crate::expand::is_set_name(&name) {
            crate::expand::note_used(&name);
            Formula::Set(SetE::Named(name))
        } else if let Some(p) = crate::expand::defined_point(&name) {
            // 点 1 つ
            Formula::Set(SetE::Finite(vec![p]))
        } else {
            return Ok(None);
        }
    } else {
        let names = crate::expand::names();
        // 区間・区間の和 `[0,1]∪[2,3]`・直積は、∈ の右に置くと集合と読まれる
        let spans = || {
            let f = (text.starts_with('[') || text.contains(['∪', '∩', '∖', '×']) || text.starts_with(known)).then(|| crate::parser::parse_formula(&format!("x∈({text})"), &names));
            let f = f?.or_else(|_| crate::parser::parse_formula(&format!("x∈{text}"), &names));
            match f {
                Ok(Formula::In(_, s)) => Some(Formula::Set(s)),
                _ => None,
            }
        };
        match crate::parser::parse_formula(text, &names).ok().or_else(spans) {
            Some(f) => crate::bound::freshen(&f, row.params, &[]),
            // 条件でも集合でもない（曲線・フラクタルの命令）
            None => return Ok(None),
        }
    };
    let sets = &crate::expand::set_def;
    let dims = match crate::logic::as_set(&formula) {
        Some(s) => crate::logic::arity(&s, sets)?,
        None => {
            // その場に書いた条件が z・w を使っていれば、空間の図形（描いた形にすると、平面につぶれて測れてしまう）
            let mut used = Vec::new();
            formula.collect_vars(&mut used);
            if let Some(v) = used.iter().find(|v| matches!(v.as_str(), "z" | "w") && !row.params.contains_key(*v)) {
                return Err(Unread::Refused(format!("{FLAT_ONLY}（この条件は {v} を使っています）")));
            }
            2
        }
    };
    if dims > 2 {
        return Err(Unread::Refused(format!("{FLAT_ONLY}（この集合は {dims} 次元の点の集合です）")));
    }
    let coords = ["x".to_string(), "y".to_string()];
    let coords = &coords[..if dims == 1 { 1 } else { 2 }];
    // ⋃・⋂ を途中までで打ち切った・近似で開いたときは、注記か印が付く。そのときは証明つきと言わない
    let saved = crate::expand::begin_watch();
    let read = open(formula, row, coords);
    let rough = crate::expand::end_watch(saved);
    let (formula, guessed) = read?;
    let mut c = Condition::read(&formula, row)?;
    c.guessed |= guessed || rough;
    Ok(Some((c, dims == 1)))
}

/// 集合の印・∈・⋃・∃ を消した条件と、∃・∀ があったか
fn open(formula: Formula, row: &Row, coords: &[String]) -> Result<(Formula, bool), String> {
    let sets = &crate::expand::set_def;
    let mut formula = crate::expand::expand_big(&formula, row.params)?;
    let mut guessed = false;
    if crate::logic::has_quantifier(&formula, sets) {
        // ∃・∀ を消す計算には等分点の近似が混ざるので、証明つきとは言わない
        guessed = true;
        let v = row.view;
        let ranges = vec![(v[0], v[1]), (v[2], v[3])];
        let widest = if v[1] - v[0] >= v[3] - v[2] { ranges[0] } else { ranges[1] };
        let options = crate::logic::QuantOptions { samples: row.space.samples, view: widest, coords: coords.to_vec(), ranges };
        formula = crate::logic::eliminate(&formula, row.params, &options, sets)?.0;
    }
    Ok((crate::logic::resolve(&formula, coords, sets)?, guessed))
}

/// 名前か、その場に書いた式の、描いた形
fn figure(text: &str, row: &Row) -> Result<Figure, String> {
    let name = super::unwritten(text);
    if name.chars().all(|c| c.is_alphanumeric() || c == '_') {
        return super::figure(&name, row);
    }
    let turn = (0.0, std::f64::consts::TAU);
    crate::expand::isolated(|| crate::figure_of(text, row, &row.view, &[turn; 3]))
}

// ---------------------------------------------------------------------------
// マスを割っていく
// ---------------------------------------------------------------------------

/// 1 段で覚えるマスの数の目安。これより多い段からは、マスを覚えずに 1 つずつ下までたどって数だけを数える
/// （記憶が増え続けないように。この数の縁のマスは、もう 1 画素より細かい）
const REMEMBER: usize = 50_000;
/// 1 つのマスの中に引く線の数が、これより多ければ、表示範囲の近くだけに引く
const MANY_LINES: u64 = 1 << 12;

/// コマ 1 つの数と、絵に使うマス
#[derive(Clone)]
struct Tier {
    /// 深さごとの、中と決まったマスの数
    inside: Vec<u64>,
    /// この段で決まらなかったマスの深さごとの数（ふつうは 1 つの深さだけ）
    edge: Vec<u64>,
    /// 描く中のマス（[`Work::inside`] の初めからの数）と、描く境目のマス
    shown: usize,
    cells: Rc<Vec<Cell>>,
}

/// 計算の途中（続きから進められる）
#[derive(Clone)]
struct Work {
    /// 今の深さのマスと、次に見る番号
    depth: u32,
    now: Vec<(Cell, Left)>,
    at: usize,
    next: Vec<(Cell, Left)>,
    /// 中と決まったマス（大きいまま。見つけた順）
    inside: Vec<Cell>,
    /// 今の深さで残ったマス
    kept: Vec<Cell>,
    tiers: Vec<Tier>,
    /// マスを覚えるのをやめた後: 1 つ下からたどっている途中のマスと、数えている途中の数
    deep: Option<Deep>,
}

#[derive(Clone, Default)]
struct Deep {
    stack: Vec<(Cell, Left)>,
    inside: Vec<u64>,
    edge: u64,
    cells: Rc<Vec<Cell>>,
}

/// 深さごとの数
fn tally(cells: &[Cell], depth: u32) -> Vec<u64> {
    let mut by = vec![0u64; depth as usize + 1];
    cells.iter().for_each(|c| by[c.n.min(depth) as usize] += 1);
    by
}

/// マスを割ったもの
fn split(m: &Measure, cell: &Cell, left: &Left, out: &mut Vec<(Cell, Left)>) {
    let ls: &[i64] = if m.line { &[0] } else { &[0, 1] };
    for l in ls {
        for k in 0..2 {
            out.push((Cell { n: cell.n + 1, k: 2 * cell.k + k, l: 2 * cell.l + l }, left.clone()));
        }
    }
}

impl Work {
    fn new(m: &Measure) -> Work {
        // 原点を囲む 4 つ（数直線なら 2 つ）の根のマス
        let now = [(-1, -1), (0, -1), (-1, 0), (0, 0)]
            .into_iter()
            .filter(|&(_, l)| !m.line || l == 0)
            .map(|(k, l)| (Cell { n: 0, k, l }, m.start.clone()))
            .collect();
        Work { depth: 0, now, at: 0, next: Vec::new(), inside: Vec::new(), kept: Vec::new(), tiers: Vec::new(), deep: None }
    }

    fn done(&self, m: &Measure) -> bool {
        self.tiers.len() > m.steps as usize
    }

    /// 時間の区切りまで進める
    fn run(&mut self, m: &mut Measure) {
        let job = timing::job();
        let mut seen = 0u32;
        let mut late = || {
            seen += 1;
            seen % 64 == 0 && job.out_of_time()
        };
        while !self.done(m) {
            let on = if self.deep.is_some() { self.count(m, &mut late) } else { self.level(m, &mut late) };
            if !on {
                return;
            }
        }
    }

    /// 1 つの深さのマスを全部見る（途中で時間が来れば false）
    fn level(&mut self, m: &mut Measure, late: &mut dyn FnMut() -> bool) -> bool {
        while self.at < self.now.len() {
            if late() {
                return false;
            }
            let (cell, left) = self.now[self.at].clone();
            self.at += 1;
            match m.look(&left, &cell) {
                Looked::Outside => {}
                Looked::Inside => self.inside.push(cell),
                Looked::Left(left) => {
                    self.kept.push(cell);
                    if self.depth < m.base + m.steps {
                        split(m, &cell, &left, &mut self.next);
                    }
                }
            }
        }
        let cells = Rc::new(std::mem::take(&mut self.kept));
        if self.depth >= m.base {
            self.tiers.push(Tier { inside: tally(&self.inside, self.depth), edge: tally(&cells, self.depth), shown: self.inside.len(), cells: cells.clone() });
        }
        if cells.len() > REMEMBER {
            self.deep = Some(Deep { cells, ..Default::default() });
        }
        self.now = std::mem::take(&mut self.next);
        self.at = 0;
        self.depth += 1;
        true
    }

    /// 覚えたマスから 1 つずつ下までたどって、次のコマの数を数える（途中で時間が来れば false）
    fn count(&mut self, m: &mut Measure, late: &mut dyn FnMut() -> bool) -> bool {
        let goal = m.base + self.tiers.len() as u32;
        let Some(d) = &mut self.deep else { return false };
        d.inside.resize(goal as usize + 1, 0);
        loop {
            let Some((cell, left)) = d.stack.pop().or_else(|| {
                self.at += 1;
                self.now.get(self.at - 1).cloned()
            }) else {
                break;
            };
            match m.look(&left, &cell) {
                Looked::Outside => {}
                Looked::Inside => d.inside[cell.n as usize] += 1,
                Looked::Left(_) if cell.n == goal => d.edge += 1,
                Looked::Left(left) => split(m, &cell, &left, &mut d.stack),
            }
            if late() {
                return false;
            }
        }
        let mut inside = tally(&self.inside, goal);
        inside.iter_mut().zip(&d.inside).for_each(|(a, b)| *a += b);
        let mut edge = vec![0; goal as usize + 1];
        edge[goal as usize] = d.edge;
        self.tiers.push(Tier { inside, edge, shown: self.inside.len(), cells: d.cells.clone() });
        (d.inside, d.edge) = (Vec::new(), 0);
        self.at = 0;
        true
    }

    /// 1 コマも終わっていなければ、まだ決まっていないマスを全部境目に数えて、初めのコマにする（広いだけで、挟みは正しい）
    fn close(&mut self, m: &Measure) {
        if !self.tiers.is_empty() {
            return;
        }
        let rest: Vec<Cell> = match &self.deep {
            Some(d) => d.cells.to_vec(),
            None => self.now[self.at..].iter().map(|(c, _)| *c).chain(self.kept.iter().copied()).filter(|c| m.framed(c).1).collect(),
        };
        self.tiers.push(Tier { inside: tally(&self.inside, m.base), edge: tally(&rest, m.base), shown: self.inside.len(), cells: Rc::new(rest) });
    }
}

// ---------------------------------------------------------------------------
// 絵と文
// ---------------------------------------------------------------------------

/// 0 以上の分数を小数 d 桁で書く（下へ、`up` なら上へ丸める）
fn decimal(v: &Rat, d: usize, up: bool) -> String {
    let scale = Int::from(10).pow(d);
    let den = Int::from(v.denominator().clone());
    let top = v.numerator().clone() * scale;
    let mut q = &top / &den;
    if up && &q * &den != top {
        q += Int::from(1);
    }
    let s = format!("{:0>width$}", q.to_string(), width = d + 1);
    let (a, b) = s.split_at(s.len() - d);
    let b = b.trim_end_matches('0');
    if b.is_empty() { a.to_string() } else { format!("{a}.{b}") }
}

/// 挟みの桁数: 幅の上から 2 桁が見えるだけ
fn digits(width: f64) -> usize {
    if width > 0.0 { (1.0 - width.log10().floor()).clamp(2.0, 12.0) as usize } else { 12 }
}

/// 短く書いた数（有効 5 桁）
fn short(v: f64) -> String {
    let d = (4.0 - v.abs().log10().floor()).clamp(0.0, 17.0) as usize;
    let s = format!("{v:.d$}");
    if s.contains('.') { s.trim_end_matches('0').trim_end_matches('.').to_string() } else { s }
}

/// 1 コマの数
struct Step {
    size: f64,
    inside: Nat,
    edge: Nat,
    lo: Rat,
    hi: Rat,
}

fn steps(m: &Measure, w: &Work) -> Vec<Step> {
    let dims = if m.line { 1 } else { 2 };
    w.tiers
        .iter()
        .enumerate()
        .map(|(k, t)| {
            let depth = m.base as usize + k;
            // 深さごとの数を、この段のマスの数に直す
            let count = |by: &[u64]| by.iter().enumerate().filter(|(_, &n)| n > 0).fold(Nat::from(0u8), |s, (n, &c)| s + (Nat::from(c) << (dims * (depth - n))));
            let (inside, edge) = (count(&t.inside), count(&t.edge));
            let size = m.size(k);
            let unit = if m.line { size.clone() } else { &size * &size };
            let lo = Rat::from(inside.clone()) * unit.clone();
            let hi = lo.clone() + Rat::from(edge.clone()) * unit;
            Step { size: size.to_f64().value(), inside, edge, lo, hi }
        })
        .collect()
}

fn draw(scene: &mut Scene, m: &Measure, w: &Work, tally: &Tally, row: &Row) {
    let steps = steps(m, w);
    let what = if m.line { "長さ" } else { "面積" };
    let guessed = m.guessed();
    let wide = |s: &Step| (s.hi.clone() - s.lo.clone()).to_f64().value();
    let texts = steps
        .iter()
        .map(|s| {
            let d = digits(wide(s));
            let (lo, hi) = (decimal(&s.lo, d, false), decimal(&s.hi, d, true));
            let bounds = match (guessed, lo == hi) {
                (true, _) => format!("{what}の見積もり {lo} 〜 {hi}"),
                (false, true) => format!("{what} = {lo}"),
                (false, false) => format!("{lo} ≤ {what} ≤ {hi}"),
            };
            format!("1 辺 {}: {bounds}（中 {} 個・境目 {} 個）", short(s.size), s.inside, s.edge)
        })
        .collect();
    notes(scene, m, &steps, tally, row);
    let adapt = row.settings.on("adapt", false);
    let painter = Painter::new(m, row);
    // 中のマスは、コマごとに増えるだけ（初めからの頂点の数で見せる）。境目のマスはコマごとに別のもの
    let mut inside = Vec::new();
    let mut marks = vec![0];
    for c in &w.inside {
        painter.square(c, &mut inside);
        marks.push(inside.len());
    }
    let (mut edge, mut lines) = (Vec::new(), Vec::new());
    let (mut show_inside, mut show_edge, mut show_lines) = (Vec::new(), Vec::new(), Vec::new());
    for (k, t) in w.tiers.iter().enumerate() {
        show_inside.extend([0.0, marks[t.shown] as f64]);
        // 前のコマと同じマスを描くなら（数だけを数えた段）、同じ頂点を見せる
        if k == 0 || !Rc::ptr_eq(&t.cells, &w.tiers[k - 1].cells) {
            let from = edge.len();
            t.cells.iter().for_each(|c| painter.square(c, &mut edge));
            show_edge.extend([from as f64, (edge.len() - from) as f64]);
        } else {
            show_edge.extend_from_within(show_edge.len() - 2..);
        }
        let from = lines.len();
        painter.lines(&w.inside[..t.shown], &t.cells, m.base + k as u32, adapt, &mut lines);
        show_lines.extend([from as f64, (lines.len() - from) as f64]);
    }
    let a = scene.fill(Layer::new(Role::Main, &inside).named(if inside.is_empty() { "" } else { "中のマス" }));
    let b = scene.fill(Layer::new(Role::Result, &edge).named("境目のマス"));
    let c = scene.line(Layer::new(Role::Aux, &lines));
    let track = |target, data| Track { target, part: Part::Shown, data };
    scene.frames = Some(Frames {
        name: "1 辺".into(),
        times: steps.iter().map(|s| s.size).collect(),
        at: 0,
        tracks: vec![track(Target::Fills(a), show_inside), track(Target::Fills(b), show_edge), track(Target::Lines(c), show_lines)],
        texts,
    });
    if m.steps == 0 {
        return;
    }
    // 小さなグラフ: 面のある図形は挟みの幅、無い図形は境目のマスの数
    let solid = steps.iter().any(|s| s.inside != Nat::ZERO);
    let count = match row.settings.text("graph") {
        Some("count") => true,
        Some("width") => false,
        _ => !solid,
    };
    let positive = |v: f64| if v > 0.0 { v } else { f64::NAN };
    let ys = steps.iter().zip(&tally.counts).map(|(s, &n)| positive(if count { n } else { wide(s) })).collect();
    let title = if count { format!("境目のマスの数{}（横は 1 辺）", if tally.averaged { "・置き方 3 通りの平均" } else { "" }) } else { format!("{what}の挟みの幅（横は 1 辺）") };
    scene.graphs = vec![MiniSeries { title, xs: steps.iter().map(|s| s.size).collect(), series: vec![Series { name: String::new(), ys }], log: [true, true], follow: Follow::Frames }];
}

fn notes(scene: &mut Scene, m: &Measure, steps: &[Step], tally: &Tally, row: &Row) {
    scene.note(match &m.shape {
        Shape::Set(j) if !j.guessed => "証明つき: 全体が入るか、まったく入らないと区間演算で確かめたマスだけを、中・外に数えています",
        Shape::Set(_) => "見積もり: 区間演算で決められない式なので、マスの中の標本の点で決めています",
        Shape::Drawn(_) => "見積もり: 描いた線・三角形が掛かるマスを数えています",
    });
    if m.window.is_some() {
        let v = row.view;
        let range = if m.line { format!("{} ≤ x ≤ {}", signed(v[0]), signed(v[1])) } else { format!("{} ≤ x ≤ {}、{} ≤ y ≤ {}", signed(v[0]), signed(v[1]), signed(v[2]), signed(v[3])) };
        scene.note(format!("図形が有界か分からないので、表示範囲の中だけを測っています（{range} に掛かるマス）"));
    }
    if let Some(d) = slope(steps, &tally.counts) {
        scene.note(format!("境目のマスの数は、1 辺を半分にするたびに約 {:.2} 倍: 箱次元の目安 D ≈ {:.3}", 2f64.powf(d), d));
    }
}

fn signed(v: f64) -> String {
    if v == 0.0 { "0".into() } else { short(v).replace('-', "−") }
}

/// 境目のマスの数を $h^{-D}$ に当てはめた D（細かい方の最大 6 段の最小二乗。3 段なければ None）
fn slope(steps: &[Step], counts: &[f64]) -> Option<f64> {
    let p: Vec<(f64, f64)> = steps.iter().zip(counts).map(|(s, &n)| (-s.size.ln(), n)).filter(|p| p.1 >= FIT_COUNT).map(|p| (p.0, p.1.ln())).collect();
    let p = &p[p.len().saturating_sub(FIT_LEVELS)..];
    if p.len() < 3 {
        return None;
    }
    let n = p.len() as f64;
    let (mx, my) = (p.iter().map(|p| p.0).sum::<f64>() / n, p.iter().map(|p| p.1).sum::<f64>() / n);
    let (sxy, sxx) = p.iter().fold((0.0, 0.0), |(a, b), p| (a + (p.0 - mx) * (p.1 - my), b + (p.0 - mx).powi(2)));
    Some((sxy / sxx).max(0.0))
}

/// マスの絵を作る道具
struct Painter<'a> {
    row: &'a Row<'a>,
    line: bool,
    base: u32,
    h: f64,
    /// 線を描くマスの 1 辺の最小
    least: f64,
    /// 数直線のマスの帯の、上下の幅の半分
    band: f64,
}

impl<'a> Painter<'a> {
    fn new(m: &Measure, row: &'a Row<'a>) -> Painter<'a> {
        let v = row.view;
        Painter { row, line: m.line, base: m.base, h: m.h.to_f64().value(), least: (v[1] - v[0]).abs() * LINE_SIZE, band: (v[3] - v[2]).abs() * 0.03 }
    }

    fn size(&self, n: u32) -> f64 {
        self.h * 2f64.powi(self.base as i32 - n as i32)
    }

    /// マスの [左, 右, 下, 上]
    fn rect(&self, c: &Cell) -> [f64; 4] {
        let s = self.size(c.n);
        let (x0, x1) = (c.k as f64 * s, (c.k + 1) as f64 * s);
        if self.line { [x0, x1, -self.band, self.band] } else { [x0, x1, c.l as f64 * s, (c.l + 1) as f64 * s] }
    }

    fn square(&self, c: &Cell, out: &mut Vec<P3>) {
        let [a, b, c, d] = self.rect(c);
        let p = [[a, c], [b, c], [b, d], [a, d]].map(|p| self.row.place(&p));
        out.extend([p[0], p[1], p[2], p[0], p[2], p[3]]);
    }

    /// マスの線。`adapt` でなければ、深さ `depth` の同じ大きさのマスに分けて引く（細かすぎて塗りつぶしになる段では引かない）
    fn lines(&self, inside: &[Cell], edge: &[Cell], depth: u32, adapt: bool, out: &mut Vec<P3>) {
        let mut put = |a: [f64; 2], b: [f64; 2]| out.extend([self.row.place(&a), self.row.place(&b), BREAK]);
        if !adapt && self.size(depth) < self.least {
            return;
        }
        for c in inside.iter().chain(edge) {
            // 大きなマスは、adapt でも 1 辺 h のマスに分ける
            let to = if adapt { c.n.max(self.base) } else { depth.max(c.n) };
            if self.size(to) < self.least {
                continue;
            }
            let [x0, x1, y0, y1] = self.rect(c);
            let n = 1u64 << (to - c.n);
            let s = self.size(to);
            // とても大きなマス（1 辺が h の 10⁹ 倍）では、表示範囲の近くの線だけを引く。ふつうの大きさなら全部
            let near = |from: f64, k: usize| {
                let v = &self.row.view;
                let wide = v[2 * k + 1] - v[2 * k];
                let at = |x: f64| ((x - from) / s).clamp(0.0, n as f64) as u64;
                if n <= MANY_LINES { 0..=n } else { at(v[2 * k] - wide)..=at(v[2 * k + 1] + wide) }
            };
            let (across, up) = (near(x0, 0), near(y0, 1));
            for i in 0..(across.end() - across.start()).max(up.end() - up.start()) + 1 {
                let x = x0 + (across.start() + i) as f64 * s;
                if across.start() + i <= *across.end() {
                    put([x, y0], [x, y1]);
                }
                if !self.line && up.start() + i <= *up.end() {
                    let y = y0 + (up.start() + i) as f64 * s;
                    put([x0, y], [x1, y]);
                }
            }
            if self.line {
                put([x0, y0], [x1, y0]);
                put([x0, y1], [x1, y1]);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decimals_are_rounded_outward() {
        let third = Rat::from(1) / Rat::from(3);
        assert_eq!((decimal(&third, 3, false), decimal(&third, 3, true)), ("0.333".into(), "0.334".into()));
        let half = Rat::from(5) / Rat::from(2);
        assert_eq!((decimal(&half, 3, false), decimal(&half, 3, true)), ("2.5".into(), "2.5".into()));
        assert_eq!(decimal(&Rat::ZERO, 2, true), "0");
        assert_eq!((digits(0.034), digits(5.0), digits(0.0)), (3, 2, 12));
        assert_eq!((short(0.015625).as_str(), short(1.0 / 3.0).as_str(), short(20.0).as_str(), short(123456.0).as_str()), ("0.015625", "0.33333", "20", "123456"));
    }
}
