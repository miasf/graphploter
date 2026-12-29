//! 0・1 の状態の動きの絵: 状態の点・矢印・札・▶ と、分かったことの文。
//!
//! - 点: ●（塗り）は周期の上の状態、○（輪郭）は、出たら二度と戻らない状態。色は行き着く先ごと（色だけで区別しない）
//! - 置き場所: 状態の文字が 3 個までは本当の座標（正方形・立方体の頂点）、4 個からは輪と木（⚙ で選べる）。
//!   行き先が枝分かれする動き（入力つき・どれか 1 つずつ）は、いつも頂点（`fieldnum::cube::place`）
//! - 往復する 2 本の矢印・ほかの点の上を通る矢印は、曲げて重ならないようにする

use std::collections::BTreeMap;

use super::read::Model;
use super::KIND;
use crate::scene::{Act, Action, Arrow, Frames, Label, Layer, Part, Role, Scene, Target, Track, BREAK, P3};
use crate::views::Row;
use fieldnum::cube::place;
use fieldnum::transition::{flow, in_order, one_at_a_time, reachable, repeats, rings, trapped, Flow};

/// 全部の状態を描く、いちばん多い数（超えたら、周期の上と、選んだ状態からの道だけを描く）
const WHOLE: usize = 4096;
/// 点のそばに状態の名前を書く、いちばん多い数（超えたら、押したときの札だけ）
const NAMED: usize = 64;
/// 矢印の先と点の間
const APART: f64 = 0.07;
/// ▶ の 1 歩のコマの数
const GLIDE: usize = 8;
/// ▶ のいちばん長い歩数
const WALK: usize = 400;
/// 文に並べる周期・状態の数
const LISTED: usize = 6;

/// 更新の順番（⚙）
#[derive(Debug, Clone, Copy, PartialEq)]
enum Order {
    Together,
    /// 先頭の文字から順に
    First,
    /// 最後の文字から順に
    Last,
    /// どれか 1 つだけ
    Single,
}

impl Order {
    fn read(row: &Row) -> Order {
        match row.settings.text("order") {
            Some("first") => Order::First,
            Some("last") => Order::Last,
            Some("single") => Order::Single,
            _ => Order::Together,
        }
    }
}

/// 矢印 1 本
pub(in crate::views) struct Edge {
    pub from: usize,
    pub to: usize,
    pub text: String,
}

/// 状態の書き方 `10`
fn bits(n: usize, s: usize) -> String {
    (0..n).map(|k| if s >> (n - 1 - k) & 1 == 1 { '1' } else { '0' }).collect()
}

/// `(x, y)`（1 文字なら `x`）
fn tuple(names: &[String]) -> String {
    if let [one] = names { one.clone() } else { format!("({})", names.join(", ")) }
}

/// 長い並びは、初めの LISTED 個と残りの数
fn listed(items: &[String], unit: &str) -> String {
    let more = items.len().saturating_sub(LISTED);
    let head = items[..items.len() - more].join("、");
    if more > 0 { format!("{head} … ほか {more} {unit}") } else { head }
}

/// 周期 1 つの文 `10 → 11 → 01 → 10`（空白は、長い並びを折り返せるように）
fn lap(n: usize, c: &[u32]) -> String {
    let names: Vec<String> = c.iter().map(|&s| bits(n, s as usize)).collect();
    if c.len() > 16 { format!("{} → …", names[..12].join(" → ")) } else { format!("{} → {}", names.join(" → "), names[0]) }
}

/// 周期の数え方の文「固定点 1 個・3 周期 1 個」
fn counts(f: &Flow) -> String {
    let mut of: BTreeMap<usize, usize> = BTreeMap::new();
    f.cycles.iter().for_each(|c| *of.entry(c.len()).or_default() += 1);
    let total = of.len();
    let mut out: Vec<String> = of.iter().take(4).map(|(len, k)| if *len == 1 { format!("固定点 {k} 個") } else { format!("{len} 周期 {k} 個") }).collect();
    if total > 4 {
        out.push(format!("ほか {} 種類の長さの周期", total - 4));
    }
    out.join("・")
}

pub fn scene(row: &Row, m: &Model) -> Scene {
    let (n, k) = (m.states.len(), m.inputs.len());
    let count = 1usize << n;
    let order = Order::read(row);
    // 入力ごとの表（順に替えるなら、その 1 回分）
    let tables: Vec<Vec<u32>> = (0..1usize << k)
        .map(|u| {
            let to: Vec<u32> = (0..count).map(|s| m.table[s << k | u]).collect();
            match order {
                Order::First => in_order(n, &to, &(0..n).collect::<Vec<_>>()),
                Order::Last => in_order(n, &to, &(0..n).rev().collect::<Vec<_>>()),
                _ => to,
            }
        })
        .collect();
    let branches = order == Order::Single && n > 1 || k > 0;
    let mut out = Scene::new(KIND);
    let head = format!("状態は {} の順に書く", tuple(&m.states));
    if n > 1 {
        out.note(match order {
            Order::Together => format!("{head}。すべてを同時に替える"),
            Order::First => format!("{head}。{} の順に 1 つずつ替える（後の文字は、替えた後の値で計算する）", m.states.join("→")),
            Order::Last => format!("{head}。{} の順に 1 つずつ替える（後の文字は、替えた後の値で計算する）", m.states.iter().rev().cloned().collect::<Vec<_>>().join("→")),
            Order::Single => format!("{head}。どれか 1 つの文字だけを替える（どれを替えるかで、次の状態が分かれる）"),
        });
    }
    if branches {
        branching(row, m, &tables, order, &mut out);
    } else {
        single_way(row, m, &tables[0], &mut out);
    }
    out
}

// ---------------------------------------------------------------------------
// 行き先が 1 つに決まる動き
// ---------------------------------------------------------------------------

fn single_way(row: &Row, m: &Model, to: &[u32], out: &mut Scene) {
    let n = m.states.len();
    let f = flow(to);
    out.kind = format!("{KIND}（{} 状態。{}）", to.len(), counts(&f));
    if !row.draw {
        return;
    }
    let fixed: Vec<String> = f.fixed().map(|s| bits(n, s as usize)).collect();
    if fixed.is_empty() {
        out.note("固定点は無い");
    } else {
        out.note(format!("固定点: {}", listed(&fixed, "個")));
    }
    let laps: Vec<String> = f.cycles.iter().filter(|c| c.len() > 1).map(|c| lap(n, c)).collect();
    if !laps.is_empty() {
        out.note(format!("周期: {}", listed(&laps, "本")));
    }
    out.note(match f.clash {
        Some((a, b)) => format!("可逆でない: {} と {} が、どちらも {} へ行く（像に入る状態は {} 個）", bits(n, a as usize), bits(n, b as usize), bits(n, to[a as usize] as usize), f.image),
        None => match f.returns() {
            Some(1) => "可逆（1 対 1）。どの状態も動かない".into(),
            Some(r) => format!("可逆（1 対 1）。{r} 回ですべての状態が元に戻る"),
            None => "可逆（1 対 1）".into(),
        },
    });
    let far = f.longest();
    if far > 0 {
        let s = f.steps.iter().position(|d| *d == far).unwrap_or(0);
        out.note(format!("○ の状態は、出たら二度と戻らない。最も遠い {} からは {far} 歩で周期に入る", bits(n, s)));
    }
    // ▶ を始める状態: ⚙（点を押した所）・行の初めの値・いちばん長く見られる所
    let own = row.settings.text("from").and_then(|v| v.trim().parse::<usize>().ok()).filter(|s| *s < to.len());
    let from = own.or(m.start).unwrap_or_else(|| {
        if far > 0 {
            f.steps.iter().position(|d| *d == far).unwrap_or(0)
        } else {
            f.cycles.iter().rev().max_by_key(|c| c.len()).map_or(0, |c| c[0] as usize)
        }
    });
    let mut path = vec![from];
    let laps = f.steps[from] as usize + f.cycles[f.basin[from] as usize].len();
    while path.len() <= laps.min(WALK) {
        path.push(to[path[path.len() - 1]] as usize);
    }
    let shown: Vec<bool> = (0..to.len()).map(|s| to.len() <= WHOLE || f.steps[s] == 0 && f.cycles.iter().map(Vec::len).sum::<usize>() <= WHOLE || path.contains(&s)).collect();
    if to.len() > WHOLE {
        out.note(format!("状態が {} 個あるので、周期の上の状態と、▶ の道だけを描いています（個数と周期はすべての状態で調べた）", to.len()));
    }
    let round = match row.settings.text("layout") {
        Some("rings") => true,
        Some("cube") => false,
        _ => n > 3,
    };
    let at: Vec<P3> = if round { rings(to, &f).iter().map(|p| row.place(&[p[0], p[1], 0.0])).collect() } else { corners(row, n) };
    let edges: Vec<Edge> = (0..to.len()).filter(|&s| shown[s]).map(|s| Edge { from: s, to: to[s] as usize, text: String::new() }).collect();
    let tone = |s: usize| (f.basin[s] % 8) as u8;
    let ways = lines(row, out, &at, &edges, &shown, &|e| tone(e.from));
    let tags = (0..to.len()).map(|s| {
        let end = if f.steps[s] == 0 {
            match f.cycles[f.basin[s] as usize].len() {
                1 => "固定点".to_string(),
                c => format!("{c} 周期の上"),
            }
        } else {
            format!("{} 歩で周期に入る", f.steps[s])
        };
        format!("{} = {} → {}・{end}", tuple(&m.states), bits(n, s), bits(n, to[s] as usize))
    });
    dots(out, n, &at, &shown, &|s| (f.steps[s] == 0, tone(s)), tags.collect(), m.start.is_none());
    walk(out, n, &path, &|a, b| ways.get(&(a, b)).cloned().unwrap_or_else(|| vec![at[a], at[b]]), &|_| String::new());
    let who = if own.is_none() && m.start.is_some() { "行で決めた初めの値" } else { "点を押すと、そこから" };
    out.note(format!("▶ は {} から（{who}）", bits(n, from)));
    zoom(row, out, &at, &shown);
}

// ---------------------------------------------------------------------------
// 行き先が分かれる動き（入力・どれか 1 つずつ）
// ---------------------------------------------------------------------------

fn branching(row: &Row, m: &Model, tables: &[Vec<u32>], order: Order, out: &mut Scene) {
    let (n, k) = (m.states.len(), m.inputs.len());
    let count = 1usize << n;
    let single = order == Order::Single && n > 1;
    // 状態ごとの行き先 → そこへ行く入力の番号（どれか 1 つずつなら、替えた文字も）
    let mut next: Vec<BTreeMap<u32, (Vec<usize>, Vec<usize>)>> = vec![BTreeMap::new(); count];
    for (u, to) in tables.iter().enumerate() {
        for (s, list) in next.iter_mut().enumerate() {
            let moves = if single { one_at_a_time(n, to, s) } else { vec![(to[s], n)] };
            for (t, by) in moves {
                let e = list.entry(t).or_default();
                if e.0.last() != Some(&u) {
                    e.0.push(u);
                }
                if !e.1.contains(&by) {
                    e.1.push(by);
                }
            }
        }
    }
    // 1 つずつでは、値の変わらない文字を替えても同じ状態にいる。ほかへ動けるなら、その輪は描かない
    if single {
        for (s, list) in next.iter_mut().enumerate() {
            if list.len() > 1 {
                list.remove(&(s as u32));
            }
        }
    }
    let graph: Vec<Vec<u32>> = next.iter().map(|l| l.keys().copied().collect()).collect();
    let ends = trapped(&graph);
    let still = ends.iter().filter(|e| e.len() == 1).count();
    let loops = ends.len() - still;
    let what = match (still, loops) {
        (a, 0) => format!("動かない状態 {a} 個"),
        (0, b) => format!("出られない集まり {b} 個"),
        (a, b) => format!("動かない状態 {a} 個・出られない集まり {b} 個"),
    };
    out.kind = format!("{KIND}（{count} 状態{}。{what}）", if k > 0 { format!("・入力 {}", m.inputs.join(", ")) } else { String::new() });
    if !row.draw {
        return;
    }
    if still > 0 {
        let names: Vec<String> = ends.iter().filter(|e| e.len() == 1).map(|e| bits(n, e[0] as usize)).collect();
        out.note(format!("どう動かしても動かない状態: {}", listed(&names, "個")));
    }
    if loops > 0 && !(loops == 1 && still == 0 && ends[0].len() == count) {
        let sets: Vec<String> = ends.iter().filter(|e| e.len() > 1).map(|e| format!("{{{}}}", listed(&e.iter().map(|&s| bits(n, s as usize)).collect::<Vec<_>>(), "個"))).collect();
        out.note(format!("入ったら出られない集まり: {}", listed(&sets, "個")));
    } else if loops == 1 {
        out.note("どの状態からでも、どの状態へも行ける");
    }
    if k > 0 {
        out.note(format!("矢印の字は、入力 {} の値", tuple(&m.inputs)));
    }
    // 入力を 1 つに決めたときの動き
    if k > 0 && k <= 2 && !single {
        for (u, to) in tables.iter().enumerate() {
            let f = flow(to);
            let back = if f.reversible() { "可逆" } else { "可逆でない" };
            out.note(format!("{} = {} のまま: {}（{back}）", tuple(&m.inputs), bits(k, u), counts(&f)));
        }
    }
    let shown: Vec<bool> = (0..count).map(|s| count <= WHOLE || ends.iter().any(|e| e.binary_search(&(s as u32)).is_ok())).collect();
    if count > WHOLE {
        out.note(format!("状態が {count} 個あるので、出られない集まりだけを描いています"));
    }
    let at = corners(row, n);
    let written = row.settings.on("arrowtext", true) && count <= NAMED;
    let edges: Vec<Edge> = (0..count)
        .filter(|&s| shown[s])
        .flat_map(|s| next[s].iter().map(move |(t, by)| (s, *t as usize, by)))
        .filter(|&(_, t, _)| shown[t])
        .map(|(from, to, (codes, by))| {
            let text = if k == 0 {
                by.iter().filter_map(|&j| m.states.get(j).cloned()).collect::<Vec<_>>().join(", ")
            } else if codes.len() == 1 << k {
                "どれでも".into()
            } else {
                codes.iter().map(|&u| bits(k, u)).collect::<Vec<_>>().join(", ")
            };
            Edge { from, to, text: if written { text } else { String::new() } }
        })
        .collect();
    let group = |s: usize| ends.iter().position(|e| e.binary_search(&(s as u32)).is_ok());
    let ways = lines(row, out, &at, &edges, &shown, &|e| group(e.from).map_or(0, |g| (g % 8) as u8 + u8::from(ends.len() > 1)));
    let tags = (0..count).map(|s| format!("{} = {}・行ける状態は {} 個（自分も）", tuple(&m.states), bits(n, s), reachable(&graph, s).len()));
    let tags = if count <= WHOLE { tags.collect() } else { (0..count).map(|s| bits(n, s)).collect() };
    let feed = m.feed.as_ref().filter(|_| !single);
    dots(out, n, &at, &shown, &|s| (group(s).is_some(), group(s).map_or(0, |g| (g % 8) as u8 + u8::from(ends.len() > 1))), tags, feed.is_some() && m.start.is_none());
    if let Some(feed) = feed {
        let own = row.settings.text("from").and_then(|v| v.trim().parse::<usize>().ok()).filter(|s| *s < count);
        let mut path = vec![own.or(m.start).unwrap_or(0)];
        for &u in feed {
            path.push(tables[u][path[path.len() - 1]] as usize);
        }
        walk(out, n, &path, &|a, b| ways.get(&(a, b)).cloned().unwrap_or_else(|| vec![at[a], at[b]]), &|t| format!("（入力 {}）", feed.get(t).map_or(String::new(), |&u| bits(k, u))));
        let codes: Vec<u32> = path.iter().map(|&s| s as u32).collect();
        let head: Vec<String> = path.iter().take(20).map(|&s| bits(n, s)).collect();
        let tail = if path.len() > 20 { ", …" } else { "" };
        let given: Vec<String> = feed.iter().take(12).map(|&u| bits(k, u)).collect();
        let more = if feed.len() > 12 { ", …" } else { "" };
        out.note(format!("決めてある入力 {}{more} での動き: {}{tail}", given.join(", "), head.join(", ")));
        if let Some(p) = repeats(&codes) {
            out.note(format!("調べた {} 歩では、{p} 歩ごとに同じ（3 回以上くり返した）", feed.len()));
        }
    }
    zoom(row, out, &at, &shown);
}

// ---------------------------------------------------------------------------
// 部品
// ---------------------------------------------------------------------------

/// 頂点の置き場所
fn corners(row: &Row, n: usize) -> Vec<P3> {
    (0..1usize << n).map(|s| row.place(&place(n, s, row.flat))).collect()
}

fn add(a: P3, b: P3, k: f64) -> P3 {
    [a[0] + k * b[0], a[1] + k * b[1], a[2] + k * b[2]]
}

fn sub(a: P3, b: P3) -> P3 {
    add(a, b, -1.0)
}

fn dot(a: P3, b: P3) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

fn cross(a: P3, b: P3) -> P3 {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}

fn length(a: P3) -> f64 {
    dot(a, a).sqrt()
}

fn unit(a: P3) -> P3 {
    let l = length(a);
    if l > 0.0 { a.map(|v| v / l) } else { [0.0; 3] }
}

/// 矢印の全部を描く。(始点, 終点) → 通り道（▶ の点が同じ道を動く）
pub(in crate::views) fn lines(row: &Row, out: &mut Scene, at: &[P3], edges: &[Edge], shown: &[bool], tone: &dyn Fn(&Edge) -> u8) -> BTreeMap<(usize, usize), Vec<P3>> {
    let mut ways = BTreeMap::new();
    let many = edges.len() > NAMED * 4;
    let seen: Vec<usize> = (0..at.len()).filter(|&s| shown[s]).collect();
    let middle = seen.iter().fold([0.0; 3], |m, &s| add(m, at[s], 1.0 / seen.len().max(1) as f64));
    let has: std::collections::BTreeSet<(usize, usize)> = edges.iter().map(|e| (e.from, e.to)).collect();
    // 点ごとの、矢印の出入りの向き（輪は、空いている向きに置く）
    let mut around: BTreeMap<usize, Vec<P3>> = BTreeMap::new();
    for e in edges.iter().filter(|e| e.from != e.to) {
        around.entry(e.from).or_default().push(unit(sub(at[e.to], at[e.from])));
        around.entry(e.to).or_default().push(unit(sub(at[e.from], at[e.to])));
    }
    let mut curves: BTreeMap<u8, Vec<P3>> = BTreeMap::new();
    for e in edges {
        let (a, b) = (at[e.from], at[e.to]);
        let color = tone(e);
        let arrow = |out: &mut Scene, from: P3, to: P3| out.arrows.push(Arrow { role: Role::Main, tone: color, from, to, tag: String::new() });
        if e.from == e.to {
            let away = free_side(row.flat, a, middle, around.get(&e.from).map_or(&[], Vec::as_slice));
            let side = if row.flat { [-away[1], away[0], 0.0] } else { unit(cross(away, if away[2].abs() < 0.9 { [0.0, 0.0, 1.0] } else { [1.0, 0.0, 0.0] })) };
            let r = 0.12;
            let center = add(a, away, APART + r);
            // 点のそばから 1 周して、点のそばへ戻る
            let ring: Vec<P3> = (0..=24).map(|k| {
                let t = std::f64::consts::PI + 0.45 + (std::f64::consts::TAU - 0.9) * k as f64 / 24.0;
                add(add(center, away, r * t.cos()), side, r * t.sin())
            }).collect();
            arrow(out, ring[20], ring[24]);
            let line = curves.entry(color).or_default();
            line.extend(&ring[..=21]);
            line.push(BREAK);
            if !e.text.is_empty() {
                out.labels.push(Label { at: add(a, away, 2.0 * r + APART), text: e.text.clone(), role: Role::Aux });
            }
            ways.insert((e.from, e.to), ring);
            continue;
        }
        let d = sub(b, a);
        let l = length(d);
        let near = |p: P3| {
            let t = (dot(sub(p, a), d) / (l * l)).clamp(0.0, 1.0);
            length(sub(p, add(a, d, t)))
        };
        let blocked = !many && seen.iter().any(|&s| s != e.from && s != e.to && near(at[s]) < 0.08);
        let back = has.contains(&(e.to, e.from));
        // 曲げる向き: 往復の 2 本は反対側になる（向きが逆なら、横も逆）
        let up = if row.flat { [0.0, 0.0, 1.0] } else { unit(sub(add(a, d, 0.5), middle)) };
        let mut side = unit(cross(d, if length(cross(d, up)) > 1e-6 * l { up } else { [0.3, 0.5, 0.8] }));
        if side == [0.0; 3] {
            side = [0.0, 1.0, 0.0];
        }
        let bow = if back { 0.1 } else if blocked { 0.16 } else { 0.0 } * l.min(2.0);
        let trim = APART / l;
        let point = |t: f64| add(add(a, d, t), side, 4.0 * bow * t * (1.0 - t));
        let way: Vec<P3> = (0..=16).map(|k| point(trim + (1.0 - 2.0 * trim) * k as f64 / 16.0)).collect();
        if bow == 0.0 {
            arrow(out, way[0], way[16]);
        } else {
            arrow(out, way[13], way[16]);
            let line = curves.entry(color).or_default();
            line.extend(&way[..=14]);
            line.push(BREAK);
        }
        if !e.text.is_empty() {
            // 交わる矢印の字が重ならないように、真ん中より少し手前
            out.labels.push(Label { at: way[if back { 8 } else { 6 }], text: e.text.clone(), role: Role::Aux });
        }
        ways.insert((e.from, e.to), way);
    }
    for (color, line) in curves {
        out.line(Layer::new(Role::Main, &line).tone(color));
    }
    ways
}

/// 輪を置く向き: 2D は、矢印と名前の字（右上）から離れた向き、3D は図の外の向き
fn free_side(flat: bool, at: P3, middle: P3, taken: &[P3]) -> P3 {
    let away = unit(sub(at, middle));
    if !flat {
        return if away == [0.0; 3] { [0.0, 0.0, 1.0] } else { away };
    }
    let text = unit([1.0, 0.6, 0.0]);
    let score = |v: &P3| taken.iter().chain([&text]).map(|t| dot(*v, *t)).fold(-1.0, f64::max) - 0.1 * dot(*v, away);
    let sides = (0..16).map(|k| {
        let (s, c) = (std::f64::consts::TAU * k as f64 / 16.0).sin_cos();
        [c, s, 0.0]
    });
    sides.min_by(|a, b| score(a).total_cmp(&score(b))).unwrap_or([-1.0, 0.0, 0.0])
}

/// 状態の点と名前。`look` は（周期の上か, 色の番号）。どの層も状態のすべての点を持ち（ほかの層の点は値なし）、押した点の番号が状態の番号になる
fn dots(out: &mut Scene, n: usize, at: &[P3], shown: &[bool], look: &dyn Fn(usize) -> (bool, u8), tags: Vec<String>, pick: bool) {
    let mut kinds: Vec<(bool, u8)> = (0..at.len()).filter(|&s| shown[s]).map(look).collect();
    kinds.sort_unstable();
    kinds.dedup();
    for kind in kinds {
        let points: Vec<P3> = (0..at.len()).map(|s| if shown[s] && look(s) == kind { at[s] } else { BREAK }).collect();
        let mut layer = Layer::new(if kind.0 { Role::Closed } else { Role::Open }, &points).tone(kind.1);
        layer.pieces = (0..at.len() as u32).collect();
        layer.tags = tags.clone();
        if pick {
            layer.pick = "from".into();
        }
        out.point(layer);
    }
    if shown.iter().filter(|s| **s).count() <= NAMED {
        out.labels.extend((0..at.len()).filter(|&s| shown[s]).map(|s| Label { at: at[s], text: bits(n, s), role: Role::Main }));
    }
}

/// 道をたどる ▶
fn walk(out: &mut Scene, n: usize, path: &[usize], way: &dyn Fn(usize, usize) -> Vec<P3>, with: &dyn Fn(usize) -> String) {
    let last = path.len().min(WALK + 1);
    let mut frames = Frames { name: "歩".into(), ..Default::default() };
    let mut data = Vec::new();
    let mut push = |time: f64, p: P3, text: String| {
        frames.times.push(time);
        frames.texts.push(text);
        data.extend(p);
    };
    let mut first = [0.0; 3];
    for t in 0..last.saturating_sub(1) {
        let (a, b) = (path[t], path[t + 1]);
        let line = way(a, b);
        if t == 0 {
            first = line[0];
        }
        for j in 0..GLIDE {
            let k = j * (line.len() - 1) / GLIDE;
            push(t as f64 + j as f64 / GLIDE as f64, line[k], format!("{t} 歩目 {} → {}{}", bits(n, a), bits(n, b), with(t)));
        }
        if t + 2 == last {
            push((t + 1) as f64, line[line.len() - 1], format!("{} 歩目 {}", t + 1, bits(n, b)));
        }
    }
    if last < 2 {
        return;
    }
    let k = out.point(Layer::new(Role::Result, &[first]));
    frames.tracks.push(Track { target: Target::Points(k), part: Part::All, data });
    out.frames = Some(frames);
}

/// 表示範囲に比べて図が小さすぎるか、はみ出していれば、図に合わせるボタン
pub(in crate::views) fn zoom(row: &Row, out: &mut Scene, at: &[P3], shown: &[bool]) {
    let (mut lo, mut hi) = ([f64::INFINITY; 3], [f64::NEG_INFINITY; 3]);
    for p in at.iter().zip(shown).filter(|(_, s)| **s).map(|(p, _)| p) {
        for j in 0..3 {
            lo[j] = lo[j].min(p[j]);
            hi[j] = hi[j].max(p[j]);
        }
    }
    if !lo[0].is_finite() {
        return;
    }
    // 見える範囲（2D は横・縦）
    let v = &row.view;
    let axes: &[usize] = if row.flat { &[0, 1] } else { &[0, 1, 2] };
    let half = axes.iter().map(|&j| 0.5 * (hi[j] - lo[j])).fold(0.0, f64::max) + 0.5;
    let inside = axes.iter().all(|&j| v[2 * j] <= lo[j] && hi[j] <= v[2 * j + 1]);
    let wide = axes.iter().map(|&j| v[2 * j + 1] - v[2 * j]).fold(f64::INFINITY, f64::min);
    if !inside || wide > 6.0 * half {
        let mid = |j: usize| if axes.contains(&j) { 0.5 * (lo[j] + hi[j]) } else { 0.0 };
        out.actions.push(Action { label: "図に合わせて拡大".into(), what: Act::Zoom([mid(0), mid(1), mid(2), half]) });
    }
}
