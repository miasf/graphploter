//! 小さい世界 $(M,\in)$ の文（文書 31 の LF7）: 量化の範囲を有限の集合にした公理の文 $\forall x\in M\,\exists y\in M\ \dots$ の真偽と、反例・例。
//!
//! - 答えは、範囲の元の全部を調べ終わったときだけ言う。長くかかる文は、外側に続く ∀x ∀y … の組を 1 つずつ、時間で区切って続きから調べる
//! - $M$ の行が ∈ の図（⚙ `draw=in`）を出していれば、反例（∃ の文なら例）の元を、その図の上で光らせる
//! - 言うのは「この $M$ で、この文が成り立つか」だけ。公理の名前は知らない
//! - テストは `core/tests/set_universe.rs`

use std::cell::RefCell;

use super::read::{self, Cond, Env};
use super::value::{Item, Set};
use super::{digits, matching, name_of, universe, Row, PARTIAL};
use crate::scene::{Label, Layer, Role, Scene, P3};
use crate::timing::{Job, Resumed};

/// 時間で区切ったときの誤りの印（行には出さない）
pub(super) const LATE: &str = "@late";

thread_local! {
    /// 調べている間の締め切り
    static JOB: RefCell<Option<Job>> = const { RefCell::new(None) };
}

/// 締め切りを過ぎたか（中の量化が、元 64 個ごとに見る）
pub(super) fn late() -> bool {
    JOB.with(|j| j.borrow().as_ref().is_some_and(Job::out_of_time))
}

/// 締め切りを置いている間（捨てると外れる）
struct Timed;

impl Timed {
    fn start() -> Timed {
        JOB.with(|j| *j.borrow_mut() = Some(crate::timing::job()));
        Timed
    }
}

impl Drop for Timed {
    fn drop(&mut self) {
        JOB.with(|j| *j.borrow_mut() = None);
    }
}

/// 外側に続く同じ向きの量化（∀x ∀y …）を調べた所
#[derive(Debug, Clone, Default)]
struct Work {
    /// 量化ごとの、次に調べる元の番号（外側から）
    at: Vec<usize>,
    /// 答えを決めた元（∀ の反例・∃ の例）が `at` にあるか
    found: bool,
    done: bool,
}

/// 外側に続く同じ向きの量化を 1 組ずつ
struct Walk {
    all: bool,
    work: Work,
    /// 進んだ組の数
    steps: usize,
}

/// 区切り: 続きは次の頼みで
const REST: &str = "@rest";

impl Walk {
    /// `cond`（外から `depth` 番目の量化）の元を、覚えた所から順に。答えが決まれば真
    fn go(&mut self, cond: &Cond, depth: usize, env: &mut Env) -> Result<bool, String> {
        let Some((_, bind, body)) = cond.outer().filter(|c| c.0 == self.all) else {
            if late() && self.steps > 0 {
                return Err(REST.into());
            }
            let hit = cond.holds(env)? != self.all;
            self.steps += 1;
            return Ok(hit);
        };
        let (items, short) = read::moved(bind, body, env)?;
        if let Some(why) = short {
            return Err(why);
        }
        if self.work.at.len() == depth {
            self.work.at.push(0);
        }
        while self.work.at[depth] < items.len() {
            let before = env.len();
            bind.put(items[self.work.at[depth]].clone(), env)?;
            let hit = self.go(body, depth + 1, env);
            env.truncate(before);
            if hit? {
                return Ok(true);
            }
            self.work.at.truncate(depth + 1);
            self.work.at[depth] += 1;
        }
        Ok(false)
    }
}

/// 調べた答え
enum Answer {
    /// 真偽と、その訳の値・調べた範囲の元の数
    Known(bool, Vec<(String, Item)>, Option<usize>),
    /// 続きがある
    Partial,
    /// 元 1 つの分も、1 回の持ち時間で終わらない
    TooMany,
}

fn answer(row: &Row, cond: &Cond) -> Result<Answer, String> {
    let env: &mut Env = &mut Env::new();
    let whole = |env: &mut Env| match cond.holds(env) {
        Ok(v) => Ok(Answer::Known(v, cond.evidence(v, env), None)),
        Err(e) if e == LATE => Ok(Answer::TooMany),
        Err(e) => Err(e),
    };
    let Some((all, bind, body)) = cond.outer() else { return whole(env) };
    let (items, short) = read::moved(bind, body, env)?;
    if short.is_some() || matches!(bind.over.value(env)?, Set::Region(_)) {
        return whole(env);
    }
    let key = row.key("axioms");
    let (work, paused) = match crate::timing::resume::<Work>(&key) {
        Resumed::Done(w) | Resumed::Paused(w) => (w, true),
        Resumed::Continue(w) => (w.unwrap_or_default(), false),
    };
    let mut walk = Walk { all, work, steps: 0 };
    if !paused {
        match walk.go(cond, 0, env) {
            Ok(hit) => (walk.work.found, walk.work.done) = (hit, true),
            // 組 1 つの中（内側の量化）で時間が尽きた: 進んだ分があれば続きから、無ければ終わらない
            Err(e) if e == LATE && walk.steps == 0 => return Ok(Answer::TooMany),
            Err(e) if e == LATE || e == REST => {}
            Err(e) => return Err(e),
        }
    }
    let work = walk.work;
    crate::timing::save(&key, work.clone(), work.done);
    if !work.done {
        let n = crate::timing::count_text;
        crate::timing::note_unfinished(&format!("範囲の {} 個のうち {} 個まで調べました", n(items.len() as f64), n(work.at.first().copied().unwrap_or(0) as f64)));
        return Ok(Answer::Partial);
    }
    let truth = work.found != all;
    let mut why = Vec::new();
    if work.found {
        let mut at = cond;
        for k in &work.at {
            let Some((_, bind, body)) = at.outer() else { break };
            let i = read::moved(bind, body, env)?.0[*k].clone();
            bind.put(i, env)?;
            at = body;
        }
        why = env.clone();
        why.extend(at.evidence(truth, env));
    }
    Ok(Answer::Known(truth, why, Some(items.len())))
}

/// 文の行
pub(super) fn row(row: &Row, text: &str) -> Result<Scene, String> {
    let _timed = Timed::start();
    let cond = read::sentence(text)?;
    let (truth, why, size) = match answer(row, &cond) {
        _ if PARTIAL.with(|p| p.get()) => return Ok(Scene::new("真偽は、まだ調べている途中です")),
        Ok(Answer::Known(t, w, n)) => (t, w, n),
        Ok(Answer::Partial) => return Ok(Scene::new("真偽は、まだ調べている途中です")),
        Ok(Answer::TooMany) => return Err("調べる組が多すぎて、真偽を決められません（範囲を小さくしてください）".into()),
        Err(e) => return Err(e),
    };
    let mut s = Scene::new(if truth { "成り立つ（真）" } else { "成り立たない（偽）" });
    let world = world_row(row, text);
    let short = digits::on() || world.as_ref().is_some_and(|w| universe::digits(&w.settings));
    if why.is_empty() {
        match size {
            Some(0) => s.note("範囲に元が 1 つも無いときの答えです（∀ の文はいつも真、∃ の文はいつも偽）"),
            Some(n) => s.note(format!("範囲の元 {} 個の全部で調べました（この範囲だけの結果です）", crate::timing::count_text(n as f64))),
            None => {}
        }
        return Ok(s);
    }
    let values: Vec<String> = why.iter().map(|(n, i)| format!("{} = {}", crate::expand::pretty_name(n), universe::name(i, short))).collect();
    s.note(format!("{}: {}", if truth { "例" } else { "反例" }, values.join("、")));
    if let (Some(w), true) = (world, row.draw) {
        shine(row, &mut s, &w, &why, truth)?;
    }
    Ok(s)
}

/// ∈ の図を出している、世界 $M$ の行
struct World {
    set: Set,
    settings: super::super::Settings,
    line: String,
}

/// いちばん外の量化の範囲が名前 `M` で、その行が ∈ の図を出していれば、その行
fn world_row(row: &Row, text: &str) -> Option<World> {
    let rest = ["@forall", "@exists", "@unique"].iter().find_map(|q| text.trim_start().strip_prefix(q))?.trim_start();
    let end = matching(rest).filter(|_| rest.is_char_boundary(1))?;
    let name = name_of(rest[1..end].split_once('∈')?.1)?;
    let settings = row.settings_of(&name);
    (universe::view(&settings) == Some(universe::View::World)).then_some(())?;
    let defs = crate::expand::current_defs();
    let line = defs.views.get(&name)?.line.clone();
    Some(World { set: read::set(&name).ok()?, settings, line })
}

/// 反例・例の元を、$M$ の図の上で光らせる
fn shine(row: &Row, s: &mut Scene, world: &World, why: &[(String, Item)], truth: bool) -> Result<(), String> {
    // 1 画素の幅は、この行に知らされたもの（札をずらす幅を、画面に合わせる）
    let px = super::super::numbers::pixel(row);
    let settings = super::super::Settings::parse(&format!("{}\npx={px}", world.settings.text));
    let own = Row { source: &world.line, params: row.params, space: row.space, view: row.view, flat: row.flat, coarse: row.coarse, draw: true, settings: &settings };
    let lane = row.source.bytes().filter(|b| *b != b' ').fold(7u32, |h, b| h.wrapping_mul(31).wrapping_add(b.into())) % 3;
    let items: Vec<Item> = why.iter().map(|w| w.1.clone()).collect();
    // 同じ点に当たる文字は、1 つの札に並べる
    let mut found: Vec<(P3, P3, String)> = Vec::new();
    for ((name, _), at) in why.iter().zip(universe::places(&own, &world.set, &items)) {
        let Some((dot, mut tag)) = at else { continue };
        // 札は点の下。ほかの公理の行の札と同じ高さにならないように、文ごとに高さを変える
        for k in 0..3 {
            tag[k] = dot[k] + (tag[k] - dot[k]) * (1.0 + 0.62 * lane as f64);
        }
        let name = crate::expand::pretty_name(name);
        match found.iter_mut().find(|f| f.0 == dot) {
            Some(f) => f.2 = format!("{} = {name}", f.2),
            None => found.push((dot, tag, name)),
        }
    }
    if found.is_empty() {
        return Ok(());
    }
    let role = if truth { Role::Result } else { Role::Warn };
    let dots: Vec<P3> = found.iter().map(|f| f.0).collect();
    s.point(Layer::new(role, &dots));
    s.labels.extend(found.into_iter().map(|(_, at, text)| Label { at, text, role }));
    Ok(())
}
